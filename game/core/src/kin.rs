//! The 151 species of the world, built from the register (`content/especes.csv`, read by
//! [`crate::content`]): each line of it gives a species its family, its elements, its role
//! in battle, its three bodies, its features, its colours, its places and its words. The
//! engines draw it from its [`Look`]; the texts describe it in three languages.
//!
//! Each line evolves its own way ([`Kin::stages`]): the body takes the three plans of the
//! register, its proportions grow up and it gains what marks its element (wings, horns, a
//! shell, a mane of flames…), in an order of its own. An evolved form is never a new
//! species.

use std::sync::OnceLock;

use crate::content::{Family, Role, Row};
use crate::data::{Element, ItemId, MoveId, PlaceId, Rarity, Species, SpeciesId, Stats};
use crate::sign::{Head, Sign, Spot};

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
    /// Its wonders, one bit each (see [`wonder`]): marks of light, a glowing koru,
    /// a collar of down, ribbons, plumes, stars. None when it hatches.
    pub wonders: u8,
    /// Its element, for the style of its marks (a mane of leaves, of flames…).
    pub element: Element,
    /// Its face: the same all its life.
    pub head: Head,
    /// What it is known by, no other species like it (see [`crate::sign`]).
    pub signs: [Sign; 2],
    /// Its number in the register: its eyes, the cut of its horns and of its mane, how
    /// stout and how tall it is.
    pub number: u16,
    /// Its rank among all the forms that have the same body, from 0: the cut of that body
    /// (its wings, its coils, its arms…), so that two of them seldom share one.
    pub cut: u8,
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

/// The wonders of an evolved form: one bit each in [`Look::wonders`].
pub mod wonder {
    /// Drops of light on its brow.
    pub const MARKS: u8 = 1;
    /// A koru, the fern unrolling, glowing on its belly.
    pub const KORU: u8 = 2;
    /// A collar of down around its neck.
    pub const COLLAR: u8 = 4;
    /// Long ribbons floating from its back.
    pub const RIBBONS: u8 = 8;
    /// Two long plumes behind its head.
    pub const PLUMES: u8 = 16;
    /// A coat scattered with stars.
    pub const STARS: u8 = 32;
    pub const ALL: [u8; 6] = [MARKS, KORU, COLLAR, RIBBONS, PLUMES, STARS];
}

/// Whether a body of this plan can show a wonder.
fn can_show(plan: Plan, w: u8) -> bool {
    use Plan::*;
    match w {
        wonder::KORU => matches!(plan, Biped | Golem | Bird | Moth | Hopper | Penguin),
        wonder::PLUMES => !matches!(plan, Crab | Fish | Moth | Ray | Mushroom | Snail),
        wonder::COLLAR => matches!(
            plan,
            Beast
                | Biped
                | Bird
                | Dragon
                | Serpent
                | Golem
                | Bug
                | LongNeck
                | Hopper
                | Seal
                | Penguin
                | Bat
        ),
        wonder::RIBBONS => !matches!(plan, Jelly | Moth | Octopus | Snail),
        _ => true,
    }
}

/// How many enchantments there are ([`Look::magic`]).
pub const ENCHANTMENTS: u16 = 18;

impl Look {
    /// The enchantment that plays around it from the day it hatches, below
    /// [`ENCHANTMENTS`]: never the same as its neighbours in the register.
    pub fn magic(&self) -> usize {
        usize::from((self.number * 7 + self.number / ENCHANTMENTS) % ENCHANTMENTS)
    }

    /// Whether it shows a wonder.
    pub fn shows(&self, w: u8) -> bool {
        self.wonders & w != 0
    }

    /// Whether it wears a mark.
    pub fn has(&self, mark: u8) -> bool {
        self.marks & mark != 0
    }
}

