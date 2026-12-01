//! What CSS cannot do alone: reveals on scroll, the reading progress bar, the header
//! that settles, gentle parallax, counters, 3D tilt under a mouse and the menu sheet that
//! closes on a link. Everything stops with "reduce motion" or the Animations switch.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

use super::{all, document, matches, on, request_frame, still, window};

pub fn init() {
    let root: HtmlElement = document().document_element().unwrap().unchecked_into();
    if still() {
        reveal_all();
    } else {
        reveals();
    }
    // Only now may the stylesheet hide what is not revealed yet.
    let _ = root.class_list().add_1("js");
    scroll_state(&root);
    menu();
    if matches("(hover: hover) and (pointer: fine)") {
        tilt();
    }
}

/// Shows everything at once (no motion).
pub fn reveal_all() {
    for el in all("[data-reveal]") {
        let _ = el.class_list().add_1("in");
    }
    for el in all("[data-count]") {
        if let Some(v) = el.get_attribute("data-count") {
            el.set_text_content(Some(&v));
        }
    }
}

fn viewport_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(800.0)
}

fn reveals() {
    let height = viewport_height();
    // What is already on screen shows at once, without blinking.
    for el in all("[data-reveal]") {
        let rect = el.get_bounding_client_rect();
        if rect.top() < height * 0.95 && rect.bottom() > 0.0 {
            let _ = el.class_list().add_1("in");
            count(&el);
        }
    }
    let callback = Closure::<dyn Fn(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, io: IntersectionObserver| {
            for entry in entries.iter() {
                let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() else {
                    continue;
                };
                if entry.is_intersecting() {
                    let target = entry.target();
                    let _ = target.class_list().add_1("in");
                    if let Ok(el) = target.clone().dyn_into::<HtmlElement>() {
                        count(&el);
                    }
                    io.unobserve(&target);
                }
            }
        },
    );
    let options = IntersectionObserverInit::new();
    options.set_root_margin("0px 0px -8% 0px");
    options.set_threshold(&JsValue::from_f64(0.12));
    if let Ok(io) =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
    {
        for el in all("[data-reveal]:not(.in)") {
            io.observe(&el);
        }
    }
    callback.forget();
}

/// Counts up to the value of the `[data-count]` elements inside `el`.
fn count(el: &HtmlElement) {
    let mut targets = Vec::new();
    if el.has_attribute("data-count") {
        targets.push(el.clone());
    }
    if let Ok(list) = el.query_selector_all("[data-count]") {
        for i in 0..list.length() {
            if let Some(node) = list.item(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
                targets.push(node);
            }
        }
    }
    for target in targets {
        let Some(goal) = target
            .get_attribute("data-count")
            .and_then(|v| v.parse::<f64>().ok())
        else {
            continue;
        };
        if goal <= 0.0 {
            continue;
        }
        let start = Rc::new(Cell::new(None::<f64>));
        request_frame(move |now| {
            let begin = start.get().unwrap_or(now);
            start.set(Some(begin));
            let p = ((now - begin) / 1400.0).min(1.0);
            let eased = 1.0 - (1.0 - p).powi(3);
            target.set_text_content(Some(&format!("{}", (goal * eased).round())));
            p < 1.0
        });
    }
}

/// The reading progress, the settled header and the parallax layers, once per frame.
fn scroll_state(root: &HtmlElement) {
    let layers = all("[data-parallax]");
    let root = root.clone();
    let ticking = Rc::new(Cell::new(false));
    let update = move || {
        let win = window();
        let y = win.scroll_y().unwrap_or(0.0);
        let doc = document().document_element().unwrap();
        let max = (f64::from(doc.scroll_height()) - viewport_height()).max(1.0);
        let _ = root
            .style()
            .set_property("--scroll", &format!("{:.4}", (y / max).clamp(0.0, 1.0)));
        let _ = root.class_list().toggle_with_force("scrolled", y > 24.0);
        if !still() {
            for layer in &layers {
                let speed = layer
                    .get_attribute("data-parallax")
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(0.0);
                let _ = layer.style().set_property(
                    "transform",
                    &format!("translate3d(0,{:.1}px,0)", y * speed * 0.6),
                );
            }
        }
    };
    update();
    let update = Rc::new(update);
    on::<web_sys::Event>(&window(), "scroll", true, move |_| {
        if ticking.replace(true) {
            return;
        }
        let update = update.clone();
        let ticking = ticking.clone();
        request_frame(move |_| {
            update();
            ticking.set(false);
            false
        });
    });
}

/// The menu sheet closes when one of its links is followed.
fn menu() {
    for link in all("[data-close-menu]") {
        on::<web_sys::Event>(&link, "click", true, |_| {
            if let Some(sheet) = document().get_element_by_id("menu") {
                let hide = js_sys::Reflect::get(&sheet, &JsValue::from_str("hidePopover"))
                    .ok()
                    .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
                if let Some(hide) = hide {
                    let _ = hide.call0(&sheet);
                }
            }
        });
    }
}

/// Cards lean toward the mouse.
fn tilt() {
    for card in all(".card, .creature, .layer") {
        let el = card.clone();
        on::<web_sys::PointerEvent>(&card, "pointermove", true, move |e| {
            if still() {
                return;
            }
            let rect = el.get_bounding_client_rect();
            let x = (f64::from(e.client_x()) - rect.left()) / rect.width() - 0.5;
            let y = (f64::from(e.client_y()) - rect.top()) / rect.height() - 0.5;
            let _ = el.style().set_property(
                "transform",
                &format!(
                    "perspective(700px) rotateX({:.2}deg) rotateY({:.2}deg) translateY(-6px)",
                    -y * 8.0,
                    x * 8.0
                ),
            );
        });
        let el = card.clone();
        on::<web_sys::PointerEvent>(&card, "pointerleave", true, move |_| {
            let _ = el.style().remove_property("transform");
        });
    }
}
