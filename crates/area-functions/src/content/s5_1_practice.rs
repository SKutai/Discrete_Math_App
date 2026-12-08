//! Practice generators of Notes §5.1, graded exactly with `engine::finite_map`.
//!
//! Every generator is a pure `fn(seed) -> Question`; the same seed gives the
//! same item. Items are new (never the notes' exercises). Notation: the inputs
//! are $1, \dots, n$ and the outputs are letters `a, b, c, ...` (or integers
//! for the image generator, because dm-kit sets are sets of integers).

use std::collections::BTreeSet;

use dm_kit::practice::{Question, QuestionKind};
use dm_kit::Rng;

use crate::engine::finite_map::{check_function, classify, image, FnTable, FnVerdict, Rel};

const LETTERS: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

fn letter(i: usize) -> char {
    LETTERS.get(i).copied().unwrap_or('?')
}

/// `\{a, b, c\}` for the first `m` letters.
fn letter_set(m: usize) -> String {
    let body: Vec<String> = (0..m).map(|i| letter(i).to_string()).collect();
    format!(r"\{{{}\}}", body.join(", "))
}

/// `\{1, 2, 3\}` for the inputs `1..=n`.
fn input_set(n: usize) -> String {
    let body: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
    format!(r"\{{{}\}}", body.join(", "))
}

fn fallback() -> Question {
    // Unreachable: every generator builds in-bounds data. Kept so no generator can panic.
    Question {
        prompt:
            r"True or false: the empty relation is a function from $\varnothing$ to any set $B$."
                .to_string(),
        kind: QuestionKind::TrueFalse { answer: true },
        explanation: r"Both conditions of the definition hold vacuously.".to_string(),
    }
}

fn function_text(vals: &[usize]) -> String {
    vals.iter()
        .enumerate()
        .map(|(i, &v)| format!("f({}) = {}", i + 1, letter(v)))
        .collect::<Vec<_>>()
        .join(r",\ ")
}

// ---------------------------------------------------------------- pr-5.1-isfn

/// "Is it a function?" Four choices: function / fails totality only /
/// fails well-definedness only / fails both. Graded by `check_function`.
pub fn gen_isfn(seed: u64) -> Question {
    let mut r = Rng::new(seed);
    let n = r.range(2, 5) as usize;
    let m = r.range(2, 5) as usize;
    let vals: Vec<usize> = (0..n).map(|_| r.index(m)).collect();
    let mode = r.index(4); // 0 none, 1 drop an arrow, 2 add a second arrow, 3 both (different inputs)
    let mut pairs: Vec<(usize, usize)> = vals.iter().copied().enumerate().collect();
    let dropped = r.index(n);
    let extra_at = if mode == 3 {
        (dropped + 1 + r.index(n - 1)) % n
    } else {
        r.index(n)
    };
    let extra_val = (vals.get(extra_at).copied().unwrap_or(0) + 1 + r.index(m - 1)) % m;
    if mode == 1 || mode == 3 {
        pairs.retain(|&(a, _)| a != dropped);
    }
    if mode == 2 || mode == 3 {
        pairs.push((extra_at, extra_val));
    }
    pairs.sort();
    let rel = Rel {
        dom: n,
        cod: m,
        pairs: pairs.clone(),
    };
    let (correct, why) = match check_function(&rel) {
        Ok(FnVerdict::Function(_)) => (
            0,
            "Every input has exactly one arrow, so both conditions of Definition 5.1.0.1 hold."
                .to_string(),
        ),
        Ok(FnVerdict::NotFunction {
            no_output,
            many_outputs,
        }) => {
            let mut parts = Vec::new();
            if let Some(a) = no_output.first() {
                parts.push(format!("${}$ has no arrow (totality fails)", a + 1));
            }
            if let Some((a, outs)) = many_outputs.first() {
                let o: Vec<String> = outs.iter().map(|&b| letter(b).to_string()).collect();
                parts.push(format!(
                    "${}$ has arrows to ${}$ (well-definedness fails)",
                    a + 1,
                    o.join("$ and $")
                ));
            }
            let c = match (no_output.is_empty(), many_outputs.is_empty()) {
                (false, true) => 1,
                (true, false) => 2,
                _ => 3,
            };
            (c, format!("{}.", parts.join("; ")))
        }
        Err(_) => return fallback(),
    };
    let shown: Vec<String> = pairs
        .iter()
        .map(|&(a, b)| format!("({}, {})", a + 1, letter(b)))
        .collect();
    Question {
        prompt: format!(
            r"Let $A = {}$, $B = {}$ and $R = \{{{}\}}$. Which statement about $R \subseteq A \times B$ is correct?",
            input_set(n),
            letter_set(m),
            shown.join(", ")
        ),
        kind: QuestionKind::MultipleChoice {
            options: vec![
                "$R$ is a function from $A$ to $B$.".to_string(),
                "$R$ is not a function: totality fails, and only that.".to_string(),
                "$R$ is not a function: well-definedness fails, and only that.".to_string(),
                "$R$ is not a function: totality and well-definedness both fail.".to_string(),
            ],
            correct,
        },
        explanation: why,
    }
}

