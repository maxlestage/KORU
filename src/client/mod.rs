//! The browser bundle (WebAssembly): hydrates the islands and starts the page motion.
//! Without it, the site stays complete and readable, only calmer.

pub mod gl;
mod motion;
pub mod world3d;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

const CALM_KEY: &str = "koru-calm";

#[wasm_bindgen(start)]
pub fn start() {
    if let Some(base) = document()
        .query_selector("[data-base]")
        .ok()
        .flatten()
        .and_then(|el| el.get_attribute("data-base"))
    {
        crate::routes::set_base(&base);
    }
    apply_calm(calm_stored());
    paquets::hydrate(&crate::islands::ISLANDS);
    motion::init();
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("document")
}

fn root() -> web_sys::Element {
    document().document_element().expect("html")
}

/// Whether the visitor paused the animations (remembered by the browser).
pub fn calm_stored() -> bool {
    window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(CALM_KEY).ok().flatten())
        .is_some_and(|v| v == "1")
}

/// A value kept by the browser (`None` when storage is unavailable).
pub fn stored(key: &str) -> Option<String> {
    window()
        .local_storage()
        .ok()
        .flatten()?
        .get_item(key)
        .ok()
        .flatten()
}

/// Calls `f` every `ms` milliseconds, for the page's lifetime.
pub fn every(ms: i32, f: impl FnMut() + 'static) {
    let closure = Closure::<dyn FnMut()>::new(f);
    let _ = window().set_interval_with_callback_and_timeout_and_arguments_0(
        closure.as_ref().unchecked_ref(),
        ms,
    );
    closure.forget();
}

/// Milliseconds since 1970, from the browser's clock.
pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

/// Vibrates the phone for `ms` milliseconds, where the browser can.
pub fn vibrate(ms: u32) {
    let _ = window().navigator().vibrate_with_duration(ms);
}

thread_local! {
    /// Whether the voice is saying a button's name (scanning), not what happened.
    static ANNOUNCING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Reads `text` aloud with the browser's voice for `lang` (a BCP 47 tag), at `rate` (1:
/// the voice's pace). What was still being read stops: the newest sentence matters most.
pub fn speak(text: &str, lang: &str, rate: f32) {
    say(text, lang, rate);
    ANNOUNCING.with(|a| a.set(false));
}

/// Says the name of the button lit while scanning, unless the voice is still telling what
/// happened (that matters more). False when it stayed quiet, to try again later.
pub fn announce(text: &str, lang: &str, rate: f32) -> bool {
    let busy = window()
        .speech_synthesis()
        .is_ok_and(|v| v.speaking() && !ANNOUNCING.with(|a| a.get()));
    if busy {
        return false;
    }
    say(text, lang, rate);
    ANNOUNCING.with(|a| a.set(true));
    true
}

fn say(text: &str, lang: &str, rate: f32) {
    let Ok(voice) = window().speech_synthesis() else {
        return;
    };
    let Ok(utterance) = web_sys::SpeechSynthesisUtterance::new_with_text(text) else {
        return;
    };
    utterance.set_lang(lang);
    utterance.set_rate(rate);
    voice.cancel();
    voice.speak(&utterance);
}

/// Keeps a value in the browser, or forgets it with `None`.
pub fn store(key: &str, value: Option<&str>) {
    if let Some(storage) = window().local_storage().ok().flatten() {
        let _ = match value {
            Some(v) => storage.set_item(key, v),
            None => storage.remove_item(key),
        };
    }
}

/// Asks the browser to keep what the site stores (the saved game) even when space runs
/// low, where it can.
pub fn persist() {
    if let Ok(storage) = js_sys::Reflect::get(&window().navigator(), &"storage".into())
        && let Ok(persist) = js_sys::Reflect::get(&storage, &"persist".into())
        && let Some(persist) = persist.dyn_ref::<js_sys::Function>()
    {
        let _ = persist.call0(&storage);
    }
}

/// Pauses or plays every animation, and remembers it.
pub fn set_calm(calm: bool) {
    if let Some(storage) = window().local_storage().ok().flatten() {
        let _ = if calm {
            storage.set_item(CALM_KEY, "1")
        } else {
            storage.remove_item(CALM_KEY)
        };
    }
    apply_calm(calm);
}

fn apply_calm(calm: bool) {
    let _ = root().class_list().toggle_with_force("calm", calm);
    if calm {
        motion::reveal_all();
    }
}

/// No motion: the system setting or the Animations switch.
pub fn still() -> bool {
    root().class_list().contains("calm") || matches("(prefers-reduced-motion: reduce)")
}

pub fn matches(query: &str) -> bool {
    window()
        .match_media(query)
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

/// Adds an event listener for the page's lifetime.
pub fn on<E: JsCast + 'static>(
    target: &web_sys::EventTarget,
    event: &str,
    passive: bool,
    f: impl FnMut(E) + 'static,
) {
    let mut f = f;
    let closure =
        Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        event,
        closure.as_ref().unchecked_ref(),
        &options,
    );
    closure.forget();
}

type FrameCallback = Closure<dyn FnMut(f64)>;

/// Calls `f(timestamp)` on every animation frame while it returns `true`.
pub fn request_frame(f: impl FnMut(f64) -> bool + 'static) {
    let f = Rc::new(RefCell::new(f));
    let slot: Rc<RefCell<Option<FrameCallback>>> = Rc::new(RefCell::new(None));
    let again = slot.clone();
    *slot.borrow_mut() = Some(Closure::new(move |now: f64| {
        if (f.borrow_mut())(now) {
            if let Some(cb) = again.borrow().as_ref() {
                let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
            }
        } else {
            again.borrow_mut().take();
        }
    }));
    if let Some(cb) = slot.borrow().as_ref() {
        let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
    }
}

/// Gives the focus to the first element matching `selector`, at the next frame (once
/// what was just opened is shown).
pub fn focus_soon(selector: &'static str) {
    request_frame(move |_| {
        if let Some(el) = all(selector).into_iter().next() {
            let _ = el.focus();
        }
        false
    });
}

/// Every element matching `selector`.
pub fn all(selector: &str) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = document().query_selector_all(selector) else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into().ok())
        .collect()
}
