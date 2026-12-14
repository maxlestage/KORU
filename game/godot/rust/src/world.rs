//! The open world in Godot: the game's director (`koru_view::director`, the same as on
//! the website) decides the land, the creatures, the animals, the effects of attacks, the
//! camera and the light; this draws what it lists, as the website's WebGL does.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;

use godot::classes::{Camera3D, Environment as GodotEnvironment, WorldEnvironment, environment};
use godot::prelude::*;
use koru_core::{Command, Game};
use koru_view::anim::pose;
use koru_view::chunk::{PROPS_NEAR, chunk, valley};
use koru_view::director::{Director, Draw, Style, style};
use koru_view::mesh::{V3, dot, normalize, sub};
use koru_view::model::Model;
use koru_view::stage::Effect;

use crate::gfx::{self, Affine, GpuMesh, GpuModel, Instances, Materials, Pass};

/// Further than this (metres), outlines are thinner than a pixel: not drawn.
const OUTLINE_FAR: f32 = 38.0;
/// Further than this, creatures (and, nearer, the little animals) are lost in the fog.
const CREATURES_FAR: f32 = 85.0;
const ANIMALS_FAR: f32 = 50.0;

/// What the camera sees: a sphere is in sight when it is not wholly beyond one of the
/// sides of the picture.
struct Sight {
    eye: V3,
    f: V3,
    r: V3,
    u: V3,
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

pub struct World {
    pub director: Director,
    materials: Materials,
    instances: Instances,
    valley: GpuModel,
    chunks: HashMap<(i32, i32), GpuModel>,
    /// The chunks being made on the worker thread, which sends them back when done: the
    /// land is made away from the pictures, so that walking never stutters.
    making: HashSet<(i32, i32)>,
    /// Dropped to tell the worker to stop; then it is waited for, so that it never runs
    /// once Godot has unloaded this library.
    ask: Option<Sender<(i32, i32)>>,
    worker: Option<JoinHandle<()>>,
    made: Receiver<((i32, i32), Model)>,
    models: HashMap<String, GpuModel>,
    grass: Option<GpuMesh>,
    camera: Gd<Camera3D>,
    environment: Gd<GodotEnvironment>,
}

impl World {
    /// The world under `parent`: a camera, the background, and the director.
    pub fn new(parent: &mut Gd<Node>, scenario: Rid) -> World {
        let mut camera = Camera3D::new_alloc();
        camera.set_near(0.1);
        camera.set_far(220.0);
        camera.set_current(true);
        parent.add_child(&camera);
        let mut environment = GodotEnvironment::new_gd();
        environment.set_background(environment::BgMode::COLOR);
        environment.set_tonemapper(environment::ToneMapper::LINEAR);
        environment.set_ambient_source(environment::AmbientSource::DISABLED);
        let mut world_env = WorldEnvironment::new_alloc();
        world_env.set_environment(&environment);
        parent.add_child(&world_env);
        let materials = Materials::new();
        let (ask, asked) = channel::<(i32, i32)>();
        let (send, made) = channel();
        let worker = std::thread::spawn(move || {
            while let Ok(c) = asked.recv() {
                if send.send((c, chunk(c.0, c.1))).is_err() {
                    break;
                }
            }
        });
        World {
            director: Director::new(),
            materials,
            instances: Instances::new(scenario),
            valley: gfx::upload_model(&valley()),
            chunks: HashMap::new(),
            making: HashSet::new(),
            ask: Some(ask),
            worker: Some(worker),
            made,
            models: HashMap::new(),
            grass: None,
            camera,
            environment,
        }
    }

    /// Shows the game as it is now, and plays the effects of the last tap.
    pub fn show(&mut self, game: &Game, effects: Vec<Effect>, now: f64) {
        self.director.show(game, effects, now);
    }

    /// What a tap on the world at `x`, `y` (pixels of a `width` × `height` view) means.
    pub fn tap(&self, x: f32, y: f32, width: f32, height: f32) -> Option<Vec<Command>> {
        self.director.tap(x, y, width, height)
    }

