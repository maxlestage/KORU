//! The open world in 3D, in the browser: the same models, animations, staging and effects
//! as the game (koru-view), drawn with WebGL 2. Tap the ground to walk, a creature to
//! meet it, an item to pick it up; the attacks of battles fly from one creature to the
//! other. Everything the player does goes through the game's commands.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use koru_core::{Command, Game};
use koru_view::anim::{Anim, REST, pose};
use koru_view::mesh::{V3, add, cross, dot, mix, normalize, sub};
use koru_view::model::{Environment, Model};
use koru_view::open::{
    OpenStage, decimetres, environment, ground_height, item_model, open_stage, open_world,
};
use koru_view::stage::{Effect, Target};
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
}

fn upload(r: &Renderer, model: &Model) -> GpuModel {
    GpuModel {
        parts: model
            .parts
            .iter()
            .filter_map(|p| {
                let (centre, radius) = bounds(&p.mesh.positions);
                Some(GpuPart {
                    name: p.name,
                    centre,
                    radius,
                    mesh: r.upload(&p.mesh)?,
                    pivot: p.pivot,
                    anim: p.anim,
                    phase: p.phase,
                    amount: p.amount,
                })
            })
            .collect(),
    }
}

/// A creature on screen: where it is drawn, where it goes.
struct Actor {
    model: String,
    at: V3,
    yaw: f32,
    effect: Option<(Anim, f64)>,
    resting: bool,
}

impl Actor {
    fn new(model: String, at: V3) -> Actor {
        Actor {
            model,
            at,
            yaw: 0.0,
            effect: None,
            resting: false,
        }
    }

    /// Walks towards `to` at `speed` metres per second, facing the way.
    fn walk(&mut self, to: V3, speed: f32, dt: f32) {
        let d = sub([to[0], 0.0, to[2]], [self.at[0], 0.0, self.at[2]]);
        let len = dot(d, d).sqrt();
        if len > 0.05 {
            let step = (speed * dt).min(len);
            self.at = add(self.at, [d[0] / len * step, 0.0, d[2] / len * step]);
            self.face(d);
        }
        self.at[1] = ground_height(self.at[0], self.at[2]);
    }

    /// Turns to look along `d` (the front of a creature is −Z).
    fn face(&mut self, d: V3) {
        if d[0].abs() + d[2].abs() > 1e-3 {
            let target = (-d[0]).atan2(-d[2]).to_degrees();
            let mut delta = (target - self.yaw + 540.0).rem_euclid(360.0) - 180.0;
            delta = delta.clamp(-12.0, 12.0);
            self.yaw += delta;
        }
    }
}

/// A projectile flying from one creature to another.
struct Flying {
    model: String,
    from: V3,
    to: V3,
    start: f64,
    duration: f32,
    spread: f32,
}

/// Particles bursting around a creature.
struct Burst {
    model: String,
    at: V3,
    start: f64,
    phase: f32,
}

struct Scene {
    r: Renderer,
    canvas: HtmlCanvasElement,
    world: GpuModel,
    models: HashMap<String, Rc<GpuModel>>,
    stage: Option<OpenStage>,
    env: Environment,
    team: Vec<Actor>,
    wilds: HashMap<u32, Actor>,
    foe: Option<Actor>,
    camera: (V3, V3),
    pending: Vec<(f64, Effect)>,
    flying: Vec<Flying>,
    bursts: Vec<Burst>,
    calm: bool,
    last: f64,
    on_tap: Rc<dyn Fn(Vec<Command>)>,
    down: Option<(f32, f32)>,
    /// The sky of each region: dome, sun, clouds.
    skies: HashMap<koru_core::PlaceId, (GpuMesh, GpuMesh, GpuMesh)>,
    /// Thick grass around the player, where it was built around, and for which battle.
    grass: Option<(GpuMesh, [f32; 2], Option<u32>)>,
    /// The animals of the land, and their models once built.
    life: Vec<koru_view::life::Critter>,
    beasts: HashMap<koru_view::life::Kind, GpuModel>,
}

