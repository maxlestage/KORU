//! The signs (`koru_core::sign`): what each species wears that no other does. Each is made
//! about 0.3 tall, standing on the origin and facing −Z; then it is set on a head, a back,
//! a tail… whatever the body.

use std::f32::consts::{PI, TAU};

use koru_core::kin::{Look, Plan};
use koru_core::sign::{Kind, Spot};

use super::charm::{front, petal};
use super::{Colors, Frame, ball, curve, deep, ell, light_of, limb, pale, tier};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix};
use crate::model::Part;
use crate::village::cuboid;

/// What it is made of: the colours of the one that wears it.
#[derive(Clone, Copy)]
struct Paint {
    main: Rgba,
    body: Rgba,
    soft: Rgba,
    light: Rgba,
}

fn put(m: &mut Mesh, mesh: &Mesh, at: V3, turn: V3) {
    m.add(mesh, Place::at(at).rot(turn));
}

/// A round outline whose radius goes with the angle.
fn outline(n: usize, radius: impl Fn(f32) -> f32) -> Vec<[f32; 2]> {
    (0..n)
        .map(|k| {
            let a = TAU * k as f32 / n as f32 + PI / 2.0;
            let r = radius(k as f32 / n as f32);
            [a.cos() * r, a.sin() * r]
        })
        .collect()
}

/// A star of `n` points.
fn star(n: usize, outer: f32, inner: f32, depth: f32, color: Rgba) -> Mesh {
    let points = outline(n * 2, |t| {
        let k = (t * (n * 2) as f32).round() as usize;
        if k.is_multiple_of(2) { outer } else { inner }
    });
    Mesh::plate(&points, depth, color, deep(color, 0.25))
}

/// A ring around the vertical, of radius `r`.
fn hoop(m: &mut Mesh, at: V3, r: f32, thick: f32, color: Rgba) {
    let path: Vec<V3> = (0..=24)
        .map(|k| {
            let a = TAU * k as f32 / 24.0;
            [at[0] + a.cos() * r, at[1], at[2] + a.sin() * r]
        })
        .collect();
    m.add(
        &Mesh::tube(&path, |_| thick, |_| color, 7),
        Place::at([0.0; 3]),
    );
}

/// A ring facing us, of radius `r`.
fn wheel(m: &mut Mesh, at: V3, r: f32, thick: f32, color: Rgba) {
    let path: Vec<V3> = (0..=24)
        .map(|k| {
            let a = TAU * k as f32 / 24.0;
            [at[0] + a.cos() * r, at[1] + a.sin() * r, at[2]]
        })
        .collect();
    m.add(
        &Mesh::tube(&path, |_| thick, |_| color, 7),
        Place::at([0.0; 3]),
    );
}

fn drop_shape(size: f32, color: Rgba) -> Mesh {
    let path: Vec<V3> = (0..=10)
        .map(|i| [0.0, size * i as f32 / 10.0, 0.0])
        .collect();
    let tip = pale(color, 0.4);
    Mesh::tube(
        &path,
        move |t| size * 0.36 * (1.0 - t).powf(0.75) * (t * 14.0).min(1.0).sqrt() + 0.002,
        move |t| mix(color, tip, t),
        12,
    )
}

/// A tree's leaves in a round heap.
fn foliage(m: &mut Mesh, at: V3, r: f32, color: Rgba) {
    for (k, (x, y, z)) in [
        (0.0f32, 0.55f32, 0.0f32),
        (-0.6, 0.0, 0.1),
        (0.6, 0.05, 0.1),
        (0.0, 0.0, -0.55),
        (0.0, 0.05, 0.6),
    ]
    .into_iter()
    .enumerate()
    {
        let c = if k % 2 == 0 { color } else { pale(color, 0.18) };
        ball(
            m,
            r * 0.72,
            c,
            [at[0] + x * r, at[1] + y * r, at[2] + z * r],
        );
    }
}

