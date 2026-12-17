# GemLatch（个人 fork）

**把 Gemini 网页端变成你的本地 Coding Agent，以及给 Claude Code / Cursor / Antigravity 用的 0 等待子代理。**

这是 [`jiozhaoyue/gemlatch`](https://github.com/jiozhaoyue/gemlatch) 个人维护 fork（上游 [`DicSeek/gemlatch`](https://github.com/DicSeek/gemlatch)，GPL-3.0-only）。在完整保留上游单二进制、官方 MCP、沙盒补丁与回滚能力的基础上，本 fork 专注于**可部署性、安全边界、多仓库工作区与跨平台发布**。

## 这个 fork 解决什么问题

- **部署参数全部外置**：域名、端口、根目录、允许工作区、验证码全部进 `gemlatch.toml`，公开仓零个人配置。
- **一个网关托管多个项目沙盒**：`/mcp/<key>/<别名>/` 让每条 Gemini 连接器钉死在单个仓库目录，拒绝 `..` 与符号链接逃逸。
- **真正能长期常驻**：Linux 可交给 `systemd --user`（`Restart=always`），也可用内置 XDG/Termux/LaunchAgent/Windows Run 自启；隧道 `cloudflared` 由网关子进程守护。
- **安全默认值**：可选滚动验证码、敏感文件拒读与脱敏、`safe_patch` 写入围栏、外部只读根、原子快照与回滚。
- **七平台 + Termux 构建矩阵**：Windows x86_64/aarch64、Linux x86_64/aarch64、macOS x86_64/aarch64、Android/Termux aarch64。

## 文档站

- 在线文档：<https://jiozhaoyue.github.io/gemlatch/>
- 操作手册：[docs/operations-manual.md](docs/operations-manual.md)
- Fork 优势与上游对比：[docs/fork-advantages.md](docs/fork-advantages.md)
- 安装与快速开始：[docs/setup.md](docs/setup.md)
- 工具与配置参考：[docs/reference.md](docs/reference.md)
- 安全与跨平台：[docs/security-and-platform.md](docs/security-and-platform.md)

## 快速开始

```bash
# 1. 准备外置配置（不要提交真实域名、路径、密钥）
cp deploy/gemlatch.example.toml ~/.config/gemlatch/gemlatch.toml
# 编辑 host / port / root / [workspaces] / [tunnel]

# 2. 启动网关（会自动加载配置中的 tunnel 参数）
gemlatch --config ~/.config/gemlatch/gemlatch.toml

# 3. 自检与状态
gemlatch --config ~/.config/gemlatch/gemlatch.toml doctor --skip-cdp
curl -s http://127.0.0.1:3016/health
```

把公网 HTTPS 隧道地址拼成 `https://<你的域名>/mcp/<secret-key>/<别名>/`，在 Gemini 网页端 Developer Mode 中作为 Custom MCP App 添加；详情与多仓库白名单配置见[操作手册](docs/operations-manual.md)。

## 安全边界一览

| 能力 | 说明 |
| --- | --- |
| 工作区锁定 | 每条 URL 绑定单个仓库根；拒绝 `..`、反斜杠、绝对路径与符号链接逃逸 |
| 写围栏 | `allowlist.toml` 的 `allowed_write_globs` / `forbidden_paths` 约束 `safe_patch` |
| 敏感文件保护 | 默认拒读 `.env*`、`*.pem`、`*.key` 等，并对响应做模式脱敏 |
| 只读外部根 | `--read-root` / `read_roots` 为日志、模型目录等提供只读视图 |
| 快照与回滚 | 写入前原子快照，`rollback_last` 可恢复 |
| 可选验证码 | `[auth_code] enabled=true` 后所有 `/mcp` 请求须带滚动 6 位码 |

## 自启与托管

Linux 推荐 `systemd --user`（不依赖图形会话，崩溃自动重启），也可以使用内置自启：

```bash
gemlatch --config /path/to/gemlatch.toml autostart install
gemlatch --config /path/to/gemlatch.toml autostart status
gemlatch --config /path/to/gemlatch.toml autostart remove
```

> 0.7.2 起 `autostart status` 会识别 `Hidden=true` / `X-GNOME-Autostart-enabled=false` 并报告 `disabled`。

## 平台与构建

| 平台 | 架构 | 状态 |
| --- | --- | --- |
| Windows | x86_64 / aarch64 | 支持 |
| Linux | x86_64 / aarch64（musl 静态） | 支持 |
| macOS | x86_64 / aarch64 | 支持（可选测试） |
| Android / Termux | aarch64 | 支持 |

源码构建：

```bash
cargo build --release --locked
cargo test --bin gemlatch
```

## 与上游关系

- 上游：<https://github.com/DicSeek/gemlatch>（GPL-3.0-only）
- 本 fork 保持与上游的 MCP 协议、工具语义和配置模板兼容，新增能力与修复记录见 [CHANGELOG.md](CHANGELOG.md) 与 [Fork 优势](docs/fork-advantages.md)。
- 本 fork 由个人维护，非上游官方发行版。

## 许可

GPL-3.0-only，详见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)。
