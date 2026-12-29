//! The content of the game kept as data, and what checks it before it is used: the register
//! of the species (`content/especes.csv`). A wrong line is told with its number and its
//! column, never guessed; the tests refuse it before it ships.

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::data::{Element, PlaceId, Rarity, SpeciesId};
use crate::kin::Plan;
use crate::sign::{Head, Sign};

const SPECIES: &str = include_str!("../content/especes.csv");

/// The family of a species: a category of design, not its element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    Land,
    Plant,
    Water,
    Air,
    Mineral,
    Elemental,
    Mysterious,
    Ancient,
}

impl Family {
    /// Every family, and how many species it holds.
    pub const ALL: [(Family, usize); 8] = [
        (Family::Land, 28),
        (Family::Plant, 16),
        (Family::Water, 22),
        (Family::Air, 18),
        (Family::Mineral, 15),
        (Family::Elemental, 18),
        (Family::Mysterious, 14),
        (Family::Ancient, 20),
    ];
}

/// What a species is good at in battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Sturdy,
    Swift,
    Strong,
    Balanced,
    Support,
    /// The hurt creature found at the start: only one has this role.
    Companion,
}

/// A line of the register.
#[derive(Clone, Debug)]
pub struct Row {
    pub name: &'static str,
    /// Its name without accents, in small letters.
    pub key: &'static str,
    pub family: Family,
    pub element: Element,
    pub second: Option<Element>,
    pub rarity: Rarity,
    pub role: Role,
    /// Its three bodies.
    pub plans: [Plan; 3],
    /// Ears, tail, crest, wings, back, pattern (see [`crate::kin::Look`]).
    pub traits: [u8; 6],
    /// Head, legs, length, snout.
    pub form: [u8; 4],
    /// Its face, and its two signs: no other species has the same first one.
    pub head: Head,
    pub signs: [Sign; 2],
    /// Body, belly and accent.
    pub colors: [&'static str; 3],
    pub homes: Vec<PlaceId>,
    /// The great lands where it is met (none for the companion alone).
    pub lands: Vec<crate::lands::Land>,
    /// In French, English and Spanish.
    pub about: [&'static str; 3],
}

/// What is wrong in a content file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentError {
    /// A line has not the right number of columns.
    Columns { line: usize, found: usize },
    /// A value that means nothing in its column.
    Value {
        line: usize,
        column: &'static str,
        value: String,
    },
    /// The numbers must follow one another, from KOR-001.
    Number { line: usize, expected: String },
    /// Two species with the same name.
    Twice { line: usize, name: String },
    /// Not as many species as there must be, in all or in a family.
    Count {
        what: String,
        expected: usize,
        found: usize,
    },
}

impl std::fmt::Display for ContentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContentError::Columns { line, found } => {
                write!(f, "line {line}: {found} columns instead of {COLUMNS}")
            }
            ContentError::Value {
                line,
                column,
                value,
            } => write!(f, "line {line}, column {column}: `{value}` is not known"),
            ContentError::Number { line, expected } => {
                write!(f, "line {line}: {expected} expected")
            }
            ContentError::Twice { line, name } => write!(f, "line {line}: {name} is there twice"),
            ContentError::Count {
                what,
                expected,
                found,
            } => write!(f, "{what}: {found} species instead of {expected}"),
        }
    }
}

impl std::error::Error for ContentError {}

const COLUMNS: usize = 18;

fn family(s: &str) -> Option<Family> {
    Some(match s {
        "Terrestre" => Family::Land,
        "Vegetale" => Family::Plant,
        "Aquatique" => Family::Water,
        "Aerienne" => Family::Air,
        "Minerale" => Family::Mineral,
        "Elementaire" => Family::Elemental,
        "Mysterieuse" => Family::Mysterious,
        "Ancienne" => Family::Ancient,
        _ => return None,
    })
}

fn element(s: &str) -> Option<Element> {
    Some(match s {
        "Plante" => Element::Plant,
        "Pierre" => Element::Stone,
        "Lumiere" => Element::Light,
        "Eau" => Element::Water,
        "Feu" => Element::Fire,
        "Air" => Element::Air,
        "Fee" => Element::Fairy,
        "Glace" => Element::Ice,
        "Foudre" => Element::Lightning,
        "Tenebres" => Element::Darkness,
        _ => return None,
    })
}

