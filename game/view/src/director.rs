//! The direction of the open world, for every engine: who walks where, the camera, the
//! light of the region, the effects of the last tap (springs, projectiles, bursts), the
//! animals, the thick grass near the player and what a tap on the screen means. The
//! engines (WebGL in the browser, the phone apps) only draw what [`Director::draws`]
//! lists, with the [`style`] of each part: they decide nothing.

use std::collections::BTreeMap;

use koru_core::{Command, Game, PlaceId};

use crate::anim::Anim;
use crate::mesh::{Mesh, V3, add, cross, dot, mix, mul, normalize, sub};
use crate::model::{Environment, Model, Part};
use crate::open::{
    CAMERA_DISTANCE, CAMERA_DISTANCES, CAMERA_PITCH, CAMERA_PITCHES, OpenStage, decimetres,
    environment, field_of_view, grass_around, ground_height, item_model, open_stage, orbit_camera,
    water_surface,
};
use crate::stage::{Effect, Target};

/// How a part is drawn: shiny or matt, how much fog, an outline, fading near the camera,
/// a pattern painted on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub gloss: f32,
    pub fog: f32,
    /// Width of the outline in metres (0: none).
    pub outline: f32,
    /// Closer than this to the camera, the mesh fades away (0: never).
    pub near: f32,
    /// A fine pattern painted on the surface: 1 for the land, 2 for moving water (0: none).
    pub detail: f32,
}

impl Style {
    pub const MATT: Style = Style {
        gloss: 0.0,
        fog: 1.0,
        outline: 0.0,
        near: 0.0,
        detail: 0.0,
    };

    /// The sky: no fog, nothing else.
    pub const FAR: Style = Style {
        gloss: 0.0,
        fog: 0.0,
        outline: 0.0,
        near: 0.0,
        detail: 0.0,
    };

    /// As floats, for engines: gloss, fog, outline, near, detail.
    pub fn floats(self) -> [f32; 5] {
        [self.gloss, self.fog, self.outline, self.near, self.detail]
    }
}

/// Seconds of play per step of the day (24 steps: a day of 24 minutes).
const DAY_MINUTE: f64 = 60.0;
/// The step of the day a session starts at: late morning, the evening some ten minutes on.
const DAY_START: u8 = 7;

/// How each part is drawn, by its name; creatures and animals shine and have an outline.
pub fn style(name: &str, creature: bool) -> Style {
    let style = |gloss, fog, outline, near| Style {
        gloss,
        fog,
        outline,
        near,
        detail: 0.0,
    };
    if creature {
        return if name == "shadow" {
            style(0.0, 1.0, 0.0, 0.0)
        } else {
            style(1.0, 1.0, 0.022, 0.0)
        };
    }
    match name {
        "land" => Style {
            detail: 1.0,
            ..Style::MATT
        },
        "props" | "buildings" | "koru" => style(0.0, 1.0, 0.03, 5.0),
        "far" => style(0.0, 0.45, 0.0, 0.0),
        "water" => Style {
            detail: 2.0,
            ..style(0.9, 1.0, 0.0, 0.0)
        },
        "fire" | "crystal" | "item" => style(0.6, 1.0, 0.012, 0.0),
        "fern" | "cloud" => style(0.0, 1.0, 0.02, 0.0),
        "dome" | "sun" | "clouds" | "rainbow" => Style::FAR,
        _ => Style::MATT,
    }
}

/// When a part of a model is drawn: 0 always, 1 only up close (the props in full), 2
/// only far away (their lighter copy). See [`crate::chunk::PROPS_NEAR`].
pub fn lod(name: &str) -> u8 {
    match name {
        "props" => 1,
        "props_far" => 2,
        _ => 0,
    }
}

/// A model by its key: `person:37:walk5` (the character, its pose: `idle`, `walk` or
/// `jog` and the frame), `creature:koruval:1`, `mount:horse`, `item:sweet_berry`, `life:rabbit`,
/// `sky:Meadow:dome` (or `sun`, `clouds`; `sky:Meadow:dome:18` at a step of the day), or a particle (`heart`, `leaf`, `leaf:burst`…),
/// or a marker that stays put (`talk`, `duel`, `heart:still`).
pub fn model(key: &str) -> Option<Model> {
    if let Some(rest) = key.strip_prefix("person:") {
        let (who, pose) = rest.split_once(':')?;
        return crate::people::model(who.parse().ok()?, crate::people::Pose::parse(pose)?);
    }
    if let Some(rest) = key.strip_prefix("creature:") {
        let (species, stage) = rest.split_once(':')?;
        return crate::species(species)
            .map(|s| crate::model::creature(s, stage.parse().unwrap_or(0)));
    }
    if let Some(mount) = key.strip_prefix("mount:") {
        return Some(crate::mount::model(crate::mount::parse(mount)?));
    }
    if let Some(item) = key.strip_prefix("item:") {
        let item: koru_core::ItemId =
            serde_json::from_value(serde_json::Value::String(item.to_owned())).ok()?;
        return Some(item_model(item));
    }
    if let Some(kind) = key.strip_prefix("life:") {
        let kind = crate::life::Kind::ALL
            .into_iter()
            .find(|k| k.key() == kind)?;
        return Some(crate::life::model(kind));
    }
    if let Some(rest) = key.strip_prefix("sky:") {
        let (place, part) = rest.split_once(':')?;
        // `sky:Meadow:dome:18`: at a step of the day; `sky:Meadow:dome:18:r2` under rain.
        let (part, step, rain) = match part.split_once(':') {
            Some((part, step)) => {
                let (step, rain) = match step.split_once(":r") {
                    Some((step, rain)) => (step, rain.parse().ok()?),
                    None => (step, 0),
                };
                (part, Some(step.parse().ok()?), rain)
            }
            None => (part, None, 0),
        };
        let sky = crate::open::sky_at(crate::realms::Scene::from_key(place)?, step, rain);
        let (name, mesh) = match part {
            "dome" => ("dome", sky.dome),
            "sun" => ("sun", sky.sun),
            "clouds" => ("clouds", sky.clouds),
            _ => return None,
        };
        return Some(Model {
            parts: vec![Part::fixed(name, mesh)],
            environment: None,
        });
    }
    // `site:redash:0:done`: a trace of a land (0, 1) or its heart (2), observed or not.
    if let Some(rest) = key.strip_prefix("site:") {
        use koru_core::lands::{Land, Site};
        let mut words = rest.split(':');
        let land = Land::from_key(words.next()?)?;
        let which = match words.next()? {
            "0" => Site::Trace(land, 0),
            "1" => Site::Trace(land, 1),
            "2" => Site::Heart(land),
            _ => return None,
        };
        return Some(crate::realms::site(which, words.next() == Some("done")));
    }
    // `news:Festival`: what stands where something happens; `news_air:Bloom`: in the air.
    let news = |name: &str| {
        koru_core::tidings::TIDINGS
            .iter()
            .map(|d| d.kind)
            .find(|k| format!("{k:?}") == name)
    };
    if let Some(kind) = key.strip_prefix("news:") {
        return crate::realms::news_site(news(kind)?);
    }
    if let Some(kind) = key.strip_prefix("news_air:") {
        return crate::realms::news_air(news(kind)?);
    }
    // `air:redash`: what floats in the air of a land.
    if let Some(land) = key.strip_prefix("air:") {
        return crate::realms::air(koru_core::lands::Land::from_key(land)?);
    }
    // `garden:bed`, or a berry growing there: `garden:2:0` (how far grown, which berry).
    if let Some(rest) = key.strip_prefix("garden:") {
        if rest == "bed" {
            return Some(crate::open::garden_bed());
        }
        let (stage, seed) = rest.split_once(':')?;
        let (stage, seed): (u8, usize) = (stage.parse().ok()?, seed.parse().ok()?);
        return (stage <= 2 && seed < 3).then(|| crate::open::garden_plant(stage, seed));
    }
    if key == "rainbow" {
        return Some(Model {
            parts: vec![Part::fixed("rainbow", crate::nature::rainbow())],
            environment: None,
        });
    }
    if let Some(lit) = key.strip_prefix("sign:") {
        return Some(crate::great::sign(lit == "lit"));
    }
    if let Some(at) = key.strip_prefix("great_koru:") {
        let (stage, ending) = at.split_once(':').unwrap_or((at, "0"));
        return Some(crate::great::great_koru(
            stage.parse().ok()?,
            ending.parse().ok()?,
        ));
    }
    crate::model::particle(key)
}

/// The markers over the people around who wait for the player: a gift over those who
/// have a favour to ask, crossed swords over those still to beat in a duel or an arena.
fn cues(game: &Game, people: &[koru_core::story::Npc]) -> BTreeMap<u32, &'static str> {
    use koru_core::story::{arena_rank, gives_favor, is_duelist};
    people
        .iter()
        .filter_map(|n| {
            let cue = if game.warden_waits(n) {
                "talk"
            } else if gives_favor(n) && game.favor_open(n.id) {
                "gift"
            } else if (is_duelist(n) || arena_rank(n).is_some()) && !game.duels_won.contains(&n.id)
            {
                "duel"
            } else {
                return None;
            };
            Some((n.id, cue))
        })
        .collect()
}

/// Something to draw this frame: a model (by its key, see [`model`]) placed at `at`,
/// turned by `euler` (degrees, Z then X then Y) and scaled.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub key: String,
    pub at: V3,
    pub euler: V3,
    pub scale: f32,
    /// The time for the animations of the parts (seconds).
    pub time: f32,
    /// Particles of a burst: every part takes this phase, `time` is the time since the
    /// burst.
    pub burst: Option<f32>,
    /// A motion of the whole model (an effect) and the time since it started.
    pub effect: Option<(Anim, f32)>,
    /// Creatures and animals: shiny, with an outline.
    pub creature: bool,
    /// The sky: behind everything, without fog.
    pub far: bool,
}

/// A creature on screen: where it is drawn, where it goes.
#[derive(Clone, Debug)]
struct Actor {
    key: String,
    at: V3,
    yaw: f32,
    effect: Option<(Anim, f64)>,
    resting: bool,
}

impl Actor {
    fn new(key: String, at: V3) -> Actor {
        Actor {
            key,
            at,
            yaw: 0.0,
            effect: None,
            resting: false,
        }
    }

    /// Walks towards `to` at `speed` metres per second, facing the way.
    fn walk(&mut self, to: V3, speed: f32, dt: f32) {
        let d = sub([to[0], 0.0, to[2]], [self.at[0], 0.0, self.at[2]]);
        let len = dot(d, d).sqrt();
        if len > 0.05 {
            let step = (speed * dt).min(len);
            self.at = add(self.at, [d[0] / len * step, 0.0, d[2] / len * step]);
            self.face(d);
        }
        self.at[1] = ground_height(self.at[0], self.at[2]);
    }

    /// Turns to look along `d` (the front of a creature is −Z).
    fn face(&mut self, d: V3) {
        if d[0].abs() + d[2].abs() > 1e-3 {
            let target = (-d[0]).atan2(-d[2]).to_degrees();
            let mut delta = (target - self.yaw + 540.0).rem_euclid(360.0) - 180.0;
            delta = delta.clamp(-12.0, 12.0);
            self.yaw += delta;
        }
    }
}

/// A projectile flying from one creature to another.
#[derive(Clone, Debug)]
struct Flying {
    key: String,
    from: V3,
    to: V3,
    start: f64,
    duration: f32,
    spread: f32,
}

/// Particles bursting around a creature.
#[derive(Clone, Debug)]
struct Burst {
    key: String,
    at: V3,
    start: f64,
    phase: f32,
}

/// The open world as the engines show it.
pub struct Director {
    stage: Option<OpenStage>,
    env: Environment,
    /// The step of the day now (see [`crate::open::DAY_STEPS`]).
    day: u8,
    /// How much it rains now (0 to 1, see [`crate::open::shower`]).
    rain: f32,
    team: Vec<Actor>,
    /// The player's character, and how it looks.
    avatar: Actor,
    character: u8,
    /// How far the player turned the camera around the character (degrees), how far
    /// down it looks (degrees) and how far it is (metres): where the camera goes…
    orbit: f32,
    tilt: f32,
    zoom: f32,
    /// … and where it is now, on its way there (yaw, pitch, distance).
    view: [f32; 3],
    /// When the player last moved the camera: it does not turn back behind the character
    /// for a while after.
    touched: f64,
    /// The people around, and who the story leads to.
    people: Vec<koru_core::story::Npc>,
    story_speaker: Option<koru_core::story::Speaker>,
    /// The prologue is being played: the ancient symbol glows.
    story_prologue: bool,
    /// The story's person now waits for a battle, not a chat.
    story_duel: bool,
    /// How far the story is (the Great Koru unfurls with it), and its ending.
    story_chapter: u8,
    story_ending: u8,
    /// The people who wait for the player, and the marker over them: `gift` (a favour
    /// to do), `duel` (a duel or an arena challenge still to win).
    cues: BTreeMap<u32, &'static str>,
    /// The species the player has already befriended: a heart floats over them.
    friends: std::collections::BTreeSet<String>,
    /// Whether the character walked during the last step.
    walking: bool,
    /// In the water, however deep: the character swims.
    swimming: bool,
    /// The joystick as it is held, and the character's speed (metres per second).
    drive: [f32; 2],
    velocity: V3,
    /// Where the player asked to go by touching the little map: the character walks
    /// there on its own.
    goal: Option<V3>,
    /// Metres walked (the step of the walk cycle), and the pace in metres per second.
    stride: f32,
    pace: f32,
    wilds: BTreeMap<u32, Actor>,
    foe: Option<Actor>,
    camera: (V3, V3),
    fov: f32,
    pending: Vec<(f64, Effect)>,
    flying: Vec<Flying>,
    bursts: Vec<Burst>,
    /// Whether the camera moved at the last step (see [`Director::busy`]).
    camera_moving: bool,
    /// When the battle on now began: its opening (a « ! », the camera sweeping round,
    /// a clash of stars) plays for [`INTRO`] seconds.
    intro: Option<f64>,
    /// A creature of the team evolving: its place, its form before, and when it began.
    evolving: Option<(usize, String, f64)>,
    calm: bool,
    /// How the joystick reads the hand (the player's "joystick" setting).
    stick: koru_core::Stick,
    /// How much scenery to show (the player's "scenery detail").
    detail: koru_core::Detail,
    now: f64,
    /// Where the thick grass was last built around, and for which battle.
    grass: Option<([f32; 2], Option<u32>, koru_core::Detail)>,
    life: Vec<crate::life::Critter>,
    /// The chunks of land the engine has, as far as this director knows.
    chunks: std::collections::BTreeSet<(i32, i32)>,
}

