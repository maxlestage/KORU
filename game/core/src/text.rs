//! Every text of the game in French, English and Spanish: names, moves, items, places,
//! quests, button labels and the messages of every event. The engine only displays them.

use serde::{Deserialize, Serialize};

use crate::data::{Effect, Element, ItemId, MoveId, PlaceId, SpeciesId, Zone};
use crate::game::{Command, Event, Game, Side};
use crate::quest::QuestId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Fr,
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Fr, Lang::En, Lang::Es];

    pub fn parse(code: &str) -> Option<Lang> {
        match code {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            "es" => Some(Lang::Es),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }
}

type T3 = [&'static str; 3];

fn pick(lang: Lang, t: T3) -> &'static str {
    t[lang as usize]
}

/// The name of a creature at a stage of evolution (the same in every language).
pub fn species(id: SpeciesId, stage: u8) -> &'static str {
    let names: [&str; 3] = match id {
        SpeciesId::Kin(i) => crate::kin::kin(i).names,
        SpeciesId::Fernu => ["Fernu", "Fernel", "Fernaro"],
        SpeciesId::Pebbo => ["Pebbo", "Pebbrok", "Pebbalith"],
        SpeciesId::Lumi => ["Lumi", "Lumina", "Luminor"],
        SpeciesId::Ondo => ["Ondo", "Ondalis", "Ondoran"],
        SpeciesId::Braiso => ["Braiso", "Braisel", "Braisaro"],
        SpeciesId::Plumo => ["Plumo", "Plumeo", "Plumaris"],
        SpeciesId::Glimmi => ["Glimmi", "Glimmeo", "Glimmira"],
        SpeciesId::Ruisso => ["Ruisso", "Ruissel", "Ruissaro"],
        SpeciesId::Mousso => ["Mousso", "Moussard", "Moussolith"],
        SpeciesId::Ventou => ["Ventou", "Ventoli", "Ventarys"],
    };
    names[usize::from(stage.min(2))]
}

pub fn element(e: Element, lang: Lang) -> &'static str {
    pick(
        lang,
        match e {
            Element::Plant => ["Végétal", "Plant", "Planta"],
            Element::Stone => ["Pierre", "Stone", "Piedra"],
            Element::Light => ["Lumière", "Light", "Luz"],
            Element::Water => ["Eau", "Water", "Agua"],
            Element::Fire => ["Feu", "Fire", "Fuego"],
            Element::Air => ["Air", "Air", "Aire"],
            Element::Fairy => ["Fée", "Fairy", "Hada"],
            Element::Ice => ["Glace", "Ice", "Hielo"],
        },
    )
}

/// The element(s) of a species, and its rarity in stars: « Végétal · Fée ★★ ».
pub fn kind(species: SpeciesId, lang: Lang) -> String {
    let d = species.def();
    let mut out = element(d.element, lang).to_owned();
    if let Some(second) = d.second {
        out.push_str(" · ");
        out.push_str(element(second, lang));
    }
    let stars = d.rarity.stars();
    if !stars.is_empty() {
        out.push(' ');
        out.push_str(stars);
    }
    out
}

pub fn move_name(m: MoveId, lang: Lang) -> &'static str {
    pick(
        lang,
        match m {
            MoveId::Bump => ["Petit coup", "Bump", "Empujoncito"],
            MoveId::Guard => ["Carapace", "Guard", "Escudo"],
            MoveId::Cheer => ["Courage", "Cheer", "Ánimo"],
            MoveId::LeafGust => ["Rafale de feuilles", "Leaf Gust", "Ráfaga de hojas"],
            MoveId::Pebble => ["Galet roulé", "Rolling Pebble", "Guijarro"],
            MoveId::Glow => ["Éclat", "Glow", "Destello"],
            MoveId::Splash => ["Éclaboussure", "Splash", "Salpicadura"],
            MoveId::Spark => ["Étincelle", "Spark", "Chispa"],
            MoveId::Breeze => ["Brise", "Breeze", "Brisa"],
            MoveId::FernStorm => ["Tempête de fougères", "Fern Storm", "Tormenta de helechos"],
            MoveId::Landslide => ["Éboulis", "Landslide", "Desprendimiento"],
            MoveId::Prism => ["Prisme", "Prism", "Prisma"],
            MoveId::Wave => ["Vague", "Wave", "Ola"],
            MoveId::Blaze => ["Flambée", "Blaze", "Llamarada"],
            MoveId::Gale => ["Bourrasque", "Gale", "Vendaval"],
            MoveId::Twinkle => ["Scintillement", "Twinkle", "Centelleo"],
            MoveId::Starfall => ["Pluie d'étoiles", "Starfall", "Lluvia de estrellas"],
            MoveId::Frost => ["Givre", "Frost", "Escarcha"],
            MoveId::Blizzard => ["Blizzard", "Blizzard", "Ventisca"],
        },
    )
}

pub fn item(i: ItemId, lang: Lang) -> &'static str {
    pick(
        lang,
        match i {
            ItemId::SweetBerry => ["Baie douce", "Sweet berry", "Baya dulce"],
            ItemId::SourBerry => ["Baie acidulée", "Sour berry", "Baya ácida"],
            ItemId::SpicyBerry => ["Baie épicée", "Spicy berry", "Baya picante"],
            ItemId::Tea => ["Tisane", "Herbal tea", "Infusión"],
            ItemId::GreatTea => ["Grande tisane", "Great tea", "Gran infusión"],
            ItemId::AwakeningSeed => ["Graine d'éveil", "Awakening seed", "Semilla del despertar"],
        },
    )
}

/// What a thing of the bag is for.
pub fn item_help(i: ItemId, lang: Lang) -> &'static str {
    pick(
        lang,
        match i {
            ItemId::SweetBerry | ItemId::SourBerry | ItemId::SpicyBerry => [
                "À offrir à une créature sauvage pour gagner sa confiance (sa préférée compte double).",
                "Offer it to a wild creature to win its trust (its favourite counts twice).",
                "Ofrécela a una criatura salvaje para ganar su confianza (su favorita cuenta doble).",
            ],
            ItemId::Tea => [
                "Rend 30 points d'énergie à une créature.",
                "Gives a creature 30 energy back.",
                "Devuelve 30 puntos de energía a una criatura.",
            ],
            ItemId::GreatTea => [
                "Rend toute son énergie à une créature.",
                "Gives a creature all its energy back.",
                "Devuelve toda su energía a una criatura.",
            ],
            ItemId::AwakeningSeed => [
                "La créature qui la mange gagne un niveau.",
                "The creature that eats it grows one level.",
                "La criatura que se la come sube un nivel.",
            ],
        },
    )
}

/// A pocket of the bag.
pub fn pocket(p: crate::data::Pocket, lang: Lang) -> &'static str {
    use crate::data::Pocket;
    pick(
        lang,
        match p {
            Pocket::Berries => ["Baies", "Berries", "Bayas"],
            Pocket::Teas => ["Tisanes", "Teas", "Infusiones"],
            Pocket::Seeds => ["Graines", "Seeds", "Semillas"],
        },
    )
}

pub fn place(p: PlaceId, lang: Lang) -> &'static str {
    pick(
        lang,
        match p {
            PlaceId::Camp => ["Le campement", "The camp", "El campamento"],
            PlaceId::Meadow => ["La prairie", "The meadow", "La pradera"],
            PlaceId::River => ["La rivière", "The river", "El río"],
            PlaceId::Grove => ["La clairière", "The grove", "El claro"],
            PlaceId::Cave => ["La grotte", "The cave", "La cueva"],
            PlaceId::Cliffs => ["Les falaises", "The cliffs", "Los acantilados"],
            PlaceId::Lake => [
                "Le lac aux lucioles",
                "Firefly lake",
                "El lago de las luciérnagas",
            ],
            PlaceId::Summit => ["Le sommet", "The summit", "La cumbre"],
        },
    )
}

/// Where a species can be met, in one line for the bestiary (see
/// [`crate::game::habitat`]): the places, the lands, the water, how rare.
pub fn habitat(s: SpeciesId, lang: Lang) -> String {
    use crate::data::Rarity;
    let h = crate::game::habitat(s);
    let lower = |t: &str| {
        let mut c = t.chars();
        c.next()
            .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
            .unwrap_or_default()
    };
    let legendary = h.rarity == Rarity::Legendary;
    let mut parts: Vec<String> = Vec::new();
    if !h.places.is_empty() {
        parts.push(
            h.places
                .iter()
                .map(|p| lower(place(*p, lang)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if !h.biomes.is_empty() {
        let lands = h
            .biomes
            .iter()
            .map(|b| lower(biome(*b, lang)))
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(if legendary {
            match lang {
                Lang::Fr => format!("{lands}, très loin du camp (plus de 2,5\u{a0}km)"),
                Lang::En => format!("{lands}, very far from the camp (over 2.5\u{a0}km)"),
                Lang::Es => format!("{lands}, muy lejos del campamento (más de 2,5\u{a0}km)"),
            }
        } else {
            lands
        });
    }
    if h.water {
        parts.push(
            pick(
                lang,
                if legendary {
                    [
                        "en plongée dans un lac profond",
                        "diving in a deep lake",
                        "buceando en un lago profundo",
                    ]
                } else {
                    [
                        "au bord de l'eau, et partout sous la pluie",
                        "by the water, and anywhere in the rain",
                        "junto al agua, y en todas partes bajo la lluvia",
                    ]
                },
            )
            .to_owned(),
        );
    }
    let (head, sep) = match lang {
        Lang::Fr => ("🔎 Où la trouver\u{a0}: ", "\u{a0}; "),
        Lang::En => ("🔎 Where to find it: ", "; "),
        Lang::Es => ("🔎 Dónde encontrarla: ", "; "),
    };
    let rarity = match h.rarity {
        Rarity::Common => "",
        Rarity::Uncommon => pick(lang, [" Peu courante.", " Uncommon.", " Poco común."]),
        Rarity::Rare => pick(
            lang,
            [
                " Rare\u{a0}: plus souvent sous un arc-en-ciel.",
                " Rare: more often under a rainbow.",
                " Rara: más a menudo bajo un arcoíris.",
            ],
        ),
        Rarity::Legendary => pick(lang, [" Légendaire.", " Legendary.", " Legendaria."]),
    };
    format!("{head}{}.{rarity}", parts.join(sep))
}

pub fn place_story(p: PlaceId, lang: Lang) -> &'static str {
    pick(
        lang,
        match p {
            PlaceId::Camp => [
                "Un feu doux, des couvertures\u{a0}: ici, tout le monde se repose.",
                "A gentle fire and blankets: here, everyone rests.",
                "Un fuego suave y mantas: aquí todos descansan.",
            ],
            PlaceId::Meadow => [
                "De hautes herbes dansent. Quelque chose crépite plus loin…",
                "Tall grass sways. Something crackles further on…",
                "La hierba alta se mece. Algo chisporrotea más allá…",
            ],
            PlaceId::River => [
                "L'eau chante sur les pierres. Des bulles remontent.",
                "Water sings over the stones. Bubbles rise.",
                "El agua canta sobre las piedras. Suben burbujas.",
            ],
            PlaceId::Grove => [
                "Des fougères se déroulent dans la lumière.",
                "Ferns unfurl in the light.",
                "Los helechos se despliegan en la luz.",
            ],
            PlaceId::Cave => [
                "Il fait frais. Des yeux brillent dans l'ombre.",
                "It is cool. Eyes glow in the shadows.",
                "Hace fresco. Unos ojos brillan en la sombra.",
            ],
            PlaceId::Cliffs => [
                "Le vent siffle entre les rochers. Des plumes tourbillonnent.",
                "Wind whistles between the rocks. Feathers swirl.",
                "El viento silba entre las rocas. Giran plumas.",
            ],
            PlaceId::Lake => [
                "Mille lucioles dansent sur l'eau calme. On peut s'y reposer.",
                "A thousand fireflies dance on still water. You can rest here.",
                "Mil luciérnagas bailan sobre el agua tranquila. Aquí se puede descansar.",
            ],
            PlaceId::Summit => [
                "Tout est là-haut\u{a0}: les nuages, le ciel et toi.",
                "Everything is up here: the clouds, the sky and you.",
                "Todo está aquí arriba: las nubes, el cielo y tú.",
            ],
        },
    )
}

/// A body of a plan, with its article: « un serpent », "a serpent", « una serpiente ».
fn plan_noun(plan: crate::kin::Plan) -> T3 {
    use crate::kin::Plan::*;
    match plan {
        Blob => ["une boule", "a ball", "una bola"],
        Beast => ["une bête", "a beast", "una bestia"],
        Biped => ["un être debout", "a standing being", "un ser erguido"],
        Bird => ["un oiseau", "a bird", "un pájaro"],
        Fish => ["un poisson", "a fish", "un pez"],
        Serpent => ["un serpent", "a serpent", "una serpiente"],
        Bug => ["un insecte", "an insect", "un insecto"],
        Crab => ["un crabe", "a crab", "un cangrejo"],
        Jelly => ["une méduse", "a jellyfish", "una medusa"],
        Golem => ["un colosse", "a colossus", "un coloso"],
        Sprout => ["une pousse", "a sprout", "un brote"],
        Frog => ["une grenouille", "a frog", "una rana"],
        Wisp => ["un esprit", "a spirit", "un espíritu"],
        Dragon => ["un dragon", "a dragon", "un dragón"],
        Turtle => ["une tortue", "a turtle", "una tortuga"],
        Moth => ["un papillon", "a butterfly", "una mariposa"],
    }
}

/// What its last form wears, in a sentence: « Sous sa dernière forme, il porte une
/// crinière, de grandes cornes et une armure. » Empty without marks.
fn marks_sentence(look: &crate::kin::Look) -> [String; 3] {
    use crate::data::Element;
    use crate::kin::mark;
    let emblem = match look.element {
        Element::Plant => [
            "une fleur sur le dos",
            "a flower on its back",
            "una flor en el lomo",
        ],
        Element::Fire => [
            "des flammes sur le dos",
            "flames on its back",
            "llamas en el lomo",
        ],
        Element::Stone | Element::Ice => [
            "des cristaux sur le dos",
            "crystals on its back",
            "cristales en el lomo",
        ],
        Element::Water => [
            "des nageoires sur le dos",
            "fins on its back",
            "aletas en el lomo",
        ],
        Element::Air => [
            "un éventail de plumes",
            "a fan of feathers",
            "un abanico de plumas",
        ],
        Element::Light => [
            "des rayons sur le dos",
            "rays on its back",
            "rayos en el lomo",
        ],
        Element::Fairy => [
            "des pétales sur le dos",
            "petals on its back",
            "pétalos en el lomo",
        ],
    };
    let names: [(u8, [&str; 3]); 6] = [
        (mark::MANE, ["une crinière", "a mane", "una melena"]),
        (
            mark::HORNS,
            ["de grandes cornes", "great horns", "grandes cuernos"],
        ),
        (
            mark::HALO,
            ["un halo de lumière", "a halo of light", "un halo de luz"],
        ),
        (mark::EMBLEM, emblem),
        (mark::TAILS, ["trois queues", "three tails", "tres colas"]),
        (mark::ARMOUR, ["une armure", "armour", "una armadura"]),
    ];
    let worn: Vec<[&str; 3]> = names
        .iter()
        .filter(|(m, _)| look.has(*m))
        .map(|(_, n)| *n)
        .collect();
    if worn.is_empty() {
        return [String::new(), String::new(), String::new()];
    }
    let list = |l: usize, and: &str| -> String {
        let words: Vec<&str> = worn.iter().map(|n| n[l]).collect();
        match words.split_last() {
            Some((last, [])) => (*last).to_owned(),
            Some((last, rest)) => format!("{} {and} {last}", rest.join(", ")),
            None => String::new(),
        }
    };
    // The aura of a last form, of its element.
    let aura = match look.element {
        Element::Plant => ["de feuilles", "of leaves", "de hojas"],
        Element::Fire => ["de flammes", "of flames", "de llamas"],
        Element::Stone => [
            "d'éclats de pierre",
            "of shards of stone",
            "de esquirlas de piedra",
        ],
        Element::Ice => [
            "de cristaux de glace",
            "of ice crystals",
            "de cristales de hielo",
        ],
        Element::Water => ["d'eau", "of water", "de agua"],
        Element::Air => ["de plumes", "of feathers", "de plumas"],
        Element::Light => ["de lumière", "of light", "de luz"],
        Element::Fairy => ["de pétales", "of petals", "de pétalos"],
    };
    [
        format!(
            " Sous sa dernière forme, il porte {}. Une aura {} l'entoure.",
            list(0, "et"),
            aura[0]
        ),
        format!(
            " In its last form, it wears {}. An aura {} surrounds it.",
            list(1, "and"),
            aura[1]
        ),
        format!(
            " En su última forma, lleva {}. Lo rodea un aura {}.",
            list(2, "y"),
            aura[2]
        ),
    ]
}

/// How a line changes as it evolves, in a sentence: « En évoluant, il devient un serpent,
/// puis un dragon. »
fn evolution_sentence(plans: [crate::kin::Plan; 3]) -> [String; 3] {
    let [a, b, c] = plans;
    let (nb, nc) = (plan_noun(b), plan_noun(c));
    if a == b {
        [
            format!("En évoluant, il grandit, puis devient {}.", nc[0]),
            format!("As it evolves, it grows, then becomes {}.", nc[1]),
            format!("Al evolucionar, crece y luego se convierte en {}.", nc[2]),
        ]
    } else if b == c {
        [
            format!("En évoluant, il devient {}, qui grandit encore.", nb[0]),
            format!("As it evolves, it becomes {}, which keeps growing.", nb[1]),
            format!(
                "Al evolucionar, se convierte en {}, que sigue creciendo.",
                nb[2]
            ),
        ]
    } else {
        [
            format!("En évoluant, il devient {}, puis {}.", nb[0], nc[0]),
            format!("As it evolves, it becomes {}, then {}.", nb[1], nc[1]),
            format!(
                "Al evolucionar, se convierte en {} y luego en {}.",
                nb[2], nc[2]
            ),
        ]
    }
}

/// The description of a species, for the bestiary.
pub fn species_story(s: SpeciesId, lang: Lang) -> &'static str {
    use std::sync::OnceLock;
    if let SpeciesId::Kin(i) = s {
        return kin_story(i, lang);
    }
    // Those drawn by hand that take new forms: what they become, after their story.
    static HAND: OnceLock<Vec<(SpeciesId, [&'static str; 3])>> = OnceLock::new();
    let hand = HAND.get_or_init(|| {
        SpeciesId::ALL
            .into_iter()
            .filter(|s| s.is_named())
            .filter_map(|s| {
                let last = crate::kin::look(s, 2)?;
                let (b, c) = (plan_noun(crate::kin::plan(s, 1)?), plan_noun(last.plan));
                let worn = marks_sentence(&last);
                // From its body drawn by hand, it becomes something new, then new again.
                let grows = [
                    format!("En évoluant, il devient {}, puis {}.", b[0], c[0]),
                    format!("As it evolves, it becomes {}, then {}.", b[1], c[1]),
                    format!(
                        "Al evolucionar, se convierte en {} y luego en {}.",
                        b[2], c[2]
                    ),
                ];
                let text = |l: usize| -> &'static str {
                    let lang = [Lang::Fr, Lang::En, Lang::Es][l];
                    Box::leak(
                        format!("{} {}{}", hand_story(s, lang), grows[l], worn[l]).into_boxed_str(),
                    )
                };
                Some((s, [text(0), text(1), text(2)]))
            })
            .collect()
    });
    if let Some((_, t)) = hand.iter().find(|(h, _)| *h == s) {
        return t[lang as usize];
    }
    hand_story(s, lang)
}

/// The story of a species drawn by hand.
fn hand_story(s: SpeciesId, lang: Lang) -> &'static str {
    pick(
        lang,
        match s {
            SpeciesId::Fernu => [
                "Sa queue est une petite fougère enroulée qui se déploie quand il est heureux.",
                "Its tail is a tiny curled fern that unfurls when it is happy.",
                "Su cola es un pequeño helecho enrollado que se despliega cuando está feliz.",
            ],
            SpeciesId::Pebbo => [
                "Il dort beaucoup, roule partout et ne lâche jamais un ami.",
                "Sleeps a lot, rolls everywhere and never lets a friend down.",
                "Duerme mucho, rueda por todas partes y nunca abandona a un amigo.",
            ],
            SpeciesId::Lumi => [
                "Elle éclaire les chemins de nuit et clignote quand un secret est proche.",
                "Lights up paths at night and blinks when a secret is near.",
                "Ilumina los caminos de noche y parpadea cuando hay un secreto cerca.",
            ],
            SpeciesId::Ondo => [
                "Il surfe sur les vagues des rivages et adore les éclaboussures.",
                "Surfs the waves along the shores and loves a good splash.",
                "Surfea las olas de la orilla y le encantan los chapuzones.",
            ],
            SpeciesId::Braiso => [
                "Une petite flamme curieuse, toujours la première partie en exploration.",
                "A curious little flame, always first to set off exploring.",
                "Una llamita curiosa, siempre la primera en salir a explorar.",
            ],
            SpeciesId::Plumo => [
                "Il plane au-dessus des îles et repère les passages cachés.",
                "Glides above the islands and spots hidden passages.",
                "Planea sobre las islas y descubre pasajes ocultos.",
            ],
            SpeciesId::Glimmi => [
                "Un papillon de nuit aux ailes de lanterne\u{a0}: il danse au-dessus du lac.",
                "A moth with lantern wings: it dances above the lake at night.",
                "Una polilla con alas de farol: baila sobre el lago de noche.",
            ],
            SpeciesId::Ruisso => [
                "Une petite loutre joueuse qui glisse sur les galets du ruisseau.",
                "A playful little otter that slides over the pebbles of the stream.",
                "Una nutria juguetona que se desliza por los guijarros del arroyo.",
            ],
            SpeciesId::Mousso => [
                "Un hérisson couvert de mousse\u{a0}: sous ses pas, les champignons poussent.",
                "A hedgehog covered in moss: mushrooms grow where it walks.",
                "Un erizo cubierto de musgo: donde pisa, crecen setas.",
            ],
            // Told by `kin_story`, above.
            SpeciesId::Kin(_) => ["", "", ""],
            SpeciesId::Ventou => [
                "Une boule de duvet portée par le vent, qui rit quand elle tourbillonne.",
                "A ball of fluff carried by the wind, laughing as it twirls.",
                "Una bola de pelusa llevada por el viento, que ríe al girar.",
            ],
        },
    )
}

/// The labels of the interface screens (`creatures`, `team`, `refuge`, `bestiary`,
/// `close`, `seen`, `friend`, `with_you`, `refuge_empty`).
pub fn ui(key: &str, lang: Lang) -> &'static str {
    pick(
        lang,
        match key {
            "creatures" => ["Créatures", "Creatures", "Criaturas"],
            "team" => ["Équipe", "Team", "Equipo"],
            "refuge" => ["Refuge", "Refuge", "Refugio"],
            "bestiary" => ["Bestiaire", "Bestiary", "Bestiario"],
            "close" => ["Fermer", "Close", "Cerrar"],
            "seen" => ["Vue", "Seen", "Vista"],
            "friend" => ["Amie", "Friend", "Amiga"],
            "with_you" => ["avec toi", "with you", "contigo"],
            "refuge_empty" => [
                "Le refuge est vide.",
                "The refuge is empty.",
                "El refugio está vacío.",
            ],
            "settings" => ["Réglages", "Settings", "Ajustes"],
            "xp" => ["Expérience", "Experience", "Experiencia"],
            "male" => ["Mâle", "Male", "Macho"],
            "female" => ["Femelle", "Female", "Hembra"],
            "both" => ["Les deux", "Both", "Ambos"],
            "scan_choose" => ["Choisir", "Choose", "Elegir"],
            "scan_next" => ["Suivant", "Next", "Siguiente"],
            "raining" => ["🌧 Il pleut", "🌧 It's raining", "🌧 Llueve"],
            "seek" => ["🧭 Chercher", "🧭 Look for it", "🧭 Buscarla"],
            // The shelves of the bestiary (`Shelf`).
            "shelf_all" => ["Toutes", "All", "Todas"],
            "shelf_friends" => ["Amies", "Friends", "Amigas"],
            "shelf_seen" => ["Vues", "Seen", "Vistas"],
            "shelf_unknown" => ["À trouver", "To find", "Por encontrar"],
            "listen" => ["🔊 Écouter", "🔊 Listen", "🔊 Escuchar"],
            "shelf_empty" => ["Aucune pour l'instant.", "None yet.", "Ninguna por ahora."],
            "rainbow" => ["🌈 Arc-en-ciel", "🌈 Rainbow", "🌈 Arcoíris"],
            "story_recap" => [
                "Relire l'histoire",
                "Read the story again",
                "Releer la historia",
            ],
            "listen_again" => ["Réécouter", "Listen again", "Escuchar otra vez"],
            "more_actions" => ["Autres actions", "More actions", "Más acciones"],
            "auto_walk" => ["Avancer tout seul", "Walk on its own", "Avanzar solo"],
            "bag" => ["Sac", "Bag", "Bolsa"],
            "bag_empty" => [
                "Ton sac est vide\u{a0}: ramasse ce qui brille par terre\u{a0}!",
                "Your bag is empty: pick up what shines on the ground!",
                "Tu bolsa está vacía: ¡recoge lo que brilla en el suelo!",
            ],
            "bag_nothing_now" => [
                "Rien à en faire pour l'instant.",
                "Nothing to do with it right now.",
                "Nada que hacer con esto por ahora.",
            ],
            "big_map" => ["Grande carte", "Big map", "Mapa grande"],
            "stowed" => ["📦 Rangé", "📦 Put away", "📦 Guardado"],
            "coins" => ["Pièces", "Coins", "Monedas"],
            "badges" => ["Badges d'arène", "Arena badges", "Insignias de arena"],
            "adventure" => ["Ton aventure", "Your adventure", "Tu aventura"],
            "big_map_help" => [
                "Touche un endroit\u{a0}: tu y vas tout seul.",
                "Touch a place: you walk there on your own.",
                "Toca un lugar: vas allí solo.",
            ],
            "map" => [
                "Carte des environs\u{a0}: touche un endroit pour y aller",
                "Map of the surroundings: touch a place to go there",
                "Mapa de los alrededores: toca un lugar para ir allí",
            ],
            "camera_left" => [
                "Tourner la vue à gauche",
                "Turn the view left",
                "Girar la vista a la izquierda",
            ],
            "camera_right" => [
                "Tourner la vue à droite",
                "Turn the view right",
                "Girar la vista a la derecha",
            ],
            "camera_closer" => [
                "Rapprocher la vue",
                "Bring the view closer",
                "Acercar la vista",
            ],
            "camera_further" => ["Éloigner la vue", "Move the view back", "Alejar la vista"],
            "favors" => ["Services demandés", "Favours asked", "Favores pedidos"],
            "break_time" => [
                "☕ Tu joues depuis un moment\u{a0}: c'est le bon moment pour une pause. Étire doucement la main et le bras, bois un peu d'eau. La partie t'attend, rien ne se perd.",
                "☕ You have been playing for a while: a good moment for a break. Gently stretch your hand and arm, drink some water. The game waits for you, nothing is lost.",
                "☕ Llevas un rato jugando: es buen momento para una pausa. Estira suavemente la mano y el brazo, bebe un poco de agua. La partida te espera, no se pierde nada.",
            ],
            "break_ok" => ["D'accord", "All right", "De acuerdo"],
            _ => ["", "", ""],
        },
    )
}

/// The title of a section of the settings screen.
pub fn setting_group(group: crate::settings::SettingGroup, lang: Lang) -> &'static str {
    use crate::settings::SettingGroup as G;
    pick(
        lang,
        match group {
            G::Controls => ["Commandes", "Controls", "Controles"],
            G::Comfort => [
                "Lecture et confort",
                "Reading and comfort",
                "Lectura y comodidad",
            ],
            G::Display => ["Affichage", "Display", "Pantalla"],
            G::Game => ["Partie", "Game", "Partida"],
        },
    )
}