fn rarity(s: &str) -> Option<Rarity> {
    Some(match s {
        "Commune" => Rarity::Common,
        "PeuCommune" => Rarity::Uncommon,
        "Rare" => Rarity::Rare,
        "Legendaire" => Rarity::Legendary,
        _ => return None,
    })
}

fn role(s: &str) -> Option<Role> {
    Some(match s {
        "Robuste" => Role::Sturdy,
        "Vif" => Role::Swift,
        "Fort" => Role::Strong,
        "Equilibre" => Role::Balanced,
        "Soutien" => Role::Support,
        "Compagne" => Role::Companion,
        _ => return None,
    })
}

fn plan(s: &str) -> Option<Plan> {
    Some(match s {
        "Boule" => Plan::Blob,
        "Bete" => Plan::Beast,
        "Debout" => Plan::Biped,
        "Oiseau" => Plan::Bird,
        "Poisson" => Plan::Fish,
        "Serpent" => Plan::Serpent,
        "Insecte" => Plan::Bug,
        "Crabe" => Plan::Crab,
        "Meduse" => Plan::Jelly,
        "Colosse" => Plan::Golem,
        "Pousse" => Plan::Sprout,
        "Grenouille" => Plan::Frog,
        "Esprit" => Plan::Wisp,
        "Dragon" => Plan::Dragon,
        "Tortue" => Plan::Turtle,
        "Papillon" => Plan::Moth,
        "Longcou" => Plan::LongNeck,
        "Phoque" => Plan::Seal,
        "Escargot" => Plan::Snail,
        "Pieuvre" => Plan::Octopus,
        "Raie" => Plan::Ray,
        "Champignon" => Plan::Mushroom,
        "Nuage" => Plan::Cloud,
        "Chenille" => Plan::Caterpillar,
        "Manchot" => Plan::Penguin,
        "Chauvesouris" => Plan::Bat,
        "Scorpion" => Plan::Scorpion,
        "Cactus" => Plan::Cactus,
        "Herisson" => Plan::Hedgehog,
        "Kangourou" => Plan::Hopper,
        "Etoile" => Plan::Star,
        "Totem" => Plan::Totem,
        _ => return None,
    })
}

fn place(s: &str) -> Option<PlaceId> {
    Some(match s {
        "Meadow" => PlaceId::Meadow,
        "River" => PlaceId::River,
        "Grove" => PlaceId::Grove,
        "Cave" => PlaceId::Cave,
        "Cliffs" => PlaceId::Cliffs,
        "Lake" => PlaceId::Lake,
        "Summit" => PlaceId::Summit,
        _ => return None,
    })
}

/// Digits, each at most the one of `most` at its place.
fn digits<const N: usize>(s: &str, most: [u8; N]) -> Option<[u8; N]> {
    let list: Vec<u8> = s
        .chars()
        .map(|c| c.to_digit(10).map(|d| d as u8))
        .collect::<Option<_>>()?;
    let list: [u8; N] = list.try_into().ok()?;
    list.iter().zip(most).all(|(d, m)| *d <= m).then_some(list)
}

