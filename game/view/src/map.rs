//! The little map at the top of the screen: what lies around the player, within a few
//! tens of metres, as marks placed from the player (metres east and north of them). The
//! engines draw it, turned so that the way the camera looks is up.

use koru_core::Game;
use koru_core::data::Mount;
use koru_core::text::Lang;
use koru_core::world::{self, Point};
use serde::Serialize;

/// How far the little map shows, in metres.
pub const RADIUS: f32 = 60.0;

/// How far the big map shows, in metres (opened over the world, to choose where to go
/// with a bigger touch).
pub const BIG_RADIUS: f32 = 160.0;

/// The size of a cell of water on the little map, in metres (larger on a bigger map, in
/// the same proportion).
pub const WATER_CELL: f32 = 6.0;

/// What a mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Mark {
    /// A wild creature.
    Wild,
    /// A wild creature of a species already befriended.
    Friend,
    /// Someone to talk to.
    Person,
    /// The one the story asks to see now (also at the edge, when further away).
    Story,
    /// A bike, a motorbike or a quad waiting to be found.
    Mount(Mount),
    /// Something on the ground.
    Item,
    /// A house, a village, a town.
    Home,
    /// An arena, its challengers and its champion.
    Arena,
    /// Someone who sells and buys things.
    Shop,
    /// Someone whose favour is not done yet: a little gift.
    Favor,
    /// The garden of the camp, when berries are ripe there (also at the edge, when
    /// further away).
    Garden,
    /// Where the quest of the moment leads: the water, the garden, the fire, the place
    /// to visit, the village with a favour or a duel, the arena (also at the edge, when
    /// further away).
    Quest,
    /// A trace of the investigation of a great land, not observed yet.
    Trace,
    /// The domain of the guardian of a great land, still to calm.
    Guardian,
    /// The domain of a guardian at peace.
    Peace,
    /// Where something happens now: a festival, a relic, a herd…
    News,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Spot {
    pub mark: Mark,
    /// Metres east (x) and north (z) of the player.
    pub at: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MiniMap {
    /// The great land around: the map wears its colour.
    pub land: koru_core::lands::Land,
    pub radius: f32,
    /// The size of a cell of water, in metres ([`WATER_CELL`] on the little map).
    pub cell: f32,
    /// The deep water around: the centres of cells of `cell` metres.
    pub water: Vec<[f32; 2]>,
    pub spots: Vec<Spot>,
    /// Where the player asked to go by touching the map (metres east and north), if
    /// anywhere: a ring, at the edge when further away.
    pub goal: Option<[f32; 2]>,
    /// On the big map, also further than it shows: the nearest arena and the nearest
    /// merchant, to go there with one press (not drawn).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub far: Vec<Spot>,
}

/// How far the big map looks for the nearest arena and merchant, in decimetres.
const FAR: i32 = 150_000;

/// Where a touch on the map takes the player: `u`, `v` from −1 to 1 across the map
/// (from its middle, right and down), on a map of `radius` metres turned by `turn`
/// degrees. Metres east and north of the player.
pub fn from_map(u: f32, v: f32, turn: f32, radius: f32) -> [f32; 2] {
    let k = 46.0 / radius.max(1.0);
    let (x, y) = (u * 50.0, v * 50.0);
    let (s, c) = (-turn).to_radians().sin_cos();
    let (cx, cy) = (x * c - y * s, x * s + y * c);
    [cx / k, -cy / k]
}

/// On which side of the screen something `east` and `north` metres from the player is,
/// the camera turned as the map is (`turn` degrees, the way it looks up); `None` when it
/// is right there (under 3 m).
pub fn bearing(east: f32, north: f32, turn: f32) -> Option<koru_core::text::Bearing> {
    if !east.is_finite() || !north.is_finite() || east.hypot(north) < 3.0 {
        return None;
    }
    let (s, c) = turn.to_radians().sin_cos();
    let (x, y) = (east * c + north * s, east * s - north * c);
    let clockwise = x.atan2(-y).to_degrees();
    let step = (clockwise / 45.0).round().rem_euclid(8.0) as usize;
    Some(koru_core::text::Bearing::ALL[step % 8])
}

/// The little map around the player now.
pub fn minimap(game: &Game) -> MiniMap {
    map_around(game, RADIUS)
}

/// The map of `radius` metres around the player now.
pub fn map_around(game: &Game, radius: f32) -> MiniMap {
    let radius = radius.clamp(10.0, 400.0);
    let me = game.position;
    let rel = |p: Point| [(p[0] - me[0]) as f32 / 10.0, (p[1] - me[1]) as f32 / 10.0];
    let inside = |a: [f32; 2]| a[0].hypot(a[1]) <= radius;
    let reach = (radius * 10.0) as i32 + 60;
    let mut spots = Vec::new();
    for s in koru_core::story::settlements_near(me, reach) {
        let at = rel(s.at);
        if inside(at) {
            spots.push(Spot {
                mark: if s.kind == koru_core::story::SettlementKind::Arena {
                    Mark::Arena
                } else {
                    Mark::Home
                },
                at,
            });
        }
    }
    // The sites of the investigations.
    for s in koru_core::lands::sites_near(me, reach) {
        use koru_core::lands::Site;
        let at = rel(s.at());
        let p = game.lands.get(&s.land()).copied().unwrap_or_default();
        let mark = match s {
            Site::Heart(_) if p.calmed => Mark::Peace,
            Site::Heart(_) => Mark::Guardian,
            Site::Trace(_, n) if !p.calmed && !p.traces[usize::from(n) % 2] => Mark::Trace,
            Site::Trace(..) => continue,
        };
        if inside(at) {
            spots.push(Spot { mark, at });
        }
    }
    // What happens now.
    for t in game.tidings.now.iter().filter(|t| !t.done) {
        let at = rel(t.at);
        if inside(at) {
            spots.push(Spot {
                mark: Mark::News,
                at,
            });
        }
    }
    for l in &game.loot {
        let at = rel(l.at);
        if inside(at) {
            spots.push(Spot {
                mark: Mark::Item,
                at,
            });
        }
    }
    for p in koru_core::story::people_near(me, reach, &game.story) {
        let at = rel(p.at);
        if inside(at) {
            let mark = if koru_core::story::gives_favor(&p) && game.favor_open(p.id) {
                Mark::Favor
            } else {
                Mark::Person
            };
            spots.push(Spot { mark, at });
        }
    }
    for w in &game.wilds {
        let at = rel(w.at);
        if inside(at) {
            let mark = if game.journal.befriended.contains(&w.species) {
                Mark::Friend
            } else {
                Mark::Wild
            };
            spots.push(Spot { mark, at });
        }
    }
    for m in Mount::ALL {
        if game.mounts.contains(&m) {
            continue;
        }
        if let Some(p) = koru_core::story::parked(m) {
            let at = rel(p);
            if inside(at) {
                spots.push(Spot {
                    mark: Mark::Mount(m),
                    at,
                });
            }
        }
    }
    // The story: where to go next, at the edge of the map when further away.
    if let Some((p, _)) = game.story_target() {
        let mut at = rel(p);
        let d = at[0].hypot(at[1]);
        if d > radius * 0.92 {
            at = [at[0] / d * radius * 0.92, at[1] / d * radius * 0.92];
        }
        spots.push(Spot {
            mark: Mark::Story,
            at,
        });
    }
    // The quest: where it is done, at the edge of the map when further away.
    if let Some(p) = game.quest_target() {
        let mut at = rel(p);
        let d = at[0].hypot(at[1]);
        if d > radius * 0.92 {
            at = [at[0] / d * radius * 0.92, at[1] / d * radius * 0.92];
        }
        spots.push(Spot {
            mark: Mark::Quest,
            at,
        });
    }
    // The garden, when berries are ripe there: at the edge of the map when further away.
    if game.garden_ripe() {
        let mut at = rel(koru_core::game::GARDEN);
        let d = at[0].hypot(at[1]);
        if d > radius * 0.92 {
            at = [at[0] / d * radius * 0.92, at[1] / d * radius * 0.92];
        }
        spots.push(Spot {
            mark: Mark::Garden,
            at,
        });
    }
    // The deep water around, cell by cell.
    let mut water = Vec::new();
    let size = WATER_CELL * radius / RADIUS;
    let n = (radius / size).ceil() as i32;
    let cell = (size * 10.0) as i32;
    let (ox, oz) = (me[0].div_euclid(cell), me[1].div_euclid(cell));
    for i in -n..=n {
        for j in -n..=n {
            let p = [(ox + i) * cell + cell / 2, (oz + j) * cell + cell / 2];
            let at = rel(p);
            if at[0].hypot(at[1]) <= radius + size && world::deep_water(p) {
                water.push(at);
            }
        }
    }
    // The big map: the nearest arena and merchant, however far.
    let mut far = Vec::new();
    if radius >= BIG_RADIUS {
        let near = koru_core::story::settlements_near(me, FAR);
        let nearest = |points: Vec<Point>| {
            points
                .into_iter()
                .min_by_key(|p| world::distance(*p, me))
                .map(rel)
        };
        let arenas = near
            .iter()
            .filter(|s| s.kind == koru_core::story::SettlementKind::Arena)
            .map(|s| s.at)
            .collect();
        if let Some(at) = nearest(arenas) {
            far.push(Spot {
                mark: Mark::Arena,
                at,
            });
        }
        let merchants = near
            .iter()
            .filter(|s| {
                matches!(
                    s.kind,
                    koru_core::story::SettlementKind::Village
                        | koru_core::story::SettlementKind::Town
                )
            })
            .flat_map(koru_core::story::residents)
            .filter(koru_core::story::is_merchant)
            .map(|n| n.at)
            .collect();
        if let Some(at) = nearest(merchants) {
            far.push(Spot {
                mark: Mark::Shop,
                at,
            });
        }
        // Someone whose favour waits, in any village.
        let favors = koru_core::story::villages()
            .flat_map(|v| koru_core::story::residents(&v))
            .filter(|n| koru_core::story::gives_favor(n) && game.favor_open(n.id))
            .map(|n| n.at)
            .collect();
        if let Some(at) = nearest(favors) {
            far.push(Spot {
                mark: Mark::Favor,
                at,
            });
        }
    }
    MiniMap {
        land: koru_core::lands::land_at(me),
        radius,
        cell: size,
        water,
        spots,
        goal: None,
        far,
    }
}

/// A place to go from the map, for a button: one press and the character walks there
/// (for those who cannot aim a touch: the switch, the keyboard, a screen reader).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub mark: Mark,
    /// Metres east and north of the player.
    pub east: f32,
    pub north: f32,
    /// What it is, how far, which way: « 🐾 Créature sauvage · 20 m au nord-est ».
    pub label: String,
}

