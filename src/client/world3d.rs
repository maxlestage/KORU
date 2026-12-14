//! The open world in 3D, in the browser: WebGL 2 draws what the game's director
//! (`koru_view::director`, shared with the phone apps) decides: the land, the creatures, the
//! animals, the effects of attacks, the camera and the light. Tap the ground to walk, a
//! creature to meet it, an item to pick it up: the director turns the tap into commands
//! and the game plays them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use koru_core::{Command, Game};
use koru_view::anim::{Anim, REST, pose};
use koru_view::chunk::{chunk, valley};
use koru_view::director::{Director, Draw, style};
use koru_view::mesh::{V3, add, dot, normalize, sub};
use koru_view::model::Model;
use koru_view::stage::Effect;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, PointerEvent};

use super::gl::{GpuMesh, Mat4, Renderer, Style, mul, trs, view_projection};
use super::{on, request_frame, window};

struct GpuPart {
    name: &'static str,
    mesh: GpuMesh,
    /// A sphere around the mesh, to skip it when it is out of sight.
    centre: V3,
    radius: f32,
    pivot: V3,
    anim: Anim,
    phase: f32,
    amount: f32,
}

/// The centre and radius of a sphere around the points.
fn bounds(points: &[V3]) -> (V3, f32) {
    if points.is_empty() {
        return ([0.0; 3], 0.0);
    }
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let centre = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    let d = sub(hi, centre);
    (centre, dot(d, d).sqrt())
}

struct GpuModel {
    parts: Vec<GpuPart>,
    /// How far its parts reach from its origin (metres, before scaling), to skip it when
    /// it is out of sight.
    reach: f32,
}

fn upload(r: &Renderer, model: &Model) -> GpuModel {
    let parts: Vec<GpuPart> = model
        .parts
        .iter()
        .filter_map(|p| {
            let (centre, radius) = bounds(&p.mesh.positions);
            Some(GpuPart {
                name: p.name,
                centre,
                radius,
                mesh: r.upload_textured(&p.mesh, p.texture)?,
                pivot: p.pivot,
                anim: p.anim,
                phase: p.phase,
                amount: p.amount,
            })
        })
        .collect();
    let reach = parts
        .iter()
        .map(|p| dot(add(p.centre, p.pivot), add(p.centre, p.pivot)).sqrt() + p.radius)
        .fold(0.0f32, f32::max);
    GpuModel { parts, reach }
}

/// What the camera sees: a sphere is in sight when it is not wholly beyond one of the
/// sides of the picture.
struct Sight {
    eye: V3,
    f: V3,
    r: V3,
    u: V3,
    /// The slopes of the sides, and how much a radius widens them.
    tx: f32,
    ty: f32,
    kx: f32,
    ky: f32,
}

impl Sight {
    fn new(eye: V3, target: V3, fov: f32, aspect: f32) -> Sight {
        let f = normalize(sub(target, eye));
        let r = normalize(koru_view::mesh::cross(f, [0.0, 1.0, 0.0]));
        let u = koru_view::mesh::cross(r, f);
        let ty = (fov.to_radians() / 2.0).tan();
        let tx = ty * aspect;
        Sight {
            eye,
            f,
            r,
            u,
            tx,
            ty,
            kx: (1.0 + tx * tx).sqrt(),
            ky: (1.0 + ty * ty).sqrt(),
        }
    }

    fn sees(&self, centre: V3, radius: f32) -> bool {
        let v = sub(centre, self.eye);
        let z = dot(v, self.f);
        z > -radius
            && dot(v, self.r).abs() - z * self.tx <= radius * self.kx
            && dot(v, self.u).abs() - z * self.ty <= radius * self.ky
    }
}

/// Further than this (metres), the outlines of shapes are thinner than a pixel: not drawn.
const OUTLINE_FAR: f32 = 38.0;
/// Further than this, creatures (and, nearer, the little animals) are not drawn: the
/// fog has them.
const CREATURES_FAR: f32 = 85.0;
const ANIMALS_FAR: f32 = 50.0;
/// The sharpest the picture gets (pixels per point): sharper costs battery for little the
/// eye sees on a phone.
const MAX_SHARPNESS: f64 = 1.5;

