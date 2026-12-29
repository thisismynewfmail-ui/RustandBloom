//! An ear made of numbers: what is to be known about a piece of music by somebody who cannot listen to it.
//!
//! How loud it is, as those count it who send music over the air, and how far that swings; what is in it, from the deepest to the highest, along the way; how much its notes rub
//! against one another; how much begins, and whether on the beat; how much of it one has heard before, bar against bar; and how much of it lies where somebody speaks.

use bloom_mill::draw::Picture;
use std::f32::consts::TAU;

type Pair = [f32; 2];
pub const RATE: f32 = 32000.0;

/// How the notes a sound is made of are found: all of them at once, for so many values as are a power of two.
pub struct Sieve {
    n: usize,
    turn: Vec<(f32, f32)>,
    back: Vec<u32>,
    soft: Vec<f32>,
    x: Vec<(f32, f32)>,
}
impl Sieve {
    pub fn new(n: usize) -> Sieve {
        let bits = n.trailing_zeros();
        Sieve { n, turn: (0..n / 2).map(|i| { let a = -TAU * i as f32 / n as f32; (a.cos(), a.sin()) }).collect(), back: (0..n as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect(), soft: (0..n).map(|i| 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()).collect(), x: vec![] }
    }
    /// How much there is of each of its notes round the value `at`; the k-th is `k * RATE / n` turns a second.
    pub fn of(&mut self, v: &[f32], at: i64, out: &mut Vec<f32>) {
        let from = at - self.n as i64 / 2;
        self.x.clear();
        self.x.resize(self.n, (0.0, 0.0));
        for i in 0..self.n {
            let j = from + i as i64;
            let y = if j >= 0 && (j as usize) < v.len() { v[j as usize] * self.soft[i] } else { 0.0 };
            self.x[self.back[i] as usize] = (y, 0.0);
        }
        let mut half = 1;
        while half < self.n {
            let step = self.n / half / 2;
            for a in (0..self.n).step_by(half * 2) {
                for k in 0..half {
                    let (c, s) = self.turn[k * step];
                    let (p, q) = (self.x[a + k], self.x[a + k + half]);
                    let r = (q.0 * c - q.1 * s, q.0 * s + q.1 * c);
                    self.x[a + k] = (p.0 + r.0, p.1 + r.1);
                    self.x[a + k + half] = (p.0 - r.0, p.1 - r.1);
                }
            }
            half *= 2;
        }
        out.clear();
        let g = 8.0 / (3.0 * self.n as f32);
        out.extend(self.x[..self.n / 2].iter().map(|q| (q.0 * q.0 + q.1 * q.1) * g));
    }
}

/// How loud something is as it goes by: what the ear makes of it before it counts (what is high counts for more, and what one only feels for nothing), summed up every tenth of a second.
#[derive(Default, Clone)]
pub struct Meter {
    z: [[f64; 4]; 4],
    sum: f32,
    n: usize,
    pub tenths: Vec<f32>,
}
impl Meter {
    pub fn push(&mut self, v: Pair) {
        // (two filters, for this many values a second)
        const A: ([f64; 3], [f64; 2]) = ([1.502802169531561, -2.385639297666901, 0.9904613166510484], [-1.4854053482058864, 0.593029536721594]);
        const B: ([f64; 3], [f64; 2]) = ([0.9925587474145375, -1.985117494829075, 0.9925587474145375], [-1.9850896689886433, 0.9851453206695068]);
        let sift = |c: &([f64; 3], [f64; 2]), x: f64, z: &mut [f64; 4]| { let y = c.0[0] * x + c.0[1] * z[0] + c.0[2] * z[1] - c.1[0] * z[2] - c.1[1] * z[3]; *z = [x, z[0], y, z[2]]; y };
        for e in 0..2 { let y = sift(&A, v[e] as f64 + 1e-18, &mut self.z[e * 2]); self.sum += sift(&B, y, &mut self.z[e * 2 + 1]).powi(2) as f32; }
        self.n += 1;
        if self.n == RATE as usize / 10 { self.tenths.push(self.sum / self.n as f32); (self.sum, self.n) = (0.0, 0); }
    }
}
/// How much a note of that height counts.
fn counts(hz: f32) -> f32 {
    let lo = (hz / 38.0).powi(4);
    lo / (1.0 + lo) * (1.0 + 1.51 * { let u = (hz / 1680.0).powi(2); u / (1.0 + u) })
}
fn db(x: f32) -> f32 {
    10.0 * x.max(1e-12).log10() - 0.691
}
/// How loud, every tenth of a second: over so many seconds each.
fn loud(v: &[f32], long: f32) -> Vec<f32> {
    let n = (long * 10.0).round().max(1.0) as usize;
    (0..v.len()).map(|i| { let a = (i + 1).saturating_sub(n); v[a..=i].iter().sum::<f32>() / n as f32 }).collect()
}

/// All that is to be said about a piece.
#[derive(Default, Clone)]
pub struct Heard {
    pub secs: f32,
    /// as a whole; its loudest and its faintest moment; how far it swings
    pub all: f32,
    pub most: f32,
    pub least: f32,
    pub range: f32,
    pub peak: f32,
    /// how it is shared out: under 60 turns a second, 180, 700, 3000, and over
    pub bands: [f32; 5],
    /// a fifth .1, a semitone in the middle 1
    pub rough: f32,
    pub roughest: f32,
    /// how much begins in a second, and how much of that on the beat, half way between two, or on a third of it
    pub often: f32,
    pub on: f32,
    /// how much louder it is than somebody who speaks beside one, where a voice is understood
    pub talk: f32,
    /// how much like the one it is most like a bar is; and how many of them one has heard before
    pub alike: f32,
    pub again: f32,
    /// left against right
    pub side: f32,
    m: Vec<f32>,
    s: Vec<f32>,
    rub: Vec<f32>,
    begins: Vec<f32>,
    bars: Vec<Vec<f32>>,
}
pub fn hear(v: &[Pair], beat: f32) -> Heard {
    let x: Vec<f32> = v.iter().map(|p| (p[0] + p[1]) * 0.5).collect();
    let mut h = Heard { secs: v.len() as f32 / RATE, ..Default::default() };
    // ---- how loud
    let mut meter = Meter::default();
    v.iter().for_each(|x| meter.push(*x));
    (h.m, h.s) = (loud(&meter.tenths, 0.4), loud(&meter.tenths, 3.0));
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
    let g: Vec<f32> = h.m.iter().copied().filter(|x| db(*x) > -70.0).collect();
    let k = db(mean(&g)) - 10.0;
    let g: Vec<f32> = g.into_iter().filter(|x| db(*x) > k).collect();
    h.all = db(mean(&g));
    let of = |v: &[f32], p: f32| { let mut w: Vec<f32> = v.to_vec(); w.sort_by(f32::total_cmp); w.get(((w.len().max(1) - 1) as f32 * p) as usize).copied().unwrap_or(0.0) };
    (h.most, h.least) = (db(of(&h.m, 1.0)), db(of(&h.m, 0.03)));
    let s: Vec<f32> = h.s.iter().copied().filter(|x| db(*x) > h.all - 22.0).collect();
    h.range = db(of(&s, 0.95)) - db(of(&s, 0.10));
    h.peak = 20.0 * v.iter().flatten().fold(1e-6f32, |a, b| a.max(b.abs())).log10();
    let (d, m) = v.iter().fold((0.0f64, 0.0f64), |a, p| (a.0 + (p[0] - p[1]).powi(2) as f64, a.1 + (p[0] + p[1]).powi(2) as f64));
    h.side = 10.0 * (d / m.max(1e-9)).max(1e-9).log10() as f32;
    // ---- what is in it, and how much its notes rub
    let (mut big, mut q) = (Sieve::new(8192), vec![]);
    let (mut sum, mut talks) = ([0.0f32; 5], vec![]);
    for i in 0..(h.secs * 4.0) as i64 {
        big.of(&x, (i * 2 + 1) * (RATE / 8.0) as i64, &mut q);
        let hz = |k: usize| k as f32 * RATE / 8192.0;
        let mut talk = 0.0;
        for (k, p) in q.iter().enumerate().skip(3) { let f = hz(k); let w = p * counts(f); sum[if f < 60.0 { 0 } else if f < 180.0 { 1 } else if f < 700.0 { 2 } else if f < 3000.0 { 3 } else { 4 }] += w; if (800.0..3900.0).contains(&f) { talk += w; } }
        talks.push(talk / 8192.0 * 2.0 * 2.0);
        let mut top: Vec<(f32, f32)> = (14..1300).filter(|k| q[*k] > q[k - 1] && q[*k] >= q[k + 1]).map(|k| (q[k], hz(k))).collect();
        top.sort_by(|a, b| b.0.total_cmp(&a.0));
        top.truncate(18);
        let all: f32 = top.iter().map(|t| t.0).sum();
        let mut rub = 0.0;
        for (i, a) in top.iter().enumerate() { for b in &top[..i] { let d = (a.1 - b.1).abs() * 0.24 / (0.0207 * a.1.min(b.1) + 18.96); rub += (a.0 * b.0).sqrt() * ((-3.51 * d).exp() - (-5.75 * d).exp()); } }
        h.rub.push(if all > 1e-9 { rub / all } else { 0.0 });
    }
    let t: f32 = sum.iter().sum::<f32>().max(1e-12);
    h.bands = sum.map(|s| 100.0 * s / t);
    (h.rough, h.roughest) = (mean(&h.rub), of(&h.rub, 0.95));
    // (somebody at arm's length: -26 there)
    h.talk = db(of(&talks, 0.9)) + 26.0;
    // ---- what begins: how much louder it gets, in twenty bands, every hundredth of a second, against how much it wavers anyhow
    let mut small = Sieve::new(512);
    let hop = (RATE * 0.01) as i64;
    let n = (h.secs * 100.0) as i64;
    let edge: Vec<usize> = (0..=20).map(|i| (3.0 * (240.0f32 / 3.0).powf(i as f32 / 20.0)) as usize).collect();
    let mut rows: Vec<[f32; 20]> = vec![];
    for i in 0..n {
        small.of(&x, i * hop, &mut q);
        let mut r = [0.0; 20];
        for b in 0..20 { r[b] = (q[edge[b]..edge[b + 1].max(edge[b] + 1)].iter().sum::<f32>() + 1e-8).log10(); }
        rows.push(r);
    }
    let top = rows.iter().flatten().fold(-9.0f32, |a, b| a.max(*b));
    let flux: Vec<f32> = (0..rows.len()).map(|i| if i < 2 { 0.0 } else { (0..20).map(|b| (rows[i][b].max(top - 5.5) - rows[i - 2][b].max(top - 5.5)).max(0.0)).sum() }).collect();
    h.begins = (0..flux.len()).map(|i| { let w = &flux[i.saturating_sub(60)..(i + 60).min(flux.len())]; (flux[i] - 1.9 * mean(w) - 0.22).max(0.0) }).collect();
    let tops: Vec<usize> = (1..h.begins.len().saturating_sub(1)).filter(|i| h.begins[*i] > 0.0 && h.begins[*i] >= h.begins[i - 1] && h.begins[*i] > h.begins[i + 1]).collect();
    h.often = tops.len() as f32 / h.secs;
    let all: f32 = tops.iter().map(|i| h.begins[*i]).sum();
    let on: f32 = tops.iter().filter(|i| { let t = **i as f32 * 0.01 / beat; [2.0, 3.0].iter().any(|d| ((t * d) - (t * d).round()).abs() / d * beat < 0.030) }).map(|i| h.begins[*i]).sum();
    h.on = 100.0 * on / all.max(1e-6);
    // ---- bar against bar: thirty-two bands, eight times along each
    let mut mid = Sieve::new(2048);
    let bars = (h.secs / (2.0 * beat)) as usize;
    for b in 0..bars {
        let mut w = vec![];
        for k in 0..8 {
            mid.of(&x, ((b as f32 + (k as f32 + 0.5) / 8.0) * 2.0 * beat * RATE) as i64, &mut q);
            for i in 0..32 { let (a, z) = ((3.0 * 280f32.powf(i as f32 / 32.0)) as usize, (3.0 * 280f32.powf((i + 1) as f32 / 32.0)) as usize); let z = z.max(a + 1); w.push((10.0 * (q[a..z].iter().sum::<f32>() / (z - a) as f32 + 1e-10).log10()).max(-75.0)); }
        }
        h.bars.push(w);
    }
    let hi = h.bars.iter().flatten().fold(-99.0f32, |a, b| a.max(*b));
    for w in &mut h.bars { for x in w.iter_mut() { *x = ((*x - hi + 52.0) / 52.0).max(0.0); } }
    let alike = |a: &[f32], b: &[f32]| { let (d, m) = a.iter().zip(b).fold((0.0, 0.0), |q, (a, b)| (q.0 + (a - b).abs(), q.1 + a.max(*b))); 1.0 - d / f32::max(m, 1e-6) };
    let mut best = vec![0.0f32; bars];
    let mut before = 0;
    for i in 0..bars { for j in 0..bars { if i != j { let s = alike(&h.bars[i], &h.bars[j]); best[i] = best[i].max(s); if j < i && s > 0.93 { before += 1; break; } } } }
    h.alike = mean(&best);
    h.again = 100.0 * before as f32 / bars.max(1) as f32;
    h
}
impl Heard {
    pub const HEAD: &'static str = "                    secs |  LUFS  most least range  peak | under 60 180 700 3k over | rough (95%) | begins, on it | alike again | L-R  voice";
    pub fn line(&self, name: &str) -> String {
        let b = self.bands;
        format!("{name:18} {:6.0} | {:5.1} {:5.1} {:5.1} {:5.1} {:5.1} | {:8.0} {:3.0} {:3.0} {:2.0} {:4.0} | {:.3} {:.3} | {:4.1}/s {:4.0}%  | {:.2}  {:3.0}%  | {:4.0} {:+4.0}{}", self.secs, self.all, self.most, self.least, self.range, self.peak, b[0], b[1], b[2], b[3], b[4], self.rough, self.roughest, self.often, self.on, self.alike, self.again, self.side, self.talk, if self.peak > -0.1 { "  CLIPS" } else { "" })
    }
}

/// From black through red and yellow to white.
fn glow(x: f32) -> [u8; 4] {
    const P: [[f32; 3]; 8] = [[0.0, 0.0, 4.0], [30.0, 12.0, 60.0], [90.0, 20.0, 110.0], [150.0, 40.0, 100.0], [205.0, 70.0, 60.0], [240.0, 130.0, 30.0], [250.0, 200.0, 70.0], [252.0, 255.0, 200.0]];
    let x = x.clamp(0.0, 1.0) * 7.0;
    let i = (x as usize).min(6);
    let u = x - i as f32;
    let c = [0, 1, 2].map(|k| (P[i][k] + (P[i + 1][k] - P[i][k]) * u) as u8);
    [c[0], c[1], c[2], 255]
}
/// A note as it is drawn: when, how long (seconds), how high and where it goes (semitones), how loud, which voice.
pub type Drawn = (f32, f32, f32, f32, f32, usize);
/// A picture of all of that: what is in it, how loud it is, each voice by itself, what is written, how rough and how dense it is, and every bar against every other.
#[allow(clippy::too_many_arguments)]
pub fn sheet(v: &[Pair], h: &Heard, each: &[Meter], names: &[&str], notes: &[Drawn], beat: f32, title: &str, wide: i32) -> Picture {
    const COL: [[u8; 3]; 11] = [[130, 130, 165], [210, 65, 65], [190, 180, 155], [110, 210, 210], [90, 165, 245], [250, 170, 210], [190, 130, 245], [250, 220, 90], [250, 150, 50], [225, 105, 70], [250, 120, 190]];
    let x: Vec<f32> = v.iter().map(|p| (p[0] + p[1]) * 0.5).collect();
    let (l, w) = (40, wide);
    let pps = w as f32 / h.secs;
    let bars = (h.secs / (2.0 * beat)) as i32;
    let (hs, hl, he, hn, hr) = (220, 66, 12 * each.len() as i32, if notes.is_empty() { 0 } else { 4 * 66 }, 44);
    let cell = (240 / bars.max(1)).clamp(2, 5);
    let hb = (cell * bars).max(80);
    let mut p = Picture::new(w + l + 2, hs + hl + he + hn + hr + hb + 15, [58, 58, 68, 255]);
    let (pw, ph) = (p.w, p.h);
    let mut dot = |x: i32, y: i32, c: [u8; 4]| if x >= 0 && y >= 0 && x < pw && y < ph { p.px[(y * pw + x) as usize] = c; };
    let mut y0 = 0;
    // ---- what is in it
    let mut four = [(Sieve::new(8192), 0.0, 170.0), (Sieve::new(4096), 170.0, 650.0), (Sieve::new(2048), 650.0, 2600.0), (Sieve::new(512), 2600.0, 1e9)];
    let mut rows = vec![0.0f32; (w * hs) as usize];
    let mut q = vec![];
    for i in 0..w {
        for (s, lo, hi) in &mut four {
            s.of(&x, ((i as f32 + 0.5) / pps * RATE) as i64, &mut q);
            for j in 0..hs {
                let f = 14000.0 * (30.0f32 / 14000.0).powf(j as f32 / (hs - 1) as f32);
                if f < *lo || f >= *hi { continue; }
                let k = |f: f32| (f * s.n as f32 / RATE).round() as usize;
                let (a, b) = (k(f * 0.985), k(f * 1.015).min(q.len() - 1));
                rows[(j * w + i) as usize] = 10.0 * (q[a..=b.max(a)].iter().fold(0.0f32, |m, v| m.max(*v)) * f.powf(0.6) + 1e-13).log10();
            }
        }
    }
    let top = { let mut r: Vec<f32> = rows.iter().copied().step_by(7).collect(); r.sort_by(f32::total_cmp); r[r.len() * 998 / 1000] };
    for j in 0..hs { for i in 0..w { dot(l + i, j, glow((rows[(j * w + i) as usize] - top + 64.0) / 64.0)); } for i in 0..l { dot(i, j, [18, 18, 22, 255]); } }
    let mut said: Vec<(i32, i32, String)> = vec![];
    for f in [50, 100, 200, 400, 800, 1600, 3200, 6400] { said.push((1, ((14000.0 / f as f32).ln() / (14000.0f32 / 30.0).ln() * (hs - 1) as f32) as i32 - 3, f.to_string())); }
    y0 += hs + 3;
    // ---- how loud
    let at = |l: f32| ((-6.0 - l) / 54.0 * (hl - 1) as f32).clamp(0.0, (hl - 1) as f32) as i32;
    for j in 0..hl { for i in 0..w + l { dot(i, y0 + j, [18, 18, 22, 255]); } }
    for d in [-10, -20, -30, -40, -50] { for i in 0..w { dot(l + i, y0 + at(d as f32), [52, 52, 62, 255]); } said.push((1, y0 + at(d as f32) - 3, d.to_string())); }
    for (line, c) in [(&h.m, [90, 140, 185, 255]), (&h.s, [250, 220, 120, 255])] {
        let mut was = None;
        for i in 0..w { let k = ((i as f32 / pps * 10.0) as usize).min(line.len() - 1); let y = at(db(line[k])); let a = was.unwrap_or(y); for j in a.min(y)..=a.max(y) { dot(l + i, y0 + j, c); } was = Some(y); }
    }
    y0 += hl + 3;
    // ---- each voice
    for (n, e) in each.iter().enumerate() {
        let m = &e.tenths;
        let c = COL[n % 11];
        for i in 0..w { let a = (i as f32 / pps * 10.0) as usize; let b = (((i + 1) as f32 / pps * 10.0) as usize).max(a + 1).min(m.len()); let v = m[a.min(m.len() - 1)..b].iter().fold(0.0f32, |x, y| x.max(*y)); let g = ((db(v) + 60.0) / 42.0).clamp(0.0, 1.0); for j in 0..12 { dot(l + i, y0 + j, if j == 11 { [40, 40, 48, 255] } else { [(c[0] as f32 * g) as u8, (c[1] as f32 * g) as u8, (c[2] as f32 * g) as u8, 255] }); } }
        for i in 0..l { for j in 0..12 { dot(i, y0 + j, [18, 18, 22, 255]); } }
        said.push((1, y0 + 2, names.get(n).unwrap_or(&"mouths").to_string()));
        y0 += 12;
    }
    y0 += 3;
    // ---- what is written
    if hn > 0 {
        for j in 0..hn { for i in 0..w + l { dot(i, y0 + j, [11, 11, 14, 255]); } }
        let y = |st: f32| ((50.0 - st) * 4.0) as i32;
        for o in -1..5 { for i in 0..w { dot(l + i, y0 + y(o as f32 * 12.0), [46, 46, 56, 255]); } said.push((1, y0 + y(o as f32 * 12.0) - 3, format!("DO{o:+}"))); }
        for (t, long, a, b, g, on) in notes {
            let (i0, i1) = ((t * pps) as i32, (((t + long) * pps) as i32).max((t * pps) as i32 + 1));
            let k = 0.35 + 0.65 * (g / 0.6).min(1.0);
            let c = COL[on % 11].map(|c| (c as f32 * k) as u8);
            for i in i0.max(0)..i1.min(w) { let u = (i - i0) as f32 / (i1 - i0) as f32; let j = y(a + (b - a) * u); if (2..hn - 2).contains(&j) { for d in 0..if *g > 0.3 { 3 } else { 2 } { dot(l + i, y0 + j + d, [c[0], c[1], c[2], 255]); } } }
        }
        y0 += hn + 3;
    }
    // ---- how rough, how dense
    for j in 0..hr { for i in 0..w + l { dot(i, y0 + j, [18, 18, 22, 255]); } }
    said.push((1, y0 + 4, "ROUGH".into()));
    said.push((1, y0 + 28, "BEGIN".into()));
    for i in 0..w {
        let t = i as f32 / pps;
        let k = (t * 4.0) as usize;
        let r = h.rub[k.saturating_sub(2)..(k + 3).min(h.rub.len())].iter().sum::<f32>() / 5.0;
        for d in 0..2 { dot(l + i, y0 + 20 - ((r / 0.35).min(1.0) * 19.0) as i32 + d, [240, 110, 90, 255]); }
        let k = (t * 100.0) as usize;
        let b = h.begins[k.saturating_sub(50)..(k + 50).min(h.begins.len())].iter().filter(|b| **b > 0.0).count() as f32 / 40.0;
        for j in 0..(b.min(1.0) * 19.0) as i32 { dot(l + i, y0 + hr - 1 - j, [110, 200, 200, 255]); }
    }
    let foot = y0 + hr + 3;
    // ---- lines at the phrases, and where a stroke begins
    for b in 0..=bars { if b % 8 != 0 { continue; } let i = l + ((b * 2) as f32 * beat * pps) as i32; for j in hs..foot { let c = if b % 64 == 0 { [235, 235, 235, 255] } else { [120, 120, 140, 255] }; if j % 2 == 0 { dot(i, j, c); } } for j in 0..5 { dot(i, j, [235, 235, 235, 255]); } }
    // ---- bar against bar
    for j in 0..hb { for i in 0..w + l { dot(i, foot + j, [18, 18, 22, 255]); } }
    for a in 0..bars.min(h.bars.len() as i32) { for b in 0..bars.min(h.bars.len() as i32) { let (u, v) = (&h.bars[a as usize], &h.bars[b as usize]); let (d, m) = u.iter().zip(v).fold((0.0, 0.0), |q, (a, b)| (q.0 + (a - b).abs(), q.1 + a.max(*b))); let s = 1.0 - d / f32::max(m, 1e-6); for i in 0..cell { for j in 0..cell { dot(l + a * cell + i, foot + b * cell + j, glow((s - 0.45) / 0.55)); } } } }
    let tx = l + bars * cell + 14;
    for (i, s) in [title.to_string(), format!("{:.0} S   {:.1} LUFS, MOST {:.1}, RANGE {:.1}, PEAK {:.1}", h.secs, h.all, h.most, h.range, h.peak), format!("BARS ALIKE {:.2}, HEARD BEFORE {:.0} OF 100", h.alike, h.again), format!("ROUGH {:.3}, ONE SECOND IN TWENTY {:.3}", h.rough, h.roughest), format!("BEGINS {:.1} A SECOND, {:.0} OF 100 ON THE BEAT", h.often, h.on), format!("60 180 700 3000: {:.0} {:.0} {:.0} {:.0} {:.0}", h.bands[0], h.bands[1], h.bands[2], h.bands[3], h.bands[4]), format!("LEFT AGAINST RIGHT {:.0}, VOICE {:+.0}", h.side, h.talk)].into_iter().enumerate() { said.push((tx, foot + 6 + i as i32 * 12, s)); }
    for (x, y, s) in said { p.note(x, y, &s.to_uppercase(), 1); }
    p
}
