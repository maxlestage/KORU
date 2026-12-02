//! The words of the story, in French, English and Spanish: the names of the people and of
//! the places they live in, what they say, and what the player is to do next.

use crate::story::{Line, Role, SettlementKind, Speaker};
use crate::text::Lang;

type T3 = [&'static str; 3];

fn pick(lang: Lang, t: T3) -> &'static str {
    t[lang as usize]
}

/// The name of someone of the story (the same in every language).
pub fn speaker(sp: Speaker, lang: Lang) -> &'static str {
    match sp {
        Speaker::Aroha => pick(lang, ["Mamie Aroha", "Grandma Aroha", "Abuela Aroha"]),
        Speaker::Tama => "Tama",
        Speaker::Lila => "Lila",
        Speaker::Rongo => pick(lang, ["Capitaine Rongo", "Captain Rongo", "Capitán Rongo"]),
        Speaker::Hine => "Hine",
        Speaker::Keeper => pick(lang, ["Le Gardien", "The Keeper", "El Guardián"]),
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
        Role::Villager { name, .. } => NAMES[usize::from(name) % NAMES.len()],
    }
}

/// The name of a settlement.
pub fn settlement(index: u32, kind: SettlementKind, lang: Lang) -> &'static str {
    match index {
        crate::story::BRUMEVAL => "Brumeval",
        crate::story::LILA_HOUSE => pick(
            lang,
            ["La maison de Lila", "Lila's house", "La casa de Lila"],
        ),
        crate::story::PORT_KORU => "Port-Koru",
        crate::story::PIERREFEU => "Pierrefeu",
        crate::story::KEEPER_HUT => pick(
            lang,
            [
                "La cabane du Gardien",
                "The Keeper's hut",
                "La cabaña del Guardián",
            ],
        ),
        _ => match kind {
            SettlementKind::House => pick(
                lang,
                ["Une maison isolée", "A house alone", "Una casa aislada"],
            ),
            SettlementKind::Village => pick(lang, ["Un village", "A village", "Un pueblo"]),
            SettlementKind::Town => pick(lang, ["Une ville", "A town", "Una ciudad"]),
        },
    }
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
    let said = match line {
        Line::Thanks(c) => thanks(c, lang),
        Line::Ask(c) => ask(c, lang),
        Line::Chat(sp) => chat(sp, lang),
        Line::Villager(seed) => villager(seed, lang),
    };
    match lang {
        Lang::Fr => format!("{} : « {said} »", who(role, lang)),
        _ => format!("{}: “{said}”", who(role, lang)),
    }
}

