use egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Stroke, StrokeKind};

#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Dashboard,
    Chat,
    Tasks,
    Clock,
    Sparkle,
    Brain,
    Wrench,
    Voice,
    Settings,
    Collapse,
    Menu,
    Search,
    Folder,
    Palette,
    Camera,
    SendUp,
    ArrowRight,
    ChevronRight,
    Scan,
    Globe,
    Code,
    Activity,
    Monitor,
    Cpu,
    Ram,
    Close,
    Note,
}

/// Crisp Lucide-style vector stroke icons painted natively in Rust (zero font tofu boxes).
pub fn draw(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.42;
    let sw = (s * 0.22).clamp(1.2, 1.9);
    let st = Stroke::new(sw, color);

    match icon {
        Icon::Dashboard => {
            let g = s * 0.18;
            let b = (s * 2.0 - g) * 0.5;
            let r = CornerRadius::same(2);
            for (dx, dy) in [(-s, -s), (g * 0.5, -s), (-s, g * 0.5), (g * 0.5, g * 0.5)] {
                painter.rect_stroke(Rect::from_min_size(pos2(c.x + dx, c.y + dy), vec2(b, b)), r, st, StrokeKind::Middle);
            }
        }
        Icon::Chat => {
            let rr = Rect::from_center_size(pos2(c.x, c.y - s * 0.08), vec2(s * 1.9, s * 1.45));
            painter.rect_stroke(rr, CornerRadius::same(4), st, StrokeKind::Middle);
            painter.line_segment([pos2(c.x - s * 0.55, rr.bottom()), pos2(c.x - s * 0.85, c.y + s * 0.92)], st);
        }
        Icon::Tasks => {
            for i in -1..=1 {
                let y = c.y + i as f32 * s * 0.62;
                painter.circle_filled(pos2(c.x - s * 0.72, y), sw * 0.65, color);
                painter.line_segment([pos2(c.x - s * 0.32, y), pos2(c.x + s * 0.88, y)], st);
            }
        }
        Icon::Clock => {
            painter.circle_stroke(c, s * 0.92, st);
            painter.line_segment([c, pos2(c.x, c.y - s * 0.52)], st);
            painter.line_segment([c, pos2(c.x + s * 0.4, c.y + s * 0.22)], st);
        }
        Icon::Sparkle => {
            let pts = [
                pos2(c.x, c.y - s),
                pos2(c.x + s * 0.28, c.y - s * 0.28),
                pos2(c.x + s, c.y),
                pos2(c.x + s * 0.28, c.y + s * 0.28),
                pos2(c.x, c.y + s),
                pos2(c.x - s * 0.28, c.y + s * 0.28),
                pos2(c.x - s, c.y),
                pos2(c.x - s * 0.28, c.y - s * 0.28),
                pos2(c.x, c.y - s),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
        }
        Icon::Brain => {
            painter.circle_stroke(pos2(c.x - s * 0.36, c.y - s * 0.15), s * 0.46, st);
            painter.circle_stroke(pos2(c.x + s * 0.36, c.y - s * 0.15), s * 0.46, st);
            painter.line_segment([pos2(c.x, c.y - s * 0.6), pos2(c.x, c.y + s * 0.72)], st);
            painter.circle_stroke(pos2(c.x - s * 0.32, c.y + s * 0.38), s * 0.34, st);
            painter.circle_stroke(pos2(c.x + s * 0.32, c.y + s * 0.38), s * 0.34, st);
        }
        Icon::Wrench => {
            painter.line_segment([pos2(c.x - s * 0.75, c.y + s * 0.75), pos2(c.x + s * 0.25, c.y - s * 0.25)], st);
            painter.circle_stroke(pos2(c.x + s * 0.46, c.y - s * 0.46), s * 0.38, st);
        }
        Icon::Voice => {
            let hs = [0.35, 0.78, 1.0, 0.62, 0.35];
            for (i, h) in hs.iter().enumerate() {
                let x = c.x + (i as f32 - 2.0) * s * 0.44;
                let dy = s * 0.85 * *h;
                painter.line_segment([pos2(x, c.y - dy), pos2(x, c.y + dy)], st);
            }
        }
        Icon::Settings => {
            painter.circle_stroke(c, s * 0.42, st);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                painter.line_segment(
                    [
                        pos2(c.x + a.cos() * s * 0.56, c.y + a.sin() * s * 0.56),
                        pos2(c.x + a.cos() * s * 0.92, c.y + a.sin() * s * 0.92),
                    ],
                    st,
                );
            }
        }
        Icon::Collapse => {
            let rr = Rect::from_center_size(c, vec2(s * 1.9, s * 1.6));
            painter.rect_stroke(rr, CornerRadius::same(3), st, StrokeKind::Middle);
            let x = rr.left() + rr.width() * 0.35;
            painter.line_segment([pos2(x, rr.top()), pos2(x, rr.bottom())], st);
            painter.line_segment([pos2(c.x + s * 0.4, c.y - s * 0.26), pos2(c.x + s * 0.14, c.y)], st);
            painter.line_segment([pos2(c.x + s * 0.14, c.y), pos2(c.x + s * 0.4, c.y + s * 0.26)], st);
        }
        Icon::Menu => {
            for dy in [-0.62, 0.0, 0.62] {
                let y = c.y + dy * s;
                painter.line_segment([pos2(c.x - s * 0.85, y), pos2(c.x + s * 0.85, y)], st);
            }
        }
        Icon::Search => {
            let cc = pos2(c.x - s * 0.18, c.y - s * 0.18);
            painter.circle_stroke(cc, s * 0.62, st);
            painter.line_segment([pos2(c.x + s * 0.28, c.y + s * 0.28), pos2(c.x + s * 0.88, c.y + s * 0.88)], st);
        }
        Icon::Folder => {
            let pts = [
                pos2(c.x - s * 0.92, c.y - s * 0.52),
                pos2(c.x - s * 0.22, c.y - s * 0.52),
                pos2(c.x, c.y - s * 0.26),
                pos2(c.x + s * 0.92, c.y - s * 0.26),
                pos2(c.x + s * 0.92, c.y + s * 0.68),
                pos2(c.x - s * 0.92, c.y + s * 0.68),
                pos2(c.x - s * 0.92, c.y - s * 0.52),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
        }
        Icon::Palette => {
            painter.circle_stroke(c, s * 0.9, st);
            for (dx, dy) in [(-0.35, -0.3), (0.18, -0.38), (0.4, 0.08), (-0.25, 0.35)] {
                painter.circle_filled(pos2(c.x + dx * s, c.y + dy * s), sw * 0.8, color);
            }
        }
        Icon::Camera => {
            let rr = Rect::from_center_size(pos2(c.x, c.y + s * 0.1), vec2(s * 1.9, s * 1.32));
            painter.rect_stroke(rr, CornerRadius::same(3), st, StrokeKind::Middle);
            painter.circle_stroke(rr.center(), s * 0.34, st);
            painter.line_segment([pos2(c.x - s * 0.35, rr.top()), pos2(c.x - s * 0.2, rr.top() - s * 0.26)], st);
            painter.line_segment([pos2(c.x - s * 0.2, rr.top() - s * 0.26), pos2(c.x + s * 0.2, rr.top() - s * 0.26)], st);
            painter.line_segment([pos2(c.x + s * 0.2, rr.top() - s * 0.26), pos2(c.x + s * 0.35, rr.top())], st);
        }
        Icon::SendUp => {
            painter.line_segment([pos2(c.x, c.y + s * 0.72), pos2(c.x, c.y - s * 0.68)], st);
            painter.line_segment([pos2(c.x - s * 0.52, c.y - s * 0.18), pos2(c.x, c.y - s * 0.7)], st);
            painter.line_segment([pos2(c.x + s * 0.52, c.y - s * 0.18), pos2(c.x, c.y - s * 0.7)], st);
        }
        Icon::ArrowRight => {
            painter.line_segment([pos2(c.x - s * 0.72, c.y), pos2(c.x + s * 0.72, c.y)], st);
            painter.line_segment([pos2(c.x + s * 0.2, c.y - s * 0.48), pos2(c.x + s * 0.74, c.y)], st);
            painter.line_segment([pos2(c.x + s * 0.2, c.y + s * 0.48), pos2(c.x + s * 0.74, c.y)], st);
        }
        Icon::ChevronRight => {
            painter.line_segment([pos2(c.x - s * 0.22, c.y - s * 0.45), pos2(c.x + s * 0.26, c.y)], st);
            painter.line_segment([pos2(c.x + s * 0.26, c.y), pos2(c.x - s * 0.22, c.y + s * 0.45)], st);
        }
        Icon::Scan => {
            let k = s * 0.82;
            let l = s * 0.36;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = Pos2::new(c.x + sx * k, c.y + sy * k);
                painter.line_segment([corner, pos2(corner.x - sx * l, corner.y)], st);
                painter.line_segment([corner, pos2(corner.x, corner.y - sy * l)], st);
            }
        }
        Icon::Globe => {
            painter.circle_stroke(c, s * 0.88, st);
            painter.line_segment([pos2(c.x - s * 0.88, c.y), pos2(c.x + s * 0.88, c.y)], st);
            painter.line_segment([pos2(c.x, c.y - s * 0.88), pos2(c.x, c.y + s * 0.88)], st);
        }
        Icon::Code => {
            painter.line_segment([pos2(c.x - s * 0.45, c.y - s * 0.42), pos2(c.x - s * 0.9, c.y)], st);
            painter.line_segment([pos2(c.x - s * 0.9, c.y), pos2(c.x - s * 0.45, c.y + s * 0.42)], st);
            painter.line_segment([pos2(c.x + s * 0.45, c.y - s * 0.42), pos2(c.x + s * 0.9, c.y)], st);
            painter.line_segment([pos2(c.x + s * 0.9, c.y), pos2(c.x + s * 0.45, c.y + s * 0.42)], st);
            painter.line_segment([pos2(c.x + s * 0.16, c.y - s * 0.65), pos2(c.x - s * 0.16, c.y + s * 0.65)], st);
        }
        Icon::Activity => {
            let pts = [
                pos2(c.x - s * 0.92, c.y),
                pos2(c.x - s * 0.42, c.y),
                pos2(c.x - s * 0.15, c.y - s * 0.72),
                pos2(c.x + s * 0.18, c.y + s * 0.72),
                pos2(c.x + s * 0.46, c.y),
                pos2(c.x + s * 0.92, c.y),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
        }
        Icon::Monitor => {
            let rr = Rect::from_center_size(pos2(c.x, c.y - s * 0.15), vec2(s * 1.9, s * 1.25));
            painter.rect_stroke(rr, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment([pos2(c.x, rr.bottom()), pos2(c.x, c.y + s * 0.8)], st);
            painter.line_segment([pos2(c.x - s * 0.48, c.y + s * 0.8), pos2(c.x + s * 0.48, c.y + s * 0.8)], st);
        }
        Icon::Cpu => {
            let rr = Rect::from_center_size(c, vec2(s * 1.15, s * 1.15));
            painter.rect_stroke(rr, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.rect_filled(Rect::from_center_size(c, vec2(s * 0.42, s * 0.42)), CornerRadius::same(1), color);
        }
        Icon::Ram => {
            let rr = Rect::from_center_size(c, vec2(s * 1.85, s * 0.95));
            painter.rect_stroke(rr, CornerRadius::same(2), st, StrokeKind::Middle);
            for dx in [-0.45, 0.0, 0.45] {
                painter.line_segment([pos2(c.x + dx * s, rr.bottom()), pos2(c.x + dx * s, rr.bottom() + s * 0.3)], st);
            }
        }
        Icon::Close => {
            let k = s * 0.56;
            painter.line_segment([pos2(c.x - k, c.y - k), pos2(c.x + k, c.y + k)], st);
            painter.line_segment([pos2(c.x + k, c.y - k), pos2(c.x - k, c.y + k)], st);
        }
        Icon::Note => {
            let rr = Rect::from_center_size(c, vec2(s * 1.45, s * 1.75));
            painter.rect_stroke(rr, CornerRadius::same(2), st, StrokeKind::Middle);
            painter.line_segment([pos2(c.x - s * 0.38, c.y - s * 0.25), pos2(c.x + s * 0.38, c.y - s * 0.25)], st);
            painter.line_segment([pos2(c.x - s * 0.38, c.y + s * 0.22), pos2(c.x + s * 0.2, c.y + s * 0.22)], st);
        }
    }
}
