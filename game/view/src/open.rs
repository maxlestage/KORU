//! The open world in 3D: one continuous land for the eight regions of `koru_core::world`,
//! paths flattened between neighbouring regions, every region dressed with the props of
//! its place, and the light of the region the player stands in.

use koru_core::world::{REGIONS, Region, region};
use koru_core::{Game, PlaceId};
use serde::Serialize;

use crate::mesh::{Mesh, Place, Rgba, V3, hex, mix, normalize};
use crate::model::{Environment, Model, Part};
use crate::world::{Noise, look};

/// Decimetres of the game to metres of the scene.
pub fn metres(p: [i32; 2]) -> [f32; 2] {
    [p[0] as f32 / 10.0, p[1] as f32 / 10.0]
}

/// The metres of the scene to the decimetres of the game.
pub fn decimetres(x: f32, z: f32) -> [i32; 2] {
    [(x * 10.0).round() as i32, (z * 10.0).round() as i32]
}

pub(crate) fn centre(r: &Region) -> [f32; 2] {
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

/// How far `(x, z)` is from the nearest path between neighbouring regions (metres).
pub fn path_distance(x: f32, z: f32) -> f32 {
    let mut best = f32::MAX;
    for p in &koru_core::data::PLACES {
        for n in p.neighbors {
            best = best.min(to_segment([x, z], centre(region(p.id)), centre(region(*n))));
        }
    }
    best
}

use koru_core::world::STREAM;

/// Half the width of the stream's water (metres).
pub const STREAM_HALF: f32 = 1.7;

/// The stream as a smooth line, with the height of its water at each point: never higher
/// downstream than upstream.
pub(crate) fn stream() -> &'static [([f32; 2], f32)] {
    static LINE: std::sync::OnceLock<Vec<([f32; 2], f32)>> = std::sync::OnceLock::new();
    LINE.get_or_init(|| {
        // The line itself is the game's (where one fishes); here, the height of its water.
        let points = koru_core::world::stream_line();
        let mut level = f32::MAX;
        points
            .iter()
            .map(|p| {
                level = level.min(land_height(p[0], p[1]) - 0.35);
                (*p, level)
            })
            .collect()
    })
}

