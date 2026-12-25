//! Deterministic random numbers.
//!
//! Every system draws from a stream forked off the world seed so that worlds,
//! people and buildings can be regenerated bit-for-bit on any machine.

use serde::{Deserialize, Serialize};

#[inline]
pub fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Stable hash of a seed and a few integers.
#[inline]
pub fn hash(seed: u64, parts: &[i64]) -> u64 {
    let mut h = splitmix(seed ^ 0xA076_1D64_78BD_642F);
    for p in parts {
        h = splitmix(h ^ (*p as u64).wrapping_mul(0xE703_7ED1_A0B4_28DB));
    }
    h
}

/// Stable hash of a string, for tags.
pub fn hash_str(seed: u64, s: &str) -> u64 {
    let mut h = splitmix(seed ^ 0x51_7C_C1_B7_27_22_0A_95);
    for b in s.bytes() {
        h = splitmix(h ^ b as u64);
    }
    h
}

/// Hash mapped to `[0,1)`.
#[inline]
pub fn hash01(seed: u64, parts: &[i64]) -> f32 {
    (hash(seed, parts) >> 40) as f32 / (1u64 << 24) as f32
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng {
    s: [u64; 2],
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let a = splitmix(seed);
        let b = splitmix(a ^ 0xDEAD_BEEF_CAFE_F00D);
        Rng { s: [a | 1, b] }
    }

    /// Independent stream derived from this generator's state and a tag.
    pub fn fork(&mut self, tag: &str) -> Rng {
        let k = self.next_u64();
        Rng::new(hash_str(k, tag))
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        // xoroshiro128++
        let s0 = self.s[0];
        let mut s1 = self.s[1];
        let r = s0.wrapping_add(s1).rotate_left(17).wrapping_add(s0);
        s1 ^= s0;
        self.s[0] = s0.rotate_left(49) ^ s1 ^ (s1 << 21);
        self.s[1] = s1.rotate_left(28);
        r
    }

    #[inline]
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    #[inline]
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f32()
    }

    /// Uniform integer in `[a, b]`.
    #[inline]
    pub fn int(&mut self, a: i32, b: i32) -> i32 {
        if b <= a {
            return a;
        }
        a + (self.next_u64() % (b - a + 1) as u64) as i32
    }

    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.f32() < p
    }

    /// Standard normal deviate.
    pub fn gauss(&mut self) -> f32 {
        let u = (1.0 - self.f32()).max(1e-7);
        let v = self.f32();
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }

    pub fn normal(&mut self, mean: f32, sd: f32) -> f32 {
        mean + sd * self.gauss()
    }

    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }

    /// Index drawn with the given non-negative weights.
    pub fn weighted(&mut self, w: &[f32]) -> usize {
        let total: f32 = w.iter().map(|x| x.max(0.0)).sum();
        if total <= 0.0 {
            return self.below(w.len());
        }
        let mut t = self.f32() * total;
        for (i, x) in w.iter().enumerate() {
            t -= x.max(0.0);
            if t < 0.0 {
                return i;
            }
        }
        w.len() - 1
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_uniform() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        let mut mean = 0.0;
        for _ in 0..10_000 {
            let x = a.f32();
            assert_eq!(x, b.f32());
            assert!((0.0..1.0).contains(&x));
            mean += x;
        }
        assert!((mean / 10_000.0 - 0.5).abs() < 0.02);
    }
    #[test]
    fn weights_respected() {
        let mut r = Rng::new(3);
        let mut c = [0; 3];
        for _ in 0..10_000 {
            c[r.weighted(&[1.0, 0.0, 3.0])] += 1;
        }
        assert_eq!(c[1], 0);
        assert!((c[2] as f32 / c[0] as f32 - 3.0).abs() < 0.4);
    }
}
