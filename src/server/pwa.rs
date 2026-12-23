//! The installable app (PWA): one manifest per language, the service worker (`sw.js`) and
//! the tags every page needs. All the addresses are written behind the base path, and the
//! scope is the site's own folder: other sites live on the same address.

use std::path::Path;

use super::pages::json_string;
use super::{Site, icons};
use crate::i18n::Lang;
use crate::routes::{Page, Route, link};

/// The colour of the header, the status bar and the opening screen.
pub const COLOR: &str = "#06191a";

/// The pictures of the installation sheet, by file name: the site itself, on a phone and
/// on a computer, in each language.
const SHOTS: [(&str, &[u8]); 6] = [
    (
        "fr-narrow.webp",
        include_bytes!("../../assets/pwa/fr-narrow.webp"),
    ),
    (
        "fr-wide.webp",
        include_bytes!("../../assets/pwa/fr-wide.webp"),
    ),
    (
        "en-narrow.webp",
        include_bytes!("../../assets/pwa/en-narrow.webp"),
    ),
    (
        "en-wide.webp",
        include_bytes!("../../assets/pwa/en-wide.webp"),
    ),
    (
        "es-narrow.webp",
        include_bytes!("../../assets/pwa/es-narrow.webp"),
    ),
    (
        "es-wide.webp",
        include_bytes!("../../assets/pwa/es-wide.webp"),
    ),
];

/// A picture of the installation sheet.
pub fn shot(name: &str) -> Option<&'static [u8]> {
    SHOTS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

/// The address of every picture, without the base path.
pub fn shot_paths() -> impl Iterator<Item = String> {
    SHOTS.iter().map(|(n, _)| format!("/assets/pwa/{n}"))
}

/// The manifest of the pages in `lang`: the installed app opens in that language. The `id`
/// is the same everywhere, so it is one app.
pub fn manifest(lang: Lang) -> String {
    let t = lang.texts();
    let s = json_string;
    let icon = |file: &str, sizes: &str, purpose: &str| {
        format!(
            r#"{{"src":{},"sizes":"{sizes}","type":"image/png","purpose":"{purpose}"}}"#,
            s(&link(&format!("/icons/{file}")))
        )
    };
    let mut drawn: Vec<String> = icons::MANIFEST_ICONS
        .iter()
        .map(|(file, sizes)| icon(file, sizes, "any"))
        .collect();
    drawn.push(icon("maskable-512.png", "512x512", "maskable"));
    let shots = [("narrow", "780x1688"), ("wide", "1280x800")].map(|(form, sizes)| {
        format!(
            r#"{{"src":{},"sizes":"{sizes}","type":"image/webp","form_factor":"{form}","label":{}}}"#,
            s(&link(&format!("/assets/pwa/{}-{form}.webp", lang.code()))),
            s(t.footer_tagline)
        )
    });
    let shortcuts = [
        (t.play_cta, Page::Play),
        (t.accessibility.title, Page::Accessibility),
    ]
    .map(|(name, page)| {
        format!(
            r#"{{"name":{},"url":{},"icons":[{}]}}"#,
            s(name),
            s(&Route::new(lang, page).href()),
            icon("icon-192.png", "192x192", "any")
        )
    });
    format!(
        concat!(
            r#"{{"id":{id},"name":"KORU","short_name":"KORU","description":{description},"#,
            r#""lang":"{lang}","dir":"ltr","start_url":{start},"scope":{id},"#,
            r#""display":"standalone","orientation":"portrait","theme_color":"{color}","#,
            r#""background_color":"{color}","categories":["games","entertainment"],"#,
            r#""icons":[{icons}],"screenshots":[{shots}],"shortcuts":[{shortcuts}]}}"#,
        ),
        id = s(&link("/")),
        description = s(t.meta_description),
        lang = lang.code(),
        start = s(&Route::new(lang, Page::Home).href()),
        color = COLOR,
        icons = drawn.join(","),
        shots = shots.join(","),
        shortcuts = shortcuts.join(","),
    )
}

