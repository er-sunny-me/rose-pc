use egui::{
    Align, CornerRadius, CursorIcon, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};

use crate::app::{Action, Page, RoseApp};
use crate::icons::{self, Icon};
use crate::models::{relative_time, NewCronPayload, SAVED_KEY_MASK};
use crate::theme::{Palette, ThemeId};
use crate::views::{
    card_frame, danger_btn, empty_state, ghost_btn, page_header, primary_btn, section_label,
    status_badge, styled_input, styled_secret_input, voice_pill_button,
};

pub fn draw_agents(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    page_header(
        ui,
        &p,
        Icon::Tasks,
        "Agents & tasks",
        "Spawn parallel multi-agent DAG runs and monitor task execution",
    );
    ui.add_space(16.0);

    // Spawn card matching Dashboard composer
    card_frame(&p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_label(ui, &p, "Launch new multi-agent run");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let te_w = (ui.available_width() - 255.0).max(160.0);
            styled_input(
                ui,
                &p,
                &mut app.new_agent_objective,
                "Describe a coding, research, or automation objective…",
                te_w,
            );
            ui.add_space(6.0);
            egui::ComboBox::from_id_salt("agent_mode_combo")
                .selected_text(RichText::new(&app.new_agent_mode).color(p.text_secondary))
                .width(120.0)
                .show_ui(ui, |ui| {
                    for m in ["auto", "multi_agent", "multi_task", "multi_model", "single"] {
                        ui.selectable_value(&mut app.new_agent_mode, m.to_string(), m);
                    }
                });
            ui.add_space(6.0);
            if primary_btn(ui, &p, "Run task", 92.0, 34.0).clicked()
                && !app.new_agent_objective.trim().is_empty()
            {
                let obj = app.new_agent_objective.trim().to_string();
                let mode = app.new_agent_mode.clone();
                app.new_agent_objective.clear();
                app.send_action(Action::RunMultiAgent { objective: obj, mode });
            }
        });
    });

    ui.add_space(16.0);
    egui::ScrollArea::vertical().id_salt("agents_scroll").show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_label(ui, &p, "Multi-agent runs");
        ui.add_space(8.0);
        let runs = app.snapshot.multi_agent.runs.clone();
        if runs.is_empty() {
            empty_state(
                ui,
                &p,
                Icon::Sparkle,
                "No multi-agent runs yet",
                "Launch a coding, research, or review run above to see live progress here.",
            );
        }
        for run in runs {
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&run.objective)
                            .font(FontId::proportional(14.0))
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let st = run.status.to_lowercase();
                        let (col, bg) = if st.contains("done") || st.contains("pass") {
                            (p.good, p.good_tint)
                        } else if st.contains("run") {
                            (p.rose, p.rose_tint)
                        } else if st.contains("fail") {
                            (p.bad, p.bad_tint)
                        } else {
                            (p.text_secondary, p.hover)
                        };
                        status_badge(ui, &run.status, col, bg);
                        if st.contains("run") {
                            ui.add_space(6.0);
                            if danger_btn(ui, &p, "Cancel", 26.0).clicked() {
                                app.send_action(Action::CancelMultiAgent(run.run_id.clone()));
                            }
                        }
                    });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("Mode: {} · ID: {}", run.mode, run.run_id))
                        .font(FontId::proportional(11.6))
                        .color(p.text_muted),
                );
            });
            ui.add_space(8.0);
        }

        ui.add_space(14.0);
        section_label(ui, &p, "Recent tasks");
        ui.add_space(8.0);
        let tasks = app.snapshot.tasks.clone();
        if tasks.is_empty() {
            empty_state(ui, &p, Icon::Tasks, "No recent tasks", "Tasks executed by Rose will appear here.");
        }
        for t in tasks.iter().take(25) {
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::draw(ui.painter(), ir, Icon::Tasks, p.text_muted);
                    let short: String = if t.title.chars().count() > 68 {
                        format!("{}…", t.title.chars().take(67).collect::<String>())
                    } else {
                        t.title.clone()
                    };
                    ui.label(
                        RichText::new(short)
                            .font(FontId::proportional(13.5))
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (lbl, col, bg) = match t.state.as_str() {
                            "answered" => ("Completed", p.good, p.good_tint),
                            "running" => ("Running", p.rose, p.rose_tint),
                            "interrupted" => ("Interrupted", p.warn, p.warn_tint),
                            "failed" => ("Failed", p.bad, p.bad_tint),
                            "cancelled" => ("Cancelled", p.text_muted, p.hover),
                            other => (other, p.text_secondary, p.hover),
                        };
                        status_badge(ui, lbl, col, bg);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(relative_time(t.started_at))
                                .font(FontId::proportional(11.0))
                                .color(p.text_muted),
                        );
                    });
                });
                if !t.summary.is_empty() {
                    ui.add_space(5.0);
                    let sum: String = if t.summary.chars().count() > 160 {
                        format!("{}…", t.summary.chars().take(159).collect::<String>())
                    } else {
                        t.summary.clone()
                    };
                    ui.label(
                        RichText::new(sum)
                            .font(FontId::proportional(12.2))
                            .color(p.text_secondary),
                    );
                }
            });
            ui.add_space(8.0);
        }
    });
}

pub fn draw_automations(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    page_header(
        ui,
        &p,
        Icon::Clock,
        "Automations",
        "Schedule recurring reminders, checks, and autonomous background tasks",
    );
    ui.add_space(16.0);

    card_frame(&p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_label(ui, &p, "Create new schedule");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            styled_input(ui, &p, &mut app.new_cron_title, "Title (e.g. Morning check)", 200.0);
            ui.add_space(6.0);
            styled_input(ui, &p, &mut app.new_cron_schedule, "30m or 09:00", 130.0);
            ui.add_space(6.0);
            let instr_w = (ui.available_width() - 108.0).max(160.0);
            styled_input(ui, &p, &mut app.new_cron_instruction, "Instruction for Rose…", instr_w);
            ui.add_space(6.0);
            if primary_btn(ui, &p, "+ Add", 84.0, 34.0).clicked()
                && !app.new_cron_title.trim().is_empty()
                && !app.new_cron_instruction.trim().is_empty()
            {
                let payload = NewCronPayload {
                    title: app.new_cron_title.trim().to_string(),
                    instruction: app.new_cron_instruction.trim().to_string(),
                    schedule_type: if app.new_cron_schedule.contains(':') {
                        "daily".to_string()
                    } else {
                        "interval".to_string()
                    },
                    schedule_value: app.new_cron_schedule.trim().to_string(),
                    auto_execute: true,
                };
                app.new_cron_title.clear();
                app.new_cron_instruction.clear();
                app.send_action(Action::AddCron(payload));
            }
        });
    });

    ui.add_space(16.0);
    egui::ScrollArea::vertical().id_salt("cron_scroll").show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_label(ui, &p, "Scheduled jobs");
        ui.add_space(8.0);
        let jobs = app.snapshot.cron_jobs.clone();
        if jobs.is_empty() {
            empty_state(
                ui,
                &p,
                Icon::Clock,
                "No scheduled jobs yet",
                "Create a daily time (e.g. 09:00) or interval (e.g. 30m) automation above.",
            );
        }
        for job in jobs {
            let en = job.enabled != 0;
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::draw(ui.painter(), ir, Icon::Clock, if en { p.rose } else { p.text_muted });
                    ui.label(
                        RichText::new(&job.title)
                            .font(FontId::proportional(14.5))
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if danger_btn(ui, &p, "Delete", 28.0).clicked() {
                            app.send_action(Action::DeleteCron(job.id));
                        }
                        ui.add_space(6.0);
                        if primary_btn(ui, &p, "Run now", 76.0, 28.0).clicked() {
                            app.send_action(Action::RunCron(job.id));
                        }
                        ui.add_space(6.0);
                        if ghost_btn(ui, &p, if en { "Pause" } else { "Enable" }, 28.0).clicked() {
                            app.send_action(Action::ToggleCron(job.id, !en));
                        }
                        ui.add_space(6.0);
                        status_badge(
                            ui,
                            if en { "Active" } else { "Paused" },
                            if en { p.good } else { p.text_muted },
                            if en { p.good_tint } else { p.hover },
                        );
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new(&job.instruction).color(p.text_secondary));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!(
                        "{} · {} · Next: {}",
                        job.schedule_type, job.schedule_value, job.next_run_formatted
                    ))
                    .font(FontId::proportional(11.6))
                    .color(p.text_muted),
                );
            });
            ui.add_space(8.0);
        }
    });
}

pub fn draw_skills(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    ui.horizontal(|ui| {
        page_header(
            ui,
            &p,
            Icon::Sparkle,
            "Skills",
            "Installed playbooks and capabilities Rose automatically uses",
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ghost_btn(ui, &p, "Refresh skills", 34.0).clicked() {
                app.send_action(Action::RefreshSkills);
            }
        });
    });
    ui.add_space(16.0);

    let skills = app.skills.clone();
    if skills.is_empty() {
        empty_state(ui, &p, Icon::Sparkle, "No skills loaded", "Click Refresh skills to rescan SKILL.md playbooks.");
        return;
    }

    egui::ScrollArea::vertical().id_salt("skills_scroll").show(ui, |ui| {
        let avail_w = ui.available_width();
        let cols = if avail_w >= 820.0 { 2 } else { 1 };
        let gap = 12.0;
        let card_w = if cols == 2 { (avail_w - gap) * 0.5 } else { avail_w };

        for chunk in skills.chunks(cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for s in chunk {
                    ui.allocate_ui_with_layout(
                        Vec2::new(card_w, 128.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            card_frame(&p).show(ui, |ui| {
                                let iw = (card_w - 38.0).max(160.0);
                                ui.set_width(iw);
                                ui.set_min_height(92.0);
                                ui.horizontal(|ui| {
                                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                                    ui.painter().rect_filled(ir, CornerRadius::same(8), p.rose_tint);
                                    icons::draw(ui.painter(), ir.shrink(7.0), Icon::Sparkle, p.rose);
                                    ui.label(
                                        RichText::new(&s.name)
                                            .font(FontId::proportional(14.0))
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        status_badge(
                                            ui,
                                            if s.eligible { "Ready" } else { "Unavailable" },
                                            if s.eligible { p.good } else { p.warn },
                                            if s.eligible { p.good_tint } else { p.warn_tint },
                                        );
                                    });
                                });
                                ui.add_space(6.0);
                                let desc: String = if s.description.chars().count() > 110 {
                                    format!("{}…", s.description.chars().take(109).collect::<String>())
                                } else {
                                    s.description.clone()
                                };
                                ui.label(
                                    RichText::new(desc)
                                        .font(FontId::proportional(12.2))
                                        .color(p.text_secondary),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!("{} · {} uses", s.source, s.usage.activations))
                                        .font(FontId::proportional(11.0))
                                        .color(p.text_muted),
                                );
                            });
                        },
                    );
                }
            });
            ui.add_space(gap);
        }
    });
}

pub fn draw_memory(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    page_header(
        ui,
        &p,
        Icon::Brain,
        "Memory",
        "Long-term vector notes, preferences, and facts Rose remembers",
    );
    ui.add_space(16.0);

    card_frame(&p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        section_label(ui, &p, "Add new memory");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let te_w = (ui.available_width() - 108.0).max(160.0);
            styled_input(
                ui,
                &p,
                &mut app.new_memory_text,
                "Save a preference, fact, or instruction to Rose's memory…",
                te_w,
            );
            ui.add_space(6.0);
            if primary_btn(ui, &p, "Save note", 92.0, 34.0).clicked()
                && !app.new_memory_text.trim().is_empty()
            {
                let txt = app.new_memory_text.trim().to_string();
                app.new_memory_text.clear();
                app.send_action(Action::AddMemory(txt));
            }
        });
    });

    ui.add_space(14.0);
    ui.horizontal(|ui| {
        section_label(ui, &p, "Saved memories");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            styled_input(ui, &p, &mut app.memory_filter, "Filter memories…", 240.0);
        });
    });
    ui.add_space(8.0);

    let filter = app.memory_filter.to_lowercase();
    let filtered: Vec<_> = app
        .snapshot
        .memories
        .iter()
        .filter(|m| {
            filter.is_empty()
                || m.content.to_lowercase().contains(&filter)
                || m.category.to_lowercase().contains(&filter)
        })
        .cloned()
        .collect();

    egui::ScrollArea::vertical().id_salt("mem_scroll").show(ui, |ui| {
        ui.set_width(ui.available_width());
        if filtered.is_empty() {
            empty_state(
                ui,
                &p,
                Icon::Brain,
                "No memories found",
                "Save a preference above or tell Rose \"remember that...\" in chat.",
            );
        }
        for m in filtered {
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    status_badge(ui, &m.category, p.rose, p.rose_tint);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if danger_btn(ui, &p, "Delete", 26.0).clicked() {
                            app.send_action(Action::DeleteMemory(m.id));
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(&m.content)
                        .font(FontId::proportional(13.5))
                        .color(p.text_primary),
                );
            });
            ui.add_space(8.0);
        }
    });
}

