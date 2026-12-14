//! The open world through the C ABI, for the phone apps: the director (`koru_view::director`)
//! decides what is drawn, where, with which style, the camera, the light and what a tap
//! means; the engine draws and sends the taps back. The same director runs the browser.

use std::ffi::{CString, c_char};
use std::ptr;

use koru_view::director::{self, Director, Draw};

use crate::view::{KoruModel, boxed, environment_floats};
use crate::{KoruGame, from_c, to_c};

/// An opaque director, with the draws of its last step.
pub struct KoruDirector {
    director: Director,
    draws: Vec<Draw>,
    keys: Vec<CString>,
    /// The chunks of land to load and to drop after the last step.
    work: koru_view::director::ChunkWork,
}

/// A new director. Free it with [`koru_director_free`].
#[unsafe(no_mangle)]
pub extern "C" fn koru_director_new() -> *mut KoruDirector {
    Box::into_raw(Box::new(KoruDirector {
        director: Director::new(),
        draws: Vec::new(),
        keys: Vec::new(),
        work: Default::default(),
    }))
}

/// # Safety
/// `director` comes from [`koru_director_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_free(director: *mut KoruDirector) {
    if !director.is_null() {
        drop(unsafe { Box::from_raw(director) });
    }
}

/// Shows the game as it is now, with the effects of its last command, at `now` seconds.
///
/// # Safety
/// `director` and `game` come from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_show(
    director: *mut KoruDirector,
    game: *mut KoruGame,
    now: f64,
) {
    let (Some(d), Some(g)) = (unsafe { director.as_mut() }, unsafe { game.as_mut() }) else {
        return;
    };
    let effects = std::mem::take(&mut g.effects);
    d.director.show(&g.game, effects, now);
}

/// Moves everything on to `now` seconds, `dt` after the last step, for a screen of this
/// width / height; then lists what to draw.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_step(
    director: *mut KoruDirector,
    now: f64,
    dt: f32,
    aspect: f32,
) {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return;
    };
    d.director.step(now, dt, aspect);
    d.work = d.director.chunk_work(2);
    d.draws = d.director.draws();
    d.keys = d
        .draws
        .iter()
        .map(|x| CString::new(x.key.clone()).unwrap_or_default())
        .collect();
}

/// Writes 8 floats: the eye (xyz), the point looked at (xyz), the vertical field of view
/// and the distance of the far clipping plane (the player's scenery detail).
///
/// # Safety
/// `director` comes from this library; `out` has room for 8 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_camera(director: *const KoruDirector, out: *mut f32) {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return;
    };
    if out.is_null() {
        return;
    }
    let (eye, target, fov) = d.director.camera();
    let v = [
        eye[0],
        eye[1],
        eye[2],
        target[0],
        target[1],
        target[2],
        fov,
        d.director.far(),
    ];
    unsafe { ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
}

/// Writes 3 floats: the character the camera follows (its chest), whose props between
/// it and the camera open around the line of sight. False (nothing written) in battles.
///
/// # Safety
/// `director` comes from this library; `out` has room for 3 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_focus(director: *const KoruDirector, out: *mut f32) -> bool {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return false;
    };
    match d.director.focus() {
        Some(at) if !out.is_null() => {
            unsafe { ptr::copy_nonoverlapping(at.as_ptr(), out, 3) };
            true
        }
        _ => false,
    }
}

/// Writes the 27 floats of the light now (as `koru_view_environment`).
///
/// # Safety
/// `director` comes from this library; `out` has room for 27 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_environment(director: *const KoruDirector, out: *mut f32) {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return;
    };
    if out.is_null() {
        return;
    }
    let v = environment_floats(d.director.environment());
    unsafe { ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
}

/// Whether decorations stay still (the player's "reduce motion").
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_calm(director: *const KoruDirector) -> bool {
    unsafe { director.as_ref() }.is_some_and(|d| d.director.calm())
}

/// Whether something moves beyond the gentle life of the world (the character, an
/// effect, the camera): engines draw fewer pictures a second when not, to save battery.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_busy(director: *const KoruDirector) -> bool {
    unsafe { director.as_ref() }.is_some_and(|d| d.director.busy())
}

/// How many things to draw after the last step.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_draw_count(director: *const KoruDirector) -> u32 {
    unsafe { director.as_ref() }.map_or(0, |d| d.draws.len() as u32)
}

