//! The 483 species of the world beyond the ten drawn by hand: 493 in all. Each one is
//! built from its number, always the same: its element, its shape and features, its
//! colours, its names at the three stages, where it lives, its statistics and moves.
//! The engines draw it from its [`Look`]; the texts describe it in three languages.
//!
//! Each line evolves its own way ([`Kin::stages`]): the body changes plan (a fish becomes
//! a serpent then a dragon, a grub a moth, a sprout a tree golem…), its proportions grow
//! up and it gains what marks its kind (wings, horns, a shell, a mane of flames…), in an
//! order and a direction of its own.

use std::sync::OnceLock;

use crate::data::{Element, ItemId, MoveId, PlaceId, Rarity, Species, SpeciesId, Stats};

/// How many species are built here (the others are drawn by hand).
pub const COUNT: u16 = 483;

/// The shape of a species, for the engines to draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// 0 round, 1 egg, 2 rock, 3 floating, 4 puff, 5 low, 6 bird, 7 long.
    pub body: u8,
    /// 0 none, 1 leaves, 2 round, 3 pointed.
    pub ears: u8,
    /// 0 none, 1 koru, 2 fluffy, 3 flame, 4 fin.
    pub tail: u8,
    /// On the head: 0 none, 1 horn, 2 leaf, 3 flame, 4 crystal, 5 antennae.
    pub crest: u8,
    /// 0 none, 1 small, 2 big.
    pub wings: u8,
    /// On the back: 0 none, 1 spikes, 2 shell, 3 moss.
    pub back: u8,
    /// 0 plain, 1 spots, 2 stripes.
    pub pattern: u8,
    /// Body, belly and accent, as `#rrggbb`.
    pub colors: [&'static str; 3],
    /// The plan of its body, what tells it apart at a glance (see [`Plan`]).
    pub plan: Plan,
    /// Its proportions, read two bits at a time: the size of the head, the length of the
    /// legs, how long the body is, how long the snout is.
    pub form: u8,
    /// The marks of its evolution, one bit each (see [`mark`]): a mane, great horns, a
    /// halo, an emblem on its back, three tails, armour. None when it hatches.
    pub marks: u8,
    /// Its element, for the style of its marks (a mane of leaves, of flames…).
    pub element: Element,
}

/// The marks an evolved form wears, what makes it striking: one bit each in
/// [`Look::marks`].
pub mod mark {
    /// A mane or a collar of its element around the head.
    pub const MANE: u8 = 1;
    /// Two great curved horns.
    pub const HORNS: u8 = 2;
    /// A ring of light floating above the head.
    pub const HALO: u8 = 4;
    /// A great emblem of its element on its back: a flower, a flame, crystals, fins…
    pub const EMBLEM: u8 = 8;
    /// Three tails instead of one.
    pub const TAILS: u8 = 16;
    /// Armour: shoulder plates and a breastplate.
    pub const ARMOUR: u8 = 32;
    pub const ALL: [u8; 6] = [MANE, HORNS, HALO, EMBLEM, TAILS, ARMOUR];
}

impl Look {
    /// Whether it wears a mark.
    pub fn has(&self, mark: u8) -> bool {
        self.marks & mark != 0
    }
}

/// Whether a body of this plan, with this look, can wear a mark.
fn can_wear(plan: Plan, look: &Look, m: u8) -> bool {
    use Plan::*;
    match m {
        mark::MANE => !matches!(plan, Moth | Jelly | Fish | Bug | Sprout),
        mark::HORNS => !matches!(plan, Jelly | Sprout),
        mark::EMBLEM => plan != Moth,
        mark::TAILS => plan.wears().tail && look.tail != 0,
        mark::ARMOUR => matches!(
            plan,
            Beast | Biped | Golem | Dragon | Crab | Turtle | Frog | Serpent | Blob | Bird
        ),
        _ => true,
    }
}

/// The plan of a body: a blob, a beast on four legs, a fish…
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plan {
    Blob,
    Beast,
    Biped,
    Bird,
    Fish,
    Serpent,
    Bug,
    Crab,
    Jelly,
    Golem,
    Sprout,
    Frog,
    Wisp,
    Dragon,
    Turtle,
    Moth,
}

impl Plan {
    pub const ALL: [Plan; 16] = [
        Plan::Blob,
        Plan::Beast,
        Plan::Biped,
        Plan::Bird,
        Plan::Fish,
        Plan::Serpent,
        Plan::Bug,
        Plan::Crab,
        Plan::Jelly,
        Plan::Golem,
        Plan::Sprout,
        Plan::Frog,
        Plan::Wisp,
        Plan::Dragon,
        Plan::Turtle,
        Plan::Moth,
    ];

    /// What a body of this plan shows of a look's features.
    pub fn wears(self) -> Wears {
        use Plan::*;
        let t = |ears, crest, tail, wings, back, pattern, tuft| Wears {
            ears,
            crest,
            tail,
            wings,
            back,
            pattern,
            tuft,
        };
        match self {
            Blob | Beast | Biped => t(true, true, true, true, true, true, true),
            Bird => t(false, true, false, false, false, true, true),
            Fish => t(false, false, false, false, false, true, false),
            Serpent => t(true, true, false, false, false, false, false),
            Bug => t(false, true, false, true, false, false, false),
            Crab => t(false, false, false, false, true, true, false),
            Jelly => t(false, true, false, false, false, true, false),
            Golem => t(false, true, false, false, true, false, false),
            Sprout => t(false, false, false, true, false, true, false),
            Frog => t(false, true, false, false, false, true, false),
            Wisp => t(true, true, false, true, false, false, false),
            Dragon => t(true, false, false, false, false, true, false),
            Turtle => t(false, false, false, false, true, false, false),
            Moth => t(false, false, false, false, false, false, false),
        }
    }

    /// Whether it floats above the ground (and the water) rather than standing.
    pub fn floats(self) -> bool {
        matches!(self, Plan::Fish | Plan::Jelly | Plan::Wisp | Plan::Moth)
    }

