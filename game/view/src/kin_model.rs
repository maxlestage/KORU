//! The built species (`koru_core::kin`): a body of their plan (a blob, a beast on four
//! legs, a fish, a crab…), then what each wears: ears, crest, wings, back, tail, pattern.

use koru_core::data::Element;
use koru_core::kin::{Look, Plan, mark};
use koru_core::sign::{Head, Spot};

use super::{DARK, SEG};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix, rotate};
use crate::model::Part;

#[path = "bodies.rs"]
mod bodies;
#[path = "charm.rs"]
mod charm;
#[path = "heads.rs"]
mod heads;
#[path = "magic.rs"]
mod magic;
#[path = "signs.rs"]
mod signs;

use charm::{front, petal, smile};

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
    /// How grown the form being built is: 1 when it hatches, 3 for the last one.
    static TIER: std::cell::Cell<u8> = const { std::cell::Cell::new(1) };
    /// The cut of the body being built ([`Look::cut`]).
    static CUT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

fn tier() -> u8 {
    TIER.get()
}

/// Which of the `n` ways of cutting this body, `step` ranks sharing the same one.
fn cut(n: u8, step: u8) -> usize {
    usize::from(CUT.get() / step % n)
}

/// `k` for a creature that has just hatched (its head is still too big for it), or nothing.
fn young(k: f32) -> f32 {
    if tier() == 1 { k } else { 0.0 }
}

/// A colour in the shade, still of its own hue (never grey).
fn deep(c: Rgba, k: f32) -> Rgba {
    let shade = [c[0] * 0.42, c[1] * 0.4, c[2] * 0.5, c[3]];
    mix(c, shade, k)
}

/// A colour in the light.
fn pale(c: Rgba, k: f32) -> Rgba {
    mix(c, [1.0, 0.98, 0.93, c[3]], k)
}

/// The light a creature of this element gives.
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
        Element::Lightning => "#fff03a",
        Element::Darkness => "#b48aff",
    }))
}

/// The mouth of a body that is its own face, at `at` (its middle, on the front): its own
/// muzzle in proportion to `r`, or a smile `w` wide on something `round`.
fn mouth(m: &mut Mesh, c: Colors, at: V3, r: f32, w: f32, round: f32) {
    if !heads::feature(m, c, at, r) {
        smile(m, [at[0], at[1], at[2] - 0.012], w, round);
    }
}

/// The toes of a foot or a hand at `at`: small round beans on the young, short blunt claws
/// once grown.
fn claws(m: &mut Mesh, at: V3, size: f32, down: bool) {
    let ivory = hex("#fff6e4");
    for k in [-1.0f32, 0.0, 1.0] {
        let x = at[0] + k * size * 0.62;
        if tier() == 1 {
            ell(
                m,
                [size * 0.3, size * 0.26, size * 0.34],
                ivory,
                [x, at[1] - size * 0.12, at[2] + size * 0.12],
            );
        } else {
            let angle = if down { 165.0 } else { -112.0 };
            m.add(
                &Mesh::cone(size * 0.27, size * 0.62, ivory, ivory, 7),
                Place::at([x, at[1], at[2] + size * 0.1]).rot([angle, 0.0, k * -10.0]),
            );
        }
    }
}

fn ell(m: &mut Mesh, radii: V3, color: Rgba, at: V3) {
    // As round as its size deserves: a phone draws thousands of them.
    let n = if radii[0].max(radii[1]).max(radii[2]) < 0.05 {
        8
    } else {
        14
    };
    m.add(&Mesh::ellipsoid(radii, color, n), Place::at(at));
}

fn ball(m: &mut Mesh, radius: f32, color: Rgba, at: V3) {
    let n = match radius {
        r if r < 0.03 => 6,
        r if r < 0.07 => 8,
        _ => 10,
    };
    m.add(&Mesh::sphere(radius, color, n), Place::at(at));
}

/// A limb from `a` to `b` through `bend` (if any), thinner at its end.
fn limb(m: &mut Mesh, path: &[V3], r0: f32, r1: f32, color: Rgba) {
    m.add(
        &Mesh::tube(
            path,
            |t| r0 + (r1 - r0) * t,
            |_| color,
            if r0 < 0.02 { 5 } else { 7 },
        ),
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
        &petal(length, width, color),
        Place::at(at).rot([0.0, 90.0, angle]),
    )
}

/// The model of a built species at a stage: pushes its parts (the body, the eyes, what
/// moves, the shadow).
pub(super) fn kin(look: &Look, stage: u8, parts: &mut Vec<Part>) {
    let c = Colors {
        body: hex(look.colors[0]),
        // A pale belly, a little less so on the evolved.
        belly: mix(
            pale(hex(look.colors[1]), 0.25),
            hex(look.colors[0]),
            0.08 * f32::from(stage.min(2)),
        ),
        accent: hex(look.colors[2]),
    };
    let bits = |k: u8| f32::from((look.form >> (k * 2)) & 3) / 3.0;
    let grow = f32::from(stage);
    TIER.set(stage.min(2) + 1);
    charm::MOOD.set(charm::Mood::of(look));
    heads::HEAD.set(look.head);
    CUT.set(look.cut);
    // Grown up: past the baby's proportions, a smaller head, longer legs and body, a
    // longer muzzle at each stage.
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
        Plan::LongNeck => bodies::long_neck(c, form, &mut shape),
        Plan::Seal => bodies::seal(c, form, &mut shape),
        Plan::Snail => bodies::snail(c, form, &mut shape),
        Plan::Octopus => bodies::octopus(c, form, &mut shape, parts),
        Plan::Ray => bodies::ray(c, grow, &mut shape, parts),
        Plan::Mushroom => bodies::mushroom(c, form, &mut shape),
        Plan::Cloud => bodies::cloud(look, c, form, &mut shape, parts),
        Plan::Caterpillar => bodies::caterpillar(c, form, &mut shape),
        Plan::Penguin => bodies::penguin(c, form, &mut shape, parts),
        Plan::Bat => bodies::bat(c, form, grow, &mut shape, parts),
        Plan::Scorpion => bodies::scorpion(look, c, form, &mut shape, parts),
        Plan::Cactus => bodies::cactus(c, form, &mut shape),
        Plan::Hedgehog => bodies::hedgehog(c, form, &mut shape),
        Plan::Hopper => bodies::hopper(c, form, &mut shape),
        Plan::Star => bodies::star(c, form, &mut shape),
        Plan::Totem => bodies::totem(look, c, form, &mut shape, parts),
    };
    pelt(look.plan, &frame, c, &mut shape);
    let wear = look.plan.wears();
    coat(look.pattern, &frame, c, &mut shape);
    let bare = !look
        .signs
        .iter()
        .any(|s| matches!(s.spot, Spot::Top | Spot::Above));
    if wear.tuft && look.crest == 0 && bare && look.head != Head::Wool {
        tuft(&frame, c, &mut shape);
    }
    if look.pattern == 1 && wear.pattern {
        spots(&frame, c, &mut shape);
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
    charm::wear(look, &frame, c, &mut shape, parts);
    signs::wear(look, &frame, c, parts);
    if stage == 0 || look.element == Element::Fairy {
        charm::cheeks(look, &frame, &mut shape);
    }
    parts.insert(
        0,
        Part::moving("body", [0.0; 3], shape, Anim::Breathe, 0.0, 1.0),
    );
    charm::eyes(parts, frame.eyes, c, look);
    magic::wear(look, &frame, c, parts);
    parts.push(Part::fixed(
        "shadow",
        Mesh::default().with(
            &Mesh::disc(frame.shadow, glow(hex("#0d2a22")), 20),
            Place::at([0.0, 0.01, 0.0]),
        ),
    ));
    // Its build, from its rank: stout or slender, small or tall, narrow at the top or at
    // the bottom.
    const BUILDS: [(f32, f32, f32); 9] = [
        (1.0, 1.0, 0.0),
        (1.2, 0.84, -0.22),
        (0.84, 1.18, 0.08),
        (1.08, 0.98, 0.34),
        (0.92, 1.08, -0.34),
        (1.22, 1.06, 0.12),
        (0.82, 0.92, -0.05),
        (1.02, 1.22, 0.3),
        (1.14, 0.94, -0.42),
    ];
    let (wide, tall, taper) = BUILDS[cut(9, 1)];
    let depth = (wide + 1.0) * 0.5;
    for p in parts {
        let o = p.pivot;
        // Wider toward the top or the bottom, all in one curve.
        let at = |q: V3| {
            let k = wide * (1.0 + taper * (q[1] / 1.1 - 0.5).clamp(-0.5, 0.5));
            [q[0] * k, q[1] * tall, q[2] * k * depth / wide]
        };
        let pivot = at(o);
        for q in &mut p.mesh.positions {
            let w = at([q[0] + o[0], q[1] + o[1], q[2] + o[2]]);
            *q = [w[0] - pivot[0], w[1] - pivot[1], w[2] - pivot[2]];
        }
        p.pivot = pivot;
    }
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
                &Mesh::cone(0.045, 0.09, hex("#ffb347"), hex("#ffd27a"), 8),
                Place::at([0.0, eye_y - 0.06, eye_z - 0.02]).rot([-90.0, 0.0, 0.0]),
            );
        }
        _ => {}
    }
    // Once grown, a ridge of soft leaves over its back.
    if tier() >= 2 {
        for k in 0..5 {
            let a = std::f32::consts::PI * (0.22 + 0.56 * k as f32 / 4.0);
            m.add(
                &petal(0.2 + 0.05 * (k % 2) as f32, 0.075, c.accent),
                Place::at([
                    a.cos() * radii[0] * 0.85,
                    lift + centre + a.sin() * radii[1] * 0.85,
                    0.1,
                ])
                .rot([30.0, 0.0, a.to_degrees() - 90.0]),
            );
        }
    }
    // Two short arms, held in front.
    for side in [-1.0f32, 1.0] {
        let hand = [
            side * radii[0] * 0.92,
            lift + centre - radii[1] * 0.36,
            -radii[2] * 0.72,
        ];
        let path = curve(
            [
                side * radii[0] * 0.86,
                lift + centre - radii[1] * 0.1,
                -0.05,
            ],
            [
                side * (radii[0] + 0.07),
                lift + centre - radii[1] * 0.2,
                -0.12,
            ],
            hand,
            6,
        );
        limb(m, &path, 0.07, 0.06, c.body);
        ball(m, 0.066, pale(c.body, 0.18), hand);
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
    let body = [0.0, lift + centre, 0.0];
    let (eye_y, spread) = (lift + eye_y, radii[0] * 0.4);
    if !matches!(look.body, 6) {
        let y = eye_y - 0.13;
        mouth(
            m,
            c,
            [0.0, y, front(body, radii, 0.0, y)],
            0.27,
            0.075,
            radii[0],
        );
    }
    Frame {
        head: [0.0, lift + top - radii[1], 0.0],
        head_r: radii,
        body,
        body_r: radii,
        tail: [0.0, lift + centre - radii[1] * 0.3, radii[2] * 0.9],
        eyes: [eye_y, spread, front(body, radii, spread, eye_y), 0.052],
        shadow: if floating { 0.24 } else { 0.42 },
    }
}

