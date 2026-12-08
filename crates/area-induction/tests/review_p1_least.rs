//! Independent review tests for the P1 least element finder (Notes §4.1, the
//! well-ordering principle, p. 81): edge cases, overflow boundaries, and brute-force
//! cross-checks of the closed forms, witnesses, member lists and descending chains.

use area_induction::engine::common::{EngineError, Rat, MAX_CHAIN, MAX_SEARCH};
use area_induction::engine::least::{
    closed_form, contains, descending_chain, least_element, members_from_least, non_member_reason,
    smaller_element, witness, NoLeastSpec, SetSpec, MAX_MEMBERS,
};

/// Membership written from the definitions, with plain u128 / i128 arithmetic.
fn naive(spec: &SetSpec, n: u64) -> bool {
    let n = u128::from(n);
    match *spec {
        SetSpec::MultiplesAbove { d, t } => n > u128::from(t) && n % u128::from(d) == 0,
        SetSpec::SquareAbove { t } => n * n > u128::from(t),
        SetSpec::PowerAbove { t } => {
            // 2^n > n t; for n >= 128, 2^n >= 2^128 > n t since n t < 2^128.
            n >= 1 && (n >= 128 || (1u128 << n) > n * u128::from(t))
        }
        SetSpec::LessThan { t } => (n as i128) < i128::from(t),
    }
}

fn naive_least(spec: &SetSpec, upto: u64) -> Option<u64> {
    (0..=upto).find(|&n| naive(spec, n))
}

#[test]
fn closed_form_and_scan_match_naive_on_a_grid() {
    for t in 0u64..=150 {
        let mut specs = vec![SetSpec::SquareAbove { t }, SetSpec::PowerAbove { t }];
        for d in 1u64..=20 {
            specs.push(SetSpec::MultiplesAbove { d, t });
        }
        for s in specs {
            let want = naive_least(&s, 1000);
            assert!(want.is_some(), "{s:?}");
            assert_eq!(closed_form(&s), Ok(want), "{s:?}");
            assert_eq!(least_element(&s, 1000), Ok(want), "{s:?}");
            // the least element is a member and nothing below it is
            let m = want.unwrap_or(0);
            assert_eq!(contains(&s, m), Ok(true));
            for n in 0..m {
                assert_eq!(contains(&s, n), Ok(false), "{s:?} n={n}");
                let r = non_member_reason(&s, n).unwrap();
                assert!(r.is_some_and(|r| !r.is_empty()), "{s:?} n={n}");
            }
            assert_eq!(non_member_reason(&s, m), Ok(None));
        }
    }
}

#[test]
fn contains_matches_naive_everywhere_small() {
    for t in 0u64..=40 {
        for n in 0u64..=300 {
            for s in [
                SetSpec::SquareAbove { t },
                SetSpec::PowerAbove { t },
                SetSpec::MultiplesAbove { d: 3, t },
                SetSpec::MultiplesAbove { d: 1, t },
            ] {
                assert_eq!(contains(&s, n), Ok(naive(&s, n)), "{s:?} n={n}");
            }
        }
    }
    for t in -10i64..=10 {
        for n in 0u64..=20 {
            let s = SetSpec::LessThan { t };
            assert_eq!(contains(&s, n), Ok(naive(&s, n)), "{s:?} n={n}");
        }
    }
}

#[test]
fn scan_cap_boundary() {
    // least is 21: cap 20 finds nothing (an error, not "empty"), cap 21 finds it
    let s = SetSpec::MultiplesAbove { d: 7, t: 20 };
    assert!(matches!(
        least_element(&s, 20),
        Err(EngineError::OutOfRange(_))
    ));
    assert_eq!(least_element(&s, 21), Ok(Some(21)));
    assert!(least_element(&s, MAX_SEARCH).is_ok());
    assert!(matches!(
        least_element(&s, MAX_SEARCH + 1),
        Err(EngineError::OutOfRange(_))
    ));
    assert!(matches!(
        least_element(&s, u64::MAX),
        Err(EngineError::OutOfRange(_))
    ));
    // least exactly MAX_SEARCH: the full scan finds it
    let s = SetSpec::MultiplesAbove {
        d: MAX_SEARCH,
        t: MAX_SEARCH - 1,
    };
    assert_eq!(least_element(&s, MAX_SEARCH), Ok(Some(MAX_SEARCH)));
    let s = SetSpec::MultiplesAbove {
        d: 1,
        t: MAX_SEARCH,
    };
    assert!(matches!(
        least_element(&s, MAX_SEARCH),
        Err(EngineError::OutOfRange(_))
    ));
    assert_eq!(closed_form(&s), Ok(Some(MAX_SEARCH + 1)));
    // cap 0
    assert_eq!(least_element(&SetSpec::LessThan { t: 1 }, 0), Ok(Some(0)));
    assert_eq!(least_element(&SetSpec::LessThan { t: 0 }, 0), Ok(None));
    assert!(matches!(
        least_element(&SetSpec::SquareAbove { t: 0 }, 0),
        Err(EngineError::OutOfRange(_))
    ));
}

