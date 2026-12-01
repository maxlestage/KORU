//! The illustrations of the site, drawn in Rust: the koru logo, the creatures, the
//! landscapes and the icons, as SVG. The same drawings become the PNG icons of the app.

use std::fmt::Write;

/// A creature of the site: its name (the same in every language), its colours (body,
/// belly, accent) and its drawing.
pub struct Creature {
    pub name: &'static str,
    pub key: &'static str,
    pub colors: (&'static str, &'static str, &'static str),
}

pub const CREATURES: [Creature; 6] = [
    Creature {
        name: "Fernu",
        key: "fernu",
        colors: ("#5fd38d", "#c9f7c9", "#2f9d63"),
    },
    Creature {
        name: "Pebbo",
        key: "pebbo",
        colors: ("#9aa7b8", "#d9e0ea", "#6b7a8f"),
    },
    Creature {
        name: "Lumi",
        key: "lumi",
        colors: ("#ffd45c", "#fff3bf", "#f5a524"),
    },
    Creature {
        name: "Ondo",
        key: "ondo",
        colors: ("#5cb8ff", "#d4ecff", "#2f7fd6"),
    },
    Creature {
        name: "Braiso",
        key: "braiso",
        colors: ("#ff8a4c", "#ffd9b8", "#e5482e"),
    },
    Creature {
        name: "Plumo",
        key: "plumo",
        colors: ("#c4b2ff", "#f1ecff", "#8f74f0"),
    },
];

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

/// The Open Graph image (1200 × 630): a landscape, the logo and the creatures.
pub fn og_image() -> String {
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0b2a3a"/><stop offset="0.6" stop-color="#174a45"/><stop offset="1" stop-color="#f3a86b"/></linearGradient><linearGradient id="fg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d6ffc9"/><stop offset="1" stop-color="#4fcf8a"/></linearGradient></defs><rect width="1200" height="630" fill="url(#sky)"/><circle cx="930" cy="190" r="120" fill="#ffd27a" opacity="0.9"/><path d="M0 470 C200 380 380 430 600 400 S1000 340 1200 420 V630 H0z" fill="#1d5c4b"/><path d="M0 540 C250 480 450 520 700 500 S1050 470 1200 520 V630 H0z" fill="#123f35"/>"##,
    );
    let _ = write!(
        s,
        r##"<g transform="translate(120 120) scale(3.4)"><path d="{}" fill="none" stroke="url(#fg)" stroke-width="9" stroke-linecap="round"/><circle cx="47" cy="40" r="5.5" fill="#ffd27a"/></g>"##,
        koru_path(47.0, 40.0, 28.0, 2.1)
    );
    for (i, c) in CREATURES.iter().enumerate() {
        let x = 470 + (i as i32 % 3) * 230 - if i >= 3 { 115 } else { 0 };
        let y = if i < 3 { 300 } else { 430 };
        let _ = write!(
            s,
            r#"<g transform="translate({x} {y}) scale(1.4)">{}</g>"#,
            creature_body(c, 0)
        );
    }
    s.push_str("</svg>");
    s
}

/// A creature, as an inline SVG animated by the stylesheet (blinking, breathing…).
pub fn creature(c: &Creature, stage: usize, class: &str) -> String {
    format!(
        r#"<svg class="cr cr--{} {class}" viewBox="0 0 120 120" aria-hidden="true" focusable="false">{}</svg>"#,
        c.key,
        creature_body(c, stage)
    )
}

/// The eyes, shared by every creature: they blink with `.cr__eye`.
fn eyes(lx: f64, rx: f64, y: f64, r: f64) -> String {
    format!(
        r##"<g class="cr__eyes"><g class="cr__eye"><ellipse cx="{lx}" cy="{y}" rx="{r}" ry="{ry}" fill="#1b2430"/><circle cx="{gx}" cy="{gy}" r="{g}" fill="#fff"/></g><g class="cr__eye"><ellipse cx="{rx}" cy="{y}" rx="{r}" ry="{ry}" fill="#1b2430"/><circle cx="{hx}" cy="{gy}" r="{g}" fill="#fff"/></g></g>"##,
        ry = r * 1.2,
        gx = lx + r * 0.35,
        hx = rx + r * 0.35,
        gy = y - r * 0.45,
        g = r * 0.42,
    )
}

