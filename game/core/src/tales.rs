//! The words of the story, in French, English and Spanish: the names of the people and of
//! the places they live in, what they say, and what the player is to do next.

use crate::script::{self, T3, Way};
use crate::story::{Line, Path, Prologue, Role, Scene, SettlementKind, Speaker, Story};
use crate::text::Lang;

fn pick(lang: Lang, t: T3) -> &'static str {
    t[lang as usize]
}

/// The name of someone of the story (the same in every language).
pub fn speaker(sp: Speaker, lang: Lang) -> &'static str {
    match sp {
        Speaker::Aroha => pick(lang, ["Mamie Aroha", "Grandma Aroha", "Abuela Aroha"]),
        Speaker::Tama => "Tama",
        Speaker::Serena => "Séréna",
        Speaker::Rongo => pick(lang, ["Capitaine Rongo", "Captain Rongo", "Capitán Rongo"]),
        Speaker::Hine => "Hine",
        Speaker::Oran => "Oran",
        Speaker::Mael => "Maël",
        Speaker::Curator => pick(lang, ["Le Conservateur", "The Curator", "El Conservador"]),
    }
}

/// First names that suit anyone.
const NAMES: [&str; 16] = [
    "Sacha", "Camille", "Alex", "Charlie", "Lou", "Noa", "Eden", "Maé", "Andréa", "Morgan", "Kiri",
    "Ari", "Manu", "Tiare", "Hana", "Rei",
];

/// The name of someone, as said on buttons and in the story.
pub fn who(role: Role, lang: Lang) -> &'static str {
    match role {
        Role::Story(sp) => speaker(sp, lang),
        Role::Warden(land) => crate::atlas::warden(land),
        Role::Villager { name, .. } => NAMES[usize::from(name) % NAMES.len()],
    }
}

/// The name of a settlement.
pub fn settlement(index: u32, kind: SettlementKind, lang: Lang) -> &'static str {
    match index {
        crate::story::BRUMEVAL => "Brumeval",
        crate::story::SERENA_HOUSE => pick(
            lang,
            ["La maison de Séréna", "Séréna's house", "La casa de Séréna"],
        ),
        crate::story::PORT_KORU => "Port-Koru",
        crate::story::PIERREFEU => "Pierrefeu",
        crate::story::HAUTEPIERRE => "Hautepierre",
        crate::story::LICHENELLE => "Lichenelle",
        crate::story::FORGEVAL => "Forgeval",
        crate::story::NEVEA => "Névéa",
        crate::story::TESSALINE => "Tessaline",
        crate::story::AZUREA => "Azuréa",
        crate::story::LUMEROCHE => "Lumeroche",
        crate::story::AUBETOILE => "Aubétoile",
        crate::story::ORAN_HUT => pick(
            lang,
            ["La cabane d'Oran", "Oran's hut", "La cabaña de Oran"],
        ),
        _ => match kind {
            SettlementKind::House => pick(
                lang,
                ["Une maison isolée", "A house alone", "Una casa aislada"],
            ),
            SettlementKind::Village => pick(lang, ["Un village", "A village", "Un pueblo"]),
            SettlementKind::Town => pick(lang, ["Une ville", "A town", "Una ciudad"]),
            SettlementKind::Arena => arena(crate::story::arena_element(index), lang),
        },
    }
}

/// The name of an arena, from its element.
fn arena(e: crate::data::Element, lang: Lang) -> &'static str {
    use crate::data::Element;
    pick(
        lang,
        match e {
            Element::Plant => [
                "L'arène des Plantes",
                "The Plant Arena",
                "La arena de las Plantas",
            ],
            Element::Stone => [
                "L'arène de la Pierre",
                "The Stone Arena",
                "La arena de la Piedra",
            ],
            Element::Light => [
                "L'arène de la Lumière",
                "The Light Arena",
                "La arena de la Luz",
            ],
            Element::Water => ["L'arène de l'Eau", "The Water Arena", "La arena del Agua"],
            Element::Fire => ["L'arène du Feu", "The Fire Arena", "La arena del Fuego"],
            Element::Air => ["L'arène de l'Air", "The Air Arena", "La arena del Aire"],
            Element::Fairy => [
                "L'arène des Fées",
                "The Fairy Arena",
                "La arena de las Hadas",
            ],
            Element::Lightning => [
                "L'arène de la Foudre",
                "The Lightning Arena",
                "La arena del Rayo",
            ],
            Element::Darkness => [
                "L'arène des Ténèbres",
                "The Darkness Arena",
                "La arena de las Tinieblas",
            ],
            Element::Ice => ["L'arène de la Glace", "The Ice Arena", "La arena del Hielo"],
        },
    )
}

