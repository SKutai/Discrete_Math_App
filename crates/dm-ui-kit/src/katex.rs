//! Binding to the vendored KaTeX global (`katex.min.js` is loaded by a classic
//! script tag in index.html before the wasm module starts).

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// `katex.renderToString(tex, options)`. `catch` turns a JS exception
    /// (including "katex is not defined") into an `Err` instead of a trap.
    #[wasm_bindgen(js_namespace = katex, js_name = renderToString, catch)]
    fn katex_render_to_string(tex: &str, options: &JsValue) -> Result<String, JsValue>;
}

/// Renders TeX to HTML. With `throwOnError: false` a TeX error is shown inline
/// as a `.katex-error` element; `Err` only means KaTeX itself is missing.
pub fn render(tex: &str, display: bool) -> Result<String, String> {
    let options = js_sys::Object::new();
    let set = |key: &str, value: JsValue| {
        let _ = js_sys::Reflect::set(&options, &JsValue::from_str(key), &value);
    };
    set("displayMode", JsValue::from_bool(display));
    set("throwOnError", JsValue::FALSE);
    katex_render_to_string(tex, &options).map_err(|err| format!("{err:?}"))
}
