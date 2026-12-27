pub mod chat;
pub mod dashboard;
pub mod panels;
pub mod sidebar;

use egui::{
    Color32, CornerRadius, CursorIcon, FontId, Margin, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, Vec2,
};

use crate::icons::{self, Icon};
use crate::theme::Palette;

pub fn status_badge(ui: &mut Ui, label: &str, color: Color32, bg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(
                RichText::new(label)
                    .font(FontId::proportional(11.0))
                    .color(color)
                    .strong(),
            );
        });
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
}

pub fn section_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .font(FontId::proportional(10.8))
            .strong()
            .color(p.text_muted),
    );
}

pub fn page_header(ui: &mut Ui, p: &Palette, icon: Icon, title: &str, subtitle: &str) {
    ui.horizontal(|ui| {
        let (ir, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
        ui.painter().rect(
            ir,
            CornerRadius::same(12),
            p.rose_tint,
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(p.rose.r(), p.rose.g(), p.rose.b(), 50)),
            StrokeKind::Inside,
        );
        icons::draw(ui.painter(), ir.shrink(10.0), icon, p.rose);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .font(FontId::proportional(24.0))
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new(subtitle)
                    .font(FontId::proportional(12.8))
                    .color(p.text_muted),
            );
        });
    });
}

pub fn primary_btn(ui: &mut Ui, p: &Palette, label: &str, min_w: f32, height: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(13.0), p.rose);
    let w = (galley.size().x + 28.0).max(min_w);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(p.rose.r(), p.rose.g(), p.rose.b(), 68)
    } else if resp.hovered() {
        Color32::from_rgba_unmultiplied(p.rose.r(), p.rose.g(), p.rose.b(), 48)
    } else {
        p.rose_tint
    };
    let border_a = if resp.hovered() { 130 } else { 70 };
    ui.painter().rect(
        rect,
        CornerRadius::same(10),
        bg,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(p.rose.r(), p.rose.g(), p.rose.b(), border_a)),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        egui::pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5),
        galley,
        p.rose,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn ghost_btn(ui: &mut Ui, p: &Palette, label: &str, height: f32) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(12.5), p.text_secondary);
    let w = (galley.size().x + 24.0).max(60.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        p.rose_tint
    } else if resp.hovered() {
        p.hover
    } else {
        p.bg_elevated
    };
    let stroke_col = if resp.hovered() {
        Color32::from_rgba_unmultiplied(p.text_primary.r(), p.text_primary.g(), p.text_primary.b(), 64)
    } else {
        p.border
    };
    ui.painter()
        .rect(rect, CornerRadius::same(9), bg, Stroke::new(1.0_f32, stroke_col), StrokeKind::Inside);
    ui.painter().galley(
        egui::pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5),
        galley,
        if resp.hovered() { p.text_primary } else { p.text_secondary },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn danger_btn(ui: &mut Ui, p: &Palette, label: &str, height: f32) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(12.2), p.bad);
    let w = (galley.size().x + 22.0).max(58.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let bg = if resp.hovered() {
        Color32::from_rgba_unmultiplied(p.bad.r(), p.bad.g(), p.bad.b(), 52)
    } else {
        p.bad_tint
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(9),
        bg,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(p.bad.r(), p.bad.g(), p.bad.b(), if resp.hovered() { 140 } else { 60 })),
        StrokeKind::Inside,
    );
    ui.painter().galley(
        egui::pos2(rect.center().x - galley.size().x * 0.5, rect.center().y - galley.size().y * 0.5),
        galley,
        p.bad,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

pub fn styled_input(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str, width: f32) -> egui::Response {
    styled_input_impl(ui, p, text, hint, width, false)
}

pub fn styled_secret_input(ui: &mut Ui, p: &Palette, text: &mut String, hint: &str, width: f32) -> egui::Response {
    styled_input_impl(ui, p, text, hint, width, true)
}

fn styled_input_impl(
    ui: &mut Ui,
    p: &Palette,
    text: &mut String,
    hint: &str,
    width: f32,
    password: bool,
) -> egui::Response {
    let mut inner_resp = None;
    egui::Frame::new()
        .fill(p.bg_input)
        .stroke(Stroke::new(1.0_f32, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            let te = egui::TextEdit::singleline(text)
                .hint_text(hint)
                .password(password)
                .frame(false)
                .desired_width((width - 24.0).max(80.0))
                .font(FontId::proportional(13.2));
            inner_resp = Some(ui.add(te));
        });
    inner_resp.unwrap()
}

pub fn empty_state(ui: &mut Ui, p: &Palette, icon: Icon, title: &str, subtitle: &str) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add_space(22.0);
        ui.vertical_centered(|ui| {
            let (ir, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
            ui.painter().rect_filled(ir, CornerRadius::same(14), p.hover);
            icons::draw(ui.painter(), ir.shrink(11.0), icon, p.text_muted);
            ui.add_space(10.0);
            ui.label(
                RichText::new(title)
                    .font(FontId::proportional(14.5))
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(3.0);
            ui.label(
                RichText::new(subtitle)
                    .font(FontId::proportional(12.5))
                    .color(p.text_muted),
            );
        });
        ui.add_space(22.0);
    });
}

