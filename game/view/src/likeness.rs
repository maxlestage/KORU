//! How much two creatures look alike, judged as the eye does from afar: their outline and
//! where their light and their colours are, whatever their size. No two of the 453 forms of
//! the bestiary may look alike.

use koru_core::{PlaceId, SpeciesId};

use crate::mesh::Place;
use crate::render::{Instance, render};
use crate::stage::Camera;
use crate::{model, world};

/// The side of a portrait, once brought to the size of its subject.
const SIDE: usize = 28;
const RENDER: u32 = 112;

/// A tiny portrait of a form: what is there, and its colours; `None` where there is nothing.
#[derive(Debug)]
pub struct Portrait {
    pub species: SpeciesId,
    pub stage: u8,
    cells: Vec<Option<[f32; 3]>>,
}

/// The portrait of a form.
pub fn portrait(species: SpeciesId, stage: u8) -> Portrait {
    let env = world::place(PlaceId::Meadow)
        .environment
        .expect("a meadow has a sky");
    let far = 3.6 + 0.4 * f32::from(stage);
    let camera = Camera {
        position: [0.0, 1.0, -far],
        target: [0.0, 0.72, 0.0],
        fov: 38.0,
    };
    let mut m = model::creature(species, stage);
    m.parts.retain(|p| p.name != "shadow" && p.name != "ground");
    let place = Place::at([0.0; 3]).rot([0.0, 20.0, 0.0]);
    let one = [Instance {
        model: &m,
        place,
        effect: None,
    }];
    let with = render(&env, &camera, &one, RENDER, RENDER, 0.7);
    let without = render(&env, &camera, &[], RENDER, RENDER, 0.7);
    let n = RENDER as usize;
    let there = |x: usize, y: usize| {
        let i = (y * n + x) * 4;
        with.rgba[i..i + 3] != without.rgba[i..i + 3]
    };
    let (mut x0, mut x1, mut y0, mut y1) = (n, 0, n, 0);
    for y in 0..n {
        for x in 0..n {
            if there(x, y) {
                (x0, x1) = (x0.min(x), x1.max(x + 1));
                (y0, y1) = (y0.min(y), y1.max(y + 1));
            }
        }
    }
    let side = (x1 - x0).max(y1 - y0) as f32;
    let (cx, cy) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
    let mut cells = Vec::with_capacity(SIDE * SIDE);
    for row in 0..SIDE {
        for col in 0..SIDE {
            let (mut sum, mut count) = ([0.0f32; 3], 0);
            for k in 0..9 {
                let u = (col as f32 + (k % 3) as f32 / 3.0 + 0.17) / SIDE as f32 - 0.5;
                let v = (row as f32 + (k / 3) as f32 / 3.0 + 0.17) / SIDE as f32 - 0.5;
                let (x, y) = (cx + u * side, cy + v * side);
                if x < 0.0 || y < 0.0 || x as usize >= n || y as usize >= n {
                    continue;
                }
                if there(x as usize, y as usize) {
                    let i = (y as usize * n + x as usize) * 4;
                    for (s, v) in sum.iter_mut().zip(&with.rgba[i..i + 3]) {
                        *s += f32::from(*v) / 255.0;
                    }
                    count += 1;
                }
            }
            cells.push((count >= 5).then(|| sum.map(|s| s / count as f32)));
        }
    }
    Portrait {
        species,
        stage,
        cells,
    }
}

impl Portrait {
    /// How different two forms look: their outlines alone (the share of what one fills and
    /// the other does not), then with their colours, both from 0 (twins) to 1.
    pub fn apart(&self, other: &Portrait) -> (f32, f32) {
        let (mut union, mut outline, mut whole) = (0.0f32, 0.0f32, 0.0f32);
        for (a, b) in self.cells.iter().zip(&other.cells) {
            match (a, b) {
                (Some(a), Some(b)) => {
                    let d = a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<f32>();
                    union += 1.0;
                    whole += (d / 0.9).min(1.0);
                }
                (None, None) => {}
                _ => {
                    union += 1.0;
                    outline += 1.0;
                    whole += 1.0;
                }
            }
        }
        (outline / union.max(1.0), whole / union.max(1.0))
    }
}

/// The portraits of every form of every species, drawn on several threads.
pub fn everyone() -> Vec<Portrait> {
    let all: Vec<(SpeciesId, u8)> = SpeciesId::ALL
        .into_iter()
        .flat_map(|s| (0..3).map(move |k| (s, k)))
        .collect();
    let threads = std::thread::available_parallelism().map_or(2, usize::from);
    let share = all.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let hands: Vec<_> = all
            .chunks(share)
            .map(|some| scope.spawn(move || some.iter().map(|(s, k)| portrait(*s, *k)).collect()))
            .collect();
        hands
            .into_iter()
            .flat_map(|h| -> Vec<Portrait> { h.join().expect("a portrait") })
            .collect()
    })
}

/// The pairs of forms from the most alike to the least, with how far apart they are.
pub fn closest(portraits: &[Portrait]) -> Vec<(f32, f32, usize, usize)> {
    let mut pairs = Vec::with_capacity(portraits.len() * portraits.len() / 2);
    for (i, a) in portraits.iter().enumerate() {
        for (j, b) in portraits.iter().enumerate().skip(i + 1) {
            let (outline, whole) = a.apart(b);
            pairs.push((whole, outline, i, j));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All 453 forms, drawn and compared two by two: none looks like another. Twins would
    /// be at 0, a creature and the same one in other colours around 0.3.
    #[test]
    fn no_two_forms_look_alike() {
        let all = everyone();
        assert_eq!(all.len(), 453);
        for (whole, _, a, b) in closest(&all).into_iter().take(1) {
            assert!(
                whole > 0.55,
                "{} {} and {} {} look alike: {whole:.3}",
                all[a].species.key(),
                all[a].stage + 1,
                all[b].species.key(),
                all[b].stage + 1,
            );
        }
    }
}
