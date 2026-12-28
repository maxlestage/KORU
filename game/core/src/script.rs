//! The script of the story, "The Chronicles of the Awakening", in French, English and Spanish:
//! what each person says in each chapter, what is to do next, the choices and what they
//! lead to, and the epilogue. Who is where, what a chapter asks for and what it gives are
//! in [`crate::story`]; [`crate::tales`] picks the words from here.
//!
//! How it is written: short lines, no lecture; nobody is entirely right, the archives
//! included; the player is never called "he" or "she".

use crate::story::Speaker;

pub(crate) type T3 = [&'static str; 3];

/// Never said: the chapter has no such moment.
pub(crate) const NONE: T3 = [""; 3];

/// The words of a chapter.
pub(crate) struct Beat {
    /// What to do, for the banner.
    pub goal: T3,
    /// Before: what the person needs, the challenge, or the question of a choice.
    pub ask: T3,
    /// After: thanks, and what comes next (a choice says it with [`Way::chosen`]).
    pub thanks: T3,
}

/// One of the three answers of a choice.
pub(crate) struct Way {
    /// On its button.
    pub label: T3,
    /// What it would mean, told before the player confirms.
    pub weighed: T3,
    /// What comes of it.
    pub chosen: T3,
}

/// The chapters, in the order of [`crate::story::CHAPTERS`].
pub(crate) const BEATS: [Beat; 21] = [
    // Mamie Aroha knows the mark.
    Beat {
        goal: [
            "Parle à Mamie Aroha, au campement.",
            "Talk to Grandma Aroha, at the camp.",
            "Habla con la abuela Aroha, en el campamento.",
        ],
        ask: NONE,
        thanks: [
            "Cette marque, sur son flanc… Je l'ai vue une fois, sur la pierre du Grand Koru, quand j'avais ton âge. On appelait ça la Trame\u{a0}: ce qui relie les bêtes, l'eau et la terre. On m'a dit qu'elle dormait. Mon petit-fils Maël est déjà dans la prairie, à chercher d'où vient la secousse. Prends ces tisanes, et veillez l'un sur l'autre.",
            "That mark on its side… I saw it once, on the stone of the Great Koru, when I was your age. We called it the Weave: what ties the beasts, the water and the land together. I was told it was asleep. My grandson Maël is already in the meadow, looking for where the tremor came from. Take these teas, and look after each other.",
            "Esa marca en su costado… La vi una vez, en la piedra del Gran Koru, cuando tenía tu edad. La llamábamos la Trama: lo que une a las bestias, el agua y la tierra. Me dijeron que dormía. Mi nieto Maël ya está en la pradera, buscando de dónde vino el temblor. Toma estas tisanas, y cuidaos mucho.",
        ],
    },
    // Maël, in the meadow.
    Beat {
        goal: [
            "Maël, le petit-fils de Mamie Aroha, t'attend dans la prairie\u{a0}: parle-lui.",
            "Maël, Grandma Aroha's grandson, is waiting for you in the meadow: talk to him.",
            "Maël, el nieto de la abuela Aroha, te espera en la pradera: habla con él.",
        ],
        ask: [
            "Moi, c'est Maël. Toi aussi, tu as senti le sol bouger\u{a0}? Alors écoute\u{a0}: si on traîne, ça recommencera, en pire. Je pars devant, mais pas avec n'importe qui. Montre-moi que vous tenez debout\u{a0}!",
            "I'm Maël. You felt the ground move too? Then listen: if we dawdle, it will happen again, and worse. I'm going ahead, but not with just anyone. Show me you two can stand your ground!",
            "Soy Maël. ¿Tú también sentiste moverse el suelo? Pues escucha: si nos dormimos, volverá a pasar, y peor. Yo voy delante, pero no con cualquiera. ¡Demuéstrame que os tenéis en pie!",
        ],
        thanks: [
            "D'accord, vous tenez debout. À Brumeval, au sud-ouest, la rivière coule à l'envers\u{a0}: va voir Tama, le meunier. Moi, je remonte vers l'est. On ira plus vite chacun de son côté.",
            "All right, you can stand your ground. In Brumeval, to the south-west, the river is running backwards: go and see Tama, the miller. I'm heading east. We'll be faster apart.",
            "De acuerdo, os tenéis en pie. En Brumeval, al suroeste, el río corre al revés: ve a ver a Tama, el molinero. Yo subo hacia el este. Iremos más rápido cada uno por su lado.",
        ],
    },
    // Tama and the river that runs backwards.
    Beat {
        goal: [
            "Va voir Tama, le meunier de Brumeval, au sud-ouest, avec une créature d'eau.",
            "Go and see Tama, the miller of Brumeval, to the south-west, with a water creature.",
            "Ve a ver a Tama, el molinero de Brumeval, al suroeste, con una criatura de agua.",
        ],
        ask: [
            "Regarde ma roue\u{a0}: elle tourne à l'envers, et l'eau remonte la pente\u{a0}! Les poissons n'y comprennent rien, et moi non plus. Il me faudrait une créature d'eau\u{a0}: elle sentira ce qui cloche.",
            "Look at my wheel: it is turning backwards, and the water is climbing the slope! The fish can't make sense of it, and neither can I. I need a water creature: it will feel what is wrong.",
            "Mira mi rueda: gira al revés, ¡y el agua sube la cuesta! Los peces no entienden nada, y yo tampoco. Necesitaría una criatura de agua: ella notará qué falla.",
        ],
        thanks: [
            "Elle a plongé droit vers la source, et la roue est repartie. Elle avait peur, tu as vu\u{a0}? Quelque chose tire sur l'eau, là-haut. Séréna étudie ces choses-là. Sa maison est sur la colline, à l'est. Prends ces baies.",
            "It dived straight for the spring, and the wheel is turning again. It was afraid, did you see? Something up there is pulling on the water. Séréna studies such things. Her house is on the hill, to the east. Take these berries.",
            "Se lanzó directa al manantial, y la rueda ha vuelto a girar. Tenía miedo, ¿lo viste? Algo tira del agua, allá arriba. Séréna estudia esas cosas. Su casa está en la colina, al este. Toma estas bayas.",
        ],
    },
    // Séréna and the lights of the lake.
    Beat {
        goal: [
            "Va voir le lac, puis Séréna, dans sa maison sur la colline, à l'est.",
            "See the lake, then Séréna, in her house on the hill, to the east.",
            "Ve al lago, y luego a ver a Séréna, en su casa de la colina, al este.",
        ],
        ask: [
            "Un symbole qui bat comme un cœur\u{a0}? Mes archives n'en disent rien, alors c'est sûrement une erreur. Va quand même au lac, au nord de la vallée, et raconte-moi ce que tu vois. Exactement ce que tu vois.",
            "A symbol that beats like a heart? My archives say nothing about it, so it is surely a mistake. Go to the lake all the same, north of the valley, and tell me what you see. Exactly what you see.",
            "¿Un símbolo que late como un corazón? Mis archivos no dicen nada de eso, así que será un error. Ve de todos modos al lago, al norte del valle, y cuéntame lo que veas. Exactamente lo que veas.",
        ],
        thanks: [
            "Des lumières sous l'eau, en ligne droite\u{a0}? Rien de vivant ne nage en ligne droite… Elles vont vers la grotte. J'y pars tout de suite. Rejoins-moi à l'entrée, et garde cette graine d'éveil.",
            "Lights under the water, in a straight line? Nothing alive swims in a straight line… They lead to the cave. I'm leaving right away. Meet me at the entrance, and keep this awakening seed.",
            "¿Luces bajo el agua, en línea recta? Nada vivo nada en línea recta… Van hacia la cueva. Salgo ahora mismo. Reúnete conmigo en la entrada, y guarda esta semilla del despertar.",
        ],
    },
    // The first creature of the Rupture, at the cave.
    Beat {
        goal: [
            "Rejoins Séréna à l'entrée de la grotte\u{a0}: une créature y souffre.",
            "Meet Séréna at the entrance of the cave: a creature is in pain there.",
            "Reúnete con Séréna en la entrada de la cueva: allí sufre una criatura.",
        ],
        ask: [
            "Reste derrière moi\u{a0}! Ce Lithor dormait sous la roche, et la lumière lui est passée à travers. Il ne nous en veut pas\u{a0}: il a mal. Épuise-le, doucement, avant qu'il ne se brise\u{a0}!",
            "Stay behind me! This Lithor was asleep under the rock, and the light went right through it. It bears us no grudge: it is in pain. Tire it out, gently, before it breaks!",
            "¡Quédate detrás de mí! Este Lithor dormía bajo la roca, y la luz lo atravesó. No tiene nada contra nosotros: le duele. ¡Cánsalo, con cuidado, antes de que se rompa!",
        ],
        thanks: [
            "C'est fini, il respire. Tu as vu sa forme changer\u{a0}? La Trame l'a fait grandir d'un seul coup. La rivière, le lac, la grotte\u{a0}: ce n'est pas un accident, c'est une ligne. Et elle continue au-delà de la vallée.",
            "It's over, it's breathing. Did you see its shape change? The Weave made it grow all at once. The river, the lake, the cave: this is no accident, it is a line. And it goes on beyond the valley.",
            "Ya pasó, respira. ¿Viste cómo cambiaba de forma? La Trama lo hizo crecer de golpe. El río, el lago, la cueva: no es un accidente, es una línea. Y sigue más allá del valle.",
        ],
    },
    // Maël and the old stone post.
    Beat {
        goal: [
            "Maël s'est arrêté près d'une borne ancienne, un peu à l'ouest de la maison de Séréna.",
            "Maël has stopped by an old beacon, a little west of Séréna's house.",
            "Maël se ha parado junto a un antiguo hito, un poco al oeste de la casa de Séréna.",
        ],
        ask: [
            "Encore toi. Séréna veut comprendre, toi tu veux soigner, et pendant ce temps la terre se fend. J'ai trouvé une borne ancienne, et je vais la rallumer. Essaie donc de m'en empêcher\u{a0}!",
            "You again. Séréna wants to understand, you want to heal, and meanwhile the land is splitting. I've found an old beacon, and I'm going to light it again. Just try and stop me!",
            "Tú otra vez. Séréna quiere entender, tú quieres curar, y mientras tanto la tierra se abre. He encontrado un antiguo hito, y voy a encenderlo. ¡Intenta impedírmelo!",
        ],
        thanks: [
            "… Elle s'est éteinte toute seule. Tu crois que j'ai eu tort\u{a0}? Peut-être. Mais au moins, j'ai essayé quelque chose. À Port-Koru, loin à l'ouest, le capitaine Rongo a vu la mer s'ouvrir. Vas-y. Moi, je continue ma route.",
            "… It went out by itself. You think I was wrong? Maybe. But at least I tried something. At Port-Koru, far to the west, Captain Rongo saw the sea open up. Go there. I'm going my own way.",
            "… Se ha apagado solo. ¿Crees que me equivoqué? Puede ser. Pero al menos intenté algo. En Port-Koru, lejos al oeste, el capitán Rongo vio abrirse el mar. Ve tú. Yo sigo mi camino.",
        ],
    },
    // Captain Rongo and the lost road.
    Beat {
        goal: [
            "Rejoins le capitaine Rongo à Port-Koru, loin à l'ouest (créature de tête niveau 12).",
            "Meet Captain Rongo at Port-Koru, far to the west (creature in front at level 12).",
            "Reúnete con el capitán Rongo en Port-Koru, lejos al oeste (criatura al frente nivel 12).",
        ],
        ask: [
            "Ho, moussaillon\u{a0}! La route du nord est coupée en trois, et les bêtes y sont à vif. Je ne laisse personne s'y perdre. Reviens quand ta créature de tête aura atteint le niveau 12.",
            "Ahoy, young sailor! The road north is broken in three, and the beasts there are on edge. I won't let anyone get lost on it. Come back when the creature in front of your team has reached level 12.",
            "¡Ah del barco, grumete! El camino del norte está partido en tres, y las bestias andan inquietas. No dejo que nadie se pierda allí. Vuelve cuando la criatura al frente de tu equipo llegue al nivel 12.",
        ],
        thanks: [
            "Voilà une équipe qui tient la mer\u{a0}! Avant, un chemin reliait Port-Koru à Pierrefeu. Il s'est effondré en une nuit, et depuis les troupeaux tournent en rond. Hine, la guérisseuse de Pierrefeu, les soigne un par un. Apporte-lui cette grande tisane.",
            "Now that is a seaworthy team! A road used to link Port-Koru and Pierrefeu. It collapsed in one night, and the herds have been going round in circles ever since. Hine, the healer of Pierrefeu, tends them one by one. Take her this great tea.",
            "¡Eso sí que es un equipo marinero! Antes, un camino unía Port-Koru con Pierrefeu. Se hundió en una noche, y desde entonces los rebaños dan vueltas. Hine, la curandera de Pierrefeu, los cura uno a uno. Llévale esta gran tisana.",
        ],
    },
    // Hine and the herds.
    Beat {
        goal: [
            "Va voir Hine à Pierrefeu, au nord, avec huit espèces amies dans ton carnet.",
            "Go and see Hine at Pierrefeu, to the north, with eight friendly species in your journal.",
            "Ve a ver a Hine en Pierrefeu, al norte, con ocho especies amigas en tu cuaderno.",
        ],
        ask: [
            "Ici, on dit qu'il faut enfermer les troupeaux. Au port, qu'il faut les chasser. Personne ne les connaît vraiment. Lie-toi d'amitié avec huit espèces différentes, et ta voix comptera.",
            "Here, they say the herds must be penned in. At the port, that they must be driven away. Nobody really knows them. Make friends with eight different species, and your voice will count.",
            "Aquí dicen que hay que encerrar a los rebaños. En el puerto, que hay que echarlos. Nadie los conoce de verdad. Haz amistad con ocho especies distintas, y tu voz contará.",
        ],
        thanks: [
            "Huit espèces, et elles te suivent sans corde ni cage. Alors tu peux comprendre. Reste encore un peu\u{a0}: le village doit décider quelque chose, et il ne sait pas comment.",
            "Eight species, and they follow you with no rope and no cage. Then you can understand. Stay a little longer: the village has something to decide, and does not know how.",
            "Ocho especies, y te siguen sin cuerda ni jaula. Entonces puedes entenderlo. Quédate un poco más: el pueblo tiene que decidir algo, y no sabe cómo.",
        ],
    },
    // The night of the great herd (a choice).
    Beat {
        goal: [
            "Hine a une question pour toi, à Pierrefeu.",
            "Hine has a question for you, at Pierrefeu.",
            "Hine tiene una pregunta para ti, en Pierrefeu.",
        ],
        ask: [
            "Cette nuit, le grand troupeau passera par ici. Il est affolé, et le village a peur. On peut veiller avec lui, barrer la vallée, ou lui ouvrir le passage. Chacun a de bonnes raisons. Toi, que ferais-tu\u{a0}?",
            "Tonight the great herd will come through here. It is panicked, and the village is afraid. We can sit up with it, bar the valley, or open the way. Everyone has good reasons. What would you do?",
            "Esta noche, el gran rebaño pasará por aquí. Está aterrado, y el pueblo tiene miedo. Podemos velar con él, cerrar el valle, o abrirle el paso. Cada cual tiene buenas razones. ¿Tú qué harías?",
        ],
        thanks: NONE,
    },
    // Maël and the empty cages.
    Beat {
        goal: [
            "Maël te barre la route, au sud de Pierrefeu\u{a0}: trois créatures, cette fois.",
            "Maël blocks your way, south of Pierrefeu: three creatures, this time.",
            "Maël te corta el paso, al sur de Pierrefeu: tres criaturas, esta vez.",
        ],
        ask: [
            "Sous Pierrefeu, j'ai trouvé une salle. Des dizaines de cages, sans barreaux\u{a0}: juste de la lumière, et des traces de griffes. Ne descends pas. Je ne plaisante pas. Il faudra me battre d'abord\u{a0}!",
            "Under Pierrefeu I found a hall. Dozens of cages with no bars: only light, and claw marks. Don't go down there. I'm not joking. You'll have to beat me first!",
            "Bajo Pierrefeu encontré una sala. Decenas de jaulas sin barrotes: solo luz, y marcas de garras. No bajes. No es broma. ¡Tendrás que vencerme primero!",
        ],
        thanks: [
            "Tu veux vraiment savoir\u{a0}? Ils branchaient des créatures sur la Trame. Comme des bougies. La Grande Rupture, ce n'était pas une catastrophe\u{a0}: c'était nous. Un vieux guide, Oran, vit sur la route du sommet. Je crois qu'il est au courant.",
            "You really want to know? They tied creatures to the Weave. Like candles. The Great Rupture was no disaster: it was us. An old guide, Oran, lives on the road to the summit. I think he knows.",
            "¿De verdad quieres saberlo? Conectaban criaturas a la Trama. Como velas. La Gran Ruptura no fue una catástrofe: fuimos nosotros. Un viejo guía, Oran, vive en el camino a la cumbre. Creo que él lo sabe.",
        ],
    },
    // Oran breaks his silence.
    Beat {
        goal: [
            "Va voir Oran, le vieux guide, sur la route du sommet, une fois que Koruval aura évolué.",
            "Go and see Oran, the old guide, on the road to the summit, once Koruval has evolved.",
            "Ve a ver a Oran, el viejo guía, en el camino a la cumbre, cuando Koruval haya evolucionado.",
        ],
        ask: [
            "Je sais qui marche à tes côtés. Mais cette créature se cache encore, même de toi. Quand Koruval aura changé de forme, reviens. Il y a des choses qu'on ne dit pas devant une plaie ouverte.",
            "I know who walks beside you. But that creature is still hiding, even from you. When Koruval has changed its form, come back. There are things one does not say in front of an open wound.",
            "Sé quién camina a tu lado. Pero esa criatura aún se esconde, incluso de ti. Cuando Koruval haya cambiado de forma, vuelve. Hay cosas que no se dicen ante una herida abierta.",
        ],
        thanks: [
            "Koruval a grandi. Alors voici\u{a0}: il y a trente ans, j'ai guidé une expédition jusqu'au cœur de la Trame. Nous l'avons rallumé, une nuit. Trois villages ont tremblé, et nous avons juré de nous taire. J'ai eu tort. Séréna fouille les ruines du sommet\u{a0}: dis-lui que je parlerai.",
            "Koruval has grown. Then here it is: thirty years ago, I guided an expedition to the heart of the Weave. We lit it again, for one night. Three villages shook, and we swore to keep quiet. I was wrong. Séréna is searching the ruins of the summit: tell her I will talk.",
            "Koruval ha crecido. Entonces, ahí va: hace treinta años guié una expedición hasta el corazón de la Trama. Lo encendimos, una noche. Tres pueblos temblaron, y juramos callar. Me equivoqué. Séréna excava las ruinas de la cumbre: dile que hablaré.",
        ],
    },
    // The guardian of the archives.
    Beat {
        goal: [
            "Rejoins Séréna dans les ruines du sommet.",
            "Meet Séréna in the ruins of the summit.",
            "Reúnete con Séréna en las ruinas de la cumbre.",
        ],
        ask: [
            "Oran dit vrai, et mes archives disent le contraire\u{a0}: «\u{a0}une crue, aucune victime\u{a0}». Elles mentaient, et moi je les recopiais. Attention\u{a0}! Celui qui les garde se réveille. Il faut l'apaiser\u{a0}!",
            "Oran is telling the truth, and my archives say the opposite: “a flood, no victims”. They lied, and I copied them out. Look out! The one who guards them is waking. We must calm it!",
            "Oran dice la verdad, y mis archivos dicen lo contrario: «una crecida, ninguna víctima». Mentían, y yo los copiaba. ¡Cuidado! El que los guarda se despierta. ¡Hay que calmarlo!",
        ],
        thanks: [
            "Il s'est couché, et il nous laisse lire. Les dernières lignes sont d'une main que je connais\u{a0}: le Conservateur, celui qui m'a tout appris. Il était de l'expédition. Il t'attend aux falaises.",
            "It has lain down, and it is letting us read. The last lines are in a hand I know: the Curator, who taught me everything. He was part of the expedition. He is waiting for you at the cliffs.",
            "Se ha tumbado, y nos deja leer. Las últimas líneas son de una mano que conozco: el Conservador, el que me lo enseñó todo. Estaba en la expedición. Te espera en los acantilados.",
        ],
    },
    // The Curator's reasons (a choice).
    Beat {
        goal: [
            "Le Conservateur t'attend aux falaises.",
            "The Curator is waiting for you at the cliffs.",
            "El Conservador te espera en los acantilados.",
        ],
        ask: [
            "J'ai perdu mon frère, cette nuit-là. Depuis, j'écoute la Trame, et elle recommence à gronder. Un seul réseau, une seule main pour le tenir, et plus personne ne tremble\u{a0}: voilà ce que je veux. Ces archives peuvent m'y aider, ou tout perdre. Qu'en fais-tu\u{a0}?",
            "I lost my brother that night. I have been listening to the Weave ever since, and it is starting to growl again. One network, one hand to hold it, and nobody trembles any more: that is what I want. These archives can help me, or ruin everything. What will you do with them?",
            "Aquella noche perdí a mi hermano. Desde entonces escucho la Trama, y vuelve a gruñir. Una sola red, una sola mano que la sujete, y que nadie más tiemble: eso es lo que quiero. Estos archivos pueden ayudarme, o echarlo todo a perder. ¿Qué haces con ellos?",
        ],
        thanks: NONE,
    },
    // Maël on the wrong side.
    Beat {
        goal: [
            "Maël garde une borne allumée, en contrebas de la cabane d'Oran.",
            "Maël is guarding a lit beacon, just below Oran's hut.",
            "Maël vigila un hito encendido, justo debajo de la cabaña de Oran.",
        ],
        ask: [
            "J'ai rejoint le Conservateur. Ne me regarde pas comme ça\u{a0}! Lui, au moins, il agit. Il allume toutes les bornes ce soir, et je garde celle-ci. Avec tout ce que j'ai. Viens\u{a0}!",
            "I've joined the Curator. Don't look at me like that! At least he does something. He is lighting every beacon tonight, and I'm guarding this one. With everything I've got. Come on!",
            "Me he unido al Conservador. ¡No me mires así! Él, al menos, actúa. Esta noche enciende todos los hitos, y yo guardo este. Con todo lo que tengo. ¡Ven!",
        ],
        thanks: [
            "Arrête… Regarde Cendril. Depuis que la borne est allumée, plus rien ne répond à ce nom. Ça obéit, c'est tout. Ce n'est pas ce que je voulais. Éteignons celle-ci, et rentrons au campement. Mamie saura quoi faire.",
            "Stop… Look at Cendril. Since the beacon was lit, nothing answers to that name any more. It obeys, that's all. This isn't what I wanted. Let's put this one out and go back to the camp. Grandma will know what to do.",
            "Para… Mira a Cendril. Desde que el hito se encendió, ya nada responde a ese nombre. Obedece, y nada más. Esto no es lo que yo quería. Apaguemos este, y volvamos al campamento. La abuela sabrá qué hacer.",
        ],
    },
    // Three villages at once (a choice).
    Beat {
        goal: [
            "Mamie Aroha réunit tout le monde au campement.",
            "Grandma Aroha is gathering everyone at the camp.",
            "La abuela Aroha reúne a todos en el campamento.",
        ],
        ask: [
            "Les bornes se sont allumées partout à la fois. Brumeval est sous l'eau, la tempête est sur Port-Koru, et Pierrefeu gèle. Nous ne pouvons pas être partout. Maël part avec toi\u{a0}: où allez-vous d'abord\u{a0}?",
            "The beacons lit up everywhere at once. Brumeval is under water, the storm is over Port-Koru, and Pierrefeu is freezing. We cannot be everywhere. Maël is going with you: where will you go first?",
            "Los hitos se han encendido en todas partes a la vez. Brumeval está bajo el agua, la tormenta está sobre Port-Koru, y Pierrefeu se hiela. No podemos estar en todas partes. Maël va contigo: ¿adónde vais primero?",
        ],
        thanks: NONE,
    },
    // The village you chose.
    Beat {
        goal: [
            "Rejoins Maël au village que tu as choisi d'aider.",
            "Meet Maël at the village you chose to help.",
            "Reúnete con Maël en el pueblo que elegiste ayudar.",
        ],
        ask: [
            "La borne tient cette bête par la Trame, et elle la secoue dans tous les sens. Si on casse la borne, la bête meurt avec. On l'épuise ensemble, toi et moi, jusqu'à ce que le lien lâche\u{a0}!",
            "The beacon holds that beast by the Weave, and it is shaking it to pieces. If we break the beacon, the beast dies with it. We tire it out together, you and me, until the bond gives way!",
            "El hito sujeta a esa bestia por la Trama, y la sacude por todas partes. Si rompemos el hito, la bestia muere con él. ¡La cansamos juntos, tú y yo, hasta que el lazo ceda!",
        ],
        thanks: [
            "Le lien a lâché\u{a0}! Tout le village est dehors pour la voir partir. Les deux autres ont tenu, mais de justesse, et grâce aux bornes du Conservateur. Je ne sais plus quoi en penser. Séréna veut te montrer quelque chose, chez elle.",
            "The bond gave way! The whole village is outside to watch it leave. The other two held, but only just, and thanks to the Curator's beacons. I don't know what to think any more. Séréna wants to show you something, at her house.",
            "¡El lazo ha cedido! Todo el pueblo ha salido a verla marcharse. Los otros dos aguantaron, pero por poco, y gracias a los hitos del Conservador. Ya no sé qué pensar. Séréna quiere enseñarte algo, en su casa.",
        ],
    },
    // What sleeps in the beacon (a choice).
    Beat {
        goal: [
            "Séréna a ouvert une borne\u{a0}: va la voir chez elle, sur la colline.",
            "Séréna has opened a beacon: go and see her at home, on the hill.",
            "Séréna ha abierto un hito: ve a verla a su casa, en la colina.",
        ],
        ask: [
            "J'ai ouvert une borne. Dedans, il n'y a pas de machine\u{a0}: juste un lien, vers une créature endormie. Voilà ce qui a sauvé les deux autres villages. Celle-ci dépend de nous, maintenant. Qu'est-ce qu'on fait\u{a0}?",
            "I opened a beacon. There is no machine inside: only a bond, to a sleeping creature. That is what saved the other two villages. This one depends on us now. What do we do?",
            "He abierto un hito. Dentro no hay ninguna máquina: solo un lazo, con una criatura dormida. Eso es lo que salvó a los otros dos pueblos. Esta depende ahora de nosotros. ¿Qué hacemos?",
        ],
        thanks: NONE,
    },
    // The allies at the foot of the Great Koru.
    Beat {
        goal: [
            "Oran t'attend au pied du Grand Koru.",
            "Oran is waiting for you at the foot of the Great Koru.",
            "Oran te espera al pie del Gran Koru.",
        ],
        ask: NONE,
        thanks: [
            "C'est ici que tout descend\u{a0}: sous le Grand Koru bat le cœur de la Trame. J'en connais le chemin, je l'ai ouvert une fois. Regarde qui est venu t'attendre. À l'époque, je suis descendu sans prévenir personne. Pas toi.",
            "This is where everything leads: the heart of the Weave beats beneath the Great Koru. I know the way, I opened it once. Look who has come to wait for you. Back then, I went down without telling anyone. Not you.",
            "Aquí es adonde baja todo: bajo el Gran Koru late el corazón de la Trama. Conozco el camino, lo abrí una vez. Mira quién ha venido a esperarte. Entonces bajé sin avisar a nadie. Tú no.",
        ],
    },
    // The Curator, above the heart.
    Beat {
        goal: [
            "Le Conservateur t'attend au-dessus du cœur de la Trame, au pied du Grand Koru.",
            "The Curator is waiting above the heart of the Weave, at the foot of the Great Koru.",
            "El Conservador te espera sobre el corazón de la Trama, al pie del Gran Koru.",
        ],
        ask: [
            "Tu marches sur le cœur. Si je le tiens, plus personne ne perdra son frère. Si je le lâche, tout peut recommencer. Je ne te hais pas. Mais je ne peux pas te laisser passer.",
            "You are standing on the heart. If I hold it, nobody will ever lose a brother again. If I let go, it can all begin again. I do not hate you. But I cannot let you pass.",
            "Estás pisando el corazón. Si lo sujeto, nadie más perderá a su hermano. Si lo suelto, todo puede volver a empezar. No te odio. Pero no puedo dejarte pasar.",
        ],
        thanks: [
            "Ils se sont arrêtés. Je leur ai ordonné de se relever, et ils me regardent… Ils ont peur de moi. Depuis quand\u{a0}? Recule\u{a0}! Le cœur ne m'écoute plus\u{a0}!",
            "They have stopped. I ordered them to get up, and they are looking at me… They are afraid of me. Since when? Get back! The heart no longer listens to me!",
            "Se han parado. Les ordené levantarse, y me miran… Me tienen miedo. ¿Desde cuándo? ¡Atrás! ¡El corazón ya no me escucha!",
        ],
    },
    // The Great Rupture itself.
    Beat {
        goal: [
            "Quelque chose remonte du cœur de la Trame. Maël t'attend au pied du Grand Koru.",
            "Something is rising from the heart of the Weave. Maël is waiting at the foot of the Great Koru.",
            "Algo sube del corazón de la Trama. Maël te espera al pie del Gran Koru.",
        ],
        ask: [
            "C'est ça, la Grande Rupture\u{a0}? Avec des crocs\u{a0}? Tout ce que la Trame a enduré, d'un seul bloc… Je ne pars pas devant, cette fois. Côte à côte. On y va\u{a0}!",
            "So that's the Great Rupture? With fangs? Everything the Weave has endured, all in one… I'm not running ahead this time. Side by side. Let's go!",
            "¿Eso es la Gran Ruptura? ¿Con colmillos? Todo lo que la Trama ha soportado, de una pieza… Esta vez no voy delante. Codo con codo. ¡Vamos!",
        ],
        thanks: [
            "Ça ne voulait pas nous détruire. Ça voulait que ça s'arrête… Regarde Koruval\u{a0}: sa marque et le cœur battent ensemble. Ils attendent quelque chose de toi. Va voir Mamie.",
            "It didn't want to destroy us. It wanted it to stop… Look at Koruval: its mark and the heart are beating together. They are waiting for something from you. Go and see Grandma.",
            "No quería destruirnos. Quería que parara… Mira a Koruval: su marca y el corazón laten juntos. Esperan algo de ti. Ve a ver a la abuela.",
        ],
    },
    // What the Weave becomes (the last choice).
    Beat {
        goal: [
            "Retourne voir Mamie Aroha au campement\u{a0}: la Trame attend ta décision.",
            "Go back to Grandma Aroha at the camp: the Weave is waiting for your decision.",
            "Vuelve con la abuela Aroha al campamento: la Trama espera tu decisión.",
        ],
        ask: [
            "Le cœur est ouvert, et il écoute. Personne ne décidera à ta place. Ce que tu as fait en chemin t'a ouvert des portes, et en a laissé d'autres fermées. Que doit devenir la Trame\u{a0}?",
            "The heart is open, and it is listening. Nobody will decide for you. What you did along the way has opened some doors, and left others closed. What should the Weave become?",
            "El corazón está abierto, y escucha. Nadie decidirá por ti. Lo que hiciste por el camino te abrió unas puertas, y dejó otras cerradas. ¿Qué debe ser la Trama?",
        ],
        thanks: NONE,
    },
];

/// The story over, for the banner.
pub(crate) const OVER: T3 = [
    "Tu connais la vraie histoire du Grand Koru. Le monde est à toi.",
    "You know the true story of the Great Koru. The world is yours.",
    "Ya conoces la verdadera historia del Gran Koru. El mundo es tuyo.",
];

/// The choices, in the order of the numbers of [`crate::story::Need::Choice`]; the answers
/// follow the three paths (shared resonance, guardianship, release), but for the village
/// to help first (Brumeval, Port-Koru, Pierrefeu).
pub(crate) const CHOICES: [[Way; 3]; 6] = [
    [
        Way {
            label: ["Respirer avec elle", "Breathe with it", "Respirar con ella"],
            weighed: [
                "Partager sa peine, à son rythme. C'est la voie de la Résonance.",
                "Share its pain, at its own pace. This is the way of Resonance.",
                "Compartir su dolor, a su ritmo. Es la vía de la Resonancia.",
            ],
            chosen: [
                "Tu t'assieds, et tu respires avec elle. Un souffle, puis deux. La lueur se cale sur les vôtres, et Koruval pose la tête sur ton genou.",
                "You sit down and breathe with it. One breath, then two. The glow falls in with yours, and Koruval lays its head on your knee.",
                "Te sientas y respiras con ella. Un aliento, luego dos. El resplandor se acompasa con los vuestros, y Koruval apoya la cabeza en tu rodilla.",
            ],
        },
        Way {
            label: ["Panser sa plaie", "Bandage its wound", "Vendar su herida"],
            weighed: [
                "La soigner tout de suite, même malgré elle. C'est la voie du Gardiennage.",
                "Treat it at once, even against its will. This is the way of Guardianship.",
                "Curarla enseguida, incluso a su pesar. Es la vía de la Custodia.",
            ],
            chosen: [
                "Tu serres un bandage autour de son flanc. Koruval gronde, puis laisse faire. La fente se referme un peu, et tu ne la quittes pas des yeux.",
                "You wrap a bandage tight around its side. Koruval growls, then lets you. The split closes a little, and you do not take your eyes off it.",
                "Aprietas un vendaje alrededor de su costado. Koruval gruñe, y luego te deja hacer. La grieta se cierra un poco, y no le quitas los ojos de encima.",
            ],
        },
        Way {
            label: [
                "Reculer et attendre",
                "Step back and wait",
                "Apartarse y esperar",
            ],
            weighed: [
                "Lui laisser le choix de venir. C'est la voie de la Libération.",
                "Let it choose to come. This is the way of Release.",
                "Dejar que elija venir. Es la vía de la Liberación.",
            ],
            chosen: [
                "Tu poses une baie, tu recules, et tu attends. Longtemps. Rien n'empêche Koruval de partir. La baie disparaît, puis un museau vient se poser dans ta main.",
                "You put down a berry, step back, and wait. A long time. Nothing keeps Koruval from leaving. The berry disappears, then a muzzle comes to rest in your hand.",
                "Dejas una baya, te apartas y esperas. Mucho rato. Nada impide a Koruval marcharse. La baya desaparece, y luego un hocico se posa en tu mano.",
            ],
        },
    ],
    [
        Way {
            label: [
                "Veiller avec le troupeau",
                "Sit up with the herd",
                "Velar con el rebaño",
            ],
            weighed: [
                "Le village et le troupeau passeront la nuit côte à côte. Il faudra du monde, et du courage. C'est la voie de la Résonance.",
                "The village and the herd will spend the night side by side. It will take many people, and courage. This is the way of Resonance.",
                "El pueblo y el rebaño pasarán la noche juntos. Hará falta gente, y valor. Es la vía de la Resonancia.",
            ],
            chosen: [
                "Regarde-les\u{a0}: les enfants se sont endormis contre les bêtes. Je n'aurais pas cru ça possible. À la prochaine lune, nous recommencerons, avec ceux du port.",
                "Look at them: the children have fallen asleep against the beasts. I would not have thought it possible. At the next moon we will do it again, with the people of the port.",
                "Míralos: los niños se han dormido apoyados en las bestias. No lo habría creído posible. En la próxima luna lo haremos otra vez, con los del puerto.",
            ],
        },
        Way {
            label: ["Barrer la vallée", "Bar the valley", "Cerrar el valle"],
            weighed: [
                "Des barrières, et un tour de garde. Personne ne sera blessé, mais le troupeau ne passera pas. C'est la voie du Gardiennage.",
                "Fences, and people on watch. Nobody will be hurt, but the herd will not get through. This is the way of Guardianship.",
                "Vallas, y turnos de guardia. Nadie saldrá herido, pero el rebaño no pasará. Es la vía de la Custodia.",
            ],
            chosen: [
                "Les barrières ont tenu, et personne n'est blessé. Mais tu les as entendus appeler, toute la nuit, de l'autre côté\u{a0}? Il faudra bien leur rouvrir un jour.",
                "The fences held, and nobody is hurt. But did you hear them calling, all night long, on the other side? We will have to open up for them one day.",
                "Las vallas aguantaron, y nadie está herido. Pero ¿los oíste llamar, toda la noche, al otro lado? Algún día habrá que abrirles.",
            ],
        },
        Way {
            label: ["Ouvrir le passage", "Open the way", "Abrir el paso"],
            weighed: [
                "On ouvre tout, et on s'écarte. Le troupeau choisira sa route, et des champs seront perdus. C'est la voie de la Libération.",
                "We open everything and step aside. The herd will choose its road, and fields will be lost. This is the way of Release.",
                "Lo abrimos todo y nos apartamos. El rebaño elegirá su ruta, y se perderán campos. Es la vía de la Liberación.",
            ],
            chosen: [
                "Ils sont passés comme un orage, et au matin la vallée était vide. Nous replanterons. Eux, ils savent de nouveau où aller.",
                "They came through like a storm, and in the morning the valley was empty. We will replant. They know where to go again.",
                "Pasaron como una tormenta, y por la mañana el valle estaba vacío. Volveremos a plantar. Ellos ya saben otra vez adónde ir.",
            ],
        },
    ],
    [
        Way {
            label: [
                "Les lire à tous les villages",
                "Read them to every village",
                "Leerlos en todos los pueblos",
            ],
            weighed: [
                "Tout le monde saura, et chacun devra en porter une part. C'est la voie de la Résonance.",
                "Everyone will know, and each will have to carry a share of it. This is the way of Resonance.",
                "Todos lo sabrán, y cada cual tendrá que cargar con una parte. Es la vía de la Resonancia.",
            ],
            chosen: [
                "Tu donnes à des gens qui ont peur une raison d'avoir peur. J'espère que tu as raison, et moi tort. Mais je n'attendrai pas de le savoir.",
                "You are giving frightened people a reason to be frightened. I hope you are right, and I am wrong. But I will not wait to find out.",
                "Das a gente asustada un motivo para asustarse. Espero que tengas razón, y que yo me equivoque. Pero no esperaré a saberlo.",
            ],
        },
        Way {
            label: ["Les lui confier", "Entrust them to him", "Confiárselos"],
            weighed: [
                "Il saura prévenir la prochaine secousse. Mais lui seul décidera. C'est la voie du Gardiennage.",
                "He will know how to prevent the next tremor. But he alone will decide. This is the way of Guardianship.",
                "Sabrá evitar el próximo temblor. Pero solo él decidirá. Es la vía de la Custodia.",
            ],
            chosen: [
                "Merci. Je ferai ce qu'il faut, et je ne dormirai pas plus qu'avant. Ne me juge pas trop vite, quand les bornes s'allumeront.",
                "Thank you. I will do what must be done, and I will sleep no better than before. Do not judge me too quickly when the beacons light up.",
                "Gracias. Haré lo que haga falta, y no dormiré más que antes. No me juzgues demasiado pronto, cuando se enciendan los hitos.",
            ],
        },
        Way {
            label: [
                "Les rendre à la pierre",
                "Give them back to the stone",
                "Devolverlos a la piedra",
            ],
            weighed: [
                "Plus personne n'apprendra à rallumer les bornes. Ni à les réparer. C'est la voie de la Libération.",
                "Nobody will learn to light the beacons again. Nor to mend them. This is the way of Release.",
                "Nadie aprenderá a volver a encender los hitos. Ni a repararlos. Es la vía de la Liberación.",
            ],
            chosen: [
                "Des siècles de savoir, rendus à la poussière… Il me reste ma mémoire. Elle suffira pour allumer les bornes.",
                "Centuries of knowledge, given back to the dust… I still have my memory. It will be enough to light the beacons.",
                "Siglos de saber, devueltos al polvo… Me queda la memoria. Bastará para encender los hitos.",
            ],
        },
    ],
    [
        Way {
            label: [
                "Brumeval, sous l'eau",
                "Brumeval, under water",
                "Brumeval, bajo el agua",
            ],
            weighed: [
                "Tama et les siens d'abord. Port-Koru et Pierrefeu devront tenir sans toi.",
                "Tama and his people first. Port-Koru and Pierrefeu will have to hold without you.",
                "Tama y los suyos primero. Port-Koru y Pierrefeu tendrán que aguantar sin ti.",
            ],
            chosen: [
                "Brumeval, alors. Maël est déjà en route. J'envoie des couvertures aux deux autres. Ce que tu ne peux pas faire, d'autres le feront\u{a0}: ne le porte pas en plus du reste.",
                "Brumeval, then. Maël is already on his way. I'm sending blankets to the other two. What you cannot do, others will: don't carry it on top of everything else.",
                "Brumeval, entonces. Maël ya va de camino. Mando mantas a los otros dos. Lo que tú no puedas hacer, lo harán otros: no cargues también con eso.",
            ],
        },
        Way {
            label: [
                "Port-Koru, dans la tempête",
                "Port-Koru, in the storm",
                "Port-Koru, en la tormenta",
            ],
            weighed: [
                "Le capitaine Rongo et le port d'abord. Brumeval et Pierrefeu devront tenir sans toi.",
                "Captain Rongo and the port first. Brumeval and Pierrefeu will have to hold without you.",
                "El capitán Rongo y el puerto primero. Brumeval y Pierrefeu tendrán que aguantar sin ti.",
            ],
            chosen: [
                "Port-Koru, alors. Maël est déjà en route. J'envoie des couvertures aux deux autres. Ce que tu ne peux pas faire, d'autres le feront\u{a0}: ne le porte pas en plus du reste.",
                "Port-Koru, then. Maël is already on his way. I'm sending blankets to the other two. What you cannot do, others will: don't carry it on top of everything else.",
                "Port-Koru, entonces. Maël ya va de camino. Mando mantas a los otros dos. Lo que tú no puedas hacer, lo harán otros: no cargues también con eso.",
            ],
        },
        Way {
            label: [
                "Pierrefeu, qui gèle",
                "Pierrefeu, freezing over",
                "Pierrefeu, que se hiela",
            ],
            weighed: [
                "Hine et ses malades d'abord. Brumeval et Port-Koru devront tenir sans toi.",
                "Hine and her patients first. Brumeval and Port-Koru will have to hold without you.",
                "Hine y sus enfermos primero. Brumeval y Port-Koru tendrán que aguantar sin ti.",
            ],
            chosen: [
                "Pierrefeu, alors. Maël est déjà en route. J'envoie des couvertures aux deux autres. Ce que tu ne peux pas faire, d'autres le feront\u{a0}: ne le porte pas en plus du reste.",
                "Pierrefeu, then. Maël is already on his way. I'm sending blankets to the other two. What you cannot do, others will: don't carry it on top of everything else.",
                "Pierrefeu, entonces. Maël ya va de camino. Mando mantas a los otros dos. Lo que tú no puedas hacer, lo harán otros: no cargues también con eso.",
            ],
        },
    ],
    [
        Way {
            label: [
                "La porter tous ensemble",
                "Carry it all together",
                "Llevarla entre todos",
            ],
            weighed: [
                "Des volontaires, bêtes et gens, se relaieront pour porter le lien. Personne n'y sera forcé. C'est la voie de la Résonance.",
                "Volunteers, beasts and people, will take turns carrying the bond. Nobody will be forced. This is the way of Resonance.",
                "Voluntarios, bestias y personas, se turnarán para llevar el lazo. Nadie estará obligado. Es la vía de la Resonancia.",
            ],
            chosen: [
                "Des gens de partout, et onze créatures venues sans qu'on les appelle… Le lien tient, et plus personne ne dort dedans. Je n'ai rien lu de pareil, nulle part.",
                "People from everywhere, and eleven creatures who came without being called… The bond holds, and nobody is asleep inside it any more. I have never read anything like it.",
                "Gente de todas partes, y once criaturas que vinieron sin que las llamaran… El lazo aguanta, y ya nadie duerme dentro. No he leído nada parecido, en ningún sitio.",
            ],
        },
        Way {
            label: [
                "La garder, sous surveillance",
                "Keep it, under watch",
                "Conservarla, bajo vigilancia",
            ],
            weighed: [
                "Un lien léger, surveillé jour et nuit. La créature dormira encore, et les villages seront à l'abri. C'est la voie du Gardiennage.",
                "A light bond, watched day and night. The creature will sleep on, and the villages will be safe. This is the way of Guardianship.",
                "Un lazo ligero, vigilado día y noche. La criatura seguirá durmiendo, y los pueblos estarán a salvo. Es la vía de la Custodia.",
            ],
            chosen: [
                "Je noterai chaque battement. Si le sien faiblit, j'arrête tout, promis. C'est le mieux que je sache faire. Je voudrais que ce soit assez.",
                "I will write down every beat. If its own weakens, I stop everything, I promise. It is the best I know how to do. I wish it were enough.",
                "Anotaré cada latido. Si el suyo flaquea, lo paro todo, lo prometo. Es lo mejor que sé hacer. Ojalá sea suficiente.",
            ],
        },
        Way {
            label: [
                "L'éteindre pour toujours",
                "Put it out for ever",
                "Apagarlo para siempre",
            ],
            weighed: [
                "La créature se réveillera. À la prochaine secousse, il faudra tenir sans elle. C'est la voie de la Libération.",
                "The creature will wake up. At the next tremor, we will have to hold without it. This is the way of Release.",
                "La criatura despertará. En el próximo temblor, habrá que aguantar sin ella. Es la vía de la Liberación.",
            ],
            chosen: [
                "Elle a ouvert les yeux, et elle est partie sans se retourner. J'ai pleuré, je crois. Rien de tout ça n'était dans mes livres.",
                "It opened its eyes, and left without looking back. I cried, I think. None of this was in my books.",
                "Abrió los ojos, y se fue sin mirar atrás. Creo que lloré. Nada de esto estaba en mis libros.",
            ],
        },
    ],
    [
        Way {
            label: [
                "Résonance partagée",
                "Shared Resonance",
                "Resonancia compartida",
            ],
            weighed: [
                "La Trame renaît, portée par tous et tenue par personne. Il faudra se parler, toujours.",
                "The Weave is reborn, carried by all and held by no one. People will have to keep talking to each other, always.",
                "La Trama renace, llevada por todos y sujetada por nadie. Habrá que hablarse, siempre.",
            ],
            chosen: [
                "Écoute… Ça ne vient plus d'un seul endroit. La rivière répond à la mer, les troupeaux répondent aux villages, et Koruval te répond. Vois\u{a0}: la fougère se déroule, et personne ne la tient. Merci à toi.",
                "Listen… It no longer comes from one place. The river answers the sea, the herds answer the villages, and Koruval answers you. See: the fern is unfurling, and nobody is holding it. Thank you.",
                "Escucha… Ya no viene de un solo lugar. El río responde al mar, los rebaños responden a los pueblos, y Koruval te responde a ti. Mira: el helecho se despliega, y nadie lo sujeta. Gracias a ti.",
            ],
        },
        Way {
            label: ["Gardiennage", "Guardianship", "Custodia"],
            weighed: [
                "Un contrôle léger demeure, pour prévenir les catastrophes. Il a un prix, et quelqu'un devra toujours veiller.",
                "A light control remains, to prevent disasters. It has a price, and someone will always have to keep watch.",
                "Queda un control ligero, para evitar catástrofes. Tiene un precio, y alguien tendrá que velar siempre.",
            ],
            chosen: [
                "Le cœur bat lentement, comme quelqu'un qui dort bien. Nous veillerons à tour de rôle, et chaque année nous redemanderons si c'est encore juste. Vois\u{a0}: la fougère se déroule. Merci à toi.",
                "The heart beats slowly, like someone sleeping well. We will keep watch in turn, and every year we will ask again whether it is still right. See: the fern is unfurling. Thank you.",
                "El corazón late despacio, como quien duerme bien. Velaremos por turnos, y cada año volveremos a preguntar si aún es justo. Mira: el helecho se despliega. Gracias a ti.",
            ],
        },
        Way {
            label: ["Libération", "Release", "Liberación"],
            weighed: [
                "La Trame retourne à ses cycles. Rien n'est promis\u{a0}: les premières années seront rudes.",
                "The Weave returns to its own cycles. Nothing is promised: the first years will be hard.",
                "La Trama vuelve a sus ciclos. Nada está prometido: los primeros años serán duros.",
            ],
            chosen: [
                "Voilà. Il n'y a plus un cœur\u{a0}: il y en a mille. Cette nuit, la terre bougera encore un peu, et demain nous réparerons. Vois\u{a0}: la fougère se déroule toute seule. Merci à toi.",
                "There. There is no longer one heart: there are a thousand. Tonight the land will still move a little, and tomorrow we will mend things. See: the fern is unfurling all by itself. Thank you.",
                "Ya está. Ya no hay un corazón: hay mil. Esta noche la tierra se moverá un poco más, y mañana repararemos. Mira: el helecho se despliega solo. Gracias a ti.",
            ],
        },
    ],
];

// The prologue: what happens, and what to do.
pub(crate) const WAKE: T3 = [
    "Un grondement te réveille au campement\u{a0}: le sol vient de trembler. Au pied du Grand Koru, la vieille fougère, une lueur bat comme un cœur.",
    "A rumble wakes you at the camp: the ground has just shaken. At the foot of the Great Koru, the old fern, a glow is beating like a heart.",
    "Un estruendo te despierta en el campamento: el suelo acaba de temblar. Al pie del Gran Koru, el viejo helecho, un resplandor late como un corazón.",
];
pub(crate) const FOUND: T3 = [
    "Une créature est couchée contre la fougère. Son flanc est fendu, et la fente luit au même rythme qu'un symbole gravé dans la pierre. Dessous, un nom\u{a0}: Koruval. Elle montre les crocs. Puis elle te regarde, et attend.",
    "A creature is lying against the fern. Its side is split open, and the split glows in time with a symbol carved in the stone. Beneath it, a name: Koruval. It bares its fangs. Then it looks at you, and waits.",
    "Una criatura yace contra el helecho. Tiene el costado abierto, y la grieta brilla al mismo ritmo que un símbolo grabado en la piedra. Debajo, un nombre: Koruval. Enseña los colmillos. Luego te mira, y espera.",
];
pub(crate) const SIGN: T3 = [
    "Sous ta main, le symbole s'allume. Le sol tremble, le ruisseau remonte sa pente, les oiseaux se taisent. Puis tout retombe. Koruval se serre contre toi. Quelqu'un accourt.",
    "Under your hand, the symbol lights up. The ground shakes, the stream climbs its slope, the birds fall silent. Then everything settles. Koruval presses against you. Someone comes running.",
    "Bajo tu mano, el símbolo se enciende. El suelo tiembla, el arroyo sube su cuesta, los pájaros callan. Luego todo se calma. Koruval se aprieta contra ti. Alguien viene corriendo.",
];
pub(crate) const GOAL_GLOW: T3 = [
    "Une lueur bat au pied du Grand Koru, à quelques pas\u{a0}: approche-toi.",
    "A glow is beating at the foot of the Great Koru, a few steps away: come closer.",
    "Un resplandor late al pie del Gran Koru, a unos pasos: acércate.",
];
pub(crate) const GOAL_CARE: T3 = [
    "Une créature est blessée. Comment veux-tu l'aider\u{a0}?",
    "A creature is wounded. How do you want to help it?",
    "Una criatura está herida. ¿Cómo quieres ayudarla?",
];
pub(crate) const GOAL_SIGN: T3 = [
    "Koruval tient debout et fixe le symbole gravé dans la pierre\u{a0}: touche-le.",
    "Koruval is standing, staring at the symbol carved in the stone: touch it.",
    "Koruval está en pie y mira fijamente el símbolo grabado en la piedra: tócalo.",
];

/// What Koruval does as a chapter begins (its number), when it travels with the player.
pub(crate) const COMPANION: [(u8, T3); 8] = [
    (
        3,
        [
            "Koruval trempe une patte dans la rivière. Un instant, la marque sur son flanc s'éteint.",
            "Koruval dips a paw in the river. For a moment, the mark on its side goes out.",
            "Koruval moja una pata en el río. Por un instante, la marca de su costado se apaga.",
        ],
    ),
    (
        5,
        [
            "Koruval pose le front contre la roche encore chaude. Sa marque bat plus lentement.",
            "Koruval rests its brow against the rock, still warm. Its mark beats more slowly.",
            "Koruval apoya la frente en la roca, aún caliente. Su marca late más despacio.",
        ],
    ),
    (
        10,
        [
            "Koruval refuse d'approcher de l'escalier, tremble, et se serre contre ta jambe.",
            "Koruval will not go near the stairs, trembles, and presses against your leg.",
            "Koruval no quiere acercarse a la escalera, tiembla, y se aprieta contra tu pierna.",
        ],
    ),
    (
        11,
        [
            "Koruval connaît la voix d'Oran, le fixe longtemps, puis s'assied entre vous deux.",
            "Koruval knows Oran's voice, stares at him for a long time, then sits down between the two of you.",
            "Koruval conoce la voz de Oran, lo mira largo rato, y luego se sienta entre los dos.",
        ],
    ),
    (
        13,
        [
            "Koruval n'a pas quitté le Conservateur des yeux. Pas un grondement\u{a0}: un souvenir.",
            "Koruval has not taken its eyes off the Curator. Not a growl: a memory.",
            "Koruval no le ha quitado los ojos de encima al Conservador. Ni un gruñido: un recuerdo.",
        ],
    ),
    (
        14,
        [
            "Koruval pousse Maël du museau. Il éclate de rire, et s'essuie les yeux.",
            "Koruval nudges Maël with its muzzle. He bursts out laughing, and wipes his eyes.",
            "Koruval empuja a Maël con el hocico. Él se echa a reír, y se seca los ojos.",
        ],
    ),
    (
        19,
        [
            "Koruval se place devant toi, tremble, et ne recule pas.",
            "Koruval steps in front of you, trembles, and does not back away.",
            "Koruval se pone delante de ti, tiembla, y no retrocede.",
        ],
    ),
    (
        21,
        [
            "Koruval pose la tête sur ton genou, comme au premier jour. Sa marque ne luit plus\u{a0}: c'est une cicatrice.",
            "Koruval lays its head on your knee, as on the first day. Its mark no longer glows: it is a scar.",
            "Koruval apoya la cabeza en tu rodilla, como el primer día. Su marca ya no brilla: es una cicatriz.",
        ],
    ),
];

/// The people who come to help at the foot of the Great Koru, in the order of the villages
/// of the choice.
pub(crate) const ALLIES: [(Speaker, T3); 3] = [
    (
        Speaker::Tama,
        [
            "Tama arrive en courant, les bras pleins de pain et de tisane\u{a0}: «\u{a0}Pour la route\u{a0}!\u{a0}»",
            "Tama comes running, his arms full of bread and tea: “For the road!”",
            "Tama llega corriendo, con los brazos llenos de pan y tisana: «¡Para el camino!»",
        ],
    ),
    (
        Speaker::Rongo,
        [
            "Le capitaine Rongo lève sa lanterne\u{a0}: «\u{a0}Port-Koru n'oublie pas ses amis.\u{a0}»",
            "Captain Rongo raises his lantern: “Port-Koru does not forget its friends.”",
            "El capitán Rongo alza su farol: «Port-Koru no olvida a sus amigos».",
        ],
    ),
    (
        Speaker::Hine,
        [
            "Hine te tend une tisane encore chaude\u{a0}: «\u{a0}Bois. Après, tu sauveras le monde.\u{a0}»",
            "Hine hands you a tea, still warm: “Drink. Then you can save the world.”",
            "Hine te tiende una tisana aún caliente: «Bebe. Después salvarás el mundo».",
        ],
    ),
];

// The epilogue: the village helped first, then Maël and the Curator by the ending.
pub(crate) const EPILOGUE_VILLAGES: [T3; 3] = [
    [
        "À Brumeval, la roue de Tama tourne dans le bon sens. On y a gravé ton nom, un peu de travers.",
        "In Brumeval, Tama's wheel turns the right way. Your name is carved on it, a little crooked.",
        "En Brumeval, la rueda de Tama gira en el buen sentido. Han grabado en ella tu nombre, un poco torcido.",
    ],
    [
        "À Port-Koru, le capitaine Rongo a baptisé un bateau «\u{a0}Koruval\u{a0}». Il prend un peu l'eau.",
        "At Port-Koru, Captain Rongo has named a boat “Koruval”. It leaks a little.",
        "En Port-Koru, el capitán Rongo ha bautizado un barco «Koruval». Hace un poco de agua.",
    ],
    [
        "À Pierrefeu, Hine a planté tes baies là où la glace a fondu. Elles piquent encore plus qu'avant.",
        "At Pierrefeu, Hine has planted your berries where the ice melted. They are even spicier than before.",
        "En Pierrefeu, Hine ha plantado tus bayas donde se fundió el hielo. Pican aún más que antes.",
    ],
];
pub(crate) const EPILOGUE_RIVAL: [T3; 3] = [
    [
        "Maël porte les nouvelles d'un village à l'autre. Il arrive toujours trop tôt, et il attend.",
        "Maël carries news from village to village. He always arrives too early, and he waits.",
        "Maël lleva las noticias de un pueblo a otro. Siempre llega demasiado pronto, y espera.",
    ],
    [
        "Maël a pris le premier tour de garde. Il s'ennuie, et il reste.",
        "Maël took the first watch. He is bored, and he stays.",
        "Maël hizo la primera guardia. Se aburre, y se queda.",
    ],
    [
        "Maël est parti voir ce que la terre devient. Maintenant, il écrit à sa grand-mère.",
        "Maël has gone to see what the land is becoming. He writes to his grandmother now.",
        "Maël se ha ido a ver en qué se convierte la tierra. Ahora escribe a su abuela.",
    ],
];
pub(crate) const EPILOGUE_CURATOR: [T3; 3] = [
    [
        "Le Conservateur apprend à demander. Il s'y prend mal, et les créatures sont patientes.",
        "The Curator is learning to ask. He is not good at it, and the creatures are patient.",
        "El Conservador aprende a pedir. Se le da mal, y las criaturas tienen paciencia.",
    ],
    [
        "Le Conservateur a rendu toutes ses clés. On lui en a laissé une, pour qu'il dorme.",
        "The Curator has given back all his keys. They left him one, so that he can sleep.",
        "El Conservador ha devuelto todas sus llaves. Le dejaron una, para que duerma.",
    ],
    [
        "Le Conservateur a rallumé une seule lampe, celle de son frère, et l'a posée sur la mer.",
        "The Curator has lit a single lamp, his brother's, and set it on the sea.",
        "El Conservador ha encendido una sola lámpara, la de su hermano, y la ha dejado en el mar.",
    ],
];
pub(crate) const EPILOGUE_ARCHIVES: T3 = [
    "Séréna a écrit la vraie histoire de la Grande Rupture. Oran l'a signée avec elle.",
    "Séréna has written the true story of the Great Rupture. Oran signed it with her.",
    "Séréna ha escrito la verdadera historia de la Gran Ruptura. Oran la firmó con ella.",
];

// What the people of the story say outside their chapters, in turn.
pub(crate) const CHAT_AROHA: [T3; 3] = [
    [
        "Prends ton temps, la vallée t'attendra. Et repose-toi au campement quand tu veux.",
        "Take your time, the valley will wait for you. And rest at the camp whenever you like.",
        "Tómate tu tiempo, el valle te esperará. Y descansa en el campamento cuando quieras.",
    ],
    [
        "Maël a bon cœur, tu sais. Il court, parce qu'il a peur d'arriver trop tard.",
        "Maël has a good heart, you know. He runs because he is afraid of arriving too late.",
        "Maël tiene buen corazón, ¿sabes? Corre porque teme llegar demasiado tarde.",
    ],
    [
        "À ton âge, je connaissais déjà le nom de chaque créature de la prairie.",
        "At your age, I already knew the name of every creature of the meadow.",
        "A tu edad, yo ya conocía el nombre de cada criatura de la pradera.",
    ],
];
pub(crate) const CHAT_SERENA: [T3; 3] = [
    [
        "Je note tout. Même ce qui contredit mes livres. Surtout ce qui les contredit.",
        "I write everything down. Even what contradicts my books. Above all what contradicts them.",
        "Lo apunto todo. Incluso lo que contradice mis libros. Sobre todo lo que los contradice.",
    ],
    [
        "Une archive, c'est quelqu'un qui a décidé ce qu'on aurait le droit de savoir.",
        "An archive is someone who decided what we would be allowed to know.",
        "Un archivo es alguien que decidió lo que tendríamos derecho a saber.",
    ],
    [
        "Avant la Grande Rupture, les routes suivaient les troupeaux. Pas l'inverse.",
        "Before the Great Rupture, the roads followed the herds. Not the other way round.",
        "Antes de la Gran Ruptura, los caminos seguían a los rebaños. No al revés.",
    ],
];
pub(crate) const CHAT_ORAN: [T3; 3] = [
    [
        "Écoute le vent dans les fougères. Les vieilles routes sont là, sous tes pieds.",
        "Listen to the wind in the ferns. The old roads are there, beneath your feet.",
        "Escucha el viento en los helechos. Los viejos caminos están ahí, bajo tus pies.",
    ],
    [
        "Les légendes dorment au loin. Elles ne se montrent qu'à qui sait attendre.",
        "Legends sleep far away. They only show themselves to those who know how to wait.",
        "Las leyendas duermen lejos. Solo se muestran a quien sabe esperar.",
    ],
    [
        "Se taire, c'est comme marcher sur la glace\u{a0}: ça tient, jusqu'au jour où ça ne tient plus.",
        "Keeping quiet is like walking on ice: it holds, until the day it does not.",
        "Callar es como andar sobre hielo: aguanta, hasta el día en que ya no aguanta.",
    ],
];
pub(crate) const CHAT_MAEL: [T3; 3] = [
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
        "Koruval te suit comme si vous vous étiez toujours connus. Comment tu fais\u{a0}?",
        "Koruval follows you as if you had always known each other. How do you do it?",
        "Koruval te sigue como si os conocierais de siempre. ¿Cómo lo haces?",
    ],
];
pub(crate) const CHAT_CURATOR: [T3; 3] = [
    [
        "Je compte encore les secousses, la nuit. L'habitude. Celle-ci était douce.",
        "I still count the tremors at night. Out of habit. That one was gentle.",
        "Aún cuento los temblores, por la noche. Costumbre. Este fue suave.",
    ],
    [
        "On m'appelle le Conservateur. Mon frère, lui, m'appelait par mon nom.",
        "They call me the Curator. My brother used to call me by my name.",
        "Me llaman el Conservador. Mi hermano me llamaba por mi nombre.",
    ],
    [
        "Tenir, tenir, tenir… Personne ne m'avait dit qu'on pouvait aussi ouvrir la main.",
        "Hold on, hold on, hold on… Nobody ever told me one could also open one's hand.",
        "Sujetar, sujetar, sujetar… Nadie me había dicho que también se puede abrir la mano.",
    ],
];

