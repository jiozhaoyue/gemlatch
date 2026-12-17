use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use gemlatch::guard::ExecutionGuard;
use gemlatch::runtime_state::WorkspaceLock;
use gemlatch::sandbox::ReadRootSpec;
use gemlatch::tools::{AgentTools, McpServer, ToolOptions};
use http_body_util::{BodyExt, Full};
use hyper_util::rt::TokioIo;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use tokio_util::sync::CancellationToken;

use super::AppResult;
use super::auth::SecretKey;
use super::auth::verify_auth_code;
use super::auth_code::AuthCodeVerifier;
use super::config::{UpstreamConfig, WorkspacesConfig};

/// Configuration shared by all workspace-scoped MCP servers built by the router.
pub(super) struct WorkspaceBuilder {
    pub(super) allowlist_path: PathBuf,
    pub(super) protected_paths: Vec<PathBuf>,
    pub(super) read_roots: Vec<ReadRootSpec>,
    pub(super) allow_broad_read_root: bool,
    pub(super) allow_shell_exec: bool,
    pub(super) enable_delegate: bool,
    pub(super) allow_read_image: bool,
    pub(super) unrestricted_fs: bool,
    pub(super) no_redact: bool,
    pub(super) redaction_key: Option<String>,
    pub(super) tool_options: ToolOptions,
    pub(super) http_config: StreamableHttpServerConfig,
}

impl WorkspaceBuilder {
    pub(super) fn build_service(
        &self,
        root: &Path,
    ) -> AppResult<StreamableHttpService<McpServer, LocalSessionManager>> {
        let tools = AgentTools::new_with_read_options(
            root,
            &self.allowlist_path,
            self.unrestricted_fs,
            self.protected_paths.clone(),
            self.read_roots.clone(),
            self.allow_broad_read_root,
        )?
        .with_shell_exec(self.allow_shell_exec)
        .with_read_image(self.allow_read_image)
        .with_redaction(self.no_redact, self.redaction_key.as_deref())?
        .with_delegate(self.enable_delegate)?;
        let shared = Arc::new(std::sync::RwLock::new(Arc::new(tools)));
        let task_tools = Arc::new(std::sync::RwLock::new(std::collections::HashMap::new()));
        let server = McpServer::from_shared_with_registry(
            shared,
            task_tools,
            ExecutionGuard::new(),
            self.tool_options,
        );
        let config = self.http_config.clone();
        Ok(StreamableHttpService::new(
            move || Ok(server.clone()),
            Arc::new(LocalSessionManager::default()),
            config,
        ))
    }
}

pub(super) fn make_http_config(
    allowed_hosts: &[String],
    allowed_origins: &[String],
    port: u16,
    shutdown: CancellationToken,
    max_body_bytes: usize,
) -> StreamableHttpServerConfig {
    let origins: Vec<String> = if allowed_origins.is_empty() {
        vec![
            "https://gemini.google.com:443".to_owned(),
            format!("http://127.0.0.1:{port}"),
            format!("http://localhost:{port}"),
            format!("http://[::1]:{port}"),
        ]
    } else {
        allowed_origins.to_vec()
    };
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_cancellation_token(shutdown)
        .with_allowed_origins(origins)
        .enforce_origin_validation()
        .with_max_request_body_bytes(max_body_bytes);
    if allowed_hosts.is_empty() {
        config.disable_allowed_hosts()
    } else {
        config.with_allowed_hosts(allowed_hosts.iter().cloned())
    }
}

struct WorkspaceEntry {
    service: StreamableHttpService<McpServer, LocalSessionManager>,
    last_used: std::sync::Mutex<Instant>,
    _lock: Option<WorkspaceLock>,
}

pub(super) struct RouterStateInit {
    pub(super) key: Arc<SecretKey>,
    pub(super) primary_root: PathBuf,
    pub(super) primary_server: McpServer,
    pub(super) primary_http_config: StreamableHttpServerConfig,
    pub(super) builder: Option<Arc<WorkspaceBuilder>>,
    pub(super) auth_code: Option<Arc<AuthCodeVerifier>>,
    pub(super) workspaces: WorkspacesConfig,
    pub(super) upstreams: Arc<HashMap<String, UpstreamConfig>>,
    pub(super) max_body_bytes: usize,
    pub(super) protected_paths: Vec<PathBuf>,
}

