//! The endless open world, by chunks of 32 metres, generated around the camera as the
//! player walks: the valley of the eight places in the middle, and the wild lands all
//! around (plains, forests, hills, lakes, mountains, snows). Each chunk is always the
//! same: every cell of it draws its own luck from where it is, not from the order the
//! chunks are made in. The engines (WebGL, the phone apps) load the chunks the director asks for.

use std::sync::OnceLock;

use koru_core::PlaceId;
use koru_core::world::{Biome, REGIONS, region};

use crate::mesh::{Mesh, Place, V3, hex, mix, normalize};
use crate::model::{Model, Part};
use crate::open::{
    STREAM_HALF, WATER, bare, centre, decimetres, ground_height, land, metres, path_distance,
    stream, stream_at, stream_water,
};
use crate::world::{Noise, decorate, look};

/// The side of a chunk, in metres.
pub const CHUNK: f32 = 32.0;

/// Nearer than this (metres), the props of a chunk are drawn in full ("props"); further,
/// their lighter copy ("props_far"), without an outline.
pub const PROPS_NEAR: f32 = 24.0;

/// How much the far props are simplified (metres: points closer merge).
const FAR_CELL: f32 = 0.45;

/// The chunk where `(x, z)` (metres) lies.
pub fn chunk_of(x: f32, z: f32) -> (i32, i32) {
    ((x / CHUNK).floor() as i32, (z / CHUNK).floor() as i32)
}

