//! The built species (`koru_core::kin`): a body of their plan (a blob, a beast on four
//! legs, a fish, a crab…), then what each wears: ears, crest, wings, back, tail, pattern.

use koru_core::data::Element;
use koru_core::kin::{Look, Plan, mark};

use super::{DARK, SEG, eyes, iris_of, leaf};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix, rotate};
use crate::model::Part;

/// Where the head and the body are, for what is worn on them.
struct Frame {
    head: V3,
    head_r: V3,
    body: V3,
    body_r: V3,
    /// Where the tail starts.
    tail: V3,
    /// Height, spread, depth and size of the eyes.
    eyes: [f32; 4],
    /// The radius of its shadow.
    shadow: f32,
}

impl Frame {
    fn top(&self) -> f32 {
        self.head[1] + self.head_r[1]
    }
}

/// The colours of a species.
#[derive(Clone, Copy)]
struct Colors {
    body: Rgba,
    belly: Rgba,
    accent: Rgba,
}

/// Its proportions, each from 0 to 1.
#[derive(Clone, Copy)]
struct Form {
    head: f32,
    legs: f32,
    long: f32,
    snout: f32,
}

thread_local! {
    /// The stage of the form being built: past the first, it is a monster, no more a
    /// baby (teeth, claws, slit eyes).
    static TIER: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

fn tier() -> u8 {
    TIER.get()
}

/// The face under the eyes: cheeks and a smile for the young; for the evolved, a maw
/// full of teeth (when its head has no snout or beak of its own: `smile`).
fn face(m: &mut Mesh, y: f32, spread: f32, z: f32, smile: bool) {
    let tier = tier();
    if tier == 0 {
        return super::face(m, y, spread, z, smile);
    }
    if !smile {
        return;
    }
    // Along the curve of the head.
    let w = spread * 0.95;
    let round = spread / 0.55;
    let at = |x: f32| -> V3 {
        let u = x / w;
        [x, y - 0.012 + 0.03 * u * u, z + x * x / (2.0 * round)]
    };
    let gum = hex("#3a0f1c");
    let path: Vec<V3> = (0..=10)
        .map(|k| at(-w + 2.0 * w * k as f32 / 10.0))
        .collect();
    m.add(
        &Mesh::tube(
            &path,
            |t| 0.012 + 0.016 * (1.0 - (2.0 * t - 1.0).abs()),
            move |_| gum,
            6,
        ),
        Place::at([0.0; 3]),
    );
    let ivory = hex("#fffdf2");
    let n = 6;
    for k in 0..n {
        let x = -w * 0.8 + 1.6 * w * k as f32 / (n - 1) as f32;
        let p = at(x);
        // Fangs at the corners of the last form.
        let long = if tier >= 2 && (k == 0 || k == n - 1) {
            0.055
        } else {
            0.03
        };
        m.add(
            &Mesh::cone(0.012, long, ivory, ivory, 5),
            Place::at([p[0], p[1] + 0.02, p[2] - 0.014]).rot([180.0, 0.0, 0.0]),
        );
        if k + 1 < n {
            let q = at(x + 0.8 * w / (n - 1) as f32);
            m.add(
                &Mesh::cone(0.01, 0.024, ivory, ivory, 5),
                Place::at([q[0], q[1] - 0.026, q[2] - 0.012]),
            );
        }
    }
}

/// Claws at the tip of a foot or a hand at `at`, pointing forward and down (or straight
/// down, for a hand).
fn claws(m: &mut Mesh, at: V3, size: f32, down: bool) {
    let ivory = hex("#fffdf2");
    for k in [-1.0f32, 0.0, 1.0] {
        let angle = if down { 165.0 } else { -105.0 };
        m.add(
            &Mesh::cone(size * 0.3, size, hex("#d9d2c0"), ivory, 5),
            Place::at([at[0] + k * size * 0.75, at[1], at[2]]).rot([angle, 0.0, k * -12.0]),
        );
    }
}

/// The eyes of a monster: slanted, glowing, a slit for a pupil, under a heavy brow.
fn monster_eyes(
    parts: &mut Vec<Part>,
    [y, spread, z, size]: [f32; 4],
    c: Colors,
    element: Element,
) {
    let light = glow(hex(match element {
        Element::Plant => "#d8ff5a",
        Element::Stone => "#ffb347",
        Element::Light => "#fff6a0",
        Element::Water => "#7ff0ff",
        Element::Fire => "#ffd23a",
        Element::Air => "#f2f7ff",
        Element::Fairy => "#ff9be0",
        Element::Ice => "#bff4ff",
    }));
    let s = size * 0.95;
    let brow = mix(c.body, hex(DARK), 0.5);
    for (side, name, brow_name) in [(-1.0f32, "eye_l", "brow_l"), (1.0, "eye_r", "brow_r")] {
        let at = [side * spread, y, z];
        let mut eye = Mesh::default();
        eye.add(
            &Mesh::ellipsoid([s * 1.3, s * 0.82, s * 0.4], hex(DARK), 12),
            Place::at([0.0; 3]),
        );
        eye.add(
            &Mesh::ellipsoid([s * 1.08, s * 0.6, s * 0.4], light, 12),
            Place::at([0.0, 0.0, -s * 0.14]),
        );
        eye.add(
            &Mesh::ellipsoid([s * 0.17, s * 0.56, s * 0.2], hex("#05070c"), 8),
            Place::at([0.0, 0.0, -s * 0.42]),
        );
        let placed = Mesh::default().with(&eye, Place::at(at).rot([0.0, 0.0, side * 16.0]));
        let phase = if side < 0.0 { 0.0 } else { 0.02 };
        parts.push(Part::moving(name, at, placed, Anim::Blink, phase, 1.0));
        let ridge = Mesh::default().with(
            &Mesh::ellipsoid([s * 1.5, s * 0.42, s * 0.6], brow, 10),
            Place::at([at[0], y + s * 0.78, z - s * 0.3]).rot([0.0, 0.0, side * 25.0]),
        );
        parts.push(Part::fixed(brow_name, ridge));
    }
}

fn ell(m: &mut Mesh, radii: V3, color: Rgba, at: V3) {
    m.add(&Mesh::ellipsoid(radii, color, 14), Place::at(at));
}

fn ball(m: &mut Mesh, radius: f32, color: Rgba, at: V3) {
    m.add(&Mesh::sphere(radius, color, 10), Place::at(at));
}

/// A limb from `a` to `b` through `bend` (if any), thinner at its end.
fn limb(m: &mut Mesh, path: &[V3], r0: f32, r1: f32, color: Rgba) {
    m.add(
        &Mesh::tube(path, |t| r0 + (r1 - r0) * t, |_| color, 7),
        Place::at([0.0; 3]),
    );
}

/// A smooth curve through three points.
fn curve(a: V3, b: V3, c: V3, steps: usize) -> Vec<V3> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            [
                u * u * a[0] + 2.0 * u * t * b[0] + t * t * c[0],
                u * u * a[1] + 2.0 * u * t * b[1] + t * t * c[1],
                u * u * a[2] + 2.0 * u * t * b[2] + t * t * c[2],
            ]
        })
        .collect()
}

/// A fin or a feather standing in the plane of the body (thin across), pointing at
/// `angle` degrees from straight up toward the back.
fn fin(length: f32, width: f32, color: Rgba, at: V3, angle: f32) -> Mesh {
    Mesh::default().with(
        &leaf(length, width, color),
        Place::at(at).rot([0.0, 90.0, angle]),
    )
}

/// The model of a built species at a stage: pushes its parts (the body, the eyes, what
/// moves, the shadow).
pub(super) fn kin(look: &Look, stage: u8, parts: &mut Vec<Part>) {
    let c = Colors {
        body: hex(look.colors[0]),
        // The pale bib of the young darkens on the evolved.
        belly: mix(
            hex(look.colors[1]),
            hex(look.colors[0]),
            0.28 * f32::from(stage.min(2)),
        ),
        accent: hex(look.colors[2]),
    };
    let bits = |k: u8| f32::from((look.form >> (k * 2)) & 3) / 3.0;
    let grow = f32::from(stage);
    TIER.set(stage);
    // Grown up: past the baby's proportions, a smaller head, longer legs and body, a
    // longer snout at each stage.
    let form = Form {
        head: bits(0) - 0.45 * grow,
        legs: bits(1) + 0.35 * grow,
        long: bits(2) + 0.2 * grow,
        snout: bits(3) + 0.25 * grow,
    };
    let mut shape = Mesh::default();
    let frame = match look.plan {
        Plan::Blob => blob(look, c, &mut shape),
        Plan::Beast => beast(c, form, &mut shape),
        Plan::Biped => biped(look, c, form, &mut shape),
        Plan::Bird => bird(look, c, form, grow, &mut shape, parts),
        Plan::Fish => fish(look, c, form, grow, &mut shape, parts),
        Plan::Serpent => serpent(look, c, form, &mut shape),
        Plan::Bug => bug(c, form, &mut shape, parts),
        Plan::Crab => crab(c, form, grow, &mut shape, parts),
        Plan::Jelly => jelly(c, form, grow, &mut shape, parts),
        Plan::Golem => golem(c, form, &mut shape),
        Plan::Sprout => sprout(c, grow, &mut shape, parts),
        Plan::Frog => frog(c, form, &mut shape),
        Plan::Wisp => wisp(c, form, &mut shape, parts),
        Plan::Dragon => dragon(c, form, grow, &mut shape, parts),
        Plan::Turtle => turtle(c, form, &mut shape),
        Plan::Moth => moth(look, c, grow, &mut shape, parts),
    };
    let wear = look.plan.wears();
    if stage == 0 && wear.tuft && look.crest == 0 && look.ears != 2 {
        tuft(&frame, c, &mut shape);
    }
    if wear.pattern {
        pattern(look, &frame, c, &mut shape);
    }
    if wear.back {
        back(look, &frame, c, &mut shape);
    }
    if wear.ears {
        ears(look, &frame, c, parts);
    }
    if wear.crest {
        crest(look, &frame, grow, parts);
    }
    if wear.wings {
        wings(look, &frame, c, grow, parts);
    }
    if wear.tail {
        tail(look, &frame, c, grow, parts);
    }
    marks(look, &frame, c, grow, &mut shape, parts);
    let [y, spread, z, size] = frame.eyes;
    parts.insert(
        0,
        Part::moving("body", [0.0; 3], shape, Anim::Breathe, 0.0, 1.0),
    );
    // The young have great round eyes; the evolved, a monster's: slanted, glowing, a
    // slit for a pupil.
    if stage == 0 {
        eyes(parts, y, spread, z, size, false, iris_of(c.body));
    } else {
        monster_eyes(parts, [y, spread, z, size], c, look.element);
    }
    if stage >= 2 {
        aura(look, &frame, c, parts);
    }
    parts.push(Part::fixed(
        "shadow",
        Mesh::default().with(
            &Mesh::disc(frame.shadow, glow(hex("#0d2a22")), 20),
            Place::at([0.0, 0.01, 0.0]),
        ),
    ));
}