/// How far `(x, z)` is from the middle of the stream, and the height of its water there.
pub fn stream_at(x: f32, z: f32) -> (f32, f32) {
    let line = stream();
    let mut best = (f32::MAX, 0.0);
    for w in line.windows(2) {
        let (a, b) = (w[0].0, w[1].0);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = dx * dx + dz * dz;
        let t = if len > 0.0 {
            (((x - a[0]) * dx + (z - a[1]) * dz) / len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = ((x - a[0] - dx * t).powi(2) + (z - a[1] - dz * t).powi(2)).sqrt();
        if d < best.0 {
            best = (d, w[0].1 + (w[1].1 - w[0].1) * t);
        }
    }
    best
}

/// The water of the stream: a ribbon, deeper blue in the middle, lighter at its edges,
/// tucked under the banks; a round pool at each end.
pub fn stream_water() -> Mesh {
    let line = stream();
    let mut m = Mesh::default();
    let (deep, edge) = (hex("#2f86c8"), hex("#8fd4ee"));
    let half = STREAM_HALF + 0.45;
    for (i, (p, level)) in line.iter().enumerate() {
        let a = line[i.saturating_sub(1)].0;
        let b = line[(i + 1).min(line.len() - 1)].0;
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dz * dz).sqrt().max(1e-3);
        let (nx, nz) = (-dz / len, dx / len);
        for (k, colour) in [(-1.0, edge), (0.0, deep), (1.0, edge)] {
            m.positions
                .push([p[0] + nx * half * k, *level, p[1] + nz * half * k]);
            m.normals.push([0.0, 1.0, 0.0]);
            m.colors.push(colour);
        }
    }
    for i in 0..line.len() as u32 - 1 {
        let a = i * 3;
        for k in 0..2 {
            let (p, q) = (a + k, a + 3 + k);
            // Facing up whichever way the stream turns.
            let up = {
                let (u, v, w) = (
                    m.positions[p as usize],
                    m.positions[q as usize],
                    m.positions[p as usize + 1],
                );
                let c = crate::mesh::cross(crate::mesh::sub(v, u), crate::mesh::sub(w, u));
                c[1] > 0.0
            };
            if up {
                m.indices.extend([p, q, p + 1, p + 1, q, q + 1]);
            } else {
                m.indices.extend([p, p + 1, q, p + 1, q + 1, q]);
            }
        }
    }
    for (p, level) in [line[0], line[line.len() - 1]] {
        m.add(
            &Mesh::disc(STREAM_HALF + 1.6, deep, 20).paint(|v, c| {
                let r = (v[0] * v[0] + v[2] * v[2]).sqrt() / (STREAM_HALF + 1.6);
                mix(c, edge, (r * r).min(1.0))
            }),
            Place::at([p[0], level + 0.005, p[1]]),
        );
    }
    m
}

/// The height of the land at `(x, z)` (metres) anywhere: the valley (with its stream) and
/// the wild lands around it, which go on endlessly.
pub fn ground_height(x: f32, z: f32) -> f32 {
    let v = valley_weight(x, z);
    if v <= 0.0 {
        return wild_height(x, z);
    }
    let h = valley_height(x, z);
    if v >= 1.0 {
        h
    } else {
        wild_height(x, z) + (h - wild_height(x, z)) * v
    }
}

/// The height of the valley at `(x, z)` (metres), with the bed and the banks of the
/// stream dug in it: see [`land_height`].
fn valley_height(x: f32, z: f32) -> f32 {
    let h = land_height(x, z);
    let (d, level) = stream_at(x, z);
    // The pools at both ends are wider.
    let (first, last) = (STREAM[0], STREAM[STREAM.len() - 1]);
    let end = [first, last]
        .iter()
        .map(|e| ((x - e[0]).powi(2) + (z - e[1]).powi(2)).sqrt())
        .fold(f32::MAX, f32::min);
    let half = STREAM_HALF + 1.6 * (1.0 - smoothstep(1.0, 4.0, end));
    let h = if d > half + 3.0 {
        h
    } else {
        let bed = level - 0.5;
        let bank = h.max(level + 0.12);
        let t = smoothstep(half - 0.6, half + 1.2, d);
        let shaped = bed + (bank - bed) * t;
        // Back to the land around, softly.
        let k = smoothstep(half + 1.5, half + 3.0, d);
        shaped + (h - shaped) * k
    };
    // The pond of the lake, dug the same way: its water is drawn with the place.
    let ([px, pz], radius, level) = koru_core::world::POND;
    let d = ((x - px).powi(2) + (z - pz).powi(2)).sqrt();
    if d > radius + 3.0 {
        return h;
    }
    let bed = level - 0.6;
    let bank = h.max(level + 0.12);
    let t = smoothstep(radius - 1.2, radius + 0.6, d);
    let shaped = bed + (bank - bed) * t;
    // (Close enough to the heart of the place to leave it flat.)
    let k = smoothstep(radius + 1.0, radius + 2.5, d);
    shaped + (h - shaped) * k
}

/// The height of the land at `(x, z)` (metres) before the stream: flat at the heart of each
/// region and along the paths between neighbours, hills elsewhere, higher at the edges of
/// the world.
fn land_height(x: f32, z: f32) -> f32 {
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
    flat = flat.max(1.0 - smoothstep(1.8, 4.5, path_distance(x, z)));
    (1.0 - flat) * hills * (0.35 + n) * 1.4 + n * 0.15 - 0.08
}

/// How much of the valley shapes `(x, z)`: 1 inside, 0 in the wild lands, a soft blend
/// over the 30 metres between.
pub fn valley_weight(x: f32, z: f32) -> f32 {
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let outside_x = (min[0] - x).max(x - max[0]);
    let outside_z = (min[1] - z).max(z - max[1]);
    let edge = outside_x.max(outside_z);
    1.0 - smoothstep(-10.0, 20.0, edge)
}

/// The level of the water of the lakes of the wild lands.
pub const WATER: f32 = -0.45;

/// The surface of the water at `(x, z)` (metres), when the land there is under water,
/// however little: the lakes of the wild lands, the stream of the valley and its pools.
pub fn water_surface(x: f32, z: f32) -> Option<f32> {
    let ground = ground_height(x, z);
    let level = if koru_core::world::in_valley(decimetres(x, z)) {
        let ([px, pz], radius, pond) = koru_core::world::POND;
        if ((x - px).powi(2) + (z - pz).powi(2)).sqrt() < radius + 0.5 {
            pond
        } else {
            let (d, level) = stream_at(x, z);
            if d > STREAM_HALF + 3.5 {
                return None;
            }
            level
        }
    } else {
        // The lakes are drawn by chunks of land, those outside the valley.
        let size = crate::chunk::CHUNK;
        let centre = [
            ((x / size).floor() + 0.5) * size,
            ((z / size).floor() + 0.5) * size,
        ];
        if koru_core::world::in_valley(decimetres(centre[0], centre[1])) {
            return None;
        }
        WATER
    };
    (ground < level).then_some(level)
}

/// The height of the wild lands at `(x, z)` (metres): plains and rolling hills, lakes
/// where it is wet, mountains with their snow where the land rises.
pub fn wild_height(x: f32, z: f32) -> f32 {
    let raw = raw_wild_height(x, z);
    // Where people live, the land is flat, and above the water.
    let p = decimetres(x, z);
    let mut h = raw;
    for s in koru_core::story::settlements_near(p, 320) {
        let (cx, cz) = (s.at[0] as f32 / 10.0, s.at[1] as f32 / 10.0);
        let flat = raw_wild_height(cx, cz).max(WATER + 0.9);
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
        let r = s.radius as f32 / 10.0;
        let k = 1.0 - smoothstep(r, r + 30.0, d);
        h += (flat - h) * k;
    }
    h
}

/// The land of the wild lands, before the villages flatten it.
fn raw_wild_height(x: f32, z: f32) -> f32 {
    let [e, w, _] = koru_core::world::field(f64::from(x), f64::from(z));
    let (e, w) = (e as f32, w as f32);
    let noise = Noise(4243);
    let n1 = noise.at(x * 0.05, z * 0.05);
    let n2 = noise.at(x * 0.17, z * 0.17);
    let mut h = 1.3 + (n1 - 0.5) * 2.6 + (n2 - 0.5) * 0.8;
    h += smoothstep(0.42, 0.62, e) * 5.0 * (0.6 + n1);
    let peaks = smoothstep(0.55, 0.85, e);
    h += peaks * peaks * 34.0 * (0.7 + n2 * 0.6);
    let lake = smoothstep(0.58, 0.68, w) * (1.0 - smoothstep(0.55, 0.65, e));
    // Lakes: wading at the shore, swimming in the middle.
    h + (-2.4 - h) * lake
}

/// The colour of the land anywhere: the valley's, the wild lands', blended between.
pub(crate) fn land(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let v = valley_weight(x, z);
    if v <= 0.0 {
        return wild_land(x, z, h, slope);
    }
    let c = valley_land(x, z, h, slope);
    if v >= 1.0 {
        c
    } else {
        mix(wild_land(x, z, h, slope), c, v)
    }
}

/// The grass of each biome: low, high, and the tips of its blades.
pub(crate) fn biome_grass(b: koru_core::world::Biome) -> (Rgba, Rgba) {
    use koru_core::world::Biome::*;
    match b {
        Plains => (hex("#4fae58"), hex("#a8d86a")),
        Forest => (hex("#2f7a4a"), hex("#5fae5a")),
        Hills => (hex("#6a9a4a"), hex("#b8b878")),
        Lakes => (hex("#3f9a5a"), hex("#8fd07a")),
        Mountains => (hex("#5a8a5a"), hex("#9aa88a")),
        Snow => (hex("#cfd8e0"), hex("#ffffff")),
    }
}

/// The colour of the wild lands: the grass of the biome in patches, sand by the water,
/// rock on the slopes and the heights, snow on the peaks.
fn wild_land(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let c = wild_ground(x, z, h, slope);
    // The beaten earth of the villages, the paved square of the town.
    match koru_core::story::settlement_at(decimetres(x, z)) {
        Some(s) => {
            let (cx, cz) = (s.at[0] as f32 / 10.0, s.at[1] as f32 / 10.0);
            let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt() / (s.radius as f32 / 10.0);
            let n = Noise(31).at(x * 0.4, z * 0.4);
            let earth = match s.kind {
                koru_core::story::SettlementKind::Town => mix(hex("#b9b0a0"), hex("#a39a8a"), n),
                _ => mix(hex("#b8996a"), hex("#a88a5e"), n),
            };
            let k = (1.0 - smoothstep(0.55, 0.95, d)) * (0.75 + n * 0.25);
            mix(c, earth, k)
        }
        None => c,
    }
}

fn wild_ground(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let b = koru_core::world::biome(decimetres(x, z)).unwrap_or(koru_core::world::Biome::Plains);
    let patches = Noise(8);
    let p = patches.at(x * 0.15, z * 0.15) * 0.65 + patches.at(x * 0.55, z * 0.55) * 0.35;
    let (low, high) = biome_grass(b);
    let mut c = mix(low, high, p * 0.7);
    c = mix(c, mix(c, hex("#e8ff9a"), 0.3), smoothstep(0.65, 0.82, p));
    // Sand on the shores, dark mud deep under the water.
    c = mix(
        c,
        mix(hex("#d8c89a"), hex("#b8a070"), p),
        1.0 - smoothstep(WATER + 0.2, WATER + 0.7, h),
    );
    c = mix(
        c,
        mix(hex("#3f6a6a"), hex("#557a70"), p),
        1.0 - smoothstep(WATER - 0.9, WATER - 0.2, h),
    );
    // Rock on steep slopes and high up, snow on the peaks.
    let rock = smoothstep(0.3, 0.55, slope).max(smoothstep(14.0, 22.0, h));
    c = mix(c, mix(hex("#8a8a8e"), hex("#b4b0aa"), p), rock);
    let snow =
        smoothstep(20.0, 26.0, h + (p - 0.5) * 4.0).max(if b == koru_core::world::Biome::Snow {
            0.85
        } else {
            0.0
        });
    c = mix(
        c,
        mix(hex("#f4f8ff"), hex("#ffffff"), p),
        snow * (1.0 - smoothstep(0.55, 0.8, slope) * 0.5),
    );
    c[3] = 1.0;
    c
}

/// The colour of the valley: the regions' grass in patches, dirt on the paths, rock on the
/// slopes, snow at the top.
fn valley_land(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let w = weights(x, z);
    let patches = Noise(7);
    let p = patches.at(x * 0.18, z * 0.18) * 0.65 + patches.at(x * 0.6, z * 0.6) * 0.35;
    let mut c = [0.0f32; 4];
    for (r, w) in REGIONS.iter().zip(w) {
        let l = look(r.place);
        let t = (h / l.hills.max(0.1)).clamp(0.0, 1.0);
        let mut rc = mix(l.low, l.high, t * 0.6 + p * 0.4);
        rc = mix(rc, mix(rc, hex("#e8ff9a"), 0.35), smoothstep(0.62, 0.8, p));
        if r.place == PlaceId::Summit && h > 1.2 {
            rc = mix(rc, hex("#ffffff"), smoothstep(1.2, 2.5, h) * 0.8);
        }
        for k in 0..4 {
            c[k] += rc[k] * w;
        }
    }
    // Dirt on the paths, rock on the steep slopes.
    let path = 1.0 - smoothstep(0.9, 2.1, path_distance(x, z) + (p - 0.5) * 0.8);
    c = mix(c, mix(hex("#a5835a"), hex("#c9a878"), p), path * 0.9);
    c = mix(
        c,
        mix(hex("#8a8a86"), hex("#b0aca4"), p),
        smoothstep(0.35, 0.6, slope),
    );
    c[3] = 1.0;
    c
}

/// Whether nothing grows at `(x, z)`: the water of the lake and the river, the tent and
/// the fire of the camp.
pub(crate) fn bare(x: f32, z: f32) -> bool {
    if near_great_koru(x, z, 2.2) {
        return true;
    }
    // The garden of the camp: its bed, and a step around.
    if near_garden(x, z, 0.0) {
        return true;
    }
    if !koru_core::world::in_valley(decimetres(x, z)) {
        return ground_height(x, z) < WATER + 0.05;
    }
    let place = koru_core::world::region_at(decimetres(x, z));
    let c = centre(region(place));
    // In the open world, the river's water is the stream.
    stream_at(x, z).0 < STREAM_HALF + 0.3
        || (place != PlaceId::River && crate::world::bare(place, x - c[0], z - c[1] + 1.0))
}

/// Whether `(x, z)` is on the garden of the camp or within `r` metres around its bed.
pub(crate) fn near_garden(x: f32, z: f32, r: f32) -> bool {
    let [gx, gz] = koru_core::game::GARDEN;
    (x - gx as f32 / 10.0).abs() < 2.4 + r && (z - gz as f32 / 10.0).abs() < 1.4 + r
}

/// Whether `(x, z)` is within `r` metres of the Great Koru, by the camp.
pub(crate) fn near_great_koru(x: f32, z: f32, r: f32) -> bool {
    let [gx, gz] = koru_core::story::GREAT_KORU;
    (x - gx as f32 / 10.0).powi(2) + (z - gz as f32 / 10.0).powi(2) < r * r
}

/// Thick grass around `(x, z)`, within `radius` metres: drawn only near the player, where
/// it is seen up close. Each tuft is always the same, wherever the patch is built from;
/// the tufts shrink towards the edge so that the patch melts into the land, and around
/// the spots in `clear` (the creatures of a battle).
pub fn grass_around(x: f32, z: f32, radius: f32, clear: &[[f32; 2]]) -> Mesh {
    let mut m = Mesh::default();
    let step = 0.36f32;
    let (i0, i1) = (((x - radius) / step) as i32, ((x + radius) / step) as i32);
    let (j0, j1) = (((z - radius) / step) as i32, ((z + radius) / step) as i32);
    let density = Noise(31);
    // Nothing grows on the sand of the arenas.
    let arenas: Vec<[f32; 2]> =
        koru_core::story::settlements_near(decimetres(x, z), (radius * 10.0) as i32 + 200)
            .into_iter()
            .filter(|s| s.kind == koru_core::story::SettlementKind::Arena)
            .map(|s| [s.at[0] as f32 / 10.0, s.at[1] as f32 / 10.0])
            .collect();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let mut noise = Noise(
                (i as i64 as u64).wrapping_mul(0x9E37_79B9)
                    ^ (j as i64 as u64).wrapping_mul(0x85EB_CA6B),
            );
            let px = i as f32 * step + noise.range(-0.16, 0.16);
            let pz = j as f32 * step + noise.range(-0.16, 0.16);
            let d = ((px - x).powi(2) + (pz - z).powi(2)).sqrt();
            if d > radius || arenas.iter().any(|a| (px - a[0]).hypot(pz - a[1]) < 13.6) {
                continue;
            }
            let spot = decimetres(px, pz);
            let wild = koru_core::world::biome(spot);
            let place = koru_core::world::region_at(spot);
            if (wild.is_none() && place == PlaceId::Cave)
                || wild == Some(koru_core::world::Biome::Snow)
            {
                continue;
            }
            let h = ground_height(px, pz);
            let rocky = match wild {
                None => matches!(place, PlaceId::Cliffs | PlaceId::Summit),
                Some(b) => {
                    matches!(
                        b,
                        koru_core::world::Biome::Mountains | koru_core::world::Biome::Hills
                    ) || h > 15.0
                }
            };
            let path = if wild.is_none() {
                path_distance(px, pz)
            } else {
                99.0
            };
            let thick = density.at(px * 0.15, pz * 0.15);
            let chance = if path < 1.4 {
                0.12
            } else if rocky {
                0.3
            } else {
                0.55 + 0.4 * thick
            };
            if noise.rand() > chance || bare(px, pz) {
                continue;
            }
            // Short around the creatures of a battle, so that they stay in sight.
            let open = clear
                .iter()
                .map(|c| ((px - c[0]).powi(2) + (pz - c[1]).powi(2)).sqrt())
                .fold(f32::MAX, f32::min);
            let low = 0.3 + 0.7 * smoothstep(0.9, 2.2, open);
            let (low_c, high_c) = match wild {
                Some(b) => biome_grass(b),
                None => {
                    let l = look(place);
                    (l.low, l.high)
                }
            };
            let edge = 1.0 - smoothstep(radius * 0.7, radius, d);
            let tall = if path < 1.4 { 0.5 } else { 1.0 };
            let base = mix(low_c, hex("#1d5a2a"), 0.5);
            let tip = mix(
                mix(high_c, hex("#b8e86a"), 0.35),
                hex("#e0f080"),
                noise.range(0.0, 0.35),
            );
            crate::nature::grass(
                &mut m,
                [px, h - 0.03, pz],
                noise.range(0.22, 0.46) * edge * tall * low,
                base,
                tip,
                &mut noise,
            );
        }
    }
    m
}

