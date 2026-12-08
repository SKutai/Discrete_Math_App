//! Cantor's theorem by brute force (`fn-cantor`).
//!
//! Notes §5.3, Thm 5.3.0.11 (p. 121): for `f: A -> P(A)`, the set `B = {x in A : x not in f(x)}`
//! is not in the image of `f`. Here `A = {0..n}` with `n <= 4` and a subset of `A` is a bitmask
//! (bit `x` set means `x` is in the subset); bits `>= n` are ignored. The theorem holds for every
//! set; the size limit is only for the brute-force check (our choice).

/// Largest `|A|` handled.
pub const MAX_A: usize = 4;

fn full(n: usize) -> u8 {
    (1u8 << n) - 1
}

/// `B_f` as a mask; `f[a]` is the mask of `f(a)`. `None` if `|A| = f.len() > 4`.
pub fn diagonal_set(f: &[u8]) -> Option<u8> {
    if f.len() > MAX_A {
        return None;
    }
    let mut b = 0u8;
    for (a, &fa) in f.iter().enumerate() {
        if fa >> a & 1 == 0 {
            b |= 1 << a;
        }
    }
    Some(b)
}

/// For each `a`: `(a, a in f(a), a in B)`; `a in B` is exactly the negation of `a in f(a)`.
/// Empty if `|A| > 4`.
pub fn explain(f: &[u8]) -> Vec<(usize, bool, bool)> {
    if f.len() > MAX_A {
        return Vec::new();
    }
    f.iter()
        .enumerate()
        .map(|(a, &fa)| {
            let inside = fa >> a & 1 == 1;
            (a, inside, !inside)
        })
        .collect()
}

/// Check every map `A -> P(A)` for `|A| = n <= 4`: `B_f` must differ from every `f(a)`.
/// Returns the number of maps checked (`(2^n)^n`), or `None` if `n > 4` or a counterexample
/// existed (a test asserts this never happens).
pub fn exhaustive(n: usize) -> Option<u64> {
    if n > MAX_A {
        return None;
    }
    let subsets = 1u64 << n;
    let total = subsets.pow(n as u32);
    let mask = full(n);
    let mut f = vec![0u8; n];
    for code in 0..total {
        let mut c = code;
        for slot in f.iter_mut() {
            *slot = (c % subsets) as u8;
            c /= subsets;
        }
        let b = diagonal_set(&f)? & mask;
        if f.iter().any(|&fa| fa & mask == b) {
            return None;
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_set_examples() {
        // A = {0,1,2}: f(0) = {0}, f(1) = {0,2}, f(2) = {1} -> B = {1,2}
        assert_eq!(diagonal_set(&[0b001, 0b101, 0b010]), Some(0b110));
        assert_eq!(diagonal_set(&[]), Some(0));
        assert_eq!(diagonal_set(&[0]), Some(1));
        assert_eq!(diagonal_set(&[1]), Some(0));
        assert_eq!(diagonal_set(&[0; 5]), None);
        // high bits ignored
        assert_eq!(diagonal_set(&[0b1111_0001, 0b1111_1101]), Some(0b10));
        assert_eq!(diagonal_set(&[255; 4]), Some(0));
    }

    #[test]
    fn explain_matches() {
        let f = [0b001u8, 0b101, 0b010];
        assert_eq!(
            explain(&f),
            vec![(0, true, false), (1, false, true), (2, false, true)]
        );
        assert!(explain(&[0; 5]).is_empty());
        assert!(explain(&[]).is_empty());
    }

    #[test]
    fn exhaustive_counts() {
        assert_eq!(exhaustive(0), Some(1));
        assert_eq!(exhaustive(1), Some(2));
        assert_eq!(exhaustive(2), Some(16));
        assert_eq!(exhaustive(3), Some(512));
        assert_eq!(exhaustive(4), Some(65_536));
        assert_eq!(exhaustive(5), None);
    }

    #[test]
    fn review_cantor_edges() {
        // n = 0: A empty, the empty map; B is empty and "differs" from nothing.
        assert_eq!(diagonal_set(&[]), Some(0));
        // Bits at or above |A| never matter, also for exhaustive comparisons.
        for hi in 0..16u8 {
            assert_eq!(diagonal_set(&[0b01 | hi << 4, 0b10 | hi << 4]), Some(0));
        }
        // B is not an image for every map with |A| = 3, with bits >= 3 set randomly.
        for code in 0..4096u32 {
            let f: Vec<u8> = (0..3).map(|a| ((code >> (4 * a)) & 0xF) as u8).collect();
            let b = diagonal_set(&f).unwrap() & 0b111;
            assert!(f.iter().all(|&fa| fa & 0b111 != b));
        }
        // explain agrees with diagonal_set.
        let f = [0b1010u8, 0b0001, 0b0100, 0b1111];
        let b = diagonal_set(&f).unwrap();
        for (a, inside, in_b) in explain(&f) {
            assert_eq!(in_b, b >> a & 1 == 1);
            assert_eq!(inside, !in_b);
        }
    }
}
