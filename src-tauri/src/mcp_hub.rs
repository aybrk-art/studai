//! Centralized MCP Hub: discover CLI MCP servers, persist Studai-managed servers,
//! and build strictly scoped per-agent MCP configurations without storing secrets.

use crate::engine::{executable, home_dir, provider_env, run_command_timeout};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;
use tempfile::NamedTempFile;

fn default_stdio() -> String {
    "stdio".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    #[serde(default = "default_stdio")]
    pub transport: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub source: String,
}

impl McpServer {
    pub fn stdio(name: impl Into<String>, command: impl Into<String>, args: Vec<String>, source: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            transport: "stdio".to_string(),
            command: command.into(),
            args,
            url: String::new(),
            enabled: true,
            source: source.into(),
        }
    }

    pub fn http(name: impl Into<String>, url: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            transport: "http".to_string(),
            command: String::new(),
            args: Vec::new(),
            url: url.into(),
            enabled: true,
            source: source.into(),
        }
    }
}

pub fn mcp_name_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$").unwrap())
}

pub fn is_valid_mcp_name(name: &str) -> bool {
    mcp_name_regex().is_match(name)
}

fn has_control_chars(s: &str) -> bool {
    s.chars().any(|c| c.is_control() && c != '\t')
}

pub fn validate_mcp_server(raw: &McpServer) -> Result<McpServer, String> {
    let name = raw.name.trim().to_string();
    if !is_valid_mcp_name(&name) {
        return Err("MCP sunucu adı yalnızca harf, rakam, '-' ve '_' içerebilir.".to_string());
    }
    let transport = match raw.transport.trim().to_ascii_lowercase().as_str() {
        "" | "stdio" => "stdio".to_string(),
        "http" | "sse" | "streamable_http" | "streamable-http" => "http".to_string(),
        _ => return Err("MCP aktarım türü 'stdio' veya 'http' olmalıdır.".to_string()),
    };

    if transport == "http" {
        let url = raw.url.trim().to_string();
        if !(url.starts_with("http://") || url.starts_with("https://")) || has_control_chars(&url) {
            return Err("Geçerli bir http:// veya https:// MCP adresi gir.".to_string());
        }
        Ok(McpServer {
            name,
            transport,
            command: String::new(),
            args: Vec::new(),
            url,
            enabled: raw.enabled,
            source: if raw.source.is_empty() { "studai".to_string() } else { raw.source.clone() },
        })
    } else {
        let command = raw.command.trim().to_string();
        if command.is_empty() || has_control_chars(&command) {
            return Err("stdio MCP sunucusu için bir komut gir.".to_string());
        }
        let mut clean_args = Vec::with_capacity(raw.args.len());
        for a in &raw.args {
            let trimmed = a.trim();
            if trimmed.is_empty() {
                continue;
            }
            if has_control_chars(trimmed) {
                return Err("MCP argümanları geçersiz kontrol karakteri içeriyor.".to_string());
            }
            clean_args.push(trimmed.to_string());
        }
        Ok(McpServer {
            name,
            transport,
            command,
            args: clean_args,
            url: String::new(),
            enabled: raw.enabled,
            source: if raw.source.is_empty() { "studai".to_string() } else { raw.source.clone() },
        })
    }
}

pub fn load_hub_servers() -> Result<BTreeMap<String, McpServer>, String> {
    load_hub_servers_from(&crate::settings::config_path())
}

pub fn load_hub_servers_from(path: &Path) -> Result<BTreeMap<String, McpServer>, String> {
    let raw = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(format!("MCP ayarları okunamadı: {e}")),
    };
    let payload: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    let Some(map) = payload.get("mcp_servers").and_then(Value::as_object) else {
        return Ok(BTreeMap::new());
    };
    let mut out = BTreeMap::new();
    for (key, val) in map {
        if !is_valid_mcp_name(key) {
            continue;
        }
        if let Ok(mut server) = serde_json::from_value::<McpServer>(val.clone()) {
            server.name = key.clone();
            server.source = "studai".to_string();
            if let Ok(valid) = validate_mcp_server(&server) {
                out.insert(key.clone(), valid);
            }
        }
    }
    Ok(out)
}

