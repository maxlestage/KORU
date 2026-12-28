//! What makes each species unlike any other: its head and its two signs, chosen one by one
//! in the register after its story. The first sign is there when it hatches and grows with
//! it, whatever body it takes; the second comes at its first evolution.

/// Writes an enum whose variants have a name in the register.
macro_rules! named {
    ($(#[$doc:meta])* $name:ident: $($variant:ident $code:literal,)*) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)*
        }

        impl $name {
            pub const ALL: &[$name] = &[$($name::$variant,)*];

            /// Its name in the register.
            pub fn code(self) -> &'static str {
                match self {
                    $($name::$variant => $code,)*
                }
            }

            pub fn read(code: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|v| v.code() == code)
            }
        }
    };
}

named! {
    /// The face of a creature: a small round muzzle, a bear cub's; a long pointed muzzle; a flat face, whiskers; round cheeks, two front teeth; a flat bill; a little trunk; a great square muzzle; two discs around the eyes, a tiny beak; a hooked beak; feathery gills, a wide smile; a long thin tube; a round snout; a cap of wool; a long face, a blaze down it; the eyes far out, on each side; a big moustache, two small tusks; a pointed beard; bulging eyes, no nose, a wide grin.
    Head:
    Bear "Museau",
    Fox "Renard",
    Cat "Chat",
    Rodent "Rongeur",
    Duck "Canard",
    Trunk "Trompe",
    Hippo "Hippo",
    Owl "Chouette",
    Hook "Bec",
    Gills "Axolotl",
    Anteater "Tamanoir",
    Pig "Groin",
    Wool "Laine",
    Horse "Cheval",
    Hammer "Marteau",
    Walrus "Moustachu",
    Goat "Barbe",
    Gecko "Gecko",
}

named! {
    /// Where a sign is worn.
    Spot:
    Top "tete",
    Brow "front",
    Behind "halo",
    Above "dessus",
    Neck "cou",
    Back "dos",
    Tail "queue",
    Sides "flancs",
    Around "orbite",
}

named! {
    /// What a sign is.
    Kind:
    Toadstools "Champignon",
    Flower "Fleur",
    Tulip "Tulipe",
    Sunflower "Tournesol",
    Clover "Trefle",
    Leaf "Feuille",
    Palm "Palme",
    Acorn "Gland",
    Fir "Pin",
    Lily "Nenuphar",
    Berries "Baies",
    Wheat "Epis",
    Tree "Arbre",
    Fern "Crosse",
    Vines "Lianes",
    Rose "Ronce",
    Antlers "Bois",
    RamHorns "Belier",
    Scallop "Coquille",
    Shell "Spirale",
    Coral "Corail",
    Peacock "Roue",
    Comb "Crete",
    Sail "Nageoire",
    Plume "Panache",
    Paddle "Pagaie",
    Magnet "Aimant",
    Gear "Engrenage",
    Bell "Cloche",
    Lantern "Lanterne",
    Candle "Bougie",
    Hourglass "Sablier",
    Key "Cle",
    Drum "Tambour",
    Harp "Harpe",
    Chest "Coffre",
    Helmet "Casque",
    Hat "Chapeau",
    Crown "Couronne",
    Scarf "Echarpe",
    Bow "Noeud",
    Mask "Masque",
    Book "Livre",
    Compass "Boussole",
    Umbrella "Parapluie",
    Propeller "Helice",
    Mast "Voile",
    Mirror "Miroir",
    Anchor "Ancre",
    Kite "CerfVolant",
    Pinwheel "Moulin",
    Tower "Tour",
    Arch "Arche",
    Moon "Lune",
    Sun "Soleil",
    Star "Etoile",
    Ring "Anneau",
    Cloud "Nuage",
    Bolt "Eclair",
    Snowflake "Flocon",
    Drop "Goutte",
    Flame "Flamme",
    Volcano "Volcan",
    Crystals "Cristaux",
    Columns "Colonnes",
    Stalagmites "Stalagmites",
    Geode "Geode",
    Bubbles "Bulles",
    Wave "Vague",
    Whirl "Tourbillon",
    Rainbow "Arcenciel",
    Comet "Comete",
    Prism "Prisme",
    Note "Note",
    Heart "Coeur",
    Egg "Oeuf",
    Pearl "Perle",
    Icicles "Glacons",
    Isle "Ile",
    Orbs "Orbes",
    Cube "Cube",
    Boulder "Rocher",
    Mountain "Montagne",
}

/// A sign: what it is, and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sign {
    pub kind: Kind,
    pub spot: Spot,
}