/// Shared silky-smooth Start/Stop Voice pill button with optimistic pending
/// spinner, live pulsing glow, crisp hover feedback, and pointing-hand cursor.
pub fn voice_pill_button(
    ui: &mut Ui,
    p: &Palette,
    is_live: bool,
    pending_target: Option<bool>,
    height: f32,
) -> egui::Response {
    let time = ui.input(|i| i.time) as f32;
    let is_pending = pending_target.is_some();

    let (label, fg, bg_alpha, border_alpha, pulse) = match pending_target {
        Some(true) => ("Connecting…", p.rose, 42u8, 120u8, true),
        Some(false) => ("Stopping…", p.warn, 42u8, 120u8, true),
        None if is_live => ("Stop voice", p.bad, 36u8, 95u8, true),
        None => ("Start voice", p.rose, 30u8, 72u8, false),
    };

    if pulse {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(24));
    }

    let width = if is_pending { 130.0 } else { 118.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = resp.hovered() && !is_pending;
    let pressed = resp.is_pointer_button_down_on() && !is_pending;

    let breathe = if pulse {
        0.5 + 0.5 * (time * 4.5).sin()
    } else {
        0.0
    };
    let final_bg_a = if pressed {
        bg_alpha.saturating_add(38)
    } else if hovered {
        bg_alpha.saturating_add(22)
    } else {
        bg_alpha.saturating_add((breathe * 16.0) as u8)
    };
    let final_br_a = if hovered {
        border_alpha.saturating_add(55)
    } else {
        border_alpha.saturating_add((breathe * 35.0) as u8)
    };

    let fill = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), final_bg_a);
    let stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), final_br_a));

    // Soft outer halo when live or connecting
    if is_live || is_pending {
        let halo_a = (16.0 + breathe * 18.0) as u8;
        ui.painter().rect_stroke(
            rect.expand(2.5),
            CornerRadius::same(12),
            Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), halo_a)),
            StrokeKind::Outside,
        );
    }

    ui.painter().rect(rect, CornerRadius::same(10), fill, stroke, StrokeKind::Inside);

    let icon_rect = Rect::from_center_size(egui::pos2(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0));
    if is_pending {
        // Smooth rotating vector spinner arc
        let start = time * 6.5;
        let segs = 12;
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let a = start + (i as f32 / segs as f32) * std::f32::consts::PI * 1.4;
            pts.push(egui::pos2(
                icon_rect.center().x + a.cos() * 6.2,
                icon_rect.center().y + a.sin() * 6.2,
            ));
        }
        ui.painter().add(egui::Shape::line(pts, Stroke::new(2.0_f32, fg)));
    } else if is_live {
        // Clean stop square icon
        ui.painter().rect_filled(Rect::from_center_size(icon_rect.center(), Vec2::splat(9.0)), CornerRadius::same(2), fg);
    } else {
        icons::draw(ui.painter(), icon_rect, Icon::Voice, fg);
    }

    ui.painter().text(
        egui::pos2(rect.left() + 34.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        fg,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(if is_pending { CursorIcon::Wait } else { CursorIcon::PointingHand });
    }
    resp
}
