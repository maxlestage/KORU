//! The Great Koru: the old fern at the heart of the valley, by the camp. Curled up and dull
//! at the start of the story, it unfurls a little with every chapter, and stands open and
//! glowing once the story is over.

use crate::mesh::{Mesh, Place, V3, glow, hex, koru_path, mix};
use crate::model::{Model, Part};

/// How many steps the fern unfurls in: one per chapter of the story, the last one open.
pub const STAGES: u8 = koru_core::story::CHAPTERS.len() as u8;

/// The Great Koru at a stage of the story (`0`: curled up, [`STAGES`]: open, glowing).
pub fn great_koru(stage: u8) -> Model {
    let p = f32::from(stage.min(STAGES)) / f32::from(STAGES);
    let open = stage >= STAGES;
    let mut m = Mesh::default();
    // The mound of moss it grows from.
    m.add(
        &Mesh::ellipsoid([1.7, 0.45, 1.7], hex("#4d7a3a"), 14),
        Place::at([0.0, 0.05, 0.0]),
    );
    m.add(
        &Mesh::ellipsoid([1.1, 0.35, 1.0], hex("#5e8c43"), 12),
        Place::at([0.3, 0.25, -0.2]),
    );
    // Dull and brownish while asleep, bright green once awake.
    let dull = hex("#7a7440");
    let bright = hex("#3fcf6e");
    let color = mix(dull, bright, p);
    let tip = mix(color, hex("#e9ffb0"), 0.2 + p * 0.5);
    // Tightly curled at first, nearly straight at the end; bigger as it wakes.
    let size = 0.9 + p * 1.6;
    let turns = 2.3 - p * 1.85;
    const FRONDS: usize = 8;
    for f in 0..FRONDS {
        // The fronds differ a little, so the fern looks grown, not built.
        let k = 0.82 + 0.18 * (((f * 5) % FRONDS) as f32 / FRONDS as f32);
        let path = koru_path(size * k, turns, 40);
        let base = path[0];
        let path: Vec<V3> = path
            .iter()
            .map(|q| [q[0] - base[0], q[1] - base[1], 0.0])
            .collect();
        let n = path.len() as f32;
        let mut frond = Mesh::tube(
            &path,
            |t| size * k * 0.09 * (1.0 - t * 0.75),
            |t| mix(color, tip, t),
            6,
        );
        // Leaflets on both sides, once it has begun to open.
        if p > 0.2 {
            let leaf = size * k * 0.2 * (p - 0.2) / 0.8;
            for (i, q) in path.iter().enumerate().skip(6).step_by(3) {
                let along = i as f32 / n;
                if along > 0.9 {
                    break;
                }
                let s = leaf * (1.0 - along * 0.6);
                for side in [-1.0, 1.0] {
                    frond.add(
                        &Mesh::ellipsoid([s * 0.35, s * 0.08, s], mix(color, tip, along), 6),
                        Place::at([q[0], q[1], side * s * 0.9]).rot([side * 20.0, 0.0, 0.0]),
                    );
                }
            }
        }
        // Awake: a soft light at the tip of every frond.
        if open && let Some(end) = path.last() {
            frond.add(
                &Mesh::sphere(0.16, glow(hex("#f4ffc4")), 8),
                Place::at(*end),
            );
        }
        let yaw = f as f32 * 360.0 / FRONDS as f32 + 11.0;
        // Leaning out more as it opens, from a little off the centre.
        let lean = -(4.0 + p * 22.0);
        let (sy, cy) = yaw.to_radians().sin_cos();
        let foot = 0.35;
        m.add(
            &frond,
            Place::at([foot * cy, 0.3, -foot * sy]).rot([0.0, yaw, lean]),
        );
    }
    // Awake: motes of light around it.
    if open {
        for i in 0..14 {
            let a = i as f32 * 2.39996;
            let r = 1.2 + (i % 5) as f32 * 0.55;
            let y = 1.2 + (i % 7) as f32 * 0.6;
            m.add(
                &Mesh::sphere(0.07, glow(hex("#fff7c2")), 6),
                Place::at([r * a.cos(), y, r * a.sin()]),
            );
        }
    }
    Model {
        parts: vec![Part::fixed("great_koru", m)],
        environment: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(m: &Model) -> f32 {
        m.parts
            .iter()
            .flat_map(|p| p.mesh.positions.iter())
            .map(|v| v[1])
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_great_koru_grows_and_opens_with_the_story() {
        let asleep = great_koru(0);
        let half = great_koru(STAGES / 2);
        let awake = great_koru(STAGES);
        assert!(top(&asleep) < top(&half) && top(&half) < top(&awake));
        assert!(top(&awake) > 4.0 && top(&asleep) > 1.0, "{}", top(&asleep));
        // Glowing only once awake.
        let glows = |m: &Model| m.parts[0].mesh.colors.iter().any(|c| c[3] == 0.0);
        assert!(!glows(&asleep) && !glows(&half) && glows(&awake));
        assert!(crate::director::model(&format!("great_koru:{STAGES}")).is_some());
    }
}
