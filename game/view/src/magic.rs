//! The magic of each species: a rune of light that no other has, an enchantment that plays
//! around it from the day it hatches, both in a light of its own; and, for a last form, the
//! magic circle it stands in.

use std::f32::consts::{PI, TAU};

use koru_core::kin::{Look, Plan};
use koru_core::sign::Spot;

use super::charm::{front, petal};
use super::{Colors, Frame, ball, curve, ell, limb, pale, tier};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix};
use crate::model::Part;

/// The light of a species: one of twelve, far from the colour of its own coat.
pub(super) fn light(look: &Look) -> Rgba {
    const LIGHTS: [&str; 12] = [
        "#ffe45c", "#7dffb2", "#5cf0ff", "#c79bff", "#ff8fd0", "#ffb45c", "#c8ff5c", "#8fc4ff",
        "#ff8a7a", "#f4ecff", "#5cffe0", "#ffd0a8",
    ];
    let body = hex(look.colors[0]);
    let far = |c: Rgba| (0..3).map(|k| (c[k] - body[k]).abs()).sum::<f32>();
    let n = usize::from(look.number) * 5 + usize::from(look.number) / 12;
    let mut choices = (0..12).map(|k| hex(LIGHTS[(n + k) % 12]));
    glow(
        choices
            .find(|c| far(*c) > 0.6)
            .unwrap_or_else(|| hex(LIGHTS[n % 12])),
    )
}

/// The rune of a species, about one unit tall, its middle on the origin, facing −Z: a
/// heart, what stands on it and what hangs from it. A hundred and eighty of them.
fn rune(number: u16, color: Rgba) -> Mesh {
    let mut m = Mesh::default();
    let n = usize::from(number.max(1) - 1);
    // Neighbours in the register have nothing in common.
    let (heart, top, foot) = (n % 6, (n / 6 + n) % 5, (n / 30 + n) % 6);
    let thick = 0.05;
    let mut line = |points: &[[f32; 2]]| {
        let path: Vec<V3> = points.iter().map(|p| [p[0], p[1], 0.0]).collect();
        m.add(
            &Mesh::tube(&path, |_| thick, |_| color, 4),
            Place::at([0.0; 3]),
        );
    };
    let arc = |o: [f32; 2], r: f32, from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=10)
            .map(|k| {
                let a = (from + (to - from) * k as f32 / 10.0).to_radians();
                [o[0] + a.cos() * r, o[1] + a.sin() * r]
            })
            .collect()
    };
    match heart {
        0 => line(&arc([0.0, 0.0], 0.2, 0.0, 360.0)),
        1 => line(&[
            [0.0, 0.22],
            [0.22, 0.0],
            [0.0, -0.22],
            [-0.22, 0.0],
            [0.0, 0.22],
        ]),
        2 => line(&[[0.0, 0.22], [0.24, -0.2], [-0.24, -0.2], [0.0, 0.22]]),
        3 => line(&arc([0.08, 0.0], 0.22, 60.0, 300.0)),
        4 => {
            let spiral: Vec<[f32; 2]> = koru_path(0.22, 1.5, 16)
                .iter()
                .map(|p| [p[0], p[1]])
                .collect();
            line(&spiral);
        }
        _ => {
            line(&[[-0.2, -0.2], [0.2, 0.2]]);
            line(&[[-0.2, 0.2], [0.2, -0.2]]);
        }
    }
    match top {
        0 => line(&[[0.0, 0.2], [0.0, 0.5]]),
        1 => line(&[[-0.22, 0.48], [0.0, 0.22], [0.22, 0.48]]),
        2 => line(&arc([0.0, 0.5], 0.2, 200.0, 340.0)),
        3 => line(&[[-0.24, 0.34], [0.24, 0.34]]),
        _ => line(&arc([0.0, 0.38], 0.1, 0.0, 360.0)),
    }
    match foot {
        0 => line(&[[0.0, -0.2], [0.0, -0.52]]),
        1 => line(&[[-0.2, -0.5], [0.0, -0.22], [0.2, -0.5]]),
        2 => {
            line(&[[-0.2, -0.34], [0.2, -0.34]]);
            line(&[[-0.1, -0.5], [0.1, -0.5]]);
        }
        3 => line(&arc([0.0, -0.5], 0.18, 20.0, 160.0)),
        4 => {
            line(&[[-0.12, -0.26], [-0.12, -0.5]]);
            line(&[[0.12, -0.26], [0.12, -0.5]]);
        }
        _ => line(&[[0.0, -0.22], [0.16, -0.36], [-0.12, -0.42], [0.04, -0.56]]),
    }
    m
}

