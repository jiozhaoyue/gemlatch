[简体中文](README.zh-CN.md) | **English** · [Documentation site](https://jiozhaoyue.github.io/gemlatch/)

# GemLatch — jiozhaoyue fork

[![CI](https://github.com/jiozhaoyue/gemlatch/actions/workflows/ci.yml/badge.svg)](https://github.com/jiozhaoyue/gemlatch/actions/workflows/ci.yml)
[![Docs](https://github.com/jiozhaoyue/gemlatch/actions/workflows/docs.yml/badge.svg)](https://jiozhaoyue.github.io/gemlatch/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)

**Turn Gemini Web into a local coding agent or a 0-wait subagent for Claude Code / Cursor / Antigravity — one Rust binary, official MCP, external config, URL-scoped multi-repo sandboxes.**

This is the personal fork [`jiozhaoyue/gemlatch`](https://github.com/jiozhaoyue/gemlatch) of [`DicSeek/gemlatch`](https://github.com/DicSeek/gemlatch). It keeps the upstream MCP tools and protocol compatible, and focuses on **real-world deployability, least-privilege multi-repo routing, security defaults, autostart, and cross-platform releases**.

## Why this fork

- **No hardcoded deployment values** — external `gemlatch.toml` (`--config`, `GEMLATCH_CONFIG`, executable dir, or cwd); CLI flags still override. Secrets and domains stay local.
- **One gateway, many repository sandboxes** — `/mcp/<key>/<alias>/` maps each Gemini custom app to one directory via an explicit `[workspaces.allowed]` allowlist, with `deny` lists, traversal/symlink escape rejection, idle eviction, and a workspace cap.
- **Loopback upstream MCP proxying (0.7.3)** — `[upstreams.<name>]` forwards `/mcp/<key>/<name>` to a loopback Streamable HTTP MCP upstream (SSE streamed), optionally injecting a local `token_file` as `Authorization: Bearer`; exposes upstream tools (e.g. Nexus) through one Gemlatch URL without modifying or forking the upstream.
- **Always-on operation** — built-in `autostart install|status|remove` for Linux XDG, Termux boot, macOS LaunchAgent, and Windows Run; optional `[tunnel]` supervision keeps `cloudflared` alive as a child process; on Linux you can additionally run it as a `systemd --user` service with `Restart=always`.
- **Stronger defaults** — optional rolling verification code, sensitive-file blocking and redaction, `safe_patch` write fences, extra read-only roots, atomic snapshots and `rollback_last`.
- **Seven release targets + Termux** — Windows x86_64/aarch64, Linux x86_64/aarch64 (musl), macOS x86_64/aarch64, Android/Termux aarch64.
- **Fork fixes (0.7.2)** — `doctor` now uses the configured gateway port instead of hardcoded 3006; `autostart status` detects `Hidden=true` / `X-GNOME-Autostart-enabled=false` and reports `disabled`.
- **Documentation site** — full operations manual and fork-vs-upstream matrix at <https://jiozhaoyue.github.io/gemlatch/>.

## Documentation

| Document | What it covers |
| --- | --- |
| [Operations Manual](docs/operations-manual.md) | Install, config reference, systemd/tunnel, multi-repo allowlist, Gemini Web binding, GitHub remote MCP, troubleshooting, security checklist |
| [Fork Advantages](docs/fork-advantages.md) | Side-by-side comparison with upstream |
| [Setup & Quick Start](docs/setup.md) | Upstream setup guide plus fork notes |
| [Reference](docs/reference.md) | Tools, `allowlist.toml`, write fence, read roots, CAS, redaction |
| [Security & Platforms](docs/security-and-platform.md) | Fork security additions and platform matrix |
| [Delegation Guide](docs/delegate-guide.md) | Chrome CDP, `delegate`, batch/swarm mode |

Online docs: <https://jiozhaoyue.github.io/gemlatch/>

## Quick start

```bash
# 1. Prepare an external config (keep real domains, paths and keys out of git)
cp deploy/gemlatch.example.toml ~/.config/gemlatch/gemlatch.toml
$EDITOR ~/.config/gemlatch/gemlatch.toml   # host / port / root / [workspaces] / [tunnel]

# 2. Run the gateway (starts the supervised tunnel when [tunnel] enabled = true)
gemlatch --config ~/.config/gemlatch/gemlatch.toml

# 3. Verify
gemlatch --config ~/.config/gemlatch/gemlatch.toml doctor --skip-cdp
curl -s http://127.0.0.1:3016/health
```

Create Gemini custom apps in [Developer Mode](https://gemini.google.com/devmode) with:

- default workspace: `https://<your-domain>/mcp/<secret-key>`
- per-repository sandbox: `https://<your-domain>/mcp/<secret-key>/<alias>/`

Note: the default endpoint has **no trailing slash**; aliases end with `/`. Configure repository boundaries explicitly — never point `root` or `base_root` at `$HOME` or a whole repository group.

## Security model

| Control | Behavior |
| --- | --- |
| Workspace boundary | Each URL resolves to one root; `..`, backslashes, absolute paths and symlink escapes are rejected |
| Write fence | `allowed_write_globs` / `forbidden_paths` in `allowlist.toml` constrain `safe_patch`; task-level `--allow-write` / `--forbid-write` can only narrow further |
| Sensitive files | `.env*`, `*.pem`, `*.key` etc. blocked by default; responses are pattern-redacted |
| Read-only roots | `--read-root` / `read_roots` expose related logs/model dirs without granting writes |
| Snapshot & rollback | Atomic snapshots before patches; `rollback_last` restores them |
| Optional auth code | `[auth_code] enabled = true` requires a rotating 6-digit code on every `/mcp` request |

`shell_exec` is unrestricted OS shell access when enabled, **not** a sandbox — restrict it via `allowlist.toml` presets, OS permissions and the workspace boundary, or disable it when not needed.

## Autostart

Linux `systemd --user` (recommended):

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

Built-in cross-platform autostart:

```bash
gemlatch --config /path/to/gemlatch.toml autostart install
gemlatch --config /path/to/gemlatch.toml autostart status
gemlatch --config /path/to/gemlatch.toml autostart remove
```

Use either systemd or XDG autostart on Linux — not both, to avoid port conflicts.

## Build and test

```bash
cargo test --bin gemlatch
cargo build --release --locked
```

Supported platforms: Windows x86_64/aarch64, Linux x86_64/aarch64 (musl static), macOS x86_64/aarch64, Android/Termux aarch64.

## Relationship with upstream

- Upstream: <https://github.com/DicSeek/gemlatch> (GPL-3.0-only).
- Fork changes are tracked in [CHANGELOG.md](CHANGELOG.md) and [Fork Advantages](docs/fork-advantages.md).
- This fork is community/personal work, not an official upstream release.

## License

GPL-3.0-only. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
