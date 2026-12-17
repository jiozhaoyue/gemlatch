# Fork 优势与上游对比

本页说明 `jiozhaoyue/gemlatch` 相对上游 [`DicSeek/gemlatch`](https://github.com/DicSeek/gemlatch) 的差异。原则是：**不破坏上游协议与工具语义**，只补上长期部署、多项目隔离与安全治理真正需要的能力。

## 能力对比

| 能力 | 上游 | 本 fork |
| --- | --- | --- |
| 配置方式 | CLI 参数 / 本地文件 | **外部 TOML**：`--config`、`GEMLATCH_CONFIG`、可执行文件旁、cwd；CLI 仍可覆盖 |
| 多项目工作区 | 单进程单 `--root`，或切换工作区 | **URL 路径沙盒路由**：`/mcp/<key>/<别名>/`；支持 `[workspaces.allowed]` 跨父目录映射、`deny` 黑名单、`idle_ttl_sec` 回收、`max_workspaces` 上限 |
| 上游 MCP 反代 | 无 | **0.7.3 起** `[upstreams.<name>]` 把 `/mcp/<key>/<name>` 转发至本机回环 MCP 上游（SSE 流式、可选 `token_file` 注入 Bearer、禁止转发调用方凭据） |
| 部署值脱敏 | 部分值靠近可执行文件 | 公开仓仅保留脱敏模版 `deploy/gemlatch.example.toml`，真实域名/路径/密钥只在本机配置 |
| 认证增强 | 路径密钥 | 额外支持**可选滚动 6 位验证码**（`?code=` 或自定义 header，过期即 401） |
| 自启 | 各平台脚本 | 内置 `autostart install/status/remove`，覆盖 Linux XDG、Termux boot、macOS LaunchAgent、Windows Run |
| 自启状态检测 | 仅看文件存在 | **0.7.2 起识别 `Hidden=true` / `X-GNOME-Autostart-enabled=false`** 并报告 `disabled` |
| 隧道托管 | 手动运行 ngrok / cloudflared | `[tunnel]` 由网关二进制托管子进程，异常退出退避重启 |
| 诊断端口 | `doctor` 默认固定 3006 | **0.7.2 起读取配置端口**，显式 `--port` 优先 |
| 发布矩阵 | Windows / Linux / macOS 三平台 | **七平台归档 + Termux**：win x86_64/aarch64、linux x86_64/aarch64、macOS x86_64/aarch64、android aarch64 |
| 文档 | 英文 README + 若干 docs | **中英文 README + MkDocs Material 文档站 + 操作手册** |
| systemd 依赖 | 不依赖 | 保持零 systemd 依赖；Linux 部署可自愿使用 `systemd --user` 获得开机未登录启动与崩溃自愈 |
| 安全模型 | 沙盒工具、写围栏、脱敏、回滚、只读根 | 完整继承，并新增 URL 级工作区隔离与 `deny` 黑名单 |

## 适合谁

- 需要把 Gemini 网页端当成**长期在线的本地 Coding Agent**，而不是一次性试验。
- 同时维护多个仓库，希望**一个网关、多条连接器、每条只读/只写边界清晰**。
- 使用 CachyOS / Arch 或其它 Linux 发行版，希望用 `systemd --user` 或声明式配置管理常驻服务。
- 需要把公网入口收敛到一套自托管网关，并保留审计、脱敏与回滚手段。

## 相对上游的兼容承诺

- MCP 工具集合、`allowlist.toml` 语义、`safe_patch` / `rollback_last` / 委派协议保持兼容。
- 新增能力默认关闭或向后兼容（例如 `[workspaces].url_routing` 默认 `false`，`[auth_code].enabled` 默认 `false`）。
- 安全修复优先合入 fork 主线，并在 [CHANGELOG.md](../CHANGELOG.md) 记录。

## 版本节奏

- `0.7.1`：外部配置、URL 工作区路由、滚动验证码、内置自启、隧道托管、七平台发布。
- `0.7.2`：修复 `doctor` 忽略配置端口、修复 `autostart status` 不识别 `Hidden=true`，新增文档站与操作手册。
