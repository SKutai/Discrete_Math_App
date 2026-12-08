//! Composition of finite functions (`fn-compose`).
//!
//! Pure, bounded and panic-free on every input. Elements are indices `0..n`.
//! Notes §5.2, Def 5.2.0.1 (composition), Def 5.2.0.3 (identity),
//! Props 5.2.0.4, 5.2.0.5, 5.2.0.6, 5.2.0.9 (pp. 111-112).

use super::finite_map::{classify, Classification, FnTable, MAX_SET};

/// Composition is undefined: the codomain of `f` is not the domain of `g`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComposeError {
    Mismatch { f_cod: usize, g_dom: usize },
}

/// `g ∘ f`, defined when `cod f = dom g`. Notes §5.2, Def 5.2.0.1.
pub fn compose(f: &FnTable, g: &FnTable) -> Result<FnTable, ComposeError> {
    if f.cod() != g.dom() {
        return Err(ComposeError::Mismatch {
            f_cod: f.cod(),
            g_dom: g.dom(),
        });
    }
    let vals: Vec<usize> = f
        .values()
        .iter()
        .filter_map(|&b| g.values().get(b).copied())
        .collect();
    FnTable::new(g.cod(), vals).ok_or(ComposeError::Mismatch {
        f_cod: f.cod(),
        g_dom: g.dom(),
    })
}

/// `(f(a), g(f(a)))`, or `None` if the composite is undefined or `a` is out of range.
pub fn chase(f: &FnTable, g: &FnTable, a: usize) -> Option<(usize, usize)> {
    if f.cod() != g.dom() {
        return None;
    }
    let b = *f.values().get(a)?;
    let c = *g.values().get(b)?;
    Some((b, c))
}

/// The identity on `{0..n}` (`n` is capped at `MAX_SET`). Notes §5.2, Def 5.2.0.3.
pub fn identity(n: usize) -> FnTable {
    let m = n.min(MAX_SET);
    match FnTable::new(m, (0..m).collect()) {
        Some(t) => t,
        // Unreachable: `new` succeeds for every `m <= MAX_SET`.
        None => identity(0),
    }
}

/// The inverse `B → A` of a bijection; `None` if `f` is not bijective.
/// Notes §5.2, Prop 5.2.0.4.
pub fn inverse_bijection(f: &FnTable) -> Option<FnTable> {
    if f.dom() != f.cod() || !classify(f).bijective {
        return None;
    }
    let mut inv = vec![0usize; f.cod()];
    for (a, &b) in f.values().iter().enumerate() {
        *inv.get_mut(b)? = a;
    }
    FnTable::new(f.dom(), inv)
}

/// Classifications of `f`, `g` and `g ∘ f`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub f: Classification,
    pub g: Classification,
    pub gf: Classification,
}

/// Classify `f`, `g` and `g ∘ f`.
pub fn facts(f: &FnTable, g: &FnTable) -> Result<Facts, ComposeError> {
    let gf = compose(f, g)?;
    Ok(Facts {
        f: classify(f),
        g: classify(g),
        gf: classify(&gf),
    })
}

/// A tri-state requirement on a property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    Yes,
    No,
    Any,
}

impl Want {
    fn ok(self, v: bool) -> bool {
        match self {
            Want::Yes => v,
            Want::No => !v,
            Want::Any => true,
        }
    }
}

/// Which of injective / surjective we require of `f`, `g`, `g ∘ f`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern {
    pub f_inj: Want,
    pub f_surj: Want,
    pub g_inj: Want,
    pub g_surj: Want,
    pub gf_inj: Want,
    pub gf_surj: Want,
}

/// Largest set size searched by `find_example` / `find_smallest`.
const SEARCH_MAX: usize = 3;

