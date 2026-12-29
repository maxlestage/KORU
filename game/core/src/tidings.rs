//! What happens in the world, besides the player: the director of the world. A herd passes,
//! berries ripen all at once, a village celebrates or runs short, the Weave shivers. Every
//! happening has its conditions, its lands, its weight, its length and its rest before it
//! comes back ([`TIDINGS`]); which one comes, and where, is drawn from the seed of the game:
//! the same way walked always brings the same news.
//!
//! Time here is the way walked, never a clock: with the game closed, nothing goes by and
//! nothing is lost. The land around the player lives in detail; in the other lands seen, only
//! the news itself is kept, until the player goes and sees. No quest ever depends on one, and
//! nothing that happens is bad for the player: missing one costs nothing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::{ItemId, Rarity, SpeciesId};
use crate::lands::{Land, land_at};
use crate::text::Lang;
use crate::world::{self, Point};

/// What happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    /// A herd from another land passes through.
    Migration,
    /// Young ones everywhere: small, and easier to befriend.
    Nesting,
    /// A species of the land gathers in numbers.
    Gathering,
    /// The rain fills the rivers: those of the water come up.
    HighWater,
    /// Everything ripens at once: more berries on the ground.
    Bloom,
    /// Something of the ancients shows in the ground.
    Cache,
    /// A village celebrates: favours and duels pay twice.
    Festival,
    /// A village runs short: its warden asks for help.
    Shortage,
    /// The Weave shivers: the rare ones come out, the legendary ones too.
    Surge,
    /// A guardian is calm again: its land breathes, everyone is trusting.
    Renewal,
}

/// What sort of thing it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    Nature,
    Fauna,
    Discovery,
    People,
    /// Brought by what the player did, never drawn.
    Story,
    Rare,
}

pub struct TidingDef {
    pub kind: Kind,
    pub class: Class,
    /// How often it is drawn, against the others.
    pub weight: u32,
    /// How long it lasts, then how long before the same comes back (decimetres walked).
    pub length: u32,
    pub rest: u32,
    /// Where it can happen (empty: anywhere).
    pub lands: &'static [Land],
}

const fn tiding(
    kind: Kind,
    class: Class,
    weight: u32,
    length: u32,
    rest: u32,
    lands: &'static [Land],
) -> TidingDef {
    TidingDef {
        kind,
        class,
        weight,
        length,
        rest,
        lands,
    }
}

pub const TIDINGS: [TidingDef; 10] = {
    use Class::*;
    use Kind::*;
    use Land::*;
    [
        tiding(
            Migration,
            Fauna,
            12,
            14_000,
            30_000,
            &[
                Origins, Mists, Nereids, DarkWood, RedAsh, WhiteRealm, Obsidian, Awakening,
            ],
        ),
        tiding(Nesting, Fauna, 10, 12_000, 30_000, &[]),
        tiding(Gathering, Fauna, 10, 12_000, 25_000, &[]),
        tiding(
            HighWater,
            Nature,
            30,
            8_000,
            25_000,
            &[Origins, Mists, Nereids, DarkWood, Azure],
        ),
        tiding(
            Bloom,
            Nature,
            12,
            12_000,
            30_000,
            &[Origins, DarkWood, Nereids, Obsidian, Azure, Awakening],
        ),
        tiding(Cache, Discovery, 10, 20_000, 25_000, &[]),
        tiding(Festival, People, 10, 16_000, 40_000, &[]),
        tiding(Shortage, People, 9, 20_000, 40_000, &[]),
        tiding(Surge, Rare, 3, 8_000, 80_000, &[]),
        tiding(Renewal, Story, 0, 20_000, 0, &[]),
    ]
};

impl Kind {
    pub fn def(self) -> &'static TidingDef {
        TIDINGS
            .iter()
            .find(|d| d.kind == self)
            .expect("every kind is defined")
    }

    pub fn icon(self) -> &'static str {
        match self {
            Kind::Migration => "🐾",
            Kind::Nesting => "🥚",
            Kind::Gathering => "🎶",
            Kind::HighWater => "🌊",
            Kind::Bloom => "🌸",
            Kind::Cache => "🏺",
            Kind::Festival => "🎉",
            Kind::Shortage => "🧺",
            Kind::Surge => "🌀",
            Kind::Renewal => "🌈",
        }
    }

    /// Easier to befriend the creatures of the land meanwhile.
    pub fn trusting(self) -> bool {
        matches!(self, Kind::Nesting | Kind::Renewal)
    }
}

