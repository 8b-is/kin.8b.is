#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]

//! Pure-Rust zero-float AMD Token Lab background worker offload (`https://api.tokenlab.amd.com/v1`).
//! Credentials are read from `AMD_TOKENLAB_API_KEY` or `~/.config/amd-tokenlab/api_key` (`0600`)
//! and passed strictly over `curl --config -` stdin (never in process argv or logs).

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const AMD_CHAT_URL: &str = "https://api.tokenlab.amd.com/v1/chat/completions";
pub const DEFAULT_AMD_WORKER_MODEL: &str = "DeepSeek-V4.1-Flash";

fn resolve_amd_api_key() -> Option<String> {
    if let Ok(k) = env::var("AMD_TOKENLAB_API_KEY") {
        let clean: String = k.chars().filter(|&c| c != '\r' && c != '\n' && c != '"').collect();
        if !clean.is_empty() {
            return Some(clean);
        }
    }
    let home = env::var_os("HOME")?;
    let path = PathBuf::from(home).join(".config/amd-tokenlab/api_key");
    let raw = fs::read_to_string(path).ok()?;
    let clean: String = raw
        .trim()
        .chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '"')
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

#[must_use]
pub fn amd_worker_ready() -> bool {
    resolve_amd_api_key().is_some()
}

/// Dispatch an explicit background worker task to AMD Token Lab (saves primary model quota).
pub fn dispatch_amd_worker(
    model: &str,
    system_prompt: &str,
    task: &str,
    json_escape: fn(&str) -> String,
    extract_json_field: fn(&str, &str) -> Option<String>,
) -> Result<String, String> {
    let api_key = resolve_amd_api_key()
        .ok_or_else(|| "AMD Token Lab key missing (~/.config/amd-tokenlab/api_key)".to_string())?;
    let eff_model = if model.trim().is_empty() {
        DEFAULT_AMD_WORKER_MODEL
    } else {
        model.trim()
    };

    let payload = format!(
        "{{\"model\":\"{}\",\"max_tokens\":512,\"messages\":[{{\"role\":\"system\",\"content\":\"{}\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
        json_escape(eff_model),
        json_escape(system_prompt),
        json_escape(task)
    );

    let mut child = Command::new("curl")
        .args([
            "-fsS",
            "-m",
            "30",
            "--config",
            "-",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload,
            AMD_CHAT_URL,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl spawn failed: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(stdin, "header = \"Authorization: Bearer {api_key}\"");
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl wait failed: {e}"))?;
    if !out.status.success() {
        return Err(format!("AMD Token Lab HTTP failed (code {:?})", out.status.code()));
    }
    let body = String::from_utf8(out.stdout).map_err(|_| "invalid utf8 from AMD".to_string())?;
    extract_json_field(&body, "content")
        .ok_or_else(|| "AMD response missing message content".to_string())
}