/// The sky of a region, for the engine to draw around the camera, far away: the dome
/// (radius 1, to scale), the sun (facing +Z, to place towards the light) and clouds
/// (around the origin, to place around the camera).
pub struct Sky {
    pub dome: Mesh,
    pub sun: Mesh,
    pub clouds: Mesh,
}

pub fn sky(place: PlaceId) -> Sky {
    sky_at(place, None, 0)
}

/// How long the rain takes to come, or to go (seconds).
pub const SHOWER_EDGE: f32 = 20.0;

/// How many levels of rain the sky is drawn in.
pub const RAIN_STEPS: u8 = 4;

/// The light under the rain (0: none, 1: a full shower): a grey sky, a paler sun, a
/// little less light, the fog closer. Everything stays easy to see.
pub fn rainy(mut env: Environment, rain: f32) -> Environment {
    if rain <= 0.0 {
        return env;
    }
    env.sky_horizon = mix(env.sky_horizon, hex("#a9b4bc"), 0.6 * rain);
    env.sky_top = mix(env.sky_top, hex("#7f8c98"), 0.6 * rain);
    env.fog = mix(env.sky_horizon, env.sky_top, 0.25);
    env.sun = mix(env.sun, hex("#b9c1c8"), 0.5 * rain);
    let dim = 1.0 - 0.12 * rain;
    let a = env.ambient;
    env.ambient = [a[0] * dim, a[1] * dim, a[2] * dim, a[3]];
    env.fog_start *= 1.0 - 0.5 * rain;
    env.fog_end *= 1.0 - 0.3 * rain;
    env
}

