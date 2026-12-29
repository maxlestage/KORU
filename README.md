<div align="center">

# 🌿 KORU

**L'aventure de créatures qui se joue d'une seule main.**

Le site de présentation de KORU, un jeu mobile d'aventure et de créatures pour iOS et Android,
pensé dès le premier jour pour les personnes hémiplégiques.

[Site (GitHub Pages)](https://maxlestage.github.io/KORU/) · [Site (Render)](https://koru-site.onrender.com/)

**Français** · [English](#english) · [Español](#español)

</div>

---

## Le site

| | |
|---|---|
| 🦀 **Rust uniquement** | Pages, textes, styles, illustrations, icônes, manifeste et service worker sont écrits en Rust, avec [Paquets](https://github.com/maxlestage/Paquets). Aucun fichier HTML, CSS ou JavaScript écrit à la main. |
| 📱 **Mobile d'abord** | Conçu pour un téléphone tenu d'une main : navigation en bas de l'écran, cibles tactiles de 48 px minimum, aucun défilement horizontal (vérifié de 320 à 1 440 px). **Texte agrandi à 200 %** (le réglage de taille du texte d'Android) : rien ne sort de l'écran ni n'est coupé sur les quinze pages, ni dans le sac, la grande carte ou un combat ; les cartes du bestiaire et les liens du pied de page passent sur une colonne, et la barre du bas, comme celle des applis iOS, garde sa taille pour que ses quatre noms restent entiers. |
| ✨ **Très animé** | Paysage en couches avec parallaxe, lucioles, nuages, fougères qui se déroulent, créatures qui respirent et bondissent, révélations au défilement, compteurs, cartes qui s'inclinent, défilant, diagramme animé, frise qui se dessine… |
| 🧘 **Animations maîtrisées** | Le réglage « réduire les animations » est respecté, et un bouton met tout en pause (choix retenu par le navigateur). |
| 🏝️ **Îlots WebAssembly** | Koruval, le compagnon interactif, et l'interrupteur d'animations sont des composants Rust rendus par le serveur puis hydratés dans le navigateur. |
| 📲 **PWA** | Installable sur l'écran d'accueil, utilisable hors ligne, un manifeste par langue. Icônes PNG dessinées en Rust (resvg). |
| 🌍 **Trois langues** | Français, anglais, espagnol. Une traduction incomplète ne compile pas. |
| 🎞️ **Fluide sur un téléphone** | Le monde ouvert ne dessine que ce qui est à l'écran ; au-delà de 24 m, les arbres et rochers passent à une copie allégée (cinq fois moins de triangles), sans contour, et les contours s'arrêtent à 38 m ; les créatures lointaines se fondent dans la brume. Au campement, une image passe de 1 044 à 393 appels de dessin et de 3,1 à 0,7 million de triangles. La netteté s'adapte si le téléphone peine, la terre se charge par petits morceaux. Le joystick fait marcher le personnage à chaque image, plus vite poussé plus loin, avec élan et arrêt en douceur (`koru_director_drive`, `koru_director_settle`). |
| ⚡ **Léger sur le réseau** | Pages, styles et WebAssembly compressés en Brotli ou gzip (le jeu en WebAssembly passe de 931 à 371 Ko), les données des 250 personnages en gzip (1,47 Mo → 977 Ko), pour ouvrir le jeu plus vite sur un téléphone. |
| 🔒 **Aucun traceur** | Pas de cookie, pas de mesure d'audience, aucune ressource externe ; une Content-Security-Policy stricte sur chaque page. |

## Structure

| Fichier | Contenu |
|---|---|
| [`src/i18n.rs`](src/i18n.rs) | tous les textes, en français, anglais et espagnol |
| [`src/server/pages.rs`](src/server/pages.rs) | les pages : en-tête, barre du bas, menu, accueil, pages légales, pied de page |
| [`src/style.rs`](src/style.rs) | la feuille de style, mobile d'abord, et toutes les animations |
| [`src/art.rs`](src/art.rs) | le logo koru, le paysage et les icônes (SVG générés en Rust), les portraits des créatures |
| [`src/islands.rs`](src/islands.rs) | les îlots interactifs (Koruval, interrupteur d'animations) |
| [`src/client/`](src/client) | le module WebAssembly : révélations, parallaxe, compteurs, menu |
| [`src/server/`](src/server) | le serveur Paquets, les icônes PNG, l'export statique |
| [`tests/`](tests) | chaque page dans chaque langue, les fichiers de la PWA, l'export sous `/KORU` |
| [`src/play.rs`](src/play.rs) | le prototype jouable, branché sur le cœur du jeu |
| [`game/`](game) | le jeu : cœur Rust, pont natif, couche Swift iOS, build Android |

## Tout faire depuis un téléphone

Rien à installer : GitHub Actions construit, teste, fusionne et déploie.

1. **Modifier** un fichier dans l'application GitHub ou sur github.com, sur une nouvelle
   branche (par exemple `textes`), puis valider.
2. **CI** ([`ci.yml`](.github/workflows/ci.yml)) : formatage, clippy (serveur et
   WebAssembly), tests, export statique. Si tout est vert, la branche est **fusionnée
   automatiquement dans `master`** (sauf les branches `wip/...`).
3. **Render** ([koru-site.onrender.com](https://koru-site.onrender.com/)) déploie
   `master` tout seul : commande de build `./build.sh` (serveur + module WebAssembly), de
   démarrage `./target/release/koru`.
4. **GitHub Pages** ([`pages.yml`](.github/workflows/pages.yml)) publie le site statique
   sur <https://maxlestage.github.io/KORU/> après chaque fusion dans `master` (et à chaque
   push direct sur `master`). Réglage unique : *Settings → Pages → Source : GitHub Actions*.

Chaque workflow peut aussi être relancé à la main : *Actions → (workflow) → Run workflow*.

## Sur un ordinateur

```sh
# 1. Le module du navigateur (îlots et animations) → pkg/
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/wasm-release/koru_site.wasm

# 2. Le serveur, sur http://localhost:3000 (PORT chez l'hébergeur)
cargo run --release

# 3. Le site statique, pour GitHub Pages
BASE_PATH=/KORU cargo run --release -- export dist

# Vérifications (celles de la CI)
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --target wasm32-unknown-unknown -- -D warnings
cargo test
```

## Le jeu

| | |
|---|---|
| Rendu | Rust aussi : la présentation [`game/view`](game/view), affichée en WebGL par le site ([`src/client`](src/client)) et par Godot 4.8 dans les applis ([`game/godot`](game/godot), tout en Rust) |
| Logique de jeu | Rust exclusivement : [`game/core`](game/core) |
| Pont natif | C ABI en Rust : [`game/ffi`](game/ffi), en-tête [`koru.h`](game/ffi/include/koru.h) |
| iOS | Swift : [`game/ios`](game/ios) (paquet `KoruKit`, retours haptiques) |
| Android | le même cœur Rust, compilé avec cargo-ndk : [`game/android`](game/android) |
| Interdits | C++ ; C# ; GDScript |

### Le cœur du jeu (`game/core`)

Toutes les règles de KORU, en Rust, sans dépendance au moteur :

| Système | Fichier |
|---|---|
| Créatures, éléments, techniques, objets, lieux | [`data.rs`](game/core/src/data.rs) |
| Niveaux, expérience, évolution, lien | [`creature.rs`](game/core/src/creature.rs) |
| Combat au tour par tour, lien (au lieu de la capture), inventaire, progression, récompenses, événements, sauvegarde | [`game.rs`](game/core/src/game.rs) |
| Quêtes | [`quest.rs`](game/core/src/quest.rs) |
| Accessibilité (main qui joue, vitesse des textes, taille des cibles, vibrations, mode doux) | [`settings.rs`](game/core/src/settings.rs) |
| Tous les textes en français, anglais et espagnol | [`text.rs`](game/core/src/text.rs) |

Règles de conception, vérifiées par les tests :

- une commande par geste, jamais plus que quelques boutons à la fois ;
- aucun chrono : les combats attendent le joueur ;
- rien ne se perd : une créature fatiguée se repose, s'éloigner d'un combat marche toujours ;
- se lier est déterministe : le même geste rapporte toujours la même confiance ;
- l'évolution n'est jamais automatique : le joueur choisit le moment ;
- la même graine et les mêmes gestes donnent toujours la même partie.

Le moteur n'a qu'à afficher : `Game::actions()` donne les boutons à montrer,
`Game::apply(commande)` renvoie les événements à animer, `text::describe` leur phrase.
`cargo run -p koru-core --example balance` simule 300 parties pour régler la difficulté.

### Le prototype jouable

Le cœur du jeu tourne déjà dans le navigateur, compilé en WebAssembly, sur la page
**Jouer** du site (`/fr/play/`) : explorer, apaiser, se lier, évoluer, quêtes et sauvegarde
automatique, d'une seule main (commandes à gauche ou à droite).

### iOS et Android

La CI compile le pont Rust pour iPhone (XCFramework, sur macOS), lance les tests du paquet
Swift `KoruKit`, et compile les bibliothèques Android (`arm64-v8a`, `armeabi-v7a`,
`x86_64`). Les fichiers produits se téléchargent depuis *Actions → (exécution) → Artifacts*.

`KoruKit` donne à une app iOS tout ce que montre le site : l'état typé (équipe,
combat, quêtes, **sac** par poches avec les boutons possibles), une commande par geste, la
voix, **la petite carte** en image (`mapImage(size:turn:)`, RGBA, lignes du haut), et
**l'écran des réglages** tel que le jeu le formule (`settingsScreen` : nom, aide, choix et
section de chaque réglage ; `play(choice)` joue un choix) avec les mots de l'interface
(`label("break_time")`), pour qu'une app iOS n'ait aucun texte ni réglage à recopier.
**L'histoire** aussi (`KoruState.story` : titre et chapitre, ce qu'il faut faire, et tout
ce qui a été dit, pour « Relire l'histoire » ; `storyDone`), la contrée (`zoneName`), le
rythme du texte (`textDelayMs`) et, pour chaque créature, son sexe en signe et en mot
(`sexSymbol`, `sexName`), son expérience et, contre Maël, son équipe en mots (`rivalTeam`) :
le pont les envoyait déjà, `KoruKit` ne les lisait pas. **Les effets** de chaque commande
(`KoruGame.effects` : mouvements, cœurs et étincelles, attaques qui volent, vibrations),
décidés par Rust comme pour le site : `KoruHaptics.feel(effects, enabled:)` fait
vibrer le téléphone aux mêmes moments (un coup reçu, une nouvelle amie, une évolution, un
plongeon), et non plus selon une liste écrite en Swift (`KoruHaptics.play(event)` reste,
marqué obsolète). **La sauvegarde sur l'appareil** : `KoruSaveFile.open(at:)` reprend la
partie, et une sauvegarde illisible (abîmée, ou d'une version plus récente) est mise de
côté (`koru-save-kept-20261209-102900.json`, rendue avec la partie) au lieu d'être
écrasée par une nouvelle partie ; `KoruSaveFile.write(_:to:)` l'écrit d'un coup, pour
qu'une app fermée pendant l'écriture ne laisse jamais une moitié de partie.
Ses tests tournent aussi sous Linux contre la bibliothèque Rust compilée pour la machine.

### Le jeu dans Godot, tout en Rust (`game/godot`)

Pour les téléphones, le jeu tourne dans **Godot 4.8**, et tout son code est en Rust
([godot-rust](https://godot-rust.github.io), une GDExtension) : pas de GDScript, pas de C#.
Godot dessine, parle, vibre et s'installe sur le téléphone ; les règles (`koru-core`) et la
présentation (`koru-view`) sont les mêmes que sur le site.

| Partie | Fichier |
|---|---|
| Le jeu : un tour par geste, la sauvegarde, la voix, les vibrations, la marche (joystick, « Avancer tout seul », un lieu de la carte), le balayage, la pause | [`lib.rs`](game/godot/rust/src/lib.rs) |
| Le monde en 3D : le même directeur que le site, le même shader « toon » (contours, brouillard, ciel), les morceaux de terrain construits sur un autre fil | [`world.rs`](game/godot/rust/src/world.rs), [`gfx.rs`](game/godot/rust/src/gfx.rs) |
| L'interface : boutons du côté de la main qui joue, petite carte qui tourne, fiches (équipe, sac, grande carte, réglages, histoire, bestiaire), « Repère sur le bord » | [`ui.rs`](game/godot/rust/src/ui.rs), [`theme.rs`](game/godot/rust/src/theme.rs) |
| La sauvegarde sur l'appareil, écrite d'un coup ; une sauvegarde illisible est mise de côté | [`save.rs`](game/godot/rust/src/save.rs) |

Pour l'essayer : `game/godot/build.sh`, puis ouvrir `game/godot` dans Godot 4.8 (ou
`godot --path game/godot`). `build.sh android` et `build.sh ios` (sur un Mac) préparent les
bibliothèques du téléphone, et l'export se fait depuis Godot (Projet → Exporter). Des options
aident à l'essayer : `godot --path game/godot -- --new --play=4 --sheet=team --scan --left`
(une nouvelle partie, quatre tours, la fiche de l'équipe, le balayage, la main gauche ; rien
n'est sauvegardé). La CI compile la bibliothèque, lance le jeu sans écran et joue quelques
tours (`--check`), et compile les bibliothèques Android.

![KORU dans Godot](game/godot/docs/preview.jpg)

### La présentation 3D et 2D (`game/view`)

Tout ce que le joueur voit est aussi écrit en Rust, puis donné au moteur sous forme de
données : le WebGL du site se contente d'afficher.

| Partie | Fichier |
|---|---|
| Le modèle 3D d'une créature à chacune de ses trois formes, avec ses parties animées, et le personnage du joueur (jambes et bras qui balancent en marchant) | [`model.rs`](game/view/src/model.rs) |
| Les corps des 151 espèces, un par plan du corps (bête, poisson, serpent, crabe, méduse, golem, dragon…) avec ce qu'elles portent (oreilles, crête, ailes, dos, queue, motifs) | [`kin_model.rs`](game/view/src/kin_model.rs) |
| Les huit lieux : relief, fougères koru, arbres, rivière, lac, cristaux, lucioles, nuages, ciel, lumière, brouillard | [`world.rs`](game/view/src/world.rs) |
| Les animations (respiration, clignement, battements d'ailes, flammes, saut, secousse, évolution) | [`anim.rs`](game/view/src/anim.rs) |
| La mise en scène (qui est où, la caméra) et les effets de chaque événement (cœurs, étincelles, vibrations) | [`stage.rs`](game/view/src/stage.rs) |
| **Le directeur du monde ouvert**, commun au navigateur et aux applis : déplacements de l'équipe et des créatures, caméra, lumière de la région, projectiles et éclats, faune, herbe autour du joueur, style de chaque pièce, et sens d'un toucher sur l'écran | [`director.rs`](game/view/src/director.rs) |
| L'interface 2D : panneaux, boutons, jauges et portraits (les mêmes que sur le site) | [`texture.rs`](game/view/src/texture.rs) |
| Un moteur de rendu de prévisualisation, sans GPU, avec le même éclairage « toon » que le shader | [`render.rs`](game/view/src/render.rs) |

Aperçus (rendus par `cargo run --release -p koru-view --example preview`, aussi
téléchargeables depuis chaque exécution de la CI) :

| | | |
|---|---|---|
| ![La prairie](game/view/previews/place-meadow.png) | ![Le lac aux lucioles](game/view/previews/place-lake.png) | ![Un combat à la rivière](game/view/previews/battle.png) |
| ![Le campement](game/view/previews/place-camp.png) | ![La rivière](game/view/previews/place-river.png) | ![Une équipe de sept](game/view/previews/team-of-seven.png) |

![Koruval, ses trois formes](game/view/previews/creature-koruval.png)
![Cendril, ses trois formes](game/view/previews/creature-cendril.png)
![Nérion, ses trois formes](game/view/previews/creature-nerion.png)

### Le monde

| Zone | Lieux | Créatures |
|---|---|---|
| La Clairière des fougères | campement, prairie, rivière, clairière, grotte | Brindor, Lithor, Luminelle, Nérion, Nautrel, Cendril, Plumal, Virdel, Mycélis, Stalagor |
| Les Hauts Vents (après une évolution) | falaises, lac aux lucioles (second campement), sommet | Aérion, Corvane, Targol, Luminelle, Nérion, Sélune, Nautrel, Nivor, Héliane, Célune |

Vingt-quatre quêtes : dix de « Premiers pas » au « Journal complet » (six espèces amies), puis
celles des villages, « Un coup de main » (un service rendu), « Une tisane chaude » et « Premier duel », puis le
carnet continue pour celles et ceux qui veulent tout découvrir : 12, 25, 50, 75, 100 et
125 espèces, jusqu'à « Ami de toutes les créatures » (les 151), avec des graines d'éveil et
de grandes tisanes de plus en plus nombreuses. Entre-temps, « Le bon voisin » (un service
dans chacun des trois villages et villes, après 50 espèces) et « Le premier badge » (une arène gagnée, après 75 espèces), puis les arènes continuent :
« Trois badges » (après 100 espèces) et « Le tour des arènes » (huit badges, après 125). Les quêtes
qui comptent montrent où l'on en est (« 8 / 12 », « 2 / 3 »). Une partie commencée avant ces
quêtes reprend juste après sa dernière quête finie (`Quests::list`). Le simulateur
d'équilibre (`examples/balance.rs`) va maintenant aussi au village rendre service et
relever les duels.

Trois quêtes montrent ce qu'il y a à faire autour du campement et au bord de l'eau, une
fois chacune : « Au bord de l'eau » (pêcher une fois, après la rivière), « La main verte »
(planter une baie au potager du campement, marcher, la cueillir, après la première
évolution) et « Une tisane chaude » (deux baies infusées près du feu, juste après le premier
service rendu, quand les tisanes s'ouvrent). Quand le sac n'a plus assez de baies, la quête
dit où en trouver (pêcher, ou un marchand). Le journal compte les pêches, les cueillettes et
les tisanes (`Journal::fished`, `harvested`, `brewed`) ; une partie d'avant reprend juste
après sa dernière quête finie (liste 3). Le simulateur d'équilibre pêche, jardine et infuse
quand une de ces quêtes le demande, et dit à quelle quête chaque partie s'est arrêtée.
Pendant ces trois quêtes, un bouton « 📜 Vers l'eau », « 📜 Vers le potager » ou « 📜 Vers
le feu de camp » (avec la distance et le côté de l'écran) y mène en un appui : la rive la
plus proche (rivière ou étang du lac, s'il est ouvert), le potager quand il y a une baie à
planter, le feu quand il y a deux baies à infuser (`Command::ToQuest`, `Game::quest_spot`).
Avec lui, le simulateur ne reste presque plus bloqué au potager ni à la tisane.
Le petit plan et la grande carte montrent aussi la quête : un parchemin là où elle se
fait (la rive, le potager, le feu, le lieu à visiter), au bord du plan quand c'est plus
loin, et sur la grande carte un bouton « 📜 La quête · 40 m au nord-est » pour y aller
(`Game::quest_target`, `Mark::Quest` dans koru-view). Pour les quêtes
des villages et des arènes, il marque le village le plus proche où quelqu'un attend un
service ou un duel (ou, dans une ville, la personne à quelques maisons), puis l'arène
dont le badge reste à gagner ; rien quand la personne ou les dresseurs sont déjà à
portée, leurs boutons sont là. Une marque qui tomberait sous une lettre de la boussole
(N, E, S, O) est dessinée juste à côté, à la même distance du centre
(`clear_of_compass` dans koru-view : le site et iOS reçoivent ce même dessin).
Quand une quête demande une espèce (« Le chant de la rivière » : Nérion, « Lumières de la
nuit » : Luminelle), un bouton « 📜 Chercher Nérion » mène là où elle vit, comme « Chercher » du
carnet ; quand elle demande un lieu et que les lieux sont rangés sous « Voyager », le
prochain lieu sur le chemin reste parmi les boutons (du lac, « Aller aux falaises », puis
« Aller au sommet » ; `Game::quest_way`, de voisin en voisin). Le simulateur finit ainsi
15 quêtes en moyenne au lieu de 9 en 900 appuis, et ne reste plus bloqué avant le sommet.
Et l'espèce qu'une quête demande se montre souvent là où elle vit : tant que « Lumières
de la nuit » demande Luminelle, c'est une créature sur quatre (`Game::populate`), et
seulement dans ses lieux.
Le texte de la quête nomme le lieu où mène son bouton : « Lie-toi d'amitié avec Luminelle, de
la prairie au lac aux lucioles » (avant, il ne disait que le lac, alors que « 📜 Chercher
Luminelle » s'arrêtait dans la prairie, plus proche) ; un test le vérifie pour chaque quête
d'espèce, dans les trois langues.

### Le monde ouvert

Les huit lieux sont les régions d'**un seul monde continu** ([`world.rs`](game/core/src/world.rs)
pour les règles, [`open.rs`](game/view/src/open.rs) pour la 3D) : des chemins relient les
régions voisines, les créatures sauvages s'y promènent et des objets traînent au sol. Les
positions sont en décimètres entiers : les mêmes gestes donnent toujours la même partie.

- **Toucher le sol** pour marcher, **toucher une créature** pour aller vers elle,
  **toucher un objet** pour le ramasser (`Command::Walk`, `Approach`, `PickUp`).
- Les boutons restent disponibles (aller à une région voisine, rencontrer, ramasser), ainsi
  que le balayage : le monde se joue aussi sans viser.
- Tout le monde est ouvert dès le départ : rien n'arrête le joueur.
- **Toucher une créature** fait marcher jusqu'à elle ; un combat ne commence qu'avec le
  bouton « Rencontrer ». Au-dessus d'une espèce déjà amie flotte un cœur, et son bouton
  le dit (« ♥ déjà ami »).
- **Nager et plonger** : dans toute eau, quelle qu'en soit la profondeur (les lacs des
  Terres sauvages, le ruisseau de la vallée et ses bassins), le personnage nage (crawl en
  avançant, sur place à l'arrêt, animations de la bibliothèque libre de Quaternius) et les
  **créatures nagent** aussi : le dos à fleur d'eau, elles se balancent avec la houle,
  entourées de rides (comme le personnage) ; les poissons nagent à moitié sous l'eau, la
  nageoire dehors ; méduses, esprits et papillons flottent au-dessus. Les créatures de
  l'eau (élément eau, poissons, méduses, crabes, tortues, grenouilles) vivent dans les
  lacs, les autres restent sur la rive. Là où l'eau est profonde, « Plonger » fait
  rencontrer ce qui vit sous l'eau (`Command::Dive`) ; **les combats dans un lac se
  passent sur l'eau** : les deux créatures nagent face à face et la caméra reste
  au-dessus de la surface.
- **Pêcher** : sur la rive du ruisseau de la vallée (à moins de 6 m de son milieu), au bord
  de l'étang du Lac (`world::POND`, creusé dans le terrain, où nagent canards et poissons
  et où l'on peut nager) ou au bord d'un lac des Terres sauvages (l'eau profonde à quelques mètres, pas sous les pieds),
  « Pêcher » lance la ligne d'un seul appui (`Command::Fish`, `world::by_water`) : le plus
  souvent une baie, parfois une tisane ou une vieille bourse de 5 à 20 pièces, et trois fois
  sur dix **une créature de l'eau mord**, ce qui lance un combat (`Event::Fished`,
  `Catch`). Les poissons d'un endroit sont farouches : pour pêcher encore, il faut marcher
  30 m plus loin (`Game::fished_at`, `FISH_AGAIN`). Le tracé du ruisseau est dans le cœur
  (`world::STREAM`, `stream_line`), la vue le dessine à partir de lui : on pêche là où
  l'on voit l'eau. Dans la scène 3D, l'eau gicle autour du compagnon, une
  prise le fait sauter dans des étincelles, une touche le secoue (avec une vibration) avant
  que la créature ne sorte de l'eau ; plonger fait aussi gicler l'eau (`stage::effects`).
- **Cheval, vélo, moto ou quad** : le cheval est là dès le début (« 🐴 Monter à
  cheval ») ; **le vélo, la moto et le quad sont à trouver** : le vélo au bord du chemin
  de la prairie, la moto à l'entrée de Brumeval, le quad sur la route de Pierrefeu, chacun
  signalé de loin par des étincelles. Tout près, « 🏍️ Prendre la moto qui attend ici ! »
  la donne pour de bon ; ensuite « Changer : prendre … » passe de l'une à l'autre. Monter
  fait aller bien plus vite (×2 à ×3,2 selon la monture, des
  pas deux fois plus longs) ; **à ce moment précis, l'équipe disparaît** dans une gerbe
  d'étincelles et revient à côté du personnage dès qu'il descend (« Descendre »). Le
  cheval trotte (jambes en diagonale, queue qui bat), le personnage est assis en selle
  (animation de conduite de Quaternius), la caméra s'élève et recule un peu. On descend
  tout seul pour un combat ou dans l'eau profonde ; la dernière monture est retenue
  (`Command::Ride`, `Command::GetOff`, [`mount.rs`](game/view/src/mount.rs)).
- **Avancer tout seul** : un bouton à côté du joystick, au-dessus des boutons de vue (»»), fait marcher, ou rouler,
  tout droit sans tenir le joystick : une seule main suffit, et les boutons de la vue
  tournent la direction. Toucher le joystick reprend la main ; le lâcher relance la
  marche ; un combat l'arrête.
- **Une meilleure caméra** : elle tourne autour du personnage sans jamais passer à
  travers, s'incline et se rapproche ou s'éloigne (en se rapprochant, elle descend un peu
  par-dessus l'épaule). Une colline entre elle et le personnage la rapproche, et les
  arbres ou maisons qui le cacheraient s'ouvrent autour de lui. En marchant, elle revient
  doucement derrière le personnage, sauf juste après que le joueur l'a bougée, si le
  personnage vient vers elle, ou avec « mouvements réduits ». Quatre boutons à côté du
  joystick, du côté de la main qui joue, suffisent à une seule main : tourner à gauche, à
  droite, rapprocher, éloigner. Glisser le doigt la fait aussi tourner (à la souris, aussi
  l'incliner), pincer à deux doigts la rapproche. Le personnage reste au-dessus des
  boutons de l'écran. Même directeur Rust pour le navigateur et les applis
  (`koru_director_orbit`, `koru_director_tilt`, `koru_director_zoom`,
  `koru_director_focus`) ; le joystick suit la direction de la caméra.
- **Toute l'équipe attaque** : dès le début de chaque combat, toutes les créatures de
  l'équipe qui ne sont pas fatiguées attaquent, chacune à son tour (la première avec
  l'attaque choisie, les autres avec leur meilleure), rangées en arc autour de la
  créature sauvage, hors du champ de la caméra. **La créature sauvage en vise une** :
  « Brindor sauvage vise Cendril : Petit coup (−4) », et c'est celle-là qui est secouée.
  Les autres donnent **un coup de pouce** à celle de devant pour faire baisser
  l'énergie de l'adversaire : « Cendril donne un coup de pouce : Flammèche (−3) ».
  Toutes gagnent de l'expérience ; « Un seul à la fois » ne fait jouer que celle de
  devant, « Envoyer » change celle qui est devant.
- **Percuter un monstre, c'est le combattre** : marcher ou rouler dans une créature
  sauvage (à moins de 1,8 m sur le trajet, ou en la touchant à l'écran) lance le combat
  (« 💥 Tu percutes Brindor ! Il veut se battre. ») ; à cheval ou en quad, on descend
  d'abord. Celle qu'on vient de quitter ne se relance pas aussitôt.
- **Une entrée en combat** : un « ! » jaillit au-dessus de la créature, la caméra
  tourne et plonge d'en haut jusque derrière l'équipe, des étoiles s'entrechoquent
  entre les deux camps ; sur le site, des bandes dorées balaient l'écran avec un grand
  « ! », puis un bandeau « Koruval ⚔ Brindor » où les deux noms arrivent chacun de son côté.
  Rien de tout cela en mode calme.
- **L'adversaire toujours en vue** : pendant un combat, la caméra vise la créature
  sauvage, et rien ne passe devant elle : les autres créatures, gens, objets et montures
  sur la ligne de vue ne sont pas dessinés, l'herbe s'écarte, les arbres et maisons
  s'ouvrent.
- **Une carte en haut de l'écran** : un petit rond en haut à droite (à gauche pour les
  gauchers) montre ce qu'il y a à 60 m : l'eau profonde, les maisons, les gens, les
  créatures (corail, ou rose si déjà amie), les objets au sol, les montures à trouver et
  une étoile vers la prochaine étape de l'histoire (au bord quand elle est plus loin), et
  les points cardinaux N, E, S, O (W en anglais), le nord en rouge, toujours à l'endroit.
  Elle tourne avec la caméra (ce qu'on regarde est en haut) et se cache pendant un combat. Le
  même dessin, fait en Rust ([`map.rs`](game/view/src/map.rs)), sert au site et à iOS,
  qui le reçoit en image (`koru_game_map_image`). **Téléphone à l'horizontale** : la scène est basse, donc le sac et la grande carte passent à côté de la petite carte, en haut, au lieu d'en dessous, où la grande carte tombait sur le joystick (de même pour la main gauche).
- **Toucher la carte pour y aller** : un doigt sur un endroit de la petite carte et le
  personnage y marche tout seul (un anneau le montre sur la carte, des étincelles au
  sol), à une main, sans tenir le joystick. Il s'arrête en arrivant, quand le joystick
  ou les touches reprennent la main, devant un obstacle ou quand un combat commence. La
  direction est calculée en Rust (`Director::head_for`, `Director::guide`,
  `map::from_map`) ; les applis l'appellent par `koru_director_head_for_map` et
  `koru_director_guide`.
- **Choisir qui te suit** : chaque créature de l'équipe a un bouton « Ranger » / « Faire
  sortir » (`Command::Stow`). Rangée, elle reste dans l'équipe et vient se battre, mais ne
  suit plus le personnage dans le monde ; on peut toutes les ranger. Sa carte affiche
  « 📦 Rangé ».
- **De l'argent et des marchands** : on gagne des pièces 🪙 en calmant une créature
  sauvage (5 + son niveau, le double contre Maël) et à chaque quête finie (30). Dans
  chaque village et chaque ville, une personne tient boutique (« 🪙 Boutique de… ») :
  près d'elle, des boutons « Acheter » (les trois baies, les tisanes et la graine d'éveil
  à 300 pièces, selon les pièces qu'on a) ;
  le sac propose « Vendre » pour chaque objet, à moitié prix, et reste ouvert pour
  vendre plusieurs choses. Les pièces s'affichent en haut du sac et
  sont sauvegardées (`Game::coins`, `Command::Buy`, `Command::Sell`).
- **Trois modes de jeu** : le réglage « Mode de jeu » propose Doux (les créatures
  sauvages frappent doucement), Normal et Difficile : les créatures sauvages et celles de
  Maël ont plus de niveaux (aucun de plus au début, un peu plus à chaque palier, jusqu'à 3
  à partir du niveau 8 : `hard_levels`) et frappent plus fort, mais chaque gain de pièces est
  multiplié par 1,5 (`settings::Mode`, `Settings::hard`). Le mode est sauvegardé ; le site
  et iOS l'affichent. Sauf le premier combat contre Maël, fait pour être gagné, qui
  garde ses niveaux dans tous les modes : en Difficile, sa créature de niveau 7 ne pouvait
  pas être battue par celle du départ, et l'histoire s'arrêtait au chapitre 2. Le duel avec
  Maël ne passe en premier que face à ses vrais niveaux (`DUEL_MARGIN`). En Difficile, en
  n'appuyant que sur le premier bouton, une partie finit maintenant l'histoire en 510
  appuis environ (370 en Normal, 335 en Doux).
- **Des services et des duels** : dans chaque village et ville, une personne demande un
  service (« ❓ Aider… ») : deux ou trois baies ou tisanes ; quand on les a, le bouton
  devient « 🎁 Donner… » et elle paie 40 pièces. Cinq créatures apaisées plus tard, elle
  demande un nouveau service, avec autre chose (le petit cadeau rose revient sur la carte ;
  `Game::favor_open`, `Game::favors_done`, `FAVOR_AGAIN`) ; les quêtes comptent les
  personnes aidées, pas les services. Dans les Terres sauvages, l'habitant d'une maison
  isolée sur deux demande aussi un service : loin du marché, il paie le double, 80 pièces
  (`story::lives_alone`, `FAVOR_COINS_FAR`), avec ses propres phrases. Il apparaît dans la
  liste des services « dans une maison isolée » (`story::settlement` retrouve une maison
  isolée à partir de son seul numéro). Une autre défie le joueur
  (« ⚔ Défier… ») : deux ou trois créatures communes de son niveau, racontées comme
  les siennes (`Side::Duel`), « Équipe adverse : ● ● » en haut. La première victoire
  rapporte 60 pièces et une grande tisane ; on peut la revoir pour une revanche
  (`story::gives_favor`, `story::is_duelist`, `Game::helped`, `Game::duels_won`).
  Ces deux personnes, et celles de l'histoire, ont toujours leur bouton « Parler »,
  même quand d'autres sont plus près (trois boutons au plus, `Game::has_a_task`). En
  arrivant dans une ville, celle qui attend le joueur est souvent à quelques maisons :
  « 🤝 Aller voir Camille (60 m) » y mène en un appui (`Command::Meet`,
  `Game::to_meet`). Le joueur de l'outil d'équilibre, qui restait bloqué à « Le bon
  voisin » dans 233 parties sur 300 faute de voir la personne à aider, finit maintenant
  17,2 quêtes sur 24 en 900 appuis (15,3 avant). Dans une arène, de même, ses trois
  dresseurs ont chacun leur bouton « ⚔ Défier… », puis son champion une fois les trois
  battus ; tant que son badge reste à gagner, aucune autre arène n'est proposée (avant,
  « Vers l'arène… » renvoyait vers une arène lointaine, et le joueur de l'outil
  d'équilibre faisait des allers-retours : bloqué à « Premier badge » dans 217 parties
  sur 300, 25 maintenant). Sur place, l'objectif de la quête dit ce qui reste, pour ne
  rien avoir à retenir : « Ici : encore 2 dresseurs à battre, puis le champion. », puis
  « Ici : plus que le champion. » (`text::quest_goal_now`, lu aussi par « Écouter »).
  De même pour « Le bon voisin » : « (1 / 3) Il reste : Brumeval et Pierrefeu. », les
  villages où personne n'a encore été aidé.
- **Des arènes, chacune avec son champion** : la première, « L'arène du Feu », est
  juste à l'est de la vallée ; d'autres attendent dans les terres sauvages, environ une
  tous les quelques kilomètres, chacune d'un élément (`SettlementKind::Arena`,
  `story::arena_element`). Sol de sable, anneau et drapeaux de sa couleur, muret, et 🏟️
  sur la carte. Trois dresseurs à battre d'abord (« ⚔ Défier… »), puis le champion
  (« 👑 … : encore 2 à battre », puis « 👑 Défier… ») avec quatre créatures dont une
  rare. Leur niveau suit celui du joueur et grandit loin du camp. Le champion battu
  donne un badge 🏅, 200 pièces et une graine d'éveil ; les badges s'affichent dans le
  sac (`Game::badges`, `Event::Badge`).
- **La grande carte guide vers l'arène et le marchand les plus proches**, même à
  plusieurs kilomètres : « 🏟️ Une arène · 1,2 km au nord », « 🪙 Un marchand · 175 m au
  sud-ouest » ; un appui suffit pour être guidé (`MiniMap::far`, `Mark::Shop`).
- **Chaque attaque dit si elle marche bien** contre la créature en face : « Rafale de
  feuilles · peu efficace », « Braise · très efficace » (`text::action`). Moins de choses à
  retenir, moins de tours perdus ; la voix le lit aussi, et le site l'écrit sur une petite
  ligne sous le nom.
- **Se reposer en ville, au village et à l'arène** : plus besoin de revenir au campement
  quand on est loin. Le bouton « Se reposer » n'y apparaît que si une créature de
  l'équipe est blessée, pour ne pas ajouter un bouton pour rien en traversant un village
  (`Game::can_rest`). Au campement aussi : la partie ne commence plus sur un « Se reposer »
  qui ne fait rien. Le premier bouton est celui qui fait avancer : la personne de l'histoire,
  quand elle est à portée, passe devant tout le reste (là où « Suivre » serait), et elle
  n'est pas comptée deux fois avec les autres gens proches.
- **Aller se reposer en un appui** : quand une créature de l'équipe a moins de la moitié de
  son énergie et qu'on ne peut pas se reposer sur place, « 🛏 Se reposer · L'arène du Feu
  (60 m) » mène au campement, au village, à la ville ou à l'arène le plus proche et y
  repose toute l'équipe : un appui au lieu d'un long trajet (`Game::shelter`,
  `Command::Shelter`).
- **La boutique s'ouvre quand on parle au marchand** (« 🪙 Boutique de Morgan », toujours
  proposé quand un marchand est près) : on ne voit plus alors que ce qu'il vend et « Quitter
  la boutique ». Les achats n'allongent plus la liste des boutons en traversant un village,
  ce qui compte beaucoup avec le balayage. S'éloigner la ferme aussi (`Game::shop`,
  `Command::CloseShop`).
- **Ce qu'un service attend s'achète en un appui** : près d'un marchand, sans ouvrir sa
  boutique, un bouton « Acheter : baie épicée · 15 🪙 · pour Rei (0/2) » (avec le côté de
  l'écran du marchand) achète ce qui manque encore pour un service, tant qu'il manque et que
  les pièces suffisent ; « ↩ Annuler l'achat » suit. Un seul bouton par objet, rien d'autre
  de la boutique. La page Accessibilité réunit ces aides dans la carte « La quête à un appui ».
  Un prix garde son unité là où l'image de la pièce ne se voit ou ne s'entend pas : au
  balayage, la voix dit « 15 pièces » (`text::button_spoken`, `spoken` des boutons de la
  ffi). De même pour les distances : « (60 m) » se dit
  « 60 mètres », « 1,2 km » « 1,2 kilomètres » (metres, metros…), un « m » seul pouvant
  être lu comme une lettre ; partout où la voix lit (ce qui se passe, « Écouter » de la
  quête, du sac, du carnet, « Réécouter ») : « mûre après 200 mètres de marche »
  (`text::speakable_in`). Le niveau abrégé aussi : « Brindor (niv. 3) s'approche » se dit
  « Brindor (niveau 3) s'approche » (level, nivel). Et les progressions : « (1 / 3) » ou
  « (2/3) » se disent « 1 sur 3 » (of, de), jamais « deux tiers » ni « barre oblique »,
  « Chapitre 1 sur 11 » pour l'histoire. Les choses comptées s'accordent : « 🎁 Donner
  2 × baie douce à Camille » se dit « Donner 2 baies douces à Camille » (sweet berries,
  bayas dulces ; `text::item_plural`), l'écran gardant sa forme courte.
- **L'attaque la plus forte vient en premier** en combat, selon la créature en face
  (puissance, élément de l'attaquant, efficacité) : avec le balayage, c'est la première qui
  s'allume, un appui de moins à chaque tour (`move_strength`).
- **Tout vendre d'un appui** : dans le sac, près d'un marchand, « Vendre les 5 · +25 🪙 »
  à côté de « Vendre · +5 🪙 » dès qu'on a deux exemplaires ou plus (`Command::Sell { all }`).
- **Une vente se rachète d'un appui** : un « Vendre les 5 » touché par erreur (un spasme, un
  appui qui glisse) ne coûte rien. Tant qu'on reste près du marchand sans rien faire d'autre,
  « ↩ Racheter les 5 · −25 🪙 » vient en premier dans le sac (l'objet y reste affiché, même
  à zéro) et parmi les boutons, pour les mêmes pièces (`Command::BuyBack`, `Game::last_sale`).
- **Un « S'éloigner » par erreur se reprend aussi** : juste après avoir quitté un combat,
  « ↩ Reprendre le combat » est le premier bouton, mis en avant. Le combat revient tel qu'il
  était : la confiance gagnée, la créature au repos prête à devenir amie. Faire autre chose
  d'abord (marcher, parler…) laisse la créature repartir, comme avant
  (`Command::BackToBattle`, `Game::left`).
- **Un achat par erreur s'annule** : dans la boutique, juste après avoir acheté, « ↩ Annuler
  l'achat · +10 🪙 » (ou « Annuler les 2 achats » après plusieurs du même objet) vient en
  premier et rend toutes les pièces (`Command::Refund`, `Game::last_buy`). La page
  accessibilité du site réunit ces trois filets dans une carte « Un appui raté se répare ».
- **Les commandes tiennent toujours dans la scène** : le joystick, les boutons de vue,
  « Avancer tout seul » et la mini-carte grandissent avec « Taille des boutons et du texte »
  mais se partagent la largeur et la hauteur de la scène (unités de conteneur `cqi`). À 200 %
  sur un téléphone de 320 px, plus rien ne déborde ni ne se chevauche, en main droite comme
  en main gauche, et aucun bouton ne passe sous 44 px.
  Un nom de bouton trop long pour lui (« Acheter : baie acidulée · 15 🪙 · pour Maé
  (1/2) », 47 signes, dans la colonne étroite des grandes tailles) n'est plus coupé à la
  troisième ligne : ses lettres rapetissent pas à pas, jusqu'aux sept dixièmes, le temps
  qu'il tienne ; le bouton garde sa taille (boutons du jeu, « Plus d'actions », « Avancer
  tout seul », endroits de la grande carte, gestes du sac).
- **Une langue soignée, même sur un petit écran** : les objets ont leur article (« Tu achètes
  une baie douce », “You buy a sweet berry”, «Compras una baya dulce» ; `text::one_item`), et
  en français l'espace avant « : », « ! », « ? », « ; » et à l'intérieur des guillemets est
  insécable : la ponctuation ne se retrouve jamais seule en début de ligne. Un test relit
  les textes du jeu et du site pour que cela tienne.
- **« Ton aventure », d'un coup d'œil** : en bas du sac, sept lignes disent où l'on en est
  (« 📖 Histoire : Acte I · Chapitre 4 / 21 », « 🤝 Espèces amies : 120 / 151 », lieux de la vallée,
  quêtes, services rendus, duels gagnés, badges d'arène) : utile pour reprendre une partie
  après une pause. Le texte vient du cœur (`text::adventure`), le site et iOS
  (`KoruState.adventure`) l'affichent.
- **Les badges gagnés, nommés** en bas du sac : « 🏅 L'arène du Feu », « 🏅 L'arène des
  Fées »… (`text::badges`, `badge_list` dans la ffi et `KoruState.badgeList` pour iOS).
- **« ⚡ Jusqu'au bout » : tout un combat en un appui**. La meilleure attaque, tour après
  tour, jusqu'à ce que la créature se repose, que le combat finisse ou qu'une créature de
  l'équipe soit fatiguée ; le joueur reprend alors la main (`Command::FightOn`, 40 tours
  au plus). Un combat de 5 à 10 appuis n'en demande plus qu'un.
- **« 🤝 Jusqu'à l'amitié »** : une fois la créature sauvage au repos (elle n'agit plus), un
  appui lui tend la main autant de fois qu'il faut, sans dépenser de baie, jusqu'à ce
  qu'elle rejoigne l'équipe (`Command::BefriendOn`). Rencontrer, « Jusqu'au bout »,
  « Jusqu'à l'amitié » : un nouvel ami en trois appuis. Dès que la créature se repose, ce
  bouton passe en premier, sous le pouce, devant « Tendre la main » (une main à la fois,
  juste après) : en n'appuyant que sur le premier bouton, il faut 4 appuis par nouvel ami
  au lieu de 6, et une partie en fait 55 % de plus pour le même nombre d'appuis.
  « Jusqu'au bout » reste en deuxième : dans un combat difficile, on garde la main pour
  soigner ou changer de créature.
- **Une barre plus courte** : un seul « Faire évoluer » (la première créature de l'équipe
  qui le peut ; une fois qu'elle a évolué, la suivante prend sa place) et une seule tisane,
  pour la créature qui a le moins d'énergie. Chaque fiche de créature garde son propre
  « Faire évoluer » et toutes ses tisanes. Une équipe entière prête à évoluer faisait sept
  boutons, autant de tisanes en plus : en cours de partie, la barre passe de 17 boutons
  (médiane) à 11, et de 27 à 15 au plus. Avec le balayage, chaque bouton en moins est une
  attente en moins.
- **En combat aussi** : les créatures à envoyer attendent derrière un seul bouton,
  « 🔄 Changer de créature », qui ouvre « Envoyer… » pour chacune et « ↩ Retour au combat »
  (`Command::SwitchMenu`, comme « Voyager » pour les lieux ; une seule créature à envoyer
  garde son bouton). Une seule tisane, celle qui convient à la créature en tête. La barre
  d'un combat passe de 15 boutons (médiane) à 9, et de 19 à 13 au plus. Le choix des baies
  reste entier : la baie préférée de chaque espèce est à découvrir.
- **Une seule image par bouton** sur le site : quand le texte d'une action commence par son
  propre emoji (« ⚔ Défier Sacha », « 🪙 Boutique de Morgan », « 🤝 Jusqu'à l'amitié »),
  l'emoji prend la place de l'icône dessinée au lieu de s'y ajouter (`lead_emoji`).
- **« 🧭 Voyager »** : dès qu'il y a au moins deux lieux voisins où aller, les boutons
  « Aller à… » attendent derrière un seul bouton, qui ouvre les destinations et « ↩ Retour ».
  Partir referme le menu. La liste habituelle est plus courte, ce qui compte avec le
  balayage (`Command::Travel`, `Game::go_actions`).
- **« 👀 Autour de moi »** : de même, les « Rencontrer… » et « Ramasser… » (jusqu'à cinq
  boutons) attendent derrière un seul bouton dès qu'il y en a deux ; « Explorer » reste là
  pour le plus proche, en un appui (`Command::Around`, `Game::around_actions`). En ville,
  la liste passe de 15 à 9 boutons avec « Voyager ».
- **Les services demandés, notés pour toi** : quand quelqu'un d'un village demande un
  service, le jeu s'en souvient ; un encadré « 🤝 Services demandés » sous la quête dit qui,
  où et quoi apporter, avec ce que le sac contient déjà (« Camille, à Port-Koru : 2 × baie
  douce (1/2) », puis « prêt à donner »). Il disparaît une fois le service rendu. Rien à
  retenir de tête (`Game::asked`, `text::favors`, `favor_list` dans la ffi,
  et `KoruState.favorList` pour iOS).
- **Aller rendre un service en un appui** : quand le sac contient ce qu'une personne a
  demandé et qu'elle est loin, « 🎁 Vers Camille, à Port-Koru (1,2 km) » apparaît en tête
  de « 🧭 Voyager » ; un appui mène devant elle, et « Donner » est alors le bouton suivant
  (`Command::Bring`). Les distances ne coupent plus « m » ou « km » en fin de ligne.
- **Le village ou l'arène en un appui** : dès la première quête des villages, « 🧭 Voyager »
  propose aussi « 🏘 Vers Brumeval (2,9 km) », le village le plus proche où un service ou un
  duel attend encore, et « 🏟 Vers l'arène du Feu (400 m) », l'arène la plus proche pas encore
  gagnée (`Command::Head`, `Game::heading`). Avant, les premiers pas restent simples.
- **Les arènes continuent** : après « Le premier badge », deux quêtes de plus, « Trois badges »
  et « Le tour des arènes » (huit badges), avec où l'on en est (« 1 / 3 ») ; « 🧭 Voyager »
  mène d'un appui à l'arène la plus proche dont on n'a pas le badge. Une partie en cours
  reprend au bon endroit.
- **Qui attend le joueur, vu dans le monde** : un petit cadeau rose à ruban blanc flotte
  au-dessus de qui a un service à demander, des épées croisées au-dessus des duellistes et
  des dresseurs d'arène pas encore battus ; ils disparaissent une fois le service rendu ou
  le duel gagné. Les repères sont des modèles Rust (`model::particle("gift")`, `Director`),
  le site les dessine.
- **Les services sur la carte** : la petite et la grande carte montrent un petit cadeau rose
  🎁 là où quelqu'un attend un service, et la grande carte propose « 🎁 Un service à rendre
  · 10 m au nord-est » pour y aller d'un appui, même de loin (`Mark::Favor`, dessiné par
  `koru-view` pour le site et iOS).
- **La boutique aide à rendre service** : ce qu'un service attend passe en tête des achats,
  avec pour qui et combien on en a déjà (« Acheter : baie douce · 10 🪙 · pour Camille
  (0/2) »). Les baies épicées, qu'un service peut demander, sont enfin en vente.
- **La page d'accueil suit le jeu** : seize cartes d'accessibilité (dont le balayage par
  contacteur, « un appui suffit », peu de boutons à la fois, les trois modes, le rappel de
  pause, les appuis répétés ignorés, le contraste élevé et « Voyager » qui guide en un appui) et, dans
  les systèmes de jeu, les arènes et les pièces avec les marchands, en trois langues.
- **Le t-shirt et la nage** : la texture des hauts est unie ; ils sont ombrés en Rust
  (`people::shade_cloth` : coutures à l'ourlet, au col et aux manches, ombres sur les
  côtés et sous les bras, plis à la taille) pour avoir du volume. En nageant, le dos, les
  bras et la tête sortent de l'eau (les épaules aussi sur place), sans ombre sur l'eau.
- **Une vraie coupe de t-shirt** : les hauts des hommes sortaient du convertisseur en
  boîte, tombant tout droit depuis la largeur des épaules. Au chargement
  (`people::refit_tops`), sous les aisselles, chaque anneau du haut est ramené vers le
  buste avec un peu d'aisance (plus vers l'ourlet), lissé, puis tombe droit depuis les
  hanches en recouvrant le pantalon ; les manches et les épaules ne bougent pas. Un test
  vérifie la taille plus fine que la poitrine et l'ourlet par-dessus le jean.
- **Jusqu'au niveau 500** : les créatures ne s'arrêtent plus au niveau 30 ; les
  créatures sauvages montent elles aussi avec la distance au campement, jusqu'à 500.
- **Une grande carte** : le bouton 🗺️ sous le sac ouvre, par-dessus le monde, une carte
  de 160 m autour (au lieu de 60), grande comme l'écran : un toucher moins précis suffit
  pour choisir où aller, et elle se referme quand le personnage part. Même dessin en Rust
  (`map::map_around`, `map::BIG_RADIUS`) ; iOS l'obtient avec
  `mapImage(size:turn:radius:)` (`koru_game_map_image` et `koru_director_head_for_map`
  prennent le rayon).
  Sous la carte, **un bouton par endroit où aller** : le plus proche de chaque sorte
  (l'histoire, une créature sauvage, une déjà amie, quelqu'un, un objet, un véhicule,
  une maison), avec la distance et la direction (« 🐾 Créature sauvage · 20 m au
  nord-est ») : un seul appui, au clavier ou avec un lecteur d'écran, sans viser. Fait
  en Rust (`map::places`), donné à iOS par `koru_game_map_places`
  (`mapPlaces(radius:)`), le personnage y va par `koru_director_head_for`.
- **Moins de batterie, moins de chaleur** : le monde 3D ne se redessine qu'à 30 images
  par seconde quand quelque chose bouge (marche, combat, caméra, un doigt sur l'écran),
  15 juste après, 10 quand tout est immobile depuis quelques secondes, et plus du tout
  quand il est hors de l'écran ; la netteté baisse si un appareil peine. Les dessins
  du bestiaire ne s'animent plus (3 600 animations tournaient en continu sous le jeu),
  ne sont dessinés que quand on les voit, et les décorations de la page s'arrêtent
  pendant qu'on joue. La partie n'est plus enregistrée à chaque pas : toutes les
  3 secondes pendant une marche, aussitôt pour tout le reste, et quand la page se cache.
- **Un sac** : un bouton 🎒 sous la carte (avec le nombre d'objets) ouvre le sac par-dessus
  le monde, rangé en poches — Baies, Tisanes, Graines. Pour chaque objet : combien il y
  en a, à quoi il sert, et un bouton pour chaque chose possible maintenant (offrir une
  baie en combat, donner une tisane à une créature fatiguée, une graine à qui veut
  grandir) ; ces choix viennent du jeu (`Game::bag`).
- **Une évolution qu'on voit** : la créature s'élève, tourne et brille, son ancienne et sa
  nouvelle forme alternent de plus en plus vite dans un anneau de lumière, puis la
  nouvelle jaillit dans une gerbe d'étoiles ; la caméra s'approche et tourne autour,
  du côté opposé au personnage. Sur le site, un éclair blanc et « Koruval ✨ Koruval Alpha ». En
  mode calme : seulement le changement et quelques étincelles.
- **Des gens partout** : en plus des villages, des voyageurs parcourent tout le monde,
  environ un tous les 45 m (jamais dans l'eau ni collés au campement) ; on peut leur
  parler comme aux villageois. Ils ont **deux douzaines de phrases** (`tales::villager`),
  dont la moitié apprend un peu le jeu avec les mots de ses boutons : pêcher au bord de
  l'eau (ça mord davantage sous la pluie), l'arc-en-ciel après l'averse, deux baies près
  du feu pour une tisane, le potager qui mûrit pendant qu'on marche, plonger en eau
  profonde, « Avancer tout seul » pour une main qui se fatigue, la grande carte en un
  appui, racheter au même prix, se reposer au campement, caresser ses créatures, les
  trois dresseurs avant le champion d'une arène. Hors de leur chapitre, les huit
  personnes de l'histoire disent **trois choses chacune**, tour à tour (`Line::Chat`
  porte le compte des conversations) : Maël avoue que Mamie Aroha le trouve impatient,
  Hine conseille d'écouter son corps, Rongo parle du phare de Port-Koru… Les dresseurs
  qui proposent un duel ont **chacun leur façon** de défier et de féliciter, parmi
  quatre (« On s'entraîne ensemble ? Personne ne perd rien, promis. », « Tu as gagné, et
  avec le sourire. C'est comme ça que j'aime perdre. ») : toujours la même pour une même
  personne (`story::voice`).
- **Rien ne se perd** : la partie et la fin du journal sont enregistrées dans le
  navigateur (`localStorage`) à chaque geste ; le navigateur est prié de les garder
  (`navigator.storage.persist`), et une sauvegarde illisible est mise de côté au lieu
  d'être écrasée.
- **La partie dans un fichier** : au bas des réglages, « Ta partie dans un fichier »
  permet de la garder (« Garder la partie dans un fichier », `koru-partie-2026-12-09.json`)
  pour la reprendre sur un autre téléphone ou ordinateur, ou après avoir vidé le
  navigateur ; rien n'est envoyé sur Internet. « Reprendre une partie depuis un fichier »
  la lit et la décrit d'abord en une ligne (« Acte II · Chapitre 9 / 21 · Koruval niv. 17 · 2 badges ·
  1 espèce amie », `text::save_summary`) ; « Non, garder la partie en cours » vient en
  premier, puis « Jouer cette partie (elle remplace celle en cours) ». Un fichier qui
  n'est pas une partie, ou qui vient d'une version plus récente, est refusé sans rien
  changer. En français, anglais et espagnol.
- **Une nouvelle partie demande d'abord** : « Nouvelle partie » ne s'efface plus par un
  second appui au même endroit (un tremblement, un spasme suffisaient à perdre toute la
  partie). Le bouton laisse place à ce qui serait effacé (« La partie en cours sera
  effacée : Acte I · Chapitre 5 / 21 · Koruval niv. 4 · 1 badge · 1 espèce amie », avec le conseil
  de la garder d'abord dans un fichier), puis à « Non, garder la partie en cours », en
  premier, et « Oui, effacer et recommencer ». Le monde en 3D montre aussitôt la
  nouvelle partie.
- **Ces messages s'écoutent** : avec « Lire à voix haute », la voix dit la partie trouvée
  dans un fichier, un fichier refusé, et ce que « Nouvelle partie » effacerait
  (« Chapitre 5 sur 11, Koruval niveau 4, 1 badge… » : « niv. » se dit « niveau » même
  quand il ne se coupe pas de son nombre), et « Réécouter » les redit. La carte « Un
  appui raté se répare » de l'accueil le dit aussi.

**Le monde n'a pas de bord, et il a dix régions** ([`lands.rs`](game/core/src/lands.rs),
[`atlas.rs`](game/core/src/atlas.rs)). La vallée est au cœur du **Val des Origines** ; tout
autour s'étendent les neuf autres, jusqu'à 200 km dans chaque direction, tirées d'un bruit
déterministe : la même graine donne toujours le même paysage. Chacune a son relief, sa
lumière, sa brume, ce qui flotte dans son air, trois ou quatre sous-zones, son village, ses
créatures et son histoire :

| Région | On y trouve | Gardien | Le terrain aide |
|---|---|---|---|
| **Le Val des Origines** | plaines, forêts, collines, lacs | Auralion | Végétal, puis Lumière |
| **Les Hautes Brumes** | crêtes, pinède, lande aux vents | Altérian | Air, puis Foudre |
| **Les Néréides** | îles, récif, grand bleu | Thalassor | Eau, puis Glace |
| **La Sylve Noire** | haute futaie, bois aux spores, clairières | Sylvarque | Végétal, puis Ténèbres |
| **Les Cendres Rouges** | plaine de cendres, coulées, fumerolles, un volcan | Cendrak | Feu, puis Pierre |
| **Le Royaume Blanc** | neiges, glacier, lac gelé | Nivélor | Glace, puis Lumière |
| **Les Sables d'Obsidienne** | dunes noires, canyon, oasis | Obsidrake | Pierre, puis Feu |
| **Les Villes d'Azur** | quais et canaux, jardins suspendus, ateliers | Magnor | Foudre, puis Pierre |
| **Les Abysses** | galeries, salle des cristaux, lac noir | Umbryss | Ténèbres, puis Eau |
| **Les Terres de l'Éveil** | dérive, grande floraison, faille | Originéa | Fée, puis Lumière |

![Les dix régions : le domaine du gardien, puis une trace](game/view/previews/lands.png)

- **Chaque région a son enquête**, toujours en cinq étapes : écouter la personne qui veille
  sur elle, dans son village ; observer deux **traces** (une épave, un observatoire, une
  cité enfouie…), dont la seconde dit ce que le gardien craint ; **apaiser le gardien**, qui
  change de forme et de terrain pendant le combat ; revenir le raconter. Rien ne se rate et
  rien ne se perd. Le dernier gardien attend que les neuf autres soient en paix.
- **Une conséquence qui reste** : une fois le gardien apaisé, son domaine s'illumine et les
  créatures légendaires de la région sortent partout chez elles.
- **À une main** : « Les dix régions », sous la grande carte, dit où en est chaque enquête et
  y mène d'un appui, quelle que soit la distance. Les traces (un œil) et les gardiens (un
  cercle de pierres) sont sur la carte, qui prend la couleur de la région.
- **Les espèces ont leurs régions** (colonne `regions` du registre) : on ne croise dans une
  région que celles qui y vivent, et la fiche du bestiaire le dit.
- **Le terrain compte** : les attaques de l'élément du lieu frappent un peu plus fort, des
  deux côtés, et le bouton le montre (⛰️) avant de choisir.
- Plus on s'éloigne du campement, plus les créatures sont fortes. Les parties commencées
  avant reprennent où elles en étaient.
- **Les règles** ([`world.rs`](game/core/src/world.rs), [`game.rs`](game/core/src/game.rs)) :
  `land_at()`, `biome()`, et `wander()` qui fait apparaître créatures et objets autour du
  joueur et oublie ceux restés loin derrière.
- **Les paysages** ([`realms.rs`](game/view/src/realms.rs)) : le relief, les couleurs, le
  ciel et le décor de chaque région, mêlés aux frontières sans aucune marche.
- **Le monde bouge avec toi** ([`tidings.rs`](game/core/src/tidings.rs)). Tous les 500 m
  parcourus, le directeur du monde regarde où tu es et peut faire arriver quelque chose :
  une **migration** (une espèce venue d'ailleurs), la **saison des petits** (plus faciles à
  apprivoiser), un **rassemblement**, les **eaux qui montent** après la pluie, une **grande
  floraison** (deux fois plus de baies), un **vestige** à trouver, une **fête** au village
  (services et duels payés double), une **pénurie** à soulager, un **frisson de la Trame**
  (les créatures rares et légendaires sortent) ou, quand un gardien est apaisé, le
  **renouveau** de sa région. Chacun a ses conditions, ses régions, son poids, sa durée et
  son temps de repos ; le choix vient de la graine de la partie, sans réseau. Le temps est
  le chemin parcouru, jamais une horloge : jeu fermé, rien ne se perd, et aucune quête
  n'en dépend. Les « Nouvelles du monde », sous la grande carte, y mènent d'un appui.
- **La 3D par parcelles** ([`chunk.rs`](game/view/src/chunk.rs)) : le terrain est découpé
  en parcelles de 32 m, construites à la demande. Le directeur dit quelles parcelles
  charger et lesquelles oublier selon la position et la distance de vue
  (`Director::chunk_work`) ; le navigateur et les applis (`koru_director_chunk_load`,
  `koru_director_chunk_drop`, `koru_view_chunk`) n'en gardent que quelques-unes en
  mémoire, quelle que soit la distance parcourue.

**Les attaques se voient** : l'attaquant s'élance, des projectiles de son élément volent
en arc jusqu'à la cible (feuilles, gouttes, étincelles, galets, orbes de lumière,
tourbillons), puis éclatent à l'impact pendant que la cible est secouée. La chorégraphie
est décidée en Rust ([`stage.rs`](game/view/src/stage.rs)).

Dans le navigateur, la page **Jouer** affiche ce monde en 3D avec un moteur WebGL 2 écrit
en Rust ([`src/client/gl.rs`](src/client/gl.rs), [`world3d.rs`](src/client/world3d.rs)) : les
mêmes modèles, animations et éclairage que les aperçus. Sans WebGL 2, la scène 2D reste.
Forêts, ruisseau, faune, herbe au vent, attaques qui volent, caméra et lumière viennent
du directeur Rust ([`director.rs`](game/view/src/director.rs)) ; le shader reproduit
l'éclairage, la brume, le sol peint, l'eau animée et le fondu des décors devant la caméra.

| | |
|---|---|
| ![Le monde ouvert, la prairie](game/view/previews/open-meadow.png) | ![Le monde ouvert, le campement](game/view/previews/open-camp.png) |

**Le cycle du jour** ([`open.rs`](game/view/src/open.rs), `environment_at`) : une journée
dure 24 minutes de jeu, de la fin de matinée à un soir doré (horizon pêche, ciel lavande,
soleil chaud et plus bas) puis de nouveau le matin. Jamais de nuit : tout reste aussi
lisible. Le ciel est dessiné en 24 étapes (`sky:Meadow:dome:18`) et la lumière passe de
l'une à l'autre en douceur ; la grotte reste la même à toute heure. Le directeur Rust le
décide : le navigateur l'affiche sans rien changer.

**Les averses** (`Game::raining`, [`open.rs`](game/view/src/open.rs) `rainy`) : le cœur
du jeu fait pleuvoir 300 m sur chaque 1,5 km parcourus (`Game::walked`, enregistré avec la
partie), jamais dans la grotte. « 🌧 Il se met à pleuvoir : les créatures de l'eau sortent,
et ça mord davantage » est dit (et lu à voix haute), puis « 🌤 La pluie s'arrête ». Sous la
pluie, les créatures de l'eau sortent davantage (dans la vallée comme dans les terres
sauvages) et mordent plus souvent à la ligne. L'image suit la même règle : la pluie arrive
et repart en vingt secondes, le ciel grisonne (`sky:Meadow:dome:18:r4`, quatre niveaux), le
soleil pâlit, la brume se rapproche sans jamais gêner la lecture, et des traits de pluie
tombent autour du joueur (le modèle `rain`, animé par `Anim::Fall` que Rust calcule pour le
navigateur). Avec « réduire les animations », le ciel grisonne mais rien
ne tombe.
Le temps est aussi dit en mots, pas seulement montré : tant qu'il pleut, une pastille
« 🌧 Il pleut » (« It's raining », « Llueve ») reste sous le nom du lieu, sur le site et pour
Swift (`KoruState.raining`, `label("raining")`) ; le
lecteur d'écran la lit avec le lieu.

**Le potager du campement** (`Command::Plant`, `Command::Harvest`, `Game::garden`) : à
quelques pas du feu, près du Grand Koru, un carré de terre attend trois baies. Un seul
bouton, « Planter une baie douce » (la baie dont le joueur a le plus), puis la baie
pousse pendant qu'il marche : après 200 m, « 🫐 Au potager du campement, la baie douce est
mûre » est dit, où qu'il soit, et « Cueillir au potager » en donne trois. Une activité
calme, sans rien viser ni rien faire à temps, qui rapporte de quoi soigner ou vendre.
Rien à retenir : tant qu'une baie pousse, « Ton aventure » (dans le sac, sur le site et
pour Swift) le dit, « 🌱 Potager : mûre dans 120 m » ou « 2 baies mûres à
cueillir, la suivante dans 80 m » (`text::garden`).
L'image suit (`garden:bed`, puis une pousse, un petit buisson, un buisson chargé de baies
de la couleur de la baie), sur le site ; rien ne pousse sur le carré.
Pas besoin de se souvenir du chemin : dès qu'une baie est mûre et que le joueur est loin,
un violet 🫐 marque le potager sur la petite carte et la grande (au bord quand il est plus
loin, `Mark::Garden`), « 🫐 Baies mûres au potager » s'ajoute aux lieux de la grande carte,
et « 🫐 Retourner au potager » (`Command::ToGarden`, parmi les destinations de « Voyager »)
l'y ramène d'un seul appui, où « Cueillir au potager » l'attend.

**Les tisanes du feu de camp** (`Command::Brew`, `Game::at_fire`) : une bouilloire pend
au-dessus du feu du campement. Une fois les premiers pas passés (ils restent simples), un
seul bouton y fait infuser les baies : « ☕ Infuser une tisane (2 baies) » (elle redonne
30 d'énergie), ou, quand le sac tient une baie de chaque sorte, « ☕ Infuser une grande
tisane (3 baies) » (toute l'énergie). Les baies du potager deviennent de quoi soigner
l'équipe loin du camp, sans boutique ni rien à retenir ; le jeu prend les baies que le
joueur a en plus grand nombre.

| | |
|---|---|
| ![Le potager du campement](game/view/previews/open-garden.png) | |

**L'arc-en-ciel** (`Game::rainbow`, `Event::Rainbow`) : juste après chaque averse, pendant
80 m, un arc-en-ciel se lève au-dessus de l'horizon, une fois le ciel dégagé (le modèle
`rainbow`, sept bandes douces, hors de la brume comme le ciel). « 🌈 Un arc-en-ciel ! Tant
qu'il brille, les créatures rares se montrent davantage » est dit et lu à voix haute, et la
pastille « 🌈 Arc-en-ciel » remplace « 🌧 Il pleut ». Sous l'arc-en-ciel, les créatures
rares sortent trois fois plus souvent dans les terres sauvages, et, dans la vallée, une
fois sur deux toutes les espèces du lieu ont la même chance. Jamais dans la grotte.

**Le rendu** ([`nature.rs`](game/view/src/nature.rs)) : relief lisse, herbe en touffes,
fleurs, buissons à baies, arbres et pins, champignons, rochers moussus, papillons, ciel en
dégradé avec soleil et nuages, montagnes à l'horizon. L'éclairage est le même partout
(WebGL, aperçus) : couleurs linéaires, lumière du ciel et du sol, soleil « toon »
adouci, reflet brillant sur les créatures, liseré de contre-jour, brume du lieu, courbe
filmique, contour sombre autour des créatures et des décors, vignettage léger.

Dans le navigateur : caméra basse derrière la créature (horizon, ciel et montagnes
visibles), champ de vision élargi sur un téléphone tenu droit, **herbe épaisse qui ondule
au vent** autour du joueur (immobile si « réduire les animations » est activé), sol
peint d'un grain fin, ombres douces sous les arbres et les rochers, campement avec tente
rayée, feu de camp entouré de pierres et rondin pour s'asseoir. En combat, la caméra
passe par-dessus l'épaule de l'allié et l'herbe s'écarte autour des deux créatures.

| | |
|---|---|
| ![Le campement, dans le navigateur](game/view/previews/web-camp.png) | ![Un combat, dans le navigateur](game/view/previews/web-battle.png) |

**La végétation** couvre tout le monde : forêts (feuillus, bouleaux, pins, arbres en
fleurs ou chargés de fruits, avec buissons à baies, fougères et champignons en
sous-bois), bosquets et arbres isolés, bordures de fleurs le long des chemins, prairies
fleuries d'une couleur dominante, roseaux sur les berges et nénuphars sur le lac, herbe
partout. Les décors sont rangés par blocs de 24 m : le moteur ne dessine que ceux qui
sont proches et devant la caméra.

**La faune** ([`life.rs`](game/view/src/life.rs)) anime le monde sans être des
créatures du jeu : vols d'oiseaux qui tournent haut dans le ciel, lapins qui sautillent
autour de leur terrier, cerfs et renards qui se promènent et s'arrêtent, canards sur le
lac et les bassins, poissons qui sautent hors de l'eau, grenouilles sur les berges,
libellules au ras de l'eau, abeilles au-dessus des fleurs. Leur place à chaque instant ne
dépend que du temps et de la position du joueur : lapins, cerfs et renards s'écartent
quand il approche. Avec « réduire les animations », tout reste immobile.

**Les détails** : un panneau indicateur là où chaque chemin quitte le cœur d'une région,
des lanternes le long des chemins (elles brillent la nuit, au lac), une clôture sur le
chemin du campement à la prairie, des cailloux en bordure des chemins, des pierres de
gué dans le ruisseau, des souches et des troncs moussus en forêt, un tonneau et une
caisse près de la tente.

![La prairie, dans le navigateur](game/view/previews/web-meadow.png)

**Le ruisseau** traverse l'est du monde : il naît sous les falaises, longe le cœur de
la rivière sans couper aucun chemin et finit dans un étang au sud. Son lit et ses berges
sont creusés dans le relief, l'eau descend toujours, des roseaux poussent sur les rives
et, dans le navigateur, des rides et des reflets suivent le courant.

| | |
|---|---|
| ![Le monde vu du ciel](game/view/previews/world-aerial.png) | ![Le long du ruisseau](game/view/previews/open-stream.png) |
| ![Le même ruisseau sous une averse](game/view/previews/open-rain.png) | ![Puis l'arc-en-ciel](game/view/previews/open-rainbow.png) |

### L'histoire et les gens du monde

**Les Chroniques de l'Éveil** ([`story.rs`](game/core/src/story.rs) pour les règles,
[`script.rs`](game/core/src/script.rs) pour toutes les répliques en français, anglais et
espagnol, [`tales.rs`](game/core/src/tales.rs) pour les lire) : un prologue, vingt et un
chapitres en cinq actes, six choix et trois fins, d'après le cahier des charges 2.0.

**Le prologue** : au bord du campement, une lueur bat au pied d'une pierre gravée. Koruval
est là, blessé : il ne peut pas se lever seul. Trois façons de l'aider, aucune mauvaise ;
puis on touche le symbole ensemble, la Trame s'éveille, et Koruval suit. Quatre ou cinq
appuis sur le premier bouton (« ➜ Vers la lueur », un choix, « ✔ C'est décidé », « ✋ Toucher le
symbole »). Les parties d'avant ne le rejouent pas (`Game::begin` le commence,
`Game::new` est la partie juste après).

| Acte | Chapitre | Qui | Ce qu'il faut |
|---|---|---|---|
| **I. L'Éveil** | 1 | Mamie Aroha, au campement | lui parler |
| | 2 | **Maël**, le rival, dans la prairie | le battre (1 créature, niv. 4, faible face à la tienne) |
| | 3 | Tama, le meunier de **Brumeval** | une créature d'eau |
| | 4 | **Séréna**, la cartographe, sur la colline de l'est | avoir vu le lac |
| | 5 | Séréna, dans la grotte | calmer Lithor (2 formes, niv. 8–9) |
| **II. Les Terres brisées** | 6 | Maël, à l'ouest de chez Séréna | le battre (2 créatures, niv. 9–10) |
| | 7 | Le capitaine Rongo, à **Port-Koru** | une créature de tête niveau 12 |
| | 8 | Hine, la guérisseuse de **Pierrefeu** | huit espèces amies |
| | 9 | Hine | **choix** : le troupeau |
| | 10 | Maël, au sud de Pierrefeu | le battre (3 créatures, niv. 15–16) |
| **III. La Vérité enfouie** | 11 | **Oran**, sur la route du sommet | Koruval qui a évolué, dans l'équipe ou au refuge |
| | 12 | Séréna, au sommet | calmer Arkhéon (2 formes, niv. 18–19) |
| | 13 | **Le Conservateur**, aux falaises | **choix** : les archives |
| **IV. Le Dernier Équilibre** | 14 | Maël | le battre (3 créatures, niv. 21–23) |
| | 15 | Mamie Aroha | **choix** : le village à aider d'abord |
| | 16 | Maël, au village choisi | calmer la bête du village (Ondrake, Fulgure ou Glacéron, niv. 23–24) |
| | 17 | Séréna | **choix** : la balise |
| | 18 | Oran, au Grand Koru | le retrouver ; ceux qu'on a aidés sont venus |
| **V. L'Éveil de la Trame** | 19 | Le Conservateur | le battre (3 créatures, niv. 25–27) |
| | 20 | Maël | calmer **Ruptéor** (3 formes, niv. 25–27) |
| | 21 | Mamie Aroha | **choix** : ce que devient la Trame |

**Les choix** (`Need::Choice`) : l'action de la scène, puis trois réponses. Toucher une
réponse dit d'abord ce qu'elle entraîne ; il faut ensuite « ✔ C'est
décidé », et « ↩ Réfléchir encore » ou « ↩ Répondre plus tard » sont toujours là. Une main qui glisse ne décide donc de rien. S'éloigner ferme la
question, revenir la pose à nouveau, et « 🔊 Écouter » la relit. Rien n'est minuté.

**Les trois fins** (`story::Path`) : la **Résonance partagée**, le **Gardiennage**, la
**Libération**. Chacune s'ouvre avec deux réponses dans son sens au fil des actes, ou avec
une seule et ce qu'on a fait à côté : trois personnes aidées pour la première, deux badges
pour la deuxième, vingt espèces amies pour la troisième. Il y en a toujours au moins une d'ouverte. À partir de
l'acte III, « Relire l'histoire » les montre avec ce qui les ouvre (« ✔ » quand c'est fait,
`tales::paths`) : pas de condition cachée. L'épilogue raconte ce que deviennent les
villages, Maël, Le Conservateur et les archives selon les choix, et chacun a ensuite
quelque chose de nouveau à dire.

**Les créatures à calmer** (`Need::Boss`) changent de forme pendant le combat
(« Formes à calmer : ● ○ ») ; on ne peut pas les adopter. Perdre ramène au campement, sans
rien retirer.

**Le Grand Koru se voit** ([`great.rs`](game/view/src/great.rs)) : la fougère géante
pousse au bord du campement, sur la droite du chemin de la prairie. Enroulée et terne au
début, elle se déroule un peu à chaque chapitre, et s'ouvre, lumineuse, avec des lucioles,
quand l'histoire est finie : verte et or, bleue ou couleur d'aube selon la fin (clé de
dessin `great_koru:N` ou `great_koru:N:fin`, la même pour le site et les applis). La pierre
au symbole reste à son pied (`sign:lit` pendant le prologue, `sign:dim` ensuite).

**Les combats contre Maël** : « ⚔ Défier Maël » lance le combat ; il envoie ses créatures
l'une après l'autre (`Event::RivalSends`), chacune rapporte de l'expérience, et ses
créatures sont ses amies : on ne peut pas les adopter. Pendant le combat, « Équipe de Maël : ● ● ○ » remplace la jauge
de confiance (une pastille pleine par créature qui lui reste), et sa créature se tient
devant lui, Maël visible derrière. Perdre ne coûte rien (retour au
campement, Maël attend). Il grandit avec l'histoire, de la rivalité à l'amitié ; après le
dénouement il reste près de sa grand-mère, et propose une **revanche** à volonté (« ⚔ Revanche contre
Maël ») : sa dernière équipe, au niveau de la créature de tête, et une grande tisane et
deux baies douces à chaque victoire.

**Les parties d'avant** reprennent au même endroit de l'histoire, sans rejouer un chapitre
déjà récompensé (`Story::upgraded`, `STORY_VERSION` 3). Celles qui étaient au dénouement ou
qui l'avaient passé reprennent à l'acte III. Si elles n'ont pas fait les premiers choix, les
trois fins leur sont ouvertes.

**Jouer d'une main** : quand la prochaine personne de l'histoire est loin, le bouton
**« ➜ Vers Tama (150 m) »** (`Command::Follow`) fait marcher vers elle, 80 m par touche,
sans joystick, et s'arrête juste devant ; si un chapitre demande d'abord de voir un lieu
(le lac), il mène au lieu, et jusque dedans (avant, il s'arrêtait au bord, dans la
grotte voisine : le lac n'était jamais vu et le bouton disparaissait).

**Toute l'histoire d'un seul doigt** : appuyer seulement sur le premier bouton (celui sous
le pouce, le premier allumé au balayage) fait jouer le prologue et les vingt et un chapitres, en 550 appuis
environ, sans perdre encore et encore. Avant, « Explorer » passait toujours devant : on
explorait sans fin, et l'histoire ne dépassait pas le chapitre 2. Maintenant :
- quand le chapitre peut avancer tout de suite, son bouton passe devant « Explorer » ;
- quand il attend quelque chose qu'un appui donne, ce bouton-là passe devant : « 📖 Chercher
  une créature d'eau » pour Tama (mène là où vit la première, la rivière), « En tête » pour
  une créature qui a déjà le niveau demandé par Rongo, « Faire évoluer » Koruval pour Oran
  (`Game::story_need_action`) ;
- le duel avec Maël passe devant une fois la créature de tête à trois niveaux au plus de sa
  plus forte ; avant, explorer l'entraîne d'abord (sans ça, on pouvait perdre trente fois
  de suite contre lui). Il reste proposé juste en dessous ;
- et quand il n'y a rien à explorer ici (au campement après une défaite, au bord du lac),
  « 📖 S'entraîner à la prairie » mène à la région voisine la plus douce où vivent des
  créatures (`Game::training_go`), à la place d'« Explorer » : la quête du moment et le
  repos passent toujours devant. Avant, une partie sur trente retournait voir Maël depuis le
  campement et perdait trois cents fois de suite, bloquée au chapitre 4.

Un test joue ainsi trente parties jusqu'au bout, deux en mode difficile
(`one_finger_on_the_first_button_plays_the_whole_story`).
Sur le site, ce premier bouton est toujours en vert, quel qu'il soit.

**Les quêtes aussi, d'un seul doigt** : le bouton qui fait la quête du moment passe juste
après l'histoire (quand elle peut avancer), devant « Explorer » : « 📜 Vers l'eau » puis
« Pêcher », le potager (« 🫐 Retourner au potager » sort aussi du menu « Voyager »), le feu,
« Chercher » l'espèce demandée, et pour les services, les duels et les badges le village
ou l'arène à rejoindre puis la personne à qui parler (`Game::serves_quest`). Tant que
quelqu'un attend ici, pas de « Vers » un autre village : avant, on faisait l'aller-retour
entre Brumeval et Port-Koru sans parler à personne. Explorer reste en tête quand c'est la
quête elle-même (apaiser, remplir le bestiaire). En 4 000 appuis sur le premier bouton,
une partie fait maintenant 16 à 19 quêtes sur 24, dont trois badges d'arène ; avant, elle
s'arrêtait à la troisième (la pêche). Une équipe toute fatiguée n'a plus de bouton
« Défier » (le duel était refusé). Pour le tour des arènes, quand toutes celles d'alentour
sont gagnées, « Vers » la suivante la cherche deux puis quatre fois plus loin : avant, rien
n'y menait passé le cinquième badge et le premier bouton explorait pour toujours. En 8 000
appuis, trente parties sur trente gagnent les huit badges et font 23 quêtes sur 24 (la
dernière, se lier d'amitié avec toutes les espèces, est sans fin).

**Se reposer d'abord** : quand une créature de l'équipe a moins de la moitié de son
énergie, « Se reposer » (ou « S'abriter », le chemin du refuge le plus proche) passe devant
tout le reste, l'histoire, les duels et « Explorer ». Avant, plus de la moitié des combats
d'un seul doigt commençaient épuisés, et c'est là que presque tous étaient perdus : sur
vingt parties de 6 000 appuis, 539 défaites avant, 24 maintenant. Pour la quête des
services, c'est quelqu'un qui n'a pas encore été aidé qui compte : « Vers » mène au village
où vit une telle personne (avant, un seul doigt aidait la même villageoise trois cents
fois), et ce qu'un service demande, vendu sur place, passe devant (« Acheter ») ; son
« Rembourser » attend plus bas, puisque c'était voulu (avant, acheter puis rembourser
tournait en boucle).

**Le premier bouton dit pourquoi** : quand il passe devant ce que demande l'histoire, il
l'explique. « 🛏 Se reposer » porte « énergie basse » sur sa petite ligne (comme l'efficacité
d'une attaque), et « 🔊 Écouter » commence par la raison : « Une créature a peu d'énergie :
repose-toi d'abord. », « Maël est encore trop fort : entraîne-toi d'abord. »
(`text::first_why`). Sans ça, on entendait « parle à Maël » pendant que le bouton vert disait
autre chose.

**Annuler une évolution** : évoluer ne se défaisait pas, et une main qui glisse sur le
bouton voisin suffisait. Juste après, « ↩ Annuler l'évolution » (le nom de la créature sur
sa petite ligne) la rend comme avant, sur la barre et sur sa carte, comme « Racheter »
après une vente ou « Revenir au combat » (`Command::Unevolve`). Il vient en deuxième, pas
en premier : sinon, d'un seul doigt, on évoluait pour l'histoire puis on annulait sans fin.
Le moindre autre appui garde la nouvelle forme.

De même pour une tisane ou une **graine d'éveil** donnée hors combat (la graine attend sur
la barre, et c'est une récompense rare) : juste après, « ↩ Annuler » (la chose sur sa
petite ligne) la remet dans le sac et rend la créature comme avant, niveau compris
(`Command::UndoItem`). En combat, non : la créature sauvage a déjà joué son tour.

Le bandeau indique le chapitre (« Acte I · Chapitre 3 / 21 ») et **« Relire l'histoire »** déroule
tout ce que les gens ont dit jusque-là, à son rythme (`tales::recap`) : rien n'est perdu
si un message passe trop vite. Les applis reçoivent les mêmes lignes du jeu (`story.recap`).

Chaque chapitre a sa récompense ; rien ne peut être raté. Un **« ! » doré** flotte au-dessus
de la personne à aller voir, le bandeau du haut dit où aller, et toucher quelqu'un fait
marcher jusqu'à lui puis lui parler (`Command::Talk`).

**Le monde est habité** : une ville (Port-Koru : place pavée, fontaine, marché, mairies,
une vingtaine de maisons, un phare), des villages autour de leur puits, et des **maisons
isolées** dans les Terres sauvages, toujours aux mêmes endroits, de plus en plus loin. Leurs
habitants ont un nom et quelque chose à dire, qui change d'une fois à l'autre. Les
maisons ([`village.rs`](game/view/src/village.rs)) ont huit styles (murs, colombages,
toits, volets) ; la terre est aplanie sous les villages et rien n'y pousse ni n'y rôde.
Les habitants sont des personnages parmi les 250, dessinés comme le joueur.

**Où trouver chaque créature** (`game::habitat`, `text::habitat`) : chaque fiche du
bestiaire, même une silhouette encore inconnue, dit où la chercher, d'après les règles
mêmes de l'apparition des créatures : les lieux qui l'abritent, les terres de son élément,
l'eau pour celles de l'eau (pêche, plongée, pluie) et sa rareté (« 🔎 Où la trouver : la
rivière, la grotte, le lac aux lucioles ; les lacs ; au bord de l'eau, et partout sous la
pluie. »). Les rares sortent plus sous un arc-en-ciel, les légendaires très loin du camp
ou en plongée. Sur le site et pour Swift (`KoruBeast.habitat`).
Sous chaque créature qui n'est pas encore une amie, **« 🧭 Chercher »** (`Command::Seek`)
y emmène d'un seul appui : au plus proche des lieux qui l'abritent ou des terres de son
élément (cherchées cercle après cercle, tous les 100 m jusqu'à 4 km ; loin du camp pour
une légendaire), puis le jeu revient au monde. « 🧭 En route vers la rivière, où l'on peut
croiser une créature encore inconnue : ouvre l'œil ! » ; déjà sur place, il le dit. Moins
d'exploration au joystick, pour une main qui se fatigue. Sur le site et pour
Swift (`KoruBeast.seek`).

### Les créatures du joueur

- **Une équipe de 7 créatures**, dans l'ordre que le joueur veut, **à tout moment** :
  en tête, monter, descendre. En combat, changer la créature de tête compte comme un
  remplacement (la créature sauvage joue son tour), déplacer les autres est libre.
- **Le refuge** accueille les autres ; hors combat, une créature y va ou en revient d'un
  geste.
- **Le bestiaire** liste les 151 espèces : inconnue (silhouette, avec son numéro :
  « Créature inconnue n° 12 », pour que les boutons « Chercher » et « Écouter » de chacune
  aient un nom différent au lecteur d'écran, et la voix dit « numéro 12 » ;
  `SpeciesId::number`, `text::unknown_numbered`), vue ou amie, avec sa
  description, son ou ses éléments, sa rareté (★ peu commune, ★★ rare, ★★★ légendaire)
  et combien voyagent avec le joueur. **Quatre étagères** au-dessus de la liste, « Toutes »,
  « Amies », « Vues » et « À trouver », chacune avec son nombre, pour ne pas faire défiler
  151 espèces d'une main (`Shelf`, `Shelf::keeps` dans le cœur ; la ffi donne `shelf` à chaque
  espèce et la liste `shelves` ; site et iOS). Sur le site, une étagère montre
  **24 cartes à la fois**, puis « Voir la suite (127) » en ajoute 24 (`BEAST_PAGE`) ; changer
  d'étagère repart des 24 premières. Avant, « Toutes » posait toutes les cartes sous le jeu :
  60 000 pixels à faire défiler avant les réglages et 25 000 éléments pour le téléphone ; la
  page en fait maintenant 10 500 et 2 600. Et au-dessus du jeu, à côté de « 🔊 Écouter »,
  un bouton **« Réglages »** mène d'un appui aux réglages d'accessibilité (sous l'équipe et
  le bestiaire, ils demandaient un long défilement d'une main) ; en haut des réglages,
  **« Retour au jeu »** ramène au monde, le premier bouton de la main prêt (`jump_to` : un saut
  sans glissement, que les cartes du bestiaire ne décalent pas, et moins de mouvement à l'écran).
  Avec « Lire à voix haute », **chaque réglage** a aussi son « 🔊 Écouter » : son nom, sa
  valeur et ce qu'il fait (« Durée d'appui : Tenir 0,3 secondes. Un bouton du jeu ne joue que
  s'il est tenu ce temps-là… », `text::setting_spoken`, `spoken` de chaque ligne de
  `settings_screen` ; site et iOS). La voix dit les secondes, les minutes et les
  pourcentages en toutes lettres (« 0,5 secondes », « 1 seconde », « 20 minutes », « 150 pour
  cent »), sans toucher à « 2 s'approchent ». Et avec « Durée d'appui », un bouton qui ne fait
  que parler (ou « Voir la suite ») ne compte plus deux fois : le clic du navigateur qui suit
  le clic tenu est écarté comme pour les boutons du jeu (`after_a_touch`) ; avant, la voix
  répétait la phrase.
  Avec « Lire à voix haute », chaque espèce
  a son bouton **« 🔊 Écouter »** : la voix lit son nom, son élément, sa description et où la
  trouver (une silhouette garde son nom secret), pour qui a du mal à lire
  (`text::beast_spoken`, `spoken` dans la ffi). Les créatures de l'équipe et du refuge ont le
  même bouton : la voix dit ce que montrent les jauges (« Koruval, niveau 4, femelle. Végétal.
  Énergie 36 sur 36. Lien 0 sur 100. Expérience 0 sur 30. », `text::creature_spoken`). Le
  sac aussi : chaque objet dit son nom, combien il y en a et à quoi il sert (« Baie douce, 3.
  À offrir à une créature sauvage… », `text::item_spoken`) ; le sac reste ouvert.
  Et en haut de l'écran, « 🔊 Écouter » redit ce qu'il y a à faire maintenant : le chapitre,
  la quête et les services demandés (« Les Chroniques de l'Éveil, Acte I, Chapitre 1 / 21. Parle à Mamie
  Aroha, au campement… », `text::goals_spoken`, `goals_spoken` dans la ffi). En combat, il
  dit d'abord ce que montrent les barres : « Combat. Cendril, niveau 3. Énergie 10 sur 28.
  Confiance 20 sur 100. Koruval, niveau 4. Énergie 30 sur 36. » (contre Maël ou en duel, combien
  de créatures il reste en face plutôt que la confiance). La page
  Accessibilité le dit dans la carte « Tout s'écoute ».
- **Dix éléments** : végétal, pierre, lumière, eau, feu, air, fée, glace, et maintenant
  **foudre** et **ténèbres**. Chacun a ses forces et ses faiblesses (`STRONG` dans
  [`data.rs`](game/core/src/data.rs)) : la foudre court dans l'eau et dans l'air, la pierre
  et les racines la boivent ; les ténèbres couvrent les plantes et les fées, la lumière et
  le feu les chassent. Une espèce peut en avoir deux. Celles qui sont passées à la foudre
  ou aux ténèbres (Voltane, Fulgor, Umbrel, Noctéa…) ont gardé leur aspect, et les parties
  commencées avant leur donnent leurs nouvelles attaques. **Deux espèces sur trois ont
  deux éléments** : une attaque compte contre les deux.
- **La rareté** : la plupart sont communes, certaines peu communes ou rares (et plus
  fortes) ; les **légendaires** ne se rencontrent qu'en plongeant ou très loin du
  campement.
- **151 espèces, ni une de plus ni une de moins**, de KOR-001 Brindor à KOR-151 Originéa,
  en huit familles (terrestres 28, végétales 16, aquatiques 22, aériennes 18, minérales
  15, élémentaires 18, mystérieuses 14, anciennes 20). Une évolution est une forme de
  l'espèce, jamais une espèce de plus : elle garde son nom et gagne un rang (Koruval,
  Koruval Alpha, Koruval Titan). **Koruval** (KOR-150) est le compagnon du début, et il
  est unique : on ne le croise jamais à l'état sauvage.
- **Le registre est un fichier de données**,
  [`especes.csv`](game/core/content/especes.csv) : une ligne par espèce, avec son numéro,
  son nom, sa famille, ses éléments, sa rareté, son rôle (robuste, rapide, forte,
  équilibrée, soutien), ses trois corps, sa tête, ses deux signes, ce qu'elle porte, ses
  proportions, ses couleurs,
  ses lieux de vie et sa description en trois langues. [`content.rs`](game/core/src/content.rs)
  le lit et le contrôle : numéro manquant ou en double, nom en double, mot inconnu,
  couleur fausse, texte vide, nombre d'espèces d'une famille… sont refusés par les tests,
  avec la ligne et la colonne. [`kin.rs`](game/core/src/kin.rs) en tire les
  statistiques (selon le rôle et la rareté), les attaques et les formes ; le même
  « look » donne le modèle 3D (`kin_model.rs`), d'où vient aussi le portrait.
- **Aucune ne ressemble à une autre.** Chaque lignée se reconnaît du premier coup d'œil,
  et elle garde ce qui la fait reconnaître toute sa vie :
  - **trente-deux corps** : boule, bête à quatre pattes, bipède, oiseau, poisson, serpent,
    insecte, crabe, méduse, colosse, bulbe, grenouille, esprit, dragon, tortue, papillon,
    long cou, phoque, escargot, pieuvre, raie, champignon, nuage, chenille, manchot,
    chauve-souris, scorpion, cactus, hérisson, kangourou, étoile et totem. Chacun est
    **taillé de plusieurs façons** selon l'espèce (`Look::cut`) : ailes de papillon rondes,
    à longues queues ou en feuilles, coquille en spirale ou en tour, pelage lisse, laineux,
    en bandes d'armure, en écailles, à longs poils ou à piquants… ;
  - **dix-huit têtes** : museau, chat, chouette, trompe, bec, groin, requin-marteau,
    axolotl, tamanoir… ;
  - **deux signes** ([`sign.rs`](game/core/src/sign.rs)) : une horloge de sable sur le dos,
    un phare sur la tête, une île flottante… quatre-vingt-trois en tout. Le premier est
    là dès l'éclosion et **aucune autre espèce ne porte le même** ;
  - **dix robes** et des couleurs choisies pour que deux espèces de même corps n'aient
    jamais la même.
- **Toutes sont magiques** ([`magic.rs`](game/view/src/magic.rs)), dès l'éclosion : une
  **rune de lumière** que nulle autre n'a, et l'un de dix-huit **enchantements** qui joue
  autour d'elle (lucioles, aurore boréale, constellation, petits mondes, porte de lumière,
  phases de la lune, lotus…), dans une lumière à elle, plus riche à chaque évolution. La
  dernière forme se tient dans son **cercle magique**, tracé avec sa rune.
- **C'est vérifié par l'image** ([`likeness.rs`](game/view/src/likeness.rs)) : un test
  dessine les 453 formes, les ramène à la même taille et compare leur silhouette et leurs
  couleurs deux à deux ; il échoue si deux d'entre elles se ressemblent.
  `cargo run --release -p koru-view --example likeness` donne la liste des plus proches.
- **Les parties commencées avant continuent** : le jeu avait 493 espèces ; chacune
  devient l'une des 151, toujours la même et toujours du même élément (`FORMER` dans
  `content.rs`), avec son niveau et son lien. La sauvegarde est passée à la
  version 2 ; un test reprend une vraie partie de la version 1.
- **Cinq créatures sauvages** se promènent dans chaque région ouverte (le campement reste
  calme). Celles qui sont propres au lieu sont les plus fréquentes, puis les communes, les
  peu communes et les rares.
- **Mâle ♂, femelle ♀ ou les deux ⚥** : chaque créature a le sien, tiré selon son
  espèce (les créatures de pierre sont plus souvent les deux). Il s'affiche partout
  (combat, équipe, refuge) ; les anciennes sauvegardes en reçoivent un au chargement.
![Trois espèces de chacun des trente-deux corps](game/view/previews/kin-sheet.png)

**De vraies évolutions**, dans l'esprit des grands jeux de créatures (sans en copier
aucune) : chaque évolution est une **transformation**, pas une créature qui grossit.
Toutes les lignées **changent de corps** en évoluant, chacune à sa façon
([`kin.rs`](game/core/src/kin.rs), `evolve`), Koruval le compagnon compris : la petite bête
à queue de fougère se dresse en saurien à crinière de feuilles, puis devient un dragon
cornu aux ailes vertes et or. Les trois corps de chaque lignée sont choisis un à un dans
le registre, et sont toujours différents.

**Les marques d'évolution** (`kin::mark`) rendent les formes évoluées spectaculaires :
une **crinière** de son élément autour de la tête (feuilles, flammes, cristaux, vagues,
plumes, rayons, pétales), de **grandes cornes** recourbées, une **couronne de lumière** qui
tourne autour de la tête, un **emblème** sur le dos (une grande fleur pour le végétal, des
flammes, des cristaux, un éventail de plumes…), **trois queues** en éventail, une **armure**
(épaulières rondes et plastron). Elles suivent **le style de l'élément**, pour que la forme
ait un thème et non un tas d'accessoires : la marque signature au premier stade, puis une
seconde qui va avec au dernier. Les cornes et la couronne remplacent ce que la créature
portait sur la tête.

**Attachantes, dès la première forme** (`kin_model.rs`, `charm.rs`) : une créature qui vient
d'éclore a une grosse tête ronde, un petit museau clair, de courtes pattes, les joues roses
et de très grands yeux vivants (un iris à elle, une large pupille, deux
reflets), à la taille et à l'écart de chaque espèce. Chaque espèce a son **caractère**, qui se lit dans ses yeux et sa bouche : douce,
rieuse, curieuse ou brave. En grandissant, la tête s'affine, les pattes s'allongent, le
regard se pose : la forme adulte est noble, jamais cauchemardesque. Les couleurs sont
claires et franches (`kin::vivid`), sans taches sombres.

**Leurs merveilles** (`kin::wonder`) : la dernière évolution en ajoute une dans l'esprit de
l'élément, parmi celles que le corps peut porter : **des gouttes de
lumière** sur le front, **un koru qui luit** sur le ventre, **une collerette de duvet**, **de
longs rubans** qui flottent, **deux longues plumes** sur la tête, **une robe semée
d'étoiles**. Les deux premières formes n'en ont aucune. Un test vérifie que chaque lignée en
gagne une à sa dernière forme.

**La dernière forme en impose** : elle est presque moitié plus grande (×1,22 puis ×1,42),
et son **cercle magique** tourne lentement au sol, un polygone de lumière où sa rune revient
à chaque pointe. Les ailes sont une membrane de
dragon pour le feu, la pierre, l'eau et la glace, des plumes pour les autres. Le mode calme
arrête ces mouvements comme les autres. Presque toutes les lignées évoluent d'une manière
unique (un test le vérifie). La description le raconte : « Sous sa dernière forme, il porte
une crinière de feuilles et de grandes cornes. On y voit un koru qui luit sur le ventre et
de longs rubans. Un cercle magique tourne à ses pieds. »

**Un seul dessin par créature** : les portraits de l'équipe, du bestiaire et du site sont
des images du modèle 3D lui-même (`render::creature`, fond transparent). Les applis les
dessinent sur l'appareil (`portrait:koruval:2`) ; le site les sert à
`/creatures/koruval-2.webp` (453 images, 15 Ko environ chacune), avec une empreinte dans
l'adresse (`CREATURES_VERSION`) pour qu'un navigateur ne garde jamais un ancien portrait.
Hors ligne, le site montre ceux qu'il a déjà affichés.

![Les espèces 1 à 76, trois formes chacune](game/view/previews/evolutions-1.png)
![Les espèces 77 à 151, trois formes chacune](game/view/previews/evolutions-2.png)

En combat, la caméra se rapproche pour bien les voir.

- **La barre d'expérience** se voit en combat sous la créature de tête, et dans l'équipe.
- **La Graine d'éveil** : on la trouve par terre (prairie, rivière, clairière, lac,
  sommet), plusieurs fois ; une créature qui la croque gagne un niveau (hors combat).
