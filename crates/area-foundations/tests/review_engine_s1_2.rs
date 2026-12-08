//! Independent review of the §1.2 engine (d2): rat.rs and absval.rs.
//! Edge cases, cap boundaries and brute force over ranges the author did not use.

use area_foundations::engine::absval::*;
use area_foundations::engine::defs::AbsBranch;
use area_foundations::engine::rat::*;
use std::cmp::Ordering;

fn r(n: i128, d: i128) -> Rat {
    Rat::new(n, d).unwrap()
}

/// Independent oracle: compare n1/d1 and n2/d2 (d > 0) by cross-multiplication, small values.
fn oracle_cmp(n1: i128, d1: i128, n2: i128, d2: i128) -> Ordering {
    (n1 * d2).cmp(&(n2 * d1))
}

fn grid(den_max: i128, lim: i128) -> Vec<(i128, i128, Rat)> {
    let mut v = vec![];
    for d in 1..=den_max {
        for n in -lim * d..=lim * d {
            v.push((n, d, r(n, d)));
        }
    }
    v
}

#[test]
fn new_edge_cases() {
    assert_eq!(Rat::new(1, 0), Err(RatError::ZeroDenominator));
    assert_eq!(Rat::new(0, 0), Err(RatError::ZeroDenominator));
    assert_eq!(Rat::new(i128::MIN, 1), Err(RatError::Overflow));
    assert_eq!(Rat::new(i128::MIN, -1), Err(RatError::Overflow));
    assert_eq!(Rat::new(1, i128::MIN), Err(RatError::Overflow));
    assert_eq!(Rat::new(i128::MIN, i128::MIN).unwrap(), r(1, 1));
    assert_eq!(Rat::new(i128::MIN, 2).unwrap().num(), -(1i128 << 126));
    assert_eq!(Rat::new(i128::MIN, 4).unwrap().den(), 1);
    assert_eq!(Rat::new(i128::MAX, -1).unwrap().num(), -i128::MAX);
    assert_eq!(Rat::new(0, i128::MIN).unwrap(), Rat::ZERO);
    assert_eq!(Rat::new(0, -7).unwrap().den(), 1);
    assert_eq!(Rat::from_int(i128::MIN), Err(RatError::Overflow));
    assert_eq!(Rat::from_i64(i64::MIN).num(), i64::MIN as i128);
    assert_eq!(Rat::from_i64(i64::MAX).den(), 1);
    // always reduced, den > 0
    for n in -60i128..=60 {
        for d in (-60i128..=60).filter(|d| *d != 0) {
            let x = r(n, d);
            assert!(x.den() > 0);
            let (mut a, mut b) = (x.num().abs(), x.den());
            while b != 0 {
                (a, b) = (b, a % b);
            }
            assert_eq!(a, if n == 0 { 1 } else { 1 }, "not reduced {n}/{d}");
            assert_eq!(x.num() * d, n * x.den(), "value changed {n}/{d}");
        }
    }
}

#[test]
fn cmp_matches_oracle_on_wide_grid() {
    let g = grid(9, 6);
    for &(n1, d1, a) in &g {
        for &(n2, d2, b) in &g {
            assert_eq!(
                a.cmp(&b),
                oracle_cmp(n1, d1, n2, d2),
                "{n1}/{d1} vs {n2}/{d2}"
            );
            assert_eq!(a == b, oracle_cmp(n1, d1, n2, d2) == Ordering::Equal);
        }
    }
}

#[test]
fn cmp_extremes_do_not_panic_and_are_consistent() {
    let m = i128::MAX;
    let vals = [
        r(m, 1),
        r(-m, 1),
        r(m, 2),
        r(m - 1, m),
        r(m, m - 1),
        r(1, m),
        r(-1, m),
        r(m - 2, m - 1),
        r(m - 1, m - 2),
        Rat::ZERO,
        r(1, 1),
        r(-1, 1),
    ];
    for &a in &vals {
        for &b in &vals {
            let ab = a.cmp(&b);
            assert_eq!(ab, b.cmp(&a).reverse());
            for &c in &vals {
                if ab == Ordering::Less && b.cmp(&c) == Ordering::Less {
                    assert_eq!(a.cmp(&c), Ordering::Less);
                }
            }
        }
    }
    assert!(r(m - 1, m) < r(m, m - 1));
    assert!(r(m - 2, m - 1) < r(m - 1, m));
    assert!(r(-m, 1) < r(-1, m));
}

