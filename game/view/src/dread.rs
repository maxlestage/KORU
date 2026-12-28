//! What makes the creatures monsters: gaping mouths full of teeth, clusters of eyes, bare
//! bones, barbed tentacles, scythes, cracks burning in their hide.

use koru_core::kin::{Look, Plan, dread};

use super::{Colors, DARK, Frame, curve, ell, light_of, limb, tier};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, mix};
use crate::model::Part;

const BONE: &str = "#e6dcc0";
const GUM: &str = "#2a0710";

/// A spearhead: a thin blade, its base at the origin, pointing up (a ragged feather, a
/// thorn, the scale of a mane).
pub(super) fn blade(length: f32, width: f32, color: Rgba) -> Mesh {
    let low = length * 0.24;
    let edge = mix(color, hex(DARK), 0.45);
    Mesh::default()
        .with(
            &Mesh::cone(width, length - low, color, edge, 4),
            Place::at([0.0, low, 0.0]).scale([1.0, 1.0, 0.3]),
        )
        .with(
            &Mesh::cone(width, low, color, edge, 4),
            Place::at([0.0, low, 0.0])
                .rot([180.0, 0.0, 0.0])
                .scale([1.0, 1.0, 0.3]),
        )
}

/// A mouth gaping toward −Z on a rounded front: `w` and `h` its half width and height,
/// `round` the radius of what it opens in. Its teeth are long, uneven, and cross.
pub(super) fn maw(m: &mut Mesh, at: V3, w: f32, h: f32, round: f32, throat: Rgba) {
    // Where the lip is at an angle, following the curve of the head.
    let on = |a: f32, k: f32| -> V3 {
        let (x, y) = (a.cos() * w * k, a.sin() * h * k);
        // The corners drawn up, in a grin.
        let lift = 0.5 * h * (x / w).powi(2);
        [
            at[0] + x,
            at[1] + y + lift,
            at[2] + (x * x + y * y * 0.6) / (2.0 * round),
        ]
    };
    let steps = 24;
    let ring: Vec<V3> = (0..=steps)
        .map(|k| on(k as f32 / steps as f32 * std::f32::consts::TAU, 1.0))
        .collect();
    // The dark inside, a throat glowing in it, the lips.
    for quarter in ring.windows(7).step_by(6) {
        let mut hole: Vec<V3> = vec![on(0.0, 0.0)];
        hole.extend(quarter.iter().map(|p| [p[0], p[1], p[2] - 0.004]));
        m.add(&Mesh::skin(&hole, hex(GUM)), Place::at([0.0; 3]));
    }
    ell(
        m,
        [w * 0.42, h * 0.3, 0.01],
        glow(mix(throat, hex(GUM), 0.72)),
        [at[0], at[1] - h * 0.05, at[2] - 0.004],
    );
    let lip = hex("#4a0f1e");
    m.add(
        &Mesh::tube(&ring, |_| 0.012 + h * 0.06, |_| lip, 6),
        Place::at([0.0; 3]),
    );
    let ivory = hex("#fff8e2");
    let root = hex("#c9b98c");
    let n = 5 + 2 * usize::from(tier().min(3));
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        // Uneven: the canines long, the others as they come.
        let canine = k == 1 || k == n - 2;
        let uneven = 0.75 + 0.25 * ((k * 5 % 3) as f32) / 2.0;
        for (up, reach) in [(true, 1.15f32), (false, 0.85)] {
            let a = std::f32::consts::PI * if up { t } else { 1.0 + t };
            let p = on(a, 0.97);
            let long = h * reach * if canine { 1.35 } else { uneven };
            m.add(
                &Mesh::cone(w * 0.85 / n as f32, long, root, ivory, 5),
                Place::at([p[0], p[1], p[2] - 0.012]).rot([
                    if up { 176.0 } else { -4.0 },
                    0.0,
                    if up { 1.0 } else { -1.0 } * (t - 0.5) * 24.0,
                ]),
            );
        }
    }
}

/// Everything dreadful a look asks for, on its frame.
pub(super) fn wear(look: &Look, f: &Frame, c: Colors, m: &mut Mesh, parts: &mut Vec<Part>) {
    let fire = light_of(look.element);
    if look.dreads(dread::EYES) {
        more_eyes(f, fire, parts);
    }
    if look.dreads(dread::MAW) {
        let (b, r) = (f.body, f.body_r);
        let (w, h) = (r[0] * 0.72, r[1] * 0.4);
        let z = b[2] - r[2] * if look.plan == Plan::Golem { 1.12 } else { 1.06 };
        maw(m, [b[0], b[1] - r[1] * 0.12, z], w, h, r[0], fire);
    }
    if look.dreads(dread::BONES) {
        bones(look, f, m);
    }
    if look.dreads(dread::TENTACLES) {
        tentacles(f, c, fire, parts);
    }
    if look.dreads(dread::BLADES) {
        scythes(f, c, parts);
    }
    if look.dreads(dread::CRACKS) {
        cracks(f, fire, m);
    }
}

