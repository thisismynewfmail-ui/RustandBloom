//! How a surface is cut. Everything that is laid, broken, sawn or grown in pieces is painted the same way: a joint that is
//! nearly black, a lit edge up and to the left, a shaded one down and to the right, whole steps of tone and nothing in
//! between. No haze of noise: what is uneven is uneven in flecks and dashes one could count.

use super::*;

/// Seven tones of one stuff: 0 lies in the joint, 1 and 2 are turned from the light, 3 is the thing itself, 4 and 5 its lit
/// edge, 6 a glint. `punch` 1 is stone in the sun; plaster has less.
pub(super) fn tones(base: Rgb, punch: f32) -> Ramp {
    const K: [f32; 7] = [0.44, 0.64, 0.83, 1.0, 1.10, 1.21, 1.33];
    let [l, a, b] = base.lab();
    let (c, h) = (a.hypot(b), b.atan2(a));
    // the shadow of something warm is browner, its light yellower; what is red or cold keeps its colour
    let warm = if (0.75..2.0).contains(&h) { 1.0 } else { 0.0 };
    Ramp(std::array::from_fn(|i| {
        let k = (K[i] - 1.0) * punch;
        let (ll, cc, hh) = if k < 0.0 {
            (l * (1.0 + k), c * (1.0 + k * 0.62), h + (0.92 - h) * (-k * 0.8).min(0.6) * warm)
        } else {
            // near white there is no more room upward
            let room = (0.985 - l).max(0.02);
            (l + room * (1.0 - (-l.max(0.42) * k / room).exp()), c * (1.0 + k * 0.10), h + (1.45 - h).max(0.0) * (k * 1.2).min(0.4) * if (0.45..1.45).contains(&h) { 1.0 } else { 0.0 })
        };
        Rgb::from_lab([ll.clamp(0.02, 0.99), cc * hh.cos(), cc * hh.sin()])
    }))
}

/// The same seven for whoever thinks in lightness: `spread` is the step from one to the next.
pub(super) fn ramp(base: Rgb, spread: f32, _: f32) -> Ramp {
    tones(base, (spread / 0.050).clamp(0.40, 1.45))
}
pub(super) fn ramp_hard(base: Rgb) -> Ramp {
    tones(base, 1.35)
}
pub(super) fn ramp_soft(base: Rgb) -> Ramp {
    tones(base, 0.85)
}

/// Which piece every texel belongs to. Less than nought lies between them.
pub(super) struct Pieces(Vec<i32>);

impl Pieces {
    pub fn at(&self, x: i32, y: i32) -> i32 {
        self.0[(wrap(y) * N + wrap(x)) as usize]
    }
    /// What the light does to a texel of a piece whose edge is `deep` texels broad: up to 2 on the side it comes from (3 in the
    /// corner), down to -2 on the other.
    pub fn edge(&self, x: i32, y: i32, deep: i32) -> i32 {
        let own = self.at(x, y);
        let run = |dx: i32, dy: i32| (1..=deep).find(|k| self.at(x + dx * k, y + dy * k) != own).unwrap_or(deep + 1);
        let (l, u, r, d) = (run(-1, 0), run(0, -1), run(1, 0), run(0, 1));
        let (lit, dim) = (l.min(u), r.min(d));
        let step = |k: i32| (deep + 1 - k).clamp(0, 2);
        if lit < dim { step(lit) + (l == 1 && u == 1 && deep > 1) as i32 } else if dim < lit { -step(dim) } else { 0 }
    }
}

impl P {
    pub(super) fn pieces(&self, f: impl Fn(&P, i32, i32) -> i32) -> Pieces {
        Pieces((0..N * N).map(|i| f(self, i % N, i / N)).collect())
    }
    /// Stones that lie as they were broken: `n` to a side, `sq` how square they are, `gap` how far apart.
    pub(super) fn strewn(&self, n: i32, sq: f32, gap: f32) -> Pieces {
        self.pieces(|p, x, y| {
            let (e, id, ..) = p.cell(x, y, n, sq);
            if e < gap { -1 } else { (id * 9973.0) as i32 }
        })
    }
    /// What is never quite even: short dashes lying across, a step darker or lighter. `share` is how much of the surface has any.
    pub(super) fn fleck(&self, x: i32, y: i32, k: i64, share: f32) -> i32 {
        // dashes of two to five texels, every row set off from the one above
        let w = 2 + (self.h(y, 0, k) * 3.0) as i32;
        let v = self.h(wrap(x + (self.h(y, 1, k) * 32.0) as i32) / w, y, k + 1);
        if v < share * 0.58 { -1 } else if v > 1.0 - share * 0.42 { 1 } else { 0 }
    }
    /// Patches of a step darker or lighter, some texels across, with an edge one can see.
    pub(super) fn patch(&self, x: i32, y: i32, n: i32, k: u64, share: f32) -> i32 {
        let v = self.n(x, y, n, k) * 0.72 + self.h(x / 2, y / 2, k as i64) * 0.28;
        if v < 0.5 - 0.5 * (1.0 - share) * 0.62 { -1 } else if v > 0.5 + 0.5 * (1.0 - share * 0.8) * 0.62 { 1 } else { 0 }
    }
    /// Lay pieces: the joint in one colour, every texel of a piece in the tone of its edge, its own shade and its flecks.
    /// `vary` is how much one differs from the next, `rough` how much of it has flecks.
    pub(super) fn lay(&mut self, ids: &Pieces, joint: Rgb, r: &Ramp, deep: i32, vary: f32, rough: f32) {
        self.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 {
                return if p.h(x / 2, y, 90) < 0.22 { joint.scale(0.78) } else { joint };
            }
            let own = ((p.h(id, 3, 91) - 0.5) * 2.6 * vary).round() as i32;
            r.at(3 + own + ids.edge(x, y, deep) + p.fleck(x, y, 92, rough))
        });
    }
}