/// Four legs under a body at height `by`: strong shoulders and thighs, limbs that bend,
/// paws with long claws. `fore` and `back` are where they stand.
fn strong_legs(m: &mut Mesh, c: Colors, by: f32, leg: f32, fore: f32, back: f32) {
    let dark = deep(c.body, 0.2);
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

/// A beast on four legs: a round chest, soft paws, a head carried high; short and stocky
/// when young, long and proud once grown.
fn beast(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    // As it is, low and long, high on its legs, or small.
    let kind = cut(4, 2);
    let leg = 0.22 + 0.1 * f.legs.clamp(0.0, 1.4) - young(0.08) + [0.0, -0.05, 0.16, 0.03][kind];
    let long = f.long.clamp(0.0, 1.4) - young(0.7) + [0.0, 1.2, -0.2, -0.5][kind];
    let br = [0.21, 0.2, 0.36 + 0.07 * long];
    let by = leg + 0.19;
    let body = [0.0, by, 0.06];
    // The chest forward, the haunches behind, the waist between.
    ell(m, [0.2, 0.22, 0.2], c.body, [0.0, by + 0.02, -0.14]);
    ell(m, [0.17, 0.17, 0.2 + 0.05 * long], c.body, [0.0, by, 0.1]);
    ell(
        m,
        [0.19, 0.19, 0.18],
        c.body,
        [0.0, by + 0.01, 0.28 + 0.06 * long],
    );
    ell(
        m,
        [0.13, 0.08, br[2] * 0.85],
        c.belly,
        [0.0, by - 0.13, 0.06],
    );
    // A pale bib.
    ell(m, [0.135, 0.17, 0.1], c.belly, [0.0, by + 0.01, -0.265]);
    let back = 0.28 + 0.06 * long;
    strong_legs(m, c, by, leg, -0.16, back);
    // The neck, up and forward to the head.
    let r = 0.16 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.085);
    let head = [0.0, by + 0.3 + young(0.05), -0.3 - r * 0.4 + young(0.07)];
    limb(
        m,
        &[
            [0.0, by + 0.08, -0.18],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.4],
        ],
        0.15,
        0.115,
        c.body,
    );
    let eyes = heads::head(m, c, head, r, f.snout);
    // A ridge of soft leaves down its spine, once grown.
    if tier() >= 2 {
        for k in 0..5 {
            let t = k as f32 / 4.0;
            let z = -0.12 + (back + 0.2) * t;
            m.add(
                &petal(0.15 - 0.05 * t, 0.045, c.accent),
                Place::at([0.0, by + 0.165, z]).rot([42.0, 0.0, 0.0]),
            );
        }
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, by + 0.05, back + 0.14],
        eyes,
        shadow: 0.44 + 0.03 * f32::from(tier() - 1),
    }
}

/// Standing up on two legs: a round belly, short arms and a big tail to sit on; tall and
/// broad-shouldered once grown.
fn biped(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let leg = 0.22 + 0.08 * f.legs.clamp(0.0, 1.4) - young(0.09);
    let long = f.long.clamp(0.0, 1.4);
    let br = [0.23, 0.27 + 0.04 * long - young(0.03), 0.21];
    let by = leg + br[1] * 0.92;
    let body = [0.0, by, -0.02];
    let shade = deep(c.body, 0.18);
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-6.0, 0.0, 0.0]),
    );
    // A pale belly, round, with two soft folds once grown.
    m.add(
        &Mesh::ellipsoid([br[0] * 0.74, br[1] * 0.8, br[2] * 0.6], c.belly, 20),
        Place::at([0.0, by - 0.02, body[2] - br[2] * 0.47]).rot([-6.0, 0.0, 0.0]),
    );
    let strong = f32::from(tier() - 1) * 0.012;
    for side in [-1.0f32, 1.0] {
        let x = side * 0.14;
        // A leg: a round thigh, the shin, a soft foot.
        m.add(
            &Mesh::ellipsoid([0.105, 0.15 + strong, 0.13], shade, 14),
            Place::at([x * 1.1, leg * 0.8 + 0.03, 0.02]).rot([-14.0, 0.0, 0.0]),
        );
        limb(
            m,
            &[[x, leg * 0.7, 0.0], [x, 0.07, 0.0]],
            0.075,
            0.06,
            c.body,
        );
        ell(m, [0.09, 0.055, 0.135], shade, [x, 0.055, -0.06]);
        claws(m, [x, 0.045, -0.17], 0.065, false);
        // An arm: the shoulder, the elbow, a round hand.
        let shoulder = [side * (br[0] - 0.02), by + br[1] * 0.45, -0.05];
        ball(m, 0.075 + strong, c.body, shoulder);
        let hand = [side * (br[0] - 0.01), by - 0.03, -0.24];
        limb(
            m,
            &curve(shoulder, [side * (br[0] + 0.08), by + 0.03, -0.08], hand, 6),
            0.06 + strong * 0.5,
            0.045,
            c.body,
        );
        ball(m, 0.056, shade, hand);
        claws(m, [hand[0], hand[1] - 0.03, hand[2] - 0.035], 0.05, true);
    }
    // The neck and the head.
    let r = 0.17 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.085);
    let head = [0.0, by + br[1] + r * 0.6 - young(0.03), -0.1];
    limb(
        m,
        &[
            [0.0, by + br[1] * 0.6, -0.04],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.3],
        ],
        0.14,
        0.12,
        c.body,
    );
    let eyes = heads::head(m, c, head, r, f.snout);
    // The big tail, down to the ground behind it.
    let root = [0.0, by - br[1] * 0.5, br[2] * 0.6];
    let end = 0.52 - young(0.14);
    let tip = [0.08, 0.13, br[2] + end];
    let path = curve(root, [0.0, by - br[1] * 1.0, br[2] + end * 0.5], tip, 10);
    m.add(
        &Mesh::tube(&path, |t| 0.125 * (1.0 - t) + 0.035, |_| c.body, 9),
        Place::at([0.0; 3]),
    );
    ball(m, 0.036, c.body, tip);
    // Soft leaves down its back, once grown.
    if tier() >= 2 {
        for k in 0..5 {
            let t = k as f32 / 4.0;
            let dy = br[1] * (0.75 - 1.15 * t);
            let u = (1.0 - (dy / br[1]).powi(2)).max(0.0).sqrt();
            m.add(
                &petal(0.17 - 0.06 * t, 0.055, c.accent),
                Place::at([0.0, by + dy, body[2] + br[2] * u * 0.88 + dy * 0.1])
                    .rot([58.0, 0.0, 0.0]),
            );
        }
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: tip,
        eyes,
        shadow: 0.46,
    }
}

/// The head of a bird that has no other face: pale cheeks around a small curved beak.
fn beak(m: &mut Mesh, c: Colors, f: Form, grow: f32, head: V3, r: f32) -> [f32; 4] {
    let horn = hex("#f0a23c");
    m.add(
        &Mesh::ellipsoid([r, r * 0.95, r], c.body, SEG),
        Place::at(head),
    );
    // Pale cheeks around a small curved beak.
    ell(
        m,
        [r * 0.72, r * 0.5, r * 0.5],
        c.belly,
        [0.0, head[1] - r * 0.32, head[2] - r * 0.52],
    );
    let root = [0.0, head[1] - r * 0.14, head[2] - r * 0.9];
    let reach = r * (0.42 + 0.14 * grow) + 0.02 * f.snout.clamp(0.0, 1.5);
    let upper = curve(
        [root[0], root[1], root[2] + r * 0.12],
        [0.0, root[1] + r * 0.06, root[2] - reach * 0.7],
        [0.0, root[1] - r * 0.2, root[2] - reach],
        8,
    );
    let light = pale(horn, 0.35);
    m.add(
        &Mesh::tube(
            &upper,
            move |t| r * 0.2 * (1.0 - t).powf(0.6) + 0.004,
            move |t| mix(horn, light, t),
            10,
        ),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::ellipsoid([r * 0.15, r * 0.075, reach * 0.55], deep(horn, 0.2), 10),
        Place::at([0.0, root[1] - r * 0.19, root[2] - reach * 0.12]).rot([-12.0, 0.0, 0.0]),
    );
    let (spread, y) = (r * 0.52, head[1] + r * 0.16);
    [y, spread, front(head, [r, r * 0.95, r], spread, y), r * 0.2]
}