/// What the engine should do with the chunks of land now: load these (made with
/// `crate::chunk::chunk`), drop those.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChunkWork {
    pub load: Vec<(i32, i32)>,
    pub drop: Vec<(i32, i32)>,
}

impl Default for Director {
    fn default() -> Self {
        Self::new()
    }
}

impl Director {
    pub fn new() -> Director {
        Director {
            stage: None,
            env: environment(PlaceId::Camp),
            day: DAY_START,
            rain: 0.0,
            team: Vec::new(),
            avatar: Actor::new(String::new(), [0.0; 3]),
            character: 0,
            friends: std::collections::BTreeSet::new(),
            orbit: 0.0,
            tilt: CAMERA_PITCH,
            zoom: CAMERA_DISTANCE,
            view: [0.0, CAMERA_PITCH, CAMERA_DISTANCE],
            touched: f64::NEG_INFINITY,
            people: Vec::new(),
            story_speaker: None,
            story_prologue: false,
            story_duel: false,
            story_chapter: 0,
            story_ending: 0,
            cues: BTreeMap::new(),
            walking: false,
            swimming: false,
            drive: [0.0; 2],
            goal: None,
            velocity: [0.0; 3],
            stride: 0.0,
            pace: 0.0,
            wilds: BTreeMap::new(),
            foe: None,
            camera: ([0.0, 6.0, -9.0], [0.0, 0.8, 3.0]),
            fov: 50.0,
            pending: Vec::new(),
            flying: Vec::new(),
            bursts: Vec::new(),
            intro: None,
            evolving: None,
            camera_moving: false,
            calm: false,
            stick: koru_core::Stick::Free,
            now: 0.0,
            grass: None,
            detail: koru_core::Detail::Rich,
            life: crate::life::critters(),
            chunks: Default::default(),
        }
    }

    /// The light of the region now (it changes softly from one region to the next).
    pub fn environment(&self) -> &Environment {
        &self.env
    }

    /// What the player rides now, if anything.
    fn mount(&self) -> Option<koru_core::data::Mount> {
        crate::mount::parse(self.stage.as_ref()?.riding?)
    }

    /// Whether something moves now beyond the gentle life of the world (breathing,
    /// water, wind): the character walking, an effect, the opening of a battle, the
    /// camera on its way. Engines can draw fewer pictures a second when not, to save the
    /// battery.
    pub fn busy(&self) -> bool {
        let t = self.now;
        self.walking
            || self.drive != [0.0, 0.0]
            || dot(self.velocity, self.velocity) > 1e-4
            || !self.pending.is_empty()
            || !self.flying.is_empty()
            || !self.bursts.is_empty()
            || self.intro.is_some_and(|s| t - s < INTRO + 0.5)
            || self.evolving.as_ref().is_some_and(|e| t - e.2 < EVOLVE)
            || self.camera_moving
    }

    /// The camera: eye, the point looked at, and the vertical field of view (degrees).
    pub fn camera(&self) -> (V3, V3, f32) {
        (self.camera.0, self.camera.1, self.fov)
    }

    /// What must never be hidden: the character the camera follows (its chest), or in a
    /// battle the wild creature. The props between the camera and it open around the line
    /// of sight.
    pub fn focus(&self) -> Option<V3> {
        let stage = self.stage.as_ref()?;
        if stage.battle.is_some() {
            return self.foe.as_ref().map(|f| add(f.at, [0.0, 0.45, 0.0]));
        }
        if self.avatar.key.is_empty() {
            return None;
        }
        let lift = self.mount().map_or(0.0, |m| crate::mount::rider(m)[1]);
        Some(add(
            self.avatar.at,
            [0.0, if self.swimming { 0.3 } else { 0.9 + lift }, 0.0],
        ))
    }

    /// How far the camera sees, in metres: nothing further is drawn (the fog is closed by
    /// then). Engines with a far clipping plane use it.
    pub fn far(&self) -> f32 {
        self.env.fog_end + 10.0
    }

    /// Decorations stay still (the player's "reduce motion").
    pub fn calm(&self) -> bool {
        self.calm
    }

    /// The game as it is now, and the effects of the last tap, at `now` (seconds).
    pub fn show(&mut self, game: &Game, effects: Vec<Effect>, now: f64) {
        self.calm = game.settings.reduce_motion;
        self.stick = game.settings.stick;
        self.detail = game.settings.detail;
        let stage = open_stage(game);
        // The team: the same creatures, in the same order.
        let keys: Vec<String> = stage
            .team
            .iter()
            .map(|w| format!("creature:{}:{}", w.species, w.stage))
            .collect();
        self.character = game.settings.character;
        self.people = koru_core::story::people_near(game.position, 900, &game.story);
        // The story over, Maël is up for a rematch.
        let current = game.story.current();
        self.story_speaker = Some(current.map_or(koru_core::story::Speaker::Mael, |c| c.speaker));
        self.story_duel = current.is_none_or(|c| {
            use koru_core::story::Need;
            matches!(c.need, Need::Rival(_) | Need::Boss(_))
        });
        self.story_prologue = game.story.prologue != koru_core::story::Prologue::Done;
        self.story_chapter = game.story.chapter;
        self.story_ending = game.story.ending().map_or(0, |p| p as u8);
        self.cues = cues(game, &self.people);
        self.friends = game
            .journal
            .befriended
            .iter()
            .map(|s| s.key().to_owned())
            .collect();
        if self.avatar.key.is_empty() {
            self.avatar = Actor::new("avatar".to_owned(), stage.player);
            // A game opened under the rain: it is already raining.
            self.rain = if stage.rain { 1.0 } else { 0.0 };
        }
        // A jump far away (a saved game is loaded): everyone is there at once, the camera
        // too, and the land around is made again.
        let d = sub(stage.player, self.avatar.at);
        if dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt() > 60.0 && stage.battle.is_none() {
            self.avatar.at = stage.player;
            for (i, a) in self.team.iter_mut().enumerate() {
                a.at = add(stage.player, [0.0, 0.0, -1.2 * (i as f32 + 1.0)]);
            }
            self.view = [self.orbit, self.tilt, self.zoom];
            self.camera = orbit_camera(stage.player, self.orbit, self.tilt, self.zoom);
        }
        // A creature that evolves stays where it is: only its form changes, after a while
        // of light (see `draws`).
        if self.team.len() == keys.len() {
            for (i, (a, k)) in self.team.iter_mut().zip(&keys).enumerate() {
                if a.key != *k && same_species(&a.key, k) {
                    let from = std::mem::replace(&mut a.key, k.clone());
                    self.evolving = Some((i, from, now));
                    let at = add(a.at, [0.0, 0.7, 0.0]);
                    // Light rises around it, then bursts out with the new form.
                    let (rising, burst) = if self.calm { (0, 6) } else { (14, 16) };
                    for n in 0..rising {
                        let angle = n as f32 * 0.9;
                        self.bursts.push(Burst {
                            key: "sparkle".to_owned(),
                            at: add(at, [angle.cos() * 0.55, -0.5, angle.sin() * 0.55]),
                            start: now + f64::from(n) * 0.13,
                            phase: n as f32 * 0.11,
                        });
                    }
                    for n in 0..burst {
                        let angle = n as f32 * std::f32::consts::TAU / burst as f32;
                        self.bursts.push(Burst {
                            key: if n % 2 == 0 { "star:burst" } else { "sparkle" }.to_owned(),
                            at: add(
                                at,
                                [angle.cos() * 0.6, (n % 3) as f32 * 0.15, angle.sin() * 0.6],
                            ),
                            start: now + EVOLVE_FLASH,
                            phase: n as f32 * 0.07,
                        });
                    }
                }
            }
        }
        if self.team.len() != keys.len() || self.team.iter().zip(&keys).any(|(a, k)| a.key != *k) {
            let start = self.avatar.at;
            self.team = keys
                .into_iter()
                .enumerate()
                .map(|(i, k)| Actor::new(k, add(start, [0.0, 0.0, -(i as f32) * 1.1])))
                .collect();
        }
        // The roaming creatures.
        self.wilds
            .retain(|id, _| stage.wilds.iter().any(|w| w.id == *id));
        for w in &stage.wilds {
            self.wilds
                .entry(w.id)
                .or_insert_with(|| Actor::new(format!("creature:{}:{}", w.species, w.stage), w.at));
        }
        // The creature of the battle; a battle that begins opens with a « ! » over it and
        // a clash of stars between it and the team.
        let began =
            stage.battle.is_some() && self.stage.as_ref().is_none_or(|s| s.battle.is_none());
        if let (true, Some(b)) = (began, &stage.battle) {
            self.intro = Some(now);
            let middle = add(mul(add(b.wild.at, b.ally), 0.5), [0.0, 0.6, 0.0]);
            for k in 0..8 {
                let angle = k as f32 * std::f32::consts::TAU / 8.0;
                self.bursts.push(Burst {
                    key: "star:burst".to_owned(),
                    at: add(
                        middle,
                        [angle.cos() * 0.5, angle.sin() * 0.35, angle.sin() * 0.5],
                    ),
                    start: now + INTRO * 0.45,
                    phase: k as f32 * 0.12,
                });
            }
        }
        if stage.battle.is_none() {
            self.intro = None;
        }
        match &stage.battle {
            Some(b) => {
                let key = format!("creature:{}:{}", b.wild.species, b.wild.stage);
                if self.foe.as_ref().is_none_or(|f| f.key != key) {
                    self.foe = Some(Actor::new(key, b.wild.at));
                }
                if let Some(f) = &mut self.foe {
                    f.resting = b.resting;
                }
            }
            None => self.foe = None,
        }
        // Getting on or off: the team vanishes, or comes back beside the character, in a
        // puff of sparkles, at that very moment.
        let was = self.stage.as_ref().and_then(|s| s.riding);
        if was.is_some() != stage.riding.is_some() {
            let getting_off = stage.riding.is_none();
            for (i, a) in self.team.iter_mut().enumerate() {
                if getting_off {
                    a.at = add(
                        self.avatar.at,
                        [1.1 - i as f32 * 0.9, 0.0, 0.3 + i as f32 * 0.6],
                    );
                    a.at[1] = ground_height(a.at[0], a.at[2]);
                }
                for k in 0..6 {
                    let angle = k as f32 * 1.05 + i as f32;
                    self.bursts.push(Burst {
                        key: "sparkle".to_owned(),
                        at: add(
                            a.at,
                            [
                                angle.cos() * 0.35,
                                0.3 + (k % 3) as f32 * 0.15,
                                angle.sin() * 0.35,
                            ],
                        ),
                        start: now + f64::from(k) * 0.03,
                        phase: k as f32 * 0.17,
                    });
                }
            }
        }
        self.stage = Some(stage);
        for e in effects {
            self.pending.push((now + f64::from(e.delay), e));
        }
    }

    /// Where a target of an effect stands, at the height of its body.
    fn spot(&self, target: Target, slot: u8) -> Option<V3> {
        let a = match target {
            Target::Wild => self.foe.as_ref()?,
            Target::Ally => self
                .team
                .get(usize::from(slot))
                .or_else(|| self.team.first())?,
            Target::Team => self.team.first()?,
        };
        Some(add(a.at, [0.0, 0.55, 0.0]))
    }

    fn fire(&mut self, e: Effect, t: f64) {
        if let Some(anim) = e.anim.map(Anim::from_u32) {
            match e.target {
                Target::Wild => {
                    if let Some(f) = &mut self.foe {
                        f.effect = Some((anim, t));
                    }
                }
                Target::Ally => {
                    let slot = usize::from(e.slot).min(self.team.len().saturating_sub(1));
                    if let Some(a) = self.team.get_mut(slot) {
                        a.effect = Some((anim, t));
                    }
                }
                Target::Team => {
                    for a in &mut self.team {
                        a.effect = Some((anim, t));
                    }
                }
            }
        }
        if let (Some(kind), Some(source)) = (e.projectile, e.source)
            && let (Some(from), Some(to)) = (self.spot(source, e.slot), self.spot(e.target, e.slot))
        {
            for i in 0..e.count {
                self.flying.push(Flying {
                    key: kind.to_owned(),
                    from,
                    to,
                    start: t + f64::from(i) * 0.07,
                    duration: e.duration,
                    spread: (i as f32 - e.count as f32 / 2.0) * 0.12,
                });
            }
        }
        if let (Some(name), Some(at)) = (e.particles, self.spot(e.target, e.slot)) {
            for i in 0..e.count {
                let angle = i as f32 * 2.4;
                self.bursts.push(Burst {
                    key: name.to_owned(),
                    at: add(
                        at,
                        [angle.cos() * 0.3, (i % 3) as f32 * 0.08, angle.sin() * 0.3],
                    ),
                    start: t + f64::from(i) * 0.05,
                    phase: i as f32 * 0.17,
                });
            }
        }
    }

