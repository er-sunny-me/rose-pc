use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Snapshot {
    pub state: String,
    pub status: String,
    pub muted: bool,
    pub live_connected: bool,
    pub wake_available: bool,
    pub wake_armed: bool,
    pub pc_wake_active: bool,
    pub last_wake_event: Option<WakeEvent>,
    pub workspace_root: String,
    pub available_voices: Vec<String>,
    pub language_modes: Vec<String>,
    pub discovered_models: Vec<String>,
    pub discovered_inception_models: Vec<String>,
    pub settings: Value,
    pub audio_devices: AudioDevices,
    pub telemetry: Telemetry,
    pub extension_bridge: ExtensionBridge,
    pub logs: Vec<LogEntry>,
    pub commands: Vec<CommandEntry>,
    pub tasks: Vec<TaskRun>,
    pub memories: Vec<MemoryItem>,
    pub cron_jobs: Vec<CronJobItem>,
    pub multi_agent: MultiAgentOverview,
    pub mcp_servers: McpOverview,
    pub vault_entries: Vec<VaultMeta>,
    pub text_session: TextSessionInfo,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct WakeEvent {
    pub seq: u64,
    pub word: String,
    pub score: f32,
    pub ts: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Telemetry {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    #[serde(rename = "ramUsedGB")]
    pub ram_used_gb: f32,
    #[serde(rename = "ramTotalGB")]
    pub ram_total_gb: f32,
    pub battery_percent: Option<f32>,
    pub power_plugged: Option<bool>,
    pub screen_width: u32,
    pub screen_height: u32,
    pub active_window: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExtensionBridge {
    pub connected: bool,
    pub version: String,
    pub controlled_count: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LogEntry {
    pub id: i64,
    pub ts: String,
    pub who: String,
    pub text: String,
    pub kind: String,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CommandEntry {
    pub id: i64,
    pub ts: String,
    pub at_ms: Option<f64>,
    pub source: String,
    pub tool: String,
    pub command: String,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TaskRun {
    pub id: i64,
    pub title: String,
    pub started_at: f64,
    pub state: String,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MemoryItem {
    pub id: i64,
    pub category: String,
    pub content: String,
    pub tags: String,
    pub importance: i64,
    pub created_at: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CronJobItem {
    pub id: i64,
    pub title: String,
    pub instruction: String,
    pub schedule_type: String,
    pub schedule_value: String,
    pub enabled: i64,
    pub auto_execute: i64,
    pub next_run_at: f64,
    #[serde(rename = "nextRunFormatted")]
    pub next_run_formatted: String,
    #[serde(rename = "lastOutcome")]
    pub last_outcome: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MultiAgentOverview {
    pub runs: Vec<MultiAgentRun>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MultiAgentRun {
    pub run_id: String,
    pub objective: String,
    pub mode: String,
    pub status: String,
    pub created_at: f64,
    pub updated_at: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct McpOverview {
    pub servers: Vec<Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct VaultMeta {
    pub id: i64,
    pub label: String,
    pub domain: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextSessionInfo {
    pub session_id: String,
    pub messages: usize,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionsOverview {
    pub ok: bool,
    pub active_session_id: String,
    pub sessions: Vec<SessionInfo>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SessionInfo {
    pub session_id: String,
    pub label: Option<String>,
    pub created_at: Option<f64>,
    pub updated_at: Option<f64>,
    pub messages: usize,
}

impl SessionInfo {
    pub fn display_title(&self) -> String {
        if let Some(l) = &self.label {
            let trimmed = l.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        if self.session_id == "main" {
            "Main chat".to_string()
        } else {
            let short: String = self.session_id.chars().take(10).collect();
            format!("Chat · {short}")
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SkillsOverview {
    pub ok: bool,
    pub skills: Vec<SkillInfo>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub source: String,
    pub eligible: bool,
    pub ineligible_reason: Option<String>,
    pub version: Option<String>,
    pub usage: SkillUsage,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct SkillUsage {
    pub activations: u32,
    pub successes: u32,
    pub failures: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpdateInfo {
    pub ok: bool,
    pub current_commit: String,
    pub subject: String,
    pub update_available: bool,
    pub behind_by: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TextProviderStatus {
    pub id: String,
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub default_model: String,
    pub has_key: bool,
    pub env_key: String,
    pub key_hint: String,
    pub key_url: String,
    pub free_limit: String,
    pub suggested_models: Vec<String>,
    pub format: String,
    pub account_id: String,
    pub ready: bool,
    pub missing: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CliProviderInfo {
    pub installed: bool,
    pub cli_path: Option<String>,
    pub configured_model: String,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CodexCliInfo {
    pub installed: bool,
    pub cli_path: Option<String>,
    pub auth_found: bool,
    pub default_model: String,
    pub configured_model: String,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ApiKeyProviderInfo {
    pub has_key: bool,
    pub configured_model: String,
    pub models: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProviderModelsStatus {
    pub ok: bool,
    pub judge_model: String,
    pub non_voice_provider: String,
    pub voice_provider: String,
    pub text_providers: Vec<TextProviderStatus>,
    #[serde(rename = "opencode_cli")]
    pub opencode_cli: CliProviderInfo,
    #[serde(rename = "codex_cli")]
    pub codex_cli: CodexCliInfo,
    pub openrouter: ApiKeyProviderInfo,
    pub opencode: ApiKeyProviderInfo,
    pub openai: ApiKeyProviderInfo,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProviderTestResult {
    pub ok: bool,
    pub provider: String,
    pub label: String,
    pub model: String,
    pub latency_ms: u64,
    pub reply: String,
    pub error: String,
}

pub const SAVED_KEY_MASK: &str = "••••••••";

#[derive(Debug, Clone, Default)]
pub struct ModelSettingsDraft {
    baseline: Value,
    pub initialized: bool,
    pub dirty: bool,
    pub api_key: String,
    pub model_id: String,
    pub voice_name: String,
    pub language_mode: String,
    pub voice_provider: String,
    pub openai_api_key: String,
    pub openai_realtime_model: String,
    pub openai_realtime_voice: String,
    pub non_voice_provider: String,
    pub inception_api_key: String,
    pub inception_model_id: String,
    pub mercury_reasoning_effort: String,
    pub gemini_text_model: String,
    pub nvidia_api_key: String,
    pub nvidia_model: String,
    pub openrouter_api_key: String,
    pub openrouter_model: String,
    pub cloudflare_api_key: String,
    pub cloudflare_account_id: String,
    pub cloudflare_model: String,
    pub zai_api_key: String,
    pub zai_model: String,
    pub custom_provider_format: String,
    pub custom_provider_base_url: String,
    pub custom_provider_api_key: String,
    pub custom_provider_model: String,
    pub opencode_api_key: String,
    pub opencode_model: String,
    pub opencode_cli_model: String,
    pub codex_cli_model: String,
    pub openai_model: String,
    pub judge_model: String,
    pub coding_model: String,
    pub research_model: String,
    pub review_model: String,
}

impl ModelSettingsDraft {
    fn get_str(v: &Value, key: &str, default: &str) -> String {
        v.get(key)
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(default)
            .to_string()
    }

    fn get_raw(v: &Value, key: &str) -> String {
        v.get(key)
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn sync_from(&mut self, s: &Value) {
        self.api_key = Self::get_raw(s, "api_key");
        self.model_id = Self::get_str(s, "model_id", "gemini-4-live");
        self.voice_name = Self::get_str(s, "voice_name", "Aoede");
        self.language_mode = Self::get_str(s, "language_mode", "Auto (Match User)");
        self.voice_provider = Self::get_str(s, "voice_provider", "gemini_live");
        self.openai_api_key = Self::get_raw(s, "openai_api_key");
        self.openai_realtime_model = Self::get_str(s, "openai_realtime_model", "gpt-realtime-2.1");
        self.openai_realtime_voice = Self::get_str(s, "openai_realtime_voice", "alloy");
        let raw_prov = Self::get_str(s, "non_voice_provider", "mercury");
        self.non_voice_provider = match raw_prov.as_str() {
            "gemini_flash" => "gemini".to_string(),
            "openai" => "mercury".to_string(),
            other => other.to_string(),
        };
        self.inception_api_key = Self::get_raw(s, "inception_api_key");
        self.inception_model_id = Self::get_str(s, "inception_model_id", "mercury-3");
        self.mercury_reasoning_effort = Self::get_str(s, "mercury_reasoning_effort", "high");
        self.gemini_text_model = Self::get_str(s, "gemini_text_model", "gemini-2.5-flash");
        self.nvidia_api_key = Self::get_raw(s, "nvidia_api_key");
        self.nvidia_model = Self::get_str(s, "nvidia_model", "z-ai/glm-5.3-flash");
        self.openrouter_api_key = Self::get_raw(s, "openrouter_api_key");
        self.openrouter_model = Self::get_str(s, "openrouter_model", "deepseek/deepseek-chat-v3-0324:free");
        self.cloudflare_api_key = Self::get_raw(s, "cloudflare_api_key");
        self.cloudflare_account_id = Self::get_raw(s, "cloudflare_account_id");
        self.cloudflare_model = Self::get_str(s, "cloudflare_model", "@cf/meta/llama-3.1-8b-instruct");
        self.zai_api_key = Self::get_raw(s, "zai_api_key");
        self.zai_model = Self::get_str(s, "zai_model", "glm-4.7-flash");
        self.custom_provider_format = Self::get_str(s, "custom_provider_format", "openai");
        self.custom_provider_base_url = Self::get_raw(s, "custom_provider_base_url");
        self.custom_provider_api_key = Self::get_raw(s, "custom_provider_api_key");
        self.custom_provider_model = Self::get_raw(s, "custom_provider_model");
        self.opencode_api_key = Self::get_raw(s, "opencode_api_key");
        self.opencode_model = Self::get_str(s, "opencode_model", "gpt-5-codex");
        self.opencode_cli_model = Self::get_raw(s, "opencode_cli_model");
        self.codex_cli_model = Self::get_raw(s, "codex_cli_model");
        self.openai_model = Self::get_str(s, "openai_model", "gpt-5-mini");
        self.judge_model = Self::get_str(s, "judge_model", "auto");
        self.coding_model = Self::get_str(s, "coding_model", "auto");
        self.research_model = Self::get_str(s, "research_model", "auto");
        self.review_model = Self::get_str(s, "review_model", "auto");
        self.initialized = true;
        self.dirty = false;
        self.baseline = self.form_values();
    }

    pub fn to_patch(&self) -> Value {
        let mut changes = self.form_values();
        if let Some(fields) = changes.as_object_mut() {
            fields.retain(|key, value| self.baseline.get(key) != Some(value));
        }
        changes
    }

    pub fn acknowledge(&mut self, saved: &Value) {
        if let (Some(base), Some(fields)) = (self.baseline.as_object_mut(), saved.as_object()) {
            base.extend(fields.clone());
        }
        self.dirty = self.to_patch() != serde_json::json!({});
    }

    fn form_values(&self) -> Value {
        let mut map = serde_json::Map::new();
        let insert_str = |m: &mut serde_json::Map<String, Value>, k: &str, v: &str| {
            m.insert(k.to_string(), Value::String(v.trim().to_string()));
        };
        let insert_secret = |m: &mut serde_json::Map<String, Value>, k: &str, v: &str| {
            let trimmed = v.trim();
            if trimmed != SAVED_KEY_MASK {
                m.insert(k.to_string(), Value::String(trimmed.to_string()));
            }
        };
        insert_secret(&mut map, "api_key", &self.api_key);
        insert_str(&mut map, "model_id", &self.model_id);
        insert_str(&mut map, "voice_name", &self.voice_name);
        insert_str(&mut map, "language_mode", &self.language_mode);
        insert_str(&mut map, "voice_provider", &self.voice_provider);
        insert_secret(&mut map, "openai_api_key", &self.openai_api_key);
        insert_str(&mut map, "openai_realtime_model", &self.openai_realtime_model);
        insert_str(&mut map, "openai_realtime_voice", &self.openai_realtime_voice);
        insert_str(&mut map, "non_voice_provider", &self.non_voice_provider);
        insert_secret(&mut map, "inception_api_key", &self.inception_api_key);
        insert_str(&mut map, "inception_model_id", &self.inception_model_id);
        insert_str(&mut map, "mercury_reasoning_effort", &self.mercury_reasoning_effort);
        insert_str(&mut map, "gemini_text_model", &self.gemini_text_model);
        insert_secret(&mut map, "nvidia_api_key", &self.nvidia_api_key);
        insert_str(&mut map, "nvidia_model", &self.nvidia_model);
        insert_secret(&mut map, "openrouter_api_key", &self.openrouter_api_key);
        insert_str(&mut map, "openrouter_model", &self.openrouter_model);
        insert_secret(&mut map, "cloudflare_api_key", &self.cloudflare_api_key);
        insert_str(&mut map, "cloudflare_account_id", &self.cloudflare_account_id);
        insert_str(&mut map, "cloudflare_model", &self.cloudflare_model);
        insert_secret(&mut map, "zai_api_key", &self.zai_api_key);
        insert_str(&mut map, "zai_model", &self.zai_model);
        insert_str(&mut map, "custom_provider_format", &self.custom_provider_format);
        insert_str(&mut map, "custom_provider_base_url", &self.custom_provider_base_url);
        insert_secret(&mut map, "custom_provider_api_key", &self.custom_provider_api_key);
        insert_str(&mut map, "custom_provider_model", &self.custom_provider_model);
        insert_secret(&mut map, "opencode_api_key", &self.opencode_api_key);
        insert_str(&mut map, "opencode_model", &self.opencode_model);
        insert_str(&mut map, "opencode_cli_model", &self.opencode_cli_model);
        insert_str(&mut map, "codex_cli_model", &self.codex_cli_model);
        insert_str(&mut map, "openai_model", &self.openai_model);
        insert_str(&mut map, "judge_model", &self.judge_model);
        insert_str(&mut map, "coding_model", &self.coding_model);
        insert_str(&mut map, "research_model", &self.research_model);
        insert_str(&mut map, "review_model", &self.review_model);
        Value::Object(map)
    }

    pub fn active_text_model(&self) -> &str {
        match self.non_voice_provider.as_str() {
            "gemini" => &self.gemini_text_model,
            "nvidia" => &self.nvidia_model,
            "openrouter" => &self.openrouter_model,
            "cloudflare" => &self.cloudflare_model,
            "zai" => &self.zai_model,
            "custom" => &self.custom_provider_model,
            "opencode_cli" => &self.opencode_cli_model,
            "codex_cli" => &self.codex_cli_model,
            "opencode" => &self.opencode_model,
            _ => &self.inception_model_id,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NewCronPayload {
    pub title: String,
    pub instruction: String,
    #[serde(rename = "scheduleType")]
    pub schedule_type: String,
    #[serde(rename = "scheduleValue")]
    pub schedule_value: String,
    #[serde(rename = "autoExecute")]
    pub auto_execute: bool,
}

pub fn normalize_epoch_sec(ts: f64) -> f64 {
    if ts > 1e11 { ts / 1000.0 } else { ts }
}

pub fn relative_time(epoch_ts: f64) -> String {
    let epoch_sec = normalize_epoch_sec(epoch_ts);
    if epoch_sec <= 0.0 {
        return String::new();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(epoch_sec);
    let diff = (now - epoch_sec).max(0.0);
    if diff < 90.0 {
        "just now".to_string()
    } else if diff < 3600.0 {
        format!("{}m ago", ((diff / 60.0).round() as u64).max(1))
    } else if diff < 86400.0 {
        format!("{}h ago", (diff / 3600.0).round() as u64)
    } else {
        format!("{}d ago", (diff / 86400.0).round() as u64)
    }
}

impl Snapshot {
    pub fn voice_active(&self) -> bool {
        self.live_connected || self.state == "connecting"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_one_field_preserves_other_panels_and_later_typing() {
        let mut draft = ModelSettingsDraft::default();
        draft.sync_from(&serde_json::json!({"api_key": SAVED_KEY_MASK, "voice_name": "Aoede"}));
        assert_eq!(draft.to_patch(), serde_json::json!({}));
        draft.voice_name = "Kore".into();
        let sent = draft.to_patch();
        assert_eq!(sent, serde_json::json!({"voice_name": "Kore"}));
        draft.model_id = "new-model".into();
        draft.acknowledge(&sent);
        assert!(draft.dirty);
        assert_eq!(draft.to_patch(), serde_json::json!({"model_id": "new-model"}));
        draft.acknowledge(&draft.to_patch());
        assert!(!draft.dirty);
    }

    #[test]
    fn text_activity_is_not_a_live_microphone() {
        let mut snapshot = Snapshot { state: "acting".into(), ..Default::default() };
        assert!(!snapshot.voice_active());
        snapshot.live_connected = true;
        assert!(snapshot.voice_active());
        snapshot.live_connected = false;
        snapshot.state = "connecting".into();
        assert!(snapshot.voice_active());
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AudioDevices {
    pub inputs: Vec<AudioDevice>,
    pub outputs: Vec<AudioDevice>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AudioDevice {
    pub label: String,
}
