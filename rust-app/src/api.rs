use std::env;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{json, Value};

use crate::models::{
    NewCronPayload, ProviderModelsStatus, ProviderTestResult, SessionsOverview, SkillsOverview,
    Snapshot, UpdateInfo,
};

pub const ROSE_PORT: u16 = 8765;
pub const BASE_URL: &str = "http://127.0.0.1:8765";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(1200))
        .timeout_read(Duration::from_secs(15))
        .timeout_write(Duration::from_secs(5))
        .build()
}

/// Extract the backend's JSON `error` field when available instead of showing
/// a bare HTTP status code.
fn fmt_err(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            if let Ok(body) = resp.into_string() {
                if let Ok(v) = serde_json::from_str::<Value>(&body) {
                    if let Some(msg) = v.get("error").and_then(|x| x.as_str()) {
                        let m = msg.trim();
                        if !m.is_empty() {
                            return m.to_string();
                        }
                    }
                }
            }
            format!("Request failed (HTTP {code})")
        }
        other => other.to_string(),
    }
}

pub fn check_health(timeout_ms: u64) -> bool {
    let addr: SocketAddr = format!("127.0.0.1:{}", ROSE_PORT).parse().unwrap();
    let timeout = Duration::from_millis(timeout_ms);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!(
        "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        ROSE_PORT
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut buf = Vec::with_capacity(512);
    let _ = stream.read_to_end(&mut buf);
    let resp = String::from_utf8_lossy(&buf);
    resp.contains("200 OK") && resp.contains("\"ok\"")
}

pub fn find_backend_root() -> Option<(PathBuf, PathBuf)> {
    let mut candidates = Vec::new();
    if let Ok(exe) = env::current_exe() {
        let mut p = exe.parent().map(|d| d.to_path_buf());
        for _ in 0..5 {
            if let Some(dir) = p {
                candidates.push(dir.clone());
                p = dir.parent().map(|d| d.to_path_buf());
            } else {
                break;
            }
        }
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd);
    }
    candidates.push(PathBuf::from(r"D:\rose-pc"));
    if let Ok(local) = env::var("LOCALAPPDATA") {
        candidates.push(Path::new(&local).join("Rose"));
    }
    for root in candidates {
        let py = root.join(".venv").join("Scripts").join("python.exe");
        let app = root.join("app.py");
        if py.exists() && app.exists() {
            return Some((root, py));
        }
    }
    None
}

