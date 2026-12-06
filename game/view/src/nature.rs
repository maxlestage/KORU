//! The details of nature: rounded trees with layered foliage, pines, bushes, grass tufts,
//! flower clusters, mushrooms, mossy rocks, butterflies, clouds, a sky dome with its sun
//! and a ring of distant mountains. Shapes are soft and shaded top to bottom: light on
//! top, darker underneath, like a painted illustration.

use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, mix};
use crate::world::Noise;

/// Lighter on top, darker underneath: gives volume to a shape, from `low` to `high`.
pub fn volume(mut m: Mesh, low: f32, high: f32, dark: f32, light: f32) -> Mesh {
    for i in 0..m.positions.len() {
        let t = ((m.positions[i][1] - low) / (high - low).max(1e-3)).clamp(0.0, 1.0);
        let k = dark + (light - dark) * t;
        let c = &mut m.colors[i];
        if c[3] > 0.0 {
            c[0] = (c[0] * k).min(1.0);
            c[1] = (c[1] * k).min(1.0);
            c[2] = (c[2] * k).min(1.0);
        }
    }
    m
}

/// Foliage: a smooth blob made lumpy, as if made of clumps of leaves, with light leaves
/// on the bumps and shade in the hollows. `seed` changes the clumps, `depth` is how deep
/// they are (metres). The same number of vertices as the blob.
pub fn leafy(mut m: Mesh, seed: f32, depth: f32) -> Mesh {
    let noise = Noise(9001);
    for i in 0..m.positions.len() {
        let p = m.positions[i];
        let n = m.normals[i];
        let (x, y, z) = (p[0] * 5.0 + seed, p[1] * 5.0, p[2] * 5.0 - seed);
        let v =
            noise.at(x + y * 0.7, z - y * 0.6) * 0.65 + noise.at(x * 2.3 - y, z * 2.3 + y) * 0.35;
        let bump = (v - 0.45) * 2.0 * depth;
        m.positions[i] = [p[0] + n[0] * bump, p[1] + n[1] * bump, p[2] + n[2] * bump];
        let c = &mut m.colors[i];
        let k = 0.8 + 0.4 * v;
        c[0] = (c[0] * k).min(1.0);
        c[1] = (c[1] * k).min(1.0);
        c[2] = (c[2] * (0.9 + 0.2 * v)).min(1.0);
    }
    m.smooth_normals();
    m
}

/// A broadleaf tree: a tapered trunk, a couple of branches and a crown of soft blobs.
pub fn tree(height: f32, leaves: Rgba, noise: &mut Noise) -> Mesh {
    tree_detail(height, leaves, noise, 12)
}

/// A broadleaf tree with rounder or plainer blobs (`segments`), for forests.
pub fn tree_detail(height: f32, leaves: Rgba, noise: &mut Noise, segments: u32) -> Mesh {
    let bark = hex("#6b4a3a");
    let streaks = noise.range(0.0, 10.0);
    let mut m = Mesh::frustum(0.2, 0.11, height, bark, hex("#8a6a4a"), 9).paint(move |p, c| {
        // Streaks of bark.
        let k = 0.85 + 0.2 * ((p[0] * 31.0 + p[2] * 17.0 + streaks).sin() * 0.5 + 0.5);
        [c[0] * k, c[1] * k, c[2] * k, c[3]]
    });
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::frustum(0.07, 0.04, height * 0.4, bark, bark, 6),
            Place::at([0.0, height * 0.65, 0.0]).rot([0.0, noise.range(0.0, 360.0), side * 40.0]),
        );
    }
    let crown = height + 0.2;
    let blobs = 7;
    for i in 0..blobs {
        let a = i as f32 / blobs as f32 * std::f32::consts::TAU + noise.range(-0.3, 0.3);
        let ring = if i == 0 { 0.0 } else { noise.range(0.45, 0.75) };
        let r = noise.range(0.55, 0.85) * if i == 0 { 1.25 } else { 1.0 };
        let at = [
            a.cos() * ring,
            crown + noise.range(-0.15, 0.5) + if i == 0 { 0.35 } else { 0.0 },
            a.sin() * ring,
        ];
        let shade = mix(leaves, hex("#e8ffb0"), noise.range(0.0, 0.18));
        let blob = leafy(
            Mesh::sphere(r, shade, segments),
            noise.range(0.0, 50.0),
            r * 0.22,
        );
        m.add(&blob, Place::at(at).scale([1.0, 0.85, 1.0]));
    }
    volume(m, 0.0, crown + 1.3, 0.55, 1.12)
}

