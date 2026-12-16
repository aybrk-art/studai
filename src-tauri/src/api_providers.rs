//! Opt-in BYO API key & local OpenAI-compatible model providers (NVIDIA NIM, OpenRouter,
//! OpenAI API, Anthropic API, Gemini API, Ollama, LM Studio / vLLM).
//!
//! Security & compliance guarantees:
//! - API keys are stored ONLY in the OS credential vault (Windows Credential Manager via `keyring`).
//! - Keys are NEVER written to JSON settings, SQLite, logs, or sent back to the WebView frontend.
//! - Direct API / local HTTP providers are strictly opt-in and never used as silent fallbacks
//!   for subscription CLI agents.

use crate::engine::{head_chars, is_cancelled, tail_chars, CANCELLED_MSG};
use crate::governance::redact_secrets;
use crate::settings::config_path;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tempfile::NamedTempFile;

pub const API_PROVIDER_NAMES: [&str; 7] = [
    "NVIDIA NIM",
    "OpenRouter",
    "OpenAI API",
    "Anthropic API",
    "Gemini API",
    "Ollama (Local)",
    "LM Studio / Local",
];

const KEYRING_SERVICE: &str = "Studai-BYO-API";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiProtocol {
    OpenAiCompat,
    Anthropic,
    Gemini,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ApiProviderSpec {
    pub name: &'static str,
    pub protocol: ApiProtocol,
    pub default_base_url: &'static str,
    pub requires_key: bool,
    pub is_local: bool,
    pub default_model: &'static str,
}

pub fn api_provider_spec(provider: &str) -> Option<ApiProviderSpec> {
    match provider {
        "NVIDIA NIM" => Some(ApiProviderSpec {
            name: "NVIDIA NIM",
            protocol: ApiProtocol::OpenAiCompat,
            default_base_url: "https://integrate.api.nvidia.com/v1",
            requires_key: true,
            is_local: false,
            default_model: "nvidia/nemotron-3.5-lightning-30b-a3b",
        }),
        "OpenRouter" => Some(ApiProviderSpec {
            name: "OpenRouter",
            protocol: ApiProtocol::OpenAiCompat,
            default_base_url: "https://openrouter.ai/api/v1",
            requires_key: true,
            is_local: false,
            default_model: "openrouter/auto",
        }),
        "OpenAI API" => Some(ApiProviderSpec {
            name: "OpenAI API",
            protocol: ApiProtocol::OpenAiCompat,
            default_base_url: "https://api.openai.com/v1",
            requires_key: true,
            is_local: false,
            default_model: "gpt-4.1-mini",
        }),
        "Anthropic API" => Some(ApiProviderSpec {
            name: "Anthropic API",
            protocol: ApiProtocol::Anthropic,
            default_base_url: "https://api.anthropic.com/v1",
            requires_key: true,
            is_local: false,
            default_model: "claude-sonnet-4-20250514",
        }),
        "Gemini API" => Some(ApiProviderSpec {
            name: "Gemini API",
            protocol: ApiProtocol::Gemini,
            default_base_url: "https://generativelanguage.googleapis.com/v1beta",
            requires_key: true,
            is_local: false,
            default_model: "gemini-2.5-flash",
        }),
        "Ollama (Local)" => Some(ApiProviderSpec {
            name: "Ollama (Local)",
            protocol: ApiProtocol::OpenAiCompat,
            default_base_url: "http://127.0.0.1:11434/v1",
            requires_key: false,
            is_local: true,
            default_model: "llama3.2",
        }),
        "LM Studio / Local" => Some(ApiProviderSpec {
            name: "LM Studio / Local",
            protocol: ApiProtocol::OpenAiCompat,
            default_base_url: "http://127.0.0.1:1234/v1",
            requires_key: false,
            is_local: true,
            default_model: "local-model",
        }),
        _ => None,
    }
}

pub fn is_api_provider(provider: &str) -> bool {
    api_provider_spec(provider).is_some()
}

pub fn effective_base_url(provider: &str, custom_url: Option<&str>) -> Result<String, String> {
    let spec = api_provider_spec(provider).ok_or_else(|| "Geçersiz API sağlayıcısı.".to_string())?;
    let raw = custom_url
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(spec.default_base_url);
    validate_base_url(raw)?;
    Ok(raw.trim_end_matches('/').to_string())
}

pub fn validate_base_url(url: &str) -> Result<(), String> {
    let clean = url.trim();
    if !(clean.starts_with("http://") || clean.starts_with("https://")) {
        return Err("Base URL http:// veya https:// ile başlamalıdır.".to_string());
    }
    if clean.len() > 260 || clean.chars().any(char::is_whitespace) {
        return Err("Base URL geçersiz.".to_string());
    }
    Ok(())
}

// --- Windows Credential Manager / OS Keyring ---

pub fn save_api_key(provider: &str, api_key: &str) -> Result<(), String> {
    if !is_api_provider(provider) {
        return Err("Geçersiz API sağlayıcısı.".to_string());
    }
    let clean = api_key.trim();
    if clean.is_empty() {
        return delete_api_key(provider);
    }
    if clean.len() > 512 || clean.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("API anahtarı geçersiz karakter içeriyor.".to_string());
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, provider)
        .map_err(|e| format!("Windows kimlik kasası açılamadı: {e}"))?;
    entry
        .set_password(clean)
        .map_err(|e| format!("API anahtarı Windows kasasına kaydedilemedi: {e}"))?;
    Ok(())
}