pub fn save_hub_servers(servers: &BTreeMap<String, McpServer>) -> Result<(), String> {
    save_hub_servers_to(servers, &crate::settings::config_path())
}

pub fn save_hub_servers_to(servers: &BTreeMap<String, McpServer>, path: &Path) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Ayar klasörü oluşturulamadı: {e}"))?;

    let mut root: Map<String, Value> = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let mut clean = BTreeMap::new();
    for (k, v) in servers {
        let mut s = v.clone();
        s.name = k.clone();
        s.source = "studai".to_string();
        let valid = validate_mcp_server(&s)?;
        clean.insert(valid.name.clone(), valid);
    }

    root.insert(
        "mcp_servers".to_string(),
        serde_json::to_value(&clean).map_err(|e| format!("MCP ayarları serileştirilemedi: {e}"))?,
    );

    let mut temp = NamedTempFile::new_in(parent).map_err(|e| format!("Geçici ayar dosyası açılamadı: {e}"))?;
    let body = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("Ayarlar serileştirilemedi: {e}"))?;
    temp.write_all(body.as_bytes())
        .and_then(|_| temp.write_all(b"\n"))
        .and_then(|_| temp.flush())
        .map_err(|e| format!("Ayarlar yazılamadı: {e}"))?;
    temp.persist(path).map_err(|e| format!("Ayarlar kaydedilemedi: {e}"))?;
    Ok(())
}

/// Parse `codex mcp list --json` output without reading or retaining any env/secret fields.
pub fn parse_codex_mcp_json(raw: &str) -> Vec<McpServer> {
    let Ok(Value::Array(items)) = serde_json::from_str::<Value>(raw.trim()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let Some(name) = item.get("name").and_then(Value::as_str) else { continue };
        if !is_valid_mcp_name(name) {
            continue;
        }
        let enabled = item.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let Some(transport) = item.get("transport").and_then(Value::as_object) else { continue };
        let ttype = transport
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("stdio")
            .to_ascii_lowercase();
        let candidate = if ttype.contains("http") || transport.get("url").and_then(Value::as_str).is_some() {
            let url = transport.get("url").and_then(Value::as_str).unwrap_or("").to_string();
            McpServer {
                name: name.to_string(),
                transport: "http".to_string(),
                command: String::new(),
                args: Vec::new(),
                url,
                enabled,
                source: "Codex".to_string(),
            }
        } else {
            let command = transport.get("command").and_then(Value::as_str).unwrap_or("").to_string();
            let args = transport
                .get("args")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            McpServer {
                name: name.to_string(),
                transport: "stdio".to_string(),
                command,
                args,
                url: String::new(),
                enabled,
                source: "Codex".to_string(),
            }
        };
        if let Ok(valid) = validate_mcp_server(&candidate) {
            out.push(valid);
        }
    }
    out
}

/// Parse `agy mcp list` tabular output (NAME TYPE STATUS COMMAND/URL).
pub fn parse_agy_mcp_table(raw: &str) -> Vec<McpServer> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("NAME") || trimmed.starts_with("---") {
            continue;
        }
        let mut cols = trimmed.split_whitespace();
        let Some(name) = cols.next() else { continue };
        let Some(kind) = cols.next() else { continue };
        let Some(status) = cols.next() else { continue };
        if !is_valid_mcp_name(name) {
            continue;
        }
        let enabled = status.eq_ignore_ascii_case("enabled");
        let rest: Vec<&str> = cols.collect();
        if rest.is_empty() {
            continue;
        }
        let candidate = if kind.eq_ignore_ascii_case("http") || rest[0].starts_with("http://") || rest[0].starts_with("https://") {
            McpServer {
                name: name.to_string(),
                transport: "http".to_string(),
                command: String::new(),
                args: Vec::new(),
                url: rest[0].to_string(),
                enabled,
                source: "Antigravity".to_string(),
            }
        } else {
            McpServer {
                name: name.to_string(),
                transport: "stdio".to_string(),
                command: rest[0].to_string(),
                args: rest[1..].iter().map(|s| (*s).to_string()).collect(),
                url: String::new(),
                enabled,
                source: "Antigravity".to_string(),
            }
        };
        if let Ok(valid) = validate_mcp_server(&candidate) {
            out.push(valid);
        }
    }
    out
}

