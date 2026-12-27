use std::collections::{HashMap, HashSet, VecDeque};
use std::process::Child;
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use egui::{
    Align, Color32, ColorImage, CornerRadius, FontId, Layout, RichText, Sense, Stroke,
    TextureHandle, TextureOptions, Vec2, ViewportCommand,
};

use crate::api;
use crate::icons::{self, Icon};
use crate::models::{
    ModelSettingsDraft, NewCronPayload, ProviderModelsStatus, ProviderTestResult, SessionInfo,
    SkillInfo, Snapshot, UpdateInfo,
};
use crate::theme::{apply_egui_theme, ThemeId};
use crate::views;

const LOGO_PNG: &[u8] = include_bytes!("../icons/icon-256.png");

const WINDOW_MODES: [(f32, f32); 3] = [
    (1240.0, 780.0), // Desktop (photo dashboard)
    (860.0, 780.0),  // Tablet
    (410.0, 780.0),  // Android phone
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Chat,
    Agents,
    Automations,
    Skills,
    Memory,
    Tools,
    Voice,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "Dashboard",
            Page::Chat => "Chat",
            Page::Agents => "Agents & tasks",
            Page::Automations => "Automations",
            Page::Skills => "Skills",
            Page::Memory => "Memory",
            Page::Tools => "Tools & MCP",
            Page::Voice => "Voice settings",
            Page::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    RefreshAll,
    SendChat(String),
    NewSession,
    SwitchSession(String),
    DeleteSession(String),
    ToggleVoice(bool),
    ToggleMute,
    TestMicrophone(String),
    SetAlwaysWake(bool),
    SetModel(String),
    SetApproval(String),
    SaveModelSettings(serde_json::Value),
    PatchSettings { patch: serde_json::Value, toast: String },
    RefreshProviders(bool),
    FetchProviderModels { provider: String, payload: serde_json::Value },
    TestProvider { provider: String, payload: serde_json::Value },
    CaptureScreenshot(String),
    RunMultiAgent { objective: String, mode: String },
    CancelMultiAgent(String),
    ClearCommands,
    AddMemory(String),
    DeleteMemory(i64),
    ToggleCron(i64, bool),
    RunCron(i64),
    DeleteCron(i64),
    AddCron(NewCronPayload),
    RefreshSkills,
}

enum BgMsg {
    Snapshot(Snapshot),
    Sessions { active: String, list: Vec<SessionInfo> },
    Skills(Vec<SkillInfo>),
    Update(UpdateInfo),
    ProviderStatus(ProviderModelsStatus),
    SettingsSaved(serde_json::Value),
    ProviderModelsFetched { provider: String, models: Vec<String>, error: Option<String> },
    ProviderTestDone { provider: String, result: ProviderTestResult },
    ModelFetchDone,
    Online(bool),
    VoiceFailed,
    MicTestFinished,
    ChatFailed(String),
    Toast { text: String, is_err: bool },
}

pub struct RoseApp {
    pub theme: ThemeId,
    pub page: Page,
    pub sidebar_open: bool,
    pub online: bool,
    pub snapshot: Snapshot,
    pub sessions: Vec<SessionInfo>,
    pub active_session_id: String,
    pub skills: Vec<SkillInfo>,
    pub update_info: UpdateInfo,
    pub provider_status: ProviderModelsStatus,
    pub model_draft: ModelSettingsDraft,
    pub provider_test_busy: Option<String>,
    pub provider_test_results: HashMap<String, ProviderTestResult>,
    pub model_fetch_busy: Option<String>,
    pub model_fetch_busy_set: HashSet<String>,
    pub model_fetch_errors: HashMap<String, String>,
    pub fetched_models: HashMap<String, Vec<String>>,
    pub model_auto_fetch_pending: HashMap<String, (Instant, String, serde_json::Value)>,
    pub model_auto_fetch_inflight: HashMap<String, String>,
    pub model_auto_fetch_done: HashMap<String, String>,
    pub model_picker_open: Option<String>,
    pub model_picker_search: String,
    pub model_picker_just_opened: bool,
    pub show_api_keys: bool,
    pub extra_live_models: Vec<String>,
    pub extra_inception_models: Vec<String>,
    pub extra_openrouter_models: Vec<String>,

    pub draft: String,
    pub new_agent_objective: String,
    pub new_agent_mode: String,
    pub new_cron_title: String,
    pub new_cron_schedule: String,
    pub new_cron_instruction: String,
    pub new_memory_text: String,
    pub memory_filter: String,

    pub search_open: bool,
    pub search_just_opened: bool,
    pub search_query: String,
    pub theme_popup_open: bool,
    pub theme_popup_just_opened: bool,
    pub pinned: bool,
    pub mode_idx: usize,
    pub voice_pending: Option<(bool, Instant)>,
    pub orb_energy: f32,
    pub last_seen_wake_seq: u64,
    pub wake_initialized: bool,

    toasts: VecDeque<(String, bool, Instant)>,
    logo_tex: Option<TextureHandle>,
    tx_action: SyncSender<Action>,
    queue_full: std::cell::Cell<bool>,
    stopping: Arc<AtomicBool>,
    compact: bool,
    pub settings_tab: usize,
    pub testing_mic: bool,
    rx_bg: Receiver<BgMsg>,
    spawned_backend: Arc<Mutex<Option<Child>>>,
    dwm_synced_theme: Option<ThemeId>,
}