/// A bird: a round breast, a small beak, a crest; a ball of down with tiny wings when
/// young, great wings and a long train once grown.
fn bird(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let horn = hex("#f0a23c");
    let shade = deep(c.body, 0.18);
    // Small and round, a wader on long legs, a long neck, or a peacock's train.
    let kind = cut(4, 1);
    let leg = 0.18 + 0.08 * f.legs.clamp(0.0, 1.4) - young(0.07) + [0.0, 0.2, 0.06, 0.0][kind];
    let br = [
        0.2 + young(0.03),
        0.26 - young(0.02),
        0.22 + 0.04 * f.long.clamp(0.0, 1.4),
    ];
    let body = [0.0, leg + br[1] * 0.9, 0.04];
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-18.0, 0.0, 0.0]),
    );
    // A pale breast.
    m.add(
        &Mesh::ellipsoid([br[0] * 0.78, br[1] * 0.8, br[2] * 0.6], c.belly, 20),
        Place::at([0.0, body[1] - 0.01, body[2] - br[2] * 0.46]).rot([-18.0, 0.0, 0.0]),
    );
    for side in [-1.0f32, 1.0] {
        let x = side * 0.1;
        // Feathered thighs, slender legs, small toes.
        ell(m, [0.08, 0.11, 0.09], shade, [x, leg + 0.05, 0.06]);
        limb(m, &[[x, leg, 0.06], [x, 0.03, 0.02]], 0.026, 0.024, horn);
        for k in [-1.0f32, 0.0, 1.0] {
            limb(
                m,
                &[[x, 0.028, 0.02], [x + k * 0.045, 0.018, -0.085]],
                0.02,
                0.013,
                horn,
            );
        }
    }
    // The neck and a round head.
    let r = 0.15 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.07);
    let head = [
        0.0,
        body[1] + br[1] + r * (0.62 + 0.12 * grow) - young(0.05) + [0.0, 0.06, 0.26, 0.0][kind],
        -0.1,
    ];
    limb(
        m,
        &[
            [0.0, body[1] + br[1] * 0.5, -0.03],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.2],
        ],
        0.13,
        0.1,
        c.body,
    );
    let own = if heads::HEAD.get() == Head::Bear {
        beak(m, c, f, grow, head, r)
    } else {
        heads::head(m, c, head, r, f.snout)
    };
    // A crest of feathers swept back.
    for (k, tilt) in [(-1.0f32, -22.0f32), (0.0, 0.0), (1.0, 22.0)] {
        m.add(
            &petal(
                0.15 + 0.06 * grow - 0.02 * k.abs(),
                0.045,
                if k == 0.0 { c.accent } else { shade },
            ),
            Place::at([k * 0.035, head[1] + r * 0.75, head[2] + r * 0.1]).rot([
                30.0 + 8.0 * grow,
                0.0,
                -tilt,
            ]),
        );
    }
    let root = [0.0, body[1] - br[1] * 0.4, body[2] + br[2] * 0.7];
    match kind {
        1 => {
            // Two long streamers, each with its eye.
            for side in [-1.0f32, 1.0] {
                let end = [side * (0.24 + 0.1 * grow), root[1] - 0.1, 0.62 + 0.1 * grow];
                let path = curve(root, [side * 0.05, root[1] + 0.34, 0.6], end, 10);
                limb(m, &path, 0.03, 0.014, shade);
                ell(m, [0.075, 0.075, 0.03], c.accent, end);
                ell(m, [0.04, 0.04, 0.036], c.belly, end);
            }
        }
        2 => {
            // Curled feathers, like a rooster's.
            for k in -2..=2 {
                let k = k as f32;
                let high = 0.42 - 0.05 * k.abs() + 0.06 * grow;
                let path = curve(
                    root,
                    [k * 0.08, root[1] + high * 1.5, 0.34],
                    [k * 0.14, root[1] + high * 0.35, 0.62],
                    9,
                );
                let color = if k.abs() == 1.0 { c.accent } else { shade };
                limb(m, &path, 0.05, 0.018, color);
            }
        }
        3 => {
            // A wheel of feathers standing behind it.
            for k in 0..9 {
                let a = -76.0 + 19.0 * k as f32;
                let mut plume = petal(
                    0.44 + 0.1 * grow,
                    0.06,
                    if k % 2 == 0 { c.accent } else { shade },
                );
                plume.add(
                    &Mesh::sphere(0.038, c.belly, 10),
                    Place::at([0.0, 0.36 + 0.08 * grow, -0.012]),
                );
                m.add(&plume, Place::at(root).rot([12.0, 0.0, a]));
            }
        }
        _ => {
            // A fan of a tail, a long train once grown.
            for k in -2..=2 {
                let k = k as f32;
                m.add(
                    &petal(
                        0.2 + 0.13 * grow - 0.025 * k.abs(),
                        0.055 + 0.01 * grow,
                        if k.abs() == 1.0 { c.accent } else { shade },
                    ),
                    Place::at([k * 0.03, body[1] - br[1] * 0.4, body[2] + br[2] * 0.7]).rot([
                        74.0,
                        0.0,
                        k * 14.0,
                    ]),
                );
            }
        }
    }
    // The wings.
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.8, body[1] + br[1] * 0.4, body[2] + 0.04];
        let wing = feather_wing(side, base, 0.32 + 0.19 * grow, c.body, c.accent);
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.7));
    }
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, body[1] - br[1] * 0.4, body[2] + br[2] * 0.9],
        eyes: own,
        shadow: 0.4,
    }
}

/// A fish swimming in the air: fins, a tail that beats, a round mouth.
fn fish(look: &Look, c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.56;
    let br = [
        0.19 + young(0.03),
        0.24,
        0.38 + 0.08 * f.long.clamp(-0.5, 1.4) - young(0.09),
    ];
    // A plain fish, a high flat one, a long one, a ball.
    let kind = cut(4, 1);
    let br = [
        br[0] * [1.0, 0.86, 0.92, 1.45][kind],
        br[1] * [1.0, 1.55, 0.84, 1.18][kind],
        br[2] * [1.0, 0.86, 1.4, 0.8][kind],
    ];
    let body = [0.0, y, 0.0];
    m.add(&Mesh::ellipsoid(br, c.body, SEG), Place::at(body));
    ell(
        m,
        [br[0] * 0.86, br[1] * 0.6, br[2] * 0.86],
        c.belly,
        [0.0, y - br[1] * 0.36, -0.03],
    );
    // A small pouting mouth, with round lips.
    let my = y - 0.075;
    mouth(m, c, [0.0, my, front(body, br, 0.0, my)], 0.24, 0.06, 0.12);
    if tier() >= 2 {
        // A little lamp of its own, at the end of a stalk.
        let rod = curve(
            [0.0, y + br[1] * 0.8, -br[2] * 0.35],
            [0.0, y + br[1] + 0.22, -br[2] * 0.6],
            [0.0, y + br[1] + 0.06, -br[2] - 0.1],
            10,
        );
        limb(m, &rod, 0.016, 0.009, deep(c.body, 0.25));
        ball(m, 0.042, light_of(look.element), rod[10]);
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
            &petal(0.16, 0.07, c.accent),
            Place::at(base).rot([20.0, 0.0, side * -70.0]),
        );
        parts.push(Part::moving(name, base, mesh, Anim::Sway, 0.0, side * 2.0));
    }
    let tail = [0.0, y, br[2] * 0.92];
    let mut fan = Mesh::default();
    let angles: &[(f32, f32, f32)] = [
        &[(50.0, 0.38, 0.17), (130.0, 0.38, 0.17)][..],
        &[
            (18.0, 0.5, 0.09),
            (60.0, 0.3, 0.12),
            (120.0, 0.3, 0.12),
            (162.0, 0.5, 0.09),
        ],
        &[(62.0, 0.56, 0.1), (90.0, 0.7, 0.12), (118.0, 0.56, 0.1)],
        &[(50.0, 0.24, 0.14), (90.0, 0.27, 0.15), (130.0, 0.24, 0.14)],
    ][kind];
    for (angle, long, wide) in angles {
        fan.add(
            &fin(long + 0.05 * grow, *wide, c.accent, tail, *angle),
            Place::at([0.0; 3]),
        );
    }
    if kind == 3 {
        // Little soft spines all over the ball.
        for k in 0..26 {
            let a = k as f32 * 2.399_963;
            let v = 1.0 - 2.0 * (k as f32 + 0.5) / 26.0;
            let w = (1.0 - v * v).sqrt();
            let d = [a.cos() * w, v, a.sin() * w];
            if d[2] < -0.45 {
                continue;
            }
            let tilt = d[1].clamp(-1.0, 1.0).acos().to_degrees();
            let turn = d[0].atan2(d[2]).to_degrees();
            m.add(
                &Mesh::cone(0.026, 0.1, pale(c.accent, 0.2), c.belly, 5),
                Place::at([
                    d[0] * br[0] * 0.96,
                    y + d[1] * br[1] * 0.96,
                    d[2] * br[2] * 0.96,
                ])
                .rot([tilt, turn, 0.0]),
            );
        }
    }
    parts.push(Part::moving("tail", tail, fan, Anim::Wag, 0.0, 1.4));
    Frame {
        head: body,
        head_r: br,
        body,
        body_r: br,
        tail,
        eyes: [
            y + 0.055,
            br[0] * 0.6,
            front(body, br, br[0] * 0.6, y + 0.055),
            0.05,
        ],
        shadow: 0.26,
    }
}

