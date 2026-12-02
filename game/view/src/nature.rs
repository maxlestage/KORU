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

/// A broadleaf tree: a tapered trunk, a couple of branches and a crown of soft blobs.
pub fn tree(height: f32, leaves: Rgba, noise: &mut Noise) -> Mesh {
    let bark = hex("#6b4a3a");
    let mut m = Mesh::frustum(0.2, 0.11, height, bark, hex("#8a6a4a"), 9);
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
        m.add(
            &Mesh::sphere(r, shade, 12),
            Place::at(at).scale([1.0, 0.85, 1.0]),
        );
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
        m.add(
            &Mesh::sphere(r, mix(color, hex("#e8ffb0"), noise.range(0.0, 0.15)), 10),
            Place::at(at).scale([1.0, 0.8, 1.0]),
        );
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

/// A grass tuft: a few blades, dark at the root and light at the tip, leaning a little.
pub fn grass(m: &mut Mesh, at: V3, height: f32, base: Rgba, tip: Rgba, noise: &mut Noise) {
    let blades = 5;
    for _ in 0..blades {
        let a = noise.range(0.0, std::f32::consts::TAU);
        let (s, c) = a.sin_cos();
        let w = 0.035;
        let h = height * noise.range(0.6, 1.1);
        let lean = noise.range(0.05, 0.25);
        let root = [at[0] + c * 0.06, at[1], at[2] + s * 0.06];
        let i = m.positions.len() as u32;
        m.positions.extend([
            [root[0] - s * w, root[1], root[2] + c * w],
            [root[0] + s * w, root[1], root[2] - c * w],
            [root[0] + c * lean, root[1] + h, root[2] + s * lean],
        ]);
        m.normals.extend([[0.0, 1.0, 0.0]; 3]);
        m.colors.extend([base, base, tip]);
        m.indices.extend([i, i + 1, i + 2]);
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