    /// Moves everything on to `now` (seconds), `dt` seconds after the last step, for a
    /// screen of this width / height.
    pub fn step(&mut self, now: f64, dt: f32, aspect: f32) {
        let t = now;
        self.now = now;
        self.fov = field_of_view(aspect);
        let mut due = Vec::new();
        self.pending.retain(|(at, e)| {
            if *at <= t {
                due.push(e.clone());
                false
            } else {
                true
            }
        });
        for e in due {
            self.fire(e, t);
        }
        self.flying
            .retain(|f| t < f.start + f64::from(f.duration) + 0.05);
        self.bursts.retain(|b| t < b.start + 1.3);
        let Some(stage) = self.stage.clone() else {
            return;
        };
        // The light of the region, at this moment of the day: a day lasts 24 minutes of
        // play, from late morning to a golden evening and back, never night.
        self.day = ((t / DAY_MINUTE) as u64 + u64::from(DAY_START))
            .rem_euclid(u64::from(crate::open::DAY_STEPS)) as u8;
        // A shower when the game says so: it comes and goes gently (the cave stays dry).
        let wet = if stage.rain && !stage.scene.underground() {
            1.0
        } else {
            0.0
        };
        let edge = dt / crate::open::SHOWER_EDGE;
        self.rain += (wet - self.rain).clamp(-edge, edge);
        let target = crate::open::rainy(
            crate::open::environment_at(stage.scene, self.day),
            self.rain,
        );
        let k = (dt * 1.5).min(1.0);
        let blend = |a: [f32; 4], b: [f32; 4]| mix(a, b, k);
        self.env.sky_horizon = blend(self.env.sky_horizon, target.sky_horizon);
        self.env.sky_top = blend(self.env.sky_top, target.sky_top);
        self.env.fog = blend(self.env.fog, target.fog);
        self.env.sun = blend(self.env.sun, target.sun);
        self.env.ambient = blend(self.env.ambient, target.ambient);
        let (a, b) = (self.env.sun_direction, target.sun_direction);
        self.env.sun_direction = normalize([
            a[0] + (b[0] - a[0]) * k,
            a[1] + (b[1] - a[1]) * k,
            a[2] + (b[2] - a[2]) * k,
        ]);
        // Less scenery: the fog closes in where the world stops being drawn.
        let reach = self.detail.reach();
        let (start, end) = (
            target.fog_start.min(reach * 0.35),
            target.fog_end.min(reach),
        );
        self.env.fog_start += (start - self.env.fog_start) * k;
        self.env.fog_end += (end - self.env.fog_end) * k;

        // The character goes where the game says; in a battle, beside its creature, on
        // the side away from the camera.
        let goal = match &stage.battle {
            Some(b) => {
                let (dx, dz) = (b.ally[0] - b.wild.at[0], b.ally[2] - b.wild.at[2]);
                let len = (dx * dx + dz * dz).sqrt().max(0.01);
                let (ux, uz) = (dx / len, dz / len);
                let at = [
                    b.ally[0] + ux * 0.9 + uz * 1.4,
                    0.0,
                    b.ally[2] + uz * 0.9 - ux * 1.4,
                ];
                [at[0], ground_height(at[0], at[2]), at[2]]
            }
            None => stage.player,
        };
        let before = self.avatar.at;
        let d = sub(goal, self.avatar.at);
        let far = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
        let push = (self.drive[0].hypot(self.drive[1])).min(1.0);
        if stage.battle.is_none() && push >= DRIVE_DEAD {
            // The joystick held: the character walks at once, every frame, faster the
            // further it is pushed (slower in the water), gathering speed and turning
            // smoothly. The game follows a few times a second (see `steer`).
            let (eye, target) = self.camera;
            let f = normalize([target[0] - eye[0], 0.0, target[2] - eye[2]]);
            let r = [f[2], 0.0, -f[0]];
            let [x, y] = self.drive;
            let dir = normalize([r[0] * x + f[0] * y, 0.0, r[2] * x + f[2] * y]);
            let speed = (1.2 + 3.0 * push)
                * if self.swimming { 0.6 } else { 1.0 }
                * self.mount().map_or(1.0, |m| m.speed());
            // Steady: turns more slowly, so a trembling hand does not make it zigzag.
            let k = 1.0 - (-dt * self.stick.turn_rate()).exp();
            for (v, w) in self.velocity.iter_mut().zip(dir) {
                *v += (w * speed - *v) * k;
            }
            self.glide(&stage, dt);
        } else {
            // Let go: a few steps to stop, then where the game says.
            let k = (-dt * 9.0).exp();
            self.velocity = [self.velocity[0] * k, 0.0, self.velocity[2] * k];
            if stage.battle.is_none() && dot(self.velocity, self.velocity) > 0.09 {
                self.glide(&stage, dt);
            } else {
                self.velocity = [0.0; 3];
                // Quicker from far away: a battle starts without waiting; softly the last
                // steps.
                let speed = if far < 0.8 {
                    (far * 4.5).max(0.3)
                } else {
                    3.6f32.max(far * 2.0) * self.mount().map_or(1.0, |m| m.speed())
                };
                self.avatar.walk(goal, speed, dt);
            }
        }
        let moved = sub(self.avatar.at, before);
        let step = dot([moved[0], 0.0, moved[2]], [moved[0], 0.0, moved[2]]).sqrt();
        self.walking = step > 0.4 * dt.max(1e-3);
        // In the water, however deep: swimming, the back above the surface (the shoulders
        // too when treading), never in the bed. A little more water to start than to stop, so
        // that the shore does not make it flicker.
        let a = self.avatar.at;
        let surface = water_surface(a[0], a[2]);
        let depth = surface.map_or(0.0, |w| w - a[1]);
        // Riding, one fords the streams.
        self.swimming = if self.mount().is_some() {
            false
        } else if self.swimming {
            depth > 0.0
        } else {
            depth > 0.04
        };
        if let (true, Some(w)) = (self.swimming, surface) {
            // Swimming, the back, the arms and the head out of the water; treading
            // water, the shoulders too: one sees the character swim.
            let body = w + if self.walking { 0.02 } else { 0.06 };
            self.avatar.at[1] = body.max(a[1] + 0.05);
        }
        if step < 2.0 {
            self.stride += step;
        }
        let pace = step / dt.max(1e-3);
        self.pace += (pace - self.pace) * (dt * 6.0).min(1.0);
        if let Some(foe) = self.foe.as_ref().map(|f| f.at)
            && far < 0.05
        {
            self.avatar.face(sub(foe, self.avatar.at));
        }
        // The team: the first one goes where the game says, the others follow.
        let lead_target = stage.battle.as_ref().map(|b| b.ally);
        for i in 0..self.team.len() {
            if i == 0 {
                match lead_target {
                    Some(target) => {
                        let d = sub(target, self.team[0].at);
                        let far = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                        self.team[0].walk(target, 4.5f32.max(far * 2.5), dt);
                    }
                    None => {
                        // Beside the character, never between it and the camera (which
                        // looks along +Z from behind).
                        let side = add(self.avatar.at, [1.1, 0.0, 0.3]);
                        let d = sub(side, self.team[0].at);
                        let len = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                        if len > 0.35 {
                            self.team[0].walk(side, 5.0f32.max(len * 2.5), dt);
                        } else {
                            let a = &mut self.team[0];
                            a.at[1] = ground_height(a.at[0], a.at[2]);
                        }
                    }
                }
            } else if let (Some(spot), Some(b)) = (lead_target, &stage.battle) {
                // In a battle, the whole team stands in an arc around the wild creature,
                // as far as the one in front, facing it: everyone plays. The character
                // stands a little to one side (see above): the arc goes around it.
                let w = b.wild.at;
                let (dx, dz) = (spot[0] - w[0], spot[2] - w[2]);
                let r = (dx * dx + dz * dz).sqrt().max(0.01);
                let (ux, uz) = (dx / r, dz / r);
                // A little nearer the wild creature than the one in front, and well to the
                // sides: never between the camera (behind the one in front) and the battle.
                let angle = if i % 2 == 1 {
                    -0.62 - 0.38 * (i.div_ceil(2) - 1) as f32
                } else {
                    0.82 + 0.38 * (i / 2 - 1) as f32
                };
                let r = r * 0.78;
                let (c, sn) = (angle.cos(), angle.sin());
                let x = w[0] + (ux * c + uz * sn) * r;
                let z = w[2] + (uz * c - ux * sn) * r;
                let to = [x, ground_height(x, z), z];
                let d = sub(to, self.team[i].at);
                let far = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                if far > 0.05 {
                    self.team[i].walk(to, 4.5f32.max(far * 2.5), dt);
                } else {
                    let foe = b.wild.at;
                    let a = &mut self.team[i];
                    a.face(sub(foe, a.at));
                }
            } else {
                let ahead = self.team[i - 1].at;
                let d = sub(ahead, self.team[i].at);
                let len = dot([d[0], 0.0, d[2]], [d[0], 0.0, d[2]]).sqrt();
                if len > 1.1 {
                    let to = sub(ahead, [d[0] / len * 1.1, 0.0, d[2] / len * 1.1]);
                    self.team[i].walk(to, 5.0, dt);
                } else {
                    self.team[i].at[1] = ground_height(self.team[i].at[0], self.team[i].at[2]);
                }
            }
        }
        // The wild creature of a battle faces the ally, the ally faces it.
        if let (Some(b), Some(foe)) = (&stage.battle, &mut self.foe) {
            foe.walk(b.wild.at, 3.0, dt);
            if let Some(ally) = self.team.first() {
                foe.face(sub(ally.at, foe.at));
            }
        }
        if let (Some(foe), Some(ally), Some(target)) = (
            self.foe.as_ref().map(|f| f.at),
            self.team.first_mut(),
            lead_target,
        ) && dot(sub(ally.at, target), sub(ally.at, target)) < 0.05
        {
            ally.face(sub(foe, ally.at));
        }
        // Roaming creatures wander around where they live.
        for w in &stage.wilds {
            if let Some(a) = self.wilds.get_mut(&w.id) {
                let angle = t as f32 * 0.35 + w.id as f32 * 1.7;
                let to = add(w.at, [angle.cos() * 1.4, 0.0, angle.sin() * 1.4]);
                a.walk(to, 0.9, dt);
            }
        }
        // Walking on, the camera turns back behind the character, softly, unless the
        // player moved it a moment ago, the character comes towards it, or the player
        // asked for calm.
        if stage.battle.is_none()
            && self.walking
            && !self.calm
            && t - self.touched > CAMERA_REST
            && step > 0.0
        {
            let heading = moved[0].atan2(moved[2]).to_degrees();
            let off = turn(heading - self.orbit);
            if off.abs() < 70.0 {
                self.orbit = (self.orbit + off * (dt * 0.8).min(1.0)).rem_euclid(360.0);
            }
        }
        // On its way: turning round the character (never through it), tilting, zooming.
        let k = 1.0 - (-dt * 7.0).exp();
        self.view[0] = (self.view[0] + turn(self.orbit - self.view[0]) * k).rem_euclid(360.0);
        self.view[1] += (self.tilt - self.view[1]) * k;
        self.view[2] += (self.zoom - self.view[2]) * k;
        // The camera: behind the player, or framing the battle.
        let (eye, look, speed) = match &stage.battle {
            // The opening of a battle: the camera sweeps round from high on the side down
            // to its place behind the team (not when the player asked for calm).
            Some(b) if !self.calm && self.intro.is_some_and(|s| t - s < INTRO) => {
                let s = ((t - self.intro.unwrap_or(t)) / INTRO).clamp(0.0, 1.0) as f32;
                let e = s * s * (3.0 - 2.0 * s);
                let w = b.wild.at;
                let (dx, dz) = (b.camera[0] - w[0], b.camera[2] - w[2]);
                let angle = (1.0 - e) * 1.1;
                let (c, sn) = (angle.cos(), angle.sin());
                let reach = 1.0 + (1.0 - e) * 0.35;
                let eye = [
                    w[0] + (dx * c - dz * sn) * reach,
                    b.camera[1] + (1.0 - e) * 2.6,
                    w[2] + (dx * sn + dz * c) * reach,
                ];
                (eye, b.target, 9.0)
            }
            Some(b) => (b.camera, b.target, 2.5),
            // An evolution: the camera comes closer and turns slowly round the creature.
            None if !self.calm
                && self
                    .evolving
                    .as_ref()
                    .is_some_and(|e| t - e.2 < EVOLVE - 0.3) =>
            {
                let (slot, _, start) = self.evolving.clone().unwrap_or_default();
                let age = (t - start) as f32;
                let at = self.team.get(slot).map_or(self.avatar.at, |a| a.at);
                // From the side away from the character, so that nothing hides it,
                // swinging gently.
                let (dx, dz) = (at[0] - self.avatar.at[0], at[2] - self.avatar.at[2]);
                let away = if dx.hypot(dz) > 0.05 {
                    (-dx).atan2(-dz).to_degrees()
                } else {
                    self.view[0]
                };
                let (eye, look) = orbit_camera(
                    [at[0], at[1] - 0.6, at[2]],
                    away - 25.0 + age * 16.0,
                    10.0,
                    (self.view[2] * 0.55).max(2.2),
                );
                (eye, look, 3.5)
            }
            None => {
                // Riding: a little higher and further back, to see the mount whole.
                let (lift, back) = self
                    .mount()
                    .map_or((0.0, 1.0), |m| (crate::mount::rider(m)[1], 1.25));
                let p = add(self.avatar.at, [0.0, lift, 0.0]);
                let (eye, look) = orbit_camera(p, self.view[0], self.view[1], self.view[2] * back);
                (eye, look, 6.0)
            }
        };
        let kc = 1.0 - (-dt * speed).exp();
        let towards = |a: V3, b: V3| {
            [
                a[0] + (b[0] - a[0]) * kc,
                a[1] + (b[1] - a[1]) * kc,
                a[2] + (b[2] - a[2]) * kc,
            ]
        };
        let before = self.camera;
        self.camera = (towards(self.camera.0, eye), towards(self.camera.1, look));
        let moved = sub(self.camera.0, before.0);
        self.camera_moving = dot(moved, moved) > (0.02 * dt).powi(2);
    }

    /// Moves the character by its speed for `dt` seconds, facing the way, never more than
    /// a few steps from where the game has it (a step the game refused, at the edge of
    /// the world or of a region still closed).
    fn glide(&mut self, stage: &OpenStage, dt: f32) {
        // Riding, the character runs further ahead of the game between two steps.
        let drift = DRIFT * self.mount().map_or(1.0, |m| m.speed());
        let a = &mut self.avatar;
        a.at = add(a.at, [self.velocity[0] * dt, 0.0, self.velocity[2] * dt]);
        let off = sub(
            [a.at[0], 0.0, a.at[2]],
            [stage.player[0], 0.0, stage.player[2]],
        );
        let len = dot(off, off).sqrt();
        if len > drift {
            a.at = add(stage.player, mul(off, drift / len));
        }
        a.at[1] = ground_height(a.at[0], a.at[2]);
        a.face(self.velocity);
    }