/// A pine: a thin trunk and stacked cones, darker at the bottom.
pub fn pine(height: f32, noise: &mut Noise) -> Mesh {
    let mut m = Mesh::frustum(0.12, 0.06, height * 0.35, hex("#5a3e30"), hex("#6b4a3a"), 7);
    let layers = 4;
    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let r = (1.0 - t * 0.7) * height * 0.28;
        let y = height * (0.22 + t * 0.58);
        let c = mix(hex("#1f6b4a"), hex("#4fa86a"), t + noise.range(-0.05, 0.05));
        m.add(
            &Mesh::cone(r, height * 0.38, c, mix(c, hex("#d8ffd0"), 0.2), 9),
            Place::at([0.0, y, 0.0]),
        );
    }
    volume(m, 0.0, height * 1.2, 0.6, 1.1)
}

/// A bush: a few soft blobs, sometimes with berries.
pub fn bush(size: f32, color: Rgba, berries: bool, noise: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    for _ in 0..4 {
        let r = size * noise.range(0.45, 0.65);
        let at = [
            noise.range(-0.4, 0.4) * size,
            r * 0.7,
            noise.range(-0.4, 0.4) * size,
        ];
        let blob = Mesh::sphere(r, mix(color, hex("#e8ffb0"), noise.range(0.0, 0.15)), 10);
        let blob = leafy(blob, noise.range(0.0, 50.0), r * 0.14);
        m.add(&blob, Place::at(at).scale([1.0, 0.8, 1.0]));
    }
    if berries {
        for _ in 0..6 {
            let a = noise.range(0.0, std::f32::consts::TAU);
            m.add(
                &Mesh::sphere(size * 0.08, hex("#ff5a7a"), 6),
                Place::at([
                    a.cos() * size * 0.55,
                    size * noise.range(0.4, 0.9),
                    a.sin() * size * 0.55,
                ]),
            );
        }
    }
    volume(m, 0.0, size * 1.2, 0.6, 1.1)
}

/// How a vertex sways in the wind, in its alpha: just under 1 (still lit like the rest),
/// 0.99 at the tip of a blade, 0.995 half-way. Engines that animate grass read it.
pub const SWAY_TIP: f32 = 0.99;
pub const SWAY_MID: f32 = 0.995;

/// A grass tuft: a few curved blades, dark at the root and light at the tip, leaning a
/// little; their tips sway in the wind (see [`SWAY_TIP`]).
pub fn grass(m: &mut Mesh, at: V3, height: f32, base: Rgba, tip: Rgba, noise: &mut Noise) {
    let blades = 5;
    for _ in 0..blades {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let (s, c) = a.sin_cos();
        let w = noise.range(0.028, 0.042);
        let h = height * noise.range(0.6, 1.1);
        let lean = noise.range(0.06, 0.28);
        let root = [at[0] + c * 0.07, at[1], at[2] + s * 0.07];
        let mid = [
            root[0] + c * lean * 0.3,
            root[1] + h * 0.55,
            root[2] + s * lean * 0.3,
        ];
        let i = m.positions.len() as u32;
        m.positions.extend([
            [root[0] - s * w, root[1], root[2] + c * w],
            [root[0] + s * w, root[1], root[2] - c * w],
            [mid[0] - s * w * 0.7, mid[1], mid[2] + c * w * 0.7],
            [mid[0] + s * w * 0.7, mid[1], mid[2] - c * w * 0.7],
            [root[0] + c * lean, root[1] + h, root[2] + s * lean],
        ]);
        m.normals.extend([[0.0, 1.0, 0.0]; 5]);
        let mut middle = mix(base, tip, 0.55);
        middle[3] = SWAY_MID;
        let mut top = tip;
        top[3] = SWAY_TIP;
        m.colors.extend([base, base, middle, middle, top]);
        m.indices
            .extend([i, i + 1, i + 2, i + 2, i + 1, i + 3, i + 2, i + 3, i + 4]);
    }
}

/// A cluster of flowers on thin stems.
pub fn flowers(m: &mut Mesh, at: V3, petals: Rgba, noise: &mut Noise) {
    for _ in 0..3 {
        let p = [
            at[0] + noise.range(-0.15, 0.15),
            at[1],
            at[2] + noise.range(-0.15, 0.15),
        ];
        let h = noise.range(0.18, 0.32);
        m.add(
            &Mesh::frustum(0.008, 0.008, h, hex("#3f8f4a"), hex("#4fa860"), 4),
            Place::at(p),
        );
        m.add(
            &Mesh::ellipsoid([0.05, 0.025, 0.05], petals, 6),
            Place::at([p[0], p[1] + h, p[2]]),
        );
        m.add(
            &Mesh::sphere(0.018, hex("#ffd45c"), 4),
            Place::at([p[0], p[1] + h + 0.015, p[2]]),
        );
    }
}