/// What a settlement is, in a few words.
pub fn settlement_kind(kind: SettlementKind, lang: Lang) -> &'static str {
    match kind {
        SettlementKind::Town => pick(
            lang,
            [
                "Une ville au bord de l'eau, son marché et son phare.",
                "A town by the water, its market and its lighthouse.",
                "Una ciudad junto al agua, su mercado y su faro.",
            ],
        ),
        SettlementKind::Village => pick(
            lang,
            [
                "Un village autour de son puits. On s'y salue.",
                "A village around its well. People greet each other.",
                "Un pueblo alrededor de su pozo. La gente se saluda.",
            ],
        ),
        SettlementKind::Arena => pick(
            lang,
            [
                "Une arène\u{a0}: trois dresseurs à battre, puis le champion, et son badge.",
                "An arena: three challengers to beat, then the champion, and their badge.",
                "Una arena: tres retadores que vencer, luego el campeón, y su insignia.",
            ],
        ),
        SettlementKind::House => pick(
            lang,
            [
                "Une maison seule, loin de tout, et quelqu'un qui y vit.",
                "A house on its own, far from everything, and someone living there.",
                "Una casa sola, lejos de todo, y alguien que vive allí.",
            ],
        ),
    }
}

/// What someone says.
pub fn line(role: Role, line: Line, lang: Lang) -> String {
    let said: std::borrow::Cow<'static, str> = match line {
        Line::Thanks(c) => thanks(c, lang).into(),
        Line::Ask(c) => ask(c, lang).into(),
        Line::Chosen(choice, option) => way(choice, option)
            .map_or("…", |w| pick(lang, w.chosen))
            .into(),
        Line::Chat(sp, n) => chat(sp, n, lang).into(),
        Line::After(sp, path) => after(sp, path, lang).into(),
        Line::Villager(seed) => villager(seed, lang).into(),
        Line::FavorAsk { item, count } => {
            let what = crate::text::item(item, lang).to_lowercase();
            match lang {
                Lang::Fr => format!("Tu pourrais m'aider\u{a0}? Il me faudrait {count} × {what}. Reviens me voir quand tu les as\u{a0}: je te paierai."),
                Lang::En => format!("Could you help me? I need {count} × {what}. Come back when you have them: I'll pay you."),
                Lang::Es => format!("¿Me ayudas? Necesito {count} × {what}. Vuelve cuando los tengas: te pagaré."),
            }
            .into()
        }
        Line::FavorThanks { item, count } => {
            let what = crate::text::item(item, lang).to_lowercase();
            match lang {
                Lang::Fr => format!("Merci\u{a0}! {count} × {what}, c'est exactement ce qu'il me fallait. Voilà pour toi."),
                Lang::En => format!("Thank you! {count} × {what}, just what I needed. This is for you."),
                Lang::Es => format!("¡Gracias! {count} × {what}, justo lo que necesitaba. Esto es para ti."),
            }
            .into()
        }
        Line::FavorDone => pick(
            lang,
            [
                "Encore merci pour ton aide\u{a0}! Tout le village en parle. Repasse me voir un peu plus tard.",
                "Thanks again for your help! The whole village talks about it. Come and see me again a bit later.",
                "¡Gracias otra vez por tu ayuda! Todo el pueblo habla de ello. Vuelve a verme un poco más tarde.",
            ],
        )
        .into(),
        Line::FavorAskFar { item, count } => {
            let what = crate::text::item(item, lang).to_lowercase();
            match lang {
                Lang::Fr => format!("Une visite, si loin de tout\u{a0}! Le marché est bien trop loin pour moi\u{a0}: il me faudrait {count} × {what}. Reviens quand tu les as, je paierai bien le chemin."),
                Lang::En => format!("A visitor, so far from everything! The market is much too far for me: I need {count} × {what}. Come back when you have them, I'll pay well for the walk."),
                Lang::Es => format!("¡Una visita, tan lejos de todo! El mercado me queda demasiado lejos: necesito {count} × {what}. Vuelve cuando los tengas, te pagaré bien el camino."),
            }
            .into()
        }
        Line::FavorDoneFar => pick(
            lang,
            [
                "Ça fait du bien, une visite, si loin de tout. Repasse me voir un peu plus tard\u{a0}: il me manquera bien autre chose.",
                "It does me good, a visit so far from everything. Come back a bit later: I'll be short of something else.",
                "Sienta bien una visita, tan lejos de todo. Vuelve un poco más tarde: me faltará otra cosa.",
            ],
        )
        .into(),
        Line::ArenaLocked(left) => match lang {
            Lang::Fr => format!("Je suis le champion de cette arène. Bats d'abord mes dresseurs\u{a0}: il en reste {left}."),
            Lang::En => format!("I am the champion of this arena. Beat my challengers first: {left} left."),
            Lang::Es => format!("Soy el campeón de esta arena. Vence antes a mis retadores: quedan {left}."),
        }
        .into(),
        Line::ArenaChampionAsk => pick(
            lang,
            [
                "Tu as battu mes trois dresseurs. À moi, maintenant\u{a0}! Montre-moi ce que ton équipe sait faire.",
                "You beat my three challengers. My turn now! Show me what your team can do.",
                "Has vencido a mis tres retadores. ¡Ahora me toca a mí! Muéstrame lo que sabe hacer tu equipo.",
            ],
        )
        .into(),
        Line::ArenaChampionWon => pick(
            lang,
            [
                "Quelle équipe\u{a0}! Tu as gagné le badge de l'arène. Tiens, une graine d'éveil pour la route.",
                "What a team! You won the arena badge. Here, an awakening seed for the road.",
                "¡Qué equipo! Has ganado la insignia de la arena. Toma, una semilla del despertar para el camino.",
            ],
        )
        .into(),
        // Each challenger has their own words, from who they are.
        Line::DuelAsk(voice) => pick(
            lang,
            [
                [
                    "Toi, tu as l'air d'avoir une belle équipe. Un duel\u{a0}? Que les meilleurs amis gagnent\u{a0}!",
                    "You look like you have a fine team. A duel? May the best friends win!",
                    "Parece que tienes un buen equipo. ¿Un duelo? ¡Que ganen los mejores amigos!",
                ],
                [
                    "Hé\u{a0}! Mes créatures s'ennuient. Un petit duel, pour s'amuser\u{a0}?",
                    "Hey! My creatures are bored. A little duel, just for fun?",
                    "¡Eh! Mis criaturas se aburren. ¿Un pequeño duelo, por diversión?",
                ],
                [
                    "On s'entraîne ensemble\u{a0}? Personne ne perd rien, promis.",
                    "Shall we train together? Nobody loses anything, promise.",
                    "¿Entrenamos juntos? Nadie pierde nada, lo prometo.",
                ],
                [
                    "Je cherche quelqu'un pour essayer ma nouvelle équipe. Tu veux bien\u{a0}?",
                    "I'm looking for someone to try my new team. Will you?",
                    "Busco a alguien para probar mi nuevo equipo. ¿Te animas?",
                ],
            ][usize::from(voice) % 4],
        )
        .into(),
        Line::DuelWon(voice) => pick(
            lang,
            [
                [
                    "Bien joué\u{a0}! Ton équipe est vraiment soudée. Reviens quand tu veux.",
                    "Well played! Your team really sticks together. Come back any time.",
                    "¡Bien jugado! Tu equipo está muy unido. Vuelve cuando quieras.",
                ],
                [
                    "Quel duel\u{a0}! Mes créatures vont en parler toute la semaine.",
                    "What a duel! My creatures will talk about it all week.",
                    "¡Qué duelo! Mis criaturas hablarán de ello toda la semana.",
                ],
                [
                    "Tu as gagné, et avec le sourire. C'est comme ça que j'aime perdre.",
                    "You won, and with a smile. That is how I like to lose.",
                    "Ganaste, y con una sonrisa. Así me gusta perder.",
                ],
                [
                    "Bravo\u{a0}! Je vais m'entraîner encore, et on se reverra.",
                    "Well done! I'll keep training, and we'll meet again.",
                    "¡Bravo! Seguiré entrenando y nos volveremos a ver.",
                ],
            ][usize::from(voice) % 4],
        )
        .into(),
        Line::Shop => pick(
            lang,
            [
                "Bienvenue\u{a0}! J'ai des baies et des tisanes. Et je rachète ce que tu trouves\u{a0}: ouvre ton sac pour vendre.",
                "Welcome! I have berries and teas. And I buy back what you find: open your bag to sell.",
                "¡Bienvenido! Tengo bayas y tisanas. Y compro lo que encuentres: abre tu bolsa para vender.",
            ],
        )
        .into(),
        Line::RematchAsk => pick(
            lang,
            [
                "Encore toi\u{a0}! J'ai entraîné mon équipe tous les jours. Une revanche, pour le plaisir\u{a0}?",
                "You again! I've trained my team every day. A rematch, just for fun?",
                "¡Tú otra vez! He entrenado a mi equipo todos los días. ¿Una revancha, por diversión?",
            ],
        )
        .into(),
        Line::LandAsk(land) => crate::atlas::ask(land, lang).into(),
        Line::LandThanks(land) => crate::atlas::thanks(land, lang).into(),
        Line::LandAfter(land) => crate::atlas::after(land, lang).into(),
        Line::LandNext(land, step) => crate::atlas::next(land, step, lang).into(),
        Line::LandAsleep(left) => crate::atlas::asleep(left, lang).into(),
        Line::ShortageAsk { item, count } => {
            let what = crate::text::item(item, lang).to_lowercase();
            match lang {
                Lang::Fr => format!("Le village manque de tout. Si tu trouves {count} × {what}, nous tiendrons jusqu'à la prochaine caravane."),
                Lang::En => format!("The village is short of everything. If you find {count} × {what}, we will hold on until the next caravan."),
                Lang::Es => format!("Al pueblo le falta de todo. Si encuentras {count} × {what}, aguantaremos hasta la próxima caravana."),
            }
            .into()
        }
        Line::ShortageThanks { item, count } => {
            let what = crate::text::item(item, lang).to_lowercase();
            match lang {
                Lang::Fr => format!("{count} × {what}\u{a0}! Tu ne sais pas ce que ça change, ici. Prends ceci, de la part de tout le village."),
                Lang::En => format!("{count} × {what}! You don't know what a difference it makes here. Take this, from the whole village."),
                Lang::Es => format!("¡{count} × {what}! No sabes lo que eso cambia aquí. Toma esto, de parte de todo el pueblo."),
            }
            .into()
        }
        Line::RematchWon => pick(
            lang,
            [
                "Encore gagné… Tu sais quoi\u{a0}? J'adore perdre contre toi. Tiens, pour tes créatures. Reviens quand tu veux\u{a0}!",
                "You won again… You know what? I love losing to you. Here, for your creatures. Come back any time!",
                "Has vuelto a ganar… ¿Sabes qué? Me encanta perder contra ti. Toma, para tus criaturas. ¡Vuelve cuando quieras!",
            ],
        )
        .into(),
    };
    match lang {
        Lang::Fr => format!("{}\u{a0}: «\u{a0}{said}\u{a0}»", who(role, lang)),
        _ => format!("{}: “{said}”", who(role, lang)),
    }
}