impl RoseApp {
    pub fn new(cc: &eframe::CreationContext<'_>, spawned_backend: Arc<Mutex<Option<Child>>>) -> Self {
        let theme = ThemeId::Dark;
        apply_egui_theme(&cc.egui_ctx, theme);

        // Load native Windows Segoe UI font for crisp modern typography
        if let Ok(font_bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "segoe_ui".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(font_bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoe_ui".to_owned());
            cc.egui_ctx.set_fonts(fonts);
        }

        // Load exact glowing Rose orb logo as GPU texture
        let logo_tex = image::load_from_memory(LOGO_PNG).ok().map(|img| {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            cc.egui_ctx.load_texture("rose_orb_logo", color_img, TextureOptions::LINEAR)
        });

        let (tx_action, rx_action) = mpsc::sync_channel::<Action>(32);
        let (tx_bg, rx_bg) = mpsc::sync_channel::<BgMsg>(12);
        let ctx_bg = cc.egui_ctx.clone();
        let backend_slot = Arc::clone(&spawned_backend);
        // Backpressure keeps snapshots bounded when the window is minimized.
        let stopping = Arc::new(AtomicBool::new(false));
        let cancelled = stopping.clone();

        // Background worker: auto-start backend if down, poll live state, handle actions
        thread::spawn(move || {
            if !api::check_health(350) {
                let _ = tx_bg.send(BgMsg::Toast {
                    text: "Starting Rose backend…".to_string(),
                    is_err: false,
                });
                ctx_bg.request_repaint();
                let Ok(mut slot) = backend_slot.lock() else { return };
                if cancelled.load(Ordering::Acquire) { return; }
                match api::spawn_backend() {
                    Ok(child) => {
                        *slot = Some(child);
                    }
                    Err(err) => {
                        let _ = tx_bg.send(BgMsg::Toast {
                            text: err,
                            is_err: true,
                        });
                        ctx_bg.request_repaint();
                    }
                }
                drop(slot);
                let deadline = Instant::now() + Duration::from_secs(35);
                while Instant::now() < deadline {
                    if cancelled.load(Ordering::Acquire) { return; }
                    if api::check_health(350) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(350));
                }
            }

            let fetch_all = |tx: &SyncSender<BgMsg>, ctx: &egui::Context| {
                match api::get_snapshot() {
                    Ok(snap) => {
                        let _ = tx.send(BgMsg::Online(true));
                        let _ = tx.send(BgMsg::Snapshot(snap));
                    }
                    Err(_) => {
                        let _ = tx.send(BgMsg::Online(false));
                    }
                }
                ctx.request_repaint();
                if let Ok(ov) = api::get_sessions() {
                    let _ = tx.send(BgMsg::Sessions {
                        active: ov.active_session_id,
                        list: ov.sessions,
                    });
                }
                if let Ok(sk) = api::get_skills() {
                    let _ = tx.send(BgMsg::Skills(sk.skills));
                }
                if let Ok(up) = api::get_update() {
                    let _ = tx.send(BgMsg::Update(up));
                }
                if let Ok(ps) = api::get_provider_models(false) {
                    let _ = tx.send(BgMsg::ProviderStatus(ps));
                }
                ctx.request_repaint();
            };

            fetch_all(&tx_bg, &ctx_bg);
            let mut last_poll = Instant::now();
            let mut last_slow = Instant::now();

            while !cancelled.load(Ordering::Acquire) {
                // Drain pending user actions
                while let Ok(action) = rx_action.try_recv() {
                    if cancelled.load(Ordering::Acquire) { return; }
                    let refresh_sessions = matches!(&action, Action::NewSession | Action::SwitchSession(_)
                        | Action::DeleteSession(_) | Action::SendChat(_));
                    let is_refresh_all = matches!(&action, Action::RefreshAll);
                    let voice_request = matches!(&action, Action::ToggleVoice(_));

                    // Execute slow network/audio actions on a detached thread so voice/chat/mute NEVER block!
                    match action {
                        Action::TestMicrophone(device) => {
                            let tx = tx_bg.clone();
                            let ctx = ctx_bg.clone();
                            thread::spawn(move || {
                                let res = api::test_microphone(&device);
                                let _ = tx.send(BgMsg::MicTestFinished);
                                match res {
                                    Ok(msg) => {
                                        let _ = tx.send(BgMsg::Toast { text: msg, is_err: false });
                                    }
                                    Err(err) => {
                                        let _ = tx.send(BgMsg::Toast { text: err, is_err: true });
                                    }
                                }
                                ctx.request_repaint();
                            });
                            continue;
                        }
                        Action::RefreshProviders(force) => {
                            let tx = tx_bg.clone();
                            let ctx = ctx_bg.clone();
                            thread::spawn(move || {
                                let res = api::get_provider_models(force);
                                let _ = tx.send(BgMsg::ModelFetchDone);
                                match res {
                                    Ok(ps) => {
                                        let _ = tx.send(BgMsg::ProviderStatus(ps));
                                        let _ = tx.send(BgMsg::Toast {
                                            text: "Providers & CLI models refreshed".to_string(),
                                            is_err: false,
                                        });
                                    }
                                    Err(err) => {
                                        let _ = tx.send(BgMsg::Toast { text: err, is_err: true });
                                    }
                                }
                                ctx.request_repaint();
                            });
                            continue;
                        }
                        Action::FetchProviderModels { provider, payload } => {
                            let tx = tx_bg.clone();
                            let ctx = ctx_bg.clone();
                            thread::spawn(move || {
                                match api::fetch_provider_models(payload) {
                                    Ok(models) => {
                                        let _ = tx.send(BgMsg::ProviderModelsFetched {
                                            provider,
                                            models,
                                            error: None,
                                        });
                                    }
                                    Err(err) => {
                                        let _ = tx.send(BgMsg::ProviderModelsFetched {
                                            provider,
                                            models: Vec::new(),
                                            error: Some(err),
                                        });
                                    }
                                }
                                ctx.request_repaint();
                            });
                            continue;
                        }
                        Action::TestProvider { provider, payload } => {
                            let tx = tx_bg.clone();
                            let ctx = ctx_bg.clone();
                            thread::spawn(move || {
                                match api::test_provider(payload) {
                                    Ok(result) => {
                                        let ok = result.ok;
                                        let msg = if ok {
                                            format!("{} connected ({}ms)", result.label, result.latency_ms)
                                        } else {
                                            result.error.clone()
                                        };
                                        let _ = tx.send(BgMsg::ProviderTestDone { provider, result });
                                        let _ = tx.send(BgMsg::Toast { text: msg, is_err: !ok });
                                    }
                                    Err(err) => {
                                        let _ = tx.send(BgMsg::ProviderTestDone {
                                            provider,
                                            result: ProviderTestResult {
                                                ok: false,
                                                error: err.clone(),
                                                ..Default::default()
                                            },
                                        });
                                        let _ = tx.send(BgMsg::Toast { text: err, is_err: true });
                                    }
                                }
                                ctx.request_repaint();
                            });
                            continue;
                        }
                        _ => {}
                    }

                    let res = match action {
                        Action::RefreshAll => {
                            fetch_all(&tx_bg, &ctx_bg);
                            last_poll = Instant::now();
                            last_slow = Instant::now();
                            Ok(None)
                        }
                        Action::SendChat(text) => match api::send_chat(&text) {
                            Ok(()) => Ok(None),
                            Err(err) => {
                                let _ = tx_bg.send(BgMsg::ChatFailed(text));
                                Err(err)
                            }
                        },
                        Action::NewSession => api::new_session().map(|_| Some("Started new chat".to_string())),
                        Action::SwitchSession(id) => api::switch_session(&id).map(|_| None),
                        Action::DeleteSession(id) => api::delete_session(&id).map(|_| Some("Chat deleted".to_string())),
                        // Starting the API call doesn't mean a live connection exists.
                        // Only the server snapshot can confirm voice state.
                        Action::ToggleVoice(true) => api::stop_voice().map(|_| None),
                        Action::ToggleVoice(false) => api::start_voice().map(|_| None),
                        Action::ToggleMute => api::toggle_mute().map(|muted| {
                            Some(if muted { "Mic muted".to_string() } else { "Mic unmuted".to_string() })
                        }),
                        Action::SetAlwaysWake(on) => {
                            let s_res = api::patch_settings(serde_json::json!({
                                "wake_word_enabled": on,
                                "local_mic_input": on,
                            }));
                            match s_res {
                                Ok(()) => api::set_wake_armed(on).map(|_| {
                                    Some(if on {
                                        "Wake ON — listening for Hey Rose / Hey Jarvis".to_string()
                                    } else {
                                        "Wake OFF — mic paused".to_string()
                                    })
                                }),
                                Err(e) => Err(e),
                            }
                        }
                        Action::SetModel(m) => {
                            api::patch_settings(serde_json::json!({ "model_id": m }))
                                .map(|_| Some("Model updated".to_string()))
                        }
                        Action::SetApproval(lvl) => {
                            api::patch_settings(serde_json::json!({ "approval_level": lvl }))
                                .map(|_| Some("Approval level saved".to_string()))
                        }
                        Action::SaveModelSettings(patch) => {
                            let res = api::patch_settings(patch.clone());
                            if res.is_ok() {
                                let _ = tx_bg.send(BgMsg::SettingsSaved(patch));
                                ctx_bg.request_repaint();
                                if let Ok(ps) = api::get_provider_models(false) {
                                    let _ = tx_bg.send(BgMsg::ProviderStatus(ps));
                                }
                            }
                            res.map(|_| Some("Model settings saved".to_string()))
                        }
                        Action::PatchSettings { patch, toast } => {
                            let res = api::patch_settings(patch);
                            if res.is_ok() {
                                if let Ok(ps) = api::get_provider_models(false) {
                                    let _ = tx_bg.send(BgMsg::ProviderStatus(ps));
                                }
                            }
                            res.map(|_| Some(toast))
                        }
                        Action::CaptureScreenshot(ws_root) => {
                            api::capture_screenshot(&ws_root).map(Some)
                        }
                        Action::RunMultiAgent { objective, mode } => {
                            api::run_multi_agent(&objective, &mode).map(|_| Some("Multi-agent run started".to_string()))
                        }
                        Action::CancelMultiAgent(id) => api::cancel_multi_agent(&id).map(|_| Some("Run cancelled".to_string())),
                        Action::ClearCommands => api::clear_commands().map(|_| Some("Command log cleared".to_string())),
                        Action::AddMemory(txt) => api::add_memory(&txt, "note").map(|_| Some("Memory saved".to_string())),
                        Action::DeleteMemory(id) => api::delete_memory(id).map(|_| Some("Memory deleted".to_string())),
                        Action::ToggleCron(id, en) => api::toggle_cron(id, en).map(|_| None),
                        Action::RunCron(id) => api::run_cron(id).map(|_| Some("Job queued".to_string())),
                        Action::DeleteCron(id) => api::delete_cron(id).map(|_| Some("Job deleted".to_string())),
                        Action::AddCron(payload) => api::add_cron(&payload).map(|_| Some("Automation created".to_string())),
                        Action::RefreshSkills => api::refresh_skills().map(|sk| {
                            let _ = tx_bg.send(BgMsg::Skills(sk.skills));
                            Some("Skills refreshed".to_string())
                        }),
                        Action::TestMicrophone(_)
                        | Action::RefreshProviders(_)
                        | Action::FetchProviderModels { .. }
                        | Action::TestProvider { .. } => unreachable!(),
                    };
                    if voice_request && res.is_err() {
                        let _ = tx_bg.send(BgMsg::VoiceFailed);
                    }
                    match res {
                        Ok(Some(msg)) => {
                            let _ = tx_bg.send(BgMsg::Toast { text: msg, is_err: false });
                        }
                        Err(err) => {
                            let _ = tx_bg.send(BgMsg::Toast { text: err, is_err: true });
                        }
                        Ok(None) => {}
                    }
                    ctx_bg.request_repaint();
                    if !is_refresh_all {
                        if let Ok(snap) = api::get_snapshot() {
                            let _ = tx_bg.send(BgMsg::Online(true));
                            let _ = tx_bg.send(BgMsg::Snapshot(snap));
                            last_poll = Instant::now();
                        } else {
                            let _ = tx_bg.send(BgMsg::Online(false));
                        }
                    }
                    if refresh_sessions {
                        if let Ok(ov) = api::get_sessions() {
                            let _ = tx_bg.send(BgMsg::Sessions {
                                active: ov.active_session_id,
                                list: ov.sessions,
                            });
                            last_slow = Instant::now();
                        }
                    }
                    ctx_bg.request_repaint();
                }

                // Periodic live telemetry / chat / task poll (non-overlapping)
                if last_poll.elapsed() >= Duration::from_millis(3500) {
                    last_poll = Instant::now();
                    match api::get_snapshot() {
                        Ok(snap) => {
                            let _ = tx_bg.send(BgMsg::Online(true));
                            let _ = tx_bg.send(BgMsg::Snapshot(snap));
                        }
                        Err(_) => {
                            let _ = tx_bg.send(BgMsg::Online(false));
                        }
                    }
                    ctx_bg.request_repaint();
                }

                // Slower session poll
                if last_slow.elapsed() >= Duration::from_secs(10) {
                    last_slow = Instant::now();
                    if let Ok(ov) = api::get_sessions() {
                        let _ = tx_bg.send(BgMsg::Sessions {
                            active: ov.active_session_id,
                            list: ov.sessions,
                        });
                    }
                    ctx_bg.request_repaint();
                }

                thread::sleep(Duration::from_millis(90));
            }
        });

        Self::with_channels(theme, logo_tex, tx_action, rx_bg, stopping, spawned_backend)
    }

