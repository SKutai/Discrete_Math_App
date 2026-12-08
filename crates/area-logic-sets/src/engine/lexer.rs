//! Tokeniser. Works on characters; every token carries its character span.

use super::error::{ErrorKind, ParseError};
use super::expr::{BinOp, Mode, Rel};
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Var(char),
    Const(bool),
    Universe,
    Empty,
    /// Prefix negation (Logic mode only).
    Not,
    /// Postfix complement `^U` or `'` (Set mode only).
    Comp,
    Op(BinOp),
    LParen,
    RParen,
    LBracket,
    RBracket,
    Rel(Rel),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub tok: Tok,
    pub span: Range<usize>,
}

fn wrong_mode(mode: Mode, span: Range<usize>, s: &str) -> ParseError {
    let message = match mode {
        Mode::Logic => format!(
            "`{s}` is a set symbol. For statements use ∧ for and, ∨ for or, ∼ for not, ⇒ and ⇔."
        ),
        Mode::Set => format!(
            "`{s}` is a symbol for statements. For sets use ∩, ∪, − (difference) and ^U (complement)."
        ),
    };
    ParseError::new(ErrorKind::WrongMode, span, message)
}

fn unexpected_char(span: Range<usize>, s: &str) -> ParseError {
    ParseError::new(
        ErrorKind::UnexpectedChar,
        span,
        format!("`{s}` is not a symbol this input understands."),
    )
}