fn beat(chapter: u8) -> Option<&'static script::Beat> {
    script::BEATS.get(usize::from(chapter))
}

fn thanks(chapter: u8, lang: Lang) -> &'static str {
    beat(chapter).map_or("…", |b| pick(lang, b.thanks))
}

fn ask(chapter: u8, lang: Lang) -> &'static str {
    beat(chapter).map_or("…", |b| pick(lang, b.ask))
}

/// The answer `option` of a choice.
fn way(choice: u8, option: u8) -> Option<&'static Way> {
    script::CHOICES
        .get(usize::from(choice))?
        .get(usize::from(option))
}

/// The words of the button of an answer.
pub fn choice_label(choice: u8, option: u8, lang: Lang) -> &'static str {
    way(choice, option).map_or("?", |w| pick(lang, w.label))
}

fn chat(sp: Speaker, n: u8, lang: Lang) -> &'static str {
    let lines: [T3; 3] = match sp {
        Speaker::Aroha => script::CHAT_AROHA,
        Speaker::Tama => [
            [
                "La farine de Brumeval est la meilleure du pays, demande à n'importe qui\u{a0}!",
                "Brumeval flour is the best in the land, ask anyone!",
                "¡La harina de Brumeval es la mejor del país, pregúntale a cualquiera!",
            ],
            [
                "Je me lève avant le soleil pour pétrir le pain. Passe goûter quand tu veux.",
                "I get up before the sun to knead the bread. Come and taste it whenever you like.",
                "Me levanto antes que el sol para amasar el pan. Ven a probarlo cuando quieras.",
            ],
            [
                "Une créature d'eau m'a suivi jusqu'au puits, ce matin. Elle voulait juste boire.",
                "A water creature followed me to the well this morning. It only wanted a drink.",
                "Una criatura de agua me siguió hasta el pozo esta mañana. Solo quería beber.",
            ],
        ],
        Speaker::Serena => script::CHAT_SERENA,
        Speaker::Rongo => [
            [
                "Le vent tourne, moussaillon. Il tourne toujours, c'est ce qui est beau.",
                "The wind is turning, young sailor. It always turns, that is the beauty of it.",
                "El viento cambia, grumete. Siempre cambia, eso es lo bonito.",
            ],
            [
                "Un bon marin écoute la mer avant de parler. Un bon dresseur écoute ses créatures.",
                "A good sailor listens to the sea before speaking. A good trainer listens to their creatures.",
                "Un buen marinero escucha al mar antes de hablar. Un buen entrenador escucha a sus criaturas.",
            ],
            [
                "Le phare de Port-Koru ne s'éteint jamais. Il veille sur tous ceux qui rentrent.",
                "The lighthouse of Port-Koru never goes out. It watches over everyone coming home.",
                "El faro de Port-Koru nunca se apaga. Vela por todos los que vuelven.",
            ],
        ],
        Speaker::Hine => [
            [
                "Une tisane, une sieste, et tout va mieux. Pour les créatures comme pour nous.",
                "A tea, a nap, and everything is better. For creatures as for us.",
                "Una tisana, una siesta, y todo va mejor. Para las criaturas y para nosotros.",
            ],
            [
                "Une créature fatiguée n'a pas besoin de courage, elle a besoin de repos.",
                "A tired creature does not need courage, it needs rest.",
                "Una criatura cansada no necesita valor, necesita descanso.",
            ],
            [
                "Va doucement, et écoute ton corps. Le chemin sera encore là demain.",
                "Go gently, and listen to your body. The path will still be there tomorrow.",
                "Ve con calma y escucha a tu cuerpo. El camino seguirá ahí mañana.",
            ],
        ],
        Speaker::Oran => script::CHAT_ORAN,
        Speaker::Mael => script::CHAT_MAEL,
        Speaker::Curator => script::CHAT_CURATOR,
    };
    pick(lang, lines[usize::from(n) % lines.len()])
}

