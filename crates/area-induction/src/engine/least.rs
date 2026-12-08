//! Least elements of subsets of N (the well-ordering principle, Notes §4.1, p. 81).
//!
//! Four described subsets of `N = {0, 1, 2, ...}` (0 is a natural number in these
//! notes) have a least element that can be found exactly, one of them can be empty,
//! and two contrast sets (not subsets of `N`) have no least element at all.
//! Everything is exact (`u128`/`i128`, checked arithmetic), total (no panic) and
//! every loop is capped.

use super::common::{EngineError, Rat, MAX_CHAIN, MAX_SEARCH};

/// Largest `n` for which `2^n` is computed directly; beyond it `2^n > n t` always holds
/// for `n, t < 2^64` (see [`contains`]). Also the cap of the scan in [`closed_form`].
const POW_LIMIT: u32 = 128;
/// Largest number of members [`members_from_least`] returns.
pub const MAX_MEMBERS: usize = 50;

/// A subset `S` of `N` described by a condition on `n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetSpec {
    /// `{ n in N : d | n and n > t }` (needs `d >= 1`: the notes write `d | n` only for `d != 0`).
    MultiplesAbove { d: u64, t: u64 },
    /// `{ n in N : n^2 > t }`.
    SquareAbove { t: u64 },
    /// `{ n in N : n >= 1 and 2^n > n t }`.
    PowerAbove { t: u64 },
    /// `{ n in N : n < t }` (empty exactly when `t <= 0`).
    LessThan { t: i64 },
}

/// A set that has no least element (it is not a subset of `N`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoLeastSpec {
    /// `{ n in Z : n < t }`.
    IntegersBelow { t: i64 },
    /// `{ 1/n : n in N, n >= 1 }`.
    ReciprocalsOfPositive,
}

impl SetSpec {
    /// `Err` when the parameters are not allowed (`d = 0`).
    pub fn validate(&self) -> Result<(), EngineError> {
        match self {
            SetSpec::MultiplesAbove { d: 0, .. } => Err(EngineError::Invalid(
                "d must be at least 1 (0 divides nothing)",
            )),
            _ => Ok(()),
        }
    }
}

/// Is `n` in the set? Exact for every `u64` value of `n` and of the parameters.
pub fn contains(spec: &SetSpec, n: u64) -> Result<bool, EngineError> {
    spec.validate()?;
    Ok(match *spec {
        SetSpec::MultiplesAbove { d, t } => {
            n > t && n.checked_rem(d).ok_or(EngineError::Invalid("d is zero"))? == 0
        }
        SetSpec::SquareAbove { t } => {
            let sq = u128::from(n)
                .checked_mul(u128::from(n))
                .ok_or(EngineError::Overflow)?;
            sq > u128::from(t)
        }
        SetSpec::PowerAbove { t } => {
            if n == 0 {
                false
            } else if n >= u64::from(POW_LIMIT) {
                // 2^n >= 2^128 > n t, because n, t < 2^64.
                true
            } else {
                let p = 1u128
                    .checked_shl(u32::try_from(n).map_err(|_| EngineError::Overflow)?)
                    .ok_or(EngineError::Overflow)?;
                let nt = u128::from(n)
                    .checked_mul(u128::from(t))
                    .ok_or(EngineError::Overflow)?;
                p > nt
            }
        }
        SetSpec::LessThan { t } => i128::from(n) < i128::from(t),
    })
}