/// The first shapes: a body that is also the head (round, egg, rock, floating, puff,
/// low, bird, long).
fn blob(look: &Look, c: Colors, m: &mut Mesh) -> Frame {
    let floating = look.body == 3;
    let lift = if floating { 0.32 } else { 0.0 };
    let (centre, radii, eye_y, eye_z, top) = match look.body {
        1 => (0.48, [0.36, 0.48, 0.34], 0.62, -0.3, 0.94),
        2 => (0.34, [0.48, 0.34, 0.42], 0.42, -0.38, 0.66),
        3 => (0.3, [0.3, 0.3, 0.3], 0.38, -0.27, 0.6),
        4 => (0.46, [0.34, 0.34, 0.34], 0.53, -0.32, 0.8),
        5 => (0.28, [0.46, 0.28, 0.42], 0.4, -0.37, 0.56),
        6 => (0.42, [0.32, 0.32, 0.3], 0.5, -0.28, 0.74),
        7 => (0.44, [0.32, 0.44, 0.28], 0.66, -0.26, 0.88),
        _ => (0.42, [0.4, 0.38, 0.37], 0.47, -0.34, 0.8),
    };
    let core = if look.body == 2 {
        Mesh::ellipsoid(radii, c.body, 9).faceted()
    } else {
        Mesh::ellipsoid(radii, c.body, SEG)
    };
    m.add(&core, Place::at([0.0, lift + centre, 0.0]));
    ell(
        m,
        [radii[0] * 0.62, radii[1] * 0.55, 0.12],
        c.belly,
        [0.0, lift + centre - radii[1] * 0.18, -radii[2] * 0.72],
    );
    match look.body {
        4 => {
            for i in 0..16 {
                let a = i as f32 / 16.0 * std::f32::consts::TAU;
                let up = ((i * 7) % 5) as f32 / 5.0 - 0.3;
                ball(
                    m,
                    0.11,
                    mix(c.body, c.belly, 0.5),
                    [a.cos() * 0.27, centre + up * 0.3, a.sin() * 0.27],
                );
            }
        }
        5 | 7 => {
            ell(
                m,
                [0.14, 0.09, 0.09],
                c.belly,
                [0.0, eye_y - 0.1, eye_z - 0.03],
            );
            ell(
                m,
                [0.045, 0.03, 0.03],
                hex(DARK),
                [0.0, eye_y - 0.07, eye_z - 0.11],
            );
        }
        6 => {
            m.add(
                &Mesh::cone(0.05, 0.13, hex("#ffb347"), hex("#ffd27a"), 8),
                Place::at([0.0, eye_y - 0.08, eye_z - 0.02]).rot([-90.0, 0.0, 0.0]),
            );
        }
        _ => {}
    }
    if !floating {
        for side in [-1.0, 1.0] {
            ell(
                m,
                [0.1, 0.055, 0.12],
                mix(c.body, c.accent, 0.35),
                [side * radii[0] * 0.45, 0.05, -0.08],
            );
        }
    }
    face(
        m,
        lift + eye_y - 0.1,
        radii[0] * 0.55,
        eye_z - 0.01,
        look.body != 5,
    );
    let body = [0.0, lift + centre, 0.0];
    Frame {
        head: [0.0, lift + top - radii[1], 0.0],
        head_r: radii,
        body,
        body_r: radii,
        tail: [0.0, lift + centre - radii[1] * 0.3, radii[2] * 0.9],
        eyes: [lift + eye_y, radii[0] * 0.3, eye_z, 0.055],
        shadow: if floating { 0.24 } else { 0.42 },
    }
}

/// A head with a snout, at `head` (radius `r`), its nose toward −Z. Once evolved: long
/// jaws, open on rows of teeth.
fn snout_head(m: &mut Mesh, c: Colors, head: V3, r: f32, snout: f32) -> [f32; 4] {
    if tier() == 0 {
        m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
        let len = r * 0.42 + 0.08 * snout;
        let tip = [head[0], head[1] - r * 0.3, head[2] - r * 0.7];
        ell(m, [r * 0.5, r * 0.36, len], c.belly, tip);
        ell(
            m,
            [0.04, 0.028, 0.03],
            hex(DARK),
            [tip[0], tip[1] + r * 0.2, tip[2] - len * 0.95],
        );
        face(m, head[1] - r * 0.18, r * 0.62, head[2] - r * 0.78, false);
        return [head[1] + r * 0.18, r * 0.42, head[2] - r * 0.84, 0.046];
    }
    // The skull, a little flat, and its brow.
    m.add(
        &Mesh::ellipsoid([r, r * 0.88, r], c.body, SEG),
        Place::at(head),
    );
    let len = r * 0.62 + 0.1 * snout.clamp(0.0, 1.5);
    let jaw = [head[0], head[1] - r * 0.22, head[2] - r * 0.72];
    // The upper jaw, the mouth and the lower jaw, a little open.
    ell(m, [r * 0.5, r * 0.26, len], c.body, jaw);
    ell(
        m,
        [r * 0.4, r * 0.1, len * 0.9],
        hex("#3a0f1c"),
        [jaw[0], jaw[1] - r * 0.24, jaw[2] + 0.01],
    );
    m.add(
        &Mesh::ellipsoid(
            [r * 0.42, r * 0.14, len * 0.92],
            mix(c.belly, c.body, 0.4),
            12,
        ),
        Place::at([jaw[0], jaw[1] - r * 0.4, jaw[2] + 0.02]).rot([-9.0, 0.0, 0.0]),
    );
    // Nostrils.
    for side in [-1.0f32, 1.0] {
        ell(
            m,
            [0.016, 0.012, 0.016],
            hex(DARK),
            [
                jaw[0] + side * r * 0.2,
                jaw[1] + r * 0.16,
                jaw[2] - len * 0.86,
            ],
        );
    }
    // Teeth: down the sides of the upper jaw, two fangs up from the lower one.
    let ivory = hex("#fffdf2");
    let last = tier() >= 2;
    for side in [-1.0f32, 1.0] {
        for k in 0..4 {
            let t = k as f32 / 3.0;
            // Around the tip of the jaw.
            let (x, z) = (r * 0.44 * (0.45 + 0.55 * t), len * (0.88 - 0.75 * t));
            let long = if k == 1 && last { 0.07 } else { 0.036 };
            m.add(
                &Mesh::cone(0.013, long, ivory, ivory, 5),
                Place::at([jaw[0] + side * x, jaw[1] - r * 0.16, jaw[2] - z])
                    .rot([180.0, 0.0, 0.0]),
            );
        }
        m.add(
            &Mesh::cone(0.012, 0.04, ivory, ivory, 5),
            Place::at([
                jaw[0] + side * r * 0.2,
                jaw[1] - r * 0.36,
                jaw[2] - len * 0.8,
            ]),
        );
    }
    [head[1] + r * 0.2, r * 0.46, head[2] - r * 0.86, 0.044]
}

/// Four legs with paws under a body at height `y`, its legs `z` apart.
fn four_legs(m: &mut Mesh, c: Colors, y: f32, x: f32, z: [f32; 2]) {
    let paw = mix(c.body, c.accent, 0.35);
    for side in [-1.0, 1.0] {
        for zz in z {
            limb(
                m,
                &[[side * x, y, zz], [side * x, 0.06, zz - 0.02]],
                0.065,
                0.055,
                c.body,
            );
            ell(m, [0.07, 0.04, 0.09], paw, [side * x, 0.04, zz - 0.04]);
            if tier() >= 1 {
                claws(m, [side * x, 0.035, zz - 0.11], 0.055, false);
            }
        }
    }
}

/// On four legs: a fox, a cat, a little bear.
fn beast(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    if tier() >= 1 {
        return great_beast(c, f, m);
    }
    let leg = 0.16 + 0.12 * f.legs;
    let br = [0.23, 0.2, 0.3 + 0.1 * f.long];
    let by = leg + br[1] * 0.85;
    let body = [0.0, by, 0.06];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.75, br[1] * 0.5, br[2] * 0.8],
        c.belly,
        [0.0, by - br[1] * 0.45, 0.06],
    );
    four_legs(
        m,
        c,
        by - 0.05,
        0.14,
        [0.06 - br[2] * 0.6, 0.06 + br[2] * 0.6],
    );
    let r = 0.2 + 0.05 * f.head;
    let head = [0.0, by + 0.2, 0.06 - br[2] - r * 0.25];
    let eyes = snout_head(m, c, head, r, f.snout);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, by + 0.05, 0.06 + br[2] * 0.95],
        eyes,
        shadow: 0.46,
    }
}

/// An evolved beast: a deep chest and lean haunches, legs that bend, claws, a spine of
/// spikes, a neck carrying long jaws.
fn great_beast(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let leg = 0.22 + 0.1 * f.legs.clamp(0.0, 1.4);
    let long = f.long.clamp(0.0, 1.4);
    let br = [0.21, 0.2, 0.36 + 0.07 * long];
    let by = leg + 0.19;
    let body = [0.0, by, 0.06];
    let dark = mix(c.body, hex(DARK), 0.28);
    // The chest forward, the haunches behind, the waist between.
    ell(m, [0.2, 0.23, 0.2], c.body, [0.0, by + 0.02, -0.14]);
    ell(m, [0.15, 0.15, 0.2 + 0.05 * long], c.body, [0.0, by, 0.1]);
    ell(
        m,
        [0.18, 0.18, 0.17],
        c.body,
        [0.0, by + 0.01, 0.3 + 0.05 * long],
    );
    ell(
        m,
        [0.13, 0.08, br[2] * 0.85],
        c.belly,
        [0.0, by - 0.13, 0.06],
    );
    let back = 0.3 + 0.05 * long;
    for side in [-1.0f32, 1.0] {
        let x = side * 0.15;
        // A fore leg: the shoulder, then down through the knee to the paw.
        ell(m, [0.085, 0.15, 0.11], dark, [x * 1.05, by - 0.04, -0.16]);
        limb(
            m,
            &curve(
                [x, by - 0.12, -0.16],
                [x, leg * 0.5, -0.1],
                [x, 0.06, -0.17],
                6,
            ),
            0.065,
            0.045,
            c.body,
        );
        ell(m, [0.075, 0.045, 0.1], dark, [x, 0.045, -0.2]);
        claws(m, [x, 0.04, -0.28], 0.06, false);
        // A hind leg: the thigh, then back through the hock.
        ell(m, [0.1, 0.17, 0.15], dark, [x * 1.05, by - 0.06, back]);
        limb(
            m,
            &curve(
                [x, by - 0.16, back],
                [x, leg * 0.55, back + 0.13],
                [x, 0.06, back + 0.02],
                6,
            ),
            0.065,
            0.045,
            c.body,
        );
        ell(m, [0.075, 0.045, 0.1], dark, [x, 0.045, back - 0.02]);
        claws(m, [x, 0.04, back - 0.1], 0.06, false);
    }
    // The neck, up and forward to the head.
    let r = 0.15 + 0.03 * f.head.clamp(0.0, 1.0);
    let head = [0.0, by + 0.3, -0.36 - r * 0.4];
    limb(
        m,
        &[
            [0.0, by + 0.1, -0.22],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.4],
        ],
        0.13,
        0.11,
        c.body,
    );
    let eyes = snout_head(m, c, head, r, f.snout);
    // Spikes down the spine.
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let z = -0.2 + (back + 0.32) * t;
        let y = by + 0.2 - 0.05 * (2.0 * t - 0.6).abs();
        m.add(
            &Mesh::cone(0.035, 0.12 - 0.04 * t, dark, c.accent, 5),
            Place::at([0.0, y, z]).rot([28.0, 0.0, 0.0]),
        );
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, by + 0.05, 0.06 + br[2] * 1.05],
        eyes,
        shadow: 0.5,
    }
}

