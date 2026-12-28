//! The server: a `paquets::App` with the pages in three languages, the stylesheet, the
//! illustrations and icons drawn in Rust, the sitemap and the installable app (PWA).

pub mod export;
pub mod gallery;
pub mod icons;
pub mod pages;
pub mod pwa;

use std::io;
use std::sync::Arc;

use paquets::prelude::*;

use crate::i18n::{Lang, pick_lang};
use crate::routes::{Page as PageKind, Route, base, link};

/// The public repository of the project.
pub const REPO: &str = "https://github.com/maxlestage/KORU";

/// What the server knows about itself.
pub struct Site {
    /// The public address, with the base path (`SITE_URL`); `None`: taken from each
    /// request.
    pub site_url: Option<String>,
    /// `false` for the static export.
    pub live: bool,
    /// Short hash of the stylesheet, for `?v=` in its link.
    pub css_version: String,
    pub icons: icons::Icons,
}

/// FNV-1a, enough to tell versions of a file apart.
pub fn version(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")[..10].to_owned()
}

impl Site {
    /// Call [`crate::routes::set_base`] before.
    pub fn new(live: bool, site_url: Option<String>) -> Site {
        Site {
            site_url: site_url
                .map(|u| u.trim().trim_end_matches('/').to_owned())
                .filter(|u| !u.is_empty())
                .map(|u| {
                    let base = base();
                    if u.ends_with(&base) {
                        u
                    } else {
                        format!("{u}{base}")
                    }
                }),
            live,
            css_version: version(crate::style::CSS.as_bytes()),
            icons: icons::Icons::render(),
        }
    }

    /// The public address of the site, with the base path.
    pub fn origin(&self, req: &Request) -> String {
        if let Some(url) = &self.site_url {
            return url.clone();
        }
        let header = |name: &str| {
            req.header(name)
                .map(|v| v.split(',').next().unwrap_or("").trim().to_owned())
        };
        let host = header("x-forwarded-host")
            .or_else(|| header("host"))
            .unwrap_or_default();
        if host.is_empty()
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
        {
            return format!("http://localhost{}", base());
        }
        let proto = if header("x-forwarded-proto").as_deref() == Some("https") {
            "https"
        } else {
            "http"
        };
        format!("{proto}://{host}{}", base())
    }
}

/// `/`: the home page in the browser's language.
fn root(req: &Request) -> Response {
    let lang = pick_lang(req.header("accept-language").unwrap_or(""));
    Redirect::to(link(&format!("/{}/", lang.code())))
        .into_response()
        .header("vary", "Accept-Language")
        .header("cache-control", "no-cache")
}

/// A page: `/{lang}/`, `/{lang}/accessibility/`…
fn page(site: &Site, req: &Request) -> Response {
    let path = req.path();
    let Some(route) = Route::parse(path) else {
        return not_found(site, req);
    };
    if route.page == PageKind::NotFound {
        return not_found(site, req);
    }
    if !path.ends_with('/') {
        return Redirect::permanent(format!("{}/", link(path))).into_response();
    }
    let ctx = pages::Ctx::new(site, route, site.origin(req));
    pages::render(&ctx)
        .into_response()
        .header("cache-control", "no-cache")
}

fn not_found(site: &Site, req: &Request) -> Response {
    let lang = Route::parse(req.path()).map_or_else(
        || pick_lang(req.header("accept-language").unwrap_or("")),
        |r| r.lang,
    );
    let ctx = pages::Ctx::new(site, Route::new(lang, PageKind::NotFound), site.origin(req));
    pages::render(&ctx).into_response()
}

fn asset(content_type: &'static str, body: Vec<u8>) -> Response {
    Response::new()
        .header("content-type", content_type)
        .header("cache-control", "public, max-age=31536000, immutable")
        .send(body)
}

fn stylesheet(_site: &Site, _req: &Request) -> Response {
    asset(
        "text/css; charset=utf-8",
        crate::style::CSS.as_bytes().to_vec(),
    )
}

