**English** | [简体中文](README.zh-CN.md) · [在线文档](https://jiozhaoyue.github.io/gemlatch/)

# GemLatch — jiozhaoyue fork

[![CI](https://github.com/jiozhaoyue/gemlatch/actions/workflows/ci.yml/badge.svg)](https://github.com/jiozhaoyue/gemlatch/actions/workflows/ci.yml)
[![Docs](https://github.com/jiozhaoyue/gemlatch/actions/workflows/docs.yml/badge.svg)](https://jiozhaoyue.github.io/gemlatch/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

**把 Gemini 网页端变成你的本地 Coding Agent，或给 Claude Code / Cursor / Antigravity 当 0 等待子代理——单个 Rust 二进制、官方 MCP、外部配置、URL 级多仓库沙盒。**

本仓是 [`jiozhaoyue/gemlatch`](https://github.com/jiozhaoyue/gemlatch) 个人维护的 fork，上游为 [`DicSeek/gemlatch`](https://github.com/DicSeek/gemlatch)。保持上游 MCP 工具与协议兼容，重点补齐**可部署性、最小权限多仓库路由、安全默认值、自启与跨平台发布**。

## 为什么用这个 fork

- **部署参数全部外置**——`gemlatch.toml`（`--config`、`GEMLATCH_CONFIG`、可执行文件旁或 cwd）统一管理，CLI 参数可覆盖；真实域名、路径和密钥只留本机。
- **一个网关托管多个仓库沙盒**——`/mcp/<key>/<别名>/` 通过显式 `[workspaces.allowed]` 白名单把每条 Gemini 连接器钉死在单个仓库目录；支持 `deny` 黑名单、拒绝 `..` 与符号链接逃逸、空闲回收与工作区上限。
- **本机上游 MCP 反代（0.7.3）**——`[upstreams.<名称>]` 把 `/mcp/<key>/<名称>` 转发到本机回环 Streamable HTTP MCP 上游（SSE 流式回传），可选 `token_file` 在本机读取后注入 `Authorization: Bearer`；一个 Gemlatch URL 即可暴露上游全部工具（例如 Nexus），无需修改或 fork 上游。
- **真正能常驻**——内置 `autostart install|status|remove`（Linux XDG、Termux boot、macOS LaunchAgent、Windows Run）；`[tunnel]` 可选托管 `cloudflared` 子进程；Linux 还可交给 `systemd --user`（`Restart=always`）实现开机未登录启动与崩溃自愈。
- **安全默认值**——可选滚动验证码、敏感文件拒读与响应脱敏、`safe_patch` 写围栏、只读外部根、原子快照与 `rollback_last`。
- **七平台 + Termux 构建**——Windows x86_64/aarch64、Linux x86_64/aarch64（musl 静态）、macOS x86_64/aarch64、Android/Termux aarch64。
- **0.7.2 修复**——`doctor` 改为读取配置端口而非写死 3006；`autostart status` 识别 `Hidden=true` / `X-GNOME-Autostart-enabled=false` 并报告 `disabled`。
- **文档站**——完整操作手册与 fork 对比见 <https://jiozhaoyue.github.io/gemlatch/>。

## 文档导航

| 文档 | 内容 |
| --- | --- |
| [操作手册](docs/operations-manual.md) | 安装、配置参考、systemd/隧道、多仓库白名单、Gemini Web 接入、GitHub 远程 MCP、故障排查、安全清单 |
| [Fork 优势](docs/fork-advantages.md) | 与上游逐项对比 |
| [安装与快速开始](docs/setup.md) | 上游安装指南与 fork 补充 |
| [工具与配置参考](docs/reference.md) | 工具列表、`allowlist.toml`、写围栏、只读根、CAS、脱敏 |
| [安全与跨平台](docs/security-and-platform.md) | fork 安全增强与平台矩阵 |
| [委派指南](docs/delegate-guide.md) | Chrome CDP、`delegate`、批处理与蜂群模式 |

在线文档：<https://jiozhaoyue.github.io/gemlatch/>

## 快速开始

```bash
# 1. 准备外置配置（真实域名、路径、密钥不要提交进任何仓库）
cp deploy/gemlatch.example.toml ~/.config/gemlatch/gemlatch.toml
$EDITOR ~/.config/gemlatch/gemlatch.toml   # 填写 host / port / root / [workspaces] / [tunnel]

# 2. 启动网关（[tunnel] enabled = true 时自动托管隧道子进程）
gemlatch --config ~/.config/gemlatch/gemlatch.toml

# 3. 验证
gemlatch --config ~/.config/gemlatch/gemlatch.toml doctor --skip-cdp
curl -s http://127.0.0.1:3016/health
```

在 Gemini 网页端 [Developer Mode](https://gemini.google.com/devmode) 新建 Custom MCP App：

- 默认工作区：`https://<你的域名>/mcp/<secret-key>`
- 单仓库沙盒：`https://<你的域名>/mcp/<secret-key>/<别名>/`

注意：默认端点**不带尾斜杠**，别名端点以 `/` 结尾。不要在 `root` 或 `base_root` 指向 `$HOME` 或整个仓库父目录，仓库边界应通过别名显式列出。

## 安全模型

| 控制 | 行为 |
| --- | --- |
| 工作区边界 | 每条 URL 只解析到单个根目录；拒绝 `..`、反斜杠、绝对路径与符号链接逃逸 |
| 写围栏 | `allowlist.toml` 的 `allowed_write_globs` / `forbidden_paths` 约束 `safe_patch`；任务级 `--allow-write` / `--forbid-write` 只能进一步收窄 |
| 敏感文件 | 默认拒读 `.env*`、`*.pem`、`*.key` 等，响应内容模式脱敏 |
| 只读外部根 | `--read-root` / `read_roots` 提供日志、模型目录等只读视图 |
| 快照回滚 | 写入前原子快照，`rollback_last` 可恢复 |
| 可选验证码 | `[auth_code] enabled = true` 后所有 `/mcp` 请求须携带滚动 6 位码 |

开启后的 `shell_exec` 是**不受路径沙盒限制的操作系统 shell**，不是安全沙盒——请通过 `allowlist.toml` 预设、操作系统权限与工作区边界约束，不需要时直接关闭。

## 自启

Linux 推荐 `systemd --user`：

```ini
[Service]
ExecStart=/usr/bin/gemlatch --config %h/.config/gemlatch/gemlatch.toml
Restart=always
RestartSec=3

[Install]
WantedBy=default.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now gemlatch.service
loginctl enable-linger "$USER"
```

内置跨平台自启：

```bash
gemlatch --config /path/to/gemlatch.toml autostart install
gemlatch --config /path/to/gemlatch.toml autostart status
gemlatch --config /path/to/gemlatch.toml autostart remove
```

Linux 上 systemd 与 XDG 自启二选一，避免端口冲突。

## 构建与测试

```bash
cargo test --bin gemlatch
cargo build --release --locked
```

支持平台：Windows x86_64/aarch64、Linux x86_64/aarch64（musl 静态）、macOS x86_64/aarch64、Android/Termux aarch64。

## 与上游关系

- 上游：<https://github.com/DicSeek/gemlatch>（GPL-3.0-only）。
- fork 变更记录见 [CHANGELOG.md](CHANGELOG.md) 与 [Fork 优势](docs/fork-advantages.md)。
- 本 fork 为个人维护版本，不是上游官方发行版。

## 许可

GPL-3.0-only，详见 [LICENSE](LICENSE) 与 [NOTICE](NOTICE)。