/// How many steps of the day the sky is drawn in (the light blends between them).
pub const DAY_STEPS: u8 = 24;

/// How much of the evening glow there is at a step of the day (0: none, 1: the warmest).
/// The day starts in the morning; the evening comes in the last third, then the morning
/// again. Never night: everything stays as easy to see.
pub fn evening(step: u8) -> f32 {
    let f = f32::from(step % DAY_STEPS) / f32::from(DAY_STEPS);
    (std::f32::consts::TAU * (f - 0.75)).cos().max(0.0).powi(3)
}

/// The sky of a region at a step of the day (None: the region's own, untouched).
/// The sky at a step of the day, under `rain` (0 to [`RAIN_STEPS`]).
pub fn sky_at(place: PlaceId, step: Option<u8>, rain: u8) -> Sky {
    let l = look(place);
    let env = match step {
        Some(s) => environment_at(place, s),
        None => environment(place),
    };
    let env = if place == PlaceId::Cave {
        env
    } else {
        rainy(env, f32::from(rain.min(RAIN_STEPS)) / f32::from(RAIN_STEPS))
    };
    let mut noise = Noise(l.seed * 31 + 7);
    let mut clouds = Mesh::default();
    let count = if place == PlaceId::Cave { 4 } else { 14 };
    for i in 0..count {
        let a = i as f32 / count as f32 * std::f32::consts::TAU + noise.range(-0.2, 0.2);
        let r = noise.range(110.0, 150.0);
        let at = [a.cos() * r, noise.range(25.0, 55.0), a.sin() * r];
        let size = noise.range(4.0, 8.0);
        clouds.add(
            &crate::nature::cloud(&mut noise, size),
            Place::at(at).rot([0.0, -a.to_degrees() + 90.0, 0.0]),
        );
    }
    Sky {
        dome: crate::nature::sky_dome(env.sky_horizon, env.sky_top),
        sun: crate::nature::sun(env.sun),
        clouds,
    }
}

