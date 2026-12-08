//! Practice generators of Notes §1.4 (plan §2 "§1.4": G-1.4-1 .. G-1.4-4).

use dm_kit::practice::{Grade, Question, QuestionKind};
use dm_kit::{PracticeGen, Rng};

use crate::engine::claims::{check, claim_info, first_counterexample, ClaimId, Search};
use crate::engine::defs::{classify, Primality};

/// The generators of this section, in lesson order.
pub fn generators() -> Vec<PracticeGen> {
    vec![
        PracticeGen {
            id: "find-counterexample",
            title: "Find a counterexample",
            generate: gen_find_counterexample,
        },
        PracticeGen {
            id: "is-counterexample",
            title: "Is this a counterexample?",
            generate: gen_is_counterexample,
        },
        PracticeGen {
            id: "one-example",
            title: "What does one example do?",
            generate: gen_one_example,
        },
        PracticeGen {
            id: "common-multiple",
            title: "A common multiple",
            generate: gen_common_multiple,
        },
    ]
}

// ------------------------------------------------------------------ helpers

/// Largest absolute value a typed answer may have (keeps every number tested
/// below the exact-primality cap of the engine).
const ANSWER_CAP: i64 = 999_999;

fn grade(correct: bool, msg: &str, expl: &str) -> Grade {
    let head = if correct { "Correct." } else { "Not quite." };
    Grade {
        correct,
        feedback: format!("{head} {msg} {expl}"),
    }
}

/// Parse one typed integer (leading `+` and the Unicode minus allowed).
fn parse_one(text: &str) -> Option<i64> {
    let t = text.trim().replace('\u{2212}', "-");
    let t = t.strip_prefix('+').unwrap_or(&t);
    t.parse::<i64>().ok()
}

/// `Some(true)` prime, `Some(false)` not prime, `None` too large to decide.
fn is_prime(n: i64) -> Option<bool> {
    match classify(n) {
        Primality::Prime => Some(true),
        Primality::TooLarge => None,
        _ => Some(false),
    }
}

fn is_composite(n: i64) -> bool {
    matches!(classify(n), Primality::Composite { .. })
}

fn par(x: i64) -> String {
    if x < 0 {
        format!("({x})")
    } else {
        x.to_string()
    }
}

/// `n = a * b` as TeX for a composite `n`, else just `n`.
fn factor_tex(n: i64) -> String {
    match classify(n) {
        Primality::Composite { a, b } => format!("{n} = {a} \\cdot {b}"),
        _ => n.to_string(),
    }
}

// ------------------------------------------------------------ G-1.4-1

/// The two families of claims "for all x, f(x) is prime".
#[derive(Clone, Copy)]
enum Family {
    /// For every prime p, a*p + b is prime.
    Linear { a: i64, b: i64 },
    /// For every n >= 1, n^2 + n + c is prime.
    Quadratic { c: i64 },
}

impl Family {
    fn var(self) -> &'static str {
        match self {
            Family::Linear { .. } => "p",
            Family::Quadratic { .. } => "n",
        }
    }
    fn value(self, v: i64) -> i64 {
        match self {
            Family::Linear { a, b } => a * v + b,
            Family::Quadratic { c } => v * v + v + c,
        }
    }
    fn value_tex(self) -> String {
        match self {
            Family::Linear { a, b } => format!("{a}p + {b}"),
            Family::Quadratic { c } => format!("n^2 + n + {c}"),
        }
    }
    /// The value expression with `v` substituted for the variable.
    fn subst_tex(self, v: i64) -> String {
        match self {
            Family::Linear { a, b } => format!("{a} \\cdot {} + {b}", par(v)),
            Family::Quadratic { c } => format!("{}^2 + {} + {c}", par(v), par(v)),
        }
    }
    fn statement(self) -> String {
        match self {
            Family::Linear { .. } => {
                format!(
                    "For every prime $p$, the number ${}$ is prime.",
                    self.value_tex()
                )
            }
            Family::Quadratic { .. } => format!(
                "For every integer $n \\ge 1$, the number ${}$ is prime.",
                self.value_tex()
            ),
        }
    }
    /// Does `v` satisfy the hypothesis? `None`: too large to decide.
    fn hypothesis(self, v: i64) -> Option<bool> {
        match self {
            Family::Linear { .. } => is_prime(v),
            Family::Quadratic { .. } => Some(v >= 1),
        }
    }
    fn hypothesis_words(self) -> &'static str {
        match self {
            Family::Linear { .. } => "is not a prime",
            Family::Quadratic { .. } => "is not at least 1",
        }
    }
    /// Least counterexample with |v| <= 200, if any.
    fn first(self) -> Option<i64> {
        (1..=200).find(|&v| self.hypothesis(v) == Some(true) && is_composite(self.value(v)))
    }
}

