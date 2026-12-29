//! A game in progress. The engine sends [`Command`]s (one per tap), receives
//! [`Event`]s to animate, and asks [`Game::actions`] which buttons to show: all the rules
//! live here, the engine only draws.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::creature::Creature;
use crate::data::{
    Effect, ItemId, MoveId, MoveKind, PLACES, PlaceId, SpeciesId, Zone, effectiveness_both,
    move_def, place,
};
use crate::lands::{Land, Progress, Step, land_at};
use crate::quest::{Goal, QuestId, Quests};
use crate::rng::Rng;
use crate::settings::Settings;
use crate::tidings::{Kind, Tiding, Tidings};
use crate::world::{self, Loot, Point, Wild};

/// At most seven creatures travel together; the others wait at the refuge.
pub const TEAM_SIZE: usize = 7;

/// Trust needed for a wild creature to join.
pub const TRUST_NEEDED: u8 = 100;

/// A thing in the bag (see [`Game::bag`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BagEntry {
    pub pocket: crate::data::Pocket,
    pub item: ItemId,
    pub count: u16,
    /// What can be done with it now.
    pub actions: Vec<Command>,
}

/// A place where the team can rest (see [`Game::shelter`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestSpot {
    Camp(PlaceId),
    Settlement(crate::story::Settlement),
}

impl RestSpot {
    pub fn at(&self) -> Point {
        match self {
            RestSpot::Camp(p) => world::region(*p).center,
            RestSpot::Settlement(s) => s.at,
        }
    }
}

/// What comes out of the water when fishing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Catch {
    /// A thing caught on the line (a berry, a tea), put in the bag.
    Item { item: ItemId },
    /// An old purse full of coins.
    Coins { coins: u32 },
    /// A creature of the water bites: a battle starts.
    Bite,
}

/// The showers: from `RAIN_FROM` to `RAIN_TO` of every `RAIN_EVERY` decimetres walked.
pub const RAIN_EVERY: u32 = 15_000;
pub const RAIN_FROM: u32 = 11_000;
pub const RAIN_TO: u32 = 14_000;
/// After the shower, a rainbow for 80 m: the rare creatures show themselves more.
pub const RAINBOW_TO: u32 = 14_800;

/// How far to walk (decimetres) before fishing again: the fish of a spot are shy.
pub const FISH_AGAIN: i32 = 300;

/// The garden of the camp, a few steps north-east of the fire, by the Great Koru: a berry planted there ripens
/// while the player walks, and gives three.
pub const GARDEN: Point = [50, 45];
/// How near the garden (decimetres) the player can plant and pick: the whole camp
/// clearing, not further.
pub const GARDEN_REACH: i32 = 80;
/// How many berries the garden holds at once.
pub const GARDEN_PLOTS: usize = 3;
/// How far to walk (decimetres) before a berry planted in the garden is ripe: 200 m.
pub const GROW: u32 = 2_000;
/// How many berries a ripe plant gives.
pub const HARVEST: u16 = 3;
/// How far a legendary creature lives from the camp (decimetres), in the wild lands.
pub const LEGEND_FAR: i32 = 25_000;
/// "Seek" looks for the lands of a species ring after ring, this far apart (decimetres),
/// up to this far.
pub const SEEK_STEP: i32 = 1_000;
pub const SEEK_RANGE: i32 = 40_000;
/// The fire of the camp, where berries steep into teas.
pub const FIRE: Point = [18, 24];
/// How near the fire (decimetres) the player can brew a tea.
pub const FIRE_REACH: i32 = 60;
/// Whether `species` lives at `p`: a place of the valley that holds it, or a land of its
/// great lands beyond (a legendary one only where they come out, never in a village).
fn lives_at(game: &Game, species: SpeciesId, p: Point) -> bool {
    let h = habitat(species);
    if world::in_valley(p) {
        h.places.contains(&world::region_at(p))
    } else {
        let land = land_at(p);
        h.lands.contains(&land)
            && crate::story::settlement_at(p).is_none()
            && (h.rarity != crate::data::Rarity::Legendary || game.legends_at(p))
    }
}

/// Where to fish when a quest asks for it: the bank of the stream by the river, the
/// bank of the pond of the lake.
pub const FISHING_SPOTS: [Point; 2] = [[400, 600], [-150, 970]];
/// The berries that can be planted.
pub const SEEDS: [ItemId; 3] = [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry];

/// A berry planted in the garden, and how far the player had walked then.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plot {
    pub item: ItemId,
    pub planted: u32,
}

impl Plot {
    /// How far it has grown, from 0 to 100 (ripe).
    pub fn growth(&self, walked: u32) -> u32 {
        (walked.saturating_sub(self.planted) * 100 / GROW).min(100)
    }

    pub fn ripe(&self, walked: u32) -> bool {
        self.growth(walked) >= 100
    }
}

/// One tap of the player.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    /// Walk to a point of the open world (decimetres), with a tap on the ground.
    Walk {
        x: i32,
        z: i32,
    },
    /// Walk to a wild creature seen in the world, and meet it.
    Approach {
        id: u32,
    },
    /// Walk to something lying on the ground, and pick it up.
    PickUp {
        id: u32,
    },
    /// Walk to a neighbouring place.
    Go {
        to: PlaceId,
    },
    /// Walk one stretch towards the next person of the story (or the place a chapter asks
    /// to see), without steering: for playing with one hand.
    Follow,
    /// Walk to a village with something left to do, or to an arena not won yet (its
    /// number): the quests of the villages in one tap.
    Head {
        to: u32,
    },
    /// Walk to someone whose favour is ready (the bag holds what they asked for), and stop
    /// in front of them: then "Give" is one tap away.
    Bring {
        id: u32,
    },
    /// In a village: walk to the person whose favour or duel is still to do, when they
    /// stand out of reach (see [`Game::to_meet`]); then "Talk" is one tap away.
    Meet {
        id: u32,
    },
    /// Walk to the next step of the investigation of a great land (its warden, a trace,
    /// its guardian), however far: the ten lands are one tap away.
    Land {
        to: Land,
    },
    /// Walk to where something happens in a great land, to see.
    News {
        land: Land,
    },
    /// Observe a trace of an investigation, right here.
    Observe {
        land: Land,
        trace: u8,
    },
    /// Face the guardian of a land, at its heart, to calm it.
    Calm {
        land: Land,
    },
    /// Look around: a creature to meet, or something to find.
    Explore,
    /// At the camp: the whole team is restored.
    Rest,
    /// The team worn out, far from a place to rest: walk to the nearest one (a camp, a
    /// village or town, an arena) and rest there, in one tap.
    Shelter,
    /// Pet a creature of the team (once per exploration): the bond grows.
    Pet {
        slot: usize,
    },
    /// Evolve a creature that is ready.
    Evolve {
        slot: usize,
    },
    /// Give an item to a creature of the team (a tea).
    UseItem {
        item: ItemId,
        slot: usize,
    },
    /// Battle: use the move in this slot.
    Fight {
        slot: usize,
    },
    /// Battle: reach out to the wild creature, with a berry or empty-handed.
    Befriend {
        item: Option<ItemId>,
    },
    /// Battle: send another creature of the team.
    Switch {
        slot: usize,
    },
    /// Battle: walk away. Always works, never costs anything.
    Leave,
    /// Right after walking away from a battle (by mistake): back to it, just as it was
    /// (the trust won, the wild creature resting).
    BackToBattle,
    /// In the deep water of a lake: dive, and meet what lives there.
    Dive,
    /// By the water: cast a line, and see what bites (a berry, a tea, a few coins, or a
    /// creature of the water).
    Fish,
    /// Plant a berry in the garden of the camp: it ripens while the player walks.
    Plant {
        item: ItemId,
    },
    /// Pick the ripe berries of the garden.
    Harvest,
    /// Walk back to the garden of the camp, where berries are ripe: one tap from anywhere.
    ToGarden,
    /// Walk to where the quest of the moment is done (the water, the garden, the fire):
    /// one tap, see [`Game::quest_spot`].
    ToQuest,
    /// By the fire of the camp, steep berries into a tea: two berries for a tea, one of
    /// each kind for a great tea.
    Brew {
        item: ItemId,
    },
    /// From the bestiary: walk to the nearest spot where a species lives (see
    /// [`habitat`]), one tap instead of a long search.
    Seek {
        species: SpeciesId,
    },
    /// Get on a horse, a bike, a motorbike or a quad to go faster (or change to another
    /// one): the team waits out of sight until the player gets off.
    Ride {
        mount: crate::data::Mount,
    },
    /// Get off: the team comes back.
    GetOff,
    /// The prologue: put a hand on the ancient symbol.
    TouchSign,
    /// The story asks a question: weigh this answer (0 to 2). What it would mean is told,
    /// then [`Command::Decide`] or [`Command::Reconsider`]: no choice by accident.
    Choose {
        option: u8,
    },
    /// The answer weighed is the right one.
    Decide,
    /// Back to the answers; or, with none weighed, later (the question can be asked again).
    Reconsider,
    /// Talk with someone of the world (a person of the story or someone who lives there).
    Talk {
        id: u32,
    },
    /// In a battle: the whole team plays together (every creature that is not tired
    /// attacks; the wild one aims at one of them), or only the creature in front.
    Together {
        on: bool,
    },
    /// Put a creature of the team first.
    Lead {
        slot: usize,
    },
    /// Move a creature of the team from one place in the order to another, at any time.
    /// In a battle, a new creature in front is a switch: the wild creature plays its turn.
    Reorder {
        from: usize,
        to: usize,
    },
    /// Near a merchant: buy one of what they sell.
    Buy {
        id: u32,
        item: ItemId,
    },
    /// Leave the shop opened by talking to a merchant: the usual buttons come back.
    CloseShop,
    /// The places to walk to, behind one button (`open`), or back to the usual buttons:
    /// fewer buttons to look through, above all while scanning.
    Travel {
        open: bool,
    },
    /// In a battle, the creatures to send in, behind one button (`open`), or back to the
    /// battle's buttons: fewer buttons to look through.
    SwitchMenu {
        open: bool,
    },
    /// The creatures to meet and the things to pick up around, one by one, behind one
    /// button (`open`), or back to the usual buttons ("Explore" is there for the nearest).
    Around {
        open: bool,
    },
    /// Battle: the strongest move, turn after turn, until the wild creature rests, the
    /// battle is over or a creature of the team is tired (then the player chooses again).
    /// One tap for a whole battle.
    FightOn,
    /// Battle, once the wild creature rests: reach out, empty-handed, again and again
    /// until it trusts the player (it no longer acts, so nothing can go wrong). No berry is
    /// spent.
    BefriendOn,
    /// Near a merchant: sell one of something of the bag, or all of it at once (one tap
    /// instead of one for each).
    Sell {
        id: u32,
        item: ItemId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        all: bool,
    },
    /// In the shop, right after buying something (by mistake): give it back, for all the
    /// coins.
    Refund {
        id: u32,
    },
    /// Near the merchant who just bought something: undo that sale, for the same coins
    /// (a "Sell all" tapped by mistake costs nothing).
    BuyBack {
        id: u32,
    },
    /// Right after a tea or a seed given outside battles: the thing back in the bag, the
    /// creature as it was (the seed of the bar tapped by a hand that slipped is not lost).
    UndoItem {
        slot: usize,
    },
    /// Right after an evolution: the creature as it was before (an evolution tapped by
    /// mistake, or by a hand that slipped, is not for ever).
    Unevolve {
        slot: usize,
    },
    /// Outside battles: a creature of the team is put away (it stays in the team and
    /// comes out to fight, but no longer follows through the world), or comes out again.
    Stow {
        slot: usize,
        stowed: bool,
    },
    /// Outside battles: a creature of the team goes to rest at the refuge.
    ToRefuge {
        slot: usize,
    },
    /// Outside battles: a creature of the refuge joins the team.
    FromRefuge {
        index: usize,
    },
    Settings {
        settings: Settings,
    },
    /// While scanning: the scanning settings behind one button (`open`), or back to the
    /// usual buttons. A switch alone can then make it slower or faster, or stop it.
    ScanMenu {
        open: bool,
    },
    /// While scanning: how long each button stays lit (one of `SCAN_SPEEDS`), or step by
    /// step (`SCAN_STEP`). `slower` only says how it is shown.
    ScanSpeed {
        ms: u16,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        slower: bool,
    },
    /// While scanning: back to tapping the buttons themselves.
    ScanStop,
    /// While scanning: every setting, one button each (`key` none), or the values of one
    /// of them. A switch alone reaches them all, without the settings screen.
    ScanSettings {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<crate::settings::SettingKey>,
    },
    /// While scanning: the voice names each button as it lights up (and reads what
    /// happens), or no longer. A switch alone reaches it, without the settings screen.
    ScanVoice {
        on: bool,
    },
}

/// Which side of a battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Ally,
    Wild,
    /// One of the creatures of someone of the story (Maël, the Curator), not a wild one.
    Foe(crate::story::Speaker),
    /// A creature torn by the Weave, to calm.
    Boss,
    /// One of the creatures of someone who challenged the player to a duel.
    Duel,
}

fn one() -> u16 {
    1
}

/// Something that happened, for the engine to animate and the player to read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Arrived {
        place: PlaceId,
        first_time: bool,
    },
    Found {
        item: ItemId,
        count: u16,
    },
    Encounter {
        species: SpeciesId,
        level: u16,
    },
    /// A bike, a motorbike or a quad found: it is the player's now.
    FoundMount {
        mount: crate::data::Mount,
    },
    /// The player walked (or rode) into a wild creature: it wants to play.
    Bumped {
        species: SpeciesId,
    },
    Moved {
        side: Side,
        species: SpeciesId,
        stage: u8,
        mv: MoveId,
        damage: u16,
        effect: Effect,
        guarded: bool,
        /// The creature of the team that attacks (`side` is the ally) or that is aimed at
        /// (`side` is the wild creature or the rival's).
        #[serde(default)]
        slot: u8,
        /// Who is hit.
        target: SpeciesId,
        #[serde(default)]
        target_stage: u8,
        /// One of the others of the team lending a hand to the creature in front.
        #[serde(default)]
        helper: bool,
    },
    Healed {
        side: Side,
        species: SpeciesId,
        stage: u8,
        amount: u16,
    },
    Guarding {
        side: Side,
        species: SpeciesId,
        stage: u8,
    },
    Tired {
        side: Side,
        species: SpeciesId,
        stage: u8,
    },
    Trust {
        gain: u8,
        value: u8,
        favorite: bool,
    },
    Befriended {
        species: SpeciesId,
        to_refuge: bool,
    },
    Calmed {
        xp: u32,
    },
    LevelUp {
        species: SpeciesId,
        stage: u8,
        level: u16,
    },
    Learned {
        species: SpeciesId,
        stage: u8,
        mv: MoveId,
    },
    EvolutionReady {
        slot: usize,
        species: SpeciesId,
        stage: u8,
    },
    Evolved {
        species: SpeciesId,
        from: u8,
        to: u8,
        /// Its place in the team.
        #[serde(default)]
        slot: u8,
    },
    /// A tea or a seed given back to the bag, its creature as it was.
    ItemReturned {
        item: ItemId,
    },
    /// An evolution undone: the creature is as it was before.
    EvolutionUndone {
        species: SpeciesId,
        from: u8,
        to: u8,
        slot: u8,
    },
    ItemUsed {
        item: ItemId,
        species: SpeciesId,
        stage: u8,
        healed: u16,
    },
    Gained {
        item: ItemId,
        count: u16,
    },
    Switched {
        species: SpeciesId,
        stage: u8,
    },
    /// The player dives under the surface.
    Dived,
    /// The player fished: what came out of the water (a creature that bites is followed
    /// by its `Encounter`).
    /// A berry is planted in the garden.
    Planted {
        item: ItemId,
    },
    /// A berry of the garden is ripe (said once, wherever the player is).
    Ripe {
        item: ItemId,
    },
    /// The ripe berries of the garden are picked.
    Harvested {
        item: ItemId,
        count: u16,
    },
    /// Berries steeped by the fire of the camp: a tea (or a great tea) in the bag.
    Brewed {
        item: ItemId,
    },
    /// On the way to where a species lives: a place of the valley, or a great land
    /// (neither: the player is there already). `known`: seen before, so it is named.
    Sought {
        species: SpeciesId,
        known: bool,
        place: Option<PlaceId>,
        land: Option<Land>,
    },
    /// The player sets foot in a great land.
    LandEntered {
        land: Land,
        first: bool,
    },
    /// Something happens in a great land.
    Happens {
        tiding: Tiding,
    },
    /// It is over, in the land around the player.
    HappenedEnd {
        kind: Kind,
        land: Land,
    },
    /// The cache of the ancients found: what it holds follows.
    CacheFound {
        land: Land,
    },
    /// A trace observed: what it tells.
    Observed {
        land: Land,
        trace: u8,
    },
    /// The guardian of a land rises.
    GuardianRises {
        land: Land,
    },
    /// The guardian of a land is calm again (how many are, now).
    GuardianCalmed {
        land: Land,
        calmed: u8,
    },
    /// The ground favours the attacks of an element, on both sides.
    Terrain {
        element: crate::data::Element,
    },
    Fished {
        catch: Catch,
    },
    /// The player gets on a mount; the team waits out of sight.
    Mounted {
        mount: crate::data::Mount,
    },
    /// The player gets off; the team comes back.
    GotOff,
    /// The other side sends a creature: someone of the story, of a village or an arena
    /// (`who`); or a creature torn by the Weave rises, then changes form.
    RivalSends {
        species: SpeciesId,
        stage: u8,
        level: u16,
        who: Side,
        /// The first one of the battle.
        first: bool,
    },
    /// Something happens in the story.
    Scene {
        scene: crate::story::Scene,
    },
    /// Someone says something.
    Said {
        id: u32,
        role: crate::story::Role,
        line: crate::story::Line,
    },
    /// A chapter of the story is over; `chapter` is the next one.
    StoryAdvanced {
        chapter: u8,
    },
    /// The team plays together, or only the creature in front again.
    Together {
        on: bool,
    },
    Left,
    AllTired,
    Rested,
    Petted {
        species: SpeciesId,
        stage: u8,
        bond: u8,
    },
    QuestStarted {
        quest: QuestId,
    },
    QuestCompleted {
        quest: QuestId,
    },
    SettingsChanged,
    /// It starts raining (`rain`), or stops: the creatures of the water come out under
    /// the rain.
    Weather {
        rain: bool,
    },
    /// A rainbow, just after the shower: the rare creatures show themselves more.
    Rainbow,
    /// The player walked to a point of the open world (decimetres).
    Walked {
        x: i32,
        z: i32,
    },
    /// A creature changed place in the order of the team (`position` from 0).
    Reordered {
        species: SpeciesId,
        stage: u8,
        position: usize,
    },
    WentToRefuge {
        species: SpeciesId,
        stage: u8,
    },
    /// The champion of an arena beaten: a badge (how many now).
    Badge {
        badges: u32,
    },
    /// Coins earned (a battle won, a quest done).
    Earned {
        coins: u32,
    },
    Bought {
        item: ItemId,
        coins: u32,
    },
    Sold {
        item: ItemId,
        coins: u32,
        /// How many were sold (one, or all of them).
        #[serde(default = "one")]
        count: u16,
    },
    /// Back to the battle just left.
    BackToBattle,
    /// The last purchase undone: the things given back, all the coins back.
    Refunded {
        item: ItemId,
        coins: u32,
        count: u16,
    },
    /// The last sale undone: the things are back in the bag, the coins given back.
    BoughtBack {
        item: ItemId,
        coins: u32,
        count: u16,
    },
    /// A creature of the team was put away, or came out to follow again.
    Stowed {
        species: SpeciesId,
        stage: u8,
        stowed: bool,
    },
    JoinedTeam {
        species: SpeciesId,
        stage: u8,
    },
    /// A quest opened the way to a new zone.
    PathOpened {
        zone: Zone,
    },
}

/// Why a command could not be played. The engine only offers [`Game::actions`], so these
/// mean a bug or an outdated button.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameError {
    NotNow,
    NotNeighbor,
    NoSuchSlot,
    NoItem,
    CannotEvolve,
    Tired,
    AlreadyPetted,
    TeamFull,
    LastCreature,
    Locked,
    NotEnoughCoins,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for GameError {}

/// How many levels higher the opponents are in hard mode, from level 8.
pub const HARD_LEVELS: u16 = 3;

/// How many levels hard mode adds to an opponent of this level: fewer at the start of the
/// adventure, where a creature alone at level 4 would lose again and again.
fn hard_levels(level: u16) -> u16 {
    (level / 2).saturating_sub(1).min(HARD_LEVELS)
}
/// How many levels below Maël's strongest creature the one in front can be for his duel
/// to come first (see [`Game::actions`]).
pub const DUEL_MARGIN: u16 = 3;
/// From this many places to walk to, they wait behind one "Travel" button.
pub const TRAVEL_MENU: usize = 2;
/// At most this many turns for one "to the end" tap.
pub const FIGHT_ON_TURNS: usize = 40;

/// Coins for a favour done to someone of a village.
pub const FAVOR_COINS: u32 = 40;
/// The coins for a favour done far from everything, in a house alone: the way there is
/// long.
pub const FAVOR_COINS_FAR: u32 = 80;
/// After a favour, the same person asks for another once this many more creatures are
/// calmed: a reason to come back to the villages, never a rush.
pub const FAVOR_AGAIN: u32 = 5;

/// Coins for beating the champion of an arena the first time.
pub const CHAMPION_COINS: u32 = 200;

/// Coins for the first win in a duel against someone.
pub const DUEL_COINS: u32 = 60;

/// Coins for a quest done.
pub const QUEST_COINS: u32 = 30;

/// What calming the guardian of a land earns, then what its warden gives.
pub const GUARDIAN_COINS: u32 = 300;
pub const LAND_COINS: u32 = 150;

/// What a cache of the ancients holds, and what a village short of something gives.
pub const CACHE_COINS: u32 = 120;
pub const SHORTAGE_COINS: u32 = 200;

/// Coins for calming a wild creature of this level (twice that for a rival).
pub fn battle_coins(level: u16) -> u32 {
    5 + u32::from(level)
}

/// A battle with a wild creature, which can end with a new friend.
/// The mounts of a new game: the horse.
fn first_mounts() -> Vec<crate::data::Mount> {
    crate::data::Mount::ALL
        .into_iter()
        .filter(|m| m.found_at_start())
        .collect()
}

/// How close one must come to a parked mount to take it, in decimetres.
pub const PARKED_REACH: i32 = 150;

/// `true`, for what is on unless said otherwise.
fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battle {
    pub wild: Creature,
    /// 0 to [`TRUST_NEEDED`].
    pub trust: u8,
    /// The wild creature is tired and resting: it no longer acts, and trusts twice as
    /// fast.
    pub resting: bool,
    pub turn: u32,
    /// The wild creature heals itself at most once per battle: no endless battles.
    #[serde(default)]
    pub healed: bool,
    /// Where the battle takes place in the open world, and which creature of the world
    /// it is (it goes back roaming if the player walks away).
    #[serde(default)]
    pub at: Point,
    #[serde(default)]
    pub wild_id: u32,
    /// The team plays together: every creature that is not tired attacks (the start of
    /// every battle).
    #[serde(default = "yes")]
    pub together: bool,
    /// Against the rival: the creatures he has left to send. His creatures are his
    /// friends: they cannot be befriended.
    #[serde(default)]
    pub rival: Option<Vec<Creature>>,
    /// How many creatures the rival came with.
    #[serde(default)]
    pub rival_total: u8,
    /// A duel with someone of a village (their number), not someone of the story.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duel: Option<u32>,
    /// Who the other side is in a battle of the story: [`Side::Foe`] or [`Side::Boss`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foe: Option<Side>,
    /// The guardian of a great land.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guardian: Option<Land>,
}

impl Battle {
    /// Whose creatures the player faces.
    pub fn side(&self) -> Side {
        match (self.duel, self.foe) {
            (Some(_), _) => Side::Duel,
            (None, Some(side)) => side,
            // A battle of the story saved before it had others than Maël.
            (None, None) if self.rival.is_some() => Side::Foe(crate::story::Speaker::Mael),
            (None, None) => Side::Wild,
        }
    }
}

/// A species in the bestiary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BestiaryEntry {
    pub species: SpeciesId,
    pub seen: bool,
    pub befriended: bool,
    /// How many of them travel with the player or wait at the refuge.
    pub owned: usize,
    /// The highest stage reached by one of them.
    pub best_stage: u8,
}

/// Which species the bestiary lists, so 493 of them are not all to scroll through with
/// one hand: all of them, the friends, those met but not friends yet, those still to
/// find.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shelf {
    #[default]
    All,
    Friends,
    Seen,
    Unknown,
}

impl Shelf {
    pub const ALL: [Shelf; 4] = [Shelf::All, Shelf::Friends, Shelf::Seen, Shelf::Unknown];

    /// Whether the bestiary shows this species on this shelf.
    pub fn keeps(self, e: &BestiaryEntry) -> bool {
        match self {
            Shelf::All => true,
            Shelf::Friends => e.befriended,
            Shelf::Seen => e.seen && !e.befriended,
            Shelf::Unknown => !e.seen,
        }
    }

    /// Its word in the interface (`text::ui`).
    pub fn key(self) -> &'static str {
        match self {
            Shelf::All => "shelf_all",
            Shelf::Friends => "shelf_friends",
            Shelf::Seen => "shelf_seen",
            Shelf::Unknown => "shelf_unknown",
        }
    }
}

/// Where the player is in the scanning settings, past the first page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "page", rename_all = "snake_case")]
pub enum ScanPage {
    /// Every setting, one button each.
    All,
    /// The values of one setting.
    One { key: crate::settings::SettingKey },
    /// Stopping scanning, to be sure: a switch alone cannot start it again.
    Stop,
}

/// What the player has met and done.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub seen: BTreeSet<SpeciesId>,
    pub befriended: BTreeSet<SpeciesId>,
    pub visited: BTreeSet<PlaceId>,
    pub calmed: u32,
    pub explorations: u32,
    /// How many times the player fished, picked the garden, steeped a tea.
    #[serde(default)]
    pub fished: u32,
    #[serde(default)]
    pub harvested: u32,
    #[serde(default)]
    pub brewed: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    rng: Rng,
    pub place: PlaceId,
    pub team: Vec<Creature>,
    pub refuge: Vec<Creature>,
    pub inventory: BTreeMap<ItemId, u16>,
    pub quests: Quests,
    pub journal: Journal,
    pub settings: Settings,
    pub battle: Option<Battle>,
    /// A creature was petted since the last exploration.
    pub petted: bool,
    /// Where the player last fished (to fish again, walk a little further).
    #[serde(default)]
    pub fished_at: Option<Point>,
    /// The berries growing in the garden of the camp.
    #[serde(default)]
    pub garden: Vec<Plot>,
    /// Where the player stands in the open world.
    #[serde(default)]
    pub position: Point,
    /// The wild creatures roaming the world, and what lies on the ground.
    #[serde(default)]
    pub wilds: Vec<Wild>,
    #[serde(default)]
    pub loot: Vec<Loot>,
    #[serde(default)]
    pub next_id: u32,
    /// The story: the chapter reached.
    #[serde(default)]
    pub story: crate::story::Story,
    /// What the player rides now, if anything (the team is then out of sight).
    #[serde(default)]
    pub riding: Option<crate::data::Mount>,
    /// The mount chosen last, offered first.
    #[serde(default)]
    pub mount: crate::data::Mount,
    /// The mounts found so far (the horse from the start).
    #[serde(default = "first_mounts")]
    pub mounts: Vec<crate::data::Mount>,
    /// The wild creature the player just left: walking away, one does not bump into it
    /// again at once.
    #[serde(default)]
    pub spared: Option<u32>,
    /// Coins, earned in battles and quests and by selling, spent at the merchants'.
    #[serde(default)]
    pub coins: u32,
    /// How far the player has walked, in all (decimetres): the showers come with the
    /// way covered (see [`Game::raining`]).
    #[serde(default)]
    pub walked: u32,
    /// The merchant whose shop is open (talking to them opens it): while it is, the
    /// buttons are only what they sell, and a way out. Walking away closes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shop: Option<u32>,
    /// The places to walk to are shown (after "Travel"), instead of the usual buttons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub travel: bool,
    /// In a battle, the creatures to send in are shown (after "Switch creature"), instead
    /// of the battle's buttons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub switching: bool,
    /// The creatures and things around are shown (after "Around me"), instead of the usual
    /// buttons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub around: bool,
    /// While scanning: the scanning settings are shown (after "Scanning settings"),
    /// instead of the usual buttons.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub scan_menu: bool,
    /// In the scanning settings: the list of every setting, or the values of one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_page: Option<ScanPage>,
    /// The people helped (their favour done).
    #[serde(default)]
    pub helped: BTreeSet<u32>,
    /// For each person helped: how many favours done, and how many creatures calmed the
    /// next one waits for.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub favors_done: BTreeMap<u32, (u16, u32)>,
    /// The people who asked for a favour still to do: the player need not remember them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub asked: BTreeSet<u32>,
    /// The people beaten in a duel (the challengers and champions of the arenas too).
    #[serde(default)]
    pub duels_won: BTreeSet<u32>,
    /// The badges: the arenas whose champion was beaten (their numbers).
    #[serde(default)]
    pub badges: BTreeSet<u32>,
    /// The great lands the player set foot in, and how far each investigation is.
    #[serde(default)]
    pub lands: BTreeMap<Land, Progress>,
    /// What happens in the world now (see [`crate::tidings`]).
    #[serde(default)]
    pub tidings: Tidings,
    /// The last sale, which can be undone while the player stays with that merchant and
    /// does nothing else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sale: Option<Sale>,
    /// The last purchase, which can be undone while the player does nothing else than
    /// buy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_buy: Option<Sale>,
    /// The creature just evolved, as it was before: [`Command::Unevolve`] brings it back,
    /// until the next tap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unevolve: Option<(usize, Creature)>,
    /// The thing just given outside battles, and its creature as it was before:
    /// [`Command::UndoItem`] gives it back, until the next tap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unuse: Option<(usize, Creature, ItemId)>,
    /// The battle just left, which can be taken up again while the player does nothing
    /// else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Battle>,
}

/// A sale (or a purchase) that can still be undone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sale {
    pub merchant: u32,
    pub item: ItemId,
    pub count: u16,
    pub coins: u32,
}

/// The deep water of a lake within about 25 m of `p`, if there is one.
fn lake_near(p: world::Point) -> Option<world::Point> {
    [60.0, 130.0, 250.0].into_iter().find_map(|d: f64| {
        (0..12).find_map(|k| {
            let a = f64::from(k) / 12.0 * std::f64::consts::TAU;
            let q = [p[0] + (a.cos() * d) as i32, p[1] + (a.sin() * d) as i32];
            world::deep_water(q).then_some(q)
        })
    })
}

impl Game {
    /// A new game: Koruval, a few berries and teas, at the camp.
    pub fn new(seed: u64) -> Game {
        let mut journal = Journal::default();
        journal.visited.insert(PlaceId::Camp);
        journal.seen.insert(SpeciesId::KORUVAL);
        journal.befriended.insert(SpeciesId::KORUVAL);
        let mut game = Game {
            rng: Rng::new(seed),
            place: PlaceId::Camp,
            team: vec![Creature::new(SpeciesId::KORUVAL, 4)],
            refuge: Vec::new(),
            inventory: BTreeMap::from([(ItemId::SweetBerry, 3), (ItemId::Tea, 2)]),
            quests: Quests::default(),
            journal,
            settings: Settings::default(),
            battle: None,
            petted: false,
            fished_at: None,
            garden: Vec::new(),
            position: world::region(PlaceId::Camp).center,
            wilds: Vec::new(),
            loot: Vec::new(),
            next_id: 1,
            story: crate::story::Story::default(),
            riding: None,
            mounts: first_mounts(),
            spared: None,
            mount: crate::data::Mount::Horse,
            coins: 0,
            walked: 0,
            shop: None,
            travel: false,
            switching: false,
            around: false,
            scan_menu: false,
            scan_page: None,
            helped: BTreeSet::new(),
            favors_done: BTreeMap::new(),
            asked: BTreeSet::new(),
            duels_won: BTreeSet::new(),
            badges: BTreeSet::new(),
            lands: BTreeMap::from([(Land::Origins, Progress::default())]),
            tidings: Tidings {
                seed,
                ..Tidings::default()
            },
            last_sale: None,
            last_buy: None,
            unevolve: None,
            unuse: None,
            left: None,
        };
        let roll = game.rng.unit();
        game.team[0].sex = Some(crate::creature::Sex::of(SpeciesId::KORUVAL, roll));
        game.populate();
        game
    }

    /// A new game from the very beginning: the prologue first, Koruval wounded at the foot
    /// of the Great Koru. (`new` starts just after it.)
    pub fn begin(seed: u64) -> Game {
        let mut game = Game::new(seed);
        game.story.prologue = crate::story::Prologue::Glow;
        game.team[0].hp = 0;
        game
    }

    /// Keeps the world alive: five wild creatures and up to three things on the ground in
    /// every open region.
    fn populate(&mut self) {
        for region in &world::REGIONS {
            if !self.is_open(region.place) {
                continue;
            }
            let here = place(region.place);
            let spot = |rng: &mut Rng| -> Point {
                let angle = rng.unit() * std::f64::consts::TAU;
                let d = f64::from(region.radius) * (0.25 + 0.55 * rng.unit());
                [
                    region.center[0] + (angle.cos() * d) as i32,
                    region.center[1] + (angle.sin() * d) as i32,
                ]
            };
            let table = crate::kin::wild_table(region.place);
            // Under the rain, those of the water come out (where there are some).
            let wet: Vec<_> = table
                .iter()
                .copied()
                .filter(|t| {
                    let d = t.0.def();
                    d.element == crate::data::Element::Water
                        || d.second == Some(crate::data::Element::Water)
                })
                .collect();
            let table = if self.raining() && !wet.is_empty() && self.rng.chance(0.5) {
                wet
            } else {
                table.to_vec()
            };
            // Under a rainbow, half of the time the rare ones are as likely as the others.
            let table: Vec<_> = if self.rainbow() && self.rng.chance(0.5) {
                table.into_iter().map(|t| (t.0, t.1, t.2, 1)).collect()
            } else {
                table
            };
            // The creature a quest names comes often where it lives: one wild in four.
            let table = match self.quests.active().map(|q| q.def().goal) {
                Some(crate::quest::Goal::Befriend(Some(sought))) => {
                    let others: u32 = table.iter().filter(|t| t.0 != sought).map(|t| t.3).sum();
                    table
                        .into_iter()
                        .map(|t| {
                            if t.0 == sought {
                                (t.0, t.1, t.2, (others / 3).max(t.3))
                            } else {
                                t
                            }
                        })
                        .collect()
                }
                _ => table,
            };
            let total: u32 = table.iter().map(|t| t.3).sum();
            while !table.is_empty()
                && self
                    .wilds
                    .iter()
                    .filter(|w| w.place == region.place && world::in_valley(w.at))
                    .count()
                    < 5
            {
                let mut at = (self.rng.unit() * f64::from(total)) as u32;
                let (species, min, max, _) = *table
                    .iter()
                    .find(|t| {
                        if at < t.3 {
                            true
                        } else {
                            at -= t.3;
                            false
                        }
                    })
                    .unwrap_or(&table[0]);
                let level = self.rng.range(u32::from(min), u32::from(max)) as u16;
                let at = spot(&mut self.rng);
                let sex = crate::creature::Sex::of(species, self.rng.unit());
                self.wilds.push(Wild {
                    id: self.next_id,
                    species,
                    level,
                    at,
                    place: region.place,
                    sex: Some(sex),
                });
                self.next_id += 1;
            }
            while !here.items.is_empty()
                && self
                    .loot
                    .iter()
                    .filter(|l| l.place == region.place && world::in_valley(l.at))
                    .count()
                    < 3
            {
                let item = *self.rng.pick(here.items).expect("not empty");
                let count = if item.is_berry() {
                    self.rng.range(1, 2) as u16
                } else {
                    1
                };
                let at = spot(&mut self.rng);
                self.loot.push(Loot {
                    id: self.next_id,
                    item,
                    count,
                    at,
                    place: region.place,
                });
                self.next_id += 1;
            }
        }
    }

    /// The wild lands come alive around the player: up to six creatures of the biome and
    /// three things on the ground within 45 m, stronger the farther from the valley;
    /// what is left far behind goes away.
    fn wander(&mut self) {
        let here = self.position;
        let far = |p: Point| !world::in_valley(p) && world::distance(p, here) > 1200;
        self.wilds.retain(|w| !far(w.at));
        self.loot.retain(|l| !far(l.at));
        let near = |p: Point| !world::in_valley(p) && world::distance(p, here) <= 450;
        let level = u32::from(crate::lands::level_at(here));
        let mut tries = 0;
        // What happens in the land: a herd, more creatures, more berries…
        let tiding = self.tiding_at(here).cloned();
        let kind = tiding.as_ref().map(|t| t.kind);
        let crowd = match kind {
            Some(Kind::Migration | Kind::Gathering) => 8,
            _ => 6,
        };
        while self.wilds.iter().filter(|w| near(w.at)).count() < crowd && tries < 30 {
            tries += 1;
            let angle = self.rng.unit() * std::f64::consts::TAU;
            let d = 150.0 + self.rng.unit() * 300.0;
            let at = [
                here[0] + (angle.cos() * d) as i32,
                here[1] + (angle.sin() * d) as i32,
            ];
            // Nobody roams inside the villages.
            if crate::story::settlement_at(at).is_some() {
                continue;
            }
            let Some(biome) = world::biome(at) else {
                continue;
            };
            // Under the rain, the creatures of the water come out.
            let herd = tiding
                .as_ref()
                .filter(|t| t.land == land_at(at))
                .and_then(|t| t.species);
            let picked = if herd.is_some() && self.rng.chance(0.6) {
                herd
            } else if (self.raining() || kind == Some(Kind::HighWater)) && self.rng.chance(0.4) {
                self.pick_of_water(false)
            } else {
                self.pick_species(at, biome.elements())
            };
            let Some(species) = picked else {
                continue;
            };
            // Those of the water swim in a lake nearby, if there is one; the others keep
            // to the land.
            let at = if crate::kin::aquatic(species) {
                if world::deep_water(at) {
                    at
                } else {
                    match lake_near(at) {
                        Some(lake) => lake,
                        None => at,
                    }
                }
            } else if world::deep_water(at) {
                continue;
            } else {
                at
            };
            // The young ones of a nesting are small.
            let level = if kind == Some(Kind::Nesting) {
                (level * 2 / 3).max(2)
            } else {
                level
            };
            let level = self.rng.range(level.saturating_sub(2).max(1), level + 2) as u16;
            let sex = crate::creature::Sex::of(species, self.rng.unit());
            self.wilds.push(Wild {
                id: self.next_id,
                species,
                level,
                at,
                place: self.place,
                sex: Some(sex),
            });
            self.next_id += 1;
        }
        let mut tries = 0;
        let ripe = kind == Some(Kind::Bloom);
        let things = if ripe { 6 } else { 3 };
        while self.loot.iter().filter(|l| near(l.at)).count() < things && tries < 30 {
            tries += 1;
            let angle = self.rng.unit() * std::f64::consts::TAU;
            let d = 100.0 + self.rng.unit() * 330.0;
            let at = [
                here[0] + (angle.cos() * d) as i32,
                here[1] + (angle.sin() * d) as i32,
            ];
            if world::in_valley(at) {
                continue;
            }
            let berries = [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry];
            let item = if ripe {
                *self.rng.pick(&berries).expect("berries")
            } else {
                *self
                    .rng
                    .pick(&[
                        ItemId::SweetBerry,
                        ItemId::SourBerry,
                        ItemId::SpicyBerry,
                        ItemId::Tea,
                        ItemId::GreatTea,
                        ItemId::AwakeningSeed,
                    ])
                    .expect("items")
            };
            self.loot.push(Loot {
                id: self.next_id,
                item,
                count: if item.is_berry() { 2 } else { 1 },
                at,
                place: self.place,
            });
            self.next_id += 1;
        }
    }

    /// The biome of the wild lands where the player stands (none in the valley).
    pub fn biome(&self) -> Option<world::Biome> {
        world::biome(self.position)
    }

    /// Moves the player, and tells when a new region is reached.
    fn walk_to(&mut self, to: Point, events: &mut Vec<Event>) {
        let was_raining = self.raining();
        let walked_before = self.walked;
        let had_rainbow = self.rainbow();
        self.walked = self
            .walked
            .saturating_add(world::distance(self.position, to).unsigned_abs());
        let left = land_at(self.position);
        self.position = to;
        events.push(Event::Walked { x: to[0], z: to[1] });
        let land = land_at(to);
        if land != left && self.story.prologue == crate::story::Prologue::Done {
            let first = !self.lands.contains_key(&land);
            self.lands.entry(land).or_default();
            events.push(Event::LandEntered { land, first });
        }
        self.prologue_steps(events);
        // A shower comes, or goes (under the sky: the cave stays dry).
        if self.raining() != was_raining && !self.in_cave() {
            events.push(Event::Weather {
                rain: self.raining(),
            });
        }
        if self.rainbow() && !had_rainbow {
            events.push(Event::Rainbow);
        }
        self.hear(walked_before, events);
        // The garden: a berry that ripens on the way is said, wherever the player is.
        for p in &self.garden {
            if p.ripe(self.walked) && !p.ripe(walked_before) {
                events.push(Event::Ripe { item: p.item });
            }
        }
        // In the wild lands, the place stays the last one of the valley.
        if !world::in_valley(to) {
            self.wander();
            return;
        }
        let region = world::region_at(to);
        if region != self.place {
            self.place = region;
            let first_time = self.journal.visited.insert(region);
            events.push(Event::Arrived {
                place: region,
                first_time,
            });
        }
    }

    /// The director of the world: what is over goes, what is near is seen, and every so
    /// often along the way something new happens. Not before the first friend: the first
    /// steps stay simple.
    fn hear(&mut self, walked_before: u32, events: &mut Vec<Event>) {
        let here = land_at(self.position);
        for t in self.tidings.end(self.walked) {
            if t.land == here {
                events.push(Event::HappenedEnd {
                    kind: t.kind,
                    land: t.land,
                });
            }
        }
        // The cache of the ancients, once in sight.
        let position = self.position;
        if let Some(t) = self.tidings.now.iter_mut().find(|t| {
            t.kind == Kind::Cache && !t.done && world::distance(t.at, position) <= world::REACH
        }) {
            t.done = true;
            let land = t.land;
            events.push(Event::CacheFound { land });
            self.earn(CACHE_COINS, events);
            for (item, count) in [(ItemId::AwakeningSeed, 1), (ItemId::GreatTea, 1)] {
                self.add_item(item, count);
                events.push(Event::Gained { item, count });
            }
        }
        let looks = |walked: u32| walked / crate::tidings::EVERY;
        if looks(walked_before) == looks(self.walked)
            || self.battle.is_some()
            || self.story.prologue != crate::story::Prologue::Done
            || !self.quests.reached(QuestId::RiverSong)
        {
            return;
        }
        let lands: Vec<Land> = self.lands.keys().copied().collect();
        let scene = crate::tidings::Scene {
            walked: self.walked,
            position: self.position,
            raining: self.raining(),
            lands: &lands,
            calmed: self.guardians_calmed(),
        };
        if let Some(tiding) = self.tidings.look(&scene) {
            events.push(Event::Happens { tiding });
        }
    }

    /// What happens in the land at `p` now, if it still counts there.
    fn tiding_at(&self, p: Point) -> Option<&Tiding> {
        self.tidings.of(land_at(p))
    }

    /// Whether this kind of thing happens in the land around the player.
    fn happens(&self, kind: Kind) -> bool {
        self.tiding_at(self.position)
            .is_some_and(|t| t.kind == kind)
    }

    /// Whether it rains: a shower for 300 m of every 1.5 km walked, out of the cave and the
    /// Abyss. The creatures of the water come out more, and bite more at the line.
    pub fn raining(&self) -> bool {
        (RAIN_FROM..RAIN_TO).contains(&(self.walked % RAIN_EVERY)) && !self.in_cave()
    }

    /// Whether a rainbow shines: for 80 m after each shower, out of the cave. The rare
    /// creatures show themselves more.
    pub fn rainbow(&self) -> bool {
        (RAIN_TO..RAINBOW_TO).contains(&(self.walked % RAIN_EVERY)) && !self.in_cave()
    }

    fn in_cave(&self) -> bool {
        if world::in_valley(self.position) {
            self.place == PlaceId::Cave
        } else {
            land_at(self.position) == Land::Abyss
        }
    }

    /// A point on the way to `target`, `gap` decimetres before it.
    fn before(&self, target: Point, gap: i32) -> Point {
        let d = world::distance(self.position, target).max(1);
        if d <= gap {
            return self.position;
        }
        [
            target[0] - (target[0] - self.position[0]) * gap / d,
            target[1] - (target[1] - self.position[1]) * gap / d,
        ]
    }

    /// Whether something at `at`, in `place`, can be reached from here.
    fn within_reach(&self, at: Point, place: PlaceId) -> bool {
        place == self.place || world::distance(self.position, at) <= world::REACH
    }

    /// Meets a wild creature of the world: the battle starts where it stands.
    /// The mount not found yet that waits right here, if any.
    pub fn parked_near(&self) -> Option<crate::data::Mount> {
        crate::data::Mount::ALL.into_iter().find(|m| {
            !self.mounts.contains(m)
                && crate::story::parked(*m)
                    .is_some_and(|at| world::distance(at, self.position) <= PARKED_REACH)
        })
    }

    /// The next mount found after `m`, to change without getting off.
    fn next_mount(&self, m: crate::data::Mount) -> Option<crate::data::Mount> {
        let mut next = m.next();
        while next != m {
            if self.mounts.contains(&next) {
                return Some(next);
            }
            next = next.next();
        }
        None
    }

    /// Walking (or riding) into a wild creature: it wants to play, a battle starts. The
    /// first one met on the way, from `from` to `to`.
    fn bump(&mut self, from: Point, to: Point, events: &mut Vec<Event>) {
        if self.battle.is_some()
            || self.lead().is_none()
            || self.story.prologue != crate::story::Prologue::Done
        {
            return;
        }
        let along = |p: Point| -> f32 {
            let (ax, az) = (from[0] as f32, from[1] as f32);
            let (dx, dz) = (to[0] as f32 - ax, to[1] as f32 - az);
            let (px, pz) = (p[0] as f32 - ax, p[1] as f32 - az);
            let len2 = dx * dx + dz * dz;
            let k = if len2 > 0.0 {
                ((px * dx + pz * dz) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (ex, ez) = (px - dx * k, pz - dz * k);
            // Nearer the start first.
            if (ex * ex + ez * ez).sqrt() <= BUMP as f32 {
                k
            } else {
                f32::INFINITY
            }
        };
        let hit = self
            .wilds
            .iter()
            .filter(|w| Some(w.id) != self.spared)
            .map(|w| (along(w.at), w.id, w.species))
            .filter(|(k, _, _)| k.is_finite())
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, id, species)) = hit {
            events.push(Event::Bumped { species });
            if self.meet(id, events).is_err() {
                events.pop();
            }
        }
    }

    fn meet(&mut self, id: u32, events: &mut Vec<Event>) -> Result<(), GameError> {
        let index = self
            .wilds
            .iter()
            .position(|w| w.id == id)
            .ok_or(GameError::NoSuchSlot)?;
        let w = self.wilds[index].clone();
        if !self.within_reach(w.at, w.place) {
            return Err(GameError::NotNeighbor);
        }
        if self.lead().is_none() {
            return Err(GameError::Tired);
        }
        self.wilds.remove(index);
        let stand = self.before(w.at, 25);
        self.walk_to(stand, events);
        self.petted = false;
        self.journal.explorations += 1;
        self.journal.seen.insert(w.species);
        let mut wild = Creature::new(w.species, w.level);
        if w.sex.is_some() {
            wild.sex = w.sex;
        }
        let wild = self.toughen(wild);
        self.battle = Some(Battle {
            wild,
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: w.at,
            wild_id: w.id,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        events.push(Event::Encounter {
            species: w.species,
            level: w.level,
        });
        Ok(())
    }

    /// A species of this element for the wild lands; `deep`: one found by diving.
    fn pick_species(&mut self, at: Point, likes: [crate::data::Element; 2]) -> Option<SpeciesId> {
        // Of the land, those of the elements of the sub-zone four times as often, weighted
        // by rarity; the legendary ones only far away, or once the guardian is calm.
        let land = land_at(at);
        let legends = self.legends_at(at);
        self.draw_species(legends, |s| {
            if !land.is_home_of(s) {
                return 0;
            }
            let d = s.def();
            if likes.contains(&d.element) || d.second.is_some_and(|e| likes.contains(&e)) {
                4
            } else {
                1
            }
        })
    }

    /// A creature of the water of the land around: those that bite, or come to see a diver
    /// (`deep`: the legendary ones too).
    fn pick_of_water(&mut self, deep: bool) -> Option<SpeciesId> {
        let land = land_at(self.position);
        let water = |s: SpeciesId| {
            let d = s.def();
            let e = crate::data::Element::Water;
            d.element == e || d.second == Some(e)
        };
        let legends = deep || self.legends_at(self.position);
        self.draw_species(legends, |s| u32::from(water(s) && land.is_home_of(s)))
            .or_else(|| self.draw_species(legends, |s| u32::from(water(s))))
    }

    /// Whether the legendary creatures of the land at `p` come out there: very far from the
    /// camp, or anywhere in the land once its guardian is calm.
    fn legends_at(&self, p: Point) -> bool {
        world::distance(p, world::region(PlaceId::Camp).center) > LEGEND_FAR
            || self.lands.get(&land_at(p)).is_some_and(|l| l.calmed)
            || self.tiding_at(p).is_some_and(|t| t.kind == Kind::Surge)
    }

    /// One species, by its rarity and by how much `often` says it shows itself.
    fn draw_species(
        &mut self,
        legends: bool,
        often: impl Fn(SpeciesId) -> u32,
    ) -> Option<SpeciesId> {
        // Under a rainbow, the rare ones three times as often.
        let rainbow = self.rainbow() || self.happens(Kind::Surge);
        let table: Vec<(SpeciesId, u32)> = SpeciesId::ALL
            .into_iter()
            .filter(|s| *s != SpeciesId::COMPANION)
            .map(|s| {
                let r = s.def().rarity;
                let boost = if rainbow && r == crate::data::Rarity::Rare {
                    3
                } else {
                    1
                };
                (s, r.weight(legends) * boost * often(s))
            })
            .filter(|(_, w)| *w > 0)
            .collect();
        let total: u32 = table.iter().map(|(_, w)| w).sum();
        if total == 0 {
            return None;
        }
        let mut roll = (self.rng.unit() * f64::from(total)) as u32;
        for (s, w) in &table {
            if roll < *w {
                return Some(*s);
            }
            roll -= w;
        }
        table.last().map(|(s, _)| *s)
    }

    /// Diving in the deep water of a lake: what lives under the surface comes to see.
    fn dive(&mut self, events: &mut Vec<Event>) -> Result<(), GameError> {
        if !world::deep_water(self.position) {
            return Err(GameError::NotNow);
        }
        if self.lead().is_none() {
            return Err(GameError::Tired);
        }
        let species = self.pick_of_water(true).ok_or(GameError::NotNow)?;
        events.push(Event::Dived);
        self.water_encounter(species, 4.0, events);
        Ok(())
    }

    /// Whether a line can be cast here: by the water, a creature fit to battle, nothing
    /// going on, and a little way from the last spot fished.
    pub fn can_fish(&self) -> bool {
        self.battle.is_none()
            && self.lead().is_some()
            && world::by_water(self.position)
            && self
                .fished_at
                .is_none_or(|at| world::distance(at, self.position) >= FISH_AGAIN)
    }

    /// Fishing: a berry or a tea (most often), a purse of coins, or a creature of the
    /// water that bites.
    /// Whether the player stands by the garden of the camp.
    pub fn at_garden(&self) -> bool {
        world::in_valley(self.position) && world::distance(self.position, GARDEN) <= GARDEN_REACH
    }

    /// Whether a berry of the garden is ripe, waiting to be picked.
    pub fn garden_ripe(&self) -> bool {
        self.garden.iter().any(|p| p.ripe(self.walked))
    }

    /// The berry to plant: the one the player holds most of, while a plot is free.
    fn seed_to_plant(&self) -> Option<ItemId> {
        if !self.at_garden() || self.garden.len() >= GARDEN_PLOTS {
            return None;
        }
        SEEDS
            .into_iter()
            .filter(|i| self.inventory.get(i).copied().unwrap_or(0) > 0)
            .max_by_key(|i| (self.inventory[i], std::cmp::Reverse(*i as u8)))
    }

    fn plant(&mut self, item: ItemId, events: &mut Vec<Event>) -> Result<(), GameError> {
        if !self.at_garden() || self.garden.len() >= GARDEN_PLOTS || !SEEDS.contains(&item) {
            return Err(GameError::NotNow);
        }
        self.take_item(item)?;
        self.garden.push(Plot {
            item,
            planted: self.walked,
        });
        events.push(Event::Planted { item });
        Ok(())
    }

    /// Walks to the nearest spot where `species` lives: a place of the valley that holds
    /// it, or a land of its element beyond (a legendary one only far from the camp), the
    /// nearest found ring after ring of 100 m, up to [`SEEK_RANGE`].
    fn seek(&mut self, species: SpeciesId, events: &mut Vec<Event>) -> Result<(), GameError> {
        if self.battle.is_some() {
            return Err(GameError::NotNow);
        }
        let h = habitat(species);
        let game = &*self;
        let lives = |p: Point| lives_at(game, species, p);
        let known = self.journal.seen.contains(&species);
        let sought = |place, land| Event::Sought {
            species,
            known,
            place,
            land,
        };
        if lives(self.position) {
            events.push(sought(None, None));
            return Ok(());
        }
        // The places of the valley that hold it, a little inside each.
        let mut best: Option<(i32, Point, Option<PlaceId>, Option<Land>)> = h
            .places
            .iter()
            .map(|p| {
                let r = world::region(*p);
                let at = self.before(r.center, r.radius / 2);
                (world::distance(self.position, at), at, Some(*p), None)
            })
            .min_by_key(|c| c.0);
        // The lands beyond, ring after ring, while nothing nearer is known.
        for k in 1..=SEEK_RANGE / SEEK_STEP {
            let radius = k * SEEK_STEP;
            if best.as_ref().is_some_and(|b| b.0 <= radius) {
                break;
            }
            let n = 8 * k;
            let found = (0..n)
                .map(|i| {
                    let a = f64::from(i) / f64::from(n) * std::f64::consts::TAU;
                    [
                        self.position[0] + (a.cos() * f64::from(radius)) as i32,
                        self.position[1] + (a.sin() * f64::from(radius)) as i32,
                    ]
                })
                .find(|p| !world::in_valley(*p) && lives(*p));
            if let Some(p) = found {
                best = Some((radius, p, None, Some(land_at(p))));
                break;
            }
        }
        let Some((_, at, place, land)) = best else {
            return Err(GameError::NotNow);
        };
        events.push(sought(place, land));
        self.walk_to(at, events);
        Ok(())
    }

    /// Whether the player stands by the fire of the camp, out of a battle.
    pub fn at_fire(&self) -> bool {
        self.battle.is_none() && world::distance(self.position, FIRE) <= FIRE_REACH
    }

    /// Whether berries can steep into this tea now: by the fire, once the first steps
    /// are behind (they stay simple), with one berry of each kind for a great tea, or
    /// two berries for a tea.
    fn can_brew(&self, item: ItemId) -> bool {
        if !self.at_fire() || !self.quests.reached(QuestId::HelpingHand) {
            return false;
        }
        let held = |i: &ItemId| self.inventory.get(i).copied().unwrap_or(0);
        match item {
            ItemId::GreatTea => SEEDS.iter().all(|i| held(i) > 0),
            ItemId::Tea => SEEDS.iter().map(held).sum::<u16>() >= 2,
            _ => false,
        }
    }

    /// The tea to brew by the fire: the great one when every kind of berry is there.
    fn tea_to_brew(&self) -> Option<ItemId> {
        [ItemId::GreatTea, ItemId::Tea]
            .into_iter()
            .find(|t| self.can_brew(*t))
    }

    fn brew(&mut self, item: ItemId, events: &mut Vec<Event>) -> Result<(), GameError> {
        if !self.can_brew(item) {
            return Err(GameError::NotNow);
        }
        if item == ItemId::GreatTea {
            for berry in SEEDS {
                self.take_item(berry)?;
            }
        } else {
            // Two berries, from those held most.
            for _ in 0..2 {
                let most = SEEDS
                    .into_iter()
                    .max_by_key(|i| {
                        (
                            self.inventory.get(i).copied().unwrap_or(0),
                            std::cmp::Reverse(*i as u8),
                        )
                    })
                    .expect("berries");
                self.take_item(most)?;
            }
        }
        self.add_item(item, 1);
        self.journal.brewed += 1;
        events.push(Event::Brewed { item });
        Ok(())
    }

    fn harvest(&mut self, events: &mut Vec<Event>) -> Result<(), GameError> {
        let walked = self.walked;
        if !self.at_garden() || !self.garden.iter().any(|p| p.ripe(walked)) {
            return Err(GameError::NotNow);
        }
        let (ripe, growing): (Vec<Plot>, Vec<Plot>) =
            self.garden.iter().partition(|p| p.ripe(walked));
        self.garden = growing;
        self.journal.harvested += 1;
        for item in SEEDS {
            let count = ripe.iter().filter(|p| p.item == item).count() as u16 * HARVEST;
            if count > 0 {
                self.add_item(item, count);
                events.push(Event::Harvested { item, count });
            }
        }
        Ok(())
    }

    fn fish(&mut self, events: &mut Vec<Event>) -> Result<(), GameError> {
        if !self.can_fish() {
            return Err(if self.lead().is_none() {
                GameError::Tired
            } else {
                GameError::NotNow
            });
        }
        self.fished_at = Some(self.position);
        self.journal.fished += 1;
        let roll = self.rng.unit();
        // Under the rain, they bite more.
        let bite_chance = if self.raining() { 0.45 } else { 0.3 };
        let bite = if roll < bite_chance {
            self.pick_of_water(false)
        } else {
            None
        };
        if let Some(species) = bite {
            events.push(Event::Fished { catch: Catch::Bite });
            self.water_encounter(species, 3.0, events);
            return Ok(());
        }
        let catch = if roll < 0.55 {
            Catch::Item {
                item: ItemId::SweetBerry,
            }
        } else if roll < 0.7 {
            Catch::Item {
                item: ItemId::SourBerry,
            }
        } else if roll < 0.8 {
            Catch::Item {
                item: ItemId::SpicyBerry,
            }
        } else if roll < 0.92 {
            Catch::Coins {
                coins: self.rng.range(5, 20),
            }
        } else {
            Catch::Item { item: ItemId::Tea }
        };
        match catch {
            Catch::Item { item } => self.add_item(item, 1),
            Catch::Coins { coins } => self.coins += coins,
            Catch::Bite => {}
        }
        events.push(Event::Fished { catch });
        Ok(())
    }

    /// A creature of the water comes to meet the player (diving, or biting the line), a
    /// little stronger far from the camp.
    fn water_encounter(&mut self, species: SpeciesId, base: f64, events: &mut Vec<Event>) {
        let from_home = world::distance(self.position, world::region(PlaceId::Camp).center);
        let level = (base + f64::from(from_home) / 40.0)
            .min(f64::from(crate::data::MAX_LEVEL) - 2.0) as u32;
        let level = self.rng.range(level.saturating_sub(1).max(1), level + 2) as u16;
        self.petted = false;
        self.journal.explorations += 1;
        self.journal.seen.insert(species);
        let mut wild = Creature::new(species, level);
        wild.sex = Some(crate::creature::Sex::of(species, self.rng.unit()));
        let wild = self.toughen(wild);
        self.battle = Some(Battle {
            wild,
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: self.position,
            wild_id: 0,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        events.push(Event::Encounter { species, level });
    }

    /// Whether what a chapter asks is there.
    pub fn need_met(&self, need: crate::story::Need) -> bool {
        use crate::story::Need;
        match need {
            Need::Nothing => true,
            Need::WaterFriend => self
                .team
                .iter()
                .chain(&self.refuge)
                .any(|c| c.element() == crate::data::Element::Water),
            Need::Visited(p) => self.journal.visited.contains(&p),
            Need::LeadLevel(l) => self.team.first().is_some_and(|c| c.level >= u16::from(l)),
            Need::Species(n) => self.journal.befriended.len() >= n,
            Need::Companion => {
                let mut koruval = self
                    .team
                    .iter()
                    .chain(&self.refuge)
                    .filter(|c| c.species == SpeciesId::COMPANION)
                    .peekable();
                // (A game of long ago may go on without it: any evolution will do.)
                if koruval.peek().is_none() {
                    return self.team.iter().chain(&self.refuge).any(|c| c.stage > 0);
                }
                koruval.any(|c| c.stage > 0)
            }
            // Won in battle, or answered: talking only starts it.
            Need::Rival(_) | Need::Boss(_) | Need::Choice(_) => false,
        }
    }

    /// What the chapter waits for, when one tap brings it: a creature with the level asked
    /// goes in front; the creature that can evolve evolves; no creature of water yet, the
    /// way to where the first one lives.
    pub(crate) fn story_need_action(&self) -> Option<Command> {
        use crate::story::Need;
        let need = self.story.current()?.need;
        match need {
            // The level asked of the creature in front: another one has it already.
            Need::LeadLevel(level) => (1..self.team.len())
                .filter(|slot| self.team[*slot].level >= u16::from(level))
                .max_by_key(|slot| (!self.team[*slot].is_tired(), self.team[*slot].level))
                .map(|from| Command::Reorder { from, to: 0 }),
            Need::Companion => {
                let is = |c: &Creature| c.species == SpeciesId::COMPANION;
                match self.team.iter().position(is) {
                    Some(slot) => self.team[slot]
                        .can_evolve()
                        .then_some(Command::Evolve { slot }),
                    // Resting at the refuge: back in the team first, where there is room.
                    None => self
                        .refuge
                        .iter()
                        .position(is)
                        .filter(|_| self.team.len() < TEAM_SIZE)
                        .map(|index| Command::FromRefuge { index }),
                }
            }
            Need::WaterFriend if self.lead().is_some() => SpeciesId::ALL
                .into_iter()
                .find(|s| {
                    let d = s.def();
                    d.element == crate::data::Element::Water
                        && d.second.is_none()
                        && d.rarity == crate::data::Rarity::Common
                })
                .filter(|s| !lives_at(self, *s, self.position))
                .map(|species| Command::Seek { species }),
            _ => None,
        }
    }

    /// Maël is still too strong and nothing lives here to train with (the camp, the lake):
    /// the gentlest region next door that has wild creatures, where exploring would be.
    /// Without it, the first button went back to Maël and lost, again and again.
    pub(crate) fn training_go(&self) -> Option<Command> {
        let rival = self.story.current().is_some_and(|ch| {
            use crate::story::Need;
            matches!(ch.need, Need::Rival(_) | Need::Boss(_))
        });
        // Hurt at a camp: resting first.
        let rest = self.can_rest() && self.team.iter().any(|c| c.hp < c.max_hp());
        if !rival || rest || self.lead().is_none() || self.story_ready() {
            return None;
        }
        self.go_actions()
            .into_iter()
            .filter_map(|c| match c {
                Command::Go { to } => crate::kin::wild_table(to)
                    .iter()
                    .map(|t| t.1)
                    .min()
                    .map(|level| (level, c)),
                _ => None,
            })
            .min_by_key(|(level, _)| *level)
            .map(|(_, c)| c)
    }

    /// A creature of the team has less than half its energy: resting comes first.
    pub fn worn(&self) -> bool {
        self.team
            .iter()
            .any(|c| u32::from(c.hp) * 2 < u32::from(c.max_hp()))
    }

    /// Whether the chapter's person can be met now: what the chapter waits for is there,
    /// and Maël is beatable.
    fn story_ready(&self) -> bool {
        self.story.current().is_some_and(|ch| {
            use crate::story::Need;
            match ch.need {
                Need::Visited(_) => true,
                Need::Choice(_) => true,
                // Maël (or whoever waits for a battle), once the creature in front is at
                // most three levels below the strongest: before, exploring first trains it
                // (the battle stays just below; without this, a player could lose to him
                // thirty times in a row).
                Need::Rival(_) | Need::Boss(_) => self.lead().is_some_and(|lead| {
                    let c = &self.team[lead];
                    let theirs = self
                        .story_foes(ch.need, c.element())
                        .into_iter()
                        .map(|r| r.level)
                        .max()
                        .unwrap_or(0);
                    c.level + DUEL_MARGIN >= theirs
                }),
                need => self.need_met(need),
            }
        })
    }

    /// The creatures a battle of the story opposes to the player, as strong as the mode has
    /// them. Maël's first battle is there to be won, in every mode: as he picks it, not a
    /// few levels higher (in hard mode, a starting creature could never beat it, and the
    /// story stopped at its second chapter).
    fn story_foes(&self, need: crate::story::Need, lead: crate::data::Element) -> Vec<Creature> {
        use crate::story::{Need, boss_forms, rival_team};
        match need {
            Need::Rival(0) => rival_team(0, lead),
            Need::Rival(n) => self.toughen_all(rival_team(n, lead)),
            Need::Boss(n) => self.toughen_all(boss_forms(n, self.story.village())),
            _ => Vec::new(),
        }
    }

    fn toughen_all(&self, team: Vec<Creature>) -> Vec<Creature> {
        team.into_iter().map(|c| self.toughen(c)).collect()
    }

    /// Whether the player is by Koruval, at the foot of the Great Koru.
    fn by_the_sign(&self) -> bool {
        use crate::story::{WOUNDED, WOUNDED_REACH};
        world::distance(self.position, WOUNDED) <= WOUNDED_REACH
    }

    /// The prologue, as the player walks: near the glow, Koruval is found, and the first
    /// question asked.
    fn prologue_steps(&mut self, events: &mut Vec<Event>) {
        use crate::story::{Choosing, Prologue, Scene};
        if self.story.prologue == Prologue::Done || !self.by_the_sign() {
            return;
        }
        if self.story.prologue == Prologue::Glow {
            self.story.prologue = Prologue::Care;
            events.push(Event::Scene {
                scene: Scene::Found,
            });
        }
        if self.story.prologue == Prologue::Care {
            self.story.choosing = Some(Choosing {
                choice: 0,
                weighed: None,
            });
        }
    }

    /// Whether the way to an ending is open: two choices towards it, or one and a deed; all
    /// of them when none is (a game that went on without the first choices).
    pub fn path_open(&self, path: crate::story::Path) -> bool {
        use crate::story::{PATH_BADGES, PATH_CHOICES, PATH_HELPED, PATH_SPECIES, Path};
        let earned = |p: Path| {
            let deed = match p {
                Path::Resonance => self.helped.len() >= PATH_HELPED,
                Path::Guardianship => self.badges.len() >= PATH_BADGES,
                Path::Release => self.journal.befriended.len() >= PATH_SPECIES,
            };
            let n = self.story.leaning(p);
            n >= PATH_CHOICES || (n > 0 && deed)
        };
        earned(path) || !Path::ALL.into_iter().any(earned)
    }

    /// The answers a choice offers: all three, but for the last one, where the way behind
    /// has opened some and not others.
    fn answers(&self, choice: u8) -> Vec<u8> {
        (0..3)
            .filter(|option| {
                choice != crate::story::ENDING
                    || crate::story::Path::of(*option).is_some_and(|p| self.path_open(p))
            })
            .collect()
    }

    /// An answer given for good: the story goes on.
    fn decide(&mut self, events: &mut Vec<Event>) -> Result<(), GameError> {
        use crate::story::{Choosing, Line, Prologue, Role, Scene};
        let Some(Choosing {
            choice,
            weighed: Some(option),
        }) = self.story.choosing
        else {
            return Err(GameError::NotNow);
        };
        self.story.choosing = None;
        self.story.choices[usize::from(choice)] = Some(option);
        if self.story.prologue != Prologue::Done {
            self.story.prologue = Prologue::Sign;
            // On its feet again, still weak.
            if let Some(c) = self.team.first_mut() {
                c.hp = (c.max_hp() / 2).max(1);
                c.bond = c.bond.saturating_add(10).min(100);
            }
            events.push(Event::Scene {
                scene: Scene::Helped(option),
            });
            return Ok(());
        }
        if let Some(ch) = self.story.current() {
            let id = self
                .nearby_people()
                .iter()
                .find(|n| n.role == Role::Story(ch.speaker))
                .map_or(0, |n| n.id);
            events.push(Event::Said {
                id,
                role: Role::Story(ch.speaker),
                line: Line::Chosen(choice, option),
            });
            self.advance_story(events);
        }
        Ok(())
    }

    /// A chapter is over: its reward, what comes next, and what Koruval, the allies or the
    /// world make of it.
    fn advance_story(&mut self, events: &mut Vec<Event>) {
        use crate::story::{CHAPTERS, Scene, VILLAGES};
        let chapter = self.story.chapter;
        let Some(done) = CHAPTERS.get(usize::from(chapter)) else {
            return;
        };
        self.story.chapter += 1;
        for (item, count) in done.reward {
            self.add_item(*item, *count);
            events.push(Event::Gained {
                item: *item,
                count: *count,
            });
        }
        // At the foot of the Great Koru, those the player has helped come to help: the
        // village saved, and those where a favour was done.
        if chapter == ALLIES_CHAPTER {
            for (i, (home, speaker)) in (0u8..).zip(VILLAGES) {
                let helped = self.helped.iter().any(|id| id / 16 == home);
                if self.story.village() == i || helped {
                    events.push(Event::Scene {
                        scene: Scene::Ally(speaker),
                    });
                    self.add_item(ItemId::GreatTea, 1);
                    events.push(Event::Gained {
                        item: ItemId::GreatTea,
                        count: 1,
                    });
                }
            }
        }
        if crate::tales::companion_acts(self.story.chapter)
            && self
                .team
                .iter()
                .any(|c| c.species == SpeciesId::COMPANION && !c.stowed)
        {
            events.push(Event::Scene {
                scene: Scene::Companion(self.story.chapter),
            });
        }
        events.extend(
            self.epilogue()
                .into_iter()
                .map(|scene| Event::Scene { scene }),
        );
        events.push(Event::StoryAdvanced {
            chapter: self.story.chapter,
        });
    }

    /// How things turn out, once the story is over: by the ending, the village helped
    /// first, and the bonds made along the way.
    pub fn epilogue(&self) -> Vec<crate::story::Scene> {
        use crate::story::{Scene, VILLAGE};
        let (true, Some(path)) = (self.story.done(), self.story.ending()) else {
            return Vec::new();
        };
        self.story.choices[usize::from(VILLAGE)]
            .map(Scene::Village)
            .into_iter()
            .chain([
                Scene::Rival(path),
                Scene::Curator(path),
                Scene::Archives,
                Scene::Bonds {
                    species: self.journal.befriended.len() as u16,
                    helped: self.helped.len() as u16,
                },
            ])
            .collect()
    }

    /// The story's button: the story is far, one tap walks towards it; its person right
    /// here, talking to them, as the banner says.
    fn story_action(&self) -> Option<Command> {
        let (target, speaker) = self.story_target()?;
        // A place to see: the way there until the player is in it (stopping near its
        // middle left it unseen, and the story without a button).
        let Some(sp) = speaker else {
            return Some(Command::Follow);
        };
        if world::distance(self.position, target) > world::REACH {
            return Some(Command::Follow);
        }
        self.nearby_people()
            .into_iter()
            .find(|n| matches!(n.role, crate::story::Role::Story(s) if s == sp))
            .map(|n| Command::Talk { id: n.id })
    }

    /// Where the story leads now: the person to see (or the place a chapter asks to visit
    /// first), and who it is. None once the story is over.
    pub fn story_target(&self) -> Option<(Point, Option<crate::story::Speaker>)> {
        use crate::story::{Need, Prologue, WOUNDED};
        if self.story.prologue != Prologue::Done {
            return Some((WOUNDED, None));
        }
        let ch = self.story.current()?;
        if let Need::Visited(p) = ch.need
            && !self.need_met(ch.need)
        {
            return Some((world::region(p).center, None));
        }
        let at = self.story.whereabouts(ch.speaker);
        Some((at, Some(ch.speaker)))
    }

    /// The people within reach, nearest first.
    pub fn nearby_people(&self) -> Vec<crate::story::Npc> {
        crate::story::people_near(self.position, world::REACH, &self.story)
    }

    fn talk(&mut self, id: u32, events: &mut Vec<Event>) -> Result<(), GameError> {
        use crate::story::{Choosing, Line, Need, Role};
        let npc = self
            .nearby_people()
            .into_iter()
            .find(|n| n.id == id)
            .ok_or(GameError::NotNeighbor)?;
        let chats = self.story.chats;
        self.story.chats += 1;
        if let Some(rank) = crate::story::arena_rank(&npc) {
            let lead = self.lead().ok_or(GameError::Tired)?;
            let champion = rank == crate::story::ARENA_CHAMPION;
            if champion {
                let left = self.arena_left(npc.id);
                if left > 0 {
                    events.push(Event::Said {
                        id,
                        role: npc.role,
                        line: Line::ArenaLocked(left),
                    });
                    return Ok(());
                }
            }
            events.push(Event::Said {
                id,
                role: npc.role,
                line: if champion {
                    Line::ArenaChampionAsk
                } else {
                    Line::DuelAsk(crate::story::voice(&npc))
                },
            });
            let team = crate::story::arena_team(&npc, self.team[lead].level);
            self.rival_battle(team, npc.at, Side::Duel, Some(npc.id), events);
            return Ok(());
        }
        if crate::story::is_merchant(&npc) {
            events.push(Event::Said {
                id,
                role: npc.role,
                line: Line::Shop,
            });
            self.shop = Some(id);
            return Ok(());
        }
        if crate::story::gives_favor(&npc) {
            self.favor(&npc, events);
            return Ok(());
        }
        if crate::story::is_duelist(&npc) {
            let lead = self.lead().ok_or(GameError::Tired)?;
            events.push(Event::Said {
                id,
                role: npc.role,
                line: Line::DuelAsk(crate::story::voice(&npc)),
            });
            let team = crate::story::duel_team(&npc, self.team[lead].level);
            self.rival_battle(team, npc.at, Side::Duel, Some(npc.id), events);
            return Ok(());
        }
        let line = match npc.role {
            Role::Villager { seed, .. } => Line::Villager(seed.wrapping_add(chats as u8)),
            Role::Warden(land) => {
                let line = self.warden_line(land);
                events.push(Event::Said {
                    id,
                    role: npc.role,
                    line,
                });
                self.warden_told(land, line, events);
                return Ok(());
            }
            Role::Story(sp) => match self.story.current() {
                Some(ch) if ch.speaker == sp => {
                    let chapter = self.story.chapter;
                    if self.need_met(ch.need) {
                        events.push(Event::Said {
                            id,
                            role: npc.role,
                            line: Line::Thanks(chapter),
                        });
                        self.advance_story(events);
                        return Ok(());
                    }
                    let foe = match ch.need {
                        Need::Rival(_) => Some(Side::Foe(sp)),
                        Need::Boss(_) => Some(Side::Boss),
                        _ => None,
                    };
                    if let Some(foe) = foe {
                        if self.battle.is_some() {
                            return Err(GameError::NotNow);
                        }
                        events.push(Event::Said {
                            id,
                            role: npc.role,
                            line: Line::Ask(chapter),
                        });
                        // With a team all tired, only words: rest first.
                        if let Some(lead) = self.lead() {
                            let team = self.story_foes(ch.need, self.team[lead].element());
                            self.rival_battle(team, npc.at, foe, None, events);
                        }
                        return Ok(());
                    }
                    // A question: only its answers are offered, until one is given or the
                    // player walks away.
                    if let Need::Choice(choice) = ch.need {
                        self.story.choosing = Some(Choosing {
                            choice,
                            weighed: None,
                        });
                    }
                    Line::Ask(chapter)
                }
                // The story over: how things are now, then the usual sayings, in turn.
                None if sp != crate::story::Speaker::Mael && chats.is_multiple_of(2) => {
                    match self.story.ending() {
                        Some(path) => Line::After(sp, path),
                        None => Line::Chat(sp, chats as u8),
                    }
                }
                // The story over, Maël is up for a friendly rematch, as often as wished.
                None if sp == crate::story::Speaker::Mael && self.battle.is_none() => {
                    if let Some(lead) = self.lead() {
                        let (level, element) = (self.team[lead].level, self.team[lead].element());
                        events.push(Event::Said {
                            id,
                            role: npc.role,
                            line: Line::RematchAsk,
                        });
                        let team = self.toughen_all(crate::story::rematch_team(level, element));
                        self.rival_battle(team, npc.at, Side::Foe(sp), None, events);
                        return Ok(());
                    }
                    Line::Chat(sp, chats as u8)
                }
                _ => Line::Chat(sp, chats as u8),
            },
        };
        events.push(Event::Said {
            id,
            role: npc.role,
            line,
        });
        Ok(())
    }

    /// What the warden of a land says now.
    fn warden_line(&self, land: Land) -> crate::story::Line {
        use crate::story::Line;
        if let Some((item, count)) = self.shortage(land) {
            return if self.count(item) >= count {
                Line::ShortageThanks { item, count }
            } else {
                Line::ShortageAsk { item, count }
            };
        }
        let p = self.lands.get(&land).copied().unwrap_or_default();
        match p.next() {
            None => Line::LandAfter(land),
            Some(Step::Warden) => Line::LandAsk(land),
            Some(Step::Thanks) => Line::LandThanks(land),
            Some(Step::Guardian) if self.guardian_asleep(land) => {
                Line::LandAsleep((Land::ALL.len() - 1 - self.guardians_calmed()) as u8)
            }
            Some(step) => Line::LandNext(land, step),
        }
    }

    /// What the village of a land runs short of now, not brought yet.
    pub fn shortage(&self, land: Land) -> Option<(ItemId, u16)> {
        self.tidings
            .of(land)
            .filter(|t| t.kind == Kind::Shortage && !t.done)
            .and_then(|t| t.item)
    }

    /// The warden listened to: the investigation goes on, or ends with a gift.
    fn warden_told(&mut self, land: Land, line: crate::story::Line, events: &mut Vec<Event>) {
        use crate::story::Line;
        let p = self.lands.entry(land).or_default();
        match line {
            Line::LandAsk(_) => p.told = true,
            Line::ShortageThanks { item, count } => {
                for _ in 0..count {
                    let _ = self.take_item(item);
                }
                if let Some(t) = self.tidings.now.iter_mut().find(|t| t.land == land) {
                    t.done = true;
                }
                self.earn(SHORTAGE_COINS, events);
                self.add_item(ItemId::AwakeningSeed, 1);
                events.push(Event::Gained {
                    item: ItemId::AwakeningSeed,
                    count: 1,
                });
            }
            Line::LandThanks(_) => {
                p.told = true;
                p.thanked = true;
                self.earn(LAND_COINS, events);
                for (item, count) in [(ItemId::AwakeningSeed, 2), (ItemId::GreatTea, 2)] {
                    self.add_item(item, count);
                    events.push(Event::Gained { item, count });
                }
            }
            _ => {}
        }
    }

    /// Whether someone is a warden with something to say (or to hear) now.
    pub fn warden_waits(&self, n: &crate::story::Npc) -> bool {
        matches!(n.role, crate::story::Role::Warden(land)
            if matches!(self.land_step(land), Some((Step::Warden | Step::Thanks, _)))
                || self.shortage(land).is_some())
    }

    /// How many guardians are calm.
    pub fn guardians_calmed(&self) -> usize {
        self.lands.values().filter(|l| l.calmed).count()
    }

    /// The next step of the investigation of a land, and where it is done. The guardian of
    /// the last land waits for the nine others: until then, its two traces are all there is.
    pub fn land_step(&self, land: Land) -> Option<(Step, Point)> {
        let step = self.lands.get(&land).copied().unwrap_or_default().next()?;
        if step == Step::Guardian && !self.guardian_waits(land) {
            return None;
        }
        Some((step, crate::lands::step_at(land, step)))
    }

    /// Whether the guardian of a land can be faced: the two traces observed, and for the
    /// last one, the nine others calm.
    fn guardian_waits(&self, land: Land) -> bool {
        let p = self.lands.get(&land).copied().unwrap_or_default();
        p.traces == [true; 2]
            && !p.calmed
            && (land != Land::Awakening || self.guardians_calmed() + 1 >= Land::ALL.len())
    }

    /// Whether the last guardian still waits for the others.
    pub fn guardian_asleep(&self, land: Land) -> bool {
        land == Land::Awakening
            && !self.lands.get(&land).is_some_and(|p| p.calmed)
            && self.guardians_calmed() + 1 < Land::ALL.len()
    }

    /// The great land the investigation button leads to: the one the player is in, when
    /// something is left to do there, else the nearest already begun.
    fn land_ahead(&self) -> Option<Land> {
        let here = land_at(self.position);
        let open = |l: Land| self.lands.contains_key(&l) && self.land_step(l).is_some();
        if open(here) {
            return Some(here);
        }
        Land::ALL
            .into_iter()
            .filter(|l| open(*l))
            .min_by_key(|l| world::distance(self.position, l.def().center))
    }

    /// The great land the quest of the moment leads to: the nearest not seen yet, or the
    /// nearest whose guardian is still to calm.
    fn quest_land(&self) -> Option<Land> {
        let nearest = |keep: &dyn Fn(Land) -> bool| {
            Land::ALL
                .into_iter()
                .filter(|l| keep(*l))
                .min_by_key(|l| world::distance(self.position, l.def().center))
        };
        match self.quests.active()?.def().goal {
            Goal::Lands(_) => nearest(&|l| !self.lands.contains_key(&l)),
            Goal::Guardians(_) => {
                let left = |l: Land| {
                    !self.lands.get(&l).is_some_and(|p| p.calmed) && self.land_step(l).is_some()
                };
                let here = land_at(self.position);
                if left(here) {
                    Some(here)
                } else {
                    nearest(&left)
                }
            }
            _ => None,
        }
    }

    /// The nearest happening still to go and see: out of reach, and not done.
    fn news_ahead(&self) -> Option<&Tiding> {
        self.tidings
            .now
            .iter()
            .filter(|t| !t.done && world::distance(t.at, self.position) > world::REACH)
            // Around the player already: nowhere to go.
            .filter(|t| {
                t.land != land_at(self.position)
                    || matches!(t.kind, Kind::Cache | Kind::Festival | Kind::Shortage)
            })
            .min_by_key(|t| world::distance(t.at, self.position))
    }

    /// Whether the next step of a land is out of reach: a button to walk there is of use.
    fn land_far(&self, land: Land) -> bool {
        self.land_step(land)
            .is_some_and(|(_, at)| world::distance(self.position, at) > world::REACH)
    }

    /// What is done right here for the investigation of the land: a trace to observe, its
    /// guardian to calm.
    fn site_action(&self) -> Option<Command> {
        crate::lands::sites_near(self.position, world::REACH).find_map(|s| match s {
            crate::lands::Site::Trace(land, trace) => {
                let seen = self
                    .lands
                    .get(&land)
                    .is_some_and(|p| p.calmed || p.traces[usize::from(trace) % 2]);
                (!seen).then_some(Command::Observe { land, trace })
            }
            crate::lands::Site::Heart(land) => (self.guardian_waits(land) && self.lead().is_some())
                .then_some(Command::Calm { land }),
        })
    }

    /// The element the ground favours here: that of the land in the wild lands (the second
    /// one when a guardian has changed form); none in the valley.
    pub fn terrain(&self) -> Option<crate::data::Element> {
        let b = self.battle.as_ref()?;
        if let Some(land) = b.guardian {
            let left = b.rival.as_ref().map_or(0, Vec::len);
            let form = usize::from(b.rival_total).saturating_sub(left + 1);
            return Some(land.def().terrain[form % 2]);
        }
        (!world::in_valley(b.at)).then(|| land_at(b.at).def().terrain[0])
    }

    /// The other side sends its first creature; the others follow when it is tired.
    fn rival_battle(
        &mut self,
        mut rest: Vec<Creature>,
        kai: Point,
        who: Side,
        duel: Option<u32>,
        events: &mut Vec<Event>,
    ) {
        // His creature comes out in front of him, the player faces it: never on the same
        // spot, so the battle can be framed.
        let d = world::distance(self.position, kai);
        let towards = |gap: i32| -> Point {
            if d == 0 {
                [kai[0], kai[1] + gap]
            } else {
                [
                    kai[0] + (self.position[0] - kai[0]) * gap / d,
                    kai[1] + (self.position[1] - kai[1]) * gap / d,
                ]
            }
        };
        let (at, stand) = (towards(20), towards(50));
        self.walk_to(stand, events);
        let first = rest.remove(0);
        events.push(Event::RivalSends {
            species: first.species,
            stage: first.stage,
            level: first.level,
            who,
            first: true,
        });
        self.battle = Some(Battle {
            wild: first,
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at,
            wild_id: 0,
            together: true,
            rival_total: (rest.len() + 1) as u8,
            rival: Some(rest),
            duel,
            foe: duel.is_none().then_some(who),
            guardian: None,
        });
    }

    /// Someone who needs a few things: they say what, or take them and pay.
    fn favor(&mut self, npc: &crate::story::Npc, events: &mut Vec<Event>) {
        use crate::story::Line;
        let (item, count) = self.favor_wanted(npc);
        let far = crate::story::lives_alone(npc);
        let said = |line| Event::Said {
            id: npc.id,
            role: npc.role,
            line,
        };
        if !self.favor_open(npc.id) {
            events.push(said(if far {
                Line::FavorDoneFar
            } else {
                Line::FavorDone
            }));
        } else if self.count(item) >= count {
            for _ in 0..count {
                let _ = self.take_item(item);
            }
            self.helped.insert(npc.id);
            self.asked.remove(&npc.id);
            let done = self.favors_done.get(&npc.id).map_or(0, |d| d.0);
            self.favors_done.insert(
                npc.id,
                (done.saturating_add(1), self.journal.calmed + FAVOR_AGAIN),
            );
            events.push(said(Line::FavorThanks { item, count }));
            let coins = if far { FAVOR_COINS_FAR } else { FAVOR_COINS };
            self.earn(coins * self.feast(), events);
        } else {
            self.asked.insert(npc.id);
            events.push(said(if far {
                Line::FavorAskFar { item, count }
            } else {
                Line::FavorAsk { item, count }
            }));
        }
    }

    /// How many times favours and duels pay: twice while the village of the land celebrates.
    fn feast(&self) -> u32 {
        1 + u32::from(self.happens(Kind::Festival))
    }

    /// Whether someone who gives favours has one to ask now: the first, or the next once
    /// enough creatures are calmed since the last.
    pub fn favor_open(&self, id: u32) -> bool {
        !self.helped.contains(&id)
            || self
                .favors_done
                .get(&id)
                .is_none_or(|&(_, at)| self.journal.calmed >= at)
    }

    /// What someone's favour needs now: something else after each one done.
    pub fn favor_wanted(&self, npc: &crate::story::Npc) -> (ItemId, u16) {
        let done = self
            .favors_done
            .get(&npc.id)
            .map_or(u16::from(self.helped.contains(&npc.id)), |d| d.0);
        crate::story::favor_round(npc, done)
    }

    /// The favours still to do: who asked, what they need, and how many the bag holds.
    pub fn favors_asked(&self) -> Vec<(crate::story::Npc, ItemId, u16, u16)> {
        self.asked
            .iter()
            .filter_map(|&id| {
                let home = crate::story::settlement(id / 16)?;
                let npc = crate::story::residents(&home)
                    .into_iter()
                    .find(|n| n.id == id)?;
                let (item, count) = self.favor_wanted(&npc);
                Some((npc, item, count, self.count(item)))
            })
            .collect()
    }

    /// How many challengers of the arena of the champion `id` are still to beat.
    pub fn arena_left(&self, champion: u32) -> u8 {
        crate::story::arena_challengers(champion)
            .iter()
            .filter(|c| !self.duels_won.contains(c))
            .count() as u8
    }

    /// The last creature of someone of a village is tired: the duel is won.
    fn duel_won(&mut self, id: u32, events: &mut Vec<Event>) {
        let npc = self.nearby_people().into_iter().find(|n| n.id == id);
        let role = npc.map_or(crate::story::Role::Villager { name: 0, seed: 0 }, |n| {
            n.role
        });
        let champion =
            npc.and_then(|n| crate::story::arena_rank(&n)) == Some(crate::story::ARENA_CHAMPION);
        events.push(Event::Said {
            id,
            role,
            line: if champion {
                crate::story::Line::ArenaChampionWon
            } else {
                crate::story::Line::DuelWon(npc.as_ref().map_or(0, crate::story::voice))
            },
        });
        if champion
            && let Some(arena) = npc.and_then(|n| n.home)
            && self.badges.insert(arena)
        {
            self.duels_won.insert(id);
            events.push(Event::Badge {
                badges: self.badges.len() as u32,
            });
            self.earn(CHAMPION_COINS, events);
            self.add_item(ItemId::AwakeningSeed, 1);
            events.push(Event::Gained {
                item: ItemId::AwakeningSeed,
                count: 1,
            });
            return;
        }
        if self.duels_won.insert(id) {
            self.earn(DUEL_COINS * self.feast(), events);
            self.add_item(ItemId::GreatTea, 1);
            events.push(Event::Gained {
                item: ItemId::GreatTea,
                count: 1,
            });
        }
    }

    /// The guardian of a land is calm again: the land breathes, its warden waits for news.
    fn guardian_calmed(&mut self, land: Land, events: &mut Vec<Event>) {
        self.lands.entry(land).or_default().calmed = true;
        self.journal.seen.insert(land.def().guardian);
        events.push(Event::GuardianCalmed {
            land,
            calmed: self.guardians_calmed() as u8,
        });
        let tiding = self
            .tidings
            .begin(Kind::Renewal, land, self.walked, self.position);
        events.push(Event::Happens { tiding });
        self.earn(GUARDIAN_COINS, events);
        self.add_item(ItemId::AwakeningSeed, 2);
        events.push(Event::Gained {
            item: ItemId::AwakeningSeed,
            count: 2,
        });
    }

    /// The last creature of a battle of the story is tired: the chapter is won.
    fn rival_beaten(&mut self, events: &mut Vec<Event>) {
        use crate::story::{Line, Role, Speaker};
        let role = |sp| Role::Story(sp);
        let id = |game: &Game, sp| {
            game.story
                .cast()
                .iter()
                .find(|n| n.role == role(sp))
                .map_or(0, |n| n.id)
        };
        let Some(ch) = self.story.current() else {
            // A rematch, the story over: a little something for the road.
            let mael = id(self, Speaker::Mael);
            let mut say = |line| {
                events.push(Event::Said {
                    id: mael,
                    role: role(Speaker::Mael),
                    line,
                });
            };
            say(Line::RematchWon);
            if let Some(path) = self.story.ending() {
                say(Line::After(Speaker::Mael, path));
            }
            for (item, count) in [(ItemId::GreatTea, 1), (ItemId::SweetBerry, 2)] {
                self.add_item(item, count);
                events.push(Event::Gained { item, count });
            }
            return;
        };
        events.push(Event::Said {
            id: id(self, ch.speaker),
            role: role(ch.speaker),
            line: Line::Thanks(self.story.chapter),
        });
        self.advance_story(events);
    }

    fn pick_up(&mut self, id: u32, events: &mut Vec<Event>) -> Result<(), GameError> {
        let index = self
            .loot
            .iter()
            .position(|l| l.id == id)
            .ok_or(GameError::NoSuchSlot)?;
        let l = self.loot[index].clone();
        if !self.within_reach(l.at, l.place) {
            return Err(GameError::NotNeighbor);
        }
        self.loot.remove(index);
        self.walk_to(l.at, events);
        self.add_item(l.item, l.count);
        events.push(Event::Found {
            item: l.item,
            count: l.count,
        });
        Ok(())
    }

    /// The wild creatures of the current region, nearest first.
    pub fn nearby_wilds(&self) -> Vec<&Wild> {
        let mut list: Vec<&Wild> = self
            .wilds
            .iter()
            .filter(|w| w.place == self.place)
            .collect();
        list.sort_by_key(|w| world::distance(self.position, w.at));
        list
    }

    /// What lies on the ground in the current region, nearest first.
    pub fn nearby_loot(&self) -> Vec<&Loot> {
        let mut list: Vec<&Loot> = self.loot.iter().filter(|l| l.place == self.place).collect();
        list.sort_by_key(|l| world::distance(self.position, l.at));
        list
    }

    pub fn count(&self, item: ItemId) -> u16 {
        self.inventory.get(&item).copied().unwrap_or(0)
    }

    /// The bag, pocket by pocket: each thing in it, how many, and what can be done with it
    /// now (offer a berry in a battle, give a tea or a seed to one of the team).
    pub fn bag(&self) -> Vec<BagEntry> {
        let mut uses: Vec<Command> = self.game_actions();
        uses.extend(self.sell_actions());
        // The thing just sold stays in the bag (even none left), to buy it back.
        let back = self
            .buy_back_action()
            .and(self.last_sale)
            .map(|sale| sale.item);
        for slot in 0..self.team.len() {
            uses.extend(self.team_actions(slot));
        }
        let mut out = Vec::new();
        for pocket in crate::data::Pocket::ALL {
            for item in ItemId::ALL.into_iter().filter(|i| i.pocket() == pocket) {
                let count = self.count(item);
                if count == 0 && back != Some(item) {
                    continue;
                }
                let mut actions: Vec<Command> = Vec::new();
                for c in &uses {
                    let fits = match c {
                        Command::Befriend { item: Some(i) }
                        | Command::UseItem { item: i, .. }
                        | Command::Sell { item: i, .. } => *i == item,
                        Command::BuyBack { .. } => back == Some(item),
                        _ => false,
                    };
                    if fits && !actions.contains(c) {
                        actions.push(c.clone());
                    }
                }
                out.push(BagEntry {
                    pocket,
                    item,
                    count,
                    actions,
                });
            }
        }
        out
    }

    fn add_item(&mut self, item: ItemId, count: u16) {
        *self.inventory.entry(item).or_insert(0) += count;
    }

    fn take_item(&mut self, item: ItemId) -> Result<(), GameError> {
        match self.inventory.get_mut(&item) {
            Some(n) if *n > 0 => {
                *n -= 1;
                if *n == 0 {
                    self.inventory.remove(&item);
                }
                Ok(())
            }
            _ => Err(GameError::NoItem),
        }
    }

    /// The creature in front: the first one of the team that is not tired.
    pub fn lead(&self) -> Option<usize> {
        self.team.iter().position(|c| !c.is_tired())
    }

    /// Plays one command.
    pub fn apply(&mut self, command: Command) -> Result<Vec<Event>, GameError> {
        let mut events = Vec::new();
        // The scanning settings change nothing of the game: the shop, the last sale and
        // the battle left all stay as they were.
        match command {
            Command::ScanMenu { open } => {
                if open && !self.settings.scan {
                    return Err(GameError::NotNow);
                }
                self.scan_menu = open;
                self.scan_page = None;
                return Ok(events);
            }
            Command::ScanSettings { key } => {
                if !self.settings.scan || key == Some(crate::settings::SettingKey::Character) {
                    return Err(GameError::NotNow);
                }
                self.scan_menu = true;
                self.scan_page = Some(match key {
                    None => ScanPage::All,
                    Some(key) => ScanPage::One { key },
                });
                return Ok(events);
            }
            Command::ScanSpeed { ms, .. } => {
                let known =
                    ms == crate::settings::SCAN_STEP || crate::settings::SCAN_SPEEDS.contains(&ms);
                if !self.settings.scan || !known {
                    return Err(GameError::NotNow);
                }
                self.settings.scan_ms = ms;
                events.push(Event::SettingsChanged);
                return Ok(events);
            }
            Command::ScanVoice { on } => {
                if !self.settings.scan {
                    return Err(GameError::NotNow);
                }
                self.settings.read_aloud = on;
                events.push(Event::SettingsChanged);
                return Ok(events);
            }
            Command::ScanStop => {
                if !self.settings.scan {
                    return Err(GameError::NotNow);
                }
                // First asked: without scanning, a player with switches alone can no
                // longer play (the switches no longer do anything), and a press one step
                // late lands on it. « No, keep scanning » is lit first.
                if self.scan_page != Some(ScanPage::Stop) {
                    self.scan_menu = true;
                    self.scan_page = Some(ScanPage::Stop);
                    return Ok(events);
                }
                self.settings.scan = false;
                self.scan_menu = false;
                self.scan_page = None;
                events.push(Event::SettingsChanged);
                return Ok(events);
            }
            // A setting chosen while scanning: its values stay shown.
            Command::Settings { .. } => {}
            _ => {
                self.scan_menu = false;
                self.scan_page = None;
            }
        }
        // The prologue: Koruval first. Walking around is free, the rest waits.
        if self.story.prologue != crate::story::Prologue::Done
            && !matches!(
                command,
                Command::Walk { .. }
                    | Command::Follow
                    | Command::TouchSign
                    | Command::Choose { .. }
                    | Command::Decide
                    | Command::Reconsider
                    | Command::Settings { .. }
            )
        {
            return Err(GameError::NotNow);
        }
        // Walking away from a question leaves it for later.
        if !matches!(
            command,
            Command::Choose { .. }
                | Command::Decide
                | Command::Reconsider
                | Command::Settings { .. }
        ) {
            self.story.choosing = None;
        }
        // Doing anything else than shopping (walking away first of all) closes the shop.
        if !matches!(
            command,
            Command::Buy { .. }
                | Command::Sell { .. }
                | Command::BuyBack { .. }
                | Command::Refund { .. }
                | Command::Settings { .. }
                | Command::Reorder { .. }
                | Command::Lead { .. }
                | Command::Stow { .. }
                | Command::UseItem { .. }
                | Command::Pet { .. }
                | Command::Evolve { .. }
        ) {
            self.shop = None;
        }
        if !matches!(command, Command::Travel { .. } | Command::Settings { .. }) {
            self.travel = false;
        }
        if !matches!(
            command,
            Command::SwitchMenu { .. } | Command::Settings { .. }
        ) {
            self.switching = false;
        }
        // Only the very last sale can be undone: anything else (walking away first of all)
        // keeps it sold.
        if !matches!(
            command,
            Command::Sell { .. } | Command::BuyBack { .. } | Command::Settings { .. }
        ) {
            self.last_sale = None;
        }
        if !matches!(
            command,
            Command::Buy { .. } | Command::Refund { .. } | Command::Settings { .. }
        ) {
            self.last_buy = None;
        }
        if !matches!(command, Command::UndoItem { .. } | Command::Settings { .. }) {
            self.unuse = None;
        }
        // Only right after evolving can the evolution be undone.
        if !matches!(command, Command::Unevolve { .. } | Command::Settings { .. }) {
            self.unevolve = None;
        }
        // Only right after walking away can the battle be taken up again.
        if !matches!(command, Command::BackToBattle | Command::Settings { .. }) {
            self.left = None;
        }
        if !matches!(command, Command::Around { .. } | Command::Settings { .. }) {
            self.around = false;
        }
        match command {
            Command::CloseShop => return Ok(events),
            Command::TouchSign => {
                use crate::story::{Prologue, Scene};
                if self.story.prologue != Prologue::Sign || !self.by_the_sign() {
                    return Err(GameError::NotNow);
                }
                self.story.prologue = Prologue::Done;
                if let Some(c) = self.team.first_mut() {
                    c.restore();
                }
                events.push(Event::Scene { scene: Scene::Sign });
                return Ok(events);
            }
            Command::Choose { option } => {
                let choosing = self.story.choosing.ok_or(GameError::NotNow)?;
                if !self.answers(choosing.choice).contains(&option) {
                    return Err(GameError::NotNow);
                }
                self.story.choosing = Some(crate::story::Choosing {
                    weighed: Some(option),
                    ..choosing
                });
                events.push(Event::Scene {
                    scene: crate::story::Scene::Weighed(choosing.choice, option),
                });
                return Ok(events);
            }
            Command::Decide => {
                self.decide(&mut events)?;
                return Ok(events);
            }
            Command::Reconsider => {
                match self.story.choosing.as_mut() {
                    Some(c) if c.weighed.is_some() => c.weighed = None,
                    // Koruval cannot wait.
                    Some(_) if self.story.prologue == crate::story::Prologue::Done => {
                        self.story.choosing = None;
                    }
                    _ => return Err(GameError::NotNow),
                }
                return Ok(events);
            }
            Command::BackToBattle => {
                let Some(battle) = self.left.take() else {
                    return Err(GameError::NotNow);
                };
                if battle.wild_id != 0 {
                    self.wilds.retain(|w| w.id != battle.wild_id);
                }
                self.spared = None;
                self.battle = Some(battle);
                events.push(Event::BackToBattle);
                return Ok(events);
            }
            Command::Around { open } => {
                if self.battle.is_some() || (open && self.around_actions().len() < TRAVEL_MENU) {
                    return Err(GameError::NotNow);
                }
                self.around = open;
                return Ok(events);
            }
            Command::Travel { open } => {
                if self.battle.is_some() || (open && self.go_actions().len() < TRAVEL_MENU) {
                    return Err(GameError::NotNow);
                }
                self.travel = open;
                return Ok(events);
            }
            Command::SwitchMenu { open } => {
                if self.battle.is_none() || (open && self.switch_actions().len() < TRAVEL_MENU) {
                    return Err(GameError::NotNow);
                }
                self.switching = open;
                return Ok(events);
            }
            Command::BefriendOn => {
                if self
                    .battle
                    .as_ref()
                    .is_none_or(|b| !b.resting || b.rival.is_some())
                {
                    return Err(GameError::NotNow);
                }
                for _ in 0..FIGHT_ON_TURNS {
                    events.extend(self.apply(Command::Befriend { item: None })?);
                    if self.battle.is_none() {
                        break;
                    }
                }
                return Ok(events);
            }
            Command::FightOn => {
                if self.battle.as_ref().is_none_or(|b| b.resting) {
                    return Err(GameError::NotNow);
                }
                for _ in 0..FIGHT_ON_TURNS {
                    let Some(fight) = self
                        .actions()
                        .into_iter()
                        .find(|c| matches!(c, Command::Fight { .. }))
                    else {
                        break;
                    };
                    let turn = self.apply(fight)?;
                    let tired = turn.iter().any(|e| {
                        matches!(
                            e,
                            Event::Tired {
                                side: Side::Ally,
                                ..
                            }
                        )
                    });
                    events.extend(turn);
                    if tired || self.battle.as_ref().is_none_or(|b| b.resting) {
                        break;
                    }
                }
                return Ok(events);
            }
            Command::Settings { settings } => {
                self.settings = settings.sanitized();
                if !self.settings.scan {
                    self.scan_menu = false;
                    self.scan_page = None;
                }
                events.push(Event::SettingsChanged);
                return Ok(events);
            }
            Command::Reorder { from, to } => {
                let n = self.team.len();
                if from >= n || to >= n {
                    return Err(GameError::NoSuchSlot);
                }
                if from == to {
                    return Ok(events);
                }
                let active = self.lead();
                let c = self.team.remove(from);
                self.team.insert(to, c);
                let c = &self.team[to];
                events.push(Event::Reordered {
                    species: c.species,
                    stage: c.stage,
                    position: to,
                });
                if self.battle.is_some() {
                    // Where the creature that was in front went.
                    let followed = active.map(|a| {
                        if a == from {
                            to
                        } else if from < a && to >= a {
                            a - 1
                        } else if from > a && to <= a {
                            a + 1
                        } else {
                            a
                        }
                    });
                    if let Some(lead) = self.lead()
                        && Some(lead) != followed
                    {
                        let c = &self.team[lead];
                        events.push(Event::Switched {
                            species: c.species,
                            stage: c.stage,
                        });
                        self.play_turn(None, &mut events);
                        self.check_quests(&mut events);
                    }
                }
                return Ok(events);
            }
            Command::Buy { id, item } => {
                self.merchant(id)?;
                if !ItemId::FOR_SALE.contains(&item) {
                    return Err(GameError::NotNow);
                }
                let coins = item.price();
                if self.coins < coins {
                    return Err(GameError::NotEnoughCoins);
                }
                self.coins -= coins;
                self.add_item(item, 1);
                // Several of the same thing in a row add up: undoing gives all the coins back.
                self.last_buy = Some(match self.last_buy {
                    Some(b) if b.merchant == id && b.item == item => Sale {
                        count: b.count + 1,
                        coins: b.coins + coins,
                        ..b
                    },
                    _ => Sale {
                        merchant: id,
                        item,
                        count: 1,
                        coins,
                    },
                });
                events.push(Event::Bought { item, coins });
                return Ok(events);
            }
            Command::Refund { id } => {
                self.merchant(id)?;
                let Some(buy) = self.last_buy.filter(|b| b.merchant == id) else {
                    return Err(GameError::NotNow);
                };
                if self.count(buy.item) < buy.count {
                    return Err(GameError::NoItem);
                }
                for _ in 0..buy.count {
                    self.take_item(buy.item)?;
                }
                self.coins += buy.coins;
                self.last_buy = None;
                events.push(Event::Refunded {
                    item: buy.item,
                    coins: buy.coins,
                    count: buy.count,
                });
                return Ok(events);
            }
            Command::Sell { id, item, all } => {
                self.merchant(id)?;
                let count = if all { self.count(item) } else { 1 };
                if count == 0 || self.count(item) == 0 {
                    return Err(GameError::NoItem);
                }
                for _ in 0..count {
                    self.take_item(item)?;
                }
                let coins = item.resale() * u32::from(count);
                self.coins += coins;
                // A second sale of the same thing to the same merchant adds up: undoing
                // gives all of it back.
                self.last_sale = Some(match self.last_sale {
                    Some(s) if s.merchant == id && s.item == item => Sale {
                        count: s.count + count,
                        coins: s.coins + coins,
                        ..s
                    },
                    _ => Sale {
                        merchant: id,
                        item,
                        count,
                        coins,
                    },
                });
                events.push(Event::Sold { item, coins, count });
                return Ok(events);
            }
            Command::UndoItem { slot } => {
                let Some((at, before, item)) = self.unuse.take() else {
                    return Err(GameError::NotNow);
                };
                let now = self.team.get(slot).ok_or(GameError::NoSuchSlot)?;
                if at != slot || self.battle.is_some() || now.species != before.species {
                    return Err(GameError::NotNow);
                }
                self.team[slot] = before;
                self.add_item(item, 1);
                events.push(Event::ItemReturned { item });
                return Ok(events);
            }
            Command::Unevolve { slot } => {
                let Some((at, before)) = self.unevolve.take() else {
                    return Err(GameError::NotNow);
                };
                let now = self.team.get(slot).ok_or(GameError::NoSuchSlot)?;
                if at != slot || now.species != before.species || now.stage != before.stage + 1 {
                    return Err(GameError::NotNow);
                }
                events.push(Event::EvolutionUndone {
                    species: before.species,
                    from: now.stage,
                    to: before.stage,
                    slot: slot as u8,
                });
                self.team[slot] = before;
                return Ok(events);
            }
            Command::BuyBack { id } => {
                self.merchant(id)?;
                let Some(sale) = self.last_sale.filter(|s| s.merchant == id) else {
                    return Err(GameError::NotNow);
                };
                if self.coins < sale.coins {
                    return Err(GameError::NotEnoughCoins);
                }
                self.coins -= sale.coins;
                self.add_item(sale.item, sale.count);
                self.last_sale = None;
                events.push(Event::BoughtBack {
                    item: sale.item,
                    coins: sale.coins,
                    count: sale.count,
                });
                return Ok(events);
            }
            Command::Stow { slot, stowed } => {
                if self.battle.is_some() {
                    return Err(GameError::NotNow);
                }
                let Some(c) = self.team.get_mut(slot) else {
                    return Err(GameError::NoSuchSlot);
                };
                if c.stowed == stowed {
                    return Err(GameError::NotNow);
                }
                c.stowed = stowed;
                events.push(Event::Stowed {
                    species: c.species,
                    stage: c.stage,
                    stowed,
                });
                return Ok(events);
            }
            Command::ToRefuge { slot } => {
                if self.battle.is_some() {
                    return Err(GameError::NotNow);
                }
                if slot >= self.team.len() {
                    return Err(GameError::NoSuchSlot);
                }
                if self.team.len() <= 1 {
                    return Err(GameError::LastCreature);
                }
                let c = self.team.remove(slot);
                events.push(Event::WentToRefuge {
                    species: c.species,
                    stage: c.stage,
                });
                self.refuge.push(c);
                return Ok(events);
            }
            Command::FromRefuge { index } => {
                if self.battle.is_some() {
                    return Err(GameError::NotNow);
                }
                if index >= self.refuge.len() {
                    return Err(GameError::NoSuchSlot);
                }
                if self.team.len() >= TEAM_SIZE {
                    return Err(GameError::TeamFull);
                }
                let c = self.refuge.remove(index);
                events.push(Event::JoinedTeam {
                    species: c.species,
                    stage: c.stage,
                });
                self.team.push(c);
                return Ok(events);
            }
            Command::Lead { slot } => {
                if slot >= self.team.len() {
                    return Err(GameError::NoSuchSlot);
                }
                if self.battle.is_some() {
                    return Err(GameError::NotNow);
                }
                let c = self.team.remove(slot);
                self.team.insert(0, c);
                return Ok(events);
            }
            _ => {}
        }
        if self.battle.is_some() {
            self.battle_command(command, &mut events)?;
        } else {
            self.explore_command(command, &mut events)?;
        }
        // No riding into a battle or into deep water: the player gets off, and the team
        // comes back.
        if self.riding.is_some() && (self.battle.is_some() || world::deep_water(self.position)) {
            self.riding = None;
            events.push(Event::GotOff);
        }
        self.check_quests(&mut events);
        self.populate();
        Ok(events)
    }

    fn explore_command(
        &mut self,
        command: Command,
        events: &mut Vec<Event>,
    ) -> Result<(), GameError> {
        match command {
            Command::Go { to } => {
                if !place(self.place).neighbors.contains(&to) {
                    return Err(GameError::NotNeighbor);
                }
                if !self.is_open(to) {
                    return Err(GameError::Locked);
                }
                self.walk_to(world::region(to).center, events);
            }
            Command::Walk { x, z } => {
                let to = [x, z];
                // Walking, not flying: at most 80 m at a time.
                if !world::inside(to) || world::distance(self.position, to) > STEP {
                    return Err(GameError::NotNow);
                }
                if world::in_valley(to) && !self.is_open(world::region_at(to)) {
                    return Err(GameError::Locked);
                }
                let from = self.position;
                self.walk_to(to, events);
                self.bump(from, to, events);
            }
            Command::Approach { id } => self.meet(id, events)?,
            Command::Follow => {
                let Some((target, speaker)) = self.story_target() else {
                    return Err(GameError::NotNow);
                };
                // Stop a few steps before the person, at most one stretch at a time; a
                // place, right in it.
                let (target, stop) = match speaker {
                    Some(_) => (target, FOLLOW_STOP),
                    // Beside Koruval lying there, not on it.
                    None if self.story.prologue != crate::story::Prologue::Done => {
                        (crate::story::BESIDE, 0)
                    }
                    None => (target, 0),
                };
                let d = world::distance(self.position, target);
                if d <= stop {
                    return Err(GameError::NotNow);
                }
                // Riding, the stretches are longer.
                let step = if self.riding.is_some() {
                    STEP * 2
                } else {
                    STEP
                };
                let to = if d - stop <= step {
                    self.before(target, stop)
                } else {
                    let [x, z] = self.position;
                    [
                        x + (target[0] - x) * step / d,
                        z + (target[1] - z) * step / d,
                    ]
                };
                let from = self.position;
                self.walk_to(to, events);
                self.bump(from, to, events);
            }
            Command::Head { to } => {
                let Some(s) = self.heading().into_iter().find(|s| s.index == to) else {
                    return Err(GameError::NotNow);
                };
                let to = self.before(s.at, s.radius / 2);
                self.walk_to(to, events);
            }
            Command::Bring { id } => {
                let Some((npc, ..)) = self
                    .favors_asked()
                    .into_iter()
                    .find(|(n, _, count, have)| n.id == id && have >= count)
                else {
                    return Err(GameError::NotNow);
                };
                if self.battle.is_some() || self.nearby_people().iter().any(|n| n.id == id) {
                    return Err(GameError::NotNow);
                }
                let to = self.before(npc.at, FOLLOW_STOP);
                self.walk_to(to, events);
            }
            Command::Meet { id } => {
                let Some(npc) = self.to_meet().filter(|n| n.id == id) else {
                    return Err(GameError::NotNow);
                };
                let to = self.before(npc.at, FOLLOW_STOP);
                self.walk_to(to, events);
            }
            Command::Land { to } => {
                let at = match self.land_step(to) {
                    Some((_, at)) => at,
                    None => to.def().heart,
                };
                if self.battle.is_some() || world::distance(self.position, at) <= FOLLOW_STOP {
                    return Err(GameError::NotNow);
                }
                let stop = self.before(at, FOLLOW_STOP);
                self.walk_to(stop, events);
            }
            Command::News { land } => {
                let at = self.tidings.of(land).map(|t| t.at);
                let Some(at) = at.filter(|_| self.battle.is_none()) else {
                    return Err(GameError::NotNow);
                };
                if world::distance(self.position, at) <= FOLLOW_STOP {
                    return Err(GameError::NotNow);
                }
                let stop = self.before(at, FOLLOW_STOP);
                self.walk_to(stop, events);
            }
            Command::Observe { land, trace } => {
                if self.battle.is_some()
                    || self.site_action() != Some(Command::Observe { land, trace })
                {
                    return Err(GameError::NotNow);
                }
                self.lands.entry(land).or_default().traces[usize::from(trace) % 2] = true;
                events.push(Event::Observed { land, trace });
            }
            Command::Calm { land } => {
                let Some(lead) = self.lead() else {
                    return Err(GameError::Tired);
                };
                if self.battle.is_some() || self.site_action() != Some(Command::Calm { land }) {
                    return Err(GameError::NotNow);
                }
                events.push(Event::GuardianRises { land });
                let forms = crate::lands::guardian_forms(land, self.team[lead].level);
                let forms = self.toughen_all(forms);
                self.rival_battle(forms, land.def().heart, Side::Boss, None, events);
                if let Some(b) = &mut self.battle {
                    b.guardian = Some(land);
                }
                events.push(Event::Terrain {
                    element: land.def().terrain[0],
                });
            }
            Command::Talk { id } => self.talk(id, events)?,
            Command::Dive => self.dive(events)?,
            Command::Fish => self.fish(events)?,
            Command::Plant { item } => self.plant(item, events)?,
            Command::Harvest => self.harvest(events)?,
            Command::Brew { item } => self.brew(item, events)?,
            Command::Seek { species } => self.seek(species, events)?,
            Command::ToGarden => {
                if !self.garden_ripe() || self.at_garden() || self.battle.is_some() {
                    return Err(GameError::NotNow);
                }
                let to = self.before(GARDEN, 15);
                self.walk_to(to, events);
            }
            Command::ToQuest => {
                let Some(to) = self.quest_spot() else {
                    return Err(GameError::NotNow);
                };
                // Right on the bank; a step before the garden and the fire.
                let to = if FISHING_SPOTS.contains(&to) {
                    to
                } else {
                    self.before(to, 15)
                };
                self.walk_to(to, events);
            }
            Command::Ride { mount } => {
                if world::deep_water(self.position) || self.riding == Some(mount) {
                    return Err(GameError::NotNow);
                }
                // One not found yet: only right by it, and then it is the player's.
                if !self.mounts.contains(&mount) {
                    if self.parked_near() != Some(mount) {
                        return Err(GameError::NotNow);
                    }
                    self.mounts.push(mount);
                    self.mounts.sort_by_key(|m| *m as u8);
                    events.push(Event::FoundMount { mount });
                }
                self.riding = Some(mount);
                self.mount = mount;
                events.push(Event::Mounted { mount });
            }
            Command::GetOff => {
                if self.riding.take().is_none() {
                    return Err(GameError::NotNow);
                }
                events.push(Event::GotOff);
            }
            Command::PickUp { id } => self.pick_up(id, events)?,
            Command::Explore => {
                if self.lead().is_none() {
                    return Err(GameError::Tired);
                }
                // The nearest creature of the region, sometimes something on the ground.
                let wild = self.nearby_wilds().first().map(|w| w.id);
                let loot = self.nearby_loot().first().map(|l| l.id);
                match (wild, loot) {
                    (Some(w), Some(l)) => {
                        if self.rng.chance(0.7) {
                            self.meet(w, events)?;
                        } else {
                            self.pick_up(l, events)?;
                        }
                    }
                    (Some(w), None) => self.meet(w, events)?,
                    (None, Some(l)) => self.pick_up(l, events)?,
                    (None, None) => return Err(GameError::NotNow),
                }
            }
            Command::Shelter => {
                let Some(spot) = self.shelter() else {
                    return Err(GameError::NotNow);
                };
                let to = match spot {
                    RestSpot::Camp(p) => world::region(p).center,
                    RestSpot::Settlement(s) => self.before(s.at, s.radius / 2),
                };
                self.walk_to(to, events);
                if self.can_rest() {
                    for c in &mut self.team {
                        c.restore();
                    }
                    events.push(Event::Rested);
                }
            }
            Command::Rest => {
                if !self.can_rest() {
                    return Err(GameError::NotNow);
                }
                for c in &mut self.team {
                    c.restore();
                }
                events.push(Event::Rested);
            }
            Command::Pet { slot } => {
                if self.petted {
                    return Err(GameError::AlreadyPetted);
                }
                let c = self.team.get_mut(slot).ok_or(GameError::NoSuchSlot)?;
                let was_ready = c.can_evolve();
                c.add_bond(5);
                self.petted = true;
                events.push(Event::Petted {
                    species: c.species,
                    stage: c.stage,
                    bond: c.bond,
                });
                if !was_ready && c.can_evolve() {
                    events.push(Event::EvolutionReady {
                        slot,
                        species: c.species,
                        stage: c.stage,
                    });
                }
            }
            Command::Evolve { slot } => {
                let before = self.team.get(slot).cloned().ok_or(GameError::NoSuchSlot)?;
                let c = &mut self.team[slot];
                let from = c.stage;
                if !c.evolve() {
                    return Err(GameError::CannotEvolve);
                }
                self.unevolve = Some((slot, before));
                events.push(Event::Evolved {
                    species: c.species,
                    from,
                    to: c.stage,
                    slot: slot as u8,
                });
            }
            Command::UseItem { item, slot } => {
                let before = self.team.get(slot).cloned().ok_or(GameError::NoSuchSlot)?;
                self.give_tea(item, slot, events)?;
                self.unuse = Some((slot, before, item));
            }
            _ => return Err(GameError::NotNow),
        }
        Ok(())
    }

    fn give_tea(
        &mut self,
        item: ItemId,
        slot: usize,
        events: &mut Vec<Event>,
    ) -> Result<(), GameError> {
        if slot >= self.team.len() {
            return Err(GameError::NoSuchSlot);
        }
        if item == ItemId::AwakeningSeed {
            return self.awaken(slot, events);
        }
        let amount = item.heal().ok_or(GameError::NotNow)?;
        self.take_item(item)?;
        let c = &mut self.team[slot];
        // A great tea also wakes a tired creature.
        let healed = c.heal(amount);
        c.add_bond(2);
        events.push(Event::ItemUsed {
            item,
            species: c.species,
            stage: c.stage,
            healed,
        });
        Ok(())
    }

    /// An awakening seed: the creature grows one level, outside battles.
    fn awaken(&mut self, slot: usize, events: &mut Vec<Event>) -> Result<(), GameError> {
        if self.battle.is_some() || self.team[slot].level >= crate::data::MAX_LEVEL {
            return Err(GameError::NotNow);
        }
        self.take_item(ItemId::AwakeningSeed)?;
        let c = &mut self.team[slot];
        let was_ready = c.can_evolve();
        c.add_bond(2);
        events.push(Event::ItemUsed {
            item: ItemId::AwakeningSeed,
            species: c.species,
            stage: c.stage,
            healed: 0,
        });
        let growth = c.gain_xp(c.xp_left());
        for level in growth.levels {
            events.push(Event::LevelUp {
                species: c.species,
                stage: c.stage,
                level,
            });
        }
        for mv in growth.learned {
            events.push(Event::Learned {
                species: c.species,
                stage: c.stage,
                mv,
            });
        }
        if !was_ready && c.can_evolve() {
            events.push(Event::EvolutionReady {
                slot,
                species: c.species,
                stage: c.stage,
            });
        }
        Ok(())
    }

    fn battle_command(
        &mut self,
        command: Command,
        events: &mut Vec<Event>,
    ) -> Result<(), GameError> {
        let ally = self.lead().ok_or(GameError::Tired)?;
        let resting = self.battle.as_ref().is_some_and(|b| b.resting);
        let mut ally_move = None;
        match command {
            Command::Fight { slot } => {
                if resting {
                    return Err(GameError::NotNow);
                }
                ally_move = Some(
                    *self.team[ally]
                        .moves
                        .get(slot)
                        .ok_or(GameError::NoSuchSlot)?,
                );
            }
            Command::Befriend { .. } if self.battle.as_ref().is_some_and(|b| b.rival.is_some()) => {
                return Err(GameError::NotNow);
            }
            Command::Befriend { item } => {
                if let Some(item) = item {
                    if !item.is_berry() {
                        return Err(GameError::NotNow);
                    }
                    self.take_item(item)?;
                }
                let trusting = self
                    .tiding_at(self.position)
                    .is_some_and(|t| t.kind.trusting());
                let battle = self.battle.as_mut().expect("in battle");
                let wild = &battle.wild;
                let favorite = item == Some(wild.species.def().favorite);
                let mut gain = 12.0
                    + if item.is_some() { 12.0 } else { 0.0 }
                    + if favorite { 12.0 } else { 0.0 };
                // A creature that has played enough is easier to approach.
                let missing = 1.0 - f64::from(wild.hp) / f64::from(wild.max_hp());
                gain *= 1.0 + missing;
                if battle.resting {
                    gain *= 1.5;
                }
                // Among the young ones, or in a land that breathes again.
                if trusting {
                    gain *= 1.5;
                }
                let gain = gain.round().min(255.0) as u8;
                battle.trust = battle.trust.saturating_add(gain).min(TRUST_NEEDED);
                events.push(Event::Trust {
                    gain,
                    value: battle.trust,
                    favorite,
                });
                if battle.trust >= TRUST_NEEDED {
                    let mut friend = battle.wild.clone();
                    friend.restore();
                    friend.add_bond(10);
                    let species = friend.species;
                    self.journal.befriended.insert(species);
                    let to_refuge = self.team.len() >= TEAM_SIZE;
                    if to_refuge {
                        self.refuge.push(friend);
                    } else {
                        self.team.push(friend);
                    }
                    events.push(Event::Befriended { species, to_refuge });
                    // Befriended without calming it first: the experience is earned now.
                    let battle = self.battle.take().expect("in battle");
                    if !battle.resting {
                        self.reward(ally, battle.wild.level, events);
                    }
                    return Ok(());
                }
            }
            Command::UseItem { item, slot } => self.give_tea(item, slot, events)?,
            Command::Together { on } => {
                let battle = self.battle.as_mut().expect("in battle");
                battle.together = on;
                events.push(Event::Together { on });
                // Calling the others costs no turn.
                return Ok(());
            }
            Command::Switch { slot } => {
                if slot == ally || slot >= self.team.len() {
                    return Err(GameError::NoSuchSlot);
                }
                if self.team[slot].is_tired() {
                    return Err(GameError::Tired);
                }
                let c = self.team.remove(slot);
                self.team.insert(0, c);
                let c = &self.team[0];
                events.push(Event::Switched {
                    species: c.species,
                    stage: c.stage,
                });
            }
            Command::Leave => {
                // Kept a moment: a tap by mistake can be undone.
                self.left = self.battle.clone();
                if let Some(b) = self.battle.take()
                    && b.wild_id != 0
                {
                    // It stays in the world, where it was.
                    self.spared = Some(b.wild_id);
                    self.wilds.push(Wild {
                        id: b.wild_id,
                        species: b.wild.species,
                        level: b.wild.level,
                        at: b.at,
                        place: world::region_at(b.at),
                        sex: b.wild.sex,
                    });
                }
                events.push(Event::Left);
                return Ok(());
            }
            _ => return Err(GameError::NotNow),
        }
        self.play_turn(ally_move, events);
        Ok(())
    }

    /// The moves of a turn: guarding first, then by speed. A wild creature that rests
    /// does not act.
    fn play_turn(&mut self, ally_move: Option<MoveId>, events: &mut Vec<Event>) {
        let start = events.len();
        let rival = self.battle.as_ref().is_some_and(|b| b.rival.is_some());
        let theirs = self.battle.as_ref().map_or(Side::Wild, Battle::side);
        self.play_turn_inner(ally_move, events);
        // Against someone, their creatures are told as theirs, not as wild ones.
        if rival {
            for e in &mut events[start..] {
                if let Event::Moved { side, .. }
                | Event::Tired { side, .. }
                | Event::Guarding { side, .. }
                | Event::Healed { side, .. } = e
                    && *side == Side::Wild
                {
                    *side = theirs;
                }
            }
        }
    }

    fn play_turn_inner(&mut self, ally_move: Option<MoveId>, events: &mut Vec<Event>) {
        let Some(ally) = self.lead() else { return };
        let terrain = self.terrain();
        let battle = self.battle.as_mut().expect("in battle");
        battle.turn += 1;
        // Who plays: the creature in front, and when the team plays together, every other
        // one that is not tired. The wild creature aims at one of them.
        let fighters: Vec<usize> = if battle.together {
            std::iter::once(ally)
                .chain(
                    self.team
                        .iter()
                        .enumerate()
                        .filter(|&(i, c)| i != ally && !c.is_tired())
                        .map(|(i, _)| i),
                )
                .collect()
        } else {
            vec![ally]
        };
        let aim = if fighters.len() > 1 {
            *self.rng.pick(&fighters).unwrap_or(&ally)
        } else {
            ally
        };
        let wild_move = if battle.resting {
            None
        } else {
            Some(choose_move(
                &battle.wild,
                &self.team[aim],
                battle.healed,
                &mut self.rng,
            ))
        };
        if wild_move.is_some_and(|m| matches!(move_def(m).kind, MoveKind::Heal { .. })) {
            battle.healed = true;
        }
        let priority =
            |m: Option<MoveId>| matches!(m.map(|m| move_def(m).kind), Some(MoveKind::Guard));
        let ally_first = priority(ally_move)
            || (!priority(wild_move) && self.team[ally].stats().speed >= battle.wild.stats().speed);
        let mut guard = [false, false];
        let order = if ally_first {
            [Side::Ally, Side::Wild]
        } else {
            [Side::Wild, Side::Ally]
        };
        for side in order {
            let mv = match side {
                Side::Ally => ally_move,
                Side::Wild | Side::Foe(_) | Side::Duel | Side::Boss => wild_move,
            };
            let Some(mv) = mv else { continue };
            let battle = self.battle.as_mut().expect("in battle");
            let mode = self.settings.mode();
            let (user, target) = match side {
                Side::Ally => (&mut self.team[ally], &mut battle.wild),
                Side::Wild | Side::Foe(_) | Side::Duel | Side::Boss => {
                    (&mut battle.wild, &mut self.team[aim])
                }
            };
            if user.is_tired() {
                continue;
            }
            match move_def(mv).kind {
                MoveKind::Guard => {
                    guard[usize::from(side != Side::Ally)] = true;
                    events.push(Event::Guarding {
                        side,
                        species: user.species,
                        stage: user.stage,
                    });
                }
                MoveKind::Heal { percent } => {
                    let amount = user.heal(user.max_hp() * percent / 100);
                    events.push(Event::Healed {
                        side,
                        species: user.species,
                        stage: user.stage,
                        amount,
                    });
                }
                MoveKind::Damage { power } => {
                    let other = match side {
                        Side::Ally => Side::Wild,
                        Side::Wild | Side::Foe(_) | Side::Duel | Side::Boss => Side::Ally,
                    };
                    let guarded = guard[usize::from(other != Side::Ally)];
                    let effect =
                        effectiveness_both(move_def(mv).element, target.element(), target.second());
                    let mut damage = damage(user, target, mv, power, effect, &mut self.rng)
                        * favoured(mv, terrain);
                    if guarded {
                        damage *= 0.5;
                    }
                    // Wild creatures play, they do not fight: their hits are softer, and
                    // even softer in gentle mode.
                    damage *= match (side, mode) {
                        (Side::Ally, _) => 1.0,
                        (Side::Wild, crate::settings::Mode::Gentle) => 0.4,
                        (Side::Wild, crate::settings::Mode::Normal) => 0.8,
                        (Side::Wild, crate::settings::Mode::Hard) => 1.0,
                        (Side::Foe(_) | Side::Duel | Side::Boss, crate::settings::Mode::Hard) => {
                            1.15
                        }
                        (Side::Foe(_) | Side::Duel | Side::Boss, _) => 1.0,
                    };
                    let damage = (damage.round() as u16).max(1).min(target.hp);
                    target.hp -= damage;
                    events.push(Event::Moved {
                        side,
                        species: user.species,
                        stage: user.stage,
                        mv,
                        damage,
                        effect,
                        guarded,
                        slot: if side == Side::Ally { ally } else { aim } as u8,
                        target: target.species,
                        target_stage: target.stage,
                        helper: false,
                    });
                    if target.is_tired() {
                        events.push(Event::Tired {
                            side: other,
                            species: target.species,
                            stage: target.stage,
                        });
                    }
                }
            }
        }
        // The others of the team play too, each with its strongest move.
        if ally_move.is_some() {
            for &helper in fighters.iter().filter(|&&f| f != ally) {
                let battle = self.battle.as_mut().expect("in battle");
                if battle.wild.is_tired() {
                    break;
                }
                // The one the wild creature tired out this turn sits it out.
                if self.team[helper].is_tired() {
                    continue;
                }
                let user = &self.team[helper];
                let mv = choose_move(user, &battle.wild, true, &mut self.rng);
                let MoveKind::Damage { power } = move_def(mv).kind else {
                    continue;
                };
                let effect = effectiveness_both(
                    move_def(mv).element,
                    battle.wild.element(),
                    battle.wild.second(),
                );
                // Helpers play a little more softly than the creature in front.
                let damage = damage(user, &battle.wild, mv, power, effect, &mut self.rng)
                    * favoured(mv, terrain)
                    * 0.7;
                let damage = (damage.round() as u16).max(1).min(battle.wild.hp);
                battle.wild.hp -= damage;
                events.push(Event::Moved {
                    side: Side::Ally,
                    species: user.species,
                    stage: user.stage,
                    mv,
                    damage,
                    effect,
                    guarded: false,
                    slot: helper as u8,
                    target: battle.wild.species,
                    target_stage: battle.wild.stage,
                    helper: true,
                });
                if battle.wild.is_tired() {
                    events.push(Event::Tired {
                        side: Side::Wild,
                        species: battle.wild.species,
                        stage: battle.wild.stage,
                    });
                }
            }
        }
        let battle = self.battle.as_mut().expect("in battle");
        // Against the rival: the next of his creatures, or the win.
        if battle.wild.is_tired()
            && let Some(rest) = battle.rival.as_mut()
        {
            let level = battle.wild.level;
            let duel = battle.duel;
            let guardian = battle.guardian;
            let who = match (duel, battle.foe) {
                (Some(_), _) => Side::Duel,
                (None, foe) => foe.unwrap_or(Side::Foe(crate::story::Speaker::Mael)),
            };
            let next = (!rest.is_empty()).then(|| rest.remove(0));
            match next {
                Some(c) => {
                    events.push(Event::RivalSends {
                        species: c.species,
                        stage: c.stage,
                        level: c.level,
                        who,
                        first: false,
                    });
                    battle.wild = c;
                    battle.healed = false;
                    if let (Some(_), Some(element)) = (guardian, self.terrain()) {
                        events.push(Event::Terrain { element });
                    }
                }
                None => {
                    self.battle = None;
                }
            }
            self.earn(battle_coins(level) * 2, events);
            for &f in &fighters {
                self.reward(f, level, events);
            }
            if self.battle.is_none() {
                match (duel, guardian) {
                    (Some(id), _) => self.duel_won(id, events),
                    (None, Some(land)) => self.guardian_calmed(land, events),
                    (None, None) => self.rival_beaten(events),
                }
            }
            return;
        }
        if battle.wild.is_tired() && !battle.resting {
            // Calmed, not defeated: it rests, and can now be befriended easily.
            battle.resting = true;
            let level = battle.wild.level;
            self.journal.calmed += 1;
            self.earn(battle_coins(level), events);
            for &f in &fighters {
                self.reward(f, level, events);
            }
        }
        if self.lead().is_none() {
            // Nothing is lost: back to the camp, everyone restored.
            self.battle = None;
            self.place = PlaceId::Camp;
            self.position = world::region(PlaceId::Camp).center;
            for c in &mut self.team {
                c.restore();
            }
            events.push(Event::AllTired);
            events.push(Event::Arrived {
                place: PlaceId::Camp,
                first_time: false,
            });
        }
    }

    /// Coins for the player.
    fn earn(&mut self, coins: u32, events: &mut Vec<Event>) {
        let coins = if self.settings.mode() == crate::settings::Mode::Hard {
            coins * 3 / 2
        } else {
            coins
        };
        if coins > 0 {
            self.coins = self.coins.saturating_add(coins);
            events.push(Event::Earned { coins });
        }
    }

    /// An opponent as the mode wants it: a few levels higher in hard mode.
    fn toughen(&self, c: Creature) -> Creature {
        if self.settings.mode() != crate::settings::Mode::Hard {
            return c;
        }
        let mut tough = Creature::new(c.species, c.level.saturating_add(hard_levels(c.level)));
        tough.stage = c.stage;
        tough.sex = c.sex;
        tough.restore();
        tough
    }

    /// The merchant `id`, if they are near.
    fn merchant(&self, id: u32) -> Result<crate::story::Npc, GameError> {
        if self.battle.is_some() {
            return Err(GameError::NotNow);
        }
        let npc = self
            .nearby_people()
            .into_iter()
            .find(|n| n.id == id)
            .ok_or(GameError::NotNeighbor)?;
        if !crate::story::is_merchant(&npc) {
            return Err(GameError::NotNow);
        }
        Ok(npc)
    }

    /// The merchant near, if there is one.
    /// Resting: always at a camp; in a town, a village or an arena too, as soon as a
    /// creature of the team is hurt (no walking all the way back to the camp, no button
    /// for nothing while crossing a village).
    pub fn can_rest(&self) -> bool {
        use crate::story::SettlementKind;
        if self.battle.is_some() {
            return false;
        }
        if place(self.place).camp {
            return true;
        }
        let hurt = self.team.iter().any(|c| c.hp < c.max_hp());
        hurt && crate::story::settlement_at(self.position).is_some_and(|s| {
            matches!(
                s.kind,
                SettlementKind::Town | SettlementKind::Village | SettlementKind::Arena
            )
        })
    }

    /// The creatures to meet and the things to pick up around (the nearest first).
    pub fn around_actions(&self) -> Vec<Command> {
        if self.battle.is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        if self.lead().is_some() {
            for w in self.nearby_wilds().into_iter().take(3) {
                out.push(Command::Approach { id: w.id });
            }
        }
        for l in self.nearby_loot().into_iter().take(2) {
            out.push(Command::PickUp { id: l.id });
        }
        out
    }

    /// The neighbouring places the player can walk to.
    pub fn go_actions(&self) -> Vec<Command> {
        if self.battle.is_some() {
            return Vec::new();
        }
        let near = self.nearby_people();
        // First the people whose favour is ready, when they are not right here.
        self.favors_asked()
            .into_iter()
            .filter(|(n, _, count, have)| have >= count && !near.iter().any(|p| p.id == n.id))
            .map(|(n, ..)| Command::Bring { id: n.id })
            .chain(
                self.heading()
                    .into_iter()
                    .map(|s| Command::Head { to: s.index }),
            )
            // The investigation of a great land, once one is begun.
            .chain(
                self.land_ahead()
                    .filter(|l| *l != Land::Origins || self.lands.len() > 1)
                    .filter(|l| self.land_far(*l))
                    .map(|to| Command::Land { to }),
            )
            // What happens in the world, the nearest.
            .chain(self.news_ahead().map(|t| Command::News { land: t.land }))
            // Berries ripe in the garden, far from it: one tap back.
            .chain((self.garden_ripe() && !self.at_garden()).then_some(Command::ToGarden))
            .chain(
                place(self.place)
                    .neighbors
                    .iter()
                    .filter(|to| self.is_open(**to))
                    .map(|to| Command::Go { to: *to }),
            )
            .collect()
    }

    /// Where the thing a button is about stands: the creature to meet, the item to pick
    /// up, the person to talk to or to bring something to, the village or the camp it
    /// walks to. The screen then says on which side it is (« à gauche »), for a player
    /// who tends to overlook one side.
    pub fn spot(&self, command: &Command) -> Option<Point> {
        match *command {
            Command::Approach { id } => self.wilds.iter().find(|w| w.id == id).map(|w| w.at),
            Command::PickUp { id } => self.loot.iter().find(|l| l.id == id).map(|l| l.at),
            Command::Talk { id } | Command::Buy { id, .. } => self
                .nearby_people()
                .into_iter()
                .find(|n| n.id == id)
                .map(|n| n.at),
            Command::Bring { id } => self
                .favors_asked()
                .into_iter()
                .find(|(n, ..)| n.id == id)
                .map(|(n, ..)| n.at),
            Command::Head { to } => self
                .heading()
                .into_iter()
                .find(|s| s.index == to)
                .map(|s| s.at),
            Command::Go { to } => Some(world::region(to).center),
            Command::Land { to } => self.land_step(to).map(|(_, at)| at),
            Command::News { land } => self.tidings.of(land).map(|t| t.at),
            Command::Observe { land, trace } => Some(crate::lands::Site::Trace(land, trace).at()),
            Command::Calm { land } => Some(land.def().heart),
            Command::Shelter => self.shelter().map(|s| s.at()),
            Command::ToQuest => self.quest_spot(),
            Command::Meet { id } => self.to_meet().filter(|n| n.id == id).map(|n| n.at),
            _ => None,
        }
    }

    /// Where the quest of the moment is done, for the quests of the camp and the water,
    /// while the player is not there yet: the nearest bank open (to fish), the garden
    /// (to plant, with a berry in the bag), the fire (to steep two berries).
    pub fn quest_spot(&self) -> Option<Point> {
        if self.battle.is_some() {
            return None;
        }
        let berries: u16 = SEEDS.iter().map(|i| self.count(*i)).sum();
        match self.quests.active()?.def().goal {
            Goal::Fish if self.lead().is_some() && !world::by_water(self.position) => FISHING_SPOTS
                .into_iter()
                .filter(|p| self.is_open(world::region_at(*p)))
                .min_by_key(|p| world::distance(self.position, *p)),
            Goal::Harvest if self.garden.is_empty() && berries > 0 && !self.at_garden() => {
                Some(GARDEN)
            }
            Goal::Brew if berries >= 2 && !self.at_fire() => Some(FIRE),
            _ => None,
        }
    }

    /// Where the quest of the moment leads, for the maps: the spot of [`Game::quest_spot`]
    /// (the water, the garden, the fire), the place a quest asks to visit, the person or
    /// the village with a favour or a duel left, the arena whose badge is still to win.
    pub fn quest_target(&self) -> Option<Point> {
        if let Some(p) = self.quest_spot() {
            return Some(p);
        }
        use crate::story::SettlementKind;
        let arena = |s: &crate::story::Settlement| s.kind == SettlementKind::Arena;
        match self.quests.active()?.def().goal {
            Goal::Visit(to) if self.place != to && self.is_open(to) => {
                Some(world::region(to).center)
            }
            // A favour or a duel of the villages: nothing while someone in reach waits
            // (their button is there), else the one who waits a few houses away, or the
            // nearest village with someone waiting.
            Goal::Favors(_) | Goal::Duels(_)
                if self.nearby_people().iter().any(|n| self.has_a_task(n)) =>
            {
                None
            }
            Goal::Favors(_) | Goal::Duels(_) => self
                .to_meet()
                .map(|n| n.at)
                .or_else(|| self.heading().into_iter().find(|s| !arena(s)).map(|s| s.at)),
            // A badge: the nearest arena not won yet.
            Goal::Badges(_) => self.heading().into_iter().find(arena).map(|s| s.at),
            Goal::Lands(_) | Goal::Guardians(_) => self
                .quest_land()
                .and_then(|l| self.land_step(l))
                .map(|(_, at)| at),
            _ => None,
        }
    }

    /// The next place on the way to the place a quest asks to visit (open places only,
    /// from one neighbour to the next): the summit from the lake goes by the cliffs.
    pub fn quest_way(&self) -> Option<PlaceId> {
        let Goal::Visit(to) = self.quests.active()?.def().goal else {
            return None;
        };
        if self.battle.is_some() || self.place == to || !self.is_open(to) {
            return None;
        }
        // Breadth first: each place reached remembers the first step that led to it.
        let mut seen = BTreeMap::from([(self.place, None::<PlaceId>)]);
        let mut queue = std::collections::VecDeque::from([self.place]);
        while let Some(at) = queue.pop_front() {
            for next in place(at).neighbors {
                if seen.contains_key(next) || !self.is_open(*next) {
                    continue;
                }
                let first = seen[&at].unwrap_or(*next);
                if *next == to {
                    return Some(first);
                }
                seen.insert(*next, Some(first));
                queue.push_back(*next);
            }
        }
        None
    }

    /// Where the quests of the villages lead, when not there already: the nearest village
    /// with a favour or a duel left, and the nearest arena whose champion is not beaten.
    pub fn heading(&self) -> Vec<crate::story::Settlement> {
        use crate::story::{SettlementKind, gives_favor, is_duelist, residents};
        // From the first quest of the villages on: before, the first steps stay simple.
        if self.battle.is_some() || !self.quests.reached(QuestId::HelpingHand) {
            return Vec::new();
        }
        let here = crate::story::settlement_at(self.position).map(|s| s.index);
        let nearest = |list: Vec<crate::story::Settlement>| {
            list.into_iter()
                .filter(|s| Some(s.index) != here)
                .min_by_key(|s| world::distance(self.position, s.at))
        };
        let villages: Vec<_> = crate::story::villages()
            .filter(|s| {
                residents(s).iter().any(|n| {
                    (gives_favor(n) && self.favor_open(n.id))
                        || (is_duelist(n) && !self.duels_won.contains(&n.id))
                })
            })
            .collect();
        // For the quest of the favours, someone not helped yet: helping the same person
        // again does not count (one finger helped the same villager three hundred times,
        // the quest never moving).
        let favors = matches!(
            self.quests.active().map(|q| q.def().goal),
            Some(Goal::Favors(_))
        );
        let new_face = |s: &crate::story::Settlement| {
            residents(s)
                .iter()
                .any(|n| gives_favor(n) && !self.helped.contains(&n.id))
        };
        let village = favors
            .then(|| nearest(villages.iter().filter(|s| new_face(s)).copied().collect()))
            .flatten()
            .or_else(|| nearest(villages));
        // In an arena whose badge is still to win: no other arena to head for, its
        // challengers are right here.
        let in_arena = crate::story::settlement_at(self.position)
            .is_some_and(|s| s.kind == SettlementKind::Arena && !self.badges.contains(&s.index));
        // The nearest first; none that near (the arenas around all won, far in the wild
        // lands), twice and four times as far: before, nothing led on, and the tour of the
        // arenas stopped at the fifth badge, the first button exploring for ever.
        let arena = (!in_arena).then(|| {
            [1, 2, 4].into_iter().find_map(|k| {
                nearest(
                    crate::story::settlements_near(self.position, ARENA_SEARCH * k)
                        .into_iter()
                        .filter(|s| {
                            s.kind == SettlementKind::Arena && !self.badges.contains(&s.index)
                        })
                        .collect(),
                )
            })
        });
        village.into_iter().chain(arena.flatten()).collect()
    }

    /// In the village the player stands in, for the quests of the villages: the nearest
    /// person whose favour is still to ask (or ready to give), or whose duel is still to
    /// win, when they stand out of reach. Arriving in a village, the one to see is often
    /// a few houses away: one tap leads to them.
    pub fn to_meet(&self) -> Option<crate::story::Npc> {
        use crate::story::{SettlementKind, residents};
        if self.battle.is_some() || !self.quests.reached(QuestId::HelpingHand) {
            return None;
        }
        let here = crate::story::settlement_at(self.position)
            .filter(|s| matches!(s.kind, SettlementKind::Town | SettlementKind::Village))?;
        let near = self.nearby_people();
        residents(&here)
            .into_iter()
            .filter(|n| !near.iter().any(|p| p.id == n.id) && self.has_a_task(n))
            .min_by_key(|n| world::distance(self.position, n.at))
    }

    /// Whether someone has something for the player now: a favour to ask (or ready to
    /// give, the bag holding what they asked for), a duel still to win, in a village or in
    /// an arena (its champion once its three challengers are beaten).
    pub fn has_a_task(&self, n: &crate::story::Npc) -> bool {
        use crate::story::{ARENA_CHAMPION, arena_rank, gives_favor, is_duelist};
        let ready = || {
            self.favors_asked()
                .iter()
                .any(|(p, _, count, have)| p.id == n.id && have >= count)
        };
        let to_beat = !self.duels_won.contains(&n.id) && self.lead().is_some();
        let arena =
            arena_rank(n).is_some_and(|rank| rank != ARENA_CHAMPION || self.arena_left(n.id) == 0);
        (gives_favor(n) && self.favor_open(n.id) && (!self.asked.contains(&n.id) || ready()))
            || (to_beat && (is_duelist(n) || arena))
    }

    /// The nearest place to rest, when a creature of the team has less than half its
    /// energy and the team cannot rest right here: a camp open to the player, a village or
    /// town, an arena.
    pub fn shelter(&self) -> Option<RestSpot> {
        use crate::story::SettlementKind;
        if self.battle.is_some() || self.can_rest() {
            return None;
        }
        let worn = self
            .team
            .iter()
            .any(|c| u32::from(c.hp) * 2 < u32::from(c.max_hp()));
        if !worn {
            return None;
        }
        let camps = PLACES
            .iter()
            .filter(|p| p.camp && self.is_open(p.id))
            .map(|p| RestSpot::Camp(p.id));
        let arenas = crate::story::settlements_near(self.position, ARENA_SEARCH)
            .into_iter()
            .filter(|s| s.kind == SettlementKind::Arena);
        let settlements = crate::story::villages()
            .chain(arenas)
            .map(RestSpot::Settlement);
        camps
            .chain(settlements)
            .min_by_key(|s| world::distance(self.position, s.at()))
    }

    pub fn merchant_near(&self) -> Option<crate::story::Npc> {
        if self.battle.is_some() {
            return None;
        }
        self.nearby_people()
            .into_iter()
            .find(crate::story::is_merchant)
    }

    /// Undo the last purchase, if the merchant is still near and the things still there.
    pub fn refund_action(&self) -> Option<Command> {
        let buy = self.last_buy?;
        let m = self.merchant_near().filter(|m| m.id == buy.merchant)?;
        (self.count(buy.item) >= buy.count).then_some(Command::Refund { id: m.id })
    }

    /// Undo the last sale, if the merchant is still near and the coins are still there.
    pub fn buy_back_action(&self) -> Option<Command> {
        let sale = self.last_sale?;
        let m = self.merchant_near().filter(|m| m.id == sale.merchant)?;
        (self.coins >= sale.coins).then_some(Command::BuyBack { id: m.id })
    }

    /// What can be sold to the merchant near: one of each thing of the bag.
    pub fn sell_actions(&self) -> Vec<Command> {
        let Some(m) = self.merchant_near() else {
            return Vec::new();
        };
        ItemId::ALL
            .into_iter()
            .filter(|i| self.count(*i) > 0)
            .flat_map(|item| {
                let one = Command::Sell {
                    id: m.id,
                    item,
                    all: false,
                };
                // Two or more: all at once too.
                let all = (self.count(item) > 1).then_some(Command::Sell {
                    id: m.id,
                    item,
                    all: true,
                });
                std::iter::once(one).chain(all)
            })
            .collect()
    }

    /// Experience and bond for the creature that played.
    fn reward(&mut self, slot: usize, wild_level: u16, events: &mut Vec<Event>) {
        let xp = 4 + u32::from(wild_level) * 3;
        events.push(Event::Calmed { xp });
        let c = &mut self.team[slot];
        let was_ready = c.can_evolve();
        c.add_bond(3);
        let growth = c.gain_xp(xp);
        for level in growth.levels {
            events.push(Event::LevelUp {
                species: c.species,
                stage: c.stage,
                level,
            });
        }
        for mv in growth.learned {
            events.push(Event::Learned {
                species: c.species,
                stage: c.stage,
                mv,
            });
        }
        if !was_ready && c.can_evolve() {
            events.push(Event::EvolutionReady {
                slot,
                species: c.species,
                stage: c.stage,
            });
        }
    }

    fn check_quests(&mut self, events: &mut Vec<Event>) {
        while let Some(quest) = self.quests.active() {
            let done = match quest.def().goal {
                Goal::Visit(p) => self.journal.visited.contains(&p),
                Goal::Befriend(None) => {
                    self.journal.befriended.len() > 1
                        || !self.refuge.is_empty()
                        || self.team.len() > 1
                }
                Goal::Befriend(Some(s)) => self.journal.befriended.contains(&s),
                Goal::Evolve => self.team.iter().chain(&self.refuge).any(|c| c.stage > 0),
                Goal::Calm(n) => self.journal.calmed >= n,
                Goal::Journal(n) => self.journal.befriended.len() >= n,
                Goal::Favors(n) => self.helped.len() >= n,
                Goal::Duels(n) => self.duels_won.len() >= n,
                Goal::Badges(n) => self.badges.len() >= n,
                Goal::Lands(n) => self.lands.len() >= n,
                Goal::Guardians(n) => self.guardians_calmed() >= n,
                Goal::Fish => self.journal.fished > 0,
                Goal::Harvest => self.journal.harvested > 0,
                Goal::Brew => self.journal.brewed > 0,
            };
            if !done {
                break;
            }
            self.quests.done += 1;
            events.push(Event::QuestCompleted { quest });
            self.earn(QUEST_COINS, events);
            for (item, count) in quest.def().reward {
                self.add_item(*item, *count);
                events.push(Event::Gained {
                    item: *item,
                    count: *count,
                });
            }
            let mut opened: Vec<Zone> = PLACES
                .iter()
                .filter(|p| p.requires == Some(quest))
                .map(|p| p.zone)
                .collect();
            opened.dedup();
            for zone in opened {
                events.push(Event::PathOpened { zone });
            }
            if let Some(next) = self.quests.active() {
                events.push(Event::QuestStarted { quest: next });
            }
        }
    }

    /// Whether the path to a place is open (its quest is completed).
    pub fn is_open(&self, to: PlaceId) -> bool {
        place(to)
            .requires
            .is_none_or(|q| self.quests.completed().any(|done| done == q))
    }

    /// What can be done with a creature of the team, at any time: move it up, down or to
    /// the front, or (outside battles) send it to the refuge.
    pub fn team_actions(&self, slot: usize) -> Vec<Command> {
        let mut out = Vec::new();
        if slot >= self.team.len() {
            return out;
        }
        // Just evolved: undoing it, on its card too.
        if self.unevolve.as_ref().is_some_and(|(at, _)| *at == slot) {
            out.push(Command::Unevolve { slot });
        }
        // Ready to evolve: on its card (the bar offers one creature at a time).
        if self.battle.is_none() && self.team[slot].can_evolve() {
            out.push(Command::Evolve { slot });
        }
        if slot >= 2 {
            out.push(Command::Reorder { from: slot, to: 0 });
        }
        if slot >= 1 {
            out.push(Command::Reorder {
                from: slot,
                to: slot - 1,
            });
        }
        if slot + 1 < self.team.len() {
            out.push(Command::Reorder {
                from: slot,
                to: slot + 1,
            });
        }
        if self.battle.is_none()
            && self.count(ItemId::AwakeningSeed) > 0
            && self.team[slot].level < crate::data::MAX_LEVEL
        {
            out.push(Command::UseItem {
                item: ItemId::AwakeningSeed,
                slot,
            });
        }
        // Outside battles, every tea for a hurt creature (the bar of buttons offers only
        // the one that fits best, see [`Game::best_tea`]).
        if self.battle.is_none() && self.team[slot].hp < self.team[slot].max_hp() {
            for tea in ItemId::ALL
                .into_iter()
                .filter(|i| i.heal().is_some() && self.count(*i) > 0)
            {
                out.push(Command::UseItem { item: tea, slot });
            }
        }
        if self.battle.is_none() {
            out.push(Command::Stow {
                slot,
                stowed: !self.team[slot].stowed,
            });
        }
        if self.battle.is_none() && self.team.len() > 1 {
            out.push(Command::ToRefuge { slot });
        }
        out
    }

    /// What can be done with a creature of the refuge: outside battles, bring it back.
    pub fn refuge_actions(&self, index: usize) -> Vec<Command> {
        if self.battle.is_none() && index < self.refuge.len() && self.team.len() < TEAM_SIZE {
            vec![Command::FromRefuge { index }]
        } else {
            Vec::new()
        }
    }

    /// Every species of the game, and what the player knows of it.
    pub fn bestiary(&self) -> Vec<BestiaryEntry> {
        SpeciesId::ALL
            .into_iter()
            .map(|species| {
                let owned: Vec<&Creature> = self
                    .team
                    .iter()
                    .chain(&self.refuge)
                    .filter(|c| c.species == species)
                    .collect();
                BestiaryEntry {
                    species,
                    seen: self.journal.seen.contains(&species),
                    befriended: self.journal.befriended.contains(&species),
                    owned: owned.len(),
                    best_stage: owned.iter().map(|c| c.stage).max().unwrap_or(0),
                }
            })
            .collect()
    }

    /// Every command that makes sense now: the buttons the engine shows. While scanning,
    /// the last one opens the scanning settings (and, once open, only they are shown).
    pub fn actions(&self) -> Vec<Command> {
        if !self.settings.scan {
            return self.game_actions();
        }
        if self.scan_menu {
            return match self.scan_page {
                None => self.scan_actions(),
                Some(ScanPage::All) => crate::settings::SettingKey::ALL
                    .into_iter()
                    .filter(|k| *k != crate::settings::SettingKey::Character)
                    .map(|key| Command::ScanSettings { key: Some(key) })
                    .chain([Command::ScanMenu { open: true }])
                    .collect(),
                // Scanning turned off from its own setting: asked first too.
                Some(ScanPage::One { key }) => self
                    .settings
                    .choices(key)
                    .into_iter()
                    .map(|c| {
                        if c.settings.scan {
                            Command::Settings {
                                settings: c.settings,
                            }
                        } else {
                            Command::ScanStop
                        }
                    })
                    .chain([Command::ScanSettings { key: None }])
                    .collect(),
                Some(ScanPage::Stop) => vec![Command::ScanMenu { open: true }, Command::ScanStop],
            };
        }
        let mut out = self.game_actions();
        out.push(Command::ScanMenu { open: true });
        out
    }

    /// The scanning settings: the other speeds (slower first) and step by step, stopping,
    /// and back. Step by step, only going on by itself again (at the usual speed).
    fn scan_actions(&self) -> Vec<Command> {
        use crate::settings::{SCAN_SPEEDS, SCAN_STEP};
        let now = self.settings.scan_ms;
        let mut out: Vec<Command> = if self.settings.scan_step() {
            vec![Command::ScanSpeed {
                ms: SCAN_SPEEDS[1],
                slower: false,
            }]
        } else {
            SCAN_SPEEDS
                .into_iter()
                .filter(|ms| *ms != now)
                .map(|ms| Command::ScanSpeed {
                    ms,
                    slower: ms > now,
                })
                .chain([Command::ScanSpeed {
                    ms: SCAN_STEP,
                    slower: false,
                }])
                .collect()
        };
        out.push(Command::ScanVoice {
            on: !self.settings.read_aloud,
        });
        out.push(Command::ScanSettings { key: None });
        out.push(Command::ScanStop);
        out.push(Command::ScanMenu { open: false });
        out
    }

    /// The buttons of the game itself.
    fn game_actions(&self) -> Vec<Command> {
        let mut out = Vec::new();
        if let Some(battle) = &self.battle {
            let Some(ally) = self.lead() else { return out };
            if self.switching {
                out.extend(self.switch_actions());
                out.push(Command::SwitchMenu { open: false });
                return out;
            }
            if !battle.resting {
                // The strongest move against the creature in front comes first: the first
                // lit while scanning, the first under the thumb. Ties keep their order.
                let user = &self.team[ally];
                let mut slots: Vec<usize> = (0..user.moves.len()).collect();
                slots.sort_by(|a, b| {
                    let strength = |slot: usize| {
                        move_strength(user, &battle.wild, user.moves[slot])
                            * favoured(user.moves[slot], self.terrain())
                    };
                    strength(*b).total_cmp(&strength(*a))
                });
                out.extend(slots.into_iter().map(|slot| Command::Fight { slot }));
                // Or the whole battle in one tap.
                out.push(Command::FightOn);
            }
            // The rival's creatures are his friends: no reaching out to them.
            if battle.rival.is_none() {
                // The creature resting: the hand held out until it comes, in one tap, first
                // (the same as tapping again and again, no berry spent); one hand at a time
                // just after.
                if battle.resting {
                    out.push(Command::BefriendOn);
                }
                out.push(Command::Befriend { item: None });
                for berry in ItemId::ALL
                    .into_iter()
                    .filter(|i| i.is_berry() && self.count(*i) > 0)
                {
                    out.push(Command::Befriend { item: Some(berry) });
                }
            }
            // The tea that fits the creature in front: the smallest that heals it fully, or
            // else the strongest (one button, not one per tea).
            if let Some(tea) = self.best_tea(ally) {
                out.push(Command::UseItem {
                    item: tea,
                    slot: ally,
                });
            }
            if self.team.iter().filter(|c| !c.is_tired()).count() > 1 {
                out.push(Command::Together {
                    on: !battle.together,
                });
            }
            // The creatures to send in: behind one button when there are several.
            let switches = self.switch_actions();
            if switches.len() >= TRAVEL_MENU {
                out.push(Command::SwitchMenu { open: true });
            } else {
                out.extend(switches);
            }
            out.push(Command::Leave);
            return out;
        }
        // A battle just left, or a sale just made: it can be undone, first of all.
        if self.left.is_some() && self.lead().is_some() {
            out.push(Command::BackToBattle);
        }
        out.extend(self.buy_back_action());
        // Except what a favour asked for, bought on purpose: its undo waits further down
        // (first, buying then undoing went on for ever under one finger).
        let refund = self.refund_action();
        let for_favor = self.last_buy.is_some_and(|b| {
            self.favors_asked()
                .iter()
                .any(|(_, item, count, have)| *item == b.item && have <= count)
        });
        if !for_favor {
            out.extend(refund.clone());
        }
        // The shop open: what the coins can buy, and the way out; nothing else to look
        // through (selling is in the bag).
        if let Some(m) = self.merchant_near()
            && self.shop == Some(m.id)
        {
            // What a favour still needs comes first.
            let needed: Vec<ItemId> = self
                .favors_asked()
                .into_iter()
                .filter(|(_, _, count, have)| have < count)
                .map(|(_, item, ..)| item)
                .collect();
            let mut items = ItemId::FOR_SALE;
            items.sort_by_key(|i| !needed.contains(i));
            for item in items {
                if self.coins >= item.price() {
                    out.push(Command::Buy { id: m.id, item });
                }
            }
            if for_favor {
                out.extend(refund);
            }
            out.push(Command::CloseShop);
            return out;
        }
        // The prologue, then a question of the story: nothing else to look through.
        if let Some(choosing) = self.story.choosing {
            if choosing.weighed.is_some() {
                return vec![Command::Decide, Command::Reconsider];
            }
            out.extend(
                self.answers(choosing.choice)
                    .into_iter()
                    .map(|option| Command::Choose { option }),
            );
            if self.story.prologue == crate::story::Prologue::Done {
                out.push(Command::Reconsider);
            }
            return out;
        }
        if self.story.prologue != crate::story::Prologue::Done {
            let sign = self.story.prologue == crate::story::Prologue::Sign && self.by_the_sign();
            return vec![if sign {
                Command::TouchSign
            } else {
                Command::Follow
            }];
        }
        // The places to walk to, alone with the way back.
        if self.travel {
            out.extend(self.go_actions());
            out.push(Command::Travel { open: false });
            return out;
        }
        if self.around {
            out.extend(self.around_actions());
            out.push(Command::Around { open: false });
            return out;
        }
        // The story, when it can go on now: before exploring, or a player who only taps the
        // first button explores for ever and never meets the next person of the story.
        let story = self.story_action();
        let ready = self.story_ready();
        // Resting, only when it gives energy back: at a camp too, no button for nothing
        // (the first button under the thumb, at the start, did nothing). Or the way to the
        // nearest shelter.
        let rest = if self.can_rest() && self.team.iter().any(|c| c.hp < c.max_hp()) {
            Some(Command::Rest)
        } else {
            self.shelter().map(|_| Command::Shelter)
        };
        // A creature at less than half its energy: resting comes before everything, the
        // story, the duels, exploring. Before, more than half the battles of a player who
        // only taps the first button began worn out, and nearly all the battles lost.
        let worn = self.worn();
        if worn {
            out.extend(rest.clone());
        }
        if ready {
            out.extend(story.clone());
        } else {
            out.extend(self.story_need_action());
        }
        // Where what does the quest of the moment goes (see the end).
        let quest_at = out.len();
        if self.nearby_wilds().is_empty()
            && let Some(go) = self.training_go()
        {
            out.push(go);
        }
        if (!self.nearby_wilds().is_empty() || !self.nearby_loot().is_empty())
            && self.lead().is_some()
        {
            out.push(Command::Explore);
        }
        if !worn {
            out.extend(rest);
        }
        if !ready {
            out.extend(story);
        }
        // An investigation: what is done right here (a trace, the guardian).
        out.extend(self.site_action());
        // The quest of the moment is done somewhere else: one tap leads there.
        if self.quest_spot().is_some() {
            out.push(Command::ToQuest);
        }
        // Someone of this village has a favour or a duel for the player, a few houses
        // away: one tap leads to them.
        if let Some(n) = self.to_meet() {
            out.push(Command::Meet { id: n.id });
        }
        let goes = self.go_actions();
        match self.quests.active().map(|q| q.def().goal) {
            // A species to befriend: look for it where it lives.
            Some(Goal::Befriend(Some(species)))
                if self.lead().is_some()
                    && !lives_at(self, species, self.position)
                    && !out.contains(&Command::Seek { species }) =>
            {
                out.push(Command::Seek { species });
            }
            _ => {}
        }
        // While the places are behind « Voyager », the way the quest of the moment goes
        // stays out: the next place on the way, the garden, the village or the arena.
        if goes.len() >= TRAVEL_MENU
            && let Some(way) = goes.iter().find(|c| self.serves_quest(c))
            && !out.contains(way)
        {
            out.push(way.clone());
        }
        // The quest of the lands: one tap leads to the next one.
        if let Some(to) = self.quest_land() {
            let go = Command::Land { to };
            if self.land_far(to) && !out.contains(&go) {
                out.push(go);
            }
        }
        // Several places to walk to: behind one button.
        if goes.len() >= TRAVEL_MENU {
            out.push(Command::Travel { open: true });
        } else {
            for go in goes {
                if !out.contains(&go) {
                    out.push(go);
                }
            }
        }
        // One creature ready to evolve at a time (the first of the team): the others wait
        // on their card, the bar stays short (a whole team ready made seven buttons).
        if let Some(slot) = self.team.iter().position(|c| c.can_evolve()) {
            out.push(Command::Evolve { slot });
        }
        if !self.petted && !self.team.is_empty() {
            out.push(Command::Pet { slot: 0 });
        }
        // In deep water: dive. By the water: fish.
        if self.lead().is_some() && world::deep_water(self.position) {
            out.push(Command::Dive);
        }
        if self.can_fish() {
            out.push(Command::Fish);
        }
        // By the garden of the camp: pick what is ripe, plant a berry where there is room.
        if self.at_garden() && self.garden.iter().any(|p| p.ripe(self.walked)) {
            out.push(Command::Harvest);
        }
        if let Some(item) = self.seed_to_plant() {
            out.push(Command::Plant { item });
        }
        // By the fire: steep berries into a tea.
        if let Some(item) = self.tea_to_brew() {
            out.push(Command::Brew { item });
        }
        // Riding: get off, or change to the next mount found; on foot, get on the last
        // one. A mount waiting right here: take it.
        match self.riding {
            Some(m) => {
                out.push(Command::GetOff);
                if let Some(next) = self.next_mount(m) {
                    out.push(Command::Ride { mount: next });
                }
            }
            None if !world::deep_water(self.position) => {
                out.push(Command::Ride { mount: self.mount });
            }
            None => {}
        }
        if let Some(m) = self.parked_near()
            && !world::deep_water(self.position)
        {
            out.push(Command::Ride { mount: m });
        }
        // The people around: talk with them. The people of the story and those with a
        // favour or a duel for the player always have their button (three at most), then
        // the nearest, two buttons at least.
        let mut people = self.nearby_people();
        people.retain(|n| !self.warden_waits(n));
        people.sort_by_key(|n| {
            !(matches!(n.role, crate::story::Role::Story(_)) || self.has_a_task(n))
        });
        let wanted = people
            .iter()
            .filter(|n| matches!(n.role, crate::story::Role::Story(_)) || self.has_a_task(n))
            .count();
        // The person of the story already first counts among them.
        let placed = people
            .iter()
            .filter(|n| out.contains(&Command::Talk { id: n.id }))
            .count();
        people.retain(|n| !out.contains(&Command::Talk { id: n.id }));
        // A whole team tired: no duel to start, no button for it.
        if self.lead().is_none() {
            people
                .retain(|n| !crate::story::is_duelist(n) && crate::story::arena_rank(n).is_none());
        }
        for n in people
            .into_iter()
            .take(wanted.clamp(2, 3).saturating_sub(placed))
        {
            out.push(Command::Talk { id: n.id });
        }
        // The warden of the land, when they have something to say.
        if let Some(n) = self.nearby_people().iter().find(|n| self.warden_waits(n))
            && !out.contains(&Command::Talk { id: n.id })
        {
            out.push(Command::Talk { id: n.id });
        }
        // The merchant near is always offered: their shop holds what there is to buy.
        if let Some(m) = self.merchant_near()
            && !out.contains(&Command::Talk { id: m.id })
        {
            out.push(Command::Talk { id: m.id });
        }
        // A favour still waits for something the merchant sells: one tap buys it, no
        // shop to open and look through.
        if let Some(m) = self.merchant_near() {
            let mut needed: Vec<ItemId> = self
                .favors_asked()
                .into_iter()
                .filter(|(_, it, count, have)| {
                    have < count && ItemId::FOR_SALE.contains(it) && self.coins >= it.price()
                })
                .map(|(_, it, ..)| it)
                .collect();
            needed.dedup();
            out.extend(
                needed
                    .into_iter()
                    .map(|item| Command::Buy { id: m.id, item }),
            );
        }
        // The creatures and things around: behind one button when there are several.
        let around = self.around_actions();
        if around.len() >= TRAVEL_MENU {
            out.push(Command::Around { open: true });
        } else {
            out.extend(around);
        }
        if self.count(ItemId::AwakeningSeed) > 0
            && let Some(lead) = self.lead()
            && self.team[lead].level < crate::data::MAX_LEVEL
        {
            out.push(Command::UseItem {
                item: ItemId::AwakeningSeed,
                slot: lead,
            });
        }
        // One tea, the one that fits, for the creature with the least energy left: fewer
        // buttons to go through (each creature's card offers every tea).
        if let Some((slot, tea)) = (0..self.team.len())
            .filter_map(|slot| self.best_tea(slot).map(|tea| (slot, tea)))
            .min_by_key(|(slot, _)| {
                let c = &self.team[*slot];
                u32::from(c.hp) * 1000 / u32::from(c.max_hp()).max(1)
            })
        {
            out.push(Command::UseItem { item: tea, slot });
        }
        if for_favor {
            out.extend(refund);
        }
        // What does the quest of the moment goes right after the story, when the story can
        // go on, before exploring or walking on: a player who only taps the first button
        // explored for ever and never fished, gardened or helped anyone.
        if let Some(at) = out.iter().position(|c| self.serves_quest(c))
            && at > quest_at
        {
            let c = out.remove(at);
            out.insert(quest_at, c);
        }
        // An evolution just made: undoing it, second (first, one finger evolving for the
        // story would undo it and evolve again for ever).
        if let Some((slot, _)) = &self.unevolve {
            out.insert(1.min(out.len()), Command::Unevolve { slot: *slot });
        }
        // The same for a tea or a seed just given.
        if let Some((slot, ..)) = &self.unuse {
            out.insert(1.min(out.len()), Command::UndoItem { slot: *slot });
        }
        out
    }

    /// Whether this button does the quest of the moment (or leads to where it is done).
    fn serves_quest(&self, command: &Command) -> bool {
        let Some(goal) = self.quests.active().map(|q| q.def().goal) else {
            return false;
        };
        match (goal, command) {
            (Goal::Fish, Command::Fish | Command::ToQuest)
            | (Goal::Harvest, Command::Harvest | Command::Plant { .. } | Command::ToQuest)
            | (Goal::Harvest, Command::ToGarden)
            | (Goal::Brew, Command::Brew { .. } | Command::ToQuest)
            | (Goal::Evolve, Command::Evolve { .. })
            | (Goal::Favors(_) | Goal::Duels(_), Command::Meet { .. } | Command::Bring { .. }) => {
                true
            }
            (Goal::Befriend(Some(species)), Command::Seek { species: s }) => species == *s,
            (Goal::Lands(_), Command::Land { to }) => self.quest_land() == Some(*to),
            (Goal::Guardians(_), Command::Land { to }) => self.quest_land() == Some(*to),
            (Goal::Guardians(_), Command::Observe { .. } | Command::Calm { .. }) => true,
            (Goal::Guardians(_), Command::Talk { id }) => self
                .nearby_people()
                .iter()
                .any(|n| n.id == *id && self.warden_waits(n)),
            // What a favour asked for, sold right here, and the bag is short of it: before,
            // the merchant waited down the bar while the first button went exploring and
            // coming back to the village for ever.
            (Goal::Favors(_), Command::Buy { item, .. }) => self
                .favors_asked()
                .iter()
                .any(|(_, wanted, count, have)| wanted == item && have < count),
            (Goal::Visit(_), Command::Go { to }) => self.quest_way() == Some(*to),
            // The village (or the arena) to head for, and the person there; no other village
            // while someone here waits (as on the maps, see [`Game::quest_target`]).
            (Goal::Favors(_) | Goal::Duels(_) | Goal::Badges(_), Command::Head { to }) => {
                if self.to_meet().is_some()
                    || self.nearby_people().iter().any(|n| self.has_a_task(n))
                {
                    return false;
                }
                let arena = self
                    .heading()
                    .into_iter()
                    .find(|s| s.index == *to)
                    .is_some_and(|s| s.kind == crate::story::SettlementKind::Arena);
                arena == matches!(goal, Goal::Badges(_))
            }
            (Goal::Favors(_) | Goal::Duels(_) | Goal::Badges(_), Command::Talk { id }) => self
                .nearby_people()
                .iter()
                .find(|n| n.id == *id)
                .is_some_and(|n| {
                    use crate::story::{arena_rank, gives_favor, is_duelist};
                    self.has_a_task(n)
                        && match goal {
                            Goal::Favors(_) => gives_favor(n) && !self.helped.contains(&n.id),
                            Goal::Duels(_) => is_duelist(n) || arena_rank(n).is_some(),
                            _ => arena_rank(n).is_some(),
                        }
                }),
            _ => false,
        }
    }

    /// In a battle, the creatures that can be sent in instead of the one in front.
    pub fn switch_actions(&self) -> Vec<Command> {
        let Some(ally) = self.lead().filter(|_| self.battle.is_some()) else {
            return Vec::new();
        };
        (0..self.team.len())
            .filter(|slot| *slot != ally && !self.team[*slot].is_tired())
            .map(|slot| Command::Switch { slot })
            .collect()
    }

    /// The tea that fits a hurt creature: the smallest that heals it fully, or else the
    /// strongest there is. None when it is not hurt or there is no tea.
    pub fn best_tea(&self, slot: usize) -> Option<ItemId> {
        let c = self.team.get(slot)?;
        let missing = c.max_hp().checked_sub(c.hp).filter(|m| *m > 0)?;
        let mut teas: Vec<(u16, ItemId)> = ItemId::ALL
            .into_iter()
            .filter(|i| self.count(*i) > 0)
            .filter_map(|i| i.heal().map(|h| (h, i)))
            .collect();
        teas.sort();
        teas.iter()
            .find(|(heal, _)| *heal >= missing)
            .or(teas.last())
            .map(|(_, tea)| *tea)
    }

    /// The whole game as JSON, to keep on the device.
    pub fn save(&self) -> String {
        serde_json::to_string(&SaveFile {
            version: SAVE_VERSION,
            game: self.clone(),
        })
        .expect("a game always serializes")
    }

    /// A game saved by [`Game::save`].
    pub fn load(json: &str) -> Result<Game, LoadError> {
        let file: SaveFile =
            serde_json::from_str(json).map_err(|e| LoadError::Invalid(e.to_string()))?;
        if file.version > SAVE_VERSION {
            return Err(LoadError::TooNew(file.version));
        }
        let mut game = file.game;
        game.settings = game.settings.sanitized();
        // Older saves: every creature gets its sex; one whose species has changed (the first
        // version had others) keeps no more energy than it can hold.
        let mut all: Vec<&mut Creature> =
            game.team.iter_mut().chain(game.refuge.iter_mut()).collect();
        if let Some(b) = game.battle.as_mut() {
            all.push(&mut b.wild);
        }
        for c in all {
            c.hp = c.hp.min(c.max_hp());
            c.refit();
            if c.sex.is_none() {
                c.sex = Some(crate::creature::Sex::of(c.species, game.rng.unit()));
            }
        }
        game.story = game.story.upgraded();
        // The great lands: the first one, and the one the player stands in.
        game.lands.entry(Land::Origins).or_default();
        let here = land_at(game.position);
        game.lands.entry(here).or_default();
        if game.team.is_empty() {
            return Err(LoadError::Invalid("no creature in the team".into()));
        }
        Ok(game)
    }
}

/// 2 since the 151 species: a game of the first version is brought to it when it is loaded
/// (see [`SpeciesId`]).
pub const SAVE_VERSION: u32 = 2;

/// The longest walk of one command (decimetres).
pub const STEP: i32 = 800;

/// The chapter at the foot of the Great Koru, where those the player has helped come.
const ALLIES_CHAPTER: u8 = 17;

/// How far before the person of the story [`Command::Follow`] stops (decimetres).
pub const FOLLOW_STOP: i32 = 60;

/// How far "Travel" looks for an arena not won yet (decimetres): about three cells of the
/// wild lands, then twice and four times as far when none is that near.
pub const ARENA_SEARCH: i32 = 16_000;

/// Walking (or riding) this close to a wild creature, in decimetres, bumps into it: it
/// wants to play.
pub const BUMP: i32 = 18;

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    game: Game,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadError {
    Invalid(String),
    TooNew(u32),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Invalid(e) => write!(f, "invalid save: {e}"),
            LoadError::TooNew(v) => write!(f, "save version {v} is newer than this game"),
        }
    }
}

impl std::error::Error for LoadError {}

/// How much the ground helps a move.
pub fn favoured(mv: MoveId, terrain: Option<crate::data::Element>) -> f64 {
    if terrain.is_some() && move_def(mv).element == terrain {
        crate::lands::TERRAIN
    } else {
        1.0
    }
}

/// The energy a move takes away, before guarding.
fn damage(
    user: &Creature,
    target: &Creature,
    mv: MoveId,
    power: u16,
    effect: Effect,
    rng: &mut Rng,
) -> f64 {
    let attack = f64::from(user.stats().attack);
    let defense = f64::from(target.stats().defense).max(1.0);
    let level = f64::from(user.level);
    let base = ((2.0 * level / 5.0 + 2.0) * f64::from(power) * attack / defense) / 50.0 + 2.0;
    // A move of the creature's own element is a little stronger.
    let same = if move_def(mv).element == Some(user.element()) {
        1.2
    } else {
        1.0
    };
    base * same * effect.multiplier() * (0.9 + rng.unit() * 0.1)
}

/// How hard a move hits this creature, before the stats and the luck: 0 for a move that
/// does not hit.
fn move_strength(user: &Creature, target: &Creature, mv: MoveId) -> f64 {
    let MoveKind::Damage { power } = move_def(mv).kind else {
        return 0.0;
    };
    let same = if move_def(mv).element == Some(user.element()) {
        1.2
    } else {
        1.0
    };
    let effect = effectiveness_both(move_def(mv).element, target.element(), target.second());
    f64::from(power) * same * effect.multiplier()
}

/// The wild creature's choice: its best move most of the time, a heal when tired.
fn choose_move(wild: &Creature, target: &Creature, healed: bool, rng: &mut Rng) -> MoveId {
    let low = !healed && wild.hp * 3 < wild.max_hp();
    if low
        && rng.chance(0.5)
        && let Some(heal) = wild
            .moves
            .iter()
            .find(|m| matches!(move_def(**m).kind, MoveKind::Heal { .. }))
    {
        return *heal;
    }
    let attacks: Vec<MoveId> = wild
        .moves
        .iter()
        .copied()
        .filter(|m| !matches!(move_def(*m).kind, MoveKind::Heal { .. }) || !healed)
        .collect();
    if rng.chance(0.25) {
        return *rng.pick(&attacks).expect("a creature can always bump");
    }
    *wild
        .moves
        .iter()
        .max_by_key(|m| match move_def(**m).kind {
            MoveKind::Damage { power } => {
                (f64::from(power)
                    * effectiveness_both(move_def(**m).element, target.element(), target.second())
                        .multiplier()) as u32
            }
            _ => 0,
        })
        .expect("a creature has moves")
}

/// Where a species can be met, as the wild comes out: the places of the valley that hold
/// it, its great lands, the water when it is of the water (fishing, diving, the rain), and
/// how rare it is (rare ones come out more under a rainbow, legendary ones only very far
/// from the camp, deep under the water, or once the guardian of their land is calm).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Habitat {
    pub places: Vec<PlaceId>,
    pub lands: Vec<Land>,
    pub water: bool,
    pub rarity: crate::data::Rarity,
}

/// Where `species` lives (see [`Habitat`]): nowhere for the companion, one of a kind.
pub fn habitat(species: SpeciesId) -> Habitat {
    let d = species.def();
    let of = |e: crate::data::Element| d.element == e || d.second == Some(e);
    let kin = crate::kin::kin(species);
    let places = crate::data::PLACES
        .iter()
        .filter(|p| !p.wild.is_empty())
        .filter(|p| kin.homes.contains(&p.id))
        .map(|p| p.id)
        .collect();
    Habitat {
        places,
        lands: kin.lands.clone(),
        water: of(crate::data::Element::Water),
        rarity: d.rarity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_knows_where_its_thing_stands() {
        let game = Game::new(7);
        let mut seen = 0;
        for c in game
            .actions()
            .into_iter()
            .chain(game.around_actions())
            .chain(game.go_actions())
        {
            match c {
                Command::Approach { id } => {
                    let w = game.wilds.iter().find(|w| w.id == id).unwrap();
                    assert_eq!(game.spot(&c), Some(w.at));
                    seen += 1;
                }
                Command::PickUp { id } => {
                    let l = game.loot.iter().find(|l| l.id == id).unwrap();
                    assert_eq!(game.spot(&c), Some(l.at));
                    seen += 1;
                }
                Command::Talk { id } => {
                    assert!(game.spot(&c).is_some(), "{id}");
                    seen += 1;
                }
                Command::Go { to } => {
                    assert_eq!(game.spot(&c), Some(world::region(to).center));
                    seen += 1;
                }
                _ => {}
            }
        }
        assert!(seen > 0);
        // Not about a thing in the world: no side to say.
        assert_eq!(game.spot(&Command::Explore), None);
        assert_eq!(game.spot(&Command::Rest), None);
        assert_eq!(game.spot(&Command::Approach { id: u32::MAX }), None);
    }

    #[test]
    fn the_bestiary_has_a_shelf_for_each_kind_of_species() {
        let mut game = Game::new(7);
        let nerion = SpeciesId::NERION;
        game.journal.seen.insert(nerion);
        let entries = game.bestiary();
        let count = |s: Shelf| entries.iter().filter(|e| s.keeps(e)).count();
        // Each species on exactly one of the three shelves, all of them on the first.
        assert_eq!(count(Shelf::All), SpeciesId::ALL.len());
        assert_eq!(
            count(Shelf::Friends) + count(Shelf::Seen) + count(Shelf::Unknown),
            SpeciesId::ALL.len()
        );
        assert!(count(Shelf::Friends) >= 1, "the first friend");
        let seen = entries.iter().find(|e| e.species == nerion).unwrap();
        assert!(Shelf::Seen.keeps(seen) || Shelf::Friends.keeps(seen));
        assert!(!Shelf::Unknown.keeps(seen));
        assert!(count(Shelf::Unknown) > 140);
        // « 🔊 Écouter »: who it is and where it lives, without pictures; a silhouette
        // keeps its name to itself.
        let koruval = entries.iter().find(|e| e.befriended).unwrap();
        let said = crate::text::beast_spoken(koruval, crate::text::Lang::Fr);
        assert!(said.starts_with("Koruval. Végétal"), "{said}");
        assert!(said.contains("Compagnon unique"), "{said}");
        let other = entries.iter().find(|e| e.species == nerion).unwrap();
        let where_to = crate::text::beast_spoken(other, crate::text::Lang::Fr);
        assert!(where_to.contains("Où la trouver"), "{where_to}");
        assert!(
            said.chars()
                .all(|c| c.is_alphanumeric() || " .,;:!?'’«»()-–—…\u{a0}".contains(c)),
            "{said}"
        );
        // What to do now: the story, then the quest.
        let said = crate::text::goals_spoken(&game, crate::text::Lang::Fr);
        assert!(said.contains("Parle à Mamie Aroha"), "{said}");
        assert!(
            said.contains("Premiers pas. Va jusqu'à la prairie"),
            "{said}"
        );
        // The bag too: the name, how many, what it is for.
        let said = crate::text::item_spoken(ItemId::SweetBerry, 3, crate::text::Lang::Fr);
        assert!(said.starts_with("Baie douce, 3. "), "{said}");
        // The team too: its gauges in words.
        let said = crate::text::creature_spoken(&game.team[0], crate::text::Lang::Fr);
        assert!(said.starts_with("Koruval, niveau "), "{said}");
        assert!(
            said.contains("Énergie ") && said.contains(" sur 100."),
            "{said}"
        );
        let said = crate::text::creature_spoken(&game.team[0], crate::text::Lang::Es);
        assert!(
            said.contains("Vínculo ") && said.contains(" de 100."),
            "{said}"
        );
        let hidden = entries.iter().find(|e| !e.seen).unwrap();
        let said = crate::text::beast_spoken(hidden, crate::text::Lang::En);
        let numbered = format!("Unknown creature number {}. ", hidden.species.number());
        assert!(said.starts_with(&numbered), "{said}");
        assert!(
            !said.contains(crate::text::species(hidden.species, 0)),
            "{said}"
        );
    }

    #[test]
    fn a_game_of_the_first_version_goes_on_with_the_species_of_today() {
        // Written by the game when it had 493 species.
        let old = include_str!("../tests/saves/v1.json");
        let game = Game::load(old).expect("an old game loads");
        let team: Vec<SpeciesId> = game.team.iter().map(|c| c.species).collect();
        assert_eq!(team[0], SpeciesId::KORUVAL);
        assert_eq!(team[2], SpeciesId::NERION);
        // The levels and the moves are kept; the moves still suit their creature.
        assert_eq!(
            game.team.iter().map(|c| c.level).collect::<Vec<_>>(),
            [4, 9, 12]
        );
        for c in game.team.iter().chain(&game.refuge) {
            assert!(c.hp > 0 && c.hp <= c.max_hp(), "{c:?}");
            assert!(
                c.moves
                    .iter()
                    .filter_map(|m| move_def(*m).element)
                    .all(|e| c.is(e)),
                "{c:?}"
            );
        }
        assert!(game.journal.befriended.contains(&SpeciesId::KORUVAL));
        assert!(game.journal.befriended.len() > 30);
        // Saved again, it is a game of today, the same when it comes back.
        let again = game.save();
        assert!(again.contains(r#""KOR-150""#) && !again.contains("Fernu"));
        assert!(!again.contains(r#""Kin""#));
        assert_eq!(Game::load(&again).unwrap(), game);
        // A species that never was is an error, not a guess.
        assert!(Game::load(&again.replace("KOR-150", "KOR-152")).is_err());
        assert!(Game::load(&again.replace("KOR-150", "KOR-000")).is_err());
    }

    #[test]
    fn seeking_a_species_walks_to_where_it_lives() {
        use crate::text::{Lang, action, describe};
        // Nérion lives by the river and at the lake: the nearest of them.
        let mut game = Game::new(4);
        let seek = Command::Seek {
            species: SpeciesId::NERION,
        };
        assert_eq!(action(&seek, &game, Lang::Fr), "📜 Chercher Nérion");
        // Only a quest puts it among the buttons: « Le chant de la rivière » asks for Nérion.
        assert!(!game.actions().contains(&seek));
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::RiverSong)
            .unwrap();
        assert!(game.actions().contains(&seek));
        let events = game.apply(seek.clone()).unwrap();
        // There: no need to look further.
        assert!(!game.actions().contains(&seek));
        let Event::Sought {
            place: Some(place),
            known,
            ..
        } = events[0].clone()
        else {
            panic!("{events:?}");
        };
        assert!(habitat(SpeciesId::NERION).places.contains(&place));
        assert_eq!(world::region_at(game.position), place);
        assert!(!known);
        assert_eq!(
            describe(&events[0], Lang::Fr),
            format!(
                "🧭 En route vers {}, où l'on peut croiser une créature encore inconnue\u{a0}: ouvre l'œil\u{a0}!",
                crate::text::place(place, Lang::Fr).to_lowercase()
            )
        );
        // There already: said, nothing walked.
        let at = game.position;
        let events = game.apply(seek).unwrap();
        assert!(matches!(
            events[..],
            [Event::Sought {
                place: None,
                land: None,
                ..
            }]
        ));
        assert_eq!(game.position, at);
        assert!(describe(&events[0], Lang::En).starts_with("🧭 You are there already"));
        // Originéa, legendary: out of the valley, very far, into a land of its elements.
        let mut game = Game::new(4);
        game.journal.seen.insert(SpeciesId::ORIGINEA);
        let events = game
            .apply(Command::Seek {
                species: SpeciesId::ORIGINEA,
            })
            .unwrap();
        let land = land_at(game.position);
        assert!(land.is_home_of(SpeciesId::ORIGINEA));
        assert!(
            world::distance(world::region(PlaceId::Camp).center, game.position)
                > LEGEND_FAR - SEEK_STEP
        );
        assert!(matches!(events[0], Event::Sought { known: true, land: Some(l), .. } if l == land));
        assert!(describe(&events[0], Lang::Es).contains("Originéa"));
        assert!(
            world::distance(world::region(PlaceId::Camp).center, game.position)
                < SEEK_RANGE + 10_000
        );
        // The companion lives nowhere else.
        assert_eq!(
            Game::new(4).apply(Command::Seek {
                species: SpeciesId::COMPANION
            }),
            Err(GameError::NotNow)
        );
        // Not in a battle.
        let mut game = Game::new(4);
        game.position = world::region(PlaceId::Meadow).center;
        game.apply(Command::Explore).ok();
        if game.battle.is_some() {
            assert_eq!(
                game.apply(Command::Seek {
                    species: SpeciesId::NERION
                }),
                Err(GameError::NotNow)
            );
        }
        // Every species can be sought from the camp.
        for s in SpeciesId::ALL.into_iter().step_by(7) {
            let mut game = Game::new(4);
            assert!(game.apply(Command::Seek { species: s }).is_ok(), "{s:?}");
        }
    }

    #[test]
    fn every_species_says_where_it_can_be_met() {
        use crate::data::Rarity;
        use crate::text::{Lang, habitat as said};
        for s in SpeciesId::ALL {
            let h = habitat(s);
            // Somewhere to meet it, always; the lands only for the elements found there.
            assert!(
                s == SpeciesId::COMPANION || !h.places.is_empty() || !h.lands.is_empty() || h.water,
                "{s:?}"
            );
            // The places are where the regional tables hold it.
            for p in &h.places {
                assert!(
                    crate::kin::wild_table(*p).iter().any(|t| t.0 == s),
                    "{s:?} {p:?}"
                );
            }
            for lang in [Lang::Fr, Lang::En, Lang::Es] {
                let line = said(s, lang);
                assert!(line.starts_with("🔎 ") && line.len() > 20, "{line}");
            }
        }
        // Originéa, of the fairies and the plants, legendary: the lands of both, very far.
        let first = habitat(SpeciesId::ORIGINEA);
        assert!(first.places.is_empty() && !first.water);
        assert_eq!(first.lands, [Land::Awakening]);
        // Koruval is one of a kind.
        assert!(habitat(SpeciesId::COMPANION).lands.is_empty());
        assert!(said(SpeciesId::COMPANION, Lang::Fr).contains("unique"));
        let mut game = Game::new(3);
        game.position = [LEGEND_FAR * 2, 0];
        for e in [crate::data::Element::Plant, crate::data::Element::Light] {
            for _ in 0..2000 {
                let picked = game.pick_species(game.position, [e, e]).unwrap();
                assert_ne!(picked, SpeciesId::COMPANION);
                assert!(land_at(game.position).is_home_of(picked), "{picked:?}");
            }
        }
        assert_eq!(
            said(SpeciesId::VIRDEL, Lang::Fr),
            "🔎 Où la trouver\u{a0}: la rivière, la clairière\u{a0}; la Sylve Noire, le Val des Origines."
        );
        // Nérion, of the water: its places first, then the lakes, the water and the rain.
        assert_eq!(
            said(SpeciesId::NERION, Lang::Fr),
            "🔎 Où la trouver\u{a0}: la rivière, le lac aux lucioles\u{a0}; le Val des Origines, les Hautes Brumes\u{a0}; au bord de l'eau, et partout sous la pluie."
        );
        // Those of the water: by the water and in the rain.
        let nerion = said(SpeciesId::NERION, Lang::En);
        assert!(
            nerion.contains("by the water, and anywhere in the rain"),
            "{nerion}"
        );
        // A rare one says the rainbow; a legendary one, how far.
        let rare = SpeciesId::ALL
            .into_iter()
            .find(|s| s.def().rarity == Rarity::Rare)
            .unwrap();
        assert!(said(rare, Lang::Fr).contains("arc-en-ciel"));
        let legend = SpeciesId::ALL
            .into_iter()
            .find(|s| s.def().rarity == Rarity::Legendary)
            .unwrap();
        assert!(said(legend, Lang::Es).contains("2,5\u{a0}km"));
    }

    #[test]
    fn the_investigation_of_a_land_ends_with_its_guardian_calm() {
        use crate::story::Line;
        use crate::text::{Lang, action, describe, whereabouts};
        let mut game = Game::new(11);
        game.team[0].level = 60;
        game.team[0].restore();
        let land = Land::RedAsh;
        assert!(!game.lands.contains_key(&land));
        // One tap, and the player is there, however far: before the warden.
        let go = Command::Land { to: land };
        assert!(action(&go, &game, Lang::Fr).starts_with("🧭 Voyager vers les Cendres Rouges ("));
        let events = game.apply(go.clone()).unwrap();
        assert!(events.contains(&Event::LandEntered { land, first: true }));
        assert_eq!(land_at(game.position), land);
        assert_eq!(whereabouts(&game, Lang::Fr).0, "Les Cendres Rouges");
        let warden = crate::lands::warden(land);
        assert!(game.warden_waits(&warden));
        // Nothing to observe nor to calm from there.
        assert_eq!(
            game.apply(Command::Observe { land, trace: 0 }),
            Err(GameError::NotNow)
        );
        assert_eq!(game.apply(Command::Calm { land }), Err(GameError::NotNow));
        let talk = Command::Talk { id: warden.id };
        assert!(game.actions().contains(&talk), "{:?}", game.actions());
        let said = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::Said { line, .. } => Some(*line),
                _ => None,
            })
        };
        let events = game.apply(talk.clone()).unwrap();
        assert_eq!(said(&events), Some(Line::LandAsk(land)));
        assert!(describe(&events[0], Lang::Fr).starts_with("Brann\u{a0}: «"));
        for trace in 0..2u8 {
            game.apply(go.clone()).unwrap();
            game.battle = None;
            let see = Command::Observe { land, trace };
            assert!(game.actions().contains(&see), "{:?}", game.actions());
            let events = game.apply(see.clone()).unwrap();
            assert!(events.contains(&Event::Observed { land, trace }));
            // Once is enough.
            assert_eq!(game.apply(see), Err(GameError::NotNow));
        }
        game.apply(go.clone()).unwrap();
        game.battle = None;
        let calm = Command::Calm { land };
        assert!(game.actions().contains(&calm), "{:?}", game.actions());
        let events = game.apply(calm).unwrap();
        assert!(events.contains(&Event::GuardianRises { land }));
        let battle = game.battle.as_ref().unwrap();
        assert_eq!(battle.side(), Side::Boss);
        assert_eq!(battle.wild.species, SpeciesId::CENDRAK);
        assert_eq!(game.terrain(), Some(crate::data::Element::Fire));
        // Its forms, one after the other, and the ground that changes with them.
        let mut all = Vec::new();
        while game.battle.is_some() {
            let wild = &mut game.battle.as_mut().unwrap().wild;
            wild.hp = wild.hp.min(1);
            game.team[0].restore();
            all.extend(game.apply(Command::Fight { slot: 0 }).unwrap());
        }
        let grounds: Vec<_> = all
            .iter()
            .filter_map(|e| match e {
                Event::Terrain { element } => Some(*element),
                _ => None,
            })
            .collect();
        assert_eq!(
            grounds,
            [crate::data::Element::Stone, crate::data::Element::Fire]
        );
        assert!(all.contains(&Event::GuardianCalmed { land, calmed: 1 }));
        // Then its warden thanks, once.
        assert_eq!(game.lands[&land].done(), 4);
        game.apply(go).unwrap();
        game.battle = None;
        let coins = game.coins;
        let events = game.apply(talk.clone()).unwrap();
        assert_eq!(said(&events), Some(Line::LandThanks(land)));
        assert!(game.coins > coins);
        let events = game.apply(talk).unwrap();
        assert_eq!(said(&events), Some(Line::LandAfter(land)));
        assert_eq!(game.lands[&land].next(), None);
        // Its legendary creatures come out in all the land now, and only there.
        assert!(game.legends_at(land.def().center));
        assert!(!game.legends_at(Land::Mists.def().center));
        assert_eq!(Game::load(&game.save()).unwrap(), game);
    }

    #[test]
    fn the_last_guardian_waits_for_the_nine_others() {
        use crate::story::Line;
        let last = Land::Awakening;
        let mut game = Game::new(5);
        let seen = Progress {
            told: true,
            traces: [true; 2],
            ..Progress::default()
        };
        game.lands.insert(last, seen);
        game.position = last.def().heart;
        assert!(game.guardian_asleep(last));
        assert_eq!(game.land_step(last), None);
        assert_eq!(
            game.apply(Command::Calm { land: last }),
            Err(GameError::NotNow)
        );
        assert_eq!(game.warden_line(last), Line::LandAsleep(9));
        for l in Land::ALL.into_iter().filter(|l| *l != last) {
            game.lands.insert(
                l,
                Progress {
                    calmed: true,
                    ..seen
                },
            );
        }
        assert!(!game.guardian_asleep(last));
        assert!(game.apply(Command::Calm { land: last }).is_ok());
        assert_eq!(
            game.battle.as_ref().unwrap().wild.species,
            SpeciesId::ORIGINEA
        );
    }

    #[test]
    fn the_quests_of_the_lands_lead_there_one_tap_at_a_time() {
        let mut game = Game::new(8);
        let at = |id: QuestId| {
            crate::quest::QUESTS
                .iter()
                .position(|q| q.id == id)
                .unwrap()
        };
        game.quests.done = at(QuestId::BeyondTheValley);
        for _ in 0..2 {
            assert!(game.quest_target().is_some());
            let go = game
                .actions()
                .into_iter()
                .find(|c| matches!(c, Command::Land { .. }))
                .expect("the way to the next land");
            game.apply(go).unwrap();
            game.battle = None;
        }
        assert_eq!(game.lands.len(), 3);
        assert_eq!(game.quests.done, at(QuestId::BeyondTheValley) + 1);
    }

    /// A game whose first quests are done, with a happening of this kind in a land.
    fn with_news(kind: Kind, land: Land) -> Game {
        let mut game = Game::new(6);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::HelpingHand)
            .unwrap();
        game.lands.entry(land).or_default();
        game.position = land.def().center;
        game.tidings.begin(kind, land, game.walked, game.position);
        game
    }

    #[test]
    fn the_world_moves_as_the_player_walks_and_never_before_the_first_friend() {
        use crate::text::{Lang, describe, news};
        let mut game = Game::new(6);
        let walk = |game: &mut Game, taps: usize| {
            let mut told = Vec::new();
            for k in 0..taps {
                game.battle = None;
                game.wilds.clear();
                let x = if k % 2 == 0 { -1100 } else { -1700 };
                game.position = [x, 900];
                let events = game
                    .apply(Command::Walk { x, z: 1600 })
                    .expect("a stretch of the way");
                told.extend(
                    events
                        .into_iter()
                        .filter(|e| matches!(e, Event::Happens { .. })),
                );
            }
            told
        };
        assert!(
            walk(&mut game, 200).is_empty(),
            "the first steps stay simple"
        );
        game.quests.done = crate::quest::QUESTS.len() - 1;
        let told = walk(&mut game, 400);
        assert!(told.len() >= 4, "{told:?}");
        for e in &told {
            for lang in Lang::ALL {
                let said = describe(e, lang);
                assert!(!said.contains('{') && said.len() > 20, "{said}");
            }
        }
        // Kept with the game; the notebook tells it.
        assert_eq!(Game::load(&game.save()).unwrap(), game);
        assert_eq!(news(&game, Lang::Fr).len(), game.tidings.now.len());
    }

    #[test]
    fn a_happening_changes_the_land_around() {
        // A herd from elsewhere, in numbers.
        let mut game = with_news(Kind::Migration, Land::RedAsh);
        let herd = game.tidings.now[0].species.unwrap();
        game.wander();
        assert!(game.wilds.iter().filter(|w| w.species == herd).count() >= 2);
        // The young ones are small, and trust sooner.
        let levels = |mut game: Game| {
            game.wander();
            let near: Vec<u32> = game
                .wilds
                .iter()
                .filter(|w| !world::in_valley(w.at))
                .map(|w| u32::from(w.level))
                .collect();
            near.iter().sum::<u32>() / near.len() as u32
        };
        let mut quiet = with_news(Kind::Nesting, Land::RedAsh);
        quiet.tidings.now.clear();
        assert!(levels(with_news(Kind::Nesting, Land::RedAsh)) < levels(quiet));
        // Berries everywhere.
        let mut game = with_news(Kind::Bloom, Land::Obsidian);
        game.wander();
        let near = |l: &&Loot| !world::in_valley(l.at);
        assert!(game.loot.iter().filter(near).count() >= 5);
        assert!(game.loot.iter().filter(near).all(|l| l.item.is_berry()));
        // The legendary ones, when the Weave shivers.
        let game = with_news(Kind::Surge, Land::Azure);
        assert!(game.legends_at(Land::Azure.def().center));
        // A village that celebrates pays twice.
        assert_eq!(with_news(Kind::Festival, Land::Azure).feast(), 2);
        assert_eq!(with_news(Kind::Bloom, Land::Azure).feast(), 1);
    }

    #[test]
    fn a_cache_is_found_by_going_there_and_a_shortage_is_mended_by_the_warden() {
        use crate::story::Line;
        let mut game = with_news(Kind::Cache, Land::Mists);
        let go = Command::News { land: Land::Mists };
        assert!(game.go_actions().contains(&go));
        let coins = game.coins;
        let events = game.apply(go.clone()).unwrap();
        assert!(events.contains(&Event::CacheFound { land: Land::Mists }));
        assert_eq!(game.coins, coins + CACHE_COINS);
        assert!(!game.go_actions().contains(&go), "once");

        let mut game = with_news(Kind::Shortage, Land::Mists);
        game.apply(go).unwrap();
        game.battle = None;
        let (item, count) = game.shortage(Land::Mists).unwrap();
        game.inventory.remove(&item);
        let talk = Command::Talk {
            id: crate::lands::warden(Land::Mists).id,
        };
        assert!(game.actions().contains(&talk));
        let said = |events: Vec<Event>| {
            events.into_iter().find_map(|e| match e {
                Event::Said { line, .. } => Some(line),
                _ => None,
            })
        };
        let line = said(game.apply(talk.clone()).unwrap());
        assert_eq!(line, Some(Line::ShortageAsk { item, count }));
        game.inventory.insert(item, count);
        let coins = game.coins;
        let line = said(game.apply(talk.clone()).unwrap());
        assert_eq!(line, Some(Line::ShortageThanks { item, count }));
        assert_eq!((game.count(item), game.coins), (0, coins + SHORTAGE_COINS));
        // Then the warden goes on with the land.
        let line = said(game.apply(talk).unwrap());
        assert_eq!(line, Some(Line::LandAsk(Land::Mists)));
    }

    #[test]
    fn a_creature_whose_species_changed_element_gets_its_new_moves() {
        let voltane = SpeciesId::from_number(102).unwrap();
        assert_eq!(voltane.def().element, crate::data::Element::Lightning);
        let mut game = Game::new(2);
        let mut c = Creature::new(voltane, 14);
        let today = c.moves.clone();
        assert!(today.contains(&MoveId::Thunder));
        // As it was saved when it was of the light.
        c.moves = vec![MoveId::Bump, MoveId::Glow, MoveId::Cheer, MoveId::Prism];
        game.team.push(c);
        let own = game.team[0].moves.clone();
        let back = Game::load(&game.save()).unwrap();
        assert_eq!(back.team[1].moves, today);
        assert_eq!(back.team[0].moves, own, "the others keep theirs");
    }

    #[test]
    fn it_never_rains_under_the_ground() {
        let mut game = Game::new(2);
        game.walked = RAIN_FROM + 10;
        game.position = Land::Mists.def().center;
        assert!(game.raining());
        game.position = Land::Abyss.def().center;
        assert!(!game.raining());
    }

    #[test]
    fn an_older_save_wakes_up_in_its_great_land() {
        let mut game = Game::new(2);
        game.position = Land::Nereids.def().center;
        game.lands.clear();
        let mut save: serde_json::Value = serde_json::from_str(&game.save()).unwrap();
        save["game"].as_object_mut().unwrap().remove("lands");
        let game = Game::load(&save.to_string()).unwrap();
        assert_eq!(
            game.lands.keys().copied().collect::<Vec<_>>(),
            [Land::Origins, Land::Nereids]
        );
    }

    #[test]
    fn the_wild_creatures_of_a_land_are_its_own() {
        for land in Land::ALL {
            let mut game = Game::new(9);
            let at = land.def().heart;
            game.position = at;
            game.wander();
            let near: Vec<_> = game
                .wilds
                .iter()
                .filter(|w| !world::in_valley(w.at))
                .collect();
            assert!(near.len() >= 3, "{land:?}: {}", near.len());
            for w in near {
                assert!(land_at(w.at).is_home_of(w.species), "{land:?} {w:?}");
            }
        }
    }

    #[test]
    fn arenas_have_three_challengers_then_a_champion_and_a_badge() {
        use crate::story::{ARENA_CHAMPION, Line, SettlementKind};
        let fr = crate::text::Lang::Fr;
        let arena = crate::story::settlement(crate::story::FIRST_ARENA).unwrap();
        assert_eq!(arena.kind, SettlementKind::Arena);
        assert_eq!(
            crate::tales::settlement(arena.index, arena.kind, fr),
            "L'arène du Feu"
        );
        assert!(!world::in_valley(arena.at));
        let people = crate::story::residents(&arena);
        let ranks: Vec<_> = people.iter().map(crate::story::arena_rank).collect();
        assert_eq!(ranks, [Some(0), Some(1), Some(2), Some(ARENA_CHAMPION)]);
        // Nobody else in the world is taken for someone of an arena.
        let port = crate::story::settlement(crate::story::PORT_KORU).unwrap();
        assert!(
            crate::story::residents(&port)
                .iter()
                .all(|n| crate::story::arena_rank(n).is_none())
        );
        // Their creatures are of the arena's element; the champion's are more, and stronger.
        let teams: Vec<_> = people
            .iter()
            .map(|n| crate::story::arena_team(n, 10))
            .collect();
        for t in &teams {
            assert!(t.iter().all(|c| c.is(crate::data::Element::Fire)), "{t:?}");
        }
        assert_eq!(teams[3].len(), 4);
        let best = |t: &Vec<Creature>| t.iter().map(|c| c.level).max().unwrap();
        assert!(best(&teams[3]) > best(&teams[0]));
        assert!(teams[3][3].species.def().rarity == crate::data::Rarity::Rare);
        let mut game = Game::new(4);
        let said = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::Said { line, .. } => Some(*line),
                _ => None,
            })
        };
        let win = |game: &mut Game| -> Vec<Event> {
            let mut all = Vec::new();
            for _ in 0..300 {
                if game.battle.is_none() {
                    break;
                }
                for c in &mut game.team {
                    c.level = 90;
                    c.restore();
                }
                all.extend(game.apply(Command::Fight { slot: 0 }).unwrap());
            }
            assert!(game.battle.is_none(), "the battle ends");
            all
        };
        let champion = people[3];
        game.position = champion.at;
        let label = crate::text::action(&Command::Talk { id: champion.id }, &game, fr);
        assert!(label.contains("encore 3"), "{label}");
        let events = game.apply(Command::Talk { id: champion.id }).unwrap();
        assert_eq!(said(&events), Some(Line::ArenaLocked(3)));
        assert!(game.battle.is_none());
        for n in &people[..3] {
            game.position = n.at;
            let events = game.apply(Command::Talk { id: n.id }).unwrap();
            assert_eq!(said(&events), Some(Line::DuelAsk(crate::story::voice(n))));
            assert_eq!(game.battle.as_ref().and_then(|b| b.duel), Some(n.id));
            win(&mut game);
            assert!(game.duels_won.contains(&n.id));
        }
        game.position = champion.at;
        assert_eq!(game.arena_left(champion.id), 0);
        let label = crate::text::action(&Command::Talk { id: champion.id }, &game, fr);
        assert!(label.starts_with("👑 Défier"), "{label}");
        let events = game.apply(Command::Talk { id: champion.id }).unwrap();
        assert_eq!(said(&events), Some(Line::ArenaChampionAsk));
        let (coins, seeds) = (game.coins, game.count(ItemId::AwakeningSeed));
        let all = win(&mut game);
        assert!(all.iter().any(|e| matches!(
            e,
            Event::Said {
                line: Line::ArenaChampionWon,
                ..
            }
        )));
        assert!(all.contains(&Event::Badge { badges: 1 }));
        assert!(game.badges.contains(&arena.index));
        assert!(game.coins >= coins + CHAMPION_COINS);
        assert_eq!(game.count(ItemId::AwakeningSeed), seeds + 1);
        // A rematch gives no second badge.
        game.apply(Command::Talk { id: champion.id }).unwrap();
        let all = win(&mut game);
        assert!(!all.iter().any(|e| matches!(e, Event::Badge { .. })));
        assert_eq!(game.badges.len(), 1);
        assert_eq!(Game::load(&game.save()).unwrap().badges, game.badges);
        // More arenas wait in the wild lands, one every few kilometres.
        let far = [30_000, -20_000];
        let wild: Vec<_> = crate::story::settlements_near(far, 20_000)
            .into_iter()
            .filter(|s| s.kind == SettlementKind::Arena)
            .collect();
        assert!(wild.len() >= 3, "{}", wild.len());
        assert!(wild.iter().all(|s| s.index >= crate::story::WILD_ARENAS));
    }

    #[test]
    fn people_ask_for_favours_and_challenge_to_duels() {
        use crate::story::{Line, Role};
        let said = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::Said { line, .. } => Some(*line),
                _ => None,
            })
        };
        let mut game = Game::new(4);
        let port = crate::story::settlement(crate::story::PORT_KORU).unwrap();
        let people = crate::story::residents(&port);
        let (asker, duelist) = (people[2], people[3]);
        assert!(crate::story::gives_favor(&asker) && !crate::story::is_duelist(&asker));
        assert!(crate::story::is_duelist(&duelist) && !crate::story::gives_favor(&duelist));
        // A favour: they say what they need, and pay once they have it.
        game.position = asker.at;
        let (item, count) = crate::story::favor(&asker);
        game.inventory.remove(&item);
        let fr = crate::text::Lang::Fr;
        let label = crate::text::action(&Command::Talk { id: asker.id }, &game, fr);
        assert!(label.starts_with("❓"), "{label}");
        let events = game.apply(Command::Talk { id: asker.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorAsk { item, count }));
        assert!(crate::text::describe(&events[0], fr).contains(&count.to_string()));
        // The bag remembers who asked what, and says when it is ready.
        let favors = crate::text::favors(&game, fr);
        assert_eq!(favors.len(), 1);
        assert!(
            favors[0].contains("Port-Koru") && favors[0].ends_with(&format!("(0/{count})")),
            "{favors:?}"
        );
        let saved: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
        assert_eq!(saved.asked, game.asked);
        game.add_item(item, count + 1);
        assert!(crate::text::favors(&game, fr)[0].ends_with("prêt à donner"));
        // Far away, one tap walks back to them.
        assert!(
            !game.go_actions().contains(&Command::Bring { id: asker.id }),
            "right here"
        );
        game.position = crate::story::aroha().at;
        let bring = Command::Bring { id: asker.id };
        assert!(game.go_actions().contains(&bring));
        let label = crate::text::action(&bring, &game, fr);
        assert!(
            label.starts_with("🎁 Vers ")
                && label.contains("Port-Koru")
                && label.ends_with("\u{a0}m)"),
            "{label}"
        );
        game.apply(bring.clone()).unwrap();
        assert!(game.nearby_people().iter().any(|n| n.id == asker.id));
        assert!(!game.go_actions().contains(&bring));
        assert_eq!(game.apply(bring), Err(GameError::NotNow));
        let label = crate::text::action(&Command::Talk { id: asker.id }, &game, fr);
        assert!(label.starts_with("🎁 Donner"), "{label}");
        let coins = game.coins;
        let events = game.apply(Command::Talk { id: asker.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorThanks { item, count }));
        assert_eq!(game.count(item), 1);
        assert_eq!(game.coins, coins + FAVOR_COINS);
        assert!(game.helped.contains(&asker.id));
        assert!(crate::text::favors(&game, fr).is_empty());
        let events = game.apply(Command::Talk { id: asker.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorDone));
        assert_eq!(game.count(item), 1, "helped once");
        // A duel: their creatures, told as theirs, until the last one is tired.
        game.position = duelist.at;
        let label = crate::text::action(&Command::Talk { id: duelist.id }, &game, fr);
        assert!(label.starts_with("⚔ Défier"), "{label}");
        let events = game.apply(Command::Talk { id: duelist.id }).unwrap();
        assert_eq!(
            said(&events),
            Some(Line::DuelAsk(crate::story::voice(&duelist)))
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Event::RivalSends {
                who: Side::Duel,
                ..
            }
        )));
        let battle = game.battle.as_ref().expect("a duel");
        assert_eq!(battle.duel, Some(duelist.id));
        assert!(
            crate::text::rival_team(battle, fr)
                .unwrap()
                .starts_with("Équipe adverse")
        );
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Befriend { .. }))
        );
        let coins = game.coins;
        let mut all = Vec::new();
        for _ in 0..200 {
            if game.battle.is_none() {
                break;
            }
            for c in &mut game.team {
                c.level = 60;
                c.restore();
            }
            all.extend(game.apply(Command::Fight { slot: 0 }).unwrap());
        }
        assert!(game.battle.is_none(), "the duel ends");
        assert!(all.iter().any(|e| matches!(
            e,
            Event::Tired {
                side: Side::Duel,
                ..
            }
        )));
        assert!(all.iter().any(|e| matches!(
            e,
            Event::Said {
                line: Line::DuelWon(_),
                role: Role::Villager { .. },
                ..
            }
        )));
        assert!(game.duels_won.contains(&duelist.id));
        assert!(game.coins >= coins + DUEL_COINS);
        let label = crate::text::action(&Command::Talk { id: duelist.id }, &game, fr);
        assert!(label.starts_with("⚔ Revanche"), "{label}");
        // Saved.
        let back = Game::load(&game.save()).unwrap();
        assert!(back.helped.contains(&asker.id) && back.duels_won.contains(&duelist.id));
    }

    #[test]
    fn coins_are_earned_and_spent_at_the_merchants() {
        let mut game = Game::new(4);
        assert_eq!(game.coins, 0);
        // Calming a wild creature pays.
        let mut events = Vec::new();
        game.earn(battle_coins(7), &mut events);
        assert_eq!(game.coins, 12);
        assert_eq!(events, [Event::Earned { coins: 12 }]);
        // Away from the merchants: nothing to buy, nothing to sell.
        game.add_item(ItemId::SourBerry, 2);
        assert!(game.merchant_near().is_none());
        assert!(game.sell_actions().is_empty());
        // In Port-Koru, the second person in front of the houses keeps a shop.
        let port = crate::story::settlement(crate::story::PORT_KORU).unwrap();
        let people = crate::story::residents(&port);
        let merchant = people[1];
        assert!(crate::story::is_merchant(&merchant));
        assert!(
            !people
                .iter()
                .any(|n| n.id != merchant.id && crate::story::is_merchant(n))
        );
        game.position = merchant.at;
        let m = game.merchant_near().expect("a merchant within reach");
        let label = crate::text::action(&Command::Talk { id: m.id }, &game, crate::text::Lang::Fr);
        assert!(label.starts_with("🪙"), "{label}");
        assert!(game.actions().contains(&Command::Talk { id: m.id }));
        // The shop is closed until it is asked for: no row of buttons to buy on the way.
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Buy { .. }))
        );
        let said = game.apply(Command::Talk { id: m.id }).unwrap();
        assert!(said.iter().any(|e| matches!(
            e,
            Event::Said {
                line: crate::story::Line::Shop,
                ..
            }
        )));
        // Open: only what twelve coins can buy (a sweet berry, not a tea), and the way
        // out.
        assert_eq!(
            game.actions(),
            [
                Command::Buy {
                    id: m.id,
                    item: ItemId::SweetBerry
                },
                Command::CloseShop
            ]
        );
        let buys = [Command::Buy {
            id: m.id,
            item: ItemId::SweetBerry,
        }];
        let before = game.count(ItemId::SweetBerry);
        let events = game.apply(buys[0].clone()).unwrap();
        assert_eq!(
            events,
            [Event::Bought {
                item: ItemId::SweetBerry,
                coins: 10
            }]
        );
        assert_eq!(game.coins, 2);
        assert_eq!(game.count(ItemId::SweetBerry), before + 1);
        assert_eq!(
            game.apply(Command::Buy {
                id: m.id,
                item: ItemId::Tea
            }),
            Err(GameError::NotEnoughCoins)
        );
        assert_eq!(
            game.apply(Command::Buy {
                id: m.id,
                item: ItemId::AwakeningSeed
            }),
            Err(GameError::NotEnoughCoins),
            "the seed costs more"
        );
        // Bought by mistake: undone in one tap, among the shop's buttons, for all the
        // coins (two in a row add up).
        let refund = Command::Refund { id: m.id };
        assert_eq!(game.actions().first(), Some(&refund));
        let label = crate::text::action(&refund, &game, crate::text::Lang::Fr);
        assert_eq!(label, "↩ Annuler l'achat · +10 🪙");
        assert_eq!(
            game.apply(refund.clone()).unwrap(),
            [Event::Refunded {
                item: ItemId::SweetBerry,
                coins: 10,
                count: 1
            }]
        );
        assert_eq!((game.coins, game.count(ItemId::SweetBerry)), (12, before));
        assert_eq!(game.refund_action(), None);
        assert_eq!(game.apply(refund.clone()), Err(GameError::NotNow));
        game.coins = 30;
        for _ in 0..2 {
            game.apply(Command::Buy {
                id: m.id,
                item: ItemId::SweetBerry,
            })
            .unwrap();
        }
        let label = crate::text::action(&refund, &game, crate::text::Lang::Fr);
        assert_eq!(label, "↩ Annuler les 2 achats · +20 🪙");
        game.apply(refund.clone()).unwrap();
        assert_eq!((game.coins, game.count(ItemId::SweetBerry)), (30, before));
        // Anything else first (here, selling): it stays bought.
        game.apply(Command::Buy {
            id: m.id,
            item: ItemId::SweetBerry,
        })
        .unwrap();
        game.coins = 2;
        // Selling is offered in the bag, for half the price.
        let sour = Command::Sell {
            id: m.id,
            item: ItemId::SourBerry,
            all: false,
        };
        assert!(game.sell_actions().contains(&sour));
        let pocket = game.bag();
        assert!(
            pocket
                .iter()
                .any(|p| p.item == ItemId::SourBerry && p.actions.contains(&sour)),
            "{pocket:?}"
        );
        assert_eq!(
            game.apply(sour.clone()).unwrap(),
            [Event::Sold {
                item: ItemId::SourBerry,
                coins: 7,
                count: 1
            }]
        );
        assert_eq!((game.last_buy, game.refund_action()), (None, None));
        assert_eq!(game.coins, 9);
        assert_eq!(game.count(ItemId::SourBerry), 1);
        game.apply(sour.clone()).unwrap();
        assert_eq!(game.apply(sour), Err(GameError::NoItem));
        // Still open after selling; leaving it brings the usual buttons back.
        assert!(game.actions().contains(&Command::CloseShop));
        assert_eq!(game.apply(Command::CloseShop).unwrap(), []);
        assert!(game.actions().contains(&Command::Talk { id: m.id }));
        assert!(!game.actions().contains(&Command::CloseShop));
        // Walking away closes it too.
        game.apply(Command::Talk { id: m.id }).unwrap();
        assert!(game.actions().contains(&Command::CloseShop));
        game.apply(Command::Walk {
            x: m.at[0] + 5,
            z: m.at[1],
        })
        .unwrap();
        assert_eq!(game.shop, None);
        // Saved, and older saves start with none.
        assert_eq!(Game::load(&game.save()).unwrap().coins, 16);
        // Several of a kind: all of them in one tap.
        game.position = m.at;
        game.add_item(ItemId::SourBerry, 3);
        let all = Command::Sell {
            id: m.id,
            item: ItemId::SourBerry,
            all: true,
        };
        assert!(game.sell_actions().contains(&all));
        let label = crate::text::action(&all, &game, crate::text::Lang::Fr);
        assert_eq!(label, "Vendre les 3 · +21 🪙");
        let coins = game.coins;
        assert_eq!(
            game.apply(all.clone()).unwrap(),
            [Event::Sold {
                item: ItemId::SourBerry,
                coins: 21,
                count: 3
            }]
        );
        assert_eq!(game.coins, coins + 21);
        assert_eq!(game.count(ItemId::SourBerry), 0);
        // Tapped by mistake: undone in one tap, first of the buttons and in the bag (the
        // berries shown even with none left), for the same coins.
        let back = Command::BuyBack { id: m.id };
        assert_eq!(game.buy_back_action(), Some(back.clone()));
        assert_eq!(game.actions().first(), Some(&back));
        let entry = game
            .bag()
            .into_iter()
            .find(|e| e.item == ItemId::SourBerry)
            .unwrap();
        assert_eq!((entry.count, entry.actions.first()), (0, Some(&back)));
        let label = crate::text::action(&back, &game, crate::text::Lang::Fr);
        assert_eq!(label, "↩ Racheter les 3 · −21 🪙");
        assert_eq!(
            game.apply(back.clone()).unwrap(),
            [Event::BoughtBack {
                item: ItemId::SourBerry,
                coins: 21,
                count: 3
            }]
        );
        assert_eq!((game.coins, game.count(ItemId::SourBerry)), (coins, 3));
        assert_eq!(game.apply(back.clone()), Err(GameError::NotNow));
        // Two sales of the same thing add up; anything else in between keeps it sold.
        game.apply(Command::Sell {
            id: m.id,
            item: ItemId::SourBerry,
            all: false,
        })
        .unwrap();
        game.apply(Command::Sell {
            id: m.id,
            item: ItemId::SourBerry,
            all: false,
        })
        .unwrap();
        assert_eq!(game.last_sale.map(|s| (s.count, s.coins)), Some((2, 14)));
        game.apply(Command::Pet { slot: 0 }).ok();
        assert_eq!(game.buy_back_action(), None);
        assert!(game.bag().iter().all(|e| e.count > 0));
        game.apply(Command::Sell {
            id: m.id,
            item: ItemId::SourBerry,
            all: true,
        })
        .unwrap();
        // Only one left: no "all" button.
        game.add_item(ItemId::SourBerry, 1);
        assert!(!game.sell_actions().contains(&all));
        // Someone who is not a merchant buys nothing.
        let other = people[2];
        game.position = other.at;
        assert_eq!(
            game.apply(Command::Buy {
                id: other.id,
                item: ItemId::SweetBerry
            }),
            Err(GameError::NotNow)
        );
    }

    #[test]
    fn one_fitting_tea_per_hurt_creature_and_every_tea_on_its_card() {
        let mut game = Game::new(4);
        game.add_item(ItemId::Tea, 3);
        game.add_item(ItemId::GreatTea, 2);
        let max = game.team[0].max_hp();
        let teas = |g: &Game| -> Vec<Command> {
            g.actions()
                .into_iter()
                .filter(|c| matches!(c, Command::UseItem { item, .. } if item.heal().is_some()))
                .collect()
        };
        assert!(teas(&game).is_empty(), "nobody is hurt");
        // A little hurt: the small tea is enough.
        game.team[0].hp = max - 5;
        assert_eq!(
            teas(&game),
            [Command::UseItem {
                item: ItemId::Tea,
                slot: 0
            }]
        );
        // Badly hurt: the great tea.
        game.team[0].hp = 1;
        if max > 31 {
            assert_eq!(game.best_tea(0), Some(ItemId::GreatTea));
        }
        // No great tea left: the small one all the same.
        game.inventory.remove(&ItemId::GreatTea);
        assert_eq!(game.best_tea(0), Some(ItemId::Tea));
        // The creature's card offers every tea there is.
        game.add_item(ItemId::GreatTea, 1);
        let card = game.team_actions(0);
        for item in [ItemId::Tea, ItemId::GreatTea] {
            assert!(card.contains(&Command::UseItem { item, slot: 0 }));
        }
    }

    #[test]
    fn someone_in_a_house_alone_asks_a_favour_and_pays_the_walk() {
        use crate::story::{FIRST_HOUSE, Line, WILD_ARENAS};
        // Houses alone in the wild lands around the valley; in one in two, someone needs a
        // hand.
        let houses: Vec<_> = crate::story::settlements_near([0, 0], 60_000)
            .into_iter()
            .filter(|s| (FIRST_HOUSE..WILD_ARENAS).contains(&s.index))
            .collect();
        let askers: Vec<_> = houses
            .iter()
            .filter_map(|h| crate::story::residents(h).into_iter().next())
            .filter(crate::story::gives_favor)
            .collect();
        assert!(houses.len() >= 6, "{}", houses.len());
        assert!(
            askers.len() * 4 >= houses.len() && askers.len() < houses.len(),
            "{} of {}",
            askers.len(),
            houses.len()
        );
        // Found again from their number alone (the list of favours, far away).
        for h in &houses {
            assert_eq!(crate::story::settlement(h.index), Some(*h));
        }
        let npc = askers[0];
        assert!(crate::story::lives_alone(&npc));
        let mut game = Game::new(5);
        game.position = npc.at;
        let said = |events: &[Event]| {
            events.iter().find_map(|e| match e {
                Event::Said { line, .. } => Some(*line),
                _ => None,
            })
        };
        let (item, count) = game.favor_wanted(&npc);
        game.inventory.remove(&item);
        let events = game.apply(Command::Talk { id: npc.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorAskFar { item, count }));
        // Remembered, with where they live.
        game.position = [0, 0];
        assert_eq!(game.favors_asked().len(), 1);
        let line = &crate::text::favors(&game, crate::text::Lang::Fr)[0];
        assert!(line.contains(", dans une maison isolée\u{a0}: "), "{line}");
        let line = &crate::text::favors(&game, crate::text::Lang::En)[0];
        assert!(line.contains(", in a house alone: "), "{line}");
        // Done: twice the coins of a village, for the long way.
        game.position = npc.at;
        game.add_item(item, count);
        let coins = game.coins;
        let events = game.apply(Command::Talk { id: npc.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorThanks { item, count }));
        assert_eq!(game.coins, coins + FAVOR_COINS_FAR);
        assert_eq!(FAVOR_COINS_FAR, FAVOR_COINS * 2);
        let events = game.apply(Command::Talk { id: npc.id }).unwrap();
        assert_eq!(said(&events), Some(Line::FavorDoneFar));
        // In a village, the place reads « à Port-Koru ».
        let port = crate::story::settlement(crate::story::PORT_KORU).unwrap();
        let villager = crate::story::residents(&port)
            .into_iter()
            .find(crate::story::gives_favor)
            .unwrap();
        assert!(!crate::story::lives_alone(&villager));
        game.asked.clear();
        game.asked.insert(villager.id);
        let line = &crate::text::favors(&game, crate::text::Lang::Fr)[0];
        assert!(line.contains(", à Port-Koru\u{a0}: "), "{line}");
    }

    #[test]
    fn the_shop_puts_first_what_a_favour_needs() {
        let port = crate::story::settlement(crate::story::PORT_KORU).unwrap();
        let people = crate::story::residents(&port);
        let (merchant, asker) = (people[1], people[2]);
        assert!(crate::story::is_merchant(&merchant));
        let (item, count) = crate::story::favor(&asker);
        // Every berry a favour can ask for is for sale.
        assert!(ItemId::FOR_SALE.contains(&item));
        let mut game = Game::new(4);
        game.inventory.remove(&item);
        game.asked.insert(asker.id);
        game.coins = 1000;
        game.position = merchant.at;
        let buy = Command::Buy {
            id: merchant.id,
            item,
        };
        // The shop closed: what the favour needs is one tap away already, by the merchant.
        assert!(game.actions().contains(&buy));
        assert_eq!(game.spot(&buy), Some(merchant.at));
        game.apply(Command::Talk { id: merchant.id }).unwrap();
        assert_eq!(game.actions()[0], buy);
        let fr = crate::text::Lang::Fr;
        let label = crate::text::action(&buy, &game, fr);
        assert!(
            label.ends_with(&format!(" · pour Camille (0/{count})")),
            "{label}"
        );
        // Read out while scanning: the price keeps its unit in words.
        let said = crate::text::button_spoken(&label, fr);
        assert!(
            said.contains(&format!(" {} pièces ", item.price())),
            "{said}"
        );
        assert!(!said.contains('🪙'), "{said}");
        for _ in 0..count {
            game.apply(buy.clone()).unwrap();
        }
        // Enough now: the usual order and the usual label. The way to undo the purchase
        // waits by the way out: bought for the favour on purpose (first, one finger undid
        // it and bought it again for ever).
        assert!(!crate::text::action(&buy, &game, fr).contains("pour"));
        assert_eq!(
            game.actions()[0],
            Command::Buy {
                id: merchant.id,
                item: ItemId::FOR_SALE[0]
            }
        );
        let actions = game.actions();
        assert_eq!(
            actions[actions.len() - 2..],
            [Command::Refund { id: merchant.id }, Command::CloseShop]
        );
        assert!(crate::text::favors(&game, fr)[0].ends_with("prêt à donner"));
        // The shop closed again: nothing more to buy for it.
        game.apply(Command::CloseShop).unwrap();
        assert!(!game.actions().contains(&buy));
    }

    #[test]
    fn one_tap_heads_for_a_village_or_an_arena() {
        use crate::story::{SettlementKind, gives_favor, is_duelist, residents, villages};
        let fr = crate::text::Lang::Fr;
        let mut game = Game::new(6);
        assert!(game.heading().is_empty(), "not in the first steps");
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::HelpingHand)
            .unwrap();
        let heading = game.heading();
        assert_eq!(heading.len(), 2, "a village and an arena");
        assert!(matches!(
            heading[0].kind,
            SettlementKind::Village | SettlementKind::Town
        ));
        assert_eq!(heading[1].kind, SettlementKind::Arena);
        let arena = Command::Head {
            to: heading[1].index,
        };
        assert!(game.go_actions().contains(&arena));
        let label = crate::text::action(&arena, &game, fr);
        assert!(label.starts_with("🏟 Vers l'arène "), "{label}");
        game.apply(arena.clone()).unwrap();
        assert_eq!(
            crate::story::settlement_at(game.position).map(|s| s.index),
            Some(heading[1].index)
        );
        assert!(!game.go_actions().contains(&arena), "there already");
        assert!(
            game.nearby_people().len() >= 3,
            "the challengers are in reach"
        );
        // A village where everything is done is not offered any more.
        let village = Command::Head {
            to: heading[0].index,
        };
        let label = crate::text::action(&village, &game, fr);
        assert!(label.starts_with("🏘 Vers "), "{label}");
        for v in villages() {
            for n in residents(&v) {
                if gives_favor(&n) {
                    game.helped.insert(n.id);
                    game.favors_done
                        .insert(n.id, (1, game.journal.calmed + FAVOR_AGAIN));
                }
                if is_duelist(&n) {
                    game.duels_won.insert(n.id);
                }
            }
        }
        assert!(
            game.heading()
                .iter()
                .all(|s| s.kind == SettlementKind::Arena)
        );
        assert_eq!(game.apply(village.clone()), Err(GameError::NotNow));
        // Five creatures calmed later, the people ask for another favour: back again.
        game.journal.calmed += FAVOR_AGAIN;
        assert!(
            game.heading()
                .iter()
                .any(|s| s.kind != SettlementKind::Arena)
        );
    }

    #[test]
    fn people_ask_for_another_favour_a_little_later() {
        let mut game = Game::new(5);
        let port = crate::story::villages()
            .find(|s| s.kind == crate::story::SettlementKind::Town)
            .unwrap();
        let asker = crate::story::residents(&port)
            .into_iter()
            .find(crate::story::gives_favor)
            .unwrap();
        game.position = game.before(asker.at, 10);
        // The first favour, done.
        let (first, count) = game.favor_wanted(&asker);
        let had = game.count(first);
        game.add_item(first, count);
        game.apply(Command::Talk { id: asker.id }).unwrap();
        assert!(game.helped.contains(&asker.id));
        assert_eq!(game.count(first), had);
        // Right after: thanks, nothing more to bring, no gift on the map.
        assert!(!game.favor_open(asker.id));
        let events = game.apply(Command::Talk { id: asker.id }).unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Said {
                line: crate::story::Line::FavorDone,
                ..
            }
        )));
        // Five creatures calmed later: another favour, something else.
        game.journal.calmed += FAVOR_AGAIN;
        assert!(game.favor_open(asker.id));
        let (second, count) = game.favor_wanted(&asker);
        assert_ne!(second, first);
        let events = game.apply(Command::Talk { id: asker.id }).unwrap();
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Said {
                line: crate::story::Line::FavorAsk { .. },
                ..
            }
        )));
        assert_eq!(game.favors_asked().len(), 1);
        game.add_item(second, count);
        let coins = game.coins;
        game.apply(Command::Talk { id: asker.id }).unwrap();
        assert_eq!(game.coins, coins + FAVOR_COINS);
        assert_eq!(game.favors_done[&asker.id].0, 2);
        // The quests count the people helped, not the favours: still one.
        assert_eq!(game.helped.len(), 1);
        // A save keeps it all.
        let again = Game::load(&game.save()).unwrap();
        assert_eq!(again.favors_done, game.favors_done);
        assert!(!again.favor_open(asker.id));
    }

    #[test]
    fn the_one_with_a_favour_or_a_duel_always_has_a_button() {
        use crate::quest::QUESTS;
        use crate::text::Lang;
        let fr = Lang::Fr;
        let at = |id: QuestId| QUESTS.iter().position(|q| q.id == id).unwrap();
        let mut game = Game::new(2);
        game.quests.done = at(QuestId::GoodNeighbour);
        // At the edge of Brumeval: four people in reach, the one who asks a favour (3)
        // third by distance; their button is there all the same.
        game.position = [-1554, -583];
        let near: Vec<u32> = game.nearby_people().iter().map(|n| n.id).collect();
        assert!(near.iter().position(|id| *id == 3) >= Some(2), "{near:?}");
        let talks: Vec<Command> = game
            .actions()
            .into_iter()
            .filter(|a| matches!(a, Command::Talk { .. }))
            .collect();
        // The one who asks a favour first, for the quest of good neighbours; then Tama of
        // the story (1), the one who challenges to a duel (4), the warden of the
        // Vale (13), the merchant (2).
        assert_eq!(
            talks,
            [3, 1, 4, 13, 2].map(|id| Command::Talk { id }),
            "{near:?}"
        );
        // Nothing more to ask: the nearest instead.
        game.helped.insert(3);
        game.favors_done.insert(3, (1, u32::MAX));
        assert!(!game.actions().contains(&Command::Talk { id: 3 }));
        assert_eq!(game.to_meet(), None);

        // In Port-Koru, a town: the one who asks a favour (35) far across the square,
        // out of reach. One tap leads to them, and says to whom.
        let mut game = Game::new(2);
        game.quests.done = at(QuestId::GoodNeighbour);
        // The duel of the town (36), won already.
        game.duels_won.insert(36);
        let asker = crate::story::residents(&crate::story::settlement(2).unwrap())
            .into_iter()
            .find(|n| n.id == 35)
            .unwrap();
        game.position = [-2800 - (asker.at[0] + 2800).signum() * 500, 2100];
        assert!(crate::story::settlement_at(game.position).is_some());
        assert!(!game.nearby_people().iter().any(|n| n.id == 35));
        let meet = Command::Meet { id: 35 };
        assert!(game.actions().contains(&meet), "{:?}", game.actions());
        assert_eq!(game.spot(&meet), Some(asker.at));
        let name = crate::tales::who(asker.role, fr);
        let label = crate::text::action(&meet, &game, fr);
        assert!(
            label.starts_with(&format!("🤝 Aller voir {name} (")),
            "{label}"
        );
        assert!(crate::text::action(&meet, &game, Lang::En).starts_with("🤝 Go and see "));
        assert!(crate::text::action(&meet, &game, Lang::Es).starts_with("🤝 Ir a ver a "));
        game.apply(meet.clone()).unwrap();
        assert!(game.actions().contains(&Command::Talk { id: 35 }));
        assert!(!game.actions().contains(&meet));
        assert_eq!(game.apply(meet), Err(GameError::NotNow));
        // Before the quests of the villages, and out of the villages: nothing to meet.
        let mut game = Game::new(2);
        game.position = [-2800 - (asker.at[0] + 2800).signum() * 500, 2100];
        assert_eq!(game.to_meet(), None);
        game.quests.done = at(QuestId::GoodNeighbour);
        game.position = [0, 0];
        assert_eq!(game.to_meet(), None);
    }

    #[test]
    fn in_an_arena_its_challengers_come_first_and_no_other_arena_calls() {
        use crate::quest::QUESTS;
        use crate::story::SettlementKind;
        use crate::text::Lang;
        let at = |id: QuestId| QUESTS.iter().position(|q| q.id == id).unwrap();
        let mut game = Game::new(0);
        game.quests.done = at(QuestId::FirstBadge);
        // On the floor of the first arena (5): its three challengers have their button,
        // the champion (92) waits for them, and no other arena is offered.
        game.position = [872, 107];
        let talks = |game: &Game| -> Vec<u32> {
            game.actions()
                .into_iter()
                .filter_map(|a| match a {
                    Command::Talk { id } => Some(id),
                    _ => None,
                })
                .collect()
        };
        let mut first = talks(&game);
        first.sort_unstable();
        assert_eq!(first, [89, 90, 91]);
        let arenas = |game: &Game| {
            game.heading()
                .into_iter()
                .filter(|s| s.kind == SettlementKind::Arena)
                .count()
        };
        assert_eq!(arenas(&game), 0);
        // The goal says what is left here, so that there is nothing to remember.
        let goal = |game: &Game, lang| crate::text::quest_goal_now(game, QuestId::FirstBadge, lang);
        assert!(
            goal(&game, Lang::Fr)
                .ends_with("Ici\u{a0}: encore 3 dresseurs à battre, puis le champion.")
        );
        game.duels_won.extend([89, 90]);
        assert!(
            goal(&game, Lang::En).ends_with("Here: 1 more challenger to beat, then the champion.")
        );
        // The three beaten: the champion's turn.
        game.duels_won.insert(91);
        assert!(goal(&game, Lang::Es).ends_with("Aquí: solo queda el campeón."));
        assert!(talks(&game).contains(&92));
        // The badge won: the next arena calls again, nothing more said about this one.
        game.badges.insert(5);
        game.duels_won.insert(92);
        assert_eq!(arenas(&game), 1);
        assert!(!goal(&game, Lang::Fr).contains("Ici"));
        // Out of the arena, before its badge: one tap leads there.
        let mut game = Game::new(0);
        game.quests.done = at(QuestId::FirstBadge);
        assert!(game.heading().iter().any(|s| s.index == 5));
    }

    #[test]
    fn the_quests_of_the_villages_and_the_arenas_show_where_they_lead() {
        use crate::quest::QUESTS;
        let at = |id: QuestId| QUESTS.iter().position(|q| q.id == id).unwrap();
        let mut game = Game::new(2);
        // A favour in every village, from the camp: the nearest village with someone
        // waiting.
        game.quests.done = at(QuestId::GoodNeighbour);
        let village = game.heading()[0];
        assert_eq!(game.quest_target(), Some(village.at));
        // In Brumeval, someone in reach waits: their button is there, no scroll.
        game.position = [-1554, -583];
        assert_eq!(game.quest_target(), None);
        // In Port-Koru, the one who asks a favour far across the square: where they stand.
        game.duels_won.insert(36);
        let asker = crate::story::residents(&crate::story::settlement(2).unwrap())
            .into_iter()
            .find(|n| n.id == 35)
            .unwrap();
        game.position = [-2800 - (asker.at[0] + 2800).signum() * 500, 2100];
        assert_eq!(game.quest_target(), Some(asker.at));
        // A badge: the first arena, from the camp; none while standing in it.
        let mut game = Game::new(0);
        game.quests.done = at(QuestId::FirstBadge);
        let arena = crate::story::settlement(5).unwrap();
        assert_eq!(game.quest_target(), Some(arena.at));
        game.position = [872, 107];
        assert_eq!(game.quest_target(), None);
        // The badge won: the next arena.
        game.badges.insert(5);
        game.quests.done = at(QuestId::ArenaTrio);
        let next = game.quest_target().expect("another arena");
        assert_ne!(next, arena.at);
    }

    #[test]
    fn the_village_quests_ask_for_favours_duels_and_badges() {
        use crate::quest::{QUESTS, Quests};
        let at = |id: QuestId| QUESTS.iter().position(|q| q.id == id).unwrap();
        let mut game = Game::new(5);
        game.quests.done = at(QuestId::HelpingHand);
        game.helped.insert(35);
        let events = game.apply(Command::Rest).unwrap();
        assert!(events.contains(&Event::QuestCompleted {
            quest: QuestId::HelpingHand
        }));
        // Tea comes with the villages: a cup by the fire, once.
        assert_eq!(game.quests.active(), Some(QuestId::WarmCup));
        game.journal.brewed = 1;
        game.apply(Command::Rest).unwrap();
        assert_eq!(game.quests.active(), Some(QuestId::FirstDuel));
        game.duels_won.insert(36);
        game.apply(Command::Rest).unwrap();
        assert_eq!(game.quests.active(), Some(QuestId::BeyondTheValley));
        // A favour in every village: how far the player is, and where it is still to do.
        game.quests.done = at(QuestId::GoodNeighbour);
        let goal =
            |game: &Game, lang| crate::text::quest_goal_now(game, QuestId::GoodNeighbour, lang);
        assert!(
            goal(&game, crate::text::Lang::Fr)
                .ends_with("(1 / 3) Il\u{a0}reste\u{a0}: Brumeval et Pierrefeu."),
            "{}",
            goal(&game, crate::text::Lang::Fr)
        );
        game.helped.insert(51);
        assert_eq!(
            crate::text::quest_progress(&game, QuestId::GoodNeighbour).as_deref(),
            Some("2 / 3")
        );
        assert!(goal(&game, crate::text::Lang::En).ends_with("(2 / 3) Still to do: Brumeval."));
        assert!(goal(&game, crate::text::Lang::Es).ends_with("(2 / 3) Faltan: Brumeval."));
        // Someone helped in a house alone counts too: done, nothing more said.
        game.helped.insert(17 * 16 + 3);
        assert!(!goal(&game, crate::text::Lang::Fr).contains("reste"));
        // The saves made before go on right after their last quest done.
        let read = |json: &str| serde_json::from_str::<Quests>(json).unwrap();
        assert_eq!(read(r#"{"done":0}"#).active(), Some(QuestId::FirstSteps));
        assert_eq!(read(r#"{"done":8}"#).active(), Some(QuestId::HelpingHand));
        assert_eq!(read(r#"{"done":10}"#).active(), Some(QuestId::Journal50));
        assert_eq!(read(r#"{"done":11}"#).active(), Some(QuestId::TenLands));
        assert_eq!(read(r#"{"done":15}"#).active(), None);
        let now = read(r#"{"done":10}"#);
        assert_eq!(read(&serde_json::to_string(&now).unwrap()), now);
        // The saves of the quests of the villages: the arenas' come in turn.
        assert_eq!(read(r#"{"done":9,"list":3}"#).done, 9);
        // The saves of the quests of the arenas: the quests of the camp and the water
        // before their last one count as done, those after come in turn.
        assert_eq!(
            read(r#"{"done":3,"list":2}"#).active(),
            Some(QuestId::FirstCatch)
        );
        assert_eq!(
            read(r#"{"done":8,"list":2}"#).active(),
            Some(QuestId::HelpingHand)
        );
        assert_eq!(
            read(r#"{"done":9,"list":2}"#).active(),
            Some(QuestId::WarmCup)
        );
        assert_eq!(read(r#"{"done":21,"list":2}"#).active(), None);
        assert_eq!(
            read(r#"{"done":17,"list":1}"#).active(),
            Some(QuestId::ArenaTrio)
        );
        assert_eq!(
            read(r#"{"done":18,"list":1}"#).active(),
            Some(QuestId::ArenaTour)
        );
        assert_eq!(read(r#"{"done":19,"list":1}"#).active(), None);
    }

    #[test]
    fn the_journal_quests_go_on_up_to_every_species() {
        use crate::text::quest_progress;
        let mut game = Game::new(5);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::Journal12)
            .unwrap();
        assert_eq!(game.quests.active(), Some(QuestId::Journal12));
        game.journal.befriended = SpeciesId::ALL[..30].iter().copied().collect();
        // The quests of the villages in between: three favours done, a badge won.
        game.badges.insert(0);
        game.helped.extend([3, 35, 51]);
        // And those of the lands: all ten seen, their guardians calm.
        for l in Land::ALL {
            game.lands.entry(l).or_default().calmed = true;
        }
        // Any command of the game checks the quests: resting at the camp.
        let same = Command::Rest;
        let events = game.apply(same.clone()).unwrap();
        // 12 and 25 at once; then 50, with how far the player is.
        for quest in [QuestId::Journal12, QuestId::Journal25] {
            assert!(events.contains(&Event::QuestCompleted { quest }));
        }
        assert!(events.contains(&Event::QuestStarted {
            quest: QuestId::Journal50
        }));
        assert_eq!(
            quest_progress(&game, QuestId::Journal50).as_deref(),
            Some("30 / 50")
        );
        assert_eq!(
            crate::text::quest_goal_now(&game, QuestId::Journal50, crate::text::Lang::Fr),
            "Lie-toi d'amitié avec 50 espèces\u{a0}: plonge aussi, des créatures vivent sous l'eau. (30 / 50)"
        );
        // Every species: the arenas wait in between, with how far the player is.
        game.journal.befriended = SpeciesId::ALL.iter().copied().collect();
        let seeds = game.count(ItemId::AwakeningSeed);
        game.apply(same.clone()).unwrap();
        assert_eq!(game.quests.active(), Some(QuestId::ArenaTrio));
        assert_eq!(
            quest_progress(&game, QuestId::ArenaTrio).as_deref(),
            Some("1 / 3")
        );
        game.badges.extend([1, 2]);
        game.apply(same.clone()).unwrap();
        assert_eq!(game.quests.active(), Some(QuestId::ArenaTour));
        game.badges.extend(3..8);
        game.apply(same).unwrap();
        assert_eq!(game.quests.active(), None);
        assert_eq!(
            game.count(ItemId::AwakeningSeed),
            seeds + 3 + 3 + 1 + 4 + 1 + 5 + 5 + 3 + 6 + 6 + 10 + 10
        );
    }

    /// Plays until the battle ends, always with the first move, then befriends.
    fn calm_and_befriend(game: &mut Game) -> Vec<Event> {
        let mut all = Vec::new();
        for _ in 0..60 {
            let Some(battle) = &game.battle else { break };
            let command = if battle.resting {
                Command::Befriend { item: None }
            } else {
                Command::Fight { slot: 0 }
            };
            all.extend(game.apply(command).unwrap());
        }
        all
    }

    #[test]
    fn a_whole_adventure_is_playable() {
        let mut game = Game::new(42);
        assert_eq!(
            game.actions(),
            vec![
                // Mamie Aroha, at the camp, starts the story: first in line.
                Command::Talk { id: 0 },
                Command::Go {
                    to: PlaceId::Meadow
                },
                Command::Pet { slot: 0 },
                // The garden of the camp, by the fire: a berry to plant.
                Command::Plant {
                    item: ItemId::SweetBerry
                },
                // A horse to go faster.
                Command::Ride {
                    mount: crate::data::Mount::Horse
                },
            ]
        );
        let events = game
            .apply(Command::Go {
                to: PlaceId::Meadow,
            })
            .unwrap();
        assert!(events.contains(&Event::QuestCompleted {
            quest: QuestId::FirstSteps
        }));
        assert_eq!(game.quests.active(), Some(QuestId::NewFriend));
        assert_eq!(game.count(ItemId::SweetBerry), 5);
        assert!(game.actions().contains(&Command::Explore));

        let mut befriended = false;
        for _ in 0..40 {
            if game.battle.is_none() {
                if game.lead().is_none() || game.place == PlaceId::Camp {
                    game.apply(Command::Rest).ok();
                    game.apply(Command::Go {
                        to: PlaceId::Meadow,
                    })
                    .ok();
                }
                game.apply(Command::Explore).unwrap();
            }
            let events = calm_and_befriend(&mut game);
            if events.iter().any(|e| matches!(e, Event::Befriended { .. })) {
                befriended = true;
                break;
            }
        }
        assert!(befriended);
        assert_eq!(game.team.len(), 2);
        assert!(game.quests.done >= 2);
    }

    /// The number of the story's person of the moment, with the player brought to them.
    fn go_to_speaker(game: &mut Game, sp: crate::story::Speaker) -> u32 {
        game.position = game.story.whereabouts(sp);
        game.nearby_people()
            .into_iter()
            .find(|n| n.role == crate::story::Role::Story(sp))
            .expect("someone to talk to")
            .id
    }

    fn said(events: &[Event]) -> Vec<crate::story::Line> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Said { line, .. } => Some(*line),
                _ => None,
            })
            .collect()
    }

    /// Wins the battle under way, whatever the other side sends; how many it sent.
    fn win(game: &mut Game) -> (usize, Vec<Event>) {
        let (mut sent, mut last) = (1, Vec::new());
        for _ in 0..400 {
            if game.battle.is_none() {
                break;
            }
            game.team[0].level = game.team[0].level.max(60);
            game.team[0].restore();
            last = game.apply(Command::Fight { slot: 0 }).unwrap();
            sent += last
                .iter()
                .filter(|e| matches!(e, Event::RivalSends { .. }))
                .count();
        }
        assert!(game.battle.is_none(), "the battle ends");
        (sent, last)
    }

    /// Plays the chapter of the moment, its need already there; `option` answers a choice.
    fn play_chapter(game: &mut Game, option: u8) -> Vec<Event> {
        use crate::story::{Line, Need, boss_forms, rival_team};
        let chapter = game.story.chapter;
        let ch = game.story.current().unwrap();
        let id = go_to_speaker(game, ch.speaker);
        assert!(game.actions().contains(&Command::Talk { id }), "{chapter}");
        let events = game.apply(Command::Talk { id }).unwrap();
        let last = match ch.need {
            Need::Rival(_) | Need::Boss(_) => {
                assert_eq!(said(&events), [Line::Ask(chapter)]);
                let b = game.battle.as_ref().unwrap();
                // The creature stands between the two, apart from both.
                assert!(world::distance(b.at, game.position) >= 25);
                assert!(!game.actions().contains(&Command::Befriend { item: None }));
                let team = crate::text::rival_team(b, crate::text::Lang::Fr).unwrap();
                assert!(!team.contains('○'), "{team}");
                let forms = match ch.need {
                    Need::Rival(n) => {
                        assert_eq!(b.side(), Side::Foe(ch.speaker));
                        rival_team(n, crate::data::Element::Plant).len()
                    }
                    Need::Boss(n) => {
                        assert_eq!(b.side(), Side::Boss);
                        assert!(team.starts_with("Formes à calmer"), "{team}");
                        boss_forms(n, 0).len()
                    }
                    _ => unreachable!(),
                };
                let (sent, last) = win(game);
                assert_eq!(sent, forms);
                assert_eq!(said(&last), [Line::Thanks(chapter)]);
                last
            }
            Need::Choice(k) => {
                assert_eq!(said(&events), [Line::Ask(chapter)]);
                // Only the answers, and "later".
                assert!(
                    game.actions()
                        .iter()
                        .all(|c| matches!(c, Command::Choose { .. } | Command::Reconsider))
                );
                let told = game.apply(Command::Choose { option }).unwrap();
                assert!(matches!(told[0], Event::Scene { .. }));
                assert_eq!(game.actions(), [Command::Decide, Command::Reconsider]);
                assert_eq!(game.story.chapter, chapter, "nothing is decided yet");
                let last = game.apply(Command::Decide).unwrap();
                assert_eq!(said(&last), [Line::Chosen(k, option)]);
                assert_eq!(game.story.choices[usize::from(k)], Some(option));
                last
            }
            _ => {
                assert_eq!(said(&events), [Line::Thanks(chapter)]);
                events
            }
        };
        assert_eq!(game.story.chapter, chapter + 1);
        assert!(last.contains(&Event::StoryAdvanced {
            chapter: chapter + 1
        }));
        last
    }

    #[test]
    fn the_prologue_finds_koruval_wounded_and_is_played_with_one_finger() {
        use crate::story::{Prologue, Scene};
        use crate::text::Lang;
        let mut game = Game::begin(4);
        assert_eq!(game.story.prologue, Prologue::Glow);
        assert!(game.team[0].is_tired() && game.nearby_people().is_empty());
        assert_eq!(
            crate::tales::chapter_label(&game.story, Lang::Fr),
            "Prologue"
        );
        // Nothing else to do than going to see; walking around is free, the rest waits.
        assert_eq!(game.actions(), [Command::Follow]);
        let label = crate::text::action(&Command::Follow, &game, Lang::Fr);
        assert!(label.starts_with("➜ Vers la lueur"), "{label}");
        assert_eq!(game.apply(Command::Explore), Err(GameError::NotNow));
        game.apply(Command::Walk { x: 0, z: -60 }).unwrap();
        let events = game.apply(Command::Follow).unwrap();
        assert!(events.contains(&Event::Scene {
            scene: Scene::Found
        }));
        // Saved in the middle, it goes on where it was.
        game = Game::load(&game.save()).unwrap();
        assert_eq!(
            game.actions(),
            [0, 1, 2].map(|option| Command::Choose { option })
        );
        // Walking away and coming back asks again.
        game.apply(Command::Walk { x: 0, z: -60 }).unwrap();
        assert_eq!(game.actions(), [Command::Follow]);
        game.apply(Command::Follow).unwrap();
        // An answer tapped by mistake is not given.
        game.apply(Command::Choose { option: 1 }).unwrap();
        assert_eq!(game.story.choices[0], None);
        game.apply(Command::Reconsider).unwrap();
        game.apply(Command::Choose { option: 2 }).unwrap();
        let events = game.apply(Command::Decide).unwrap();
        assert_eq!(
            events,
            [Event::Scene {
                scene: Scene::Helped(2)
            }]
        );
        assert!(!game.team[0].is_tired());
        assert_eq!(game.actions(), [Command::TouchSign]);
        game.apply(Command::TouchSign).unwrap();
        assert_eq!(game.story.prologue, Prologue::Done);
        assert_eq!(game.team[0].hp, game.team[0].max_hp());
        // Then Mamie Aroha, right there.
        assert!(matches!(game.actions()[0], Command::Talk { .. }));
        assert_eq!(game.apply(Command::TouchSign), Err(GameError::NotNow));
        // With the first button alone too.
        let mut game = Game::begin(4);
        for _ in 0..6 {
            let first = game.actions()[0].clone();
            game.apply(first).unwrap();
        }
        assert_eq!(game.story.chapter, 1);
    }

    #[test]
    fn the_story_goes_from_one_person_to_the_next() {
        use crate::story::{CHAPTERS, Line, Need, Path, Scene, Speaker};
        let mut game = Game::new(9);
        game.story.choices[0] = Some(0);
        play_chapter(&mut game, 0);
        // Maël, the rival, is waiting.
        play_chapter(&mut game, 0);
        // Tama asks for a creature of water first.
        let id = go_to_speaker(&mut game, Speaker::Tama);
        let events = game.apply(Command::Talk { id }).unwrap();
        assert_eq!(said(&events), [Line::Ask(2)]);
        // Someone out of turn just chats, and says something else the next time.
        let id = go_to_speaker(&mut game, Speaker::Hine);
        let once = said(&game.apply(Command::Talk { id }).unwrap());
        let twice = said(&game.apply(Command::Talk { id }).unwrap());
        assert!(matches!(once[..], [Line::Chat(Speaker::Hine, _)]));
        assert_ne!(once, twice);
        // All that the chapters ask for.
        game.team.push(Creature::new(SpeciesId::NERION, 5));
        game.journal.visited.insert(PlaceId::Lake);
        for s in SpeciesId::ALL.into_iter().take(8) {
            game.journal.befriended.insert(s);
        }
        let events = play_chapter(&mut game, 0);
        // Koruval does something at the river.
        assert!(events.contains(&Event::Scene {
            scene: Scene::Companion(3)
        }));
        game.team[0].stage = 1;
        while CHAPTERS[usize::from(game.story.chapter)].need != Need::Choice(crate::story::VILLAGE)
        {
            play_chapter(&mut game, 0);
        }
        // Pierrefeu first: Maël waits there, and Hine comes at the end.
        play_chapter(&mut game, 2);
        let pierrefeu = crate::story::settlement(crate::story::PIERREFEU).unwrap();
        assert!(world::distance(game.story.whereabouts(Speaker::Mael), pierrefeu.at) < 400);
        play_chapter(&mut game, 0);
        assert!(!game.path_open(Path::Guardianship));
        play_chapter(&mut game, 2);
        let events = play_chapter(&mut game, 0);
        assert!(events.contains(&Event::Scene {
            scene: Scene::Ally(Speaker::Hine)
        }));
        assert!(!events.contains(&Event::Scene {
            scene: Scene::Ally(Speaker::Tama)
        }));
        play_chapter(&mut game, 0);
        play_chapter(&mut game, 0);
        // The last choice: three towards resonance, one towards release (not enough).
        assert_eq!(game.story.leaning(Path::Resonance), 3);
        assert!(game.path_open(Path::Resonance) && !game.path_open(Path::Release));
        let id = go_to_speaker(&mut game, Speaker::Aroha);
        game.apply(Command::Talk { id }).unwrap();
        assert_eq!(
            game.actions(),
            [Command::Choose { option: 0 }, Command::Reconsider]
        );
        assert_eq!(
            game.apply(Command::Choose { option: 2 }),
            Err(GameError::NotNow)
        );
        // Later is fine too.
        game.apply(Command::Reconsider).unwrap();
        assert!(game.story.choosing.is_none());
        // Twenty friendly species: release opens as well.
        for s in SpeciesId::ALL.into_iter().take(crate::story::PATH_SPECIES) {
            game.journal.befriended.insert(s);
        }
        let events = play_chapter(&mut game, 2);
        assert!(game.story.done());
        assert_eq!(game.story.ending(), Some(Path::Release));
        for scene in game.epilogue() {
            assert!(events.contains(&Event::Scene { scene }));
        }
        assert!(game.epilogue().contains(&Scene::Village(2)));
        // The others tell how things are now.
        let id = go_to_speaker(&mut game, Speaker::Curator);
        let words: Vec<Line> = (0..2)
            .flat_map(|_| said(&game.apply(Command::Talk { id }).unwrap()))
            .collect();
        assert!(words.contains(&Line::After(Speaker::Curator, Path::Release)));
        // Maël stays by his grandmother, up for a rematch, at the level of the creature in
        // front.
        let id = go_to_speaker(&mut game, Speaker::Mael);
        let label = crate::text::action(&Command::Talk { id }, &game, crate::text::Lang::Fr);
        assert!(label.contains("Revanche"), "{label}");
        let events = game.apply(Command::Talk { id }).unwrap();
        assert_eq!(said(&events), [Line::RematchAsk]);
        let lead_level = game.team[0].level;
        let b = game.battle.as_ref().expect("a rematch");
        assert_eq!(b.rival_total, 3);
        assert!(b.wild.level + 1 >= lead_level.min(crate::data::MAX_LEVEL));
        let teas = game.count(ItemId::GreatTea);
        let (_, events) = win(&mut game);
        assert_eq!(
            said(&events),
            [Line::RematchWon, Line::After(Speaker::Mael, Path::Release)]
        );
        assert_eq!(game.count(ItemId::GreatTea), teas + 1);
        assert!(game.story.done());
    }

    #[test]
    fn whatever_was_chosen_an_ending_is_open_and_says_why() {
        use crate::story::{CHAPTERS, Path};
        let mut game = Game::new(2);
        game.story.chapter = CHAPTERS.len() as u8 - 1;
        // The four choices along the way, in every combination.
        for n in 0..81u32 {
            for (i, k) in [0usize, 1, 2, 4].into_iter().enumerate() {
                game.story.choices[k] = Some((n / 3u32.pow(i as u32) % 3) as u8);
            }
            let open: Vec<Path> = Path::ALL
                .into_iter()
                .filter(|p| game.path_open(*p))
                .collect();
            assert!((1..=2).contains(&open.len()), "{n}: {open:?}");
            assert!(open.iter().all(|p| game.story.leaning(*p) >= 2));
            for lang in crate::text::Lang::ALL {
                let told = crate::tales::paths(&game, lang);
                assert_eq!(told.len(), 3);
                let ticks = told.iter().filter(|l| l.starts_with('✔')).count();
                assert_eq!(ticks, open.len(), "{told:?}");
            }
        }
        // A game that went on without them (saved by an older version): all are open.
        game.story.choices = Default::default();
        assert!(Path::ALL.into_iter().all(|p| game.path_open(p)));
    }

    #[test]
    fn a_battle_with_the_rival_saved_before_the_curator_goes_on() {
        let mut game = Game::new(9);
        game.story.chapter = 1;
        let id = go_to_speaker(&mut game, crate::story::Speaker::Mael);
        game.apply(Command::Talk { id }).unwrap();
        game.battle.as_mut().unwrap().foe = None;
        let mut game = Game::load(&game.save()).unwrap();
        assert_eq!(
            game.battle.as_ref().unwrap().side(),
            Side::Foe(crate::story::Speaker::Mael)
        );
        win(&mut game);
        assert_eq!(game.story.chapter, 2);
    }

    #[test]
    fn while_scanning_a_switch_alone_changes_the_speed_or_stops() {
        use crate::settings::SCAN_SPEEDS;
        use crate::text::{Lang, action};
        let mut game = Game::new(3);
        // Not scanning: no such button, nothing to open.
        assert!(!game.actions().contains(&Command::ScanMenu { open: true }));
        assert_eq!(
            game.apply(Command::ScanMenu { open: true }),
            Err(GameError::NotNow)
        );
        let usual = game.actions();
        game.settings.scan = true;
        // Scanning: the very last button opens the scanning settings.
        let mut with_menu = usual.clone();
        with_menu.push(Command::ScanMenu { open: true });
        assert_eq!(game.actions(), with_menu);
        // A sale just done stays undoable through it all.
        game.last_sale = Some(Sale {
            merchant: 1,
            item: ItemId::SweetBerry,
            count: 1,
            coins: 3,
        });
        assert_eq!(game.apply(Command::ScanMenu { open: true }).unwrap(), []);
        assert_eq!(
            game.actions(),
            [
                Command::ScanSpeed {
                    ms: 2500,
                    slower: true
                },
                Command::ScanSpeed {
                    ms: 1000,
                    slower: false
                },
                Command::ScanSpeed {
                    ms: crate::settings::SCAN_STEP,
                    slower: false
                },
                Command::ScanVoice { on: true },
                Command::ScanSettings { key: None },
                Command::ScanStop,
                Command::ScanMenu { open: false },
            ]
        );
        let labels: Vec<String> = game
            .actions()
            .iter()
            .map(|c| action(c, &game, Lang::Fr))
            .collect();
        assert_eq!(
            labels,
            [
                "🐢 Plus lent · 2,5\u{a0}s",
                "🐇 Plus rapide · 1\u{a0}s",
                "👆 Pas à pas (Suivant, puis Choisir)",
                "🔊 Nommer les boutons à voix haute",
                "⚙ Tous les réglages",
                "⏹ Arrêter le balayage",
                "↩ Retour",
            ]
        );
        assert_eq!(
            action(&game.actions()[0], &game, Lang::En),
            "🐢 Slower · 2.5\u{a0}s"
        );
        // Slower: the settings change, the menu stays open with the other speeds.
        let events = game.apply(game.actions()[0].clone()).unwrap();
        assert_eq!(events, [Event::SettingsChanged]);
        assert_eq!(game.settings.scan_ms, 2500);
        assert!(game.scan_menu);
        assert_eq!(
            game.actions()[..2],
            [
                Command::ScanSpeed {
                    ms: 1500,
                    slower: false
                },
                Command::ScanSpeed {
                    ms: 1000,
                    slower: false
                },
            ]
        );
        assert!(game.last_sale.is_some());
        // No other speed than the ones offered.
        assert_eq!(
            game.apply(Command::ScanSpeed {
                ms: 100,
                slower: false
            }),
            Err(GameError::NotNow)
        );
        assert!(SCAN_SPEEDS.contains(&game.settings.scan_ms));
        // Back: the usual buttons, the speed kept.
        game.apply(Command::ScanMenu { open: false }).unwrap();
        assert_eq!(game.actions(), with_menu);
        // Stopping: back to tapping, no more scanning button.
        game.apply(Command::ScanMenu { open: true }).unwrap();
        // Asked first: « No, keep scanning » lit first (a press one step late lands on it,
        // not on stopping: switches alone could not start it again).
        assert!(game.apply(Command::ScanStop).unwrap().is_empty());
        assert!(game.settings.scan);
        assert_eq!(
            game.actions(),
            [Command::ScanMenu { open: true }, Command::ScanStop]
        );
        let fr = crate::text::Lang::Fr;
        assert_eq!(
            crate::text::action(&game.actions()[0], &game, fr),
            "▶ Non, continuer le balayage"
        );
        assert!(crate::text::action(&Command::ScanStop, &game, fr).starts_with("⏹ Oui, arrêter"));
        game.apply(Command::ScanMenu { open: true }).unwrap();
        assert_eq!(game.scan_page, None);
        assert!(game.settings.scan);
        game.apply(Command::ScanStop).unwrap();
        assert_eq!(
            game.apply(Command::ScanStop).unwrap(),
            [Event::SettingsChanged]
        );
        assert!(!game.settings.scan && !game.scan_menu);
        assert_eq!(game.actions(), usual);
        assert!(game.last_sale.is_some());
        // Tapping anything else (on the screen) closes the scanning settings.
        game.settings.scan = true;
        game.apply(Command::ScanMenu { open: true }).unwrap();
        game.apply(Command::Explore).ok();
        assert!(!game.scan_menu);
        for lang in Lang::ALL {
            for command in game.scan_actions() {
                assert!(!action(&command, &game, lang).is_empty());
            }
        }
    }

    #[test]
    fn a_switch_alone_reaches_every_setting() {
        use crate::settings::SettingKey;
        use crate::text::{Lang, action};
        let mut game = Game::new(3);
        game.settings.scan = true;
        let labels = |game: &Game| -> Vec<String> {
            game.actions()
                .iter()
                .map(|c| action(c, game, Lang::Fr))
                .collect()
        };
        // Scanning settings, then every setting (but the character, chosen elsewhere).
        game.apply(Command::ScanMenu { open: true }).unwrap();
        let all = Command::ScanSettings { key: None };
        assert!(game.actions().contains(&all));
        assert_eq!(game.apply(all).unwrap(), []);
        let keys = SettingKey::ALL.len() - 1;
        assert_eq!(game.actions().len(), keys + 1);
        assert!(!game.actions().contains(&Command::ScanSettings {
            key: Some(SettingKey::Character)
        }));
        let list = labels(&game);
        assert!(
            list.iter()
                .any(|l| l.starts_with("Taille des boutons et du texte · 125")),
            "{list:?}"
        );
        assert_eq!(list.last().unwrap(), "↩ Retour");
        // One setting: its values, the current one ticked.
        game.apply(Command::ScanSettings {
            key: Some(SettingKey::TargetScale),
        })
        .unwrap();
        let values = labels(&game);
        assert_eq!(values.len(), 6, "{values:?}");
        assert_eq!(values.iter().filter(|l| l.starts_with("✓ ")).count(), 1);
        assert_eq!(values.last().unwrap(), "↩ Retour");
        // Bigger buttons: chosen, and the values stay shown, the new one ticked.
        let bigger = game.actions()[4].clone();
        assert_eq!(game.apply(bigger).unwrap(), [Event::SettingsChanged]);
        assert_eq!(game.settings.target_scale, 200);
        assert!(labels(&game)[4].starts_with("✓ "));
        assert_eq!(
            game.scan_page,
            Some(ScanPage::One {
                key: SettingKey::TargetScale
            })
        );
        // Back to the list, back to the scanning settings, back to the game.
        game.apply(Command::ScanSettings { key: None }).unwrap();
        assert_eq!(game.scan_page, Some(ScanPage::All));
        game.apply(Command::ScanMenu { open: true }).unwrap();
        assert_eq!(game.scan_page, None);
        assert!(game.actions().contains(&Command::ScanStop));
        game.apply(Command::ScanMenu { open: false }).unwrap();
        assert!(game.actions().contains(&Command::ScanMenu { open: true }));
        // Scanning turned off from its own setting: back to the usual buttons, menu closed.
        game.apply(Command::ScanSettings {
            key: Some(SettingKey::Scan),
        })
        .unwrap();
        let off = game.actions()[0].clone();
        assert_eq!(off, Command::ScanStop);
        game.apply(off.clone()).unwrap();
        assert_eq!(game.scan_page, Some(ScanPage::Stop));
        game.apply(off).unwrap();
        assert!(!game.settings.scan && !game.scan_menu && game.scan_page.is_none());
        assert_eq!(
            game.apply(Command::ScanSettings { key: None }),
            Err(GameError::NotNow)
        );
        // Every label, in every language, says something.
        game.settings.scan = true;
        game.apply(Command::ScanSettings { key: None }).unwrap();
        for key in SettingKey::ALL
            .into_iter()
            .filter(|k| *k != SettingKey::Character)
        {
            game.apply(Command::ScanSettings { key: Some(key) })
                .unwrap();
            for lang in Lang::ALL {
                for command in game.actions() {
                    assert!(!action(&command, &game, lang).is_empty());
                }
            }
        }
    }

    #[test]
    fn scanning_step_by_step_needs_no_timing() {
        use crate::settings::{SCAN_STEP, SettingKey};
        use crate::text::{Lang, action, setting_value};
        let mut game = Game::new(3);
        game.settings.scan = true;
        // From the scanning settings: step by step, after the other speeds.
        game.apply(Command::ScanMenu { open: true }).unwrap();
        let step = Command::ScanSpeed {
            ms: SCAN_STEP,
            slower: false,
        };
        assert_eq!(game.actions()[2], step);
        assert_eq!(
            action(&step, &game, Lang::Fr),
            "👆 Pas à pas (Suivant, puis Choisir)"
        );
        assert_eq!(game.apply(step).unwrap(), [Event::SettingsChanged]);
        assert!(game.settings.scan_step());
        // Step by step, going on by itself again is offered (at the usual speed).
        let auto = Command::ScanSpeed {
            ms: 1500,
            slower: false,
        };
        assert_eq!(
            game.actions(),
            [
                auto.clone(),
                Command::ScanVoice { on: true },
                Command::ScanSettings { key: None },
                Command::ScanStop,
                Command::ScanMenu { open: false }
            ]
        );
        // The voice, on and off from there, a switch alone.
        let voice = Command::ScanVoice { on: true };
        assert_eq!(game.apply(voice).unwrap(), [Event::SettingsChanged]);
        assert!(game.settings.read_aloud && game.scan_menu);
        assert_eq!(game.actions()[1], Command::ScanVoice { on: false });
        assert_eq!(
            action(&game.actions()[1], &game, Lang::En),
            "🔇 Stop reading aloud"
        );
        game.apply(Command::ScanVoice { on: false }).unwrap();
        assert!(!game.settings.read_aloud);
        assert_eq!(
            action(&auto, &game, Lang::Fr),
            "▶ Défilement automatique · 1,5\u{a0}s"
        );
        // Kept as it is: the settings keep step by step (no speed forced on it).
        assert_eq!(game.settings.clone().sanitized().scan_ms, SCAN_STEP);
        assert_eq!(
            setting_value(SettingKey::ScanSpeed, &game.settings, Lang::Es),
            "Paso a paso"
        );
        // And one of the choices of the settings screen, the first.
        let choices = game.settings.choices(SettingKey::ScanSpeed);
        assert_eq!(choices.len(), 4);
        assert!(choices[0].settings.scan_step() && choices[0].selected);
        game.apply(auto).unwrap();
        assert_eq!(game.settings.scan_ms, 1500);
        // The word of the "Next" button, in every language.
        for lang in Lang::ALL {
            assert!(!crate::text::ui("scan_next", lang).is_empty());
        }
    }

    #[test]
    fn showers_come_with_the_way_walked_and_bring_the_water_out() {
        use crate::text::{Lang, describe, spoken};
        let mut game = Game::new(5);
        assert!(!game.raining());
        // Just before a shower: one more step, and it rains (said, and read aloud).
        game.walked = RAIN_FROM - 5;
        let [x, z] = game.position;
        let events = game.apply(Command::Walk { x: x + 30, z }).unwrap();
        assert!(game.raining());
        assert!(
            events.contains(&Event::Weather { rain: true }),
            "{events:?}"
        );
        let line = describe(&Event::Weather { rain: true }, Lang::Fr);
        assert!(line.starts_with("🌧 Il se met à pleuvoir\u{a0}:"), "{line}");
        assert!(spoken(&events, Lang::En).contains("It starts to rain"));
        // Walking on under the rain: nothing more is said.
        let events = game.apply(Command::Walk { x, z }).unwrap();
        assert!(!events.iter().any(|e| matches!(e, Event::Weather { .. })));
        // The end of the shower.
        game.walked = RAIN_TO - 5;
        let events = game.apply(Command::Walk { x: x + 30, z }).unwrap();
        assert!(!game.raining());
        assert!(events.contains(&Event::Weather { rain: false }));
        // The cave stays dry.
        game.walked = RAIN_FROM + 10;
        game.position = world::region(PlaceId::Cave).center;
        game.place = PlaceId::Cave;
        assert!(!game.raining());
        // Under the rain, the creatures of the water come out more in the wild lands.
        let water = |rain: bool| {
            let mut count = 0;
            for seed in 0..30 {
                let mut g = Game::new(seed);
                g.walked = if rain { RAIN_FROM + 10 } else { 0 };
                g.position = [-3300, 9000];
                g.wander();
                count += g
                    .wilds
                    .iter()
                    .filter(|w| !world::in_valley(w.at))
                    .filter(|w| {
                        let d = w.species.def();
                        d.element == crate::data::Element::Water
                            || d.second == Some(crate::data::Element::Water)
                    })
                    .count();
            }
            count
        };
        let (dry, wet) = (water(false), water(true));
        assert!(wet > dry + 10, "dry {dry}, wet {wet}");
    }

    #[test]
    fn berries_steep_into_teas_by_the_fire_of_the_camp() {
        use crate::quest::QUESTS;
        use crate::text::{Lang, action, describe};
        let mut game = Game::new(4);
        game.position = FIRE;
        game.inventory.clear();
        game.add_item(ItemId::SweetBerry, 3);
        game.add_item(ItemId::SourBerry, 1);
        let brew = |item| Command::Brew { item };
        // The first steps stay simple: nothing to brew yet.
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Brew { .. }))
        );
        assert_eq!(game.apply(brew(ItemId::Tea)), Err(GameError::NotNow));
        game.quests.done = QUESTS
            .iter()
            .position(|q| q.id == QuestId::HelpingHand)
            .unwrap();
        // Two kinds only: a tea, from the berries held most.
        assert!(game.actions().contains(&brew(ItemId::Tea)));
        assert!(!game.actions().contains(&brew(ItemId::GreatTea)));
        assert_eq!(
            action(&brew(ItemId::Tea), &game, Lang::Fr),
            "☕ Infuser une tisane (2\u{a0}baies)"
        );
        let events = game.apply(brew(ItemId::Tea)).unwrap();
        assert_eq!(events, [Event::Brewed { item: ItemId::Tea }]);
        assert_eq!(
            describe(&events[0], Lang::Fr),
            "☕ Au feu de camp, deux baies infusent\u{a0}: une tisane rejoint le sac. Elle redonne 30 d'énergie."
        );
        assert_eq!(game.inventory[&ItemId::Tea], 1);
        assert_eq!(game.inventory[&ItemId::SweetBerry], 1);
        assert_eq!(game.inventory[&ItemId::SourBerry], 1);
        // One of each kind: the great tea comes first.
        game.add_item(ItemId::SpicyBerry, 1);
        let great = brew(ItemId::GreatTea);
        assert!(game.actions().contains(&great));
        assert!(!game.actions().contains(&brew(ItemId::Tea)));
        assert_eq!(
            action(&great, &game, Lang::En),
            "☕ Brew a great tea (3 berries)"
        );
        game.apply(great.clone()).unwrap();
        assert_eq!(game.inventory[&ItemId::GreatTea], 1);
        assert!(SEEDS.iter().all(|b| !game.inventory.contains_key(b)));
        assert!(game.apply(great).is_err());
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Brew { .. }))
        );
        // Away from the fire: nothing to brew.
        game.add_item(ItemId::SweetBerry, 5);
        assert!(game.actions().contains(&brew(ItemId::Tea)));
        game.position = world::region(PlaceId::Meadow).center;
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Brew { .. }))
        );
        assert_eq!(game.apply(brew(ItemId::Tea)), Err(GameError::NotNow));
    }

    #[test]
    fn ripe_berries_far_away_are_one_tap_from_the_garden() {
        use crate::text::{Lang, action};
        let mut game = Game::new(4);
        game.position = world::region(PlaceId::Meadow).center;
        // Nothing planted, or not ripe yet: no button.
        assert!(!game.go_actions().contains(&Command::ToGarden));
        assert_eq!(game.apply(Command::ToGarden), Err(GameError::NotNow));
        game.garden.push(Plot {
            item: ItemId::SweetBerry,
            planted: game.walked,
        });
        assert!(!game.garden_ripe());
        assert!(!game.go_actions().contains(&Command::ToGarden));
        // Ripe: one button brings the player back, then picking is there.
        game.walked += GROW;
        assert!(game.garden_ripe());
        assert!(game.go_actions().contains(&Command::ToGarden));
        assert_eq!(
            action(&Command::ToGarden, &game, Lang::Fr),
            "🫐 Retourner au potager"
        );
        game.apply(Command::ToGarden).unwrap();
        assert!(game.at_garden());
        assert!(!game.go_actions().contains(&Command::ToGarden));
        assert!(game.actions().contains(&Command::Harvest));
        assert_eq!(game.apply(Command::ToGarden), Err(GameError::NotNow));
        let before = game
            .inventory
            .get(&ItemId::SweetBerry)
            .copied()
            .unwrap_or(0);
        game.apply(Command::Harvest).unwrap();
        assert_eq!(game.inventory[&ItemId::SweetBerry], before + HARVEST);
    }

    #[test]
    fn a_berry_planted_in_the_garden_ripens_on_the_way_and_gives_three() {
        use crate::text::{Lang, describe};
        let mut game = Game::new(4);
        game.inventory.clear();
        game.add_item(ItemId::SourBerry, 1);
        game.add_item(ItemId::SweetBerry, 2);
        // Far from the camp: nothing to plant.
        game.position = world::region(PlaceId::Meadow).center;
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Plant { .. }))
        );
        assert_eq!(
            game.apply(Command::Plant {
                item: ItemId::SweetBerry
            }),
            Err(GameError::NotNow)
        );
        // By the garden: one button, for the berry held most.
        game.position = [GARDEN[0], GARDEN[1] - 20];
        assert!(game.at_garden());
        let plant = Command::Plant {
            item: ItemId::SweetBerry,
        };
        assert!(game.actions().contains(&plant));
        assert!(!game.actions().contains(&Command::Harvest));
        let events = game.apply(plant.clone()).unwrap();
        assert_eq!(
            events,
            [Event::Planted {
                item: ItemId::SweetBerry
            }]
        );
        let line = describe(&events[0], Lang::Fr);
        assert_eq!(
            line,
            "🌱 Tu plantes une baie douce au potager\u{a0}: elle sera mûre après 200\u{a0}m de marche."
        );
        assert_eq!(
            crate::text::action(&plant, &game, Lang::En),
            "Plant a sweet berry"
        );
        // Written in the adventure at a glance, nothing to remember.
        let adventure = crate::text::adventure(&game, Lang::Fr);
        assert_eq!(
            adventure.last().unwrap(),
            "🌱 Potager\u{a0}: mûre dans 200\u{a0}m"
        );
        // Only berries, only what is held, three plots at most.
        assert_eq!(
            game.apply(Command::Plant { item: ItemId::Tea }),
            Err(GameError::NotNow)
        );
        game.apply(Command::Plant {
            item: ItemId::SourBerry,
        })
        .unwrap();
        game.apply(Command::Plant {
            item: ItemId::SweetBerry,
        })
        .unwrap();
        assert!(
            game.apply(Command::Plant {
                item: ItemId::SweetBerry
            })
            .is_err()
        );
        assert_eq!(game.garden.len(), GARDEN_PLOTS);
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Plant { .. }))
        );
        // Walking: half-way, nothing yet; ripe, said once, wherever the player is.
        let [x, z] = game.position;
        game.walked += GROW / 2;
        assert_eq!(game.garden[0].growth(game.walked), 50);
        assert!(game.apply(Command::Harvest).is_err());
        game.walked += GROW / 2 - 10;
        let events = game.apply(Command::Walk { x: x + 30, z }).unwrap();
        let ripe: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, Event::Ripe { .. }))
            .collect();
        assert_eq!(ripe.len(), 3, "{events:?}");
        assert_eq!(
            describe(ripe[0], Lang::Fr),
            "🫐 Au potager du campement, la baie douce est mûre\u{a0}: tu peux la cueillir."
        );
        let events = game.apply(Command::Walk { x, z }).unwrap();
        assert!(!events.iter().any(|e| matches!(e, Event::Ripe { .. })));
        assert_eq!(
            crate::text::garden(&game, Lang::En),
            "3 ripe berries to pick"
        );
        // Picked: three of each, the plots free again.
        assert!(game.actions().contains(&Command::Harvest));
        let events = game.apply(Command::Harvest).unwrap();
        assert!(events.contains(&Event::Harvested {
            item: ItemId::SweetBerry,
            count: 6
        }));
        assert!(events.contains(&Event::Harvested {
            item: ItemId::SourBerry,
            count: 3
        }));
        assert_eq!(game.inventory[&ItemId::SweetBerry], 6);
        assert!(game.garden.is_empty());
        let adventure = crate::text::adventure(&game, Lang::Fr);
        assert!(!adventure.iter().any(|l| l.starts_with("🌱")));
        assert_eq!(
            describe(&events[0], Lang::Es),
            "🧺 Recoges 6 × baya dulce en el huerto."
        );
        // Kept with the game; an old save has an empty garden.
        game.apply(Command::Plant {
            item: ItemId::SourBerry,
        })
        .unwrap();
        let again = Game::load(&game.save()).unwrap();
        assert_eq!(again.garden, game.garden);
        let mut old: serde_json::Value = serde_json::from_str(&game.save()).unwrap();
        old["game"].as_object_mut().unwrap().remove("garden");
        assert!(Game::load(&old.to_string()).unwrap().garden.is_empty());
    }

    #[test]
    fn after_the_shower_a_rainbow_brings_the_rare_ones_out() {
        use crate::data::Rarity;
        use crate::text::{Lang, describe};
        // The shower ends: the rain stops, and a rainbow shines (both said, in order).
        let mut game = Game::new(5);
        game.walked = RAIN_TO - 5;
        let [x, z] = game.position;
        let events = game.apply(Command::Walk { x: x + 30, z }).unwrap();
        assert!(game.rainbow() && !game.raining());
        let stop = events
            .iter()
            .position(|e| *e == Event::Weather { rain: false });
        let bow = events.iter().position(|e| *e == Event::Rainbow);
        assert!(stop.is_some() && bow > stop, "{events:?}");
        let line = describe(&Event::Rainbow, Lang::Fr);
        assert!(line.starts_with("🌈 Un arc-en-ciel\u{a0}!"), "{line}");
        // Said once: walking on under it, nothing more.
        let events = game.apply(Command::Walk { x, z }).unwrap();
        assert!(!events.contains(&Event::Rainbow));
        // It lasts 80 m, then the sky is plain again; never in the cave.
        game.walked = RAINBOW_TO;
        assert!(!game.rainbow());
        game.walked = RAIN_TO + 10;
        game.position = world::region(PlaceId::Cave).center;
        game.place = PlaceId::Cave;
        assert!(!game.rainbow());
        // Under it, the rare ones show themselves more in the wild lands.
        let rare = |rainbow: bool| {
            let mut count = 0;
            for seed in 0..60 {
                let mut g = Game::new(seed);
                g.walked = if rainbow { RAIN_TO + 10 } else { 0 };
                g.position = [-3300, 9000];
                g.wander();
                count += g
                    .wilds
                    .iter()
                    .filter(|w| !world::in_valley(w.at))
                    .filter(|w| w.species.def().rarity == Rarity::Rare)
                    .count();
            }
            count
        };
        let (plain, bright) = (rare(false), rare(true));
        assert!(bright > plain * 2, "plain {plain}, rainbow {bright}");
    }

    #[test]
    fn the_quests_of_the_camp_and_the_water_show_fishing_the_garden_and_tea() {
        use crate::quest::QUESTS;
        use crate::text::{Lang, quest_goal};
        let at = |id: QuestId| QUESTS.iter().position(|q| q.id == id).unwrap();
        // Between the river and the first evolution: fish once.
        assert_eq!(at(QuestId::FirstCatch), at(QuestId::RiverSong) + 1);
        let mut game = Game::new(3);
        game.quests.done = at(QuestId::FirstCatch);
        assert!(quest_goal(QuestId::FirstCatch, Lang::Fr).contains("«\u{a0}Pêcher\u{a0}»"));
        // Both banks are banks.
        assert!(FISHING_SPOTS.iter().all(|p| world::by_water(*p)));
        // From the meadow, one tap leads to the water, on the side the button says.
        game.position = world::region(PlaceId::Meadow).center;
        assert!(game.actions().contains(&Command::ToQuest));
        assert!(game.spot(&Command::ToQuest).is_some());
        let label = crate::text::action(&Command::ToQuest, &game, Lang::Fr);
        assert!(label.starts_with("📜 Vers l'eau ("), "{label}");
        game.apply(Command::ToQuest).unwrap();
        assert!(game.can_fish());
        assert!(!game.actions().contains(&Command::ToQuest));
        let events = game.apply(Command::Fish).unwrap();
        assert!(events.contains(&Event::QuestCompleted {
            quest: QuestId::FirstCatch
        }));
        // Something may have bitten: back to the camp, in peace.
        game.battle = None;
        // Then the garden of the camp: plant, walk, pick.
        game.quests.done = at(QuestId::GreenThumb);
        // With a berry in the bag, one tap to the garden; there, one to plant it.
        game.position = world::region(PlaceId::Meadow).center;
        game.add_item(ItemId::SweetBerry, 1);
        assert_eq!(
            crate::text::action(&Command::ToQuest, &game, Lang::En)
                .split(" (")
                .next(),
            Some("📜 To the garden")
        );
        game.apply(Command::ToQuest).unwrap();
        assert!(game.at_garden());
        assert!(
            game.actions()
                .iter()
                .any(|c| matches!(c, Command::Plant { .. }))
        );
        game.position = [GARDEN[0], GARDEN[1] - 20];
        game.garden.push(Plot {
            item: ItemId::SweetBerry,
            planted: game.walked,
        });
        game.walked += 100_000;
        let events = game.apply(Command::Harvest).unwrap();
        assert!(events.contains(&Event::QuestCompleted {
            quest: QuestId::GreenThumb
        }));
        // With the villages, the fire of the camp: one tea.
        assert_eq!(at(QuestId::WarmCup), at(QuestId::HelpingHand) + 1);
        game.quests.done = at(QuestId::WarmCup);
        game.position = world::region(PlaceId::Meadow).center;
        game.add_item(ItemId::SourBerry, 2);
        assert_eq!(
            crate::text::action(&Command::ToQuest, &game, Lang::Es)
                .split(" (")
                .next(),
            Some("📜 Hacia el fuego del campamento")
        );
        game.apply(Command::ToQuest).unwrap();
        assert!(game.at_fire());
        game.position = FIRE;
        // No berry left: the goal says where to find some.
        game.inventory.clear();
        let goal = |game: &Game| crate::text::quest_goal_now(game, QuestId::WarmCup, Lang::Fr);
        assert!(
            goal(&game).ends_with("achètes-en à un marchand."),
            "{}",
            goal(&game)
        );
        game.add_item(ItemId::SourBerry, 2);
        assert_eq!(goal(&game), quest_goal(QuestId::WarmCup, Lang::Fr));
        let tea = game
            .actions()
            .into_iter()
            .find(|c| matches!(c, Command::Brew { .. }))
            .unwrap();
        let events = game.apply(tea).unwrap();
        assert!(events.contains(&Event::QuestCompleted {
            quest: QuestId::WarmCup
        }));
        assert_eq!(game.quests.active(), Some(QuestId::FirstDuel));
        // Saved and read again: the counts stay.
        let again = Game::load(&game.save()).unwrap();
        assert_eq!(
            (
                again.journal.fished,
                again.journal.harvested,
                again.journal.brewed
            ),
            (1, 1, 1)
        );
    }

    #[test]
    fn a_place_to_visit_shows_the_next_place_on_the_way() {
        let mut game = Game::new(3);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::WindRider)
            .unwrap();
        let way = |game: &mut Game, from: PlaceId| {
            game.place = from;
            game.position = world::region(from).center;
            game.quest_way()
        };
        assert_eq!(way(&mut game, PlaceId::Camp), Some(PlaceId::Meadow));
        assert_eq!(way(&mut game, PlaceId::Cliffs), Some(PlaceId::Summit));
        assert_eq!(way(&mut game, PlaceId::Summit), None);
        // From the lake, by the cliffs: that one stays out of « Voyager », the grove not.
        assert_eq!(way(&mut game, PlaceId::Lake), Some(PlaceId::Cliffs));
        let actions = game.actions();
        assert!(actions.contains(&Command::Travel { open: true }));
        assert!(actions.contains(&Command::Go {
            to: PlaceId::Cliffs
        }));
        assert!(!actions.contains(&Command::Go { to: PlaceId::Grove }));
        // A quest of another kind: no way shown.
        game.quests.done = 1;
        assert_eq!(game.quests.active(), Some(QuestId::NewFriend));
        assert_eq!(game.quest_way(), None);
    }

    #[test]
    fn one_can_fish_by_the_water_and_see_what_bites() {
        // Not at the camp, nor in the meadow: no water there.
        let mut game = Game::new(3);
        assert!(!game.actions().contains(&Command::Fish));
        game.position = world::region(PlaceId::Meadow).center;
        assert!(!game.actions().contains(&Command::Fish));
        // On the bank of the pond of the lake, yes.
        let ([px, pz], radius, _) = world::POND;
        game.position = [(px * 10.0) as i32, ((pz - radius - 1.0) * 10.0) as i32];
        assert!(game.actions().contains(&Command::Fish));
        // By the lake of the valley: a line is cast, once per spot.
        let mut game = Game::new(3);
        // On the bank of the stream of the valley, by the river: a line is cast, once per
        // spot.
        game.position = [400, 600];
        assert!(world::stream_distance(game.position) <= world::BANK);
        assert!(game.actions().contains(&Command::Fish));
        let (bag, coins) = (game.inventory.values().sum::<u16>(), game.coins);
        let events = game.apply(Command::Fish).unwrap();
        match events[0] {
            Event::Fished {
                catch: Catch::Item { item },
            } => {
                assert_eq!(game.inventory.values().sum::<u16>(), bag + 1);
                assert!(game.inventory[&item] >= 1);
            }
            Event::Fished {
                catch: Catch::Coins { coins: c },
            } => {
                assert!((5..=20).contains(&c));
                assert_eq!(game.coins, coins + c);
            }
            Event::Fished { catch: Catch::Bite } => {
                assert!(matches!(events[1], Event::Encounter { .. }));
                let wild = &game.battle.as_ref().unwrap().wild;
                assert!(wild.is(crate::data::Element::Water));
            }
            ref other => panic!("{other:?}"),
        }
        for lang in crate::text::Lang::ALL {
            assert!(crate::text::describe(&events[0], lang).starts_with("🎣 "));
        }
        game.battle = None;
        assert!(!game.actions().contains(&Command::Fish));
        assert_eq!(game.apply(Command::Fish), Err(GameError::NotNow));
        // Further up the stream, the fish bite again.
        game.position = [490, 1000];
        assert!(world::distance(game.position, [400, 600]) >= FISH_AGAIN);
        assert!(world::by_water(game.position));
        assert!(game.actions().contains(&Command::Fish));
        // Many casts, here and there: every catch comes out, the bites included.
        let mut seen = [false; 3];
        for seed in 0..60 {
            let mut game = Game::new(seed);
            game.position = [400, 600];
            match game.apply(Command::Fish).unwrap()[0] {
                Event::Fished {
                    catch: Catch::Item { .. },
                } => seen[0] = true,
                Event::Fished {
                    catch: Catch::Coins { .. },
                } => seen[1] = true,
                Event::Fished { catch: Catch::Bite } => seen[2] = true,
                _ => unreachable!(),
            }
        }
        assert_eq!(seen, [true; 3]);
        // On the shore of a lake of the wild lands, but not swimming in it.
        let shore = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::by_water(*p) && !world::in_valley(*p))
            .expect("a shore");
        assert!(!world::deep_water(shore));
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .unwrap();
        assert!(!world::by_water(lake));
        // Older saves fish too.
        let mut old = serde_json::to_value(Game::new(1)).unwrap();
        old.as_object_mut().unwrap().remove("fished_at");
        let old: Game = serde_json::from_value(old).unwrap();
        assert_eq!(old.fished_at, None);
    }

    #[test]
    fn one_can_dive_in_a_lake_and_meet_what_lives_there() {
        let mut game = Game::new(12);
        // A lake of the wild lands, deep in its middle.
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .expect("a lake");
        game.position = lake;
        assert!(game.actions().contains(&Command::Dive));
        let events = game.apply(Command::Dive).unwrap();
        assert_eq!(events[0], Event::Dived);
        let battle = game.battle.as_ref().unwrap();
        assert!(battle.wild.is(crate::data::Element::Water));
        // Not on dry land.
        let mut game = Game::new(12);
        assert!(!game.actions().contains(&Command::Dive));
        assert_eq!(game.apply(Command::Dive), Err(GameError::NotNow));
    }

    #[test]
    fn creatures_of_the_water_swim_in_the_lakes_and_the_others_stay_ashore() {
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .expect("a lake");
        let mut wet = 0;
        for seed in 0..12 {
            let mut game = Game::new(seed);
            game.position = lake;
            game.wander();
            for w in &game.wilds {
                if world::in_valley(w.at) {
                    continue;
                }
                let deep = world::deep_water(w.at);
                if crate::kin::aquatic(w.species) {
                    wet += usize::from(deep);
                } else {
                    assert!(!deep, "{:?} in the water", w.species);
                }
            }
        }
        assert!(wet > 5, "{wet}");
    }

    #[test]
    fn one_rides_a_horse_a_bike_a_motorbike_or_a_quad_and_gets_off_for_battles() {
        use crate::data::Mount;
        let mut game = Game::new(7);
        // On foot: the last mount is offered (the horse at first).
        assert!(game.actions().contains(&Command::Ride {
            mount: Mount::Horse
        }));
        assert!(!game.actions().contains(&Command::GetOff));
        assert_eq!(game.apply(Command::GetOff), Err(GameError::NotNow));
        let events = game
            .apply(Command::Ride {
                mount: Mount::Horse,
            })
            .unwrap();
        assert!(events.contains(&Event::Mounted {
            mount: Mount::Horse
        }));
        assert_eq!(game.riding, Some(Mount::Horse));
        // Riding: get off; nothing else to change to yet.
        let actions = game.actions();
        assert!(actions.contains(&Command::GetOff));
        assert!(!actions.iter().any(|c| matches!(c, Command::Ride { .. })));
        // The bike, the motorbike and the quad wait somewhere: only taken right by them.
        assert_eq!(
            game.apply(Command::Ride { mount: Mount::Bike }),
            Err(GameError::NotNow)
        );
        for m in [Mount::Bike, Mount::Motorbike, Mount::Quad] {
            let at = crate::story::parked(m).expect("parked somewhere");
            assert!(world::inside(at) && !world::deep_water(at));
            assert!(
                crate::story::settlement_at(at).is_none(),
                "{m:?} in the houses"
            );
            game.position = [at[0] + 40, at[1] - 30];
            let take = Command::Ride { mount: m };
            assert!(game.actions().contains(&take), "{m:?}");
            for lang in crate::text::Lang::ALL {
                let label = crate::text::action(&take, &game, lang);
                assert!(label.contains("ici") || label.contains("here") || label.contains("aquí"));
                assert!(crate::text::describe(&Event::FoundMount { mount: m }, lang).len() > 10);
            }
            let events = game.apply(take).unwrap();
            assert!(
                events.contains(&Event::FoundMount { mount: m }),
                "{events:?}"
            );
            assert_eq!(game.riding, Some(m));
            assert!(game.mounts.contains(&m));
            assert!(game.parked_near().is_none());
        }
        // All found: change from one to the next without getting off.
        assert_eq!(game.mounts, Mount::ALL.to_vec());
        assert!(game.actions().contains(&Command::Ride {
            mount: Mount::Horse
        }));
        game.apply(Command::Ride {
            mount: Mount::Horse,
        })
        .unwrap();
        assert!(
            game.actions()
                .contains(&Command::Ride { mount: Mount::Bike })
        );
        game.apply(Command::Ride { mount: Mount::Quad }).unwrap();
        assert_eq!(game.mount, Mount::Quad);
        assert_eq!(Mount::Quad.next(), Mount::Horse);
        assert!(Mount::ALL.iter().all(|m| m.speed() > 1.5));
        // Every button and event has words in every language.
        for lang in crate::text::Lang::ALL {
            for c in game.actions() {
                assert!(!crate::text::action(&c, &game, lang).is_empty());
            }
            assert!(crate::text::describe(&Event::Mounted { mount: Mount::Quad }, lang).len() > 10);
            assert!(crate::text::describe(&Event::GotOff, lang).len() > 10);
        }
        let events = game.apply(Command::GetOff).unwrap();
        assert!(events.contains(&Event::GotOff) && game.riding.is_none());
        // The last one is offered next time.
        assert!(
            game.actions()
                .contains(&Command::Ride { mount: Mount::Quad })
        );
        // A battle: the player gets off first.
        let mut game = Game::new(21);
        let meadow = world::region(PlaceId::Meadow).center;
        game.apply(Command::Ride {
            mount: Mount::Horse,
        })
        .unwrap();
        // Riding into the meadow (bumping into a creature on the way, maybe).
        let mut events = game
            .apply(Command::Walk {
                x: meadow[0] + 20,
                z: meadow[1],
            })
            .unwrap();
        if game.battle.is_none() {
            assert_eq!(game.riding, Some(Mount::Horse), "riding through the meadow");
            let id = game.nearby_wilds()[0].id;
            events = game.apply(Command::Approach { id }).unwrap();
        }
        assert!(game.battle.is_some());
        assert!(game.riding.is_none() && events.contains(&Event::GotOff));
        // Not in deep water.
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .expect("a lake");
        let mut game = Game::new(7);
        game.position = lake;
        assert!(
            !game
                .actions()
                .iter()
                .any(|c| matches!(c, Command::Ride { .. }))
        );
        assert_eq!(
            game.apply(Command::Ride { mount: Mount::Bike }),
            Err(GameError::NotNow)
        );
    }

    #[test]
    fn the_bag_sorts_things_by_pocket_and_says_what_to_do_with_them() {
        let mut game = Game::new(5);
        game.team.push(Creature::new(SpeciesId::NERION, 6));
        game.add_item(ItemId::AwakeningSeed, 1);
        game.add_item(ItemId::Tea, 2);
        let before = game.count(ItemId::SweetBerry);
        game.add_item(ItemId::SweetBerry, 3);
        let bag = game.bag();
        let pockets: Vec<_> = bag.iter().map(|e| e.pocket).collect();
        let mut sorted = pockets.clone();
        sorted.sort();
        assert_eq!(pockets, sorted);
        let entry =
            |bag: &[BagEntry], i: ItemId| bag.iter().find(|e| e.item == i).cloned().unwrap();
        // Outside battles: the seed for any creature, the berry not yet.
        assert_eq!(entry(&bag, ItemId::SweetBerry).count, before + 3);
        assert!(entry(&bag, ItemId::SweetBerry).actions.is_empty());
        assert_eq!(entry(&bag, ItemId::AwakeningSeed).actions.len(), 2);
        // A tea only for the one that is tired.
        game.team[1].hp = 1;
        let bag = game.bag();
        assert_eq!(
            entry(&bag, ItemId::Tea).actions,
            vec![Command::UseItem {
                item: ItemId::Tea,
                slot: 1
            }]
        );
        // Every action of the bag is one the game takes.
        for e in &bag {
            for a in &e.actions {
                assert!(game.clone().apply(a.clone()).is_ok(), "{a:?}");
            }
        }
        // In a battle: the berry is offered to the wild creature.
        let wild = game.wilds[0].id;
        game.position = game.wilds[0].at;
        game.apply(Command::Approach { id: wild }).unwrap();
        let bag = game.bag();
        assert!(
            entry(&bag, ItemId::SweetBerry)
                .actions
                .contains(&Command::Befriend {
                    item: Some(ItemId::SweetBerry)
                })
        );
    }

    #[test]
    fn the_whole_team_can_play_together() {
        let mut game = Game::new(5);
        for s in [SpeciesId::NERION, SpeciesId::CENDRIL, SpeciesId::PLUMAL] {
            game.team.push(Creature::new(s, 6));
        }
        game.add_item(ItemId::SpicyBerry, 1);
        // A creature met in the wild: the whole team is there at once.
        let wild = game.wilds[0].id;
        game.position = game.wilds[0].at;
        game.apply(Command::Approach { id: wild }).unwrap();
        assert!(game.battle.as_ref().unwrap().together);
        assert!(game.actions().contains(&Command::Together { on: false }));
        let lumi = Creature::new(SpeciesId::LUMINELLE, 9);
        game.battle.as_mut().unwrap().wild = lumi.clone();
        // One command, every creature of the team attacks, each one in turn.
        let events = game.apply(Command::Fight { slot: 0 }).unwrap();
        let slots: Vec<u8> = events
            .iter()
            .filter_map(|e| match e {
                Event::Moved {
                    side: Side::Ally,
                    slot,
                    target,
                    helper,
                    ..
                } => {
                    assert_eq!(*target, SpeciesId::LUMINELLE);
                    // The one in front attacks, the others lend a hand.
                    assert_eq!(*helper, *slot != 0);
                    Some(*slot)
                }
                _ => None,
            })
            .collect();
        assert_eq!(slots, vec![0, 1, 2, 3], "{events:?}");
        // The wild creature aims at one of them, and not always the one in front.
        let mut aimed = std::collections::BTreeSet::new();
        for _ in 0..12 {
            game.battle.as_mut().unwrap().wild = lumi.clone();
            for c in &mut game.team {
                c.restore();
            }
            for e in game.apply(Command::Fight { slot: 0 }).unwrap() {
                if let Event::Moved {
                    side: Side::Wild,
                    slot,
                    target,
                    ..
                } = e
                {
                    assert_eq!(game.team[slot as usize].species, target);
                    aimed.insert(slot);
                }
            }
        }
        assert!(aimed.len() >= 2, "{aimed:?}");
        assert!(
            crate::text::describe(
                &Event::Moved {
                    side: Side::Wild,
                    species: SpeciesId::LUMINELLE,
                    stage: 0,
                    mv: lumi.moves[0],
                    damage: 3,
                    effect: Effect::Normal,
                    guarded: false,
                    slot: 1,
                    target: SpeciesId::NERION,
                    target_stage: 0,
                    helper: false,
                },
                crate::text::Lang::Fr
            )
            .contains("vise Nérion")
        );
        // The others of the team lend a hand.
        assert!(
            crate::text::describe(
                &Event::Moved {
                    side: Side::Ally,
                    species: SpeciesId::NERION,
                    stage: 0,
                    mv: lumi.moves[0],
                    damage: 3,
                    effect: Effect::Normal,
                    guarded: false,
                    slot: 1,
                    target: SpeciesId::LUMINELLE,
                    target_stage: 0,
                    helper: true,
                },
                crate::text::Lang::Fr
            )
            .contains("donne un coup de pouce")
        );
        // Only the one in front, if the player wants.
        game.apply(Command::Together { on: false }).unwrap();
        game.battle.as_mut().unwrap().wild = lumi.clone();
        let events = game.apply(Command::Fight { slot: 0 }).unwrap();
        assert!(events.iter().all(|e| !matches!(
            e,
            Event::Moved {
                side: Side::Ally,
                slot: 1..,
                ..
            }
        )));
        // Until the wild creature rests: every creature that played learns from it.
        game.apply(Command::Together { on: true }).unwrap();
        game.battle.as_mut().unwrap().wild = Creature::new(SpeciesId::LUMINELLE, 4);
        let xp_before: Vec<u32> = game.team.iter().map(|c| c.xp).collect();
        for _ in 0..40 {
            if game.battle.as_ref().is_none_or(|b| b.resting) {
                break;
            }
            let _ = game.apply(Command::Fight { slot: 0 });
        }
        let grew = game
            .team
            .iter()
            .zip(&xp_before)
            .filter(|(c, x)| c.xp != **x || c.level > 6)
            .count();
        assert!(grew >= 3);
    }

    #[test]
    fn befriending_is_deterministic_and_never_fails() {
        let mut game = Game::new(1);
        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 3),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        game.add_item(ItemId::SpicyBerry, 1);
        let events = game
            .apply(Command::Befriend {
                item: Some(ItemId::SpicyBerry),
            })
            .unwrap();
        assert!(events.contains(&Event::Trust {
            gain: 36,
            value: 36,
            favorite: true
        }));
        assert_eq!(game.count(ItemId::SpicyBerry), 0);
        // « 🔊 Écouter » in a battle: the bars in words first, then the story.
        let said = crate::text::goals_spoken(&game, crate::text::Lang::Fr);
        assert!(
            said.starts_with("Combat. Cendril, niveau 3. Énergie "),
            "{said}"
        );
        assert!(said.contains(" Confiance 36 sur 100. "), "{said}");
        let lead = &game.team[game.lead().unwrap()];
        let name = crate::text::species(lead.species, lead.stage);
        assert!(said.contains(&format!("{name}, niveau ")), "{said}");
        assert!(said.contains("Chapitre"), "{said}");
        // Against Maël: how many creatures he has left, not the trust.
        let battle = game.battle.as_mut().unwrap();
        battle.rival = Some(Vec::new());
        battle.rival_total = 3;
        let said = crate::text::goals_spoken(&game, crate::text::Lang::En);
        assert!(said.contains(" Maël's team: 1 of 3. "), "{said}");
        assert!(!said.contains("Trust"), "{said}");
    }

    #[test]
    fn leaving_and_tiredness_cost_nothing() {
        let mut game = Game::new(5);
        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 25),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        let items = game.inventory.clone();
        let mut tired = false;
        for _ in 0..20 {
            let events = game.apply(Command::Fight { slot: 0 }).unwrap();
            if events.contains(&Event::AllTired) {
                tired = true;
                break;
            }
        }
        assert!(tired);
        assert_eq!(game.place, PlaceId::Camp);
        assert_eq!(game.inventory, items);
        assert!(game.team.iter().all(|c| c.hp == c.max_hp()));

        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 2),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        assert_eq!(game.apply(Command::Leave).unwrap(), vec![Event::Left]);
        assert!(game.battle.is_none());
    }

    #[test]
    fn the_modes_soften_or_harden_the_game() {
        use crate::settings::Mode;
        let hits = |mode: Mode| {
            let mut game = Game::new(9);
            game.settings.set_mode(mode);
            game.battle = Some(Battle {
                wild: Creature::new(SpeciesId::CENDRIL, 8),
                trust: 0,
                resting: false,
                turn: 0,
                healed: false,
                at: [0, 0],
                wild_id: 0,
                together: true,
                rival: None,
                rival_total: 0,
                duel: None,
                foe: None,
                guardian: None,
            });
            let before = game.team[0].hp;
            game.apply(Command::Befriend { item: None }).unwrap();
            before - game.team[0].hp
        };
        assert!(hits(Mode::Gentle) < hits(Mode::Normal));
        assert!(hits(Mode::Normal) < hits(Mode::Hard));
        // Hard: the opponents are a few levels higher, and battles pay more.
        let mut game = Game::new(9);
        let wild = Creature::new(SpeciesId::CENDRIL, 8);
        assert_eq!(game.toughen(wild.clone()), wild);
        game.settings.set_mode(Mode::Hard);
        let tough = game.toughen(wild.clone());
        assert_eq!(tough.level, 8 + HARD_LEVELS);
        assert_eq!((tough.species, tough.sex), (wild.species, wild.sex));
        assert_eq!(tough.hp, tough.max_hp());
        // But Maël's first battle stays as he picks it: it is there to be won.
        let mut first = Game::new(9);
        first.settings.set_mode(Mode::Hard);
        first.story.chapter = 1;
        first.position = crate::story::rival_at(1, 0);
        let kai = first
            .nearby_people()
            .into_iter()
            .find(|n| n.role == crate::story::Role::Story(crate::story::Speaker::Mael))
            .unwrap();
        first.apply(Command::Talk { id: kai.id }).unwrap();
        let his = &first.battle.as_ref().unwrap().wild;
        let picked = &crate::story::rival_team(0, first.team[0].element())[0];
        assert_eq!((his.species, his.level), (picked.species, picked.level));
        let mut events = Vec::new();
        game.earn(10, &mut events);
        assert_eq!(game.coins, 15);
        // The setting offers the three modes, one at a time, and keeps them in the save.
        let choices = game.settings.choices(crate::settings::SettingKey::Gentle);
        assert_eq!(choices.len(), 3);
        assert_eq!(
            choices
                .iter()
                .map(|c| c.settings.mode())
                .collect::<Vec<_>>(),
            Mode::ALL
        );
        assert_eq!(
            Game::load(&game.save()).unwrap().settings.mode(),
            Mode::Hard
        );
        let mut both = game.settings.clone();
        both.gentle = true;
        assert_eq!(both.sanitized().mode(), Mode::Hard);
    }

    #[test]
    fn pets_evolves_and_saves() {
        let mut game = Game::new(3);
        game.team[0].gain_xp(200);
        game.team[0].bond = 20;
        let events = game.apply(Command::Pet { slot: 0 }).unwrap();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::EvolutionReady { .. }))
        );
        assert_eq!(
            game.apply(Command::Pet { slot: 0 }),
            Err(GameError::AlreadyPetted)
        );
        assert!(game.actions().contains(&Command::Evolve { slot: 0 }));
        game.apply(Command::Evolve { slot: 0 }).unwrap();
        assert_eq!(game.team[0].stage, 1);

        let json = game.save();
        let loaded = Game::load(&json).unwrap();
        assert_eq!(loaded, game);
        assert!(Game::load("{}").is_err());
        assert!(matches!(
            Game::load(&json.replacen("\"version\":2", "\"version\":99", 1)),
            Err(LoadError::TooNew(99))
        ));
    }

    #[test]
    fn the_strongest_move_comes_first_in_a_battle() {
        let mut game = Game::new(5);
        let mut reordered = false;
        for species in SpeciesId::ALL.into_iter().take(80) {
            game.battle = Some(Battle {
                wild: Creature::new(species, 5),
                trust: 0,
                resting: false,
                turn: 0,
                healed: false,
                at: [0, 0],
                wild_id: 0,
                together: true,
                rival: None,
                rival_total: 0,
                duel: None,
                foe: None,
                guardian: None,
            });
            let lead = &game.team[game.lead().unwrap()];
            let wild = &game.battle.as_ref().unwrap().wild;
            let slots: Vec<usize> = game
                .actions()
                .into_iter()
                .filter_map(|c| match c {
                    Command::Fight { slot } => Some(slot),
                    _ => None,
                })
                .collect();
            // Every move once, the strongest first.
            let mut sorted = slots.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..lead.moves.len()).collect::<Vec<_>>());
            let strength = |slot: usize| move_strength(lead, wild, lead.moves[slot]);
            assert!(slots.windows(2).all(|w| strength(w[0]) >= strength(w[1])));
            reordered |= slots != sorted;
        }
        assert!(reordered, "some foe changes the order");
    }

    #[test]
    fn one_tap_wins_the_trust_of_a_resting_creature() {
        let mut game = Game::new(9);
        let mut wild = Creature::new(SpeciesId::CENDRIL, 3);
        wild.hp = 0;
        let battle = Battle {
            wild,
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: false,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        };
        // Still playing: one reach at a time.
        game.battle = Some(battle.clone());
        assert!(!game.actions().contains(&Command::BefriendOn));
        assert_eq!(game.apply(Command::BefriendOn), Err(GameError::NotNow));
        // Resting: one tap, and it joins; no berry spent.
        game.battle = Some(Battle {
            resting: true,
            ..battle
        });
        game.add_item(ItemId::SweetBerry, 2);
        let berries = game.count(ItemId::SweetBerry);
        // First, under the thumb; one reach at a time just after.
        let actions = game.actions();
        assert_eq!(actions[0], Command::BefriendOn);
        assert_eq!(actions[1], Command::Befriend { item: None });
        let team = game.team.len();
        let events = game.apply(Command::BefriendOn).unwrap();
        assert!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Trust { .. }))
                .count()
                > 1
        );
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Befriended {
                species: SpeciesId::CENDRIL,
                ..
            }
        )));
        assert!(game.battle.is_none());
        assert_eq!(game.team.len(), team + 1);
        assert_eq!(game.count(ItemId::SweetBerry), berries);
    }

    #[test]
    fn one_tap_plays_the_battle_to_the_end() {
        let mut game = Game::new(6);
        // Not outside a battle.
        assert!(!game.actions().contains(&Command::FightOn));
        assert_eq!(game.apply(Command::FightOn), Err(GameError::NotNow));
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 2),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: false,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        let actions = game.actions();
        let at = actions.iter().position(|c| *c == Command::FightOn).unwrap();
        // Right after the moves.
        assert!(matches!(actions[at - 1], Command::Fight { .. }));
        let events = game.apply(Command::FightOn).unwrap();
        let ally_moves = events
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::Moved {
                        side: Side::Ally,
                        ..
                    }
                )
            })
            .count();
        assert!(ally_moves > 1, "several turns in one tap: {events:?}");
        // It stops when the player has something to choose.
        let tired = events.iter().any(|e| {
            matches!(
                e,
                Event::Tired {
                    side: Side::Ally,
                    ..
                }
            )
        });
        assert!(tired || game.battle.as_ref().is_none_or(|b| b.resting));
        assert!(!game.actions().contains(&Command::FightOn) || tired);
    }

    #[test]
    fn one_finger_on_the_first_button_plays_the_whole_story() {
        // The first button, the one under the thumb and lit first while scanning: tapping
        // only it goes through all the chapters, without losing again and again.
        // And in hard mode too (Maël's first battle could not be won there).
        // (Seed 26 went back to Maël from the camp, where nothing lives to train with.)
        for seed in 0..30 {
            let mut game = Game::new(seed);
            if seed == 8 || seed == 9 {
                game.settings.set_mode(crate::settings::Mode::Hard);
            }
            let mut lost = 0;
            for _ in 0..1500 {
                if game.story.done() {
                    break;
                }
                let first = game.actions()[0].clone();
                let events = game.apply(first.clone()).unwrap_or_else(|e| {
                    panic!("seed {seed}: {first:?} refused ({e:?})");
                });
                if events.contains(&Event::AllTired) {
                    lost += 1;
                }
            }
            assert!(
                game.story.done(),
                "seed {seed}: stuck in chapter {}",
                game.story.chapter
            );
            // Hard mode: alone at level 4, the creatures of the river (6 to 8) still win
            // a few times in chapter 2 (whether to train first there is still to decide).
            let most = if seed == 8 || seed == 9 { 12 } else { 8 };
            assert!(lost <= most, "seed {seed}: {lost} battles lost");
        }
    }

    #[test]
    fn one_finger_on_the_first_button_does_the_quests_too() {
        // The quests: fishing, the garden, the tea, the favours, the duels, the badges. Each
        // one's button comes before exploring; before, the first button explored for ever
        // and the quests stopped at the third.
        for seed in 0..3 {
            let mut game = Game::new(seed);
            for _ in 0..2500 {
                let first = game.actions()[0].clone();
                game.apply(first.clone()).unwrap_or_else(|e| {
                    panic!("seed {seed}: {first:?} refused ({e:?})");
                });
            }
            assert!(
                game.quests.done >= 12,
                "seed {seed}: {} quests, stuck on {:?}",
                game.quests.done,
                game.quests.active()
            );
        }
    }

    #[test]
    fn the_bar_offers_one_evolution_and_one_tea_the_cards_the_rest() {
        let mut game = Game::new(5);
        for s in [SpeciesId::NERION, SpeciesId::CENDRIL, SpeciesId::LUMINELLE] {
            game.team.push(Creature::new(s, 20));
        }
        for c in &mut game.team {
            c.level = 20;
            c.bond = 100;
        }
        game.add_item(ItemId::Tea, 3);
        game.team[1].hp = game.team[1].max_hp() / 2;
        game.team[2].hp = 2;
        game.team[3].hp = game.team[3].max_hp() - 1;
        let actions = game.actions();
        // A whole team ready: one button on the bar, the first of the team.
        let evolve: Vec<&Command> = actions
            .iter()
            .filter(|c| matches!(c, Command::Evolve { .. }))
            .collect();
        assert_eq!(evolve, [&Command::Evolve { slot: 0 }]);
        // Three hurt: one tea, for the one with the least energy left.
        let teas: Vec<&Command> = actions
            .iter()
            .filter(|c| matches!(c, Command::UseItem { item, .. } if item.heal().is_some()))
            .collect();
        assert_eq!(teas.len(), 1);
        assert!(matches!(teas[0], Command::UseItem { slot: 2, .. }));
        // Each card has its own evolution and its teas.
        for slot in 0..game.team.len() {
            assert!(game.team_actions(slot).contains(&Command::Evolve { slot }));
        }
        assert!(game.team_actions(1).iter().any(|c| matches!(
            c,
            Command::UseItem {
                item: ItemId::Tea,
                slot: 1
            }
        )));
        // The first evolved as far as it goes, the next one comes to the bar.
        while game.team[0].can_evolve() {
            game.apply(Command::Evolve { slot: 0 }).unwrap();
        }
        assert!(game.actions().contains(&Command::Evolve { slot: 1 }));
    }

    #[test]
    fn in_a_battle_the_creatures_to_send_in_wait_behind_one_button() {
        let mut game = Game::new(5);
        for s in [SpeciesId::NERION, SpeciesId::CENDRIL, SpeciesId::LUMINELLE] {
            game.team.push(Creature::new(s, 6));
        }
        // Outside a battle: no such menu.
        assert_eq!(
            game.apply(Command::SwitchMenu { open: true }),
            Err(GameError::NotNow)
        );
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 5),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: false,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        game.add_item(ItemId::Tea, 2);
        game.add_item(ItemId::GreatTea, 2);
        game.team[0].hp = 1;
        let actions = game.actions();
        assert!(!actions.iter().any(|c| matches!(c, Command::Switch { .. })));
        assert!(actions.contains(&Command::SwitchMenu { open: true }));
        // One tea for the one in front, the one that fits.
        let teas = actions
            .iter()
            .filter(|c| matches!(c, Command::UseItem { .. }))
            .count();
        assert_eq!(teas, 1);
        // Opened: the three others, and the way back; nothing else, no turn played.
        assert_eq!(game.apply(Command::SwitchMenu { open: true }).unwrap(), []);
        assert_eq!(
            game.actions(),
            vec![
                Command::Switch { slot: 1 },
                Command::Switch { slot: 2 },
                Command::Switch { slot: 3 },
                Command::SwitchMenu { open: false },
            ]
        );
        // Sending one in closes it.
        game.apply(Command::Switch { slot: 2 }).unwrap();
        assert!(!game.switching);
        assert!(game.actions().contains(&Command::SwitchMenu { open: true }));
        // Back without choosing.
        game.apply(Command::SwitchMenu { open: true }).unwrap();
        game.apply(Command::SwitchMenu { open: false }).unwrap();
        assert!(game.actions().contains(&Command::Leave));
        // A single creature to send in: its button, no menu.
        game.team.truncate(2);
        assert!(!game.actions().contains(&Command::SwitchMenu { open: true }));
        assert_eq!(
            game.apply(Command::SwitchMenu { open: true }),
            Err(GameError::NotNow)
        );
    }

    #[test]
    fn a_seed_or_a_tea_given_by_mistake_goes_back_to_the_bag() {
        // The awakening seed waits on the bar: a hand that slipped onto it lost it.
        let mut game = Game::new(3);
        game.add_item(ItemId::AwakeningSeed, 1);
        let before = game.team[0].clone();
        let seed = Command::UseItem {
            item: ItemId::AwakeningSeed,
            slot: 0,
        };
        game.apply(seed.clone()).unwrap();
        assert_eq!(game.team[0].level, before.level + 1);
        assert_eq!(game.count(ItemId::AwakeningSeed), 0);
        let undo = Command::UndoItem { slot: 0 };
        assert_eq!(game.actions()[1], undo);
        let fr = crate::text::Lang::Fr;
        assert_eq!(
            crate::text::action(&undo, &game, fr),
            "↩ Annuler · Graine d'éveil"
        );
        let events = game.apply(undo.clone()).unwrap();
        assert_eq!(game.team[0], before);
        assert_eq!(game.count(ItemId::AwakeningSeed), 1);
        assert_eq!(
            crate::text::describe(&events[0], fr),
            "↩ De retour dans le sac\u{a0}: graine d'éveil."
        );
        assert_eq!(game.apply(undo.clone()), Err(GameError::NotNow));
        // Only right after: any other tap keeps it given.
        game.team[0].hp = 1;
        game.add_item(ItemId::Tea, 1);
        game.apply(Command::UseItem {
            item: ItemId::Tea,
            slot: 0,
        })
        .unwrap();
        game.apply(Command::Pet { slot: 0 }).unwrap();
        assert!(!game.actions().contains(&undo));
        assert_eq!(game.apply(undo), Err(GameError::NotNow));
        assert!(game.team[0].hp > 1);
    }

    #[test]
    fn an_evolution_can_be_undone_right_after() {
        // An evolution is for ever: tapped by mistake (a hand that slipped onto the next
        // button), it can be undone, like a sale or a battle left.
        let mut game = Game::new(3);
        game.team[0].level = 40;
        game.team[0].bond = 100;
        assert!(game.team[0].can_evolve());
        let before = game.team[0].clone();
        game.apply(Command::Evolve { slot: 0 }).unwrap();
        assert_eq!(game.team[0].stage, before.stage + 1);
        // Second on the bar (first, one finger would evolve and undo for ever), and on the
        // creature's card.
        let undo = Command::Unevolve { slot: 0 };
        assert_eq!(game.actions()[1], undo);
        assert!(game.team_actions(0).contains(&undo));
        let fr = crate::text::Lang::Fr;
        assert!(crate::text::action(&undo, &game, fr).starts_with("↩ Annuler l'évolution · "));
        let events = game.apply(undo.clone()).unwrap();
        assert_eq!(game.team[0], before);
        assert!(crate::text::describe(&events[0], fr).contains(" redevient "));
        assert!(!game.actions().contains(&undo));
        assert_eq!(game.apply(undo.clone()), Err(GameError::NotNow));
        // Only right after: any other tap keeps the new form.
        game.apply(Command::Evolve { slot: 0 }).unwrap();
        game.apply(Command::Pet { slot: 0 }).unwrap();
        assert!(!game.actions().contains(&undo));
        assert_eq!(game.apply(undo), Err(GameError::NotNow));
        assert_eq!(game.team[0].stage, before.stage + 1);
    }

    #[test]
    fn a_worn_out_team_rests_before_anything_else() {
        // More than half the battles of one finger began worn out, and nearly all those
        // lost: a creature under half its energy, resting comes first.
        let mut game = Game::new(3);
        game.team[0].hp = game.team[0].max_hp() / 3;
        assert!(game.can_rest());
        assert_eq!(game.actions()[0], Command::Rest);
        // It says why, on the button and first in « 🔊 Écouter ».
        let fr = crate::text::Lang::Fr;
        assert_eq!(
            crate::text::action(&Command::Rest, &game, fr),
            "🛏 Se reposer · énergie basse"
        );
        let said = crate::text::goals_spoken(&game, fr);
        assert!(said.starts_with("Une créature a peu d'énergie"), "{said}");
        game.apply(Command::Rest).unwrap();
        assert_ne!(game.actions()[0], Command::Rest);
        assert_eq!(crate::text::first_why(&game, fr), None);
        // Far from any camp: the way to the nearest shelter.
        game.position = [3_000, 3_000];
        game.team[0].hp = 1;
        if !game.can_rest() {
            assert_eq!(game.actions()[0], Command::Shelter);
        }
    }

    #[test]
    fn the_favours_quest_leads_to_someone_not_helped_yet() {
        use crate::story::{gives_favor, residents, villages};
        // Helping the same person again does not count: one finger helped the same
        // villager three hundred times, the quest never moving.
        let mut game = Game::new(1);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::GoodNeighbour)
            .unwrap();
        let first = game
            .heading()
            .into_iter()
            .find(|s| s.kind == crate::story::SettlementKind::Village)
            .expect("a village to head for");
        for n in residents(&first) {
            if gives_favor(&n) {
                game.helped.insert(n.id);
            }
        }
        let next = game
            .heading()
            .into_iter()
            .find(|s| s.kind == crate::story::SettlementKind::Village)
            .expect("another village");
        assert_ne!(next.index, first.index);
        assert!(
            residents(&next)
                .iter()
                .any(|n| gives_favor(n) && !game.helped.contains(&n.id))
        );
        assert!(villages().count() > 1);
    }

    #[test]
    fn the_next_arena_is_found_even_far_away() {
        use crate::story::{SettlementKind, settlements_near};
        // Far in the wild lands, the arenas around all won, the next one a little beyond
        // the usual search: the tour of the arenas stopped at the fifth badge.
        let mut game = Game::new(1);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|q| q.id == QuestId::ArenaTour)
            .unwrap();
        game.position = [-13_678, -23_379];
        for s in settlements_near(game.position, ARENA_SEARCH) {
            if s.kind == SettlementKind::Arena {
                game.badges.insert(s.index);
            }
        }
        let next = game
            .heading()
            .into_iter()
            .find(|s| s.kind == SettlementKind::Arena)
            .expect("an arena to head for");
        assert!(!game.badges.contains(&next.index));
        assert!(world::distance(game.position, next.at) > ARENA_SEARCH);
        // And it is the quest's button, out of the « Voyager » menu.
        assert!(game.serves_quest(&Command::Head { to: next.index }));
    }

    #[test]
    fn too_weak_for_kai_and_nothing_here_it_goes_to_train() {
        use crate::story::Need;
        // Back at the camp after losing to Maël, nothing wild around: the first button went
        // back to him and lost, three hundred times. Now it leads where creatures live.
        let mut game = Game::new(3);
        game.story.chapter = 5;
        assert_eq!(crate::story::CHAPTERS[5].need, Need::Rival(1));
        game.team[0].level = 4;
        assert!(game.nearby_wilds().is_empty());
        assert!(!game.story_ready());
        let first = game.actions()[0].clone();
        let Command::Go { to } = first else {
            panic!("{first:?}");
        };
        assert!(!crate::kin::wild_table(to).is_empty());
        assert!(
            crate::text::action(&first, &game, crate::text::Lang::Fr).starts_with("📖 S'entraîner"),
        );
        let said = crate::text::goals_spoken(&game, crate::text::Lang::En);
        assert!(
            said.starts_with("Maël is still too strong: train first."),
            "{said}"
        );
        // Once there: exploring trains, Maël waits behind it.
        game.apply(first).unwrap();
        assert!(!game.nearby_wilds().is_empty());
        let actions = game.actions();
        let explore = actions.iter().position(|c| *c == Command::Explore);
        let story = actions
            .iter()
            .position(|c| matches!(c, Command::Follow | Command::Talk { .. }));
        assert!(explore.is_some() && explore < story, "{actions:?}");
        // Strong enough: Maël again, no more training.
        game.team[0].level = 30;
        assert!(game.training_go().is_none());
    }

    #[test]
    fn a_chapter_waiting_for_something_offers_it_first() {
        use crate::story::Need;
        let mut game = Game::new(3);
        // Tama wants a creature of water: the way to where one lives.
        game.story.chapter = 2;
        assert_eq!(crate::story::CHAPTERS[2].need, Need::WaterFriend);
        assert!(
            matches!(game.actions()[0], Command::Seek { species } if species == SpeciesId::NERION)
        );
        assert_eq!(
            crate::text::action(&game.actions()[0], &game, crate::text::Lang::Fr),
            "📖 Chercher une créature d'eau"
        );
        // The lake to see: the way leads right into it, and then the story goes on.
        game.story.chapter = 3;
        for _ in 0..40 {
            if game.place == PlaceId::Lake {
                break;
            }
            // A creature met on the way: past it.
            if game.battle.is_some() {
                game.apply(Command::Leave).unwrap();
                continue;
            }
            // (Going back to the battle just left comes first, to undo it.)
            let first = game
                .actions()
                .into_iter()
                .find(|c| *c != Command::BackToBattle);
            assert_eq!(first, Some(Command::Follow));
            game.apply(Command::Follow).unwrap();
        }
        assert!(game.journal.visited.contains(&PlaceId::Lake));
        // Rongo wants a creature of level 12 in front: one that has it goes there.
        let mut game = Game::new(3);
        game.story.chapter = 6;
        game.team.push(Creature::new(SpeciesId::NERION, 14));
        assert_eq!(game.actions()[0], Command::Reorder { from: 1, to: 0 });
        game.apply(Command::Reorder { from: 1, to: 0 }).unwrap();
        // Oran wants to see Koruval grown: it evolves first, not the others.
        game.story.chapter = 10;
        for c in &mut game.team {
            c.bond = 100;
            c.level = 14;
            c.restore();
        }
        assert_eq!(game.team[1].species, SpeciesId::KORUVAL);
        assert_eq!(game.actions()[0], Command::Evolve { slot: 1 });
        // Resting at the refuge: back in the team first.
        let koruval = game.team.remove(1);
        game.refuge.push(koruval);
        assert_eq!(game.actions()[0], Command::FromRefuge { index: 0 });
    }

    #[test]
    fn the_team_rests_in_towns_villages_and_arenas_when_hurt() {
        let mut game = Game::new(8);
        let mut checked = 0;
        for (at, rests) in [
            ([-2800, 2100], true), // Port-Koru, a town
            ([700, 2800], true),   // Pierrefeu, a village
            ([950, 150], true),    // the first arena
            ([1300, 650], false),  // a house alone
        ] {
            game.position = at;
            game.place = world::region_at(at);
            if place(game.place).camp {
                // A camp: resting there always works, the button shows when
                // someone is hurt.
                assert!(game.can_rest(), "{at:?}");
                game.team[0].hp = game.team[0].max_hp();
                assert!(!game.actions().contains(&Command::Rest), "{at:?}");
                game.team[0].hp = 1;
                assert!(game.actions().contains(&Command::Rest), "{at:?}");
                continue;
            }
            checked += 1;
            game.team[0].hp = game.team[0].max_hp();
            // Nothing to heal: no button for nothing.
            assert!(!game.actions().contains(&Command::Rest), "{at:?}");
            game.team[0].hp = 1;
            assert_eq!(game.actions().contains(&Command::Rest), rests, "{at:?}");
            if rests {
                assert_eq!(game.apply(Command::Rest).unwrap(), vec![Event::Rested]);
                assert_eq!(game.team[0].hp, game.team[0].max_hp());
            } else {
                assert_eq!(game.apply(Command::Rest), Err(GameError::NotNow));
            }
        }
        assert!(checked >= 3);
    }

    #[test]
    fn a_worn_out_team_goes_to_rest_in_one_tap() {
        use crate::text::{Lang, action};
        let mut game = Game::new(8);
        // By a house alone, far from a camp: no rest here.
        game.position = [1300, 650];
        game.place = world::region_at(game.position);
        assert!(!game.can_rest());
        // A little tired: nothing to do yet.
        game.team[0].hp = game.team[0].max_hp() - 1;
        assert!(!game.actions().contains(&Command::Shelter));
        assert_eq!(game.apply(Command::Shelter), Err(GameError::NotNow));
        // Worn out: one tap to the nearest place to rest, named, with how far it is.
        game.team[0].hp = 1;
        assert!(game.actions().contains(&Command::Shelter));
        assert!(!game.actions().contains(&Command::Rest));
        let spot = game.shelter().unwrap();
        let label = action(&Command::Shelter, &game, Lang::Fr);
        assert!(label.starts_with("🛏 Se reposer · "), "{label}");
        assert!(label.ends_with("\u{a0}m)"), "{label}");
        let events = game.apply(Command::Shelter).unwrap();
        assert!(events.contains(&Event::Rested), "{events:?}");
        assert_eq!(game.team[0].hp, game.team[0].max_hp());
        assert!(
            world::distance(game.position, spot.at()) < world::distance([1300, 650], spot.at())
        );
        // Rested: no more button.
        assert!(game.shelter().is_none());
        // In a battle, never.
        game.team[0].hp = 1;
        game.position = [1300, 650];
        game.apply(Command::Explore).ok();
        if game.battle.is_some() {
            assert!(!game.actions().contains(&Command::Shelter));
        }
        // Where the team can rest already, « Se reposer » instead.
        game.battle = None;
        game.position = [-2800, 2100];
        game.place = world::region_at(game.position);
        assert!(game.actions().contains(&Command::Rest));
        assert!(!game.actions().contains(&Command::Shelter));
    }

    #[test]
    fn the_whole_world_is_open_from_the_start() {
        let mut game = Game::new(4);
        for to in [PlaceId::Meadow, PlaceId::Grove] {
            game.apply(Command::Go { to }).unwrap();
        }
        // No wall: the windy heights are there to explore at once.
        assert!(
            game.go_actions()
                .contains(&Command::Go { to: PlaceId::Lake })
        );
        // Several places: behind one button, then alone with the way back.
        let actions = game.actions();
        assert!(actions.contains(&Command::Travel { open: true }));
        assert!(!actions.iter().any(|c| matches!(c, Command::Go { .. })));
        assert_eq!(game.apply(Command::Travel { open: true }).unwrap(), []);
        let mut menu = game.go_actions();
        menu.push(Command::Travel { open: false });
        assert_eq!(game.actions(), menu);
        game.apply(Command::Travel { open: false }).unwrap();
        assert!(game.actions().contains(&Command::Travel { open: true }));
        // Going closes it.
        game.apply(Command::Travel { open: true }).unwrap();
        game.apply(Command::Go { to: PlaceId::Lake }).unwrap();
        assert!(!game.travel);
        assert!(game.can_rest(), "the lake is a camp");
        // And walking north from the grove never stops at a closed region.
        let mut game = Game::new(4);
        game.position = world::region(PlaceId::Grove).center;
        game.place = PlaceId::Grove;
        for _ in 0..200 {
            let to = [game.position[0], game.position[1] + 15];
            stroll(&mut game, to[0], to[1]);
        }
    }

    #[test]
    fn creatures_of_the_team_can_be_put_away_and_brought_out() {
        let mut game = Game::new(8);
        game.team.push(Creature::new(SpeciesId::NERION, 3));
        let stow = Command::Stow {
            slot: 1,
            stowed: true,
        };
        assert!(game.team_actions(1).contains(&stow));
        let events = game.apply(stow.clone()).unwrap();
        assert!(matches!(events[0], Event::Stowed { stowed: true, .. }));
        assert!(game.team[1].stowed);
        assert_eq!(game.apply(stow), Err(GameError::NotNow));
        // All of them may be put away.
        game.apply(Command::Stow {
            slot: 0,
            stowed: true,
        })
        .unwrap();
        assert!(game.team.iter().all(|c| c.stowed));
        let out = Command::Stow {
            slot: 0,
            stowed: false,
        };
        assert!(game.team_actions(0).contains(&out));
        game.apply(out).unwrap();
        assert!(!game.team[0].stowed);
        // Older saves have no such field; it is not written when false.
        let saved = serde_json::to_string(&game.team[0]).unwrap();
        assert!(!saved.contains("stowed"));
        assert!(
            serde_json::to_string(&game.team[1])
                .unwrap()
                .contains("stowed")
        );
    }

    #[test]
    fn a_team_of_seven_in_any_order() {
        let mut game = Game::new(8);
        for s in [
            SpeciesId::NERION,
            SpeciesId::CENDRIL,
            SpeciesId::LUMINELLE,
            SpeciesId::PLUMAL,
            SpeciesId::LITHOR,
            SpeciesId::NERION,
        ] {
            game.team.push(Creature::new(s, 3));
        }
        assert_eq!(game.team.len(), TEAM_SIZE);
        game.refuge.push(Creature::new(SpeciesId::KORUVAL, 2));
        assert_eq!(
            game.apply(Command::FromRefuge { index: 0 }),
            Err(GameError::TeamFull)
        );
        assert!(game.refuge_actions(0).is_empty());
        // Any creature can go anywhere in the order.
        game.apply(Command::Reorder { from: 6, to: 0 }).unwrap();
        assert_eq!(game.team[0].species, SpeciesId::NERION);
        assert_eq!(game.team[1].species, SpeciesId::KORUVAL);
        game.apply(Command::Reorder { from: 1, to: 6 }).unwrap();
        assert_eq!(game.team[6].species, SpeciesId::KORUVAL);
        game.apply(Command::ToRefuge { slot: 6 }).unwrap();
        game.apply(Command::FromRefuge { index: 0 }).unwrap();
        assert_eq!(game.team.len(), 7);
        assert_eq!(game.refuge.len(), 1);
        let entries = game.bestiary();
        assert_eq!(entries.len(), SpeciesId::ALL.len());

        // In a battle: moving the ones behind is free, a new one in front is a switch.
        game.battle = Some(Battle {
            wild: Creature::new(SpeciesId::CENDRIL, 3),
            trust: 0,
            resting: false,
            turn: 0,
            healed: false,
            at: [0, 0],
            wild_id: 0,
            together: true,
            rival: None,
            rival_total: 0,
            duel: None,
            foe: None,
            guardian: None,
        });
        let events = game.apply(Command::Reorder { from: 5, to: 2 }).unwrap();
        assert_eq!(events.len(), 1, "{events:?}");
        let events = game.apply(Command::Reorder { from: 3, to: 0 }).unwrap();
        assert!(events.iter().any(|e| matches!(e, Event::Switched { .. })));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Moved {
                side: Side::Wild,
                ..
            }
        )));
        assert_eq!(
            game.apply(Command::ToRefuge { slot: 1 }),
            Err(GameError::NotNow)
        );
    }

    #[test]
    fn one_tap_at_a_time_leads_to_the_next_person_of_the_story() {
        use crate::story::{Role, Speaker};
        let mut game = Game::new(4);
        // Chapter 3: Tama, far away in Brumeval.
        game.story.chapter = 2;
        let tama = crate::story::speaker_at(Speaker::Tama);
        let mut taps = 0;
        while game.actions().contains(&Command::Follow) {
            let before = world::distance(game.position, tama);
            game.apply(Command::Follow).unwrap();
            // (Whoever is bumped into on the way does not count.)
            game.battle = None;
            assert!(world::distance(game.position, tama) < before);
            taps += 1;
            assert!(taps < 20, "it gets there");
        }
        assert!(taps >= 2, "Brumeval is a few stretches away: {taps}");
        let near = game
            .nearby_people()
            .into_iter()
            .find(|n| n.role == Role::Story(Speaker::Tama))
            .expect("Tama within reach");
        assert!(game.actions().contains(&Command::Talk { id: near.id }));
        assert!(
            crate::text::action(&Command::Talk { id: near.id }, &game, crate::text::Lang::Fr)
                .contains("Tama")
        );
        // A place to see first: the lake.
        game.story.chapter = 3;
        assert_eq!(
            game.story_target().map(|t| t.1),
            Some(None),
            "the lake, not Séréna, while it is not seen"
        );
        game.position = [0, 0];
        let label = crate::text::action(&Command::Follow, &game, crate::text::Lang::Fr);
        assert!(
            label.starts_with("➜ Vers ") && label.contains("\u{a0}m"),
            "{label}"
        );
        // Maël waits where his chapter has him.
        game.story.chapter = 5;
        assert_eq!(
            game.story_target(),
            Some((crate::story::rival_at(5, 0), Some(Speaker::Mael)))
        );
        // Nothing to follow once the story is over.
        game.story.chapter = crate::story::CHAPTERS.len() as u8;
        assert!(!game.actions().contains(&Command::Follow));
        assert_eq!(game.apply(Command::Follow), Err(GameError::NotNow));
    }

    #[test]
    fn every_team_action_is_playable() {
        for seed in 0..20 {
            let mut game = Game::new(seed);
            for s in [SpeciesId::NERION, SpeciesId::CENDRIL, SpeciesId::LUMINELLE] {
                game.team.push(Creature::new(s, 4));
            }
            let mut rng = Rng::new(seed);
            for _ in 0..200 {
                let mut all = game.actions();
                for slot in 0..game.team.len() {
                    all.extend(game.team_actions(slot));
                }
                for index in 0..game.refuge.len() {
                    all.extend(game.refuge_actions(index));
                }
                let command = rng.pick(&all).unwrap().clone();
                let result = game.apply(command.clone());
                assert!(
                    result.is_ok(),
                    "seed {seed}: {command:?} refused: {result:?}"
                );
                assert!(!game.team.is_empty() && game.team.len() <= TEAM_SIZE);
            }
        }
    }

    #[test]
    fn the_open_world_can_be_walked_and_its_creatures_met() {
        let mut game = Game::new(21);
        assert!(game.wilds.len() >= 6, "creatures roam the open regions");
        assert!(game.wilds.iter().all(|w| game.is_open(w.place)));
        // A tap on the ground of the meadow.
        let meadow = world::region(PlaceId::Meadow).center;
        let events = stroll(&mut game, meadow[0] + 20, meadow[1]);
        assert!(events.contains(&Event::Walked {
            x: meadow[0] + 20,
            z: meadow[1]
        }));
        assert!(events.iter().any(|e| matches!(
            e,
            Event::Arrived {
                place: PlaceId::Meadow,
                ..
            }
        )));
        // Walking, not flying: one step at a time.
        assert_eq!(
            game.apply(Command::Walk { x: 99_999, z: 0 }),
            Err(GameError::NotNow)
        );
        // A creature seen in the meadow: walk to it, meet it.
        let w = game.nearby_wilds()[0].clone();
        assert!(
            game.around_actions()
                .contains(&Command::Approach { id: w.id })
        );
        // Several around: behind "Around me", then alone with the way back.
        if game.around_actions().len() >= TRAVEL_MENU {
            let actions = game.actions();
            assert!(actions.contains(&Command::Around { open: true }));
            assert!(
                !actions
                    .iter()
                    .any(|c| matches!(c, Command::Approach { .. } | Command::PickUp { .. }))
            );
            game.apply(Command::Around { open: true }).unwrap();
            let mut menu = game.around_actions();
            menu.push(Command::Around { open: false });
            assert_eq!(game.actions(), menu);
        } else {
            assert!(game.actions().contains(&Command::Approach { id: w.id }));
        }
        let events = game.apply(Command::Approach { id: w.id }).unwrap();
        assert!(!game.around, "meeting closes the menu");
        assert!(events.contains(&Event::Encounter {
            species: w.species,
            level: w.level
        }));
        assert!(world::distance(game.position, w.at) <= 30);
        assert_eq!(game.battle.as_ref().unwrap().at, w.at);
        // Walking away: it keeps roaming where it was.
        if let Some(b) = game.battle.as_mut() {
            b.trust = 3;
            b.resting = true;
        }
        let battle = game.battle.clone();
        game.apply(Command::Leave).unwrap();
        assert!(game.wilds.iter().any(|x| x.id == w.id && x.at == w.at));
        // Walked away by mistake: back to it in one tap (the first button), just as it
        // was, the trust won and the creature resting.
        assert_eq!(game.actions().first(), Some(&Command::BackToBattle));
        assert_eq!(
            game.apply(Command::BackToBattle).unwrap(),
            [Event::BackToBattle]
        );
        assert_eq!(game.battle, battle);
        assert!(game.wilds.iter().all(|x| x.id != w.id));
        assert_eq!(game.apply(Command::BackToBattle), Err(GameError::NotNow));
        game.apply(Command::Leave).unwrap();
        // Anything else first: it is over.
        let l = game.nearby_loot()[0].clone();
        let before = game.count(l.item);
        game.apply(Command::PickUp { id: l.id }).unwrap();
        assert_eq!(game.count(l.item), before + l.count);
        assert!(game.loot.iter().all(|x| x.id != l.id));
        assert_eq!(game.left, None);
        assert!(!game.actions().contains(&Command::BackToBattle));
        // The save keeps the world.
        assert_eq!(Game::load(&game.save()).unwrap(), game);
    }

    #[test]
    fn same_seed_same_game() {
        let play = || {
            let mut game = Game::new(77);
            let mut log = Vec::new();
            for to in [PlaceId::Meadow, PlaceId::River, PlaceId::Cave] {
                log.extend(game.apply(Command::Go { to }).unwrap());
                log.extend(game.apply(Command::Explore).unwrap());
                if game.battle.is_some() {
                    log.extend(game.apply(Command::Leave).unwrap());
                }
            }
            log
        };
        assert_eq!(play(), play());
    }

    #[test]
    fn every_offered_action_is_playable() {
        for seed in 0..30 {
            let mut game = Game::new(seed);
            let mut rng = Rng::new(seed);
            for _ in 0..200 {
                let actions = game.actions();
                assert!(!actions.is_empty());
                let command = rng.pick(&actions).unwrap().clone();
                let result = game.apply(command.clone());
                assert!(
                    result.is_ok(),
                    "seed {seed}: {command:?} refused: {result:?}"
                );
            }
        }
    }
    #[test]
    fn walking_or_riding_into_a_wild_creature_starts_a_battle() {
        use crate::data::Mount;
        let mut game = Game::new(21);
        let w = game.wilds[0].clone();
        game.wilds.retain(|o| o.id == w.id);
        // A few steps before it, then right through it, on horseback.
        game.position = [w.at[0] - 60, w.at[1]];
        game.apply(Command::Ride {
            mount: Mount::Horse,
        })
        .unwrap();
        let events = game
            .apply(Command::Walk {
                x: w.at[0] + 60,
                z: w.at[1],
            })
            .unwrap();
        assert!(
            events.contains(&Event::Bumped { species: w.species }),
            "{events:?}"
        );
        assert!(events.contains(&Event::Encounter {
            species: w.species,
            level: w.level
        }));
        assert!(events.contains(&Event::GotOff));
        assert_eq!(game.battle.as_ref().unwrap().wild_id, w.id);
        for lang in crate::text::Lang::ALL {
            assert!(crate::text::describe(&Event::Bumped { species: w.species }, lang).len() > 10);
        }
        // Left: walking away does not bump into it again at once.
        game.apply(Command::Leave).unwrap();
        let back = [w.at[0] - 60, w.at[1]];
        let events = game
            .apply(Command::Walk {
                x: back[0],
                z: back[1],
            })
            .unwrap();
        assert!(!events.iter().any(|e| matches!(e, Event::Bumped { .. })));
        // Passing by, a few metres away: nothing.
        let mut game = Game::new(21);
        let w = game.wilds[0].clone();
        game.wilds.retain(|o| o.id == w.id);
        game.position = [w.at[0] - 60, w.at[1] + 40];
        let events = game
            .apply(Command::Walk {
                x: w.at[0] + 60,
                z: w.at[1] + 40,
            })
            .unwrap();
        assert!(game.battle.is_none(), "{events:?}");
    }

    #[test]
    fn going_to_the_camp_reads_well() {
        let mut game = Game::new(3);
        game.place = PlaceId::Meadow;
        let go = Command::Go { to: PlaceId::Camp };
        assert_eq!(
            crate::text::action(&go, &game, crate::text::Lang::Fr),
            "Aller au campement"
        );
        let es = crate::text::action(&go, &game, crate::text::Lang::Es);
        assert!(!es.contains("a el "), "{es}");
    }

    /// A walk that goes on past the creatures bumped into on the way.
    fn stroll(game: &mut Game, x: i32, z: i32) -> Vec<Event> {
        let mut events = game.apply(Command::Walk { x, z }).unwrap();
        if game.battle.is_some() {
            events.extend(game.apply(Command::Leave).unwrap());
        }
        events
    }

    #[test]
    fn the_wild_lands_have_no_end_and_are_full_of_life() {
        let mut game = Game::new(5);
        // Far beyond the valley, step by step (from wherever a creature on the way left
        // the player).
        for _ in 0..40 {
            let z = game.position[1] - 400;
            stroll(&mut game, 0, z);
        }
        assert!(!world::in_valley(game.position));
        assert!(game.biome().is_some());
        // The place stays the last one of the valley: no locked region is entered.
        assert_eq!(game.place, PlaceId::Camp);
        let near: Vec<_> = game
            .wilds
            .iter()
            .filter(|w| world::distance(w.at, game.position) <= 450)
            .collect();
        assert!(near.len() >= 4, "{}", near.len());
        assert!(near.iter().any(|w| w.level >= 5), "stronger far away");
        assert!(!game.nearby_wilds().is_empty());
        // What is left behind goes away: the list stays small.
        assert!(game.wilds.len() < 60);
        // A creature of the wild lands can be met.
        let id = game.nearby_wilds()[0].id;
        game.apply(Command::Approach { id }).unwrap();
        assert!(game.battle.is_some());
    }

    #[test]
    fn every_creature_has_a_sex_and_seeds_awaken() {
        let mut game = Game::new(21);
        assert!(game.team[0].sex.is_some());
        assert!(game.wilds.iter().all(|w| w.sex.is_some()));
        // More creatures in the world: five in every open region.
        let meadow = game
            .wilds
            .iter()
            .filter(|w| w.place == PlaceId::Meadow)
            .count();
        assert_eq!(meadow, 5);
        // Every sex shows up among many creatures of one species.
        let sexes: std::collections::BTreeSet<_> = (0..200)
            .map(|i| crate::creature::Sex::of(SpeciesId::LUMINELLE, f64::from(i) / 200.0))
            .map(|s| s.symbol())
            .collect();
        assert_eq!(sexes.len(), 3);
        // An old save without sexes gets them.
        let mut json: serde_json::Value = serde_json::from_str(&game.save()).unwrap();
        json["game"]["team"][0]["sex"] = serde_json::Value::Null;
        let loaded = Game::load(&json.to_string()).unwrap();
        assert!(loaded.team[0].sex.is_some());
        // An awakening seed: one level more, offered while one is in the bag.
        game.add_item(ItemId::AwakeningSeed, 2);
        let level = game.team[0].level;
        let seed = Command::UseItem {
            item: ItemId::AwakeningSeed,
            slot: 0,
        };
        assert!(game.actions().contains(&seed));
        assert!(game.team_actions(0).contains(&seed));
        let events = game.apply(seed.clone()).unwrap();
        assert_eq!(game.team[0].level, level + 1);
        assert!(events.iter().any(|e| matches!(e, Event::LevelUp { .. })));
        game.apply(seed.clone()).unwrap();
        assert_eq!(game.team[0].level, level + 2);
        assert!(!game.actions().contains(&seed));
        assert!(game.apply(seed).is_err());
    }

    #[test]
    fn the_creature_a_quest_names_is_met_often_where_it_lives() {
        // Among all the species of the lake, Luminelle came once in thirty creatures: a game
        // could wait there long. Asked by « Lumières de la nuit », one in four.
        let lumis = |quest: Option<QuestId>| {
            let mut found = 0;
            for seed in 0..40 {
                let mut game = Game::new(seed);
                if let Some(q) = quest {
                    game.quests.done = crate::quest::QUESTS.iter().position(|d| d.id == q).unwrap();
                }
                game.wilds.clear();
                game.populate();
                found += game
                    .wilds
                    .iter()
                    .filter(|w| w.place == PlaceId::Lake && w.species == SpeciesId::LUMINELLE)
                    .count();
            }
            found
        };
        let (asked, not_asked) = (lumis(Some(QuestId::NightLights)), lumis(None));
        // 40 games × 5 creatures of the lake.
        assert!(asked >= 30, "{asked}");
        assert!(not_asked < 20, "{not_asked}");
        // Only where it lives: none by the river.
        let mut game = Game::new(3);
        game.quests.done = crate::quest::QUESTS
            .iter()
            .position(|d| d.id == QuestId::NightLights)
            .unwrap();
        game.wilds.clear();
        game.populate();
        assert!(
            !game
                .wilds
                .iter()
                .any(|w| w.place == PlaceId::River && w.species == SpeciesId::LUMINELLE)
        );
    }

    #[test]
    fn the_quest_names_the_place_its_button_leads_to() {
        // « 📜 Chercher Luminelle » walks to the nearest place where it lives: the quest says
        // that place, not only a farther one (it was asked « au lac aux lucioles » while
        // the button stopped in the meadow).
        for q in crate::quest::QUESTS {
            let crate::quest::Goal::Befriend(Some(species)) = q.goal else {
                continue;
            };
            let mut game = Game::new(5);
            let events = game.apply(Command::Seek { species }).unwrap();
            let Some(Event::Sought {
                place: Some(place), ..
            }) = events.first()
            else {
                panic!("{species:?} {events:?}");
            };
            for lang in crate::text::Lang::ALL {
                let goal = crate::text::quest_goal(q.id, lang).to_lowercase();
                let name = crate::text::place(*place, lang).to_lowercase();
                assert!(goal.contains(&name), "{goal} / {name}");
            }
        }
    }
}
