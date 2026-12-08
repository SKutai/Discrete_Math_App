//! Sets written as rosters (Notes §2.1): `{a, {a}, {a, b}, ∅}`. Elements are integers, single
//! letters, ordered pairs `(x, y)` or sets. Repeats collapse and order is irrelevant, because a
//! set is stored as a `BTreeSet` (so `{a, a, {a}}` has 2 elements, and `a ≠ {a}`, `∅ ≠ {∅}`).

use super::error::{ErrorKind, ParseError, MAX_LEN};
use std::collections::BTreeSet;
use std::fmt;

/// Deepest nesting of braces and parentheses in a roster.
pub const MAX_ROSTER_DEPTH: usize = 6;
/// Largest set whose power set is built (2^10 = 1024 subsets).
pub const MAX_POWER_BASE: usize = 10;
/// Most pairs in a Cartesian product.
pub const MAX_PRODUCT: usize = 400;

/// A value: the derived `Ord` (integers, then letters, then pairs, then sets) is the canonical
/// listing order.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SetVal {
    Int(i64),
    Sym(char),
    Pair(Box<SetVal>, Box<SetVal>),
    Set(BTreeSet<SetVal>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RosterError {
    /// The operation needs a set (or a bigger limit was exceeded; see `TooLarge`).
    NotASet,
    /// Power set of more than `MAX_POWER_BASE` elements, or product of more than `MAX_PRODUCT` pairs.
    TooLarge { size: usize, max: usize },
}

impl fmt::Display for RosterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RosterError::NotASet => write!(f, "That value is not a set."),
            RosterError::TooLarge { size, max } => {
                write!(f, "That would need {size} items; at most {max} are shown.")
            }
        }
    }
}

impl std::error::Error for RosterError {}

impl SetVal {
    /// The empty set ∅.
    pub fn empty() -> SetVal {
        SetVal::Set(BTreeSet::new())
    }

    /// A set from elements (repeats collapse).
    pub fn set(items: impl IntoIterator<Item = SetVal>) -> SetVal {
        SetVal::Set(items.into_iter().collect())
    }

    /// Number of distinct elements, `None` if this is not a set. `|X|` is a number.
    pub fn card(&self) -> Option<usize> {
        match self {
            SetVal::Set(s) => Some(s.len()),
            _ => None,
        }
    }

    /// Is `x ∈ self`? False if `self` is not a set.
    pub fn contains(&self, x: &SetVal) -> bool {
        match self {
            SetVal::Set(s) => s.contains(x),
            _ => false,
        }
    }

    /// Is `self ⊆ other`? False unless both are sets.
    pub fn is_subset(&self, other: &SetVal) -> bool {
        match (self, other) {
            (SetVal::Set(a), SetVal::Set(b)) => a.is_subset(b),
            _ => false,
        }
    }

    /// Elements in canonical order (empty if not a set).
    pub fn elements(&self) -> Vec<&SetVal> {
        match self {
            SetVal::Set(s) => s.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// Plain text: `{1, a, (1, a), ∅}`.
    pub fn to_text(&self) -> String {
        self.render(false)
    }

    /// KaTeX source: `\{1, a, (1, a), \varnothing\}`.
    pub fn to_tex(&self) -> String {
        self.render(true)
    }

    fn render(&self, tex: bool) -> String {
        match self {
            SetVal::Int(i) => i.to_string(),
            SetVal::Sym(c) => c.to_string(),
            SetVal::Pair(a, b) => format!("({}, {})", a.render(tex), b.render(tex)),
            SetVal::Set(s) if s.is_empty() => if tex { "\\varnothing" } else { "∅" }.to_string(),
            SetVal::Set(s) => {
                let inner: Vec<String> = s.iter().map(|x| x.render(tex)).collect();
                if tex {
                    format!("\\{{{}\\}}", inner.join(", "))
                } else {
                    format!("{{{}}}", inner.join(", "))
                }
            }
        }
    }
}

impl fmt::Display for SetVal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_text())
    }
}