fn around(o: V3, r: f32, a: f32, y: f32) -> V3 {
    [o[0] + a.cos() * r, y, o[2] + a.sin() * r]
}

/// A small star of light, whose rays cross.
fn spark(m: &mut Mesh, at: V3, s: f32, color: Rgba) {
    ell(m, [s * 0.24, s, s * 0.24], color, at);
    ell(m, [s, s * 0.24, s * 0.24], color, at);
    ball(m, s * 0.42, glow(hex("#ffffff")), at);
}

/// The magic of a creature: its rune, its enchantment, its circle.
pub(super) fn wear(look: &Look, f: &Frame, c: Colors, parts: &mut Vec<Part>) {
    let own = light(look);
    let grown = f32::from(tier() - 1);
    let mark = rune(look.number, own);
    brand(look, f, &mark, grown, parts);
    enchantment(look, f, c, own, &mark, parts);
    if tier() == 3 {
        circle(look, f, own, &mark, parts);
    }
}

/// Its rune on its brow, or on its chest when its brow is taken.
fn brand(look: &Look, f: &Frame, mark: &Mesh, grown: f32, parts: &mut Vec<Part>) {
    let taken = look
        .signs
        .iter()
        .any(|s| matches!(s.spot, Spot::Brow | Spot::Top));
    let chest = matches!(
        look.plan,
        Plan::Biped | Plan::Bird | Plan::Penguin | Plan::Hopper | Plan::Golem | Plan::Bat
    );
    let (at, s) = if chest && taken {
        let (b, r) = (f.body, f.body_r);
        let y = b[1] + r[1] * 0.05;
        ([b[0], y, front(b, r, b[0], y) - 0.05], r[0] * 0.62)
    } else {
        let (h, r) = (f.head, f.head_r);
        let y = h[1] + r[1] * 0.66;
        (
            [h[0], y, front(h, r, h[0], y) - 0.02],
            r[0].min(0.26) * 0.62,
        )
    };
    let mesh = Mesh::default().with(
        mark,
        Place::at(at)
            .rot([if chest && taken { 0.0 } else { 34.0 }, 0.0, 0.0])
            .uniform(s * (1.0 + 0.1 * grown)),
    );
    parts.push(Part::moving("rune", at, mesh, Anim::Twinkle, 0.0, 1.0));
}