/// How each part is drawn, by its name.
fn style(name: &str, creature: bool) -> Style {
    let style = |gloss, fog, outline, near| Style {
        gloss,
        fog,
        outline,
        near,
        detail: 0.0,
    };
    if creature {
        return if name == "shadow" {
            style(0.0, 1.0, 0.0, 0.0)
        } else {
            style(1.0, 1.0, 0.022, 0.0)
        };
    }
    match name {
        "grass" => Style::MATT,
        "land" => Style {
            detail: 1.0,
            ..Style::MATT
        },
        "props" => style(0.0, 1.0, 0.03, 5.0),
        "far" => style(0.0, 0.45, 0.0, 0.0),
        "water" => Style {
            detail: 2.0,
            ..style(0.9, 1.0, 0.0, 0.0)
        },
        "fire" | "crystal" | "item" => style(0.6, 1.0, 0.012, 0.0),
        "fern" | "cloud" => style(0.0, 1.0, 0.02, 0.0),
        _ => Style::MATT,
    }
}

thread_local! {
    static SCENE: RefCell<Option<Scene>> = const { RefCell::new(None) };
}

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now()) / 1000.0
}

impl Scene {
    fn model(&mut self, name: &str) -> Option<Rc<GpuModel>> {
        if let Some(m) = self.models.get(name) {
            return Some(m.clone());
        }
        let built = if let Some(rest) = name.strip_prefix("creature:") {
            let (key, stage) = rest.split_once(':')?;
            koru_view::species(key)
                .map(|s| koru_view::model::creature(s, stage.parse().unwrap_or(0)))
        } else if let Some(item) = name.strip_prefix("item:") {
            serde_json::from_value(serde_json::Value::String(item.to_owned()))
                .ok()
                .map(item_model)
        } else {
            koru_view::model::particle(name)
        }?;
        let m = Rc::new(upload(&self.r, &built));
        self.models.insert(name.to_owned(), m.clone());
        Some(m)
    }

    /// Where a target of an effect stands, at the height of its body.
    fn spot(&self, target: Target) -> Option<V3> {
        let a = match target {
            Target::Wild => self.foe.as_ref()?,
            Target::Ally | Target::Team => self.team.first()?,
        };
        Some(add(a.at, [0.0, 0.55, 0.0]))
    }

    fn show(&mut self, stage: OpenStage, effects: Vec<Effect>) {
        let t = now();
        // The team: the same creatures, in the same order.
        let models: Vec<String> = stage
            .team
            .iter()
            .map(|w| format!("creature:{}:{}", w.species, w.stage))
            .collect();
        if self.team.len() != models.len()
            || self.team.iter().zip(&models).any(|(a, m)| a.model != *m)
        {
            let start = self.team.first().map_or(stage.player, |a| a.at);
            self.team = models
                .into_iter()
                .enumerate()
                .map(|(i, m)| Actor::new(m, add(start, [0.0, 0.0, -(i as f32) * 1.1])))
                .collect();
        }
        // The roaming creatures.
        self.wilds
            .retain(|id, _| stage.wilds.iter().any(|w| w.id == *id));
        for w in &stage.wilds {
            self.wilds
                .entry(w.id)
                .or_insert_with(|| Actor::new(format!("creature:{}:{}", w.species, w.stage), w.at));
        }
        // The creature of the battle.
        match &stage.battle {
            Some(b) => {
                let model = format!("creature:{}:{}", b.wild.species, b.wild.stage);
                if self.foe.as_ref().is_none_or(|f| f.model != model) {
                    self.foe = Some(Actor::new(model, b.wild.at));
                }
                if let Some(f) = &mut self.foe {
                    f.resting = b.resting;
                }
            }
            None => self.foe = None,
        }
        self.stage = Some(stage);
        for e in effects {
            self.pending.push((t + f64::from(e.delay), e));
        }
    }

