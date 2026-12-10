//! Design tokens, wired into egui's style.
//!
//! There are two palettes: **Classic**, the navy and amber the app has always
//! had, and **Blueprint**, the paper and vermilion of kubetitan.com. The choice
//! lives in `settings.json`; the accessors below read whichever is current, so
//! a switch takes effect on the next frame without threading a palette through
//! every draw call.

use std::sync::atomic::{AtomicU8, Ordering};

use eframe::egui;
use egui::{Color32, Stroke};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Classic,
    Blueprint,
}

impl Theme {
    pub const ALL: [Theme; 2] = [Theme::Classic, Theme::Blueprint];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Classic => "Classic",
            Theme::Blueprint => "Blueprint",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Theme::Classic => "Dark navy, amber accent.",
            Theme::Blueprint => "Light paper, vermilion accent. As on kubetitan.com.",
        }
    }

    pub fn palette(self) -> &'static Palette {
        match self {
            Theme::Classic => &CLASSIC,
            Theme::Blueprint => &BLUEPRINT,
        }
    }
}

/// Every colour the app draws with.
pub struct Palette {
    /// egui's own widgets start from its light or its dark visuals.
    pub light: bool,
    pub surface: Color32,
    pub surface_secondary: Color32,
    pub surface_tertiary: Color32,
    pub surface_hover: Color32,
    pub edge: Color32,
    pub edge_hover: Color32,
    pub fg: Color32,
    pub fg_secondary: Color32,
    pub fg_muted: Color32,
    pub accent: Color32,
    pub accent_muted: Color32,
    /// `tbody tr:nth-child(even)` sits just above the surface colour.
    pub stripe: Color32,
    /// The terminal stays dark in every theme: the ANSI colours shells print
    /// are chosen for a dark screen.
    pub term_bg: Color32,
    pub term_fg: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub bad: Color32,
    pub info: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub const CLASSIC: Palette = Palette {
    light: false,
    surface: rgb(0x0b0f14),
    surface_secondary: rgb(0x111821),
    surface_tertiary: rgb(0x1a2431),
    surface_hover: rgb(0x253243),
    // edge = fg@0.16 over surface, computed once
    edge: rgb(0x292e34),
    edge_hover: rgb(0x3a424c),
    fg: rgb(0xe8edf4),
    fg_secondary: rgb(0xc7d0db),
    // fg-muted 58% over surface
    fg_muted: rgb(0x79828c),
    accent: rgb(0xf0bd63),
    // accent@0.25 blended
    accent_muted: rgb(0x453211),
    stripe: rgb(0x0f141a),
    term_bg: rgb(0x070a0e),
    term_fg: rgb(0xe8edf4),
    ok: rgb(0x68d391),
    warn: rgb(0xf6ad55),
    bad: rgb(0xfc8181),
    info: rgb(0x63b3ed),
};

/// kubetitan.com's light tokens: paper, mat, card, ink and vermilion. Status
/// colours are darkened until they read as text on paper (4.5:1 or better).
pub const BLUEPRINT: Palette = Palette {
    light: true,
    surface: rgb(0xf7f7f5),           // --paper
    surface_secondary: rgb(0xededea), // --mat
    surface_tertiary: rgb(0xffffff),  // --card
    surface_hover: rgb(0xe2e2de),     // --rule
    edge: rgb(0xd6d6d1),
    edge_hover: rgb(0xa9a9a3),
    fg: rgb(0x111113),           // --ink
    fg_secondary: rgb(0x3f3f46), // --body
    fg_muted: rgb(0x5f5f66),     // --mute
    accent: rgb(0xc92d1b),       // vermilion
    // a vermilion tint, light enough that vermilion text on it holds 4.6:1
    accent_muted: rgb(0xf9e9e6),
    stripe: rgb(0xf1f1ee),
    term_bg: rgb(0x0d1015),
    term_fg: rgb(0xe8edf4),
    ok: rgb(0x1b7a43),
    warn: rgb(0x9a5300),
    bad: rgb(0xb4231a),
    info: rgb(0x1d64a8),
};

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The theme being drawn.
pub fn current() -> Theme {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Theme::Blueprint,
        _ => Theme::Classic,
    }
}

fn p() -> &'static Palette {
    current().palette()
}