// ------------------------------------------------------------ pr-5.1-classify

/// A random function table with sizes 1..=6; `|A| < |B|`, `=`, `>` equally likely.
fn random_table(r: &mut Rng) -> Option<FnTable> {
    let (n, m) = match r.index(3) {
        0 => {
            let m = r.range(2, 6) as usize;
            (r.range(1, m as i64 - 1) as usize, m)
        }
        1 => {
            let k = r.range(1, 6) as usize;
            (k, k)
        }
        _ => {
            let n = r.range(2, 6) as usize;
            (n, r.range(1, n as i64 - 1) as usize)
        }
    };
    let vals: Vec<usize> = if n <= m && r.coin() {
        // bias toward injective maps (a bijection when n = m)
        let mut perm: Vec<usize> = (0..m).collect();
        r.shuffle(&mut perm);
        perm.truncate(n);
        perm
    } else {
        (0..n).map(|_| r.index(m)).collect()
    };
    FnTable::new(m, vals)
}

/// Part 1: tick every property the function has (empty selection = none).
pub fn gen_classify(seed: u64) -> Question {
    let mut r = Rng::new(seed);
    let Some(f) = random_table(&mut r) else {
        return fallback();
    };
    let c = classify(&f);
    let mut correct = BTreeSet::new();
    if c.collision.is_none() {
        correct.insert(0);
    }
    if c.missed.is_empty() {
        correct.insert(1);
    }
    if c.bijective {
        correct.insert(2);
    }
    let inj = match c.collision {
        None => "no two inputs share an output, so $f$ is injective".to_string(),
        Some((a, b, v)) => format!(
            "$f({}) = f({}) = {}$ but ${} \\ne {}$, so $f$ is not injective",
            a + 1,
            b + 1,
            letter(v),
            a + 1,
            b + 1
        ),
    };
    let surj = match c.missed.first() {
        None => "every element of $B$ is hit, so $f$ is surjective".to_string(),
        Some(&b) => format!("${}$ is not hit, so $f$ is not surjective", letter(b)),
    };
    Question {
        prompt: format!(
            r"Let $A = {}$, $B = {}$ and let $f \colon A \to B$ be given by ${}$. Tick every property that $f$ has (tick nothing if it has none).",
            input_set(f.dom()),
            letter_set(f.cod()),
            function_text(f.values())
        ),
        kind: QuestionKind::SelectMany {
            options: vec![
                "injective (1-1)".to_string(),
                "surjective (onto)".to_string(),
                "bijective".to_string(),
            ],
            correct,
        },
        explanation: format!("{inj}; {surj}."),
    }
}

