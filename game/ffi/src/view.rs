//! The presentation through the C ABI: models (meshes as plain arrays), animation poses,
//! the staging of the game, the effects of events and the 2D interface images.

use std::ffi::c_char;
use std::ptr;

use koru_view::anim::{Anim, pose};
use koru_view::model::{self, Model};
use koru_view::texture::{self, Image};
use koru_view::world;

use crate::{KoruGame, from_c, to_c};

/// A model: its parts, and for a place its environment.
pub struct KoruModel(pub(crate) Model);

/// An interface image (RGBA, rows from the bottom, as GPU textures load them).
pub struct KoruImage(Image);

pub(crate) fn boxed(model: Option<Model>) -> *mut KoruModel {
    model.map_or(ptr::null_mut(), |m| Box::into_raw(Box::new(KoruModel(m))))
}

/// A place (`Meadow`…): its ground, props, sky, light and camera. Null if unknown.
///
/// # Safety
/// `place` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_place(place: *const c_char) -> *mut KoruModel {
    boxed(
        unsafe { from_c(place) }
            .and_then(koru_view::place_id)
            .map(world::place),
    )
}

/// A creature (`koruval`…) at a stage (0, 1 or 2). Null if unknown.
///
/// # Safety
/// `species` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_creature(species: *const c_char, stage: u8) -> *mut KoruModel {
    boxed(
        unsafe { from_c(species) }
            .and_then(koru_view::species)
            .map(|s| model::creature(s, stage)),
    )
}

/// A particle of the effects: `heart` or `sparkle`. Null if unknown.
///
/// # Safety
/// `name` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_particle(name: *const c_char) -> *mut KoruModel {
    boxed(unsafe { from_c(name) }.and_then(model::particle))
}

/// # Safety
/// `model` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_count(model: *const KoruModel) -> u32 {
    unsafe { model.as_ref() }.map_or(0, |m| m.0.parts.len() as u32)
}

/// # Safety
/// `model` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_vertex_count(model: *const KoruModel, part: u32) -> u32 {
    unsafe { model.as_ref() }
        .and_then(|m| m.0.parts.get(part as usize))
        .map_or(0, |p| p.mesh.positions.len() as u32)
}

/// # Safety
/// `model` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_index_count(model: *const KoruModel, part: u32) -> u32 {
    unsafe { model.as_ref() }
        .and_then(|m| m.0.parts.get(part as usize))
        .map_or(0, |p| p.mesh.indices.len() as u32)
}

/// Writes 6 floats: the pivot (x, y, z), the animation, its phase and its amount.
///
/// # Safety
/// `model` comes from this library; `out` has room for 6 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_info(
    model: *const KoruModel,
    part: u32,
    out: *mut f32,
) -> bool {
    let Some(p) = (unsafe { model.as_ref() }).and_then(|m| m.0.parts.get(part as usize)) else {
        return false;
    };
    if out.is_null() {
        return false;
    }
    let values = [
        p.pivot[0],
        p.pivot[1],
        p.pivot[2],
        p.anim as u32 as f32,
        p.phase,
        p.amount,
    ];
    unsafe { ptr::copy_nonoverlapping(values.as_ptr(), out, values.len()) };
    true
}

/// Copies a part's mesh: 3 floats per position and normal, 4 per colour (sRGB; alpha 1 is
/// lit, 0 glows), and the triangle indices.
///
/// # Safety
/// `model` comes from this library; the arrays have room for the counts given by
/// `koru_view_part_vertex_count` and `koru_view_part_index_count`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_copy(
    model: *const KoruModel,
    part: u32,
    positions: *mut f32,
    normals: *mut f32,
    colors: *mut f32,
    indices: *mut u32,
) -> bool {
    let Some(p) = (unsafe { model.as_ref() }).and_then(|m| m.0.parts.get(part as usize)) else {
        return false;
    };
    if positions.is_null() || normals.is_null() || colors.is_null() || indices.is_null() {
        return false;
    }
    let m = &p.mesh;
    unsafe {
        ptr::copy_nonoverlapping(
            m.positions.as_ptr().cast::<f32>(),
            positions,
            m.positions.len() * 3,
        );
        ptr::copy_nonoverlapping(
            m.normals.as_ptr().cast::<f32>(),
            normals,
            m.normals.len() * 3,
        );
        ptr::copy_nonoverlapping(m.colors.as_ptr().cast::<f32>(), colors, m.colors.len() * 4);
        ptr::copy_nonoverlapping(m.indices.as_ptr(), indices, m.indices.len());
    }
    true
}

