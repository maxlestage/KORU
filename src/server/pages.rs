//! The pages of the site, built with active views: the layout (header, bottom bar for
//! one thumb, menu sheet, footer), the home page and the long pages.

use paquets::active::Prefetch;
use paquets::prelude::*;

use super::{REPO, Site, pwa};
use crate::art::{self, CREATURES, Seeded, icon, logo_mark};
use crate::i18n::{Lang, LongPage, Texts};
use crate::routes::{Page as PageKind, Route, base, link};

/// Everything a page needs to render.
pub struct Ctx<'a> {
    pub site: &'a Site,
    pub route: Route,
    /// The public address of the site, with the base path.
    pub origin: String,
}

impl<'a> Ctx<'a> {
    pub fn new(site: &'a Site, route: Route, origin: String) -> Ctx<'a> {
        Ctx {
            site,
            route,
            origin,
        }
    }

    fn lang(&self) -> Lang {
        self.route.lang
    }

    fn t(&self) -> &'static Texts {
        self.route.lang.texts()
    }

    /// A section of the home page, from any page.
    fn section(&self, id: &str) -> String {
        if self.route.page == PageKind::Home {
            format!("#{id}")
        } else {
            format!("{}#{id}", Route::new(self.lang(), PageKind::Home).href())
        }
    }

    fn page(&self, page: PageKind) -> String {
        Route::new(self.lang(), page).href()
    }
}

/// The ids of the home sections, in the order of [`Texts::nav`].
const SECTIONS: [&str; 7] = [
    "game",
    "creatures",
    "access",
    "systems",
    "tech",
    "roadmap",
    "faq",
];
const SECTION_ICONS: [&str; 7] = [
    "compass", "paw", "access", "layers", "code", "flag", "alert",
];

fn raw(class: &'static str, html: String) -> Element {
    span().class(class).attr("aria-hidden", "true").html(html)
}

fn eyebrow(num: usize, text: &str) -> Element {
    p().class("eyebrow")
        .child(el("b").text(num.to_string()))
        .child(span().text(text.to_owned()))
}

fn head(num: usize, label: &str, title: &str, lead: &str, center: bool) -> Element {
    div()
        .class(if center { "head head--center" } else { "head" })
        .attr("data-reveal", "")
        .child(eyebrow(num, label))
        .child(h2().class("h2 grad").text(title.to_owned()))
        .child(p().class("lead").text(lead.to_owned()))
}

fn delay(i: usize) -> String {
    format!("--d:{}ms", (i % 4) * 90)
}

// ----- Layout ------------------------------------------------------------------------

fn lang_links(ctx: &Ctx<'_>, class: &'static str) -> Element {
    div()
        .class(class)
        .attr("role", "group")
        .attr("aria-label", ctx.t().language)
        .children(Lang::ALL.map(|l| {
            let mut a = a()
                .href(ctx.route.with_lang(l).href())
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .attr("aria-label", l.name())
                .text(l.code());
            if l == ctx.lang() {
                a = a.attr("aria-current", "true");
            }
            a
        }))
}

fn topbar(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    header().class("top").child(
        div()
            .class("wrap top__in")
            .child(
                a().class("brand")
                    .href(ctx.page(PageKind::Home))
                    .attr("aria-label", format!("KORU — {}", t.home))
                    .child(raw("", logo_mark("logo")))
                    .child(span().text("KORU")),
            )
            .child(
                nav()
                    .class("nav")
                    .attr("aria-label", t.menu)
                    .children(
                        t.nav
                            .iter()
                            .zip(SECTIONS)
                            .take(5)
                            .map(|(label, id)| a().href(ctx.section(id)).text(label.to_owned())),
                    )
                    .child(
                        a().class("nav__play")
                            .href(ctx.page(PageKind::Play))
                            .child(raw("", icon("play")))
                            .child(span().text(t.play_nav)),
                    ),
            )
            .child(
                span()
                    .class("pill soon")
                    .child(span().class("pill__dot"))
                    .text(t.soon),
            )
            .child(lang_links(ctx, "langs"))
            .child(island("calm", ctx.lang().code(), crate::islands::calm)),
    )
}

/// The navigation of phones: at the bottom of the screen, within reach of one thumb.
fn bottom_bar(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let mut bar = nav().class("bar").attr("aria-label", t.menu);
    let items = [
        (ctx.section(SECTIONS[0]), SECTION_ICONS[0], t.nav[0], ""),
        (ctx.page(PageKind::Play), "play", t.play_nav, "bar__play"),
        (ctx.section(SECTIONS[2]), SECTION_ICONS[2], t.nav[2], ""),
    ];
    for (href, ic, label, class) in items {
        let mut link = a()
            .href(href)
            .child(raw("", icon(ic)))
            .child(span().text(label.to_owned()));
        if !class.is_empty() {
            link = link.class(class);
        }
        if class == "bar__play" && ctx.route.page == PageKind::Play {
            link = link.attr("aria-current", "page");
        }
        bar = bar.child(link);
    }
    bar.child(
        button()
            .class("bar__menu")
            .attr("type", "button")
            .attr("popovertarget", "menu")
            .attr("aria-haspopup", "dialog")
            .child(raw("", icon("menu")))
            .child(span().text(t.menu)),
    )
}