/// What someone of the story says once it is over: how things are now, by its ending.
fn after(sp: Speaker, path: Path, lang: Lang) -> &'static str {
    let by_path = script::AFTER
        .iter()
        .find(|(s, _)| *s == sp)
        .map(|(_, lines)| lines[path as usize]);
    by_path.map_or_else(|| chat(sp, 0, lang), |l| pick(lang, l))
}

fn villager(seed: u8, lang: Lang) -> &'static str {
    const LINES: [T3; 24] = [
        [
            "Belle journée pour se promener, pas vrai\u{a0}?",
            "Lovely day for a walk, isn't it?",
            "Buen día para pasear, ¿verdad?",
        ],
        [
            "On dit que Mamie Aroha connaît chaque fougère de la vallée.",
            "They say Grandma Aroha knows every fern of the valley.",
            "Dicen que la abuela Aroha conoce cada helecho del valle.",
        ],
        [
            "Ma grand-mère avait une Orphéa. Elle chantait sous la pluie.",
            "My grandmother had an Orphéa. It sang in the rain.",
            "Mi abuela tenía una Orphéa. Cantaba bajo la lluvia.",
        ],
        [
            "Si tu es fatigué, il n'y a pas de honte à rentrer au campement.",
            "If you are tired, there is no shame in going back to the camp.",
            "Si estás cansado, no da vergüenza volver al campamento.",
        ],
        [
            "Plus on va loin, plus les créatures sont fortes. Et plus les maisons sont rares.",
            "The farther you go, the stronger the creatures. And the rarer the houses.",
            "Cuanto más lejos vas, más fuertes son las criaturas. Y más raras las casas.",
        ],
        [
            "Le marché de Port-Koru vend des baies de partout.",
            "The market of Port-Koru sells berries from everywhere.",
            "El mercado de Port-Koru vende bayas de todas partes.",
        ],
        [
            "Un cœur au-dessus d'une créature\u{a0}? Tu es déjà son ami.",
            "A heart over a creature? You are already its friend.",
            "¿Un corazón sobre una criatura? Ya eres su amigo.",
        ],
        [
            "Les créatures aiment qu'on leur tende la main. Doucement.",
            "Creatures like it when you reach out to them. Gently.",
            "A las criaturas les gusta que les tiendas la mano. Con suavidad.",
        ],
        [
            "J'ai vu des lucioles près du lac hier soir. Magique.",
            "I saw fireflies near the lake last night. Magical.",
            "Anoche vi luciérnagas cerca del lago. Mágico.",
        ],
        [
            "Tous ensemble, les créatures sont plus fortes. Comme nous.",
            "All together, creatures are stronger. Like us.",
            "Todas juntas, las criaturas son más fuertes. Como nosotros.",
        ],
        [
            "Ma maison est petite, mais la vue est grande.",
            "My house is small, but the view is wide.",
            "Mi casa es pequeña, pero la vista es grande.",
        ],
        [
            "Une graine d'éveil, ça se garde pour un ami qui en a besoin.",
            "An awakening seed is best kept for a friend who needs it.",
            "Una semilla del despertar se guarda para un amigo que la necesita.",
        ],
        // The sayings that teach a little of the game, each true to its rules.
        [
            "Au bord de l'eau, on peut pêcher. Sous la pluie, ça mord davantage.",
            "By the water, you can fish. In the rain, they bite more.",
            "A la orilla del agua se puede pescar. Con lluvia, pican más.",
        ],
        [
            "Après l'averse, guette l'arc-en-ciel\u{a0}: les créatures rares l'adorent.",
            "After a shower, watch for the rainbow: rare creatures love it.",
            "Después del chubasco, busca el arcoíris: a las criaturas raras les encanta.",
        ],
        [
            "Deux baies près du feu, et voilà une tisane.",
            "Two berries by the fire, and there is a herbal tea.",
            "Dos bayas junto al fuego, y ya tienes una infusión.",
        ],
        [
            "Une baie de chaque sorte près du feu, et la tisane devient grande.",
            "One berry of each kind by the fire, and the tea becomes a great tea.",
            "Una baya de cada clase junto al fuego, y la infusión se vuelve grande.",
        ],
        [
            "Plante une baie au potager du campement\u{a0}: elle mûrit pendant que tu marches.",
            "Plant a berry in the camp garden: it ripens while you walk.",
            "Planta una baya en el huerto del campamento: madura mientras caminas.",
        ],
        [
            "Là où l'eau est profonde, on peut plonger voir qui vit au fond.",
            "Where the water is deep, you can dive to see who lives at the bottom.",
            "Donde el agua es profunda, puedes bucear para ver quién vive en el fondo.",
        ],
        [
            "Ma main se fatigue vite. «\u{a0}Avancer tout seul\u{a0}» m'aide beaucoup.",
            "My hand tires quickly. “Walk on its own” helps me a lot.",
            "Mi mano se cansa rápido. «Avanzar solo» me ayuda mucho.",
        ],
        [
            "Sur la grande carte, un seul appui t'emmène où tu veux.",
            "On the big map, one press takes you where you want to go.",
            "En el mapa grande, una sola pulsación te lleva adonde quieras.",
        ],
        [
            "Vendu trop vite\u{a0}? Le marchand te le rend au même prix.",
            "Sold too fast? The merchant gives it back for the same price.",
            "¿Lo vendiste demasiado rápido? El comerciante te lo devuelve al mismo precio.",
        ],
        [
            "Au campement, on se repose, et toute l'équipe retrouve son énergie.",
            "At the camp, you rest, and the whole team gets its energy back.",
            "En el campamento descansas, y todo el equipo recupera su energía.",
        ],
        [
            "Une caresse de temps en temps, et le lien avec tes créatures grandit.",
            "A pat now and then, and the bond with your creatures grows.",
            "Una caricia de vez en cuando, y el vínculo con tus criaturas crece.",
        ],
        [
            "Chaque arène donne un badge. Son champion attend que tu battes ses trois dresseurs.",
            "Every arena gives a badge. Its champion waits until you beat their three challengers.",
            "Cada arena da una insignia. Su campeón espera a que venzas a sus tres retadores.",
        ],
    ];
    pick(lang, LINES[usize::from(seed) % LINES.len()])
}

