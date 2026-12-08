//! Rich text: prose with inline `$...$` and display `$$...$$` TeX.
//!
//! * `\$` is a literal dollar sign in prose.
//! * An unterminated `$` or `$$` is kept as literal prose; parsing never panics.
//!
//! Inside inline math a `\$` does not close the formula.

/// One piece of a rich-text string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// Plain prose (no HTML: the UI inserts it as a text node).
    Text(String),
    /// Inline TeX, without the delimiters.
    InlineMath(String),
    /// Display TeX, without the delimiters.
    DisplayMath(String),
}

/// Splits `src` into prose and math segments. Never panics.
pub fn parse(src: &str) -> Vec<Segment> {
    tokenize(src).0
}

/// Number of unterminated `$` / `$$` delimiters in `src` (0 for well-formed text).
pub fn unterminated(src: &str) -> usize {
    tokenize(src).1
}

/// Every TeX fragment of `src` as `(tex, display)`.
pub fn math_fragments(src: &str) -> Vec<(String, bool)> {
    parse(src)
        .into_iter()
        .filter_map(|s| match s {
            Segment::Text(_) => None,
            Segment::InlineMath(t) => Some((t, false)),
            Segment::DisplayMath(t) => Some((t, true)),
        })
        .collect()
}

/// Escapes user-typed text so [`parse`] reads it back as plain prose: every `$` becomes `\$`.
/// Use it on any typed text echoed into `Grade.feedback` or other rich text. (A lone backslash is
/// plain prose already; `\$` typed by the user becomes `\\$`, which reads back as `\$`.)
pub fn escape(text: &str) -> String {
    text.replace('$', "\\$")
}

/// Removes math delimiters and keeps the TeX source: a plain-text rendering
/// for places that cannot typeset (window titles, logs).
pub fn plain(src: &str) -> String {
    parse(src)
        .into_iter()
        .map(|s| match s {
            Segment::Text(t) | Segment::InlineMath(t) | Segment::DisplayMath(t) => t,
        })
        .collect()
}

fn tokenize(src: &str) -> (Vec<Segment>, usize) {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut rest = src;
    let mut unterminated = 0;

    while let Some(ch) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("\\$") {
            text.push('$');
            rest = after;
        } else if let Some(after) = rest.strip_prefix("$$") {
            match after.find("$$") {
                Some(end) => {
                    flush(&mut out, &mut text);
                    out.push(Segment::DisplayMath(after[..end].trim().to_string()));
                    rest = &after[end + 2..];
                }
                None => {
                    unterminated += 1;
                    text.push_str("$$");
                    rest = after;
                }
            }
        } else if let Some(after) = rest.strip_prefix('$') {
            match find_inline_end(after) {
                Some(end) => {
                    flush(&mut out, &mut text);
                    out.push(Segment::InlineMath(after[..end].trim().to_string()));
                    rest = &after[end + 1..];
                }
                None => {
                    unterminated += 1;
                    text.push('$');
                    rest = after;
                }
            }
        } else {
            text.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    flush(&mut out, &mut text);
    (out, unterminated)
}

/// Byte index of the `$` closing an inline formula; `\x` escapes are skipped.
fn find_inline_end(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'$' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

fn flush(out: &mut Vec<Segment>, text: &mut String) {
    if !text.is_empty() {
        out.push(Segment::Text(std::mem::take(text)));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn escape_round_trips_as_plain_text() {
        for t in [
            "$x$", "$\\foo$", "$$a$$", "\\$x$", "a\\", "50$", "", "$", "é$ü",
        ] {
            assert_eq!(
                parse(&escape(t))
                    .iter()
                    .map(|s| match s {
                        Segment::Text(x) => x.clone(),
                        _ => "MATH".into(),
                    })
                    .collect::<String>(),
                t,
                "{t}"
            );
        }
    }

    use super::*;
    use Segment::*;

    fn t(s: &str) -> Segment {
        Text(s.into())
    }

    #[test]
    fn empty_and_plain() {
        assert_eq!(parse(""), vec![]);
        assert_eq!(parse("hello"), vec![t("hello")]);
    }

    #[test]
    fn inline_and_display() {
        assert_eq!(
            parse("Let $n > 0$ be. $$m = nq + r$$ done"),
            vec![
                t("Let "),
                InlineMath("n > 0".into()),
                t(" be. "),
                DisplayMath("m = nq + r".into()),
                t(" done"),
            ]
        );
    }

    #[test]
    fn escaped_dollar_is_literal() {
        assert_eq!(parse(r"costs \$5"), vec![t("costs $5")]);
        assert_eq!(parse(r"$a \$ b$"), vec![InlineMath(r"a \$ b".into())]);
    }

    #[test]
    fn unbalanced_never_panics() {
        assert_eq!(parse("a $b"), vec![t("a $b")]);
        assert_eq!(unterminated("a $b"), 1);
        assert_eq!(parse("$$x"), vec![t("$$x")]);
        assert_eq!(parse("$"), vec![t("$")]);
        assert_eq!(parse("\\"), vec![t("\\")]);
        assert_eq!(parse("$\\"), vec![t("$\\")]);
        assert_eq!(parse("$é\\é$"), vec![InlineMath("é\\é".into())]);
        assert_eq!(unterminated("$a$ and $$b$$"), 0);
    }

    #[test]
    fn fragments_and_plain() {
        assert_eq!(
            math_fragments("$a$ x $$b$$"),
            vec![("a".to_string(), false), ("b".to_string(), true)]
        );
        assert_eq!(plain("If $n>0$ then"), "If n>0 then");
    }
}