#[derive(Clone)]
pub(super) struct McpRouterState {
    key: Arc<SecretKey>,
    auth_code: Option<Arc<AuthCodeVerifier>>,
    workspaces: WorkspacesConfig,
    upstreams: Arc<HashMap<String, UpstreamConfig>>,
    primary_root: PathBuf,
    primary_entry: Arc<WorkspaceEntry>,
    builder: Option<Arc<WorkspaceBuilder>>,
    entries: Arc<tokio::sync::Mutex<HashMap<PathBuf, Arc<WorkspaceEntry>>>>,
    max_body_bytes: usize,
    protected_paths: Vec<PathBuf>,
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }
            let high = hex_value(bytes[index + 1])?;
            let low = hex_value(bytes[index + 2])?;
            out.push((high << 4) | low);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

impl McpRouterState {
    /// Drop idle dynamically-created workspace services without waiting for the next request.
    pub(super) async fn reap_idle_workspaces(&self) -> usize {
        let ttl = Duration::from_secs(self.workspaces.idle_ttl_sec.max(1));
        let now = Instant::now();
        let mut entries = self.entries.lock().await;
        let before = entries.len();
        entries.retain(|_, entry| {
            let last_used = *entry.last_used.lock().expect("workspace timestamp lock");
            now.duration_since(last_used) < ttl
        });
        let removed = before.saturating_sub(entries.len());
        if removed > 0 {
            #[cfg(all(target_os = "linux", target_env = "gnu"))]
            unsafe {
                libc::malloc_trim(0);
            }
        }
        removed
    }