fn gen_find_counterexample(seed: u64) -> Question {
    let mut rng = Rng::new(seed);
    let mut chosen = None;
    for _ in 0..64 {
        let fam = if rng.coin() {
            let a = *rng.pick(&[2i64, 4, 6]).unwrap_or(&2);
            let b = 2 * rng.range(0, 7) + 1;
            Family::Linear { a, b }
        } else {
            Family::Quadratic {
                c: *rng.pick(&[1i64, 5, 11, 17]).unwrap_or(&1),
            }
        };
        if let Some(first) = fam.first() {
            chosen = Some((fam, first));
            break;
        }
    }
    let (fam, first) = chosen.unwrap_or((Family::Linear { a: 2, b: 1 }, 7));
    let var = fam.var();
    let hyp = match fam {
        Family::Linear { .. } => "$p$ is prime",
        Family::Quadratic { .. } => "$n \\ge 1$",
    };
    let x = fam.value(first);
    let expl = format!(
        "The least counterexample is ${var} = {first}$: it meets the hypothesis ({hyp}) and ${} = {}$, so the conclusion fails. Any other value that meets the hypothesis and makes the number composite also works, so the answer is not unique.",
        fam.subst_tex(first),
        factor_tex(x)
    );
    let prompt = format!(
        "{} This claim is false. Give one integer ${var}$ that is a counterexample, that is, one that meets the hypothesis ({hyp}) while the conclusion fails. Type a single integer.",
        fam.statement()
    );
    let mut q = Question::custom(prompt, first.to_string(), expl.clone(), move |text| {
        let Some(v) = parse_one(text) else {
            return grade(false, "Type a single integer, such as 7.", &expl);
        };
        if v.abs() > ANSWER_CAP {
            return grade(
                false,
                "Use an integer of absolute value below one million.",
                &expl,
            );
        }
        match fam.hypothesis(v) {
            Some(false) => {
                return grade(
                    false,
                    &format!(
                    "${v}$ {}, so it does not meet the hypothesis and cannot be a counterexample.",
                    fam.hypothesis_words()
                ),
                    &expl,
                )
            }
            None => return grade(false, "That number is too large to test exactly.", &expl),
            Some(true) => {}
        }
        let x = fam.value(v);
        match is_prime(x) {
            Some(false) => grade(
                true,
                &format!("${v}$ meets the hypothesis and ${x}$ is not prime (${}$).", factor_tex(x)),
                &expl,
            ),
            Some(true) => grade(
                false,
                &format!("${v}$ meets the hypothesis, but ${x}$ is prime, so the conclusion holds there."),
                &expl,
            ),
            None => grade(false, "That number is too large to test exactly.", &expl),
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Type one integer, e.g. 7.");
    }
    q
}

// ------------------------------------------------------------ G-1.4-2

fn gen_is_counterexample(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(1000));
    let ids = [
        ClaimId::TwoPowPlusOne,
        ClaimId::FourSquareMinusOne,
        ClaimId::PrimeOnce,
        ClaimId::TripleComposite,
        ClaimId::SquareMinusFour,
    ];
    let id = *rng.pick(&ids).unwrap_or(&ids[1]);
    let info = claim_info(id);
    let spec = info.vars[0];
    let first = match first_counterexample(id, 200) {
        Ok(Search::Found(v)) if v.len() == 1 => v[0],
        _ => 3,
    };
    let near = (first + rng.range(-5, 8)).clamp(spec.min, spec.max);
    let (v, inst) = match check(id, &[near]) {
        Ok(i) => (near, i),
        Err(_) => match check(id, &[first]) {
            Ok(i) => (first, i),
            Err(_) => (
                0,
                crate::engine::claims::Instance {
                    hypothesis: false,
                    conclusion: false,
                    why: vec!["no data".into()],
                },
            ),
        },
    };
    let correct = if inst.is_counterexample() {
        0
    } else if !inst.hypothesis {
        1
    } else {
        2
    };
    let options = [
        "A counterexample: the hypothesis holds and the conclusion fails",
        "Not a counterexample: the hypothesis fails here",
        "Not a counterexample: the hypothesis and the conclusion both hold here",
    ];
    let mut order = [0usize, 1, 2];
    rng.shuffle(&mut order);
    let shuffled: Vec<String> = order.iter().map(|&i| options[i].to_string()).collect();
    let new_correct = order.iter().position(|&i| i == correct).unwrap_or(0);
    let verdict = match correct {
        0 => "so this is a counterexample",
        1 => "so this value says nothing against the claim",
        _ => "so the claim holds at this value",
    };
    Question {
        prompt: format!(
            "Claim: {} Is ${} = {}$ a counterexample to it?",
            info.tex, spec.name, v
        ),
        kind: QuestionKind::MultipleChoice {
            options: shuffled,
            correct: new_correct,
        },
        explanation: format!("{}; {verdict}.", inst.why.join("; ")),
    }
}

// ------------------------------------------------------------ G-1.4-3

struct Example {
    exists: bool,
    var: &'static str,
    statement: &'static str,
    domain: fn(i64) -> bool,
    prop: fn(i64) -> bool,
    sat: &'static [i64],
    viol: &'static [i64],
    detail: fn(i64) -> String,
}

fn odd(n: i64) -> bool {
    n.rem_euclid(2) == 1
}

fn is_square(n: i64) -> bool {
    n >= 0 && (0..=n).take_while(|k| k * k <= n).any(|k| k * k == n)
}

fn pr(n: i64) -> bool {
    is_prime(n) == Some(true)
}

fn parity_word(n: i64) -> &'static str {
    if odd(n) {
        "odd"
    } else {
        "even"
    }
}