    fn fire(&mut self, e: Effect, t: f64) {
        if let Some(anim) = e.anim.map(Anim::from_u32) {
            match e.target {
                Target::Wild => {
                    if let Some(f) = &mut self.foe {
                        f.effect = Some((anim, t));
                    }
                }
                Target::Ally => {
                    if let Some(a) = self.team.first_mut() {
                        a.effect = Some((anim, t));
                    }
                }
                Target::Team => {
                    for a in &mut self.team {
                        a.effect = Some((anim, t));
                    }
                }
            }
        }
        if let (Some(kind), Some(source)) = (e.projectile, e.source)
            && let (Some(from), Some(to)) = (self.spot(source), self.spot(e.target))
        {
            for i in 0..e.count {
                self.flying.push(Flying {
                    model: kind.to_owned(),
                    from,
                    to,
                    start: t + f64::from(i) * 0.07,
                    duration: e.duration,
                    spread: (i as f32 - e.count as f32 / 2.0) * 0.12,
                });
            }
        }
        if let (Some(name), Some(at)) = (e.particles, self.spot(e.target)) {
            for i in 0..e.count {
                let angle = i as f32 * 2.4;
                self.bursts.push(Burst {
                    model: name.to_owned(),
                    at: add(
                        at,
                        [angle.cos() * 0.3, (i % 3) as f32 * 0.08, angle.sin() * 0.3],
                    ),
                    start: t + f64::from(i) * 0.05,
                    phase: i as f32 * 0.17,
                });
            }
        }
    }

    fn step(&mut self, t: f64, dt: f32) {
        let mut due = Vec::new();
        self.pending.retain(|(at, e)| {
            if *at <= t {
                due.push(e.clone());
                false
            } else {
                true
            }
        });
        for e in due {
            self.fire(e, t);
        }
        let Some(stage) = self.stage.clone() else {
            return;
        };
        // The light of the region.
        let target = environment(stage.place);
        let k = (dt * 1.5).min(1.0);
        let blend = |a: [f32; 4], b: [f32; 4]| mix(a, b, k);
        self.env.sky_horizon = blend(self.env.sky_horizon, target.sky_horizon);
        self.env.sky_top = blend(self.env.sky_top, target.sky_top);
        self.env.fog = blend(self.env.fog, target.fog);
        self.env.sun = blend(self.env.sun, target.sun);
        self.env.ambient = blend(self.env.ambient, target.ambient);
        self.env.sun_direction = normalize(
            mix(
                [
                    self.env.sun_direction[0],
                    self.env.sun_direction[1],
                    self.env.sun_direction[2],
                    0.0,
                ],
                [
                    target.sun_direction[0],
                    target.sun_direction[1],
                    target.sun_direction[2],
                    0.0,
                ],
                k,
            )[..3]
                .try_into()
                .unwrap_or(target.sun_direction),
        );
        self.env.fog_start += (target.fog_start - self.env.fog_start) * k;
        self.env.fog_end += (target.fog_end - self.env.fog_end) * k;

        // The team: the first one goes where the game says, the others follow.
        let lead_target = stage.battle.as_ref().map_or(stage.player, |b| b.ally);
        for i in 0..self.team.len() {
            if i == 0 {
                // Quicker from far away: the battle starts without waiting.
                let d = sub(lead_target, self.team[0].at);
                let far = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                self.team[0].walk(lead_target, 4.5f32.max(far * 2.5), dt);
            } else {
                let ahead = self.team[i - 1].at;
                let d = sub(ahead, self.team[i].at);
                let len = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                if len > 1.1 {
                    let to = sub(ahead, [d[0] / len * 1.1, 0.0, d[2] / len * 1.1]);
                    self.team[i].walk(to, 5.0, dt);
                } else {
                    self.team[i].at[1] = ground_height(self.team[i].at[0], self.team[i].at[2]);
                }
            }
        }
        // The wild creature of a battle faces the ally, the ally faces it.
        if let (Some(b), Some(foe)) = (&stage.battle, &mut self.foe) {
            foe.walk(b.wild.at, 3.0, dt);
            if let Some(ally) = self.team.first() {
                foe.face(sub(ally.at, foe.at));
            }
        }
        if let (Some(foe), Some(ally)) = (self.foe.as_ref().map(|f| f.at), self.team.first_mut())
            && dot(sub(ally.at, lead_target), sub(ally.at, lead_target)) < 0.05
        {
            ally.face(sub(foe, ally.at));
        }
        // Roaming creatures wander around where they live.
        for w in &stage.wilds {
            if let Some(a) = self.wilds.get_mut(&w.id) {
                let angle = t as f32 * 0.35 + w.id as f32 * 1.7;
                let to = add(w.at, [angle.cos() * 1.4, 0.0, angle.sin() * 1.4]);
                a.walk(to, 0.9, dt);
            }
        }
        // The camera: behind the player, or framing the battle.
        let (eye, look) = match &stage.battle {
            Some(b) => (b.camera, b.target),
            None => {
                let p = self.team.first().map_or(stage.player, |a| a.at);
                koru_view::open::follow_camera(p)
            }
        };
        let kc = (dt * 2.5).min(1.0);
        self.camera.0 = add(
            self.camera.0,
            [
                (eye[0] - self.camera.0[0]) * kc,
                (eye[1] - self.camera.0[1]) * kc,
                (eye[2] - self.camera.0[2]) * kc,
            ],
        );
        self.camera.1 = add(
            self.camera.1,
            [
                (look[0] - self.camera.1[0]) * kc,
                (look[1] - self.camera.1[1]) * kc,
                (look[2] - self.camera.1[2]) * kc,
            ],
        );
        self.flying
            .retain(|f| t < f.start + f64::from(f.duration) + 0.05);
        self.bursts.retain(|b| t < b.start + 1.3);
    }