/// The sign itself.
fn make(kind: Kind, p: Paint) -> Mesh {
    let mut m = Mesh::default();
    let Paint {
        main,
        body,
        soft,
        light,
    } = p;
    let ivory = hex("#fff6e4");
    let wood = mix(hex("#a9764a"), main, 0.15);
    let gold = mix(hex("#ffc93f"), main, 0.2);
    let steel = mix(hex("#c3cfdd"), main, 0.2);
    let stone = mix(hex("#a9a49a"), body, 0.35);
    let green = mix(hex("#6fc25a"), main, 0.25);
    match kind {
        Kind::Toadstools => {
            for (x, z, s) in [
                (0.0f32, 0.0f32, 1.0f32),
                (0.1, 0.05, 0.6),
                (-0.09, -0.02, 0.7),
            ] {
                let h = 0.17 * s;
                limb(
                    &mut m,
                    &[[x, -0.03, z], [x, h, z]],
                    0.035 * s,
                    0.028 * s,
                    ivory,
                );
                ell(
                    &mut m,
                    [0.1 * s, 0.065 * s, 0.1 * s],
                    main,
                    [x, h + 0.02, z],
                );
                for a in [0.4f32, 1.9, 3.3, 4.8] {
                    ell(
                        &mut m,
                        [0.02 * s, 0.012 * s, 0.02 * s],
                        ivory,
                        [
                            x + a.cos() * 0.055 * s,
                            h + 0.075 * s,
                            z + a.sin() * 0.055 * s,
                        ],
                    );
                }
            }
        }
        Kind::Flower | Kind::Sunflower | Kind::Rose => {
            let (n, long, wide, color, heart) = match kind {
                Kind::Flower => (6, 0.13, 0.06, main, hex("#ffd45c")),
                Kind::Sunflower => (14, 0.12, 0.034, hex("#ffc527"), hex("#7a4a28")),
                _ => (
                    5,
                    0.12,
                    0.07,
                    mix(hex("#ff7fa8"), main, 0.3),
                    hex("#ffe58a"),
                ),
            };
            let y = 0.17;
            limb(
                &mut m,
                &[[0.0, -0.03, 0.02], [0.0, y, 0.01]],
                0.018,
                0.014,
                green,
            );
            for k in 0..n {
                let a = 360.0 * k as f32 / n as f32;
                put(
                    &mut m,
                    &petal(long, wide, color),
                    [0.0, y, 0.0],
                    [0.0, 0.0, a],
                );
            }
            if kind == Kind::Rose {
                for k in 0..5 {
                    let a = 36.0 + 72.0 * k as f32;
                    put(
                        &mut m,
                        &petal(0.075, 0.05, pale(color, 0.35)),
                        [0.0, y, -0.02],
                        [0.0, 0.0, a],
                    );
                }
                for side in [-1.0f32, 1.0] {
                    put(
                        &mut m,
                        &petal(0.14, 0.05, green),
                        [0.0, 0.03, 0.0],
                        [0.0, 0.0, side * 60.0],
                    );
                }
            }
            let r = if kind == Kind::Sunflower { 0.07 } else { 0.04 };
            ell(&mut m, [r, r, r * 0.6], heart, [0.0, y, -0.015]);
        }
        Kind::Tulip => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.0, 0.14, 0.0]],
                0.018,
                0.016,
                green,
            );
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0;
                put(
                    &mut m,
                    &petal(0.17, 0.06, if k % 2 == 0 { main } else { pale(main, 0.25) }),
                    [a.cos() * 0.035, 0.12, a.sin() * 0.035],
                    [a.sin() * 9.0, 90.0 - a.to_degrees(), -a.cos() * 9.0],
                );
            }
            for side in [-1.0f32, 1.0] {
                put(
                    &mut m,
                    &petal(0.17, 0.035, green),
                    [0.0, 0.0, 0.0],
                    [0.0, 0.0, side * 38.0],
                );
            }
        }
        Kind::Clover => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.02, 0.17, 0.0]],
                0.014,
                0.012,
                green,
            );
            for k in 0..4 {
                let a = 45.0 + 90.0 * k as f32;
                for lobe in [-15.0f32, 15.0] {
                    put(
                        &mut m,
                        &petal(0.13, 0.048, green),
                        [0.02, 0.17, 0.0],
                        [0.0, 0.0, a + lobe],
                    );
                }
            }
        }
        Kind::Leaf => {
            let leaf = mix(green, main, 0.4);
            put(&mut m, &petal(0.36, 0.14, leaf), [0.0; 3], [8.0, 0.0, 0.0]);
            let rib = pale(leaf, 0.55);
            limb(
                &mut m,
                &[[0.0, 0.0, -0.045], [0.0, 0.31, -0.02]],
                0.009,
                0.004,
                rib,
            );
            for k in 1..4 {
                let y = 0.07 * k as f32;
                for side in [-1.0f32, 1.0] {
                    limb(
                        &mut m,
                        &[[0.0, y, -0.048], [side * 0.075, y + 0.055, -0.03]],
                        0.006,
                        0.003,
                        rib,
                    );
                }
            }
        }
        Kind::Palm => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.0, 0.1, 0.0]],
                0.035,
                0.028,
                wood,
            );
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0 + 0.3;
                let path = curve(
                    [0.0, 0.1, 0.0],
                    [a.cos() * 0.13, 0.25, a.sin() * 0.13],
                    [a.cos() * 0.25, 0.07, a.sin() * 0.25],
                    7,
                );
                m.add(
                    &Mesh::tube(
                        &path,
                        |t| 0.042 * (PI * (t * 0.92 + 0.05)).sin().max(0.05),
                        move |t| mix(green, pale(green, 0.4), t),
                        6,
                    ),
                    Place::at([0.0; 3]),
                );
            }
        }
        Kind::Acorn => {
            let cup = mix(hex("#8a5a34"), main, 0.2);
            ell(&mut m, [0.15, 0.09, 0.15], cup, [0.0, 0.03, 0.0]);
            for k in 0..3 {
                hoop(
                    &mut m,
                    [0.0, 0.01 + 0.035 * k as f32, 0.0],
                    0.145 - 0.025 * k as f32,
                    0.016,
                    pale(cup, 0.2),
                );
            }
            limb(
                &mut m,
                &[[0.0, 0.1, 0.0], [0.03, 0.2, 0.0]],
                0.02,
                0.016,
                cup,
            );
        }
        Kind::Fir => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.0, 0.08, 0.0]],
                0.03,
                0.03,
                wood,
            );
            let pine = mix(hex("#3f9560"), main, 0.2);
            for (y, r) in [(0.05f32, 0.13f32), (0.13, 0.105), (0.21, 0.075)] {
                m.add(
                    &Mesh::cone(r, 0.14, pine, pale(pine, 0.35), 9),
                    Place::at([0.0, y, 0.0]),
                );
            }
            ball(&mut m, 0.025, light, [0.0, 0.355, 0.0]);
        }
        Kind::Lily => {
            ell(&mut m, [0.2, 0.018, 0.18], green, [0.0, 0.01, 0.0]);
            for (n, long, tilt, color) in
                [(8, 0.13, 62.0f32, main), (5, 0.11, 26.0, pale(main, 0.5))]
            {
                for k in 0..n {
                    let a = TAU * k as f32 / n as f32;
                    put(
                        &mut m,
                        &petal(long, 0.04, color),
                        [0.0, 0.03, 0.0],
                        [a.sin() * tilt, 0.0, -a.cos() * tilt],
                    );
                }
            }
            ball(&mut m, 0.03, hex("#ffd45c"), [0.0, 0.06, 0.0]);
        }
        Kind::Berries => {
            let red = mix(hex("#e8405a"), main, 0.2);
            for (x, y, z) in [
                (0.0f32, 0.07f32, 0.0f32),
                (0.09, 0.05, 0.03),
                (-0.09, 0.05, 0.02),
                (0.04, 0.15, 0.0),
                (-0.05, 0.14, 0.03),
                (0.0, 0.04, -0.08),
            ] {
                ball(&mut m, 0.058, red, [x, y, z]);
                ball(&mut m, 0.013, ivory, [x - 0.018, y + 0.025, z - 0.05]);
            }
            for a in [-50.0f32, 0.0, 50.0] {
                put(
                    &mut m,
                    &petal(0.13, 0.042, green),
                    [0.0, 0.17, 0.02],
                    [0.0, 0.0, a],
                );
            }
        }
        Kind::Wheat => {
            let straw = hex("#f2c14a");
            for a in [-24.0f32, -8.0, 8.0, 24.0] {
                let mut ear = Mesh::default();
                limb(
                    &mut ear,
                    &[[0.0, -0.02, 0.0], [0.0, 0.24, 0.0]],
                    0.01,
                    0.008,
                    straw,
                );
                for k in 0..5 {
                    for side in [-1.0f32, 1.0] {
                        put(
                            &mut ear,
                            &petal(0.06, 0.02, straw),
                            [0.0, 0.16 + 0.03 * k as f32, 0.0],
                            [0.0, 0.0, side * 32.0],
                        );
                    }
                }
                put(&mut m, &ear, [0.0; 3], [0.0, 0.0, a]);
            }
        }
        Kind::Tree => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.0, 0.2, 0.0]],
                0.045,
                0.03,
                wood,
            );
            limb(
                &mut m,
                &[[0.0, 0.1, 0.0], [0.09, 0.2, 0.0]],
                0.02,
                0.014,
                wood,
            );
            foliage(&mut m, [0.0, 0.28, 0.0], 0.14, green);
        }
        Kind::Fern => {
            let path = koru_path(0.13, 1.8, 34);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.034 * (1.0 - t * 0.55),
                    move |t| mix(green, main, t),
                    8,
                ),
                Place::at([0.0, 0.2, 0.0]),
            );
        }
        Kind::Vines => {
            for (k, side) in [-1.0f32, 0.0, 1.0].into_iter().enumerate() {
                let path: Vec<V3> = (0..=18)
                    .map(|i| {
                        let t = i as f32 / 18.0;
                        [
                            side * 0.09 + 0.045 * (t * 8.0 + k as f32).sin(),
                            0.36 * t,
                            0.045 * (t * 8.0 + k as f32).cos(),
                        ]
                    })
                    .collect();
                limb(&mut m, &path, 0.018, 0.01, green);
                for i in [5usize, 10, 15] {
                    put(
                        &mut m,
                        &petal(0.09, 0.034, pale(green, 0.25)),
                        path[i],
                        [0.0, 0.0, if i % 2 == 0 { 58.0 } else { -58.0 }],
                    );
                }
            }
        }
        Kind::Antlers => {
            let horn = pale(wood, 0.35);
            for side in [-1.0f32, 1.0] {
                let beam = curve(
                    [side * 0.06, -0.02, 0.0],
                    [side * 0.24, 0.1, 0.05],
                    [side * 0.2, 0.36, 0.0],
                    9,
                );
                limb(&mut m, &beam, 0.028, 0.013, horn);
                for (i, dx, dy) in [(3usize, 0.0f32, 0.13f32), (5, 0.1, 0.09), (7, 0.09, 0.07)] {
                    let q = beam[i];
                    limb(
                        &mut m,
                        &[q, [q[0] + side * dx - side * 0.02, q[1] + dy, q[2] - 0.05]],
                        0.018,
                        0.009,
                        horn,
                    );
                }
            }
        }
        Kind::RamHorns => {
            let horn = pale(mix(wood, main, 0.3), 0.3);
            for side in [-1.0f32, 1.0] {
                let path: Vec<V3> = (0..=24)
                    .map(|i| {
                        let t = i as f32 / 24.0;
                        let a = 1.9 - t * 5.6;
                        let q = 0.125 * (1.0 - 0.5 * t);
                        [
                            side * (0.13 + 0.07 * t),
                            0.0 + a.sin() * q,
                            0.06 - a.cos() * q,
                        ]
                    })
                    .collect();
                m.add(
                    &Mesh::tube(
                        &path,
                        |t| 0.056 * (1.0 - t * 0.8),
                        move |t| deep(horn, if (t * 11.0).fract() < 0.25 { 0.3 } else { 0.0 }),
                        9,
                    ),
                    Place::at([0.0; 3]),
                );
            }
        }
        Kind::Scallop => {
            let shell = mix(main, hex("#ffd9c8"), 0.3);
            for k in 0..9 {
                let a = -64.0 + 16.0 * k as f32;
                put(
                    &mut m,
                    &petal(
                        0.27 - 0.0009 * a.abs(),
                        0.035,
                        if k % 2 == 0 { shell } else { pale(shell, 0.45) },
                    ),
                    [0.0, 0.02, 0.0],
                    [0.0, 0.0, a],
                );
            }
            ell(&mut m, [0.07, 0.035, 0.035], shell, [0.0, 0.02, 0.0]);
        }
        Kind::Shell => {
            let path: Vec<V3> = (0..=40)
                .map(|i| {
                    let t = i as f32 / 40.0;
                    let a = TAU * 2.2 * t + 2.6;
                    let q = 0.125 * (1.0 - t * 0.9);
                    [a.cos() * q, 0.15 + a.sin() * q, -0.03 * t]
                })
                .collect();
            let (a, b) = (main, pale(soft, 0.2));
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.07 * (1.0 - t * 0.78),
                    move |t| if (t * 15.0).fract() < 0.4 { b } else { a },
                    10,
                ),
                Place::at([0.0; 3]),
            );
        }
        Kind::Coral => {
            let coral = mix(hex("#ff7d6e"), main, 0.35);
            for (a, long) in [(-48.0f32, 0.2f32), (-18.0, 0.3), (12.0, 0.26), (42.0, 0.21)] {
                let mut branch = Mesh::default();
                limb(
                    &mut branch,
                    &[[0.0, -0.02, 0.0], [0.0, long, 0.0]],
                    0.03,
                    0.02,
                    coral,
                );
                ball(&mut branch, 0.03, pale(coral, 0.4), [0.0, long, 0.0]);
                for side in [-1.0f32, 1.0] {
                    let y = long * if side < 0.0 { 0.45 } else { 0.62 };
                    let end = [side * 0.07, y + 0.08, 0.0];
                    limb(&mut branch, &[[0.0, y, 0.0], end], 0.021, 0.017, coral);
                    ball(&mut branch, 0.024, pale(coral, 0.4), end);
                }
                put(&mut m, &branch, [0.0; 3], [0.0, 0.0, a]);
            }
        }
        Kind::Peacock => {
            for k in 0..9 {
                let a = -72.0 + 18.0 * k as f32;
                let mut plume = Mesh::default();
                plume.add(
                    &petal(0.36, 0.055, mix(main, body, 0.25 * (k % 2) as f32)),
                    Place::at([0.0; 3]),
                );
                ell(
                    &mut plume,
                    [0.036, 0.045, 0.022],
                    pale(soft, 0.3),
                    [0.0, 0.29, -0.008],
                );
                ell(
                    &mut plume,
                    [0.022, 0.03, 0.026],
                    light,
                    [0.0, 0.285, -0.012],
                );
                put(&mut m, &plume, [0.0; 3], [0.0, 0.0, a]);
            }
        }
        Kind::Comb => {
            let red = mix(hex("#ff5f57"), main, 0.3);
            for (z, y, r) in [
                (-0.12f32, 0.05f32, 0.055f32),
                (-0.05, 0.1, 0.07),
                (0.04, 0.12, 0.075),
                (0.13, 0.08, 0.065),
            ] {
                ell(&mut m, [0.032, r * 1.35, r], red, [0.0, y, z]);
            }
            ell(&mut m, [0.034, 0.05, 0.17], red, [0.0, 0.01, 0.0]);
        }
        Kind::Sail => {
            // Rays of bone, a skin between them, like a dimetrodon's.
            let skin = pale(main, 0.15);
            let tops: Vec<V3> = (0..7)
                .map(|k| {
                    let t = k as f32 / 6.0;
                    [
                        0.0,
                        0.1 + 0.26 * (PI * (0.12 + 0.76 * t)).sin(),
                        -0.24 + 0.48 * t,
                    ]
                })
                .collect();
            for w in tops.windows(2) {
                m.add(
                    &Mesh::skin(
                        &[[0.0, -0.04, w[0][2]], w[0], w[1], [0.0, -0.04, w[1][2]]],
                        skin,
                    ),
                    Place::at([0.0; 3]),
                );
            }
            for t in tops {
                limb(
                    &mut m,
                    &[[0.0, -0.04, t[2]], t],
                    0.016,
                    0.009,
                    deep(main, 0.25),
                );
            }
        }
        Kind::Plume => {
            let path = curve([0.0, 0.0, 0.0], [0.0, 0.22, 0.24], [0.0, 0.46, -0.02], 12);
            let tip = pale(soft, 0.2);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.04 + 0.1 * (PI * t.powf(0.8)).sin().max(0.0),
                    move |t| if t > 0.7 { tip } else { body },
                    12,
                ),
                Place::at([0.0; 3]),
            );
            ball(&mut m, 0.075, tip, [0.0, 0.44, -0.04]);
        }
        Kind::Paddle => {
            let points: Vec<[f32; 2]> = outline(20, |_| 1.0)
                .iter()
                .map(|q| [q[0] * 0.13, 0.2 + q[1] * 0.2])
                .collect();
            let hide = deep(mix(body, main, 0.6), 0.1);
            m.add(
                &Mesh::plate(&points, 0.05, hide, deep(hide, 0.3)),
                Place::at([0.0; 3]),
            );
            for k in -2..=2 {
                for side in [-1.0f32, 1.0] {
                    let q = k as f32 * 0.07;
                    limb(
                        &mut m,
                        &[
                            [-0.085, 0.2 + q - side * 0.05, -0.028],
                            [0.085, 0.2 + q + side * 0.05, -0.028],
                        ],
                        0.005,
                        0.005,
                        deep(hide, 0.35),
                    );
                }
            }
        }
        Kind::Magnet => {
            let red = mix(hex("#f0484a"), main, 0.2);
            let path: Vec<V3> = (0..=20)
                .map(|i| {
                    let t = i as f32 / 20.0;
                    if t < 0.25 {
                        [-0.12, 0.32 - 0.7 * t, 0.0]
                    } else if t > 0.75 {
                        [0.12, 0.32 - 0.7 * (1.0 - t), 0.0]
                    } else {
                        let a = PI + PI * (t - 0.25) * 2.0;
                        [a.cos() * 0.12, 0.145 + a.sin() * 0.12, 0.0]
                    }
                })
                .collect();
            m.add(
                &Mesh::tube(
                    &path,
                    |_| 0.045,
                    move |t| {
                        if (0.16..=0.84).contains(&t) {
                            red
                        } else {
                            hex("#e9eff6")
                        }
                    },
                    10,
                ),
                Place::at([0.0; 3]),
            );
            for side in [-1.0f32, 1.0] {
                ball(&mut m, 0.045, hex("#e9eff6"), [side * 0.12, 0.32, 0.0]);
                put(
                    &mut m,
                    &star(4, 0.035, 0.012, 0.012, light),
                    [side * 0.12, 0.43, 0.0],
                    [0.0; 3],
                );
            }
        }
        Kind::Gear => {
            let points = outline(40, |t| if (t * 10.0).fract() < 0.5 { 0.17 } else { 0.13 });
            put(
                &mut m,
                &Mesh::plate(&points, 0.06, steel, deep(steel, 0.35)),
                [0.0, 0.16, 0.0],
                [0.0; 3],
            );
            for z in [-0.034f32, 0.034] {
                wheel(&mut m, [0.0, 0.16, z], 0.085, 0.012, deep(steel, 0.3));
                ell(&mut m, [0.045, 0.045, 0.016], main, [0.0, 0.16, z]);
            }
        }
        Kind::Bell => {
            let path: Vec<V3> = (0..=10).map(|i| [0.0, 0.025 * i as f32, 0.0]).collect();
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.14 * (1.0 - t).powf(0.35) * (1.0 - 0.45 * t) + 0.004,
                    move |t| if t < 0.12 { deep(gold, 0.2) } else { gold },
                    16,
                ),
                Place::at([0.0; 3]),
            );
            ball(&mut m, 0.035, deep(gold, 0.4), [0.0, -0.01, 0.0]);
            wheel(&mut m, [0.0, 0.27, 0.0], 0.03, 0.01, gold);
        }
        Kind::Lantern => {
            let iron = deep(mix(main, steel, 0.4), 0.45);
            for (y, r) in [(0.0f32, 0.09f32), (0.22, 0.09)] {
                m.add(
                    &Mesh::frustum(r, r * 0.8, 0.035, iron, iron, 8),
                    Place::at([0.0, y, 0.0]),
                );
            }
            ell(&mut m, [0.07, 0.1, 0.07], light, [0.0, 0.13, 0.0]);
            for k in 0..4 {
                let a = TAU * (k as f32 + 0.5) / 4.0;
                limb(
                    &mut m,
                    &[
                        [a.cos() * 0.08, 0.02, a.sin() * 0.08],
                        [a.cos() * 0.08, 0.23, a.sin() * 0.08],
                    ],
                    0.008,
                    0.008,
                    iron,
                );
            }
            m.add(
                &Mesh::cone(0.1, 0.07, iron, iron, 8),
                Place::at([0.0, 0.25, 0.0]),
            );
            wheel(&mut m, [0.0, 0.345, 0.0], 0.028, 0.008, iron);
        }
        Kind::Candle => {
            m.add(
                &Mesh::frustum(0.075, 0.065, 0.2, pale(soft, 0.3), ivory, 14),
                Place::at([0.0, 0.0, 0.0]),
            );
            ell(&mut m, [0.068, 0.02, 0.068], ivory, [0.0, 0.2, 0.0]);
            for (a, l) in [(0.6f32, 0.07f32), (-1.7, 0.1), (-2.6, 0.05)] {
                ell(
                    &mut m,
                    [0.018, l * 0.6, 0.018],
                    ivory,
                    [a.cos() * 0.068, 0.19 - l * 0.5, a.sin() * 0.068],
                );
            }
            m.add(
                &drop_shape(0.15, glow(hex("#ffb63a"))),
                Place::at([0.0, 0.22, 0.0]),
            );
            m.add(
                &drop_shape(0.08, glow(hex("#fff3b0"))),
                Place::at([0.0, 0.225, -0.03]),
            );
        }
        Kind::Hourglass => {
            for y in [0.0f32, 0.29] {
                m.add(
                    &Mesh::frustum(0.1, 0.1, 0.03, wood, wood, 12),
                    Place::at([0.0, y, 0.0]),
                );
                ell(&mut m, [0.1, 0.012, 0.1], wood, [0.0, y + 0.03, 0.0]);
            }
            let glass = mix(hex("#dff4ff"), main, 0.15);
            let path: Vec<V3> = (0..=14)
                .map(|i| [0.0, 0.03 + 0.26 * i as f32 / 14.0, 0.0])
                .collect();
            let sand = hex("#ffcf5c");
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.014 + 0.066 * (2.0 * t - 1.0).abs().powf(0.75),
                    move |t| {
                        if t < 0.24 || (0.5..0.72).contains(&t) {
                            sand
                        } else {
                            glass
                        }
                    },
                    12,
                ),
                Place::at([0.0; 3]),
            );
            for a in [0.8f32, 2.4, 3.9, 5.5] {
                limb(
                    &mut m,
                    &[
                        [a.cos() * 0.09, 0.02, a.sin() * 0.09],
                        [a.cos() * 0.09, 0.3, a.sin() * 0.09],
                    ],
                    0.009,
                    0.009,
                    wood,
                );
            }
        }
        Kind::Key => {
            wheel(&mut m, [0.0, 0.29, 0.0], 0.065, 0.02, gold);
            ball(&mut m, 0.028, light, [0.0, 0.29, 0.0]);
            limb(
                &mut m,
                &[[0.0, 0.23, 0.0], [0.0, -0.02, 0.0]],
                0.019,
                0.017,
                gold,
            );
            for (y, l) in [(0.0f32, 0.09f32), (0.05, 0.065)] {
                m.add(&cuboid(l, 0.03, 0.03, gold), Place::at([l * 0.5, y, 0.0]));
            }
        }
        Kind::Drum => {
            m.add(
                &Mesh::frustum(0.14, 0.14, 0.17, main, main, 16),
                Place::at([0.0, 0.0, 0.0]),
            );
            ell(&mut m, [0.14, 0.014, 0.14], ivory, [0.0, 0.17, 0.0]);
            for y in [0.0f32, 0.17] {
                hoop(&mut m, [0.0, y, 0.0], 0.143, 0.013, wood);
            }
            for k in 0..12 {
                let (a, b) = (TAU * k as f32 / 12.0, TAU * (k as f32 + 0.5) / 12.0);
                let (p0, p1) = if k % 2 == 0 {
                    (0.01, 0.16)
                } else {
                    (0.16, 0.01)
                };
                limb(
                    &mut m,
                    &[
                        [a.cos() * 0.145, p0, a.sin() * 0.145],
                        [b.cos() * 0.145, p1, b.sin() * 0.145],
                    ],
                    0.006,
                    0.006,
                    ivory,
                );
            }
            for side in [-1.0f32, 1.0] {
                let end = [side * 0.09, 0.27, -0.05];
                limb(
                    &mut m,
                    &[[side * 0.02, 0.18, 0.02], end],
                    0.008,
                    0.008,
                    wood,
                );
                ball(&mut m, 0.025, ivory, end);
            }
        }
        Kind::Harp => {
            let left = curve([0.0, 0.0, 0.0], [-0.2, 0.08, 0.0], [-0.12, 0.34, 0.0], 9);
            let right = curve([0.0, 0.0, 0.0], [0.2, 0.08, 0.0], [0.12, 0.34, 0.0], 9);
            for side in [&left, &right] {
                limb(&mut m, side, 0.022, 0.018, gold);
                ball(&mut m, 0.03, gold, side[9]);
            }
            limb(
                &mut m,
                &[[-0.12, 0.27, 0.0], [0.12, 0.27, 0.0]],
                0.013,
                0.013,
                gold,
            );
            for k in -2..=2 {
                let x = 0.035 * k as f32;
                limb(
                    &mut m,
                    &[[x, 0.03, 0.0], [x, 0.27, 0.0]],
                    0.004,
                    0.004,
                    pale(light, 0.5),
                );
            }
        }
        Kind::Chest => {
            m.add(&cuboid(0.3, 0.13, 0.2, wood), Place::at([0.0, 0.0, 0.0]));
            for i in 0..7 {
                let a = PI * i as f32 / 6.0;
                put(
                    &mut m,
                    &cuboid(0.3, 0.035, 0.06, pale(wood, 0.1)),
                    [0.0, 0.17 + a.sin() * 0.075, 0.03 + a.cos() * 0.085],
                    [40.0, 0.0, 0.0],
                );
            }
            for x in [-0.11f32, 0.11] {
                m.add(&cuboid(0.03, 0.14, 0.21, gold), Place::at([x, 0.0, 0.0]));
            }
            ell(&mut m, [0.03, 0.035, 0.02], gold, [0.0, 0.11, -0.105]);
            for (x, z) in [
                (-0.07f32, -0.08f32),
                (0.0, -0.09),
                (0.07, -0.08),
                (0.03, -0.06),
            ] {
                ell(&mut m, [0.028, 0.012, 0.028], hex("#ffd84a"), [x, 0.145, z]);
            }
        }
        Kind::Helmet => {
            // Worn on top, pushed up: a brass dome with its round window.
            ell(&mut m, [0.16, 0.14, 0.16], gold, [0.0, 0.09, 0.0]);
            hoop(&mut m, [0.0, 0.0, 0.0], 0.155, 0.025, deep(gold, 0.2));
            ell(
                &mut m,
                [0.075, 0.075, 0.03],
                hex("#bfe9ff"),
                [0.0, 0.1, -0.148],
            );
            wheel(&mut m, [0.0, 0.1, -0.155], 0.078, 0.014, deep(gold, 0.2));
            for side in [-1.0f32, 1.0] {
                ell(
                    &mut m,
                    [0.02, 0.045, 0.045],
                    deep(gold, 0.2),
                    [side * 0.16, 0.1, 0.0],
                );
            }
            ball(&mut m, 0.03, deep(gold, 0.2), [0.0, 0.235, 0.0]);
        }
        Kind::Hat => {
            let cloth = deep(mix(main, body, 0.5), 0.15);
            ell(&mut m, [0.24, 0.018, 0.24], cloth, [0.0, 0.01, 0.0]);
            let path = curve([0.0, 0.0, 0.0], [0.0, 0.22, 0.0], [0.12, 0.38, 0.06], 9);
            m.add(
                &Mesh::tube(&path, |t| 0.145 * (1.0 - t) + 0.008, move |_| cloth, 14),
                Place::at([0.0; 3]),
            );
            hoop(&mut m, [0.0, 0.035, 0.0], 0.14, 0.018, gold);
            put(
                &mut m,
                &star(5, 0.04, 0.018, 0.02, light),
                [0.0, 0.13, -0.105],
                [16.0, 0.0, 0.0],
            );
        }
        Kind::Crown => {
            m.add(
                &Mesh::frustum(0.125, 0.145, 0.07, gold, gold, 18),
                Place::at([0.0; 3]),
            );
            ell(
                &mut m,
                [0.12, 0.05, 0.12],
                deep(main, 0.1),
                [0.0, 0.06, 0.0],
            );
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0 - PI / 2.0;
                let at = [a.cos() * 0.138, 0.06, a.sin() * 0.138];
                m.add(&Mesh::cone(0.045, 0.13, gold, gold, 6), Place::at(at));
                ball(&mut m, 0.022, light, [at[0] * 1.02, 0.2, at[2] * 1.02]);
                ball(&mut m, 0.018, main, [at[0] * 1.03, 0.035, at[2] * 1.03]);
            }
        }
        Kind::Scarf => {
            // A cloth hanging, striped, fringed.
            for (x, a) in [(-0.03f32, 8.0f32), (0.05, -12.0)] {
                let mut tail = Mesh::default();
                for k in 0..6 {
                    tail.add(
                        &cuboid(0.085, 0.045, 0.025, if k % 2 == 0 { main } else { ivory }),
                        Place::at([0.0, 0.27 - 0.042 * k as f32, 0.0]),
                    );
                }
                for f in -1..=1 {
                    limb(
                        &mut tail,
                        &[[f as f32 * 0.028, 0.06, 0.0], [f as f32 * 0.03, 0.02, 0.0]],
                        0.008,
                        0.006,
                        main,
                    );
                }
                put(&mut m, &tail, [x, 0.0, 0.0], [0.0, 0.0, a]);
            }
            ell(&mut m, [0.075, 0.05, 0.05], main, [0.01, 0.31, 0.0]);
        }
        Kind::Bow => {
            for side in [-1.0f32, 1.0] {
                put(
                    &mut m,
                    &Mesh::ellipsoid([0.125, 0.08, 0.05], main, 14),
                    [side * 0.11, 0.14, 0.0],
                    [0.0, 0.0, side * 14.0],
                );
                ell(
                    &mut m,
                    [0.05, 0.03, 0.055],
                    deep(main, 0.2),
                    [side * 0.1, 0.14, -0.005],
                );
                put(
                    &mut m,
                    &petal(0.17, 0.045, pale(main, 0.15)),
                    [side * 0.02, 0.12, 0.0],
                    [0.0, 0.0, side * -150.0],
                );
            }
            ball(&mut m, 0.05, pale(main, 0.3), [0.0, 0.14, -0.02]);
        }
        Kind::Mask => {
            let paint = pale(mix(wood, main, 0.4), 0.2);
            ell(&mut m, [0.13, 0.17, 0.05], paint, [0.0, 0.17, 0.0]);
            for side in [-1.0f32, 1.0] {
                put(
                    &mut m,
                    &Mesh::ellipsoid([0.034, 0.02, 0.02], deep(paint, 0.85), 10),
                    [side * 0.05, 0.2, -0.045],
                    [0.0, 0.0, side * 14.0],
                );
                for k in 0..2 {
                    ell(
                        &mut m,
                        [0.03, 0.009, 0.014],
                        light,
                        [side * 0.065, 0.13 - 0.03 * k as f32, -0.044],
                    );
                }
                put(
                    &mut m,
                    &petal(0.15, 0.04, main),
                    [side * 0.06, 0.29, 0.0],
                    [0.0, 0.0, side * -26.0],
                );
            }
            ell(
                &mut m,
                [0.016, 0.04, 0.024],
                deep(paint, 0.2),
                [0.0, 0.16, -0.05],
            );
            ell(
                &mut m,
                [0.04, 0.011, 0.016],
                deep(paint, 0.7),
                [0.0, 0.08, -0.042],
            );
        }
        Kind::Book => {
            for side in [-1.0f32, 1.0] {
                put(
                    &mut m,
                    &cuboid(0.2, 0.25, 0.02, main),
                    [side * 0.095, 0.0, 0.03],
                    [0.0, side * 18.0, 0.0],
                );
                put(
                    &mut m,
                    &cuboid(0.18, 0.22, 0.03, ivory),
                    [side * 0.088, 0.015, 0.008],
                    [0.0, side * 18.0, 0.0],
                );
                for k in 0..4 {
                    put(
                        &mut m,
                        &cuboid(0.12, 0.01, 0.006, deep(main, 0.4)),
                        [side * 0.09, 0.06 + 0.042 * k as f32, -0.012],
                        [0.0, side * 18.0, 0.0],
                    );
                }
            }
        }
        Kind::Compass => {
            let dial = outline(24, |_| 0.14);
            put(
                &mut m,
                &Mesh::plate(&dial, 0.045, ivory, gold),
                [0.0, 0.16, 0.0],
                [0.0; 3],
            );
            wheel(&mut m, [0.0, 0.16, -0.022], 0.14, 0.016, gold);
            put(
                &mut m,
                &star(4, 0.115, 0.024, 0.02, main),
                [0.0, 0.16, -0.03],
                [0.0; 3],
            );
            m.add(
                &Mesh::cone(0.02, 0.1, hex("#f0484a"), hex("#f0484a"), 5),
                Place::at([0.0, 0.16, -0.045]).rot([0.0, 0.0, -30.0]),
            );
            wheel(&mut m, [0.0, 0.325, 0.0], 0.025, 0.009, gold);
        }
        Kind::Umbrella => {
            limb(
                &mut m,
                &[[0.0, -0.04, 0.0], [0.0, 0.32, 0.0]],
                0.011,
                0.011,
                wood,
            );
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                let b = TAU * (k as f32 + 1.0) / 8.0;
                let color = if k % 2 == 0 { main } else { pale(soft, 0.2) };
                let ring = |a: f32, r: f32, y: f32| [a.cos() * r, y, a.sin() * r];
                let mid = (a + b) / 2.0;
                m.add(
                    &Mesh::skin(
                        &[[0.0, 0.31, 0.0], ring(a, 0.15, 0.27), ring(b, 0.15, 0.27)],
                        color,
                    ),
                    Place::at([0.0; 3]),
                );
                m.add(
                    &Mesh::skin(
                        &[
                            ring(a, 0.15, 0.27),
                            ring(a, 0.25, 0.17),
                            ring(mid, 0.225, 0.195),
                            ring(b, 0.25, 0.17),
                            ring(b, 0.15, 0.27),
                        ],
                        color,
                    ),
                    Place::at([0.0; 3]),
                );
                ball(&mut m, 0.012, gold, ring(a, 0.25, 0.17));
            }
        }
        Kind::Propeller => {
            limb(
                &mut m,
                &[[0.0, -0.03, 0.0], [0.0, 0.15, 0.0]],
                0.018,
                0.015,
                steel,
            );
            for k in 0..3 {
                put(
                    &mut m,
                    &petal(0.25, 0.05, if k == 0 { pale(main, 0.3) } else { main }),
                    [0.0, 0.16, 0.0],
                    [90.0, 120.0 * k as f32, 0.0],
                );
            }
            ball(&mut m, 0.036, gold, [0.0, 0.165, 0.0]);
        }
        Kind::Mast => {
            limb(
                &mut m,
                &[[0.0, -0.04, 0.0], [0.0, 0.42, 0.0]],
                0.016,
                0.012,
                wood,
            );
            let cloth = pale(soft, 0.35);
            m.add(
                &Mesh::skin(
                    &[[0.0, 0.06, 0.02], [0.0, 0.4, 0.0], [0.0, 0.08, 0.27]],
                    cloth,
                ),
                Place::at([0.0; 3]),
            );
            m.add(
                &Mesh::skin(
                    &[[0.0, 0.08, -0.03], [0.0, 0.34, 0.0], [0.0, 0.08, -0.2]],
                    main,
                ),
                Place::at([0.0; 3]),
            );
            m.add(
                &Mesh::skin(
                    &[[0.0, 0.42, 0.0], [0.0, 0.48, 0.0], [0.0, 0.45, 0.1]],
                    main,
                ),
                Place::at([0.0; 3]),
            );
        }
        Kind::Mirror => {
            let glass = outline(24, |_| 0.12);
            let oval: Vec<[f32; 2]> = glass.iter().map(|q| [q[0], q[1] * 1.25]).collect();
            put(
                &mut m,
                &Mesh::plate(&oval, 0.03, glow(hex("#d8f4ff")), gold),
                [0.0, 0.2, 0.0],
                [0.0; 3],
            );
            for k in 0..14 {
                let a = TAU * k as f32 / 14.0;
                ball(
                    &mut m,
                    0.022,
                    gold,
                    [a.cos() * 0.128, 0.2 + a.sin() * 0.158, 0.0],
                );
            }
            put(
                &mut m,
                &cuboid(0.02, 0.13, 0.006, glow(hex("#ffffff"))),
                [-0.03, 0.14, -0.018],
                [0.0, 0.0, -28.0],
            );
            limb(
                &mut m,
                &[[0.0, 0.05, 0.0], [0.0, -0.05, 0.0]],
                0.02,
                0.026,
                gold,
            );
        }
        Kind::Anchor => {
            wheel(&mut m, [0.0, 0.33, 0.0], 0.032, 0.012, steel);
            limb(
                &mut m,
                &[[0.0, 0.3, 0.0], [0.0, 0.02, 0.0]],
                0.018,
                0.02,
                steel,
            );
            limb(
                &mut m,
                &[[-0.075, 0.24, 0.0], [0.075, 0.24, 0.0]],
                0.013,
                0.013,
                wood,
            );
            let arms = curve([-0.14, 0.12, 0.0], [0.0, -0.09, 0.0], [0.14, 0.12, 0.0], 10);
            limb(&mut m, &arms, 0.019, 0.019, steel);
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::cone(0.038, 0.075, steel, steel, 6),
                    Place::at([side * 0.14, 0.1, 0.0]).rot([0.0, 0.0, side * -14.0]),
                );
            }
        }
        Kind::Kite => {
            let points = [[0.0, 0.36], [0.13, 0.22], [0.0, 0.0], [-0.13, 0.22]];
            m.add(
                &Mesh::plate(&points, 0.015, main, wood),
                Place::at([0.0; 3]),
            );
            for (a, b, z) in [
                ([0.0f32, 0.0f32], [0.0f32, 0.36f32], -0.012f32),
                ([-0.13, 0.22], [0.13, 0.22], -0.012),
            ] {
                limb(
                    &mut m,
                    &[[a[0], a[1], z], [b[0], b[1], z]],
                    0.007,
                    0.007,
                    ivory,
                );
            }
            for k in 0..4 {
                let y = -0.06 * (k as f32 + 0.6);
                let x = 0.035 * (k as f32 * 1.7).sin();
                for side in [-1.0f32, 1.0] {
                    ell(
                        &mut m,
                        [0.028, 0.016, 0.01],
                        if k % 2 == 0 { pale(soft, 0.2) } else { light },
                        [x + side * 0.026, y, 0.0],
                    );
                }
            }
        }
        Kind::Pinwheel => {
            limb(
                &mut m,
                &[[0.0, -0.04, 0.02], [0.0, 0.22, 0.02]],
                0.012,
                0.012,
                wood,
            );
            for k in 0..4 {
                let a = TAU * k as f32 / 4.0 + 0.4;
                let q = |a: f32, r: f32, z: f32| [a.cos() * r, 0.22 + a.sin() * r, z];
                let color = if k % 2 == 0 { main } else { pale(soft, 0.2) };
                m.add(
                    &Mesh::skin(
                        &[
                            q(a, 0.0, -0.01),
                            q(a, 0.17, -0.01),
                            q(a + 0.85, 0.15, -0.035),
                        ],
                        color,
                    ),
                    Place::at([0.0; 3]),
                );
            }
            ball(&mut m, 0.022, gold, [0.0, 0.22, -0.025]);
        }
        Kind::Tower => {
            m.add(
                &Mesh::frustum(0.105, 0.09, 0.25, stone, stone, 12),
                Place::at([0.0; 3]),
            );
            m.add(
                &Mesh::frustum(0.095, 0.12, 0.05, pale(stone, 0.2), pale(stone, 0.2), 12),
                Place::at([0.0, 0.24, 0.0]),
            );
            for k in 0..6 {
                let a = TAU * k as f32 / 6.0 + 0.2;
                m.add(
                    &cuboid(0.05, 0.05, 0.05, pale(stone, 0.2)),
                    Place::at([a.cos() * 0.098, 0.285, a.sin() * 0.098]).rot([
                        0.0,
                        -a.to_degrees(),
                        0.0,
                    ]),
                );
            }
            ell(
                &mut m,
                [0.11, 0.01, 0.11],
                deep(stone, 0.2),
                [0.0, 0.29, 0.0],
            );
            ell(&mut m, [0.032, 0.055, 0.02], light, [0.0, 0.15, -0.092]);
            limb(
                &mut m,
                &[[0.0, 0.29, 0.0], [0.0, 0.46, 0.0]],
                0.008,
                0.006,
                wood,
            );
            m.add(
                &Mesh::skin(
                    &[[0.0, 0.46, 0.0], [0.13, 0.42, 0.0], [0.0, 0.38, 0.0]],
                    main,
                ),
                Place::at([0.0; 3]),
            );
        }
        Kind::Arch => {
            for k in 0..9 {
                let a = PI * k as f32 / 8.0;
                put(
                    &mut m,
                    &cuboid(
                        0.075,
                        0.085,
                        0.1,
                        if k % 2 == 0 { stone } else { pale(stone, 0.25) },
                    ),
                    [a.cos() * 0.16, 0.13 + a.sin() * 0.17 - 0.04, 0.0],
                    [0.0, 0.0, a.to_degrees() - 90.0],
                );
            }
            for side in [-1.0f32, 1.0] {
                m.add(
                    &cuboid(0.09, 0.14, 0.11, stone),
                    Place::at([side * 0.16, -0.03, 0.0]),
                );
            }
            ell(
                &mut m,
                [0.105, 0.14, 0.012],
                mix(light, hex("#ffffff"), 0.3),
                [0.0, 0.12, 0.0],
            );
        }
        Kind::Moon => {
            let path: Vec<V3> = (0..=22)
                .map(|i| {
                    let a = 0.95 + (TAU - 1.9) * i as f32 / 22.0;
                    [a.cos() * 0.13, 0.17 + a.sin() * 0.13, 0.0]
                })
                .collect();
            let moon = glow(mix(hex("#fff2b8"), light, 0.25));
            put(
                &mut m,
                &Mesh::tube(
                    &path,
                    |t| 0.058 * (PI * t).sin().max(0.0).powf(0.8) + 0.003,
                    move |_| moon,
                    10,
                ),
                [0.0; 3],
                [0.0, 0.0, 0.0],
            );
        }
        Kind::Sun => {
            let sun = glow(mix(hex("#ffd23f"), light, 0.2));
            ell(&mut m, [0.1, 0.1, 0.06], sun, [0.0, 0.17, 0.0]);
            for k in 0..12 {
                let a = 30.0 * k as f32;
                let r = a.to_radians();
                let long = if k % 2 == 0 { 0.1 } else { 0.065 };
                m.add(
                    &Mesh::cone(0.028, long, sun, glow(hex("#ff9d3a")), 6),
                    Place::at([-r.sin() * 0.105, 0.17 + r.cos() * 0.105, 0.0]).rot([0.0, 0.0, a]),
                );
            }
        }
        Kind::Star => {
            let gold = glow(mix(hex("#ffe066"), light, 0.3));
            put(
                &mut m,
                &star(5, 0.17, 0.075, 0.05, gold),
                [0.0, 0.17, 0.0],
                [0.0; 3],
            );
            put(
                &mut m,
                &star(5, 0.09, 0.04, 0.075, glow(hex("#fffbe0"))),
                [0.0, 0.17, 0.0],
                [0.0; 3],
            );
        }
        Kind::Ring => {
            let mut rings = Mesh::default();
            hoop(&mut rings, [0.0; 3], 0.2, 0.018, pale(main, 0.25));
            hoop(&mut rings, [0.0; 3], 0.25, 0.011, light);
            ball(&mut rings, 0.03, light, [0.2, 0.0, 0.0]);
            put(&mut m, &rings, [0.0, 0.14, 0.0], [-28.0, 0.0, 16.0]);
            ball(&mut m, 0.095, main, [0.0, 0.14, 0.0]);
        }
        Kind::Cloud => {
            let white = pale(mix(soft, hex("#ffffff"), 0.6), 0.3);
            for (x, y, r) in [
                (0.0f32, 0.1f32, 0.105f32),
                (-0.13, 0.075, 0.075),
                (0.13, 0.08, 0.08),
                (0.05, 0.16, 0.075),
                (-0.06, 0.15, 0.07),
            ] {
                ball(&mut m, r, white, [x, y, 0.0]);
            }
        }
        Kind::Bolt => {
            let gold = glow(mix(hex("#ffe03a"), light, 0.25));
            for points in [
                [[0.04f32, 0.4f32], [-0.1, 0.17], [0.0, 0.17], [0.11, 0.4]],
                [[0.09, 0.23], [-0.01, 0.23], [-0.05, 0.17], [-0.07, -0.02]],
            ] {
                m.add(
                    &Mesh::plate(&points, 0.045, gold, deep(gold, 0.2)),
                    Place::at([0.0; 3]),
                );
            }
        }
        Kind::Snowflake => {
            let ice = glow(mix(hex("#e4f8ff"), light, 0.25));
            for k in 0..6 {
                let mut arm = Mesh::default();
                limb(&mut arm, &[[0.0; 3], [0.0, 0.17, 0.0]], 0.014, 0.01, ice);
                for (y, l) in [(0.07f32, 0.05f32), (0.12, 0.04)] {
                    for side in [-1.0f32, 1.0] {
                        limb(
                            &mut arm,
                            &[[0.0, y, 0.0], [side * l, y + l * 0.8, 0.0]],
                            0.01,
                            0.007,
                            ice,
                        );
                    }
                }
                put(&mut m, &arm, [0.0, 0.17, 0.0], [0.0, 0.0, 60.0 * k as f32]);
            }
            ball(&mut m, 0.028, ice, [0.0, 0.17, 0.0]);
        }
        Kind::Drop => {
            m.add(
                &drop_shape(0.27, mix(hex("#4fb8ff"), light, 0.3)),
                Place::at([0.0; 3]),
            );
            ell(
                &mut m,
                [0.018, 0.032, 0.012],
                glow(hex("#ffffff")),
                [-0.035, 0.1, -0.078],
            );
        }
        Kind::Flame => {
            m.add(&drop_shape(0.36, glow(hex("#ff7a2e"))), Place::at([0.0; 3]));
            for (x, a, s) in [(-0.075f32, 20.0f32, 0.22f32), (0.08, -18.0, 0.24)] {
                put(
                    &mut m,
                    &drop_shape(s, glow(hex("#ff9a35"))),
                    [x, 0.0, 0.0],
                    [0.0, 0.0, a],
                );
            }
            m.add(
                &drop_shape(0.22, glow(hex("#ffd84a"))),
                Place::at([0.0, 0.0, -0.055]),
            );
        }
        Kind::Volcano => {
            let rock = deep(mix(stone, body, 0.4), 0.35);
            m.add(
                &Mesh::frustum(0.2, 0.07, 0.2, rock, pale(rock, 0.1), 11).faceted(),
                Place::at([0.0, -0.02, 0.0]),
            );
            let lava = glow(hex("#ff7a2e"));
            ell(&mut m, [0.07, 0.025, 0.07], lava, [0.0, 0.18, 0.0]);
            for (a, l) in [(-1.8f32, 0.75f32), (-0.7, 0.5), (0.9, 0.7), (2.6, 0.55)] {
                let q = |t: f32| {
                    let r = 0.075 + 0.13 * t;
                    [a.cos() * r, 0.185 - 0.2 * t, a.sin() * r]
                };
                limb(&mut m, &[q(0.0), q(l * 0.5), q(l)], 0.022, 0.016, lava);
            }
            for (x, y, r) in [
                (0.0f32, 0.27f32, 0.04f32),
                (0.035, 0.34, 0.05),
                (-0.02, 0.42, 0.06),
            ] {
                ball(&mut m, r, pale(soft, 0.4), [x, y, 0.0]);
            }
        }
        Kind::Crystals => {
            let gem = pale(main, 0.15);
            for (a, tilt, long, r) in [
                (0.0f32, 0.0f32, 0.34f32, 0.055f32),
                (0.5, 26.0, 0.25, 0.045),
                (2.0, 28.0, 0.22, 0.042),
                (3.4, 24.0, 0.27, 0.045),
                (5.0, 30.0, 0.2, 0.04),
            ] {
                let mut shard = Mesh::frustum(r * 0.75, r, long * 0.68, gem, pale(gem, 0.3), 6);
                shard.add(
                    &Mesh::cone(r, long * 0.32, pale(gem, 0.3), pale(gem, 0.8), 6),
                    Place::at([0.0, long * 0.68, 0.0]),
                );
                m.add(
                    &shard.faceted(),
                    Place::at([a.cos() * tilt * 0.0014, -0.02, a.sin() * tilt * 0.0014]).rot([
                        a.sin() * tilt,
                        0.0,
                        -a.cos() * tilt,
                    ]),
                );
            }
        }
        Kind::Columns => {
            for (x, z, h) in [
                (0.0f32, 0.0f32, 0.34f32),
                (0.1, 0.0, 0.25),
                (-0.1, 0.0, 0.28),
                (0.05, 0.088, 0.3),
                (-0.05, 0.088, 0.21),
                (0.05, -0.088, 0.2),
                (-0.05, -0.088, 0.16),
            ] {
                m.add(
                    &Mesh::frustum(0.056, 0.055, h, stone, stone, 6).faceted(),
                    Place::at([x, -0.03, z]).rot([0.0, 30.0, 0.0]),
                );
                m.add(
                    &Mesh::cone(0.055, 0.01, pale(stone, 0.4), pale(stone, 0.4), 6),
                    Place::at([x, h - 0.03, z]).rot([0.0, 30.0, 0.0]),
                );
            }
        }
        Kind::Stalagmites => {
            let rock = pale(mix(stone, main, 0.35), 0.1);
            for (x, z, h, r) in [
                (0.0f32, 0.0f32, 0.36f32, 0.075f32),
                (0.11, 0.02, 0.24, 0.06),
                (-0.11, 0.03, 0.27, 0.062),
                (0.02, 0.11, 0.18, 0.055),
                (0.0, -0.1, 0.15, 0.05),
            ] {
                let path: Vec<V3> = (0..=12)
                    .map(|i| [x, h * i as f32 / 12.0 - 0.02, z])
                    .collect();
                m.add(
                    &Mesh::tube(
                        &path,
                        |t| r * (1.0 - t).powf(0.8) * (1.0 + 0.14 * (t * 30.0).sin()) + 0.008,
                        move |t| mix(rock, pale(rock, 0.6), t),
                        9,
                    ),
                    Place::at([0.0; 3]),
                );
            }
        }
        Kind::Geode => {
            // A stone cut open: crystals of light in it.
            let rock = deep(stone, 0.15);
            let rough = outline(18, |t| 0.17 + 0.014 * (t * 40.0).sin());
            put(
                &mut m,
                &Mesh::plate(&rough, 0.12, rock, rock),
                [0.0, 0.17, 0.03],
                [0.0; 3],
            );
            put(
                &mut m,
                &Mesh::plate(&outline(18, |_| 0.14), 0.02, ivory, ivory),
                [0.0, 0.17, -0.038],
                [0.0; 3],
            );
            put(
                &mut m,
                &Mesh::plate(&outline(18, |_| 0.115), 0.02, deep(main, 0.2), main),
                [0.0, 0.17, -0.045],
                [0.0; 3],
            );
            for k in 0..11 {
                let a = k as f32 * 2.399_963;
                let r = 0.095 * (k as f32 / 10.0).sqrt();
                m.add(
                    &Mesh::cone(0.026, 0.075, main, pale(main, 0.8), 5).faceted(),
                    Place::at([a.cos() * r, 0.17 + a.sin() * r, -0.05]).rot([
                        -90.0 + a.sin() * 30.0,
                        0.0,
                        0.0,
                    ]),
                );
            }
        }
        Kind::Bubbles => {
            let film = mix(hex("#dff6ff"), light, 0.3);
            for (x, y, r) in [
                (0.0f32, 0.07f32, 0.085f32),
                (0.12, 0.12, 0.055),
                (-0.11, 0.15, 0.065),
                (0.03, 0.23, 0.05),
                (0.11, 0.28, 0.034),
                (-0.06, 0.3, 0.028),
            ] {
                ball(&mut m, r, film, [x, y, 0.0]);
                ball(
                    &mut m,
                    r * 0.22,
                    glow(hex("#ffffff")),
                    [x - r * 0.35, y + r * 0.45, -r * 0.78],
                );
            }
        }
        Kind::Wave => {
            let sea = mix(hex("#3fa8f0"), main, 0.3);
            for (z, s, color) in [(0.03f32, 1.0f32, sea), (-0.03, 0.72, pale(sea, 0.4))] {
                let path: Vec<V3> = (0..=22)
                    .map(|i| {
                        let t = i as f32 / 22.0;
                        if t < 0.4 {
                            let u = t / 0.4;
                            [(-0.2 + 0.16 * u) * s, 0.24 * u * u * s, z]
                        } else {
                            let a = 2.7 - 5.2 * (t - 0.4) / 0.6;
                            let q = 0.1 * (1.0 - 0.6 * (t - 0.4) / 0.6);
                            [(0.05 + a.cos() * q) * s, (0.2 + a.sin() * q) * s, z]
                        }
                    })
                    .collect();
                m.add(
                    &Mesh::tube(
                        &path,
                        |t| (0.075 * (1.0 - t) + 0.016) * s,
                        move |t| if t > 0.82 { ivory } else { color },
                        9,
                    ),
                    Place::at([0.0; 3]),
                );
            }
        }
        Kind::Whirl => {
            let wind = pale(mix(light, main, 0.4), 0.35);
            for k in 0..5 {
                let t = k as f32 / 4.0;
                let r = 0.045 + 0.13 * t;
                hoop(
                    &mut m,
                    [0.025 * (t * 5.0).sin(), 0.02 + 0.3 * t, 0.0],
                    r,
                    0.018 + 0.012 * t,
                    if k % 2 == 0 { wind } else { main },
                );
            }
        }
        Kind::Rainbow => {
            for (k, code) in [
                "#ff6b6b", "#ffb04d", "#ffe45c", "#6fd66f", "#5fb4ff", "#a98bff",
            ]
            .into_iter()
            .enumerate()
            {
                let r = 0.24 - 0.026 * k as f32;
                let path: Vec<V3> = (0..=18)
                    .map(|i| {
                        let a = PI * i as f32 / 18.0;
                        [a.cos() * r, 0.05 + a.sin() * r, 0.0]
                    })
                    .collect();
                limb(&mut m, &path, 0.0145, 0.0145, glow(hex(code)));
            }
            for side in [-1.0f32, 1.0] {
                for (x, y) in [(0.13f32, 0.03f32), (0.19, 0.05), (0.25, 0.03)] {
                    ball(&mut m, 0.045, ivory, [side * x, y, 0.0]);
                }
            }
        }
        Kind::Comet => {
            let head = glow(mix(hex("#fff0b0"), light, 0.4));
            ball(&mut m, 0.075, head, [0.0, 0.09, 0.0]);
            put(
                &mut m,
                &star(5, 0.1, 0.045, 0.03, head),
                [0.0, 0.09, -0.055],
                [0.0; 3],
            );
            for (a, l, w) in [
                (0.0f32, 0.36f32, 0.05f32),
                (-20.0, 0.27, 0.036),
                (20.0, 0.27, 0.036),
            ] {
                put(
                    &mut m,
                    &petal(l, w, light),
                    [0.0, 0.1, 0.02],
                    [14.0, 0.0, a],
                );
            }
        }
        Kind::Prism => {
            let glass = pale(mix(light, main, 0.5), 0.25);
            let mut gem = Mesh::cone(0.11, 0.2, glass, pale(glass, 0.6), 4);
            gem.add(
                &Mesh::cone(0.11, 0.14, deep(glass, 0.15), glass, 4),
                Place::at([0.0; 3]).rot([180.0, 0.0, 0.0]),
            );
            m.add(
                &gem.faceted(),
                Place::at([0.0, 0.15, 0.0]).rot([0.0, 20.0, 0.0]),
            );
        }
        Kind::Note => {
            let ink = deep(main, 0.1);
            for (x, y) in [(-0.07f32, 0.035f32), (0.09, 0.065)] {
                put(
                    &mut m,
                    &Mesh::ellipsoid([0.055, 0.04, 0.035], ink, 12),
                    [x, y, 0.0],
                    [0.0, 0.0, 20.0],
                );
                limb(
                    &mut m,
                    &[[x + 0.046, y, 0.0], [x + 0.046, y + 0.24, 0.0]],
                    0.012,
                    0.012,
                    ink,
                );
            }
            put(
                &mut m,
                &cuboid(0.185, 0.045, 0.028, ink),
                [0.055, 0.265, 0.0],
                [0.0, 0.0, 10.5],
            );
        }
        Kind::Heart => {
            let pink = glow(mix(hex("#ff6b8b"), light, 0.12));
            let points: Vec<[f32; 2]> = (0..28)
                .map(|k| {
                    let a = TAU * k as f32 / 28.0;
                    [
                        0.0095 * 16.0 * a.sin().powi(3),
                        0.0095
                            * (13.0 * a.cos()
                                - 5.0 * (2.0 * a).cos()
                                - 2.0 * (3.0 * a).cos()
                                - (4.0 * a).cos()),
                    ]
                })
                .collect();
            put(
                &mut m,
                &Mesh::plate(&points, 0.05, pink, deep(pink, 0.2)),
                [0.0, 0.17, 0.0],
                [0.0; 3],
            );
        }
        Kind::Egg => {
            // Half a shell, its edge in teeth.
            let egg = pale(soft, 0.4);
            let half = Mesh::ellipsoid([0.17, 0.17, 0.17], egg, 18);
            let half = Mesh {
                positions: half
                    .positions
                    .iter()
                    .map(|q| [q[0], q[1].max(0.0), q[2]])
                    .collect(),
                ..half
            };
            m.add(&half, Place::at([0.0, 0.02, 0.0]));
            for k in 0..10 {
                let a = TAU * k as f32 / 10.0;
                m.add(
                    &Mesh::cone(0.056, 0.075, egg, egg, 5),
                    Place::at([a.cos() * 0.152, 0.03, a.sin() * 0.152]).rot([180.0, 0.0, 0.0]),
                );
            }
            for (a, b) in [
                (-1.9f32, 0.6f32),
                (-0.9, 0.9),
                (0.6, 0.5),
                (2.2, 0.8),
                (3.6, 0.5),
            ] {
                ell(
                    &mut m,
                    [0.026, 0.02, 0.026],
                    main,
                    [
                        a.cos() * b.cos() * 0.158,
                        0.02 + b.sin() * 0.16,
                        a.sin() * b.cos() * 0.158,
                    ],
                );
            }
        }
        Kind::Pearl => {
            let shell = mix(main, soft, 0.4);
            for k in 0..7 {
                let a = -54.0 + 18.0 * k as f32;
                put(
                    &mut m,
                    &petal(0.17, 0.03, shell),
                    [0.0, 0.02, 0.05],
                    [22.0, 0.0, a],
                );
            }
            ball(
                &mut m,
                0.088,
                glow(mix(hex("#fff4fb"), light, 0.15)),
                [0.0, 0.1, -0.02],
            );
            ball(&mut m, 0.02, glow(hex("#ffffff")), [-0.03, 0.14, -0.095]);
        }
        Kind::Icicles => {
            let ice = mix(hex("#d4f2ff"), main, 0.15);
            for (x, h, z) in [
                (0.0f32, 0.34f32, 0.0f32),
                (0.08, 0.25, 0.01),
                (-0.08, 0.27, 0.01),
                (0.15, 0.17, 0.02),
                (-0.15, 0.18, 0.02),
                (0.04, 0.2, 0.07),
                (-0.04, 0.18, 0.07),
            ] {
                m.add(
                    &Mesh::cone(0.044, h, ice, glow(hex("#ffffff")), 6).faceted(),
                    Place::at([x, -0.02, z]).rot([0.0, 0.0, -x * 80.0]),
                );
            }
        }
        Kind::Isle => {
            m.add(
                &Mesh::cone(0.2, 0.2, stone, deep(stone, 0.3), 9).faceted(),
                Place::at([0.0, 0.13, 0.0]).rot([180.0, 0.0, 0.0]),
            );
            ell(&mut m, [0.21, 0.045, 0.21], green, [0.0, 0.13, 0.0]);
            limb(
                &mut m,
                &[[0.05, 0.13, 0.0], [0.05, 0.27, 0.0]],
                0.024,
                0.018,
                wood,
            );
            foliage(&mut m, [0.05, 0.32, 0.0], 0.085, pale(green, 0.1));
            ell(
                &mut m,
                [0.07, 0.014, 0.05],
                hex("#5fc4ff"),
                [-0.09, 0.168, -0.05],
            );
            ball(&mut m, 0.03, main, [-0.12, 0.18, 0.07]);
        }
        Kind::Orbs => {
            for (x, y, r) in [
                (0.0f32, 0.2f32, 0.075f32),
                (-0.13, 0.09, 0.05),
                (0.13, 0.1, 0.058),
            ] {
                ball(&mut m, r, light, [x, y, 0.0]);
                ball(
                    &mut m,
                    r * 0.5,
                    pale(light, 0.8),
                    [x - r * 0.2, y + r * 0.25, -r * 0.62],
                );
            }
        }
        Kind::Cube => {
            for (x, y, s, turn, color) in [
                (0.0f32, 0.0f32, 0.19f32, 24.0f32, main),
                (0.14, 0.1, 0.09, 40.0, pale(main, 0.4)),
                (-0.09, 0.21, 0.075, 10.0, light),
            ] {
                put(
                    &mut m,
                    &cuboid(s, s, s, color),
                    [x, y, 0.0],
                    [0.0, turn, 0.0],
                );
            }
        }
        Kind::Boulder => {
            for (x, y, r, k) in [
                (0.0f32, 0.1f32, 0.15f32, 0.0f32),
                (0.13, 0.06, 0.08, 0.3),
                (-0.07, 0.24, 0.085, 0.2),
            ] {
                m.add(
                    &Mesh::ellipsoid([r, r * 0.8, r * 0.9], pale(stone, k), 7).faceted(),
                    Place::at([x, y, 0.0]).rot([0.0, 40.0 * k + 10.0, 8.0]),
                );
            }
            ell(&mut m, [0.09, 0.02, 0.08], green, [0.02, 0.205, 0.0]);
        }
        Kind::Mountain => {
            for (x, z, h, r) in [
                (0.0f32, 0.0f32, 0.38f32, 0.19f32),
                (0.16, 0.04, 0.24, 0.13),
                (-0.16, 0.05, 0.27, 0.14),
            ] {
                m.add(
                    &Mesh::cone(r, h, stone, stone, 7).faceted(),
                    Place::at([x, -0.03, z]),
                );
                m.add(
                    &Mesh::cone(r * 0.4, h * 0.4, hex("#ffffff"), hex("#ffffff"), 7).faceted(),
                    Place::at([x, -0.03 + h * 0.625, z]),
                );
            }
            ell(&mut m, [0.27, 0.04, 0.18], green, [0.0, -0.01, 0.02]);
        }
    }
    m
}