    pub(super) fn spawn_reaper(&self, shutdown: CancellationToken) {
        let state = self.clone();
        let idle_ttl = state.workspaces.idle_ttl_sec.max(1);
        let interval_secs = (idle_ttl / 4).clamp(15, 300);
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs));
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = shutdown.cancelled() => return,
                    _ = ticker.tick() => {
                        let _ = state.reap_idle_workspaces().await;
                    }
                }
            }
        });
    }

    pub(super) fn new(init: RouterStateInit) -> Self {
        let primary_service = StreamableHttpService::new(
            move || Ok(init.primary_server.clone()),
            Arc::new(LocalSessionManager::default()),
            init.primary_http_config,
        );
        let primary_entry = Arc::new(WorkspaceEntry {
            service: primary_service,
            last_used: std::sync::Mutex::new(Instant::now()),
            _lock: None,
        });
        let primary_root = std::fs::canonicalize(&init.primary_root).unwrap_or(init.primary_root);
        Self {
            key: init.key,
            auth_code: init.auth_code,
            workspaces: init.workspaces,
            upstreams: init.upstreams,
            primary_root,
            primary_entry,
            builder: init.builder,
            entries: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            max_body_bytes: init.max_body_bytes,
            protected_paths: init.protected_paths,
        }
    }

    pub(super) fn resolve_root(&self, raw_subpath: &str) -> Result<PathBuf, StatusCode> {
        let decoded = percent_decode(raw_subpath).ok_or(StatusCode::NOT_FOUND)?;
        let trimmed = decoded.trim_matches('/');
        if trimmed.is_empty() {
            return Ok(self.primary_root.clone());
        }
        if trimmed.contains('\0') || trimmed.contains('\\') {
            return Err(StatusCode::NOT_FOUND);
        }
        let segments: Vec<&str> = trimmed.split('/').collect();
        if segments
            .iter()
            .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
        {
            return Err(StatusCode::NOT_FOUND);
        }

        let allowed_alias = self.workspaces.allowed.get(trimmed).cloned();
        let candidate = if let Some(path) = allowed_alias.clone() {
            path
        } else {
            if !self.workspaces.url_routing || !self.workspaces.allow_base_root_subpaths {
                return Err(StatusCode::NOT_FOUND);
            }
            let base = self
                .workspaces
                .base_root
                .as_ref()
                .ok_or(StatusCode::NOT_FOUND)?;
            let base_canonical = std::fs::canonicalize(base).map_err(|_| StatusCode::NOT_FOUND)?;
            segments
                .iter()
                .fold(base_canonical, |current, segment| current.join(segment))
        };

        let canonical = std::fs::canonicalize(&candidate).map_err(|_| StatusCode::NOT_FOUND)?;
        if !canonical.is_dir() {
            return Err(StatusCode::NOT_FOUND);
        }

        if allowed_alias.is_none()
            && let Some(base) = &self.workspaces.base_root
            && let Ok(base_canonical) = std::fs::canonicalize(base)
            && !canonical.starts_with(&base_canonical)
        {
            return Err(StatusCode::NOT_FOUND);
        }

        for deny in &self.workspaces.deny {
            let deny_canonical = std::fs::canonicalize(deny).unwrap_or_else(|_| deny.clone());
            if canonical == deny_canonical
                || canonical.starts_with(&deny_canonical)
                || deny_canonical.starts_with(&canonical)
            {
                return Err(StatusCode::NOT_FOUND);
            }
        }

        for protected in &self.protected_paths {
            let protected_canonical =
                std::fs::canonicalize(protected).unwrap_or_else(|_| protected.clone());
            if protected_canonical == canonical || protected_canonical.starts_with(&canonical) {
                return Err(StatusCode::NOT_FOUND);
            }
            if canonical.starts_with(&protected_canonical) {
                return Err(StatusCode::NOT_FOUND);
            }
        }

        Ok(canonical)
    }

    async fn get_entry(&self, root: &Path) -> Result<Arc<WorkspaceEntry>, StatusCode> {
        if root == self.primary_root {
            return Ok(self.primary_entry.clone());
        }
        let builder = self.builder.as_ref().ok_or(StatusCode::NOT_FOUND)?;
        let mut entries = self.entries.lock().await;
        let now = Instant::now();
        let ttl = Duration::from_secs(self.workspaces.idle_ttl_sec.max(1));
        entries.retain(|_, entry| {
            let last_used = *entry.last_used.lock().expect("workspace timestamp lock");
            now.duration_since(last_used) < ttl
        });
        if let Some(entry) = entries.get(root) {
            *entry.last_used.lock().expect("workspace timestamp lock") = now;
            return Ok(entry.clone());
        }
        let limit = self.workspaces.max_workspaces.max(1);
        while entries.len() >= limit {
            let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, entry)| *entry.last_used.lock().expect("workspace timestamp lock"))
                .map(|(root, _)| root.clone())
            else {
                break;
            };
            entries.remove(&oldest);
        }
        let lock = WorkspaceLock::acquire(root).map_err(|_| StatusCode::CONFLICT)?;
        let service = builder
            .build_service(root)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        let entry = Arc::new(WorkspaceEntry {
            service,
            last_used: std::sync::Mutex::new(now),
            _lock: Some(lock),
        });
        entries.insert(root.to_path_buf(), entry.clone());
        Ok(entry)
    }
}

pub(super) async fn handle_mcp(
    State(state): State<McpRouterState>,
    request: Request,
) -> Result<Response, StatusCode> {
    let path = request.uri().path();
    let rest = path.strip_prefix("/mcp/").ok_or(StatusCode::NOT_FOUND)?;
    let (candidate_key, raw_subpath) = match rest.split_once('/') {
        Some((key, subpath)) => (key, subpath),
        None => (rest, ""),
    };
    if !state.key.matches(candidate_key) {
        return Err(StatusCode::NOT_FOUND);
    }
    if let Some(verifier) = &state.auth_code {
        verify_auth_code(&request, verifier)?;
    }
    if let Some(version) = request.headers().get("mcp-protocol-version")
        && !matches!(version.to_str(), Ok("2025-11-25" | "2025-03-26"))
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let upstream_lookup = raw_subpath.trim_matches('/');
    let (upstream_name, upstream_suffix) = match upstream_lookup.split_once('/') {
        Some((name, rest)) => (name, rest),
        None => (upstream_lookup, ""),
    };
    if let Some(upstream) = state.upstreams.get(upstream_name) {
        let mut target = upstream.base_path.clone();
        let suffix = upstream_suffix.trim_matches('/');
        if !suffix.is_empty() {
            if !target.ends_with('/') {
                target.push('/');
            }
            target.push_str(suffix);
        }
        if let Some(query) = request.uri().query() {
            target.push('?');
            target.push_str(query);
        }
        return forward_upstream(upstream, &target, request, state.max_body_bytes).await;
    }
    let root = state.resolve_root(raw_subpath)?;
    let entry = state.get_entry(&root).await?;
    let request = super::auth::enforce_body_limit(request, state.max_body_bytes).await?;
    let response = entry.service.handle(request).await;
    let (parts, body) = response.into_parts();
    Ok(Response::from_parts(parts, Body::new(body)))
}

