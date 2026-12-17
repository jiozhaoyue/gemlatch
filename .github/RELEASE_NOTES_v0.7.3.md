# GemLatch v0.7.3

## 简体中文

**GemLatch v0.7.3（个人 fork）**：新增 upstream MCP 反向代理，一个 URL 统一接入本机 MCP 上游。

### 主要变更

- **`[upstreams.<name>]` 上游转发**：`/mcp/<key>/<name>`（可带子路径）转发到本机回环 Streamable HTTP MCP 上游（仅接受 `http://127.0.0.1`、`localhost`、`[::1]`），响应（含 SSE）流式透传。
- **凭据只在本机**：可选 `token_file` 在启动时读取，转发时注入 `Authorization: Bearer <token>`；调用方的 `Authorization`、`Origin`、`Cookie`、转发头不转发；上游名称与 `[workspaces.allowed]` 别名冲突或 URL 非回环时拒绝启动。
- **用途**：Gemini 自定义 MCP 应用只填一条 Gemlatch URL 即可用上游全部工具（例如 Nexus 的 338 工具与 `nexus_run_script`），无需修改上游、无需额外反向代理进程。

### 示例

```toml
[upstreams.nexus]
url = "http://127.0.0.1:8787/mcp"
token_file = "/home/user/.config/gemlatch/nexus.token"
```

访问 `https://<gemlatch-domain>/mcp/<key>/nexus`。

---

## English

**GemLatch v0.7.3 (personal fork)**: adds upstream MCP reverse proxying so one URL exposes a local MCP upstream.

- **`[upstreams.<name>]`**: forwards `/mcp/<key>/<name>` (and optional subpaths) to a loopback Streamable HTTP MCP upstream (`http://127.0.0.1`, `localhost`, `[::1]` only), streaming responses including SSE.
- **Local-only credentials**: optional `token_file` is read at startup and injected as `Authorization: Bearer <token>`; caller `Authorization`, `Origin`, `Cookie`, forwarding headers are never forwarded. Startup fails on alias conflicts or non-loopback URLs.
- **Use case**: point a Gemini Custom MCP App at a single Gemlatch URL to expose all upstream tools (e.g. Nexus's 338 tools and `nexus_run_script`) without modifying the upstream or running a separate reverse proxy.