fn menu_sheet(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let mut links: Vec<(String, &str, &str)> = vec![
        (ctx.page(PageKind::Home), t.home, "home"),
        (ctx.page(PageKind::Play), t.play_cta, "play"),
    ];
    for (i, id) in SECTIONS.iter().enumerate() {
        links.push((ctx.section(id), t.nav[i], SECTION_ICONS[i]));
    }
    links.push((
        ctx.page(PageKind::Accessibility),
        t.accessibility.title,
        "access",
    ));
    div()
        .id("menu")
        .class("sheet")
        .attr("popover", "")
        .attr("role", "dialog")
        .attr("aria-label", t.menu)
        .child(
            div()
                .class("sheet__head")
                .child(strong().text(t.menu))
                .child(
                    button()
                        .class("sheet__close")
                        .attr("type", "button")
                        .attr("popovertarget", "menu")
                        .attr("popovertargetaction", "hide")
                        .attr("aria-label", t.close)
                        .html(icon("close")),
                ),
        )
        .child(nav().attr("aria-label", t.menu).child(ul().children(
            links.into_iter().enumerate().map(|(i, (href, label, ic))| {
                li().style(format!("--i:{i}")).child(
                    a().href(href)
                        .attr("data-close-menu", "")
                        .child(raw("", icon(ic)))
                        .child(span().text(label.to_owned())),
                )
            }),
        )))
        .child(lang_links(ctx, "sheet__langs"))
}

fn fireflies(count: usize, seed: u64) -> Element {
    let mut r = Seeded::new(seed);
    div()
        .class("fireflies")
        .attr("aria-hidden", "true")
        .children((0..count).map(|_| {
            span().class("firefly").style(format!(
                "left:{:.1}%;top:{:.1}%;--d:-{:.1}s;--t:{:.1}s;--x:{:.0}px;--y:{:.0}px",
                r.range(3.0, 95.0),
                r.range(8.0, 90.0),
                r.range(0.0, 8.0),
                r.range(5.0, 10.0),
                r.range(-40.0, 40.0),
                r.range(-50.0, 10.0)
            ))
        }))
}

fn footer_link(href: String, label: &str, current: bool, external: bool) -> Element {
    let mut link = a().href(href).text(label.to_owned());
    if current {
        link = link.attr("aria-current", "page");
    }
    if external {
        link = link.attr("rel", "noopener");
    }
    li().child(link)
}

/// The other sites of the author, published next to this one.
const SAME_AUTHOR: [&str; 7] = [
    "Rythme", "Facile", "FERRO", "RYVEX", "VYRON", "HOSTRIX", "RUNIX",
];

/// A titled list of links: a navigation of its own, named by its title.
fn footer_col(id: &str, title: &str, items: Vec<Element>) -> Element {
    let id = format!("foot-{id}");
    nav()
        .attr("aria-labelledby", id.clone())
        .attr("data-reveal", "")
        .child(h2().id(id).text(title.to_owned()))
        .child(ul().children(items))
}

/// How to install the site on each device, readable without any script. Hidden in the
/// installed app.
fn footer_install(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let devices = ["phone", "tablet", "layers"];
    el("details")
        .class("footer__install")
        .child(
            el("summary")
                .child(raw("", icon("download")))
                .child(span().text(t.footer_install))
                .child(raw("footer__chevron", icon("down"))),
        )
        .child(
            ul().children(t.footer_install_steps.iter().zip(devices).map(
                |((device, step), ic)| {
                    li().child(raw("", icon(ic)))
                        .child(span().child(strong().text(*device)).text(*step))
                },
            )),
        )
}