#[test]
fn arithmetic_matches_oracle() {
    let g = grid(8, 4);
    for &(n1, d1, a) in g.iter().step_by(3) {
        for &(n2, d2, b) in g.iter().step_by(5) {
            assert_eq!(a.checked_add(b).unwrap(), r(n1 * d2 + n2 * d1, d1 * d2));
            assert_eq!(a.checked_sub(b).unwrap(), r(n1 * d2 - n2 * d1, d1 * d2));
            assert_eq!(a.checked_mul(b).unwrap(), r(n1 * n2, d1 * d2));
        }
    }
}

#[test]
fn overflow_boundaries_are_errors_not_panics() {
    let m = i128::MAX;
    let big = r(m, 1);
    assert_eq!(big.checked_add(r(1, 1)), Err(RatError::Overflow));
    assert_eq!((-big).checked_sub(r(1, 1)), Err(RatError::Overflow));
    assert_eq!(big.checked_mul(r(2, 1)), Err(RatError::Overflow));
    assert_eq!(big.checked_mul(r(1, 2)).unwrap(), r(m, 2));
    assert_eq!(big.checked_add(Rat::ZERO).unwrap(), big);
    assert_eq!(big.checked_add(-big).unwrap(), Rat::ZERO);
    assert_eq!(big.checked_mul(big), Err(RatError::Overflow));
    assert_eq!(big.checked_mul(Rat::ZERO).unwrap(), Rat::ZERO);
    assert_eq!((-big).checked_mul(r(1, m)).unwrap(), r(-1, 1));
    // coprime large denominators: lcm overflows
    let a = r(1, m);
    let b = r(1, m - 1);
    assert_eq!(a.checked_add(b), Err(RatError::Overflow));
    assert_eq!(a.checked_mul(b), Err(RatError::Overflow));
    // x + x for largest representable half-values
    // sum that lands exactly on i128::MIN numerator (reduces to overflow, not panic)
    let h = r(-(1i128 << 126), 1);
    let _ = h.checked_add(h); // -2^127 = i128::MIN: must be Err(Overflow), not a panic
    assert_eq!(h.checked_add(h), Err(RatError::Overflow));
    assert_eq!(
        r(1i128 << 126, 1).checked_add(r(1i128 << 126, 1)),
        Err(RatError::Overflow)
    );
}

#[test]
fn neg_abs_signum_zero() {
    assert_eq!(-Rat::ZERO, Rat::ZERO);
    assert_eq!((-Rat::ZERO).num(), 0);
    assert_eq!(Rat::ZERO.signum(), 0);
    assert!(!Rat::ZERO.is_negative());
    assert!(Rat::ZERO.is_zero() && Rat::ZERO.is_integer());
    let m = r(i128::MAX, 1);
    assert_eq!((-m).abs(), m);
    assert_eq!((-(-m)), m);
    assert_eq!(r(-1, i128::MAX).abs(), r(1, i128::MAX));
}

#[test]
fn display_forms() {
    assert_eq!(r(0, -5).to_string(), "0");
    assert_eq!(r(-6, 4).to_string(), "-3/2");
    assert_eq!(r(6, -3).to_string(), "-2");
    assert_eq!(r(i128::MAX, 1).to_string(), i128::MAX.to_string());
}

