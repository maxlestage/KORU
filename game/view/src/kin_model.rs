//! The built species (`koru_core::kin`): a body of their plan (a blob, a beast on four
//! legs, a fish, a crab…), then what each wears: ears, crest, wings, back, tail, pattern.

use koru_core::data::Element;
use koru_core::kin::{Look, Plan, mark};

use super::{DARK, SEG};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix, rotate};
use crate::model::Part;

#[path = "dread.rs"]
mod dread;

use dread::{blade, maw};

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
    /// How grown the form being built is: 1 when it hatches, 3 for the last one. More
    /// teeth, longer claws.
    static TIER: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
}

fn tier() -> u8 {
    TIER.get()
}

/// `k` for a creature that has just hatched (its head is still too big for it), or nothing.
fn young(k: f32) -> f32 {
    if tier() == 1 { k } else { 0.0 }
}

/// The light in the eyes and the throat of a creature of this element.
fn light_of(element: Element) -> Rgba {
    glow(hex(match element {
        Element::Plant => "#c6ff2e",
        Element::Stone => "#ff9a2e",
        Element::Light => "#ffe94a",
        Element::Water => "#38e8ff",
        Element::Fire => "#ffb01a",
        Element::Air => "#ff4433",
        Element::Fairy => "#ff4fd0",
        Element::Ice => "#8feaff",
    }))
}

/// The mouth under the eyes, open on its teeth, wider at each stage. `spread` is how far
/// its corners go, `z` the front of the head there.
fn face(m: &mut Mesh, y: f32, spread: f32, z: f32) {
    let k = f32::from(tier());
    let w = spread * (0.95 + 0.12 * k);
    let h = w * (0.26 + 0.09 * k);
    maw(
        m,
        [0.0, y - h * 0.25, z - 0.015],
        w,
        h,
        spread / 0.55,
        THROAT.get(),
    );
}

