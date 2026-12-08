//! Integer predicates `P(n)` for the contrapositive lab (§1.5): a fixed menu, and the
//! counterexamples to `P ⇒ Q` and to `∼Q ⇒ ∼P` over a window of integers.
//!
//! Everything is total: no overflow (all arithmetic is in `i128`), no panics.

/// The smallest integer the lab scans.
pub const SCAN_LO: i64 = -50;
/// The largest integer the lab scans.
pub const SCAN_HI: i64 = 50;

/// A predicate on one integer `n` from the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntPred {
    Even,
    Odd,
    Div3,
    Div4,
    Prime,
    Positive,
    Negative,
    SqEven,
    SqOdd,
    /// `n² < 0`: true for no integer.
    SqNegative,
    /// `n² ≥ 0`: true for every integer.
    SqNonNegative,
    SqGt25,
}

impl IntPred {
    /// The whole menu, in display order.
    pub const ALL: [IntPred; 12] = [
        IntPred::Even,
        IntPred::Odd,
        IntPred::Div3,
        IntPred::Div4,
        IntPred::Prime,
        IntPred::Positive,
        IntPred::Negative,
        IntPred::SqEven,
        IntPred::SqOdd,
        IntPred::SqNegative,
        IntPred::SqNonNegative,
        IntPred::SqGt25,
    ];

    /// Stable short id (used in test ids and option values).
    pub fn key(self) -> &'static str {
        match self {
            IntPred::Even => "even",
            IntPred::Odd => "odd",
            IntPred::Div3 => "div3",
            IntPred::Div4 => "div4",
            IntPred::Prime => "prime",
            IntPred::Positive => "positive",
            IntPred::Negative => "negative",
            IntPred::SqEven => "sq-even",
            IntPred::SqOdd => "sq-odd",
            IntPred::SqNegative => "sq-negative",
            IntPred::SqNonNegative => "sq-nonnegative",
            IntPred::SqGt25 => "sq-gt-25",
        }
    }

    /// The predicate with this key.
    pub fn from_key(key: &str) -> Option<IntPred> {
        IntPred::ALL.into_iter().find(|p| p.key() == key)
    }

    /// Plain text, e.g. `n² < 0`.
    pub fn to_text(self) -> &'static str {
        match self {
            IntPred::Even => "n is even",
            IntPred::Odd => "n is odd",
            IntPred::Div3 => "3 | n",
            IntPred::Div4 => "4 | n",
            IntPred::Prime => "n is prime",
            IntPred::Positive => "n > 0",
            IntPred::Negative => "n < 0",
            IntPred::SqEven => "n² is even",
            IntPred::SqOdd => "n² is odd",
            IntPred::SqNegative => "n² < 0",
            IntPred::SqNonNegative => "n² ≥ 0",
            IntPred::SqGt25 => "n² > 25",
        }
    }

    /// TeX of the predicate, without `$`.
    pub fn to_tex(self) -> &'static str {
        match self {
            IntPred::Even => r"n \text{ is even}",
            IntPred::Odd => r"n \text{ is odd}",
            IntPred::Div3 => r"3 \mid n",
            IntPred::Div4 => r"4 \mid n",
            IntPred::Prime => r"n \text{ is prime}",
            IntPred::Positive => r"n > 0",
            IntPred::Negative => r"n < 0",
            IntPred::SqEven => r"n^2 \text{ is even}",
            IntPred::SqOdd => r"n^2 \text{ is odd}",
            IntPred::SqNegative => r"n^2 < 0",
            IntPred::SqNonNegative => r"n^2 \ge 0",
            IntPred::SqGt25 => r"n^2 > 25",
        }
    }

    /// Does the predicate hold at `n`?
    pub fn holds(self, n: i64) -> bool {
        let n = n as i128;
        match self {
            IntPred::Even | IntPred::SqEven => n.rem_euclid(2) == 0,
            IntPred::Odd | IntPred::SqOdd => n.rem_euclid(2) == 1,
            IntPred::Div3 => n.rem_euclid(3) == 0,
            IntPred::Div4 => n.rem_euclid(4) == 0,
            IntPred::Prime => is_prime(n),
            IntPred::Positive => n > 0,
            IntPred::Negative => n < 0,
            IntPred::SqNegative => n * n < 0,
            IntPred::SqNonNegative => n * n >= 0,
            IntPred::SqGt25 => n * n > 25,
        }
    }
}

/// Trial division; only meant for small windows, so anything above 10^12 is reported as not prime.
fn is_prime(n: i128) -> bool {
    if !(2..=1_000_000_000_000).contains(&n) {
        return false;
    }
    let mut d = 2i128;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// What a scan of `P` and `Q` over `lo..=hi` found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contrast {
    pub lo: i64,
    pub hi: i64,
    /// The `n` with `P(n)` true and `Q(n)` false: counterexamples to `P ⇒ Q`.
    pub implication: Vec<i64>,
    /// The `n` with `∼Q(n)` true and `∼P(n)` false: counterexamples to `∼Q ⇒ ∼P`.
    pub contrapositive: Vec<i64>,
    /// How many scanned `n` satisfy `P`.
    pub p_count: usize,
    /// How many scanned `n` satisfy `Q`.
    pub q_count: usize,
    /// How many scanned integers there are.
    pub scanned: usize,
}

impl Contrast {
    /// `P ⇒ Q` holds at every scanned `n`.
    pub fn implication_holds(&self) -> bool {
        self.implication.is_empty()
    }
    /// `P` is false at every scanned `n`, so `P ⇒ Q` holds only vacuously.
    pub fn vacuous(&self) -> bool {
        self.p_count == 0
    }
}