/// A snake coiled on the ground, its head raised.
fn serpent(look: &Look, c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let tau = std::f32::consts::TAU;
    // Coiled flat, in a high spiral, winding behind it, or in a wide ring.
    let lying = cut(4, 1);
    let mut path: Vec<V3> = match lying {
        0 | 1 | 3 => {
            let (turns, wide, narrow, rise) = [
                (1.75f32, 0.34f32, 0.12f32, 0.1f32),
                (2.75, 0.3, 0.2, 0.34),
                (1.75, 0.34, 0.12, 0.1),
                (0.85, 0.42, 0.12, 0.02),
            ][lying];
            let offset = std::f32::consts::PI - turns * tau;
            (0..=40)
                .map(|i| {
                    let s = i as f32 / 40.0;
                    let a = s * turns * tau + offset;
                    let r = wide - narrow * s;
                    [r * a.sin(), 0.09 + rise * s, r * a.cos()]
                })
                .collect()
        }
        _ => (0..=40)
            .map(|i| {
                let s = i as f32 / 40.0;
                let wave = (s * tau * 1.5).sin();
                [
                    0.36 * wave * (1.0 - s * 0.25),
                    0.09 + 0.13 * (s * tau * 1.5).cos().max(0.0) * (1.0 - s),
                    0.62 - 0.72 * s,
                ]
            })
            .collect(),
    };
    let r = 0.15 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.06);
    let head = [
        0.0,
        0.58 + 0.1 * f.long.clamp(0.0, 1.4) - young(0.06),
        -0.14,
    ];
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
    // Two round fins behind its head, like a collar, once grown; or a hood, or spines.
    let collar = cut(3, 1);
    if tier() >= 2 && collar == 1 {
        for (k, color) in [(1.0f32, c.accent), (0.8, c.belly)] {
            ell(
                m,
                [r * 1.7 * k, r * 2.0 * k, 0.05],
                color,
                [
                    0.0,
                    head[1] - r * 0.7,
                    head[2] + r * 0.75 - 0.03 * (1.0 - k) * 4.0,
                ],
            );
        }
    } else if tier() >= 2 && collar == 2 {
        for k in 0..9 {
            let p = path[path.len() - 2 - k * 4];
            let long = 0.16 - 0.008 * k as f32;
            m.add(
                &Mesh::cone(0.045, long, c.accent, pale(c.accent, 0.5), 6),
                Place::at([p[0], p[1] + 0.05, p[2] + 0.04]).rot([32.0, 0.0, 0.0]),
            );
        }
    } else if tier() >= 2 {
        let fan = 0.07 + 0.02 * f32::from(tier());
        for side in [-1.0f32, 1.0] {
            for (k, color) in [(1.0f32, c.accent), (0.62, c.belly)] {
                m.add(
                    &Mesh::ellipsoid([fan * k, r * 1.05 * k, 0.03], color, 14),
                    Place::at([
                        side * (r * 0.75 + fan * 0.35),
                        head[1] - r * 0.75,
                        head[2] + r * 0.6 - 0.014 * (1.0 - k) * 2.0,
                    ])
                    .rot([10.0, 0.0, side * -22.0]),
                );
            }
        }
    }
    let eyes = heads::head(m, c, head, r, f.snout * 0.5);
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
    ell(m, [0.15, 0.13, 0.13], deep(c.body, 0.15), thorax);
    let r = 0.17 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.05);
    let head = [0.0, 0.38 + lift + young(0.03), -0.2 - r * 0.6];
    let eyes = heads::head(m, c, head, r, f.snout * 0.4);
    let legs = deep(c.body, 0.35);
    for side in [-1.0f32, 1.0] {
        for (k, z) in [-0.12f32, 0.02, 0.18].into_iter().enumerate() {
            let spread = 0.04 * (k as f32 - 1.0);
            limb(
                m,
                &[
                    [side * 0.12, thorax[1] - 0.02, z],
                    [side * 0.26, thorax[1] + 0.02, z + spread],
                    [side * 0.34, 0.035, z + spread * 3.0],
                ],
                0.04,
                0.03,
                legs,
            );
            ball(m, 0.04, c.accent, [side * 0.34, 0.035, z + spread * 3.0]);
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
        ball(&mut m2, 0.034, glow(pale(c.accent, 0.2)), path[8]);
    }
    parts.push(Part::moving("antennae", crown, m2, Anim::Sway, 0.3, 1.5));
    Frame {
        head,
        head_r: [r; 3],
        body: abdomen,
        body_r: ar,
        tail: [0.0, abdomen[1], abdomen[2] + ar[2]],
        eyes,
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
                &curve(
                    [side * br[0] * 0.8, y - 0.02, z],
                    [side * (br[0] + 0.2), y + 0.2, z + 0.03],
                    [side * (br[0] + 0.2), 0.02, z + 0.08],
                    8,
                ),
                0.045,
                0.032,
                legs,
            );
        }
        // The eye stalks.
        limb(
            m,
            &[
                [side * 0.09, y + br[1] * 0.6, -0.14],
                [side * 0.12, y + 0.3, -0.17],
            ],
            0.025,
            0.022,
            c.body,
        );
    }
    mouth(m, c, [0.0, y + 0.01, 0.04 - br[2]], 0.22, 0.08, 0.24);
    // Round bumps all along the edge of the shell.
    for k in 0..9 {
        let a = std::f32::consts::PI * (k as f32 / 8.0);
        ball(
            m,
            0.042 + 0.008 * grow,
            c.accent,
            [
                a.cos() * br[0] * 0.86,
                y + br[1] * 0.5,
                0.06 + a.sin() * br[2] * 0.75,
            ],
        );
    }
    // The claws, which snap.
    // Two alike, one giant, thin and long, or very big ones held up.
    let kind = cut(4, 1);
    let each = 1.0 + 0.15 * grow + 0.2 * f.head;
    for (side, name) in [(-1.0f32, "claw_l"), (1.0, "claw_r")] {
        let big = each
            * match kind {
                1 => 1.25 - side * 0.55,
                2 => 0.62,
                3 => 1.45,
                _ => 1.0,
            };
        let shoulder = [side * br[0] * 0.7, y, -0.12];
        let hand = [
            side * (br[0] * [0.85, 0.95, 1.3, 1.1][kind]),
            y + [0.08, 0.1, 0.3, 0.34][kind],
            [-0.4, -0.36, -0.42, -0.2][kind],
        ];
        let mut claw = Mesh::default();
        limb(&mut claw, &[shoulder, hand], 0.04, 0.035, legs);
        // A round pincer, like a mitten: its palm, its big finger and its thumb.
        claw.add(
            &Mesh::ellipsoid([0.105 * big, 0.095 * big, 0.115 * big], c.accent, 14),
            Place::at(hand),
        );
        let tip = pale(c.accent, 0.35);
        for (up, long, tilt) in [(0.05f32, 0.1f32, 24.0f32), (-0.045, 0.075, -22.0)] {
            claw.add(
                &Mesh::ellipsoid([0.06 * big, 0.042 * big, long * big], tip, 12),
                Place::at([hand[0], hand[1] + up * big, hand[2] - 0.11 * big])
                    .rot([tilt, 0.0, 0.0]),
            );
        }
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
        eyes: [y + 0.33, 0.12, -0.2, 0.048],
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
    // A dome, a high bell, a wide umbrella.
    let shape = cut(3, 1);
    let dr = [
        dr[0] * [1.0, 0.88, 1.2][shape],
        dr[1] * [1.0, 1.32, 0.84][shape],
        dr[2] * [1.0, 0.88, 1.2][shape],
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
            0.06 + 0.012 * (i % 2) as f32,
            pale(c.accent, 0.2),
            [a.cos() * dr[0] * 0.8, rim + 0.05, a.sin() * dr[2] * 0.8],
        );
    }
    let dome = [0.0, y, 0.0];
    let my = y - 0.08;
    mouth(m, c, [0.0, my, front(dome, dr, 0.0, my)], 0.26, 0.07, dr[0]);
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
                        rim - s * (0.5 + 0.05 * grow) * [1.0, 0.86, 0.7][shape],
                        z + wave,
                    ]
                })
                .collect();
            let tip = glow(c.accent);
            let base = c.belly;
            t.add(
                &Mesh::tube(
                    &path,
                    |s| match shape {
                        0 => 0.035 * (1.0 - s * 0.7),
                        // Beads on a string.
                        1 => 0.02 + 0.03 * (s * 22.0).sin().max(0.0),
                        // Thick arms, thin ends.
                        _ => 0.075 * (1.0 - s) + 0.012,
                    },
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
        eyes: [y + 0.05, 0.13, front(dome, dr, 0.13, y + 0.05), 0.052],
        shadow: 0.26,
    }
}