/// Smaller eyes around its own, that do not blink together.
fn more_eyes(f: &Frame, fire: Rgba, parts: &mut Vec<Part>) {
    let [y, spread, z, size] = f.eyes;
    let rows: &[(f32, f32, f32)] = if tier() >= 3 {
        &[(1.05, 1.9, 0.62), (0.35, 2.5, 0.5), (1.9, 0.9, 0.42)]
    } else {
        &[(1.05, 1.9, 0.6)]
    };
    for (k, (dx, up, s)) in rows.iter().enumerate() {
        let mut pair = Mesh::default();
        for side in [-1.0f32, 1.0] {
            let x = side * (spread * dx).max(size * 0.7);
            let yy = y + size * up;
            // On the curve of the skull: further back as they go up and out.
            let back = ((x * x + (size * up).powi(2)) / (2.0 * f.head_r[0].max(0.08))).min(0.12);
            let at = [x, yy, z + back];
            let s = size * s;
            ell(&mut pair, [s * 1.25, s * 1.1, s * 0.6], hex(DARK), at);
            ell(
                &mut pair,
                [s * 0.95, s * 0.8, s * 0.5],
                fire,
                [at[0], at[1], at[2] - s * 0.25],
            );
            ell(
                &mut pair,
                [s * 0.18, s * 0.7, s * 0.25],
                hex("#05070c"),
                [at[0], at[1], at[2] - s * 0.62],
            );
        }
        let name = ["eyes_2", "eyes_3", "eyes_4"][k];
        let at = [0.0, y + size * up, z];
        parts.push(Part::moving(
            name,
            at,
            pair,
            Anim::Blink,
            0.3 + 0.27 * k as f32,
            1.0,
        ));
    }
}

/// A skull over its brow and its muzzle, ribs around its body, spurs down its spine.
fn bones(look: &Look, f: &Frame, m: &mut Mesh) {
    let bone = hex(BONE);
    let old = hex("#b7a981");
    let (h, hr) = (f.head, f.head_r);
    let [ey, spread, ez, size] = f.eyes;
    // The top of the skull, down between the eyes, and the cheekbones.
    ell(
        m,
        [hr[0] * 0.9, hr[1] * 0.5, hr[2] * 0.9],
        bone,
        [h[0], h[1] + hr[1] * 0.58, h[2] - hr[2] * 0.06],
    );
    ell(
        m,
        [spread * 0.42, size * 1.7, size * 0.8],
        bone,
        [0.0, ey + size * 0.3, ez + size * 0.15],
    );
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([size * 0.7, size * 1.7, size * 0.7], old, 8),
            Place::at([
                side * (spread + size * 1.7),
                ey - size * 1.1,
                ez + size * 1.1,
            ])
            .rot([0.0, 0.0, side * -28.0]),
        );
    }
    // The ribs, open in front, each ending in a point.
    if matches!(
        look.plan,
        Plan::Serpent | Plan::Moth | Plan::Wisp | Plan::Blob | Plan::Golem | Plan::Turtle
    ) {
        return;
    }
    let (b, r) = (f.body, f.body_r);
    let upright = matches!(look.plan, Plan::Biped | Plan::Bird);
    for k in 0..4 {
        let t = (k as f32 - 1.5) / 2.2;
        let w = (1.0 - t * t).max(0.2).sqrt() * 1.07;
        for side in [-1.0f32, 1.0] {
            let path: Vec<V3> = (0..=9)
                .map(|i| {
                    let a = std::f32::consts::PI * (0.08 + 0.74 * i as f32 / 9.0);
                    if upright {
                        // Around a body that stands: from the spine to the breast.
                        [
                            b[0] + side * a.sin() * r[0] * w,
                            b[1] + r[1] * (0.35 - 0.75 * t) - 0.04 * i as f32 / 9.0,
                            b[2] + a.cos() * r[2] * w,
                        ]
                    } else {
                        // Around a body that lies: from the spine to the belly.
                        [
                            b[0] + side * a.sin() * r[0] * w,
                            b[1] + a.cos() * r[1] * w,
                            b[2] + r[2] * t * 1.1,
                        ]
                    }
                })
                .collect();
            m.add(
                &Mesh::tube(
                    &path,
                    |s| 0.034 * (1.0 - s * 0.7),
                    move |s| mix(old, bone, s),
                    6,
                ),
                Place::at([0.0; 3]),
            );
        }
    }
}

