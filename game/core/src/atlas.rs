//! The words of the ten great lands (see [`crate::lands`]): their names and those of their
//! sub-zones, what their wardens say, what the traces tell, how their guardians rise and
//! calm down. In French, English and Spanish.

use crate::lands::{Land, Site, Step};
use crate::text::Lang;
use crate::world::Biome;

type T3 = [&'static str; 3];

fn pick(lang: Lang, t: T3) -> &'static str {
    t[lang as usize]
}

/// Everything told about a land.
struct Page {
    name: T3,
    story: T3,
    warden: &'static str,
    /// Its warden: what is wrong and where to look, then thanks, then when all is well.
    ask: T3,
    thanks: T3,
    after: T3,
    /// Its guardian rises, then is calm.
    rises: T3,
    calmed: T3,
    /// The two traces: their names, and what they tell.
    traces: [(T3, T3); 2],
}

const PAGES: [Page; 10] = [
    // Origins
    Page {
        name: [
            "Le Val des Origines",
            "The Vale of Origins",
            "El Valle de los Orígenes",
        ],
        story: [
            "Des prairies, des rivières et de vieilles bornes sous la mousse.",
            "Meadows, rivers and old markers under the moss.",
            "Praderas, ríos y viejos mojones bajo el musgo.",
        ],
        warden: "Ilan",
        ask: [
            "Les troupeaux ne passent plus, et les baies manquent là où elles poussaient. Deux traces m'intriguent\u{a0}: la vieille borne, à l'ouest, et la ferme vide, au sud. Va voir, tes yeux valent mieux que les miens.",
            "The herds no longer come by, and berries are missing where they used to grow. Two traces puzzle me: the old marker, to the west, and the empty farm, to the south. Go and see, your eyes are better than mine.",
            "Los rebaños ya no pasan, y faltan bayas donde antes crecían. Dos huellas me intrigan: el viejo mojón, al oeste, y la granja vacía, al sur. Ve a ver, tus ojos valen más que los míos.",
        ],
        thanks: [
            "Alors c'était Auralion… Le gardien des plaines ne nous chassait pas, il avait mal. Les troupeaux reviennent déjà. Garde ceci, et merci.",
            "So it was Auralion… The guardian of the plains was not driving us away, it was hurting. The herds are already coming back. Keep this, and thank you.",
            "Así que era Auralion… El guardián de las llanuras no nos echaba, sufría. Los rebaños ya vuelven. Guarda esto, y gracias.",
        ],
        after: [
            "Le matin, les troupeaux repassent devant ma porte. Je les compte, et je pense à toi.",
            "In the morning the herds walk past my door again. I count them, and I think of you.",
            "Por la mañana los rebaños vuelven a pasar ante mi puerta. Los cuento, y pienso en ti.",
        ],
        rises: [
            "Une crinière de lumière se dresse dans l'herbe. Auralion gronde\u{a0}: il ne reconnaît plus personne.",
            "A mane of light rises from the grass. Auralion growls: it no longer knows anyone.",
            "Una melena de luz se alza en la hierba. Auralion gruñe: ya no reconoce a nadie.",
        ],
        calmed: [
            "Auralion se couche dans l'herbe, apaisé. Au loin, un troupeau reprend la route.",
            "Auralion lies down in the grass, at peace. Far away, a herd takes to the road again.",
            "Auralion se tumba en la hierba, en paz. A lo lejos, un rebaño retoma el camino.",
        ],
        traces: [
            (
                ["La vieille borne", "The old marker", "El viejo mojón"],
                [
                    "La pierre est fendue. Quand le vent tombe, elle bourdonne, et l'herbe se couche tout autour. Un pelage doré y est resté accroché.",
                    "The stone is split. When the wind drops it hums, and the grass lies flat all around. Golden fur is caught on it.",
                    "La piedra está partida. Cuando cae el viento, zumba, y la hierba se tumba alrededor. Hay pelo dorado enganchado.",
                ],
            ),
            (
                ["La ferme vide", "The empty farm", "La granja vacía"],
                [
                    "Personne n'a rien cassé\u{a0}: les bêtes sont parties toutes seules, d'un coup. De grandes empreintes brillent encore dans la boue. Ce gardien craint sûrement le feu et la glace.",
                    "Nobody broke anything: the animals left on their own, all at once. Great footprints still glow in the mud. This guardian surely fears fire and ice.",
                    "Nadie rompió nada: los animales se fueron solos, de golpe. Grandes huellas brillan aún en el barro. Este guardián teme seguramente el fuego y el hielo.",
                ],
            ),
        ],
    },
    // Mists
    Page {
        name: ["Les Hautes Brumes", "The High Mists", "Las Altas Brumas"],
        story: [
            "Des crêtes, des pins et une brume où l'on entend avant de voir.",
            "Ridges, pines, and a mist where you hear before you see.",
            "Crestas, pinos y una bruma donde se oye antes de ver.",
        ],
        warden: "Maëlan",
        ask: [
            "Le vent tourne en rond, et les oiseaux se perdent. Du temps des mines, on lisait la brume depuis deux endroits\u{a0}: l'observatoire, à l'ouest, et le pont naturel, à l'est. Peux-tu y monter\u{a0}?",
            "The wind goes round in circles, and the birds get lost. In the days of the mines, we read the mist from two places: the observatory, to the west, and the natural bridge, to the east. Can you climb there?",
            "El viento da vueltas, y los pájaros se pierden. En tiempos de las minas, leíamos la bruma desde dos sitios: el observatorio, al oeste, y el puente natural, al este. ¿Puedes subir?",
        ],
        thanks: [
            "Écoute… Le vent va droit. Je ne l'avais plus entendu ainsi depuis l'enfance. Altérian te doit son ciel, et nous nos chemins.",
            "Listen… The wind blows straight. I had not heard it so since I was a child. Altérian owes you its sky, and we our paths.",
            "Escucha… El viento va recto. No lo oía así desde la infancia. Altérian te debe su cielo, y nosotros los caminos.",
        ],
        after: [
            "Trois vols d'oiseaux ce matin, et pas un seul égaré.",
            "Three flights of birds this morning, and not one astray.",
            "Tres bandadas esta mañana, y ni una perdida.",
        ],
        rises: [
            "La brume s'enroule, puis s'ouvre d'un coup d'aile. Altérian plonge, porté par un vent qu'il ne maîtrise plus.",
            "The mist coils, then a wingbeat tears it open. Altérian dives, carried by a wind it no longer masters.",
            "La bruma se enrosca y un aletazo la abre. Altérian se lanza, llevado por un viento que ya no domina.",
        ],
        calmed: [
            "Altérian se pose. Le vent retombe, et pour la première fois on voit d'une crête à l'autre.",
            "Altérian lands. The wind drops, and for the first time you can see from one ridge to the next.",
            "Altérian se posa. El viento cae, y por primera vez se ve de una cresta a otra.",
        ],
        traces: [
            (
                ["L'observatoire", "The observatory", "El observatorio"],
                [
                    "Le cahier du veilleur s'arrête au milieu d'une phrase\u{a0}: «\u{a0}Le vent vient d'en haut, et il a des plumes.\u{a0}»",
                    "The watcher's notebook stops in the middle of a sentence: “The wind comes from above, and it has feathers.”",
                    "El cuaderno del vigía se corta a media frase: «El viento viene de arriba, y tiene plumas».",
                ],
            ),
            (
                ["Le pont naturel", "The natural bridge", "El puente natural"],
                [
                    "Des centaines d'oiseaux attendent sous l'arche. Quand ils s'envolent, le vent les ramène. Une plume immense est figée dans le givre\u{a0}: celui qui l'a perdue craint le froid.",
                    "Hundreds of birds are waiting under the arch. When they fly off, the wind brings them back. A huge feather is frozen in the frost: whoever lost it fears the cold.",
                    "Cientos de pájaros esperan bajo el arco. Cuando vuelan, el viento los devuelve. Una pluma inmensa está presa en la escarcha: quien la perdió teme el frío.",
                ],
            ),
        ],
    },
    // Nereids
    Page {
        name: ["Les Néréides", "The Nereids", "Las Nereidas"],
        story: [
            "Des îles, des récifs et une mer qui s'éclaire la nuit.",
            "Islands, reefs, and a sea that lights up at night.",
            "Islas, arrecifes y un mar que se ilumina de noche.",
        ],
        warden: "Naïa",
        ask: [
            "Les filets remontent vides, et les courants mentent. Le capitaine n'en dort plus. Regarde l'épave, au sud, et le sanctuaire des marées, au nord. La mer y laisse ce qu'elle ne sait pas dire.",
            "The nets come up empty, and the currents lie. The captain cannot sleep. Look at the wreck, to the south, and the shrine of the tides, to the north. The sea leaves there what it cannot say.",
            "Las redes suben vacías, y las corrientes mienten. El capitán ya no duerme. Mira el pecio, al sur, y el santuario de las mareas, al norte. El mar deja allí lo que no sabe decir.",
        ],
        thanks: [
            "Les bancs sont revenus dans la baie\u{a0}! Thalassor nage au large, tranquille. Le port te salue, et moi la première personne à le dire.",
            "The shoals are back in the bay! Thalassor swims offshore, at peace. The harbour salutes you, and I say it first.",
            "¡Los bancos han vuelto a la bahía! Thalassor nada mar adentro, tranquilo. El puerto te saluda, y yo antes que nadie.",
        ],
        after: [
            "La marée est à l'heure. Ici, c'est la plus belle des nouvelles.",
            "The tide is on time. Here, there is no finer news.",
            "La marea llega a su hora. Aquí no hay mejor noticia.",
        ],
        rises: [
            "L'eau se creuse, puis se dresse. Thalassor surgit au milieu des courants emmêlés.",
            "The water hollows, then rears up. Thalassor rises amid the tangled currents.",
            "El agua se hunde y luego se alza. Thalassor surge entre las corrientes enredadas.",
        ],
        calmed: [
            "Les courants se dénouent un à un. Thalassor plonge, et la mer redevient claire.",
            "The currents untangle one by one. Thalassor dives, and the sea turns clear again.",
            "Las corrientes se desatan una a una. Thalassor se sumerge, y el mar vuelve a ser claro.",
        ],
        traces: [
            (
                ["L'épave", "The wreck", "El pecio"],
                [
                    "Le bateau n'a pas coulé\u{a0}: un courant l'a posé là, tout droit, comme un jouet. Dans la cale, les poissons tournent en rond.",
                    "The ship did not sink: a current set it down here, upright, like a toy. In the hold, fish swim in circles.",
                    "El barco no se hundió: una corriente lo dejó aquí, recto, como un juguete. En la bodega, los peces dan vueltas.",
                ],
            ),
            (
                [
                    "Le sanctuaire des marées",
                    "The shrine of the tides",
                    "El santuario de las mareas",
                ],
                [
                    "Les marques du mur disent l'heure des marées depuis mille ans. Les dernières se contredisent. Une algue y pousse très bien\u{a0}: le souverain des courants redoute les plantes.",
                    "The marks on the wall have told the hour of the tides for a thousand years. The last ones disagree. Seaweed grows very well here: the lord of the currents dreads plants.",
                    "Las marcas del muro dicen la hora de las mareas desde hace mil años. Las últimas se contradicen. Un alga crece aquí muy bien: el soberano de las corrientes teme a las plantas.",
                ],
            ),
        ],
    },
    // DarkWood
    Page {
        name: ["La Sylve Noire", "The Dark Wood", "La Selva Negra"],
        story: [
            "Une forêt si ancienne que la lumière y demande son chemin.",
            "A forest so old that light has to ask its way.",
            "Un bosque tan antiguo que la luz pregunta el camino.",
        ],
        warden: "Sorrel",
        ask: [
            "Une plante sans nom étouffe les arbres, et les sentiers changent la nuit. N'aie pas peur, ils ramènent toujours ici. Observe le cercle de spores, au sud, et l'arbre creux, au nord-ouest.",
            "A nameless plant is choking the trees, and the paths move at night. Do not be afraid, they always lead back here. Observe the ring of spores, to the south, and the hollow tree, to the north-west.",
            "Una planta sin nombre ahoga los árboles, y los senderos cambian de noche. No temas, siempre traen de vuelta aquí. Observa el círculo de esporas, al sur, y el árbol hueco, al noroeste.",
        ],
        thanks: [
            "Les jeunes pousses sont vertes, enfin. Sylvarque se souvient de nouveau de chaque arbre. Il se souviendra de toi aussi.",
            "The young shoots are green at last. Sylvarque remembers every tree again. It will remember you too.",
            "Los brotes están verdes, por fin. Sylvarque recuerda de nuevo cada árbol. También te recordará a ti.",
        ],
        after: [
            "Les sentiers bougent encore un peu. C'est leur façon de jouer.",
            "The paths still move a little. It is their way of playing.",
            "Los senderos aún se mueven un poco. Es su forma de jugar.",
        ],
        rises: [
            "Les racines se soulèvent, les arbres s'écartent. Ce n'était pas une colline\u{a0}: c'était Sylvarque.",
            "Roots heave, trees draw aside. It was not a hill: it was Sylvarque.",
            "Las raíces se alzan, los árboles se apartan. No era una colina: era Sylvarque.",
        ],
        calmed: [
            "La plante sans nom tombe en poussière. Sylvarque referme les yeux, et la forêt respire.",
            "The nameless plant crumbles to dust. Sylvarque closes its eyes, and the forest breathes.",
            "La planta sin nombre se deshace en polvo. Sylvarque cierra los ojos, y el bosque respira.",
        ],
        traces: [
            (
                [
                    "Le cercle de spores",
                    "The ring of spores",
                    "El círculo de esporas",
                ],
                [
                    "Les champignons s'allument à ton passage, puis s'éteignent d'un même souffle. Au centre, une liane bat comme un cœur.",
                    "The mushrooms light up as you pass, then go out in one breath. In the middle, a vine beats like a heart.",
                    "Las setas se encienden a tu paso y se apagan de un soplo. En el centro, una liana late como un corazón.",
                ],
            ),
            (
                ["L'arbre creux", "The hollow tree", "El árbol hueco"],
                [
                    "Dedans, quelqu'un a gravé tous les arbres de la forêt. Les derniers sont rayés. La plante s'arrête net devant le givre\u{a0}: le gardien, lui aussi, craint la glace.",
                    "Inside, someone carved every tree of the forest. The last ones are crossed out. The plant stops dead at the frost: the guardian, too, fears ice.",
                    "Dentro, alguien grabó todos los árboles del bosque. Los últimos están tachados. La planta se detiene ante la escarcha: el guardián también teme el hielo.",
                ],
            ),
        ],
    },
    // RedAsh
    Page {
        name: ["Les Cendres Rouges", "The Red Ash", "Las Cenizas Rojas"],
        story: [
            "Un volcan, de la lave refroidie, et des forges qui chantent.",
            "A volcano, cooled lava, and forges that sing.",
            "Un volcán, lava enfriada y forjas que cantan.",
        ],
        warden: "Brann",
        ask: [
            "La montagne gronde à heures fixes. Une montagne n'a pas d'heure\u{a0}! Quelqu'un a rallumé une vieille machine. Regarde le grand fourneau, au nord, et le tunnel effondré, au sud.",
            "The mountain rumbles at set hours. A mountain keeps no hours! Someone has lit an old machine again. Look at the great furnace, to the north, and the collapsed tunnel, to the south.",
            "La montaña ruge a horas fijas. ¡Una montaña no tiene horario! Alguien ha encendido una vieja máquina. Mira el gran horno, al norte, y el túnel derrumbado, al sur.",
        ],
        thanks: [
            "Plus un grondement. Cendrak dort, et mes marteaux ont repris leur rythme à eux. Prends ça, c'est encore tiède.",
            "Not a rumble left. Cendrak sleeps, and my hammers have found their own rhythm again. Take this, it is still warm.",
            "Ni un rugido más. Cendrak duerme, y mis martillos han recuperado su ritmo. Toma, aún está tibio.",
        ],
        after: [
            "La montagne ronfle. Un vrai ronflement, cette fois.",
            "The mountain is snoring. A real snore, this time.",
            "La montaña ronca. Un ronquido de verdad, esta vez.",
        ],
        rises: [
            "La cendre se fend, une chaleur monte. Cendrak se lève, les yeux pleins d'un feu qui n'est pas le sien.",
            "The ash cracks, heat rises. Cendrak gets up, its eyes full of a fire that is not its own.",
            "La ceniza se abre, sube el calor. Cendrak se levanta, con los ojos llenos de un fuego que no es suyo.",
        ],
        calmed: [
            "La machine s'éteint avec un soupir. Cendrak s'enroule sur la pierre chaude et se rendort.",
            "The machine goes out with a sigh. Cendrak curls up on the warm stone and goes back to sleep.",
            "La máquina se apaga con un suspiro. Cendrak se enrosca en la piedra caliente y vuelve a dormirse.",
        ],
        traces: [
            (
                ["Le grand fourneau", "The great furnace", "El gran horno"],
                [
                    "Il brûle sans bois ni charbon. Sur la porte, un signe d'avant la Rupture\u{a0}: la Trame, tordue en cercle.",
                    "It burns without wood or coal. On the door, a sign from before the Rupture: the Weave, bent into a circle.",
                    "Arde sin leña ni carbón. En la puerta, un signo de antes de la Ruptura: la Trama, torcida en círculo.",
                ],
            ),
            (
                [
                    "Le tunnel effondré",
                    "The collapsed tunnel",
                    "El túnel derrumbado",
                ],
                [
                    "De profondes griffures partent vers la surface\u{a0}: quelque chose dormait dessous et n'a pas choisi de se réveiller. L'eau qui suinte ici l'a fait fuir.",
                    "Deep claw marks lead to the surface: something slept below and did not choose to wake. The water seeping here drove it away.",
                    "Hondos zarpazos van hacia la superficie: algo dormía debajo y no eligió despertar. El agua que rezuma aquí lo ahuyentó.",
                ],
            ),
        ],
    },
    // WhiteRealm
    Page {
        name: ["Le Royaume Blanc", "The White Realm", "El Reino Blanco"],
        story: [
            "De la neige, des lacs gelés, et un silence qui tient chaud.",
            "Snow, frozen lakes, and a silence that keeps you warm.",
            "Nieve, lagos helados y un silencio que abriga.",
        ],
        warden: "Ysolde",
        ask: [
            "Ici la glace fond, et là-bas l'eau gèle en plein soleil. Le froid ne sait plus où se mettre. Va lire les archives gelées, à l'est, et la source tiède, à l'ouest. Couvre bien tes créatures.",
            "Here the ice melts, and over there water freezes in full sun. The cold no longer knows its place. Go and read the frozen archives, to the east, and the warm spring, to the west. Wrap your creatures up well.",
            "Aquí se funde el hielo, y allá el agua se hiela a pleno sol. El frío ya no sabe dónde ponerse. Ve a leer los archivos helados, al este, y la fuente tibia, al oeste. Abriga bien a tus criaturas.",
        ],
        thanks: [
            "La neige tombe droit, sans bruit. C'est notre façon de dire que tout va bien. Merci pour Nivélor, et merci pour nous.",
            "The snow falls straight, without a sound. It is our way of saying that all is well. Thank you for Nivélor, and thank you for us.",
            "La nieve cae recta, sin ruido. Es nuestra forma de decir que todo va bien. Gracias por Nivélor, y gracias por nosotros.",
        ],
        after: [
            "Entre donc, il y a toujours une soupe sur le feu.",
            "Do come in, there is always soup on the fire.",
            "Entra, siempre hay sopa en el fuego.",
        ],
        rises: [
            "Un pan de glacier s'ébroue. Nivélor, debout depuis le premier hiver, ne sait plus s'il doit geler ou fondre.",
            "A side of the glacier shakes itself. Nivélor, standing since the first winter, no longer knows whether to freeze or melt.",
            "Un lado del glaciar se sacude. Nivélor, en pie desde el primer invierno, ya no sabe si helarse o fundirse.",
        ],
        calmed: [
            "Le froid reprend sa place, doucement. Nivélor salue, et redevient presque une montagne.",
            "The cold settles back in its place, gently. Nivélor bows, and is almost a mountain again.",
            "El frío vuelve a su sitio, despacio. Nivélor saluda, y casi vuelve a ser una montaña.",
        ],
        traces: [
            (
                [
                    "Les archives gelées",
                    "The frozen archives",
                    "Los archivos helados",
                ],
                [
                    "Des pages entières dorment dans la glace. L'une dit\u{a0}: «\u{a0}Nous avons demandé à l'hiver de rester. Il a obéi trop bien.\u{a0}»",
                    "Whole pages sleep in the ice. One says: “We asked winter to stay. It obeyed too well.”",
                    "Páginas enteras duermen en el hielo. Una dice: «Pedimos al invierno que se quedara. Obedeció demasiado bien».",
                ],
            ),
            (
                ["La source tiède", "The warm spring", "La fuente tibia"],
                [
                    "L'eau fume au milieu de la neige. Une trace de patte, large comme une porte, la contourne\u{a0}: le veilleur des glaces évite la chaleur.",
                    "The water steams in the middle of the snow. A paw print as wide as a door goes around it: the watcher of the ice avoids heat.",
                    "El agua humea en medio de la nieve. Una huella ancha como una puerta la rodea: el vigía de los hielos evita el calor.",
                ],
            ),
        ],
    },
    // Obsidian
    Page {
        name: [
            "Les Sables d'Obsidienne",
            "The Obsidian Sands",
            "Las Arenas de Obsidiana",
        ],
        story: [
            "Des dunes sombres, des canyons et du verre né de la foudre.",
            "Dark dunes, canyons, and glass born of lightning.",
            "Dunas oscuras, cañones y vidrio nacido del rayo.",
        ],
        warden: "Safran",
        ask: [
            "Les tempêtes portent des éclats de Trame\u{a0}: ça brille, ça pique, et les caravanes tournent en rond. Avant les vents, on se guidait sur la cité enfouie, au sud-ouest, et le cadran de verre, à l'est.",
            "The storms carry shards of the Weave: they shine, they sting, and the caravans go round in circles. Before the winds, we found our way by the buried city, to the south-west, and the glass dial, to the east.",
            "Las tormentas llevan esquirlas de la Trama: brillan, pican, y las caravanas dan vueltas. Antes de los vientos, nos guiaban la ciudad enterrada, al suroeste, y el reloj de vidrio, al este.",
        ],
        thanks: [
            "Le désert se tait, et une caravane est arrivée ce matin, à l'heure du thé. Obsidrake ne creuse plus sous nos pas. Assieds-toi, je sers.",
            "The desert is quiet, and a caravan arrived this morning, in time for tea. Obsidrake no longer digs beneath our feet. Sit down, I am pouring.",
            "El desierto calla, y esta mañana llegó una caravana, a la hora del té. Obsidrake ya no cava bajo nuestros pies. Siéntate, yo sirvo.",
        ],
        after: [
            "Les étoiles et le sable sont d'accord, ce soir. Tu ne te perdras pas.",
            "The stars and the sand agree tonight. You will not get lost.",
            "Las estrellas y la arena están de acuerdo esta noche. No te perderás.",
        ],
        rises: [
            "Le sable coule vers un creux qui n'était pas là. Obsidrake en jaillit, tout en éclats de verre.",
            "Sand runs towards a hollow that was not there. Obsidrake bursts out of it, all shards of glass.",
            "La arena corre hacia un hueco que no estaba. Obsidrake salta de él, todo esquirlas de vidrio.",
        ],
        calmed: [
            "Les éclats tombent un à un, comme une pluie qui tinte. Obsidrake s'enfonce dans la dune, sans la troubler.",
            "The shards fall one by one, like a tinkling rain. Obsidrake sinks into the dune without stirring it.",
            "Las esquirlas caen una a una, como una lluvia que tintinea. Obsidrake se hunde en la duna sin turbarla.",
        ],
        traces: [
            (
                ["La cité enfouie", "The buried city", "La ciudad enterrada"],
                [
                    "Des toits affleurent sous le sable. Les portes sont fermées de l'intérieur, et une galerie toute fraîche passe dessous.",
                    "Roofs show through the sand. The doors are shut from the inside, and a fresh tunnel runs beneath.",
                    "Asoman tejados en la arena. Las puertas están cerradas por dentro, y una galería reciente pasa por debajo.",
                ],
            ),
            (
                ["Le cadran de verre", "The glass dial", "El reloj de vidrio"],
                [
                    "La foudre a fondu le sable en un disque parfait. Son ombre montre toujours l'oasis. Rien n'a creusé là où le sol est humide\u{a0}: le gardien fuit l'eau.",
                    "Lightning melted the sand into a perfect disc. Its shadow always points to the oasis. Nothing has dug where the ground is damp: the guardian flees water.",
                    "El rayo fundió la arena en un disco perfecto. Su sombra señala siempre el oasis. Nada ha cavado donde el suelo es húmedo: el guardián huye del agua.",
                ],
            ),
        ],
    },
    // Azure
    Page {
        name: [
            "Les Villes d'Azur",
            "The Azure Cities",
            "Las Ciudades de Azur",
        ],
        story: [
            "Des canaux, des jardins suspendus, et beaucoup d'affiches.",
            "Canals, hanging gardens, and a great many posters.",
            "Canales, jardines colgantes y muchísimos carteles.",
        ],
        warden: "Octave",
        ask: [
            "Le Comptoir loue des créatures à l'heure, comme des lampes. C'est légal, paraît-il. J'enquête. Il me faut deux preuves\u{a0}: le laboratoire du quai, à l'ouest, et le marché fermé, à l'est. Discrètement.",
            "The Trading House rents creatures by the hour, like lamps. It is legal, they say. I am investigating. I need two pieces of evidence: the laboratory on the quay, to the west, and the closed market, to the east. Discreetly.",
            "La Casa de Comercio alquila criaturas por horas, como lámparas. Es legal, dicen. Investigo. Necesito dos pruebas: el laboratorio del muelle, al oeste, y el mercado cerrado, al este. Con discreción.",
        ],
        thanks: [
            "Le Comptoir a fermé ses cages, et le Conseil a voté cette nuit\u{a0}: on ne loue plus personne. Magnor a choisi de rester, libre. Ton nom est dans l'article, si tu veux bien.",
            "The Trading House has shut its cages, and the Council voted last night: nobody is for rent any more. Magnor chose to stay, free. Your name is in the article, if you agree.",
            "La Casa de Comercio ha cerrado sus jaulas, y el Consejo votó anoche: ya no se alquila a nadie. Magnor eligió quedarse, libre. Tu nombre está en el artículo, si quieres.",
        ],
        after: [
            "Prochaine enquête\u{a0}: qui mange les croissants de la rédaction\u{a0}?",
            "Next investigation: who eats the newsroom's croissants?",
            "Próxima investigación: ¿quién se come los cruasanes de la redacción?",
        ],
        rises: [
            "«\u{a0}Montrez-lui ce que vaut notre meilleur modèle\u{a0}!\u{a0}» crie quelqu'un du Comptoir. Magnor avance, un collier de cuivre au cou.",
            "“Show them what our best model is worth!” shouts someone from the Trading House. Magnor steps forward, a copper collar around its neck.",
            "«¡Muéstrenle lo que vale nuestro mejor modelo!», grita alguien de la Casa de Comercio. Magnor avanza, con un collar de cobre al cuello.",
        ],
        calmed: [
            "Le collier de cuivre tombe et roule jusqu'au canal. Magnor regarde ses mains, puis toi. Le Comptoir s'est déjà enfui.",
            "The copper collar falls and rolls into the canal. Magnor looks at its hands, then at you. The Trading House has already fled.",
            "El collar de cobre cae y rueda hasta el canal. Magnor se mira las manos, luego a ti. Los del Comercio ya han huido.",
        ],
        traces: [
            (
                [
                    "Le laboratoire du quai",
                    "The laboratory on the quay",
                    "El laboratorio del muelle",
                ],
                [
                    "Des colliers de cuivre, rangés par taille. Une fiche\u{a0}: «\u{a0}Le sujet obéit tant que la Trame vibre. Il pleure la nuit. À corriger.\u{a0}»",
                    "Copper collars, sorted by size. A note: “The subject obeys as long as the Weave hums. It cries at night. To be fixed.”",
                    "Collares de cobre, ordenados por tamaño. Una ficha: «El sujeto obedece mientras vibra la Trama. Llora de noche. Por corregir».",
                ],
            ),
            (
                ["Le marché fermé", "The closed market", "El mercado cerrado"],
                [
                    "Sur l'ardoise, des prix à l'heure en face de noms d'espèces. Quelqu'un a ajouté à la craie\u{a0}: «\u{a0}Magnor a peur des plantes vertes. Ne pas rire.\u{a0}»",
                    "On the slate, hourly prices next to the names of species. Someone added in chalk: “Magnor is afraid of house plants. Do not laugh.”",
                    "En la pizarra, precios por hora junto a nombres de especies. Alguien añadió con tiza: «A Magnor le dan miedo las plantas. No reírse».",
                ],
            ),
        ],
    },
    // Abyss
    Page {
        name: ["Les Abysses", "The Abyss", "Los Abismos"],
        story: [
            "Des galeries sans fond où les cristaux tiennent lieu d'étoiles.",
            "Bottomless galleries where crystals stand in for stars.",
            "Galerías sin fondo donde los cristales hacen de estrellas.",
        ],
        warden: "Onyx",
        ask: [
            "Quelque chose bat, tout en bas, et les lampes suivent le rythme. Les anciens ont laissé deux choses ici\u{a0}: un mécanisme, à l'ouest, et une salle aux noms, au sud-est. Ne cours pas, l'écho te doublerait.",
            "Something beats, far below, and the lamps follow its rhythm. The ancients left two things here: a mechanism, to the west, and a hall of names, to the south-east. Do not run, the echo would overtake you.",
            "Algo late, allá abajo, y las lámparas siguen el ritmo. Los antiguos dejaron dos cosas aquí: un mecanismo, al oeste, y una sala de los nombres, al sureste. No corras, el eco te adelantaría.",
        ],
        thanks: [
            "Le battement a cessé. J'entends l'eau, maintenant, et mes propres pas. Umbryss gardait un cœur qui n'était pas à lui. Merci de l'avoir relevé de sa garde.",
            "The beating has stopped. I hear the water now, and my own steps. Umbryss was guarding a heart that was not its own. Thank you for relieving it of its watch.",
            "El latido ha cesado. Ahora oigo el agua, y mis propios pasos. Umbryss guardaba un corazón que no era suyo. Gracias por relevarlo.",
        ],
        after: [
            "Un cristal a poussé cette nuit. Je l'ai appelé comme toi, enfin, presque.",
            "A crystal grew last night. I named it after you, well, almost.",
            "Anoche creció un cristal. Le puse tu nombre, bueno, casi.",
        ],
        rises: [
            "Les cristaux s'éteignent un à un. Dans le noir, deux yeux s'ouvrent\u{a0}: Umbryss veille ici depuis avant la Rupture.",
            "The crystals go out one by one. In the dark, two eyes open: Umbryss has kept watch here since before the Rupture.",
            "Los cristales se apagan uno a uno. En la oscuridad se abren dos ojos: Umbryss vela aquí desde antes de la Ruptura.",
        ],
        calmed: [
            "Le vieux cœur de la machine s'arrête. Umbryss s'incline, et les cristaux se rallument, plus nombreux qu'avant.",
            "The old heart of the machine stops. Umbryss bows, and the crystals light up again, more of them than before.",
            "El viejo corazón de la máquina se detiene. Umbryss se inclina, y los cristales se encienden, más que antes.",
        ],
        traces: [
            (
                ["Le mécanisme", "The mechanism", "El mecanismo"],
                [
                    "Des roues de pierre tournent encore. Chacune porte le signe d'une région. Une seule est immobile\u{a0}: celle d'ici.",
                    "Stone wheels are still turning. Each bears the sign of a land. Only one stands still: the one of this place.",
                    "Ruedas de piedra giran aún. Cada una lleva el signo de una región. Solo una está quieta: la de aquí.",
                ],
            ),
            (
                [
                    "La salle aux noms",
                    "The hall of names",
                    "La sala de los nombres",
                ],
                [
                    "Les noms de ceux qui ont construit la Trame. Le dernier est effacé, et dessous\u{a0}: «\u{a0}Pardon.\u{a0}» Une lampe brûle encore au fond, et le gardien n'est jamais revenu par là\u{a0}: il craint la lumière.",
                    "The names of those who built the Weave. The last is rubbed out, and below: “Forgive us.” A lamp still burns at the back, and the guardian never came back this way: it fears the light.",
                    "Los nombres de quienes construyeron la Trama. El último está borrado, y debajo: «Perdón». Una lámpara arde aún al fondo, y el guardián nunca volvió por aquí: teme a la luz.",
                ],
            ),
        ],
    },
    // Awakening
    Page {
        name: [
            "Les Terres de l'Éveil",
            "The Lands of the Awakening",
            "Las Tierras del Despertar",
        ],
        story: [
            "Toutes les régions s'y rencontrent, et l'horizon s'y plie.",
            "All the lands meet here, and the horizon bends.",
            "Todas las regiones se encuentran aquí, y el horizonte se pliega.",
        ],
        warden: "Aube",
        ask: [
            "Tu es là. Je t'attendais, ou je t'attendrai, le temps se plie un peu par ici. Deux seuils mènent au cœur\u{a0}: celui du premier matin, à l'ouest, et celui du dernier soir, à l'est.",
            "You are here. I was waiting for you, or I will be, time bends a little in these parts. Two thresholds lead to the heart: the one of the first morning, to the west, and the one of the last evening, to the east.",
            "Aquí estás. Te esperaba, o te esperaré, el tiempo se pliega un poco por aquí. Dos umbrales llevan al corazón: el de la primera mañana, al oeste, y el de la última tarde, al este.",
        ],
        thanks: [
            "Les dix régions chantent ensemble. Écoute\u{a0}: c'est la première fois depuis la Rupture. Et c'est toi qui as donné la note.",
            "The ten lands are singing together. Listen: it is the first time since the Rupture. And you gave the note.",
            "Las diez regiones cantan juntas. Escucha: es la primera vez desde la Ruptura. Y tú diste la nota.",
        ],
        after: [
            "Reviens quand tu veux. Ici, tu arrives toujours au bon moment.",
            "Come back whenever you like. Here, you always arrive at the right time.",
            "Vuelve cuando quieras. Aquí siempre llegas en el buen momento.",
        ],
        rises: [
            "Le sol, l'eau et le ciel tournent ensemble. Au milieu, Originéa s'éveille, et tout le monde retient son souffle.",
            "Ground, water and sky turn together. In the middle, Originéa wakes, and the whole world holds its breath.",
            "El suelo, el agua y el cielo giran juntos. En el centro, Originéa despierta, y todo el mundo contiene el aliento.",
        ],
        calmed: [
            "Originéa te regarde longtemps, puis pose son front contre le tien. Dix lumières s'allument à l'horizon.",
            "Originéa looks at you for a long time, then rests its forehead against yours. Ten lights come on along the horizon.",
            "Originéa te mira largo rato, y apoya su frente en la tuya. Diez luces se encienden en el horizonte.",
        ],
        traces: [
            (
                [
                    "Le seuil du premier matin",
                    "The threshold of the first morning",
                    "El umbral de la primera mañana",
                ],
                [
                    "Une porte sans mur. De l'autre côté, tu te vois, au campement, le jour où tu as trouvé Koruval.",
                    "A door without a wall. On the other side you see yourself, at the camp, the day you found Koruval.",
                    "Una puerta sin muro. Al otro lado te ves, en el campamento, el día en que encontraste a Koruval.",
                ],
            ),
            (
                [
                    "Le seuil du dernier soir",
                    "The threshold of the last evening",
                    "El umbral de la última tarde",
                ],
                [
                    "Une autre porte. Derrière, un monde calme, et des voix que tu connais. L'herbe est couchée par un souffle venu de la porte\u{a0}: même Originéa craint le vent.",
                    "Another door. Behind it, a quiet world, and voices you know. The grass is flattened by a breath from the door: even Originéa fears the wind.",
                    "Otra puerta. Detrás, un mundo en calma, y voces que conoces. La hierba está tumbada por un soplo que viene de la puerta: hasta Originéa teme el viento.",
                ],
            ),
        ],
    },
];

