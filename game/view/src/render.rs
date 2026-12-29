//! A small software renderer for previews: the same models, poses, light, fog and toon
//! shading as the WebGL shader, drawn without a GPU. It checks the presentation without
//! a browser (tests and `cargo run -p koru-view --example preview`).

use crate::anim::{Anim, pose};
use crate::mesh::{Place, Rgba, V3, add, cross, dot, length, mix, mul, normalize, rotate, sub};
use crate::model::{Environment, Model};
use crate::stage::Camera;
use crate::texture::Image;

/// A model placed in the scene, with the effect it plays (if any).
pub struct Instance<'a> {
    pub model: &'a Model,
    pub place: Place,
    pub effect: Option<(Anim, f32)>,
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The shading of the game (the same as the WebGL shader): linear colours,
/// light from the sky and the ground, a soft toon sun, a rim light, the fog of the place,
/// then a filmic tone curve and a little more colour.
pub fn shade(c: Rgba, n: V3, p: V3, eye: V3, env: &Environment) -> [f32; 3] {
    let lin = |v: f32| v.max(0.0).powf(2.2);
    let base = [lin(c[0]), lin(c[1]), lin(c[2])];
    let view = normalize(sub(eye, p));
    let n = if dot(n, view) < 0.0 { mul(n, -1.0) } else { n };
    let l = mul(env.sun_direction, -1.0);
    let ndl = dot(n, l);
    let diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
    let (a, top) = (env.ambient, env.sky_top);
    let sky = [
        (a[0] + top[0]) * 0.55,
        (a[1] + top[1]) * 0.55,
        (a[2] + top[2]) * 0.55,
    ];
    let ground = [a[0] * 0.5 + 0.06, a[1] * 0.55 + 0.08, a[2] * 0.4 + 0.03];
    let k = n[1] * 0.5 + 0.5;
    let rim = (1.0 - dot(n, view).max(0.0)).powi(3);
    let distance = length(sub(p, eye));
    // The sky and the distant mountains, far away and glowing, stay out of the fog.
    let fog = if c[3] == 0.0 && distance > 100.0 {
        0.0
    } else {
        ((distance - env.fog_start) / (env.fog_end - env.fog_start)).clamp(0.0, 1.0)
    };
    let mut rgb = [0.0f32; 3];
    for i in 0..3 {
        let hemi = lin(ground[i]) + (lin(sky[i]) - lin(ground[i])) * k;
        let sun = lin(env.sun[i]);
        let lit = base[i] * (hemi * 0.42 + sun * diff * 1.3) + (sun * diff + hemi) * rim * 0.22;
        let v = base[i] * 1.15 + (lit - base[i] * 1.15) * c[3];
        let v = v + (lin(env.fog[i]) - v) * fog;
        // ACES, then back to sRGB.
        let t = ((v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14)).clamp(0.0, 1.0);
        rgb[i] = t.powf(1.0 / 2.2);
    }
    let luma = rgb[0] * 0.299 + rgb[1] * 0.587 + rgb[2] * 0.114;
    rgb.map(|v| (luma + (v - luma) * 1.2).clamp(0.0, 1.0))
}

/// Applies a pose to a point (scale, rotation, offset), as the engines do.
fn posed(p: V3, pose: &[f32; 9]) -> V3 {
    let s = [p[0] * pose[6], p[1] * pose[7], p[2] * pose[8]];
    add(
        rotate(s, [pose[3], pose[4], pose[5]]),
        [pose[0], pose[1], pose[2]],
    )
}

fn posed_normal(n: V3, pose: &[f32; 9]) -> V3 {
    normalize(rotate(
        [n[0] / pose[6], n[1] / pose[7], n[2] / pose[8]],
        [pose[3], pose[4], pose[5]],
    ))
}

