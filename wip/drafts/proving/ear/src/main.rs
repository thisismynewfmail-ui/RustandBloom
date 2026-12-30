#![allow(dead_code)]
// Which of what goes on (and of what is heard once) is most like which: ear [names to tell of..]
use ear::sound::arms::{mill::{ONCE, ON}, *};
use ear::sound::RATE;
use std::f32::consts::PI;
fn made(n: &str, take: u32) -> Vec<i16> { ear::sound::arms::make(n, take).unwrap_or_else(|| panic!("nobody has made {n}")) }
/// What an ear makes of a sound: how loud it is in each of twenty bands, every ten milliseconds, 0 for nothing .. 1 for as loud as it gets.
fn print_of(v: &[i16], hz: f32) -> Vec<[f32; 20]> {
    let step = (hz * 0.010) as usize;
    let mut out = vec![[0.0f32; 20]; v.len() / step + 1];
    for b in 0..20 {
        let f = 55.0 * 1.335f32.powi(b as i32);
        if f > hz * 0.45 { break; }
        let g = (PI * f / hz).tan();
        let (q, mut s1, mut s2) = (0.35, 0.0f32, 0.0f32);
        let a1 = 1.0 / (1.0 + g * (g + q));
        // (what is low counts for less, as it does with us)
        let w = if f < 200.0 { (f / 200.0).powf(0.8) } else { 1.0 };
        for (i, x) in v.iter().enumerate() {
            let c = *x as f32 / 32768.0 - s2;
            let v1 = a1 * s1 + g * a1 * c;
            let v2 = s2 + g * a1 * s1 + g * g * a1 * c;
            (s1, s2) = (2.0 * v1 - s1, 2.0 * v2 - s2);
            out[i / step][b] += (v1 * q * w).powi(2) / step as f32;
        }
    }
    let top = out.iter().flatten().fold(1e-12f32, |m, x| m.max(*x));
    out.iter_mut().flatten().for_each(|x| *x = ((10.0 * (*x / top).max(1e-9).log10() + 45.0) / 45.0).max(0.0));
    out
}
/// How far two of them are apart: 0 the same, 1 nothing in common. What comes first counts for most.
fn apart(a: &[[f32; 20]], b: &[[f32; 20]]) -> f32 {
    let none = [0.0f32; 20];
    let (mut d, mut all) = (0.0, 1e-6);
    for i in 0..a.len().max(b.len()) {
        let (x, y, w) = (a.get(i).unwrap_or(&none), b.get(i).unwrap_or(&none), 1.0 / (0.10 + i as f32 * 0.010).sqrt());
        for k in 0..20 { d += (x[k] - y[k]).abs() * w; all += x[k].max(y[k]) * w; }
    }
    d / all
}

fn share(v: &[i16], lo: f32, hi: f32) -> f32 {
    let p = print_of(v, RATE);
    let sum = |a: f32, b: f32| p.iter().map(|q| (0..20).filter(|k| (a..b).contains(&(55.0 * 1.335f32.powi(*k as i32)))).map(|k| if q[k] > 0.0 { 10f32.powf(q[k] * 4.5) } else { 0.0 }).sum::<f32>()).sum::<f32>();
    sum(lo, hi) / sum(20.0, 20000.0)
}
fn main() {
    let of: Vec<String> = std::env::args().skip(1).collect();
    let mean = |p: &[[f32; 20]]| { let mut m = [0.0f32; 40]; for q in p { for k in 0..20 { m[k] += q[k] / p.len() as f32; } } for w in p.windows(2) { for k in 0..20 { m[20 + k] += (w[1][k] - w[0][k]).abs() * 4.0 / p.len() as f32; } } m };
    let v: Vec<(&str, [f32; 40])> = ON.iter().map(|w| (*w, mean(&print_of(&made(&format!("arm.on.mill.{w}"), 1), RATE)))).collect();
    let mut near = vec![];
    for (i, (n, a)) in v.iter().enumerate() { for (m, b) in &v[i + 1..] { near.push((a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f32>() / 40.0, *n, *m)); } }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("the most alike of what goes on: {:?}", &near[..10]);
    for w in &of {
        println!("{w}: {:?}", near.iter().filter(|q| q.1 == w || q.2 == w).take(5).collect::<Vec<_>>());
        let s = made(&format!("arm.on.mill.{w}"), 1);
        println!("   {:.1} s, at most {}, of it a voice's height {:.2}", s.len() as f32 / RATE, s.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0), share(&s, 800.0, 3900.0));
        // (where it comes round again: no step, no hole, no hump)
        let l = s.len();
        let at = |i: usize| s[i % l] as f32;
        let bend = |i: usize| (at(i + 2) - 2.0 * at(i + 1) + at(i)).abs();
        let most = (0..l - 2).map(bend).fold(0.0f32, f32::max);
        let here = bend(l - 2).max(bend(l - 1));
        let w = 640;
        let loud = |a: usize| ((0..w).map(|i| at(a + i).powi(2)).sum::<f32>() / w as f32).sqrt();
        let all: Vec<f32> = (0..l / 160).map(|k| loud(k * 160)).collect();
        let (lo, hi) = all.iter().fold((f32::MAX, 0.0f32), |b, x| (b.0.min(*x), b.1.max(*x)));
        let q = loud(l - w / 2);
        println!("   the seam: {} ({here:.0} of {most:.0}; {q:.0} between {lo:.0} and {hi:.0})", if here <= most * 1.25 + 2.0 && q >= lo * 0.7 - 1.0 && q <= hi * 1.2 + 1.0 { "none" } else { "ONE HEARS IT" });
    }
    let _ = ONCE;
}