    /// The plans that suit a shape of body (`Look::body`).
    fn of_body(body: u8) -> &'static [Plan] {
        use Plan::*;
        match body {
            1 => &[Biped, Sprout, Bird, Blob, Golem, Frog],
            2 => &[Golem, Crab, Turtle, Bug],
            3 => &[Jelly, Wisp, Moth, Fish],
            4 => &[Blob, Beast, Sprout, Moth, Bird],
            5 => &[Beast, Frog, Turtle, Bug, Crab, Serpent],
            6 => &[Bird, Moth, Dragon],
            7 => &[Serpent, Biped, Fish, Dragon, Beast],
            _ => &[Blob, Beast, Biped, Frog, Bug, Sprout, Bird],
        }
    }

    /// The plans that suit an element.
    fn of_element(element: Element) -> &'static [Plan] {
        use Plan::*;
        match element {
            Element::Plant => &[Sprout, Bug, Frog, Beast, Turtle, Blob, Moth],
            Element::Stone => &[Golem, Crab, Turtle, Beast, Bug, Serpent],
            Element::Light => &[Wisp, Jelly, Bird, Moth, Golem, Biped],
            Element::Water => &[Fish, Frog, Crab, Turtle, Jelly, Serpent],
            Element::Fire => &[Beast, Dragon, Biped, Serpent, Bird, Wisp],
            Element::Air => &[Bird, Moth, Wisp, Dragon, Beast],
            Element::Fairy => &[Wisp, Moth, Biped, Jelly, Blob, Beast, Sprout],
            Element::Ice => &[Beast, Golem, Bird, Serpent, Crab, Fish, Blob],
        }
    }
}

/// What a plan of body shows of the features of a look (a fish has no ears…).
#[derive(Clone, Copy, Debug)]
pub struct Wears {
    pub ears: bool,
    pub crest: bool,
    pub tail: bool,
    pub wings: bool,
    pub back: bool,
    pub pattern: bool,
    /// A tuft of hair when it has neither crest nor round ears.
    pub tuft: bool,
}

impl Wears {
    fn shows(self, g: Gain) -> bool {
        match g {
            Gain::Wings => self.wings,
            Gain::Crest => self.crest,
            Gain::Back => self.back,
            Gain::Tail => self.tail,
            Gain::Ears => self.ears,
            Gain::Pattern => self.pattern,
        }
    }
}

/// Everything about one built species.
pub struct Kin {
    pub species: Species,
    /// Its look when it hatches (stage 0), the same as `stages[0]`.
    pub look: Look,
    /// Its look at each stage: a new form each time it evolves.
    pub stages: [Look; 3],
    pub names: [&'static str; 3],
    /// The places where it lives.
    pub homes: [PlaceId; 2],
    /// Which sentence tells its habits (0 to 3).
    pub habit: u8,
}

impl Kin {
    /// Its look at a stage of evolution (0, 1 or 2).
    pub fn look_at(&self, stage: u8) -> Look {
        self.stages[usize::from(stage.min(2))]
    }
}

/// The look of any species at a stage, when it is built from a [`Look`]: every built
/// species, and the ten drawn by hand once they evolve (all but Fernu, whose stages are
/// drawn by hand). `None`: the engine draws it by hand.
pub fn look(species: SpeciesId, stage: u8) -> Option<Look> {
    match species {
        SpeciesId::Kin(i) => Some(kin(i).look_at(stage)),
        _ if stage == 0 => None,
        other => hand_stage(other, stage.min(2)),
    }
}

/// The plan of a species at a stage (what it stands, swims or flies as), when it is built.
pub fn plan(species: SpeciesId, stage: u8) -> Option<Plan> {
    look(species, stage).map(|l| l.plan)
}

/// The colours of the species drawn by hand (body, belly, accent), as their drawings.
pub const HAND_COLORS: [(SpeciesId, [&str; 3]); 10] = [
    (SpeciesId::Fernu, ["#5fd38d", "#c9f7c9", "#2f9d63"]),
    (SpeciesId::Pebbo, ["#9aa7b8", "#d9e0ea", "#6b7a8f"]),
    (SpeciesId::Lumi, ["#ffd45c", "#fff3bf", "#f5a524"]),
    (SpeciesId::Ondo, ["#5cb8ff", "#d4ecff", "#2f7fd6"]),
    (SpeciesId::Braiso, ["#ff8a4c", "#ffd9b8", "#e5482e"]),
    (SpeciesId::Plumo, ["#c4b2ff", "#f1ecff", "#8f74f0"]),
    (SpeciesId::Glimmi, ["#8fb4ff", "#eef4ff", "#ffd86b"]),
    (SpeciesId::Ruisso, ["#b07a52", "#f4e2c8", "#5cb8ff"]),
    (SpeciesId::Mousso, ["#9a8a78", "#efe2cc", "#5fae5a"]),
    (SpeciesId::Ventou, ["#eef4ff", "#ffffff", "#8fd0ff"]),
];

/// The evolved forms of the species drawn by hand, each its own way: the pebble becomes
/// a crab then a golem, the flame a beast then a dragon, the otter a long water serpent…
fn hand_stage(species: SpeciesId, stage: u8) -> Option<Look> {
    static ALL: OnceLock<Vec<(SpeciesId, [Look; 2])>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        HAND_COLORS
            .iter()
            .filter_map(|(s, _)| Some((*s, [hand_build(*s, 1)?, hand_build(*s, 2)?])))
            .collect()
    });
    let (_, looks) = all.iter().find(|(s, _)| *s == species)?;
    Some(looks[usize::from(stage.clamp(1, 2) - 1)])
}