    /// The joystick (or the arrow keys) as it is held now: `(x, y)` from −1 to 1, right
    /// and up on the screen; `(0, 0)` when let go. Engines send it whenever it changes;
    /// the character then walks every frame (and `steer` tells the game where it is).
    /// Read as the player's "joystick" setting says: steady, small moves are ignored; on
    /// eight directions, the nearest one.
    pub fn drive(&mut self, x: f32, y: f32) {
        let (x, y) = self.stick.shape(x, y);
        self.drive = [x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0)];
    }

    /// Go there on its own: `east` and `north` metres from the character (a touch on the
    /// little map). A battle or the joystick stops it.
    pub fn head_for(&mut self, east: f32, north: f32) {
        let d = east.hypot(north);
        if d < 0.5 {
            self.goal = None;
            return;
        }
        let at = self.avatar.at;
        self.goal = Some([at[0] + east, at[1], at[2] + north]);
    }

    /// Stops going where the little map said.
    pub fn stop_heading(&mut self) {
        self.goal = None;
    }

    /// Where the character is going (`east`, `north` metres from it), if it is.
    pub fn goal(&self) -> Option<[f32; 2]> {
        let g = self.goal?;
        Some([g[0] - self.avatar.at[0], g[2] - self.avatar.at[2]])
    }

    /// The joystick that takes the character to its goal, the way the camera looks:
    /// `Some([0, 0])` once there (let go, the goal forgotten), `None` without a goal or in
    /// a battle.
    pub fn guide(&mut self) -> Option<[f32; 2]> {
        let goal = self.goal?;
        if self.stage.as_ref().is_none_or(|s| s.battle.is_some()) {
            self.goal = None;
            return None;
        }
        let to = sub(goal, self.avatar.at);
        if to[0].hypot(to[2]) < 1.2 {
            self.goal = None;
            return Some([0.0, 0.0]);
        }
        let (eye, target) = self.camera;
        let f = normalize([target[0] - eye[0], 0.0, target[2] - eye[2]]);
        let r = [f[2], 0.0, -f[0]];
        let dir = normalize([to[0], 0.0, to[2]]);
        Some([dot(dir, r), dot(dir, f)])
    }

    /// When the joystick is let go: the step that tells the game where the character
    /// stops, if it is not there already.
    pub fn settle(&self) -> Option<Command> {
        let stage = self.stage.as_ref()?;
        if stage.battle.is_some() {
            return None;
        }
        let at = add(self.avatar.at, mul(self.velocity, 0.11));
        let off = sub(at, stage.player);
        if off[0].hypot(off[2]) < 0.3 {
            return None;
        }
        let at = decimetres(at[0], at[2]);
        Some(Command::Walk { x: at[0], z: at[1] })
    }

    /// Turns the camera around the character by `degrees` (a drag across the screen).
    pub fn orbit(&mut self, degrees: f32) {
        self.orbit = (self.orbit + degrees).rem_euclid(360.0);
        self.touched = self.now;
    }

    /// Tilts the camera by `degrees` (a drag up or down the screen): more to look down on
    /// the character from above, less to see the land ahead.
    pub fn tilt(&mut self, degrees: f32) {
        let (low, high) = CAMERA_PITCHES;
        self.tilt = (self.tilt + degrees).clamp(low, high);
        self.touched = self.now;
    }

    /// Brings the camera closer (`factor` below 1, a pinch) or further (above 1). Closer,
    /// it comes down a little, over the shoulder; further, it rises to show the land.
    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            let (near, far) = CAMERA_DISTANCES;
            let before = self.zoom;
            self.zoom = (self.zoom * factor).clamp(near, far);
            let (low, high) = CAMERA_PITCHES;
            self.tilt = (self.tilt + (self.zoom - before) * 2.0).clamp(low, high);
            self.touched = self.now;
        }
    }

    /// The chunks of land to load and to drop: those within sight around the place the
    /// camera looks at (a little ahead of it), nearest first, at most `budget` loads at a
    /// time; those well out of sight go. The engine does it and comes back next frame.
    pub fn chunk_work(&mut self, budget: usize) -> ChunkWork {
        let (eye, target) = self.camera;
        let ahead = normalize([target[0] - eye[0], 0.0, target[2] - eye[2]]);
        let reach = self.env.fog_end + 6.0;
        let (cx, cz) = (target[0] + ahead[0] * 18.0, target[2] + ahead[2] * 18.0);
        let wanted = crate::chunk::chunks_around(cx, cz, reach);
        let keep: std::collections::BTreeSet<(i32, i32)> =
            crate::chunk::chunks_around(cx, cz, reach + crate::chunk::CHUNK * 1.5)
                .into_iter()
                .collect();
        let drop: Vec<(i32, i32)> = self
            .chunks
            .iter()
            .filter(|c| !keep.contains(c))
            .copied()
            .collect();
        for c in &drop {
            self.chunks.remove(c);
        }
        let load: Vec<(i32, i32)> = wanted
            .into_iter()
            .filter(|c| !self.chunks.contains(c))
            .take(budget)
            .collect();
        self.chunks.extend(load.iter().copied());
        ChunkWork { load, drop }
    }

    /// Thick grass around the camera's focus, when it must be built again (the camera has
    /// moved a few metres, or a battle starts or ends); `None` keeps the last one.
    pub fn grass(&mut self) -> Option<Mesh> {
        let at = [self.camera.1[0], self.camera.1[2] - 2.0];
        let battle = self.stage.as_ref().and_then(|s| s.battle.as_ref());
        let fight = battle.map(|b| b.wild.id);
        let detail = self.detail;
        let moved = self.grass.as_ref().is_none_or(|(c, f, d)| {
            *f != fight || *d != detail || (c[0] - at[0]).powi(2) + (c[1] - at[1]).powi(2) > 16.0
        });
        if !moved {
            return None;
        }
        // In a battle: short around the creatures, and all along the line of sight from
        // the camera to the wild creature, so that nothing hides it.
        let clear: Vec<[f32; 2]> = battle
            .map(|b| {
                let mut out = vec![[b.wild.at[0], b.wild.at[2]], [b.ally[0], b.ally[2]]];
                let (from, to) = (b.camera, b.wild.at);
                for k in 1..8 {
                    let f = k as f32 / 8.0;
                    out.push([
                        from[0] + (to[0] - from[0]) * f,
                        from[2] + (to[2] - from[2]) * f,
                    ]);
                }
                out
            })
            .unwrap_or_default();
        self.grass = Some((at, fight, detail));
        let radius = detail.grass();
        if radius <= 0.0 {
            // No thick grass: an empty patch replaces the last one.
            return Some(Mesh::default());
        }
        Some(grass_around(at[0], at[1], radius, &clear))
    }

    /// Everything to draw now, apart from the land: the sky first, then the creatures,
    /// the animals, the items, the projectiles and the bursts.
    pub fn draws(&self) -> Vec<Draw> {
        let t = self.now;
        let tf = (t % 100_000.0) as f32;
        let mut out = Vec::new();
        let draw = |key: String, at: V3, euler: V3, scale: f32, time: f32| Draw {
            key,
            at,
            euler,
            scale,
            time,
            burst: None,
            effect: None,
            creature: false,
            far: false,
        };
        let Some(stage) = &self.stage else {
            return out;
        };
        // The sky of the region, around the camera.
        let eye = self.camera.0;
        let place = stage.scene.key();
        let mut far = |key: String, at: V3, euler: V3, scale: f32| {
            let mut d = draw(key, at, euler, scale, tf);
            d.far = true;
            out.push(d);
        };
        // Inside the far clipping plane, whatever the detail.
        let size = (self.far() * 0.9).min(190.0);
        let day = self.day;
        let rain = (self.rain * f32::from(crate::open::RAIN_STEPS)).round() as u8;
        let dome = if rain > 0 {
            format!("sky:{place}:dome:{day}:r{rain}")
        } else {
            format!("sky:{place}:dome:{day}")
        };
        far(dome, eye, [0.0; 3], size);
        let d = self.env.sun_direction;
        let l = normalize([-d[0], -d[1], -d[2]]);
        let l = if l[1] < 0.15 {
            normalize([l[0], 0.35, l[2]])
        } else {
            l
        };
        let pitch = -l[1].asin().to_degrees();
        let yaw = l[0].atan2(l[2]).to_degrees();
        far(
            format!("sky:{place}:sun:{day}"),
            add(
                eye,
                [l[0] * size * 0.9, l[1] * size * 0.9, l[2] * size * 0.9],
            ),
            [pitch, yaw, 0.0],
            9.0 * size / 190.0,
        );
        far(
            format!("sky:{place}:clouds"),
            [eye[0], 0.0, eye[2]],
            [0.0, tf * 0.4, 0.0],
            size / 190.0,
        );
        // After the shower, once the sky has cleared, a rainbow over the horizon ahead.
        if stage.rainbow && self.rain < 0.5 {
            far(
                "rainbow".to_owned(),
                [eye[0], -size * 0.12, eye[2] + size * 0.75],
                [0.0; 3],
                size * 0.3,
            );
        }
        // The rain falls around the player (not in calm mode: it would only flicker).
        if self.rain > 0.25 && !self.calm {
            out.push(draw("rain".to_owned(), self.avatar.at, [0.0; 3], 1.0, tf));
        }
        // What floats in the air of the great land around.
        if !self.calm
            && matches!(stage.scene, crate::realms::Scene::Land(l) if l != koru_core::lands::Land::Origins)
        {
            out.push(draw(
                format!("air:{}", stage.land.key()),
                self.avatar.at,
                [0.0; 3],
                1.0,
                tf,
            ));
        }
        // What happens in this land: in the air, and where it is.
        if let Some((kind, at)) = &stage.news {
            if !self.calm && crate::realms::news_air(*kind).is_some() {
                let key = format!("news_air:{kind:?}");
                out.push(draw(key, self.avatar.at, [0.0; 3], 1.0, tf));
            }
            if let Some(at) = at
                && matches!(
                    kind,
                    koru_core::tidings::Kind::Festival | koru_core::tidings::Kind::Cache
                )
            {
                out.push(draw(format!("news:{kind:?}"), *at, [0.0; 3], 1.0, tf));
            }
        }
        // The sites of the investigations around.
        for (s, at, done) in &stage.sites {
            let which = match s {
                koru_core::lands::Site::Trace(_, n) => *n,
                koru_core::lands::Site::Heart(_) => 2,
            };
            let state = if *done { "done" } else { "todo" };
            out.push(draw(
                format!("site:{}:{which}:{state}", s.land().key()),
                *at,
                [0.0; 3],
                1.0,
                tf,
            ));
        }
        // The creatures. In the water they swim: their back at the surface, bobbing and
        // rocking, rings of ripples around them (they wade where it is shallow); those that
        // float hover over the land and the water alike.
        let mut ripples: Vec<V3> = Vec::new();
        let mut actor = |a: &Actor, roll: f32| {
            let phase = a.at[0] * 1.7 + a.at[2] * 0.9;
            let bob = (tf * 1.8 + phase).sin();
            let (species, stage) = a
                .key
                .strip_prefix("creature:")
                .and_then(|k| k.split_once(':'))
                .map_or((None, 0), |(k, st)| {
                    (crate::species(k), st.parse::<u8>().unwrap_or(0))
                });
            let floats = species.is_some_and(|s| crate::model::floats(s, stage));
            let fish = species.is_some_and(|s| crate::model::fish(s, stage));
            let mut roll = roll;
            let surface = water_surface(a.at[0], a.at[2]);
            let at = match surface {
                // A fish swims half in the water, its fin above.
                Some(w) if fish && w - a.at[1] > SWIM_DEPTH => {
                    ripples.push([a.at[0], w + 0.012, a.at[2]]);
                    roll += bob * 6.0;
                    [a.at[0], (w - 0.5 + bob * 0.04).max(a.at[1]), a.at[2]]
                }
                _ if floats => {
                    let base = surface.map_or(a.at[1], |w| w.max(a.at[1]));
                    [a.at[0], base + 0.06 + bob * 0.06, a.at[2]]
                }
                Some(w) if w - a.at[1] > SWIM_DEPTH => {
                    ripples.push([a.at[0], w + 0.012, a.at[2]]);
                    roll += bob * 5.0;
                    [a.at[0], w - CREATURE_SINK + bob * 0.035, a.at[2]]
                }
                Some(w) => [a.at[0], (w - CREATURE_SINK).max(a.at[1]), a.at[2]],
                None => a.at,
            };
            let mut d = draw(a.key.clone(), at, [0.0, a.yaw, roll], 1.0, tf);
            d.creature = true;
            d.effect = a.effect.map(|(anim, start)| (anim, (t - start) as f32));
            d
        };
        // The player's character, walking or standing; or seated on its mount, which
        // trots with the ground covered (its team out of sight meanwhile).
        let riding = self.mount();
        let mut seat = self.avatar.at;
        if let Some(m) = riding {
            let mut horse = draw(
                format!("mount:{}", m.key()),
                self.avatar.at,
                [0.0, self.avatar.yaw, 0.0],
                1.0,
                if self.calm { 0.0 } else { self.stride * 0.32 },
            );
            horse.creature = true;
            out.push(horse);
            let r = crate::mount::rider(m);
            let gait = if m == koru_core::data::Mount::Horse && self.walking && !self.calm {
                (self.stride * 0.32 * std::f32::consts::TAU * 3.4)
                    .sin()
                    .abs()
                    * 0.05
            } else {
                0.0
            };
            seat = add(
                self.avatar.at,
                crate::mesh::rotate([r[0], r[1] + gait, r[2]], [0.0, self.avatar.yaw, 0.0]),
            );
        }
        let mut me = draw(
            format!("person:{}:{}", self.character, self.pose(t).key()),
            seat,
            [0.0, self.avatar.yaw, 0.0],
            1.0,
            tf,
        );
        me.creature = true;
        out.push(me);
        if riding.is_none() {
            for (i, a) in self.team.iter().enumerate() {
                let mut d = actor(a, 0.0);
                // Evolving: the creature rises, turns and shines, its old form and the new
                // one taking turns faster and faster, until the light bursts.
                if let Some((slot, from, start)) = &self.evolving
                    && *slot == i
                    && t - start < EVOLVE
                {
                    let age = (t - start) as f32;
                    let flash = EVOLVE_FLASH as f32;
                    if age < flash {
                        let up = (age / 0.8).min(1.0);
                        d.at[1] += 0.35 * up * up * (3.0 - 2.0 * up);
                        if !self.calm {
                            d.euler[1] += age * age * 120.0;
                            d.scale *= 1.0 + 0.06 * (age * 14.0).sin();
                            let beat = (age * age * 2.2 * std::f32::consts::TAU).sin();
                            if age < 0.6 || beat < 0.2 {
                                d.key = from.clone();
                            }
                        } else {
                            d.key = from.clone();
                        }
                        // A ring of light turns round it, closing in.
                        let ring = 0.75 - 0.45 * (age / flash);
                        for k in 0..6 {
                            let angle = age * 4.0 + k as f32 * std::f32::consts::TAU / 6.0;
                            out.push(draw(
                                "sparkle:still".to_owned(),
                                add(
                                    d.at,
                                    [
                                        angle.cos() * ring,
                                        0.25 + 0.6 * (age / flash),
                                        angle.sin() * ring,
                                    ],
                                ),
                                [0.0, angle.to_degrees(), 0.0],
                                1.6,
                                tf,
                            ));
                        }
                    } else {
                        let down = ((age - flash) / 0.6).min(1.0);
                        d.at[1] += 0.35 * (1.0 - down);
                    }
                }
                out.push(d);
            }
        }
        out.extend(self.wilds.values().map(|a| actor(a, 0.0)));
        // The people of the world, turned towards the player when near; a golden "!" over
        // the one the story leads to.
        let me = self.avatar.at;
        for n in &self.people {
            let (x, z) = (n.at[0] as f32 / 10.0, n.at[1] as f32 / 10.0);
            let at = [x, ground_height(x, z), z];
            let d = sub([me[0], 0.0, me[2]], [x, 0.0, z]);
            let near = dot(d, d) < 64.0;
            let yaw = if near {
                (-d[0]).atan2(-d[2]).to_degrees()
            } else {
                (n.id as f32 * 47.0) % 360.0
            };
            let mut p = draw(
                format!("person:{}:idle0", n.person),
                at,
                [0.0, yaw, 0.0],
                1.0,
                tf,
            );
            p.creature = true;
            out.push(p);
            if let koru_core::story::Role::Story(sp) = n.role
                && Some(sp) == self.story_speaker
            {
                let bob = if self.calm {
                    0.0
                } else {
                    (tf * 2.2).sin() * 0.08
                };
                // A challenge (Maël in one of his chapters, or once the story is over; the
                // Curator; a creature to calm): crossed swords instead of the bubble.
                let duel = self.story_duel;
                out.push(draw(
                    if duel { "duel" } else { "talk" }.to_owned(),
                    add(at, [0.0, if duel { 2.45 } else { 2.15 } + bob, 0.0]),
                    [0.0, tf * 60.0 % 360.0, 0.0],
                    if duel { 2.1 } else { 1.6 },
                    tf,
                ));
            } else if let Some(&cue) = self.cues.get(&n.id) {
                // Someone of a village or an arena who waits for the player: a pink gift
                // (a favour), crossed swords (a duel still to win). Smaller than the
                // story's marker, and still.
                out.push(draw(
                    cue.to_owned(),
                    add(at, [0.0, 2.3, 0.0]),
                    [0.0, tf * 40.0 % 360.0, 0.0],
                    1.5,
                    tf,
                ));
            }
        }
        // The prologue: Koruval lies wounded by the ancient symbol, a glow beating slowly
        // (still with "reduced motion"). The stone stays there afterwards.
        {
            let [x, z] = crate::great::SIGN;
            let at = [x, ground_height(x, z), z];
            let d = sub(at, eye);
            if dot(d, d) < 90.0 * 90.0 {
                let lit = self.story_prologue;
                let key = if lit { "sign:lit" } else { "sign:dim" };
                out.push(draw(
                    key.to_owned(),
                    at,
                    [0.0, crate::great::SIGN_YAW, 0.0],
                    1.0,
                    tf,
                ));
            }
            if let Some(at) = self.stage.as_ref().and_then(|s| s.wounded) {
                let beat = if self.calm {
                    0.5
                } else {
                    0.5 + 0.5 * (tf * 1.6).sin()
                };
                // Lying on its side, breathing.
                let mut c = draw(
                    format!("creature:{}:0", koru_core::SpeciesId::COMPANION.key()),
                    add(at, [0.0, 0.22, 0.0]),
                    [0.0, 215.0, 72.0],
                    1.0 + 0.015 * beat,
                    tf,
                );
                c.creature = true;
                out.push(c);
                for k in 0..5 {
                    let a = k as f32 * std::f32::consts::TAU / 5.0;
                    out.push(draw(
                        "sparkle:still".to_owned(),
                        add(at, [a.cos() * 0.75, 0.35 + 0.35 * beat, a.sin() * 0.75]),
                        [0.0, a.to_degrees(), 0.0],
                        0.7 + 0.6 * beat,
                        tf,
                    ));
                }
            }
        }
        // The Great Koru, by the camp: as unfurled as the story is far along.
        {
            let [gx, gz] = koru_core::story::GREAT_KORU;
            let (x, z) = (gx as f32 / 10.0, gz as f32 / 10.0);
            let at = [x, ground_height(x, z) - 0.15, z];
            let d = sub(at, eye);
            if dot(d, d) < 160.0 * 160.0 {
                let stage = self.story_chapter.min(crate::great::STAGES);
                let key = if stage < crate::great::STAGES || self.story_ending == 0 {
                    format!("great_koru:{stage}")
                } else {
                    format!("great_koru:{stage}:{}", self.story_ending)
                };
                out.push(draw(key, at, [0.0, 0.0, 0.0], 1.0, tf));
            }
        }
        // Over a creature already befriended, a small heart: no need to meet it again.
        for a in self.wilds.values() {
            let species = a.key.split(':').nth(1).unwrap_or("");
            if self.friends.contains(species) {
                let bob = if self.calm {
                    0.0
                } else {
                    (tf * 2.0).sin() * 0.06
                };
                out.push(draw(
                    "heart:still".to_owned(),
                    add(a.at, [0.0, 1.45 + bob, 0.0]),
                    [0.0, a.yaw, 0.0],
                    1.6,
                    tf,
                ));
            }
        }
        if let Some(f) = &self.foe {
            out.push(actor(f, if f.resting { 14.0 } else { 0.0 }));
        }
        // Ripples around the swimmers, the character too.
        if self.swimming
            && let Some(w) = water_surface(self.avatar.at[0], self.avatar.at[2])
        {
            ripples.push([self.avatar.at[0], w + 0.012, self.avatar.at[2]]);
        }
        for (k, at) in ripples.into_iter().enumerate() {
            out.push(draw(
                "ripple".into(),
                at,
                [0.0, k as f32 * 37.0, 0.0],
                1.0,
                tf,
            ));
        }
        // The animals near the camera; in calm mode they stay still.
        let time = if self.calm { 0.0 } else { tf };
        let player = [self.avatar.at[0], self.avatar.at[2]];
        let ahead = normalize(sub(self.camera.1, eye));
        for c in &self.life {
            let home = sub([c.home[0], eye[1], c.home[1]], eye);
            if dot(home, home).sqrt() > 80.0 + c.range {
                continue;
            }
            let s = crate::life::spot(c, time, player);
            let to = sub(s.at, eye);
            let dist = dot(to, to).sqrt();
            if s.hidden || dist > self.detail.life() || (dot(to, ahead) < 0.0 && dist > 3.0) {
                continue;
            }
            let mut d = draw(
                format!("life:{}", c.kind.key()),
                s.at,
                [s.tilt, s.yaw, 0.0],
                c.kind.size(),
                time,
            );
            d.creature = true;
            out.push(d);
        }
        // The garden of the camp, and what grows there.
        if let Some((bed, plants)) = &stage.garden {
            out.push(draw("garden:bed".to_owned(), *bed, [0.0; 3], 1.0, tf));
            for (at, grown, seed) in plants {
                out.push(draw(
                    format!("garden:{grown}:{seed}"),
                    *at,
                    [0.0; 3],
                    1.4,
                    tf,
                ));
            }
        }
        // The items lying around, turning slowly.
        for l in &stage.loot {
            let item = serde_json::to_value(l.item)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default();
            out.push(draw(
                format!("item:{item}"),
                l.at,
                [0.0, tf * 40.0, 0.0],
                1.6,
                tf,
            ));
        }
        // The projectiles of attacks, flying in an arc.
        for f in &self.flying {
            if t < f.start {
                continue;
            }
            let k = ((t - f.start) as f32 / f.duration).clamp(0.0, 1.0);
            let (from, to) = (f.from, f.to);
            let side = normalize(cross(sub(to, from), [0.0, 1.0, 0.0]));
            let arc = (k * std::f32::consts::PI).sin();
            let at = add(
                add(
                    from,
                    [
                        (to[0] - from[0]) * k,
                        (to[1] - from[1]) * k + arc * 0.7,
                        (to[2] - from[2]) * k,
                    ],
                ),
                [side[0] * f.spread * arc, 0.0, side[2] * f.spread * arc],
            );
            out.push(draw(f.key.clone(), at, [0.0; 3], 1.4, (t - f.start) as f32));
        }
        // The mounts that wait to be found, a glitter rising above them to be seen from
        // afar.
        if let Some(stage) = &self.stage {
            for (key, at) in &stage.parked {
                let mut m = draw(format!("mount:{key}"), *at, [0.0, 35.0, 0.0], 1.0, 0.0);
                m.creature = true;
                out.push(m);
                if !self.calm {
                    for k in 0..4 {
                        let age = (t + f64::from(k) * 0.4).rem_euclid(1.6) as f32;
                        let mut d = draw(
                            "sparkle".to_owned(),
                            add(*at, [0.0, 1.0 + age * 0.8, 0.0]),
                            [0.0; 3],
                            1.5,
                            age,
                        );
                        d.burst = Some(k as f32 * 0.23);
                        out.push(d);
                    }
                }
            }
        }
        // Where the player asked to go on the little map: a column of sparkles there.
        if let Some(g) = self.goal {
            let at = [g[0], ground_height(g[0], g[2]), g[2]];
            for k in 0..5 {
                let age = (t + f64::from(k) * 0.3).rem_euclid(1.5) as f32;
                let mut d = draw(
                    "sparkle".to_owned(),
                    add(at, [0.0, 0.2 + age * 1.0, 0.0]),
                    [0.0; 3],
                    1.6,
                    age,
                );
                d.burst = Some(k as f32 * 0.19);
                out.push(d);
            }
        }
        // The opening of a battle: a « ! » pops up over the wild creature.
        if let (Some(start), Some(foe)) = (self.intro, &self.foe)
            && t - start < INTRO
        {
            let age = (t - start) as f32;
            let pop = (age * 7.0).min(1.0) * (1.0 + 0.25 * (age * 9.0).sin().max(0.0));
            let fade = if age > INTRO as f32 - 0.3 {
                (INTRO as f32 - age) / 0.3
            } else {
                1.0
            };
            out.push(draw(
                "alert".to_owned(),
                add(foe.at, [0.0, 1.55 + age * 0.15, 0.0]),
                [0.0; 3],
                1.8 * pop * fade.max(0.0),
                age,
            ));
        }
        // In a battle, nothing stands between the camera and the wild creature: the other
        // creatures, animals, people and things on the way are not drawn.
        if let (Some(_), Some(foe)) = (&stage.battle, &self.foe) {
            let eye = self.camera.0;
            let mut keep: Vec<V3> = self.team.iter().map(|a| a.at).collect();
            keep.push(foe.at);
            keep.push(self.avatar.at);
            out.retain(|d| {
                let movable = [
                    "creature:",
                    "life:",
                    "person:",
                    "item:",
                    "mount:",
                    "great_koru",
                ]
                .iter()
                .any(|p| d.key.starts_with(p));
                // The team, the creature and the character stay (bobbing on the water
                // or not: only where they stand counts).
                let ours = keep
                    .iter()
                    .any(|k| (k[0] - d.at[0]).abs() < 0.05 && (k[2] - d.at[2]).abs() < 0.05);
                !movable || ours || !in_the_way(eye, foe.at, d.at)
            });
        }
        // The bursts of particles.
        for b in &self.bursts {
            if t < b.start {
                continue;
            }
            let mut d = draw(b.key.clone(), b.at, [0.0; 3], 1.5, (t - b.start) as f32);
            d.burst = Some(b.phase);
            out.push(d);
        }
        out
    }

    /// The character's pose this frame: breathing while standing, or the frame of the
    /// walk (or of the jog, when going fast) for the ground covered, so that the feet do
    /// not slide.
    fn pose(&self, now: f64) -> crate::people::Pose {
        use crate::people::{
            FLOAT_FRAMES, FLOAT_SECONDS, IDLE_FRAMES, IDLE_SECONDS, JOG_FRAMES, JOG_STRIDE, Pose,
            RIDE_FRAMES, RIDE_SECONDS, SWIM_FRAMES, SWIM_STRIDE, WALK_FRAMES, WALK_STRIDE,
        };
        let frame = |cycle: f32, n: u8| ((cycle.rem_euclid(1.0)) * f32::from(n)) as u8 % n;
        if self.mount().is_some() {
            return Pose::Ride(if self.calm {
                0
            } else {
                frame((now as f32) / RIDE_SECONDS, RIDE_FRAMES)
            });
        }
        if self.swimming {
            return if self.walking {
                Pose::Swim(frame(self.stride / SWIM_STRIDE, SWIM_FRAMES))
            } else {
                Pose::Float(if self.calm {
                    0
                } else {
                    frame((now as f32) / FLOAT_SECONDS, FLOAT_FRAMES)
                })
            };
        }
        if !self.walking {
            // Still, in calm mode.
            Pose::Idle(if self.calm {
                0
            } else {
                frame((now as f32) / IDLE_SECONDS, IDLE_FRAMES)
            })
        } else if self.pace > 2.6 {
            Pose::Jog(frame(self.stride / JOG_STRIDE, JOG_FRAMES))
        } else {
            Pose::Walk(frame(self.stride / WALK_STRIDE, WALK_FRAMES))
        }
    }

    /// A step with the joystick (or the arrow keys): `(x, y)` from −1 to 1, right and
    /// up on the screen, the length being how far it is pushed. Walks a little ahead of
    /// the character in that direction, as seen from the camera; engines send it a few
    /// times a second while the stick is held.
    pub fn steer(&self, x: f32, y: f32) -> Option<Command> {
        let stage = self.stage.as_ref()?;
        let (x, y) = self.stick.shape(x, y);
        let push = (x * x + y * y).sqrt();
        if stage.battle.is_some() || push < 0.2 {
            return None;
        }
        let push = push.min(1.0);
        // Touching a wild creature as it is drawn (it wanders around its spot): it wants
        // to play.
        let me = self.avatar.at;
        if let Some((&id, _)) = self.wilds.iter().find(|(_, w)| {
            let d = sub(w.at, me);
            d[0].hypot(d[2]) < 1.0
        }) && stage.wilds.iter().any(|w| w.id == id)
        {
            return Some(Command::Approach { id });
        }
        // Already on its way (`drive`): the game goes where the character will be by the
        // next step.
        if dot(self.velocity, self.velocity) > 0.04 {
            let at = add(self.avatar.at, mul(self.velocity, 0.3));
            let at = decimetres(at[0], at[2]);
            return Some(Command::Walk { x: at[0], z: at[1] });
        }
        let (eye, target) = self.camera;
        let f = normalize([target[0] - eye[0], 0.0, target[2] - eye[2]]);
        let r = [f[2], 0.0, -f[0]];
        let dir = normalize([r[0] * x + f[0] * y, 0.0, r[2] * x + f[2] * y]);
        // A step a little longer than what the character walks in the meantime.
        let step = 0.6 + 1.2 * push;
        let from = self.avatar.at;
        let at = decimetres(from[0] + dir[0] * step, from[2] + dir[2] * step);
        Some(Command::Walk { x: at[0], z: at[1] })
    }

    /// What a tap at `(x, y)` (pixels from the top left) on a `width` × `height` screen
    /// means: meet a creature, pick up an item or walk there. The engine plays the first
    /// command the game accepts.
    pub fn tap(&self, x: f32, y: f32, width: f32, height: f32) -> Option<Vec<Command>> {
        let stage = self.stage.as_ref()?;
        if stage.battle.is_some() || width <= 0.0 || height <= 0.0 {
            return None;
        }
        let (eye, target) = self.camera;
        let aspect = width / height;
        let tan = (field_of_view(aspect).to_radians() / 2.0).tan();
        let f = normalize(sub(target, eye));
        let r = normalize(cross([0.0, 1.0, 0.0], f));
        let u = cross(f, r);
        let screen = |p: V3| -> Option<(f32, f32)> {
            let v = sub(p, eye);
            let z = dot(v, f);
            (z > 0.1).then(|| {
                (
                    (dot(v, r) / (z * tan * aspect) * 0.5 + 0.5) * width,
                    (0.5 - dot(v, u) / (z * tan) * 0.5) * height,
                )
            })
        };
        let near = |p: V3, size: f32| {
            screen(add(p, [0.0, 0.45, 0.0])).and_then(|(sx, sy)| {
                let dist = dot(sub(p, eye), sub(p, eye)).sqrt().max(1.0);
                let reach = (size * height / dist).max(36.0);
                let d = ((sx - x).powi(2) + (sy - y).powi(2)).sqrt();
                (d < reach).then_some(d)
            })
        };
        // Someone of the world: talk with them (or walk up to them).
        let person = self
            .people
            .iter()
            .filter_map(|n| {
                let (x, z) = (n.at[0] as f32 / 10.0, n.at[1] as f32 / 10.0);
                near([x, ground_height(x, z) + 0.6, z], 1.8).map(|d| (d, n.id, [x, z]))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, at)) = person {
            let me = self.avatar.at;
            let d = sub([at[0], 0.0, at[1]], [me[0], 0.0, me[2]]);
            let len = dot(d, d).sqrt().max(1e-3);
            let stop = (len - 1.4).max(0.0) / len;
            let p = decimetres(me[0] + d[0] * stop, me[2] + d[2] * stop);
            // Up close, a tap talks; from afar, it walks up to them first.
            return Some(if len < 4.0 {
                vec![Command::Talk { id }, Command::Walk { x: p[0], z: p[1] }]
            } else {
                vec![Command::Walk { x: p[0], z: p[1] }]
            });
        }
        // A creature: walk up to it. A battle only starts from the button that offers it,
        // never from a tap meant to walk.
        let creature = self
            .wilds
            .iter()
            .filter_map(|(id, a)| near(a.at, 1.6).map(|d| (d, *id, a.at)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, _, at)) = creature {
            // Stop a step before it.
            let me = self.avatar.at;
            let d = sub([at[0], 0.0, at[2]], [me[0], 0.0, me[2]]);
            let len = dot(d, d).sqrt().max(1e-3);
            let stop = (len - 1.6).max(0.0) / len;
            let p = decimetres(me[0] + d[0] * stop, me[2] + d[2] * stop);
            return Some(vec![Command::Walk { x: p[0], z: p[1] }]);
        }
        // Something on the ground.
        let item = stage
            .loot
            .iter()
            .filter_map(|l| near(l.at, 1.2).map(|d| (d, l.id, l.at)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, at)) = item {
            let p = decimetres(at[0], at[2]);
            return Some(vec![
                Command::PickUp { id },
                Command::Walk { x: p[0], z: p[1] },
            ]);
        }
        // The ground: follow the ray from the camera until it meets the land.
        let (nx, ny) = (x / width * 2.0 - 1.0, 1.0 - y / height * 2.0);
        let dir = normalize(add(
            f,
            add(
                [
                    r[0] * nx * tan * aspect,
                    r[1] * nx * tan * aspect,
                    r[2] * nx * tan * aspect,
                ],
                [u[0] * ny * tan, u[1] * ny * tan, u[2] * ny * tan],
            ),
        ));
        let mut d = 0.5;
        while d < 140.0 {
            let p = add(eye, [dir[0] * d, dir[1] * d, dir[2] * d]);
            if p[1] <= ground_height(p[0], p[2]) {
                // Far taps (near the horizon) walk at most 20 m in their direction.
                let from = stage.player;
                let (dx, dz) = (p[0] - from[0], p[2] - from[2]);
                let len = (dx * dx + dz * dz).sqrt();
                let k = if len > 20.0 { 20.0 / len } else { 1.0 };
                let at = decimetres(from[0] + dx * k, from[2] + dz * k);
                return Some(vec![Command::Walk { x: at[0], z: at[1] }]);
            }
            d += 0.25;
        }
        None
    }
}

