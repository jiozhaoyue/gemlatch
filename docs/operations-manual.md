# 操作手册

本手册覆盖本 fork 的安装、配置、常驻托管、多仓库白名单、Gemini Web 接入、GitHub 远程 MCP 配合、安全基线、日常运维与故障排查。适用于 Linux（含 CachyOS / Arch）、Windows、macOS 与 Termux。

---

## 1. 架构总览

```text
Gemini Web (Developer Mode / Custom MCP App)
        │  HTTPS
        ▼
Cloudflare Named Tunnel（或 ngrok 等公网 HTTPS）
        │
        ▼
gemlatch（单二进制，默认 127.0.0.1:3016）
  ├─ /mcp/<secret-key>                  → root 默认工作区
  ├─ /mcp/<secret-key>/<别名>/          → [workspaces.allowed] 显式映射的单个仓库
  ├─ 鉴权：路径密钥 + 可选滚动验证码
  ├─ MCP 工具：workspace_snapshot / code_outline / code_search / batch_read /
  │           safe_patch / scoped_exec / shell_exec / rollback_last ...
  └─ [tunnel] enabled 时托管 cloudflared 子进程
```

核心原则：

1. **一条 URL = 一个工作区根**。不要把 `root` 或 `base_root` 指向整个 `$HOME` 或整个仓库父目录。
2. **配置外置**。真实域名、路径、密钥只在本机 `gemlatch.toml` / `secret.key`，不进公开仓。
3. **最小权限**。只给 Gemini 当前任务真正需要的仓库别名；读多写少的仓库用独立只读实例或写围栏收窄。

---

## 2. 前置条件

- 个人 Google 账号（18+），Gemini 界面语言设为 **English (United States)**，开启 **Gemini Apps Activity / History**，并已出现 `Developer Mode` 入口。
- 一个公网 HTTPS 隧道（Cloudflare Named Tunnel 或 ngrok），将域名指向 `http://127.0.0.1:<port>`。
- 可用的本机 `gemlatch` 二进制（Release、源码构建或发行版封装）。

> Gemini 网页端不接受 `localhost` 或旧式 SSE；需要一个公网 HTTPS 的 Streamable HTTP MCP 端点。

---

## 3. 安装

### 3.1 发行版 / 预编译包

