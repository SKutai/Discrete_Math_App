//! Finite relations as bit matrices (Notes §3.1, pp. 63–64) and parsing of pair lists.

use std::fmt;

/// Largest supported number of elements (labs use at most 8, rule windows at most 12).
pub const MAX_N: usize = 12;

/// Errors of the relations engine. Every fallible engine function returns one instead of panicking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError {
    /// A size larger than [`MAX_N`] was requested; carries the requested size.
    TooLarge(usize),
    /// An element index was outside `0..n`; carries the offending index.
    OutOfRange(usize),
    /// A modulus that is not a positive integer (Notes §3.2, Example 3.2.0.2, p. 68); carries it.
    BadModulus(i64),
    /// An empty or oversized integer window.
    BadWindow,
    /// An exact result does not fit the integer type used.
    Overflow,
    /// Text that is not a list of pairs; carries a short explanation.
    Parse(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::TooLarge(n) => write!(f, "size {n} is larger than the maximum {MAX_N}"),
            EngineError::OutOfRange(i) => write!(f, "index {i} is out of range"),
            EngineError::BadModulus(m) => write!(f, "modulus {m} must be positive"),
            EngineError::BadWindow => write!(f, "bad integer window"),
            EngineError::Overflow => write!(f, "the result is too large"),
            EngineError::Parse(s) => write!(f, "cannot read pairs: {s}"),
        }
    }
}

/// A relation `R ⊆ A×A` on the elements `0..n` (Notes §3.1, p. 63 and Remark 3.1.0.2, p. 64:
/// `(a,b) ∈ R` is written `aRb`). Bit `j` of `rows[i]` is set exactly when `iRj`, so rows are the
/// first coordinate (C21). `n = 0` is allowed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    n: usize,
    rows: Vec<u16>,
}

fn check_size(n: usize) -> Result<(), EngineError> {
    if n > MAX_N {
        Err(EngineError::TooLarge(n))
    } else {
        Ok(())
    }
}

impl Relation {
    /// The empty relation on `n` elements (no pair is related). Errors with `TooLarge` if `n > MAX_N`.
    pub fn empty(n: usize) -> Result<Relation, EngineError> {
        check_size(n)?;
        Ok(Relation {
            n,
            rows: vec![0; n],
        })
    }

    /// The full relation `A×A` on `n` elements (every pair is related). Errors with `TooLarge` if `n > MAX_N`.
    pub fn full(n: usize) -> Result<Relation, EngineError> {
        check_size(n)?;
        let mask = ((1u32 << n) - 1) as u16;
        Ok(Relation {
            n,
            rows: vec![mask; n],
        })
    }

    /// The identity relation `{(a,a)}` ("equal to") on `n` elements. Errors with `TooLarge` if `n > MAX_N`.
    pub fn identity(n: usize) -> Result<Relation, EngineError> {
        check_size(n)?;
        Ok(Relation {
            n,
            rows: (0..n).map(|i| 1u16 << i).collect(),
        })
    }

    /// Builds the relation containing exactly the listed pairs `(a, b)` meaning `aRb`; duplicates are
    /// fine. Errors: `TooLarge` if `n > MAX_N`, `OutOfRange(i)` for the first index `i ≥ n`.
    pub fn from_pairs(n: usize, pairs: &[(usize, usize)]) -> Result<Relation, EngineError> {
        let mut r = Relation::empty(n)?;
        for &(a, b) in pairs {
            if a >= n {
                return Err(EngineError::OutOfRange(a));
            }
            if b >= n {
                return Err(EngineError::OutOfRange(b));
            }
            r.set(a, b, true);
        }
        Ok(r)
    }

    /// Number of elements `n` of the underlying set `A`.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Whether `aRb`, i.e. `(a,b) ∈ R` (Notes §3.1, Remark 3.1.0.2, p. 64). Out-of-range indices give `false`.
    pub fn contains(&self, a: usize, b: usize) -> bool {
        a < self.n && b < self.n && (self.rows[a] >> b) & 1 == 1
    }

    /// Puts `(a,b)` into `R` (`on = true`) or removes it. Out-of-range indices: no effect.
    pub fn set(&mut self, a: usize, b: usize, on: bool) {
        if a < self.n && b < self.n {
            if on {
                self.rows[a] |= 1 << b;
            } else {
                self.rows[a] &= !(1u16 << b);
            }
        }
    }