/// How deep the water must be for a creature to swim rather than wade (metres).
const SWIM_DEPTH: f32 = 0.3;
/// How far below the surface a swimming creature's feet are (metres).
const CREATURE_SINK: f32 = 0.25;

/// Whether there is water to swim in at `p`, however little: a lake, the stream.
pub fn swimming_at(p: V3) -> bool {
    water_surface(p[0], p[2]).is_some_and(|w| w - ground_height(p[0], p[2]) > 0.04)
}

/// Pushed less than this, the joystick does nothing.
const DRIVE_DEAD: f32 = 0.15;
/// How far ahead of the game the character may walk (metres).
const DRIFT: f32 = 3.0;

/// Whether something at `p` stands in the way from the eye to the creature at `foe` (its
/// body, half a metre up): within 1.3 m of the line of sight, before the creature.
fn in_the_way(eye: V3, foe: V3, p: V3) -> bool {
    let target = add(foe, [0.0, 0.5, 0.0]);
    let seg = sub(target, eye);
    let len2 = dot(seg, seg).max(1e-4);
    let k = dot(sub(add(p, [0.0, 0.5, 0.0]), eye), seg) / len2;
    if !(0.0..0.92).contains(&k) {
        return false;
    }
    let near = add(eye, mul(seg, k));
    let off = sub(add(p, [0.0, 0.5, 0.0]), near);
    dot(off, off) < 1.3 * 1.3
}

