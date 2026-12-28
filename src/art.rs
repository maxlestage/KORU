//! The illustrations of the site, drawn in Rust: the koru logo, the creatures, the
//! landscapes and the icons, as SVG. The same drawings become the PNG icons of the app.

use std::fmt::Write;

use koru_core::SpeciesId;

pub use koru_art::{app_icon, koru_path, logo_mark};

/// The creatures the site shows, the companion first: ten of the 151, of every element.
pub const SHOWN: [SpeciesId; 10] = [
    SpeciesId::KORUVAL,
    SpeciesId::CENDRIL,
    SpeciesId::NERION,
    SpeciesId::LUMINELLE,
    SpeciesId::NIVOR,
    SpeciesId::AERION,
    SpeciesId::MYCELIS,
    SpeciesId::SELUNE,
    SpeciesId::STALAGOR,
    SpeciesId::ECHORYN,
];

/// The side of the creatures' portraits, in pixels.
pub const PORTRAIT: u32 = 224;

/// The portrait of a creature at a stage: a picture of its 3D model, the same as in the
/// game, drawn by the server (`/creatures/koruval-0.webp`). What is around it says its name.
pub fn creature(species: SpeciesId, stage: usize, class: &str) -> String {
    picture(species, stage, class, r#"loading="lazy" decoding="async""#)
}

/// The same in the game and the islands, which draw it again at each tap: at once, so that
/// it never blinks.
pub fn creature_now(species: SpeciesId, stage: usize, class: &str) -> String {
    picture(species, stage, class, r#"decoding="sync""#)
}

fn picture(species: SpeciesId, stage: usize, class: &str, loading: &str) -> String {
    format!(
        r#"<img class="cr {class}" src="{}" width="{PORTRAIT}" height="{PORTRAIT}" alt="" {loading}/>"#,
        crate::routes::link(&format!(
            "{}?v={:08x}",
            portrait_path(species, stage),
            koru_view::CREATURES_VERSION
        ))
    )
}

/// The address of a portrait, without the base path nor its version.
pub fn portrait_path(species: SpeciesId, stage: usize) -> String {
    format!("/creatures/{}-{}.webp", species.key(), stage.min(2))
}

/// Where the creatures stand on the Open Graph image: the corner and the side of each.
pub fn og_crew() -> impl Iterator<Item = (SpeciesId, usize, i32, i32, u32)> {
    // Behind first, so that the companion stands in front.
    [
        (SHOWN[4], 2, 470, 40, 250),
        (SHOWN[1], 2, 850, 30, 330),
        (SHOWN[2], 2, 440, 330, 280),
        (SHOWN[5], 1, 930, 340, 260),
        (SHOWN[0], 2, 620, 170, 440),
    ]
    .into_iter()
}

/// The Open Graph image (1200 × 630): a landscape and the logo; the creatures of
/// [`og_crew`] are drawn over it.
pub fn og_image() -> String {
    let mut s = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630"><defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0b2a3a"/><stop offset="0.6" stop-color="#174a45"/><stop offset="1" stop-color="#f3a86b"/></linearGradient><linearGradient id="fg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d6ffc9"/><stop offset="1" stop-color="#4fcf8a"/></linearGradient></defs><rect width="1200" height="630" fill="url(#sky)"/><circle cx="930" cy="190" r="120" fill="#ffd27a" opacity="0.9"/><path d="M0 470 C200 380 380 430 600 400 S1000 340 1200 420 V630 H0z" fill="#1d5c4b"/><path d="M0 540 C250 480 450 520 700 500 S1050 470 1200 520 V630 H0z" fill="#123f35"/>"##,
    );
    let _ = write!(
        s,
        r##"<g transform="translate(120 120) scale(3.4)"><path d="{}" fill="none" stroke="url(#fg)" stroke-width="9" stroke-linecap="round"/><circle cx="47" cy="40" r="5.5" fill="#ffd27a"/></g>"##,
        koru_path(47.0, 40.0, 28.0, 2.1)
    );
    s.push_str("</svg>");
    s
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
        "sound" => "M4 9.5h3.5L12 5.5v13l-4.5-4H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11",
        "pointer" => "M6 3l12 7-5.2 1.6L10.4 17zM13 12l5 5",
        "menu" => "M4 7h16M4 12h16M4 17h16",
        "close" => "M6 6l12 12M18 6L6 18",
        "globe" => {
            "M12 3a9 9 0 1 1 0 18a9 9 0 0 1 0-18M3 12h18M12 3c2.6 2.6 3.6 5.6 3.6 9s-1 6.4-3.6 9c-2.6-2.6-3.6-5.6-3.6-9s1-6.4 3.6-9"
        }
        "up" => "M12 19V5M6 11l6-6 6 6",
        "right" => "M5 12h14M13 6l6 6-6 6",
        "down" => "M12 5v14M6 13l6 6 6-6",
        "forward" => "M5 6l6 6-6 6M12 6l6 6-6 6",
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
        "fish" => {
            "M2 12c3-3 7.5-4.5 11-4.5S18 9.5 18 12s-1.5 4.5-5 4.5S5 15 2 12zM18 12l4-3.5v7zM7 11h.01"
        }
        "layers" => "M12 3l9 5-9 5-9-5zM3 13l9 5 9-5M3 17.5l9 5 9-5",
        "doc" => "M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6",
        "turn-left" => "M9 4L4 8.5 9 13M4 8.5h9a6 6 0 0 1 0 12H8",
        "turn-right" => "M15 4l5 4.5-5 4.5M20 8.5h-9a6 6 0 0 0 0 12h5",
        "zoom-in" => {
            "M10.5 3.5a7 7 0 1 1 0 14a7 7 0 0 1 0-14M15.5 15.5L21 21M10.5 7.5v6M7.5 10.5h6"
        }
        "zoom-out" => "M10.5 3.5a7 7 0 1 1 0 14a7 7 0 0 1 0-14M15.5 15.5L21 21M7.5 10.5h6",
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
        for c in SHOWN {
            for stage in 0..3 {
                let img = creature(c, stage, "");
                assert!(img.contains(&format!("/creatures/{}-{stage}.webp?v=", c.key())));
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