    fn part_matrix(&self, p: &GpuPart, t: f32) -> Mat4 {
        let q = if self.calm && p.anim.decorative() {
            REST
        } else {
            pose(p.anim, p.phase, p.amount, t)
        };
        trs(
            add(p.pivot, [q[0], q[1], q[2]]),
            [q[3], q[4], q[5]],
            [q[6], q[7], q[8]],
        )
    }

    fn draw_model(&self, m: &GpuModel, base: &Mat4, t: f32) {
        self.draw_model_as(m, base, t, false);
    }

    fn draw_model_as(&self, m: &GpuModel, base: &Mat4, t: f32, creature: bool) {
        for p in &m.parts {
            self.r.draw_styled(
                &p.mesh,
                &mul(base, &self.part_matrix(p, t)),
                style(p.name, creature),
            );
        }
    }

    /// Thick grass around the camera's focus, built again when it has moved a few metres.
    fn draw_grass(&mut self, identity: &Mat4) {
        let at = [self.camera.1[0], self.camera.1[2] - 2.0];
        let battle = self.stage.as_ref().and_then(|s| s.battle.as_ref());
        let fight = battle.map(|b| b.wild.id);
        let moved = self.grass.as_ref().is_none_or(|(_, c, f)| {
            *f != fight || (c[0] - at[0]).powi(2) + (c[1] - at[1]).powi(2) > 16.0
        });
        if moved {
            let clear: Vec<[f32; 2]> = battle
                .map(|b| vec![[b.wild.at[0], b.wild.at[2]], [b.ally[0], b.ally[2]]])
                .unwrap_or_default();
            let mesh = koru_view::open::grass_around(at[0], at[1], 15.0, &clear);
            if let Some(g) = self.r.upload(&mesh) {
                self.grass = Some((g, at, fight));
            }
        }
        if let Some((g, _, _)) = &self.grass {
            self.r.draw_styled(g, identity, Style::MATT);
        }
    }

    /// The animals near the camera, where they are now. In calm mode they stay still.
    fn draw_life(&mut self, t: f64) {
        let time = if self.calm {
            0.0
        } else {
            (t % 100_000.0) as f32
        };
        let player = self
            .team
            .first()
            .map(|a| [a.at[0], a.at[2]])
            .unwrap_or([0.0, 0.0]);
        let (eye, ahead) = (self.camera.0, normalize(sub(self.camera.1, self.camera.0)));
        let mut seen = Vec::new();
        for c in &self.life {
            // A first cut on the home, then the exact spot.
            let home = sub([c.home[0], eye[1], c.home[1]], eye);
            if dot(home, home).sqrt() > 80.0 + c.range {
                continue;
            }
            let s = koru_view::life::spot(c, time, player);
            let to = sub(s.at, eye);
            let d = dot(to, to).sqrt();
            if s.hidden || d > 70.0 || (dot(to, ahead) < 0.0 && d > 3.0) {
                continue;
            }
            seen.push((c.kind, s));
        }
        for (kind, s) in seen {
            if !self.beasts.contains_key(&kind) {
                let m = upload(&self.r, &koru_view::life::model(kind));
                self.beasts.insert(kind, m);
            }
            let Some(m) = self.beasts.get(&kind) else {
                continue;
            };
            let size = kind.size();
            let base = trs(s.at, [s.tilt, s.yaw, 0.0], [size; 3]);
            self.draw_model_as(m, &base, time, true);
        }
    }