fn colour(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Small letters without accents, for the keys.
fn key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'à' | 'â' => 'a',
            'ô' => 'o',
            'î' | 'ï' => 'i',
            'û' | 'ù' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// One line, its columns in order; `None` for the column that is wrong.
fn read_row(line: usize, text: &'static str) -> Result<Row, ContentError> {
    let c: Vec<&'static str> = text.split(';').collect();
    let c: [&'static str; COLUMNS] = c.try_into().map_err(|c: Vec<_>| ContentError::Columns {
        line,
        found: c.len(),
    })?;
    let wrong = |column: &'static str, value: &str| ContentError::Value {
        line,
        column,
        value: value.to_owned(),
    };
    let name = c[1];
    let plain = key(name);
    if plain.len() < 3 || !plain.chars().all(|c| c.is_ascii_lowercase()) {
        return Err(wrong("nom", name));
    }
    let rarity = rarity(c[5]).ok_or_else(|| wrong("rarete", c[5]))?;
    let element_of = |s: &'static str| element(s).ok_or_else(|| wrong("element", s));
    let main = element_of(c[3])?;
    let second = if c[4].is_empty() {
        None
    } else {
        Some(
            element(c[4])
                .filter(|e| *e != main)
                .ok_or_else(|| wrong("second", c[4]))?,
        )
    };
    // Three bodies, all different: an evolution is seen at a glance.
    let plans: [Plan; 3] = c[7]
        .split('>')
        .map(plan)
        .collect::<Option<Vec<_>>>()
        .and_then(|p| p.try_into().ok())
        .filter(|[a, b, c]: &[Plan; 3]| a != b && b != c && a != c)
        .ok_or_else(|| wrong("formes", c[7]))?;
    let colors: [&'static str; 3] = c[12]
        .split(' ')
        .collect::<Vec<_>>()
        .try_into()
        .ok()
        .filter(|l: &[&str; 3]| l.iter().all(|c| colour(c)))
        .ok_or_else(|| wrong("couleurs", c[12]))?;
    let signs: [Sign; 2] = c[11]
        .split(' ')
        .map(Sign::read)
        .collect::<Option<Vec<_>>>()
        .and_then(|s| s.try_into().ok())
        .filter(|[a, b]: &[Sign; 2]| a.kind != b.kind && a.spot != b.spot)
        .ok_or_else(|| wrong("signes", c[11]))?;
    let homes: Vec<PlaceId> = c[13]
        .split_whitespace()
        .map(place)
        .collect::<Option<_>>()
        .ok_or_else(|| wrong("lieux", c[13]))?;
    let fits = if rarity == Rarity::Legendary {
        homes.is_empty()
    } else {
        homes.len() == 2 && homes[0] != homes[1]
    };
    if !fits {
        return Err(wrong("lieux", c[13]));
    }
    let lands: Vec<crate::lands::Land> = c[14]
        .split_whitespace()
        .map(crate::lands::Land::from_key)
        .collect::<Option<_>>()
        .filter(|l: &Vec<_>| l.is_empty() == (c[6] == "Compagne"))
        .ok_or_else(|| wrong("regions", c[14]))?;
    for (column, text) in [("fr", c[15]), ("en", c[16]), ("es", c[17])] {
        if !text.ends_with('.') {
            return Err(wrong(column, text));
        }
    }
    Ok(Row {
        name,
        key: leak(plain),
        family: family(c[2]).ok_or_else(|| wrong("famille", c[2]))?,
        element: main,
        second,
        rarity,
        role: role(c[6]).ok_or_else(|| wrong("role", c[6]))?,
        plans,
        traits: digits(c[8], [3, 4, 5, 2, 3, 9]).ok_or_else(|| wrong("traits", c[8]))?,
        form: digits(c[9], [3; 4]).ok_or_else(|| wrong("proportions", c[9]))?,
        head: Head::read(c[10]).ok_or_else(|| wrong("tete", c[10]))?,
        signs,
        colors,
        homes,
        lands,
        // French keeps its colon on the line of the word before it.
        about: [leak(c[15].replace(" :", "\u{a0}:")), c[16], c[17]],
    })
}

/// Reads a register of species; every mistake at once, so that they are mended together.
pub fn read(text: &'static str) -> Result<Vec<Row>, Vec<ContentError>> {
    let mut errors = Vec::new();
    let mut rows: Vec<Row> = Vec::new();
    let mut names = HashSet::new();
    let mut number = 0;
    // The first line that is not a remark names the columns.
    let lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .skip(1);
    for (i, l) in lines {
        let line = i + 1;
        number += 1;
        let expected = format!("KOR-{number:03}");
        if l.split(';').next() != Some(expected.as_str()) {
            errors.push(ContentError::Number { line, expected });
        }
        match read_row(line, l) {
            Ok(row) => {
                if !names.insert(row.key) {
                    errors.push(ContentError::Twice {
                        line,
                        name: row.name.to_owned(),
                    });
                }
                rows.push(row);
            }
            Err(e) => errors.push(e),
        }
    }
    let mut count = |what: String, expected: usize, found: usize| {
        if found != expected {
            errors.push(ContentError::Count {
                what,
                expected,
                found,
            });
        }
    };
    count("the register".into(), SpeciesId::COUNT, rows.len());
    for (f, expected) in Family::ALL {
        let found = rows.iter().filter(|r| r.family == f).count();
        count(format!("{f:?}"), expected, found);
    }
    let companions = rows.iter().filter(|r| r.role == Role::Companion).count();
    count("the companion".into(), 1, companions);
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

/// The register of the game.
pub fn register() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| read(SPECIES).expect("the register is checked by the tests"))
}

