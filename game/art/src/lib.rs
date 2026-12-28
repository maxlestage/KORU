//! The koru logo, as SVG written in Rust, shared by the website, the game's 2D interface
//! and its icons.

use std::fmt::Write;

/// The points of a koru: a spiral that unwinds from its centre, then a stem.
/// `(cx, cy)` is the centre of the spiral, `size` its outer radius.
pub fn koru_path(cx: f64, cy: f64, size: f64, turns: f64) -> String {
    let steps = (turns * 36.0) as usize;
    let total = turns * std::f64::consts::TAU;
    let start = 0.9;
    let mut d = String::new();
    let mut last = (cx, cy);
    for i in 0..=steps {
        let t = start + (total - start) * i as f64 / steps as f64;
        // An Archimedean spiral, tightened near the centre.
        let r = size * (t / total).powf(1.15);
        let x = cx + r * t.cos();
        let y = cy + r * t.sin();
        let _ = write!(d, "{}{:.2} {:.2}", if i == 0 { "M" } else { " L" }, x, y);
        last = (x, y);
    }
    // The stem: from the outer end of the spiral down to the ground, curving.
    let (x, y) = last;
    let _ = write!(
        d,
        " C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
        x + size * 0.15,
        y + size * 0.9,
        cx - size * 0.1,
        cy + size * 1.4,
        cx + size * 0.25,
        cy + size * 2.1
    );
    d
}

/// The koru logo: the spiral alone, coloured with `currentColor` (no background).
pub fn logo_mark(class: &str) -> String {
    format!(
        r#"<svg class="{class}" viewBox="0 0 100 100" aria-hidden="true" focusable="false"><path class="logo__spiral" pathLength="1" d="{}" fill="none" stroke="currentColor" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/><circle class="logo__seed" cx="47" cy="40" r="5.5" fill="currentColor"/></svg>"#,
        koru_path(47.0, 40.0, 28.0, 2.1)
    )
}

/// The app icon: the spiral on a night-to-fern gradient. `padding` shrinks the drawing
/// (maskable icons keep their content in the central safe zone).
pub fn app_icon(padding: f64, rounded: bool) -> String {
    let scale = 1.0 - padding * 2.0;
    let offset = 100.0 * padding;
    let radius = if rounded { 22 } else { 0 };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#123b33"/><stop offset="1" stop-color="#06201c"/></linearGradient><linearGradient id="fg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#b8f5a8"/><stop offset="1" stop-color="#4fcf8a"/></linearGradient><radialGradient id="glow" cx="0.5" cy="0.42" r="0.5"><stop offset="0" stop-color="#ffcf6e" stop-opacity="0.45"/><stop offset="1" stop-color="#ffcf6e" stop-opacity="0"/></radialGradient></defs><rect width="100" height="100" rx="{radius}" fill="url(#bg)"/><circle cx="50" cy="44" r="42" fill="url(#glow)"/><g transform="translate({offset} {offset}) scale({scale})"><path d="{}" fill="none" stroke="url(#fg)" stroke-width="9" stroke-linecap="round" stroke-linejoin="round"/><circle cx="47" cy="40" r="5.5" fill="#ffd27a"/></g></svg>"##,
        koru_path(47.0, 40.0, 28.0, 2.1)
    )
}
