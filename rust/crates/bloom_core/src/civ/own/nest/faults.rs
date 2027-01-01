//! What is wrong with a nest as it is drawn: every place on the way through it where nobody can stand, every way that nobody can walk, whatever hits a wall that hangs on the rail, and whoever would be kept in the rock.
//! There has to be nothing of the kind (`tests.rs`); while somebody is still at the drawing there is, and `cargo run --profile quick -p bloom_core --example nest` says what.

use super::*;
use crate::civ::canvas::Canvas;
use crate::civ::plan::{self, Order};
use glam::Affine3A;

pub fn order(seed: u64) -> Order {
    Order { arch: NEST, culture: crate::civ::style::HUSK, tier: 2, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 }
}
pub fn drawn(seed: u64) -> Canvas {
    plan::build(&order(seed)).c
}
fn at(c: &Canvas, q: Vec3) -> State {
    c.get(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32)
}
fn called(s: State) -> &'static str {
    BLOCKS.get(id(s) as usize).map_or("what the house keeps free", |b| b.name)
}
/// Something under the feet, and room for whoever is two metres tall.
pub fn stands(c: &Canvas, q: Vec3) -> bool {
    let up = q.y - q.y.floor() > 0.3;
    let below = at(c, q - Vec3::Y * 0.05);
    // (half a block up one stands in the cell that the half block lies in)
    let foot = if up { below != AIR } else { c.is_solid(q.x.floor() as i32, (q.y - 0.05).floor() as i32, q.z.floor() as i32) || !passable(below) };
    let from = if up { 1.0 } else { 0.1 };
    foot && [from, 1.4, 1.85].iter().all(|h| { let s = at(c, q + Vec3::Y * *h); s == AIR || s == KEEP && q.y >= 0.0 || passable(s) })
}