fn page(land: Land) -> &'static Page {
    &PAGES[land as usize]
}

/// The name of a land.
pub fn land(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).name)
}

/// A land in one sentence.
pub fn land_story(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).story)
}

/// Its warden, the first time: what is wrong, and where to look.
pub fn ask(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).ask)
}

/// Its warden, once the guardian is calm.
pub fn thanks(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).thanks)
}

/// Its warden, once all is told.
pub fn after(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).after)
}

/// Its guardian rises.
pub fn rises(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).rises)
}

/// Its guardian is calm again.
pub fn calmed(land: Land, lang: Lang) -> &'static str {
    pick(lang, page(land).calmed)
}

/// The name of the warden of a land.
pub fn warden(land: Land) -> &'static str {
    page(land).warden
}

/// The name of a trace.
pub fn trace(land: Land, n: u8, lang: Lang) -> &'static str {
    pick(lang, page(land).traces[usize::from(n) % 2].0)
}

/// What a trace tells.
pub fn clue(land: Land, n: u8, lang: Lang) -> &'static str {
    pick(lang, page(land).traces[usize::from(n) % 2].1)
}

/// The name of a site.
pub fn site(s: Site, lang: Lang) -> String {
    match s {
        Site::Trace(land, n) => trace(land, n, lang).to_owned(),
        Site::Heart(land) => {
            let guardian = crate::text::species(land.def().guardian, land.def().forms[0]);
            match lang {
                Lang::Fr => format!("Le domaine du gardien, {guardian}"),
                Lang::En => format!("The domain of the guardian, {guardian}"),
                Lang::Es => format!("El dominio del guardián, {guardian}"),
            }
        }
    }
}