/// Heavy stone: big arms, small head, glowing crystals on the shoulders.
fn golem(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    // Rough stones, smooth pebbles, long crystals or square blocks.
    let kind = cut(4, 1);
    let rock = |r: V3, col: Rgba| match kind {
        0 => Mesh::ellipsoid(r, col, 7).faceted(),
        1 => Mesh::ellipsoid(r, col, 18),
        2 => {
            let mut gem = Mesh::default();
            for (h, turn) in [(1.0f32, 0.0f32), (1.0, 180.0)] {
                gem.add(
                    &Mesh::frustum(1.0, 0.55, h, col, pale(col, 0.15), 6),
                    Place::at([0.0; 3])
                        .rot([turn, 0.0, 0.0])
                        .scale([r[0], r[1], r[2]]),
                );
            }
            gem.faceted()
        }
        _ => {
            let s = r.map(|r| r * 1.5);
            Mesh::default().with(
                &crate::village::cuboid(s[0], s[1], s[2], col),
                Place::at([0.0, -s[1] / 2.0, 0.0]),
            )
        }
    };
    let br = [0.34, 0.3 + 0.04 * f.long, 0.26];
    let body = [0.0, 0.5, 0.0];
    m.add(&rock(br, c.body), Place::at(body));
    m.add(
        &rock([br[0] * 0.65, br[1] * 0.55, 0.1], c.belly),
        Place::at([0.0, 0.46, -br[2] * 0.7]),
    );
    let r = 0.19 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.05);
    let head = [0.0, body[1] + br[1] + r * 0.5, -0.07];
    m.add(&rock([r, r * 0.9, r * 0.9], c.body), Place::at(head));
    let fist = mix(c.body, c.accent, 0.3);
    // Great shoulders and long arms, or arms of stacked stones, or short ones.
    let arms = cut(3, 1);
    for side in [-1.0f32, 1.0] {
        if arms == 1 {
            m.add(
                &rock([0.19, 0.17, 0.18], mix(c.body, c.accent, 0.5)),
                Place::at([side * (br[0] + 0.08), 0.74, 0.0]),
            );
        } else if arms == 2 {
            for k in 0..3 {
                let k = k as f32;
                m.add(
                    &rock(
                        [0.12 - 0.01 * k, 0.08, 0.12 - 0.01 * k],
                        pale(fist, 0.2 * k),
                    ),
                    Place::at([side * (br[0] + 0.12 + 0.05 * k), 0.68 - 0.14 * k, -0.03]),
                );
            }
        }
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
    mouth(
        m,
        c,
        [0.0, head[1] - r * 0.32, head[2] - r * 0.84],
        r * 1.1,
        r * 0.37,
        r,
    );
    if cut(4, 1) != 2 && cut(4, 1) != 3 {
        // Moss on its shoulders and its head, and a sprig growing there.
        let moss = mix(c.accent, hex("#7cc46a"), 0.6);
        for side in [-1.0f32, 1.0] {
            ell(
                m,
                [0.15, 0.07, 0.15],
                moss,
                [side * (br[0] - 0.05), body[1] + br[1] * 0.66, 0.0],
            );
        }
        ell(
            m,
            [r * 0.72, r * 0.3, r * 0.7],
            moss,
            [0.0, head[1] + r * 0.72, head[2] + 0.02],
        );
        for side in [-1.0f32, 1.0] {
            m.add(
                &petal(0.13, 0.045, moss),
                Place::at([0.0, head[1] + r * 0.92, head[2]]).rot([0.0, 0.0, side * 34.0]),
            );
        }
    }
    Frame {
        head,
        head_r: [r, r * 0.9, r * 0.9],
        body,
        body_r: br,
        tail: [0.0, 0.4, br[2]],
        eyes: [head[1] + r * 0.12, r * 0.48, head[2] - r * 0.8, r * 0.18],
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
    let body = [0.0, y, 0.0];
    ell(
        m,
        [br[0] * 0.6, br[1] * 0.42, 0.08],
        c.belly,
        [0.0, y - 0.09, -br[2] * 0.76],
    );
    let my = y - 0.05;
    mouth(m, c, [0.0, my, front(body, br, 0.0, my)], 0.26, 0.08, br[0]);
    let crown = [0.0, y + br[1] - 0.02, 0.0];
    let mut top = Mesh::default();
    let n = 5 + 2 * grow as usize;
    for k in 0..n {
        let turn = k as f32 / n as f32 * 360.0;
        top.add(
            &petal(0.36 + 0.05 * grow, 0.075, c.accent),
            Place::at(crown).rot([-46.0, turn, 0.0]),
        );
    }
    // Two arms, each a stem and its leaf, held out for a hug.
    for side in [-1.0f32, 1.0] {
        let path = curve(
            [side * 0.25, y, -0.04],
            [side * 0.38, y - 0.02, -0.08],
            [side * (0.42 + 0.03 * grow), y + 0.1 + 0.03 * grow, -0.12],
            8,
        );
        limb(m, &path, 0.035, 0.022, c.body);
        m.add(
            &petal(0.19 + 0.04 * grow, 0.075, c.accent),
            Place::at(path[7]).rot([-14.0, 0.0, side * -38.0]),
        );
    }
    parts.push(Part::moving("leaves", crown, top, Anim::Sway, 0.2, 1.4));
    Frame {
        head: [0.0, y, 0.0],
        head_r: br,
        body: [0.0, y, 0.0],
        body_r: br,
        tail: [0.0, y, br[2]],
        eyes: [y + 0.07, 0.13, front(body, br, 0.13, y + 0.07), 0.05],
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
    // A smile from ear to ear.
    mouth(m, c, [0.0, 0.33, -0.345], 0.3, 0.15, 0.27);
    // Round spots on its back; a leaf there, once grown.
    let spot = pale(c.accent, 0.1);
    for (x, z, s) in [
        (0.0f32, 0.02f32, 0.06f32),
        (0.15, 0.06, 0.05),
        (-0.15, 0.06, 0.05),
        (0.08, 0.2, 0.045),
        (-0.08, 0.2, 0.045),
        (0.24, 0.14, 0.035),
        (-0.24, 0.14, 0.035),
    ] {
        let top = (1.0 - (x / br[0]).powi(2) - (z / br[2]).powi(2))
            .max(0.05)
            .sqrt();
        ell(
            m,
            [s, s * 0.42, s],
            spot,
            [x, body[1] + br[1] * top * 0.96, body[2] + z],
        );
    }
    if tier() >= 2 {
        for side in [-1.0f32, 0.0, 1.0] {
            m.add(
                &petal(0.18 + 0.03 * f32::from(tier()), 0.07, c.accent),
                Place::at([side * 0.05, 0.4, 0.14]).rot([40.0, 0.0, side * -38.0]),
            );
        }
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
        eyes: [0.5, 0.15, -0.255, 0.054],
        shadow: 0.46,
    }
}

/// A floating spirit: a round head trailing off in a wisp, two small hands, motes of
/// light around it.
fn wisp(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let r = 0.26 + 0.04 * f.head;
    let head = [0.0, 0.7, 0.0];
    m.add(&Mesh::sphere(r, c.body, SEG), Place::at(head));
    // Two small hands, floating beside it.
    for side in [-1.0f32, 1.0] {
        let hand = [side * (r + 0.09), head[1] - r * 0.62, -0.14];
        ell(m, [0.062, 0.07, 0.055], pale(c.body, 0.3), hand);
        ell(
            m,
            [0.022, 0.034, 0.024],
            pale(c.body, 0.3),
            [hand[0] - side * 0.045, hand[1] + 0.035, hand[2] - 0.02],
        );
    }
    // Under it: a skirt of petals, a sheet, a ball of fluff, ribbons, or one long drop.
    let grown = f32::from(tier());
    match cut(5, 1) {
        0 => {
            for k in 0..9 {
                let a = std::f32::consts::TAU * k as f32 / 9.0;
                m.add(
                    &petal(
                        0.26 + 0.04 * grown,
                        0.1,
                        if k % 2 == 0 { c.belly } else { c.body },
                    ),
                    Place::at([a.cos() * r * 0.6, head[1] - r * 0.5, a.sin() * r * 0.6]).rot([
                        180.0 - a.sin() * 22.0,
                        0.0,
                        -a.cos() * 22.0,
                    ]),
                );
            }
        }
        1 => {
            // A sheet, its hem in scallops.
            let long = 0.36 + 0.03 * grown;
            let path = [
                [0.0, head[1] + r * 0.1, 0.0],
                [0.0, head[1] - long * 0.5, 0.0],
                [0.0, head[1] - long, 0.0],
            ];
            let (from, to) = (c.body, c.belly);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * (0.97 + 0.12 * t),
                    move |t| mix(from, to, t * t),
                    18,
                ),
                Place::at([0.0; 3]),
            );
            for k in 0..10 {
                let a = std::f32::consts::TAU * k as f32 / 10.0;
                ball(
                    m,
                    r * 0.34,
                    if k % 2 == 0 {
                        c.belly
                    } else {
                        pale(c.accent, 0.2)
                    },
                    [a.cos() * r * 0.8, head[1] - long, a.sin() * r * 0.8],
                );
            }
        }
        2 => {
            // Fluff, in two rows of puffs.
            for (row, n, wide) in [(0.0f32, 9, 0.95f32), (1.0, 7, 0.62)] {
                for k in 0..n {
                    let a = std::f32::consts::TAU * (k as f32 + row * 0.5) / n as f32;
                    ball(
                        m,
                        r * (0.46 - 0.06 * row),
                        if row == 0.0 { c.belly } else { c.accent },
                        [
                            a.cos() * r * wide,
                            head[1] - r * (0.62 + 0.52 * row),
                            a.sin() * r * wide,
                        ],
                    );
                }
            }
        }
        3 => {
            // Long ribbons that wave.
            let mut ribbons = Mesh::default();
            for k in 0..7 {
                let a = std::f32::consts::TAU * k as f32 / 7.0 + 0.2;
                let path: Vec<V3> = (0..=12)
                    .map(|j| {
                        let s = j as f32 / 12.0;
                        let wide = r * (0.7 + 0.6 * s) + 0.05 * (s * 9.0 + a).sin();
                        [a.cos() * wide, -r * 0.5 - 0.42 * s, a.sin() * wide]
                    })
                    .collect();
                let color = if k % 2 == 0 { c.accent } else { c.belly };
                limb(&mut ribbons, &path, 0.045, 0.02, color);
                ball(&mut ribbons, 0.04, pale(color, 0.4), path[12]);
            }
            let ribbons = Mesh::default().with(&ribbons, Place::at(head));
            parts.push(Part::moving("ribbons", head, ribbons, Anim::Sway, 0.2, 0.8));
        }
        _ => {
            // A drop turned upside down, ringed.
            let path: Vec<V3> = (0..=14)
                .map(|j| [0.0, head[1] - (r + 0.4) * j as f32 / 14.0, 0.0])
                .collect();
            let (from, to) = (c.body, c.accent);
            m.add(
                &Mesh::tube(
                    &path,
                    |t| r * (1.0 - t * t).max(0.0) + 0.012,
                    move |t| mix(from, to, t),
                    16,
                ),
                Place::at([0.0; 3]),
            );
            for (k, wide) in [(0.0f32, 1.45f32), (1.0, 1.05)] {
                let ring: Vec<V3> = (0..=24)
                    .map(|j| {
                        let a = std::f32::consts::TAU * j as f32 / 24.0;
                        [
                            a.cos() * r * wide,
                            head[1] - r * (0.85 + 0.45 * k),
                            a.sin() * r * wide,
                        ]
                    })
                    .collect();
                limb(m, &ring, 0.024, 0.024, c.belly);
            }
        }
    }
    let my = head[1] - r * 0.24;
    mouth(m, c, [0.0, my, front(head, [r; 3], 0.0, my)], r, r * 0.3, r);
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
        eyes: [
            head[1] + r * 0.14,
            r * 0.46,
            front(head, [r; 3], r * 0.46, head[1] + r * 0.14),
            r * 0.19,
        ],
        shadow: 0.24,
    }
}