pub fn draw_tools(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    ui.horizontal(|ui| {
        page_header(
            ui,
            &p,
            Icon::Wrench,
            "Tools & MCP",
            "Live command execution stream, Chrome bridge, and MCP servers",
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ghost_btn(ui, &p, "Clear log", 34.0).clicked() {
                app.send_action(Action::ClearCommands);
            }
        });
    });
    ui.add_space(16.0);

    // Compact integration overview row
    let ext_ok = app.snapshot.extension_bridge.connected;
    card_frame(&p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (ir1, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            icons::draw(ui.painter(), ir1, Icon::Globe, if ext_ok { p.good } else { p.text_muted });
            ui.label(RichText::new("Chrome extension").strong());
            status_badge(
                ui,
                if ext_ok { "Connected" } else { "Offline" },
                if ext_ok { p.good } else { p.warn },
                if ext_ok { p.good_tint } else { p.warn_tint },
            );
            ui.add_space(24.0);
            let (ir2, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            icons::draw(ui.painter(), ir2, Icon::Wrench, p.text_muted);
            ui.label(
                RichText::new(format!("MCP servers: {}", app.snapshot.mcp_servers.servers.len()))
                    .color(p.text_secondary),
            );
            ui.add_space(24.0);
            ui.label(
                RichText::new(format!("Commands recorded: {}", app.snapshot.commands.len()))
                    .color(p.text_secondary),
            );
        });
    });

    ui.add_space(16.0);
    section_label(ui, &p, "Live command log");
    ui.add_space(8.0);
    egui::ScrollArea::vertical().id_salt("cmd_scroll").show(ui, |ui| {
        ui.set_width(ui.available_width());
        let cmds = app.snapshot.commands.clone();
        if cmds.is_empty() {
            empty_state(
                ui,
                &p,
                Icon::Wrench,
                "No commands recorded yet",
                "PowerShell, browser, and desktop actions executed by Rose will stream here.",
            );
        }
        for c in cmds.iter().rev().take(40) {
            card_frame(&p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    icons::draw(ui.painter(), ir, Icon::Wrench, p.rose);
                    ui.label(RichText::new(&c.tool).strong().color(p.text_primary));
                    ui.label(
                        RichText::new(&c.ts)
                            .font(FontId::proportional(11.0))
                            .color(p.text_muted),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (col, bg) = match c.status.as_str() {
                            "ok" => (p.good, p.good_tint),
                            "running" => (p.rose, p.rose_tint),
                            "failed" | "blocked" => (p.bad, p.bad_tint),
                            _ => (p.warn, p.warn_tint),
                        };
                        status_badge(ui, &c.status, col, bg);
                    });
                });
                if !c.command.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&c.command)
                            .monospace()
                            .size(11.8)
                            .color(p.text_secondary),
                    );
                }
                if !c.summary.is_empty() {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(&c.summary)
                            .font(FontId::proportional(12.2))
                            .color(p.text_muted),
                    );
                }
            });
            ui.add_space(8.0);
        }
    });
}

pub fn draw_voice(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    let live = app.is_voice_active();
    let pending = app.voice_pending.map(|(t, _)| t);

    let voice_provider = app
        .snapshot
        .settings
        .get("voice_provider")
        .and_then(|v| v.as_str())
        .unwrap_or("gemini_live");
    let voice_subtitle = if voice_provider == "openai_realtime" {
        "OpenAI Realtime (Testing) · PC mic & speaker session, wake word, and voice profile"
    } else {
        "Gemini Live · PC mic & speaker session, wake word, and voice persona"
    };
    let voice_title = if voice_provider == "openai_realtime" {
        "Voice settings · OpenAI Realtime"
    } else {
        "Voice settings · Gemini Live"
    };
    page_header(
        ui,
        &p,
        Icon::Voice,
        voice_title,
        voice_subtitle,
    );
    ui.add_space(16.0);

    egui::ScrollArea::vertical().id_salt("voice_scroll").show(ui, |ui| {
        let inner = (ui.available_width() - 40.0).max(220.0);
    card_frame(&p).show(ui, |ui| {
        ui.set_width(inner);
        section_label(ui, &p, "Live voice session");
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width(if inner < 600.0 { inner } else { inner - 260.0 });
                ui.label(
                    RichText::new("PC microphone and speakers")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(match pending {
                        Some(true) => "Opening microphone and connecting…",
                        Some(false) => "Stopping session cleanly…",
                        None if app.snapshot.state == "connecting" => "Connecting to voice…",
                        None if live && app.snapshot.muted => "Microphone muted",
                        None if live => "Session active — speak naturally to Rose",
                        None if !app.online => "Waiting for the local server",
                        None => "Ready — click Start voice to begin",
                    })
                    .font(FontId::proportional(12.2))
                    .color(p.text_muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if voice_pill_button(ui, &p, live, pending, 36.0).clicked() {
                    app.request_toggle_voice();
                }
                if live {
                    ui.add_space(8.0);
                    let muted = app.snapshot.muted;
                    if ghost_btn(ui, &p, if muted { "Unmute" } else { "Mute mic" }, 36.0).clicked() {
                        app.send_action(Action::ToggleMute);
                    }
                }
            });
        });
    });

    ui.add_space(12.0);
    card_frame(&p).show(ui, |ui| {
        ui.set_width(inner);
        section_label(ui, &p, "Audio devices");
        ui.add_space(8.0);
        let can_change = app.online && !live && pending.is_none() && !app.testing_mic;
        for (key, title, devices) in [
            ("input_device", "Microphone", &app.snapshot.audio_devices.inputs),
            ("output_device", "Speakers", &app.snapshot.audio_devices.outputs),
        ] {
            let current = app.snapshot.settings.get(key).and_then(|v| v.as_str())
                .filter(|v| !v.is_empty()).unwrap_or("auto");
            let mut selected = current;
            let display = if current == "auto" { "Automatic" }
                else if devices.iter().any(|d| d.label == current) { current }
                else { "Device unavailable · choose another" };
            ui.label(RichText::new(title).size(12.5).color(p.text_secondary));
            ui.add_enabled_ui(can_change, |ui| {
                egui::ComboBox::from_id_salt(key).width(inner).truncate()
                    .selected_text(display).show_ui(ui, |ui| {
                        ui.selectable_value(&mut selected, "auto", "Automatic");
                        for device in devices {
                            ui.selectable_value(&mut selected, device.label.as_str(), &device.label);
                        }
                    });
            });
            if selected != current {
                app.send_action(Action::PatchSettings {
                    patch: serde_json::json!({ (key): selected }),
                    toast: format!("{title} preference saved"),
                });
            }
            ui.add_space(6.0);
        }
        ui.horizontal_wrapped(|ui| {
            let testing = app.testing_mic;
            let test = ui.add_enabled(can_change && !app.snapshot.pc_wake_active,
                egui::Button::new(if testing { "Speak now…" } else { "Test microphone" })
                    .min_size(Vec2::new(128.0, 32.0)).corner_radius(CornerRadius::same(8)));
            if test.clicked() {
                app.testing_mic = true;
                let input = app.snapshot.settings.get("input_device").and_then(|v| v.as_str()).unwrap_or("auto");
                app.send_action(Action::TestMicrophone(input.to_owned()));
            }
            let hint = if live || pending.is_some() { "Stop voice to change devices." }
                else if app.snapshot.pc_wake_active { "Pause wake listening to test the mic." }
                else { "Speak for a second to check your input level." };
            ui.label(RichText::new(hint).size(12.0).color(p.text_muted));
        });
    });

    ui.add_space(12.0);
    card_frame(&p).show(ui, |ui| {
        ui.set_width(inner);
        section_label(ui, &p, "Hands-free wake word");
        ui.add_space(10.0);
        let wake_on = app.snapshot.wake_armed
            && app.snapshot.settings.get("local_mic_input").and_then(|v| v.as_bool()).unwrap_or(false)
            && app.snapshot.settings.get("wake_word_enabled").and_then(|v| v.as_bool()).unwrap_or(false);
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width(if inner < 600.0 { inner } else { inner - 260.0 });
                ui.label(
                    RichText::new("Hey Rose / Hey Jarvis (Always-listening PC mic)")
                        .font(FontId::proportional(14.0))
                        .strong()
                        .color(p.text_primary),
                );
                let sub = if app.snapshot.pc_wake_active {
                    "Listening live on PC mic — say 'Hey Rose' to focus & talk"
                } else if wake_on {
                    "Armed — resumes listening automatically when voice session ends"
                } else {
                    "Paused. Enable wake word to listen locally."
                };
                ui.label(
                    RichText::new(sub)
                        .font(FontId::proportional(12.2))
                        .color(if app.snapshot.pc_wake_active { p.good } else { p.text_muted }),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if wake_on {
                    if primary_btn(ui, &p, "Pause wake", 112.0, 34.0).clicked() {
                        app.send_action(Action::SetAlwaysWake(false));
                    }
                } else if ghost_btn(ui, &p, "Enable wake", 34.0).clicked() {
                    app.send_action(Action::SetAlwaysWake(true));
                }
            });
        });
    });

    ui.add_space(12.0);
    card_frame(&p).show(ui, |ui| {
        ui.set_width(inner);
        ui.horizontal_wrapped(|ui| {
            section_label(ui, &p, "Voice profile");
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ghost_btn(ui, &p, "All model & API settings →", 26.0).clicked() {
                    app.settings_tab = 1;
                    app.page = Page::Settings;
                }
            });
        });
        ui.add_space(10.0);
        let cur_voice = app
            .snapshot
            .settings
            .get("voice_name")
            .and_then(|v| v.as_str())
            .unwrap_or("Aoede")
            .to_string();
        let cur_lang = app
            .snapshot
            .settings
            .get("language_mode")
            .and_then(|v| v.as_str())
            .unwrap_or("Auto (Match User)")
            .to_string();
        let cur_model = app
            .snapshot
            .settings
            .get("model_id")
            .and_then(|v| v.as_str())
            .unwrap_or("gemini-4-live")
            .to_string();

        let voices = merge_unique(&[cur_voice.clone()], &app.snapshot.available_voices);
        let langs = merge_unique(&[cur_lang.clone()], &app.snapshot.language_modes);
        let live_models = merge_unique(
            &[cur_model.clone(), "gemini-4-live".to_string()],
            &merge_unique(&app.snapshot.discovered_models, &app.extra_live_models),
        );

        let mut next_voice = cur_voice.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Voice name").font(FontId::proportional(13.0)).color(p.text_secondary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("voice_page_name")
                    .selected_text(&next_voice)
                    .width((inner - 112.0).clamp(128.0, 200.0))
                    .show_ui(ui, |ui| {
                        for v in &voices {
                            ui.selectable_value(&mut next_voice, v.clone(), v);
                        }
                    });
            });
        });
        if next_voice != cur_voice {
            app.model_draft.voice_name = next_voice.clone();
            app.send_action(Action::PatchSettings {
                patch: serde_json::json!({ "voice_name": next_voice }),
                toast: "Voice updated".to_string(),
            });
        }
        ui.add_space(6.0);

        let mut next_lang = cur_lang.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Language mode").font(FontId::proportional(13.0)).color(p.text_secondary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("voice_page_lang")
                    .selected_text(&next_lang)
                    .width((inner - 112.0).clamp(128.0, 200.0))
                    .show_ui(ui, |ui| {
                        for l in &langs {
                            ui.selectable_value(&mut next_lang, l.clone(), l);
                        }
                    });
            });
        });
        if next_lang != cur_lang {
            app.model_draft.language_mode = next_lang.clone();
            app.send_action(Action::PatchSettings {
                patch: serde_json::json!({ "language_mode": next_lang }),
                toast: "Language mode updated".to_string(),
            });
        }
        ui.add_space(6.0);

        let mut next_model = cur_model.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Voice model").font(FontId::proportional(13.0)).color(p.text_secondary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("voice_page_model")
                    .selected_text(&next_model)
                    .width((inner - 112.0).clamp(128.0, 240.0))
                    .show_ui(ui, |ui| {
                        for m in &live_models {
                            ui.selectable_value(&mut next_model, m.clone(), m);
                        }
                    });
            });
        });
        if next_model != cur_model {
            app.model_draft.model_id = next_model.clone();
            app.send_action(Action::SetModel(next_model));
        }
    });
    });
}