pub fn delete_api_key(provider: &str) -> Result<(), String> {
    if !is_api_provider(provider) {
        return Err("Geçersiz API sağlayıcısı.".to_string());
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, provider)
        .map_err(|e| format!("Windows kimlik kasası açılamadı: {e}"))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("API anahtarı silinemedi: {e}")),
    }
}

pub fn load_api_key(provider: &str) -> Option<String> {
    if !is_api_provider(provider) {
        return None;
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, provider).ok()?;
    entry.get_password().ok().filter(|s| !s.trim().is_empty())
}

pub fn has_api_key(provider: &str) -> bool {
    load_api_key(provider).is_some()
}

pub fn saved_api_key_map() -> BTreeMap<String, bool> {
    API_PROVIDER_NAMES
        .iter()
        .map(|&p| (p.to_string(), has_api_key(p)))
        .collect()
}

// --- Non-Secret Endpoint URL Overrides in ~/.ai-orchestrator-v02.json ---

pub fn load_api_endpoints() -> BTreeMap<String, String> {
    load_api_endpoints_from(&config_path())
}

pub fn load_api_endpoints_from(path: &Path) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Ok(raw) = fs::read_to_string(path) else {
        return map;
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return map;
    };
    let Some(obj) = val.get("api_endpoints").and_then(Value::as_object) else {
        return map;
    };
    for (k, v) in obj {
        if is_api_provider(k) {
            if let Some(u) = v.as_str() {
                if validate_base_url(u).is_ok() {
                    map.insert(k.clone(), u.trim().trim_end_matches('/').to_string());
                }
            }
        }
    }
    map
}

pub fn save_api_endpoints(endpoints: &BTreeMap<String, String>) -> Result<(), String> {
    save_api_endpoints_to(endpoints, &config_path())
}

pub fn save_api_endpoints_to(endpoints: &BTreeMap<String, String>, path: &Path) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("Ayar klasörü oluşturulamadı: {e}"))?;
    let mut root = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();

    let mut clean_map = serde_json::Map::new();
    for (k, v) in endpoints {
        if is_api_provider(k) && !v.trim().is_empty() {
            validate_base_url(v)?;
            clean_map.insert(k.clone(), Value::String(v.trim().trim_end_matches('/').to_string()));
        }
    }
    root.insert("api_endpoints".to_string(), Value::Object(clean_map));

    let mut temp = NamedTempFile::new_in(parent)
        .map_err(|e| format!("Geçici ayar dosyası açılamadı: {e}"))?;
    let body = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("Ayarlar serileştirilemedi: {e}"))?;
    temp.write_all(body.as_bytes())
        .and_then(|_| temp.write_all(b"\n"))
        .and_then(|_| temp.flush())
        .map_err(|e| format!("Ayarlar yazılamadı: {e}"))?;
    temp.persist(path)
        .map_err(|e| format!("Ayarlar kaydedilemedi: {e}"))?;
    Ok(())
}

// --- HTTP Client Helpers ---

fn http_agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(12))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
}

