//! Brute-force cross-checks of the §2.1/§2.2 engine (sets, builder, roster) against naive code.

use area_logic_sets::engine::builder::{list, subset_witness, Atom, CmpOp, Pred, Window};
use area_logic_sets::engine::eval::eval;
use area_logic_sets::engine::expr::{BinOp, Expr, Mode, Rel};
use area_logic_sets::engine::parser::{parse, parse_set_relation};
use area_logic_sets::engine::print::to_text;
use area_logic_sets::engine::roster::{parse_roster, power_set, product, SetVal};
use area_logic_sets::engine::sets::{
    check_relation, eval_set, membership_table, venn_regions, SetEnv, Verdict,
};
use std::collections::BTreeSet;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn random_set_expr(r: &mut Lcg, depth: usize) -> Expr {
    if depth == 0 || r.below(5) == 0 {
        return match r.below(10) {
            0 => Expr::Const(r.below(2) == 0),
            _ => Expr::Var(['A', 'B', 'C'][r.below(3)]),
        };
    }
    match r.below(6) {
        0 => Expr::not(random_set_expr(r, depth - 1)),
        k => {
            let op = [
                BinOp::And,
                BinOp::Or,
                BinOp::Diff,
                BinOp::SymDiff,
                BinOp::And,
            ][k - 1];
            Expr::bin(
                op,
                random_set_expr(r, depth - 1),
                random_set_expr(r, depth - 1),
            )
        }
    }
}

fn subsets3() -> Vec<BTreeSet<i64>> {
    (0..8u8)
        .map(|m| (1..=3i64).filter(|i| m >> (i - 1) & 1 == 1).collect())
        .collect()
}

#[test]
fn eval_set_matches_pointwise_logic() {
    let mut r = Lcg(7);
    let subs = subsets3();
    for _ in 0..400 {
        let e = random_set_expr(&mut r, 4);
        let (a, b, c) = (
            subs[r.below(8)].clone(),
            subs[r.below(8)].clone(),
            subs[r.below(8)].clone(),
        );
        let env = SetEnv {
            universe: (1..=3).collect(),
            sets: [('A', a.clone()), ('B', b.clone()), ('C', c.clone())]
                .into_iter()
                .collect(),
        };
        let got = eval_set(&e, &env).unwrap();
        let want: BTreeSet<i64> = (1..=3)
            .filter(|x| {
                let asg = [
                    ('A', a.contains(x)),
                    ('B', b.contains(x)),
                    ('C', c.contains(x)),
                ];
                eval(&e, &asg)
            })
            .collect();
        assert_eq!(got, want, "{}", to_text(&e, Mode::Set));
    }
}

#[test]
fn check_relation_matches_exhaustive_search() {
    let mut r = Lcg(99);
    let subs = subsets3();
    let (mut holds, mut fails) = (0, 0);
    for _ in 0..500 {
        let l = random_set_expr(&mut r, 3);
        let rr = random_set_expr(&mut r, 3);
        let rel = if r.below(2) == 0 {
            Rel::Subset
        } else {
            Rel::Equal
        };
        let mut all = true;
        'o: for a in &subs {
            for b in &subs {
                for c in &subs {
                    let env = SetEnv {
                        universe: (1..=3).collect(),
                        sets: [('A', a.clone()), ('B', b.clone()), ('C', c.clone())]
                            .into_iter()
                            .collect(),
                    };
                    let x = eval_set(&l, &env).unwrap();
                    let y = eval_set(&rr, &env).unwrap();
                    let ok = match rel {
                        Rel::Subset => x.is_subset(&y),
                        Rel::Equal => x == y,
                    };
                    if !ok {
                        all = false;
                        break 'o;
                    }
                }
            }
        }
        match check_relation(&l, rel, &rr) {
            Verdict::Holds { .. } => {
                assert!(
                    all,
                    "{} {rel:?} {}",
                    to_text(&l, Mode::Set),
                    to_text(&rr, Mode::Set)
                );
                holds += 1;
            }
            Verdict::Fails { witness_env, .. } => {
                assert!(!all);
                let x = eval_set(&l, &witness_env).unwrap();
                let y = eval_set(&rr, &witness_env).unwrap();
                match rel {
                    Rel::Subset => assert!(!x.is_subset(&y)),
                    Rel::Equal => assert_ne!(x, y),
                }
                fails += 1;
            }
            v => panic!("{v:?}"),
        }
    }
    assert!(holds > 20 && fails > 20, "{holds} {fails}");
}

#[test]
fn venn_regions_agree_with_membership_table() {
    let mut r = Lcg(5);
    for _ in 0..200 {
        let e = random_set_expr(&mut r, 3);
        let v = venn_regions(&e, 3);
        assert_eq!(v.len(), 8);
        // membership table over A, B, C only when all three occur; compare via eval instead
        for (m, got) in v.iter().enumerate() {
            let asg = [('A', m & 1 == 1), ('B', m & 2 != 0), ('C', m & 4 != 0)];
            assert_eq!(*got, eval(&e, &asg));
        }
        let t = membership_table(std::slice::from_ref(&e)).unwrap();
        let c = t.targets[0];
        for row in &t.rows {
            let asg: Vec<(char, bool)> = row.inputs.clone();
            assert_eq!(row.values[c], eval(&e, &asg));
        }
    }
}

fn holds(s: &str) -> bool {
    let (l, r, rr) = parse_set_relation(s).unwrap();
    matches!(check_relation(&l, r, &rr), Verdict::Holds { .. })
}