/// A mushroom with a spotted cap.
pub fn mushroom(size: f32) -> Mesh {
    let mut m = Mesh::frustum(
        size * 0.12,
        size * 0.09,
        size * 0.45,
        hex("#f3ead8"),
        hex("#ffffff"),
        8,
    );
    m.add(
        &Mesh::ellipsoid([size * 0.32, size * 0.2, size * 0.32], hex("#e5482e"), 12),
        Place::at([0.0, size * 0.48, 0.0]),
    );
    for i in 0..4 {
        let a = i as f32 * 1.6;
        m.add(
            &Mesh::sphere(size * 0.05, hex("#ffffff"), 5),
            Place::at([a.cos() * size * 0.2, size * 0.62, a.sin() * size * 0.2]),
        );
    }
    m
}

/// A rock, faceted, with moss on top.
pub fn mossy_rock(size: f32, stone: Rgba) -> Mesh {
    let moss = hex("#4fa860");
    let m = Mesh::ellipsoid([size, size * 0.65, size * 0.85], stone, 7).faceted();
    let top = size * 0.4;
    volume(
        m.paint(move |p, c| if p[1] > top { mix(c, moss, 0.75) } else { c }),
        -size * 0.6,
        size * 0.65,
        0.65,
        1.1,
    )
}

/// A butterfly: two pairs of wings and a body.
pub fn butterfly(color: Rgba) -> Mesh {
    let mut m = Mesh::default();
    m.add(
        &Mesh::ellipsoid([0.012, 0.012, 0.06], hex("#2a2a30"), 6),
        Place::at([0.0; 3]),
    );
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([0.07, 0.005, 0.05], color, 8),
            Place::at([side * 0.065, 0.0, -0.015]).rot([0.0, 0.0, side * 25.0]),
        );
        m.add(
            &Mesh::ellipsoid([0.05, 0.005, 0.035], mix(color, hex("#ffffff"), 0.3), 8),
            Place::at([side * 0.05, 0.0, 0.04]).rot([0.0, 0.0, side * 25.0]),
        );
    }
    m
}

/// A soft cloud: many puffs, white on top and a little blue underneath, glowing.
pub fn cloud(noise: &mut Noise, scale: f32) -> Mesh {
    let mut m = Mesh::default();
    let puffs = 9;
    for i in 0..puffs {
        let t = i as f32 / puffs as f32;
        let r = scale * noise.range(0.7, 1.3) * (1.0 - (t - 0.5).abs());
        m.add(
            &Mesh::sphere(r, hex("#ffffff"), 10),
            Place::at([
                (t - 0.5) * scale * 5.0,
                noise.range(0.0, 0.5) * scale,
                noise.range(-0.6, 0.6) * scale,
            ]),
        );
    }
    let low = -scale;
    let shade = hex("#c8d8f0");
    m.paint(move |p, c| {
        let k = ((p[1] - low) / (scale * 2.0)).clamp(0.0, 1.0);
        glow(mix(shade, c, k))
    })
}

/// The sky: a dome from the horizon colour to the zenith, glowing, seen from inside.
pub fn sky_dome(horizon: Rgba, top: Rgba) -> Mesh {
    let haze = mix(horizon, hex("#ffffff"), 0.25);
    Mesh::sphere(1.0, top, 24).paint(move |p, _| {
        let y = p[1];
        let c = if y < 0.0 {
            mix(haze, horizon, (-y * 4.0).min(1.0))
        } else if y < 0.12 {
            mix(haze, horizon, y / 0.12)
        } else {
            mix(horizon, top, ((y - 0.12) / 0.88).powf(0.7))
        };
        glow(c)
    })
}

/// The sun: a bright disc with soft halos, glowing.
pub fn sun(color: Rgba) -> Mesh {
    let mut m = Mesh::default();
    for (r, k) in [(1.0f32, 0.0f32), (1.6, 0.45), (2.4, 0.75)] {
        let c = mix(mix(color, hex("#ffffff"), 0.5), hex("#000000"), 0.0);
        m.add(
            &Mesh::disc(r, glow(mix(c, color, k)), 24),
            Place::at([0.0, 0.0, -k * 0.01]).rot([-90.0, 0.0, 0.0]),
        );
    }
    m
}