/// Whose: « de Maël », « du Conservateur »; "Maël's", "The Curator's"; «de Maël», «del
/// Conservador».
pub fn of(sp: Speaker, lang: Lang) -> String {
    let who = speaker(sp, lang);
    match (sp, lang) {
        (Speaker::Curator, Lang::Fr) => "du Conservateur".into(),
        (Speaker::Curator, Lang::Es) => "del Conservador".into(),
        (_, Lang::Fr | Lang::Es) => format!("de {who}"),
        (_, Lang::En) => format!("{who}'s"),
    }
}

/// What to do in a chapter.
pub fn chapter_goal(chapter: u8, lang: Lang) -> &'static str {
    pick(lang, beat(chapter).map_or(script::OVER, |b| b.goal))
}

/// What to do next in the story, for the banner at the top.
pub fn goal(story: &Story, lang: Lang) -> &'static str {
    let prologue = match story.prologue {
        Prologue::Glow => script::GOAL_GLOW,
        Prologue::Care => script::GOAL_CARE,
        Prologue::Sign => script::GOAL_SIGN,
        Prologue::Done => return chapter_goal(story.chapter, lang),
    };
    pick(lang, prologue)
}

/// Where the player is in the story: "Prologue", "Acte I · Chapitre 3 / 21", or the
/// epilogue once it is over.
pub fn chapter_label(story: &Story, lang: Lang) -> String {
    if story.prologue != Prologue::Done {
        return pick(lang, ["Prologue", "Prologue", "Prólogo"]).into();
    }
    if story.done() {
        return pick(lang, ["Épilogue", "Epilogue", "Epílogo"]).into();
    }
    let total = crate::story::CHAPTERS.len();
    let n = usize::from(story.chapter) + 1;
    let act = ["I", "II", "III", "IV", "V"][crate::story::act(story.chapter)];
    match lang {
        Lang::Fr => format!("Acte {act} · Chapitre {n} / {total}"),
        Lang::En => format!("Act {act} · Chapter {n} / {total}"),
        Lang::Es => format!("Acto {act} · Capítulo {n} / {total}"),
    }
}