/// The light of a region at a step of the day: in the evening, a peach horizon, a
/// lavender sky, a warm and lower sun, a light just a little softer. Under the ground
/// (the cave), the same at every hour.
pub fn environment_at(place: PlaceId, step: u8) -> Environment {
    let mut env = environment(place);
    let e = evening(step);
    if place == PlaceId::Cave || e <= 0.0 {
        return env;
    }
    env.sky_horizon = mix(env.sky_horizon, hex("#ffb27a"), 0.55 * e);
    env.sky_top = mix(env.sky_top, hex("#8a7cc0"), 0.45 * e);
    env.fog = mix(env.sky_horizon, env.sky_top, 0.25);
    env.sun = mix(env.sun, hex("#ffbe6a"), 0.65 * e);
    let soft = 1.0 - 0.06 * e;
    let warm = mix(env.ambient, hex("#d9b3c8"), 0.3 * e);
    env.ambient = [warm[0] * soft, warm[1] * soft, warm[2] * soft, warm[3]];
    // The sun lower over the horizon.
    let d = env.sun_direction;
    env.sun_direction = normalize([d[0], d[1] * (1.0 - 0.35 * e), d[2]]);
    env
}

pub use crate::chunk::{open_world, valley};

/// The light of a region: sky, fog, sun and ambient.
pub fn environment(place: PlaceId) -> Environment {
    let l = look(place);
    Environment {
        sky_top: hex(l.sky_top),
        sky_horizon: hex(l.sky_horizon),
        fog: mix(hex(l.sky_horizon), hex(l.sky_top), 0.25),
        fog_start: 32.0,
        fog_end: if place == PlaceId::Cave { 60.0 } else { 130.0 },
        sun_direction: normalize(l.sun_direction),
        sun: hex(l.sun),
        ambient: hex(l.ambient),
        camera: [0.0, 6.0, -9.0],
        target: [0.0, 0.8, 3.0],
        fov: 50.0,
    }
}

/// The camera while exploring: low behind the player, looking ahead, so that the land
/// rises to the horizon and the sky shows. Returns the eye and the point looked at.
pub fn follow_camera(player: V3) -> (V3, V3) {
    follow_camera_around(player, 0.0)
}

