//! The static export for GitHub Pages (its own test binary: the base path is global).

use koru_site::server::export;

#[tokio::test]
async fn exports_a_static_site_behind_a_base_path() {
    let out = std::env::temp_dir().join(format!("koru-export-{}", std::process::id()));
    let files = export::export(&out, "/KORU", None).await.unwrap();
    assert!(files > 20);
    let home = std::fs::read_to_string(out.join("fr/index.html")).unwrap();
    assert!(home.contains("href=\"/KORU/assets/koru.css?v="));
    assert!(home.contains("\"/KORU/fr/manifest.webmanifest\""));
    assert!(
        !home.contains("href=\"/fr/"),
        "a link escapes the base path"
    );
    // One installable app, a manifest per language, inside the site's own folder.
    for lang in ["fr", "en", "es"] {
        let manifest =
            std::fs::read_to_string(out.join(format!("{lang}/manifest.webmanifest"))).unwrap();
        for field in [
            "\"id\":\"/KORU/\"".to_owned(),
            "\"scope\":\"/KORU/\"".to_owned(),
            format!("\"start_url\":\"/KORU/{lang}/\""),
            format!("\"lang\":\"{lang}\""),
            format!("/KORU/assets/pwa/{lang}-narrow.webp"),
            "maskable".to_owned(),
            format!("/KORU/{lang}/play/"),
        ] {
            assert!(manifest.contains(&field), "{lang}: {field}");
        }
        assert!(out.join(format!("{lang}/offline/index.html")).is_file());
    }
    // One viewport, which lets the page draw under the notch.
    assert_eq!(home.matches("name=\"viewport\"").count(), 1);
    assert!(home.contains("viewport-fit=cover"));
    assert!(home.contains("serviceWorker.register(\"/KORU/sw.js\")"));
    // The worker only touches its own caches, and what it saves at the installation exists
    // and stays light: the game's characters come when they are used.
    let worker = std::fs::read_to_string(out.join("sw.js")).unwrap();
    assert!(worker.contains("const PREFIX = 'koru-';"));
    assert!(worker.contains("k.startsWith(PREFIX)"));
    assert!(worker.contains("const BASE = '/KORU/';"));
    assert!(!worker.contains("__"), "a placeholder is left");
    let list = worker.split("const PRECACHE = [").nth(1).unwrap();
    let list = list.split("];").next().unwrap();
    let mut size = 0;
    for url in list.split(',').map(|u| u.trim_matches('"')) {
        let path = url
            .strip_prefix("/KORU/")
            .unwrap()
            .split('?')
            .next()
            .unwrap();
        let file = if path.ends_with('/') {
            format!("{path}index.html")
        } else {
            path.to_owned()
        };
        size += std::fs::metadata(out.join(&file)).expect(&file).len();
    }
    assert!(size < 8_000_000, "{size} bytes at the installation");
    assert!(!list.contains("people.bin"));
    // The scripts of the page are saved under the addresses the page uses.
    for part in home.split("\"/KORU/pkg/").skip(1) {
        let url = part.split('"').next().unwrap();
        assert!(list.contains(&format!("\"/KORU/pkg/{url}\"")), "{url}");
    }
    assert!(out.join("404.html").is_file() && out.join("index.html").is_file());
    assert!(out.join("icons/icon-512.png").is_file());
    std::fs::remove_dir_all(out).unwrap();
}
