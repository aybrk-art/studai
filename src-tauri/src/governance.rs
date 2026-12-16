//! Governance layer: automatic secret redaction, human approval gates, and auditable execution receipts.

use crate::engine::head_chars;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingApproval {
    pub id: String,
    pub chat_id: String,
    pub agent_id: String,
    pub role: String,
    pub provider: String,
    pub model: String,
    pub permissions: Vec<String>,
    pub workspace: String,
    pub instruction: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionReceipt {
    pub id: String,
    pub chat: String,
    pub agent_id: String,
    pub role: String,
    pub provider: String,
    pub model: String,
    pub permissions: String,
    pub decision: String, // "auto" | "approved" | "denied"
    pub status: String,   // "completed" | "failed" | "cancelled" | "denied"
    pub instruction: String,
    pub summary: String,
    pub stamp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalOutcome {
    Approved,
    Denied,
    Cancelled,
}

pub struct GateSlot {
    state: Mutex<Option<ApprovalOutcome>>,
    cvar: Condvar,
}

impl GateSlot {
    fn new() -> Self {
        Self {
            state: Mutex::new(None),
            cvar: Condvar::new(),
        }
    }
}

/// Thread-safe registry of in-flight human approval gates.
#[derive(Default)]
pub struct ApprovalHub {
    slots: Mutex<HashMap<String, Arc<GateSlot>>>,
}

impl ApprovalHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, id: &str) -> Arc<GateSlot> {
        let slot = Arc::new(GateSlot::new());
        self.slots
            .lock()
            .unwrap()
            .insert(id.to_string(), Arc::clone(&slot));
        slot
    }

    pub fn resolve(&self, id: &str, outcome: ApprovalOutcome) -> bool {
        let slot = self.slots.lock().unwrap().remove(id);
        if let Some(s) = slot {
            let mut guard = s.state.lock().unwrap();
            *guard = Some(outcome);
            s.cvar.notify_all();
            true
        } else {
            false
        }
    }

    pub fn cancel_all(&self) {
        let all: Vec<Arc<GateSlot>> = self
            .slots
            .lock()
            .unwrap()
            .drain()
            .map(|(_, s)| s)
            .collect();
        for s in all {
            let mut guard = s.state.lock().unwrap();
            if guard.is_none() {
                *guard = Some(ApprovalOutcome::Cancelled);
                s.cvar.notify_all();
            }
        }
    }

    pub fn wait_for(&self, id: &str, slot: &Arc<GateSlot>, cancel: Option<&AtomicBool>) -> ApprovalOutcome {
        let mut guard = slot.state.lock().unwrap();
        loop {
            if let Some(decision) = *guard {
                return decision;
            }
            if cancel.map(|c| c.load(Ordering::Relaxed)).unwrap_or(false) {
                self.slots.lock().unwrap().remove(id);
                return ApprovalOutcome::Cancelled;
            }
            let (next_guard, _) = slot
                .cvar
                .wait_timeout(guard, Duration::from_millis(80))
                .unwrap();
            guard = next_guard;
        }
    }
}

