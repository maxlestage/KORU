//! The drawings of KORU, shared by the website, the game's 2D interface and its icons:
//! the koru logo and the creatures, as SVG written in Rust.

use std::fmt::Write;

/// A creature: its name (the same in every language), its colours (body,
/// belly, accent) and its drawing.
pub struct Creature {
    pub name: &'static str,
    pub key: &'static str,
    pub colors: (&'static str, &'static str, &'static str),
}

pub const CREATURES: [Creature; 10] = [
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
    Creature {
        name: "Glimmi",
        key: "glimmi",
        colors: ("#8fb4ff", "#eef4ff", "#ffd86b"),
    },
    Creature {
        name: "Ruisso",
        key: "ruisso",
        colors: ("#b07a52", "#f4e2c8", "#5cb8ff"),
    },
    Creature {
        name: "Mousso",
        key: "mousso",
        colors: ("#9a8a78", "#efe2cc", "#5fae5a"),
    },
    Creature {
        name: "Ventou",
        key: "ventou",
        colors: ("#eef4ff", "#ffffff", "#8fd0ff"),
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

/// A creature, as an inline SVG animated by the stylesheet (blinking, breathing…).
pub fn creature(c: &Creature, stage: usize, class: &str) -> String {
    format!(
        r#"<svg class="cr cr--{} {class}" viewBox="0 0 120 120" aria-hidden="true" focusable="false">{}</svg>"#,
        c.key,
        creature_body(c, stage)
    )
}

/// A colour `#rrggbb` mixed toward black by `k` (0 to 1).
fn darker(color: &str, k: f64) -> String {
    let v = u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or(0x808080);
    let c = |shift: u32| (f64::from((v >> shift) & 0xff) * (1.0 - k)).round() as u32;
    format!("#{:02x}{:02x}{:02x}", c(16), c(8), c(0))
}

/// The eyes, shared by every creature: they blink with `.cr__eye`. Dark, with a coloured
/// iris low down, a pupil and two glints, like a drawn character.
fn eyes(lx: f64, rx: f64, y: f64, r: f64, iris: &str) -> String {
    let one = |x: f64, glint: f64| {
        format!(
            r##"<g class="cr__eye"><ellipse cx="{x}" cy="{y}" rx="{r}" ry="{ry}" fill="#1b2430"/><ellipse cx="{x}" cy="{iy}" rx="{ir}" ry="{iry}" fill="{iris}"/><ellipse cx="{x}" cy="{py}" rx="{pr}" ry="{pry}" fill="#0a0e16"/><circle cx="{gx}" cy="{gy}" r="{g}" fill="#fff"/><circle cx="{sx}" cy="{sy}" r="{s}" fill="#fff" opacity=".9"/></g>"##,
            ry = r * 1.25,
            iy = y + r * 0.42,
            ir = r * 0.8,
            iry = r * 0.72,
            py = y + r * 0.2,
            pr = r * 0.42,
            pry = r * 0.55,
            gx = x + glint * r * 0.35,
            gy = y - r * 0.45,
            g = r * 0.42,
            sx = x - glint * r * 0.35,
            sy = y + r * 0.62,
            s = r * 0.18,
        )
    };
    format!(
        r#"<g class="cr__eyes">{}{}</g>"#,
        one(lx, 1.0),
        one(rx, 1.0)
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
    let iris = darker(body, 0.45);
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
                eyes(49.0, 71.0, 64.0, 5.0, &iris),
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
            eyes(51.0, 69.0, 60.0, 4.5, &iris),
            cheeks(44.0, 76.0, 70.0),
            smile(60.0, 72.0)
        ),
        "ondo" => format!(
            r##"<path d="M30 40 q10 -24 34 -20 q-10 4 -8 12 q12 -10 26 -2 q-14 0 -16 10z" fill="{accent}"/><path class="cr__body" d="M60 26 q36 0 38 46 q2 30 -38 30 q-40 0 -38 -30 q2 -46 38 -46z" fill="{body}"/><ellipse cx="60" cy="82" rx="22" ry="16" fill="{belly}"/><path class="cr__fin" d="M24 84 q-16 4 -18 16 q14 2 22 -8z" fill="{accent}"/><path class="cr__fin cr__fin--r" d="M96 84 q16 4 18 16 q-14 2 -22 -8z" fill="{accent}"/><ellipse cx="46" cy="44" rx="8" ry="5" fill="#fff" opacity=".4"/>{}{}{}<circle class="cr__bubble" cx="100" cy="40" r="5" fill="none" stroke="{belly}" stroke-width="2"/><circle class="cr__bubble cr__bubble--2" cx="108" cy="24" r="3" fill="none" stroke="{belly}" stroke-width="2"/>"##,
            eyes(49.0, 71.0, 62.0, 5.0, &iris),
            cheeks(42.0, 78.0, 72.0),
            smile(60.0, 74.0)
        ),
        "braiso" => format!(
            r##"<path class="cr__flame" d="M60 6 q16 18 10 30 q12 -6 10 -18 q18 22 4 40 h-48 q-14 -18 4 -40 q-2 12 10 18 q-6 -12 10 -30z" fill="{accent}"/><path class="cr__flame cr__flame--2" d="M60 22 q10 12 6 22 q8 -4 6 -10 q8 14 -2 24 h-20 q-10 -10 -2 -24 q-2 6 6 10 q-4 -10 6 -22z" fill="#ffd27a"/><ellipse class="cr__body" cx="60" cy="72" rx="32" ry="30" fill="{body}"/><ellipse cx="60" cy="84" rx="18" ry="14" fill="{belly}"/><path d="M28 70 q-14 -2 -16 -14 q12 -2 18 8z M92 70 q14 -2 16 -14 q-12 -2 -18 8z" fill="{body}"/><ellipse cx="48" cy="56" rx="7" ry="4" fill="#fff" opacity=".35"/>{}{}{}<ellipse cx="46" cy="101" rx="8" ry="4.5" fill="{accent}"/><ellipse cx="74" cy="101" rx="8" ry="4.5" fill="{accent}"/>"##,
            eyes(49.0, 71.0, 68.0, 5.0, &iris),
            cheeks(42.0, 78.0, 78.0),
            smile(60.0, 80.0)
        ),
        "glimmi" => format!(
            r##"<circle class="cr__glow" cx="60" cy="60" r="46" fill="{accent}" opacity=".16"/><path class="cr__wing" d="M44 58 q-34 -34 -36 -6 q-2 24 34 16z" fill="{body}" opacity=".85"/><path class="cr__wing cr__wing--r" d="M76 58 q34 -34 36 -6 q2 24 -34 16z" fill="{body}" opacity=".85"/><circle cx="22" cy="50" r="6" fill="{accent}"/><circle cx="98" cy="50" r="6" fill="{accent}"/><path d="M42 76 q-22 8 -18 22 q14 0 20 -14z" fill="{belly}" opacity=".9"/><path d="M78 76 q22 8 18 22 q-14 0 -20 -14z" fill="{belly}" opacity=".9"/><path d="M54 34 q-8 -16 -18 -18 M66 34 q8 -16 18 -18" fill="none" stroke="{accent}" stroke-width="3" stroke-linecap="round"/><circle cx="36" cy="16" r="4" fill="{accent}"/><circle cx="84" cy="16" r="4" fill="{accent}"/><ellipse class="cr__body" cx="60" cy="66" rx="24" ry="30" fill="{body}"/><ellipse cx="60" cy="78" rx="14" ry="16" fill="{belly}"/><path d="M50 84 h20 M52 92 h16" stroke="{body}" stroke-width="2.5" stroke-linecap="round"/><ellipse cx="52" cy="48" rx="6" ry="4" fill="#fff" opacity=".5"/>{}{}{}"##,
            eyes(51.0, 69.0, 60.0, 4.8, &iris),
            cheeks(44.0, 76.0, 70.0),
            smile(60.0, 71.0)
        ),
        "ruisso" => format!(
            r##"<path class="cr__tail" d="M84 92 q28 -2 24 -26 q-2 -10 -10 -8 q6 14 -16 24z" fill="{body}"/><ellipse class="cr__body" cx="60" cy="72" rx="30" ry="32" fill="{body}"/><ellipse cx="60" cy="82" rx="19" ry="20" fill="{belly}"/><circle cx="34" cy="42" r="8" fill="{body}"/><circle cx="86" cy="42" r="8" fill="{body}"/><circle cx="34" cy="42" r="4" fill="{belly}"/><circle cx="86" cy="42" r="4" fill="{belly}"/><ellipse cx="60" cy="68" rx="14" ry="10" fill="{belly}"/><ellipse cx="60" cy="64" rx="4.5" ry="3.2" fill="#3a2a22"/><path d="M48 68 h-14 M48 72 h-12 M72 68 h14 M72 72 h12" stroke="#3a2a22" stroke-width="1.4" stroke-linecap="round" opacity=".6"/><ellipse cx="46" cy="96" rx="9" ry="6" fill="{body}"/><ellipse cx="74" cy="96" rx="9" ry="6" fill="{body}"/><circle cx="60" cy="98" r="7" fill="#c8ccd4"/><circle class="cr__bubble" cx="102" cy="36" r="5" fill="none" stroke="{accent}" stroke-width="2"/><ellipse cx="48" cy="50" rx="7" ry="4" fill="#fff" opacity=".35"/>{}{}"##,
            eyes(49.0, 71.0, 56.0, 4.6, &iris),
            cheeks(40.0, 80.0, 70.0)
        ),
        "mousso" => format!(
            r##"<path d="M22 82 q-4 -44 38 -50 q42 6 38 50z" fill="{accent}"/><path d="M26 62 l-8 -10 l12 2z M36 44 l-6 -12 l12 6z M52 34 l-2 -14 l10 10z M68 34 l2 -14 l6 14z M84 44 l6 -12 l2 14z M94 62 l8 -10 l-12 2z" fill="#3f8f4a"/><circle cx="72" cy="30" r="9" fill="#e8584a"/><circle cx="68" cy="28" r="2" fill="#fff"/><circle cx="76" cy="31" r="1.6" fill="#fff"/><rect x="70" y="36" width="4" height="8" rx="2" fill="#f4ead8"/><ellipse class="cr__body" cx="60" cy="80" rx="34" ry="24" fill="{body}"/><ellipse cx="60" cy="88" rx="22" ry="14" fill="{belly}"/><ellipse cx="60" cy="82" rx="5" ry="3.5" fill="#3a2a22"/>{}{}<ellipse cx="42" cy="102" rx="8" ry="4.5" fill="{body}"/><ellipse cx="78" cy="102" rx="8" ry="4.5" fill="{body}"/>"##,
            eyes(48.0, 72.0, 72.0, 4.6, &iris),
            cheeks(40.0, 80.0, 82.0)
        ),
        "ventou" => format!(
            r##"<g class="cr__glow" fill="none" stroke="{accent}" stroke-width="2.4" stroke-linecap="round"><path d="M60 26 v-14 M38 32 l-8 -10 M82 32 l8 -10 M28 50 l-14 -4 M92 50 l14 -4 M26 72 l-14 4 M94 72 l14 4"/></g><g fill="{belly}"><circle cx="60" cy="10" r="4"/><circle cx="29" cy="20" r="4"/><circle cx="91" cy="20" r="4"/><circle cx="12" cy="45" r="4"/><circle cx="108" cy="45" r="4"/><circle cx="11" cy="77" r="4"/><circle cx="109" cy="77" r="4"/></g><circle class="cr__body" cx="60" cy="62" r="34" fill="{body}"/><circle cx="46" cy="44" r="12" fill="{belly}"/><circle cx="76" cy="46" r="10" fill="{belly}"/><circle cx="60" cy="80" r="16" fill="{belly}"/><path d="M50 98 q-10 6 -14 4 q4 -8 14 -8z M70 98 q10 6 14 4 q-4 -8 -14 -8z" fill="#5fae5a"/>{}{}{}"##,
            eyes(50.0, 70.0, 62.0, 4.6, &iris),
            cheeks(42.0, 78.0, 72.0),
            smile(60.0, 74.0)
        ),
        _ => format!(
            r##"<path d="M58 22 q-6 -16 6 -20 q0 10 4 14 q4 -8 12 -6 q-8 6 -10 14z" fill="{accent}"/><path class="cr__wing" d="M30 62 q-26 -6 -26 18 q16 6 30 -4z" fill="{belly}"/><path class="cr__wing cr__wing--r" d="M90 62 q26 -6 26 18 q-16 6 -30 -4z" fill="{belly}"/><circle class="cr__body" cx="60" cy="64" r="32" fill="{body}"/><ellipse cx="60" cy="78" rx="20" ry="16" fill="{belly}"/><path d="M56 70 l4 6 l4 -6z" fill="#ffb347"/><ellipse cx="48" cy="46" rx="8" ry="5" fill="#fff" opacity=".4"/>{}{}<path d="M48 96 v8 M72 96 v8" stroke="#ffb347" stroke-width="3" stroke-linecap="round"/>"##,
            eyes(49.0, 71.0, 60.0, 5.0, &iris),
            cheeks(42.0, 78.0, 70.0)
        ),
    };
    // A soft outline around the body.
    let inner = inner.replacen(
        r#"class="cr__body""#,
        &format!(
            r#"class="cr__body" stroke="{}" stroke-width="2.2""#,
            darker(body, 0.35)
        ),
        1,
    );
    let scale = 1.0 + stage as f64 * 0.06;
    format!(
        r#"{shadow}<g class="cr__all" transform="translate(60 108) scale({scale}) translate(-60 -108)">{inner}</g>"#
    )
}

/// The shape of a built species, as the game describes it (`koru_core::kin::Look`), for a
/// drawing in the same style as the hand-drawn creatures.
pub struct Shape<'a> {
    /// 0 round, 1 egg, 2 rock, 3 floating, 4 puff, 5 low, 6 bird, 7 long.
    pub body: u8,
    /// 0 none, 1 leaves, 2 round, 3 pointed.
    pub ears: u8,
    /// 0 none, 1 koru, 2 fluffy, 3 flame, 4 fin.
    pub tail: u8,
    /// 0 none, 1 horn, 2 leaf, 3 flame, 4 crystal, 5 antennae.
    pub crest: u8,
    /// 0 none, 1 small, 2 big.
    pub wings: u8,
    /// 0 none, 1 spikes, 2 shell, 3 moss.
    pub back: u8,
    /// 0 plain, 1 spots, 2 stripes.
    pub pattern: u8,
    /// Body, belly, accent.
    pub colors: (&'a str, &'a str, &'a str),
    /// Its name, for the class of the drawing.
    pub key: &'a str,
}

/// The drawing of a built species, wrapped like [`creature`].
pub fn shape(s: &Shape<'_>, stage: usize, class: &str) -> String {
    format!(
        r#"<svg class="cr cr--{} {class}" viewBox="0 0 120 120" aria-hidden="true" focusable="false">{}</svg>"#,
        s.key,
        shape_body(s, stage)
    )
}

/// The drawing of a built species at a stage (0, 1 or 2), in a 120 × 120 box.
pub fn shape_body(s: &Shape<'_>, stage: usize) -> String {
    let (body, belly, accent) = s.colors;
    let iris = darker(body, 0.45);
    let outline = darker(body, 0.35);
    let shadow = r##"<ellipse class="cr__shadow" cx="60" cy="108" rx="30" ry="5" fill="#000" opacity=".22"/>"##;
    // Centre, radii, the top of the head and the height of the eyes.
    let (cx, cy, rx, ry) = match s.body {
        1 => (60.0, 66.0, 30.0, 38.0),
        2 => (60.0, 76.0, 38.0, 26.0),
        3 => (60.0, 56.0, 28.0, 28.0),
        4 => (60.0, 64.0, 32.0, 32.0),
        5 => (60.0, 80.0, 40.0, 22.0),
        6 => (60.0, 66.0, 30.0, 30.0),
        7 => (60.0, 64.0, 27.0, 38.0),
        _ => (60.0, 70.0, 34.0, 32.0),
    };
    let top = cy - ry;
    let eye_y = cy - ry * 0.2;
    let mut back = String::new();
    let mut front = String::new();
    // Wings and tails stand behind the body.
    if s.wings > 0 {
        let w = if s.wings == 2 { 30.0 } else { 20.0 } + stage as f64 * 3.0;
        let c = if s.wings == 2 { belly } else { accent };
        back.push_str(&format!(
            r##"<ellipse class="cr__wing" cx="{}" cy="{}" rx="{w}" ry="{}" fill="{c}" opacity=".85"/><ellipse class="cr__wing cr__wing--r" cx="{}" cy="{}" rx="{w}" ry="{}" fill="{c}" opacity=".85"/>"##,
            cx - rx - w * 0.5,
            cy - 6.0,
            w * 0.55,
            cx + rx + w * 0.5,
            cy - 6.0,
            w * 0.55
        ));
    }
    match s.tail {
        1 => back.push_str(&format!(
            r##"<path class="cr__tail" d="{}" fill="none" stroke="{accent}" stroke-width="5" stroke-linecap="round"/>"##,
            koru_path(cx + rx + 6.0, cy - 4.0, 10.0 + stage as f64 * 2.0, 1.6)
        )),
        2 => back.push_str(&format!(
            r##"<circle class="cr__tail" cx="{}" cy="{}" r="12" fill="{belly}"/>"##,
            cx + rx + 2.0,
            cy + ry * 0.4
        )),
        3 => back.push_str(&format!(
            r##"<path class="cr__flame" d="M{x} {y} q14 -10 10 -30 q-4 12 -12 14 q2 -10 -6 -18 q2 16 -6 20z" fill="#ff8a3a"/>"##,
            x = cx + rx - 4.0,
            y = cy + ry * 0.5
        )),
        4 => back.push_str(&format!(
            r##"<path class="cr__fin" d="M{x} {y} q16 -14 24 -4 q-6 4 -2 14 q-10 0 -22 -10z" fill="{accent}"/>"##,
            x = cx + rx - 6.0,
            y = cy + ry * 0.3
        )),
        _ => {}
    }
    if s.back == 2 {
        back.push_str(&format!(
            r##"<ellipse cx="{cx}" cy="{}" rx="{}" ry="{}" fill="{accent}"/>"##,
            cy - 4.0,
            rx + 4.0,
            ry * 0.8
        ));
    }
    // Ears on top.
    for (side, class) in [(-1.0, "cr__ear"), (1.0, "cr__ear cr__ear--r")] {
        let x = cx + side * rx * 0.55;
        let y = top + 8.0;
        match s.ears {
            1 => back.push_str(&format!(
                r##"<path class="{class}" d="M{x} {y} q{} -12 {} -24 q{} 8 {} 22z" fill="{accent}"/>"##,
                side * -14.0,
                side * -10.0,
                side * 12.0,
                side * 10.0
            )),
            2 => back.push_str(&format!(
                r##"<circle class="{class}" cx="{x}" cy="{}" r="9" fill="{body}"/><circle cx="{x}" cy="{}" r="4.5" fill="{belly}"/>"##,
                y - 4.0,
                y - 4.0
            )),
            3 => back.push_str(&format!(
                r##"<path class="{class}" d="M{} {y} L{} {} L{} {y}z" fill="{body}"/><path d="M{} {} L{} {} L{} {}z" fill="{accent}"/>"##,
                x - 8.0,
                x + side * 4.0,
                y - 22.0,
                x + 8.0,
                x - 4.0,
                y - 2.0,
                x + side * 3.0,
                y - 15.0,
                x + 4.0,
                y - 2.0
            )),
            _ => {}
        }
    }
    // The crest.
    let grow = stage as f64 * 3.0;
    match s.crest {
        1 => back.push_str(&format!(
            r##"<path d="M{} {} L{cx} {} L{} {}z" fill="{accent}"/>"##,
            cx - 6.0,
            top + 4.0,
            top - 16.0 - grow,
            cx + 6.0,
            top + 4.0
        )),
        2 => back.push_str(&format!(
            r##"<path class="cr__leaf" d="M{cx} {} q-8 -16 4 -22 q6 12 -4 22z" fill="{accent}"/>"##,
            top + 4.0
        )),
        3 => back.push_str(&format!(
            r##"<path class="cr__flame" d="M{cx} {} q12 10 8 22 h-16 q-4 -12 8 -22z" fill="#ff8a3a"/><path class="cr__flame cr__flame--2" d="M{cx} {} q6 6 4 13 h-8 q-2 -7 4 -13z" fill="#ffd27a"/>"##,
            top - 18.0 - grow,
            top - 8.0 - grow
        )),
        4 => back.push_str(&format!(
            r##"<path class="cr__glow" d="M{cx} {} l7 12 l-7 10 l-7 -10z" fill="#bfe8ff" stroke="#fff" stroke-width="1.5"/>"##,
            top - 18.0 - grow
        )),
        5 => back.push_str(&format!(
            r##"<path d="M{} {} q-6 -12 -14 -14 M{} {} q6 -12 14 -14" fill="none" stroke="{accent}" stroke-width="2.5" stroke-linecap="round"/><circle cx="{}" cy="{}" r="3.5" fill="{accent}"/><circle cx="{}" cy="{}" r="3.5" fill="{accent}"/>"##,
            cx - 6.0,
            top + 4.0,
            cx + 6.0,
            top + 4.0,
            cx - 20.0,
            top - 10.0,
            cx + 20.0,
            top - 10.0
        )),
        _ => {}
    }
    // The body itself.
    let core = match s.body {
        2 => format!(
            r##"<path class="cr__body" d="M{} {} q-6 -34 22 -46 q30 -10 46 8 q12 18 6 38 q-4 8 -36 8 q-34 0 -38 -8z" fill="{body}"/>"##,
            cx - 38.0,
            cy + 18.0
        ),
        3 => format!(
            r##"<circle class="cr__glow" cx="{cx}" cy="{cy}" r="{}" fill="{body}" opacity=".18"/><circle class="cr__body" cx="{cx}" cy="{cy}" r="{rx}" fill="{body}"/>"##,
            rx + 14.0
        ),
        4 => {
            let mut puffs = String::new();
            for i in 0..10 {
                let a = i as f64 / 10.0 * std::f64::consts::TAU;
                puffs.push_str(&format!(
                    r##"<circle cx="{:.1}" cy="{:.1}" r="10" fill="{body}"/>"##,
                    cx + a.cos() * rx * 0.95,
                    cy + a.sin() * ry * 0.95
                ));
            }
            format!(
                r##"{puffs}<circle class="cr__body" cx="{cx}" cy="{cy}" r="{rx}" fill="{body}"/>"##
            )
        }
        _ => format!(
            r##"<ellipse class="cr__body" cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{body}"/>"##
        ),
    };
    let core = core.replacen(
        r#"class="cr__body""#,
        &format!(r#"class="cr__body" stroke="{outline}" stroke-width="2.2""#),
        1,
    );
    front.push_str(&core);
    // A sheen of light high on the body, and shade low down.
    let id = format!("sh-{}-{stage}", s.key);
    front.push_str(&format!(
        r##"<defs><radialGradient id="{id}" cx="38%" cy="30%" r="75%"><stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset=".55" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".16"/></radialGradient></defs><ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="url(#{id})"/>"##
    ));
    if s.back == 3 {
        front.push_str(&format!(
            r##"<path d="M{} {} q{} -{} {} 0 q-6 6 -{} 2z" fill="#5fae5a"/>"##,
            cx - rx * 0.95,
            cy - ry * 0.1,
            rx * 0.95,
            ry * 1.1,
            rx * 1.9,
            rx * 1.8
        ));
    }
    if s.back == 1 {
        for i in 0..7 {
            let a = std::f64::consts::PI * (1.1 + 0.8 * i as f64 / 6.0);
            let (x, y) = (cx + a.cos() * rx, cy + a.sin() * ry);
            front.push_str(&format!(
                r##"<path d="M{:.1} {:.1} l{:.1} {:.1} l{:.1} {:.1}z" fill="{accent}"/>"##,
                x - 4.0,
                y + 2.0,
                a.cos() * 12.0 + 4.0,
                a.sin() * 12.0 - 2.0,
                4.0 - a.cos() * 12.0 + 0.0,
                2.0 - a.sin() * 12.0
            ));
        }
    }
    front.push_str(&format!(
        r##"<ellipse cx="{cx}" cy="{}" rx="{}" ry="{}" fill="{belly}"/>"##,
        cy + ry * 0.35,
        rx * 0.6,
        ry * 0.45
    ));
    match s.pattern {
        1 => {
            for (dx, dy) in [(-0.6, -0.5), (0.55, -0.45), (-0.75, 0.1), (0.7, 0.15)] {
                front.push_str(&format!(
                    r##"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="{accent}" opacity=".7"/>"##,
                    cx + rx * dx,
                    cy + ry * dy
                ));
            }
        }
        2 => {
            for k in 0..3 {
                let y = cy - ry * 0.65 + k as f64 * 6.0;
                front.push_str(&format!(
                    r##"<path d="M{:.1} {y:.1} q{:.1} -5 {:.1} 0" fill="none" stroke="{accent}" stroke-width="3" stroke-linecap="round" opacity=".7"/>"##,
                    cx - rx * 0.4,
                    rx * 0.4,
                    rx * 0.8
                ));
            }
        }
        _ => {}
    }
    front.push_str(&format!(
        r##"<ellipse cx="{}" cy="{}" rx="7" ry="4" fill="#fff" opacity=".4"/>"##,
        cx - rx * 0.35,
        cy - ry * 0.55
    ));
    let spread = (rx * 0.32).min(12.0);
    front.push_str(&eyes(cx - spread, cx + spread, eye_y, 4.8, &iris));
    front.push_str(&cheeks(cx - spread - 7.0, cx + spread + 7.0, eye_y + 10.0));
    if s.body == 6 {
        front.push_str(&format!(
            r##"<path d="M{} {} l4 6 l4 -6z" fill="#ffb347"/>"##,
            cx - 4.0,
            eye_y + 8.0
        ));
    } else {
        front.push_str(&smile(cx, eye_y + 11.0));
    }
    if s.body != 3 {
        front.push_str(&format!(
            r##"<ellipse cx="{}" cy="{}" rx="8" ry="4.5" fill="{accent}"/><ellipse cx="{}" cy="{}" rx="8" ry="4.5" fill="{accent}"/>"##,
            cx - rx * 0.45,
            cy + ry - 1.0,
            cx + rx * 0.45,
            cy + ry - 1.0
        ));
    }
    if stage >= 2 {
        front.push_str(&format!(
            r##"<circle class="cr__glow" cx="{cx}" cy="{}" r="3.5" fill="#ffd27a"/>"##,
            top - 24.0
        ));
    }
    let scale = 1.0 + stage as f64 * 0.06;
    format!(
        r#"{shadow}<g class="cr__all" transform="translate(60 108) scale({scale}) translate(-60 -108)">{back}{front}</g>"#
    )
}
