//! Set-builder notation on a finite window (Notes §2.1): `{x ∈ ℤ : P(x)}` listed on a window of
//! integers. Predicates combine atoms with the logic expression type; variables name atoms.
//!
//! All arithmetic is done in `i128`, so no window or constant can overflow.

use super::error::ParseError;
use super::expr::{Expr, Mode};
use super::parser::parse;
use std::collections::BTreeMap;
use std::fmt;

/// Most values in a window.
pub const MAX_WINDOW: i64 = 2001;
/// Largest absolute value accepted for window bounds and atom constants.
pub const MAX_BOUND: i64 = 1_000_000_000;

/// The integers a predicate is listed on: all of `lo..=hi` (ℤ) or `0..=hi` (ℕ, with 0 ∈ ℕ).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    Z { lo: i64, hi: i64 },
    N { hi: i64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuilderError {
    /// Window has no values (`lo > hi`, or `hi < 0` for ℕ).
    EmptyWindow,
    /// Window has more than `MAX_WINDOW` values.
    WindowTooLarge { size: i128, max: i64 },
    /// A bound or constant is larger than `MAX_BOUND` in absolute value.
    OutOfRange,
    /// The predicate uses a letter that no atom is attached to.
    UnknownAtom(char),
    /// Text of an atom or predicate could not be read.
    Parse(String),
}

impl fmt::Display for BuilderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuilderError::EmptyWindow => write!(f, "The window has no integers in it."),
            BuilderError::WindowTooLarge { size, max } => write!(
                f,
                "A window of {size} integers is too wide to list; use at most {max}."
            ),
            BuilderError::OutOfRange => write!(f, "Numbers must be at most 10^9 in size."),
            BuilderError::UnknownAtom(c) => {
                write!(f, "The letter {c} is not attached to a condition.")
            }
            BuilderError::Parse(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for BuilderError {}

impl From<ParseError> for BuilderError {
    fn from(e: ParseError) -> Self {
        BuilderError::Parse(e.message)
    }
}

impl Window {
    /// All values, ascending. Errors on empty, oversized or out-of-range windows.
    pub fn values(&self) -> Result<Vec<i64>, BuilderError> {
        let (lo, hi) = match *self {
            Window::Z { lo, hi } => (lo, hi),
            Window::N { hi } => (0, hi),
        };
        if lo.unsigned_abs() > MAX_BOUND as u64 || hi.unsigned_abs() > MAX_BOUND as u64 {
            return Err(BuilderError::OutOfRange);
        }
        if lo > hi {
            return Err(BuilderError::EmptyWindow);
        }
        let size = i128::from(hi) - i128::from(lo) + 1;
        if size > i128::from(MAX_WINDOW) {
            return Err(BuilderError::WindowTooLarge {
                size,
                max: MAX_WINDOW,
            });
        }
        Ok((lo..=hi).collect())
    }

    /// Plain-text description, e.g. "ℤ from -10 to 10".
    pub fn describe(&self) -> String {
        match *self {
            Window::Z { lo, hi } => format!("ℤ from {lo} to {hi}"),
            Window::N { hi } => format!("ℕ up to {hi}"),
        }
    }
}

/// Comparison operator of an atom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpOp {
    Lt,
    Le,
    Eq,
    Ge,
    Gt,
}

impl CmpOp {
    fn holds(self, a: i128, b: i128) -> bool {
        match self {
            CmpOp::Lt => a < b,
            CmpOp::Le => a <= b,
            CmpOp::Eq => a == b,
            CmpOp::Ge => a >= b,
            CmpOp::Gt => a > b,
        }
    }
    fn symbol(self) -> &'static str {
        match self {
            CmpOp::Lt => "<",
            CmpOp::Le => "≤",
            CmpOp::Eq => "=",
            CmpOp::Ge => "≥",
            CmpOp::Gt => ">",
        }
    }
    fn tex(self) -> &'static str {
        match self {
            CmpOp::Lt => "<",
            CmpOp::Le => "\\le",
            CmpOp::Eq => "=",
            CmpOp::Ge => "\\ge",
            CmpOp::Gt => ">",
        }
    }
}