/// Something that happens in a land now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tiding {
    pub kind: Kind,
    pub land: Land,
    /// Where to go and see.
    pub at: Point,
    /// Until how far the player will have walked (see `Game::walked`).
    pub until: u32,
    /// The species it is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub species: Option<SpeciesId>,
    /// What is asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<(ItemId, u16)>,
    /// What there was to find or to give is done.
    #[serde(default)]
    pub done: bool,
}

/// The happenings of a game: those of now, and when each last ended.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tidings {
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub now: Vec<Tiding>,
    #[serde(default)]
    pub last: BTreeMap<Kind, u32>,
}

/// How far the player walks between two looks of the director (decimetres).
pub const EVERY: u32 = 5_000;

/// How many things happen at once, at most: one per land, never a list to go through.
pub const AT_ONCE: usize = 3;

/// What the director looks at to choose.
pub struct Scene<'a> {
    pub walked: u32,
    pub position: Point,
    pub raining: bool,
    /// The lands seen.
    pub lands: &'a [Land],
    /// How many guardians are calm.
    pub calmed: usize,
}

fn roll(seed: u64, a: u64, b: u64) -> u64 {
    let mut x = seed
        ^ a.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ b.wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ 0x5bd1_e995;
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 32)
}

impl Tidings {
    /// What happens in a land now.
    pub fn of(&self, land: Land) -> Option<&Tiding> {
        self.now.iter().find(|t| t.land == land)
    }

    /// Those that are over: taken away.
    pub fn end(&mut self, walked: u32) -> Vec<Tiding> {
        let (over, now): (Vec<Tiding>, Vec<Tiding>) =
            self.now.drain(..).partition(|t| walked >= t.until);
        self.now = now;
        for t in &over {
            self.last.insert(t.kind, walked);
        }
        over
    }

    /// Whether a kind can come in a land now: what the seed never decides alone.
    fn fits(&self, d: &TidingDef, land: Land, scene: &Scene<'_>) -> bool {
        let rested = self
            .last
            .get(&d.kind)
            .is_none_or(|at| scene.walked >= at.saturating_add(d.rest));
        let ready = match d.kind {
            Kind::HighWater => scene.raining,
            Kind::Surge => scene.lands.len() >= 3 || scene.calmed > 0,
            _ => true,
        };
        d.weight > 0
            && rested
            && ready
            && (d.lands.is_empty() || d.lands.contains(&land))
            && !self.now.iter().any(|t| t.kind == d.kind)
    }

    /// The look of the director: maybe something new, in the land around the player more
    /// often than in the others they have seen.
    pub fn look(&mut self, scene: &Scene<'_>) -> Option<Tiding> {
        if self.now.len() >= AT_ONCE || scene.lands.is_empty() {
            return None;
        }
        let k = u64::from(scene.walked / EVERY);
        let luck = |n: u64| roll(self.seed, k, n);
        let here = land_at(scene.position);
        let land = if luck(1) % 10 < 6 {
            here
        } else {
            scene.lands[(luck(2) % scene.lands.len() as u64) as usize]
        };
        if self.of(land).is_some() || !scene.lands.contains(&land) {
            return None;
        }
        let list: Vec<&TidingDef> = TIDINGS
            .iter()
            .filter(|d| self.fits(d, land, scene))
            .collect();
        let total: u32 = list.iter().map(|d| d.weight).sum();
        if total == 0 {
            return None;
        }
        let mut at = (luck(3) % u64::from(total)) as u32;
        let d = list.into_iter().find(|d| {
            if at < d.weight {
                true
            } else {
                at -= d.weight;
                false
            }
        })?;
        Some(self.begin(d.kind, land, scene.walked, scene.position))
    }

