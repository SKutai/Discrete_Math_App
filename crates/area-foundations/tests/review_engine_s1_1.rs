//! Independent review of the §1.1 definitions engine (d2): edge cases, cap
//! boundaries and brute-force comparison over ranges the author did not use.

use area_foundations::engine::defs::*;

fn naive_divisors(n: i64) -> Vec<u64> {
    let m = n.unsigned_abs();
    (1..=m).filter(|d| m % d == 0).collect()
}

#[test]
fn divides_wide_brute_force() {
    for b in -120i64..=120 {
        for a in -120i64..=120 {
            let got = divides(b, a);
            if b == 0 {
                assert_eq!(got, Divides::Undefined, "b=0 a={a}");
                continue;
            }
            let naive = (-260i128..=260).find(|n| i128::from(b) * n == i128::from(a));
            match (got, naive) {
                (Divides::Yes { n }, Some(m)) => assert_eq!(n, m, "b={b} a={a}"),
                (Divides::No { below, above }, None) => {
                    let m = i128::from(b).abs();
                    let aa = i128::from(a);
                    assert!(below < aa && aa < above, "b={b} a={a}");
                    assert_eq!(above - below, m);
                    assert_eq!(below % m, 0);
                    assert_eq!(above % m, 0);
                }
                other => panic!("b={b} a={a}: {other:?}"),
            }
        }
    }
}

#[test]
fn divides_extremes_never_panic() {
    let vals = [
        i64::MIN,
        i64::MIN + 1,
        -2,
        -1,
        0,
        1,
        2,
        i64::MAX - 1,
        i64::MAX,
    ];
    for &b in &vals {
        for &a in &vals {
            match divides(b, a) {
                Divides::Undefined => assert_eq!(b, 0),
                Divides::Yes { n } => assert_eq!(i128::from(b) * n, i128::from(a)),
                Divides::No { below, above } => {
                    assert!(below < i128::from(a) && i128::from(a) < above);
                    assert_eq!(above - below, i128::from(b).abs());
                }
            }
        }
    }
    assert_eq!(divides(0, 0), Divides::Undefined);
    assert_eq!(divides(0, i64::MIN), Divides::Undefined);
    assert_eq!(divides(i64::MIN, 0), Divides::Yes { n: 0 });
    assert_eq!(divides(-1, i64::MIN), Divides::Yes { n: 1i128 << 63 });
    assert_eq!(
        divides(i64::MIN, -1),
        Divides::No {
            below: -(1i128 << 63),
            above: 0
        }
    );
}

#[test]
fn order_grid_and_extremes() {
    for a in -40i64..=40 {
        for b in -40i64..=40 {
            let c = order(a, b);
            assert_eq!(c.diff, i128::from(a) - i128::from(b));
            assert_eq!(c.ge, a >= b);
            assert_eq!(c.gt, a > b);
            // consistency with Def 1.1.0.4: gt iff ge and diff != 0
            assert_eq!(c.gt, c.ge && c.diff != 0);
        }
    }
    for &a in &[i64::MIN, -1, 0, 1, i64::MAX] {
        for &b in &[i64::MIN, -1, 0, 1, i64::MAX] {
            let c = order(a, b);
            assert_eq!(c.ge, a >= b);
            assert_eq!(c.gt, a > b);
        }
    }
}

#[test]
fn parity_wide_and_extremes() {
    for n in -2000i64..=2000 {
        match parity(n) {
            Parity::Even { k } => {
                assert_eq!(2 * k, i128::from(n));
                assert_eq!(n.rem_euclid(2), 0);
            }
            Parity::Odd { k, l } => {
                assert_eq!(2 * k + 1, i128::from(n));
                assert_eq!(2 * l - 1, i128::from(n));
                assert_eq!(n.rem_euclid(2), 1);
            }
        }
    }
    assert!(matches!(parity(0), Parity::Even { k: 0 }));
    assert!(matches!(parity(-1), Parity::Odd { k: -1, l: 0 }));
    assert!(matches!(parity(i64::MIN), Parity::Even { .. }));
    assert!(matches!(parity(i64::MAX), Parity::Odd { .. }));
    assert!(matches!(parity(i64::MIN + 1), Parity::Odd { .. }));
}

#[test]
fn positive_divisors_wide() {
    for n in -2500i64..=2500 {
        if n == 0 {
            assert_eq!(positive_divisors(0), Err(DefsError::Zero));
        } else {
            assert_eq!(positive_divisors(n), Ok(naive_divisors(n)), "n={n}");
        }
    }
}

#[test]
fn positive_divisors_squares_and_caps() {
    // perfect squares: root must appear exactly once
    for r in 1i64..=60 {
        let d = positive_divisors(r * r).unwrap();
        assert_eq!(d.iter().filter(|&&x| x == r as u64).count(), 1);
        assert!(d.windows(2).all(|w| w[0] < w[1]));
    }
    let cap = MAX_DIVISOR_INPUT as i64;
    assert!(positive_divisors(cap).is_ok());
    assert!(positive_divisors(-cap).is_ok());
    assert_eq!(positive_divisors(cap + 1), Err(DefsError::OutOfRange));
    assert_eq!(positive_divisors(-cap - 1), Err(DefsError::OutOfRange));
    assert_eq!(positive_divisors(i64::MIN), Err(DefsError::OutOfRange));
    assert_eq!(positive_divisors(i64::MAX), Err(DefsError::OutOfRange));
    // a large prime just below the cap
    assert_eq!(
        positive_divisors(999_999_999_989),
        Ok(vec![1, 999_999_999_989])
    );
}