/// A condition on an integer `x`. `Divides(k)` is `k | x` (`x = k·m` for some integer `m`; so
/// the sign of `k` does not matter). The notes write `b | a` only for `b ≠ 0` (Notes §1.1,
/// Definition 1.1.0.5 (p. 7)), so `Atom::parse` rejects `k = 0` and `Divides(0)` holds for no `x`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Atom {
    Divides(i64),
    Even,
    Odd,
    Prime,
    /// `x op c`
    Cmp(CmpOp, i64),
    /// `x² op c`
    SqCmp(CmpOp, i64),
}

fn is_prime(x: i128) -> bool {
    if x < 2 {
        return false;
    }
    if x < 4 {
        return true;
    }
    if x % 2 == 0 {
        return false;
    }
    let mut d: i128 = 3;
    while d * d <= x {
        if x % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

/// Shown when a condition `0 | x` is typed.
pub const ZERO_DIVISOR_MSG: &str =
    "b | a is only written for b ≠ 0 (Notes §1.1, Definition 1.1.0.5 (p. 7))";

impl Atom {
    /// Truth of the atom at `x`.
    pub fn holds(&self, x: i64) -> bool {
        let x = i128::from(x);
        match *self {
            Atom::Divides(k) => {
                let k = i128::from(k);
                if k == 0 {
                    false
                } else {
                    x.rem_euclid(k.abs()) == 0
                }
            }
            Atom::Even => x.rem_euclid(2) == 0,
            Atom::Odd => x.rem_euclid(2) == 1,
            Atom::Prime => is_prime(x),
            Atom::Cmp(op, c) => op.holds(x, i128::from(c)),
            Atom::SqCmp(op, c) => op.holds(x * x, i128::from(c)),
        }
    }

    /// Plain text, e.g. `4 | x`, `x² < 10`.
    pub fn to_text(&self) -> String {
        match *self {
            Atom::Divides(k) => format!("{k} | x"),
            Atom::Even => "x is even".to_string(),
            Atom::Odd => "x is odd".to_string(),
            Atom::Prime => "x is prime".to_string(),
            Atom::Cmp(op, c) => format!("x {} {c}", op.symbol()),
            Atom::SqCmp(op, c) => format!("x² {} {c}", op.symbol()),
        }
    }

    /// KaTeX source.
    pub fn to_tex(&self) -> String {
        match *self {
            Atom::Divides(k) => format!("{k} \\mid x"),
            Atom::Even => "x \\text{ is even}".to_string(),
            Atom::Odd => "x \\text{ is odd}".to_string(),
            Atom::Prime => "x \\text{ is prime}".to_string(),
            Atom::Cmp(op, c) => format!("x {} {c}", op.tex()),
            Atom::SqCmp(op, c) => format!("x^2 {} {c}", op.tex()),
        }
    }

    /// Read `4 | x`, `even`, `odd`, `prime`, `x < 3`, `x >= -2`, `x^2 = 1`, `x² ≤ 10`
    /// (case-insensitive; `|` or `∣`; `<=`/`≤`, `>=`/`≥`, `=`/`==`).
    pub fn parse(text: &str) -> Result<Atom, BuilderError> {
        let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let t = t.to_lowercase();
        let bad = || {
            BuilderError::Parse(format!(
                "Could not read the condition \"{}\". Try 4 | x, even, odd, prime, x < 5 or x^2 = 1.",
                text.chars().take(40).collect::<String>()
            ))
        };
        match t.as_str() {
            "even" | "xiseven" => return Ok(Atom::Even),
            "odd" | "xisodd" => return Ok(Atom::Odd),
            "prime" | "xisprime" => return Ok(Atom::Prime),
            _ => {}
        }
        let num = |s: &str| -> Result<i64, BuilderError> {
            let s = s.replace('−', "-");
            let v: i64 = s.parse().map_err(|_| bad())?;
            if v.unsigned_abs() > MAX_BOUND as u64 {
                return Err(BuilderError::OutOfRange);
            }
            Ok(v)
        };
        if let Some((k, rest)) = t.split_once(['|', '∣']) {
            return if rest == "x" {
                let k = num(k)?;
                if k == 0 {
                    return Err(BuilderError::Parse(ZERO_DIVISOR_MSG.to_string()));
                }
                Ok(Atom::Divides(k))
            } else {
                Err(bad())
            };
        }
        let (square, body) = if let Some(r) = t.strip_prefix("x^2") {
            (true, r)
        } else if let Some(r) = t.strip_prefix("x²") {
            (true, r)
        } else if let Some(r) = t.strip_prefix('x') {
            (false, r)
        } else {
            return Err(bad());
        };
        let (op, rest) = if let Some(r) = body.strip_prefix("<=").or(body.strip_prefix('≤')) {
            (CmpOp::Le, r)
        } else if let Some(r) = body.strip_prefix(">=").or(body.strip_prefix('≥')) {
            (CmpOp::Ge, r)
        } else if let Some(r) = body.strip_prefix("==") {
            (CmpOp::Eq, r)
        } else if let Some(r) = body.strip_prefix('<') {
            (CmpOp::Lt, r)
        } else if let Some(r) = body.strip_prefix('>') {
            (CmpOp::Gt, r)
        } else if let Some(r) = body.strip_prefix('=') {
            (CmpOp::Eq, r)
        } else {
            return Err(bad());
        };
        let c = num(rest)?;
        Ok(if square {
            Atom::SqCmp(op, c)
        } else {
            Atom::Cmp(op, c)
        })
    }
}

/// A predicate: a logic expression whose variables stand for atoms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pred {
    pub atoms: BTreeMap<char, Atom>,
    pub expr: Expr,
}

impl Pred {
    pub fn new(atoms: impl IntoIterator<Item = (char, Atom)>, expr: Expr) -> Pred {
        Pred {
            atoms: atoms.into_iter().collect(),
            expr,
        }
    }

    /// A predicate that is just one atom.
    pub fn atom(a: Atom) -> Pred {
        Pred::new([('A', a)], Expr::Var('A'))
    }

    /// Parse `text` (Logic mode, e.g. `A & ~B`) with the given letter-to-atom bindings.
    pub fn from_text(
        text: &str,
        atoms: impl IntoIterator<Item = (char, Atom)>,
    ) -> Result<Pred, BuilderError> {
        let expr = parse(text, Mode::Logic)?;
        let p = Pred::new(atoms, expr);
        p.check()?;
        Ok(p)
    }

    /// Every variable of the expression must have an atom.
    pub fn check(&self) -> Result<(), BuilderError> {
        for v in super::expr::vars(&self.expr) {
            if !self.atoms.contains_key(&v) {
                return Err(BuilderError::UnknownAtom(v));
            }
        }
        Ok(())
    }

    /// Does `x` satisfy the predicate? (Unbound letters count as false; use `check` first.)
    pub fn holds(&self, x: i64) -> bool {
        let a: Vec<(char, bool)> = self.atoms.iter().map(|(c, at)| (*c, at.holds(x))).collect();
        super::eval::eval(&self.expr, &a)
    }
}

/// Elements of the window satisfying `p`, ascending.
pub fn list(w: &Window, p: &Pred) -> Result<Vec<i64>, BuilderError> {
    p.check()?;
    Ok(w.values()?.into_iter().filter(|x| p.holds(*x)).collect())
}

/// The smallest `x` in the window with `a(x)` and not `b(x)`, if any: a witness that `A ⊈ B` on
/// this window. `None` means `A ⊆ B` *on the window* (not for all integers).
pub fn subset_witness(w: &Window, a: &Pred, b: &Pred) -> Result<Option<i64>, BuilderError> {
    a.check()?;
    b.check()?;
    Ok(w.values()?
        .into_iter()
        .find(|x| a.holds(*x) && !b.holds(*x)))
}

/// Do both predicates list the same elements on the window?
pub fn same_on_window(w: &Window, a: &Pred, b: &Pred) -> Result<bool, BuilderError> {
    Ok(list(w, a)? == list(w, b)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(a: Atom) -> Pred {
        Pred::atom(a)
    }
    fn zw(lo: i64, hi: i64) -> Window {
        Window::Z { lo, hi }
    }

    #[test]
    fn squares_equal_one() {
        let l = list(&zw(-10, 10), &at(Atom::SqCmp(CmpOp::Eq, 1))).unwrap();
        assert_eq!(l, vec![-1, 1]);
    }

    #[test]
    fn multiples_of_four_in_naturals() {
        let l = list(&Window::N { hi: 20 }, &at(Atom::Divides(4))).unwrap();
        assert_eq!(l, vec![0, 4, 8, 12, 16, 20]);
    }

    #[test]
    fn negative_numbers_divisibility() {
        let l = list(&zw(-9, 9), &at(Atom::Divides(3))).unwrap();
        assert_eq!(l, vec![-9, -6, -3, 0, 3, 6, 9]);
        // 0 | x is not a statement: it holds for no x (and the parser refuses to write it).
        assert!(list(&zw(-3, 3), &at(Atom::Divides(0))).unwrap().is_empty());
        assert_eq!(
            list(&zw(-6, 6), &at(Atom::Divides(-3))).unwrap(),
            vec![-6, -3, 0, 3, 6]
        );
        assert_eq!(
            list(&zw(-5, 5), &at(Atom::Odd)).unwrap(),
            vec![-5, -3, -1, 1, 3, 5]
        );
        assert_eq!(list(&zw(-3, 3), &at(Atom::Even)).unwrap(), vec![-2, 0, 2]);
    }

    #[test]
    fn primes() {
        let l = list(&Window::N { hi: 30 }, &at(Atom::Prime)).unwrap();
        assert_eq!(l, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert!(list(&zw(-5, 1), &at(Atom::Prime)).unwrap().is_empty());
    }

    #[test]
    fn proposition_2_1_0_4_sets() {
        // {0,...,5} lies inside {0,...,31}; the reverse fails first at 6.
        let a = at(Atom::Cmp(CmpOp::Le, 5));
        let b = at(Atom::Cmp(CmpOp::Le, 31));
        let w = Window::N { hi: 60 };
        assert_eq!(list(&w, &a).unwrap(), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(subset_witness(&w, &a, &b).unwrap(), None);
        assert_eq!(subset_witness(&w, &b, &a).unwrap(), Some(6));
    }

    #[test]
    fn two_z_not_in_four_z() {
        let a = at(Atom::Divides(2));
        let b = at(Atom::Divides(4));
        assert_eq!(subset_witness(&zw(0, 30), &a, &b).unwrap(), Some(2));
        // Smallest witness first: -10 is even but not a multiple of 4.
        assert_eq!(subset_witness(&zw(-10, 10), &a, &b).unwrap(), Some(-10));
        assert_eq!(subset_witness(&zw(-10, 10), &b, &a).unwrap(), None);
    }

    #[test]
    fn combined_predicates() {
        let atoms = [('A', Atom::Divides(2)), ('B', Atom::Divides(3))];
        let p = Pred::from_text("A & ~B", atoms).unwrap();
        assert_eq!(list(&Window::N { hi: 12 }, &p).unwrap(), vec![2, 4, 8, 10]);
        let q = Pred::from_text("A | B", atoms).unwrap();
        assert_eq!(
            list(&Window::N { hi: 9 }, &q).unwrap(),
            vec![0, 2, 3, 4, 6, 8, 9]
        );
        assert_eq!(
            Pred::from_text("A & C", atoms),
            Err(BuilderError::UnknownAtom('C'))
        );
        assert!(Pred::from_text("A &", atoms).is_err());
    }

    #[test]
    fn x_squared_negative_is_empty() {
        let l = list(&zw(-50, 50), &at(Atom::SqCmp(CmpOp::Lt, 0))).unwrap();
        assert!(l.is_empty());
    }

    #[test]
    fn window_limits() {
        assert_eq!(zw(1, 0).values(), Err(BuilderError::EmptyWindow));
        assert_eq!(
            Window::N { hi: -1 }.values(),
            Err(BuilderError::EmptyWindow)
        );
        assert_eq!(zw(0, 2000).values().unwrap().len(), 2001);
        assert!(matches!(
            zw(0, 2001).values(),
            Err(BuilderError::WindowTooLarge { size: 2002, .. })
        ));
        assert!(matches!(
            Window::N { hi: 5000 }.values(),
            Err(BuilderError::WindowTooLarge { .. })
        ));
        assert_eq!(
            zw(i64::MIN, i64::MAX).values(),
            Err(BuilderError::OutOfRange)
        );
        assert!(zw(-1_000_000_000, -999_999_000).values().is_ok());
        assert!(zw(-1_000_000_000, -999_997_000).values().is_err());
        assert_eq!(zw(0, 1_000_000_001).values(), Err(BuilderError::OutOfRange));
    }

    #[test]
    fn extreme_values_do_not_overflow() {
        assert!(Atom::SqCmp(CmpOp::Gt, i64::MAX).holds(i64::MIN));
        assert!(Atom::Divides(i64::MIN).holds(i64::MIN));
        assert!(Atom::Divides(i64::MIN).holds(0));
        assert!(!Atom::Divides(i64::MAX).holds(1));
        assert!(Atom::Cmp(CmpOp::Lt, i64::MAX).holds(i64::MIN));
        assert!(!Atom::Prime.holds(i64::MIN));
        assert!(Atom::Even.holds(i64::MIN));
        assert!(Atom::Odd.holds(i64::MIN + 1));
        // Window edge at the bound with large squares.
        let l = list(
            &zw(999_999_990, 1_000_000_000),
            &at(Atom::SqCmp(CmpOp::Ge, 1_000_000_000_000_000_000)),
        )
        .unwrap();
        assert_eq!(l, vec![1_000_000_000]);
    }

    #[test]
    fn prime_near_bound() {
        assert!(is_prime(999_999_937));
        assert!(!is_prime(999_999_937 * 3));
        assert!(Atom::Prime.holds(999_999_937));
    }

    #[test]
    fn atom_parsing() {
        assert_eq!(Atom::parse("4 | x"), Ok(Atom::Divides(4)));
        assert_eq!(Atom::parse("4|x"), Ok(Atom::Divides(4)));
        assert_eq!(Atom::parse("-3 | x"), Ok(Atom::Divides(-3)));
        for t in ["0 | x", "0|x", "0 ∣ x", "-0 | x", "−0 | x"] {
            assert_eq!(
                Atom::parse(t),
                Err(BuilderError::Parse(ZERO_DIVISOR_MSG.to_string())),
                "{t}"
            );
        }
        assert_eq!(Atom::parse("Even"), Ok(Atom::Even));
        assert_eq!(Atom::parse("odd"), Ok(Atom::Odd));
        assert_eq!(Atom::parse("prime"), Ok(Atom::Prime));
        assert_eq!(Atom::parse("x <= 5"), Ok(Atom::Cmp(CmpOp::Le, 5)));
        assert_eq!(Atom::parse("x ≥ −2"), Ok(Atom::Cmp(CmpOp::Ge, -2)));
        assert_eq!(Atom::parse("x^2 = 1"), Ok(Atom::SqCmp(CmpOp::Eq, 1)));
        assert_eq!(Atom::parse("x² < 10"), Ok(Atom::SqCmp(CmpOp::Lt, 10)));
        assert_eq!(Atom::parse("x > 0"), Ok(Atom::Cmp(CmpOp::Gt, 0)));
        for bad in [
            "",
            "x",
            "x <",
            "x < y",
            "4 | y",
            "banana",
            "x^3 = 1",
            "x < 99999999999",
            "| x",
            "∅",
        ] {
            assert!(Atom::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn atom_text() {
        assert_eq!(Atom::Divides(4).to_text(), "4 | x");
        assert_eq!(Atom::SqCmp(CmpOp::Le, 9).to_tex(), "x^2 \\le 9");
        assert_eq!(Atom::Cmp(CmpOp::Gt, -1).to_text(), "x > -1");
    }

    #[test]
    fn same_on_window_check() {
        let a = at(Atom::Cmp(CmpOp::Lt, 3));
        let b = at(Atom::Cmp(CmpOp::Le, 2));
        assert!(same_on_window(&zw(-5, 5), &a, &b).unwrap());
        assert!(!same_on_window(&zw(-5, 5), &a, &at(Atom::Cmp(CmpOp::Lt, 2))).unwrap());
    }

    #[test]
    fn brute_force_agrees_with_direct_arithmetic() {
        for k in (-7i64..=7).filter(|k| *k != 0) {
            let l = list(&zw(-40, 40), &at(Atom::Divides(k))).unwrap();
            let direct: Vec<i64> = (-40..=40).filter(|x| x % k == 0).collect();
            assert_eq!(l, direct, "k = {k}");
        }
    }
}
