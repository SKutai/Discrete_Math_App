//! Independent review tests for the §2.1 P1 items: `engine::powertree` (the power-set decision
//! tree lab), practice G4 (power set: list it or count it), G5 (subset or witness) and puzzle 4
//! (Proposition 2.1.0.4, p. 49). Expected values are written out by hand here.
//! Tests marked `#[ignore]` document open review findings; they fail until the finding is fixed.

use std::collections::BTreeSet;

use area_logic_sets::content::s2_1::section;
use area_logic_sets::engine::powertree::{build, read, InputError, TreeError, MAX_TREE_BASE};
use area_logic_sets::engine::roster::{parse_roster, SetVal};
use dm_kit::practice::{Question, QuestionKind};
use dm_kit::puzzle::Puzzle;

fn gen(id: &str, seed: u64) -> Question {
    let sec = section();
    let g = sec
        .practice
        .iter()
        .find(|g| g.id == id)
        .unwrap_or_else(|| panic!("generator {id}"));
    (g.generate)(seed)
}

fn puzzle(id: &str) -> Puzzle {
    section()
        .puzzles
        .into_iter()
        .find(|p| p.id == id)
        .unwrap_or_else(|| panic!("puzzle {id}"))
}

fn sv(s: &str) -> SetVal {
    parse_roster(s).unwrap_or_else(|e| panic!("{s}: {}", e.message))
}

fn roster_of(n: usize) -> String {
    let items: Vec<String> = (0..n).map(|i| i.to_string()).collect();
    format!("{{{}}}", items.join(","))
}

// ---------------------------------------------------------------------------
// engine::powertree
// ---------------------------------------------------------------------------

#[test]
fn tree_of_nested_set_by_hand() {
    // S = {1, {1}, {1, {1}}}: 3 distinct elements, 8 subsets written out by hand.
    let t = read("{ {1, {1}}, 1, {1}, 1 }").unwrap();
    assert_eq!(t.n(), 3);
    assert_eq!(t.count(), 8);
    assert_eq!(t.node_count(), 15);
    let want: BTreeSet<SetVal> = [
        "{}",
        "{1}",
        "{{1}}",
        "{{1, {1}}}",
        "{1, {1}}",
        "{1, {1, {1}}}",
        "{{1}, {1, {1}}}",
        "{1, {1}, {1, {1}}}",
    ]
    .iter()
    .map(|s| sv(s))
    .collect();
    let got: BTreeSet<SetVal> = t.leaves.iter().map(|l| l.subset.clone()).collect();
    assert_eq!(got, want);
    // the set {1, {1}} is a subset AND an element of S; both appear in their own roles
    assert!(t.set.contains(&sv("{1, {1}}")));
    assert!(got.contains(&sv("{1, {1}}")));
    // every in/out code is distinct and has length n; leaf k's subset has as many elements as 1s
    let codes: BTreeSet<String> = t.leaves.iter().map(|l| l.code()).collect();
    assert_eq!(codes.len(), 8);
    for l in &t.leaves {
        assert_eq!(l.code().len(), 3);
        assert_eq!(
            l.subset.card(),
            Some(l.code().chars().filter(|c| *c == '1').count())
        );
        assert_eq!(l.in_out().split(", ").count(), 3);
    }
}

#[test]
fn acceptance_empty_and_singleton_of_empty() {
    let t = read("{∅, {∅}}").unwrap();
    let got: BTreeSet<SetVal> = t.leaves.iter().map(|l| l.subset.clone()).collect();
    let want: BTreeSet<SetVal> = ["{}", "{∅}", "{{∅}}", "{∅, {∅}}"]
        .iter()
        .map(|s| sv(s))
        .collect();
    assert_eq!(got, want);
    // ∅ ≠ {∅}: the power set has 4 elements, not 3
    assert_eq!(t.power_set().card(), Some(4));
    assert!(t
        .leaves
        .iter()
        .any(|l| l.subset.to_tex() == r"\{\{\varnothing\}\}"));
}

#[test]
fn limits_five_drawn_six_refused() {
    assert_eq!(MAX_TREE_BASE, 5);
    assert_eq!(read(&roster_of(5)).unwrap().count(), 32);
    for n in 6..=40usize {
        match read(&roster_of(n)) {
            Err(InputError::Tree(TreeError::TooManyElements { n: m, max: 5 })) => {
                assert_eq!(m, n)
            }
            other => panic!("{n}: {other:?}"),
        }
    }
    // the refusal states 2^n exactly while it fits in u64
    for n in 6..=62usize {
        let msg = read(&roster_of(n)).unwrap_err().to_string();
        let want = format!("2^{n} = {} subsets", 1u64 << n);
        assert!(msg.contains(&want), "{msg}");
        assert!(
            msg.contains(&format!("remove {} element(s)", n - 5)),
            "{msg}"
        );
    }
    // not a set at all
    assert_eq!(build(&SetVal::Int(0)), Err(TreeError::NotASet));
}