/// An evolved one standing up: a great lizard on thick legs, leaning forward, clawed
/// arms, plates down its belly and its back, a heavy tail, long jaws.
fn kaiju(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let leg = 0.22 + 0.08 * f.legs.clamp(0.0, 1.4);
    let long = f.long.clamp(0.0, 1.4);
    let br = [0.23, 0.27 + 0.04 * long, 0.21];
    let by = leg + br[1] * 0.92;
    let body = [0.0, by, -0.02];
    let dark = mix(c.body, hex(DARK), 0.28);
    let plate = mix(c.belly, c.body, 0.25);
    // The trunk, leaning forward; plates down its belly.
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-10.0, 0.0, 0.0]),
    );
    for k in 0..5 {
        let dy = br[1] * (0.5 - 0.27 * k as f32);
        let u = (1.0 - (dy / br[1]).powi(2)).max(0.0).sqrt();
        m.add(
            &Mesh::ellipsoid([br[0] * 0.62 * u.max(0.5), 0.05, 0.05], plate, 10),
            Place::at([0.0, by + dy, body[2] - br[2] * u * 0.95 - dy * 0.17]),
        );
    }
    for side in [-1.0f32, 1.0] {
        let x = side * 0.16;
        // A leg: a thick thigh, the shin, a foot with three claws.
        m.add(
            &Mesh::ellipsoid([0.11, 0.18, 0.15], dark, 12),
            Place::at([x * 1.08, leg * 0.85 + 0.04, 0.03]).rot([-18.0, 0.0, 0.0]),
        );
        limb(
            m,
            &curve(
                [x, leg * 0.7, -0.03],
                [x, leg * 0.4, 0.07],
                [x, 0.07, 0.0],
                6,
            ),
            0.075,
            0.05,
            c.body,
        );
        ell(m, [0.085, 0.05, 0.14], dark, [x, 0.05, -0.07]);
        claws(m, [x, 0.045, -0.19], 0.07, false);
        // An arm: the shoulder, the elbow, a hand of claws.
        let shoulder = [side * (br[0] + 0.02), by + br[1] * 0.45, -0.06];
        ball(m, 0.1, dark, shoulder);
        let hand = [side * (br[0] + 0.03), by - 0.02, -0.27];
        limb(
            m,
            &curve(shoulder, [side * (br[0] + 0.12), by + 0.02, -0.06], hand, 6),
            0.065,
            0.045,
            c.body,
        );
        ball(m, 0.055, dark, hand);
        claws(m, [hand[0], hand[1] - 0.03, hand[2] - 0.03], 0.065, true);
    }
    // The neck and the head, carried forward.
    let r = 0.16 + 0.03 * f.head.clamp(0.0, 1.0);
    let head = [0.0, by + br[1] + r * 0.62, -0.14];
    limb(
        m,
        &[
            [0.0, by + br[1] * 0.6, -0.06],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.3],
        ],
        0.14,
        0.12,
        c.body,
    );
    let eyes = snout_head(m, c, head, r, f.snout);
    // The heavy tail, down to the ground behind it.
    let root = [0.0, by - br[1] * 0.55, br[2] * 0.7];
    let tip = [0.06, 0.1, br[2] + 0.62];
    let path = curve(root, [0.0, by - br[1] * 0.9, br[2] + 0.3], tip, 10);
    m.add(
        &Mesh::tube(&path, |t| 0.12 * (1.0 - t) + 0.025, |_| c.body, 8),
        Place::at([0.0; 3]),
    );
    // Plates down its back and its tail.
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let (at, lean) = if t < 0.5 {
            let dy = br[1] * (0.75 - 2.6 * t);
            let u = (1.0 - (dy / br[1]).powi(2)).max(0.0).sqrt();
            ([0.0, by + dy, body[2] + br[2] * u * 0.92 + dy * 0.17], 55.0)
        } else {
            let p = path[((t - 0.5) * 2.0 * 8.0) as usize + 1];
            ([p[0], p[1] + 0.08 * (1.0 - t) + 0.02, p[2]], 20.0)
        };
        m.add(
            &Mesh::cone(0.04, 0.13 - 0.07 * t, dark, c.accent, 5),
            Place::at(at).rot([lean, 0.0, 0.0]),
        );
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: tip,
        eyes,
        shadow: 0.5,
    }
}

/// Standing on two legs, with little arms.
fn biped(look: &Look, c: Colors, f: Form, m: &mut Mesh) -> Frame {
    if tier() >= 1 {
        return kaiju(c, f, m);
    }
    let leg = 0.12 + 0.1 * f.legs;
    let br = [0.22, 0.24 + 0.05 * f.long, 0.2];
    let by = leg + br[1];
    let body = [0.0, by, 0.0];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.7, br[1] * 0.7, 0.1],
        c.belly,
        [0.0, by - br[1] * 0.1, -br[2] * 0.62],
    );
    for side in [-1.0, 1.0] {
        ell(
            m,
            [0.085, leg * 0.6 + 0.03, 0.085],
            c.body,
            [side * 0.11, leg * 0.55, 0.0],
        );
        ell(
            m,
            [0.08, 0.045, 0.12],
            mix(c.body, c.accent, 0.35),
            [side * 0.11, 0.045, -0.04],
        );
        m.add(
            &Mesh::ellipsoid([0.05, 0.12, 0.05], c.body, 10),
            Place::at([side * (br[0] + 0.02), by + 0.02, -0.04]).rot([0.0, 0.0, side * 25.0]),
        );
    }
    let r = 0.22 + 0.06 * f.head;
    let head = [0.0, by + br[1] + r * 0.7, -0.02];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    face(m, head[1] - r * 0.3, r * 0.55, head[2] - r * 0.88, true);
    // A little dinosaur's tail, when it has none of its own.
    if look.tail == 0 && f.snout > 0.5 {
        m.add(
            &Mesh::cone(0.12, 0.34, c.body, c.accent, 10),
            Place::at([0.0, by - br[1] * 0.5, br[2] * 0.7]).rot([110.0, 0.0, 0.0]),
        );
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, by - br[1] * 0.4, br[2] * 0.9],
        eyes: [head[1] + r * 0.05, r * 0.4, head[2] - r * 0.86, 0.052],
        shadow: 0.36,
    }
}

/// An evolved bird, of prey: strong legs and talons, a hooked beak, a crest swept back,
/// great wings open, a long fan of a tail.
fn raptor(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let horn = hex("#3b3440");
    let dark = mix(c.body, hex(DARK), 0.28);
    let leg = 0.2 + 0.08 * f.legs.clamp(0.0, 1.4);
    let br = [0.2, 0.27, 0.23 + 0.04 * f.long.clamp(0.0, 1.4)];
    let body = [0.0, leg + br[1] * 0.9, 0.04];
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-22.0, 0.0, 0.0]),
    );
    // Feathers down its breast.
    for k in 0..4 {
        let dy = br[1] * (0.45 - 0.3 * k as f32);
        m.add(
            &Mesh::ellipsoid([br[0] * (0.7 - 0.06 * k as f32), 0.07, 0.05], c.belly, 10),
            Place::at([0.0, body[1] + dy, body[2] - br[2] * 0.82 - dy * 0.38]),
        );
    }
    for side in [-1.0f32, 1.0] {
        let x = side * 0.11;
        // Feathered thighs, scaled legs, talons.
        ell(m, [0.09, 0.15, 0.11], dark, [x, leg + 0.04, 0.08]);
        limb(
            m,
            &[[x, leg - 0.04, 0.08], [x, 0.05, 0.02]],
            0.035,
            0.03,
            horn,
        );
        claws(m, [x, 0.05, -0.02], 0.085, false);
        m.add(
            &Mesh::cone(0.022, 0.07, horn, hex("#fffdf2"), 5),
            Place::at([x, 0.05, 0.05]).rot([105.0, 0.0, 0.0]),
        );
    }
    // The neck and a small fierce head.
    let r = 0.13 + 0.02 * f.head.clamp(0.0, 1.0);
    let head = [0.0, body[1] + br[1] + r * 0.75, -0.14];
    limb(
        m,
        &[
            [0.0, body[1] + br[1] * 0.6, -0.06],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.2],
        ],
        0.11,
        0.09,
        c.body,
    );
    m.add(
        &Mesh::ellipsoid([r, r * 0.9, r * 1.05], c.body, SEG),
        Place::at(head),
    );
    // A hooked beak: the upper part forward, its tip turned down; a shorter lower one.
    let root = [0.0, head[1] - r * 0.12, head[2] - r * 0.8];
    let reach = 0.13 + 0.05 * f.snout.clamp(0.0, 1.5);
    m.add(
        &Mesh::cone(r * 0.42, reach, hex("#ffb347"), horn, 8),
        Place::at(root).rot([-98.0, 0.0, 0.0]),
    );
    m.add(
        &Mesh::cone(0.022, 0.06, horn, horn, 6),
        Place::at([0.0, root[1] - 0.015, root[2] - reach * 0.93]).rot([178.0, 0.0, 0.0]),
    );
    m.add(
        &Mesh::cone(r * 0.3, reach * 0.6, hex("#e89a30"), horn, 8),
        Place::at([0.0, root[1] - r * 0.22, root[2] + 0.01]).rot([-80.0, 0.0, 0.0]),
    );
    // A crest of feathers swept back.
    for (k, tilt) in [(-1.0f32, -18.0f32), (0.0, 0.0), (1.0, 18.0)] {
        m.add(
            &leaf(
                0.2 + 0.04 * grow,
                0.045,
                if k == 0.0 { c.accent } else { dark },
            ),
            Place::at([k * 0.035, head[1] + r * 0.6, head[2] + r * 0.2]).rot([55.0, 0.0, tilt]),
        );
    }
    // A long fan of a tail.
    for k in -2..=2 {
        let k = k as f32;
        m.add(
            &leaf(
                0.36 + 0.05 * grow - 0.03 * k.abs(),
                0.06,
                if k == 0.0 { c.accent } else { dark },
            ),
            Place::at([k * 0.03, body[1] - br[1] * 0.45, body[2] + br[2] * 0.75]).rot([
                72.0,
                0.0,
                k * 13.0,
            ]),
        );
    }
    // Great wings, open.
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.75, body[1] + br[1] * 0.45, body[2] + 0.06];
        let wing = feather_wing(side, base, 0.55 + 0.1 * grow, c.body, c.accent);
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.7));
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, body[1] - br[1] * 0.4, body[2] + br[2] * 0.9],
        eyes: [head[1] + r * 0.2, r * 0.55, head[2] - r * 0.78, 0.04],
        shadow: 0.44,
    }
}