/// The name of a setting.
pub fn setting(key: crate::settings::SettingKey, lang: Lang) -> &'static str {
    use crate::settings::SettingKey as K;
    pick(
        lang,
        match key {
            K::Hand => ["Main qui joue", "Playing hand", "Mano que juega"],
            K::TextSpeed => [
                "Vitesse des textes",
                "Text speed",
                "Velocidad de los textos",
            ],
            K::TargetScale => [
                "Taille des boutons et du texte",
                "Button and text size",
                "Tamaño de botones y texto",
            ],
            K::Haptics => ["Vibrations", "Vibrations", "Vibraciones"],
            K::ReduceMotion => [
                "Réduire les animations",
                "Reduce motion",
                "Reducir animaciones",
            ],
            K::HighContrast => ["Contraste élevé", "High contrast", "Alto contraste"],
            K::Gentle => ["Mode de jeu", "Game mode", "Modo de juego"],
            K::Scan => ["Balayage", "Scanning", "Barrido"],
            K::ScanSpeed => [
                "Vitesse du balayage",
                "Scanning speed",
                "Velocidad del barrido",
            ],
            K::Detail => ["Détails du décor", "Scenery detail", "Detalle del paisaje"],
            K::Character => ["Personnage", "Character", "Personaje"],
            K::ReadAloud => ["Lire à voix haute", "Read aloud", "Leer en voz alta"],
            K::Breaks => ["Rappel de pause", "Break reminder", "Recordatorio de pausa"],
            K::Repeat => [
                "Ignorer les appuis répétés",
                "Ignore repeated taps",
                "Ignorar toques repetidos",
            ],
            K::Hold => ["Durée d'appui", "Hold duration", "Duración de la pulsación"],
            K::EdgeMark => ["Repère sur le bord", "Edge marker", "Marca en el borde"],
            K::Stick => ["Joystick", "Joystick", "Joystick"],
        },
    )
}

/// The label of a choice of a setting.
pub fn setting_value(
    key: crate::settings::SettingKey,
    s: &crate::settings::Settings,
    lang: Lang,
) -> String {
    use crate::settings::{Detail, Hand, SettingKey as K, TextSpeed};
    let on_off = |v: bool| {
        pick(
            lang,
            if v {
                ["Oui", "On", "Sí"]
            } else {
                ["Non", "Off", "No"]
            },
        )
        .to_owned()
    };
    match key {
        K::Hand => pick(
            lang,
            match s.hand {
                Hand::Left => ["Gauche", "Left", "Izquierda"],
                Hand::Right => ["Droite", "Right", "Derecha"],
            },
        )
        .into(),
        K::TextSpeed => pick(
            lang,
            match s.text_speed {
                TextSpeed::Slow => ["Lente", "Slow", "Lenta"],
                TextSpeed::Normal => ["Normale", "Normal", "Normal"],
                TextSpeed::Fast => ["Rapide", "Fast", "Rápida"],
                TextSpeed::Instant => ["Immédiate", "Instant", "Inmediata"],
            },
        )
        .into(),
        K::TargetScale => format!("{} %", s.target_scale),
        K::Haptics => on_off(s.haptics),
        K::ReduceMotion => on_off(s.reduce_motion),
        K::HighContrast => on_off(s.high_contrast),
        K::Gentle => pick(
            lang,
            match s.mode() {
                crate::settings::Mode::Gentle => ["Doux", "Gentle", "Suave"],
                crate::settings::Mode::Normal => ["Normal", "Normal", "Normal"],
                crate::settings::Mode::Hard => ["Difficile", "Hard", "Difícil"],
            },
        )
        .into(),
        K::Scan => on_off(s.scan),
        K::ReadAloud => on_off(s.read_aloud),
        K::Breaks => match (s.break_min, lang) {
            (0, _) => pick(lang, ["Jamais", "Never", "Nunca"]).to_owned(),
            (m, Lang::Fr) => format!("Toutes les {m}\u{a0}min"),
            (m, Lang::En) => format!("Every {m}\u{a0}min"),
            (m, Lang::Es) => format!("Cada {m}\u{a0}min"),
        },
        K::Repeat => match (s.repeat_ms, lang) {
            (0, _) => pick(lang, ["Non", "No", "No"]).to_owned(),
            (ms, Lang::En) => format!("For {}\u{a0}s", seconds(ms, '.')),
            (ms, Lang::Fr) => format!("Pendant {}\u{a0}s", seconds(ms, ',')),
            (ms, Lang::Es) => format!("Durante {}\u{a0}s", seconds(ms, ',')),
        },
        K::Hold => match (s.hold_ms, lang) {
            (0, _) => pick(lang, ["Appui simple", "Simple tap", "Toque simple"]).to_owned(),
            (ms, Lang::En) => format!("Hold {}\u{a0}s", seconds(ms, '.')),
            (ms, Lang::Fr) => format!("Tenir {}\u{a0}s", seconds(ms, ',')),
            (ms, Lang::Es) => format!("Mantener {}\u{a0}s", seconds(ms, ',')),
        },
        K::EdgeMark => {
            use crate::settings::EdgeMark;
            pick(
                lang,
                match s.edge_mark {
                    EdgeMark::Off => ["Aucun", "None", "Ninguna"],
                    EdgeMark::Left => ["À gauche", "On the left", "A la izquierda"],
                    EdgeMark::Right => ["À droite", "On the right", "A la derecha"],
                },
            )
            .to_owned()
        }
        K::Stick => {
            use crate::settings::Stick;
            pick(
                lang,
                match s.stick {
                    Stick::Free => ["Libre", "Free", "Libre"],
                    Stick::Steady => ["Stable", "Steady", "Estable"],
                    Stick::Eight => ["8 directions", "8 directions", "8 direcciones"],
                },
            )
            .to_owned()
        }
        K::Character => match lang {
            Lang::Fr => format!("Personnage {}", u16::from(s.character) + 1),
            Lang::En => format!("Character {}", u16::from(s.character) + 1),
            Lang::Es => format!("Personaje {}", u16::from(s.character) + 1),
        },
        K::Detail => pick(
            lang,
            match s.detail {
                Detail::Light => ["Légers", "Light", "Ligero"],
                Detail::Medium => ["Moyens", "Medium", "Medio"],
                Detail::Rich => ["Riches", "Rich", "Rico"],
            },
        )
        .into(),
        K::ScanSpeed if s.scan_step() => {
            pick(lang, ["Pas à pas", "Step by step", "Paso a paso"]).into()
        }
        K::ScanSpeed => {
            let speed = match s.scan_ms {
                0..=1200 => ["Rapide", "Fast", "Rápido"],
                1201..=2000 => ["Normal", "Normal", "Normal"],
                _ => ["Lent", "Slow", "Lento"],
            };
            let seconds = format!("{:.1}", f32::from(s.scan_ms) / 1000.0);
            let seconds = if lang == Lang::En {
                seconds
            } else {
                seconds.replace('.', ",")
            };
            format!("{} · {seconds} s", pick(lang, speed))
        }
    }
}

/// What a setting does, in one sentence.
/// A setting as the voice reads it (« 🔊 Écouter » on the settings screen): its name, its
/// value now, and what it does. « Durée d'appui : Tenir 0,3 secondes. Un bouton du jeu… »
pub fn setting_spoken(
    key: crate::settings::SettingKey,
    s: &crate::settings::Settings,
    lang: Lang,
) -> String {
    speakable_in(
        &format!(
            "{}{} {}. {}",
            setting(key, lang),
            pick(lang, ["\u{a0}:", ":", ":"]),
            setting_value(key, s, lang).replace(" · ", ", "),
            setting_help(key, lang)
        ),
        lang,
    )
}

pub fn setting_help(key: crate::settings::SettingKey, lang: Lang) -> &'static str {
    use crate::settings::SettingKey as K;
    pick(
        lang,
        match key {
            K::Hand => [
                "Les commandes se placent du côté de cette main.",
                "Controls sit on the side of this hand.",
                "Los controles se colocan del lado de esta mano.",
            ],
            K::TextSpeed => [
                "À quelle vitesse les phrases apparaissent.",
                "How fast sentences appear.",
                "A qué velocidad aparecen las frases.",
            ],
            K::TargetScale => [
                "Des boutons plus grands, plus faciles à toucher, et des textes plus faciles à lire.",
                "Bigger buttons, easier to tap, and texts easier to read.",
                "Botones más grandes, más fáciles de tocar, y textos más fáciles de leer.",
            ],
            K::Haptics => [
                "Le téléphone vibre aux moments importants.",
                "The phone vibrates at important moments.",
                "El teléfono vibra en los momentos importantes.",
            ],
            K::ReduceMotion => [
                "Seuls les mouvements utiles restent.",
                "Only useful movements remain.",
                "Solo quedan los movimientos útiles.",
            ],
            K::HighContrast => [
                "Des couleurs plus franches et des bords nets.",
                "Stronger colours and sharp edges.",
                "Colores más marcados y bordes nítidos.",
            ],
            K::Gentle => [
                "Doux\u{a0}: les créatures sauvages jouent plus doucement. Difficile\u{a0}: des adversaires plus forts, qui frappent plus fort, mais une fois et demie plus de pièces.",
                "Gentle: wild creatures play more gently. Hard: stronger opponents who hit harder, but one and a half times the coins.",
                "Suave: las criaturas salvajes juegan con más suavidad. Difícil: rivales más fuertes que golpean más fuerte, pero una vez y media más monedas.",
            ],
            K::Scan => [
                "Les boutons s'allument tour à tour\u{a0}: un seul grand bouton choisit celui qui brille. Rien à viser. Un contacteur branché marche aussi (Entrée choisit, Espace aussi ou avance pas à pas).",
                "Buttons light up one after another: one big button chooses the lit one. Nothing to aim at. A plugged-in switch works too (Enter chooses, Space too or moves on step by step).",
                "Los botones se iluminan uno tras otro: un solo botón grande elige el iluminado. Nada que apuntar. Un pulsador conectado también sirve (Intro elige, Espacio también o avanza paso a paso).",
            ],
            K::ScanSpeed => [
                "Combien de temps chaque bouton reste allumé. Pas à pas\u{a0}: la lumière avance d'un appui sur «\u{a0}Suivant\u{a0}», sans rien faire à temps.",
                "How long each button stays lit. Step by step: the light moves on with a tap on “Next”, nothing to do in time.",
                "Cuánto tiempo queda iluminado cada botón. Paso a paso: la luz avanza al pulsar «Siguiente», sin prisa.",
            ],
            K::Detail => [
                "Moins de décor\u{a0}: un écran plus calme et un téléphone moins sollicité.",
                "Less scenery: a calmer screen and a lighter load for the phone.",
                "Menos paisaje: una pantalla más tranquila y menos carga para el teléfono.",
            ],
            K::ReadAloud => [
                "Une voix lit ce qui se passe\u{a0}: les paroles des gens, les combats, les découvertes.",
                "A voice reads what happens: what people say, battles, discoveries.",
                "Una voz lee lo que pasa: lo que dice la gente, los combates, los descubrimientos.",
            ],
            K::Breaks => [
                "Un message doux propose une pause pour reposer la main et le bras, après ce temps de jeu.",
                "A gentle message suggests a break to rest the hand and arm, after this much play.",
                "Un mensaje suave propone una pausa para descansar la mano y el brazo, tras este tiempo de juego.",
            ],
            K::Repeat => [
                "Un deuxième appui trop rapide, souvent involontaire (tremblement, raideur), ne compte pas\u{a0}: seul le premier joue.",
                "A second tap that comes too fast, often by accident (tremor, stiffness), does not count: only the first one plays.",
                "Un segundo toque demasiado rápido, a menudo involuntario (temblor, rigidez), no cuenta: solo juega el primero.",
            ],
            K::Hold => [
                "Un bouton du jeu ne joue que s'il est tenu ce temps-là\u{a0}: un effleurement involontaire (spasme, tremblement, paume qui frôle l'écran) ne compte pas. Une barre se remplit pendant l'appui.",
                "A button of the game only plays when held this long: an accidental brush (spasm, tremor, palm touching the screen) does not count. A bar fills up while you hold.",
                "Un botón del juego solo juega si se mantiene este tiempo: un roce involuntario (espasmo, temblor, palma que roza la pantalla) no cuenta. Una barra se llena mientras se mantiene.",
            ],
            K::EdgeMark => [
                "Une bande de couleur vive le long d'un bord de l'écran aide à penser à regarder de ce côté, quand on a tendance à l'oublier.",
                "A bright band along one edge of the screen helps you remember to look on that side, if you tend to overlook it.",
                "Una franja de color vivo en un borde de la pantalla ayuda a acordarse de mirar ese lado, si se suele pasar por alto.",
            ],
            K::Stick => [
                "Stable\u{a0}: les petits gestes involontaires (tremblement, raideur) ne font pas bouger, et le personnage tourne en douceur. 8 directions\u{a0}: en plus, il marche bien droit sans tenir le joystick exactement.",
                "Steady: small involuntary moves (tremor, stiffness) do not move you, and the character turns smoothly. 8 directions: on top of that, it walks straight without holding the joystick exactly.",
                "Estable: los pequeños gestos involuntarios (temblor, rigidez) no te mueven, y el personaje gira con suavidad. 8 direcciones: además, camina recto sin sostener el joystick con exactitud.",
            ],
            K::Character => [
                "Choisis ton personnage parmi 250 jeunes explorateurs et exploratrices.",
                "Choose your character among 250 young explorers.",
                "Elige tu personaje entre 250 jóvenes exploradores y exploradoras.",
            ],
        },
    )
}