/// Every subset of `s`, each with its in/out flags over `s`'s elements in canonical order
/// (flag i true = the i-th element is in). Ordered by flags as binary counting with the first
/// element most significant and "in" first: all-in first, ∅ last. At most `MAX_POWER_BASE`
/// elements.
pub fn power_set_list(s: &SetVal) -> Result<Vec<(Vec<bool>, SetVal)>, RosterError> {
    let elems = match s {
        SetVal::Set(e) => e.iter().cloned().collect::<Vec<_>>(),
        _ => return Err(RosterError::NotASet),
    };
    let n = elems.len();
    if n > MAX_POWER_BASE {
        return Err(RosterError::TooLarge {
            size: n,
            max: MAX_POWER_BASE,
        });
    }
    Ok((0..1usize << n)
        .map(|k| {
            let flags: Vec<bool> = (0..n).map(|i| (k >> (n - 1 - i)) & 1 == 0).collect();
            let sub = SetVal::set(
                elems
                    .iter()
                    .zip(&flags)
                    .filter(|(_, f)| **f)
                    .map(|(e, _)| e.clone()),
            );
            (flags, sub)
        })
        .collect())
}

/// The power set 𝒫(S): the set of all subsets of `S` (|S| ≤ 10).
pub fn power_set(s: &SetVal) -> Result<SetVal, RosterError> {
    Ok(SetVal::set(power_set_list(s)?.into_iter().map(|(_, v)| v)))
}

/// The Cartesian product `A × B`: all pairs `(a, b)` (at most 400 pairs).
pub fn product(a: &SetVal, b: &SetVal) -> Result<SetVal, RosterError> {
    let (x, y) = match (a, b) {
        (SetVal::Set(x), SetVal::Set(y)) => (x, y),
        _ => return Err(RosterError::NotASet),
    };
    let size = x.len().saturating_mul(y.len());
    if size > MAX_PRODUCT {
        return Err(RosterError::TooLarge {
            size,
            max: MAX_PRODUCT,
        });
    }
    Ok(SetVal::set(x.iter().flat_map(|p| {
        y.iter()
            .map(move |q| SetVal::Pair(Box::new(p.clone()), Box::new(q.clone())))
    })))
}

fn err(kind: ErrorKind, span: std::ops::Range<usize>, msg: impl Into<String>) -> ParseError {
    ParseError::new(kind, span, msg)
}

struct P {
    c: Vec<char>,
    i: usize,
}

