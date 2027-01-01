//! Saltmarch. It is all turned toward the water like an audience. Along the edge the quay, and every street behind it a little higher and as far from the water everywhere, as if it had been left there by a tide;
//! and between them stairs, for whoever is late. Piers straight out. What smells is at one end and the captains are at the other, up the hill, where they can see what is coming.

use super::deal::{free, wall};
use super::pen::*;
use super::*;
use crate::civ::arch::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub struct Salt;

const QUAYSIDE: Row = wall(&[(TOWNHOUSE, 3), (ROW_HOUSE, 2), (LODGING, 2)], (7, 12), (10, 14), (2, 4), 44);
const STEPS: Row = wall(&[(ROW_HOUSE, 5), (TOWNHOUSE, 2)], (6, 9), (8, 12), (2, 3), 12);
const COVE: Row = free(&[(COTTAGE, 4), (ROW_HOUSE, 2), (TOWNHOUSE, 1)], (8, 11), (11, 14), 3, 1, (0, 0));
const CAPTAINS: Row = free(&[(VILLA, 3), (TOWNHOUSE, 3), (MANSION, 1)], (13, 18), (16, 21), 5, 4, (0, 0));
const BILGE: Row = wall(&[(SHACK, 3), (ROW_HOUSE, 2), (LODGING, 1)], (6, 8), (7, 10), (0, 0), 12);

impl Scheme for Salt {
    fn ways(&self, big: bool) -> [Way; 4] {
        if big { [way(3.6, 1.8, 40.0), way(2.5, 1.1, 30.0), way(1.8, 0.6, 18.0), way(1.3, 0.0, 12.0)] } else { [way(2.5, 0.8, 30.0), way(2.0, 0.4, 20.0), way(1.5, 0.0, 12.0), way(1.2, 0.0, 9.0)] }
    }
    fn kerb(&self) -> dress::Kerb {
        dress::Kerb { lamps: [16.0, 22.0, 30.0, 0.0], things: 10.0, ..Default::default() }
    }
    fn grain(&self, d: &Draft, q: Quarter, _far: f32) -> Grain {
        let (w, h) = match q { Quarter::Heart | Quarter::Market => (38.0, 40.0), Quarter::Slum | Quarter::Night => (30.0, 30.0), Quarter::Villas => (58.0, 54.0), Quarter::Works | Quarter::Harbour => (50.0, 48.0), Quarter::Edge => (68.0, 64.0), _ => (40.0, 44.0) };
        Grain { w, d: h, way: d.way(if matches!(q, Quarter::Slum | Quarter::Night) { 4 } else { 3 }), bend: 1.4, shake: 0.14 }
    }
    fn row(&self, d: &Draft, s: &Side, q: Quarter, _tier: f32) -> Row {
        if !d.big() { return if s.water { STEPS.shops(20) } else { COVE } }
        match q {
            _ if s.water || s.square => QUAYSIDE,
            Quarter::Villas => CAPTAINS,
            Quarter::Slum => BILGE,
            Quarter::Edge => COVE,
            Quarter::Heart | Quarter::Market | Quarter::Harbour => if s.rank <= 2 { QUAYSIDE } else { STEPS },
            _ => if s.far > 0.72 { COVE } else { STEPS },
        }
    }
    fn bones(&self, d: &mut Draft) {
        harbour(d)
    }
}