thread_local! {
    /// The light in the throat of the one being built.
    static THROAT: std::cell::Cell<Rgba> = const { std::cell::Cell::new([1.0, 0.5, 0.2, 0.0]) };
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
    let light = light_of(element);
    let s = size * (1.12 - 0.04 * f32::from(tier()));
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
        &blade(length, width, color),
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
            0.25 + 0.2 * f32::from(stage.min(2)),
        ),
        accent: hex(look.colors[2]),
    };
    let bits = |k: u8| f32::from((look.form >> (k * 2)) & 3) / 3.0;
    let grow = f32::from(stage);
    TIER.set(stage.min(2) + 1);
    THROAT.set(light_of(look.element));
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
        Plan::Biped => biped(c, form, &mut shape),
        Plan::Bird => bird(c, form, grow, &mut shape, parts),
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
    if wear.tuft && look.crest == 0 {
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
    dread::wear(look, &frame, c, &mut shape, parts);
    let [y, spread, z, size] = frame.eyes;
    parts.insert(
        0,
        Part::moving("body", [0.0; 3], shape, Anim::Breathe, 0.0, 1.0),
    );
    monster_eyes(parts, [y, spread, z, size], c, look.element);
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
    // Thorns out of its back, and two arms of claws.
    let thorn = mix(c.body, hex(DARK), 0.35);
    for k in 0..7 {
        let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / 6.0);
        m.add(
            &Mesh::cone(0.055, 0.2 + 0.05 * (k % 2) as f32, thorn, c.accent, 5),
            Place::at([
                a.cos() * radii[0] * 0.85,
                lift + centre + a.sin() * radii[1] * 0.85,
                0.06,
            ])
            .rot([22.0, 0.0, a.to_degrees() - 90.0]),
        );
    }
    for side in [-1.0f32, 1.0] {
        let hand = [
            side * (radii[0] + 0.05),
            lift + centre - radii[1] * 0.35,
            -radii[2] * 0.95,
        ];
        let path = curve(
            [side * radii[0] * 0.8, lift + centre, -0.05],
            [side * (radii[0] + 0.2), lift + centre, -0.12],
            hand,
            6,
        );
        limb(m, &path, 0.07, 0.045, c.body);
        claws(m, [hand[0], hand[1] - 0.02, hand[2] - 0.02], 0.085, true);
    }
    if !floating {
        for side in [-1.0f32, 1.0] {
            claws(m, [side * radii[0] * 0.45, 0.04, -0.18], 0.07, false);
            ell(
                m,
                [0.1, 0.055, 0.12],
                mix(c.body, c.accent, 0.35),
                [side * radii[0] * 0.45, 0.05, -0.08],
            );
        }
    }
    face(m, lift + eye_y - 0.14, radii[0] * 0.55, eye_z - 0.03);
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
    // The skull, a little flat, and its brow.
    m.add(
        &Mesh::ellipsoid([r, r * 0.88, r], c.body, SEG),
        Place::at(head),
    );
    let len = r * 0.62 + 0.1 * snout.clamp(0.0, 1.5);
    let jaw = [head[0], head[1] - r * 0.22, head[2] - r * 0.72];
    // The upper jaw, the mouth and the lower jaw, a little open.
    ell(m, [r * 0.5, r * 0.26, len], c.body, jaw);
    let gape = r * (0.1 + 0.08 * f32::from(tier()));
    ell(
        m,
        [r * 0.38, r * 0.12 + gape * 0.6, len * 0.8],
        hex("#2a0710"),
        [jaw[0], jaw[1] - r * 0.22 - gape * 0.4, jaw[2] + 0.03],
    );
    ell(
        m,
        [r * 0.16, r * 0.06, len * 0.7],
        mix(THROAT.get(), hex("#7a1024"), 0.75),
        [jaw[0], jaw[1] - r * 0.3 - gape * 0.7, jaw[2] - 0.01],
    );
    m.add(
        &Mesh::ellipsoid(
            [r * 0.42, r * 0.14, len * 0.92],
            mix(c.belly, c.body, 0.4),
            12,
        ),
        Place::at([jaw[0], jaw[1] - r * 0.38 - gape, jaw[2] + 0.02]).rot([
            -9.0 - 7.0 * f32::from(tier()),
            0.0,
            0.0,
        ]),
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
        for k in 0..5 {
            let t = k as f32 / 4.0;
            // Around the tip of the jaw.
            let (x, z) = (r * 0.44 * (0.45 + 0.55 * t), len * (0.88 - 0.75 * t));
            let long = r * if k == 1 {
                if last { 0.62 } else { 0.45 }
            } else {
                0.26 + 0.05 * (k % 2) as f32
            };
            m.add(
                &Mesh::cone(0.013, long, ivory, ivory, 5),
                Place::at([jaw[0] + side * x, jaw[1] - r * 0.16, jaw[2] - z])
                    .rot([180.0, 0.0, 0.0]),
            );
        }
        for (k, (dx, back)) in [(0.17f32, 0.86f32), (0.29, 0.62), (0.35, 0.36)]
            .into_iter()
            .enumerate()
        {
            m.add(
                &Mesh::cone(0.013, r * if k == 1 { 0.45 } else { 0.3 }, ivory, ivory, 5),
                Place::at([
                    jaw[0] + side * r * dx,
                    jaw[1] - r * 0.34 - gape * (1.0 + 0.9 * back),
                    jaw[2] - len * back,
                ]),
            );
        }
    }
    [head[1] + r * 0.2, r * 0.46, head[2] - r * 0.86, 0.044]
}