pub fn surface() -> Color32 {
    p().surface
}
pub fn surface_secondary() -> Color32 {
    p().surface_secondary
}
pub fn surface_tertiary() -> Color32 {
    p().surface_tertiary
}
pub fn surface_hover() -> Color32 {
    p().surface_hover
}
pub fn edge() -> Color32 {
    p().edge
}
pub fn edge_hover() -> Color32 {
    p().edge_hover
}
pub fn fg() -> Color32 {
    p().fg
}
pub fn fg_secondary() -> Color32 {
    p().fg_secondary
}
pub fn fg_muted() -> Color32 {
    p().fg_muted
}
pub fn accent() -> Color32 {
    p().accent
}
pub fn accent_muted() -> Color32 {
    p().accent_muted
}
pub fn stripe() -> Color32 {
    p().stripe
}
pub fn term_bg() -> Color32 {
    p().term_bg
}
pub fn term_fg() -> Color32 {
    p().term_fg
}
pub fn ok() -> Color32 {
    p().ok
}
pub fn warn() -> Color32 {
    p().warn
}
pub fn bad() -> Color32 {
    p().bad
}
pub fn info() -> Color32 {
    p().info
}

/// Blend towards transparent, for tints and disabled fills.
pub fn alpha(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * factor.clamp(0.0, 1.0)) as u8,
    )
}

pub fn phase_color(phase: &str) -> Color32 {
    match phase {
        "Running" => ok(),
        "Pending" | "Terminating" | "ContainerCreating" => warn(),
        "Succeeded" => info(),
        "Failed"
        | "CrashLoopBackOff"
        | "Unknown"
        | "Error"
        | "OOMKilled"
        | "ImagePullBackOff"
        | "ErrImagePull"
        | "CreateContainerConfigError" => bad(),
        init if init.starts_with("Init:") => {
            if init.contains("Error") || init.contains("BackOff") {
                bad()
            } else {
                warn()
            }
        }
        _ => fg_muted(),
    }
}

/// Make `theme` the current one and apply it to the egui context. Called at
/// startup and again whenever the setting changes.
pub fn install(ctx: &egui::Context, theme: Theme) {
    CURRENT.store(theme as u8, Ordering::Relaxed);
    let c = theme.palette();

    // One egui theme slot, refilled from the palette: the app never follows the
    // system's light or dark preference, only its own setting.
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        let v = &mut style.visuals;
        *v = if c.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };

        v.panel_fill = c.surface; // central table area
        v.window_fill = c.surface_secondary;
        v.extreme_bg_color = c.surface_tertiary; // text inputs, log pane bg
        v.faint_bg_color = c.surface_tertiary; // striped table rows
        v.window_stroke = Stroke::new(1.0, c.edge);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.edge);

        v.widgets.hovered.bg_fill = c.surface_hover;
        v.widgets.active.bg_fill = c.accent_muted;
        v.widgets.active.fg_stroke = Stroke::new(1.0, c.accent);
        v.selection.bg_fill = c.accent_muted;
        v.selection.stroke = Stroke::new(1.0, c.accent);

        v.override_text_color = Some(c.fg);
        v.hyperlink_color = c.accent;

        // Vue: menu-item px-3 py-1 (28px rows); real buttons get px-4 py-2 per-call
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 4.0);
        s.menu_margin = egui::Margin::symmetric(4, 4);
        s.menu_spacing = 4.0;
        s.interact_size.y = 28.0;
        s.icon_width_inner = 16.0;
        s.icon_width = 24.0;

        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            // The Vue's stylesheet carries no `border-radius` at all: its
            // buttons, selects, inputs and badges are all square. Rounded
            // corners here were a divergence, not a style.
            w.corner_radius = egui::CornerRadius::ZERO;
        }
        v.menu_corner_radius = egui::CornerRadius::ZERO;
        v.window_corner_radius = egui::CornerRadius::ZERO;
        v.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;

        style.text_styles = [
            (egui::TextStyle::Heading, egui::FontId::proportional(16.0)),
            (egui::TextStyle::Body, egui::FontId::proportional(14.0)),
            (egui::TextStyle::Button, egui::FontId::proportional(14.0)),
            (egui::TextStyle::Small, egui::FontId::proportional(11.0)),
            (egui::TextStyle::Monospace, egui::FontId::monospace(13.0)),
        ]
        .into();
    });

    // One wheel notch should move a few rows of a table, not one. egui's native
    // default is 40 points per line — measured: a single 44-pixel row here, which
    // is what makes scrolling feel like it barely moves. A trackpad is unaffected:
    // it reports points, not lines.
    ctx.options_mut(|options| options.input_options.line_scroll_speed = 80.0);
}