/// The camera behind the player, turned `yaw` degrees around them (0: looking along +Z).
pub fn follow_camera_around(player: V3, yaw: f32) -> (V3, V3) {
    orbit_camera(player, yaw, CAMERA_PITCH, CAMERA_DISTANCE)
}

/// How far down the camera looks at the character at first (degrees), and the range the
/// player can tilt it in.
pub const CAMERA_PITCH: f32 = 20.0;
pub const CAMERA_PITCHES: (f32, f32) = (6.0, 62.0);
/// How far the camera is from the character at first (metres), and the range of the zoom.
pub const CAMERA_DISTANCE: f32 = 5.8;
pub const CAMERA_DISTANCES: (f32, f32) = (3.2, 13.0);

/// The camera around the player: turned `yaw` degrees (0: looking along +Z), looking down
/// `pitch` degrees, `distance` metres away. A hill between them brings it closer, so the
/// character is never hidden; it never goes under the land.
pub fn orbit_camera(player: V3, yaw: f32, pitch: f32, distance: f32) -> (V3, V3) {
    let (s, c) = yaw.to_radians().sin_cos();
    let (ps, pc) = pitch.to_radians().sin_cos();
    let pivot = [player[0], player[1] + 1.2, player[2]];
    let at = |d: f32| {
        [
            pivot[0] - s * pc * d,
            pivot[1] + ps * d,
            pivot[2] - c * pc * d,
        ]
    };
    let mut d = distance;
    const SAMPLES: u8 = 16;
    for k in 1..=SAMPLES {
        let dk = distance * f32::from(k) / f32::from(SAMPLES);
        let p = at(dk);
        if p[1] < ground_height(p[0], p[2]) + 0.45 {
            d = (dk - distance / f32::from(SAMPLES)).max(2.4).min(distance);
            break;
        }
    }
    let mut eye = at(d);
    eye[1] = eye[1].max(ground_height(eye[0], eye[2]) + 0.9);
    // Just ahead of the character, a little low: it stands above the middle of the
    // screen, clear of the joystick and the buttons at the bottom.
    let ahead = 1.2 * pc * pc;
    (
        eye,
        [
            player[0] + s * ahead,
            player[1] + 0.5,
            player[2] + c * ahead,
        ],
    )
}

/// The vertical field of view for a screen of this width / height: wider on a phone held
/// upright, so that the sides of the scene are not cut off.
pub fn field_of_view(aspect: f32) -> f32 {
    if aspect >= 1.0 {
        50.0
    } else {
        let half = (28.0f32.to_radians().tan() / aspect).atan();
        (2.0 * half.to_degrees()).clamp(50.0, 68.0)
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
    /// The prologue: where Koruval lies wounded (it does not follow the player yet).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wounded: Option<V3>,
    pub wilds: Vec<Walker>,
    pub loot: Vec<Thing>,
    /// Where the battle takes place, the ally's spot, the wild creature and the camera.
    pub battle: Option<OpenBattle>,
    /// What the player rides, if anything (`horse`, `bike`, `motorbike`, `quad`): the
    /// team is then out of sight.
    pub riding: Option<&'static str>,
    /// The mounts that wait to be found (`bike`, `motorbike`, `quad`) and where, the
    /// nearer ones only.
    pub parked: Vec<(&'static str, V3)>,
    /// It rains (the game decides, see [`Game::raining`]).
    pub rain: bool,
    /// A rainbow shines, after the shower ([`Game::rainbow`]).
    pub rainbow: bool,
    /// The garden of the camp, when the player is near enough to see it: where its bed
    /// lies, and each berry growing there (where, how far grown from 0 to 2, which berry
    /// as its place in [`koru_core::game::SEEDS`]).
    pub garden: Option<Garden>,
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
    // Outside battles, only the creatures that are not put away follow the player; in a
    // battle the whole team is there.
    let wounded = matches!(
        game.story.prologue,
        koru_core::story::Prologue::Glow | koru_core::story::Prologue::Care
    )
    .then(|| on_ground(koru_core::story::WOUNDED));
    let team = game
        .team
        .iter()
        .filter(|c| wounded.is_none() && (game.battle.is_some() || !c.stowed))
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
        let len = (dx * dx + dz * dz).sqrt();
        // On the very same spot, the battle is framed from the south.
        let (ux, uz) = if len < 0.05 {
            (0.0, 1.0)
        } else {
            (dx / len, dz / len)
        };
        let ally = [at[0] + ux * 2.9, 0.0, at[2] + uz * 2.9];
        let ally = [ally[0], ground_height(ally[0], ally[2]), ally[2]];
        // The camera low behind the ally, over its shoulder: the wild creature in the
        // middle, the sky behind it. On a lake, the battle is on the water: the camera and
        // what it looks at stay above the surface, where the creatures swim.
        let (cx, cz) = (at[0] + ux * 5.6 - uz * 1.5, at[2] + uz * 5.6 + ux * 1.5);
        let level = |p: V3| water_surface(p[0], p[2]).map_or(p[1], |w| w.max(p[1]));
        let middle = level(at);
        let camera = [
            cx,
            middle
                .max(level(ally))
                .max(level([cx, ground_height(cx, cz), cz]))
                + 1.65,
            cz,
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
            target: [at[0] + ux * 1.1, middle + 0.62, at[2] + uz * 1.1],
        }
    });
    OpenStage {
        place: game.place,
        player,
        team,
        wounded,
        wilds,
        loot,
        battle,
        riding: game.riding.map(|m| m.key()),
        parked: koru_core::data::Mount::ALL
            .into_iter()
            .filter(|m| !game.mounts.contains(m))
            .filter_map(|m| Some((m.key(), koru_core::story::parked(m)?)))
            .filter(|(_, at)| koru_core::world::distance(*at, game.position) < 2500)
            .map(|(k, at)| (k, on_ground(at)))
            .collect(),
        rain: game.raining(),
        rainbow: game.rainbow(),
        garden: garden(game),
    }
}