impl P {
    fn ws(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn end_error(&self, what: &str) -> ParseError {
        err(
            ErrorKind::UnexpectedEnd,
            self.c.len()..self.c.len(),
            format!("The roster ends early: expected {what}."),
        )
    }

    fn elem(&mut self) -> Result<SetVal, ParseError> {
        self.ws();
        let Some(ch) = self.peek() else {
            return Err(self.end_error("an element"));
        };
        match ch {
            '{' => {
                self.i += 1;
                let mut items = BTreeSet::new();
                self.ws();
                if self.peek() == Some('}') {
                    self.i += 1;
                    return Ok(SetVal::Set(items));
                }
                loop {
                    items.insert(self.elem()?);
                    self.ws();
                    match self.peek() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(SetVal::Set(items));
                        }
                        Some(c) => {
                            return Err(err(
                                ErrorKind::UnexpectedToken,
                                self.i..self.i + 1,
                                format!("Expected a comma or a closing brace, found \"{c}\"."),
                            ))
                        }
                        None => return Err(self.end_error("a comma or a closing brace")),
                    }
                }
            }
            '(' => {
                self.i += 1;
                let a = self.elem()?;
                self.ws();
                match self.peek() {
                    Some(',') => self.i += 1,
                    Some(c) => {
                        return Err(err(
                            ErrorKind::UnexpectedToken,
                            self.i..self.i + 1,
                            format!("An ordered pair needs a comma, found \"{c}\"."),
                        ))
                    }
                    None => return Err(self.end_error("a comma")),
                }
                let b = self.elem()?;
                self.ws();
                match self.peek() {
                    Some(')') => {
                        self.i += 1;
                        Ok(SetVal::Pair(Box::new(a), Box::new(b)))
                    }
                    Some(c) => Err(err(
                        ErrorKind::UnexpectedToken,
                        self.i..self.i + 1,
                        format!("An ordered pair has exactly two parts; found \"{c}\"."),
                    )),
                    None => Err(self.end_error("a closing bracket")),
                }
            }
            '∅' => {
                self.i += 1;
                Ok(SetVal::empty())
            }
            '-' | '−' | '0'..='9' => {
                let start = self.i;
                let neg = ch == '-' || ch == '−';
                if neg {
                    self.i += 1;
                }
                let ds = self.i;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.i += 1;
                }
                if ds == self.i {
                    return Err(err(
                        ErrorKind::UnexpectedToken,
                        start..self.i.max(start + 1),
                        "A minus sign must be followed by digits.",
                    ));
                }
                let digits: String = self.c[ds..self.i].iter().collect();
                let v: i64 = digits.parse().map_err(|_| {
                    err(
                        ErrorKind::UnexpectedToken,
                        start..self.i,
                        "That number is too large; use integers below 10^15.",
                    )
                })?;
                if v > 1_000_000_000_000_000 {
                    return Err(err(
                        ErrorKind::UnexpectedToken,
                        start..self.i,
                        "That number is too large; use integers below 10^15.",
                    ));
                }
                Ok(SetVal::Int(if neg { -v } else { v }))
            }
            c if c.is_ascii_alphabetic() => {
                if self
                    .c
                    .get(self.i + 1)
                    .is_some_and(|n| n.is_ascii_alphanumeric())
                {
                    return Err(err(
                        ErrorKind::UnexpectedToken,
                        self.i..self.i + 2,
                        "Names are single letters; separate elements with commas.",
                    ));
                }
                self.i += 1;
                Ok(SetVal::Sym(c))
            }
            c => Err(err(
                ErrorKind::UnexpectedChar,
                self.i..self.i + 1,
                format!("Unexpected \"{c}\". Elements are integers, letters, ∅, {{…}} or (x, y)."),
            )),
        }
    }
}

