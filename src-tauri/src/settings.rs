//! Read v0.1 preferences and save agent settings atomically.

use crate::api_providers::is_api_provider;
use crate::engine::{
    default_agent_specs, default_role_name, home_dir, is_known_provider, is_valid_agent_id, Agent,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub fn config_path() -> PathBuf {
    home_dir().join(".ai-orchestrator-v02.json")
}

pub fn legacy_config_path() -> PathBuf {
    home_dir().join(".ai-orchestrator-v01.json")
}

pub fn default_agents() -> BTreeMap<String, Agent> {
    let mut map = BTreeMap::new();
    for (key, provider, model) in default_agent_specs() {
        map.insert(
            key.to_string(),
            Agent::new(provider, model, default_role_name(key), provider != "Claude Code"),
        );
    }
    map
}

pub fn load_agents() -> Result<BTreeMap<String, Agent>, String> {
    load_agents_from(&config_path(), &legacy_config_path())
}

pub fn load_agents_from(path: &Path, legacy_path: &Path) -> Result<BTreeMap<String, Agent>, String> {
    let defaults = default_agents();
    let legacy = !path.exists();
    let target = if legacy { legacy_path } else { path };

    let raw = match fs::read_to_string(target) {
        Ok(content) => content,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(defaults),
        Err(e) => return Err(format!("Ayar dosyası okunamadı: {e}")),
    };

    let payload: Value = serde_json::from_str(&raw).map_err(|_| "Ayar dosyası geçersiz.".to_string())?;
    let Some(obj) = payload.as_object() else {
        return Err("Ayar dosyası geçersiz.".to_string());
    };
    let records = if legacy {
        obj
    } else {
        obj.get("agents")
            .and_then(Value::as_object)
            .ok_or_else(|| "Ajan listesi geçersiz.".to_string())?
    };

    let mut agents = if legacy { defaults.clone() } else { BTreeMap::new() };
    for (key, record) in records {
        if !is_valid_agent_id(key) {
            return Err("Ajan kaydı geçersiz.".to_string());
        }
        let Some(rec) = record.as_object() else {
            return Err("Ajan kaydı geçersiz.".to_string());
        };
        let fallback = defaults
            .get(key)
            .cloned()
            .unwrap_or_else(|| Agent::new("Codex", "", key.as_str(), true));

        let provider = match rec.get("provider") {
            Some(Value::String(s)) => s.clone(),
            None => fallback.provider.clone(),
            _ => return Err("Ajanın sağlayıcısı, modeli veya rolü geçersiz.".to_string()),
        };
        let model = match rec.get("model") {
            Some(Value::String(s)) => s.clone(),
            None => fallback.model.clone(),
            _ => return Err("Ajanın sağlayıcısı, modeli veya rolü geçersiz.".to_string()),
        };
        let role = match rec.get("role") {
            Some(Value::String(s)) => s.clone(),
            None => fallback.role.clone(),
            _ => return Err("Ajanın sağlayıcısı, modeli veya rolü geçersiz.".to_string()),
        };
        let enabled = match rec.get("enabled") {
            Some(Value::Bool(b)) => *b,
            None => true,
            _ => return Err("Ajanın rolü veya etkinlik durumu geçersiz.".to_string()),
        };
        let can_write = match rec.get("can_write") {
            Some(Value::Bool(b)) => key != "main" && *b,
            None => false,
            _ => return Err("Ajanın yazma izni geçersiz.".to_string()),
        };
        let allow_mcp = match rec.get("allow_mcp") {
            Some(Value::Bool(b)) => key != "main" && *b,
            None => false,
            _ => return Err("Ajanın MCP izni geçersiz.".to_string()),
        };
        let allow_network = match rec.get("allow_network") {
            Some(Value::Bool(b)) => key != "main" && *b,
            None => false,
            _ => return Err("Ajanın ağ izni geçersiz.".to_string()),
        };
        let expertise = match rec.get("expertise") {
            Some(Value::String(s)) => s.clone(),
            None => String::new(),
            _ => return Err("Ajanın uzmanlık etiketleri geçersiz.".to_string()),
        };
        let instructions = match rec.get("instructions") {
            Some(Value::String(s)) => s.clone(),
            None => String::new(),
            _ => return Err("Ajanın özel talimatı geçersiz.".to_string()),
        };
        let effort = match rec.get("effort") {
            Some(Value::String(s)) => {
                crate::engine::normalize_effort(s)?;
                s.clone()
            }
            None => String::new(),
            _ => return Err("Ajanın düşünme seviyesi geçersiz.".to_string()),
        };
        let mcp_servers: Vec<String> = match rec.get("mcp_servers") {
            Some(Value::Array(arr)) if key != "main" => arr
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| crate::mcp_hub::is_valid_mcp_name(s))
                .map(String::from)
                .collect(),
            Some(Value::Array(_)) | None => Vec::new(),
            _ => return Err("Ajanın MCP sunucu listesi geçersiz.".to_string()),
        };
        let skills: Vec<String> = match rec.get("skills") {
            Some(Value::Array(arr)) if key != "main" => arr
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| crate::skills_hub::is_valid_skill_id(s))
                .map(String::from)
                .collect(),
            Some(Value::Array(_)) | None => Vec::new(),
            _ => return Err("Ajanın skill listesi geçersiz.".to_string()),
        };
        let require_approval = match rec.get("require_approval") {
            Some(Value::Bool(b)) => key != "main" && *b,
            None => false,
            _ => return Err("Ajanın onay kapısı ayarı geçersiz.".to_string()),
        };
        let can_spawn_subagents = match rec.get("can_spawn_subagents") {
            Some(Value::Bool(b)) => key != "main" && *b,
            None => false,
            _ => return Err("Ajanın alt ajan izni geçersiz.".to_string()),
        };
        let fallback_provider = match rec.get("fallback_provider") {
            Some(Value::String(s)) if key != "main" => {
                let clean = s.trim();
                if clean.is_empty() || is_known_provider(clean) {
                    clean.to_string()
                } else {
                    return Err("Ajanın yedek sağlayıcısı geçersiz.".to_string());
                }
            }
            Some(Value::String(_)) | None => String::new(),
            _ => return Err("Ajanın yedek sağlayıcısı geçersiz.".to_string()),
        };
        let failover_order: Vec<String> = match rec.get("failover_order") {
            Some(Value::Array(arr)) if key == "main" => arr
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|p| is_known_provider(p))
                .map(String::from)
                .collect(),
            Some(Value::Array(_)) | None => Vec::new(),
            _ => return Err("Yönetici yedekleme sırası geçersiz.".to_string()),
        };

        if !is_known_provider(&provider) {
            return Err("Ajanın sağlayıcısı, modeli veya rolü geçersiz.".to_string());
        }
        if role.trim().is_empty() {
            return Err("Ajanın rolü veya etkinlik durumu geçersiz.".to_string());
        }

        let api_only = is_api_provider(&provider);
        agents.insert(
            key.clone(),
            Agent::new(provider, model, role, key == "main" || enabled)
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
                .with_skills(skills),
        );
    }

    agents.entry("main".to_string()).or_insert_with(|| defaults["main"].clone());
    Ok(agents)
}