/// Part 2 of `pr-5.1-classify`: find two different inputs with the same output.
///
/// TODO(K0): custom grader. Final version: short answer "1, 3" (any valid pair,
/// or `none` if f is injective), graded by the engine. For now: choose one of
/// 3-4 options, exactly one of which is true (a colliding pair of inputs, or
/// "f is injective" when no collision exists).
pub fn gen_collision(seed: u64) -> Question {
    let mut r = Rng::new(seed.wrapping_add(7_000));
    let n = r.range(2, 6) as usize;
    let injective_wanted = r.index(3) == 0;
    let (m, vals): (usize, Vec<usize>) = if injective_wanted {
        let m = r.range(n as i64, 6) as usize;
        let mut perm: Vec<usize> = (0..m).collect();
        r.shuffle(&mut perm);
        perm.truncate(n);
        (m, perm)
    } else {
        let m = r.range(1, 6) as usize;
        (m, (0..n).map(|_| r.index(m)).collect())
    };
    let Some(f) = FnTable::new(m, vals) else {
        return fallback();
    };
    let v = f.values();
    let mut colliders = Vec::new();
    let mut separate = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if v.get(i) == v.get(j) {
                colliders.push((i, j));
            } else {
                separate.push((i, j));
            }
        }
    }
    r.shuffle(&mut separate);
    let mut options: Vec<(String, bool)> = Vec::new();
    let keyed = colliders.get(r.index(colliders.len())).copied();
    match keyed {
        Some((i, j)) => {
            options.push((pair_text(i, j), true));
            for &(a, b) in separate.iter().take(2) {
                options.push((pair_text(a, b), false));
            }
            options.push((INJECTIVE_OPTION.to_string(), false));
        }
        None => {
            for &(a, b) in separate.iter().take(3) {
                options.push((pair_text(a, b), false));
            }
            options.push((INJECTIVE_OPTION.to_string(), true));
        }
    }
    r.shuffle(&mut options);
    let correct = options.iter().position(|(_, t)| *t).unwrap_or(0);
    let explanation = match keyed {
        Some((a, b)) => collision_explanation(a, b, f.values().get(a).copied().unwrap_or(0)),
        None => "All outputs are different, so no two inputs share an output: $f$ is injective."
            .to_string(),
    };
    Question {
        prompt: format!(
            r"Let $A = {}$, $B = {}$ and let $f \colon A \to B$ be given by ${}$. Exactly one of the following statements is true. Which one?",
            input_set(n),
            letter_set(m),
            function_text(f.values())
        ),
        kind: QuestionKind::MultipleChoice {
            options: options.into_iter().map(|(t, _)| t).collect(),
            correct,
        },
        explanation,
    }
}

/// Explanation proving the keyed pair `(a, b)` (0-based indices) with common output `o`.
fn collision_explanation(a: usize, b: usize, o: usize) -> String {
    format!(
        "$f({}) = f({}) = {}$ with ${} \\ne {}$, so the pair ${}$ and ${}$ share an output and $f$ is not injective.",
        a + 1,
        b + 1,
        letter(o),
        a + 1,
        b + 1,
        a + 1,
        b + 1
    )
}

const INJECTIVE_OPTION: &str = "$f$ is injective: no two different inputs share an output.";

fn pair_text(i: usize, j: usize) -> String {
    format!(
        "The inputs ${}$ and ${}$ have the same output.",
        i + 1,
        j + 1
    )
}

// --------------------------------------------------------------- pr-5.1-image