    /// Flips whether `aRb`. Out-of-range indices: no effect.
    pub fn toggle(&mut self, a: usize, b: usize) {
        if a < self.n && b < self.n {
            self.rows[a] ^= 1 << b;
        }
    }

    /// All pairs `(a,b)` with `aRb`, in lexicographic order.
    pub fn pairs(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for a in 0..self.n {
            for b in 0..self.n {
                if self.contains(a, b) {
                    out.push((a, b));
                }
            }
        }
        out
    }

    /// Number of related pairs `|R|`.
    pub fn len(&self) -> usize {
        self.rows.iter().map(|r| r.count_ones() as usize).sum()
    }

    /// Whether no pair is related.
    pub fn is_empty(&self) -> bool {
        self.rows.iter().all(|&r| r == 0)
    }

    /// The inverse relation `{(b,a) : (a,b) ∈ R}` (extra, not in the notes).
    pub fn inverse(&self) -> Relation {
        let mut out = Relation {
            n: self.n,
            rows: vec![0; self.n],
        };
        for (a, b) in self.pairs() {
            out.set(b, a, true);
        }
        out
    }

    /// The union `R ∪ S` (Notes §2.1, p. 50 for ∪); the result has `n = max(n_R, n_S)`.
    pub fn union(&self, other: &Relation) -> Relation {
        let n = self.n.max(other.n);
        let rows = (0..n)
            .map(|i| {
                self.rows.get(i).copied().unwrap_or(0) | other.rows.get(i).copied().unwrap_or(0)
            })
            .collect();
        Relation { n, rows }
    }

    /// The intersection `R ∩ S`; the result has `n = max(n_R, n_S)`.
    pub fn intersection(&self, other: &Relation) -> Relation {
        let n = self.n.max(other.n);
        let rows = (0..n)
            .map(|i| {
                self.rows.get(i).copied().unwrap_or(0) & other.rows.get(i).copied().unwrap_or(0)
            })
            .collect();
        Relation { n, rows }
    }

    /// Whether `R ⊆ S`, i.e. every pair of `R` is in `S` (Notes §2.1, Definition 2.1.0.7, p. 50); sizes may differ.
    pub fn is_subset(&self, other: &Relation) -> bool {
        self.pairs().into_iter().all(|(a, b)| other.contains(a, b))
    }
}

/// A relation between two different sets `R ⊆ A×B` with `|A| = a`, `|B| = b` elements
/// (Notes §3.1, p. 63, Example 3.1.0.1, pp. 63–64). Only the relation data: the four properties
/// of Definition 3.1.0.5 (p. 65) make sense only for `R ⊆ A×A` (C3), so none are offered here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BiRelation {
    a: usize,
    b: usize,
    rows: Vec<u16>,
}

impl BiRelation {
    /// The empty relation from `a` elements to `b` elements; `TooLarge` if either exceeds [`MAX_N`].
    pub fn new(a: usize, b: usize) -> Result<BiRelation, EngineError> {
        check_size(a)?;
        check_size(b)?;
        Ok(BiRelation {
            a,
            b,
            rows: vec![0; a],
        })
    }

    /// Builds `R ⊆ A×B` from pairs `(x, y)` with `x < a`, `y < b`; duplicates fine.
    /// Errors: `TooLarge`, or `OutOfRange(i)` for the first bad index.
    pub fn from_pairs(
        a: usize,
        b: usize,
        pairs: &[(usize, usize)],
    ) -> Result<BiRelation, EngineError> {
        let mut r = BiRelation::new(a, b)?;
        for &(x, y) in pairs {
            if x >= a {
                return Err(EngineError::OutOfRange(x));
            }
            if y >= b {
                return Err(EngineError::OutOfRange(y));
            }
            r.rows[x] |= 1 << y;
        }
        Ok(r)
    }

    /// Number of elements of `A`.
    pub fn a(&self) -> usize {
        self.a
    }

    /// Number of elements of `B`.
    pub fn b(&self) -> usize {
        self.b
    }

    /// Whether `(x, y) ∈ R` (written `xRy`, Notes §3.1, Remark 3.1.0.2, p. 64). Out of range → `false`.
    pub fn contains(&self, x: usize, y: usize) -> bool {
        x < self.a && y < self.b && (self.rows[x] >> y) & 1 == 1
    }