fn site_footer(ctx: &Ctx<'_>) -> Node {
    let t = ctx.t();
    let page = ctx.route.page;
    let section = |id: &str, label: &str| footer_link(ctx.section(id), label, false, false);
    let game = vec![
        footer_link(
            ctx.page(PageKind::Play),
            t.play_title,
            page == PageKind::Play,
            false,
        ),
        section("game", t.nav[0]),
        section("creatures", t.nav[1]),
        section("access", t.nav[2]),
        section("systems", t.nav[3]),
        section("gallery", t.gallery_eyebrow),
        section("roadmap", t.nav[5]),
    ];
    let resources = vec![
        section("faq", t.nav[6]),
        section("tech", t.nav[4]),
        footer_link(REPO.to_owned(), t.footer_source, false, true),
        footer_link(format!("{REPO}/issues"), t.footer_issues, false, true),
        footer_link(format!("{REPO}/commits/master"), t.footer_news, false, true),
        footer_link(link("/sitemap.xml"), t.footer_sitemap, false, false),
    ];
    let author = SAME_AUTHOR
        .iter()
        .map(|name| {
            footer_link(
                format!("https://maxlestage.github.io/{name}/"),
                name,
                false,
                true,
            )
        })
        .collect();
    let legal = vec![
        footer_link(
            ctx.page(PageKind::Legal),
            t.legal.title,
            page == PageKind::Legal,
            false,
        ),
        footer_link(
            ctx.page(PageKind::Privacy),
            t.privacy.title,
            page == PageKind::Privacy,
            false,
        ),
        footer_link(
            format!("{}#licence", ctx.page(PageKind::Legal)),
            t.licence,
            false,
            false,
        ),
        footer_link(
            ctx.page(PageKind::Accessibility),
            t.accessibility.title,
            page == PageKind::Accessibility,
            false,
        ),
    ];
    let langs = Lang::ALL
        .iter()
        .map(|l| {
            let mut link = a()
                .href(ctx.route.with_lang(*l).href())
                .attr("hreflang", l.code())
                .attr("lang", l.code())
                .text(l.name());
            if *l == ctx.lang() {
                link = link.attr("aria-current", "true");
            }
            li().child(link)
        })
        .collect();
    let values = ["shield", "leaf", "pause", "phone"];
    let store = |ic: &str, top: &str, name: &str| {
        div().class("store").child(raw("", icon(ic))).child(
            span()
                .child(strong().text(name.to_owned()))
                .text(top.to_owned()),
        )
    };
    let meta = [
        ("sparkles", t.footer_status),
        ("code", t.footer_built),
        ("layers", t.footer_stack),
        ("heart", t.footer_made),
    ];
    fragment([
        Node::from(raw("", art::wave(""))),
        footer()
            .class("footer")
            .child(fireflies(10, 99))
            .child(
                div()
                    .class("wrap")
                    .child(
                        div()
                            .class("footer__brand")
                            .child(
                                div()
                                    .child(
                                        a().class("brand")
                                            .href(ctx.page(PageKind::Home))
                                            .child(raw("", logo_mark("logo")))
                                            .child(span().text("KORU")),
                                    )
                                    .child(p().class("footer__tag").text(t.footer_tagline))
                                    .child(p().text(t.footer_about)),
                            )
                            .child(ul().class("footer__values").children(
                                t.footer_values.iter().zip(values).map(|(v, ic)| {
                                    li().child(raw("", icon(ic))).text(v.to_owned())
                                }),
                            )),
                    )
                    .child(
                        div()
                            .class("footer__cols")
                            .child(footer_col("game", t.footer_cols[0], game))
                            .child(footer_col("resources", t.footer_cols[1], resources))
                            .child(footer_col("author", t.footer_cols[2], author))
                            .child(
                                div()
                                    .class("footer__pair")
                                    .child(footer_col("legal", t.footer_cols[3], legal))
                                    .child(footer_col("langs", t.footer_cols[4], langs)),
                            ),
                    )
                    .child(
                        div()
                            .class("footer__apps")
                            .child(
                                div()
                                    .class("footer__platforms")
                                    .attr("role", "group")
                                    .attr("aria-label", t.footer_platforms)
                                    .child(store("phone", t.coming, "App Store"))
                                    .child(store("tablet", t.coming, "Google Play"))
                                    .child(store("offline", t.footer_offline, "Web · PWA")),
                            )
                            .child(footer_install(ctx)),
                    )
                    .child(
                        ul().class("footer__meta").children(
                            meta.map(|(ic, text)| li().child(raw("", icon(ic))).text(text)),
                        ),
                    )
                    .child(
                        div()
                            .class("footer__end")
                            .child(p().class("footer__copy").text(t.footer_copyright))
                            .child(p().class("footer__notice").text(t.footer_independent))
                            .child(span().class("footer__dash").attr("aria-hidden", "true"))
                            .child(
                                p().class("footer__sign")
                                    .child(strong().text(t.footer_signature)),
                            )
                            .child(
                                a().class("totop")
                                    .href("#top")
                                    .attr("aria-label", t.totop)
                                    .attr("title", t.totop)
                                    .child(raw("", icon("up"))),
                            ),
                    ),
            )
            .child(raw(
                "footer__crew",
                koru_view::creature_svg(koru_core::SpeciesId::Fernu, 1, ""),
            ))
            .into(),
    ])
}

/// The page around `content`: SEO tags, styles, header, menus and footer.
fn layout(ctx: &Ctx<'_>, title: &str, description: &str, content: Element) -> Page {
    let lang = ctx.lang();
    let route = ctx.route;
    let mut seo = Seo::new()
        .site_name("KORU")
        .base_url(ctx.origin.clone())
        .image("/assets/og.png")
        .meta_property("og:image:width", "1200")
        .meta_property("og:image:height", "630")
        .meta_property("og:image:alt", "KORU")
        .og_type("website")
        .locale(lang.locale())
        .meta_name("author", "Maxime Nathan Lestage");
    if matches!(route.page, PageKind::NotFound | PageKind::Offline) {
        seo = seo.noindex(true);
    } else {
        seo = seo.canonical(route.path());
        for l in Lang::ALL {
            seo = seo.alternate(l.code(), route.with_lang(l).path());
        }
        seo = seo.alternate("x-default", route.with_lang(Lang::Fr).path());
    }
    if route.page == PageKind::Home {
        seo = seo.json_ld(format!(
            r#"{{"@context":"https://schema.org","@type":"VideoGame","name":"KORU","description":{},"genre":["Adventure","RPG"],"gamePlatform":["iOS","Android"],"inLanguage":["fr","en","es"],"url":"{}{}","author":{{"@type":"Person","name":"Maxime Nathan Lestage"}}}}"#,
            json_string(ctx.t().meta_description),
            ctx.origin,
            route.path()
        ));
    }
    let head_html = format!(
        r#"<meta name="color-scheme" content="dark"/><link rel="icon" href="{}" type="image/svg+xml"/>{}"#,
        link("/assets/logo.svg"),
        pwa::head(lang)
    );
    let root = div()
        .class("site")
        .id("top")
        .attr("data-base", base())
        .child(a().class("skip").href("#main").text(ctx.t().skip))
        .child(div().class("progress").attr("aria-hidden", "true"))
        .child(topbar(ctx))
        .child(content.id("main"))
        .child(site_footer(ctx))
        .child(bottom_bar(ctx))
        .child(menu_sheet(ctx));
    Page::new(title)
        .lang(lang.code())
        .description(description)
        .seo(seo)
        .plain()
        .stylesheet(format!(
            "{}?v={}",
            link("/assets/koru.css"),
            ctx.site.css_version
        ))
        .head(head_html)
        .prefetch(Prefetch::Hover)
        .body(root)
}