fn hand_build(species: SpeciesId, stage: u8) -> Option<Look> {
    use Plan::*;
    use mark::*;
    let colors = HAND_COLORS.iter().find(|(s, _)| *s == species)?.1;
    // plan, ears, tail, crest, wings, back, pattern, form (head, legs, long, snout),
    // marks.
    let (plan, ears, tail, crest, wings, back, pattern, form, marks): (
        _,
        _,
        _,
        u8,
        _,
        _,
        _,
        [u8; 4],
        u8,
    ) = match (species, stage) {
        // The sprout becomes a leafy fox with a mane of leaves, then a tall guardian of
        // the forest with a flower on its back and three curled tails.
        (SpeciesId::Fernu, 1) => (Beast, 1, 1, 2, 0, 3, 0, [2, 2, 2, 2], MANE),
        (SpeciesId::Fernu, _) => (Biped, 1, 1, 1, 0, 3, 2, [1, 3, 2, 1], EMBLEM | TAILS),
        (SpeciesId::Pebbo, 1) => (Crab, 0, 0, 4, 0, 2, 1, [2, 1, 1, 0], ARMOUR),
        (SpeciesId::Pebbo, _) => (Golem, 0, 0, 1, 0, 2, 1, [2, 3, 1, 0], ARMOUR | HORNS),
        (SpeciesId::Lumi, 1) => (Wisp, 2, 0, 5, 1, 0, 0, [3, 0, 1, 0], HALO),
        (SpeciesId::Lumi, _) => (Golem, 0, 0, 4, 0, 1, 0, [1, 2, 2, 1], HALO | EMBLEM),
        (SpeciesId::Ondo, 1) => (Fish, 0, 4, 0, 0, 0, 2, [2, 0, 2, 1], EMBLEM),
        (SpeciesId::Ondo, _) => (Dragon, 3, 4, 2, 0, 1, 2, [1, 2, 3, 3], EMBLEM | HORNS),
        (SpeciesId::Braiso, 1) => (Beast, 3, 3, 3, 0, 0, 0, [2, 2, 2, 2], MANE),
        (SpeciesId::Braiso, _) => (Dragon, 3, 3, 1, 2, 1, 0, [1, 3, 3, 3], MANE | HORNS),
        (SpeciesId::Plumo, 1) => (Bird, 0, 0, 1, 1, 0, 2, [1, 3, 1, 2], EMBLEM),
        (SpeciesId::Plumo, _) => (Biped, 3, 2, 1, 2, 0, 2, [1, 3, 2, 2], EMBLEM | TAILS),
        (SpeciesId::Glimmi, 1) => (Bird, 0, 0, 5, 2, 0, 1, [2, 1, 1, 1], HALO),
        (SpeciesId::Glimmi, _) => (Jelly, 0, 0, 4, 0, 0, 1, [3, 1, 3, 0], HALO | EMBLEM),
        (SpeciesId::Ruisso, 1) => (Beast, 2, 4, 0, 0, 0, 2, [2, 1, 3, 2], TAILS),
        (SpeciesId::Ruisso, _) => (Serpent, 2, 4, 2, 0, 1, 2, [1, 0, 3, 3], MANE | HORNS),
        (SpeciesId::Mousso, 1) => (Turtle, 0, 0, 2, 0, 3, 1, [2, 1, 1, 1], EMBLEM),
        (SpeciesId::Mousso, _) => (Beast, 2, 2, 1, 0, 3, 1, [1, 3, 3, 2], EMBLEM | HORNS),
        (SpeciesId::Ventou, 1) => (Moth, 0, 2, 5, 2, 0, 0, [2, 0, 1, 0], HALO),
        (SpeciesId::Ventou, _) => (Bird, 0, 2, 2, 2, 0, 2, [1, 3, 2, 2], HALO | EMBLEM),
        _ => return None,
    };
    // Its body deepens, tinted by its accent, a little more at each stage.
    let t = f32::from(stage);
    let colors = [
        vivid(blend(colors[0], colors[2], 0.14 * t, 0.0), 0.4 * t),
        colors[1],
        colors[2],
    ];
    // Great horns or a halo take the place of what was on its head.
    let crest = if marks & (HORNS | HALO) != 0 {
        0
    } else {
        crest
    };
    Some(Look {
        body: body_for(plan, 0),
        ears,
        tail,
        crest,
        wings,
        back,
        pattern,
        colors,
        plan,
        // Grown up at its last stage: a smaller head.
        form: form_of([
            form[0].saturating_sub(u8::from(stage == 2)),
            form[1],
            form[2],
            form[3],
        ]),
        marks,
        element: species.def().element,
    })
}

/// The proportions written two bits at a time (head, legs, long, snout: 0 to 3 each).
fn form_of(f: [u8; 4]) -> u8 {
    f.iter()
        .enumerate()
        .fold(0, |acc, (k, v)| acc | (v.min(&3) << (k * 2)))
}

fn form_parts(form: u8) -> [u8; 4] {
    [0, 1, 2, 3].map(|k| (form >> (k * 2)) & 3)
}

/// A shape of body (`Look::body`) that suits a plan, the one it had if it suits.
fn body_for(plan: Plan, had: u8) -> u8 {
    if Plan::of_body(had).contains(&plan) {
        return had;
    }
    (0..8)
        .find(|b| Plan::of_body(*b).contains(&plan))
        .unwrap_or(0)
}

/// The forms a body may take when it evolves: never itself, so that each evolution
/// gives a new body (a crab becomes a golem, a turtle or a dragon…).
fn next(plan: Plan) -> &'static [Plan] {
    use Plan::*;
    match plan {
        Blob => &[Beast, Biped, Frog, Wisp, Sprout, Bird, Golem, Jelly],
        Beast => &[Dragon, Biped, Golem, Serpent, Turtle, Bird, Frog],
        Biped => &[Golem, Dragon, Wisp, Beast, Bird, Moth],
        Bird => &[Dragon, Biped, Moth, Wisp, Beast, Serpent],
        Fish => &[Serpent, Frog, Turtle, Jelly, Dragon, Crab, Beast],
        Serpent => &[Dragon, Beast, Golem, Fish, Biped, Bird],
        Bug => &[Moth, Crab, Golem, Biped, Beast, Dragon, Bird],
        Crab => &[Golem, Turtle, Dragon, Biped, Bug, Serpent],
        Jelly => &[Wisp, Serpent, Fish, Biped, Moth, Dragon],
        Golem => &[Dragon, Turtle, Beast, Biped, Crab, Serpent],
        Sprout => &[Golem, Beast, Biped, Moth, Frog, Turtle, Dragon],
        Frog => &[Biped, Beast, Turtle, Serpent, Dragon, Golem],
        Wisp => &[Biped, Moth, Bird, Dragon, Jelly, Golem],
        Dragon => &[Golem, Serpent, Beast, Biped, Bird, Turtle],
        Turtle => &[Golem, Dragon, Beast, Serpent, Crab, Biped],
        Moth => &[Bird, Wisp, Dragon, Biped, Jelly, Beast],
    }
}

