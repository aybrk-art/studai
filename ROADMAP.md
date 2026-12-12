# Roadmap

Milestones are ordered by real-world user impact, safety, Windows-native differentiation, and technical dependency.

## Shipped · v0.6.5 (Worktree/Snapshot Isolation, Approval Gates & Live 5h Quota Failover)

- **Git Worktree Isolation + Non-Git Snapshot & 1-Click Per-File Diff Review**: Write-capable tasks inside Git repositories execute in isolated Windows-safe detached Git worktrees; non-Git creative workspaces (Blender, Roblox, 3D/asset folders) take lightweight pre-task snapshots. Overlapping edits are flagged automatically, and users can Approve or Rollback per file or in bulk from the **Git Diff & Review** screen.
- **Human Approval Gates, Execution Receipts & Automatic Secret Redaction**: Optional per-agent confirmation gates (`require_approval`) pause execution before launching the CLI so the user can inspect the exact prompt, permissions, and workspace before clicking **Approve** or **Deny**. Every specialist run writes an auditable SQLite **Execution Receipt** (visible in **Workflow**), and API keys, JWTs, Bearer tokens, and secret assignments are deterministically redacted (`[REDACTED]`) before saving to logs, tasks, or receipts.
- **Live 5-Hour Quota % Badges, Specialist Fallback & Main Orchestrator Failover Order**: Live remaining 5-hour quota percentages (preferring 5h windows, never fabricating numbers or showing badges for offline/disabled agents) appear in the top orchestrator chip, right agent cards, and **Model Providers** progress bars. Users can opt into an explicit **Main Orchestrator Failover Order** and per-specialist **Fallback Provider** for transparent, logged failover on quota/rate-limit errors (disabled by default — zero silent switching).

---

## Shipped · v0.6.0 (Per-Agent MCP Hub, Agent Skills & Multi-Step Pipelines)

- **Centralized MCP Hub & Per-Agent Server Scoping**: Auto-discovers existing MCP servers across `codex`, `agy`, and `claude`, manages `stdio`/`http` servers in one unified Studai screen, and restricts each specialist via per-agent checkboxes using official CLI flags (`Claude --mcp-config --strict-mcp-config`, `Antigravity` scoped `mcp(<server>/*)`, `Codex` per-agent TOML overrides). Replaced Claude `--safe-mode` when MCP is off so skills and `CLAUDE.md` stay intact.
- **Cross-Provider Agent Skills (`SKILL.md`) Library**: Native `agentskills.io` (`SKILL.md`) library (`~/.studai/skills/`) + auto-discovery across active project (`.agents/skills/`, `.claude/skills/`) and global CLI skill directories, assignable per agent with quota-friendly progressive disclosure across all 3 providers (including read-only specialists).
- **Multi-Step Pipelines (`depends_on`), Compact Handoffs & 1-Click Cancellation**: Dependency-aware topological wave pipelines (*Design → Implement → Review → Fix*, up to 8 stages, allowing the same specialist across multiple stages, with automatic cycle breaking), low-token **Handoff Envelopes** with touched-file extraction, and 1-click **Stop / Cancel** with Windows process-tree cleanup (`taskkill /T /F`).

---

## Shipped · v0.5.0 (Smart Routing, Reasoning & Project Memory)

- **Expertise-Based Agent Routing**: Per-agent **expertise tags** (e.g., `blender, 3d, mesh`, `roblox, luau, studio`, `react, css`) and custom short role instructions shared with the orchestrator roster and worker prompts.
- **Dynamic Reasoning Effort & Quota Optimization**: Per-agent and per-turn **Reasoning Effort** controls (`Auto / Low / Medium / High`) mapped to official CLI flags (`Codex -c model_reasoning_effort`, `Antigravity --effort`, `Claude Code --effort`), plus deterministic long-thread context compaction (`compact_history`) to stretch subscription quotas without extra API calls.
- **Persistent Per-Project Memory**: SQLite-backed per-workspace rules and conventions editor automatically shared with the orchestrator and all specialists across new conversations.
- **Live Provider Status & Agent Indicators**: Live background provider session checks, accurate connected-agent counters, and 3-state task-eligibility indicators in the right agents panel.
- **English-First Internal Orchestration**: Concise English inter-agent delegation for higher tool/code accuracy and lower token usage, while always replying to the user in their own language.