/// What they say once the story is over, by its ending (the three paths in order).
pub(crate) const AFTER: [(Speaker, [T3; 3]); 5] = [
    (
        Speaker::Aroha,
        [
            [
                "La vallée respire par mille endroits à la fois. Je n'avais jamais entendu ça, pas même à ton âge.",
                "The valley is breathing in a thousand places at once. I had never heard that, not even at your age.",
                "El valle respira por mil sitios a la vez. Nunca había oído algo así, ni siquiera a tu edad.",
            ],
            [
                "Je prends mon tour de garde le matin. On voit le soleil se lever, et on se demande si on fait bien. C'est sain.",
                "I take my watch in the morning. You see the sun rise, and you wonder whether you are doing right. It is healthy.",
                "Hago mi guardia por la mañana. Ves salir el sol, y te preguntas si haces bien. Es sano.",
            ],
            [
                "La terre a encore bougé, cette nuit. J'ai ramassé mes bols, et j'ai refait du thé. On s'habitue à ce qui est vivant.",
                "The land moved again last night. I picked up my bowls, and made some more tea. You get used to things that are alive.",
                "La tierra volvió a moverse anoche. Recogí mis cuencos, y volví a hacer té. Uno se acostumbra a lo que está vivo.",
            ],
        ],
    ),
    (
        Speaker::Serena,
        [
            [
                "J'écris avec les gens du port, maintenant. Ils ne sont d'accord sur rien. C'est bien meilleur.",
                "I write with the people of the port now. They agree on nothing. It is so much better.",
                "Ahora escribo con la gente del puerto. No están de acuerdo en nada. Es mucho mejor.",
            ],
            [
                "Le cœur a battu quarante fois cette heure. Je note, je signe, et quelqu'un relit derrière moi.",
                "The heart beat forty times this hour. I write it down, I sign, and someone checks after me.",
                "El corazón ha latido cuarenta veces esta hora. Lo apunto, lo firmo, y alguien lo revisa después de mí.",
            ],
            [
                "Mes cartes sont fausses tous les matins. Alors je sors, et je recommence. Je n'ai jamais aussi bien dormi.",
                "My maps are wrong every morning. So I go out, and start again. I have never slept so well.",
                "Mis mapas amanecen equivocados. Así que salgo, y vuelvo a empezar. Nunca he dormido tan bien.",
            ],
        ],
    ),
    (
        Speaker::Oran,
        [
            [
                "On m'a demandé de guider une expédition. J'ai dit oui, si tout le village vient.",
                "They asked me to guide an expedition. I said yes, if the whole village comes.",
                "Me pidieron guiar una expedición. Dije que sí, si viene todo el pueblo.",
            ],
            [
                "Je raconte cette nuit-là à chaque nouvelle garde. Toute l'histoire. Surtout la partie dont j'ai honte.",
                "I tell every new watch about that night. The whole story. Above all the part I am ashamed of.",
                "Cuento aquella noche a cada nueva guardia. Toda la historia. Sobre todo la parte que me avergüenza.",
            ],
            [
                "Les vieilles routes se referment, et les troupeaux en ouvrent d'autres. Je les apprends en marchant derrière.",
                "The old roads are closing, and the herds are opening others. I learn them by walking behind.",
                "Los viejos caminos se cierran, y los rebaños abren otros. Los aprendo andando detrás.",
            ],
        ],
    ),
    (
        Speaker::Mael,
        [
            [
                "Tu sais ce qui est dur\u{a0}? Attendre que tout le monde ait parlé. Tu sais ce qui est pire\u{a0}? Ils ont souvent raison.",
                "You know what's hard? Waiting until everyone has spoken. You know what's worse? They're often right.",
                "¿Sabes qué es difícil? Esperar a que todos hayan hablado. ¿Y sabes qué es peor? Que a menudo tienen razón.",
            ],
            [
                "Trois heures à regarder un cœur battre. Moi\u{a0}! Si tu me l'avais dit, dans la prairie, j'aurais ri.",
                "Three hours watching a heart beat. Me! If you'd told me so, in the meadow, I'd have laughed.",
                "Tres horas mirando latir un corazón. ¡Yo! Si me lo hubieras dicho, en la pradera, me habría reído.",
            ],
            [
                "Une falaise a changé de place, à l'est. Tu te rends compte\u{a0}? Je repars demain. Je reviens dimanche, j'ai promis.",
                "A cliff has moved, out east. Can you imagine? I'm off again tomorrow. I'll be back on Sunday, I promised.",
                "Un acantilado ha cambiado de sitio, al este. ¿Te das cuenta? Mañana me voy otra vez. Vuelvo el domingo, lo he prometido.",
            ],
        ],
    ),
    (
        Speaker::Curator,
        [
            [
                "Une créature est venue s'asseoir près de moi. Je ne lui avais rien demandé. Je n'ai pas osé bouger.",
                "A creature came and sat down beside me. I had not asked it for anything. I did not dare to move.",
                "Una criatura vino a sentarse a mi lado. Yo no le había pedido nada. No me atreví a moverme.",
            ],
            [
                "Ils relisent mes calculs. Ils ont trouvé deux erreurs. Mon frère en aurait trouvé trois.",
                "They check my calculations. They have found two mistakes. My brother would have found three.",
                "Revisan mis cálculos. Han encontrado dos errores. Mi hermano habría encontrado tres.",
            ],
            [
                "Je pensais que tout s'effondrerait sans moi. Regarde. Rien ne s'est effondré. C'est très vexant.",
                "I thought everything would collapse without me. Look. Nothing has collapsed. It is most annoying.",
                "Creía que todo se vendría abajo sin mí. Mira. No se ha caído nada. Es muy molesto.",
            ],
        ],
    ),
];