/// REVIEW FINDING (blocker): for 63 or more elements the refusal prints 2^n with the value of
/// 2^62 (`1u64 << n.min(62)`), e.g. "2^64 = 4611686018427387904". A 64-element roster is only
/// 183 characters, well under the 300-character limit, so the lab shows this wrong number.
#[test]
#[ignore = "review finding: wrong value of 2^n for n >= 63 in TreeError::TooManyElements"]
fn refusal_states_two_to_the_n_exactly_for_large_n() {
    for n in [63usize, 64, 100] {
        let text = roster_of(n);
        assert!(text.chars().count() <= 300);
        let msg = read(&text).unwrap_err().to_string();
        assert!(
            !msg.contains("4611686018427387904") || n == 62,
            "n = {n}: {msg}"
        );
        if n < 128 {
            let want = (1u128 << n).to_string();
            assert!(msg.contains(&want), "n = {n}: {msg}");
        }
    }
}

#[test]
fn junk_and_extremes_never_panic() {
    let long = "{".to_string() + &"a,".repeat(5000) + "}";
    let deep = "{".repeat(1000) + &"}".repeat(1000);
    for junk in [
        "",
        "   ",
        "{",
        "}",
        "}{",
        "{}}",
        "{1}, {2}",
        "{a,,b}",
        "{ab}",
        "{😀}",
        "{-}",
        "{(1}",
        "{(1, 2, 3)}",
        "{99999999999999999999999}",
        "$\\foo$",
        "<b>x</b>",
        long.as_str(),
        deep.as_str(),
    ] {
        let r = read(junk);
        assert!(r.is_err(), "{junk:?} should not parse");
    }
    // whitespace, repeats and the two spellings of the empty set
    assert_eq!(read("  { ∅ , {} , { } }  ").unwrap().n(), 1);
    assert_eq!(read("{i64}").map(|t| t.n()).ok(), None);
}

// ---------------------------------------------------------------------------
// Practice G4: power set, list it or count it (three seeds solved by hand)
// ---------------------------------------------------------------------------

#[test]
fn g4_three_seeds_by_hand() {
    // seed 0: S = {1, 4}; P(S) = {∅, {1}, {4}, {1, 4}}
    let q = gen("power-set-list-or-count", 0);
    assert!(q.prompt.contains(r"S = \{1, 4\}"), "{}", q.prompt);
    assert!(q.grade_text("{{4}, ∅, {1, 4}, {1}}").correct);
    assert!(q.grade_text("{{}, {1}, {4}, {4, 1}, {1}}").correct);
    assert!(!q.grade_text("{∅, {1}, {4}}").correct);
    assert!(!q.grade_text("{1, 4}").correct, "S itself is not P(S)");
    assert!(
        !q.grade_text("{∅, 1, 4, {1, 4}}").correct,
        "elements are not subsets"
    );
    // seed 2: S = {1, 3, 4, a, b, ∅}: six elements, 2^6 = 64
    let q = gen("power-set-list-or-count", 2);
    assert!(
        q.prompt.contains(r"S = \{1, 3, 4, a, b, \varnothing\}"),
        "{}",
        q.prompt
    );
    assert!(matches!(q.kind, QuestionKind::Numeric { answer: 64 }));
    // seed 3: S = {3, {1, 2}}; P(S) = {∅, {3}, {{1, 2}}, {3, {1, 2}}}
    let q = gen("power-set-list-or-count", 3);
    assert!(q.prompt.contains(r"S = \{3, \{1, 2\}\}"), "{}", q.prompt);
    assert!(q.grade_text("{∅, {3}, {{1, 2}}, {3, {1, 2}}}").correct);
    assert!(
        !q.grade_text("{∅, {3}, {1, 2}, {3, {1, 2}}}").correct,
        "{{1, 2}} is not a subset of S"
    );
    assert!(!q.grade_text("{∅, {3}, {1}, {2}, {3, {1, 2}}}").correct);
}