/// Whether a body of this plan, with this look, can wear a mark.
fn can_wear(plan: Plan, look: &Look, m: u8) -> bool {
    use Plan::*;
    use Spot::*;
    // Not where it wears one of its signs.
    let taken = |spots: &[Spot]| look.signs.iter().any(|s| spots.contains(&s.spot));
    if match m {
        mark::MANE => taken(&[Behind]),
        mark::HORNS => taken(&[Top]),
        mark::HALO => taken(&[Top, Above, Behind]),
        mark::EMBLEM => taken(&[Back]),
        mark::TAILS => taken(&[Tail]),
        mark::ARMOUR => taken(&[Neck, Sides]),
        _ => false,
    } {
        return false;
    }
    match m {
        mark::MANE => !matches!(
            plan,
            Moth | Jelly
                | Fish
                | Bug
                | Sprout
                | Ray
                | Mushroom
                | Cactus
                | Hedgehog
                | Star
                | Snail
                | Totem
                | Scorpion
        ),
        mark::HORNS => !matches!(plan, Jelly | Sprout | Ray | Mushroom | Star | Snail | Cloud),
        mark::EMBLEM => !matches!(plan, Moth | Snail | Hedgehog | Ray | Mushroom),
        mark::TAILS => plan.wears().tail && look.tail != 0,
        mark::ARMOUR => matches!(
            plan,
            Beast
                | Biped
                | Golem
                | Dragon
                | Crab
                | Turtle
                | Frog
                | Serpent
                | Blob
                | Bird
                | LongNeck
                | Seal
                | Hopper
                | Penguin
                | Totem
                | Scorpion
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
    LongNeck,
    Seal,
    Snail,
    Octopus,
    Ray,
    Mushroom,
    Cloud,
    Caterpillar,
    Penguin,
    Bat,
    Scorpion,
    Cactus,
    Hedgehog,
    Hopper,
    Star,
    Totem,
}

impl Plan {
    pub const ALL: [Plan; 32] = [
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
        Plan::LongNeck,
        Plan::Seal,
        Plan::Snail,
        Plan::Octopus,
        Plan::Ray,
        Plan::Mushroom,
        Plan::Cloud,
        Plan::Caterpillar,
        Plan::Penguin,
        Plan::Bat,
        Plan::Scorpion,
        Plan::Cactus,
        Plan::Hedgehog,
        Plan::Hopper,
        Plan::Star,
        Plan::Totem,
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
            LongNeck | Hopper => t(true, true, true, true, true, true, true),
            Seal | Caterpillar => t(true, true, false, false, true, false, true),
            Snail => t(false, false, false, false, false, false, false),
            Octopus | Mushroom | Cactus | Star => t(false, true, false, false, false, true, false),
            Ray | Totem => t(false, true, false, false, false, false, false),
            Cloud | Penguin => t(false, true, false, false, false, false, true),
            Bat => t(true, true, false, false, false, false, false),
            Scorpion => t(false, true, false, false, true, false, false),
            Hedgehog => t(true, false, false, false, false, false, false),
        }
    }

    /// Whether it floats above the ground (and the water) rather than standing.
    pub fn floats(self) -> bool {
        matches!(
            self,
            Plan::Fish
                | Plan::Jelly
                | Plan::Wisp
                | Plan::Moth
                | Plan::Ray
                | Plan::Cloud
                | Plan::Bat
        )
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
        }
    }
}