#[test]
fn empty_set_only_for_n_below_nonpositive() {
    for t in [i64::MIN, -1_000_000_000_000, -1, 0] {
        let s = SetSpec::LessThan { t };
        assert_eq!(closed_form(&s), Ok(None));
        assert_eq!(least_element(&s, MAX_SEARCH), Ok(None));
        assert_eq!(witness(&s), Ok(None));
        assert_eq!(members_from_least(&s, MAX_MEMBERS), Ok(vec![]));
        assert_eq!(contains(&s, 0), Ok(false));
        assert_eq!(contains(&s, u64::MAX), Ok(false));
    }
    for t in [1i64, 2, 1_000_000_000_000, i64::MAX] {
        let s = SetSpec::LessThan { t };
        assert_eq!(closed_form(&s), Ok(Some(0)));
        let mem = members_from_least(&s, MAX_MEMBERS).unwrap();
        let want: Vec<u64> = (0..u64::try_from(t).unwrap().min(MAX_MEMBERS as u64)).collect();
        assert_eq!(mem, want, "t={t}");
    }
    // the other three kinds are never empty, even at the extremes
    for t in [0u64, 1, u64::MAX / 2] {
        for s in [SetSpec::SquareAbove { t }, SetSpec::PowerAbove { t }] {
            assert!(matches!(closed_form(&s), Ok(Some(_))), "{s:?}");
        }
    }
}

#[test]
fn d_zero_is_rejected_everywhere() {
    for t in [0u64, 5, u64::MAX] {
        let s = SetSpec::MultiplesAbove { d: 0, t };
        assert!(matches!(closed_form(&s), Err(EngineError::Invalid(_))));
        assert!(matches!(
            least_element(&s, 10),
            Err(EngineError::Invalid(_))
        ));
        assert!(matches!(witness(&s), Err(EngineError::Invalid(_))));
        assert!(matches!(contains(&s, 0), Err(EngineError::Invalid(_))));
        assert!(matches!(
            members_from_least(&s, 2),
            Err(EngineError::Invalid(_))
        ));
        assert!(matches!(
            non_member_reason(&s, 3),
            Err(EngineError::Invalid(_))
        ));
    }
}

#[test]
fn overflow_boundaries() {
    // d (floor(t/d) + 1) just fits / just overflows
    let max = u64::MAX;
    assert_eq!(
        closed_form(&SetSpec::MultiplesAbove { d: max, t: max - 1 }),
        Ok(Some(max))
    );
    assert_eq!(
        closed_form(&SetSpec::MultiplesAbove { d: max, t: max }),
        Err(EngineError::Overflow)
    );
    assert_eq!(
        closed_form(&SetSpec::MultiplesAbove { d: 2, t: max - 2 }),
        Ok(Some(max - 1))
    );
    assert_eq!(
        closed_form(&SetSpec::MultiplesAbove { d: 2, t: max - 1 }),
        Err(EngineError::Overflow)
    );
    // squares: (2^32)^2 = 2^64 > u64::MAX, so the least is 2^32 for the largest t
    assert_eq!(
        closed_form(&SetSpec::SquareAbove { t: max }),
        Ok(Some(1 << 32))
    );
    let sq = (1u64 << 32) - 1;
    assert_eq!(
        closed_form(&SetSpec::SquareAbove { t: sq * sq }),
        Ok(Some(1 << 32))
    );
    assert_eq!(
        closed_form(&SetSpec::SquareAbove { t: sq * sq - 1 }),
        Ok(Some(sq))
    );
    // contains at u64::MAX never panics
    for s in [
        SetSpec::SquareAbove { t: max },
        SetSpec::PowerAbove { t: max },
        SetSpec::MultiplesAbove { d: max, t: 0 },
        SetSpec::LessThan { t: i64::MAX },
    ] {
        let _ = contains(&s, max);
        let _ = non_member_reason(&s, max);
        let _ = members_from_least(&s, MAX_MEMBERS);
        let _ = witness(&s);
    }
    assert!(matches!(
        members_from_least(&SetSpec::SquareAbove { t: 0 }, MAX_MEMBERS + 1),
        Err(EngineError::OutOfRange(_))
    ));
}

