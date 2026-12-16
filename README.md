<p align="center">
  <img src="screenshots/studai-banner.png" alt="Studai — Local Multi-Agent AI Orchestrator for Windows" width="760" />
</p>

<h1 align="center">Studai — Local Multi-Agent AI Orchestrator for Windows</h1>

<p align="center">
  <strong>Orchestrate OpenAI Codex, Google Antigravity, and Claude Code from a single native Rust desktop workspace — using your existing CLI subscriptions with zero extra API costs.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6?style=flat-square&logo=windows" alt="Windows 10/11 x64" />
  <img src="https://img.shields.io/badge/Core-Rust%20%2B%20Tauri%20v2-DEA584?style=flat-square&logo=rust" alt="Rust + Tauri v2" />
  <img src="https://img.shields.io/badge/Providers-Codex%20%7C%20Antigravity%20%7C%20Claude%20Code-7DD3FC?style=flat-square" alt="Supported Providers" />
  <img src="https://img.shields.io/badge/Languages-English%20%7C%20T%C3%BCrk%C3%A7e-34D399?style=flat-square" alt="English and Turkish" />
  <img src="https://img.shields.io/badge/License-MIT-FCD34D?style=flat-square" alt="MIT License" />
  <img src="https://img.shields.io/badge/Version-v0.7.0-A78BFA?style=flat-square" alt="Version v0.7.0" />
</p>

---

**Studai** is a free, open-source, local-first **multi-agent AI desktop workspace** built with **Rust** and **Tauri v2 (Edge WebView2)**. Instead of jumping between separate terminal windows, you chat with one **Main Orchestrator** that automatically delegates specialized subtasks—in parallel—to custom AI agents powered by your official local CLIs (**OpenAI Codex CLI**, **Google Antigravity**, and **Claude Code**).

> **Important Notice — Bring Your Own Official Subscriptions & CLIs**
> - **Studai is 100% free and open-source (MIT).** We do **not** sell AI access, API credits, proxies, or bundled plans.
> - **Studai is strictly a local orchestration layer** that lets you coordinate separate AI models together inside one workspace.
> - **You still need your own active subscription/account and the official CLI installed** for each provider you want to use (at least one of OpenAI Codex, Google Antigravity, or Claude Code).

<p align="center">
  <img src="screenshots/workspace-dark.png?v=0.4.0-en" alt="Studai Dark Mode Workspace" width="100%" />
</p>

---

## Key Capabilities (Available Now in v0.7.0)