/// A rainbow: seven soft bands, a half ring of radius 1 standing on the horizon.
pub fn rainbow() -> Mesh {
    let mut m = Mesh::default();
    let bands = [
        "#ff6b6b", "#ffa94d", "#ffe066", "#8ce99a", "#74c0fc", "#91a7ff", "#d0bfff",
    ];
    let width = 0.035;
    for (i, c) in bands.iter().enumerate() {
        let outer = 1.0 - i as f32 * width;
        let color = glow(mix(hex(c), hex("#ffffff"), 0.25));
        m.add(
            &Mesh::arc(outer - width, outer, color, 48),
            Place::at([0.0; 3]),
        );
    }
    m
}

/// A ring of distant mountains around `centre`, `radius` away, in the colour of the haze.
pub fn mountains(
    centre: [f32; 2],
    radius: f32,
    color: Rgba,
    snow: Rgba,
    noise: &mut Noise,
) -> Mesh {
    let mut m = Mesh::default();
    let peaks = 46;
    for i in 0..peaks {
        let a = i as f32 / peaks as f32 * std::f32::consts::TAU + noise.range(-0.05, 0.05);
        let r = radius * noise.range(0.95, 1.1);
        let h = noise.range(12.0, 34.0);
        let w = noise.range(10.0, 18.0);
        let at = [centre[0] + a.cos() * r, -2.0, centre[1] + a.sin() * r];
        let c = mix(color, hex("#ffffff"), noise.range(0.0, 0.1));
        let mut peak =
            Mesh::cone(w, h, glow(c), glow(if h > 26.0 { snow } else { c }), 6).faceted();
        peak = peak.paint(|_, c| [c[0], c[1], c[2], 0.0]);
        m.add(&peak, Place::at(at).rot([0.0, noise.range(0.0, 60.0), 0.0]));
    }
    m
}

fn triangle(m: &mut Mesh, a: V3, b: V3, c: V3, color: Rgba) {
    let n = crate::mesh::normalize(crate::mesh::cross(
        crate::mesh::sub(b, a),
        crate::mesh::sub(c, a),
    ));
    let i = m.positions.len() as u32;
    m.positions.extend([a, b, c]);
    m.normals.extend([n; 3]);
    m.colors.extend([color; 3]);
    m.indices.extend([i, i + 1, i + 2]);
}

fn quad(m: &mut Mesh, a: V3, b: V3, c: V3, d: V3, color: Rgba) {
    triangle(m, a, b, c, color);
    triangle(m, a, c, d, color);
}

/// A canvas tent: a ridge along +Z, a striped roof, an open door with its flaps tied
/// back, poles, ropes and pegs. The door faces -Z.
pub fn tent() -> Mesh {
    let (w, h, d) = (1.05f32, 1.55f32, 1.2f32);
    let canvas = hex("#f4e6c6");
    let shade = hex("#e6d2aa");
    let stripe = hex("#e0785a");
    let mut m = Mesh::default();
    // The roof, in bands from the ground to the ridge: a coloured stripe near the bottom.
    let bands = [
        (0.0, 0.18, stripe),
        (0.18, 0.26, canvas),
        (0.26, 0.34, stripe),
        (0.34, 1.0, canvas),
    ];
    for side in [-1.0f32, 1.0] {
        for (t0, t1, color) in bands {
            let at = |t: f32, z: f32| [side * w * (1.0 - t), h * t, z];
            let c = if side > 0.0 {
                color
            } else {
                mix(color, shade, 0.4)
            };
            if side < 0.0 {
                quad(&mut m, at(t0, -d), at(t0, d), at(t1, d), at(t1, -d), c);
            } else {
                quad(&mut m, at(t0, d), at(t0, -d), at(t1, -d), at(t1, d), c);
            }
        }
    }
    // The back, and the front around the door.
    triangle(&mut m, [w, 0.0, d], [-w, 0.0, d], [0.0, h, d], shade);
    let door = hex("#3a2c34");
    triangle(
        &mut m,
        [-w, 0.0, -d],
        [-0.42, 0.0, -d],
        [0.0, h, -d],
        canvas,
    );
    triangle(&mut m, [0.42, 0.0, -d], [w, 0.0, -d], [0.0, h, -d], canvas);
    triangle(
        &mut m,
        [-0.42, 0.0, -d + 0.02],
        [0.42, 0.0, -d + 0.02],
        [0.0, h * 0.98, -d + 0.02],
        door,
    );
    // The flaps, folded back on each side of the door.
    triangle(
        &mut m,
        [-0.42, 0.0, -d - 0.01],
        [-0.95, 0.15, -d - 0.12],
        [0.0, h * 0.95, -d - 0.01],
        shade,
    );
    triangle(
        &mut m,
        [0.95, 0.15, -d - 0.12],
        [0.42, 0.0, -d - 0.01],
        [0.0, h * 0.95, -d - 0.01],
        shade,
    );
    // Poles at both ends and the ridge pole.
    let wood = hex("#7a5236");
    for z in [-d - 0.05, d + 0.05] {
        m.add(
            &Mesh::frustum(0.035, 0.03, h + 0.2, wood, hex("#9a6e48"), 6),
            Place::at([0.0, 0.0, z]),
        );
    }
    m.add(
        &Mesh::frustum(0.03, 0.03, d * 2.0 + 0.3, wood, wood, 6),
        Place::at([0.0, h + 0.02, -d - 0.15]).rot([90.0, 0.0, 0.0]),
    );
    // Ropes to pegs in the ground.
    let rope = hex("#d8c8a0");
    for (z, dz) in [(-d - 0.05, -0.9f32), (d + 0.05, 0.9)] {
        let len = (dz * dz + (h + 0.15).powi(2)).sqrt();
        let tilt = (dz / (h + 0.15)).atan().to_degrees();
        m.add(
            &Mesh::frustum(0.008, 0.008, len, rope, rope, 4),
            Place::at([0.0, 0.0, z + dz]).rot([-tilt, 0.0, 0.0]),
        );
        m.add(
            &Mesh::frustum(0.025, 0.015, 0.14, wood, wood, 5),
            Place::at([0.0, -0.04, z + dz]),
        );
    }
    m
}