pub fn draw_settings(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    page_header(
        ui,
        &p,
        Icon::Settings,
        "Settings",
        "Appearance, window layout, AI models, safety approvals, and app info",
    );
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        ui.spacing_mut().button_padding = Vec2::new(14.0, 8.0);
        for (idx, name) in ["Appearance", "Models & API", "Agent roles", "Safety", "About"].iter().enumerate() {
            let active = app.settings_tab == idx;
            let response = ui.add(egui::Button::new(
                RichText::new(*name).size(13.0).color(if active { p.rose } else { p.text_secondary }))
                .fill(if active { p.rose_tint } else { p.bg_surface })
                .stroke(Stroke::new(1.0_f32, if active { p.rose } else { p.border }))
                .corner_radius(CornerRadius::same(9)).min_size(Vec2::new(0.0, 33.0)));
            if response.clicked() && !active {
                app.settings_tab = idx;
                app.show_api_keys = false;
                app.model_picker_open = None;
            }
        }
    });
    if app.model_draft.dirty {
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            status_badge(ui, "Unsaved model changes", p.warn, p.warn_tint);
            if ghost_btn(ui, &p, "Discard", 28.0).clicked() {
                app.model_draft.sync_from(&app.snapshot.settings);
                app.show_api_keys = false;
                app.model_picker_open = None;
                app.model_auto_fetch_pending.clear();
            }
            if primary_btn(ui, &p, "Save changes", 112.0, 28.0).clicked() {
                app.send_action(Action::SaveModelSettings(app.model_draft.to_patch()));
            }
        });
    }
    ui.add_space(14.0);
    let tab = app.settings_tab;
    egui::ScrollArea::vertical().id_salt(("settings_scroll", tab)).show(ui, |ui| {
        let cw = (ui.available_width() - 14.0).max(240.0);
        if tab != 0 && !app.online {
            ui.label(RichText::new("Waiting for the local server. Your changes are kept here.").color(p.warn));
            return;
        }
        if tab == 0 {
        // Themes card with real swatch dots
        card_frame(&p).show(ui, |ui| {
            ui.set_width((cw - 36.0).max(200.0));
            section_label(ui, &p, "Appearance & themes");
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for t in ThemeId::ALL {
                    let selected = app.theme == t;
                    let pal = t.palette();
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(166.0, 56.0), Sense::click());
                    let bg = if selected {
                        p.rose_tint
                    } else if resp.hovered() {
                        p.hover
                    } else {
                        p.bg_elevated
                    };
                    let br = if selected { p.rose } else { p.border };
                    ui.painter().rect(
                        rect,
                        CornerRadius::same(12),
                        bg,
                        Stroke::new(if selected { 1.5_f32 } else { 1.0_f32 }, br),
                        StrokeKind::Inside,
                    );
                    let sw_r = Rect::from_center_size(
                        egui::pos2(rect.left() + 24.0, rect.center().y),
                        Vec2::splat(26.0),
                    );
                    ui.painter().rect(
                        sw_r,
                        CornerRadius::same(8),
                        pal.bg_surface,
                        Stroke::new(1.5_f32, pal.rose),
                        StrokeKind::Inside,
                    );
                    ui.painter().circle_filled(sw_r.center(), 5.0, pal.rose);
                    ui.painter().text(
                        egui::pos2(rect.left() + 46.0, rect.center().y - 7.0),
                        egui::Align2::LEFT_CENTER,
                        t.label(),
                        FontId::proportional(13.0),
                        if selected { p.rose } else { p.text_primary },
                    );
                    ui.painter().text(
                        egui::pos2(rect.left() + 46.0, rect.center().y + 10.0),
                        egui::Align2::LEFT_CENTER,
                        if selected { "Active" } else { "Apply" },
                        FontId::proportional(10.8),
                        p.text_muted,
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.on_hover_text(t.description()).clicked() {
                        app.set_theme(ui.ctx(), t);
                    }
                }
            });
        });

        ui.add_space(12.0);
        // Window layout presets
        card_frame(&p).show(ui, |ui| {
            ui.set_width((cw - 36.0).max(200.0));
            section_label(ui, &p, "Window layout");
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for (idx, lbl) in [(0, "Desktop (1240×780)"), (1, "Tablet (860×780)"), (2, "Phone (410×780)")] {
                    if app.mode_idx == idx {
                        if primary_btn(ui, &p, lbl, 130.0, 34.0).clicked() {
                            app.set_window_mode(ui.ctx(), idx);
                        }
                    } else if ghost_btn(ui, &p, lbl, 34.0).clicked() {
                        app.set_window_mode(ui.ctx(), idx);
                    }
                }
                if app.pinned {
                    if primary_btn(ui, &p, "Pinned on top", 110.0, 34.0).clicked() {
                        app.toggle_pin(ui.ctx());
                    }
                } else if ghost_btn(ui, &p, "Pin on top", 34.0).clicked() {
                    app.toggle_pin(ui.ctx());
                }
            });
            ui.add_space(8.0);
            ui.label(
                RichText::new("Shortcuts:  Ctrl+K search  ·  Alt+N new chat  ·  Ctrl+Shift+M resize  ·  Ctrl+Shift+P pin  ·  F5 refresh")
                    .font(FontId::proportional(11.5))
                    .color(p.text_muted),
            );
        });

        } else if tab == 1 || tab == 2 {
            // Horizontal scrolling keeps all provider controls reachable at phone widths.
            egui::ScrollArea::horizontal().id_salt(("model_columns", tab)).show(ui, |ui| {
                let width = (cw - 36.0).max(684.0);
                if tab == 1 {
                    draw_model_settings_card(app, ui, &p, width);
                } else {
                    draw_role_routing_card(app, ui, &p, width);
                }
            });
        } else if tab == 3 {
        // Safety
        card_frame(&p).show(ui, |ui| {
            ui.set_width((cw - 36.0).max(200.0));
            section_label(ui, &p, "Safety & approvals");
            ui.add_space(10.0);
            let approval = app
                .snapshot
                .settings
                .get("approval_level")
                .and_then(|v| v.as_str())
                .unwrap_or("balanced")
                .to_string();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Approval level").color(p.text_secondary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut sel = approval.clone();
                    egui::ComboBox::from_id_salt("approval_combo")
                        .selected_text(&sel)
                        .width(160.0)
                        .show_ui(ui, |ui| {
                            for lvl in ["ask", "balanced", "full_auto", "full_access"] {
                                ui.selectable_value(&mut sel, lvl.to_string(), lvl);
                            }
                        });
                    if sel != approval {
                        app.send_action(Action::SetApproval(sel));
                    }
                });
            });
            ui.add_space(6.0);
            let desc = match approval.as_str() {
                "ask" => "Reading & searching run directly; changes require approval.",
                "full_access" => "Unrestricted mode: executes tasks without permission popups.",
                "full_auto" => "Routine UI, browser, app & file tasks run directly; sensitive actions ask.",
                _ => "Volume, media, scrolling & saved notes run directly; other actions ask.",
            };
            ui.label(RichText::new(desc).font(FontId::proportional(11.6)).color(p.text_muted));
        });

        } else {
        // About card
        card_frame(&p).show(ui, |ui| {
            ui.set_width((cw - 36.0).max(200.0));
            section_label(ui, &p, "About Rose");
            ui.add_space(10.0);
            setting_kv_row(ui, &p, "UI Engine", "Rust · egui");
            setting_kv_row(
                ui,
                &p,
                "Version commit",
                if app.update_info.current_commit.is_empty() { "—" } else { &app.update_info.current_commit },
            );
            setting_kv_row(
                ui,
                &p,
                "Saved vault logins",
                &app.snapshot.vault_entries.len().to_string(),
            );
            setting_kv_row(ui, &p, "Workspace", &app.snapshot.workspace_root);
            if app.update_info.update_available {
                ui.add_space(8.0);
                status_badge(
                    ui,
                    &format!("Update available ({} behind)", app.update_info.behind_by),
                    p.rose,
                    p.rose_tint,
                );
            }
        });
        }
        ui.add_space(16.0);
    });
}

fn setting_kv_row(ui: &mut Ui, p: &Palette, key: &str, val: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(key)
                .font(FontId::proportional(13.0))
                .color(p.text_secondary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new(val)
                    .font(FontId::proportional(13.0))
                    .color(p.text_primary),
            );
        });
    });
    ui.add_space(6.0);
}

