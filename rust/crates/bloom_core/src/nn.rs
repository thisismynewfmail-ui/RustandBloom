//! Small layered networks that learn as they go.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// A fully connected network with tanh in the middle and a plain sum at the end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mlp {
    pub size: Vec<usize>,
    /// weights then bias for every unit, layer after layer
    pub w: Vec<f32>,
    /// how many lessons it has had
    pub seen: u64,
}

impl Mlp {
    pub fn new(size: &[usize], seed: u64) -> Mlp {
        let mut r = Rng::new(seed);
        let mut w = vec![];
        for p in size.windows(2) {
            let k = (1.0 / p[0] as f32).sqrt();
            for _ in 0..p[1] {
                w.extend((0..p[0]).map(|_| r.normal(0.0, k)));
                w.push(0.0);
            }
        }
        Mlp { size: size.to_vec(), w, seen: 0 }
    }

    /// Every layer's activity, the input first.
    pub fn layers(&self, x: &[f32]) -> Vec<Vec<f32>> {
        let mut out = vec![x.to_vec()];
        let mut at = 0;
        for (k, p) in self.size.windows(2).enumerate() {
            let last = k + 2 == self.size.len();
            let a = out.last().expect("never empty");
            let v: Vec<f32> = (0..p[1])
                .map(|j| {
                    let row = &self.w[at + j * (p[0] + 1)..at + (j + 1) * (p[0] + 1)];
                    let s = row[p[0]] + row.iter().zip(a).map(|(w, x)| w * x).sum::<f32>();
                    if last { s } else { s.tanh() }
                })
                .collect();
            at += p[1] * (p[0] + 1);
            out.push(v);
        }
        out
    }
    pub fn run(&self, x: &[f32]) -> f32 {
        self.layers(x).last().expect("never empty")[0]
    }

    /// Lean the answer for `x` toward `want`. Returns how far off it was.
    pub fn teach(&mut self, x: &[f32], want: f32, rate: f32) -> f32 {
        self.lean(x, &[want], rate)
    }
    /// The same for a network with several answers. Returns how far off the first of them was.
    pub fn lean(&mut self, x: &[f32], want: &[f32], rate: f32) -> f32 {
        let a = self.layers(x);
        let n = self.size.len();
        let off = a[n - 1][0] - want[0];
        let mut d: Vec<f32> = a[n - 1].iter().zip(want).map(|(v, w)| (v - w).clamp(-2.0, 2.0)).collect();
        let mut end = self.w.len();
        for k in (0..n - 1).rev() {
            let (ni, no) = (self.size[k], self.size[k + 1]);
            let at = end - no * (ni + 1);
            let mut back = vec![0.0; ni];
            for (j, dj) in d.iter().enumerate() {
                let row = &mut self.w[at + j * (ni + 1)..at + (j + 1) * (ni + 1)];
                for i in 0..ni {
                    back[i] += row[i] * dj;
                    row[i] -= rate * dj * a[k][i];
                }
                row[ni] -= rate * dj;
            }
            // through the tanh of the layer below
            for (b, v) in back.iter_mut().zip(&a[k]) {
                *b *= 1.0 - v * v;
            }
            d = back;
            end = at;
        }
        self.seen += 1;
        off
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_learns_what_no_single_layer_can() {
        let mut n = Mlp::new(&[2, 8, 6, 1], 4);
        let mut r = Rng::new(9);
        for _ in 0..14_000 {
            let (a, b) = (r.chance(0.5) as u8 as f32, r.chance(0.5) as u8 as f32);
            n.teach(&[a, b], (a != b) as u8 as f32, 0.06);
        }
        for (a, b) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)] {
            let v = n.run(&[a, b]);
            assert!((v - ((a != b) as u8 as f32)).abs() < 0.2, "{a} {b} gives {v}");
        }
    }
}