- **Opt-In BYO API Keys & Local Models (Windows Credential Manager)** *(v0.7.0)*: Connect **NVIDIA NIM**, **OpenRouter**, **OpenAI API**, **Anthropic API**, **Gemini API**, **Ollama (Local)**, and **LM Studio / vLLM** alongside your CLI subscriptions. API keys are stored exclusively in the **Windows Credential Manager** (never in JSON, SQLite, or logs), `/models` discovery is live, direct API/local agents operate transparently in read-only text/code mode, and CLI subscription agents never silently fall back to paid APIs.
- **Opt-In Budgeted Subagent Trees (`can_spawn_subagents`)** *(v0.7.0)*: Allow heavy specialist agents to spawn parallel read-only child and grandchild subagents under hard Rust-enforced limits (`max_depth = 2`, `max_children = 3` per node, `max_total = 6`, `low`-effort default), rendered live as an expandable parent-child tree in the right sidebar and chat trace with instant cancel propagation.
- **1-Click Conversation Management** *(v0.7.0)*: Delete individual conversations directly from the sidebar history (cleaning associated events and receipts cleanly while blocking deletion of active running turns).
- **Git Worktree Isolation + Non-Git Snapshot & 1-Click Per-File Diff Review** *(v0.6.5)*: Write-capable tasks inside Git repositories run inside isolated detached Git worktrees; non-Git creative folders (Blender, Roblox, 3D assets) automatically take pre-task snapshots. Overlapping edits are flagged and every changed file can be approved or rolled back individually or in bulk from **Git Diff & Review**.
- **Human Approval Gates, Execution Receipts & Automatic Secret Redaction** *(v0.6.5)*: Enable per-agent **Approval Gates** to review the exact prompt, permissions, and workspace before any CLI runs (`Approve` / `Deny`). Every specialist run is logged as an auditable local SQLite **Execution Receipt** in **Workflow**, and API keys, JWTs, Bearer tokens, and secret assignments are automatically redacted (`[REDACTED]`) before saving to logs or receipts.
- **Live 5-Hour Quota % Badges & Opt-In Failover** *(v0.6.5)*: Real-time remaining 5-hour quota badges appear on connected active agents and in **Model Providers** progress bars (hidden for offline/disabled agents, never fabricated). Configure an optional **Main Orchestrator Failover Order** or per-specialist **Fallback Provider** for transparent, logged failover on quota/rate-limit errors (opt-in only — zero silent switching).
- **Centralized MCP Hub & Per-Agent MCP Scoping** *(v0.6.0)*: Auto-discovers MCP servers across Codex, Antigravity, and Claude Code, lets you add/manage shared `stdio` or `http` servers in one place, and assigns exact MCP servers per agent via checkboxes (saving tool-schema tokens and preventing cross-tool bleed).
- **Cross-Provider Agent Skills (`SKILL.md`) Library** *(v0.6.0)*: Create, edit, or import standard `agentskills.io` `SKILL.md` playbooks (and auto-discover project/CLI skills) and bind them per agent with quota-friendly progressive disclosure across Codex, Antigravity, and Claude Code.
- **Multi-Step Pipelines (`depends_on`), Compact Handoffs & 1-Click Cancel** *(v0.6.0)*: Run dependency-aware multi-stage workflows (*Design → Implement → Review → Fix*, with cycle protection and low-token Handoff Envelopes carrying touched files and summaries) and stop any in-flight run with 1 click and clean Windows process-tree termination.
- **1-Click Official CLI Install & Update** *(v0.6.0)*: Install missing provider CLIs or update existing ones directly from the **Model Providers** screen (`Install CLI` / `Update CLI`) so new models (e.g., `gpt-6.3-astra`) appear automatically without manual terminal commands.
- **Automatic Multi-Agent Orchestration**: Create unlimited specialist agents (e.g., *UI / UX*, *Backend*, *3D Modeling / Blender*, *Roblox / Luau*, *Animation*, *Code Reviewer*). Chat naturally with the Main Orchestrator—it decides which specialists are needed, dispatches tasks in parallel (up to 4 concurrent workers), and merges results cleanly.
- **Expertise-Based Smart Routing & Custom Role Instructions** *(v0.5.0)*: Assign comma-separated expertise tags (e.g., `blender, 3d, mesh`, `roblox, luau, studio`, `react, css`) and custom short instructions to each specialist so the Main Orchestrator delegates tasks with higher accuracy without manual `@` mentions.
- **Dynamic Reasoning Effort (`Auto / Low / Medium / High`) & Quota Optimization** *(v0.5.0)*: Set reasoning effort per agent or override it per message directly from the composer bar—mapped to official CLI flags (`Codex -c model_reasoning_effort`, `Antigravity --effort`, `Claude Code --effort`). Deterministic long-thread context compaction shrinks older messages and oversized code blocks to stretch your existing subscriptions with zero extra API calls.
- **Persistent Per-Project Memory** *(v0.5.0)*: Save workspace-specific rules, conventions, and tech-stack notes per project folder (**Workspaces → Memory**) so every new conversation automatically shares project context with the orchestrator and all specialists.
- **English-First Internal Orchestration** *(v0.5.0)*: Agents exchange concise English instructions internally for higher tool/code accuracy and lower token usage, while the final reply always matches the user's language.
- **Zero Extra API Costs & Local Subscription First**: Studai never stores API keys or credentials and strips paid API environment variables (`OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, etc.) so your official CLI subscriptions (`codex login`, `agy`, `claude auth login`) are respected with zero silent fallback to paid endpoints.
- **Granular Per-Agent Permissions (`Write`, `MCP`, `Network`)**:
  - **Workspace File Write & Local Tools (`can_write`)**: Grant individual agents sandboxed permission to create/edit files and run local CLI tools (Blender, Rojo, Python, tests) strictly inside your selected project directory.
  - **MCP Server Access (`allow_mcp`)**: Enable user-configured MCP servers per agent—ideal for **Roblox Studio MCP**, **Blender MCP**, **Figma MCP**, and custom developer toolchains.
  - **Internet / Network Access (`allow_network`)**: Toggle web search and package access (`npm`, `wally`, `pip`) per agent.
- **Live Provider Status, Model Catalog & Session Inspector**: Automatically checks connected provider sessions on startup, displays 3-state task-eligibility indicators in the agents panel, discovers live models from Codex App Server (`model/list`) and Antigravity (`agy models`) plus Claude aliases (`opus`, `sonnet`, `haiku`), and shows live CLI versions and plan quota windows.
- **Native Antigravity MCP Delegation**: When Google Antigravity is selected as the Main Orchestrator, Studai spins up an ephemeral, single-use localhost MCP tool (`delegate_tasks`) scoped strictly to that turn.
- **Persistent Local Workspaces & Git Diff Review**: Conversations, project memory, attached UTF-8 source files, task traces, and project folders are stored locally in SQLite (`%LOCALAPPDATA%\AI Studio\workspace.sqlite3`) with built-in Git status/diff inspection.
- **Bilingual UI (English Default / Turkish) + Dark / Light Themes**: Instant 1-click `EN` / `TR` language switch and obsidian dark / soft light desktop themes with full variable typography (`Geist`, `Geist Mono`, `Inter`).

<p align="center">
  <img src="screenshots/workspace-light.png?v=0.4.0-en" alt="Studai Light Mode Workspace" width="100%" />
</p>

---

## Quick Start (Windows 10 / 11)

### Prerequisites — Official Provider CLIs & Active Subscriptions
Studai does **not** include or resell any AI models. Before running tasks, you need an active subscription/account and the official CLI installed for **at least one** of the supported providers:

| Provider | Install Official CLI (Windows) | Sign In Command |
| --- | --- | --- |
| **OpenAI Codex** | `npm install -g @openai/codex` *(requires Node.js)* or official Windows CLI | `codex login` *(ChatGPT Plus/Pro/Team subscription)* |
| **Claude Code** | `irm https://claude.ai/install.ps1 \| iex` | `claude auth login` *(Claude Pro/Max subscription)* |
| **Google Antigravity** | Install the official Antigravity CLI (`agy`) | `agy` *(Google Antigravity account)* |

You can connect 1, 2, or all 3 providers—Studai only activates agents whose provider CLI is installed and signed in.

### Option 1 — Download Standalone Executable (Recommended)
No Python, Rust, or build tools are required to launch the release binary.

1. Download **`Studai.exe`** from the latest [GitHub Release](../../releases/latest).
2. Ensure **Microsoft Edge WebView2 Runtime** is present (pre-installed on Windows 11 and modern Windows 10).
3. Make sure at least one official provider CLI above is installed and signed in.
4. Run **`Studai.exe`**, open **Model Providers** to verify your connected sessions, select a project folder, configure your specialist agents, and start chatting.

> **Windows SmartScreen Note**: Because `Studai.exe` is an unsigned open-source binary, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway** (or build directly from source below).

### Option 2 — Build From Source
Requirements: **Rust (MSVC toolchain)** and **Windows 10/11**.

```powershell
# Run Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build standalone release executable
cargo build --release --manifest-path src-tauri/Cargo.toml

# Launch via Windows entry point
.\BASLAT.bat
```

*(Optional: `git` on `PATH` enables the built-in **Git Diff & Review** panel.)*

---

## Supported Providers & Official Protocols

| Provider | Official CLI Integration | Workspace Write Mode | MCP & Network Toggles |
| --- | --- | --- | --- |
| **OpenAI Codex** | `codex exec` + stdio JSON-RPC `app-server` (`model/list`, rate limits) | `--sandbox workspace-write` | User `config.toml` MCP + `--search` / sandbox network |
| **Google Antigravity** | `agy` stream-json + scoped local MCP `delegate_tasks` + `/usage` | `--mode auto --sandbox` | Granular `mcp(*)` & `read_url(*)` / `execute_url(*)` |
| **Claude Code** | `claude -p` non-interactive CLI + `auth status` | `--permission-mode acceptEdits` | Scoped `--allowedTools` (`mcp__*`, `WebFetch`, `WebSearch`) |

---

## Security & Privacy Design

- **Zero Credential Storage**: Studai never asks for, reads, logs, or saves OAuth tokens, cookies, or API keys. Authentication stays 100% inside each provider's official CLI.
- **No Shell Injection**: All CLI invocations use structured argument arrays (`std::process::Command`)—user prompts are never interpolated into shell commands.
- **Model Output Treated as Untrusted Data**: Permissions, active workspace paths, execution policies, and write locks are enforced exclusively by Rust application code—never derived from model output.
- **Local-Only Persistence**: Chat history and project metadata live exclusively on your local machine (`%LOCALAPPDATA%\AI Studio\workspace.sqlite3` and `~/.ai-orchestrator-v02.json`).

---

## Architecture

```text
├── src-tauri/              # Native Rust + Tauri v2 backend & WebView2 host
│   ├── src/
│   │   ├── lib.rs          # Tauri IPC bridge, SQLite storage, CLI manager & native dialogs
│   │   ├── engine.rs       # CLI adapters, DAG pipeline runner, handoffs, failover & policies
│   │   ├── workspace_isolation.rs # Detached Git worktrees, non-Git snapshots & diff apply/rollback
│   │   ├── governance.rs   # Human approval gates, execution receipts & automatic secret redaction
│   │   ├── api_providers.rs # Opt-in BYO API (NVIDIA NIM, OpenRouter, OpenAI, Anthropic, Gemini) & local models (Ollama/LM Studio) + Windows Vault
│   │   ├── mcp_hub.rs      # Centralized MCP Hub discovery & per-agent server scoping
│   │   ├── skills_hub.rs   # Cross-provider SKILL.md library & progressive-disclosure injector
│   │   ├── model_catalog.rs# Codex stdio JSON-RPC & Antigravity model discovery
│   │   ├── account_status.rs # CLI version & 5h subscription quota telemetry reader
│   │   ├── antigravity_manager.rs # Ephemeral localhost MCP delegation server
│   │   └── settings.rs     # Atomic v0.1 -> v0.2 JSON agent configuration
│   ├── build.rs            # Embeds local UI & fonts directly into Studai.exe
│   └── tauri.conf.json     # Tauri v2 window & CSP configuration
├── workspace.html / .css / .js # Zero-bundler local desktop UI (TR / EN, Dark / Light)
├── assets/                 # Local variable fonts (Geist, Geist Mono, Inter, Material Symbols)
├── BASLAT.bat              # Windows quick launcher
├── PROJECT.md              # Product scope & provider compliance notes
└── ROADMAP.md              # Upcoming milestones (Worktrees, approval gates, quota failover, BYO APIs)
```

---

## License

Released under the [MIT License](LICENSE) — free to use, modify, and contribute.

---

## FAQ

### Can I use Claude Code and Codex together?

Yes. Sign in to both official CLIs and assign each one to a different agent in Studai. For example, you can have Codex implement a feature and Claude Code review the resulting diff.

### Can I use my existing AI subscriptions?

Yes, if your plan includes access to the provider's CLI. Studai uses your existing CLI sessions, and each provider's usage limits still apply.

### Is there a desktop GUI for Codex and Claude Code?

Yes. Studai lets you choose a project folder, configure agents, send prompts, and review changes in one window. The official CLIs run in the background.

### Can multiple AI coding agents work on the same project?

Yes. Agents can share a project folder and pass summaries and lists of changed files to the next agent. Studai queues tasks that need to write to the same workspace so only one edits it at a time.

### Does Studai require API keys?

No. For subscription-based use, sign in through each provider's official CLI. You don't need to enter API keys in Studai.

### Is Studai an open-source AI agent orchestrator?

Yes. Studai is available under the [MIT License](LICENSE). Its orchestrator breaks a request into tasks, assigns them to specialist agents, and combines their results.

### Does Studai work on Windows?

Yes. Studai supports 64-bit Windows 10 and 11. You'll need the Microsoft Edge WebView2 Runtime and at least one supported CLI signed in to your account.

### Can I run AI agents in parallel?

Yes. Studai can run up to four workers concurrently on independent tasks. For example, one agent can inspect the backend while another reviews the UI. Tasks that depend on earlier results wait until those results are ready.