/// A bird: a beak, thin legs, wings and a fan of feathers.
fn bird(look: &Look, c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    if tier() >= 1 {
        return raptor(c, f, grow, m, parts);
    }
    let orange = hex("#ffb347");
    let leg = 0.14 + 0.1 * f.legs;
    for side in [-1.0, 1.0] {
        limb(
            m,
            &[[side * 0.08, leg + 0.12, 0.02], [side * 0.08, 0.03, 0.0]],
            0.022,
            0.018,
            orange,
        );
        for toe in [-25.0f32, 0.0, 25.0] {
            m.add(
                &Mesh::cone(0.02, 0.09, orange, orange, 6),
                Place::at([side * 0.08, 0.02, 0.0]).rot([-90.0, toe, 0.0]),
            );
        }
    }
    let br = [0.24, 0.22, 0.27 + 0.05 * f.long];
    let body = [0.0, leg + br[1] + 0.06, 0.04];
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-10.0, 0.0, 0.0]),
    );
    ell(
        m,
        [br[0] * 0.7, br[1] * 0.75, 0.12],
        c.belly,
        [0.0, body[1] - 0.03, body[2] - br[2] * 0.62],
    );
    let r = 0.17 + 0.04 * f.head;
    let head = [0.0, body[1] + br[1] + r * 0.55, -0.1];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    m.add(
        &Mesh::cone(0.05, 0.11 + 0.07 * f.snout, orange, hex("#ffd27a"), 8),
        Place::at([0.0, head[1] - r * 0.15, head[2] - r * 0.85]).rot([-90.0, 0.0, 0.0]),
    );
    face(m, head[1] - r * 0.2, r * 0.62, head[2] - r * 0.75, false);
    // A fan of feathers behind.
    for (k, tilt) in [(-1.0f32, -22.0f32), (0.0, 0.0), (1.0, 22.0)] {
        m.add(
            &leaf(
                0.26 + 0.04 * grow,
                0.07,
                if k == 0.0 { c.accent } else { c.body },
            ),
            Place::at([k * 0.04, body[1] - 0.02, body[2] + br[2] * 0.8]).rot([70.0, 0.0, tilt]),
        );
    }
    // Wings: folded at its sides, or wide open for the big ones.
    let spread = look.wings == 2;
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.85, body[1] + 0.06, body[2]];
        let wing = if spread {
            Mesh::default().with(
                &Mesh::ellipsoid([0.3 + 0.04 * grow, 0.03, 0.16], c.accent, 12),
                Place::at([side * (br[0] + 0.26), body[1] + 0.1, body[2] + 0.04]).rot([
                    0.0,
                    0.0,
                    side * 15.0,
                ]),
            )
        } else {
            Mesh::default().with(
                &Mesh::ellipsoid([0.06, 0.15, 0.24], c.accent, 12),
                Place::at([side * (br[0] + 0.02), body[1] + 0.01, body[2] + 0.04]).rot([
                    -15.0,
                    0.0,
                    side * -10.0,
                ]),
            )
        };
        parts.push(Part::moving(
            name,
            base,
            wing,
            Anim::Flap,
            0.0,
            side * if spread { 0.8 } else { 0.35 },
        ));
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, body[1], body[2] + br[2]],
        eyes: [head[1] + r * 0.12, r * 0.48, head[2] - r * 0.8, 0.045],
        shadow: 0.34,
    }
}

/// A fish swimming in the air: fins, a tail that beats, a round mouth.
fn fish(look: &Look, c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.56;
    let br = [0.17, 0.25, 0.38 + 0.08 * f.long];
    let body = [0.0, y, 0.0];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.8, br[1] * 0.55, br[2] * 0.8],
        c.belly,
        [0.0, y - br[1] * 0.45, -0.02],
    );
    // The round mouth.
    ell(
        m,
        [0.05, 0.04, 0.03],
        mix(c.accent, hex(DARK), 0.4),
        [0.0, y - 0.07, -br[2] * 0.97],
    );
    // Stripes go round it.
    if look.pattern == 2 {
        for k in [-0.35f32, 0.05, 0.45] {
            let w = (1.0 - k * k).sqrt();
            ell(
                m,
                [br[0] * w * 1.04, br[1] * w * 1.04, 0.035],
                c.accent,
                [0.0, y, k * br[2]],
            );
        }
    }
    // Fins: on the back, at the sides, and the tail.
    m.add(
        &fin(
            0.24 + 0.04 * grow,
            0.1,
            c.accent,
            [0.0, y + br[1] * 0.85, 0.02],
            35.0,
        ),
        Place::at([0.0; 3]),
    );
    m.add(
        &fin(0.14, 0.07, c.accent, [0.0, y - br[1] * 0.85, 0.08], 145.0),
        Place::at([0.0; 3]),
    );
    for (side, name) in [(-1.0f32, "fin_l"), (1.0, "fin_r")] {
        let base = [side * br[0] * 0.9, y - 0.06, -0.06];
        let mesh = Mesh::default().with(
            &leaf(0.16, 0.07, c.accent),
            Place::at(base).rot([20.0, 0.0, side * -70.0]),
        );
        parts.push(Part::moving(name, base, mesh, Anim::Sway, 0.0, side * 2.0));
    }
    let tail = [0.0, y, br[2] * 0.92];
    let mut fan = Mesh::default();
    for angle in [50.0f32, 130.0] {
        fan.add(
            &fin(0.38 + 0.05 * grow, 0.17, c.accent, tail, angle),
            Place::at([0.0; 3]),
        );
    }
    parts.push(Part::moving("tail", tail, fan, Anim::Wag, 0.0, 1.4));
    Frame {
        head: [0.0, y, -br[2] * 0.5],
        head_r: [br[0], br[1], br[2] * 0.5],
        body,
        body_r: br,
        tail,
        eyes: [y + 0.05, 0.1, -br[2] * 0.78, 0.05],
        shadow: 0.26,
    }
}

/// A snake coiled on the ground, its head raised.
fn serpent(look: &Look, c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let tau = std::f32::consts::TAU;
    let turns = 1.75;
    let offset = std::f32::consts::PI - turns * tau;
    let mut path: Vec<V3> = (0..=40)
        .map(|i| {
            let s = i as f32 / 40.0;
            let a = s * turns * tau + offset;
            let r = 0.34 - 0.12 * s;
            [r * a.sin(), 0.09 + 0.1 * s, r * a.cos()]
        })
        .collect();
    let r = 0.14 + 0.04 * f.head;
    let head = [0.0, 0.6 + 0.1 * f.long, -0.14];
    let end = *path.last().expect("a coil");
    path.extend(
        curve(end, [0.0, end[1] + 0.25, end[2] - 0.08], head, 10)
            .into_iter()
            .skip(1),
    );
    let n = path.len() as f32;
    let band = look.pattern;
    let (body_c, accent, belly) = (c.body, c.accent, c.belly);
    m.add(
        &Mesh::tube(
            &path,
            |t| (0.02 + t * 0.9).min(0.1) - (t - 0.85).max(0.0) * 0.15,
            move |t| match band {
                2 if (t * n / 3.0).fract() < 0.34 => accent,
                1 if (t * n / 5.0).fract() < 0.2 => belly,
                _ => body_c,
            },
            10,
        ),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::ellipsoid([r, r * 0.8, r * 1.15], c.body, SEG),
        Place::at(head),
    );
    ell(
        m,
        [r * 0.7, r * 0.35, r * 0.8],
        c.belly,
        [0.0, head[1] - r * 0.45, head[2] - r * 0.25],
    );
    // A forked tongue.
    for side in [-1.0f32, 1.0] {
        limb(
            m,
            &[
                [0.0, head[1] - r * 0.4, head[2] - r * 1.05],
                [side * 0.025, head[1] - r * 0.45, head[2] - r * 1.4],
            ],
            0.01,
            0.006,
            hex("#ff5a7a"),
        );
    }
    face(m, head[1] - r * 0.15, r * 0.65, head[2] - r * 0.85, false);
    Frame {
        head,
        head_r: [r, r * 0.8, r * 1.15],
        body: [0.0, 0.15, 0.0],
        body_r: [0.3, 0.12, 0.3],
        tail: [0.0, 0.1, 0.3],
        eyes: [head[1] + r * 0.25, r * 0.45, head[2] - r * 0.9, 0.044],
        shadow: 0.42,
    }
}

/// Six legs, a shell, two antennae.
fn bug(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let lift = 0.04 + 0.08 * f.legs;
    let abdomen = [0.0, 0.3 + lift, 0.2];
    let ar = [0.25, 0.2, 0.28 + 0.06 * f.long];
    m.add(&Mesh::ellipsoid(ar, c.body, SEG), Place::at(abdomen));
    // The two halves of the shell, shining, with a line between them.
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([ar[0] * 0.55, ar[1] * 0.7, ar[2] * 0.98], c.accent, 16),
            Place::at([side * ar[0] * 0.48, abdomen[1] + ar[1] * 0.35, abdomen[2]]).rot([
                0.0,
                0.0,
                side * -12.0,
            ]),
        );
    }
    let thorax = [0.0, 0.32 + lift, -0.08];
    ell(m, [0.15, 0.13, 0.13], mix(c.body, hex(DARK), 0.2), thorax);
    let r = 0.16 + 0.04 * f.head;
    let head = [0.0, 0.38 + lift, -0.22 - r * 0.6];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    face(m, head[1] - r * 0.3, r * 0.6, head[2] - r * 0.8, true);
    let legs = mix(c.body, hex(DARK), 0.5);
    for side in [-1.0f32, 1.0] {
        for (k, z) in [-0.12f32, 0.02, 0.18].into_iter().enumerate() {
            let spread = 0.04 * (k as f32 - 1.0);
            limb(
                m,
                &[
                    [side * 0.12, thorax[1] - 0.02, z],
                    [side * 0.3, thorax[1] + 0.12, z + spread],
                    [side * 0.46, 0.02, z + spread * 3.0],
                ],
                0.026,
                0.018,
                legs,
            );
        }
    }
    // Antennae.
    let crown = [0.0, head[1] + r * 0.8, head[2] - r * 0.2];
    let mut m2 = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let path = curve(
            [side * 0.05, crown[1], crown[2]],
            [side * 0.1, crown[1] + 0.2, crown[2] - 0.05],
            [side * 0.2, crown[1] + 0.26, crown[2] - 0.14],
            8,
        );
        m2.add(
            &Mesh::tube(&path, |_| 0.012, |_| legs, 5),
            Place::at([0.0; 3]),
        );
        ball(&mut m2, 0.035, glow(c.accent), path[8]);
    }
    parts.push(Part::moving("antennae", crown, m2, Anim::Sway, 0.3, 1.5));
    Frame {
        head,
        head_r: [r; 3],
        body: abdomen,
        body_r: ar,
        tail: [0.0, abdomen[1], abdomen[2] + ar[2]],
        eyes: [head[1] + r * 0.1, r * 0.45, head[2] - r * 0.86, 0.046],
        shadow: 0.44,
    }
}

/// A wide shell, legs at its sides, two big claws and eyes on stalks.
fn crab(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.3 + 0.06 * f.legs;
    let br = [0.38 + 0.04 * f.long, 0.17, 0.27];
    let body = [0.0, y, 0.04];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.8, 0.08, br[2] * 0.85],
        c.belly,
        [0.0, y - br[1] * 0.6, 0.04],
    );
    let legs = mix(c.body, c.accent, 0.4);
    for side in [-1.0f32, 1.0] {
        for z in [-0.04f32, 0.08, 0.2] {
            limb(
                m,
                &[
                    [side * br[0] * 0.8, y - 0.02, z],
                    [side * (br[0] + 0.16), y + 0.12, z + 0.03],
                    [side * (br[0] + 0.3), 0.02, z + 0.1],
                ],
                0.038,
                0.022,
                legs,
            );
        }
        // The eye stalks.
        limb(
            m,
            &[
                [side * 0.09, y + br[1] * 0.6, -0.14],
                [side * 0.11, y + 0.3, -0.18],
            ],
            0.025,
            0.022,
            c.body,
        );
    }
    face(m, y - 0.02, 0.16, -br[2] + 0.02, true);
    // The claws, which snap.
    let big = 1.0 + 0.15 * grow + 0.2 * f.head;
    for (side, name) in [(-1.0f32, "claw_l"), (1.0, "claw_r")] {
        let shoulder = [side * br[0] * 0.7, y, -0.12];
        let hand = [side * (br[0] * 0.85), y + 0.08, -0.4];
        let mut claw = Mesh::default();
        limb(&mut claw, &[shoulder, hand], 0.04, 0.035, legs);
        claw.add(
            &Mesh::ellipsoid([0.1 * big, 0.08 * big, 0.12 * big], c.accent, 12),
            Place::at(hand),
        );
        claw.add(
            &Mesh::cone(
                0.045 * big,
                0.14 * big,
                c.accent,
                mix(c.accent, c.belly, 0.4),
                8,
            ),
            Place::at([hand[0], hand[1] + 0.04 * big, hand[2] - 0.08 * big]).rot([-70.0, 0.0, 0.0]),
        );
        claw.add(
            &Mesh::cone(
                0.035 * big,
                0.11 * big,
                c.accent,
                mix(c.accent, c.belly, 0.4),
                8,
            ),
            Place::at([hand[0], hand[1] - 0.03 * big, hand[2] - 0.08 * big])
                .rot([-110.0, 0.0, 0.0]),
        );
        parts.push(Part::moving(
            name,
            shoulder,
            claw,
            Anim::Wag,
            0.5,
            side * 0.6,
        ));
    }
    Frame {
        head: [0.0, y + 0.12, -0.1],
        head_r: [0.2, 0.12, 0.15],
        body,
        body_r: br,
        tail: [0.0, y, br[2]],
        eyes: [y + 0.33, 0.11, -0.2, 0.048],
        shadow: 0.62,
    }
}