fn prime_word(n: i64) -> String {
    if pr(n) {
        format!("${n}$ is prime")
    } else if is_composite(n) {
        format!("${}$, so ${n}$ is not prime", factor_tex(n))
    } else {
        format!("${n}$ is not prime")
    }
}

fn bank() -> Vec<Example> {
    vec![
        Example {
            exists: true,
            var: "n",
            statement: "Some positive even integer is a perfect square.",
            domain: |_| true,
            prop: |n| n > 0 && !odd(n) && is_square(n),
            sat: &[4, 16, 36],
            viol: &[6, 10, 12],
            detail: |n| {
                format!(
                    "${n}$ is {}, and it {} a perfect square",
                    parity_word(n),
                    if is_square(n) { "is" } else { "is not" }
                )
            },
        },
        Example {
            exists: true,
            var: "n",
            statement: "Some prime is greater than $50$.",
            domain: |_| true,
            prop: |n| n > 50 && pr(n),
            sat: &[53, 59, 61],
            viol: &[47, 51, 57],
            detail: |n| {
                format!(
                    "${n} {} 50$ and {}",
                    if n > 50 { ">" } else { "\\le" },
                    prime_word(n)
                )
            },
        },
        Example {
            exists: true,
            var: "n",
            statement: "Some negative integer has square $49$.",
            domain: |_| true,
            prop: |n| n < 0 && n * n == 49,
            sat: &[-7],
            viol: &[7, -5, -9],
            detail: |n| {
                format!(
                    "${n}$ is {} and ${}^2 = {}$",
                    if n < 0 { "negative" } else { "not negative" },
                    par(n),
                    n * n
                )
            },
        },
        Example {
            exists: true,
            var: "n",
            statement: "Some positive integer is divisible by both $3$ and $5$.",
            domain: |_| true,
            prop: |n| n > 0 && n % 3 == 0 && n % 5 == 0,
            sat: &[15, 30, 45],
            viol: &[9, 10, 20],
            detail: |n| {
                format!(
                    "$3 {} {n}$ and $5 {} {n}$",
                    if n % 3 == 0 { "\\mid" } else { "\\nmid" },
                    if n % 5 == 0 { "\\mid" } else { "\\nmid" }
                )
            },
        },
        Example {
            exists: false,
            var: "n",
            statement: "Every prime is odd.",
            domain: pr,
            prop: odd,
            sat: &[7, 11, 13],
            viol: &[2],
            detail: |n| format!("{}, and it is {}", prime_word(n), parity_word(n)),
        },
        Example {
            exists: false,
            var: "n",
            statement: "Every positive integer $n$ satisfies $n^2 > n$.",
            domain: |n| n >= 1,
            prop: |n| n * n > n,
            sat: &[5, 9, 12],
            viol: &[1],
            detail: |n| {
                format!(
                    "${n}^2 = {}$, and ${} {n}$",
                    n * n,
                    if n * n > n { ">" } else { "\\not>" }
                )
            },
        },
        Example {
            exists: false,
            var: "n",
            statement: "Every odd integer $n > 1$ is prime.",
            domain: |n| odd(n) && n > 1,
            prop: pr,
            sat: &[7, 13, 17],
            viol: &[9, 15, 21],
            detail: |n| format!("${n}$ is odd and above $1$, and {}", prime_word(n)),
        },
        Example {
            exists: false,
            var: "m",
            statement: "For every integer $m > 1$, the number $m^2 - 4$ is composite.",
            domain: |m| m > 1,
            prop: |m| is_composite(m * m - 4),
            sat: &[6, 7, 9],
            viol: &[2, 3],
            detail: |m| {
                let x = m * m - 4;
                let tail = if is_composite(x) {
                    format!("${}$, which is composite", factor_tex(x))
                } else {
                    format!("${x}$, which is not composite")
                };
                format!("${m}^2 - 4 = {x}$; {tail}")
            },
        },
        Example {
            exists: false,
            var: "p",
            statement: "For every prime $p$, the number $2p + 1$ is prime.",
            domain: pr,
            prop: |p| pr(2 * p + 1),
            sat: &[5, 11, 23],
            viol: &[7, 13, 17],
            detail: |p| {
                format!(
                    "$2 \\cdot {p} + 1 = {}$ and {}",
                    2 * p + 1,
                    prime_word(2 * p + 1)
                )
            },
        },
    ]
}