// ----- The saves of the first version ----------------------------------------------------

/// The ten species the first version called by name, in its order.
const FORMER_NAMES: [&str; 10] = [
    "Fernu", "Pebbo", "Lumi", "Ondo", "Braiso", "Plumo", "Glimmi", "Ruisso", "Mousso", "Ventou",
];

/// The 493 species of the first version, in its order (the ten above, then the ones built
/// from their number), and the number of the one each becomes: always of the same element,
/// so that its moves still suit it, and as close as can be by its body, its second element
/// and its rarity. This table never changes: saves are read with it.
#[rustfmt::skip]
const FORMER: [u8; 493] = [
    150, 85, 41, 45, 5, 71, 76, 62, 23, 79, 33, 9, 108, 46, 20, 68,
    123, 103, 37, 87, 76, 54, 5, 67, 116, 15, 1, 18, 72, 49, 20, 73,
    116, 74, 11, 23, 102, 22, 8, 75, 120, 16, 7, 92, 76, 47, 106, 105,
    117, 15, 28, 87, 76, 55, 5, 73, 118, 16, 34, 85, 64, 55, 100, 68,
    120, 103, 1, 18, 108, 52, 106, 26, 118, 15, 7, 87, 64, 58, 112, 14,
    120, 94, 44, 87, 102, 48, 20, 81, 123, 109, 44, 9, 64, 45, 112, 69,
    96, 103, 1, 12, 108, 46, 5, 105, 120, 103, 44, 148, 128, 66, 112, 73,
    118, 16, 37, 9, 72, 52, 13, 105, 120, 59, 44, 92, 64, 66, 8, 14,
    117, 94, 39, 87, 76, 55, 13, 77, 123, 94, 11, 89, 3, 48, 20, 111,
    119, 59, 33, 2, 128, 55, 106, 14, 118, 59, 39, 90, 76, 50, 112, 80,
    123, 15, 7, 9, 41, 55, 106, 70, 120, 16, 44, 85, 72, 22, 112, 14,
    121, 94, 39, 2, 124, 51, 112, 81, 123, 94, 1, 2, 3, 47, 100, 67,
    121, 103, 42, 148, 108, 50, 10, 82, 116, 59, 32, 87, 76, 49, 100, 69,
    122, 74, 37, 90, 128, 22, 8, 68, 126, 94, 39, 97, 64, 22, 8, 26,
    121, 103, 37, 21, 76, 55, 100, 138, 118, 74, 37, 89, 72, 45, 112, 71,
    120, 16, 7, 110, 108, 50, 112, 80, 121, 83, 34, 92, 128, 49, 100, 111,
    116, 109, 11, 85, 102, 47, 93, 73, 96, 74, 33, 137, 72, 49, 8, 105,
    118, 59, 27, 2, 3, 50, 5, 6, 116, 15, 39, 148, 102, 65, 93, 114,
    118, 94, 37, 97, 41, 52, 100, 73, 119, 103, 28, 4, 102, 49, 100, 105,
    120, 59, 1, 21, 61, 45, 10, 67, 116, 15, 37, 12, 64, 22, 135, 114,
    122, 94, 42, 85, 124, 50, 13, 73, 126, 94, 39, 88, 64, 55, 20, 81,
    119, 83, 31, 86, 115, 101, 112, 69, 120, 109, 34, 9, 41, 66, 100, 146,
    96, 74, 11, 9, 128, 48, 106, 84, 121, 109, 7, 139, 76, 55, 106, 14,
    122, 109, 25, 89, 76, 50, 112, 70, 118, 103, 36, 2, 64, 53, 112, 105,
    126, 16, 28, 18, 41, 48, 106, 68, 116, 103, 42, 86, 72, 133, 10, 111,
    116, 83, 25, 9, 132, 52, 13, 81, 121, 136, 38, 87, 64, 50, 135, 84,
    118, 136, 34, 90, 124, 50, 100, 73, 120, 15, 33, 85, 115, 50, 93, 111,
    118, 94, 28, 88, 128, 22, 106, 138, 127, 103, 39, 88, 3, 22, 8, 68,
    121, 74, 27, 18, 108, 50, 106, 75, 118, 59, 11, 4, 72, 49, 100, 81,
    122, 59, 34, 21, 3, 54, 106, 111, 123, 16, 11, 87, 61, 50, 106, 77,
    117, 15, 1, 90, 64, 46, 5, 105, 131, 83, 7, 89, 108,
];