/// How long the opening of a battle lasts, in seconds.
const INTRO: f64 = 1.8;

/// How long an evolution lasts, and when, in it, the new form bursts out (seconds).
pub const EVOLVE: f64 = 3.2;
pub const EVOLVE_FLASH: f64 = 2.2;

/// Whether two creature keys (`creature:plumo:0`) are of the same species.
fn same_species(a: &str, b: &str) -> bool {
    let species = |k: &str| k.rsplit_once(':').map(|(s, _)| s.to_owned());
    a.starts_with("creature:") && species(a) == species(b)
}

/// After the player moves the camera, how long it stays where they put it (seconds).
const CAMERA_REST: f64 = 4.0;

/// An angle (degrees) between −180 and 180: the shortest way round.
fn turn(degrees: f32) -> f32 {
    (degrees + 540.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_goes_from_morning_to_a_golden_evening_and_back() {
        use crate::open::{DAY_STEPS, environment_at, evening};
        let warmest = (0..DAY_STEPS)
            .max_by(|a, b| evening(*a).total_cmp(&evening(*b)))
            .unwrap();
        assert!(evening(warmest) > 0.95 && evening(0) < 1e-3 && evening(DAY_STEPS / 4) < 1e-3);
        // The evening: a warmer horizon and sun, a lower sun, never dark.
        let noon = environment_at(PlaceId::Meadow, DAY_STEPS / 4);
        let dusk = environment_at(PlaceId::Meadow, warmest);
        assert!(
            dusk.sky_horizon[0] >= noon.sky_horizon[0] && dusk.sky_horizon[2] < noon.sky_horizon[2]
        );
        assert!(dusk.sun_direction[1].abs() < noon.sun_direction[1].abs());
        let light = |c: [f32; 4]| c[0] + c[1] + c[2];
        assert!(light(dusk.ambient) > light(noon.ambient) * 0.8);
        // Under the ground, the same at every hour.
        assert_eq!(
            environment_at(PlaceId::Cave, warmest).sky_top,
            environment_at(PlaceId::Cave, 0).sky_top
        );
        // The sky of every step is a model; the director draws the one of now.
        assert!(model(&format!("sky:Meadow:dome:{warmest}")).is_some());
        assert!(model("sky:Meadow:sun:3").is_some() && model("sky:Meadow:dome:x").is_none());
        let mut d = Director::new();
        let game = Game::new(1);
        d.show(&game, Vec::new(), 0.0);
        d.step(600.0, 0.1, 0.6);
        let keys: Vec<String> = d.draws().into_iter().map(|x| x.key).collect();
        let now = format!(
            "sky:Camp:dome:{}",
            (600 / 60 + u64::from(DAY_START)) % u64::from(DAY_STEPS)
        );
        assert!(keys.contains(&now), "{keys:?}");
    }

    #[test]
    fn under_the_rain_the_sky_greys_and_drops_fall_around() {
        use koru_core::game::{RAIN_EVERY, RAIN_FROM};
        // The sky under the rain is a model too, and so is the rain.
        assert!(model("sky:Meadow:dome:18:r4").is_some());
        assert!(model("sky:Meadow:dome:18:rx").is_none());
        assert_eq!(model("rain").unwrap().parts[0].anim, Anim::Fall);
        let look = |d: &Director| {
            let keys: Vec<String> = d.draws().into_iter().map(|x| x.key).collect();
            (keys, d.env.sky_top)
        };
        let settle = |d: &mut Director, from: f64, seconds: u32| {
            for i in 0..seconds * 10 {
                d.step(from + f64::from(i) * 0.1, 0.1, 0.6);
            }
        };
        let dry = Game::new(1);
        let mut wet = dry.clone();
        wet.walked = RAIN_FROM + 10;
        assert!(wet.raining() && !dry.raining());
        assert_eq!(RAIN_EVERY, 15_000);
        // Dry: no rain, a blue sky.
        let mut d = Director::new();
        d.show(&dry, Vec::new(), 0.0);
        settle(&mut d, 0.0, 3);
        let (keys, dry_sky) = look(&d);
        assert!(
            !keys.iter().any(|k| k == "rain" || k.ends_with(":r4")),
            "{keys:?}"
        );
        // The game says it rains: the shower comes over twenty seconds.
        d.show(&wet, Vec::new(), 3.0);
        settle(&mut d, 3.0, 5);
        assert!(d.rain > 0.1 && d.rain < 0.5, "{}", d.rain);
        settle(&mut d, 8.0, 25);
        assert_eq!(d.rain, 1.0);
        let (keys, wet_sky) = look(&d);
        assert!(keys.iter().any(|k| k == "rain"), "{keys:?}");
        assert!(
            keys.iter()
                .any(|k| k.starts_with("sky:") && k.ends_with(":r4"))
        );
        let grey = |c: [f32; 4]| (c[2] - c[0]).abs();
        assert!(grey(wet_sky) < grey(dry_sky), "{wet_sky:?} {dry_sky:?}");
        // A game opened under the rain: it rains at once.
        let mut d = Director::new();
        d.show(&wet, Vec::new(), 0.0);
        settle(&mut d, 0.0, 1);
        assert!(look(&d).0.iter().any(|k| k == "rain"));
        // Calm mode: the sky greys, nothing flickers down.
        let mut calm = wet.clone();
        calm.settings.reduce_motion = true;
        let mut d = Director::new();
        d.show(&calm, Vec::new(), 0.0);
        settle(&mut d, 0.0, 1);
        let (keys, _) = look(&d);
        assert!(!keys.iter().any(|k| k == "rain"));
        assert!(keys.iter().any(|k| k.ends_with(":r4")));
    }

    #[test]
    fn the_garden_of_the_camp_shows_what_grows_there() {
        use koru_core::game::{GARDEN, GROW, Plot};
        assert!(model("garden:bed").is_some());
        assert!(model("garden:2:1").is_some() && model("garden:3:0").is_none());
        let mut game = Game::new(2);
        game.walked = GROW;
        game.garden = vec![
            Plot {
                item: koru_core::ItemId::SweetBerry,
                planted: GROW,
            },
            Plot {
                item: koru_core::ItemId::SpicyBerry,
                planted: 0,
            },
        ];
        game.position = [GARDEN[0], GARDEN[1] - 30];
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let keys: Vec<String> = d.draws().into_iter().map(|x| x.key).collect();
        assert!(keys.iter().any(|k| k == "garden:bed"));
        assert!(keys.iter().any(|k| k == "garden:0:0"), "a sprout: {keys:?}");
        assert!(keys.iter().any(|k| k == "garden:2:2"), "ripe spicy berries");
        // Far away: not drawn.
        game.position = koru_core::world::region(koru_core::PlaceId::Lake).center;
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        assert!(!d.draws().iter().any(|x| x.key.starts_with("garden:")));
        // Nothing grows over its bed.
        let [gx, gz] = GARDEN;
        assert!(crate::open::bare(gx as f32 / 10.0, gz as f32 / 10.0));
    }

    #[test]
    fn after_the_shower_a_rainbow_stands_over_the_horizon() {
        use koru_core::game::{RAIN_FROM, RAIN_TO};
        let m = model("rainbow").expect("the rainbow");
        assert_eq!(m.parts[0].name, "rainbow");
        assert_eq!(style("rainbow", false), Style::FAR);
        let settle = |d: &mut Director, from: f64, seconds: u32| {
            for i in 0..seconds * 10 {
                d.step(from + f64::from(i) * 0.1, 0.1, 0.6);
            }
        };
        let bow = |d: &Director| d.draws().into_iter().find(|x| x.key == "rainbow");
        let mut wet = Game::new(1);
        wet.walked = RAIN_FROM + 10;
        let mut after = wet.clone();
        after.walked = RAIN_TO + 10;
        assert!(after.rainbow());
        // Under the rain, none; once the shower has cleared, far away and ahead.
        let mut d = Director::new();
        d.show(&wet, Vec::new(), 0.0);
        settle(&mut d, 0.0, 2);
        assert!(bow(&d).is_none());
        d.show(&after, Vec::new(), 2.0);
        settle(&mut d, 2.0, 3);
        assert!(bow(&d).is_none(), "not while the sky is still grey");
        settle(&mut d, 5.0, 25);
        let b = bow(&d).expect("a rainbow");
        assert!(b.far);
        assert!(b.at[2] > d.camera.0[2] + 50.0, "{:?}", b.at);
        // Over: gone.
        d.show(&Game::new(1), Vec::new(), 30.0);
        settle(&mut d, 30.0, 1);
        assert!(bow(&d).is_none());
    }

    #[test]
    fn one_swims_in_any_water_however_shallow() {
        use crate::open::{STREAM_HALF, WATER, stream_at};
        // The stream of the valley: half a metre of water in its middle.
        let [x, z] = [37.0, 60.0];
        assert!(stream_at(x, z).0 < STREAM_HALF);
        assert!(swimming_at([x, 0.0, z]));
        // Its bank, and the dry land of the camp: no water.
        assert!(!swimming_at([x + STREAM_HALF + 4.0, 0.0, z]));
        assert!(water_surface(0.0, 0.0).is_none());
        // The shallow shore of a lake of the wild lands: a hand of water is enough.
        let shallow = (0..400)
            .flat_map(|i| (0..400).map(move |j| [300.0 + i as f32 * 3.0, 300.0 + j as f32 * 3.0]))
            .find(|p| {
                let h = ground_height(p[0], p[1]);
                h < WATER - 0.08 && h > WATER - 0.4 && water_surface(p[0], p[1]).is_some()
            })
            .expect("a lake shore");
        assert!(swimming_at([shallow[0], 0.0, shallow[1]]));
    }

    #[test]
    fn the_camera_turns_tilts_and_zooms_and_never_loses_the_character() {
        let mut d = Director::new();
        d.zoom(0.1);
        assert_eq!(d.zoom, CAMERA_DISTANCES.0);
        // Closer, it comes down a little, over the shoulder.
        assert!(d.tilt < CAMERA_PITCH);
        d.zoom(100.0);
        assert_eq!(d.zoom, CAMERA_DISTANCES.1);
        d.zoom(f32::NAN);
        assert_eq!(d.zoom, CAMERA_DISTANCES.1);
        d.tilt(500.0);
        assert_eq!(d.tilt, CAMERA_PITCHES.1);
        d.orbit(-90.0);
        assert_eq!(d.orbit, 270.0);
        assert_eq!(turn(350.0), -10.0);
        // Over hills and lakes, the camera stays above the land, and the land never
        // stands between it and the character.
        for i in 0..300 {
            let (x, z) = (200.0 + i as f32 * 7.3, -150.0 - i as f32 * 4.1);
            let player = [x, ground_height(x, z), z];
            for yaw in [0.0, 90.0, 200.0] {
                let (eye, _) = orbit_camera(player, yaw, CAMERA_PITCH, CAMERA_DISTANCE);
                assert!(eye[1] > ground_height(eye[0], eye[2]) + 0.8, "{player:?}");
                let head = add(player, [0.0, 1.2, 0.0]);
                for k in 1..10 {
                    let f = k as f32 / 10.0;
                    let p = add(
                        head,
                        [
                            (eye[0] - head[0]) * f,
                            (eye[1] - head[1]) * f,
                            (eye[2] - head[2]) * f,
                        ],
                    );
                    assert!(p[1] > ground_height(p[0], p[2]) - 0.3, "{player:?} {yaw}");
                }
            }
        }
    }

    #[test]
    fn a_steady_joystick_ignores_a_trembling_hand_and_walks_straight() {
        let walk = |stick: koru_core::Stick, push: &dyn Fn(usize) -> (f32, f32)| {
            let mut game = Game::new(9);
            game.settings.stick = stick;
            let mut d = Director::new();
            d.show(&game, Vec::new(), 0.0);
            let mut now = 0.0;
            for _ in 0..30 {
                now += 0.1;
                d.step(now, 0.1, 0.6);
            }
            let start = d.avatar.at;
            let mut xs = Vec::new();
            for i in 0..120 {
                let (x, y) = push(i);
                d.drive(x, y);
                now += 1.0 / 60.0;
                d.step(now, 1.0 / 60.0, 0.6);
                xs.push(d.velocity[0]);
            }
            (sub(d.avatar.at, start), xs)
        };
        // A small shake around the middle: free, the character wanders; steady, it stays.
        let shake = |i: usize| {
            if i.is_multiple_of(2) {
                (0.22, 0.1)
            } else {
                (-0.1, -0.22)
            }
        };
        let (moved, _) = walk(koru_core::Stick::Free, &shake);
        assert!(moved[0].hypot(moved[2]) > 0.05, "{moved:?}");
        let (moved, _) = walk(koru_core::Stick::Steady, &shake);
        assert!(moved[0].hypot(moved[2]) < 0.01, "{moved:?}");
        // Pushed up, trembling sideways: steady sways less; on eight directions, straight.
        let wobble = |i: usize| (if (i / 4).is_multiple_of(2) { 0.3 } else { -0.3 }, 0.9);
        let sway = |xs: &[f32]| xs[30..].iter().fold(0f32, |m, x| m.max(x.abs()));
        let (_, free) = walk(koru_core::Stick::Free, &wobble);
        let (_, steady) = walk(koru_core::Stick::Steady, &wobble);
        let (ahead, eight) = walk(koru_core::Stick::Eight, &wobble);
        assert!(
            sway(&steady) < sway(&free) * 0.7,
            "{} {}",
            sway(&steady),
            sway(&free)
        );
        assert!(sway(&eight) < 0.01, "{}", sway(&eight));
        assert!(ahead[2] > 2.0, "{ahead:?}");
    }

    #[test]
    fn the_joystick_walks_every_frame_gathering_speed_and_stops_softly() {
        let mut game = Game::new(9);
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..30 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let start = d.avatar.at;
        // Pushed halfway up: it sets off at once, then walks evenly at 60 frames a second.
        d.drive(0.0, 0.5);
        let mut steps = Vec::new();
        for i in 0..120 {
            let before = d.avatar.at;
            now += 1.0 / 60.0;
            d.step(now, 1.0 / 60.0, 0.6);
            steps.push(sub(d.avatar.at, before)[2]);
            // The game follows four times a second.
            if i % 15 == 14 {
                let walk = d.steer(0.0, 0.5).expect("a step");
                game.apply(walk).expect("the game follows");
                d.show(&game, Vec::new(), now);
            }
        }
        assert!(steps[0] > 0.0, "it sets off at once");
        assert!(steps[0] < steps[30], "gathering speed");
        let even = &steps[60..];
        let (lo, hi) = even
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), s| (a.min(*s), b.max(*s)));
        assert!(hi - lo < 0.01, "evenly: {lo} to {hi}");
        // About 2.7 m/s half pushed.
        assert!((hi * 60.0 - 2.7).abs() < 0.3, "{}", hi * 60.0);
        assert!(d.avatar.at[2] - start[2] > 3.5);
        // Let go: it slows down over a few frames, and the game learns where it stops.
        d.drive(0.0, 0.0);
        let stop = d.settle().expect("where it stops");
        let before = d.avatar.at;
        now += 1.0 / 60.0;
        d.step(now, 1.0 / 60.0, 0.6);
        let first = sub(d.avatar.at, before)[2];
        assert!(first > 0.0 && first < hi, "{first}");
        game.apply(stop).expect("the game stops there");
        d.show(&game, Vec::new(), now);
        for _ in 0..90 {
            now += 1.0 / 60.0;
            d.step(now, 1.0 / 60.0, 0.6);
        }
        let off = sub(d.avatar.at, open_stage(&game).player);
        assert!(off[0].hypot(off[2]) < 0.15, "{off:?}");
        // Never far ahead of the game, even when it refuses the steps.
        d.drive(1.0, 0.0);
        for _ in 0..300 {
            now += 1.0 / 60.0;
            d.step(now, 1.0 / 60.0, 0.6);
        }
        let off = sub(d.avatar.at, open_stage(&game).player);
        assert!(off[0].hypot(off[2]) <= DRIFT + 0.01);
    }

    #[test]
    fn crossed_swords_over_kai_when_talking_to_him_is_a_battle() {
        let mut game = Game::new(3);
        game.story.chapter = 1;
        game.position = koru_core::story::rival_at(1, 0);
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        d.step(0.1, 0.1, 0.6);
        let keys: Vec<String> = d.draws().into_iter().map(|x| x.key).collect();
        assert!(keys.iter().any(|k| k == "duel"), "{keys:?}");
        assert!(model("duel").is_some());
        // Tama's chapter: the bubble over Tama, nothing over Maël (gone ahead).
        game.story.chapter = 2;
        game.position = koru_core::story::speaker_at(koru_core::story::Speaker::Tama);
        d.show(&game, Vec::new(), 0.2);
        d.step(0.3, 0.1, 0.6);
        let keys: Vec<String> = d.draws().into_iter().map(|x| x.key).collect();
        // Swords only over the villagers who wait for a duel, none over Maël.
        let villagers = d.cues.values().filter(|c| **c == "duel").count();
        assert!(keys.iter().any(|k| k == "talk"));
        assert_eq!(keys.iter().filter(|k| *k == "duel").count(), villagers);
    }

    #[test]
    fn a_gift_over_who_asks_a_favour_and_swords_over_who_waits_for_a_duel() {
        use koru_core::story::{gives_favor, is_duelist, residents, villages};
        let mut game = Game::new(3);
        let port = villages()
            .find(|s| s.kind == koru_core::story::SettlementKind::Town)
            .unwrap();
        let people = residents(&port);
        let asker = people.iter().find(|n| gives_favor(n)).copied().unwrap();
        let duelist = people.iter().find(|n| is_duelist(n)).copied().unwrap();
        game.position = port.at;
        let mut d = Director::new();
        let keys = |d: &mut Director, game: &Game, now: f64| {
            d.show(game, Vec::new(), now);
            d.step(now + 0.1, 0.1, 0.6);
            d.draws()
                .into_iter()
                .map(|x| x.key)
                .collect::<Vec<String>>()
        };
        let first = keys(&mut d, &game, 0.0);
        assert!(first.iter().any(|k| k == "gift"), "{first:?}");
        assert!(first.iter().any(|k| k == "duel"), "{first:?}");
        assert_eq!(d.cues.get(&asker.id), Some(&"gift"));
        assert_eq!(d.cues.get(&duelist.id), Some(&"duel"));
        assert!(model("gift").is_some());
        // Helped and beaten: nothing over them any more.
        game.helped.insert(asker.id);
        game.favors_done.insert(
            asker.id,
            (1, game.journal.calmed + koru_core::game::FAVOR_AGAIN),
        );
        game.duels_won.insert(duelist.id);
        keys(&mut d, &game, 0.5);
        assert!(!d.cues.contains_key(&asker.id) && !d.cues.contains_key(&duelist.id));
    }

    #[test]
    fn creatures_swim_in_a_lake_and_its_battles_are_on_the_water() {
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| koru_core::world::deep_water(*p))
            .expect("a lake");
        let mut game = Game::new(3);
        game.position = lake;
        game.apply(koru_core::Command::Dive).unwrap();
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..300 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let draws = d.draws();
        let surface = crate::open::WATER;
        let spot = crate::open::open_stage(&game)
            .battle
            .expect("a battle")
            .wild
            .at;
        // The creatures of the battle at the surface, ripples around them, and the
        // character swimming.
        let creatures: Vec<&Draw> = draws
            .iter()
            .filter(|x| {
                let (dx, dz) = (x.at[0] - spot[0], x.at[2] - spot[2]);
                x.key.starts_with("creature:") && dx * dx + dz * dz < 100.0
            })
            .collect();
        assert!(creatures.len() >= 2, "{:?}", creatures);
        for c in &creatures {
            assert!(
                c.at[1] > surface - 0.6 && c.at[1] < surface + 0.4,
                "{} {:?}",
                c.key,
                c.at
            );
        }
        assert!(draws.iter().any(|x| x.key == "ripple"));
        assert!(model("ripple").is_some());
        // The camera above the water.
        assert!(d.camera.0[1] > surface + 0.8, "{:?}", d.camera.0);
    }

    #[test]
    fn a_touch_on_the_little_map_walks_the_character_there() {
        let mut game = Game::new(4);
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..20 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        assert_eq!(d.guide(), None);
        let start = d.avatar.at;
        // 12 m to the north-east.
        d.head_for(8.0, 9.0);
        let goal = d.goal().unwrap();
        assert!((goal[0] - 8.0).abs() < 0.01 && (goal[1] - 9.0).abs() < 0.01);
        assert!(d.draws().iter().filter(|x| x.key == "sparkle").count() >= 5);
        let mut arrived = false;
        for i in 0..400 {
            now += 0.05;
            if i % 5 == 0 {
                match d.guide() {
                    Some([0.0, 0.0]) => {
                        arrived = true;
                        d.drive(0.0, 0.0);
                        break;
                    }
                    Some([x, y]) => {
                        d.drive(x, y);
                        if let Some(c) = d.steer(x, y)
                            && let Ok(events) = game.apply(c)
                        {
                            d.show(&game, crate::stage::effects(&events), now);
                        }
                        if game.battle.is_some() {
                            break;
                        }
                    }
                    None => break,
                }
            }
            d.step(now, 0.05, 0.6);
        }
        assert!(game.battle.is_none(), "no creature on the way");
        assert!(arrived);
        let moved = sub(d.avatar.at, start);
        assert!(
            (moved[0] - 8.0).abs() < 1.5 && (moved[2] - 9.0).abs() < 1.5,
            "{moved:?}"
        );
        assert_eq!(d.goal(), None);
        // The joystick or a battle forgets it.
        d.head_for(5.0, 0.0);
        d.stop_heading();
        assert_eq!(d.guide(), None);
    }

    #[test]
    fn an_evolution_shines_turns_and_bursts_into_the_new_form() {
        let mut game = Game::new(4);
        game.team[0].gain_xp(200);
        game.team[0].bond = 60;
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..30 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let old = d.team[0].key.clone();
        let before = d.team[0].at;
        let eye = d.camera.0;
        let events = game.apply(koru_core::Command::Evolve { slot: 0 }).unwrap();
        d.show(&game, crate::stage::effects(&events), now);
        let new = format!("creature:{}:1", game.team[0].species.key());
        assert_eq!(d.team[0].key, new);
        // It stays where it was.
        assert_eq!(d.team[0].at, before);
        let (mut olds, mut news, mut ring, mut burst) = (0, 0, false, false);
        let mut flash_key = String::new();
        let mut closer = eye;
        for i in 0..36 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
            assert!(d.busy());
            let draws = d.draws();
            let lead = draws
                .iter()
                .find(|x| x.key == old || x.key == new)
                .expect("the creature");
            if i < 20 {
                if lead.key == old {
                    olds += 1;
                } else {
                    news += 1;
                }
                ring |= draws.iter().filter(|x| x.key == "sparkle:still").count() >= 6;
            }
            if i == 26 {
                flash_key = lead.key.clone();
            }
            if i == 18 {
                closer = d.camera.0;
            }
            burst |= draws.iter().any(|x| x.key == "star:burst");
        }
        // The two forms take turns, light turns round it, then bursts with the new one.
        assert!(olds > 3 && news > 2, "{olds} {news}");
        assert!(ring && burst);
        assert_eq!(flash_key, new);
        // The camera came closer meanwhile.
        assert!(dot(sub(closer, eye), sub(closer, eye)) > 0.01);
        assert!(model("sparkle:still").is_some());
        for _ in 0..30 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        assert!(!d.draws().iter().any(|x| x.key == old));
    }

    #[test]
    fn a_battle_opens_with_a_mark_a_sweep_of_the_camera_and_a_clash() {
        let mut game = Game::new(5);
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..20 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let id = game.wilds[0].id;
        game.position = game.wilds[0].at;
        let events = game.apply(koru_core::Command::Approach { id }).unwrap();
        d.show(&game, crate::stage::effects(&events), now);
        let mut heights = Vec::new();
        let (mut mark, mut clash) = (false, false);
        for i in 0..50 {
            now += 0.05;
            d.step(now, 0.05, 0.6);
            let draws = d.draws();
            let foe = d.foe.as_ref().unwrap().at;
            if i < 20 {
                mark |= draws
                    .iter()
                    .any(|x| x.key == "alert" && x.at[1] > foe[1] + 1.2 && x.scale > 0.5);
                clash |= draws.iter().any(|x| x.key == "star:burst");
            } else if i >= 38 {
                assert!(!draws.iter().any(|x| x.key == "alert"), "the mark goes");
            }
            heights.push(d.camera.0[1]);
        }
        assert!(mark && clash);
        assert!(model("alert").is_some());
        // The camera comes down from high to its place behind the team.
        let top = heights[..10].iter().cloned().fold(f32::MIN, f32::max);
        assert!(top > heights[49] + 0.8, "{heights:?}");
    }

    #[test]
    fn nothing_ever_hides_the_wild_creature_of_a_battle() {
        let mut game = Game::new(5);
        let id = game.wilds[0].id;
        game.position = game.wilds[0].at;
        game.apply(koru_core::Command::Approach { id }).unwrap();
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..60 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        // Another creature wanders right between the camera and the wild one.
        let (eye, foe) = (d.camera.0, d.foe.as_ref().unwrap().at);
        let mid = [(eye[0] + foe[0]) / 2.0, (eye[2] + foe[2]) / 2.0];
        let mut other = game.wilds[1].clone();
        other.id = 999_999;
        other.at = [
            (mid[0] * 10.0).round() as i32,
            (mid[1] * 10.0).round() as i32,
        ];
        game.wilds.push(other.clone());
        d.show(&game, Vec::new(), now);
        now += 0.1;
        d.step(now, 0.1, 0.6);
        let draws = d.draws();
        let wanderer = d.wilds.get(&other.id).expect("drawn somewhere").at;
        assert!(
            in_the_way(d.camera.0, foe, wanderer),
            "{:?} {:?} {:?}",
            d.camera.0,
            foe,
            wanderer
        );
        assert!(
            !draws.iter().any(|x| x.at == wanderer),
            "it is not drawn in the way"
        );
        // The trees open around the line of sight to it, and the grass is short there.
        let focus = d.focus().expect("a focus in battle");
        assert!((focus[0] - foe[0]).abs() < 0.01 && focus[1] > foe[1]);
        let grass = d.grass().expect("grass around the battle");
        let between = [
            eye[0] + (foe[0] - eye[0]) * 0.6,
            eye[2] + (foe[2] - eye[2]) * 0.6,
        ];
        let tallest = grass
            .positions
            .iter()
            .filter(|p| (p[0] - between[0]).hypot(p[2] - between[1]) < 0.5)
            .map(|p| p[1] - crate::open::ground_height(p[0], p[2]))
            .fold(0.0f32, f32::max);
        assert!(tallest < 0.45, "{tallest}");
    }

    #[test]
    fn the_whole_team_fights_in_an_arc_and_the_aimed_one_is_hit() {
        let mut game = Game::new(5);
        for sp in [
            koru_core::SpeciesId::NERION,
            koru_core::SpeciesId::CENDRIL,
            koru_core::SpeciesId::PLUMAL,
        ] {
            game.team.push(koru_core::Creature::new(sp, 6));
        }
        let id = game.wilds[0].id;
        game.position = game.wilds[0].at;
        game.apply(koru_core::Command::Approach { id }).unwrap();
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..60 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let wild = d.foe.as_ref().unwrap().at;
        let r = |p: V3| ((p[0] - wild[0]).powi(2) + (p[2] - wild[2]).powi(2)).sqrt();
        // Everyone around the wild creature, the helpers a little nearer than the one in
        // front (out of the camera's way), apart.
        let lead = r(d.team[0].at);
        for (i, a) in d.team.iter().enumerate().skip(1) {
            assert!(
                (r(a.at) - lead * 0.78).abs() < 0.3,
                "{i}: {} vs {lead}",
                r(a.at)
            );
        }
        for (i, a) in d.team.iter().enumerate() {
            for b in &d.team[i + 1..] {
                let g = sub(a.at, b.at);
                assert!(g[0].hypot(g[2]) > 0.8, "{i} too close");
            }
        }
        // A fight: every creature lunges in turn; the aimed one is shaken.
        let events = game.apply(koru_core::Command::Fight { slot: 0 }).unwrap();
        let effects = crate::stage::effects(&events);
        let lunges: Vec<u8> = effects
            .iter()
            .filter(|e| e.target == Target::Ally && e.anim == Some(Anim::Lunge as u32))
            .map(|e| e.slot)
            .collect();
        assert_eq!(lunges, vec![0, 1, 2, 3], "{effects:?}");
        let aimed = events.iter().find_map(|e| match e {
            koru_core::Event::Moved {
                side: koru_core::Side::Wild,
                slot,
                ..
            } => Some(*slot),
            _ => None,
        });
        d.show(&game, effects, now);
        for _ in 0..60 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
            if let Some(slot) = aimed
                && d.team[usize::from(slot)]
                    .effect
                    .is_some_and(|(a, _)| a == Anim::Shake)
            {
                return;
            }
        }
        assert!(aimed.is_none(), "the aimed creature was not shaken");
    }

    #[test]
    fn the_mounts_to_find_wait_in_the_world_glittering() {
        let mut game = Game::new(9);
        let bike = koru_core::story::parked(koru_core::data::Mount::Bike).unwrap();
        game.position = [bike[0] - 200, bike[1]];
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        d.step(0.5, 0.1, 0.6);
        let draws = d.draws();
        let parked = draws
            .iter()
            .find(|x| x.key == "mount:bike")
            .expect("the bike");
        assert!((parked.at[0] - bike[0] as f32 / 10.0).abs() < 0.01);
        assert!(
            draws
                .iter()
                .any(|x| x.key == "sparkle" && x.at[1] > parked.at[1] + 0.9)
        );
        // Found: it is the player's, no longer waiting there.
        game.position = bike;
        game.apply(koru_core::Command::Ride {
            mount: koru_core::data::Mount::Bike,
        })
        .unwrap();
        d.show(&game, Vec::new(), 1.0);
        d.step(1.1, 0.1, 0.6);
        let draws = d.draws();
        assert_eq!(
            draws.iter().filter(|x| x.key == "mount:bike").count(),
            1,
            "ridden only"
        );
    }

    #[test]
    fn riding_hides_the_team_in_sparkles_and_goes_faster() {
        use koru_core::data::Mount;
        let walked = |mount: Option<Mount>| {
            let mut game = Game::new(9);
            game.mounts = Mount::ALL.to_vec();
            let mut d = Director::new();
            d.show(&game, Vec::new(), 0.0);
            let mut now = 0.0;
            for _ in 0..20 {
                now += 0.1;
                d.step(now, 0.1, 0.6);
            }
            if let Some(m) = mount {
                game.apply(koru_core::Command::Ride { mount: m }).unwrap();
                d.show(&game, Vec::new(), now);
                now += 0.3;
                d.step(now, 0.1, 0.6);
                let draws = d.draws();
                let key = format!("mount:{}", m.key());
                assert!(draws.iter().any(|x| x.key == key), "{key}");
                assert!(model(&key).is_some(), "{key}");
                // The team vanishes in a puff of sparkles, at that very moment.
                assert!(
                    !draws
                        .iter()
                        .any(|x| x.key.starts_with("creature:") && x.far)
                );
                assert!(draws.iter().filter(|x| x.key == "sparkle").count() >= 6);
                let team: Vec<_> = game.team.iter().map(|c| c.species.key()).collect();
                assert!(
                    !draws.iter().any(|x| team
                        .iter()
                        .any(|k| x.key.starts_with(&format!("creature:{k}:")))
                        && {
                            let v = sub(x.at, d.avatar.at);
                            v[0] * v[0] + v[2] * v[2] < 9.0
                        }),
                    "the team is gone"
                );
                // The rider sits up on the mount, in the riding pose.
                let rider = draws.iter().find(|x| x.key.starts_with("person:")).unwrap();
                assert!(rider.key.contains(":ride"), "{}", rider.key);
                assert!(rider.at[1] > d.avatar.at[1] + 0.3, "{:?}", rider.at);
            }
            // The joystick pushed for two seconds: how far the character got.
            let start = d.avatar.at;
            d.drive(0.0, 1.0);
            for i in 0..40 {
                now += 0.05;
                d.step(now, 0.05, 0.6);
                // The engine tells the game where the character goes, four times a second.
                if i % 5 == 4
                    && let Some(c) = d.steer(0.0, 1.0)
                {
                    game.apply(c).unwrap();
                    d.show(&game, Vec::new(), now);
                }
            }
            let moved = sub(d.avatar.at, start);
            (moved[0] * moved[0] + moved[2] * moved[2]).sqrt()
        };
        let on_foot = walked(None);
        for m in Mount::ALL {
            let ridden = walked(Some(m));
            assert!(ridden > on_foot * 1.5, "{m:?}: {ridden} vs {on_foot}");
        }
    }

    #[test]
    fn fishing_splashes_by_the_stream() {
        // On the bank of the stream: the water splashes by the companion.
        let mut game = Game::new(9);
        game.position = [400, 600];
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..10 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let events = game.apply(Command::Fish).unwrap();
        d.show(&game, crate::stage::effects(&events), now);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..12 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
            seen.extend(d.draws().into_iter().map(|x| x.key));
        }
        assert!(seen.contains("drop:burst"), "{seen:?}");
    }

    #[test]
    fn directs_a_walk_a_battle_and_its_attacks() {
        let mut game = Game::new(9);
        let mut d = Director::new();
        d.show(&game, Vec::new(), 0.0);
        let mut now = 0.0;
        for _ in 0..30 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        let draws = d.draws();
        assert!(draws.iter().take(3).all(|x| x.far));
        assert!(draws.iter().any(|x| x.key == "creature:koruval:0"));
        assert!(draws.iter().any(|x| x.key.starts_with("person:")));
        assert!(draws.iter().any(|x| x.key.starts_with("life:")));
        // The Great Koru by the camp, curled up at the start.
        assert!(
            draws.iter().any(|x| x.key == "great_koru:0"),
            "{:?}",
            draws.iter().map(|x| &x.key).collect::<Vec<_>>()
        );
        for x in &draws {
            assert!(model(&x.key).is_some(), "{}", x.key);
        }
        // The land comes in chunks around the camera, and goes when far behind.
        let first = d.chunk_work(4);
        assert_eq!(first.load.len(), 4);
        let mut all = first.load.clone();
        loop {
            let w = d.chunk_work(16);
            if w.load.is_empty() {
                break;
            }
            all.extend(w.load);
        }
        assert!(all.len() > 20, "{}", all.len());
        assert!(all.contains(&crate::chunk::chunk_of(d.avatar.at[0], d.avatar.at[2])));
        // The joystick: pushed up, a step ahead (towards +Z); barely pushed, nothing.
        match d.steer(0.0, 1.0) {
            Some(Command::Walk { z, .. }) => assert!(z > decimetres(0.0, d.avatar.at[2])[1]),
            other => panic!("{other:?}"),
        }
        assert!(d.steer(0.05, 0.05).is_none());
        assert!(d.grass().is_some());
        assert!(d.grass().is_none());
        // A tap low on the screen walks a little ahead.
        let tap = d
            .tap(195.0, 560.0, 390.0, 640.0)
            .expect("a tap on the ground");
        assert!(matches!(tap[0], Command::Walk { .. }));
        // A battle: the attack flies from the ally to the wild creature.
        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        while game.battle.is_none() {
            game.apply(Command::Explore).unwrap();
        }
        let events = game.apply(Command::Fight { slot: 1 }).unwrap();
        d.show(&game, crate::stage::effects(&events), now);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..30 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
            seen.extend(d.draws().into_iter().map(|x| x.key));
        }
        assert!(seen.contains("leaf"), "{seen:?}");
        assert!(seen.contains("leaf:burst"), "{seen:?}");
        assert!(d.tap(195.0, 560.0, 390.0, 640.0).is_none());
        assert_eq!(style("land", false).detail, 1.0);
        // Light scenery: no thick grass, a shorter view, the sky inside it.
        let mut light = game.clone();
        light.settings.detail = koru_core::Detail::Light;
        d.show(&light, Vec::new(), now);
        for _ in 0..40 {
            now += 0.1;
            d.step(now, 0.1, 0.6);
        }
        assert!(d.grass().is_some_and(|g| g.positions.is_empty()));
        assert!(d.far() < 80.0);
        assert!(
            d.draws()
                .iter()
                .filter(|x| x.far)
                .all(|x| x.scale < d.far())
        );
        assert_eq!(style("dome", false), Style::FAR);
    }
}
