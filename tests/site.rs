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