/// A dome that drifts, its tentacles waving below.
fn jelly(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.7;
    let dr = [
        0.3 + 0.04 * f.head,
        0.26 + 0.04 * f.long,
        0.3 + 0.04 * f.head,
    ];
    m.add(&Mesh::ellipsoid(dr, c.body, SEG), Place::at([0.0, y, 0.0]));
    // A glowing heart seen through, and the frilled rim.
    ball(
        m,
        0.09,
        glow(mix(c.accent, hex("#ffffff"), 0.3)),
        [0.0, y + 0.12, 0.06],
    );
    let rim = y - dr[1] * 0.75;
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        ball(
            m,
            0.065,
            mix(c.body, c.belly, 0.5),
            [a.cos() * dr[0] * 0.88, rim, a.sin() * dr[2] * 0.88],
        );
    }
    face(m, y - 0.08, 0.16, -dr[2] * 0.92, true);
    // The tentacles, in two bunches that wave out of step.
    for (k, name) in [(0usize, "tentacles"), (1, "tentacles_2")] {
        let mut t = Mesh::default();
        for i in 0..4 {
            let a = (i * 2 + k) as f32 / 8.0 * std::f32::consts::TAU + 0.3;
            let (x, z) = (a.cos() * 0.17, a.sin() * 0.17);
            let path: Vec<V3> = (0..=10)
                .map(|j| {
                    let s = j as f32 / 10.0;
                    let wave = (s * 7.0 + a).sin() * 0.05 * s;
                    [
                        x * (1.0 + s * 0.4) + wave,
                        rim - s * (0.48 + 0.06 * grow),
                        z + wave,
                    ]
                })
                .collect();
            let tip = glow(c.accent);
            let base = c.belly;
            t.add(
                &Mesh::tube(
                    &path,
                    |s| 0.035 * (1.0 - s * 0.7),
                    move |s| mix(base, tip, s),
                    6,
                ),
                Place::at([0.0; 3]),
            );
        }
        parts.push(Part::moving(
            name,
            [0.0, rim, 0.0],
            t,
            Anim::Sway,
            k as f32 * 0.5,
            2.0,
        ));
    }
    Frame {
        head: [0.0, y, 0.0],
        head_r: dr,
        body: [0.0, y, 0.0],
        body_r: dr,
        tail: [0.0, rim, 0.2],
        eyes: [y + 0.04, 0.11, -dr[2] * 0.9, 0.05],
        shadow: 0.26,
    }
}

/// Heavy stone: big arms, small head, glowing crystals on the shoulders.
fn golem(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let rock = |r: V3, col: Rgba| Mesh::ellipsoid(r, col, 7).faceted();
    let br = [0.34, 0.3 + 0.04 * f.long, 0.26];
    let body = [0.0, 0.5, 0.0];
    m.add(&rock(br, c.body), Place::at(body));
    m.add(
        &rock([br[0] * 0.65, br[1] * 0.55, 0.1], c.belly),
        Place::at([0.0, 0.46, -br[2] * 0.7]),
    );
    let r = 0.16 + 0.04 * f.head;
    let head = [0.0, body[1] + br[1] + r * 0.6, -0.05];
    m.add(&rock([r, r * 0.9, r * 0.9], c.body), Place::at(head));
    let fist = mix(c.body, c.accent, 0.3);
    for side in [-1.0f32, 1.0] {
        m.add(
            &rock([0.1, 0.2, 0.1], c.body),
            Place::at([side * (br[0] + 0.08), 0.48, -0.02]).rot([0.0, 0.0, side * 10.0]),
        );
        m.add(
            &rock([0.13, 0.12, 0.13], fist),
            Place::at([side * (br[0] + 0.12), 0.2, -0.06]),
        );
        m.add(
            &rock([0.11, 0.12, 0.11], c.body),
            Place::at([side * 0.16, 0.12, 0.0]),
        );
        for (k, tilt) in [(0.0f32, 0.0f32), (1.0, 25.0)] {
            m.add(
                &Mesh::cone(
                    0.05,
                    0.16 - 0.04 * k,
                    glow(c.accent),
                    glow(hex("#ffffff")),
                    6,
                )
                .faceted(),
                Place::at([
                    side * (0.2 + 0.06 * k),
                    body[1] + br[1] * 0.75,
                    0.06 + 0.05 * k,
                ])
                .rot([0.0, 0.0, side * -(20.0 + tilt)]),
            );
        }
    }
    face(m, head[1] - r * 0.4, r * 0.55, head[2] - r * 0.85, true);
    Frame {
        head,
        head_r: [r, r * 0.9, r * 0.9],
        body,
        body_r: br,
        tail: [0.0, 0.4, br[2]],
        eyes: [head[1] + 0.0, r * 0.4, head[2] - r * 0.86, 0.04],
        shadow: 0.5,
    }
}

/// A bulb on little roots, a bunch of leaves on top (a flower once grown).
fn sprout(c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.36;
    let br = [0.3, 0.27, 0.29];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at([0.0, y, 0.0]));
    ell(m, [0.18, 0.15, 0.1], c.belly, [0.0, y - 0.07, -0.22]);
    let root = mix(c.body, hex("#6b4a2a"), 0.55);
    for k in 0..3 {
        let a = (k as f32 / 3.0 + 0.08) * std::f32::consts::TAU;
        let (x, z) = (a.sin() * 0.16, a.cos() * 0.16);
        limb(
            m,
            &curve(
                [x, y - 0.18, z],
                [x * 1.6, 0.02, z * 1.6],
                [x * 2.2, 0.06, z * 2.2],
                6,
            ),
            0.045,
            0.015,
            root,
        );
    }
    face(m, y - 0.06, 0.17, -0.27, true);
    let crown = [0.0, y + br[1] - 0.02, 0.0];
    let mut top = Mesh::default();
    let n = 3 + grow as usize;
    for k in 0..n {
        let turn = k as f32 / n as f32 * 360.0;
        top.add(
            &leaf(0.3 + 0.03 * grow, 0.1, c.accent),
            Place::at(crown).rot([-40.0, turn, 0.0]),
        );
    }
    if grow >= 1.0 {
        let bloom = [0.0, crown[1] + 0.12, 0.0];
        ball(&mut top, 0.06, glow(hex("#ffd27a")), bloom);
        if grow >= 2.0 {
            for k in 0..5 {
                let a = k as f32 / 5.0 * std::f32::consts::TAU;
                top.add(
                    &Mesh::ellipsoid([0.06, 0.02, 0.1], c.belly, 8),
                    Place::at([bloom[0] + a.sin() * 0.1, bloom[1], bloom[2] + a.cos() * 0.1])
                        .rot([0.0, a.to_degrees(), 0.0]),
                );
            }
        }
    }
    parts.push(Part::moving("leaves", crown, top, Anim::Sway, 0.2, 1.4));
    Frame {
        head: [0.0, y, 0.0],
        head_r: br,
        body: [0.0, y, 0.0],
        body_r: br,
        tail: [0.0, y, br[2]],
        eyes: [y + 0.06, 0.11, -0.26, 0.05],
        shadow: 0.36,
    }
}

/// Wide and squat, eyes on top, big back legs.
fn frog(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let br = [0.34, 0.2, 0.3];
    let body = [0.0, 0.24, 0.05];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    let head = [0.0, 0.34, -0.13];
    m.add(
        &Mesh::ellipsoid([0.3, 0.17 + 0.03 * f.head, 0.21], c.body, SEG),
        Place::at(head),
    );
    ell(m, [0.24, 0.1, 0.18], c.belly, [0.0, 0.23, -0.15]);
    // The eyes stand on two bumps.
    for side in [-1.0f32, 1.0] {
        ball(m, 0.1, c.body, [side * 0.15, 0.48, -0.17]);
    }
    // A wide smile.
    let arc: Vec<V3> = (0..=12)
        .map(|i| {
            let a = std::f32::consts::PI * (0.1 + 0.8 * i as f32 / 12.0);
            [a.cos() * 0.17, 0.3 - a.sin() * 0.04, -0.33 + a.sin() * 0.04]
        })
        .collect();
    m.add(
        &Mesh::tube(&arc, |_| 0.009, |_| hex(DARK), 5),
        Place::at([0.0; 3]),
    );
    face(m, 0.31, 0.22, -0.28, false);
    let leg = mix(c.body, c.accent, 0.25);
    for side in [-1.0f32, 1.0] {
        ell(
            m,
            [0.1, 0.09, 0.17 + 0.04 * f.legs],
            leg,
            [side * 0.29, 0.13, 0.17],
        );
        ell(m, [0.1, 0.03, 0.13], leg, [side * 0.31, 0.03, 0.0]);
        limb(
            m,
            &[[side * 0.17, 0.2, -0.2], [side * 0.21, 0.03, -0.27]],
            0.04,
            0.035,
            leg,
        );
        ell(m, [0.06, 0.02, 0.06], leg, [side * 0.22, 0.02, -0.3]);
    }
    Frame {
        head: [0.0, 0.4, -0.13],
        head_r: [0.3, 0.17, 0.21],
        body,
        body_r: br,
        tail: [0.0, 0.2, br[2]],
        eyes: [0.5, 0.15, -0.26, 0.055],
        shadow: 0.46,
    }
}