/// The name of an act (0 to 4).
pub fn act_name(act: usize, lang: Lang) -> &'static str {
    pick(
        lang,
        [
            ["Le Réveil", "The Awakening", "El Despertar"],
            [
                "Les Terres brisées",
                "The Broken Lands",
                "Las Tierras rotas",
            ],
            [
                "La Vérité enfouie",
                "The Buried Truth",
                "La Verdad enterrada",
            ],
            [
                "Le Dernier Équilibre",
                "The Last Balance",
                "El Último Equilibrio",
            ],
            ["L'Éveil", "The Weave Awakes", "La Trama despierta"],
        ][act.min(4)],
    )
}

/// The story so far, to read again: the prologue, then what each person said at the end of
/// each chapter done, what came of the choices, and the epilogue. Each act starts with its
/// name.
pub fn recap(game: &crate::Game, lang: Lang) -> Vec<String> {
    let story = &game.story;
    let mut out = Vec::new();
    if story.prologue != Prologue::Done {
        return out;
    }
    if let Some(option) = story.choices[0] {
        out.push(scene(Scene::Found, lang));
        out.push(scene(Scene::Helped(option), lang));
    }
    for (c, ch) in (0u8..).zip(&crate::story::CHAPTERS) {
        if c >= story.chapter {
            break;
        }
        let said = match ch.need {
            // Not asked in a game saved by an older version, further in the story.
            crate::story::Need::Choice(k) => match story.choices[usize::from(k)] {
                Some(option) => Line::Chosen(k, option),
                None => continue,
            },
            _ => Line::Thanks(c),
        };
        out.push(line(Role::Story(ch.speaker), said, lang));
    }
    out.extend(game.epilogue().into_iter().map(|s| scene(s, lang)));
    out
}

