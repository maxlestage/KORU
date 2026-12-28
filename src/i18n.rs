//! Every text of the site, in French, English and Spanish.
//!
//! [`Texts`] is a struct: a translation that forgets a field does not compile.

/// A language of the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    Fr,
    En,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Fr, Lang::En, Lang::Es];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Es => "es",
        }
    }

    /// The name of the language, in that language.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Fr => "Français",
            Lang::En => "English",
            Lang::Es => "Español",
        }
    }

    /// The Open Graph locale.
    pub fn locale(self) -> &'static str {
        match self {
            Lang::Fr => "fr_FR",
            Lang::En => "en_US",
            Lang::Es => "es_ES",
        }
    }

    pub fn parse(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::Fr => &FR,
            Lang::En => &EN,
            Lang::Es => &ES,
        }
    }
}

/// The preferred language of an `Accept-Language` header; French when none matches.
pub fn pick_lang(header: &str) -> Lang {
    let mut best: Option<(f32, Lang)> = None;
    for part in header.split(',') {
        let mut pieces = part.trim().split(';');
        let tag = pieces.next().unwrap_or("").trim().to_ascii_lowercase();
        let quality = pieces
            .find_map(|p| p.trim().strip_prefix("q=").and_then(|q| q.parse().ok()))
            .unwrap_or(1.0_f32);
        let primary = tag.split('-').next().unwrap_or("");
        if let Some(lang) = Lang::parse(primary)
            && best.is_none_or(|(q, _)| quality > q)
        {
            best = Some((quality, lang));
        }
    }
    best.map_or(Lang::Fr, |(_, lang)| lang)
}

type S = &'static str;

/// A long page (accessibility statement, privacy, legal notice): a title, an
/// introduction and its sections.
pub struct LongPage {
    pub title: S,
    pub description: S,
    pub intro: S,
    pub sections: &'static [(S, S)],
}

pub struct Texts {
    pub meta_title: S,
    pub meta_description: S,
    pub skip: S,
    /// Game, creatures, accessibility, systems, technology, roadmap, FAQ.
    pub nav: [S; 7],
    pub menu: S,
    pub close: S,
    pub home: S,
    pub language: S,
    pub calm: S,
    pub calm_on: S,
    pub calm_off: S,
    pub soon: S,
    pub coming: S,

    pub hero_kicker: S,
    pub hero_tagline: S,
    pub hero_text: S,
    pub hero_cta: S,
    pub hero_cta2: S,
    pub scroll: S,
    /// Value, suffix, label.
    pub stats: [(S, S, S); 4],
    pub marquee: [S; 8],

    pub game_eyebrow: S,
    pub game_title: S,
    pub game_lead: S,
    pub pillars: [(S, S); 4],
    pub koru_quote: S,

    pub story_eyebrow: S,
    pub story_title: S,
    pub story_lead: S,
    /// What each person of the story is, in the order of [`STORY_PEOPLE`](crate::server).
    pub story_people: [S; 8],

    pub creatures_eyebrow: S,
    pub creatures_title: S,
    pub creatures_lead: S,
    pub companion_title: S,
    pub companion_text: S,
    pub pet: S,
    pub evolve: S,
    pub bond: S,
    pub stage: S,
    pub companion_moods: [S; 4],

    pub access_eyebrow: S,
    pub access_title: S,
    pub access_lead: S,
    pub access: [(S, S); 24],
    pub access_more: S,
    pub hand_left: S,
    pub hand_right: S,
    pub hand_caption: S,

    pub systems_eyebrow: S,
    pub systems_title: S,
    pub systems_lead: S,
    pub systems: [(S, S); 14],

    pub tech_eyebrow: S,
    pub tech_title: S,
    pub tech_lead: S,
    /// Name, role, details: WebGL, the bridge, Rust, Swift (iOS), Android.
    pub layers: [(S, S, S); 5],
    pub tech_note_title: S,
    pub tech_note: S,
    pub rules: [(S, S); 3],

    pub roadmap_eyebrow: S,
    pub roadmap_title: S,
    pub roadmap_lead: S,
    pub now: S,
    pub next: S,
    pub later: S,
    pub phases: [(S, S); 5],

    pub faq_eyebrow: S,
    pub faq_title: S,
    pub faq: [(S, S); 7],

    pub install_title: S,
    pub install_text: S,
    pub install_ios: S,
    pub install_android: S,

    pub cta_title: S,
    pub cta_text: S,
    pub cta_follow: S,

    pub footer_tagline: S,
    pub footer_about: S,
    /// The game, resources, other sites of the author, legal, languages.
    pub footer_cols: [S; 5],
    pub footer_source: S,
    pub footer_issues: S,
    pub footer_news: S,
    pub footer_sitemap: S,
    /// The title of the licence paragraph of the legal notice, and its link.
    pub licence: S,
    pub footer_install: S,
    /// Device, then what to do on it: iPhone and iPad, Android, computer.
    pub footer_install_steps: [(S, S); 3],
    pub footer_built: S,
    pub footer_stack: S,
    pub footer_offline: S,
    pub footer_status: S,
    pub footer_made: S,
    pub footer_platforms: S,
    pub footer_values: [S; 4],
    pub footer_copyright: S,
    pub footer_independent: S,
    pub footer_signature: S,
    pub totop: S,

    pub accessibility: LongPage,
    pub privacy: LongPage,
    pub legal: LongPage,

    pub nf_title: S,
    pub nf_text: S,
    pub nf_back: S,
    /// The page shown without network, for a page never opened before.
    pub off_title: S,
    pub off_text: S,
    pub off_retry: S,
    pub off_home: S,
    pub choose_language: S,
    pub play_nav: S,
    pub play_cta: S,
    pub play_title: S,
    pub play_description: S,
    pub play_intro: S,
    pub play_note: S,
    pub play_level: S,
    pub play_energy: S,
    pub play_trust: S,
    pub play_team: S,
    pub play_bag: S,
    pub play_empty_bag: S,
    pub play_story: S,
    pub play_hand: S,
    pub play_gentle: S,
    pub play_new: S,
    pub play_confirm: S,
    pub play_new_warn: S,
    pub play_new_tip: S,
    pub play_new_game: S,
    pub play_welcome_back: S,
    pub play_file_title: S,
    pub play_file_help: S,
    pub play_file_save: S,
    pub play_file_open: S,
    pub play_file_found: S,
    pub play_file_take: S,
    pub play_file_keep: S,
    pub play_file_bad: S,
    pub play_file_newer: S,
    pub play_file_taken: S,
    pub play_all_done: S,
    pub play_creatures: S,
    pub play_refuge: S,
    pub play_bestiary: S,
    pub play_seen: S,
    pub play_friend: S,
    pub play_owned: S,
    /// The bestiary, a page at a time: the button that shows the next cards.
    pub play_more: S,
    /// From the settings, back to the game.
    pub play_back_to_game: S,
    pub play_refuge_empty: S,
    pub play_settings: S,
    pub play_world: S,
    pub play_hint: S,
    pub play_move: S,
    pub gallery_eyebrow: S,
    pub gallery_title: S,
    pub gallery_lead: S,
    pub gallery_battle: S,
    pub gallery_stream: S,
    pub gallery_world: S,
}

