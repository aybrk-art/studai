//! Model catalogs exposed by the official local CLIs.

use crate::engine::{apply_no_window, executable, is_valid_model_id, provider_env, run_command_timeout, tail_chars};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tempfile::Builder;

pub const CLAUDE_ALIASES: [&str; 3] = ["opus", "sonnet", "haiku"];

pub fn list_models(provider: &str) -> Result<Vec<String>, String> {
    let raw_models = if provider == "Codex" {
        codex_server_list_models()?
    } else if provider == "Antigravity" {
        let binary = executable(provider)?;
        let env_map = provider_env(provider);
        let out = run_command_timeout(
            &binary,
            &["models".to_string()],
            None,
            Some(&env_map),
            None,
            Duration::from_secs(30),
        )?;
        if out.status_code != 0 {
            let detail = if !out.stderr.trim().is_empty() {
                out.stderr.trim()
            } else {
                out.stdout.trim()
            };
            return Err(tail_chars(detail, 1800));
        }
        let re = Regex::new(r"(?m)^[ \t]*(\S+)(?:\t|[ ]{2,})\S").unwrap();
        re.captures_iter(&out.stdout)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect()
    } else {
        return Err("Bu sağlayıcı için otomatik liste uygulanmadı.".to_string());
    };

    let mut seen = HashSet::new();
    let valid: Vec<String> = raw_models
        .into_iter()
        .filter(|m| is_valid_model_id(m) && seen.insert(m.clone()))
        .collect();
    if valid.is_empty() {
        return Err(format!("{provider} kullanılabilir model kimliği döndürmedi."));
    }
    Ok(valid)
}

pub fn codex_request(method: &str) -> Result<Value, String> {
    let method_owned = method.to_string();
    codex_server_session(move |req| req(&method_owned, json!({})))
}

fn codex_server_list_models() -> Result<Vec<String>, String> {
    codex_server_session(|req| {
        let mut models = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let mut params = json!({"includeHidden": false, "limit": 100});
            if let Some(ref c) = cursor {
                params["cursor"] = Value::String(c.clone());
            }
            let page = req("model/list", params)?;
            if let Some(arr) = page.get("data").and_then(Value::as_array) {
                for item in arr {
                    if let Some(m) = item.get("model").and_then(Value::as_str) {
                        models.push(m.to_string());
                    }
                }
            }
            match page.get("nextCursor").and_then(Value::as_str) {
                Some(next) if !next.is_empty() => cursor = Some(next.to_string()),
                _ => return Ok(models),
            }
        }
    })
}

fn codex_server_session<T, F>(fetch: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&mut dyn FnMut(&str, Value) -> Result<Value, String>) -> Result<T, String> + Send + 'static,
{
    let binary = executable("Codex")?;
    let env_map = provider_env("Codex");
    let tmp = Builder::new()
        .prefix("ai-orch-codex-")
        .tempdir()
        .map_err(|e| format!("Geçici klasör oluşturulamadı: {e}"))?;

    let mut cmd = Command::new(&binary);
    cmd.args(["-c", r#"model_provider="openai""#, "app-server", "--listen", "stdio://"])
        .current_dir(tmp.path())
        .env_clear()
        .envs(&env_map)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    apply_no_window(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Codex App Server başlatılamadı: {e}"))?;

    let mut stdin = child.stdin.take().ok_or_else(|| "Codex stdin açılamadı.".to_string())?;
    let stdout = child.stdout.take().ok_or_else(|| "Codex stdout açılamadı.".to_string())?;

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut send_msg = |method: &str, params: Value, id: Option<u64>| -> Result<(), String> {
            let mut msg = json!({"method": method, "params": params});
            if let Some(i) = id {
                msg["id"] = json!(i);
            }
            let line = format!("{msg}\n");
            stdin
                .write_all(line.as_bytes())
                .and_then(|_| stdin.flush())
                .map_err(|e| format!("Codex App Server yazma hatası: {e}"))
        };

        let mut read_reply = |req_id: u64| -> Result<Value, String> {
            let mut line = String::new();
            loop {
                line.clear();
                let n = reader
                    .read_line(&mut line)
                    .map_err(|e| format!("Codex App Server okuma hatası: {e}"))?;
                if n == 0 {
                    return Err("Codex App Server yanıt vermeden kapandı.".to_string());
                }
                let Ok(val) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };
                if val.get("id").and_then(Value::as_u64) != Some(req_id) {
                    continue;
                }
                if let Some(err) = val.get("error") {
                    let msg = err
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("İstek başarısız.");
                    return Err(format!("Codex App Server: {msg}"));
                }
                return Ok(val.get("result").cloned().unwrap_or(Value::Null));
            }
        };

        let outcome = (|| -> Result<T, String> {
            send_msg(
                "initialize",
                json!({"clientInfo": {"name": "ai_orchestrator", "title": "AI Orchestrator", "version": "0.4.0"}}),
                Some(0),
            )?;
            let _ = read_reply(0)?;
            send_msg("initialized", json!({}), None)?;

            let mut req_id: u64 = 0;
            let mut request = |method: &str, params: Value| -> Result<Value, String> {
                req_id += 1;
                send_msg(method, params, Some(req_id))?;
                read_reply(req_id)
            };
            fetch(&mut request)
        })();
        let _ = tx.send(outcome);
    });

    let result = match rx.recv_timeout(Duration::from_secs(30)) {
        Ok(res) => res,
        Err(_) => Err("Codex App Server 30 saniyede yanıt vermedi.".to_string()),
    };

    let _ = child.kill();
    let _ = child.wait();
    result
}
