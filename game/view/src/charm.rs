//! What makes the creatures endearing: big bright eyes, a smile, pink cheeks; and the
//! wonders of the evolved: a glowing koru, a starry coat, a collar of down, long ribbons.

use koru_core::kin::{Look, Plan, mark, wonder};

use super::{Colors, DARK, Frame, curve, deep, ell, light_of, limb, pale, tier};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix};
use crate::model::Part;

/// How a creature looks at us, always the same for a form: its smile and its eyelids.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mood {
    Gentle,
    Merry,
    Curious,
    Brave,
}

impl Mood {
    pub(super) fn of(look: &Look) -> Mood {
        let n = look.form.wrapping_mul(7) ^ (look.form >> 4) ^ look.body ^ (look.plan as u8);
        [Mood::Gentle, Mood::Merry, Mood::Curious, Mood::Brave][usize::from(n % 4)]
    }
}

thread_local! {
    /// The mood of the one being built.
    pub(super) static MOOD: std::cell::Cell<Mood> = const { std::cell::Cell::new(Mood::Gentle) };
}

/// A rounded leaf, its base at the origin, pointing up: a feather, a tuft, a fin, the
/// petal of a mane. Lighter at its tip.
pub(super) fn petal(length: f32, width: f32, color: Rgba) -> Mesh {
    let path: Vec<V3> = (0..=8)
        .map(|i| [0.0, length * i as f32 / 8.0, 0.0])
        .collect();
    let tip = pale(color, 0.3);
    Mesh::default().with(
        &Mesh::tube(
            &path,
            move |t| {
                let swell = (std::f32::consts::PI * t.powf(0.8)).sin().max(0.0);
                width * (0.16 * (1.0 - t) + 0.95 * swell.powf(0.7))
            },
            move |t| mix(color, tip, t * t),
            7,
        ),
        Place::at([0.0; 3]).scale([1.0, 1.0, 0.32]),
    )
}

/// The front (toward −Z) of an ellipsoid, at `x` and `y`.
pub(super) fn front(centre: V3, radii: V3, x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - centre[0]) / radii[0], (y - centre[1]) / radii[1]);
    centre[2] - radii[2] * (1.0 - dx * dx - dy * dy).max(0.04).sqrt()
}

/// A smile on a rounded front at `at`: `w` its half width, `round` the radius of what it
/// is drawn on. Closed, open and laughing, or like a cat's; small fangs once grown.
pub(super) fn smile(m: &mut Mesh, at: V3, w: f32, round: f32) {
    let line = hex("#3a2030");
    let on = |x: f32, dy: f32| -> V3 { [at[0] + x, at[1] + dy, at[2] + x * x / (2.0 * round)] };
    let thick = (w * 0.075).clamp(0.006, 0.013);
    let mood = MOOD.get();
    // From corner to corner, the middle low.
    let arc: Vec<V3> = if mood == Mood::Curious {
        // Two small arcs, like a cat's.
        (0..=16)
            .map(|k| {
                let t = k as f32 / 8.0 - 1.0;
                let half = (t.abs() * 2.0 - 1.0).powi(2);
                on(t * w * 0.72, w * 0.34 * half - w * 0.1)
            })
            .collect()
    } else {
        (0..=12)
            .map(|k| {
                let t = k as f32 / 6.0 - 1.0;
                on(t * w, w * 0.42 * t * t - w * 0.06)
            })
            .collect()
    };
    if mood == Mood::Merry {
        // Laughing: the mouth open under the line, a tongue in it.
        let depth = w * 0.72;
        let mut hole: Vec<V3> = arc.iter().map(|p| [p[0], p[1], p[2] - 0.003]).collect();
        for k in (1..12).rev() {
            let t = k as f32 / 6.0 - 1.0;
            let p = on(t * w, w * 0.36 - (depth + w * 0.36) * (1.0 - t * t).sqrt());
            hole.push([p[0], p[1], p[2] - 0.003]);
        }
        // From its middle, for a shape that bends in on top.
        let heart = on(0.0, -depth * 0.45);
        let heart = [heart[0], heart[1], heart[2] - 0.004];
        for k in 0..hole.len() {
            let next = hole[(k + 1) % hole.len()];
            m.add(
                &Mesh::skin(&[heart, hole[k], next], hex("#6a1f38")),
                Place::at([0.0; 3]),
            );
        }
        ell(
            m,
            [w * 0.42, depth * 0.24, 0.008],
            hex("#ff8fa3"),
            [at[0], at[1] - depth * 0.62, at[2] - 0.006],
        );
    }
    m.add(
        &Mesh::tube(&arc, move |_| thick, move |_| line, 5),
        Place::at([0.0; 3]),
    );
    if tier() >= 2 {
        // Two little fangs: grown, not mean.
        let long = w * if tier() >= 3 { 0.24 } else { 0.2 };
        for side in [-1.0f32, 1.0] {
            let p = on(side * w * 0.5, w * 0.03);
            m.add(
                &Mesh::cone(w * 0.1, long, hex("#fffdf2"), hex("#fffdf2"), 6),
                Place::at([p[0], p[1], p[2] - 0.004]).rot([180.0, 0.0, 0.0]),
            );
        }
    }
}