/// What a tap made happen, as one text for the device's voice to read (the "read aloud"
/// setting): the sentences of the events, without the pictures (emoji, arrows, dots) a
/// voice would spell out. Empty when there is nothing to say (walking).
pub fn spoken(events: &[Event], lang: Lang) -> String {
    events
        .iter()
        .map(|e| speakable_in(&describe(e, lang), lang))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A sentence as a voice should read it: letters, digits and punctuation kept, pictures
/// dropped, the minus sign of damage written as a dash, spaces tidied.
pub fn speakable(line: &str) -> String {
    const PUNCTUATION: &str = ".,;:!?'\u{2019}\"«»()-–—…¡¿%/";
    let kept: String = line
        .chars()
        .map(|c| if c == '\u{2212}' { '-' } else { c })
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || PUNCTUATION.contains(*c))
        .collect();
    let mut s = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    // A picture inside brackets leaves them empty.
    for empty in ["( )", "()"] {
        s = s.replace(empty, "");
    }
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| c.is_whitespace() || c == '—' || c == '–' || c == '-' || c == '·')
        .to_owned()
}

/// The language of the voice: a BCP 47 tag the browser, iOS and Android understand.
pub fn speech_lang(lang: Lang) -> &'static str {
    pick(lang, ["fr-FR", "en-GB", "es-ES"])
}

/// The keys of [`ui`].
pub const UI_KEYS: [&str; 46] = [
    "story_recap",
    "coins",
    "badges",
    "listen_again",
    "more_actions",
    "auto_walk",
    "map",
    "big_map",
    "big_map_help",
    "stowed",
    "bag",
    "bag_empty",
    "bag_nothing_now",
    "camera_left",
    "camera_right",
    "camera_closer",
    "camera_further",
    "settings",
    "xp",
    "male",
    "female",
    "both",
    "scan_choose",
    "scan_next",
    "raining",
    "rainbow",
    "creatures",
    "team",
    "refuge",
    "bestiary",
    "close",
    "seen",
    "friend",
    "with_you",
    "refuge_empty",
    "favors",
    "break_time",
    "break_ok",
    "adventure",
    "seek",
    "shelf_all",
    "shelf_friends",
    "shelf_seen",
    "shelf_unknown",
    "shelf_empty",
    "listen",
];

/// A button as the voice reads it (scanning with « Lire à voix haute »): the pictures
/// left out, but a price keeps its unit in words, « 15 🪙 » saying « 15 pièces ».
pub fn button_spoken(label: &str, lang: Lang) -> String {
    let coins = ui("coins", lang).to_lowercase();
    let mut said = String::with_capacity(label.len());
    let mut rest = label;
    while let Some(i) = rest.find(" 🪙") {
        let (before, after) = rest.split_at(i);
        said.push_str(before);
        if before.ends_with(|c: char| c.is_ascii_digit()) {
            said.push(' ');
            said.push_str(&coins);
        }
        rest = &after[" 🪙".len()..];
    }
    said.push_str(rest);
    speakable_in(&said, lang)
}

/// A sentence as the voice reads it in `lang`: [`speakable`], with the units of the
/// distances in words.
pub fn speakable_in(line: &str, lang: Lang) -> String {
    let line = units_in_words(&counted_items_in_words(line, lang), lang);
    speakable(&counts_in_words(&abbreviations_in_words(&line, lang), lang))
}

/// A thing of the bag, several of it, as said aloud: « baies douces », « sweet berries »,
/// « bayas dulces ».
pub fn item_plural(i: ItemId, lang: Lang) -> &'static str {
    pick(
        lang,
        match i {
            ItemId::SweetBerry => ["baies douces", "sweet berries", "bayas dulces"],
            ItemId::SourBerry => ["baies acidulées", "sour berries", "bayas ácidas"],
            ItemId::SpicyBerry => ["baies épicées", "spicy berries", "bayas picantes"],
            ItemId::Tea => ["tisanes", "herbal teas", "infusiones"],
            ItemId::GreatTea => ["grandes tisanes", "great teas", "grandes infusiones"],
            ItemId::AwakeningSeed => [
                "graines d'éveil",
                "awakening seeds",
                "semillas del despertar",
            ],
        },
    )
}

/// « 3 × baie douce » as the voice says it: « 3 baies douces » (« 1 baie douce »).
fn counted_items_in_words(line: &str, lang: Lang) -> String {
    let mut out = line.to_owned();
    for i in ItemId::ALL {
        let one = format!("\u{d7} {}", lower_first(item(i, lang)));
        let mut from = 0;
        while let Some(at) = out[from..].find(&one).map(|k| k + from) {
            let digits: String = out[..at]
                .trim_end()
                .chars()
                .rev()
                .take_while(char::is_ascii_digit)
                .collect();
            let name = if digits == "1" {
                lower_first(item(i, lang))
            } else {
                item_plural(i, lang).to_owned()
            };
            out.replace_range(at..at + one.len(), &name);
            from = at + name.len();
        }
    }
    out
}

/// How far the player is, « 8 / 12 » or « 2/3 », in words for the voice: « 8 sur 12 »
/// (of, de), not « two thirds » nor a slash.
fn counts_in_words(line: &str, lang: Lang) -> String {
    let of = pick(lang, ["sur", "of", "de"]);
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '/' {
            // The digits around, the spaces between them left aside.
            let before = out.trim_end_matches([' ', '\u{a0}']).len();
            let digit_before = out[..before].ends_with(|c: char| c.is_ascii_digit());
            let mut after = i + 1;
            while after < chars.len() && (chars[after] == ' ' || chars[after] == '\u{a0}') {
                after += 1;
            }
            if digit_before && chars.get(after).is_some_and(char::is_ascii_digit) {
                out.truncate(before);
                out.push(' ');
                out.push_str(of);
                out.push(' ');
                i = after;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// The level written short in words, for the voice: « (niv. 4) » says « (niveau 4) »,
/// « lv. » « level », « nv. » « nivel ».
fn abbreviations_in_words(line: &str, lang: Lang) -> String {
    // « n° 12 » says « numéro 12 », not « n degré 12 ».
    let (sign, number) = match lang {
        Lang::Fr => ("n°\u{a0}", "numéro "),
        Lang::En => ("No.\u{a0}", "number "),
        Lang::Es => ("n.º\u{a0}", "número "),
    };
    let line = line.replace(sign, number);
    let line = line.as_str();
    let (short, word) = match lang {
        Lang::Fr => ("niv. ", "niveau "),
        Lang::En => ("lv. ", "level "),
        Lang::Es => ("nv. ", "nivel "),
    };
    // « niv. 4 » kept on one line (a no-break space) is said the same.
    let line = line.replace(&short.replace(' ', "\u{a0}"), short);
    let mut out = String::with_capacity(line.len() + 8);
    let mut rest = line.as_str();
    while let Some(i) = rest.find(short) {
        let (before, after) = rest.split_at(i);
        out.push_str(before);
        // A word of its own, not the end of another one.
        let alone = !out.ends_with(char::is_alphanumeric);
        out.push_str(if alone { word } else { short });
        rest = &after[short.len()..];
    }
    out.push_str(rest);
    out
}

/// The units in words, for the voice: « 60 m » says « 60 mètres », « 1,2 km » « 1,2
/// kilomètres », « 0,5 s » « 0,5 secondes », « 20 min » « 20 minutes », « 150 % » « 150
/// pour cent », and « 1 s » « 1 seconde » (a lone « m » or « s » can be read as a letter).
fn units_in_words(line: &str, lang: Lang) -> String {
    // (unit, plural, singular): « 1 seconde », « 0,5 secondes ».
    let units: [(&str, &str, &str); 5] = match lang {
        Lang::Fr => [
            ("km", "kilomètres", "kilomètre"),
            ("min", "minutes", "minute"),
            ("m", "mètres", "mètre"),
            ("s", "secondes", "seconde"),
            ("%", "pour cent", "pour cent"),
        ],
        Lang::En => [
            ("km", "kilometres", "kilometre"),
            ("min", "minutes", "minute"),
            ("m", "metres", "metre"),
            ("s", "seconds", "second"),
            ("%", "percent", "percent"),
        ],
        Lang::Es => [
            ("km", "kilómetros", "kilómetro"),
            ("min", "minutos", "minuto"),
            ("m", "metros", "metro"),
            ("s", "segundos", "segundo"),
            ("%", "por ciento", "por ciento"),
        ],
    };
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let after = &rest[c.len_utf8()..];
        // A space after a number, then the unit alone (not « 2 s'approchent »).
        let unit = if (c == ' ' || c == '\u{a0}') && out.ends_with(|l: char| l.is_ascii_digit()) {
            units.into_iter().find(|(u, _, _)| {
                after.starts_with(u)
                    && !after[u.len()..]
                        .starts_with(|n: char| n.is_alphanumeric() || n == '\'' || n == '\u{2019}')
            })
        } else {
            None
        };
        match unit {
            Some((u, many, one)) => {
                // The number just written: one alone takes the singular.
                let number: String = out
                    .chars()
                    .rev()
                    .take_while(|d| d.is_ascii_digit() || *d == ',' || *d == '.')
                    .collect();
                out.push(' ');
                out.push_str(if number == "1" { one } else { many });
                rest = &after[u.len()..];
            }
            None => {
                out.push(c);
                rest = after;
            }
        }
    }
    out
}

/// A creature of the team or of the refuge as the voice reads it (« 🔊 Écouter »): what
/// the gauges show, in words. « Fernu, niveau 4, femelle. Végétal. Énergie 30 sur 30.
/// Lien 12 sur 100. Expérience 5 sur 40. »
pub fn creature_spoken(c: &crate::Creature, lang: Lang) -> String {
    use crate::creature::Sex;
    let sex = match c.sex() {
        Sex::Male => ["mâle", "male", "macho"],
        Sex::Female => ["femelle", "female", "hembra"],
        Sex::Both => ["mâle et femelle", "male and female", "macho y hembra"],
    };
    let [level, of, energy, bond, xp] = match lang {
        Lang::Fr => ["niveau", "sur", "Énergie", "Lien", "Expérience"],
        Lang::En => ["level", "of", "Energy", "Bond", "Experience"],
        Lang::Es => ["nivel", "de", "Energía", "Vínculo", "Experiencia"],
    };
    let mut line = format!(
        "{}, {level} {}, {}. {}. {energy} {} {of} {}. {bond} {} {of} 100. {xp} {} {of} {}.",
        species(c.species, c.stage),
        c.level,
        pick(lang, sex),
        kind(c.species, lang).replace(" · ", ", "),
        c.hp,
        c.max_hp(),
        c.bond,
        c.xp,
        c.xp_to_next().max(1),
    );
    if c.can_evolve() {
        line.push(' ');
        line.push_str(pick(
            lang,
            ["Elle peut évoluer.", "It can evolve.", "Puede evolucionar."],
        ));
    }
    if c.stowed {
        line.push(' ');
        line.push_str(pick(lang, ["Rangée.", "Put away.", "Guardada."]));
    }
    speakable_in(&line, lang)
}

/// What to do now, as the voice reads it (« 🔊 Écouter » by the story and the quest):
/// in a battle the battle first, then the next step of the story, the quest of the
/// journal, the favours asked.
pub fn goals_spoken(game: &Game, lang: Lang) -> String {
    let mut parts = Vec::new();
    // In a battle, the battle comes first: what the bars and the dots show, in words.
    if let Some(battle) = &game.battle {
        parts.push(battle_spoken(game, battle, lang));
    }
    parts.extend(first_why(game, lang).map(String::from));
    if !game.story.done() {
        parts.push(format!(
            "{}, {}. {}",
            crate::tales::title(lang),
            crate::tales::chapter_label(game.story.chapter, lang),
            crate::tales::goal(game.story.chapter, lang)
        ));
    }
    if let Some(q) = game.quests.active() {
        parts.push(format!(
            "{}. {}",
            quest_title(q, lang),
            quest_goal_now(game, q, lang)
        ));
    }
    let favors = favors(game, lang);
    if !favors.is_empty() {
        parts.push(format!(
            "{}{} {}.",
            ui("favors", lang),
            colon(lang),
            favors.join(if lang == Lang::Fr { "\u{a0}; " } else { "; " })
        ));
    }
    speakable_in(&parts.join(" "), lang)
}

/// Why the first button (the green one, under the thumb) is not what the story asks,
/// when it is not: resting before anything, training before Kaï. Said first by « 🔊
/// Écouter », or the player hears « talk to Kaï » while the button says « rest ».
pub fn first_why(game: &Game, lang: Lang) -> Option<&'static str> {
    let first = game.actions().into_iter().next()?;
    match first {
        Command::Rest | Command::Shelter if game.worn() => Some(pick(
            lang,
            [
                "Une créature a peu d'énergie\u{a0}: repose-toi d'abord.",
                "A creature is low on energy: rest first.",
                "Una criatura tiene poca energía: descansa primero.",
            ],
        )),
        Command::Go { .. } if game.training_go().as_ref() == Some(&first) => Some(pick(
            lang,
            [
                "Kaï est encore trop fort\u{a0}: entraîne-toi d'abord.",
                "Kaï is still too strong: train first.",
                "Kaï todavía es demasiado fuerte: entrena primero.",
            ],
        )),
        _ => None,
    }
}

/// A battle as the voice reads it: the creature met (its energy, the trust won, or how
/// many creatures the other side has left), then the one of the team that fights.
/// « Combat. Lumicorne, niveau 5. Énergie 10 sur 30. Confiance 20 sur 100. Fernu, niveau
/// 4. Énergie 20 sur 36. »
fn battle_spoken(game: &Game, battle: &crate::game::Battle, lang: Lang) -> String {
    let [fight, level, of, energy, trust] = match lang {
        Lang::Fr => ["Combat", "niveau", "sur", "Énergie", "Confiance"],
        Lang::En => ["Battle", "level", "of", "Energy", "Trust"],
        Lang::Es => ["Combate", "nivel", "de", "Energía", "Confianza"],
    };
    let who = |c: &crate::Creature| {
        format!(
            "{}, {level} {}. {energy} {} {of} {}.",
            species(c.species, c.stage),
            c.level,
            c.hp,
            c.max_hp()
        )
    };
    let wild = &battle.wild;
    let mut line = format!("{fight}. {}", who(wild));
    match &battle.rival {
        Some(rest) => {
            let left = rest.len() + usize::from(!wild.is_tired());
            let total = usize::from(battle.rival_total).max(rest.len() + 1);
            let team = if battle.duel.is_some() {
                ["Équipe adverse", "Opponent's team", "Equipo rival"]
            } else {
                ["Équipe de Kaï", "Kaï's team", "Equipo de Kaï"]
            };
            line.push_str(&format!(
                " {}{} {left} {of} {total}.",
                pick(lang, team),
                colon(lang)
            ));
        }
        None => line.push_str(&format!(" {trust} {} {of} 100.", battle.trust)),
    }
    if battle.resting {
        line.push(' ');
        line.push_str(pick(
            lang,
            ["Elle se repose.", "It is resting.", "Está descansando."],
        ));
    }
    if let Some(c) = game.lead().and_then(|l| game.team.get(l)) {
        line.push(' ');
        line.push_str(&who(c));
    }
    line
}

/// A thing of the bag as the voice reads it (« 🔊 Écouter »): its name, how many, what
/// it is for. « Baie douce, 3. Redonne un peu d'énergie… »
pub fn item_spoken(item_id: ItemId, count: u16, lang: Lang) -> String {
    speakable_in(
        &format!(
            "{}, {count}. {}",
            item(item_id, lang),
            item_help(item_id, lang)
        ),
        lang,
    )
}

/// A species of the bestiary as the voice reads it (« 🔊 Écouter »): its name, its
/// element, what it is like and where to find it; for a silhouette, only where to look.
pub fn beast_spoken(e: &crate::game::BestiaryEntry, lang: Lang) -> String {
    let habitat = habitat(e.species, lang);
    let line = if e.seen {
        format!(
            "{}. {}. {} {habitat}",
            species(e.species, e.best_stage),
            // « Végétal, Fée », the stars left out.
            kind(e.species, lang).replace(" · ", ", "),
            species_story(e.species, lang)
        )
    } else {
        format!("{}. {habitat}", unknown_numbered(e.species, lang))
    };
    speakable_in(&line, lang)
}

/// The adventure so far, one line each, to see at a glance where the player is: the
/// story, the species befriended, the places, the quests, the favours, the duels, the
/// badges. « 🤝 Espèces amies : 12 / 493 ».
pub fn adventure(game: &Game, lang: Lang) -> Vec<String> {
    let line = |icon: &str, name: [&'static str; 3], value: String| {
        let name = pick(lang, name);
        match lang {
            Lang::Fr => format!("{icon} {name}\u{a0}: {value}"),
            Lang::En | Lang::Es => format!("{icon} {name}: {value}"),
        }
    };
    let favors: usize = game
        .helped
        .iter()
        .map(|id| game.favors_done.get(id).map_or(1, |d| usize::from(d.0)))
        .sum();
    let total_quests = crate::quest::QUESTS.len();
    let mut lines = vec![
        line(
            "📖",
            ["Histoire", "Story", "Historia"],
            crate::tales::chapter_label(game.story.chapter, lang),
        ),
        line(
            "🤝",
            ["Espèces amies", "Friendly species", "Especies amigas"],
            format!(
                "{} / {}",
                game.journal.befriended.len(),
                crate::data::SpeciesId::ALL.len()
            ),
        ),
        line(
            "🗺️",
            [
                "Lieux de la vallée",
                "Places of the valley",
                "Lugares del valle",
            ],
            format!(
                "{} / {}",
                game.journal.visited.len(),
                crate::data::PLACES.len()
            ),
        ),
        line(
            "📜",
            ["Quêtes", "Quests", "Misiones"],
            format!("{} / {total_quests}", game.quests.done.min(total_quests)),
        ),
        line(
            "🎁",
            ["Services rendus", "Favours done", "Favores hechos"],
            favors.to_string(),
        ),
        line(
            "⚔\u{fe0f}",
            ["Duels gagnés", "Duels won", "Duelos ganados"],
            game.duels_won.len().to_string(),
        ),
        line(
            "🏅",
            ["Badges d'arène", "Arena badges", "Insignias de arena"],
            game.badges.len().to_string(),
        ),
    ];
    // The garden, while something grows there: nothing to remember, it is written here.
    if !game.garden.is_empty() {
        lines.push(line(
            "🌱",
            ["Potager", "Garden", "Huerto"],
            garden(game, lang),
        ));
    }
    lines
}

/// What grows in the garden of the camp: how many are ripe, and how far to walk before
/// the next one is.
pub fn garden(game: &Game, lang: Lang) -> String {
    let ripe = game.garden.iter().filter(|p| p.ripe(game.walked)).count();
    let next = game
        .garden
        .iter()
        .filter(|p| !p.ripe(game.walked))
        .map(|p| {
            (p.planted + crate::game::GROW)
                .saturating_sub(game.walked)
                .div_ceil(10)
        })
        .min();
    let ripe = match (ripe, lang) {
        (0, _) => None,
        (1, Lang::Fr) => Some("1 baie mûre à cueillir".to_owned()),
        (n, Lang::Fr) => Some(format!("{n} baies mûres à cueillir")),
        (1, Lang::En) => Some("1 ripe berry to pick".to_owned()),
        (n, Lang::En) => Some(format!("{n} ripe berries to pick")),
        (1, Lang::Es) => Some("1 baya madura para recoger".to_owned()),
        (n, Lang::Es) => Some(format!("{n} bayas maduras para recoger")),
    };
    match (ripe, next) {
        (Some(r), Some(m)) => match lang {
            Lang::Fr => format!("{r}, la suivante dans {m}\u{a0}m"),
            Lang::En => format!("{r}, the next in {m}\u{a0}m"),
            Lang::Es => format!("{r}, la siguiente en {m}\u{a0}m"),
        },
        (Some(r), None) => r,
        (None, Some(m)) => match lang {
            Lang::Fr => format!("mûre dans {m}\u{a0}m"),
            Lang::En => format!("ripe in {m}\u{a0}m"),
            Lang::Es => format!("madura en {m}\u{a0}m"),
        },
        (None, None) => String::new(),
    }
}

/// The badges won, one line each: « 🏅 L'arène du Feu ».
pub fn badges(game: &Game, lang: Lang) -> Vec<String> {
    game.badges
        .iter()
        .map(|&index| {
            format!(
                "🏅 {}",
                crate::tales::settlement(index, crate::story::SettlementKind::Arena, lang)
            )
        })
        .collect()
}

/// A saved game in one line, to know it before playing it: « Chapitre 3 / 11 · Mousso
/// niv. 12 · 2 badges · 14 espèces amies ». The site shows it before a game kept in a file
/// takes the place of the one being played.
pub fn save_summary(game: &Game, lang: Lang) -> String {
    let mut parts = vec![crate::tales::chapter_label(game.story.chapter, lang)];
    if let Some(c) = game.team.first() {
        let name = species(c.species, c.stage);
        let level = c.level;
        parts.push(match lang {
            Lang::Fr => format!("{name} niv.\u{a0}{level}"),
            Lang::En => format!("{name} lv.\u{a0}{level}"),
            Lang::Es => format!("{name} nv.\u{a0}{level}"),
        });
    }
    let badges = game.badges.len();
    parts.push(match (lang, badges) {
        (Lang::Fr | Lang::En, 1) => "1\u{a0}badge".into(),
        (Lang::Es, 1) => "1\u{a0}insignia".into(),
        (Lang::Fr | Lang::En, n) => format!("{n}\u{a0}badges"),
        (Lang::Es, n) => format!("{n}\u{a0}insignias"),
    });
    let friends = game.journal.befriended.len();
    parts.push(match (lang, friends) {
        (Lang::Fr, 1) => "1\u{a0}espèce amie".into(),
        (Lang::En, 1) => "1\u{a0}friendly species".into(),
        (Lang::Es, 1) => "1\u{a0}especie amiga".into(),
        (Lang::Fr, n) => format!("{n}\u{a0}espèces amies"),
        (Lang::En, n) => format!("{n}\u{a0}friendly species"),
        (Lang::Es, n) => format!("{n}\u{a0}especies amigas"),
    });
    parts.join(" · ")
}

/// How far something is, in metres rounded to ten or in kilometres: « 320 m », « 1,2 km »
/// (the world counts in decimetres). The unit never goes to the next line alone.
/// A short time in seconds, "0,5" or "1", with the decimal separator of the language.
fn seconds(ms: u16, separator: char) -> String {
    let (whole, tenths) = (ms / 1000, ms % 1000 / 100);
    if tenths == 0 {
        whole.to_string()
    } else {
        format!("{whole}{separator}{tenths}")
    }
}

fn distance(game: &Game, target: crate::world::Point, lang: Lang) -> String {
    let m = crate::world::distance(game.position, target) / 10;
    let far = if m >= 1000 {
        format!("{:.1}\u{a0}km", m as f32 / 1000.0)
    } else {
        format!("{}\u{a0}m", (m / 10).max(1) * 10)
    };
    if lang == Lang::En {
        far
    } else {
        far.replace('.', ",")
    }
}

/// The favours still to do, one line each: « Léa, à Port-Koru : 3 × baie douce (2/3) »,
/// and « prête à donner » once the bag holds enough.
pub fn favors(game: &Game, lang: Lang) -> Vec<String> {
    game.favors_asked()
        .into_iter()
        .map(|(npc, it, count, have)| {
            let name = crate::tales::who(npc.role, lang);
            let place = npc
                .home
                .and_then(crate::story::settlement)
                .map(|s| crate::tales::settlement(s.index, s.kind, lang))
                .unwrap_or_default();
            let place = at_place(place, lang);
            let what = item(it, lang).to_lowercase();
            let ready = have >= count;
            match (lang, ready) {
                (Lang::Fr, false) => {
                    format!("{name}, {place}\u{a0}: {count} × {what} ({have}/{count})")
                }
                (Lang::Fr, true) => {
                    format!("{name}, {place}\u{a0}: {count} × {what} — prêt à donner")
                }
                (_, false) => format!("{name}, {place}: {count} × {what} ({have}/{count})"),
                (Lang::En, true) => format!("{name}, {place}: {count} × {what} — ready to give"),
                (Lang::Es, true) => format!("{name}, {place}: {count} × {what} — listo para dar"),
            }
        })
        .collect()
}

/// Where someone lives, after their name: « à Port-Koru », « dans un village », « à la
/// maison de Lila »; “in a house alone”; «en una casa aislada».
fn at_place(place: &str, lang: Lang) -> String {
    let named = !["Un ", "Une ", "A ", "Una ", "La ", "The ", "El ", "L'"]
        .iter()
        .any(|a| place.starts_with(a));
    let place = if named {
        place.to_string()
    } else {
        lower_first(place)
    };
    match lang {
        Lang::Fr if place.starts_with("un ") || place.starts_with("une ") => {
            format!("dans {place}")
        }
        Lang::Fr => format!("à {place}"),
        Lang::En => format!("in {place}"),
        Lang::Es => format!("en {place}"),
    }
}

/// In a battle against Kaï: his team, a full dot for each creature still to play, an
/// empty one for each tired ("Équipe de Kaï : ● ● ○"). None in other battles.
pub fn rival_team(battle: &crate::game::Battle, lang: Lang) -> Option<String> {
    let rest = battle.rival.as_ref()?;
    let left = rest.len() + usize::from(!battle.wild.is_tired());
    let total = usize::from(battle.rival_total).max(rest.len() + 1);
    let dots: Vec<&str> = (0..total)
        .map(|i| if i < left { "●" } else { "○" })
        .collect();
    Some(format!(
        "{} {}",
        if battle.duel.is_some() {
            pick(
                lang,
                ["Équipe adverse\u{a0}:", "Opponent's team:", "Equipo rival:"],
            )
        } else {
            pick(
                lang,
                ["Équipe de Kaï\u{a0}:", "Kaï's team:", "Equipo de Kaï:"],
            )
        },
        dots.join(" ")
    ))
}

/// The name shown for a species never met.
pub fn unknown(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Créature inconnue",
            "Unknown creature",
            "Criatura desconocida",
        ],
    )
}

