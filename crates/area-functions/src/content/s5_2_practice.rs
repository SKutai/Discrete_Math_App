//! Practice generators of Notes §5.2, graded exactly with `engine::{compose, preimage, finite_map}`.
//!
//! Every generator is a pure `fn(seed) -> Question`; the same seed gives the same
//! item. Items are new (never the notes' exercises). Inputs are `1, ..., n`, the
//! middle set `B` uses the letters `a, b, c, ...` and the last set `C` uses `x, y, z, ...`.

use std::collections::BTreeSet;

use dm_kit::practice::{parse_int_list, parse_int_set, Grade, Question, QuestionKind};
use dm_kit::Rng;

use crate::engine::compose::{compose, ComposeError};
use crate::engine::finite_map::FnTable;
use crate::engine::preimage::preimage;

const B_LETTERS: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];
const C_LETTERS: [char; 6] = ['x', 'y', 'z', 'w', 'v', 'u'];

fn b_letter(i: usize) -> char {
    B_LETTERS.get(i).copied().unwrap_or('?')
}

fn c_letter(i: usize) -> char {
    C_LETTERS.get(i).copied().unwrap_or('?')
}

fn set_of(items: &[String]) -> String {
    format!(r"\{{{}\}}", items.join(", "))
}

fn nums(n: usize) -> Vec<String> {
    (1..=n).map(|i| i.to_string()).collect()
}

fn fallback() -> Question {
    // Unreachable: every generator builds in-bounds data. Kept so no generator can panic.
    Question {
        prompt:
            r"True or false: the identity function $\mathrm{id}_A$ is injective for every set $A$."
                .to_string(),
        kind: QuestionKind::TrueFalse { answer: true },
        explanation: r"If $\mathrm{id}_A(a) = \mathrm{id}_A(b)$ then $a = b$ by definition."
            .to_string(),
    }
}

fn graded(ok: bool, sample: &str, why: &str) -> Grade {
    Grade {
        correct: ok,
        feedback: if ok {
            format!("Correct. {why}")
        } else {
            format!("Not quite. The answer is {sample}. {why}")
        },
    }
}

// ------------------------------------------------------------ pr-5.2-compose

