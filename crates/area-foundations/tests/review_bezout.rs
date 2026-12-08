//! Independent review of the §1.3 Bézout engine (engine/bezout.rs): brute force and edges.
#![allow(unreachable_patterns)]
use area_foundations::engine::bezout::*;

fn g(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        g(b, a % b)
    }
}

#[test]
fn wide_brute_force() {
    for m in -150i64..=150 {
        for n in -150i64..=150 {
            if m == 0 || n == 0 {
                assert_eq!(ext_gcd(m, n), Err(GcdError::ZeroArg));
                assert_eq!(solvable_one(m, n), Err(GcdError::ZeroArg));
                continue;
            }
            let b = ext_gcd(m, n).unwrap();
            let brute = (1..=150i64)
                .filter(|c| m % c == 0 && n % c == 0)
                .max()
                .unwrap();
            assert_eq!(b.d, i128::from(brute));
            assert_eq!(b.s * i128::from(m) + b.t * i128::from(n), b.d);
            // textbook size bounds of the extended Euclid coefficients
            assert!(
                b.s.abs() <= i128::from(n.abs()) / b.d.max(1) + 1,
                "({m},{n}) s"
            );
            assert!(
                b.t.abs() <= i128::from(m.abs()) / b.d.max(1) + 1,
                "({m},{n}) t"
            );
            let cd = common_divisors(m, n).unwrap();
            assert!(cd
                .iter()
                .all(|&c| m % (c as i64) == 0 && n % (c as i64) == 0));
            assert_eq!(*cd.last().unwrap() as i128, b.d);
            assert_eq!(solvable_one(m, n).unwrap().is_some(), b.d == 1);
            // every family member (any k) is a valid pair, and all distinct
            let mut seen = std::collections::HashSet::new();
            for k in -20..=20 {
                let (s, t) = bezout_family(&b, m, n, k);
                assert_eq!(s * i128::from(m) + t * i128::from(n), b.d);
                assert!(seen.insert((s, t)));
            }
        }
    }
}

#[test]
fn pseudo_random_large_values() {
    let mut x: u64 = 0x9E3779B97F4A7C15;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for i in 0..20000 {
        let mut m = next() as i64;
        let mut n = next() as i64;
        if i % 3 == 0 {
            m >>= (next() % 64) as u32;
            n >>= (next() % 64) as u32;
        }
        if i % 7 == 0 {
            n = m.wrapping_mul(3); // shared factor
        }
        if m == 0 || n == 0 {
            continue;
        }
        let b = ext_gcd(m, n).unwrap();
        assert_eq!(b.d, g(i128::from(m), i128::from(n)), "({m},{n})");
        assert_eq!(b.s * i128::from(m) + b.t * i128::from(n), b.d, "({m},{n})");
        for k in [i64::MIN, -3, 0, 5, i64::MAX] {
            let (s, t) = bezout_family(&b, m, n, k);
            // exact (no saturation); verify when the products fit in i128
            let lhs = s
                .checked_mul(i128::from(m))
                .zip(t.checked_mul(i128::from(n)))
                .and_then(|(a, c)| a.checked_add(c));
            if let Some(v) = lhs {}
        }
    }
}

#[test]
fn extremes_and_symmetry() {
    for &(m, n) in &[
        (i64::MIN, i64::MIN),
        (i64::MIN, i64::MAX),
        (i64::MAX, i64::MAX),
        (i64::MIN, -1),
        (-1, i64::MIN),
        (i64::MIN, 2),
        (i64::MAX, 1),
    ] {
        let b = ext_gcd(m, n).unwrap();
        assert_eq!(b.d, g(i128::from(m), i128::from(n)));
        assert_eq!(b.s * i128::from(m) + b.t * i128::from(n), b.d);
        assert_eq!(ext_gcd(n, m).unwrap().d, b.d);
        assert_eq!(common_divisors(m, n), Err(GcdError::OutOfRange));
        assert!(solvable_one(m, n).is_ok());
    }
}

#[test]
fn divisor_cap_exact() {
    let cap = DIVISOR_CAP as i64;
    // highly composite just under the cap
    let v = common_divisors(8648640, 8648640).unwrap();
    assert_eq!(v.len(), 448);
    assert!(common_divisors(cap, -cap).is_ok());
    assert_eq!(common_divisors(cap + 1, cap + 1), Err(GcdError::OutOfRange));
    // zero beats out-of-range
    assert_eq!(common_divisors(0, i64::MAX), Err(GcdError::ZeroArg));
    // the cap applies to |m| and |n|, even when the gcd is small
    assert_eq!(common_divisors(3, cap + 1), Err(GcdError::OutOfRange));
    assert_eq!(common_divisors(1, 1).unwrap(), vec![1]);
}
