# Studai — Project Overview & Architecture

**Studai** is a local-first Windows desktop application that orchestrates multiple AI specialist agents using the user's existing official CLI subscriptions. You chat with a single **Main Orchestrator** that automatically delegates specialized subtasks to configured workers and merges their outputs into one coherent response. Providers, models, roles, and execution permissions are configured locally in the app, while sign-in stays inside each provider's official CLI.

## Provider Access & Compliance

| Provider | Official Integration | Subscription & Cost Boundary |
| --- | --- | --- |
| **OpenAI Codex** | `codex login`, `codex exec`, and stdio JSON-RPC `app-server` (`model/list`, `account/rateLimits/read`). Both CLI and App Server use the local session. | Eligible ChatGPT accounts work via the local CLI session. Paid API keys are a separate billing path and are stripped from child process environments (`provider_env`). |
| **Google Antigravity** | Official `agy` browser sign-in, `agy models`, `/usage`, headless `stream-json` CLI, and workspace MCP configuration. | Uses the user's personal Google account in the official Antigravity runner with `useG1Credits: false`. When selected as Main Orchestrator, the agent delegates tasks via a scoped localhost MCP tool (`delegate_tasks`). |
| **Claude Code** | Official `claude auth login`, `claude auth status --json`, and non-interactive `claude -p`. | Anthropic permits signing into the unmodified Claude Code binary with a supported Claude subscription. Studai never embeds Claude.ai login flows or collects consumer credentials; paid API env vars are stripped. |

References reviewed December 10, 2026:
[Codex Auth](https://learn.chatgpt.com/docs/auth) · [Codex Headless](https://learn.chatgpt.com/docs/non-interactive-mode) · [Codex App Server](https://learn.chatgpt.com/docs/app-server) · [Codex SDK](https://learn.chatgpt.com/docs/codex-sdk) · [Antigravity Install](https://antigravity.google/docs/install/) · [Antigravity FAQ](https://antigravity.google/docs/faq/) · [Antigravity MCP](https://antigravity.google/docs/mcp/) · [Claude Code Legal](https://code.claude.com/docs/en/legal-and-compliance) · [Claude Code CLI](https://code.claude.com/docs/en/cli-reference)

## Architecture (v0.4.0)

- **Native Rust + Tauri v2 Host (`src-tauri/`)**:
  - Hosts the local HTML/CSS/JS workspace and embedded variable fonts inside Windows' built-in **Microsoft Edge WebView2** runtime, producing a standalone `~18 MB` Windows executable (`Studai.exe`) with zero Python or Node.js runtime requirements.
  - Exposes a single JSON IPC command (`studio_request`) and event channel (`studio-changed`) with native OS file/folder pickers (`rfd`), clipboard (`arboard`), and frameless window controls.
- **Orchestration & Execution Policy (`engine.rs`, `antigravity_manager.rs`)**:
  - Maps tasks by validated `agent_id` and executes read-only workers concurrently (up to 4 workers) while serializing write-capable workers with a writer lock to prevent file races.
  - Uses structured JSON planning for Codex and Claude Code orchestrators, and an ephemeral single-use localhost HTTP JSON-RPC MCP server (`delegate_tasks`) when Antigravity is the orchestrator.
  - Enforces per-agent explicit permissions (`can_write`, `allow_mcp`, `allow_network`) strictly in Rust code: workspace-write mode is only activated when both the agent's `can_write` flag is enabled and a verified user-selected project folder exists.
- **Provider Adapters (`model_catalog.rs`, `account_status.rs`)**:
  - Invokes official local CLI binaries directly via structured argument arrays (resolving standalone Windows `codex.exe` / npm vendor binaries and rejecting `.cmd`/`.bat` shims).
  - Strips paid API key environment variables (`OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, etc.) before spawning child processes.
  - Reads live model catalogs (`model/list`, `agy models`, Claude aliases) and subscription quota windows without storing or logging credentials.
- **Local Persistence (`lib.rs`, `settings.rs`)**:
  - Stores conversations, workspace paths, attached UTF-8 text snippets, and live task/log events locally in SQLite (`%LOCALAPPDATA%\AI Studio\workspace.sqlite3`).
  - Stores agent definitions atomically in `~/.ai-orchestrator-v02.json` (with non-destructive migration from legacy `v0.1` configs).

## Prior Inspiration & References

- **OpenCode** ([Providers](https://opencode.ai/docs/providers/) · [SDK](https://opencode.ai/docs/build/sdk/)) — Reference for provider catalog discovery and local binary invocation patterns.
- **Claw Orchestrator** ([Repository](https://github.com/Enderfga/claw-orchestrator/)) — Reference for multi-engine sessions, parallel dispatch, and live CLI flag verification.
