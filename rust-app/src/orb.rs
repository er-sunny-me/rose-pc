use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::TAU;

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t).round() as u8;
    let g = (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t).round() as u8;
    let bl = (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t).round() as u8;
    Color32::from_rgb(r, g, bl)
}

fn gradient_color(stops: &[Color32], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let scaled = t * (stops.len() - 1) as f32;
    let idx = (scaled.floor() as usize).min(stops.len() - 2);
    lerp_color(stops[idx], stops[idx + 1], scaled - idx as f32)
}

fn with_alpha(c: Color32, a: f32) -> Color32 {
    let al = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), al)
}

/// Pure Rust GPU-painted port of `VoiceArt.tsx` — flowing wave ribbons,
/// soft particle field, radial rose haze, and glowing layered silk rose petals.
/// `energy` is a smoothly interpolated 0.0..=1.0 float so voice transitions never snap.
pub fn paint_rose_orb(painter: &Painter, rect: Rect, time_sec: f64, energy: f32) {
    let cx = rect.center().x;
    let cy = rect.center().y;
    let w = rect.width();
    let h = rect.height();
    let t = (time_sec * 0.42) as f32;
    let energy = energy.clamp(0.0, 1.0);
    let r = h * (0.375 + 0.032 * energy);

    let clip_painter = painter.with_clip_rect(rect);

    // Smooth feathered radial rose haze (no harsh ring banding)
    for i in (0..18).rev() {
        let f = i as f32 / 17.0;
        let radius = r * (0.45 + f * 1.25);
        let alpha = ((1.0 - f).powf(2.2) * 14.0).round() as u8;
        let col = Color32::from_rgba_unmultiplied(0xb4, 0x24, 0x6a, alpha);
        clip_painter.circle_filled(Pos2::new(cx, cy), radius, col);
    }

    // Horizontal flowing wave ribbons (exact VoiceArt.tsx math)
    let wave_stops = [
        Color32::from_rgb(0xf7, 0x5f, 0x91),
        Color32::from_rgb(0xff, 0x85, 0xba),
        Color32::from_rgb(0xaa, 0x74, 0xff),
    ];
    let num_waves = 22;
    let wave_segs = 90;
    let chunk_size = wave_segs / 3;
    let wave_cols: [Color32; 3] = [
        gradient_color(&wave_stops, 0.5 / 3.0),
        gradient_color(&wave_stops, 1.5 / 3.0),
        gradient_color(&wave_stops, 2.5 / 3.0),
    ];
    for i in 0..num_waves {
        let k = i as f32 / (num_waves - 1) as f32;
        let alpha = 0.075 + 0.14 * k.powf(4.5);
        // Fade ribbon ends smoothly via 3 tinted spans without an extra intermediate Vec
        for chunk in 0..3 {
            let i0 = chunk * chunk_size;
            let i1 = if chunk == 2 { wave_segs } else { (chunk + 1) * chunk_size };
            let end_fade = if chunk == 1 { 1.0 } else { 0.42 };
            let col = with_alpha(wave_cols[chunk], alpha * end_fade);
            let mut span = Vec::with_capacity(i1 - i0 + 1);
            for s in i0..=i1 {
                let u = (s as f32 / wave_segs as f32) * 2.0 - 1.0;
                let x = cx + u * (w * 0.48);
                let env = (-3.6 * u * u).exp() * (1.0 - (-90.0 * u * u).exp());
                let y_norm = ((u * 10.0 - t + 3.0 * k).sin() * 0.46
                    + (17.0 * u + 2.0 * k + t).cos() * 0.34
                    + (k - 0.5) * (5.0 * u + t).sin() * 0.77)
                    * env;
                let y = cy + y_norm * r * (0.78 + energy * 0.75);
                span.push(Pos2::new(x, y));
            }
            clip_painter.add(Shape::line(span, Stroke::new(0.85_f32, col)));
        }
    }

    // Subtle shimmering particles
    for i in 1..=96 {
        let fi = i as f32;
        let x = cx + (fi * 839.7).sin() * w * 0.42;
        let y_off = (fi * 47.21 + t * 0.25).sin() * (fi * 28.5).cos() * r * 1.1;
        let y = cy + y_off;
        let edge_fade = (1.0 - (y_off.abs() / (1.2 * r))).max(0.0);
        let a = (0.18 + 0.16 * (fi + t).sin()) * edge_fade;
        let rad = if i % 6 == 0 { 1.45 } else { 0.95 };
        let dot_col = match i % 3 {
            0 => Color32::from_rgb(0xaa, 0x74, 0xff),
            1 => Color32::from_rgb(0xff, 0x85, 0xba),
            _ => Color32::from_rgb(0xf7, 0x5f, 0x91),
        };
        clip_painter.circle_filled(Pos2::new(x, y), rad, with_alpha(dot_col, a));
    }

    // Glowing layered silk rose petals (exact VoiceArt.tsx parametric curve)
    let silk_stops = [
        Color32::from_rgb(0xff, 0xb2, 0x53),
        Color32::from_rgb(0xff, 0x41, 0x4c),
        Color32::from_rgb(0xff, 0x2e, 0x84),
        Color32::from_rgb(0xd4, 0x38, 0xfc),
        Color32::from_rgb(0x67, 0x6a, 0xff),
    ];

    let layers = 64;
    let steps = 96;
    let segs = 4;
    let per = steps / segs;
    let mut ring_pts = [Pos2::ZERO; 96];
    let inv_steps = TAU / steps as f32;
    let t_sin = t.sin();
    for i in 0..layers {
        let f = i as f32 / (layers - 1) as f32;
        let phi = f * TAU;
        let phi_cos = phi.cos();
        let phi_sin_scaled = 0.55 * phi.sin() + 0.1 * t_sin;
        let glow_pulse = (0.5 + 0.5 * (4.0 * phi + t).sin()).powf(4.0);
        let base_alpha = 0.16 + 0.28 * glow_pulse;
        for (j, slot) in ring_pts.iter_mut().enumerate() {
            let a = j as f32 * inv_steps;
            let petal = 0.14 * (5.0 * a + 2.0 * phi + 0.45 * t_sin).sin()
                + 0.065 * (3.0 * a - phi + t).cos();
            let radius = r * (0.71 + 0.24 * phi_cos + petal);
            let angle = a + phi_sin_scaled;
            *slot = Pos2::new(cx + radius * angle.cos(), cy + radius * angle.sin());
        }
        // Paint multi-color gradient segments along each silk loop
        for s in 0..segs {
            let start = s * per;
            let mut slice = Vec::with_capacity(per + 1);
            slice.extend_from_slice(&ring_pts[start..(start + per)]);
            slice.push(ring_pts[(start + per) % steps]);
            let mid = slice[slice.len() / 2];
            let gx = ((mid.x - (cx - r)) / (2.0 * r) + (mid.y - (cy - r)) / (2.0 * r)) * 0.5;
            let col = with_alpha(gradient_color(&silk_stops, gx), base_alpha);
            clip_painter.add(Shape::line(slice, Stroke::new(1.05_f32, col)));
        }
    }
}