/// Four legs under a body at height `by`: strong shoulders and thighs, limbs that bend,
/// paws with long claws. `fore` and `back` are where they stand.
fn strong_legs(m: &mut Mesh, c: Colors, by: f32, leg: f32, fore: f32, back: f32) {
    let dark = mix(c.body, hex(DARK), 0.28);
    for side in [-1.0f32, 1.0] {
        let x = side * 0.15;
        // A fore leg: the shoulder, then down through the knee to the paw.
        ell(m, [0.085, 0.15, 0.11], dark, [x * 1.05, by - 0.04, fore]);
        limb(
            m,
            &curve(
                [x, by - 0.12, fore],
                [x, leg * 0.5, fore + 0.06],
                [x, 0.06, fore - 0.01],
                6,
            ),
            0.065,
            0.045,
            c.body,
        );
        ell(m, [0.075, 0.045, 0.1], dark, [x, 0.045, fore - 0.04]);
        claws(m, [x, 0.04, fore - 0.12], 0.06, false);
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
}

/// A beast on four legs: a deep chest and lean haunches, legs that bend, claws, a spine of
/// spikes, a neck carrying long jaws.
fn beast(c: Colors, f: Form, m: &mut Mesh) -> Frame {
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
    strong_legs(m, c, by, leg, -0.16, back);
    // The neck, up and forward to the head.
    let r = 0.15 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.05);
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

/// Standing up: a great lizard on thick legs, leaning forward, clawed
/// arms, plates down its belly and its back, a heavy tail, long jaws.
fn biped(c: Colors, f: Form, m: &mut Mesh) -> Frame {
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
    let r = 0.16 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.05);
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

/// A bird of prey: strong legs and talons, a hooked beak, a crest swept back,
/// great wings open, a long fan of a tail.
fn bird(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let horn = hex("#3b3440");
    let dark = mix(c.body, hex(DARK), 0.28);
    let leg = 0.2 + 0.08 * f.legs.clamp(0.0, 1.4);
    let br = [0.2, 0.27, 0.23 + 0.04 * f.long.clamp(0.0, 1.4)];
    let body = [0.0, leg + br[1] * 0.9, 0.04];
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-22.0, 0.0, 0.0]),
    );
    // Ragged feathers down its breast.
    for k in 0..4 {
        let dy = br[1] * (0.62 - 0.3 * k as f32);
        for x in [-0.09f32, 0.0, 0.09] {
            m.add(
                &blade(0.17, 0.06, c.belly),
                Place::at([
                    x,
                    body[1] + dy,
                    body[2] - br[2] * 0.86 - dy * 0.36 + x * x * 3.0,
                ])
                .rot([166.0, 0.0, x * -90.0]),
            );
        }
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
    let r = 0.13 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.04);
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
    // A hooked beak, screaming: the upper part arched, its tip turned down; the lower one
    // hanging open; between them the throat, a tongue, and teeth no bird should have.
    let root = [0.0, head[1] - r * 0.05, head[2] - r * 0.7];
    let reach = 0.17 + 0.05 * f.snout.clamp(0.0, 1.5) + 0.015 * f32::from(tier());
    let upper = curve(
        root,
        [0.0, root[1] + r * 0.18, root[2] - reach * 0.8],
        [0.0, root[1] - r * 0.42, root[2] - reach * 1.05],
        9,
    );
    let (amber, tip) = (hex("#c98a2e"), horn);
    m.add(
        &Mesh::tube(
            &upper,
            move |t| r * 0.46 * (1.0 - t).powf(0.7) + 0.004,
            move |t| mix(amber, tip, t),
            10,
        ),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::cone(r * 0.34, reach * 0.85, amber, tip, 8),
        Place::at([0.0, root[1] - r * 0.42, root[2] + 0.01]).rot([-128.0, 0.0, 0.0]),
    );
    ell(
        m,
        [r * 0.3, r * 0.34, reach * 0.42],
        hex("#2a0710"),
        [0.0, root[1] - r * 0.34, root[2] - reach * 0.2],
    );
    let ivory = hex("#fff8e2");
    for side in [-1.0f32, 1.0] {
        for k in 0..4 {
            let t = k as f32 / 3.0;
            m.add(
                &Mesh::cone(0.012, r * (0.34 - 0.1 * t), ivory, ivory, 5),
                Place::at([
                    side * r * (0.38 - 0.24 * t),
                    root[1] - r * (0.2 - 0.12 * t),
                    root[2] - reach * (0.2 + 0.55 * t),
                ])
                .rot([178.0, 0.0, 0.0]),
            );
        }
    }
    // A crest of feathers swept back.
    for (k, tilt) in [(-1.0f32, -18.0f32), (0.0, 0.0), (1.0, 18.0)] {
        m.add(
            &blade(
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
            &blade(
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
    // A jaw too big for it, thrust forward, and teeth like needles.
    let grown = f32::from(tier());
    let gape = 0.075 + 0.022 * grown;
    maw(
        m,
        [0.0, y - 0.09, -br[2] * 0.93],
        0.12 + 0.015 * grown,
        gape,
        0.16,
        THROAT.get(),
    );
    m.add(
        &Mesh::ellipsoid([0.15, 0.07, 0.17], mix(c.body, hex(DARK), 0.3), 14),
        Place::at([0.0, y - 0.13 - gape, -br[2] * 0.72]).rot([14.0, 0.0, 0.0]),
    );
    if tier() >= 2 {
        // The light it hunts with, at the end of a rod.
        let rod = curve(
            [0.0, y + br[1] * 0.8, -br[2] * 0.35],
            [0.0, y + br[1] + 0.24, -br[2] * 0.7],
            [0.0, y + br[1] * 0.55, -br[2] - 0.22],
            10,
        );
        limb(m, &rod, 0.018, 0.009, mix(c.body, hex(DARK), 0.4));
        ball(m, 0.045, THROAT.get(), rod[10]);
    }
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
            &blade(0.16, 0.07, c.accent),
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
        eyes: [y + 0.09, 0.105, -br[2] * 0.74, 0.052],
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
    // A hood spread behind its head, and the jaws of a viper.
    let hood = if tier() >= 2 { 0.13 } else { 0.07 };
    for (dx, k) in [(1.0f32, 1.0f32), (-1.0, 1.0)] {
        m.add(
            &Mesh::ellipsoid([hood * k, r * 1.7, 0.035], c.body, 14),
            Place::at([dx * hood * 0.6, head[1] - r * 1.0, head[2] + r * 0.75]).rot([
                12.0,
                0.0,
                dx * -14.0,
            ]),
        );
        m.add(
            &Mesh::ellipsoid([hood * 0.55, r * 1.2, 0.03], c.accent, 12),
            Place::at([
                dx * hood * 0.9,
                head[1] - r * 1.0,
                head[2] + r * 0.72 - 0.012,
            ])
            .rot([12.0, 0.0, dx * -14.0]),
        );
    }
    let eyes = snout_head(m, c, head, r, 0.4 + f.snout * 0.5);
    // A forked tongue.
    for side in [-1.0f32, 1.0] {
        limb(
            m,
            &[
                [0.0, head[1] - r * 0.5, head[2] - r * 1.3],
                [side * 0.03, head[1] - r * 0.55, head[2] - r * 2.1],
            ],
            0.01,
            0.006,
            hex("#ff5a7a"),
        );
    }
    Frame {
        head,
        head_r: [r, r * 0.8, r * 1.15],
        body: [0.0, 0.15, 0.0],
        body_r: [0.3, 0.12, 0.3],
        tail: [0.0, 0.1, 0.3],
        eyes,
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
    face(m, head[1] - r * 0.3, r * 0.6, head[2] - r * 0.8);
    let legs = mix(c.body, hex(DARK), 0.5);
    // Two mandibles, closing in front of its mouth.
    for side in [-1.0f32, 1.0] {
        let bite = curve(
            [side * r * 0.75, head[1] - r * 0.45, head[2] - r * 0.6],
            [side * r * 1.5, head[1] - r * 0.6, head[2] - r * 1.6],
            [side * r * 0.2, head[1] - r * 0.75, head[2] - r * 2.0],
            8,
        );
        limb(m, &bite, 0.045, 0.006, mix(legs, c.accent, 0.25));
    }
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
                0.032,
                0.012,
                legs,
            );
            // A thorn at each knee.
            m.add(
                &Mesh::cone(0.022, 0.12, legs, c.accent, 5),
                Place::at([side * 0.3, thorax[1] + 0.12, z + spread]).rot([0.0, 0.0, side * -25.0]),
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
        ball(&mut m2, 0.022, glow(c.accent), path[8]);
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
    face(m, y - 0.02, 0.19, -br[2] + 0.02);
    // Thorns all along the edge of the shell.
    for k in 0..9 {
        let a = std::f32::consts::PI * (k as f32 / 8.0);
        let at = [
            a.cos() * br[0] * 0.92,
            y + br[1] * 0.45,
            0.04 + a.sin() * br[2] * 0.8,
        ];
        m.add(
            &Mesh::cone(0.035, 0.12 + 0.03 * grow, legs, c.accent, 5),
            Place::at(at).rot([a.sin() * 45.0, 0.0, -a.cos() * 60.0]),
        );
    }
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
        m.add(
            &Mesh::cone(
                0.055,
                0.2 + 0.04 * (i % 2) as f32,
                mix(c.body, hex(DARK), 0.25),
                c.accent,
                5,
            ),
            Place::at([a.cos() * dr[0] * 0.84, rim + 0.05, a.sin() * dr[2] * 0.84]).rot([
                180.0 - a.sin() * 24.0,
                0.0,
                -a.cos() * 24.0,
            ]),
        );
    }
    face(m, y - 0.1, 0.18, -dr[2] * 0.93);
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
                        rim - s * (0.5 + 0.05 * grow),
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
    face(m, head[1] - r * 0.4, r * 0.6, head[2] - r * 0.87);
    // Splinters of rock all over its shoulders and its fists.
    let shard = mix(c.body, hex(DARK), 0.35);
    for side in [-1.0f32, 1.0] {
        for (x, y, z, tilt, long) in [
            (0.36f32, 0.68f32, 0.02f32, 42.0f32, 0.2f32),
            (0.3, 0.74, 0.12, 24.0, 0.24),
            (0.46, 0.56, 0.05, 68.0, 0.16),
            (0.5, 0.25, -0.02, 85.0, 0.13),
            (0.47, 0.2, -0.15, 60.0, 0.12),
        ] {
            m.add(
                &Mesh::cone(0.05, long, shard, c.accent, 5).faceted(),
                Place::at([side * x, y, z]).rot([10.0, 0.0, side * -tilt]),
            );
        }
        claws(m, [side * (br[0] + 0.12), 0.12, -0.16], 0.08, false);
    }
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
    // All mouth.
    maw(
        m,
        [0.0, y - 0.05, -0.285],
        0.2 + 0.015 * grow,
        0.1 + 0.02 * grow,
        0.26,
        THROAT.get(),
    );
    let crown = [0.0, y + br[1] - 0.02, 0.0];
    let mut top = Mesh::default();
    let n = 5 + 2 * grow as usize;
    for k in 0..n {
        let turn = k as f32 / n as f32 * 360.0;
        top.add(
            &blade(0.36 + 0.05 * grow, 0.075, c.accent),
            Place::at(crown).rot([-46.0, turn, 0.0]),
        );
    }
    // Thorny vines, reaching out from its sides.
    for side in [-1.0f32, 1.0] {
        let path = curve(
            [side * 0.22, y, 0.0],
            [side * 0.5, y + 0.02, -0.02],
            [side * (0.42 + 0.03 * grow), y + 0.3 + 0.05 * grow, -0.18],
            10,
        );
        limb(m, &path, 0.045, 0.012, root);
        for i in [3usize, 5, 7, 9] {
            m.add(
                &Mesh::cone(0.016, 0.07, root, hex("#fff8e2"), 4),
                Place::at(path[i]).rot([0.0, 0.0, side * (-120.0 + 14.0 * i as f32)]),
            );
        }
        ell(m, [0.05, 0.05, 0.05], c.accent, path[10]);
        claws(
            m,
            [path[10][0], path[10][1] + 0.02, path[10][2] - 0.04],
            0.07,
            false,
        );
    }
    parts.push(Part::moving("leaves", crown, top, Anim::Sway, 0.2, 1.4));
    Frame {
        head: [0.0, y, 0.0],
        head_r: br,
        body: [0.0, y, 0.0],
        body_r: br,
        tail: [0.0, y, br[2]],
        eyes: [y + 0.15, 0.11, -0.225, 0.045],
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
    // A mouth from ear to ear.
    let grown = f32::from(tier());
    maw(
        m,
        [0.0, 0.3, -0.335],
        0.21,
        0.055 + 0.022 * grown,
        0.27,
        THROAT.get(),
    );
    // Warts that grew into thorns.
    for (x, z, long) in [
        (0.0f32, 0.0f32, 0.16f32),
        (0.15, 0.06, 0.13),
        (-0.15, 0.06, 0.13),
        (0.08, 0.2, 0.14),
        (-0.08, 0.2, 0.14),
        (0.24, 0.16, 0.1),
        (-0.24, 0.16, 0.1),
    ] {
        let top = (1.0 - (x / br[0]).powi(2) - ((z - 0.0) / (br[2] * 1.1)).powi(2))
            .max(0.05)
            .sqrt();
        m.add(
            &Mesh::cone(
                0.04,
                long * (0.7 + 0.2 * grown),
                mix(c.body, hex(DARK), 0.3),
                c.accent,
                5,
            ),
            Place::at([x, body[1] + br[1] * top * 0.93, body[2] + z]).rot([20.0, 0.0, -x * 130.0]),
        );
    }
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
        claws(m, [side * 0.22, 0.025, -0.34], 0.06, false);
        claws(m, [side * 0.31, 0.03, -0.11], 0.06, false);
    }
    Frame {
        head: [0.0, 0.4, -0.13],
        head_r: [0.3, 0.17, 0.21],
        body,
        body_r: br,
        tail: [0.0, 0.2, br[2]],
        eyes: [0.5, 0.15, -0.255, 0.056],
        shadow: 0.46,
    }
}

/// A floating spirit: a round head trailing off in a wisp, two small hands, motes of
/// light around it.
fn wisp(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let r = 0.26 + 0.04 * f.head;
    let head = [0.0, 0.7, 0.0];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    // Long arms with no flesh on them, and hands of claws.
    let arm = mix(c.body, hex(DARK), 0.4);
    for side in [-1.0f32, 1.0] {
        let hand = [side * (r + 0.12), head[1] - r * 1.1, -0.3];
        let path = curve(
            [side * r * 0.7, head[1] - r * 0.6, 0.0],
            [side * (r + 0.26), head[1] - r * 0.5, -0.06],
            hand,
            8,
        );
        limb(m, &path, 0.05, 0.022, arm);
        ball(m, 0.04, arm, hand);
        claws(m, [hand[0], hand[1] - 0.01, hand[2] - 0.03], 0.11, true);
    }
    // A shroud in rags, all around it.
    for k in 0..9 {
        let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / 8.0);
        let long = 0.34 + 0.09 * ((k * 5) % 3) as f32 + 0.04 * f32::from(tier());
        m.add(
            &blade(long, 0.085, mix(c.body, hex(DARK), 0.2)),
            Place::at([a.cos() * r * 0.75, head[1] - r * 0.35, a.sin() * r * 0.75]).rot([
                180.0 - a.sin() * 14.0,
                0.0,
                -a.cos() * 16.0,
            ]),
        );
    }
    // A mouth that splits its face.
    let gape = r * (0.26 + 0.07 * f32::from(tier()));
    maw(
        m,
        [0.0, head[1] - r * 0.38, -r * 0.93],
        r * 0.66,
        gape,
        r,
        THROAT.get(),
    );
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
    let leg = 0.22 + 0.08 * f.legs.clamp(0.0, 1.4);
    let long = f.long.clamp(0.0, 1.4);
    let br = [0.22, 0.21, 0.32 + 0.06 * long];
    let by = leg + br[1] * 0.85;
    let body = [0.0, by, 0.08];
    let dark = mix(c.body, hex(DARK), 0.28);
    // A great chest, a lean waist, strong haunches.
    let (fore, back) = (0.08 - br[2] * 0.68, 0.08 + br[2] * 0.72);
    ell(m, [0.23, 0.26, 0.22], c.body, [0.0, by + 0.03, fore + 0.02]);
    ell(m, [0.16, 0.16, br[2] * 0.8], c.body, [0.0, by, 0.1]);
    ell(m, [0.19, 0.19, 0.18], c.body, [0.0, by, back]);
    strong_legs(m, c, by, leg, fore, back);
    // Scales overlapping down its throat and its chest.
    let scale = mix(c.belly, hex(DARK), 0.15);
    for k in 0..6 {
        let t = k as f32 / 5.0;
        m.add(
            &blade(0.16, 0.15 - 0.05 * (1.0 - t), scale),
            Place::at([
                0.0,
                by + 0.28 - 0.36 * t,
                fore - 0.15 - 0.08 * (t * 3.1).sin(),
            ])
            .rot([170.0 - 26.0 * t, 0.0, 0.0]),
        );
    }
    let r = 0.16 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.04);
    let head = [0.0, by + 0.42, -br[2] - 0.08];
    limb(
        m,
        &curve(
            [0.0, by + 0.08, 0.08 - br[2] * 0.7],
            [0.0, by + 0.3, -br[2] * 0.7],
            head,
            8,
        ),
        0.14,
        0.1,
        c.body,
    );
    let eyes = snout_head(m, c, head, r, 0.7 + f.snout * 0.5);
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::cone(0.04, 0.2 + 0.05 * grow, dark, hex("#e6dcc0"), 6),
            Place::at([side * r * 0.5, head[1] + r * 0.7, head[2] + r * 0.3]).rot([
                40.0,
                0.0,
                side * -20.0,
            ]),
        );
    }
    // Spikes from the nape to the tail.
    for k in 0..8 {
        let t = k as f32 / 7.0;
        let z = -br[2] * 0.75 + t * (br[2] * 1.75 + 0.05);
        let y = by + 0.24 + 0.13 * (1.0 - t * 2.6).max(0.0) - 0.05 * (t * 3.0 - 1.2).abs().min(1.0);
        m.add(
            &Mesh::cone(0.042, 0.19 - 0.08 * t, dark, c.accent, 5),
            Place::at([0.0, y, z]).rot([34.0, 0.0, 0.0]),
        );
    }
    // Bat wings, greater at each stage.
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.6, by + br[1] * 0.7, body[2] - 0.05];
        let span = 0.44 + 0.17 * grow;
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
    let mut t = Mesh::tube(&path, |s| 0.12 * (1.0 - s) + 0.015, |_| c.body, 8);
    t.add(
        &blade(0.24, 0.09, mix(c.accent, hex(DARK), 0.2)),
        Place::at(path[9]).rot([96.0, 10.0, 0.0]),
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
            claws(m, [x, 0.035, z - 0.08], 0.06, false);
        }
    }
    let r = 0.15 + 0.03 * f.head;
    let head = [0.0, 0.33, -sr[2] - r * 0.6];
    ell(m, [0.09, 0.08, 0.14], skin, [0.0, 0.27, -sr[2] + 0.04]);
    // The jaws of a snapping turtle, and a shell of spikes.
    let hide = Colors { body: skin, ..c };
    let eyes = snout_head(m, hide, head, r, f.snout * 0.4);
    let spike = mix(c.body, hex(DARK), 0.4);
    for (x, z, long) in [
        (0.0f32, -0.16f32, 0.2f32),
        (0.0, 0.02, 0.25),
        (0.0, 0.2, 0.2),
        (0.18, -0.1, 0.17),
        (-0.18, -0.1, 0.17),
        (0.2, 0.12, 0.19),
        (-0.2, 0.12, 0.19),
        (0.3, 0.02, 0.13),
        (-0.3, 0.02, 0.13),
    ] {
        let up = (1.0 - (x / sr[0]).powi(2) - (z / sr[2]).powi(2))
            .max(0.02)
            .sqrt();
        m.add(
            &Mesh::cone(
                0.055,
                long * (0.75 + 0.18 * f32::from(tier())),
                spike,
                c.accent,
                6,
            )
            .faceted(),
            Place::at([x, shell[1] + sr[1] * up * 0.92, shell[2] + z]).rot([
                z * 70.0,
                0.0,
                -x * 130.0,
            ]),
        );
    }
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
        eyes,
        shadow: 0.5,
    }
}