#[test]
fn g4_every_answer_is_exactly_two_to_the_n() {
    for seed in (0..500u64).chain([u64::MAX, u64::MAX - 1]) {
        let q = gen("power-set-list-or-count", seed);
        match &q.kind {
            QuestionKind::Custom { sample_answer, .. } => {
                let ps = sv(sample_answer);
                let k = ps.card().unwrap();
                assert!(matches!(k, 2 | 4 | 8), "{seed}");
                // the union of all listed subsets is S, and each listed subset is distinct
                let mut s: BTreeSet<SetVal> = BTreeSet::new();
                for sub in ps.elements() {
                    for x in sub.elements() {
                        s.insert(x.clone());
                    }
                }
                assert_eq!(1usize << s.len(), k, "{seed}");
                assert!(q.grade_text(sample_answer).correct);
            }
            QuestionKind::Numeric { answer } => {
                assert!((16..=1024).contains(answer) && answer.count_ones() == 1);
                let n = answer.trailing_zeros();
                assert!(q.explanation.contains(&format!("|S| = {n}")), "{seed}");
            }
            other => panic!("{other:?}"),
        }
    }
}

/// REVIEW FINDING (major): the count variant sometimes adds a repeated item, but the prompt shows
/// S canonicalised (repeats already removed), while the explanation says "The roster lists k
/// items but repeats collapse". Seed 1: the prompt lists 9 elements, the explanation says 10.
#[test]
#[ignore = "review finding: G4 count prompt hides the repeat that its explanation mentions"]
fn g4_collapse_explanation_matches_the_prompt() {
    for seed in 0..300u64 {
        let q = gen("power-set-list-or-count", seed);
        if let QuestionKind::Numeric { answer } = q.kind {
            if q.explanation.contains("repeats collapse") {
                let n = answer.trailing_zeros() as usize;
                // the roster in the prompt must show more than n items
                let shown = q
                    .prompt
                    .split("S = ")
                    .nth(1)
                    .and_then(|r| r.split("$").next())
                    .unwrap_or("");
                let top_level_commas = {
                    let mut depth = 0i32;
                    let mut c = 0;
                    let mut prev = ' ';
                    for ch in shown.chars() {
                        if ch == '{' && prev == '\\' {
                            depth += 1;
                        }
                        if ch == '}' && prev == '\\' {
                            depth -= 1;
                        }
                        if ch == ',' && depth == 1 {
                            c += 1;
                        }
                        prev = ch;
                    }
                    c
                };
                assert!(
                    top_level_commas + 1 > n,
                    "seed {seed}: prompt shows {} items, explanation: {}",
                    top_level_commas + 1,
                    q.explanation
                );
            }
        }
    }
}