struct Scene {
    r: Renderer,
    canvas: HtmlCanvasElement,
    /// The valley's landmarks, always there, and the chunks of land around the camera.
    world: GpuModel,
    chunks: HashMap<(i32, i32), GpuModel>,
    models: HashMap<String, Rc<GpuModel>>,
    director: Director,
    grass: Option<GpuMesh>,
    last: f64,
    on_tap: Rc<dyn Fn(Vec<Command>)>,
    down: Option<(f32, f32)>,
    /// Where the finger was at the last move of a drag, and whether it became a drag.
    drag: Option<(f32, f32, bool)>,
    /// The fingers on the world (id, x, y): two of them pinch the camera closer or
    /// further.
    fingers: Vec<(i32, f32, f32)>,
    frames: u32,
    /// The sharpness of the picture (pixels per point), lowered when the phone cannot
    /// keep up and raised again when it can; the average time of a frame (seconds), and
    /// when the sharpness last changed.
    sharpness: f64,
    frame_time: f32,
    /// When the next picture is due: 30 a second while something moves, 15 when the
    /// world only breathes, none when the world is out of sight. The battery lasts.
    next: f64,
    /// Until when a finger on the world keeps the pictures coming at full pace.
    awake: f64,
    /// When something last moved: a while after, the world only breathes, slowly.
    stirred: f64,
    /// Whether the world is on the screen (checked a few times a second).
    seen: bool,
    ticks: u32,
    tuned: f64,
}

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
    /// How much the little map is turned (degrees), so that the way the camera looks is
    /// up.
    static HEADING: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// How much the little map is turned (degrees): the way the camera looks is up.
pub fn heading() -> f32 {
    HEADING.with(std::cell::Cell::get)
}

/// Turns the little map with the camera, when it has turned by more than a degree.
fn turn_map(eye: V3, target: V3) {
    let (fx, fz) = (target[0] - eye[0], target[2] - eye[2]);
    if fx.hypot(fz) < 1e-3 {
        return;
    }
    let angle = -90.0 - (-fz).atan2(fx).to_degrees();
    let before = heading();
    let turned = (angle - before + 540.0).rem_euclid(360.0) - 180.0;
    if turned.abs() < 1.0 {
        return;
    }
    HEADING.with(|h| h.set(angle));
    let Some(doc) = window().document() else {
        return;
    };
    // Both maps, the little one and the big one when open.
    if let Ok(maps) = doc.query_selector_all(".gmap__turn") {
        for i in 0..maps.length() {
            if let Some(g) = maps
                .item(i)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            {
                let _ = g.set_attribute("transform", &format!("rotate({angle:.1})"));
            }
        }
    }
    // The cardinal points turn with the map, but stay upright.
    if let Ok(points) = doc.query_selector_all(".gmap__dir") {
        for i in 0..points.length() {
            let Some(p) = points
                .item(i)
                .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
            else {
                continue;
            };
            let at = |k: &str| p.get_attribute(k).unwrap_or_default();
            let _ = p.set_attribute(
                "transform",
                &format!(
                    "translate({} {}) rotate({:.1})",
                    at("data-x"),
                    at("data-y"),
                    -angle
                ),
            );
        }
    }
}

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now()) / 1000.0
}

/// A part's own motion at `time`: still in calm mode when it only decorates; for a
/// burst, every part at the burst's phase.
fn part_matrix(p: &GpuPart, time: f32, calm: bool, burst: Option<f32>) -> Mat4 {
    let q = match burst {
        Some(phase) => pose(p.anim, phase, p.amount, time),
        None if calm && p.anim.decorative() => REST,
        None => pose(p.anim, p.phase, p.amount, time),
    };
    trs(
        add(p.pivot, [q[0], q[1], q[2]]),
        [q[3], q[4], q[5]],
        [q[6], q[7], q[8]],
    )
}

