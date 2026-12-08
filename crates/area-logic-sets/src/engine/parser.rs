//! Recursive-descent parser for both modes.
//!
//! Precedence: ∼ / complement tightest; then one middle level {∧ ∨ ∩ ∪ − Δ} where different
//! operators must be bracketed; then {⇒ ⇔}, non-associative. Nesting is bounded by an
//! iterative pre-pass, so recursion depth stays small.

use super::error::{ErrorKind, ParseError, MAX_DEPTH, MAX_LEN, MAX_VARS};
use super::expr::{BinOp, Expr, Mode, Rel};
use super::lexer::{lex, Tok, Token};
use std::collections::BTreeSet;
use std::ops::Range;

/// Parse a formula (Logic mode) or a set expression (Set mode).
pub fn parse(input: &str, mode: Mode) -> Result<Expr, ParseError> {
    let (toks, n) = prepare(input, mode)?;
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        n,
    };
    let e = p.top()?;
    if let Some(t) = p.peek() {
        if matches!(t.tok, Tok::Rel(_)) {
            return Err(ParseError::new(
                ErrorKind::UnexpectedToken,
                t.span.clone(),
                "A relation (= or ⊆) is only allowed between two set expressions, not inside one.",
            ));
        }
    }
    p.expect_end()?;
    Ok(e)
}

/// Parse `lhs ⊆ rhs` or `lhs = rhs` (Set mode; `⊆` may be written `<=`).
pub fn parse_set_relation(input: &str) -> Result<(Expr, Rel, Expr), ParseError> {
    let (toks, n) = prepare(input, Mode::Set)?;
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        n,
    };
    let lhs = p.top()?;
    let rel = match p.peek() {
        Some(Token {
            tok: Tok::Rel(r), ..
        }) => {
            let r = *r;
            p.pos += 1;
            r
        }
        None => return Err(p.unexpected_end("= or ⊆")),
        Some(t) => {
            return Err(ParseError::new(
                ErrorKind::UnexpectedToken,
                t.span.clone(),
                "Expected = or ⊆ between the two sides.",
            ))
        }
    };
    let rhs = p.top()?;
    p.expect_end()?;
    Ok((lhs, rel, rhs))
}

/// Raw-character nesting scan, so absurdly nested input reports TooDeep rather than TooLong.
fn scan_depth(input: &str) -> Result<(), ParseError> {
    let (mut brackets, mut nots) = (0usize, 0usize);
    for (i, c) in input.chars().enumerate() {
        match c {
            '(' | '[' => {
                brackets += 1;
                nots = 0;
            }
            ')' | ']' => {
                brackets = brackets.saturating_sub(1);
                nots = 0;
            }
            '~' | '∼' | '¬' | '!' => nots += 1,
            c if c.is_whitespace() => {}
            _ => nots = 0,
        }
        if brackets + nots > MAX_DEPTH {
            return Err(ParseError::new(
                ErrorKind::TooDeep,
                i..i + 1,
                format!("Nesting is deeper than {MAX_DEPTH} levels; simplify the expression."),
            ));
        }
    }
    Ok(())
}

fn prepare(input: &str, mode: Mode) -> Result<(Vec<Token>, usize), ParseError> {
    scan_depth(input)?;
    let n = input.chars().count();
    if n > MAX_LEN {
        return Err(ParseError::new(
            ErrorKind::TooLong,
            MAX_LEN..n,
            format!("The input is longer than {MAX_LEN} characters; shorten it."),
        ));
    }
    let toks = lex(input, mode)?;
    check_limits(&toks)?;
    Ok((toks, n))
}

/// Iterative nesting and variable-count check, done before any recursion.
fn check_limits(toks: &[Token]) -> Result<(), ParseError> {
    let mut brackets = 0usize;
    let mut nots = 0usize;
    let mut seen: BTreeSet<char> = BTreeSet::new();
    for t in toks {
        match &t.tok {
            Tok::LParen | Tok::LBracket => {
                brackets += 1;
                nots = 0;
            }
            Tok::RParen | Tok::RBracket => {
                brackets = brackets.saturating_sub(1);
                nots = 0;
            }
            Tok::Not => nots += 1,
            Tok::Var(c) => {
                nots = 0;
                seen.insert(*c);
                if seen.len() > MAX_VARS {
                    return Err(ParseError::new(
                        ErrorKind::TooManyVars,
                        t.span.clone(),
                        format!("At most {MAX_VARS} different variables are allowed."),
                    ));
                }
            }
            _ => nots = 0,
        }
        if brackets + nots > MAX_DEPTH {
            return Err(ParseError::new(
                ErrorKind::TooDeep,
                t.span.clone(),
                format!("Nesting is deeper than {MAX_DEPTH} levels; simplify the expression."),
            ));
        }
    }
    Ok(())
}