/// Everything about one species.
pub struct Kin {
    pub species: Species,
    /// Its look at each stage: a new form each time it evolves.
    pub stages: [Look; 3],
    /// Its name at each stage. The name of the species never changes: an evolved form adds
    /// its rank to it, the same in every language.
    pub names: [&'static str; 3],
    pub family: Family,
    pub role: Role,
    /// What the bestiary says of it first (French, English, Spanish).
    pub about: [&'static str; 3],
    /// The places of the valley where it lives (none for the legendary ones).
    pub homes: Vec<PlaceId>,
    /// The great lands where it is met.
    pub lands: Vec<crate::lands::Land>,
    /// Which sentence tells its habits (0 to 3).
    pub habit: u8,
}

/// The ranks of the evolved forms, after the name of the species.
pub const RANKS: [&str; 2] = ["Alpha", "Titan"];

/// The look of a species at a stage (0, 1 or 2).
pub fn look(species: SpeciesId, stage: u8) -> Look {
    kin(species).stages[usize::from(stage.min(2))]
}

/// The plan of a species at a stage (what it stands, swims or flies as).
pub fn plan(species: SpeciesId, stage: u8) -> Plan {
    look(species, stage).plan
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

/// A colour made livelier by `k`: a little more of its own hue, and never so dark that the
/// shape of the creature is lost.
fn vivid(colour: &str, k: f32) -> &'static str {
    let rgb =
        [1, 3, 5].map(|i| f32::from(u8::from_str_radix(&colour[i..i + 2], 16).unwrap_or(128)));
    let mean = (rgb[0] + rgb[1] + rgb[2]) / 3.0;
    let lift = (88.0 - mean).max(0.0);
    let c: Vec<String> = rgb
        .iter()
        .map(|v| {
            let v = mean + (v - mean) * (1.0 + 0.25 * k) + lift;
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
}

const GAINS: [Gain; 5] = [Gain::Wings, Gain::Crest, Gain::Back, Gain::Tail, Gain::Ears];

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
                Element::Light | Element::Fairy | Element::Lightning => 5,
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
    }
    *look != before
}

/// The three looks of a line: how it hatches, then a new form at each evolution, of the
/// plans the register gives.
fn evolve(base: Look, [p1, p2]: [Plan; 2], element: Element, i: u16) -> [Look; 3] {
    let r = |n: u64, k: usize| roll(i, n, k);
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
            let free = !look.signs.iter().any(|s| match g {
                Gain::Crest => matches!(s.spot, Spot::Top | Spot::Above),
                Gain::Back => s.spot == Spot::Back,
                Gain::Tail => s.spot == Spot::Tail,
                _ => false,
            });
            if free && wears.shows(*g) && gain(&mut look, *g, element, &r, 120 + step as u64) {
                gained += 1;
            }
        }
        // Richer colours too, tinted by its own accent; here and there a belly of it.
        look.colors[0] = vivid(
            blend(look.colors[0], look.colors[2], 0.12 * step as f32, 0.0),
            0.5,
        );
        if step == 2 && r(130, 3) == 0 {
            look.colors[1] = look.colors[2];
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
            Element::Lightning => (mark::EMBLEM, &[mark::HALO, mark::HORNS, mark::MANE]),
            Element::Darkness => (mark::HORNS, &[mark::MANE, mark::HALO, mark::TAILS]),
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
        // And for its last form a wonder, in the spirit of its element.
        use wonder::{COLLAR, KORU, MARKS, PLUMES, RIBBONS, STARS};
        let liked: [u8; 4] = match element {
            Element::Plant => [KORU, RIBBONS, MARKS, PLUMES],
            Element::Stone => [MARKS, COLLAR, KORU, STARS],
            Element::Light => [STARS, MARKS, PLUMES, COLLAR],
            Element::Water => [RIBBONS, MARKS, STARS, KORU],
            Element::Fire => [COLLAR, PLUMES, MARKS, KORU],
            Element::Air => [PLUMES, COLLAR, RIBBONS, STARS],
            Element::Lightning => [MARKS, PLUMES, STARS, COLLAR],
            Element::Darkness => [STARS, RIBBONS, MARKS, COLLAR],
            Element::Fairy => [STARS, RIBBONS, KORU, COLLAR],
            Element::Ice => [COLLAR, STARS, PLUMES, MARKS],
        };
        let had = look.wonders;
        look.wonders = 0;
        let kept = liked.iter().filter(|w| had & **w != 0);
        let next = liked.iter().cycle().skip(r(170, 4)).take(4);
        for w in kept.chain(next).chain(&wonder::ALL).copied() {
            if (look.wonders.count_ones() as usize) < step - 1 && can_show(plan, w) {
                look.wonders |= w;
            }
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

/// The first move of an element, and its great one.
fn moves(element: Element) -> (MoveId, MoveId) {
    match element {
        Element::Plant => (MoveId::LeafGust, MoveId::FernStorm),
        Element::Stone => (MoveId::Pebble, MoveId::Landslide),
        Element::Light => (MoveId::Glow, MoveId::Prism),
        Element::Water => (MoveId::Splash, MoveId::Wave),
        Element::Fire => (MoveId::Spark, MoveId::Blaze),
        Element::Air => (MoveId::Breeze, MoveId::Gale),
        Element::Fairy => (MoveId::Twinkle, MoveId::Starfall),
        Element::Ice => (MoveId::Frost, MoveId::Blizzard),
        Element::Lightning => (MoveId::Bolt, MoveId::Thunder),
        Element::Darkness => (MoveId::Dusk, MoveId::Nightfall),
    }
}

/// What a species learns, and at which level: the moves of its element, what its role
/// brings, and a move of its second element.
fn learnset(element: Element, second: Option<Element>, role: Role) -> &'static [(u8, MoveId)] {
    let (first, great) = moves(element);
    let own = match role {
        Role::Sturdy | Role::Strong => MoveId::Guard,
        _ => MoveId::Cheer,
    };
    let mut list = vec![(1, MoveId::Bump), (1, first), (5, own)];
    if let Some(e) = second {
        list.push((9, moves(e).0));
    }
    list.push((12, great));
    Box::leak(list.into_boxed_slice())
}

/// The statistics of a role, at level 1 and what each level adds.
fn role_stats(role: Role) -> (Stats, Stats) {
    match role {
        Role::Sturdy => (stats(28, 10, 14, 6), stats(5, 2, 3, 1)),
        Role::Swift => (stats(20, 12, 9, 14), stats(3, 3, 2, 3)),
        Role::Strong => (stats(23, 14, 9, 10), stats(3, 3, 2, 2)),
        Role::Balanced => (stats(25, 11, 11, 10), stats(4, 2, 2, 2)),
        Role::Support => (stats(27, 9, 11, 11), stats(5, 2, 2, 2)),
        Role::Companion => (stats(24, 11, 11, 10), stats(4, 2, 2, 2)),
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

/// The wild creatures of a place, with how often each is met: the ones that give the
/// place its face ([`crate::data::Place::wild`]) come most, then the others that live
/// there, the common ones more than the rare. The camp stays quiet.
pub fn wild_table(place: PlaceId) -> Vec<(SpeciesId, u8, u8, u32)> {
    let here = crate::data::place(place);
    if here.wild.is_empty() {
        return Vec::new();
    }
    let (min, max) = levels(place);
    let mut table: Vec<(SpeciesId, u8, u8, u32)> =
        here.wild.iter().map(|(s, a, b)| (*s, *a, *b, 8)).collect();
    table.extend(
        all()
            .iter()
            .filter(|k| k.homes.contains(&place))
            .filter(|k| here.wild.iter().all(|w| w.0 != k.species.id))
            .map(|k| {
                let often = match k.species.rarity {
                    Rarity::Common => 3,
                    Rarity::Uncommon => 2,
                    Rarity::Rare | Rarity::Legendary => 1,
                };
                (k.species.id, min, max, often)
            }),
    );
    table
}

/// Every species, in the order of their numbers.
pub fn all() -> &'static [Kin] {
    static ALL: OnceLock<Vec<Kin>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Kin> = crate::content::register()
            .iter()
            .enumerate()
            .map(|(i, row)| build(i as u16, row))
            .collect();
        let mut met = [0u8; Plan::ALL.len()];
        for stage in 0..3 {
            for kin in &mut all {
                let look = &mut kin.stages[stage];
                let n = &mut met[look.plan as usize];
                look.cut = *n;
                *n += 1;
            }
        }
        all
    })
}

/// Whether a species lives in the water: of the water, or a fish. In the wild lands they
/// are met in the lakes.
pub fn aquatic(species: SpeciesId) -> bool {
    let def = species.def();
    def.element == Element::Water
        || def.second == Some(Element::Water)
        || plan(species, 0) == Plan::Fish
}

/// All there is to know of a species.
pub fn kin(species: SpeciesId) -> &'static Kin {
    &all()[usize::from(species.number() - 1)]
}

/// The species that took the lightning or the darkness once drawn, and the element their
/// look was made for: they keep it, mark for mark.
const GUISES: [(u16, Element); 16] = [
    (3, Element::Light),
    (8, Element::Fire),
    (24, Element::Stone),
    (28, Element::Plant),
    (61, Element::Light),
    (72, Element::Light),
    (77, Element::Air),
    (91, Element::Stone),
    (95, Element::Stone),
    (102, Element::Light),
    (108, Element::Light),
    (114, Element::Air),
    (116, Element::Fairy),
    (120, Element::Fairy),
    (125, Element::Air),
    (140, Element::Water),
];

/// The element a species looks like: its own, but for [`GUISES`].
fn guise(i: u16, element: Element) -> Element {
    GUISES
        .iter()
        .find(|(n, _)| *n == i + 1)
        .map_or(element, |(_, e)| *e)
}

/// A species, from its line in the register. What the register does not say (a slight
/// difference of statistics, the berry it likes best, its habit) is drawn from its number:
/// always the same.
fn build(i: u16, row: &Row) -> Kin {
    let r = |n: u64, k: usize| roll(i, n, k);
    let [ears, tail, crest, wings, back, pattern] = row.traits;
    let [first, then, last] = row.plans;
    // Nothing else where it wears a sign.
    let worn = |spots: &[Spot], v: u8| {
        if row.signs.iter().any(|s| spots.contains(&s.spot)) {
            0
        } else {
            v
        }
    };
    let crest = worn(&[Spot::Top, Spot::Above], crest);
    let tail = worn(&[Spot::Tail], tail);
    let back = worn(&[Spot::Back], back);
    let look = Look {
        body: r(7, 8) as u8,
        ears,
        tail,
        crest,
        wings,
        back,
        pattern,
        // Clear and lively from the start.
        colors: [
            vivid(row.colors[0], 0.55),
            vivid(row.colors[1], 0.5),
            vivid(row.colors[2], 0.35),
        ],
        plan: first,
        form: form_of(row.form),
        marks: 0,
        wonders: 0,
        element: guise(i, row.element),
        head: row.head,
        signs: row.signs,
        number: i + 1,
        cut: 0,
    };
    let (base, growth) = role_stats(row.role);
    // The companion is hurt when it is found: as strong as a common one.
    let (vary, boost) = if row.role == Role::Companion {
        (0, 0)
    } else {
        (
            1,
            match row.rarity {
                Rarity::Legendary => 8,
                Rarity::Rare => 4,
                Rarity::Uncommon => 1,
                Rarity::Common => 0,
            },
        )
    };
    let d = |n: u64| vary * r(n, 3) as u16;
    let base = stats(
        base.hp + d(20) + boost * 2,
        base.attack + d(21) + boost,
        base.defense + d(22) + boost,
        base.speed + d(23) + boost,
    );
    // Those of stone and of the elements are often both.
    let sexes = match row.family {
        Family::Mineral | Family::Elemental => [25, 25, 50],
        Family::Plant | Family::Mysterious => [35, 35, 30],
        _ => [45, 45, 10],
    };
    Kin {
        species: Species {
            id: SpeciesId::ALL[usize::from(i)],
            key: row.key,
            element: row.element,
            second: row.second,
            rarity: row.rarity,
            base,
            growth,
            learnset: learnset(row.element, row.second, row.role),
            favorite: if row.role == Role::Companion {
                ItemId::SweetBerry
            } else {
                [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry][r(41, 3)]
            },
            sexes,
        },
        stages: evolve(look, [then, last], look.element, i),
        names: [
            row.name,
            leak(format!("{} {}", row.name, RANKS[0])),
            leak(format!("{} {}", row.name, RANKS[1])),
        ],
        family: row.family,
        role: row.role,
        about: row.about,
        homes: row.homes.clone(),
        lands: row.lands.clone(),
        habit: r(50, 4) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_151_species_all_different() {
        let all = all();
        assert_eq!(all.len(), 151);
        for (i, k) in all.iter().enumerate() {
            assert_eq!(usize::from(k.species.id.number()), i + 1);
            assert_eq!(kin(k.species.id).names, k.names);
            // The evolved forms keep the name of their species.
            assert!(k.names[1..].iter().all(|n| n.starts_with(k.names[0])));
        }
        // Each element has its share, with bodies of many plans.
        for e in Element::ALL {
            let of: Vec<&Kin> = all.iter().filter(|k| k.species.element == e).collect();
            assert!(of.len() >= 7, "{e:?}: {}", of.len());
            let plans: std::collections::HashSet<Plan> =
                of.iter().map(|k| k.stages[0].plan).collect();
            assert!(plans.len() >= 5, "{e:?}: {plans:?}");
            // Someone's first creature is common, of one element only.
            assert!(
                of.iter()
                    // (Those of the light and the fairies all have a second one, since the
                    // lightning and the darkness came.)
                    .any(|k| k.species.rarity == Rarity::Common
                        && (k.species.second.is_none()
                            || matches!(e, Element::Light | Element::Fairy))),
                "{e:?}"
            );
        }
        for p in Plan::ALL {
            assert!(all.iter().any(|k| k.stages[0].plan == p), "{p:?}");
        }
        // A creature of two elements learns a move of the second one too.
        let shadow = kin(SpeciesId::LUMINELLE);
        assert!(
            shadow
                .species
                .learnset
                .iter()
                .any(|(_, m)| *m == MoveId::LeafGust)
        );
        // Each place has its creatures, the ones that give it its face first.
        for p in crate::data::PLACES
            .iter()
            .filter(|p| !p.camp || p.id == PlaceId::Lake)
        {
            let table = wild_table(p.id);
            assert!(table.len() >= 25, "{:?}: {}", p.id, table.len());
            let mut ids: Vec<SpeciesId> = table.iter().map(|t| t.0).collect();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), table.len(), "{:?}: one line each", p.id);
            for (s, ..) in p.wild {
                assert!(kin(*s).homes.contains(&p.id), "{:?} {}", p.id, s.key());
            }
        }
        assert!(wild_table(PlaceId::Camp).is_empty());
    }