/// Deterministically redact API keys, OAuth/Bearer tokens, JWTs, and secret assignments
/// before any text is written into SQLite logs, task details, or execution receipts.
pub fn redact_secrets(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    static RE_OPENAI: OnceLock<Regex> = OnceLock::new();
    static RE_NVIDIA: OnceLock<Regex> = OnceLock::new();
    static RE_GOOGLE: OnceLock<Regex> = OnceLock::new();
    static RE_GITHUB: OnceLock<Regex> = OnceLock::new();
    static RE_AWS: OnceLock<Regex> = OnceLock::new();
    static RE_JWT: OnceLock<Regex> = OnceLock::new();
    static RE_BEARER: OnceLock<Regex> = OnceLock::new();
    static RE_ENV_SECRET: OnceLock<Regex> = OnceLock::new();

    let re_openai = RE_OPENAI.get_or_init(|| {
        Regex::new(r"\bsk-(?:ant-|proj-|live-|test-)?[A-Za-z0-9_-]{16,}\b").unwrap()
    });
    let re_nvidia = RE_NVIDIA.get_or_init(|| Regex::new(r"\bnvapi-[A-Za-z0-9_-]{16,}\b").unwrap());
    let re_google = RE_GOOGLE.get_or_init(|| Regex::new(r"\bAIza[A-Za-z0-9_-]{25,}\b").unwrap());
    let re_github = RE_GITHUB.get_or_init(|| {
        Regex::new(r"\b(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,})\b").unwrap()
    });
    let re_aws = RE_AWS.get_or_init(|| Regex::new(r"\bAKIA[0-9A-Z]{16}\b").unwrap());
    let re_jwt = RE_JWT.get_or_init(|| {
        Regex::new(r"\beyJ[A-Za-z0-9_-]{12,}\.eyJ[A-Za-z0-9_-]{12,}\.[A-Za-z0-9_-]{8,}\b").unwrap()
    });
    let re_bearer = RE_BEARER.get_or_init(|| {
        Regex::new(r"(?i)\b(Bearer\s+)[A-Za-z0-9._~+/=-]{16,}").unwrap()
    });
    let re_env_secret = RE_ENV_SECRET.get_or_init(|| {
        Regex::new(
            r#"(?i)\b([A-Z0-9_]*(?:API_KEY|SECRET|ACCESS_TOKEN|AUTH_TOKEN|PASSWORD|PRIVATE_KEY)[A-Z0-9_]*)\s*([=:])\s*["']?([^\s"']{10,})["']?"#,
        )
        .unwrap()
    });

    let s = re_openai.replace_all(input, "[REDACTED_API_KEY]");
    let s = re_nvidia.replace_all(&s, "[REDACTED_NVIDIA_KEY]");
    let s = re_google.replace_all(&s, "[REDACTED_GOOGLE_KEY]");
    let s = re_github.replace_all(&s, "[REDACTED_GH_TOKEN]");
    let s = re_aws.replace_all(&s, "[REDACTED_AWS_KEY]");
    let s = re_jwt.replace_all(&s, "[REDACTED_JWT]");
    let s = re_bearer.replace_all(&s, "${1}[REDACTED_TOKEN]");
    let s = re_env_secret.replace_all(&s, "${1}${2}[REDACTED]");
    s.into_owned()
}

pub fn summarize_for_receipt(text: &str) -> String {
    let redacted = redact_secrets(text);
    let single_line = redacted
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    head_chars(&single_line, 360)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_redact_secrets_masks_all_common_credentials() {
        let sample = concat!(
            "Using key sk-proj-abcdefghijklmnopqrstuvwxyz123456 and ",
            "nvapi-dummyTestKey0123456789abcdef and ",
            "AIzaSyD-1234567890abcdefghijklmnopqrs, ",
            "token ghp_1234567890abcdefghij1234567890, ",
            "Authorization: Bearer abcdef1234567890.xyz9876543210, ",
            "MY_SECRET_KEY=super_secret_value_999, ",
            "and normal code path src/engine.rs:42"
        );
        let out = redact_secrets(sample);
        assert!(!out.contains("sk-proj-"));
        assert!(!out.contains("nvapi-dummy"));
        assert!(!out.contains("AIzaSyD"));
        assert!(!out.contains("ghp_12345"));
        assert!(!out.contains("abcdef1234567890"));
        assert!(!out.contains("super_secret_value_999"));
        assert!(out.contains("[REDACTED_API_KEY]"));
        assert!(out.contains("[REDACTED_NVIDIA_KEY]"));
        assert!(out.contains("[REDACTED_GOOGLE_KEY]"));
        assert!(out.contains("[REDACTED_GH_TOKEN]"));
        assert!(out.contains("Bearer [REDACTED_TOKEN]"));
        assert!(out.contains("MY_SECRET_KEY=[REDACTED]"));
        assert!(out.contains("src/engine.rs:42"));
    }

    #[test]
    fn test_approval_hub_approve_deny_and_cancel() {
        let hub = Arc::new(ApprovalHub::new());
        let slot1 = hub.register("g1");
        let hub_bg = Arc::clone(&hub);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            hub_bg.resolve("g1", ApprovalOutcome::Approved);
        });
        assert_eq!(hub.wait_for("g1", &slot1, None), ApprovalOutcome::Approved);

        let slot2 = hub.register("g2");
        let cancel = AtomicBool::new(true);
        assert_eq!(hub.wait_for("g2", &slot2, Some(&cancel)), ApprovalOutcome::Cancelled);
    }
}
