use std::env;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

use crate::models::{
    NewCronPayload, ProviderModelsStatus, ProviderTestResult, SessionsOverview, SkillsOverview,
    Snapshot, UpdateInfo,
};

pub const ROSE_PORT: u16 = 8765;
pub const BASE_URL: &str = "http://127.0.0.1:8765";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_millis(1200))
        .timeout_read(Duration::from_secs(15))
        .timeout_write(Duration::from_secs(5))
        .build())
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
    let _ = stream.take(4096).read_to_end(&mut buf);
    let resp = String::from_utf8_lossy(&buf);
    let status_ok = resp
        .lines()
        .next()
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            lower.starts_with("http/1.") && lower.contains(" 200")
        })
        .unwrap_or(false);
    status_ok && resp.to_ascii_lowercase().contains("\"ok\"")
}

fn backend_job_handle() -> Option<HANDLE> {
    // Store the Job Object handle for the lifetime of the process so closing it
    // (exit, crash, abort, taskkill) immediately terminates the Python backend.
    static JOB: OnceLock<usize> = OnceLock::new();
    let raw = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            CloseHandle(job);
            return 0;
        }
        job as usize
    });
    if raw == 0 {
        None
    } else {
        Some(raw as HANDLE)
    }
}

fn open_backend_stderr_log() -> Stdio {
    let primary = env::var("LOCALAPPDATA")
        .ok()
        .map(|dir| PathBuf::from(dir).join("Rose").join("backend_stderr.log"));
    let fallback = env::temp_dir().join("rose_backend_stderr.log");
    for path in primary.into_iter().chain(std::iter::once(fallback)) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) {
            return Stdio::from(file);
        }
    }
    Stdio::null()
}

pub fn find_backend_root() -> Option<(PathBuf, PathBuf)> {
    // 1. Inno Setup portable bundled layout: <exe_dir>\backend\python\python[w].exe + app.py
    if let Ok(exe) = env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let bundled = exe_dir.join("backend");
            let bundled_app = bundled.join("app.py");
            if bundled_app.exists() {
                let py = bundled.join("python").join("python.exe");
                if py.exists() {
                    return Some((bundled, py));
                }
                let pyw = bundled.join("python").join("pythonw.exe");
                if pyw.exists() {
                    return Some((bundled, pyw));
                }
            }
        }
    }

    // 2. Development / venv fallbacks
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
        .ok_or_else(|| "Could not find Rose Python backend (backend/python or .venv/app.py)".to_string())?;
    let child = Command::new(py)
        .arg("-u")
        .arg("app.py")
        .arg("--no-browser")
        .arg("--port")
        .arg(ROSE_PORT.to_string())
        .current_dir(&root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(open_backend_stderr_log())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to start backend: {e}"))?;
    if let Some(job) = backend_job_handle() {
        unsafe {
            let _ = AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE);
        }
    }
    Ok(child)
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

fn percent_encode_path_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(char::from_digit((b >> 4) as u32, 16).unwrap().to_ascii_uppercase());
            out.push(char::from_digit((b & 0x0f) as u32, 16).unwrap().to_ascii_uppercase());
        }
    }
    out
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let val = |b: u8| -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    for chunk in clean.chunks(4) {
        if chunk.len() < 2 {
            return Err("Invalid base64 screenshot data".to_string());
        }
        let a = val(chunk[0]).ok_or_else(|| "Invalid base64 screenshot data".to_string())?;
        let b = val(chunk[1]).ok_or_else(|| "Invalid base64 screenshot data".to_string())?;
        out.push((a << 2) | (b >> 4));
        if chunk.len() > 2 && chunk[2] != b'=' {
            let c = val(chunk[2]).ok_or_else(|| "Invalid base64 screenshot data".to_string())?;
            out.push((b << 4) | (c >> 2));
            if chunk.len() > 3 && chunk[3] != b'=' {
                let d = val(chunk[3]).ok_or_else(|| "Invalid base64 screenshot data".to_string())?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

pub fn delete_session(session_id: &str) -> Result<(), String> {
    let encoded = percent_encode_path_segment(session_id);
    agent()
        .delete(&format!("{BASE_URL}/api/sessions/{encoded}"))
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
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/cron/{id}/run"))
        .send_json(json!({}))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    if v.get("ok").and_then(Value::as_bool) == Some(false) {
        let reason = v
            .get("error")
            .or_else(|| v.get("reason"))
            .and_then(Value::as_str)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("Job run was refused");
        return Err(reason.to_string());
    }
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

pub fn capture_screenshot(workspace_root: &str) -> Result<String, String> {
    let v: Value = agent()
        .post(&format!("{BASE_URL}/api/screenshot"))
        .send_json(json!({}))
        .map_err(fmt_err)?
        .into_json()
        .map_err(|e| e.to_string())?;
    if v.get("ok").and_then(Value::as_bool) == Some(false) {
        let msg = v
            .get("error")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Screenshot capture failed");
        return Err(msg.to_string());
    }
    let raw_b64 = v
        .get("imageBase64")
        .and_then(Value::as_str)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Screenshot response was empty".to_string())?;
    let b64 = raw_b64
        .split_once(";base64,")
        .map(|(_, data)| data)
        .unwrap_or(raw_b64);
    let bytes = decode_base64(b64)?;
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("Failed to decode screenshot image: {e}"))?;

    let root = if workspace_root.trim().is_empty() {
        let home = env::var("USERPROFILE").unwrap_or_default();
        PathBuf::from(home).join("Desktop").join("Rose_AI_Workspace")
    } else {
        PathBuf::from(workspace_root.trim())
    };
    let out_dir = root.join("05_Tasks_And_Files");
    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Failed to create screenshot folder: {e}"))?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let out_path = out_dir.join(format!("screenshot_{ts}.png"));
    img.save_with_format(&out_path, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to save screenshot PNG: {e}"))?;
    Ok(format!("Screenshot saved: {}", out_path.display()))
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

pub fn test_microphone(device: &str) -> Result<String, String> {
    let data: Value = agent().post(&format!("{BASE_URL}/api/audio/test"))
        .send_json(json!({ "inputDevice": device }))
        .map_err(fmt_err)?.into_json().map_err(|e| e.to_string())?;
    let peak = data.get("peakLevel").and_then(Value::as_f64)
        .ok_or("Stop the live voice session before testing the microphone.")?;
    if peak < 0.005 {
        return Err("No sound detected. Speak during the test or choose another microphone.".into());
    }
    let label = data.get("activeInput").and_then(Value::as_str).unwrap_or("Microphone");
    Ok(format!("{label} · peak {:.0}%", peak * 100.0))
}