/// One thing to draw: writes 13 floats (position xyz, rotation xyz in degrees, scale, the
/// time of the parts' animations, the phase of a burst or −1, the animation of an effect
/// or 0, the time since the effect, 1 for a creature, 1 for the sky) and returns the key
/// of its model (for `koru_view_model`), owned by the director until its next step.
///
/// # Safety
/// `director` comes from this library; `out` has room for 13 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_draw(
    director: *const KoruDirector,
    index: u32,
    out: *mut f32,
) -> *const c_char {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return ptr::null();
    };
    let (Some(x), Some(key)) = (d.draws.get(index as usize), d.keys.get(index as usize)) else {
        return ptr::null();
    };
    if out.is_null() {
        return ptr::null();
    }
    let flag = |b: bool| if b { 1.0 } else { 0.0 };
    let (anim, since) = x.effect.map_or((0.0, 0.0), |(a, t)| (a as u32 as f32, t));
    let v = [
        x.at[0],
        x.at[1],
        x.at[2],
        x.euler[0],
        x.euler[1],
        x.euler[2],
        x.scale,
        x.time,
        x.burst.unwrap_or(-1.0),
        anim,
        since,
        flag(x.creature),
        flag(x.far),
    ];
    unsafe { ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
    key.as_ptr()
}

/// Thick grass around the player, when it must be built again; null keeps the last one.
/// Free with `koru_view_free`.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_grass(director: *mut KoruDirector) -> *mut KoruModel {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return ptr::null_mut();
    };
    boxed(d.director.grass().map(|mesh| koru_view::model::Model {
        parts: vec![koru_view::model::Part::fixed("grass", mesh)],
        environment: None,
    }))
}

/// What a tap at `(x, y)` (pixels from the top left) on a `width` × `height` screen means:
/// a JSON array of commands (each as a JSON string, as in the actions of the state), to
/// try in order with `koru_game_apply` until one is played. Null when it means nothing.
/// Free with `koru_string_free`.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_tap(
    director: *const KoruDirector,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> *mut c_char {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return ptr::null_mut();
    };
    match d.director.tap(x, y, width, height) {
        Some(commands) => {
            let list: Vec<String> = commands
                .iter()
                .filter_map(|c| serde_json::to_string(c).ok())
                .collect();
            to_c(serde_json::to_string(&list).unwrap_or_default())
        }
        None => ptr::null_mut(),
    }
}

/// Turns the camera around the character by `degrees` (a drag across the world).
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_orbit(director: *mut KoruDirector, degrees: f32) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.orbit(degrees);
    }
}

/// Tilts the camera by `degrees` (a drag up or down the world): more looks down from
/// higher.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_tilt(director: *mut KoruDirector, degrees: f32) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.tilt(degrees);
    }
}

/// Brings the camera closer (`factor` below 1) or further (above 1): a pinch, the wheel,
/// the buttons of the view.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_zoom(director: *mut KoruDirector, factor: f32) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.zoom(factor);
    }
}

/// A step with the joystick: `(x, y)` from −1 to 1, right and up on the screen. The
/// command (JSON) to play, or null when the stick is barely pushed or in a battle. Free
/// with `koru_string_free`.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_steer(
    director: *const KoruDirector,
    x: f32,
    y: f32,
) -> *mut c_char {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return ptr::null_mut();
    };
    d.director
        .steer(x, y)
        .and_then(|c| serde_json::to_string(&c).ok())
        .map_or(ptr::null_mut(), to_c)
}

/// The joystick as it is held now: `(x, y)` from −1 to 1, right and up; `(0, 0)` when
/// let go. Sent whenever it changes: the character then walks every frame, and
/// `koru_director_steer` (a few times a second) tells the game where it is.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_drive(director: *mut KoruDirector, x: f32, y: f32) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.drive(x, y);
    }
}

/// When the joystick is let go: the command (JSON) that tells the game where the
/// character stops, or null. Free with `koru_string_free`.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_settle(director: *const KoruDirector) -> *mut c_char {
    let Some(d) = (unsafe { director.as_ref() }) else {
        return ptr::null_mut();
    };
    d.director
        .settle()
        .and_then(|c| serde_json::to_string(&c).ok())
        .map_or(ptr::null_mut(), to_c)
}