    /// The sky of the region, far behind everything, around the camera.
    fn draw_sky(&mut self, place: koru_core::PlaceId) {
        if !self.skies.contains_key(&place) {
            let sky = koru_view::open::sky(place);
            if let (Some(d), Some(s), Some(c)) = (
                self.r.upload(&sky.dome),
                self.r.upload(&sky.sun),
                self.r.upload(&sky.clouds),
            ) {
                self.skies.insert(place, (d, s, c));
            }
        }
        let Some((dome, sun, clouds)) = self.skies.get(&place) else {
            return;
        };
        let eye = self.camera.0;
        self.r.draw_far(dome, &trs(eye, [0.0; 3], [190.0; 3]));
        let d = self.env.sun_direction;
        let l = normalize([-d[0], -d[1], -d[2]]);
        let l = if l[1] < 0.15 {
            normalize([l[0], 0.35, l[2]])
        } else {
            l
        };
        let pitch = -l[1].asin().to_degrees();
        let yaw = l[0].atan2(l[2]).to_degrees();
        let at = add(eye, [l[0] * 170.0, l[1] * 170.0, l[2] * 170.0]);
        self.r.draw_far(sun, &trs(at, [pitch, yaw, 0.0], [9.0; 3]));
        self.r.draw_far(
            clouds,
            &trs(
                [eye[0], 0.0, eye[2]],
                [0.0, self.last as f32 * 0.4, 0.0],
                [1.0; 3],
            ),
        );
    }

    fn draw_actor(
        &mut self,
        actor_model: &str,
        at: V3,
        yaw: f32,
        roll: f32,
        effect: Option<(Anim, f64)>,
        t: f64,
    ) {
        let Some(m) = self.model(actor_model) else {
            return;
        };
        let mut base = trs(at, [0.0, yaw, roll], [1.0; 3]);
        if let Some((anim, start)) = effect {
            let q = pose(anim, 0.0, 1.0, (t - start) as f32);
            base = mul(
                &base,
                &trs([q[0], q[1], q[2]], [q[3], q[4], q[5]], [q[6], q[7], q[8]]),
            );
        }
        self.draw_model_as(&m, &base, t as f32, true);
    }

