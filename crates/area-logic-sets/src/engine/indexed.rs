//! Indexed families of integer sets (Notes §2.2, Definition 2.2.0.4, Examples 2.2.0.5-2.2.0.6):
//! `M_k = kℕ = {k·n : n ∈ ℕ}` (ℕ contains 0) and the residue classes `[i] = {x ∈ ℤ : x ≡ i (mod m)}`,
//! with the index set `{1..N}` resp. `{0..m-1}` where `m = N`. For a point `x` the engine
//! finds the witness for `x ∈ ⋃` (an index whose set contains `x`) and for `x ∉ ⋂` (an index
//! whose set misses `x`).

/// Largest number of indices.
pub const MAX_N: i64 = 12;
/// Largest `|x|` accepted.
pub const MAX_X: i64 = 1_000_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `M_k = kℕ`, indices `1..=N`.
    Multiples,
    /// `[i] = {x ∈ ℤ : x ≡ i mod N}`, indices `0..N`.
    Residues,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexedError {
    /// `N` outside `1..=MAX_N`.
    BadCount(i64),
    /// `|x|` larger than `MAX_X`.
    TooBig(i64),
}

impl std::fmt::Display for IndexedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexedError::BadCount(n) => {
                write!(
                    f,
                    "The number of indices must be between 1 and {MAX_N}, not {n}."
                )
            }
            IndexedError::TooBig(x) => write!(
                f,
                "{x} is too large; use a point with absolute value at most {MAX_X}."
            ),
        }
    }
}

/// The indices of the family with `n` members.
pub fn indices(kind: Kind, n: i64) -> Result<Vec<i64>, IndexedError> {
    if !(1..=MAX_N).contains(&n) {
        return Err(IndexedError::BadCount(n));
    }
    Ok(match kind {
        Kind::Multiples => (1..=n).collect(),
        Kind::Residues => (0..n).collect(),
    })
}

/// Is `x` in the member with index `idx` of a family with `n` indices?
pub fn contains(kind: Kind, n: i64, idx: i64, x: i64) -> bool {
    match kind {
        // x = idx * t for some t in N: x >= 0 and idx | x
        Kind::Multiples => idx > 0 && x >= 0 && x % idx == 0,
        Kind::Residues => n > 0 && x.rem_euclid(n) == idx.rem_euclid(n),
    }
}

/// Smallest `lcm(1..=n)`-style bound for the intersection of the multiples family.
pub fn lcm_upto(n: i64) -> u64 {
    fn gcd(a: u64, b: u64) -> u64 {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }
    (1..=n.clamp(1, MAX_N) as u64).fold(1, |acc, k| acc / gcd(acc, k) * k)
}

/// The union of the whole family, as TeX.
pub fn union_tex(kind: Kind) -> String {
    match kind {
        Kind::Multiples => r"\mathbb{N}".to_string(),
        Kind::Residues => r"\mathbb{Z}".to_string(),
    }
}

/// The intersection of the whole family, as TeX.
pub fn intersection_tex(kind: Kind, n: i64) -> String {
    match kind {
        Kind::Multiples => {
            let l = lcm_upto(n);
            if l == 1 {
                r"\mathbb{N}".to_string()
            } else {
                format!(r"{l}\mathbb{{N}}")
            }
        }
        Kind::Residues => {
            if n == 1 {
                r"\mathbb{Z}".to_string()
            } else {
                r"\varnothing".to_string()
            }
        }
    }
}

/// What the family says about one point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
    pub kind: Kind,
    pub n: i64,
    pub x: i64,
    /// Indices whose member contains `x`.
    pub containing: Vec<i64>,
    /// Indices whose member does not contain `x`.
    pub excluding: Vec<i64>,
}

impl Analysis {
    pub fn in_union(&self) -> bool {
        !self.containing.is_empty()
    }
    pub fn in_intersection(&self) -> bool {
        self.excluding.is_empty()
    }
    /// Smallest index containing `x`: the witness for `x ∈ ⋃`.
    pub fn union_witness(&self) -> Option<i64> {
        self.containing.first().copied()
    }
    /// A union witness that carries information: the smallest containing index
    /// above 1 (for the multiples family `M_1 = ℕ` contains every point).
    pub fn informative_union_witness(&self) -> Option<i64> {
        self.containing
            .iter()
            .copied()
            .find(|&k| k > 1)
            .or(self.union_witness())
    }
    /// Smallest index missing `x`: the witness for `x ∉ ⋂`.
    pub fn intersection_witness(&self) -> Option<i64> {
        self.excluding.first().copied()
    }
}

pub fn analyze(kind: Kind, n: i64, x: i64) -> Result<Analysis, IndexedError> {
    let idx = indices(kind, n)?;
    if x.unsigned_abs() > MAX_X as u64 {
        return Err(IndexedError::TooBig(x));
    }
    let (containing, excluding) = idx.into_iter().partition(|&i| contains(kind, n, i, x));
    Ok(Analysis {
        kind,
        n,
        x,
        containing,
        excluding,
    })
}

/// The members of every index inside the window `lo..=hi` (`hi - lo` at most 400):
/// `rows[j][t]` says whether `lo + t` is in member `j`, followed by the union and intersection rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowRows {
    pub lo: i64,
    pub hi: i64,
    pub indices: Vec<i64>,
    pub members: Vec<Vec<bool>>,
    pub union: Vec<bool>,
    pub inter: Vec<bool>,
}

