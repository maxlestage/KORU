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
        Speaker::Kai => "Kaï",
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
        Line::Chat(sp, n) => chat(sp, n, lang).into(),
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

fn thanks(chapter: u8, lang: Lang) -> &'static str {
    match chapter {
        0 => pick(
            lang,
            [
                "Te voilà enfin. Le Grand Koru, la vieille fougère du cœur de la vallée, ne se déroule plus, et les créatures s'inquiètent. Mon petit-fils Kaï est déjà parti\u{a0}: il veut le réveiller le premier, tout seul, et il t'attend dans la prairie pour te mesurer. Sois gentil avec lui… et ne le laisse pas gagner. Tiens, deux tisanes pour la route.",
                "There you are at last. The Great Koru, the old fern at the heart of the valley, no longer unfurls, and the creatures are restless. My grandson Kaï has already left: he wants to wake it first, all by himself, and he is waiting for you in the meadow to size you up. Be kind to him… and don't let him win. Here, two teas for the road.",
                "Por fin llegas. El Gran Koru, el viejo helecho del corazón del valle, ya no se despliega, y las criaturas están inquietas. Mi nieto Kaï ya se ha ido: quiere despertarlo el primero, él solo, y te espera en la pradera para medirse contigo. Sé amable con él… y no le dejes ganar. Toma, dos tisanas para el camino.",
            ],
        ),
        1 => pick(
            lang,
            [
                "Pff… Coup de chance. Mamie dit que la rivière boude\u{a0}: va voir Tama, le meunier de Brumeval, au sud-ouest. Moi, je file au lac. On se reverra\u{a0}!",
                "Pff… Lucky shot. Grandma says the river is sulking: go and see Tama, the miller of Brumeval, to the south-west. I'm off to the lake. See you around!",
                "Bah… Pura suerte. La abuela dice que el río está enfurruñado: ve a ver a Tama, el molinero de Brumeval, al suroeste. Yo me voy al lago. ¡Nos volveremos a ver!",
            ],
        ),
        2 => pick(
            lang,
            [
                "Une amie de l'eau\u{a0}! Regarde comme la roue de mon moulin repart. L'eau de la vallée vient du lac, là-haut\u{a0}: Lila, la cartographe, connaît tous ses secrets. Sa maison est sur la colline, à l'est. Prends ces baies.",
                "A friend of the water! Look how my mill wheel turns again. The valley's water comes from the lake up there: Lila, the map-maker, knows all its secrets. Her house is on the hill, to the east. Take these berries.",
                "¡Una amiga del agua! Mira cómo vuelve a girar la rueda de mi molino. El agua del valle viene del lago, allá arriba: Lila, la cartógrafa, conoce todos sus secretos. Su casa está en la colina, al este. Toma estas bayas.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Tu as vu le lac de nuit, alors tu as vu ses lumières\u{a0}! Elles descendent vers la mer, jusqu'à Port-Koru, loin à l'ouest. Kaï est passé ce matin, il avait l'air pressé… Il doit encore traîner dehors. Voici une graine d'éveil.",
                "You have seen the lake at night, so you have seen its lights! They drift down to the sea, all the way to Port-Koru, far to the west. Kaï came by this morning, he seemed in a hurry… He must still be around outside. Here is an awakening seed.",
                "Has visto el lago de noche, ¡así que has visto sus luces! Bajan hacia el mar, hasta Port-Koru, lejos al oeste. Kaï pasó esta mañana, parecía tener prisa… Debe de seguir por ahí fuera. Aquí tienes una semilla del despertar.",
            ],
        ),
        4 => pick(
            lang,
            [
                "Encore toi… Tes créatures te font confiance, ça se voit. Les miennes aussi, hein\u{a0}! Le capitaine Rongo, à Port-Koru, a vu le même éclat qu'autrefois sur le Grand Koru. On verra qui arrive le premier\u{a0}!",
                "You again… Your creatures trust you, anyone can see it. Mine too, all right! Captain Rongo, at Port-Koru, has seen the same glow the Great Koru once had. We'll see who gets there first!",
                "Tú otra vez… Tus criaturas confían en ti, se nota. ¡Las mías también, eh! El capitán Rongo, en Port-Koru, ha visto el mismo brillo que tenía el Gran Koru. ¡Veremos quién llega primero!",
            ],
        ),
        5 => pick(
            lang,
            [
                "Voilà une équipe qui a de l'allure\u{a0}! Cet éclat venait du nord, des montagnes, là où Hine, la guérisseuse de Pierrefeu, cueille ses herbes. Va la voir avec cette grande tisane.",
                "Now that is a team with style! That glow came from the north, from the mountains, where Hine, the healer of Pierrefeu, gathers her herbs. Go and see her, with this great tea.",
                "¡Qué equipo tan elegante! Ese brillo venía del norte, de las montañas, donde Hine, la curandera de Pierrefeu, recoge sus hierbas. Ve a verla con esta gran tisana.",
            ],
        ),
        6 => pick(
            lang,
            [
                "Tant d'amis différents… Le Grand Koru se nourrit de ces liens. Le Gardien vit dans une cabane, sur la route du sommet\u{a0}: il sait le réveiller. Kaï est reparti par là il y a un moment, l'air sombre. Prends ces baies piquantes.",
                "So many different friends… The Great Koru feeds on these bonds. The Keeper lives in a hut, on the road to the summit: he knows how to wake it. Kaï headed that way a while ago, looking gloomy. Take these spicy berries.",
                "Tantos amigos distintos… El Gran Koru se alimenta de esos lazos. El Guardián vive en una cabaña, en el camino a la cumbre: sabe despertarlo. Kaï se fue por allí hace un rato, con mala cara. Toma estas bayas picantes.",
            ],
        ),
        7 => pick(
            lang,
            [
                "… Je voulais le réveiller tout seul, pour que Mamie soit fière de moi. Mais le Gardien ne parle qu'à ceux dont une créature a grandi. Va le voir. Moi… je vais réfléchir.",
                "… I wanted to wake it on my own, so that Grandma would be proud of me. But the Keeper only speaks to those whose creature has grown. Go and see him. Me… I need to think.",
                "… Quería despertarlo yo solo, para que la abuela estuviera orgullosa de mí. Pero el Guardián solo habla con quienes tienen una criatura que ha crecido. Ve a verlo. Yo… tengo que pensar.",
            ],
        ),
        8 => pick(
            lang,
            [
                "Elle a grandi avec toi, et toi avec elle. C'est ce que le Grand Koru attendait. Mais un lien manque encore\u{a0}: celui entre toi et Kaï. Il t'attend en contrebas. Deux graines d'éveil, pour la suite.",
                "It has grown with you, and you with it. That is what the Great Koru was waiting for. But one bond is still missing: the one between you and Kaï. He is waiting for you down below. Two awakening seeds, for what comes next.",
                "Ha crecido contigo, y tú con ella. Eso es lo que esperaba el Gran Koru. Pero aún falta un lazo: el que hay entre tú y Kaï. Te espera ahí abajo. Dos semillas del despertar, para lo que viene.",
            ],
        ),
        9 => pick(
            lang,
            [
                "Tu as gagné. Et tu sais quoi\u{a0}? Ça me fait plaisir. J'avais oublié pourquoi on fait tout ça\u{a0}: pour elles, pas pour gagner. Viens, on rentre voir Mamie au campement, tous les deux.",
                "You won. And you know what? I'm glad. I had forgotten why we do all this: for them, not to win. Come on, let's go back to Grandma at the camp, the two of us.",
                "Has ganado. ¿Y sabes qué? Me alegro. Había olvidado por qué hacemos todo esto: por ellas, no para ganar. Ven, volvamos con la abuela al campamento, los dos juntos.",
            ],
        ),
        _ => pick(
            lang,
            [
                "Regarde… Vous êtes revenus ensemble, Kaï et toi. La fougère se déroule, et toute la vallée respire. Tu as rencontré tout le monde, et chacun t'a aidé. Le monde est grand\u{a0}: il reste des maisons isolées, des villages, des créatures rares au fond des lacs. Merci, petit explorateur.",
                "Look… You came back together, Kaï and you. The fern is unfurling, and the whole valley breathes. You have met everyone, and everyone has helped you. The world is wide: there are still houses alone, villages, rare creatures at the bottom of lakes. Thank you, little explorer.",
                "Mira… Habéis vuelto juntos, Kaï y tú. El helecho se despliega y todo el valle respira. Has conocido a todos, y todos te han ayudado. El mundo es grande: quedan casas aisladas, pueblos, criaturas raras en el fondo de los lagos. Gracias, pequeño explorador.",
            ],
        ),
    }
}