    /// All pairs `(x, y)` of `R`, in lexicographic order.
    pub fn pairs(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for x in 0..self.a {
            for y in 0..self.b {
                if self.contains(x, y) {
                    out.push((x, y));
                }
            }
        }
        out
    }
}

/// Display names of the elements `0..n`, used to read and show pairs (e.g. `"1"`, `"a"`, `"R"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels(pub Vec<String>);

impl Labels {
    /// The labels `"1", "2", …, "n"` (what the relation editor shows, C21).
    pub fn numbered(n: usize) -> Labels {
        Labels((1..=n).map(|i| i.to_string()).collect())
    }

    /// Index of the label equal to `token` (exact, case-sensitive match), or `None`.
    pub fn index_of(&self, token: &str) -> Option<usize> {
        self.0.iter().position(|l| l == token)
    }
}

fn perr<T>(msg: String) -> Result<T, EngineError> {
    Err(EngineError::Parse(msg))
}

fn token_index(labels: &Labels, tok: &str) -> Result<usize, EngineError> {
    match labels.index_of(tok) {
        Some(i) => Ok(i),
        None => perr(format!("unknown element \"{tok}\"")),
    }
}

fn split_tokens(s: &str) -> Vec<&str> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect()
}

fn pair_from(labels: &Labels, toks: &[&str], what: &str) -> Result<(usize, usize), EngineError> {
    if toks.len() != 2 {
        return perr(format!(
            "expected two elements in \"{what}\", found {}",
            toks.len()
        ));
    }
    Ok((token_index(labels, toks[0])?, token_index(labels, toks[1])?))
}

