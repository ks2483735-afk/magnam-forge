# Magnam Forge

Local-first, open-source multi-provider AI agent team. Named agents plan, delegate, and collaborate through a message bus; use your terminal and git with per-action approvals. CLI + desktop.

## Overview

Magnam Forge is a universal AI client that supports many model providers (APInex, OpenAI-compatible endpoints, and more via adapters). It runs as:

- **CLI** — ratatui TUI with headless `--json` mode
- **Desktop** — Tauri v2 GUI with embedded terminal panel

Both surfaces share one Rust core. A strong "planner" model delegates to named worker models, all gated by per-command and per-git-action approvals (Codex-style).

## License

Apache-2.0 (code). Name + logo are trademarks.

## Build status

M0 scaffold complete: Rust workspace with `core`, `providers`, `cli`, `tools`, `skills` crates. Single-agent CLI chat TUI renders.

## Build

Windows:
```
git clone https://github.com/ks2483735-afk/magnam-forge.git
cd magnam-forge
cargo build
```

Requires a working Rust toolchain with a C linker (MSVC Build Tools or MinGW).

## Architecture

```
agent-core    types, message bus, sessions, context handoff
providers     APInex + OpenAI-compatible adapters
tools         shell, files, git (approval-gated)
skills        SKILL.md packages + slash commands
cli           ratatui TUI
desktop       Tauri v2 (planned)
```

## Contributing

PRs welcome for providers, plugins, skills, themes, and orchestration patterns.