从 [Releases](https://github.com/jiozhaoyue/gemlatch/releases) 下载对应平台归档，解压后运行 `gemlatch --version`。务必通过发行版包管理器或受控 PKGBUILD 安装，避免散装二进制。

### 3.2 从源码构建

```bash
git clone https://github.com/jiozhaoyue/gemlatch.git
cd gemlatch
cargo test --bin gemlatch
cargo build --release --locked
```

### 3.3 首次初始化配置

```bash
sudo install -Dm755 target/release/gemlatch /usr/local/bin/gemlatch
mkdir -p ~/.config/gemlatch
cp deploy/gemlatch.example.toml ~/.config/gemlatch/gemlatch.toml
chmod 600 ~/.config/gemlatch/gemlatch.toml
```

`secret.key` 在首次启动时自动生成（权限 `0600`）；如需使用已有密钥，在配置中设置 `key_file`。

---

## 4. 配置说明（gemlatch.toml）

常用字段：

| 字段 | 说明 |
| --- | --- |
| `host` / `port` | 监听地址与端口；默认 `127.0.0.1:3006`，示例部署常用 `3016` |
| `bind_non_loopback` | 是否允许非回环监听，默认 `false` |
| `root` | 默认工作区（`/mcp/<key>` 端点使用），建议指向一个专用、干净目录或单一仓库 |
| `allowlist` / `key_file` | allowlist 与密钥路径，相对路径按配置文件目录解析 |
| `enable_shell_exec` | 是否暴露 `shell_exec` 工具 |
| `unrestricted_fs` | 跨目录/绝对路径访问，默认关闭，不建议开启 |
| `enable_read_image` / `read_roots` | 启用图片读取与只读外部根 |
| `max_mcp_body_bytes` | MCP 请求体上限 |
| `allowed_hosts` / `allowed_origins` | Host / Origin 白名单；留空使用内置默认（Gemini Web + 本地回环） |
| `[workspaces].url_routing` | 开启 `/mcp/<key>/<子路径或别名>/` 路由 |
| `[workspaces].base_root` | 子路径路由的父目录；建议与白名单二选一，或留空禁用子路径 |
| `[workspaces].allow_base_root_subpaths` | 是否允许未在白名单中的 `base_root` 子路径；建议 `false` |
| `[workspaces].allowed` | **显式别名白名单**：`别名 = "绝对路径"` |
| `[workspaces].deny` | 黑名单目录，命中自身、子目录或父目录即拒绝 |
| `idle_ttl_sec` / `max_workspaces` | 空闲工作区回收时间与上限 |
| `[auth_code]` | 可选滚动验证码；启用后所有 `/mcp` 请求必须带当前码 |
| `[tunnel]` | 可选隧道子进程托管：`enabled`、`binary`、`config`、`name` |

### 4.1 多仓库白名单推荐配置

```toml
host = "127.0.0.1"
port = 3016
bind_non_loopback = false

# 默认端点（/mcp/<key>）只给一个明确的工作区，不要指向整个父目录
root = "/home/you/workspace/ops"
allowlist = "/home/you/.config/gemlatch/allowlist.toml"
key_file = "/home/you/.config/gemlatch/secret.key"

enable_shell_exec = true
enable_delegate = false
unrestricted_fs = false
enable_read_image = false
read_roots = []
no_redact = false

[workspaces]
url_routing = true
# 关闭通配子路径：只允许下面显式列出的别名
base_root = ""
allow_base_root_subpaths = false
deny = [
  "/home/you/workspace/private-runtime-instance",
  "/home/you/.config",
  "/home/you/.ssh",
]
idle_ttl_sec = 3600
max_workspaces = 16

[workspaces.allowed]
"project-a" = "/home/you/code/project-a"
"project-b" = "/home/you/code/project-b"
# 只读用途可另行指向文档/日志目录；写权限由 allowlist 写围栏统一约束

[auth_code]
enabled = false
ttl_sec = 60
grace_steps = 0
query_param = "code"
header_name = "X-Gemlatch-Code"

[tunnel]
enabled = true
binary = "cloudflared"
config = "/home/you/.cloudflared/config.yml"
name = "gemlatch-named"
```

> 注意：`/mcp/<key>`（无尾斜杠）是默认端点；`/mcp/<key>/` 带尾斜杠返回 404 属于路由约定。别名 URL 为 `https://<域名>/mcp/<key>/<别名>/`。

### 4.2 写入围栏

在 `allowlist.toml` 中：

```toml
allowed_write_globs = []
forbidden_paths = []
```

- `allowed_write_globs` 为空表示**不额外收窄**；非空时 `safe_patch` 只能写匹配路径。
- `forbidden_paths` 优先级高于允许规则；建议至少禁止运行时目录与敏感文件：

```toml
allowed_write_globs = ["src/**", "docs/**", "README*.md"]
forbidden_paths = [".git/**", ".mcp-trash/**", ".env*", "**/*.key", "**/*.pem"]
```

- 写围栏只约束 `safe_patch`；`scoped_exec` / `shell_exec` 以网关运行用户的 OS 权限执行，需配合 `allowlist` 预设与 `[redaction]` 使用。

### 4.1 上游 MCP 转发（`[upstreams]`）

把某个本机回环 MCP 上游（例如 Nexus 的 `http://127.0.0.1:8787/mcp`）挂到 Gemlatch 的路径密钥之下：

```toml
[upstreams.nexus]
url = "http://127.0.0.1:8787/mcp"   # 仅允许 127.0.0.1 / localhost / [::1]
token_file = "/home/you/.config/gemlatch/nexus.token"  # 可选，启动时读取
```

- Gemini 访问 `https://<你的域名>/mcp/<gemlatch-key>/nexus`（可再带子路径）即转发到上游 `/mcp`；响应（含 SSE）流式透传，MCP 会话与协议头保持不变。
- 上游 `token_file` 内容会作为 `Authorization: Bearer <token>` 注入；调用方的 `Authorization`、`Cookie`、`Origin`、`Referer`、`X-Forwarded-*`、`CF-*` 不转发。上游 token 只在本机。
- 启动校验：`url` 必须是回环 `http://`；名称只允许字母/数字/`-`/`_`，且不得与 `[workspaces.allowed]` 别名重名；`token_file` 缺失或为空则拒绝启动。
- 路径优先于文件系统工作区解析：命中 `[upstreams]` 名称的请求不再按目录解析；未命中仍走原有工作区白名单。

---

## 5. 常驻自启与隧道

### 5.1 Linux 推荐：systemd 用户服务

```ini
[Unit]
Description=GemLatch MCP gateway for Gemini Web
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/bin/gemlatch --config %h/.config/gemlatch/gemlatch.toml
Restart=always
RestartSec=3
KillMode=mixed
TimeoutStopSec=10

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now gemlatch.service
loginctl enable-linger "$USER"   # 未登录桌面也能开机启动
systemctl --user status gemlatch.service
```

优点：不依赖图形会话、崩溃自动拉起；`[tunnel] enabled=true` 时 `cloudflared` 作为子进程由网关托管，异常退出自动退避重启。

### 5.2 内置跨平台自启

```bash
gemlatch --config ~/.config/gemlatch/gemlatch.toml autostart install
gemlatch --config ~/.config/gemlatch/gemlatch.toml autostart status
gemlatch --config ~/.config/gemlatch/gemlatch.toml autostart remove
```

- Linux 写入 `~/.config/autostart/gemlatch-gateway.desktop`。
- 若文件出现 `Hidden=true` 或 `X-GNOME-Autostart-enabled=false`，0.7.2 的 `status` 会明确报告 `disabled` 及原因。
- 与 systemd 服务二选一，避免双实例抢端口。

### 5.3 健康检查

```bash
curl -s http://127.0.0.1:3016/health
```

返回 JSON 中包含 `status`、`version`、`tools`、`root`、`fs_mode`、`shell_exec`、`redaction` 等字段。

---

## 6. 接入 Gemini Web

1. 确认 Gemini 账号为个人账号、界面语言 English (US)、已开启 History。
2. 打开 <https://gemini.google.com/devmode>（或设置中的 Developer Mode）。
3. 新建 Custom MCP App，填入：
   - 默认工作区：`https://<域名>/mcp/<secret-key>`
   - 单仓库：`https://<域名>/mcp/<secret-key>/<别名>/`
4. 协议选择 Streamable HTTP，保存后应看到工具列表（默认 8 个；启用 `shell_exec` 为 9 个）。
5. 在新对话首条消息用 `@<应用名>` 激活工具；同一对话后续无需重复。
6. 升级后若工具 schema 变化，回到 Developer Mode 刷新并重新保存一次 Custom App。

> 每个仓库建议单独建一条 Custom App（如 `@gl-project-a`），这样连接器自身就把目录边界钉死；不要把整个仓库父目录配成默认端点。

---

## 7. 配合 GitHub 远程 MCP（查看全部 GitHub 仓库）

Gemini Web 的 Custom Apps 要求公网 HTTPS MCP；认证以 OAuth 2.1 为主，**表单里没有静态 PAT 输入框**。

### 7.1 官方远程 MCP + OAuth App（步骤）

1. 在 Gemini：`Settings → Connected Apps → Custom apps → Add a custom app`。
2. 填入 GitHub 官方远程 MCP 地址：`https://api.githubcopilot.com/mcp/`（只读可用只读端点，按官方当前文档填写）。
3. 复制 Gemini 给出的 Redirect URI（形如 `https://oauth-redirect.googleusercontent.com/r/...`）。
4. 在 GitHub：`Settings → Developer settings → OAuth Apps → New OAuth App`，回调地址粘贴上一步 Redirect URI，记下 Client ID，并生成 Client Secret。
5. 回到 Gemini 连接表单，在高级选项填入 Client ID / Client Secret，完成 OAuth 授权。
6. 该 OAuth App 授权通常为账号级 `repo` 范围，无法做到单仓细粒度；如需限制仓库，使用**专用 GitHub 账号**并只对其开放目标仓库的协作者权限。
7. 已知限制：`.github/workflows/*` 写入可能因缺少 `workflow` scope 失败，需要本机/带 `workflow` 权限的 `gh` 推送。

### 7.2 更细粒度的选择

若要按仓库最小权限控制，可用专用网关把 Gemini 的 OAuth 转换为 Fine-grained PAT 再转发给 GitHub MCP（本仓不内置该代理，需另行部署）。Fine-grained PAT 建议：

- Contents: Read（仅改代码时 Read & write）
- Pull requests: Read & write
- Issues: Read & write
- Actions / Checks: Read
- Metadata: Read
- Workflows、Administration、Secrets、Packages：不授予

---

## 8. 日常运维

| 操作 | 命令 |
| --- | --- |
| 诊断网关 / 隧道 / CDP | `gemlatch --config <cfg> doctor` |
| 仅查网关与隧道 | `gemlatch --config <cfg> doctor --skip-cdp` |
| 查看当前验证码 | `gemlatch --config <cfg> code` |
| 查看网关工作区 | `curl -s http://127.0.0.1:3016/health` |
| 热切换默认工作区 | `gemlatch workspace set <dir>` |
| 任务状态 | `gemlatch task status --port 3016` |
| 自启状态 | `gemlatch --config <cfg> autostart status` |
| 服务日志 | `journalctl --user -u gemlatch.service -f` |

### 升级流程

1. 拉取新版本并构建/安装（发行版包管理器或 PKGBUILD）。
2. 备份旧配置：`cp ~/.config/gemlatch/gemlatch.toml{,.bak}`。
3. 重启服务：`systemctl --user restart gemlatch.service`。
4. 验证 `/health` 与公网 `initialize` 返回 200。
5. 如工具 schema 变化，刷新 Gemini Custom App。

### 回滚

- 二进制回滚后重启服务；恢复配置备份。
- `[auth_code]` 关闭时可随时移除查询参数。
- 删除临时添加的别名即可立即收回对应仓库访问。

---

## 9. 故障排查

| 现象 | 排查路径 |
| --- | --- |
| 公网返回 **530** | Cloudflare 源站不可达：先查 `systemctl --user status gemlatch.service`、`ss -tlnp \| grep 3016`、`pgrep -af 'gemlatch\|cloudflared'`；网关未起时隧道子进程也会消失 |
| 开机后网关没起 | `systemctl --user is-enabled gemlatch.service`、`loginctl show-user "$USER" -p Linger`；若用 XDG 自启，检查 `.desktop` 是否有 `Hidden=true` 并用 `autostart status` 确认 |
| `doctor` 报了错误端口 | 0.7.2 起默认读取配置端口；旧版请显式加 `--port 3016` |
| 公网 **404** | 检查 URL 是否误带尾斜杠（默认端点 `/mcp/<key>` 无斜杠）；别名是否在 `[workspaces.allowed]` 中；是否命中 `deny` |
| 公网 **401** | 启用 `[auth_code]` 时需带当前 `?code=`；检查 `secret.key` 是否匹配 |
| 写入被拒 | 检查 `allowlist.toml` 的 `allowed_write_globs` 与 `forbidden_paths`，以及是否被任务级 `--forbid-write` 限制 |
| Gemini 不调用工具 | 新对话首条消息需要 `@<应用名>`；Developer Mode 中重新保存一次 Custom App 刷新 schema |

---

## 10. 安全基线清单

- [ ] `gemlatch.toml` 与 `secret.key` 不入公开仓，权限 `0600`。
- [ ] `root` 与 `base_root` 不指向 `$HOME` 或仓库总目录；`allow_base_root_subpaths = false`。
- [ ] 每个仓库一条别名连接器；`deny` 覆盖运行实例目录、`.config`、`.ssh` 等。
- [ ] `unrestricted_fs = false`；仅在确有需要时开启 `enable_shell_exec`。
- [ ] `allowlist.toml` 配置写围栏与敏感文件拒读；默认启用 `[redaction]`。
- [ ] 公网入口走 HTTPS 隧道，定期轮换 `secret.key`；高敏感环境启用 `[auth_code]`。
- [ ] 定期更新依赖与二进制，关注 [CHANGELOG.md](../CHANGELOG.md)。