- **250 personnages au choix** : de jeunes explorateurs et exploratrices, de vrais
  humains (visages, yeux, sourcils et barbes texturés, vraies coiffures, mains), tirés des
  kits humains de Quaternius (domaine public, CC0 : « Universal Base Characters » et
  « Universal Animation Library », dans [`game/view/assets/people`](game/view/assets/people)).
  **Les vêtements sont faits ici**, à partir du corps lui-même : un t-shirt, un haut à
  manches longues ou un sweat à capuche (poche kangourou, côtes, capuche repliée et ses
  cordons) ; un jean (toile sergée, délavé, coutures, poches), un jogging (bande sur le
  côté, chevilles côtelées), un short, ou une jupe plissée et évasée ; teints en douze couleurs pour les hauts, cinq
  lavages de jean et six molletons. Et des **baskets basses façon Dunk** (semelle
  blanche, empiècements de couleur au bout, au talon, le long de la semelle et autour des
  lacets ; sans aucune marque), en douze coloris. Chaque personnage combine un sexe, une
  teinte de peau, une coiffure et sa couleur (et parfois une barbe), un haut, un bas et
  ses baskets.
  - [`import_people.rs`](game/view/examples/import_people.rs) convertit les kits : chaque
    pièce posée sur le squelette de son sexe, des corps rendus naturels (peau lissée pour
    effacer les muscles sculptés, épaules, bras, cou et cuisses affinés différemment pour
    les hommes et les femmes ; pour elles, des épaules plus étroites, une taille marquée et
    des hanches plus larges, des hauts ajustés, des cheveux longs qui tombent sur les
    épaules ou un chignon), et les mouvements de l'animation reciblés
    (rotations des articulations, hanches à l'échelle) : 10 images de respiration debout,
    détendu (le buste respire, les bras pendent, les jambes droites), 16 de marche, 12 de
    course. Les hauts (t-shirt, manches longues, sweat) sont bâtis anneau par anneau
    autour du buste et des bras, à la forme du corps à chaque hauteur (poitrine, taille,
    épaules) : coupe nette, ourlets droits ; les femmes ont une poitrine et des hanches
    marquées. Il coud aussi les bas : la partie du corps couverte,
    lissée (les muscles disparaissent sous le tissu), tombant droit depuis la poitrine,
    avec de l'ampleur autour des bras et des jambes, des ourlets droits et un bas de haut
    d'un seul tenant autour des hanches ; puis il peint leur tissu dans la texture
    (coutures, côtes, poches, ourlets), en gris clair que la couleur du personnage teint.
  - [`people.rs`](game/view/src/people.rs) assemble les 250 personnages (toujours les
    mêmes, tous différents), pose chaque image en Rust (skinning) et dessine les baskets.
    Le directeur choisit l'image selon la distance parcourue, pour que les pieds ne
    glissent pas, et passe à la course quand le personnage va vite.
  - Les textures arrivent dans les moteurs : le WebGL du site (chargées depuis le serveur,
    blanches en attendant) et, pour les applis, la ffi (`koru_view_part_texture`,
    `koru_view_part_uvs`, `koru_view_texture_copy`) ; l'aperçu logiciel les
    échantillonne pixel par pixel.
  - On choisit son personnage dans les réglages : une grille des 250 portraits (une seule
    image, dessinée par le serveur), filtrable Tous / Femmes / Hommes, sur le site, à côté du portrait du personnage dessiné par Rust
    (`koru_view_image("person:37")`).
  - La créature de tête marche à ses côtés, jamais entre lui et la caméra.
- **Se déplacer librement** : un joystick du côté de la main qui joue (et les flèches
  du clavier) fait marcher le personnage dans toutes les directions ; toucher le sol
  marche aussi jusqu'à l'endroit touché. Le même directeur Rust traduit le joystick
  pour le navigateur et les applis.

Dans le prototype web, la section « Mes créatures » de la page Jouer. Les boutons viennent du cœur du jeu (`Game::team_actions`,
`Game::refuge_actions`, `Game::bestiary`).

![Une équipe de sept](game/view/previews/team-of-seven.png)

### Les réglages d'accessibilité

Seize réglages d'accessibilité (et le choix du personnage), définis dans le cœur du jeu (`Settings::choices`) avec leurs textes en
trois langues, et affichés tels quels par le prototype web. Ils sont rangés en quatre
sections titrées, pour qu'une longue liste se lise par morceaux sur un téléphone et qu'un lecteur
d'écran saute d'un titre à l'autre : « Commandes » (main, balayage, taille, appuis répétés, durée d'appui, joystick),
« Lecture et confort » (textes, voix, pauses, vibrations), « Affichage » (animations, décor,
contraste, repère sur le bord) et « Partie » (mode de jeu, personnage). Le cœur donne la section
de chaque réglage et son titre (`SettingKey::group`, `text::setting_group`), la ffi les passe
(`group`, `group_name`) :