impl Scene {
    fn model(&mut self, key: &str) -> Option<Rc<GpuModel>> {
        if let Some(m) = self.models.get(key) {
            return Some(m.clone());
        }
        let built = koru_view::director::model(key)?;
        let m = Rc::new(upload(&self.r, &built));
        self.models.insert(key.to_owned(), m.clone());
        Some(m)
    }

    fn draw(&mut self, d: &Draw, sight: &Sight) {
        let Some(m) = self.model(&d.key) else {
            return;
        };
        // Out of sight, or lost in the fog: not drawn; far away, no outline.
        let mut thin = false;
        if !d.far {
            let to = sub(d.at, sight.eye);
            let dist = dot(to, to).sqrt();
            let limit = if d.key.starts_with("life:") {
                ANIMALS_FAR
            } else {
                CREATURES_FAR
            };
            if dist > limit || !sight.sees(d.at, m.reach * d.scale + 0.5) {
                return;
            }
            thin = dist > OUTLINE_FAR;
        }
        let mut base = trs(d.at, d.euler, [d.scale; 3]);
        if let Some((anim, elapsed)) = d.effect {
            let q = pose(anim, 0.0, 1.0, elapsed);
            base = mul(
                &base,
                &trs([q[0], q[1], q[2]], [q[3], q[4], q[5]], [q[6], q[7], q[8]]),
            );
        }
        let calm = self.director.calm();
        if d.far {
            self.r.gl.depth_mask(false);
        }
        for p in &m.parts {
            let mut s = if d.far {
                Style::FAR
            } else {
                style(p.name, d.creature)
            };
            if thin {
                s.outline = 0.0;
            }
            self.r.draw_styled(
                &p.mesh,
                &mul(&base, &part_matrix(p, d.time, calm, d.burst)),
                s,
            );
        }
        if d.far {
            self.r.gl.depth_mask(true);
        }
    }

    /// A finger, the joystick or the game: pictures at full pace again, from now.
    fn wake(&mut self) {
        let t = now();
        self.awake = t + 1.5;
        self.stirred = t;
        self.next = t;
    }

    /// Whether a picture is due now (see `next`).
    fn due(&mut self) -> bool {
        let t = now();
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks.is_multiple_of(15) {
            let r = self.canvas.get_bounding_client_rect();
            let height = window()
                .inner_height()
                .ok()
                .and_then(|h| h.as_f64())
                .unwrap_or(800.0);
            self.seen = r.bottom() > 0.0 && r.top() < height && r.width() > 0.0;
        }
        if !self.seen || t + 0.004 < self.next {
            return false;
        }
        // 30 pictures a second while something moves, 15 just after, 10 once all is
        // still for a few seconds: the phone stays cool.
        let pace = if self.director.busy() || t < self.awake {
            self.stirred = t;
            1.0 / 30.0
        } else if t - self.stirred < 4.0 {
            1.0 / 15.0
        } else {
            1.0 / 10.0
        };
        self.next = (self.next + pace).max(t);
        true
    }

