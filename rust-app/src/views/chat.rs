use egui::{
    Align, Color32, CornerRadius, CursorIcon, FontId, Layout, Margin, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::app::{Action, RoseApp};
use crate::icons::{self, Icon};
use crate::views::{card_frame, ghost_btn, status_badge, voice_pill_button};

pub fn draw_chat(app: &mut RoseApp, ui: &mut Ui) {
    let p = app.theme.palette();
    let voice_active = app.is_voice_active();
    let voice_pending = app.voice_pending.map(|(t, _)| t);
    let active_sid = app.active_session_id.clone();

    // Sleek Chat header matching Dashboard aesthetic
    let outer_w = ui.available_width();
    card_frame(&p).inner_margin(Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width((outer_w - 36.0).max(240.0));
        ui.horizontal_wrapped(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
            ui.painter().rect_filled(ir, CornerRadius::same(10), p.rose_tint);
            icons::draw(ui.painter(), ir.shrink(8.0), Icon::Chat, p.rose);
            ui.add_space(6.0);

            let title = app
                .sessions
                .iter()
                .find(|s| s.session_id == active_sid)
                .map(|s| s.display_title())
                .unwrap_or_else(|| "Main chat".to_string());
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(title)
                        .font(FontId::proportional(16.0))
                        .strong()
                        .color(p.text_primary),
                );
                let sub = match voice_pending {
                    Some(true) => "Connecting PC mic & speakers…",
                    Some(false) => "Stopping voice session…",
                    None if !app.online => "Waiting for the local server",
                    None if app.snapshot.state == "connecting" => "Connecting to voice…",
                    None if voice_active && app.snapshot.muted => "Microphone muted",
                    None if voice_active && app.snapshot.state == "speaking" => "Rose is speaking",
                    None if voice_active => "Voice session active",
                    None => "Text chat ready · press Start voice to talk",
                };
                ui.label(
                    RichText::new(sub)
                        .font(FontId::proportional(11.6))
                        .color(if voice_active { p.rose } else { p.text_muted }),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let narrow = outer_w < 540.0;
                if voice_pill_button(ui, &p, voice_active, voice_pending, 34.0).clicked() {
                    app.request_toggle_voice();
                }
                if voice_active {
                    ui.add_space(6.0);
                    let muted = app.snapshot.muted;
                    if ghost_btn(ui, &p, if muted { "Unmute" } else { "Mute" }, 34.0).clicked() {
                        app.send_action(Action::ToggleMute);
                    }
                }
                if !narrow {
                    ui.add_space(6.0);
                    let state_lbl = if app.snapshot.state.is_empty() {
                        "idle"
                    } else {
                        app.snapshot.state.as_str()
                    };
                    status_badge(
                        ui,
                        state_lbl,
                        if voice_active { p.good } else { p.text_muted },
                        if voice_active { p.good_tint } else { p.hover },
                    );
                }
            });
        });
    });

    ui.add_space(10.0);

    // Messages stream (leaves comfortable room for bottom composer)
    let composer_h = 78.0;
    let thread_h = (ui.available_height() - composer_h).max(120.0);
    let logs: Vec<_> = app
        .snapshot
        .logs
        .iter()
        .filter(|l| {
            let sid = l.session_id.as_deref().unwrap_or("main");
            sid == active_sid || (active_sid == "main" && l.session_id.is_none())
        })
        .cloned()
        .collect();

    egui::ScrollArea::vertical()
        .id_salt("chat_thread")
        .max_height(thread_h)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add_space(6.0);
            if logs.is_empty() {
                ui.add_space(70.0);
                ui.vertical_centered(|ui| {
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                    ui.painter().rect_filled(ir, CornerRadius::same(16), p.rose_tint);
                    icons::draw(ui.painter(), ir.shrink(12.0), Icon::Sparkle, p.rose);
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Start a conversation with Rose")
                            .font(FontId::proportional(16.0))
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Type a message below or click Start voice to talk hands-free.")
                            .font(FontId::proportional(13.0))
                            .color(p.text_muted),
                    );
                });
            }
            for entry in logs {
                let is_user = entry.who.eq_ignore_ascii_case("you")
                    || entry.who.eq_ignore_ascii_case("user");
                let is_err = entry.kind == "error";
                let is_sys = entry.kind == "system";
                let bubble_fill = if is_user {
                    p.rose_tint
                } else if is_err {
                    p.bad_tint
                } else if is_sys {
                    p.bg_elevated
                } else {
                    p.bg_surface
                };
                let border_col = if is_user {
                    Color32::from_rgba_unmultiplied(p.rose.r(), p.rose.g(), p.rose.b(), 65)
                } else if is_err {
                    Color32::from_rgba_unmultiplied(p.bad.r(), p.bad.g(), p.bad.b(), 65)
                } else {
                    p.border
                };
                let max_w = (ui.available_width() * 0.72).clamp(220.0, 660.0);

                ui.horizontal(|ui| {
                    let row_w = ui.available_width();
                    if is_user {
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            ui.allocate_ui_with_layout(
                                Vec2::new(max_w, 0.0),
                                Layout::right_to_left(Align::Min),
                                |ui| {
                                    egui::Frame::new()
                                        .fill(bubble_fill)
                                        .stroke(Stroke::new(1.0_f32, border_col))
                                        .corner_radius(CornerRadius::same(16))
                                        .inner_margin(Margin::symmetric(15, 11))
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    RichText::new(format!("{} · {}", entry.who, entry.ts))
                                                        .font(FontId::proportional(10.8))
                                                        .strong()
                                                        .color(p.rose),
                                                );
                                                ui.add_space(3.0);
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&entry.text)
                                                            .font(FontId::proportional(13.6))
                                                            .color(p.text_primary),
                                                    )
                                                    .wrap(),
                                                );
                                            });
                                        });
                                },
                            );
                        });
                    } else {
                        let _ = row_w;
                        let clean_text: String = entry
                            .text
                            .chars()
                            .filter(|&c| c == '\n' || c == '\r' || c == '\t' || !c.is_control())
                            .collect::<String>()
                            .trim()
                            .to_string();
                        egui::Frame::new()
                            .fill(bubble_fill)
                            .stroke(Stroke::new(1.0_f32, border_col))
                            .corner_radius(CornerRadius::same(16))
                            .inner_margin(Margin::symmetric(15, 11))
                            .show(ui, |ui| {
                                ui.set_max_width(max_w);
                                ui.vertical(|ui| {
                                    ui.set_max_width(max_w);
                                    ui.label(
                                        RichText::new(format!("{} · {}", entry.who, entry.ts))
                                            .font(FontId::proportional(10.8))
                                            .strong()
                                            .color(if is_err { p.bad } else { p.text_muted }),
                                    );
                                    ui.add_space(3.0);
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(clean_text)
                                                .font(FontId::proportional(if is_sys { 12.6 } else { 13.6 }))
                                                .color(if is_sys { p.text_secondary } else { p.text_primary }),
                                        )
                                        .wrap(),
                                    );
                                });
                            });
                    }
                });
                ui.add_space(8.0);
            }
        });

    ui.add_space(10.0);

    // Polished rounded composer matching Dashboard
    egui::Frame::new()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width((outer_w - 30.0).max(240.0));
            ui.horizontal(|ui| {
                let (cam_r, cam_resp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                ui.painter().rect(
                    cam_r,
                    CornerRadius::same(10),
                    if cam_resp.hovered() { p.hover } else { p.bg_elevated },
                    Stroke::new(1.0_f32, p.border),
                    StrokeKind::Inside,
                );
                icons::draw(ui.painter(), cam_r.shrink(9.0), Icon::Camera, p.text_secondary);
                if cam_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if cam_resp.on_hover_text("Capture screen").clicked() {
                    app.send_action(Action::CaptureScreenshot(app.snapshot.workspace_root.clone()));
                }

                ui.add_space(6.0);
                let avail = (ui.available_width() - 56.0).max(120.0);
                let te = egui::TextEdit::singleline(&mut app.draft)
                    .hint_text("Message Rose… (Enter to send)")
                    .frame(false)
                    .desired_width(avail)
                    .font(FontId::proportional(14.0));
                let resp = ui.add(te);
                let enter = resp.has_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);

                let can_send = !app.draft.trim().is_empty();
                let mut send_clicked = false;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (sr, sresp) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                    ui.painter().rect_filled(
                        sr,
                        CornerRadius::same(10),
                        if can_send { p.rose } else { p.bg_elevated },
                    );
                    icons::draw(
                        ui.painter(),
                        sr.shrink(9.0),
                        Icon::SendUp,
                        if can_send { Color32::WHITE } else { p.text_muted },
                    );
                    if can_send && sresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    send_clicked = sresp.clicked();
                });
                if (enter || send_clicked) && can_send {
                    app.submit_chat();
                }
            });
        });
}