/// A campfire: a ring of stones, crossed logs and glowing embers (still), and its
/// flames with a few sparks (to animate).
pub fn campfire(noise: &mut Noise) -> (Mesh, Mesh) {
    let mut ring = Mesh::default();
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        let stone = mix(hex("#8a8a92"), hex("#b8b4ac"), noise.rand());
        ring.add(
            &mossy_rock(noise.range(0.11, 0.15), stone),
            Place::at([a.cos() * 0.46, 0.0, a.sin() * 0.46]).rot([
                0.0,
                noise.range(0.0, 360.0),
                0.0,
            ]),
        );
    }
    let bark = hex("#5a3a28");
    for (i, angle) in [15.0f32, 75.0, 135.0].iter().enumerate() {
        ring.add(
            &Mesh::frustum(0.06, 0.05, 0.62, bark, hex("#8a6a4a"), 7),
            Place::at([0.0, 0.08 + i as f32 * 0.03, 0.0])
                .rot([84.0, *angle, 0.0])
                .scale([1.0, 1.0, 1.0]),
        );
    }
    ring.add(
        &Mesh::ellipsoid([0.26, 0.06, 0.26], glow(hex("#ff5a2a")), 10),
        Place::at([0.0, 0.04, 0.0]),
    );
    let mut flames = Mesh::default();
    for (r, hgt, x, z, low, high) in [
        (0.24, 0.62, 0.0, 0.0, "#ff6a2a", "#ffb347"),
        (0.15, 0.5, 0.11, 0.06, "#ff8a3a", "#ffd27a"),
        (0.14, 0.44, -0.1, -0.04, "#ff8a3a", "#ffd27a"),
        (0.1, 0.34, 0.0, -0.02, "#ffe08a", "#ffffff"),
    ] {
        flames.add(
            &Mesh::cone(r, hgt, glow(hex(low)), glow(hex(high)), 9),
            Place::at([x, 0.06, z]),
        );
    }
    for _ in 0..6 {
        flames.add(
            &Mesh::sphere(0.02, glow(hex("#ffd27a")), 4),
            Place::at([
                noise.range(-0.2, 0.2),
                noise.range(0.7, 1.2),
                noise.range(-0.2, 0.2),
            ]),
        );
    }
    (ring, flames)
}