fn naive_class(n: i64) -> Primality {
    if n < 0 {
        return Primality::Neither {
            reason: NeitherReason::Negative,
        };
    }
    if n == 0 {
        return Primality::Neither {
            reason: NeitherReason::Zero,
        };
    }
    if n == 1 {
        return Primality::Neither {
            reason: NeitherReason::One,
        };
    }
    let divs: Vec<u64> = (1..=n as u64).filter(|d| n as u64 % d == 0).collect();
    if divs == vec![1, n as u64] {
        Primality::Prime
    } else {
        let a = divs[1];
        Primality::Composite { a, b: n as u64 / a }
    }
}

#[test]
fn classify_wide_brute_force() {
    for n in -300i64..=12_000 {
        assert_eq!(classify(n), naive_class(n), "n={n}");
    }
}

#[test]
fn classify_conventions_and_caps() {
    assert_eq!(
        classify(0),
        Primality::Neither {
            reason: NeitherReason::Zero
        }
    );
    assert_eq!(
        classify(1),
        Primality::Neither {
            reason: NeitherReason::One
        }
    );
    assert_eq!(
        classify(-1),
        Primality::Neither {
            reason: NeitherReason::Negative
        }
    );
    assert_eq!(classify(2), Primality::Prime);
    assert_eq!(classify(4), Primality::Composite { a: 2, b: 2 });
    assert_eq!(
        classify(-2),
        Primality::Neither {
            reason: NeitherReason::Negative
        }
    );
    // negatives of any size are neither, without searching
    assert_eq!(
        classify(i64::MIN),
        Primality::Neither {
            reason: NeitherReason::Negative
        }
    );
    assert_eq!(classify(i64::MAX), Primality::TooLarge);
    let cap = MAX_DIVISOR_INPUT as i64;
    assert_eq!(
        classify(cap),
        Primality::Composite {
            a: 2,
            b: cap as u64 / 2
        }
    );
    assert_eq!(classify(cap + 1), Primality::TooLarge);
    assert_eq!(classify(999_999_999_989), Primality::Prime);
    // 999_999_999_989 is prime; its neighbour 999_999_999_999 = 3^3 * 37 * 999999001 / ... is composite
    match classify(999_999_999_999) {
        Primality::Composite { a, b } => {
            assert_eq!(a * b, 999_999_999_999);
            assert!(1 < a && a <= b);
        }
        other => panic!("{other:?}"),
    }
    // square of a prime close to sqrt(cap): the loop bound a*a <= m must catch it
    assert_eq!(
        classify(999_983 * 999_983),
        Primality::Composite {
            a: 999_983,
            b: 999_983
        }
    );
}

#[test]
fn gcd_wide_and_caps() {
    fn euclid(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }
    for m in 1i64..=150 {
        for n in 1i64..=150 {
            let g = gcd_by_def(m, n).unwrap();
            assert_eq!(g.d, euclid(m as u64, n as u64), "m={m} n={n}");
            assert_eq!(g.common.last().copied(), Some(g.d));
            assert!(g
                .common
                .iter()
                .all(|d| m as u64 % d == 0 && n as u64 % d == 0));
            let naive: Vec<u64> = (1..=150u64)
                .filter(|d| m as u64 % d == 0 && n as u64 % d == 0)
                .collect();
            assert_eq!(g.common, naive);
        }
    }
    assert_eq!(gcd_by_def(1, 1).unwrap().d, 1);
    for (m, n) in [
        (0, 5),
        (5, 0),
        (0, 0),
        (-4, 6),
        (6, -4),
        (-4, -6),
        (i64::MIN, 5),
        (5, i64::MIN),
        (i64::MIN, i64::MIN),
    ] {
        assert_eq!(gcd_by_def(m, n), Err(DefsError::NotPositive), "{m} {n}");
    }
    let cap = MAX_GCD_INPUT as i64;
    assert_eq!(gcd_by_def(cap, cap).unwrap().d, cap as u64);
    assert_eq!(gcd_by_def(cap + 1, 1), Err(DefsError::OutOfRange));
    assert_eq!(gcd_by_def(1, cap + 1), Err(DefsError::OutOfRange));
    assert_eq!(gcd_by_def(i64::MAX, i64::MAX), Err(DefsError::OutOfRange));
    // not-positive wins over out-of-range only when an argument is <= 0
    assert_eq!(gcd_by_def(0, i64::MAX), Err(DefsError::NotPositive));
}

#[test]
fn abs_piecewise_wide_and_extremes() {
    for x in -500i64..=500 {
        let (br, v) = abs_piecewise(x);
        assert_eq!(v, i128::from(x).abs());
        assert_eq!(br == AbsBranch::NonNegative, x >= 0);
    }
    assert_eq!(abs_piecewise(0), (AbsBranch::NonNegative, 0));
    assert_eq!(abs_piecewise(i64::MIN), (AbsBranch::Negative, 1i128 << 63));
    assert_eq!(
        abs_piecewise(i64::MAX),
        (AbsBranch::NonNegative, i128::from(i64::MAX))
    );
}
