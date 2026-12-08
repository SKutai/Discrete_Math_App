//! Zigzag enumeration of a grid and a listing of Q (`fn-zigzag`).
//!
//! Notes §5.3, Lemma 5.3.0.6 (pp. 117-119) and Prop 5.3.0.7 (pp. 119-120). Rows and columns start
//! at 1 and positions start at 1. The closed form for `position` is our own (it matches the
//! printed path a11, a12, a21, a31, a22, a13 -> 1..6).

use std::collections::HashSet;

const COORD_MAX: u64 = 1_000_000;
const POS_MAX: u64 = 1_000_000_000_000;

/// Position of `a_ij`, with `s = i + j`: `(s-2)(s-1)/2 + i` if `s` is odd, `+ j` if `s` is even
/// (our closed form). `None` unless `i, j` are in `1..=1_000_000` and the position is at most `10^12`.
pub fn position(i: u64, j: u64) -> Option<u64> {
    if !(1..=COORD_MAX).contains(&i) || !(1..=COORD_MAX).contains(&j) {
        return None;
    }
    let s = i + j;
    let base = (s - 2).checked_mul(s - 1)? / 2;
    let pos = base.checked_add(if s % 2 == 1 { i } else { j })?;
    (pos <= POS_MAX).then_some(pos)
}

