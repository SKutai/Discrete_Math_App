//! A text field for formulas with a symbol palette and an error line that
//! marks the offending characters.
//!
//! Test ids (with prefix `p`): `p-input`, `p-palette-<name>`, `p-error`.

use std::ops::Range;

use leptos::html;
use leptos::prelude::*;

/// One palette button.
#[derive(Clone, Debug)]
pub struct SymbolKey {
    /// Text inserted at the caret.
    pub insert: &'static str,
    /// Text on the button.
    pub label: &'static str,
    /// Used in the test id and the accessible name.
    pub name: &'static str,
}

/// What to show under the field when the input cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaError {
    /// Character range (not bytes) to mark.
    pub span: Range<usize>,
    pub message: String,
}

/// Splits `text` into the part before the span, the span and the rest, by characters.
/// Out-of-range spans are clamped, so this never panics.
pub fn split_by_span(text: &str, span: &Range<usize>) -> (String, String, String) {
    let chars: Vec<char> = text.chars().collect();
    let start = span.start.min(chars.len());
    let end = span.end.clamp(start, chars.len());
    (
        chars[..start].iter().collect(),
        chars[start..end].iter().collect(),
        chars[end..].iter().collect(),
    )
}

/// The text after inserting `ins` over the character range `a..b`, and the caret
/// position (in characters) after the insertion. Indices are clamped.
pub fn insert_at(text: &str, a: usize, b: usize, ins: &str) -> (String, usize) {
    let chars: Vec<char> = text.chars().collect();
    let a = a.min(chars.len());
    let b = b.clamp(a, chars.len());
    let mut out: String = chars[..a].iter().collect();
    out.push_str(ins);
    out.extend(chars[b..].iter());
    (out, a + ins.chars().count())
}

/// Converts a UTF-16 offset (what the browser reports) into a character index.
fn utf16_to_char_index(text: &str, offset: u32) -> usize {
    let mut acc = 0u32;
    for (i, c) in text.chars().enumerate() {
        if acc >= offset {
            return i;
        }
        acc += c.len_utf16() as u32;
    }
    text.chars().count()
}

fn char_index_to_utf16(text: &str, idx: usize) -> u32 {
    text.chars().take(idx).map(|c| c.len_utf16() as u32).sum()
}

#[component]
pub fn FormulaInput(
    /// Test id prefix.
    prefix: &'static str,
    /// Visible label.
    label: &'static str,
    /// The current text; the field starts with its value at creation.
    text: RwSignal<String>,
    symbols: Vec<SymbolKey>,
    #[prop(into)] error: Signal<Option<FormulaError>>,
    /// Called when Enter is pressed in the field.
    on_enter: Callback<()>,
) -> impl IntoView {
    let input_ref = NodeRef::<html::Input>::new();
    let initial = text.get_untracked();

    let insert = move |s: &'static str| {
        let Some(el) = input_ref.get() else { return };
        let value = el.value();
        let n16 = char_index_to_utf16(&value, value.chars().count());
        let a = el.selection_start().ok().flatten().unwrap_or(n16);
        let b = el.selection_end().ok().flatten().unwrap_or(a);
        let (new_text, caret) = insert_at(
            &value,
            utf16_to_char_index(&value, a),
            utf16_to_char_index(&value, b),
            s,
        );
        el.set_value(&new_text);
        let caret16 = char_index_to_utf16(&new_text, caret);
        let _ = el.set_selection_range(caret16, caret16);
        let _ = el.focus();
        text.set(new_text);
    };

    let palette = symbols
        .into_iter()
        .map(|k| {
            let ins = k.insert;
            view! {
                <button
                    type="button"
                    style=format!("{}min-width:2.2rem;font-size:1.05rem;", super::BTN_STYLE)
                    data-testid=format!("{prefix}-palette-{}", k.name)
                    aria-label=format!("insert {}", k.name)
                    on:click=move |_| insert(ins)
                >
                    {k.label}
                </button>
            }
        })
        .collect_view();

    let error_view = move || {
        error.get().map(|e| {
            let (before, mid, after) = split_by_span(&text.get(), &e.span);
            let mid = if mid.is_empty() { "␣".to_string() } else { mid };
            view! {
                <div class="lab-error" role="alert" data-testid=format!("{prefix}-error")>
                    <p style="margin:0 0 6px">{e.message.clone()}</p>
                    <p
                        aria-hidden="true"
                        style="margin:0;font-family:ui-monospace,monospace;white-space:pre-wrap;word-break:break-all;overflow-wrap:anywhere"
                    >
                        {before}
                        <mark
                            data-testid=format!("{prefix}-error-mark")
                            style="background:#f3c9b5;text-decoration:underline wavy;padding:0 1px"
                        >
                            {mid}
                        </mark>
                        {after}
                    </p>
                </div>
            }
        })
    };

    view! {
        <div class="formula-input">
            <label class="field">
                <span>{label}</span>
                <input
                    type="text"
                    node_ref=input_ref
                    autocomplete="off"
                    spellcheck="false"
                    style="width:min(30rem,100%);font-family:ui-monospace,monospace"
                    data-testid=format!("{prefix}-input")
                    value=initial
                    aria-invalid=move || error.get().is_some().to_string()
                    on:input=move |ev| text.set(event_target_value(&ev))
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            on_enter.run(());
                        }
                    }
                />
            </label>
            <div role="group" aria-label="Symbols" style="display:flex;gap:6px;flex-wrap:wrap;margin:6px 0">
                {palette}
            </div>
            {error_view}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_is_total() {
        assert_eq!(
            split_by_span("P ∧ Q", &(2..3)),
            ("P ".into(), "∧".into(), " Q".into())
        );
        assert_eq!(
            split_by_span("PQ", &(5..9)),
            ("PQ".into(), "".into(), "".into())
        );
        assert_eq!(
            split_by_span("", &(0..0)),
            ("".into(), "".into(), "".into())
        );
        #[allow(clippy::reversed_empty_ranges)]
        let r = 3..1;
        assert_eq!(split_by_span("abcd", &r).1, "");
    }

    #[test]
    fn insert_replaces_selection() {
        assert_eq!(insert_at("P  Q", 2, 2, "∧"), ("P ∧ Q".to_string(), 3));
        assert_eq!(insert_at("PQ", 0, 2, "∼"), ("∼".to_string(), 1));
        assert_eq!(insert_at("ab", 9, 1, "x"), ("abx".to_string(), 3));
    }

    #[test]
    fn utf16_offsets() {
        assert_eq!(utf16_to_char_index("∼P", 1), 1);
        assert_eq!(utf16_to_char_index("a😀b", 3), 2);
        assert_eq!(utf16_to_char_index("ab", 99), 2);
        assert_eq!(char_index_to_utf16("a😀b", 2), 3);
    }
}
