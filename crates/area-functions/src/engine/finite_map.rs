//! Finite relations and functions for the arrow-diagram lab (`fn-arrow`).
//!
//! Elements are indices `0..n`; text labels are display only. Everything here is
//! pure, total and panic-free on arbitrary input: user data is never used to
//! index unchecked and never unwrapped.
//!
//! Conventions follow Notes §5.1: a function is a total, well-defined relation
//! (Def 5.1.0.1, p. 105); domain and codomain are part of the data (p. 106).

/// Largest allowed size of the domain or the codomain.
pub const MAX_SET: usize = 8;
/// Largest number of distinct arrows.
pub const MAX_PAIRS: usize = 64;
/// Largest number of characters in one text field.
pub const MAX_INPUT: usize = 2000;

/// A relation from `{0..dom}` to `{0..cod}`, given by its arrows `(a, b)`.
/// Duplicate arrows are ignored. Notes §3.1 (relations as subsets of a product, p. 63).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rel {
    pub dom: usize,
    pub cod: usize,
    pub pairs: Vec<(usize, usize)>,
}

/// A function `f: A -> B` with `A = {0..len}`, `B = {0..cod}`; `values[a] = f(a)`.
/// Fields are private so every value is guaranteed `< cod`.
/// Notes §5.1, Def 5.1.0.1 (p. 105).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnTable {
    cod: usize,
    values: Vec<usize>,
}

impl FnTable {
    /// Validating constructor: `None` if `cod > MAX_SET`, more than `MAX_SET`
    /// inputs, or some value is not below `cod`.
    pub fn new(cod: usize, values: Vec<usize>) -> Option<FnTable> {
        if cod > MAX_SET || values.len() > MAX_SET || values.iter().any(|&v| v >= cod) {
            return None;
        }
        Some(FnTable { cod, values })
    }
    /// Size of the domain.
    pub fn dom(&self) -> usize {
        self.values.len()
    }
    /// Size of the codomain.
    pub fn cod(&self) -> usize {
        self.cod
    }
    /// `values()[a]` is `f(a)`.
    pub fn values(&self) -> &[usize] {
        &self.values
    }
}

/// The three text fields of the lab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    A,
    B,
    Pairs,
}

impl Field {
    fn name(self) -> &'static str {
        match self {
            Field::A => "the domain A",
            Field::B => "the codomain B",
            Field::Pairs => "the arrows",
        }
    }
}

/// Why some text or relation was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputError {
    BadToken { field: Field, token: String },
    Duplicate(String),
    TooLong(Field),
    TooMany { field: Field, max: usize },
    NotInDomain(String),
    NotInCodomain(String),
    OutOfRange,
}

impl InputError {
    /// User-facing message (plain text).
    pub fn message(&self) -> String {
        match self {
            InputError::BadToken { field, token } => {
                let shown: String = token.chars().take(20).collect();
                if *field == Field::Pairs {
                    return format!(
                        "\"{}\" is not a valid arrow: write 1->a or (1, a), with names of 1 to 6 characters: letters, digits or _, optionally with a leading minus.",
                        shown
                    );
                }
                format!(
                    "\"{}\" is not allowed in {}: use 1 to 6 characters per name: letters, digits or _, optionally with a leading minus (as in -1).",
                    shown,
                    field.name()
                )
            }
            InputError::Duplicate(t) => format!("{} is listed twice.", t),
            InputError::TooLong(_) => format!("At most {} characters.", MAX_INPUT),
            InputError::TooMany { field, max } => match field {
                Field::Pairs => format!("At most {} arrows.", max),
                _ => format!("At most {} elements.", max),
            },
            InputError::NotInDomain(t) => format!("{} is not in the domain A.", t),
            InputError::NotInCodomain(t) => format!("{} is not in the codomain B.", t),
            InputError::OutOfRange => {
                "An arrow points to an element that does not exist.".to_string()
            }
        }
    }
}

