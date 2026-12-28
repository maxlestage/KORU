//! The 2D interface: panels, buttons, gauges and the portraits of the creatures (their 3D
//! models, as on the website), drawn to RGBA in Rust for the engine to show.

#[cfg(feature = "images")]
use resvg::tiny_skia::{Pixmap, Transform};
#[cfg(feature = "images")]
use resvg::usvg::{Options, Resolvers, Tree};

/// A species and its stage, as `<species>:<stage>`.
#[cfg(feature = "images")]
fn creature_of(name: &str) -> Option<(koru_core::SpeciesId, u8)> {
    let mut parts = name.split(':');
    let species = crate::species(parts.next()?)?;
    let stage: u8 = parts.next().unwrap_or("0").parse().ok()?;
    Some((species, stage.min(2)))
}

/// An image: `width × height` pixels, RGBA with straight alpha, rows from the top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    /// The same image, rows from the bottom (as GPU textures load them).
    pub fn flipped(&self) -> Image {
        let row = self.width as usize * 4;
        let rgba = self.rgba.chunks(row).rev().flatten().copied().collect();
        Image {
            width: self.width,
            height: self.height,
            rgba,
        }
    }

    /// As JPEG (smaller for photo-like pictures, such as the characters' portraits).
    #[cfg(feature = "images")]
    pub fn to_jpeg(&self, quality: u8) -> Vec<u8> {
        let rgb: Vec<u8> = self
            .rgba
            .chunks(4)
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        let mut out = Vec::new();
        let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality).encode(
            &rgb,
            self.width,
            self.height,
            image::ExtendedColorType::Rgb8,
        );
        out
    }

    /// As WebP without loss but for the last bits of each colour, which nobody sees: half
    /// the weight of a PNG, transparency included.
    #[cfg(feature = "images")]
    pub fn to_webp(&self) -> Vec<u8> {
        let rgba: Vec<u8> = self
            .rgba
            .chunks(4)
            .flat_map(|p| {
                if p[3] == 0 {
                    return [0; 4];
                }
                [p[0] & 0xf8 | 4, p[1] & 0xf8 | 4, p[2] & 0xf8 | 4, p[3]]
            })
            .collect();
        let mut out = Vec::new();
        let _ = image::codecs::webp::WebPEncoder::new_lossless(&mut out).encode(
            &rgba,
            self.width,
            self.height,
            image::ExtendedColorType::Rgba8,
        );
        out
    }

    #[cfg(feature = "images")]
    pub fn to_png(&self) -> Vec<u8> {
        let mut pixmap = Pixmap::new(self.width, self.height).expect("non-empty");
        for (i, px) in self.rgba.chunks(4).enumerate() {
            let c = resvg::tiny_skia::ColorU8::from_rgba(px[0], px[1], px[2], px[3]).premultiply();
            pixmap.pixels_mut()[i] = c;
        }
        pixmap.encode_png().expect("PNG encoding")
    }
}

/// An SVG drawing at `size × size` pixels.
#[cfg(feature = "images")]
pub fn rasterise(svg: &str, size: u32) -> Image {
    let tree =
        Tree::from_str(svg, &Options::default(), &Resolvers::default()).expect("valid drawing");
    let mut pixmap = Pixmap::new(size, size).expect("non-empty");
    let s = tree.size();
    resvg::render(
        &tree,
        Transform::from_scale(size as f32 / s.width(), size as f32 / s.height()),
        &mut pixmap.as_mut(),
    );
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Image {
        width: size,
        height: size,
        rgba,
    }
}

#[cfg(feature = "images")]
fn rounded(fill: &str, stroke: &str, defs: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><defs>{defs}</defs><rect x="2" y="2" width="92" height="92" rx="30" fill="{fill}" stroke="{stroke}" stroke-width="2"/></svg>"#
    )
}

/// The names of the interface images, for `koru_view_image`.
pub const NAMES: [&str; 15] = [
    "panel_contrast",
    "button_contrast",
    "button_main_contrast",
    "panel",
    "button",
    "button_main",
    "button_pressed",
    "bar_track",
    "bar_energy",
    "bar_trust",
    "bar_bond",
    "bar_xp",
    "logo",
    "edge_mark",
    "edge_mark_contrast",
];

