//! `FormulaInput`: a text input with a palette of logic symbols that insert at the caret,
//! an optional error underline and an Enter callback.

use leptos::prelude::*;
use wasm_bindgen::JsCast;

/// The default palette of [`FormulaInput`].
pub const DEFAULT_SYMBOLS: [&str; 8] = ["¬", "∧", "∨", "→", "↔", "⊕", "(", ")"];

/// Words for a palette symbol (used as `aria-label`); unknown symbols are spoken as they are.
pub fn symbol_name(sym: &str) -> String {
    match sym {
        "¬" => "not",
        "∧" => "and",
        "∨" => "or",
        "→" => "implies",
        "↔" => "if and only if",
        "⊕" => "exclusive or",
        "(" => "open parenthesis",
        ")" => "close parenthesis",
        "∈" => "element of",
        "∉" => "not an element of",
        "∪" => "union",
        "∩" => "intersection",
        "⊆" => "subset of",
        other => other,
    }
    .to_string()
}

/// Length of `s` in UTF-16 code units (what the DOM's `selectionStart` counts).
fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// Byte index of the char boundary for a UTF-16 offset: `round_up` snaps an offset inside a
/// surrogate pair to the end of the character, otherwise to its start. Offsets past the end clamp.
fn byte_index(text: &str, utf16: usize, round_up: bool) -> usize {
    let mut units = 0usize;
    for (i, c) in text.char_indices() {
        if units >= utf16 {
            return i;
        }
        let next = units + c.len_utf16();
        if utf16 < next {
            return if round_up { i + c.len_utf8() } else { i };
        }
        units = next;
    }
    text.len()
}

/// Replaces the UTF-16 range `start..end` of `text` by `ins`. Returns the new text and the caret
/// (UTF-16 offset just after the insertion). A swapped range is put in order; offsets past the end
/// are clamped; offsets inside a surrogate pair snap to the character boundary (start down, end up; a bare caret snaps down).
pub fn insert_at(text: &str, start_utf16: usize, end_utf16: usize, ins: &str) -> (String, usize) {
    let (a, b) = if start_utf16 <= end_utf16 {
        (start_utf16, end_utf16)
    } else {
        (end_utf16, start_utf16)
    };
    let sb = byte_index(text, a, false);
    let eb = if a == b {
        sb
    } else {
        byte_index(text, b, true).max(sb)
    };
    let mut out = String::with_capacity(text.len() + ins.len());
    out.push_str(&text[..sb]);
    out.push_str(ins);
    out.push_str(&text[eb..]);
    let caret = utf16_len(&text[..sb]) + utf16_len(ins);
    (out, caret)
}

/// Splits `text` around the char range `span` (char offsets, not bytes) into
/// `(before, marked, after)`. The span is clamped to the text; an empty or reversed span gives an
/// empty `marked`.
pub fn split_span(text: &str, span: (usize, usize)) -> (String, String, String) {
    let n = text.chars().count();
    let e = span.1.min(n);
    let s = span.0.min(e);
    let mut it = text.chars();
    let before: String = it.by_ref().take(s).collect();
    let marked: String = it.by_ref().take(e - s).collect();
    let after: String = it.collect();
    (before, marked, after)
}

