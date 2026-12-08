//! Practice generators of Notes §1.2.
//!
//! Ids: `parity-witness-proof`, `triangle-numbers`, `which-sign-case`,
//! `transitivity-witness` (G-1.2-1 .. G-1.2-4 of the plan; G-1.2-5 is P1).

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::{PracticeGen, Rng};

use crate::engine::absval::{product_case, triangle, SignCase};
use crate::engine::rat::Rat;

/// The generators of this section, in lesson order.
pub fn generators() -> Vec<PracticeGen> {
    vec![
        PracticeGen {
            id: "parity-witness-proof",
            title: "Parity witness in a proof",
            generate: gen_parity_witness,
        },
        PracticeGen {
            id: "transitivity-witness",
            title: "Witness for transitivity of divisibility",
            generate: gen_transitivity,
        },
        PracticeGen {
            id: "which-sign-case",
            title: "Which sign case?",
            generate: gen_sign_case,
        },
        PracticeGen {
            id: "triangle-numbers",
            title: "Triangle inequality with numbers",
            generate: gen_triangle,
        },
    ]
}

/// Parenthesise a negative number.
fn par(x: i64) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// `c k + d` as TeX, with `d` shown with its sign (`c` is positive).
fn lin(c: i64, var: &str, d: i64) -> String {
    let head = if c == 1 {
        var.to_string()
    } else {
        format!("{c}{var}")
    };
    match d {
        0 => head,
        d if d < 0 => format!("{head} - {}", -d),
        d => format!("{head} + {d}"),
    }
}

/// Fill in a signed constant: `a n + b` with `a >= 1`.
fn an_plus_b(a: i64, b: i64) -> String {
    lin(a, "n", b)
}

/// G-1.2-1. n = 2k or 2k + 1; the claim "a n + b has parity p" is true by
/// construction; the learner types (c, d) with a n + b = 2(c k + d) (+ 1).
fn gen_parity_witness(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(5000));
    let (a, b) = loop {
        let a = rng.range(1, 9);
        let b = rng.range(-9, 9);
        // 3n + 5 is the notes' own exercise: never use it as a stem.
        if (a, b) != (3, 5) && (a, b) != (1, 0) {
            break (a, b);
        }
    };
    let n_odd = rng.coin();
    let e = i64::from(n_odd);
    let total_const = a * e + b; // a n + b = 2 a k + total_const
    let p = total_const.rem_euclid(2);
    let d = (total_const - p) / 2;
    let n_form = if n_odd { "2k + 1" } else { "2k" };
    let (n_word, r_word) = (
        if n_odd { "odd" } else { "even" },
        if p == 1 { "odd" } else { "even" },
    );
    let target = if p == 1 { r"2\ell + 1" } else { r"2\ell" };
    let expr = an_plus_b(a, b);
    let expand = if p == 1 {
        format!("2({}) + 1", lin(a, "k", d))
    } else {
        format!("2({})", lin(a, "k", d))
    };
    let lead = if a == 1 { String::new() } else { a.to_string() };
    Question {
        prompt: format!(
            r"Claim: if $n$ is {n_word}, then ${expr}$ is {r_word}. In the proof we write $n = {n_form}$ with $k$ an integer and must reach ${expr} = {target}$ for an integer $\ell$. The witness has the form $\ell = c\,k + d$ with integers $c, d$. Type them in the order $c, d$."
        ),
        kind: QuestionKind::ListAnswer { answer: vec![a, d] },
        explanation: format!(
            r"Substituting, ${expr} = {lead}({n_form}) {} = {expand}$, so $\ell = {}$ works; it is the only choice of the form $c\,k + d$ because two such expressions agree for every $k$ only when both coefficients agree.",
            signed(b),
            lin(a, "k", d)
        ),
    }
}

/// ` + b` / ` - b` with the sign attached, for use after an expression.
fn signed(b: i64) -> String {
    if b < 0 {
        format!("- {}", -b)
    } else {
        format!("+ {b}")
    }
}