/// Parse a roster such as `{a, {a}, {a, b}, ∅}`; the whole input must be one set (`{}` or `∅`
/// is the empty set). Never panics: length ≤ 300, nesting ≤ 6.
pub fn parse_roster(input: &str) -> Result<SetVal, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() > MAX_LEN {
        return Err(err(
            ErrorKind::TooLong,
            MAX_LEN..chars.len(),
            format!("That roster is longer than {MAX_LEN} characters."),
        ));
    }
    // Iterative depth and bracket check before any recursion.
    let mut stack: Vec<(char, usize)> = Vec::new();
    for (i, c) in chars.iter().enumerate() {
        match c {
            '{' | '(' => {
                if stack.len() >= MAX_ROSTER_DEPTH {
                    return Err(err(
                        ErrorKind::TooDeep,
                        i..i + 1,
                        format!("Sets nested more than {MAX_ROSTER_DEPTH} levels deep are not supported."),
                    ));
                }
                stack.push((*c, i));
            }
            '}' | ')' => {
                let want = if *c == '}' { '{' } else { '(' };
                match stack.pop() {
                    Some((o, _)) if o == want => {}
                    _ => {
                        return Err(err(
                            ErrorKind::UnbalancedBracket,
                            i..i + 1,
                            format!("This \"{c}\" does not match an opening bracket."),
                        ))
                    }
                }
            }
            _ => {}
        }
    }
    if let Some((o, i)) = stack.pop() {
        return Err(err(
            ErrorKind::UnbalancedBracket,
            i..i + 1,
            format!("This \"{o}\" is never closed."),
        ));
    }
    let mut p = P { c: chars, i: 0 };
    p.ws();
    if p.peek().is_none() {
        return Err(p.end_error("a roster such as {1, 2, 3}"));
    }
    let v = p.elem()?;
    p.ws();
    if let Some(c) = p.peek() {
        return Err(err(
            ErrorKind::UnexpectedToken,
            p.i..p.i + 1,
            format!("Unexpected \"{c}\" after the set."),
        ));
    }
    if !matches!(v, SetVal::Set(_)) {
        return Err(err(
            ErrorKind::UnexpectedToken,
            0..p.c.len(),
            "Write a set: put the elements in braces, like {1, 2}.",
        ));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> SetVal {
        parse_roster(s).unwrap()
    }

    #[test]
    fn repeats_collapse() {
        let c = r("{a, a, {a}, {a, b}}");
        assert_eq!(c.card(), Some(3));
        assert_eq!(r("{1, 1, 1}").card(), Some(1));
        assert_eq!(r("{b, a}"), r("{a, b, a}"));
    }

    #[test]
    fn element_vs_singleton() {
        assert_ne!(SetVal::Sym('a'), r("{a}"));
        assert_ne!(r("∅"), r("{∅}"));
        assert_ne!(r("{}"), r("{{}}"));
        assert_eq!(r("{}"), r("∅"));
        assert_eq!(r("∅").card(), Some(0));
        assert_eq!(r("{∅}").card(), Some(1));
        let s = r("{a, {a}}");
        assert!(s.contains(&SetVal::Sym('a')));
        assert!(s.contains(&r("{a}")));
        assert!(!s.contains(&r("{{a}}")));
        assert!(r("{{a}}").is_subset(&s));
        assert!(r("{a}").is_subset(&s));
        assert!(!r("{b}").is_subset(&s));
    }

    #[test]
    fn subset_facts() {
        assert!(r("∅").is_subset(&r("∅")));
        assert!(r("∅").is_subset(&r("{1}")));
        assert!(!r("{1}").is_subset(&r("∅")));
        assert!(!SetVal::Int(1).is_subset(&r("{1}")));
        assert!(!r("{1}").contains(&r("{1}")));
        assert!(!SetVal::Int(1).contains(&SetVal::Int(1)));
        assert_eq!(SetVal::Int(5).card(), None);
    }

    #[test]
    fn power_set_sizes() {
        for n in 0..=10usize {
            let s = SetVal::set((0..n as i64).map(SetVal::Int));
            let p = power_set(&s).unwrap();
            assert_eq!(p.card(), Some(1usize << n), "n = {n}");
            for sub in p.elements() {
                assert!(sub.is_subset(&s));
            }
        }
        let big = SetVal::set((0..11).map(SetVal::Int));
        assert_eq!(
            power_set(&big),
            Err(RosterError::TooLarge { size: 11, max: 10 })
        );
        assert_eq!(power_set(&SetVal::Int(1)), Err(RosterError::NotASet));
    }

    #[test]
    fn power_set_of_nested() {
        let p = power_set(&r("{∅, {∅}}")).unwrap();
        assert_eq!(p.card(), Some(4));
        assert_eq!(
            p.elements()
                .iter()
                .map(|x| x.to_text())
                .collect::<Vec<_>>()
                .len(),
            4
        );
        assert!(p.contains(&r("{{∅}}")));
        assert!(p.contains(&r("{∅}")));
        assert!(p.contains(&r("∅")));
        assert!(p.contains(&r("{∅, {∅}}")));
        assert_eq!(power_set(&r("∅")).unwrap(), r("{∅}"));
    }

    #[test]
    fn power_set_list_order_and_flags() {
        let l = power_set_list(&r("{1, 2}")).unwrap();
        assert_eq!(l.len(), 4);
        assert_eq!(l[0].0, vec![true, true]);
        assert_eq!(l[0].1, r("{1, 2}"));
        assert_eq!(l[1].1, r("{1}"));
        assert_eq!(l[2].1, r("{2}"));
        assert_eq!(l[3].1, r("∅"));
        assert_eq!(power_set_list(&r("∅")).unwrap().len(), 1);
    }

    #[test]
    fn products() {
        let a = r("{1, 2, 3}");
        let b = r("{x, y}");
        let p = product(&a, &b).unwrap();
        assert_eq!(p.card(), Some(6));
        assert!(p.contains(&SetVal::Pair(
            Box::new(SetVal::Int(2)),
            Box::new(SetVal::Sym('y'))
        )));
        assert_eq!(product(&a, &r("∅")).unwrap().card(), Some(0));
        assert_eq!(product(&r("∅"), &r("∅")).unwrap().card(), Some(0));
        // A × B ≠ B × A
        assert_ne!(product(&a, &b).unwrap(), product(&b, &a).unwrap());
        for (m, n) in [(0usize, 5usize), (1, 1), (4, 7), (20, 20)] {
            let a = SetVal::set((0..m as i64).map(SetVal::Int));
            let b = SetVal::set((0..n as i64).map(SetVal::Int));
            assert_eq!(product(&a, &b).unwrap().card(), Some(m * n));
        }
        let big = SetVal::set((0..21).map(SetVal::Int));
        assert_eq!(
            product(&big, &big),
            Err(RosterError::TooLarge {
                size: 441,
                max: 400
            })
        );
        assert_eq!(product(&SetVal::Int(1), &a), Err(RosterError::NotASet));
    }

    #[test]
    fn printing() {
        assert_eq!(r("{1, a, ∅, {2}}").to_text(), "{1, a, ∅, {2}}");
        assert_eq!(
            r("{∅, {∅}}").to_tex(),
            "\\{\\varnothing, \\{\\varnothing\\}\\}"
        );
        assert_eq!(r("∅").to_tex(), "\\varnothing");
        assert_eq!(r("{(1, a)}").to_text(), "{(1, a)}");
        assert_eq!(r("{-3, 2}").to_text(), "{-3, 2}");
        // print then parse round trip
        for s in ["{1, {2, a}, (3, b), ∅}", "{{{}}}", "{(1, (2, 3))}"] {
            let v = r(s);
            assert_eq!(parse_roster(&v.to_text()).unwrap(), v, "{s}");
        }
    }

    #[test]
    fn parse_errors() {
        use ErrorKind::*;
        let kind = |s: &str| parse_roster(s).unwrap_err().kind;
        assert_eq!(kind(""), UnexpectedEnd);
        assert_eq!(kind("   "), UnexpectedEnd);
        assert_eq!(kind("{1, 2"), UnbalancedBracket);
        assert_eq!(kind("1, 2}"), UnbalancedBracket);
        assert_eq!(kind("{1, 2)"), UnbalancedBracket);
        assert_eq!(kind("{1,, 2}"), UnexpectedChar);
        assert_eq!(kind("{1 2}"), UnexpectedToken);
        assert_eq!(kind("{ab}"), UnexpectedToken);
        assert_eq!(kind("{1,}"), UnexpectedChar);
        assert_eq!(kind("{-}"), UnexpectedToken);
        assert_eq!(kind("{1} {2}"), UnexpectedToken);
        assert_eq!(kind("5"), UnexpectedToken);
        assert_eq!(kind("a"), UnexpectedToken);
        assert_eq!(kind("{(1)}"), UnexpectedToken);
        assert_eq!(kind("{(1, 2, 3)}"), UnexpectedToken);
        assert_eq!(kind("{99999999999999999999999}"), UnexpectedToken);
        assert_eq!(kind("{$}"), UnexpectedChar);
        assert_eq!(kind(&"{".repeat(200)), TooDeep);
        assert_eq!(
            kind(&format!("{}{}", "{".repeat(7), "}".repeat(7))),
            TooDeep
        );
        assert_eq!(kind(&"1,".repeat(400)), TooLong);
        let e = parse_roster("{1, 2, x y}").unwrap_err();
        assert_eq!(e.span, 9..10);
        assert!(parse_roster(&format!("{}{}", "{".repeat(6), "}".repeat(6))).is_ok());
    }

    #[test]
    fn whitespace_and_unicode_minus() {
        assert_eq!(r("  { 1 ,  −2 , 3 }  "), r("{1, -2, 3}"));
        assert_eq!(r("{ }"), r("∅"));
    }

    #[test]
    fn fuzz_never_panics() {
        let alphabet: Vec<char> = "{}(),∅ -−012aZ$é🙂".chars().collect();
        let mut x: u64 = 0x9E3779B97F4A7C15;
        for _ in 0..20_000 {
            let mut s = String::new();
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let len = (x >> 40) as usize % 40;
            for _ in 0..len {
                x = x
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                s.push(alphabet[(x >> 33) as usize % alphabet.len()]);
            }
            if let Ok(v) = parse_roster(&s) {
                assert!(matches!(v, SetVal::Set(_)));
            }
        }
    }
}