pub static FR: Texts = Texts {
    meta_title: "KORU — l'aventure de créatures qui se joue d'une seule main",
    meta_description: "KORU est un jeu mobile d'aventure et de créatures pour iOS et Android, pensé dès le premier jour pour les personnes hémiplégiques\u{a0}: tout se joue d'une seule main, sans chrono.",
    skip: "Aller au contenu",
    nav: [
        "Le jeu",
        "Créatures",
        "Accessibilité",
        "Systèmes",
        "Technologie",
        "Feuille de route",
        "FAQ",
    ],
    menu: "Menu",
    close: "Fermer",
    home: "Accueil",
    language: "Langue",
    calm: "Animations",
    calm_on: "Mettre les animations en pause",
    calm_off: "Relancer les animations",
    soon: "Bientôt sur iOS et Android",
    coming: "Bientôt disponible",

    hero_kicker: "Aventure · Créatures · Accessibilité",
    hero_tagline: "Une grande aventure qui se joue d'une seule main.",
    hero_text: "Explore un monde dessiné à la main, lie-toi d'amitié avec des créatures qui grandissent avec toi, et avance à ton rythme. KORU est pensé dès le premier jour pour les personnes hémiplégiques.",
    hero_cta: "Découvrir le jeu",
    hero_cta2: "Voir l'accessibilité",
    scroll: "Défiler",
    stats: [
        ("1", "", "main suffit pour tout jouer"),
        ("0", "", "chrono imposé"),
        ("2", "", "plateformes\u{a0}: iOS et Android"),
        ("3", "", "langues dès le lancement"),
    ],
    marquee: [
        "Une seule main",
        "Sans chrono",
        "Gauche ou droite",
        "Créatures",
        "Évolution",
        "Quêtes",
        "Tour par tour",
        "À ton rythme",
    ],

    game_eyebrow: "Le jeu",
    game_title: "Un monde qui se déroule comme une jeune fougère",
    game_lead: "KORU est un RPG d'aventure en 3D et en 2D\u{a0}: tu explores des îles vivantes, tu rencontres des créatures et tu construis des liens qui les font évoluer.",
    pillars: [
        (
            "Explorer",
            "Des forêts, des rivages et des îles suspendues à parcourir d'un simple glissement du pouce.",
        ),
        (
            "Rencontrer",
            "Chaque créature a son caractère, ses habitudes et ses moments préférés de la journée.",
        ),
        (
            "Se lier",
            "Pas de capture brutale\u{a0}: on gagne la confiance d'une créature, et elle choisit de te suivre.",
        ),
        (
            "Évoluer",
            "Tes créatures grandissent avec toi et se transforment au fil de vos aventures communes.",
        ),
    ],
    koru_quote: "Le koru, c'est la spirale de la fougère qui se déroule\u{a0}: un symbole de croissance et de renouveau. Exactement ce que l'on veut que le jeu fasse ressentir.",

    story_eyebrow: "L'histoire",
    story_title: "Les Chroniques de l'Éveil",
    story_lead: "Au pied d'une fougère géante, une créature blessée ne peut pas se lever seule. Tu l'aides, et vous partez ensemble\u{a0}: vingt et un chapitres en cinq actes, six choix qui comptent et trois fins. Rien ne presse, aucune réponse n'est mauvaise.",
    story_people: [
        "Elle veille sur le campement et connaît les plus vieilles histoires de la fougère.",
        "Son petit-fils, ton rival\u{a0}: il veut toujours arriver le premier, puis apprend à attendre.",
        "Le meunier de Brumeval, dont la roue ne tourne plus.",
        "La cartographe, qui suit les fils de lumière sous la terre.",
        "Le capitaine de Port-Koru, qui a vu une lumière sur la mer.",
        "La guérisseuse de Pierrefeu, qui accueille les bêtes blessées.",
        "Il vit sur la route du sommet et garde un vieux secret.",
        "Il a tant perdu qu'il veut que plus rien ne change. Il a ses raisons.",
    ],

    creatures_eyebrow: "Créatures",
    creatures_title: "Des compagnons qui grandissent avec toi",
    creatures_lead: "Dix des 151 créatures du jeu, chacune en trois formes\u{a0}: à toi de découvrir les autres en explorant.",
    companion_title: "Essaie avec Koruval",
    companion_text: "Une seule main suffit\u{a0}: touche les boutons pour gagner sa confiance et le faire évoluer.",
    pet: "Caresser",
    evolve: "Faire évoluer",
    bond: "Lien",
    stage: "Stade",
    companion_moods: ["Curieux", "Content", "Ravi", "Inséparable"],

    access_eyebrow: "Accessibilité",
    access_title: "Pensé avec et pour les personnes hémiplégiques",
    access_lead: "L'accessibilité n'est pas une option cachée dans un menu\u{a0}: c'est la manière dont tout le jeu est construit.",
    access: [
        (
            "Une seule main",
            "Chaque action se fait avec un seul pouce, de la main gauche comme de la main droite.",
        ),
        (
            "Interface miroir",
            "Les commandes passent du côté de ta main valide, en un geste, à tout moment.",
        ),
        (
            "Sans chrono",
            "Combats au tour par tour, aucune action limitée dans le temps, aucune pression.",
        ),
        (
            "Gestes simples",
            "Toucher et glisser, c'est tout\u{a0}: pas de pincement ni de geste à plusieurs doigts.",
        ),
        (
            "Grandes cibles",
            "Des boutons larges et espacés, dont la taille se règle selon tes besoins.",
        ),
        (
            "Ton rythme",
            "Vitesse des textes et des animations réglable, pause possible partout.",
        ),
        (
            "Retours multisensoriels",
            "Vibrations, sons et repères visuels confirment chaque action\u{a0}; une voix peut lire les textes.",
        ),
        (
            "Sauvegarde continue",
            "Le jeu enregistre chaque étape\u{a0}: des sessions courtes, sans rien perdre.",
        ),
        (
            "Balayage par contacteur",
            "Les boutons s'allument tour à tour et la voix les nomme\u{a0}: un seul grand bouton suffit pour tout choisir. Un contacteur branché marche aussi, et le pas à pas laisse tout le temps.",
        ),
        (
            "Un appui suffit",
            "«\u{a0}Jusqu'au bout\u{a0}» joue tout un combat, «\u{a0}Jusqu'à l'amitié\u{a0}» gagne une confiance\u{a0}: un appui au lieu de dix.",
        ),
        (
            "Peu de boutons à la fois",
            "Les destinations, la boutique et ce qui est autour attendent derrière un seul bouton.",
        ),
        (
            "Doux, normal ou difficile",
            "Trois modes de jeu\u{a0}; l'attaque la plus forte vient en premier, son efficacité écrite dessus.",
        ),
        (
            "Rappel de pause",
            "Après 20 ou 40 minutes, un message doux propose de reposer la main et le bras.",
        ),
        (
            "Appuis répétés ignorés",
            "Un deuxième appui trop rapide, dû à un tremblement ou à une raideur, ne compte pas.",
        ),
        (
            "Contraste élevé",
            "Noir, blanc et jaune, des bords nets\u{a0}: chaque bouton se distingue au premier coup d'œil.",
        ),
        (
            "Guidé en un appui",
            "«\u{a0}Voyager\u{a0}» mène d'un seul appui au village, à l'arène ou au service qui attend.",
        ),
        (
            "Un appui raté se répare",
            "Une vente, un achat, une évolution, un objet donné ou un combat quitté par erreur\u{a0}: «\u{a0}↩\u{a0}» le rattrape d'un appui. «\u{a0}Nouvelle partie\u{a0}» demande d'abord, et la partie se garde dans un fichier.",
        ),
        (
            "Un repère sur le bord",
            "Une bande vive longe le bord gauche ou droit de l'écran, le côté qui échappe le plus au regard.",
        ),
        (
            "Un joystick stable",
            "Un tremblement ne fait pas bouger le personnage, et «\u{a0}8 directions\u{a0}» le fait marcher bien droit.",
        ),
        (
            "Tenir pour jouer",
            "Avec «\u{a0}Durée d'appui\u{a0}», un bouton ne joue que s'il est tenu un instant\u{a0}: un effleurement ou un spasme ne compte pas.",
        ),
        (
            "De quel côté",
            "Un bouton qui mène à une créature ou à une personne dit où elle est à l'écran («\u{a0}devant à gauche\u{a0}»), et la voix le dit aussi.",
        ),
        (
            "Tout s'écoute",
            "Avec «\u{a0}Lire à voix haute\u{a0}», un bouton «\u{a0}Écouter\u{a0}» lit ce qu'il faut faire, où en est le combat, chaque créature, chaque espèce, chaque objet du sac et chaque réglage.",
        ),
        (
            "La quête à un appui",
            "Un bouton «\u{a0}📜\u{a0}» mène là où la quête se fait (l'eau, le potager, le feu, l'espèce à trouver), le prochain lieu du chemin reste visible, et ce qu'un service attend s'achète sans ouvrir la boutique.",
        ),
        (
            "Les réglages à portée de main",
            "Un bouton «\u{a0}Réglages\u{a0}» au-dessus du jeu y mène d'un appui, «\u{a0}Retour au jeu\u{a0}» ramène au monde, et le bestiaire se montre 24 espèces à la fois\u{a0}: plus de long défilement d'une main.",
        ),
    ],
    access_more: "Lire la déclaration d'accessibilité du site",
    hand_left: "Main gauche",
    hand_right: "Main droite",
    hand_caption: "Les commandes se placent du côté de la main qui joue.",

    systems_eyebrow: "Systèmes de jeu",
    systems_title: "Toute la logique du jeu, écrite en Rust",
    systems_lead: "Les règles vivent dans un cœur Rust unique, testé et partagé par iOS et Android.",
    systems: [
        (
            "Combat",
            "Tour par tour, lisible, pensé pour un seul pouce.",
        ),
        ("Créatures", "Caractères, affinités et comportements."),
        ("Lien", "Gagner la confiance plutôt que capturer de force."),
        ("Évolution", "Des transformations nées de vos aventures."),
        ("Quêtes", "Des histoires courtes à finir à ton rythme."),
        ("Inventaire", "Clair, trié, utilisable d'une main."),
        ("Progression", "On avance sans jamais être bloqué."),
        ("Sauvegarde", "Automatique, à chaque étape."),
        ("Accessibilité", "Réglages au cœur des règles du jeu."),
        ("Récompenses", "Encourager, jamais punir."),
        ("Arènes", "Trois dresseurs, puis un champion et son badge."),
        (
            "Pièces et marchands",
            "Gagner, acheter, revendre d'un appui.",
        ),
        (
            "Météo",
            "Averses et arc-en-ciel changent les créatures qu'on croise.",
        ),
        (
            "Potager",
            "Planter, marcher, cueillir\u{a0}: sans rien viser.",
        ),
    ],

    tech_eyebrow: "Technologie",
    tech_title: "Rust partout, du cœur jusqu'à l'image",
    tech_lead: "Rust décide de tout ce qui se passe et dessine aussi le monde\u{a0}: un seul code pour le navigateur, l'iPhone et Android.",
    layers: [
        (
            "WebGL et Godot",
            "Rendu",
            "Le monde en 3D, les modèles, les animations, la caméra et la lumière, dessinés par du Rust\u{a0}: compilé en WebAssembly sur le site, dans Godot 4.8 (godot-rust, sans GDScript) sur le téléphone.",
        ),
        (
            "Pont natif",
            "Couche d'interopérabilité",
            "Une interface native et stable entre les applis du téléphone et le cœur Rust.",
        ),
        (
            "Rust",
            "Toute la logique",
            "Combat, créatures, lien, évolution, quêtes, inventaire, progression, sauvegarde, accessibilité.",
        ),
        (
            "Swift",
            "Couche iOS",
            "La partie iOS est écrite en Swift\u{a0}: l'appli qui embarque le jeu, les vibrations, la voix et la sauvegarde sur l'appareil.",
        ),
        (
            "Android",
            "Build Android",
            "Le même jeu, en Rust dans Godot, compilé pour Android, testé et distribué sur le Play Store.",
        ),
    ],
    tech_note_title: "Validé par un prototype d'abord",
    tech_note: "Le jeu tourne déjà en entier dans le navigateur, hors ligne. Les applis iPhone et Android embarqueront ce même code\u{a0}: elles seront validées tôt sur de vrais téléphones (cycle de vie, performances, sauvegarde) avant d'aller plus loin.",
    rules: [
        ("C++", "Interdit"),
        ("C#", "Interdit"),
        ("Rust", "Pour tout le jeu"),
    ],

    roadmap_eyebrow: "Feuille de route",
    roadmap_title: "Petit d'abord, solide ensuite",
    roadmap_lead: "Pas de centaines de créatures d'un coup\u{a0}: un prototype jouable minimal, puis on grandit.",
    now: "En cours",
    next: "Ensuite",
    later: "Plus tard",
    phases: [
        (
            "Prototype technique",
            "Le cœur Rust dans une appli iOS et Android\u{a0}: cycle de vie, performances, débogage.",
        ),
        (
            "Prototype jouable minimal",
            "Une zone, trois créatures, un combat, un lien, une sauvegarde.",
        ),
        (
            "Tests d'accessibilité",
            "Des sessions de jeu avec des personnes hémiplégiques pour ajuster chaque geste.",
        ),
        (
            "Le monde grandit",
            "Nouvelles îles, nouvelles créatures, quêtes et évolutions.",
        ),
        (
            "Lancement",
            "Sortie sur l'App Store et le Google Play Store.",
        ),
    ],

    faq_eyebrow: "FAQ",
    faq_title: "Questions fréquentes",
    faq: [
        (
            "Quand sort KORU\u{a0}?",
            "KORU est en développement. Le prototype passe d'abord, la date de sortie sera annoncée ici.",
        ),
        (
            "Sur quels appareils\u{a0}?",
            "Sur iPhone et iPad (iOS) et sur les téléphones et tablettes Android.",
        ),
        (
            "Faut-il les deux mains pour jouer\u{a0}?",
            "Non. Tout le jeu se joue avec une seule main, gauche ou droite, et l'interface s'adapte à ton côté.",
        ),
        (
            "Y a-t-il des actions chronométrées\u{a0}?",
            "Aucune. Les combats sont au tour par tour et tu peux mettre le jeu en pause à tout moment.",
        ),
        (
            "Le jeu sera-t-il gratuit\u{a0}?",
            "Le modèle économique n'est pas encore décidé. Il sera annoncé clairement avant le lancement.",
        ),
        (
            "En quelles langues\u{a0}?",
            "En français, en anglais et en espagnol dès le lancement.",
        ),
        (
            "Comment suivre le projet\u{a0}?",
            "Installe ce site sur ton écran d'accueil\u{a0}: il fonctionne hors ligne et affiche les nouveautés à chaque ouverture.",
        ),
    ],

    install_title: "Garde KORU dans ta poche",
    install_text: "Ce site s'installe comme une application et reste disponible hors ligne.",
    install_ios: "Sur iPhone\u{a0}: bouton Partager, puis «\u{a0}Sur l'écran d'accueil\u{a0}».",
    install_android: "Sur Android\u{a0}: menu ⋮, puis «\u{a0}Installer l'application\u{a0}».",

    cta_title: "L'aventure commence bientôt",
    cta_text: "KORU arrive sur iOS et Android. Une seule main, ton rythme, tes créatures.",
    cta_follow: "Suivre le projet",

    footer_tagline: "L'aventure de créatures qui se joue d'une seule main.",
    footer_about: "KORU est un jeu mobile d'aventure et de créatures en 3D et en 2D, conçu pour être entièrement jouable par les personnes hémiplégiques.",
    footer_cols: [
        "Le jeu",
        "Ressources",
        "Du même auteur",
        "Informations légales",
        "Langues",
    ],
    footer_source: "Code source",
    footer_issues: "Signaler un problème",
    footer_news: "Nouveautés",
    footer_sitemap: "Plan du site",
    licence: "Licence",
    footer_install: "Installer l'application",
    footer_install_steps: [
        (
            "iPhone et iPad",
            "Dans Safari\u{a0}: Partager, puis «\u{a0}Sur l'écran d'accueil\u{a0}».",
        ),
        (
            "Android",
            "Dans Chrome\u{a0}: menu ⋮, puis «\u{a0}Installer l'application\u{a0}».",
        ),
        (
            "Ordinateur",
            "Dans Chrome ou Edge\u{a0}: l'icône d'installation, dans la barre d'adresse.",
        ),
    ],
    footer_built: "Site écrit en Rust avec Paquets",
    footer_stack: "Jeu\u{a0}: Rust et Godot · iOS\u{a0}: Swift",
    footer_offline: "Disponible hors ligne",
    footer_status: "Projet en développement",
    footer_made: "Fait avec soin, pour toutes les mains.",
    footer_platforms: "Plateformes",
    footer_values: [
        "Aucun traceur",
        "Aucun cookie",
        "Mouvements réduits respectés",
        "Mobile d'abord",
    ],
    footer_copyright: "© 2026 Maxime Nathan Lestage. Tous droits réservés.",
    footer_independent: "KORU est un projet indépendant, sans lien avec Godot, l'App Store ou Google Play. Les noms et marques cités appartiennent à leurs propriétaires.",
    footer_signature: "Conçu et développé par Maxime Nathan Lestage",
    totop: "Retour en haut de la page",

    accessibility: LongPage {
        title: "Déclaration d'accessibilité",
        description: "Comment le site de KORU est rendu accessible, et comment nous signaler un problème.",
        intro: "Le jeu KORU est conçu pour les personnes hémiplégiques. Son site suit la même exigence\u{a0}: il doit pouvoir être lu et utilisé d'une seule main, au clavier, avec un lecteur d'écran et sans animation.",
        sections: &[
            (
                "Notre objectif",
                "Le site vise le niveau AA des règles WCAG 2.2\u{a0}: contrastes élevés, textes redimensionnables, structure claire de titres et de repères, liens et boutons explicites.",
            ),
            (
                "Une seule main",
                "Sur téléphone, la navigation principale est en bas de l'écran, à portée de pouce. Toutes les cibles tactiles mesurent au moins 48 pixels et rien ne demande de geste à plusieurs doigts.",
            ),
            (
                "Animations",
                "Le site est très animé, mais il respecte le réglage «\u{a0}réduire les animations\u{a0}» de ton appareil. Un bouton Animations permet aussi de tout mettre en pause, et ce choix est retenu.",
            ),
            (
                "Clavier et lecteurs d'écran",
                "Un lien d'évitement mène directement au contenu, le focus est toujours visible, les illustrations décoratives sont ignorées par les lecteurs d'écran et chaque page indique sa langue.",
            ),
            (
                "Le prototype jouable",
                "Le jeu a ses réglages d'accessibilité, rangés en quatre sections titrées\u{a0}: main qui joue, balayage au contacteur (automatique ou pas à pas, à l'écran ou avec un contacteur branché qui tape Espace ou Entrée, et ses réglages toujours à portée), boutons agrandis jusqu'à 200\u{a0}%, appuis répétés ignorés, appui à tenir un instant, joystick stable ou sur 8 directions pour une main qui tremble, lecture à voix haute, rappel de pause, contraste élevé et repère vif sur le bord oublié de l'écran. Une vente, un achat ou un combat quitté par erreur s'annule d'un appui, et la partie s'enregistre toute seule. Un bouton «\u{a0}Réglages\u{a0}» au-dessus du jeu mène à ces réglages d'un appui, et chacun peut se faire lire à voix haute.",
            ),
            (
                "Nous signaler un problème",
                "Si une partie du site te pose problème, ouvre un ticket sur le dépôt GitHub du projet\u{a0}: nous corrigerons au plus vite.",
            ),
        ],
    },
    privacy: LongPage {
        title: "Confidentialité",
        description: "Le site de KORU ne collecte aucune donnée personnelle\u{a0}: aucun cookie, aucun traceur, aucune mesure d'audience.",
        intro: "Ce site n'a besoin de rien savoir de toi. Il ne collecte aucune donnée personnelle et ne contient aucun outil de suivi.",
        sections: &[
            (
                "Aucun cookie, aucun traceur",
                "Pas de cookie publicitaire, pas de mesure d'audience, pas de bouton de réseau social qui te suit, pas de police ni de script chargés depuis un autre site.",
            ),
            (
                "Ce qui reste sur ton appareil",
                "Le site enregistre localement ton choix pour les animations, le prototype jouable y garde ta partie et tes réglages, et le service worker conserve une copie des pages pour fonctionner hors ligne. Rien de tout cela n'est envoyé.",
            ),
            (
                "Hébergement",
                "Les pages sont servies par GitHub Pages. Comme tout serveur web, il peut conserver temporairement des journaux techniques (adresse IP, page demandée) pour la sécurité du service.",
            ),
            (
                "Le jeu",
                "Le jeu KORU aura sa propre politique de confidentialité, publiée avant le lancement sur les stores.",
            ),
            (
                "Contact",
                "Pour toute question sur la confidentialité, ouvre un ticket sur le dépôt GitHub du projet.",
            ),
        ],
    },
    legal: LongPage {
        title: "Mentions légales",
        description: "Éditeur, hébergement et propriété intellectuelle du site de KORU.",
        intro: "Informations sur l'édition et l'hébergement du site de présentation de KORU.",
        sections: &[
            (
                "Éditeur",
                "Le site et le jeu KORU sont créés par Maxime Nathan Lestage.",
            ),
            (
                "Hébergement",
                "GitHub Pages\u{a0}: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis.",
            ),
            (
                "Propriété intellectuelle",
                "Le nom KORU, ses créatures, ses illustrations et ses textes sont protégés. Toute reproduction sans autorisation écrite est interdite.",
            ),
            (
                "Licence",
                "Tous droits réservés. Le code source se lit sur GitHub, mais il ne peut pas être copié ni réutilisé sans l'autorisation écrite de l'auteur.",
            ),
            (
                "Contact",
                "Écris un message sur la page du projet\u{a0}: https://github.com/maxlestage/KORU/issues",
            ),
            (
                "Technologie",
                "Le site est entièrement écrit en Rust avec le framework Paquets. Il ne charge aucune ressource externe.",
            ),
            (
                "Projet en développement",
                "Les informations présentées décrivent un jeu en cours de création\u{a0}: fonctionnalités, visuels et calendrier peuvent évoluer.",
            ),
        ],
    },

    nf_title: "Cette page s'est perdue dans la forêt",
    nf_text: "Koruval a cherché partout, mais cette adresse n'existe pas.",
    nf_back: "Retour à l'accueil",
    off_title: "La forêt est hors ligne",
    off_text: "Tu n'as pas de réseau et cette page n'est pas gardée sur ton appareil. L'accueil et les pages déjà vues marchent sans connexion.",
    off_retry: "Réessayer",
    off_home: "Aller à l'accueil",
    choose_language: "Choisis ta langue",
    play_nav: "Jouer",
    play_cta: "Jouer au prototype",
    play_title: "Prototype jouable",
    play_description: "Joue au prototype de KORU dans ton navigateur, d'une seule main\u{a0}: explore, apaise, lie-toi d'amitié avec des créatures et fais-les évoluer.",
    play_intro: "Le vrai cœur du jeu, écrit en Rust, tourne ici dans ton navigateur\u{a0}: le même code que les futures versions iOS et Android. Tout se joue d'une main, sans chrono, et la partie s'enregistre toute seule.",
    play_note: "Prototype en développement\u{a0}: les graphismes en 3D et en 2D s'affinent encore.",
    play_level: "niv.",
    play_energy: "Énergie",
    play_trust: "Confiance",
    play_team: "Équipe",
    play_bag: "Sac",
    play_empty_bag: "vide",
    play_story: "Récit",
    play_hand: "Main qui joue",
    play_gentle: "Mode doux",
    play_new: "Nouvelle partie",
    play_confirm: "Oui, effacer et recommencer",
    play_new_warn: "La partie en cours sera effacée\u{a0}:",
    play_new_tip: "Pour la retrouver plus tard, garde-la d'abord dans un fichier, juste au-dessus.",
    play_new_game: "Une nouvelle aventure commence au campement.",
    play_welcome_back: "Bon retour\u{a0}! Ta partie a été retrouvée.",
    play_file_title: "Ta partie dans un fichier",
    play_file_help: "Pour la reprendre sur un autre téléphone ou ordinateur, ou après avoir vidé le navigateur. Rien n'est envoyé sur Internet.",
    play_file_save: "Garder la partie dans un fichier",
    play_file_open: "Reprendre une partie depuis un fichier",
    play_file_found: "Partie trouvée dans le fichier\u{a0}:",
    play_file_take: "Jouer cette partie (elle remplace celle en cours)",
    play_file_keep: "Non, garder la partie en cours",
    play_file_bad: "Ce fichier n'est pas une partie de KORU. La partie en cours n'a pas changé.",
    play_file_newer: "Cette partie vient d'une version plus récente de KORU\u{a0}: recharge la page, puis essaie encore. La partie en cours n'a pas changé.",
    play_file_taken: "Partie reprise depuis le fichier.",
    play_all_done: "Toutes les quêtes du prototype sont accomplies. Bravo\u{a0}!",
    play_creatures: "Mes créatures",
    play_refuge: "Refuge",
    play_bestiary: "Bestiaire",
    play_seen: "Vue",
    play_friend: "Amie",
    play_owned: "avec toi",
    play_more: "Voir la suite",
    play_back_to_game: "Retour au jeu",
    play_refuge_empty: "Le refuge est vide\u{a0}: tes nouveaux amis y viendront quand l'équipe est complète.",
    play_settings: "Réglages d'accessibilité",
    play_world: "Le monde de KORU en 3D",
    play_hint: "Touche le sol ou pousse le joystick pour marcher, une créature pour la rencontrer, un objet pour le ramasser.",
    play_move: "Se déplacer",
    gallery_eyebrow: "Aperçu 3D",
    gallery_title: "Le monde de KORU en 3D",
    gallery_lead: "Ces images sont dessinées par le même code Rust que le jeu\u{a0}: le monde ouvert, ses forêts, son ruisseau, sa faune et ses créatures, avec leur lumière et leur brume.",
    gallery_battle: "Un combat dans la prairie",
    gallery_stream: "Le long du ruisseau",
    gallery_world: "Le monde vu du ciel",
};