struct Parser<'a> {
    toks: &'a [Token],
    pos: usize,
    n: usize,
}

fn is_middle(op: BinOp) -> bool {
    matches!(op, BinOp::And | BinOp::Or | BinOp::Diff | BinOp::SymDiff)
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.toks.get(self.pos)
    }

    fn end_span(&self) -> Range<usize> {
        self.n..self.n
    }

    fn unexpected_end(&self, expected: &str) -> ParseError {
        ParseError::new(
            ErrorKind::UnexpectedEnd,
            self.end_span(),
            format!("The input ends too early; expected {expected}."),
        )
    }

    fn expect_end(&self) -> Result<(), ParseError> {
        match self.peek() {
            None => Ok(()),
            Some(t) => Err(match t.tok {
                Tok::RParen | Tok::RBracket => ParseError::new(
                    ErrorKind::UnbalancedBracket,
                    t.span.clone(),
                    "This closing bracket has no matching opening bracket.",
                ),
                _ => ParseError::new(
                    ErrorKind::UnexpectedToken,
                    t.span.clone(),
                    "Unexpected symbol here; put an operator between two expressions.",
                ),
            }),
        }
    }

    /// Loosest level: `mid ((⇒|⇔) mid)?`.
    fn top(&mut self) -> Result<Expr, ParseError> {
        let lhs = self.mid()?;
        let op = match self.peek() {
            Some(Token {
                tok: Tok::Op(op @ (BinOp::Implies | BinOp::Iff)),
                ..
            }) => *op,
            _ => return Ok(lhs),
        };
        self.pos += 1;
        let rhs = self.mid()?;
        if let Some(Token {
            tok: Tok::Op(BinOp::Implies | BinOp::Iff),
            span,
        }) = self.peek()
        {
            return Err(ParseError::new(
                ErrorKind::NonAssociativeChain,
                span.clone(),
                "⇒ and ⇔ cannot be chained; put brackets around one of the two parts.",
            ));
        }
        Ok(Expr::bin(op, lhs, rhs))
    }

    /// Middle level: one repeated operator, or brackets.
    fn mid(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.unary()?;
        let mut first: Option<BinOp> = None;
        while let Some(Token {
            tok: Tok::Op(op),
            span,
        }) = self.peek()
        {
            let op = *op;
            if !is_middle(op) {
                break;
            }
            match first {
                None => first = Some(op),
                Some(a) if a != op => {
                    return Err(ParseError::new(
                        ErrorKind::AmbiguousMix { a, b: op },
                        span.clone(),
                        "Brackets are needed when different operators are mixed, for example (P ∧ Q) ∨ R.",
                    ))
                }
                Some(BinOp::Diff) => {
                    return Err(ParseError::new(
                        ErrorKind::NonAssociativeChain,
                        span.clone(),
                        "A − B − C is ambiguous; write (A − B) − C or A − (B − C).",
                    ))
                }
                Some(_) => {}
            }
            self.pos += 1;
            let rhs = self.unary()?;
            lhs = Expr::bin(op, lhs, rhs);
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if let Some(Token { tok: Tok::Not, .. }) = self.peek() {
            self.pos += 1;
            return Ok(Expr::not(self.unary()?));
        }
        let mut e = self.atom()?;
        while let Some(Token { tok: Tok::Comp, .. }) = self.peek() {
            self.pos += 1;
            e = Expr::not(e);
        }
        Ok(e)
    }

    fn atom(&mut self) -> Result<Expr, ParseError> {
        let Some(t) = self.peek() else {
            return Err(self.unexpected_end("a variable, a constant or an opening bracket"));
        };
        let (tok, span) = (t.tok.clone(), t.span.clone());
        self.pos += 1;
        match tok {
            Tok::Var(c) => Ok(Expr::Var(c)),
            Tok::Const(b) => Ok(Expr::Const(b)),
            Tok::Universe => Ok(Expr::Const(true)),
            Tok::Empty => Ok(Expr::Const(false)),
            Tok::LParen | Tok::LBracket => {
                let inner = self.top()?;
                let want = if tok == Tok::LParen {
                    Tok::RParen
                } else {
                    Tok::RBracket
                };
                match self.peek() {
                    Some(c) if c.tok == want => {
                        self.pos += 1;
                        Ok(inner)
                    }
                    None => Err(ParseError::new(
                        ErrorKind::UnbalancedBracket,
                        span,
                        "This opening bracket is never closed.",
                    )),
                    Some(c) => Err(match c.tok {
                        Tok::RParen | Tok::RBracket => ParseError::new(
                            ErrorKind::UnbalancedBracket,
                            c.span.clone(),
                            "This closing bracket is of the wrong kind; ( must close with ) and [ with ].",
                        ),
                        _ => ParseError::new(
                            ErrorKind::UnexpectedToken,
                            c.span.clone(),
                            "Unexpected symbol here; put an operator between two expressions.",
                        ),
                    }),
                }
            }
            Tok::RParen | Tok::RBracket => Err(ParseError::new(
                ErrorKind::UnexpectedToken,
                span,
                "A closing bracket needs an expression before it.",
            )),
            Tok::Op(_) | Tok::Rel(_) | Tok::Comp => Err(ParseError::new(
                ErrorKind::UnexpectedToken,
                span,
                "This symbol needs an expression on its left.",
            )),
            // `Not` is handled in `unary`.
            Tok::Not => Err(ParseError::new(
                ErrorKind::UnexpectedToken,
                span,
                "Unexpected negation here.",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::print::to_text;

    fn p(s: &str) -> Expr {
        parse(s, Mode::Logic).unwrap_or_else(|e| panic!("{s}: {e:?}"))
    }
    fn s(x: &str) -> Expr {
        parse(x, Mode::Set).unwrap_or_else(|e| panic!("{x}: {e:?}"))
    }
    fn err(x: &str, m: Mode) -> ParseError {
        parse(x, m).unwrap_err()
    }
    fn v(c: char) -> Expr {
        Expr::var(c)
    }

    #[test]
    fn aliases_agree() {
        let want = Expr::implies(Expr::not(v('P')), Expr::and(v('Q'), v('R')));
        for src in [
            "∼P ⇒ Q ∧ R",
            "~P => Q & R",
            "!P -> Q /\\ R",
            "¬P → Q ∧ R",
            "not P implies Q and R",
        ] {
            assert_eq!(p(src), want, "{src}");
        }
        assert_eq!(p("P <=> Q"), Expr::iff(v('P'), v('Q')));
        assert_eq!(p("P ↔ Q"), p("P ⇔ Q"));
        assert_eq!(p("P \\/ Q"), Expr::or(v('P'), v('Q')));
    }

    #[test]
    fn precedence() {
        assert_eq!(
            p("P => Q | R"),
            Expr::implies(v('P'), Expr::or(v('Q'), v('R')))
        );
        let e = p("(P=>Q)&(Q=>R) => (P=>R)");
        assert!(matches!(e, Expr::Bin(BinOp::Implies, _, _)));
        assert_eq!(p("~~~P"), Expr::not(Expr::not(Expr::not(v('P')))));
        assert_eq!(p("~P & Q"), Expr::and(Expr::not(v('P')), v('Q')));
        assert_eq!(p("P & Q & R"), Expr::and(Expr::and(v('P'), v('Q')), v('R')));
        assert_eq!(p("[P | Q] & (R)"), p("(P | Q) & R"));
    }

    #[test]
    fn constants_and_f_is_not_a_variable() {
        assert_eq!(p("F"), Expr::Const(false));
        assert_eq!(
            p("T => F"),
            Expr::implies(Expr::Const(true), Expr::Const(false))
        );
        assert_eq!(s("U"), Expr::Const(true));
        assert_eq!(s("∅"), Expr::Const(false));
        assert_eq!(s("{}"), Expr::Const(false));
    }

    #[test]
    fn ambiguous_mix() {
        let e = err("P ∧ Q ∨ R", Mode::Logic);
        assert_eq!(
            e.kind,
            ErrorKind::AmbiguousMix {
                a: BinOp::And,
                b: BinOp::Or
            }
        );
        assert_eq!(e.span, 6..7);
        assert!(e.message.contains("Brackets"));
        let e = err("A − B ∪ C", Mode::Set);
        assert!(matches!(e.kind, ErrorKind::AmbiguousMix { .. }));
        assert_eq!(e.span, 6..7);
        assert!(matches!(
            err("A | B & C", Mode::Set).kind,
            ErrorKind::AmbiguousMix { .. }
        ));
    }

    #[test]
    fn non_associative_chains() {
        let e = err("P ⇒ Q ⇒ R", Mode::Logic);
        assert_eq!(e.kind, ErrorKind::NonAssociativeChain);
        assert_eq!(e.span, 6..7);
        assert_eq!(
            err("P ⇒ Q ⇔ R", Mode::Logic).kind,
            ErrorKind::NonAssociativeChain
        );
        assert_eq!(
            err("A - B - C", Mode::Set).kind,
            ErrorKind::NonAssociativeChain
        );
        assert!(parse("(A - B) - C", Mode::Set).is_ok());
        assert!(parse("A ∪ B ∪ C ∪ A", Mode::Set).is_ok());
        assert!(parse("A Δ B Δ C", Mode::Set).is_ok());
    }

    #[test]
    fn brackets() {
        let e = err("((P)", Mode::Logic);
        assert_eq!(e.kind, ErrorKind::UnbalancedBracket);
        assert_eq!(e.span, 0..1);
        let e = err("P)", Mode::Logic);
        assert_eq!(e.kind, ErrorKind::UnbalancedBracket);
        assert_eq!(e.span, 1..2);
        assert_eq!(err("(P]", Mode::Logic).kind, ErrorKind::UnbalancedBracket);
        assert_eq!(err("()", Mode::Logic).kind, ErrorKind::UnexpectedToken);
    }

    #[test]
    fn end_and_empty() {
        let e = err("P ⇒", Mode::Logic);
        assert_eq!(e.kind, ErrorKind::UnexpectedEnd);
        assert_eq!(e.span, 3..3);
        for blank in ["", "   "] {
            let e = err(blank, Mode::Logic);
            assert_eq!(e.kind, ErrorKind::UnexpectedEnd);
            let n = blank.chars().count();
            assert_eq!(e.span, n..n);
            assert_eq!(err(blank, Mode::Set).kind, ErrorKind::UnexpectedEnd);
        }
        assert_eq!(err("P Q", Mode::Logic).kind, ErrorKind::UnexpectedToken);
        assert_eq!(err("∧ P", Mode::Logic).kind, ErrorKind::UnexpectedToken);
    }

    #[test]
    fn wrong_mode() {
        let e = err("∩", Mode::Logic);
        assert_eq!(e.kind, ErrorKind::WrongMode);
        assert!(e.message.contains("∧"));
        assert_eq!(err("A ∧ B", Mode::Set).kind, ErrorKind::WrongMode);
        assert_eq!(err("P cap Q", Mode::Logic).kind, ErrorKind::WrongMode);
    }

    #[test]
    fn limits() {
        let long = "P ∧ ".repeat(2500);
        let e = err(&long, Mode::Logic);
        assert_eq!(e.kind, ErrorKind::TooLong);
        assert_eq!(e.span.start, 300);
        let mut deep = "(".repeat(1000);
        deep.push('P');
        assert_eq!(err(&deep, Mode::Logic).kind, ErrorKind::TooDeep);
        let nots = "~".repeat(100) + "P";
        assert_eq!(err(&nots, Mode::Logic).kind, ErrorKind::TooDeep);
        let ok = "(".repeat(64) + "P" + &")".repeat(64);
        assert!(parse(&ok, Mode::Logic).is_ok());
        let many = "A ∧ B ∧ C ∧ D ∧ E ∧ F2";
        assert!(parse(many, Mode::Logic).is_err());
        let eleven = "A ∧ B ∧ C ∧ D ∧ E ∧ G ∧ H ∧ I ∧ J ∧ K ∧ L";
        assert_eq!(err(eleven, Mode::Logic).kind, ErrorKind::TooManyVars);
        let ten: String = eleven.chars().take(eleven.chars().count() - 4).collect();
        assert!(parse(&ten, Mode::Logic).is_ok());
    }

    #[test]
    fn set_mode_complement_and_relation() {
        assert_eq!(s("A^U"), Expr::not(v('A')));
        assert_eq!(s("A'"), s("A^{U}"));
        assert_eq!(s("(A ∪ B)^U"), Expr::not(Expr::or(v('A'), v('B'))));
        assert_eq!(s("A''"), Expr::not(Expr::not(v('A'))));
        let (l, r, rr) = parse_set_relation("A - B <= A").unwrap();
        assert_eq!(
            (l, r, rr),
            (Expr::diff(v('A'), v('B')), Rel::Subset, v('A'))
        );
        let (_, r, _) = parse_set_relation("A ∩ B = B ∩ A").unwrap();
        assert_eq!(r, Rel::Equal);
        assert_eq!(
            parse_set_relation("A ∩ B").unwrap_err().kind,
            ErrorKind::UnexpectedEnd
        );
        assert_eq!(
            parse_set_relation("A = B = C").unwrap_err().kind,
            ErrorKind::UnexpectedToken
        );
        assert!(parse_set_relation("A =").is_err());
        assert!(parse("A = B", Mode::Set).is_err());
        assert!(parse_set_relation("A | B & C = A").is_err());
    }

    #[test]
    fn display_roundtrip_simple() {
        for src in ["P ⇒ (Q ∨ R)", "∼(P ∧ Q) ⇔ (∼P ∨ ∼Q)", "T ⇒ F"] {
            let e = p(src);
            assert_eq!(to_text(&e, Mode::Logic), src);
        }
    }
}