/// On four legs, a long neck and tail, horns, spikes along its back and bat wings.
fn dragon(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let leg = 0.22 + 0.08 * f.legs.clamp(0.0, 1.4) - young(0.07);
    let long = f.long.clamp(0.0, 1.4) - young(0.8);
    let br = [0.22, 0.21, 0.32 + 0.06 * long];
    let by = leg + br[1] * 0.85;
    let body = [0.0, by, 0.08];
    // A great chest, a lean waist, strong haunches.
    let (fore, back) = (0.08 - br[2] * 0.68, 0.08 + br[2] * 0.72);
    ell(m, [0.21, 0.23, 0.21], c.body, [0.0, by + 0.03, fore + 0.02]);
    ell(m, [0.175, 0.175, br[2] * 0.8], c.body, [0.0, by, 0.1]);
    ell(m, [0.19, 0.19, 0.18], c.body, [0.0, by, back]);
    strong_legs(m, c, by, leg, fore, back);
    // A pale breast.
    ell(m, [0.15, 0.19, 0.12], c.belly, [0.0, by + 0.02, fore - 0.1]);
    let r = 0.17 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.075);
    let head = [0.0, by + 0.42 - young(0.04), -br[2] - 0.04 + young(0.05)];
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
    let eyes = heads::head(m, c, head, r, 0.4 + f.snout * 0.5);
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::cone(
                0.036,
                0.1 + 0.07 * grow,
                pale(c.accent, 0.3),
                hex("#fff4dc"),
                8,
            ),
            Place::at([side * r * 0.45, head[1] + r * 0.8, head[2] + r * 0.2]).rot([
                30.0,
                0.0,
                side * -20.0,
            ]),
        );
    }
    // Soft leaves from the nape to the tail.
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let z = -br[2] * 0.62 + t * (br[2] * 1.55);
        let y = by + 0.19 + 0.1 * (1.0 - t * 2.6).max(0.0) - 0.03 * t;
        m.add(
            &petal(0.13 + 0.03 * grow - 0.05 * t, 0.045, c.accent),
            Place::at([0.0, y, z]).rot([44.0, 0.0, 0.0]),
        );
    }
    // Wings, greater at each stage.
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.6, by + br[1] * 0.7, body[2] - 0.05];
        let span = 0.3 + 0.24 * grow;
        let wing = bat_wing(
            side,
            base,
            span,
            mix(c.accent, c.body, 0.15),
            deep(c.body, 0.21),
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
    let mut t = Mesh::tube(&path, |s| 0.11 * (1.0 - s) + 0.02, |_| c.body, 8);
    t.add(
        &petal(0.24, 0.09, deep(c.accent, 0.14)),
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
    // Plated, peaked, smooth with a spiral, or in steps.
    let kind = cut(4, 1);
    let sr = [
        sr[0] * [1.0, 0.92, 1.05, 1.0][kind],
        sr[1] * [1.0, 1.4, 0.92, 1.15][kind],
        sr[2] * [1.0, 0.92, 1.0, 1.05][kind],
    ];
    match kind {
        1 => {
            m.add(
                &Mesh::cone(sr[0] * 1.02, sr[1] * 1.12, c.body, pale(c.accent, 0.2), 9).faceted(),
                Place::at([shell[0], shell[1] - 0.08, shell[2]]),
            );
            m.add(
                &Mesh::ellipsoid([sr[0], sr[1] * 0.45, sr[2]], c.body, 11).faceted(),
                Place::at(shell),
            );
        }
        2 => {
            m.add(&Mesh::ellipsoid(sr, c.body, 22), Place::at(shell));
            let path: Vec<V3> = (0..=44)
                .map(|k| {
                    let t = k as f32 / 44.0;
                    let a = t * std::f32::consts::TAU * 2.4;
                    let q = t * 0.92;
                    [
                        shell[0] + a.cos() * sr[0] * q,
                        shell[1] + sr[1] * (1.0 - q * q).sqrt(),
                        shell[2] + a.sin() * sr[2] * q,
                    ]
                })
                .collect();
            limb(m, &path, 0.034, 0.024, c.accent);
        }
        3 => {
            for k in 0..4 {
                let k = k as f32;
                let w = 1.0 - 0.2 * k;
                m.add(
                    &Mesh::frustum(
                        sr[0] * w,
                        sr[0] * (w - 0.08),
                        sr[1] * 0.34,
                        mix(c.body, c.accent, 0.22 * k),
                        mix(c.body, c.accent, 0.22 * k),
                        12,
                    )
                    .faceted(),
                    Place::at([shell[0], shell[1] - 0.08 + sr[1] * 0.33 * k, shell[2]]),
                );
            }
        }
        _ => m.add(&Mesh::ellipsoid(sr, c.body, 11).faceted(), Place::at(shell)),
    }
    ell(
        m,
        [sr[0] * 1.07, 0.06, sr[2] * 1.07],
        c.belly,
        [0.0, 0.17, 0.04],
    );
    // Plates on the shell.
    let plate = mix(c.body, c.accent, 0.45);
    if kind == 0 {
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
    }
    for x in [-0.24f32, 0.24] {
        for z in [-0.2f32, 0.26] {
            ell(m, [0.09, 0.1 + 0.03 * f.legs, 0.09], skin, [x, 0.1, z]);
            claws(m, [x, 0.035, z - 0.08], 0.06, false);
        }
    }
    let r = 0.16 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.065);
    let head = [0.0, 0.36 + young(0.03), -sr[2] - r * 0.45];
    ell(m, [0.09, 0.08, 0.14], skin, [0.0, 0.27, -sr[2] + 0.04]);
    let hide = Colors { body: skin, ..c };
    let eyes = heads::head(m, hide, head, r, f.snout * 0.4);
    // Crystals growing on its shell, once grown.
    if tier() >= 2 && kind == 0 {
        let big = 0.7 + 0.2 * f32::from(tier());
        for (x, z, long) in [
            (0.0f32, 0.0f32, 0.17f32),
            (0.1, 0.1, 0.12),
            (-0.1, 0.1, 0.12),
            (0.07, -0.1, 0.1),
            (-0.07, -0.1, 0.1),
        ] {
            m.add(
                &Mesh::cone(0.05, long * big, c.accent, pale(c.accent, 0.6), 6).faceted(),
                Place::at([x, shell[1] + sr[1] * 0.9, shell[2] + z]).rot([
                    z * 160.0,
                    0.0,
                    -x * 200.0,
                ]),
            );
        }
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

/// The two panes of a butterfly's wing on one side: round, with long tails, in leaves, in
/// a shell, or in crescents; painted with an eye, bands, dots or veins.
fn painted_wing(side: f32, big: f32, c: Colors, spot: Rgba) -> Mesh {
    let mut wing = Mesh::default();
    let edge = deep(c.accent, 0.35);
    let under = mix(c.accent, c.body, 0.4);
    // One pane: where it is, how wide and high, how tilted, its colour.
    let panes: &[(f32, f32, f32, f32, f32, Rgba)] = &match cut(5, 1) {
        0 => vec![
            (0.36, 0.84, 0.3, 0.2, 34.0, c.accent),
            (0.29, 0.44, 0.19, 0.2, -34.0, under),
        ],
        1 => vec![
            (0.4, 0.86, 0.36, 0.13, 38.0, c.accent),
            (0.24, 0.48, 0.13, 0.17, -20.0, under),
            (0.3, 0.2, 0.05, 0.22, 14.0, under),
        ],
        2 => vec![
            (0.3, 0.98, 0.3, 0.085, 58.0, c.accent),
            (0.4, 0.76, 0.33, 0.085, 22.0, under),
            (0.37, 0.52, 0.3, 0.08, -12.0, c.accent),
            (0.26, 0.34, 0.25, 0.075, -48.0, under),
        ],
        3 => vec![
            (0.36, 0.62, 0.32, 0.36, 0.0, c.accent),
            (0.2, 0.28, 0.1, 0.1, 0.0, under),
        ],
        _ => vec![
            (0.3, 1.0, 0.2, 0.22, 20.0, c.accent),
            (0.46, 0.68, 0.19, 0.19, 0.0, under),
            (0.3, 0.38, 0.17, 0.17, 0.0, c.accent),
        ],
    };
    let drawing = (cut(5, 1) + cut(4, 5)) % 4;
    for (x, y, w, h, tilt, fill) in panes.iter().copied() {
        let o = [side * x * big, 0.62 + (y - 0.62) * big, 0.125];
        let (w, h) = (w * big, h * big);
        let turn = (side * tilt).to_radians();
        let at = |u: f32, v: f32| {
            let (u, v) = (side * u * w, v * h);
            [
                o[0] + u * turn.cos() - v * turn.sin(),
                o[1] + u * turn.sin() + v * turn.cos(),
                o[2],
            ]
        };
        let mut layer = |u: f32, v: f32, rw: f32, rh: f32, thick: f32, color: Rgba| {
            wing.add(
                &Mesh::ellipsoid([rw, rh, thick], color, if rw < 0.1 { 8 } else { 13 }),
                Place::at(at(u, v)).rot([0.0, 0.0, side * tilt]),
            );
        };
        layer(0.0, 0.0, w, h, 0.012, edge);
        layer(0.0, 0.0, w * 0.86, h * 0.86, 0.0145, fill);
        match drawing {
            // An eye.
            0 => {
                layer(0.0, 0.0, w * 0.56, h * 0.56, 0.019, pale(fill, 0.4));
                layer(0.0, 0.0, w * 0.22, w.min(h) * 0.3, 0.026, spot);
            }
            // Bands across it.
            1 => {
                for u in [-0.42f32, 0.02, 0.44] {
                    let v = (1.0 - u * u).sqrt() * 0.76;
                    layer(u, 0.0, w * 0.11, h * v, 0.022, pale(fill, 0.55));
                }
            }
            // Dots around its edge.
            2 => {
                for k in 0..7 {
                    let a = std::f32::consts::TAU * k as f32 / 7.0;
                    let s = w.min(h) * 0.15;
                    layer(a.cos() * 0.64, a.sin() * 0.64, s, s, 0.024, spot);
                }
                layer(0.0, 0.0, w * 0.3, h * 0.3, 0.022, deep(fill, 0.3));
            }
            // Dark at the tip, a pale heart, a moon.
            _ => {
                layer(0.38, 0.0, w * 0.46, h * 0.66, 0.019, edge);
                layer(0.46, 0.0, w * 0.2, h * 0.26, 0.026, spot);
                layer(-0.4, 0.0, w * 0.34, h * 0.42, 0.022, pale(fill, 0.5));
            }
        }
    }
    wing
}

/// A butterfly: a fluffy body, four big painted wings, feathered antennae.
fn moth(look: &Look, c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let body = [0.0, 0.55, 0.05];
    ell(m, [0.13, 0.22, 0.13], c.body, body);
    // A collar of down.
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        ball(
            m,
            0.065,
            pale(c.belly, 0.4),
            [a.cos() * 0.1, 0.71, 0.03 + a.sin() * 0.1],
        );
    }
    let r = 0.17 + young(0.02);
    let head = [0.0, 0.86, -0.03];
    let eyes = heads::head(m, c, head, r, 0.0);
    // Big wings, painted: each species its own cut and its own drawing.
    let spot = glow(pale(mix(c.belly, light_of(look.element), 0.35), 0.2));
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * 0.08, 0.62, 0.1];
        let wing = painted_wing(side, 1.0 + 0.16 * grow, c, spot);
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
            &petal(0.12, 0.04, c.belly),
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
        eyes,
        shadow: 0.26,
    }
}

/// A tuft on the head of the ones with nothing there.
fn tuft(f: &Frame, c: Colors, m: &mut Mesh) {
    for (k, tilt) in [(-1.0f32, 30.0f32), (0.0, 0.0), (1.0, -30.0)] {
        m.add(
            &petal(0.15 - k.abs() * 0.03, 0.045, c.accent),
            Place::at([k * 0.03, f.top() - 0.03, f.head[2]]).rot([-14.0, 0.0, tilt]),
        );
    }
}

