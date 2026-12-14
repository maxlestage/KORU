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
    /// The plan of its body: 0 blob, 1 beast, 2 biped, 3 bird, 4 fish, 5 serpent, 6 bug,
    /// 7 crab, 8 jelly, 9 golem, 10 sprout, 11 frog, 12 wisp, 13 dragon, 14 turtle,
    /// 15 moth.
    pub plan: u8,
    /// Its proportions, two bits each: head, legs, length, snout.
    pub form: u8,
    /// Body, belly, accent.
    pub colors: (&'a str, &'a str, &'a str),
    /// The marks of its evolution, one bit each: 1 a mane, 2 great horns, 4 a halo,
    /// 8 an emblem on its back, 16 three tails, 32 armour.
    pub marks: u8,
    /// Its element, for the style of its marks: 0 plant, 1 stone, 2 light, 3 water,
    /// 4 fire, 5 air, 6 fairy, 7 ice.
    pub element: u8,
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

/// Wings at the sides of a body centred on `(cx, cy)`, `rx` wide.
fn side_wings(s: &Shape<'_>, cx: f64, cy: f64, rx: f64, stage: usize) -> String {
    let (_, belly, accent) = s.colors;
    let mut back = String::new();
    if s.wings > 0 {
        let w = if s.wings == 2 { 30.0 } else { 20.0 } + stage as f64 * 3.0;
        // Inside the drawing: cut at its edge, a wing would look like a box.
        let w = w.min(((cx - rx - 10.0) / 1.5).max(9.0));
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
    back
}

/// The tail, at the side `x` of a body centred at height `cy`, `ry` tall.
fn tail_wear(s: &Shape<'_>, x: f64, cy: f64, ry: f64, stage: usize) -> String {
    let (_, belly, accent) = s.colors;
    let (cx, rx) = (x, 0.0);
    let mut back = String::new();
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
    back
}

/// Ears and crest on a head centred on `cx`, its top at `top`, `rx` wide.
fn head_wear(s: &Shape<'_>, cx: f64, top: f64, rx: f64, stage: usize) -> String {
    let (body, belly, accent) = s.colors;
    let mut back = String::new();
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
    back
}

/// The drawing of a built species at a stage (0, 1 or 2), in a 120 × 120 box.
pub fn shape_body(s: &Shape<'_>, stage: usize) -> String {
    if s.plan != 0 {
        return plan_body(s, stage);
    }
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
    back.push_str(&side_wings(s, cx, cy, rx, stage));
    back.push_str(&tail_wear(s, cx + rx, cy, ry, stage));
    if s.back == 2 {
        back.push_str(&format!(
            r##"<ellipse cx="{cx}" cy="{}" rx="{}" ry="{}" fill="{accent}"/>"##,
            cy - 4.0,
            rx + 4.0,
            ry * 0.8
        ));
    }
    back.push_str(&head_wear(s, cx, top, rx, stage));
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
    let (behind, over) = marks(s, stage, (cx, cy - ry * 0.25, rx * 0.8), (cx, cy));
    back.insert_str(0, &behind);
    front.push_str(&over);
    let scale = 1.0 + stage as f64 * 0.06;
    format!(
        r#"{shadow}<g class="cr__all" transform="translate(60 108) scale({scale}) translate(-60 -108)">{back}{front}</g>"#
    )
}

/// A piece of an element pointing up from `(0, 0)`, `len` long: a leaf, a flame, a
/// crystal, a fin, a feather, a ray, a petal.
fn piece(element: u8, accent: &str, len: f64) -> String {
    let w = len * 0.32;
    let (pointed, fill, inner) = match element {
        0 => (false, "#5fd38d".to_owned(), "#3fae7a".to_owned()),
        1 => (true, darker(accent, 0.1), "#c2b8a8".to_owned()),
        2 => (true, "#ffd45c".to_owned(), "#fffbe0".to_owned()),
        3 => (false, accent.to_owned(), "#bfe8ff".to_owned()),
        4 => (true, "#ff7a3a".to_owned(), "#ffd27a".to_owned()),
        5 => (false, "#ffffff".to_owned(), "#d8e8ff".to_owned()),
        6 => (false, "#ffb8e0".to_owned(), "#ff8fbf".to_owned()),
        _ => (true, "#cdeffd".to_owned(), "#ffffff".to_owned()),
    };
    if pointed {
        format!(
            r##"<path d="M{} 0 L0 {} L{w:.1} 0z" fill="{fill}"/><path d="M{:.1} 0 L0 {:.1} L{:.1} 0z" fill="{inner}"/>"##,
            -w,
            -len,
            -w * 0.45,
            -len * 0.6,
            w * 0.45
        )
    } else {
        format!(
            r##"<ellipse cx="0" cy="{:.1}" rx="{w:.1}" ry="{:.1}" fill="{fill}"/><path d="M0 0 L0 {:.1}" stroke="{inner}" stroke-width="1.2"/>"##,
            -len * 0.5,
            len * 0.5,
            -len * 0.8
        )
    }
}

/// Pieces of an element in a fan around `(cx, cy)`, from `from` to `to` degrees (0 to
/// the right, 90 up), each pointing outward.
fn fan(
    element: u8,
    accent: &str,
    (cx, cy): (f64, f64),
    radius: f64,
    len: f64,
    (from, to, n): (f64, f64, usize),
) -> String {
    let mut out = String::new();
    for k in 0..n {
        let t = if n == 1 {
            0.5
        } else {
            k as f64 / (n - 1) as f64
        };
        let a = from + (to - from) * t;
        let r = a.to_radians();
        let long = len * (0.8 + 0.3 * r.sin().max(0.0));
        out.push_str(&format!(
            r#"<g transform="translate({:.1} {:.1}) rotate({:.1})">{}</g>"#,
            cx + r.cos() * radius,
            cy - r.sin() * radius,
            90.0 - a,
            piece(element, accent, long)
        ));
    }
    out
}

/// The marks of an evolved form, around a head `(x, y, r)` and a body centred on
/// `body`: what goes behind it (a mane, an emblem on its back) and what goes over it
/// (great horns, a halo).
fn marks(
    s: &Shape<'_>,
    stage: usize,
    (hx, hy, hr): (f64, f64, f64),
    body: (f64, f64),
) -> (String, String) {
    let (_, _, accent) = s.colors;
    let big = 1.0 + 0.12 * stage as f64;
    let (mut behind, mut over) = (String::new(), String::new());
    if stage >= 2 {
        // The aura of a last form: a glow behind it, a ring of light on the ground and
        // pieces of its element floating around it.
        behind.push_str(&format!(
            r##"<circle class="cr__glow" cx="{:.1}" cy="{:.1}" r="42" fill="{accent}" opacity=".2"/><ellipse cx="60" cy="106" rx="40" ry="7" fill="none" stroke="{accent}" stroke-width="2" opacity=".85"/><ellipse cx="60" cy="106" rx="33" ry="5" fill="none" stroke="{accent}" stroke-width="1" opacity=".6"/>"##,
            body.0, body.1
        ));
        for (x, y) in [(13.0, 62.0), (107.0, 54.0), (18.0, 30.0), (102.0, 88.0)] {
            behind.push_str(&format!(
                r#"<g class="cr__glow" transform="translate({x} {y})">{}</g>"#,
                piece(s.element, accent, 9.0)
            ));
        }
    }
    if s.marks & 8 != 0 {
        // A plant's emblem is a flower, with a golden heart.
        let (element, petals) = if s.element == 0 {
            (6, "#ff8fbf")
        } else {
            (s.element, accent)
        };
        behind.push_str(&format!(
            r#"<g class="cr__leaf">{}</g>"#,
            if s.element == 0 {
                // A whole flower, its petals all around its heart, over its shoulders.
                fan(
                    element,
                    petals,
                    (body.0, body.1 - 14.0),
                    9.0,
                    22.0 * big,
                    (90.0, 390.0, 6),
                )
            } else {
                fan(element, petals, body, 14.0, 26.0 * big, (15.0, 165.0, 7))
            }
        ));
        let heart = if s.element == 0 { "#ffd45c" } else { accent };
        behind.push_str(&format!(
            r##"<circle cx="{:.1}" cy="{:.1}" r="6" fill="{heart}"/>"##,
            body.0,
            body.1 - if s.element == 0 { 14.0 } else { 4.0 }
        ));
    }
    if s.marks & 1 != 0 {
        behind.push_str(&format!(
            r#"<g class="cr__leaf">{}</g>"#,
            fan(
                s.element,
                accent,
                (hx, hy),
                hr * 0.95,
                11.0 * big,
                (-10.0, 190.0, 9)
            )
        ));
    }
    if s.marks & 2 != 0 {
        let top = hy - hr * 0.8;
        for side in [-1.0, 1.0] {
            let x = hx + side * hr * 0.45;
            over.push_str(&format!(
                r##"<path d="M{:.1} {top:.1} q{:.1} -8 {:.1} -24 q{:.1} 10 {:.1} 22z" fill="#fff4e0" stroke="{accent}" stroke-width="1.5" stroke-linejoin="round"/>"##,
                x - side * 3.0,
                side * 8.0 * big,
                side * 12.0 * big,
                -side * 2.0,
                -side * 6.0 * big,
            ));
        }
    }
    if s.marks & 4 != 0 {
        over.push_str(&format!(
            r##"<ellipse class="cr__glow" cx="{hx:.1}" cy="{:.1}" rx="{:.1}" ry="3.5" fill="none" stroke="#ffe9a0" stroke-width="2.6"/>"##,
            hy - hr - 9.0,
            hr * 0.8
        ));
    }
    (behind, over)
}

/// The face of a monster, eyes at `y`: slanted, glowing, a slit for a pupil, under heavy
/// brows; and a maw of teeth (when `mouth`), with fangs at its corners for the last form.
#[allow(clippy::too_many_arguments)]
fn monster_face(
    x: f64,
    y: f64,
    spread: f64,
    r: f64,
    glow: &str,
    dark: &str,
    mouth: bool,
    fangs: bool,
) -> String {
    let mut f = String::new();
    for side in [-1.0, 1.0] {
        let ex = x + side * spread;
        f.push_str(&format!(
            r##"<g transform="translate({ex:.1} {y:.1}) rotate({:.0})"><ellipse rx="{:.1}" ry="{:.1}" fill="#1b2430"/><ellipse rx="{:.1}" ry="{:.1}" fill="{glow}"/><ellipse rx="{:.1}" ry="{:.1}" fill="#05070c"/></g><path d="M{:.1} {:.1} L{:.1} {:.1}" stroke="{dark}" stroke-width="{:.1}" stroke-linecap="round"/>"##,
            -side * 16.0,
            r * 1.25,
            r * 0.8,
            r * 1.02,
            r * 0.58,
            r * 0.2,
            r * 0.55,
            ex + side * r * 1.4,
            y - r * 1.5,
            ex - side * r * 1.2,
            y - r * 0.55,
            (r * 0.55).max(1.6)
        ));
    }
    if mouth {
        let (w, my) = (spread * 1.15, y + r * 2.1);
        f.push_str(&format!(
            r##"<path d="M{:.1} {:.1} Q{x:.1} {:.1} {:.1} {:.1} Q{x:.1} {:.1} {:.1} {:.1}z" fill="#3a0f1c" stroke="{dark}" stroke-width="1"/>"##,
            x - w,
            my - 1.5,
            my + 1.0,
            x + w,
            my - 1.5,
            my + r * 1.3 + 2.0,
            x - w,
            my - 1.5
        ));
        // Teeth: a row down, and fangs at the corners.
        let n = 5;
        let step = 2.0 * w * 0.8 / n as f64;
        for k in 0..n {
            let tx = x - w * 0.8 + step * k as f64;
            let long = if fangs && (k == 0 || k == n - 1) {
                r * 1.3
            } else {
                r * 0.7
            };
            f.push_str(&format!(
                r##"<path d="M{tx:.1} {:.1} l{:.1} {long:.1} l{:.1} {:.1}z" fill="#fffdf2"/>"##,
                my - 0.6,
                step * 0.5,
                step * 0.5,
                -long
            ));
        }
    }
    f
}

/// Two eyes, cheeks and a smile (or none) on a face centred on `x`, eyes at `y`.
fn face_at(x: f64, y: f64, spread: f64, r: f64, iris: &str, mouth: bool) -> String {
    let mut f = eyes(x - spread, x + spread, y, r, iris);
    f.push_str(&cheeks(x - spread - 6.0, x + spread + 6.0, y + 8.0));
    if mouth {
        f.push_str(&smile(x, y + 9.0));
    }
    f
}

/// Spots on an ellipse.
fn spots(cx: f64, cy: f64, rx: f64, ry: f64, color: &str) -> String {
    [
        (-0.55, -0.45),
        (0.5, -0.4),
        (-0.7, 0.1),
        (0.65, 0.15),
        (0.0, -0.65),
    ]
    .iter()
    .map(|(dx, dy)| {
        format!(
            r##"<circle cx="{:.1}" cy="{:.1}" r="3.4" fill="{color}" opacity=".7"/>"##,
            cx + rx * dx,
            cy + ry * dy
        )
    })
    .collect()
}

/// Light high on a shape and shade low, through the gradient `id`.
fn sheen(id: &str, shape: &str) -> String {
    format!(
        r##"<defs><radialGradient id="{id}" cx="38%" cy="30%" r="75%"><stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset=".55" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".16"/></radialGradient></defs>{}"##,
        shape
            .replacen(" fill=\"", &format!(" fill=\"url(#{id})\" data-f=\""), 1)
            .replace(r#" stroke-width="2.2""#, "")
    )
}

/// The drawing of a body of another plan than the first round shapes.
fn plan_body(s: &Shape<'_>, stage: usize) -> String {
    let (body, belly, accent) = s.colors;
    let iris = darker(body, 0.45);
    let ol = darker(body, 0.35);
    let line = format!(r#"stroke="{ol}" stroke-width="2.2""#);
    let dark = "#1b2430";
    let bits = |k: u8| f64::from((s.form >> (k * 2)) & 3) / 3.0;
    let (fh, fl, flong) = (bits(0), bits(1), bits(2));
    let g = stage as f64;
    let id = format!("sh-{}-{stage}", s.key);
    let mut b = String::new();
    let mut floating = false;
    let ell = |cx: f64, cy: f64, rx: f64, ry: f64, fill: &str, extra: &str| {
        format!(
            r##"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{fill}" {extra}/>"##
        )
    };
    let stroke = |d: &str, color: &str, w: f64| {
        format!(
            r##"<path d="{d}" fill="none" stroke="{color}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>"##
        )
    };
    // Once evolved, the face of a monster: slanted glowing eyes with a slit, and teeth.
    let glowing = match s.element {
        0 => "#d8ff5a",
        1 => "#ffb347",
        2 => "#fff6a0",
        3 => "#7ff0ff",
        4 => "#ffd23a",
        5 => "#f2f7ff",
        6 => "#ff9be0",
        _ => "#bff4ff",
    };
    let face_at = |x: f64, y: f64, spread: f64, r: f64, iris: &str, mouth: bool| {
        if stage == 0 {
            face_at(x, y, spread, r, iris, mouth)
        } else {
            monster_face(x, y, spread, r, glowing, &ol, mouth, stage >= 2)
        }
    };
    // Where the head is, for the marks of its evolution (given just above its top).
    let head = std::cell::Cell::new(None::<(f64, f64)>);
    let top_star = |_: &mut String, x: f64, y: f64| head.set(Some((x, y)));
    match s.plan {
        // On four legs, seen three-quarters, facing left.
        1 | 13 => {
            let dragon = s.plan == 13;
            let leg = 14.0 + 8.0 * fl;
            let (cx, cy, rx, ry) = (68.0, 98.0 - leg - 14.0, 28.0 + 4.0 * flong, 17.0);
            let r = 17.0 + 4.0 * fh;
            let (hx, hy) = if dragon {
                (34.0, cy - 30.0)
            } else {
                (38.0, cy - 18.0)
            };
            if dragon {
                // Bat wings behind, a long tail with a spade.
                for (x, class) in [(58.0, "cr__wing"), (78.0, "cr__wing cr__wing--r")] {
                    b.push_str(&format!(
                        r##"<path class="{class}" d="M{x} {y} L{} {} L{} {} q-6 -2 -8 6 q-6 -2 -9 6 q-6 -2 -9 6z" fill="{accent}" {line}/>"##,
                        x + 14.0 + 3.0 * g,
                        cy - 46.0 - 3.0 * g,
                        x + 28.0 + 3.0 * g,
                        cy - 30.0,
                        y = cy - 10.0
                    ));
                }
                b.push_str(&stroke(
                    &format!("M{} {cy} q22 4 18 24 q-2 10 10 12", cx + rx - 4.0),
                    body,
                    7.0,
                ));
                b.push_str(&format!(
                    r##"<path d="M{} {} l8 -6 l2 10z" fill="{accent}"/>"##,
                    cx + rx + 22.0,
                    cy + 36.0
                ));
            } else {
                b.push_str(&tail_wear(s, cx + rx - 2.0, cy, ry, stage));
                b.push_str(&side_wings(s, cx, cy, rx * 0.6, stage));
            }
            // The far legs, a little darker, then the near ones.
            let far = darker(body, 0.15);
            for (x, c) in [(cx - rx * 0.45, &far), (cx + rx * 0.6, &far)] {
                b.push_str(&stroke(&format!("M{x} {cy} L{x} {}", 100.0), c, 9.0));
            }
            b.push_str(&ell(cx, cy, rx, ry, body, &line));
            b.push_str(&sheen(&id, &ell(cx, cy, rx, ry, body, "")));
            b.push_str(&ell(cx, cy + ry * 0.45, rx * 0.65, ry * 0.4, belly, ""));
            if s.pattern == 1 {
                b.push_str(&spots(cx + 4.0, cy - 2.0, rx * 0.8, ry * 0.7, accent));
            }
            if s.pattern == 2 {
                for k in 0..3 {
                    let x = cx - 4.0 + k as f64 * 9.0;
                    b.push_str(&stroke(
                        &format!("M{x} {} q-3 8 0 14", cy - ry + 1.0),
                        accent,
                        3.0,
                    ));
                }
            }
            if dragon {
                for k in 0..4 {
                    let x = cx - 12.0 + k as f64 * 10.0;
                    b.push_str(&format!(
                        r##"<path d="M{} {} l5 -10 l5 10z" fill="{accent}"/>"##,
                        x - 5.0,
                        cy - ry + 3.0
                    ));
                }
                b.push_str(&stroke(
                    &format!(
                        "M{} {} Q{} {} {hx} {hy}",
                        cx - rx * 0.6,
                        cy - 4.0,
                        cx - rx,
                        cy - 20.0
                    ),
                    body,
                    13.0,
                ));
            }
            for x in [cx - rx * 0.6, cx + rx * 0.45] {
                b.push_str(&stroke(&format!("M{x} {cy} L{x} 102"), body, 10.0));
                b.push_str(&ell(x - 2.0, 103.0, 7.0, 4.0, accent, ""));
            }
            if !dragon {
                b.push_str(&head_wear(s, hx, hy - r, r, stage));
            } else {
                for dx in [-6.0, 6.0] {
                    b.push_str(&format!(
                        r##"<path d="M{} {} l{} -16 l4 12z" fill="#fff4e0" stroke="{accent}" stroke-width="1.5"/>"##,
                        hx + dx - 2.0,
                        hy - r + 6.0,
                        dx * 0.6 + 4.0
                    ));
                }
            }
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="{hx}" cy="{hy}" r="{r}" fill="{body}" {line}/>"##
            ));
            b.push_str(&ell(
                hx - r * 0.7,
                hy + r * 0.35,
                r * 0.55,
                r * 0.4,
                belly,
                &line,
            ));
            b.push_str(&format!(
                r##"<circle cx="{}" cy="{}" r="2.6" fill="{dark}"/>"##,
                hx - r * 1.15,
                hy + r * 0.25
            ));
            b.push_str(&face_at(
                hx - 2.0,
                hy - r * 0.15,
                r * 0.36,
                4.2,
                &iris,
                false,
            ));
            top_star(&mut b, hx, hy - r - 6.0);
        }
        // Standing on two legs.
        2 => {
            let leg = 10.0 + 6.0 * fl;
            let r = 21.0 + 4.0 * fh;
            let (cy, ry) = (100.0 - leg - 18.0, 20.0 + 3.0 * flong);
            if s.tail == 0 && bits(3) > 0.5 {
                b.push_str(&format!(
                    r##"<path class="cr__tail" d="M72 {} q20 4 28 18 q-16 -2 -30 -6z" fill="{body}" {line}/>"##,
                    cy + 4.0
                ));
            }
            b.push_str(&tail_wear(s, 80.0, cy, ry, stage));
            b.push_str(&side_wings(s, 60.0, cy, 20.0, stage));
            for x in [50.0, 70.0] {
                b.push_str(&ell(
                    x,
                    100.0 - leg * 0.5,
                    8.0,
                    leg * 0.6 + 2.0,
                    body,
                    &line,
                ));
                b.push_str(&ell(x, 104.0, 9.0, 4.0, accent, ""));
            }
            for (x, rot) in [(38.0, 25.0), (82.0, -25.0)] {
                b.push_str(&format!(
                    r##"<ellipse cx="{x}" cy="{}" rx="6" ry="11" fill="{body}" {line} transform="rotate({rot} {x} {})"/>"##,
                    cy,
                    cy
                ));
            }
            b.push_str(&ell(60.0, cy, 21.0, ry, body, &line));
            b.push_str(&ell(60.0, cy + 3.0, 13.0, ry * 0.7, belly, ""));
            if s.pattern == 1 {
                b.push_str(&spots(60.0, cy, 18.0, ry * 0.8, accent));
            }
            let hy = cy - ry - r * 0.7;
            b.push_str(&head_wear(s, 60.0, hy - r, r, stage));
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="60" cy="{hy}" r="{r}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<circle cx="60" cy="{hy}" r="{r}" fill="{body}"/>"##),
            ));
            if s.pattern == 2 {
                for k in 0..2 {
                    b.push_str(&stroke(
                        &format!(
                            "M{} {} q{} -5 {} 0",
                            50.0,
                            hy - r * 0.6 + k as f64 * 5.0,
                            10.0,
                            20.0
                        ),
                        accent,
                        3.0,
                    ));
                }
            }
            b.push_str(&face_at(60.0, hy + 1.0, 9.0, 4.8, &iris, true));
            top_star(&mut b, 60.0, hy - r - 6.0);
        }
        // A bird.
        3 => {
            let leg = 10.0 + 6.0 * fl;
            let cy = 100.0 - leg - 18.0;
            for x in [53.0, 67.0] {
                b.push_str(&stroke(
                    &format!("M{x} {cy} L{x} 104 M{} 104 l6 0 M{x} 104 l4 -2", x - 4.0),
                    "#ffb347",
                    3.0,
                ));
            }
            // A fan of feathers behind, then the wings, at the sides or wide open.
            for (k, a) in [(0.0, -30.0), (1.0, 0.0), (2.0, 30.0)] {
                let c = if k == 1.0 { accent } else { body };
                b.push_str(&format!(
                    r##"<ellipse cx="60" cy="{}" rx="6" ry="16" fill="{c}" {line} transform="rotate({a} 60 {})"/>"##,
                    cy - 12.0,
                    cy + 4.0
                ));
            }
            if s.wings == 2 {
                for (x, class, a) in [
                    (28.0, "cr__wing", -15.0),
                    (92.0, "cr__wing cr__wing--r", 15.0),
                ] {
                    b.push_str(&format!(
                        r##"<ellipse class="{class}" cx="{x}" cy="{}" rx="{}" ry="9" fill="{accent}" {line} transform="rotate({a} {x} {})"/>"##,
                        cy - 6.0,
                        22.0 + 2.0 * g,
                        cy - 6.0
                    ));
                }
            }
            b.push_str(&ell(60.0, cy, 23.0, 20.0, body, &line));
            b.push_str(&ell(60.0, cy + 4.0, 15.0, 14.0, belly, ""));
            if s.pattern == 1 {
                b.push_str(&spots(60.0, cy, 18.0, 16.0, accent));
            }
            if s.wings != 2 {
                for (x, class, a) in [
                    (38.0, "cr__wing", 20.0),
                    (82.0, "cr__wing cr__wing--r", -20.0),
                ] {
                    b.push_str(&format!(
                        r##"<ellipse class="{class}" cx="{x}" cy="{cy}" rx="7" ry="15" fill="{accent}" {line} transform="rotate({a} {x} {cy})"/>"##
                    ));
                }
            }
            let r = 15.0 + 3.0 * fh;
            let hy = cy - 20.0 - r * 0.6;
            b.push_str(&head_wear(s, 60.0, hy - r, r, stage));
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="60" cy="{hy}" r="{r}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<circle cx="60" cy="{hy}" r="{r}" fill="{body}"/>"##),
            ));
            b.push_str(&face_at(60.0, hy - 1.0, 7.0, 4.2, &iris, false));
            b.push_str(&format!(
                r##"<path d="M55 {} L65 {} L60 {}z" fill="#ffb347" stroke="#e08a2a" stroke-width="1.2"/>"##,
                hy + 5.0,
                hy + 5.0,
                hy + 12.0 + 4.0 * bits(3)
            ));
            top_star(&mut b, 60.0, hy - r - 6.0);
        }
        // A fish, side on, facing left.
        4 => {
            floating = true;
            let (cx, cy, rx, ry) = (56.0, 58.0, 28.0 + 3.0 * flong, 21.0);
            b.push_str(&format!(
                r##"<path class="cr__fin cr__fin--r" d="M{} {cy} L{} {} Q{} {cy} {} {}z" fill="{accent}" {line}/>"##,
                cx + rx - 4.0,
                cx + rx + 20.0 + 2.0 * g,
                cy - 18.0 - g,
                cx + rx + 12.0,
                cx + rx + 20.0 + 2.0 * g,
                cy + 18.0 + g
            ));
            b.push_str(&format!(
                r##"<path class="cr__fin" d="M{} {} Q{} {} {} {}z" fill="{accent}" {line}/>"##,
                cx - 10.0,
                cy - ry + 3.0,
                cx + 2.0,
                cy - ry - 18.0 - 2.0 * g,
                cx + 14.0,
                cy - ry + 4.0
            ));
            b.push_str(&ell(cx, cy, rx, ry, body, &line));
            b.push_str(&sheen(&id, &ell(cx, cy, rx, ry, body, "")));
            b.push_str(&ell(cx - 2.0, cy + ry * 0.5, rx * 0.7, ry * 0.4, belly, ""));
            if s.pattern == 2 {
                for k in [-0.2, 0.25, 0.65] {
                    let x = cx + rx * k;
                    let h = ry * (1.0 - k * k).sqrt();
                    b.push_str(&stroke(
                        &format!("M{x:.1} {:.1} q-4 {h:.1} 0 {:.1}", cy - h, h * 2.0),
                        accent,
                        3.5,
                    ));
                }
            }
            if s.pattern == 1 {
                b.push_str(&spots(cx + 6.0, cy - 2.0, rx * 0.7, ry * 0.7, accent));
            }
            b.push_str(&format!(
                r##"<ellipse class="cr__fin" cx="{}" cy="{}" rx="9" ry="5" fill="{accent}" {line} transform="rotate(30 {} {})"/>"##,
                cx + 2.0,
                cy + 6.0,
                cx + 2.0,
                cy + 6.0
            ));
            b.push_str(&format!(
                r##"<circle cx="{}" cy="{}" r="3.5" fill="{}"/>"##,
                cx - rx + 2.0,
                cy + 8.0,
                darker(accent, 0.3)
            ));
            b.push_str(&face_at(cx - rx * 0.5, cy - 3.0, 6.0, 4.6, &iris, false));
            for (k, (x, y)) in [(cx - rx - 8.0, cy - 20.0), (cx - rx - 2.0, cy - 32.0)]
                .iter()
                .enumerate()
            {
                b.push_str(&format!(
                    r##"<circle class="cr__bubble cr__bubble--{}" cx="{x}" cy="{y}" r="{}" fill="none" stroke="#bfe8ff" stroke-width="1.5"/>"##,
                    k + 1,
                    3.0 - k as f64
                ));
            }
            top_star(&mut b, cx, cy - ry - 18.0);
        }
        // A snake, coiled, its head raised.
        5 => {
            let r = 13.0 + 3.0 * fh;
            let (hx, hy) = (50.0, 40.0 - 4.0 * flong);
            for (k, (y, rx)) in [(97.0, 34.0), (89.0, 27.0), (82.0, 19.0)]
                .iter()
                .enumerate()
            {
                b.push_str(&ell(60.0, *y, *rx, 9.0 - k as f64, body, &line));
                if s.pattern == 2 {
                    for dx in [-0.5, 0.0, 0.5] {
                        b.push_str(&stroke(
                            &format!("M{:.1} {:.1} l0 8", 60.0 + rx * dx, y - 4.0),
                            accent,
                            3.0,
                        ));
                    }
                }
                if s.pattern == 1 {
                    b.push_str(&format!(
                        r##"<circle cx="{:.1}" cy="{y}" r="2.6" fill="{belly}"/>"##,
                        60.0 + rx * 0.5
                    ));
                }
            }
            b.push_str(&stroke(&format!("M70 82 Q78 60 {hx} {hy}"), &ol, 16.0));
            b.push_str(&stroke(&format!("M70 82 Q78 60 {hx} {hy}"), body, 12.0));
            b.push_str(&head_wear(s, hx, hy - r * 0.8, r, stage));
            b.push_str(&stroke(
                &format!("M{} {} l-6 4 m6 -4 l-6 -2", hx - r, hy + 5.0),
                "#ff5a7a",
                1.8,
            ));
            b.push_str(&format!(
                r##"<ellipse class="cr__body" cx="{hx}" cy="{hy}" rx="{}" ry="{}" fill="{body}" {line}/>"##,
                r * 1.15,
                r * 0.85
            ));
            b.push_str(&ell(hx, hy + r * 0.45, r * 0.8, r * 0.35, belly, ""));
            b.push_str(&face_at(hx, hy - 2.0, 7.0, 4.0, &iris, false));
            top_star(&mut b, hx, hy - r - 6.0);
        }
        // A bug, three-quarters, facing left.
        6 => {
            let (cx, cy) = (72.0, 72.0 - 4.0 * fl);
            let legs = darker(body, 0.5);
            for k in 0..3 {
                let x = 40.0 + k as f64 * 16.0;
                b.push_str(&stroke(
                    &format!("M{x} {cy} l-8 -10 l-6 {}", 104.0 - cy + 10.0),
                    &legs,
                    3.0,
                ));
                b.push_str(&stroke(
                    &format!("M{} {cy} l6 -8 l8 {}", x + 4.0, 104.0 - cy + 8.0),
                    &legs,
                    3.0,
                ));
            }
            b.push_str(&side_wings(s, cx, cy - 10.0, 20.0, stage));
            b.push_str(&ell(cx, cy, 26.0 + 3.0 * flong, 18.0, body, &line));
            b.push_str(&format!(
                r##"<path d="M{} {cy} q0 -22 26 -20 q26 2 26 20z" fill="{accent}" {line}/>"##,
                cx - 26.0
            ));
            b.push_str(&sheen(
                &id,
                &format!(
                    r##"<path d="M{} {cy} q0 -22 26 -20 q26 2 26 20z" fill="{accent}"/>"##,
                    cx - 26.0
                ),
            ));
            b.push_str(&stroke(
                &format!("M{cx} {} L{cx} {cy}", cy - 20.0),
                &ol,
                1.8,
            ));
            b.push_str(&ell(46.0, cy + 2.0, 10.0, 9.0, &darker(body, 0.2), ""));
            let r = 13.0 + 3.0 * fh;
            let (hx, hy) = (34.0, cy - 4.0);
            b.push_str(&format!(
                r##"<path class="cr__leaf" d="M{} {} q-4 -14 -14 -16 M{} {} q2 -14 8 -18" fill="none" stroke="{legs}" stroke-width="2"/><circle class="cr__glow" cx="{}" cy="{}" r="3" fill="{accent}"/><circle class="cr__glow" cx="{}" cy="{}" r="3" fill="{accent}"/>"##,
                hx - 4.0, hy - r + 2.0, hx + 4.0, hy - r + 2.0,
                hx - 18.0, hy - r - 14.0, hx + 12.0, hy - r - 16.0
            ));
            if s.crest != 5 {
                b.push_str(&head_wear(&Shape { ears: 0, ..*s }, hx, hy - r, r, stage));
            }
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="{hx}" cy="{hy}" r="{r}" fill="{body}" {line}/>"##
            ));
            b.push_str(&face_at(hx, hy - 1.0, 6.0, 3.8, &iris, true));
            top_star(&mut b, hx, hy - r - 18.0);
        }
        // A crab, from the front.
        7 => {
            let cy = 80.0 - 4.0 * fl;
            let legs = darker(accent, 0.1);
            for side in [-1.0, 1.0] {
                for k in 0..3 {
                    let y = cy + 2.0 + k as f64 * 4.0;
                    b.push_str(&stroke(
                        &format!(
                            "M{} {y} l{} -8 l{} {}",
                            60.0 + side * 26.0,
                            side * 12.0,
                            side * 6.0,
                            104.0 - y + 8.0 - k as f64 * 2.0
                        ),
                        &legs,
                        3.5,
                    ));
                }
                b.push_str(&stroke(
                    &format!(
                        "M{} {} L{} {}",
                        60.0 + side * 8.0,
                        cy - 8.0,
                        60.0 + side * 10.0,
                        cy - 26.0
                    ),
                    body,
                    3.5,
                ));
            }
            let big = 1.0 + 0.12 * g + 0.15 * fh;
            for (side, class) in [(-1.0, "cr__fin"), (1.0, "cr__fin cr__fin--r")] {
                let (x, y) = (60.0 + side * 40.0, cy - 18.0);
                b.push_str(&stroke(
                    &format!("M{} {} L{x} {}", 60.0 + side * 24.0, cy - 2.0, y + 6.0),
                    &legs,
                    5.0,
                ));
                b.push_str(&format!(
                    r##"<g class="{class}"><ellipse cx="{x}" cy="{y}" rx="{:.1}" ry="{:.1}" fill="{accent}" {line}/><path d="M{x} {y} l{:.1} -{:.1} l{:.1} {:.1}z" fill="#fff" opacity=".8"/></g>"##,
                    11.0 * big,
                    9.0 * big,
                    side * -4.0,
                    9.0 * big,
                    side * -6.0,
                    3.0 * big
                ));
            }
            b.push_str(&ell(60.0, cy, 31.0 + 3.0 * flong, 16.0, body, &line));
            b.push_str(&sheen(&id, &ell(60.0, cy, 31.0, 16.0, body, "")));
            b.push_str(&ell(60.0, cy + 8.0, 22.0, 6.0, belly, ""));
            if s.pattern == 1 {
                b.push_str(&spots(60.0, cy - 2.0, 24.0, 10.0, accent));
            }
            if s.back == 1 {
                for k in 0..5 {
                    b.push_str(&format!(
                        r##"<path d="M{} {} l3 -7 l3 7z" fill="{accent}"/>"##,
                        44.0 + k as f64 * 6.0,
                        cy - 14.0
                    ));
                }
            }
            b.push_str(&eyes(50.0, 70.0, cy - 28.0, 5.0, &iris));
            b.push_str(&cheeks(46.0, 74.0, cy + 1.0));
            b.push_str(&smile(60.0, cy + 1.0));
            top_star(&mut b, 60.0, cy - 40.0);
        }
        // A jellyfish.
        8 => {
            floating = true;
            let cy = 52.0;
            let w = 30.0 + 3.0 * fh;
            for k in 0..5 {
                let x = 60.0 - 20.0 + k as f64 * 10.0;
                b.push_str(&format!(
                    r##"<path class="cr__leaf cr__leaf--{}" d="M{x} {} q-6 8 0 16 q6 8 0 {}" fill="none" stroke="{accent}" stroke-width="3" stroke-linecap="round" opacity=".9"/>"##,
                    k % 3 + 1,
                    cy + 14.0,
                    16.0 + 4.0 * g
                ));
            }
            let dome = format!(
                r##"M{} {} Q{} {} 60 {} Q{} {} {} {} Q75 {} 60 {} Q45 {} {} {}z"##,
                60.0 - w,
                cy + 10.0,
                60.0 - w,
                cy - 26.0 - 4.0 * flong,
                cy - 26.0 - 4.0 * flong,
                60.0 + w,
                cy - 26.0 - 4.0 * flong,
                60.0 + w,
                cy + 10.0,
                cy + 16.0,
                cy + 12.0,
                cy + 16.0,
                60.0 - w,
                cy + 10.0
            );
            b.push_str(&format!(
                r##"<path class="cr__body" d="{dome}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<path d="{dome}" fill="{body}"/>"##),
            ));
            b.push_str(&format!(r##"<circle class="cr__glow" cx="60" cy="{}" r="6" fill="{accent}" opacity=".5"/>"##, cy - 12.0));
            for k in 0..7 {
                b.push_str(&format!(
                    r##"<circle cx="{}" cy="{}" r="4" fill="{belly}"/>"##,
                    60.0 - w + 4.0 + k as f64 * (w * 2.0 - 8.0) / 6.0,
                    cy + 11.0
                ));
            }
            if s.pattern == 1 {
                b.push_str(&spots(60.0, cy - 6.0, w * 0.7, 12.0, accent));
            }
            b.push_str(&head_wear(
                &Shape { ears: 0, ..*s },
                60.0,
                cy - 26.0,
                w,
                stage,
            ));
            b.push_str(&face_at(60.0, cy - 4.0, 8.0, 4.6, &iris, true));
            top_star(&mut b, 60.0, cy - 36.0);
        }
        // A stone golem.
        9 => {
            let fist = darker(accent, 0.1);
            for (x, y) in [(34.0, 50.0), (86.0, 50.0)] {
                b.push_str(&format!(r##"<path class="cr__glow" d="M{} {} l4 -14 l4 14z" fill="{accent}" stroke="#fff" stroke-width="1.2"/>"##, x - 4.0, y));
            }
            for x in [48.0, 72.0] {
                b.push_str(&format!(
                    r##"<path d="M{} 92 h14 v12 h-14z" fill="{body}" {line}/>"##,
                    x - 7.0
                ));
            }
            let h = 4.0 * flong;
            let torso = format!(
                "M34 {} L60 {} L86 {} L90 86 L60 94 L30 86z",
                56.0 - h,
                48.0 - h,
                56.0 - h
            );
            b.push_str(&format!(
                r##"<path class="cr__body" d="{torso}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<path d="{torso}" fill="{body}"/>"##),
            ));
            b.push_str(&format!(
                r##"<path d="M48 64 L60 60 L72 64 L70 82 L50 82z" fill="{belly}"/>"##
            ));
            for side in [-1.0, 1.0] {
                let x = 60.0 + side * 32.0;
                b.push_str(&format!(
                    r##"<path d="M{} {} l{} 4 l{} 28 l{} 0z" fill="{body}" {line}/>"##,
                    x,
                    56.0 - h,
                    side * 10.0,
                    side * -2.0,
                    side * -12.0
                ));
                b.push_str(&format!(
                    r##"<path d="M{} 84 l{} -2 l{} 8 l{} 8 l{} 0 z" fill="{fist}" {line}/>"##,
                    x - side * 2.0,
                    side * 12.0,
                    side * 2.0,
                    side * -6.0,
                    side * -10.0
                ));
            }
            let r = 11.0 + 3.0 * fh;
            let hy = 40.0 - h;
            b.push_str(&head_wear(&Shape { ears: 0, ..*s }, 60.0, hy - r, r, stage));
            b.push_str(&format!(
                r##"<path d="M{} {hy} L{} {} L{} {} L{} {hy} L{} {} L{} {}z" fill="{body}" {line}/>"##,
                60.0 - r, 60.0 - r * 0.6, hy - r, 60.0 + r * 0.6, hy - r, 60.0 + r, 60.0 + r * 0.7, hy + r * 0.8, 60.0 - r * 0.7, hy + r * 0.8
            ));
            if s.back == 3 {
                b.push_str(&format!(
                    r##"<path d="M36 {} q24 -12 48 0 q-24 6 -48 0z" fill="#5fae5a"/>"##,
                    56.0 - h
                ));
            }
            b.push_str(&face_at(60.0, hy - 1.0, 5.5, 3.4, &iris, false));
            top_star(&mut b, 60.0, hy - r - 6.0);
        }
        // A bulb on its roots, leaves on top.
        10 => {
            let root = darker("#8a6a3a", 0.1);
            for (d, x) in [
                ("q-6 10 -14 12", 50.0),
                ("q0 10 2 14", 60.0),
                ("q6 10 14 12", 70.0),
            ] {
                b.push_str(&stroke(&format!("M{x} 94 {d}"), &root, 4.0));
            }
            let n = 3 + stage;
            for k in 0..n {
                let a = -50.0 + 100.0 * k as f64 / (n - 1) as f64;
                b.push_str(&format!(
                    r##"<ellipse class="cr__leaf cr__leaf--{}" cx="60" cy="40" rx="6" ry="16" fill="{accent}" {line} transform="rotate({a} 60 56)"/>"##,
                    k % 3 + 1
                ));
            }
            if stage >= 1 {
                if stage >= 2 {
                    for k in 0..5 {
                        let a = k as f64 * 72.0;
                        b.push_str(&format!(r##"<ellipse cx="60" cy="26" rx="4" ry="7" fill="{belly}" transform="rotate({a} 60 32)"/>"##));
                    }
                }
                b.push_str(r##"<circle class="cr__glow" cx="60" cy="32" r="5" fill="#ffd27a"/>"##);
            }
            b.push_str(&ell(60.0, 76.0, 26.0, 23.0, body, &line));
            b.push_str(&sheen(&id, &ell(60.0, 76.0, 26.0, 23.0, body, "")));
            b.push_str(&ell(60.0, 84.0, 15.0, 11.0, belly, ""));
            if s.pattern == 1 {
                b.push_str(&spots(60.0, 74.0, 20.0, 16.0, accent));
            }
            if s.pattern == 2 {
                for x in [48.0, 60.0, 72.0] {
                    b.push_str(&stroke(
                        &format!("M{x} 56 q-3 20 0 40"),
                        &darker(body, 0.15),
                        2.5,
                    ));
                }
            }
            b.push_str(&side_wings(s, 60.0, 76.0, 24.0, stage));
            b.push_str(&face_at(60.0, 74.0, 9.0, 4.6, &iris, true));
        }
        // A frog.
        11 => {
            let leg = darker(body, 0.1);
            for x in [28.0, 92.0] {
                b.push_str(&ell(x, 94.0, 12.0 + 2.0 * fl, 9.0, &leg, &line));
            }
            b.push_str(&head_wear(
                &Shape { ears: 0, ..*s },
                60.0,
                66.0,
                20.0,
                stage,
            ));
            b.push_str(&ell(60.0, 86.0, 36.0, 19.0 + 2.0 * fh, body, &line));
            b.push_str(&sheen(&id, &ell(60.0, 86.0, 36.0, 19.0, body, "")));
            b.push_str(&ell(60.0, 93.0, 24.0, 9.0, belly, ""));
            if s.pattern != 0 {
                b.push_str(&spots(60.0, 84.0, 28.0, 14.0, accent));
            }
            for x in [44.0, 76.0] {
                b.push_str(&format!(
                    r##"<circle cx="{x}" cy="64" r="11" fill="{body}" {line}/>"##
                ));
                b.push_str(&ell(x, 104.0, 8.0, 3.5, &leg, ""));
            }
            b.push_str(&eyes(44.0, 76.0, 63.0, 5.2, &iris));
            b.push_str(&cheeks(36.0, 84.0, 82.0));
            b.push_str(&stroke("M40 84 Q60 96 80 84", dark, 2.4));
            top_star(&mut b, 60.0, 46.0);
        }
        // A spirit floating, trailing off in a wisp.
        12 => {
            floating = true;
            let r = 22.0 + 3.0 * fh;
            let cy = 48.0;
            b.push_str(&format!(
                r##"<path class="cr__tail" d="M{} {} Q{} {} {} {} Q{} {} {} {}z" fill="{body}" {line}/><circle class="cr__glow" cx="{}" cy="{}" r="5" fill="{accent}"/>"##,
                60.0 - r * 0.8, cy + 8.0,
                56.0, cy + 46.0 + 4.0 * flong,
                90.0, cy + 50.0 + 4.0 * flong,
                72.0, cy + 36.0,
                60.0 + r * 0.8, cy + 8.0,
                90.0, cy + 50.0 + 4.0 * flong
            ));
            b.push_str(&side_wings(s, 60.0, cy, r, stage));
            b.push_str(&head_wear(s, 60.0, cy - r, r, stage));
            for (x, a) in [(60.0 - r - 2.0, 40.0), (60.0 + r + 2.0, -40.0)] {
                b.push_str(&format!(r##"<ellipse cx="{x}" cy="{}" rx="5" ry="8" fill="{body}" {line} transform="rotate({a} {x} {})"/>"##, cy + 8.0, cy + 8.0));
            }
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="60" cy="{cy}" r="{r}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<circle cx="60" cy="{cy}" r="{r}" fill="{body}"/>"##),
            ));
            b.push_str(&ell(60.0, cy + r * 0.35, r * 0.55, r * 0.4, belly, ""));
            for (k, (x, y)) in [(24.0, 30.0), (98.0, 42.0), (30.0, 78.0)]
                .iter()
                .enumerate()
            {
                b.push_str(&format!(r##"<circle class="cr__glow" cx="{x}" cy="{y}" r="{}" fill="{accent}" opacity=".8"/>"##, 3.0 - k as f64 * 0.5));
            }
            b.push_str(&face_at(60.0, cy, 9.0, 4.8, &iris, true));
            top_star(&mut b, 60.0, cy - r - 8.0);
        }
        // A turtle, facing left.
        14 => {
            let skin = darker(belly, 0.12);
            for (x, y) in [(34.0, 98.0), (88.0, 98.0), (46.0, 100.0), (76.0, 100.0)] {
                b.push_str(&ell(x, y, 7.0, 7.0 + 2.0 * fl, &skin, &line));
            }
            b.push_str(&format!(
                r##"<path d="M100 84 l10 4 l-10 2z" fill="{skin}"/>"##
            ));
            let h = 40.0 + 4.0 * flong;
            let shell = format!(
                "M24 86 Q26 {} 64 {} Q102 {} 102 86z",
                86.0 - h,
                86.0 - h,
                86.0 - h
            );
            b.push_str(&format!(
                r##"<path class="cr__body" d="{shell}" fill="{body}" {line}/>"##
            ));
            b.push_str(&sheen(
                &id,
                &format!(r##"<path d="{shell}" fill="{body}"/>"##),
            ));
            let plate = darker(accent, 0.05);
            for (x, y) in [(63.0, 64.0), (46.0, 74.0), (80.0, 74.0)] {
                b.push_str(&format!(r##"<path d="M{} {y} l6 -7 h10 l6 7 l-6 7 h-10z" fill="{plate}" opacity=".85"/>"##, x - 11.0));
            }
            if s.back == 3 {
                b.push_str(&format!(
                    r##"<path d="M34 {} q30 -22 60 0 q-30 6 -60 0z" fill="#5fae5a"/>"##,
                    84.0 - h * 0.6
                ));
            }
            if s.back == 1 {
                for k in 0..5 {
                    b.push_str(&format!(
                        r##"<path d="M{} {} l4 -9 l4 9z" fill="{accent}"/>"##,
                        44.0 + k as f64 * 8.0,
                        88.0 - h + 2.0
                    ));
                }
            }
            b.push_str(&ell(63.0, 87.0, 40.0, 5.0, belly, &line));
            let r = 12.0 + 3.0 * fh;
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="22" cy="76" r="{r}" fill="{skin}" {line}/>"##
            ));
            b.push_str(&face_at(19.0, 74.0, 5.0, 3.6, &iris, true));
            top_star(&mut b, 22.0, 76.0 - r - 6.0);
        }
        // A butterfly.
        _ => {
            floating = true;
            let spot = if s.pattern == 0 { belly } else { accent };
            let big = 1.0 + 0.08 * g;
            for (side, class) in [(-1.0, "cr__wing"), (1.0, "cr__wing cr__wing--r")] {
                let (x, lx) = (60.0 + side * 26.0 * big, 60.0 + side * 18.0 * big);
                b.push_str(&format!(
                    r##"<g class="{class}"><ellipse cx="{x}" cy="50" rx="{:.1}" ry="{:.1}" fill="{accent}" {line} transform="rotate({} {x} 50)"/><ellipse cx="{lx}" cy="76" rx="{:.1}" ry="{:.1}" fill="{}" {line}/><circle cx="{x}" cy="48" r="7" fill="{spot}"/><circle cx="{x}" cy="48" r="3" fill="{dark}"/></g>"##,
                    22.0 * big,
                    16.0 * big,
                    side * 25.0,
                    13.0 * big,
                    10.0 * big,
                    darker(accent, 0.15)
                ));
            }
            b.push_str(&ell(60.0, 70.0, 9.0, 18.0, body, &line));
            for k in 0..5 {
                b.push_str(&format!(
                    r##"<circle cx="{}" cy="56" r="4" fill="{belly}"/>"##,
                    52.0 + k as f64 * 4.0
                ));
            }
            b.push_str(&format!(
                r##"<path class="cr__leaf" d="M56 34 q-6 -12 -16 -14 M64 34 q6 -12 16 -14" fill="none" stroke="{body}" stroke-width="2"/><ellipse cx="42" cy="22" rx="4" ry="2.5" fill="{belly}"/><ellipse cx="78" cy="22" rx="4" ry="2.5" fill="{belly}"/>"##
            ));
            b.push_str(&format!(
                r##"<circle class="cr__body" cx="60" cy="44" r="12" fill="{body}" {line}/>"##
            ));
            b.push_str(&face_at(60.0, 43.0, 5.0, 3.5, &iris, false));
            top_star(&mut b, 60.0, 26.0);
        }
    }
    let shadow = if floating {
        r##"<ellipse class="cr__shadow" cx="60" cy="110" rx="18" ry="3.5" fill="#000" opacity=".18"/>"##
    } else {
        r##"<ellipse class="cr__shadow" cx="60" cy="107" rx="34" ry="5" fill="#000" opacity=".22"/>"##
    };
    let (behind, over) = match head.get() {
        Some((x, y)) => marks(s, stage, (x, y + 22.0, 13.0), (60.0, 66.0)),
        None => (String::new(), String::new()),
    };
    let scale = 1.0 + g * 0.06;
    format!(
        r#"{shadow}<g class="cr__all" transform="translate(60 108) scale({scale}) translate(-60 -108)">{behind}{b}{over}</g>"#
    )
}