fn format_ureq_error(provider: &str, err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            let clean = redact_secrets(&tail_chars(body.trim(), 500));
            match code {
                401 | 403 => format!("{provider} yetkilendirme hatası (HTTP {code}). API anahtarını kontrol et."),
                429 => format!("{provider} kota / hız sınırına ulaştı (HTTP 429). {clean}"),
                _ => {
                    if clean.is_empty() {
                        format!("{provider} HTTP {code} hatası döndürdü.")
                    } else {
                        format!("{provider} (HTTP {code}): {clean}")
                    }
                }
            }
        }
        ureq::Error::Transport(t) => {
            let msg = redact_secrets(&t.to_string());
            format!("{provider} bağlantı hatası: {}", head_chars(&msg, 240))
        }
    }
}

fn resolve_key(spec: ApiProviderSpec, key_override: Option<&str>) -> Result<Option<String>, String> {
    if let Some(k) = key_override.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok(Some(k.to_string()));
    }
    let stored = load_api_key(spec.name);
    if spec.requires_key && stored.is_none() {
        return Err(format!(
            "{} için API anahtarı kayıtlı değil. Model Sağlayıcıları ekranından anahtarını kaydet.",
            spec.name
        ));
    }
    Ok(stored)
}

/// Lists live models from an API or local OpenAI-compatible provider.
pub fn list_api_models(
    provider: &str,
    custom_url: Option<&str>,
    key_override: Option<&str>,
) -> Result<Vec<String>, String> {
    let spec = api_provider_spec(provider).ok_or_else(|| "Geçersiz API sağlayıcısı.".to_string())?;
    let base = effective_base_url(provider, custom_url)?;
    let key = resolve_key(spec, key_override)?;
    let agent = http_agent(25);

    match spec.protocol {
        ApiProtocol::OpenAiCompat => {
            let url = format!("{base}/models");
            let mut req = agent.get(&url).set("Accept", "application/json");
            if let Some(ref k) = key {
                req = req.set("Authorization", &format!("Bearer {k}"));
            }
            if provider == "OpenRouter" {
                req = req.set("HTTP-Referer", "https://github.com/aybrk-art/studai")
                    .set("X-Title", "Studai");
            }
            let resp = req.call().map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} model listesi JSON olarak okunamadı."))?;
            let mut ids: Vec<String> = payload
                .get("data")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m.get("id").and_then(Value::as_str))
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            ids.sort();
            ids.dedup();
            if ids.is_empty() {
                return Err(format!("{provider} sunucusu hiç model bildirmedi."));
            }
            Ok(ids)
        }
        ApiProtocol::Anthropic => {
            let url = format!("{base}/models");
            let mut req = agent
                .get(&url)
                .set("anthropic-version", "2023-06-01")
                .set("Accept", "application/json");
            if let Some(ref k) = key {
                req = req.set("x-api-key", k);
            }
            let resp = req.call().map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} model listesi okunamadı."))?;
            let mut ids: Vec<String> = payload
                .get("data")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m.get("id").and_then(Value::as_str))
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            ids.sort();
            ids.dedup();
            if ids.is_empty() {
                ids.push(spec.default_model.to_string());
            }
            Ok(ids)
        }
        ApiProtocol::Gemini => {
            let url = format!("{base}/models");
            let mut req = agent.get(&url).set("Accept", "application/json");
            if let Some(ref k) = key {
                req = req.set("x-goog-api-key", k);
            }
            let resp = req.call().map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} model listesi okunamadı."))?;
            let mut ids: Vec<String> = payload
                .get("models")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter(|m| {
                            m.get("supportedGenerationMethods")
                                .and_then(Value::as_array)
                                .map(|methods| {
                                    methods.iter().any(|x| x.as_str() == Some("generateContent"))
                                })
                                .unwrap_or(true)
                        })
                        .filter_map(|m| m.get("name").and_then(Value::as_str))
                        .map(|n| n.strip_prefix("models/").unwrap_or(n).to_string())
                        .collect()
                })
                .unwrap_or_default();
            ids.sort();
            ids.dedup();
            if ids.is_empty() {
                ids.push(spec.default_model.to_string());
            }
            Ok(ids)
        }
    }
}