/// All functions `{0..na} → {0..nb}` (empty if `na > 0` and `nb == 0`).
pub(crate) fn all_fns(na: usize, nb: usize) -> Vec<FnTable> {
    if na > super::finite_map::MAX_SET || nb > super::finite_map::MAX_SET {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut vals = vec![0usize; na];
    loop {
        if na == 0 || nb > 0 {
            if let Some(t) = FnTable::new(nb, vals.clone()) {
                out.push(t);
            }
        }
        if nb == 0 || na == 0 {
            break;
        }
        // odometer increment
        let mut i = 0;
        loop {
            match vals.get_mut(i) {
                None => return out,
                Some(v) => {
                    *v += 1;
                    if *v < nb {
                        break;
                    }
                    *v = 0;
                    i += 1;
                }
            }
        }
    }
    out
}

fn satisfies(f: &FnTable, g: &FnTable, p: &Pattern) -> bool {
    let gf = match compose(f, g) {
        Ok(t) => t,
        Err(_) => return false,
    };
    let cf = classify(f);
    let cg = classify(g);
    let cgf = classify(&gf);
    p.f_inj.ok(cf.collision.is_none())
        && p.f_surj.ok(cf.missed.is_empty())
        && p.g_inj.ok(cg.collision.is_none())
        && p.g_surj.ok(cg.missed.is_empty())
        && p.gf_inj.ok(cgf.collision.is_none())
        && p.gf_surj.ok(cgf.missed.is_empty())
}

/// First pair `(f, g)` with `f: A→B`, `g: B→C` of the given sizes matching `p`;
/// `None` if none exists or any size exceeds 3 (at most 729 pairs).
pub fn find_example(na: usize, nb: usize, nc: usize, p: &Pattern) -> Option<(FnTable, FnTable)> {
    if na > SEARCH_MAX || nb > SEARCH_MAX || nc > SEARCH_MAX {
        return None;
    }
    let gs = all_fns(nb, nc);
    for f in all_fns(na, nb) {
        for g in &gs {
            if satisfies(&f, g, p) {
                return Some((f, g.clone()));
            }
        }
    }
    None
}

/// Smallest example over sizes `0..=3`, ordered by `(na+nb+nc, na, nb, nc)`.
pub fn find_smallest(p: &Pattern) -> Option<(FnTable, FnTable)> {
    let mut sizes = Vec::new();
    for na in 0..=SEARCH_MAX {
        for nb in 0..=SEARCH_MAX {
            for nc in 0..=SEARCH_MAX {
                sizes.push((na + nb + nc, na, nb, nc));
            }
        }
    }
    sizes.sort();
    for (_, na, nb, nc) in sizes {
        if let Some(r) = find_example(na, nb, nc, p) {
            return Some(r);
        }
    }
    None
}

/// Citation text if a theorem rules out every example of `p`, else `None`.
pub fn forbidden_by(p: &Pattern) -> Option<&'static str> {
    use Want::*;
    if p.gf_inj == Yes && p.f_inj == No {
        Some("Notes §5.2, the proof of Proposition 5.2.0.6 (pp. 111-112), which shows that f is 1-1 using only that g∘f is 1-1")
    } else if p.gf_surj == Yes && p.g_surj == No {
        Some("Notes §5.2, the second claim of Proposition 5.2.0.6, which the notes leave as Exercise 5.2.1.3 (p. 114) and restate as Exercise 5.2.1.6 (p. 114); the argument for g onto needs only that g∘f is onto, since every c is g(f(a)) for some a")
    } else if p.f_surj == Yes && p.g_surj == Yes && p.gf_surj == No {
        Some("Notes §5.2, Proposition 5.2.0.5 (p. 111)")
    } else if p.f_inj == Yes && p.g_inj == Yes && p.gf_inj == No {
        Some("Notes §5.2, Exercise 5.2.1.9 (p. 115)")
    } else if p.g_inj == Yes && p.gf_surj == Yes && p.f_surj == No {
        // g injective and g∘f onto: every b has g(b) = g(f(a)) for some a, so b = f(a).
        Some("an argument of our own, not in the notes (our addition): if g is 1-1 and g∘f is onto, then each b in B has g(b) = g(f(a)) for some a, so b = f(a)")
    } else if p.f_surj == Yes && p.gf_inj == Yes && p.g_inj == No {
        // f onto and g∘f 1-1: g(f(a)) = g(f(a')) forces a = a', so g separates the points of B.
        Some("an argument of our own, not in the notes (our addition): if f is onto and g∘f is 1-1, then g(b) = g(b') with b = f(a) and b' = f(a') gives g(f(a)) = g(f(a')), so a = a' and b = b'")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(cod: usize, v: &[usize]) -> FnTable {
        FnTable::new(cod, v.to_vec()).expect("valid")
    }
    fn inj(f: &FnTable) -> bool {
        classify(f).collision.is_none()
    }
    fn surj(f: &FnTable) -> bool {
        classify(f).missed.is_empty()
    }
    /// All pairs (f: na->nb, g: nb->nc).
    fn pairs(na: usize, nb: usize, nc: usize) -> Vec<(FnTable, FnTable)> {
        let gs = all_fns(nb, nc);
        let mut out = Vec::new();
        for f in all_fns(na, nb) {
            for g in &gs {
                out.push((f.clone(), g.clone()));
            }
        }
        out
    }

    #[test]
    fn enumeration_counts() {
        assert_eq!(all_fns(3, 3).len(), 27);
        assert_eq!(all_fns(0, 0).len(), 1);
        assert_eq!(all_fns(0, 2).len(), 1);
        assert_eq!(all_fns(2, 0).len(), 0);
    }

    #[test]
    fn mismatch_refused() {
        let f = t(3, &[0, 1]);
        let g = t(2, &[0, 1]);
        assert_eq!(
            compose(&f, &g),
            Err(ComposeError::Mismatch { f_cod: 3, g_dom: 2 })
        );
        assert_eq!(chase(&f, &g, 0), None);
        assert!(facts(&f, &g).is_err());
    }

    #[test]
    fn empty_a_and_size_one() {
        let f = t(2, &[]);
        let g = t(1, &[0, 0]);
        let gf = compose(&f, &g).expect("ok");
        assert_eq!(gf.dom(), 0);
        assert_eq!(gf.cod(), 1);
        assert_eq!(chase(&f, &g, 0), None);
        let a = t(1, &[0]);
        assert_eq!(compose(&a, &a), Ok(a.clone()));
        assert_eq!(chase(&a, &a, 0), Some((0, 0)));
        assert_eq!(chase(&a, &a, 1), None);
        assert_eq!(identity(0).dom(), 0);
        assert_eq!(identity(3).values(), &[0, 1, 2]);
        assert_eq!(identity(100).dom(), 8);
    }

    #[test]
    fn props_exhaustive_up_to_3() {
        for na in 0..=3 {
            for nb in 0..=3 {
                for nc in 0..=3 {
                    for (f, g) in pairs(na, nb, nc) {
                        let gf = compose(&f, &g).expect("composable");
                        if surj(&f) && surj(&g) {
                            assert!(surj(&gf)); // Proposition 5.2.0.5
                        }
                        if inj(&f) && inj(&g) {
                            assert!(inj(&gf)); // Exercise 5.2.1.9
                        }
                        if classify(&gf).bijective {
                            assert!(inj(&f) && surj(&g)); // Proposition 5.2.0.6
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn prop_5_2_0_4_injective_up_to_4() {
        for na in 0..=4 {
            for nb in 0..=4 {
                for f in all_fns(na, nb).into_iter().filter(inj) {
                    // f^{-1} ∘ f = id_A, with f^{-1} the inverse on the image
                    let mut back = vec![0usize; nb];
                    for (a, &b) in f.values().iter().enumerate() {
                        back[b] = a;
                    }
                    for a in 0..na {
                        assert_eq!(back[f.values()[a]], a);
                    }
                    // f ∘ f^{-1} = id on Im f
                    for b in crate::engine::finite_map::image(&f) {
                        assert_eq!(f.values()[back[b]], b);
                    }
                }
            }
        }
    }

    #[test]
    fn prop_5_2_0_9_bijections_on_4() {
        let bij: Vec<FnTable> = all_fns(4, 4)
            .into_iter()
            .filter(|f| classify(f).bijective)
            .collect();
        assert_eq!(bij.len(), 24);
        let mut differs = false;
        for f in &bij {
            for g in &bij {
                let gf = compose(f, g).expect("ok");
                let lhs = inverse_bijection(&gf).expect("bijective");
                let rhs = compose(
                    &inverse_bijection(g).expect("b"),
                    &inverse_bijection(f).expect("b"),
                )
                .expect("ok");
                assert_eq!(lhs, rhs);
                let wrong = compose(
                    &inverse_bijection(f).expect("b"),
                    &inverse_bijection(g).expect("b"),
                )
                .expect("ok");
                if wrong != lhs {
                    differs = true;
                }
            }
        }
        assert!(differs);
        assert_eq!(inverse_bijection(&t(2, &[0, 0])), None);
        assert_eq!(inverse_bijection(&t(3, &[0, 1])), None);
    }

    fn pat(v: [Want; 6]) -> Pattern {
        Pattern {
            f_inj: v[0],
            f_surj: v[1],
            g_inj: v[2],
            g_surj: v[3],
            gf_inj: v[4],
            gf_surj: v[5],
        }
    }

    #[test]
    fn smallest_bijective_composite_f_not_onto() {
        let p = pat([
            Want::Any,
            Want::No,
            Want::Any,
            Want::Any,
            Want::Yes,
            Want::Yes,
        ]);
        let (f, g) = find_smallest(&p).expect("exists");
        assert_eq!((f.dom(), f.cod(), g.cod()), (1, 2, 1));
        assert!(satisfies(&f, &g, &p));
        assert_eq!(find_example(4, 1, 1, &p), None);
    }

    #[test]
    fn all_729_patterns() {
        let ws = [Want::Yes, Want::No, Want::Any];
        let mut some_found = 0;
        for code in 0..729usize {
            let mut c = code;
            let mut v = [Want::Any; 6];
            for slot in v.iter_mut() {
                *slot = ws[c % 3];
                c /= 3;
            }
            let p = pat(v);
            let r = find_smallest(&p);
            if forbidden_by(&p).is_some() {
                assert!(r.is_none(), "pattern {:?}", p);
            }
            if let Some((f, g)) = r {
                some_found += 1;
                assert!(satisfies(&f, &g, &p));
            }
        }
        assert!(some_found > 0);
    }

    /// Every pattern is either ruled out by a cited theorem or has an example of size <= 3
    /// (so the lab never claims "none found" for something that is merely hard to find).
    #[test]
    fn every_pattern_is_forbidden_or_realised() {
        let ws = [Want::Yes, Want::No, Want::Any];
        for code in 0..729usize {
            let mut c = code;
            let mut v = [Want::Any; 6];
            for slot in v.iter_mut() {
                *slot = ws[c % 3];
                c /= 3;
            }
            let p = pat(v);
            assert!(
                forbidden_by(&p).is_some() || find_smallest(&p).is_some(),
                "pattern {p:?} neither forbidden nor found"
            );
        }
    }
}