fn harbour(d: &mut Draft) {
    let (capital, big, village) = (d.capital(), d.big(), d.kind() == Kind::Village);
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let rad = d.rad;
    let sea = d.water();
    let (r1, r2) = if capital { (36.0, 25.0) } else if big { (22.0, 16.0) } else { (12.0, 11.0) };
    d.call(true);
    d.square(m, r1 + 2.0, |x, z| (x / r1).powi(4) + (z / r2).powi(4) <= 1.0);
    let o = d.order_of(if big { MONUMENT } else { WELLHOUSE }, 2.0, m);
    let (w, q) = if big { crate::civ::plan::footprint(&o) } else { (9, 9) };
    let y = d.high(m) as i32;
    d.take(&o, crate::civ::canvas::Stand { x: m.0 as i32 - w / 2, y, z: m.1 as i32 - q / 2, rot: 2, w, d: q }, true);
    d.great(m, (r1, r2));
    let Some((a, _)) = sea else { return inland(d) };
    let Some(shore) = d.bank(m, a, rad * 1.1).or_else(|| (1..9).flat_map(|k| [a + k as f32 * 0.14, a - k as f32 * 0.14]).find_map(|a| d.bank(m, a, rad * 1.1))) else { return inland(d) };
    // ---- the quay, and behind it street after street, all as far from the water as it is along the whole of their length
    let field = d.distance(|i| d.p.t.wet.at(i));
    let back = d.angle(shore) + PI;
    let mut lines: Vec<Vec<P>> = vec![];
    let steps: &[f32] = if capital { &[9.0, 74.0, 142.0, 212.0, 284.0, 360.0, 440.0, 524.0] } else if big { &[8.0, 68.0, 130.0, 196.0, 264.0] } else { &[7.0, 58.0, 112.0] };
    for (k, far) in steps.iter().copied().enumerate() {
        let line = d.level(&field, out(shore, back, far), far, 0.94);
        if line.len() < 7 { continue }
        d.call(k < 2);
        let v: Vec<P> = line.iter().copied().step_by(3).chain(line.last().copied()).collect();
        d.bend(&v, if k == 0 { Way { rank: 1, ..w1 } } else if k == 2 || k == 5 { w2 } else if k == 1 { Way { rank: 2, ..w2 } } else { w3 });
        lines.push(v);
    }
    // ---- down to it, straight, from wherever one is
    d.call(true);
    d.stray(shore, m, 0.0, w1);
    for s in [-1.0f32, 1.0] { d.nameless(); let t = back + s * 0.0; d.lay(m, out(m, t, rad * 0.9), w2); if s < 0.0 { break } }
    if let Some(quay) = lines.first().cloned() {
        let far: f32 = quay.windows(2).map(|q| apart(q[0], q[1])).sum();
        let gap = if capital { 78.0 } else if big { 68.0 } else { 58.0 };
        let n = (far / gap).floor().max(1.0) as i32;
        let along = |t: f32| { let mut left = t; for q in quay.windows(2) { let l = apart(q[0], q[1]); if left <= l { return mix(q[0], q[1], left / l.max(0.1)); } left -= l; } quay[quay.len() - 1] };
        for k in 0..=n {
            let p = along(far * (k as f32 + 0.5) / (n + 1) as f32);
            d.call(false);
            // (up the slope: away from the water, a few steps at a time)
            let mut line = vec![p];
            let mut q = p;
            for _ in 0..if village { 12 } else if capital { 60 } else { 32 } {
                let Some(i) = d.cell(q) else { break };
                let nn = d.p.t.n as usize;
                if i < nn * 4 || i + nn * 4 >= field.len() { break }
                let g = (field[i + 3] - field[i - 3], field[i + nn * 3] - field[i - nn * 3]);
                let l = g.0.hypot(g.1);
                if l < 0.6 { break }
                q = (q.0 + g.0 / l * 9.0, q.1 + g.1 / l * 9.0);
                if apart(q, m) > d.reach(d.angle(q)) * 0.93 { break }
                line.push(q);
            }
            if line.len() > 2 { d.bend(&line, if k % 3 == 1 { w3 } else { d.way(4) }); }
        }
        // ---- and straight out
        let piers = if capital { 9 } else if big { 5 } else if village { 3 } else { 2 };
        for k in 0..piers {
            let p = along(far * (k as f32 + 0.5) / piers as f32);
            let Some(i) = d.cell(p) else { continue };
            let nn = d.p.t.n as usize;
            if i < nn * 4 || i + nn * 4 >= field.len() { continue }
            let g = (field[i + 3] - field[i - 3], field[i + nn * 3] - field[i - nn * 3]);
            let t = upright((-g.1).atan2(-g.0));
            let long = if k == piers / 2 { 1.5 } else { 1.0 } * if capital { 78.0 } else if big { 54.0 } else { 32.0 };
            d.call(false);
            if let Some(e) = d.pier(p, t, long, if capital { 3.4 } else if big { 2.8 } else { 1.9 }) {
                // (at its end it has a head, where a boat can lie across)
                if big { let (ux, uz) = (t.cos(), t.sin()); let w = 15.0; d.nameless(); d.head((e.0 - uz * w, e.1 + ux * w), (e.0 + uz * w, e.1 - ux * w), 2.0); }
            }
        }
    }
    for g in d.gates.clone() { d.nameless(); if let Some((p, q)) = d.nearest(out(g, d.angle(g) + PI, 22.0), 2) { if q > 1.0 { d.stray(g, p, 3.0, w1); } } }
    if capital { d.p.by_water(LIGHTHOUSE, false, true); d.sync(); }
    if big { let g = 17.0 * d.k().min(2.0); if let Some(c) = d.room(rad * 0.3, rad * 0.75, g * 2.0 + 6.0, g * 2.0 + 6.0, |p| d.high(p) * 0.3) { d.garden(c, g + 3.0, Garden::Graves, |x, z| x.abs().max(z.abs()) < g); d.nameless(); d.ring(c, |_| g * 1.18, w3); } }
}
/// A port that the water has left, or never came to: the same streets, and nothing to look at.
fn inland(d: &mut Draft) {
    let (w1, w2, w3) = (d.way(1), d.way(2), d.way(3));
    let m = d.m;
    let a = d.axis();
    d.call(true);
    d.stray(out(m, a, d.rad * 0.95), m, 4.0, w1);
    d.stray(m, out(m, a + PI, d.rad * 0.95), 4.0, w1);
    for g in d.gates.clone() { d.nameless(); d.stray(g, m, 5.0, w1); }
    d.call(false);
    d.stray(out(m, a + FRAC_PI_2, d.rad * 0.85), out(m, a - FRAC_PI_2, d.rad * 0.85), 4.0, w2);
    if d.kind() != Kind::Hamlet { for r in [0.3f32, 0.56, 0.8] { d.call(false); let far = d.rad * r; d.ring(m, |_| far, if r < 0.5 { w2 } else { w3 }); if !d.big() && r > 0.5 { break } } }
}