/// Reads a list of pairs written either as `"(1,2),(2,3)"` (parentheses; separators `,` `;` or
/// spaces between pairs) or as `"1 2; 2 3"` (pairs separated by `;` or line breaks, the two elements
/// separated by a space or comma). Elements are looked up in `labels`; an empty text is the empty
/// list. Anything else is `Err(Parse(..))`; never panics.
pub fn parse_pairs(labels: &Labels, text: &str) -> Result<Vec<(usize, usize)>, EngineError> {
    let mut out = Vec::new();
    if text.contains('(') || text.contains(')') {
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() || c == ',' || c == ';' {
                i += 1;
                continue;
            }
            if c != '(' {
                return perr(format!("expected '(' but found '{c}'"));
            }
            let start = i + 1;
            let mut j = start;
            while j < chars.len() && chars[j] != ')' {
                if chars[j] == '(' || chars[j] == ';' {
                    return perr(format!("unexpected '{}' inside a pair", chars[j]));
                }
                j += 1;
            }
            if j >= chars.len() {
                return perr("missing ')'".to_string());
            }
            let inner: String = chars[start..j].iter().collect();
            out.push(pair_from(labels, &split_tokens(&inner), &inner)?);
            i = j + 1;
        }
    } else {
        for piece in text.split(|c: char| c == ';' || c == '\n') {
            if piece.trim().is_empty() {
                continue;
            }
            out.push(pair_from(labels, &split_tokens(piece), piece.trim())?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(n: usize, p: &[(usize, usize)]) -> Relation {
        Relation::from_pairs(n, p).unwrap()
    }

    #[test]
    fn n_zero() {
        for r in [Relation::empty(0), Relation::full(0), Relation::identity(0)] {
            let r = r.unwrap();
            assert_eq!(r.n(), 0);
            assert_eq!(r.len(), 0);
            assert!(r.is_empty());
            assert!(r.pairs().is_empty());
            assert!(!r.contains(0, 0));
        }
        assert_eq!(
            Relation::from_pairs(0, &[]).unwrap(),
            Relation::empty(0).unwrap()
        );
        assert_eq!(
            Relation::from_pairs(0, &[(0, 0)]),
            Err(EngineError::OutOfRange(0))
        );
        assert_eq!(BiRelation::new(0, 0).unwrap().pairs(), vec![]);
    }

    #[test]
    fn n_one_empty_full_identity() {
        let e = Relation::empty(1).unwrap();
        let f = Relation::full(1).unwrap();
        let i = Relation::identity(1).unwrap();
        assert!(!e.contains(0, 0));
        assert!(f.contains(0, 0));
        assert_eq!(f, i);
        assert_eq!(f.len(), 1);
        assert!(e.is_subset(&f) && !f.is_subset(&e));
    }

    #[test]
    fn constructors_at_max() {
        let f = Relation::full(MAX_N).unwrap();
        assert_eq!(f.len(), MAX_N * MAX_N);
        assert_eq!(Relation::identity(MAX_N).unwrap().len(), MAX_N);
        assert!(f.contains(MAX_N - 1, MAX_N - 1));
        assert!(!f.contains(MAX_N, 0));
        assert_eq!(Relation::empty(MAX_N).unwrap().len(), 0);
    }

    #[test]
    fn too_large() {
        let e = Err(EngineError::TooLarge(MAX_N + 1));
        assert_eq!(Relation::empty(MAX_N + 1), e);
        assert_eq!(Relation::full(MAX_N + 1), e);
        assert_eq!(Relation::identity(MAX_N + 1), e);
        assert_eq!(Relation::from_pairs(MAX_N + 1, &[]), e);
        assert_eq!(
            Relation::empty(usize::MAX),
            Err(EngineError::TooLarge(usize::MAX))
        );
        assert_eq!(
            BiRelation::new(MAX_N + 1, 1),
            Err(EngineError::TooLarge(MAX_N + 1))
        );
        assert_eq!(
            BiRelation::new(1, MAX_N + 1),
            Err(EngineError::TooLarge(MAX_N + 1))
        );
        assert_eq!(
            BiRelation::from_pairs(2, 99, &[]),
            Err(EngineError::TooLarge(99))
        );
    }

    #[test]
    fn out_of_range_indices() {
        let mut r = rel(3, &[(0, 1)]);
        for &(a, b) in &[
            (3, 0),
            (0, 3),
            (3, 3),
            (usize::MAX, 0),
            (0, usize::MAX),
            (usize::MAX, usize::MAX),
        ] {
            assert!(!r.contains(a, b));
            let before = r.clone();
            r.set(a, b, true);
            assert_eq!(r, before);
            r.toggle(a, b);
            assert_eq!(r, before);
            r.set(a, b, false);
            assert_eq!(r, before);
        }
        assert_eq!(
            Relation::from_pairs(3, &[(0, 3)]),
            Err(EngineError::OutOfRange(3))
        );
        assert_eq!(
            Relation::from_pairs(3, &[(5, 0)]),
            Err(EngineError::OutOfRange(5))
        );
        assert_eq!(
            Relation::from_pairs(3, &[(1, usize::MAX)]),
            Err(EngineError::OutOfRange(usize::MAX))
        );
    }

    #[test]
    fn set_toggle_and_pairs_order() {
        let mut r = Relation::empty(3).unwrap();
        r.set(2, 1, true);
        r.set(0, 2, true);
        r.toggle(1, 1);
        r.toggle(0, 0);
        r.toggle(0, 0);
        assert_eq!(r.pairs(), vec![(0, 2), (1, 1), (2, 1)]);
        assert_eq!(r.len(), 3);
        r.set(0, 2, false);
        r.set(0, 2, false);
        assert_eq!(r.pairs(), vec![(1, 1), (2, 1)]);
        assert!(!r.is_empty());
    }

    #[test]
    fn from_pairs_tolerates_duplicates() {
        let r = rel(3, &[(1, 2), (0, 0), (1, 2), (0, 0), (1, 2)]);
        assert_eq!(r.pairs(), vec![(0, 0), (1, 2)]);
        assert_eq!(r, rel(3, &[(0, 0), (1, 2)]));
    }

    #[test]
    fn inverse_union_intersection_subset() {
        let r = rel(3, &[(0, 1), (1, 2), (2, 2)]);
        let inv = r.inverse();
        assert_eq!(inv.pairs(), vec![(1, 0), (2, 1), (2, 2)]);
        assert_eq!(inv.inverse(), r);
        let s = rel(2, &[(0, 1), (1, 0)]);
        let u = r.union(&s);
        assert_eq!(u.n(), 3);
        assert_eq!(u.pairs(), vec![(0, 1), (1, 0), (1, 2), (2, 2)]);
        let i = r.intersection(&s);
        assert_eq!(i.n(), 3);
        assert_eq!(i.pairs(), vec![(0, 1)]);
        assert_eq!(s.union(&r), u);
        assert_eq!(s.intersection(&r), i);
        assert!(i.is_subset(&r) && i.is_subset(&s));
        assert!(!s.is_subset(&r));
        assert!(r.is_subset(&u) && s.is_subset(&u));
        // different sizes: the smaller relation is a subset of the larger one's extension
        assert!(Relation::empty(0).unwrap().is_subset(&r));
        assert!(!r.is_subset(&Relation::empty(0).unwrap()));
        assert_eq!(
            Relation::empty(0)
                .unwrap()
                .union(&Relation::empty(2).unwrap())
                .n(),
            2
        );
    }

    #[test]
    fn bi_relation_basics() {
        let r = BiRelation::from_pairs(2, 4, &[(1, 3), (0, 0), (1, 3)]).unwrap();
        assert_eq!((r.a(), r.b()), (2, 4));
        assert_eq!(r.pairs(), vec![(0, 0), (1, 3)]);
        assert!(r.contains(1, 3));
        assert!(!r.contains(2, 0) && !r.contains(0, 4) && !r.contains(usize::MAX, usize::MAX));
        assert_eq!(
            BiRelation::from_pairs(2, 4, &[(2, 0)]),
            Err(EngineError::OutOfRange(2))
        );
        assert_eq!(
            BiRelation::from_pairs(2, 4, &[(0, 4)]),
            Err(EngineError::OutOfRange(4))
        );
    }

    #[test]
    fn labels() {
        let l = Labels::numbered(3);
        assert_eq!(l.0, vec!["1", "2", "3"]);
        assert_eq!(l.index_of("2"), Some(1));
        assert_eq!(l.index_of("4"), None);
        assert_eq!(Labels::numbered(0).0.len(), 0);
    }

    #[test]
    fn parse_accepts_formats() {
        let l = Labels::numbered(4);
        let want = vec![(0, 1), (1, 2)];
        assert_eq!(parse_pairs(&l, "(1,2),(2,3)").unwrap(), want);
        assert_eq!(parse_pairs(&l, "1 2; 2 3").unwrap(), want);
        assert_eq!(
            parse_pairs(&l, "  (  1 ,  2 )  ,   ( 2,3 )  ").unwrap(),
            want
        );
        assert_eq!(parse_pairs(&l, "(1, 2); (2, 3);").unwrap(), want);
        assert_eq!(parse_pairs(&l, "(1 2) (2 3)").unwrap(), want);
        assert_eq!(parse_pairs(&l, "1,2;2,3").unwrap(), want);
        assert_eq!(parse_pairs(&l, "1 2\n2 3\n").unwrap(), want);
        assert_eq!(parse_pairs(&l, "  1   2  ;;  2    3 ; ").unwrap(), want);
        assert_eq!(
            parse_pairs(&l, "(1,2),(1,2)").unwrap(),
            vec![(0, 1), (0, 1)]
        );
        assert_eq!(parse_pairs(&l, "").unwrap(), vec![]);
        assert_eq!(parse_pairs(&l, "   \n ").unwrap(), vec![]);
        assert_eq!(parse_pairs(&l, ";").unwrap(), vec![]);
        assert_eq!(parse_pairs(&l, "(4,4)").unwrap(), vec![(3, 3)]);
    }

    #[test]
    fn parse_with_letter_labels() {
        let l = Labels(vec!["a".into(), "b".into(), "R".into()]);
        assert_eq!(
            parse_pairs(&l, "(a,b), (b, R)").unwrap(),
            vec![(0, 1), (1, 2)]
        );
        assert_eq!(parse_pairs(&l, "R a; b b").unwrap(), vec![(2, 0), (1, 1)]);
        assert!(matches!(
            parse_pairs(&l, "(A,b)"),
            Err(EngineError::Parse(_))
        ));
        assert!(matches!(parse_pairs(&l, "1 2"), Err(EngineError::Parse(_))));
        let multi = Labels(vec!["red".into(), "x1".into()]);
        assert_eq!(
            parse_pairs(&multi, "red x1; x1 red").unwrap(),
            vec![(0, 1), (1, 0)]
        );
    }

    const BAD: &[&str] = &[
        "(",
        ")",
        "()",
        "(,)",
        "(1)",
        "(1,2",
        "1,2)",
        "(1,2,3)",
        "((1,2))",
        "(1,2)x",
        "x(1,2)",
        "(1;2)",
        "(1,2;2,3)",
        "1",
        "1 2 3",
        "1;2",
        "1 2 ; 3",
        "1,2,2,3",
        "x y",
        "(1,x)",
        "(x,1)",
        "0 1",
        "5 1",
        "(1,5)",
        "-1 2",
        "1.0 2",
        "😀",
        "(😀,1)",
        "1 😀",
        "é è",
        "\u{0}",
        "(\u{0},\u{0})",
        "a b",
        "(1,2)(",
        "((",
        "))",
        ")(",
        "1 2 )",
        "( 1 2 3 )",
        "(1,2),,(",
        "{(1,2)}",
        "[1,2]",
        "1->2",
        "1 2 ,, 3",
        "\t",
        "(1,2)\n(3",
        "∅",
        "(1,2)),",
    ];

    #[test]
    fn parse_rejects_garbage() {
        let l = Labels::numbered(4);
        for s in BAD {
            if s.trim().is_empty() {
                continue;
            }
            assert!(
                matches!(parse_pairs(&l, s), Err(EngineError::Parse(_))),
                "should reject {s:?}"
            );
        }
        assert!(BAD.len() >= 36);
    }

    #[test]
    fn parse_with_empty_labels_never_panics() {
        let l = Labels(vec![]);
        for s in BAD {
            let _ = parse_pairs(&l, s);
        }
        assert_eq!(parse_pairs(&l, "").unwrap(), vec![]);
        assert!(parse_pairs(&l, "1 2").is_err());
    }

    #[test]
    fn parse_fuzz_never_panics() {
        let alphabet: Vec<char> = "()12;, \n\tab-é😀\u{0}".chars().collect();
        let mut x: u64 = 0x2545F4914F6CDD1D;
        let l = Labels::numbered(3);
        for _ in 0..5000 {
            let len = {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x % 14) as usize
            };
            let mut s = String::new();
            for _ in 0..len {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                s.push(alphabet[(x % alphabet.len() as u64) as usize]);
            }
            if let Ok(p) = parse_pairs(&l, &s) {
                assert!(p.iter().all(|&(a, b)| a < 3 && b < 3));
            }
        }
    }

    #[test]
    fn parse_then_build() {
        let l = Labels::numbered(3);
        let p = parse_pairs(&l, "(1,2),(2,3)").unwrap();
        assert_eq!(
            Relation::from_pairs(3, &p).unwrap().pairs(),
            vec![(0, 1), (1, 2)]
        );
    }

    #[test]
    fn error_display() {
        assert!(EngineError::TooLarge(13).to_string().contains("13"));
        assert!(EngineError::Parse("x".into()).to_string().contains('x'));
        for e in [
            EngineError::OutOfRange(1),
            EngineError::BadModulus(0),
            EngineError::BadWindow,
            EngineError::Overflow,
        ] {
            assert!(!e.to_string().is_empty());
        }
    }

    // ================= adversarial tests (independent review) =================
    struct Xs(u64);
    impl Xs {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn below(&mut self, m: usize) -> usize {
            (self.next() % m as u64) as usize
        }
    }

    #[test]
    fn adv_sizes_at_the_boundary() {
        for n in [0usize, 1, 2, MAX_N - 1, MAX_N] {
            assert!(
                Relation::empty(n).is_ok()
                    && Relation::full(n).is_ok()
                    && Relation::identity(n).is_ok()
            );
            assert_eq!(Relation::full(n).unwrap().len(), n * n);
            assert_eq!(Relation::identity(n).unwrap().len(), n);
        }
        for n in [MAX_N + 1, MAX_N + 2, 16, 17, 32, 64, 1 << 20, usize::MAX] {
            let e = Err(EngineError::TooLarge(n));
            assert_eq!(Relation::empty(n), e);
            assert_eq!(Relation::full(n), e);
            assert_eq!(Relation::identity(n), e);
            assert_eq!(Relation::from_pairs(n, &[]), e);
            assert_eq!(BiRelation::new(n, 0).err(), Some(EngineError::TooLarge(n)));
            assert_eq!(BiRelation::new(0, n).err(), Some(EngineError::TooLarge(n)));
            assert_eq!(
                BiRelation::from_pairs(n, n, &[]).err(),
                Some(EngineError::TooLarge(n))
            );
        }
        // the largest legal relation: every corner pair can be set and read back
        let mut r = Relation::empty(MAX_N).unwrap();
        for &(a, b) in &[
            (0, 0),
            (0, MAX_N - 1),
            (MAX_N - 1, 0),
            (MAX_N - 1, MAX_N - 1),
        ] {
            r.set(a, b, true);
            assert!(r.contains(a, b));
        }
        assert_eq!(r.len(), 4);
        assert_eq!(
            Relation::from_pairs(MAX_N, &[(MAX_N, 0)]),
            Err(EngineError::OutOfRange(MAX_N))
        );
        assert_eq!(
            Relation::from_pairs(MAX_N, &[(0, MAX_N)]),
            Err(EngineError::OutOfRange(MAX_N))
        );
        assert!(BiRelation::new(MAX_N, MAX_N).is_ok());
        let full = BiRelation::from_pairs(MAX_N, MAX_N, &[(MAX_N - 1, MAX_N - 1)]).unwrap();
        assert_eq!(full.pairs(), vec![(MAX_N - 1, MAX_N - 1)]);
        assert!(!full.contains(MAX_N, MAX_N - 1) && !full.contains(MAX_N - 1, MAX_N));
        assert_eq!(BiRelation::new(0, MAX_N).unwrap().pairs(), vec![]);
        assert_eq!(
            BiRelation::from_pairs(0, 5, &[(0, 0)]),
            Err(EngineError::OutOfRange(0))
        );
        assert_eq!(
            BiRelation::from_pairs(5, 0, &[(0, 0)]),
            Err(EngineError::OutOfRange(0))
        );
    }

    /// Random operations against a plain `Vec<Vec<bool>>` model, including out-of-range indices.
    #[test]
    fn adv_relation_vs_bool_matrix_model() {
        let mut x = Xs(0xDEADBEEFCAFEF00D);
        for n in 0..=MAX_N {
            let mut r = Relation::empty(n).unwrap();
            let mut m = vec![vec![false; n]; n];
            for step in 0..400 {
                let (a, b) = match step % 5 {
                    0 => (x.below(n + 3), x.below(n + 3)),
                    1 => (usize::MAX - x.below(2), x.below(n + 1)),
                    _ => (x.below(n.max(1)), x.below(n.max(1))),
                };
                let inside = a < n && b < n;
                match x.below(3) {
                    0 => {
                        let on = x.below(2) == 0;
                        r.set(a, b, on);
                        if inside {
                            m[a][b] = on;
                        }
                    }
                    1 => {
                        r.toggle(a, b);
                        if inside {
                            m[a][b] = !m[a][b];
                        }
                    }
                    _ => {}
                }
                assert_eq!(r.contains(a, b), inside && m[a][b]);
            }
            let mut want = Vec::new();
            for a in 0..n {
                for b in 0..n {
                    assert_eq!(r.contains(a, b), m[a][b]);
                    if m[a][b] {
                        want.push((a, b));
                    }
                }
            }
            assert_eq!(r.pairs(), want);
            assert_eq!(r.len(), want.len());
            assert_eq!(r.is_empty(), want.is_empty());
            assert_eq!(Relation::from_pairs(n, &want).unwrap(), r);
            // inverse
            let inv = r.inverse();
            assert_eq!(inv.len(), r.len());
            for a in 0..n {
                for b in 0..n {
                    assert_eq!(inv.contains(a, b), m[b][a]);
                }
            }
            // set/toggle never leak bits beyond n: equality with a rebuilt relation
            let mut s = r.clone();
            for a in 0..n + 2 {
                for b in 0..n + 2 {
                    s.set(a, b, a < n && b < n && m[a][b]);
                }
            }
            assert_eq!(s, r);
        }
    }

    #[test]
    fn adv_set_ops_with_mixed_sizes() {
        let mut x = Xs(0x1234_5678_9ABC_DEF1);
        for _ in 0..300 {
            let (n1, n2) = (x.below(MAX_N + 1), x.below(MAX_N + 1));
            let mut p = Vec::new();
            for _ in 0..x.below(30) {
                if n1 > 0 {
                    p.push((x.below(n1), x.below(n1)));
                }
            }
            let mut q = Vec::new();
            for _ in 0..x.below(30) {
                if n2 > 0 {
                    q.push((x.below(n2), x.below(n2)));
                }
            }
            let (r, s) = (rel(n1, &p), rel(n2, &q));
            let (u, i) = (r.union(&s), r.intersection(&s));
            assert_eq!((u.n(), i.n()), (n1.max(n2), n1.max(n2)));
            for a in 0..MAX_N + 2 {
                for b in 0..MAX_N + 2 {
                    assert_eq!(u.contains(a, b), r.contains(a, b) || s.contains(a, b));
                    assert_eq!(i.contains(a, b), r.contains(a, b) && s.contains(a, b));
                }
            }
            let brute_subset = r.pairs().iter().all(|&(a, b)| s.contains(a, b));
            assert_eq!(r.is_subset(&s), brute_subset);
            assert!(r.is_subset(&u) && s.is_subset(&u) && i.is_subset(&r) && i.is_subset(&s));
            assert!(r.is_subset(&r));
        }
    }

    fn show(labels: &Labels, a: usize, b: usize) -> (String, String) {
        (labels.0[a].clone(), labels.0[b].clone())
    }

    #[test]
    fn adv_parse_round_trips_in_both_formats() {
        let mut x = Xs(0x0F0F_1234_5555_AAAA);
        let label_sets = [
            Labels::numbered(MAX_N),
            Labels(
                (0..MAX_N)
                    .map(|i| ((b'a' + i as u8) as char).to_string())
                    .collect(),
            ),
            Labels(vec!["é".into(), "😀".into(), "x_1".into(), "R".into()]),
        ];
        for labels in &label_sets {
            let k = labels.0.len();
            for _ in 0..300 {
                let pairs: Vec<(usize, usize)> =
                    (0..x.below(8)).map(|_| (x.below(k), x.below(k))).collect();
                let paren: Vec<String> = pairs
                    .iter()
                    .map(|&(a, b)| {
                        let (s, t) = show(labels, a, b);
                        format!("({s},{t})")
                    })
                    .collect();
                assert_eq!(parse_pairs(labels, &paren.join(",")).unwrap(), pairs);
                assert_eq!(parse_pairs(labels, &paren.join(" ; ")).unwrap(), pairs);
                let plain: Vec<String> = pairs
                    .iter()
                    .map(|&(a, b)| {
                        let (s, t) = show(labels, a, b);
                        format!("{s} {t}")
                    })
                    .collect();
                assert_eq!(parse_pairs(labels, &plain.join(";")).unwrap(), pairs);
                assert_eq!(parse_pairs(labels, &plain.join("\n")).unwrap(), pairs);
            }
        }
    }

    #[test]
    fn adv_parse_fuzz_structural() {
        let mut x = Xs(0xABCDEF0123456789);
        let pieces = [
            "(", ")", ",", ";", " ", "\n", "\r\n", "\t", "1", "2", "3", "10", "a", "é", "😀",
            "\u{0}", "\u{feff}", "-", "((", "))", "()", "(1,2)", "1 2", "12",
        ];
        for nl in [0usize, 1, 3, 12] {
            let l = Labels::numbered(nl);
            for _ in 0..4000 {
                let mut s = String::new();
                for _ in 0..x.below(12) {
                    s.push_str(pieces[x.below(pieces.len())]);
                }
                if let Ok(p) = parse_pairs(&l, &s) {
                    assert!(p.iter().all(|&(a, b)| a < nl && b < nl), "{s:?}");
                    // anything accepted must rebuild into a relation of that size
                    assert!(Relation::from_pairs(nl, &p).is_ok());
                }
            }
        }
        // empty labels accept only the empty list
        assert_eq!(parse_pairs(&Labels(vec![]), "").unwrap(), vec![]);
        // a label that cannot be tokenised is simply unknown, never a panic
        let odd = Labels(vec!["".into(), "a b".into(), "(".into(), ",".into()]);
        for s in ["", "( )", "( ( ,", "a b a b", "(a b, a b)", ", ,", "()"] {
            let _ = parse_pairs(&odd, s);
        }
        // very long inputs
        let long = "(1,2),".repeat(50_000);
        assert_eq!(
            parse_pairs(&Labels::numbered(2), &long).unwrap().len(),
            50_000
        );
        let junk = "(".repeat(100_000);
        assert!(parse_pairs(&Labels::numbered(2), &junk).is_err());
        let junk2 = "1 ".repeat(100_000);
        assert!(parse_pairs(&Labels::numbered(2), &junk2).is_err());
        // duplicate labels resolve to the first one
        let dup = Labels(vec!["a".into(), "a".into()]);
        assert_eq!(parse_pairs(&dup, "a a").unwrap(), vec![(0, 0)]);
    }

    #[test]
    fn adv_error_display_never_empty() {
        for e in [
            EngineError::TooLarge(usize::MAX),
            EngineError::OutOfRange(usize::MAX),
            EngineError::BadModulus(i64::MIN),
            EngineError::Parse(String::new()),
        ] {
            assert!(!e.to_string().is_empty());
        }
    }
}
