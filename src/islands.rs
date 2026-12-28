//! The interactive parts of the site, written once in Rust: rendered by the server like
//! any view, then hydrated in the browser from the same code compiled to WebAssembly.

use paquets::prelude::*;

use crate::art::{creature_now, icon};
use crate::i18n::Lang;

/// Every island, by the name given to [`island`].
pub const ISLANDS: [(&str, paquets::active::IslandFn); 3] = [
    ("calm", calm),
    ("companion", companion),
    ("play", crate::play::play),
];

fn lang(props: &str) -> Lang {
    Lang::parse(props).unwrap_or(Lang::Fr)
}

/// The bond needed to reach the next stage.
pub fn needed(stage: usize) -> u32 {
    4 * (stage as u32 + 1)
}

// ----- Calm mode -----------------------------------------------------------------------

/// A switch that pauses every animation of the site, remembered by the browser.
pub fn calm(props: &str) -> Node {
    let t = lang(props).texts();
    let paused = use_state(false);
    button()
        .class("calm-btn")
        .attr("type", "button")
        .attr_dyn("aria-pressed", move || paused.get().to_string())
        .attr_dyn("aria-label", move || {
            if paused.get() { t.calm_off } else { t.calm_on }.to_owned()
        })
        .attr_dyn("title", move || {
            if paused.get() { t.calm_off } else { t.calm_on }.to_owned()
        })
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            paused.set(crate::client::calm_stored());
        })
        .on_click(move |_e| {
            let now = !paused.get();
            paused.set(now);
            #[cfg(target_arch = "wasm32")]
            crate::client::set_calm(now);
        })
        .child(
            span()
                .class("calm-btn__icon calm-btn__icon--pause")
                .html(icon("pause")),
        )
        .child(
            span()
                .class("calm-btn__icon calm-btn__icon--play")
                .html(icon("play")),
        )
        .child(span().class("calm-btn__label").text(t.calm))
        .into()
}

// ----- Companion -----------------------------------------------------------------------

/// Koruval, the companion of the home page: petting it builds the bond, a strong enough
/// bond lets it evolve. Everything is one tap with one thumb.
pub fn companion(props: &str) -> Node {
    let t = lang(props).texts();
    let koruval = koru_core::SpeciesId::KORUVAL;
    let bond = use_state(0u32);
    let stage = use_state(0usize);
    let hearts = use_state(0u32);
    let evolving = use_state(0u32);

    let mood = move || {
        let b = bond.get() + stage.get() as u32 * 4;
        t.companion_moods[((b / 3) as usize).min(3)].to_owned()
    };

    div()
        .class("companion")
        .child(
            div()
                .class("companion__stage")
                .attr("aria-hidden", "true")
                .child(div().class("companion__halo"))
                .child(
                    // A new key on every evolution replays the animation.
                    div()
                        .class("companion__creature")
                        .attr_dyn("data-evolve", move || evolving.get().to_string())
                        .html_dyn(move || creature_now(koruval, stage.get(), "cr--big")),
                )
                .child(div().class("companion__hearts").children_dyn(move || {
                    let n = hearts.get();
                    if n == 0 {
                        return Vec::new();
                    }
                    (0..5)
                        .map(|i| {
                            span()
                                .class("heart")
                                .attr("data-n", n.to_string())
                                .style(format!("--i:{i}"))
                                .html(icon("heart"))
                                .into()
                        })
                        .collect()
                })),
        )
        .child(
            div()
                .class("companion__info")
                .child(
                    p().class("companion__name")
                        .child(strong().text_dyn(move || {
                            koru_core::text::species(koruval, stage.get() as u8).to_owned()
                        }))
                        .child(
                            span()
                                .class("companion__mood")
                                .attr("aria-live", "polite")
                                .text_dyn(mood),
                        ),
                )
                .child(
                    div()
                        .class("meter")
                        .child(span().class("meter__label").text_dyn(move || {
                            format!(
                                "{} {} · {} {}/3",
                                t.bond,
                                bond.get(),
                                t.stage,
                                stage.get() + 1
                            )
                        }))
                        .child(div().class("meter__track").child(
                            div().class("meter__fill").style_dyn("width", move || {
                                let pct = (bond.get() as f64 / needed(stage.get()) as f64 * 100.0)
                                    .min(100.0);
                                format!("{pct:.0}%")
                            }),
                        )),
                )
                .child(
                    div()
                        .class("companion__actions")
                        .child(
                            button()
                                .class("btn btn--fern")
                                .attr("type", "button")
                                .on_click(move |_e| {
                                    bond.update(|b| *b = (*b + 1).min(needed(stage.get())));
                                    hearts.update(|h| *h += 1);
                                })
                                .child(span().html(icon("heart")))
                                .child(span().text(t.pet)),
                        )
                        .child(
                            button()
                                .class("btn btn--sun")
                                .attr("type", "button")
                                .bool_attr("disabled", move || bond.get() < needed(stage.get()))
                                .on_click(move |_e| {
                                    if bond.get() >= needed(stage.get()) {
                                        stage.update(|s| *s = (*s + 1) % 3);
                                        bond.set(0);
                                        evolving.update(|e| *e += 1);
                                    }
                                })
                                .child(span().html(icon("sparkles")))
                                .child(span().text(t.evolve)),
                        ),
                ),
        )
        .into()
}