/// A species not met yet, with its number so the silhouettes of the bestiary are told
/// apart, by eye and by a screen reader: « Créature inconnue n° 12 ».
pub fn unknown_numbered(s: SpeciesId, lang: Lang) -> String {
    let n = s.number();
    match lang {
        Lang::Fr => format!("Créature inconnue n°\u{a0}{n}"),
        Lang::En => format!("Unknown creature No.\u{a0}{n}"),
        Lang::Es => format!("Criatura desconocida n.º\u{a0}{n}"),
    }
}

/// Where the player is: the zone and the place in the valley, or the wild lands and
/// their biome; then a sentence about it.
/// The name of a land of the wild.
/// Where something is on the screen, from the way the camera looks: ahead, then turning
/// clockwise in eight steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bearing {
    Ahead,
    AheadRight,
    Right,
    BehindRight,
    Behind,
    BehindLeft,
    Left,
    AheadLeft,
}

impl Bearing {
    pub const ALL: [Bearing; 8] = [
        Bearing::Ahead,
        Bearing::AheadRight,
        Bearing::Right,
        Bearing::BehindRight,
        Bearing::Behind,
        Bearing::BehindLeft,
        Bearing::Left,
        Bearing::AheadLeft,
    ];
}

/// The side in a few words, after an arrow: « ⬅️ à gauche ».
pub fn bearing(s: Bearing, lang: Lang) -> &'static str {
    match s {
        Bearing::Ahead => pick(lang, ["⬆️ devant", "⬆️ ahead", "⬆️ delante"]),
        Bearing::AheadRight => pick(
            lang,
            [
                "↗️ devant à droite",
                "↗️ ahead, right",
                "↗️ delante a la derecha",
            ],
        ),
        Bearing::Right => pick(lang, ["➡️ à droite", "➡️ right", "➡️ a la derecha"]),
        Bearing::BehindRight => pick(
            lang,
            [
                "↘️ derrière à droite",
                "↘️ behind, right",
                "↘️ detrás a la derecha",
            ],
        ),
        Bearing::Behind => pick(lang, ["⬇️ derrière", "⬇️ behind", "⬇️ detrás"]),
        Bearing::BehindLeft => pick(
            lang,
            [
                "↙️ derrière à gauche",
                "↙️ behind, left",
                "↙️ detrás a la izquierda",
            ],
        ),
        Bearing::Left => pick(lang, ["⬅️ à gauche", "⬅️ left", "⬅️ a la izquierda"]),
        Bearing::AheadLeft => pick(
            lang,
            [
                "↖️ devant à gauche",
                "↖️ ahead, left",
                "↖️ delante a la izquierda",
            ],
        ),
    }
}

pub fn biome(b: crate::world::Biome, lang: Lang) -> &'static str {
    use crate::world::Biome;
    pick(
        lang,
        match b {
            Biome::Plains => ["Les plaines", "The plains", "Las llanuras"],
            Biome::Forest => ["La forêt", "The forest", "El bosque"],
            Biome::Hills => ["Les collines", "The hills", "Las colinas"],
            Biome::Lakes => ["Les lacs", "The lakes", "Los lagos"],
            Biome::Mountains => ["Les montagnes", "The mountains", "Las montañas"],
            Biome::Snow => ["Les neiges", "The snows", "Las nieves"],
        },
    )
}

pub fn whereabouts(game: &Game, lang: Lang) -> (&'static str, &'static str, &'static str) {
    use crate::world::Biome;
    // In a village, a town, at a house: its name.
    if let Some(s) = crate::story::settlement_at(game.position) {
        return (
            pick(
                lang,
                [
                    "Les Terres sauvages",
                    "The Wild Lands",
                    "Las Tierras salvajes",
                ],
            ),
            crate::tales::settlement(s.index, s.kind, lang),
            crate::tales::settlement_kind(s.kind, lang),
        );
    }
    match game.biome() {
        None => (
            zone(crate::data::place(game.place).zone, lang),
            place(game.place, lang),
            place_story(game.place, lang),
        ),
        Some(b) => (
            pick(
                lang,
                [
                    "Les Terres sauvages",
                    "The Wild Lands",
                    "Las Tierras salvajes",
                ],
            ),
            biome(b, lang),
            pick(
                lang,
                match b {
                    Biome::Plains => [
                        "L'herbe ondule jusqu'à l'horizon.",
                        "The grass ripples to the horizon.",
                        "La hierba ondula hasta el horizonte.",
                    ],
                    Biome::Forest => [
                        "Les arbres serrés murmurent au vent.",
                        "Close-set trees whisper in the wind.",
                        "Los árboles apretados susurran al viento.",
                    ],
                    Biome::Hills => [
                        "Des collines rocheuses, des sentiers qui montent.",
                        "Rocky hills and rising trails.",
                        "Colinas rocosas y senderos que suben.",
                    ],
                    Biome::Lakes => [
                        "L'eau brille entre les roseaux.",
                        "Water shines between the reeds.",
                        "El agua brilla entre los juncos.",
                    ],
                    Biome::Mountains => [
                        "Les sommets se dressent, le vent fraîchit.",
                        "Peaks rise, the wind turns cool.",
                        "Las cumbres se alzan, el viento refresca.",
                    ],
                    Biome::Snow => [
                        "Tout est blanc et silencieux.",
                        "All is white and silent.",
                        "Todo es blanco y silencioso.",
                    ],
                },
            ),
        ),
    }
}

pub fn zone(z: Zone, lang: Lang) -> &'static str {
    pick(
        lang,
        match z {
            Zone::FernGlade => [
                "La Clairière des fougères",
                "The Fern Glade",
                "El Claro de los helechos",
            ],
            Zone::WindyHeights => [
                "Les Hauts Vents",
                "The Windy Heights",
                "Las Cumbres del viento",
            ],
        },
    )
}

pub fn quest_title(q: QuestId, lang: Lang) -> &'static str {
    pick(
        lang,
        match q {
            QuestId::FirstSteps => ["Premiers pas", "First steps", "Primeros pasos"],
            QuestId::NewFriend => ["Un nouvel ami", "A new friend", "Un nuevo amigo"],
            QuestId::RiverSong => [
                "Le chant de la rivière",
                "The river's song",
                "La canción del río",
            ],
            QuestId::GrowTogether => ["Grandir ensemble", "Growing together", "Crecer juntos"],
            QuestId::DeepCave => [
                "Le cœur de la grotte",
                "The heart of the cave",
                "El corazón de la cueva",
            ],
            QuestId::NightLights => ["Lumières de la nuit", "Night lights", "Luces de la noche"],
            QuestId::WindRider => ["Dans le vent", "Riding the wind", "En el viento"],
            QuestId::FullJournal => [
                "Le journal complet",
                "The full journal",
                "El diario completo",
            ],
            QuestId::FirstCatch => ["Au bord de l'eau", "By the water", "A la orilla del agua"],
            QuestId::GreenThumb => ["La main verte", "Green fingers", "Mano verde"],
            QuestId::WarmCup => ["Une tisane chaude", "A warm cup", "Una infusión caliente"],
            QuestId::HelpingHand => ["Un coup de main", "A helping hand", "Echar una mano"],
            QuestId::FirstDuel => ["Premier duel", "First duel", "Primer duelo"],
            QuestId::FirstBadge => ["Le premier badge", "The first badge", "La primera insignia"],
            QuestId::GoodNeighbour => ["Le bon voisin", "The good neighbour", "El buen vecino"],
            QuestId::ArenaTrio => ["Trois badges", "Three badges", "Tres insignias"],
            QuestId::ArenaTour => [
                "Le tour des arènes",
                "The tour of the arenas",
                "La vuelta a las arenas",
            ],
            QuestId::Journal12 => [
                "Le carnet s'épaissit",
                "A thicker journal",
                "El diario engorda",
            ],
            QuestId::Journal25 => [
                "Vingt-cinq amis",
                "Twenty-five friends",
                "Veinticinco amigos",
            ],
            QuestId::Journal50 => ["Cinquante amis", "Fifty friends", "Cincuenta amigos"],
            QuestId::Journal100 => ["Cent amis", "A hundred friends", "Cien amigos"],
            QuestId::Journal200 => [
                "Deux cents amis",
                "Two hundred friends",
                "Doscientos amigos",
            ],
            QuestId::Journal300 => [
                "Trois cents amis",
                "Three hundred friends",
                "Trescientos amigos",
            ],
            QuestId::EveryFriend => [
                "Ami de toutes les créatures",
                "Friend of every creature",
                "Amigo de todas las criaturas",
            ],
        },
    )
}

pub fn quest_goal(q: QuestId, lang: Lang) -> &'static str {
    pick(
        lang,
        match q {
            QuestId::FirstSteps => [
                "Va jusqu'à la prairie.",
                "Walk to the meadow.",
                "Ve hasta la pradera.",
            ],
            QuestId::NewFriend => [
                "Gagne la confiance d'une créature sauvage.",
                "Earn the trust of a wild creature.",
                "Gánate la confianza de una criatura salvaje.",
            ],
            QuestId::RiverSong => [
                "Lie-toi d'amitié avec Ondo, à la rivière.",
                "Befriend Ondo, by the river.",
                "Hazte amigo de Ondo, en el río.",
            ],
            QuestId::GrowTogether => [
                "Fais évoluer une de tes créatures.",
                "Help one of your creatures evolve.",
                "Haz evolucionar a una de tus criaturas.",
            ],
            QuestId::DeepCave => [
                "Apaise 10 créatures sauvages.",
                "Calm 10 wild creatures.",
                "Calma a 10 criaturas salvajes.",
            ],
            QuestId::NightLights => [
                "Lie-toi d'amitié avec Lumi, de la prairie au lac aux lucioles.",
                "Befriend Lumi, from the meadow to firefly lake.",
                "Hazte amigo de Lumi, de la pradera al lago de las luciérnagas.",
            ],
            QuestId::WindRider => [
                "Grimpe jusqu'au sommet des Hauts Vents.",
                "Climb to the summit of the Windy Heights.",
                "Sube hasta la cumbre de las Cumbres del viento.",
            ],
            QuestId::FullJournal => [
                "Lie-toi d'amitié avec six espèces différentes.",
                "Befriend six different species.",
                "Hazte amigo de seis especies diferentes.",
            ],
            QuestId::FirstCatch => [
                "Au bord d'une rivière ou d'un lac, appuie sur «\u{a0}Pêcher\u{a0}».",
                "By a river or a lake, tap \"Fish\".",
                "A la orilla de un río o de un lago, toca «\u{a0}Pescar\u{a0}».",
            ],
            QuestId::GreenThumb => [
                "Plante une baie au potager du campement, marche un peu, puis cueille-la.",
                "Plant a berry in the camp garden, walk a little, then pick it.",
                "Planta una baya en el huerto del campamento, camina un poco y recógela.",
            ],
            QuestId::WarmCup => [
                "Près du feu du campement, fais infuser deux baies.",
                "By the camp fire, steep two berries into a tea.",
                "Junto al fuego del campamento, prepara una infusión con dos bayas.",
            ],
            QuestId::HelpingHand => [
                "Rends service à quelqu'un d'un village\u{a0}: parle à ses habitants.",
                "Do a favour for someone in a village: talk to the people there.",
                "Haz un favor a alguien de un pueblo: habla con sus habitantes.",
            ],
            QuestId::FirstDuel => [
                "Gagne un duel contre quelqu'un d'un village.",
                "Win a duel against someone in a village.",
                "Gana un duelo contra alguien de un pueblo.",
            ],
            QuestId::FirstBadge => [
                "Bats les dresseurs d'une arène, puis son champion, et gagne son badge.",
                "Beat the challengers of an arena, then its champion, and win their badge.",
                "Vence a los retadores de una arena, luego a su campeón, y gana su insignia.",
            ],
            QuestId::GoodNeighbour => [
                "Rends service à Brumeval, à Port-Koru et à Pierrefeu.",
                "Do a favour in Brumeval, Port-Koru and Pierrefeu.",
                "Haz un favor en Brumeval, Port-Koru y Pierrefeu.",
            ],
            QuestId::ArenaTrio => [
                "Gagne le badge de trois arènes\u{a0}: «\u{a0}🧭 Voyager\u{a0}» mène à la plus proche.",
                "Win the badge of three arenas: “🧭 Travel” leads to the nearest one.",
                "Gana la insignia de tres arenas: «🧭 Viajar» lleva a la más cercana.",
            ],
            QuestId::ArenaTour => [
                "Gagne huit badges d'arène, plus loin dans les Terres sauvages.",
                "Win eight arena badges, further into the Wild Lands.",
                "Gana ocho insignias de arena, más lejos en las Tierras salvajes.",
            ],
            QuestId::Journal12 => [
                "Lie-toi d'amitié avec 12 espèces différentes.",
                "Befriend 12 different species.",
                "Hazte amigo de 12 especies diferentes.",
            ],
            QuestId::Journal25 => [
                "Lie-toi d'amitié avec 25 espèces\u{a0}: cherche plus loin, dans les Terres sauvages.",
                "Befriend 25 species: look further, in the Wild Lands.",
                "Hazte amigo de 25 especies: busca más lejos, en las Tierras salvajes.",
            ],
            QuestId::Journal50 => [
                "Lie-toi d'amitié avec 50 espèces\u{a0}: plonge aussi, des créatures vivent sous l'eau.",
                "Befriend 50 species: dive too, some creatures live under water.",
                "Hazte amigo de 50 especies: bucea también, hay criaturas bajo el agua.",
            ],
            QuestId::Journal100 => [
                "Lie-toi d'amitié avec 100 espèces.",
                "Befriend 100 species.",
                "Hazte amigo de 100 especies.",
            ],
            QuestId::Journal200 => [
                "Lie-toi d'amitié avec 200 espèces\u{a0}: les plus rares se cachent loin du camp.",
                "Befriend 200 species: the rarest hide far from camp.",
                "Hazte amigo de 200 especies: las más raras se esconden lejos del campamento.",
            ],
            QuestId::Journal300 => [
                "Lie-toi d'amitié avec 300 espèces.",
                "Befriend 300 species.",
                "Hazte amigo de 300 especies.",
            ],
            QuestId::EveryFriend => [
                "Lie-toi d'amitié avec les 493 espèces de KORU.",
                "Befriend all 493 species of KORU.",
                "Hazte amigo de las 493 especies de KORU.",
            ],
        },
    )
}

/// How far the player is in a quest that counts, as "8 / 12" (none for the others).
pub fn quest_progress(game: &Game, q: QuestId) -> Option<String> {
    use crate::quest::Goal;
    let (now, goal) = match q.def().goal {
        Goal::Journal(n) => (game.journal.befriended.len(), n),
        Goal::Calm(n) => (game.journal.calmed as usize, n as usize),
        Goal::Favors(n) if n > 1 => (game.helped.len(), n),
        Goal::Badges(n) if n > 1 => (game.badges.len(), n),
        _ => return None,
    };
    Some(format!("{} / {goal}", now.min(goal)))
}

