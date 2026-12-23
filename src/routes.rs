//! The addresses of the site, shared by the server, the static export and the browser.
//!
//! Every page lives under its language: `/{lang}/`, `/{lang}/accessibility/`… A site
//! published under a sub-path (`/KORU`) prefixes every link with
//! [`base`], set once at startup with [`set_base`].

use std::sync::RwLock;

use crate::i18n::Lang;

static BASE: RwLock<String> = RwLock::new(String::new());

/// Sets the base path (`""` or `/KORU`): leading slash, no trailing slash.
pub fn set_base(base: &str) {
    let trimmed = base.trim().trim_end_matches('/');
    let value = if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    };
    if let Ok(mut b) = BASE.write() {
        *b = value;
    }
}

/// The base path (`""` or `/KORU`).
pub fn base() -> String {
    BASE.read().map(|b| b.clone()).unwrap_or_default()
}

/// `path` behind the base path.
pub fn link(path: &str) -> String {
    format!("{}{path}", base())
}

/// The pages of a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Play,
    Accessibility,
    Privacy,
    Legal,
    NotFound,
    /// Shown by the service worker without network, for a page never opened before.
    Offline,
}

impl Page {
    /// The pages that exist in every language (not the "not found" and offline pages).
    pub const ALL: [Page; 5] = [
        Page::Home,
        Page::Play,
        Page::Accessibility,
        Page::Privacy,
        Page::Legal,
    ];

    /// The part of the address after the language (`""`, `accessibility/`…).
    pub fn slug(self) -> &'static str {
        match self {
            Page::Home => "",
            Page::Play => "play/",
            Page::Accessibility => "accessibility/",
            Page::Privacy => "privacy/",
            Page::Legal => "legal/",
            Page::NotFound => "404/",
            Page::Offline => "offline/",
        }
    }

    fn parse(slug: &str) -> Option<Page> {
        Page::ALL
            .into_iter()
            .chain([Page::NotFound, Page::Offline])
            .find(|p| p.slug().trim_end_matches('/') == slug)
    }
}

/// A page in a language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub lang: Lang,
    pub page: Page,
}

impl Route {
    pub fn new(lang: Lang, page: Page) -> Route {
        Route { lang, page }
    }

    /// Every page of the site, in every language.
    pub fn all() -> Vec<Route> {
        Lang::ALL
            .into_iter()
            .flat_map(|lang| {
                Page::ALL
                    .into_iter()
                    .map(move |page| Route::new(lang, page))
            })
            .collect()
    }

    /// The address without the base path: `/fr/`, `/en/privacy/`…
    pub fn path(self) -> String {
        format!("/{}/{}", self.lang.code(), self.page.slug())
    }

    /// The address with the base path, for links.
    pub fn href(self) -> String {
        link(&self.path())
    }

    pub fn with_lang(self, lang: Lang) -> Route {
        Route::new(lang, self.page)
    }

    /// Reads an address without the base path (`/fr/legal/`, `/es`). `None` when the
    /// language is unknown; [`Page::NotFound`] when the page is.
    pub fn parse(path: &str) -> Option<Route> {
        let mut parts = path.trim_matches('/').split('/');
        let lang = Lang::parse(parts.next()?)?;
        let rest: Vec<&str> = parts.filter(|p| !p.is_empty()).collect();
        let page = match rest.as_slice() {
            [] => Page::Home,
            [slug] => Page::parse(slug).unwrap_or(Page::NotFound),
            _ => Page::NotFound,
        };
        Some(Route::new(lang, page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_writes_addresses() {
        for route in Route::all() {
            assert_eq!(Route::parse(&route.path()), Some(route));
        }
        assert_eq!(Route::parse("/es"), Some(Route::new(Lang::Es, Page::Home)));
        assert_eq!(
            Route::parse("/fr/nope/"),
            Some(Route::new(Lang::Fr, Page::NotFound))
        );
        assert_eq!(Route::parse("/de/"), None);
        assert_eq!(Route::all().len(), 15);
    }
}