/// A JSON string literal.
pub(super) fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ----- Home ----------------------------------------------------------------------------

fn hero(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let mut r = Seeded::new(3);
    let clouds = div()
        .class("clouds")
        .attr("aria-hidden", "true")
        .children((0..5).map(|i| {
            div().class("cloud").style(format!(
                "top:{:.0}%;--w:{:.1}rem;--t:{:.0}s;--d:-{:.0}s;opacity:{:.2}",
                r.range(4.0, 40.0),
                r.range(5.0, 11.0),
                r.range(35.0, 70.0),
                r.range(0.0, 60.0) + i as f64 * 7.0,
                r.range(0.6, 1.0)
            ))
        }));
    let letters = "KORU".chars().enumerate().map(|(i, c)| {
        span()
            .attr("aria-hidden", "true")
            .style(format!("--i:{i}"))
            .text(c.to_string())
    });
    let buddies = [
        (0usize, "buddy", "0s"),
        (2, "buddy buddy--lumi", "0s"),
        (4, "buddy", "-.9s"),
        (3, "buddy", "-1.7s"),
    ];
    section()
        .class("hero")
        .attr("aria-labelledby", "hero-title")
        .child(div().class("sun").attr("aria-hidden", "true"))
        .child(clouds)
        .child(raw("", art::hero_scene()))
        .child(fireflies(18, 7))
        .child(
            div()
                .class("wrap hero__in")
                .child(
                    p().class("pill")
                        .child(span().class("pill__dot"))
                        .text(t.hero_kicker),
                )
                .child(
                    h1().class("title")
                        .id("hero-title")
                        .child(span().class("sr-only").text("KORU"))
                        .children(letters),
                )
                .child(p().class("tagline").text(t.hero_tagline))
                .child(p().class("hero__text").text(t.hero_text))
                .child(
                    div()
                        .class("hero__cta")
                        .child(
                            a().class("btn btn--fern")
                                .href(ctx.page(PageKind::Play))
                                .child(raw("", icon("play")))
                                .child(span().text(t.play_cta)),
                        )
                        .child(
                            a().class("btn btn--ghost")
                                .href("#game")
                                .child(span().text(t.hero_cta))
                                .child(raw("", icon("right"))),
                        ),
                ),
        )
        .child(
            div()
                .class("buddies")
                .attr("aria-hidden", "true")
                .children(buddies.map(|(i, class, d)| {
                    span()
                        .style(format!("--d:{d}"))
                        .class(class)
                        .html(art::creature(&CREATURES[i], 0, ""))
                })),
        )
        .child(
            a().class("scroll-cue")
                .href("#stats")
                .child(span().text(t.scroll))
                .child(raw("", icon("down"))),
        )
}

fn stats(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("stats")
        .id("stats")
        .attr("aria-label", t.hero_kicker)
        .child(
            div().class("wrap").child(
                div()
                    .class("stats__grid")
                    .children(
                        t.stats
                            .iter()
                            .enumerate()
                            .map(|(i, (value, suffix, label))| {
                                div()
                                    .class("stat")
                                    .attr("data-reveal", "zoom")
                                    .style(delay(i))
                                    .child(
                                        strong()
                                            .class("stat__value")
                                            .attr("data-count", value.to_owned())
                                            .text(format!("{value}{suffix}")),
                                    )
                                    .child(span().class("stat__label").text(label.to_owned()))
                            }),
                    ),
            ),
        )
}

fn marquee(ctx: &Ctx<'_>) -> Element {
    let words = ctx.t().marquee;
    let run = |hidden: bool| {
        let mut d = div();
        if hidden {
            d = d.attr("aria-hidden", "true");
        }
        d.style("display:flex")
            .children(words.iter().map(|w| span().text(w.to_owned())))
    };
    div().class("marquee").child(
        div()
            .class("marquee__track")
            .child(run(false))
            .child(run(true)),
    )
}

fn game(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons = ["compass", "eye", "heart", "sparkles"];
    let bubbles = [
        "bubble",
        "bubble bubble--sky",
        "bubble bubble--sun",
        "bubble bubble--lilac",
    ];
    section().class("section").id("game").child(
        div()
            .class("wrap")
            .child(head(1, t.game_eyebrow, t.game_title, t.game_lead, false))
            .child(
                div()
                    .class("grid grid--2 grid--4")
                    .children(t.pillars.iter().enumerate().map(|(i, (title, text))| {
                        article()
                            .class("card")
                            .attr("data-reveal", "")
                            .style(delay(i))
                            .child(raw(bubbles[i], icon(icons[i])))
                            .child(h3().text(title.to_owned()))
                            .child(p().text(text.to_owned()))
                    })),
            )
            .child(
                figure()
                    .class("quote")
                    .attr("data-reveal", "tilt")
                    .child(raw("", logo_mark("logo")))
                    .child(blockquote().child(p().text(t.koru_quote))),
            ),
    )
}

/// The people of the story, in the order of [`Texts::story_people`].
const STORY_PEOPLE: [koru_core::story::Speaker; 7] = {
    use koru_core::story::Speaker::*;
    [Aroha, Kai, Tama, Lila, Rongo, Hine, Keeper]
};