fn valid_token(t: &str) -> bool {
    let n = t.chars().count();
    if !(1..=6).contains(&n) {
        return false;
    }
    let body = t.strip_prefix('-').unwrap_or(t);
    !body.is_empty() && body.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Read the Unicode minus sign U+2212 as an ASCII hyphen-minus.
fn norm_minus(s: &str) -> String {
    s.replace('\u{2212}', "-")
}

/// Parse a set written like `1, 2, 3` (outer braces optional; blank or `{}` is the empty set;
/// empty items are ignored). Names are 1 to 6 characters from `[A-Za-z0-9_]` with an optional leading `-` (or Unicode minus,
/// read as `-`), all different.
pub fn parse_labels(s: &str, field: Field) -> Result<Vec<String>, InputError> {
    if s.chars().count() > MAX_INPUT {
        return Err(InputError::TooLong(field));
    }
    let normalised = norm_minus(s);
    let mut body = normalised.trim();
    if let Some(rest) = body.strip_prefix('{') {
        if let Some(inner) = rest.strip_suffix('}') {
            body = inner;
        }
    }
    let mut out: Vec<String> = Vec::new();
    for raw in body.split(',') {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if !valid_token(t) {
            return Err(InputError::BadToken {
                field,
                token: t.to_string(),
            });
        }
        if out.iter().any(|x| x == t) {
            return Err(InputError::Duplicate(t.to_string()));
        }
        if out.len() >= MAX_SET {
            return Err(InputError::TooMany {
                field,
                max: MAX_SET,
            });
        }
        out.push(t.to_string());
    }
    Ok(out)
}

/// Turn `s` into a list of items with every `->` glued to its neighbours
/// (so `1 -> a` and `1->a` read the same).
fn normalize_arrows(s: &str) -> Vec<char> {
    let cs: Vec<char> = s.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(cs.len());
    let mut i = 0;
    while i < cs.len() {
        let is_arrow = cs[i] == '-' && cs.get(i + 1) == Some(&'>');
        if is_arrow {
            while out.last().is_some_and(|c| c.is_whitespace()) {
                out.pop();
            }
            out.push('-');
            out.push('>');
            i += 2;
            while cs.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

/// Parse arrows like `1->a, (2,b) 3->a` against the labels of A and B.
/// Items are separated by commas or whitespace; repeated arrows are kept once.
pub fn parse_pairs(s: &str, a: &[String], b: &[String]) -> Result<Vec<(usize, usize)>, InputError> {
    if s.chars().count() > MAX_INPUT {
        return Err(InputError::TooLong(Field::Pairs));
    }
    let cs = normalize_arrows(&norm_minus(s));
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == ',' || c.is_whitespace() {
            i += 1;
            continue;
        }
        let (left, right, item): (String, String, String);
        if c == '(' {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != ')' {
                j += 1;
            }
            let inner: String = cs[i + 1..j.min(cs.len())].iter().collect();
            item = cs[i..(j + 1).min(cs.len())].iter().collect();
            let closed = j < cs.len();
            i = j + 1;
            let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
            if !closed || parts.len() != 2 {
                return Err(InputError::BadToken {
                    field: Field::Pairs,
                    token: item,
                });
            }
            left = parts[0].to_string();
            right = parts[1].to_string();
        } else {
            let mut j = i;
            while j < cs.len() && cs[j] != ',' && !cs[j].is_whitespace() {
                j += 1;
            }
            item = cs[i..j].iter().collect();
            i = j;
            match item.split_once("->") {
                Some((l, r)) => {
                    left = l.to_string();
                    right = r.to_string();
                }
                None => {
                    return Err(InputError::BadToken {
                        field: Field::Pairs,
                        token: item,
                    })
                }
            }
        }
        if left.is_empty() || right.is_empty() || right.contains("->") {
            return Err(InputError::BadToken {
                field: Field::Pairs,
                token: item,
            });
        }
        if !valid_token(&left) || !valid_token(&right) {
            let bad = if valid_token(&left) { right } else { left };
            return Err(InputError::BadToken {
                field: Field::Pairs,
                token: bad,
            });
        }
        let ai = a
            .iter()
            .position(|x| *x == left)
            .ok_or(InputError::NotInDomain(left))?;
        let bi = b
            .iter()
            .position(|x| *x == right)
            .ok_or(InputError::NotInCodomain(right))?;
        if !out.contains(&(ai, bi)) {
            if out.len() >= MAX_PAIRS {
                return Err(InputError::TooMany {
                    field: Field::Pairs,
                    max: MAX_PAIRS,
                });
            }
            out.push((ai, bi));
        }
    }
    Ok(out)
}

/// Result of testing a relation against Def 5.1.0.1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FnVerdict {
    /// Total and well-defined.
    Function(FnTable),
    /// `no_output`: inputs with no arrow (totality fails). `many_outputs`: inputs with at least
    /// two arrows, with their sorted outputs (well-definedness fails). Both sorted by input.
    NotFunction {
        no_output: Vec<usize>,
        many_outputs: Vec<(usize, Vec<usize>)>,
    },
}

/// Decide whether `r` is a function, naming every offending input.
/// Notes §5.1, Def 5.1.0.1 (p. 105): total (each input has an arrow) and
/// well-defined (no input has two different outputs).
pub fn check_function(r: &Rel) -> Result<FnVerdict, InputError> {
    if r.dom > MAX_SET {
        return Err(InputError::TooMany {
            field: Field::A,
            max: MAX_SET,
        });
    }
    if r.cod > MAX_SET {
        return Err(InputError::TooMany {
            field: Field::B,
            max: MAX_SET,
        });
    }
    let mut hit = [[false; MAX_SET]; MAX_SET];
    for &(a, b) in &r.pairs {
        if a >= r.dom || b >= r.cod {
            return Err(InputError::OutOfRange);
        }
        if let Some(cell) = hit.get_mut(a).and_then(|row| row.get_mut(b)) {
            *cell = true;
        }
    }
    let mut no_output = Vec::new();
    let mut many_outputs = Vec::new();
    let mut values = Vec::new();
    for (a, row) in hit.iter().enumerate().take(r.dom) {
        let outs: Vec<usize> = row
            .iter()
            .enumerate()
            .take(r.cod)
            .filter(|(_, &h)| h)
            .map(|(b, _)| b)
            .collect();
        match outs.as_slice() {
            [] => no_output.push(a),
            [b] => values.push(*b),
            _ => many_outputs.push((a, outs)),
        }
    }
    if no_output.is_empty() && many_outputs.is_empty() {
        return match FnTable::new(r.cod, values) {
            Some(f) => Ok(FnVerdict::Function(f)),
            None => Err(InputError::OutOfRange),
        };
    }
    Ok(FnVerdict::NotFunction {
        no_output,
        many_outputs,
    })
}

/// `Im f = {b in B : some a has f(a) = b}`, sorted. Notes §5.1, Def 5.1.0.5 (p. 106).
pub fn image(f: &FnTable) -> Vec<usize> {
    let mut hit = [false; MAX_SET];
    for &v in f.values() {
        if let Some(h) = hit.get_mut(v) {
            *h = true;
        }
    }
    hit.iter()
        .enumerate()
        .take(f.cod())
        .filter(|(_, &h)| h)
        .map(|(b, _)| b)
        .collect()
}

/// Lexicographically first `(a1, a2, b)` with `a1 < a2` and `f(a1) = f(a2) = b`, if any.
/// Such a triple is the witness that `f` is not injective (Notes §5.1, Def 5.1.0.7, p. 106).
pub fn collision(f: &FnTable) -> Option<(usize, usize, usize)> {
    let v = f.values();
    for (a1, &b1) in v.iter().enumerate() {
        for (a2, &b2) in v.iter().enumerate().skip(a1 + 1) {
            if b1 == b2 {
                return Some((a1, a2, b1));
            }
        }
    }
    None
}

/// `B - Im f`, sorted: the elements of the codomain not hit. A nonempty list is the
/// witness that `f` is not surjective (Notes §5.1, Def 5.1.0.7, p. 106).
pub fn missed(f: &FnTable) -> Vec<usize> {
    let im = image(f);
    (0..f.cod()).filter(|b| !im.contains(b)).collect()
}

/// For each `b` in `B`, the least `a` with `f(a) = b` (`None` if `b` is missed).
pub fn preimage_choice(f: &FnTable) -> Vec<Option<usize>> {
    let mut out = vec![None; f.cod()];
    for (a, &b) in f.values().iter().enumerate() {
        if let Some(slot) = out.get_mut(b) {
            if slot.is_none() {
                *slot = Some(a);
            }
        }
    }
    out
}

/// Injective / surjective / bijective with witnesses. Notes §5.1, Def 5.1.0.7 (p. 106).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classification {
    /// `None` exactly when `f` is injective (1-1).
    pub collision: Option<(usize, usize, usize)>,
    /// Empty exactly when `f` is surjective (onto).
    pub missed: Vec<usize>,
    /// Injective and surjective.
    pub bijective: bool,
}

/// Classify `f`.
pub fn classify(f: &FnTable) -> Classification {
    let collision = collision(f);
    let missed = missed(f);
    let bijective = collision.is_none() && missed.is_empty();
    Classification {
        collision,
        missed,
        bijective,
    }
}

/// The inverse of an injective `f`, as pairs `(b, a)` sorted by `b`, defined on `Im f`
/// (Notes §5.1, Definition 5.1.0.10 and Proposition 5.1.0.11 (p. 108)). If `f` is not injective, the
/// collision that prevents it is returned instead.
pub fn inverse_on_image(f: &FnTable) -> Result<Vec<(usize, usize)>, (usize, usize, usize)> {
    if let Some(c) = collision(f) {
        return Err(c);
    }
    Ok(preimage_choice(f)
        .iter()
        .enumerate()
        .filter_map(|(b, a)| a.map(|a| (b, a)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }
    fn f(cod: usize, v: &[usize]) -> FnTable {
        FnTable::new(cod, v.to_vec()).unwrap()
    }

    #[test]
    fn negative_names() {
        let a = parse_labels("0, -1, 1", Field::A).unwrap();
        assert_eq!(a, s(&["0", "-1", "1"]));
        assert_eq!(
            parse_labels("\u{2212}1, 2", Field::A).unwrap(),
            s(&["-1", "2"])
        );
        assert_eq!(parse_labels("{-12345}", Field::A).unwrap(), s(&["-12345"]));
        // the minus counts towards the length of 6
        assert!(parse_labels("-123456", Field::A).is_err());
        for bad in ["-", "--1", "1-", "-a-", "- 1", "\u{2212}"] {
            assert!(parse_labels(bad, Field::A).is_err(), "{bad}");
        }
        let b = s(&["a", "b"]);
        assert_eq!(parse_pairs("-1->a", &a, &b), Ok(vec![(1, 0)]));
        assert_eq!(parse_pairs("(-1, a)", &a, &b), Ok(vec![(1, 0)]));
        assert_eq!(
            parse_pairs("\u{2212}1 -> b, 0->a", &a, &b),
            Ok(vec![(1, 1), (0, 0)])
        );
        let c = s(&["-1", "x"]);
        assert_eq!(
            parse_pairs("0->-1, 1 -> x", &a, &c),
            Ok(vec![(0, 0), (2, 1)])
        );
        assert_eq!(parse_pairs("1->\u{2212}1", &a, &c), Ok(vec![(2, 0)]));
    }

    #[test]
    fn empty_domain() {
        let r = Rel {
            dom: 0,
            cod: 3,
            pairs: vec![],
        };
        let t = match check_function(&r).unwrap() {
            FnVerdict::Function(t) => t,
            other => panic!("{:?}", other),
        };
        let c = classify(&t);
        assert!(c.collision.is_none());
        assert_eq!(c.missed, vec![0, 1, 2]);
        assert!(!c.bijective);
        let e = f(0, &[]);
        assert!(classify(&e).bijective);
        assert!(image(&e).is_empty());
    }

    #[test]
    fn empty_codomain() {
        let r = Rel {
            dom: 3,
            cod: 0,
            pairs: vec![],
        };
        assert_eq!(
            check_function(&r),
            Ok(FnVerdict::NotFunction {
                no_output: vec![0, 1, 2],
                many_outputs: vec![]
            })
        );
    }

    #[test]
    fn size_one() {
        let r = Rel {
            dom: 1,
            cod: 1,
            pairs: vec![(0, 0)],
        };
        let t = match check_function(&r).unwrap() {
            FnVerdict::Function(t) => t,
            other => panic!("{:?}", other),
        };
        assert!(classify(&t).bijective);
        assert_eq!(inverse_on_image(&t), Ok(vec![(0, 0)]));
    }

    #[test]
    fn both_failures_reported() {
        let r = Rel {
            dom: 3,
            cod: 2,
            pairs: vec![(0, 0), (0, 1), (1, 1)],
        };
        assert_eq!(
            check_function(&r),
            Ok(FnVerdict::NotFunction {
                no_output: vec![2],
                many_outputs: vec![(0, vec![0, 1])]
            })
        );
    }

    #[test]
    fn duplicate_pairs_ignored() {
        let r = Rel {
            dom: 2,
            cod: 2,
            pairs: vec![(0, 1), (0, 1), (1, 0), (1, 0)],
        };
        assert_eq!(check_function(&r), Ok(FnVerdict::Function(f(2, &[1, 0]))));
    }

    #[test]
    fn identity_on_eight() {
        let id: Vec<usize> = (0..8).collect();
        let t = f(8, &id);
        let c = classify(&t);
        assert!(c.bijective && c.collision.is_none() && c.missed.is_empty());
        assert_eq!(image(&t), id);
        assert_eq!(preimage_choice(&t), (0..8).map(Some).collect::<Vec<_>>());
    }

    #[test]
    fn constant_map() {
        let t = f(3, &[2, 2, 2, 2]);
        assert_eq!(collision(&t), Some((0, 1, 2)));
        assert_eq!(missed(&t), vec![0, 1]);
        assert_eq!(inverse_on_image(&t), Err((0, 1, 2)));
        assert_eq!(image(&t), vec![2]);
    }

    #[test]
    fn table_validation() {
        assert!(FnTable::new(2, vec![0, 2]).is_none());
        assert!(FnTable::new(9, vec![]).is_none());
        assert!(FnTable::new(8, vec![0; 9]).is_none());
        assert!(FnTable::new(0, vec![0]).is_none());
        assert!(FnTable::new(8, vec![7; 8]).is_some());
        let t = f(2, &[1, 0, 1]);
        assert_eq!((t.dom(), t.cod(), t.values()), (3, 2, &[1usize, 0, 1][..]));
    }

    #[test]
    fn out_of_range_and_too_big() {
        let r = Rel {
            dom: 2,
            cod: 2,
            pairs: vec![(2, 0)],
        };
        assert_eq!(check_function(&r), Err(InputError::OutOfRange));
        let r = Rel {
            dom: 2,
            cod: 2,
            pairs: vec![(0, 2)],
        };
        assert_eq!(check_function(&r), Err(InputError::OutOfRange));
        let r = Rel {
            dom: 9,
            cod: 2,
            pairs: vec![],
        };
        assert_eq!(
            check_function(&r),
            Err(InputError::TooMany {
                field: Field::A,
                max: 8
            })
        );
        let r = Rel {
            dom: 0,
            cod: usize::MAX,
            pairs: vec![],
        };
        assert_eq!(
            check_function(&r),
            Err(InputError::TooMany {
                field: Field::B,
                max: 8
            })
        );
        let r = Rel {
            dom: 0,
            cod: 0,
            pairs: vec![(usize::MAX, usize::MAX)],
        };
        assert_eq!(check_function(&r), Err(InputError::OutOfRange));
    }

    #[test]
    fn parse_labels_cases() {
        assert_eq!(parse_labels("1, 2, 3", Field::A), Ok(s(&["1", "2", "3"])));
        assert_eq!(parse_labels("{a,b}", Field::B), Ok(s(&["a", "b"])));
        assert_eq!(
            parse_labels("  { a , b , }  ", Field::B),
            Ok(s(&["a", "b"]))
        );
        assert_eq!(parse_labels("a,,b,", Field::B), Ok(s(&["a", "b"])));
        assert_eq!(parse_labels("{}", Field::A), Ok(vec![]));
        assert_eq!(parse_labels("", Field::A), Ok(vec![]));
        assert_eq!(parse_labels("   ", Field::A), Ok(vec![]));
        assert_eq!(
            parse_labels("a, a", Field::A),
            Err(InputError::Duplicate("a".into()))
        );
        assert!(matches!(
            parse_labels("é", Field::A),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_labels("abcdefg", Field::A),
            Err(InputError::BadToken { .. })
        ));
        assert!(parse_labels("abcdef", Field::A).is_ok());
        assert!(matches!(
            parse_labels("a b", Field::A),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_labels("{a", Field::A),
            Err(InputError::BadToken { .. })
        ));
        assert_eq!(
            parse_labels("1,2,3,4,5,6,7,8,9", Field::A),
            Err(InputError::TooMany {
                field: Field::A,
                max: 8
            })
        );
        assert_eq!(parse_labels("1,2,3,4,5,6,7,8", Field::A).unwrap().len(), 8);
        assert_eq!(
            parse_labels(&"a".repeat(2001), Field::B),
            Err(InputError::TooLong(Field::B))
        );
        assert!(!matches!(
            parse_labels(&" ".repeat(2000), Field::B),
            Err(InputError::TooLong(_))
        ));
        assert_eq!(
            parse_labels(&"é".repeat(2001), Field::A),
            Err(InputError::TooLong(Field::A))
        );
    }

    #[test]
    fn parse_pairs_cases() {
        let a = s(&["1", "2", "3"]);
        let b = s(&["a", "b"]);
        assert_eq!(
            parse_pairs("1->a, 2->a, 3->b", &a, &b),
            Ok(vec![(0, 0), (1, 0), (2, 1)])
        );
        assert_eq!(
            parse_pairs("(1,a) (2, b),3 -> a", &a, &b),
            Ok(vec![(0, 0), (1, 1), (2, 0)])
        );
        assert_eq!(parse_pairs("1->a 1->a,", &a, &b), Ok(vec![(0, 0)]));
        assert_eq!(parse_pairs("", &a, &b), Ok(vec![]));
        assert_eq!(
            parse_pairs("1->z", &a, &b),
            Err(InputError::NotInCodomain("z".into()))
        );
        assert_eq!(
            parse_pairs("9->a", &a, &b),
            Err(InputError::NotInDomain("9".into()))
        );
        assert!(matches!(
            parse_pairs("1a", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("(1,a", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("(1,a,b)", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("1->", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("->a", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("1->a->b", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert!(matches!(
            parse_pairs("é->a", &a, &b),
            Err(InputError::BadToken { .. })
        ));
        assert_eq!(
            parse_pairs(&"x".repeat(2001), &a, &b),
            Err(InputError::TooLong(Field::Pairs))
        );
    }

    #[test]
    fn parse_junk_never_panics() {
        let a = s(&["1", "2"]);
        let b = s(&["a"]);
        for junk in [
            "-",
            ">",
            "->->",
            "-> ->",
            "()",
            "(,)",
            "(1,a))",
            ")",
            "(",
            "((1,a))",
            "1->a,,,->",
            "1 - > a",
            "\u{0}",
            "1->\u{7f}",
            "🙂->a",
            "1->a\u{2028}2->a",
            "(1->a)",
            ",,,",
            "1->a->",
        ] {
            let _ = parse_pairs(junk, &a, &b);
            let _ = parse_labels(junk, Field::A);
        }
        assert!(parse_pairs("1 - > a", &a, &b).is_err());
        assert!(parse_pairs("()", &a, &b).is_err());
        assert_eq!(parse_pairs("1->a\n2->a", &a, &b), Ok(vec![(0, 0), (1, 0)]));
        let long = format!("1->a{}", " ".repeat(1990));
        assert_eq!(parse_pairs(&long, &a, &b), Ok(vec![(0, 0)]));
    }

    #[test]
    fn parse_pairs_many_distinct() {
        let a: Vec<String> = (0..8).map(|i| format!("a{i}")).collect();
        let b: Vec<String> = (0..8).map(|i| format!("b{i}")).collect();
        let all: Vec<String> = (0..8)
            .flat_map(|i| (0..8).map(move |j| format!("a{i}->b{j}")))
            .collect();
        assert_eq!(parse_pairs(&all.join(","), &a, &b).unwrap().len(), 64);
    }

    #[test]
    fn bad_arrow_message_names_the_syntax() {
        let m = InputError::BadToken {
            field: Field::Pairs,
            token: "1->".into(),
        }
        .message();
        assert!(m.contains("not a valid arrow") && m.contains("1->a"));
    }

    #[test]
    fn messages() {
        assert_eq!(
            InputError::NotInCodomain("z".into()).message(),
            "z is not in the codomain B."
        );
        assert_eq!(
            InputError::NotInDomain("z".into()).message(),
            "z is not in the domain A."
        );
        assert_eq!(
            InputError::TooMany {
                field: Field::A,
                max: 8
            }
            .message(),
            "At most 8 elements."
        );
        assert_eq!(
            InputError::TooLong(Field::A).message(),
            "At most 2000 characters."
        );
        assert!(!InputError::OutOfRange.message().is_empty());
        assert!(!InputError::Duplicate("a".into()).message().is_empty());
        assert!(!InputError::BadToken {
            field: Field::Pairs,
            token: "é".into()
        }
        .message()
        .is_empty());
    }

    #[test]
    fn brute_force_relations() {
        for dom in 0..=3usize {
            for cod in 0..=3usize {
                let n = dom * cod;
                for mask in 0u32..(1u32 << n) {
                    let has = |a: usize, b: usize| mask & (1 << (a * cod + b)) != 0;
                    let pairs: Vec<(usize, usize)> = (0..dom)
                        .flat_map(|a| (0..cod).map(move |b| (a, b)))
                        .filter(|&(a, b)| has(a, b))
                        .collect();
                    let total = (0..dom).all(|a| (0..cod).any(|b| has(a, b)));
                    let wd = (0..dom).all(|a| {
                        (0..cod)
                            .all(|b1| (0..cod).all(|b2| !(has(a, b1) && has(a, b2)) || b1 == b2))
                    });
                    let v = check_function(&Rel { dom, cod, pairs }).unwrap();
                    match v {
                        FnVerdict::Function(t) => {
                            assert!(total && wd);
                            assert_eq!((t.dom(), t.cod()), (dom, cod));
                            for a in 0..dom {
                                assert!(has(a, t.values()[a]));
                            }
                        }
                        FnVerdict::NotFunction {
                            no_output,
                            many_outputs,
                        } => {
                            assert!(!(total && wd));
                            assert_eq!(no_output.is_empty(), total);
                            assert_eq!(many_outputs.is_empty(), wd);
                            for a in no_output {
                                assert!((0..cod).all(|b| !has(a, b)));
                            }
                            for (a, outs) in many_outputs {
                                assert!(outs.len() >= 2);
                                assert!(outs.iter().all(|&b| has(a, b)));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn brute_force_classification() {
        for dom in 0..=4usize {
            for cod in 0..=4usize {
                let total_fns = cod.pow(dom as u32);
                for code in 0..total_fns {
                    let mut x = code;
                    let mut vals = Vec::new();
                    for _ in 0..dom {
                        vals.push(x % cod);
                        x /= cod;
                    }
                    let t = FnTable::new(cod, vals.clone()).unwrap();
                    let inj =
                        (0..dom).all(|a1| (0..dom).all(|a2| vals[a1] != vals[a2] || a1 == a2));
                    let surj = (0..cod).all(|b| (0..dom).any(|a| vals[a] == b));
                    let c = classify(&t);
                    assert_eq!(c.collision.is_none(), inj);
                    assert_eq!(c.missed.is_empty(), surj);
                    assert_eq!(c.bijective, inj && surj);
                    if let Some((a1, a2, b)) = c.collision {
                        assert!(a1 < a2 && vals[a1] == b && vals[a2] == b);
                        // lexicographically first
                        for x1 in 0..dom {
                            for x2 in x1 + 1..dom {
                                if vals[x1] == vals[x2] {
                                    assert!((a1, a2) <= (x1, x2));
                                }
                            }
                        }
                    }
                    for &b in &c.missed {
                        assert!(b < cod && (0..dom).all(|a| vals[a] != b));
                    }
                    let im = image(&t);
                    assert!(im.windows(2).all(|w| w[0] < w[1]));
                    for b in 0..cod {
                        assert_eq!(im.contains(&b), (0..dom).any(|a| vals[a] == b));
                    }
                    assert_eq!(im.len() + c.missed.len(), cod);
                    let pc = preimage_choice(&t);
                    assert_eq!(pc.len(), cod);
                    for (b, p) in pc.iter().enumerate() {
                        match p {
                            Some(a) => assert!(vals[*a] == b && (0..*a).all(|x| vals[x] != b)),
                            None => assert!(c.missed.contains(&b)),
                        }
                    }
                    match inverse_on_image(&t) {
                        Ok(inv) => {
                            assert!(inj);
                            assert_eq!(inv.len(), im.len());
                            for (b, a) in inv {
                                assert_eq!(vals[a], b);
                            }
                        }
                        Err(w) => {
                            assert!(!inj);
                            assert_eq!(Some(w), c.collision);
                        }
                    }
                }
            }
        }
    }
}