/// A floating spirit: a round head trailing off in a wisp, two small hands, motes of
/// light around it.
fn wisp(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let r = 0.26 + 0.04 * f.head;
    let head = [0.0, 0.7, 0.0];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    ell(
        m,
        [r * 0.6, r * 0.5, 0.1],
        c.belly,
        [0.0, head[1] - r * 0.25, -r * 0.75],
    );
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([0.06, 0.09, 0.05], c.body, 10),
            Place::at([side * (r + 0.01), head[1] - r * 0.4, -0.05]).rot([0.0, 0.0, side * 40.0]),
        );
    }
    face(m, head[1] - r * 0.3, r * 0.55, -r * 0.9, true);
    let base = [0.0, head[1] - r * 0.6, r * 0.3];
    let path = curve(
        base,
        [0.0, 0.2, 0.3 + 0.1 * f.long],
        [0.12, 0.2, 0.5 + 0.1 * f.long],
        12,
    );
    let (from, to) = (c.body, glow(c.accent));
    let trail = Mesh::tube(
        &path,
        |t| r * 0.7 * (1.0 - t) + 0.01,
        move |t| mix(from, to, t),
        10,
    );
    parts.push(Part::moving("tail", base, trail, Anim::Wag, 0.0, 1.5));
    let mut motes = Mesh::default();
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::TAU;
        ball(
            &mut motes,
            0.035,
            glow(mix(c.accent, hex("#ffffff"), 0.4)),
            [
                a.cos() * (r + 0.15),
                (k as f32 - 1.0) * 0.1,
                a.sin() * (r + 0.15),
            ],
        );
    }
    parts.push(Part::moving("motes", head, motes, Anim::Spin, 0.0, 3.0));
    Frame {
        head,
        head_r: [r; 3],
        body: head,
        body_r: [r; 3],
        tail: base,
        eyes: [head[1] + r * 0.05, r * 0.38, -r * 0.88, 0.055],
        shadow: 0.24,
    }
}

/// On four legs, a long neck and tail, horns, spikes along its back and bat wings.
fn dragon(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let leg = 0.17 + 0.08 * f.legs;
    let br = [0.23, 0.2, 0.32 + 0.06 * f.long];
    let by = leg + br[1] * 0.85;
    let body = [0.0, by, 0.08];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.7, br[1] * 0.5, br[2] * 0.85],
        c.belly,
        [0.0, by - br[1] * 0.45, 0.08],
    );
    four_legs(
        m,
        c,
        by - 0.05,
        0.14,
        [0.08 - br[2] * 0.6, 0.08 + br[2] * 0.6],
    );
    let r = 0.16 + 0.04 * f.head;
    let head = [0.0, by + 0.38, -br[2] - 0.02];
    limb(
        m,
        &curve(
            [0.0, by + 0.08, 0.08 - br[2] * 0.7],
            [0.0, by + 0.3, -br[2] * 0.7],
            head,
            8,
        ),
        0.1,
        0.08,
        c.body,
    );
    let eyes = snout_head(m, c, head, r, 0.5 + f.snout * 0.5);
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::cone(0.035, 0.16 + 0.04 * grow, hex("#fff4e0"), c.accent, 8),
            Place::at([side * r * 0.5, head[1] + r * 0.7, head[2] + r * 0.3]).rot([
                40.0,
                0.0,
                side * -20.0,
            ]),
        );
    }
    // Spikes along the back.
    for k in 0..5 {
        let z = body[2] - br[2] * 0.6 + k as f32 * br[2] * 0.3;
        let s = 1.0 - (k as f32 - 2.0).abs() * 0.2;
        m.add(
            &Mesh::cone(0.04 * s, 0.11 * s, c.accent, c.accent, 6),
            Place::at([0.0, by + br[1] * 0.9, z]).rot([20.0, 0.0, 0.0]),
        );
    }
    // Bat wings, greater at each stage.
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.6, by + br[1] * 0.7, body[2] - 0.05];
        let span = 0.46 + 0.12 * grow;
        let wing = bat_wing(
            side,
            base,
            span,
            mix(c.accent, c.body, 0.15),
            mix(c.body, hex(DARK), 0.3),
        );
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.6));
    }
    // The long tail, its tip a spade.
    let root = [0.0, by, body[2] + br[2] * 0.9];
    let path = curve(
        root,
        [0.0, by * 0.4, root[2] + 0.3],
        [0.1, 0.06, root[2] + 0.5],
        10,
    );
    let mut t = Mesh::tube(&path, |s| 0.08 * (1.0 - s) + 0.015, |_| c.body, 8);
    t.add(
        &Mesh::ellipsoid([0.08, 0.02, 0.1], c.accent, 8),
        Place::at(path[10]).rot([0.0, 10.0, 0.0]),
    );
    parts.push(Part::moving("tail", root, t, Anim::Wag, 0.2, 1.0));
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: root,
        eyes,
        shadow: 0.5,
    }
}

/// A turtle: a plated shell, stubby legs, a head looking out.
fn turtle(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let skin = mix(c.belly, c.accent, 0.35);
    let sr = [0.36, 0.24 + 0.04 * f.long, 0.4];
    let shell = [0.0, 0.28, 0.04];
    m.add(&Mesh::ellipsoid(sr, c.body, 11).faceted(), Place::at(shell));
    ell(
        m,
        [sr[0] * 1.07, 0.06, sr[2] * 1.07],
        c.belly,
        [0.0, 0.17, 0.04],
    );
    // Plates on the shell.
    let plate = mix(c.body, c.accent, 0.45);
    for (x, z) in [
        (0.0f32, 0.0f32),
        (0.17, -0.14),
        (-0.17, -0.14),
        (0.17, 0.18),
        (-0.17, 0.18),
    ] {
        let y = sr[1]
            * (1.0 - (x / sr[0]).powi(2) - (z / sr[2]).powi(2))
                .max(0.0)
                .sqrt();
        m.add(
            &Mesh::ellipsoid([0.1, 0.03, 0.1], plate, 6).faceted(),
            Place::at([x, shell[1] + y - 0.005, shell[2] + z]),
        );
    }
    for x in [-0.24f32, 0.24] {
        for z in [-0.2f32, 0.26] {
            ell(m, [0.09, 0.1 + 0.03 * f.legs, 0.09], skin, [x, 0.1, z]);
        }
    }
    let r = 0.15 + 0.03 * f.head;
    let head = [0.0, 0.33, -sr[2] - r * 0.6];
    ell(m, [0.09, 0.08, 0.14], skin, [0.0, 0.27, -sr[2] + 0.04]);
    m.add(&Mesh::sphere(r, skin, SEG), Place::at(head));
    face(m, head[1] - r * 0.3, r * 0.6, head[2] - r * 0.85, true);
    m.add(
        &Mesh::cone(0.05, 0.12, skin, skin, 6),
        Place::at([0.0, 0.2, sr[2] + 0.02]).rot([100.0, 0.0, 0.0]),
    );
    Frame {
        head,
        head_r: [r; 3],
        body: shell,
        body_r: sr,
        tail: [0.0, 0.2, sr[2]],
        eyes: [head[1] + r * 0.15, r * 0.42, head[2] - r * 0.86, 0.042],
        shadow: 0.5,
    }
}

/// A butterfly: a fluffy body, four big painted wings, feathered antennae.
fn moth(look: &Look, c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let body = [0.0, 0.55, 0.05];
    ell(m, [0.13, 0.22, 0.13], c.body, body);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        ball(
            m,
            0.06,
            c.belly,
            [a.cos() * 0.11, 0.72, 0.05 + a.sin() * 0.11],
        );
    }
    let r = 0.15;
    let head = [0.0, 0.84, -0.02];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    face(m, head[1] - r * 0.35, r * 0.6, head[2] - r * 0.85, true);
    let spot = if look.pattern == 0 {
        c.belly
    } else {
        mix(c.belly, c.accent, 0.3)
    };
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * 0.08, 0.62, 0.1];
        let big = 1.0 + 0.12 * grow;
        let mut wing = Mesh::default();
        let upper = [side * 0.32 * big, 0.76, 0.12];
        wing.add(
            &Mesh::ellipsoid([0.3 * big, 0.22 * big, 0.02], c.accent, 14),
            Place::at(upper).rot([0.0, 0.0, side * 20.0]),
        );
        wing.add(
            &Mesh::ellipsoid(
                [0.2 * big, 0.15 * big, 0.02],
                mix(c.accent, c.body, 0.4),
                12,
            ),
            Place::at([side * 0.22 * big, 0.44, 0.13]).rot([0.0, 0.0, side * -25.0]),
        );
        // An eye on each upper wing, front and back.
        for dz in [-0.012f32, 0.012] {
            wing.add(
                &Mesh::ellipsoid([0.08, 0.08, 0.012], spot, 10),
                Place::at([upper[0] + side * 0.05, upper[1] + 0.02, upper[2] + dz]),
            );
            wing.add(
                &Mesh::ellipsoid([0.035, 0.035, 0.014], hex(DARK), 8),
                Place::at([upper[0] + side * 0.05, upper[1] + 0.02, upper[2] + dz * 1.2]),
            );
        }
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.7));
    }
    // Feathered antennae.
    let crown = [0.0, head[1] + r * 0.8, head[2]];
    let mut feelers = Mesh::default();
    for side in [-1.0f32, 1.0] {
        let path = curve(
            [side * 0.04, crown[1], crown[2]],
            [side * 0.1, crown[1] + 0.16, crown[2] - 0.04],
            [side * 0.2, crown[1] + 0.2, crown[2] - 0.02],
            6,
        );
        feelers.add(
            &Mesh::tube(&path, |_| 0.01, |_| c.body, 5),
            Place::at([0.0; 3]),
        );
        feelers.add(
            &leaf(0.12, 0.04, c.belly),
            Place::at(path[3]).rot([0.0, 0.0, side * -60.0]),
        );
    }
    parts.push(Part::moving(
        "antennae",
        crown,
        feelers,
        Anim::Sway,
        0.0,
        1.2,
    ));
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: [0.13, 0.22, 0.13],
        tail: [0.0, 0.4, 0.12],
        eyes: [head[1] + 0.01, 0.07, head[2] - r * 0.85, 0.042],
        shadow: 0.26,
    }
}

/// A little tuft on the head of the ones with nothing there.
fn tuft(f: &Frame, c: Colors, m: &mut Mesh) {
    for (k, tilt) in [(-1.0f32, -28.0f32), (0.0, 0.0), (1.0, 28.0)] {
        m.add(
            &Mesh::ellipsoid(
                [0.035, 0.09 - k.abs() * 0.02, 0.03],
                mix(c.body, c.belly, 0.15),
                8,
            ),
            Place::at([k * 0.045, f.top() + 0.03, f.head[2] - 0.04]).rot([-15.0, 0.0, tilt]),
        );
    }
}

/// Spots or stripes, on the back and the sides of the body.
fn pattern(look: &Look, f: &Frame, c: Colors, m: &mut Mesh) {
    let (o, r) = (f.body, f.body_r);
    match look.pattern {
        1 => {
            for (a, b) in [
                (0.4f32, 0.4f32),
                (1.2, 0.1),
                (2.0, 0.5),
                (2.6, -0.1),
                (1.6, 0.8),
            ] {
                let (ca, sa, cb, sb) = (a.cos(), a.sin(), b.cos(), b.sin());
                m.add(
                    &Mesh::sphere(0.055, mix(c.accent, c.belly, 0.2), 8),
                    Place::at([
                        o[0] + r[0] * ca * cb * 0.98,
                        o[1] + r[1] * sb * 0.98,
                        o[2] + r[2] * sa * cb * 0.98,
                    ])
                    .scale([1.0, 1.0, 0.5]),
                );
            }
        }
        2 if look.plan != Plan::Fish => {
            for k in 0..3 {
                let dy = r[1] * (0.45 - 0.3 * k as f32);
                let w = (1.0 - (dy / r[1]).powi(2)).max(0.1).sqrt();
                m.add(
                    &Mesh::ellipsoid([r[0] * w * 1.02, 0.03, r[2] * w * 1.02], c.accent, 18),
                    Place::at([o[0], o[1] + dy, o[2] + 0.03]),
                );
            }
        }
        _ => {}
    }
}