/// A touch on the map, `u`, `v` from −1 to 1 across it (right and down), the map of
/// `radius` metres (60 for the little map, 160 for the big one) turned by `turn`
/// degrees: the character walks there on its own. Out of the round map, nothing.
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_head_for_map(
    director: *mut KoruDirector,
    u: f32,
    v: f32,
    turn: f32,
    radius: f32,
) -> bool {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return false;
    };
    if u.hypot(v) > 1.0 {
        return false;
    }
    let [east, north] = koru_view::map::from_map(u, v, turn, radius);
    d.director.head_for(east, north);
    true
}

/// Walks on its own to the place `east`, `north` metres from the character (a place of
/// `koru_game_map_places`).
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_head_for(
    director: *mut KoruDirector,
    east: f32,
    north: f32,
) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.head_for(east, north);
    }
}

/// Forgets the place the little map pointed at (the joystick takes over).
///
/// # Safety
/// `director` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_stop_heading(director: *mut KoruDirector) {
    if let Some(d) = unsafe { director.as_mut() } {
        d.director.stop_heading();
    }
}

/// The joystick that takes the character to the place of the little map, in `out[2]`
/// (x, y as for `koru_director_drive`; 0, 0 once there: settle). False when it goes
/// nowhere.
///
/// # Safety
/// `director` comes from this library; `out` points to 2 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_guide(director: *mut KoruDirector, out: *mut f32) -> bool {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return false;
    };
    let Some([x, y]) = d.director.guide() else {
        return false;
    };
    if !out.is_null() {
        unsafe { std::slice::from_raw_parts_mut(out, 2) }.copy_from_slice(&[x, y]);
    }
    true
}

/// A model by its key (from `koru_director_draw`). Null if unknown. Free with
/// `koru_view_free`.
///
/// # Safety
/// `key` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_model(key: *const c_char) -> *mut KoruModel {
    boxed(unsafe { from_c(key) }.and_then(director::model))
}

/// The whole valley with its land, in one model (for pictures; engines stream chunks).
/// Free with `koru_view_free`.
#[unsafe(no_mangle)]
pub extern "C" fn koru_view_open_world() -> *mut KoruModel {
    boxed(Some(koru_view::open::open_world()))
}

/// The valley's landmarks, always there: the props of the places, the stream, the
/// signposts and lanterns. Free with `koru_view_free`.
#[unsafe(no_mangle)]
pub extern "C" fn koru_view_valley() -> *mut KoruModel {
    boxed(Some(koru_view::chunk::valley()))
}

/// A chunk of land (32 m), the same every time. Free with `koru_view_free`.
#[unsafe(no_mangle)]
pub extern "C" fn koru_view_chunk(x: i32, z: i32) -> *mut KoruModel {
    boxed(Some(koru_view::chunk::chunk(x, z)))
}

/// The next chunk of land to load after the last step: writes its two numbers and returns
/// true, or false when there is none.
///
/// # Safety
/// `director` comes from this library; `out` has room for 2 integers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_chunk_load(
    director: *mut KoruDirector,
    out: *mut i32,
) -> bool {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return false;
    };
    if out.is_null() || d.work.load.is_empty() {
        return false;
    }
    let (x, z) = d.work.load.remove(0);
    unsafe { ptr::copy_nonoverlapping([x, z].as_ptr(), out, 2) };
    true
}

/// The next chunk of land to drop after the last step, as `koru_director_chunk_load`.
///
/// # Safety
/// `director` comes from this library; `out` has room for 2 integers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_director_chunk_drop(
    director: *mut KoruDirector,
    out: *mut i32,
) -> bool {
    let Some(d) = (unsafe { director.as_mut() }) else {
        return false;
    };
    if out.is_null() {
        return false;
    }
    let Some((x, z)) = d.work.drop.pop() else {
        return false;
    };
    unsafe { ptr::copy_nonoverlapping([x, z].as_ptr(), out, 2) };
    true
}

/// How a part is drawn: writes 5 floats (gloss, fog, outline width in metres, the
/// distance under which it fades near the camera, the pattern: 1 land, 2 water).
/// `creature` for creatures and animals.
///
/// # Safety
/// `model` comes from this library; `out` has room for 5 floats.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_style(
    model: *const KoruModel,
    part: u32,
    creature: bool,
    out: *mut f32,
) -> bool {
    let Some(p) = (unsafe { model.as_ref() }).and_then(|m| m.0.parts.get(part as usize)) else {
        return false;
    };
    if out.is_null() {
        return false;
    }
    let v = director::style(p.name, creature).floats();
    unsafe { ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) };
    true
}