/// A colour made stronger: more of its own hue and darker, by `k` (the pastel of the
/// young becomes the deep coat of a monster).
fn vivid(colour: &str, k: f32) -> &'static str {
    let rgb =
        [1, 3, 5].map(|i| f32::from(u8::from_str_radix(&colour[i..i + 2], 16).unwrap_or(128)));
    let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
    let c: Vec<String> = rgb
        .iter()
        .map(|v| {
            let v = (mean + (v - mean) * (1.0 + 0.9 * k)) * (1.0 - 0.3 * k);
            format!("{:02x}", v.round().clamp(0.0, 255.0) as u8)
        })
        .collect();
    leak(format!("#{}", c.concat()))
}

/// A colour mixed with another (`t` of it), then made a little deeper (`deep`).
fn blend(a: &str, b: &str, t: f32, deep: f32) -> &'static str {
    let rgb =
        |h: &str| [1, 3, 5].map(|k| f32::from(u8::from_str_radix(&h[k..k + 2], 16).unwrap_or(128)));
    let (a, b) = (rgb(a), rgb(b));
    let c: Vec<String> = (0..3)
        .map(|k| {
            let v = (a[k] + (b[k] - a[k]) * t) * (1.0 - deep);
            format!("{:02x}", v.round().clamp(0.0, 255.0) as u8)
        })
        .collect();
    leak(format!("#{}", c.concat()))
}

/// What a line gains as it grows, one or two per stage, in an order of its own.
#[derive(Clone, Copy)]
enum Gain {
    /// Wings, then bigger wings.
    Wings,
    /// Something on the head: a horn, a crest of its element, crystals.
    Crest,
    /// Spikes, a shell or moss on the back.
    Back,
    /// A tail of its element.
    Tail,
    /// Ears that point.
    Ears,
    /// Marks on its coat.
    Pattern,
}

const GAINS: [Gain; 6] = [
    Gain::Wings,
    Gain::Crest,
    Gain::Back,
    Gain::Tail,
    Gain::Ears,
    Gain::Pattern,
];

/// Gives a look what it gains; false if it had it already (big wings stay big).
fn gain(
    look: &mut Look,
    g: Gain,
    element: Element,
    r: &dyn Fn(u64, usize) -> usize,
    n: u64,
) -> bool {
    let before = *look;
    match g {
        Gain::Wings => look.wings = (look.wings + 1).min(2),
        Gain::Crest => {
            let own = match element {
                Element::Plant => 2,
                Element::Fire => 3,
                Element::Stone | Element::Ice => 4,
                Element::Light | Element::Fairy => 5,
                _ => 1,
            };
            let choices = [[own, 1, 4], [1, own, 2]][r(n, 2)];
            look.crest = choices
                .into_iter()
                .find(|c| *c != look.crest)
                .unwrap_or(own);
        }
        Gain::Back => {
            look.back = match (look.back, element) {
                (0, Element::Plant) => 3,
                (0, Element::Water | Element::Stone) => [2, 1][r(n, 2)],
                (0, _) => 1,
                (1, _) => 2,
                (b, _) => [1, 3][usize::from(b == 1)],
            };
        }
        Gain::Tail => {
            let own = match element {
                Element::Fire => 3,
                Element::Water | Element::Ice => 4,
                Element::Plant => 1,
                _ => 2,
            };
            look.tail = if look.tail == own {
                [1, 2][r(n, 2)]
            } else {
                own
            };
        }
        Gain::Ears => look.ears = if look.ears == 3 { 1 } else { 3 },
        Gain::Pattern => look.pattern = (look.pattern + 1) % 3,
    }
    *look != before
}

/// The three looks of a line: how it hatches, then a new form at each evolution.
fn evolve(base: Look, element: Element, i: u16) -> [Look; 3] {
    let r = |n: u64, k: usize| roll(i, n, k);
    // Its chain of plans: a new body at each evolution, three bodies in all, preferring
    // the forms its element takes.
    let all: Vec<(Plan, Plan)> = next(base.plan)
        .iter()
        .flat_map(|p1| {
            next(*p1)
                .iter()
                .filter(|p2| **p2 != base.plan)
                .map(move |p2| (*p1, *p2))
        })
        .collect();
    let suits = |p: &Plan| Plan::of_element(element).contains(p);
    let fitting: Vec<(Plan, Plan)> = all
        .iter()
        .copied()
        .filter(|(p1, p2)| suits(p2) || suits(p1))
        .collect();
    let list = if fitting.is_empty() { all } else { fitting };
    let (p1, p2) = list[r(100, list.len())];
    let (_, accents) = colors(element);
    // How it grows up: two of its proportions change at each stage, its own two, in a
    // direction of its own (a smaller head, longer legs, a longer body, a longer snout).
    // How it grows up, as the great creature games do: a smaller head, longer legs, a
    // longer body and a longer snout at each stage, from a baby to a grown form; the
    // order in which they change is its own.
    let order_form = [[1, 3, 2, 0], [3, 1, 0, 2], [2, 1, 3, 0], [1, 2, 0, 3]][r(101, 4)];
    let grow = |look: &Look, step: usize| -> u8 {
        let mut f = form_parts(look.form);
        let k = &order_form[(step - 1) * 2..step * 2];
        // The head shrinks at each stage, whatever else changes.
        f[0] = f[0].saturating_sub(1);
        for &k in k {
            if k != 0 {
                f[k] = (f[k] + 1 + u8::from(step == 2)).min(3);
            }
        }
        form_of(f)
    };
    // What it gains, in an order of its own.
    let mut order = GAINS;
    for k in (1..order.len()).rev() {
        order.swap(k, r(110 + k as u64, k + 1));
    }
    let mut marks_order = mark::ALL;
    for k in (1..marks_order.len()).rev() {
        marks_order.swap(k, r(150 + k as u64, k + 1));
    }
    let mut stages = [base; 3];
    for (step, plan) in [(1, p1), (2, p2)] {
        let mut look = stages[step - 1];
        look.plan = plan;
        look.body = body_for(plan, look.body);
        look.form = grow(&look, step);
        // Two things it gains that its new body shows, then one more: not a heap of
        // parts, a form; the next stage goes on with the next ones of its order.
        let wears = plan.wears();
        let many = 3 - step;
        let mut gained = 0;
        for g in order.iter().cycle().skip((step - 1) * 2).take(GAINS.len()) {
            if gained == many {
                break;
            }
            if wears.shows(*g) && gain(&mut look, *g, element, &r, 120 + step as u64) {
                gained += 1;
            }
        }
        // New colours too: a new accent first, then a deeper body tinted by it, and
        // here and there a belly of its accent.
        if step == 1 {
            let others: Vec<&'static str> = accents
                .iter()
                .copied()
                .filter(|c| *c != look.colors[2])
                .collect();
            look.colors[2] = others[r(131, others.len())];
            look.colors[0] = vivid(blend(look.colors[0], look.colors[2], 0.15, 0.04), 0.5);
        } else {
            look.colors[0] = vivid(blend(look.colors[0], look.colors[2], 0.3, 0.0), 0.5);
            if r(130, 3) == 0 {
                look.colors[1] = look.colors[2];
            }
        }
        // Its marks, in the style of its element: its signature mark at its first
        // evolution, and one more that goes with it at its last (a mane of flames, then
        // horns; armour of stone, then crystals…), the ones its body can wear.
        let (signature, second): (u8, &[u8]) = match element {
            Element::Plant => (mark::MANE, &[mark::EMBLEM, mark::TAILS, mark::HORNS]),
            Element::Fire => (mark::MANE, &[mark::HORNS, mark::TAILS, mark::ARMOUR]),
            Element::Stone => (mark::ARMOUR, &[mark::HORNS, mark::EMBLEM]),
            Element::Ice => (mark::EMBLEM, &[mark::HORNS, mark::ARMOUR, mark::MANE]),
            Element::Water => (mark::EMBLEM, &[mark::MANE, mark::TAILS, mark::HORNS]),
            Element::Air => (mark::EMBLEM, &[mark::TAILS, mark::HALO, mark::MANE]),
            Element::Light => (mark::HALO, &[mark::EMBLEM, mark::ARMOUR, mark::MANE]),
            Element::Fairy => (mark::HALO, &[mark::TAILS, mark::EMBLEM, mark::MANE]),
        };
        let want = step;
        let kept = look.marks;
        look.marks = 0;
        let start = r(141, second.len());
        let liked = std::iter::once(signature).chain(
            second
                .iter()
                .cycle()
                .skip(start)
                .take(second.len())
                .copied(),
        );
        // What it wore it keeps, if its new body can wear it.
        let kept_first = marks_order.iter().copied().filter(|m| kept & m != 0);
        for m in kept_first.chain(liked).chain(marks_order.iter().copied()) {
            if (look.marks.count_ones() as usize) < want && can_wear(plan, &look, m) {
                look.marks |= m;
            }
        }
        // Great horns or a halo take the place of what was on its head.
        if look.has(mark::HORNS) || look.has(mark::HALO) {
            look.crest = 0;
        }
        stages[step] = look;
    }
    stages
}