/// G-1.2-2. Numbers x, y; type |x + y|, |x| + |y| and a code for the comparison.
fn gen_triangle(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(6000));
    let pick = |rng: &mut Rng| -> i64 {
        if rng.index(100) < 15 {
            0
        } else {
            rng.range(-20, 20)
        }
    };
    let (x, y) = (pick(&mut rng), pick(&mut rng));
    let (lhs, rhs, equal) = triangle(Rat::from_i64(x), Rat::from_i64(y)).map_or_else(
        |_| {
            // Unreachable for these small inputs; keep the generator total.
            let l = (x + y).abs();
            let r = x.abs() + y.abs();
            (l, r, l == r)
        },
        |t| {
            let f = |v: Rat| i64::try_from(v.num()).unwrap_or(0);
            (f(t.lhs), f(t.rhs), t.equality)
        },
    );
    let code = i64::from(equal);
    let why = if equal {
        format!(
            r"$x$ and $y$ do not have opposite signs (one may be $0$), so $|x + y| = |x| + |y|$: here both are ${rhs}$."
        )
    } else {
        format!(
            r"$x$ and $y$ have opposite signs, so the sum loses size: $|x + y| = {lhs}$ is strictly less than $|x| + |y| = {rhs}$ (Theorem 1.2.1.3 gives $\le$ in general)."
        )
    };
    Question {
        prompt: format!(
            r"Let $x = {}$ and $y = {}$. Type three integers in this order: $|x + y|$, then $|x| + |y|$, then $1$ if the two are equal or $0$ if $|x + y|$ is strictly smaller.",
            par(x),
            par(y)
        ),
        kind: QuestionKind::ListAnswer {
            answer: vec![lhs, rhs, code],
        },
        explanation: format!(
            r"$|x + y| = |{}| = {lhs}$ and $|x| + |y| = {} + {} = {rhs}$. {why}",
            x + y,
            x.abs(),
            y.abs()
        ),
    }
}

/// G-1.2-3. Which of the three sign cases of the product rule applies?
fn gen_sign_case(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(7000));
    let (x, y) = (rng.range(-9, 9), rng.range(-9, 9));
    let case = product_case(Rat::from_i64(x), Rat::from_i64(y)).map_or_else(
        |_| {
            if x >= 0 && y >= 0 {
                SignCase::BothNonNeg
            } else if x < 0 && y < 0 {
                SignCase::BothNeg
            } else {
                SignCase::Mixed { swapped: x < 0 }
            }
        },
        |p| p.case,
    );
    let correct = match case {
        SignCase::BothNonNeg => 0,
        SignCase::BothNeg => 1,
        SignCase::Mixed { .. } => 2,
    };
    let options = vec![
        r"both $x \ge 0$ and $y \ge 0$".to_string(),
        r"both $x < 0$ and $y < 0$".to_string(),
        r"one of $x, y$ is $\ge 0$ and the other is $< 0$".to_string(),
    ];
    let reason = match correct {
        0 => format!(r"${x} \ge 0$ and ${y} \ge 0$ (zero counts as non-negative)."),
        1 => format!(r"${x} < 0$ and ${y} < 0$."),
        _ => format!(r"exactly one of ${x}$, ${y}$ is negative, the other is $\ge 0$."),
    };
    Question {
        prompt: format!(
            r"To prove $|xy| = |x|\,|y|$ the proof splits on the signs of $x$ and $y$, counting $0$ as non-negative. Which case contains $x = {}$, $y = {}$?",
            par(x),
            par(y)
        ),
        kind: QuestionKind::MultipleChoice { options, correct },
        explanation: format!("Here {reason}"),
    }
}