    /// Something begins in a land.
    pub fn begin(&mut self, kind: Kind, land: Land, walked: u32, position: Point) -> Tiding {
        let luck = |n: u64| roll(self.seed, u64::from(walked), 100 + n);
        let pick = |list: Vec<SpeciesId>| -> Option<SpeciesId> {
            (!list.is_empty()).then(|| list[(luck(1) % list.len() as u64) as usize])
        };
        let ordinary = |s: &SpeciesId| {
            *s != SpeciesId::COMPANION
                && s.def().rarity != Rarity::Legendary
                && !crate::kin::aquatic(*s)
        };
        let species = match kind {
            Kind::Migration => pick(
                SpeciesId::ALL
                    .into_iter()
                    .filter(|s| ordinary(s) && !land.is_home_of(*s))
                    .collect(),
            ),
            Kind::Gathering => pick(
                SpeciesId::ALL
                    .into_iter()
                    .filter(|s| ordinary(s) && land.is_home_of(*s))
                    .collect(),
            ),
            _ => None,
        };
        let item = (kind == Kind::Shortage).then(|| {
            let items = [
                ItemId::SweetBerry,
                ItemId::SourBerry,
                ItemId::SpicyBerry,
                ItemId::Tea,
            ];
            (items[(luck(2) % 4) as usize], 3 + (luck(3) % 2) as u16)
        });
        let village = crate::story::settlement(land.def().village).expect("its village");
        let at = match kind {
            Kind::Festival => village.at,
            Kind::Shortage => crate::lands::warden(land).at,
            _ => {
                // A little way off in this land; in another, not far from its heart.
                let (from, near) = if land_at(position) == land {
                    (position, 900.0)
                } else {
                    (land.def().center, 600.0)
                };
                (0..24)
                    .map(|n| {
                        let a = (luck(10 + n) % 3600) as f64 / 3600.0 * std::f64::consts::TAU;
                        let d = near + (luck(40 + n) % 700) as f64;
                        [
                            from[0] + (a.cos() * d) as i32,
                            from[1] + (a.sin() * d) as i32,
                        ]
                    })
                    .find(|p| {
                        land_at(*p) == land
                            && !world::in_valley(*p)
                            && !world::deep_water(*p)
                            && crate::story::settlements_near(*p, 60).is_empty()
                            && crate::lands::sites_near(*p, 300).next().is_none()
                    })
                    .unwrap_or(land.def().heart)
            }
        };
        let t = Tiding {
            kind,
            land,
            at,
            until: walked.saturating_add(kind.def().length),
            species,
            item,
            done: false,
        };
        self.now.retain(|o| o.land != land);
        self.now.push(t.clone());
        t
    }
}