/// A small, stable mix of the bits of `x`.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The `n`-th random choice among `k` for species `i`.
fn roll(i: u16, n: u64, k: usize) -> usize {
    (mix(u64::from(i) * 1000 + n) % k as u64) as usize
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

const fn stats(hp: u16, attack: u16, defense: u16, speed: u16) -> Stats {
    Stats {
        hp,
        attack,
        defense,
        speed,
    }
}

/// The moves of each element: a calm version and a sturdy one.
fn learnset(element: Element, sturdy: bool) -> &'static [(u8, MoveId)] {
    use MoveId::*;
    match (element, sturdy) {
        (Element::Plant, false) => &[(1, Bump), (1, LeafGust), (5, Cheer), (12, FernStorm)],
        (Element::Plant, true) => &[(1, Bump), (1, LeafGust), (5, Guard), (12, FernStorm)],
        (Element::Stone, false) => &[(1, Bump), (1, Pebble), (5, Cheer), (12, Landslide)],
        (Element::Stone, true) => &[(1, Bump), (1, Pebble), (5, Guard), (12, Landslide)],
        (Element::Light, false) => &[(1, Bump), (1, Glow), (5, Cheer), (12, Prism)],
        (Element::Light, true) => &[(1, Bump), (1, Glow), (5, Guard), (12, Prism)],
        (Element::Water, false) => &[(1, Bump), (1, Splash), (5, Cheer), (12, Wave)],
        (Element::Water, true) => &[(1, Bump), (1, Splash), (5, Guard), (12, Wave)],
        (Element::Fire, false) => &[(1, Bump), (1, Spark), (5, Cheer), (12, Blaze)],
        (Element::Fire, true) => &[(1, Bump), (1, Spark), (5, Guard), (12, Blaze)],
        (Element::Air, false) => &[(1, Bump), (1, Breeze), (5, Cheer), (12, Gale)],
        (Element::Air, true) => &[(1, Bump), (1, Breeze), (5, Guard), (12, Gale)],
        (Element::Fairy, false) => &[(1, Bump), (1, Twinkle), (5, Cheer), (12, Starfall)],
        (Element::Fairy, true) => &[(1, Bump), (1, Twinkle), (5, Guard), (12, Starfall)],
        (Element::Ice, false) => &[(1, Bump), (1, Frost), (5, Cheer), (12, Blizzard)],
        (Element::Ice, true) => &[(1, Bump), (1, Frost), (5, Guard), (12, Blizzard)],
    }
}