/// The luck of one cell of the world: always the same for the same cell.
fn luck(i: i32, j: i32, salt: u64) -> Noise {
    Noise(
        (i as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (j as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
            ^ salt,
    )
}

/// Trees, pines, birches, blossoms, bushes and ferns, made once in a few variants and
/// then copied: the chunks are made quickly.
#[derive(Clone, Copy)]
enum Kit {
    Tree,
    DarkTree,
    Birch,
    Pine,
    SnowPine,
    Blossom,
    Fruit,
    Bush,
    BerryBush,
    Fern,
}

fn kit(k: Kit, roll: f32) -> &'static Mesh {
    use crate::nature::*;
    static KITS: OnceLock<Vec<Vec<Mesh>>> = OnceLock::new();
    let kits = KITS.get_or_init(|| {
        let mut n = Noise(31337);
        let four = |f: &mut dyn FnMut(&mut Noise, usize) -> Mesh, n: &mut Noise| -> Vec<Mesh> {
            (0..4).map(|i| f(n, i)).collect()
        };
        vec![
            four(
                &mut |n, i| {
                    tree_detail(
                        2.2 + i as f32 * 0.35,
                        mix(hex("#3fa86a"), hex("#9ad06a"), i as f32 * 0.2),
                        n,
                        8,
                    )
                },
                &mut n,
            ),
            four(
                &mut |n, i| {
                    tree_detail(
                        2.6 + i as f32 * 0.3,
                        mix(hex("#2f8a55"), hex("#3fa86a"), i as f32 * 0.2),
                        n,
                        8,
                    )
                },
                &mut n,
            ),
            four(&mut |n, i| birch(2.8 + i as f32 * 0.4, n), &mut n),
            four(&mut |n, i| pine(3.6 + i as f32 * 0.8, n), &mut n),
            four(
                &mut |n, i| {
                    pine(3.4 + i as f32 * 0.7, n)
                        .paint(|p, c| mix(c, hex("#f4f8ff"), if p[1] > 0.6 { 0.55 } else { 0.0 }))
                },
                &mut n,
            ),
            four(&mut |n, i| blossom(2.2 + i as f32 * 0.25, n, false), &mut n),
            four(&mut |n, i| blossom(2.2 + i as f32 * 0.25, n, true), &mut n),
            four(
                &mut |n, i| {
                    bush(
                        0.5 + i as f32 * 0.12,
                        mix(hex("#2f7a4f"), hex("#5fae5a"), i as f32 * 0.25),
                        false,
                        n,
                    )
                },
                &mut n,
            ),
            four(
                &mut |n, i| {
                    bush(
                        0.5 + i as f32 * 0.12,
                        mix(hex("#2f7a4f"), hex("#5fae5a"), i as f32 * 0.25),
                        true,
                        n,
                    )
                },
                &mut n,
            ),
            four(&mut |n, i| fern_clump(0.6 + i as f32 * 0.12, n), &mut n),
        ]
    });
    let list = &kits[k as usize];
    &list[((roll * list.len() as f32) as usize).min(list.len() - 1)]
}

/// What a chunk holds while it is being made.
#[derive(Default)]
struct Out {
    grass: Mesh,
    props: Mesh,
    parts: Vec<Part>,
}

const PETALS: [&str; 6] = [
    "#ffd45c", "#ff8a9c", "#c4b2ff", "#ffffff", "#7cc7ff", "#ff9a5a",
];

/// One cell of the valley: the vegetation of its place (as it was drawn for the valley:
/// woods, flower borders along the paths, meadows in bloom, reeds and lilies, rocks,
/// butterflies).
fn valley_cell(px: f32, pz: f32, h: f32, n: &mut Noise, out: &mut Out) {
    use crate::nature::*;
    let density = Noise(31);
    let woods = Noise(57);
    let blooms = Noise(91);
    let path = path_distance(px, pz);
    let place = koru_core::world::region_at(decimetres(px, pz));
    let c = metres(region(place).center);
    let at = [px, h - 0.02, pz];
    // The water: lilies on it, reeds on its banks.
    let stream_d = stream_at(px, pz).0;
    let bank = if place == PlaceId::River {
        None
    } else {
        crate::world::shore(place, px - c[0], pz - c[1] + 1.0)
    };
    let bank = bank.or_else(|| {
        (stream_d > STREAM_HALF + 0.2 && stream_d < STREAM_HALF + 1.6).then_some(false)
    });
    match bank {
        Some(true) => {
            if n.rand() < 0.07 {
                out.props.add(
                    &lily(n),
                    Place::at([px, koru_core::world::POND.2 + 0.02, pz]).rot([
                        0.0,
                        n.range(0.0, 360.0),
                        0.0,
                    ]),
                );
            }
            return;
        }
        Some(false) if n.rand() < 0.45 && path > 1.4 => reeds(&mut out.props, at, n),
        _ => {}
    }
    if path < 1.6 || bare(px, pz) {
        // Pebbles lining the paths.
        if (1.2..1.6).contains(&path) && n.rand() < 0.3 && place != PlaceId::Cave {
            let stone = mix(hex("#9a958c"), hex("#c8c2b4"), n.rand());
            out.props.add(
                &mossy_rock(n.range(0.05, 0.11), stone),
                Place::at(at).rot([0.0, n.range(0.0, 360.0), 0.0]),
            );
        }
        return;
    }
    let l = look(place);
    let d = density.at(px * 0.15, pz * 0.15);
    let wet = matches!(place, PlaceId::Lake | PlaceId::River);
    let rocky = matches!(place, PlaceId::Cave | PlaceId::Cliffs | PlaceId::Summit);
    if place == PlaceId::Cave {
        if n.rand() < 0.05 {
            out.props.add(
                &mossy_rock(n.range(0.3, 0.9), hex("#5a5f73")),
                Place::at(at),
            );
        }
        return;
    }
    let from_heart = ((px - c[0]).powi(2) + (pz - c[1]).powi(2)).sqrt();
    // Grass nearly everywhere, thinner on the rocks.
    let roll = n.rand();
    if roll < 0.8 * d + 0.35 && !(rocky && roll > 0.4) {
        let base = mix(l.low, hex("#1d5a2a"), 0.45);
        let tip = mix(l.high, hex("#b8e86a"), 0.35);
        grass(&mut out.grass, at, n.range(0.28, 0.5), base, tip, n);
    }
    let forest = woods.at(px * 0.045, pz * 0.045) * 0.75 + woods.at(px * 0.14, pz * 0.14) * 0.25;
    let wild = path > 3.5 && from_heart > 8.0;
    let roll = n.rand();
    let spin = Place::at(at).rot([0.0, n.range(0.0, 360.0), 0.0]);
    if wild && forest > 0.5 {
        // The woods.
        if roll < 0.11 {
            let kind = n.rand();
            let pick = n.rand();
            let k = match place {
                PlaceId::Cliffs | PlaceId::Summit | PlaceId::Lake => {
                    if kind < 0.8 {
                        Kit::Pine
                    } else {
                        Kit::Birch
                    }
                }
                PlaceId::Grove => {
                    if kind < 0.55 {
                        Kit::DarkTree
                    } else if kind < 0.75 {
                        Kit::Birch
                    } else {
                        Kit::Pine
                    }
                }
                PlaceId::River => {
                    if kind < 0.4 {
                        Kit::Birch
                    } else if kind < 0.8 {
                        Kit::Tree
                    } else {
                        Kit::Pine
                    }
                }
                _ => {
                    if kind < 0.5 {
                        Kit::Tree
                    } else if kind < 0.72 {
                        Kit::Birch
                    } else if kind < 0.86 {
                        Kit::Blossom
                    } else {
                        Kit::Fruit
                    }
                }
            };
            out.props.add(kit(k, pick), spin);
        } else if roll < 0.24 && !rocky {
            let k = if (wet || place == PlaceId::Grove) && n.rand() < 0.5 {
                Kit::Fern
            } else if n.rand() < 0.25 {
                Kit::BerryBush
            } else {
                Kit::Bush
            };
            out.props.add(kit(k, n.rand()), spin);
        } else if roll < 0.28 {
            if wet || place == PlaceId::Grove {
                out.props.add(&mushroom(n.range(0.2, 0.4)), Place::at(at));
            } else {
                out.props
                    .add(&mossy_rock(n.range(0.15, 0.4), hex("#8a95a5")), spin);
            }
        } else if roll < 0.295 {
            out.props.add(&stump(n.range(0.7, 1.1)), spin);
        } else if roll < 0.305 {
            out.props.add(&fallen_log(n.range(1.6, 2.8)), spin);
        }
        return;
    }
    if !rocky && path < 3.0 {
        // Along the paths: a border of flowers and a few bushes.
        if roll < 0.2 {
            let color = hex(PETALS[(n.rand() * 6.0) as usize % 6]);
            small_flowers(&mut out.props, at, color, n);
        } else if roll < 0.23 {
            out.props
                .add(kit(Kit::BerryBush, n.rand()), spin.uniform(0.7));
        }
        return;
    }
    let meadow = blooms.at(px * 0.08, pz * 0.08);
    if !rocky && meadow > 0.52 && roll < 0.45 {
        // A meadow in bloom, mostly of one colour.
        let main = hex(PETALS[((meadow * 37.0) as usize) % 6]);
        let color = if n.rand() < 0.75 {
            main
        } else {
            hex("#ffffff")
        };
        small_flowers(&mut out.props, at, color, n);
    } else if roll < 0.04 && !rocky {
        let color = hex(PETALS[(n.rand() * 6.0) as usize % 6]);
        flowers(&mut out.props, at, color, n);
    } else if roll < 0.055 {
        out.props
            .add(&mossy_rock(n.range(0.12, 0.35), hex("#8a95a5")), spin);
    } else if roll < 0.085 && wild {
        let k = if n.rand() < 0.3 {
            Kit::BerryBush
        } else {
            Kit::Bush
        };
        out.props.add(kit(k, n.rand()), spin);
    } else if roll < 0.1 + (forest - 0.3).max(0.0) * 0.15 && from_heart > 7.0 && path > 4.5 {
        // A lone tree in the open.
        let k = if matches!(place, PlaceId::Cliffs | PlaceId::Lake | PlaceId::Summit)
            || n.rand() < 0.3
        {
            Kit::Pine
        } else if n.rand() < 0.3 {
            if n.rand() < 0.5 {
                Kit::Fruit
            } else {
                Kit::Blossom
            }
        } else {
            Kit::Tree
        };
        out.props.add(kit(k, n.rand()), spin);
    } else if roll < 0.1015 + (forest - 0.3).max(0.0) * 0.15
        && matches!(
            place,
            PlaceId::Meadow | PlaceId::Grove | PlaceId::Camp | PlaceId::River
        )
    {
        butterfly_at(at, n, out);
    }
}

fn butterfly_at(at: V3, n: &mut Noise, out: &mut Out) {
    let color = [
        hex("#ffd45c"),
        hex("#ff8a72"),
        hex("#7cc7ff"),
        hex("#c4b2ff"),
    ][(n.rand() * 4.0) as usize % 4];
    let fly = [at[0], at[1] + n.range(0.6, 1.4), at[2]];
    let mesh = Mesh::default().with(&crate::nature::butterfly(color), Place::at(fly));
    out.parts.push(Part::moving(
        "butterfly",
        fly,
        mesh,
        crate::anim::Anim::Float,
        n.rand(),
        3.0,
    ));
}

/// One cell of the wild lands: the vegetation of its biome.
fn wild_cell(px: f32, pz: f32, h: f32, biome: Biome, n: &mut Noise, out: &mut Out) {
    use crate::nature::*;
    let at = [px, h - 0.02, pz];
    let spin = Place::at(at).rot([0.0, n.range(0.0, 360.0), 0.0]);
    let size = n.range(0.85, 1.2);
    // Under the water of a lake: lilies; on its shore: reeds. By the sea, coral and shells;
    // nothing on the quays of the city.
    if h < WATER + 0.35 {
        use crate::realms::Kit as Far;
        use koru_core::lands::Land;
        let deep = h < WATER - 0.05;
        let roll = n.rand();
        match biome.land() {
            Land::Nereids | Land::Awakening => {
                let (k, many) = if deep {
                    (Far::Coral, 0.05)
                } else {
                    (Far::Shell, 0.06)
                };
                if roll < many && h > WATER - 1.1 {
                    let mesh = crate::realms::kit(k, n.rand());
                    out.props.add(mesh, spin.uniform(size * 1.5));
                }
            }
            Land::Abyss => {
                if !deep && roll < 0.1 {
                    let mesh = crate::realms::kit(Far::Glowcap, n.rand());
                    out.props.add(mesh, spin.uniform(0.4));
                }
            }
            Land::Azure | Land::RedAsh | Land::WhiteRealm => {}
            _ if deep => {
                if h > WATER - 0.9 && roll < 0.05 {
                    out.props.add(
                        &lily(n),
                        Place::at([px, WATER + 0.01, pz]).rot([0.0, n.range(0.0, 360.0), 0.0]),
                    );
                }
            }
            _ => {
                if roll < 0.4 {
                    reeds(&mut out.props, at, n);
                }
            }
        }
        return;
    }
    let woods = Noise(58).at(px * 0.05, pz * 0.05);
    let blooms = Noise(92).at(px * 0.07, pz * 0.07);
    let high_up = h > 16.0;
    // Not on the floor of a site.
    if koru_core::lands::sites_near(decimetres(px, pz), 125)
        .next()
        .is_some()
    {
        return;
    }
    if let Some((grassy, base, tip)) = crate::realms::blades(biome)
        && n.rand() < if high_up { grassy * 0.2 } else { grassy }
    {
        grass(&mut out.grass, at, n.range(0.28, 0.5), base, tip, n);
    }
    // What the far lands alone have.
    if let Some((k, big)) = crate::realms::growth(biome, n) {
        out.props
            .add(crate::realms::kit(k, n.rand()), spin.uniform(big));
        return;
    }
    let roll = n.rand();
    match biome {
        Biome::Plains => {
            if blooms > 0.55 && roll < 0.35 {
                let main = hex(PETALS[((blooms * 41.0) as usize) % 6]);
                small_flowers(&mut out.props, at, main, n);
            } else if roll < 0.035 {
                flowers(
                    &mut out.props,
                    at,
                    hex(PETALS[(n.rand() * 6.0) as usize % 6]),
                    n,
                );
            } else if roll < 0.045 {
                out.props
                    .add(kit(Kit::BerryBush, n.rand()), spin.uniform(size));
            } else if roll < 0.05 + woods * 0.012 {
                let k = if n.rand() < 0.3 {
                    Kit::Blossom
                } else {
                    Kit::Tree
                };
                out.props.add(kit(k, n.rand()), spin.uniform(size));
            } else if roll < 0.062 {
                out.props
                    .add(&mossy_rock(n.range(0.12, 0.4), hex("#8a95a5")), spin);
            } else if roll < 0.064 {
                butterfly_at(at, n, out);
            }
        }
        Biome::Forest => {
            if roll < 0.13 {
                let kind = n.rand();
                let k = if kind < 0.45 {
                    Kit::DarkTree
                } else if kind < 0.7 {
                    Kit::Tree
                } else if kind < 0.85 {
                    Kit::Pine
                } else {
                    Kit::Birch
                };
                out.props.add(kit(k, n.rand()), spin.uniform(size));
            } else if roll < 0.22 {
                let k = if n.rand() < 0.5 { Kit::Fern } else { Kit::Bush };
                out.props.add(kit(k, n.rand()), spin);
            } else if roll < 0.235 {
                out.props.add(&mushroom(n.range(0.2, 0.4)), Place::at(at));
            } else if roll < 0.245 {
                out.props.add(&stump(n.range(0.7, 1.1)), spin);
            } else if roll < 0.252 {
                out.props.add(&fallen_log(n.range(1.6, 2.8)), spin);
            }
        }
        Biome::Hills => {
            if roll < 0.05 {
                out.props
                    .add(&mossy_rock(n.range(0.3, 1.1), hex("#9a958c")), spin);
            } else if roll < 0.075 {
                out.props.add(kit(Kit::Bush, n.rand()), spin.uniform(size));
            } else if roll < 0.09 {
                out.props.add(kit(Kit::Pine, n.rand()), spin.uniform(size));
            } else if roll < 0.1 {
                flowers(
                    &mut out.props,
                    at,
                    hex(PETALS[(n.rand() * 6.0) as usize % 6]),
                    n,
                );
            }
        }
        Biome::Lakes => {
            if roll < 0.035 {
                out.props.add(kit(Kit::Birch, n.rand()), spin.uniform(size));
            } else if roll < 0.06 {
                out.props.add(kit(Kit::Fern, n.rand()), spin);
            } else if roll < 0.1 && blooms > 0.5 {
                small_flowers(&mut out.props, at, hex("#ffffff"), n);
            }
        }
        Biome::Ridges | Biome::Pines => {
            if roll < 0.07 {
                out.props
                    .add(&mossy_rock(n.range(0.4, 1.6), hex("#8a8a8e")), spin);
            } else if roll < if biome == Biome::Pines { 0.17 } else { 0.1 } && !high_up {
                out.props.add(kit(Kit::Pine, n.rand()), spin.uniform(size));
            } else if roll < 0.12 && high_up {
                out.props
                    .add(kit(Kit::SnowPine, n.rand()), spin.uniform(size * 0.8));
            }
        }
        Biome::Snow => {
            if roll < 0.035 {
                out.props
                    .add(kit(Kit::SnowPine, n.rand()), spin.uniform(size));
            } else if roll < 0.06 {
                let rock = mossy_rock(n.range(0.3, 1.2), hex("#a8b0b8")).paint(|p, c| {
                    if p[1] > 0.15 {
                        mix(c, hex("#ffffff"), 0.7)
                    } else {
                        c
                    }
                });
                out.props.add(&rock, spin);
            }
        }
        Biome::Glade => {
            if roll < 0.05 {
                out.props.add(kit(Kit::Fern, n.rand()), spin);
            } else if roll < 0.3 && blooms > 0.5 {
                small_flowers(&mut out.props, at, hex("#f4f0ff"), n);
            } else if roll < 0.31 {
                butterfly_at(at, n, out);
            }
        }
        Biome::Canopy => {
            if roll < 0.05 {
                out.props.add(kit(Kit::Fern, n.rand()), spin.uniform(1.4));
            } else if roll < 0.07 {
                out.props
                    .add(kit(Kit::DarkTree, n.rand()), spin.uniform(size * 1.3));
            }
        }
        Biome::Isles | Biome::Oasis => {
            if roll < 0.03 {
                out.props.add(kit(Kit::Fern, n.rand()), spin);
            } else if roll < 0.12 && blooms > 0.55 {
                small_flowers(
                    &mut out.props,
                    at,
                    hex(PETALS[(blooms * 41.0) as usize % 6]),
                    n,
                );
            }
        }
        Biome::Gardens | Biome::Bloom => {
            if roll < 0.2 && blooms > 0.42 {
                small_flowers(
                    &mut out.props,
                    at,
                    hex(PETALS[(blooms * 61.0) as usize % 6]),
                    n,
                );
            } else if roll < 0.215 {
                butterfly_at(at, n, out);
            }
        }
        Biome::Ashes | Biome::Galleries | Biome::Canyon if roll < 0.03 => {
            let c = match biome {
                Biome::Ashes => "#5a484a",
                Biome::Canyon => "#b8704a",
                _ => "#4c5274",
            };
            let rock = Mesh::ellipsoid([0.5, 0.34, 0.42], hex(c), 7).faceted();
            out.props.add(&rock, spin.uniform(size));
        }
        _ => {}
    }
}

/// How far around a chunk (metres) the props of its neighbours count for its shadows: a
/// tree just over the edge shades this side too, and the land is the same shade on both
/// sides of the edge. The sun of the shadows throws them towards −X and +Z, so the props
/// on the +X and −Z sides reach further in (a shadow's length and a crown's width) than
/// the others (the blur).
const SHADE_UPWIND: usize = 8;
const SHADE_DOWNWIND: usize = 3;
/// How far the blur of the shadows reaches (metres): they are worked out this much beyond
/// the chunk, then cut, so that its edges are blurred as its middle is.
const SHADE_BLUR: usize = 2;

/// Soft shadows of the props on a chunk's land, one value per metre.
fn shadows(x0: f32, z0: f32, heights: &dyn Fn(f32, f32) -> f32, props: &[&[V3]]) -> Vec<f32> {
    let b = SHADE_BLUR;
    let n = CHUNK as usize + 1 + 2 * b;
    let (x0, z0) = (x0 - b as f32, z0 - b as f32);
    let mut v = vec![0.0f32; n * n];
    let sun = normalize([-0.35, -0.85, 0.4]);
    for p in props.iter().flat_map(|m| m.iter()) {
        let above = p[1] - heights(p[0], p[2]);
        if above < 0.08 {
            continue;
        }
        let k = above / -sun[1];
        // The metre it falls on, rounded in the world's coordinates: the same for every
        // chunk that sees it.
        let x = (p[0] + sun[0] * k).round() - x0;
        let z = (p[2] + sun[2] * k).round() - z0;
        if x < 0.0 || z < 0.0 {
            continue;
        }
        let (i, j) = (x as usize, z as usize);
        if i < n && j < n {
            v[i * n + j] += 1.0;
        }
    }
    for _ in 0..2 {
        let mut out = vec![0.0f32; n * n];
        for i in 0..n {
            for j in 0..n {
                let (mut sum, mut count) = (0.0, 0.0);
                for di in -1i32..=1 {
                    for dj in -1i32..=1 {
                        let (a, b) = (i as i32 + di, j as i32 + dj);
                        if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                            sum += v[a as usize * n + b as usize];
                            count += 1.0;
                        }
                    }
                }
                out[i * n + j] = sum / count;
            }
        }
        v = out;
    }
    let c = CHUNK as usize + 1;
    (0..c * c)
        .map(|k| 1.0 - (-v[(k / c + b) * n + k % c + b] * 0.035).exp())
        .collect()
}