/// The story: what it is about, and the people the player meets, with their portraits.
fn story(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let gl = match ctx.lang() {
        Lang::Fr => koru_core::text::Lang::Fr,
        Lang::En => koru_core::text::Lang::En,
        Lang::Es => koru_core::text::Lang::Es,
    };
    section().class("section section--alt").id("story").child(
        div()
            .class("wrap")
            .child(
                div()
                    .class("head")
                    .attr("data-reveal", "")
                    .child(p().class("eyebrow").child(span().text(t.story_eyebrow)))
                    .child(h2().class("h2 grad").text(t.story_title))
                    .child(p().class("lead").text(t.story_lead)),
            )
            .child(ul().class("cast").children(STORY_PEOPLE.iter().zip(t.story_people).enumerate().map(
                |(i, (sp, role))| {
                    // A window on the sheet of the 250 portraits (10 columns, 25 rows).
                    let n = u32::from(sp.person());
                    let (col, row) = (n % 10, n / 10);
                    li().class("cast__one")
                        .attr("data-reveal", "")
                        .style(delay(i))
                        .html(format!(
                            r#"<span class="cast__face" role="img" aria-label="{name}" style="background-position:{:.4}% {:.4}%"></span><div><h3>{name}</h3><p>{}</p></div>"#,
                            col as f32 * 100.0 / 9.0,
                            row as f32 * 100.0 / 24.0,
                            escape(role),
                            name = escape(koru_core::tales::speaker(*sp, gl)),
                        ))
                },
            ))),
    )
}

fn creatures(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section()
        .class("section section--alt")
        .id("creatures")
        .child(
            div()
                .class("wrap")
                .child(head(
                    2,
                    t.creatures_eyebrow,
                    t.creatures_title,
                    t.creatures_lead,
                    false,
                ))
                .child(
                    ul().class("creatures")
                        .children(CREATURES.iter().enumerate().map(|(i, c)| {
                            let gl = match ctx.lang() {
                                Lang::Fr => koru_core::text::Lang::Fr,
                                Lang::En => koru_core::text::Lang::En,
                                Lang::Es => koru_core::text::Lang::Es,
                            };
                            let species =
                                koru_view::species(c.key).unwrap_or(koru_core::SpeciesId::Fernu);
                            let kind = koru_core::text::kind(species, gl);
                            let text = koru_core::text::species_story(species, gl);
                            li().class("creature")
                                .attr("data-reveal", "zoom")
                                .style(format!("--c:{};{}", c.colors.0, delay(i)))
                                .html(format!(
                                    r#"{}<h3>{}</h3><span class="chip">{}</span><p>{}</p>"#,
                                    art::creature(c, 0, ""),
                                    c.name,
                                    escape(&kind),
                                    escape(text)
                                ))
                        })),
                )
                .child(
                    div()
                        .attr("data-reveal", "")
                        .child(
                            div()
                                .class("head")
                                .style("margin:3rem 0 0")
                                .child(
                                    h3().class("h2")
                                        .style("font-size:clamp(1.5rem,6vw,2.2rem)")
                                        .text(t.companion_title),
                                )
                                .child(p().class("lead").text(t.companion_text)),
                        )
                        .child(island(
                            "companion",
                            ctx.lang().code(),
                            crate::islands::companion,
                        )),
                ),
        )
}

/// The world of KORU in 3D: pictures drawn by the game's own presentation code.
fn gallery(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let gl = match ctx.lang() {
        Lang::Fr => koru_core::text::Lang::Fr,
        Lang::En => koru_core::text::Lang::En,
        Lang::Es => koru_core::text::Lang::Es,
    };
    let shots = super::gallery::SHOTS
        .iter()
        .enumerate()
        .map(|(i, (name, shot))| {
            use super::gallery::Shot;
            let caption = match shot {
                Shot::Place(p) => koru_core::text::place(*p, gl).to_owned(),
                Shot::Stream => t.gallery_stream.to_owned(),
                Shot::Battle => t.gallery_battle.to_owned(),
                Shot::World => t.gallery_world.to_owned(),
            };
            figure()
                .class("shot")
                .attr("data-reveal", "zoom")
                .style(delay(i))
                .child(
                    img()
                        .attr(
                            "src",
                            link(&format!(
                                "/assets/3d/{name}.png?v={}",
                                super::gallery::version()
                            )),
                        )
                        .attr("alt", caption.clone())
                        .attr("width", super::gallery::WIDTH.to_string())
                        .attr("height", super::gallery::HEIGHT.to_string())
                        .attr("loading", "lazy")
                        .attr("decoding", "async"),
                )
                .child(figcaption().text(caption))
        });
    section().class("section").id("gallery").child(
        div()
            .class("wrap")
            .child(
                div()
                    .class("head")
                    .attr("data-reveal", "")
                    .child(
                        p().class("eyebrow")
                            .child(el("b").text("3D"))
                            .child(span().text(t.gallery_eyebrow)),
                    )
                    .child(h2().class("h2 grad").text(t.gallery_title))
                    .child(p().class("lead").text(t.gallery_lead)),
            )
            .child(div().class("gallery").children(shots)),
    )
}

