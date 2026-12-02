//! The textures of the characters (`assets/people`, JPEG): their names, their bytes for the
//! engines (Unity decodes them, the server sends them to the browser), and their pixels
//! for the software renderer.

/// Changes with the textures, so that browsers fetch them again (`?v=`).
pub const VERSION: &str = "1";

/// Every texture, by name.
pub const NAMES: [&str; 27] = [
    "eye",
    "hair_1",
    "hair_2",
    "head_f_dark",
    "head_f_light",
    "head_m_dark",
    "head_m_light",
    "pants_black",
    "pants_grey",
    "pants_navy",
    "pants_olive",
    "peasant",
    "peasant_2",
    "peasant_sage",
    "peasant_sky",
    "peasant_white",
    "ranger",
    "ranger_3",
    "ranger_black",
    "ranger_blue",
    "ranger_purple",
    "ranger_red",
    "skin_f_dark",
    "skin_f_light",
    "skin_m_dark",
    "skin_m_light",
    "white",
];

/// The JPEG bytes of a texture (not in the browser bundle: it fetches them).
#[cfg(not(target_arch = "wasm32"))]
pub fn bytes(name: &str) -> Option<&'static [u8]> {
    macro_rules! people {
        ($($n:literal),*) => {
            match name {
                $($n => Some(include_bytes!(concat!("../assets/people/", $n, ".jpg")).as_slice()),)*
                _ => None,
            }
        };
    }
    people!(
        "eye",
        "hair_1",
        "hair_2",
        "head_f_dark",
        "head_f_light",
        "head_m_dark",
        "head_m_light",
        "pants_black",
        "pants_grey",
        "pants_navy",
        "pants_olive",
        "peasant",
        "peasant_2",
        "peasant_sage",
        "peasant_sky",
        "peasant_white",
        "ranger",
        "ranger_3",
        "ranger_black",
        "ranger_blue",
        "ranger_purple",
        "ranger_red",
        "skin_f_dark",
        "skin_f_light",
        "skin_m_dark",
        "skin_m_light",
        "white"
    )
}

/// The pixels of a texture: width, height, and RGB rows from the top.
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Pixels {
    /// The colour at `uv` (repeating), from 0 to 1, bilinear.
    pub fn sample(&self, uv: [f32; 2]) -> [f32; 3] {
        let (w, h) = (self.width as f32, self.height as f32);
        let x = uv[0].rem_euclid(1.0) * w - 0.5;
        let y = uv[1].rem_euclid(1.0) * h - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |x: f32, y: f32| {
            let xi = (x as i64).rem_euclid(self.width as i64) as usize;
            let yi = (y as i64).rem_euclid(self.height as i64) as usize;
            let o = (yi * self.width as usize + xi) * 3;
            [
                self.rgb[o] as f32 / 255.0,
                self.rgb[o + 1] as f32 / 255.0,
                self.rgb[o + 2] as f32 / 255.0,
            ]
        };
        let (a, b, c, d) = (
            at(x0, y0),
            at(x0 + 1.0, y0),
            at(x0, y0 + 1.0),
            at(x0 + 1.0, y0 + 1.0),
        );
        let mut o = [0.0; 3];
        for k in 0..3 {
            let top = a[k] + (b[k] - a[k]) * fx;
            let bottom = c[k] + (d[k] - c[k]) * fx;
            o[k] = top + (bottom - top) * fy;
        }
        o
    }
}

/// The decoded pixels of a texture, kept once decoded.
#[cfg(feature = "images")]
pub fn pixels(name: &str) -> Option<&'static Pixels> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<String, &'static Pixels>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(p) = cache.lock().ok()?.get(name) {
        return Some(p);
    }
    let img = image::load_from_memory_with_format(bytes(name)?, image::ImageFormat::Jpeg)
        .ok()?
        .to_rgb8();
    let p: &'static Pixels = Box::leak(Box::new(Pixels {
        width: img.width(),
        height: img.height(),
        rgb: img.into_raw(),
    }));
    cache.lock().ok()?.insert(name.to_owned(), p);
    Some(p)
}
