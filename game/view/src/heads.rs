//! The faces: eighteen heads, from a bear cub's to a hammerhead's. A creature keeps its
//! face all its life (`koru_core::sign::Head`), whatever body it takes.

use koru_core::sign::Head;

use super::charm::{front, nose, petal, smile};
use super::{Colors, DARK, SEG, ball, curve, deep, ell, limb, pale, tier};
use crate::mesh::{Mesh, Place, Rgba, V3, hex, mix};

thread_local! {
    /// The face of the one being built.
    pub(super) static HEAD: std::cell::Cell<Head> = const { std::cell::Cell::new(Head::Bear) };
}

const IVORY: &str = "#fffaf0";

/// A head at `head` (radius `r`), its face toward −Z: the skull, then its own muzzle,
/// small on the young, longer once grown. Where its eyes go: height, spread, depth, size.
pub(super) fn head(m: &mut Mesh, c: Colors, head: V3, r: f32, snout: f32) -> [f32; 4] {
    let grown = f32::from(tier() - 1);
    // Its skull: wide, narrow, flat or long.
    let k = match HEAD.get() {
        Head::Cat | Head::Owl => [1.14, 0.94, 0.92],
        Head::Horse | Head::Anteater => [0.86, 1.02, 1.0],
        Head::Hippo => [1.06, 0.9, 1.0],
        Head::Gills | Head::Gecko => [1.24, 0.82, 0.98],
        Head::Rodent => [1.02, 1.04, 0.96],
        Head::Hammer => [0.9, 0.86, 1.0],
        Head::Pig => [1.1, 0.96, 0.96],
        _ => [1.05, 0.95, 1.0],
    };
    let skull = [r * k[0], r * k[1], r * k[2]];
    m.add(&Mesh::ellipsoid(skull, c.body, SEG), Place::at(head));
    let muzzle = pale(mix(c.belly, c.body, 0.1), 0.1);
    let long = 1.0 + 0.16 * grown + 0.12 * snout.clamp(0.0, 1.5);
    let on = |x: f32, y: f32| -> V3 {
        let (x, y) = (head[0] + x * r, head[1] + y * r);
        [x, y, front(head, skull, x, y)]
    };
    let eye = |spread: f32, y: f32, size: f32| -> [f32; 4] {
        let p = on(spread, y);
        [p[1], p[0] - head[0], p[2], size * r]
    };
    // A muzzle in front of the skull: its half width, half height and length, and how low.
    let snoot = |m: &mut Mesh, w: f32, h: f32, l: f32, y: f32, color: Rgba| -> (V3, V3) {
        let at = [head[0], head[1] + y * r, head[2] - r * 0.72];
        let radii = [w * r, h * r, l * r * long];
        m.add(&Mesh::ellipsoid(radii, color, 18), Place::at(at));
        (at, radii)
    };
    let tip = |(at, radii): (V3, V3)| at[2] - radii[2];
    match HEAD.get() {
        Head::Bear => {
            let s = snoot(m, 0.44, 0.31, 0.38, -0.34, muzzle);
            nose(m, [head[0], s.0[1] + r * 0.16, tip(s) + r * 0.04], r * 0.15);
            let y = s.0[1] - r * 0.07;
            smile(
                m,
                [head[0], y, front(s.0, s.1, 0.0, y) - 0.004],
                r * 0.27,
                r * 0.5,
            );
            eye(0.5, 0.12, 0.2)
        }
        Head::Fox => {
            // A long nose tapering to a point, white cheeks.
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.52, -0.3);
                m.add(
                    &petal(r * 0.62, r * 0.26, muzzle),
                    Place::at([p[0], p[1] - r * 0.12, p[2] + r * 0.12]).rot([
                        0.0,
                        0.0,
                        side * -72.0,
                    ]),
                );
            }
            let root = [head[0], head[1] - r * 0.18, head[2] - r * 0.55];
            let end = [
                head[0],
                head[1] - r * 0.34,
                head[2] - r * (1.28 + 0.22 * long),
            ];
            let path = curve(
                root,
                [head[0], head[1] - r * 0.2, head[2] - r * 1.05],
                end,
                8,
            );
            let (a, b) = (c.body, muzzle);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * (0.42 - 0.3 * t),
                    move |t| mix(a, b, t * 0.9),
                    12,
                ),
                Place::at([0.0; 3]),
            );
            ball(m, r * 0.12, hex(DARK), end);
            smile(
                m,
                [head[0], head[1] - r * 0.52, head[2] - r * 1.05],
                r * 0.2,
                r * 0.3,
            );
            eye(0.5, 0.16, 0.19)
        }
        Head::Cat => {
            // Flat: a tiny pink nose between two round pads, and whiskers.
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.17, -0.36);
                ell(m, [r * 0.21, r * 0.17, r * 0.15], muzzle, p);
                for k in [-1.0f32, 0.0, 1.0] {
                    let from = [p[0] + side * r * 0.12, p[1] + k * r * 0.05, p[2] - r * 0.1];
                    let to = [
                        from[0] + side * r * 0.72,
                        from[1] + k * r * 0.17,
                        from[2] + r * 0.18,
                    ];
                    limb(m, &[from, to], r * 0.02, r * 0.008, hex(IVORY));
                }
            }
            let p = on(0.0, -0.24);
            ell(
                m,
                [r * 0.1, r * 0.07, r * 0.07],
                hex("#ff8fa6"),
                [p[0], p[1], p[2] - r * 0.1],
            );
            let p = on(0.0, -0.46);
            smile(m, [p[0], p[1], p[2] - r * 0.13], r * 0.2, r * 0.4);
            eye(0.52, 0.14, 0.22)
        }
        Head::Rodent => {
            // Two round cheeks, a button of a nose and two front teeth.
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.4, -0.4);
                ell(m, [r * 0.36, r * 0.32, r * 0.24], muzzle, p);
            }
            let p = on(0.0, -0.22);
            ball(m, r * 0.13, hex("#e0708a"), [p[0], p[1], p[2] - r * 0.08]);
            let p = on(0.0, -0.46);
            for side in [-1.0f32, 1.0] {
                m.add(
                    &Mesh::ellipsoid([r * 0.075, r * 0.15, r * 0.04], hex(IVORY), 10),
                    Place::at([p[0] + side * r * 0.075, p[1] - r * 0.09, p[2] - r * 0.1]),
                );
            }
            smile(
                m,
                [p[0], p[1] + r * 0.04, p[2] - r * 0.11],
                r * 0.2,
                r * 0.4,
            );
            eye(0.48, 0.16, 0.19)
        }
        Head::Duck => {
            // A flat bill, wide at its end, turned up into a smile.
            let bill = mix(hex("#ffb238"), c.accent, 0.15);
            let y = head[1] - r * 0.26;
            for (h, k, w) in [(0.0f32, 1.0f32, 0.44f32), (-0.13, 0.82, 0.38)] {
                let color = if h == 0.0 { bill } else { deep(bill, 0.25) };
                let l = r * 0.62 * k * long;
                m.add(
                    &Mesh::ellipsoid([r * w, r * 0.085, l], color, 16),
                    Place::at([head[0], y + h * r, head[2] - r * 0.85]).rot([-7.0, 0.0, 0.0]),
                );
            }
            for side in [-1.0f32, 1.0] {
                ball(
                    m,
                    r * 0.035,
                    deep(bill, 0.8),
                    [head[0] + side * r * 0.12, y + r * 0.08, head[2] - r * 1.15],
                );
            }
            eye(0.5, 0.2, 0.2)
        }
        Head::Trunk => {
            // A little trunk, curling up at its end.
            let root = on(0.0, -0.14);
            let len = r * 0.62 * long;
            let mut path = curve(
                [root[0], root[1], root[2] + r * 0.2],
                [root[0], root[1] - r * 0.1, root[2] - len * 0.8],
                [root[0], root[1] - len * 0.95, root[2] - len * 0.55],
                9,
            );
            let end = path[9];
            path.extend(
                curve(
                    end,
                    [end[0], end[1] - len * 0.4, end[2] - len * 0.1],
                    [end[0], end[1] - len * 0.2, end[2] - len * 0.6],
                    6,
                )
                .into_iter()
                .skip(1),
            );
            let (a, b) = (c.body, muzzle);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * (0.27 - 0.13 * t),
                    move |t| {
                        deep(
                            mix(a, b, t * 0.5),
                            if (t * 9.0).fract() < 0.25 { 0.16 } else { 0.0 },
                        )
                    },
                    12,
                ),
                Place::at([0.0; 3]),
            );
            ball(m, r * 0.14, b, *path.last().unwrap_or(&end));
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.42, -0.52);
                smile(m, [p[0], p[1], p[2] - 0.004], r * 0.13, r * 0.5);
            }
            eye(0.54, 0.16, 0.19)
        }
        Head::Hippo => {
            // A great square muzzle, two nostrils on top.
            let s = snoot(m, 0.68, 0.38, 0.46, -0.38, muzzle);
            for side in [-1.0f32, 1.0] {
                let x = head[0] + side * r * 0.25;
                let y = s.0[1] + r * 0.24;
                ell(
                    m,
                    [r * 0.075, r * 0.05, r * 0.06],
                    deep(muzzle, 0.75),
                    [x, y, front(s.0, s.1, x, y) - 0.002],
                );
            }
            let y = s.0[1] - r * 0.02;
            smile(
                m,
                [head[0], y, front(s.0, s.1, 0.0, y) - 0.005],
                r * 0.42,
                r * 0.72,
            );
            eye(0.46, 0.28, 0.18)
        }
        Head::Owl => {
            // Two great discs around the eyes, a tiny beak between them.
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.42, 0.08);
                for (k, color, dz) in [(0.52f32, muzzle, 0.0f32), (0.42, pale(muzzle, 0.5), 0.03)] {
                    m.add(
                        &Mesh::ellipsoid([r * k, r * k, r * 0.12], color, 18),
                        Place::at([p[0], p[1], p[2] - dz * r]).rot([0.0, side * -24.0, 0.0]),
                    );
                }
            }
            let p = on(0.0, -0.2);
            m.add(
                &Mesh::cone(r * 0.13, r * 0.34, hex("#ffb238"), hex("#e0862a"), 10),
                Place::at([p[0], p[1] + r * 0.1, p[2] - r * 0.12]).rot([186.0, 0.0, 0.0]),
            );
            let mut e = eye(0.42, 0.08, 0.22);
            e[2] -= r * 0.1;
            e
        }
        Head::Hook => {
            // A parrot's beak: a round hook over a small chin.
            let horn = mix(hex("#ff9a3c"), c.accent, 0.3);
            let p = on(0.0, -0.06);
            let path = curve(
                [p[0], p[1], p[2] + r * 0.2],
                [p[0], p[1] + r * 0.1, p[2] - r * 0.6 * long],
                [p[0], p[1] - r * 0.52, p[2] - r * 0.42 * long],
                9,
            );
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * 0.28 * (1.0 - t).powf(0.55) + 0.003,
                    move |t| mix(horn, deep(horn, 0.6), t * t),
                    12,
                ),
                Place::at([0.0; 3]),
            );
            ell(
                m,
                [r * 0.17, r * 0.12, r * 0.2],
                deep(horn, 0.3),
                [p[0], p[1] - r * 0.36, p[2] - r * 0.05],
            );
            eye(0.52, 0.18, 0.19)
        }
        Head::Gills => {
            // An axolotl's: three feathery gills on each side, a wide smile.
            let frill = mix(c.accent, hex("#ff7a9c"), 0.35);
            for side in [-1.0f32, 1.0] {
                for (k, angle) in [(0, 38.0f32), (1, 68.0), (2, 100.0)] {
                    let root = [
                        head[0] + side * skull[0] * 0.82,
                        head[1] + r * (0.34 - 0.3 * k as f32),
                        head[2] + r * 0.2,
                    ];
                    let long = r * (0.85 + 0.12 * grown);
                    m.add(
                        &petal(long, r * 0.15, frill),
                        Place::at(root).rot([12.0, 0.0, side * -angle]),
                    );
                    for j in 1..4 {
                        let (s, co) = (angle.to_radians().sin(), angle.to_radians().cos());
                        let t = long * j as f32 / 4.0;
                        ball(
                            m,
                            r * 0.075,
                            pale(frill, 0.35),
                            [
                                root[0] + side * s * t,
                                root[1] + co * t + r * 0.08,
                                root[2] + t * 0.2,
                            ],
                        );
                    }
                }
            }
            let p = on(0.0, -0.3);
            smile(m, [p[0], p[1], p[2] - 0.006], r * 0.5, r * 1.1);
            eye(0.72, 0.14, 0.17)
        }
        Head::Anteater => {
            // A long thin tube of a nose, bent down.
            let p = on(0.0, -0.2);
            let len = r * 1.15 * long;
            let path = curve(
                [p[0], p[1], p[2] + r * 0.35],
                [p[0], p[1] + r * 0.02, p[2] - len * 0.6],
                [p[0], p[1] - len * 0.42, p[2] - len],
                10,
            );
            let (a, b) = (c.body, muzzle);
            m.add(
                &Mesh::tube(&path, |t| r * (0.4 - 0.27 * t), move |t| mix(a, b, t), 12),
                Place::at([0.0; 3]),
            );
            nose(m, path[10], r * 0.13);
            eye(0.52, 0.18, 0.18)
        }
        Head::Pig => {
            // A round snout with two nostrils.
            let pink = mix(muzzle, hex("#ff9fb2"), 0.45);
            let s = snoot(m, 0.36, 0.27, 0.42, -0.24, pink);
            let z = tip(s) + r * 0.05;
            m.add(
                &Mesh::ellipsoid([r * 0.34, r * 0.26, r * 0.07], pale(pink, 0.25), 18),
                Place::at([head[0], s.0[1], z]),
            );
            for side in [-1.0f32, 1.0] {
                ell(
                    m,
                    [r * 0.06, r * 0.1, r * 0.04],
                    deep(pink, 0.75),
                    [head[0] + side * r * 0.12, s.0[1], z - r * 0.05],
                );
            }
            let p = on(0.0, -0.6);
            smile(m, [p[0], p[1], p[2] - r * 0.02], r * 0.3, r * 0.8);
            eye(0.54, 0.16, 0.19)
        }
        Head::Wool => {
            // A sheep's: a cap of wool, a smooth pale face.
            let wool = pale(c.belly, 0.45);
            ell(
                m,
                [r * 0.72, r * 0.78, r * 0.3],
                muzzle,
                [head[0], head[1] - r * 0.12, head[2] - r * 0.74],
            );
            for k in 0..15 {
                let a = k as f32 * 2.399_963;
                let b = 0.22 + 1.25 * (k as f32 + 0.5) / 15.0;
                let (x, y, z) = (a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
                ball(
                    m,
                    r * 0.36,
                    if k % 2 == 0 { wool } else { deep(wool, 0.07) },
                    [
                        head[0] + x * r * 0.86,
                        head[1] + y * r * 0.82 + r * 0.06,
                        head[2] + z * r * 0.8 + r * 0.16,
                    ],
                );
            }
            let z = head[2] - r * 1.02;
            nose(m, [head[0], head[1] - r * 0.3, z], r * 0.12);
            smile(
                m,
                [head[0], head[1] - r * 0.5, z + r * 0.05],
                r * 0.22,
                r * 0.6,
            );
            [head[1] + r * 0.02, r * 0.42, head[2] - r * 0.94, r * 0.19]
        }
        Head::Horse => {
            // A long face, a pale blaze down it, soft nostrils.
            let root = [head[0], head[1] - r * 0.05, head[2] - r * 0.4];
            let len = r * 0.95 * long;
            let end = [
                head[0],
                head[1] - r * 0.5 - len * 0.2,
                head[2] - r * 0.5 - len,
            ];
            let path = curve(
                root,
                [head[0], head[1] - r * 0.12, head[2] - r - len * 0.3],
                end,
                8,
            );
            let (a, b) = (c.body, muzzle);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * (0.62 - 0.26 * t),
                    move |t| if t > 0.72 { b } else { a },
                    14,
                ),
                Place::at([0.0; 3]),
            );
            ball(m, r * 0.38, b, end);
            for side in [-1.0f32, 1.0] {
                ell(
                    m,
                    [r * 0.055, r * 0.08, r * 0.05],
                    deep(b, 0.75),
                    [
                        end[0] + side * r * 0.16,
                        end[1] + r * 0.13,
                        end[2] - r * 0.31,
                    ],
                );
            }
            // The blaze.
            for k in 0..5 {
                let p = path[1 + k];
                let up = r * (0.6 - 0.26 * (1 + k) as f32 / 8.0);
                ell(
                    m,
                    [r * 0.1, r * 0.05, r * 0.16],
                    pale(b, 0.5),
                    [p[0], p[1] + up, p[2] - r * 0.05],
                );
            }
            smile(
                m,
                [end[0], end[1] - r * 0.12, end[2] - r * 0.35],
                r * 0.2,
                r * 0.35,
            );
            eye(0.66, 0.24, 0.19)
        }
        Head::Hammer => {
            // The eyes far out, at the ends of a wide brow.
            let brow = [r * 1.75, r * 0.3, r * 0.42];
            let at = [head[0], head[1] + r * 0.2, head[2] - r * 0.5];
            m.add(&Mesh::ellipsoid(brow, c.body, SEG), Place::at(at));
            ell(
                m,
                [r * 0.55, r * 0.34, r * 0.34],
                muzzle,
                [head[0], head[1] - r * 0.36, head[2] - r * 0.6],
            );
            let y = head[1] - r * 0.34;
            smile(m, [head[0], y, head[2] - r * 0.96], r * 0.3, r * 0.6);
            [
                at[1] + r * 0.02,
                r * 1.2,
                front(at, brow, at[0] + r * 1.2, at[1]),
                r * 0.19,
            ]
        }
        Head::Walrus => {
            // A big soft moustache and two small tusks.
            for side in [-1.0f32, 1.0] {
                let p = on(side * 0.24, -0.34);
                ell(m, [r * 0.34, r * 0.28, r * 0.27], muzzle, p);
                for k in 0..4 {
                    let x = side * r * (0.12 + 0.12 * k as f32);
                    let y = p[1] - r * (0.05 - 0.02 * k as f32);
                    limb(
                        m,
                        &curve(
                            [head[0] + x, y, p[2] - r * 0.24],
                            [head[0] + x + side * r * 0.08, y - r * 0.12, p[2] - r * 0.36],
                            [head[0] + x + side * r * 0.2, y - r * 0.34, p[2] - r * 0.2],
                            4,
                        ),
                        r * 0.03,
                        r * 0.012,
                        hex(IVORY),
                    );
                }
                m.add(
                    &Mesh::cone(
                        r * 0.07,
                        r * (0.3 + 0.14 * grown),
                        hex(IVORY),
                        hex(IVORY),
                        9,
                    ),
                    Place::at([head[0] + side * r * 0.2, p[1] - r * 0.18, p[2] - r * 0.12])
                        .rot([176.0, 0.0, 0.0]),
                );
            }
            let p = on(0.0, -0.18);
            nose(m, [p[0], p[1], p[2] - r * 0.16], r * 0.17);
            eye(0.52, 0.16, 0.18)
        }
        Head::Goat => {
            // A narrow muzzle and a pointed beard.
            let s = snoot(m, 0.34, 0.32, 0.5, -0.32, muzzle);
            nose(m, [head[0], s.0[1] + r * 0.15, tip(s) + r * 0.05], r * 0.12);
            let y = s.0[1] - r * 0.08;
            smile(
                m,
                [head[0], y, front(s.0, s.1, 0.0, y) - 0.004],
                r * 0.2,
                r * 0.3,
            );
            let beard = pale(c.accent, 0.25);
            for k in [-1.0f32, 0.0, 1.0] {
                m.add(
                    &petal(r * (0.62 + 0.2 * grown - 0.14 * k.abs()), r * 0.15, beard),
                    Place::at([head[0] + k * r * 0.13, s.0[1] - r * 0.2, s.0[2] - r * 0.12]).rot([
                        168.0,
                        0.0,
                        k * 12.0,
                    ]),
                );
            }
            eye(0.54, 0.16, 0.19)
        }
        Head::Gecko => {
            // No nose, a grin from ear to ear, eyes bulging on top.
            for side in [-1.0f32, 1.0] {
                let at = [
                    head[0] + side * r * 0.62,
                    head[1] + r * 0.52,
                    head[2] - r * 0.42,
                ];
                ball(m, r * 0.42, c.body, at);
                let p = on(side * 0.1, -0.02);
                ball(m, r * 0.03, deep(c.body, 0.8), p);
            }
            ell(
                m,
                [skull[0] * 0.86, r * 0.42, skull[2] * 0.8],
                muzzle,
                [head[0], head[1] - r * 0.36, head[2] - r * 0.1],
            );
            let p = on(0.0, -0.28);
            smile(m, [p[0], p[1], p[2] - r * 0.03], r * 0.62, r * 1.05);
            [head[1] + r * 0.56, r * 0.62, head[2] - r * 0.76, r * 0.2]
        }
    }
}