/// Parse standard `{"mcpServers": {...}}` JSON config (Antigravity / Claude) strictly ignoring env/headers.
pub fn parse_mcp_servers_json_map(raw: &str, source: &str) -> Vec<McpServer> {
    let Ok(root) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(map) = root.get("mcpServers").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, val) in map {
        if !is_valid_mcp_name(name) {
            continue;
        }
        let Some(obj) = val.as_object() else { continue };
        let disabled = obj.get("disabled").and_then(Value::as_bool).unwrap_or(false);
        let url = obj
            .get("serverUrl")
            .or_else(|| obj.get("url"))
            .and_then(Value::as_str)
            .unwrap_or("");
        let candidate = if !url.is_empty() {
            McpServer {
                name: name.clone(),
                transport: "http".to_string(),
                command: String::new(),
                args: Vec::new(),
                url: url.to_string(),
                enabled: !disabled,
                source: source.to_string(),
            }
        } else {
            let command = obj.get("command").and_then(Value::as_str).unwrap_or("").to_string();
            let args = obj
                .get("args")
                .and_then(Value::as_array)
                .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect())
                .unwrap_or_default();
            McpServer {
                name: name.clone(),
                transport: "stdio".to_string(),
                command,
                args,
                url: String::new(),
                enabled: !disabled,
                source: source.to_string(),
            }
        };
        if let Ok(valid) = validate_mcp_server(&candidate) {
            out.push(valid);
        }
    }
    out
}

pub fn discover_codex_mcp_servers() -> Vec<McpServer> {
    let Ok(binary) = executable("Codex") else {
        return Vec::new();
    };
    let env_map = provider_env("Codex");
    let args = vec!["mcp".to_string(), "list".to_string(), "--json".to_string()];
    match run_command_timeout(&binary, &args, None, Some(&env_map), None, Duration::from_secs(10)) {
        Ok(out) if out.status_code == 0 => parse_codex_mcp_json(&out.stdout),
        _ => Vec::new(),
    }
}

pub fn discover_antigravity_mcp_servers() -> Vec<McpServer> {
    let mut by_name: BTreeMap<String, McpServer> = BTreeMap::new();
    // Prefer exact JSON file if present so paths with spaces in `command` stay intact.
    let home = home_dir();
    for path in [
        home.join(".gemini").join("antigravity").join("mcp_config.json"),
        home.join(".gemini").join("config").join("mcp_config.json"),
    ] {
        if let Ok(raw) = fs::read_to_string(&path) {
            for s in parse_mcp_servers_json_map(&raw, "Antigravity") {
                by_name.insert(s.name.clone(), s);
            }
        }
    }
    if by_name.is_empty() {
        if let Ok(binary) = executable("Antigravity") {
            let env_map = provider_env("Antigravity");
            let args = vec!["mcp".to_string(), "list".to_string()];
            if let Ok(out) = run_command_timeout(&binary, &args, None, Some(&env_map), None, Duration::from_secs(10)) {
                if out.status_code == 0 {
                    for s in parse_agy_mcp_table(&out.stdout) {
                        by_name.entry(s.name.clone()).or_insert(s);
                    }
                }
            }
        }
    }
    by_name.into_values().collect()
}

pub fn discover_claude_mcp_servers() -> Vec<McpServer> {
    let path = home_dir().join(".claude.json");
    match fs::read_to_string(&path) {
        Ok(raw) => parse_mcp_servers_json_map(&raw, "Claude Code"),
        Err(_) => Vec::new(),
    }
}

pub fn discover_all_cli_mcp_servers() -> Vec<McpServer> {
    let mut out = Vec::new();
    out.extend(discover_codex_mcp_servers());
    out.extend(discover_antigravity_mcp_servers());
    out.extend(discover_claude_mcp_servers());
    out
}

