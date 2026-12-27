use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

use crate::app::{Action, Page, RoseApp};
use crate::icons::{self, Icon};
use crate::models::{normalize_epoch_sec, relative_time};
use crate::orb::paint_rose_orb;
use crate::views::card_frame;

pub fn draw_dashboard(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    let time = ui.input(|i| i.time);
    let voice_active = app.is_voice_active();
    let voice_pending = app.voice_pending.map(|(t, _)| t);

    let (focused, minimized) = ui.ctx().input(|i| (i.focused, i.viewport().minimized.unwrap_or(false)));
    if !minimized {
        if voice_active || voice_pending.is_some() || app.orb_energy > 0.01 {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
        } else if focused {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    let avail_w = (ui.available_width() - 12.0).max(260.0);
    let orb_w = avail_w.min(820.0);
    let orb_h = if avail_w < 540.0 || ui.available_height() < 680.0 { 132.0 } else { 166.0 };

    egui::ScrollArea::vertical()
        .id_salt("dashboard_scroll")
        .show(ui, |ui| {
            ui.set_width(avail_w);
            ui.vertical_centered(|ui| {
                // Glowing Rose Wave Orb (smoothly ramps energy!)
                let (orb_rect, _) = ui.allocate_exact_size(Vec2::new(orb_w, orb_h), Sense::hover());
                paint_rose_orb(ui.painter(), orb_rect, time, app.orb_energy);

                ui.add_space(2.0);

                // "How can I help you?" centered cleanly with rose-pink "?"
                let sz = if avail_w < 540.0 { 28.0 } else { 38.0 };
                let heading_w = if avail_w < 540.0 { 268.0 } else { 355.0 };
                let (h_rect, _) = ui.allocate_exact_size(Vec2::new(heading_w, sz + 12.0), Sense::hover());
                let main_galley = ui.painter().layout_no_wrap(
                    "How can I help you".to_string(),
                    FontId::proportional(sz),
                    p.text_primary,
                );
                let q_galley = ui.painter().layout_no_wrap(
                    "?".to_string(),
                    FontId::proportional(sz),
                    p.rose,
                );
                let total_w = main_galley.size().x + q_galley.size().x;
                let start_x = h_rect.center().x - total_w * 0.5;
                let top_y = h_rect.center().y - main_galley.size().y * 0.5;
                let q_x = start_x + main_galley.size().x;
                ui.painter().galley(egui::pos2(start_x, top_y), main_galley, p.text_primary);
                ui.painter().galley(egui::pos2(q_x, top_y), q_galley, p.rose);

                ui.add_space(20.0);

                // Central rounded composer box
                let box_w = avail_w.min(720.0);
                egui::Frame::new()
                    .fill(p.bg_surface)
                    .stroke(Stroke::new(1.0_f32, p.border))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(18, 15))
                    .show(ui, |ui| {
                        ui.set_width((box_w - 38.0).max(240.0));
                        let te = egui::TextEdit::multiline(&mut app.draft)
                            .hint_text("Ask Rose anything or give a command...")
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .frame(false)
                            .font(FontId::proportional(14.5));
                        let resp = ui.add(te);
                        if resp.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            app.submit_chat();
                        }

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if avail_w >= 600.0 {
                            // Crisp vector camera button
                            let (cam_r, cam_resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
                            ui.painter().rect(
                                cam_r,
                                CornerRadius::same(9),
                                if cam_resp.hovered() { p.hover } else { p.bg_elevated },
                                Stroke::new(1.0_f32, p.border),
                                egui::StrokeKind::Inside,
                            );
                            icons::draw(ui.painter(), cam_r.shrink(8.0), Icon::Camera, p.text_secondary);
                            if cam_resp.on_hover_text("Capture screen").clicked() {
                                app.send_action(Action::CaptureScreenshot(app.snapshot.workspace_root.clone()));
                            }

                            ui.add_space(8.0);
                            let (sp_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            icons::draw(ui.painter(), sp_r, Icon::Sparkle, p.rose);

                            // Model dropdown
                            let cur_model = app
                                .snapshot
                                .settings
                                .get("model_id")
                                .and_then(|v| v.as_str())
                                .unwrap_or("gemini-4-live")
                                .to_string();
                            let mut models = vec![cur_model.clone()];
                            for m in &app.snapshot.discovered_models {
                                if !models.contains(m) {
                                    models.push(m.clone());
                                }
                            }
                            let mut selected = cur_model.clone();
                            egui::ComboBox::from_id_salt("dash_model_combo")
                                .selected_text(
                                    RichText::new(&selected)
                                        .font(FontId::proportional(13.0))
                                        .color(p.text_secondary),
                                )
                                .show_ui(ui, |ui| {
                                    for m in &models {
                                        ui.selectable_value(&mut selected, m.clone(), m);
                                    }
                                });
                            if selected != cur_model {
                                app.send_action(Action::SetModel(selected));
                            }

                            // Active backend text provider pill — click to configure in Settings
                            if avail_w >= 640.0 {
                                ui.add_space(6.0);
                                let text_prov = app
                                    .snapshot
                                    .settings
                                    .get("non_voice_provider")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("mercury");
                                let prov_lbl = format!("Text: {text_prov}");
                                let pg = ui.painter().layout_no_wrap(
                                    prov_lbl,
                                    FontId::proportional(11.6),
                                    p.text_secondary,
                                );
                                let pw = (pg.size().x + 18.0).max(76.0);
                                let (pr, presp) = ui.allocate_exact_size(Vec2::new(pw, 28.0), Sense::click());
                                ui.painter().rect(
                                    pr,
                                    CornerRadius::same(8),
                                    if presp.hovered() { p.rose_tint } else { p.bg_elevated },
                                    Stroke::new(1.0_f32, p.border),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().galley(
                                    egui::pos2(
                                        pr.center().x - pg.size().x * 0.5,
                                        pr.center().y - pg.size().y * 0.5,
                                    ),
                                    pg,
                                    if presp.hovered() { p.rose } else { p.text_secondary },
                                );
                                if presp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if presp
                                    .on_hover_text("Configure backend text brain provider, model & API keys in Settings")
                                    .clicked()
                                {
                                    app.settings_tab = 1;
                                    app.page = Page::Settings;
                                }
                            }

                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                // Crisp vector Send button ↑
                                let can_send = !app.draft.trim().is_empty();
                                let (sr, sresp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                                let sfill = if can_send { p.rose } else { p.bg_elevated };
                                let sfg = if can_send { Color32::WHITE } else { p.text_muted };
                                ui.painter().rect_filled(sr, CornerRadius::same(10), sfill);
                                icons::draw(ui.painter(), sr.shrink(9.0), Icon::SendUp, sfg);
                                if can_send && sresp.on_hover_text("Send message").clicked() {
                                    app.submit_chat();
                                }

                                ui.add_space(10.0);

                                // Silky-smooth shared Start/Stop voice pill
                                let vresp = crate::views::voice_pill_button(
                                    ui,
                                    &p,
                                    voice_active,
                                    voice_pending,
                                    36.0,
                                );
                                if vresp.clicked() {
                                    app.request_toggle_voice();
                                }

                                ui.add_space(8.0);

                                // Always-listening Wake ON/OFF pill
                                let wake_on = app.snapshot.wake_armed
                                    && app.snapshot.settings.get("local_mic_input").and_then(|v| v.as_bool()).unwrap_or(false)
                                    && app.snapshot.settings.get("wake_word_enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                                let wake_fg = if wake_on { p.good } else { p.text_muted };
                                let wake_bg = if wake_on { p.good_tint } else { p.bg_elevated };
                                let wake_lbl = if wake_on { "Wake ON" } else { "Wake OFF" };
                                let (wr, wresp) = ui.allocate_exact_size(Vec2::new(96.0, 36.0), Sense::click());
                                ui.painter().rect(
                                    wr,
                                    CornerRadius::same(10),
                                    if wresp.hovered() { p.hover } else { wake_bg },
                                    Stroke::new(
                                        1.0_f32,
                                        if wake_on {
                                            Color32::from_rgba_unmultiplied(p.good.r(), p.good.g(), p.good.b(), 80)
                                        } else {
                                            p.border
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                ui.painter().circle_filled(
                                    egui::pos2(wr.left() + 14.0, wr.center().y),
                                    3.6,
                                    wake_fg,
                                );
                                ui.painter().text(
                                    egui::pos2(wr.left() + 26.0, wr.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    wake_lbl,
                                    FontId::proportional(12.2),
                                    wake_fg,
                                );
                                if wresp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if wresp
                                    .on_hover_text("Toggle always-listening PC mic wake word (Hey Rose / Hey Jarvis)")
                                    .clicked()
                                {
                                    app.send_action(Action::SetAlwaysWake(!wake_on));
                                }
                            });
                        });
                    });

                ui.add_space(16.0);

                // 4 Quick chips with crisp vector icons (exact photo!)
                let chips = [
                    (Icon::Scan, "Check screen", "Check my screen and describe what's open."),
                    (Icon::Globe, "Web research", "Research this topic and include sources: "),
                    (Icon::Code, "Write code", "Help me write code for "),
                    (Icon::Folder, "Organize files", "Help me organize the files in "),
                ];
                let cols = if avail_w >= 560.0 { 4 } else { 2 };
                for row in chips.chunks(cols) {
                    ui.horizontal(|ui| {
                    let total_cw = cols as f32 * 138.0 - 10.0;
                    let pad = ((ui.available_width() - total_cw) * 0.5).max(0.0);
                    ui.add_space(pad);
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for &(ic, label, prompt) in row {
                        let (cr, cresp) = ui.allocate_exact_size(Vec2::new(128.0, 34.0), Sense::click());
                        ui.painter().rect(
                            cr,
                            CornerRadius::same(99),
                            if cresp.hovered() { p.hover } else { p.bg_surface },
                            Stroke::new(1.0_f32, p.border),
                            egui::StrokeKind::Inside,
                        );
                        let ir = Rect::from_center_size(egui::pos2(cr.left() + 18.0, cr.center().y), Vec2::splat(15.0));
                        icons::draw(ui.painter(), ir, ic, p.text_secondary);
                        ui.painter().text(
                            egui::pos2(cr.left() + 32.0, cr.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(12.5),
                            if cresp.hovered() { p.text_primary } else { p.text_secondary },
                        );
                        if cresp.clicked() {
                            app.draft = prompt.to_string();
                        }
                    }
                    });
                }
            });

            ui.add_space(20.0);

            // Bottom 2-column grid — FIXED vertical card layout so nothing overflows!
            let two_col = avail_w >= 680.0;
            if two_col {
                let gap = 16.0;
                let left_w = ((avail_w - gap) * 0.58).floor();
                let right_w = (avail_w - gap - left_w).floor();
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    ui.allocate_ui_with_layout(Vec2::new(left_w, 224.0), Layout::top_down(Align::Min), |ui| {
                        draw_recent_activity(app, ui, left_w);
                    });
                    ui.allocate_ui_with_layout(Vec2::new(right_w, 224.0), Layout::top_down(Align::Min), |ui| {
                        draw_system_status(app, ui, right_w);
                    });
                });
            } else {
                draw_recent_activity(app, ui, avail_w);
                ui.add_space(12.0);
                draw_system_status(app, ui, avail_w);
            }
            ui.add_space(16.0);
        });
}

fn draw_recent_activity(app: &mut RoseApp, ui: &mut Ui, width: f32) {
    let p = app.theme.palette();
    card_frame(&p).show(ui, |ui| {
        let inner_w = (width - 34.0).max(200.0);
        ui.set_width(inner_w);
        ui.set_min_height(190.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw(ui.painter(), ir, Icon::Activity, p.text_secondary);
                ui.label(
                    RichText::new("Recent activity")
                        .font(FontId::proportional(14.5))
                        .strong()
                        .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (ar, aresp) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::click());
                    icons::draw(ui.painter(), ar, Icon::ArrowRight, p.text_muted);
                    let lbl = ui.add(
                        egui::Label::new(
                            RichText::new("Commands")
                                .font(FontId::proportional(12.2))
                                .color(p.text_muted),
                        )
                        .sense(Sense::click()),
                    );
                    if aresp.clicked() || lbl.clicked() {
                        app.page = Page::Tools;
                    }
                });
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            let mut rows: Vec<(String, String, f64, Icon)> = Vec::new();
            for c in app.snapshot.commands.iter().rev().take(4) {
                rows.push((
                    c.tool.replace('_', " "),
                    c.status.clone(),
                    c.at_ms.unwrap_or(0.0) / 1000.0,
                    if c.tool.starts_with("browser") { Icon::Globe } else { Icon::Wrench },
                ));
            }
            for t in app.snapshot.tasks.iter().take(4) {
                rows.push((t.title.clone(), t.state.clone(), normalize_epoch_sec(t.started_at), Icon::Tasks));
            }
            rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
            rows.truncate(4);

            if rows.is_empty() {
                ui.add_space(34.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Tasks and commands will appear here.").color(p.text_muted));
                });
            } else {
                for (title, status, ts, icon) in rows {
                    let (rr, _) = ui.allocate_exact_size(Vec2::new(inner_w, 30.0), Sense::hover());
                    let ir = Rect::from_center_size(egui::pos2(rr.left() + 10.0, rr.center().y), Vec2::splat(15.0));
                    icons::draw(ui.painter(), ir, icon, p.text_muted);

                    let max_chars = ((inner_w - 190.0) / 7.2).max(16.0) as usize;
                    let short: String = if title.chars().count() > max_chars {
                        format!("{}…", title.chars().take(max_chars - 1).collect::<String>())
                    } else {
                        title
                    };
                    ui.painter().text(
                        egui::pos2(rr.left() + 28.0, rr.center().y),
                        egui::Align2::LEFT_CENTER,
                        short,
                        FontId::proportional(12.8),
                        p.text_secondary,
                    );

                    // Time (far right)
                    let ago = relative_time(ts);
                    ui.painter().text(
                        egui::pos2(rr.right() - 2.0, rr.center().y),
                        egui::Align2::RIGHT_CENTER,
                        ago,
                        FontId::proportional(11.0),
                        p.text_muted,
                    );

                    // Status pill (cleanly left of time, zero overlap!)
                    let (lbl, col, bg) = match status.as_str() {
                        "ok" | "completed" | "answered" => ("Completed", p.good, p.good_tint),
                        "running" => ("Running", p.rose, p.rose_tint),
                        "interrupted" => ("Interrupted", p.warn, p.warn_tint),
                        "failed" | "blocked" => ("Failed", p.bad, p.bad_tint),
                        "cancelled" => ("Cancelled", p.text_muted, p.hover),
                        other => (other, p.text_secondary, p.hover),
                    };
                    let pill_rect = Rect::from_center_size(
                        egui::pos2(rr.right() - 92.0, rr.center().y),
                        Vec2::new(76.0, 22.0),
                    );
                    ui.painter().rect_filled(pill_rect, CornerRadius::same(6), bg);
                    ui.painter().text(
                        pill_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        lbl,
                        FontId::proportional(10.8),
                        col,
                    );
                    ui.add_space(4.0);
                }
            }
        });
    });
}

fn draw_system_status(app: &mut RoseApp, ui: &mut Ui, width: f32) {
    let p = app.theme.palette();
    card_frame(&p).show(ui, |ui| {
        let inner_w = (width - 34.0).max(200.0);
        ui.set_width(inner_w);
        ui.set_min_height(190.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw(ui.painter(), ir, Icon::Monitor, p.text_secondary);
                ui.label(
                    RichText::new("System status")
                        .font(FontId::proportional(14.5))
                        .strong()
                        .color(p.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let col = if app.online { p.good } else { p.warn };
                    let txt = if app.online { "Online" } else { "Offline" };
                    ui.label(RichText::new(txt).font(FontId::proportional(12.2)).color(col));
                    let (dot_r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                    ui.painter().circle_filled(dot_r.center(), 3.6, col);
                });
            });

            ui.add_space(12.0);

            let bar_w = ((inner_w - 18.0) * 0.5).max(80.0);
            let cpu = app.snapshot.telemetry.cpu_percent;
            let ram = app.snapshot.telemetry.ram_percent;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                draw_metric_bar(ui, Icon::Cpu, "CPU", cpu, app.online, p.rose, &p, bar_w);
                draw_metric_bar(ui, Icon::Ram, "RAM", ram, app.online, p.ram_bar, &p, bar_w);
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(8.0);

            let ext_ok = app.snapshot.extension_bridge.connected;
            info_row(
                ui,
                inner_w,
                Icon::Globe,
                "Chrome extension",
                if ext_ok { "Connected" } else { "Offline" },
                if ext_ok { p.good } else { p.text_muted },
                &p,
                || app.page = Page::Tools,
            );
            let enabled_jobs = app.snapshot.cron_jobs.iter().filter(|j| j.enabled != 0).count();
            info_row(
                ui,
                inner_w,
                Icon::Clock,
                "Automations",
                &format!("{enabled_jobs} enabled"),
                p.text_muted,
                &p,
                || app.page = Page::Automations,
            );
            info_row(
                ui,
                inner_w,
                Icon::Folder,
                "Workspace folder",
                "Open",
                p.text_muted,
                &p,
                || app.open_workspace(),
            );
        });
    });
}