fn cheeks(lx: f64, rx: f64, y: f64) -> String {
    format!(
        r##"<ellipse class="cr__cheek" cx="{lx}" cy="{y}" rx="5" ry="3" fill="#ff7f9c" opacity=".55"/><ellipse class="cr__cheek" cx="{rx}" cy="{y}" rx="5" ry="3" fill="#ff7f9c" opacity=".55"/>"##
    )
}

fn smile(x: f64, y: f64) -> String {
    format!(
        r##"<path d="M{} {y} q4 4 8 0" fill="none" stroke="#1b2430" stroke-width="2.2" stroke-linecap="round"/>"##,
        x - 4.0
    )
}

/// The drawing of a creature at a stage of evolution (0, 1 or 2), in a 120 × 120 box.
pub fn creature_body(c: &Creature, stage: usize) -> String {
    let (body, belly, accent) = c.colors;
    let shadow = r##"<ellipse class="cr__shadow" cx="60" cy="108" rx="30" ry="5" fill="#000" opacity=".22"/>"##;
    let inner = match c.key {
        "fernu" => {
            let crown = match stage {
                0 => String::new(),
                1 => format!(
                    r##"<path class="cr__leaf" d="M60 30 q-8 -16 4 -22 q6 12 -4 22z" fill="{accent}"/>"##
                ),
                _ => format!(
                    r##"<path class="cr__leaf" d="M60 30 q-8 -16 4 -22 q6 12 -4 22z" fill="{accent}"/><path class="cr__leaf cr__leaf--2" d="M52 33 q-16 -8 -14 -20 q12 4 14 20z" fill="{body}"/><path class="cr__leaf cr__leaf--3" d="M68 33 q16 -8 14 -20 q-12 4 -14 20z" fill="{body}"/><circle class="cr__glow" cx="60" cy="12" r="3.5" fill="#ffd27a"/>"##
                ),
            };
            let tail = koru_path(96.0, 62.0, 11.0 + stage as f64 * 2.0, 1.6);
            format!(
                r##"<path class="cr__tail" d="{tail}" fill="none" stroke="{accent}" stroke-width="5" stroke-linecap="round"/><path class="cr__ear" d="M36 44 q-18 -10 -14 -26 q14 6 20 20z" fill="{accent}"/><path class="cr__ear cr__ear--r" d="M84 44 q18 -10 14 -26 q-14 6 -20 20z" fill="{accent}"/>{crown}<ellipse class="cr__body" cx="60" cy="70" rx="34" ry="32" fill="{body}"/><ellipse cx="60" cy="82" rx="20" ry="16" fill="{belly}"/><ellipse cx="48" cy="52" rx="8" ry="5" fill="#fff" opacity=".35"/>{}{}{}<ellipse cx="44" cy="100" rx="8" ry="5" fill="{accent}"/><ellipse cx="76" cy="100" rx="8" ry="5" fill="{accent}"/>"##,
                eyes(49.0, 71.0, 64.0, 5.0),
                cheeks(42.0, 78.0, 74.0),
                smile(60.0, 76.0)
            )
        }
        "pebbo" => format!(
            r##"<path class="cr__body" d="M22 92 q-6 -40 26 -56 q30 -12 48 10 q14 20 6 46 q-4 10 -40 10 q-36 0 -40 -10z" fill="{body}"/><path d="M38 40 q8 -10 18 -6 q-6 2 -8 10z" fill="#5fd38d"/><path d="M44 38 q2 -10 10 -12 q-2 6 0 12z" fill="#2f9d63"/><ellipse cx="60" cy="86" rx="22" ry="12" fill="{belly}"/><circle cx="84" cy="62" r="4" fill="{accent}" opacity=".6"/><circle cx="32" cy="76" r="3" fill="{accent}" opacity=".6"/><path class="cr__sleep" d="M44 66 q5 4 10 0 M66 66 q5 4 10 0" fill="none" stroke="#1b2430" stroke-width="2.4" stroke-linecap="round"/>{}<path d="M56 78 q4 2 8 0" fill="none" stroke="#1b2430" stroke-width="2" stroke-linecap="round"/><text class="cr__z" x="88" y="30" font-size="14" font-weight="800" fill="{belly}">z</text><text class="cr__z cr__z--2" x="98" y="18" font-size="10" font-weight="800" fill="{belly}">z</text>"##,
            cheeks(40.0, 80.0, 74.0)
        ),
        "lumi" => format!(
            r##"<circle class="cr__glow" cx="60" cy="62" r="44" fill="{body}" opacity=".18"/><path class="cr__wing" d="M42 50 q-30 -26 -30 4 q6 16 30 6z" fill="#fff" opacity=".75"/><path class="cr__wing cr__wing--r" d="M78 50 q30 -26 30 4 q-6 16 -30 6z" fill="#fff" opacity=".75"/><path d="M52 30 q-6 -14 -14 -14 M68 30 q6 -14 14 -14" fill="none" stroke="{accent}" stroke-width="2.5" stroke-linecap="round"/><circle cx="38" cy="16" r="3.5" fill="{body}"/><circle cx="82" cy="16" r="3.5" fill="{body}"/><circle class="cr__body" cx="60" cy="64" r="28" fill="{body}"/><circle cx="60" cy="72" r="16" fill="{belly}"/><ellipse cx="50" cy="50" rx="7" ry="4" fill="#fff" opacity=".5"/>{}{}{}"##,
            eyes(51.0, 69.0, 60.0, 4.5),
            cheeks(44.0, 76.0, 70.0),
            smile(60.0, 72.0)
        ),
        "ondo" => format!(
            r##"<path d="M30 40 q10 -24 34 -20 q-10 4 -8 12 q12 -10 26 -2 q-14 0 -16 10z" fill="{accent}"/><path class="cr__body" d="M60 26 q36 0 38 46 q2 30 -38 30 q-40 0 -38 -30 q2 -46 38 -46z" fill="{body}"/><ellipse cx="60" cy="82" rx="22" ry="16" fill="{belly}"/><path class="cr__fin" d="M24 84 q-16 4 -18 16 q14 2 22 -8z" fill="{accent}"/><path class="cr__fin cr__fin--r" d="M96 84 q16 4 18 16 q-14 2 -22 -8z" fill="{accent}"/><ellipse cx="46" cy="44" rx="8" ry="5" fill="#fff" opacity=".4"/>{}{}{}<circle class="cr__bubble" cx="100" cy="40" r="5" fill="none" stroke="{belly}" stroke-width="2"/><circle class="cr__bubble cr__bubble--2" cx="108" cy="24" r="3" fill="none" stroke="{belly}" stroke-width="2"/>"##,
            eyes(49.0, 71.0, 62.0, 5.0),
            cheeks(42.0, 78.0, 72.0),
            smile(60.0, 74.0)
        ),
        "braiso" => format!(
            r##"<path class="cr__flame" d="M60 6 q16 18 10 30 q12 -6 10 -18 q18 22 4 40 h-48 q-14 -18 4 -40 q-2 12 10 18 q-6 -12 10 -30z" fill="{accent}"/><path class="cr__flame cr__flame--2" d="M60 22 q10 12 6 22 q8 -4 6 -10 q8 14 -2 24 h-20 q-10 -10 -2 -24 q-2 6 6 10 q-4 -10 6 -22z" fill="#ffd27a"/><ellipse class="cr__body" cx="60" cy="72" rx="32" ry="30" fill="{body}"/><ellipse cx="60" cy="84" rx="18" ry="14" fill="{belly}"/><path d="M28 70 q-14 -2 -16 -14 q12 -2 18 8z M92 70 q14 -2 16 -14 q-12 -2 -18 8z" fill="{body}"/><ellipse cx="48" cy="56" rx="7" ry="4" fill="#fff" opacity=".35"/>{}{}{}<ellipse cx="46" cy="101" rx="8" ry="4.5" fill="{accent}"/><ellipse cx="74" cy="101" rx="8" ry="4.5" fill="{accent}"/>"##,
            eyes(49.0, 71.0, 68.0, 5.0),
            cheeks(42.0, 78.0, 78.0),
            smile(60.0, 80.0)
        ),
        _ => format!(
            r##"<path d="M58 22 q-6 -16 6 -20 q0 10 4 14 q4 -8 12 -6 q-8 6 -10 14z" fill="{accent}"/><path class="cr__wing" d="M30 62 q-26 -6 -26 18 q16 6 30 -4z" fill="{belly}"/><path class="cr__wing cr__wing--r" d="M90 62 q26 -6 26 18 q-16 6 -30 -4z" fill="{belly}"/><circle class="cr__body" cx="60" cy="64" r="32" fill="{body}"/><ellipse cx="60" cy="78" rx="20" ry="16" fill="{belly}"/><path d="M56 70 l4 6 l4 -6z" fill="#ffb347"/><ellipse cx="48" cy="46" rx="8" ry="5" fill="#fff" opacity=".4"/>{}{}<path d="M48 96 v8 M72 96 v8" stroke="#ffb347" stroke-width="3" stroke-linecap="round"/>"##,
            eyes(49.0, 71.0, 60.0, 5.0),
            cheeks(42.0, 78.0, 70.0)
        ),
    };
    let scale = 1.0 + stage as f64 * 0.06;
    format!(
        r#"{shadow}<g class="cr__all" transform="translate(60 108) scale({scale}) translate(-60 -108)">{inner}</g>"#
    )
}

