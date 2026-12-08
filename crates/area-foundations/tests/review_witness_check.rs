//! Independent review of the §1.4 witness-check engine (existence.rs): brute force and edges.
#![allow(unreachable_patterns)]
use area_foundations::engine::existence::*;

fn naive_least_divisor(n: i64) -> Option<i64> {
    (2..n).find(|d| n % d == 0)
}

#[test]
fn composite_brute_force_wide() {
    for n in -20..=5000i64 {
        for bound in [-1000, -1, 0, 1, 99, 100, 101, 4999] {
            let v = composite_above(n, bound);
            assert_eq!(v.n, n);
            assert_eq!(v.bound, bound);
            assert_eq!(v.above_bound, n > bound);
            match v.composite {
                Composite::Yes { divisor, cofactor } => {
                    assert_eq!(Some(divisor), naive_least_divisor(n), "{n}");
                    assert_eq!(divisor * cofactor, n);
                    assert!(cofactor > 1 && cofactor < n && divisor <= cofactor);
                    assert_eq!(v.accepted(), n > bound);
                }
                Composite::Prime => {
                    assert!(n >= 2 && naive_least_divisor(n).is_none(), "{n}");
                    assert!(!v.accepted());
                }
                Composite::Neither => {
                    assert!(n <= 1);
                    assert!(!v.accepted());
                }
                _ => panic!("unexpected {n}"),
            }
        }
    }
}

#[test]
fn composite_extremes_and_cap() {
    for n in [i64::MIN, i64::MIN + 1, -1, 0, 1] {
        assert_eq!(composite_above(n, i64::MIN).composite, Composite::Neither);
    }
    assert_eq!(
        composite_above(i64::MAX, i64::MAX).composite,
        Composite::OutOfRange
    );
    assert!(!composite_above(i64::MAX, i64::MAX).accepted());
    assert_eq!(
        composite_above(MAX_CANDIDATE + 1, 0).composite,
        Composite::OutOfRange
    );
    // largest prime below 1e12 and a square of a prime near the cap
    assert_eq!(
        composite_above(999_999_999_989, 0).composite,
        Composite::Prime
    );
    let p = 999_983i64; // prime
    assert_eq!(
        composite_above(p * p, 0).composite,
        Composite::Yes {
            divisor: p,
            cofactor: p
        }
    );
    assert!(composite_above(4, i64::MIN).accepted());
}

#[test]
fn lcm_and_non_divisor() {
    fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 {
            a
        } else {
            gcd(b, a % b)
        }
    }
    let mut l = 1u128;
    for n in 1..=40u32 {
        if n >= 2 {
            l = l / gcd(l, n as u128) * n as u128;
        }
        assert_eq!(lcm_upto(n), Ok(l), "n={n}");
        assert_eq!(first_non_divisor(l as i128, n), None);
    }
    assert_eq!(lcm_upto(0), Err(ExistError::OutOfRange));
    assert_eq!(lcm_upto(41), Err(ExistError::OutOfRange));
    assert_eq!(lcm_upto(u32::MAX), Err(ExistError::OutOfRange));
    for m in [i128::MIN, i128::MAX, -1, 1] {
        let r = first_non_divisor(m, 50);
        let naive = (2..=50u32).find(|&k| m % (k as i128) != 0);
        assert_eq!(r, naive);
    }
}

#[test]
fn representations_brute_force() {
    for m in -40..=40i64 {
        for n in 1..=8i64 {
            for w in 0..=6i64 {
                for ranged in [true, false] {
                    let got = representations(m, n, w, ranged).unwrap();
                    let naive: Vec<(i64, i64)> = (-w..=w)
                        .map(|q| (q, m - q * n))
                        .filter(|&(_, r)| !ranged || (0 <= r && r < n))
                        .collect();
                    assert_eq!(got, naive);
                }
            }
        }
    }
}

#[test]
fn representations_extremes_never_panic() {
    let vals = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
    for &m in &vals {
        for &n in &vals {
            for &w in &[0, 1, MAX_QWIN, MAX_QWIN + 1, -1, i64::MAX, i64::MIN] {
                for ranged in [true, false] {
                    let r = representations(m, n, w, ranged);
                    if n <= 0 {
                        assert_eq!(r, Err(ExistError::NotPositive));
                    } else if !(0..=MAX_QWIN).contains(&w) {
                        assert_eq!(r, Err(ExistError::OutOfRange));
                    } else if let Ok(v) = r {
                        for (q, rr) in v {
                            assert_eq!(q as i128 * n as i128 + rr as i128, m as i128);
                        }
                    }
                }
            }
        }
    }
}

/// FINDING (minor): `first_non_divisor(0, u32::MAX)` scans 4 billion values (about a minute)
/// because the search has no cap const, against the plan's engine rule.
#[test]
#[ignore = "finding: first_non_divisor has no cap on n"]
fn first_non_divisor_huge_n_is_fast() {
    let t = std::time::Instant::now();
    let _ = first_non_divisor(0, u32::MAX);
    assert!(t.elapsed().as_secs() < 2);
}