/// On the back: spikes, a shell or a coat of moss.
fn back(look: &Look, f: &Frame, c: Colors, m: &mut Mesh) {
    let (o, r) = (f.body, f.body_r);
    match look.back {
        1 => {
            for i in 0..9 {
                let a = std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 8.0);
                m.add(
                    &Mesh::cone(0.06, 0.18, mix(c.accent, c.body, 0.3), c.accent, 6),
                    Place::at([
                        o[0] + a.cos() * r[0] * 0.8,
                        o[1] + a.sin() * r[1] * 0.9,
                        o[2] + r[2] * 0.4,
                    ])
                    .rot([25.0, 0.0, -a.cos() * 50.0]),
                );
            }
        }
        2 if look.plan != Plan::Turtle => {
            m.add(
                &Mesh::ellipsoid([r[0] * 0.9, r[1] * 0.8, r[2] * 0.6], c.accent, 14).faceted(),
                Place::at([o[0], o[1] + 0.03, o[2] + r[2] * 0.45]),
            );
        }
        3 => {
            m.add(
                &crate::nature::leafy(
                    Mesh::ellipsoid([r[0] * 1.02, r[1] * 0.6, r[2] * 1.0], hex("#5fae5a"), 16),
                    3.0,
                    0.03,
                ),
                Place::at([o[0], o[1] + r[1] * 0.35, o[2] + 0.06]),
            );
        }
        _ => {}
    }
}

/// Ears: leaves, round or pointed, on top of the head.
fn ears(look: &Look, f: &Frame, c: Colors, parts: &mut Vec<Part>) {
    for (side, name) in [(-1.0f32, "ear_l"), (1.0, "ear_r")] {
        let base = [
            f.head[0] + side * f.head_r[0] * 0.55,
            f.top() - 0.06,
            f.head[2],
        ];
        // No round ears on a monster: they point.
        let kind = if tier() >= 1 && look.ears == 2 {
            3
        } else {
            look.ears
        };
        let ear = match kind {
            1 => Some(Mesh::default().with(
                &leaf(0.3, 0.08, c.accent),
                Place::at(base).rot([0.0, 0.0, side * -35.0]),
            )),
            2 => Some(Mesh::default().with(
                &Mesh::sphere(0.08, c.body, 10),
                Place::at([base[0], base[1] + 0.04, base[2]]),
            )),
            3 => Some(Mesh::default().with(
                &Mesh::cone(0.07, 0.2, c.body, c.accent, 8),
                Place::at(base).rot([0.0, 0.0, side * -20.0]),
            )),
            _ => None,
        };
        if let Some(ear) = ear {
            let phase = if side < 0.0 { 0.0 } else { 0.5 };
            parts.push(Part::moving(name, base, ear, Anim::Sway, phase, side));
        }
    }
}

/// The crest on the head.
fn crest(look: &Look, f: &Frame, grow: f32, parts: &mut Vec<Part>) {
    let accent = hex(look.colors[2]);
    let crown = [f.head[0], f.top(), f.head[2] - 0.02];
    let crest = match look.crest {
        1 => Some(Mesh::cone(
            0.06,
            0.18 + 0.05 * grow,
            hex("#fff4e0"),
            accent,
            8,
        )),
        2 => Some(leaf(0.26 + 0.04 * grow, 0.07, accent)),
        3 => Some(Mesh::cone(
            0.1,
            0.26,
            glow(hex("#ff7a3a")),
            glow(hex("#ffd27a")),
            8,
        )),
        4 => Some(Mesh::cone(0.07, 0.24, glow(hex("#bfe8ff")), glow(hex("#ffffff")), 6).faceted()),
        5 if look.plan != Plan::Bug => {
            let mut m = Mesh::default();
            for side in [-1.0f32, 1.0] {
                let path: Vec<V3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        [side * (0.04 + 0.12 * t), 0.2 * t, -0.04 * t]
                    })
                    .collect();
                m.add(
                    &Mesh::tube(&path, |_| 0.012, |_| accent, 5),
                    Place::at([0.0; 3]),
                );
                m.add(
                    &Mesh::sphere(0.04, glow(accent), 8),
                    Place::at([side * 0.16, 0.2, -0.04]),
                );
            }
            Some(m)
        }
        _ => None,
    };
    if let Some(crest) = crest {
        let anim = if look.crest == 3 {
            Anim::Flicker
        } else {
            Anim::Sway
        };
        let mesh = Mesh::default().with(&crest, Place::at(crown));
        parts.push(Part::moving("crest", crown, mesh, anim, 0.3, 1.0));
    }
}

/// A bat's wing from the shoulder `base`: spars, and a skin between them, scalloped
/// between their tips.
fn bat_wing(side: f32, base: V3, span: f32, skin: Rgba, spar: Rgba) -> Mesh {
    let at = |out: f32, up: f32, back: f32| {
        [
            base[0] + side * span * out,
            base[1] + span * up,
            base[2] + span * back,
        ]
    };
    let tips = [
        at(0.62, 0.95, 0.05),
        at(0.86, 0.57, 0.14),
        at(1.0, 0.14, 0.24),
        at(0.55, -0.19, 0.28),
    ];
    let lerp = |a: V3, b: V3, t: f32| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    let mut outline = vec![base];
    for k in 0..tips.len() {
        outline.push(tips[k]);
        if k + 1 < tips.len() {
            // The scallop: the edge bows in toward the shoulder between two tips.
            outline.push(lerp(base, lerp(tips[k], tips[k + 1], 0.5), 0.78));
        }
    }
    let mut wing = Mesh::skin(&outline, skin);
    for tip in &tips[..3] {
        limb(&mut wing, &[base, *tip], 0.06 * span, 0.02 * span, spar);
    }
    wing
}

/// A bird's wing from the shoulder `base`: long feathers in a fan, the longest on top,
/// their tips of another colour.
fn feather_wing(side: f32, base: V3, span: f32, feather: Rgba, tip: Rgba) -> Mesh {
    let mut wing = Mesh::default();
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let length = span * (1.0 - 0.38 * t);
        let colour = mix(feather, tip, 0.25 + 0.5 * (1.0 - t));
        wing.add(
            &leaf(length, span * 0.13, colour),
            Place::at([
                base[0],
                base[1] - 0.02 * k as f32,
                base[2] + 0.012 * k as f32,
            ])
            .rot([0.0, 0.0, side * -(48.0 + 21.0 * k as f32)]),
        );
    }
    // The arm of the wing, over the roots of its feathers.
    wing.add(
        &Mesh::ellipsoid([span * 0.3, span * 0.07, span * 0.05], feather, 10),
        Place::at([
            base[0] + side * span * 0.22,
            base[1] + span * 0.2,
            base[2] - 0.01,
        ])
        .rot([0.0, 0.0, side * 42.0]),
    );
    wing
}

/// Wings at the sides of the body: small rounded ones for the young; once it has
/// evolved, great wings of its element (a bat's skin for fire, stone, water and ice,
/// feathers for the others).
fn wings(look: &Look, f: &Frame, c: Colors, grow: f32, parts: &mut Vec<Part>) {
    if look.wings == 0 {
        return;
    }
    let (o, r) = (f.body, f.body_r);
    let great = grow >= 1.0;
    let span = if look.wings == 2 { 0.3 } else { 0.2 } + 0.04 * grow;
    let color = if look.wings == 2 { c.belly } else { c.accent };
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [o[0] + side * r[0] * 0.8, o[1] + 0.08, o[2] + 0.06];
        let wing = if great {
            let span = (span + 0.1 * grow) * 1.35;
            let base = [
                o[0] + side * r[0] * 0.55,
                o[1] + r[1] * 0.45,
                o[2] + r[2] * 0.35,
            ];
            match look.element {
                Element::Fire | Element::Stone | Element::Water | Element::Ice => bat_wing(
                    side,
                    base,
                    span,
                    mix(c.accent, c.body, 0.15),
                    mix(c.body, hex(DARK), 0.3),
                ),
                _ => feather_wing(side, base, span, color, c.accent),
            }
        } else {
            Mesh::default().with(
                &Mesh::ellipsoid([span, 0.13, 0.025], color, 12),
                Place::at([
                    o[0] + side * (r[0] * 0.8 + span * 0.8),
                    o[1] + 0.14,
                    o[2] + 0.06,
                ])
                .rot([0.0, 0.0, side * 18.0]),
            )
        };
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.8));
    }
}

/// The aura of a last form: a ring of light on the ground around it, pieces of its
/// element turning slowly about it, and a jewel on its brow.
fn aura(look: &Look, f: &Frame, c: Colors, parts: &mut Vec<Part>) {
    let light = glow(mix(c.accent, hex("#ffffff"), 0.35));
    let radius = f.shadow * 1.12;
    let ring = |radius: f32, thick: f32| {
        let path: Vec<V3> = (0..=40)
            .map(|k| {
                let a = k as f32 / 40.0 * std::f32::consts::TAU;
                [a.cos() * radius, 0.03, a.sin() * radius]
            })
            .collect();
        Mesh::tube(&path, move |_| thick, move |_| light, 5)
    };
    let mut circle = ring(radius, 0.014);
    circle.add(&ring(radius * 0.82, 0.008), Place::at([0.0; 3]));
    // Marks around the circle.
    for k in 0..8 {
        let a = k as f32 / 8.0 * std::f32::consts::TAU;
        circle.add(
            &Mesh::sphere(0.028, light, 6).faceted(),
            Place::at([a.cos() * radius * 0.91, 0.03, a.sin() * radius * 0.91]),
        );
    }
    parts.push(Part::moving(
        "aura_ring",
        [0.0; 3],
        circle,
        Anim::Spin,
        0.0,
        0.6,
    ));
    // Pieces of its element, floating around it at three heights.
    let mut orbit = Mesh::default();
    let top = f.top();
    for k in 0..5 {
        let a = k as f32 / 5.0 * std::f32::consts::TAU;
        let (piece, _) = piece(look.element, c, 0.15);
        let y = top * (0.3 + 0.22 * (k % 3) as f32);
        let at = [a.cos() * radius * 1.05, y, a.sin() * radius * 1.05];
        orbit.add(&piece, Place::at(at));
        orbit.add(&Mesh::sphere(0.03, light, 6), Place::at(at));
    }
    parts.push(Part::moving("aura", [0.0; 3], orbit, Anim::Spin, 0.0, -1.4));
    // A jewel on its brow.
    let (h, hr) = (f.head, f.head_r);
    let brow = [h[0], h[1] + hr[1] * 0.62, h[2] - hr[2] * 0.74];
    let jewel = Mesh::default().with(
        &Mesh::ellipsoid([0.035, 0.05, 0.025], light, 6).faceted(),
        Place::at(brow),
    );
    parts.push(Part::moving("jewel", brow, jewel, Anim::Twinkle, 0.0, 1.0));
}