/// The landscape behind the hero, in layers that move at different speeds.
pub fn hero_scene() -> String {
    let mut ferns = String::new();
    for (i, (x, y, s, flip)) in [
        (20.0, 248.0, 13.0, false),
        (74.0, 262.0, 9.0, true),
        (318.0, 250.0, 14.0, true),
        (372.0, 266.0, 9.0, false),
        (190.0, 276.0, 8.0, false),
    ]
    .iter()
    .enumerate()
    {
        let transform = if *flip {
            format!(r#" transform="translate({} 0) scale(-1 1)""#, x * 2.0)
        } else {
            String::new()
        };
        let _ = write!(
            ferns,
            r#"<path class="fern fern--{i}" pathLength="1"{transform} d="{}" fill="none" stroke="currentColor" stroke-width="{:.1}" stroke-linecap="round"/>"#,
            koru_path(*x, *y - s * 2.2, *s, 1.7),
            s * 0.28 + 1.0
        );
    }
    format!(
        r##"<svg class="scene" viewBox="0 0 400 300" preserveAspectRatio="xMidYMax slice" aria-hidden="true" focusable="false">
<g class="scene__far" data-parallax="0.08"><path d="M0 190 L40 150 L70 172 L120 118 L165 165 L200 138 L240 170 L290 112 L330 160 L370 135 L400 158 V300 H0z" fill="#174c4a"/><path d="M120 118 L134 132 L124 130 L114 136z M290 112 L304 128 L292 125 L280 130z" fill="#e7f4ef" opacity=".55"/></g>
<g class="scene__island" data-parallax="0.18"><g class="float"><path d="M250 92 q30 -8 60 0 q-6 22 -30 30 q-24 -8 -30 -30z" fill="#2c6b55"/><path d="M250 92 q30 -8 60 0 q-30 6 -60 0z" fill="#5fd38d"/><path d="M280 92 v-22" stroke="#6b4a3a" stroke-width="3"/><circle cx="280" cy="64" r="12" fill="#3fa874"/><circle cx="272" cy="70" r="8" fill="#4fcf8a"/><circle cx="289" cy="70" r="8" fill="#2f9d63"/><path class="fall" d="M296 112 q2 20 0 40" stroke="#8fd3ff" stroke-width="2" stroke-dasharray="4 6" fill="none"/></g></g>
<g class="scene__island scene__island--2" data-parallax="0.12"><g class="float float--slow"><path d="M60 70 q20 -6 40 0 q-4 16 -20 20 q-16 -4 -20 -20z" fill="#2c6b55"/><path d="M60 70 q20 -6 40 0 q-20 4 -40 0z" fill="#5fd38d"/></g></g>
<g class="scene__mid" data-parallax="0.04"><path d="M0 222 C60 196 120 210 180 202 S300 180 400 206 V300 H0z" fill="#1f6151"/></g>
<g class="scene__near"><path d="M0 252 C70 236 140 248 210 240 S330 228 400 246 V300 H0z" fill="#134236"/><g class="ferns" color="#5fd38d">{ferns}</g></g>
</svg>"##
    )
}

/// Wavy separator between two sections.
pub fn wave(class: &str) -> String {
    format!(
        r#"<svg class="wave {class}" viewBox="0 0 1200 60" preserveAspectRatio="none" aria-hidden="true" focusable="false"><path class="wave__a" d="M0 30 C150 0 300 60 450 30 S750 0 900 30 S1050 60 1200 30 V60 H0z"/><path class="wave__b" d="M0 40 C200 14 400 60 600 38 S1000 14 1200 40 V60 H0z"/></svg>"#
    )
}

/// The stroke icons of the site (24 × 24).
pub fn icon(name: &str) -> String {
    let d = match name {
        "hand" => {
            "M7 12V6.5a1.5 1.5 0 0 1 3 0V11M10 10V4.5a1.5 1.5 0 0 1 3 0V10M13 10V5.5a1.5 1.5 0 0 1 3 0V11M16 11V8.5a1.5 1.5 0 0 1 3 0V14a7 7 0 0 1-7 7h-1a6 6 0 0 1-4.9-2.6L3.6 14.5a1.6 1.6 0 0 1 2.6-1.9L7 13.6"
        }
        "mirror" => "M12 3v18M8 7l-5 5 5 5M16 7l5 5-5 5",
        "clock" => "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M12 7v5l3 2M4 4l16 16",
        "tap" => {
            "M10 11V5.5a2 2 0 0 1 4 0V11l3.7.8a2 2 0 0 1 1.6 2.3L18.5 20H11l-3.6-4.3a1.7 1.7 0 0 1 2.5-2.3L10 13.5M6 7.5a6 6 0 0 1 2-4M18 7.5a6 6 0 0 0-2-4"
        }
        "target" => {
            "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M12 7.5a4.5 4.5 0 1 1 0 9a4.5 4.5 0 0 1 0-9M12 11.2a.8.8 0 1 1 0 1.6a.8.8 0 0 1 0-1.6"
        }
        "speed" => "M3.5 16a8.5 8.5 0 1 1 17 0M12 16l4.5-5M7 16h.01M17 16h.01",
        "vibrate" => {
            "M9 4h6a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM4.5 9v6M19.5 9v6M1.5 11v2M22.5 11v2"
        }
        "save" => "M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6",
        "compass" => "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M15.5 8.5l-2 5-5 2 2-5z",
        "eye" => {
            "M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12zM12 9a3 3 0 1 1 0 6a3 3 0 0 1 0-6"
        }
        "heart" => {
            "M12 20s-7.2-4.4-9-9.2A4.8 4.8 0 0 1 12 7.6a4.8 4.8 0 0 1 9 3.2C19.2 15.6 12 20 12 20z"
        }
        "sparkles" => {
            "M11 3l1.8 5.2L18 10l-5.2 1.8L11 17l-1.8-5.2L4 10l5.2-1.8zM19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z"
        }
        "swords" => {
            "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M16 16l4 4M9.5 6.5L13 3h3v3l-3.5 3.5M3 13l6 6M5 17l-2 2"
        }
        "paw" => {
            "M8 6.5a1.8 1.8 0 1 1 0 .01M16 6.5a1.8 1.8 0 1 1 0 .01M4.5 11a1.6 1.6 0 1 1 0 .01M19.5 11a1.6 1.6 0 1 1 0 .01M12 11c3 0 6 4.5 6 7a2.5 2.5 0 0 1-3 2.4c-1-.3-2-.6-3-.6s-2 .3-3 .6A2.5 2.5 0 0 1 6 18c0-2.5 3-7 6-7z"
        }
        "flag" => "M5 21V4M5 4h12l-2.5 4L17 12H5",
        "bag" => "M5 8h14l-1 12.5H6zM9 8V6.5a3 3 0 0 1 6 0V8",
        "chart" => "M4 20h16M6 16l4-4 3 3 6-7M15 8h4v4",
        "access" => {
            "M12 3.2a1.6 1.6 0 1 1 0 3.2a1.6 1.6 0 0 1 0-3.2M5 8.5l7 1.5 7-1.5M12 10v4.5l-3 6M12 14.5l3 6"
        }
        "star" => "M12 3l2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z",
        "bell" => "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 20.5a2 2 0 0 0 4 0",
        "pointer" => "M6 3l12 7-5.2 1.6L10.4 17zM13 12l5 5",
        "menu" => "M4 7h16M4 12h16M4 17h16",
        "close" => "M6 6l12 12M18 6L6 18",
        "globe" => {
            "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M3 12h18M12 3c2.6 2.6 3.6 5.6 3.6 9s-1 6.4-3.6 9c-2.6-2.6-3.6-5.6-3.6-9s1-6.4 3.6-9"
        }
        "up" => "M12 19V5M6 11l6-6 6 6",
        "right" => "M5 12h14M13 6l6 6-6 6",
        "down" => "M12 5v14M6 13l6 6 6-6",
        "pause" => "M9 6v12M15 6v12",
        "play" => "M8 5l11 7-11 7z",
        "home" => "M4 11l8-7 8 7v9h-5v-6H9v6H4z",
        "code" => "M8 7l-5 5 5 5M16 7l5 5-5 5M14 4l-4 16",
        "alert" => "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M12 8v5M12 16h.01",
        "shield" => "M12 3l8 3v6c0 4.5-3.4 8.3-8 9-4.6-.7-8-4.5-8-9V6zM8.5 12l2.5 2.5 4.5-5",
        "offline" => {
            "M2 8.8a15 15 0 0 1 20 0M5 12.5a10 10 0 0 1 14 0M8.5 16a5 5 0 0 1 7 0M12 19.5h.01"
        }
        "phone" => {
            "M8 2.5h8a1.5 1.5 0 0 1 1.5 1.5v16a1.5 1.5 0 0 1-1.5 1.5H8A1.5 1.5 0 0 1 6.5 20V4A1.5 1.5 0 0 1 8 2.5zM11 18.5h2"
        }
        "tablet" => {
            "M6 2.5h12a1.5 1.5 0 0 1 1.5 1.5v16a1.5 1.5 0 0 1-1.5 1.5H6A1.5 1.5 0 0 1 4.5 20V4A1.5 1.5 0 0 1 6 2.5zM11 18.5h2"
        }
        "download" => "M12 4v11M7 10.5l5 5 5-5M4 20h16",
        "leaf" => "M5 19c0-8 5-14 15-15-1 10-7 15-15 15zM5 19l7-7",
        "layers" => "M12 3l9 5-9 5-9-5zM3 13l9 5 9-5M3 17.5l9 5 9-5",
        "doc" => "M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6",
        "scale" => "M12 4v16M5 20h14M6 7h12M6 7l-3 6a3 3 0 0 0 6 0zM18 7l-3 6a3 3 0 0 0 6 0z",
        _ => "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18",
    };
    format!(
        r#"<svg class="icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d="{d}" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    )
}

/// A deterministic pseudo-random sequence (the same page on every render).
pub struct Seeded(u64);

impl Seeded {
    pub fn new(seed: u64) -> Seeded {
        Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// A number in `0.0..1.0`.
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        min + (max - min) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawings_are_well_formed() {
        for c in &CREATURES {
            for stage in 0..3 {
                let svg = creature(c, stage, "");
                assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
                assert!(!svg.contains("NaN"));
            }
        }
        assert!(koru_path(50.0, 50.0, 20.0, 2.0).starts_with('M'));
        assert!(hero_scene().contains("fern--4"));
        let mut r = Seeded::new(7);
        let n = r.unit();
        assert!((0.0..1.0).contains(&n));
        assert_ne!(n, r.unit());
    }
}