fn thanks(chapter: u8, lang: Lang) -> &'static str {
    match chapter {
        0 => pick(
            lang,
            [
                "Te voilà enfin. Le Grand Koru, la vieille fougère du cœur de la vallée, ne se déroule plus, et les créatures s'inquiètent. Va voir Tama, le meunier de Brumeval, au sud-ouest : il saura par où commencer. Tiens, deux tisanes pour la route.",
                "There you are at last. The Great Koru, the old fern at the heart of the valley, no longer unfurls, and the creatures are restless. Go and see Tama, the miller of Brumeval, to the south-west: he will know where to begin. Here, two teas for the road.",
                "Por fin llegas. El Gran Koru, el viejo helecho del corazón del valle, ya no se despliega, y las criaturas están inquietas. Ve a ver a Tama, el molinero de Brumeval, al suroeste: sabrá por dónde empezar. Toma, dos tisanas para el camino.",
            ],
        ),
        1 => pick(
            lang,
            [
                "Une amie de l'eau ! Regarde comme la roue de mon moulin repart. L'eau de la vallée vient du lac, là-haut : Lila, la cartographe, connaît tous ses secrets. Sa maison est sur la colline, à l'est. Prends ces baies.",
                "A friend of the water! Look how my mill wheel turns again. The valley's water comes from the lake up there: Lila, the map-maker, knows all its secrets. Her house is on the hill, to the east. Take these berries.",
                "¡Una amiga del agua! Mira cómo vuelve a girar la rueda de mi molino. El agua del valle viene del lago, allá arriba: Lila, la cartógrafa, conoce todos sus secretos. Su casa está en la colina, al este. Toma estas bayas.",
            ],
        ),
        2 => pick(
            lang,
            [
                "Tu as vu le lac de nuit, alors tu as vu ses lumières ! Elles descendent vers la mer, jusqu'à Port-Koru, loin à l'ouest. Le capitaine Rongo y a vu le même éclat qu'autrefois sur le Grand Koru. Voici une graine d'éveil.",
                "You have seen the lake at night, so you have seen its lights! They drift down to the sea, all the way to Port-Koru, far to the west. Captain Rongo has seen there the same glow the Great Koru once had. Here is an awakening seed.",
                "Has visto el lago de noche, ¡así que has visto sus luces! Bajan hacia el mar, hasta Port-Koru, lejos al oeste. El capitán Rongo ha visto allí el mismo brillo que tenía el Gran Koru. Aquí tienes una semilla del despertar.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Voilà une équipe qui a de l'allure ! Cet éclat venait du nord, des montagnes, là où Hine, la guérisseuse de Pierrefeu, cueille ses herbes. Va la voir avec cette grande tisane.",
                "Now that is a team with style! That glow came from the north, from the mountains, where Hine, the healer of Pierrefeu, gathers her herbs. Go and see her, with this great tea.",
                "¡Qué equipo tan elegante! Ese brillo venía del norte, de las montañas, donde Hine, la curandera de Pierrefeu, recoge sus hierbas. Ve a verla con esta gran tisana.",
            ],
        ),
        4 => pick(
            lang,
            [
                "Tant d'amis différents… Le Grand Koru se nourrit de ces liens. Le Gardien vit dans une cabane au-dessus du sommet : il sait le réveiller, mais il ne parle qu'à ceux dont une créature a grandi. Prends ces baies piquantes.",
                "So many different friends… The Great Koru feeds on these bonds. The Keeper lives in a hut above the summit: he knows how to wake it, but he only speaks to those whose creature has grown. Take these spicy berries.",
                "Tantos amigos distintos… El Gran Koru se alimenta de esos lazos. El Guardián vive en una cabaña sobre la cumbre: sabe despertarlo, pero solo habla con quienes tienen una criatura que ha crecido. Toma estas bayas picantes.",
            ],
        ),
        5 => pick(
            lang,
            [
                "Elle a grandi avec toi, et toi avec elle. C'est ce que le Grand Koru attendait. Retourne voir Mamie Aroha au campement : ensemble, vous le verrez se dérouler. Deux graines d'éveil, pour la suite.",
                "It has grown with you, and you with it. That is what the Great Koru was waiting for. Go back to Grandma Aroha at the camp: together, you will see it unfurl. Two awakening seeds, for what comes next.",
                "Ha crecido contigo, y tú con ella. Eso es lo que esperaba el Gran Koru. Vuelve con la abuela Aroha al campamento: juntas, lo veréis desplegarse. Dos semillas del despertar, para lo que viene.",
            ],
        ),
        _ => pick(
            lang,
            [
                "Regarde… La fougère se déroule, et toute la vallée respire. Tu as rencontré tout le monde, et chacun t'a aidé. Le monde est grand : il reste des maisons isolées, des villages et des amis à trouver. Merci, petit explorateur.",
                "Look… The fern is unfurling, and the whole valley breathes. You have met everyone, and everyone has helped you. The world is wide: there are still houses alone, villages and friends to find. Thank you, little explorer.",
                "Mira… El helecho se despliega y todo el valle respira. Has conocido a todos, y todos te han ayudado. El mundo es grande: quedan casas aisladas, pueblos y amigos por encontrar. Gracias, pequeño explorador.",
            ],
        ),
    }
}