/// The tail: a koru curl, a puff, a flame or a fin.
fn tail(look: &Look, f: &Frame, c: Colors, grow: f32, parts: &mut Vec<Part>) {
    let back = f.tail;
    let mesh = match look.tail {
        1 => {
            let size = 0.16 + 0.03 * grow;
            let path: Vec<V3> = koru_path(size, 1.6, 36)
                .into_iter()
                .map(|p| rotate([p[0], p[1], p[2]], [0.0, 90.0, 0.0]))
                .collect();
            let accent = c.accent;
            Some(Mesh::default().with(
                &Mesh::tube(&path, |t| 0.04 * (1.0 - t * 0.6), move |_| accent, 6),
                Place::at([0.0, back[1] + size * 1.6, back[2] + size * 0.2]),
            ))
        }
        2 => Some(Mesh::default().with(
            &Mesh::sphere(0.13, c.belly, 12),
            Place::at([back[0], back[1] + 0.05, back[2] + 0.06]),
        )),
        3 => Some(Mesh::default().with(
            &Mesh::cone(0.09, 0.28, glow(hex("#ff7a3a")), glow(hex("#ffd27a")), 8),
            Place::at([back[0], back[1], back[2] + 0.05]).rot([60.0, 0.0, 0.0]),
        )),
        4 => Some(Mesh::default().with(
            &Mesh::ellipsoid([0.2, 0.12, 0.03], c.accent, 12),
            Place::at([back[0], back[1] + 0.05, back[2] + 0.12]).rot([0.0, 90.0, 30.0]),
        )),
        _ => None,
    };
    if let Some(mesh) = mesh {
        let anim = if look.tail == 3 {
            Anim::Flicker
        } else {
            Anim::Wag
        };
        if look.has(mark::TAILS) {
            // Three tails in a fan, the middle one the biggest.
            let at_base = Mesh::default().with(&mesh, Place::at([-back[0], -back[1], -back[2]]));
            for (k, (angle, size)) in [(-38.0, 0.85), (0.0, 1.1), (38.0, 0.85)]
                .into_iter()
                .enumerate()
            {
                let fan = Mesh::default().with(
                    &at_base,
                    Place::at(back).rot([0.0, 0.0, angle]).uniform(size),
                );
                let name = ["tail_l", "tail", "tail_r"][k];
                parts.push(Part::moving(
                    name,
                    back,
                    fan,
                    anim,
                    0.2 + 0.15 * k as f32,
                    1.0,
                ));
            }
        } else {
            parts.push(Part::moving("tail", back, mesh, anim, 0.2, 1.0));
        }
    }
}

/// A piece of its element, pointing up from its base: a leaf, a flame, a crystal, a fin,
/// a feather, a ray of light, a petal. And how it moves.
fn piece(element: Element, c: Colors, length: f32) -> (Mesh, Anim) {
    let w = length * 0.3;
    match element {
        Element::Plant => (
            leaf(length, w, mix(c.accent, hex("#5fd38d"), 0.5)),
            Anim::Sway,
        ),
        Element::Fire => (
            Mesh::cone(
                w * 0.9,
                length,
                glow(hex("#ff6a2a")),
                glow(hex("#ffe08a")),
                8,
            ),
            Anim::Flicker,
        ),
        Element::Stone => (
            Mesh::cone(
                w * 0.8,
                length,
                mix(c.body, hex("#7f8ea0"), 0.4),
                c.accent,
                6,
            )
            .faceted(),
            Anim::None,
        ),
        Element::Ice => (
            Mesh::cone(
                w * 0.7,
                length,
                glow(hex("#bfe8ff")),
                glow(hex("#ffffff")),
                6,
            )
            .faceted(),
            Anim::Twinkle,
        ),
        Element::Water => (
            leaf(length, w * 1.2, mix(c.accent, hex("#5cb8ff"), 0.4)),
            Anim::Sway,
        ),
        Element::Air => (
            leaf(length, w, mix(c.belly, hex("#ffffff"), 0.5)),
            Anim::Sway,
        ),
        Element::Light => (
            Mesh::cone(
                w * 0.6,
                length,
                glow(hex("#ffd45c")),
                glow(hex("#fffbe0")),
                6,
            ),
            Anim::Twinkle,
        ),
        Element::Fairy => (
            leaf(length, w * 1.1, glow(mix(c.accent, hex("#ffb8e0"), 0.5))),
            Anim::Sway,
        ),
    }
}

/// Pieces in a fan around `centre`, in the plane facing us, from `from` to `to` degrees
/// (0 to the right, 90 up), each pointing outward.
fn fan(
    element: Element,
    c: Colors,
    centre: V3,
    radius: f32,
    length: f32,
    (from, to, n): (f32, f32, usize),
) -> (Mesh, Anim) {
    let mut m = Mesh::default();
    let mut anim = Anim::Sway;
    for k in 0..n {
        let t = if n == 1 {
            0.5
        } else {
            k as f32 / (n - 1) as f32
        };
        let a = from + (to - from) * t;
        let r = a.to_radians();
        // The ones on top a little longer.
        let long = length * (0.8 + 0.3 * r.sin().max(0.0));
        let (p, how) = piece(element, c, long);
        anim = how;
        m.add(
            &p,
            Place::at([
                centre[0] + r.cos() * radius,
                centre[1] + r.sin() * radius,
                centre[2] + 0.02 * k as f32 % 0.04,
            ])
            .rot([0.0, 0.0, a - 90.0]),
        );
    }
    (m, anim)
}

/// The marks of an evolved form: a mane, great horns, a halo, an emblem on its back,
/// armour (three tails are drawn with the tail).
fn marks(look: &Look, f: &Frame, c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) {
    let big = 1.0 + 0.15 * grow;
    let (h, hr) = (f.head, f.head_r);
    if look.has(mark::MANE) {
        // Behind the head, framing it from its cheeks over its crown, the longest on
        // top, like a lion's mane or a crown of flames.
        let centre = [h[0], h[1] + hr[1] * 0.05, h[2] + hr[2] * 0.6];
        let radius = hr[0].max(hr[1]) * 0.8;
        let (mane, anim) = fan(
            look.element,
            c,
            centre,
            radius,
            0.2 * big,
            (-10.0, 190.0, 9),
        );
        parts.push(Part::moving("mane", centre, mane, anim, 0.1, 0.6));
    }
    if look.has(mark::EMBLEM) {
        // Standing on its back, behind it: a flower, flames, crystals, fins, feathers…
        let (b, br) = (f.body, f.body_r);
        // Over the shoulders of the ones that stand up, on the back of the others.
        let upright = matches!(
            look.plan,
            Plan::Biped | Plan::Golem | Plan::Bird | Plan::Frog
        );
        let rise = if upright { 0.95 } else { 0.55 };
        let centre = [b[0], b[1] + br[1] * rise, b[2] + br[2] * 0.75];
        let wide = matches!(
            look.element,
            Element::Air | Element::Plant | Element::Fairy | Element::Water
        );
        let (from, to, n) = if look.element == Element::Plant {
            // A whole flower, its petals all around its heart.
            (90.0, 90.0 + 360.0 * 5.0 / 6.0, 6)
        } else if wide {
            (10.0, 170.0, 7)
        } else {
            (35.0, 145.0, 5)
        };
        // A plant's emblem is a flower: petals of a flower's colour, not of its leaves.
        let (element, colors) = match look.element {
            Element::Plant => (
                Element::Fairy,
                Colors {
                    accent: hex("#ff7eb3"),
                    ..c
                },
            ),
            e => (e, c),
        };
        let (mut emblem, anim) = fan(
            element,
            colors,
            centre,
            br[0] * 0.35,
            // The whole flower smaller than a fan: seen from behind in a battle, it must
            // not hide the one it faces.
            if look.element == Element::Plant {
                0.25
            } else {
                0.34
            } * big,
            (from, to, n),
        );
        // A heart to the flower, a glowing core to the others.
        let heart = match look.element {
            Element::Plant => hex("#ffd45c"),
            Element::Fire => glow(hex("#ffd27a")),
            _ => glow(mix(c.accent, hex("#ffffff"), 0.4)),
        };
        emblem.add(
            &Mesh::sphere(0.07 * big, heart, 10),
            Place::at([centre[0], centre[1], centre[2] - 0.03]),
        );
        parts.push(Part::moving("emblem", centre, emblem, anim, 0.4, 0.5));
    }
    if look.has(mark::HORNS) {
        // Two great horns, swept back from the brow like a ram's or a dragon's: thick at
        // the root in the colour of its body, ringed, pale at the tip.
        let mut horns = Mesh::default();
        // In proportion to its head.
        let big = big * (hr[0] / 0.22).clamp(0.8, 1.1);
        let root = mix(c.body, hex(super::DARK), 0.35);
        let tip = mix(c.accent, hex("#fff4e0"), 0.55);
        for side in [-1.0f32, 1.0] {
            let base = [
                h[0] + side * hr[0] * 0.42,
                f.top() - hr[1] * 0.2,
                h[2] - hr[2] * 0.1,
            ];
            let path = curve(
                base,
                [
                    base[0] + side * 0.07 * big,
                    base[1] + 0.17 * big,
                    base[2] + 0.06 * big,
                ],
                [
                    base[0] + side * 0.12 * big,
                    base[1] + 0.2 * big,
                    base[2] + 0.3 * big,
                ],
                14,
            );
            horns.add(
                &Mesh::tube(
                    &path,
                    move |t| 0.062 * big * (1.0 - t * 0.88),
                    move |t| {
                        // Rings along it.
                        let ring = if ((t * 7.0).fract()) < 0.18 {
                            0.25
                        } else {
                            0.0
                        };
                        mix(mix(root, tip, t), hex(super::DARK), ring)
                    },
                    8,
                ),
                Place::at([0.0; 3]),
            );
        }
        m.add(&horns, Place::at([0.0; 3]));
    }
    if look.has(mark::HALO) {
        // A ring of light above the head, and gems on it, turning slowly.
        let centre = [h[0], f.top() + 0.14, h[2]];
        let radius = hr[0].max(0.12) * 0.85;
        let light = glow(mix(c.accent, hex("#fff6c8"), 0.6));
        let ring: Vec<V3> = (0..=32)
            .map(|k| {
                let a = k as f32 / 32.0 * std::f32::consts::TAU;
                [a.cos() * radius, 0.0, a.sin() * radius]
            })
            .collect();
        let mut halo = Mesh::tube(&ring, |_| 0.016, move |_| light, 6);
        for k in 0..4 {
            let a = k as f32 / 4.0 * std::f32::consts::TAU;
            halo.add(
                &Mesh::sphere(0.035, glow(c.accent), 8).faceted(),
                Place::at([a.cos() * radius, 0.0, a.sin() * radius]),
            );
        }
        let halo = Mesh::default().with(&halo, Place::at(centre).rot([-12.0, 0.0, 0.0]));
        parts.push(Part::moving("halo", centre, halo, Anim::Spin, 0.0, 0.3));
    }
    if look.has(mark::ARMOUR) {
        // Plates on the shoulders, each with a spike, and a breastplate.
        let (b, br) = (f.body, f.body_r);
        let metal = mix(c.accent, hex("#e8eef5"), 0.45);
        for side in [-1.0f32, 1.0] {
            let at = [
                b[0] + side * br[0] * 0.82,
                b[1] + br[1] * 0.42,
                b[2] - br[2] * 0.1,
            ];
            m.add(
                &Mesh::ellipsoid([br[0] * 0.42, br[1] * 0.26, br[2] * 0.42], metal, 10).faceted(),
                Place::at(at),
            );
            m.add(
                &Mesh::cone(0.035, 0.12 * big, metal, c.accent, 6),
                Place::at([at[0] + side * br[0] * 0.15, at[1] + br[1] * 0.18, at[2]]).rot([
                    0.0,
                    0.0,
                    side * -35.0,
                ]),
            );
        }
        m.add(
            &Mesh::ellipsoid([br[0] * 0.62, br[1] * 0.45, 0.05], metal, 10).faceted(),
            Place::at([b[0], b[1] + br[1] * 0.1, b[2] - br[2] * 0.88]),
        );
        m.add(
            &Mesh::sphere(0.045, glow(c.accent), 8).faceted(),
            Place::at([b[0], b[1] + br[1] * 0.15, b[2] - br[2] * 0.88 - 0.05]),
        );
    }
}