/// The garden of the camp as drawn: where its bed lies, and each berry growing there
/// (where, how far grown from 0 to 2, which berry as its place in `SEEDS`).
pub type Garden = (V3, Vec<(V3, u8, usize)>);

/// The garden of the camp as it is drawn, when the player is within 60 m.
fn garden(game: &Game) -> Option<Garden> {
    use koru_core::game::{GARDEN, SEEDS};
    if koru_core::world::distance(game.position, GARDEN) > 600 {
        return None;
    }
    let bed = on_ground(GARDEN);
    let plants = game
        .garden
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let x = bed[0] + (i as f32 - 1.0) * 0.9;
            let at = [x, ground_height(x, bed[2]), bed[2]];
            let growth = p.growth(game.walked);
            let stage = if growth >= 100 {
                2
            } else {
                u8::from(growth >= 40)
            };
            let seed = SEEDS.iter().position(|s| *s == p.item).unwrap_or(0);
            (at, stage, seed)
        })
        .collect();
    Some((bed, plants))
}

/// The bed of the garden: dark soil in a frame of logs, three rows.
pub fn garden_bed() -> Model {
    let mut m = Mesh::default();
    m.add(
        &Mesh::ellipsoid([1.55, 0.09, 0.55], hex("#6b4a32"), 16),
        Place::at([0.0, 0.0, 0.0]),
    );
    for row in [-0.9f32, 0.0, 0.9] {
        m.add(
            &Mesh::ellipsoid([0.3, 0.06, 0.32], hex("#5a3d29"), 10),
            Place::at([row, 0.06, 0.0]),
        );
    }
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::tube(
                &[[-1.7, 0.08, side * 0.62], [1.7, 0.08, side * 0.62]],
                |_| 0.08,
                |_| hex("#9a6b43"),
                8,
            ),
            Place::at([0.0; 3]),
        );
    }
    Model {
        parts: vec![Part::fixed("buildings", m)],
        environment: None,
    }
}