pub fn window(kind: Kind, n: i64, lo: i64, hi: i64) -> Result<WindowRows, IndexedError> {
    let idx = indices(kind, n)?;
    let hi = hi.min(lo.saturating_add(400));
    let len = if hi >= lo { (hi - lo + 1) as usize } else { 0 };
    let members: Vec<Vec<bool>> = idx
        .iter()
        .map(|&i| {
            (0..len)
                .map(|t| contains(kind, n, i, lo + t as i64))
                .collect()
        })
        .collect();
    let union = (0..len).map(|t| members.iter().any(|r| r[t])).collect();
    let inter = (0..len).map(|t| members.iter().all(|r| r[t])).collect();
    Ok(WindowRows {
        lo,
        hi,
        indices: idx,
        members,
        union,
        inter,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiples_membership() {
        // 12 is in M_2, M_3, M_4, M_6, M_12 but not M_5
        let a = analyze(Kind::Multiples, 6, 12).unwrap();
        assert_eq!(a.containing, vec![1, 2, 3, 4, 6]);
        assert_eq!(a.excluding, vec![5]);
        assert!(a.in_union() && !a.in_intersection());
        assert_eq!(a.union_witness(), Some(1));
        assert_eq!(a.intersection_witness(), Some(5));
    }

    #[test]
    fn zero_and_negatives() {
        // 0 = k * 0 lies in every M_k
        let z = analyze(Kind::Multiples, 12, 0).unwrap();
        assert!(z.in_intersection() && z.excluding.is_empty());
        // negatives are in no M_k (k N is inside N)
        let m = analyze(Kind::Multiples, 12, -6).unwrap();
        assert!(!m.in_union() && m.intersection_witness() == Some(1));
        // residues work on all integers
        let r = analyze(Kind::Residues, 5, -1).unwrap();
        assert_eq!(r.containing, vec![4]);
        assert_eq!(r.excluding, vec![0, 1, 2, 3]);
    }

    #[test]
    fn residues_partition_z() {
        for n in 1..=MAX_N {
            for x in -50..=50 {
                let a = analyze(Kind::Residues, n, x).unwrap();
                assert_eq!(a.containing.len(), 1, "n={n} x={x}");
                assert!(a.in_union());
                assert_eq!(a.in_intersection(), n == 1);
            }
        }
    }

    #[test]
    fn full_union_and_intersection_by_brute_force() {
        for n in 1..=MAX_N {
            // union of M_1..M_n is N (M_1 = N); intersection is lcm * N
            let l = lcm_upto(n) as i64;
            for x in -30..=2000 {
                let a = analyze(Kind::Multiples, n, x).unwrap();
                assert_eq!(a.in_union(), x >= 0);
                assert_eq!(a.in_intersection(), x >= 0 && x % l == 0, "n={n} x={x}");
            }
        }
        assert_eq!(lcm_upto(1), 1);
        assert_eq!(lcm_upto(6), 60);
        assert_eq!(lcm_upto(12), 27720);
        assert_eq!(intersection_tex(Kind::Multiples, 1), r"\mathbb{N}");
        assert_eq!(intersection_tex(Kind::Multiples, 4), r"12\mathbb{N}");
        assert_eq!(intersection_tex(Kind::Residues, 3), r"\varnothing");
        assert_eq!(union_tex(Kind::Residues), r"\mathbb{Z}");
    }

    #[test]
    fn witnesses_are_valid() {
        for kind in [Kind::Multiples, Kind::Residues] {
            for n in 1..=MAX_N {
                for x in -40..=40 {
                    let a = analyze(kind, n, x).unwrap();
                    if let Some(w) = a.union_witness() {
                        assert!(contains(kind, n, w, x));
                    } else {
                        assert!((a.excluding.len() as i64) == n);
                    }
                    if let Some(w) = a.intersection_witness() {
                        assert!(!contains(kind, n, w, x));
                    }
                }
            }
        }
    }

    #[test]
    fn errors_and_limits() {
        assert_eq!(
            analyze(Kind::Multiples, 0, 1),
            Err(IndexedError::BadCount(0))
        );
        assert_eq!(
            analyze(Kind::Residues, 13, 1),
            Err(IndexedError::BadCount(13))
        );
        assert_eq!(
            analyze(Kind::Multiples, 3, i64::MIN),
            Err(IndexedError::TooBig(i64::MIN))
        );
        assert!(analyze(Kind::Multiples, 3, MAX_X).is_ok());
        assert!(analyze(Kind::Multiples, 3, MAX_X + 1).is_err());
        assert!(format!("{}", IndexedError::BadCount(0)).contains("between 1 and 12"));
    }

    #[test]
    fn window_rows_agree() {
        let w = window(Kind::Multiples, 3, 0, 12).unwrap();
        assert_eq!(w.members.len(), 3);
        assert!(w.members[2][6]); // 6 in M_3
        assert!(!w.members[2][7]);
        assert!(w.union.iter().all(|&b| b));
        assert_eq!(w.inter, (0..=12).map(|x| x % 6 == 0).collect::<Vec<_>>());
        let big = window(Kind::Residues, 2, -5, 100000).unwrap();
        assert!(big.union.len() <= 401);
        let empty = window(Kind::Residues, 2, 5, 1).unwrap();
        assert!(empty.union.is_empty());
        assert!(window(Kind::Multiples, 0, 0, 5).is_err());
    }
}
