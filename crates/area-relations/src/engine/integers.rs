//! Integer relations and congruence (Notes §1.1, Definition 1.1.0.5, p. 7: divisibility; Notes §3.2,
//! Example 3.2.0.2, p. 68: congruence mod n; Definition 3.2.0.5, pp. 70–71: ℤ_n; Notes §3.3, p. 77).
//! All arithmetic is done in `i128`, so no input (including `i64::MIN` and `i64::MAX`) overflows.

use super::relation::{EngineError, Relation, MAX_N};

fn check_modulus(n: i64) -> Result<i128, EngineError> {
    if n <= 0 {
        Err(EngineError::BadModulus(n))
    } else {
        Ok(n as i128)
    }
}

/// `b ∣ a` (Notes §1.1, Definition 1.1.0.5, p. 7, C8): the FIRST argument is the divisor, and
/// `a = b·n` for an integer `n`. A zero divisor never divides: `0 ∤ 0`, while `b ∣ 0` for `b ≠ 0`.
pub fn divides(b: i64, a: i64) -> bool {
    b != 0 && (a as i128).rem_euclid(b as i128) == 0
}

/// The integer `c` with `c·n = a − b`, if there is one (Notes §3.2, Example 3.2.0.2, p. 68, C10);
/// it may exceed the `i64` range, hence `i128`. Errors with `BadModulus(n)` unless `n > 0`.
pub fn congruence_quotient(a: i64, b: i64, n: i64) -> Result<Option<i128>, EngineError> {
    let m = check_modulus(n)?;
    let d = a as i128 - b as i128;
    Ok(if d.rem_euclid(m) == 0 {
        Some(d / m)
    } else {
        None
    })
}

/// `a ≡ b mod n`, i.e. some integer `c` has `c·n = a − b` (Notes §3.2, Example 3.2.0.2, p. 68, C10).
/// The modulus `n = 1` is allowed; `n ≤ 0` gives `BadModulus(n)`.
pub fn congruent(a: i64, b: i64, n: i64) -> Result<bool, EngineError> {
    Ok(congruence_quotient(a, b, n)?.is_some())
}

/// The canonical representative of `[a]_n` in `0..n−1` (Notes §3.2, Definition 3.2.0.5, pp. 70–71,
/// C12), computed with `rem_euclid`. `n ≤ 0` gives `BadModulus(n)`.
pub fn canonical_rep(a: i64, n: i64) -> Result<i64, EngineError> {
    let m = check_modulus(n)?;
    Ok((a as i128).rem_euclid(m) as i64)
}

/// The elements of the class `[a]_n` (Notes §3.2, Definition 3.2.0.4, p. 70) that lie in `lo..=hi`,
/// in increasing order. `n ≤ 0` gives `BadModulus(n)`; `lo > hi` or `hi − lo > 10_000` gives `BadWindow`.
pub fn class_in_window(a: i64, n: i64, lo: i64, hi: i64) -> Result<Vec<i64>, EngineError> {
    let m = check_modulus(n)?;
    if lo > hi || hi as i128 - lo as i128 > 10_000 {
        return Err(EngineError::BadWindow);
    }
    let mut x = lo as i128 + (a as i128 - lo as i128).rem_euclid(m);
    let mut out = Vec::new();
    while x <= hi as i128 {
        out.push(x as i64);
        x += m;
    }
    Ok(out)
}

/// A rule `a Rule b` defining a relation on the integers (Notes §3.1, Examples of relations, pp.
/// 63–66; Notes §3.2, Example 3.2.0.2, p. 68). Moduli are checked when the rule is evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// `a ≡ b mod n` (Notes §3.2, Example 3.2.0.2, p. 68).
    CongruentMod(i64),
    /// `a ∣ b` with the convention of Notes §1.1, Definition 1.1.0.5, p. 7 (C8): `0` divides nothing.
    Divides,
    /// `a ≤ b`.
    LessEq,
    /// `a < b`.
    Less,
    /// `a ≥ b`.
    GreaterEq,
    /// `a·b > 0`.
    ProductPositive,
    /// `a·b` is even (`0` is even).
    ProductEven,
    /// `b = 2^k·a` for some integer `k ≥ 0` (Notes §3.1, Example 3.1.0.7, p. 66, in the 2^k form).
    PowerOfTwoMultiple,
    /// `b = 3^k·a` for some integer `k ≥ 0` (our variant of Example 3.1.0.7, C20, C22).
    PowerOfThreeMultiple,
    /// `|a| = |b|`.
    SameAbs,
    /// `a ∣ b` or `b ∣ a` (Notes §1.1, Definition 1.1.0.5, p. 7, C8).
    DividesEitherWay,
    /// `n ∣ (a + b)` (Notes §1.1, Definition 1.1.0.5, p. 7, C8); `n ≤ 0` is a bad modulus.
    SumDivisibleBy(i64),
}