/// The words of a kind: its name, what it means for the player, how it ends. `{s}` is the
/// species, `{v}` the village, `{w}` its warden, `{i}` what is asked for.
fn words(kind: Kind) -> [[&'static str; 3]; 3] {
    match kind {
        Kind::Migration => [
            ["Migration", "Migration", "Migración"],
            [
                "Un troupeau de {s} traverse la région. Il ne vit pas ici\u{a0}: profites-en pour le rencontrer.",
                "A herd of {s} is crossing the land. It does not live here: now is the time to meet it.",
                "Un rebaño de {s} cruza la región. No vive aquí: aprovecha para conocerlo.",
            ],
            [
                "Le troupeau est reparti, sans se retourner.",
                "The herd has moved on, without looking back.",
                "El rebaño se ha ido, sin mirar atrás.",
            ],
        ],
        Kind::Nesting => [
            [
                "Saison des petits",
                "Season of the young",
                "Temporada de crías",
            ],
            [
                "Les petits sortent des nids. Ils sont curieux, et bien plus faciles à apprivoiser.",
                "The young are leaving the nests. They are curious, and much easier to befriend.",
                "Las crías salen de los nidos. Son curiosas, y mucho más fáciles de amistar.",
            ],
            [
                "Les petits ont grandi. Les nids sont vides.",
                "The young have grown. The nests are empty.",
                "Las crías han crecido. Los nidos están vacíos.",
            ],
        ],
        Kind::Gathering => [
            ["Rassemblement", "Gathering", "Reunión"],
            [
                "Des {s} se rassemblent par dizaines, et leurs chants portent loin.",
                "Dozens of {s} are gathering, and their songs carry far.",
                "Decenas de {s} se reúnen, y sus cantos llegan lejos.",
            ],
            [
                "Le rassemblement s'est dispersé.",
                "The gathering has broken up.",
                "La reunión se ha dispersado.",
            ],
        ],
        Kind::HighWater => [
            ["Les eaux montent", "Rising waters", "Las aguas suben"],
            [
                "La pluie a gonflé les eaux\u{a0}: les créatures aquatiques remontent jusque dans les terres.",
                "The rain has swollen the waters: the creatures of the water come far inland.",
                "La lluvia ha hinchado las aguas: las criaturas acuáticas suben tierra adentro.",
            ],
            [
                "Les eaux sont redescendues.",
                "The waters have gone down.",
                "Las aguas han bajado.",
            ],
        ],
        Kind::Bloom => [
            ["Grande floraison", "Great bloom", "Gran floración"],
            [
                "Tout mûrit en même temps\u{a0}: il y a deux fois plus de baies par terre.",
                "Everything ripens at once: there are twice as many berries on the ground.",
                "Todo madura a la vez: hay el doble de bayas en el suelo.",
            ],
            [
                "Les dernières fleurs sont tombées.",
                "The last flowers have fallen.",
                "Han caído las últimas flores.",
            ],
        ],
        Kind::Cache => [
            [
                "Vestige découvert",
                "Relic uncovered",
                "Vestigio descubierto",
            ],
            [
                "Le sol a glissé, et une jarre des anciens affleure. Approche-toi, elle t'attend.",
                "The ground has slipped, and a jar of the ancients shows. Come closer, it is waiting for you.",
                "El suelo se ha deslizado, y asoma una vasija de los antiguos. Acércate, te espera.",
            ],
            [
                "Le sable a recouvert le vestige.",
                "The ground has closed over the relic.",
                "La tierra ha cubierto el vestigio.",
            ],
        ],
        Kind::Festival => [
            ["Fête à {v}", "Festival in {v}", "Fiesta en {v}"],
            [
                "Lampions, musique et tables dehors\u{a0}: les services et les duels rapportent le double.",
                "Lanterns, music and tables outside: favours and duels pay twice.",
                "Farolillos, música y mesas fuera: los favores y los duelos pagan el doble.",
            ],
            [
                "La fête est finie. On balaie les confettis.",
                "The festival is over. They are sweeping up the confetti.",
                "La fiesta ha terminado. Barren el confeti.",
            ],
        ],
        Kind::Shortage => [
            ["Pénurie à {v}", "Shortage in {v}", "Escasez en {v}"],
            [
                "Le village manque de tout. {w} demande {i}.",
                "The village is short of everything. {w} asks for {i}.",
                "Al pueblo le falta de todo. {w} pide {i}.",
            ],
            [
                "Une caravane est arrivée\u{a0}: le village ne manque plus de rien.",
                "A caravan has arrived: the village lacks nothing now.",
                "Ha llegado una caravana: al pueblo ya no le falta nada.",
            ],
        ],
        Kind::Surge => [
            [
                "Frisson de la Trame",
                "Shiver of the Weave",
                "Escalofrío de la Trama",
            ],
            [
                "L'air vibre. Les créatures rares sortent, et même les légendaires se montrent.",
                "The air hums. The rare creatures come out, and even the legendary ones show themselves.",
                "El aire vibra. Salen las criaturas raras, y hasta las legendarias se dejan ver.",
            ],
            [
                "L'air ne vibre plus. Tout a l'air ordinaire, presque.",
                "The air is still. Everything looks ordinary, almost.",
                "El aire ya no vibra. Todo parece normal, casi.",
            ],
        ],
        Kind::Renewal => [
            ["Renouveau", "Renewal", "Renacer"],
            [
                "La région respire depuis que son gardien est apaisé\u{a0}: toutes ses créatures sont confiantes.",
                "The land has been breathing since its guardian calmed down: all its creatures are trusting.",
                "La región respira desde que su guardián está en calma: todas sus criaturas confían.",
            ],
            [
                "La région a repris sa vie de tous les jours, en mieux.",
                "The land is back to its everyday life, only better.",
                "La región ha vuelto a su vida de siempre, pero mejor.",
            ],
        ],
    }
}

/// The name of a happening: « Fête à Forgeval ».
pub fn title(kind: Kind, land: Land, lang: Lang) -> String {
    let village = land.def().village;
    let name = crate::story::settlement(village)
        .map_or("", |s| crate::tales::settlement(s.index, s.kind, lang));
    words(kind)[0][lang as usize].replace("{v}", name)
}

/// What a happening means for the player.
pub fn detail(t: &Tiding, lang: Lang) -> String {
    let mut said = words(t.kind)[1][lang as usize].to_owned();
    if let Some(s) = t.species {
        let name = crate::text::species(s, 0);
        // « Un troupeau d'Équilor ».
        if lang == Lang::Fr && name.starts_with(['A', 'E', 'É', 'I', 'O', 'U', 'Y']) {
            said = said.replace("de {s}", "d'{s}");
        }
        said = said.replace("{s}", name);
    }
    if let Some((item, count)) = t.item {
        let what = if count > 1 {
            crate::text::item_plural(item, lang)
        } else {
            crate::text::item(item, lang)
        };
        said = said.replace("{i}", &format!("{count} {}", crate::atlas::mid(what)));
    }
    said.replace("{w}", crate::atlas::warden(t.land))
}

/// How a happening ends.
pub fn ended(kind: Kind, lang: Lang) -> &'static str {
    words(kind)[2][lang as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(seed: u64, lands: &[Land], raining: bool, looks: u32) -> Vec<Tiding> {
        let mut all = Tidings {
            seed,
            ..Tidings::default()
        };
        let mut seen = Vec::new();
        for k in 1..=looks {
            let walked = k * EVERY;
            all.end(walked);
            let scene = Scene {
                walked,
                position: lands[k as usize % lands.len()].def().center,
                raining,
                lands,
                calmed: 0,
            };
            seen.extend(all.look(&scene));
            assert!(all.now.len() <= AT_ONCE);
            // One per land, one of each kind at a time.
            for (i, t) in all.now.iter().enumerate() {
                assert!(
                    all.now[i + 1..]
                        .iter()
                        .all(|o| o.land != t.land && o.kind != t.kind)
                );
            }
        }
        seen
    }

    #[test]
    fn every_kind_is_told_and_rests_before_it_comes_back() {
        let kinds: std::collections::HashSet<Kind> = TIDINGS.iter().map(|d| d.kind).collect();
        assert_eq!(kinds.len(), TIDINGS.len());
        for d in &TIDINGS {
            assert!(d.length > 0 && (d.class == Class::Story) == (d.weight == 0));
        }
        let mut last: BTreeMap<Kind, u32> = BTreeMap::new();
        for t in walk(7, &Land::ALL, false, 4000) {
            let start = t.until - t.kind.def().length;
            if let Some(end) = last.insert(t.kind, t.until) {
                assert!(start >= end + t.kind.def().rest - EVERY, "{t:?}");
            }
        }
        // Over a long way, every kind that can come does.
        assert_eq!(last.len(), TIDINGS.len() - 2, "{:?}", last.keys());
    }

    #[test]
    fn the_same_way_walked_brings_the_same_news() {
        let (a, b) = (
            walk(3, &Land::ALL, true, 300),
            walk(3, &Land::ALL, true, 300),
        );
        assert_eq!(a, b);
        assert_ne!(a, walk(4, &Land::ALL, true, 300));
        assert!(a.iter().any(|t| t.kind == Kind::HighWater));
    }

    #[test]
    fn a_happening_is_in_its_land_and_can_be_reached() {
        for seed in 0..12 {
            for t in walk(seed, &Land::ALL, true, 120) {
                let d = t.kind.def();
                assert!(d.lands.is_empty() || d.lands.contains(&t.land), "{t:?}");
                assert_eq!(land_at(t.at), t.land, "{t:?}");
                assert!(!world::deep_water(t.at), "{t:?}");
                if let Some(s) = t.species {
                    assert_eq!(t.land.is_home_of(s), t.kind == Kind::Gathering, "{t:?}");
                }
                assert_eq!(t.item.is_some(), t.kind == Kind::Shortage);
            }
        }
    }

    #[test]
    fn every_happening_is_told_whole_in_every_language() {
        let mut all = Tidings::default();
        for (n, d) in TIDINGS.iter().enumerate() {
            let land = d.lands.first().copied().unwrap_or(Land::RedAsh);
            let t = all.begin(d.kind, land, n as u32 * 7000, [0, 0]);
            let mut seen = std::collections::HashSet::new();
            for lang in Lang::ALL {
                for said in [
                    title(d.kind, land, lang),
                    detail(&t, lang),
                    ended(d.kind, lang).to_owned(),
                ] {
                    assert!(!said.contains(['{', '}']) && said.len() > 5, "{said}");
                    seen.insert(said);
                }
            }
            assert!(seen.len() >= 7, "{:?}", d.kind);
        }
    }

    #[test]
    fn at_first_only_the_first_land_has_news() {
        for t in walk(5, &[Land::Origins], false, 200) {
            assert_eq!(t.land, Land::Origins);
            assert_ne!(t.kind, Kind::Surge, "it waits for a traveller");
        }
    }
}