fn logo(_site: &Site, _req: &Request) -> Response {
    asset(
        "image/svg+xml",
        crate::art::app_icon(0.0, true).into_bytes(),
    )
}

/// `/assets/3d/{name}.png`: a picture of the game in 3D.
fn picture(site: &Site, req: &Request) -> Response {
    let name = req
        .path()
        .rsplit('/')
        .next()
        .unwrap_or("")
        .trim_end_matches(".png");
    match gallery::image(name) {
        Some(png) => Response::new()
            .header("content-type", "image/png")
            .header("cache-control", "public, max-age=86400")
            .send(png.to_vec()),
        None => not_found(site, req),
    }
}

/// `/creatures/{species}-{stage}.webp`: the portrait of a creature.
fn creature(site: &Site, req: &Request) -> Response {
    match gallery::portrait(req.path().rsplit('/').next().unwrap_or("")) {
        Some(webp) => asset("image/webp", webp.to_vec()),
        None => not_found(site, req),
    }
}

/// `/people/…`: the characters' data and textures for the browser, and the sheet of their
/// portraits for the picker (`/people/everyone.jpg`).
fn people(site: &Site, req: &Request) -> Response {
    let file = req.path().rsplit('/').next().unwrap_or("");
    // The characters' data, gzipped once (a third smaller), for the browsers that take it.
    let gzip = req
        .header("accept-encoding")
        .is_some_and(|e| e.split(',').any(|x| x.trim().starts_with("gzip")));
    if file == "people.bin" && gzip {
        return asset("application/octet-stream", people_gz().to_vec())
            .header("content-encoding", "gzip")
            .header("vary", "Accept-Encoding");
    }
    let (kind, body): (&str, Option<Vec<u8>>) = match file {
        "people.bin" => (
            "application/octet-stream",
            Some(koru_view::people::data().to_vec()),
        ),
        "everyone.jpg" => ("image/jpeg", everyone().map(<[u8]>::to_vec)),
        _ => (
            "image/jpeg",
            file.strip_suffix(".jpg")
                .and_then(koru_view::textures::bytes)
                .map(<[u8]>::to_vec),
        ),
    };
    match body {
        Some(b) => asset(kind, b),
        None => not_found(site, req),
    }
}

/// `people.bin`, gzipped once.
fn people_gz() -> &'static [u8] {
    use std::io::Write;
    use std::sync::OnceLock;
    static GZ: OnceLock<Vec<u8>> = OnceLock::new();
    GZ.get_or_init(|| {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
        let _ = e.write_all(koru_view::people::data());
        e.finish().unwrap_or_default()
    })
}

/// The portraits of all the characters on one sheet (10 columns of 96 × 128), drawn once.
pub fn everyone() -> Option<&'static [u8]> {
    use std::sync::OnceLock;
    static SHEET: OnceLock<Option<Vec<u8>>> = OnceLock::new();
    SHEET
        .get_or_init(|| koru_view::render::portraits(10, 96, 128).map(|i| i.to_jpeg(80)))
        .as_deref()
}

/// The PNG icons and the Open Graph image, drawn once at startup.
fn png(site: &Site, req: &Request) -> Response {
    let name = req.path().rsplit('/').next().unwrap_or("");
    let name = if req.path() == "/favicon.ico" {
        "favicon.png"
    } else {
        name
    };
    match site.icons.get(name) {
        Some(bytes) => Response::new()
            .header("content-type", "image/png")
            .header("cache-control", "public, max-age=604800")
            .send(bytes.to_vec()),
        None => not_found(site, req),
    }
}

/// `/{lang}/manifest.webmanifest`, and `/manifest.webmanifest` for the apps installed when
/// there was only one.
fn manifest(_site: &Site, req: &Request) -> Response {
    let lang = Route::parse(req.path()).map_or(Lang::Fr, |r| r.lang);
    Response::new()
        .header("content-type", "application/manifest+json")
        .header("cache-control", "no-cache")
        .send(pwa::manifest(lang))
}