/// A log to sit on.
/// A kettle over the fire of the camp, hung from a bar on two posts: where berries
/// steep into teas.
pub fn kettle() -> Mesh {
    let (wood, light) = (hex("#5a3a28"), hex("#7a5a40"));
    let mut m = Mesh::default();
    for x in [-0.62f32, 0.62] {
        m.add(
            &Mesh::frustum(0.045, 0.035, 1.08, wood, light, 6),
            Place::at([x, 0.0, 0.0]),
        );
    }
    m.add(
        &Mesh::frustum(0.035, 0.035, 1.36, wood, light, 6),
        Place::at([-0.68, 1.03, 0.0]).rot([0.0, 0.0, -90.0]),
    );
    // The cord, the pot, its lid and its spout.
    let cord = hex("#3a3030");
    m.add(
        &Mesh::frustum(0.012, 0.012, 0.14, cord, cord, 4),
        Place::at([0.0, 0.9, 0.0]),
    );
    let iron = hex("#3b4048");
    m.add(
        &Mesh::ellipsoid([0.2, 0.15, 0.2], iron, 12),
        Place::at([0.0, 0.8, 0.0]),
    );
    m.add(
        &Mesh::frustum(0.15, 0.12, 0.05, hex("#4a5058"), hex("#5a6068"), 12),
        Place::at([0.0, 0.88, 0.0]),
    );
    m.add(
        &Mesh::frustum(0.035, 0.02, 0.16, iron, iron, 6),
        Place::at([0.16, 0.8, 0.0]).rot([0.0, 0.0, -55.0]),
    );
    m
}

pub fn log_seat() -> Mesh {
    let mut m = Mesh::frustum(0.17, 0.16, 1.1, hex("#6b4a3a"), hex("#7a5a40"), 10).paint(|p, c| {
        if p[1] < 0.01 || p[1] > 1.09 {
            hex("#d8b47a")
        } else {
            c
        }
    });
    m = Mesh::default().with(&m, Place::at([-0.55, 0.15, 0.0]).rot([0.0, 0.0, -90.0]));
    m
}

/// A birch: a slim white trunk with dark marks and a light, airy crown.
pub fn birch(height: f32, noise: &mut Noise) -> Mesh {
    let seed = noise.rand() * 10.0;
    let mut m =
        Mesh::frustum(0.1, 0.06, height, hex("#ece8e0"), hex("#f6f4ee"), 8).paint(move |p, c| {
            let band = ((p[1] * 3.1 + seed).sin() * (p[0] * 9.0 + p[2] * 7.0 + seed).cos()).abs();
            if band > 0.86 { hex("#3a3434") } else { c }
        });
    let leaves = mix(hex("#9ad06a"), hex("#c8e88a"), noise.rand() * 0.5);
    for i in 0..5 {
        let a = i as f32 * 1.3 + noise.range(0.0, 0.6);
        let ring = if i == 0 { 0.0 } else { noise.range(0.3, 0.55) };
        let r = noise.range(0.42, 0.62);
        let blob = leafy(
            Mesh::sphere(r, mix(leaves, hex("#e8ffb0"), noise.range(0.0, 0.2)), 8),
            noise.range(0.0, 50.0),
            r * 0.15,
        );
        m.add(
            &blob,
            Place::at([
                a.cos() * ring,
                height * noise.range(0.7, 1.05),
                a.sin() * ring,
            ])
            .scale([0.85, 1.25, 0.85]),
        );
    }
    volume(m, 0.0, height + 0.8, 0.6, 1.12)
}

/// A tree in bloom (pink or white) or bearing fruit (red dots on a green crown).
pub fn blossom(height: f32, noise: &mut Noise, fruit: bool) -> Mesh {
    let leaves = if fruit {
        hex("#4fae5a")
    } else if noise.rand() < 0.6 {
        hex("#ffb3cf")
    } else {
        hex("#fff0f4")
    };
    let mut m = tree_detail(height, leaves, noise, 8);
    let dots = if fruit {
        hex("#ff4a4a")
    } else {
        hex("#ffe2ec")
    };
    for _ in 0..14 {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let r = noise.range(0.7, 1.05);
        m.add(
            &Mesh::sphere(0.07, dots, 4),
            Place::at([a.cos() * r, height + noise.range(0.0, 0.9), a.sin() * r]),
        );
    }
    m
}

/// A clump of reeds by the water, some with a brown cattail.
pub fn reeds(m: &mut Mesh, at: V3, noise: &mut Noise) {
    let base = hex("#2f6a3a");
    let tip = hex("#9ac860");
    grass(m, at, noise.range(0.8, 1.3), base, tip, noise);
    for _ in 0..2 {
        if noise.rand() < 0.6 {
            let h = noise.range(0.9, 1.3);
            let p = [
                at[0] + noise.range(-0.1, 0.1),
                at[1],
                at[2] + noise.range(-0.1, 0.1),
            ];
            m.add(&Mesh::frustum(0.012, 0.01, h, base, base, 4), Place::at(p));
            m.add(
                &Mesh::ellipsoid([0.035, 0.11, 0.035], hex("#6b4226"), 5),
                Place::at([p[0], p[1] + h, p[2]]),
            );
        }
    }
}

