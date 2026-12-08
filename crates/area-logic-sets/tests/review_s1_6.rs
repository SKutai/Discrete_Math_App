//! Independent review tests for §1.6: rational / surd engine against brute force and floating
//! point, puzzle dependency relations over all orders, generator answers recomputed by hand-written
//! code, and a scan of the content for notation the notes do not use.

use area_logic_sets::content::s1_6::section;
use area_logic_sets::engine::rational::*;
use dm_kit::practice::QuestionKind;
use dm_kit::puzzle::Puzzle;
use dm_kit::rng::Rng;

fn gcd_ref(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[test]
fn near_miss_is_never_zero_and_matches_reference_for_small_fractions() {
    for a in -150i64..=150 {
        for b in (-150i64..=150).filter(|b| *b != 0) {
            let nm = near_miss(a, b).unwrap();
            let (p, q) = (nm.reduced.num, nm.reduced.den);
            assert!(q > 0, "{a}/{b}");
            assert_eq!(
                gcd_ref(p, q),
                if p == 0 { q } else { 1 },
                "{a}/{b} not reduced"
            );
            assert_eq!(a * q, p * b, "{a}/{b} reduced to a different number");
            assert_eq!(nm.a2_minus_2b2, p * p - 2 * q * q, "{a}/{b}");
            assert_ne!(nm.a2_minus_2b2, 0, "{a}/{b}: Theorem 1.6.0.3 violated?!");
            // parity of v equals parity of p; p and q never both even
            assert_eq!(nm.a2_minus_2b2.rem_euclid(2), p.rem_euclid(2));
            assert!(p % 2 != 0 || q % 2 != 0);
            // floating point: (p/q)^2 - 2 = v / q^2
            let f = (p as f64 / q as f64).powi(2) - 2.0;
            assert!((f - nm.a2_minus_2b2 as f64 / (q * q) as f64).abs() < 1e-9);
        }
    }
}

#[test]
fn near_miss_known_values_and_limits() {
    for (a, b, v) in [
        (3, 2, 1),
        (7, 5, -1),
        (17, 12, 1),
        (41, 29, -1),
        (14, 10, -1),
        (0, 5, -2),
        (-3, 2, 1),
        (3, -2, 1),
        (5, 1, 23),
    ] {
        assert_eq!(near_miss(a, b).unwrap().a2_minus_2b2, v, "{a}/{b}");
    }
    assert_eq!(near_miss(1, 0), Err(RationalError::ZeroDenominator));
    assert_eq!(near_miss(0, 0), Err(RationalError::ZeroDenominator));
    assert!(near_miss(INPUT_LIMIT + 1, 1).is_err());
    assert!(near_miss(i64::MIN, 1).is_err());
    // at the limit: no overflow, still nonzero
    let nm = near_miss(INPUT_LIMIT, 1).unwrap();
    assert_eq!(nm.a2_minus_2b2, INPUT_LIMIT * INPUT_LIMIT - 2);
    let nm = near_miss(1, INPUT_LIMIT).unwrap();
    assert_eq!(nm.a2_minus_2b2, 1 - 2 * INPUT_LIMIT * INPUT_LIMIT);
}

#[test]
fn descent_halves_until_an_entry_is_odd() {
    for a in -64i64..=64 {
        for b in -64i64..=64 {
            let d = descent(a, b);
            assert_eq!(d[0], (a, b));
            assert!(d.len() <= 64);
            for w in d.windows(2) {
                assert_eq!((w[0].0 / 2, w[0].1 / 2), w[1]);
                assert!(w[0].0 % 2 == 0 && w[0].1 % 2 == 0);
            }
            let (x, y) = *d.last().unwrap();
            assert!((x, y) == (0, 0) || x % 2 != 0 || y % 2 != 0 || d.len() == 64);
        }
    }
    assert_eq!(descent(0, 0), vec![(0, 0)]);
    assert_eq!(descent(i64::MIN, i64::MIN).len(), 64);
}

#[test]
fn squares_and_square_split_against_brute_force() {
    for m in 0u32..6000 {
        let (k, s) = square_split(m);
        if m == 0 {
            assert_eq!((k, s), (0, 0));
            continue;
        }
        assert_eq!(k * k * s, m);
        // s squarefree
        assert!((2..=s).all(|d| d * d > s || s % (d * d) != 0), "{m}: {s}");
        let r = (m as f64).sqrt().round() as u32;
        assert_eq!(is_square(m as u64), r * r == m, "{m}");
        assert_eq!(s == 1, r * r == m);
    }
    for n in [
        0u64,
        1,
        2,
        3,
        4,
        u32::MAX as u64,
        u64::MAX,
        u64::MAX - 1,
        (1 << 62),
        (1 << 62) - 1,
    ] {
        let r = isqrt(n);
        assert!(u128::from(r) * u128::from(r) <= u128::from(n));
        assert!(u128::from(r + 1) * u128::from(r + 1) > u128::from(n));
    }
    assert_eq!(
        square_split(u32::MAX),
        (1, u32::MAX).max(square_split(u32::MAX))
    );
    // 4294967295 = 3*5*17*257*65537, squarefree
    assert_eq!(square_split(u32::MAX).1, u32::MAX);
    assert_eq!(square_split(65535 * 65535), (65535, 1));
}

#[test]
fn surd_arithmetic_matches_floating_point() {
    let mut rng = Rng::new(7);
    for _ in 0..2000 {
        let m = rng.range(0, 80) as u32;
        let mk = |rng: &mut Rng| {
            Surd::new(
                Frac::new(rng.range(-9, 9), rng.range(1, 6)).unwrap(),
                Frac::new(rng.range(-9, 9), rng.range(1, 6)).unwrap(),
                m,
            )
            .unwrap()
        };
        let (x, y) = (mk(&mut rng), mk(&mut rng));
        let val = |s: &Surd| {
            s.rational.num as f64 / s.rational.den as f64
                + (s.coef.num as f64 / s.coef.den as f64) * (s.m as f64).sqrt()
        };
        let sum = x.add(&y).unwrap();
        let prod = x.mul(&y).unwrap();
        assert!(
            (val(&sum) - (val(&x) + val(&y))).abs() < 1e-9,
            "{x:?} {y:?}"
        );
        assert!(
            (val(&prod) - (val(&x) * val(&y))).abs() < 1e-9,
            "{x:?} {y:?}"
        );
        for s in [x, y, sum, prod] {
            // irrational exactly when a nonzero multiple of a root of a non-square integer
            let sqrt_m = (s.m as f64).sqrt();
            let rational_float = s.coef.is_zero() || (sqrt_m - sqrt_m.round()).abs() < 1e-12;
            assert_eq!(s.is_irrational(), !rational_float, "{s:?}");
        }
    }
    // different radicals refuse to combine
    let a = Surd::new(Frac::ZERO, Frac::ONE, 2).unwrap();
    let b = Surd::new(Frac::ZERO, Frac::ONE, 3).unwrap();
    assert_eq!(a.add(&b), Err(RationalError::DifferentRadicals));
    // sqrt(2) + (-sqrt(2)) = 0 is rational (the pitfall in the lesson)
    let neg = Surd::new(Frac::ZERO, Frac::int(-1).unwrap(), 2).unwrap();
    let z = a.add(&neg).unwrap();
    assert!(!z.is_irrational());
    assert_eq!(z.rational, Frac::ZERO);
    // (a + sqrt m)(a - sqrt m) = a^2 - m
    let x = Surd::new(Frac::int(3).unwrap(), Frac::ONE, 5).unwrap();
    let y = Surd::new(Frac::int(3).unwrap(), Frac::int(-1).unwrap(), 5).unwrap();
    assert_eq!(x.mul(&y).unwrap().rational, Frac::int(4).unwrap());
}

#[test]
fn halving_never_reaches_zero_and_always_decreases() {
    for n in 1..=200 {
        for d in 1..=60 {
            let f = Frac::new(n, d).unwrap();
            let h = halve(f).unwrap();
            assert!(h.num > 0 && h.den > 0);
            assert!(h.num * f.den < f.num * h.den);
            assert_eq!(h.num * f.den * 2, f.num * h.den);
        }
    }
    assert_eq!(
        halve(Frac::new(1, 1000).unwrap()).unwrap(),
        Frac::new(1, 2000).unwrap()
    );
    assert_eq!(halve(Frac::ZERO).unwrap(), Frac::ZERO);
}

/// Every order of the proof steps: the check accepts exactly the orders that respect `after`.
fn all_orders(p: &Puzzle) -> (usize, usize) {
    let ids: Vec<&str> = p.steps.iter().map(|s| s.id).collect();
    let n = ids.len();
    let mut idx: Vec<usize> = (0..n).collect();
    let (mut valid, mut total) = (0, 0);
    // Heap's algorithm
    let mut c = vec![0usize; n];
    let mut visit = |idx: &Vec<usize>| {
        total += 1;
        let order: Vec<&str> = idx.iter().map(|i| ids[*i]).collect();
        let respects = p.steps.iter().all(|s| {
            let pos = |id: &str| order.iter().position(|x| *x == id).unwrap();
            s.after.iter().all(|d| pos(d) < pos(s.id))
        });
        let solved = p.check(&order).solved;
        assert_eq!(solved, respects, "{} {order:?}", p.id);
        if solved {
            valid += 1;
        }
    };
    visit(&idx);
    let mut i = 0;
    while i < n {
        if c[i] < i {
            if i % 2 == 0 {
                idx.swap(0, i);
            } else {
                idx.swap(c[i], i);
            }
            visit(&idx);
            c[i] += 1;
            i = 0;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    (valid, total)
}

#[test]
fn puzzles_accept_exactly_the_dependency_respecting_orders() {
    let s = section();
    assert_eq!(s.puzzles.len(), 3);
    for p in &s.puzzles {
        let (valid, total) = all_orders(p);
        assert!(valid >= 2 && valid < total, "{}: {valid}/{total}", p.id);
        // the last step is the conclusion and every other step precedes it
        let last = p.steps.last().unwrap();
        assert!(last.id == "conclude");
        // a distractor anywhere, or a missing step, or a repeated step, never solves
        let good = p.intended_order();
        for d in &p.distractors {
            for pos in 0..=good.len() {
                let mut o: Vec<&str> = good.clone();
                o.insert(pos, d.id);
                assert!(!p.check(&o).solved, "{} {} at {pos}", p.id, d.id);
            }
        }
        for skip in 0..good.len() {
            let mut o = good.clone();
            o.remove(skip);
            assert!(!p.check(&o).solved);
            let mut o = good.clone();
            o.push(good[skip]);
            assert!(!p.check(&o).solved);
        }
        assert!(!p.check::<&str>(&[]).solved);
        assert!(!p.check(&["no-such-step"]).solved);
        // every step is reachable from "assume": each depends (transitively) on the first step
        let first = p.steps[0].id;
        assert_eq!(first, "assume");
        for st in &p.steps[1..] {
            assert!(!st.after.is_empty(), "{} {} floats free", p.id, st.id);
        }
        // every distractor carries an explanation
        assert!(p.distractors.iter().all(|d| d.why.len() > 30));
    }
}

#[test]
fn sqrt2_proof_order_constraints_match_the_mathematics() {
    let s = section();
    let p = s
        .puzzles
        .iter()
        .find(|p| p.id == "sqrt2-irrational")
        .unwrap();
    let after = |id: &str| p.steps.iter().find(|s| s.id == id).unwrap().after;
    // "a is even" must use the reduced fraction as well as the squared equation
    assert!(after("a-even").contains(&"square") && after("a-even").contains(&"lowest"));
    // the contradiction uses lowest terms and both evenness facts
    for d in ["lowest", "a-even", "b-even"] {
        assert!(after("clash").contains(&d));
    }
    assert_eq!(after("conclude"), ["clash"]);
}

/// The lesson, puzzles, practice prompts and lab text avoid notation the notes do not use.
#[test]
fn content_uses_the_notes_notation() {
    let s = section();
    let mut texts = vec![format!("{:?}", s.lesson)];
    for p in &s.puzzles {
        texts.push(p.claim.to_string());
        texts.extend(p.steps.iter().map(|s| s.text.to_string()));
        texts.extend(
            p.distractors
                .iter()
                .map(|d| format!("{} {}", d.text, d.why)),
        );
    }
    for g in &s.practice {
        for seed in 0..120 {
            texts.extend((g.generate)(seed).texts());
        }
    }
    texts.extend(s.labs.iter().map(|l| l.description.to_string()));
    for t in &texts {
        for bad in [
            r"\neg",
            r"\lnot",
            r"\leftrightarrow",
            r"\to ",
            r"\rightarrow",
            r"\subset ",
            r"\subsetneq",
            r"\varnothing",
            "¬",
            "↔",
            "⊂ ",
            "contingency",
            "Olive",
            "Jabberwocky",
            "Romney",
        ] {
            assert!(!t.contains(bad), "{bad:?} in {t}");
        }
    }
    // citations stay inside pp. 43-46 (plus the §1.5 and §1.1 and §1.2 items they point to)
    let dbg = format!("{:?}", s.lesson);
    assert!(dbg.contains("Theorem 1.6.0.3") && dbg.contains("Proposition 1.6.0.2"));
    assert!(dbg.contains("Proposition 1.6.0.4") && dbg.contains("Definition 1.6.0.1"));
    assert_eq!(s.pages, (43, 46));
}

fn frac_from_prompt(prompt: &str) -> (i64, i64) {
    let start = prompt.find(r"\frac{").unwrap() + 6;
    let rest = &prompt[start..];
    let (a, rest) = rest.split_once("}{").unwrap();
    let (b, _) = rest.split_once('}').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

#[test]
fn lowest_terms_generator_recomputed_independently() {
    let g = &section().practice[2];
    assert_eq!(g.id, "lowest-terms");
    for seed in (0..600).chain([u64::MAX]) {
        let q = (g.generate)(seed);
        let (a, b) = frac_from_prompt(&q.prompt);
        assert!(b > 0);
        let d = gcd_ref(a, b);
        let (p, qq) = (a / d, b / d);
        let want = p * p - 2 * qq * qq;
        match q.kind {
            QuestionKind::Numeric { answer } => assert_eq!(answer, want, "seed {seed}: {a}/{b}"),
            _ => panic!(),
        }
        // fair grading: unicode minus, spaces and plus sign are accepted, junk is not
        let typed = format!(" {} ", want.to_string().replace('-', "−"));
        assert!(q.grade_text(&typed).correct, "seed {seed}: {typed:?}");
        assert!(!q.grade_text("abc").correct);
        assert!(!q.grade_text("").correct);
        let wrong = q.grade_text(&(want + 1).to_string());
        assert!(
            !wrong.correct
                && wrong.feedback.starts_with("Not quite")
                && wrong.feedback.contains(&want.to_string().replace('-', "−"))
                || wrong.feedback.contains(&want.to_string())
        );
    }
}

#[test]
fn assumption_generator_has_one_correct_p_and_not_q() {
    let g = &section().practice[1];
    assert_eq!(g.id, "contradiction-assumption");
    let mut seen_templates = std::collections::BTreeSet::new();
    for seed in 0..400 {
        let q = (g.generate)(seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        let p = q
            .prompt
            .split("“if ")
            .nth(1)
            .unwrap()
            .split(", then ")
            .next()
            .unwrap()
            .to_string();
        let starting: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.starts_with(&format!("{p} and ")))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(starting, vec![*correct], "seed {seed}: {options:?} / {p}");
        assert!(!options.iter().any(|o| o.is_empty()));
        seen_templates.insert(p);
        assert!(q.explanation.contains("contrapositive"));
        assert!(!q.explanation.contains("too strong"));
    }
    assert_eq!(seen_templates.len(), 7, "all templates occur");
}

#[test]
fn rational_or_irrational_generator_both_answers_and_consistent_explanation() {
    let g = &section().practice[0];
    let (mut rat, mut irr) = (0, 0);
    for seed in 0..600 {
        let q = (g.generate)(seed);
        let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
            panic!()
        };
        assert_eq!(
            options,
            &vec!["Rational".to_string(), "Irrational".to_string()]
        );
        if *correct == 1 {
            irr += 1;
            assert!(
                q.explanation.contains("sqrt") && q.explanation.contains("not a perfect square")
            );
        } else {
            rat += 1;
            assert!(!q.explanation.contains("irrational"));
        }
        let wrong = q.grade(&dm_kit::practice::Answer::Choice(1 - correct));
        assert!(!wrong.correct && wrong.feedback.starts_with("Not quite"));
    }
    assert!(rat > 100 && irr > 100, "{rat} {irr}");
}

#[test]
fn print_three_seeds_per_generator() {
    for g in section().practice {
        for seed in 0..3 {
            let q = (g.generate)(seed);
            println!(
                "[{}#{seed}] {}\n  -> {}\n  {}",
                g.id,
                q.prompt,
                q.answer_text(),
                q.explanation
            );
        }
    }
}