#[test]
fn parse_accepts() {
    let ok = |s: &str, n: i128, d: i128| {
        assert_eq!(parse_rat(s), Ok(r(n, d)), "{s:?}");
    };
    ok("0", 0, 1);
    ok("-0", 0, 1);
    ok("+0", 0, 1);
    ok("-0.0", 0, 1);
    ok("  7  ", 7, 1);
    ok("\t7\n", 7, 1);
    ok("−3", -3, 1);
    ok("-3", -3, 1);
    ok("+3", 3, 1);
    ok("7/4", 7, 4);
    ok("-7/4", -7, 4);
    ok("7/-4", -7, 4);
    ok("-7/-4", 7, 4);
    ok("−7/4", -7, 4);
    ok("6/-4", -3, 2);
    ok("0/5", 0, 1);
    ok("0/-5", 0, 1);
    ok("-0.25", -1, 4);
    ok(".5", 1, 2);
    ok("5.", 5, 1);
    ok("0.125", 1, 8);
    ok("1.5/0.5", 3, 1);
    ok("1 / 2", 1, 2);
    ok("007", 7, 1);
    ok("2.50", 5, 2);
    ok(&"9".repeat(30), 10i128.pow(30) - 1, 1);
    ok(&format!("-{}", "9".repeat(30)), -(10i128.pow(30) - 1), 1);
    ok(&format!("{0}/{0}", "9".repeat(30)), 1, 1);
    ok(&format!("0.{}1", "0".repeat(28)), 1, 10i128.pow(29));
}

#[test]
fn parse_rejects() {
    let err = |s: &str, e: RatError| assert_eq!(parse_rat(s), Err(e), "{s:?}");
    err("", RatError::Empty);
    err("   ", RatError::Empty);
    err("\t\n", RatError::Empty);
    err("1/0", RatError::ZeroDenominator);
    err("0/0", RatError::ZeroDenominator);
    err("1/-0", RatError::ZeroDenominator);
    err("1/0.0", RatError::ZeroDenominator);
    err("1/ 0", RatError::ZeroDenominator);
    for bad in [
        "abc", "-", "+", ".", "-.", "--1", "+-1", "-+1", "1e3", "1E3", "0x10", "1,5", "1 000",
        "1/", "/2", "/", "1/2/3", "1//2", "- 5", "1.2.3", "NaN", "inf", "∞", "½", "١٢", "5%",
        "(5)", "１２", "1/a", "--", "−−1", "1/-", "1/+", "3/4x", "1_000",
    ] {
        assert!(
            matches!(parse_rat(bad), Err(RatError::Invalid)),
            "{bad:?} gave {:?}",
            parse_rat(bad)
        );
    }
    // cap: 31 digits is too long, in each part
    let d31 = "1".repeat(31);
    assert_eq!(parse_rat(&d31), Err(RatError::TooLong));
    assert_eq!(parse_rat(&format!("-{d31}")), Err(RatError::TooLong));
    assert_eq!(parse_rat(&format!("1/{d31}")), Err(RatError::TooLong));
    assert_eq!(parse_rat(&format!("{d31}/1")), Err(RatError::TooLong));
    assert_eq!(
        parse_rat(&format!("0.{}", "1".repeat(30))),
        Err(RatError::TooLong)
    );
    assert_eq!(parse_rat(&"1".repeat(40)), Err(RatError::TooLong));
    assert_eq!(parse_rat(&"1".repeat(25_000)), Err(RatError::TooLong));
}

#[test]
fn parse_fraction_of_two_big_parts_never_panics() {
    // two 30-digit parts, decimals with 29 fractional digits: products exceed i128
    let n = "9".repeat(30);
    let cases = [
        format!("{n}/0.{}", "9".repeat(29)),
        format!("0.{}/{n}", "9".repeat(29)),
        format!("{n}.{}/{n}", ""),
        format!("{n}/{n}"),
        format!("-{n}/-{n}"),
        format!("0.{0}/0.{0}", "7".repeat(29)),
        format!("{0}/0.{0}", "7".repeat(29)),
    ];
    for c in &cases {
        match parse_rat(c) {
            Ok(_) | Err(RatError::Overflow) | Err(RatError::TooLong) => {}
            Err(e) => panic!("{c:?}: unexpected {e:?}"),
        }
    }
    // a decimal over a decimal that is mathematically small should still parse (not Overflow)
    assert_eq!(
        parse_rat(&format!("0.{0}/0.{0}", "7".repeat(14))).unwrap(),
        r(1, 1)
    );
}