    fn with_channels(
        theme: ThemeId,
        logo_tex: Option<TextureHandle>,
        tx_action: SyncSender<Action>,
        rx_bg: Receiver<BgMsg>,
        stopping: Arc<AtomicBool>,
        spawned_backend: Arc<Mutex<Option<Child>>>,
    ) -> Self {
        let initial_page = match std::env::var("ROSE_START_PAGE").as_deref() {
            Ok("chat") => Page::Chat,
            Ok("agents") => Page::Agents,
            Ok("automations") => Page::Automations,
            Ok("skills") => Page::Skills,
            Ok("memory") => Page::Memory,
            Ok("tools") => Page::Tools,
            Ok("voice") => Page::Voice,
            Ok("settings") => Page::Settings,
            _ => Page::Dashboard,
        };

        Self {
            theme,
            page: initial_page,
            sidebar_open: true,
            online: false,
            snapshot: Snapshot::default(),
            sessions: Vec::new(),
            active_session_id: "main".to_string(),
            skills: Vec::new(),
            update_info: UpdateInfo::default(),
            provider_status: ProviderModelsStatus::default(),
            model_draft: ModelSettingsDraft::default(),
            provider_test_busy: None,
            provider_test_results: HashMap::new(),
            model_fetch_busy: None,
            model_fetch_busy_set: HashSet::new(),
            model_fetch_errors: HashMap::new(),
            fetched_models: HashMap::new(),
            model_auto_fetch_pending: HashMap::new(),
            model_auto_fetch_inflight: HashMap::new(),
            model_auto_fetch_done: HashMap::new(),
            model_picker_open: None,
            model_picker_search: String::new(),
            model_picker_just_opened: false,
            show_api_keys: false,
            extra_live_models: Vec::new(),
            extra_inception_models: Vec::new(),
            extra_openrouter_models: Vec::new(),
            draft: String::new(),
            new_agent_objective: String::new(),
            new_agent_mode: "auto".to_string(),
            new_cron_title: String::new(),
            new_cron_schedule: "30m".to_string(),
            new_cron_instruction: String::new(),
            new_memory_text: String::new(),
            memory_filter: String::new(),
            search_open: false,
            search_just_opened: false,
            search_query: String::new(),
            theme_popup_open: false,
            theme_popup_just_opened: false,
            pinned: false,
            mode_idx: 0,
            voice_pending: None,
            orb_energy: 0.0,
            last_seen_wake_seq: 0,
            wake_initialized: false,
            toasts: VecDeque::new(),
            logo_tex,
            tx_action,
            queue_full: std::cell::Cell::new(false),
            stopping,
            compact: false,
            settings_tab: 0,
            testing_mic: false,
            rx_bg,
            spawned_backend,
            dwm_synced_theme: None,
        }
    }