| Réglage | Choix |
|---|---|
| Main qui joue | gauche, droite : toutes les commandes passent de ce côté |
| Balayage | oui, non : les boutons s'allument tour à tour et un seul grand bouton « Choisir » valide celui qui brille, sans rien viser (accès par contacteur). Le dernier bouton, « ⚙ Réglages du balayage », s'atteint au contacteur seul : plus lent ou plus rapide (« 🐢 Plus lent · 2,5 s »), pas à pas (et, de là, « ▶ Défilement automatique »), la voix qui nomme les boutons (« 🔊 Nommer les boutons à voix haute », `Command::ScanVoice`, sans aller jusqu'à l'écran des réglages que le contacteur n'atteint pas sur le site), « ⚙ Tous les réglages » (chaque réglage avec sa valeur, « Taille des boutons et du texte · 125 % », puis ses valeurs, l'actuelle cochée « ✓ » : le contacteur seul règle tout, sauf le personnage choisi ailleurs ; `Command::ScanSettings`, `Game::scan_page`), arrêter le balayage (demandé d'abord : « ▶ Non, continuer le balayage » s'allume en premier, puis « ⏹ Oui, arrêter : ensuite, toucher l'écran », car sans balayage les contacteurs seuls ne font plus rien, et un appui en retard tombait dessus ; de même pour « Balayage : non » dans tous les réglages, `ScanPage::Stop`), retour ; sans passer par l'écran des réglages ni rien perdre (vente à annuler, boutique ouverte : `Command::ScanMenu`, `ScanSpeed`, `ScanStop`). Sur le site, seule la lumière se déplace : les boutons restent les mêmes, donc un appui lent au doigt compte toujours. **Contacteurs branchés** (boîtier Bluetooth ou USB, qui tape Espace ou Entrée) : Entrée choisit, Espace aussi, ou avance la lumière en pas à pas ; un contacteur maintenu ne joue qu'une fois, et rien n'est pris quand le clavier sert ailleurs (un lien qui a le focus) ; sur le site |
| Vitesse du balayage | pas à pas, lent 2,5 s, normal 1,5 s, rapide 1 s. **Pas à pas** (`SCAN_STEP`) : la lumière ne bouge pas toute seule, un bouton « Suivant » l'avance et « Choisir » prend celui qui brille ; deux contacteurs, rien à faire à temps. « Choisir » est du côté de la main qui joue (site), et les deux boutons passent l'un sous l'autre quand ils ne tiennent pas côte à côte |
| Taille des boutons et du texte | 100 à 200 % : les boutons, et aussi le récit, les quêtes, le sac et les réglages sur le site. Sur le site, les boutons du jeu passent sur une seule colonne quand deux ne tiennent plus (petit écran, grande taille) : plus de mots coupés en deux |
| Ignorer les appuis répétés | non, pendant 0,5 s ou 1 s : un deuxième appui trop rapide sur un bouton du jeu, souvent involontaire (tremblement, raideur), ne compte pas ; seul le premier joue. Le joystick, la carte et les appuis dans le monde 3D ne sont pas concernés. La règle est dans le cœur (`Settings::counts_tap`), le site et iOS (`KoruSettings.countsTap`) l'appliquent |
| Durée d'appui | appui simple, tenir 0,3 s ou 0,6 s : un bouton du jeu ne joue que s'il est tenu ce temps-là, donc un effleurement involontaire (spasme, tremblement, paume qui frôle l'écran) ne compte pas, et une barre se remplit au bas du bouton pendant l'appui. Le bouton joue quand le doigt est relâché dessus : glisser hors du bouton annule. Le clavier et les contacteurs ne sont pas des appuis : ils jouent tout de suite. La règle est dans le cœur (`Settings::counts_hold`) ; le site (le clic est fait au relâchement, car un appui long peut empêcher celui du navigateur) et iOS (`KoruSettings.countsHold`) l'appliquent |
| Joystick | libre, stable, 8 directions. **Stable** : il faut pousser plus loin (35 % au lieu de 15 %) pour que le personnage marche, donc un tremblement ou une raideur ne le fait pas bouger, et il tourne plus doucement (pas de zigzag quand la main tremble). **8 directions** : en plus, la direction se cale sur la plus proche des huit (devant, derrière, côtés, diagonales), pour marcher bien droit sans tenir le joystick exactement. La règle est dans Rust (`Stick::shape`, `Stick::turn_rate`) et le moteur commun l'applique au joystick et aux flèches, sur le site ; iOS a la même (`KoruSettings.shapeStick`) |
| Vitesse des textes | lente, normale, rapide, immédiate |
| Lire à voix haute | oui, non : la voix du téléphone lit ce qui se passe (paroles des gens, combats, découvertes), sans les emojis, dans la langue du jeu et au rythme de la vitesse des textes ; le cœur choisit le texte (`text::spoken`), le navigateur (Web Speech) et iOS (`KoruVoice`, AVSpeechSynthesizer) le disent. Avec le balayage, la voix **nomme chaque bouton quand il s'allume** (balayage sonore, sans jamais couper ce qui se passe), et un bouton « Réécouter » redit les dernières phrases ; il s'allume lui aussi au balayage, après les boutons du jeu, pour être atteint au contacteur |
| Vibrations | oui, non (le téléphone vibre aux moments importants) |
| Réduire les animations | oui, non (seuls les mouvements utiles restent) |
| Détails du décor | légers, moyens, riches : la portée de vue, l'herbe épaisse et la faune ; un écran plus calme et un téléphone moins sollicité (navigateur et applis) |
| Contraste élevé | oui, non (noir, blanc et jaune, bords nets) |
| Repère sur le bord | aucun, à gauche, à droite : une bande vive (orange, jaune en contraste élevé) longe ce bord de l'écran, pour qui a tendance à ne pas regarder ce côté (héminégligence). Le cœur donne le réglage (`Settings::edge_mark`), le site et iOS (`KoruSettings.edgeMark`) la dessinent ; la page accessibilité a sa carte « Un repère sur le bord » |
| Rappel de pause | jamais, toutes les 20 ou 40 min : un message doux propose de reposer la main et le bras et de boire un peu d'eau ; lu à voix haute et avec une vibration si ces réglages sont actifs. Un appui sur « D'accord » ou sur n'importe quelle action le ferme ; la page en veille ou l'appli en arrière-plan comptent comme une pause. Le cœur donne le réglage et les mots (`Settings::break_min`, `break_time`), le site compte le temps |
| Mode de jeu | doux, normal, difficile (les créatures sauvages jouent plus doucement ; ou bien des adversaires plus forts et plus de pièces) |

**De quel côté** : un bouton qui mène à une créature, un objet, une personne, un village
ou un camp dit sur une petite ligne de quel côté de l'écran elle se trouve (« ↖️ devant à
gauche », « ➡️ à droite », « ⬇️ derrière », huit directions), et la ligne tourne avec la
caméra. Pour qui a tendance à ne pas regarder un côté (héminégligence), ce qui est là n'est
plus manqué. Au balayage avec « Lire à voix haute », la voix le dit aussi en nommant le
bouton allumé (« Parler à Mamie Aroha, devant à gauche »), sur le site. Avec
« Repère sur le bord », un bouton dont la chose est du côté oublié (devant, à côté ou
derrière) porte la même bande vive sur ce bord. La page accessibilité a sa
carte « De quel côté ». Le cœur dit où se trouve la chose de chaque bouton (`Game::spot`) et nomme les
côtés en trois langues (`text::Bearing`, `text::bearing`) ; `koru_view::map::bearing` les
calcule depuis la vue, comme le petit plan qui tourne ; le site et iOS (`KoruGame.bearing(of:turn:)`) les
affichent ; la ffi donne `koru_view_bearing`, et ses boutons ont `has_spot`, `east`,
`north` et l'état `bearings`.

**Au clavier et au lecteur d'écran** : le sac et la grande carte
s'ouvrent comme des fenêtres (`role="dialog"`) ; le focus y entre (sur « Fermer »), Échap
les ferme et le focus revient au bouton qui les a ouvertes (pas pendant le balayage, où la
lumière garde la main). Chaque groupe de choix des réglages porte le nom de son réglage :
le lecteur d'écran dit « Main qui joue, groupe » avant « Gauche » et « Droite », au lieu
d'une suite de « Oui » et de « Non » sans rien autour ; le choix du personnage a les siens
(« Qui montrer », « Personnage »). Les titres se suivent sans sauter de niveau. Les pages
du site et les états du jeu (sac, carte,
combat, réglages, balayage) passent l'audit automatique axe-core sans aucune erreur, en
français, anglais et espagnol, en thème sombre et clair.

### Le site montre le jeu en 3D

La section « Le monde de KORU en 3D » de la page d'accueil affiche six images du **monde
ouvert** rendues par le serveur avec la même présentation Rust que le jeu
(`koru_view::render::open_image` et `aerial_image`) : le campement, un combat avec son
attaque en vol, la prairie, le long du ruisseau, le lac de nuit et le monde vu du ciel.
Elles sont dessinées en tâche de fond au démarrage du serveur (moins d'une seconde) et
montrent toujours l'état réel du jeu.

---

## English

KORU's presentation website: an adventure and creature game for iOS and Android, designed
for people living with hemiplegia. The site is written **entirely in Rust** with Paquets
(pages, styles, drawings, icons, PWA), mobile first, heavily animated (with "reduce motion"
respected and a pause switch), installable and available offline, in French, English and
Spanish. Every push is checked and **merged into `master` automatically**, then published on
GitHub Pages and deployed to Render — all from a phone.

## Español

El sitio de presentación de KORU: un juego de aventura y criaturas para iOS y Android,
pensado para personas con hemiplejía. El sitio está escrito **íntegramente en Rust** con
Paquets (páginas, estilos, dibujos, iconos, PWA), móvil primero, muy animado (respetando
«reducir movimiento» y con un botón de pausa), instalable y disponible sin conexión, en
francés, inglés y español. Cada push se comprueba y se **fusiona automáticamente en
`master`**, y luego se publica en GitHub Pages y se despliega en Render, todo desde un móvil.

---

© 2026 Maxime Nathan Lestage. Tous droits réservés.