/// The eyes: big and round, a coloured iris, a wide pupil and two gleams. The eyelids say
/// the rest: none on the young, calm and sure of itself once grown.
pub(super) fn eyes(parts: &mut Vec<Part>, [y, spread, z, size]: [f32; 4], c: Colors, look: &Look) {
    let grown = usize::from(tier().clamp(1, 3) - 1);
    // Bigger or smaller, close or wide apart: its own gaze.
    let own = usize::from(look.number % 5);
    let s = size * [1.75, 1.62, 1.5][grown] * [1.0, 0.8, 1.14, 0.9, 0.7][own];
    let spread = (spread * [1.0, 1.1, 1.0, 0.8, 1.2][own]).max(s * 1.08);
    let iris = iris_of(look);
    let mood = MOOD.get();
    for (side, name, lid) in [(-1.0f32, "eye_l", "lid_l"), (1.0, "eye_r", "lid_r")] {
        let at = [side * spread, y, z + s * 0.16];
        let mut eye = Mesh::default();
        let mut layer = |r: V3, color: Rgba, at: V3, n: u32| {
            eye.add(&Mesh::ellipsoid(r, color, n), Place::at(at));
        };
        let white = hex("#fffdf6");
        let dark = hex("#1a1420");
        layer([s, s * 1.14, s * 0.5], deep(c.body, 0.6), [0.0; 3], 14);
        layer(
            [s * 0.95, s * 1.09, s * 0.5],
            white,
            [0.0, 0.0, -s * 0.05],
            14,
        );
        layer(
            [s * 0.83, s * 0.99, s * 0.46],
            iris,
            [0.0, -s * 0.03, -s * 0.15],
            14,
        );
        layer(
            [s * 0.52, s * 0.34, s * 0.44],
            pale(iris, 0.45),
            [0.0, -s * 0.52, -s * 0.21],
            10,
        );
        layer(
            [s * 0.56, s * 0.7, s * 0.4],
            dark,
            [0.0, s * 0.06, -s * 0.28],
            12,
        );
        // Both gleams on the same side: one light, one gaze.
        layer(
            [s * 0.25, s * 0.28, s * 0.14],
            glow(white),
            [-s * 0.24, s * 0.4, -s * 0.55],
            8,
        );
        layer(
            [s * 0.11, s * 0.12, s * 0.1],
            glow(white),
            [s * 0.2, -s * 0.24, -s * 0.62],
            6,
        );
        // Turned a little outward, along the curve of its head.
        let placed = Mesh::default().with(&eye, Place::at(at).rot([0.0, side * -10.0, 0.0]));
        let phase = if side < 0.0 { 0.0 } else { 0.02 };
        parts.push(Part::moving(name, at, placed, Anim::Blink, phase, 1.0));
        // The eyelid: how far down it comes, and its slope.
        let (drop, slope) = match (grown, mood) {
            (0, _) | (_, Mood::Merry) => continue,
            (_, Mood::Gentle) => (0.1, -6.0),
            (_, Mood::Curious) => (0.1, if side < 0.0 { 6.0 } else { -5.0 }),
            (_, Mood::Brave) => (0.17, 6.0),
        };
        let lidded = Mesh::default().with(
            &Mesh::ellipsoid([s * 1.06, s * 0.38, s * 0.6], c.body, 14),
            Place::at([at[0], y + s * (1.36 - drop), at[2] - s * 0.08]).rot([
                0.0,
                side * -10.0,
                side * slope,
            ]),
        );
        parts.push(Part::fixed(lid, lidded));
    }
}

/// The colour of its iris: warm and deep, its own, and never the one of its coat.
fn iris_of(look: &Look) -> Rgba {
    const IRIS: [&str; 11] = [
        "#3f9b3a", "#b5702a", "#d89a12", "#1f7fd0", "#d8541e", "#5a78c8", "#b04bc0", "#2fa3c4",
        "#c8385a", "#7a5ad8", "#6a4a34",
    ];
    let body = hex(look.colors[0]);
    let far = |c: Rgba| (0..3).map(|k| (c[k] - body[k]).abs()).sum::<f32>();
    let n = usize::from(look.number) * 7;
    let mut choices = (0..IRIS.len()).map(|k| hex(IRIS[(n + k) % IRIS.len()]));
    choices
        .find(|c| far(*c) > 0.55)
        .unwrap_or_else(|| hex(IRIS[n % IRIS.len()]))
}