#[test]
fn power_set_extreme_t_matches_exact_comparison() {
    // brute-force the power set's least element for large t, with exact u128 arithmetic
    for t in [
        u64::MAX,
        u64::MAX - 1,
        1 << 63,
        1_000_000_000_000,
        1 << 40,
        (1 << 40) + 1,
    ] {
        let s = SetSpec::PowerAbove { t };
        let want = naive_least(&s, 200);
        assert_eq!(closed_form(&s), Ok(want), "t={t}");
        let m = want.unwrap();
        assert!(naive(&s, m) && !naive(&s, m - 1), "t={t}");
    }
}

#[test]
fn witnesses_are_members_at_or_above_the_least() {
    for t in (0u64..=500).chain([1_000_000_000_000, (1 << 32) - 1]) {
        for s in [
            SetSpec::SquareAbove { t },
            SetSpec::PowerAbove { t },
            SetSpec::MultiplesAbove { d: 1, t },
            SetSpec::MultiplesAbove { d: 13, t },
            SetSpec::MultiplesAbove { d: 1_000_000, t },
        ] {
            let w = witness(&s).unwrap().unwrap();
            assert!(naive(&s, w), "{s:?} w={w}");
            assert!(closed_form(&s).unwrap().unwrap() <= w, "{s:?}");
        }
    }
}

#[test]
fn members_are_the_smallest_members_in_order() {
    for t in 0u64..=60 {
        for s in [
            SetSpec::SquareAbove { t },
            SetSpec::PowerAbove { t },
            SetSpec::MultiplesAbove { d: 1, t },
            SetSpec::MultiplesAbove { d: 9, t },
        ] {
            for count in [0usize, 1, 6, MAX_MEMBERS] {
                let want: Vec<u64> = (0..=2000).filter(|&n| naive(&s, n)).take(count).collect();
                assert_eq!(members_from_least(&s, count), Ok(want), "{s:?} {count}");
            }
        }
    }
}

#[test]
fn reasons_are_true_statements() {
    let s = SetSpec::MultiplesAbove { d: 7, t: 15 };
    // 16..=20 are above 15 but not multiples of 7
    for n in 16..=20u64 {
        let r = non_member_reason(&s, n).unwrap().unwrap();
        assert!(r.contains(&format!("{n} = 7·2 + {}", n - 14)), "{r}");
    }
    assert_eq!(
        non_member_reason(&s, 14),
        Ok(Some("14 is not above 15".to_string()))
    );
    assert_eq!(
        non_member_reason(&SetSpec::SquareAbove { t: 50 }, 7),
        Ok(Some("7² = 49 ≤ 50".to_string()))
    );
    assert_eq!(
        non_member_reason(&SetSpec::LessThan { t: 0 }, 0),
        Ok(Some("0 < 0 is false".to_string()))
    );
    assert_eq!(
        non_member_reason(&SetSpec::PowerAbove { t: 100 }, 9),
        Ok(Some("2^9 = 512 ≤ 9·100 = 900".to_string()))
    );
}

#[test]
fn chains_strictly_decrease_and_stay_in_the_set() {
    for t in [i64::MIN, -5, 0, 1, 3, i64::MAX] {
        let spec = NoLeastSpec::IntegersBelow { t };
        let c = descending_chain(&spec, MAX_CHAIN).unwrap();
        assert_eq!(c.len(), MAX_CHAIN);
        assert_eq!(c[0].as_integer(), Some(i128::from(t) - 1));
        for w in c.windows(2) {
            assert_eq!(w[1].compare(&w[0]), Ok(std::cmp::Ordering::Less));
        }
        for x in &c {
            assert!(x.as_integer().unwrap() < i128::from(t));
        }
    }
    let c = descending_chain(&NoLeastSpec::ReciprocalsOfPositive, MAX_CHAIN).unwrap();
    for (i, x) in c.iter().enumerate() {
        assert_eq!(*x, Rat::new(1, i as i128 + 1).unwrap());
        assert_eq!(
            x.compare(&Rat::from_int(0)),
            Ok(std::cmp::Ordering::Greater)
        );
    }
    assert!(matches!(
        descending_chain(&NoLeastSpec::IntegersBelow { t: 0 }, MAX_CHAIN + 1),
        Err(EngineError::OutOfRange(_))
    ));
    // non-members are rejected; extremes are errors, never panics
    let r = NoLeastSpec::ReciprocalsOfPositive;
    assert!(smaller_element(&r, &Rat::from_int(0)).is_err());
    assert!(smaller_element(&r, &Rat::from_int(2)).is_err());
    assert!(smaller_element(&r, &Rat::new(-1, 2).unwrap()).is_err());
    assert!(smaller_element(&r, &Rat::new(1, i128::MAX).unwrap()).is_err());
    let z = NoLeastSpec::IntegersBelow { t: 0 };
    assert!(smaller_element(&z, &Rat::from_int(i128::MIN)).is_err());
    assert!(smaller_element(&z, &Rat::from_int(0)).is_err());
}
