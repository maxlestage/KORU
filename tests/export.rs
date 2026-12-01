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
    let manifest = std::fs::read_to_string(out.join("fr/manifest.webmanifest")).unwrap();
    assert!(manifest.contains("\"/KORU/fr/\""));
    assert!(out.join("404.html").is_file() && out.join("index.html").is_file());
    assert!(out.join("icons/icon-512.png").is_file());
    std::fs::remove_dir_all(out).unwrap();
}