---

## Shipped · v0.4.0 (Native Rust + Tauri v2)

- Native **Rust + Tauri v2 (Edge WebView2)** standalone Windows executable (`Studai.exe`, ~19 MB) with embedded local UI, SQLite storage, and variable fonts (`Geist`, `Geist Mono`, `Inter`).
- Multi-agent orchestration across **OpenAI Codex**, **Google Antigravity**, and **Claude Code** with bounded parallel worker execution and live task traces.
- Granular per-agent execution permissions: **Workspace File Write & Local Tools (`can_write`)**, **MCP Server Access (`allow_mcp`)**, and **Internet / Network Access (`allow_network`)**.
- Live model catalog discovery (Codex App Server `model/list`, `agy models`, Claude aliases) with a unified searchable combobox and custom model ID support.
- Live CLI version, session, and quota window inspection, built-in Git diff viewer, Dark/Light themes, and 1-click **English / Turkish (`EN` / `TR`)** UI switching.

---

## Next · v0.7.0 (Studio Presets, Drag-and-Drop & Token Efficiency)

1. **1-Click Studio Presets & Drag-and-Drop Agent Organization** *(Deferred until core orchestration stabilizes)*:
   - Ship instant starter team presets (*Full-Stack Web Studio*, *Roblox Game Studio*, *3D / Blender Creative Studio*) with pre-filled roles, expertise tags, and permission defaults.
   - Reorder specialist cards via drag-and-drop, promote any specialist to Main Orchestrator by dragging, and move agents between active and disabled groups.

---

## Planned · v0.8.0 (Budgeted Subagent Trees, Opt-In BYO APIs & Local Models)

8. **Opt-In Budgeted Subagent Delegation (`can_spawn_subagents`)**:
   - Strictly opt-in specialist permission allowing heavy agents to spawn scoped child subagents under hard Rust-enforced limits (`max_depth = 2`, `max_children = 3`, `low`-effort default), rendered live as an expandable parent-child tree in the right sidebar with instant cancel.
9. **Optional BYO API Key Providers & Local Models (Strict Opt-In)**:
   - Explicit, opt-in direct API connectors for **OpenAI API**, **Anthropic API**, **Google Gemini API**, **OpenRouter**, and **OpenAI-compatible local servers** (**Ollama**, **LM Studio**, **vLLM**).
   - Store user-supplied API keys exclusively in the **Windows Credential Manager / OS keyring** — never in plain JSON settings, SQLite, or logs.
   - Maintain a strict separation from CLI subscription agents: Studai will never silently route or fall back to a paid API key unless the user explicitly assigns that API provider to an agent.
10. **Extended Official CLI Harnesses**:
    - Add optional adapters for additional official CLI tools (e.g., **Gemini CLI**, **OpenCode**, **Aider**).

---

## Backlog · Token & Quota Efficiency

- **Diff-Only Pipeline Handoffs**: Automatically attach bounded `git diff` hunks to Review/Fix handoff envelopes so downstream specialists inspect only changed lines instead of re-reading entire files.
- **Lightweight Symbol Repo Map (Zero-Bloat)**: Fast, dependency-free Rust scanner extracting file paths, function/struct/class signatures, and line ranges (`.rs`, `.js`, `.ts`, `.py`, `.lua`, `.luau`, `.cs`) so agents jump directly to relevant symbols without scanning whole repositories.
- **Measurable Context Savings Indicator**: Display honest, exact savings from `compact_history`, compact handoffs, and per-agent MCP scoping (e.g., raw vs. compacted context size and excluded MCP servers).
- **Opt-In Auto-Effort Scaling**: Keep the user's chosen model strictly intact while optionally letting simple pipeline steps run at `low` reasoning effort and complex steps at `medium`/`high`.

---

## Future · Streaming, Native Packaging & Scale

- Live streaming responses and session resumption via Codex App Server and Antigravity ACP.
- Signed Windows installers (NSIS / MSI) and automated clean-machine acceptance testing.
- Long-history pagination and full-text search indexing.