/// What to do next in a land.
pub fn step(land: Land, step: Option<Step>, lang: Lang) -> String {
    let warden = warden(land);
    let guardian = crate::text::species(land.def().guardian, land.def().forms[0]);
    match (step, lang) {
        (Some(Step::Warden), Lang::Fr) => format!("Écouter {warden}, qui veille sur la région"),
        (Some(Step::Warden), Lang::En) => format!("Listen to {warden}, who watches over the land"),
        (Some(Step::Warden), Lang::Es) => format!("Escuchar a {warden}, que vela por la región"),
        (Some(Step::Trace(n)), Lang::Fr) => {
            format!("Observer une trace\u{a0}: {}", mid(trace(land, n, lang)))
        }
        (Some(Step::Trace(n)), Lang::En) => {
            format!("Observe a trace: {}", mid(trace(land, n, lang)))
        }
        (Some(Step::Trace(n)), Lang::Es) => {
            format!("Observar una huella: {}", mid(trace(land, n, lang)))
        }
        (Some(Step::Guardian), Lang::Fr) => format!("Apaiser le gardien, {guardian}"),
        (Some(Step::Guardian), Lang::En) => format!("Calm the guardian, {guardian}"),
        (Some(Step::Guardian), Lang::Es) => format!("Calmar al guardián, {guardian}"),
        (Some(Step::Thanks), Lang::Fr) => format!("Tout raconter à {warden}"),
        (Some(Step::Thanks), Lang::En) => format!("Tell {warden} everything"),
        (Some(Step::Thanks), Lang::Es) => format!("Contárselo todo a {warden}"),
        (None, Lang::Fr) => "La région est en paix".to_owned(),
        (None, Lang::En) => "The land is at peace".to_owned(),
        (None, Lang::Es) => "La región está en paz".to_owned(),
    }
}