/// The props of the valley that stand on a chunk (for its shadows).
fn valley_props_on(ix: i32, iz: i32) -> &'static [V3] {
    static ON: OnceLock<std::collections::HashMap<(i32, i32), Vec<V3>>> = OnceLock::new();
    let on = ON.get_or_init(|| {
        let mut map: std::collections::HashMap<(i32, i32), Vec<V3>> = Default::default();
        for p in valley().parts.iter().filter(|p| p.name == "props") {
            for v in &p.mesh.positions {
                map.entry(chunk_of(v[0], v[2])).or_default().push(*v);
            }
        }
        map
    });
    on.get(&(ix, iz)).map_or(&[], |v| v.as_slice())
}

/// A chunk of the world: its land (darker in the shade of its props), the grass far from
/// the player, its trees, bushes, flowers and rocks, the water of its lakes, and its
/// butterflies. The same chunk is always the same.
pub fn chunk(ix: i32, iz: i32) -> Model {
    let (x0, z0) = (ix as f32 * CHUNK, iz as f32 * CHUNK);
    let n = CHUNK as usize;
    let (up, down) = (SHADE_UPWIND, SHADE_DOWNWIND);
    // The heights, one per metre, with a border for the slopes and the margin of the
    // shadows: from −X (downwind) and −Z (upwind).
    let size = n + 3 + up + down;
    let (gx0, gz0) = (x0 - 1.0 - down as f32, z0 - 1.0 - up as f32);
    let mut grid = vec![0.0f32; size * size];
    for i in 0..size {
        for j in 0..size {
            grid[i * size + j] = ground_height(gx0 + i as f32, gz0 + j as f32);
        }
    }
    let get = |i: usize, j: usize| grid[(i + down).min(size - 1) * size + (j + up).min(size - 1)];
    let height = |x: f32, z: f32| {
        let fx = (x - gx0).clamp(0.0, (size - 2) as f32);
        let fz = (z - gz0).clamp(0.0, (size - 2) as f32);
        let (i, j) = (fx as usize, fz as usize);
        let (tx, tz) = (fx - i as f32, fz - j as f32);
        let at = |i: usize, j: usize| grid[i.min(size - 1) * size + j.min(size - 1)];
        let a = at(i, j) + (at(i + 1, j) - at(i, j)) * tx;
        let b = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * tx;
        a + (b - a) * tz
    };
    // What grows on each cell (the same whichever chunk asks).
    let cell = |gx: i32, gz: i32, out: &mut Out| {
        let mut luck = luck(gx, gz, 2026);
        let px = gx as f32 + 0.5 + luck.range(-0.45, 0.45);
        let pz = gz as f32 + 0.5 + luck.range(-0.45, 0.45);
        let h = height(px, pz);
        // Nothing grows on the streets and in the gardens of the villages, nor around
        // the Great Koru.
        if crate::open::near_great_koru(px, pz, 6.5)
            || koru_core::story::settlements_near(decimetres(px, pz), 30)
                .iter()
                .any(|s| {
                    let d = ((px - s.at[0] as f32 / 10.0).powi(2)
                        + (pz - s.at[1] as f32 / 10.0).powi(2))
                    .sqrt();
                    d < s.radius as f32 / 10.0 + 2.0
                })
        {
            return;
        }
        match koru_core::world::biome(decimetres(px, pz)) {
            None => valley_cell(px, pz, ground_height(px, pz), &mut luck, out),
            Some(b) => wild_cell(px, pz, h, b, &mut luck, out),
        }
    };
    let mut out = Out::default();
    // The props of the neighbours near the edge: only for the shadows.
    let mut near = Out::default();
    let (gx, gz) = (ix * n as i32, iz * n as i32);
    let (up, down) = (up as i32, down as i32);
    for ci in -down..n as i32 + up {
        for cj in -up..n as i32 + down {
            let inside = (0..n as i32).contains(&ci) && (0..n as i32).contains(&cj);
            cell(gx + ci, gz + cj, if inside { &mut out } else { &mut near });
        }
    }
    // The land, darker in the shade of the props, its own and its neighbours'.
    let mut casters: Vec<&[V3]> = vec![&out.props.positions, &near.props.positions];
    for di in -1..=1 {
        for dj in -1..=1 {
            casters.push(valley_props_on(ix + di, iz + dj));
        }
    }
    let shade = shadows(x0, z0, &height, &casters);
    let mut land_mesh = Mesh::default();
    let row = n + 1;
    let mut low = f32::MAX;
    for i in 0..row {
        for j in 0..row {
            let (x, z) = (x0 + i as f32, z0 + j as f32);
            let h = get(i + 1, j + 1);
            low = low.min(h);
            let dx = (get(i + 2, j + 1) - get(i, j + 1)) / 2.0;
            let dz = (get(i + 1, j + 2) - get(i + 1, j)) / 2.0;
            let normal = normalize([-dx, 1.0, -dz]);
            let mut c = land(x, z, h, 1.0 - normal[1]);
            let s = shade[i * row + j] * 0.5;
            c = [
                c[0] * (1.0 - s),
                c[1] * (1.0 - s * 0.9),
                c[2] * (1.0 - s * 0.6),
                c[3],
            ];
            land_mesh.positions.push([x, h, z]);
            land_mesh.normals.push(normal);
            land_mesh.colors.push(c);
        }
    }
    let r = row as u32;
    for i in 0..r - 1 {
        for j in 0..r - 1 {
            let a = i * r + j;
            // Facing up: cross(b - a, c - a) points up.
            land_mesh
                .indices
                .extend([a, a + 1, a + r, a + r, a + 1, a + r + 1]);
        }
    }
    // The buildings of the villages and the houses alone whose door is in this chunk.
    let middle = decimetres(x0 + CHUNK / 2.0, z0 + CHUNK / 2.0);
    let mut built = Mesh::default();
    for s in koru_core::story::settlements_near(middle, (CHUNK * 10.0) as i32) {
        for b in koru_core::story::buildings(&s) {
            let (bx, bz) = (b.at[0] as f32 / 10.0, b.at[1] as f32 / 10.0);
            if chunk_of(bx, bz) != (ix, iz) {
                continue;
            }
            built.add(
                &crate::village::building(&b),
                Place::at([bx, ground_height(bx, bz), bz]).rot([0.0, b.yaw as f32, 0.0]),
            );
        }
    }
    for ([bx, bz], yaw, mesh) in crate::realms::city(x0, z0, CHUNK) {
        built.add(
            &mesh,
            Place::at([bx, ground_height(bx, bz) - 0.05, bz]).rot([0.0, yaw, 0.0]),
        );
    }
    let mut parts = vec![Part::fixed("land", land_mesh)];
    if !built.positions.is_empty() {
        parts.push(Part::fixed("buildings", built.faceted()));
    }
    if !out.grass.positions.is_empty() {
        parts.push(Part::fixed("grass", out.grass));
    }
    // The props in four squares, so that engines draw only those in sight, in full up
    // close and their lighter copy far away (see `PROPS_NEAR`).
    let half = CHUNK / 2.0;
    let quarter = |p: V3| usize::from(p[0] - x0 >= half) + 2 * usize::from(p[2] - z0 >= half);
    for props in out.props.split(4, quarter) {
        if !props.positions.is_empty() {
            parts.push(Part::fixed("props_far", props.simplified(FAR_CELL)));
            parts.push(Part::fixed("props", props));
        }
    }
    // The water of the lakes of the wild lands.
    let in_valley = koru_core::world::in_valley(decimetres(x0 + 16.0, z0 + 16.0));
    if low < WATER && !in_valley {
        // In tiles of 8 metres, a little lighter where the land is near.
        let mut water = Mesh::default();
        let (deep, edge) = crate::realms::water(koru_core::lands::land_at(middle));
        let tiles = 4u32;
        let step = CHUNK / tiles as f32;
        for i in 0..=tiles {
            for j in 0..=tiles {
                let (x, z) = (x0 + i as f32 * step, z0 + j as f32 * step);
                let depth = (WATER - height(x, z)).clamp(0.0, 1.0);
                water.positions.push([x, WATER, z]);
                water.normals.push([0.0, 1.0, 0.0]);
                water.colors.push(mix(edge, deep, depth));
            }
        }
        let r = tiles + 1;
        for i in 0..tiles {
            for j in 0..tiles {
                let a = i * r + j;
                water
                    .indices
                    .extend([a, a + 1, a + r, a + r, a + 1, a + r + 1]);
            }
        }
        parts.push(Part::fixed("water", water));
    }
    parts.extend(out.parts);
    Model {
        parts,
        environment: None,
    }
}

