//! Cross-checks for the §1.6 engine: exact fractions and surds against floating point and brute force,
//! negation steps against truth tables, and "never panics" sweeps over hostile inputs.

use area_logic_sets::engine::eval::eval;
use area_logic_sets::engine::expr::{vars, Mode};
use area_logic_sets::engine::logic::{equivalent, negation_steps, Equivalence};
use area_logic_sets::engine::parser::parse;
use area_logic_sets::engine::random::{random_formula, random_set_expr, valid_law, wrong_law};
use area_logic_sets::engine::rational::*;
use dm_kit::rng::Rng;

const EDGE: [i64; 14] = [
    0,
    1,
    -1,
    2,
    -2,
    3,
    INPUT_LIMIT,
    -INPUT_LIMIT,
    INPUT_LIMIT + 1,
    -INPUT_LIMIT - 1,
    i64::MAX,
    i64::MIN,
    i64::MAX - 1,
    i64::MIN + 1,
];

#[test]
fn rational_api_never_panics_on_edge_values() {
    for &a in &EDGE {
        for &b in &EDGE {
            let _ = gcd(a, b);
            let _ = descent(a, b);
            let _ = near_miss(a, b);
            if let Ok(f) = Frac::new(a, b) {
                let _ = halve(f);
                for &c in &EDGE {
                    for &d in &EDGE {
                        if let Ok(g) = Frac::new(c, d) {
                            let _ = f.add(g);
                            let _ = f.sub(g);
                            let _ = f.mul(g);
                            let _ = f.div(g);
                            let _ = f.cmp(&g);
                            let _ = f.to_tex();
                            if let (Ok(s), Ok(t)) = (
                                Surd::new(f, g, a.unsigned_abs() as u32),
                                Surd::new(g, f, c.unsigned_abs() as u32),
                            ) {
                                let _ = s.add(&t);
                                let _ = s.mul(&t);
                                let _ = s.is_irrational();
                                let _ = s.to_tex();
                            }
                        }
                    }
                }
            }
        }
    }
    for m in [
        0u32,
        1,
        2,
        u32::MAX,
        u32::MAX - 1,
        65535 * 65535,
        4_294_836_225,
    ] {
        let _ = squarefree_part(m);
        let _ = square_split(m);
    }
    for n in [0u64, 1, u64::MAX, u64::MAX - 1, 1 << 63] {
        let _ = is_square(n);
        let _ = isqrt(n);
    }
}

#[test]
fn frac_matches_i128_reference() {
    let mut rng = Rng::new(42);
    for _ in 0..5000 {
        let (a, b) = (rng.range(-3000, 3000), rng.nonzero(-3000, 3000));
        let (c, d) = (rng.range(-3000, 3000), rng.nonzero(-3000, 3000));
        let (x, y) = (Frac::new(a, b).unwrap(), Frac::new(c, d).unwrap());
        assert!(x.den > 0 && gcd(x.num, x.den) <= 1.max(x.num.unsigned_abs()));
        assert_eq!(gcd(x.num, x.den), if x.num == 0 { x.den as u64 } else { 1 });
        // cross-multiplication equality with the unreduced input
        assert_eq!(
            i128::from(x.num) * i128::from(b),
            i128::from(a) * i128::from(x.den)
        );
        let s = x.add(y).unwrap();
        let (n, dd) = (
            i128::from(a) * i128::from(d) + i128::from(c) * i128::from(b),
            i128::from(b) * i128::from(d),
        );
        assert_eq!(i128::from(s.num) * dd, n * i128::from(s.den));
        let m = x.mul(y).unwrap();
        assert_eq!(
            i128::from(m.num) * i128::from(b) * i128::from(d),
            i128::from(a) * i128::from(c) * i128::from(m.den)
        );
        if !y.is_zero() {
            let q = x.div(y).unwrap();
            assert_eq!(q.mul(y).unwrap(), x);
        }
        let (l, r) = (
            i128::from(x.num) * i128::from(y.den),
            i128::from(y.num) * i128::from(x.den),
        );
        assert_eq!(x.cmp(&y), l.cmp(&r));
    }
}

#[test]
fn root_two_approximants() {
    // continued-fraction convergents of √2 give p² − 2q² = ±1, alternately
    let (mut p, mut q) = (1i64, 1i64);
    let mut sign = -1;
    for _ in 0..12 {
        let nm = near_miss(p, q).unwrap();
        assert_eq!(nm.a2_minus_2b2, sign, "{p}/{q}");
        (p, q) = (p + 2 * q, p + q);
        sign = -sign;
    }
}

#[test]
fn surd_irrationality_matches_perfect_squares() {
    for m in 0u32..=3000 {
        let s = Surd::new(Frac::ZERO, Frac::ONE, m).unwrap();
        let sq = is_square(u64::from(m));
        assert_eq!(s.is_irrational(), !sq, "m = {m}");
    }
}

#[test]
fn negation_steps_agree_with_truth_tables() {
    for seed in 0..300 {
        let mut rng = Rng::new(1000 + seed);
        let vs = ['P', 'Q', 'R'];
        let e = random_formula(&mut rng, &vs, 4);
        let last = negation_steps(&e)
            .pop()
            .map(|s| s.expr)
            .unwrap_or_else(|| area_logic_sets::engine::expr::Expr::not(e.clone()));
        for bits in 0..8u8 {
            let asg: Vec<(char, bool)> = vs
                .iter()
                .enumerate()
                .map(|(i, c)| (*c, bits >> i & 1 == 1))
                .collect();
            assert_eq!(eval(&last, &asg), !eval(&e, &asg));
        }
    }
}

#[test]
fn random_exprs_use_only_given_names() {
    for seed in 0..200 {
        let mut rng = Rng::new(seed);
        let e = random_formula(&mut rng, &['X', 'Y'], 5);
        assert!(vars(&e).iter().all(|c| *c == 'X' || *c == 'Y'));
        let w = wrong_law(&mut rng, &e);
        assert!(vars(&w).iter().all(|c| *c == 'X' || *c == 'Y'));
        let v = valid_law(&mut rng, &e);
        assert_eq!(equivalent(&e, &v), Equivalence::Same);
        let s = random_set_expr(&mut rng, &['A', 'B', 'C'], 5);
        let t = area_logic_sets::engine::print::to_text(&s, Mode::Set);
        assert_eq!(parse(&t, Mode::Set), Ok(s));
    }
}