/// Draws `instances` from `camera` at `time` seconds, under the sky.
pub fn render(
    env: &Environment,
    camera: &Camera,
    instances: &[Instance<'_>],
    width: u32,
    height: u32,
    time: f32,
) -> Image {
    draw(env, camera, instances, [width, height], time, true)
}

/// The same; without `sky`, what nothing covers is left transparent.
fn draw(
    env: &Environment,
    camera: &Camera,
    instances: &[Instance<'_>],
    [width, height]: [u32; 2],
    time: f32,
    sky: bool,
) -> Image {
    let (w, h) = (width as usize, height as usize);
    let mut color = vec![[0.0f32; 3]; w * h];
    let mut depth = vec![f32::INFINITY; w * h];
    // The sky behind everything.
    for y in 0..h {
        let t = 1.0 - y as f32 / h as f32;
        let c = mix(
            env.sky_horizon,
            env.sky_top,
            (t * 1.4 - 0.2).clamp(0.0, 1.0),
        );
        for x in 0..w {
            color[y * w + x] = [c[0], c[1], c[2]];
        }
    }
    let eye = camera.position;
    let forward = normalize(sub(camera.target, eye));
    let right = normalize(cross([0.0, 1.0, 0.0], forward));
    let up = cross(forward, right);
    let tan = (camera.fov.to_radians() / 2.0).tan();
    let aspect = width as f32 / height as f32;
    let project = |p: V3| -> Option<[f32; 3]> {
        let d = sub(p, eye);
        let z = dot(d, forward);
        if z < 0.1 {
            return None;
        }
        let sx = dot(d, right) / (z * tan * aspect);
        let sy = dot(d, up) / (z * tan);
        Some([
            (sx * 0.5 + 0.5) * width as f32,
            (0.5 - sy * 0.5) * height as f32,
            z,
        ])
    };

    for inst in instances {
        for part in &inst.model.parts {
            let mut p = pose(part.anim, part.phase, part.amount, time);
            if part.name == "body"
                && let Some((anim, t)) = inst.effect
            {
                p = pose(anim, 0.0, 1.0, t);
            }
            let world = |v: V3| -> V3 {
                let local = add(posed(v, &p), part.pivot);
                let s = [
                    local[0] * inst.place.scale[0],
                    local[1] * inst.place.scale[1],
                    local[2] * inst.place.scale[2],
                ];
                add(rotate(s, inst.place.euler), inst.place.at)
            };
            let mesh = &part.mesh;
            #[cfg(feature = "images")]
            let texture = part
                .texture
                .filter(|_| mesh.uvs.len() == mesh.positions.len())
                .and_then(crate::textures::pixels);
            #[cfg(not(feature = "images"))]
            let texture: Option<&crate::textures::Pixels> = None;
            let normals: Vec<V3> = if texture.is_some() {
                (0..mesh.positions.len())
                    .map(|i| normalize(rotate(posed_normal(mesh.normals[i], &p), inst.place.euler)))
                    .collect()
            } else {
                Vec::new()
            };
            let shaded: Vec<(V3, [f32; 3])> = (0..mesh.positions.len())
                .map(|i| {
                    let wp = world(mesh.positions[i]);
                    let n = normalize(rotate(posed_normal(mesh.normals[i], &p), inst.place.euler));
                    (wp, shade(mesh.colors[i], n, wp, eye, env))
                })
                .collect();
            // Props right in front of the camera are left out, as the engines fade them.
            let near = if part.name == "props" { 4.5 } else { 0.0 };
            for t in mesh.indices.chunks(3) {
                let v: Vec<_> = t.iter().map(|i| &shaded[*i as usize]).collect();
                if near > 0.0 {
                    let centre = [
                        (v[0].0[0] + v[1].0[0] + v[2].0[0]) / 3.0,
                        (v[0].0[1] + v[1].0[1] + v[2].0[1]) / 3.0,
                        (v[0].0[2] + v[1].0[2] + v[2].0[2]) / 3.0,
                    ];
                    let d = sub(centre, eye);
                    if dot(d, d) < near * near {
                        continue;
                    }
                }
                let (Some(a), Some(b), Some(c)) =
                    (project(v[0].0), project(v[1].0), project(v[2].0))
                else {
                    continue;
                };
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
                let max_x = a[0].max(b[0]).max(c[0]).ceil().min(width as f32 - 1.0) as usize;
                let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
                let max_y = a[1].max(b[1]).max(c[1]).ceil().min(height as f32 - 1.0) as usize;
                if a[0].max(b[0]).max(c[0]) < 0.0 || a[1].max(b[1]).max(c[1]) < 0.0 {
                    continue;
                }
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / area;
                        let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / area;
                        let w2 = 1.0 - w0 - w1;
                        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                            continue;
                        }
                        let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                        let i = y * w + x;
                        if z < depth[i] {
                            depth[i] = z;
                            if let Some(tex) = texture {
                                // Per pixel, perspective-correct: texel × colour, then light.
                                let (q0, q1, q2) = (w0 / a[2], w1 / b[2], w2 / c[2]);
                                let s = q0 + q1 + q2;
                                let (q0, q1, q2) = (q0 / s, q1 / s, q2 / s);
                                let [i0, i1, i2] = [t[0] as usize, t[1] as usize, t[2] as usize];
                                let lerp3 = |f: &dyn Fn(usize) -> V3| -> V3 {
                                    let (x0, x1, x2) = (f(i0), f(i1), f(i2));
                                    [0, 1, 2].map(|k| x0[k] * q0 + x1[k] * q1 + x2[k] * q2)
                                };
                                let uv = [0, 1].map(|k| {
                                    mesh.uvs[i0][k] * q0
                                        + mesh.uvs[i1][k] * q1
                                        + mesh.uvs[i2][k] * q2
                                });
                                let texel = tex.sample(uv);
                                let col = lerp3(&|j| {
                                    let c = mesh.colors[j];
                                    [c[0], c[1], c[2]]
                                });
                                let c = [
                                    texel[0] * col[0],
                                    texel[1] * col[1],
                                    texel[2] * col[2],
                                    mesh.colors[i0][3],
                                ];
                                let n = normalize(lerp3(&|j| normals[j]));
                                let wp = lerp3(&|j| shaded[j].0);
                                let lit = shade(c, n, wp, eye, env);
                                color[i] = lit;
                            } else {
                                for k in 0..3 {
                                    color[i][k] = w0 * v[0].1[k] + w1 * v[1].1[k] + w2 * v[2].1[k];
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let rgba = color
        .iter()
        .zip(&depth)
        .flat_map(|(c, d)| {
            let alpha = if sky || d.is_finite() { 255 } else { 0 };
            [to_u8(c[0]), to_u8(c[1]), to_u8(c[2]), alpha]
        })
        .collect();
    Image {
        width,
        height,
        rgba,
    }
}

/// The portrait of a creature at a stage: its 3D model, whole, a little turned, seen from
/// low down, on a transparent square of `size` pixels.
pub fn creature(species: koru_core::SpeciesId, stage: u8, size: u32) -> Image {
    let env = crate::world::place(koru_core::PlaceId::Meadow)
        .environment
        .expect("a place has its light");
    let mut model = crate::model::creature(species, stage);
    // The creature alone: neither its shadow nor what turns around it.
    model
        .parts
        .retain(|p| p.name != "shadow" && p.name != "motes" && !p.name.starts_with("aura"));
    let place = Place::at([0.0; 3]).rot([0.0, 27.0, 0.0]);
    // The camera, far enough to flatten nothing, fits the box around all its points; its
    // magic plays around it, in the margin.
    let (mut low, mut high) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for part in model.parts.iter().filter(|p| p.name != "magic") {
        let p = pose(part.anim, part.phase, part.amount, 0.0);
        for v in &part.mesh.positions {
            let w = rotate(add(posed(*v, &p), part.pivot), place.euler);
            for (k, x) in [w[0], w[1]].into_iter().enumerate() {
                low[k] = low[k].min(x);
                high[k] = high[k].max(x);
            }
        }
    }
    let middle = [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0];
    let half = ((high[0] - low[0]).max(high[1] - low[1]) / 2.0).max(0.1);
    let away = 7.0;
    let camera = Camera {
        position: [middle[0], middle[1] - 0.5, -away],
        target: [middle[0], middle[1], 0.0],
        // Its nearest points look larger: a margin for them.
        fov: 2.0 * (half * 1.16 / away).atan().to_degrees(),
    };
    let instance = Instance {
        model: &model,
        place,
        effect: None,
    };
    // Drawn twice as large, then halved: smooth edges.
    let big = draw(&env, &camera, &[instance], [size * 2; 2], 0.0, false);
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut sum = [0u32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let i = (((y * 2 + dy) * size * 2 + x * 2 + dx) * 4) as usize;
                let a = u32::from(big.rgba[i + 3]);
                for (k, s) in sum.iter_mut().take(3).enumerate() {
                    *s += u32::from(big.rgba[i + k]) * a;
                }
                sum[3] += a;
            }
            let a = sum[3].max(1);
            rgba.extend([sum[0] / a, sum[1] / a, sum[2] / a, sum[3] / 4].map(|v| v as u8));
        }
    }
    Image {
        width: size,
        height: size,
        rgba,
    }
}

/// A character standing in the meadow, from the waist up, a little turned: its picture in
/// the character picker.
pub fn portrait(n: u16, width: u32, height: u32) -> Option<Image> {
    let env = crate::world::place(koru_core::PlaceId::Meadow).environment?;
    let model = crate::people::model(n, crate::people::Pose::Idle(0))?;
    let instances = [Instance {
        model: &model,
        place: Place::at([0.0; 3]).rot([0.0, 16.0, 0.0]),
        effect: None,
    }];
    let camera = Camera {
        position: [0.28, 1.5, -1.6],
        target: [0.0, 1.3, 0.0],
        fov: 38.0,
    };
    Some(render(&env, &camera, &instances, width, height, 0.0))
}

/// Every character's portrait on one sheet, `columns` wide, each `width × height`: the
/// character picker shows them all from one picture.
pub fn portraits(columns: u32, width: u32, height: u32) -> Option<Image> {
    let count = u32::from(crate::people::COUNT);
    let rows = count.div_ceil(columns);
    let (sw, sh) = (columns * width, rows * height);
    let mut rgba = vec![0u8; (sw * sh * 4) as usize];
    for n in 0..count {
        let one = portrait(n as u16, width, height)?;
        let (x0, y0) = ((n % columns) * width, (n / columns) * height);
        for y in 0..height {
            let from = (y * width * 4) as usize;
            let to = (((y0 + y) * sw + x0) * 4) as usize;
            rgba[to..to + (width * 4) as usize]
                .copy_from_slice(&one.rgba[from..from + (width * 4) as usize]);
        }
    }
    Some(Image {
        width: sw,
        height: sh,
        rgba,
    })
}

/// The picture of the game as it is now: its place, the creatures where the staging
/// puts them, seen from its camera. `effect` plays on the wild creature, if any.
pub fn stage_image(
    game: &koru_core::Game,
    width: u32,
    height: u32,
    time: f32,
    effect: Option<(Anim, f32)>,
) -> Image {
    let s = crate::stage::stage(game);
    let place = crate::world::place(s.place);
    let models: Vec<_> = s
        .actors
        .iter()
        .filter_map(|a| crate::species(a.species).map(|sp| crate::model::creature(sp, a.stage)))
        .collect();
    let mut instances = vec![Instance {
        model: &place,
        place: Place::at([0.0; 3]),
        effect: None,
    }];
    for (a, m) in s.actors.iter().zip(&models) {
        instances.push(Instance {
            model: m,
            place: Place::at(a.position)
                .rot([0.0, a.yaw, if a.resting { 12.0 } else { 0.0 }])
                .uniform(a.scale),
            effect: if a.role == crate::stage::Role::Wild {
                effect
            } else {
                None
            },
        });
    }
    let env = place.environment.expect("a place has an environment");
    render(&env, &s.camera, &instances, width, height, time)
}

/// The open world as the player sees it: from behind the team, the wild creatures and
/// what lies around; in a battle, over the ally's shoulder, its attack in flight. `world`
/// is the valley's landmarks ([`crate::chunk::valley`]); the land around is added, by
/// chunks.
pub fn open_image(
    game: &koru_core::Game,
    world: &Model,
    width: u32,
    height: u32,
    time: f32,
) -> Image {
    let s = crate::open::open_stage(game);
    // Under a shower: a grey sky, a paler sun, the fog closer, and the drops falling.
    let shower = if s.rain { 1.0 } else { 0.0 };
    let env = crate::open::rainy(crate::open::environment(s.scene), shower);
    let mut owned: Vec<(Model, Place)> = Vec::new();
    let facing = |from: crate::mesh::V3, to: crate::mesh::V3| {
        (-(to[0] - from[0])).atan2(-(to[2] - from[2])).to_degrees()
    };
    let character = game.settings.character;
    if let Some(b) = &s.battle {
        // A battle: the ally faces the wild creature, and its attack flies in an arc.
        let (ally, wild) = (b.ally, b.wild.at);
        // The character, beside its creature.
        let (dx, dz) = (ally[0] - wild[0], ally[2] - wild[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let (ux, uz) = (dx / len, dz / len);
        let me = [
            ally[0] + ux * 0.9 + uz * 1.4,
            0.0,
            ally[2] + uz * 0.9 - ux * 1.4,
        ];
        let me = [me[0], crate::open::ground_height(me[0], me[2]), me[2]];
        if let Some(m) = crate::model::avatar(character, false) {
            owned.push((m, Place::at(me).rot([0.0, facing(me, wild), 0.0])));
        }
        if let Some(first) = s.team.first()
            && let Some(sp) = crate::species(first.species)
        {
            owned.push((
                crate::model::creature(sp, first.stage),
                Place::at(ally).rot([0.0, facing(ally, wild), 0.0]),
            ));
            let kind = crate::model::projectile_of(Some(sp.def().element));
            if let Some(leaf) = crate::model::particle(kind) {
                for i in 0..4 {
                    let k = 0.3 + i as f32 * 0.12;
                    let arc = (k * std::f32::consts::PI).sin() * 0.7;
                    let at = [
                        ally[0] + (wild[0] - ally[0]) * k,
                        ally[1] + 0.55 + (wild[1] - ally[1]) * k + arc,
                        ally[2] + (wild[2] - ally[2]) * k + (i as f32 - 1.5) * 0.12,
                    ];
                    owned.push((leaf.clone(), Place::at(at).uniform(1.4)));
                }
            }
        }
        if let Some(sp) = crate::species(b.wild.species) {
            owned.push((
                crate::model::creature(sp, b.wild.stage),
                Place::at(wild).rot([0.0, facing(wild, ally), 0.0]),
            ));
        }
    }
    if s.battle.is_none() {
        let at = s.player;
        if let Some(m) = crate::model::avatar(character, true) {
            owned.push((m, Place::at(at).rot([0.0, 180.0, 0.0])));
        }
    }
    if s.rain
        && let Some(drops) = crate::model::particle("rain")
    {
        owned.push((drops, Place::at(s.player)));
    }
    for (i, w) in s.team.iter().enumerate().filter(|_| s.battle.is_none()) {
        // The team walks behind the character, in a small arc.
        let behind = [-0.8f32, 0.8, 0.0, -1.6, 1.6, -0.8, 0.8][i.min(6)];
        let at = [
            w.at[0] + behind,
            w.at[1],
            w.at[2] - 1.0 - (i / 3) as f32 * 0.9,
        ];
        let at = [at[0], crate::open::ground_height(at[0], at[2]), at[2]];
        if let Some(sp) = crate::species(w.species) {
            owned.push((
                crate::model::creature(sp, w.stage),
                Place::at(at).rot([0.0, 180.0, 0.0]),
            ));
        }
    }
    for w in &s.wilds {
        if let Some(sp) = crate::species(w.species) {
            owned.push((
                crate::model::creature(sp, w.stage),
                Place::at(w.at).rot([0.0, 200.0, 0.0]),
            ));
        }
    }
    for l in &s.loot {
        owned.push((crate::open::item_model(l.item), Place::at(l.at)));
    }
    if let Some((bed, plants)) = &s.garden {
        owned.push((crate::open::garden_bed(), Place::at(*bed)));
        for (at, grown, seed) in plants {
            owned.push((
                crate::open::garden_plant(*grown, *seed),
                Place::at(*at).uniform(1.4),
            ));
        }
    }
    // The sites of the great lands, and what floats in their air.
    for (site, at, done) in &s.sites {
        owned.push((crate::realms::site(*site, *done), Place::at(*at)));
    }
    if matches!(s.scene, crate::realms::Scene::Land(_))
        && let Some(air) = crate::realms::air(s.land)
    {
        owned.push((air, Place::at(s.player)));
    }
    if let Some((kind, at)) = &s.news {
        owned.extend(crate::realms::news_air(*kind).map(|m| (m, Place::at(s.player))));
        if let Some(at) = at {
            owned.extend(crate::realms::news_site(*kind).map(|m| (m, Place::at(*at))));
        }
    }
    let p = s.player;
    // The animals around.
    for c in crate::life::critters() {
        let at = crate::life::spot(&c, time, [p[0], p[2]]);
        let near = (at.at[0] - p[0]).powi(2) + (at.at[2] - p[2]).powi(2) < 45.0 * 45.0;
        if near && !at.hidden {
            let size = c.kind.size();
            owned.push((
                crate::life::model(c.kind),
                Place::at(at.at).rot([at.tilt, at.yaw, 0.0]).uniform(size),
            ));
        }
    }
    let (eye, target, clear) = match &s.battle {
        Some(b) => (
            b.camera,
            b.target,
            vec![[b.wild.at[0], b.wild.at[2]], [b.ally[0], b.ally[2]]],
        ),
        None => {
            let (eye, target) = crate::open::follow_camera(p);
            (eye, target, Vec::new())
        }
    };
    let around = [target[0], target[2] - 2.0];
    // After the shower, a rainbow over the horizon ahead (as the director draws it).
    if s.rainbow && !s.rain {
        let size = 171.0;
        owned.push((
            crate::director::model("rainbow").expect("the rainbow"),
            Place::at([eye[0], -size * 0.12, eye[2] + size * 0.75]).uniform(size * 0.3),
        ));
    }
    // The land around, by chunks, as far as the fog lets see.
    for (i, j) in crate::chunk::chunks_around(eye[0], eye[2] + 30.0, 110.0) {
        owned.push((crate::chunk::chunk(i, j), Place::at([0.0; 3])));
    }
    let grass = Model {
        parts: vec![crate::model::Part::fixed(
            "grass",
            crate::open::grass_around(around[0], around[1], 16.0, &clear),
        )],
        environment: None,
    };
    owned.push((grass, Place::at([0.0; 3])));
    let sky = crate::open::sky_at(
        s.scene,
        None,
        if s.rain { crate::open::RAIN_STEPS } else { 0 },
    );
    let sky = Model {
        parts: vec![crate::model::Part::fixed("sky", sky.dome)],
        environment: None,
    };
    let mut instances = vec![
        Instance {
            model: &sky,
            place: Place::at(eye).uniform(190.0),
            effect: None,
        },
        Instance {
            model: world,
            place: Place::at([0.0; 3]),
            effect: None,
        },
    ];
    instances.extend(owned.iter().map(|(m, p)| Instance {
        model: m,
        place: *p,
        effect: None,
    }));
    let camera = Camera {
        position: eye,
        target,
        fov: crate::open::field_of_view(width as f32 / height as f32),
    };
    render(&env, &camera, &instances, width, height, time)
}

/// The whole open world seen from the sky, from the south, in the light of the meadow.
pub fn aerial_image(world: &Model, width: u32, height: u32) -> Image {
    let mut env = crate::open::environment(koru_core::PlaceId::Meadow);
    env.fog_start = 400.0;
    env.fog_end = 500.0;
    let camera = Camera {
        position: [0.0, 95.0, -40.0],
        target: [0.0, 0.0, 62.0],
        fov: 60.0,
    };
    let instances = [Instance {
        model: world,
        place: Place::at([0.0; 3]),
        effect: None,
    }];
    render(&env, &camera, &instances, width, height, 1.0)
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model, stage, world};
    use koru_core::{Game, PlaceId};

    #[test]
    fn draws_the_portrait_of_a_character() {
        let img = crate::texture::image("person:12", 64).expect("a portrait");
        assert_eq!((img.width, img.height), (64, 64));
        // Not only sky: the character is in it.
        let sky = &img.rgba[..4];
        assert!(img.rgba.chunks(4).filter(|p| p != &sky).count() > 64 * 64 / 4);
        assert!(crate::texture::image("person:250", 64).is_none());
    }

    #[test]
    fn under_a_shower_the_open_world_turns_grey() {
        let world = crate::chunk::valley();
        let mut game = Game::new(5);
        game.position = [330, 500];
        let dry = open_image(&game, &world, 48, 64, 1.0);
        game.walked = koru_core::game::RAIN_FROM + 10;
        assert!(game.raining());
        let wet = open_image(&game, &world, 48, 64, 1.0);
        // The top of the picture is the sky: greyer, so the colours draw closer together.
        let spread = |img: &Image| {
            let top = &img.rgba[..img.rgba.len() / 6];
            let mut sum = 0u64;
            for p in top.chunks(4) {
                let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2]));
                sum += (r.max(g).max(b) - r.min(g).min(b)) as u64;
            }
            sum
        };
        assert!(
            spread(&wet) < spread(&dry),
            "{} < {}",
            spread(&wet),
            spread(&dry)
        );
    }

    #[test]
    fn renders_a_place_with_its_creature() {
        let game = Game::new(1);
        let s = stage::stage(&game);
        let place = world::place(PlaceId::Camp);
        let koruval = model::creature(koru_core::SpeciesId::KORUVAL, 0);
        let instances = vec![
            Instance {
                model: &place,
                place: Place::at([0.0; 3]),
                effect: None,
            },
            Instance {
                model: &koruval,
                place: Place::at(s.actors[0].position).rot([0.0, s.actors[0].yaw, 0.0]),
                effect: None,
            },
        ];
        let img = render(
            place.environment.as_ref().unwrap(),
            &s.camera,
            &instances,
            90,
            160,
            1.0,
        );
        // Koruval's green stands in the middle of the picture.
        let centre = &img.rgba[((100 * 90 + 45) * 4)..((100 * 90 + 45) * 4 + 3)];
        assert!(centre[1] > centre[0] && centre[1] > centre[2], "{centre:?}");
    }
}