#[test]
fn notes_identities_and_non_identities() {
    for s in [
        "A & (B | C) = (A & B) | (A & C)",
        "A | (B & C) = (A | B) & (A | C)",
        "(A | B)^U = A^U & B^U",
        "(A & B)^U = A^U | B^U",
        "A - (B & C) = (A - B) | (A - C)",
        "A - (B | C) = (A - B) & (A - C)",
        "C - (A & B) = (C - A) | (C - B)",
        "A - B <= A",
        "A & B <= A | B",
        "A Δ B = B Δ A",
        "(A Δ B) Δ C = A Δ (B Δ C)",
        "A & (B Δ C) = (A & B) Δ (A & C)",
        "A = A | (A & B)",
        "A = A & (A | B)",
    ] {
        assert!(holds(s), "{s}");
    }
    for s in [
        "A | C = B | C",
        "A & C = B & C",
        "A - (B | C) = (A - B) | (A - C)",
        "A - B = B - A",
        "A | (B - C) = (A | B) - C",
        "A <= A & B",
        "A | B <= A",
        "A Δ B = A | B",
    ] {
        assert!(!holds(s), "{s}");
    }
}

#[test]
fn degenerate_inputs() {
    // one set
    assert!(holds("A = A"));
    assert!(!holds("A = A^U"));
    // no sets
    assert!(holds("U = U"));
    // venn out-of-range n never panics
    let e = parse("A", Mode::Set).unwrap();
    for n in [0usize, 4, 100, usize::MAX] {
        assert!(venn_regions(&e, n).is_empty());
    }
    // empty universe: complement of the empty set is empty
    let env = SetEnv::new([]).with('A', []);
    assert!(eval_set(&parse("A^U", Mode::Set).unwrap(), &env)
        .unwrap()
        .is_empty());
}

#[test]
fn random_parse_never_panics_in_sets() {
    let alphabet: Vec<char> = "ABCU∅∩∪−Δ&|-()[]^' <=⊆é".chars().collect();
    let mut r = Lcg(1234);
    for _ in 0..5000 {
        let len = r.below(30);
        let s: String = (0..len)
            .map(|_| alphabet[r.below(alphabet.len())])
            .collect();
        if let Ok((l, rel, rr)) = parse_set_relation(&s) {
            let _ = check_relation(&l, rel, &rr);
        }
        if let Ok(e) = parse(&s, Mode::Set) {
            let _ = venn_regions(&e, 3);
            let _ = membership_table(&[e]);
        }
    }
}

#[test]
fn builder_matches_naive_filtering() {
    let mut r = Lcg(42);
    for _ in 0..300 {
        let k = r.below(12) as i64 - 6;
        let k = if k >= 0 { k + 1 } else { k };
        let c = r.below(21) as i64 - 10;
        let atoms = [
            ('A', Atom::Divides(k)),
            ('B', Atom::SqCmp(CmpOp::Le, c)),
            ('C', Atom::Cmp(CmpOp::Gt, c)),
        ];
        let e = random_logic(&mut r, 3);
        let p = Pred::new(atoms, e.clone());
        let got = list(&Window::Z { lo: -30, hi: 30 }, &p).unwrap();
        let want: Vec<i64> = (-30i64..=30)
            .filter(|x| {
                let a = x % k == 0;
                let b = x * x <= c;
                let cc = *x > c;
                eval(&e, &[('A', a), ('B', b), ('C', cc)])
            })
            .collect();
        assert_eq!(got, want);
        // subset witness consistency
        let q = Pred::atom(Atom::Cmp(CmpOp::Ge, c));
        let w = subset_witness(&Window::Z { lo: -30, hi: 30 }, &p, &q).unwrap();
        let naive = want.iter().copied().find(|x| *x < c);
        assert_eq!(w, naive);
    }
}

fn random_logic(r: &mut Lcg, depth: usize) -> Expr {
    if depth == 0 || r.below(4) == 0 {
        return Expr::Var(['A', 'B', 'C'][r.below(3)]);
    }
    match r.below(4) {
        0 => Expr::not(random_logic(r, depth - 1)),
        1 => Expr::and(random_logic(r, depth - 1), random_logic(r, depth - 1)),
        2 => Expr::or(random_logic(r, depth - 1), random_logic(r, depth - 1)),
        _ => Expr::implies(random_logic(r, depth - 1), random_logic(r, depth - 1)),
    }
}

#[test]
fn roster_power_set_and_product_laws() {
    let mut r = Lcg(8);
    for _ in 0..200 {
        let n = r.below(7);
        let elems: Vec<SetVal> = (0..n).map(|_| SetVal::Int(r.below(8) as i64)).collect();
        let s = SetVal::set(elems);
        let size = s.card().unwrap();
        let p = power_set(&s).unwrap();
        assert_eq!(p.card(), Some(1 << size));
        // subsets of S are exactly the members of P(S): check against brute force over masks
        let items: Vec<&SetVal> = s.elements();
        for m in 0..(1usize << size) {
            let sub = SetVal::set(
                (0..size)
                    .filter(|i| m >> i & 1 == 1)
                    .map(|i| items[i].clone()),
            );
            assert!(p.contains(&sub));
        }
        let t = SetVal::set((0..r.below(5)).map(|i| SetVal::Int(i as i64)));
        let pr = product(&s, &t).unwrap();
        assert_eq!(pr.card(), Some(size * t.card().unwrap()));
        let again = parse_roster(&s.to_text()).unwrap();
        assert_eq!(again, s);
    }
}