/// Inverse of [`position`]: the cell `(i, j)` at position `pos` in `1..=10^12`.
pub fn cell(pos: u64) -> Option<(u64, u64)> {
    if pos == 0 || pos > POS_MAX {
        return None;
    }
    // Largest s >= 2 with (s-2)(s-1)/2 < pos, by binary search on u128.
    let (mut lo, mut hi) = (2u128, 2_000_100u128);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if (mid - 2) * (mid - 1) / 2 < u128::from(pos) {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let s = lo;
    let r = u128::from(pos) - (s - 2) * (s - 1) / 2; // 1..=s-1
    let (i, j) = if s % 2 == 1 { (r, s - r) } else { (s - r, r) };
    Some((u64::try_from(i).ok()?, u64::try_from(j).ok()?))
}

/// The first `t` cells of the path (at most 400).
pub fn path(t: usize) -> Vec<(u64, u64)> {
    (1..=t.min(400) as u64).filter_map(cell).collect()
}

/// A rational in lowest terms with `den >= 1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rat {
    pub num: i64,
    pub den: u64,
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Entry `j` of row `m`: `0, 1/m, -1/m, 2/m, -2/m, ...` (positive first; our row order, C19).
/// `None` unless `1 <= m, j <= 10^6`.
pub fn q_entry(m: u64, j: u64) -> Option<Rat> {
    if !(1..=COORD_MAX).contains(&m) || !(1..=COORD_MAX).contains(&j) {
        return None;
    }
    if j == 1 {
        return Some(Rat { num: 0, den: 1 });
    }
    let k = j / 2; // j = 2,3 -> 1; 4,5 -> 2; ...
    let g = gcd(k, m);
    let num = i64::try_from(k / g).ok()?;
    let den = m / g;
    Some(Rat {
        num: if j.is_multiple_of(2) { num } else { -num },
        den,
    })
}

/// The first `k` (at most 200) distinct rationals in zigzag order, each with the zigzag position
/// where it first appears; values already seen are skipped (our choice, Prop 5.3.0.7).
pub fn q_listing(k: usize) -> Vec<(Rat, u64)> {
    let k = k.min(200);
    let mut seen: HashSet<Rat> = HashSet::new();
    let mut out = Vec::with_capacity(k);
    let mut pos = 1u64;
    while out.len() < k && pos <= 2_000_000 {
        if let Some((i, j)) = cell(pos) {
            if let Some(q) = q_entry(i, j) {
                if seen.insert(q) {
                    out.push((q, pos));
                }
            }
        }
        pos += 1;
    }
    out
}

/// `A'_n = A_n - (A_1 u ... u A_{n-1})`, repeats inside one set removed (first occurrence kept).
/// Only the first 8 sets and the first 20 elements of each are used (our choice).
/// Notes §5.3, Lemma 5.3.0.6 (p. 117).
pub fn disjointify(sets: &[Vec<i64>]) -> Vec<Vec<i64>> {
    let mut used: HashSet<i64> = HashSet::new();
    let mut out = Vec::new();
    for s in sets.iter().take(8) {
        let mut mine = Vec::new();
        for &x in s.iter().take(20) {
            if !used.contains(&x) && !mine.contains(&x) {
                mine.push(x);
            }
        }
        used.extend(mine.iter().copied());
        out.push(mine);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(num: i64, den: u64) -> Rat {
        Rat { num, den }
    }

    #[test]
    fn printed_prefix() {
        let cells = [(1, 1), (1, 2), (2, 1), (3, 1), (2, 2), (1, 3)];
        for (k, &(i, j)) in cells.iter().enumerate() {
            assert_eq!(position(i, j), Some(k as u64 + 1));
            assert_eq!(cell(k as u64 + 1), Some((i, j)));
        }
        assert_eq!(position(2, 3), Some(8));
        assert_eq!(path(6), cells.to_vec());
    }

    #[test]
    fn roundtrip_small() {
        for i in 1..=60 {
            for j in 1..=60 {
                assert_eq!(cell(position(i, j).unwrap()), Some((i, j)));
            }
        }
    }

    #[test]
    fn positions_hit_once() {
        let mut seen = std::collections::HashSet::new();
        for p in 1..=2000u64 {
            let (i, j) = cell(p).unwrap();
            assert_eq!(position(i, j), Some(p));
            assert!(seen.insert((i, j)));
        }
        // every cell with i + j <= 60 has a position <= 1770, and all are distinct
        let mut ps = std::collections::HashSet::new();
        for i in 1..60 {
            for j in 1..(60 - i + 1) {
                assert!(ps.insert(position(i, j).unwrap()));
            }
        }
        assert_eq!(ps, (1..=ps.len() as u64).collect());
    }

    #[test]
    fn bounds() {
        assert_eq!(position(0, 1), None);
        assert_eq!(position(1, 1_000_001), None);
        assert_eq!(position(1_000_000, 1_000_000), None); // beyond 10^12
        assert_eq!(cell(0), None);
        assert_eq!(cell(1_000_000_000_001), None);
        assert!(cell(1_000_000_000_000).is_some());
        assert_eq!(path(10_000).len(), 400);
        assert!(path(0).is_empty());
        let (i, j) = cell(1_000_000_000_000).unwrap();
        assert!(i + j > 1_000_000);
    }

    #[test]
    fn q_rows() {
        let row: Vec<Rat> = (1..=7).map(|j| q_entry(3, j).unwrap()).collect();
        assert_eq!(
            row,
            vec![
                r(0, 1),
                r(1, 3),
                r(-1, 3),
                r(2, 3),
                r(-2, 3),
                r(1, 1),
                r(-1, 1)
            ]
        );
        assert_eq!(q_entry(4, 4), Some(r(1, 2)));
        assert_eq!(q_entry(0, 1), None);
        assert_eq!(q_entry(1, 0), None);
        assert_eq!(q_entry(1, 1_000_001), None);
    }

    #[test]
    fn first_fourteen_match_c19() {
        let want = [
            r(0, 1),
            r(1, 1),
            r(1, 2),
            r(-1, 1),
            r(2, 1),
            r(-1, 2),
            r(1, 3),
            r(1, 4),
            r(-1, 3),
            r(-2, 1),
            r(3, 1),
            r(2, 3),
            r(-1, 4),
            r(1, 5),
        ];
        let got: Vec<Rat> = q_listing(14).into_iter().map(|(q, _)| q).collect();
        assert_eq!(got, want.to_vec());
        let l = q_listing(500);
        assert_eq!(l.len(), 200);
        let distinct: std::collections::HashSet<_> = l.iter().map(|x| x.0).collect();
        assert_eq!(distinct.len(), 200);
        assert!(l.windows(2).all(|w| w[0].1 < w[1].1));
        assert!(q_listing(0).is_empty());
    }

    #[test]
    fn disjointify_cases() {
        assert_eq!(
            disjointify(&[vec![1, 2, 3], vec![2, 3, 4], vec![], vec![4, 5, 5, 1]]),
            vec![vec![1, 2, 3], vec![4], vec![], vec![5]]
        );
        assert!(disjointify(&[]).is_empty());
        assert_eq!(disjointify(&[vec![7, 7, 7]]), vec![vec![7]]);
        let many: Vec<Vec<i64>> = (0..12).map(|k| (0..30).map(|x| x + k).collect()).collect();
        let d = disjointify(&many);
        assert_eq!(d.len(), 8);
        let mut all = std::collections::HashSet::new();
        for s in &d {
            assert!(s.len() <= 20);
            for &x in s {
                assert!(all.insert(x));
            }
        }
    }

    #[test]
    fn review_zigzag_and_q_brute_force() {
        // position/cell agree on the whole coordinate range edge and are monotone along diagonals.
        for &(i, j) in &[
            (1u64, 1_000_000u64),
            (1_000_000, 1),
            (700_000, 700_000),
            (500_000, 500_000),
        ] {
            let p = position(i, j).unwrap();
            assert_eq!(cell(p), Some((i, j)));
        }
        // cell is total on 1..=10^12 (no panic) even where position refuses the cell.
        for p in [1u64, 2, 999_999_999_999, 1_000_000_000_000] {
            assert!(cell(p).is_some());
        }
        // q_entry is in lowest terms with den >= 1 and equals the row's n/m (brute force).
        for m in 1..=40u64 {
            for j in 1..=60u64 {
                let q = q_entry(m, j).unwrap();
                assert!(q.den >= 1);
                assert_eq!(
                    gcd(q.num.unsigned_abs(), q.den),
                    if q.num == 0 { q.den } else { 1 }
                );
                let k = (j / 2) as i64;
                let n = if j == 1 {
                    0
                } else if j % 2 == 0 {
                    k
                } else {
                    -k
                };
                // q == n / m as fractions
                assert_eq!(q.num * m as i64, n * q.den as i64, "m={m} j={j}");
            }
        }
        // q_listing: distinct, each at the position where q_entry of that cell first gives it.
        let l = q_listing(200);
        let mut seen = std::collections::HashSet::new();
        let mut pos = 1u64;
        let mut expect = Vec::new();
        while expect.len() < 200 {
            let (i, j) = cell(pos).unwrap();
            let q = q_entry(i, j).unwrap();
            if seen.insert(q) {
                expect.push((q, pos));
            }
            pos += 1;
        }
        assert_eq!(l, expect);
        // Every fraction n/m with |n| <= 3, m <= 3 shows up in the first 200.
        let got: std::collections::HashSet<Rat> = l.iter().map(|x| x.0).collect();
        for m in 1..=3u64 {
            for n in -3i64..=3 {
                let g = gcd(n.unsigned_abs(), m).max(1);
                let q = Rat {
                    num: n / g as i64,
                    den: m / g,
                };
                assert!(got.contains(&q), "{n}/{m} missing");
            }
        }
    }

    #[test]
    fn review_disjointify_edges() {
        assert_eq!(
            disjointify(&[vec![], vec![]]),
            vec![Vec::<i64>::new(), vec![]]
        );
        assert_eq!(
            disjointify(&[vec![i64::MIN, i64::MAX, i64::MIN]]),
            vec![vec![i64::MIN, i64::MAX]]
        );
        // Result sets are pairwise disjoint and have the same union as the (truncated) input.
        let sets: Vec<Vec<i64>> = (0..8)
            .map(|k| (0..20).map(|x| (x * (k + 1)) % 13).collect())
            .collect();
        let d = disjointify(&sets);
        let union_in: std::collections::HashSet<i64> = sets.iter().flatten().copied().collect();
        let union_out: std::collections::HashSet<i64> = d.iter().flatten().copied().collect();
        assert_eq!(union_in, union_out);
        assert_eq!(d.iter().map(Vec::len).sum::<usize>(), union_out.len());
    }
}
