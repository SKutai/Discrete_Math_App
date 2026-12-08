//! Recurrence versus closed form (Notes §4.2, Propositions 4.2.0.3 and 4.2.0.4, and our own
//! variants of Exercises 4.2.1.1, 4.2.1.3 and 4.2.1.5).
//!
//! Every library entry is a second-order linear recurrence
//! `a_n = p a_{n-1} + q a_{n-2}` for `n >= start + 2`, with the two base values
//! `a_start`, `a_{start+1}` given, together with a *claimed* closed form. One entry is
//! deliberately wrong. All arithmetic is exact (`i128`, checked); every loop is capped by
//! [`MAX_UPTO`].

use crate::engine::common::{cadd, cmul, csub, EngineError};

/// Largest index the engine computes (the recurrences in the library overflow `i128`
/// before this for the fast-growing ones, which is reported as `Overflow`).
pub const MAX_UPTO: u32 = 60;

/// The curated library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecId {
    /// Notes §4.2, Proposition 4.2.0.3: `g_1 = 3, g_2 = 5, g_k = 3g_{k-1} - 2g_{k-2}`; `2^n + 1`.
    TwoPowPlusOne,
    /// Notes §4.2, Proposition 4.2.0.4: `a_1 = 1, a_2 = 8, a_n = a_{n-1} + 2a_{n-2}`;
    /// `3 * 2^(n-1) + 2(-1)^n`.
    ThreeTwoPow,
    /// Our variant of Exercise 4.2.1.1: `a_0 = 1, a_1 = 5, a_n = 10a_{n-1} - 24a_{n-2}`;
    /// `(4^n + 6^n)/2`.
    FourSix,
    /// Our variant of Exercise 4.2.1.3: `a_1 = 3, a_2 = 9, a_n = 7a_{n-1} - 12a_{n-2}`; `3^n`.
    ThreePow,
    /// Our variant of Exercise 4.2.1.5: `a_0 = 1, a_1 = 6, a_n = 6a_{n-1} - 9a_{n-2}`;
    /// `(n+1) 3^n`.
    DoubleRoot,
    /// Deliberately wrong: `a_0 = 0, a_1 = 1, a_n = a_{n-1} + 2a_{n-2}` with the claim
    /// `2^n - 1` (the true closed form is `(2^n - (-1)^n)/3`).
    WrongClaim,
}

/// All library entries, in display order.
pub const ALL: [RecId; 6] = [
    RecId::TwoPowPlusOne,
    RecId::ThreeTwoPow,
    RecId::FourSix,
    RecId::ThreePow,
    RecId::DoubleRoot,
    RecId::WrongClaim,
];

/// Static description of one library entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecInfo {
    pub id: RecId,
    /// Short slug for test ids.
    pub key: &'static str,
    pub name: &'static str,
    /// Where it comes from.
    pub source: &'static str,
    /// Index of the first term.
    pub start: u32,
    /// `a_n = p a_{n-1} + q a_{n-2}` for `n >= start + 2`.
    pub p: i128,
    pub q: i128,
    /// `a_start`, `a_{start+1}`.
    pub init: [i128; 2],
    /// TeX of the recurrence and its range (no delimiters).
    pub rec_tex: &'static str,
    /// TeX of the base values.
    pub init_tex: &'static str,
    /// TeX of the claimed closed form (`a_n = ...`).
    pub closed_tex: &'static str,
    /// Whether the claimed closed form is actually right.
    pub correct: bool,
}