    pub fn is_voice_active(&self) -> bool {
        self.snapshot.voice_active()
    }

    pub fn request_toggle_voice(&mut self) {
        if !self.online || self.voice_pending.is_some() {
            return;
        }
        let currently_active = self.is_voice_active();
        self.voice_pending = Some((!currently_active, Instant::now()));
        self.send_action(Action::ToggleVoice(currently_active));
    }

    fn push_toast(&mut self, text: String, is_err: bool) {
        let ttl = if is_err { Duration::from_secs(6) } else { Duration::from_secs(3) };
        let exp = Instant::now() + ttl;
        if let Some(existing) = self.toasts.iter_mut().find(|(t, e, _)| t == &text && *e == is_err) {
            existing.2 = exp;
            return;
        }
        // Keep unread error toasts visible: evict oldest info toast first if full.
        if self.toasts.len() >= 4 {
            if let Some(pos) = self.toasts.iter().position(|(_, e, _)| !*e) {
                self.toasts.remove(pos);
            } else {
                self.toasts.pop_front();
            }
        }
        self.toasts.push_back((text, is_err, exp));
    }

    pub fn submit_chat(&mut self) {
        let text = self.draft.trim();
        if text.is_empty() { return; }
        if !self.online {
            self.push_toast("Waiting for the local server. Draft kept.".into(), true);
        } else if self.tx_action.try_send(Action::SendChat(text.into())).is_ok() {
            self.draft.clear();
            self.page = Page::Chat;
        } else {
            self.queue_full.set(true);
        }
    }

    pub fn send_action(&self, action: Action) {
        if let Action::SaveModelSettings(patch) = &action {
            if !self.online || !self.model_draft.initialized || patch == &serde_json::json!({}) { return; }
        }
        if self.tx_action.try_send(action).is_err() {
            self.queue_full.set(true);
        }
    }