/// What its body is covered with, by its rank: smooth, woolly, in bands of armour, in
/// scales, in long hair, in spines or in knobs. Not on the ones cut in other ways.
fn pelt(plan: Plan, f: &Frame, c: Colors, m: &mut Mesh) {
    if !matches!(
        plan,
        Plan::Beast
            | Plan::Biped
            | Plan::LongNeck
            | Plan::Dragon
            | Plan::Hopper
            | Plan::Penguin
            | Plan::Seal
            | Plan::Bug
            | Plan::Bat
            | Plan::Frog
            | Plan::Crab
    ) {
        return;
    }
    let (o, br) = (f.body, f.body_r);
    let upright = matches!(plan, Plan::Biped | Plan::Hopper | Plan::Penguin | Plan::Bat);
    // Points all over its back and its sides, in a spiral; never on its belly.
    let over = |n: usize, low: f32| -> Vec<V3> {
        (0..n)
            .map(|k| {
                let a = k as f32 * 2.399_963;
                let v = 1.0 - 2.0 * (k as f32 + 0.5) / n as f32;
                let w = (1.0 - v * v).sqrt();
                [a.cos() * w, v, a.sin() * w]
            })
            .filter(|d| {
                if upright {
                    d[2] > -0.25 && d[1] > -0.75
                } else {
                    d[1] > low && d[2] > -0.8
                }
            })
            .collect()
    };
    let on = |d: V3, k: f32| [0, 1, 2].map(|i| o[i] + d[i] * br[i] * k);
    // Turned the way it grows: outward, leaning back.
    let lean = |d: V3| {
        let tilt = (d[1] * 0.8).clamp(-1.0, 1.0).acos().to_degrees();
        [tilt, d[0].atan2(d[2] + 0.35).to_degrees(), 0.0]
    };
    let size = br[0].min(br[1]);
    let tone = |k: usize, a: Rgba, b: Rgba| if k % 2 == 0 { a } else { b };
    match cut(7, 1) {
        1 => {
            let wool = pale(c.belly, 0.25);
            for (k, d) in over(46, -0.35).into_iter().enumerate() {
                let s = size * (0.34 + 0.07 * (k % 3) as f32);
                ball(m, s, tone(k, wool, mix(wool, c.body, 0.18)), on(d, 0.98));
            }
        }
        2 => {
            // Bands around it, like an armadillo's, each a little out of the last.
            for k in 0..5 {
                let t = -0.62 + 0.31 * k as f32;
                let w = (1.0 - t * t).sqrt() * 1.13;
                let color = tone(k, c.accent, mix(c.accent, c.body, 0.5));
                let (at, radii) = if upright {
                    (
                        [o[0], o[1] + t * br[1], o[2] + br[2] * 0.2],
                        [br[0] * w, br[1] * 0.19, br[2] * w * 0.95],
                    )
                } else {
                    (
                        [o[0], o[1] + br[1] * 0.12, o[2] + t * br[2]],
                        [br[0] * w, br[1] * w, br[2] * 0.19],
                    )
                };
                ell(m, radii, color, at);
            }
        }
        3 => {
            for (k, d) in over(84, -0.2).into_iter().enumerate() {
                let scale = petal(
                    size * 0.86,
                    size * 0.42,
                    tone(k, c.accent, pale(c.accent, 0.3)),
                );
                m.add(
                    &scale,
                    Place::at(on(d, 0.96)).rot(lean([d[0], d[1] * 0.4, d[2]])),
                );
            }
        }
        4 => {
            // Long hair, hanging nearly to the ground.
            let n = 18;
            for k in 0..n {
                let a = std::f32::consts::TAU * (k as f32 + 0.5) / n as f32;
                if a.sin() < -0.72 {
                    continue;
                }
                let long = (o[1] - 0.05).min(0.46);
                let color = tone(k, c.accent, mix(c.accent, c.body, 0.45));
                m.add(
                    &petal(long, 0.07, color),
                    Place::at([
                        o[0] + a.cos() * br[0] * 0.98,
                        o[1] + br[1] * 0.25,
                        o[2] + a.sin() * br[2] * 0.95,
                    ])
                    .rot([180.0 - a.sin() * 16.0, 0.0, -a.cos() * 16.0]),
                );
            }
        }
        5 => {
            for (k, d) in over(40, 0.0).into_iter().enumerate() {
                let long = size * (0.62 + 0.2 * (k % 2) as f32);
                m.add(
                    &Mesh::cone(size * 0.17, long, c.accent, pale(c.accent, 0.6), 6),
                    Place::at(on(d, 0.9)).rot(lean(d)),
                );
            }
        }
        6 => {
            let stone = mix(c.accent, c.belly, 0.25);
            for (k, d) in over(26, 0.05).into_iter().enumerate() {
                let s = size * (0.2 + 0.09 * (k % 3) as f32);
                m.add(
                    &Mesh::ellipsoid([s, s * 0.8, s], tone(k, stone, c.accent), 6).faceted(),
                    Place::at(on(d, 0.98)),
                );
            }
        }
        _ => {}
    }
}

/// The coat of a species, painted on its body: ten ways, from plain to frosted.
fn coat(kind: u8, f: &Frame, c: Colors, m: &mut Mesh) {
    let (lo, hi) = m
        .positions
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let tall = (hi - lo).max(0.1);
    let soft = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let dark = deep(c.accent, 0.12);
    let [ey, spread, ez, size] = f.eyes;
    for i in 0..m.positions.len() {
        let (p, n, now) = (m.positions[i], m.normals[i], m.colors[i]);
        // Only its own colour: not its belly, its nose, its claws.
        let own = (0..3).map(|k| (now[k] - c.body[k]).abs()).sum::<f32>() < 0.2;
        if !own {
            continue;
        }
        let up = (p[1] - lo) / tall;
        let (to, k) = match kind {
            // Stripes across its back and its cheeks.
            2 => {
                let wave = ((p[2] + p[0].abs() * 0.7) * 30.0 + p[1] * 9.0).sin();
                (dark, soft(0.2, 0.6, wave) * soft(-0.5, 0.1, n[1] + 0.2))
            }
            // Socks.
            3 => (dark, 1.0 - soft(0.16, 0.24, up)),
            // A mask over its eyes.
            4 => {
                let near = [-1.0f32, 1.0]
                    .into_iter()
                    .map(|s| {
                        let (dx, dy) = (p[0] - s * spread, p[1] - ey);
                        let dz = (p[2] - ez) * 0.6;
                        (dx * dx * 0.55 + dy * dy + dz * dz).sqrt()
                    })
                    .fold(f32::MAX, f32::min);
                (dark, 1.0 - soft(size * 1.9, size * 2.7, near))
            }
            // A saddle on its back.
            5 => {
                let behind = soft(f.head[2] - 0.02, f.head[2] + 0.12, p[2]);
                (dark, soft(0.05, 0.4, n[1]) * behind.max(0.35))
            }
            // One colour turning into the other, from the ground up.
            6 => (c.accent, 1.0 - soft(0.0, 0.62, up)),
            // Half and half.
            7 => (c.accent, soft(-0.015, 0.015, p[0])),
            // Rings all the way up.
            8 => (dark, soft(0.1, 0.5, (up * 27.0).sin())),
            // Frosted on top, like a hill in winter.
            9 => (pale(c.belly, 0.6), soft(0.35, 0.75, n[1])),
            _ => continue,
        };
        m.colors[i] = mix(now, to, k * 0.92);
    }
}

/// Round spots over its body.
fn spots(f: &Frame, c: Colors, m: &mut Mesh) {
    let (o, r) = (f.body, f.body_r);
    for k in 0..13 {
        let a = k as f32 * 2.399_963;
        let b = -0.3 + 1.6 * (k as f32 + 0.5) / 13.0;
        let d = [a.cos() * b.cos(), b.sin(), a.sin() * b.cos()];
        let s = 0.035 + 0.012 * ((k * 5) % 3) as f32;
        m.add(
            &Mesh::ellipsoid([s, s, s * 0.35], mix(c.accent, c.belly, 0.15), 10),
            Place::at([
                o[0] + d[0] * r[0] * 0.99,
                o[1] + d[1] * r[1] * 0.99,
                o[2] + d[2] * r[2] * 0.99,
            ])
            .rot([b.to_degrees() * d[2].signum(), 90.0 - a.to_degrees(), 0.0]),
        );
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
                    &petal(0.19, 0.06, mix(c.accent, c.body, 0.2)),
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
        let inner = pale(mix(c.belly, hex("#ff9db0"), 0.45), 0.1);
        let ear = match look.ears {
            // Leaves.
            1 => Some(Mesh::default().with(
                &petal(0.27, 0.085, c.accent),
                Place::at(base).rot([6.0, 0.0, side * -44.0]),
            )),
            // Round ones, pink inside.
            2 => {
                let at = [base[0] + side * 0.03, base[1] + 0.06, base[2]];
                Some(
                    Mesh::default()
                        .with(
                            &Mesh::ellipsoid([0.09, 0.095, 0.045], c.body, 14),
                            Place::at(at),
                        )
                        .with(
                            &Mesh::ellipsoid([0.058, 0.062, 0.03], inner, 12),
                            Place::at([at[0], at[1], at[2] - 0.026]),
                        ),
                )
            }
            // Pointed ones, like a fox's.
            3 => {
                let turn = [4.0, 0.0, side * -24.0];
                Some(
                    Mesh::default()
                        .with(
                            &Mesh::cone(0.085, 0.22, c.body, deep(c.body, 0.3), 12),
                            Place::at(base).rot(turn).scale([1.0, 1.0, 0.55]),
                        )
                        .with(
                            &Mesh::cone(0.052, 0.15, inner, inner, 10),
                            Place::at([base[0], base[1] + 0.012, base[2] - 0.026])
                                .rot(turn)
                                .scale([1.0, 1.0, 0.5]),
                        ),
                )
            }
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
        2 => Some(petal(0.26 + 0.04 * grow, 0.07, accent)),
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

/// A wing of skin from the shoulder `base`: spars, and a skin between them, scalloped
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
            &petal(length, span * 0.13, colour),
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

/// Wings at the sides of the body, greater at each stage: a dragon's skin for fire, stone,
/// water and ice, feathers for the others.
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
                deep(c.body, 0.21),
            ),
            _ => feather_wing(side, base, span, color, c.accent),
        };
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.8));
    }
}

