use egui::{Color32, CornerRadius, Stroke, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Dark,
    RoseGlass,
    MidnightBlue,
    EmeraldNight,
    PearlLight,
}

impl ThemeId {
    pub const ALL: [ThemeId; 5] = [
        ThemeId::Dark,
        ThemeId::RoseGlass,
        ThemeId::MidnightBlue,
        ThemeId::EmeraldNight,
        ThemeId::PearlLight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemeId::Dark => "Dark Mode",
            ThemeId::RoseGlass => "Rose Glass",
            ThemeId::MidnightBlue => "Midnight Blue",
            ThemeId::EmeraldNight => "Emerald Night",
            ThemeId::PearlLight => "Pearl Light",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemeId::Dark => "True dark charcoal, matches photo",
            ThemeId::RoseGlass => "Pink and violet glass",
            ThemeId::MidnightBlue => "Deep blue glass",
            ThemeId::EmeraldNight => "Dark green glass",
            ThemeId::PearlLight => "Bright and clean",
        }
    }

    pub fn is_dark(self) -> bool {
        self != ThemeId::PearlLight
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeId::Dark => Palette {
                bg_root: Color32::from_rgb(0x0c, 0x0c, 0x10),
                bg_sidebar: Color32::from_rgb(0x11, 0x11, 0x16),
                bg_surface: Color32::from_rgb(0x13, 0x13, 0x18),
                bg_elevated: Color32::from_rgb(0x1a, 0x1a, 0x21),
                bg_input: Color32::from_rgb(0x14, 0x14, 0x1a),
                hover: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                border: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                text_primary: Color32::from_rgb(0xf6, 0xf5, 0xf8),
                text_secondary: Color32::from_rgb(0xb1, 0xb0, 0xbc),
                text_muted: Color32::from_rgb(0x8a, 0x89, 0x98),
                rose: Color32::from_rgb(0xff, 0x8d, 0xa5),
                rose_tint: Color32::from_rgba_unmultiplied(0xff, 0x8d, 0xa5, 30),
                good: Color32::from_rgb(0x5b, 0xd7, 0xa1),
                good_tint: Color32::from_rgba_unmultiplied(0x5b, 0xd7, 0xa1, 30),
                warn: Color32::from_rgb(0xf0, 0xbe, 0x71),
                warn_tint: Color32::from_rgba_unmultiplied(0xf0, 0xbe, 0x71, 30),
                bad: Color32::from_rgb(0xf8, 0x71, 0x71),
                bad_tint: Color32::from_rgba_unmultiplied(0xf8, 0x71, 0x71, 30),
                ram_bar: Color32::from_rgb(0xa7, 0x8b, 0xfa),
                caption_rgb: (0x0c, 0x0c, 0x10),
                caption_txt_rgb: (0xf6, 0xf5, 0xf8),
            },
            ThemeId::RoseGlass => Palette {
                bg_root: Color32::from_rgb(0x1b, 0x0a, 0x1e),
                bg_sidebar: Color32::from_rgb(0x21, 0x0d, 0x25),
                bg_surface: Color32::from_rgb(0x2a, 0x10, 0x30),
                bg_elevated: Color32::from_rgb(0x34, 0x15, 0x3c),
                bg_input: Color32::from_rgb(0x24, 0x0e, 0x2a),
                hover: Color32::from_rgba_unmultiplied(255, 190, 235, 22),
                border: Color32::from_rgba_unmultiplied(255, 170, 230, 34),
                text_primary: Color32::from_rgb(0xfd, 0xf4, 0xff),
                text_secondary: Color32::from_rgb(0xda, 0xbe, 0xe5),
                text_muted: Color32::from_rgb(0xa9, 0x85, 0xb8),
                rose: Color32::from_rgb(0xff, 0xa1, 0xcf),
                rose_tint: Color32::from_rgba_unmultiplied(0xff, 0xa1, 0xcf, 34),
                good: Color32::from_rgb(0x5b, 0xd7, 0xa1),
                good_tint: Color32::from_rgba_unmultiplied(0x5b, 0xd7, 0xa1, 30),
                warn: Color32::from_rgb(0xf0, 0xbe, 0x71),
                warn_tint: Color32::from_rgba_unmultiplied(0xf0, 0xbe, 0x71, 30),
                bad: Color32::from_rgb(0xf8, 0x71, 0x71),
                bad_tint: Color32::from_rgba_unmultiplied(0xf8, 0x71, 0x71, 30),
                ram_bar: Color32::from_rgb(0xc0, 0x84, 0xfc),
                caption_rgb: (0x21, 0x0d, 0x25),
                caption_txt_rgb: (0xfd, 0xf4, 0xff),
            },
            ThemeId::MidnightBlue => Palette {
                bg_root: Color32::from_rgb(0x05, 0x0b, 0x1d),
                bg_sidebar: Color32::from_rgb(0x07, 0x10, 0x27),
                bg_surface: Color32::from_rgb(0x0a, 0x14, 0x30),
                bg_elevated: Color32::from_rgb(0x0f, 0x1d, 0x42),
                bg_input: Color32::from_rgb(0x08, 0x11, 0x29),
                hover: Color32::from_rgba_unmultiplied(156, 191, 255, 22),
                border: Color32::from_rgba_unmultiplied(156, 191, 255, 32),
                text_primary: Color32::from_rgb(0xef, 0xf6, 0xff),
                text_secondary: Color32::from_rgb(0xb0, 0xc4, 0xe8),
                text_muted: Color32::from_rgb(0x7c, 0x94, 0xbc),
                rose: Color32::from_rgb(0x9c, 0xbf, 0xff),
                rose_tint: Color32::from_rgba_unmultiplied(0x9c, 0xbf, 0xff, 32),
                good: Color32::from_rgb(0x5b, 0xd7, 0xa1),
                good_tint: Color32::from_rgba_unmultiplied(0x5b, 0xd7, 0xa1, 30),
                warn: Color32::from_rgb(0xf0, 0xbe, 0x71),
                warn_tint: Color32::from_rgba_unmultiplied(0xf0, 0xbe, 0x71, 30),
                bad: Color32::from_rgb(0xf8, 0x71, 0x71),
                bad_tint: Color32::from_rgba_unmultiplied(0xf8, 0x71, 0x71, 30),
                ram_bar: Color32::from_rgb(0x81, 0x8c, 0xf8),
                caption_rgb: (0x07, 0x10, 0x27),
                caption_txt_rgb: (0xef, 0xf6, 0xff),
            },
            ThemeId::EmeraldNight => Palette {
                bg_root: Color32::from_rgb(0x03, 0x13, 0x0d),
                bg_sidebar: Color32::from_rgb(0x05, 0x1b, 0x14),
                bg_surface: Color32::from_rgb(0x07, 0x23, 0x1a),
                bg_elevated: Color32::from_rgb(0x0c, 0x30, 0x24),
                bg_input: Color32::from_rgb(0x06, 0x1e, 0x16),
                hover: Color32::from_rgba_unmultiplied(107, 226, 180, 22),
                border: Color32::from_rgba_unmultiplied(107, 226, 180, 32),
                text_primary: Color32::from_rgb(0xec, 0xfd, 0xf5),
                text_secondary: Color32::from_rgb(0xa4, 0xd4, 0xc0),
                text_muted: Color32::from_rgb(0x6e, 0xa3, 0x8e),
                rose: Color32::from_rgb(0x6b, 0xe2, 0xb4),
                rose_tint: Color32::from_rgba_unmultiplied(0x6b, 0xe2, 0xb4, 32),
                good: Color32::from_rgb(0x34, 0xd3, 0x99),
                good_tint: Color32::from_rgba_unmultiplied(0x34, 0xd3, 0x99, 30),
                warn: Color32::from_rgb(0xf0, 0xbe, 0x71),
                warn_tint: Color32::from_rgba_unmultiplied(0xf0, 0xbe, 0x71, 30),
                bad: Color32::from_rgb(0xf8, 0x71, 0x71),
                bad_tint: Color32::from_rgba_unmultiplied(0xf8, 0x71, 0x71, 30),
                ram_bar: Color32::from_rgb(0x38, 0xbd, 0xf8),
                caption_rgb: (0x05, 0x1b, 0x14),
                caption_txt_rgb: (0xec, 0xfd, 0xf5),
            },
            ThemeId::PearlLight => Palette {
                bg_root: Color32::from_rgb(0xf2, 0xf2, 0xf7),
                bg_sidebar: Color32::from_rgb(0xf8, 0xf8, 0xfb),
                bg_surface: Color32::from_rgb(0xff, 0xff, 0xff),
                bg_elevated: Color32::from_rgb(0xee, 0xee, 0xf5),
                bg_input: Color32::from_rgb(0xff, 0xff, 0xff),
                hover: Color32::from_rgba_unmultiplied(17, 24, 39, 14),
                border: Color32::from_rgba_unmultiplied(17, 24, 39, 26),
                text_primary: Color32::from_rgb(0x11, 0x18, 0x27),
                text_secondary: Color32::from_rgb(0x4b, 0x55, 0x63),
                text_muted: Color32::from_rgb(0x68, 0x68, 0x78),
                rose: Color32::from_rgb(0xbc, 0x34, 0x5c),
                rose_tint: Color32::from_rgba_unmultiplied(0xbc, 0x34, 0x5c, 22),
                good: Color32::from_rgb(0x06, 0x75, 0x4e),
                good_tint: Color32::from_rgba_unmultiplied(0x06, 0x75, 0x4e, 24),
                warn: Color32::from_rgb(0x8d, 0x56, 0x11),
                warn_tint: Color32::from_rgba_unmultiplied(0x8d, 0x56, 0x11, 24),
                bad: Color32::from_rgb(0xb0, 0x24, 0x41),
                bad_tint: Color32::from_rgba_unmultiplied(0xb0, 0x24, 0x41, 24),
                ram_bar: Color32::from_rgb(0x7c, 0x3a, 0xed),
                caption_rgb: (0xf2, 0xf2, 0xf7),
                caption_txt_rgb: (0x11, 0x18, 0x27),
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_root: Color32,
    pub bg_sidebar: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub bg_input: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub rose: Color32,
    pub rose_tint: Color32,
    pub good: Color32,
    pub good_tint: Color32,
    pub warn: Color32,
    pub warn_tint: Color32,
    pub bad: Color32,
    pub bad_tint: Color32,
    pub ram_bar: Color32,
    pub caption_rgb: (u8, u8, u8),
    pub caption_txt_rgb: (u8, u8, u8),
}

pub fn apply_egui_theme(ctx: &egui::Context, theme: ThemeId) {
    let p = theme.palette();
    let mut visuals = if theme.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.override_text_color = Some(p.text_primary);
    visuals.panel_fill = p.bg_root;
    visuals.window_fill = p.bg_elevated;
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_surface;
    visuals.selection.bg_fill = p.rose_tint;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.rose);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(12);
    visuals.widgets.noninteractive.bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.bg_fill = p.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(9);
    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.rose);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(9);
    visuals.widgets.active.bg_fill = p.rose_tint;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.rose);
    visuals.widgets.active.corner_radius = CornerRadius::same(9);
    ctx.set_visuals(visuals);
}