/// G-1.2-4. a | b and b | c with explicit witnesses; type m with c = a m.
fn gen_transitivity(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(8000));
    let a = rng.nonzero(-9, 9);
    let k = rng.nonzero(-9, 9);
    let l = rng.range(-9, 9);
    let (b, c, m) = (a * k, a * k * l, k * l);
    Question {
        prompt: format!(
            r"Suppose $b = a k$ and $c = b \ell$ where $a = {}$, $k = {}$, $\ell = {}$. Then $b = {}$ and $c = {}$. Type the integer $m$ with $c = a m$ that the proof of transitivity of divisibility produces.",
            par(a),
            par(k),
            par(l),
            b,
            c
        ),
        kind: QuestionKind::Numeric { answer: m },
        explanation: format!(
            r"$c = (ak)\ell = a(k\ell)$, so $m = k\ell = {} \cdot {} = {m}$. Check: $a m = {} \cdot {} = {c}$. Since $a \ne 0$ this $m$ is the only integer that works.",
            par(k),
            par(l),
            par(a),
            par(m)
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::practice::Answer;
    use std::collections::BTreeSet;

    #[test]
    fn generators_are_consistent() {
        for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
            for g in generators() {
                let q = (g.generate)(seed);
                assert!(
                    !q.prompt.is_empty() && !q.explanation.is_empty(),
                    "{}",
                    g.id
                );
                assert!(q.texts().iter().all(|t| !t.is_empty()), "{}", g.id);
                assert!(q.grade(&q.correct_answer()).correct, "{} {seed}", g.id);
                let wrong = match &q.kind {
                    QuestionKind::MultipleChoice { options, correct } => {
                        let set: BTreeSet<_> = options.iter().collect();
                        assert_eq!(set.len(), options.len(), "{} {seed}", g.id);
                        Answer::Choice((correct + 1) % options.len())
                    }
                    QuestionKind::Numeric { answer } => Answer::Int(answer + 1),
                    QuestionKind::ListAnswer { answer } => {
                        let mut w = answer.clone();
                        w[0] += 1;
                        Answer::List(w)
                    }
                    other => panic!("unexpected kind {other:?}"),
                };
                assert!(!q.grade(&wrong).correct, "{} {seed}", g.id);
            }
        }
    }

    #[test]
    fn typed_answers_and_variety() {
        // Typed answers through the text parser.
        for seed in 0..200 {
            let q = gen_transitivity(seed);
            if let QuestionKind::Numeric { answer } = q.kind {
                assert!(q.grade_text(&answer.to_string()).correct);
            }
        }
        let (mut eq, mut lt, mut odd, mut even) = (0, 0, 0, 0);
        for seed in 0..200 {
            if let QuestionKind::ListAnswer { answer } = gen_triangle(seed).kind {
                assert!(answer[0] <= answer[1]);
                if answer[2] == 1 {
                    assert_eq!(answer[0], answer[1]);
                    eq += 1;
                } else {
                    assert!(answer[0] < answer[1]);
                    lt += 1;
                }
            }
            let q = gen_parity_witness(seed);
            assert!(!q.prompt.contains("3n + 5"), "{}", q.prompt);
            if q.prompt.contains("is odd.") {
                odd += 1;
            } else {
                even += 1;
            }
        }
        assert!(eq > 0 && lt > 0 && odd > 0 && even > 0);
    }

    #[test]
    fn parity_witness_matches_arithmetic() {
        // For several k, a n + b equals 2*(c k + d) (+ 1) for the answer.
        for seed in 0..200 {
            let q = gen_parity_witness(seed);
            let QuestionKind::ListAnswer { answer } = &q.kind else {
                panic!()
            };
            let (c, d) = (answer[0], answer[1]);
            // Recompute a, b, parity of n from the same RNG stream.
            let mut rng = Rng::new(seed.wrapping_add(5000));
            let (a, b) = loop {
                let a = rng.range(1, 9);
                let b = rng.range(-9, 9);
                if (a, b) != (3, 5) && (a, b) != (1, 0) {
                    break (a, b);
                }
            };
            let e = i64::from(rng.coin());
            for k in -5..=5 {
                let n = 2 * k + e;
                let l = c * k + d;
                let v = a * n + b;
                assert!(v == 2 * l || v == 2 * l + 1, "seed {seed} k {k}");
            }
        }
    }

    #[test]
    fn sample_cases() {
        assert_eq!(lin(5, "k", 3), "5k + 3");
        assert_eq!(lin(1, "k", -2), "k - 2");
    }
}