    /// A picture: the director moves everyone on, then everything it lists is drawn.
    pub fn frame(&mut self, now: f64, dt: f32, aspect: f32) {
        self.director.step(now, dt, aspect);
        let (eye, target, fov) = self.director.camera();
        self.camera.set_global_transform(gfx::look_at(eye, target));
        self.camera.set_fov(fov);
        let env = *self.director.environment();
        let calm = self.director.calm();
        gfx::light(&env, self.director.focus(), !calm);
        self.environment.set_bg_color(gfx::fog_color(&env));
        let time = (now % 100_000.0) as f32;
        let sight = Sight::new(eye, target, fov, aspect);
        self.instances.begin();
        let draws = self.director.draws();
        for d in draws.iter().filter(|d| d.far) {
            self.draw(d, &sight, calm);
        }
        // The land comes and goes by chunks, made on the worker thread; a couple are
        // handed to Godot per picture.
        let work = self.director.chunk_work(4);
        for c in &work.drop {
            self.making.remove(c);
            if let Some(m) = self.chunks.remove(c) {
                for p in &m.parts {
                    self.instances.forget(p.mesh.rid);
                }
            }
        }
        for c in work.load {
            if self.making.insert(c) {
                if let Some(ask) = &self.ask {
                    let _ = ask.send(c);
                }
            }
        }
        for (c, model) in self.made.try_iter().take(2) {
            // Dropped while it was being made: not wanted any more.
            if self.making.remove(&c) {
                self.chunks.insert(c, gfx::upload_model(&model));
            }
        }
        let ahead = normalize(sub(target, eye));
        let reach = env.fog_end + 10.0;
        let parts = self
            .valley
            .parts
            .iter()
            .chain(self.chunks.values().flat_map(|m| m.parts.iter()));
        for p in parts {
            let to = sub(p.centre(), eye);
            let far = dot(to, to).sqrt() - p.mesh.radius;
            if far > reach || (dot(to, ahead) < -p.mesh.radius - 4.0 && far > 4.0) {
                continue;
            }
            if p.name == "grass" && far > 55.0 {
                continue;
            }
            let near = far <= PROPS_NEAR;
            if (p.name == "props" && !near) || (p.name == "props_far" && near) {
                continue;
            }
            if !sight.sees(p.centre(), p.mesh.radius) {
                continue;
            }
            let mut s = style(p.name, false);
            if far > OUTLINE_FAR {
                s.outline = 0.0;
            }
            let material = self.materials.get(Pass::Shape, s, p.texture);
            self.instances
                .draw(p.mesh.rid, material, &p.matrix(time, calm, None));
        }
        if let Some(mesh) = self.director.grass() {
            if let Some(old) = self.grass.take() {
                self.instances.forget(old.rid);
            }
            // An empty patch (light scenery) removes the thick grass.
            self.grass = gfx::upload(&mesh);
        }
        if let Some(g) = &self.grass {
            let material = self.materials.get(Pass::Shape, Style::MATT, None);
            self.instances.draw(g.rid, material, &Affine::IDENTITY);
        }
        for d in draws.iter().filter(|d| !d.far) {
            self.draw(d, &sight, calm);
        }
        self.instances.end();
    }

    fn draw(&mut self, d: &Draw, sight: &Sight, calm: bool) {
        if !self.models.contains_key(&d.key) {
            let Some(built) = koru_view::director::model(&d.key) else {
                return;
            };
            self.models.insert(d.key.clone(), gfx::upload_model(&built));
        }
        let m = &self.models[&d.key];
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
        let mut base = Affine::trs(d.at, d.euler, [d.scale; 3]);
        if let Some((anim, elapsed)) = d.effect {
            base = base.then(&Affine::pose(pose(anim, 0.0, 1.0, elapsed)));
        }
        for p in &m.parts {
            let (pass, mut s) = if d.far {
                (Pass::Sky, Style::FAR)
            } else {
                (Pass::Shape, style(p.name, d.creature))
            };
            if thin {
                s.outline = 0.0;
            }
            let material = self.materials.get(pass, s, p.texture);
            let at = base.then(&p.matrix(d.time, calm, d.burst));
            self.instances.draw(p.mesh.rid, material, &at);
        }
    }
}

impl Drop for World {
    fn drop(&mut self) {
        self.ask = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