/// The goal of a quest with how far the player is: "Befriend 12 different species. (8 / 12)".
pub fn quest_goal_now(game: &Game, q: QuestId, lang: Lang) -> String {
    let mut goal = match quest_progress(game, q) {
        Some(p) => format!("{} ({p})", quest_goal(q, lang)),
        None => quest_goal(q, lang).to_owned(),
    };
    // The garden and the tea need berries: where to find some, when the bag has none.
    let berries: u16 = crate::game::SEEDS.iter().map(|i| game.count(*i)).sum();
    let short = match q {
        QuestId::GreenThumb => berries == 0 && game.garden.is_empty(),
        QuestId::WarmCup => berries < 2,
        _ => false,
    };
    if short {
        goal.push(' ');
        goal.push_str(pick(
            lang,
            [
                "Pas assez de baies\u{a0}? Pêche au bord de l'eau, ou achètes-en à un marchand.",
                "Not enough berries? Fish by the water, or buy some from a merchant.",
                "¿No tienes bayas suficientes? Pesca a la orilla del agua o cómpralas a un mercader.",
            ],
        ));
    }
    // A favour in every village: the villages where nobody is helped yet.
    if let crate::quest::Goal::Favors(n) = q.def().goal
        && n > 1
        && game.helped.len() < n
    {
        let left = villages_to_help(game, lang);
        if !left.is_empty() {
            goal.push(' ');
            goal.push_str(&match lang {
                Lang::Fr => format!("Il\u{a0}reste\u{a0}: {}.", join_words(&left, "et")),
                Lang::En => format!("Still to do: {}.", join_words(&left, "and")),
                Lang::Es => format!("Faltan: {}.", join_words(&left, "y")),
            });
        }
    }
    // A badge to win, standing in an arena not won yet: how many of its challengers are
    // left before its champion, so that there is nothing to remember.
    if matches!(q.def().goal, crate::quest::Goal::Badges(_))
        && let Some(left) = arena_here_left(game)
    {
        goal.push(' ');
        goal.push_str(&match (lang, left) {
            (Lang::Fr, 0) => "Ici\u{a0}: plus que le champion.".to_owned(),
            (Lang::Fr, 1) => "Ici\u{a0}: encore 1 dresseur à battre, puis le champion.".to_owned(),
            (Lang::Fr, n) => format!("Ici\u{a0}: encore {n} dresseurs à battre, puis le champion."),
            (Lang::En, 0) => "Here: only the champion left.".to_owned(),
            (Lang::En, 1) => "Here: 1 more challenger to beat, then the champion.".to_owned(),
            (Lang::En, n) => format!("Here: {n} more challengers to beat, then the champion."),
            (Lang::Es, 0) => "Aquí: solo queda el campeón.".to_owned(),
            (Lang::Es, 1) => "Aquí: queda 1 retador por vencer, y luego el campeón.".to_owned(),
            (Lang::Es, n) => format!("Aquí: quedan {n} retadores por vencer, y luego el campeón."),
        });
    }
    goal
}

/// The villages and towns where nobody who asks a favour is helped yet, by their names.
fn villages_to_help(game: &Game, lang: Lang) -> Vec<&'static str> {
    use crate::story::{gives_favor, residents, villages};
    villages()
        .filter(|s| {
            !residents(s)
                .iter()
                .any(|n| gives_favor(n) && game.helped.contains(&n.id))
        })
        .map(|s| crate::tales::settlement(s.index, s.kind, lang))
        .collect()
}

/// Words one after the other: « A », « A et B », « A, B et C ».
fn join_words(words: &[&str], and: &str) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} {and} {last}", rest.join(", ")),
    }
}

/// Standing in an arena whose badge is still to win: how many of its challengers are left.
fn arena_here_left(game: &Game) -> Option<u8> {
    use crate::story::{ARENA_CHAMPION, SettlementKind, arena_rank, residents};
    let here = crate::story::settlement_at(game.position)
        .filter(|s| s.kind == SettlementKind::Arena && !game.badges.contains(&s.index))?;
    let champion = residents(&here)
        .into_iter()
        .find(|n| arena_rank(n) == Some(ARENA_CHAMPION))?;
    Some(game.arena_left(champion.id))
}

/// The label of a button.
pub fn action(command: &Command, game: &Game, lang: Lang) -> String {
    let creature = |slot: usize| {
        game.team
            .get(slot)
            .map(|c| species(c.species, c.stage))
            .unwrap_or("?")
    };
    match command {
        // Kaï is too strong yet: the way to where creatures live says why.
        Command::Go { to } if game.training_go().as_ref() == Some(command) => {
            let text = format!(
                "📖 {} {}",
                pick(lang, ["S'entraîner à", "Train at", "Entrenar en"]),
                lower_first(place(*to, lang))
            );
            text.replacen("à le ", "au ", 1)
                .replacen("à les ", "aux ", 1)
        }
        Command::Go { to } => {
            let text = format!(
                "{} {}",
                pick(lang, ["Aller à", "Go to", "Ir a"]),
                lower_first(place(*to, lang))
            );
            // « à le campement » is « au campement »; « a el » is « al ».
            text.replacen("à le ", "au ", 1)
                .replacen("à les ", "aux ", 1)
                .replacen("Ir a el ", "Ir al ", 1)
        }
        Command::Explore => pick(lang, ["Explorer", "Explore", "Explorar"]).into(),
        Command::Walk { .. } => pick(lang, ["Marcher", "Walk", "Caminar"]).into(),
        Command::Approach { id } => {
            let wild = game.wilds.iter().find(|w| w.id == *id);
            let who = wild.map(|w| species(w.species, 0)).unwrap_or("?");
            // Already a friend: said on the button, as the heart over it says in the world.
            let known = wild.is_some_and(|w| game.journal.befriended.contains(&w.species));
            format!(
                "{} {who}{}",
                pick(lang, ["Rencontrer", "Meet", "Encontrar a"]),
                if known {
                    pick(
                        lang,
                        [" ♥ (déjà ami)", " ♥ (already a friend)", " ♥ (ya es amigo)"],
                    )
                } else {
                    ""
                }
            )
        }
        Command::PickUp { id } => {
            let what = game
                .loot
                .iter()
                .find(|l| l.id == *id)
                .map(|l| item(l.item, lang))
                .unwrap_or("?");
            format!(
                "{}{}{}",
                pick(lang, ["Ramasser", "Pick up", "Recoger"]),
                colon(lang),
                lower_first(what)
            )
        }
        // Put first because a creature is worn out: it says so.
        Command::Rest if game.worn() => pick(
            lang,
            [
                "🛏 Se reposer · énergie basse",
                "🛏 Rest · low energy",
                "🛏 Descansar · energía baja",
            ],
        )
        .into(),
        Command::Rest => pick(lang, ["Se reposer", "Rest", "Descansar"]).into(),
        Command::Shelter => {
            let Some(spot) = game.shelter() else {
                return "?".into();
            };
            let name = match spot {
                crate::game::RestSpot::Camp(p) => place(p, lang),
                crate::game::RestSpot::Settlement(s) => {
                    crate::tales::settlement(s.index, s.kind, lang)
                }
            };
            format!(
                "🛏 {} · {name} ({})",
                pick(lang, ["Se reposer", "Rest", "Descansar"]),
                distance(game, spot.at(), lang)
            )
        }
        Command::Pet { slot } => format!(
            "{} {}",
            pick(lang, ["Caresser", "Pet", "Acariciar"]),
            creature(*slot)
        ),
        Command::Evolve { slot } => format!(
            "{} {}",
            pick(lang, ["Faire évoluer", "Evolve", "Evolucionar a"]),
            creature(*slot)
        ),
        Command::UseItem { item: i, slot } => format!("{} → {}", item(*i, lang), creature(*slot)),
        Command::Fight { slot } => {
            let lead = game.lead().and_then(|l| game.team.get(l));
            let Some(m) = lead.and_then(|c| c.moves.get(*slot)) else {
                return String::new();
            };
            // How well it works against the creature in front, said on the button: one
            // less thing to remember, no turn wasted.
            let effect = match (crate::data::move_def(*m).kind, &game.battle) {
                (crate::data::MoveKind::Damage { .. }, Some(b)) => crate::data::effectiveness_both(
                    crate::data::move_def(*m).element,
                    b.wild.element(),
                    b.wild.second(),
                ),
                _ => Effect::Normal,
            };
            match effect {
                Effect::Strong => format!(
                    "{} · {}",
                    move_name(*m, lang),
                    pick(lang, ["très efficace", "very effective", "muy eficaz"])
                ),
                Effect::Weak => format!(
                    "{} · {}",
                    move_name(*m, lang),
                    pick(lang, ["peu efficace", "not very effective", "poco eficaz"])
                ),
                Effect::Normal => move_name(*m, lang).to_owned(),
            }
        }
        Command::Befriend { item: None } => {
            pick(lang, ["Tendre la main", "Reach out", "Tender la mano"]).into()
        }
        Command::Befriend { item: Some(i) } => format!(
            "{}{}{}",
            pick(lang, ["Offrir", "Offer", "Ofrecer"]),
            colon(lang),
            lower_first(item(*i, lang))
        ),
        Command::Switch { slot } => format!(
            "{} {}",
            pick(lang, ["Envoyer", "Send", "Enviar a"]),
            creature(*slot)
        ),
        Command::Leave => pick(lang, ["S'éloigner", "Walk away", "Alejarse"]).into(),
        Command::Dive => pick(lang, ["Plonger", "Dive", "Bucear"]).into(),
        Command::Fish => pick(lang, ["Pêcher", "Fish", "Pescar"]).into(),
        Command::Plant { item } => match lang {
            Lang::Fr => format!("Planter {}", one_item(*item, lang)),
            Lang::En => format!("Plant {}", one_item(*item, lang)),
            Lang::Es => format!("Plantar {}", one_item(*item, lang)),
        },
        Command::Harvest => pick(
            lang,
            [
                "Cueillir au potager",
                "Pick from the garden",
                "Recoger en el huerto",
            ],
        )
        .into(),
        Command::ToGarden => pick(
            lang,
            [
                "🫐 Retourner au potager",
                "🫐 Back to the garden",
                "🫐 Volver al huerto",
            ],
        )
        .into(),
        // Only a quest puts it among the buttons: it names the species asked for.
        // For the story: any creature of water does.
        Command::Seek { .. } if game.story_need_action().as_ref() == Some(command) => pick(
            lang,
            [
                "📖 Chercher une créature d'eau",
                "📖 Look for a water creature",
                "📖 Buscar una criatura de agua",
            ],
        )
        .into(),
        Command::Seek { species: s } => format!(
            "📜 {} {}",
            pick(lang, ["Chercher", "Look for", "Buscar a"]),
            species(*s, 0)
        ),
        Command::ToQuest => {
            let at = game.quest_spot().unwrap_or(game.position);
            let goal = game.quests.active().map(|q| q.def().goal);
            let to = match goal {
                Some(crate::quest::Goal::Harvest) => [
                    "📜 Vers le potager",
                    "📜 To the garden",
                    "📜 Hacia el huerto",
                ],
                Some(crate::quest::Goal::Brew) => [
                    "📜 Vers le feu de camp",
                    "📜 To the camp fire",
                    "📜 Hacia el fuego del campamento",
                ],
                _ => ["📜 Vers l'eau", "📜 To the water", "📜 Hacia el agua"],
            };
            format!("{} ({})", pick(lang, to), distance(game, at, lang))
        }
        Command::Brew { item } => pick(
            lang,
            if *item == ItemId::GreatTea {
                [
                    "☕ Infuser une grande tisane (3\u{a0}baies)",
                    "☕ Brew a great tea (3 berries)",
                    "☕ Preparar una gran infusión (3\u{a0}bayas)",
                ]
            } else {
                [
                    "☕ Infuser une tisane (2\u{a0}baies)",
                    "☕ Brew a tea (2 berries)",
                    "☕ Preparar una infusión (2\u{a0}bayas)",
                ]
            },
        )
        .into(),
        Command::Ride { mount } => {
            let what: T3 = match mount {
                crate::data::Mount::Horse => ["à cheval", "a horse", "a caballo"],
                crate::data::Mount::Bike => ["le vélo", "the bike", "la bici"],
                crate::data::Mount::Motorbike => ["la moto", "the motorbike", "la moto"],
                crate::data::Mount::Quad => ["le quad", "the quad", "el quad"],
            };
            if !game.mounts.contains(mount) {
                let found: T3 = ["qui attend ici\u{a0}!", "waiting here!", "que espera aquí!"];
                let verb = pick(lang, ["Prendre", "Take", "Coger"]);
                let what = pick(lang, what);
                return match lang {
                    Lang::Es => format!(
                        "{} ¡{verb} {what} {}",
                        mount_icon(*mount),
                        pick(lang, found)
                    ),
                    _ => format!("{} {verb} {what} {}", mount_icon(*mount), pick(lang, found)),
                };
            }
            let verb: T3 = match (mount, game.riding.is_some()) {
                (crate::data::Mount::Horse, false) => ["Monter", "Ride", "Montar"],
                (_, false) => ["Prendre", "Take", "Coger"],
                (crate::data::Mount::Horse, true) => {
                    ["Changer\u{a0}: monter", "Change: ride", "Cambiar: montar"]
                }
                (_, true) => ["Changer\u{a0}: prendre", "Change: take", "Cambiar: coger"],
            };
            format!(
                "{} {} {}",
                mount_icon(*mount),
                pick(lang, verb),
                pick(lang, what)
            )
        }
        Command::GetOff => pick(lang, ["Descendre", "Get off", "Bajar"]).into(),
        Command::Follow => {
            let (target, who) = game.story_target().unwrap_or(([0, 0], None));
            let name = match who {
                Some(sp) => crate::tales::speaker(sp, lang).to_owned(),
                None => place(crate::world::region_at(target), lang).to_owned(),
            };
            let far = distance(game, target, lang);
            format!(
                "➜ {} {name} ({far})",
                pick(lang, ["Vers", "Towards", "Hacia"])
            )
        }
        Command::Head { to } => {
            let Some(s) = game.heading().into_iter().find(|s| s.index == *to) else {
                return "?".into();
            };
            let far = distance(game, s.at, lang);
            let name = crate::tales::settlement(s.index, s.kind, lang);
            let (icon, name) = if s.kind == crate::story::SettlementKind::Arena {
                // « L'arène du Feu » after « Vers »: « vers l'arène du Feu ».
                let mut low = name.chars();
                let first = low
                    .next()
                    .map(|c| c.to_lowercase().to_string())
                    .unwrap_or_default();
                ("🏟", first + low.as_str())
            } else {
                ("🏘", name.to_owned())
            };
            format!(
                "{icon} {} {name} ({far})",
                pick(lang, ["Vers", "Towards", "Hacia"])
            )
        }
        Command::Bring { id } => {
            let favor = game.favors_asked().into_iter().find(|(n, ..)| n.id == *id);
            let Some((npc, ..)) = favor else {
                return "?".into();
            };
            let name = crate::tales::who(npc.role, lang);
            let home = npc
                .home
                .and_then(crate::story::settlement)
                .map(|s| crate::tales::settlement(s.index, s.kind, lang))
                .unwrap_or_default();
            let far = distance(game, npc.at, lang);
            match lang {
                Lang::Fr => format!("🎁 Vers {name}, à {home} ({far})"),
                Lang::En => format!("🎁 To {name}, in {home} ({far})"),
                Lang::Es => format!("🎁 Hacia {name}, en {home} ({far})"),
            }
        }
        Command::Meet { id } => {
            let Some(npc) = game.to_meet().filter(|n| n.id == *id) else {
                return "?".into();
            };
            let name = crate::tales::who(npc.role, lang);
            let far = distance(game, npc.at, lang);
            match lang {
                Lang::Fr => format!("🤝 Aller voir {name} ({far})"),
                Lang::En => format!("🤝 Go and see {name} ({far})"),
                Lang::Es => format!("🤝 Ir a ver a {name} ({far})"),
            }
        }
        Command::Talk { id } => {
            let npc = game.nearby_people().into_iter().find(|n| n.id == *id);
            let who = npc.map_or("?", |n| crate::tales::who(n.role, lang));
            // Kaï in one of his chapters: a challenge, not a chat.
            let challenge = npc.is_some_and(|n| {
                game.story.current().is_some_and(|c| {
                    matches!(c.need, crate::story::Need::Rival(_))
                        && n.role == crate::story::Role::Story(c.speaker)
                })
            });
            let rematch = game.story.done()
                && npc.is_some_and(|n| {
                    n.role == crate::story::Role::Story(crate::story::Speaker::Kai)
                })
                && game.lead().is_some();
            if rematch {
                format!(
                    "⚔ {}",
                    pick(
                        lang,
                        [
                            "Revanche contre Kaï",
                            "Rematch with Kaï",
                            "Revancha contra Kaï"
                        ]
                    )
                )
            } else if challenge {
                format!(
                    "⚔ {} {who}",
                    pick(lang, ["Défier", "Challenge", "Desafiar a"])
                )
            } else if let Some(n) =
                npc.filter(|n| crate::story::arena_rank(n) == Some(crate::story::ARENA_CHAMPION))
            {
                let left = game.arena_left(n.id);
                if game.duels_won.contains(&n.id) {
                    match lang {
                        Lang::Fr => format!("👑 Revanche contre {who}, champion·ne"),
                        Lang::En => format!("👑 Rematch with {who}, the champion"),
                        Lang::Es => format!("👑 Revancha contra {who}, campeón"),
                    }
                } else if left > 0 {
                    match lang {
                        Lang::Fr => format!("👑 {who}, champion·ne\u{a0}: encore {left} à battre"),
                        Lang::En => format!("👑 {who}, the champion: {left} more to beat"),
                        Lang::Es => format!("👑 {who}, campeón: faltan {left}"),
                    }
                } else {
                    match lang {
                        Lang::Fr => format!("👑 Défier {who}, champion·ne de l'arène"),
                        Lang::En => format!("👑 Challenge {who}, the arena champion"),
                        Lang::Es => format!("👑 Desafiar a {who}, campeón de la arena"),
                    }
                }
            } else if let Some(n) =
                npc.filter(|n| crate::story::is_duelist(n) || crate::story::arena_rank(n).is_some())
            {
                if game.duels_won.contains(&n.id) {
                    format!(
                        "⚔ {} {who}",
                        pick(lang, ["Revanche contre", "Rematch with", "Revancha contra"])
                    )
                } else {
                    format!(
                        "⚔ {} {who}",
                        pick(lang, ["Défier", "Challenge", "Desafiar a"])
                    )
                }
            } else if let Some(n) = npc
                .filter(crate::story::gives_favor)
                .filter(|n| game.favor_open(n.id))
            {
                let (it, count) = game.favor_wanted(&n);
                if game.count(it) >= count {
                    match lang {
                        Lang::Fr => format!(
                            "🎁 Donner {count} × {} à {who}",
                            lower_first(item(it, lang))
                        ),
                        Lang::En => {
                            format!("🎁 Give {count} × {} to {who}", lower_first(item(it, lang)))
                        }
                        Lang::Es => {
                            format!("🎁 Dar {count} × {} a {who}", lower_first(item(it, lang)))
                        }
                    }
                } else {
                    format!("❓ {} {who}", pick(lang, ["Aider", "Help", "Ayudar a"]))
                }
            } else if npc.is_some_and(|n| crate::story::is_merchant(&n)) {
                format!(
                    "🪙 {} {who}",
                    pick(lang, ["Boutique de", "Shop of", "Tienda de"])
                )
            } else {
                format!(
                    "{} {who}",
                    pick(lang, ["Parler à", "Talk to", "Hablar con"])
                )
            }
        }
        Command::Together { on: true } => pick(
            lang,
            ["Tous ensemble\u{a0}!", "All together!", "¡Todos juntos!"],
        )
        .into(),
        Command::Together { on: false } => {
            pick(lang, ["Un seul à la fois", "One at a time", "Uno a la vez"]).into()
        }
        Command::Lead { slot } => format!(
            "{} {}",
            pick(lang, ["En tête\u{a0}:", "Lead:", "Al frente:"]),
            creature(*slot)
        ),
        // While scanning, in the values of one setting: each value, the current one ticked.
        Command::Settings { settings } => match game.scan_page {
            Some(crate::game::ScanPage::One { key }) if game.scan_menu => {
                let value = setting_value(key, settings, lang);
                if *settings == game.settings {
                    format!("✓ {value}")
                } else {
                    value
                }
            }
            _ => pick(lang, ["Réglages", "Settings", "Ajustes"]).into(),
        },
        Command::ScanSettings { key: Some(key) } => format!(
            "{} · {}",
            setting(*key, lang),
            setting_value(*key, &game.settings, lang)
        ),
        Command::ScanSettings { key: None } => match game.scan_page {
            Some(crate::game::ScanPage::One { .. }) => {
                pick(lang, ["↩ Retour", "↩ Back", "↩ Volver"]).into()
            }
            _ => pick(
                lang,
                [
                    "⚙ Tous les réglages",
                    "⚙ All the settings",
                    "⚙ Todos los ajustes",
                ],
            )
            .into(),
        },
        Command::ScanMenu { open: true } if game.scan_page == Some(crate::game::ScanPage::Stop) => {
            pick(
                lang,
                [
                    "▶ Non, continuer le balayage",
                    "▶ No, keep scanning",
                    "▶ No, seguir con el barrido",
                ],
            )
            .into()
        }
        Command::ScanMenu { open: true } if game.scan_page.is_some() => {
            pick(lang, ["↩ Retour", "↩ Back", "↩ Volver"]).into()
        }
        Command::ScanMenu { open: true } => pick(
            lang,
            [
                "⚙ Réglages du balayage",
                "⚙ Scanning settings",
                "⚙ Ajustes del barrido",
            ],
        )
        .into(),
        Command::ScanMenu { open: false } => pick(lang, ["↩ Retour", "↩ Back", "↩ Volver"]).into(),
        Command::ScanSpeed { ms: 0, .. } => pick(
            lang,
            [
                "👆 Pas à pas (Suivant, puis Choisir)",
                "👆 Step by step (Next, then Choose)",
                "👆 Paso a paso (Siguiente, luego Elegir)",
            ],
        )
        .into(),
        Command::ScanSpeed { ms, slower } => {
            let (fr, en, es) = if game.settings.scan_step() {
                (
                    "▶ Défilement automatique",
                    "▶ Moving on by itself",
                    "▶ Avance automática",
                )
            } else if *slower {
                ("🐢 Plus lent", "🐢 Slower", "🐢 Más lento")
            } else {
                ("🐇 Plus rapide", "🐇 Faster", "🐇 Más rápido")
            };
            match lang {
                Lang::Fr => format!("{fr} · {}\u{a0}s", seconds(*ms, ',')),
                Lang::En => format!("{en} · {}\u{a0}s", seconds(*ms, '.')),
                Lang::Es => format!("{es} · {}\u{a0}s", seconds(*ms, ',')),
            }
        }
        Command::ScanVoice { on: true } => pick(
            lang,
            [
                "🔊 Nommer les boutons à voix haute",
                "🔊 Name the buttons aloud",
                "🔊 Nombrar los botones en voz alta",
            ],
        )
        .into(),
        Command::ScanVoice { on: false } => pick(
            lang,
            [
                "🔇 Ne plus lire à voix haute",
                "🔇 Stop reading aloud",
                "🔇 Dejar de leer en voz alta",
            ],
        )
        .into(),
        Command::ScanStop if game.scan_page == Some(crate::game::ScanPage::Stop) => pick(
            lang,
            [
                "⏹ Oui, arrêter\u{a0}: ensuite, toucher l'écran",
                "⏹ Yes, stop: then tap the screen",
                "⏹ Sí, detener: luego, toca la pantalla",
            ],
        )
        .into(),
        Command::ScanStop => pick(
            lang,
            [
                "⏹ Arrêter le balayage",
                "⏹ Stop scanning",
                "⏹ Detener el barrido",
            ],
        )
        .into(),
        Command::Reorder { from, to } => {
            let verb = if *to == 0 {
                pick(lang, ["En tête", "To the front", "Al frente"])
            } else if to < from {
                pick(lang, ["Monter", "Move up", "Subir"])
            } else {
                pick(lang, ["Descendre", "Move down", "Bajar"])
            };
            format!("{verb} · {}", creature(*from))
        }
        Command::Buy { item: i, .. } => {
            let mut label = format!(
                "{}{}{} · {} 🪙",
                pick(lang, ["Acheter", "Buy", "Comprar"]),
                colon(lang),
                lower_first(item(*i, lang)),
                i.price()
            );
            // For a favour: who it is for, and how many there are already.
            let favor = game
                .favors_asked()
                .into_iter()
                .find(|(_, it, count, have)| it == i && have < count);
            if let Some((npc, _, count, have)) = favor {
                let who = crate::tales::who(npc.role, lang);
                label += &match lang {
                    Lang::Fr => format!(" · pour {who} ({have}/{count})"),
                    Lang::En => format!(" · for {who} ({have}/{count})"),
                    Lang::Es => format!(" · para {who} ({have}/{count})"),
                };
            }
            label
        }
        Command::BefriendOn => pick(
            lang,
            [
                "🤝 Jusqu'à l'amitié",
                "🤝 Until it trusts you",
                "🤝 Hasta la amistad",
            ],
        )
        .into(),
        Command::FightOn => pick(
            lang,
            [
                "⚡ Jusqu'au bout",
                "⚡ Fight to the end",
                "⚡ Hasta el final",
            ],
        )
        .into(),
        Command::Around { open: true } => pick(
            lang,
            ["👀 Autour de moi", "👀 Around me", "👀 A mi alrededor"],
        )
        .into(),
        Command::Around { open: false } => pick(lang, ["↩ Retour", "↩ Back", "↩ Volver"]).into(),
        Command::Travel { open: true } => {
            pick(lang, ["🧭 Voyager", "🧭 Travel", "🧭 Viajar"]).into()
        }
        Command::Travel { open: false } => pick(lang, ["↩ Retour", "↩ Back", "↩ Volver"]).into(),
        Command::SwitchMenu { open: true } => pick(
            lang,
            [
                "🔄 Changer de créature",
                "🔄 Switch creature",
                "🔄 Cambiar de criatura",
            ],
        )
        .into(),
        Command::SwitchMenu { open: false } => pick(
            lang,
            [
                "↩ Retour au combat",
                "↩ Back to the battle",
                "↩ Volver al combate",
            ],
        )
        .into(),
        Command::CloseShop => pick(
            lang,
            [
                "Quitter la boutique",
                "Leave the shop",
                "Salir de la tienda",
            ],
        )
        .into(),
        Command::Sell {
            item: i,
            all: false,
            ..
        } => format!(
            "{} · +{} 🪙",
            pick(lang, ["Vendre", "Sell", "Vender"]),
            i.resale()
        ),
        Command::Sell {
            item: i, all: true, ..
        } => {
            let n = game.count(*i);
            format!(
                "{} {n} · +{} 🪙",
                pick(lang, ["Vendre les", "Sell all", "Vender los"]),
                i.resale() * u32::from(n)
            )
        }
        Command::BackToBattle => pick(
            lang,
            [
                "↩ Reprendre le combat",
                "↩ Back to the battle",
                "↩ Volver al combate",
            ],
        )
        .into(),
        Command::Refund { .. } => {
            let (count, coins) = game.last_buy.map_or((1, 0), |b| (b.count, b.coins));
            let what = if count > 1 {
                match lang {
                    Lang::Fr => format!("Annuler les {count} achats"),
                    Lang::En => format!("Undo the {count} purchases"),
                    Lang::Es => format!("Deshacer las {count} compras"),
                }
            } else {
                pick(
                    lang,
                    ["Annuler l'achat", "Undo the purchase", "Deshacer la compra"],
                )
                .to_string()
            };
            format!("↩ {what} · +{coins} 🪙")
        }
        Command::UndoItem { .. } => format!(
            "↩ {} · {}",
            pick(lang, ["Annuler", "Undo", "Deshacer"]),
            game.unuse.as_ref().map_or("", |u| item(u.2, lang))
        ),
        Command::Unevolve { slot } => format!(
            "↩ {} · {}",
            pick(
                lang,
                [
                    "Annuler l'évolution",
                    "Undo the evolution",
                    "Deshacer la evolución"
                ]
            ),
            game.team
                .get(*slot)
                .map_or("", |c| species(c.species, c.stage))
        ),
        Command::BuyBack { .. } => {
            let (count, coins) = game.last_sale.map_or((1, 0), |s| (s.count, s.coins));
            let what = if count > 1 {
                format!(
                    "{} {count}",
                    pick(lang, ["Racheter les", "Buy back the", "Recomprar los"])
                )
            } else {
                pick(lang, ["Racheter", "Buy back", "Recomprar"]).to_string()
            };
            format!("↩ {what} · −{coins} 🪙")
        }
        Command::Stow { slot, stowed } => format!(
            "{} · {}",
            if *stowed {
                pick(lang, ["Ranger", "Put away", "Guardar"])
            } else {
                pick(lang, ["Faire sortir", "Bring out", "Sacar"])
            },
            creature(*slot)
        ),
        Command::ToRefuge { slot } => format!(
            "{} · {}",
            pick(lang, ["Au refuge", "To the refuge", "Al refugio"]),
            creature(*slot)
        ),
        Command::FromRefuge { index } => format!(
            "{} · {}",
            pick(lang, ["Dans l'équipe", "Join the team", "Al equipo"]),
            game.refuge
                .get(*index)
                .map(|c| species(c.species, c.stage))
                .unwrap_or("?")
        ),
    }
}

