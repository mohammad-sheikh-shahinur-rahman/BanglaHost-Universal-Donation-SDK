//! Structured, privacy-safe diagnostics and secret-redacting logger.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::json::{write_escaped_string, JsonValue};
use crate::security::redact_sensitive_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticEvent {
    pub sequence: u64,
    pub level: LogLevel,
    pub category: String,
    pub message: String,
}

/// Thread-safe ring-buffered diagnostics logger that strips secrets, tokens, and card numbers.
pub struct DiagnosticsLogger {
    inner: Mutex<DiagnosticsState>,
    capacity: usize,
}

struct DiagnosticsState {
    next_seq: u64,
    events: Vec<DiagnosticEvent>,
}

impl DiagnosticsLogger {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Mutex::new(DiagnosticsState {
                next_seq: 1,
                events: Vec::new(),
            }),
            capacity: capacity.max(16),
        }
    }

    pub fn log(&self, level: LogLevel, category: &str, message: &str) {
        let safe_msg = redact_sensitive_text(message);
        let safe_cat = redact_sensitive_text(category);
        if let Ok(mut guard) = self.inner.lock() {
            let seq = guard.next_seq;
            guard.next_seq += 1;
            if guard.events.len() >= self.capacity {
                guard.events.remove(0);
            }
            guard.events.push(DiagnosticEvent {
                sequence: seq,
                level,
                category: safe_cat,
                message: safe_msg,
            });
        }
    }

    pub fn events(&self) -> Vec<DiagnosticEvent> {
        self.inner
            .lock()
            .map(|g| g.events.clone())
            .unwrap_or_default()
    }

    /// Exports a sanitized JSON diagnostics report guaranteed to exclude secrets and PII.
    pub fn export_sanitized_json(&self, sdk_version: &str, environment: &str) -> String {
        let events = self.events();
        let mut root = BTreeMap::new();
        root.insert(
            "sdk_version".to_string(),
            JsonValue::String(sdk_version.to_string()),
        );
        root.insert(
            "environment".to_string(),
            JsonValue::String(environment.to_string()),
        );
        root.insert(
            "privacy_guarantee".to_string(),
            JsonValue::String(
                "Secrets, credentials, card numbers, and personal donor details are excluded/redacted."
                    .to_string(),
            ),
        );

        let arr = events
            .into_iter()
            .map(|ev| {
                let mut m = BTreeMap::new();
                m.insert("seq".to_string(), JsonValue::Number(ev.sequence as f64));
                m.insert(
                    "level".to_string(),
                    JsonValue::String(ev.level.as_str().to_string()),
                );
                m.insert("category".to_string(), JsonValue::String(ev.category));
                m.insert("message".to_string(), JsonValue::String(ev.message));
                JsonValue::Object(m)
            })
            .collect();
        root.insert("events".to_string(), JsonValue::Array(arr));

        let mut out = JsonValue::Object(root).to_pretty_string();
        if !out.ends_with('\n') {
            out.push('\n');
        }
        let _ = write_escaped_string; // referenced for module cleanliness
        out
    }
}
