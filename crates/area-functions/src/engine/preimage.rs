//! Images and pre-images of subsets (`fn-preimage`).
//!
//! Subsets are `u16` bitmasks; bits at or above the set size are ignored.
//! Notes §5.2, pre-image (p. 113), Prop 5.2.0.13.

use super::finite_map::FnTable;

fn mask(n: usize) -> u16 {
    if n >= 16 {
        u16::MAX
    } else {
        (1u16 << n) - 1
    }
}

/// `f(S) = {f(a) : a ∈ S}` for `S ⊆ A`.
pub fn image_of(f: &FnTable, s: u16) -> u16 {
    let mut out = 0u16;
    for (a, &b) in f.values().iter().enumerate() {
        if a < 16 && b < 16 && (s >> a) & 1 == 1 {
            out |= 1 << b;
        }
    }
    out
}

/// `f⁻¹(T) = {a ∈ A : f(a) ∈ T}` for `T ⊆ B`.
pub fn preimage(f: &FnTable, t: u16) -> u16 {
    let mut out = 0u16;
    for (a, &b) in f.values().iter().enumerate() {
        if a < 16 && b < 16 && (t >> b) & 1 == 1 {
            out |= 1 << a;
        }
    }
    out
}

/// `f⁻¹(G ∪ H) = f⁻¹(G) ∪ f⁻¹(H)` (Prop 5.2.0.13) for these `G`, `H ⊆ B`.
pub fn union_law_holds(f: &FnTable, g: u16, h: u16) -> bool {
    let (g, h) = (g & mask(f.cod()), h & mask(f.cod()));
    preimage(f, g | h) == preimage(f, g) | preimage(f, h)
}

/// `f⁻¹(G ∩ H) = f⁻¹(G) ∩ f⁻¹(H)` for these `G`, `H ⊆ B`.
pub fn intersection_law_holds(f: &FnTable, g: u16, h: u16) -> bool {
    let (g, h) = (g & mask(f.cod()), h & mask(f.cod()));
    preimage(f, g & h) == preimage(f, g) & preimage(f, h)
}

/// `(U1, U2, b)` with `b ∈ f(U1) ∩ f(U2)` but `b ∉ f(U1 ∩ U2)`; exists iff `f` is
/// not injective. Returns the singletons of the first collision.
pub fn strict_image_intersection(f: &FnTable) -> Option<(u16, u16, usize)> {
    let (a1, a2, b) = super::finite_map::collision(f)?;
    if a1 >= 16 || a2 >= 16 {
        return None;
    }
    Some((1 << a1, 1 << a2, b))
}

#[cfg(test)]
mod tests {
    use super::super::compose::all_fns;
    use super::*;

    #[test]
    fn basic_preimages() {
        for na in 0..=4 {
            for nb in 0..=4 {
                for f in all_fns(na, nb) {
                    assert_eq!(preimage(&f, 0), 0);
                    assert_eq!(preimage(&f, mask(nb)), mask(na));
                    let im = image_of(&f, mask(na));
                    assert_eq!(preimage(&f, mask(nb) & !im), 0);
                    assert_eq!(image_of(&f, 0), 0);
                    // extra bits ignored
                    assert_eq!(preimage(&f, 0xFFFF), mask(na));
                    assert_eq!(image_of(&f, 0xFFFF), im);
                }
            }
        }
    }

    #[test]
    fn laws_exhaustive_up_to_4() {
        for na in 0..=4 {
            for nb in 0..=4 {
                for f in all_fns(na, nb) {
                    for g in 0..(1u16 << nb) {
                        for h in 0..(1u16 << nb) {
                            assert!(union_law_holds(&f, g, h));
                            assert!(intersection_law_holds(&f, g, h));
                        }
                    }
                    // images only satisfy f(U1 ∩ U2) ⊆ f(U1) ∩ f(U2)
                    for u in 0..(1u16 << na) {
                        for v in 0..(1u16 << na) {
                            let l = image_of(&f, u & v);
                            assert_eq!(l & image_of(&f, u) & image_of(&f, v), l);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn strict_witness_iff_not_injective() {
        for na in 0..=4 {
            for nb in 0..=4 {
                for f in all_fns(na, nb) {
                    let injective = super::super::finite_map::collision(&f).is_none();
                    let mut exists = false;
                    for u in 0..(1u16 << na) {
                        for v in 0..(1u16 << na) {
                            let strict =
                                image_of(&f, u) & image_of(&f, v) & !image_of(&f, u & v);
                            if strict != 0 {
                                exists = true;
                            }
                        }
                    }
                    assert_eq!(exists, !injective);
                    match strict_image_intersection(&f) {
                        None => assert!(injective),
                        Some((u1, u2, b)) => {
                            assert!(!injective);
                            assert!((image_of(&f, u1) >> b) & 1 == 1);
                            assert!((image_of(&f, u2) >> b) & 1 == 1);
                            assert!((image_of(&f, u1 & u2) >> b) & 1 == 0);
                        }
                    }
                }
            }
        }
    }
}