/// A colon between a word and what follows: French puts a space before it, which must
/// not break (the colon alone at the start of a line).
fn colon(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "\u{a0}: ",
        _ => ": ",
    }
}

/// One thing of the bag, with its article: « une baie douce », “a sweet berry”, «una baya
/// dulce». Every name is feminine in French and Spanish.
pub fn one_item(i: ItemId, lang: Lang) -> String {
    let name = lower_first(item(i, lang));
    match lang {
        Lang::Fr => format!("une {name}"),
        Lang::Es => format!("una {name}"),
        Lang::En if name.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {name}"),
        Lang::En => format!("a {name}"),
    }
}

/// A thing of the bag with the definite article ("la baie douce", "the sweet berry").
fn item_the(i: ItemId, lang: Lang) -> String {
    let name = lower_first(item(i, lang));
    match lang {
        Lang::Fr => format!("la {name}"),
        Lang::En => format!("the {name}"),
        Lang::Es => format!("la {name}"),
    }
}

/// Some things of the bag: one with its article, or how many.
fn items(count: u16, i: ItemId, lang: Lang) -> String {
    if count == 1 {
        one_item(i, lang)
    } else {
        format!("{count} × {}", lower_first(item(i, lang)))
    }
}

fn lower_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The sentence telling an event.
pub fn describe(event: &Event, lang: Lang) -> String {
    let name = |s: SpeciesId, stage: u8| species(s, stage);
    let who = |side: Side, s: SpeciesId, stage: u8| match side {
        Side::Ally => name(s, stage).to_owned(),
        Side::Wild => format!(
            "{} {}",
            name(s, stage),
            pick(lang, ["sauvage", "(wild)", "salvaje"])
        ),
        Side::Rival => match lang {
            Lang::En => format!("Kaï's {}", name(s, stage)),
            _ => format!("{} de Kaï", name(s, stage)),
        },
        Side::Duel => match lang {
            Lang::Fr => format!("{} adverse", name(s, stage)),
            Lang::En => format!("The opponent's {}", name(s, stage)),
            Lang::Es => format!("{} rival", name(s, stage)),
        },
    };
    match event {
        Event::Arrived { place: p, first_time } => {
            let base = format!("{}. {}", place(*p, lang), place_story(*p, lang));
            if *first_time {
                format!("✨ {base}")
            } else {
                base
            }
        }
        Event::Found { item: i, count } => match lang {
            Lang::Fr => format!("Tu trouves {}.", items(*count, *i, lang)),
            Lang::En => format!("You find {}.", items(*count, *i, lang)),
            Lang::Es => format!("Encuentras {}.", items(*count, *i, lang)),
        },
        Event::RivalSends { species: s, stage, level, duel: true } => match lang {
            Lang::Fr => format!("Ton adversaire envoie {} (niv. {level})\u{a0}!", name(*s, *stage)),
            Lang::En => format!("Your opponent sends out {} (lv. {level})!", name(*s, *stage)),
            Lang::Es => format!("¡Tu rival saca a {} (nv. {level})!", name(*s, *stage)),
        },
        Event::RivalSends { species: s, stage, level, .. } => match lang {
            Lang::Fr => format!("Kaï envoie {} (niv. {level})\u{a0}!", name(*s, *stage)),
            Lang::En => format!("Kaï sends out {} (lv. {level})!", name(*s, *stage)),
            Lang::Es => format!("¡Kaï saca a {} (nv. {level})!", name(*s, *stage)),
        },
        Event::FoundMount { mount } => {
            let what: T3 = match mount {
                crate::data::Mount::Horse => ["un cheval", "a horse", "un caballo"],
                crate::data::Mount::Bike => ["un vélo", "a bike", "una bici"],
                crate::data::Mount::Motorbike => ["une moto", "a motorbike", "una moto"],
                crate::data::Mount::Quad => ["un quad", "a quad", "un quad"],
            };
            let what = pick(lang, what);
            match lang {
                Lang::Fr => format!("{} Tu as trouvé {what}\u{a0}! Il est à toi maintenant.", mount_icon(*mount)),
                Lang::En => format!("{} You found {what}! It's yours now.", mount_icon(*mount)),
                Lang::Es => format!("{} ¡Has encontrado {what}! Ahora es tuyo.", mount_icon(*mount)),
            }
        }
        Event::Bumped { species: s } => match lang {
            Lang::Fr => format!("💥 Tu percutes {}\u{a0}! Il veut se battre.", name(*s, 0)),
            Lang::En => format!("💥 You bump into {}! It wants to fight.", name(*s, 0)),
            Lang::Es => format!("💥 ¡Chocas con {}! Quiere pelear.", name(*s, 0)),
        },
        Event::Encounter { species: s, level } => match lang {
            Lang::Fr => format!("{} (niv. {level}) s'approche, curieux\u{a0}!", name(*s, 0)),
            Lang::En => format!("{} (lv. {level}) comes closer, curious!", name(*s, 0)),
            Lang::Es => format!("¡{} (nv. {level}) se acerca, curioso!", name(*s, 0)),
        },
        Event::Moved { side, species: s, stage, mv, damage, effect, guarded, target, target_stage, helper, .. } => {
            // The wild creature (or the rival's) says which friend it aims at.
            let on = (*side != Side::Ally).then(|| name(*target, *target_stage));
            let mut text = match (lang, on) {
                // The others of the team lend a hand to the one in front.
                (Lang::Fr, None) if *helper => format!("{} donne un coup de pouce\u{a0}: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::En, None) if *helper => format!("{} lends a hand: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::Es, None) if *helper => format!("{} echa una mano: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::Fr, None) => format!("{} utilise {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::En, None) => format!("{} uses {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::Es, None) => format!("{} usa {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::Fr, Some(t)) => format!("{} vise {t}\u{a0}: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::En, Some(t)) => format!("{} aims at {t}: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
                (Lang::Es, Some(t)) => format!("{} apunta a {t}: {} (−{damage}).", who(*side, *s, *stage), move_name(*mv, lang)),
            };
            match effect {
                Effect::Strong => text.push_str(pick(lang, [" C'est très efficace\u{a0}!", " It's very effective!", " ¡Es muy eficaz!"])),
                Effect::Weak => text.push_str(pick(lang, [" Peu efficace.", " Not very effective.", " Poco eficaz."])),
                Effect::Normal => {}
            }
            if *guarded {
                text.push_str(pick(lang, [" (protégé)", " (guarded)", " (protegido)"]));
            }
            text
        }
        Event::Healed { side, species: s, stage, amount } => match lang {
            Lang::Fr => format!("{} reprend courage (+{amount}).", who(*side, *s, *stage)),
            Lang::En => format!("{} takes heart (+{amount}).", who(*side, *s, *stage)),
            Lang::Es => format!("{} recobra el ánimo (+{amount}).", who(*side, *s, *stage)),
        },
        Event::Guarding { side, species: s, stage } => match lang {
            Lang::Fr => format!("{} se met à l'abri.", who(*side, *s, *stage)),
            Lang::En => format!("{} takes cover.", who(*side, *s, *stage)),
            Lang::Es => format!("{} se pone a cubierto.", who(*side, *s, *stage)),
        },
        Event::Tired { side, species: s, stage } => match (side, lang) {
            (Side::Wild, Lang::Fr) => format!("{} est fatigué et se pose. Tends-lui la main\u{a0}!", name(*s, *stage)),
            (Side::Wild, Lang::En) => format!("{} is tired and settles down. Reach out to it!", name(*s, *stage)),
            (Side::Wild, Lang::Es) => format!("{} está cansado y se sienta. ¡Tiéndele la mano!", name(*s, *stage)),
            (Side::Rival, Lang::Fr) => format!("{} est fatigué et retourne auprès de Kaï.", who(*side, *s, *stage)),
            (Side::Rival, Lang::En) => format!("{} is tired and goes back to Kaï.", who(*side, *s, *stage)),
            (Side::Rival, Lang::Es) => format!("{} está cansado y vuelve con Kaï.", who(*side, *s, *stage)),
            (Side::Duel, Lang::Fr) => format!("{} est fatigué et retourne auprès de son ami.", who(*side, *s, *stage)),
            (Side::Duel, Lang::En) => format!("{} is tired and goes back to its friend.", who(*side, *s, *stage)),
            (Side::Duel, Lang::Es) => format!("{} está cansado y vuelve con su amigo.", who(*side, *s, *stage)),
            (Side::Ally, Lang::Fr) => format!("{} a besoin de repos.", name(*s, *stage)),
            (Side::Ally, Lang::En) => format!("{} needs a rest.", name(*s, *stage)),
            (Side::Ally, Lang::Es) => format!("{} necesita descansar.", name(*s, *stage)),
        },
        Event::Trust { gain, value, favorite } => {
            let mut text = match lang {
                Lang::Fr => format!("Confiance +{gain} ({value}/100)."),
                Lang::En => format!("Trust +{gain} ({value}/100)."),
                Lang::Es => format!("Confianza +{gain} ({value}/100)."),
            };
            if *favorite {
                text.push_str(pick(lang, [" C'est sa baie préférée\u{a0}!", " It's its favourite berry!", " ¡Es su baya favorita!"]));
            }
            text
        }
        Event::Befriended { species: s, to_refuge } => {
            let mut text = match lang {
                Lang::Fr => format!("💚 {} choisit de te suivre\u{a0}!", name(*s, 0)),
                Lang::En => format!("💚 {} chooses to follow you!", name(*s, 0)),
                Lang::Es => format!("💚 ¡{} decide seguirte!", name(*s, 0)),
            };
            if *to_refuge {
                text.push_str(pick(lang, [" Il t'attend au refuge.", " It waits for you at the refuge.", " Te espera en el refugio."]));
            }
            text
        }
        Event::Calmed { xp } => match lang {
            Lang::Fr => format!("Bien joué\u{a0}! +{xp} d'expérience."),
            Lang::En => format!("Well played! +{xp} experience."),
            Lang::Es => format!("¡Bien jugado! +{xp} de experiencia."),
        },
        Event::LevelUp { species: s, stage, level } => match lang {
            Lang::Fr => format!("⭐ {} passe au niveau {level}\u{a0}!", name(*s, *stage)),
            Lang::En => format!("⭐ {} reaches level {level}!", name(*s, *stage)),
            Lang::Es => format!("⭐ ¡{} sube al nivel {level}!", name(*s, *stage)),
        },
        Event::Learned { species: s, stage, mv } => match lang {
            Lang::Fr => format!("{} apprend {}\u{a0}!", name(*s, *stage), move_name(*mv, lang)),
            Lang::En => format!("{} learns {}!", name(*s, *stage), move_name(*mv, lang)),
            Lang::Es => format!("¡{} aprende {}!", name(*s, *stage), move_name(*mv, lang)),
        },
        Event::EvolutionReady { species: s, stage, .. } => match lang {
            Lang::Fr => format!("🌱 {} est prêt à évoluer, quand tu veux.", name(*s, *stage)),
            Lang::En => format!("🌱 {} is ready to evolve, whenever you like.", name(*s, *stage)),
            Lang::Es => format!("🌱 {} está listo para evolucionar, cuando quieras.", name(*s, *stage)),
        },
        Event::Evolved { species: s, from, to, .. } => match lang {
            Lang::Fr => format!("🌟 {} devient {}\u{a0}!", name(*s, *from), name(*s, *to)),
            Lang::En => format!("🌟 {} becomes {}!", name(*s, *from), name(*s, *to)),
            Lang::Es => format!("🌟 ¡{} se convierte en {}!", name(*s, *from), name(*s, *to)),
        },
        Event::ItemReturned { item: i } => match lang {
            Lang::Fr => format!("↩ De retour dans le sac\u{a0}: {}.", lower_first(item(*i, lang))),
            Lang::En => format!("↩ Back in the bag: {}.", lower_first(item(*i, lang))),
            Lang::Es => format!("↩ De vuelta en la bolsa: {}.", lower_first(item(*i, lang))),
        },
        Event::EvolutionUndone { species: s, from, to, .. } => match lang {
            Lang::Fr => format!("↩ {} redevient {}.", name(*s, *from), name(*s, *to)),
            Lang::En => format!("↩ {} is {} again.", name(*s, *from), name(*s, *to)),
            Lang::Es => format!("↩ {} vuelve a ser {}.", name(*s, *from), name(*s, *to)),
        },
        Event::ItemUsed { item: ItemId::AwakeningSeed, species: s, stage, .. } => match lang {
            Lang::Fr => format!("🌱 {} croque la graine d'éveil et sent une force nouvelle\u{a0}!", name(*s, *stage)),
            Lang::En => format!("🌱 {} nibbles the awakening seed and feels new strength!", name(*s, *stage)),
            Lang::Es => format!("🌱 ¡{} mordisquea la semilla del despertar y siente una fuerza nueva!", name(*s, *stage)),
        },
        Event::ItemUsed { item: i, species: s, stage, healed } => match lang {
            Lang::Fr => format!("{} boit la {} (+{healed}).", name(*s, *stage), lower_first(item(*i, lang))),
            Lang::En => format!("{} drinks the {} (+{healed}).", name(*s, *stage), lower_first(item(*i, lang))),
            Lang::Es => format!("{} bebe la {} (+{healed}).", name(*s, *stage), lower_first(item(*i, lang))),
        },
        Event::Gained { item: i, count } => match lang {
            Lang::Fr => format!("🎁 Tu reçois {}.", items(*count, *i, lang)),
            Lang::En => format!("🎁 You receive {}.", items(*count, *i, lang)),
            Lang::Es => format!("🎁 Recibes {}.", items(*count, *i, lang)),
        },
        Event::Switched { species: s, stage } => match lang {
            Lang::Fr => format!("À toi, {}\u{a0}!", name(*s, *stage)),
            Lang::En => format!("Your turn, {}!", name(*s, *stage)),
            Lang::Es => format!("¡Te toca, {}!", name(*s, *stage)),
        },
        Event::Together { on: true } => pick(lang, [
            "Toute l'équipe joue ensemble\u{a0}!",
            "The whole team plays together!",
            "¡Todo el equipo juega junto!",
        ])
        .into(),
        Event::Together { on: false } => pick(lang, [
            "Une seule créature joue à la fois.",
            "One creature plays at a time.",
            "Una sola criatura juega a la vez.",
        ])
        .into(),
        Event::Mounted { mount } => {
            let what: T3 = match mount {
                crate::data::Mount::Horse => ["montes à cheval", "ride a horse", "montas a caballo"],
                crate::data::Mount::Bike => ["prends le vélo", "take the bike", "coges la bici"],
                crate::data::Mount::Motorbike => ["prends la moto", "take the motorbike", "coges la moto"],
                crate::data::Mount::Quad => ["prends le quad", "take the quad", "coges el quad"],
            };
            match lang {
                Lang::Fr => format!(
                    "{} Tu {}\u{a0}! Ton équipe file se reposer\u{a0}; elle revient dès que tu descends.",
                    mount_icon(*mount),
                    what[0]
                ),
                Lang::En => format!(
                    "{} You {}! Your team slips away to rest; it comes back as soon as you get off.",
                    mount_icon(*mount),
                    what[1]
                ),
                Lang::Es => format!(
                    "{} ¡{}! Tu equipo se va a descansar; vuelve en cuanto bajes.",
                    mount_icon(*mount),
                    capital_first(what[2])
                ),
            }
        }
        Event::GotOff => pick(lang, [
            "Tu descends. Ton équipe te rejoint\u{a0}!",
            "You get off. Your team joins you!",
            "Bajas. ¡Tu equipo se une a ti!",
        ])
        .into(),
        Event::Dived => pick(lang, [
            "🌊 Tu plonges… Quelque chose bouge dans l'eau bleue\u{a0}!",
            "🌊 You dive… Something moves in the blue water!",
            "🌊 Te sumerges… ¡Algo se mueve en el agua azul!",
        ])
        .into(),
        Event::Planted { item } => match lang {
            Lang::Fr => format!("🌱 Tu plantes {} au potager\u{a0}: elle sera mûre après 200\u{a0}m de marche.", one_item(*item, lang)),
            Lang::En => format!("🌱 You plant {} in the garden: it will be ripe after a 200\u{a0}m walk.", one_item(*item, lang)),
            Lang::Es => format!("🌱 Plantas {} en el huerto: estará madura tras 200\u{a0}m de camino.", one_item(*item, lang)),
        },
        Event::Ripe { item } => match lang {
            Lang::Fr => format!("🫐 Au potager du campement, {} est mûre\u{a0}: tu peux la cueillir.", item_the(*item, lang)),
            Lang::En => format!("🫐 In the camp garden, {} is ripe: you can pick it.", item_the(*item, lang)),
            Lang::Es => format!("🫐 En el huerto del campamento, {} está madura: puedes recogerla.", item_the(*item, lang)),
        },
        Event::Sought {
            species: kind,
            known,
            place: p,
            biome: b,
        } => {
            let who = if *known {
                species(*kind, 0).to_owned()
            } else {
                pick(
                    lang,
                    [
                        "une créature encore inconnue",
                        "a creature still unknown",
                        "una criatura aún desconocida",
                    ],
                )
                .to_owned()
            };
            let lower = |t: &str| {
                let mut c = t.chars();
                c.next()
                    .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            };
            let to = match (p, b) {
                (Some(p), _) => Some(lower(place(*p, lang))),
                (None, Some(b)) => Some(lower(biome(*b, lang))),
                _ => None,
            };
            match (to, lang) {
                (Some(to), Lang::Fr) => format!("🧭 En route vers {to}, où l'on peut croiser {who}\u{a0}: ouvre l'œil\u{a0}!"),
                (Some(to), Lang::En) => format!("🧭 Off to {to}, where you may come across {who}: keep your eyes open!"),
                (Some(to), Lang::Es) => format!("🧭 Rumbo a {to}, donde puedes cruzarte con {who}: ¡abre bien los ojos!"),
                (None, Lang::Fr) => format!("🧭 Tu y es déjà\u{a0}: on peut croiser {who} par ici. Explore les alentours\u{a0}!"),
                (None, Lang::En) => format!("🧭 You are there already: {who} may be around here. Explore nearby!"),
                (None, Lang::Es) => format!("🧭 Ya estás allí: {who} puede andar por aquí. ¡Explora los alrededores!"),
            }
        }
        Event::Brewed { item } => pick(
            lang,
            if *item == ItemId::GreatTea {
                [
                    "☕ Au feu de camp, trois baies différentes infusent\u{a0}: une grande tisane rejoint le sac. Elle redonne toute l'énergie.",
                    "☕ By the campfire, three different berries steep: a great tea goes into the bag. It gives back all the energy.",
                    "☕ Junto a la hoguera, tres bayas distintas se infusan: una gran infusión va a la mochila. Devuelve toda la energía.",
                ]
            } else {
                [
                    "☕ Au feu de camp, deux baies infusent\u{a0}: une tisane rejoint le sac. Elle redonne 30 d'énergie.",
                    "☕ By the campfire, two berries steep: a tea goes into the bag. It gives back 30 energy.",
                    "☕ Junto a la hoguera, dos bayas se infusan: una infusión va a la mochila. Devuelve 30 de energía.",
                ]
            },
        )
        .into(),
        Event::Harvested { item, count } => match lang {
            Lang::Fr => format!("🧺 Tu cueilles {} au potager.", items(*count, *item, lang)),
            Lang::En => format!("🧺 You pick {} from the garden.", items(*count, *item, lang)),
            Lang::Es => format!("🧺 Recoges {} en el huerto.", items(*count, *item, lang)),
        },
        Event::Fished {
            catch: crate::game::Catch::Item { item: i },
        } => match lang {
            Lang::Fr => format!("🎣 Au bout de ta ligne\u{a0}: {}\u{a0}!", one_item(*i, lang)),
            Lang::En => format!("🎣 On the end of your line: {}!", one_item(*i, lang)),
            Lang::Es => format!("🎣 En tu sedal: ¡{}!", one_item(*i, lang)),
        },
        Event::Fished {
            catch: crate::game::Catch::Coins { coins },
        } => match lang {
            Lang::Fr => format!("🎣 Une vieille bourse remonte, avec {coins} pièces 🪙\u{a0}!"),
            Lang::En => format!("🎣 An old purse comes up, with {coins} coins 🪙!"),
            Lang::Es => format!("🎣 Sube una vieja bolsa, ¡con {coins} monedas 🪙!"),
        },
        Event::Fished {
            catch: crate::game::Catch::Bite,
        } => pick(lang, [
            "🎣 Ça mord fort… Une créature sort de l'eau\u{a0}!",
            "🎣 Something bites hard… A creature leaps out of the water!",
            "🎣 Algo pica fuerte… ¡Una criatura sale del agua!",
        ])
        .into(),
        Event::Weather { rain: true } => pick(lang, [
            "🌧 Il se met à pleuvoir\u{a0}: les créatures de l'eau sortent, et ça mord davantage.",
            "🌧 It starts to rain: the creatures of the water come out, and fish bite more.",
            "🌧 Empieza a llover: salen las criaturas del agua, y pican más.",
        ])
        .into(),
        Event::Weather { rain: false } => pick(lang, [
            "🌤 La pluie s'arrête.",
            "🌤 The rain stops.",
            "🌤 Deja de llover.",
        ])
        .into(),
        Event::Rainbow => pick(lang, [
            "🌈 Un arc-en-ciel\u{a0}! Tant qu'il brille, les créatures rares se montrent davantage.",
            "🌈 A rainbow! While it shines, the rare creatures show themselves more.",
            "🌈 ¡Un arcoíris! Mientras brilla, las criaturas raras se dejan ver más.",
        ])
        .into(),
        Event::Said { role, line, .. } => crate::tales::line(*role, *line, lang),
        Event::StoryAdvanced { chapter } => format!(
            "📖 {} — {}",
            crate::tales::title(lang),
            crate::tales::goal(*chapter, lang)
        ),
        Event::Left => pick(lang, [
            "Vous vous éloignez tranquillement.",
            "You quietly walk away.",
            "Os alejáis tranquilamente.",
        ])
        .into(),
        Event::BackToBattle => pick(lang, [
            "Vous revenez\u{a0}: le combat reprend là où il en était.",
            "You come back: the battle goes on where it was.",
            "Volvéis: el combate sigue donde estaba.",
        ])
        .into(),
        Event::AllTired => pick(lang, [
            "Toute l'équipe est fatiguée\u{a0}: retour au campement pour se reposer. Rien n'est perdu.",
            "The whole team is tired: back to camp for a rest. Nothing is lost.",
            "Todo el equipo está cansado: de vuelta al campamento a descansar. No se pierde nada.",
        ])
        .into(),
        Event::Rested => pick(lang, [
            "Toute l'équipe est en pleine forme.",
            "The whole team feels great.",
            "Todo el equipo está en plena forma.",
        ])
        .into(),
        Event::Petted { species: s, stage, bond } => match lang {
            Lang::Fr => format!("💛 {} se blottit contre toi. Lien\u{a0}: {bond}/100.", name(*s, *stage)),
            Lang::En => format!("💛 {} snuggles up to you. Bond: {bond}/100.", name(*s, *stage)),
            Lang::Es => format!("💛 {} se acurruca contigo. Vínculo: {bond}/100.", name(*s, *stage)),
        },
        Event::QuestStarted { quest } => format!(
            "📜 {}{}{}",
            quest_title(*quest, lang),
            colon(lang),
            quest_goal(*quest, lang)
        ),
        Event::QuestCompleted { quest } => match lang {
            Lang::Fr => format!("🏅 Quête accomplie\u{a0}: {}\u{a0}!", quest_title(*quest, lang)),
            Lang::En => format!("🏅 Quest complete: {}!", quest_title(*quest, lang)),
            Lang::Es => format!("🏅 Misión cumplida: ¡{}!", quest_title(*quest, lang)),
        },
        Event::SettingsChanged => pick(lang, ["Réglages enregistrés.", "Settings saved.", "Ajustes guardados."]).into(),
        // Walking is seen, not told.
        Event::Walked { .. } => String::new(),
        Event::Reordered { species: s, stage, position } => match lang {
            Lang::Fr => format!("{} passe en place {}.", name(*s, *stage), position + 1),
            Lang::En => format!("{} moves to place {}.", name(*s, *stage), position + 1),
            Lang::Es => format!("{} pasa al puesto {}.", name(*s, *stage), position + 1),
        },
        Event::WentToRefuge { species: s, stage } => match lang {
            Lang::Fr => format!("{} va se reposer au refuge.", name(*s, *stage)),
            Lang::En => format!("{} goes to rest at the refuge.", name(*s, *stage)),
            Lang::Es => format!("{} va a descansar al refugio.", name(*s, *stage)),
        },
        Event::Stowed {
            species: s,
            stage,
            stowed: true,
        } => match lang {
            Lang::Fr => format!("{} est rangé\u{a0}: il ne te suit plus, mais viendra se battre.", name(*s, *stage)),
            Lang::En => format!("{} is put away: it no longer follows you, but will come to fight.", name(*s, *stage)),
            Lang::Es => format!("{} está guardado: ya no te sigue, pero vendrá a luchar.", name(*s, *stage)),
        },
        Event::Stowed { species: s, stage, .. } => match lang {
            Lang::Fr => format!("{} sort et te suit.", name(*s, *stage)),
            Lang::En => format!("{} comes out and follows you.", name(*s, *stage)),
            Lang::Es => format!("{} sale y te sigue.", name(*s, *stage)),
        },
        Event::Badge { badges } => match lang {
            Lang::Fr => format!("🏅 Badge de l'arène gagné\u{a0}! Tu en as {badges}."),
            Lang::En => format!("🏅 Arena badge won! You have {badges}."),
            Lang::Es => format!("🏅 ¡Insignia de la arena ganada! Tienes {badges}."),
        },
        Event::Earned { coins } => match lang {
            Lang::Fr => format!("🪙 +{coins} pièces."),
            Lang::En => format!("🪙 +{coins} coins."),
            Lang::Es => format!("🪙 +{coins} monedas."),
        },
        Event::Bought { item: i, coins } => match lang {
            Lang::Fr => format!("Tu achètes {} pour {coins} pièces.", one_item(*i, lang)),
            Lang::En => format!("You buy {} for {coins} coins.", one_item(*i, lang)),
            Lang::Es => format!("Compras {} por {coins} monedas.", one_item(*i, lang)),
        },
        Event::Sold {
            item: i,
            coins,
            count,
        } => {
            let what = items(*count, *i, lang);
            match lang {
                Lang::Fr => format!("Tu vends {what}\u{a0}: +{coins} pièces."),
                Lang::En => format!("You sell {what}: +{coins} coins."),
                Lang::Es => format!("Vendes {what}: +{coins} monedas."),
            }
        }
        Event::Refunded {
            item: i,
            coins,
            count,
        } => {
            let what = items(*count, *i, lang);
            match lang {
                Lang::Fr => format!("Tu rends {what}\u{a0}: +{coins} pièces."),
                Lang::En => format!("You give back {what}: +{coins} coins."),
                Lang::Es => format!("Devuelves {what}: +{coins} monedas."),
            }
        }
        Event::BoughtBack {
            item: i,
            coins,
            count,
        } => {
            let what = items(*count, *i, lang);
            match lang {
                Lang::Fr => format!("Tu rachètes {what}\u{a0}: −{coins} pièces."),
                Lang::En => format!("You buy back {what}: −{coins} coins."),
                Lang::Es => format!("Recompras {what}: −{coins} monedas."),
            }
        }
        Event::JoinedTeam { species: s, stage } => match lang {
            Lang::Fr => format!("{} rejoint l'équipe\u{a0}!", name(*s, *stage)),
            Lang::En => format!("{} joins the team!", name(*s, *stage)),
            Lang::Es => format!("¡{} se une al equipo!", name(*s, *stage)),
        },
        Event::PathOpened { zone: z } => match lang {
            Lang::Fr => format!("🗺️ Un nouveau chemin s'ouvre\u{a0}: {}\u{a0}!", zone(*z, lang)),
            Lang::En => format!("🗺️ A new path opens: {}!", zone(*z, lang)),
            Lang::Es => format!("🗺️ Se abre un nuevo camino: ¡{}!", zone(*z, lang)),
        },
    }
}

/// The picture of a mount.
fn mount_icon(mount: crate::data::Mount) -> &'static str {
    match mount {
        crate::data::Mount::Horse => "🐴",
        crate::data::Mount::Bike => "🚲",
        crate::data::Mount::Motorbike => "🏍️",
        crate::data::Mount::Quad => "🏁",
    }
}

fn capital_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// The story of a built species: its shape, where it is met, and one of the habits of
/// its element; written once for each language.
fn kin_story(i: u16, lang: Lang) -> &'static str {
    use std::sync::OnceLock;
    static STORIES: OnceLock<Vec<[&'static str; 3]>> = OnceLock::new();
    let all = STORIES.get_or_init(|| {
        crate::kin::all()
            .iter()
            .map(|k| {
                use crate::kin::Plan;
                let body: T3 = match k.look.plan {
                    Plan::Blob => [
                        "Une petite boule pleine d'énergie",
                        "A small ball full of energy",
                        "Una bolita llena de energía",
                    ],
                    Plan::Beast => [
                        "Une bête vive sur ses quatre pattes",
                        "A lively beast on its four legs",
                        "Una bestia viva sobre sus cuatro patas",
                    ],
                    Plan::Biped => [
                        "Un petit être debout sur ses deux pattes",
                        "A little being standing on two legs",
                        "Un pequeño ser de pie sobre dos patas",
                    ],
                    Plan::Bird => ["Un oiseau curieux", "A curious bird", "Un pájaro curioso"],
                    Plan::Fish => [
                        "Un poisson qui nage aussi bien dans l'air que dans l'eau",
                        "A fish that swims through the air as well as the water",
                        "Un pez que nada tanto en el aire como en el agua",
                    ],
                    Plan::Serpent => [
                        "Un serpent enroulé sur lui-même",
                        "A snake coiled up on itself",
                        "Una serpiente enroscada sobre sí misma",
                    ],
                    Plan::Bug => [
                        "Un insecte aux six pattes agiles",
                        "A bug with six nimble legs",
                        "Un insecto de seis patas ágiles",
                    ],
                    Plan::Crab => [
                        "Un crabe aux grandes pinces",
                        "A crab with big claws",
                        "Un cangrejo de grandes pinzas",
                    ],
                    Plan::Jelly => [
                        "Une méduse qui flotte doucement",
                        "A jellyfish drifting gently",
                        "Una medusa que flota suavemente",
                    ],
                    Plan::Golem => [
                        "Un golem de pierre aux gros bras",
                        "A stone golem with big arms",
                        "Un gólem de piedra de brazos grandes",
                    ],
                    Plan::Sprout => [
                        "Un bulbe qui marche sur ses racines",
                        "A bulb walking on its roots",
                        "Un bulbo que camina sobre sus raíces",
                    ],
                    Plan::Frog => [
                        "Une grenouille aux yeux ronds",
                        "A round-eyed frog",
                        "Una rana de ojos redondos",
                    ],
                    Plan::Wisp => [
                        "Un esprit léger qui flotte au-dessus du sol",
                        "A light spirit floating above the ground",
                        "Un espíritu ligero que flota sobre el suelo",
                    ],
                    Plan::Dragon => [
                        "Un petit dragon ailé",
                        "A little winged dragon",
                        "Un pequeño dragón alado",
                    ],
                    Plan::Turtle => [
                        "Une tortue à la carapace solide",
                        "A turtle with a sturdy shell",
                        "Una tortuga de caparazón sólido",
                    ],
                    Plan::Moth => [
                        "Un papillon aux grandes ailes",
                        "A butterfly with big wings",
                        "Una mariposa de grandes alas",
                    ],
                };
                let place: T3 = match k.homes[0] {
                    PlaceId::Camp => ["au campement", "at the camp", "en el campamento"],
                    PlaceId::Meadow => ["dans la prairie", "in the meadow", "en la pradera"],
                    PlaceId::River => ["au bord de la rivière", "by the river", "junto al río"],
                    PlaceId::Grove => ["dans la clairière", "in the glade", "en el claro"],
                    PlaceId::Cave => ["dans la grotte", "in the cave", "en la cueva"],
                    PlaceId::Cliffs => ["sur les falaises", "on the cliffs", "en los acantilados"],
                    PlaceId::Lake => ["au bord du lac", "by the lake", "junto al lago"],
                    PlaceId::Summit => ["au sommet", "at the summit", "en la cima"],
                };
                let habits: [T3; 4] = match k.species.element {
                    Element::Fairy => [
                        [
                            "Laisse une traînée d'étincelles roses en marchant.",
                            "Leaves a trail of pink sparkles as it walks.",
                            "Deja un rastro de chispas rosas al caminar.",
                        ],
                        [
                            "Exauce les petits vœux, jamais les grands.",
                            "Grants small wishes, never big ones.",
                            "Concede deseos pequeños, nunca los grandes.",
                        ],
                        [
                            "Danse en rond dans les cercles de champignons.",
                            "Dances round and round in mushroom rings.",
                            "Baila en corro dentro de los círculos de setas.",
                        ],
                        [
                            "Rit comme une clochette quand on la chatouille.",
                            "Laughs like a little bell when tickled.",
                            "Ríe como una campanita cuando le hacen cosquillas.",
                        ],
                    ],
                    Element::Ice => [
                        [
                            "Dessine des fleurs de givre sur les vitres.",
                            "Draws frost flowers on window panes.",
                            "Dibuja flores de escarcha en los cristales.",
                        ],
                        [
                            "Glisse sur les lacs gelés pour le plaisir.",
                            "Slides on frozen lakes just for fun.",
                            "Se desliza por los lagos helados por diversión.",
                        ],
                        [
                            "Garde la fraîcheur de l'hiver tout l'été.",
                            "Keeps winter's chill all summer long.",
                            "Guarda el frescor del invierno todo el verano.",
                        ],
                        [
                            "Souffle des flocons quand il éternue.",
                            "Blows snowflakes when it sneezes.",
                            "Sopla copos de nieve cuando estornuda.",
                        ],
                    ],
                    Element::Plant => [
                        [
                            "Fait pousser une fleur là où elle s'endort.",
                            "Grows a flower wherever it falls asleep.",
                            "Hace crecer una flor allí donde se duerme.",
                        ],
                        [
                            "Se cache dans les fougères pour jouer à cache-cache.",
                            "Hides among the ferns to play hide-and-seek.",
                            "Se esconde entre los helechos para jugar al escondite.",
                        ],
                        [
                            "Partage toujours ses graines avec ses amis.",
                            "Always shares its seeds with its friends.",
                            "Siempre comparte sus semillas con sus amigos.",
                        ],
                        [
                            "Sent la menthe après la pluie.",
                            "Smells of mint after the rain.",
                            "Huele a menta después de la lluvia.",
                        ],
                    ],
                    Element::Stone => [
                        [
                            "Dort si profondément qu'on le prend pour un rocher.",
                            "Sleeps so deeply it is taken for a rock.",
                            "Duerme tan profundo que lo confunden con una roca.",
                        ],
                        [
                            "Collectionne les galets les plus lisses.",
                            "Collects the smoothest pebbles.",
                            "Colecciona los guijarros más lisos.",
                        ],
                        [
                            "Tient bon quand le vent souffle fort.",
                            "Holds firm when the wind blows hard.",
                            "Aguanta firme cuando el viento sopla fuerte.",
                        ],
                        [
                            "Ses cristaux chantent quand il est heureux.",
                            "Its crystals sing when it is happy.",
                            "Sus cristales cantan cuando está feliz.",
                        ],
                    ],
                    Element::Light => [
                        [
                            "Éclaire les sentiers à la tombée de la nuit.",
                            "Lights the trails at nightfall.",
                            "Ilumina los senderos al caer la noche.",
                        ],
                        [
                            "Clignote doucement pour dire bonjour.",
                            "Blinks softly to say hello.",
                            "Parpadea suavemente para saludar.",
                        ],
                        [
                            "Garde un rayon de soleil pour les jours gris.",
                            "Keeps a sunbeam for grey days.",
                            "Guarda un rayo de sol para los días grises.",
                        ],
                        [
                            "Danse avec les lucioles les soirs d'été.",
                            "Dances with the fireflies on summer evenings.",
                            "Baila con las luciérnagas en las noches de verano.",
                        ],
                    ],
                    Element::Water => [
                        [
                            "Adore les éclaboussures et les flaques.",
                            "Loves splashes and puddles.",
                            "Le encantan las salpicaduras y los charcos.",
                        ],
                        [
                            "Garde toujours une goutte fraîche pour un ami.",
                            "Always keeps a cool drop for a friend.",
                            "Siempre guarda una gota fresca para un amigo.",
                        ],
                        [
                            "Chante avec le bruit de la pluie.",
                            "Sings along with the sound of the rain.",
                            "Canta con el sonido de la lluvia.",
                        ],
                        [
                            "Fait des ronds dans l'eau pour s'amuser.",
                            "Makes ripples in the water for fun.",
                            "Hace ondas en el agua para divertirse.",
                        ],
                    ],
                    Element::Fire => [
                        [
                            "Réchauffe ses amis les soirs de froid.",
                            "Warms its friends on cold evenings.",
                            "Calienta a sus amigos en las noches frías.",
                        ],
                        [
                            "Sa flamme grandit quand il rit.",
                            "Its flame grows when it laughs.",
                            "Su llama crece cuando ríe.",
                        ],
                        [
                            "Aime griller des baies au coin du feu.",
                            "Loves toasting berries by the fire.",
                            "Le encanta tostar bayas junto al fuego.",
                        ],
                        [
                            "Toujours le premier réveillé au lever du soleil.",
                            "Always the first awake at sunrise.",
                            "Siempre el primero en despertar al amanecer.",
                        ],
                    ],
                    Element::Air => [
                        [
                            "Se laisse porter par le vent sans jamais se perdre.",
                            "Lets the wind carry it, and never gets lost.",
                            "Se deja llevar por el viento sin perderse nunca.",
                        ],
                        [
                            "Siffle des airs que lui apprennent les nuages.",
                            "Whistles tunes the clouds teach it.",
                            "Silba melodías que le enseñan las nubes.",
                        ],
                        [
                            "Repère les chemins cachés du haut du ciel.",
                            "Spots hidden paths from high in the sky.",
                            "Descubre caminos ocultos desde lo alto del cielo.",
                        ],
                        [
                            "Tourbillonne de joie quand il retrouve un ami.",
                            "Twirls with joy when it finds a friend.",
                            "Gira de alegría cuando encuentra a un amigo.",
                        ],
                    ],
                };
                let habit = habits[usize::from(k.habit % 4)];
                let grows = evolution_sentence(k.stages.map(|l| l.plan));
                let worn = marks_sentence(&k.stages[2]);
                let story = |l: usize| -> &'static str {
                    let text = match l {
                        0 => format!("{}, que l'on croise {}. {}", body[0], place[0], habit[0]),
                        1 => format!("{}, met {}. {}", body[1], place[1], habit[1]),
                        _ => format!("{}, que se encuentra {}. {}", body[2], place[2], habit[2]),
                    };
                    let text = format!("{text} {}{}", grows[l], worn[l]);
                    Box::leak(text.into_boxed_str())
                };
                [story(0), story(1), story(2)]
            })
            .collect()
    });
    all[usize::from(i.min(crate::kin::COUNT - 1))][lang as usize]
}

#[cfg(test)]
mod tests {
    #[test]
    fn evolved_forms_tell_their_marks() {
        // Fernu, the starter, becomes a beast then a tall guardian with its marks.
        let fernu = species_story(SpeciesId::Fernu, Lang::Fr);
        assert!(
            fernu.ends_with(
                "il devient une bête, puis un être debout. Sous sa dernière forme, il porte \
                 une fleur sur le dos et trois queues. Une aura de feuilles l'entoure."
            ),
            "{fernu}"
        );
        assert!(
            species_story(SpeciesId::Braiso, Lang::En)
                .ends_with("a mane and great horns. An aura of flames surrounds it.")
        );
        for k in crate::kin::all() {
            let story = species_story(k.species.id, Lang::Fr);
            assert!(
                story.contains("Sous sa dernière forme, il porte "),
                "{story}"
            );
        }
    }

    use super::*;

    #[test]
    fn a_saved_game_is_told_in_one_line() {
        let mut game = Game::new(3);
        let lead = species(game.team[0].species, game.team[0].stage);
        let level = game.team[0].level;
        assert_eq!(
            save_summary(&game, Lang::Fr),
            format!(
                "Chapitre 1 / {} · {lead} niv.\u{a0}{level} · 0\u{a0}badges · 1\u{a0}espèce amie",
                crate::story::CHAPTERS.len()
            )
        );
        game.badges.insert(2);
        let en = save_summary(&game, Lang::En);
        assert!(
            en.ends_with("1\u{a0}badge · 1\u{a0}friendly species"),
            "{en}"
        );
        let es = save_summary(&game, Lang::Es);
        assert!(
            es.contains("nv.\u{a0}") && es.ends_with("1\u{a0}insignia · 1\u{a0}especie amiga"),
            "{es}"
        );
        // Said aloud: the level in words.
        assert!(speakable_in(&save_summary(&game, Lang::Fr), Lang::Fr).contains(" niveau "));
        assert!(speakable_in(&es, Lang::Es).contains(" nivel "));
        // The same line once the game has gone through a file.
        let back = Game::load(&game.save()).expect("a save loads");
        assert_eq!(save_summary(&back, Lang::En), en);
    }

    #[test]
    fn the_voice_says_the_units_of_the_distances_in_words() {
        let fr = button_spoken("🤝 Aller voir Camille (60\u{a0}m)", Lang::Fr);
        assert_eq!(fr, "Aller voir Camille (60 mètres)");
        assert_eq!(
            button_spoken("🏘 Vers Port-Koru (1,2\u{a0}km)", Lang::Fr),
            "Vers Port-Koru (1,2 kilomètres)"
        );
        assert_eq!(
            button_spoken("📜 The quest · 40 m to the north-east", Lang::En),
            "The quest 40 metres to the north-east"
        );
        assert_eq!(
            button_spoken("➜ Hacia Abuela Aroha (2,5 km)", Lang::Es),
            "Hacia Abuela Aroha (2,5 kilómetros)"
        );
        // Not a unit: a word after a number, a letter alone after a word.
        assert_eq!(button_spoken("3 mangues", Lang::Fr), "3 mangues");
        assert_eq!(button_spoken("Plan m", Lang::Fr), "Plan m");
        // Prices keep their word too.
        assert_eq!(
            button_spoken("Acheter (15 🪙)", Lang::Fr),
            "Acheter (15 pièces)"
        );
        // What happens, as the voice reads it: a berry planted ripens after a walk.
        let planted = |lang| {
            spoken(
                &[Event::Planted {
                    item: ItemId::SweetBerry,
                }],
                lang,
            )
        };
        assert!(
            planted(Lang::Fr).contains("après 200 mètres de marche"),
            "{}",
            planted(Lang::Fr)
        );
        assert!(
            planted(Lang::En).contains("a 200 metres walk"),
            "{}",
            planted(Lang::En)
        );
        // The level written short, in words too.
        assert_eq!(
            speakable_in("⚔ Kaï envoie Braiso (niv. 9)\u{a0}!", Lang::Fr),
            "Kaï envoie Braiso (niveau 9) !"
        );
        assert_eq!(
            speakable_in("Braiso (lv. 4) comes closer, curious!", Lang::En),
            "Braiso (level 4) comes closer, curious!"
        );
        assert_eq!(
            speakable_in("¡Braiso (nv. 4) se acerca, curioso!", Lang::Es),
            "¡Braiso (nivel 4) se acerca, curioso!"
        );
        // Not the end of another word.
        assert_eq!(speakable_in("Ponv. 3", Lang::Es), "Ponv. 3");
        // How far, in words: not « two thirds », nor a slash.
        assert_eq!(
            speakable_in("Le bon voisin. (1 / 3) Il reste\u{a0}: Brumeval.", Lang::Fr),
            "Le bon voisin. (1 sur 3) Il reste : Brumeval."
        );
        assert_eq!(
            speakable_in("Léa, in Port-Koru: 3 × sweet berry (2/3)", Lang::En),
            "Léa, in Port-Koru: 3 sweet berries (2 of 3)"
        );
        assert_eq!(speakable_in("12 / 20", Lang::Es), "12 de 20");
        // A slash between words stays.
        assert_eq!(speakable_in("oui/non", Lang::Fr), "oui/non");
        // Several of a thing: its plural.
        assert_eq!(
            speakable_in("🎁 Donner 2 × baie douce à Camille", Lang::Fr),
            "Donner 2 baies douces à Camille"
        );
        assert_eq!(
            speakable_in("Léa: 1 × great tea, 3 × sweet berry", Lang::En),
            "Léa: 1 great tea, 3 sweet berries"
        );
        assert_eq!(
            speakable_in("Dar 3 × gran infusión a Rei", Lang::Es),
            "Dar 3 grandes infusiones a Rei"
        );
    }

    /// One thing of the bag is told with its article, and a colon never breaks off.
    #[test]
    fn the_voice_says_the_seconds_the_minutes_and_the_percents() {
        let fr = |l: &str| speakable_in(l, Lang::Fr);
        assert_eq!(fr("Tenir 0,3\u{a0}s"), "Tenir 0,3 secondes");
        assert_eq!(fr("Pendant 1\u{a0}s"), "Pendant 1 seconde");
        assert_eq!(fr("Toutes les 20\u{a0}min"), "Toutes les 20 minutes");
        assert_eq!(fr("150 %"), "150 pour cent");
        // A word after a number stays as it is.
        assert_eq!(fr("2 s'approchent"), "2 s'approchent");
        assert_eq!(fr("3 sources"), "3 sources");
        assert_eq!(
            speakable_in("Hold 0.6\u{a0}s", Lang::En),
            "Hold 0.6 seconds"
        );
        assert_eq!(
            speakable_in("Every 40\u{a0}min", Lang::En),
            "Every 40 minutes"
        );
        assert_eq!(speakable_in("125 %", Lang::Es), "125 por ciento");
        assert_eq!(
            speakable_in("Durante 1\u{a0}s", Lang::Es),
            "Durante 1 segundo"
        );
    }

    #[test]
    fn a_silhouette_of_the_bestiary_has_its_number_and_says_it() {
        let e = crate::game::BestiaryEntry {
            species: SpeciesId::Kin(1),
            seen: false,
            befriended: false,
            owned: 0,
            best_stage: 0,
        };
        assert_eq!(SpeciesId::Fernu.number(), 1);
        assert_eq!(SpeciesId::Ventou.number(), 10);
        for (i, s) in SpeciesId::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(s.number()), i + 1);
        }
        assert_eq!(
            unknown_numbered(SpeciesId::Kin(1), Lang::Fr),
            "Créature inconnue n°\u{a0}12"
        );
        assert!(beast_spoken(&e, Lang::Fr).starts_with("Créature inconnue numéro 12. "));
        assert!(beast_spoken(&e, Lang::En).starts_with("Unknown creature number 12. "));
        assert!(beast_spoken(&e, Lang::Es).starts_with("Criatura desconocida número 12. "));
    }

    #[test]
    fn a_setting_says_its_name_its_value_and_what_it_does() {
        use crate::settings::{SettingKey, Settings};
        let mut s = Settings {
            hold_ms: 300,
            ..Settings::default()
        };
        let said = setting_spoken(SettingKey::Hold, &s, Lang::Fr);
        assert!(
            said.starts_with("Durée d'appui : Tenir 0,3 secondes. "),
            "{said}"
        );
        assert!(
            said.contains(
                setting_help(SettingKey::Hold, Lang::Fr)
                    .split(' ')
                    .next()
                    .unwrap()
            )
        );
        s.scan_ms = 1500;
        let said = setting_spoken(SettingKey::ScanSpeed, &s, Lang::En);
        assert!(
            said.starts_with("Scanning speed: Normal, 1.5 seconds. "),
            "{said}"
        );
        // Every setting, in every language: words only, nothing left for the eye.
        for lang in Lang::ALL {
            for key in SettingKey::ALL {
                let said = setting_spoken(key, &s, lang);
                assert!(
                    !said.contains('·') && !said.contains(" s ") && !said.contains(" min"),
                    "{said}"
                );
            }
        }
    }

    #[test]
    fn things_have_their_article_and_french_punctuation_holds() {
        assert_eq!(one_item(ItemId::SweetBerry, Lang::Fr), "une baie douce");
        assert_eq!(
            one_item(ItemId::AwakeningSeed, Lang::En),
            "an awakening seed"
        );
        assert_eq!(one_item(ItemId::Tea, Lang::En), "a herbal tea");
        assert_eq!(one_item(ItemId::GreatTea, Lang::Es), "una gran infusión");
        assert_eq!(items(3, ItemId::Tea, Lang::Fr), "3 × tisane");
        let bought = crate::game::Event::Bought {
            item: ItemId::SweetBerry,
            coins: 10,
        };
        assert_eq!(
            describe(&bought, Lang::Fr),
            "Tu achètes une baie douce pour 10 pièces."
        );
        assert_eq!(
            describe(&bought, Lang::En),
            "You buy a sweet berry for 10 coins."
        );
        let game = Game::new(1);
        let offer = crate::game::Command::Befriend {
            item: Some(ItemId::SweetBerry),
        };
        assert_eq!(action(&offer, &game, Lang::Fr), "Offrir\u{a0}: baie douce");
        assert_eq!(action(&offer, &game, Lang::En), "Offer: sweet berry");
        // In the texts of the game (the site checks its own), French punctuation that takes a space
        // before it (or « after) takes one that does not break.
        let needles: Vec<String> = [':', '!', '?', ';', '»']
            .iter()
            .map(|c| format!(" {c}"))
            .chain(std::iter::once(format!("«{}", ' ')))
            .collect();
        for (file, source) in [
            ("text.rs", include_str!("text.rs")),
            ("tales.rs", include_str!("tales.rs")),
        ] {
            let code = source.split("#[cfg(test)]").next().unwrap_or_default();
            for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
                for (i, part) in line.split('"').enumerate() {
                    // Odd parts are inside quotes (no line of these files escapes a quote).
                    let bad = i % 2 == 1 && needles.iter().any(|n| part.contains(n.as_str()));
                    assert!(!bad, "{file}: {line}");
                }
            }
        }
    }

    #[test]
    fn the_voice_reads_sentences_not_pictures() {
        let events = [
            Event::Walked { x: 10, z: 20 },
            Event::Dived,
            Event::StoryAdvanced { chapter: 1 },
        ];
        for lang in Lang::ALL {
            let said = spoken(&events, lang);
            assert!(!said.is_empty());
            assert!(
                said.chars().all(|c| c.is_alphanumeric()
                    || c.is_whitespace()
                    || ".,;:!?'\u{2019}\"«»()-–—…¡¿%/".contains(c)),
                "{said}"
            );
            assert!(!said.starts_with(' ') && !said.contains("  "), "{said}");
        }
        assert!(spoken(&events, Lang::Fr).starts_with("Tu plonges"));
        assert_eq!(spoken(&events[..1], Lang::Fr), "");
        assert_eq!(
            speakable("⚔ Kaï envoie Braiso (niv. 9)\u{a0}!"),
            "Kaï envoie Braiso (niv. 9) !"
        );
        assert_eq!(
            speakable("Fernu utilise Charge (\u{2212}6)."),
            "Fernu utilise Charge (-6)."
        );
        assert_eq!(speech_lang(Lang::Es), "es-ES");
    }
    use crate::game::Game;

    #[test]
    fn every_setting_is_named_in_every_language() {
        let s = crate::settings::Settings::default();
        for key in crate::settings::SettingKey::ALL {
            for lang in Lang::ALL {
                assert!(!setting(key, lang).is_empty() && !setting_help(key, lang).is_empty());
                assert!(!setting_group(key.group(), lang).is_empty());
                for c in s.choices(key) {
                    assert!(!setting_value(key, &c.settings, lang).is_empty());
                }
            }
        }
    }

    #[test]
    fn every_interface_label_is_translated() {
        for key in UI_KEYS {
            for lang in Lang::ALL {
                assert!(!ui(key, lang).is_empty(), "{key}");
            }
        }
    }

    #[test]
    fn move_buttons_say_how_well_they_work_against_the_foe() {
        use crate::data::{MoveKind, SpeciesId, effectiveness_both, move_def};
        let mut game = Game::new(3);
        let (mut strong, mut weak) = (0, 0);
        for species in SpeciesId::ALL.into_iter().take(60) {
            let foe = crate::Creature::new(species, 5);
            game.battle = Some(crate::game::Battle {
                wild: foe.clone(),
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
            });
            let lead = &game.team[game.lead().unwrap()];
            for (slot, m) in lead.moves.iter().enumerate() {
                let label = action(&Command::Fight { slot }, &game, Lang::Fr);
                let effect = match move_def(*m).kind {
                    MoveKind::Damage { .. } => {
                        effectiveness_both(move_def(*m).element, foe.element(), foe.second())
                    }
                    _ => Effect::Normal,
                };
                assert!(label.starts_with(move_name(*m, Lang::Fr)), "{label}");
                assert_eq!(label.ends_with("très efficace"), effect == Effect::Strong);
                assert_eq!(label.ends_with("peu efficace"), effect == Effect::Weak);
                strong += usize::from(effect == Effect::Strong);
                weak += usize::from(effect == Effect::Weak);
            }
        }
        assert!(strong > 0 && weak > 0);
    }

    #[test]
    fn badges_are_named_after_their_arena() {
        let mut game = Game::new(2);
        assert!(badges(&game, Lang::Fr).is_empty());
        game.badges.insert(crate::story::FIRST_ARENA);
        assert_eq!(badges(&game, Lang::Fr), ["🏅 L'arène du Feu"]);
        assert_eq!(badges(&game, Lang::En), ["🏅 The Fire Arena"]);
        assert_eq!(badges(&game, Lang::Es), ["🏅 La arena del Fuego"]);
    }

    #[test]
    fn every_action_and_event_has_a_text() {
        let mut game = Game::new(11);
        let mut rng = crate::rng::Rng::new(11);
        for _ in 0..300 {
            let mut actions = game.actions();
            for slot in 0..game.team.len() {
                actions.extend(game.team_actions(slot));
            }
            for a in &actions {
                for lang in Lang::ALL {
                    assert!(!action(a, &game, lang).trim().is_empty(), "{a:?}");
                }
            }
            let command = rng.pick(&actions).unwrap().clone();
            for event in game.apply(command).unwrap() {
                if matches!(event, Event::Walked { .. }) {
                    continue;
                }
                for lang in Lang::ALL {
                    assert!(!describe(&event, lang).trim().is_empty(), "{event:?}");
                }
            }
        }
    }
}
