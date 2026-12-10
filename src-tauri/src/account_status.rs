//! Read local account and quota state without exposing account identifiers.

use crate::engine::{executable, provider_env, run_command_timeout, RunOutput};
use crate::model_catalog::codex_request;
use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::Europe::Istanbul;
use serde_json::Value;
use std::time::Duration;
use tempfile::Builder;

pub fn local_command(provider: &str, args: &[&str]) -> Result<RunOutput, String> {
    let binary = executable(provider)?;
    let env_map = provider_env(provider);
    let tmp = Builder::new()
        .prefix("ai-orch-account-")
        .tempdir()
        .map_err(|e| format!("Geçici klasör oluşturulamadı: {e}"))?;
    let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    run_command_timeout(
        &binary,
        &owned,
        Some(tmp.path()),
        Some(&env_map),
        None,
        Duration::from_secs(30),
    )
}

pub fn cli_version(provider: &str) -> Result<String, String> {
    let out = local_command(provider, &["--version"])?;
    if out.status_code != 0 || out.stdout.trim().is_empty() {
        return Err("CLI sürümü okunamadı.".to_string());
    }
    Ok(out
        .stdout
        .trim()
        .lines()
        .next()
        .unwrap_or("")
        .to_string())
}

pub fn claude_account() -> Result<Value, String> {
    let out = local_command("Claude Code", &["auth", "status", "--json"])?;
    serde_json::from_str(&out.stdout).map_err(|_| "Claude Code oturum bilgisi okunamadı.".to_string())
}

pub fn antigravity_quota() -> Result<Vec<Value>, String> {
    let out = local_command(
        "Antigravity",
        &[
            "--settings",
            r#"{"useG1Credits":false,"modelProvider":"","disableSlashCommands":false}"#,
            "-p",
            "/usage",
            "--output-format",
            "json",
        ],
    )?;
    let payload: Value =
        serde_json::from_str(&out.stdout).map_err(|_| "Antigravity kotası alınamadı.".to_string())?;
    if out.status_code != 0 || payload.get("status").and_then(Value::as_str) != Some("SUCCESS") {
        let err = payload
            .get("error")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("Antigravity kotası alınamadı.");
        return Err(err.to_string());
    }
    let groups = payload
        .pointer("/command/data/groups")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if groups.is_empty() {
        return Err("Antigravity, hesap için plan kotası bildirmedi.".to_string());
    }
    Ok(groups)
}