/// A berry growing in the garden: a sprout (0), a small bush (1), then ripe with its
/// berries (2), in the colour of the berry (`seed`: its place in `SEEDS`).
pub fn garden_plant(stage: u8, seed: usize) -> Model {
    let berry = [hex("#ff6b8b"), hex("#ffd45c"), hex("#ff7a3a")][seed.min(2)];
    let green = hex("#4fb36a");
    let mut m = Mesh::default();
    match stage {
        0 => {
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::ellipsoid([0.09, 0.025, 0.05], green, 8),
                    Place::at([side * 0.07, 0.14, 0.0]).rot([0.0, 0.0, side * 25.0]),
                );
            }
            m.add(
                &Mesh::frustum(0.015, 0.012, 0.14, green, green, 6),
                Place::at([0.0; 3]),
            );
        }
        _ => {
            let size = if stage == 1 { 0.28 } else { 0.42 };
            let mut noise = crate::world::Noise(17 + u64::from(stage));
            m.add(
                &crate::nature::bush(size, green, false, &mut noise),
                Place::at([0.0; 3]),
            );
            if stage >= 2 {
                for i in 0..7 {
                    let a = i as f32 / 7.0 * std::f32::consts::TAU;
                    m.add(
                        &Mesh::sphere(0.05, berry, 8),
                        Place::at([
                            a.cos() * size * 0.6,
                            size * (0.5 + 0.06 * (i % 3) as f32),
                            a.sin() * size * 0.6,
                        ]),
                    );
                }
            }
        }
    }
    Model {
        parts: vec![Part::fixed("fern", m)],
        environment: None,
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
        AwakeningSeed => {
            // A golden seed in a curl of leaf, glowing softly.
            m.add(
                &Mesh::ellipsoid([0.08, 0.12, 0.08], crate::mesh::glow(hex("#ffd86b")), 12),
                Place::at([0.0, 0.14, 0.0]),
            );
            m.add(
                &Mesh::ellipsoid([0.04, 0.05, 0.02], crate::mesh::glow(hex("#fff6c8")), 8),
                Place::at([-0.03, 0.18, -0.07]),
            );
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::ellipsoid([0.12, 0.02, 0.06], hex("#5fae5a"), 10),
                    Place::at([side * 0.1, 0.05, 0.0]).rot([0.0, 0.0, side * 20.0]),
                );
            }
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
    fn a_battle_in_a_lake_is_fought_on_the_water() {
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| koru_core::world::deep_water(*p))
            .expect("a lake");
        let mut game = Game::new(3);
        game.position = lake;
        game.apply(koru_core::Command::Dive).unwrap();
        let b = open_stage(&game).battle.expect("a battle");
        let w = water_surface(b.wild.at[0], b.wild.at[2]).expect("water");
        assert!(b.wild.at[1] < w - 0.5, "the bed is deep");
        assert!(
            b.target[1] > w && b.camera[1] > w + 1.2,
            "{:?} {:?}",
            b.target,
            b.camera
        );
    }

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
        assert!(world.parts.iter().filter(|p| p.name == "props").count() > 20);
        // Lush, but light enough for a phone: the engines keep the valley and a few chunks.
        let v = crate::chunk::valley().vertex_count();
        assert!((10_000..600_000).contains(&v), "{v} vertices in the valley");
        let near = crate::chunk::chunks_around(0.0, 33.0, 60.0);
        let v: usize = near
            .iter()
            .map(|&(x, z)| crate::chunk::chunk(x, z).vertex_count())
            .sum();
        // (With the lighter copy of the props for far away: about a tenth more.)
        assert!((20_000..1_650_000).contains(&v), "{v} vertices nearby");
        // The land is the same shade on both sides of a chunk's edge: the props of the
        // neighbours shade it too (at the camp, in the valley and in the wild lands).
        for (a, b) in [
            ((-1, 0), (0, 0)),
            ((0, -1), (0, 0)),
            ((5, 3), (6, 3)),
            ((5, 3), (5, 4)),
        ] {
            let (ma, mb) = (crate::chunk::chunk(a.0, a.1), crate::chunk::chunk(b.0, b.1));
            let (la, lb) = (&ma.parts[0].mesh, &mb.parts[0].mesh);
            let mut shared = 0;
            for (k, p) in la.positions.iter().enumerate() {
                if let Some(q) = lb.positions.iter().position(|q| q == p) {
                    assert_eq!(la.colors[k], lb.colors[q], "{a:?} and {b:?} at {p:?}");
                    shared += 1;
                }
            }
            assert_eq!(shared, crate::chunk::CHUNK as usize + 1);
        }
        let mut game = Game::new(3);
        let s = open_stage(&game);
        assert_eq!(s.team.len(), 1);
        // Put away, a creature does not follow through the world.
        game.team[0].stowed = true;
        assert!(open_stage(&game).team.is_empty());
        game.team[0].stowed = false;
        assert!(s.wilds.len() >= 6 && !s.loot.is_empty());
        assert!(s.battle.is_none());
        assert_eq!(
            decimetres(metres([123, -45])[0], metres([123, -45])[1]),
            [123, -45]
        );
    }
    #[test]
    fn the_grass_around_the_player_is_thick_stable_and_clears_for_battles() {
        let a = grass_around(0.0, 33.0, 6.0, &[]);
        assert!(a.positions.len() > 2000);
        // The same tufts, wherever the patch is built from (away from its fading edge).
        let b = grass_around(0.5, 33.0, 6.0, &[]);
        let middle: Vec<_> = a
            .positions
            .iter()
            .filter(|p| (p[0] - 0.25).abs() < 2.0 && (p[2] - 33.0).abs() < 2.0)
            .collect();
        assert!(middle.len() > 100);
        assert!(middle.iter().all(|p| b.positions.contains(p)));
        // Shorter around the creatures of a battle.
        let top = |m: &Mesh| {
            m.positions
                .iter()
                .filter(|p| p[0].abs() < 0.5 && (p[2] - 33.0).abs() < 0.5)
                .map(|p| p[1] - ground_height(p[0], p[2]))
                .fold(0.0f32, f32::max)
        };
        let cleared = grass_around(0.0, 33.0, 6.0, &[[0.0, 33.0]]);
        assert!(top(&cleared) < top(&a));
    }
    #[test]
    fn the_stream_runs_downhill_in_its_bed_between_banks_and_crosses_no_path() {
        let line = stream();
        assert!(line.windows(2).all(|w| w[1].1 <= w[0].1));
        for (i, (p, level)) in line.iter().enumerate() {
            assert!(ground_height(p[0], p[1]) < level - 0.2, "bed {i}");
            assert!(path_distance(p[0], p[1]) > STREAM_HALF + 3.0, "path {i}");
            // The banks, on both sides, stand above the water.
            let next = line[(i + 1).min(line.len() - 1)].0;
            let prev = line[i.saturating_sub(1)].0;
            let (dx, dz) = (next[0] - prev[0], next[1] - prev[1]);
            let len = (dx * dx + dz * dz).sqrt();
            for side in [-1.0, 1.0] {
                let k = side * (STREAM_HALF + 1.4) / len;
                let (x, z) = (p[0] - dz * k, p[1] + dx * k);
                if stream_at(x, z).0 > STREAM_HALF + 1.2 {
                    assert!(ground_height(x, z) > *level, "bank {i}");
                }
            }
        }
        // The hearts of the regions stay flat, away from the stream.
        for r in &REGIONS {
            let c = centre(r);
            assert!(stream_at(c[0], c[1]).0 > STREAM_HALF + 3.0, "{:?}", r.place);
        }
        assert!(stream_water().positions.len() > 100);
        // The pond of the lake: dug under its water, which the place draws there.
        let ([px, pz], radius, level) = koru_core::world::POND;
        let heart = metres(region(PlaceId::Lake).center);
        assert_eq!([heart[0], heart[1] + 8.5], [px, pz]);
        assert!(ground_height(px, pz) < level - 0.4);
        assert_eq!(water_surface(px, pz), Some(level));
        assert!(ground_height(px - radius - 0.5, pz) > level);
        assert_eq!(water_surface(px - radius - 1.0, pz), None);
    }
}
