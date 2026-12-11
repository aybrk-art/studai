# Roadmap

Milestones are ordered by real-world user impact, safety, Windows-native differentiation, and technical dependency.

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

## Next · v0.6.0 (Per-Agent MCP Hub, Agent Skills & Multi-Step Pipelines)

1. **Centralized MCP Hub & Per-Agent Server Scoping**:
   - Auto-discover MCP servers already configured across `codex`, `agy`, and `claude`, and let users add/manage `stdio` or `http` MCP servers in one unified Studai screen.
   - Replace all-or-nothing `allow_mcp` with **per-agent server checkboxes** (e.g., only `Blender MCP` for 3D Modeling, only `Roblox Studio MCP` for Roblox, only `Figma MCP` for UI/UX) to cut unused tool-schema token bloat and prevent cross-tool mistakes.
   - Enforce per-agent scoping using documented official CLI protocols (`Claude --mcp-config --strict-mcp-config`, `Antigravity` scoped `.agents/mcp_config.json` + `mcp(<server>/*)`, `Codex` isolated per-agent config), and replace Claude `--safe-mode` when MCP is disabled so skills and `CLAUDE.md` remain unaffected.
2. **Cross-Provider Agent Skills (`SKILL.md`) Library**:
   - Native support for the open **Agent Skills (`agentskills.io` / `SKILL.md`)** standard (`SKILL.md`, `scripts/`, `references/`) stored globally (`~/.studai/skills/`) or per project (`.agents/skills/`).
   - Assign specific skills to individual agents—including read-only specialists—using **progressive disclosure** (injecting concise metadata first) so the same skill works identically across Codex, Antigravity, and Claude Code without wasting quota.
3. **Multi-Step Pipelines (`depends_on`), Compact Handoffs & Task Cancellation**:
   - Upgrade orchestration from single-wave parallel execution to dependency-aware multi-stage pipelines (e.g., *Design → Implement → Code Review → Fix*, capped to prevent runaway loops).
   - Pass compact **Handoff Envelopes** (structured summary + touched files) between dependent stages instead of re-sending full conversation logs.
   - Add 1-click **Cancel** for in-flight runs and individual workers with clean Windows process-tree termination.

---

## Planned · v0.7.0 (Safe Isolation, Approval Gates, Quota Intelligence & Studio Presets)

4. **Git Worktree Isolation + Non-Git Creative Snapshot / Rollback**:
   - For Git repositories: pin the Git root and base commit, run write-capable tasks in isolated Windows-safe Git worktrees/branches (handling long paths and NTFS locking cleanly), detect overlapping edits, and offer 1-click per-file Diff Approve / Rollback.
   - For non-Git creative workspaces (e.g., Blender `.blend`, Roblox, 3D/asset folders): provide lightweight pre-task file snapshots and 1-click rollback so non-coding studios get the same safety net.
5. **Human Approval Gates & Execution Receipts**:
   - Optional confirmation checkpoints before destructive file writes, shell commands, or external MCP mutations, paired with an auditable local receipt trail and automatic secret redaction in logs.
6. **Quota-Aware Smart Routing & User-Defined Orchestrator Failover**:
   - Periodically cache provider quota usage (`%`) and display live badges in the sidebar; surface proactive warnings when a provider nears its limit and route to a user-configured backup agent upon approval.
   - Allow an explicit Main Orchestrator fallback order (e.g., `Codex -> Antigravity -> Claude Code`) so work continues transparently if the primary orchestrator hits a quota or session error.
7. **1-Click Studio Presets & Drag-and-Drop Agent Organization**:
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

## Future · Streaming, Native Packaging & Scale

- Live streaming responses and session resumption via Codex App Server and Antigravity ACP.
- Signed Windows installers (NSIS / MSI) and automated clean-machine acceptance testing.
- Long-history pagination and full-text search indexing.
