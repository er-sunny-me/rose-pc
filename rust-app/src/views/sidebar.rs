use egui::{
    Align, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, TextureHandle, Ui,
    Vec2,
};

use crate::app::{Action, Page, RoseApp};
use crate::icons::{self, Icon};
use crate::models::relative_time;

pub fn draw_sidebar(app: &mut RoseApp, ui: &mut Ui, logo_tex: Option<&TextureHandle>) {
    let p = app.theme.palette();
    let w = ui.available_width();

    ui.add_space(6.0);
    // Brand header: exact glowing Rose orb + "Rose" + crisp vector collapse button
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if let Some(tex) = logo_tex {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
            ui.painter().image(
                tex.id(),
                rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
            if resp.clicked() {
                app.page = Page::Dashboard;
            }
        }
        let txt = ui.add(
            egui::Label::new(
                RichText::new("Rose")
                    .font(FontId::proportional(21.0))
                    .strong()
                    .color(p.text_primary),
            )
            .sense(Sense::click()),
        );
        if txt.clicked() {
            app.page = Page::Dashboard;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, CornerRadius::same(7), p.hover);
            }
            icons::draw(ui.painter(), r.shrink(5.0), Icon::Collapse, p.text_muted);
            if resp.on_hover_text("Collapse sidebar").clicked() {
                app.sidebar_open = false;
            }
        });
    });

    ui.add_space(16.0);

    // + New chat [Alt N]
    let (new_rect, new_resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), Sense::click());
    let new_bg = if new_resp.hovered() { p.hover } else { p.bg_elevated };
    ui.painter().rect(
        new_rect,
        CornerRadius::same(10),
        new_bg,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        egui::pos2(new_rect.left() + 14.0, new_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "+   New chat",
        FontId::proportional(13.5),
        p.text_primary,
    );
    let kbd_rect = Rect::from_center_size(
        egui::pos2(new_rect.right() - 28.0, new_rect.center().y),
        Vec2::new(38.0, 20.0),
    );
    ui.painter().rect(
        kbd_rect,
        CornerRadius::same(5),
        p.bg_surface,
        Stroke::new(1.0_f32, p.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        kbd_rect.center(),
        egui::Align2::CENTER_CENTER,
        "Alt N",
        FontId::proportional(10.5),
        p.text_muted,
    );
    if new_resp.clicked() {
        app.send_action(Action::NewSession);
        app.page = Page::Chat;
    }

    ui.add_space(16.0);

    // Exact photo nav items with crisp vector icons
    let items: [(Page, Icon, &str); 7] = [
        (Page::Dashboard, Icon::Dashboard, "Dashboard"),
        (Page::Chat, Icon::Chat, "Chat"),
        (Page::Agents, Icon::Tasks, "Agents & tasks"),
        (Page::Automations, Icon::Clock, "Automations"),
        (Page::Skills, Icon::Sparkle, "Skills"),
        (Page::Memory, Icon::Brain, "Memory"),
        (Page::Tools, Icon::Wrench, "Tools & MCP"),
    ];
    for (page, icon, label) in items {
        nav_row(ui, app, page, icon, label, w);
    }

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(10.0);

    ui.label(
        RichText::new("CONVERSATIONS")
            .font(FontId::proportional(10.5))
            .strong()
            .color(p.text_muted),
    );
    ui.add_space(6.0);

    let avail_h = (ui.available_height() - 135.0).max(60.0);
    egui::ScrollArea::vertical()
        .id_salt("sidebar_sessions")
        .max_height(avail_h)
        .show_rows(ui, 33.0, app.sessions.len(), |ui, visible| {
            for s in &app.sessions[visible] {
                let is_active = app.page == Page::Chat && s.session_id == app.active_session_id;
                let (row_rect, row_resp) = ui.allocate_exact_size(Vec2::new(w, 33.0), Sense::click());
                let bg = if is_active {
                    p.rose_tint
                } else if row_resp.hovered() {
                    p.hover
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect_filled(row_rect, CornerRadius::same(8), bg);

                let icon_rect = Rect::from_center_size(
                    egui::pos2(row_rect.left() + 14.0, row_rect.center().y),
                    Vec2::splat(16.0),
                );
                icons::draw(ui.painter(), icon_rect, Icon::Note, if is_active { p.rose } else { p.text_muted });

                let title = s.display_title();
                let short: String = if title.chars().count() > 14 {
                    format!("{}…", title.chars().take(13).collect::<String>())
                } else {
                    title
                };
                ui.painter().text(
                    egui::pos2(row_rect.left() + 30.0, row_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    short,
                    FontId::proportional(12.8),
                    if is_active { p.rose } else { p.text_secondary },
                );

                let ago = s
                    .updated_at
                    .or(s.created_at)
                    .map(relative_time)
                    .unwrap_or_default();
                let right_offset = if s.session_id != "main" { 24.0 } else { 8.0 };
                ui.painter().text(
                    egui::pos2(row_rect.right() - right_offset, row_rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    ago,
                    FontId::proportional(10.5),
                    p.text_muted,
                );

                let mut deleted = false;
                if s.session_id != "main" {
                    let del_rect = Rect::from_center_size(
                        egui::pos2(row_rect.right() - 12.0, row_rect.center().y),
                        Vec2::splat(16.0),
                    );
                    let del_resp = ui.interact(del_rect, ui.id().with(("del_sess", &s.session_id)), Sense::click());
                    icons::draw(
                        ui.painter(),
                        del_rect.shrink(3.0),
                        Icon::Close,
                        if del_resp.hovered() { p.bad } else { p.text_muted },
                    );
                    if del_resp.clicked() {
                        app.send_action(Action::DeleteSession(s.session_id.clone()));
                        deleted = true;
                    }
                }
                if !deleted && row_resp.clicked() {
                    app.send_action(Action::SwitchSession(s.session_id.clone()));
                    app.page = Page::Chat;
                }
            }
        });

    // Bottom pinned footer
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(6.0);
        let online = app.online;
        let dot_col = if online { p.good } else { p.warn };
        let foot_text = if online { "Local server online" } else { "Reconnecting…" };
        let (f_rect, f_resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
        if f_resp.hovered() {
            ui.painter().rect_filled(f_rect, CornerRadius::same(7), p.hover);
        }
        ui.painter().circle_filled(egui::pos2(f_rect.left() + 12.0, f_rect.center().y), 3.8, dot_col);
        ui.painter().text(
            egui::pos2(f_rect.left() + 26.0, f_rect.center().y),
            egui::Align2::LEFT_CENTER,
            foot_text,
            FontId::proportional(12.5),
            p.text_secondary,
        );
        let ch_r = Rect::from_center_size(egui::pos2(f_rect.right() - 12.0, f_rect.center().y), Vec2::splat(14.0));
        icons::draw(ui.painter(), ch_r, Icon::ChevronRight, p.text_muted);
        if f_resp.clicked() {
            app.page = Page::Tools;
        }
        ui.separator();
        nav_row(ui, app, Page::Settings, Icon::Settings, "Settings", w);
        nav_row(ui, app, Page::Voice, Icon::Voice, "Voice settings", w);
    });
}

fn nav_row(ui: &mut Ui, app: &mut RoseApp, target: Page, icon: Icon, label: &str, width: f32) {
    let p = app.theme.palette();
    let active = app.page == target;
    let text_col = if active { p.rose } else { p.text_secondary };

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::click());
    let bg = if active {
        p.rose_tint
    } else if resp.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(9), bg);
    let icon_rect = Rect::from_center_size(egui::pos2(rect.left() + 18.0, rect.center().y), Vec2::splat(18.0));
    icons::draw(ui.painter(), icon_rect, icon, text_col);
    ui.painter().text(
        egui::pos2(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        if resp.hovered() && !active { p.text_primary } else { text_col },
    );
    if resp.clicked() {
        app.page = target;
    }
}