fn ask(chapter: u8, lang: Lang) -> &'static str {
    match chapter {
        1 => pick(
            lang,
            [
                "Mamie Aroha t'envoie ? Ma roue ne tourne plus, la rivière boude. Reviens avec une créature d'eau, elle saura lui parler.",
                "Grandma Aroha sent you? My wheel no longer turns, the river is sulking. Come back with a water creature: it will know how to talk to it.",
                "¿Te envía la abuela Aroha? Mi rueda ya no gira, el río está enfurruñado. Vuelve con una criatura de agua: sabrá hablarle.",
            ],
        ),
        2 => pick(
            lang,
            [
                "Tama t'a parlé du lac ? Alors va d'abord le voir, au nord de la vallée, et reviens me dire ce que tu y as vu.",
                "Tama told you about the lake? Then go and see it first, north of the valley, and come back to tell me what you saw there.",
                "¿Tama te habló del lago? Entonces ve primero a verlo, al norte del valle, y vuelve a contarme lo que viste.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Ho, moussaillon ! La route du nord est rude. Reviens quand ta créature de tête aura atteint le niveau 8.",
                "Ahoy, young sailor! The road north is rough. Come back when the creature in front of your team has reached level 8.",
                "¡Ah del barco, grumete! El camino del norte es duro. Vuelve cuando la criatura al frente de tu equipo llegue al nivel 8.",
            ],
        ),
        4 => pick(
            lang,
            [
                "Les herbes ne poussent que là où les créatures sont heureuses. Lie-toi d'amitié avec six espèces différentes, puis reviens.",
                "Herbs only grow where creatures are happy. Make friends with six different species, then come back.",
                "Las hierbas solo crecen donde las criaturas son felices. Hazte amigo de seis especies distintas y luego vuelve.",
            ],
        ),
        5 => pick(
            lang,
            [
                "Hmm. Pas encore. Fais grandir une créature avec toi — qu'elle évolue — et nous parlerons.",
                "Hmm. Not yet. Grow a creature with you — let it evolve — and we will talk.",
                "Hmm. Todavía no. Haz crecer a una criatura contigo —que evolucione— y hablaremos.",
            ],
        ),
        _ => "…",
    }
}

fn chat(sp: Speaker, lang: Lang) -> &'static str {
    match sp {
        Speaker::Aroha => pick(
            lang,
            [
                "Prends ton temps, la vallée t'attendra. Et repose-toi au campement quand tu veux.",
                "Take your time, the valley will wait for you. And rest at the camp whenever you like.",
                "Tómate tu tiempo, el valle te esperará. Y descansa en el campamento cuando quieras.",
            ],
        ),
        Speaker::Tama => pick(
            lang,
            [
                "La farine de Brumeval est la meilleure du pays, demande à n'importe qui !",
                "Brumeval flour is the best in the land, ask anyone!",
                "¡La harina de Brumeval es la mejor del país, pregúntale a cualquiera!",
            ],
        ),
        Speaker::Lila => pick(
            lang,
            [
                "Je dessine chaque chemin que tu prends. Le monde n'a pas de bord, tu sais.",
                "I draw every path you take. The world has no edge, you know.",
                "Dibujo cada camino que tomas. El mundo no tiene borde, ¿sabes?",
            ],
        ),
        Speaker::Rongo => pick(
            lang,
            [
                "Le vent tourne, moussaillon. Il tourne toujours, c'est ce qui est beau.",
                "The wind is turning, young sailor. It always turns, that is the beauty of it.",
                "El viento cambia, grumete. Siempre cambia, eso es lo bonito.",
            ],
        ),
        Speaker::Hine => pick(
            lang,
            [
                "Une tisane, une sieste, et tout va mieux. Pour les créatures comme pour nous.",
                "A tea, a nap, and everything is better. For creatures as for us.",
                "Una tisana, una siesta, y todo va mejor. Para las criaturas y para nosotros.",
            ],
        ),
        Speaker::Keeper => pick(
            lang,
            [
                "Écoute le vent dans les fougères. Il raconte tout ce qui a été.",
                "Listen to the wind in the ferns. It tells everything that has been.",
                "Escucha el viento en los helechos. Cuenta todo lo que ha sido.",
            ],
        ),
    }
}