/// Whether `b = base^k·a` for some integer `k ≥ 0`. For `a = 0` this means `b = 0`.
fn power_multiple(a: i64, b: i64, base: i128) -> bool {
    let (a, b) = (a as i128, b as i128);
    if a == 0 {
        return b == 0;
    }
    if b.rem_euclid(a) != 0 {
        return false;
    }
    let mut q = b / a;
    if q <= 0 {
        return false;
    }
    while q.rem_euclid(base) == 0 {
        q /= base;
    }
    q == 1
}

/// Whether `a Rule b` holds (see [`Rule`]; Notes §3.1, p. 63 and Remark 3.1.0.2, p. 64). The only
/// error is `BadModulus` for `CongruentMod(n)` or `SumDivisibleBy(n)` with `n ≤ 0`.
pub fn rule_holds(rule: &Rule, a: i64, b: i64) -> Result<bool, EngineError> {
    Ok(match *rule {
        Rule::CongruentMod(n) => congruent(a, b, n)?,
        Rule::Divides => divides(a, b),
        Rule::LessEq => a <= b,
        Rule::Less => a < b,
        Rule::GreaterEq => a >= b,
        Rule::ProductPositive => (a as i128) * (b as i128) > 0,
        Rule::ProductEven => a.rem_euclid(2) == 0 || b.rem_euclid(2) == 0,
        Rule::PowerOfTwoMultiple => power_multiple(a, b, 2),
        Rule::PowerOfThreeMultiple => power_multiple(a, b, 3),
        Rule::SameAbs => a.unsigned_abs() == b.unsigned_abs(),
        Rule::DividesEitherWay => divides(a, b) || divides(b, a),
        Rule::SumDivisibleBy(n) => {
            let m = check_modulus(n)?;
            (a as i128 + b as i128).rem_euclid(m) == 0
        }
    })
}

/// Tabulates a rule on the window `lo..=hi` (Notes §3.1, Remark 3.1.0.2, p. 64): returns the integers
/// `lo, …, hi` and the relation on their positions with `i R j` iff `x_i Rule x_j` (rows are first
/// coordinates, C21). `lo > hi` gives `BadWindow`; more than [`MAX_N`] integers gives `TooLarge`.
pub fn tabulate(rule: &Rule, lo: i64, hi: i64) -> Result<(Vec<i64>, Relation), EngineError> {
    if lo > hi {
        return Err(EngineError::BadWindow);
    }
    let count = hi as i128 - lo as i128 + 1;
    if count > MAX_N as i128 {
        return Err(EngineError::TooLarge(
            usize::try_from(count).unwrap_or(usize::MAX),
        ));
    }
    let xs: Vec<i64> = (lo..=hi).collect();
    let mut r = Relation::empty(xs.len())?;
    for (i, &a) in xs.iter().enumerate() {
        for (j, &b) in xs.iter().enumerate() {
            if rule_holds(rule, a, b)? {
                r.set(i, j, true);
            }
        }
    }
    Ok((xs, r))
}

/// Addition in ℤ_n: `[a] + [b] = [a + b]`, returned as the representative in `0..n−1` (Notes §3.3,
/// Proposition 3.3.0.6, pp. 77–78). `n ≤ 0` gives `BadModulus(n)`.
pub fn zn_add(a: i64, b: i64, n: i64) -> Result<i64, EngineError> {
    let m = check_modulus(n)?;
    Ok((a as i128 + b as i128).rem_euclid(m) as i64)
}

/// Multiplication in ℤ_n: `[a]·[b] = [a·b]`, as the representative in `0..n−1` (Notes §3.3, p. 78,
/// the multiplication analogue of Proposition 3.3.0.6). `n ≤ 0` gives `BadModulus(n)`.
pub fn zn_mul(a: i64, b: i64, n: i64) -> Result<i64, EngineError> {
    let m = check_modulus(n)?;
    Ok((a as i128 * b as i128).rem_euclid(m) as i64)
}