/// REVIEW FINDING (minor): the format example in the list prompt, {∅, {1}}, is the full answer
/// whenever S = {1} (seed 25).
#[test]
#[ignore = "review finding: G4 list prompt example is the answer for S = {1}"]
fn g4_prompt_example_is_never_the_answer() {
    for seed in 0..300u64 {
        let q = gen("power-set-list-or-count", seed);
        if let QuestionKind::Custom { .. } = q.kind {
            assert!(
                !q.grade_text("{∅, {1}}").correct,
                "seed {seed}: {}",
                q.prompt
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Practice G5: subset, or give a witness (three seeds solved by hand)
// ---------------------------------------------------------------------------

#[test]
fn g5_three_seeds_by_hand() {
    // seed 1: A = {1, 3, ∅, {1}}, B = {1, {1}}: 3 ∉ B and ∅ ∉ B (∅ ⊆ B, but ∅ is not listed)
    let q = gen("subset-or-witness", 1);
    assert!(
        q.prompt.contains(r"A = \{1, 3, \varnothing, \{1\}\}"),
        "{}",
        q.prompt
    );
    assert!(q.prompt.contains(r"B = \{1, \{1\}\}"), "{}", q.prompt);
    assert!(q.grade_text("3").correct);
    assert!(q.grade_text("∅").correct && q.grade_text("{}").correct);
    assert!(!q.grade_text("1").correct && !q.grade_text("{1}").correct);
    assert!(!q.grade_text("yes").correct && !q.grade_text("no").correct);
    // seed 3: A = {2, 3, ∅, {1}}, B = {3, {1}, {2}}: 2 ∉ B ({2} ≠ 2), ∅ ∉ B
    let q = gen("subset-or-witness", 3);
    assert!(
        q.prompt.contains(r"B = \{3, \{1\}, \{2\}\}"),
        "{}",
        q.prompt
    );
    assert!(q.grade_text("2").correct && q.grade_text("∅").correct);
    assert!(!q.grade_text("{2}").correct, "{{2}} is in B but not in A");
    assert!(!q.grade_text("3").correct && !q.grade_text("{1}").correct);
    // seed 5: A = ∅ ⊆ B vacuously
    let q = gen("subset-or-witness", 5);
    assert!(q.prompt.contains(r"A = \varnothing"), "{}", q.prompt);
    assert!(q.grade_text("yes").correct && q.grade_text("YES").correct);
    assert!(!q.grade_text("∅").correct && !q.grade_text("no").correct);
}

#[test]
fn g5_grader_agrees_with_membership_on_many_seeds() {
    // Every candidate element is accepted exactly when the generated answer logic says so:
    // "yes" iff the sample is "yes"; a witness only if it is accepted consistently in both spellings.
    let candidates = [
        "1", "2", "3", "a", "b", "{a}", "∅", "{1}", "{2}", "{b}", "{∅}", "(1, a)",
    ];
    for seed in (0..400u64).chain([u64::MAX]) {
        let q = gen("subset-or-witness", seed);
        let QuestionKind::Custom { sample_answer, .. } = &q.kind else {
            panic!("kind")
        };
        let holds = sample_answer == "yes";
        assert_eq!(q.grade_text("yes").correct, holds, "{seed}");
        let accepted: Vec<&str> = candidates
            .iter()
            .copied()
            .filter(|c| q.grade_text(c).correct)
            .collect();
        if holds {
            assert!(accepted.is_empty(), "{seed}: {accepted:?}");
        } else {
            assert!(!accepted.is_empty() || !candidates.contains(&sample_answer.as_str()));
            assert!(q.grade_text(sample_answer).correct);
            // the explanation names the sample witness
            assert!(q.explanation.contains("not an element of $B$"), "{seed}");
        }
        for junk in ["", "  ", "{", "1, 2", "$\\foo$", "yes no", &"9".repeat(400)] {
            let g = q.grade_text(junk);
            assert!(!g.correct, "{seed} {junk:?}");
            assert!(!g.feedback.contains("$\\foo$"));
        }
    }
}

/// REVIEW FINDING (minor): "type one element" accepts "a, a" (two items that collapse to one).
#[test]
#[ignore = "review finding: G5 accepts a repeated list as one element"]
fn g5_rejects_two_items_even_if_equal() {
    let q = gen("subset-or-witness", 1);
    assert!(!q.grade_text("3, 3").correct);
}

// ---------------------------------------------------------------------------
// Puzzle 4: Proposition 2.1.0.4 (p. 49)
// ---------------------------------------------------------------------------

#[test]
fn puzzle_four_valid_and_distractors_rejected() {
    let p = puzzle("fourth-power-inside-square");
    assert_eq!(p.steps.len(), 6);
    let cite = format!("{:?}", p.cite);
    assert!(
        cite.contains("Proposition 2.1.0.4") && cite.contains("49"),
        "{cite}"
    );
    let order = ["take", "square", "nonneg", "root", "bound", "conclude"];
    assert!(p.check(&order).solved);
    assert!(
        p.check(&["take", "nonneg", "square", "root", "bound", "conclude"])
            .solved
    );
    // each distractor, inserted anywhere, breaks the solution
    for d in &p.distractors {
        for pos in 0..=order.len() {
            let mut v: Vec<&str> = order.to_vec();
            v.insert(pos, d.id);
            assert!(!p.check(&v).solved, "{} at {pos}", d.id);
        }
    }
    // dropping any step, or the root before its premises, fails
    for skip in 0..order.len() {
        let v: Vec<&str> = order
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != skip)
            .map(|(_, s)| *s)
            .collect();
        assert!(!p.check(&v).solved, "missing {}", order[skip]);
    }
    assert!(!p.check(&[] as &[&str]).solved);
    // the facts the steps use, checked over the actual sets
    let a: Vec<u64> = (0..100u64).filter(|n| n.pow(4) < 1000).collect();
    let x: Vec<u64> = (0..100u64).filter(|n| n * n < 1000).collect();
    assert_eq!(a, (0..=5).collect::<Vec<_>>());
    assert_eq!(x, (0..=31).collect::<Vec<_>>());
    assert!(a.iter().all(|n| x.contains(n)));
    assert!(31u64.pow(4) > 1000, "other-way distractor's counterexample");
    assert!(31.62f64 * 31.62 < 1000.0 && 31.63f64 * 31.63 > 1000.0 && 31.63 < 100.0);
}