    pub fn set_theme(&mut self, ctx: &egui::Context, next: ThemeId) {
        self.theme = next;
        apply_egui_theme(ctx, next);
        self.dwm_synced_theme = None; // triggers Windows titlebar update
    }

    pub fn set_window_mode(&mut self, ctx: &egui::Context, idx: usize) {
        self.mode_idx = idx % WINDOW_MODES.len();
        let (w, h) = WINDOW_MODES[self.mode_idx];
        ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::new(w, h)));
        self.sidebar_open = w >= 900.0;
    }

    pub fn toggle_pin(&mut self, ctx: &egui::Context) {
        self.pinned = !self.pinned;
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if self.pinned {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        }));
    }

    pub fn open_workspace(&self) {
        let path = if self.snapshot.workspace_root.is_empty() {
            let home = std::env::var("USERPROFILE").unwrap_or_default();
            format!("{home}\\Desktop\\Rose_AI_Workspace")
        } else {
            self.snapshot.workspace_root.clone()
        };
        let _ = open::that(path);
    }

    fn drain_bg(&mut self) {
        while let Ok(msg) = self.rx_bg.try_recv() {
            match msg {
                BgMsg::Snapshot(s) => {
                    // Auto-focus window & announce when a NEW wake word fires!
                    if let Some(ev) = &s.last_wake_event {
                        if !self.wake_initialized {
                            self.last_seen_wake_seq = ev.seq;
                        } else if ev.seq > self.last_seen_wake_seq {
                            self.last_seen_wake_seq = ev.seq;
                            let phrase = if ev.word.is_empty() {
                                "Hey Rose".to_string()
                            } else {
                                ev.word.clone()
                            };
                            self.push_toast(format!("Wake detected: {phrase}"), false);
                            self.orb_energy = 0.85;
                            crate::bring_to_front();
                        }
                    }
                    self.wake_initialized = true;
                    if !self.model_draft.initialized || !self.model_draft.dirty {
                        self.model_draft.sync_from(&s.settings);
                    }
                    self.snapshot = s;
                    if let Some((target_on, _)) = self.voice_pending {
                        let actual = self.is_voice_active();
                        if actual == target_on {
                            self.voice_pending = None;
                        }
                    }
                }
                BgMsg::MicTestFinished => self.testing_mic = false,
                BgMsg::VoiceFailed => self.voice_pending = None,
                BgMsg::ChatFailed(text) => {
                    if self.draft.is_empty() {
                        self.draft = text;
                    } else {
                        self.draft = format!("{text}\n{}", self.draft);
                    }
                }
                BgMsg::Sessions { active, list } => {
                    self.active_session_id = active;
                    self.sessions = list;
                }
                BgMsg::Skills(list) => self.skills = list,
                BgMsg::Update(up) => self.update_info = up,
                BgMsg::ProviderStatus(ps) => self.provider_status = ps,
                BgMsg::SettingsSaved(saved) => {
                    // Keep edits typed after Save while the network was busy.
                    self.model_draft.acknowledge(&saved);
                    self.show_api_keys = false;
                }
                BgMsg::ProviderModelsFetched { provider, models, error } => {
                    self.model_fetch_busy_set.remove(&provider);
                    let inflight_sig = self.model_auto_fetch_inflight.remove(&provider);
                    if let Some(err) = error {
                        self.model_fetch_errors.insert(provider, err);
                    } else {
                        if let Some(sig) = inflight_sig {
                            self.model_auto_fetch_done.insert(provider.clone(), sig);
                        }
                        self.model_fetch_errors.remove(&provider);
                        match provider.as_str() {
                            "live" => self.extra_live_models = models.clone(),
                            "mercury" => self.extra_inception_models = models.clone(),
                            "openrouter" => self.extra_openrouter_models = models.clone(),
                            _ => {}
                        }
                        self.fetched_models.insert(provider, models);
                    }
                }
                BgMsg::ProviderTestDone { provider, result } => {
                    if self.provider_test_busy.as_deref() == Some(provider.as_str()) {
                        self.provider_test_busy = None;
                    }
                    self.provider_test_results.insert(provider, result);
                }
                BgMsg::ModelFetchDone => {
                    self.model_fetch_busy = None;
                }
                BgMsg::Online(ok) => self.online = ok,
                BgMsg::Toast { text, is_err } => {
                    self.push_toast(text, is_err);
                }
            }
        }
        if self.queue_full.replace(false) {
            self.testing_mic = false;
            self.voice_pending = None;
            self.model_fetch_busy_set.clear();
            self.model_auto_fetch_inflight.clear();
            self.model_fetch_busy = None;
            self.provider_test_busy = None;
            self.push_toast("Rose is busy. Try that action again.".into(), true);
        }
        if let Some((_, started)) = self.voice_pending {
            if started.elapsed() >= Duration::from_secs(20) {
                self.voice_pending = None;
            }
        }
        let now = Instant::now();
        self.toasts.retain(|(_, _, exp)| now < *exp);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (ctrl_k, alt_n, cycle_sz, pin, f5, esc) = ctx.input(|i| {
            (
                i.modifiers.ctrl && i.key_pressed(egui::Key::K),
                i.modifiers.alt && i.key_pressed(egui::Key::N),
                i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::M),
                i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.key_pressed(egui::Key::F5) || (i.modifiers.ctrl && i.key_pressed(egui::Key::R)),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if ctrl_k {
            self.search_open = !self.search_open;
            self.search_just_opened = self.search_open;
            self.search_query.clear();
        }
        if alt_n {
            self.send_action(Action::NewSession);
            self.page = Page::Chat;
        }
        if cycle_sz {
            let next = (self.mode_idx + 1) % WINDOW_MODES.len();
            self.set_window_mode(ctx, next);
        }
        if pin {
            self.toggle_pin(ctx);
        }
        if f5 {
            self.send_action(Action::RefreshAll);
        }
        if esc {
            self.search_open = false;
            self.theme_popup_open = false;
            self.model_picker_open = None;
            self.model_picker_search.clear();
        }
    }

    pub fn schedule_model_auto_fetch(
        &mut self,
        provider: &str,
        signature: String,
        payload: serde_json::Value,
        delay: Duration,
    ) {
        if self.model_auto_fetch_done.get(provider) == Some(&signature) {
            return;
        }
        if self.model_auto_fetch_inflight.get(provider) == Some(&signature) {
            return;
        }
        if let Some((_, existing_sig, _)) = self.model_auto_fetch_pending.get(provider) {
            if existing_sig == &signature {
                return;
            }
        }
        self.model_auto_fetch_pending
            .insert(provider.to_string(), (Instant::now() + delay, signature, payload));
    }

    fn process_due_model_fetches(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let mut due: Vec<(String, String, serde_json::Value)> = Vec::new();
        let mut next_wait: Option<Duration> = None;
        for (prov, (when, sig, payload)) in &self.model_auto_fetch_pending {
            if now >= *when {
                due.push((prov.clone(), sig.clone(), payload.clone()));
            } else {
                let rem = when.saturating_duration_since(now);
                next_wait = Some(match next_wait {
                    Some(cur) => cur.min(rem),
                    None => rem,
                });
            }
        }
        for (prov, sig, payload) in due {
            self.model_auto_fetch_pending.remove(&prov);
            self.model_auto_fetch_inflight.insert(prov.clone(), sig);
            self.model_fetch_errors.remove(&prov);
            self.model_fetch_busy_set.insert(prov.clone());
            self.send_action(Action::FetchProviderModels { provider: prov, payload });
        }
        if let Some(wait) = next_wait {
            ctx.request_repaint_after(wait.min(Duration::from_millis(250)));
        }
    }

    fn draw_page(&mut self, ui: &mut egui::Ui) {
        match self.page {
            Page::Dashboard => views::dashboard::draw_dashboard(self, ui),
            Page::Chat => views::chat::draw_chat(self, ui),
            Page::Agents => views::panels::draw_agents(self, ui),
            Page::Automations => views::panels::draw_automations(self, ui),
            Page::Skills => views::panels::draw_skills(self, ui),
            Page::Memory => views::panels::draw_memory(self, ui),
            Page::Tools => views::panels::draw_tools(self, ui),
            Page::Voice => views::panels::draw_voice(self, ui),
            Page::Settings => views::panels::draw_settings(self, ui),
        }
    }

    fn draw_topbar(&mut self, ui: &mut egui::Ui) {
        let p = self.theme.palette();
        ui.horizontal(|ui| {
            if !self.sidebar_open {
                let (mr, mresp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                if mresp.hovered() {
                    ui.painter().rect_filled(mr, CornerRadius::same(7), p.hover);
                }
                icons::draw(ui.painter(), mr.shrink(5.0), Icon::Menu, p.text_secondary);
                if mresp.on_hover_text("Open menu").clicked() {
                    self.sidebar_open = true;
                }
            }
            if !self.compact {
                if ui
                .add(
                    egui::Label::new(
                        RichText::new("Workspace")
                            .font(FontId::proportional(13.5))
                            .color(p.text_muted),
                    )
                    .sense(Sense::click()),
                )
                .clicked()
            {
                self.page = Page::Dashboard;
            }
            let (cr, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            icons::draw(ui.painter(), cr, Icon::ChevronRight, p.text_muted);
            }
            ui.label(
                RichText::new(self.page.title())
                    .font(FontId::proportional(13.5))
                    .strong()
                    .color(p.text_primary),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Vector Palette / Theme button
                let (pr, presp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                if self.theme_popup_open || presp.hovered() {
                    ui.painter().rect_filled(
                        pr,
                        CornerRadius::same(8),
                        if self.theme_popup_open { p.rose_tint } else { p.hover },
                    );
                }
                icons::draw(
                    ui.painter(),
                    pr.shrink(6.0),
                    Icon::Palette,
                    if self.theme_popup_open { p.rose } else { p.text_secondary },
                );
                if presp.on_hover_text("Change theme").clicked() {
                    self.theme_popup_open = !self.theme_popup_open;
                    self.theme_popup_just_opened = self.theme_popup_open;
                }

                ui.add_space(4.0);

                // Vector Folder button
                let (fr, fresp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                if fresp.hovered() {
                    ui.painter().rect_filled(fr, CornerRadius::same(8), p.hover);
                }
                icons::draw(ui.painter(), fr.shrink(6.0), Icon::Folder, p.text_secondary);
                if fresp.on_hover_text("Open Rose workspace folder").clicked() {
                    self.open_workspace();
                }

                ui.add_space(8.0);

                // Search bar button (Ctrl K)
                if ui.available_width() > 210.0 {
                    let (sr, sresp) = ui.allocate_exact_size(Vec2::new(206.0, 31.0), Sense::click());
                    ui.painter().rect(
                        sr,
                        CornerRadius::same(9),
                        if sresp.hovered() { p.hover } else { p.bg_surface },
                        Stroke::new(1.0_f32, p.border),
                        egui::StrokeKind::Inside,
                    );
                    let sir = egui::Rect::from_center_size(egui::pos2(sr.left() + 16.0, sr.center().y), Vec2::splat(15.0));
                    icons::draw(ui.painter(), sir, Icon::Search, p.text_muted);
                    ui.painter().text(
                        egui::pos2(sr.left() + 31.0, sr.center().y),
                        egui::Align2::LEFT_CENTER,
                        "Search",
                        FontId::proportional(12.5),
                        p.text_muted,
                    );
                    let kr = egui::Rect::from_center_size(egui::pos2(sr.right() - 26.0, sr.center().y), Vec2::new(38.0, 19.0));
                    ui.painter().rect(
                        kr,
                        CornerRadius::same(5),
                        p.bg_elevated,
                        Stroke::new(1.0_f32, p.border),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().text(
                        kr.center(),
                        egui::Align2::CENTER_CENTER,
                        "Ctrl K",
                        FontId::proportional(10.0),
                        p.text_muted,
                    );
                    if sresp.clicked() {
                        self.search_open = true;
                        self.search_just_opened = true;
                        self.search_query.clear();
                    }
                }
            });
        });
    }

    fn draw_theme_popup(&mut self, ctx: &egui::Context) {
        if !self.theme_popup_open {
            return;
        }
        let p = self.theme.palette();
        let win_resp = egui::Window::new("Themes")
            .title_bar(false)
            .resizable(false)
            .anchor(egui::Align2::RIGHT_TOP, Vec2::new(-16.0, 56.0))
            .frame(
                egui::Frame::new()
                    .fill(p.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.set_min_width(210.0);
                for t in ThemeId::ALL {
                    let sel = self.theme == t;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(if sel {
                                    format!("●  {}", t.label())
                                } else {
                                    format!("○  {}", t.label())
                                })
                                .color(if sel { p.rose } else { p.text_primary }),
                            )
                            .fill(if sel { p.rose_tint } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(196.0, 32.0)),
                        )
                        .clicked()
                    {
                        self.set_theme(ctx, t);
                        self.theme_popup_open = false;
                    }
                }
            });
        if self.theme_popup_just_opened {
            self.theme_popup_just_opened = false;
        } else if let Some(inner) = win_resp {
            let clicked_outside = ctx.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .map(|pos| !inner.response.rect.contains(pos))
                        .unwrap_or(false)
            });
            if clicked_outside {
                self.theme_popup_open = false;
            }
        }
    }

    fn draw_search_modal(&mut self, ctx: &egui::Context) {
        if !self.search_open {
            return;
        }
        let p = self.theme.palette();
        let mut enter_action: Option<Box<dyn FnOnce(&mut RoseApp)>> = None;
        let win_resp = egui::Window::new("Quick Search")
            .title_bar(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 90.0))
            .frame(
                egui::Frame::new()
                    .fill(p.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.set_width(420.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("Jump to page, chat, or skill…")
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(14.5)),
                );
                if self.search_just_opened {
                    resp.request_focus();
                }
                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                let q = self.search_query.trim().to_lowercase();
                let pages = [
                    Page::Dashboard,
                    Page::Chat,
                    Page::Agents,
                    Page::Automations,
                    Page::Skills,
                    Page::Memory,
                    Page::Tools,
                    Page::Voice,
                    Page::Settings,
                ];
                let mut any_match = false;
                for pg in pages {
                    if q.is_empty() || pg.title().to_lowercase().contains(&q) {
                        any_match = true;
                        if enter_action.is_none() {
                            enter_action = Some(Box::new(move |app: &mut RoseApp| {
                                app.page = pg;
                                app.search_open = false;
                            }));
                        }
                        if ui
                            .selectable_label(self.page == pg, pg.title())
                            .clicked()
                        {
                            self.page = pg;
                            self.search_open = false;
                        }
                    }
                }
                for s in self.sessions.clone() {
                    let t = s.display_title();
                    if !q.is_empty() && t.to_lowercase().contains(&q) {
                        any_match = true;
                        let sid = s.session_id.clone();
                        if enter_action.is_none() {
                            let sid_enter = sid.clone();
                            enter_action = Some(Box::new(move |app: &mut RoseApp| {
                                app.send_action(Action::SwitchSession(sid_enter));
                                app.page = Page::Chat;
                                app.search_open = false;
                            }));
                        }
                        if ui.selectable_label(false, format!("Chat · {t}")).clicked() {
                            self.send_action(Action::SwitchSession(sid));
                            self.page = Page::Chat;
                            self.search_open = false;
                        }
                    }
                }
                if !q.is_empty() {
                    let matching_skills: Vec<String> = self
                        .skills
                        .iter()
                        .filter(|sk| {
                            sk.name.to_lowercase().contains(&q)
                                || sk.description.to_lowercase().contains(&q)
                        })
                        .take(8)
                        .map(|sk| sk.name.clone())
                        .collect();
                    for name in matching_skills {
                        any_match = true;
                        if enter_action.is_none() {
                            enter_action = Some(Box::new(|app: &mut RoseApp| {
                                app.page = Page::Skills;
                                app.search_open = false;
                            }));
                        }
                        if ui.selectable_label(false, format!("Skill · {name}")).clicked() {
                            self.page = Page::Skills;
                            self.search_open = false;
                        }
                    }
                }
                if !any_match {
                    ui.label(
                        RichText::new("No matching pages, chats, or skills.")
                            .font(FontId::proportional(12.2))
                            .color(p.text_muted),
                    );
                }
                if enter_pressed {
                    if let Some(act) = enter_action.take() {
                        act(self);
                    }
                }
            });
        if self.search_just_opened {
            self.search_just_opened = false;
        } else if self.search_open {
            if let Some(inner) = win_resp {
                let clicked_outside = ctx.input(|i| {
                    i.pointer.any_pressed()
                        && i.pointer
                            .interact_pos()
                            .map(|pos| !inner.response.rect.contains(pos))
                            .unwrap_or(false)
                });
                if clicked_outside {
                    self.search_open = false;
                }
            }
        }
    }
}