fn gen_one_example(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(2000));
    let b = bank();
    let ex = &b[rng.index(b.len())];
    let satisfied = rng.coin();
    let pool = if satisfied { ex.sat } else { ex.viol };
    let v = *rng.pick(pool).unwrap_or(&pool[0]);
    debug_assert!((ex.domain)(v) && (ex.prop)(v) == satisfied);
    // 0 proves, 1 disproves, 2 neither.
    let correct = match (ex.exists, satisfied) {
        (true, true) => 0,
        (false, false) => 1,
        _ => 2,
    };
    let order_labels = [
        "It proves the statement",
        "It disproves the statement",
        "It neither proves nor disproves the statement",
    ];
    let mut order = [0usize, 1, 2];
    rng.shuffle(&mut order);
    let options: Vec<String> = order.iter().map(|&i| order_labels[i].to_string()).collect();
    let new_correct = order.iter().position(|&i| i == correct).unwrap_or(0);
    let var = ex.var;
    let why = match correct {
        0 => "An existence statement is proved by one example that has the property.",
        1 => "A universal statement is refuted by one example (in its range) where the property fails.",
        _ if ex.exists => {
            "An existence statement is not refuted by one example that fails: another value might work."
        }
        _ => "A universal statement is never proved by examples that work: other values might fail.",
    };
    Question {
        prompt: format!(
            "Statement: {} We test the value ${var} = {v}$, and the property {} there. What does this one example do for the statement?",
            ex.statement,
            if satisfied { "holds" } else { "fails" }
        ),
        kind: QuestionKind::MultipleChoice {
            options,
            correct: new_correct,
        },
        explanation: format!("At ${var} = {v}$: {}. {why}", (ex.detail)(v)),
    }
}

