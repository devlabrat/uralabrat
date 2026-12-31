//! Homepage entry and background audio, called from the browser through WebAssembly.

use wasm_bindgen::prelude::*;
use web_sys::js_sys::{Array, Promise, futures::spawn_local};
use web_sys::{
    AddEventListenerOptions, AudioContext, HtmlButtonElement, HtmlElement, HtmlMediaElement,
};

const BACKGROUND_GAIN: f32 = 0.117;

#[wasm_bindgen(start)]
fn mount() -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or_else(|| JsValue::from_str("Missing document"))?;
    let root = document
        .document_element()
        .ok_or_else(|| JsValue::from_str("Missing document element"))?;
    let button = document
        .get_element_by_id("enter-site")
        .ok_or_else(|| JsValue::from_str("Missing entry button"))?
        .dyn_into::<HtmlButtonElement>()?;
    let pattern = document
        .get_element_by_id("test-pattern")
        .ok_or_else(|| JsValue::from_str("Missing test pattern"))?
        .dyn_into::<HtmlElement>()?;
    let audio = document
        .get_element_by_id("background-audio")
        .ok_or_else(|| JsValue::from_str("Missing background audio"))?
        .dyn_into::<HtmlMediaElement>()?;

    let enter = button.clone();
    let reveal = pattern.clone();
    let on_enter = Closure::once_into_js(move || {
        // Start both browser audio operations while the click still grants user activation.
        match start_background_audio(&audio) {
            Ok(playback) => spawn_local(async move {
                if let Err(error) = playback.await {
                    warn_audio(&error);
                }
            }),
            Err(error) => warn_audio(&error),
        }

        enter.set_inert(true);
        let _ = root.class_list().remove_1("entering");
        reveal.set_inert(false);
        let _ = reveal.focus();
    });
    let options = AddEventListenerOptions::new();
    options.set_once(true);
    button.add_event_listener_with_callback_and_add_event_listener_options(
        "click",
        on_enter.unchecked_ref(),
        &options,
    )?;
    pattern.set_inert(true);
    button.set_disabled(false);
    Ok(())
}

fn start_background_audio(audio: &HtmlMediaElement) -> Result<Promise, JsValue> {
    let context = AudioContext::new()?;
    let source = context.create_media_element_source(audio)?;
    let gain = context.create_gain()?;
    gain.gain().set_value(BACKGROUND_GAIN);
    source.connect_with_audio_node(&gain)?;
    gain.connect_with_audio_node(&context.destination())?;

    let resume = context.resume()?;
    let play = audio.play()?;
    Ok(Promise::all(&Array::of2(&resume, &play)))
}

fn warn_audio(error: &JsValue) {
    web_sys::console::warn_2(
        &JsValue::from_str("Could not start background audio"),
        error,
    );
}