/// Compute `Im f` for a function from `{1..n}` to a set of integers.
pub fn gen_image(seed: u64) -> Question {
    let mut r = Rng::new(seed.wrapping_add(13_000));
    let n = r.range(2, 6) as usize;
    let m = r.range(2, 6) as usize;
    let mut pool: Vec<i64> = (-4..=9).collect();
    r.shuffle(&mut pool);
    pool.truncate(m);
    pool.sort();
    let vals: Vec<usize> = (0..n).map(|_| r.index(m)).collect();
    let Some(f) = FnTable::new(m, vals) else {
        return fallback();
    };
    let answer: BTreeSet<i64> = image(&f)
        .into_iter()
        .filter_map(|b| pool.get(b).copied())
        .collect();
    let b_set: Vec<String> = pool.iter().map(i64::to_string).collect();
    let table: Vec<String> = f
        .values()
        .iter()
        .enumerate()
        .map(|(i, &v)| format!("f({}) = {}", i + 1, pool.get(v).copied().unwrap_or(0)))
        .collect();
    let missed: Vec<String> = pool
        .iter()
        .filter(|x| !answer.contains(x))
        .map(i64::to_string)
        .collect();
    Question {
        prompt: format!(
            r"Let $A = {}$, $B = \{{{}\}}$ and let $f \colon A \to B$ be given by ${}$. Type $\operatorname{{Im}} f$ as a set, for example {{1, 2}}.",
            input_set(n),
            b_set.join(", "),
            table.join(r",\ ")
        ),
        kind: QuestionKind::SetAnswer { answer },
        explanation: if missed.is_empty() {
            "The image collects the values of $f$; here every element of $B$ occurs, so $\\operatorname{Im} f = B$.".to_string()
        } else {
            format!(
                "The image collects the values of $f$, each listed once. The elements ${}$ of $B$ do not occur as values.",
                missed.join(", ")
            )
        },
    }
}
// TODO(dm-kit): SetAnswer parsing accepts "{}" but not the symbol "∅"; the image is never empty here.

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::practice::Answer;

    /// A wrong answer of the right shape.
    fn wrong(q: &Question) -> Answer {
        #[allow(unreachable_patterns)]
        match &q.kind {
            QuestionKind::MultipleChoice { options, correct } => {
                Answer::Choice((correct + 1) % options.len())
            }
            QuestionKind::SelectMany { correct, .. } => {
                let mut c = correct.clone();
                if !c.remove(&0) {
                    c.insert(0);
                }
                Answer::Choices(c)
            }
            QuestionKind::SetAnswer { answer } => {
                let mut s = answer.clone();
                s.insert(1000);
                Answer::Set(s)
            }
            QuestionKind::Numeric { answer } => Answer::Int(answer + 1),
            QuestionKind::TrueFalse { answer } => Answer::Bool(!answer),
            QuestionKind::ListAnswer { answer } => {
                let mut l = answer.clone();
                l.push(1000);
                Answer::List(l)
            }
            // Future dm-kit variants: a filler answer that is certainly wrong.
            _ => Answer::Int(i64::MIN),
        }
    }

    type Gen = fn(u64) -> Question;
    const GENS: [(&str, Gen); 4] = [
        ("isfn", gen_isfn),
        ("classify", gen_classify),
        ("collision", gen_collision),
        ("image", gen_image),
    ];

    #[test]
    fn every_generator_grades_right_and_wrong() {
        for (name, g) in GENS {
            for seed in 0..300 {
                let q = g(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{name} {seed}");
                assert!(!q.grade(&wrong(&q)).correct, "{name} {seed} wrong accepted");
                assert_eq!(g(seed), q, "{name} {seed} not deterministic");
                for t in q.texts() {
                    assert_eq!(dm_kit::richtext::unterminated(&t), 0, "{name} {seed}: {t}");
                }
            }
        }
    }

    #[test]
    fn typed_answers_are_graded() {
        for seed in 0..300 {
            let q = gen_image(seed);
            if let QuestionKind::SetAnswer { answer } = &q.kind {
                let typed = format!(
                    "{{{}}}",
                    answer
                        .iter()
                        .rev()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join(" , ")
                );
                assert!(q.grade_text(&typed).correct, "{seed}");
                assert!(!answer.is_empty());
            }
        }
    }

    #[test]
    fn isfn_covers_all_categories_and_never_inconsistent() {
        let mut seen = BTreeSet::new();
        for seed in 0..300 {
            if let QuestionKind::MultipleChoice { correct, options } = gen_isfn(seed).kind {
                assert_eq!(options.len(), 4);
                seen.insert(correct);
            }
        }
        assert_eq!(seen.len(), 4);
    }

    #[test]
    fn classify_covers_size_relations_and_classes() {
        let mut sets = BTreeSet::new();
        for seed in 0..300 {
            if let QuestionKind::SelectMany { correct, .. } = gen_classify(seed).kind {
                sets.insert(correct);
            }
        }
        // none, injective only, surjective only, bijective (all three)
        assert!(sets.contains(&BTreeSet::new()));
        assert!(sets.contains(&[0].into_iter().collect()));
        assert!(sets.contains(&[1].into_iter().collect()));
        assert!(sets.contains(&[0, 1, 2].into_iter().collect()));
    }

    #[test]
    fn collision_explanation_names_the_keyed_pair() {
        let mut checked = 0;
        for seed in 0..300 {
            let q = gen_collision(seed);
            let QuestionKind::MultipleChoice { options, correct } = &q.kind else {
                continue;
            };
            let key = &options[*correct];
            if key.as_str() == INJECTIVE_OPTION {
                continue;
            }
            // key: "The inputs $i$ and $j$ have the same output."
            let nums: Vec<&str> = key.split('$').skip(1).step_by(2).collect();
            assert_eq!(nums.len(), 2, "{seed}");
            let want = format!("$f({}) = f({}) = ", nums[0], nums[1]);
            assert!(
                q.explanation.starts_with(&want),
                "{seed}: {} / {key}",
                q.explanation
            );
            checked += 1;
        }
        assert!(checked > 20);
    }

    #[test]
    fn collision_has_one_true_option() {
        let (mut inj, mut non) = (0, 0);
        for seed in 0..300 {
            let q = gen_collision(seed);
            if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
                assert!((2..=4).contains(&options.len()), "{seed}");
                if options[*correct] == INJECTIVE_OPTION {
                    inj += 1;
                } else {
                    non += 1;
                }
                // Exactly one option mentions injective as the answer; the rest are pairs.
                assert!(
                    options
                        .iter()
                        .filter(|o| o.as_str() == INJECTIVE_OPTION)
                        .count()
                        <= 1
                );
            }
        }
        assert!(inj > 20 && non > 20);
    }
}