/// A soft pompon, at the end of a tail.
fn pompon(c: Colors) -> Mesh {
    let down = pale(c.belly, 0.3);
    let mut m = Mesh::sphere(0.1, down, 12);
    for k in 0..10 {
        let a = k as f32 * 2.399_963;
        let y = 1.0 - (k as f32 + 0.5) / 5.0;
        let s = (1.0 - y * y).sqrt();
        ball(
            &mut m,
            0.045,
            if k % 3 == 0 { c.accent } else { down },
            [a.cos() * s * 0.075, y * 0.075, a.sin() * s * 0.075],
        );
    }
    m
}

/// The tail: a koru curl, a pompon, a flame or a fin.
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
            &pompon(c),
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
            petal(length, w, mix(c.accent, hex("#4fae5a"), 0.4)),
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
                mix(c.body, hex("#b9c4d2"), 0.4),
                pale(c.accent, 0.4),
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
            petal(length, w * 1.1, mix(c.accent, hex("#3a9be0"), 0.35)),
            Anim::Sway,
        ),
        Element::Air => (petal(length, w, pale(c.accent, 0.25)), Anim::Sway),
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
        // A bolt, in three strokes.
        Element::Lightning => (
            Mesh::plate(
                &[
                    [-w * 0.5, 0.0],
                    [w * 0.05, length * 0.42],
                    [-w * 0.6, length * 0.4],
                    [w * 0.25, length],
                    [w * 0.1, length * 0.58],
                    [w * 0.7, length * 0.6],
                ],
                w * 0.3,
                glow(hex("#ffe83a")),
                glow(hex("#fffbd0")),
            ),
            Anim::Flicker,
        ),
        // A petal of night, a star at its tip.
        Element::Darkness => (
            petal(length, w, mix(c.accent, hex("#4a3a9a"), 0.6)).with(
                &Mesh::sphere(w * 0.2, glow(hex("#fff0b8")), 6),
                Place::at([0.0, length * 0.86, 0.0]),
            ),
            Anim::Sway,
        ),
        Element::Fairy => (
            petal(length, w, mix(c.accent, hex("#ff9ad0"), 0.45)),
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

/// A mane of `cut` 1 to 5, around `centre`, starting at `radius`.
fn mane(cut: usize, c: Colors, centre: V3, radius: f32, big: f32) -> Mesh {
    let mut m = Mesh::default();
    let warm = mix(c.accent, c.body, 0.2);
    let mut set = |mesh: &Mesh, a: f32, r: f32, z: f32| {
        let t = a.to_radians();
        m.add(
            mesh,
            Place::at([
                centre[0] + t.cos() * r,
                centre[1] + t.sin() * r,
                centre[2] + z,
            ])
            .rot([0.0, 0.0, a - 90.0]),
        );
    };
    match cut {
        1 => {
            for k in 0..15 {
                let s = (0.075 + 0.02 * (k % 2) as f32) * big;
                let color = if k % 2 == 0 { warm } else { pale(warm, 0.25) };
                let a = -48.0 + 276.0 * k as f32 / 14.0;
                set(&Mesh::sphere(s, color, 12), a, radius + 0.03, 0.0);
            }
        }
        2 => {
            for k in 0..9 {
                let long = (0.22 + 0.1 * (k % 2) as f32) * big;
                let spike = Mesh::cone(0.045, long, deep(warm, 0.1), pale(warm, 0.5), 7);
                set(&spike, 2.0 + 176.0 * k as f32 / 8.0, radius * 0.9, 0.0);
            }
        }
        3 => {
            for (row, long) in [(0usize, 0.17f32), (1, 0.12)] {
                let n = 12 + row;
                let color = if row == 0 { warm } else { pale(warm, 0.45) };
                for k in 0..n {
                    let a = 360.0 * k as f32 / n as f32 + 15.0 * row as f32;
                    set(
                        &petal(long * big, 0.06, color),
                        a,
                        radius * 0.95,
                        -0.05 * row as f32,
                    );
                }
            }
        }
        4 => {
            for k in 0..7 {
                let side = if k < 3 { 1.0 } else { -1.0 };
                let mut path = koru_path(0.07 * big, 1.1, 20);
                for p in &mut path {
                    p[0] *= side;
                }
                let lock = Mesh::tube(
                    &path,
                    |t| 0.034 * (1.0 - t * 0.4),
                    move |t| mix(pale(warm, 0.3), warm, t),
                    8,
                );
                set(&lock, -6.0 + 192.0 * k as f32 / 6.0, radius + 0.12, 0.0);
            }
        }
        _ => {
            for k in 0..3 {
                let long = (0.3 - 0.05 * k as f32) * big;
                for a in [24.0 - 27.0 * k as f32, 156.0 + 27.0 * k as f32] {
                    set(&petal(long, 0.055, warm), a, radius * 0.8, 0.0);
                }
            }
        }
    }
    m
}

/// The marks of an evolved form: a mane, great horns, a crown of light, an emblem on its back,
/// armour (three tails are drawn with the tail).
fn marks(look: &Look, f: &Frame, c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) {
    let big = 1.0 + 0.15 * grow;
    let (h, hr) = (f.head, f.head_r);
    if look.has(mark::MANE) {
        // Behind the head, framing it from its cheeks over its crown, the longest on
        // top, like a lion's mane or a crown of flames.
        let centre = [h[0], h[1] + hr[1] * 0.05, h[2] + hr[2] * 0.6];
        let radius = hr[0].max(hr[1]) * 0.8;
        // Its own cut: petals of its element, a fluffy ruff, spikes, two rows of leaves,
        // curled locks, or whiskers of fur on the cheeks only.
        let cut = usize::from(look.number % 6);
        let (mane, anim) = if cut == 0 {
            fan(
                look.element,
                c,
                centre,
                radius,
                0.2 * big,
                (-10.0, 190.0, 9),
            )
        } else {
            (mane(cut, c, centre, radius, big), Anim::Sway)
        };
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
        // A plant's emblem is a big pink flower.
        let (element, colors) = match look.element {
            Element::Plant => (
                Element::Fairy,
                Colors {
                    accent: hex("#ff86b4"),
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
        let root = pale(c.accent, 0.1);
        let tip = hex("#fff4e0");
        for side in [-1.0f32, 1.0] {
            let base = [
                h[0] + side * hr[0] * 0.42,
                f.top() - hr[1] * 0.2,
                h[2] - hr[2] * 0.1,
            ];
            // Four cuts: swept up, curled back, straight and high, short and forward.
            let (bend, end) = [
                ([0.24, 0.08, 0.1], [0.26, 0.36, 0.12]),
                ([0.2, 0.2, 0.16], [0.36, 0.0, 0.2]),
                ([0.04, 0.2, 0.06], [0.1, 0.42, 0.16]),
                ([0.2, 0.02, 0.0], [0.22, 0.18, -0.12]),
            ][usize::from(look.number % 4)];
            let to = |d: [f32; 3]| {
                [
                    base[0] + side * d[0] * big,
                    base[1] + d[1] * big,
                    base[2] + d[2] * big,
                ]
            };
            let path = curve(base, to(bend), to(end), 14);
            horns.add(
                &Mesh::tube(
                    &path,
                    move |t| 0.056 * big * (1.0 - t * 0.85),
                    move |t| {
                        // Rings along it.
                        let ring = if ((t * 7.0).fract()) < 0.18 {
                            0.25
                        } else {
                            0.0
                        };
                        deep(mix(root, tip, t), ring)
                    },
                    8,
                ),
                Place::at([0.0; 3]),
            );
        }
        m.add(&horns, Place::at([0.0; 3]));
    }
    if look.has(mark::HALO) {
        // A crown of light floating around the top of its head, turning slowly.
        let centre = [h[0], f.top() + 0.05, h[2]];
        let radius = hr[0].max(0.12) * 1.15;
        let light = light_of(look.element);
        let mut halo = Mesh::default();
        // Drops of light, one plain ring, a ring of pearls, or a wreath of leaves.
        let kind = look.number % 4;
        if kind != 0 {
            let ring: Vec<V3> = (0..=30)
                .map(|k| {
                    let a = k as f32 / 30.0 * std::f32::consts::TAU;
                    [a.cos() * radius, 0.0, a.sin() * radius]
                })
                .collect();
            let thick = [0.0, 0.028, 0.01, 0.012][usize::from(kind)];
            limb(&mut halo, &ring, thick, thick, light);
            for (k, p) in ring.iter().take(30).enumerate() {
                if kind == 2 && k % 3 == 0 {
                    ball(&mut halo, 0.032, pale(light, 0.5), *p);
                } else if kind == 3 && k % 2 == 0 {
                    let a = k as f32 / 30.0 * 360.0;
                    halo.add(
                        &petal(0.1, 0.03, light),
                        Place::at(*p).rot([0.0, -a, if k % 4 == 0 { 50.0 } else { -50.0 }]),
                    );
                }
            }
        }
        let n = if kind == 0 { 9 } else { 0 };
        for k in 0..n {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let long = 0.11 + 0.04 * ((k * 4) % 3) as f32;
            halo.add(
                &petal(long, 0.034, light),
                Place::at([a.cos() * radius, 0.0, a.sin() * radius]).rot([
                    a.sin() * 24.0,
                    0.0,
                    -a.cos() * 24.0,
                ]),
            );
            let b = a + 0.5 / n as f32 * std::f32::consts::TAU;
            ball(
                &mut halo,
                0.02,
                pale(light, 0.4),
                [b.cos() * radius, 0.03, b.sin() * radius],
            );
        }
        let halo = Mesh::default().with(&halo, Place::at(centre).rot([-12.0, 0.0, 0.0]));
        parts.push(Part::moving("halo", centre, halo, Anim::Spin, 0.0, 0.3));
    }
    if look.has(mark::ARMOUR) {
        // Round plates on the shoulders, each with a stud, and a breastplate.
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
            ball(
                m,
                0.032 * big,
                c.accent,
                [at[0] + side * br[0] * 0.16, at[1] + br[1] * 0.2, at[2]],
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
