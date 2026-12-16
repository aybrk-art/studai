//! AI Studio native Rust + Tauri v2 desktop window and local workspace bridge.

pub mod account_status;
pub mod antigravity_manager;
pub mod api_providers;
pub mod engine;
pub mod governance;
pub mod mcp_hub;
pub mod model_catalog;
pub mod settings;
pub mod skills_hub;
pub mod workspace_isolation;

use account_status::{cli_version, quota_snapshot, require_plan, status_text, QuotaSnapshot};
use api_providers::{
    api_provider_spec, delete_api_key, has_api_key, is_api_provider, list_api_models,
    load_api_endpoints, probe_api_provider, save_api_endpoints, save_api_key, saved_api_key_map,
    validate_base_url, API_PROVIDER_NAMES,
};
use chrono::Local;
use engine::{
    arguments, executable, head_chars, home_dir, invoke, is_failover_eligible_error,
    is_known_provider, normalize_effort, orchestrate_with_options, pick_failover_candidates,
    provider_env, run_command_timeout, Agent, HistoryMessage, InvokeOptions, TaskEvent,
    CANCELLED_MSG, CREATE_NEW_CONSOLE, PROVIDER_NAMES,
};
use governance::{
    redact_secrets, summarize_for_receipt, ApprovalHub, ApprovalOutcome, ExecutionReceipt,
    PendingApproval,
};
use mcp_hub::{
    discover_all_cli_mcp_servers, is_valid_mcp_name, load_hub_servers, save_hub_servers,
    validate_mcp_server, McpServer,
};
use skills_hub::{
    delete_studai_skill, discover_skills, is_valid_skill_id, parse_skill_md, save_studai_skill,
    slugify_skill_id, SkillInfo,
};
use workspace_isolation::{
    apply_pending_change, begin_isolation, detect_overlapping_files, finish_isolation,
    rollback_pending_change, PendingChange,
};
use model_catalog::{list_models, CLAUDE_ALIASES};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use settings::{load_agents, save_agents};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow, WindowEvent};
use uuid::Uuid;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

struct BridgeInner {
    data_dir: PathBuf,
    database: PathBuf,
    busy: Option<String>,
    cancel_flag: Option<Arc<AtomicBool>>,
    agents: BTreeMap<String, Agent>,
    mcp_hub: BTreeMap<String, McpServer>,
    discovered_mcp: Vec<McpServer>,
    skills: Vec<SkillInfo>,
    pending_changes: Vec<PendingChange>,
    pending_approvals: Vec<PendingApproval>,
    provider_ready: BTreeMap<String, bool>,
    provider_quotas: BTreeMap<String, QuotaSnapshot>,
    api_endpoints: BTreeMap<String, String>,
    api_key_saved: BTreeMap<String, bool>,
    attachments: Vec<(String, String)>,
    chat: String,
    close_after_run: bool,
}

struct AppState {
    inner: Mutex<BridgeInner>,
    approvals: ApprovalHub,
}

impl BridgeInner {
    fn new(directory: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&directory).map_err(|e| format!("Veri klasörü oluşturulamadı: {e}"))?;
        let database = directory.join("workspace.sqlite3");
        let agents = load_agents().unwrap_or_else(|_| settings::default_agents());
        let mcp_hub = load_hub_servers().unwrap_or_default();
        let api_endpoints = load_api_endpoints();
        let api_key_saved = saved_api_key_map();

        let mut bridge = Self {
            data_dir: directory,
            database,
            busy: None,
            cancel_flag: None,
            agents,
            mcp_hub,
            discovered_mcp: Vec::new(),
            skills: Vec::new(),
            pending_changes: Vec::new(),
            pending_approvals: Vec::new(),
            provider_ready: BTreeMap::new(),
            provider_quotas: BTreeMap::new(),
            api_endpoints,
            api_key_saved,
            attachments: Vec::new(),
            chat: String::new(),
            close_after_run: false,
        };