fn ask(chapter: u8, lang: Lang) -> &'static str {
    match chapter {
        1 => pick(
            lang,
            [
                "Alors c'est toi que Mamie a choisi\u{a0}? Moi, c'est Kaï. Montre-moi ce que vaut ton équipe\u{a0}!",
                "So you're the one Grandma chose? I'm Kaï. Show me what your team is worth!",
                "¿Así que tú eres a quien eligió la abuela? Soy Kaï. ¡Enséñame lo que vale tu equipo!",
            ],
        ),
        2 => pick(
            lang,
            [
                "Mamie Aroha t'envoie\u{a0}? Ma roue ne tourne plus, la rivière boude. Reviens avec une créature d'eau, elle saura lui parler.",
                "Grandma Aroha sent you? My wheel no longer turns, the river is sulking. Come back with a water creature: it will know how to talk to it.",
                "¿Te envía la abuela Aroha? Mi rueda ya no gira, el río está enfurruñado. Vuelve con una criatura de agua: sabrá hablarle.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Tama t'a parlé du lac\u{a0}? Alors va d'abord le voir, au nord de la vallée, et reviens me dire ce que tu y as vu.",
                "Tama told you about the lake? Then go and see it first, north of the valley, and come back to tell me what you saw there.",
                "¿Tama te habló del lago? Entonces ve primero a verlo, al norte del valle, y vuelve a contarme lo que viste.",
            ],
        ),
        4 => pick(
            lang,
            [
                "Le lac\u{a0}? J'y étais avant toi\u{a0}! Cette fois, j'ai deux amis avec moi. Revanche\u{a0}!",
                "The lake? I was there before you! This time I have two friends with me. Rematch!",
                "¿El lago? ¡Yo llegué antes! Esta vez tengo dos amigos conmigo. ¡Revancha!",
            ],
        ),
        5 => pick(
            lang,
            [
                "Ho, moussaillon\u{a0}! La route du nord est rude. Reviens quand ta créature de tête aura atteint le niveau 12.",
                "Ahoy, young sailor! The road north is rough. Come back when the creature in front of your team has reached level 12.",
                "¡Ah del barco, grumete! El camino del norte es duro. Vuelve cuando la criatura al frente de tu equipo llegue al nivel 12.",
            ],
        ),
        6 => pick(
            lang,
            [
                "Les herbes ne poussent que là où les créatures sont heureuses. Lie-toi d'amitié avec huit espèces différentes, puis reviens.",
                "Herbs only grow where creatures are happy. Make friends with eight different species, then come back.",
                "Las hierbas solo crecen donde las criaturas son felices. Hazte amigo de ocho especies distintas y luego vuelve.",
            ],
        ),
        7 => pick(
            lang,
            [
                "Hine t'a dit la même chose qu'à moi, hein\u{a0}? Le Gardien ne parlera qu'à l'un de nous deux. Ce sera moi\u{a0}!",
                "Hine told you the same as me, right? The Keeper will only speak to one of us. It'll be me!",
                "Hine te dijo lo mismo que a mí, ¿verdad? El Guardián solo hablará con uno de los dos. ¡Seré yo!",
            ],
        ),
        8 => pick(
            lang,
            [
                "Hmm. Pas encore. Fais grandir une créature avec toi — qu'elle évolue — et nous parlerons.",
                "Hmm. Not yet. Grow a creature with you — let it evolve — and we will talk.",
                "Hmm. Todavía no. Haz crecer a una criatura contigo —que evolucione— y hablaremos.",
            ],
        ),
        9 => pick(
            lang,
            [
                "Le Gardien t'a parlé, à toi. Pas grave. Un dernier combat, pour de vrai, avec tout ce qu'on a. Prêt\u{a0}?",
                "The Keeper spoke to you. Fine. One last battle, for real, with everything we've got. Ready?",
                "El Guardián habló contigo. Da igual. Un último combate, de verdad, con todo lo que tenemos. ¿Listo?",
            ],
        ),
        _ => "…",
    }
}

