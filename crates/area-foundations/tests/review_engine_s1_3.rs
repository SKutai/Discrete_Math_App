//! Independent review of the §1.3 division engine (d2): edge cases and
//! brute-force comparison over ranges the author did not use.

use area_foundations::engine::division::*;

fn dv(m: i64, n: i64) -> Result<(i64, i64), DivError> {
    divide(m, n).map(|d| (d.q, d.r))
}

/// Independent oracle in i128: smallest r >= 0 with (m - r) divisible by n.
fn oracle(m: i128, n: i128) -> (i128, i128) {
    let a = n.abs();
    let mut r = m % a;
    if r < 0 {
        r += a;
    }
    ((m - r) / n, r)
}

#[test]
fn wide_brute_force_small_ranges() {
    // ranges beyond the author's (-60..=60, +-12)
    for m in -300i64..=300 {
        for n in (-40i64..=-1).chain(1..=40) {
            let d = divide(m, n).unwrap();
            let (q, r) = oracle(m as i128, n as i128);
            assert_eq!((d.q as i128, d.r as i128), (q, r), "m={m} n={n}");
            assert_eq!(d.beyond_notes, n < 0);
            assert!(0 <= d.r && (d.r as i128) < (n as i128).abs());
            assert_eq!(n as i128 * d.q as i128 + d.r as i128, m as i128);
            assert!(check_pair(m, n, d.q, d.r).all());
            // uniqueness: neighbours fail
            let c = check_pair(m, n, d.q + 1, d.r - n);
            assert!(c.identity && !c.all(), "m={m} n={n}");
            // every other r in 0..|n| fails the identity (uniqueness)
            for r2 in 0..n.abs() {
                if r2 != d.r {
                    assert_ne!((m - r2) % n, 0, "two solutions m={m} n={n}");
                }
            }
        }
    }
}

#[test]
fn large_values_match_i128_oracle() {
    let vals: Vec<i64> = {
        let mut v = vec![
            0,
            1,
            -1,
            2,
            -2,
            i64::MAX,
            i64::MIN,
            i64::MAX - 1,
            i64::MIN + 1,
        ];
        for k in [31u32, 32, 33, 62, 63] {
            for d in [-1i64, 0, 1] {
                v.push((1i64 << k.min(62)) + d);
                v.push(-(1i64 << k.min(62)) + d);
            }
        }
        v.push(1_000_000_007);
        v.push(-1_000_000_007);
        v
    };
    for &m in &vals {
        for &n in &vals {
            if n == 0 {
                assert_eq!(dv(m, n), Err(DivError::ZeroDivisor));
                continue;
            }
            let (q, r) = oracle(m as i128, n as i128);
            match dv(m, n) {
                Ok((a, b)) => assert_eq!((a as i128, b as i128), (q, r), "m={m} n={n}"),
                Err(DivError::Overflow) => {
                    assert!(q > i64::MAX as i128 || q < i64::MIN as i128, "m={m} n={n}")
                }
                Err(e) => panic!("unexpected {e:?} m={m} n={n}"),
            }
        }
    }
}

#[test]
fn overflow_is_only_min_by_minus_one() {
    assert_eq!(dv(i64::MIN, -1), Err(DivError::Overflow));
    for m in [i64::MIN + 1, -1, 0, 1, i64::MAX] {
        assert!(divide(m, -1).is_ok());
    }
    assert!(divide(i64::MIN, -2).is_ok());
    assert_eq!(dv(i64::MIN, -2), Ok((1i64 << 62, 0)));
    assert_eq!(dv(i64::MIN, i64::MIN), Ok((1, 0)));
    assert_eq!(dv(i64::MIN + 1, i64::MIN), Ok((1, 1)));
    assert_eq!(dv(i64::MAX, i64::MIN), Ok((0, i64::MAX)));
    // r = |n| - 1 for n = i64::MIN would be i64::MAX: fits; check_pair copes
    let d = divide(-1, i64::MIN).unwrap();
    assert_eq!((d.q, d.r), (1, i64::MAX));
    assert!(check_pair(-1, i64::MIN, d.q, d.r).all());
}

#[test]
fn zero_and_n_equals_one() {
    for n in [-5i64, -1, 1, 5, i64::MAX, i64::MIN] {
        let d = divide(0, n).unwrap();
        assert_eq!((d.q, d.r), (0, 0), "n={n}");
    }
    for m in [i64::MIN, -3, 0, 3, i64::MAX] {
        assert_eq!(dv(m, 1), Ok((m, 0)));
    }
    for m in [i64::MIN, i64::MIN + 1, -3, 0, 3, i64::MAX] {
        assert_eq!(dv(0, 0).is_err(), true);
        assert_eq!(divide(m, 0), Err(DivError::ZeroDivisor));
    }
}

#[test]
fn check_pair_never_overflows_and_is_exact() {
    let ex = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for &m in &ex {
        for &n in &ex {
            for &q in &ex {
                for &r in &ex {
                    let c = check_pair(m, n, q, r);
                    assert_eq!(
                        c.identity,
                        (n as i128) * (q as i128) + (r as i128) == m as i128
                    );
                    assert_eq!(c.r_nonneg, r >= 0);
                    assert_eq!(c.r_below_n, n != 0 && (r as i128) < (n as i128).abs());
                    assert_eq!(c.all(), c.identity && c.r_nonneg && c.r_below_n);
                }
            }
        }
    }
    // n = 0 can never be all-true
    assert!(!check_pair(0, 0, 0, 0).all());
    assert!(!check_pair(5, 0, 7, 5).all());
}

#[test]
fn multiples_around_contract() {
    // every k in 0..=5, extremes included; ascending, step |n|, m in middle bracket
    for k in 0..=MAX_AROUND {
        for &m in &[i64::MIN, -1, 0, 1, 77, i64::MAX] {
            for &n in &[i64::MIN, -7, -1, 1, 2, 7, i64::MAX] {
                match multiples_around(m, n, k) {
                    Ok(t) => {
                        let kk = k as usize;
                        assert_eq!(t.len(), 2 * kk + 2, "m={m} n={n} k={k}");
                        let step = (n as i128).abs();
                        assert!(t.windows(2).all(|w| w[1] - w[0] == step));
                        assert!(t[kk] <= m as i128 && (m as i128) < t[kk + 1]);
                        assert!(t.iter().all(|v| v % (n as i128) == 0));
                    }
                    Err(e) => {
                        assert_eq!((m, n, e), (i64::MIN, -1, DivError::Overflow));
                    }
                }
            }
        }
    }
    assert_eq!(multiples_around(5, 0, 0), Err(DivError::ZeroDivisor));
    // cap boundary: error order. zero divisor with k over cap -> OutOfRange first
    assert_eq!(multiples_around(5, 0, 6), Err(DivError::OutOfRange));
    assert_eq!(
        multiples_around(5, 3, MAX_AROUND + 1),
        Err(DivError::OutOfRange)
    );
    assert!(multiples_around(5, 3, MAX_AROUND).is_ok());
}

#[test]
fn messages_nonempty_and_distinct() {
    let ms = [
        DivError::ZeroDivisor.message(),
        DivError::Overflow.message(),
        DivError::OutOfRange.message(),
    ];
    assert!(ms.iter().all(|m| !m.is_empty()));
    assert_ne!(ms[0], ms[1]);
    assert_ne!(ms[1], ms[2]);
}