fn draw_metric_bar(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    value: f32,
    online: bool,
    bar_col: Color32,
    p: &crate::theme::Palette,
    width: f32,
) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
            icons::draw(ui.painter(), ir, icon, p.text_muted);
            ui.label(RichText::new(label).font(FontId::proportional(12.2)).color(p.text_secondary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let txt = if online { format!("{}%", value.round() as i32) } else { "—".to_string() };
                ui.label(
                    RichText::new(txt)
                        .font(FontId::proportional(12.5))
                        .strong()
                        .color(p.text_primary),
                );
            });
        });
        ui.add_space(4.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 4.5), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(99), p.hover);
        let frac = if online { (value / 100.0).clamp(0.0, 1.0) } else { 0.0 };
        if frac > 0.0 {
            let fill_rect = Rect::from_min_size(rect.min, Vec2::new(width * frac, rect.height()));
            ui.painter().rect_filled(fill_rect, CornerRadius::same(99), bar_col);
        }
    });
}

fn info_row(
    ui: &mut Ui,
    width: f32,
    icon: Icon,
    left: &str,
    right: &str,
    right_col: Color32,
    p: &crate::theme::Palette,
    on_click: impl FnOnce(),
) {
    let (rr, resp) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rr, CornerRadius::same(7), p.hover);
    }
    let ir = Rect::from_center_size(egui::pos2(rr.left() + 10.0, rr.center().y), Vec2::splat(15.0));
    icons::draw(ui.painter(), ir, icon, p.text_muted);
    ui.painter().text(
        egui::pos2(rr.left() + 28.0, rr.center().y),
        egui::Align2::LEFT_CENTER,
        left,
        FontId::proportional(12.8),
        p.text_secondary,
    );
    ui.painter().text(
        egui::pos2(rr.right() - 18.0, rr.center().y),
        egui::Align2::RIGHT_CENTER,
        right,
        FontId::proportional(12.3),
        right_col,
    );
    let cr = Rect::from_center_size(egui::pos2(rr.right() - 8.0, rr.center().y), Vec2::splat(12.0));
    icons::draw(ui.painter(), cr, Icon::ChevronRight, p.text_muted);
    if resp.clicked() {
        on_click();
    }
}