fn merge_unique(a: &[String], b: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for s in a.iter().chain(b.iter()) {
        let trimmed = s.trim();
        if !trimmed.is_empty() && !out.iter().any(|x: &String| x == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn secret_or_text_input(
    ui: &mut Ui,
    p: &Palette,
    text: &mut String,
    hint: &str,
    width: f32,
    show_keys: bool,
) -> egui::Response {
    if show_keys {
        styled_input(ui, p, text, hint, width)
    } else {
        styled_secret_input(ui, p, text, hint, width)
    }
}

fn draw_model_settings_card(app: &mut RoseApp, ui: &mut Ui, p: &Palette, card_w: f32) {
    if !app.model_draft.initialized && !app.snapshot.settings.is_null() {
        app.model_draft.sync_from(&app.snapshot.settings);
    }

    let get_fetched = |id: &str, extra: &[String]| -> Vec<String> {
        if let Some(list) = app.fetched_models.get(id) {
            list.clone()
        } else {
            extra.to_vec()
        }
    };

    let live_models = merge_unique(
        &[app.model_draft.model_id.clone(), "gemini-4-live".to_string()],
        &merge_unique(
            &get_fetched("live", &app.extra_live_models),
            &app.snapshot.discovered_models,
        ),
    );
    let mercury_models = merge_unique(
        &[
            app.model_draft.inception_model_id.clone(),
            "mercury-3".to_string(),
            "mercury-2.5".to_string(),
            "mercury-2".to_string(),
        ],
        &merge_unique(
            &get_fetched("mercury", &app.extra_inception_models),
            &app.snapshot.discovered_inception_models,
        ),
    );
    let gemini_text_defaults = vec![
        "gemini-2.5-flash-lite".to_string(),
        "gemini-2.5-flash".to_string(),
    ];
    let gemini_text_models = merge_unique(
        &[app.model_draft.gemini_text_model.clone()],
        &merge_unique(&get_fetched("gemini", &[]), &gemini_text_defaults),
    );
    let nvidia_defaults = vec![
        "z-ai/glm-5.3-flash".to_string(),
        "nvidia/nemotron-3-ultra-550b-a55b".to_string(),
        "moonshotai/kimi-k3.1-pro".to_string(),
        "deepseek-ai/deepseek-v4.1-flash".to_string(),
    ];
    let nvidia_models = merge_unique(
        &[app.model_draft.nvidia_model.clone()],
        &merge_unique(&get_fetched("nvidia", &[]), &nvidia_defaults),
    );
    let openrouter_defaults = vec![
        "deepseek/deepseek-chat-v3-0324:free".to_string(),
        "qwen/qwen3-coder:free".to_string(),
        "openai/gpt-5-mini".to_string(),
        "openai/gpt-5".to_string(),
        "openai/gpt-5-codex".to_string(),
        "anthropic/claude-sonnet-4.5".to_string(),
    ];
    let openrouter_models = merge_unique(
        &[app.model_draft.openrouter_model.clone()],
        &merge_unique(
            &merge_unique(
                &get_fetched("openrouter", &app.extra_openrouter_models),
                &app.provider_status.openrouter.models,
            ),
            &openrouter_defaults,
        ),
    );
    let cloudflare_defaults = vec![
        "@cf/meta/llama-3.1-8b-instruct".to_string(),
        "@cf/qwen/qwen2.5-coder-32b-instruct".to_string(),
        "@cf/mistralai/mistral-small-3.1-24b-instruct".to_string(),
    ];
    let cloudflare_models = merge_unique(
        &[app.model_draft.cloudflare_model.clone()],
        &merge_unique(&get_fetched("cloudflare", &[]), &cloudflare_defaults),
    );
    let zai_defaults = vec![
        "glm-4.7-flash".to_string(),
        "glm-4.5-flash".to_string(),
        "glm-4.6v-flash".to_string(),
    ];
    let zai_models = merge_unique(
        &[app.model_draft.zai_model.clone()],
        &merge_unique(&get_fetched("zai", &[]), &zai_defaults),
    );
    let custom_models = merge_unique(
        &[app.model_draft.custom_provider_model.clone()],
        &get_fetched("custom", &[]),
    );
    let opencode_api_models = merge_unique(
        &[app.model_draft.opencode_model.clone()],
        &merge_unique(
            &get_fetched("opencode", &[]),
            &app.provider_status.opencode.models,
        ),
    );
    let opencode_cli_models = app.provider_status.opencode_cli.models.clone();
    let codex_cli_models = merge_unique(
        &[app.provider_status.codex_cli.default_model.clone()],
        &app.provider_status.codex_cli.models,
    );
    let voices = merge_unique(
        &[app.model_draft.voice_name.clone()],
        &app.snapshot.available_voices,
    );
    let langs = merge_unique(
        &[app.model_draft.language_mode.clone()],
        &app.snapshot.language_modes,
    );
    let oc_cli_ready = app.provider_status.opencode_cli.installed;
    let cx_cli_ready =
        app.provider_status.codex_cli.installed && app.provider_status.codex_cli.auth_found;
    let fetch_busy_cli = app.model_fetch_busy.clone();
    let fetch_busy_set = app.model_fetch_busy_set.clone();
    let fetch_errors = app.model_fetch_errors.clone();
    let test_busy = app.provider_test_busy.clone();
    let test_results = app.provider_test_results.clone();
    let show_keys = app.show_api_keys;
    let snapshot_settings = app.snapshot.settings.clone();

    let mut picker_open = app.model_picker_open.clone();
    let mut picker_search = app.model_picker_search.clone();
    let mut picker_just_opened = app.model_picker_just_opened;

    let mut deferred: Vec<Action> = Vec::new();
    let mut pending_auto_fetch: Vec<(String, String, serde_json::Value, std::time::Duration)> =
        Vec::new();
    let mut next_fetch_busy: Option<String> = None;
    let mut next_test_busy: Option<String> = None;
    let mut reset_draft = false;
    let mut toggle_show_keys = false;

    let key_ready_for_auto = |k: &str| {
        let t = k.trim();
        t == SAVED_KEY_MASK || t.len() >= 8
    };

    card_frame(p).show(ui, |ui| {
        ui.set_width(card_w);
        ui.horizontal(|ui| {
            section_label(ui, p, "Backend model & API");
            if app.model_draft.dirty {
                ui.add_space(6.0);
                status_badge(ui, "Unsaved", p.warn, p.warn_tint);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let top_save_lbl = if app.model_draft.dirty { "Save *" } else { "Save" };
                let top_save_resp = if app.model_draft.dirty {
                    save_accent_btn(ui, p, top_save_lbl, 80.0, 28.0)
                } else {
                    primary_btn(ui, p, top_save_lbl, 74.0, 28.0)
                };
                if top_save_resp.clicked() {
                    deferred.push(Action::SaveModelSettings(app.model_draft.to_patch()));
                }
                ui.add_space(6.0);
                if ghost_btn(
                    ui,
                    p,
                    if show_keys { "Hide keys" } else { "Show keys" },
                    28.0,
                )
                .clicked()
                {
                    toggle_show_keys = true;
                }
                ui.add_space(6.0);
                let scan_lbl = if fetch_busy_cli.as_deref() == Some("cli") {
                    "Scanning…"
                } else {
                    "Scan CLIs"
                };
                if ghost_btn(ui, p, scan_lbl, 28.0).clicked() && fetch_busy_cli.is_none() {
                    next_fetch_busy = Some("cli".to_string());
                    deferred.push(Action::RefreshProviders(true));
                }
            });
        });
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Enter an API key to auto-load models. Click any model name to search & select, then click Save.",
            )
            .font(FontId::proportional(11.8))
            .color(p.text_muted),
        );

        ui.add_space(12.0);
        // --- Voice Model & Gemini API Key ---
        egui::Frame::new()
            .fill(p.bg_elevated)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width((card_w - 30.0).max(160.0));
                let inner_w = ui.available_width();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Voice Model & Key")
                            .font(FontId::proportional(13.5))
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let has_gem = !app.model_draft.api_key.trim().is_empty();
                        status_badge(
                            ui,
                            if has_gem { "Key set" } else { "No key" },
                            if has_gem { p.good } else { p.warn },
                            if has_gem { p.good_tint } else { p.warn_tint },
                        );
                    });
                });
                ui.add_space(8.0);

                // Voice Provider toggle
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Voice provider:")
                            .font(FontId::proportional(12.2))
                            .color(p.text_secondary),
                    );
                    for (vid, vlabel) in [
                        ("gemini_live", "Gemini Live (Default)"),
                        ("openai_realtime", "OpenAI Realtime (Testing)"),
                    ] {
                        let sel = app.model_draft.voice_provider == vid;
                        let resp = if sel {
                            primary_btn(ui, p, vlabel, 140.0, 28.0)
                        } else {
                            ghost_btn(ui, p, vlabel, 28.0)
                        };
                        if resp.clicked() && !sel {
                            app.model_draft.voice_provider = vid.to_string();
                            app.model_draft.dirty = true;
                        }
                    }
                });
                ui.add_space(8.0);

                // Gemini API key (auto-fetches live models)
                ui.label(
                    RichText::new("Gemini API Key (GEMINI_API_KEY)")
                        .font(FontId::proportional(11.6))
                        .color(p.text_muted),
                );
                ui.add_space(3.0);
                let gem_changed = secret_or_text_input(
                    ui,
                    p,
                    &mut app.model_draft.api_key,
                    "AIza… (leave •••••••• to keep saved key)",
                    inner_w,
                    show_keys,
                )
                .changed();
                if gem_changed {
                    app.model_draft.dirty = true;
                }
                if key_ready_for_auto(&app.model_draft.api_key) {
                    let sig = app.model_draft.api_key.trim().to_string();
                    let delay = if gem_changed {
                        std::time::Duration::from_millis(650)
                    } else {
                        std::time::Duration::from_millis(50)
                    };
                    if gem_changed || picker_open.as_deref() == Some("live") {
                        pending_auto_fetch.push((
                            "live".to_string(),
                            sig,
                            serde_json::json!({
                                "provider": "live",
                                "apiKey": app.model_draft.api_key.trim(),
                            }),
                            delay,
                        ));
                    }
                }
                ui.add_space(8.0);

                // Click-to-select searchable Live voice model picker (no extra buttons)
                let live_opened = draw_searchable_model_picker(
                    ui,
                    p,
                    "live",
                    "Live Voice Model (model_id)",
                    &mut app.model_draft.model_id,
                    &live_models,
                    inner_w,
                    fetch_busy_set.contains("live"),
                    fetch_errors.get("live").map(|s| s.as_str()),
                    &mut picker_open,
                    &mut picker_search,
                    &mut picker_just_opened,
                    &mut app.model_draft.dirty,
                );
                if live_opened && key_ready_for_auto(&app.model_draft.api_key) {
                    pending_auto_fetch.push((
                        "live".to_string(),
                        app.model_draft.api_key.trim().to_string(),
                        serde_json::json!({
                            "provider": "live",
                            "apiKey": app.model_draft.api_key.trim(),
                        }),
                        std::time::Duration::from_millis(10),
                    ));
                }
                ui.add_space(8.0);

                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Voice:")
                            .font(FontId::proportional(12.2))
                            .color(p.text_secondary),
                    );
                    let mut v_pick = app.model_draft.voice_name.clone();
                    egui::ComboBox::from_id_salt("settings_voice_name")
                        .selected_text(&v_pick)
                        .width(130.0)
                        .show_ui(ui, |ui| {
                            for v in &voices {
                                ui.selectable_value(&mut v_pick, v.clone(), v);
                            }
                        });
                    if v_pick != app.model_draft.voice_name {
                        app.model_draft.voice_name = v_pick;
                        app.model_draft.dirty = true;
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Language:")
                            .font(FontId::proportional(12.2))
                            .color(p.text_secondary),
                    );
                    let mut l_pick = app.model_draft.language_mode.clone();
                    egui::ComboBox::from_id_salt("settings_lang_mode")
                        .selected_text(&l_pick)
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            for l in &langs {
                                ui.selectable_value(&mut l_pick, l.clone(), l);
                            }
                        });
                    if l_pick != app.model_draft.language_mode {
                        app.model_draft.language_mode = l_pick;
                        app.model_draft.dirty = true;
                    }
                    ui.add_space(12.0);
                    let vs_lbl = if app.model_draft.dirty { "Save *" } else { "Save" };
                    let vs_resp = if app.model_draft.dirty {
                        save_accent_btn(ui, p, vs_lbl, 80.0, 28.0)
                    } else {
                        primary_btn(ui, p, vs_lbl, 72.0, 28.0)
                    };
                    if vs_resp.clicked() {
                        deferred.push(Action::SaveModelSettings(app.model_draft.to_patch()));
                    }
                });

                if app.model_draft.voice_provider == "openai_realtime" {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("OpenAI Realtime Key, Model & Voice (Testing phase)")
                            .font(FontId::proportional(11.6))
                            .color(p.warn),
                    );
                    ui.add_space(4.0);
                    if secret_or_text_input(
                        ui,
                        p,
                        &mut app.model_draft.openai_api_key,
                        "OpenAI API key (sk-…)",
                        inner_w,
                        show_keys,
                    )
                    .changed()
                    {
                        app.model_draft.dirty = true;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let half = ((inner_w - 10.0) * 0.5).max(120.0);
                        if styled_input(
                            ui,
                            p,
                            &mut app.model_draft.openai_realtime_model,
                            "gpt-realtime-2.1",
                            half,
                        )
                        .changed()
                        {
                            app.model_draft.dirty = true;
                        }
                        if styled_input(
                            ui,
                            p,
                            &mut app.model_draft.openai_realtime_voice,
                            "alloy",
                            half,
                        )
                        .changed()
                        {
                            app.model_draft.dirty = true;
                        }
                    });
                }
            });

        ui.add_space(12.0);
        // --- Text Brain (Backend Model Provider) ---
        ui.label(
            RichText::new("TEXT BRAIN — BACKEND MODEL PROVIDER")
                .font(FontId::proportional(11.2))
                .strong()
                .color(p.text_muted),
        );
        ui.add_space(3.0);
        ui.label(
            RichText::new(
                "Used for text chat, background runs, and automations. Keys stay DPAPI-encrypted on this PC. If the selected provider fails, Rose falls back to Mercury → Gemini.",
            )
            .font(FontId::proportional(11.5))
            .color(p.text_muted),
        );
        ui.add_space(8.0);

        struct ProvCardDef<'a> {
            id: &'a str,
            label: &'a str,
            badge: &'a str,
            sub: &'a str,
            ready: bool,
        }
        let d = &app.model_draft;
        let defs = [
            ProvCardDef {
                id: "mercury",
                label: "Inception Mercury",
                badge: "Default",
                sub: "Original text brain · fallback for other providers",
                ready: !d.inception_api_key.trim().is_empty() && !d.inception_model_id.trim().is_empty(),
            },
            ProvCardDef {
                id: "gemini",
                label: "Google Gemini",
                badge: "Free tier",
                sub: "Same Gemini API key as voice · Flash-Lite ~500/day",
                ready: !d.api_key.trim().is_empty() && !d.gemini_text_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "nvidia",
                label: "NVIDIA NIM",
                badge: "Free",
                sub: "~40 req/min · OpenAI-compatible",
                ready: !d.nvidia_api_key.trim().is_empty() && !d.nvidia_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "openrouter",
                label: "OpenRouter",
                badge: "Free models",
                sub: "One key, many models · :free models 50/day",
                ready: !d.openrouter_api_key.trim().is_empty() && !d.openrouter_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "cloudflare",
                label: "Cloudflare Workers AI",
                badge: "Free",
                sub: "10,000 Neurons/day · requires Account ID",
                ready: !d.cloudflare_api_key.trim().is_empty()
                    && !d.cloudflare_account_id.trim().is_empty()
                    && !d.cloudflare_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "zai",
                label: "Z.ai",
                badge: "Free GLM",
                sub: "GLM Flash models · no card required",
                ready: !d.zai_api_key.trim().is_empty() && !d.zai_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "custom",
                label: "Custom endpoint",
                badge: "Ollama / Any",
                sub: "Your own URL & model · OpenAI, Anthropic or Gemini format",
                ready: !d.custom_provider_base_url.trim().is_empty()
                    && !d.custom_provider_model.trim().is_empty(),
            },
            ProvCardDef {
                id: "codex_cli",
                label: "Codex ChatGPT Auth CLI",
                badge: "Local CLI",
                sub: "Uses local ChatGPT subscription login (no API key)",
                ready: cx_cli_ready,
            },
            ProvCardDef {
                id: "opencode_cli",
                label: "OpenCode CLI",
                badge: "Local CLI",
                sub: "Uses locally installed opencode CLI (no API key)",
                ready: oc_cli_ready,
            },
            ProvCardDef {
                id: "opencode",
                label: "OpenCode API",
                badge: "API key",
                sub: "OpenCode Zen API key routing",
                ready: !d.opencode_api_key.trim().is_empty() && !d.opencode_model.trim().is_empty(),
            },
        ];

        for def in defs {
            let selected = app.model_draft.non_voice_provider == def.id;
            let row_bg = if selected { p.rose_tint } else { p.bg_elevated };
            let row_br = if selected {
                with_alpha(p.rose, 120)
            } else {
                p.border
            };

            egui::Frame::new()
                .fill(row_bg)
                .stroke(Stroke::new(if selected { 1.3_f32 } else { 1.0_f32 }, row_br))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width((card_w - 30.0).max(160.0));
                    let inner_w = ui.available_width();

                    // Selectable header row
                    let (hrect, hresp) = ui.allocate_exact_size(Vec2::new(inner_w, 38.0), Sense::click());
                    if hresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let radio_c = egui::pos2(hrect.left() + 10.0, hrect.center().y);
                    ui.painter().circle_stroke(
                        radio_c,
                        7.5,
                        Stroke::new(1.8_f32, if selected { p.rose } else { p.text_muted }),
                    );
                    if selected {
                        ui.painter().circle_filled(radio_c, 4.0, p.rose);
                    }
                    let lbl_x = hrect.left() + 28.0;
                    let pill_reserve = 78.0;
                    let max_text_w = (hrect.right() - pill_reserve - lbl_x).max(40.0);
                    let text_clip = Rect::from_min_max(
                        egui::pos2(lbl_x, hrect.top()),
                        egui::pos2(hrect.right() - pill_reserve, hrect.bottom()),
                    );
                    let clipped_painter = ui.painter().with_clip_rect(text_clip);
                    let lbl_g = clipped_painter.layout_no_wrap(
                        def.label.to_string(),
                        FontId::proportional(13.4),
                        p.text_primary,
                    );
                    let lbl_y = hrect.center().y - 14.0;
                    let lbl_w = lbl_g.size().x;
                    clipped_painter.galley(egui::pos2(lbl_x, lbl_y), lbl_g, p.text_primary);
                    if !def.badge.is_empty() {
                        let bg = clipped_painter.layout_no_wrap(
                            def.badge.to_string(),
                            FontId::proportional(10.0),
                            p.text_secondary,
                        );
                        if lbl_w + bg.size().x + 20.0 <= max_text_w {
                            let br = Rect::from_min_size(
                                egui::pos2(lbl_x + lbl_w + 8.0, lbl_y + 1.0),
                                Vec2::new(bg.size().x + 12.0, 16.0),
                            );
                            clipped_painter.rect_filled(br, CornerRadius::same(5), p.hover);
                            clipped_painter.galley(
                                egui::pos2(br.left() + 6.0, br.center().y - bg.size().y * 0.5),
                                bg,
                                p.text_secondary,
                            );
                        }
                    }
                    clipped_painter.text(
                        egui::pos2(lbl_x, hrect.center().y + 9.0),
                        egui::Align2::LEFT_CENTER,
                        def.sub,
                        FontId::proportional(11.3),
                        p.text_muted,
                    );
                    let pill_txt = if selected {
                        "● Active"
                    } else if def.ready {
                        "Ready"
                    } else {
                        "Not set"
                    };
                    let pill_col = if selected {
                        p.rose
                    } else if def.ready {
                        p.good
                    } else {
                        p.text_muted
                    };
                    ui.painter().text(
                        egui::pos2(hrect.right() - 4.0, hrect.center().y),
                        egui::Align2::RIGHT_CENTER,
                        pill_txt,
                        FontId::proportional(11.2),
                        pill_col,
                    );
                    if hresp.clicked() && !selected {
                        app.model_draft.non_voice_provider = def.id.to_string();
                        app.model_draft.dirty = true;
                        picker_open = None;
                        picker_search.clear();
                    }

                    // Expanded configuration panel for the selected provider
                    if selected {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);

                        let is_fetching = fetch_busy_set.contains(def.id);
                        let fetch_err = fetch_errors.get(def.id).map(|s| s.as_str());
                        let mut test_payload: Option<serde_json::Value> = None;

                        match def.id {
                            "mercury" => {
                                let (key_changed, opened) = draw_key_and_searchable_model(
                                    ui,
                                    p,
                                    "mercury",
                                    "Inception API key (sk-…)",
                                    &mut app.model_draft.inception_api_key,
                                    &mut app.model_draft.inception_model_id,
                                    &mercury_models,
                                    inner_w,
                                    show_keys,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                if key_ready_for_auto(&app.model_draft.inception_api_key) {
                                    let sig = app.model_draft.inception_api_key.trim().to_string();
                                    let delay = if key_changed {
                                        std::time::Duration::from_millis(650)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    if key_changed || opened || !app.fetched_models.contains_key("mercury") {
                                        pending_auto_fetch.push((
                                            "mercury".to_string(),
                                            sig,
                                            serde_json::json!({
                                                "provider": "mercury",
                                                "apiKey": app.model_draft.inception_api_key.trim(),
                                            }),
                                            delay,
                                        ));
                                    }
                                }
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Reasoning effort:")
                                            .font(FontId::proportional(12.0))
                                            .color(p.text_secondary),
                                    );
                                    for eff in ["low", "medium", "high"] {
                                        let on = app.model_draft.mercury_reasoning_effort == eff;
                                        let r = if on {
                                            primary_btn(ui, p, eff, 66.0, 26.0)
                                        } else {
                                            ghost_btn(ui, p, eff, 26.0)
                                        };
                                        if r.clicked() && !on {
                                            app.model_draft.mercury_reasoning_effort = eff.to_string();
                                            app.model_draft.dirty = true;
                                        }
                                    }
                                });
                                test_payload = Some(serde_json::json!({
                                    "provider": "mercury",
                                    "apiKey": app.model_draft.inception_api_key,
                                    "model": app.model_draft.inception_model_id,
                                }));
                            }
                            "gemini" => {
                                ui.label(
                                    RichText::new("Uses the same Gemini API key configured in Voice Model & Key above.")
                                        .font(FontId::proportional(11.4))
                                        .color(p.text_muted),
                                );
                                ui.add_space(4.0);
                                let opened = draw_searchable_model_picker(
                                    ui,
                                    p,
                                    "gemini",
                                    "Model",
                                    &mut app.model_draft.gemini_text_model,
                                    &gemini_text_models,
                                    inner_w,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                if key_ready_for_auto(&app.model_draft.api_key)
                                    && (opened || !app.fetched_models.contains_key("gemini"))
                                {
                                    pending_auto_fetch.push((
                                        "gemini".to_string(),
                                        app.model_draft.api_key.trim().to_string(),
                                        serde_json::json!({
                                            "provider": "gemini",
                                            "apiKey": app.model_draft.api_key.trim(),
                                        }),
                                        std::time::Duration::from_millis(10),
                                    ));
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "gemini",
                                    "apiKey": app.model_draft.api_key,
                                    "model": app.model_draft.gemini_text_model,
                                }));
                            }
                            "nvidia" => {
                                let (key_changed, opened) = draw_key_and_searchable_model(
                                    ui,
                                    p,
                                    "nvidia",
                                    "NVIDIA API key (nvapi-…)",
                                    &mut app.model_draft.nvidia_api_key,
                                    &mut app.model_draft.nvidia_model,
                                    &nvidia_models,
                                    inner_w,
                                    show_keys,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                if key_ready_for_auto(&app.model_draft.nvidia_api_key) {
                                    let sig = app.model_draft.nvidia_api_key.trim().to_string();
                                    let delay = if key_changed {
                                        std::time::Duration::from_millis(650)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    if key_changed || opened || !app.fetched_models.contains_key("nvidia") {
                                        pending_auto_fetch.push((
                                            "nvidia".to_string(),
                                            sig,
                                            serde_json::json!({
                                                "provider": "nvidia",
                                                "apiKey": app.model_draft.nvidia_api_key.trim(),
                                            }),
                                            delay,
                                        ));
                                    }
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "nvidia",
                                    "apiKey": app.model_draft.nvidia_api_key,
                                    "model": app.model_draft.nvidia_model,
                                }));
                            }
                            "openrouter" => {
                                let (key_changed, opened) = draw_key_and_searchable_model(
                                    ui,
                                    p,
                                    "openrouter",
                                    "OpenRouter API key (sk-or-v1-…)",
                                    &mut app.model_draft.openrouter_api_key,
                                    &mut app.model_draft.openrouter_model,
                                    &openrouter_models,
                                    inner_w,
                                    show_keys,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                // OpenRouter auto-fetches on key change or first open (even if key is masked/blank)
                                if key_changed || opened || !app.fetched_models.contains_key("openrouter") {
                                    let sig = app.model_draft.openrouter_api_key.trim().to_string();
                                    let delay = if key_changed {
                                        std::time::Duration::from_millis(650)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    if key_changed || key_ready_for_auto(&sig) || opened {
                                        pending_auto_fetch.push((
                                            "openrouter".to_string(),
                                            if sig.is_empty() { "__open__".to_string() } else { sig.clone() },
                                            serde_json::json!({
                                                "provider": "openrouter",
                                                "apiKey": sig,
                                            }),
                                            delay,
                                        ));
                                    }
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "openrouter",
                                    "apiKey": app.model_draft.openrouter_api_key,
                                    "model": app.model_draft.openrouter_model,
                                }));
                            }
                            "cloudflare" => {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("API Key")
                                            .font(FontId::proportional(11.6))
                                            .color(p.text_muted),
                                    );
                                    if app.model_draft.cloudflare_api_key.trim() == SAVED_KEY_MASK {
                                        status_badge(ui, "Saved (masked)", p.good, p.good_tint);
                                    }
                                });
                                ui.add_space(3.0);
                                let cf_key_chg = secret_or_text_input(
                                    ui,
                                    p,
                                    &mut app.model_draft.cloudflare_api_key,
                                    "Cloudflare API token (Workers AI permission)",
                                    inner_w,
                                    show_keys,
                                )
                                .changed();
                                if cf_key_chg {
                                    app.model_draft.dirty = true;
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("Cloudflare Account ID")
                                        .font(FontId::proportional(11.6))
                                        .color(p.text_muted),
                                );
                                ui.add_space(3.0);
                                let cf_acc_chg = styled_input(
                                    ui,
                                    p,
                                    &mut app.model_draft.cloudflare_account_id,
                                    "Account ID from dash.cloudflare.com",
                                    inner_w,
                                )
                                .changed();
                                if cf_acc_chg {
                                    app.model_draft.dirty = true;
                                }
                                ui.add_space(6.0);
                                let opened = draw_searchable_model_picker(
                                    ui,
                                    p,
                                    "cloudflare",
                                    "Model",
                                    &mut app.model_draft.cloudflare_model,
                                    &cloudflare_models,
                                    inner_w,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                let cf_ready = key_ready_for_auto(&app.model_draft.cloudflare_api_key)
                                    && app.model_draft.cloudflare_account_id.trim().len() >= 8;
                                if cf_ready && (cf_key_chg || cf_acc_chg || opened || !app.fetched_models.contains_key("cloudflare")) {
                                    let sig = format!(
                                        "{}|{}",
                                        app.model_draft.cloudflare_api_key.trim(),
                                        app.model_draft.cloudflare_account_id.trim()
                                    );
                                    let delay = if cf_key_chg || cf_acc_chg {
                                        std::time::Duration::from_millis(650)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    pending_auto_fetch.push((
                                        "cloudflare".to_string(),
                                        sig,
                                        serde_json::json!({
                                            "provider": "cloudflare",
                                            "apiKey": app.model_draft.cloudflare_api_key.trim(),
                                            "accountId": app.model_draft.cloudflare_account_id.trim(),
                                        }),
                                        delay,
                                    ));
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "cloudflare",
                                    "apiKey": app.model_draft.cloudflare_api_key,
                                    "model": app.model_draft.cloudflare_model,
                                    "accountId": app.model_draft.cloudflare_account_id,
                                }));
                            }
                            "zai" => {
                                let (key_changed, opened) = draw_key_and_searchable_model(
                                    ui,
                                    p,
                                    "zai",
                                    "Z.ai API key",
                                    &mut app.model_draft.zai_api_key,
                                    &mut app.model_draft.zai_model,
                                    &zai_models,
                                    inner_w,
                                    show_keys,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                if key_ready_for_auto(&app.model_draft.zai_api_key) {
                                    let sig = app.model_draft.zai_api_key.trim().to_string();
                                    let delay = if key_changed {
                                        std::time::Duration::from_millis(650)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    if key_changed || opened || !app.fetched_models.contains_key("zai") {
                                        pending_auto_fetch.push((
                                            "zai".to_string(),
                                            sig,
                                            serde_json::json!({
                                                "provider": "zai",
                                                "apiKey": app.model_draft.zai_api_key.trim(),
                                            }),
                                            delay,
                                        ));
                                    }
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "zai",
                                    "apiKey": app.model_draft.zai_api_key,
                                    "model": app.model_draft.zai_model,
                                }));
                            }
                            "custom" => {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("API Format:")
                                            .font(FontId::proportional(12.0))
                                            .color(p.text_secondary),
                                    );
                                    for (fmt, fl) in [
                                        ("openai", "OpenAI"),
                                        ("anthropic", "Anthropic"),
                                        ("gemini", "Gemini"),
                                    ] {
                                        let on = app.model_draft.custom_provider_format == fmt;
                                        let r = if on {
                                            primary_btn(ui, p, fl, 78.0, 26.0)
                                        } else {
                                            ghost_btn(ui, p, fl, 26.0)
                                        };
                                        if r.clicked() && !on {
                                            app.model_draft.custom_provider_format = fmt.to_string();
                                            app.model_draft.dirty = true;
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                                let hint = match app.model_draft.custom_provider_format.as_str() {
                                    "anthropic" => "https://api.anthropic.com",
                                    "gemini" => "https://generativelanguage.googleapis.com",
                                    _ => "http://localhost:11434/v1 (Ollama, LM Studio, vLLM…)",
                                };
                                ui.label(
                                    RichText::new("Base URL")
                                        .font(FontId::proportional(11.6))
                                        .color(p.text_muted),
                                );
                                ui.add_space(3.0);
                                let url_chg = styled_input(
                                    ui,
                                    p,
                                    &mut app.model_draft.custom_provider_base_url,
                                    hint,
                                    inner_w,
                                )
                                .changed();
                                if url_chg {
                                    app.model_draft.dirty = true;
                                }
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new("API Key (optional for local servers)")
                                        .font(FontId::proportional(11.6))
                                        .color(p.text_muted),
                                );
                                ui.add_space(3.0);
                                let ckey_chg = secret_or_text_input(
                                    ui,
                                    p,
                                    &mut app.model_draft.custom_provider_api_key,
                                    "API key (optional)",
                                    inner_w,
                                    show_keys,
                                )
                                .changed();
                                if ckey_chg {
                                    app.model_draft.dirty = true;
                                }
                                ui.add_space(6.0);
                                let opened = draw_searchable_model_picker(
                                    ui,
                                    p,
                                    "custom",
                                    "Model",
                                    &mut app.model_draft.custom_provider_model,
                                    &custom_models,
                                    inner_w,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                let base = app.model_draft.custom_provider_base_url.trim();
                                if (base.starts_with("http://") || base.starts_with("https://"))
                                    && base.len() >= 10
                                    && (url_chg || ckey_chg || opened)
                                {
                                    let sig = format!(
                                        "{}|{}|{}",
                                        app.model_draft.custom_provider_format,
                                        base,
                                        app.model_draft.custom_provider_api_key.trim()
                                    );
                                    let delay = if url_chg || ckey_chg {
                                        std::time::Duration::from_millis(750)
                                    } else {
                                        std::time::Duration::from_millis(10)
                                    };
                                    pending_auto_fetch.push((
                                        "custom".to_string(),
                                        sig,
                                        serde_json::json!({
                                            "provider": "custom",
                                            "apiKey": app.model_draft.custom_provider_api_key.trim(),
                                            "baseUrl": base,
                                            "format": app.model_draft.custom_provider_format,
                                        }),
                                        delay,
                                    ));
                                }
                                test_payload = Some(serde_json::json!({
                                    "provider": "custom",
                                    "apiKey": app.model_draft.custom_provider_api_key,
                                    "model": app.model_draft.custom_provider_model,
                                    "baseUrl": app.model_draft.custom_provider_base_url,
                                    "format": app.model_draft.custom_provider_format,
                                }));
                            }
                            "codex_cli" => {
                                ui.label(
                                    RichText::new(if cx_cli_ready {
                                        "Codex CLI detected & authenticated locally."
                                    } else {
                                        "Codex CLI or ChatGPT login not detected yet — click Scan CLIs."
                                    })
                                    .font(FontId::proportional(11.6))
                                    .color(if cx_cli_ready { p.good } else { p.warn }),
                                );
                                ui.add_space(4.0);
                                draw_searchable_model_picker(
                                    ui,
                                    p,
                                    "codex_cli",
                                    "Model",
                                    &mut app.model_draft.codex_cli_model,
                                    &codex_cli_models,
                                    inner_w,
                                    false,
                                    None,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                            }
                            "opencode_cli" => {
                                ui.label(
                                    RichText::new(if oc_cli_ready {
                                        "OpenCode CLI detected locally."
                                    } else {
                                        "OpenCode CLI not detected on PATH — click Scan CLIs."
                                    })
                                    .font(FontId::proportional(11.6))
                                    .color(if oc_cli_ready { p.good } else { p.warn }),
                                );
                                ui.add_space(4.0);
                                draw_searchable_model_picker(
                                    ui,
                                    p,
                                    "opencode_cli",
                                    "Model",
                                    &mut app.model_draft.opencode_cli_model,
                                    &opencode_cli_models,
                                    inner_w,
                                    false,
                                    None,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                            }
                            "opencode" => {
                                draw_key_and_searchable_model(
                                    ui,
                                    p,
                                    "opencode",
                                    "OpenCode API key",
                                    &mut app.model_draft.opencode_api_key,
                                    &mut app.model_draft.opencode_model,
                                    &opencode_api_models,
                                    inner_w,
                                    show_keys,
                                    is_fetching,
                                    fetch_err,
                                    &mut picker_open,
                                    &mut picker_search,
                                    &mut picker_just_opened,
                                    &mut app.model_draft.dirty,
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Note: Connection test isn't supported for OpenCode API — save your key and verify in a chat.")
                                        .font(FontId::proportional(11.2))
                                        .color(p.text_muted),
                                );
                            }
                            _ => {}
                        }

                        // Action row inside EVERY active provider card: Test connection + prominent Save!
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            if let Some(payload) = test_payload {
                                let testing = test_busy.as_deref() == Some(def.id);
                                let lbl = if testing { "Testing…" } else { "Test connection" };
                                if ghost_btn(ui, p, lbl, 32.0).clicked() && test_busy.is_none() {
                                    next_test_busy = Some(def.id.to_string());
                                    deferred.push(Action::TestProvider {
                                        provider: def.id.to_string(),
                                        payload,
                                    });
                                }
                            }
                            let save_lbl = if app.model_draft.dirty {
                                "Save *"
                            } else {
                                "Save"
                            };
                            let save_resp = if app.model_draft.dirty {
                                save_accent_btn(ui, p, save_lbl, 96.0, 32.0)
                            } else {
                                primary_btn(ui, p, save_lbl, 86.0, 32.0)
                            };
                            if save_resp.clicked() {
                                deferred.push(Action::SaveModelSettings(app.model_draft.to_patch()));
                            }
                            if app.model_draft.dirty && ghost_btn(ui, p, "Reset", 32.0).clicked() {
                                reset_draft = true;
                            }
                            if let Some(res) = test_results.get(def.id) {
                                if res.ok {
                                    ui.label(
                                        RichText::new(format!(
                                            "Connected · {} · {}ms",
                                            res.model, res.latency_ms
                                        ))
                                        .font(FontId::proportional(11.6))
                                        .color(p.good),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new(res.error.clone())
                                            .font(FontId::proportional(11.5))
                                            .color(p.bad),
                                    );
                                }
                            }
                        });
                    }
                });
            ui.add_space(7.0);
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let save_lbl = if app.model_draft.dirty {
                "Save model settings *"
            } else {
                "Save model settings"
            };
            let save_resp = if app.model_draft.dirty {
                save_accent_btn(ui, p, save_lbl, 168.0, 36.0)
            } else {
                primary_btn(ui, p, save_lbl, 160.0, 36.0)
            };
            if save_resp.clicked() {
                deferred.push(Action::SaveModelSettings(app.model_draft.to_patch()));
            }
            ui.add_space(8.0);
            if app.model_draft.dirty && ghost_btn(ui, p, "Reset changes", 36.0).clicked() {
                reset_draft = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Active: {} · {}",
                        app.model_draft.non_voice_provider,
                        if app.model_draft.active_text_model().is_empty() {
                            "default"
                        } else {
                            app.model_draft.active_text_model()
                        }
                    ))
                    .font(FontId::proportional(11.5))
                    .color(p.text_muted),
                );
            });
        });
    });

    app.model_picker_open = picker_open;
    app.model_picker_search = picker_search;
    app.model_picker_just_opened = picker_just_opened;

    if toggle_show_keys {
        app.show_api_keys = !app.show_api_keys;
    }
    if reset_draft {
        app.model_draft.sync_from(&snapshot_settings);
    }
    if let Some(fb) = next_fetch_busy {
        app.model_fetch_busy = Some(fb);
    }
    if let Some(tb) = next_test_busy {
        app.provider_test_busy = Some(tb);
    }
    for (prov, sig, payload, delay) in pending_auto_fetch {
        app.schedule_model_auto_fetch(&prov, sig, payload, delay);
    }
    for act in deferred {
        app.send_action(act);
    }
}

