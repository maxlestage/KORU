//! A small software renderer for previews: the same models, poses, light, fog and toon
//! shading as the Unity shader, drawn without a GPU. It checks the presentation without
//! Unity (tests and `cargo run -p koru-view --example preview`).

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

/// The toon shading of the game (the same as the Unity shader).
pub fn shade(c: Rgba, n: V3, p: V3, eye: V3, env: &Environment) -> [f32; 3] {
    let mut rgb = [c[0], c[1], c[2]];
    if c[3] > 0.0 {
        let ndl = dot(n, mul(env.sun_direction, -1.0));
        let band = smoothstep(-0.05, 0.05, ndl) * 0.55 + smoothstep(0.45, 0.55, ndl) * 0.3;
        let view = normalize(sub(eye, p));
        let rim = (1.0 - dot(n, view).max(0.0)).powi(3) * 0.35;
        for i in 0..3 {
            let lit = c[i] * (env.ambient[i] * 0.75 + env.sun[i] * band) + env.sun[i] * rim * 0.6;
            rgb[i] = c[i] + (lit - c[i]) * c[3];
        }
    }
    let distance = length(sub(p, eye));
    if distance < 60.0 {
        let f = ((distance - env.fog_start) / (env.fog_end - env.fog_start)).clamp(0.0, 1.0);
        for i in 0..3 {
            rgb[i] = rgb[i] + (env.fog[i] - rgb[i]) * f;
        }
    }
    rgb
}

/// Applies a pose to a point (scale, rotation, offset), as Unity does.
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

/// Draws `instances` from `camera` at `time` seconds.
pub fn render(
    env: &Environment,
    camera: &Camera,
    instances: &[Instance<'_>],
    width: u32,
    height: u32,
    time: f32,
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
            let shaded: Vec<(V3, [f32; 3])> = (0..mesh.positions.len())
                .map(|i| {
                    let wp = world(mesh.positions[i]);
                    let n = normalize(rotate(posed_normal(mesh.normals[i], &p), inst.place.euler));
                    (wp, shade(mesh.colors[i], n, wp, eye, env))
                })
                .collect();
            for t in mesh.indices.chunks(3) {
                let v: Vec<_> = t.iter().map(|i| &shaded[*i as usize]).collect();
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
                            for k in 0..3 {
                                color[i][k] = w0 * v[0].1[k] + w1 * v[1].1[k] + w2 * v[2].1[k];
                            }
                        }
                    }
                }
            }
        }
    }
    let rgba = color
        .iter()
        .flat_map(|c| [to_u8(c[0]), to_u8(c[1]), to_u8(c[2]), 255])
        .collect();
    Image {
        width,
        height,
        rgba,
    }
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
/// what lies around. `models` keeps the built models between pictures.
pub fn open_image(
    game: &koru_core::Game,
    world: &Model,
    width: u32,
    height: u32,
    time: f32,
) -> Image {
    let s = crate::open::open_stage(game);
    let env = crate::open::environment(s.place);
    let mut owned: Vec<(Model, Place)> = Vec::new();
    for (i, w) in s.team.iter().enumerate() {
        // The team walks behind the player, in a small arc.
        let behind = [0.0f32, -0.9, 0.9, -1.8, 1.8, -2.7, 2.7][i.min(6)];
        let at = [w.at[0] + behind, w.at[1], w.at[2] - (i as f32) * 0.9];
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
    let mut instances = vec![Instance {
        model: world,
        place: Place::at([0.0; 3]),
        effect: None,
    }];
    instances.extend(owned.iter().map(|(m, p)| Instance {
        model: m,
        place: *p,
        effect: None,
    }));
    let p = s.player;
    let camera = Camera {
        position: [p[0], p[1] + 5.5, p[2] - 8.5],
        target: [p[0], p[1] + 0.8, p[2] + 3.0],
        fov: 50.0,
    };
    render(&env, &camera, &instances, width, height, time)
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
    fn renders_a_place_with_its_creature() {
        let game = Game::new(1);
        let s = stage::stage(&game);
        let place = world::place(PlaceId::Camp);
        let fernu = model::creature(koru_core::SpeciesId::Fernu, 0);
        let instances = vec![
            Instance {
                model: &place,
                place: Place::at([0.0; 3]),
                effect: None,
            },
            Instance {
                model: &fernu,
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
        // Fernu's green stands in the middle of the picture.
        let centre = &img.rgba[((100 * 90 + 45) * 4)..((100 * 90 + 45) * 4 + 3)];
        assert!(centre[1] > centre[0] && centre[1] > centre[2], "{centre:?}");
    }
}
