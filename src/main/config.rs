use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::AppResult;
use super::cli::Cli;

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 3006;
const DEFAULT_MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_IDLE_TTL_SEC: u64 = 3600;
const DEFAULT_MAX_WORKSPACES: usize = 16;
const DEFAULT_AUTH_TTL_SEC: u64 = 60;

#[derive(Debug, Clone)]
pub(super) struct AuthCodeSettings {
    pub enabled: bool,
    pub ttl_sec: u64,
    pub grace_steps: u64,
    pub query_param: String,
    pub header_name: String,
}

#[derive(Debug, Clone, Default)]
pub(super) struct WorkspacesConfig {
    pub url_routing: bool,
    pub base_root: Option<PathBuf>,
    pub allow_base_root_subpaths: bool,
    pub allowed: HashMap<String, PathBuf>,
    pub deny: Vec<PathBuf>,
    pub idle_ttl_sec: u64,
    pub max_workspaces: usize,
}

#[derive(Debug, Clone, Default)]
pub(super) struct TunnelConfig {
    pub enabled: bool,
    pub binary: String,
    pub config: Option<PathBuf>,
    pub name: String,
}

/// Loopback MCP upstream that a `/mcp/<key>/<name>` path forwards to.
/// Only `http://127.0.0.1|localhost|[::1]` is accepted; optional bearer token
/// is loaded from a file so the deployment config itself stays secret-free.
#[derive(Debug, Clone)]
pub(super) struct UpstreamConfig {
    pub host: String,
    pub port: u16,
    pub authority: String,
    pub base_path: String,
    pub bearer_token: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct GatewayConfig {
    pub config_source: Option<PathBuf>,
    pub host: String,
    pub port: u16,
    pub bind_non_loopback: bool,
    pub root: PathBuf,
    pub allowlist: PathBuf,
    pub key_file: PathBuf,
    pub enable_shell_exec: bool,
    pub enable_delegate: bool,
    pub unrestricted_fs: bool,
    pub enable_read_image: bool,
    pub read_roots: Vec<String>,
    pub allow_broad_read_root: bool,
    pub no_redact: bool,
    pub max_mcp_body_bytes: usize,
    pub allowed_hosts: Vec<String>,
    pub allowed_origins: Vec<String>,
    pub workspaces: WorkspacesConfig,
    pub upstreams: HashMap<String, UpstreamConfig>,
    pub auth_code: AuthCodeSettings,
    pub tunnel: TunnelConfig,
}

#[derive(Debug, Default, Deserialize)]
struct FileTunnel {
    enabled: Option<bool>,
    binary: Option<String>,
    config: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    host: Option<String>,
    port: Option<u16>,
    bind_non_loopback: Option<bool>,
    root: Option<String>,
    allowlist: Option<String>,
    key_file: Option<String>,
    enable_shell_exec: Option<bool>,
    enable_delegate: Option<bool>,
    unrestricted_fs: Option<bool>,
    enable_read_image: Option<bool>,
    read_roots: Option<Vec<String>>,
    allow_broad_read_root: Option<bool>,
    no_redact: Option<bool>,
    max_mcp_body_bytes: Option<usize>,
    allowed_hosts: Option<Vec<String>>,
    allowed_origins: Option<Vec<String>>,
    #[serde(default)]
    workspaces: FileWorkspaces,
    #[serde(default)]
    auth_code: FileAuthCode,
    #[serde(default)]
    tunnel: FileTunnel,
    #[serde(default)]
    upstreams: HashMap<String, FileUpstream>,
}

#[derive(Debug, Default, Deserialize)]
struct FileUpstream {
    url: Option<String>,
    token_file: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct FileWorkspaces {
    url_routing: Option<bool>,
    base_root: Option<String>,
    allow_base_root_subpaths: Option<bool>,
    allowed: Option<HashMap<String, String>>,
    deny: Option<Vec<String>>,
    idle_ttl_sec: Option<u64>,
    max_workspaces: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
struct FileAuthCode {
    enabled: Option<bool>,
    ttl_sec: Option<u64>,
    grace_steps: Option<u64>,
    query_param: Option<String>,
    header_name: Option<String>,
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn expand_tilde(raw: &str) -> PathBuf {
    if raw == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from("~"));
    }
    for prefix in ["~/", "~\\"] {
        if let Some(rest) = raw.strip_prefix(prefix)
            && let Some(home) = home_dir()
        {
            return home.join(rest);
        }
    }
    PathBuf::from(raw)
}

fn resolve_config_path(raw: &str, config_dir: &Path) -> PathBuf {
    let expanded = expand_tilde(raw.trim());
    if expanded.is_absolute() {
        expanded
    } else {
        config_dir.join(expanded)
    }
}

fn resolve_cli_path(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    let expanded = expand_tilde(text.as_ref());
    if expanded.is_absolute() {
        expanded
    } else {
        std::path::absolute(&expanded).unwrap_or(expanded)
    }
}

fn resolve_cli_or_config(
    cli_value: Option<&Path>,
    file_value: Option<&String>,
    config_dir: &Path,
) -> Option<PathBuf> {
    cli_value
        .map(resolve_cli_path)
        .or_else(|| file_value.map(|raw| resolve_config_path(raw, config_dir)))
}

fn discover_config(cli_path: Option<&Path>, exe_dir: &Path) -> io::Result<Option<PathBuf>> {
    if let Some(path) = cli_path {
        let path = resolve_cli_path(path);
        if !path.is_file() {
            return Err(io::Error::other(format!(
                "config file not found: {}",
                path.display()
            )));
        }
        return Ok(Some(path));
    }
    if let Some(raw) = std::env::var_os("GEMLATCH_CONFIG") {
        let path = resolve_cli_path(Path::new(&raw));
        if !path.is_file() {
            return Err(io::Error::other(format!(
                "GEMLATCH_CONFIG file not found: {}",
                path.display()
            )));
        }
        return Ok(Some(path));
    }
    let exe_candidate = exe_dir.join("gemlatch.toml");
    if exe_candidate.is_file() {
        return Ok(Some(exe_candidate));
    }
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_candidate = cwd.join("gemlatch.toml");
        if cwd_candidate.is_file() {
            return Ok(Some(cwd_candidate));
        }
    }
    Ok(None)
}

fn parse_upstream_url(raw: &str) -> io::Result<(String, u16, String, String)> {
    let rest = raw
        .trim()
        .strip_prefix("http://")
        .ok_or_else(|| io::Error::other("upstream url must start with http://"))?;
    let (authority, base_path) = match rest.split_once('/') {
        Some((authority, path)) => (authority.to_owned(), format!("/{}", path)),
        None => (rest.to_owned(), "/".to_owned()),
    };
    if authority.is_empty() || authority.contains('@') || authority.chars().any(char::is_whitespace)
    {
        return Err(io::Error::other("invalid upstream url authority"));
    }
    let (host, port) = if let Some(stripped) = authority.strip_prefix('[') {
        let end = stripped
            .find(']')
            .ok_or_else(|| io::Error::other("invalid upstream IPv6 authority"))?;
        let host = stripped[..end].to_owned();
        let remainder = &stripped[end + 1..];
        let port = if let Some(raw_port) = remainder.strip_prefix(':') {
            raw_port
                .parse::<u16>()
                .map_err(|_| io::Error::other("invalid upstream port"))?
        } else if remainder.is_empty() {
            80
        } else {
            return Err(io::Error::other("invalid upstream IPv6 authority"));
        };
        (host, port)
    } else if let Some((host, raw_port)) = authority.rsplit_once(':') {
        if host.contains(':') {
            return Err(io::Error::other("invalid upstream authority"));
        }
        let port = raw_port
            .parse::<u16>()
            .map_err(|_| io::Error::other("invalid upstream port"))?;
        (host.to_owned(), port)
    } else {
        (authority.clone(), 80)
    };
    if !matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
        return Err(io::Error::other(
            "upstream host must be loopback (127.0.0.1, localhost, or [::1])",
        ));
    }
    let base_path = if base_path.is_empty() {
        "/".to_owned()
    } else {
        base_path
    };
    Ok((host, port, authority, base_path))
}