/// What a species of the first version has become, by its place in the list of then.
pub fn former(index: usize) -> Option<SpeciesId> {
    SpeciesId::from_number(u16::from(*FORMER.get(index)?))
}

/// The same, for the ten it called by name.
pub fn former_named(name: &str) -> Option<SpeciesId> {
    former(FORMER_NAMES.iter().position(|n| *n == name)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_register_is_whole() {
        let rows = read(SPECIES).unwrap_or_else(|e| {
            let all: Vec<String> = e.iter().map(ToString::to_string).collect();
            panic!("{}", all.join("\n"))
        });
        assert_eq!(rows.len(), 151);
        assert_eq!(Family::ALL.iter().map(|f| f.1).sum::<usize>(), 151);
        assert_eq!(rows[0].name, "Brindor");
        assert_eq!(rows[149].role, Role::Companion);
        assert_eq!((rows[150].name, rows[150].key), ("Originéa", "originea"));
        // The ancient ones are the legendary ones.
        for r in &rows {
            assert_eq!(
                r.family == Family::Ancient,
                r.rarity == Rarity::Legendary,
                "{}",
                r.name
            );
        }
    }

    #[test]
    fn a_wrong_line_is_refused_and_told() {
        let with = |from: &str, to: &str| -> Vec<ContentError> {
            let text = SPECIES.replacen(from, to, 1);
            assert_ne!(text, SPECIES);
            read(leak(text)).expect_err("a wrong register")
        };
        let column = |e: &[ContentError]| match &e[0] {
            ContentError::Value { column, .. } => *column,
            other => panic!("{other}"),
        };
        assert_eq!(
            column(&with("Bete>Debout>Dragon", "Bete>Bete>Dragon")),
            "formes"
        );
        assert_eq!(column(&with("#8fcf6a", "#8fcf6")), "couleurs");
        assert_eq!(column(&with("Meadow Grove", "Meadow Moon")), "lieux");
        assert_eq!(column(&with("origins darkwood", "origins moon")), "regions");
        assert_eq!(column(&with(";Rongeur;", ";Dent;")), "tete");
        assert_eq!(column(&with("Trefle@tete", "Trefle@nez")), "signes");
        assert_eq!(column(&with(";1200", ";1900")), "traits");
        assert!(matches!(
            with("KOR-002", "KOR-003")[0],
            ContentError::Number { .. }
        ));
        assert!(matches!(
            with(";Roceron;", ";Brindor;")[0],
            ContentError::Twice { .. }
        ));
        assert!(matches!(
            with(";Roceron;Terrestre;", ";Roceron;")[0],
            ContentError::Columns { found: 17, .. }
        ));
        // One species less: told for the register and for its family.
        let less = with("KOR-151;", "# KOR-151;");
        assert_eq!(less.len(), 2, "{less:?}");
    }

    #[test]
    fn every_former_species_has_become_one_of_today() {
        for i in 0..FORMER.len() {
            let s = former(i).expect("one of the 151");
            // Those of the first version took the elements in turn.
            if i >= 10 {
                // (Some have become of the lightning or of the darkness since.)
                let of = s.def().element;
                assert!(
                    of == Element::ALL[(i - 10) % 8]
                        || matches!(of, Element::Lightning | Element::Darkness),
                    "{i}"
                );
                assert_ne!(s, SpeciesId::KORUVAL, "the companion is one of a kind");
            }
        }
        assert_eq!(former_named("Fernu"), Some(SpeciesId::KORUVAL));
        assert_eq!(former_named("Ondo"), Some(SpeciesId::NERION));
        assert_eq!(former_named("Nobody"), None);
        assert_eq!(former(493), None);
    }
}