    fn frame(&mut self) {
        let t = now();
        let dt = ((t - self.last) as f32).clamp(0.0, 0.1);
        self.last = t;
        self.step(t, dt);
        // The canvas at the size it is shown, sharp on phones.
        let ratio = window().device_pixel_ratio().min(2.0);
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
        let fov = koru_view::open::field_of_view(aspect);
        let vp = view_projection(self.camera.0, self.camera.1, fov, aspect);
        self.r
            .begin(w as i32, h as i32, &self.env, &vp, self.camera.0);
        let identity = trs([0.0; 3], [0.0; 3], [1.0; 3]);
        let tf = t as f32;
        if let Some(place) = self.stage.as_ref().map(|s| s.place) {
            self.draw_sky(place);
        }
        self.r.wind(tf, if self.calm { 0.0 } else { 1.0 });
        // Only what is near enough and not behind the camera.
        let (eye, ahead) = (self.camera.0, normalize(sub(self.camera.1, self.camera.0)));
        let reach = self.env.fog_end + 10.0;
        for p in &self.world.parts {
            let to = sub(p.centre, eye);
            let far = dot(to, to).sqrt() - p.radius;
            if far > reach || (dot(to, ahead) < -p.radius - 4.0 && far > 4.0) {
                continue;
            }
            let m = mul(&identity, &self.part_matrix(p, tf));
            self.r.draw_styled(&p.mesh, &m, style(p.name, false));
        }
        self.draw_grass(&identity);
        let team: Vec<_> = self
            .team
            .iter()
            .map(|a| (a.model.clone(), a.at, a.yaw, a.effect))
            .collect();
        for (m, at, yaw, effect) in team {
            self.draw_actor(&m, at, yaw, 0.0, effect, t);
        }
        let wilds: Vec<_> = self
            .wilds
            .values()
            .map(|a| (a.model.clone(), a.at, a.yaw))
            .collect();
        for (m, at, yaw) in wilds {
            self.draw_actor(&m, at, yaw, 0.0, None, t);
        }
        if let Some(f) = self
            .foe
            .as_ref()
            .map(|f| (f.model.clone(), f.at, f.yaw, f.resting, f.effect))
        {
            self.draw_actor(&f.0, f.1, f.2, if f.3 { 14.0 } else { 0.0 }, f.4, t);
        }
        self.draw_life(t);
        let loot: Vec<_> = self
            .stage
            .as_ref()
            .map(|s| s.loot.clone())
            .unwrap_or_default();
        for l in loot {
            let name = format!(
                "item:{}",
                serde_json::to_value(l.item)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default()
            );
            if let Some(m) = self.model(&name) {
                self.draw_model(&m, &trs(l.at, [0.0, tf * 40.0, 0.0], [1.6; 3]), tf);
            }
        }
        let flying: Vec<_> = self
            .flying
            .iter()
            .map(|f| (f.model.clone(), f.from, f.to, f.start, f.duration, f.spread))
            .collect();
        for (name, from, to, start, duration, spread) in flying {
            let k = ((t - start) as f32 / duration).clamp(0.0, 1.0);
            if t < start {
                continue;
            }
            let side = normalize(cross(sub(to, from), [0.0, 1.0, 0.0]));
            let arc = (k * std::f32::consts::PI).sin();
            let at = add(
                add(
                    from,
                    [
                        (to[0] - from[0]) * k,
                        (to[1] - from[1]) * k + arc * 0.7,
                        (to[2] - from[2]) * k,
                    ],
                ),
                [side[0] * spread * arc, 0.0, side[2] * spread * arc],
            );
            if let Some(m) = self.model(&name) {
                self.draw_model(&m, &trs(at, [0.0; 3], [1.4; 3]), (t - start) as f32);
            }
        }
        let bursts: Vec<_> = self
            .bursts
            .iter()
            .map(|b| (b.model.clone(), b.at, b.start, b.phase))
            .collect();
        for (name, at, start, phase) in bursts {
            if t < start {
                continue;
            }
            if let Some(m) = self.model(&name) {
                for p in &m.parts {
                    let q = pose(p.anim, phase, p.amount, (t - start) as f32);
                    let local = trs(
                        add(p.pivot, [q[0], q[1], q[2]]),
                        [q[3], q[4], q[5]],
                        [q[6], q[7], q[8]],
                    );
                    self.r
                        .draw(&p.mesh, &mul(&trs(at, [0.0; 3], [1.5; 3]), &local));
                }
            }
        }
    }

    /// A tap at `(x, y)` in CSS pixels of the canvas.
    fn tap(&self, x: f32, y: f32) -> Option<Vec<Command>> {
        let stage = self.stage.as_ref()?;
        if stage.battle.is_some() {
            return None;
        }
        let (cw, ch) = (
            self.canvas.client_width() as f32,
            self.canvas.client_height() as f32,
        );
        let fov = koru_view::open::field_of_view(cw / ch);
        let vp = view_projection(self.camera.0, self.camera.1, fov, cw / ch);
        let screen = |p: V3| -> Option<(f32, f32)> {
            let c = [
                vp[0] * p[0] + vp[4] * p[1] + vp[8] * p[2] + vp[12],
                vp[1] * p[0] + vp[5] * p[1] + vp[9] * p[2] + vp[13],
                vp[3] * p[0] + vp[7] * p[1] + vp[11] * p[2] + vp[15],
            ];
            (c[2] > 0.1).then(|| {
                (
                    (c[0] / c[2] * 0.5 + 0.5) * cw,
                    (0.5 - c[1] / c[2] * 0.5) * ch,
                )
            })
        };
        let near = |p: V3, size: f32| {
            screen(add(p, [0.0, 0.45, 0.0])).map(|(sx, sy)| {
                let dist = dot(sub(p, self.camera.0), sub(p, self.camera.0))
                    .sqrt()
                    .max(1.0);
                let reach = (size * ch / dist).max(36.0);
                let d = ((sx - x).powi(2) + (sy - y).powi(2)).sqrt();
                (d < reach).then_some(d)
            })?
        };
        // A creature: meet it (or walk towards it when it is too far).
        let creature = self
            .wilds
            .iter()
            .filter_map(|(id, a)| near(a.at, 1.6).map(|d| (d, *id, a.at)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, at)) = creature {
            let p = decimetres(at[0], at[2]);
            return Some(vec![
                Command::Approach { id },
                Command::Walk { x: p[0], z: p[1] },
            ]);
        }
        // Something on the ground.
        let item = stage
            .loot
            .iter()
            .filter_map(|l| near(l.at, 1.2).map(|d| (d, l.id, l.at)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, at)) = item {
            let p = decimetres(at[0], at[2]);
            return Some(vec![
                Command::PickUp { id },
                Command::Walk { x: p[0], z: p[1] },
            ]);
        }
        // The ground: follow the ray from the camera until it meets the land.
        let f = normalize(sub(self.camera.1, self.camera.0));
        let r = normalize(cross([0.0, 1.0, 0.0], f));
        let u = cross(f, r);
        let tan = (fov.to_radians() / 2.0).tan();
        let (nx, ny) = (x / cw * 2.0 - 1.0, 1.0 - y / ch * 2.0);
        let dir = normalize(add(
            f,
            add(
                [
                    r[0] * nx * tan * cw / ch,
                    r[1] * nx * tan * cw / ch,
                    r[2] * nx * tan * cw / ch,
                ],
                [u[0] * ny * tan, u[1] * ny * tan, u[2] * ny * tan],
            ),
        ));
        let mut d = 0.5;
        while d < 140.0 {
            let p = add(self.camera.0, [dir[0] * d, dir[1] * d, dir[2] * d]);
            if p[1] <= ground_height(p[0], p[2]) {
                // Far taps (near the horizon) walk at most 20 m in their direction.
                let from = stage.player;
                let (dx, dz) = (p[0] - from[0], p[2] - from[2]);
                let len = (dx * dx + dz * dz).sqrt();
                let k = if len > 20.0 { 20.0 / len } else { 1.0 };
                let at = decimetres(from[0] + dx * k, from[2] + dz * k);
                return Some(vec![Command::Walk { x: at[0], z: at[1] }]);
            }
            d += 0.25;
        }
        None
    }
}

