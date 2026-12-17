# GemLatch v0.7.2

## 简体中文

**GemLatch v0.7.2（个人 fork）**：修复运维子命令的端口与检测盲区，并新增完整文档站与操作手册。

### 主要变更

- **`doctor` 默认读取配置端口**：`gemlatch --config gemlatch.toml doctor` 未显式传 `--port` 时读取配置中的 `port`（无配置时回退 3006），不再误探测默认端口导致 Connection refused 误报；显式 `--port` 仍然优先。
- **`autostart status` 识别 XDG 禁用字段**：Linux 下 `.desktop` 条目含 `Hidden=true` 或 `X-GNOME-Autostart-enabled=false` 时正确报告为 `disabled`（附原因），不再把被隐藏的坏条目误报为 `installed`。
- **文档站与操作手册**：新增 MkDocs Material 文档站（`https://jiozhaoyue.github.io/gemlatch/`）与 GitHub Pages 部署工作流，包含 `docs/operations-manual.md` 操作手册、`docs/fork-advantages.md` fork 能力对比、覆盖重写的中英 README。
- **单元测试**：新增 `command_port_prefers_explicit_then_config` 与 `desktop_entry_hidden_and_disabled_flags_are_detected`。

### 安装

下载对应平台归档并校验 `SHA256SUMS.txt`；Linux/macOS 解压后运行 `./gemlatch --config deploy/gemlatch.example.toml`；Windows 双击 `start.bat`；Android/Termux 解压后运行 `./gemlatch`。

---

## English

**GemLatch v0.7.2 (personal fork)**: fixes maintenance subcommand port/detection blind spots and adds a full documentation site and operations manual.

- **`doctor` reads the configured port**: without an explicit `--port`, `gemlatch --config gemlatch.toml doctor` uses the configured `port` (fallback 3006) instead of probing the hardcoded default and misreporting Connection refused; explicit `--port` still wins.
- **`autostart status` detects XDG disabling fields**: on Linux, `.desktop` entries with `Hidden=true` or `X-GNOME-Autostart-enabled=false` are reported as `disabled` with the reason rather than `installed`.
- **Documentation site and operations manual**: MkDocs Material site at `https://jiozhaoyue.github.io/gemlatch/` with a GitHub Pages deployment workflow, `docs/operations-manual.md`, `docs/fork-advantages.md`, and rewritten English and Chinese READMEs.
- **Tests**: added `command_port_prefers_explicit_then_config` and `desktop_entry_hidden_and_disabled_flags_are_detected`.