fn with_alpha(c: egui::Color32, alpha: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

fn save_accent_btn(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    min_w: f32,
    height: f32,
) -> egui::Response {
    let fg = egui::Color32::WHITE;
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(12.8), fg);
    let w = (galley.size().x + 28.0).max(min_w);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        with_alpha(p.rose, 220)
    } else if resp.hovered() {
        with_alpha(p.rose, 240)
    } else {
        p.rose
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[allow(clippy::too_many_arguments)]
fn draw_key_and_searchable_model(
    ui: &mut Ui,
    p: &Palette,
    id_salt: &str,
    key_hint: &str,
    api_key: &mut String,
    model: &mut String,
    models: &[String],
    inner_w: f32,
    show_keys: bool,
    is_fetching: bool,
    fetch_err: Option<&str>,
    picker_open: &mut Option<String>,
    picker_search: &mut String,
    picker_just_opened: &mut bool,
    dirty: &mut bool,
) -> (bool, bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("API Key")
                .font(FontId::proportional(11.6))
                .color(p.text_muted),
        );
        if api_key.trim() == SAVED_KEY_MASK {
            status_badge(ui, "Saved (masked)", p.good, p.good_tint);
        }
        if is_fetching {
            ui.label(
                RichText::new("Loading models…")
                    .font(FontId::proportional(11.0))
                    .color(p.rose),
            );
        }
    });
    ui.add_space(3.0);
    let key_changed = secret_or_text_input(ui, p, api_key, key_hint, inner_w, show_keys).changed();
    if key_changed {
        *dirty = true;
    }
    ui.add_space(6.0);
    let opened = draw_searchable_model_picker(
        ui,
        p,
        id_salt,
        "Model",
        model,
        models,
        inner_w,
        is_fetching,
        fetch_err,
        picker_open,
        picker_search,
        picker_just_opened,
        dirty,
    );
    (key_changed, opened)
}