/// Colours of each element: bodies, and the accents that go with them.
fn colors(element: Element) -> (&'static [&'static str], &'static [&'static str]) {
    match element {
        Element::Plant => (
            &[
                "#5fd38d", "#7cc860", "#3fae7a", "#9ad06a", "#4fbf9a", "#b8d86a",
            ],
            &["#2f9d63", "#ffd45c", "#ff8a9c", "#8a5a38"],
        ),
        Element::Stone => (
            &[
                "#9aa7b8", "#b0a08a", "#8a8f9a", "#c2b8a8", "#7f8ea0", "#a89a90",
            ],
            &["#5fae5a", "#bfe8ff", "#e8584a", "#6b7a8f"],
        ),
        Element::Light => (
            &[
                "#ffd45c", "#fff08a", "#ffc86b", "#e8f0ff", "#ffe0a0", "#f8d0ff",
            ],
            &["#f5a524", "#8fb4ff", "#ff8a9c", "#ffffff"],
        ),
        Element::Water => (
            &[
                "#5cb8ff", "#6fd0e8", "#4f8fe0", "#7fe0d0", "#8fb4ff", "#5fc8c0",
            ],
            &["#2f7fd6", "#ffffff", "#ffb347", "#c4b2ff"],
        ),
        Element::Fire => (
            &[
                "#ff8a4c", "#ff6b5a", "#f0a040", "#e8584a", "#ff9a6b", "#d8604a",
            ],
            &["#ffd27a", "#e5482e", "#5a3a28", "#fff2c0"],
        ),
        Element::Air => (
            &[
                "#c4b2ff", "#d8e8ff", "#a8c8ff", "#f0d8ff", "#b8f0ff", "#e8f4ff",
            ],
            &["#8f74f0", "#ffb347", "#5cb8ff", "#ff8a9c"],
        ),
        Element::Fairy => (
            &[
                "#ffb8e0", "#f8c8ff", "#ffd0e8", "#e8b8ff", "#ffc0d8", "#fde0ff",
            ],
            &["#ff6fb5", "#b98cff", "#ffe08a", "#7fe0d0"],
        ),
        Element::Ice => (
            &[
                "#cdeffd", "#b8e4f5", "#e0f6ff", "#a8d8f0", "#d8f0f8", "#c0e8ff",
            ],
            &["#4f9fd8", "#ffffff", "#8fb4ff", "#5fc8c0"],
        ),
    }
}

/// Where each element likes to live.
fn places(element: Element) -> &'static [PlaceId] {
    use PlaceId::*;
    match element {
        Element::Plant => &[Meadow, Grove, River, Lake],
        Element::Stone => &[Cave, Cliffs, Meadow, Summit],
        Element::Light => &[Lake, Cave, Summit, Meadow],
        Element::Water => &[River, Lake, Grove, Cave],
        Element::Fire => &[Grove, Cave, Summit, Cliffs],
        Element::Air => &[Meadow, Cliffs, Summit, River],
        Element::Fairy => &[Grove, Meadow, Lake, River],
        Element::Ice => &[Summit, Cliffs, Cave, Lake],
    }
}

/// The levels of the creatures of a place.
pub fn levels(place: PlaceId) -> (u8, u8) {
    match place {
        PlaceId::Camp => (1, 2),
        PlaceId::Meadow => (2, 4),
        PlaceId::River => (3, 5),
        PlaceId::Grove => (4, 6),
        PlaceId::Cave => (6, 9),
        PlaceId::Cliffs => (8, 11),
        PlaceId::Lake => (7, 10),
        PlaceId::Summit => (11, 15),
    }
}

/// The wild creatures of a place, with how often each is met: the species drawn by hand
/// that live there (more often), and the built species whose home it is. The camp stays
/// quiet.
pub fn wild_table(place: PlaceId) -> Vec<(SpeciesId, u8, u8, u32)> {
    let here = crate::data::place(place);
    if here.wild.is_empty() {
        return Vec::new();
    }
    let (min, max) = levels(place);
    let mut table: Vec<(SpeciesId, u8, u8, u32)> =
        here.wild.iter().map(|(s, a, b)| (*s, *a, *b, 6)).collect();
    table.extend(
        all()
            .iter()
            .filter(|k| k.homes.contains(&place))
            .map(|k| (k.species.id, min, max, 1)),
    );
    table
}

/// The names of the hand-drawn species, never taken again.
const TAKEN: [&str; 10] = [
    "fernu", "pebbo", "lumi", "ondo", "braiso", "plumo", "glimmi", "ruisso", "mousso", "ventou",
];

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// Every built species, in order (`SpeciesId::Kin(0)`…).
pub fn all() -> &'static [Kin] {
    static ALL: OnceLock<Vec<Kin>> = OnceLock::new();
    ALL.get_or_init(build)
}

/// Whether a species lives in the water: of the water, or a fish, a jellyfish, a crab, a
/// turtle or a frog. In the wild lands they are met in the lakes.
pub fn aquatic(species: SpeciesId) -> bool {
    let def = species.def();
    def.element == Element::Water
        || def.second == Some(Element::Water)
        || matches!(species, SpeciesId::Kin(i) if matches!(
            kin(i).look.plan,
            Plan::Fish | Plan::Jelly | Plan::Crab | Plan::Turtle | Plan::Frog
        ))
}

/// One built species.
pub fn kin(i: u16) -> &'static Kin {
    &all()[usize::from(i.min(COUNT - 1))]
}