fn villager(seed: u8, lang: Lang) -> &'static str {
    const LINES: [T3; 12] = [
        [
            "Belle journée pour se promener, pas vrai ?",
            "Lovely day for a walk, isn't it?",
            "Buen día para pasear, ¿verdad?",
        ],
        [
            "On dit que Mamie Aroha connaît chaque fougère de la vallée.",
            "They say Grandma Aroha knows every fern of the valley.",
            "Dicen que la abuela Aroha conoce cada helecho del valle.",
        ],
        [
            "Ma grand-mère avait une Ondo. Elle chantait sous la pluie.",
            "My grandmother had an Ondo. It sang in the rain.",
            "Mi abuela tenía una Ondo. Cantaba bajo la lluvia.",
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
            "Un cœur au-dessus d'une créature ? Tu es déjà son ami.",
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
    ];
    pick(lang, LINES[usize::from(seed) % LINES.len()])
}

/// What to do next in the story, for the banner at the top.
pub fn goal(chapter: u8, lang: Lang) -> &'static str {
    match chapter {
        0 => pick(
            lang,
            [
                "Parle à Mamie Aroha, au campement.",
                "Talk to Grandma Aroha, at the camp.",
                "Habla con la abuela Aroha, en el campamento.",
            ],
        ),
        1 => pick(
            lang,
            [
                "Va voir Tama, le meunier de Brumeval, au sud-ouest, avec une créature d'eau.",
                "Go and see Tama, the miller of Brumeval, to the south-west, with a water creature.",
                "Ve a ver a Tama, el molinero de Brumeval, al suroeste, con una criatura de agua.",
            ],
        ),
        2 => pick(
            lang,
            [
                "Va voir le lac, puis Lila, dans sa maison sur la colline, à l'est.",
                "See the lake, then Lila, in her house on the hill, to the east.",
                "Ve al lago, y luego a Lila, en su casa de la colina, al este.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Rejoins le capitaine Rongo à Port-Koru, loin à l'ouest (créature de tête niveau 8).",
                "Meet Captain Rongo at Port-Koru, far to the west (creature in front at level 8).",
                "Reúnete con el capitán Rongo en Port-Koru, lejos al oeste (criatura al frente nivel 8).",
            ],
        ),
        4 => pick(
            lang,
            [
                "Va voir Hine à Pierrefeu, au nord, après t'être lié avec six espèces.",
                "Go and see Hine at Pierrefeu, to the north, once friends with six species.",
                "Ve a ver a Hine en Pierrefeu, al norte, tras hacerte amigo de seis especies.",
            ],
        ),
        5 => pick(
            lang,
            [
                "Monte à la cabane du Gardien, au-dessus du sommet, avec une créature qui a évolué.",
                "Climb to the Keeper's hut, above the summit, with a creature that has evolved.",
                "Sube a la cabaña del Guardián, sobre la cumbre, con una criatura que haya evolucionado.",
            ],
        ),
        6 => pick(
            lang,
            [
                "Retourne voir Mamie Aroha au campement.",
                "Go back to Grandma Aroha at the camp.",
                "Vuelve con la abuela Aroha al campamento.",
            ],
        ),
        _ => pick(
            lang,
            [
                "Le Grand Koru s'est réveillé. Le monde est à toi.",
                "The Great Koru is awake. The world is yours.",
                "El Gran Koru ha despertado. El mundo es tuyo.",
            ],
        ),
    }
}

/// The title of the story.
pub fn title(lang: Lang) -> &'static str {
    pick(
        lang,
        [
            "Le réveil du Grand Koru",
            "The waking of the Great Koru",
            "El despertar del Gran Koru",
        ],
    )
}