#[allow(clippy::too_many_arguments)]
fn draw_searchable_model_picker(
    ui: &mut Ui,
    p: &Palette,
    id_salt: &str,
    label: &str,
    model: &mut String,
    models: &[String],
    inner_w: f32,
    is_fetching: bool,
    fetch_err: Option<&str>,
    picker_open: &mut Option<String>,
    picker_search: &mut String,
    picker_just_opened: &mut bool,
    dirty: &mut bool,
) -> bool {
    let is_open = picker_open.as_deref() == Some(id_salt);
    let mut just_opened = false;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .font(FontId::proportional(11.6))
                .color(p.text_muted),
        );
        if is_fetching {
            ui.label(
                RichText::new("· Fetching models…")
                    .font(FontId::proportional(11.0))
                    .color(p.rose),
            );
        }
    });
    ui.add_space(3.0);

    // Single full-width clickable model selector box — NO extra Presets/Fetch buttons!
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(inner_w, 38.0), Sense::click());
    let bg = if resp.hovered() || is_open {
        p.hover
    } else {
        p.bg_input
    };
    let border = if is_open {
        p.rose
    } else if resp.hovered() {
        with_alpha(p.rose, 120)
    } else {
        p.border
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        bg,
        Stroke::new(if is_open { 1.3_f32 } else { 1.0_f32 }, border),
        StrokeKind::Inside,
    );

    let display = if model.trim().is_empty() {
        "Select a model…".to_string()
    } else {
        model.trim().to_string()
    };
    let text_col = if model.trim().is_empty() {
        p.text_muted
    } else {
        p.text_primary
    };
    let sel_clip = Rect::from_min_max(
        egui::pos2(rect.left() + 10.0, rect.top()),
        egui::pos2(rect.right() - 32.0, rect.bottom()),
    );
    let mut sel_job = egui::text::LayoutJob::simple_singleline(
        display,
        FontId::proportional(13.2),
        text_col,
    );
    sel_job.wrap.max_width = (sel_clip.width() - 2.0).max(20.0);
    sel_job.wrap.max_rows = 1;
    sel_job.wrap.overflow_character = Some('…');
    let sel_galley = ui.painter().layout_job(sel_job);
    ui.painter().with_clip_rect(sel_clip).galley(
        egui::pos2(rect.left() + 12.0, rect.center().y - sel_galley.size().y * 0.5),
        sel_galley,
        text_col,
    );

    // Crisp dropdown chevron on right edge
    let cx = rect.right() - 18.0;
    let cy = rect.center().y;
    let chev = if is_open {
        vec![
            egui::pos2(cx - 4.5, cy + 2.0),
            egui::pos2(cx, cy - 2.5),
            egui::pos2(cx + 4.5, cy + 2.0),
        ]
    } else {
        vec![
            egui::pos2(cx - 4.5, cy - 2.0),
            egui::pos2(cx, cy + 2.5),
            egui::pos2(cx + 4.5, cy - 2.0),
        ]
    };
    ui.painter().add(egui::Shape::line(
        chev,
        Stroke::new(1.6_f32, if is_open { p.rose } else { p.text_muted }),
    ));

    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if resp.clicked() {
        if is_open {
            *picker_open = None;
            picker_search.clear();
        } else {
            *picker_open = Some(id_salt.to_string());
            picker_search.clear();
            *picker_just_opened = true;
            just_opened = true;
        }
    }

    // Inline searchable dropdown panel
    if picker_open.as_deref() == Some(id_salt) {
        ui.add_space(4.0);
        egui::Frame::new()
            .fill(p.bg_surface)
            .stroke(Stroke::new(1.0_f32, with_alpha(p.rose, 110)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width((inner_w - 22.0).max(140.0));
                let search_w = ui.available_width();
                let sresp = styled_input(
                    ui,
                    p,
                    picker_search,
                    "Search models…",
                    search_w,
                );
                if *picker_just_opened {
                    sresp.request_focus();
                    *picker_just_opened = false;
                }

                let q = picker_search.trim().to_lowercase();
                let tokens: Vec<&str> = q.split_whitespace().collect();
                let filtered: Vec<&String> = models
                    .iter()
                    .filter(|m| {
                        if tokens.is_empty() {
                            true
                        } else {
                            let ml = m.to_lowercase();
                            tokens.iter().all(|t| ml.contains(t))
                        }
                    })
                    .collect();

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let status = if is_fetching {
                        "Fetching latest models…".to_string()
                    } else if filtered.len() == models.len() {
                        format!("{} models", models.len())
                    } else {
                        format!("{} of {} models", filtered.len(), models.len())
                    };
                    ui.label(
                        RichText::new(status)
                            .font(FontId::proportional(10.8))
                            .color(if is_fetching { p.rose } else { p.text_muted }),
                    );
                    if let Some(err) = fetch_err {
                        ui.label(
                            RichText::new(format!("· {err}"))
                                .font(FontId::proportional(10.8))
                                .color(p.warn),
                        );
                    }
                });
                ui.add_space(4.0);

                let mut chosen: Option<String> = None;
                let exact_match = !picker_search.trim().is_empty()
                    && models
                        .iter()
                        .any(|m| m.eq_ignore_ascii_case(picker_search.trim()));

                egui::ScrollArea::vertical()
                    .id_salt(("model_picker_scroll", id_salt))
                    .max_height(210.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if !picker_search.trim().is_empty() && !exact_match {
                            let custom_val = picker_search.trim().to_string();
                            let (cr, cresp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 30.0),
                                Sense::click(),
                            );
                            if cresp.hovered() {
                                ui.painter()
                                    .rect_filled(cr, CornerRadius::same(7), p.rose_tint);
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let custom_clip = Rect::from_min_max(
                                egui::pos2(cr.left() + 8.0, cr.top()),
                                egui::pos2(cr.right() - 8.0, cr.bottom()),
                            );
                            let mut cjob = egui::text::LayoutJob::simple_singleline(
                                format!("Use \"{custom_val}\""),
                                FontId::proportional(12.4),
                                p.rose,
                            );
                            cjob.wrap.max_width = (custom_clip.width() - 2.0).max(20.0);
                            cjob.wrap.max_rows = 1;
                            cjob.wrap.overflow_character = Some('…');
                            let cgalley = ui.painter().layout_job(cjob);
                            ui.painter().with_clip_rect(custom_clip).galley(
                                egui::pos2(cr.left() + 10.0, cr.center().y - cgalley.size().y * 0.5),
                                cgalley,
                                p.rose,
                            );
                            if cresp.clicked() {
                                chosen = Some(custom_val);
                            }
                        }

                        if filtered.is_empty() && picker_search.trim().is_empty() {
                            ui.label(
                                RichText::new("No models loaded yet — enter an API key above.")
                                    .font(FontId::proportional(11.8))
                                    .color(p.text_muted),
                            );
                        }

                        for m in filtered.iter().take(250) {
                            let active = m.as_str() == model.as_str();
                            let (mr, mresp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 29.0),
                                Sense::click(),
                            );
                            if active || mresp.hovered() {
                                ui.painter().rect_filled(
                                    mr,
                                    CornerRadius::same(7),
                                    if active { p.rose_tint } else { p.hover },
                                );
                            }
                            if mresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let right_reserve = if active { 54.0 } else { 10.0 };
                            let mclip = Rect::from_min_max(
                                egui::pos2(mr.left() + 8.0, mr.top()),
                                egui::pos2(mr.right() - right_reserve, mr.bottom()),
                            );
                            let mcol = if active { p.rose } else { p.text_primary };
                            let mut mjob = egui::text::LayoutJob::simple_singleline(
                                m.as_str().to_string(),
                                FontId::proportional(12.4),
                                mcol,
                            );
                            mjob.wrap.max_width = (mclip.width() - 2.0).max(20.0);
                            mjob.wrap.max_rows = 1;
                            mjob.wrap.overflow_character = Some('…');
                            let mgalley = ui.painter().layout_job(mjob);
                            ui.painter().with_clip_rect(mclip).galley(
                                egui::pos2(mr.left() + 10.0, mr.center().y - mgalley.size().y * 0.5),
                                mgalley,
                                mcol,
                            );
                            if active {
                                ui.painter().text(
                                    egui::pos2(mr.right() - 10.0, mr.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    "Active",
                                    FontId::proportional(10.5),
                                    p.rose,
                                );
                            }
                            if mresp.clicked() {
                                chosen = Some((*m).clone());
                            }
                        }
                        if filtered.len() > 250 {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "Showing first 250 of {} — type to narrow results.",
                                    filtered.len()
                                ))
                                .font(FontId::proportional(10.8))
                                .color(p.text_muted),
                            );
                        }
                    });

                if let Some(val) = chosen {
                    if *model != val {
                        *model = val;
                        *dirty = true;
                    }
                    *picker_open = None;
                    picker_search.clear();
                }
            });
    }

    just_opened
}