/// The valley's own landmarks, always there: the props and moving parts of every place
/// around its heart, the stream, the signposts, lanterns, fence and stepping stones.
pub fn valley() -> Model {
    static VALLEY: OnceLock<Model> = OnceLock::new();
    VALLEY
        .get_or_init(|| {
            let mut parts = Vec::new();
            for r in &REGIONS {
                let c = metres(r.center);
                let origin = [c[0], c[1] - 1.0];
                let l = look(r.place);
                let mut noise = Noise(l.seed * 104_729);
                let ground = |x: f32, z: f32| ground_height(origin[0] + x, origin[1] + z);
                let (props, moving) = decorate(r.place, &l, &ground, &mut noise);
                parts.push(Part::fixed(
                    "props",
                    Mesh::default().with(&props, Place::at([origin[0], 0.0, origin[1]])),
                ));
                for mut p in moving {
                    // The river's own water: the stream takes its place in the open world.
                    if r.place == PlaceId::River && p.name == "water" {
                        continue;
                    }
                    // The lake's water: at the level of the pond dug in the valley.
                    if r.place == PlaceId::Lake && p.name == "water" {
                        p.pivot[1] += koru_core::world::POND.2 - crate::world::LAKE_WATER;
                    }
                    p.pivot = [p.pivot[0] + origin[0], p.pivot[1], p.pivot[2] + origin[1]];
                    parts.push(p);
                }
            }
            let mut furniture = Mesh::default();
            details(&mut furniture);
            parts.push(Part::fixed("props", furniture));
            parts.push(Part::fixed("water", stream_water()));
            Model {
                parts,
                environment: Some(crate::open::environment(PlaceId::Camp)),
            }
        })
        .clone()
}