/// What plays around it, one of eighteen enchantments, richer as it grows.
fn enchantment(look: &Look, f: &Frame, c: Colors, own: Rgba, mark: &Mesh, parts: &mut Vec<Part>) {
    let stage = usize::from(tier() - 1);
    let grown = stage as f32;
    let (o, br, hr) = (f.body, f.body_r, f.head_r);
    let r = br[0].max(hr[0]).max(br[2] * 0.75) + 0.16;
    let (low, high) = ((o[1] - br[1]).max(0.08), f.top());
    let mid = (low + high) * 0.5;
    let white = glow(hex("#ffffff"));
    let soft = glow(pale(own, 0.5));
    let mut m = Mesh::default();
    let turning = |parts: &mut Vec<Part>, m: Mesh, speed: f32| {
        parts.push(Part::moving(
            "magic",
            [o[0], mid, o[2]],
            m,
            Anim::Spin,
            0.1,
            speed,
        ));
    };
    let hovering = |parts: &mut Vec<Part>, m: Mesh| {
        parts.push(Part::moving(
            "magic",
            [o[0], mid, o[2]],
            m,
            Anim::Float,
            0.2,
            0.5,
        ));
    };
    match look.magic() {
        0 => {
            // Stardust rising around it in a spiral.
            let n = 22 + 10 * stage;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let a = t * TAU * (1.2 + 0.4 * grown);
                let at = around(o, r * (1.05 - 0.25 * t), a, low + (high - low) * 1.1 * t);
                ball(
                    &mut m,
                    0.01 + 0.018 * (1.0 - t),
                    if k % 4 == 0 { white } else { own },
                    at,
                );
            }
            spark(&mut m, around(o, r * 0.8, 0.4, high), 0.06, own);
            turning(parts, m, 1.2);
        }
        1 => {
            // Fireflies.
            for k in 0..6 + 4 * stage {
                let a = k as f32 * 2.399_963;
                let y = low + (high - low) * ((k * 5) % 8) as f32 / 7.0;
                let at = around(o, r * (0.95 + 0.08 * (k % 3) as f32), a, y);
                ball(&mut m, 0.026, own, at);
                ball(&mut m, 0.013, white, [at[0], at[1] + 0.03, at[2]]);
            }
            turning(parts, m, 0.5);
        }
        2 => {
            // Little worlds, one of them ringed.
            for k in 0..2 + stage {
                let a = TAU * k as f32 / (2 + stage) as f32 + 0.9;
                let at = around(o, r * 1.1, a, mid + 0.16 * (k as f32 - 0.8));
                let s = 0.05 + 0.014 * k as f32;
                ball(&mut m, s, [own, soft, c.accent, c.body][k % 4], at);
                if k % 2 == 0 {
                    m.add(
                        &Mesh::ellipsoid([s * 1.8, 0.007, s * 1.8], white, 16),
                        Place::at(at).rot([22.0, 0.0, 14.0]),
                    );
                }
            }
            turning(parts, m, 0.9);
        }
        3 => {
            // An aurora: curtains of light behind it.
            for k in 0..9 + 2 * stage {
                let n = (8 + 2 * stage) as f32;
                let a = PI * (0.12 + 0.76 * k as f32 / n);
                let tall = 0.3 + 0.12 * grown + 0.1 * (k as f32 * 1.7).sin();
                let at = around(o, r * 1.05, a, high * 0.45);
                m.add(
                    &petal(tall, 0.045, glow(mix(own, soft, (k % 3) as f32 * 0.4))),
                    Place::at(at).rot([0.0, 0.0, 6.0 * (k as f32).sin()]),
                );
            }
            hovering(parts, m);
        }
        4 => {
            // Butterflies of light.
            for k in 0..3 + stage {
                let a = TAU * k as f32 / (3 + stage) as f32 + 0.5;
                let at = around(
                    o,
                    r * 1.02,
                    a,
                    low + (high - low) * (0.4 + 0.22 * (k % 3) as f32),
                );
                for side in [-1.0f32, 1.0] {
                    for (tilt, s) in [(48.0f32, 0.1f32), (118.0, 0.07)] {
                        m.add(
                            &petal(s, s * 0.42, if tilt < 90.0 { own } else { soft }),
                            Place::at(at).rot([0.0, 0.0, side * -tilt]),
                        );
                    }
                }
                ell(&mut m, [0.008, 0.032, 0.008], white, at);
            }
            turning(parts, m, 0.6);
        }
        5 => {
            // Its own rune, floating around it.
            for k in 0..3 + stage {
                let a = TAU * k as f32 / (3 + stage) as f32 + 0.4;
                m.add(
                    mark,
                    Place::at(around(o, r * 1.05, a, mid))
                        .rot([0.0, 270.0 - a.to_degrees(), 0.0])
                        .uniform(0.17 + 0.03 * grown),
                );
            }
            turning(parts, m, 0.7);
        }
        6 => {
            // A gate of light standing behind it.
            let big = (high * 0.46).max(r) * (0.9 + 0.08 * grown);
            let at = [o[0], big + 0.06, o[2] + br[2] + 0.1];
            for (q, thick) in [(1.0f32, 0.014f32), (0.86, 0.008)] {
                let ring: Vec<V3> = (0..=40)
                    .map(|k| {
                        let a = TAU * k as f32 / 40.0;
                        [at[0] + a.cos() * big * q, at[1] + a.sin() * big * q, at[2]]
                    })
                    .collect();
                limb(&mut m, &ring, thick, thick, own);
            }
            for k in 0..6 + 2 * stage {
                let a = TAU * k as f32 / (6 + 2 * stage) as f32;
                m.add(
                    mark,
                    Place::at([
                        at[0] + a.cos() * big * 1.13,
                        at[1] + a.sin() * big * 1.13,
                        at[2],
                    ])
                    .rot([0.0, 0.0, a.to_degrees() - 90.0])
                    .uniform(0.12),
                );
            }
            hovering(parts, m);
        }
        7 => {
            // Floating crystals.
            for k in 0..3 + 2 * stage {
                let a = TAU * k as f32 / (3 + 2 * stage) as f32 + 0.2;
                let at = around(o, r * 1.08, a, mid - 0.1 + 0.14 * (k % 3) as f32);
                let mut gem = Mesh::cone(0.032, 0.09, own, white, 5);
                gem.add(
                    &Mesh::cone(0.032, 0.055, own, soft, 5),
                    Place::at([0.0; 3]).rot([180.0, 0.0, 0.0]),
                );
                m.add(&gem.faceted(), Place::at(at).rot([0.0, 0.0, 14.0]));
            }
            turning(parts, m, 0.8);
        }
        8 => {
            // Rings of light crossing around it.
            for k in 0..1 + stage {
                let tilt = [24.0f32, -30.0, 68.0][k];
                let ring: Vec<V3> = (0..=40)
                    .map(|j| {
                        let a = TAU * j as f32 / 40.0;
                        [a.cos() * r * 1.1, 0.0, a.sin() * r * 1.1]
                    })
                    .collect();
                let mut hoop = Mesh::default();
                limb(&mut hoop, &ring, 0.009, 0.009, own);
                ball(&mut hoop, 0.038, white, ring[4]);
                ball(&mut hoop, 0.028, own, ring[24]);
                m.add(&hoop, Place::at([o[0], mid, o[2]]).rot([0.0, 0.0, tilt]));
            }
            turning(parts, m, 1.4);
        }
        9 => {
            // A constellation over it, its stars joined.
            let n = 5 + stage;
            let stars: Vec<V3> = (0..n)
                .map(|k| {
                    let t = k as f32 / (n - 1) as f32 - 0.5;
                    [
                        o[0] + t * 2.2 * r,
                        high * 0.92 + 0.13 * (k as f32 * 2.3 + f32::from(look.number)).sin(),
                        o[2] + 0.2,
                    ]
                })
                .collect();
            for w in stars.windows(2) {
                limb(&mut m, w, 0.005, 0.005, soft);
            }
            for (k, at) in stars.iter().enumerate() {
                spark(&mut m, *at, 0.045 + 0.02 * (k % 2) as f32, own);
            }
            hovering(parts, m);
        }
        10 => {
            // Will-o'-the-wisps.
            for k in 0..3 + stage {
                let a = TAU * k as f32 / (3 + stage) as f32 + 0.7;
                let at = around(o, r * 1.05, a, mid - 0.06 + 0.12 * (k % 2) as f32);
                ball(&mut m, 0.042, own, at);
                m.add(
                    &petal(0.14, 0.036, own),
                    Place::at(at).rot([0.0, 0.0, 10.0]),
                );
                ball(&mut m, 0.022, white, [at[0], at[1], at[2] - 0.03]);
            }
            turning(parts, m, 1.0);
        }
        11 => {
            // Feathers of light, falling.
            for k in 0..5 + 2 * stage {
                let a = k as f32 * 2.399_963;
                let y = low + (high - low) * ((k * 3) % 7) as f32 / 6.0;
                m.add(
                    &petal(0.15, 0.026, if k % 2 == 0 { own } else { soft }),
                    Place::at(around(o, r * 1.02, a, y)).rot([20.0, 40.0 * k as f32, 70.0]),
                );
            }
            hovering(parts, m);
        }
        12 => {
            // A wreath of petals blowing around it.
            for k in 0..9 + 4 * stage {
                let a = TAU * k as f32 / (9 + 4 * stage) as f32;
                let y = mid + 0.1 * (a * 2.0).sin();
                m.add(
                    &petal(0.085, 0.036, [own, soft, glow(c.accent)][k % 3]),
                    Place::at(around(o, r * 1.05, a, y)).rot([
                        30.0 * k as f32,
                        -a.to_degrees(),
                        70.0,
                    ]),
                );
            }
            turning(parts, m, 1.1);
        }
        13 => {
            // Bubbles with a spark in each.
            for k in 0..5 + 2 * stage {
                let a = k as f32 * 2.399_963 + 1.0;
                let y = low + (high - low) * 1.1 * k as f32 / (5 + 2 * stage) as f32;
                let at = around(o, r * 1.02, a, y);
                let s = 0.036 + 0.014 * (k % 3) as f32;
                ball(&mut m, s, pale(own, 0.35), at);
                ball(
                    &mut m,
                    s * 0.4,
                    white,
                    [at[0] - s * 0.4, at[1] + s * 0.4, at[2] - s * 0.7],
                );
            }
            hovering(parts, m);
        }
        14 => {
            // Two great koru of light, unrolling at its sides.
            for side in [-1.0f32, 1.0] {
                for k in 0..1 + stage {
                    let s = 0.15 - 0.03 * k as f32;
                    let mut fern = Mesh::default();
                    let path = koru_path(s, 1.6, 30);
                    limb(
                        &mut fern,
                        &path,
                        0.016,
                        0.008,
                        if k == 0 { own } else { soft },
                    );
                    let at = [
                        o[0] + side * (r + 0.05 + 0.04 * k as f32),
                        mid + 0.02 + 0.24 * k as f32,
                        o[2] + 0.06,
                    ];
                    m.add(
                        &fern,
                        Place::at(at).rot([0.0, if side < 0.0 { 180.0 } else { 0.0 }, 0.0]),
                    );
                }
            }
            hovering(parts, m);
        }
        15 => {
            // Sparks of lightning leaping around it.
            for k in 0..3 + stage {
                let a = TAU * k as f32 / (3 + stage) as f32 + 0.35;
                let path: Vec<V3> = (0..=5)
                    .map(|j| {
                        let t = j as f32 / 5.0;
                        let zig = if j % 2 == 0 { 0.1 } else { -0.1 };
                        around(o, r * 1.05, a + zig * 1.4, mid - 0.18 + 0.36 * t)
                    })
                    .collect();
                limb(&mut m, &path, 0.015, 0.006, own);
                spark(&mut m, path[5], 0.045, own);
            }
            turning(parts, m, 1.6);
        }
        16 => {
            // The moon's phases in an arch over it.
            let n = 5 + 2 * (stage / 2);
            for k in 0..n {
                let t = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
                let a = PI / 2.0 - t * 1.1;
                let s = 0.05 * (1.0 - 0.45 * t.abs());
                let at = [
                    o[0] + a.cos() * r * 1.35,
                    mid + a.sin() * (high - mid + 0.16),
                    o[2] + 0.12,
                ];
                ball(&mut m, s, soft, at);
                if t.abs() > 0.1 {
                    let shift = s * 0.8 * t.signum();
                    ball(
                        &mut m,
                        s * 0.92,
                        c.body,
                        [at[0] - shift, at[1], at[2] - s * 0.45],
                    );
                }
            }
            hovering(parts, m);
        }
        _ => {
            // A lotus of light opening under it.
            let n = 9 + 3 * stage;
            let wide = f.shadow * 0.95;
            for k in 0..n {
                let a = TAU * k as f32 / n as f32;
                m.add(
                    &petal(
                        0.2 + 0.05 * grown,
                        0.06,
                        if k % 2 == 0 { own } else { soft },
                    ),
                    Place::at([a.cos() * wide, 0.03, a.sin() * wide]).rot([
                        a.sin() * 58.0,
                        0.0,
                        -a.cos() * 58.0,
                    ]),
                );
            }
            parts.push(Part::moving("magic", [0.0; 3], m, Anim::Spin, 0.0, 0.3));
        }
    }
}