fn draw_role_routing_card(app: &mut RoseApp, ui: &mut Ui, p: &Palette, card_w: f32) {
    let d = &app.model_draft;
    let oc_cli_ready = app.provider_status.opencode_cli.installed;
    let cx_cli_ready =
        app.provider_status.codex_cli.installed && app.provider_status.codex_cli.auth_found;
    let or_ready = app.provider_status.openrouter.has_key || !d.openrouter_api_key.trim().is_empty();
    let merc_ready = !d.inception_api_key.trim().is_empty();
    let gem_ready = !d.api_key.trim().is_empty();
    let oc_api_ready = app.provider_status.opencode.has_key || !d.opencode_api_key.trim().is_empty();
    let oa_ready = app.provider_status.openai.has_key || !d.openai_api_key.trim().is_empty();

    let or_model = if d.openrouter_model.trim().is_empty() {
        "openai/gpt-5-mini".to_string()
    } else {
        d.openrouter_model.trim().to_string()
    };
    let merc_model = if d.inception_model_id.trim().is_empty() {
        "mercury-3".to_string()
    } else {
        d.inception_model_id.trim().to_string()
    };
    let gem_model = if d.gemini_text_model.trim().is_empty() {
        "gemini-2.5-flash".to_string()
    } else {
        d.gemini_text_model.trim().to_string()
    };
    let oc_api_model = if d.opencode_model.trim().is_empty() {
        "gpt-5-codex".to_string()
    } else {
        d.opencode_model.trim().to_string()
    };
    let oa_model = if d.openai_model.trim().is_empty() {
        "gpt-5-mini".to_string()
    } else {
        d.openai_model.trim().to_string()
    };
    let cx_cli_model = if d.codex_cli_model.trim().is_empty() {
        app.provider_status.codex_cli.default_model.clone()
    } else {
        d.codex_cli_model.trim().to_string()
    };
    let oc_cli_model = d.opencode_cli_model.trim().to_string();

    let get_fetched = |id: &str, extra: &[String]| -> Vec<String> {
        if let Some(list) = app.fetched_models.get(id) {
            list.clone()
        } else {
            extra.to_vec()
        }
    };

    let or_list = merge_unique(
        &[or_model.clone()],
        &merge_unique(
            &merge_unique(
                &get_fetched("openrouter", &app.extra_openrouter_models),
                &app.provider_status.openrouter.models,
            ),
            &[
                "openai/gpt-5-mini".to_string(),
                "openai/gpt-5".to_string(),
                "openai/gpt-5-codex".to_string(),
                "anthropic/claude-sonnet-4.5".to_string(),
                "deepseek/deepseek-chat-v3-0324:free".to_string(),
                "qwen/qwen3-coder:free".to_string(),
            ],
        ),
    );
    let merc_list = merge_unique(
        &[merc_model.clone(), "mercury-3".to_string(), "mercury-2.5".to_string(), "mercury-2".to_string()],
        &merge_unique(
            &get_fetched("mercury", &app.extra_inception_models),
            &app.snapshot.discovered_inception_models,
        ),
    );
    let gem_list = merge_unique(
        &[gem_model.clone(), "gemini-2.5-flash".to_string(), "gemini-2.5-flash-lite".to_string()],
        &get_fetched("gemini", &[]),
    );
    let cx_list = merge_unique(
        &[app.provider_status.codex_cli.default_model.clone()],
        &app.provider_status.codex_cli.models,
    );
    let oc_cli_list = app.provider_status.opencode_cli.models.clone();
    let oc_api_list = merge_unique(&[oc_api_model.clone()], &app.provider_status.opencode.models);
    let oa_list = merge_unique(&[oa_model.clone()], &app.provider_status.openai.models);

    struct RoleProvEntry<'a> {
        id: &'a str,
        name: &'a str,
        model: String,
        ready: bool,
        agent_only: bool,
    }
    let catalog = vec![
        RoleProvEntry { id: "openrouter", name: "OpenRouter", model: or_model.clone(), ready: or_ready, agent_only: false },
        RoleProvEntry { id: "mercury", name: "Mercury", model: merc_model.clone(), ready: merc_ready, agent_only: false },
        RoleProvEntry { id: "gemini_flash", name: "Gemini", model: gem_model.clone(), ready: gem_ready, agent_only: false },
        RoleProvEntry {
            id: "codex_cli",
            name: "Codex CLI",
            model: if cx_cli_model.is_empty() { "default".to_string() } else { cx_cli_model.clone() },
            ready: cx_cli_ready,
            agent_only: false,
        },
        RoleProvEntry {
            id: "opencode_cli",
            name: "OpenCode CLI",
            model: if oc_cli_model.is_empty() { "default".to_string() } else { oc_cli_model.clone() },
            ready: oc_cli_ready,
            agent_only: false,
        },
        RoleProvEntry { id: "opencode", name: "OpenCode API", model: oc_api_model.clone(), ready: oc_api_ready, agent_only: false },
        RoleProvEntry { id: "openai", name: "OpenAI API", model: oa_model.clone(), ready: oa_ready, agent_only: false },
        RoleProvEntry { id: "hermes", name: "Hermes Agent", model: "local".to_string(), ready: true, agent_only: true },
        RoleProvEntry { id: "local_heuristic", name: "Local Heuristic", model: "built-in".to_string(), ready: true, agent_only: false },
    ];

    let configured_summary: Vec<(&str, String)> = catalog
        .iter()
        .filter(|e| e.ready && e.id != "hermes" && e.id != "local_heuristic")
        .map(|e| (e.name, e.model.clone()))
        .collect();

    let mut save_patches: Vec<(serde_json::Value, String)> = Vec::new();
    let mut pending_auto_fetch: Vec<(String, String, serde_json::Value, std::time::Duration)> = Vec::new();
    let mut picker_open = app.model_picker_open.clone();
    let mut picker_search = app.model_picker_search.clone();
    let mut picker_just_opened = app.model_picker_just_opened;
    let fetch_busy_set = app.model_fetch_busy_set.clone();
    let fetch_errors = app.model_fetch_errors.clone();

    card_frame(p).show(ui, |ui| {
        ui.set_width(card_w);
        section_label(ui, p, "Agent & judge role routing");
        ui.add_space(4.0);
        ui.label(
            RichText::new("Select a configured provider & model for each multi-agent role (changes save immediately).")
                .font(FontId::proportional(11.6))
                .color(p.text_muted),
        );

        // Configured providers summary chips so every ready provider + its model is visible at a glance
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            if configured_summary.is_empty() {
                status_badge(ui, "Add an API key in Models & API first", p.warn, p.warn_tint);
            } else {
                for (name, mdl) in &configured_summary {
                    status_badge(ui, &format!("● {name}: {mdl}"), p.good, p.good_tint);
                }
            }
        });
        ui.add_space(12.0);

        let role_defs = [
            ("Judge / Verifier", "judge_model", false),
            ("Coding Agent", "coding_model", true),
            ("Research Agent", "research_model", true),
            ("Review / Audit", "review_model", false),
        ];

        for (role_label, field, allow_hermes) in role_defs {
            let current = match field {
                "judge_model" => app.model_draft.judge_model.clone(),
                "coding_model" => app.model_draft.coding_model.clone(),
                "research_model" => app.model_draft.research_model.clone(),
                _ => app.model_draft.review_model.clone(),
            };

            let short_disp = |id: &str| -> String {
                if id == "auto" {
                    return "Auto (Best ready)".to_string();
                }
                if let Some(e) = catalog.iter().find(|c| c.id == id) {
                    if e.ready {
                        format!("{} · {}", e.name, e.model)
                    } else {
                        format!("{} (Not configured)", e.name)
                    }
                } else {
                    id.to_string()
                }
            };

            let mut next = current.clone();
            let stacked = card_w < 680.0;

            egui::Frame::new()
                .fill(p.bg_elevated)
                .stroke(Stroke::new(1.0_f32, p.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width((card_w - 26.0).max(160.0));
                    let row_w = ui.available_width();

                    let draw_provider_combo = |ui: &mut Ui, w: f32, next_ref: &mut String| {
                        egui::ComboBox::from_id_salt(("role_route", field))
                            .selected_text(short_disp(next_ref))
                            .width(w)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(next_ref, "auto".to_string(), "Auto (Best ready)");
                                let ready_items: Vec<&RoleProvEntry> = catalog
                                    .iter()
                                    .filter(|e| e.ready && (!e.agent_only || allow_hermes))
                                    .collect();
                                if !ready_items.is_empty() {
                                    ui.separator();
                                    ui.label(
                                        RichText::new("Configured")
                                            .font(FontId::proportional(10.5))
                                            .color(p.good),
                                    );
                                    for e in ready_items {
                                        let txt = format!("{} · {}", e.name, e.model);
                                        ui.selectable_value(next_ref, e.id.to_string(), txt);
                                    }
                                }
                                let unready_items: Vec<&RoleProvEntry> = catalog
                                    .iter()
                                    .filter(|e| !e.ready && (!e.agent_only || allow_hermes))
                                    .collect();
                                if !unready_items.is_empty() {
                                    ui.separator();
                                    ui.label(
                                        RichText::new("Not configured")
                                            .font(FontId::proportional(10.5))
                                            .color(p.text_muted),
                                    );
                                    for e in unready_items {
                                        let txt = format!("{} (no key / off)", e.name);
                                        ui.selectable_value(next_ref, e.id.to_string(), txt);
                                    }
                                }
                            });
                    };

                    if stacked {
                        ui.label(
                            RichText::new(role_label)
                                .font(FontId::proportional(13.0))
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(4.0);
                        draw_provider_combo(ui, row_w, &mut next);
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(role_label)
                                    .font(FontId::proportional(13.0))
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                draw_provider_combo(ui, (row_w * 0.56).clamp(240.0, 380.0), &mut next);
                            });
                        });
                    }

                    // Show & allow changing the exact configured model for the selected provider!
                    let (model_field_opt, fetch_prov_opt, mut model_val, model_choices) =
                        match next.as_str() {
                            "openrouter" => (
                                Some("openrouter_model"),
                                Some(("openrouter", app.model_draft.openrouter_api_key.trim().to_string())),
                                app.model_draft.openrouter_model.clone(),
                                or_list.clone(),
                            ),
                            "mercury" => (
                                Some("inception_model_id"),
                                Some(("mercury", app.model_draft.inception_api_key.trim().to_string())),
                                app.model_draft.inception_model_id.clone(),
                                merc_list.clone(),
                            ),
                            "gemini_flash" => (
                                Some("gemini_text_model"),
                                Some(("gemini", app.model_draft.api_key.trim().to_string())),
                                app.model_draft.gemini_text_model.clone(),
                                gem_list.clone(),
                            ),
                            "codex_cli" => (
                                Some("codex_cli_model"),
                                None,
                                app.model_draft.codex_cli_model.clone(),
                                cx_list.clone(),
                            ),
                            "opencode_cli" => (
                                Some("opencode_cli_model"),
                                None,
                                app.model_draft.opencode_cli_model.clone(),
                                oc_cli_list.clone(),
                            ),
                            "opencode" => (
                                Some("opencode_model"),
                                None,
                                app.model_draft.opencode_model.clone(),
                                oc_api_list.clone(),
                            ),
                            "openai" => (
                                Some("openai_model"),
                                None,
                                app.model_draft.openai_model.clone(),
                                oa_list.clone(),
                            ),
                            _ => (None, None, String::new(), Vec::new()),
                        };

                    if let Some(mfield) = model_field_opt {
                        ui.add_space(6.0);
                        let picker_id = format!("role_{field}_{next}");
                        let fetch_key = fetch_prov_opt.as_ref().map(|(k, _)| *k);
                        let is_fetching = fetch_key
                            .map(|k| fetch_busy_set.contains(k))
                            .unwrap_or(false);
                        let fetch_err = fetch_key
                            .and_then(|k| fetch_errors.get(k))
                            .map(|s| s.as_str());
                        let mut dummy_dirty = false;
                        let prev_model = model_val.clone();
                        let opened = draw_searchable_model_picker(
                            ui,
                            p,
                            &picker_id,
                            "Model for this provider",
                            &mut model_val,
                            &model_choices,
                            row_w,
                            is_fetching,
                            fetch_err,
                            &mut picker_open,
                            &mut picker_search,
                            &mut picker_just_opened,
                            &mut dummy_dirty,
                        );
                        if opened {
                            if let Some((fp, key)) = fetch_prov_opt {
                                if fp == "openrouter" || key == SAVED_KEY_MASK || key.len() >= 8 {
                                    pending_auto_fetch.push((
                                        fp.to_string(),
                                        if key.is_empty() { "__open__".to_string() } else { key.clone() },
                                        serde_json::json!({ "provider": fp, "apiKey": key }),
                                        std::time::Duration::from_millis(10),
                                    ));
                                }
                            }
                        }
                        if dummy_dirty && model_val != prev_model {
                            match mfield {
                                "openrouter_model" => app.model_draft.openrouter_model = model_val.clone(),
                                "inception_model_id" => app.model_draft.inception_model_id = model_val.clone(),
                                "gemini_text_model" => app.model_draft.gemini_text_model = model_val.clone(),
                                "codex_cli_model" => app.model_draft.codex_cli_model = model_val.clone(),
                                "opencode_cli_model" => app.model_draft.opencode_cli_model = model_val.clone(),
                                "opencode_model" => app.model_draft.opencode_model = model_val.clone(),
                                "openai_model" => app.model_draft.openai_model = model_val.clone(),
                                _ => {}
                            }
                            let mut m = serde_json::Map::new();
                            m.insert(mfield.to_string(), serde_json::Value::String(model_val.clone()));
                            save_patches.push((
                                serde_json::Value::Object(m),
                                format!("{role_label} model → {model_val}"),
                            ));
                        }
                    } else if next == "auto" {
                        ui.add_space(4.0);
                        let auto_txt = if let Some((name, mdl)) = configured_summary.first() {
                            format!("Uses best ready provider (currently {name} · {mdl})")
                        } else {
                            "Uses best available free/local provider".to_string()
                        };
                        ui.label(
                            RichText::new(auto_txt)
                                .font(FontId::proportional(11.2))
                                .color(p.text_muted),
                        );
                    }
                });

            if next != current {
                match field {
                    "judge_model" => app.model_draft.judge_model = next.clone(),
                    "coding_model" => app.model_draft.coding_model = next.clone(),
                    "research_model" => app.model_draft.research_model = next.clone(),
                    _ => app.model_draft.review_model = next.clone(),
                }
                let mut m = serde_json::Map::new();
                m.insert(field.to_string(), serde_json::Value::String(next.clone()));
                save_patches.push((
                    serde_json::Value::Object(m),
                    format!("{role_label} → {next}"),
                ));
            }
            ui.add_space(7.0);
        }
    });

    app.model_picker_open = picker_open;
    app.model_picker_search = picker_search;
    app.model_picker_just_opened = picker_just_opened;

    for (prov, sig, payload, delay) in pending_auto_fetch {
        app.schedule_model_auto_fetch(&prov, sig, payload, delay);
    }
    for (patch, toast) in save_patches {
        app.send_action(Action::PatchSettings { patch, toast });
    }
}
