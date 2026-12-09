//! The PNG images of the site: the app icons and the Open Graph image, rasterised once at
//! startup from the SVG drawings of [`crate::art`] (resvg, pure Rust).

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

use crate::art;

/// The icons listed in the manifest: file and size.
pub const MANIFEST_ICONS: [(&str, &str); 2] =
    [("icon-192.png", "192x192"), ("icon-512.png", "512x512")];

/// Every PNG file served, by name.
pub struct Icons {
    files: Vec<(&'static str, Vec<u8>)>,
}

impl Icons {
    pub fn render() -> Icons {
        let rounded = art::app_icon(0.0, true);
        let square = art::app_icon(0.0, false);
        let maskable = art::app_icon(0.14, false);
        let og = art::og_image();
        let files = vec![
            ("icon-192.png", rasterise(&square, 192, 192)),
            ("icon-512.png", rasterise(&square, 512, 512)),
            ("maskable-512.png", rasterise(&maskable, 512, 512)),
            ("apple-touch-icon.png", rasterise(&square, 180, 180)),
            ("favicon.png", rasterise(&rounded, 48, 48)),
            ("og.png", rasterise(&og, 1200, 630)),
        ];
        Icons { files }
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.files
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, b)| b.as_slice())
    }

    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.files.iter().map(|(n, _)| *n)
    }
}

/// An SVG drawn into a `width` × `height` PNG.
fn rasterise(svg: &str, width: u32, height: u32) -> Vec<u8> {
    let tree =
        Tree::from_str(svg, &Options::default(), &Resolvers::default()).expect("valid SVG drawing");
    let size = tree.size();
    let mut pixmap = Pixmap::new(width, height).expect("non-empty image");
    let transform =
        Transform::from_scale(width as f32 / size.width(), height as f32 / size.height());
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.encode_png().expect("PNG encoding")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_every_icon() {
        let icons = Icons::render();
        for name in icons.names() {
            let png = icons.get(name).unwrap();
            assert_eq!(&png[1..4], b"PNG", "{name}");
            assert!(png.len() > 500, "{name} is empty");
        }
    }
}
