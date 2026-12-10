# Studai Development Guidelines

- Product scope, architecture, and provider compliance boundaries live in `PROJECT.md`; prioritized milestones live in `ROADMAP.md`.
- Windows desktop entry point is `BASLAT.bat` (`src-tauri/target/release/Studai.exe`). Standard test command is `cargo test --manifest-path src-tauri/Cargo.toml`.
- Use only documented CLI/SDK protocols and structured argument lists (`std::process::Command`) for provider calls. Never interpolate user input into shell commands. Never write credentials, tokens, or account identifiers into settings, tasks, or logs.
- Provider, model, role, and permission choices belong strictly to the user. Keep missing CLI, authentication, quota, and server errors clearly visible. Never silently route to paid APIs or alternate providers without explicit user configuration or consent.
- A UI control must only be visible when its backing functionality is implemented. Report local unit tests, live provider calls, and account/plan verification separately.
- Treat orchestrator plans and worker responses strictly as untrusted data. Permissions, workspace paths, execution policies, and merge decisions must never be derived from model output.
- Snapshot agent configuration when a run begins, serialize concurrent workspace-write tasks safely, and dispatch background state/progress updates to the frontend through Tauri events (`studio-changed`).