/// The description of `rec`.
pub fn info(rec: RecId) -> RecInfo {
    match rec {
        RecId::TwoPowPlusOne => RecInfo {
            id: rec,
            key: "two-pow-plus-one",
            name: "g(n) = 2^n + 1",
            source: "Notes §4.2, Proposition 4.2.0.3 (p. 99)",
            start: 1,
            p: 3,
            q: -2,
            init: [3, 5],
            rec_tex: r"g_k = 3g_{k-1} - 2g_{k-2}\ (k \ge 3)",
            init_tex: r"g_1 = 3,\ g_2 = 5",
            closed_tex: r"g_n = 2^n + 1",
            correct: true,
        },
        RecId::ThreeTwoPow => RecInfo {
            id: rec,
            key: "three-two-pow",
            name: "a(n) = 3·2^(n-1) + 2(-1)^n",
            source: "Notes §4.2, Proposition 4.2.0.4 (p. 100)",
            start: 1,
            p: 1,
            q: 2,
            init: [1, 8],
            rec_tex: r"a_n = a_{n-1} + 2a_{n-2}\ (n \ge 3)",
            init_tex: r"a_1 = 1,\ a_2 = 8",
            closed_tex: r"a_n = 3 \cdot 2^{n-1} + 2(-1)^n",
            correct: true,
        },
        RecId::FourSix => RecInfo {
            id: rec,
            key: "four-six",
            name: "a(n) = (4^n + 6^n)/2",
            source: "our variant of Exercise 4.2.1.1 (p. 103)",
            start: 0,
            p: 10,
            q: -24,
            init: [1, 5],
            rec_tex: r"a_n = 10a_{n-1} - 24a_{n-2}\ (n \ge 2)",
            init_tex: r"a_0 = 1,\ a_1 = 5",
            closed_tex: r"a_n = \dfrac{4^n + 6^n}{2}",
            correct: true,
        },
        RecId::ThreePow => RecInfo {
            id: rec,
            key: "three-pow",
            name: "a(n) = 3^n",
            source: "our variant of Exercise 4.2.1.3 (p. 103)",
            start: 1,
            p: 7,
            q: -12,
            init: [3, 9],
            rec_tex: r"a_k = 7a_{k-1} - 12a_{k-2}\ (k \ge 3)",
            init_tex: r"a_1 = 3,\ a_2 = 9",
            closed_tex: r"a_n = 3^n",
            correct: true,
        },
        RecId::DoubleRoot => RecInfo {
            id: rec,
            key: "double-root",
            name: "a(n) = (n+1)·3^n",
            source: "our variant of Exercise 4.2.1.5 (p. 103)",
            start: 0,
            p: 6,
            q: -9,
            init: [1, 6],
            rec_tex: r"a_n = 6a_{n-1} - 9a_{n-2}\ (n \ge 2)",
            init_tex: r"a_0 = 1,\ a_1 = 6",
            closed_tex: r"a_n = (n+1)\,3^n",
            correct: true,
        },
        RecId::WrongClaim => RecInfo {
            id: rec,
            key: "wrong-claim",
            name: "a(n) = 2^n - 1 (a wrong claim)",
            source: "our own example of a closed form that fails",
            start: 0,
            p: 1,
            q: 2,
            init: [0, 1],
            rec_tex: r"a_n = a_{n-1} + 2a_{n-2}\ (n \ge 2)",
            init_tex: r"a_0 = 0,\ a_1 = 1",
            closed_tex: r"a_n = 2^n - 1",
            correct: false,
        },
    }
}

/// The library entry with this slug.
pub fn by_key(key: &str) -> Option<RecId> {
    ALL.iter().copied().find(|r| info(*r).key == key)
}

/// `base^exp` with overflow checking.
fn pow(base: i128, exp: u32) -> Result<i128, EngineError> {
    base.checked_pow(exp).ok_or(EngineError::Overflow)
}

fn check_index(rec: RecId, n: u32) -> Result<(), EngineError> {
    if n > MAX_UPTO {
        return Err(EngineError::OutOfRange("the index is at most 60"));
    }
    if n < info(rec).start {
        return Err(EngineError::Invalid("the sequence starts later"));
    }
    Ok(())
}