#[test]
fn parse_never_panics_on_junk() {
    let alphabet: Vec<char> = "0129-+−./ \t eE\u{a0}\u{200b}x∞١".chars().collect();
    // all strings up to length 5 over the alphabet
    let mut idx = vec![0usize; 5];
    for len in 0..=5usize {
        let total = alphabet.len().pow(len as u32);
        for k in 0..total {
            let mut kk = k;
            let mut s = String::new();
            for _ in 0..len {
                s.push(alphabet[kk % alphabet.len()]);
                kk /= alphabet.len();
            }
            let _ = parse_rat(&s);
        }
    }
    idx.clear();
}

#[test]
fn parse_roundtrips_display() {
    for &(n, d, x) in &grid(12, 3) {
        let text = x.to_string();
        assert_eq!(parse_rat(&text), Ok(x), "{n}/{d} via {text}");
        let unicode = text.replace('-', "\u{2212}");
        assert_eq!(parse_rat(&unicode), Ok(x));
    }
    for s in [i128::MAX, -i128::MAX, 10i128.pow(30), 1] {
        // large values print with more than 30 digits and are rejected on re-entry: documented behaviour
        let x = r(s, 1);
        let back = parse_rat(&x.to_string());
        if x.to_string().trim_start_matches('-').len() <= MAX_DIGITS {
            assert_eq!(back, Ok(x));
        } else {
            assert_eq!(back, Err(RatError::TooLong));
        }
    }
}

#[test]
fn abs_case_wide() {
    for &(n, d, x) in &grid(7, 9) {
        let (br, a) = abs_case(x);
        assert_eq!(a, r(n.abs(), d));
        assert!(a >= Rat::ZERO);
        assert_eq!(
            br,
            if n < 0 {
                AbsBranch::Negative
            } else {
                AbsBranch::NonNegative
            }
        );
    }
    assert_eq!(abs_case(Rat::ZERO), (AbsBranch::NonNegative, Rat::ZERO));
    assert_eq!(abs_case(parse_rat("-0").unwrap()).0, AbsBranch::NonNegative);
}

#[test]
fn triangle_wide_grid_thirds_sevenths() {
    // denominators 3, 5, 7 (the author used k/2): a different lattice
    for d in [3i128, 5, 7] {
        let g: Vec<Rat> = (-25i128..=25).map(|k| r(k, d)).collect();
        for &x in &g {
            for &y in &g {
                let t = triangle(x, y).unwrap();
                let lhs = (x.checked_add(y).unwrap()).abs();
                let rhs = x.abs().checked_add(y.abs()).unwrap();
                assert_eq!((t.lhs, t.rhs), (lhs, rhs));
                assert!(t.lhs <= t.rhs, "{x} {y}");
                assert_eq!(t.gap, rhs.checked_sub(lhs).unwrap());
                assert!(t.gap >= Rat::ZERO);
                let xy_nonneg = x.checked_mul(y).unwrap() >= Rat::ZERO;
                assert_eq!(t.equality, xy_nonneg, "x={x} y={y}");
                assert_eq!(same_or_zero_sign(x, y), xy_nonneg, "x={x} y={y}");
                if !t.equality {
                    let m = x.abs().min(y.abs());
                    assert_eq!(t.gap, m.checked_add(m).unwrap());
                    assert_eq!(strict_gap(x, y).unwrap(), t.gap);
                }
                let p = product_case(x, y).unwrap();
                assert_eq!(p.abs_xy, p.abs_x_times_abs_y, "x={x} y={y}");
                let expect = match (x < Rat::ZERO, y < Rat::ZERO) {
                    (false, false) => SignCase::BothNonNeg,
                    (true, true) => SignCase::BothNeg,
                    (false, true) => SignCase::Mixed { swapped: false },
                    (true, false) => SignCase::Mixed { swapped: true },
                };
                assert_eq!(p.case, expect);
                let (s1, s2) = square_lemma(x).unwrap();
                assert_eq!(s1, s2);
                assert_eq!(s1, x.checked_mul(x).unwrap());
            }
        }
    }
}