/// Pink cheeks, under its eyes.
pub(super) fn cheeks(look: &Look, f: &Frame, m: &mut Mesh) {
    if matches!(look.plan, Plan::Crab | Plan::Golem) {
        return;
    }
    let [y, spread, _, size] = f.eyes;
    let (x, y) = ((spread * 1.55).max(size * 2.9), y - size * 2.2);
    let x = x.min(f.head_r[0] * 0.78);
    let z = front(f.head, f.head_r, x, y);
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([size * 0.85, size * 0.5, size * 0.22], hex("#ff9db0"), 10),
            Place::at([side * x, y, z + 0.004]).rot([0.0, side * -34.0, 0.0]),
        );
    }
}

/// The wonders a look shows, on its frame.
pub(super) fn wear(look: &Look, f: &Frame, c: Colors, m: &mut Mesh, parts: &mut Vec<Part>) {
    let light = light_of(look.element);
    if look.shows(wonder::MARKS) {
        face_marks(look, f, light, m);
    }
    if look.shows(wonder::KORU) {
        belly_koru(look, f, light, m);
    }
    if look.shows(wonder::COLLAR) {
        collar(f, c, m);
    }
    if look.shows(wonder::RIBBONS) {
        ribbons(f, c, light, parts);
    }
    if look.shows(wonder::PLUMES) {
        plumes(f, c, light, parts);
    }
    if look.shows(wonder::STARS) {
        stars(f, light, m);
    }
}

/// Three drops of light on each side of its brow.
fn face_marks(look: &Look, f: &Frame, light: Rgba, m: &mut Mesh) {
    // The eyes of a crab are on stalks: its marks go on its shell.
    let (h, r) = if look.plan == Plan::Crab {
        (f.body, f.body_r)
    } else {
        (f.head, f.head_r)
    };
    for side in [-1.0f32, 1.0] {
        for (k, (dx, dy, s)) in [
            (0.2f32, 0.8f32, 1.0f32),
            (0.46, 0.7, 0.8),
            (0.68, 0.52, 0.6),
        ]
        .into_iter()
        .enumerate()
        {
            let (x, y) = (h[0] + side * r[0] * dx, h[1] + r[1] * dy);
            let s = r[0].min(0.26) * 0.13 * s;
            m.add(
                &Mesh::ellipsoid([s, s * 1.5, s * 0.6], light, 8),
                Place::at([x, y, front(h, r, x, y)]).rot([
                    -50.0 + 12.0 * k as f32,
                    0.0,
                    side * (-14.0 - 16.0 * k as f32),
                ]),
            );
        }
    }
}

/// A koru, the fern unrolling, glowing on its belly.
fn belly_koru(look: &Look, f: &Frame, light: Rgba, m: &mut Mesh) {
    let (b, r) = (f.body, f.body_r);
    let size = r[0].min(r[1]) * 0.44;
    let lift = match look.plan {
        Plan::Golem => 1.2,
        _ if look.has(mark::ARMOUR) => 1.16,
        _ => 1.06,
    };
    let shell = [r[0] * lift, r[1] * lift, r[2] * lift];
    let path: Vec<V3> = koru_path(size, 1.7, 30)
        .into_iter()
        // Most of its stem left out: the spiral, and the start of the fern.
        .skip(12)
        .map(|p| {
            let (x, y) = (b[0] + p[0], b[1] + size * 0.45 + p[1]);
            [x, y, front(b, shell, x, y)]
        })
        .collect();
    m.add(
        &Mesh::tube(&path, move |_| size * 0.13, move |_| light, 6),
        Place::at([0.0; 3]),
    );
}

/// A collar of down, around its neck.
fn collar(f: &Frame, c: Colors, m: &mut Mesh) {
    let (h, r) = (f.head, f.head_r);
    let down = pale(c.belly, 0.45);
    let ring = r[0] * 0.82;
    let n = 11;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let puff = r[0] * (0.34 + 0.05 * (k % 2) as f32);
        ell(
            m,
            [puff, puff * 0.86, puff],
            down,
            [
                h[0] + a.cos() * ring,
                h[1] - r[1] * 0.98 + a.sin() * r[1] * 0.12,
                h[2] + r[2] * 0.3 + a.sin() * ring * 0.8,
            ],
        );
    }
}