pub(super) fn load_gateway_config(cli: &Cli, exe_dir: &Path) -> AppResult<GatewayConfig> {
    let config_path = discover_config(cli.config.as_deref(), exe_dir)?;
    let (file_cfg, config_dir) = if let Some(path) = &config_path {
        let text = std::fs::read_to_string(path)?;
        let parsed: FileConfig = toml::from_str(&text).map_err(|error| {
            io::Error::other(format!("invalid config {}: {error}", path.display()))
        })?;
        let dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        (parsed, dir)
    } else {
        (FileConfig::default(), Path::new(".").to_path_buf())
    };

    let host = cli
        .host
        .clone()
        .or_else(|| file_cfg.host.clone())
        .unwrap_or_else(|| DEFAULT_HOST.to_owned());
    let port = cli.port.or(file_cfg.port).unwrap_or(DEFAULT_PORT);
    let bind_non_loopback = file_cfg.bind_non_loopback.unwrap_or(false);

    let root = resolve_cli_or_config(cli.root.as_deref(), file_cfg.root.as_ref(), &config_dir)
        .unwrap_or_default();

    let allowlist = resolve_cli_or_config(
        cli.allowlist.as_deref(),
        file_cfg.allowlist.as_ref(),
        &config_dir,
    )
    .unwrap_or_else(|| exe_dir.join("allowlist.toml"));

    let key_file = resolve_cli_or_config(
        cli.key_file.as_deref(),
        file_cfg.key_file.as_ref(),
        &config_dir,
    )
    .unwrap_or_else(|| exe_dir.join("secret.key"));

    let mut read_roots = file_cfg.read_roots.unwrap_or_default();
    read_roots.extend(cli.read_roots.iter().cloned());

    let mut allowed = HashMap::new();
    if let Some(entries) = file_cfg.workspaces.allowed {
        for (alias, raw) in entries {
            allowed.insert(alias, resolve_config_path(&raw, &config_dir));
        }
    }
    let deny = file_cfg
        .workspaces
        .deny
        .unwrap_or_default()
        .into_iter()
        .map(|raw| resolve_config_path(&raw, &config_dir))
        .collect();

    let base_root = file_cfg
        .workspaces
        .base_root
        .as_deref()
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
        .map(|raw| resolve_config_path(raw, &config_dir));

    let idle_ttl_sec = file_cfg
        .workspaces
        .idle_ttl_sec
        .unwrap_or(DEFAULT_IDLE_TTL_SEC);
    let max_workspaces = file_cfg
        .workspaces
        .max_workspaces
        .unwrap_or(DEFAULT_MAX_WORKSPACES)
        .max(1);

    let workspaces = WorkspacesConfig {
        url_routing: file_cfg.workspaces.url_routing.unwrap_or(false),
        base_root,
        allow_base_root_subpaths: file_cfg.workspaces.allow_base_root_subpaths.unwrap_or(true),
        allowed,
        deny,
        idle_ttl_sec,
        max_workspaces,
    };

    let mut upstreams = HashMap::new();
    let mut upstream_entries: Vec<(String, FileUpstream)> =
        file_cfg.upstreams.into_iter().collect();
    upstream_entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, raw) in upstream_entries {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(io::Error::other(format!("invalid upstream name: {name}")).into());
        }
        if workspaces.allowed.contains_key(&name) {
            return Err(io::Error::other(format!(
                "upstream name conflicts with workspace alias: {name}"
            ))
            .into());
        }
        let raw_url = raw
            .url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| io::Error::other(format!("upstreams.{name}.url is required")))?;
        let (host, port, authority, base_path) = parse_upstream_url(raw_url)?;
        let bearer_token = match raw
            .token_file
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(raw_token_file) => {
                let token_path = resolve_config_path(raw_token_file, &config_dir);
                let token = std::fs::read_to_string(&token_path).map_err(|error| {
                    io::Error::other(format!(
                        "failed to read upstreams.{name}.token_file {}: {error}",
                        token_path.display()
                    ))
                })?;
                let token = token.trim().to_owned();
                if token.is_empty() {
                    return Err(
                        io::Error::other(format!("upstreams.{name}.token_file is empty")).into(),
                    );
                }
                Some(token)
            }
            None => None,
        };
        upstreams.insert(
            name,
            UpstreamConfig {
                host,
                port,
                authority,
                base_path,
                bearer_token,
            },
        );
    }

    let auth_ttl_sec = file_cfg.auth_code.ttl_sec.unwrap_or(DEFAULT_AUTH_TTL_SEC);
    if auth_ttl_sec == 0 {
        return Err(io::Error::other("auth_code.ttl_sec must be >= 1").into());
    }
    let auth_code = AuthCodeSettings {
        enabled: file_cfg.auth_code.enabled.unwrap_or(false),
        ttl_sec: auth_ttl_sec,
        grace_steps: file_cfg.auth_code.grace_steps.unwrap_or(0),
        query_param: file_cfg
            .auth_code
            .query_param
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "code".to_owned()),
        header_name: file_cfg
            .auth_code
            .header_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "x-gemlatch-code".to_owned())
            .to_ascii_lowercase(),
    };

    Ok(GatewayConfig {
        config_source: config_path,
        host,
        port,
        bind_non_loopback,
        root,
        allowlist,
        key_file,
        enable_shell_exec: cli.enable_shell_exec || file_cfg.enable_shell_exec.unwrap_or(false),
        enable_delegate: cli.enable_delegate || file_cfg.enable_delegate.unwrap_or(false),
        unrestricted_fs: cli.unrestricted_fs || file_cfg.unrestricted_fs.unwrap_or(false),
        enable_read_image: cli.enable_read_image || file_cfg.enable_read_image.unwrap_or(false),
        read_roots,
        allow_broad_read_root: cli.allow_broad_read_root
            || file_cfg.allow_broad_read_root.unwrap_or(false),
        no_redact: cli.no_redact || file_cfg.no_redact.unwrap_or(false),
        max_mcp_body_bytes: file_cfg
            .max_mcp_body_bytes
            .unwrap_or(DEFAULT_MAX_BODY_BYTES)
            .max(1024),
        allowed_hosts: file_cfg.allowed_hosts.unwrap_or_default(),
        allowed_origins: file_cfg.allowed_origins.unwrap_or_default(),
        workspaces,
        upstreams,
        auth_code,
        tunnel: TunnelConfig {
            enabled: file_cfg.tunnel.enabled.unwrap_or(false),
            binary: file_cfg
                .tunnel
                .binary
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "cloudflared".to_owned()),
            config: file_cfg
                .tunnel
                .config
                .as_deref()
                .map(str::trim)
                .filter(|raw| !raw.is_empty())
                .map(|raw| resolve_config_path(raw, &config_dir)),
            name: file_cfg
                .tunnel
                .name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "gemlatch-named".to_owned()),
        },
    })
}