// ------------------------------------------------------------ G-1.4-4

fn gcd_u128(a: u128, b: u128) -> u128 {
    if b == 0 {
        a
    } else {
        gcd_u128(b, a % b)
    }
}

/// Least common multiple of 2..=n.
fn lcm_upto(n: u32) -> u128 {
    (2..=u128::from(n)).fold(1, |l, k| l / gcd_u128(l, k) * k)
}

/// Least k in 2..=n with k not dividing m (m >= 1).
fn first_non_divisor(m: i64, n: u32) -> Option<u32> {
    (2..=n).find(|&k| m % i64::from(k) != 0)
}

/// TeX for the list 2, ..., n, written out in full for n <= 4.
fn range_list_tex(n: u32) -> String {
    match n {
        3 => "2$ and $3".to_string(),
        4 => "2, 3, 4".to_string(),
        _ => format!("2, 3, \\dots, {n}"),
    }
}

fn gen_common_multiple(seed: u64) -> Question {
    let mut rng = Rng::new(seed.wrapping_add(3000));
    let n = rng.range(3, 10) as u32;
    let l = lcm_upto(n);
    let l64 = i64::try_from(l).unwrap_or(1);
    let expl = format!(
        "The least such number is ${l64}$, the least common multiple of ${}$. Every positive multiple of it works too, for instance ${}$, so the answer is not unique.",
        range_list_tex(n),
        2 * l64
    );
    let prompt = format!(
        "Give a positive integer that is divisible by {} ${}$. Many answers are right; type one.",
        if n == 3 { "both" } else { "each of" },
        range_list_tex(n)
    );
    let mut q = Question::custom(prompt, l64.to_string(), expl.clone(), move |text| {
        let Some(m) = parse_one(text) else {
            return grade(false, "Type a single positive integer.", &expl);
        };
        if m < 1 {
            return grade(false, "The number must be positive.", &expl);
        }
        if m > 1_000_000_000_000 {
            return grade(false, "Use a number of at most $10^{12}$.", &expl);
        }
        match first_non_divisor(m, n) {
            None => grade(
                true,
                &format!(
                    "{} ${}$ {} ${m}$.",
                    if n == 3 { "Both" } else { "Each of" },
                    range_list_tex(n),
                    if n == 3 { "divide" } else { "divides" }
                ),
                &expl,
            ),
            Some(k) => grade(false, &format!("${k} \\nmid {m}$."), &expl),
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("Type one positive integer, e.g. 60.");
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use dm_kit::practice::Answer;
    use std::collections::BTreeSet;

    #[test]
    fn common_multiple_reads_well_for_every_seed() {
        let mut saw3 = false;
        for seed in 0..200 {
            let q = gen_common_multiple(seed);
            assert!(!q.prompt.contains("dots, 3$"), "{seed}: {}", q.prompt);
            assert!(!q.explanation.contains("dots, 3$"), "{seed}");
            if q.prompt.contains("both $2$ and $3$") {
                saw3 = true;
                assert!(q.explanation.contains("$2$ and $3$"));
                let fb = q.grade(&Answer::Text("6".into())).feedback;
                assert!(fb.contains("Both $2$ and $3$ divide $6$"), "{fb}");
            }
            assert!(q.grade(&q.correct_answer()).correct);
        }
        assert!(saw3);
    }

    fn wrong_answer(q: &Question) -> Answer {
        match &q.kind {
            QuestionKind::MultipleChoice { options, correct } => {
                Answer::Choice((*correct + 1) % options.len())
            }
            _ => Answer::Text("abc".into()),
        }
    }

    #[test]
    fn generators_are_consistent() {
        for g in generators() {
            for seed in (0..200).chain([u64::MAX, u64::MAX - 1]) {
                let q = (g.generate)(seed);
                assert!(
                    q.grade(&q.correct_answer()).correct,
                    "{} seed {seed}: reference answer rejected",
                    g.id
                );
                assert!(
                    !q.grade(&wrong_answer(&q)).correct,
                    "{} seed {seed}: wrong answer accepted",
                    g.id
                );
                for t in q.texts() {
                    assert!(!t.trim().is_empty(), "{} seed {seed}: empty text", g.id);
                    assert_eq!(t.matches('$').count() % 2, 0, "{} seed {seed}: {t}", g.id);
                }
                if let QuestionKind::MultipleChoice { options, .. } = &q.kind {
                    let set: BTreeSet<_> = options.iter().collect();
                    assert_eq!(set.len(), options.len(), "{} seed {seed}", g.id);
                }
            }
        }
    }

    #[test]
    fn counterexample_accepts_any_valid_and_rejects_others() {
        // Find a seed for the linear family 2p + 1 style claims by scanning.
        for seed in 0..200 {
            let q = gen_find_counterexample(seed);
            let QuestionKind::Custom { grader, .. } = &q.kind else {
                panic!("not custom")
            };
            let g = |t: &str| (grader.0)(t).correct;
            assert!(!g(""), "empty");
            assert!(!g("1.5"));
            assert!(!g("0"), "0 fails both hypotheses");
            assert!(!g("-4"));
            assert!(!g("1000000"));
            // Brute force: every value of 1..=300 is accepted iff valid.
            for v in 1..=300i64 {
                let ok_text = q.prompt.contains("prime $p$");
                let hyp = if ok_text { pr(v) } else { v >= 1 };
                let concl_fails = {
                    let x = if ok_text {
                        // read a, b from prompt: "$ap + b$"
                        let s = q.prompt.split('$').nth(3).unwrap_or("");
                        let (a, b) = s.split_once("p + ").unwrap_or(("2", "1"));
                        a.parse::<i64>().unwrap_or(2) * v + b.parse::<i64>().unwrap_or(1)
                    } else {
                        let s = q.prompt.split('$').nth(3).unwrap_or("");
                        let c = s
                            .rsplit("+ ")
                            .next()
                            .unwrap_or("1")
                            .parse::<i64>()
                            .unwrap_or(1);
                        v * v + v + c
                    };
                    is_composite(x)
                };
                assert_eq!(g(&v.to_string()), hyp && concl_fails, "seed {seed} v {v}");
            }
        }
    }

    #[test]
    fn seed_zero_is_stable_and_mixed() {
        let q = gen_find_counterexample(0);
        assert!(q.prompt.contains("counterexample"));
        let kinds: BTreeSet<usize> = (0..200)
            .filter_map(|s| match gen_is_counterexample(s).kind {
                QuestionKind::MultipleChoice { options, correct } => {
                    let _ = options;
                    Some(correct)
                }
                _ => None,
            })
            .collect();
        assert!(!kinds.is_empty());
    }

    #[test]
    fn is_counterexample_covers_all_verdicts() {
        let mut seen = BTreeSet::new();
        for s in 0..400 {
            let q = gen_is_counterexample(s);
            if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
                seen.insert(options[*correct].clone());
            }
        }
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn one_example_bank_is_true_and_all_outcomes_occur() {
        for e in bank() {
            for &v in e.sat {
                assert!((e.domain)(v) && (e.prop)(v), "{} sat {v}", e.statement);
            }
            for &v in e.viol {
                assert!((e.domain)(v) && !(e.prop)(v), "{} viol {v}", e.statement);
            }
            assert!(!(e.detail)(e.sat[0]).is_empty());
        }
        let mut seen = BTreeSet::new();
        for s in 0..300 {
            let q = gen_one_example(s);
            if let QuestionKind::MultipleChoice { options, correct } = &q.kind {
                seen.insert(options[*correct].clone());
            }
        }
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn common_multiple_accepts_multiples_only() {
        for seed in 0..200 {
            let q = gen_common_multiple(seed);
            let n = if q.prompt.contains("$2$ and $3$") {
                3
            } else if q.prompt.contains("$2, 3, 4$") {
                4
            } else {
                q.prompt
                    .split("\\dots, ")
                    .nth(1)
                    .and_then(|s| s.split('$').next())
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(0)
            };
            assert!((3..=10).contains(&n));
            let l = lcm_upto(n) as i64;
            for t in [l, 2 * l, 7 * l] {
                assert!(q.grade_text(&t.to_string()).correct);
            }
            for t in [
                "0",
                "-60",
                "1",
                &(l - 1).to_string(),
                "1000000000001",
                "x",
                "",
            ] {
                assert!(!q.grade_text(t).correct, "{t}");
            }
        }
        // n = 6: 60 and 120 work, 30 does not (4 does not divide it).
        let q = (0..200)
            .map(gen_common_multiple)
            .find(|q| q.prompt.contains("dots, 6"))
            .unwrap();
        assert!(q.grade_text("60").correct && q.grade_text("120").correct);
        assert!(!q.grade_text("30").correct);
    }

    #[test]
    fn counterexample_explanation_shows_true_arithmetic() {
        for seed in 0..200u64 {
            let q = gen_find_counterexample(seed);
            let e = &q.explanation;
            let linear = e.contains("is $p = ");
            let first: i64 = e
                .split("is $")
                .nth(1)
                .unwrap()
                .split('$')
                .next()
                .unwrap()
                .split(" = ")
                .nth(1)
                .unwrap()
                .parse()
                .unwrap();
            let (a, b, x) = if linear {
                // recover a, b from the prompt "$a p + b$"
                let body = q
                    .prompt
                    .split("number $")
                    .nth(1)
                    .unwrap()
                    .split('$')
                    .next()
                    .unwrap();
                let (l, r) = body.split_once("p + ").unwrap();
                let a: i64 = l.parse().unwrap();
                let b: i64 = r.parse().unwrap();
                (a, b, a * first + b)
            } else {
                let body = q
                    .prompt
                    .split("number $")
                    .nth(1)
                    .unwrap()
                    .split('$')
                    .next()
                    .unwrap();
                let c: i64 = body.rsplit("+ ").next().unwrap().parse().unwrap();
                (0, c, first * first + first + c)
            };
            let want = if linear {
                format!("${a} \\cdot {first} + {b} = {x} = ")
            } else {
                format!("${first}^2 + {first} + {b} = {x} = ")
            };
            assert!(e.contains(&want), "seed {seed}: {e} lacks {want}");
            assert!(!is_prime_i(x), "seed {seed}");
            let tail = e.split(&want).nth(1).unwrap().split('$').next().unwrap();
            let (f, g) = tail.split_once(" \\cdot ").unwrap();
            let (f, g): (i64, i64) = (f.parse().unwrap(), g.parse().unwrap());
            assert_eq!(f * g, x, "seed {seed}");
            assert!(f > 1 && g > 1);
            if linear {
                assert!(e.contains("\\cdot"));
            }
        }
    }

    fn is_prime_i(n: i64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
    }
}