#[test]
fn zero_cases() {
    let z = Rat::ZERO;
    let t = triangle(z, z).unwrap();
    assert!(t.equality && t.lhs == z && t.rhs == z && t.gap == z);
    let p = product_case(z, z).unwrap();
    assert_eq!(p.case, SignCase::BothNonNeg);
    assert_eq!(p.abs_xy, z);
    // 0 counts as non-negative: 0 with a negative is Mixed, not swapped when x = 0
    assert_eq!(
        product_case(z, r(-4, 1)).unwrap().case,
        SignCase::Mixed { swapped: false }
    );
    assert_eq!(
        product_case(r(-4, 1), z).unwrap().case,
        SignCase::Mixed { swapped: true }
    );
    assert!(triangle(z, r(-4, 1)).unwrap().equality);
    assert!(triangle(r(-4, 1), z).unwrap().equality);
    assert_eq!(square_lemma(z).unwrap(), (z, z));
    assert!(same_or_zero_sign(z, r(-1, 1)) && same_or_zero_sign(r(-1, 1), z));
    assert!(!same_or_zero_sign(r(1, 1), r(-1, 1)));
}

#[test]
fn extremes_in_absval_never_panic() {
    let m = i128::MAX;
    let vals = [
        r(m, 1),
        r(-m, 1),
        r(m, 2),
        r(-m, 3),
        r(1, m),
        r(-1, m),
        r(m - 1, m),
        r(i64::MAX as i128, 1),
        r(i64::MIN as i128, 1),
        Rat::ZERO,
        r(10i128.pow(30) - 1, 1),
        r(-(10i128.pow(30) - 1), 10i128.pow(30) - 2),
    ];
    for &x in &vals {
        let _ = abs_case(x);
        let _ = square_lemma(x);
        for &y in &vals {
            let _ = product_case(x, y);
            let _ = strict_gap(x, y);
            let _ = same_or_zero_sign(x, y);
            if let Ok(t) = triangle(x, y) {
                assert!(t.lhs <= t.rhs);
                assert_eq!(t.equality, same_or_zero_sign(x, y));
            }
        }
    }
    // triangle: x + y overflows but |x| + |y| does too -> Err, never a wrong Ok
    assert_eq!(triangle(r(m, 1), r(m, 1)), Err(RatError::Overflow));
    // opposite signs at the limit: x + y = 0 fits
    let t = triangle(r(m, 1), r(-m, 1));
    assert_eq!(t, Err(RatError::Overflow)); // |x|+|y| = 2m does not fit
                                            // 30-digit inputs from the UI: x = 99..9, y = -99..9
    let big = parse_rat(&"9".repeat(30)).unwrap();
    let t = triangle(big, -big).unwrap();
    assert_eq!(t.lhs, Rat::ZERO);
    assert_eq!(strict_gap(big, -big).unwrap(), t.gap);
    // 10^30 squared = 10^60 fits; 30-digit squared fits (< 1.7e38? no: 1e60 > 1.7e38)
    assert_eq!(square_lemma(big), Err(RatError::Overflow));
}

/// FINDING F1 (minor): `checked_add` adds the unreduced numerators, so a sum whose reduced
/// value fits in the representation can still report Overflow (m/2 + m/2 = m, m = i128::MAX).
/// Unreachable from the UI (inputs are capped at 30 digits). Fix: in `checked_add`, when
/// `a.checked_add(b)` overflows, retry with the sum computed as i128 halves or in u128/I256
/// (e.g. reduce `a + b` and `den` by 2 using the wrapping sum's carry), or document the limit.
#[test]
#[ignore = "F1 minor: checked_add reports Overflow although the reduced sum fits"]
fn f1_spurious_overflow_in_checked_add() {
    let m = i128::MAX;
    assert_eq!(r(m, 2).checked_add(r(m, 2)).unwrap(), r(m, 1));
    let a = r(m, m - 1);
    let t = triangle(a, a).unwrap();
    assert_eq!(t.lhs, t.rhs);
}
