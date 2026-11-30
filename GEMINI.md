# Magnam Forge — Project Context

You are building Magnam Forge, a local-first, open-source multi-provider AI agent team.

## Vision
One engine, any model provider, a team of named AI agents that plan, delegate, talk to each other, use skills and the terminal — from both CLI and desktop. Model hot-swap with context handoff included.

## Architecture (current state)

```
agent-core    types, message bus, sessions, context handoff
providers     APInex + OpenAI-compatible adapters
tools         shell, files, git (approval-gated)
skills        SKILL.md packages + slash commands
cli           ratatui TUI (single-agent chat working)
desktop       Tauri v2 (planned)
storage       SQLite + keyring (planned)
```

## Crates
- `crates/core` — Id, Agent, Task, Message, MessageKind, Artifact, ContextPacket; Bus, Session, SessionStore, ContextBuilder
- `crates/providers` — Provider trait, OpenAICompatibleAdapter, ApinexProvider
- `crates/cli` — `app.rs` (ratatui TUI), `main.rs` (clap entry)
- `crates/tools` — stubs for shell/files/git
- `crates/skills` — stub skill list

## Build
Windows: `cargo build` (needs a working Rust linker; MSVC requires Build Tools, GNU needs MinGW dlltool)

## Model to use while building
Use `gemini-4-hydrogen` (free tier) via the already-connected Gemini provider in OpenCode.

## Key conventions
- Never hardcode API keys. Use `{env:VAR_NAME}` references.
- Every shell command and git action requires explicit approval (Codex-style).
- Context handoff on model switch: project tree + git state + progress + conversation summary.
- Open-source: Apache-2.0 code; name + logo are trademarks.

## Current status (M0 in progress)
- [x] Cargo workspace scaffold
- [x] Core types + message bus + session store + context builder
- [x] Provider trait + OpenAI-compatible adapter + Apinex stub
- [x] CLI ratatui TUI (single-agent stub chat)
- [ ] Wire real provider into CLI chat
- [ ] Build succeeds on Windows
- [ ] Commit scaffold to main