fn access(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    // As many as the cards: a card more without its icon does not build.
    let icons: [&str; 24] = [
        "hand",
        "mirror",
        "clock",
        "tap",
        "target",
        "speed",
        "vibrate",
        "save",
        "pointer",
        "play",
        "layers",
        "scale",
        "pause",
        "shield",
        "eye",
        "compass",
        "turn-left",
        "flag",
        "turn-right",
        "tap",
        "compass",
        "sound",
        "right",
        "access",
    ];
    let bubbles = [
        "bubble",
        "bubble bubble--sky",
        "bubble bubble--sun",
        "bubble bubble--lilac",
    ];
    let phone = figure()
        .class("hands")
        .attr("data-reveal", "")
        .child(
            div().class("phone").attr("aria-hidden", "true").child(
                div()
                    .class("phone__screen")
                    .child(
                        div()
                            .class("phone__label")
                            .child(span().text(t.hand_left))
                            .child(span().text(t.hand_right)),
                    )
                    .child(raw(
                        "phone__creature",
                        koru_view::creature_svg(koru_core::SpeciesId::Fernu, 1, ""),
                    ))
                    .child(div().class("phone__pad").children((0..4).map(|_| el("i"))))
                    .child(div().class("phone__thumb")),
            ),
        )
        .child(
            figcaption()
                .child(
                    p().style("font-size:1.2rem;font-weight:800;color:var(--text)")
                        .text(t.access[1].0),
                )
                .child(p().text(t.hand_caption)),
        );
    section().class("section access").id("access").child(
        div()
            .class("wrap")
            .child(head(
                3,
                t.access_eyebrow,
                t.access_title,
                t.access_lead,
                false,
            ))
            .child(phone)
            .child(
                div()
                    .class("grid grid--2 grid--4")
                    .children(t.access.iter().enumerate().map(|(i, (title, text))| {
                        article()
                            .class("card")
                            .attr("data-reveal", "")
                            .style(delay(i))
                            .child(raw(bubbles[i % 4], icon(icons[i])))
                            .child(h3().text(title.to_owned()))
                            .child(p().text(text.to_owned()))
                    })),
            )
            .child(
                a().class("more")
                    .href(ctx.page(PageKind::Accessibility))
                    .child(span().text(t.access_more))
                    .child(raw("", icon("right"))),
            ),
    )
}

fn systems(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let icons: [&str; 14] = [
        "swords", "paw", "heart", "sparkles", "flag", "bag", "chart", "save", "access", "star",
        "shield", "tap", "globe", "leaf",
    ];
    section().class("section section--alt").id("systems").child(
        div()
            .class("wrap")
            .child(head(
                4,
                t.systems_eyebrow,
                t.systems_title,
                t.systems_lead,
                true,
            ))
            .child(
                ul().class("systems")
                    .children(t.systems.iter().enumerate().map(|(i, (title, text))| {
                        li().class("system")
                            .attr("data-reveal", "zoom")
                            .style(format!("--d:{}ms", (i % 6) * 60))
                            .child(raw("", icon(icons[i])))
                            .child(strong().text(title.to_owned()))
                            .child(span().text(text.to_owned()))
                    })),
            ),
    )
}

fn tech(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let colors = ["#7cc7ff", "#c4b2ff", "#ff8a72", "#ffcf6e", "#6fe09a"];
    let badges = ["W", "⇅", "R", "S", "A"];
    let layer = |i: usize| {
        let (name, role, text) = t.layers[i];
        let class = if i == 2 { "layer layer--rust" } else { "layer" };
        div()
            .class(class)
            .attr("data-reveal", "")
            .style(format!("--c:{}", colors[i]))
            .child(
                span()
                    .class("layer__badge")
                    .attr("aria-hidden", "true")
                    .text(badges[i]),
            )
            .child(
                div()
                    .child(small().text(role.to_owned()))
                    .child(h3().text(name.to_owned()))
                    .child(p().text(text.to_owned())),
            )
    };
    let flow = || div().class("flow").attr("aria-hidden", "true");
    section().class("section").id("tech").child(
        div()
            .class("wrap")
            .child(head(5, t.tech_eyebrow, t.tech_title, t.tech_lead, true))
            .child(
                div()
                    .class("stack")
                    .child(layer(0))
                    .child(flow())
                    .child(layer(1))
                    .child(flow())
                    .child(layer(2))
                    .child(div().class("split").child(flow()).child(flow()))
                    .child(div().class("grid grid--2").child(layer(3)).child(layer(4))),
            )
            .child(div().class("rules").attr("data-reveal", "").children(
                t.rules.iter().enumerate().map(|(i, (name, rule))| {
                    let class = if i == 2 { "rule rule--yes" } else { "rule" };
                    let mark = if i == 2 { "✓" } else { "✕" };
                    span()
                        .class(class)
                        .child(span().attr("aria-hidden", "true").text(mark))
                        .child(el("b").text(name.to_owned()))
                        .text(format!(" · {rule}"))
                }),
            ))
            .child(
                div()
                    .class("note")
                    .attr("role", "note")
                    .attr("data-reveal", "")
                    .child(raw("", icon("alert")))
                    .child(
                        div()
                            .child(h3().text(t.tech_note_title))
                            .child(p().text(t.tech_note)),
                    ),
            ),
    )
}