/// Checks live readiness of an API/local provider without leaking credentials.
pub fn probe_api_provider(provider: &str, custom_url: Option<&str>) -> (bool, String) {
    let Some(spec) = api_provider_spec(provider) else {
        return (false, "Geçersiz sağlayıcı.".to_string());
    };
    let base = match effective_base_url(provider, custom_url) {
        Ok(b) => b,
        Err(e) => return (false, e),
    };
    if spec.requires_key && !has_api_key(provider) {
        return (
            false,
            format!("API anahtarı kayıtlı değil · Endpoint: {base}"),
        );
    }
    match list_api_models(provider, Some(&base), None) {
        Ok(models) => (
            true,
            format!(
                "Bağlı · {} model hazır · Endpoint: {base}",
                models.len()
            ),
        ),
        Err(e) => (false, format!("{e}\nEndpoint: {base}")),
    }
}

/// Invokes a direct BYO API or local OpenAI-compatible model with cancel responsiveness.
pub fn invoke_api(
    provider: &str,
    model: &str,
    prompt: &str,
    custom_url: Option<&str>,
    key_override: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> Result<String, String> {
    if is_cancelled(cancel) {
        return Err(CANCELLED_MSG.to_string());
    }
    let spec = api_provider_spec(provider).ok_or_else(|| "Geçersiz API sağlayıcısı.".to_string())?;
    let base = effective_base_url(provider, custom_url)?;
    let key = resolve_key(spec, key_override)?;
    let chosen_model = if model.trim().is_empty() {
        spec.default_model.to_string()
    } else {
        model.trim().to_string()
    };

    let provider_owned = provider.to_string();
    let prompt_owned = prompt.to_string();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let res = invoke_api_sync(spec, &provider_owned, &base, &chosen_model, &prompt_owned, key.as_deref());
        let _ = tx.send(res);
    });

    loop {
        if is_cancelled(cancel) {
            return Err(CANCELLED_MSG.to_string());
        }
        match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(res) => return res,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(format!("{provider} isteği beklenmedik şekilde sonlandı."));
            }
        }
    }
}

fn invoke_api_sync(
    spec: ApiProviderSpec,
    provider: &str,
    base: &str,
    model: &str,
    prompt: &str,
    key: Option<&str>,
) -> Result<String, String> {
    let agent = http_agent(180);

    match spec.protocol {
        ApiProtocol::OpenAiCompat => {
            let url = format!("{base}/chat/completions");
            let mut req = agent
                .post(&url)
                .set("Content-Type", "application/json")
                .set("Accept", "application/json");
            if let Some(k) = key {
                req = req.set("Authorization", &format!("Bearer {k}"));
            }
            if provider == "OpenRouter" {
                req = req
                    .set("HTTP-Referer", "https://github.com/aybrk-art/studai")
                    .set("X-Title", "Studai");
            }
            let body = json!({
                "model": model,
                "messages": [
                    {"role": "user", "content": prompt}
                ],
                "temperature": 0.2,
                "stream": false
            });
            let resp = req
                .send_json(body)
                .map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} yanıtı JSON olarak okunamadı."))?;
            let msg = payload
                .pointer("/choices/0/message")
                .ok_or_else(|| format!("{provider} boş yanıt döndürdü."))?;
            let text = extract_openai_message_text(msg);
            if text.trim().is_empty() {
                return Err(format!("{provider} boş yanıt döndürdü."));
            }
            Ok(text.trim().to_string())
        }
        ApiProtocol::Anthropic => {
            let url = format!("{base}/messages");
            let mut req = agent
                .post(&url)
                .set("Content-Type", "application/json")
                .set("anthropic-version", "2023-06-01");
            if let Some(k) = key {
                req = req.set("x-api-key", k);
            }
            let body = json!({
                "model": model,
                "max_tokens": 4096,
                "messages": [
                    {"role": "user", "content": prompt}
                ]
            });
            let resp = req
                .send_json(body)
                .map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} yanıtı okunamadı."))?;
            let mut parts = Vec::new();
            if let Some(arr) = payload.get("content").and_then(Value::as_array) {
                for item in arr {
                    if let Some(t) = item.get("text").and_then(Value::as_str) {
                        parts.push(t);
                    }
                }
            }
            let joined = parts.join("\n");
            if joined.trim().is_empty() {
                return Err(format!("{provider} boş yanıt döndürdü."));
            }
            Ok(joined.trim().to_string())
        }
        ApiProtocol::Gemini => {
            let url = format!("{base}/models/{model}:generateContent");
            let mut req = agent.post(&url).set("Content-Type", "application/json");
            if let Some(k) = key {
                req = req.set("x-goog-api-key", k);
            }
            let body = json!({
                "contents": [
                    {
                        "role": "user",
                        "parts": [{"text": prompt}]
                    }
                ]
            });
            let resp = req
                .send_json(body)
                .map_err(|e| format_ureq_error(provider, e))?;
            let payload: Value = resp
                .into_json()
                .map_err(|_| format!("{provider} yanıtı okunamadı."))?;
            let mut parts = Vec::new();
            if let Some(arr) = payload
                .pointer("/candidates/0/content/parts")
                .and_then(Value::as_array)
            {
                for item in arr {
                    if let Some(t) = item.get("text").and_then(Value::as_str) {
                        parts.push(t);
                    }
                }
            }
            let joined = parts.join("\n");
            if joined.trim().is_empty() {
                return Err(format!("{provider} boş yanıt döndürdü."));
            }
            Ok(joined.trim().to_string())
        }
    }
}