/// When a part is drawn: 0 always, 1 only up close (the props in full), 2 only far away
/// (their lighter copy, without an outline).
///
/// # Safety
/// `model` comes from this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_view_part_lod(model: *const KoruModel, part: u32) -> u8 {
    (unsafe { model.as_ref() })
        .and_then(|m| m.0.parts.get(part as usize))
        .map_or(0, |p| director::lod(p.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, CString};

    #[test]
    fn the_open_world_crosses_the_bridge() {
        unsafe {
            let lang = CString::new("fr").unwrap();
            let game = crate::koru_game_new(9, ptr::null(), lang.as_ptr());
            let d = koru_director_new();
            koru_director_show(d, game, 0.0);
            let mut now = 0.0;
            for _ in 0..20 {
                now += 0.1;
                koru_director_step(d, now, 0.1, 0.6);
            }
            let mut cam = [0f32; 8];
            koru_director_camera(d, cam.as_mut_ptr());
            assert!(cam[6] >= 50.0 && cam[7] > 60.0);
            let mut focus = [0f32; 3];
            assert!(koru_director_focus(d, focus.as_mut_ptr()));
            assert!(focus[1] > 0.0);
            let mut env = [0f32; 27];
            koru_director_environment(d, env.as_mut_ptr());
            assert!(env[10] > env[9]);
            let n = koru_director_draw_count(d);
            assert!(n > 4);
            let mut out = [0f32; 13];
            for i in 0..n {
                let key = koru_director_draw(d, i, out.as_mut_ptr());
                let key = CStr::from_ptr(key);
                let m = koru_view_model(key.as_ptr());
                assert!(!m.is_null(), "{key:?}");
                let mut style = [0f32; 5];
                assert!(koru_view_part_style(
                    m,
                    0,
                    out[11] > 0.5,
                    style.as_mut_ptr()
                ));
                crate::view::koru_view_free(m);
            }
            let grass = koru_director_grass(d);
            assert!(!grass.is_null());
            crate::view::koru_view_free(grass);
            assert!(koru_director_grass(d).is_null());
            let tap = koru_director_tap(d, 195.0, 560.0, 390.0, 640.0);
            assert!(!tap.is_null());
            let list: Vec<String> =
                serde_json::from_str(CStr::from_ptr(tap).to_str().unwrap()).unwrap();
            let played =
                crate::koru_game_apply(game, CString::new(list[0].clone()).unwrap().as_ptr());
            assert!(
                CStr::from_ptr(played)
                    .to_str()
                    .unwrap()
                    .contains("\"ok\":true")
            );
            crate::koru_string_free(played);
            crate::koru_string_free(tap);
            let step = koru_director_steer(d, 0.0, 1.0);
            assert!(CStr::from_ptr(step).to_str().unwrap().contains("walk"));
            crate::koru_string_free(step);
            assert!(koru_director_steer(d, 0.0, 0.0).is_null());
            // A touch on the little map: a way to go, until the joystick takes over.
            let mut guide = [0f32; 2];
            assert!(!koru_director_head_for_map(d, 0.9, 0.9, 0.0, 60.0));
            assert!(koru_director_head_for_map(d, 0.0, -0.5, 0.0, 160.0));
            assert!(koru_director_guide(d, guide.as_mut_ptr()));
            assert!(guide[0].hypot(guide[1]) > 0.9, "{guide:?}");
            koru_director_stop_heading(d);
            assert!(!koru_director_guide(d, guide.as_mut_ptr()));
            koru_director_head_for(d, -20.0, 0.0);
            assert!(koru_director_guide(d, guide.as_mut_ptr()));
            koru_director_stop_heading(d);
            koru_director_show(d, game, now);
            let valley = koru_view_valley();
            assert!(crate::view::koru_view_part_count(valley) > 10);
            crate::view::koru_view_free(valley);
            let mut cell = [0i32; 2];
            assert!(koru_director_chunk_load(d, cell.as_mut_ptr()));
            let chunk = koru_view_chunk(cell[0], cell[1]);
            assert!(crate::view::koru_view_part_count(chunk) >= 1);
            crate::view::koru_view_free(chunk);
            koru_director_free(d);
            crate::koru_game_free(game);
        }
    }
}