impl eframe::App for RoseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_bg();
        if self.page != Page::Settings {
            self.show_api_keys = false;
            self.model_picker_open = None;
        }
        self.process_due_model_fetches(ctx);
        self.handle_shortcuts(ctx);

        if self.dwm_synced_theme != Some(self.theme) {
            self.dwm_synced_theme = Some(self.theme);
            crate::sync_native_titlebar(self.theme);
        }

        let compact = ctx.screen_rect().width() < 900.0;
        if compact != self.compact {
            self.sidebar_open = !compact;
            self.compact = compact;
        }

        // Smooth dt-based exponential orb energy ramp for silky voice start/stop transition
        let orb_on = self.voice_pending.map(|(t, _)| t).unwrap_or(self.is_voice_active());
        let target_energy = if orb_on {
            0.58 + 0.32 * (ctx.input(|i| i.time) * 3.8).sin() as f32
        } else {
            0.0
        };
        let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.2);
        let alpha = 1.0 - (-8.0 * dt).exp();
        self.orb_energy += (target_energy - self.orb_energy) * alpha;
        if !orb_on && self.orb_energy < 0.005 {
            self.orb_energy = 0.0;
        }

        let p = self.theme.palette();

        // At small widths the menu occupies its own view, never a sliver
        // beside an overflowing composer.
        let menu_only = self.compact && self.sidebar_open;
        let current_page = self.page;
        if self.sidebar_open {
            egui::SidePanel::left("rose_sidebar")
                .exact_width(248.0)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.bg_sidebar)
                        .stroke(Stroke::new(1.0_f32, p.border))
                        .inner_margin(egui::Margin::symmetric(14, 10)),
                )
                .show(ctx, |ui| {
                    let logo = self.logo_tex.clone();
                    egui::ScrollArea::vertical().id_salt("nav_scroll").show(ui, |ui| {
                        views::sidebar::draw_sidebar(self, ui, logo.as_ref());
                    });
                });
        }

        if menu_only {
            if self.page != current_page || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.sidebar_open = false;
            }
            egui::CentralPanel::default().show(ctx, |ui| {
                let response = ui.allocate_rect(ui.max_rect(), Sense::click());
                if response.clicked() { self.sidebar_open = false; }
            });
            return;
        }

        // Top workspace header bar
        egui::TopBottomPanel::top("rose_topbar")
            .exact_height(56.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_root)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .inner_margin(egui::Margin::symmetric(if compact { 12 } else { 24 }, 12)),
            )
            .show(ctx, |ui| {
                self.draw_topbar(ui);
            });

        // Main page canvas
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_root)
                    .inner_margin(egui::Margin::symmetric(if compact { 12 } else { 28 }, 16)),
            )
            .show(ctx, |ui| self.draw_page(ui));

        self.draw_theme_popup(ctx);
        self.draw_search_modal(ctx);

        // Stacked toast popups (preserves unread error toasts)
        if !self.toasts.is_empty() {
            let now = Instant::now();
            if let Some(next_exp) = self.toasts.iter().map(|(_, _, e)| *e).min() {
                ctx.request_repaint_after(next_exp.saturating_duration_since(now));
            }
            let items: Vec<(usize, String, bool)> = self
                .toasts
                .iter()
                .enumerate()
                .map(|(i, (t, e, _))| (i, t.clone(), *e))
                .collect();
            let mut dismiss: Option<usize> = None;
            egui::Area::new(egui::Id::new("rose_toasts"))
                .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -20.0))
                .show(ctx, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        for (idx, text, is_err) in items {
                            let tc = if is_err { p.bad } else { p.good };
                            let resp = egui::Frame::new()
                                .fill(p.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, tc))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(14, 9))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(text).color(p.text_primary),
                                            )
                                            .wrap(),
                                        );
                                        if ui
                                            .small_button(RichText::new("×").color(p.text_muted))
                                            .clicked()
                                        {
                                            dismiss = Some(idx);
                                        }
                                    });
                                });
                            if resp.response.clicked() {
                                dismiss = Some(idx);
                            }
                        }
                    });
                });
            if let Some(idx) = dismiss {
                self.toasts.remove(idx);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.stopping.store(true, Ordering::Release);
        if let Ok(mut guard) = self.spawned_backend.lock() {
            if let Some(mut child) = guard.take() {
                if !matches!(child.try_wait(), Ok(None)) { return; }
                let pid = child.id();
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new("taskkill")
                    .args(["/F", "/T", "/PID", &pid.to_string()])
                    .creation_flags(0x0800_0000)
                    .status();
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (RoseApp, SyncSender<BgMsg>, Receiver<Action>) {
        let (tx, requests) = mpsc::sync_channel(1);
        let (messages, rx) = mpsc::sync_channel(12);
        let mut app = RoseApp::with_channels(ThemeId::Dark, None, tx, rx,
            Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        messages.send(BgMsg::Online(true)).unwrap();
        messages.send(BgMsg::Snapshot(Snapshot::default())).unwrap();
        app.drain_bg();
        (app, messages, requests)
    }

    #[test]
    fn native_pages_render_at_compact_and_desktop_sizes() {
        let (mut app, _messages, _requests) = fixture();
        let ctx = egui::Context::default();
        apply_egui_theme(&ctx, app.theme);
        for width in [356.0, 560.0, 920.0] {
            for page in [Page::Dashboard, Page::Chat, Page::Voice, Page::Agents,
                         Page::Automations, Page::Memory, Page::Tools, Page::Skills, Page::Settings] {
                app.page = page;
                let tabs = if page == Page::Settings { 5 } else { 1 };
                for tab in 0..tabs {
                    app.settings_tab = tab;
                    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 540.0));
                    let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                    let output = ctx.run(input, |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| app.draw_page(ui));
                    });
                    assert!(!output.shapes.is_empty(), "{} at {width}", page.title());
                }
            }
        }
    }

    #[test]
    fn busy_or_offline_keeps_the_chat_draft() {
        let (mut app, _messages, requests) = fixture();
        app.draft = "first".into();
        app.submit_chat();
        assert!(app.draft.is_empty());
        app.draft = "second".into();
        app.submit_chat();
        assert_eq!(app.draft, "second");
        assert!(matches!(requests.try_recv(), Ok(Action::SendChat(s)) if s == "first"));
        app.online = false;
        app.submit_chat();
        assert_eq!(app.draft, "second");
        assert!(requests.try_recv().is_err());
    }

    #[test]
    fn repeated_voice_clicks_wait_for_confirmation() {
        let (mut app, messages, requests) = fixture();
        app.request_toggle_voice();
        app.request_toggle_voice();
        assert!(matches!(requests.try_recv(), Ok(Action::ToggleVoice(false))));
        assert!(requests.try_recv().is_err());
        assert!(!app.is_voice_active());
        messages.send(BgMsg::VoiceFailed).unwrap();
        app.drain_bg();
        assert!(app.voice_pending.is_none());
    }
}