fn roadmap(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section().class("section section--alt").id("roadmap").child(
        div()
            .class("wrap")
            .child(head(
                6,
                t.roadmap_eyebrow,
                t.roadmap_title,
                t.roadmap_lead,
                true,
            ))
            .child(ol().class("road").attr("data-reveal", "").children(
                t.phases.iter().enumerate().map(|(i, (title, text))| {
                    let (class, status) = match i {
                        0 => ("step step--now", t.now),
                        1 => ("step step--now", t.now),
                        2 => ("step step--next", t.next),
                        _ => ("step", t.later),
                    };
                    li().class(class)
                        .attr("data-reveal", "")
                        .style(format!("--d:{}ms", i * 120))
                        .child(span().class("step__status").text(status))
                        .child(h3().text(title.to_owned()))
                        .child(p().text(text.to_owned()))
                }),
            )),
    )
}

fn faq(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section().class("section").id("faq").child(
        div()
            .class("wrap")
            .child(head(7, t.faq_eyebrow, t.faq_title, t.cta_text, true))
            .child(
                div()
                    .class("faq")
                    .children(t.faq.iter().enumerate().map(|(i, (q, answer))| {
                        details()
                            .attr("data-reveal", "")
                            .style(delay(i))
                            .child(
                                summary()
                                    .child(span().text(q.to_owned()))
                                    .child(raw("", icon("down"))),
                            )
                            .child(p().text(answer.to_owned()))
                    })),
            )
            .child(
                div()
                    .class("install")
                    .attr("data-reveal", "")
                    .style("margin-top:3rem")
                    .child(raw("install__icon", logo_mark("logo")))
                    .child(
                        div()
                            .child(h2().text(t.install_title))
                            .child(p().text(t.install_text))
                            .child(
                                ul().child(
                                    li().child(raw("", icon("phone")))
                                        .child(span().text(t.install_ios)),
                                )
                                .child(
                                    li().child(raw("", icon("download")))
                                        .child(span().text(t.install_android)),
                                ),
                            ),
                    ),
            ),
    )
}

fn cta(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section().class("section").style("padding-top:0").child(
        div().class("wrap").child(
            div()
                .class("cta")
                .attr("data-reveal", "zoom")
                .child(
                    div()
                        .class("cta__crew")
                        .attr("aria-hidden", "true")
                        .children(CREATURES.iter().enumerate().map(|(i, c)| {
                            span()
                                .style(format!("--i:{i}"))
                                .html(art::creature(c, 0, ""))
                        })),
                )
                .child(h2().text(t.cta_title))
                .child(p().text(t.cta_text))
                .child(
                    a().class("btn btn--fern")
                        .href(ctx.page(PageKind::Play))
                        .style("margin:0 .5rem .75rem")
                        .child(raw("", icon("play")))
                        .child(span().text(t.play_cta)),
                )
                .child(
                    a().class("btn btn--sun")
                        .href(REPO)
                        .attr("rel", "noopener")
                        .child(raw("", icon("star")))
                        .child(span().text(t.cta_follow)),
                )
                .child(
                    div()
                        .class("cta__badges")
                        .child(
                            div()
                                .class("store")
                                .child(raw("", icon("phone")))
                                .child(span().child(strong().text("iOS")).text(t.coming)),
                        )
                        .child(
                            div()
                                .class("store")
                                .child(raw("", icon("tablet")))
                                .child(span().child(strong().text("Android")).text(t.coming)),
                        ),
                ),
        ),
    )
}

pub fn home(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .child(hero(ctx))
        .child(stats(ctx))
        .child(marquee(ctx))
        .child(game(ctx))
        .child(creatures(ctx))
        .child(gallery(ctx))
        .child(story(ctx))
        .child(access(ctx))
        .child(systems(ctx))
        .child(tech(ctx))
        .child(roadmap(ctx))
        .child(faq(ctx))
        .child(cta(ctx));
    layout(ctx, t.meta_title, t.meta_description, content)
}

// ----- Long pages ----------------------------------------------------------------------

fn long_page(ctx: &Ctx<'_>, page: &LongPage, creature: usize) -> Page {
    let content = main()
        .child(
            section().class("page-hero").child(fireflies(10, 21)).child(
                div()
                    .class("wrap")
                    // Evolved, in its new form (the same drawing as in the game).
                    .child(raw("", {
                        let c = &CREATURES[creature];
                        koru_view::species(c.key).map_or_else(
                            || art::creature(c, 1, ""),
                            |s| koru_view::creature_svg(s, 1, ""),
                        )
                    }))
                    .child(h1().class("grad").text(page.title))
                    .child(p().text(page.intro)),
            ),
        )
        .child(
            div().class("wrap").child(div().class("long").children(
                page.sections.iter().enumerate().map(|(i, (title, text))| {
                    let bubble = [
                        "bubble",
                        "bubble bubble--sky",
                        "bubble bubble--sun",
                        "bubble bubble--lilac",
                    ][i % 4];
                    let card = article()
                        .class("card")
                        .attr("data-reveal", "")
                        .style(delay(i))
                        .child(
                            span()
                                .class(bubble)
                                .attr("aria-hidden", "true")
                                .text((i + 1).to_string()),
                        )
                        .child(h2().text(title.to_owned()))
                        .child(p().html(with_link(text)));
                    // The footer of every page leads to this paragraph.
                    if *title == ctx.t().licence {
                        card.id("licence")
                    } else {
                        card
                    }
                }),
            )),
        );
    layout(
        ctx,
        &format!("{} — KORU", page.title),
        page.description,
        content,
    )
}