/// Tentacles rising from its back, curling at their barbed tips.
fn tentacles(f: &Frame, c: Colors, fire: Rgba, parts: &mut Vec<Part>) {
    let (b, r) = (f.body, f.body_r);
    let skin = mix(c.body, hex(DARK), 0.45);
    let long = if tier() >= 3 { 0.62 } else { 0.46 };
    let base = [b[0], b[1] + r[1] * 0.35, b[2] + r[2] * 0.55];
    for (bunch, name) in [(0usize, "tentacles_3"), (1, "tentacles_4")] {
        let mut t = Mesh::default();
        let each = if tier() >= 3 { 3 } else { 2 };
        for k in 0..each {
            let side = if bunch == 0 { -1.0f32 } else { 1.0 };
            let u = k as f32 / (each - 1) as f32;
            // From flat out to nearly straight up.
            let a = (18.0 + 52.0 * u).to_radians();
            let path: Vec<V3> = (0..=14)
                .map(|i| {
                    let s = i as f32 / 14.0;
                    let curl = a + (s * s) * 2.3 * if k == 1 { -0.8 } else { 1.0 };
                    let reach = long * s * (1.0 - 0.22 * s);
                    [
                        base[0] + side * (r[0] * 0.4 + curl.cos() * reach),
                        base[1] + curl.sin() * reach + 0.12 * s,
                        base[2] + 0.1 * u + 0.08 * (s * 6.0).sin() * s,
                    ]
                })
                .collect();
            t.add(
                &Mesh::tube(
                    &path,
                    |s| 0.05 * (1.0 - s) + 0.01,
                    move |s| mix(skin, fire, s * s * 0.7),
                    7,
                ),
                Place::at([0.0; 3]),
            );
            // Barbs along it, and a sting.
            for i in [6usize, 9, 12] {
                t.add(
                    &Mesh::cone(0.014, 0.05, skin, hex(BONE), 4),
                    Place::at(path[i]).rot([0.0, 0.0, side * -70.0 + 40.0 * i as f32]),
                );
            }
            t.add(
                &Mesh::cone(0.022, 0.08, fire, hex(BONE), 5),
                Place::at(path[14]).rot([-30.0, 0.0, side * -100.0]),
            );
        }
        parts.push(Part::moving(
            name,
            base,
            t,
            Anim::Sway,
            0.45 * bunch as f32,
            1.4,
        ));
    }
}

/// Two scythes, folded over its shoulders like a mantis's.
fn scythes(f: &Frame, c: Colors, parts: &mut Vec<Part>) {
    let (b, r) = (f.body, f.body_r);
    let arm = mix(c.body, hex(DARK), 0.5);
    let big = if tier() >= 3 { 1.25 } else { 1.0 };
    for (side, name) in [(-1.0f32, "scythe_l"), (1.0, "scythe_r")] {
        let root = [
            b[0] + side * r[0] * 0.8,
            b[1] + r[1] * 0.35,
            b[2] - r[2] * 0.1,
        ];
        let elbow = [
            root[0] + side * 0.17 * big,
            root[1] + 0.3 * big,
            root[2] + 0.02,
        ];
        let mut s = Mesh::default();
        limb(&mut s, &[root, elbow], 0.045, 0.034, arm);
        ell(&mut s, [0.05, 0.05, 0.05], arm, elbow);
        // The blade: from the elbow out, forward and down, thin to its point.
        let tip = [
            elbow[0] + side * 0.12 * big,
            elbow[1] - 0.36 * big,
            elbow[2] - 0.42 * big,
        ];
        let path = curve(
            elbow,
            [
                elbow[0] + side * 0.16 * big,
                elbow[1] + 0.12 * big,
                elbow[2] - 0.34 * big,
            ],
            tip,
            12,
        );
        let (steel, edge) = (mix(hex(BONE), c.accent, 0.25), hex("#fffdf2"));
        s.add(
            &Mesh::tube(
                &path,
                move |t| 0.052 * big * (1.0 - t) + 0.004,
                move |t| mix(steel, edge, t),
                6,
            ),
            Place::at([0.0; 3]),
        );
        // Teeth along its edge.
        for i in [3usize, 5, 7] {
            s.add(
                &Mesh::cone(0.014, 0.06, steel, edge, 4),
                Place::at(path[i]).rot([200.0, 0.0, 0.0]),
            );
        }
        parts.push(Part::moving(name, root, s, Anim::Sway, 0.25, side * 0.8));
    }
}

/// Cracks over its body, burning from inside.
fn cracks(f: &Frame, fire: Rgba, m: &mut Mesh) {
    let (o, r) = (f.body, f.body_r);
    let n = if tier() >= 3 { 9 } else { 6 };
    for k in 0..n {
        // A zigzag over the ellipsoid of the body, branching once.
        let a0 = k as f32 / n as f32 * std::f32::consts::TAU + 0.35;
        let on = |a: f32, b: f32| -> V3 {
            [
                o[0] + a.cos() * b.cos() * r[0] * 1.015,
                o[1] + b.sin() * r[1] * 1.015,
                o[2] + a.sin() * b.cos() * r[2] * 1.015,
            ]
        };
        let zig = |i: usize| if i.is_multiple_of(2) { 0.13 } else { -0.13 };
        let path: Vec<V3> = (0..=5)
            .map(|i| on(a0 + zig(i + k), -0.55 + 0.27 * i as f32))
            .collect();
        let thick = 0.011 + 0.003 * f32::from(tier());
        m.add(
            &Mesh::tube(
                &path,
                move |t| thick * (1.1 - (2.0 * t - 1.0).abs()),
                move |_| fire,
                5,
            ),
            Place::at([0.0; 3]),
        );
        let fork = [path[3], on(a0 + 0.36, 0.42), on(a0 + 0.3, 0.7)];
        m.add(
            &Mesh::tube(&fork, move |t| thick * 0.7 * (1.05 - t), move |_| fire, 5),
            Place::at([0.0; 3]),
        );
    }
}