/// `/assets/pwa/{file}`: a picture of the installation sheet.
fn shot(site: &Site, req: &Request) -> Response {
    match pwa::shot(req.path().rsplit('/').next().unwrap_or("")) {
        Some(bytes) => Response::new()
            .header("content-type", "image/webp")
            .header("cache-control", "public, max-age=604800")
            .send(bytes.to_vec()),
        None => not_found(site, req),
    }
}

fn sitemap(site: &Site, req: &Request) -> Response {
    let origin = site.origin(req);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for route in Route::all() {
        xml.push_str(&format!("<url><loc>{origin}{}</loc>", route.path()));
        for lang in Lang::ALL {
            xml.push_str(&format!(
                r#"<xhtml:link rel="alternate" hreflang="{}" href="{origin}{}"/>"#,
                lang.code(),
                route.with_lang(lang).path()
            ));
        }
        xml.push_str(&format!(
            r#"<xhtml:link rel="alternate" hreflang="x-default" href="{origin}{}"/></url>"#,
            route.with_lang(Lang::Fr).path()
        ));
        xml.push('\n');
    }
    xml.push_str("</urlset>\n");
    Response::new()
        .header("content-type", "application/xml; charset=utf-8")
        .send(xml)
}

fn robots(site: &Site, req: &Request) -> Response {
    Response::new()
        .header("content-type", "text/plain; charset=utf-8")
        .send(format!(
            "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
            site.origin(req)
        ))
}

/// Routes a handler that only needs the site and the request.
fn route(app: &mut App, path: &str, site: &Arc<Site>, handler: fn(&Site, &Request) -> Response) {
    let site = site.clone();
    app.get(path, move |req: Request| {
        let site = site.clone();
        async move { handler(&site, &req) }
    });
}

/// The application, ready to run, test or export.
pub fn app(site: Arc<Site>) -> App {
    let mut app = App::new();
    // Pages, styles, scripts and the WebAssembly bundle travel compressed (Brotli or gzip):
    // the game opens sooner on a phone.
    app.middleware(middleware::compress());
    app.get("/", |req: Request| async move { root(&req) });
    route(&mut app, "/assets/koru.css", &site, stylesheet);
    route(&mut app, "/assets/logo.svg", &site, logo);
    route(&mut app, "/assets/og.png", &site, png);
    route(&mut app, "/icons/:file", &site, png);
    route(&mut app, "/assets/3d/:file", &site, picture);
    route(&mut app, "/creatures/:file", &site, creature);
    route(&mut app, "/people/:file", &site, people);
    route(&mut app, "/favicon.ico", &site, png);
    route(&mut app, "/sitemap.xml", &site, sitemap);
    route(&mut app, "/robots.txt", &site, robots);
    // Installable on phones, readable offline: each language has its manifest, so the
    // installed app opens in the language it was installed from.
    route(&mut app, "/assets/pwa/:file", &site, shot);
    route(&mut app, "/manifest.webmanifest", &site, manifest);
    for lang in Lang::ALL {
        route(&mut app, &pwa::manifest_path(lang), &site, manifest);
    }
    let worker = pwa::worker(&site, &pwa::live_version(&site));
    app.get("/sw.js", move |_: Request| {
        let worker = worker.clone();
        async move {
            Response::new()
                .header("content-type", "text/javascript; charset=utf-8")
                .header("cache-control", "no-cache")
                .send(worker)
        }
    });
    for path in ["/:lang", "/:lang/:page"] {
        route(&mut app, path, &site, page);
    }
    let fallback = site.clone();
    app.fallback(move |req: Request| {
        let site = fallback.clone();
        async move { not_found(&site, &req) }
    });
    app
}

/// `cargo run`: the server, on `PORT` (set by the host) or 3000.
pub fn run() -> io::Result<()> {
    // The 3D pictures of the gallery are drawn in the background, ready for the first visit.
    gallery::prepare();
    crate::routes::set_base(&std::env::var("BASE_PATH").unwrap_or_default());
    let site = Arc::new(Site::new(true, std::env::var("SITE_URL").ok()));
    app(site).run()
}