/// An interface image by name, a creature's portrait (`portrait:<species>:<stage>`), its
/// silhouette before it is met (`silhouette:<species>:<stage>`, a dark shape as on the
/// website) or a character's (`person:<n>`). Panels and
/// buttons are drawn to be stretched in nine slices (borders of 32 px at 96 px).
#[cfg(feature = "images")]
pub fn image(name: &str, size: u32) -> Option<Image> {
    // A character's portrait (`person:37`), square, drawn in 3D.
    if let Some(n) = name.strip_prefix("person:") {
        let size = size.clamp(16, 512);
        return crate::render::portrait(n.parse().ok()?, size, size);
    }
    // A species not met yet: its shape alone, dark and see-through.
    if let Some(rest) = name.strip_prefix("silhouette:") {
        let (species, stage) = creature_of(rest)?;
        let mut img = crate::render::creature(species, stage, size.clamp(16, 512));
        for p in img.rgba.chunks_mut(4) {
            p[0] = 0;
            p[1] = 0;
            p[2] = 0;
            p[3] = (u16::from(p[3]) * 150 / 255) as u8;
        }
        return Some(img);
    }
    // A creature: its 3D model, in a halo of its colour.
    if let Some(rest) = name.strip_prefix("portrait:") {
        let (species, stage) = creature_of(rest)?;
        let size = size.clamp(16, 512);
        let mut img = crate::render::creature(species, stage, size);
        let halo = crate::mesh::hex(crate::creature_colors(species).0);
        let half = size as f32 / 2.0;
        for (i, p) in img.rgba.chunks_mut(4).enumerate() {
            let (x, y) = (i as u32 % size, i as u32 / size);
            let far = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half);
            // Under the creature: a disc at a quarter of its strength, with a soft edge.
            let under = 0.25 * (half * 0.967 - far + 0.5).clamp(0.0, 1.0);
            let over = f32::from(p[3]) / 255.0;
            let alpha = over + under * (1.0 - over);
            if alpha > 0.0 {
                for k in 0..3 {
                    let c = f32::from(p[k]) * over + halo[k] * 255.0 * under * (1.0 - over);
                    p[k] = (c / alpha).round() as u8;
                }
                p[3] = (alpha * 255.0).round() as u8;
            }
        }
        return Some(img);
    }
    let gradient = |id: &str, a: &str, b: &str| {
        format!(
            r#"<linearGradient id="{id}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>"#
        )
    };
    let svg = match name {
        "panel" => rounded("#081e1c", "#2a4a44", "")
            .replace("fill=\"#081e1c\"", "fill=\"#081e1c\" fill-opacity=\"0.86\""),
        "button" => rounded("#ffffff", "#ffffff", "").replace(
            "fill=\"#ffffff\" stroke",
            "fill=\"#ffffff\" fill-opacity=\"0.14\" stroke-opacity=\"0.25\" stroke",
        ),
        "button_main" => rounded("url(#g)", "#b8f5a8", &gradient("g", "#9af5ba", "#3cbf77")),
        "button_pressed" => rounded("url(#g)", "#2f9d63", &gradient("g", "#3cbf77", "#2f9d63")),
        "bar_track" => rounded("#000000", "#ffffff", "").replace(
            "fill=\"#000000\" stroke=\"#ffffff\"",
            "fill=\"#000000\" fill-opacity=\"0.35\" stroke=\"#ffffff\" stroke-opacity=\"0.2\"",
        ),
        "bar_energy" => rounded("url(#g)", "none", &gradient("g", "#6fe09a", "#b8f5a8")),
        "bar_trust" => rounded("url(#g)", "none", &gradient("g", "#ff8a9c", "#ffcf6e")),
        "bar_bond" => rounded("url(#g)", "none", &gradient("g", "#ff8a9c", "#c4b2ff")),
        "bar_xp" => rounded("url(#g)", "none", &gradient("g", "#5cb8ff", "#9fe3ff")),
        "logo" => koru_art::app_icon(0.0, true),
        // The band along the edge that is overlooked: bright, warm, stretched along it.
        "edge_mark" => format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><defs>{}</defs><rect width="96" height="96" fill="url(#g)"/></svg>"#,
            gradient("g", "#ff5a3c", "#ffb020")
        ),
        "edge_mark_contrast" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96"><rect width="96" height="96" fill="#ffe14d"/></svg>"##.to_owned()
        }
        // High contrast: black, white edges, yellow for the main button.
        "panel_contrast" => {
            rounded("#000000", "#ffffff", "").replace("stroke-width=\"2\"", "stroke-width=\"5\"")
        }
        "button_contrast" => {
            rounded("#000000", "#ffffff", "").replace("stroke-width=\"2\"", "stroke-width=\"5\"")
        }
        "button_main_contrast" => {
            rounded("#ffe14d", "#ffffff", "").replace("stroke-width=\"2\"", "stroke-width=\"5\"")
        }
        _ => return None,
    };
    Some(rasterise(&svg, size.clamp(16, 1024)))
}

#[cfg(all(test, feature = "images"))]
mod tests {
    use super::*;
    use koru_core::SpeciesId;

    #[test]
    fn draws_every_image_and_portrait() {
        for name in NAMES {
            let img = image(name, 96).unwrap();
            assert_eq!(img.rgba.len(), 96 * 96 * 4, "{name}");
            assert!(img.rgba.chunks(4).any(|p| p[3] > 0), "{name} is empty");
        }
        for s in SpeciesId::ALL {
            let img = image(&format!("portrait:{}:2", s.key()), 128).unwrap();
            assert!(img.rgba.chunks(4).filter(|p| p[3] > 200).count() > 1500);
        }
        assert!(image("portrait:nobody:0", 64).is_none());
        // Before it is met: the same shape, dark and see-through, without the halo.
        let shadow = image("silhouette:nerion:0", 96).unwrap();
        let shape = shadow.rgba.chunks(4).filter(|p| p[3] > 0);
        assert!(shape.clone().count() > 1500);
        assert!(
            shape
                .clone()
                .all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0 && p[3] <= 150)
        );
        let halo = image("portrait:nerion:0", 96).unwrap();
        assert!(halo.rgba.chunks(4).filter(|p| p[3] > 0).count() > shape.count());
        assert!(image("silhouette:nobody:0", 64).is_none());
        let img = image("logo", 32).unwrap();
        assert_eq!(img.flipped().flipped(), img);
    }
}
