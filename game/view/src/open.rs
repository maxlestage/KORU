//! The open world in 3D: one continuous land for the eight regions of `koru_core::world`,
//! paths flattened between neighbouring regions, every region dressed with the props of
//! its place, and the light of the region the player stands in.

use koru_core::world::{REGIONS, Region, region};
use koru_core::{Game, PlaceId};
use serde::Serialize;

use crate::mesh::{Mesh, Place, Rgba, V3, hex, mix, normalize};
use crate::model::{Environment, Model, Part};
use crate::world::{Noise, decorate, look};

/// Decimetres of the game to metres of the scene.
pub fn metres(p: [i32; 2]) -> [f32; 2] {
    [p[0] as f32 / 10.0, p[1] as f32 / 10.0]
}

/// The metres of the scene to the decimetres of the game.
pub fn decimetres(x: f32, z: f32) -> [i32; 2] {
    [(x * 10.0).round() as i32, (z * 10.0).round() as i32]
}

fn centre(r: &Region) -> [f32; 2] {
    metres(r.center)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Distance from `p` to the segment `a`–`b`.
fn to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let len = dx * dx + dz * dz;
    let t = if len > 0.0 {
        (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (x, z) = (a[0] + dx * t, a[1] + dz * t);
    ((p[0] - x).powi(2) + (p[1] - z).powi(2)).sqrt()
}

/// How much each region shapes a point (weights that add up to 1).
fn weights(x: f32, z: f32) -> [f32; 8] {
    let mut w = [0.0f32; 8];
    let mut total = 0.0;
    for (i, r) in REGIONS.iter().enumerate() {
        let c = centre(r);
        let d = ((x - c[0]).powi(2) + (z - c[1]).powi(2)).sqrt() / (r.radius as f32 / 10.0);
        w[i] = 1.0 / (1.0 + d.powi(6));
        total += w[i];
    }
    for v in &mut w {
        *v /= total;
    }
    w
}

/// The height of the land at `(x, z)` (metres): flat at the heart of each region and
/// along the paths between neighbours, hills elsewhere, higher at the edges of the world.
pub fn ground_height(x: f32, z: f32) -> f32 {
    let noise = Noise(4242);
    let n = noise.at(x * 0.09, z * 0.09) * 0.7 + noise.at(x * 0.27, z * 0.27) * 0.3;
    let w = weights(x, z);
    let hills: f32 = REGIONS
        .iter()
        .zip(w)
        .map(|(r, w)| look(r.place).hills * w)
        .sum();
    let mut flat = 0.0f32;
    for r in &REGIONS {
        let c = centre(r);
        let d = ((x - c[0]).powi(2) + (z - c[1]).powi(2)).sqrt();
        let rad = r.radius as f32 / 10.0;
        flat = flat.max(1.0 - smoothstep(rad * 0.45, rad * 0.85, d));
    }
    for p in &koru_core::data::PLACES {
        for n in p.neighbors {
            let d = to_segment([x, z], centre(region(p.id)), centre(region(*n)));
            flat = flat.max(1.0 - smoothstep(1.8, 4.5, d));
        }
    }
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let edge = (x - min[0]).min(max[0] - x).min(z - min[1]).min(max[1] - z);
    let walls = (1.0 - smoothstep(0.0, 8.0, edge)) * 6.0;
    (1.0 - flat) * hills * (0.35 + n) * 1.4 + n * 0.15 - 0.08 + walls
}

/// The colour of the land, from the regions around.
fn land(x: f32, z: f32, h: f32) -> Rgba {
    let w = weights(x, z);
    let mut c = [0.0f32; 4];
    for (r, w) in REGIONS.iter().zip(w) {
        let l = look(r.place);
        let t = (h / l.hills.max(0.1)).clamp(0.0, 1.0);
        let mut rc = mix(l.low, l.high, t);
        if r.place == PlaceId::Summit && h > 1.0 {
            rc = mix(rc, hex("#ffffff"), 0.6);
        }
        for k in 0..4 {
            c[k] += rc[k] * w;
        }
    }
    c[3] = 1.0;
    c
}

/// The land of the whole world, low-poly.
fn terrain() -> Mesh {
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let step = 1.4f32;
    let nx = ((max[0] - min[0]) / step).ceil() as i32;
    let nz = ((max[1] - min[1]) / step).ceil() as i32;
    let noise = Noise(99);
    let mut m = Mesh::default();
    let at = |i: i32, j: i32| {
        let (x, z) = (min[0] + i as f32 * step, min[1] + j as f32 * step);
        [x, ground_height(x, z), z]
    };
    for i in 0..nx {
        for j in 0..nz {
            let (p00, p10, p01, p11) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            for tri in [[p00, p01, p10], [p10, p01, p11]] {
                let cx = (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0;
                let cz = (tri[0][2] + tri[1][2] + tri[2][2]) / 3.0;
                let h = (tri[0][1] + tri[1][1] + tri[2][1]) / 3.0;
                let jitter = noise.hash(i * 2 + (tri[0][0] > cx) as i32, j) * 0.1 - 0.05;
                let base = land(cx, cz, h);
                let c = [
                    base[0] + jitter,
                    base[1] + jitter,
                    base[2] + jitter * 0.5,
                    1.0,
                ];
                let a = m.positions.len() as u32;
                let n = normalize(crate::mesh::cross(
                    crate::mesh::sub(tri[1], tri[0]),
                    crate::mesh::sub(tri[2], tri[0]),
                ));
                let n = if n[1] < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
                for p in tri {
                    m.positions.push(p);
                    m.normals.push(n);
                    m.colors.push(c);
                }
                // Facing up: cross(b - a, c - a) points up.
                if crate::mesh::cross(
                    crate::mesh::sub(tri[1], tri[0]),
                    crate::mesh::sub(tri[2], tri[0]),
                )[1] >= 0.0
                {
                    m.indices.extend([a, a + 1, a + 2]);
                } else {
                    m.indices.extend([a, a + 2, a + 1]);
                }
            }
        }
    }
    m
}

/// The whole open world: the land, and the props of every region around its heart.
pub fn open_world() -> Model {
    let mut statics = terrain();
    let mut parts = Vec::new();
    for r in &REGIONS {
        let c = centre(r);
        // The props of a place stand around its clearing at (0, 1): here, the region's heart.
        let origin = [c[0], c[1] - 1.0];
        let l = look(r.place);
        let mut noise = Noise(l.seed * 104_729);
        let ground = |x: f32, z: f32| ground_height(origin[0] + x, origin[1] + z);
        let (props, moving) = decorate(r.place, &l, &ground, &mut noise);
        statics.add(&props, Place::at([origin[0], 0.0, origin[1]]));
        for mut p in moving {
            p.pivot = [p.pivot[0] + origin[0], p.pivot[1], p.pivot[2] + origin[1]];
            parts.push(p);
        }
    }
    parts.insert(0, Part::fixed("land", statics));
    Model {
        parts,
        environment: Some(environment(PlaceId::Camp)),
    }
}

/// The light of a region: sky, fog, sun and ambient.
pub fn environment(place: PlaceId) -> Environment {
    let l = look(place);
    Environment {
        sky_top: hex(l.sky_top),
        sky_horizon: hex(l.sky_horizon),
        fog: mix(hex(l.sky_horizon), hex(l.sky_top), 0.25),
        fog_start: 14.0,
        fog_end: if place == PlaceId::Cave { 34.0 } else { 52.0 },
        sun_direction: normalize(l.sun_direction),
        sun: hex(l.sun),
        ambient: hex(l.ambient),
        camera: [0.0, 6.0, -9.0],
        target: [0.0, 0.8, 3.0],
        fov: 50.0,
    }
}

/// A creature on the open-world stage.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Walker {
    /// For wild creatures: their id in the game (to meet them).
    pub id: u32,
    pub species: &'static str,
    pub stage: u8,
    /// Where it stands (metres, on the ground).
    pub at: V3,
}

/// Something on the ground.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Thing {
    pub id: u32,
    /// The item (`SweetBerry`…).
    pub item: koru_core::ItemId,
    pub at: V3,
}

/// The open-world stage: the player and their team, the wild creatures and what lies
/// around, and the battle if there is one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenStage {
    pub place: PlaceId,
    pub player: V3,
    pub team: Vec<Walker>,
    pub wilds: Vec<Walker>,
    pub loot: Vec<Thing>,
    /// Where the battle takes place, the ally's spot, the wild creature and the camera.
    pub battle: Option<OpenBattle>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenBattle {
    pub wild: Walker,
    pub ally: V3,
    pub resting: bool,
    pub camera: V3,
    pub target: V3,
}

fn on_ground(p: [i32; 2]) -> V3 {
    let m = metres(p);
    [m[0], ground_height(m[0], m[1]), m[1]]
}

/// The open-world stage of the game now.
pub fn open_stage(game: &Game) -> OpenStage {
    let player = on_ground(game.position);
    let team = game
        .team
        .iter()
        .map(|c| Walker {
            id: 0,
            species: c.species.key(),
            stage: c.stage,
            at: player,
        })
        .collect();
    let wilds = game
        .wilds
        .iter()
        .map(|w| Walker {
            id: w.id,
            species: w.species.key(),
            stage: 0,
            at: on_ground(w.at),
        })
        .collect();
    let loot = game
        .loot
        .iter()
        .map(|l| Thing {
            id: l.id,
            item: l.item,
            at: on_ground(l.at),
        })
        .collect();
    let battle = game.battle.as_ref().map(|b| {
        let at = on_ground(b.at);
        // The ally faces the wild creature from the player's side.
        let (dx, dz) = (player[0] - at[0], player[2] - at[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let (ux, uz) = (dx / len, dz / len);
        let ally = [at[0] + ux * 3.0, 0.0, at[2] + uz * 3.0];
        let ally = [ally[0], ground_height(ally[0], ally[2]), ally[2]];
        // The camera behind the ally, a little to the side.
        let camera = [
            at[0] + ux * 7.4 - uz * 2.2,
            at[1] + 2.9,
            at[2] + uz * 7.4 + ux * 2.2,
        ];
        OpenBattle {
            wild: Walker {
                id: b.wild_id,
                species: b.wild.species.key(),
                stage: b.wild.stage,
                at,
            },
            ally,
            resting: b.resting,
            camera,
            target: [
                (at[0] + ally[0]) / 2.0,
                at[1] + 0.6,
                (at[2] + ally[2]) / 2.0,
            ],
        }
    });
    OpenStage {
        place: game.place,
        player,
        team,
        wilds,
        loot,
        battle,
    }
}

/// The model of an item lying on the ground: a berry or a cup of tea, glowing a little.
pub fn item_model(item: koru_core::ItemId) -> Model {
    use koru_core::ItemId::*;
    let mut m = Mesh::default();
    match item {
        SweetBerry | SourBerry | SpicyBerry => {
            let c = match item {
                SweetBerry => hex("#ff6b8b"),
                SourBerry => hex("#ffd45c"),
                _ => hex("#ff7a3a"),
            };
            for (x, z) in [(-0.08, 0.0), (0.08, 0.02), (0.0, 0.1)] {
                m.add(&Mesh::sphere(0.09, c, 10), Place::at([x, 0.09, z]));
            }
            m.add(
                &Mesh::ellipsoid([0.08, 0.02, 0.04], hex("#3fa874"), 8),
                Place::at([0.0, 0.2, 0.03]),
            );
        }
        Tea | GreatTea => {
            let c = if item == GreatTea {
                hex("#c4b2ff")
            } else {
                hex("#e8d8b0")
            };
            m.add(
                &Mesh::frustum(0.1, 0.13, 0.18, c, c, 12),
                Place::at([0.0, 0.0, 0.0]),
            );
            m.add(
                &Mesh::disc(0.12, crate::mesh::glow(hex("#9be7c0")), 12),
                Place::at([0.0, 0.17, 0.0]),
            );
        }
    }
    Model {
        parts: vec![Part::moving(
            "item",
            [0.0, 0.0, 0.0],
            m,
            crate::anim::Anim::Float,
            0.0,
            0.6,
        )],
        environment: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_is_flat_where_creatures_stand_and_builds() {
        for r in &REGIONS {
            let c = centre(r);
            assert!(
                ground_height(c[0], c[1]).abs() < 0.25,
                "{:?}: {}",
                r.place,
                ground_height(c[0], c[1])
            );
        }
        let world = open_world();
        let v = world.vertex_count();
        assert!((50_000..900_000).contains(&v), "{v} vertices");
        let game = Game::new(3);
        let s = open_stage(&game);
        assert_eq!(s.team.len(), 1);
        assert!(s.wilds.len() >= 6 && !s.loot.is_empty());
        assert!(s.battle.is_none());
        assert_eq!(
            decimetres(metres([123, -45])[0], metres([123, -45])[1]),
            [123, -45]
        );
    }
}
