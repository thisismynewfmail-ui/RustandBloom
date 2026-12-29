//! Chance that can be repeated: the same seed throws the same dice for ever.

/// A scrambled number: neighbours in, strangers out.
pub fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
/// Noise at a point of a lattice, 0..1.
pub fn at(x: i32, y: i32, seed: u64) -> f32 {
    (mix(seed ^ (x as u32 as u64) << 32 ^ y as u32 as u64) >> 40) as f32 / 16_777_216.0
}
/// The same without steps: what lies between four points of the lattice.
pub fn soft(x: f32, y: f32, seed: u64) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = (i as i32, j as i32);
    let (a, b) = (at(i, j, seed) * (1.0 - u) + at(i + 1, j, seed) * u, at(i, j + 1, seed) * (1.0 - u) + at(i + 1, j + 1, seed) * u);
    a * (1.0 - v) + b * v
}
/// And along one line: for hands that tremble, chains that swing. -1..1, about once a unit.
pub fn stir(t: f32, seed: u64) -> f32 {
    let i = t.floor();
    let u = t - i;
    let u = u * u * u * (u * (u * 6.0 - 15.0) + 10.0);
    let g = |k: i32| at(k, 977, seed) * 2.0 - 1.0;
    g(i as i32) * (1.0 - u) + g(i as i32 + 1) * u
}

/// The same for many places in a row, one a little after the other: neighbours lie between the same two numbers, and need not throw for them again.
pub struct Stirs { seed: u64, i: f32, a: f32, b: f32 }
impl Stirs {
    pub fn new(seed: u64) -> Stirs {
        Stirs { seed, i: f32::NAN, a: 0.0, b: 0.0 }
    }
    pub fn at(&mut self, t: f32) -> f32 {
        let i = t.floor();
        if i != self.i {
            let g = |k: f32| at(k as i32, 977, self.seed) * 2.0 - 1.0;
            self.a = if i == self.i + 1.0 { self.b } else { g(i) };
            (self.b, self.i) = (g(i + 1.0), i);
        }
        let u = t - i;
        let u = u * u * u * (u * (u * 6.0 - 15.0) + 10.0);
        self.a * (1.0 - u) + self.b * u
    }
}

#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(mix(seed ^ 0xA2_5E_4A_11))
    }
    /// Dice of one's own for one purpose, so that a throw more here does not change a throw there.
    pub fn fork(&self, tag: &str) -> Dice {
        Dice(tag.bytes().fold(mix(self.0), |h, b| mix(h ^ b as u64)))
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Round the middle, seldom far from it.
    pub fn near(&mut self, mid: f32, wide: f32) -> f32 {
        mid + (self.f() + self.f() + self.f() - 1.5) * wide * 1.2
    }
    /// One or the other side.
    pub fn sign(&mut self) -> f32 {
        if self.chance(0.5) { 1.0 } else { -1.0 }
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next() % n as u64) as usize }
    }
    /// From `a` to `b`, both of them possible.
    pub fn int(&mut self, a: i32, b: i32) -> i32 {
        a + self.below((b - a + 1).max(1) as usize) as i32
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
    /// One of several, by weight. Nought weighs nothing.
    pub fn weighted(&mut self, w: &[f32]) -> usize {
        let all: f32 = w.iter().map(|v| v.max(0.0)).sum();
        if all <= 0.0 {
            return 0;
        }
        let mut x = self.f() * all;
        for (i, v) in w.iter().enumerate() {
            x -= v.max(0.0);
            if x < 0.0 {
                return i;
            }
        }
        w.iter().rposition(|v| *v > 0.0).unwrap_or(0)
    }
}