/// Starts the 3D world on `canvas`. `on_tap` plays the first command the game accepts.
/// False without WebGL 2: the page keeps its 2D scene.
pub fn start(canvas: HtmlCanvasElement, on_tap: impl Fn(Vec<Command>) + 'static) -> bool {
    let Some(r) = super::gl::Renderer::new(&canvas) else {
        return false;
    };
    let world = upload(&r, &open_world());
    let env = environment(koru_core::PlaceId::Camp);
    SCENE.with(|s| {
        *s.borrow_mut() = Some(Scene {
            r,
            canvas: canvas.clone(),
            world,
            models: HashMap::new(),
            stage: None,
            env,
            team: Vec::new(),
            wilds: HashMap::new(),
            foe: None,
            camera: ([0.0, 6.0, -9.0], [0.0, 0.8, 3.0]),
            pending: Vec::new(),
            flying: Vec::new(),
            bursts: Vec::new(),
            calm: false,
            last: now(),
            on_tap: Rc::new(on_tap),
            down: None,
            skies: HashMap::new(),
            grass: None,
            life: koru_view::life::critters(),
            beasts: HashMap::new(),
        })
    });
    on::<PointerEvent>(&canvas, "pointerdown", true, |e| {
        SCENE.with(|s| {
            if let Some(scene) = s.borrow_mut().as_mut() {
                scene.down = Some((e.offset_x() as f32, e.offset_y() as f32));
            }
        });
    });
    on::<PointerEvent>(&canvas, "pointerup", true, |e| {
        let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
        // The scene is released before the game plays: the game shows itself on it.
        let tapped = SCENE.with(|s| {
            let scene = s.borrow();
            let scene = scene.as_ref()?;
            let (dx, dy) = scene.down?;
            if (dx - x).abs() + (dy - y).abs() >= 14.0 {
                return None;
            }
            Some((scene.tap(x, y)?, scene.on_tap.clone()))
        });
        if let Some((commands, play)) = tapped {
            play(commands);
        }
    });
    request_frame(|_| {
        SCENE.with(|s| {
            if let Some(scene) = s.borrow_mut().as_mut() {
                scene.frame();
                scene.r.vignette();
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
    let stage = open_stage(game);
    let calm = game.settings.reduce_motion;
    SCENE.with(|s| {
        if let Some(scene) = s.borrow_mut().as_mut() {
            scene.calm = calm;
            scene.show(stage, effects);
        }
    });
}

/// Whether the 3D world is running.
pub fn running() -> bool {
    SCENE.with(|s| s.borrow().is_some())
}