/// A water lily pad, sometimes with its flower.
pub fn lily(noise: &mut Noise) -> Mesh {
    let r = noise.range(0.18, 0.32);
    let mut m = Mesh::disc(
        r,
        mix(hex("#3f9a4f"), hex("#7cc860"), noise.rand() * 0.5),
        9,
    );
    if noise.rand() < 0.35 {
        let petals = if noise.rand() < 0.5 {
            hex("#ffc4dc")
        } else {
            hex("#ffffff")
        };
        m.add(
            &Mesh::cone(0.08, 0.08, petals, hex("#fff4c0"), 6),
            Place::at([0.0, 0.01, 0.0]),
        );
    }
    m
}

/// A few small flowers, light enough to cover whole meadows.
pub fn small_flowers(m: &mut Mesh, at: V3, petals: Rgba, noise: &mut Noise) {
    let stem = hex("#3f8f4a");
    for _ in 0..3 {
        let p = [
            at[0] + noise.range(-0.2, 0.2),
            at[1],
            at[2] + noise.range(-0.2, 0.2),
        ];
        let h = noise.range(0.14, 0.3);
        m.add(&Mesh::frustum(0.008, 0.008, h, stem, stem, 3), Place::at(p));
        m.add(
            &Mesh::ellipsoid([0.06, 0.028, 0.06], petals, 4),
            Place::at([p[0], p[1] + h, p[2]]),
        );
    }
}

/// A fern on the forest floor: a fan of arching fronds.
pub fn fern_clump(size: f32, noise: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    let c = mix(hex("#2f8a4f"), hex("#5fbf6a"), noise.rand());
    for i in 0..6 {
        let a = i as f32 / 6.0 * 360.0 + noise.range(-15.0, 15.0);
        let (sin, cos) = a.to_radians().sin_cos();
        m.add(
            &Mesh::ellipsoid([size * 0.12, size * 0.03, size * 0.5], c, 6),
            Place::at([sin * size * 0.4, size * 0.2, cos * size * 0.4]).rot([-22.0, a, 0.0]),
        );
    }
    volume(m, 0.0, size * 0.5, 0.65, 1.1)
}

/// A wooden signpost with two arrow boards (facing −Z).
pub fn signpost() -> Mesh {
    let wood = hex("#8a5a38");
    let board = hex("#c8945a");
    let mut m = Mesh::frustum(0.05, 0.045, 1.5, wood, hex("#9a6a44"), 6);
    for (y, yaw, dx) in [(1.25f32, 0.0f32, 0.22f32), (1.0, 180.0, -0.2)] {
        let mut b = Mesh::frustum(0.07, 0.07, 0.5, board, mix(board, hex("#ffffff"), 0.15), 4);
        b = Mesh::default().with(&b, Place::at([0.0, -0.25, 0.0]).scale([1.0, 1.0, 0.35]));
        m.add(&b, Place::at([dx, y, -0.06]).rot([0.0, yaw, 90.0]));
        m.add(
            &Mesh::cone(0.1, 0.12, board, board, 3),
            Place::at([dx + if yaw == 0.0 { 0.25 } else { -0.25 }, y, -0.06])
                .rot([0.0, 0.0, if yaw == 0.0 { -90.0 } else { 90.0 }])
                .scale([1.0, 1.0, 0.25]),
        );
    }
    m.add(
        &Mesh::cone(0.08, 0.1, wood, wood, 4),
        Place::at([0.0, 1.5, 0.0]),
    );
    m
}

/// A length of rustic fence along +X: posts and two rails.
pub fn fence(length: f32, noise: &mut Noise) -> Mesh {
    let wood = hex("#9a6e48");
    let mut m = Mesh::default();
    let posts = (length / 1.4).ceil().max(1.0) as usize;
    for i in 0..=posts {
        let x = i as f32 * length / posts as f32;
        m.add(
            &Mesh::frustum(
                0.05,
                0.045,
                0.85 + noise.range(-0.05, 0.05),
                wood,
                hex("#b08058"),
                5,
            ),
            Place::at([x, -0.05, 0.0]).rot([0.0, 0.0, noise.range(-4.0, 4.0)]),
        );
    }
    for y in [0.35f32, 0.68] {
        m.add(
            &Mesh::frustum(0.03, 0.03, length + 0.1, wood, wood, 5),
            Place::at([-0.05, y, 0.0]).rot([0.0, 0.0, -90.0]),
        );
    }
    m
}