/// A butterfly: a fluffy body, four big painted wings, feathered antennae.
fn moth(look: &Look, c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let body = [0.0, 0.55, 0.05];
    ell(m, [0.13, 0.22, 0.13], c.body, body);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        m.add(
            &blade(0.16, 0.05, mix(c.belly, hex(DARK), 0.25)),
            Place::at([a.cos() * 0.1, 0.72, 0.05 + a.sin() * 0.1]).rot([
                a.sin() * 60.0,
                0.0,
                -a.cos() * 60.0,
            ]),
        );
    }
    let r = 0.15;
    let head = [0.0, 0.84, -0.02];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    face(m, head[1] - r * 0.35, r * 0.6, head[2] - r * 0.85);
    let spot = if look.pattern == 0 {
        THROAT.get()
    } else {
        glow(mix(c.belly, THROAT.get(), 0.5))
    };
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * 0.08, 0.62, 0.1];
        let big = 1.0 + 0.12 * grow;
        let mut wing = Mesh::default();
        let upper = [side * 0.32 * big, 0.78, 0.12];
        // Torn wings: their edges in points, their veins dark.
        let vein = mix(c.accent, hex(DARK), 0.65);
        let rag = |tips: &[[f32; 2]], skin: Rgba, z: f32, wing: &mut Mesh| {
            let at = |p: [f32; 2]| [side * p[0] * big, 0.62 + (p[1] - 0.62) * big, z];
            let root = [side * 0.06, 0.62, 0.11];
            let mut outline = vec![root];
            for (k, tip) in tips.iter().enumerate() {
                outline.push(at(*tip));
                if let Some(next) = tips.get(k + 1) {
                    let mid = [
                        (tip[0] + next[0]) * 0.5 * 0.8,
                        0.62 + ((tip[1] + next[1]) * 0.5 - 0.62) * 0.8,
                    ];
                    outline.push(at(mid));
                }
            }
            wing.add(&Mesh::skin(&outline, skin), Place::at([0.0; 3]));
            for tip in tips {
                limb(wing, &[root, at(*tip)], 0.018, 0.005, vein);
            }
        };
        rag(
            &[
                [0.2, 1.12],
                [0.44, 1.14],
                [0.63, 0.98],
                [0.68, 0.78],
                [0.56, 0.62],
            ],
            c.accent,
            0.12,
            &mut wing,
        );
        rag(
            &[
                [0.52, 0.52],
                [0.5, 0.36],
                [0.36, 0.22],
                [0.2, 0.16],
                [0.12, 0.34],
            ],
            mix(c.accent, c.body, 0.45),
            0.135,
            &mut wing,
        );
        // An eye on each upper wing, front and back.
        for dz in [-0.012f32, 0.012] {
            wing.add(
                &Mesh::ellipsoid([0.1, 0.075, 0.012], spot, 10),
                Place::at([upper[0] + side * 0.05, upper[1] + 0.02, upper[2] + dz]),
            );
            wing.add(
                &Mesh::ellipsoid([0.022, 0.07, 0.014], hex("#05070c"), 8),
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
            &blade(0.12, 0.04, c.belly),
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

/// Thorns on the head of the ones with nothing there.
fn tuft(f: &Frame, c: Colors, m: &mut Mesh) {
    for (k, tilt) in [(-1.0f32, 24.0f32), (0.0, 0.0), (1.0, -24.0)] {
        m.add(
            &Mesh::cone(
                0.035,
                0.16 - k.abs() * 0.03,
                mix(c.body, hex(DARK), 0.35),
                c.accent,
                5,
            ),
            Place::at([k * 0.055, f.top() - 0.03, f.head[2]]).rot([28.0, 0.0, tilt]),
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
        // They all point: torn blades, or long horns of flesh.
        let ear = match look.ears {
            1 => Some(Mesh::default().with(
                &blade(0.32, 0.08, c.accent),
                Place::at(base).rot([10.0, 0.0, side * -42.0]),
            )),
            2 | 3 => Some(Mesh::default().with(
                &Mesh::cone(0.065, 0.27, c.body, mix(c.accent, hex(DARK), 0.35), 5),
                Place::at(base).rot([14.0, 0.0, side * -34.0]),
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
        2 => Some(blade(0.26 + 0.04 * grow, 0.07, accent)),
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
            &blade(length, span * 0.13, colour),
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

/// Wings at the sides of the body, greater at each stage: a bat's skin for fire, stone,
/// water and ice, ragged feathers like blades for the others.
fn wings(look: &Look, f: &Frame, c: Colors, grow: f32, parts: &mut Vec<Part>) {
    if look.wings == 0 {
        return;
    }
    let (o, r) = (f.body, f.body_r);
    let span = if look.wings == 2 { 0.42 } else { 0.3 } + 0.19 * grow;
    let color = if look.wings == 2 { c.belly } else { c.accent };
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [
            o[0] + side * r[0] * 0.55,
            o[1] + r[1] * 0.45,
            o[2] + r[2] * 0.35,
        ];
        let wing = match look.element {
            Element::Fire | Element::Stone | Element::Water | Element::Ice => bat_wing(
                side,
                base,
                span,
                mix(c.accent, c.body, 0.15),
                mix(c.body, hex(DARK), 0.3),
            ),
            _ => feather_wing(side, base, span, color, c.accent),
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

/// A knot of bone and thorns, at the end of a tail.
fn mace(c: Colors) -> Mesh {
    let dark = mix(c.body, hex(DARK), 0.4);
    let mut m = Mesh::ellipsoid([0.09, 0.09, 0.09], dark, 8).faceted();
    for (x, y) in [
        (0.0f32, 0.0f32),
        (70.0, 0.0),
        (-70.0, 0.0),
        (90.0, 90.0),
        (90.0, -90.0),
        (40.0, 50.0),
        (40.0, -50.0),
        (110.0, 0.0),
    ] {
        m.add(
            &Mesh::cone(0.035, 0.2, dark, hex("#fff8e2"), 5),
            Place::at([0.0; 3]).rot([x, y, 0.0]),
        );
    }
    m
}

/// The tail: a koru curl, a mace, a flame or a fin.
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
            &mace(c),
            Place::at([back[0], back[1] + 0.05, back[2] + 0.12]),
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
            blade(length, w, mix(c.accent, hex("#1f6b3a"), 0.5)),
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
            blade(length, w * 1.1, mix(c.accent, hex("#14598f"), 0.4)),
            Anim::Sway,
        ),
        Element::Air => (blade(length, w, mix(c.body, hex(DARK), 0.45)), Anim::Sway),
        Element::Light => (
            Mesh::cone(
                w * 0.6,
                length,
                glow(hex("#ffb01a")),
                glow(hex("#fff3a0")),
                6,
            ),
            Anim::Twinkle,
        ),
        Element::Fairy => (
            blade(length, w, mix(c.accent, hex("#a01478"), 0.5)),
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

/// The marks of an evolved form: a mane, great horns, a crown of shards, an emblem on its back,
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
        // A plant's emblem is a flower the colour of blood.
        let (element, colors) = match look.element {
            Element::Plant => (
                Element::Fairy,
                Colors {
                    accent: hex("#c4163a"),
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
            Element::Plant => glow(hex("#ffb01a")),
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
                    base[0] + side * 0.24 * big,
                    base[1] + 0.08 * big,
                    base[2] + 0.1 * big,
                ],
                [
                    base[0] + side * 0.26 * big,
                    base[1] + 0.36 * big,
                    base[2] + 0.12 * big,
                ],
                14,
            );
            horns.add(
                &Mesh::tube(
                    &path,
                    move |t| 0.07 * big * (1.0 - t * 0.92),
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
        // A crown of shards floating around the top of its head, turning slowly.
        let centre = [h[0], f.top() + 0.05, h[2]];
        let radius = hr[0].max(0.12) * 1.15;
        let light = light_of(look.element);
        let mut halo = Mesh::default();
        let n = 9;
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let long = 0.17 + 0.07 * ((k * 4) % 3) as f32;
            halo.add(
                &Mesh::cone(0.028, long, mix(c.accent, hex(DARK), 0.3), light, 4).faceted(),
                Place::at([a.cos() * radius, 0.0, a.sin() * radius]).rot([
                    a.sin() * 24.0,
                    0.0,
                    -a.cos() * 24.0,
                ]),
            );
            halo.add(
                &Mesh::cone(0.028, 0.06, mix(c.accent, hex(DARK), 0.3), light, 4).faceted(),
                Place::at([a.cos() * radius, 0.0, a.sin() * radius]).rot([180.0, 0.0, 0.0]),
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