pub fn spawn_backend() -> Result<Child, String> {
    let (root, py) = find_backend_root()
        .ok_or_else(|| "Could not find Rose Python backend (.venv/app.py)".to_string())?;
    Command::new(py)
        .arg("-u")
        .arg("app.py")
        .arg("--no-browser")
        .arg("--port")
        .arg(ROSE_PORT.to_string())
        .current_dir(&root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to start backend: {e}"))
}

pub fn get_snapshot() -> Result<Snapshot, String> {
    let resp = agent()
        .get(&format!("{BASE_URL}/api/state"))
        .call()
        .map_err(fmt_err)?;
    resp.into_json::<Snapshot>().map_err(|e| e.to_string())
}

pub fn get_sessions() -> Result<SessionsOverview, String> {
    let resp = agent()
        .get(&format!("{BASE_URL}/api/sessions"))
        .call()
        .map_err(fmt_err)?;
    resp.into_json::<SessionsOverview>()
        .map_err(|e| e.to_string())
}

pub fn get_skills() -> Result<SkillsOverview, String> {
    let resp = agent()
        .get(&format!("{BASE_URL}/api/skills"))
        .call()
        .map_err(fmt_err)?;
    resp.into_json::<SkillsOverview>()
        .map_err(|e| e.to_string())
}

pub fn get_update() -> Result<UpdateInfo, String> {
    let resp = agent()
        .get(&format!("{BASE_URL}/api/update"))
        .call()
        .map_err(fmt_err)?;
    resp.into_json::<UpdateInfo>().map_err(|e| e.to_string())
}

pub fn send_chat(text: &str) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/chat"))
        .send_json(json!({ "text": text }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn new_session() -> Result<String, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/sessions/new"))
        .send_json(json!({}))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("sessionId")
        .and_then(|s| s.as_str())
        .unwrap_or("main")
        .to_string())
}

pub fn switch_session(session_id: &str) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/sessions/switch"))
        .send_json(json!({ "sessionId": session_id }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn delete_session(session_id: &str) -> Result<(), String> {
    agent()
        .delete(&format!("{BASE_URL}/api/sessions/{session_id}"))
        .call()
        .map_err(fmt_err)?;
    Ok(())
}

pub fn start_voice() -> Result<(), String> {
    // Pure native Rust desktop app uses PC's real microphone + speakers
    // directly (`allowPcAudio: true`) instead of requiring a browser WS tab.
    agent()
        .post(&format!("{BASE_URL}/api/session/start"))
        .send_json(json!({ "clientId": "rose-rust-native", "allowPcAudio": true }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn stop_voice() -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/session/stop"))
        .send_json(json!({}))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn toggle_mute() -> Result<bool, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/session/mute"))
        .send_json(json!({}))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("muted").and_then(|m| m.as_bool()).unwrap_or(false))
}

pub fn set_wake_armed(armed: bool) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/wake_armed"))
        .send_json(json!({ "armed": armed }))
        .map_err(fmt_err)?;
    Ok(())
}

/// Partial settings patch — backend merges safely without touching masked keys.
pub fn patch_settings(patch: Value) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/settings"))
        .send_json(patch)
        .map_err(fmt_err)?;
    Ok(())
}

pub fn run_multi_agent(objective: &str, mode: &str) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/multi-agent/run"))
        .send_json(json!({ "objective": objective, "mode": mode, "background": true }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn cancel_multi_agent(run_id: &str) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/multi-agent/cancel"))
        .send_json(json!({ "runId": run_id }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn clear_commands() -> Result<(), String> {
    agent()
        .delete(&format!("{BASE_URL}/api/commands"))
        .call()
        .map_err(fmt_err)?;
    Ok(())
}

pub fn add_memory(content: &str, category: &str) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/memories"))
        .send_json(json!({ "content": content, "category": category, "importance": 4 }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn delete_memory(id: i64) -> Result<(), String> {
    agent()
        .delete(&format!("{BASE_URL}/api/memories/{id}"))
        .call()
        .map_err(fmt_err)?;
    Ok(())
}

pub fn toggle_cron(id: i64, enabled: bool) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/cron/toggle"))
        .send_json(json!({ "id": id, "enabled": enabled }))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn run_cron(id: i64) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/cron/{id}/run"))
        .send_json(json!({}))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn delete_cron(id: i64) -> Result<(), String> {
    agent()
        .delete(&format!("{BASE_URL}/api/cron/{id}"))
        .call()
        .map_err(fmt_err)?;
    Ok(())
}

pub fn add_cron(payload: &NewCronPayload) -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/cron"))
        .send_json(serde_json::to_value(payload).map_err(|e| e.to_string())?)
        .map_err(fmt_err)?;
    Ok(())
}

pub fn refresh_skills() -> Result<SkillsOverview, String> {
    let resp = agent()
        .post(&format!("{BASE_URL}/api/skills/refresh"))
        .send_json(json!({}))
        .map_err(fmt_err)?;
    resp.into_json::<SkillsOverview>()
        .map_err(|e| e.to_string())
}

pub fn capture_screenshot() -> Result<(), String> {
    agent()
        .post(&format!("{BASE_URL}/api/screenshot"))
        .send_json(json!({}))
        .map_err(fmt_err)?;
    Ok(())
}

pub fn get_provider_models(refresh: bool) -> Result<ProviderModelsStatus, String> {
    let url = if refresh {
        format!("{BASE_URL}/api/models/providers?refresh=1")
    } else {
        format!("{BASE_URL}/api/models/providers")
    };
    let resp = agent().get(&url).call().map_err(fmt_err)?;
    resp.into_json::<ProviderModelsStatus>()
        .map_err(|e| e.to_string())
}

pub fn fetch_live_models(api_key: &str) -> Result<Vec<String>, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/models/live"))
        .send_json(json!({ "apiKey": api_key }))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

pub fn fetch_inception_models(api_key: &str) -> Result<Vec<String>, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/models/inception"))
        .send_json(json!({ "apiKey": api_key }))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

pub fn fetch_openrouter_models(api_key: &str) -> Result<Vec<String>, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/models/openrouter"))
        .send_json(json!({ "apiKey": api_key }))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

pub fn fetch_provider_models(payload: Value) -> Result<Vec<String>, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/models/provider"))
        .send_json(payload)
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(v.get("models")
        .and_then(|m| m.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default())
}

pub fn test_provider(payload: Value) -> Result<ProviderTestResult, String> {
    let resp = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(1500))
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(5))
        .build()
        .post(&format!("{BASE_URL}/api/providers/test"))
        .send_json(payload)
        .map_err(fmt_err)?;
    resp.into_json::<ProviderTestResult>()
        .map_err(|e| e.to_string())
}