fn chat(sp: Speaker, n: u8, lang: Lang) -> &'static str {
    let lines: [T3; 3] = match sp {
        Speaker::Aroha => [
            [
                "Prends ton temps, la vallée t'attendra. Et repose-toi au campement quand tu veux.",
                "Take your time, the valley will wait for you. And rest at the camp whenever you like.",
                "Tómate tu tiempo, el valle te esperará. Y descansa en el campamento cuando quieras.",
            ],
            [
                "Kaï a bon cœur, tu sais. Il veut juste que je sois fière de lui.",
                "Kaï has a good heart, you know. He just wants me to be proud of him.",
                "Kaï tiene buen corazón, ¿sabes? Solo quiere que esté orgullosa de él.",
            ],
            [
                "À ton âge, je connaissais déjà le nom de chaque créature de la prairie.",
                "At your age, I already knew the name of every creature of the meadow.",
                "A tu edad, yo ya conocía el nombre de cada criatura de la pradera.",
            ],
        ],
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
        Speaker::Lila => [
            [
                "Je dessine chaque chemin que tu prends. Le monde n'a pas de bord, tu sais.",
                "I draw every path you take. The world has no edge, you know.",
                "Dibujo cada camino que tomas. El mundo no tiene borde, ¿sabes?",
            ],
            [
                "Regarde ma carte\u{a0}: chaque croix marque une de tes haltes.",
                "Look at my map: every cross marks one of your stops.",
                "Mira mi mapa: cada cruz marca una de tus paradas.",
            ],
            [
                "Un jour, je dessinerai la carte du monde entier. Ça va me prendre du temps\u{a0}!",
                "One day I will draw the map of the whole world. It will take me a while!",
                "Un día dibujaré el mapa del mundo entero. ¡Me va a llevar tiempo!",
            ],
        ],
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
        Speaker::Keeper => [
            [
                "Écoute le vent dans les fougères. Il raconte tout ce qui a été.",
                "Listen to the wind in the ferns. It tells everything that has been.",
                "Escucha el viento en los helechos. Cuenta todo lo que ha sido.",
            ],
            [
                "Les légendes dorment au loin. Elles ne se montrent qu'à qui sait attendre.",
                "Legends sleep far away. They only show themselves to those who know how to wait.",
                "Las leyendas duermen lejos. Solo se muestran a quien sabe esperar.",
            ],
            [
                "J'ai vu passer bien des voyageurs. Peu prenaient le temps de s'asseoir. Toi, si.",
                "I have seen many travellers pass. Few took the time to sit down. You do.",
                "He visto pasar a muchos viajeros. Pocos se tomaban el tiempo de sentarse. Tú sí.",
            ],
        ],
        Speaker::Kai => [
            [
                "La prochaine fois, c'est moi qui gagne. Enfin… on verra bien, tous les deux\u{a0}!",
                "Next time, I win. Well… we'll see, the two of us!",
                "La próxima vez, gano yo. Bueno… ¡ya veremos, los dos!",
            ],
            [
                "Mamie dit que je devrais être plus patient. Elle a sûrement raison… mais pas aujourd'hui\u{a0}!",
                "Grandma says I should be more patient. She's probably right… but not today!",
                "La abuela dice que debería ser más paciente. Seguro que tiene razón… ¡pero hoy no!",
            ],
            [
                "Tes créatures te suivent comme si elles t'avaient toujours connu. Comment tu fais\u{a0}?",
                "Your creatures follow you as if they had always known you. How do you do it?",
                "Tus criaturas te siguen como si siempre te hubieran conocido. ¿Cómo lo haces?",
            ],
        ],
    };
    pick(lang, lines[usize::from(n) % lines.len()])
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
                "Kaï, le petit-fils de Mamie Aroha, t'attend dans la prairie\u{a0}: parle-lui.",
                "Kaï, Grandma Aroha's grandson, is waiting for you in the meadow: talk to him.",
                "Kaï, el nieto de la abuela Aroha, te espera en la pradera: habla con él.",
            ],
        ),
        2 => pick(
            lang,
            [
                "Va voir Tama, le meunier de Brumeval, au sud-ouest, avec une créature d'eau.",
                "Go and see Tama, the miller of Brumeval, to the south-west, with a water creature.",
                "Ve a ver a Tama, el molinero de Brumeval, al suroeste, con una criatura de agua.",
            ],
        ),
        3 => pick(
            lang,
            [
                "Va voir le lac, puis Lila, dans sa maison sur la colline, à l'est.",
                "See the lake, then Lila, in her house on the hill, to the east.",
                "Ve al lago, y luego a Lila, en su casa de la colina, al este.",
            ],
        ),
        4 => pick(
            lang,
            [
                "Kaï veut sa revanche\u{a0}: il t'attend un peu à l'ouest de la maison de Lila.",
                "Kaï wants a rematch: he is waiting a little west of Lila's house.",
                "Kaï quiere la revancha: te espera un poco al oeste de la casa de Lila.",
            ],
        ),
        5 => pick(
            lang,
            [
                "Rejoins le capitaine Rongo à Port-Koru, loin à l'ouest (créature de tête niveau 12).",
                "Meet Captain Rongo at Port-Koru, far to the west (creature in front at level 12).",
                "Reúnete con el capitán Rongo en Port-Koru, lejos al oeste (criatura al frente nivel 12).",
            ],
        ),
        6 => pick(
            lang,
            [
                "Va voir Hine à Pierrefeu, au nord, après t'être lié avec huit espèces.",
                "Go and see Hine at Pierrefeu, to the north, once friends with eight species.",
                "Ve a ver a Hine en Pierrefeu, al norte, tras hacerte amigo de ocho especies.",
            ],
        ),
        7 => pick(
            lang,
            [
                "Kaï te barre la route, au sud de Pierrefeu\u{a0}: trois créatures, cette fois.",
                "Kaï blocks your way, south of Pierrefeu: three creatures, this time.",
                "Kaï te corta el paso, al sur de Pierrefeu: tres criaturas, esta vez.",
            ],
        ),
        8 => pick(
            lang,
            [
                "Va à la cabane du Gardien, sur la route du sommet, avec une créature qui a évolué.",
                "Go to the Keeper's hut, on the road to the summit, with a creature that has evolved.",
                "Ve a la cabaña del Guardián, en el camino a la cumbre, con una criatura que haya evolucionado.",
            ],
        ),
        9 => pick(
            lang,
            [
                "Dernier combat contre Kaï, en contrebas de la cabane du Gardien.",
                "Last battle against Kaï, just below the Keeper's hut.",
                "Último combate contra Kaï, justo debajo de la cabaña del Guardián.",
            ],
        ),
        10 => pick(
            lang,
            [
                "Retourne voir Mamie Aroha au campement, avec Kaï.",
                "Go back to Grandma Aroha at the camp, with Kaï.",
                "Vuelve con la abuela Aroha al campamento, con Kaï.",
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

/// Where the player is in the story: "Chapitre 3 / 11", or the epilogue once it is over.
pub fn chapter_label(chapter: u8, lang: Lang) -> String {
    let total = crate::story::CHAPTERS.len();
    if usize::from(chapter) >= total {
        return pick(lang, ["Épilogue", "Epilogue", "Epílogo"]).into();
    }
    let n = usize::from(chapter) + 1;
    match lang {
        Lang::Fr => format!("Chapitre {n} / {total}"),
        Lang::En => format!("Chapter {n} / {total}"),
        Lang::Es => format!("Capítulo {n} / {total}"),
    }
}

/// The story so far, to read again: what each person said at the end of each chapter done.
pub fn recap(chapter: u8, lang: Lang) -> Vec<String> {
    crate::story::CHAPTERS
        .iter()
        .take(usize::from(chapter))
        .enumerate()
        .map(|(c, ch)| line(Role::Story(ch.speaker), Line::Thanks(c as u8), lang))
        .collect()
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
            "Le réveil du Grand Koru",
            "The waking of the Great Koru",
            "El despertar del Gran Koru",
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
        use crate::story::Speaker;
        for sp in [
            Speaker::Aroha,
            Speaker::Tama,
            Speaker::Lila,
            Speaker::Rongo,
            Speaker::Hine,
            Speaker::Keeper,
            Speaker::Kai,
        ] {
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