/// Long ribbons floating from its back, their ends glowing.
fn ribbons(f: &Frame, c: Colors, light: Rgba, parts: &mut Vec<Part>) {
    let (b, r) = (f.body, f.body_r);
    let long = if tier() >= 3 { 0.72 } else { 0.52 };
    let base = [b[0], b[1] + r[1] * 0.55, b[2] + r[2] * 0.5];
    let silk = pale(c.accent, 0.15);
    for (side, name) in [(-1.0f32, "ribbon_l"), (1.0, "ribbon_r")] {
        let mut t = Mesh::default();
        for k in 0..usize::from(tier() - 1).max(1) {
            let u = k as f32;
            let path: Vec<V3> = (0..=16)
                .map(|i| {
                    let s = i as f32 / 16.0;
                    // Out, up, then falling in waves.
                    let wave = 0.085 * (s * 9.0 + u * 1.7).sin() * s.sqrt();
                    [
                        base[0] + side * (r[0] * 0.3 + long * s * (0.7 + 0.14 * u)),
                        base[1] + long * (0.75 - 0.35 * u) * s * (1.0 - 0.75 * s) + wave,
                        base[2] + long * 0.4 * s,
                    ]
                })
                .collect();
            t.add(
                &Mesh::tube(
                    &path,
                    |s| 0.038 * (1.0 - s).powf(0.6) + 0.003,
                    move |s| mix(silk, light, s * s),
                    6,
                ),
                Place::at([0.0; 3]),
            );
        }
        parts.push(Part::moving(
            name,
            base,
            t,
            Anim::Sway,
            0.25 + 0.25 * side,
            1.2,
        ));
    }
}

/// Two long plumes behind its head, an eye of light at their ends.
fn plumes(f: &Frame, c: Colors, light: Rgba, parts: &mut Vec<Part>) {
    let (h, r) = (f.head, f.head_r);
    let big = if tier() >= 3 { 1.2 } else { 1.0 };
    let stem = mix(c.body, c.accent, 0.4);
    for (side, name) in [(-1.0f32, "plume_l"), (1.0, "plume_r")] {
        let root = [
            h[0] + side * r[0] * 0.45,
            h[1] + r[1] * 0.55,
            h[2] + r[2] * 0.5,
        ];
        let tip = [
            root[0] + side * 0.32 * big,
            root[1] + 0.3 * big,
            root[2] + 0.18 * big,
        ];
        let path = curve(
            root,
            [
                root[0] + side * 0.08 * big,
                root[1] + 0.32 * big,
                root[2] + 0.06,
            ],
            tip,
            10,
        );
        let mut p = Mesh::default();
        limb(&mut p, &path, 0.02, 0.011, stem);
        let end = petal(0.25 * big, 0.055 * big, c.accent);
        let lean = side * -68.0;
        p.add(&end, Place::at(path[8]).rot([10.0, 0.0, lean]));
        p.add(
            &Mesh::ellipsoid([0.022 * big, 0.036 * big, 0.024 * big], light, 8),
            Place::at([
                tip[0] + side * 0.085 * big,
                tip[1] + 0.022 * big,
                tip[2] - 0.004,
            ])
            .rot([10.0, 0.0, lean]),
        );
        parts.push(Part::moving(name, root, p, Anim::Sway, 0.25, side * 0.8));
    }
}

/// Stars scattered over its coat.
fn stars(f: &Frame, light: Rgba, m: &mut Mesh) {
    let (o, r) = (f.body, f.body_r);
    let n = if tier() >= 3 { 22 } else { 14 };
    for k in 0..n {
        // Scattered evenly, by the golden angle, over its back and its sides.
        let a = k as f32 * 2.399_963;
        let b = -0.35 + 1.45 * (k as f32 + 0.5) / n as f32;
        let (n_x, n_y, n_z) = (a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
        let s = 0.011 + 0.006 * ((k * 7) % 3) as f32;
        m.add(
            &Mesh::sphere(s, light, 5).faceted(),
            Place::at([
                o[0] + n_x * r[0] * 1.02,
                o[1] + n_y * r[1] * 1.02,
                o[2] + n_z * r[2] * 1.02,
            ]),
        );
    }
}

/// A small dark nose, with a gleam.
pub(super) fn nose(m: &mut Mesh, at: V3, size: f32) {
    ell(m, [size, size * 0.68, size * 0.6], hex(DARK), at);
    ell(
        m,
        [size * 0.3, size * 0.18, size * 0.2],
        glow(hex("#ffffff")),
        [
            at[0] - size * 0.25,
            at[1] + size * 0.32,
            at[2] - size * 0.42,
        ],
    );
}