/// The warden of a land, asked again in the middle of the investigation.
pub fn next(land: Land, step: Step, lang: Lang) -> String {
    let guardian = crate::text::species(land.def().guardian, land.def().forms[0]);
    match (step, lang) {
        (Step::Trace(n), Lang::Fr) => {
            format!(
                "Il reste une trace à observer\u{a0}: {}.",
                mid(trace(land, n, lang))
            )
        }
        (Step::Trace(n), Lang::En) => {
            format!(
                "There is a trace left to observe: {}.",
                mid(trace(land, n, lang))
            )
        }
        (Step::Trace(n), Lang::Es) => {
            format!(
                "Queda una huella por observar: {}.",
                mid(trace(land, n, lang))
            )
        }
        (_, Lang::Fr) => format!(
            "Tu as tout vu\u{a0}: c'est {guardian}. Va doucement, et souviens-toi de ce qu'il craint."
        ),
        (_, Lang::En) => {
            format!(
                "You have seen it all: it is {guardian}. Go gently, and remember what it fears."
            )
        }
        (_, Lang::Es) => {
            format!("Lo has visto todo: es {guardian}. Ve con calma, y recuerda lo que teme.")
        }
    }
}

/// The warden of the last land, while its guardian waits for the others.
pub fn asleep(left: u8, lang: Lang) -> String {
    match (left, lang) {
        (1, Lang::Fr) => {
            "Originéa dort encore. Un seul gardien souffre au loin\u{a0}: apaise-le, et reviens."
                .to_owned()
        }
        (1, Lang::En) => {
            "Originéa still sleeps. One guardian alone suffers far away: calm it, and come back."
                .to_owned()
        }
        (1, Lang::Es) => {
            "Originéa aún duerme. Un solo guardián sufre a lo lejos: cálmalo, y vuelve.".to_owned()
        }
        (n, Lang::Fr) => format!(
            "Originéa dort encore. Elle attend {n} gardiens, qui souffrent au loin\u{a0}: apaise-les, et reviens."
        ),
        (n, Lang::En) => format!(
            "Originéa still sleeps. It waits for {n} guardians who suffer far away: calm them, and come back."
        ),
        (n, Lang::Es) => format!(
            "Originéa aún duerme. Espera a {n} guardianes que sufren a lo lejos: cálmalos, y vuelve."
        ),
    }
}