fn tr(lang: Lang, t: [&'static str; 3]) -> &'static str {
    match lang {
        Lang::Fr => t[0],
        Lang::En => t[1],
        Lang::Es => t[2],
    }
}

/// The way to a place, as a compass word (north is up on the map, as on its letters).
fn way(east: f32, north: f32, lang: Lang) -> &'static str {
    const WAYS: [[&str; 3]; 8] = [
        ["au nord", "north", "al norte"],
        ["au nord-est", "north-east", "al noreste"],
        ["à l'est", "east", "al este"],
        ["au sud-est", "south-east", "al sureste"],
        ["au sud", "south", "al sur"],
        ["au sud-ouest", "south-west", "al suroeste"],
        ["à l'ouest", "west", "al oeste"],
        ["au nord-ouest", "north-west", "al noroeste"],
    ];
    let angle = east.atan2(north).to_degrees().rem_euclid(360.0);
    let i = ((angle + 22.5) / 45.0) as usize % 8;
    tr(lang, WAYS[i])
}

/// The nearest place of each kind on the map, to go there with one press: the story
/// first, then a wild creature, a known one, someone, something on the ground, a ride,
/// a house. Places closer than 3 m are left out (already there).
pub fn places(map: &MiniMap, lang: Lang) -> Vec<Place> {
    let kinds: [(Mark, &str, [&str; 3]); 15] = [
        (
            Mark::Story,
            "⭐",
            ["L'histoire", "The story", "La historia"],
        ),
        (Mark::Quest, "📜", ["La quête", "The quest", "La misión"]),
        (Mark::Trace, "👁", ["Une trace", "A trace", "Una huella"]),
        (
            Mark::News,
            "📣",
            ["Une nouvelle", "Some news", "Una noticia"],
        ),
        (
            Mark::Guardian,
            "🌀",
            ["Le gardien", "The guardian", "El guardián"],
        ),
        (
            Mark::Garden,
            "🫐",
            [
                "Baies mûres au potager",
                "Ripe berries in the garden",
                "Bayas maduras en el huerto",
            ],
        ),
        (
            Mark::Wild,
            "🐾",
            ["Créature sauvage", "Wild creature", "Criatura salvaje"],
        ),
        (
            Mark::Friend,
            "💗",
            [
                "Créature déjà amie",
                "Creature already a friend",
                "Criatura ya amiga",
            ],
        ),
        (
            Mark::Favor,
            "🎁",
            [
                "Un service à rendre",
                "A favour to do",
                "Un favor que hacer",
            ],
        ),
        (Mark::Person, "🧑", ["Quelqu'un", "Someone", "Alguien"]),
        (Mark::Item, "✨", ["Un objet", "Something", "Un objeto"]),
        (
            Mark::Mount(Mount::Bike),
            "🚲",
            ["Un véhicule", "A ride", "Un vehículo"],
        ),
        (Mark::Arena, "🏟️", ["Une arène", "An arena", "Una arena"]),
        (
            Mark::Shop,
            "🪙",
            ["Un marchand", "A merchant", "Un comerciante"],
        ),
        (Mark::Home, "🏠", ["Une maison", "A house", "Una casa"]),
    ];
    let mut out = Vec::new();
    for (kind, icon, name) in kinds {
        let same = |m: &Mark| match (m, kind) {
            (Mark::Mount(_), Mark::Mount(_)) => true,
            (a, b) => *a == b,
        };
        let nearest = map
            .spots
            .iter()
            .chain(&map.far)
            .filter(|s| same(&s.mark))
            .map(|s| (s, s.at[0].hypot(s.at[1])))
            .filter(|(_, d)| *d >= 3.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((spot, d)) = nearest else {
            continue;
        };
        // Metres, rounded to 5; kilometres further than one.
        let far = if d >= 1000.0 {
            let km = format!("{:.1} km", d / 1000.0);
            if lang == Lang::En {
                km
            } else {
                km.replace('.', ",")
            }
        } else {
            format!("{} m", ((d / 5.0).round() * 5.0).max(5.0) as u32)
        };
        let (east, north) = (spot.at[0], spot.at[1]);
        out.push(Place {
            mark: spot.mark,
            east,
            north,
            label: format!(
                "{icon} {} · {far} {}",
                tr(lang, name),
                way(east, north, lang)
            ),
        });
    }
    out
}

/// Where the cardinal points stand on the map (before it turns): north up, east right.
pub const COMPASS_RADIUS: f32 = 38.0;

/// How far a mark stays from the middle of a cardinal point on the drawing: the round of
/// the letter and the mark side by side.
const COMPASS_CLEAR: f32 = 12.0;

/// A mark of the drawing (in its units, north up) moved along its circle, as little as
/// needed, out from under a cardinal point: a scroll far to the east is drawn just beside
/// the « E », not hidden by it. Its distance from the middle stays the same.
fn clear_of_compass(p: [f32; 2]) -> [f32; 2] {
    let r = p[0].hypot(p[1]);
    let c = COMPASS_RADIUS;
    // The smallest angle between the mark and a letter at its distance from the middle.
    let cos = (r * r + c * c - COMPASS_CLEAR * COMPASS_CLEAR) / (2.0 * r * c);
    if r < 1e-3 || cos >= 1.0 {
        return p;
    }
    let least = cos.max(-1.0).acos();
    let angle = p[1].atan2(p[0]);
    let quarter = std::f32::consts::FRAC_PI_2;
    let axis = (angle / quarter).round() * quarter;
    let off = angle - axis;
    if off.abs() >= least {
        return p;
    }
    let angle = axis + if off < 0.0 { -least } else { least };
    [r * angle.cos(), r * angle.sin()]
}

/// The four cardinal points, each in a little round at the edge of the map, turning
/// with it but always upright: the letter as lines (no font needed, so that the engines
/// draw it too), north in red. West is « O » in French and Spanish, « W » in English.
fn compass(turn: f32, lang: Lang) -> String {
    let west = if lang == Lang::En {
        "M-3 -3L-1.6 3L0 -1L1.6 3L3 -3"
    } else {
        "M0 -3.1C1.9 -3.1 2.7 -1.6 2.7 0S1.9 3.1 0 3.1S-2.7 1.6 -2.7 0S-1.9 -3.1 0 -3.1Z"
    };
    let r = COMPASS_RADIUS;
    let points = [
        (0.0, -r, "M-2.4 3V-3L2.4 3V-3", "#ff5a4f"),
        (r, 0.0, "M2.3 -3H-2.3V3H2.3M-2.3 0H1.3", "#ffffff"),
        (
            0.0,
            r,
            "M2.3 -2.2C1.6 -3.3 -2.3 -3.5 -2.3 -1.4C-2.3 0.6 2.4 -0.4 2.4 1.6C2.4 3.6 -1.6 3.4 -2.4 2.2",
            "#ffffff",
        ),
        (-r, 0.0, west, "#ffffff"),
    ];
    let mut out = String::new();
    for (x, y, letter, color) in points {
        out.push_str(&format!(
            r##"<g class="gmap__dir" data-x="{x}" data-y="{y}" transform="translate({x} {y}) rotate({:.1})"><circle r="7" fill="#0b2c1c" fill-opacity="0.85" stroke="{color}" stroke-width="0.9"/><path d="{letter}" transform="scale(1.35)" fill="none" stroke="{color}" stroke-width="1.15" stroke-linecap="round" stroke-linejoin="round"/></g>"##,
            -turn
        ));
    }
    out
}

/// The colour of the ground of a great land on the map: dark, the marks stand out on it.
fn ground(land: koru_core::lands::Land) -> &'static str {
    use koru_core::lands::Land;
    match land {
        Land::Origins => "#1c4a34",
        Land::Mists => "#3a4a58",
        Land::Nereids => "#16505a",
        Land::DarkWood => "#12352c",
        Land::RedAsh => "#54262a",
        Land::WhiteRealm => "#3a5a80",
        Land::Obsidian => "#4a3244",
        Land::Azure => "#2a4070",
        Land::Abyss => "#1a1c44",
        Land::Awakening => "#58386e",
    }
}

/// The map as an SVG drawing (100 × 100), turned by `turn` degrees so that the way the
/// camera looks is up: a round of land, the deep water, the marks, the cardinal points,
/// the player as an arrow in the middle. The site shows it as it is; the phone apps get it
/// rasterised (`koru_game_map_image`).
pub fn svg(map: &MiniMap, turn: f32, lang: Lang) -> String {
    let k = 46.0 / map.radius;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-50 -50 100 100" aria-hidden="true"><defs><clipPath id="gmap-clip"><circle r="47"/></clipPath></defs><circle r="47" fill="{}" fill-opacity="0.82"/><g clip-path="url(#gmap-clip)"><g class="gmap__turn" transform="rotate({turn:.1})">"##,
        ground(map.land)
    );
    let c = map.cell * k;
    for w in &map.water {
        out.push_str(&format!(
            r##"<rect x="{:.1}" y="{:.1}" width="{c:.1}" height="{c:.1}" rx="{:.1}" fill="#4aa3d8"/>"##,
            w[0] * k - c / 2.0,
            -w[1] * k - c / 2.0,
            c / 2.5
        ));
    }
    // The bigger marks last, on top.
    let order = |m: &Mark| match m {
        Mark::Home | Mark::Arena | Mark::Peace => 0,
        Mark::Trace | Mark::Guardian | Mark::News => 4,
        Mark::Shop => 2,
        Mark::Item => 1,
        Mark::Person | Mark::Favor => 2,
        Mark::Wild | Mark::Friend => 3,
        Mark::Mount(_) | Mark::Garden => 4,
        Mark::Story | Mark::Quest => 5,
    };
    let mut spots = map.spots.clone();
    spots.sort_by_key(|s| order(&s.mark));
    let dot = |x: f32, y: f32, r: f32, fill: &str, stroke: &str| {
        format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{r}" fill="{fill}" stroke="{stroke}" stroke-width="0.8"/>"#
        )
    };
    for s in &spots {
        let [x, y] = clear_of_compass([s.at[0] * k, -s.at[1] * k]);
        let mark = match s.mark {
            Mark::Home => format!(
                r##"<path d="M{:.1} {y:.1}l4 -4 4 4v4h-8z" fill="#e8b57a" stroke="#6b4423" stroke-width="0.8"/>"##,
                x - 4.0
            ),
            Mark::Arena => format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.6" fill="#f2d36b" stroke="#7a3a10" stroke-width="1"/><circle cx="{x:.1}" cy="{y:.1}" r="2" fill="#e2603a"/>"##
            ),
            Mark::Item => dot(x, y, 1.6, "#ffe08a", "none"),
            // Something new: a bright drop with an exclamation.
            Mark::News => format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.2" fill="#ff9a3c" stroke="#4a2000" stroke-width="0.9"/><path d="M{x:.1} {:.1}v3" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round"/><circle cx="{x:.1}" cy="{:.1}" r="0.8" fill="#ffffff"/>"##,
                y - 2.4,
                y + 2.3
            ),
            // An open eye.
            Mark::Trace => format!(
                r##"<path d="M{:.1} {y:.1}q4.6 -5.2 9.2 0q-4.6 5.2 -9.2 0z" fill="#ffffff" stroke="#1a2a50" stroke-width="0.9"/><circle cx="{x:.1}" cy="{y:.1}" r="1.5" fill="#1a2a50"/>"##,
                x - 4.6
            ),
            // A ring of standing stones, lit at its heart once at peace.
            Mark::Guardian => format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.4" fill="#3a2a6a" stroke="#e0d0ff" stroke-width="1.2" stroke-dasharray="2 1.4"/><circle cx="{x:.1}" cy="{y:.1}" r="1.5" fill="#c0a0ff"/>"##
            ),
            Mark::Peace => format!(
                r##"<circle cx="{x:.1}" cy="{y:.1}" r="3.6" fill="none" stroke="#fff4c0" stroke-width="1" stroke-dasharray="2 1.4"/><circle cx="{x:.1}" cy="{y:.1}" r="1.3" fill="#fff4c0"/>"##
            ),
            Mark::Shop => dot(x, y, 2.4, "#ffd23f", "#5a3a00"),
            Mark::Person => dot(x, y, 2.2, "#ffffff", "#1b3a2c"),
            // A little gift: a box and its ribbon.
            Mark::Favor => format!(
                r##"<rect x="{:.1}" y="{:.1}" width="5.6" height="5.6" rx="1" fill="#ff8fd0" stroke="#4a1830" stroke-width="0.8"/><path d="M{x:.1} {:.1}v5.6M{:.1} {y:.1}h5.6" stroke="#ffffff" stroke-width="1"/>"##,
                x - 2.8,
                y - 2.8,
                y - 2.8,
                x - 2.8
            ),
            Mark::Wild => dot(x, y, 2.6, "#ff7a5c", "#3a1408"),
            Mark::Friend => dot(x, y, 2.6, "#ff9fc0", "#4a1830"),
            Mark::Mount(_) => format!(
                r##"<rect x="{:.1}" y="{:.1}" width="6" height="6" rx="1.5" transform="rotate(45 {x:.1} {y:.1})" fill="#5fc8ff" stroke="#0b2c44" stroke-width="0.9"/>"##,
                x - 3.0,
                y - 3.0
            ),
            // Ripe berries: three violet berries and a leaf.
            Mark::Garden => format!(
                r##"<circle cx="{:.1}" cy="{:.1}" r="2" fill="#9b6bff" stroke="#2a1450" stroke-width="0.7"/><circle cx="{:.1}" cy="{:.1}" r="2" fill="#9b6bff" stroke="#2a1450" stroke-width="0.7"/><circle cx="{x:.1}" cy="{:.1}" r="2" fill="#9b6bff" stroke="#2a1450" stroke-width="0.7"/><path d="M{x:.1} {:.1}q2.5 -2.5 4 -0.5q-2 1.8 -4 0.5z" fill="#5fd38a" stroke="#14381f" stroke-width="0.5"/>"##,
                x - 1.8,
                y + 1.0,
                x + 1.8,
                y + 1.0,
                y - 1.8,
                y - 3.6
            ),
            // A scroll: the sheet and its two rolls, two lines of writing.
            Mark::Quest => format!(
                r##"<rect x="{:.1}" y="{:.1}" width="6.4" height="6" rx="0.8" fill="#f3e2b3" stroke="#6b4423" stroke-width="0.8"/><circle cx="{:.1}" cy="{y:.1}" r="1.5" fill="#e2c88a" stroke="#6b4423" stroke-width="0.7"/><circle cx="{:.1}" cy="{y:.1}" r="1.5" fill="#e2c88a" stroke="#6b4423" stroke-width="0.7"/><path d="M{:.1} {:.1}h3M{:.1} {:.1}h3" stroke="#6b4423" stroke-width="0.6"/>"##,
                x - 3.2,
                y - 3.0,
                x - 3.6,
                x + 3.6,
                x - 1.5,
                y - 0.9,
                x - 1.5,
                y + 1.1
            ),
            Mark::Story => format!(
                r##"<path d="M{x:.1} {:.1}l1.9 3.9 4.3.6-3.1 3 .7 4.3-3.8-2-3.8 2 .7-4.3-3.1-3 4.3-.6z" fill="#ffd23f" stroke="#5a3a00" stroke-width="0.7"/>"##,
                y - 5.0
            ),
        };
        out.push_str(&mark);
    }
    if let Some(g) = map.goal {
        let d = g[0].hypot(g[1]).max(1e-3);
        let g = if d > map.radius * 0.9 {
            [g[0] / d * map.radius * 0.9, g[1] / d * map.radius * 0.9]
        } else {
            g
        };
        let [x, y] = clear_of_compass([g[0] * k, -g[1] * k]);
        out.push_str(&format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.2" fill="none" stroke="#ffffff" stroke-width="1.6"/><circle cx="{x:.1}" cy="{y:.1}" r="1.4" fill="#ffffff"/>"##
        ));
    }
    out.push_str(&compass(turn, lang));
    out.push_str(
        r##"</g></g><path d="M0 -6l4.5 10-4.5-2.6-4.5 2.6z" fill="#c9f7c9" stroke="#0b2c1c" stroke-width="1.2" stroke-linejoin="round"/><circle r="47" fill="none" stroke="#c9f7c9" stroke-opacity="0.75" stroke-width="2.5"/></svg>"##,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sites_of_a_land_show_on_its_map() {
        use koru_core::lands::{Land, Progress};
        let land = Land::Obsidian;
        let mut game = Game::new(3);
        game.position = land.def().center;
        let marks = |game: &Game| {
            let map = map_around(game, BIG_RADIUS);
            assert_eq!(map.land, land);
            assert!(svg(&map, 0.0, Lang::Fr).contains(ground(land)));
            [Mark::Trace, Mark::Guardian, Mark::Peace]
                .map(|m| map.spots.iter().filter(|s| s.mark == m).count())
        };
        assert_eq!(marks(&game), [2, 1, 0]);
        let mut p = Progress::default();
        p.traces[0] = true;
        game.lands.insert(land, p);
        assert_eq!(marks(&game), [1, 1, 0]);
        // Offered as places to go, by their names.
        let map = map_around(&game, BIG_RADIUS);
        assert!(
            places(&map, Lang::Fr)
                .iter()
                .any(|p| p.label.starts_with("👁 Une trace"))
        );
        p.calmed = true;
        game.lands.insert(land, p);
        assert_eq!(marks(&game), [0, 0, 1]);
    }

    #[test]
    fn the_map_shows_what_is_around() {
        let mut game = Game::new(21);
        // At the camp: Mamie Aroha, who starts the story, and the bike to find nearby.
        let map = minimap(&game);
        assert!(map.spots.iter().any(|s| s.mark == Mark::Story));
        assert!(map.spots.iter().any(|s| s.mark == Mark::Mount(Mount::Bike)));
        assert!(map.spots.iter().any(|s| s.mark == Mark::Person));
        for s in &map.spots {
            assert!(s.at[0].hypot(s.at[1]) <= RADIUS + 0.01, "{s:?}");
        }
        // In the meadow, creatures.
        let meadow = world::region(koru_core::PlaceId::Meadow).center;
        game.position = meadow;
        let map = minimap(&game);
        assert!(map.spots.iter().any(|s| s.mark == Mark::Wild));
        // A creature 20 m east of the player is 20 m east on the map.
        let w = game.wilds[0].clone();
        game.position = [w.at[0] - 200, w.at[1]];
        let map = minimap(&game);
        assert!(
            map.spots
                .iter()
                .any(|s| matches!(s.mark, Mark::Wild | Mark::Friend)
                    && (s.at[0] - 20.0).abs() < 0.01
                    && s.at[1].abs() < 0.01)
        );
        // By a lake: the water.
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .expect("a lake");
        game.position = lake;
        assert!(!minimap(&game).water.is_empty());
    }

    #[test]
    fn a_touch_on_the_map_is_a_place_to_go() {
        let k = 46.0 / RADIUS;
        for turn in [0.0f32, 30.0, -120.0] {
            // Where a spot 20 m east and 10 m north is drawn, turned.
            let (x, y) = (20.0 * k, -10.0 * k);
            let (s, c) = turn.to_radians().sin_cos();
            let (sx, sy) = (x * c - y * s, x * s + y * c);
            let at = from_map(sx / 50.0, sy / 50.0, turn, RADIUS);
            assert!(
                (at[0] - 20.0).abs() < 0.01 && (at[1] - 10.0).abs() < 0.01,
                "{turn} {at:?}"
            );
        }
        // What is drawn above the player on the map is ahead on the screen, and so on
        // around, however the camera is turned.
        use koru_core::text::Bearing as Side;
        for turn in [0.0f32, 30.0, -120.0, 200.0] {
            for (u, v, side) in [
                (0.0, -0.5, Side::Ahead),
                (0.4, -0.4, Side::AheadRight),
                (0.5, 0.0, Side::Right),
                (0.3, 0.3, Side::BehindRight),
                (0.0, 0.5, Side::Behind),
                (-0.3, 0.3, Side::BehindLeft),
                (-0.5, 0.0, Side::Left),
                (-0.4, -0.4, Side::AheadLeft),
            ] {
                let [east, north] = from_map(u, v, turn, RADIUS);
                assert_eq!(
                    super::bearing(east, north, turn),
                    Some(side),
                    "{turn} {u} {v}"
                );
            }
        }
        // The camera looking north (turn 0): east is on the right.
        assert_eq!(super::bearing(10.0, 0.0, 0.0), Some(Side::Right));
        assert_eq!(super::bearing(1.0, 1.0, 0.0), None);
        // On the big map, the same touch is further away.
        let far = from_map(0.0, -0.5, 0.0, BIG_RADIUS);
        let near = from_map(0.0, -0.5, 0.0, RADIUS);
        assert!(far[1] > near[1] * 2.0 && near[1] > 0.0);
        // The goal shows as a ring.
        let mut map = minimap(&Game::new(21));
        map.goal = Some([10.0, 0.0]);
        assert!(svg(&map, 0.0, Lang::Fr).contains(r#"r="4.2""#));
    }

    #[test]
    fn the_people_whose_favour_waits_show_as_a_gift() {
        let port = koru_core::story::settlement(koru_core::story::PORT_KORU).unwrap();
        let asker = koru_core::story::residents(&port)
            .into_iter()
            .find(koru_core::story::gives_favor)
            .unwrap();
        let mut game = Game::new(21);
        game.position = [asker.at[0] + 100, asker.at[1]];
        let map = minimap(&game);
        let gift = map
            .spots
            .iter()
            .find(|s| s.mark == Mark::Favor)
            .expect("a gift");
        assert!((gift.at[0] + 10.0).abs() < 0.01 && gift.at[1].abs() < 0.01);
        assert!(svg(&map, 0.0, Lang::Fr).contains("#ff8fd0"));
        let big = map_around(&game, BIG_RADIUS);
        let place = places(&big, Lang::Fr)
            .into_iter()
            .find(|p| p.mark == Mark::Favor)
            .expect("a button to go there");
        assert!(
            place.label.starts_with("🎁 Un service à rendre · 10 m"),
            "{}",
            place.label
        );
        // Once helped, just someone; a gift again when they ask for another favour.
        game.helped.insert(asker.id);
        game.favors_done.insert(
            asker.id,
            (1, game.journal.calmed + koru_core::game::FAVOR_AGAIN),
        );
        assert!(!minimap(&game).spots.iter().any(|s| s.mark == Mark::Favor));
        game.journal.calmed += koru_core::game::FAVOR_AGAIN;
        assert!(minimap(&game).spots.iter().any(|s| s.mark == Mark::Favor));
    }

    #[test]
    fn the_quest_shows_on_the_map_where_it_is_done() {
        use koru_core::quest::{QUESTS, QuestId};
        let mut game = Game::new(21);
        // The first steps: the meadow to visit, north of the camp.
        let spot = |game: &Game| {
            minimap(game)
                .spots
                .into_iter()
                .find(|s| s.mark == Mark::Quest)
        };
        let meadow = spot(&game).expect("the meadow");
        assert!(meadow.at[1] > 0.0, "{meadow:?}");
        // Fishing: the nearest bank, a scroll on the map and a button on the big one.
        game.quests.done = QUESTS
            .iter()
            .position(|q| q.id == QuestId::FirstCatch)
            .unwrap();
        let bank = koru_core::game::FISHING_SPOTS[0];
        let water = spot(&game).expect("the water");
        let want = [
            (bank[0] - game.position[0]) as f32 / 10.0,
            (bank[1] - game.position[1]) as f32 / 10.0,
        ];
        let d = want[0].hypot(want[1]);
        let want = if d > RADIUS * 0.92 {
            [want[0] / d * RADIUS * 0.92, want[1] / d * RADIUS * 0.92]
        } else {
            want
        };
        assert!((water.at[0] - want[0]).abs() < 0.01 && (water.at[1] - want[1]).abs() < 0.01);
        assert!(svg(&minimap(&game), 0.0, Lang::Fr).contains("#f3e2b3"));
        let place = places(&map_around(&game, BIG_RADIUS), Lang::Es)
            .into_iter()
            .find(|p| p.mark == Mark::Quest)
            .expect("a button to go there");
        assert!(
            place.label.starts_with("📜 La misión · "),
            "{}",
            place.label
        );
        // A quest of another kind: no scroll.
        game.quests.done = 1;
        assert!(spot(&game).is_none());
    }

    #[test]
    fn ripe_berries_show_on_the_map_at_the_garden() {
        let mut game = Game::new(21);
        game.position = [4_000, 4_000];
        assert!(!minimap(&game).spots.iter().any(|s| s.mark == Mark::Garden));
        game.garden.push(koru_core::game::Plot {
            item: koru_core::ItemId::SweetBerry,
            planted: game.walked,
        });
        game.walked += koru_core::game::GROW;
        // Far away: at the edge, in its direction.
        let map = minimap(&game);
        let spot = map
            .spots
            .iter()
            .find(|s| s.mark == Mark::Garden)
            .expect("the garden");
        assert!((spot.at[0].hypot(spot.at[1]) - RADIUS * 0.92).abs() < 0.01);
        assert!(svg(&map, 0.0, Lang::Fr).contains("#9b6bff"));
        let big = map_around(&game, BIG_RADIUS);
        let place = places(&big, Lang::Fr)
            .into_iter()
            .find(|p| p.mark == Mark::Garden)
            .expect("a button to go there");
        assert!(
            place.label.starts_with("🫐 Baies mûres au potager"),
            "{}",
            place.label
        );
        // Close by: where it is.
        let g = koru_core::game::GARDEN;
        game.position = [g[0] - 100, g[1]];
        let spot = minimap(&game)
            .spots
            .into_iter()
            .find(|s| s.mark == Mark::Garden)
            .unwrap();
        assert!((spot.at[0] - 10.0).abs() < 0.01 && spot.at[1].abs() < 0.01);
    }

    #[test]
    fn the_big_map_offers_the_nearest_arena_and_merchant_however_far() {
        let mut game = Game::new(21);
        game.position = [40_000, 40_000];
        // The little map does not look that far.
        assert!(minimap(&game).far.is_empty());
        let big = map_around(&game, BIG_RADIUS);
        let places = places(&big, Lang::Fr);
        let arena = places
            .iter()
            .find(|p| p.mark == Mark::Arena)
            .expect("an arena");
        assert!(
            arena.label.starts_with("🏟️ Une arène · "),
            "{}",
            arena.label
        );

        let shop = places
            .iter()
            .find(|p| p.mark == Mark::Shop)
            .expect("a merchant");
        assert!(
            shop.label.starts_with("🪙 Un marchand · "),
            "{}",
            shop.label
        );
        // It is where the merchant stands.
        let merchant = koru_core::story::settlements_near(game.position, FAR)
            .iter()
            .flat_map(koru_core::story::residents)
            .filter(koru_core::story::is_merchant)
            .min_by_key(|n| world::distance(n.at, game.position))
            .unwrap();
        let at = [
            (merchant.at[0] - game.position[0]) as f32 / 10.0,
            (merchant.at[1] - game.position[1]) as f32 / 10.0,
        ];
        assert!((shop.east - at[0]).abs() < 0.01 && (shop.north - at[1]).abs() < 0.01);
        // The far ones are listed, not drawn.
        assert!(!big.spots.iter().any(|s| s.mark == Mark::Shop));
        assert!(places_en_es_ok(&big));
    }

    fn places_en_es_ok(map: &MiniMap) -> bool {
        places(map, Lang::En)
            .iter()
            .any(|p| p.label.contains("A merchant"))
            && places(map, Lang::Es).iter().any(|p| p.label.contains(","))
    }

    #[test]
    fn the_places_to_go_are_the_nearest_of_each_kind() {
        let map = MiniMap {
            land: koru_core::lands::Land::Origins,
            radius: RADIUS,
            cell: WATER_CELL,
            water: Vec::new(),
            spots: vec![
                Spot {
                    mark: Mark::Wild,
                    at: [20.0, 20.0],
                },
                Spot {
                    mark: Mark::Wild,
                    at: [0.0, -8.0],
                },
                Spot {
                    mark: Mark::Wild,
                    at: [1.0, 1.0],
                },
                Spot {
                    mark: Mark::Mount(Mount::Quad),
                    at: [-30.0, 0.0],
                },
                Spot {
                    mark: Mark::Story,
                    at: [0.0, 50.0],
                },
            ],
            goal: None,
            far: Vec::new(),
        };
        let fr = places(&map, Lang::Fr);
        assert_eq!(fr.len(), 3);
        // The story first; the nearest wild creature (not the one already there).
        assert_eq!(fr[0].mark, Mark::Story);
        assert_eq!(fr[0].label, "⭐ L'histoire · 50 m au nord");
        assert_eq!((fr[1].east, fr[1].north), (0.0, -8.0));
        assert_eq!(fr[1].label, "🐾 Créature sauvage · 10 m au sud");
        assert_eq!(fr[2].label, "🚲 Un véhicule · 30 m à l'ouest");
        assert_eq!(
            places(&map, Lang::En)[1].label,
            "🐾 Wild creature · 10 m south"
        );
        assert_eq!(
            places(&map, Lang::Es)[2].label,
            "🚲 Un vehículo · 30 m al oeste"
        );
        assert_eq!(way(10.0, 10.0, Lang::Fr), "au nord-est");
        assert_eq!(way(-10.0, -10.0, Lang::En), "south-west");
        // A real game has places around the camp.
        let game = Game::new(21);
        assert!(places(&map_around(&game, BIG_RADIUS), Lang::Fr).len() >= 3);
    }

    #[test]
    fn the_big_map_shows_further() {
        let game = Game::new(21);
        let (small, big) = (minimap(&game), map_around(&game, BIG_RADIUS));
        assert_eq!(big.radius, BIG_RADIUS);
        assert!(big.cell > small.cell);
        assert!(big.spots.len() >= small.spots.len());
        // Everything on the little map is on the big one too.
        for s in &small.spots {
            if s.mark != Mark::Story {
                assert!(big.spots.contains(s), "{s:?}");
            }
        }
        assert!(svg(&big, 0.0, Lang::Fr).len() < 60_000);
    }

    #[test]
    fn the_marks_at_the_edge_are_not_hidden_by_the_cardinal_points() {
        let letters = [
            [0.0, -COMPASS_RADIUS],
            [COMPASS_RADIUS, 0.0],
            [0.0, COMPASS_RADIUS],
            [-COMPASS_RADIUS, 0.0],
        ];
        let gap = |p: [f32; 2]| {
            letters
                .iter()
                .map(|l| (p[0] - l[0]).hypot(p[1] - l[1]))
                .fold(f32::MAX, f32::min)
        };
        // Right under the « E », a little above it, under the « N », at the edge: moved
        // beside, on the same side, as far from the middle.
        for (p, side) in [
            ([42.3, 0.0], 1.0),
            ([42.0, 3.0], 1.0),
            ([42.0, -3.0], -1.0),
            ([-2.0, -42.3], -1.0),
            ([0.0, 36.0], -1.0),
        ] {
            let q = clear_of_compass(p);
            assert!(gap(q) >= COMPASS_CLEAR - 0.01, "{p:?} -> {q:?}");
            assert!((q[0].hypot(q[1]) - p[0].hypot(p[1])).abs() < 0.01);
            let turned = if p[0].abs() > p[1].abs() { q[1] } else { q[0] };
            assert_eq!(turned.signum(), side, "{p:?} -> {q:?}");
        }
        // Clear of them, near the middle, between two of them: where it was.
        for p in [[0.0, 0.0], [10.0, 5.0], [30.0, 30.0], [42.3, 20.0]] {
            assert_eq!(clear_of_compass(p), p);
        }
    }

    #[test]
    fn the_map_draws_and_turns_with_the_camera() {
        let game = Game::new(21);
        let map = minimap(&game);
        let drawing = svg(&map, 30.0, Lang::Fr);
        assert!(drawing.contains("rotate(30.0)"));
        // The four cardinal points, upright whatever the turn; west is W in English.
        assert_eq!(drawing.matches("gmap__dir").count(), 4);
        assert!(drawing.contains("rotate(-30.0)"));
        let english = svg(&map, 30.0, Lang::En);
        assert_ne!(drawing, english);
        assert!(english.contains("M-3 -3L-1.6 3"));
        // A star for the story, a mark for the bike to find.
        assert!(drawing.contains("#ffd23f") && drawing.contains("#5fc8ff"));
        #[cfg(feature = "images")]
        {
            let image = crate::texture::rasterise(&drawing, 128);
            assert_eq!(image.rgba.len(), 128 * 128 * 4);
            // Round: the corners are clear, the middle is not.
            assert_eq!(image.rgba[3], 0);
            assert!(image.rgba[(64 * 128 + 64) * 4 + 3] > 200);
        }
    }
}