    fn frame(&mut self) {
        let t = now();
        let dt = ((t - self.last) as f32).clamp(0.0, 0.1);
        self.last = t;
        // The canvas at the size it is shown, sharp on phones but never more than the eye
        // needs; less sharp when a picture takes the phone long to draw, sharper again
        // when it is quick.
        let best = window().device_pixel_ratio().clamp(1.0, MAX_SHARPNESS);
        if t - self.tuned > 1.5 && self.frame_time > 0.012 && self.sharpness > 1.0 {
            self.sharpness = (self.sharpness - 0.25).max(1.0);
            self.tuned = t;
        } else if t - self.tuned > 12.0 && self.frame_time < 0.007 && self.sharpness < best {
            self.sharpness = (self.sharpness + 0.25).min(best);
            self.tuned = t;
        }
        let ratio = self.sharpness;
        let (cw, ch) = (self.canvas.client_width(), self.canvas.client_height());
        if cw == 0 || ch == 0 {
            return;
        }
        let (w, h) = (
            (f64::from(cw) * ratio) as u32,
            (f64::from(ch) * ratio) as u32,
        );
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        let aspect = w as f32 / h as f32;
        self.director.step(t, dt, aspect);
        let (eye, target, fov) = self.director.camera();
        turn_map(eye, target);
        let vp = view_projection(eye, target, fov, aspect);
        let env = *self.director.environment();
        self.r.begin(w as i32, h as i32, &env, &vp, eye);
        let calm = self.director.calm();
        let tf = (t % 100_000.0) as f32;
        self.r.wind(tf, if calm { 0.0 } else { 1.0 });
        self.r.focus(self.director.focus());
        let draws = self.director.draws();
        let sight = Sight::new(eye, target, fov, aspect);
        // The sky first, far behind everything.
        for d in draws.iter().filter(|d| d.far) {
            self.draw(d, &sight);
        }
        // The land comes and goes by chunks: a few at once while the land around is still
        // missing (at the start), then one every few frames, so that walking stays smooth.
        self.frames = self.frames.wrapping_add(1);
        let budget = if self.chunks.len() < 16 {
            3
        } else {
            usize::from(self.frames.is_multiple_of(4))
        };
        let work = self.director.chunk_work(budget);
        for c in &work.drop {
            self.chunks.remove(c);
        }
        for (i, j) in work.load {
            let m = upload(&self.r, &chunk(i, j));
            self.chunks.insert((i, j), m);
        }
        // The land: only what is near enough and not behind the camera; the grass far
        // away is left to the colour of the land.
        let identity = trs([0.0; 3], [0.0; 3], [1.0; 3]);
        let ahead = normalize(sub(target, eye));
        let reach = env.fog_end + 10.0;
        for p in self
            .world
            .parts
            .iter()
            .chain(self.chunks.values().flat_map(|m| m.parts.iter()))
        {
            // Where the part is in the world: a moving part's mesh is around its pivot.
            let to = sub(add(p.centre, p.pivot), eye);
            let far = dot(to, to).sqrt() - p.radius;
            if far > reach || (dot(to, ahead) < -p.radius - 4.0 && far > 4.0) {
                continue;
            }
            if p.name == "grass" && far > 55.0 {
                continue;
            }
            // The props in full up close, their lighter copy further.
            let near = far <= koru_view::chunk::PROPS_NEAR;
            if (p.name == "props" && !near) || (p.name == "props_far" && near) {
                continue;
            }
            if !sight.sees(add(p.centre, p.pivot), p.radius) {
                continue;
            }
            let mut s = style(p.name, false);
            if far > OUTLINE_FAR {
                s.outline = 0.0;
            }
            let m = mul(&identity, &part_matrix(p, tf, calm, None));
            self.r.draw_styled(&p.mesh, &m, s);
        }
        if let Some(mesh) = self.director.grass() {
            // An empty patch (light scenery) removes the thick grass.
            self.grass = if mesh.positions.is_empty() {
                None
            } else {
                self.r.upload(&mesh)
            };
        }
        if let Some(g) = &self.grass {
            self.r.draw_styled(g, &identity, Style::MATT);
        }
        for d in draws.iter().filter(|d| !d.far) {
            self.draw(d, &sight);
        }
    }
}