pub fn require_plan(provider: &str, check_quota: bool) -> Result<(), String> {
    if provider == "Antigravity" {
        let groups = antigravity_quota()?;
        let valid_ids = ["gemini-weekly", "3p-weekly", "gemini-5h", "3p-5h"];
        let has_plan = groups.iter().any(|g| {
            g.get("buckets")
                .and_then(Value::as_array)
                .map(|bs| {
                    bs.iter().any(|b| {
                        b.get("id")
                            .and_then(Value::as_str)
                            .map(|id| valid_ids.contains(&id))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false)
        });
        if !has_plan {
            return Err("Antigravity plan kotası doğrulanamadı. Kişisel Google oturumunu seç.".to_string());
        }
        Ok(())
    } else if provider == "Codex" {
        let out = local_command("Codex", &["login", "status"])?;
        let combined = format!("{}{}", out.stdout, out.stderr);
        if out.status_code != 0 || !combined.contains("using ChatGPT") {
            return Err("Codex için ChatGPT oturumu gerekli. Resmi CLI bağlantılarından giriş yap.".to_string());
        }
        if check_quota {
            let quotas = codex_request("account/rateLimits/read")?;
            let shared = quotas
                .pointer("/rateLimitsByLimitId/codex")
                .or_else(|| quotas.get("rateLimits"))
                .cloned()
                .unwrap_or(Value::Null);
            for key in ["primary", "secondary"] {
                if let Some(used) = shared
                    .get(key)
                    .and_then(|w| w.get("usedPercent"))
                    .and_then(Value::as_f64)
                {
                    if used >= 100.0 {
                        return Err("Codex'in ChatGPT plan kotası dolu. Kota yenilenince tekrar dene.".to_string());
                    }
                }
            }
        }
        Ok(())
    } else {
        let account = claude_account()?;
        let logged_in = account.get("loggedIn").and_then(Value::as_bool).unwrap_or(false);
        let first_party = account.get("apiProvider").and_then(Value::as_str) == Some("firstParty");
        let plan = account
            .get("subscriptionType")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !logged_in || !first_party || plan.is_empty() || plan == "free" {
            return Err("Claude Code için desteklenen bir Claude aboneliğiyle CLI oturumu gerekli.".to_string());
        }
        Ok(())
    }
}

fn format_number(val: f64) -> String {
    let rounded = (val * 10.0).round() / 10.0;
    if (rounded - rounded.trunc()).abs() < 1e-9 {
        format!("{}", rounded as i64)
    } else {
        format!("{rounded:.1}")
    }
}

pub fn reset_label(timestamp: Option<&Value>) -> String {
    let Some(ts) = timestamp else {
        return "yenilenme zamanı bildirilmedi".to_string();
    };
    let dt_utc: Option<DateTime<Utc>> = match ts {
        Value::String(s) if !s.is_empty() => DateTime::parse_from_rfc3339(s)
            .ok()
            .map(|d| d.with_timezone(&Utc)),
        Value::Number(n) => n
            .as_i64()
            .and_then(|secs| Utc.timestamp_opt(secs, 0).single())
            .or_else(|| {
                n.as_f64()
                    .and_then(|secs| Utc.timestamp_opt(secs as i64, 0).single())
            }),
        _ => None,
    };
    match dt_utc {
        Some(dt) => dt.with_timezone(&Istanbul).format("%d.%m %H:%M %Z").to_string(),
        None => "yenilenme zamanı bildirilmedi".to_string(),
    }
}

pub fn status_text(provider: &str) -> Result<String, String> {
    if provider == "Antigravity" {
        let mut lines = Vec::new();
        for group in antigravity_quota()? {
            if let Some(name) = group.get("name").and_then(Value::as_str) {
                lines.push(name.to_string());
            }
            if let Some(buckets) = group.get("buckets").and_then(Value::as_array) {
                for bucket in buckets {
                    let remaining = match bucket.get("remaining_fraction").and_then(Value::as_f64) {
                        Some(f) => format!("%{}", format_number(f * 100.0)),
                        None => "bildirilmedi".to_string(),
                    };
                    let window = match bucket.get("window").and_then(Value::as_str) {
                        Some("5h") => "5 saat",
                        Some("weekly") => "Haftalık",
                        _ => bucket.get("name").and_then(Value::as_str).unwrap_or("Kota"),
                    };
                    lines.push(format!(
                        "  {window} kalan {remaining} · {}",
                        reset_label(bucket.get("reset_time"))
                    ));
                }
            }
        }
        return Ok(lines.join("\n"));
    }

    if provider == "Codex" {
        require_plan(provider, false)?;
        let result = codex_request("account/rateLimits/read")?;
        let mut lines = vec!["ChatGPT oturumu doğrulandı".to_string()];

        let mut buckets: Vec<(String, Value)> = Vec::new();
        if let Some(map) = result.get("rateLimitsByLimitId").and_then(Value::as_object) {
            for (k, v) in map {
                buckets.push((k.clone(), v.clone()));
            }
        } else {
            buckets.push((
                "codex".to_string(),
                result.get("rateLimits").cloned().unwrap_or(Value::Null),
            ));
        }

        for (name, bucket) in buckets {
            let title = bucket
                .get("limitName")
                .and_then(Value::as_str)
                .unwrap_or(&name);
            lines.push(title.to_string());
            for key in ["primary", "secondary"] {
                if let Some(window) = bucket.get(key).and_then(Value::as_object) {
                    if let Some(used) = window.get("usedPercent").and_then(Value::as_f64) {
                        let period = match window.get("windowDurationMins").and_then(Value::as_i64) {
                            Some(300) => "5 saat".to_string(),
                            Some(10080) => "Haftalık".to_string(),
                            Some(m) => format!("{m} dk"),
                            None => "? dk".to_string(),
                        };
                        lines.push(format!(
                            "  {period} kullanılan %{} · {}",
                            format_number(used),
                            reset_label(window.get("resetsAt"))
                        ));
                    }
                }
            }
        }
        if !lines.iter().any(|l| l.starts_with("  ")) {
            lines.push("Kota yüzdesi sunucu tarafından bildirilmedi.".to_string());
        }
        return Ok(lines.join("\n"));
    }

    let account = claude_account()?;
    let plan = account
        .get("subscriptionType")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or("bildirilmedi");
    if account.get("loggedIn").and_then(Value::as_bool).unwrap_or(false) {
        Ok(format!("Claude Code oturumu açık · Plan: {plan}"))
    } else {
        Ok("Claude Code oturumu açık değil · Desteklenen abonelikle etkinleştirilebilir.".to_string())
    }
}