impl Sign {
    /// Reads `Lune@tete`.
    pub fn read(s: &str) -> Option<Sign> {
        let (kind, spot) = s.split_once('@')?;
        Some(Sign {
            kind: Kind::read(kind)?,
            spot: Spot::read(spot)?,
        })
    }

    /// « un croissant de lune sur la tête », in French, English and Spanish.
    pub fn words(self) -> [String; 3] {
        let (kind, spot) = (self.kind.noun(), self.spot.place());
        [0, 1, 2].map(|l| format!("{} {}", kind[l], spot[l]))
    }
}

impl Spot {
    fn place(self) -> [&'static str; 3] {
        match self {
            Spot::Top => ["sur la tête", "on its head", "en la cabeza"],
            Spot::Brow => ["sur le front", "on its brow", "en la frente"],
            Spot::Behind => ["derrière la tête", "behind its head", "detrás de la cabeza"],
            Spot::Above => ["au-dessus de la tête", "above its head", "sobre la cabeza"],
            Spot::Neck => ["au cou", "at its neck", "al cuello"],
            Spot::Back => ["sur le dos", "on its back", "en el lomo"],
            Spot::Tail => ["à la queue", "at its tail", "en la cola"],
            Spot::Sides => ["sur les flancs", "on its flanks", "en los flancos"],
            Spot::Around => [
                "en orbite autour de lui",
                "in orbit around it",
                "en órbita a su alrededor",
            ],
        }
    }
}