fn is_hop_by_hop_header(name: &str) -> bool {
    matches!(
        name,
        "connection"
            | "keep-alive"
            | "proxy-connection"
            | "transfer-encoding"
            | "upgrade"
            | "te"
            | "trailer"
    )
}

fn skip_upstream_request_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    is_hop_by_hop_header(&lower)
        || matches!(
            lower.as_str(),
            "host" | "authorization" | "content-length" | "origin" | "referer" | "cookie"
        )
        || lower.starts_with("x-forwarded")
        || lower.starts_with("cf-")
        || lower.starts_with("cdn-")
        || lower == "x-real-ip"
}

fn skip_upstream_response_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    is_hop_by_hop_header(&lower) || lower == "content-length"
}

/// Forward an MCP Streamable HTTP request to a loopback upstream (e.g. Nexus)
/// and stream the response back. The caller's URL path key was already verified
/// by `handle_mcp`; any Authorization header from the caller is replaced by the
/// optional token configured for the upstream.
async fn forward_upstream(
    upstream: &UpstreamConfig,
    path_and_query: &str,
    request: Request,
    max_body_bytes: usize,
) -> Result<Response, StatusCode> {
    let request = super::auth::enforce_body_limit(request, max_body_bytes).await?;
    let (parts, body) = request.into_parts();
    let body_bytes = axum::body::to_bytes(body, max_body_bytes)
        .await
        .map_err(|_| StatusCode::PAYLOAD_TOO_LARGE)?;
    let connect_host = if upstream.host == "::1" {
        format!("[{}]:{}", upstream.host, upstream.port)
    } else {
        format!("{}:{}", upstream.host, upstream.port)
    };
    let stream = tokio::time::timeout(
        Duration::from_secs(10),
        tokio::net::TcpStream::connect(&connect_host),
    )
    .await
    .map_err(|_| StatusCode::GATEWAY_TIMEOUT)?
    .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    tokio::spawn(async move {
        let _ = connection.await;
    });

    let uri: hyper::Uri = format!("http://{}{}", upstream.authority, path_and_query)
        .parse()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut builder = hyper::Request::builder().method(parts.method).uri(uri);
    {
        let headers = builder
            .headers_mut()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
        for (name, value) in parts.headers.iter() {
            if skip_upstream_request_header(name.as_str()) {
                continue;
            }
            headers.append(name.clone(), value.clone());
        }
        headers.insert(
            hyper::header::HOST,
            upstream
                .authority
                .parse()
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        );
        if let Some(token) = &upstream.bearer_token {
            headers.insert(
                hyper::header::AUTHORIZATION,
                format!("Bearer {token}")
                    .parse()
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
            );
        }
    }
    let upstream_request = builder
        .body(Full::new(body_bytes))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let upstream_response = sender
        .send_request(upstream_request)
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let (uparts, ubody) = upstream_response.into_parts();
    let mut response_builder = Response::builder().status(uparts.status);
    {
        let headers = response_builder
            .headers_mut()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;
        for (name, value) in uparts.headers.iter() {
            if skip_upstream_response_header(name.as_str()) {
                continue;
            }
            headers.append(name.clone(), value.clone());
        }
    }
    response_builder
        .body(Body::from_stream(ubody.into_data_stream()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