pub fn save_agents(agents: &BTreeMap<String, Agent>) -> Result<(), String> {
    save_agents_to(agents, &config_path())
}

pub fn save_agents_to(agents: &BTreeMap<String, Agent>, path: &Path) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Ayar klasörü oluşturulamadı: {e}"))?;
    let mut root = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    root.insert(
        "agents".to_string(),
        serde_json::to_value(agents).map_err(|e| format!("Ayarlar serileştirilemedi: {e}"))?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_settings_migrate_and_preserve_added_and_deleted_agents() {
        let dir = TempDir::new().unwrap();
        let current = dir.path().join("v02.json");
        let legacy = dir.path().join("v01.json");
        fs::write(&legacy, r#"{"main": {"provider": "Codex", "model": "custom"}}"#).unwrap();

        let mut agents = load_agents_from(&current, &legacy).unwrap();
        assert_eq!(agents["main"], Agent::new("Codex", "custom", "Ana yönetici", true));
        agents.remove("ui");
        agents.insert(
            "animation".to_string(),
            Agent::new("Codex", "", "Özel animasyon", false)
                .with_profile("blender, rigging, fbx", "Export clean 60fps clips.")
                .with_effort("high"),
        );
        save_agents_to(&agents, &current).unwrap();
        let reloaded = load_agents_from(&current, &legacy).unwrap();
        assert_eq!(reloaded, agents);
        assert_eq!(reloaded["animation"].expertise, "blender, rigging, fbx");
        assert_eq!(reloaded["animation"].instructions, "Export clean 60fps clips.");
        assert_eq!(reloaded["animation"].effort, "high");
        assert!(legacy.exists());
    }
}
