//! `koru export <dir>`: the whole site as static files, for any static host. Every page comes
//! from the server itself, through Paquets' in-memory test client (`app.test()`), so the
//! static site and the Heroku app are identical.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{Site, app, pages};
use crate::i18n::Lang;
use crate::routes::{Route, base, set_base};

/// The address used for canonical and Open Graph URLs when `SITE_URL` is not set.
fn default_site_url(base: &str) -> String {
    if base.is_empty() {
        "http://localhost:3000".to_owned()
    } else {
        format!("https://maxlestage.github.io{base}")
    }
}

/// Writes the site into `out`, links behind `base_path` (`""` or `/KORU`), absolute URLs
/// on `site_url`. Returns the number of files written.
pub async fn export(out: &Path, base_path: &str, site_url: Option<String>) -> io::Result<usize> {
    set_base(base_path);
    let base = base();
    let out = std::path::absolute(out)?;
    if !Path::new("pkg").is_dir() {
        eprintln!("warning: pkg/ is missing: the pages will not be interactive (see README.md)");
    }
    let site_url = site_url
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| default_site_url(&base));
    let site = Arc::new(Site::new(false, Some(site_url)));
    let mut app = app(site.clone());
    // Static files have no server to protect, and the export asks for every page at once.
    app.security(None);
    let client = app.test().await;

    let mut written = 0;
    let mut write = |path: &str, bytes: &[u8]| -> io::Result<()> {
        let file = out.join(path.trim_start_matches('/'));
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, bytes)?;
        written += 1;
        Ok(())
    };
    let get = |path: String, expected: u16| {
        let client = &client;
        async move {
            let res = client.get(&path).await;
            if res.status().as_u16() != expected {
                return Err(io::Error::other(format!(
                    "GET {path}: {} instead of {expected}",
                    res.status()
                )));
            }
            Ok(res.bytes().to_vec())
        }
    };
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).map_err(io::Error::other);

    for route in Route::all() {
        let html = text(get(route.path(), 200).await?)?;
        write(
            &format!("{}index.html", route.path()),
            with_base(&html, &base).as_bytes(),
        )?;
    }
    // The root and the unknown addresses pick the language in the browser.
    let origin = site.site_url.clone().unwrap_or_default();
    for (file, target) in [("index.html", ""), ("404.html", "404/")] {
        let html = pages::language_picker(&site, &origin, target).render();
        write(file, with_base(&html, &base).as_bytes())?;
    }
    for lang in Lang::ALL {
        let missing = text(get(format!("/{}/404/", lang.code()), 404).await?)?;
        write(
            &format!("/{}/404/index.html", lang.code()),
            with_base(&missing, &base).as_bytes(),
        )?;
    }
    // The PWA: the manifests and the service worker list absolute URLs.
    let mut pwa = vec!["/manifest.webmanifest".to_owned(), "/sw.js".to_owned()];
    pwa.extend(
        Lang::ALL
            .iter()
            .map(|l| format!("/{}/manifest.webmanifest", l.code())),
    );
    for file in pwa {
        let body = text(get(file.clone(), 200).await?)?;
        write(&file, with_base_everywhere(&body, &base).as_bytes())?;
    }
    let mut files = vec![
        "/assets/koru.css".to_owned(),
        "/assets/logo.svg".to_owned(),
        "/assets/og.png".to_owned(),
        "/favicon.ico".to_owned(),
        "/robots.txt".to_owned(),
        "/sitemap.xml".to_owned(),
    ];
    files.extend(
        site.icons
            .names()
            .filter(|n| *n != "og.png" && *n != "favicon.png")
            .map(|n| format!("/icons/{n}")),
    );
    files.extend(
        super::gallery::SHOTS
            .iter()
            .map(|(name, _)| format!("/assets/3d/{name}.png")),
    );
    // The characters: their data, textures and portraits.
    files.push("/people/people.bin".to_owned());
    files.push("/people/everyone.jpg".to_owned());
    files.extend(
        koru_view::textures::NAMES
            .iter()
            .map(|n| format!("/people/{n}.jpg")),
    );
    for file in files {
        write(&file, &get(file.clone(), 200).await?)?;
    }
    // The browser bundle.
    let root = std::path::absolute("pkg")?;
    for file in files_in(&root) {
        let relative = file.strip_prefix(&root).map_err(io::Error::other)?;
        let url = format!("pkg/{}", relative.to_string_lossy().replace('\\', "/"));
        if url.ends_with(".gitignore") || url.ends_with("package.json") {
            continue;
        }
        write(&url, &std::fs::read(&file)?)?;
    }
    // Files are served as they are, without a Jekyll pass on hosts that run one.
    write(".nojekyll", b"")?;
    Ok(written)
}

/// The URLs Paquets writes itself (islands loader, manifest, worker) do not know the base
/// path: they get it here. The links of the site already have it.
pub fn with_base(html: &str, base: &str) -> String {
    if base.is_empty() {
        return html.to_owned();
    }
    let mut out = html
        .replace("\"/pkg/", &format!("\"{base}/pkg/"))
        .replace(
            "\"/manifest.webmanifest\"",
            &format!("\"{base}/manifest.webmanifest\""),
        )
        .replace("\"/sw.js\"", &format!("\"{base}/sw.js\""))
        .replace("'/sw.js'", &format!("'{base}/sw.js'"));
    for lang in Lang::ALL {
        let file = format!("\"/{}/manifest.webmanifest\"", lang.code());
        out = out.replace(&file, &format!("\"{base}{}", &file[1..]));
    }
    out
}

/// Every absolute URL of a JSON or JavaScript file (`"/…"`) behind `base`.
pub fn with_base_everywhere(text: &str, base: &str) -> String {
    if base.is_empty() {
        return text.to_owned();
    }
    text.replace("\"/", &format!("\"{base}/"))
}

fn files_in(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_in(&path));
        } else {
            found.push(path);
        }
    }
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_what_paquets_writes() {
        let html = r#"<link rel="manifest" href="/fr/manifest.webmanifest"/><script type="module">import init from "/pkg/a.js";</script>"#;
        let out = with_base(html, "/KORU");
        assert!(out.contains("\"/KORU/fr/manifest.webmanifest\""));
        assert!(out.contains("\"/KORU/pkg/a.js\""));
        assert_eq!(with_base(html, ""), html);
        assert_eq!(
            default_site_url("/KORU"),
            "https://maxlestage.github.io/KORU"
        );
    }
}