/// The name of a path, and of its ending.
pub fn path(p: Path, lang: Lang) -> &'static str {
    choice_label(crate::story::ENDING, p as u8, lang)
}

/// The three endings and what opens each, from the third act on (before, there is nothing
/// to weigh yet): « Résonance partagée : ouverte. », « Libération : 1 choix sur 2 dans
/// cette voie, ou 1 choix et 14 espèces amies sur 20. »
pub fn paths(game: &crate::Game, lang: Lang) -> Vec<String> {
    use crate::story::{ACTS, PATH_BADGES, PATH_CHOICES, PATH_HELPED, PATH_SPECIES};
    let story = &game.story;
    if story.done() || story.prologue != Prologue::Done || story.chapter < ACTS[2] {
        return Vec::new();
    }
    let colon = if lang == Lang::Fr { "\u{a0}:" } else { ":" };
    Path::ALL
        .into_iter()
        .map(|p| {
            let name = path(p, lang);
            if game.path_open(p) {
                let open = pick(lang, ["voie ouverte.", "open.", "vía abierta."]);
                return format!("✔ {name}{colon} {open}");
            }
            let n = story.leaning(p);
            let (have, want, deed): (usize, usize, T3) = match p {
                Path::Resonance => (
                    game.helped.len(),
                    PATH_HELPED,
                    ["personnes aidées", "people helped", "personas ayudadas"],
                ),
                Path::Guardianship => (
                    game.badges.len(),
                    PATH_BADGES,
                    ["badges d'arène", "arena badges", "insignias de arena"],
                ),
                Path::Release => (
                    game.journal.befriended.len(),
                    PATH_SPECIES,
                    ["espèces amies", "friendly species", "especies amigas"],
                ),
            };
            let deed = pick(lang, deed);
            let have = have.min(want);
            let rest = match lang {
                Lang::Fr => format!("{n} choix sur {PATH_CHOICES} dans cette voie, ou 1 choix et {want} {deed} (tu en as {have})."),
                Lang::En => format!("{n} of {PATH_CHOICES} choices this way, or 1 choice and {want} {deed} (you have {have})."),
                Lang::Es => format!("{n} de {PATH_CHOICES} decisiones en esta vía, o 1 decisión y {want} {deed} (tienes {have})."),
            };
            format!("○ {name}{colon} {rest}")
        })
        .collect()
}