/// Starts the 3D world on `canvas`. `on_tap` plays the first command the game accepts.
/// False without WebGL 2: the page keeps its 2D scene.
pub fn start(canvas: HtmlCanvasElement, on_tap: impl Fn(Vec<Command>) + 'static) -> bool {
    let Some(r) = super::gl::Renderer::new(&canvas) else {
        return false;
    };
    let world = upload(&r, &valley());
    fetch_people();
    SCENE.with(|s| {
        *s.borrow_mut() = Some(Scene {
            r,
            canvas: canvas.clone(),
            world,
            chunks: HashMap::new(),
            models: HashMap::new(),
            director: Director::new(),
            grass: None,
            last: now(),
            on_tap: Rc::new(on_tap),
            down: None,
            drag: None,
            fingers: Vec::new(),
            frames: 0,
            sharpness: window().device_pixel_ratio().clamp(1.0, MAX_SHARPNESS),
            frame_time: 0.008,
            next: 0.0,
            awake: 0.0,
            stirred: now(),
            seen: true,
            ticks: 0,
            tuned: now(),
        })
    });
    on::<PointerEvent>(&canvas, "pointerdown", true, |e| {
        SCENE.with(|s| {
            if let Some(scene) = s.borrow_mut().as_mut() {
                let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
                scene.fingers.retain(|f| f.0 != e.pointer_id());
                scene.fingers.push((e.pointer_id(), x, y));
                scene.wake();
                if scene.fingers.len() == 1 {
                    scene.down = Some((x, y));
                    scene.drag = Some((x, y, false));
                } else {
                    // A second finger: a pinch, never a tap.
                    scene.down = None;
                    scene.drag = None;
                }
            }
        });
    });
    // A drag across the world turns the camera around the character; with a mouse, up
    // or down tilts it (on a touch screen, that scrolls the page). Two fingers pinch it
    // closer or further.
    on::<PointerEvent>(&canvas, "pointermove", true, |e| {
        SCENE.with(|s| {
            let mut scene = s.borrow_mut();
            let Some(scene) = scene.as_mut() else {
                return;
            };
            let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
            if scene.fingers.len() >= 2 {
                let apart = |f: &[(i32, f32, f32)]| (f[0].1 - f[1].1).hypot(f[0].2 - f[1].2);
                let before = apart(&scene.fingers);
                if let Some(f) = scene.fingers.iter_mut().find(|f| f.0 == e.pointer_id()) {
                    (f.1, f.2) = (x, y);
                }
                let after = apart(&scene.fingers);
                if before > 10.0 && after > 10.0 {
                    scene.director.zoom(before / after);
                }
                return;
            }
            if let (Some((lx, ly, _)), Some((x0, y0))) = (scene.drag, scene.down) {
                let moved = (x - x0).abs() + (y - y0).abs() >= 14.0;
                if moved {
                    scene.director.orbit((x - lx) * 0.45);
                    if e.pointer_type() == "mouse" {
                        scene.director.tilt((y - ly) * 0.25);
                    }
                }
                scene.drag = Some((x, y, moved));
            }
        });
    });
    for end in ["pointercancel", "pointerleave"] {
        on::<PointerEvent>(&canvas, end, true, |e| {
            SCENE.with(|s| {
                if let Some(scene) = s.borrow_mut().as_mut() {
                    scene.drag = None;
                    scene.fingers.retain(|f| f.0 != e.pointer_id());
                }
            });
        });
    }
    // A pinch on a trackpad (the wheel with Ctrl): closer or further. The plain wheel
    // still scrolls the page.
    on::<web_sys::WheelEvent>(&canvas, "wheel", false, |e| {
        if e.ctrl_key() {
            e.prevent_default();
            zoom((e.delta_y() as f32 * 0.01).exp());
        }
    });
    on::<PointerEvent>(&canvas, "pointerup", true, |e| {
        let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
        let pinching = SCENE.with(|s| {
            let mut scene = s.borrow_mut();
            let scene = scene.as_mut()?;
            let n = scene.fingers.len();
            scene.fingers.retain(|f| f.0 != e.pointer_id());
            Some(n > 1)
        });
        if pinching != Some(false) {
            return;
        }
        // The scene is released before the game plays: the game shows itself on it.
        let tapped = SCENE.with(|s| {
            let scene = s.borrow();
            let scene = scene.as_ref()?;
            let (dx, dy) = scene.down?;
            if (dx - x).abs() + (dy - y).abs() >= 14.0 {
                return None;
            }
            let (w, h) = (
                scene.canvas.client_width() as f32,
                scene.canvas.client_height() as f32,
            );
            Some((scene.director.tap(x, y, w, h)?, scene.on_tap.clone()))
        });
        if let Some((commands, play)) = tapped {
            play(commands);
        }
    });
    request_frame(|_| {
        SCENE.with(|s| {
            if let Some(scene) = s.borrow_mut().as_mut()
                && scene.due()
            {
                let start = now();
                scene.frame();
                scene.r.vignette();
                // How long the phone took to draw it.
                let work = (now() - start) as f32;
                scene.frame_time += (work - scene.frame_time) * 0.1;
            }
        });
        true
    });
    let _ = canvas
        .dyn_ref::<web_sys::HtmlElement>()
        .map(|c| c.class_list().add_1("is-live"));
    true
}