/// The chunks around `(x, z)` within `radius` metres, nearest first.
pub fn chunks_around(x: f32, z: f32, radius: f32) -> Vec<(i32, i32)> {
    let (cx, cz) = chunk_of(x, z);
    let r = (radius / CHUNK).ceil() as i32 + 1;
    let mut list: Vec<((i32, i32), f32)> = Vec::new();
    for i in cx - r..=cx + r {
        for j in cz - r..=cz + r {
            let (mx, mz) = ((i as f32 + 0.5) * CHUNK, (j as f32 + 0.5) * CHUNK);
            let d = ((mx - x).powi(2) + (mz - z).powi(2)).sqrt() - CHUNK * 0.71;
            if d <= radius {
                list.push(((i, j), d));
            }
        }
    }
    list.sort_by(|a, b| a.1.total_cmp(&b.1));
    list.into_iter().map(|(c, _)| c).collect()
}

/// The valley and every chunk over it, in one model: for pictures of the whole valley.
pub fn open_world() -> Model {
    let mut model = valley();
    let (min, max) = (metres(koru_core::world::MIN), metres(koru_core::world::MAX));
    let (a, b) = (chunk_of(min[0], min[1]), chunk_of(max[0], max[1]));
    for i in a.0..=b.0 {
        for j in a.1..=b.1 {
            model.parts.extend(chunk(i, j).parts);
        }
    }
    model
}

fn details(props: &mut Mesh) {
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