/// Something that happens in the story, told.
pub fn scene(s: Scene, lang: Lang) -> String {
    let words = match s {
        Scene::Wake => script::WAKE,
        Scene::Found => script::FOUND,
        Scene::Helped(option) => way(0, option).map_or(script::NONE, |w| w.chosen),
        Scene::Sign => script::SIGN,
        Scene::Weighed(choice, option) => way(choice, option).map_or(script::NONE, |w| w.weighed),
        Scene::Companion(chapter) => script::COMPANION
            .iter()
            .find(|(c, _)| *c == chapter)
            .map_or(script::NONE, |(_, t)| *t),
        Scene::Ally(sp) => script::ALLIES
            .iter()
            .find(|(s, _)| *s == sp)
            .map_or(script::NONE, |(_, t)| *t),
        Scene::Village(v) => script::EPILOGUE_VILLAGES[usize::from(v).min(2)],
        Scene::Rival(p) => script::EPILOGUE_RIVAL[p as usize],
        Scene::Curator(p) => script::EPILOGUE_CURATOR[p as usize],
        Scene::Archives => script::EPILOGUE_ARCHIVES,
        Scene::Bonds { species, helped } => {
            let people = match (lang, helped) {
                (Lang::Fr, 0) => "et tant de gens attendent encore de te rencontrer".to_owned(),
                (Lang::En, 0) => "and so many people are still waiting to meet you".to_owned(),
                (Lang::Es, 0) => "y tanta gente espera aún conocerte".to_owned(),
                (Lang::Fr, 1) => {
                    "et quelqu'un, dans un village, n'a pas oublié ton aide".to_owned()
                }
                (Lang::En, 1) => {
                    "and someone, in a village, has not forgotten your help".to_owned()
                }
                (Lang::Es, 1) => "y alguien, en un pueblo, no ha olvidado tu ayuda".to_owned(),
                (Lang::Fr, n) => format!("et {n} personnes n'ont pas oublié ton aide"),
                (Lang::En, n) => format!("and {n} people have not forgotten your help"),
                (Lang::Es, n) => format!("y {n} personas no han olvidado tu ayuda"),
            };
            return match lang {
                Lang::Fr => {
                    format!("Espèces amies\u{a0}: {species}. Elles connaissent ton pas, {people}.")
                }
                Lang::En => {
                    format!("Friendly species: {species}. They know your footsteps, {people}.")
                }
                Lang::Es => format!("Especies amigas: {species}. Conocen tus pasos, {people}."),
            };
        }
    };
    pick(lang, words).to_owned()
}

/// Whether Koruval does something as this chapter begins.
pub(crate) fn companion_acts(chapter: u8) -> bool {
    script::COMPANION.iter().any(|(c, _)| *c == chapter)
}

/// The words of the button that opens the story so far.
pub fn recap_title(lang: Lang) -> &'static str {
    crate::text::ui("story_recap", lang)
}

/// The title of the story.
pub fn title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Les Chroniques de l'Éveil",
            "The Chronicles of the Awakening",
            "Las Crónicas del Despertar",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn villagers_have_two_dozen_sayings_in_every_language() {
        for lang in Lang::ALL {
            let said: std::collections::HashSet<&str> =
                (0..=u8::MAX).map(|seed| villager(seed, lang)).collect();
            assert_eq!(said.len(), 24, "{lang:?}");
            assert!(said.iter().all(|s| !s.trim().is_empty()));
        }
        // The people of the story say three things in turn, outside their chapter.
        for sp in Speaker::ALL {
            for lang in Lang::ALL {
                let said: std::collections::HashSet<&str> =
                    (0..6).map(|n| chat(sp, n, lang)).collect();
                assert_eq!(said.len(), 3, "{sp:?} {lang:?}");
            }
        }
        // Challengers say it in four ways, each always their own.
        for line in [Line::DuelAsk, Line::DuelWon] {
            let role = Role::Villager { name: 0, seed: 0 };
            let said: std::collections::HashSet<String> = (0..8)
                .map(|v| super::line(role, line(v), Lang::Es))
                .collect();
            assert_eq!(said.len(), 4);
        }
        // A tip that teaches the game, said with the words of its buttons.
        assert!(
            (0..24)
                .any(|seed| villager(seed, Lang::Fr).contains("«\u{a0}Avancer tout seul\u{a0}»"))
        );
    }
}
