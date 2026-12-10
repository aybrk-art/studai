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
  <img src="https://img.shields.io/badge/Version-v0.4.0-A78BFA?style=flat-square" alt="Version v0.4.0" />
</p>

---

**Studai** is a lightweight, local-first **multi-agent AI desktop workspace** built with **Rust** and **Tauri v2 (Edge WebView2)**. Instead of paying separate API bills or jumping between terminal windows, you chat with one **Main Orchestrator** that automatically delegates specialized subtasks—in parallel—to custom AI agents powered by your official local CLIs (**OpenAI Codex CLI**, **Google Antigravity**, and **Claude Code**).

<p align="center">
  <img src="screenshots/workspace-dark.png" alt="Studai Dark Mode Workspace" width="100%" />
</p>

---

## Key Capabilities (Available Now in v0.4.0)

- **Automatic Multi-Agent Orchestration**: Create unlimited specialist agents (e.g., *UI / UX*, *Backend*, *3D Modeling / Blender*, *Roblox / Luau*, *Animation*, *Code Reviewer*). Chat naturally with the Main Orchestrator—it decides which specialists are needed, dispatches tasks in parallel (up to 4 concurrent workers), and merges results cleanly.
- **Zero Extra API Costs & Local Subscription First**: Studai never stores API keys or credentials and strips paid API environment variables (`OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, etc.) so your official CLI subscriptions (`codex login`, `agy`, `claude auth login`) are respected with zero silent fallback to paid endpoints.
- **Granular Per-Agent Permissions (`Write`, `MCP`, `Network`)**:
  - **Workspace File Write & Local Tools (`can_write`)**: Grant individual agents sandboxed permission to create/edit files and run local CLI tools (Blender, Rojo, Python, tests) strictly inside your selected project directory.
  - **MCP Server Access (`allow_mcp`)**: Enable user-configured MCP servers per agent—ideal for **Roblox Studio MCP**, **Blender MCP**, **Figma MCP**, and custom developer toolchains.
  - **Internet / Network Access (`allow_network`)**: Toggle web search and package access (`npm`, `wally`, `pip`) per agent.
- **Live Model Catalog & Unified Combobox**: Automatically discovers available models from Codex App Server (`model/list`) and Antigravity (`agy models`), supports Claude aliases (`opus`, `sonnet`, `haiku`), and allows custom model IDs.
- **Provider Quota & Session Inspector**: View live CLI versions, ChatGPT / Antigravity plan usage windows, and Claude Code authentication status directly inside the app.
- **Native Antigravity MCP Delegation**: When Google Antigravity is selected as the Main Orchestrator, Studai spins up an ephemeral, single-use localhost MCP tool (`delegate_tasks`) scoped strictly to that turn.
- **Persistent Local Workspaces & Git Diff Review**: Conversations, attached UTF-8 source files, task traces, and project folders are stored locally in SQLite (`%LOCALAPPDATA%\AI Studio\workspace.sqlite3`) with built-in Git status/diff inspection.
- **Bilingual UI (Turkish & English) + Dark / Light Themes**: Instant 1-click `TR` / `EN` language switch and obsidian dark / soft light desktop themes with full Turkish variable typography (`Geist`, `Geist Mono`, `Inter`).

<p align="center">
  <img src="screenshots/workspace-light.png" alt="Studai Light Mode Workspace" width="100%" />
</p>

---

## Quick Start (Windows 10 / 11)

### Option 1 — Download Standalone Executable (Recommended)
No Python, Rust, or Node.js installation is required to run the release binary.

1. Download **`Studai.exe`** from the latest [GitHub Release](../../releases/latest).
2. Ensure **Microsoft Edge WebView2 Runtime** is present (pre-installed on Windows 11 and modern Windows 10).
3. Install and sign in to at least one official provider CLI in your terminal:
   - **OpenAI Codex**: `codex login`
   - **Google Antigravity**: `agy`
   - **Claude Code**: `claude auth login`
4. Run **`Studai.exe`**, select a project folder, configure your specialist agents, and start chatting.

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
│   │   ├── lib.rs          # Tauri IPC bridge, SQLite storage, native dialogs & window controls
│   │   ├── engine.rs       # CLI adapters, sandboxed execution policies & bounded parallel runner
│   │   ├── model_catalog.rs# Codex stdio JSON-RPC & Antigravity model discovery
│   │   ├── account_status.rs # CLI version & subscription quota reader
│   │   ├── antigravity_manager.rs # Ephemeral localhost MCP delegation server
│   │   └── settings.rs     # Atomic v0.1 -> v0.2 JSON agent configuration
│   ├── build.rs            # Embeds local UI & fonts directly into Studai.exe
│   └── tauri.conf.json     # Tauri v2 window & CSP configuration
├── workspace.html / .css / .js # Zero-bundler local desktop UI (TR / EN, Dark / Light)
├── assets/                 # Local variable fonts (Geist, Geist Mono, Inter, Material Symbols)
├── BASLAT.bat              # Windows quick launcher
├── PROJECT.md              # Product scope & provider compliance notes
└── ROADMAP.md              # Upcoming milestones (Git worktrees, reasoning selector, quota routing)
```

---

## Türkçe Özet

**Studai**, Windows için **Rust + Tauri v2 (Edge WebView2)** ile geliştirilmiş yerel bir **çoklu yapay zeka ajan orkestratörüdür**. Tek bir ana yöneticiyle sohbet ederek **OpenAI Codex**, **Google Antigravity** ve **Claude Code** tabanlı uzman ajanlara (ör. *Modelleme / Blender*, *Roblox Studio*, *UI / UX*, *Animasyon*, *Kod İnceleme*) paralel görev dağıtabilir, ajan bazlı **Dosya Yazma**, **MCP** ve **Ağ** izinlerini tek tıkla yönetebilirsiniz.

- **Kurulum gerektirmez**: Release sayfasındaki tek `Studai.exe` dosyası Python veya Rust kurulu olmadan doğrudan çalışır (yalnızca Windows Edge WebView2 ve kullanmak istediğiniz resmi CLI oturumu yeterlidir).
- **Ek API maliyeti yok**: Ücretli API ortam değişkenlerini temizler; doğrudan mevcut resmi CLI abonelik oturumlarınızı kullanır.
- **Türkçe & İngilizce**: Sol alt çubuktan tek tıkla `TR` / `EN` dil değişimi ve koyu/açık tema desteği sunar.
- **Lisans**: [MIT License](LICENSE) — ücretsiz kullanım ve katkılara açıktır.
