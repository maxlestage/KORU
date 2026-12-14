//! The look of the interface: the website's colours, round buttons, the phone's own
//! fonts (with its emojis), everything larger with « Taille des boutons et du texte »
//! and starker with « Contraste élevé ».

use godot::classes::{FontVariation, StyleBoxFlat, SystemFont, Theme};
use godot::prelude::*;

/// The colours of the website (`--bg`, `--fern`…), or of high contrast.
pub struct Palette {
    pub back: Color,
    pub panel: Color,
    pub button: Color,
    pub button_down: Color,
    pub main: Color,
    pub main_text: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub lit: Color,
    pub line: Color,
}

pub fn palette(high_contrast: bool) -> Palette {
    if high_contrast {
        Palette {
            back: Color::from_rgba(0.0, 0.0, 0.0, 0.92),
            panel: Color::from_rgba(0.0, 0.0, 0.0, 0.97),
            button: Color::from_rgb(0.0, 0.0, 0.0),
            button_down: Color::from_rgb(0.2, 0.2, 0.2),
            main: Color::from_rgb(1.0, 0.86, 0.0),
            main_text: Color::from_rgb(0.0, 0.0, 0.0),
            text: Color::from_rgb(1.0, 1.0, 1.0),
            dim: Color::from_rgb(0.9, 0.9, 0.9),
            accent: Color::from_rgb(1.0, 0.86, 0.0),
            lit: Color::from_rgb(1.0, 0.86, 0.0),
            line: Color::from_rgb(1.0, 1.0, 1.0),
        }
    } else {
        Palette {
            back: Color::from_rgba(0.024, 0.098, 0.102, 0.78),
            panel: Color::from_rgba(0.024, 0.098, 0.102, 0.96),
            button: Color::from_rgba(0.059, 0.188, 0.172, 0.92),
            button_down: Color::from_rgba(0.12, 0.3, 0.27, 0.95),
            main: Color::from_rgb(0.42, 0.86, 0.58),
            main_text: Color::from_rgb(0.024, 0.137, 0.102),
            text: Color::from_rgb(0.95, 0.97, 0.95),
            dim: Color::from_rgb(0.72, 0.8, 0.78),
            accent: Color::from_rgb(1.0, 0.81, 0.43),
            lit: Color::from_rgb(1.0, 0.81, 0.2),
            line: Color::from_rgba(1.0, 1.0, 1.0, 0.14),
        }
    }
}

fn box_of(fill: Color, border: Color, width: i32, radius: i32, pad: f32) -> Gd<StyleBoxFlat> {
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(fill);
    b.set_border_color(border);
    b.set_border_width_all(width);
    b.set_corner_radius_all(radius);
    b.set_content_margin_all(pad);
    b
}

/// The phone's sans-serif font, with its emojis as a fallback.
fn font(bold: bool) -> Gd<FontVariation> {
    let mut emoji = SystemFont::new_gd();
    emoji.set_font_names(&PackedStringArray::from(&[
        GString::from("Noto Color Emoji"),
        GString::from("Apple Color Emoji"),
        GString::from("Segoe UI Emoji"),
    ]));
    let mut sans = SystemFont::new_gd();
    sans.set_font_names(&PackedStringArray::from(&[
        GString::from("Roboto"),
        GString::from("Helvetica Neue"),
        GString::from("Noto Sans"),
        GString::from("DejaVu Sans"),
        GString::from("sans-serif"),
    ]));
    sans.set_font_weight(if bold { 800 } else { 400 });
    let mut fallbacks = Array::<Gd<godot::classes::Font>>::new();
    fallbacks.push(&emoji.upcast::<godot::classes::Font>());
    sans.set_fallbacks(&fallbacks);
    let mut v = FontVariation::new_gd();
    v.set_base_font(&sans);
    v
}

/// The theme for a size (`scale`: 1 to 2) and a contrast.
pub fn theme(scale: f32, high_contrast: bool) -> Gd<Theme> {
    let p = palette(high_contrast);
    let mut t = Theme::new_gd();
    let size = (22.0 * scale).round() as i32;
    let radius = (20.0 * scale.sqrt()) as i32;
    let edge = if high_contrast { 3 } else { 1 };
    t.set_default_font(&font(false));
    t.set_default_font_size(size);
    let bold = font(true);
    for kind in ["Button", "Label", "RichTextLabel"] {
        t.set_color("font_color", kind, p.text);
    }
    t.set_font("font", "Button", &bold);
    for (state, fill) in [
        ("normal", p.button),
        ("hover", p.button),
        ("pressed", p.button_down),
        ("disabled", p.button),
        ("focus", Color::from_rgba(0.0, 0.0, 0.0, 0.0)),
    ] {
        let width = if state == "focus" { 4 } else { edge };
        let border = if state == "focus" { p.lit } else { p.line };
        t.set_stylebox(
            state,
            "Button",
            &box_of(fill, border, width, radius, 14.0 * scale),
        );
    }
    for c in [
        "font_hover_color",
        "font_pressed_color",
        "font_focus_color",
        "font_hover_pressed_color",
    ] {
        t.set_color(c, "Button", p.text);
    }
    // The first button, under the thumb and lit first: green (yellow in high contrast).
    t.set_type_variation("MainButton", "Button");
    for state in ["normal", "hover", "pressed", "focus"] {
        let fill = if state == "pressed" {
            p.main.darkened(0.15)
        } else {
            p.main
        };
        let border = if state == "focus" { p.lit } else { p.main };
        t.set_stylebox(
            state,
            "MainButton",
            &box_of(fill, border, 3, radius, 16.0 * scale),
        );
    }
    for c in [
        "font_color",
        "font_hover_color",
        "font_pressed_color",
        "font_focus_color",
    ] {
        t.set_color(c, "MainButton", p.main_text);
    }
    // The button the scanning light is on.
    t.set_type_variation("LitButton", "Button");
    for state in ["normal", "hover", "pressed", "focus"] {
        t.set_stylebox(
            state,
            "LitButton",
            &box_of(p.button_down, p.lit, 6, radius, 14.0 * scale),
        );
    }
    // A choice already made in the settings.
    t.set_type_variation("ChosenButton", "Button");
    for state in ["normal", "hover", "pressed", "focus"] {
        t.set_stylebox(
            state,
            "ChosenButton",
            &box_of(p.button_down, p.accent, 4, radius, 14.0 * scale),
        );
    }
    t.set_stylebox(
        "panel",
        "PanelContainer",
        &box_of(p.back, p.line, edge, radius, 16.0 * scale),
    );
    t.set_type_variation("Sheet", "PanelContainer");
    t.set_stylebox(
        "panel",
        "Sheet",
        &box_of(p.panel, p.line, edge, 0, 20.0 * scale),
    );
    t.set_type_variation("Small", "Label");
    t.set_font_size("font_size", "Small", (17.0 * scale).round() as i32);
    t.set_color("font_color", "Small", p.dim);
    t.set_type_variation("Accent", "Label");
    t.set_font_size("font_size", "Accent", (17.0 * scale).round() as i32);
    t.set_color("font_color", "Accent", p.accent);
    t.set_font("font", "Accent", &bold);
    t.set_type_variation("Title", "Label");
    t.set_font_size("font_size", "Title", (28.0 * scale).round() as i32);
    t.set_font("font", "Title", &bold);
    t
}