/// Build inline Codex `-c` overrides for per-agent MCP scoping.
/// Preserves native Codex auth/env for selected Codex-discovered servers while disabling
/// all non-selected Codex servers and injecting any Studai Hub servers.
pub fn codex_scoped_mcp_args(
    selected: &[String],
    hub: &BTreeMap<String, McpServer>,
    discovered_codex: &[McpServer],
) -> (bool, Vec<String>) {
    let selected_set: HashSet<&str> = selected.iter().map(String::as_str).collect();
    let codex_names: HashSet<&str> = discovered_codex.iter().map(|s| s.name.as_str()).collect();
    let uses_native_codex = selected_set.iter().any(|n| codex_names.contains(n) && !hub.contains_key(*n));

    let mut args = Vec::new();
    if uses_native_codex {
        // Keep ~/.codex/config.toml so selected native servers retain their local OAuth/env,
        // and explicitly disable every non-selected native Codex server.
        for srv in discovered_codex {
            if !selected_set.contains(srv.name.as_str()) {
                args.push("-c".to_string());
                args.push(format!("mcp_servers.{}.enabled=false", srv.name));
            }
        }
    }

    // Inject Studai Hub servers (or cross-provider servers selected by name) inline via TOML overrides.
    for name in selected {
        if let Some(srv) = hub.get(name) {
            if !srv.enabled {
                continue;
            }
            if srv.transport == "http" {
                let url_lit = serde_json::to_string(&srv.url).unwrap_or_else(|_| "\"\"".to_string());
                args.push("-c".to_string());
                args.push(format!("mcp_servers.{}.url={url_lit}", srv.name));
            } else {
                let cmd_lit = serde_json::to_string(&srv.command).unwrap_or_else(|_| "\"\"".to_string());
                let args_lit = serde_json::to_string(&srv.args).unwrap_or_else(|_| "[]".to_string());
                args.push("-c".to_string());
                args.push(format!("mcp_servers.{}.command={cmd_lit}", srv.name));
                args.push("-c".to_string());
                args.push(format!("mcp_servers.{}.args={args_lit}", srv.name));
            }
            args.push("-c".to_string());
            args.push(format!("mcp_servers.{}.enabled=true", srv.name));
        }
    }

    // Return (ignore_user_config, extra_config_args)
    (!uses_native_codex, args)
}

/// Build a strict Claude Code `--mcp-config` JSON payload containing ONLY selected servers.
pub fn claude_mcp_config_json(
    selected: &[String],
    hub: &BTreeMap<String, McpServer>,
    discovered: &[McpServer],
) -> Value {
    let mut map = Map::new();
    for name in selected {
        let srv = hub
            .get(name)
            .or_else(|| discovered.iter().find(|s| s.name == *name));
        let Some(srv) = srv else { continue };
        if !srv.enabled {
            continue;
        }
        let entry = if srv.transport == "http" {
            json!({"type": "http", "url": srv.url})
        } else {
            json!({"type": "stdio", "command": srv.command, "args": srv.args})
        };
        map.insert(srv.name.clone(), entry);
    }
    json!({"mcpServers": map})
}