/// A name in the middle of a sentence: its article in small letters.
pub fn mid(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// The name of a sub-zone.
pub fn biome(b: Biome, lang: Lang) -> &'static str {
    pick(lang, zone(b).0)
}

/// A sub-zone in one sentence.
pub fn biome_story(b: Biome, lang: Lang) -> &'static str {
    pick(lang, zone(b).1)
}

fn zone(b: Biome) -> (T3, T3) {
    match b {
        Biome::Plains => (
            ["Les plaines", "The plains", "Las llanuras"],
            [
                "L'herbe ondule jusqu'à l'horizon.",
                "The grass ripples to the horizon.",
                "La hierba ondula hasta el horizonte.",
            ],
        ),
        Biome::Forest => (
            ["La forêt", "The forest", "El bosque"],
            [
                "Les arbres serrés murmurent au vent.",
                "Close-set trees whisper in the wind.",
                "Los árboles apretados susurran al viento.",
            ],
        ),
        Biome::Hills => (
            ["Les collines", "The hills", "Las colinas"],
            [
                "Des collines rocheuses, des sentiers qui montent.",
                "Rocky hills and rising trails.",
                "Colinas rocosas y senderos que suben.",
            ],
        ),
        Biome::Lakes => (
            ["Les lacs", "The lakes", "Los lagos"],
            [
                "L'eau brille entre les roseaux.",
                "Water shines between the reeds.",
                "El agua brilla entre los juncos.",
            ],
        ),
        Biome::Pines => (
            [
                "La pinède des brumes",
                "The misty pinewood",
                "El pinar de las brumas",
            ],
            [
                "Les pins sortent du brouillard un par un.",
                "The pines step out of the fog one by one.",
                "Los pinos salen de la niebla uno a uno.",
            ],
        ),
        Biome::Moor => (
            [
                "La lande aux vents",
                "The windy moor",
                "El páramo de los vientos",
            ],
            [
                "La bruyère siffle, le chemin se devine.",
                "The heather whistles, the path is a guess.",
                "El brezo silba, el camino se adivina.",
            ],
        ),
        Biome::Ridges => (
            ["Les crêtes", "The ridges", "Las crestas"],
            [
                "Un pas de plus, et tu marches sur les nuages.",
                "One more step and you walk on the clouds.",
                "Un paso más y caminas sobre las nubes.",
            ],
        ),
        Biome::Reef => (
            ["Le récif", "The reef", "El arrecife"],
            [
                "Sous l'eau claire, tout un jardin bouge.",
                "Under the clear water, a whole garden stirs.",
                "Bajo el agua clara se mueve todo un jardín.",
            ],
        ),
        Biome::Isles => (
            ["Les îles", "The islands", "Las islas"],
            [
                "Du sable blanc, des palmes, et la mer tout autour.",
                "White sand, palms, and the sea all around.",
                "Arena blanca, palmas y el mar alrededor.",
            ],
        ),
        Biome::Depths => (
            ["Le grand bleu", "The great blue", "El gran azul"],
            [
                "Le fond a disparu. Des lueurs montent, puis redescendent.",
                "The bottom is gone. Lights rise, then sink again.",
                "El fondo ha desaparecido. Suben luces y vuelven a bajar.",
            ],
        ),
        Biome::Canopy => (
            ["La haute futaie", "The tall trees", "El bosque alto"],
            [
                "Des troncs larges comme des maisons.",
                "Trunks as wide as houses.",
                "Troncos anchos como casas.",
            ],
        ),
        Biome::Spores => (
            [
                "Le bois aux spores",
                "The spore wood",
                "El bosque de esporas",
            ],
            [
                "Des champignons s'allument sous les pas.",
                "Mushrooms light up underfoot.",
                "Las setas se encienden bajo los pasos.",
            ],
        ),
        Biome::Glade => (
            ["Les clairières", "The glades", "Los claros"],
            [
                "Un rond de lumière, et le silence des arbres.",
                "A ring of light, and the silence of the trees.",
                "Un círculo de luz y el silencio de los árboles.",
            ],
        ),
        Biome::Ashes => (
            [
                "La plaine de cendres",
                "The plain of ash",
                "La llanura de cenizas",
            ],
            [
                "La cendre garde chaque trace, longtemps.",
                "Ash keeps every footprint, for a long time.",
                "La ceniza guarda cada huella, mucho tiempo.",
            ],
        ),
        Biome::Lava => (
            ["Les coulées", "The lava flows", "Las coladas"],
            [
                "Sous la croûte noire, la lave rougeoie encore.",
                "Under the black crust, lava still glows.",
                "Bajo la costra negra, la lava aún brilla.",
            ],
        ),
        Biome::Vents => (
            ["Les fumerolles", "The steam vents", "Las fumarolas"],
            [
                "La terre souffle des nuages tièdes.",
                "The earth breathes warm clouds.",
                "La tierra sopla nubes tibias.",
            ],
        ),
        Biome::Snow => (
            ["Les neiges", "The snows", "Las nieves"],
            [
                "Tout est blanc et silencieux.",
                "All is white and silent.",
                "Todo es blanco y silencioso.",
            ],
        ),
        Biome::Glacier => (
            ["Le glacier", "The glacier", "El glaciar"],
            [
                "La glace craque, bleue comme un ciel ancien.",
                "The ice creaks, blue as an ancient sky.",
                "El hielo cruje, azul como un cielo antiguo.",
            ],
        ),
        Biome::FrozenLake => (
            ["Le lac gelé", "The frozen lake", "El lago helado"],
            [
                "Un miroir où l'on marche.",
                "A mirror to walk on.",
                "Un espejo por el que se camina.",
            ],
        ),
        Biome::Dunes => (
            ["Les dunes noires", "The black dunes", "Las dunas negras"],
            [
                "Le sable sombre chante quand il glisse.",
                "Dark sand sings as it slides.",
                "La arena oscura canta al deslizarse.",
            ],
        ),
        Biome::Canyon => (
            ["Le canyon", "The canyon", "El cañón"],
            [
                "Des murs de roche rayés comme un livre d'histoire.",
                "Walls of rock, striped like a history book.",
                "Muros de roca rayados como un libro de historia.",
            ],
        ),
        Biome::Oasis => (
            ["L'oasis", "The oasis", "El oasis"],
            [
                "Des palmiers, de l'eau, et l'ombre enfin.",
                "Palm trees, water, and shade at last.",
                "Palmeras, agua y sombra por fin.",
            ],
        ),
        Biome::Quays => (
            ["Les quais", "The quays", "Los muelles"],
            [
                "Les façades se regardent dans le canal.",
                "The house fronts gaze at themselves in the canal.",
                "Las fachadas se miran en el canal.",
            ],
        ),
        Biome::Gardens => (
            [
                "Les jardins suspendus",
                "The hanging gardens",
                "Los jardines colgantes",
            ],
            [
                "Des fleurs sur chaque toit, et des abeilles pressées.",
                "Flowers on every roof, and busy bees.",
                "Flores en cada tejado y abejas con prisa.",
            ],
        ),
        Biome::Works => (
            [
                "Le quartier des ateliers",
                "The workshop district",
                "El barrio de los talleres",
            ],
            [
                "Des cheminées, des marteaux, une odeur de cuivre.",
                "Chimneys, hammers, a smell of copper.",
                "Chimeneas, martillos, olor a cobre.",
            ],
        ),
        Biome::Galleries => (
            ["Les galeries", "The galleries", "Las galerías"],
            [
                "Chaque pas revient, un peu plus grave.",
                "Every step comes back, a little deeper.",
                "Cada paso vuelve, un poco más grave.",
            ],
        ),
        Biome::Crystals => (
            [
                "La salle des cristaux",
                "The crystal hall",
                "La sala de los cristales",
            ],
            [
                "Une lumière sans soleil, qui respire doucement.",
                "A light without a sun, breathing softly.",
                "Una luz sin sol que respira despacio.",
            ],
        ),
        Biome::BlackLake => (
            ["Le lac noir", "The black lake", "El lago negro"],
            [
                "L'eau est si calme qu'on dirait un trou dans le sol.",
                "The water is so still it looks like a hole in the ground.",
                "El agua está tan quieta que parece un agujero en el suelo.",
            ],
        ),
        Biome::Drift => (
            ["La dérive", "The drift", "La deriva"],
            [
                "Des morceaux de prairie flottent, sans se presser.",
                "Pieces of meadow float by, in no hurry.",
                "Trozos de pradera flotan, sin prisa.",
            ],
        ),
        Biome::Bloom => (
            [
                "La grande floraison",
                "The great bloom",
                "La gran floración",
            ],
            [
                "Des fleurs de toutes les régions, au même instant.",
                "Flowers of every land, at the same moment.",
                "Flores de todas las regiones, al mismo tiempo.",
            ],
        ),
        Biome::Rift => (
            ["La faille", "The rift", "La falla"],
            [
                "Des fils de lumière relient les pierres.",
                "Threads of light tie the stones together.",
                "Hilos de luz unen las piedras.",
            ],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_land_is_told_in_three_languages() {
        let mut seen = std::collections::HashSet::new();
        for (i, p) in PAGES.iter().enumerate() {
            let land = Land::ALL[i];
            let mut all = vec![p.name, p.story, p.ask, p.thanks, p.after, p.rises, p.calmed];
            for (name, clue) in p.traces {
                all.extend([name, clue]);
            }
            for t in all {
                assert!(t.iter().all(|s| s.chars().count() > 5), "{land:?} {t:?}");
                assert!(t[0] != t[1] && t[1] != t[2] && t[0] != t[2], "{t:?}");
                assert!(seen.insert(t[0]), "said twice: {}", t[0]);
            }
            // The guardian is named when it rises, and what it fears is found on its traces.
            let guardian = crate::text::species(land.def().guardian, 0);
            for lang in [Lang::Fr, Lang::En, Lang::Es] {
                assert!(rises(land, lang).contains(guardian), "{land:?}");
            }
        }
        for b in Biome::ALL {
            assert!(seen.insert(biome(b, Lang::Fr)), "{b:?}");
            for lang in [Lang::En, Lang::Es] {
                assert_ne!(biome(b, Lang::Fr), biome(b, lang));
                assert!(biome_story(b, lang).ends_with('.'));
            }
        }
    }

    #[test]
    fn the_traces_tell_what_the_guardian_really_fears() {
        use crate::data::{Effect, Element, effectiveness_both};
        // The words of the second trace, and the elements they name.
        let fears = [
            (Land::Origins, vec![Element::Fire, Element::Ice]),
            (Land::Mists, vec![Element::Ice]),
            (Land::Nereids, vec![Element::Plant]),
            (Land::DarkWood, vec![Element::Ice]),
            (Land::RedAsh, vec![Element::Water]),
            (Land::WhiteRealm, vec![Element::Fire]),
            (Land::Obsidian, vec![Element::Water]),
            (Land::Azure, vec![Element::Plant]),
            (Land::Abyss, vec![Element::Light]),
            (Land::Awakening, vec![Element::Air]),
        ];
        for (land, elements) in fears {
            let d = land.def().guardian.def();
            for e in elements {
                let effect = effectiveness_both(Some(e), d.element, d.second);
                assert!(
                    effect.multiplier() > Effect::Normal.multiplier(),
                    "{land:?} {e:?}: {effect:?}"
                );
            }
        }
    }
}
