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

/// The stream of the east, from upstream to downstream: from a spring under the cliffs,
/// past the river's heart (never across a path), down to a pond in the south.
const STREAM: [[f32; 2]; 8] = [
    [46.0, 100.0],
    [44.0, 86.0],
    [39.5, 72.0],
    [37.0, 60.0],
    [38.0, 46.0],
    [42.0, 32.0],
    [46.5, 19.0],
    [48.0, 11.0],
];

/// Half the width of the stream's water (metres).
pub const STREAM_HALF: f32 = 1.7;

/// The stream as a smooth line, with the height of its water at each point: never higher
/// downstream than upstream.
pub(crate) fn stream() -> &'static [([f32; 2], f32)] {
    static LINE: std::sync::OnceLock<Vec<([f32; 2], f32)>> = std::sync::OnceLock::new();
    LINE.get_or_init(|| {
        let mut points = Vec::new();
        let n = STREAM.len();
        for i in 0..n - 1 {
            let p0 = STREAM[i.saturating_sub(1)];
            let (p1, p2) = (STREAM[i], STREAM[i + 1]);
            let p3 = STREAM[(i + 2).min(n - 1)];
            for k in 0..8 {
                let t = k as f32 / 8.0;
                let (t2, t3) = (t * t, t * t * t);
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                        + (3.0 * b - a - 3.0 * c + d) * t3)
                };
                points.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
            }
        }
        points.push(STREAM[n - 1]);
        let mut level = f32::MAX;
        points
            .into_iter()
            .map(|p| {
                level = level.min(land_height(p[0], p[1]) - 0.35);
                (p, level)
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

/// The height of the land at `(x, z)` (metres), with the bed and the banks of the stream
/// dug in it: see [`land_height`].
pub fn ground_height(x: f32, z: f32) -> f32 {
    let h = land_height(x, z);
    let (d, level) = stream_at(x, z);
    // The pools at both ends are wider.
    let (first, last) = (STREAM[0], STREAM[STREAM.len() - 1]);
    let end = [first, last]
        .iter()
        .map(|e| ((x - e[0]).powi(2) + (z - e[1]).powi(2)).sqrt())
        .fold(f32::MAX, f32::min);
    let half = STREAM_HALF + 1.6 * (1.0 - smoothstep(1.0, 4.0, end));
    if d > half + 3.0 {
        return h;
    }
    let bed = level - 0.5;
    let bank = h.max(level + 0.12);
    let t = smoothstep(half - 0.6, half + 1.2, d);
    let shaped = bed + (bank - bed) * t;
    // Back to the land around, softly.
    let k = smoothstep(half + 1.5, half + 3.0, d);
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
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let edge = (x - min[0]).min(max[0] - x).min(z - min[1]).min(max[1] - z);
    let walls = (1.0 - smoothstep(0.0, 8.0, edge)) * 6.0;
    (1.0 - flat) * hills * (0.35 + n) * 1.4 + n * 0.15 - 0.08 + walls
}

/// The colour of the land: the regions' grass in patches, dirt on the paths, rock on the
/// slopes, snow at the top.
fn land(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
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

/// The heights of the land, one per metre over the whole world.
struct Heights {
    min: [f32; 2],
    nx: usize,
    nz: usize,
    h: Vec<f32>,
}

impl Heights {
    fn new() -> Heights {
        let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
        let nx = (max[0] - min[0]).ceil() as usize + 1;
        let nz = (max[1] - min[1]).ceil() as usize + 1;
        let mut h = Vec::with_capacity(nx * nz);
        for i in 0..nx {
            for j in 0..nz {
                h.push(ground_height(min[0] + i as f32, min[1] + j as f32));
            }
        }
        Heights { min, nx, nz, h }
    }

    fn get(&self, i: usize, j: usize) -> f32 {
        self.h[i.min(self.nx - 1) * self.nz + j.min(self.nz - 1)]
    }

    /// The height at `(x, z)`, between the four nearest metres.
    fn at(&self, x: f32, z: f32) -> f32 {
        let fx = (x - self.min[0]).clamp(0.0, (self.nx - 1) as f32);
        let fz = (z - self.min[1]).clamp(0.0, (self.nz - 1) as f32);
        let (i, j) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let a = self.get(i, j) * (1.0 - tx) + self.get(i + 1, j) * tx;
        let b = self.get(i, j + 1) * (1.0 - tx) + self.get(i + 1, j + 1) * tx;
        a * (1.0 - tz) + b * tz
    }
}

/// Soft shadows of the props on the land, one value per metre: every vertex of a prop
/// standing above the ground darkens the spot where its shadow falls, then the whole is
/// blurred. Trees leave a pool of shade, rocks a little contact shadow.
fn shadows(heights: &Heights, props: &[&Mesh]) -> Vec<f32> {
    let (nx, nz) = (heights.nx, heights.nz);
    let mut v = vec![0.0f32; nx * nz];
    // A high sun, a little from the front: shadows fall behind and to the side.
    let sun = normalize([-0.35, -0.85, 0.4]);
    for p in props.iter().flat_map(|m| &m.positions) {
        let above = p[1] - heights.at(p[0], p[2]);
        if above < 0.08 {
            continue;
        }
        let k = above / -sun[1];
        let (x, z) = (p[0] + sun[0] * k, p[2] + sun[2] * k);
        let fx = x - heights.min[0];
        let fz = z - heights.min[1];
        if fx < 0.0 || fz < 0.0 {
            continue;
        }
        let (i, j) = (fx.round() as usize, fz.round() as usize);
        if i < nx && j < nz {
            v[i * nz + j] += 1.0;
        }
    }
    for _ in 0..2 {
        let mut out = vec![0.0f32; nx * nz];
        for i in 0..nx {
            for j in 0..nz {
                let mut sum = 0.0;
                let mut n = 0.0;
                for di in -1i32..=1 {
                    for dj in -1i32..=1 {
                        let (a, b) = (i as i32 + di, j as i32 + dj);
                        if a >= 0 && b >= 0 && (a as usize) < nx && (b as usize) < nz {
                            sum += v[a as usize * nz + b as usize];
                            n += 1.0;
                        }
                    }
                }
                out[i * nz + j] = sum / n;
            }
        }
        v = out;
    }
    v.iter().map(|s| 1.0 - (-s * 0.035).exp()).collect()
}

/// The land of the whole world: a smooth surface, one vertex per metre, darker in the
/// shade of the props.
fn terrain(heights: &Heights, shade: &[f32]) -> Mesh {
    let (nx, nz) = (heights.nx, heights.nz);
    let mut m = Mesh::default();
    for i in 0..nx {
        for j in 0..nz {
            let (x, z) = (heights.min[0] + i as f32, heights.min[1] + j as f32);
            let h = heights.get(i, j);
            let dx = (heights.get(i + 1, j) - heights.get(i.saturating_sub(1), j)) / 2.0;
            let dz = (heights.get(i, j + 1) - heights.get(i, j.saturating_sub(1))) / 2.0;
            let n = normalize([-dx, 1.0, -dz]);
            let mut c = land(x, z, h, 1.0 - n[1]);
            // In the shade: darker, a little bluer.
            let s = shade[i * nz + j] * 0.5;
            c = [
                c[0] * (1.0 - s),
                c[1] * (1.0 - s * 0.9),
                c[2] * (1.0 - s * 0.6),
                1.0,
            ];
            m.positions.push([x, h, z]);
            m.normals.push(n);
            m.colors.push(c);
        }
    }
    let row = nz as u32;
    for i in 0..nx as u32 - 1 {
        for j in 0..row - 1 {
            let a = i * row + j;
            // Facing up: cross(b - a, c - a) points up.
            m.indices
                .extend([a, a + 1, a + row, a + row, a + 1, a + row + 1]);
        }
    }
    m
}

/// Whether nothing grows at `(x, z)`: the water of the lake and the river, the tent and
/// the fire of the camp.
fn bare(x: f32, z: f32) -> bool {
    let place = koru_core::world::region_at(decimetres(x, z));
    let c = centre(region(place));
    // In the open world, the river's water is the stream.
    stream_at(x, z).0 < STREAM_HALF + 0.3
        || (place != PlaceId::River && crate::world::bare(place, x - c[0], z - c[1] + 1.0))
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
    for i in i0..=i1 {
        for j in j0..=j1 {
            let mut noise = Noise(
                (i as i64 as u64).wrapping_mul(0x9E37_79B9)
                    ^ (j as i64 as u64).wrapping_mul(0x85EB_CA6B),
            );
            let px = i as f32 * step + noise.range(-0.16, 0.16);
            let pz = j as f32 * step + noise.range(-0.16, 0.16);
            let d = ((px - x).powi(2) + (pz - z).powi(2)).sqrt();
            if d > radius {
                continue;
            }
            let place = koru_core::world::region_at(decimetres(px, pz));
            if place == PlaceId::Cave {
                continue;
            }
            let rocky = matches!(place, PlaceId::Cliffs | PlaceId::Summit);
            let path = path_distance(px, pz);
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
            let l = look(place);
            let edge = 1.0 - smoothstep(radius * 0.7, radius, d);
            let tall = if path < 1.4 { 0.5 } else { 1.0 };
            let base = mix(l.low, hex("#1d5a2a"), 0.5);
            let tip = mix(
                mix(l.high, hex("#b8e86a"), 0.35),
                hex("#e0f080"),
                noise.range(0.0, 0.35),
            );
            crate::nature::grass(
                &mut m,
                [px, ground_height(px, pz) - 0.03, pz],
                noise.range(0.22, 0.46) * edge * tall * low,
                base,
                tip,
                &mut noise,
            );
        }
    }
    m
}

/// Meshes sorted in square chunks of the world, so that the engine draws only the ones
/// near the camera.
struct Chunks {
    map: std::collections::BTreeMap<(i32, i32), Mesh>,
}

const CHUNK: f32 = 24.0;

impl Chunks {
    fn new() -> Chunks {
        Chunks {
            map: Default::default(),
        }
    }

    /// The chunk where `p` stands.
    fn at(&mut self, p: V3) -> &mut Mesh {
        let key = ((p[0] / CHUNK).floor() as i32, (p[2] / CHUNK).floor() as i32);
        self.map.entry(key).or_default()
    }

    fn add(&mut self, m: &Mesh, place: Place) {
        self.at(place.at).add(m, place);
    }

    fn parts(self, name: &'static str) -> Vec<Part> {
        self.map
            .into_values()
            .filter(|m| !m.positions.is_empty())
            .map(|m| Part::fixed(name, m))
            .collect()
    }
}

/// The small things people left and the paths' furniture: a signpost where each path
/// leaves a region's heart, lanterns along the paths (they glow at night), a fence along
/// the way from the camp to the meadow, stepping stones across the stream.
fn details(props: &mut Chunks) {
    use crate::nature::*;
    let mut noise = Noise(4711);
    let yaw_to = |dx: f32, dz: f32| (-dx).atan2(-dz).to_degrees();
    for p in &koru_core::data::PLACES {
        let a = centre(region(p.id));
        for n in p.neighbors {
            let b = centre(region(*n));
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let len = (dx * dx + dz * dz).sqrt();
            let (ux, uz) = (dx / len, dz / len);
            let (sx, sz) = (-uz, ux);
            // The signpost, beside the path, facing it.
            let at = [a[0] + ux * 5.0 + sx * 1.8, a[1] + uz * 5.0 + sz * 1.8];
            props.add(
                &signpost(),
                Place::at([at[0], ground_height(at[0], at[1]) - 0.05, at[1]]).rot([
                    0.0,
                    yaw_to(-sx, -sz),
                    0.0,
                ]),
            );
            // Lanterns from this end to the middle, one side then the other.
            let mut d = 9.0;
            let mut side = 1.0;
            while d < len / 2.0 {
                let at = [
                    a[0] + ux * d + sx * 2.2 * side,
                    a[1] + uz * d + sz * 2.2 * side,
                ];
                // Its arm reaches over the path.
                let (tx, tz) = (-sx * side, -sz * side);
                props.add(
                    &lantern_post(),
                    Place::at([at[0], ground_height(at[0], at[1]) - 0.05, at[1]]).rot([
                        0.0,
                        (-tz).atan2(tx).to_degrees(),
                        0.0,
                    ]),
                );
                d += 11.0;
                side = -side;
            }
        }
    }
    // The fence along the way from the camp to the meadow, with gaps.
    let (camp, meadow) = (
        centre(region(PlaceId::Camp)),
        centre(region(PlaceId::Meadow)),
    );
    let mut z = camp[1] + 7.0;
    while z < meadow[1] - 8.0 {
        for side in [-1.0f32, 1.0] {
            if noise.rand() < 0.75 {
                let x = camp[0] + side * 2.9;
                props.add(
                    &fence(3.4, &mut noise),
                    Place::at([x, ground_height(x, z), z]).rot([0.0, -90.0, 0.0]),
                );
            }
        }
        z += 3.6;
    }
    // Stepping stones across the stream.
    let line = stream();
    for i in [14usize, 33, 47] {
        let (p, level) = line[i.min(line.len() - 1)];
        let q = line[(i + 1).min(line.len() - 1)].0;
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let len = (dx * dx + dz * dz).sqrt().max(1e-3);
        let (sx, sz) = (-dz / len, dx / len);
        for k in [-1.5f32, -0.5, 0.5, 1.5] {
            let stone = mix(hex("#8a95a5"), hex("#b0b8c0"), noise.rand());
            props.add(
                &mossy_rock(0.3, stone),
                Place::at([p[0] + sx * k, level - 0.04, p[1] + sz * k])
                    .rot([0.0, noise.range(0.0, 360.0), 0.0])
                    .scale([1.0, 0.45, 1.0]),
            );
        }
    }
}

/// The vegetation of the whole land, away from the paths and the water: grass everywhere,
/// forests where a slow noise says so (broadleaf trees, birches, pines, trees in bloom or
/// bearing fruit, with bushes, ferns and mushrooms underneath), flowers along the paths
/// and in whole meadows, reeds on the banks and lilies on the lake; butterflies, as
/// moving parts.
fn cover() -> (Chunks, Chunks, Vec<Part>) {
    use crate::nature::*;
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let mut noise = Noise(2026);
    let density = Noise(31);
    let woods = Noise(57);
    let blooms = Noise(91);
    let mut grassy = Chunks::new();
    let mut props = Chunks::new();
    let mut parts = Vec::new();
    let petals = [
        hex("#ffd45c"),
        hex("#ff8a9c"),
        hex("#c4b2ff"),
        hex("#ffffff"),
        hex("#7cc7ff"),
        hex("#ff9a5a"),
    ];
    let step = 1.0f32;
    let mut x = min[0] + 2.0;
    while x < max[0] - 2.0 {
        let mut z = min[1] + 2.0;
        while z < max[1] - 2.0 {
            let (px, pz) = (x + noise.range(-0.45, 0.45), z + noise.range(-0.45, 0.45));
            z += step;
            let path = path_distance(px, pz);
            let place = koru_core::world::region_at(decimetres(px, pz));
            let c = centre(region(place));
            let h = ground_height(px, pz);
            let at = [px, h - 0.02, pz];
            // The water: lilies on it, reeds on its banks.
            let stream = stream_at(px, pz).0;
            let bank = if place == PlaceId::River {
                None
            } else {
                crate::world::shore(place, px - c[0], pz - c[1] + 1.0)
            };
            let bank = bank.or_else(|| {
                (stream > STREAM_HALF + 0.2 && stream < STREAM_HALF + 1.6).then_some(false)
            });
            match bank {
                Some(true) => {
                    if noise.rand() < 0.07 {
                        props.add(
                            &lily(&mut noise),
                            Place::at([px, 0.47, pz]).rot([0.0, noise.range(0.0, 360.0), 0.0]),
                        );
                    }
                    continue;
                }
                Some(false) if noise.rand() < 0.45 && path > 1.4 => {
                    reeds(props.at(at), at, &mut noise);
                }
                _ => {}
            }
            if path < 1.6 || bare(px, pz) {
                // Pebbles lining the paths.
                if (1.2..1.6).contains(&path) && noise.rand() < 0.3 && place != PlaceId::Cave {
                    let stone = mix(hex("#9a958c"), hex("#c8c2b4"), noise.rand());
                    props.add(
                        &mossy_rock(noise.range(0.05, 0.11), stone),
                        Place::at(at).rot([0.0, noise.range(0.0, 360.0), 0.0]),
                    );
                }
                continue;
            }
            let l = look(place);
            let d = density.at(px * 0.15, pz * 0.15);
            let wet = matches!(place, PlaceId::Lake | PlaceId::River);
            let rocky = matches!(place, PlaceId::Cave | PlaceId::Cliffs | PlaceId::Summit);
            if place == PlaceId::Cave {
                if noise.rand() < 0.05 {
                    props.add(
                        &mossy_rock(noise.range(0.3, 0.9), hex("#5a5f73")),
                        Place::at(at),
                    );
                }
                continue;
            }
            let from_heart = ((px - c[0]).powi(2) + (pz - c[1]).powi(2)).sqrt();
            // Grass nearly everywhere, thinner on the rocks.
            let roll = noise.rand();
            if roll < 0.8 * d + 0.35 && !(rocky && roll > 0.4) {
                let base = mix(l.low, hex("#1d5a2a"), 0.45);
                let tip = mix(l.high, hex("#b8e86a"), 0.35);
                let tuft = grassy.at(at);
                grass(tuft, at, noise.range(0.28, 0.5), base, tip, &mut noise);
            }
            let forest =
                woods.at(px * 0.045, pz * 0.045) * 0.75 + woods.at(px * 0.14, pz * 0.14) * 0.25;
            let wild = path > 3.5 && from_heart > 8.0;
            let roll = noise.rand();
            let spin = Place::at(at).rot([0.0, noise.range(0.0, 360.0), 0.0]);
            if wild && forest > 0.5 {
                // The woods.
                if roll < 0.11 {
                    let kind = noise.rand();
                    let height = noise.range(2.2, 3.6);
                    let mesh = match place {
                        PlaceId::Cliffs | PlaceId::Summit | PlaceId::Lake => {
                            if kind < 0.8 {
                                pine(noise.range(3.5, 6.0), &mut noise)
                            } else {
                                birch(height + 0.6, &mut noise)
                            }
                        }
                        PlaceId::Grove => {
                            if kind < 0.55 {
                                tree_detail(
                                    height + 0.4,
                                    mix(hex("#2f8a55"), l.high, 0.2),
                                    &mut noise,
                                    8,
                                )
                            } else if kind < 0.75 {
                                birch(height + 0.8, &mut noise)
                            } else {
                                pine(noise.range(4.0, 6.5), &mut noise)
                            }
                        }
                        PlaceId::River => {
                            if kind < 0.4 {
                                birch(height + 0.6, &mut noise)
                            } else if kind < 0.8 {
                                tree_detail(height, mix(hex("#3fa86a"), l.high, 0.3), &mut noise, 8)
                            } else {
                                pine(noise.range(3.5, 5.5), &mut noise)
                            }
                        }
                        _ => {
                            if kind < 0.5 {
                                tree_detail(
                                    height,
                                    mix(hex("#3fa86a"), l.high, 0.35),
                                    &mut noise,
                                    8,
                                )
                            } else if kind < 0.72 {
                                birch(height + 0.6, &mut noise)
                            } else if kind < 0.86 {
                                blossom(height - 0.3, &mut noise, false)
                            } else {
                                blossom(height - 0.3, &mut noise, true)
                            }
                        }
                    };
                    props.add(&mesh, spin);
                } else if roll < 0.24 && !rocky {
                    if (wet || place == PlaceId::Grove) && noise.rand() < 0.5 {
                        props.add(&fern_clump(noise.range(0.6, 1.0), &mut noise), spin);
                    } else {
                        let color = mix(l.low, hex("#2f7a4f"), 0.4);
                        let berries = noise.rand() < 0.25;
                        props.add(
                            &bush(noise.range(0.45, 0.85), color, berries, &mut noise),
                            spin,
                        );
                    }
                } else if roll < 0.28 {
                    if wet || place == PlaceId::Grove {
                        props.add(&mushroom(noise.range(0.2, 0.4)), Place::at(at));
                    } else {
                        props.add(&mossy_rock(noise.range(0.15, 0.4), hex("#8a95a5")), spin);
                    }
                } else if roll < 0.295 {
                    props.add(&stump(noise.range(0.7, 1.1)), spin);
                } else if roll < 0.305 {
                    props.add(&fallen_log(noise.range(1.6, 2.8)), spin);
                }
                continue;
            }
            if !rocky && path < 3.0 {
                // Along the paths: a border of flowers and a few bushes.
                if roll < 0.2 {
                    let color = petals[(noise.rand() * 6.0) as usize % 6];
                    small_flowers(props.at(at), at, color, &mut noise);
                } else if roll < 0.23 {
                    let color = mix(l.low, hex("#2f7a4f"), 0.4);
                    let berries = noise.rand() < 0.3;
                    props.add(
                        &bush(noise.range(0.35, 0.6), color, berries, &mut noise),
                        spin,
                    );
                }
                continue;
            }
            let meadow = blooms.at(px * 0.08, pz * 0.08);
            if !rocky && meadow > 0.52 && roll < 0.45 {
                // A meadow in bloom, mostly of one colour.
                let main = petals[((meadow * 37.0) as usize) % 6];
                let color = if noise.rand() < 0.75 {
                    main
                } else {
                    hex("#ffffff")
                };
                small_flowers(props.at(at), at, color, &mut noise);
            } else if roll < 0.04 && !rocky {
                let color = petals[(noise.rand() * 6.0) as usize % 6];
                flowers(props.at(at), at, color, &mut noise);
            } else if roll < 0.055 {
                props.add(&mossy_rock(noise.range(0.12, 0.35), hex("#8a95a5")), spin);
            } else if roll < 0.085 && wild {
                let color = mix(l.low, hex("#2f7a4f"), 0.4);
                let berries = noise.rand() < 0.3;
                props.add(
                    &bush(noise.range(0.5, 0.9), color, berries, &mut noise),
                    spin,
                );
            } else if roll < 0.1 + (forest - 0.3).max(0.0) * 0.15 && from_heart > 7.0 && path > 4.5
            {
                // A lone tree in the open.
                let mesh = if matches!(place, PlaceId::Cliffs | PlaceId::Lake | PlaceId::Summit)
                    || noise.rand() < 0.3
                {
                    pine(noise.range(3.0, 5.5), &mut noise)
                } else if noise.rand() < 0.3 {
                    let fruit = noise.rand() < 0.5;
                    blossom(noise.range(2.0, 2.8), &mut noise, fruit)
                } else {
                    tree(
                        noise.range(1.8, 3.0),
                        mix(hex("#3fa86a"), l.high, 0.35),
                        &mut noise,
                    )
                };
                props.add(&mesh, spin);
            } else if roll < 0.1015 + (forest - 0.3).max(0.0) * 0.15
                && matches!(
                    place,
                    PlaceId::Meadow | PlaceId::Grove | PlaceId::Camp | PlaceId::River
                )
            {
                let color = [
                    hex("#ffd45c"),
                    hex("#ff8a72"),
                    hex("#7cc7ff"),
                    hex("#c4b2ff"),
                ][(noise.rand() * 4.0) as usize % 4];
                let fly = [at[0], at[1] + noise.range(0.6, 1.4), at[2]];
                let mesh = Mesh::default().with(&butterfly(color), Place::at(fly));
                parts.push(Part::moving(
                    "butterfly",
                    fly,
                    mesh,
                    crate::anim::Anim::Float,
                    noise.rand(),
                    3.0,
                ));
            }
        }
        x += step;
    }
    (grassy, props, parts)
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
    let l = look(place);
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
        dome: crate::nature::sky_dome(hex(l.sky_horizon), hex(l.sky_top)),
        sun: crate::nature::sun(hex(l.sun)),
        clouds,
    }
}

/// The whole open world: the land, and the props of every region around its heart.
pub fn open_world() -> Model {
    // The props of each place stand around its clearing at (0, 1): here, the region's
    // heart. Each region's props are one part, the engine draws them with an outline.
    let mut regions = Vec::new();
    let mut parts = Vec::new();
    for r in &REGIONS {
        let c = centre(r);
        let origin = [c[0], c[1] - 1.0];
        let l = look(r.place);
        let mut noise = Noise(l.seed * 104_729);
        let ground = |x: f32, z: f32| ground_height(origin[0] + x, origin[1] + z);
        let (props, moving) = decorate(r.place, &l, &ground, &mut noise);
        regions.push(Mesh::default().with(&props, Place::at([origin[0], 0.0, origin[1]])));
        for mut p in moving {
            // The river's own water: the stream takes its place in the open world.
            if r.place == PlaceId::River && p.name == "water" {
                continue;
            }
            p.pivot = [p.pivot[0] + origin[0], p.pivot[1], p.pivot[2] + origin[1]];
            parts.push(p);
        }
    }
    let (grass, mut props, butterflies) = cover();
    details(&mut props);
    parts.extend(butterflies);
    let heights = Heights::new();
    let casting: Vec<&Mesh> = regions.iter().chain(props.map.values()).collect();
    let land = terrain(&heights, &shadows(&heights, &casting));
    let mut chunked = vec![
        Part::fixed("land", land),
        Part::fixed("water", stream_water()),
    ];
    chunked.extend(regions.into_iter().map(|m| Part::fixed("props", m)));
    chunked.extend(props.parts("props"));
    chunked.extend(grass.parts("grass"));
    parts.splice(0..0, chunked);
    // Far away, all around: mountains in the haze.
    let mut noise = Noise(77);
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let centre = [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0];
    parts.push(Part::fixed(
        "far",
        crate::nature::mountains(centre, 125.0, hex("#7f98b8"), hex("#eef4ff"), &mut noise),
    ));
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
    let (x, z) = (player[0], player[2] - 6.4);
    let y = (player[1] + 3.4).max(ground_height(x, z) + 1.4);
    ([x, y, z], [player[0], player[1] + 1.0, player[2] + 3.2])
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
        let ally = [at[0] + ux * 2.9, 0.0, at[2] + uz * 2.9];
        let ally = [ally[0], ground_height(ally[0], ally[2]), ally[2]];
        // The camera low behind the ally, over its shoulder: the wild creature in the
        // middle, the sky behind it.
        let (cx, cz) = (at[0] + ux * 5.6 - uz * 1.5, at[2] + uz * 5.6 + ux * 1.5);
        let camera = [cx, at[1].max(ally[1]).max(ground_height(cx, cz)) + 1.65, cz];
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
            target: [at[0] + ux * 1.1, at[1] + 0.62, at[2] + uz * 1.1],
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
        // Lush, but still light enough for a phone (the engine draws only nearby chunks).
        assert!((50_000..1_500_000).contains(&v), "{v} vertices");
        assert!(world.parts.iter().filter(|p| p.name == "props").count() > 20);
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
    }
}
