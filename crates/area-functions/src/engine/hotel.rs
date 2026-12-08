//! Hilbert's hotel and the bijection between N and Z (`fn-hotel`).
//!
//! Notes §5.3, pp. 115-116 (hotel) and Ex 5.3.0.2, 5.3.0.3 (pp. 116-117). Rooms start at 1;
//! `alpha` starts at `n = 0`. All inputs must be at most [`LIMIT`] = 10^12; arithmetic is checked.

/// Largest accepted input (our choice).
pub const LIMIT: u64 = 1_000_000_000_000;

/// One new guest: room `n` moves to `n + 1` (frees room 1). Rooms are `1..=LIMIT`.
pub fn shift_one(n: u64) -> Option<u64> {
    if n == 0 || n > LIMIT {
        return None;
    }
    n.checked_add(1)
}

/// Infinitely many new guests: room `n` moves to `2n` (frees all odd rooms).
pub fn double(n: u64) -> Option<u64> {
    if n == 0 || n > LIMIT {
        return None;
    }
    n.checked_mul(2)
}

/// Newcomer `k >= 1` takes room `2k - 1` (our choice).
pub fn newcomer_room(k: u64) -> Option<u64> {
    if k == 0 || k > LIMIT {
        return None;
    }
    k.checked_mul(2)?.checked_sub(1)
}

/// `phi(n) = n - 1`, from N-{0} to N (Notes Ex 5.3.0.2, p. 116); `None` at 0.
pub fn phi(n: u64) -> Option<u64> {
    if n == 0 || n > LIMIT {
        return None;
    }
    n.checked_sub(1)
}

/// `alpha(n) = (-1)^n * ceil(n/2)`: order 0, -1, 1, -2, 2, ... (Notes Ex 5.3.0.3).
pub fn alpha(n: u64) -> Option<i64> {
    if n > LIMIT {
        return None;
    }
    let half = i64::try_from(n.checked_add(1)? / 2).ok()?; // ceil(n/2)
    if n.is_multiple_of(2) {
        Some(half)
    } else {
        half.checked_neg()
    }
}

/// Inverse of `alpha` (our addition): `2z` for `z >= 0`, `-2z - 1` for `z < 0`.
pub fn alpha_inv(z: i64) -> Option<u64> {
    if z.unsigned_abs() > LIMIT {
        return None;
    }
    if z >= 0 {
        u64::try_from(z).ok()?.checked_mul(2)
    } else {
        let m = z.checked_neg()?;
        u64::try_from(m).ok()?.checked_mul(2)?.checked_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn printed_alpha_table() {
        let vals: Vec<i64> = (0..7).map(|n| alpha(n).unwrap()).collect();
        assert_eq!(vals, vec![0, -1, 1, -2, 2, -3, 3]);
        assert_eq!(alpha(5), Some(-3));
    }

    #[test]
    fn alpha_inverse_roundtrip() {
        for n in 0..10_000u64 {
            assert_eq!(alpha_inv(alpha(n).unwrap()), Some(n));
        }
        for z in -5000i64..=5000 {
            assert_eq!(alpha(alpha_inv(z).unwrap()), Some(z));
        }
    }

    #[test]
    fn alpha_image_is_symmetric_interval() {
        for k in 0..200i64 {
            let img: HashSet<i64> = (0..=2 * k as u64).map(|n| alpha(n).unwrap()).collect();
            let want: HashSet<i64> = (-k..=k).collect();
            assert_eq!(img, want);
        }
    }

    #[test]
    fn moves() {
        assert_eq!(shift_one(1), Some(2));
        assert_eq!(double(7), Some(14));
        assert_eq!(newcomer_room(1), Some(1));
        assert_eq!(newcomer_room(4), Some(7));
        assert_eq!(phi(1), Some(0));
        assert_eq!(phi(0), None);
        assert_eq!(shift_one(0), None);
        assert_eq!(double(0), None);
        assert_eq!(newcomer_room(0), None);
    }

    #[test]
    fn rooms_hit_at_most_once() {
        for mv in [shift_one as fn(u64) -> Option<u64>, double] {
            let mut seen = HashSet::new();
            for n in 1..=1000 {
                assert!(seen.insert(mv(n).unwrap()));
            }
        }
    }

    #[test]
    fn newcomers_fill_exactly_the_free_odd_rooms() {
        let big = 500u64;
        let old: HashSet<u64> = (1..=big).map(|n| double(n).unwrap()).collect();
        let new: HashSet<u64> = (1..=big).map(|k| newcomer_room(k).unwrap()).collect();
        assert!(old.is_disjoint(&new));
        let odds: HashSet<u64> = (1..=2 * big).filter(|r| r % 2 == 1).collect();
        assert_eq!(new, odds);
    }

    #[test]
    fn limits_and_extremes() {
        assert_eq!(shift_one(LIMIT + 1), None);
        assert_eq!(double(u64::MAX), None);
        assert_eq!(alpha(u64::MAX), None);
        assert_eq!(alpha_inv(i64::MIN), None);
        assert_eq!(alpha_inv(i64::MAX), None);
        assert_eq!(alpha_inv(-(LIMIT as i64)), Some(2 * LIMIT - 1));
        assert_eq!(alpha(LIMIT), Some((LIMIT / 2) as i64));
        assert_eq!(alpha_inv(-1), Some(1));
        assert_eq!(alpha_inv(0), Some(0));
    }

    #[test]
    fn review_alpha_matches_wide_arithmetic() {
        // Brute force against i128 arithmetic at and near the limits and around 0.
        let mut ns: Vec<u64> = (0..100).collect();
        ns.extend((0..100).map(|d| LIMIT - d));
        for n in ns {
            let ceil = (n as i128 + 1) / 2;
            let want = if n % 2 == 0 { ceil } else { -ceil };
            assert_eq!(alpha(n).map(i128::from), Some(want), "n={n}");
            assert_eq!(alpha_inv(want as i64), Some(n), "n={n}");
        }
        assert_eq!(alpha(LIMIT + 1), None);
        assert_eq!(alpha_inv(LIMIT as i64 + 1), None);
        assert_eq!(alpha_inv(-(LIMIT as i64) - 1), None);
        // Limits of the room moves.
        assert_eq!(shift_one(LIMIT), Some(LIMIT + 1));
        assert_eq!(double(LIMIT), Some(2 * LIMIT));
        assert_eq!(newcomer_room(LIMIT), Some(2 * LIMIT - 1));
        assert_eq!(newcomer_room(LIMIT + 1), None);
        assert_eq!(phi(LIMIT + 1), None);
        assert_eq!(phi(u64::MAX), None);
        assert_eq!(alpha_inv(0), Some(0));
    }
}