pub static EN: Texts = Texts {
    meta_title: "KORU — the creature adventure you play with one hand",
    meta_description: "KORU is a mobile adventure and creature game for iOS and Android, designed from day one for people living with hemiplegia: everything is played with one hand, with no timers.",
    skip: "Skip to content",
    nav: [
        "The game",
        "Creatures",
        "Accessibility",
        "Systems",
        "Technology",
        "Roadmap",
        "FAQ",
    ],
    menu: "Menu",
    close: "Close",
    home: "Home",
    language: "Language",
    calm: "Animations",
    calm_on: "Pause the animations",
    calm_off: "Play the animations",
    soon: "Coming soon to iOS and Android",
    coming: "Coming soon",

    hero_kicker: "Adventure · Creatures · Accessibility",
    hero_tagline: "A grand adventure you play with one hand.",
    hero_text: "Explore a hand-drawn world, befriend creatures that grow with you, and move forward at your own pace. KORU is designed from day one for people living with hemiplegia.",
    hero_cta: "Discover the game",
    hero_cta2: "See accessibility",
    scroll: "Scroll",
    stats: [
        ("1", "", "hand is all you need to play"),
        ("0", "", "timers, ever"),
        ("2", "", "platforms: iOS and Android"),
        ("3", "", "languages at launch"),
    ],
    marquee: [
        "One hand",
        "No timers",
        "Left or right",
        "Creatures",
        "Evolution",
        "Quests",
        "Turn-based",
        "Your pace",
    ],

    game_eyebrow: "The game",
    game_title: "A world that unfurls like a young fern",
    game_lead: "KORU is a 3D and 2D adventure RPG: you explore living islands, meet creatures and build bonds that make them evolve.",
    pillars: [
        (
            "Explore",
            "Forests, shores and floating islands, all crossed with a simple swipe of the thumb.",
        ),
        (
            "Meet",
            "Every creature has its own personality, habits and favourite time of day.",
        ),
        (
            "Bond",
            "No harsh capture: you earn a creature's trust, and it chooses to follow you.",
        ),
        (
            "Evolve",
            "Your creatures grow with you and transform through the adventures you share.",
        ),
    ],
    koru_quote: "The koru is the spiral of an unfurling fern frond: a symbol of growth and new beginnings. Exactly what we want the game to make you feel.",

    story_eyebrow: "The story",
    story_title: "The Chronicles of the Awakening",
    story_lead: "At the foot of a giant fern, a wounded creature cannot get up on its own. You help it, and you set off together: twenty-one chapters in five acts, six choices that matter and three endings. No hurry, and no wrong answer.",
    story_people: [
        "She looks after the camp and knows the oldest stories of the fern.",
        "Her grandson, your rival: he always wants to be first, then learns to wait.",
        "The miller of Brumeval, whose wheel no longer turns.",
        "The map-maker, who follows the threads of light under the ground.",
        "The captain of Port-Koru, who saw a light over the sea.",
        "The healer of Pierrefeu, who takes in wounded animals.",
        "He lives on the road to the summit and keeps an old secret.",
        "He has lost so much that he wants nothing to change any more. He has his reasons.",
    ],

    creatures_eyebrow: "Creatures",
    creatures_title: "Companions that grow with you",
    creatures_lead: "Ten of the 151 creatures of the game, each with three stages of evolution: discover the others as you explore.",
    companion_title: "Try it with Koruval",
    companion_text: "One hand is enough: tap the buttons to earn its trust and help it evolve.",
    pet: "Pet",
    evolve: "Evolve",
    bond: "Bond",
    stage: "Stage",
    companion_moods: ["Curious", "Happy", "Delighted", "Inseparable"],

    access_eyebrow: "Accessibility",
    access_title: "Designed with and for people living with hemiplegia",
    access_lead: "Accessibility is not an option hidden in a menu: it is how the whole game is built.",
    access: [
        (
            "One hand",
            "Every action takes a single thumb, with the left hand as well as the right.",
        ),
        (
            "Mirrored interface",
            "Controls move to the side of your able hand, in one gesture, at any time.",
        ),
        (
            "No timers",
            "Turn-based battles, no time-limited actions, no pressure.",
        ),
        (
            "Simple gestures",
            "Tap and swipe, that's all: no pinching and no multi-finger gestures.",
        ),
        (
            "Large targets",
            "Wide, well-spaced buttons whose size you can adjust to your needs.",
        ),
        (
            "Your pace",
            "Adjustable text and animation speed, and pause anywhere.",
        ),
        (
            "Multisensory feedback",
            "Vibrations, sounds and visual cues confirm every action; a voice can read the texts aloud.",
        ),
        (
            "Continuous saving",
            "The game saves every step: short sessions, nothing lost.",
        ),
        (
            "Switch scanning",
            "Buttons light up in turn and the voice names them: one big button is enough to choose everything. A plugged-in switch works too, and step by step leaves all the time needed.",
        ),
        (
            "One tap is enough",
            "“Fight to the end” plays a whole battle, “Until it trusts you” wins a friend: one tap instead of ten.",
        ),
        (
            "Few buttons at a time",
            "Places to go, the shop and what is around wait behind a single button.",
        ),
        (
            "Gentle, normal or hard",
            "Three game modes; the strongest move comes first, with how well it works written on it.",
        ),
        (
            "Break reminder",
            "After 20 or 40 minutes, a gentle message suggests resting the hand and arm.",
        ),
        (
            "Repeated taps ignored",
            "A second tap that comes too fast, from a tremor or stiffness, does not count.",
        ),
        (
            "High contrast",
            "Black, white and yellow with sharp edges: every button stands out at a glance.",
        ),
        (
            "Guided in one tap",
            "“Travel” leads in a single tap to the village, the arena or the favour that waits.",
        ),
        (
            "A missed tap can be undone",
            "A sale, a purchase, an evolution, a thing given or a battle left by mistake: “↩” takes it back in one tap. “New game” asks first, and the game can be kept in a file.",
        ),
        (
            "A marker on the edge",
            "A bright band runs along the left or right edge of the screen, the side the eye tends to miss.",
        ),
        (
            "A steady joystick",
            "A tremor does not move the character, and \"8 directions\" makes it walk straight.",
        ),
        (
            "Hold to play",
            "With \"Hold duration\", a button only plays when held for a moment: a brush or a spasm does not count.",
        ),
        (
            "Which side",
            "A button that leads to a creature or a person says where it is on the screen (\"ahead, left\"), and the voice says it too.",
        ),
        (
            "Everything can be heard",
            "With \"Read aloud\", a \"Listen\" button reads what to do next, how the battle stands, each creature, each species, each thing in the bag and each setting.",
        ),
        (
            "The quest one tap away",
            "A \"📜\" button leads where the quest is done (the water, the garden, the fire, the species to find), the next place on the way stays in sight, and what a favour needs can be bought without opening the shop.",
        ),
        (
            "Settings within reach",
            "A \"Settings\" button above the game leads there in one tap, \"Back to the game\" returns to the world, and the bestiary shows 24 species at a time: no long one-handed scrolling.",
        ),
    ],
    access_more: "Read the website's accessibility statement",
    hand_left: "Left hand",
    hand_right: "Right hand",
    hand_caption: "Controls sit on the side of the hand that plays.",

    systems_eyebrow: "Game systems",
    systems_title: "All the game logic, written in Rust",
    systems_lead: "The rules live in a single Rust core, tested and shared by iOS and Android.",
    systems: [
        ("Battles", "Turn-based, readable, made for one thumb."),
        ("Creatures", "Personalities, affinities and behaviours."),
        ("Bonding", "Earning trust instead of capturing by force."),
        ("Evolution", "Transformations born from your adventures."),
        ("Quests", "Short stories to finish at your own pace."),
        ("Inventory", "Clear, sorted, usable with one hand."),
        ("Progression", "Always moving forward, never stuck."),
        ("Saving", "Automatic, at every step."),
        ("Accessibility", "Settings at the heart of the rules."),
        ("Rewards", "Encourage, never punish."),
        ("Arenas", "Three trainers, then a champion and a badge."),
        ("Coins and merchants", "Earn, buy, sell back in one tap."),
        (
            "Weather",
            "Showers and rainbows change the creatures you meet.",
        ),
        ("Garden", "Plant, walk, pick: nothing to aim at."),
    ],

    tech_eyebrow: "Technology",
    tech_title: "Rust everywhere, from the heart to the picture",
    tech_lead: "Rust decides everything that happens and draws the world too: one code for the browser, iPhone and Android.",
    layers: [
        (
            "WebGL and Godot",
            "Rendering",
            "The 3D world, models, animations, camera and light, drawn by Rust: compiled to WebAssembly on the site, inside Godot 4.8 (godot-rust, no GDScript) on the phone.",
        ),
        (
            "Native bridge",
            "Interop layer",
            "A stable native interface between the phone apps and the Rust core.",
        ),
        (
            "Rust",
            "All the logic",
            "Battles, creatures, bonding, evolution, quests, inventory, progression, saving, accessibility.",
        ),
        (
            "Swift",
            "iOS layer",
            "The iOS part is written in Swift: the app that carries the game, vibrations, voice and saving on the device.",
        ),
        (
            "Android",
            "Android build",
            "The same game, in Rust inside Godot, compiled for Android, tested and shipped on the Play Store.",
        ),
    ],
    tech_note_title: "Proven by a prototype first",
    tech_note: "The whole game already runs in the browser, offline. The iPhone and Android apps will carry this same code: they will be validated early on real phones (lifecycle, performance, saving) before going further.",
    rules: [
        ("C++", "Not allowed"),
        ("C#", "Not allowed"),
        ("Rust", "For the whole game"),
    ],

    roadmap_eyebrow: "Roadmap",
    roadmap_title: "Small first, solid next",
    roadmap_lead: "No hundreds of creatures at once: a minimal playable prototype, then we grow.",
    now: "In progress",
    next: "Next",
    later: "Later",
    phases: [
        (
            "Technical prototype",
            "The Rust core in an iOS and Android app: lifecycle, performance, debugging.",
        ),
        (
            "Minimal playable prototype",
            "One area, three creatures, one battle, one bond, one save.",
        ),
        (
            "Accessibility testing",
            "Play sessions with people living with hemiplegia to fine-tune every gesture.",
        ),
        (
            "The world grows",
            "New islands, new creatures, quests and evolutions.",
        ),
        (
            "Launch",
            "Release on the App Store and the Google Play Store.",
        ),
    ],

    faq_eyebrow: "FAQ",
    faq_title: "Frequently asked questions",
    faq: [
        (
            "When does KORU come out?",
            "KORU is in development. The prototype comes first; the release date will be announced here.",
        ),
        (
            "On which devices?",
            "On iPhone and iPad (iOS) and on Android phones and tablets.",
        ),
        (
            "Do I need both hands to play?",
            "No. The whole game is played with one hand, left or right, and the interface adapts to your side.",
        ),
        (
            "Are there any timed actions?",
            "None. Battles are turn-based and you can pause the game at any moment.",
        ),
        (
            "Will the game be free?",
            "The business model has not been decided yet. It will be announced clearly before launch.",
        ),
        (
            "In which languages?",
            "In French, English and Spanish from launch.",
        ),
        (
            "How can I follow the project?",
            "Install this website on your home screen: it works offline and shows what's new each time you open it.",
        ),
    ],

    install_title: "Keep KORU in your pocket",
    install_text: "This website installs like an app and stays available offline.",
    install_ios: "On iPhone: Share button, then “Add to Home Screen”.",
    install_android: "On Android: ⋮ menu, then “Install app”.",

    cta_title: "The adventure begins soon",
    cta_text: "KORU is coming to iOS and Android. One hand, your pace, your creatures.",
    cta_follow: "Follow the project",

    footer_tagline: "The creature adventure you play with one hand.",
    footer_about: "KORU is a 3D and 2D mobile adventure and creature game, designed to be fully playable by people living with hemiplegia.",
    footer_cols: [
        "The game",
        "Resources",
        "By the same author",
        "Legal",
        "Languages",
    ],
    footer_source: "Source code",
    footer_issues: "Report a problem",
    footer_news: "What's new",
    footer_sitemap: "Site map",
    licence: "Licence",
    footer_install: "Install the app",
    footer_install_steps: [
        (
            "iPhone and iPad",
            "In Safari: Share, then “Add to Home Screen”.",
        ),
        ("Android", "In Chrome: ⋮ menu, then “Install app”."),
        (
            "Computer",
            "In Chrome or Edge: the install icon, in the address bar.",
        ),
    ],
    footer_built: "Website written in Rust with Paquets",
    footer_stack: "Game: Rust and Godot · iOS: Swift",
    footer_offline: "Available offline",
    footer_status: "In development",
    footer_made: "Made with care, for every hand.",
    footer_platforms: "Platforms",
    footer_values: [
        "No trackers",
        "No cookies",
        "Reduced motion respected",
        "Mobile first",
    ],
    footer_copyright: "© 2026 Maxime Nathan Lestage. All rights reserved.",
    footer_independent: "KORU is an independent project, not affiliated with Godot, the App Store or Google Play. The names and trademarks quoted belong to their owners.",
    footer_signature: "Designed and developed by Maxime Nathan Lestage",
    totop: "Back to top",

    accessibility: LongPage {
        title: "Accessibility statement",
        description: "How the KORU website is made accessible, and how to report a problem.",
        intro: "The KORU game is designed for people living with hemiplegia. Its website holds itself to the same standard: it must be readable and usable with one hand, with a keyboard, with a screen reader and without animation.",
        sections: &[
            (
                "Our goal",
                "The website aims for WCAG 2.2 level AA: strong contrast, resizable text, a clear structure of headings and landmarks, explicit links and buttons.",
            ),
            (
                "One hand",
                "On phones, the main navigation sits at the bottom of the screen, within thumb reach. Every touch target is at least 48 pixels and nothing needs a multi-finger gesture.",
            ),
            (
                "Animations",
                "The website is full of motion, but it respects your device's “reduce motion” setting. An Animations button can also pause everything, and your choice is remembered.",
            ),
            (
                "Keyboard and screen readers",
                "A skip link goes straight to the content, focus is always visible, decorative illustrations are hidden from screen readers and every page declares its language.",
            ),
            (
                "The playable prototype",
                "The game has its own accessibility settings, sorted into four titled sections: playing hand, switch scanning (automatic or step by step, on screen or with a plugged-in switch that types Space or Enter, its settings always within reach), buttons enlarged up to 200%, repeated taps ignored, hold-to-play buttons, a steady or eight-direction joystick for a hand that trembles, read aloud, break reminder, high contrast and a bright marker on the overlooked edge of the screen. A sale, a purchase or a battle left by mistake is undone in one tap, and the game saves itself. A \"Settings\" button above the game leads to these settings in one tap, and each can be read aloud.",
            ),
            (
                "Report a problem",
                "If any part of the website gets in your way, open an issue on the project's GitHub repository: we will fix it as soon as possible.",
            ),
        ],
    },
    privacy: LongPage {
        title: "Privacy",
        description: "The KORU website collects no personal data: no cookies, no trackers, no analytics.",
        intro: "This website does not need to know anything about you. It collects no personal data and contains no tracking tools.",
        sections: &[
            (
                "No cookies, no trackers",
                "No advertising cookies, no analytics, no social buttons following you, no fonts or scripts loaded from another website.",
            ),
            (
                "What stays on your device",
                "The website stores your animation choice locally, the playable prototype keeps your game and your settings there, and the service worker keeps a copy of the pages to work offline. None of it is ever sent.",
            ),
            (
                "Hosting",
                "Pages are served by GitHub Pages. Like any web server, it may briefly keep technical logs (IP address, requested page) for the security of the service.",
            ),
            (
                "The game",
                "The KORU game will have its own privacy policy, published before launch on the stores.",
            ),
            (
                "Contact",
                "For any privacy question, open an issue on the project's GitHub repository.",
            ),
        ],
    },
    legal: LongPage {
        title: "Legal notice",
        description: "Publisher, hosting and intellectual property of the KORU website.",
        intro: "Information about the publishing and hosting of the KORU presentation website.",
        sections: &[
            (
                "Publisher",
                "The KORU website and game are created by Maxime Nathan Lestage.",
            ),
            (
                "Hosting",
                "GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA.",
            ),
            (
                "Intellectual property",
                "The KORU name, its creatures, illustrations and texts are protected. Any reproduction without written permission is prohibited.",
            ),
            (
                "Licence",
                "All rights reserved. The source code can be read on GitHub, but it may not be copied or reused without the author's written permission.",
            ),
            (
                "Contact",
                "Write a message on the project's page: https://github.com/maxlestage/KORU/issues",
            ),
            (
                "Technology",
                "The website is written entirely in Rust with the Paquets framework. It loads no external resources.",
            ),
            (
                "Work in progress",
                "The information shown describes a game being created: features, visuals and schedule may change.",
            ),
        ],
    },

    nf_title: "This page got lost in the forest",
    nf_text: "Koruval looked everywhere, but this address does not exist.",
    nf_back: "Back to home",
    off_title: "The forest is offline",
    off_text: "You have no network and this page is not saved on your device. The home page and the pages already seen work without a connection.",
    off_retry: "Try again",
    off_home: "Go to the home page",
    choose_language: "Choose your language",
    play_nav: "Play",
    play_cta: "Play the prototype",
    play_title: "Playable prototype",
    play_description: "Play the KORU prototype in your browser, with one hand: explore, calm, befriend creatures and help them evolve.",
    play_intro: "The real core of the game, written in Rust, runs here in your browser: the same code as the future iOS and Android versions. Everything is played with one hand, with no timers, and the game saves itself.",
    play_note: "Prototype in development: the 3D and 2D graphics are still being refined.",
    play_level: "lv.",
    play_energy: "Energy",
    play_trust: "Trust",
    play_team: "Team",
    play_bag: "Bag",
    play_empty_bag: "empty",
    play_story: "Story",
    play_hand: "Playing hand",
    play_gentle: "Gentle mode",
    play_new: "New game",
    play_confirm: "Yes, erase and start again",
    play_new_warn: "The current game will be erased:",
    play_new_tip: "To find it again later, keep it in a file first, just above.",
    play_new_game: "A new adventure begins at the camp.",
    play_welcome_back: "Welcome back! Your game was found.",
    play_file_title: "Your game in a file",
    play_file_help: "To pick it up on another phone or computer, or after clearing the browser. Nothing is sent over the Internet.",
    play_file_save: "Keep the game in a file",
    play_file_open: "Pick up a game from a file",
    play_file_found: "Game found in the file:",
    play_file_take: "Play this game (it replaces the current one)",
    play_file_keep: "No, keep the current game",
    play_file_bad: "This file is not a KORU game. The current game has not changed.",
    play_file_newer: "This game comes from a newer version of KORU: reload the page, then try again. The current game has not changed.",
    play_file_taken: "Game picked up from the file.",
    play_all_done: "Every quest of the prototype is complete. Well done!",
    play_creatures: "My creatures",
    play_refuge: "Refuge",
    play_bestiary: "Bestiary",
    play_seen: "Seen",
    play_friend: "Friend",
    play_owned: "with you",
    play_more: "Show more",
    play_back_to_game: "Back to the game",
    play_refuge_empty: "The refuge is empty: new friends come here when the team is full.",
    play_settings: "Accessibility settings",
    play_world: "The world of KORU in 3D",
    play_hint: "Tap the ground or push the joystick to walk, a creature to meet it, an item to pick it up.",
    play_move: "Move around",
    gallery_eyebrow: "3D preview",
    gallery_title: "The world of KORU in 3D",
    gallery_lead: "These pictures are drawn by the same Rust code as the game: the open world, its forests, its stream, its wildlife and its creatures, with their light and mist.",
    gallery_battle: "A battle in the meadow",
    gallery_stream: "Along the stream",
    gallery_world: "The world from the sky",
};

