<div align="center">

# 🌿 KORU

**L'aventure de créatures qui se joue d'une seule main.**

Le site de présentation de KORU, un jeu mobile d'aventure et de créatures pour iOS et Android,
pensé dès le premier jour pour les personnes hémiplégiques.

[Site (GitHub Pages)](https://maxlestage.github.io/KORU/) · [Site (Heroku)](https://koru-site-8a97aadf970c.herokuapp.com/)

**Français** · [English](#english) · [Español](#español)

</div>

---

## Le site

| | |
|---|---|
| 🦀 **Rust uniquement** | Pages, textes, styles, illustrations, icônes, manifeste et service worker sont écrits en Rust, avec [Paquets](https://github.com/maxlestage/Paquets). Aucun fichier HTML, CSS ou JavaScript écrit à la main. |
| 📱 **Mobile d'abord** | Conçu pour un téléphone tenu d'une main : navigation en bas de l'écran, cibles tactiles de 48 px minimum, aucun défilement horizontal (vérifié de 320 à 1 440 px). |
| ✨ **Très animé** | Paysage en couches avec parallaxe, lucioles, nuages, fougères qui se déroulent, créatures qui clignent des yeux, respirent et sautillent, révélations au défilement, compteurs, cartes qui s'inclinent, défilant, diagramme animé, frise qui se dessine… |
| 🧘 **Animations maîtrisées** | Le réglage « réduire les animations » est respecté, et un bouton met tout en pause (choix retenu par le navigateur). |
| 🏝️ **Îlots WebAssembly** | Fernu, le compagnon interactif, et l'interrupteur d'animations sont des composants Rust rendus par le serveur puis hydratés dans le navigateur. |
| 📲 **PWA** | Installable sur l'écran d'accueil, utilisable hors ligne, un manifeste par langue. Icônes PNG dessinées en Rust (resvg). |
| 🌍 **Trois langues** | Français, anglais, espagnol. Une traduction incomplète ne compile pas. |
| 🔒 **Aucun traceur** | Pas de cookie, pas de mesure d'audience, aucune ressource externe ; une Content-Security-Policy stricte sur chaque page. |

## Structure

| Fichier | Contenu |
|---|---|
| [`src/i18n.rs`](src/i18n.rs) | tous les textes, en français, anglais et espagnol |
| [`src/server/pages.rs`](src/server/pages.rs) | les pages : en-tête, barre du bas, menu, accueil, pages légales, pied de page |
| [`src/style.rs`](src/style.rs) | la feuille de style, mobile d'abord, et toutes les animations |
| [`src/art.rs`](src/art.rs) | le logo koru, les créatures, le paysage et les icônes (SVG générés en Rust) |
| [`src/islands.rs`](src/islands.rs) | les îlots interactifs (Fernu, interrupteur d'animations) |
| [`src/client/`](src/client) | le module WebAssembly : révélations, parallaxe, compteurs, menu |
| [`src/server/`](src/server) | le serveur Paquets, les icônes PNG, l'export statique pour GitHub Pages |
| [`tests/`](tests) | chaque page dans chaque langue, les fichiers de la PWA, l'export sous `/KORU` |

## Tout faire depuis un téléphone

Rien à installer : GitHub Actions construit, teste, fusionne et déploie.

1. **Modifier** un fichier dans l'application GitHub ou sur github.com, sur une nouvelle
   branche (par exemple `textes`), puis valider.
2. **CI** ([`ci.yml`](.github/workflows/ci.yml)) : formatage, clippy (serveur et
   WebAssembly), tests, export statique. Si tout est vert, la branche est **fusionnée
   automatiquement dans `master`** (sauf les branches `wip/...`).
3. **GitHub Pages** ([`pages.yml`](.github/workflows/pages.yml)) publie le site statique
   sur <https://maxlestage.github.io/KORU/> à chaque mise à jour de `master`.
   Réglage unique : *Settings → Pages → Source : GitHub Actions*.
4. **Heroku** ([`heroku.yml`](.github/workflows/heroku.yml)) déploie l'application avec le
   buildpack **emk/rust** sur la pile heroku-26. Réglage unique : *Settings → Secrets and
   variables → Actions* → secret `HEROKU_API_KEY` (Heroku → *Account settings* → *API Key*),
   et éventuellement la variable `HEROKU_APP_NAME` (`koru-site` par défaut).

Chaque workflow peut aussi être relancé à la main : *Actions → (workflow) → Run workflow*.

### Heroku sans GitHub Actions

Dans le tableau de bord Heroku : *New → Create new app*, puis *Settings → Buildpacks →
Add buildpack* → `emk/rust`, et *Deploy → GitHub* pour relier ce dépôt (déploiements
automatiques de `master`). Le buildpack lit [`RustConfig`](RustConfig), qui lance
[`heroku-build.sh`](heroku-build.sh) (serveur + module WebAssembly), et le
[`Procfile`](Procfile) démarre `target/release/koru`.

## Sur un ordinateur

```sh
# 1. Le module du navigateur (îlots et animations) → pkg/
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
cargo build --lib --target wasm32-unknown-unknown --profile wasm-release
wasm-bindgen --target web --no-typescript --out-dir pkg \
  target/wasm32-unknown-unknown/wasm-release/koru_site.wasm

# 2. Le serveur, sur http://localhost:3000 (PORT sur Heroku)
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
| Moteur | Unity (rendu, scènes, animations, audio, physique) |
| Logique de jeu | Rust exclusivement (combat, créatures, lien, évolution, quêtes, inventaire, progression, sauvegarde, accessibilité…) |
| iOS | Swift |
| Plateformes | iOS et Android |
| Interdits | C++ ; C# pour le code de jeu |

---

## English

KORU's presentation website: an adventure and creature game for iOS and Android, designed
for people living with hemiplegia. The site is written **entirely in Rust** with Paquets
(pages, styles, drawings, icons, PWA), mobile first, heavily animated (with "reduce motion"
respected and a pause switch), installable and available offline, in French, English and
Spanish. Every push is checked and **merged into `master` automatically**, then published on
GitHub Pages and deployed to Heroku with the **emk/rust** buildpack — all from a phone.

## Español

El sitio de presentación de KORU: un juego de aventura y criaturas para iOS y Android,
pensado para personas con hemiplejía. El sitio está escrito **íntegramente en Rust** con
Paquets (páginas, estilos, dibujos, iconos, PWA), móvil primero, muy animado (respetando
«reducir movimiento» y con un botón de pausa), instalable y disponible sin conexión, en
francés, inglés y español. Cada push se comprueba y se **fusiona automáticamente en
`master`**, y luego se publica en GitHub Pages y se despliega en Heroku con el buildpack
**emk/rust**, todo desde un móvil.

---

© 2026 Maxime Nathan Lestage. Tous droits réservés.