/// Whether a sign moves like a flame, turns, or sways.
fn motion(kind: Kind) -> Anim {
    match kind {
        Kind::Flame | Kind::Candle | Kind::Lantern | Kind::Volcano => Anim::Flicker,
        Kind::Cloud | Kind::Bubbles | Kind::Orbs | Kind::Ring => Anim::Float,
        _ => Anim::Sway,
    }
}

/// Puts on a creature the signs it has at its age: the first from the start, the second
/// from its first evolution, both bigger as it grows.
pub(super) fn wear(look: &Look, f: &Frame, c: Colors, parts: &mut Vec<Part>) {
    let light = light_of(look.element);
    let paint = Paint {
        main: c.accent,
        body: c.body,
        soft: c.belly,
        light,
    };
    let grown = usize::from(tier() - 1);
    for (n, sign) in look.signs.iter().enumerate() {
        let size = [[0.95, 1.12, 1.3], [0.0, 0.9, 1.1]][n][grown];
        if size == 0.0 {
            continue;
        }
        let mesh = make(sign.kind, paint);
        let (h, hr, b, br) = (f.head, f.head_r, f.body, f.body_r);
        // In proportion to the head that wears it, but never tiny.
        let s = size * (hr[0].min(hr[2]) / 0.22).clamp(0.85, 1.25);
        let upright = matches!(
            look.plan,
            Plan::Biped
                | Plan::Golem
                | Plan::Bird
                | Plan::Penguin
                | Plan::Hopper
                | Plan::Octopus
                | Plan::Cactus
                | Plan::Star
                | Plan::Bat
                | Plan::Moth
                | Plan::Wisp
                | Plan::Jelly
                | Plan::Blob
                | Plan::Cloud
                | Plan::Sprout
                | Plan::Frog
        );
        let name = ["sign", "sign2"][n];
        let anim = motion(sign.kind);
        let mut set = |at: V3, turn: V3, scale: f32, anim: Anim, amount: f32| {
            let placed = Mesh::default().with(&mesh, Place::at(at).rot(turn).uniform(scale));
            parts.push(Part::moving(
                name,
                at,
                placed,
                anim,
                0.15 + 0.3 * n as f32,
                amount,
            ));
        };
        match sign.spot {
            Spot::Top => set(
                [h[0], h[1] + hr[1] * 0.9, h[2] + hr[2] * 0.05],
                [8.0, 0.0, 0.0],
                s,
                anim,
                0.6,
            ),
            Spot::Brow => {
                let y = h[1] + hr[1] * 0.42;
                let z = front(h, hr, h[0], y);
                set(
                    [h[0], y, z + 0.01],
                    [24.0, 0.0, 0.0],
                    s * 0.5,
                    Anim::None,
                    0.0,
                );
            }
            Spot::Behind => {
                let k = (hr[1] / 0.17).clamp(1.2, 2.0) * size;
                set(
                    [h[0], h[1] + hr[1] * 0.5 - 0.17 * k, h[2] + hr[2] * 0.95],
                    [6.0, 0.0, 0.0],
                    k,
                    anim,
                    0.3,
                );
            }
            Spot::Above => set(
                [h[0], h[1] + hr[1] + 0.09, h[2]],
                [0.0; 3],
                s * 0.95,
                Anim::Float,
                0.8,
            ),
            // On a body that is its own face: a brooch, on its side under the cheek.
            Spot::Neck
                if look.plan == Plan::Mushroom || f.head[1] - f.body[1] < f.body_r[1] * 0.45 =>
            {
                let (o, r) = if look.plan == Plan::Mushroom {
                    (f.body, f.body_r)
                } else {
                    (f.head, f.head_r)
                };
                let (x, y) = (o[0] - r[0] * 0.62, o[1] - r[1] * 0.42);
                let y = y.max(0.12);
                let z = front(o, r, x, y);
                set(
                    [x, y - 0.06, z - 0.01],
                    [-6.0, 32.0, 10.0],
                    size * 0.62,
                    Anim::None,
                    0.0,
                );
            }
            Spot::Neck => {
                // Hanging from a cord.
                let r = hr[0] * 0.8;
                let y = h[1] - hr[1] * 0.86;
                let z = front(b, br, b[0], y.clamp(b[1] - br[1] * 0.8, b[1] + br[1] * 0.8))
                    .min(h[2] - hr[2] * 0.55);
                let mut cord = Mesh::default();
                let path: Vec<V3> = (0..=24)
                    .map(|k| {
                        let a = TAU * k as f32 / 24.0;
                        let (x, d) = (a.cos() * r, a.sin());
                        let front = (z - 0.012 - h[2]).abs();
                        let depth = if d < 0.0 { front } else { hr[2] * 0.8 };
                        [h[0] + x, y - 0.03 * (0.5 - 0.5 * d), h[2] + d * depth]
                    })
                    .collect();
                limb(&mut cord, &path, 0.02, 0.02, deep(c.accent, 0.15));
                parts.push(Part::fixed("cord", cord));
                let placed = Mesh::default().with(
                    &mesh,
                    Place::at([h[0], y - 0.04 - 0.26 * s * 0.62, z - 0.045]).uniform(s * 0.62),
                );
                parts.push(Part::moving(
                    name,
                    [h[0], y, z - 0.03],
                    placed,
                    Anim::Sway,
                    0.3,
                    0.4,
                ));
            }
            Spot::Back => {
                let (at, lean) = if upright {
                    ([b[0], b[1] + br[1] * 0.25, b[2] + br[2] * 0.85], 34.0)
                } else {
                    ([b[0], b[1] + br[1] * 0.88, b[2] + br[2] * 0.2], 10.0)
                };
                set(at, [lean, 0.0, 0.0], size * 1.25, anim, 0.25);
            }
            Spot::Tail => {
                let t = f.tail;
                set(
                    [t[0], t[1], t[2] - 0.01],
                    [38.0, 0.0, 0.0],
                    size * 0.95,
                    Anim::Wag,
                    0.7,
                );
            }
            Spot::Sides => {
                for side in [-1.0f32, 1.0] {
                    let at = [
                        b[0] + side * br[0] * 0.86,
                        b[1] + br[1] * 0.3,
                        b[2] + br[2] * 0.1,
                    ];
                    // The same on both sides, as in a mirror.
                    let placed = Mesh::default().with(
                        &mesh,
                        Place::at(at)
                            .rot([0.0, side * -14.0, side * -52.0])
                            .uniform(size * 0.8),
                    );
                    let name = if side < 0.0 { "side_l" } else { "side_r" };
                    parts.push(Part::moving(name, at, placed, anim, 0.2, side * 0.5));
                }
            }
            Spot::Around => {
                let r = br[0].max(hr[0]).max(br[2] * 0.8) + 0.24;
                let y = b[1] + br[1] * 0.35;
                let mut ring = Mesh::default();
                for k in 0..3 {
                    let a = TAU * k as f32 / 3.0 - PI / 2.0 + 0.55;
                    ring.add(
                        &mesh,
                        Place::at([b[0] + a.cos() * r, y - 0.06, b[2] + a.sin() * r])
                            .rot([0.0, 90.0 - a.to_degrees() + 180.0, 0.0])
                            .uniform(size * 0.55),
                    );
                }
                parts.push(Part::moving(
                    name,
                    [b[0], y, b[2]],
                    ring,
                    Anim::Spin,
                    0.0,
                    0.4,
                ));
            }
        }
    }
}