pub static ES: Texts = Texts {
    meta_title: "KORU — la aventura de criaturas que se juega con una sola mano",
    meta_description: "KORU es un juego móvil de aventura y criaturas para iOS y Android, pensado desde el primer día para personas con hemiplejía: todo se juega con una sola mano y sin cronómetro.",
    skip: "Ir al contenido",
    nav: [
        "El juego",
        "Criaturas",
        "Accesibilidad",
        "Sistemas",
        "Tecnología",
        "Hoja de ruta",
        "Preguntas",
    ],
    menu: "Menú",
    close: "Cerrar",
    home: "Inicio",
    language: "Idioma",
    calm: "Animaciones",
    calm_on: "Pausar las animaciones",
    calm_off: "Reanudar las animaciones",
    soon: "Próximamente en iOS y Android",
    coming: "Próximamente",

    hero_kicker: "Aventura · Criaturas · Accesibilidad",
    hero_tagline: "Una gran aventura que se juega con una sola mano.",
    hero_text: "Explora un mundo dibujado a mano, hazte amigo de criaturas que crecen contigo y avanza a tu ritmo. KORU está pensado desde el primer día para personas con hemiplejía.",
    hero_cta: "Descubrir el juego",
    hero_cta2: "Ver la accesibilidad",
    scroll: "Desliza",
    stats: [
        ("1", "", "mano basta para jugarlo todo"),
        ("0", "", "cronómetros impuestos"),
        ("2", "", "plataformas: iOS y Android"),
        ("3", "", "idiomas desde el lanzamiento"),
    ],
    marquee: [
        "Una sola mano",
        "Sin cronómetro",
        "Izquierda o derecha",
        "Criaturas",
        "Evolución",
        "Misiones",
        "Por turnos",
        "A tu ritmo",
    ],

    game_eyebrow: "El juego",
    game_title: "Un mundo que se despliega como un helecho joven",
    game_lead: "KORU es un RPG de aventura en 3D y 2D: exploras islas vivas, conoces criaturas y creas vínculos que las hacen evolucionar.",
    pillars: [
        (
            "Explorar",
            "Bosques, orillas e islas flotantes que recorres con un simple deslizamiento del pulgar.",
        ),
        (
            "Conocer",
            "Cada criatura tiene su carácter, sus costumbres y su momento favorito del día.",
        ),
        (
            "Vincularse",
            "Nada de capturas bruscas: te ganas la confianza de una criatura y ella elige seguirte.",
        ),
        (
            "Evolucionar",
            "Tus criaturas crecen contigo y se transforman con las aventuras que compartís.",
        ),
    ],
    koru_quote: "El koru es la espiral del helecho que se despliega: un símbolo de crecimiento y renovación. Justo lo que queremos que el juego te haga sentir.",

    story_eyebrow: "La historia",
    story_title: "Las Crónicas del Despertar",
    story_lead: "Al pie de un helecho gigante, una criatura herida no puede levantarse sola. La ayudas y partís juntos: veintiún capítulos en cinco actos, seis decisiones que cuentan y tres finales. Sin prisa, y sin respuestas malas.",
    story_people: [
        "Cuida del campamento y conoce las historias más antiguas del helecho.",
        "Su nieto, tu rival: siempre quiere llegar el primero, y luego aprende a esperar.",
        "El molinero de Brumeval, cuya rueda ya no gira.",
        "La cartógrafa, que sigue los hilos de luz bajo la tierra.",
        "El capitán de Port-Koru, que vio una luz sobre el mar.",
        "La curandera de Pierrefeu, que acoge a los animales heridos.",
        "Vive en el camino a la cumbre y guarda un viejo secreto.",
        "Ha perdido tanto que ya no quiere que nada cambie. Tiene sus razones.",
    ],

    creatures_eyebrow: "Criaturas",
    creatures_title: "Compañeros que crecen contigo",
    creatures_lead: "Diez de las 151 criaturas del juego, cada una con tres etapas de evolución: descubre las demás explorando.",
    companion_title: "Pruébalo con Koruval",
    companion_text: "Basta una sola mano: toca los botones para ganarte su confianza y hacerlo evolucionar.",
    pet: "Acariciar",
    evolve: "Evolucionar",
    bond: "Vínculo",
    stage: "Fase",
    companion_moods: ["Curioso", "Contento", "Encantado", "Inseparable"],

    access_eyebrow: "Accesibilidad",
    access_title: "Pensado con y para personas con hemiplejía",
    access_lead: "La accesibilidad no es una opción escondida en un menú: es la forma en que se construye todo el juego.",
    access: [
        (
            "Una sola mano",
            "Cada acción se hace con un solo pulgar, tanto con la mano izquierda como con la derecha.",
        ),
        (
            "Interfaz espejo",
            "Los controles pasan al lado de tu mano hábil, con un gesto, en cualquier momento.",
        ),
        (
            "Sin cronómetro",
            "Combates por turnos, ninguna acción con límite de tiempo, ninguna presión.",
        ),
        (
            "Gestos sencillos",
            "Tocar y deslizar, nada más: ni pellizcos ni gestos con varios dedos.",
        ),
        (
            "Objetivos grandes",
            "Botones amplios y espaciados, con un tamaño ajustable a tus necesidades.",
        ),
        (
            "Tu ritmo",
            "Velocidad de textos y animaciones ajustable, y pausa en cualquier lugar.",
        ),
        (
            "Respuestas multisensoriales",
            "Vibraciones, sonidos y señales visuales confirman cada acción; una voz puede leer los textos.",
        ),
        (
            "Guardado continuo",
            "El juego guarda cada paso: sesiones cortas, sin perder nada.",
        ),
        (
            "Barrido con pulsador",
            "Los botones se iluminan por turnos y la voz los nombra: un solo botón grande basta para elegirlo todo. Un pulsador conectado también sirve, y el paso a paso deja todo el tiempo necesario.",
        ),
        (
            "Basta un toque",
            "«Hasta el final» juega todo un combate, «Hasta la amistad» gana una confianza: un toque en vez de diez.",
        ),
        (
            "Pocos botones a la vez",
            "Los destinos, la tienda y lo que hay alrededor esperan detrás de un solo botón.",
        ),
        (
            "Suave, normal o difícil",
            "Tres modos de juego; el ataque más fuerte va primero, con su eficacia escrita.",
        ),
        (
            "Recordatorio de pausa",
            "Tras 20 o 40 minutos, un mensaje suave propone descansar la mano y el brazo.",
        ),
        (
            "Toques repetidos ignorados",
            "Un segundo toque demasiado rápido, por un temblor o una rigidez, no cuenta.",
        ),
        (
            "Alto contraste",
            "Negro, blanco y amarillo, bordes nítidos: cada botón se distingue de un vistazo.",
        ),
        (
            "Guiado en un toque",
            "«Viajar» lleva en un solo toque al pueblo, a la arena o al favor que espera.",
        ),
        (
            "Un toque fallido se repara",
            "Una venta, una compra, una evolución, un objeto dado o un combate dejado por error: «↩» lo deshace en un toque. «Nueva partida» pregunta antes, y la partida se guarda en un archivo.",
        ),
        (
            "Una marca en el borde",
            "Una banda viva recorre el borde izquierdo o derecho de la pantalla, el lado que más se le escapa a la mirada.",
        ),
        (
            "Un joystick estable",
            "Un temblor no mueve al personaje, y «\u{a0}8 direcciones\u{a0}» lo hace caminar recto.",
        ),
        (
            "Mantener para jugar",
            "Con «\u{a0}Duración de la pulsación\u{a0}», un botón solo juega si se mantiene un momento: un roce o un espasmo no cuenta.",
        ),
        (
            "De qué lado",
            "Un botón que lleva a una criatura o a una persona dice dónde está en la pantalla («\u{a0}delante a la izquierda\u{a0}»), y la voz también lo dice.",
        ),
        (
            "Todo se puede escuchar",
            "Con «\u{a0}Leer en voz alta\u{a0}», un botón «\u{a0}Escuchar\u{a0}» lee lo que hay que hacer, cómo va el combate, cada criatura, cada especie, cada cosa de la bolsa y cada ajuste.",
        ),
        (
            "La misión a un toque",
            "Un botón «\u{a0}📜\u{a0}» lleva adonde se hace la misión (el agua, el huerto, el fuego, la especie que buscar), el siguiente lugar del camino sigue a la vista y lo que pide un favor se compra sin abrir la tienda.",
        ),
        (
            "Los ajustes al alcance",
            "Un botón «\u{a0}Ajustes\u{a0}» encima del juego lleva a ellos de un toque, «\u{a0}Volver al juego\u{a0}» regresa al mundo, y el bestiario muestra 24 especies a la vez: nada de largos desplazamientos con una mano.",
        ),
    ],
    access_more: "Leer la declaración de accesibilidad del sitio",
    hand_left: "Mano izquierda",
    hand_right: "Mano derecha",
    hand_caption: "Los controles se colocan del lado de la mano que juega.",

    systems_eyebrow: "Sistemas de juego",
    systems_title: "Toda la lógica del juego, escrita en Rust",
    systems_lead: "Las reglas viven en un único núcleo Rust, probado y compartido por iOS y Android.",
    systems: [
        ("Combate", "Por turnos, claro, pensado para un solo pulgar."),
        ("Criaturas", "Caracteres, afinidades y comportamientos."),
        (
            "Vínculo",
            "Ganarse la confianza en lugar de capturar a la fuerza.",
        ),
        (
            "Evolución",
            "Transformaciones nacidas de vuestras aventuras.",
        ),
        ("Misiones", "Historias cortas para terminar a tu ritmo."),
        ("Inventario", "Claro, ordenado, usable con una mano."),
        ("Progresión", "Siempre avanzando, nunca bloqueado."),
        ("Guardado", "Automático, en cada paso."),
        ("Accesibilidad", "Ajustes en el corazón de las reglas."),
        ("Recompensas", "Animar, nunca castigar."),
        (
            "Arenas",
            "Tres entrenadores, luego un campeón y su insignia.",
        ),
        (
            "Monedas y comerciantes",
            "Ganar, comprar y revender de un toque.",
        ),
        (
            "Clima",
            "Chubascos y arcoíris cambian las criaturas que encuentras.",
        ),
        ("Huerto", "Plantar, caminar, recoger: sin apuntar a nada."),
    ],

    tech_eyebrow: "Tecnología",
    tech_title: "Rust en todas partes, del corazón a la imagen",
    tech_lead: "Rust decide todo lo que ocurre y también dibuja el mundo: un solo código para el navegador, el iPhone y Android.",
    layers: [
        (
            "WebGL y Godot",
            "Renderizado",
            "El mundo en 3D, los modelos, las animaciones, la cámara y la luz, dibujados por Rust: compilado a WebAssembly en el sitio, dentro de Godot 4.8 (godot-rust, sin GDScript) en el teléfono.",
        ),
        (
            "Puente nativo",
            "Capa de interoperabilidad",
            "Una interfaz nativa y estable entre las apps del teléfono y el núcleo Rust.",
        ),
        (
            "Rust",
            "Toda la lógica",
            "Combate, criaturas, vínculo, evolución, misiones, inventario, progresión, guardado, accesibilidad.",
        ),
        (
            "Swift",
            "Capa iOS",
            "La parte de iOS está escrita en Swift: la app que lleva el juego, las vibraciones, la voz y el guardado en el dispositivo.",
        ),
        (
            "Android",
            "Compilación Android",
            "El mismo juego, en Rust dentro de Godot, compilado para Android, probado y distribuido en Play Store.",
        ),
    ],
    tech_note_title: "Validado primero con un prototipo",
    tech_note: "El juego entero ya funciona en el navegador, sin conexión. Las apps de iPhone y Android llevarán este mismo código: se validarán pronto en teléfonos reales (ciclo de vida, rendimiento, guardado) antes de ir más lejos.",
    rules: [
        ("C++", "Prohibido"),
        ("C#", "Prohibido"),
        ("Rust", "Para todo el juego"),
    ],

    roadmap_eyebrow: "Hoja de ruta",
    roadmap_title: "Pequeño primero, sólido después",
    roadmap_lead: "Nada de cientos de criaturas de golpe: un prototipo jugable mínimo y luego crecemos.",
    now: "En curso",
    next: "Después",
    later: "Más adelante",
    phases: [
        (
            "Prototipo técnico",
            "El núcleo Rust en una app de iOS y Android: ciclo de vida, rendimiento, depuración.",
        ),
        (
            "Prototipo jugable mínimo",
            "Una zona, tres criaturas, un combate, un vínculo, un guardado.",
        ),
        (
            "Pruebas de accesibilidad",
            "Sesiones de juego con personas con hemiplejía para ajustar cada gesto.",
        ),
        (
            "El mundo crece",
            "Nuevas islas, nuevas criaturas, misiones y evoluciones.",
        ),
        ("Lanzamiento", "Salida en App Store y Google Play Store."),
    ],

    faq_eyebrow: "Preguntas",
    faq_title: "Preguntas frecuentes",
    faq: [
        (
            "¿Cuándo sale KORU?",
            "KORU está en desarrollo. Primero va el prototipo; la fecha de salida se anunciará aquí.",
        ),
        (
            "¿En qué dispositivos?",
            "En iPhone y iPad (iOS) y en teléfonos y tabletas Android.",
        ),
        (
            "¿Hacen falta las dos manos para jugar?",
            "No. Todo el juego se juega con una sola mano, izquierda o derecha, y la interfaz se adapta a tu lado.",
        ),
        (
            "¿Hay acciones con tiempo límite?",
            "Ninguna. Los combates son por turnos y puedes pausar el juego en cualquier momento.",
        ),
        (
            "¿Será gratis?",
            "El modelo de negocio aún no está decidido. Se anunciará con claridad antes del lanzamiento.",
        ),
        (
            "¿En qué idiomas?",
            "En francés, inglés y español desde el lanzamiento.",
        ),
        (
            "¿Cómo seguir el proyecto?",
            "Instala este sitio en tu pantalla de inicio: funciona sin conexión y muestra las novedades cada vez que lo abres.",
        ),
    ],

    install_title: "Lleva KORU en tu bolsillo",
    install_text: "Este sitio se instala como una aplicación y sigue disponible sin conexión.",
    install_ios: "En iPhone: botón Compartir y luego «Añadir a pantalla de inicio».",
    install_android: "En Android: menú ⋮ y luego «Instalar aplicación».",

    cta_title: "La aventura empieza pronto",
    cta_text: "KORU llega a iOS y Android. Una mano, tu ritmo, tus criaturas.",
    cta_follow: "Seguir el proyecto",

    footer_tagline: "La aventura de criaturas que se juega con una sola mano.",
    footer_about: "KORU es un juego móvil de aventura y criaturas en 3D y 2D, diseñado para que las personas con hemiplejía puedan jugarlo por completo.",
    footer_cols: [
        "El juego",
        "Recursos",
        "Del mismo autor",
        "Información legal",
        "Idiomas",
    ],
    footer_source: "Código fuente",
    footer_issues: "Informar de un problema",
    footer_news: "Novedades",
    footer_sitemap: "Mapa del sitio",
    licence: "Licencia",
    footer_install: "Instalar la aplicación",
    footer_install_steps: [
        (
            "iPhone y iPad",
            "En Safari: Compartir y luego «Añadir a pantalla de inicio».",
        ),
        (
            "Android",
            "En Chrome: menú ⋮ y luego «Instalar aplicación».",
        ),
        (
            "Ordenador",
            "En Chrome o Edge: el icono de instalación, en la barra de direcciones.",
        ),
    ],
    footer_built: "Sitio escrito en Rust con Paquets",
    footer_stack: "Juego: Rust y Godot · iOS: Swift",
    footer_offline: "Disponible sin conexión",
    footer_status: "Proyecto en desarrollo",
    footer_made: "Hecho con cariño, para todas las manos.",
    footer_platforms: "Plataformas",
    footer_values: [
        "Sin rastreadores",
        "Sin cookies",
        "Movimiento reducido respetado",
        "Móvil primero",
    ],
    footer_copyright: "© 2026 Maxime Nathan Lestage. Todos los derechos reservados.",
    footer_independent: "KORU es un proyecto independiente, sin relación con Godot, App Store ni Google Play. Los nombres y marcas citados pertenecen a sus propietarios.",
    footer_signature: "Diseñado y desarrollado por Maxime Nathan Lestage",
    totop: "Volver arriba",

    accessibility: LongPage {
        title: "Declaración de accesibilidad",
        description: "Cómo se hace accesible el sitio de KORU y cómo informar de un problema.",
        intro: "El juego KORU está pensado para personas con hemiplejía. Su sitio sigue la misma exigencia: debe poder leerse y usarse con una sola mano, con teclado, con lector de pantalla y sin animaciones.",
        sections: &[
            (
                "Nuestro objetivo",
                "El sitio aspira al nivel AA de las pautas WCAG 2.2: contraste alto, texto ampliable, una estructura clara de títulos y regiones, enlaces y botones explícitos.",
            ),
            (
                "Una sola mano",
                "En el móvil, la navegación principal está abajo, al alcance del pulgar. Todos los objetivos táctiles miden al menos 48 píxeles y nada requiere gestos con varios dedos.",
            ),
            (
                "Animaciones",
                "El sitio está muy animado, pero respeta el ajuste «reducir movimiento» de tu dispositivo. Un botón Animaciones permite además pausarlo todo, y tu elección se recuerda.",
            ),
            (
                "Teclado y lectores de pantalla",
                "Un enlace de salto lleva directamente al contenido, el foco siempre es visible, las ilustraciones decorativas se ocultan a los lectores de pantalla y cada página indica su idioma.",
            ),
            (
                "El prototipo jugable",
                "El juego tiene sus propios ajustes de accesibilidad, ordenados en cuatro secciones con título: mano que juega, barrido con pulsador (automático o paso a paso, en pantalla o con un pulsador conectado que teclea Espacio o Intro, y sus ajustes siempre a mano), botones ampliados hasta el 200\u{a0}%, toques repetidos ignorados, botones que se mantienen un momento, joystick estable o de 8 direcciones para una mano que tiembla, lectura en voz alta, aviso de pausa, alto contraste y una marca viva en el borde olvidado de la pantalla. Una venta, una compra o un combate dejado por error se deshace en un toque, y la partida se guarda sola. Un botón «\u{a0}Ajustes\u{a0}» encima del juego lleva a estos ajustes de un toque, y cada uno puede leerse en voz alta.",
            ),
            (
                "Informar de un problema",
                "Si alguna parte del sitio te causa dificultades, abre una incidencia en el repositorio GitHub del proyecto: lo corregiremos lo antes posible.",
            ),
        ],
    },
    privacy: LongPage {
        title: "Privacidad",
        description: "El sitio de KORU no recoge ningún dato personal: sin cookies, sin rastreadores, sin analítica.",
        intro: "Este sitio no necesita saber nada de ti. No recoge ningún dato personal y no contiene ninguna herramienta de seguimiento.",
        sections: &[
            (
                "Sin cookies ni rastreadores",
                "Sin cookies publicitarias, sin analítica, sin botones sociales que te sigan, sin fuentes ni scripts cargados desde otro sitio.",
            ),
            (
                "Lo que se queda en tu dispositivo",
                "El sitio guarda localmente tu elección sobre las animaciones, el prototipo jugable conserva allí tu partida y tus ajustes, y el service worker guarda una copia de las páginas para funcionar sin conexión. Nada de esto se envía.",
            ),
            (
                "Alojamiento",
                "Las páginas las sirve GitHub Pages. Como cualquier servidor web, puede conservar brevemente registros técnicos (dirección IP, página solicitada) por la seguridad del servicio.",
            ),
            (
                "El juego",
                "El juego KORU tendrá su propia política de privacidad, publicada antes del lanzamiento en las tiendas.",
            ),
            (
                "Contacto",
                "Para cualquier pregunta sobre privacidad, abre una incidencia en el repositorio GitHub del proyecto.",
            ),
        ],
    },
    legal: LongPage {
        title: "Aviso legal",
        description: "Editor, alojamiento y propiedad intelectual del sitio de KORU.",
        intro: "Información sobre la edición y el alojamiento del sitio de presentación de KORU.",
        sections: &[
            (
                "Editor",
                "El sitio y el juego KORU son creados por Maxime Nathan Lestage.",
            ),
            (
                "Alojamiento",
                "GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Estados Unidos.",
            ),
            (
                "Propiedad intelectual",
                "El nombre KORU, sus criaturas, ilustraciones y textos están protegidos. Queda prohibida cualquier reproducción sin autorización por escrito.",
            ),
            (
                "Licencia",
                "Todos los derechos reservados. El código fuente se puede leer en GitHub, pero no se puede copiar ni reutilizar sin la autorización escrita del autor.",
            ),
            (
                "Contacto",
                "Escribe un mensaje en la página del proyecto: https://github.com/maxlestage/KORU/issues",
            ),
            (
                "Tecnología",
                "El sitio está escrito íntegramente en Rust con el framework Paquets. No carga ningún recurso externo.",
            ),
            (
                "Proyecto en desarrollo",
                "La información mostrada describe un juego en creación: funciones, imágenes y calendario pueden cambiar.",
            ),
        ],
    },

    nf_title: "Esta página se perdió en el bosque",
    nf_text: "Koruval buscó por todas partes, pero esta dirección no existe.",
    nf_back: "Volver al inicio",
    off_title: "El bosque está sin conexión",
    off_text: "No tienes red y esta página no está guardada en tu dispositivo. El inicio y las páginas ya vistas funcionan sin conexión.",
    off_retry: "Reintentar",
    off_home: "Ir al inicio",
    choose_language: "Elige tu idioma",
    play_nav: "Jugar",
    play_cta: "Jugar al prototipo",
    play_title: "Prototipo jugable",
    play_description: "Juega al prototipo de KORU en tu navegador, con una sola mano: explora, calma, hazte amigo de criaturas y hazlas evolucionar.",
    play_intro: "El verdadero núcleo del juego, escrito en Rust, funciona aquí en tu navegador: el mismo código que las futuras versiones de iOS y Android. Todo se juega con una mano, sin cronómetro, y la partida se guarda sola.",
    play_note: "Prototipo en desarrollo: los gráficos en 3D y 2D aún se están afinando.",
    play_level: "nv.",
    play_energy: "Energía",
    play_trust: "Confianza",
    play_team: "Equipo",
    play_bag: "Bolsa",
    play_empty_bag: "vacía",
    play_story: "Relato",
    play_hand: "Mano que juega",
    play_gentle: "Modo suave",
    play_new: "Nueva partida",
    play_confirm: "Sí, borrar y empezar de nuevo",
    play_new_warn: "La partida actual se borrará:",
    play_new_tip: "Para recuperarla más tarde, guárdala antes en un archivo, justo arriba.",
    play_new_game: "Una nueva aventura empieza en el campamento.",
    play_welcome_back: "¡Bienvenido de nuevo! Tu partida se ha recuperado.",
    play_file_title: "Tu partida en un archivo",
    play_file_help: "Para retomarla en otro teléfono u ordenador, o después de borrar el navegador. No se envía nada por Internet.",
    play_file_save: "Guardar la partida en un archivo",
    play_file_open: "Retomar una partida desde un archivo",
    play_file_found: "Partida encontrada en el archivo:",
    play_file_take: "Jugar esta partida (reemplaza la actual)",
    play_file_keep: "No, conservar la partida actual",
    play_file_bad: "Este archivo no es una partida de KORU. La partida actual no ha cambiado.",
    play_file_newer: "Esta partida viene de una versión más reciente de KORU: recarga la página y vuelve a intentarlo. La partida actual no ha cambiado.",
    play_file_taken: "Partida retomada desde el archivo.",
    play_all_done: "Todas las misiones del prototipo están cumplidas. ¡Bravo!",
    play_creatures: "Mis criaturas",
    play_refuge: "Refugio",
    play_bestiary: "Bestiario",
    play_seen: "Vista",
    play_friend: "Amiga",
    play_owned: "contigo",
    play_more: "Ver más",
    play_back_to_game: "Volver al juego",
    play_refuge_empty: "El refugio está vacío: tus nuevos amigos vendrán cuando el equipo esté completo.",
    play_settings: "Ajustes de accesibilidad",
    play_world: "El mundo de KORU en 3D",
    play_hint: "Toca el suelo o empuja el joystick para caminar, una criatura para encontrarla, un objeto para recogerlo.",
    play_move: "Moverse",
    gallery_eyebrow: "Vista 3D",
    gallery_title: "El mundo de KORU en 3D",
    gallery_lead: "Estas imágenes las dibuja el mismo código Rust que el juego: el mundo abierto, sus bosques, su arroyo, su fauna y sus criaturas, con su luz y su bruma.",
    gallery_battle: "Un combate en la pradera",
    gallery_stream: "A lo largo del arroyo",
    gallery_world: "El mundo visto desde el cielo",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_preferred_language() {
        assert_eq!(pick_lang("es-ES,es;q=0.9,en;q=0.8"), Lang::Es);
        assert_eq!(pick_lang("en-US,en;q=0.9"), Lang::En);
        assert_eq!(pick_lang("de-DE,en;q=0.5,fr;q=0.8"), Lang::Fr);
        assert_eq!(pick_lang(""), Lang::Fr);
        assert_eq!(pick_lang("ja"), Lang::Fr);
    }

    /// French punctuation that takes a space before it (or « after) takes one that does
    /// not break: no colon or question mark alone at the start of a line on a phone.
    #[test]
    fn french_punctuation_holds() {
        let needles: Vec<String> = [':', '!', '?', ';', '»']
            .iter()
            .map(|c| format!(" {c}"))
            .chain(std::iter::once(format!("«{}", ' ')))
            .collect();
        let code = include_str!("i18n.rs")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default();
        for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for (i, part) in line.split('"').enumerate() {
                let bad = i % 2 == 1 && needles.iter().any(|n| part.contains(n.as_str()));
                assert!(!bad, "{line}");
            }
        }
    }

    #[test]
    fn every_text_is_filled_and_translated() {
        let all = |t: &Texts| {
            let mut v: Vec<&str> = vec![
                t.meta_title,
                t.meta_description,
                t.hero_tagline,
                t.hero_text,
                t.game_title,
                t.creatures_title,
                t.access_title,
                t.systems_title,
                t.tech_title,
                t.roadmap_title,
                t.faq_title,
                t.footer_about,
                t.accessibility.intro,
                t.privacy.intro,
                t.legal.intro,
            ];
            v.extend(t.access.iter().map(|a| a.1));
            v.extend(t.faq.iter().map(|a| a.1));
            v
        };
        for lang in Lang::ALL {
            for text in all(lang.texts()) {
                assert!(!text.trim().is_empty(), "{lang:?}: empty text");
            }
        }
        for (fr, en) in all(&FR).iter().zip(all(&EN)) {
            assert_ne!(*fr, en, "not translated: {fr}");
        }
        for (fr, es) in all(&FR).iter().zip(all(&ES)) {
            assert_ne!(*fr, es, "not translated: {fr}");
        }
    }
}