/// The muzzle of a creature whose body is its face, in front of it at `at` (the middle of
/// the face, under its eyes) and in proportion to `r`. True when it has its own mouth, so
/// that no smile is to be drawn.
pub(super) fn feature(m: &mut Mesh, c: Colors, at: V3, r: f32) -> bool {
    let [x, y, z] = at;
    let light = pale(mix(c.belly, c.body, 0.1), 0.1);
    match HEAD.get() {
        Head::Bear | Head::Fox | Head::Goat | Head::Wool => {
            ell(m, [r * 0.36, r * 0.24, r * 0.2], light, [x, y, z]);
            nose(m, [x, y + r * 0.12, z - r * 0.18], r * 0.12);
            smile(m, [x, y - r * 0.06, z - r * 0.2], r * 0.22, r * 0.4);
            if HEAD.get() == Head::Goat {
                m.add(
                    &petal(r * 0.6, r * 0.17, pale(c.accent, 0.25)),
                    Place::at([x, y - r * 0.2, z - r * 0.08]).rot([170.0, 0.0, 0.0]),
                );
            }
            true
        }
        Head::Cat | Head::Walrus => {
            let tusks = HEAD.get() == Head::Walrus;
            for side in [-1.0f32, 1.0] {
                ell(
                    m,
                    [r * 0.2, r * 0.16, r * 0.16],
                    light,
                    [x + side * r * 0.16, y, z],
                );
                for k in [-1.0f32, 0.0, 1.0] {
                    let from = [x + side * r * 0.24, y + k * r * 0.05, z - r * 0.12];
                    limb(
                        m,
                        &[from, [from[0] + side * r * 0.6, from[1] + k * r * 0.18, z]],
                        r * 0.022,
                        r * 0.009,
                        hex(IVORY),
                    );
                }
                if tusks {
                    m.add(
                        &Mesh::cone(r * 0.07, r * 0.36, hex(IVORY), hex(IVORY), 9),
                        Place::at([x + side * r * 0.16, y - r * 0.08, z - r * 0.08])
                            .rot([176.0, 0.0, 0.0]),
                    );
                }
            }
            nose(m, [x, y + r * 0.1, z - r * 0.14], r * 0.1);
            if !tusks {
                smile(m, [x, y - r * 0.12, z - r * 0.15], r * 0.2, r * 0.4);
            }
            true
        }
        Head::Rodent => {
            for side in [-1.0f32, 1.0] {
                ell(
                    m,
                    [r * 0.26, r * 0.22, r * 0.14],
                    light,
                    [x + side * r * 0.24, y, z],
                );
                m.add(
                    &Mesh::ellipsoid([r * 0.07, r * 0.13, r * 0.035], hex(IVORY), 10),
                    Place::at([x + side * r * 0.07, y - r * 0.2, z - r * 0.1]),
                );
            }
            ball(m, r * 0.1, hex("#e0708a"), [x, y + r * 0.1, z - r * 0.1]);
            smile(m, [x, y - r * 0.08, z - r * 0.12], r * 0.2, r * 0.4);
            true
        }
        Head::Duck => {
            let bill = mix(hex("#ffb238"), c.accent, 0.15);
            for (h, k) in [(0.06f32, 1.0f32), (-0.08, 0.8)] {
                m.add(
                    &Mesh::ellipsoid(
                        [r * 0.42 * k, r * 0.08, r * 0.46 * k],
                        if k == 1.0 { bill } else { deep(bill, 0.25) },
                        16,
                    ),
                    Place::at([x, y + h * r, z - r * 0.06]).rot([-7.0, 0.0, 0.0]),
                );
            }
            true
        }
        Head::Trunk | Head::Anteater => {
            let thin = HEAD.get() == Head::Anteater;
            let (len, thick) = if thin { (0.85, 0.2) } else { (0.62, 0.24) };
            let path = curve(
                [x, y + r * 0.12, z + r * 0.15],
                [x, y + r * 0.1, z - r * len],
                [x, y - r * if thin { 0.3 } else { 0.62 }, z - r * len * 0.9],
                9,
            );
            let (a, b) = (c.body, light);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * thick * (1.0 - 0.45 * t),
                    move |t| mix(a, b, t * 0.7),
                    12,
                ),
                Place::at([0.0; 3]),
            );
            if thin {
                nose(m, path[9], r * 0.11);
            } else {
                ball(m, r * 0.14, b, path[9]);
            }
            true
        }
        Head::Hippo | Head::Pig => {
            let wide = if HEAD.get() == Head::Hippo { 0.5 } else { 0.28 };
            let color = if wide > 0.4 {
                light
            } else {
                mix(light, hex("#ff9fb2"), 0.45)
            };
            ell(m, [r * wide, r * 0.26, r * 0.26], color, [x, y, z]);
            for side in [-1.0f32, 1.0] {
                ell(
                    m,
                    [r * 0.05, r * 0.07, r * 0.04],
                    deep(color, 0.75),
                    [x + side * r * wide * 0.42, y + r * 0.08, z - r * 0.235],
                );
            }
            smile(m, [x, y - r * 0.1, z - r * 0.25], r * wide * 0.7, r * 0.6);
            true
        }
        Head::Owl | Head::Hook => {
            let horn = mix(hex("#ff9a3c"), c.accent, 0.2);
            let path = curve(
                [x, y + r * 0.16, z + r * 0.1],
                [x, y + r * 0.22, z - r * 0.44],
                [x, y - r * 0.24, z - r * 0.3],
                8,
            );
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * 0.2 * (1.0 - t).powf(0.55) + 0.003,
                    move |t| mix(horn, deep(horn, 0.6), t * t),
                    11,
                ),
                Place::at([0.0; 3]),
            );
            true
        }
        // The others have but their smile, on whatever they are.
        Head::Gills | Head::Horse | Head::Hammer | Head::Gecko => false,
    }
}