/// Shows the game as it is now, and plays the effects of the last tap.
pub fn show(game: &Game, effects: Vec<Effect>) {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.director.show(game, effects, now());
            scene.wake();
        }
    });
}

/// A step with the joystick or the arrow keys (`x`, `y` from −1 to 1, right and up on
/// the screen): the command it means, if any.
pub fn steer(x: f32, y: f32) -> Option<Command> {
    SCENE.with(|s| s.borrow().as_ref()?.director.steer(x, y))
}

/// The joystick or the arrow keys as held now (`(0, 0)` when let go): the character walks
/// every frame.
pub fn drive(x: f32, y: f32) {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            if (x, y) != (0.0, 0.0) {
                scene.wake();
            }
            scene.director.drive(x, y);
        }
    });
}

/// Walk on its own to a place `east`, `north` metres away (a touch on the little map).
pub fn head_for(east: f32, north: f32) {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.wake();
            scene.director.head_for(east, north);
        }
    });
}

/// Forget the place the little map pointed at.
pub fn stop_heading() {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.director.stop_heading();
        }
    });
}

/// The joystick that takes the character to the place of the little map (see
/// `Director::guide`).
pub fn guide() -> Option<[f32; 2]> {
    SCENE.with(|s| s.borrow_mut().as_mut()?.director.guide())
}

/// Where the character is going, from it (metres east and north).
pub fn goal() -> Option<[f32; 2]> {
    SCENE.with(|s| s.borrow().as_ref()?.director.goal())
}

/// When the joystick is let go: the step telling the game where the character stops.
pub fn settle() -> Option<Command> {
    SCENE.with(|s| s.borrow().as_ref()?.director.settle())
}

/// Turns the camera around the character by `degrees` (the buttons of the view).
pub fn turn(degrees: f32) {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.wake();
            scene.director.orbit(degrees);
        }
    });
}

/// Brings the camera closer (`factor` below 1) or further (above 1).
pub fn zoom(factor: f32) {
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.wake();
            scene.director.zoom(factor);
        }
    });
}

/// Whether the 3D world is running.
pub fn running() -> bool {
    SCENE.with(|s| s.borrow().is_some())
}

/// Fetches the characters' data (`people.bin`, too big for the bundle) and gives it to
/// koru-view: the player's character appears as soon as it has arrived.
fn fetch_people() {
    use wasm_bindgen::closure::Closure;
    if koru_view::people::ready() {
        return;
    }
    let url = format!("../../people/people.bin?v={}", koru_view::textures::VERSION);
    let got = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(|buffer: wasm_bindgen::JsValue| {
        koru_view::people::provide(&js_sys::Uint8Array::new(&buffer).to_vec());
    });
    let read =
        Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |response: wasm_bindgen::JsValue| {
            let response: web_sys::Response = response.unchecked_into();
            if let Ok(p) = response.array_buffer() {
                let _ = p.then(&got);
            }
        });
    let _ = window().fetch_with_str(&url).then(&read);
    // Kept for the life of the page: they answer once.
    read.forget();
}