/// The magic circle of a last form: a figure of as many points as its number says, between
/// two rings, with its rune at each point.
fn circle(look: &Look, f: &Frame, own: Rgba, mark: &Mesh, parts: &mut Vec<Part>) {
    let mut m = Mesh::default();
    let r = f.shadow * 1.22;
    let ring = |q: f32| -> Vec<V3> {
        (0..=44)
            .map(|k| around([0.0; 3], r * q, TAU * k as f32 / 44.0, 0.03))
            .collect()
    };
    limb(&mut m, &ring(1.0), 0.014, 0.014, own);
    limb(&mut m, &ring(0.84), 0.007, 0.007, own);
    let points = 3 + usize::from(look.number) % 6;
    let skip = if points > 4 { 2 } else { 1 };
    let corner = |k: usize, q: f32| {
        around(
            [0.0; 3],
            r * q,
            TAU * (k % points) as f32 / points as f32,
            0.03,
        )
    };
    for k in 0..points {
        if look.number / 6 % 3 == 2 {
            // Bent sides, like a flower's.
            let side = curve(corner(k, 0.84), corner(k, 0.2), corner(k + 1, 0.84), 8);
            limb(&mut m, &side, 0.008, 0.008, own);
        } else {
            limb(
                &mut m,
                &[corner(k, 0.84), corner(k + skip, 0.84)],
                0.008,
                0.008,
                own,
            );
        }
        let a = TAU * k as f32 / points as f32;
        m.add(
            mark,
            Place::at(corner(k, 1.16))
                .rot([90.0, 90.0 - a.to_degrees(), 0.0])
                .uniform(0.15),
        );
    }
    parts.push(Part::moving("aura_ring", [0.0; 3], m, Anim::Spin, 0.0, 0.6));
}