/// Build an Antigravity `.agents/mcp_config.json` payload for selected Hub servers
/// that are not already natively configured in Antigravity.
pub fn antigravity_extra_mcp_config_json(
    selected: &[String],
    hub: &BTreeMap<String, McpServer>,
    discovered_agy: &[McpServer],
) -> Option<Value> {
    let agy_names: HashSet<&str> = discovered_agy.iter().map(|s| s.name.as_str()).collect();
    let mut map = Map::new();
    for name in selected {
        if agy_names.contains(name.as_str()) && !hub.contains_key(name) {
            continue;
        }
        if let Some(srv) = hub.get(name) {
            if !srv.enabled {
                continue;
            }
            let entry = if srv.transport == "http" {
                json!({"serverUrl": srv.url})
            } else {
                json!({"command": srv.command, "args": srv.args})
            };
            map.insert(srv.name.clone(), entry);
        }
    }
    if map.is_empty() {
        None
    } else {
        Some(json!({"mcpServers": map}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Agent;
    use crate::settings::{load_agents_from, save_agents_to};
    use tempfile::TempDir;

    #[test]
    fn test_validate_and_persist_hub_servers_preserves_agents() {
        let dir = TempDir::new().unwrap();
        let cfg = dir.path().join("v02.json");
        let legacy = dir.path().join("v01.json");

        let mut agents = BTreeMap::new();
        agents.insert("main".to_string(), Agent::new("Codex", "", "Orchestrator", true));
        save_agents_to(&agents, &cfg).unwrap();

        let mut servers = BTreeMap::new();
        servers.insert(
            "blender".to_string(),
            McpServer::stdio("blender", "uvx", vec!["blender-mcp".into()], "studai"),
        );
        servers.insert(
            "figma".to_string(),
            McpServer::http("figma", "https://mcp.figma.com/mcp", "studai"),
        );
        save_hub_servers_to(&servers, &cfg).unwrap();

        let loaded_servers = load_hub_servers_from(&cfg).unwrap();
        assert_eq!(loaded_servers.len(), 2);
        assert_eq!(loaded_servers["blender"].command, "uvx");
        assert_eq!(loaded_servers["figma"].transport, "http");

        // Saving hub servers must preserve agents, and saving agents must preserve hub servers.
        let loaded_agents = load_agents_from(&cfg, &legacy).unwrap();
        assert_eq!(loaded_agents["main"].role, "Orchestrator");
        save_agents_to(&loaded_agents, &cfg).unwrap();
        assert_eq!(load_hub_servers_from(&cfg).unwrap().len(), 2);

        // Reject invalid MCP names and bad URLs.
        assert!(validate_mcp_server(&McpServer::stdio("bad name!", "npx", vec![], "studai")).is_err());
        assert!(validate_mcp_server(&McpServer::http("badurl", "ftp://example.com", "studai")).is_err());
    }

    #[test]
    fn test_parse_codex_and_agy_mcp_list_outputs_without_secrets() {
        let codex_json = r#"[
            {"name":"blender","enabled":true,"transport":{"type":"stdio","command":"uvx","args":["blender-mcp"],"env":{"SECRET_TOKEN":"never_keep"}}},
            {"name":"figma","enabled":true,"transport":{"type":"streamable_http","url":"https://mcp.figma.com/mcp"}}
        ]"#;
        let parsed = parse_codex_mcp_json(codex_json);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "blender");
        assert_eq!(parsed[0].command, "uvx");
        assert_eq!(parsed[1].transport, "http");

        let agy_table = "NAME     TYPE   STATUS   COMMAND/URL\nropilot  stdio  enabled  ropilot.exe mcp --ext\nold      http   disabled https://example.com/mcp\n";
        let agy = parse_agy_mcp_table(agy_table);
        assert_eq!(agy.len(), 2);
        assert_eq!(agy[0].name, "ropilot");
        assert!(agy[0].enabled);
        assert!(!agy[1].enabled);
        assert_eq!(agy[1].transport, "http");
    }

    #[test]
    fn test_scoped_mcp_generators_for_codex_claude_and_antigravity() {
        let mut hub = BTreeMap::new();
        hub.insert(
            "blender".to_string(),
            McpServer::stdio("blender", "uvx", vec!["blender-mcp".into()], "studai"),
        );
        let codex_disc = vec![
            McpServer::stdio("ropilot", "ropilot.exe", vec!["mcp".into()], "Codex"),
            McpServer::http("figma", "https://mcp.figma.com/mcp", "Codex"),
        ];

        // Selecting only a Hub server ignores ~/.codex/config.toml completely and injects blender inline.
        let (ignore_cfg, args1) = codex_scoped_mcp_args(&["blender".into()], &hub, &codex_disc);
        assert!(ignore_cfg);
        assert!(args1.iter().any(|a| a.contains("mcp_servers.blender.command=\"uvx\"")));

        // Selecting a native Codex server disables all other native Codex servers.
        let (ignore_cfg2, args2) = codex_scoped_mcp_args(&["ropilot".into()], &hub, &codex_disc);
        assert!(!ignore_cfg2);
        assert!(args2.iter().any(|a| a == "mcp_servers.figma.enabled=false"));
        assert!(!args2.iter().any(|a| a == "mcp_servers.ropilot.enabled=false"));

        // Claude strict config only includes selected server.
        let claude_cfg = claude_mcp_config_json(&["blender".into()], &hub, &codex_disc);
        assert!(claude_cfg["mcpServers"].get("blender").is_some());
        assert!(claude_cfg["mcpServers"].get("figma").is_none());

        // Antigravity extra config injects hub server not native to Antigravity.
        let agy_extra = antigravity_extra_mcp_config_json(&["blender".into()], &hub, &[]).unwrap();
        assert_eq!(agy_extra["mcpServers"]["blender"]["command"], "uvx");
    }
}