/// The address of the manifest of a language, without the base path.
pub fn manifest_path(lang: Lang) -> String {
    format!("/{}/manifest.webmanifest", lang.code())
}

/// What the head of every page needs: the manifest, the colour, the icon of the home
/// screen, and the registration of the worker (the page's policy allows it by its hash).
pub fn head(lang: Lang) -> String {
    format!(
        concat!(
            // The page may draw under the notch: the layout keeps the safe areas free.
            r#"<meta name="viewport" content="{viewport}"/>"#,
            r#"<link rel="manifest" href="{manifest}"/>"#,
            r#"<meta name="theme-color" content="{color}"/>"#,
            r#"<link rel="apple-touch-icon" sizes="180x180" href="{icon}"/>"#,
            r#"<meta name="mobile-web-app-capable" content="yes"/>"#,
            r#"<meta name="apple-mobile-web-app-capable" content="yes"/>"#,
            r#"<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent"/>"#,
            r#"<meta name="apple-mobile-web-app-title" content="KORU"/>"#,
            "<script>{register}</script>",
        ),
        viewport = VIEWPORT,
        manifest = link(&manifest_path(lang)),
        color = COLOR,
        icon = link("/icons/apple-touch-icon.png"),
        register = paquets::active::pwa::register_script(&link("/sw.js")),
    )
}

/// The viewport of the pages. Paquets writes its own first, and the browser follows the
/// last one; the export removes the first.
pub const VIEWPORT: &str = "width=device-width, initial-scale=1, viewport-fit=cover";

/// What is saved when the app is installed: the home and offline pages of each language,
/// with their style, script and icon. The rest (the game's characters, the pictures) is
/// saved when it is used.
pub fn precache(site: &Site) -> Vec<String> {
    let mut urls = Vec::new();
    for lang in Lang::ALL {
        for page in [Page::Home, Page::Offline] {
            urls.push(Route::new(lang, page).href());
        }
    }
    urls.push(link(&format!("/assets/koru.css?v={}", site.css_version)));
    urls.push(link("/assets/logo.svg"));
    urls.push(link("/icons/icon-192.png"));
    if let Some((script, wasm, _)) = bundle(Path::new("pkg")) {
        urls.extend([link(&script), link(&wasm)]);
    }
    urls
}

/// The browser bundle with the addresses Paquets gives it in the pages
/// (`/pkg/x.js?v=…`), and its version.
fn bundle(dir: &Path) -> Option<(String, String, String)> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .collect();
    names.sort();
    names.iter().find_map(|name| {
        let stem = name.strip_suffix("_bg.wasm")?;
        let js = std::fs::read(dir.join(format!("{stem}.js"))).ok()?;
        let wasm = std::fs::read(dir.join(name)).ok()?;
        let v = paquets::active::pwa::version([js, wasm]);
        Some((
            format!("/pkg/{stem}.js?v={v}"),
            format!("/pkg/{name}?v={v}"),
            v,
        ))
    })
}

/// The service worker. `version` names its cache: another one replaces the old copies.
pub fn worker(site: &Site, version: &str) -> String {
    let list = |items: Vec<String>| {
        let quoted: Vec<String> = items.iter().map(|i| json_string(i)).collect();
        format!("[{}]", quoted.join(","))
    };
    include_str!("sw.js")
        .replace("__VERSION__", version)
        .replace("__BASE__", &link(""))
        .replace(
            "__LANGS__",
            &list(Lang::ALL.iter().map(|l| l.code().to_owned()).collect()),
        )
        .replace("__PRECACHE__", &list(precache(site)))
}

/// The version of the worker on the live server: what it saves for good. The static
/// export uses a fingerprint of every file it writes.
pub fn live_version(site: &Site) -> String {
    let (_, _, bundle) = bundle(Path::new("pkg")).unwrap_or_default();
    let manifests: String = Lang::ALL.map(manifest).concat();
    super::version(format!("{}{bundle}{manifests}", site.css_version).as_bytes())
}