/// The texture of a part, as its number in the list of textures (see
/// `koru_view_texture_copy`), or −1 for none.
///
/// # Safety
/// `model` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_texture(model: *const KoruModel, part: u32) -> i32 {
    (unsafe { model.as_ref() })
        .and_then(|m| m.0.parts.get(part as usize))
        .filter(|p| p.mesh.uvs.len() == p.mesh.positions.len())
        .and_then(|p| p.texture)
        .and_then(|t| koru_view::textures::NAMES.iter().position(|n| *n == t))
        .map_or(-1, |i| i as i32)
}

/// Copies a textured part's texture coordinates: 2 floats per vertex, from the top left
/// of the picture. False for a part without texture.
///
/// # Safety
/// `model` comes from this library; `out` has room for 2 floats per vertex.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_uvs(
    model: *const KoruModel,
    part: u32,
    out: *mut f32,
) -> bool {
    let Some(p) = (unsafe { model.as_ref() }).and_then(|m| m.0.parts.get(part as usize)) else {
        return false;
    };
    if out.is_null() || p.mesh.uvs.len() != p.mesh.positions.len() || p.mesh.uvs.is_empty() {
        return false;
    }
    unsafe {
        ptr::copy_nonoverlapping(p.mesh.uvs.as_ptr().cast::<f32>(), out, p.mesh.uvs.len() * 2)
    };
    true
}

/// The size in bytes of texture number `index` (a JPEG picture), 0 if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn koru_view_texture_size(index: u32) -> u32 {
    koru_view::textures::NAMES
        .get(index as usize)
        .and_then(|n| koru_view::textures::bytes(n))
        .map_or(0, |b| b.len() as u32)
}

/// Copies texture number `index`: its JPEG bytes, for the engine to decode.
///
/// # Safety
/// `out` has room for `koru_view_texture_size(index)` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_texture_copy(index: u32, out: *mut u8) -> bool {
    match (
        koru_view::textures::NAMES
            .get(index as usize)
            .and_then(|n| koru_view::textures::bytes(n)),
        out.is_null(),
    ) {
        (Some(b), false) => {
            unsafe { ptr::copy_nonoverlapping(b.as_ptr(), out, b.len()) };
            true
        }
        _ => false,
    }
}

/// The 27 floats of an environment (see [`koru_view_environment`]).
pub(crate) fn environment_floats(e: &koru_view::model::Environment) -> Vec<f32> {
    let rgb = |c: [f32; 4]| [c[0], c[1], c[2]];
    let mut v = Vec::with_capacity(27);
    v.extend(rgb(e.sky_top));
    v.extend(rgb(e.sky_horizon));
    v.extend(rgb(e.fog));
    v.extend([e.fog_start, e.fog_end]);
    v.extend(e.sun_direction);
    v.extend(rgb(e.sun));
    v.extend(rgb(e.ambient));
    v.extend(e.camera);
    v.extend(e.target);
    v.push(e.fov);
    v
}

/// Writes 27 floats for a place: sky top (rgb), sky horizon (rgb), fog (rgb), fog start,
/// fog end, sun direction (xyz), sun (rgb), ambient (rgb), camera (xyz), target (xyz),
/// vertical field of view. False for a model without environment (a creature).
///
/// # Safety
/// `model` comes from this library; `out` has room for 27 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_environment(model: *const KoruModel, out: *mut f32) -> bool {
    let Some(e) = (unsafe { model.as_ref() }).and_then(|m| m.0.environment) else {
        return false;
    };
    if out.is_null() {
        return false;
    }
    let v = environment_floats(&e);
    unsafe { ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
    true
}

/// # Safety
/// `model` comes from this library and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_free(model: *mut KoruModel) {
    if !model.is_null() {
        drop(unsafe { Box::from_raw(model) });
    }
}

/// Writes the pose of an animation (9 floats: offset xyz, rotation xyz in degrees, scale
/// xyz). With `calm`, decorative motions stay still.
///
/// # Safety
/// `out` has room for 9 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_pose(
    anim: u32,
    phase: f32,
    amount: f32,
    time: f32,
    calm: bool,
    out: *mut f32,
) {
    if out.is_null() {
        return;
    }
    let anim = Anim::from_u32(anim);
    let p = if calm && anim.decorative() {
        koru_view::anim::REST
    } else {
        pose(anim, phase, amount, time)
    };
    unsafe { ptr::copy_nonoverlapping(p.as_ptr(), out, 9) };
}