/// The claimed closed form at index `n >= start` (`n <= MAX_UPTO`).
pub fn closed_form(rec: RecId, n: u32) -> Result<i128, EngineError> {
    check_index(rec, n)?;
    match rec {
        RecId::TwoPowPlusOne => cadd(pow(2, n)?, 1),
        RecId::ThreeTwoPow => {
            // 3 * 2^(n-1) + 2 * (-1)^n, with n >= 1
            let big = cmul(3, pow(2, n.saturating_sub(1))?)?;
            let sign = if n.is_multiple_of(2) { 2 } else { -2 };
            cadd(big, sign)
        }
        RecId::FourSix => {
            let s = cadd(pow(4, n)?, pow(6, n)?)?;
            // 4^n + 6^n is even for every n >= 0 (both terms are even or both equal 1)
            s.checked_div(2).ok_or(EngineError::Overflow)
        }
        RecId::ThreePow => pow(3, n),
        RecId::DoubleRoot => cmul(i128::from(n) + 1, pow(3, n)?),
        RecId::WrongClaim => csub(pow(2, n)?, 1),
    }
}

/// `a_start ..= a_upto` computed from the recurrence. Empty when `upto < start`;
/// `upto > MAX_UPTO` is `OutOfRange`; a term that does not fit `i128` is `Overflow`.
pub fn terms(rec: RecId, upto: u32) -> Result<Vec<i128>, EngineError> {
    if upto > MAX_UPTO {
        return Err(EngineError::OutOfRange("the index is at most 60"));
    }
    let inf = info(rec);
    let mut out: Vec<i128> = Vec::new();
    for n in inf.start..=upto {
        let idx = usize::try_from(n - inf.start).map_err(|_| EngineError::Overflow)?;
        let v = if idx < 2 {
            inf.init[idx]
        } else {
            let a1 = out.get(idx - 1).copied().ok_or(EngineError::Overflow)?;
            let a2 = out.get(idx - 2).copied().ok_or(EngineError::Overflow)?;
            cadd(cmul(inf.p, a1)?, cmul(inf.q, a2)?)?
        };
        out.push(v);
    }
    Ok(out)
}

/// `closed_form(start) ..= closed_form(upto)`; empty when `upto < start`.
pub fn closed_terms(rec: RecId, upto: u32) -> Result<Vec<i128>, EngineError> {
    if upto > MAX_UPTO {
        return Err(EngineError::OutOfRange("the index is at most 60"));
    }
    (info(rec).start..=upto)
        .map(|n| closed_form(rec, n))
        .collect()
}

/// The first index `n <= upto` where the recurrence and the closed form disagree
/// (`None` if they agree on `start ..= upto`). Stops at the first mismatch, so a later
/// overflow does not hide it.
pub fn first_mismatch(rec: RecId, upto: u32) -> Result<Option<u32>, EngineError> {
    if upto > MAX_UPTO {
        return Err(EngineError::OutOfRange("the index is at most 60"));
    }
    let inf = info(rec);
    // window = (a_{n-2}, a_{n-1}); only read once n >= start + 2
    let mut window: (i128, i128) = (0, 0);
    for n in inf.start..=upto {
        let k = n - inf.start;
        let v = match k {
            0 => inf.init[0],
            1 => inf.init[1],
            _ => cadd(cmul(inf.p, window.1)?, cmul(inf.q, window.0)?)?,
        };
        if v != closed_form(rec, n)? {
            return Ok(Some(n));
        }
        window = (window.1, v);
    }
    Ok(None)
}

/// The largest `upto <= MAX_UPTO` for which recurrence and closed form both fit `i128`.
pub fn largest_safe_upto(rec: RecId) -> u32 {
    let mut best = 0;
    for n in 0..=MAX_UPTO {
        if terms(rec, n).is_ok() && closed_terms(rec, n).is_ok() {
            best = n;
        } else {
            break;
        }
    }
    best
}

/// One use of the hypothesis: the closed form at `n - 1` and `n - 2` pushed through the
/// recurrence, compared with the closed form at `n`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepCheck {
    pub n: u32,
    /// The step proves the formula at `k + 1 = n` from `k = n - 1` and `k - 1 = n - 2`.
    pub k: u32,
    /// Closed form at `k`.
    pub at_k: i128,
    /// Closed form at `k - 1`.
    pub at_k_minus_1: i128,
    /// `p * at_k + q * at_k_minus_1`.
    pub combined: i128,
    /// Closed form at `k + 1`.
    pub target: i128,
    /// `combined == target`.
    pub holds: bool,
}

