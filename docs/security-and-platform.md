# Cross-platform security additions

This fork keeps GemLatch as a single compiled Rust binary with no dependency on systemd, external
routers, or Node scripts. All platform support comes from the same Rust source (Linux including
Termux/Android, macOS, Windows).

## 1. External configuration, no hardcoded deployment values

Pass `--config /path/to/gemlatch.toml` (or set `GEMLATCH_CONFIG`, or place `gemlatch.toml` next to
the executable / in the current directory). See `deploy/gemlatch.example.toml` for every available
key. CLI flags still override config file values.

All deployment-specific values are configurable: `host`, `port`, `bind_non_loopback`, `root`,
`allowlist`, `key_file`, capability flags, `read_roots`, `max_mcp_body_bytes`, `allowed_hosts`,
`allowed_origins`, `[workspaces]` and `[auth_code]`.

## 2. URL path-scoped multi-workspace routing

One running binary can serve multiple project sandboxes via URL paths:

- `/mcp/<secret-key>` -> the default `root` workspace.
- `/mcp/<secret-key>/<subpath>/` -> when `workspaces.url_routing = true`:
  - relative paths are resolved under `workspaces.base_root` (traversal `..`, `.`, backslash, null
    bytes and symlink escapes outside the base root are rejected);
  - `workspaces.allowed` maps an arbitrary URL alias to any directory anywhere on the machine, so
    projects with different parent directories can share one gateway;
  - `workspaces.deny` is a blacklist (directory or any descendant/ancestor overlaps are rejected);
  - the resolved directory must exist, be a directory, and must not cover protected gateway files;
  - each distinct workspace gets its own MCP service instance, protected by a per-workspace file
    lock, idle-TTL eviction and a maximum workspace count.

All routing settings live in `[workspaces]` of the TOML config.

## 3. Optional rolling local verification code

Set `[auth_code] enabled = true` (optionally `ttl_sec`, `grace_steps`, `query_param`, `header_name`).
Run `gemlatch --config gemlatch.toml code` locally to print the current six-digit code and its
remaining seconds. The code is derived from the gateway key and rotates every `ttl_sec`. While
enabled, every `/mcp` request (initialize, tool calls, everything) must include the current code via
`?code=...` or the configured header; a missing or expired code returns HTTP 401.

## 4. No system service required; built-in login autostart

Run the binary directly (foreground or any process supervisor you prefer). There are no systemd
unit files in this fork's deployment assets.

The binary manages its own login autostart without systemd:

```bash
gemlatch --config /path/to/gemlatch.toml autostart install
gemlatch --config /path/to/gemlatch.toml autostart status
gemlatch --config /path/to/gemlatch.toml autostart remove
```

- Linux desktop: writes `$XDG_CONFIG_HOME/autostart/gemlatch-gateway.desktop` (or
  `~/.config/autostart/...`), executing `<exe> --config <config>`.
- Termux: writes `~/.termux/boot/gemlatch-gateway.sh` (uses `termux-wake-lock` when available).
- macOS: writes `~/Library/LaunchAgents/com.gemlatch.gemlatch-gateway.plist` (`RunAtLoad`).
- Windows: sets `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\GemLatchGateway`.

Idle URL-routed workspaces are reaped by a background timer (`idle_ttl_sec`), and on glibc Linux
`malloc_trim(0)` is invoked after reaping to return heap memory to the OS.

Optional tunnel supervision: set `[tunnel] enabled = true` with `binary`, `config` and `name` to
have the gateway spawn and restart `cloudflared tunnel` (or another tunnel binary) as its child. The
same binary therefore carries the gateway, its autostart entry, and the tunnel lifecycle.

## 5. UI assessment

No WebUI is bundled. All operations are one-shot CLI commands (`autostart`, `code`, `workspace`,
`doctor`, `task`) plus a JSON `/health` endpoint for status inspection, so a browser UI adds attack
surface and memory without introducing capabilities the CLI lacks. A WebUI can be added later as an
optional layer, but it is not required for day-to-day operation.

## 6. Build

```bash
cargo build --release
```

The produced `target/release/gemlatch` (or `gemlatch.exe` on Windows) is self-contained.