/// All ordered pairs `(a, b)` with `1 ≤ a, b ≤ n−1` and `[a]·[b] = [0]` in ℤ_n (zero divisors; extra,
/// not in the notes; Notes §3.3, p. 77 for ℤ_n), in lexicographic order. `n ≤ 0` gives
/// `BadModulus(n)`; `n > 1000` gives `TooLarge(n)`.
pub fn zero_divisor_pairs(n: i64) -> Result<Vec<(i64, i64)>, EngineError> {
    check_modulus(n)?;
    if n > 1000 {
        return Err(EngineError::TooLarge(n as usize));
    }
    let mut out = Vec::new();
    for a in 1..n {
        for b in 1..n {
            if (a * b).rem_euclid(n) == 0 {
                out.push((a, b));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTREMES: [i64; 17] = [
        i64::MIN,
        i64::MIN + 1,
        -1_000_000_007,
        -10,
        -7,
        -4,
        -3,
        -2,
        -1,
        0,
        1,
        2,
        3,
        5,
        12,
        i64::MAX - 1,
        i64::MAX,
    ];

    #[test]
    fn divides_convention() {
        assert!(!divides(0, 0));
        assert!(!divides(0, 5));
        assert!(divides(3, 0));
        assert!(divides(-3, 0));
        assert!(divides(3, 9) && divides(-3, 9) && divides(3, -9));
        assert!(!divides(3, 10));
        assert!(divides(1, i64::MIN) && divides(-1, i64::MIN) && divides(i64::MIN, i64::MIN));
        assert!(!divides(i64::MIN, i64::MAX));
        assert!(divides(i64::MAX, i64::MAX) && !divides(2, i64::MAX));
    }

    #[test]
    fn congruence_specifics() {
        assert_eq!(congruent(-4, 2, 3), Ok(true));
        assert_eq!(congruence_quotient(-4, 2, 3), Ok(Some(-2)));
        assert_eq!(congruent(1, 2, 3), Ok(false));
        assert_eq!(congruence_quotient(1, 2, 3), Ok(None));
        assert_eq!(congruent(i64::MIN, i64::MAX, 1), Ok(true));
        assert_eq!(
            congruence_quotient(i64::MIN, i64::MAX, 1),
            Ok(Some(-(u64::MAX as i128)))
        );
        assert_eq!(congruent(0, 0, 5), Ok(true));
        for n in [0, -1, -5, i64::MIN] {
            assert_eq!(congruent(1, 1, n), Err(EngineError::BadModulus(n)));
            assert_eq!(
                congruence_quotient(1, 1, n),
                Err(EngineError::BadModulus(n))
            );
            assert_eq!(canonical_rep(1, n), Err(EngineError::BadModulus(n)));
            assert_eq!(class_in_window(1, n, 0, 1), Err(EngineError::BadModulus(n)));
            assert_eq!(zn_add(1, 1, n), Err(EngineError::BadModulus(n)));
            assert_eq!(zn_mul(1, 1, n), Err(EngineError::BadModulus(n)));
            assert_eq!(zero_divisor_pairs(n), Err(EngineError::BadModulus(n)));
            assert_eq!(
                rule_holds(&Rule::CongruentMod(n), 1, 1),
                Err(EngineError::BadModulus(n))
            );
            assert_eq!(
                rule_holds(&Rule::SumDivisibleBy(n), 1, 1),
                Err(EngineError::BadModulus(n))
            );
            assert_eq!(
                tabulate(&Rule::SumDivisibleBy(n), 0, 2).map(|_| ()),
                Err(EngineError::BadModulus(n))
            );
        }
    }

    #[test]
    fn congruent_vs_brute_force() {
        for &n in &[1i64, 2, 3, 7, i64::MAX] {
            for &a in &EXTREMES {
                for &b in &EXTREMES {
                    let brute = (a as i128 - b as i128) % (n as i128) == 0;
                    assert_eq!(congruent(a, b, n), Ok(brute), "{a} {b} {n}");
                    if let Ok(Some(c)) = congruence_quotient(a, b, n) {
                        assert_eq!(c * n as i128, a as i128 - b as i128);
                    }
                }
            }
        }
        for n in 1..=9i64 {
            for a in -30..=30i64 {
                for b in -30..=30i64 {
                    assert_eq!(congruent(a, b, n), Ok((a - b) % n == 0));
                }
            }
        }
    }

    #[test]
    fn canonical_reps() {
        assert_eq!(canonical_rep(-4, 3), Ok(2));
        assert_eq!(canonical_rep(7, 3), Ok(1));
        assert_eq!(canonical_rep(5, 1), Ok(0));
        assert_eq!(canonical_rep(i64::MIN, i64::MAX), Ok(i64::MAX - 1));
        assert_eq!(canonical_rep(i64::MAX, i64::MAX), Ok(0));
        for &n in &[1i64, 2, 3, 7, i64::MAX] {
            for &a in &EXTREMES {
                let r = canonical_rep(a, n).unwrap();
                assert!(r >= 0 && r < n);
                assert_eq!(congruent(a, r, n), Ok(true));
            }
        }
    }

    #[test]
    fn windows() {
        assert_eq!(class_in_window(2, 3, -5, 8), Ok(vec![-4, -1, 2, 5, 8]));
        assert_eq!(class_in_window(0, 1, 3, 5), Ok(vec![3, 4, 5]));
        assert_eq!(class_in_window(1, 5, 2, 4), Ok(vec![]));
        assert_eq!(class_in_window(1, 5, 4, 3), Err(EngineError::BadWindow));
        assert_eq!(
            class_in_window(1, 5, 0, 10_001),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            class_in_window(1, 5, i64::MIN, i64::MAX),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            class_in_window(0, 1, 0, 10_000).map(|v| v.len()),
            Ok(10_001)
        );
        // extremes
        assert_eq!(
            class_in_window(i64::MAX, 2, i64::MAX - 4, i64::MAX),
            Ok(vec![i64::MAX - 4, i64::MAX - 2, i64::MAX])
        );
        assert_eq!(
            class_in_window(i64::MIN, 4, i64::MIN, i64::MIN + 9),
            Ok(vec![i64::MIN, i64::MIN + 4, i64::MIN + 8])
        );
        assert_eq!(
            class_in_window(5, i64::MAX, i64::MAX - 3, i64::MAX),
            Ok(vec![])
        );
        assert_eq!(
            class_in_window(i64::MAX, i64::MAX, i64::MAX, i64::MAX),
            Ok(vec![i64::MAX])
        );
        // brute force
        for n in 1..=7i64 {
            for a in -9..=9i64 {
                let got = class_in_window(a, n, -12, 12).unwrap();
                let want: Vec<i64> = (-12..=12).filter(|&x| (x - a) % n == 0).collect();
                assert_eq!(got, want);
            }
        }
    }

    /// Independent formulas for each rule (no shared helper with the implementation).
    fn direct(rule: &Rule, a: i64, b: i64) -> bool {
        let (a, b) = (a as i128, b as i128);
        match *rule {
            Rule::CongruentMod(n) => (a - b) % n as i128 == 0,
            Rule::Divides => a != 0 && b % a == 0,
            Rule::LessEq => a <= b,
            Rule::Less => a < b,
            Rule::GreaterEq => a >= b,
            Rule::ProductPositive => (a > 0 && b > 0) || (a < 0 && b < 0),
            Rule::ProductEven => (a * b) % 2 == 0,
            Rule::PowerOfTwoMultiple => (0..=70u32).any(|k| 2i128.pow(k) * a == b),
            Rule::PowerOfThreeMultiple => (0..=70u32).any(|k| 3i128.pow(k) * a == b),
            Rule::SameAbs => a == b || a == -b,
            Rule::DividesEitherWay => (a != 0 && b % a == 0) || (b != 0 && a % b == 0),
            Rule::SumDivisibleBy(n) => (a + b) % n as i128 == 0,
        }
    }

    fn all_rules() -> Vec<Rule> {
        vec![
            Rule::CongruentMod(1),
            Rule::CongruentMod(3),
            Rule::CongruentMod(5),
            Rule::Divides,
            Rule::LessEq,
            Rule::Less,
            Rule::GreaterEq,
            Rule::ProductPositive,
            Rule::ProductEven,
            Rule::PowerOfTwoMultiple,
            Rule::PowerOfThreeMultiple,
            Rule::SameAbs,
            Rule::DividesEitherWay,
            Rule::SumDivisibleBy(1),
            Rule::SumDivisibleBy(4),
        ]
    }

    #[test]
    fn tabulate_vs_direct() {
        for rule in all_rules() {
            for (lo, hi) in [(-6i64, 5i64), (0, 11), (-12, -1), (3, 3)] {
                let (xs, r) = tabulate(&rule, lo, hi).unwrap();
                assert_eq!(xs, (lo..=hi).collect::<Vec<_>>());
                assert_eq!(r.n(), xs.len());
                for (i, &a) in xs.iter().enumerate() {
                    for (j, &b) in xs.iter().enumerate() {
                        assert_eq!(r.contains(i, j), direct(&rule, a, b), "{rule:?} {a} {b}");
                        assert_eq!(rule_holds(&rule, a, b), Ok(direct(&rule, a, b)));
                    }
                }
            }
        }
        // wide grid including a = 0 and negatives
        for rule in all_rules() {
            for a in -20..=20i64 {
                for b in -70..=70i64 {
                    assert_eq!(
                        rule_holds(&rule, a, b),
                        Ok(direct(&rule, a, b)),
                        "{rule:?} {a} {b}"
                    );
                }
            }
        }
    }

    #[test]
    fn rule_specifics() {
        use Rule::*;
        let h = |r: Rule, a, b| rule_holds(&r, a, b).unwrap();
        assert!(h(Divides, 3, 0) && !h(Divides, 0, 0) && !h(Divides, 0, 3));
        assert!(
            h(PowerOfTwoMultiple, 0, 0)
                && !h(PowerOfTwoMultiple, 0, 4)
                && !h(PowerOfTwoMultiple, 4, 0)
        );
        assert!(
            h(PowerOfTwoMultiple, -3, -12)
                && !h(PowerOfTwoMultiple, -3, 12)
                && !h(PowerOfTwoMultiple, 3, 6 * 2 + 1)
        );
        assert!(
            h(PowerOfTwoMultiple, 5, 5)
                && !h(PowerOfTwoMultiple, 8, 4)
                && !h(PowerOfTwoMultiple, 2, 6)
        );
        assert!(h(PowerOfThreeMultiple, 0, 0) && !h(PowerOfThreeMultiple, 0, 3));
        assert!(
            h(PowerOfThreeMultiple, -2, -18)
                && !h(PowerOfThreeMultiple, -2, 18)
                && !h(PowerOfThreeMultiple, 2, 12)
        );
        assert!(h(PowerOfThreeMultiple, 7, 7) && !h(PowerOfThreeMultiple, 9, 3));
        assert!(
            h(SumDivisibleBy(3), 1, 2)
                && h(SumDivisibleBy(3), -1, 1)
                && !h(SumDivisibleBy(3), 1, 1)
        );
        assert!(h(SumDivisibleBy(1), 5, 8));
        assert!(h(ProductEven, 0, 3) && h(ProductEven, -2, 3) && !h(ProductEven, 3, -5));
        assert!(h(SameAbs, i64::MIN, i64::MIN) && !h(SameAbs, i64::MIN, i64::MAX));
        assert!(h(ProductPositive, i64::MIN, i64::MIN) && !h(ProductPositive, 0, 0));
        assert!(
            h(SumDivisibleBy(i64::MAX), i64::MAX, 0)
                && h(SumDivisibleBy(i64::MAX), i64::MAX, i64::MAX)
        );
        assert!(h(DividesEitherWay, 0, 5) && !h(DividesEitherWay, 0, 0));
        // power rules at the extremes never overflow
        assert!(!h(PowerOfTwoMultiple, 1, i64::MAX) && h(PowerOfTwoMultiple, 1, 1 << 62));
        assert!(!h(PowerOfTwoMultiple, -1, i64::MIN + 1) && h(PowerOfTwoMultiple, -1, i64::MIN));
        assert!(
            h(PowerOfTwoMultiple, i64::MIN, i64::MIN) && !h(PowerOfTwoMultiple, i64::MIN, i64::MAX)
        );
        assert!(h(PowerOfThreeMultiple, 1, 4052555153018976267));
        // the relations themselves (Notes §3.1, Ex 3.1.0.7 in 3^k form): reflexive, antisymmetric except none at 0
        let (_, r) = tabulate(&PowerOfThreeMultiple, 0, 9).unwrap();
        assert!(r.contains(0, 0) && r.contains(1, 3) && r.contains(1, 9) && !r.contains(3, 1));
    }

    #[test]
    fn tabulate_windows() {
        assert_eq!(
            tabulate(&Rule::LessEq, 2, 1).map(|_| ()),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            tabulate(&Rule::LessEq, 0, 12).map(|_| ()),
            Err(EngineError::TooLarge(13))
        );
        assert_eq!(tabulate(&Rule::LessEq, 0, 11).map(|t| t.1.n()), Ok(12));
        assert_eq!(
            tabulate(&Rule::LessEq, i64::MIN, i64::MAX).map(|_| ()),
            Err(EngineError::TooLarge(usize::MAX))
        );
        let (xs, r) = tabulate(&Rule::Less, i64::MAX - 2, i64::MAX).unwrap();
        assert_eq!(xs, vec![i64::MAX - 2, i64::MAX - 1, i64::MAX]);
        assert_eq!(r.len(), 3);
        let (xs, r) = tabulate(&Rule::CongruentMod(1), i64::MIN, i64::MIN + 1).unwrap();
        assert_eq!((xs.len(), r.len()), (2, 4));
    }

    #[test]
    fn zn_arithmetic() {
        assert_eq!(zn_add(5, 4, 7), Ok(2));
        assert_eq!(zn_add(-1, -1, 7), Ok(5));
        assert_eq!(zn_mul(-3, 5, 7), Ok(6));
        assert_eq!(zn_add(i64::MAX, i64::MAX, 1), Ok(0));
        assert_eq!(
            zn_mul(i64::MIN, i64::MIN, i64::MAX),
            Ok(((i64::MIN as i128 * i64::MIN as i128).rem_euclid(i64::MAX as i128)) as i64)
        );
        assert_eq!(zn_mul(i64::MAX, i64::MAX, i64::MAX), Ok(0));
        for n in 1..=12i64 {
            for a in -15..=15i64 {
                for b in -15..=15i64 {
                    let s = zn_add(a, b, n).unwrap();
                    let p = zn_mul(a, b, n).unwrap();
                    assert!((0..n).contains(&s) && (0..n).contains(&p));
                    assert_eq!(s, (a + b).rem_euclid(n));
                    assert_eq!(p, (a * b).rem_euclid(n));
                    // well-definedness (Prop 3.3.0.6): shifting representatives by multiples of n
                    assert_eq!(zn_add(a + 3 * n, b - 2 * n, n), Ok(s));
                    assert_eq!(zn_mul(a + 3 * n, b - 2 * n, n), Ok(p));
                }
            }
        }
    }

    #[test]
    fn zero_divisors() {
        assert_eq!(zero_divisor_pairs(1), Ok(vec![]));
        assert_eq!(zero_divisor_pairs(2), Ok(vec![]));
        assert_eq!(zero_divisor_pairs(7), Ok(vec![]));
        assert_eq!(zero_divisor_pairs(4), Ok(vec![(2, 2)]));
        assert_eq!(
            zero_divisor_pairs(6),
            Ok(vec![(2, 3), (3, 2), (3, 4), (4, 3)])
        );
        assert_eq!(zero_divisor_pairs(1001), Err(EngineError::TooLarge(1001)));
        assert_eq!(
            zero_divisor_pairs(i64::MAX),
            Err(EngineError::TooLarge(i64::MAX as usize))
        );
        assert!(zero_divisor_pairs(1000).unwrap().len() > 1000);
        // prime modulus: none; composite: some
        for n in 2..=60i64 {
            let prime = (2..n).all(|d| n % d != 0);
            assert_eq!(zero_divisor_pairs(n).unwrap().is_empty(), prime, "{n}");
        }
    }

    // ================= adversarial tests (independent review) =================
    const WILD: [i64; 21] = [
        i64::MIN,
        i64::MIN + 1,
        i64::MIN + 2,
        -(1 << 62) - 1,
        -(1 << 62),
        -4052555153018976267,
        -12,
        -3,
        -2,
        -1,
        0,
        1,
        2,
        3,
        12,
        4052555153018976267,
        1 << 62,
        (1 << 62) + 1,
        i64::MAX - 2,
        i64::MAX - 1,
        i64::MAX,
    ];

    /// Oracle for the power rules that stays inside i128 without any helper from the implementation.
    fn power_oracle(a: i64, b: i64, base: i128) -> bool {
        let (a, b) = (a as i128, b as i128);
        let mut p: i128 = 1;
        for _ in 0..=70 {
            match p.checked_mul(a) {
                Some(v) if v == b => return true,
                Some(_) => {}
                None => return false,
            }
            match p.checked_mul(base) {
                Some(q) => p = q,
                None => return false,
            }
        }
        false
    }

    fn oracle(rule: &Rule, a: i64, b: i64) -> bool {
        let (ai, bi) = (a as i128, b as i128);
        match *rule {
            Rule::CongruentMod(n) => (ai - bi) % n as i128 == 0,
            Rule::Divides => ai != 0 && bi % ai == 0,
            Rule::LessEq => a <= b,
            Rule::Less => a < b,
            Rule::GreaterEq => a >= b,
            Rule::ProductPositive => ai * bi > 0,
            Rule::ProductEven => (ai * bi) % 2 == 0,
            Rule::PowerOfTwoMultiple => power_oracle(a, b, 2),
            Rule::PowerOfThreeMultiple => power_oracle(a, b, 3),
            Rule::SameAbs => ai.abs() == bi.abs(),
            Rule::DividesEitherWay => (ai != 0 && bi % ai == 0) || (bi != 0 && ai % bi == 0),
            Rule::SumDivisibleBy(n) => (ai + bi) % n as i128 == 0,
        }
    }

    fn rules_with_moduli(ms: &[i64]) -> Vec<Rule> {
        let mut v = vec![
            Rule::Divides,
            Rule::LessEq,
            Rule::Less,
            Rule::GreaterEq,
            Rule::ProductPositive,
            Rule::ProductEven,
            Rule::PowerOfTwoMultiple,
            Rule::PowerOfThreeMultiple,
            Rule::SameAbs,
            Rule::DividesEitherWay,
        ];
        for &m in ms {
            v.push(Rule::CongruentMod(m));
            v.push(Rule::SumDivisibleBy(m));
        }
        v
    }

    #[test]
    fn adv_every_rule_on_extremes_vs_i128_oracle() {
        for rule in rules_with_moduli(&[1, 2, 3, 1 << 40, i64::MAX]) {
            for &a in &WILD {
                for &b in &WILD {
                    assert_eq!(
                        rule_holds(&rule, a, b),
                        Ok(oracle(&rule, a, b)),
                        "{rule:?} {a} {b}"
                    );
                }
            }
        }
    }

    #[test]
    fn adv_tabulate_windows_at_the_ends_of_i64() {
        let windows = [
            (i64::MIN, i64::MIN + 11),
            (i64::MIN, i64::MIN),
            (i64::MAX - 11, i64::MAX),
            (i64::MAX, i64::MAX),
            (-6, 5),
            (-1, 1),
            (0, 0),
        ];
        for rule in rules_with_moduli(&[1, 7, i64::MAX]) {
            for &(lo, hi) in &windows {
                let (xs, r) = tabulate(&rule, lo, hi).unwrap();
                assert_eq!(xs.len(), (hi as i128 - lo as i128 + 1) as usize);
                assert_eq!(xs[0], lo);
                assert_eq!(*xs.last().unwrap(), hi);
                assert_eq!(r.n(), xs.len());
                for (i, &a) in xs.iter().enumerate() {
                    for (j, &b) in xs.iter().enumerate() {
                        assert_eq!(r.contains(i, j), oracle(&rule, a, b), "{rule:?} {a} {b}");
                    }
                }
            }
        }
        // sizes: exactly MAX_N is fine, MAX_N + 1 is TooLarge, lo > hi is BadWindow, for any rule
        for rule in rules_with_moduli(&[3]) {
            assert!(tabulate(&rule, 0, MAX_N as i64 - 1).is_ok());
            assert_eq!(
                tabulate(&rule, 0, MAX_N as i64).map(|_| ()),
                Err(EngineError::TooLarge(MAX_N + 1))
            );
            assert_eq!(
                tabulate(&rule, i64::MAX - MAX_N as i64, i64::MAX).map(|_| ()),
                Err(EngineError::TooLarge(MAX_N + 1))
            );
            assert_eq!(
                tabulate(&rule, 1, 0).map(|_| ()),
                Err(EngineError::BadWindow)
            );
            assert_eq!(
                tabulate(&rule, i64::MAX, i64::MIN).map(|_| ()),
                Err(EngineError::BadWindow)
            );
        }
        // a bad modulus is reported even for a single-element window
        assert_eq!(
            tabulate(&Rule::CongruentMod(0), 5, 5).map(|_| ()),
            Err(EngineError::BadModulus(0))
        );
    }

    #[test]
    fn adv_modulus_one_and_max() {
        for &a in &WILD {
            assert_eq!(canonical_rep(a, 1), Ok(0));
            assert_eq!(zn_add(a, a, 1), Ok(0));
            assert_eq!(zn_mul(a, a, 1), Ok(0));
            for &b in &WILD {
                assert_eq!(congruent(a, b, 1), Ok(true));
                assert_eq!(
                    congruence_quotient(a, b, 1),
                    Ok(Some(a as i128 - b as i128))
                );
                assert_eq!(zn_add(a, b, 1), Ok(0));
            }
            let r = canonical_rep(a, i64::MAX).unwrap();
            assert_eq!(r as i128, (a as i128).rem_euclid(i64::MAX as i128));
            assert!((0..i64::MAX).contains(&r));
        }
        // every residue pair mod i64::MAX, checked with i128
        for &a in &WILD {
            for &b in &WILD {
                let n = i64::MAX;
                assert_eq!(
                    zn_add(a, b, n).unwrap() as i128,
                    (a as i128 + b as i128).rem_euclid(n as i128)
                );
                assert_eq!(
                    zn_mul(a, b, n).unwrap() as i128,
                    (a as i128 * b as i128).rem_euclid(n as i128)
                );
                let q = congruence_quotient(a, b, n).unwrap();
                assert_eq!(q.is_some(), (a as i128 - b as i128) % (n as i128) == 0);
            }
        }
        assert_eq!(congruence_quotient(i64::MAX, -1, i64::MAX), Ok(None));
        assert_eq!(congruence_quotient(i64::MAX, 0, i64::MAX), Ok(Some(1)));
        assert_eq!(congruence_quotient(i64::MIN, i64::MAX, i64::MAX), Ok(None));
        assert_eq!(
            congruence_quotient(i64::MIN + 1, i64::MAX, i64::MAX),
            Ok(Some(-2))
        );
    }

    #[test]
    fn adv_divides_matrix() {
        for &b in &WILD {
            for &a in &WILD {
                let want = b != 0 && (a as i128) % (b as i128) == 0;
                assert_eq!(divides(b, a), want, "{b} | {a}");
            }
            assert_eq!(divides(b, 0), b != 0);
            assert_eq!(divides(0, b), false);
            if b != 0 {
                assert!(divides(b, b));
            }
        }
        assert!(
            divides(-1, i64::MIN)
                && divides(i64::MIN, 0)
                && !divides(0, i64::MIN)
                && !divides(0, 0)
        );
    }

    #[test]
    fn adv_windows_vs_brute_force() {
        // class_in_window against filtering the whole window, with extreme anchors
        for &n in &[1i64, 2, 3, 10, 1000, i64::MAX] {
            for &a in &WILD {
                for &(lo, hi) in &[
                    (0i64, 0i64),
                    (-5, 5),
                    (0, 10_000),
                    (i64::MIN, i64::MIN + 50),
                    (i64::MAX - 50, i64::MAX),
                    (-10_000, 0),
                ] {
                    let got = class_in_window(a, n, lo, hi).unwrap();
                    let want: Vec<i64> = (lo..=hi)
                        .filter(|&x| (x as i128 - a as i128) % n as i128 == 0)
                        .collect();
                    assert_eq!(got, want, "a={a} n={n} [{lo},{hi}]");
                }
            }
        }
        // empty and degenerate windows
        assert_eq!(class_in_window(5, 3, 5, 5), Ok(vec![5]));
        assert_eq!(class_in_window(5, 3, 6, 6), Ok(vec![]));
        assert_eq!(class_in_window(0, 3, 1, 0), Err(EngineError::BadWindow));
        assert_eq!(
            class_in_window(0, 3, i64::MAX, i64::MIN),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            class_in_window(0, 3, 0, 10_001),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            class_in_window(0, 3, -10_001, 0),
            Err(EngineError::BadWindow)
        );
        assert_eq!(
            class_in_window(0, 3, -5_000, 5_000).map(|v| v.len()),
            Ok(3333)
        );
        // modulus is validated before the window
        assert_eq!(class_in_window(0, 0, 1, 0), Err(EngineError::BadModulus(0)));
    }

    #[test]
    fn adv_zero_divisors_vs_brute() {
        for n in [1i64, 2, 3, 4, 12, 30, 97, 100, 999, 1000] {
            let got = zero_divisor_pairs(n).unwrap();
            let mut want = Vec::new();
            for a in 1..n {
                for b in 1..n {
                    if (a * b) % n == 0 {
                        want.push((a, b));
                    }
                }
            }
            assert_eq!(got, want, "n={n}");
            assert!(got.iter().all(|&(a, b)| zn_mul(a, b, n) == Ok(0)));
        }
        assert_eq!(zero_divisor_pairs(0), Err(EngineError::BadModulus(0)));
        assert_eq!(
            zero_divisor_pairs(i64::MIN),
            Err(EngineError::BadModulus(i64::MIN))
        );
        assert_eq!(zero_divisor_pairs(1001), Err(EngineError::TooLarge(1001)));
    }

    #[test]
    fn adv_power_rules_edge_cases() {
        for rule in [Rule::PowerOfTwoMultiple, Rule::PowerOfThreeMultiple] {
            let base: i64 = if rule == Rule::PowerOfTwoMultiple {
                2
            } else {
                3
            };
            // 0 relates only to 0; nothing nonzero relates to 0
            assert_eq!(rule_holds(&rule, 0, 0), Ok(true));
            for &x in &WILD {
                if x != 0 {
                    assert_eq!(rule_holds(&rule, 0, x), Ok(false));
                    assert_eq!(rule_holds(&rule, x, 0), Ok(false));
                    assert_eq!(rule_holds(&rule, x, x), Ok(true));
                    // sign must match: b = base^k * a with k >= 0 never flips the sign
                    if x != i64::MIN {
                        assert_eq!(rule_holds(&rule, x, -x), Ok(false));
                    }
                }
            }
            // k = 1 and k = 2 for negatives, and not-a-power quotients
            assert_eq!(rule_holds(&rule, -5, -5 * base), Ok(true));
            assert_eq!(rule_holds(&rule, -5, -5 * base * base), Ok(true));
            assert_eq!(rule_holds(&rule, -5, -5 * (base + 1)), Ok(false));
            assert_eq!(rule_holds(&rule, -5 * base, -5), Ok(false));
            assert_eq!(rule_holds(&rule, 1, 0), Ok(false));
            assert_eq!(rule_holds(&rule, 1, -1), Ok(false));
            assert_eq!(rule_holds(&rule, i64::MIN, i64::MIN), Ok(true));
            assert_eq!(rule_holds(&rule, i64::MIN, i64::MAX), Ok(false));
            assert_eq!(rule_holds(&rule, i64::MAX, i64::MIN), Ok(false));
            // largest legal powers
            let top = if base == 2 {
                1i64 << 62
            } else {
                4052555153018976267
            };
            assert_eq!(rule_holds(&rule, 1, top), Ok(true));
            assert_eq!(rule_holds(&rule, 1, top - 1), Ok(false));
            assert_eq!(rule_holds(&rule, -1, -top), Ok(true));
        }
        // 6 = 2^k * 1 is false (6 is not a power of two) and 6 = 3^k * 1 is false
        assert_eq!(rule_holds(&Rule::PowerOfTwoMultiple, 1, 6), Ok(false));
        assert_eq!(rule_holds(&Rule::PowerOfThreeMultiple, 1, 6), Ok(false));
        assert_eq!(rule_holds(&Rule::PowerOfTwoMultiple, 3, 6), Ok(true));
        assert_eq!(rule_holds(&Rule::PowerOfThreeMultiple, 2, 6), Ok(true));
        // tabulated on a window with 0 and negatives: row 0 and column 0 hold only at (0,0)
        for rule in [Rule::PowerOfTwoMultiple, Rule::PowerOfThreeMultiple] {
            let (xs, r) = tabulate(&rule, -5, 6).unwrap();
            let z = xs.iter().position(|&x| x == 0).unwrap();
            for i in 0..xs.len() {
                assert_eq!(r.contains(z, i), i == z);
                assert_eq!(r.contains(i, z), i == z);
            }
            // reflexive and antisymmetric on this window (the Ex 3.1.0.7 pattern), never symmetric
            assert!(
                super::super::properties::check(&r, super::super::properties::Property::Reflexive)
                    == super::super::properties::Verdict::Holds { vacuous: false }
            );
        }
    }
}