/// The inductive step at index `n`. `None` when `n` is a base case (`n < start + 2`, the
/// recurrence does not apply); `Invalid` below `start`.
pub fn step_check(rec: RecId, n: u32) -> Result<Option<StepCheck>, EngineError> {
    check_index(rec, n)?;
    let inf = info(rec);
    if n < inf.start + 2 {
        return Ok(None);
    }
    let k = n - 1;
    let at_k = closed_form(rec, k)?;
    let at_k_minus_1 = closed_form(rec, k - 1)?;
    let combined = cadd(cmul(inf.p, at_k)?, cmul(inf.q, at_k_minus_1)?)?;
    let target = closed_form(rec, n)?;
    Ok(Some(StepCheck {
        n,
        k,
        at_k,
        at_k_minus_1,
        combined,
        target,
        holds: combined == target,
    }))
}

/// What an induction proof of the claimed closed form would find.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofCheck {
    /// The closed form gives `a_start` and `a_{start+1}`.
    pub bases_ok: bool,
    /// The first base index where it does not (`start` or `start + 1`).
    pub first_bad_base: Option<u32>,
    /// The first `n <= upto` whose step fails.
    pub first_bad_step: Option<u32>,
}

/// Checks the two base cases and every step up to `upto`.
pub fn proof_check(rec: RecId, upto: u32) -> Result<ProofCheck, EngineError> {
    if upto > MAX_UPTO {
        return Err(EngineError::OutOfRange("the index is at most 60"));
    }
    let inf = info(rec);
    let mut first_bad_base = None;
    for (i, &want) in inf.init.iter().enumerate() {
        let n = inf.start + u32::try_from(i).map_err(|_| EngineError::Overflow)?;
        if closed_form(rec, n)? != want {
            first_bad_base = Some(n);
            break;
        }
    }
    let mut first_bad_step = None;
    for n in (inf.start + 2)..=upto {
        if let Some(s) = step_check(rec, n)? {
            if !s.holds {
                first_bad_step = Some(n);
                break;
            }
        }
    }
    Ok(ProofCheck {
        bases_ok: first_bad_base.is_none(),
        first_bad_base,
        first_bad_step,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_values() {
        assert_eq!(
            terms(RecId::TwoPowPlusOne, 6).unwrap(),
            vec![3, 5, 9, 17, 33, 65]
        );
        assert_eq!(
            terms(RecId::ThreeTwoPow, 5).unwrap(),
            vec![1, 8, 10, 26, 46]
        );
        assert_eq!(terms(RecId::FourSix, 3).unwrap(), vec![1, 5, 26, 140]);
        assert_eq!(terms(RecId::ThreePow, 4).unwrap(), vec![3, 9, 27, 81]);
        assert_eq!(terms(RecId::DoubleRoot, 3).unwrap(), vec![1, 6, 27, 108]);
        assert_eq!(
            terms(RecId::WrongClaim, 5).unwrap(),
            vec![0, 1, 1, 3, 5, 11]
        );
        assert_eq!(
            closed_terms(RecId::WrongClaim, 5).unwrap(),
            vec![0, 1, 3, 7, 15, 31]
        );
        assert_eq!(closed_form(RecId::ThreeTwoPow, 3).unwrap(), 10);
        assert_eq!(terms(RecId::TwoPowPlusOne, 10).unwrap()[9], 1025);
    }

    #[test]
    fn upto_zero_and_below_start() {
        assert_eq!(terms(RecId::TwoPowPlusOne, 0).unwrap(), Vec::<i128>::new());
        assert_eq!(terms(RecId::ThreePow, 0).unwrap(), Vec::<i128>::new());
        assert_eq!(terms(RecId::FourSix, 0).unwrap(), vec![1]);
        assert_eq!(first_mismatch(RecId::TwoPowPlusOne, 0).unwrap(), None);
        assert_eq!(first_mismatch(RecId::WrongClaim, 0).unwrap(), None);
        assert_eq!(
            closed_terms(RecId::ThreePow, 0).unwrap(),
            Vec::<i128>::new()
        );
        assert_eq!(terms(RecId::TwoPowPlusOne, 1).unwrap(), vec![3]);
    }

    #[test]
    fn closed_form_below_start_is_invalid() {
        assert!(matches!(
            closed_form(RecId::TwoPowPlusOne, 0),
            Err(EngineError::Invalid(_))
        ));
        assert!(matches!(
            closed_form(RecId::ThreeTwoPow, 0),
            Err(EngineError::Invalid(_))
        ));
        assert!(matches!(
            closed_form(RecId::FourSix, MAX_UPTO + 1),
            Err(EngineError::OutOfRange(_))
        ));
    }

    #[test]
    fn caps_and_overflow() {
        for rec in ALL {
            assert!(matches!(
                terms(rec, MAX_UPTO + 1),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(
                first_mismatch(rec, u32::MAX),
                Err(EngineError::OutOfRange(_))
            ));
            assert!(matches!(
                proof_check(rec, MAX_UPTO + 1),
                Err(EngineError::OutOfRange(_))
            ));
        }
        // 6^60 does not fit i128
        assert_eq!(terms(RecId::FourSix, MAX_UPTO), Err(EngineError::Overflow));
        assert_eq!(
            closed_terms(RecId::FourSix, MAX_UPTO),
            Err(EngineError::Overflow)
        );
        assert_eq!(
            first_mismatch(RecId::FourSix, MAX_UPTO),
            Err(EngineError::Overflow)
        );
        // 2^60 fits
        assert!(terms(RecId::TwoPowPlusOne, MAX_UPTO).is_ok());
        // the safe bound really is the boundary
        for rec in ALL {
            let s = largest_safe_upto(rec);
            assert!(terms(rec, s).is_ok() && closed_terms(rec, s).is_ok());
            if s < MAX_UPTO {
                assert!(terms(rec, s + 1).is_err() || closed_terms(rec, s + 1).is_err());
            }
        }
        assert_eq!(largest_safe_upto(RecId::TwoPowPlusOne), MAX_UPTO);
    }

    #[test]
    fn correct_entries_have_no_mismatch() {
        for rec in ALL {
            let inf = info(rec);
            let top = largest_safe_upto(rec);
            let m = first_mismatch(rec, top).unwrap();
            if inf.correct {
                assert_eq!(m, None, "{}", inf.key);
                assert_eq!(
                    terms(rec, top).unwrap(),
                    closed_terms(rec, top).unwrap(),
                    "{}",
                    inf.key
                );
            } else {
                assert!(m.is_some(), "{}", inf.key);
            }
        }
    }

    #[test]
    fn wrong_claim_fails_at_two() {
        assert_eq!(first_mismatch(RecId::WrongClaim, 60).unwrap(), Some(2));
        assert_eq!(first_mismatch(RecId::WrongClaim, 1).unwrap(), None);
        assert_eq!(first_mismatch(RecId::WrongClaim, 2).unwrap(), Some(2));
        let pc = proof_check(RecId::WrongClaim, 10).unwrap();
        assert!(pc.bases_ok);
        assert_eq!(pc.first_bad_step, Some(2));
        // 2^k - 1 + 2(2^(k-1) - 1) = 2^(k+1) - 3, two short of the claim
        let s = step_check(RecId::WrongClaim, 5).unwrap().unwrap();
        assert_eq!(
            (s.at_k, s.at_k_minus_1, s.combined, s.target),
            (15, 7, 29, 31)
        );
        assert!(!s.holds);
    }

    /// Brute force: independent re-implementation of the recurrences and closed forms with
    /// plain integer arithmetic.
    fn brute(rec: RecId, n: u32) -> (i128, i128) {
        let (a0, a1, p, q, start) = match rec {
            RecId::TwoPowPlusOne => (3, 5, 3, -2, 1),
            RecId::ThreeTwoPow => (1, 8, 1, 2, 1),
            RecId::FourSix => (1, 5, 10, -24, 0),
            RecId::ThreePow => (3, 9, 7, -12, 1),
            RecId::DoubleRoot => (1, 6, 6, -9, 0),
            RecId::WrongClaim => (0, 1, 1, 2, 0),
        };
        let (mut x, mut y) = (a0, a1);
        for _ in start..n {
            let z = p * y + q * x;
            x = y;
            y = z;
        }
        let a = x;
        let nn = i128::from(n);
        let c = match rec {
            RecId::TwoPowPlusOne => 2i128.pow(n) + 1,
            RecId::ThreeTwoPow => 3 * 2i128.pow(n - 1) + 2 * (-1i128).pow(n),
            RecId::FourSix => (4i128.pow(n) + 6i128.pow(n)) / 2,
            RecId::ThreePow => 3i128.pow(n),
            RecId::DoubleRoot => (nn + 1) * 3i128.pow(n),
            RecId::WrongClaim => 2i128.pow(n) - 1,
        };
        (a, c)
    }

    #[test]
    fn brute_force_agrees() {
        for rec in ALL {
            let inf = info(rec);
            for n in inf.start..=30 {
                let (a, c) = brute(rec, n);
                let t = terms(rec, n).unwrap();
                assert_eq!(t.last().copied(), Some(a), "{} n={n}", inf.key);
                assert_eq!(closed_form(rec, n).unwrap(), c, "{} n={n}", inf.key);
            }
        }
    }

    #[test]
    fn mismatch_is_first_bad_base_or_first_bad_step() {
        // With the real recurrence the first mismatch is the first bad base, else the first
        // bad step (induction explained).
        for rec in ALL {
            let top = largest_safe_upto(rec);
            for upto in 0..=top {
                let m = first_mismatch(rec, upto).unwrap();
                let pc = proof_check(rec, upto).unwrap();
                let expect = match (pc.first_bad_base, pc.first_bad_step) {
                    (Some(b), _) if b <= upto => Some(b),
                    (_, s) => s,
                };
                assert_eq!(m, expect, "{rec:?} upto={upto}");
            }
        }
    }

    #[test]
    fn step_check_ranges() {
        let r = RecId::TwoPowPlusOne;
        assert_eq!(step_check(r, 1).unwrap(), None);
        assert_eq!(step_check(r, 2).unwrap(), None);
        let s = step_check(r, 3).unwrap().unwrap();
        assert_eq!(
            (s.k, s.at_k, s.at_k_minus_1, s.combined, s.target),
            (2, 5, 3, 9, 9)
        );
        assert!(s.holds);
        assert!(step_check(r, 0).is_err());
        assert!(step_check(r, MAX_UPTO + 1).is_err());
        assert_eq!(step_check(RecId::FourSix, 1).unwrap(), None);
        assert!(step_check(RecId::FourSix, 2).unwrap().is_some());
        // overflow is an error, not a panic
        assert_eq!(
            step_check(RecId::FourSix, MAX_UPTO),
            Err(EngineError::Overflow)
        );
    }

    #[test]
    fn correct_entries_pass_the_proof_check() {
        for rec in ALL {
            let inf = info(rec);
            let top = largest_safe_upto(rec);
            let pc = proof_check(rec, top).unwrap();
            assert_eq!(pc.bases_ok && pc.first_bad_step.is_none(), inf.correct);
            for n in (inf.start + 2)..=top {
                assert_eq!(
                    step_check(rec, n).unwrap().unwrap().holds,
                    inf.correct,
                    "{} {n}",
                    inf.key
                );
            }
        }
    }

    #[test]
    fn keys_are_unique_and_found() {
        for rec in ALL {
            assert_eq!(by_key(info(rec).key), Some(rec));
            assert_eq!(info(rec).id, rec);
        }
        assert_eq!(by_key("nope"), None);
        let mut keys: Vec<_> = ALL.iter().map(|r| info(*r).key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), ALL.len());
    }
}