/// The staging of the game now (JSON): the place, the actors and the camera.
///
/// # Safety
/// `game` comes from `koru_game_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_stage(game: *const KoruGame) -> *mut c_char {
    match unsafe { game.as_ref() } {
        Some(g) => to_c(
            serde_json::to_string(&koru_view::stage::stage(&g.game)).expect("stages serialize"),
        ),
        None => ptr::null_mut(),
    }
}

/// An interface image (`panel`, `button`, `button_main`, `button_pressed`, `bar_track`,
/// `bar_energy`, `bar_trust`, `bar_bond`, `logo`, or `portrait:<species>:<stage>`) at
/// `size × size` pixels. Null if unknown.
///
/// # Safety
/// `name` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_image(name: *const c_char, size: u32) -> *mut KoruImage {
    unsafe { from_c(name) }
        .and_then(|n| texture::image(n, size))
        .map_or(ptr::null_mut(), |i| {
            Box::into_raw(Box::new(KoruImage(i.flipped())))
        })
}

/// The map of `radius` metres around the player (60 for the little map, 160 for the big
/// one) at `size × size` pixels, turned by `turn` degrees so that the way the camera
/// looks is up (the same drawing as the website's). Free it with `koru_view_image_free`.
///
/// # Safety
/// `game` comes from `koru_game_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_map_image(
    game: *const KoruGame,
    size: u32,
    turn: f32,
    radius: f32,
) -> *mut KoruImage {
    let Some(g) = (unsafe { game.as_ref() }) else {
        return ptr::null_mut();
    };
    let map = koru_view::map::map_around(&g.game, radius);
    let size = size.clamp(32, 512);
    let image = texture::rasterise(&koru_view::map::svg(&map, turn, g.lang), size);
    Box::into_raw(Box::new(KoruImage(image.flipped())))
}

/// On which side of the screen something `east` and `north` metres from the player is,
/// the camera turned by `turn` degrees (as for the map): 0 ahead, then clockwise to 7
/// ahead on the left (the words are the state's `bearings`); −1 right by the player.
#[unsafe(no_mangle)]
pub extern "C" fn koru_view_bearing(east: f32, north: f32, turn: f32) -> i32 {
    koru_view::map::bearing(east, north, turn)
        .and_then(|b| koru_core::text::Bearing::ALL.iter().position(|x| *x == b))
        .map_or(-1, |i| i as i32)
}

/// The nearest place of each kind on the map of `radius` metres, to go there with one
/// press (the switch, the keyboard): JSON `[{"label", "east", "north"}]`, the label in
/// the game's language (« 🐾 Créature sauvage · 20 m au nord-est »), metres east and
/// north of the player (for `koru_director_head_for`). Free with `koru_string_free`.
///
/// # Safety
/// `game` comes from `koru_game_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_map_places(game: *const KoruGame, radius: f32) -> *mut c_char {
    let Some(g) = (unsafe { game.as_ref() }) else {
        return ptr::null_mut();
    };
    let map = koru_view::map::map_around(&g.game, radius);
    let places: Vec<_> = koru_view::map::places(&map, g.lang)
        .into_iter()
        .map(|p| serde_json::json!({ "label": p.label, "east": p.east, "north": p.north }))
        .collect();
    to_c(serde_json::Value::Array(places).to_string())
}

/// # Safety
/// `image` comes from `koru_view_image`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_image_size(image: *const KoruImage) -> u32 {
    unsafe { image.as_ref() }.map_or(0, |i| i.0.width)
}

/// Copies the pixels (`size × size × 4` bytes, RGBA).
///
/// # Safety
/// `image` comes from `koru_view_image`; `out` has room for every byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_image_copy(image: *const KoruImage, out: *mut u8) -> bool {
    match (unsafe { image.as_ref() }, out.is_null()) {
        (Some(i), false) => {
            unsafe { ptr::copy_nonoverlapping(i.0.rgba.as_ptr(), out, i.0.rgba.len()) };
            true
        }
        _ => false,
    }
}