/// The largest `s` with `s^2 <= t`.
fn isqrt(t: u64) -> u64 {
    let (mut lo, mut hi) = (0u64, 1u64 << 32);
    // invariant: lo^2 <= t < hi^2 (hi^2 = 2^64 > t)
    for _ in 0..64 {
        if hi.saturating_sub(lo) <= 1 {
            break;
        }
        let mid = lo.saturating_add(hi.saturating_sub(lo) / 2);
        if u128::from(mid) * u128::from(mid) <= u128::from(t) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The least element by the closed form for each set (no scan up to the answer):
/// multiples: `d (floor(t/d) + 1)`; squares: `floor(sqrt t) + 1`; powers: first `n >= 1`
/// found by exact comparison (at most 128 steps); `n < t`: `0` if `t >= 1`.
/// `Ok(None)` means the set is empty; `Err(Overflow)` if the answer exceeds `u64`.
pub fn closed_form(spec: &SetSpec) -> Result<Option<u64>, EngineError> {
    spec.validate()?;
    match *spec {
        SetSpec::MultiplesAbove { d, t } => {
            let q = t.checked_div(d).ok_or(EngineError::Invalid("d is zero"))?;
            let m = u128::from(q)
                .checked_add(1)
                .and_then(|q1| q1.checked_mul(u128::from(d)))
                .ok_or(EngineError::Overflow)?;
            Ok(Some(u64::try_from(m).map_err(|_| EngineError::Overflow)?))
        }
        SetSpec::SquareAbove { t } => {
            Ok(Some(isqrt(t).checked_add(1).ok_or(EngineError::Overflow)?))
        }
        SetSpec::PowerAbove { .. } => {
            for n in 1..=u64::from(POW_LIMIT) {
                if contains(spec, n)? {
                    return Ok(Some(n));
                }
            }
            Err(EngineError::OutOfRange("no element found below 128"))
        }
        SetSpec::LessThan { t } => Ok(if t >= 1 { Some(0) } else { None }),
    }
}

/// Brute force: the first `n` in `0..=cap` that lies in the set.
///
/// `Ok(None)` is returned only when the set is provably empty (`n < t` with `t <= 0`);
/// when nothing is found up to `cap` for a nonempty set the answer is
/// `Err(OutOfRange)`, because a failed search proves nothing. `cap <= MAX_SEARCH`.
pub fn least_element(spec: &SetSpec, cap: u64) -> Result<Option<u64>, EngineError> {
    spec.validate()?;
    if cap > MAX_SEARCH {
        return Err(EngineError::OutOfRange("search cap is too large"));
    }
    for n in 0..=cap {
        if contains(spec, n)? {
            return Ok(Some(n));
        }
    }
    match closed_form(spec)? {
        None => Ok(None),
        Some(_) => Err(EngineError::OutOfRange("no element up to the search cap")),
    }
}

/// A member found by a short argument (not by searching), proving the set nonempty:
/// multiples `d (t + 1)` (it exceeds `t` since `d >= 1`); squares `t + 1`
/// (`(t+1)^2 > t`); powers `max(5, t + 1)` (`2^n > n^2 >= n (t + 1) > n t` for `n >= 5`);
/// `n < t`: `0` when `t >= 1`. `Ok(None)` when the set is empty.
pub fn witness(spec: &SetSpec) -> Result<Option<u64>, EngineError> {
    spec.validate()?;
    let w = match *spec {
        SetSpec::MultiplesAbove { d, t } => {
            let m = u128::from(d)
                .checked_mul(u128::from(t) + 1)
                .ok_or(EngineError::Overflow)?;
            Some(u64::try_from(m).map_err(|_| EngineError::Overflow)?)
        }
        SetSpec::SquareAbove { t } => Some(t.checked_add(1).ok_or(EngineError::Overflow)?),
        SetSpec::PowerAbove { t } => Some(t.checked_add(1).ok_or(EngineError::Overflow)?.max(5)),
        SetSpec::LessThan { t } => {
            if t >= 1 {
                Some(0)
            } else {
                None
            }
        }
    };
    if let Some(w) = w {
        if !contains(spec, w)? {
            return Err(EngineError::Invalid(
                "internal: the witness is not a member",
            ));
        }
    }
    Ok(w)
}

/// The `count` smallest members, ascending (fewer when the set is finite or empty).
/// `count <= MAX_MEMBERS`.
pub fn members_from_least(spec: &SetSpec, count: usize) -> Result<Vec<u64>, EngineError> {
    if count > MAX_MEMBERS {
        return Err(EngineError::OutOfRange("too many members requested"));
    }
    let Some(mut n) = closed_form(spec)? else {
        return Ok(Vec::new());
    };
    let step = match *spec {
        SetSpec::MultiplesAbove { d, .. } => d,
        _ => 1,
    };
    let mut out = Vec::new();
    let mut guard = 0usize;
    while out.len() < count && guard < MAX_SEARCH as usize {
        guard += 1;
        if contains(spec, n)? {
            out.push(n);
        } else if matches!(spec, SetSpec::LessThan { .. }) {
            break;
        }
        match n.checked_add(step) {
            Some(next) => n = next,
            None => break,
        }
    }
    Ok(out)
}

/// Why `n` is not in the set, as plain text; `None` when `n` is a member.
pub fn non_member_reason(spec: &SetSpec, n: u64) -> Result<Option<String>, EngineError> {
    if contains(spec, n)? {
        return Ok(None);
    }
    Ok(Some(match *spec {
        SetSpec::MultiplesAbove { d, t } => {
            if n <= t {
                format!("{n} is not above {t}")
            } else {
                let q = n.checked_div(d).unwrap_or(0);
                let r = n.checked_rem(d).unwrap_or(0);
                format!("{n} = {d}·{q} + {r} with remainder {r} ≠ 0, so {d} ∤ {n}")
            }
        }
        SetSpec::SquareAbove { t } => {
            let sq = u128::from(n) * u128::from(n);
            format!("{n}² = {sq} ≤ {t}")
        }
        SetSpec::PowerAbove { t } => {
            if n == 0 {
                "n = 0 is excluded (the set asks for n ≥ 1)".to_string()
            } else {
                let p = 1u128
                    .checked_shl(u32::try_from(n).unwrap_or(u32::MAX))
                    .unwrap_or(0);
                let nt = u128::from(n) * u128::from(t);
                format!("2^{n} = {p} ≤ {n}·{t} = {nt}")
            }
        }
        SetSpec::LessThan { t } => format!("{n} < {t} is false"),
    }))
}

/// An element of the set strictly smaller than `x` (which must be in the set):
/// `x - 1` for the integers below `t`, `1/(n+1)` for `x = 1/n`.
pub fn smaller_element(spec: &NoLeastSpec, x: &Rat) -> Result<Rat, EngineError> {
    match *spec {
        NoLeastSpec::IntegersBelow { t } => {
            let v = x
                .as_integer()
                .ok_or(EngineError::Invalid("not an integer"))?;
            if v >= i128::from(t) {
                return Err(EngineError::Invalid("not below t"));
            }
            Ok(Rat::from_int(
                v.checked_sub(1).ok_or(EngineError::Overflow)?,
            ))
        }
        NoLeastSpec::ReciprocalsOfPositive => {
            if x.num() != 1 {
                return Err(EngineError::Invalid("not of the form 1/n"));
            }
            Rat::new(1, x.den().checked_add(1).ok_or(EngineError::Overflow)?)
        }
    }
}

/// `len` elements of the set, each smaller than the one before (so no element is least):
/// `t-1, t-2, ...` or `1, 1/2, 1/3, ...`. `len <= MAX_CHAIN`.
pub fn descending_chain(spec: &NoLeastSpec, len: usize) -> Result<Vec<Rat>, EngineError> {
    if len > MAX_CHAIN {
        return Err(EngineError::OutOfRange("chain is too long"));
    }
    let mut cur = match *spec {
        NoLeastSpec::IntegersBelow { t } => Rat::from_int(i128::from(t) - 1),
        NoLeastSpec::ReciprocalsOfPositive => Rat::from_int(1),
    };
    let mut out = Vec::new();
    for i in 0..len {
        if i > 0 {
            cur = smaller_element(spec, &cur)?;
        }
        out.push(cur);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Independent brute-force membership with plain u128 arithmetic.
    fn plain(spec: &SetSpec, n: u64) -> bool {
        let n = u128::from(n);
        match *spec {
            SetSpec::MultiplesAbove { d, t } => n > u128::from(t) && n % u128::from(d) == 0,
            SetSpec::SquareAbove { t } => n * n > u128::from(t),
            SetSpec::PowerAbove { t } => n >= 1 && (n >= 128 || (1u128 << n) > n * u128::from(t)),
            SetSpec::LessThan { t } => (n as i128) < i128::from(t),
        }
    }

    fn plain_least(spec: &SetSpec) -> Option<u64> {
        (0u64..=300).find(|&n| plain(spec, n))
    }

    #[test]
    fn plan_example_d7_t20_is_21() {
        let s = SetSpec::MultiplesAbove { d: 7, t: 20 };
        assert_eq!(closed_form(&s), Ok(Some(21)));
        assert_eq!(least_element(&s, 100), Ok(Some(21)));
        assert_eq!(witness(&s), Ok(Some(147)));
    }

    #[test]
    fn multiples_closed_form_matches_brute_force() {
        for d in 1u64..=12 {
            for t in 0u64..=80 {
                let s = SetSpec::MultiplesAbove { d, t };
                let want = plain_least(&s);
                assert_eq!(closed_form(&s), Ok(want), "d={d} t={t}");
                assert_eq!(least_element(&s, 200), Ok(want), "d={d} t={t}");
                assert!(want.is_some_and(|m| m > t && m % d == 0 && m <= t + d));
            }
        }
    }

    #[test]
    fn multiples_t_zero_skips_zero() {
        // 0 is a multiple of every d, but 0 > 0 is false: the least is d.
        assert_eq!(
            closed_form(&SetSpec::MultiplesAbove { d: 5, t: 0 }),
            Ok(Some(5))
        );
        assert_eq!(
            closed_form(&SetSpec::MultiplesAbove { d: 1, t: 0 }),
            Ok(Some(1))
        );
    }

    #[test]
    fn square_closed_form_matches_brute_force() {
        for t in 0u64..=400 {
            let s = SetSpec::SquareAbove { t };
            assert_eq!(closed_form(&s), Ok(plain_least(&s)), "t={t}");
            assert_eq!(least_element(&s, 100), Ok(plain_least(&s)), "t={t}");
        }
        assert_eq!(closed_form(&SetSpec::SquareAbove { t: 0 }), Ok(Some(1)));
        assert_eq!(closed_form(&SetSpec::SquareAbove { t: 50 }), Ok(Some(8)));
        assert_eq!(closed_form(&SetSpec::SquareAbove { t: 64 }), Ok(Some(9)));
        assert_eq!(
            closed_form(&SetSpec::SquareAbove { t: u64::MAX }),
            Ok(Some(4_294_967_296))
        );
    }

    #[test]
    fn isqrt_is_exact() {
        for t in 0u64..=2000 {
            let s = isqrt(t);
            assert!(s * s <= t && (s + 1) * (s + 1) > t, "t={t}");
        }
        for t in [
            u64::MAX,
            u64::MAX - 1,
            1 << 63,
            4_294_967_295u64 * 4_294_967_295,
        ] {
            let s = u128::from(isqrt(t));
            assert!(s * s <= u128::from(t) && (s + 1) * (s + 1) > u128::from(t));
        }
    }

    #[test]
    fn power_closed_form_matches_brute_force() {
        for t in 0u64..=300 {
            let s = SetSpec::PowerAbove { t };
            assert_eq!(closed_form(&s), Ok(plain_least(&s)), "t={t}");
            assert_eq!(least_element(&s, 200), Ok(plain_least(&s)), "t={t}");
        }
        // first values: t=0 -> 1 (2 > 0); t=2 -> 3 (8 > 6); t=3 -> 4 (16 > 12); t=100 -> 10.
        assert_eq!(closed_form(&SetSpec::PowerAbove { t: 0 }), Ok(Some(1)));
        assert_eq!(closed_form(&SetSpec::PowerAbove { t: 2 }), Ok(Some(3)));
        assert_eq!(closed_form(&SetSpec::PowerAbove { t: 3 }), Ok(Some(4)));
        assert_eq!(closed_form(&SetSpec::PowerAbove { t: 100 }), Ok(Some(10)));
        // extreme t: still exact, never panics.
        let big = closed_form(&SetSpec::PowerAbove { t: u64::MAX });
        assert!(
            matches!(big, Ok(Some(n)) if (64..=128).contains(&n)),
            "{big:?}"
        );
    }

    #[test]
    fn power_set_is_upward_closed() {
        for t in 0u64..=60 {
            let s = SetSpec::PowerAbove { t };
            let m = closed_form(&s).unwrap().unwrap();
            for n in 1..m {
                assert!(!plain(&s, n), "t={t} n={n}");
            }
            for n in m..=200 {
                assert!(contains(&s, n).unwrap(), "t={t} n={n}");
            }
        }
        // huge n is handled without overflow
        let s = SetSpec::PowerAbove { t: u64::MAX };
        assert_eq!(contains(&s, u64::MAX), Ok(true));
        assert_eq!(contains(&s, 64), Ok(false));
        assert_eq!(contains(&s, 127), Ok(true));
        assert_eq!(contains(&s, 128), Ok(true));
    }

    #[test]
    fn less_than_and_the_empty_set() {
        for t in -5i64..=5 {
            let s = SetSpec::LessThan { t };
            let want = if t >= 1 { Some(0) } else { None };
            assert_eq!(closed_form(&s), Ok(want), "t={t}");
            assert_eq!(least_element(&s, 10), Ok(want), "t={t}");
            assert_eq!(witness(&s), Ok(want), "t={t}");
            assert_eq!(
                members_from_least(&s, 3).map(|v| v.len()),
                Ok(t.clamp(0, 3) as usize)
            );
        }
        assert_eq!(least_element(&SetSpec::LessThan { t: 0 }, 0), Ok(None));
        assert_eq!(
            least_element(&SetSpec::LessThan { t: i64::MIN }, 100),
            Ok(None)
        );
        assert_eq!(closed_form(&SetSpec::LessThan { t: i64::MAX }), Ok(Some(0)));
    }

    #[test]
    fn cap_and_range_errors() {
        let s = SetSpec::MultiplesAbove { d: 7, t: 20 };
        assert!(matches!(
            least_element(&s, 20),
            Err(EngineError::OutOfRange(_))
        ));
        assert_eq!(least_element(&s, 21), Ok(Some(21)));
        assert!(matches!(
            least_element(&s, MAX_SEARCH + 1),
            Err(EngineError::OutOfRange(_))
        ));
        // the answer lies beyond the cap: an error, never "empty"
        let far = SetSpec::MultiplesAbove { d: 3, t: 1_000_000 };
        assert!(matches!(
            least_element(&far, MAX_SEARCH),
            Err(EngineError::OutOfRange(_))
        ));
        assert_eq!(closed_form(&far), Ok(Some(1_000_002)));
        // d = 0 is invalid everywhere
        let z = SetSpec::MultiplesAbove { d: 0, t: 5 };
        for r in [
            closed_form(&z),
            least_element(&z, 10),
            witness(&z),
            members_from_least(&z, 3).map(|v| v.first().copied()),
        ] {
            assert!(matches!(r, Err(EngineError::Invalid(_))), "{r:?}");
        }
        assert!(matches!(contains(&z, 3), Err(EngineError::Invalid(_))));
    }

    #[test]
    fn overflow_is_an_error() {
        assert_eq!(
            closed_form(&SetSpec::MultiplesAbove { d: 1, t: u64::MAX }),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            closed_form(&SetSpec::MultiplesAbove {
                d: u64::MAX,
                t: u64::MAX
            }),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            closed_form(&SetSpec::MultiplesAbove { d: u64::MAX, t: 0 }),
            Ok(Some(u64::MAX))
        );
        assert_eq!(
            witness(&SetSpec::SquareAbove { t: u64::MAX }),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            witness(&SetSpec::MultiplesAbove {
                d: u64::MAX,
                t: u64::MAX
            }),
            Err(EngineError::Overflow)
        );
    }

    #[test]
    fn witnesses_are_members_and_nonempty_sets_have_least_below_them() {
        for t in 0u64..=60 {
            for s in [
                SetSpec::SquareAbove { t },
                SetSpec::PowerAbove { t },
                SetSpec::MultiplesAbove { d: 7, t },
                SetSpec::MultiplesAbove { d: 1, t },
            ] {
                let w = witness(&s).unwrap().unwrap();
                assert!(plain(&s, w), "{s:?} w={w}");
                assert!(closed_form(&s).unwrap().unwrap() <= w, "{s:?}");
            }
        }
    }

    #[test]
    fn members_and_reasons() {
        let s = SetSpec::MultiplesAbove { d: 7, t: 20 };
        assert_eq!(members_from_least(&s, 4), Ok(vec![21, 28, 35, 42]));
        assert_eq!(members_from_least(&s, 0), Ok(vec![]));
        assert!(matches!(
            members_from_least(&s, MAX_MEMBERS + 1),
            Err(EngineError::OutOfRange(_))
        ));
        assert_eq!(
            non_member_reason(&s, 14),
            Ok(Some("14 is not above 20".to_string()))
        );
        let r = non_member_reason(&s, 22).unwrap().unwrap();
        assert!(r.contains("22 = 7·3 + 1"), "{r}");
        assert_eq!(non_member_reason(&s, 21), Ok(None));
        // members agree with brute force for several sets
        for s in [
            SetSpec::SquareAbove { t: 50 },
            SetSpec::PowerAbove { t: 10 },
            SetSpec::MultiplesAbove { d: 4, t: 9 },
            SetSpec::LessThan { t: 2 },
        ] {
            let want: Vec<u64> = (0..=500).filter(|&n| plain(&s, n)).take(6).collect();
            assert_eq!(members_from_least(&s, 6).unwrap(), want, "{s:?}");
        }
        for n in 0..40u64 {
            for s in [
                SetSpec::SquareAbove { t: 50 },
                SetSpec::PowerAbove { t: 10 },
            ] {
                assert_eq!(non_member_reason(&s, n).unwrap().is_none(), plain(&s, n));
            }
        }
        assert!(non_member_reason(&SetSpec::PowerAbove { t: 3 }, 0)
            .unwrap()
            .unwrap()
            .contains("n ≥ 1"));
    }

    #[test]
    fn descending_chains() {
        let c = descending_chain(&NoLeastSpec::IntegersBelow { t: 5 }, 8).unwrap();
        let vals: Vec<i128> = c.iter().filter_map(|r| r.as_integer()).collect();
        assert_eq!(vals, vec![4, 3, 2, 1, 0, -1, -2, -3]);
        let c = descending_chain(&NoLeastSpec::ReciprocalsOfPositive, 8).unwrap();
        let shown: Vec<String> = c.iter().map(|r| r.to_string()).collect();
        assert_eq!(
            shown,
            vec!["1", "1/2", "1/3", "1/4", "1/5", "1/6", "1/7", "1/8"]
        );
        for w in c.windows(2) {
            assert_eq!(w[1].compare(&w[0]), Ok(std::cmp::Ordering::Less));
        }
        assert_eq!(
            descending_chain(&NoLeastSpec::ReciprocalsOfPositive, 0),
            Ok(vec![])
        );
        assert_eq!(
            descending_chain(&NoLeastSpec::ReciprocalsOfPositive, MAX_CHAIN).map(|v| v.len()),
            Ok(MAX_CHAIN)
        );
        assert!(matches!(
            descending_chain(&NoLeastSpec::ReciprocalsOfPositive, MAX_CHAIN + 1),
            Err(EngineError::OutOfRange(_))
        ));
    }

    #[test]
    fn descending_chain_extremes_never_panic() {
        let c = descending_chain(&NoLeastSpec::IntegersBelow { t: i64::MIN }, 20).unwrap();
        assert_eq!(c.len(), 20);
        let last = c[19].as_integer().unwrap();
        assert_eq!(last, i128::from(i64::MIN) - 20);
        let c = descending_chain(&NoLeastSpec::IntegersBelow { t: 0 }, 3).unwrap();
        assert_eq!(c[0].as_integer(), Some(-1));
    }

    #[test]
    fn smaller_element_rejects_non_members() {
        let z = NoLeastSpec::IntegersBelow { t: 3 };
        assert!(matches!(
            smaller_element(&z, &Rat::from_int(3)),
            Err(EngineError::Invalid(_))
        ));
        assert!(matches!(
            smaller_element(&z, &Rat::new(1, 2).unwrap()),
            Err(EngineError::Invalid(_))
        ));
        assert_eq!(smaller_element(&z, &Rat::from_int(2)), Ok(Rat::from_int(1)));
        let q = NoLeastSpec::ReciprocalsOfPositive;
        assert!(matches!(
            smaller_element(&q, &Rat::new(2, 3).unwrap()),
            Err(EngineError::Invalid(_))
        ));
        assert_eq!(
            smaller_element(&q, &Rat::from_int(1)),
            Ok(Rat::new(1, 2).unwrap())
        );
    }
}
