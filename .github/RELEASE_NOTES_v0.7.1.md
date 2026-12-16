# GemLatch v0.7.1

## 简体中文

**GemLatch v0.7.1（个人 fork）正式发布**：在上游 v0.7.0 蜂群模式能力之上，补齐更安全的部署与跨平台运行时能力。

### 主要变更

- **外部配置、零硬编码**：`gemlatch --config gemlatch.toml`（或 `GEMLATCH_CONFIG` / 可执行文件旁 / cwd）统一加载 host、port、root、allowlist、key_file、能力开关、`[workspaces]`、`[auth_code]`、`[tunnel]` 等全部部署参数；CLI 参数可覆盖；公开仓仅提供脱敏示例 `deploy/gemlatch.example.toml`。
- **URL 多工作区沙盒路由**：单二进制支持 `/mcp/<key>/<subpath>/`，`base_root` 子路径、`[workspaces.allowed]` 别名跨父目录映射、`deny` 黑名单、路径穿越与符号链接逃逸拒绝；独立工作区服务与文件锁、空闲 TTL 回收、`max_workspaces` 上限。
- **可选滚动验证码**：`[auth_code] enabled=true` 后所有 `/mcp` 请求需携带当前 6 位码（`?code=` 或配置 header），过期/缺失拒绝并返回 401；本地用 `gemlatch --config gemlatch.toml code` 读取当前码与剩余秒数。
- **内置登录自启（无 systemd 依赖）**：`gemlatch autostart install|status|remove`，按平台写入 Linux XDG autostart、Termux `~/.termux/boot`、macOS LaunchAgent、Windows `HKCU\...\Run`。
- **隧道托管**：`[tunnel] enabled=true` 时由网关进程托管并自动重启 `cloudflared tunnel` 子进程。
- **内存与空闲回收**：空闲工作区定时回收并在 glibc Linux 调用 `malloc_trim(0)`。
- **七平台发布产物**：Windows (x86_64/aarch64)、Linux (x86_64/aarch64)、macOS (aarch64/x86_64)、Android/Termux (aarch64)。

### 安装

下载对应平台归档并校验 `SHA256SUMS.txt`；Linux/macOS 解压后运行 `./gemlatch --config deploy/gemlatch.example.toml`；Windows 双击 `start.bat`；Android/Termux 解压后运行 `./gemlatch`。

---

## English

**GemLatch v0.7.1 (personal fork) release**: based on upstream v0.7.0 Swarm Mode, adding safer deployment and cross-platform runtime features.

- **External configuration, no hardcoded deployment values**: `--config gemlatch.toml` (or `GEMLATCH_CONFIG`, beside the executable, or cwd) for host/port/root/allowlist/key_file/capabilities/`[workspaces]`/`[auth_code]`/`[tunnel]`; CLI flags override; only sanitized `deploy/gemlatch.example.toml` is public.
- **URL path-scoped multi-workspace routing**: `/mcp/<key>/<subpath>/` with `base_root` subpaths, `[workspaces.allowed]` alias mapping across parent directories, `deny` blacklist, traversal and symlink-escape rejection; per-workspace services, file locks, idle TTL eviction and `max_workspaces`.
- **Optional rolling local auth code**: with `[auth_code] enabled=true`, every `/mcp` request requires the current six-digit code (`?code=` or configured header); missing/expired returns 401. Read it locally with `gemlatch --config gemlatch.toml code`.
- **Built-in login autostart (no systemd)**: `gemlatch autostart install|status|remove` writes Linux XDG autostart, Termux `~/.termux/boot`, macOS LaunchAgent, or Windows `HKCU\...\Run`.
- **Supervised tunnel child**: `[tunnel] enabled=true` lets the gateway supervise `cloudflared tunnel --config ... run <name>`.
- **Memory**: idle workspaces reaped by timer; glibc Linux `malloc_trim(0)`.
- **Seven-platform artifacts**: Windows (x86_64/aarch64), Linux (x86_64/aarch64), macOS (aarch64/x86_64), Android/Termux (aarch64).