fn build() -> Vec<Kin> {
    let mut used: Vec<String> = TAKEN.iter().map(|s| s.to_string()).collect();
    (0..COUNT)
        .map(|i| {
            // The elements turn, so that each has as many species.
            let element = Element::ALL[usize::from(i % 8)];
            let r = |n: u64, k: usize| roll(i, n, k);
            let body = match element {
                Element::Plant => [0, 5, 4, 7, 1][r(1, 5)],
                Element::Stone => [2, 5, 2, 0, 1][r(1, 5)],
                Element::Light => [3, 3, 4, 0, 6][r(1, 5)],
                Element::Water => [1, 7, 0, 7, 5][r(1, 5)],
                Element::Fire => [0, 1, 7, 5, 6][r(1, 5)],
                Element::Air => [6, 4, 3, 6, 0][r(1, 5)],
                Element::Fairy => [3, 4, 0, 6, 3][r(1, 5)],
                Element::Ice => [2, 0, 7, 5, 1][r(1, 5)],
            };
            let crest = match element {
                Element::Plant => [2, 2, 0, 5][r(2, 4)],
                Element::Stone => [4, 1, 0, 4][r(2, 4)],
                Element::Light => [5, 4, 0, 5][r(2, 4)],
                Element::Water => [0, 1, 0, 2][r(2, 4)],
                Element::Fire => [3, 3, 1, 0][r(2, 4)],
                Element::Air => [0, 2, 5, 1][r(2, 4)],
                Element::Fairy => [5, 4, 2, 5][r(2, 4)],
                Element::Ice => [4, 1, 4, 0][r(2, 4)],
            };
            let tail = match element {
                Element::Water => [4, 4, 1, 2][r(3, 4)],
                Element::Fire => [3, 3, 2, 0][r(3, 4)],
                Element::Plant => [1, 1, 2, 0][r(3, 4)],
                _ => [0, 1, 2, 0][r(3, 4)],
            };
            let wings = match (body, element) {
                (3 | 6, _) => 1 + r(4, 2) as u8,
                (_, Element::Air) => r(4, 3) as u8,
                _ => [0, 0, 0, 1][r(4, 4)],
            };
            let back = match element {
                Element::Stone => [1, 2, 3, 0][r(5, 4)],
                Element::Plant => [3, 0, 1, 0][r(5, 4)],
                _ => [0, 0, 1, 2, 0, 0][r(5, 6)],
            };
            let (bodies, accents) = colors(element);
            // The plan of its body: one that suits both its shape and its element.
            let plans: Vec<Plan> = Plan::of_body(body)
                .iter()
                .copied()
                .filter(|p| Plan::of_element(element).contains(p))
                .collect();
            let plans = if plans.is_empty() {
                Plan::of_body(body).to_vec()
            } else {
                plans
            };
            let look = Look {
                body,
                ears: r(6, 4) as u8,
                tail,
                crest,
                wings,
                back,
                pattern: r(7, 3) as u8,
                colors: [
                    bodies[r(8, bodies.len())],
                    ["#ffffff", "#fff4e0", "#f0fff0", "#eef6ff"][r(9, 4)],
                    accents[r(10, accents.len())],
                ],
                plan: plans[r(90, plans.len())],
                form: r(91, 256) as u8,
                marks: 0,
                element,
            };
            // Names: a first sound of its element, a middle one, and an ending per stage.
            let starts: [&str; 8] = match element {
                Element::Plant => ["fe", "mo", "li", "ver", "bou", "fo", "sy", "ra"],
                Element::Stone => ["pe", "gra", "ro", "ka", "bo", "du", "ter", "ma"],
                Element::Light => ["lu", "so", "ga", "ki", "be", "sel", "ti", "na"],
                Element::Water => ["on", "ru", "ma", "ne", "pla", "bu", "va", "ri"],
                Element::Fire => ["bra", "fla", "pi", "ca", "fu", "ro", "che", "ta"],
                Element::Air => ["plu", "ve", "ze", "ai", "no", "pa", "fi", "su"],
                Element::Fairy => ["fay", "lu", "pi", "mi", "ela", "ly", "fae", "ni"],
                Element::Ice => ["gi", "cri", "ne", "glo", "fri", "bli", "ki", "sno"],
            };
            let middles = [
                "", "ba", "li", "mo", "ri", "ta", "no", "su", "ki", "po", "ne", "lo",
            ];
            let ends = [
                ("o", "el", "aro"),
                ("i", "ia", "ira"),
                ("u", "ix", "ulon"),
                ("a", "ar", "aris"),
                ("ou", "ouk", "oukan"),
                ("y", "yn", "ynth"),
                ("en", "ena", "enor"),
                ("ok", "oka", "okar"),
            ];
            let mut n = 11;
            let (root, end) = loop {
                let root = format!("{}{}", starts[r(n, 8)], middles[r(n + 1, middles.len())]);
                let end = ends[r(n + 2, ends.len())];
                let key = format!("{root}{}", end.0);
                if !used.contains(&key) && key.len() >= 3 {
                    used.push(key);
                    break (root, end);
                }
                n += 3;
            };
            let names = [
                leak(capital(&format!("{root}{}", end.0))),
                leak(capital(&format!("{root}{}", end.1))),
                leak(capital(&format!("{root}{}", end.2))),
            ];
            let key = leak(format!("{root}{}", end.0));
            // Statistics from its shape, a little different for each.
            let (base, growth) = match body {
                2 | 5 => (stats(28, 10, 14, 6), stats(5, 2, 3, 1)),
                3 | 6 => (stats(20, 12, 9, 14), stats(3, 3, 2, 3)),
                4 => (stats(21, 11, 10, 13), stats(3, 2, 2, 3)),
                7 => (stats(23, 13, 9, 12), stats(3, 3, 2, 2)),
                _ => (stats(25, 11, 11, 10), stats(4, 2, 2, 2)),
            };
            let d = |n: u64| r(n, 5) as u16;
            let base = stats(
                base.hp + d(20) - 2,
                base.attack + d(21) / 2,
                base.defense + d(22) / 2,
                base.speed + d(23) / 2,
            );
            let homes = {
                let list = places(element);
                let a = r(30, list.len());
                let b = (a + 1 + r(31, list.len() - 1)) % list.len();
                [list[a], list[b]]
            };
            let sexes = match body {
                2 => [25, 25, 50],
                4 => [35, 35, 30],
                _ => [45, 45, 10],
            };
            // Almost one in two has a second element (plant and fairy, water and ice…).
            let second = (r(60, 20) < 9).then(|| {
                let others: Vec<Element> = Element::ALL
                    .iter()
                    .copied()
                    .filter(|e| *e != element)
                    .collect();
                others[r(61, others.len())]
            });
            // Most are common; a few are rare; one in forty is legendary, and stronger.
            let rarity = match r(62, 40) {
                0 => Rarity::Legendary,
                1..=5 => Rarity::Rare,
                6..=15 => Rarity::Uncommon,
                _ => Rarity::Common,
            };
            let boost = match rarity {
                Rarity::Legendary => 8,
                Rarity::Rare => 4,
                Rarity::Uncommon => 1,
                Rarity::Common => 0,
            };
            let base = stats(
                base.hp + boost * 2,
                base.attack + boost,
                base.defense + boost,
                base.speed + boost,
            );
            Kin {
                species: Species {
                    id: SpeciesId::Kin(i),
                    key,
                    element,
                    second,
                    rarity,
                    base,
                    growth,
                    learnset: learnset(element, matches!(body, 2 | 5) || r(40, 2) == 0),
                    favorite: [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry][r(41, 3)],
                    sexes,
                },
                look,
                stages: evolve(look, element, i),
                names,
                homes,
                habit: r(50, 4) as u8,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_hundred_and_eighty_three_species_all_different() {
        let all = all();
        assert_eq!(all.len(), usize::from(COUNT));
        let mut keys: Vec<&str> = all.iter().map(|k| k.species.key).collect();
        keys.extend(TAKEN);
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 493);
        for k in all {
            assert!(k.species.key.chars().all(|c| c.is_ascii_lowercase()));
            assert!(k.names.iter().all(|n| n.len() >= 3));
            assert_ne!(k.homes[0], k.homes[1]);
        }
        // Each element has its share.
        for e in Element::ALL {
            let n = all.iter().filter(|k| k.species.element == e).count();
            assert!(n >= 55, "{e:?}: {n}");
        }
        // Each element has bodies of many plans, and every plan is met many times.
        for e in Element::ALL {
            let mut plans: Vec<Plan> = all
                .iter()
                .filter(|k| k.species.element == e)
                .map(|k| k.look.plan)
                .collect();
            plans.sort_by_key(|p| *p as u8);
            plans.dedup();
            assert!(plans.len() >= 5, "{e:?}: {plans:?}");
        }
        for p in Plan::ALL {
            let n = all.iter().filter(|k| k.look.plan == p).count();
            assert!(n >= 10, "{p:?}: {n}");
        }
        // Many have two elements (plant and fairy…), a few are rare or legendary.
        let duals = all.iter().filter(|k| k.species.second.is_some()).count();
        assert!(duals > 150, "{duals}");
        assert!(all.iter().any(
            |k| k.species.element == Element::Plant && k.species.second == Some(Element::Fairy)
        ));
        let legend = all
            .iter()
            .filter(|k| k.species.rarity == Rarity::Legendary)
            .count();
        assert!((5..30).contains(&legend), "{legend}");
        // The same every time.
        assert_eq!(kin(17).names, all[17].names);
        // They live in the world, beside the species drawn by hand.
        let meadow = wild_table(PlaceId::Meadow);
        assert!(meadow.iter().any(|t| matches!(t.0, SpeciesId::Kin(_))));
        assert!(meadow.iter().any(|t| t.0 == SpeciesId::Pebbo));
        assert!(wild_table(PlaceId::Camp).is_empty());
    }

    /// How different two looks are: a new plan counts for three, each other change one.
    fn change(a: &Look, b: &Look) -> usize {
        if a.plan != b.plan {
            return 4;
        }
        let w = b.plan.wears();
        let fa = form_parts(a.form);
        let fb = form_parts(b.form);
        usize::from(w.ears && a.ears != b.ears)
            + usize::from(w.tail && a.tail != b.tail)
            + usize::from(w.crest && a.crest != b.crest)
            + usize::from(w.wings && a.wings != b.wings)
            + usize::from(w.back && a.back != b.back)
            + usize::from(w.pattern && a.pattern != b.pattern)
            + (0..4).filter(|k| fa[*k] != fb[*k]).count().min(2)
    }

    #[test]
    fn every_line_takes_new_forms_each_its_own_way() {
        let all = all();
        let mut ways = std::collections::HashSet::new();
        let mut chains = std::collections::HashSet::new();
        let mut marked = std::collections::HashSet::new();
        for k in all {
            let [a, b, c] = k.stages;
            assert_eq!(a, k.look, "{}", k.species.key);
            // Each evolution shows: a new body, or many new things at once.
            assert!(change(&a, &b) >= 4, "{} 0→1: {a:?} {b:?}", k.species.key);
            assert!(change(&b, &c) >= 4, "{} 1→2: {b:?} {c:?}", k.species.key);
            // Three bodies, and new colours.
            assert!(
                a.plan != b.plan && b.plan != c.plan && a.plan != c.plan,
                "{} {:?} {:?} {:?}",
                k.species.key,
                a.plan,
                b.plan,
                c.plan
            );
            assert_ne!(a.colors, b.colors, "{}", k.species.key);
            assert_ne!(b.colors[0], c.colors[0], "{}", k.species.key);
            // Marks: none when it hatches, one at the first evolution, two at the last,
            // all of them ones its body can wear.
            assert_eq!(a.marks, 0);
            assert_eq!(b.marks.count_ones(), 1, "{}", k.species.key);
            assert_eq!(c.marks.count_ones(), 2, "{}", k.species.key);
            for l in [b, c] {
                for m in mark::ALL {
                    assert!(!l.has(m) || can_wear(l.plan, &l, m), "{}", k.species.key);
                }
            }
            marked.insert(c.marks);
            for l in k.stages {
                assert!(Plan::of_body(l.body).contains(&l.plan) || l.plan == a.plan);
                assert_eq!(look(k.species.id, 2), Some(c));
            }
            chains.insert((a.plan as u8, b.plan as u8, c.plan as u8));
            // Its way, colours aside: the bodies and what changes at each step.
            let strip = |l: Look| {
                (
                    l.plan as u8,
                    l.ears,
                    l.tail,
                    l.crest,
                    l.wings,
                    l.back,
                    l.form,
                )
            };
            ways.insert((strip(a), strip(b), strip(c)));
        }
        // The chains of bodies are many, and no two lines evolve quite alike.
        assert!(chains.len() >= 250, "{}", chains.len());
        // The marks of the last forms: pairs in the style of each element.
        assert!(marked.len() >= 10, "{}", marked.len());
        assert!(ways.len() * 100 >= all.len() * 98, "{}", ways.len());
        // The ones drawn by hand change body too, Fernu the starter included, with
        // marks of their own.
        for (species, _) in HAND_COLORS {
            assert_eq!(look(species, 0), None);
            let (b, c) = (look(species, 1).unwrap(), look(species, 2).unwrap());
            assert!(b.marks.count_ones() >= 1, "{species:?}");
            assert!(c.marks.count_ones() >= 2, "{species:?}");
            for m in mark::ALL {
                assert!(!b.has(m) || can_wear(b.plan, &b, m), "{species:?} {m}");
                assert!(!c.has(m) || can_wear(c.plan, &c, m), "{species:?} {m}");
            }
            assert_ne!(b.plan, c.plan, "{species:?}");
            assert_ne!(b.colors[0], c.colors[0], "{species:?}");
            assert!(change(&b, &c) >= 4, "{species:?}");
        }
        // No two hand-drawn lines take the same way.
        let mut hand: Vec<(u8, u8)> = HAND_COLORS
            .iter()
            .filter_map(|(s, _)| Some((plan(*s, 1)? as u8, plan(*s, 2)? as u8)))
            .collect();
        hand.sort_unstable();
        hand.dedup();
        assert_eq!(hand.len(), 10);
    }
}