/// Split `input` into tokens. Never panics.
pub fn lex(input: &str, mode: Mode) -> Result<Vec<Token>, ParseError> {
    let cs: Vec<char> = input.chars().collect();
    let at = |i: usize| cs.get(i).copied();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0usize;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // (token, number of chars consumed)
        let push = |tok: Tok, len: usize, out: &mut Vec<Token>, i: &mut usize| {
            out.push(Token {
                tok,
                span: *i..*i + len,
            });
            *i += len;
        };
        match c {
            '(' => push(Tok::LParen, 1, &mut out, &mut i),
            ')' => push(Tok::RParen, 1, &mut out, &mut i),
            '[' => push(Tok::LBracket, 1, &mut out, &mut i),
            ']' => push(Tok::RBracket, 1, &mut out, &mut i),
            c if c.is_ascii_alphabetic() => {
                let mut j = i;
                while at(j).is_some_and(|d| d.is_ascii_alphabetic()) {
                    j += 1;
                }
                let word: String = cs[i..j].iter().collect();
                let lower = word.to_ascii_lowercase();
                let tok = match (mode, lower.as_str()) {
                    (Mode::Logic, "and") => Some(Tok::Op(BinOp::And)),
                    (Mode::Logic, "or") => Some(Tok::Op(BinOp::Or)),
                    (Mode::Logic, "not") => Some(Tok::Not),
                    (Mode::Logic, "implies") => Some(Tok::Op(BinOp::Implies)),
                    (Mode::Logic, "iff") => Some(Tok::Op(BinOp::Iff)),
                    (Mode::Set, "cap") => Some(Tok::Op(BinOp::And)),
                    (Mode::Set, "cup") => Some(Tok::Op(BinOp::Or)),
                    _ => None,
                };
                if let Some(t) = tok {
                    push(t, j - i, &mut out, &mut i);
                    continue;
                }
                let other = matches!(
                    (mode, lower.as_str()),
                    (Mode::Logic, "cap" | "cup")
                        | (Mode::Set, "and" | "or" | "not" | "implies" | "iff")
                );
                if other {
                    return Err(wrong_mode(mode, i..j, &word));
                }
                let mut wc = word.chars();
                match (wc.next(), wc.next()) {
                    (Some(l), None) if l.is_ascii_uppercase() => {
                        let t = match (mode, l) {
                            (Mode::Logic, 'T') => Tok::Const(true),
                            (Mode::Logic, 'F') => Tok::Const(false),
                            (Mode::Set, 'U') => Tok::Universe,
                            _ => Tok::Var(l),
                        };
                        push(t, 1, &mut out, &mut i);
                    }
                    _ => {
                        return Err(ParseError::new(
                            ErrorKind::UnexpectedChar,
                            i..j,
                            format!(
                                "`{word}` is not understood. Variables are single capital letters; put an operator between them."
                            ),
                        ))
                    }
                }
            }
            _ => {
                let one = |s: &str| s.to_string();
                match mode {
                    Mode::Logic => match c {
                        '∼' | '~' | '¬' | '!' => push(Tok::Not, 1, &mut out, &mut i),
                        '∧' => push(Tok::Op(BinOp::And), 1, &mut out, &mut i),
                        '&' => {
                            let len = if at(i + 1) == Some('&') { 2 } else { 1 };
                            push(Tok::Op(BinOp::And), len, &mut out, &mut i)
                        }
                        '/' if at(i + 1) == Some('\\') => {
                            push(Tok::Op(BinOp::And), 2, &mut out, &mut i)
                        }
                        '∨' => push(Tok::Op(BinOp::Or), 1, &mut out, &mut i),
                        '|' => {
                            let len = if at(i + 1) == Some('|') { 2 } else { 1 };
                            push(Tok::Op(BinOp::Or), len, &mut out, &mut i)
                        }
                        '\\' if at(i + 1) == Some('/') => {
                            push(Tok::Op(BinOp::Or), 2, &mut out, &mut i)
                        }
                        '⇒' | '→' | '⟹' => push(Tok::Op(BinOp::Implies), 1, &mut out, &mut i),
                        '=' if at(i + 1) == Some('>') => {
                            push(Tok::Op(BinOp::Implies), 2, &mut out, &mut i)
                        }
                        '-' if at(i + 1) == Some('>') => {
                            push(Tok::Op(BinOp::Implies), 2, &mut out, &mut i)
                        }
                        '⇔' | '↔' | '⟺' => push(Tok::Op(BinOp::Iff), 1, &mut out, &mut i),
                        '<' if at(i + 1) == Some('=') && at(i + 2) == Some('>') => {
                            push(Tok::Op(BinOp::Iff), 3, &mut out, &mut i)
                        }
                        '<' if at(i + 1) == Some('-') && at(i + 2) == Some('>') => {
                            push(Tok::Op(BinOp::Iff), 3, &mut out, &mut i)
                        }
                        '∩' | '∪' | '−' | '–' | '-' | '\\' | 'Δ' | '∆' | '∅' | '^' | '\'' | '’'
                        | '⊆' | '{' | '}' => {
                            return Err(wrong_mode(mode, i..i + 1, &c.to_string()))
                        }
                        _ => return Err(unexpected_char(i..i + 1, &one(&c.to_string()))),
                    },
                    Mode::Set => match c {
                        '∩' => push(Tok::Op(BinOp::And), 1, &mut out, &mut i),
                        '&' => {
                            let len = if at(i + 1) == Some('&') { 2 } else { 1 };
                            push(Tok::Op(BinOp::And), len, &mut out, &mut i)
                        }
                        '∪' => push(Tok::Op(BinOp::Or), 1, &mut out, &mut i),
                        '|' => {
                            let len = if at(i + 1) == Some('|') { 2 } else { 1 };
                            push(Tok::Op(BinOp::Or), len, &mut out, &mut i)
                        }
                        '-' if at(i + 1) == Some('>') => {
                            return Err(wrong_mode(mode, i..i + 2, "->"))
                        }
                        '\\' if at(i + 1) == Some('/') => {
                            return Err(wrong_mode(mode, i..i + 2, "\\/"))
                        }
                        '−' | '–' | '-' | '\\' => {
                            push(Tok::Op(BinOp::Diff), 1, &mut out, &mut i)
                        }
                        'Δ' | '∆' => push(Tok::Op(BinOp::SymDiff), 1, &mut out, &mut i),
                        '∅' => push(Tok::Empty, 1, &mut out, &mut i),
                        '{' => {
                            let mut j = i + 1;
                            while at(j).is_some_and(|d| d.is_whitespace()) {
                                j += 1;
                            }
                            if at(j) == Some('}') {
                                push(Tok::Empty, j + 1 - i, &mut out, &mut i)
                            } else {
                                return Err(ParseError::new(
                                    ErrorKind::UnexpectedChar,
                                    i..i + 1,
                                    "Curly brackets are only accepted as the empty set {}. Use ( ) or [ ] to group.",
                                ));
                            }
                        }
                        '^' => {
                            let braced = at(i + 1) == Some('{');
                            let u = if braced { i + 2 } else { i + 1 };
                            if at(u) == Some('U') && (!braced || at(u + 1) == Some('}')) {
                                let len = u + 1 + usize::from(braced) - i;
                                push(Tok::Comp, len, &mut out, &mut i)
                            } else {
                                return Err(ParseError::new(
                                    ErrorKind::UnexpectedChar,
                                    i..i + 1,
                                    "After ^ write U, as in A^U, for the complement in the universe.",
                                ));
                            }
                        }
                        '\'' | '’' => push(Tok::Comp, 1, &mut out, &mut i),
                        '⊆' => push(Tok::Rel(Rel::Subset), 1, &mut out, &mut i),
                        '<' if at(i + 1) == Some('=') => {
                            push(Tok::Rel(Rel::Subset), 2, &mut out, &mut i)
                        }
                        '=' => push(Tok::Rel(Rel::Equal), 1, &mut out, &mut i),
                        '∧' | '∨' | '⇒' | '→' | '⇔' | '↔' | '~' | '∼' | '¬' | '!' | '⟹' | '⟺' => {
                            return Err(wrong_mode(mode, i..i + 1, &c.to_string()))
                        }
                        '/' if at(i + 1) == Some('\\') => {
                            return Err(wrong_mode(mode, i..i + 2, "/\\"))
                        }
                        _ => return Err(unexpected_char(i..i + 1, &c.to_string())),
                    },
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str, m: Mode) -> Vec<Tok> {
        lex(s, m).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn logic_aliases() {
        for s in ["∼", "~", "¬", "!", "not", "NOT"] {
            assert_eq!(toks(s, Mode::Logic), vec![Tok::Not], "{s}");
        }
        for s in ["∧", "&", "&&", "/\\", "and", "And"] {
            assert_eq!(toks(s, Mode::Logic), vec![Tok::Op(BinOp::And)], "{s}");
        }
        for s in ["∨", "|", "||", "\\/", "or", "OR"] {
            assert_eq!(toks(s, Mode::Logic), vec![Tok::Op(BinOp::Or)], "{s}");
        }
        for s in ["⇒", "→", "=>", "->", "implies"] {
            assert_eq!(toks(s, Mode::Logic), vec![Tok::Op(BinOp::Implies)], "{s}");
        }
        for s in ["⇔", "↔", "<=>", "<->", "iff"] {
            assert_eq!(toks(s, Mode::Logic), vec![Tok::Op(BinOp::Iff)], "{s}");
        }
    }

    #[test]
    fn set_aliases() {
        assert_eq!(toks("∩ & cap", Mode::Set), vec![Tok::Op(BinOp::And); 3]);
        assert_eq!(toks("∪ | cup", Mode::Set), vec![Tok::Op(BinOp::Or); 3]);
        assert_eq!(toks("− - \\", Mode::Set), vec![Tok::Op(BinOp::Diff); 3]);
        assert_eq!(toks("∅ {} { }", Mode::Set), vec![Tok::Empty; 3]);
        assert_eq!(toks("^U ^{U} '", Mode::Set), vec![Tok::Comp; 3]);
        assert_eq!(
            toks("⊆ <= =", Mode::Set),
            vec![
                Tok::Rel(Rel::Subset),
                Tok::Rel(Rel::Subset),
                Tok::Rel(Rel::Equal)
            ]
        );
    }

    #[test]
    fn spans_count_characters_not_bytes() {
        let t = lex("∼P ⇒ Q", Mode::Logic).unwrap();
        assert_eq!(t[0].span, 0..1);
        assert_eq!(t[1].span, 1..2);
        assert_eq!(t[2].span, 3..4);
        assert_eq!(t[3].span, 5..6);
    }

    #[test]
    fn errors() {
        assert_eq!(
            lex("P ∩ Q", Mode::Logic).unwrap_err().kind,
            ErrorKind::WrongMode
        );
        assert_eq!(
            lex("A ∧ B", Mode::Set).unwrap_err().kind,
            ErrorKind::WrongMode
        );
        assert_eq!(lex("P + Q", Mode::Logic).unwrap_err().span, 2..3);
        assert_eq!(lex("PQ", Mode::Logic).unwrap_err().span, 0..2);
        assert_eq!(
            lex("p", Mode::Logic).unwrap_err().kind,
            ErrorKind::UnexpectedChar
        );
        assert_eq!(lex("é", Mode::Logic).unwrap_err().span, 0..1);
        assert_eq!(
            lex("A^", Mode::Set).unwrap_err().kind,
            ErrorKind::UnexpectedChar
        );
    }

    #[test]
    fn constants_by_mode() {
        assert_eq!(
            toks("T F", Mode::Logic),
            vec![Tok::Const(true), Tok::Const(false)]
        );
        assert_eq!(
            toks("T F U", Mode::Set),
            vec![Tok::Var('T'), Tok::Var('F'), Tok::Universe]
        );
        assert_eq!(toks("U", Mode::Logic), vec![Tok::Var('U')]);
    }
}