/// Words of a typed answer: commas, spaces and one pair of outer brackets are ignored.
fn words(text: &str) -> Vec<String> {
    text.trim()
        .trim_matches(|c| matches!(c, '(' | ')' | '[' | ']' | '{' | '}'))
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// `(g o f)(1), ..., (g o f)(n)` for random finite maps, or `undefined` when the
/// domain of `g` is not the codomain of `f` as a set (about one item in five).
pub fn gen_compose(seed: u64) -> Question {
    let mut r = Rng::new(seed);
    let n = r.range(2, 5) as usize;
    let m = r.range(2, 5) as usize;
    let p = r.range(2, 4) as usize;
    let f_vals: Vec<usize> = (0..n).map(|_| r.index(m)).collect();
    let g_vals: Vec<usize> = (0..m).map(|_| r.index(p)).collect();
    let mismatch = r.index(5) == 0;

    // The labels of the domain of g (indices into B_LETTERS), and g's value on each.
    let mut dom: Vec<usize> = (0..m).collect();
    let mut vals: Vec<usize> = g_vals.clone();
    if mismatch {
        match r.index(3) {
            0 => {
                // lose a letter
                let k = r.index(m);
                dom.remove(k);
                vals.remove(k);
            }
            1 => {
                // gain a letter
                dom.push(m);
                vals.push(r.index(p));
            }
            _ => {
                // swap a letter for a new one: same size, different set
                let k = r.index(m);
                if let Some(d) = dom.get_mut(k) {
                    *d = m;
                }
            }
        }
    }
    // Present g's table in a shuffled order so the order of B is not a giveaway.
    let mut order: Vec<usize> = (0..dom.len()).collect();
    if r.coin() {
        r.shuffle(&mut order);
    }

    // Engine grading. Equal sets: re-index g to B's order and compose. Different sets:
    // `compose` refuses when the sizes differ; when only a label differs the sets differ too.
    let same_set = {
        let a: BTreeSet<usize> = dom.iter().copied().collect();
        let b: BTreeSet<usize> = (0..m).collect();
        a == b
    };
    let expected: Option<Vec<usize>> = if same_set {
        let mut by_b = vec![0usize; m];
        for (&d, &v) in dom.iter().zip(vals.iter()) {
            if let Some(slot) = by_b.get_mut(d) {
                *slot = v;
            }
        }
        match (FnTable::new(m, f_vals.clone()), FnTable::new(p, by_b)) {
            (Some(f), Some(g)) => compose(&f, &g).ok().map(|h| h.values().to_vec()),
            _ => return fallback(),
        }
    } else {
        if dom.len() != m {
            let (Some(f), Some(g)) = (
                FnTable::new(m, f_vals.clone()),
                FnTable::new(p, vals.iter().map(|&v| v.min(p - 1)).collect()),
            ) else {
                return fallback();
            };
            debug_assert!(matches!(
                compose(&f, &g),
                Err(ComposeError::Mismatch { .. })
            ));
        }
        None
    };

    let b_set = set_of(&(0..m).map(|i| b_letter(i).to_string()).collect::<Vec<_>>());
    let c_set = set_of(&(0..p).map(|i| c_letter(i).to_string()).collect::<Vec<_>>());
    let d_set = set_of(
        &order
            .iter()
            .filter_map(|&k| dom.get(k))
            .map(|&d| b_letter(d).to_string())
            .collect::<Vec<_>>(),
    );
    let f_text: Vec<String> = f_vals
        .iter()
        .enumerate()
        .map(|(i, &v)| format!("f({}) = {}", i + 1, b_letter(v)))
        .collect();
    let g_text: Vec<String> = order
        .iter()
        .filter_map(|&k| Some((dom.get(k)?, vals.get(k)?)))
        .map(|(&d, &v)| format!("g({}) = {}", b_letter(d), c_letter(v)))
        .collect();

    let (sample, why) = match &expected {
        Some(h) => {
            let letters: Vec<String> = h.iter().map(|&v| c_letter(v).to_string()).collect();
            let steps: Vec<String> = f_vals
                .iter()
                .zip(h.iter())
                .enumerate()
                .map(|(i, (&b, &c))| {
                    format!(
                        "(g \\circ f)({}) = g({}) = {}",
                        i + 1,
                        b_letter(b),
                        c_letter(c)
                    )
                })
                .collect();
            (
                letters.join(", "),
                format!("Apply $f$ first, then $g$: ${}$.", steps.join(",\\ ")),
            )
        }
        None => (
            "undefined".to_string(),
            format!(
                "The codomain of $f$ is ${b_set}$ but the domain of $g$ is ${d_set}$. These are different sets, so $g \\circ f$ is not defined (Definition 5.2.0.1)."
            ),
        ),
    };

    let prompt = format!(
        r"Let $A = {}$, $B = {b_set}$ and $C = {c_set}$. The function $f \colon A \to B$ is given by ${}$. The function $g$ has codomain $C$ and domain ${d_set}$, and is given by ${}$. Type $(g \circ f)(1), \dots, (g \circ f)({n})$ in this order, separated by commas, or the word undefined if $g \circ f$ does not exist.",
        set_of(&nums(n)),
        f_text.join(r",\ "),
        g_text.join(r",\ "),
    );

    let expected_words: Option<Vec<String>> = expected
        .as_ref()
        .map(|h| h.iter().map(|&v| c_letter(v).to_string()).collect());
    let why_c = why.clone();
    let sample_c = sample.clone();
    let mut q = Question::custom(prompt, sample.clone(), why, move |text: &str| {
        let ok = match &expected_words {
            None => text.trim().eq_ignore_ascii_case("undefined"),
            Some(w) => words(text) == *w,
        };
        graded(ok, &sample_c, &why_c)
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint =
            Some("letters of C separated by commas, e.g. x, y, x; or the word undefined");
    }
    q
}

// ---------------------------------------------------------- pr-5.2-preimage

fn mask_to_set(mask: u16, n: usize) -> BTreeSet<i64> {
    (0..n.min(16))
        .filter(|&i| (mask >> i) & 1 == 1)
        .map(|i| i as i64 + 1)
        .collect()
}

fn set_text(s: &BTreeSet<i64>) -> String {
    format!(
        "{{{}}}",
        s.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
    )
}

/// Parses a typed set of integers; accepts `{}`, the symbol ∅ and `\varnothing` for the empty set.
fn parse_set(text: &str) -> Result<BTreeSet<i64>, String> {
    let t = text.trim();
    if t == "\u{2205}" || t == r"\varnothing" || t.eq_ignore_ascii_case("empty") {
        return Ok(BTreeSet::new());
    }
    if t.is_empty() {
        return Err("Type a set such as {1, 3}, or {} for the empty set.".to_string());
    }
    parse_int_set(t)
}

/// `f^{-1}(T)` for a random finite `f` and `T ⊆ B`; about one item in four has `T` made of unhit values.
pub fn gen_preimage(seed: u64) -> Question {
    let mut r = Rng::new(seed.wrapping_add(21_000));
    let n = r.range(3, 6) as usize;
    let m = r.range(3, 6) as usize;
    // f hits only h of the m values, so unhit values exist (and f is rarely injective).
    let h = r.range(2, m as i64) as usize;
    let mut pool: Vec<usize> = (0..m).collect();
    r.shuffle(&mut pool);
    let hit: Vec<usize> = pool.iter().copied().take(h).collect();
    let unhit: Vec<usize> = pool.iter().copied().skip(h).collect();
    let vals: Vec<usize> = (0..n).map(|_| hit[r.index(hit.len())]).collect();
    let Some(f) = FnTable::new(m, vals.clone()) else {
        return fallback();
    };
    // T: all-unhit about a quarter of the time, otherwise a random nonempty subset of B.
    let mut t_set: BTreeSet<usize> = BTreeSet::new();
    if r.index(4) == 0 && !unhit.is_empty() {
        let k = r.range(1, unhit.len() as i64) as usize;
        t_set.extend(unhit.iter().copied().take(k));
    } else {
        for b in 0..m {
            if r.coin() {
                t_set.insert(b);
            }
        }
        if t_set.is_empty() {
            t_set.insert(r.index(m));
        }
    }
    let t_mask: u16 = t_set.iter().fold(0u16, |acc, &b| acc | (1 << b));
    let answer = mask_to_set(preimage(&f, t_mask), n);

    let f_text: Vec<String> = vals
        .iter()
        .enumerate()
        .map(|(i, &v)| format!("f({}) = {}", i + 1, b_letter(v)))
        .collect();
    let t_text: Vec<String> = t_set.iter().map(|&b| b_letter(b).to_string()).collect();
    let b_set = set_of(&(0..m).map(|i| b_letter(i).to_string()).collect::<Vec<_>>());
    let prompt = format!(
        r"Let $A = {}$, $B = {b_set}$ and let $f \colon A \to B$ be given by ${}$. Let $T = {}$. Type the pre-image $f^{{-1}}(T)$ as a set, for example {{1, 2}}; type {{}} or ∅ for the empty set.",
        set_of(&nums(n)),
        f_text.join(r",\ "),
        set_of(&t_text),
    );
    let why = if answer.is_empty() {
        r"No input is sent into $T$, so the pre-image $\{x \in A : f(x) \in T\}$ is empty."
            .to_string()
    } else {
        r"Collect the inputs $x$ with $f(x) \in T$, that is, $f^{-1}(T) = \{x \in A : f(x) \in T\}$; values of $T$ that are never hit add nothing.".to_string()
    };
    let sample = set_text(&answer);
    let (sample_c, why_c, answer_c) = (sample.clone(), why.clone(), answer.clone());
    let mut q = Question::custom(prompt, sample, why, move |text: &str| {
        match parse_set(text) {
            Ok(s) => graded(s == answer_c, &sample_c, &why_c),
            Err(e) => Grade {
                correct: false,
                feedback: e,
            },
        }
    });
    if let QuestionKind::Custom { format_hint, .. } = &mut q.kind {
        *format_hint = Some("a set of inputs, e.g. {1, 3}; {} or \u{2205} for the empty set");
    }
    q
}

// ------------------------------------------------------------- pr-5.2-affine

/// `an + b` as TeX with the usual simplifications.
fn affine_tex(a: i64, b: i64) -> String {
    match (a, b) {
        (0, 0) => "0".to_string(),
        (0, b) => b.to_string(),
        (a, 0) => format!("{}n", coef(a)),
        (a, b) if b > 0 => format!("{}n + {b}", coef(a)),
        (a, b) => format!("{}n - {}", coef(a), -b),
    }
}

fn coef(a: i64) -> String {
    match a {
        1 => String::new(),
        -1 => "-".to_string(),
        a => a.to_string(),
    }
}

/// `(g o f)(n) = pn + q` for `f(n) = an + b`, `g(n) = cn + d` on the integers;
/// about three items in ten ask for `f o g` instead.
pub fn gen_affine(seed: u64) -> Question {
    let mut r = Rng::new(seed.wrapping_add(33_000));
    let (a, b, c, d) = (
        r.range(-6, 6),
        r.range(-6, 6),
        r.range(-6, 6),
        r.range(-6, 6),
    );
    let g_first = r.index(10) >= 3;
    // g after f: c(an + b) + d. f after g: a(cn + d) + b.
    let ((p, q), name, inner) = if g_first {
        ((c * a, c * b + d), r"g \circ f", (a, b))
    } else {
        ((a * c, a * d + b), r"f \circ g", (c, d))
    };
    let (in_name, out_name) = if g_first { ("f", "g") } else { ("g", "f") };
    let prompt = format!(
        r"Let $f, g \colon \mathbb Z \to \mathbb Z$ be given by $f(n) = {}$ and $g(n) = {}$. The composite ${name}$ has the form $({name})(n) = pn + q$ with integers $p$ and $q$. Type $p, q$ (the two numbers separated by a comma).",
        affine_tex(a, b),
        affine_tex(c, d),
    );
    let why = format!(
        r"${name}$ applies ${in_name}$ first: $({name})(n) = {out_name}({in_name}(n)) = {out_name}({}) = {}$, so $p = {p}$ and $q = {q}$.",
        affine_tex(inner.0, inner.1),
        affine_tex(p, q),
    );
    let sample = format!("{p}, {q}");
    let (sample_c, why_c) = (sample.clone(), why.clone());
    let mut qn = Question::custom(
        prompt,
        sample,
        why,
        move |text: &str| match parse_int_list(text) {
            Ok(v) if v.len() == 2 => graded(v == [p, q], &sample_c, &why_c),
            Ok(_) => Grade {
                correct: false,
                feedback: "Type exactly two integers: p, q.".to_string(),
            },
            Err(e) => Grade {
                correct: false,
                feedback: e,
            },
        },
    );
    if let QuestionKind::Custom { format_hint, .. } = &mut qn.kind {
        *format_hint = Some("two integers p, q, e.g. -6, 8");
    }
    qn
}

#[cfg(test)]
mod tests {
    use super::*;

    type Gen = fn(u64) -> Question;
    const GENS: [(&str, Gen); 3] = [
        ("compose", gen_compose),
        ("preimage", gen_preimage),
        ("affine", gen_affine),
    ];

    #[test]
    fn every_generator_accepts_its_answer_rejects_garbage_and_is_deterministic() {
        for (name, g) in GENS {
            for seed in 0..400 {
                let q = g(seed);
                assert!(q.grade(&q.correct_answer()).correct, "{name} {seed}");
                assert!(!q.grade_text("zzz 12345").correct, "{name} {seed} garbage");
                assert!(!q.grade_text("").correct, "{name} {seed} empty");
                let again = g(seed);
                assert_eq!(
                    (
                        again.prompt.clone(),
                        again.explanation.clone(),
                        sample_of(&again)
                    ),
                    (q.prompt.clone(), q.explanation.clone(), sample_of(&q)),
                    "{name} {seed} not deterministic"
                );
                for t in q.texts() {
                    assert_eq!(dm_kit::richtext::unterminated(&t), 0, "{name} {seed}: {t}");
                }
            }
        }
    }

    fn sample_of(q: &Question) -> String {
        match &q.kind {
            QuestionKind::Custom { sample_answer, .. } => sample_answer.clone(),
            _ => String::new(),
        }
    }

    #[test]
    fn compose_has_mismatches_and_graded_lists() {
        let (mut undef, mut def) = (0, 0);
        for seed in 0..400 {
            let q = gen_compose(seed);
            let s = sample_of(&q);
            if s == "undefined" {
                undef += 1;
                assert!(q.grade_text("UNDEFINED").correct);
                assert!(!q.grade_text("x, y").correct);
            } else {
                def += 1;
                let w = words(&s);
                assert!(q.grade_text(&format!("({})", w.join(" ,  "))).correct);
                assert!(!q.grade_text("undefined").correct);
                let mut rev = w.clone();
                rev.reverse();
                if rev != w {
                    assert!(!q.grade_text(&rev.join(", ")).correct, "order matters");
                }
            }
        }
        assert!(undef > 40 && undef < 140, "mismatch rate {undef}/{def}");
    }

    #[test]
    fn affine_matches_pointwise_evaluation() {
        let mut both_orders = BTreeSet::new();
        for seed in 0..400 {
            let q = gen_affine(seed);
            let v = parse_int_list(&sample_of(&q)).unwrap();
            let (p, qq) = (v[0], v[1]);
            // Recover the data from the prompt text and evaluate the composite directly.
            let prompt = q.prompt.clone();
            let f_part = prompt
                .split("$f(n) = ")
                .nth(1)
                .unwrap()
                .split('$')
                .next()
                .unwrap();
            let g_part = prompt
                .split("$g(n) = ")
                .nth(1)
                .unwrap()
                .split('$')
                .next()
                .unwrap();
            let ev = |t: &str, n: i64| -> i64 {
                let t = t.replace(' ', "");
                let (mut total, mut sign, mut cur, mut has_n) = (0i64, 1i64, String::new(), false);
                let flush = |sign: i64, cur: &mut String, has_n: &mut bool, total: &mut i64| {
                    if cur.is_empty() && !*has_n {
                        return;
                    }
                    let k = match cur.as_str() {
                        "" => 1,
                        s => s.parse::<i64>().unwrap(),
                    };
                    *total += sign * if *has_n { k * n } else { k };
                    cur.clear();
                    *has_n = false;
                };
                for ch in t.chars() {
                    match ch {
                        '+' | '-' => {
                            flush(sign, &mut cur, &mut has_n, &mut total);
                            sign = if ch == '-' { -1 } else { 1 };
                        }
                        'n' => has_n = true,
                        d => cur.push(d),
                    }
                }
                flush(sign, &mut cur, &mut has_n, &mut total);
                total
            };
            let g_first = prompt.contains(r"composite $g \circ f$");
            both_orders.insert(g_first);
            for n in [-3, 0, 1, 4] {
                let direct = if g_first {
                    ev(g_part, ev(f_part, n))
                } else {
                    ev(f_part, ev(g_part, n))
                };
                assert_eq!(direct, p * n + qq, "seed {seed} n {n}: {prompt}");
            }
            assert!(q.grade_text(&format!("{p},{qq}")).correct);
            assert!(!q.grade_text(&format!("{}, {qq}", p + 1)).correct);
            assert!(!q.grade_text(&format!("{p}")).correct);
        }
        assert_eq!(both_orders.len(), 2);
    }

    #[test]
    fn preimage_answers_are_sets_and_empty_is_accepted() {
        let (mut empty, mut nonempty) = (0, 0);
        for seed in 0..400 {
            let q = gen_preimage(seed);
            let s = sample_of(&q);
            let set = parse_set(&s).unwrap();
            if set.is_empty() {
                empty += 1;
                assert!(q.grade_text("{}").correct);
                assert!(q.grade_text("\u{2205}").correct);
                assert!(!q.grade_text("{1}").correct);
            } else {
                nonempty += 1;
                let rev: Vec<String> = set.iter().rev().map(i64::to_string).collect();
                assert!(
                    q.grade_text(&format!("{{ {} , {} }}", rev.join(" , "), rev[0]))
                        .correct
                );
                assert!(!q.grade_text("{}").correct);
                let mut bigger = set.clone();
                bigger.insert(99);
                assert!(!q.grade_text(&set_text(&bigger)).correct);
            }
        }
        assert!(empty > 20 && nonempty > 150, "{empty} {nonempty}");
    }
}