/// Text input for formulas with a symbol palette.
///
/// * `value`: the text (two-way).
/// * `symbols`: palette (default [`DEFAULT_SYMBOLS`]); button `n` has `data-testid="<testid>-sym-<n>"`.
/// * `error_span`: char range to underline, shown in `data-testid="<testid>-error"` below the input.
/// * `on_enter`: called with the text on Enter (not while an IME composition is active).
#[component]
pub fn FormulaInput(
    value: RwSignal<String>,
    #[prop(optional)] symbols: Vec<&'static str>,
    #[prop(optional, into)] error_span: Signal<Option<(usize, usize)>>,
    #[prop(optional, into)] on_enter: Option<Callback<String>>,
    #[prop(optional, into)] testid: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let testid = if testid.is_empty() {
        "formula-input".to_string()
    } else {
        testid
    };
    let label = if label.is_empty() {
        "Formula".to_string()
    } else {
        label
    };
    let symbols = if symbols.is_empty() {
        DEFAULT_SYMBOLS.to_vec()
    } else {
        symbols
    };
    let input_ref = NodeRef::<leptos::html::Input>::new();

    // Keep the DOM value in step with the signal when it is set from outside.
    Effect::new(move |_| {
        let v = value.get();
        if let Some(el) = input_ref.get() {
            if el.value() != v {
                el.set_value(&v);
            }
        }
    });

    let insert = move |sym: &'static str| {
        let Some(el) = input_ref.get() else { return };
        let text = el.value();
        let n = utf16_len(&text) as u32;
        let start = el.selection_start().ok().flatten().unwrap_or(n) as usize;
        let end = el.selection_end().ok().flatten().unwrap_or(n) as usize;
        let (new_text, caret) = insert_at(&text, start, end, sym);
        el.set_value(&new_text);
        let _ = el.focus();
        let _ = el.set_selection_range(caret as u32, caret as u32);
        value.set(new_text);
    };

    let buttons = symbols
        .into_iter()
        .enumerate()
        .map(|(i, sym)| {
            view! {
                <button
                    type="button"
                    class="formula-sym"
                    data-testid=format!("{testid}-sym-{i}")
                    aria-label=symbol_name(sym)
                    on:mousedown=|ev| ev.prevent_default()
                    on:click=move |_| insert(sym)
                >
                    {sym}
                </button>
            }
        })
        .collect_view();

    let error_testid = format!("{testid}-error");
    let underline = move || {
        let (a, b) = error_span.get()?;
        let text = value.get();
        let (before, marked, after) = split_span(&text, (a, b));
        if marked.is_empty() {
            return None;
        }
        Some(view! {
            <div class="formula-underline" data-testid=error_testid.clone() aria-hidden="true">
                {before}<span class="formula-underline-mark">{marked}</span>{after}
            </div>
        })
    };

    view! {
        <div class="formula-input">
            <input
                type="text"
                class="formula-text"
                data-testid=testid.clone()
                aria-label=label
                autocomplete="off"
                spellcheck="false"
                node_ref=input_ref
                on:input=move |ev| value.set(event_target_value(&ev))
                on:keydown=move |ev| {
                    if ev.key() == "Enter" && !ev.is_composing() && ev.key_code() != 229 {
                        if let Some(cb) = on_enter {
                            let text = ev
                                .target()
                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                .map(|i| i.value())
                                .unwrap_or_else(|| value.get_untracked());
                            cb.run(text);
                        }
                    }
                }
            />
            <div class="formula-palette" role="group" aria-label="Symbols">{buttons}</div>
            {underline}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_into_empty_and_at_end() {
        assert_eq!(insert_at("", 0, 0, "∧"), ("∧".to_string(), 1));
        assert_eq!(insert_at("pq", 2, 2, "∧"), ("pq∧".to_string(), 3));
        assert_eq!(insert_at("pq", 1, 1, "∧"), ("p∧q".to_string(), 2));
    }

    #[test]
    fn selection_replaced_and_swapped() {
        assert_eq!(insert_at("p and q", 2, 5, "∧"), ("p ∧ q".to_string(), 3));
        assert_eq!(insert_at("p and q", 5, 2, "∧"), ("p ∧ q".to_string(), 3));
    }

    #[test]
    fn out_of_range_is_clamped() {
        assert_eq!(insert_at("ab", 10, 20, "(").0, "ab(");
        assert_eq!(insert_at("ab", 1, 99, "(").0, "a(");
        assert_eq!(insert_at("", 5, 9, "x"), ("x".to_string(), 1));
    }

    #[test]
    fn surrogate_pairs_count_two_units() {
        // "😀" is 2 UTF-16 units
        assert_eq!(insert_at("😀q", 2, 2, "∧"), ("😀∧q".to_string(), 3));
        assert_eq!(insert_at("😀q", 0, 0, "∧"), ("∧😀q".to_string(), 1));
        // an offset inside the pair snaps to a boundary and never panics
        for k in 0..6 {
            let (t, _) = insert_at("a😀b", k, k, "x");
            assert!(t.contains('x') && t.contains('😀'));
        }
        assert_eq!(insert_at("😀", 1, 1, "x").0, "x😀");
        assert_eq!(insert_at("a😀b", 1, 2, "x").0, "axb");
    }

    #[test]
    fn combining_and_minus_do_not_panic() {
        let s = "e\u{301}\u{2212}x";
        for a in 0..8 {
            for b in 0..8 {
                let _ = insert_at(s, a, b, "¬");
            }
        }
    }

    #[test]
    fn long_text_is_fast_enough() {
        let s = "p∧".repeat(5000);
        let (t, caret) = insert_at(&s, 5000, 5000, "¬");
        assert_eq!(caret, 5001);
        assert_eq!(t.chars().count(), 10001);
    }

    #[test]
    fn brute_force_matches_char_model() {
        // Model: for text without surrogate pairs, UTF-16 offsets are char offsets.
        let text = "p∧(q∨r)";
        let chars: Vec<char> = text.chars().collect();
        for a in 0..=9usize {
            for b in 0..=9usize {
                let (lo, hi) = (a.min(b).min(chars.len()), a.max(b).min(chars.len()));
                let mut expect: String = chars[..lo].iter().collect();
                expect.push('¬');
                expect.extend(chars[hi..].iter());
                assert_eq!(insert_at(text, a, b, "¬"), (expect, lo + 1), "{a} {b}");
            }
        }
    }

    #[test]
    fn span_clamping() {
        let s = |t: &str, sp| split_span(t, sp);
        assert_eq!(s("abcd", (1, 3)), ("a".into(), "bc".into(), "d".into()));
        assert_eq!(s("abcd", (2, 99)), ("ab".into(), "cd".into(), "".into()));
        assert_eq!(s("abcd", (9, 12)), ("abcd".into(), "".into(), "".into()));
        assert_eq!(s("abcd", (3, 1)), ("a".into(), "".into(), "bcd".into()));
        assert_eq!(s("", (0, 5)), ("".into(), "".into(), "".into()));
        assert_eq!(s("😀∧q", (1, 2)), ("😀".into(), "∧".into(), "q".into()));
    }

    #[test]
    fn symbol_names() {
        assert_eq!(symbol_name("∧"), "and");
        assert_eq!(symbol_name("?"), "?");
        for s in DEFAULT_SYMBOLS {
            assert!(!symbol_name(s).is_empty());
        }
    }
}