        {
            let db = bridge.open_db()?;
            db.execute_batch(
                "CREATE TABLE IF NOT EXISTS project(path TEXT PRIMARY KEY);
                 CREATE TABLE IF NOT EXISTS project_memory(path TEXT PRIMARY KEY, content TEXT NOT NULL DEFAULT '', updated TEXT NOT NULL DEFAULT '');
                 CREATE TABLE IF NOT EXISTS chat(id TEXT PRIMARY KEY, title TEXT, project TEXT, created TEXT);
                 CREATE TABLE IF NOT EXISTS event(id INTEGER PRIMARY KEY, chat TEXT, kind TEXT, body TEXT, stamp TEXT);
                 CREATE TABLE IF NOT EXISTS receipt(id TEXT PRIMARY KEY, chat TEXT NOT NULL, agent_id TEXT NOT NULL, role TEXT NOT NULL, provider TEXT NOT NULL, model TEXT NOT NULL, permissions TEXT NOT NULL, decision TEXT NOT NULL, status TEXT NOT NULL, instruction TEXT NOT NULL, summary TEXT NOT NULL, stamp TEXT NOT NULL);",
            )
            .map_err(|e| format!("Veritabanı başlatılamadı: {e}"))?;
            let existing: Option<String> = db
                .query_row("SELECT id FROM chat ORDER BY rowid DESC LIMIT 1", [], |row| row.get(0))
                .ok();
            if let Some(id) = existing {
                bridge.chat = id;
            }
        }
        if bridge.chat.is_empty() {
            bridge.chat = bridge.new_chat("")?;
        }
        bridge.refresh_skills_cache();
        Ok(bridge)
    }

    fn active_project_dir(&self) -> Option<PathBuf> {
        let db = self.open_db().ok()?;
        let proj: String = db
            .query_row("SELECT project FROM chat WHERE id=?", params![self.chat], |r| r.get(0))
            .ok()?;
        if proj.trim().is_empty() {
            return None;
        }
        let pb = PathBuf::from(proj);
        if pb.is_dir() { Some(pb) } else { None }
    }

    fn refresh_skills_cache(&mut self) {
        let proj = self.active_project_dir();
        self.skills = discover_skills(proj.as_deref());
    }

    fn open_db(&self) -> Result<Connection, String> {
        let conn = Connection::open(&self.database)
            .map_err(|e| format!("Veritabanı açılamadı: {e}"))?;
        let _ = conn.busy_timeout(Duration::from_secs(15));
        Ok(conn)
    }

    fn new_chat(&mut self, project: &str) -> Result<String, String> {
        let key = Uuid::new_v4().simple().to_string();
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S%.6f").to_string();
        let db = self.open_db()?;
        db.execute(
            "INSERT INTO chat VALUES(?,?,?,?)",
            params![key, "New conversation", project, now],
        )
        .map_err(|e| format!("Sohbet oluşturulamadı: {e}"))?;
        self.attachments.clear();
        Ok(key)
    }

    fn delete_chat(&mut self, target: &str) -> Result<(), String> {
        let clean = target.trim();
        if clean.is_empty() {
            return Err("Geçersiz sohbet kimliği.".to_string());
        }
        if self.busy.as_deref() == Some(clean) {
            return Err("Çalışan bir sohbet silinemez. Önce görevi durdur.".to_string());
        }
        {
            let db = self.open_db()?;
            db.execute("DELETE FROM event WHERE chat=?", params![clean])
                .map_err(|e| format!("Sohbet olayları silinemedi: {e}"))?;
            db.execute("DELETE FROM receipt WHERE chat=?", params![clean])
                .map_err(|e| format!("Sohbet makbuzları silinemedi: {e}"))?;
            db.execute("DELETE FROM chat WHERE id=?", params![clean])
                .map_err(|e| format!("Sohbet silinemedi: {e}"))?;
        }
        self.pending_changes.retain(|c| c.chat_id != clean);
        self.pending_approvals.retain(|p| p.chat_id != clean);

        if self.chat == clean {
            let next_id: Option<String> = self
                .open_db()
                .ok()
                .and_then(|db| {
                    db.query_row("SELECT id FROM chat ORDER BY rowid DESC LIMIT 1", [], |r| r.get(0))
                        .ok()
                });
            self.chat = match next_id {
                Some(id) => id,
                None => self.new_chat("")?,
            };
            self.attachments.clear();
            self.refresh_skills_cache();
        }
        Ok(())
    }

    fn record_event(&self, chat: &str, kind: &str, value: &Value) -> Result<(), String> {
        let now = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        let sanitized = sanitize_event_value(kind, value);
        let body = serde_json::to_string(&sanitized).map_err(|e| e.to_string())?;
        let db = self.open_db()?;
        db.execute(
            "INSERT INTO event(chat,kind,body,stamp) VALUES(?,?,?,?)",
            params![chat, kind, body, now],
        )
        .map_err(|e| format!("Olay kaydedilemedi: {e}"))?;
        Ok(())
    }

    fn record_receipt(&self, r: &ExecutionReceipt) -> Result<(), String> {
        let db = self.open_db()?;
        db.execute(
            "INSERT OR REPLACE INTO receipt(id,chat,agent_id,role,provider,model,permissions,decision,status,instruction,summary,stamp) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
            params![
                r.id,
                r.chat,
                r.agent_id,
                r.role,
                r.provider,
                r.model,
                r.permissions,
                r.decision,
                r.status,
                redact_secrets(&r.instruction),
                summarize_for_receipt(&r.summary),
                r.stamp,
            ],
        )
        .map_err(|e| format!("İşlem makbuzu kaydedilemedi: {e}"))?;
        Ok(())
    }

    fn snapshot(&self) -> Result<Value, String> {
        let db = self.open_db()?;

        let mut stmt = db
            .prepare("SELECT id,title,project FROM chat ORDER BY rowid DESC")
            .map_err(|e| e.to_string())?;
        let chats: Vec<Value> = stmt
            .query_map([], |row| {
                Ok(json!([
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ]))
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut estmt = db
            .prepare("SELECT kind,body,stamp FROM event WHERE chat=? ORDER BY id")
            .map_err(|e| e.to_string())?;
        let events: Vec<Value> = estmt
            .query_map(params![self.chat], |row| {
                let kind: String = row.get(0)?;
                let raw_body: String = row.get(1)?;
                let stamp: String = row.get(2)?;
                let parsed: Value = serde_json::from_str(&raw_body).unwrap_or(Value::String(raw_body));
                Ok(json!([kind, parsed, stamp]))
            })
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut pstmt = db
            .prepare("SELECT path FROM project ORDER BY path")
            .map_err(|e| e.to_string())?;
        let projects: Vec<String> = pstmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let project_set: HashSet<&str> = projects.iter().map(String::as_str).collect();
        let mut mstmt = db
            .prepare("SELECT path, content FROM project_memory")
            .map_err(|e| e.to_string())?;
        let mut project_memories: BTreeMap<String, String> = BTreeMap::new();
        for pair in mstmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
        {
            if project_set.contains(pair.0.as_str()) && !pair.1.trim().is_empty() {
                project_memories.insert(pair.0, pair.1);
            }
        }

        let files: Vec<String> = self.attachments.iter().map(|(n, _)| n.clone()).collect();
        let os_name = match env::consts::OS {
            "windows" => "Windows",
            "macos" => "macOS",
            "linux" => "Linux",
            other => other,
        };
        let arch_name = match env::consts::ARCH {
            "x86_64" => "AMD64",
            "aarch64" => "ARM64",
            other => other,
        };

        let provider_installed: BTreeMap<&str, bool> = PROVIDER_NAMES
            .iter()
            .map(|&p| (p, executable(p).is_ok()))
            .collect();

        let overlapping_files: Vec<String> = detect_overlapping_files(&self.pending_changes)
            .into_iter()
            .collect();

        let receipts: Vec<ExecutionReceipt> = db
            .prepare("SELECT id,chat,agent_id,role,provider,model,permissions,decision,status,instruction,summary,stamp FROM receipt ORDER BY rowid DESC LIMIT 40")
            .ok()
            .and_then(|mut s| {
                s.query_map([], |row| {
                    Ok(ExecutionReceipt {
                        id: row.get(0)?,
                        chat: row.get(1)?,
                        agent_id: row.get(2)?,
                        role: row.get(3)?,
                        provider: row.get(4)?,
                        model: row.get(5)?,
                        permissions: row.get(6)?,
                        decision: row.get(7)?,
                        status: row.get(8)?,
                        instruction: row.get(9)?,
                        summary: row.get(10)?,
                        stamp: row.get(11)?,
                    })
                })
                .ok()
                .map(|rows| rows.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();

        let api_provider_specs: BTreeMap<&str, Value> = API_PROVIDER_NAMES
            .iter()
            .filter_map(|&p| {
                api_provider_spec(p).map(|s| {
                    (
                        p,
                        json!({
                            "default_base_url": s.default_base_url,
                            "requires_key": s.requires_key,
                            "is_local": s.is_local,
                            "default_model": s.default_model,
                        }),
                    )
                })
            })
            .collect();

        Ok(json!({
            "chat": self.chat,
            "chats": chats,
            "events": events,
            "projects": projects,
            "project_memories": project_memories,
            "agents": self.agents,
            "mcp_hub": self.mcp_hub,
            "discovered_mcp": self.discovered_mcp,
            "skills": self.skills,
            "pending_changes": self.pending_changes,
            "pending_approvals": self.pending_approvals,
            "receipts": receipts,
            "overlapping_files": overlapping_files,
            "providers": PROVIDER_NAMES,
            "api_providers": API_PROVIDER_NAMES,
            "api_provider_specs": api_provider_specs,
            "api_endpoints": self.api_endpoints,
            "api_key_saved": self.api_key_saved,
            "provider_installed": provider_installed,
            "provider_ready": self.provider_ready,
            "provider_quotas": self.provider_quotas,
            "busy": self.busy,
            "files": files,
            "system": format!("{os_name} {arch_name}"),
        }))
    }
}

fn sanitize_json_strings(val: &Value) -> Value {
    match val {
        Value::String(s) => Value::String(redact_secrets(s)),
        Value::Array(arr) => Value::Array(arr.iter().map(sanitize_json_strings).collect()),
        Value::Object(map) => {
            let mut out = serde_json::Map::with_capacity(map.len());
            for (k, v) in map {
                out.insert(k.clone(), sanitize_json_strings(v));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn sanitize_event_value(kind: &str, value: &Value) -> Value {
    match kind {
        "log" | "task" | "error" | "assistant" => sanitize_json_strings(value),
        _ => value.clone(),
    }
}

fn emit_changed(app: &AppHandle, message: &str) {
    let _ = app.emit("studio-changed", message);
}

fn spawn_provider_probe(app: AppHandle, state: Arc<AppState>) {
    for &provider in &PROVIDER_NAMES {
        let app_clone = app.clone();
        let state_clone = Arc::clone(&state);
        thread::spawn(move || {
            let snap = quota_snapshot(provider);
            {
                let mut guard = state_clone.inner.lock().unwrap();
                guard.provider_ready.insert(provider.to_string(), snap.connected);
                guard.provider_quotas.insert(provider.to_string(), snap);
            }
            emit_changed(&app_clone, "state");
        });
    }
    let endpoints = {
        let guard = state.inner.lock().unwrap();
        guard.api_endpoints.clone()
    };
    for &provider in &API_PROVIDER_NAMES {
        let Some(spec) = api_provider_spec(provider) else { continue };
        let key_saved = has_api_key(provider);
        if spec.requires_key && !key_saved {
            let mut guard = state.inner.lock().unwrap();
            guard.provider_ready.insert(provider.to_string(), false);
            guard.api_key_saved.insert(provider.to_string(), false);
            continue;
        }
        let app_clone = app.clone();
        let state_clone = Arc::clone(&state);
        let custom_url = endpoints.get(provider).cloned();
        thread::spawn(move || {
            let (connected, _) = probe_api_provider(provider, custom_url.as_deref());
            {
                let mut guard = state_clone.inner.lock().unwrap();
                guard.provider_ready.insert(provider.to_string(), connected);
                guard.api_key_saved.insert(provider.to_string(), key_saved);
            }
            emit_changed(&app_clone, "state");
        });
    }
}

fn spawn_mcp_discovery(app: AppHandle, state: Arc<AppState>) {
    thread::spawn(move || {
        let found = discover_all_cli_mcp_servers();
        {
            let mut guard = state.inner.lock().unwrap();
            guard.discovered_mcp = found;
        }
        emit_changed(&app, "state");
    });
}

fn manage_provider_cli(provider: &str, mode: &str) -> Result<String, String> {
    if !PROVIDER_NAMES.contains(&provider) {
        return Err("Geçersiz sağlayıcı.".to_string());
    }
    if mode != "install" && mode != "update" {
        return Err("Geçersiz CLI işlemi.".to_string());
    }

    let env_map: HashMap<String, String> = env::vars().collect();
    let summarize = |out: engine::RunOutput, fallback_ok: &str| -> Result<String, String> {
        let combined = format!("{}\n{}", out.stdout.trim(), out.stderr.trim()).trim().to_string();
        if out.status_code != 0 {
            let detail = if combined.is_empty() {
                format!("İşlem başarısız (çıkış {}).", out.status_code)
            } else {
                engine::tail_chars(&combined, 1200)
            };
            return Err(detail);
        }
        Ok(if combined.is_empty() {
            fallback_ok.to_string()
        } else {
            engine::tail_chars(&combined, 1200)
        })
    };

    let msg = match (provider, mode) {
        ("Codex", "install") => {
            let out = run_command_timeout(
                "npm.cmd",
                &[
                    "install".into(),
                    "-g".into(),
                    "@openai/codex@latest".into(),
                ],
                None,
                Some(&env_map),
                None,
                Duration::from_secs(180),
            )
            .map_err(|e| {
                if e.contains("başlatılamadı") {
                    "npm bulunamadı. Codex CLI kurulumu için önce Node.js LTS kur (https://nodejs.org veya `winget install OpenJS.NodeJS.LTS`).".to_string()
                } else {
                    e
                }
            })?;
            summarize(out, "Codex CLI kuruldu.")?
        }
        ("Codex", "update") => {
            let is_npm = executable("Codex")
                .map(|p| p.to_ascii_lowercase().contains("node_modules"))
                .unwrap_or(true);
            if is_npm {
                let out = run_command_timeout(
                    "npm.cmd",
                    &[
                        "install".into(),
                        "-g".into(),
                        "@openai/codex@latest".into(),
                    ],
                    None,
                    Some(&env_map),
                    None,
                    Duration::from_secs(180),
                )
                .map_err(|e| {
                    if e.contains("başlatılamadı") {
                        "npm bulunamadı. Güncellemek için Node.js / npm gereklidir.".to_string()
                    } else {
                        e
                    }
                })?;
                summarize(out, "Codex CLI güncellendi.")?
            } else {
                let binary = executable("Codex")?;
                let out = run_command_timeout(
                    &binary,
                    &["update".into()],
                    None,
                    Some(&env_map),
                    None,
                    Duration::from_secs(120),
                )?;
                summarize(out, "Codex CLI güncellendi.")?
            }
        }
        ("Claude Code", "install") => {
            let out = run_command_timeout(
                "powershell.exe",
                &[
                    "-NoProfile".into(),
                    "-ExecutionPolicy".into(),
                    "Bypass".into(),
                    "-Command".into(),
                    "irm https://claude.ai/install.ps1 | iex".into(),
                ],
                None,
                Some(&env_map),
                None,
                Duration::from_secs(180),
            )?;
            summarize(out, "Claude Code CLI kuruldu.")?
        }
        ("Claude Code", "update") => {
            let binary = executable("Claude Code")?;
            let out = run_command_timeout(
                &binary,
                &["update".into()],
                None,
                Some(&env_map),
                None,
                Duration::from_secs(120),
            )?;
            summarize(out, "Claude Code CLI güncellendi.")?
        }
        ("Antigravity", "update") => {
            let binary = executable("Antigravity")?;
            let out = run_command_timeout(
                &binary,
                &["update".into()],
                None,
                Some(&env_map),
                None,
                Duration::from_secs(120),
            )?;
            summarize(out, "Antigravity CLI güncellendi.")?
        }
        ("Antigravity", "install") => {
            #[cfg(windows)]
            {
                let _ = Command::new("explorer.exe")
                    .arg("https://antigravity.google/download")
                    .spawn();
            }
            "Resmi Antigravity indirme sayfası tarayıcıda açıldı (https://antigravity.google/download). Kurulumdan sonra Yenile'ye tıkla.".to_string()
        }
        _ => return Err("Desteklenmeyen CLI işlemi.".to_string()),
    };

    if let Ok(ver) = cli_version(provider) {
        Ok(format!("{ver}\n{msg}"))
    } else {
        Ok(msg)
    }
}

fn handle_action(
    app: &AppHandle,
    window: &WebviewWindow,
    state: &Arc<AppState>,
    action: &str,
    arg: Value,
) -> Result<Value, String> {
    match action {
        "state" => {
            let guard = state.inner.lock().unwrap();
            guard.snapshot()
        }
        "send" => {
            let (text, effort_raw) = if let Some(s) = arg.as_str() {
                (s.to_string(), "")
            } else {
                (
                    arg.get("text").and_then(Value::as_str).unwrap_or("").to_string(),
                    arg.get("effort").and_then(Value::as_str).unwrap_or(""),
                )
            };
            let effort_override = normalize_effort(effort_raw)?;
            let (chat, question, project_dir, project_memory, agents_snap, mcp_hub_snap, discovered_mcp_snap, skills_snap, data_dir_snap, quotas_snap, api_endpoints_snap, history, cancel_flag) = {
                let mut guard = state.inner.lock().unwrap();
                if guard.busy.is_some() || text.trim().is_empty() {
                    return Err("Mesaj boş veya bir görev çalışıyor.".to_string());
                }
                let snap = guard.snapshot()?;
                let chat = guard.chat.clone();
                let project = snap["chats"]
                    .as_array()
                    .and_then(|arr| {
                        arr.iter().find_map(|c| {
                            if c[0].as_str() == Some(chat.as_str()) {
                                c[2].as_str().map(String::from)
                            } else {
                                None
                            }
                        })
                    })
                    .unwrap_or_default();

                let project_in_list = snap["projects"]
                    .as_array()
                    .map(|arr| arr.iter().any(|p| p.as_str() == Some(project.as_str())))
                    .unwrap_or(false);
                let project_dir = if !project.is_empty() && project_in_list {
                    let pb = PathBuf::from(&project);
                    if pb.is_dir() { Some(pb) } else { None }
                } else {
                    None
                };
                let project_memory: Option<String> = if !project.is_empty() && project_in_list {
                    snap["project_memories"]
                        .get(&project)
                        .and_then(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                } else {
                    None
                };

                let mut question = text.clone();
                if !project.is_empty() {
                    question.push_str("\nSeçili proje klasörü: ");
                    question.push_str(&project);
                }
                for (name, content) in &guard.attachments {
                    question.push_str(&format!("\nEklenmiş metin dosyası {name}:\n{content}\n"));
                }

                let agents_snap = guard.agents.clone();
                let mcp_hub_snap = guard.mcp_hub.clone();
                let discovered_mcp_snap = guard.discovered_mcp.clone();
                let skills_snap = discover_skills(project_dir.as_deref());
                let data_dir_snap = guard.data_dir.clone();
                let quotas_snap = guard.provider_quotas.clone();
                let api_endpoints_snap = guard.api_endpoints.clone();
                guard.skills = skills_snap.clone();
                let main_agent = agents_snap.get("main");
                let main_provider = main_agent.map(|a| a.provider.as_str()).unwrap_or("Codex");
                let provider_available = |p: &str| {
                    if let Some(spec) = api_provider_spec(p) {
                        !spec.requires_key || has_api_key(p)
                    } else {
                        executable(p).is_ok()
                    }
                };
                let has_main = provider_available(main_provider)
                    || main_agent
                        .map(|a| a.failover_order.iter().any(|p| provider_available(p)))
                        .unwrap_or(false);
                if !has_main {
                    if is_api_provider(main_provider) {
                        return Err(format!(
                            "{main_provider} için API anahtarı kayıtlı değil. Model Sağlayıcıları ekranından ekle."
                        ));
                    }
                    executable(main_provider)?;
                }

                let history: Vec<HistoryMessage> = snap["events"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|ev| {
                                let k = ev[0].as_str()?;
                                if k != "user" && k != "assistant" {
                                    return None;
                                }
                                let content = ev[1]
                                    .get("context")
                                    .or_else(|| ev[1].get("text"))
                                    .and_then(Value::as_str)?
                                    .to_string();
                                Some(HistoryMessage {
                                    role: k.to_string(),
                                    content,
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                if history.is_empty() {
                    let title: String = text.trim().chars().take(60).collect();
                    let db = guard.open_db()?;
                    let _ = db.execute("UPDATE chat SET title=? WHERE id=?", params![title, chat]);
                }

                let files: Vec<String> = guard.attachments.iter().map(|(n, _)| n.clone()).collect();
                let cancel_flag = Arc::new(AtomicBool::new(false));
                guard.busy = Some(chat.clone());
                guard.cancel_flag = Some(Arc::clone(&cancel_flag));
                guard.attachments.clear();
                guard.record_event(
                    &chat,
                    "user",
                    &json!({"text": text, "context": question, "files": files}),
                )?;
                (chat, question, project_dir, project_memory, agents_snap, mcp_hub_snap, discovered_mcp_snap, skills_snap, data_dir_snap, quotas_snap, api_endpoints_snap, history, cancel_flag)
            };
            emit_changed(app, "state");

            let app_clone = app.clone();
            let state_clone = Arc::clone(state);
            thread::spawn(move || {
                let record_and_emit = |kind: &str, val: Value| {
                    let guard = state_clone.inner.lock().unwrap();
                    let _ = guard.record_event(&chat, kind, &val);
                    drop(guard);
                    emit_changed(&app_clone, "state");
                };

                let outcome = orchestrate_with_options(
                    &question,
                    &agents_snap,
                    &history,
                    project_dir.as_deref(),
                    project_memory.as_deref(),
                    &skills_snap,
                    effort_override,
                    Some(cancel_flag.as_ref()),
                    &|msg| record_and_emit("log", Value::String(msg.to_string())),
                    &|agent, prompt, opts| {
                        let aid = agents_snap
                            .iter()
                            .find(|(_, a)| {
                                a.role == agent.role
                                    && a.provider == agent.provider
                                    && a.model == agent.model
                            })
                            .map(|(k, _)| k.as_str())
                            .unwrap_or("worker");
                        let is_specialist = aid != "main";

                        let mut perms_vec: Vec<String> = Vec::new();
                        if opts.policy.allow_write {
                            perms_vec.push("write".to_string());
                        }
                        if opts.policy.allow_mcp {
                            perms_vec.push("mcp".to_string());
                        }
                        if opts.policy.allow_network {
                            perms_vec.push("network".to_string());
                        }
                        if perms_vec.is_empty() {
                            perms_vec.push("read-only".to_string());
                        }
                        let perms_csv = perms_vec.join(",");
                        let model_label = if agent.model.is_empty() {
                            "default".to_string()
                        } else {
                            agent.model.clone()
                        };
                        let redacted_prompt = head_chars(&redact_secrets(prompt), 360);

                        let mut decision_label = "auto".to_string();
                        if is_specialist && !opts.is_subagent && agent.require_approval {
                            let gate_id = Uuid::new_v4().simple().to_string();
                            let slot = state_clone.approvals.register(&gate_id);
                            let ws_str = opts
                                .workspace_dir
                                .map(|d| d.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let created_at = Local::now().format("%H:%M:%S").to_string();
                            {
                                let mut guard = state_clone.inner.lock().unwrap();
                                guard.pending_approvals.push(PendingApproval {
                                    id: gate_id.clone(),
                                    chat_id: chat.clone(),
                                    agent_id: aid.to_string(),
                                    role: agent.role.clone(),
                                    provider: agent.provider.clone(),
                                    model: model_label.clone(),
                                    permissions: perms_vec.clone(),
                                    workspace: ws_str,
                                    instruction: redacted_prompt.clone(),
                                    created_at,
                                });
                            }
                            record_and_emit(
                                "log",
                                Value::String(format!("{} · İnsan onayı bekleniyor…", agent.role)),
                            );

                            let decision = state_clone.approvals.wait_for(
                                &gate_id,
                                &slot,
                                Some(cancel_flag.as_ref()),
                            );
                            {
                                let mut guard = state_clone.inner.lock().unwrap();
                                guard.pending_approvals.retain(|p| p.id != gate_id);
                            }
                            emit_changed(&app_clone, "state");

                            match decision {
                                ApprovalOutcome::Approved => {
                                    decision_label = "approved".to_string();
                                    record_and_emit(
                                        "log",
                                        Value::String(format!("{} · Kullanıcı onayı verildi", agent.role)),
                                    );
                                }
                                ApprovalOutcome::Denied => {
                                    let receipt = ExecutionReceipt {
                                        id: Uuid::new_v4().simple().to_string(),
                                        chat: chat.clone(),
                                        agent_id: aid.to_string(),
                                        role: agent.role.clone(),
                                        provider: agent.provider.clone(),
                                        model: model_label,
                                        permissions: perms_csv,
                                        decision: "denied".to_string(),
                                        status: "denied".to_string(),
                                        instruction: redacted_prompt,
                                        summary: "User denied execution at approval gate.".to_string(),
                                        stamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                                    };
                                    {
                                        let guard = state_clone.inner.lock().unwrap();
                                        let _ = guard.record_receipt(&receipt);
                                    }
                                    record_and_emit(
                                        "log",
                                        Value::String(format!("{} · Kullanıcı tarafından reddedildi", agent.role)),
                                    );
                                    return Err("İşlem kullanıcı tarafından onaylanmadı.".to_string());
                                }
                                ApprovalOutcome::Cancelled => {
                                    let receipt = ExecutionReceipt {
                                        id: Uuid::new_v4().simple().to_string(),
                                        chat: chat.clone(),
                                        agent_id: aid.to_string(),
                                        role: agent.role.clone(),
                                        provider: agent.provider.clone(),
                                        model: model_label,
                                        permissions: perms_csv,
                                        decision: "denied".to_string(),
                                        status: "cancelled".to_string(),
                                        instruction: redacted_prompt,
                                        summary: "Cancelled while awaiting approval.".to_string(),
                                        stamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                                    };
                                    {
                                        let guard = state_clone.inner.lock().unwrap();
                                        let _ = guard.record_receipt(&receipt);
                                    }
                                    return Err(CANCELLED_MSG.to_string());
                                }
                            }
                        }

                        let iso_session = if opts.policy.allow_write {
                            opts.workspace_dir.and_then(|dir| begin_isolation(dir, &data_dir_snap).ok())
                        } else {
                            None
                        };
                        let effective_dir = iso_session
                            .as_ref()
                            .map(|s| s.execution_dir())
                            .or(opts.workspace_dir);
                        let effective_prompt = if let (Some(ref sess), Some(orig_dir)) = (&iso_session, opts.workspace_dir) {
                            if sess.kind_label() == "worktree" {
                                let orig_s = orig_dir.to_string_lossy();
                                let wt_s = sess.execution_dir().to_string_lossy();
                                record_and_emit(
                                    "log",
                                    Value::String(format!("{} · İzole Git worktree açıldı", agent.role)),
                                );
                                prompt.replace(orig_s.as_ref(), wt_s.as_ref())
                            } else {
                                record_and_emit(
                                    "log",
                                    Value::String(format!("{} · Görev öncesi snapshot alındı", agent.role)),
                                );
                                prompt.to_string()
                            }
                        } else {
                            prompt.to_string()
                        };

                        let failover_candidates =
                            pick_failover_candidates(aid, agent, &quotas_snap);
                        let primary_exhausted = quotas_snap
                            .get(&agent.provider)
                            .map(|q| q.remaining_pct == Some(0))
                            .unwrap_or(false);

                        let mut used_provider = agent.provider.clone();
                        let mut used_model = model_label.clone();
                        let make_opts = |prov: &str| InvokeOptions {
                            workspace_dir: effective_dir,
                            mcp_hub: Some(&mcp_hub_snap),
                            discovered_mcp: Some(&discovered_mcp_snap),
                            cancel: Some(cancel_flag.as_ref()),
                            api_base_url: api_endpoints_snap.get(prov).map(String::as_str),
                            ..opts
                        };

                        let mut invoke_res = if primary_exhausted && !failover_candidates.is_empty() {
                            Err(format!("{} kotası %0 (tükenmiş).", agent.provider))
                        } else {
                            invoke(agent, &effective_prompt, make_opts(&agent.provider))
                        };

                        if let Err(ref primary_err) = invoke_res {
                            if is_failover_eligible_error(primary_err)
                                && !failover_candidates.is_empty()
                                && !cancel_flag.load(Ordering::Relaxed)
                            {
                                for backup_provider in &failover_candidates {
                                    record_and_emit(
                                        "log",
                                        Value::String(format!(
                                            "{} · {} kota/hız sınırına ulaştı → kullanıcı yedek sırası ile {} devraldı",
                                            agent.role, used_provider, backup_provider
                                        )),
                                    );
                                    let mut backup_agent = agent.clone();
                                    backup_agent.provider = backup_provider.clone();
                                    backup_agent.model = String::new();
                                    used_provider = backup_provider.clone();
                                    used_model = "default".to_string();
                                    let next_res = invoke(
                                        &backup_agent,
                                        &effective_prompt,
                                        make_opts(backup_provider),
                                    );
                                    let stop_retry = match &next_res {
                                        Ok(_) => true,
                                        Err(e) => !is_failover_eligible_error(e),
                                    };
                                    invoke_res = next_res;
                                    if stop_retry || cancel_flag.load(Ordering::Relaxed) {
                                        break;
                                    }
                                }
                            }
                        }

                        if let Some(sess) = iso_session {
                            if let Ok(Some(pending)) = finish_isolation(sess, &chat, aid, &agent.role) {
                                let count = pending.files.len();
                                let kind_txt = if pending.kind == "worktree" { "Git Worktree" } else { "Snapshot" };
                                {
                                    let mut guard = state_clone.inner.lock().unwrap();
                                    guard.pending_changes.push(pending);
                                }
                                record_and_emit(
                                    "log",
                                    Value::String(format!(
                                        "{} · {count} dosya değişikliği inceleme için hazır ({kind_txt})",
                                        agent.role
                                    )),
                                );
                            }
                        }

                        if is_specialist {
                            let (status_str, summary_raw) = match &invoke_res {
                                Ok(out) => ("completed", out.as_str()),
                                Err(err) if err == CANCELLED_MSG => ("cancelled", err.as_str()),
                                Err(err) => ("failed", err.as_str()),
                            };
                            let receipt = ExecutionReceipt {
                                id: Uuid::new_v4().simple().to_string(),
                                chat: chat.clone(),
                                agent_id: aid.to_string(),
                                role: if opts.is_subagent {
                                    format!("{} ↳ Subagent", agent.role)
                                } else {
                                    agent.role.clone()
                                },
                                provider: used_provider,
                                model: used_model,
                                permissions: perms_csv,
                                decision: decision_label,
                                status: status_str.to_string(),
                                instruction: redacted_prompt,
                                summary: summary_raw.to_string(),
                                stamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            };
                            {
                                let guard = state_clone.inner.lock().unwrap();
                                let _ = guard.record_receipt(&receipt);
                            }
                            emit_changed(&app_clone, "state");
                        }

                        invoke_res
                    },
                    Some(&|ev: TaskEvent| {
                        let role = agents_snap
                            .get(&ev.agent_id)
                            .map(|a| a.role.clone())
                            .unwrap_or_else(|| ev.agent_id.clone());
                        record_and_emit(
                            "task",
                            json!({
                                "step_id": ev.step_id,
                                "depends_on": ev.depends_on,
                                "parent_step_id": ev.parent_step_id,
                                "depth": ev.depth,
                                "subagent_role": ev.subagent_role,
                                "agent_id": ev.agent_id,
                                "status": ev.status,
                                "instruction": ev.instruction,
                                "detail": ev.detail,
                                "role": role,
                            }),
                        );
                    }),
                    4,
                );

                match outcome {
                    Ok(answer) => {
                        let main_agent = &agents_snap["main"];
                        let model = if main_agent.model.is_empty() {
                            main_agent.provider.clone()
                        } else {
                            main_agent.model.clone()
                        };
                        record_and_emit("assistant", json!({"text": answer, "model": model}));
                    }
                    Err(err) => {
                        record_and_emit("error", Value::String(err));
                    }
                }

                let should_exit = {
                    let mut guard = state_clone.inner.lock().unwrap();
                    guard.busy = None;
                    guard.cancel_flag = None;
                    guard.close_after_run
                };
                emit_changed(&app_clone, "state");
                if should_exit {
                    app_clone.exit(0);
                }
            });
            Ok(Value::Null)
        }
        "cancel" => {
            let mut active_chat: Option<String> = None;
            {
                let mut guard = state.inner.lock().unwrap();
                if let Some(ref flag) = guard.cancel_flag {
                    flag.store(true, Ordering::Relaxed);
                    active_chat = guard.busy.clone();
                }
                guard.pending_approvals.clear();
            }
            state.approvals.cancel_all();
            if let Some(chat_id) = active_chat {
                let guard = state.inner.lock().unwrap();
                let _ = guard.record_event(
                    &chat_id,
                    "log",
                    &Value::String("Durdurma isteği gönderildi…".to_string()),
                );
                drop(guard);
                emit_changed(app, "state");
            }
            Ok(Value::Null)
        }
        "approve" | "deny" => {
            let id = arg.as_str().unwrap_or("").trim().to_string();
            if id.is_empty() {
                return Err("Geçersiz onay kimliği.".to_string());
            }
            let decision = if action == "approve" {
                ApprovalOutcome::Approved
            } else {
                ApprovalOutcome::Denied
            };
            state.approvals.resolve(&id, decision);
            {
                let mut guard = state.inner.lock().unwrap();
                guard.pending_approvals.retain(|p| p.id != id);
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "chat" => {
            let target = arg.as_str().unwrap_or("").to_string();
            let mut guard = state.inner.lock().unwrap();
            if !guard.attachments.is_empty() {
                return Err("Önce ekleri gönder veya kaldır.".to_string());
            }
            let snap = guard.snapshot()?;
            let exists = snap["chats"]
                .as_array()
                .map(|arr| arr.iter().any(|r| r[0].as_str() == Some(target.as_str())))
                .unwrap_or(false);
            if exists {
                guard.chat = target;
            }
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "delete_chat" => {
            let target = arg.as_str().unwrap_or("").to_string();
            let mut guard = state.inner.lock().unwrap();
            guard.delete_chat(&target)?;
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "new" | "project" | "folder" => {
            {
                let guard = state.inner.lock().unwrap();
                if !guard.attachments.is_empty() {
                    return Err("Önce ekleri gönder veya kaldır.".to_string());
                }
            }
            let chosen = if action == "folder" {
                let Some(folder) = rfd::FileDialog::new()
                    .set_title("Proje klasörünü seç")
                    .pick_folder()
                else {
                    return Ok(Value::Null);
                };
                folder.to_string_lossy().into_owned()
            } else {
                arg.as_str().unwrap_or("").to_string()
            };

            let mut guard = state.inner.lock().unwrap();
            if action == "folder" {
                let db = guard.open_db()?;
                db.execute("INSERT OR IGNORE INTO project VALUES(?)", params![chosen])
                    .map_err(|e| e.to_string())?;
            }
            let recent: Option<String> = {
                let db = guard.open_db()?;
                db.query_row(
                    "SELECT id FROM chat WHERE project=? ORDER BY rowid DESC LIMIT 1",
                    params![chosen],
                    |row| row.get(0),
                )
                .ok()
            };
            guard.chat = if let Some(id) = recent.filter(|_| action != "new") {
                id
            } else {
                guard.new_chat(&chosen)?
            };
            guard.refresh_skills_cache();
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "unlist" => {
            let target = arg.as_str().unwrap_or("");
            let guard = state.inner.lock().unwrap();
            let db = guard.open_db()?;
            db.execute("DELETE FROM project WHERE path=?", params![target])
                .map_err(|e| e.to_string())?;
            db.execute("DELETE FROM project_memory WHERE path=?", params![target])
                .map_err(|e| e.to_string())?;
            db.execute("UPDATE chat SET project='' WHERE project=?", params![target])
                .map_err(|e| e.to_string())?;
            drop(db);
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "save_memory" => {
            let project = arg.get("project").and_then(Value::as_str).unwrap_or("").trim();
            let raw = arg.get("content").and_then(Value::as_str).unwrap_or("");
            let content = head_chars(raw.trim(), 4000);
            if project.is_empty() {
                return Err("Önce bir proje klasörü seç.".to_string());
            }
            let guard = state.inner.lock().unwrap();
            let db = guard.open_db()?;
            let exists: bool = db
                .query_row("SELECT 1 FROM project WHERE path=?", params![project], |_| Ok(true))
                .unwrap_or(false);
            if !exists {
                return Err("Proje listesinde kayıtlı klasör bulunamadı.".to_string());
            }
            if content.is_empty() {
                db.execute("DELETE FROM project_memory WHERE path=?", params![project])
                    .map_err(|e| e.to_string())?;
            } else {
                let now = Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
                db.execute(
                    "INSERT INTO project_memory(path, content, updated) VALUES(?,?,?) \
                     ON CONFLICT(path) DO UPDATE SET content=excluded.content, updated=excluded.updated",
                    params![project, content, now],
                )
                .map_err(|e| e.to_string())?;
            }
            drop(db);
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "attach" => {
            let start_dir = arg.as_str().unwrap_or("");
            let mut picker = rfd::FileDialog::new().set_title("Metin dosyası ekle");
            if !start_dir.is_empty() {
                picker = picker.set_directory(start_dir);
            }
            let Some(paths) = picker.pick_files() else {
                return Ok(Value::Null);
            };
            let mut additions = Vec::new();
            for path in paths {
                let meta = fs::metadata(&path).map_err(|e| format!("Dosya okunamadı: {e}"))?;
                if meta.len() > 64_000 {
                    return Err("Dosya başına sınır 64 KB.".to_string());
                }
                let raw = fs::read(&path).map_err(|e| format!("Dosya okunamadı: {e}"))?;
                let text = String::from_utf8(raw)
                    .map_err(|_| "UTF-8 metin dosyası seç.".to_string())?;
                let clean = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
                if clean.contains('\0') {
                    return Err("UTF-8 metin dosyası seç.".to_string());
                }
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "dosya".to_string());
                additions.push((name, clean));
            }
            let mut guard = state.inner.lock().unwrap();
            let total: usize = guard
                .attachments
                .iter()
                .chain(additions.iter())
                .map(|(_, c)| c.chars().count())
                .sum();
            if total > 100_000 {
                return Err("Eklerin toplam sınırı 100.000 karakter.".to_string());
            }
            guard.attachments.extend(additions);
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "detach" => {
            let idx = arg.as_u64().ok_or_else(|| "Geçersiz ek dizini.".to_string())? as usize;
            let mut guard = state.inner.lock().unwrap();
            if idx < guard.attachments.len() {
                guard.attachments.remove(idx);
            }
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "save" | "delete" => {
            let mut guard = state.inner.lock().unwrap();
            let mut updated = guard.agents.clone();
            if action == "delete" {
                let key = arg.as_str().unwrap_or("");
                if key == "main" {
                    return Err("Ana yönetici gerekli.".to_string());
                }
                updated.remove(key);
            } else {
                let id_str = arg.get("id").and_then(Value::as_str).unwrap_or("");
                let key = if id_str.is_empty() {
                    Uuid::new_v4().simple().to_string()
                } else {
                    id_str.to_string()
                };
                let provider = arg.get("provider").and_then(Value::as_str).unwrap_or("").to_string();
                let model = arg.get("model").and_then(Value::as_str).unwrap_or("").trim().to_string();
                let role = arg.get("role").and_then(Value::as_str).unwrap_or("").trim().to_string();
                let enabled = key == "main" || arg.get("enabled").and_then(Value::as_bool).unwrap_or(true);
                let can_write = key != "main" && arg.get("can_write").and_then(Value::as_bool).unwrap_or(false);
                let allow_mcp = key != "main" && arg.get("allow_mcp").and_then(Value::as_bool).unwrap_or(false);
                let allow_network = key != "main" && arg.get("allow_network").and_then(Value::as_bool).unwrap_or(false);
                let require_approval = key != "main" && arg.get("require_approval").and_then(Value::as_bool).unwrap_or(false);
                let can_spawn_subagents = key != "main" && arg.get("can_spawn_subagents").and_then(Value::as_bool).unwrap_or(false);
                let fallback_provider = if key != "main" {
                    arg.get("fallback_provider")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim()
                        .to_string()
                } else {
                    String::new()
                };
                let failover_order: Vec<String> = if key == "main" {
                    arg.get("failover_order")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_str)
                                .map(str::trim)
                                .filter(|p| is_known_provider(p))
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                let expertise = if key != "main" {
                    arg.get("expertise").and_then(Value::as_str).unwrap_or("")
                } else {
                    ""
                };
                let instructions = if key != "main" {
                    arg.get("instructions").and_then(Value::as_str).unwrap_or("")
                } else {
                    ""
                };
                let effort_raw = arg.get("effort").and_then(Value::as_str).unwrap_or("");
                let effort = normalize_effort(effort_raw)?.unwrap_or("");
                let mcp_servers: Vec<String> = if key != "main" {
                    arg.get("mcp_servers")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_str)
                                .map(str::trim)
                                .filter(|s| is_valid_mcp_name(s))
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                let skills: Vec<String> = if key != "main" {
                    arg.get("skills")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(Value::as_str)
                                .map(str::trim)
                                .filter(|s| is_valid_skill_id(s))
                                .map(String::from)
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                if role.is_empty() {
                    return Err("Rol adı gir.".to_string());
                }
                if !is_known_provider(&provider) {
                    return Err("Geçersiz sağlayıcı.".to_string());
                }
                let api_only = is_api_provider(&provider);
                let agent = Agent::new(provider, model, role, enabled)
                    .with_permissions(
                        !api_only && can_write,
                        !api_only && allow_mcp,
                        !api_only && allow_network,
                    )
                    .with_approval(require_approval)
                    .with_subagents(can_spawn_subagents)
                    .with_failover(fallback_provider, failover_order)
                    .with_profile(expertise, instructions)
                    .with_effort(effort)
                    .with_mcp_servers(if api_only { Vec::new() } else { mcp_servers })
                    .with_skills(skills);
                arguments(&agent)?;
                updated.insert(key, agent);
            }
            save_agents(&updated)?;
            guard.agents = updated;
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "save_mcp" => {
            let name = arg.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let transport = arg.get("transport").and_then(Value::as_str).unwrap_or("stdio").to_string();
            let command = arg.get("command").and_then(Value::as_str).unwrap_or("").to_string();
            let args: Vec<String> = arg
                .get("args")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default();
            let url = arg.get("url").and_then(Value::as_str).unwrap_or("").to_string();
            let enabled = arg.get("enabled").and_then(Value::as_bool).unwrap_or(true);
            let server = validate_mcp_server(&McpServer {
                name,
                transport,
                command,
                args,
                url,
                enabled,
                source: "studai".to_string(),
            })?;
            let mut guard = state.inner.lock().unwrap();
            let mut updated = guard.mcp_hub.clone();
            updated.insert(server.name.clone(), server);
            save_hub_servers(&updated)?;
            guard.mcp_hub = updated;
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "delete_mcp" => {
            let name = arg.as_str().unwrap_or("").trim();
            let mut guard = state.inner.lock().unwrap();
            let mut updated = guard.mcp_hub.clone();
            updated.remove(name);
            save_hub_servers(&updated)?;
            guard.mcp_hub = updated;
            // Clean removed Hub server from agents unless still present in discovered CLI servers.
            let still_discovered = guard.discovered_mcp.iter().any(|s| s.name == name);
            if !still_discovered {
                let mut agents_changed = false;
                let mut agents_copy = guard.agents.clone();
                for a in agents_copy.values_mut() {
                    let before = a.mcp_servers.len();
                    a.mcp_servers.retain(|s| s != name);
                    if a.mcp_servers.len() != before {
                        agents_changed = true;
                    }
                }
                if agents_changed {
                    let _ = save_agents(&agents_copy);
                    guard.agents = agents_copy;
                }
            }
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "refresh_mcp" => {
            spawn_mcp_discovery(app.clone(), Arc::clone(state));
            Ok(Value::Null)
        }
        "save_skill" => {
            let id = arg.get("id").and_then(Value::as_str).unwrap_or("");
            let name = arg.get("name").and_then(Value::as_str).unwrap_or("");
            let description = arg.get("description").and_then(Value::as_str).unwrap_or("");
            let body = arg.get("body").and_then(Value::as_str).unwrap_or("");
            save_studai_skill(id, name, description, body)?;
            {
                let mut guard = state.inner.lock().unwrap();
                guard.refresh_skills_cache();
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "delete_skill" => {
            let id = arg.as_str().unwrap_or("").trim();
            delete_studai_skill(id)?;
            {
                let mut guard = state.inner.lock().unwrap();
                guard.refresh_skills_cache();
                let still_exists = guard.skills.iter().any(|s| s.id == id);
                if !still_exists {
                    let mut changed = false;
                    let mut copy = guard.agents.clone();
                    for a in copy.values_mut() {
                        let before = a.skills.len();
                        a.skills.retain(|s| s != id);
                        if a.skills.len() != before {
                            changed = true;
                        }
                    }
                    if changed {
                        let _ = save_agents(&copy);
                        guard.agents = copy;
                    }
                }
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "import_skill_file" => {
            let Some(path) = rfd::FileDialog::new()
                .set_title("SKILL.md dosyası seç")
                .add_filter("Markdown", &["md"])
                .pick_file()
            else {
                return Ok(Value::Null);
            };
            let meta = fs::metadata(&path).map_err(|e| format!("Dosya okunamadı: {e}"))?;
            if meta.len() > 64 * 1024 {
                return Err("SKILL.md boyutu 64 KB sınırını aşıyor.".to_string());
            }
            let raw = fs::read_to_string(&path).map_err(|e| format!("UTF-8 SKILL.md okunamadı: {e}"))?;
            let fallback = path
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .filter(|_| {
                    path.file_name()
                        .and_then(|f| f.to_str())
                        .map(|f| f.eq_ignore_ascii_case("SKILL.md"))
                        .unwrap_or(false)
                })
                .or_else(|| path.file_stem().and_then(|s| s.to_str()))
                .unwrap_or("imported-skill");
            let id = slugify_skill_id(fallback);
            let (name, description, body) = parse_skill_md(&raw, &id);
            save_studai_skill(&id, &name, &description, &body)?;
            {
                let mut guard = state.inner.lock().unwrap();
                guard.refresh_skills_cache();
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "refresh_skills" => {
            {
                let mut guard = state.inner.lock().unwrap();
                guard.refresh_skills_cache();
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "apply_change" | "rollback_change" => {
            let id = arg.get("id").and_then(Value::as_str).unwrap_or("").trim().to_string();
            let only_file = arg
                .get("file")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from);
            let mut guard = state.inner.lock().unwrap();
            let Some(pos) = guard.pending_changes.iter().position(|c| c.id == id) else {
                return Err("Bekleyen değişiklik bulunamadı.".to_string());
            };
            let resolved = if action == "apply_change" {
                apply_pending_change(&mut guard.pending_changes[pos], only_file.as_deref())?
            } else {
                rollback_pending_change(&mut guard.pending_changes[pos], only_file.as_deref())?
            };
            if resolved {
                guard.pending_changes.remove(pos);
            }
            drop(guard);
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "models" | "quota" | "diff" => {
            let arr = arg.as_array().ok_or_else(|| "Geçersiz istek.".to_string())?;
            let token = arr.first().and_then(Value::as_str).unwrap_or("").to_string();
            let provider = arr.get(1).and_then(Value::as_str).unwrap_or("").to_string();
            let known_projects: HashSet<String> = if action == "diff" {
                let guard = state.inner.lock().unwrap();
                let snap = guard.snapshot()?;
                snap["projects"]
                    .as_array()
                    .map(|p| p.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default()
            } else {
                HashSet::new()
            };
            let custom_api_url: Option<String> = if is_api_provider(&provider) {
                let guard = state.inner.lock().unwrap();
                guard.api_endpoints.get(&provider).cloned()
            } else {
                None
            };

            let app_clone = app.clone();
            let state_clone = Arc::clone(state);
            let action_owned = action.to_string();
            thread::spawn(move || {
                let result: Result<Value, String> = match action_owned.as_str() {
                    "models" => {
                        if provider == "Claude Code" {
                            Ok(json!(CLAUDE_ALIASES))
                        } else if is_api_provider(&provider) {
                            list_api_models(&provider, custom_api_url.as_deref(), None)
                                .map(|v| json!(v))
                        } else {
                            list_models(&provider).map(|v| json!(v))
                        }
                    }
                    "quota" => {
                        if is_api_provider(&provider) {
                            let (connected, msg) =
                                probe_api_provider(&provider, custom_api_url.as_deref());
                            if connected {
                                Ok(Value::String(msg))
                            } else {
                                Err(msg)
                            }
                        } else {
                            (|| -> Result<Value, String> {
                                let ver = cli_version(&provider)?;
                                let st = status_text(&provider)?;
                                Ok(Value::String(format!("{ver}\n{st}")))
                            })()
                        }
                    }
                    _ => (|| -> Result<Value, String> {
                        if provider.is_empty() || !known_projects.contains(&provider) {
                            return Err("Önce bir proje klasörü seç.".to_string());
                        }
                        let mut git_env: HashMap<String, String> = env::vars().collect();
                        git_env.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
                        let out = run_command_timeout(
                            "git",
                            &["-C".into(), provider.clone(), "status".into(), "--short".into()],
                            None,
                            Some(&git_env),
                            None,
                            Duration::from_secs(15),
                        )
                        .map_err(|e| {
                            if e.contains("başlatılamadı") {
                                "Git aracı PATH üzerinde bulunamadı.".to_string()
                            } else {
                                e
                            }
                        })?;
                        if out.status_code != 0 {
                            let err = out.stderr.trim();
                            return Err(if err.is_empty() {
                                "Seçili klasör bir Git deposu değil.".to_string()
                            } else {
                                err.to_string()
                            });
                        }
                        let diff = run_command_timeout(
                            "git",
                            &[
                                "-C".into(),
                                provider.clone(),
                                "diff".into(),
                                "--no-ext-diff".into(),
                                "HEAD".into(),
                            ],
                            None,
                            Some(&git_env),
                            None,
                            Duration::from_secs(20),
                        )?;
                        let combined = format!("{}{}{}", out.stdout, diff.stdout, diff.stderr);
                        let trimmed: String = combined.chars().take(100_000).collect();
                        Ok(Value::String(if trimmed.is_empty() {
                            "Çalışma ağacı temiz.".to_string()
                        } else {
                            trimmed
                        }))
                    })(),
                };

                if action_owned == "quota" && PROVIDER_NAMES.contains(&provider.as_str()) {
                    let snap = quota_snapshot(&provider);
                    let connected = result.is_ok() && snap.connected;
                    {
                        let mut guard = state_clone.inner.lock().unwrap();
                        guard.provider_ready.insert(provider.clone(), connected);
                        guard.provider_quotas.insert(provider.clone(), snap);
                    }
                    emit_changed(&app_clone, "state");
                } else if action_owned == "quota" && is_api_provider(&provider) {
                    let connected = result.is_ok();
                    let key_saved = has_api_key(&provider);
                    {
                        let mut guard = state_clone.inner.lock().unwrap();
                        guard.provider_ready.insert(provider.clone(), connected);
                        guard.api_key_saved.insert(provider.clone(), key_saved);
                    }
                    emit_changed(&app_clone, "state");
                }

                let message = match result {
                    Ok(value) => json!({"token": token, "value": value}),
                    Err(error) => json!({"token": token, "error": error}),
                };
                emit_changed(&app_clone, &message.to_string());
            });
            Ok(Value::Null)
        }
        "save_api_config" => {
            let provider = arg.get("provider").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if !is_api_provider(&provider) {
                return Err("Geçersiz API sağlayıcısı.".to_string());
            }
            let api_key = arg.get("api_key").and_then(Value::as_str).unwrap_or("").trim();
            let base_url = arg.get("base_url").and_then(Value::as_str).unwrap_or("").trim();
            if !base_url.is_empty() {
                validate_base_url(base_url)?;
            }
            if !api_key.is_empty() {
                save_api_key(&provider, api_key)?;
            }
            let custom_url_for_probe = {
                let mut guard = state.inner.lock().unwrap();
                let mut endpoints = guard.api_endpoints.clone();
                if base_url.is_empty() {
                    endpoints.remove(&provider);
                } else {
                    endpoints.insert(provider.clone(), base_url.trim_end_matches('/').to_string());
                }
                save_api_endpoints(&endpoints)?;
                guard.api_endpoints = endpoints;
                guard.api_key_saved.insert(provider.clone(), has_api_key(&provider));
                guard.api_endpoints.get(&provider).cloned()
            };
            emit_changed(app, "state");
            let app_clone = app.clone();
            let state_clone = Arc::clone(state);
            thread::spawn(move || {
                let (connected, _) = probe_api_provider(&provider, custom_url_for_probe.as_deref());
                {
                    let mut guard = state_clone.inner.lock().unwrap();
                    guard.provider_ready.insert(provider.clone(), connected);
                }
                emit_changed(&app_clone, "state");
            });
            Ok(Value::Null)
        }
        "delete_api_key" => {
            let provider = arg.as_str().unwrap_or("").trim().to_string();
            if !is_api_provider(&provider) {
                return Err("Geçersiz API sağlayıcısı.".to_string());
            }
            delete_api_key(&provider)?;
            {
                let mut guard = state.inner.lock().unwrap();
                guard.api_key_saved.insert(provider.clone(), false);
                guard.provider_ready.insert(provider.clone(), false);
            }
            emit_changed(app, "state");
            Ok(Value::Null)
        }
        "refresh_quotas" => {
            spawn_provider_probe(app.clone(), Arc::clone(state));
            Ok(Value::Null)
        }
        "cli_manage" => {
            let arr = arg.as_array().ok_or_else(|| "Geçersiz istek.".to_string())?;
            let token = arr.first().and_then(Value::as_str).unwrap_or("").to_string();
            let opts = arr.get(1).and_then(Value::as_object).ok_or_else(|| "Geçersiz istek.".to_string())?;
            let provider = opts.get("provider").and_then(Value::as_str).unwrap_or("").to_string();
            let mode = opts.get("mode").and_then(Value::as_str).unwrap_or("update").to_string();
            if !PROVIDER_NAMES.contains(&provider.as_str()) {
                return Err("Geçersiz sağlayıcı.".to_string());
            }
            let app_clone = app.clone();
            let state_clone = Arc::clone(state);
            thread::spawn(move || {
                let res = manage_provider_cli(&provider, &mode);
                let connected = require_plan(&provider, false).is_ok();
                {
                    let mut guard = state_clone.inner.lock().unwrap();
                    guard.provider_ready.insert(provider.clone(), connected);
                }
                emit_changed(&app_clone, "state");
                let message = match res {
                    Ok(value) => json!({"token": token, "value": value}),
                    Err(error) => json!({"token": token, "error": error}),
                };
                emit_changed(&app_clone, &message.to_string());
            });
            Ok(Value::Null)
        }
        "login" => {
            let provider = arg.as_str().unwrap_or("");
            if !PROVIDER_NAMES.contains(&provider) {
                return Err("Geçersiz sağlayıcı.".to_string());
            }
            let binary = executable(provider)?;
            let login_args: &[&str] = match provider {
                "Claude Code" => &["auth", "login"],
                "Codex" => &["login"],
                _ => &[],
            };
            let mut cmd = Command::new(&binary);
            cmd.args(login_args).env_clear().envs(provider_env(provider));
            #[cfg(windows)]
            {
                cmd.creation_flags(CREATE_NEW_CONSOLE);
            }
            cmd.spawn()
                .map_err(|e| format!("Giriş terminali açılamadı: {e}"))?;
            Ok(Value::Null)
        }
        "copy" => {
            let text = arg.as_str().unwrap_or("").to_string();
            let mut cb = arboard::Clipboard::new()
                .map_err(|e| format!("Panoya erişilemedi: {e}"))?;
            cb.set_text(text)
                .map_err(|e| format!("Panoya kopyalanamadı: {e}"))?;
            Ok(Value::Null)
        }
        "window" => {
            match arg.as_str().unwrap_or("") {
                "min" => {
                    let _ = window.minimize();
                }
                "max" => {
                    if window.is_maximized().unwrap_or(false) {
                        let _ = window.unmaximize();
                    } else {
                        let _ = window.maximize();
                    }
                }
                "close" => {
                    let _ = window.close();
                }
                "move" => {
                    let _ = window.start_dragging();
                }
                "resize" => {
                    let _ = window
                        .as_ref()
                        .window()
                        .start_resize_dragging(tauri_runtime::ResizeDirection::SouthEast);
                }
                _ => {}
            }
            Ok(Value::Null)
        }
        _ => Err("Bilinmeyen işlem.".to_string()),
    }
}

#[tauri::command]
async fn studio_request(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, Arc<AppState>>,
    action: String,
    payload: String,
) -> Result<String, String> {
    let state_clone = Arc::clone(state.inner());
    let result = tauri::async_runtime::spawn_blocking(move || {
        let arg: Value = match serde_json::from_str(&payload) {
            Ok(v) => v,
            Err(e) => return json!({"error": e.to_string()}).to_string(),
        };
        match handle_action(&app, &window, &state_clone, &action, arg) {
            Ok(val) => json!({"value": val}).to_string(),
            Err(err) => json!({"error": err}).to_string(),
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(result)
}

pub fn run() {
    let data_dir = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(home_dir)
        .join("AI Studio");

    let bridge = BridgeInner::new(data_dir).expect("AI Studio veritabanı başlatılamadı");
    let app_state = Arc::new(AppState {
        inner: Mutex::new(bridge),
        approvals: ApprovalHub::new(),
    });

    let probe_state = Arc::clone(&app_state);
    tauri::Builder::default()
        .manage(Arc::clone(&app_state))
        .invoke_handler(tauri::generate_handler![studio_request])
        .setup(move |app| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
            spawn_provider_probe(app.handle().clone(), Arc::clone(&probe_state));
            spawn_mcp_discovery(app.handle().clone(), Arc::clone(&probe_state));
            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let mut guard = app_state.inner.lock().unwrap();
                if guard.busy.is_some() {
                    guard.close_after_run = true;
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("AI Studio başlatılırken hata oluştu");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_delete_chat_removes_events_and_recreates_when_empty() {
        let dir = TempDir::new().unwrap();
        let mut bridge = BridgeInner::new(dir.path().to_path_buf()).unwrap();
        let first_id = bridge.chat.clone();
        bridge
            .record_event(&first_id, "user", &json!({"text": "hello"}))
            .unwrap();

        let second_id = bridge.new_chat("").unwrap();
        bridge.chat = second_id.clone();

        // Busy guard blocks deleting an active running conversation.
        bridge.busy = Some(second_id.clone());
        assert!(bridge.delete_chat(&second_id).is_err());
        bridge.busy = None;

        // Deleting active second chat switches back to first chat.
        bridge.delete_chat(&second_id).unwrap();
        assert_eq!(bridge.chat, first_id);

        // Deleting the last remaining chat cleans its events and opens a fresh empty chat.
        bridge.delete_chat(&first_id).unwrap();
        assert_ne!(bridge.chat, first_id);
        let snap = bridge.snapshot().unwrap();
        assert_eq!(snap["chats"].as_array().unwrap().len(), 1);
        assert_eq!(snap["events"].as_array().unwrap().len(), 0);
    }
}
