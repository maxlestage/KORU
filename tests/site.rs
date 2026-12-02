//! Every page of the site, through Paquets' in-memory test client.

use std::sync::Arc;

use koru_site::i18n::Lang;
use koru_site::routes::{Route, set_base};
use koru_site::server::{Site, app};

#[tokio::test]
async fn every_page_answers_in_its_language() {
    set_base("");
    let site = Arc::new(Site::new(true, Some("https://koru.example".into())));
    let mut app = app(site);
    app.security(None);
    let client = app.test().await;

    for route in Route::all() {
        let res = client.get(&route.path()).await;
        assert_eq!(res.status(), 200, "{}", route.path());
        let html = res.text();
        assert!(
            html.contains(&format!("<html lang=\"{}\"", route.lang.code())),
            "{}",
            route.path()
        );
        assert!(
            html.contains("<active-island"),
            "{}: no island",
            route.path()
        );
        assert!(html.contains("rel=\"canonical\""), "{}", route.path());
        for lang in Lang::ALL {
            assert!(html.contains(&format!("hreflang=\"{}\"", lang.code())));
        }
        assert!(!html.contains("NaN"));
    }
    assert_eq!(client.get("/fr/nowhere/").await.status(), 404);
    assert_eq!(client.get("/de/").await.status(), 404);
    assert_eq!(client.get("/assets/3d/nowhere.png").await.status(), 404);
    assert_eq!(client.get("/fr/legal").await.status(), 301);
    for asset in [
        "/assets/koru.css",
        "/assets/logo.svg",
        "/assets/og.png",
        "/icons/icon-192.png",
        "/icons/icon-512.png",
        "/icons/maskable-512.png",
        "/icons/apple-touch-icon.png",
        "/favicon.ico",
        "/manifest.webmanifest",
        "/es/manifest.webmanifest",
        "/sw.js",
        "/sitemap.xml",
        "/robots.txt",
        "/assets/3d/meadow.png",
        "/assets/3d/battle.png",
    ] {
        assert_eq!(client.get(asset).await.status(), 200, "{asset}");
    }
    assert!(
        client
            .get("/en/manifest.webmanifest")
            .await
            .text()
            .contains("\"/en/\"")
    );
}

#[tokio::test]
async fn the_heavy_files_travel_compressed() {
    use std::io::Read;
    set_base("");
    let site = Arc::new(Site::new(true, Some("https://koru.example".into())));
    let mut app = app(site);
    app.security(None);
    let client = app.test().await;
    // The characters' data: gzipped, and the same once unpacked.
    let res = client
        .request(paquets::prelude::Method::GET, "/people/people.bin")
        .header("accept-encoding", "gzip, br")
        .await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.header("content-encoding"), Some("gzip"));
    let mut data = Vec::new();
    flate2::read::GzDecoder::new(&res.bytes()[..])
        .read_to_end(&mut data)
        .unwrap();
    assert_eq!(data, koru_view::people::data());
    assert!(res.bytes().len() < data.len() * 3 / 4);
    // Without asking for it: the plain bytes.
    let plain = client.get("/people/people.bin").await;
    assert_eq!(plain.header("content-encoding"), None);
    assert_eq!(&plain.bytes()[..], koru_view::people::data());
    // A page: Brotli.
    let page = client
        .request(paquets::prelude::Method::GET, "/fr/play/")
        .header("accept-encoding", "br")
        .await;
    assert_eq!(page.header("content-encoding"), Some("br"));
}