/// Places one goes by that nobody can stand in.
pub fn standing(c: &Canvas) -> Vec<String> {
    let n = walk::net();
    // (on a stair one stands on a step)
    n.at.iter().filter(|q| q.z >= 0.0 && !stands(c, **q) && !(walk::on_a_stair(**q) && [-0.5f32, 0.5, 1.0, -1.0].iter().any(|d| stands(c, **q + Vec3::Y * *d)))).map(|q| format!("nobody can stand at {q}: {:?}", (-1..=2).map(|k| called(at(c, *q + Vec3::Y * k as f32))).collect::<Vec<_>>())).collect()
}
/// Ways between two of them with a wall across, or without a floor.
pub fn walking(c: &Canvas) -> Vec<String> {
    let n = walk::net();
    let mut bad = vec![];
    for (i, v) in n.to.iter().enumerate() { for (j, _) in v {
        let (a, b) = (n.at[i], n.at[*j as usize]);
        if (*j as usize) < i || a.z < 0.0 || b.z < 0.0 { continue }
        if walk::runs_into(a, b) { bad.push(format!("from {a} to {b} something stands in the way")); }
        let steps = (a.distance(b) / 0.4).ceil() as i32;
        let mut y = a.y;
        for k in 0..=steps {
            let q = a.lerp(b, k as f32 / steps as f32);
            // (up a step, or down two halves)
            let Some(h) = [0.0f32, 0.5, 1.0, -0.5, -1.0, -1.5].into_iter().map(|d| (y * 2.0).round() * 0.5 + d).find(|h| stands(c, Vec3::new(q.x, *h, q.z))) else {
                bad.push(format!("from {a} to {b} one comes no farther than {} {:.1} {}: {:?}", q.x, y, q.z, (-1..=2).map(|k| called(at(c, Vec3::new(q.x, y + k as f32 + 0.01, q.z)))).collect::<Vec<_>>()));
                break;
            };
            y = h;
        }
        if bad.is_empty() && (y - b.y).abs() > 1.6 { bad.push(format!("from {a} to {b} one comes out at {y}")); }
    } }
    bad
}
/// Where something on the rail goes through a wall.
pub fn hanging(c: &Canvas) -> Vec<String> {
    let l = plan();
    let mut hit = vec![];
    for k in 0..(l.long / 0.5) as i32 {
        let (p, way) = l.along(k as f32 * 0.5);
        let side = Vec3::new(way.z, 0.0, -way.x);
        for s in [-0.45f32, 0.0, 0.45] { for down in [0.35f32, 1.2, 2.2, 3.0] {
            let q = p + side * s - Vec3::Y * down;
            let b = at(c, q);
            if b != AIR && !passable(b) { hit.push(format!("on the rail, at {q}: {}", called(b))); }
        } }
    }
    for i in 0..2 { for k in 0..(l.loops[i].1 / 0.5) as i32 {
        let (p, way) = l.along_the_loop(i, k as f32 * 0.5);
        let side = Vec3::new(way.z, 0.0, -way.x).normalize_or(Vec3::X);
        for s in [-0.4f32, 0.0, 0.4] { for down in [0.3f32, 1.0, 1.6] { let q = p + side * s - Vec3::Y * down; let b = at(c, q); if b != AIR && !passable(b) { hit.push(format!("on the loop of parts {i}, at {q}: {}", called(b))); } } }
    } }
    hit
}
/// Who would be kept in the rock; and machines that would stand in it.
pub fn kept(c: &Canvas) -> Vec<String> {
    let l = plan();
    let mut bad = vec![];
    for (f, v) in &l.seats { for s in v {
        if matches!(f, Form::Leaved | Form::Cubed) { continue }
        let q = Vec3::from(s.translation);
        let b = at(c, q + Vec3::Y * 0.4);
        if b != AIR && !(b == KEEP && q.y > 0.0) && !passable(b) { bad.push(format!("{} at {q}: {}", f.name(), called(b))); }
    } }
    for s in &l.works { let b = at(c, s.at + Vec3::Y * 0.1); if b != AIR { bad.push(format!("the {} at {}: {}", s.what.name(), s.at, called(b))); } if !stands(c, s.cradle) { bad.push(format!("nothing can be fetched from the {} at {}: {}", s.what.name(), s.cradle, called(at(c, s.cradle)))); } if !stands(c, s.hand) { bad.push(format!("nobody can stand at the {} at {}: {}", s.what.name(), s.hand, called(at(c, s.hand)))); } }
    // (and where the rail goes by them has to be where they reach)
    for s in &l.works { let Some(h) = s.hook else { continue }; let (p, q) = (l.along(h).0 - Vec3::Y * HANGS, s.room().transform_point3(bloom_mill::nest::score::hook(s.what))); if p.distance(q) > 0.45 { bad.push(format!("the {} reaches for {q}, and the rail goes by at {p}", s.what.name())); } }
    for (p, _) in &l.posts { if !stands(c, *p) { bad.push(format!("nobody can stand on guard at {p}: {:?}", (-1..=2).map(|k| called(at(c, *p + Vec3::Y * k as f32))).collect::<Vec<_>>())); } }
    for (p, _) in &l.idols { let b = at(c, *p + Vec3::Y * 0.1); if b != AIR { bad.push(format!("a carved one at {p}: {}", called(b))); } }
    bad
}
/// Where whoever carries something, is led, or is carried comes to a wall, to a place without a floor, or walks into something that stands there: what those under a helmet go, from the cages to the scales and on to the table, and
/// the bearers from every machine to wherever its people are put.
pub fn carrying(c: &Canvas) -> Vec<String> {
    use crate::life::nest::{clock::before, ground::still, toil};
    let l = plan();
    let mut v = toil::ways();
    let front = |w: Works| l.stand(w).map_or(Vec3::ZERO, |s| s.room().transform_point3(Vec3::new(0.0, 0.0, if w == Works::Table { -2.8 } else { -2.6 })));
    v.extend((0..l.seats(Form::Caged).len() as u16).map(|n| (before(Form::Caged, n), front(Works::Count))));
    v.push((front(Works::Count), front(Works::Table)));
    for f in Form::ALL { if matches!(f, Form::Caged | Form::Celled) { continue }
        let at = |w: Works| l.stand(w).map(|s| s.cradle);
        for n in 0..l.seats(f).len() as u16 { let p = before(f, n); for q in [Works::of(f).and_then(at), at(Works::Undo)].into_iter().flatten() { v.push((q, p)); } }
    }
    for w in Works::ALL { for to in [Works::Hang, Works::Undo] { if let (Some(a), Some(b)) = (l.stand(w), l.stand(to)) { if w != to { v.push((a.cradle, b.cradle)); } } } }
    // (what furniture there is, each in its own room)
    let things: Vec<(Affine3A, [f32; 3], &'static str)> = c.props.iter().filter_map(|q| { let d = &crate::world::props::DEFS[q.kind as usize]; d.solid.then(|| (Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(q.yaw), Vec3::from(q.pos)).inverse(), d.size.map(|s| s / 32.0), d.name)) }).collect();
    let mut bad = vec![];
    for (a, b) in v {
        let steps = (walk::far(a, b) / 0.4).ceil().max(1.0) as i32;
        let mut y = a.y;
        for k in 0..=steps {
            let q = walk::on_the_way(a, b, k as f32 / steps as f32);
            let Some(h) = [0.0f32, 0.5, 1.0, -0.5, -1.0, -1.5].into_iter().map(|d| (y * 2.0).round() * 0.5 + d).find(|h| stands(c, Vec3::new(q.x, *h, q.z))) else { bad.push(format!("from {a} to {b} one comes no farther than {q}: {:?}", (-1..=2).map(|k| called(at(c, Vec3::new(q.x, y + k as f32 + 0.01, q.z)))).collect::<Vec<_>>())); break };
            y = h;
            // (whoever stands at something has it before them)
            let m = 0.12;
            let own = |s: &[f32; 6], p: Vec3| p.x > s[0] - 0.35 && p.x < s[3] + 0.35 && p.z > s[2] - 0.35 && p.z < s[5] + 0.35;
            if let Some(s) = still().iter().find(|s| q.x > s[0] - m && q.x < s[3] + m && q.z > s[2] - m && q.z < s[5] + m && q.y + 1.6 > s[1] && q.y + 0.4 < s[4] && !own(s, a) && !own(s, b)) { bad.push(format!("from {a} to {b} one walks into {s:?} at {q}")); break }
            let within = |t: &(Affine3A, [f32; 3], &str), p: Vec3, m: f32| { let l = t.0.transform_point3(p); l.x.abs() < t.1[0] * 0.5 + m && l.z.abs() < t.1[2] * 0.5 + m && l.y + 1.6 > 0.0 && l.y + 0.4 < t.1[1] };
            if let Some(t) = things.iter().find(|t| within(t, q, 0.10) && !within(t, a, 0.40) && !within(t, b, 0.40)) { bad.push(format!("from {a} to {b} one walks into a {} at {q}", t.2)); break }
        }
    }
    bad.sort();
    bad.dedup();
    bad
}
pub fn all(seed: u64) -> Vec<String> {
    let c = drawn(seed);
    [standing(&c), walking(&c), hanging(&c), kept(&c), carrying(&c)].concat()
}