/// A lantern on a wooden post, its light glowing.
pub fn lantern_post() -> Mesh {
    let wood = hex("#6b4a3a");
    let mut m = Mesh::frustum(0.05, 0.04, 1.6, wood, hex("#8a6a4a"), 6);
    m.add(
        &Mesh::frustum(0.025, 0.025, 0.35, wood, wood, 4),
        Place::at([0.0, 1.55, 0.0]).rot([0.0, 0.0, -90.0]),
    );
    m.add(
        &Mesh::frustum(
            0.09,
            0.07,
            0.2,
            glow(hex("#ffd27a")),
            glow(hex("#fff0c0")),
            6,
        ),
        Place::at([0.32, 1.28, 0.0]),
    );
    m.add(
        &Mesh::cone(0.11, 0.08, hex("#3a3434"), hex("#3a3434"), 6),
        Place::at([0.32, 1.48, 0.0]),
    );
    m
}

/// A tree stump with its pale rings on top.
pub fn stump(size: f32) -> Mesh {
    Mesh::frustum(
        size * 0.3,
        size * 0.24,
        size * 0.35,
        hex("#6b4a3a"),
        hex("#7a5a40"),
        9,
    )
    .paint(move |p, c| {
        if p[1] > size * 0.34 {
            hex("#e0c08a")
        } else {
            c
        }
    })
}

/// A fallen trunk, mossy on top, lying along +X.
pub fn fallen_log(length: f32) -> Mesh {
    let m = Mesh::frustum(0.2, 0.17, length, hex("#6b4a3a"), hex("#7a5a40"), 9).paint(|p, c| {
        if p[0] > 0.1 {
            mix(c, hex("#5fae5a"), 0.7)
        } else {
            c
        }
    });
    Mesh::default().with(&m, Place::at([0.0, 0.17, 0.0]).rot([0.0, 0.0, -90.0]))
}

/// A wooden barrel and a crate, by the tent.
pub fn barrel_and_crate() -> Mesh {
    let staves = hex("#9a6a44");
    let mut m = Mesh::frustum(
        0.26,
        0.26,
        0.7,
        staves,
        mix(staves, hex("#ffffff"), 0.1),
        12,
    )
    .paint(|p, c| {
        if (p[1] - 0.12).abs() < 0.03 || (p[1] - 0.58).abs() < 0.03 {
            hex("#4a4a52")
        } else {
            c
        }
    });
    m.add(
        &Mesh::frustum(0.32, 0.32, 0.5, hex("#c8945a"), hex("#d8a46a"), 4),
        Place::at([0.62, 0.0, 0.1]).rot([0.0, 20.0, 0.0]),
    );
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_detail_builds() {
        let mut n = Noise(3);
        for m in [
            tree(2.5, hex("#4fbf6a"), &mut n),
            pine(4.0, &mut n),
            bush(0.8, hex("#3f9a5a"), true, &mut n),
            mushroom(0.4),
            mossy_rock(0.6, hex("#8a95a5")),
            butterfly(hex("#ffd45c")),
            cloud(&mut n, 3.0),
            sky_dome(hex("#cfeaff"), hex("#4a9ad8")),
            sun(hex("#fff4d6")),
            mountains([0.0, 0.0], 100.0, hex("#9ab0c8"), hex("#ffffff"), &mut n),
            tent(),
            campfire(&mut n).0,
            campfire(&mut n).1,
            log_seat(),
            signpost(),
            fence(4.0, &mut n),
            lantern_post(),
            stump(0.8),
            fallen_log(2.0),
            barrel_and_crate(),
            birch(3.0, &mut n),
            blossom(2.5, &mut n, true),
            blossom(2.5, &mut n, false),
            lily(&mut n),
            fern_clump(0.8, &mut n),
        ] {
            assert!(!m.positions.is_empty());
            assert_eq!(m.indices.len() % 3, 0);
            assert!(m.positions.iter().flatten().all(|v| v.is_finite()));
        }
        let mut g = Mesh::default();
        grass(
            &mut g,
            [0.0; 3],
            0.3,
            hex("#2f7a4f"),
            hex("#9be7a0"),
            &mut n,
        );
        flowers(&mut g, [1.0, 0.0, 0.0], hex("#ff8a9c"), &mut n);
        assert!(g.vertex_count() > 15);
    }
}