impl Kind {
    fn noun(self) -> [&'static str; 3] {
        match self {
            Kind::Toadstools => ["des champignons", "mushrooms", "setas"],
            Kind::Flower => ["une grande fleur", "a big flower", "una gran flor"],
            Kind::Tulip => ["une tulipe", "a tulip", "un tulipán"],
            Kind::Sunflower => ["un tournesol", "a sunflower", "un girasol"],
            Kind::Clover => [
                "un trèfle à quatre feuilles",
                "a four-leaf clover",
                "un trébol de cuatro hojas",
            ],
            Kind::Leaf => ["une grande feuille", "a big leaf", "una gran hoja"],
            Kind::Palm => ["des palmes", "palm leaves", "hojas de palmera"],
            Kind::Acorn => [
                "un chapeau de gland",
                "an acorn cap",
                "un sombrero de bellota",
            ],
            Kind::Fir => ["un petit sapin", "a little fir tree", "un pequeño abeto"],
            Kind::Lily => ["un nénuphar", "a water lily", "un nenúfar"],
            Kind::Berries => ["des baies rouges", "red berries", "bayas rojas"],
            Kind::Wheat => ["des épis dorés", "golden ears of wheat", "espigas doradas"],
            Kind::Tree => ["un arbre", "a tree", "un árbol"],
            Kind::Fern => [
                "une crosse de fougère",
                "an unrolling fern",
                "un helecho enroscado",
            ],
            Kind::Vines => ["des lianes", "vines", "lianas"],
            Kind::Rose => [
                "une rose des ronces",
                "a bramble rose",
                "una rosa silvestre",
            ],
            Kind::Antlers => [
                "des bois de cerf",
                "a stag's antlers",
                "una cornamenta de ciervo",
            ],
            Kind::RamHorns => ["des cornes de bélier", "ram's horns", "cuernos de carnero"],
            Kind::Scallop => [
                "une coquille Saint-Jacques",
                "a scallop shell",
                "una concha de vieira",
            ],
            Kind::Shell => [
                "une coquille en spirale",
                "a spiral shell",
                "una concha en espiral",
            ],
            Kind::Coral => ["du corail", "coral", "coral"],
            Kind::Peacock => [
                "une roue de paon",
                "a peacock's fan",
                "un abanico de pavo real",
            ],
            Kind::Comb => ["une crête", "a comb", "una cresta"],
            Kind::Sail => ["une grande nageoire", "a great fin", "una gran aleta"],
            Kind::Plume => [
                "un panache d'écureuil",
                "a squirrel's bushy tail",
                "una cola tupida de ardilla",
            ],
            Kind::Paddle => [
                "une queue de castor",
                "a beaver's tail",
                "una cola de castor",
            ],
            Kind::Magnet => ["un aimant", "a magnet", "un imán"],
            Kind::Gear => ["un engrenage", "a cogwheel", "un engranaje"],
            Kind::Bell => ["une cloche", "a bell", "una campana"],
            Kind::Lantern => ["une lanterne", "a lantern", "un farol"],
            Kind::Candle => ["une bougie", "a candle", "una vela"],
            Kind::Hourglass => ["un sablier", "an hourglass", "un reloj de arena"],
            Kind::Key => ["une clé", "a key", "una llave"],
            Kind::Drum => ["un tambour", "a drum", "un tambor"],
            Kind::Harp => ["une harpe", "a harp", "un arpa"],
            Kind::Chest => [
                "un coffre au trésor",
                "a treasure chest",
                "un cofre del tesoro",
            ],
            Kind::Helmet => [
                "un casque de scaphandrier",
                "a diver's helmet",
                "un casco de buzo",
            ],
            Kind::Hat => [
                "un chapeau pointu",
                "a pointed hat",
                "un sombrero puntiagudo",
            ],
            Kind::Crown => ["une couronne", "a crown", "una corona"],
            Kind::Scarf => ["une écharpe", "a scarf", "una bufanda"],
            Kind::Bow => ["un nœud de ruban", "a ribbon bow", "un lazo"],
            Kind::Mask => ["un masque sculpté", "a carved mask", "una máscara tallada"],
            Kind::Book => ["un livre ouvert", "an open book", "un libro abierto"],
            Kind::Compass => ["une boussole", "a compass", "una brújula"],
            Kind::Umbrella => ["un parapluie", "an umbrella", "un paraguas"],
            Kind::Propeller => ["une hélice", "a propeller", "una hélice"],
            Kind::Mast => ["une voile de bateau", "a boat's sail", "una vela de barco"],
            Kind::Mirror => ["un miroir", "a mirror", "un espejo"],
            Kind::Anchor => ["une ancre", "an anchor", "un ancla"],
            Kind::Kite => ["un cerf-volant", "a kite", "una cometa"],
            Kind::Pinwheel => ["un moulin à vent", "a pinwheel", "un molinillo"],
            Kind::Tower => ["une tour", "a tower", "una torre"],
            Kind::Arch => ["une arche de pierre", "a stone arch", "un arco de piedra"],
            Kind::Moon => ["un croissant de lune", "a crescent moon", "una media luna"],
            Kind::Sun => ["un soleil", "a sun", "un sol"],
            Kind::Star => ["une étoile", "a star", "una estrella"],
            Kind::Ring => [
                "un anneau de planète",
                "a planet's ring",
                "un anillo de planeta",
            ],
            Kind::Cloud => ["un nuage", "a cloud", "una nube"],
            Kind::Bolt => ["un éclair", "a lightning bolt", "un rayo"],
            Kind::Snowflake => ["un flocon de neige", "a snowflake", "un copo de nieve"],
            Kind::Drop => ["une goutte d'eau", "a drop of water", "una gota de agua"],
            Kind::Flame => ["une flamme", "a flame", "una llama"],
            Kind::Volcano => ["un petit volcan", "a little volcano", "un pequeño volcán"],
            Kind::Crystals => ["des cristaux", "crystals", "cristales"],
            Kind::Columns => [
                "des colonnes de basalte",
                "basalt columns",
                "columnas de basalto",
            ],
            Kind::Stalagmites => ["des stalagmites", "stalagmites", "estalagmitas"],
            Kind::Geode => ["une géode", "a geode", "una geoda"],
            Kind::Bubbles => ["des bulles", "bubbles", "burbujas"],
            Kind::Wave => ["une vague", "a wave", "una ola"],
            Kind::Whirl => ["un tourbillon", "a whirlwind", "un remolino"],
            Kind::Rainbow => ["un arc-en-ciel", "a rainbow", "un arcoíris"],
            Kind::Comet => ["une comète", "a comet", "un cometa"],
            Kind::Prism => ["un prisme", "a prism", "un prisma"],
            Kind::Note => ["une note de musique", "a music note", "una nota musical"],
            Kind::Heart => ["un cœur", "a heart", "un corazón"],
            Kind::Egg => ["une coquille d'œuf", "an eggshell", "un cascarón de huevo"],
            Kind::Pearl => ["une perle", "a pearl", "una perla"],
            Kind::Icicles => ["des glaçons", "icicles", "carámbanos"],
            Kind::Isle => ["une île", "an island", "una isla"],
            Kind::Orbs => [
                "des sphères de lumière",
                "globes of light",
                "esferas de luz",
            ],
            Kind::Cube => ["un cube", "a cube", "un cubo"],
            Kind::Boulder => ["un rocher", "a boulder", "una roca"],
            Kind::Mountain => ["une montagne", "a mountain", "una montaña"],
        }
    }
}
