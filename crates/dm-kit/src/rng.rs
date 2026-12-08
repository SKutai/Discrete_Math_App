//! A tiny seeded RNG (splitmix64) for practice generators.
//!
//! Same seed, same sequence, on every platform: generators are pure
//! `fn(seed: u64) -> Question`.

#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform-ish integer in `lo..=hi` (bounds may come in either order).
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        let span = (hi as i128 - lo as i128 + 1) as u128;
        let x = u128::from(self.next_u64()) % span;
        (lo as i128 + x as i128) as i64
    }

    /// Integer in `lo..=hi` other than 0 (returns `lo` if the range is just `{0}`).
    pub fn nonzero(&mut self, lo: i64, hi: i64) -> i64 {
        for _ in 0..64 {
            let x = self.range(lo, hi);
            if x != 0 {
                return x;
            }
        }
        if lo != 0 {
            lo
        } else {
            hi
        }
    }

    /// `true` with probability one half.
    pub fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    /// Index in `0..len`; 0 when `len == 0`.
    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            (self.next_u64() % len as u64) as usize
        }
    }

    /// A random element, `None` for an empty slice.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            items.get(self.index(items.len()))
        }
    }

    /// Fisher-Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.index(i + 1);
            items.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a: Vec<u64> = (0..5)
            .map(|_| 0)
            .scan(Rng::new(7), |r, _| Some(r.next_u64()))
            .collect();
        let b: Vec<u64> = (0..5)
            .map(|_| 0)
            .scan(Rng::new(7), |r, _| Some(r.next_u64()))
            .collect();
        assert_eq!(a, b);
        assert_ne!(Rng::new(1).next_u64(), Rng::new(2).next_u64());
    }

    #[test]
    fn ranges_stay_in_bounds() {
        let mut r = Rng::new(0);
        for _ in 0..1000 {
            let x = r.range(-3, 3);
            assert!((-3..=3).contains(&x));
            assert_eq!(r.range(5, 5), 5);
            assert!((-2..=9).contains(&r.range(9, -2)));
            assert_ne!(r.nonzero(-1, 1), 0);
            assert!(r.index(3) < 3);
        }
        assert_eq!(r.nonzero(0, 0), 0);
        let full = r.range(i64::MIN, i64::MAX);
        let _ = full;
        assert_eq!(r.index(0), 0);
        assert_eq!(r.pick::<u8>(&[]), None);
    }

    #[test]
    fn shuffle_is_a_permutation() {
        let mut v: Vec<u32> = (0..20).collect();
        Rng::new(3).shuffle(&mut v);
        let mut s = v.clone();
        s.sort();
        assert_eq!(s, (0..20).collect::<Vec<_>>());
        let mut empty: Vec<u8> = vec![];
        Rng::new(3).shuffle(&mut empty);
    }
}