/// # Safety
/// `image` comes from `koru_view_image` and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_image_free(image: *mut KoruImage) {
    if !image.is_null() {
        drop(unsafe { Box::from_raw(image) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn models_poses_and_images_cross_the_bridge() {
        unsafe {
            let meadow = CString::new("Meadow").unwrap();
            let m = koru_view_place(meadow.as_ptr());
            assert!(!m.is_null());
            let parts = koru_view_part_count(m);
            assert!(parts > 2);
            let (v, i) = (
                koru_view_part_vertex_count(m, 1),
                koru_view_part_index_count(m, 1),
            );
            let (mut p, mut n, mut c, mut idx) = (
                vec![0f32; v as usize * 3],
                vec![0f32; v as usize * 3],
                vec![0f32; v as usize * 4],
                vec![0u32; i as usize],
            );
            assert!(koru_view_part_copy(
                m,
                1,
                p.as_mut_ptr(),
                n.as_mut_ptr(),
                c.as_mut_ptr(),
                idx.as_mut_ptr()
            ));
            assert!(idx.iter().all(|k| *k < v));
            let mut env = [0f32; 27];
            assert!(koru_view_environment(m, env.as_mut_ptr()));
            assert_eq!(env[26], 50.0);
            koru_view_free(m);

            let koruval = CString::new("koruval").unwrap();
            let c = koru_view_creature(koruval.as_ptr(), 2);
            let mut info = [0f32; 6];
            assert!(koru_view_part_info(c, 0, info.as_mut_ptr()));
            assert!(!koru_view_environment(c, env.as_mut_ptr()));
            koru_view_free(c);
            assert!(koru_view_creature(CString::new("nobody").unwrap().as_ptr(), 0).is_null());

            let mut out = [0f32; 9];
            koru_view_pose(Anim::Flap as u32, 0.0, 1.0, 0.1, true, out.as_mut_ptr());
            assert_eq!(
                out,
                koru_view::anim::REST,
                "calm mode keeps decorations still"
            );

            let name = CString::new("portrait:nerion:1").unwrap();
            let img = koru_view_image(name.as_ptr(), 64);
            assert_eq!(koru_view_image_size(img), 64);
            let mut px = vec![0u8; 64 * 64 * 4];
            assert!(koru_view_image_copy(img, px.as_mut_ptr()));
            koru_view_image_free(img);
        }
    }

    #[test]
    fn the_little_map_crosses_the_bridge() {
        unsafe {
            let lang = CString::new("fr").unwrap();
            let game = crate::koru_game_new(7, ptr::null(), lang.as_ptr());
            let img = koru_game_map_image(game, 96, 45.0, 60.0);
            assert!(!img.is_null());
            assert_eq!(koru_view_image_size(img), 96);
            let mut px = vec![0u8; 96 * 96 * 4];
            assert!(koru_view_image_copy(img, px.as_mut_ptr()));
            // A round map: drawn in the middle.
            assert!(px[(48 * 96 + 48) * 4 + 3] > 200);
            koru_view_image_free(img);
            assert!(koru_game_map_image(ptr::null(), 96, 0.0, 60.0).is_null());
            // The places to go, for a button each.
            let places = koru_game_map_places(game, 160.0);
            let json = std::ffi::CStr::from_ptr(places)
                .to_str()
                .unwrap()
                .to_owned();
            crate::koru_string_free(places);
            let list: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
            assert!(list.len() >= 3, "{json}");
            assert!(
                list.iter()
                    .all(|p| p["label"].as_str().is_some_and(|l| l.contains(" m "))
                        && p["east"].is_number())
            );
            assert!(koru_game_map_places(ptr::null(), 160.0).is_null());
            // The buttons say where their thing stands; the state, the sides in words.
            let state = crate::koru_game_state(game);
            let json = std::ffi::CStr::from_ptr(state).to_str().unwrap().to_owned();
            crate::koru_string_free(state);
            let state: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(state["bearings"][6], "⬅️ à gauche");
            let actions = state["actions"].as_array().unwrap();
            assert!(
                actions
                    .iter()
                    .all(|a| a["has_spot"].is_boolean() && a["east"].is_number())
            );
            // A creature to meet stands somewhere; looking at the team does not.
            for a in actions {
                let meet = a["command"].get("Approach").is_some();
                if meet || a["command"].get("Pet").is_some() {
                    assert_eq!(a["has_spot"], meet, "{a}");
                }
            }
            // Something east: on the right with the camera looking north, ahead when it
            // looks east (−90°), behind when it looks west.
            assert_eq!(koru_view_bearing(10.0, 0.0, 0.0), 2);
            assert_eq!(koru_view_bearing(10.0, 0.0, -90.0), 0);
            assert_eq!(koru_view_bearing(10.0, 0.0, 90.0), 4);
            assert_eq!(koru_view_bearing(0.5, 0.0, 0.0), -1);
            crate::koru_game_free(game);
        }
    }
}