/// Scans `lo..=hi` (empty if `lo > hi`; at most 100 001 integers are examined).
/// The two lists are computed from the two statements separately, each from its own truth values.
pub fn counterexamples(p: IntPred, q: IntPred, lo: i64, hi: i64) -> Contrast {
    let hi = hi.min(lo.saturating_add(100_000));
    let mut c = Contrast {
        lo,
        hi,
        implication: Vec::new(),
        contrapositive: Vec::new(),
        p_count: 0,
        q_count: 0,
        scanned: 0,
    };
    if lo > hi {
        return c;
    }
    for n in lo..=hi {
        let (pn, qn) = (p.holds(n), q.holds(n));
        c.scanned += 1;
        c.p_count += usize::from(pn);
        c.q_count += usize::from(qn);
        // P ⇒ Q is false iff P true and Q false
        if !(!pn || qn) {
            c.implication.push(n);
        }
        // ∼Q ⇒ ∼P is false iff ∼Q true and ∼P false
        let (not_q, not_p) = (!qn, !pn);
        if !(!not_q || not_p) {
            c.contrapositive.push(n);
        }
    }
    c
}

/// The lab's window `[-50, 50]`.
pub fn scan(p: IntPred, q: IntPred) -> Contrast {
    counterexamples(p, q, SCAN_LO, SCAN_HI)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_keys_round_trip() {
        for p in IntPred::ALL {
            assert_eq!(IntPred::from_key(p.key()), Some(p));
            assert!(!p.to_text().is_empty() && !p.to_tex().is_empty());
        }
        assert_eq!(IntPred::from_key("nope"), None);
        let mut keys: Vec<_> = IntPred::ALL.iter().map(|p| p.key()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 12);
    }

    #[test]
    fn predicates_on_edge_values() {
        assert!(IntPred::Even.holds(0) && IntPred::Even.holds(-4) && !IntPred::Even.holds(-3));
        assert!(IntPred::Odd.holds(-3) && IntPred::Odd.holds(1) && !IntPred::Odd.holds(0));
        assert!(IntPred::Div3.holds(0) && IntPred::Div3.holds(-9) && !IntPred::Div3.holds(-10));
        assert!(IntPred::Div4.holds(-8) && !IntPred::Div4.holds(6));
        let primes: Vec<i64> = (-5..=30).filter(|&n| IntPred::Prime.holds(n)).collect();
        assert_eq!(primes, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert!(!IntPred::Positive.holds(0) && !IntPred::Negative.holds(0));
        assert!(IntPred::SqNonNegative.holds(i64::MIN) && !IntPred::SqNegative.holds(i64::MAX));
        assert!(IntPred::SqGt25.holds(-6) && !IntPred::SqGt25.holds(5));
        assert!(IntPred::SqEven.holds(i64::MIN) && IntPred::SqOdd.holds(i64::MIN + 1));
    }

    #[test]
    fn prime_matches_naive_count() {
        let n = (0..=100).filter(|&n| IntPred::Prime.holds(n)).count();
        assert_eq!(n, 25);
    }

    #[test]
    fn lists_are_always_identical() {
        for p in IntPred::ALL {
            for q in IntPred::ALL {
                let c = scan(p, q);
                assert_eq!(c.implication, c.contrapositive, "{p:?} {q:?}");
                assert_eq!(c.scanned, 101);
                // brute force
                let brute: Vec<i64> = (-50..=50).filter(|&n| p.holds(n) && !q.holds(n)).collect();
                assert_eq!(c.implication, brute, "{p:?} {q:?}");
                assert_eq!(c.p_count, (-50..=50).filter(|&n| p.holds(n)).count());
            }
        }
    }

    #[test]
    fn acceptance_cases() {
        // prime but not odd: only 2
        let c = scan(IntPred::Prime, IntPred::Odd);
        assert_eq!(c.implication, vec![2]);
        assert_eq!(c.p_count, 15);
        assert!(!c.vacuous());
        // n² even ⇒ n even: no counterexample, not vacuous
        let c = scan(IntPred::SqEven, IntPred::Even);
        assert!(c.implication_holds() && !c.vacuous());
        assert_eq!(c.p_count, 51);
        // vacuous truth
        let c = scan(IntPred::SqNegative, IntPred::Even);
        assert!(c.implication_holds() && c.vacuous());
        assert_eq!(c.p_count, 0);
        // converse direction is a different statement: even ⇒ 4 | n fails at ±2, ...
        let c = scan(IntPred::Even, IntPred::Div4);
        assert_eq!(c.implication.len(), 26);
        assert!(c.implication.contains(&-50) && c.implication.contains(&2));
        // Q always true: nothing fails
        assert!(scan(IntPred::Prime, IntPred::SqNonNegative).implication_holds());
    }

    #[test]
    fn odd_windows() {
        let c = counterexamples(IntPred::Even, IntPred::Odd, 5, 4);
        assert_eq!(c.scanned, 0);
        assert!(c.vacuous() && c.implication_holds());
        let c = counterexamples(IntPred::Even, IntPred::Odd, i64::MAX - 1, i64::MAX);
        assert_eq!(c.scanned, 2);
        let c = counterexamples(IntPred::Even, IntPred::Odd, i64::MIN, i64::MAX);
        assert_eq!(c.scanned, 100_001);
    }
}