    #[test]
    fn the_species_that_changed_element_keep_their_look() {
        for (n, e) in GUISES {
            let k = kin(SpeciesId::from_number(n).unwrap());
            assert!(
                matches!(k.species.element, Element::Lightning | Element::Darkness),
                "{}",
                k.species.key
            );
            assert!(k.stages.iter().all(|l| l.element == e), "{}", k.species.key);
        }
        let taken = |k: &&Kin| matches!(k.species.element, Element::Lightning | Element::Darkness);
        assert_eq!(all().iter().filter(taken).count(), GUISES.len());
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
    fn no_two_species_look_alike() {
        let all = all();
        for (n, a) in all.iter().enumerate() {
            let [first, second] = a.stages[0].signs;
            assert_ne!(first.kind, second.kind, "{}", a.species.key);
            // It keeps its face and its signs whatever body it takes.
            for l in a.stages {
                assert_eq!((l.head, l.signs), (a.stages[0].head, [first, second]));
            }
            for b in &all[n + 1..] {
                let names = format!("{} {}", a.species.key, b.species.key);
                assert_ne!(first, b.stages[0].signs[0], "{names}");
                for (x, y) in a.stages.iter().zip(b.stages) {
                    // The same body at the same age: never the same face with the same
                    // sign, nor the same colours.
                    if x.plan == y.plan {
                        let same = usize::from(x.head == y.head)
                            + usize::from(x.pattern == y.pattern)
                            + usize::from(x.signs[0].kind == y.signs[0].kind) * 2
                            + usize::from(x.colors[0] == y.colors[0]) * 2;
                        assert!(same <= 1, "{names} {:?}", x.plan);
                    }
                }
            }
        }
    }

    #[test]
    fn every_line_takes_new_forms_each_its_own_way() {
        let all = all();
        let mut ways = std::collections::HashSet::new();
        let mut chains = std::collections::HashSet::new();
        let mut marked = std::collections::HashSet::new();
        for k in all {
            let [a, b, c] = k.stages;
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
            // Marks: none when it hatches, at most one at the first evolution and two at the
            // last, ones its body can wear and never over its own signs.
            assert_eq!(a.marks, 0);
            assert!(b.marks.count_ones() <= 1, "{}", k.species.key);
            assert!(c.marks.count_ones() <= 2, "{}", k.species.key);
            // A wonder at the last one, that its body can show.
            assert_eq!([a, b, c].map(|l| l.wonders.count_ones()), [0, 0, 1]);
            for l in [b, c] {
                for w in wonder::ALL {
                    assert!(!l.shows(w) || can_show(l.plan, w), "{}", k.species.key);
                }
            }
            for l in [b, c] {
                for m in mark::ALL {
                    assert!(!l.has(m) || can_wear(l.plan, &l, m), "{}", k.species.key);
                }
            }
            marked.insert(c.marks);
            assert_eq!(look(k.species.id, 2), c);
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
        // Almost every line has a chain of bodies of its own, and no two evolve alike.
        assert!(chains.len() >= 140, "{}", chains.len());
        assert!(marked.len() >= 10, "{}", marked.len());
        assert_eq!(ways.len(), all.len());
    }
}