fn extract_openai_message_text(msg: &Value) -> String {
    if let Some(s) = msg.get("content").and_then(Value::as_str) {
        if !s.trim().is_empty() {
            return s.to_string();
        }
    }
    if let Some(arr) = msg.get("content").and_then(Value::as_array) {
        let joined: String = arr
            .iter()
            .filter_map(|p| p.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
        if !joined.trim().is_empty() {
            return joined;
        }
    }
    if let Some(r) = msg.get("reasoning_content").and_then(Value::as_str) {
        return r.to_string();
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use tempfile::TempDir;
    use tiny_http::{Header, Response, Server};

    fn spawn_mock_server<F>(handler: F) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>)
    where
        F: Fn(&str, &str, &str) -> (u16, String) + Send + 'static,
    {
        let server = Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                if let Ok(Some(mut req)) = server.recv_timeout(Duration::from_millis(40)) {
                    let url = req.url().to_string();
                    let method = req.method().as_str().to_string();
                    let mut body = String::new();
                    let _ = req.as_reader().read_to_string(&mut body);
                    let (code, resp_body) = handler(&method, &url, &body);
                    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap();
                    let _ = req.respond(Response::from_string(resp_body).with_status_code(code).with_header(header));
                }
            }
        });
        (format!("http://127.0.0.1:{port}/v1"), stop, handle)
    }

    #[test]
    fn test_openai_compat_models_completion_and_error_redaction() {
        let (base, stop, handle) = spawn_mock_server(|method, url, body| {
            if method == "GET" && url == "/v1/models" {
                return (
                    200,
                    json!({"data": [{"id": "nvidia/nemotron-test"}, {"id": "meta/llama-test"}]}).to_string(),
                );
            }
            if method == "POST" && url == "/v1/chat/completions" {
                if body.contains("trigger-401") {
                    return (401, r#"{"error":"invalid nvapi-dummySecretKey1234567890"}"#.to_string());
                }
                if body.contains("trigger-429") {
                    return (429, r#"{"error":"rate limit nvapi-dummySecretKey1234567890"}"#.to_string());
                }
                return (
                    200,
                    json!({"choices": [{"message": {"content": "MOCK_OPENAI_OK"}}]}).to_string(),
                );
            }
            (404, "{}".to_string())
        });

        let models = list_api_models("NVIDIA NIM", Some(&base), Some("nvapi-dummyTest0123456789abcdef")).unwrap();
        assert_eq!(models, vec!["meta/llama-test".to_string(), "nvidia/nemotron-test".to_string()]);

        let reply = invoke_api(
            "NVIDIA NIM",
            "nvidia/nemotron-test",
            "Say OK",
            Some(&base),
            Some("nvapi-dummyTest0123456789abcdef"),
            None,
        )
        .unwrap();
        assert_eq!(reply, "MOCK_OPENAI_OK");

        // Error messages must never leak API keys.
        let err429 = invoke_api(
            "NVIDIA NIM",
            "nvidia/nemotron-test",
            "trigger-429",
            Some(&base),
            Some("nvapi-dummyTest0123456789abcdef"),
            None,
        )
        .unwrap_err();
        assert!(err429.contains("429"));
        assert!(!err429.contains("nvapi-dummySecretKey"));

        // Local Ollama works without any API key.
        let local_reply = invoke_api("Ollama (Local)", "llama3.2", "Hi", Some(&base), None, None).unwrap();
        assert_eq!(local_reply, "MOCK_OPENAI_OK");

        // Pre-cancelled call returns immediately.
        let cancel = AtomicBool::new(true);
        let cancelled = invoke_api("Ollama (Local)", "llama3.2", "Hi", Some(&base), None, Some(&cancel)).unwrap_err();
        assert_eq!(cancelled, CANCELLED_MSG);

        stop.store(true, Ordering::Relaxed);
        let _ = handle.join();
    }

    #[test]
    fn test_anthropic_and_gemini_protocols_against_mock_http() {
        let (base, stop, handle) = spawn_mock_server(|method, url, _body| {
            if method == "POST" && url == "/v1/messages" {
                return (
                    200,
                    json!({"content": [{"type": "text", "text": "ANTHROPIC_OK"}]}).to_string(),
                );
            }
            if method == "POST" && url.contains(":generateContent") {
                return (
                    200,
                    json!({"candidates": [{"content": {"parts": [{"text": "GEMINI_OK"}]}}]}).to_string(),
                );
            }
            (404, "{}".to_string())
        });

        let a_out = invoke_api("Anthropic API", "claude-sonnet-4-20250514", "hi", Some(&base), Some("sk-ant-dummy1234567890abcd"), None).unwrap();
        assert_eq!(a_out, "ANTHROPIC_OK");

        let g_out = invoke_api("Gemini API", "gemini-2.5-flash", "hi", Some(&base), Some("AIzaDummyKey1234567890abcdefghijk"), None).unwrap();
        assert_eq!(g_out, "GEMINI_OK");

        stop.store(true, Ordering::Relaxed);
        let _ = handle.join();
    }

    #[test]
    fn test_endpoints_persist_without_storing_any_api_keys() {
        let dir = TempDir::new().unwrap();
        let cfg = dir.path().join("v02.json");
        let mut endpoints = BTreeMap::new();
        endpoints.insert("Ollama (Local)".to_string(), "http://127.0.0.1:11434/v1/".to_string());
        save_api_endpoints_to(&endpoints, &cfg).unwrap();

        let reloaded = load_api_endpoints_from(&cfg);
        assert_eq!(reloaded.get("Ollama (Local)").map(String::as_str), Some("http://127.0.0.1:11434/v1"));
        let raw = fs::read_to_string(&cfg).unwrap();
        assert!(!raw.contains("api_key"));
        assert!(!raw.contains("nvapi-"));
    }

    #[test]
    fn test_windows_credential_vault_roundtrip_and_cleanup() {
        let entry = keyring::Entry::new(KEYRING_SERVICE, "__studai_unit_test_slot__").unwrap();
        entry.set_password("dummy-vault-value-12345").unwrap();
        assert_eq!(entry.get_password().unwrap(), "dummy-vault-value-12345");
        entry.delete_credential().unwrap();
        assert!(entry.get_password().is_err());
    }

    #[test]
    #[ignore = "live NVIDIA NIM test via transient env var STUDA_TEST_NVAPI_KEY"]
    fn test_live_nvidia_nim_models_and_completion() {
        let key = std::env::var("STUDA_TEST_NVAPI_KEY").expect("set STUDA_TEST_NVAPI_KEY in env");
        let models = list_api_models("NVIDIA NIM", None, Some(&key)).unwrap();
        eprintln!("[LIVE-NVIDIA] Discovered {} models", models.len());
        assert!(!models.is_empty());

        // Prefer a fast live chat/instruct model from the catalog (avoiding embed/guard models).
        let preferred = [
            "nvidia/nemotron-3.5-lightning-30b-a3b",
            "google/gemma-3-12b-it",
            "qwen/qwen4-35b-a3b",
            "google/gemma-3-4b-it",
        ];
        let chosen = preferred
            .iter()
            .find(|p| models.iter().any(|m| m == *p))
            .map(|s| (*s).to_string())
            .unwrap_or_else(|| models[0].clone());
        eprintln!("[LIVE-NVIDIA] Testing model: {chosen}");

        let out = invoke_api(
            "NVIDIA NIM",
            &chosen,
            "Reply with ONLY the exact string: STUDAI_NVIDIA_OK",
            None,
            Some(&key),
            None,
        )
        .unwrap();
        eprintln!("[LIVE-NVIDIA] Reply: {out}");
        assert!(out.contains("STUDAI_NVIDIA_OK"), "unexpected reply: {out}");
    }
}
