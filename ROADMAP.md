# Roadmap

Milestones are ordered by real-world user impact, safety, and technical dependency.

## Shipped · v0.5.0 (Smart Routing, Reasoning & Project Memory)

- **Expertise-Based Agent Routing**: Per-agent **expertise tags** (e.g., `blender, 3d, mesh`, `roblox, luau, studio`, `react, css`) and custom short role instructions shared with the orchestrator roster and worker prompts.
- **Dynamic Reasoning Effort & Quota Optimization**: Per-agent and per-turn **Reasoning Effort** controls (`Auto / Low / Medium / High`) mapped to official CLI flags (`Codex -c model_reasoning_effort`, `Antigravity --effort`, `Claude Code --effort`), plus deterministic long-thread context compaction (`compact_history`) to stretch subscription quotas without extra API calls.
- **Persistent Per-Project Memory**: SQLite-backed per-workspace rules and conventions editor automatically shared with the orchestrator and all specialists across new conversations.
- **Live Provider Status & Agent Indicators**: Live background provider session checks, accurate connected-agent counters, and 3-state task-eligibility indicators in the right agents panel.
- **English-First Internal Orchestration**: Concise English inter-agent delegation for higher tool/code accuracy and lower token usage, while always replying to the user in their own language.

---

## Shipped · v0.4.0 (Native Rust + Tauri v2)

- Native **Rust + Tauri v2 (Edge WebView2)** standalone Windows executable (`Studai.exe`, ~18 MB) with embedded local UI, SQLite storage, and variable fonts (`Geist`, `Geist Mono`, `Inter`).
- Multi-agent orchestration across **OpenAI Codex**, **Google Antigravity**, and **Claude Code** with bounded parallel worker execution and live task traces.
- Granular per-agent execution permissions: **Workspace File Write & Local Tools (`can_write`)**, **MCP Server Access (`allow_mcp`)**, and **Internet / Network Access (`allow_network`)**.
- Live model catalog discovery (Codex App Server `model/list`, `agy models`, Claude aliases) with a unified searchable combobox and custom model ID support.
- Live CLI version, session, and quota window inspection, built-in Git diff viewer, Dark/Light themes, and 1-click **English / Turkish (`EN` / `TR`)** UI switching.

---

## Next · v0.6.0 (Isolated Worktrees, Quota Failover & Ergonomics)

4. **Git Worktree Isolation & 1-Click Diff Approve / Rollback**:
   - Pin the Git root and base commit, run each write-capable task in an isolated Git worktree/branch, detect overlapping file edits, and let users inspect, approve, or roll back changes per file with one click.
5. **Quota-Aware Smart Task Distribution**:
   - Periodically cache provider quota usage (`%`) and display live badges in the sidebar; when a provider nears its limit, surface a clear notice and route to a user-configured backup agent/provider upon approval.
6. **User-Defined Orchestrator Failover Order**:
   - Allow users to configure an explicit fallback priority list (e.g., `Codex -> Antigravity -> Claude Code`) so work continues visibly if the primary orchestrator hits a quota or session block.
7. **Drag-and-Drop Agent Organization**:
   - Reorder specialist cards via drag-and-drop, promote any specialist to Main Orchestrator by dragging, and move agents between active and disabled groups.

---

## Planned · v0.7.0 (Opt-In BYO API Providers & Local Models)

8. **Optional BYO API Key Providers (Strict Opt-In)**:
   - Add explicit, opt-in direct API connectors for **OpenAI API**, **Anthropic API**, **Google Gemini API**, **OpenRouter**, and **OpenAI-compatible local servers** (e.g., **Ollama**, **LM Studio**, **vLLM**).
   - Store user-supplied API keys exclusively in the **Windows Credential Manager / OS keyring** — never in plain JSON settings, SQLite, or logs.
   - Maintain a strict separation from CLI subscription agents: Studai will never silently route or fall back to a paid API key unless the user explicitly assigns that API provider to an agent.
9. **Extended Official CLI Harnesses**:
   - Add optional adapters for additional official CLI tools (e.g., **Gemini CLI**, **OpenCode**, **Aider**).

---

## Future · Streaming, Packaging & Scale

- Signed Windows installers (NSIS / MSI) and automated clean-machine acceptance testing.
- Live streaming responses, in-flight task cancellation, and session resumption via Codex App Server and Antigravity ACP.
- Long-history pagination and full-text search indexing.