/// The playable prototype: the real game logic, compiled to WebAssembly.
fn play_page(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main()
        .class("play")
        .child(
            section()
                .class("page-hero page-hero--play")
                .child(fireflies(8, 31))
                .child(
                    div()
                        .class("wrap")
                        .child(
                            p().class("pill")
                                .child(span().class("pill__dot"))
                                .text(t.play_note),
                        )
                        .child(h1().class("grad").text(t.play_title))
                        .child(p().text(t.play_intro)),
                ),
        )
        .child(
            div()
                .class("wrap")
                .style("padding-bottom:4rem")
                .child(island("play", ctx.lang().code(), crate::play::play)),
        );
    layout(
        ctx,
        &format!("{} — KORU", t.play_title),
        t.play_description,
        content,
    )
}

pub fn not_found(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main().child(
        div()
            .class("wrap nf")
            .child(raw("", art::creature(&CREATURES[0], 0, "")))
            .child(h1().class("grad").text(t.nf_title))
            .child(p().text(t.nf_text))
            .child(
                a().class("btn btn--fern")
                    .href(ctx.page(PageKind::Home))
                    .child(raw("", icon("home")))
                    .child(span().text(t.nf_back)),
            ),
    );
    layout(ctx, &format!("{} — KORU", t.nf_title), t.nf_text, content).status(404)
}

/// Shown by the service worker at the address of a page never opened before: an empty link
/// is that very address, so "try again" needs no script.
fn offline(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    let content = main().child(
        div()
            .class("wrap nf")
            .child(raw("", art::creature(&CREATURES[0], 0, "")))
            .child(h1().class("grad").text(t.off_title))
            .child(p().text(t.off_text))
            .child(
                div()
                    .class("nf__langs")
                    .child(
                        a().class("btn btn--fern")
                            .href("")
                            .child(raw("", icon("offline")))
                            .child(span().text(t.off_retry)),
                    )
                    .child(
                        a().class("btn btn--ghost")
                            .href(ctx.page(PageKind::Home))
                            .child(raw("", icon("home")))
                            .child(span().text(t.off_home)),
                    ),
            ),
    );
    layout(ctx, &format!("{} — KORU", t.off_title), t.off_text, content)
}

/// The page of a route.
pub fn render(ctx: &Ctx<'_>) -> Page {
    let t = ctx.t();
    match ctx.route.page {
        PageKind::Home => home(ctx),
        PageKind::Play => play_page(ctx),
        PageKind::Accessibility => long_page(ctx, &t.accessibility, 2),
        PageKind::Privacy => long_page(ctx, &t.privacy, 1),
        PageKind::Legal => long_page(ctx, &t.legal, 5),
        PageKind::NotFound => not_found(ctx),
        PageKind::Offline => offline(ctx),
    }
}

/// HTML text, escaped.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `text`, escaped, its last word being a link when it is the address of a page.
fn with_link(text: &str) -> String {
    match text.rsplit_once(' ') {
        Some((before, url)) if url.starts_with("https://") => format!(
            r#"{} <a href="{url}" rel="noopener">{}</a>"#,
            escape(before),
            escape(url.trim_start_matches("https://"))
        ),
        _ => escape(text),
    }
}

/// The script of the pages a static host serves without knowing the visitor's language:
/// goes to `/{lang}/{target}` for the language of the address, else the browser's, else
/// French. Without JavaScript, a `<meta>` sends to French.
fn language_redirect(target: &str) -> String {
    let codes: Vec<String> = Lang::ALL.iter().map(|l| json_string(l.code())).collect();
    format!(
        concat!(
            "<script>(function(){{var b={base},L=[{codes}],c=null;",
            "var s=location.pathname.slice(b.length).split('/').filter(Boolean)[0];",
            "if(L.indexOf(s)>=0)c=s;",
            "var l=navigator.languages||[navigator.language||''];",
            "for(var i=0;i<l.length&&!c;i++){{var x=String(l[i]).slice(0,2).toLowerCase();",
            "if(L.indexOf(x)>=0)c=x}}",
            "location.replace(b+'/'+(c||'fr')+'/'+{target}+location.search+location.hash)}})()</script>",
            r#"<noscript><meta http-equiv="refresh" content="0; url={fallback}"/></noscript>"#,
        ),
        base = json_string(&base()),
        codes = codes.join(","),
        target = json_string(target),
        fallback = link(&format!("/fr/{target}")),
    )
}

/// The page a static host serves at the root (`target` empty) or for an unknown address
/// (`target` = `404/`): it goes to the visitor's language by itself and links every
/// language for the others.
pub fn language_picker(site: &Site, origin: &str, target: &str) -> Page {
    let ctx = Ctx::new(
        site,
        Route::new(Lang::Fr, PageKind::NotFound),
        origin.to_owned(),
    );
    let content = main().child(
        div()
            .class("wrap nf")
            .child(raw("", art::creature(&CREATURES[0], 0, "")))
            .child(h1().class("grad").text("KORU"))
            .child(p().text(Lang::ALL.map(|l| l.texts().choose_language).join(" · ")))
            .child(div().class("nf__langs").children(Lang::ALL.map(|l| {
                a().class("btn btn--ghost")
                    .href(link(&format!("/{}/{target}", l.code())))
                    .attr("hreflang", l.code())
                    .attr("lang", l.code())
                    .child(raw("", icon("globe")))
                    .child(span().text(l.name()))
            }))),
    );
    layout(&ctx, "KORU", Lang::Fr.texts().meta_description, content).head(language_redirect(target))
}
