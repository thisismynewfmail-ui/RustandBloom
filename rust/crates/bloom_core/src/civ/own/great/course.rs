//! Everything that is in a great house, each thing where it is: [`lay`] gives it out in the same shape in which one gets a town works (`civ/own/mill/course.rs`, [`Layout`]). So whoever moves people along the ways, draws them, or walks
//! about in there asks the same questions of all four houses.

use super::numbers::{self, place};
use super::rails;
use crate::civ::own::mill::course::{Course, Layout, Machine};
use crate::civ::own::mill::numbers::stands;
use bloom_mill::flow::{End, Kind};
use bloom_mill::plan;
use bloom_mill::station;
use glam::{Affine3A, Vec3};

/// One of the two great houses, with every machine in its box and every way from one to the next.
pub fn lay(n: u8) -> Layout {
    let machines: Vec<Machine> = plan::posts(n).iter().map(|p| {
        let s = place(n, p.id).unwrap_or_else(|| panic!("nobody has said where {} stands", p.id));
        let at = stands((numbers::WIDE - s.a, s.b), s.y, s.dir);
        let spec = numbers::spec(n, p.id, p.long);
        let places = match station::by_id(p.make) {
            Some(m) => m.bones(&spec).sockets.iter().map(|s| (s.name.clone(), at.transform_point3(s.at), at.transform_vector3(s.way).normalize_or_zero())).collect(),
            None => vec![],
        };
        // (the desk stands beside it, before the pier, as everywhere)
        let desk = at * Affine3A::from_translation(Vec3::new(-2.7, 0.0, -2.7));
        Machine { id: p.id, make: p.make, floor: p.floor, bay: p.bay, at, dir: s.dir, spec, places, desk }
    }).collect();
    let g = plan::graph(n, &|_| None);
    let all = rails::written(n);
    let ways = g.ways.iter().map(|w| {
        let door = |e: End, name: &str| match e { End::At(s) => mouth(&machines[s as usize], name), End::Node(_) => None };
        let track = rails::lies(w, &all[w.id.as_str()], door(w.from, w.off), door(w.to, w.into));
        // (iron is poured, and nobody draws the beams of the runways twice)
        let drawn = !matches!(w.id.as_str(), "pour.a" | "pour.b" | "fill.a" | "fill.b" | "tap.a" | "tap.b" | "thread");
        Course { id: w.id.clone(), kind: if w.kind == Kind::Drop { Kind::Rail } else { w.kind }, floor: w.floor, track, drawn }
    }).collect();
    Layout { house: n, machines, ways, racks: vec![], pegs: vec![], cubes: vec![] }
}

/// Where a machine has such a mouth, if it says so for good. (A plinth says of its doors only that it has some; and the ladles and the magnet are now here and now there.)
fn mouth<'a>(m: &'a Machine, name: &str) -> Option<(Vec3, &'a Affine3A)> {
    if matches!(m.make, "ladle" | "magnet") || !station::ALL.iter().any(|k| k.id == m.make) { return None; }
    m.place(name).map(|p| (p.0, &m.at))
}

#[cfg(test)]
mod tests {
    use super::super::numbers::{riders, solids, Solid};
    use super::*;
    use bloom_mill::flow::{Car, Graph, Stretch};
    use bloom_mill::gears::{along, Gang};
    use bloom_mill::plan_great::{KUROGANE, MERIDIAN};
    use rustc_hash::{FxHashMap, FxHashSet};

    /// How much room something needs that goes along a way: half as wide, up, down. A frame with its tray; a table for two; a head in a cup; and so on.
    fn needs(w: &Stretch) -> [f32; 3] {
        match (w.car, w.kind, w.id.as_str()) {
            (Car::Frame, ..) => [0.80, 0.55, 3.10],
            (Car::Table, ..) => [0.90, 0.55, 3.05],
            (Car::Both, ..) => [0.90, 0.55, 3.10],
            (Car::Cup, ..) => [0.38, 0.95, 0.30],
            (_, _, "row.belt") => [0.42, 0.60, 0.30],
            (_, _, "slag" | "slag.up") => [0.45, 0.65, 0.35],
            (_, _, "trunks") => [0.50, 0.95, 0.35],
            (_, _, "pour.a" | "pour.b" | "fill.a" | "fill.b" | "tap.a" | "tap.b" | "thread") => [0.25, 0.25, 0.25],
            (_, Kind::Belt, _) => [0.45, 0.65, 0.35],
            (_, Kind::Chute, _) => [0.45, 0.45, 0.45],
            (_, Kind::Lift, _) => [0.70, 1.30, 0.35],
            (_, Kind::Line, _) => [0.33, 0.30, 1.15],
            (_, Kind::Wire, _) => [0.35, 0.35, 0.75],
            (_, Kind::Plate, _) => [0.48, 2.35, 0.10],
            _ => [0.25, 0.25, 0.25],
        }
    }
    /// People and tables: those do not go through a wall because somebody has cut a hole in it.
    fn hard(w: &Stretch) -> bool {
        w.car != Car::Any && w.car != Car::Cup || w.kind == Kind::Plate
    }
    type Bar = [Vec3; 2];
    fn about(p: Vec3, [w, u, d]: [f32; 3]) -> Bar {
        [p - Vec3::new(w, d, w), p + Vec3::new(w, u, w)]
    }
    fn meet(a: &Bar, b: &Bar, by: f32) -> bool {
        (0..3).all(|k| a[0][k] + by < b[1][k] && b[0][k] + by < a[1][k])
    }
    fn samples(v: &[Vec3]) -> Vec<Vec3> {
        let mut out = vec![];
        for p in v.windows(2) { let n = (p[0].distance(p[1]) / 0.3).floor().max(1.0) as i32; out.extend((0..n).map(|i| p[0].lerp(p[1], i as f32 / n as f32))); }
        out.extend(v.last());
        out
    }
    /// The box a machine takes up: as wide, deep and high as it says that it is.
    fn body(m: &Machine) -> Option<Bar> {
        // (the ladles and the magnet are drawn where they go, and those on rails of their own are looked at as they ride)
        if matches!(m.make, "ladle" | "magnet" | "matron" | "tailor" | "tuner" | "regulator" | "points" | "") { return None; }
        let [w, d, h] = station::by_id(m.make)?.room;
        // (what was drawn for the great houses: the copyist has a stage there)
        let [w, d, h] = if m.make == "copyist" { [7.4, 5.4, 5.9] } else if m.id == "proof.a" { [13.4, 5.6, 5.8] } else { [w, d, h] };
        let (a, b) = (m.at.transform_point3(Vec3::new(-w * 0.5, 0.0, -d * 0.5)), m.at.transform_point3(Vec3::new(w * 0.5, h, d * 0.5)));
        Some([a.min(b), a.max(b)])
    }
    /// What may touch, and why. A machine and what it is built into; the beginning of its name on either side.
    const OWN: &[(&str, &str)] = &[("old", "the old lady, over the fires"), ("usher.a", "Knife Edge, deck"), ("control", "cabin"), ("control", "leg"), ("furnace.", "flue"), ("press.", "L-"), ("press.", "R-")];
    /// A way that goes past a machine and into it: the belt behind the row, the washing line.
    const MOUTH: &[(&str, &str)] = &[("row.belt", "magpie"), ("row.belt", "rattle"), ("row.belt", "locks"), ("washing", "scullery.b")];
    /// And ways through the air in which something else goes now and then: iron is poured only when the ladle stands there, and nobody goes to the Tongue while it swings.
    const SWEEP: &[(&str, &str)] = &[
        ("fill.a", "ladle a goes here"), ("fill.b", "ladle a goes here"), ("fill.b", "ladle b goes here"), ("pour.a", "ladle b goes here"), ("pour.b", "ladle b goes here"), ("tap.a", "ladle b goes here"), ("tap.b", "ladle b goes here"),
        ("thread", "ladle a goes here"), ("thread", "the magnet goes here"), ("tongue.on", "the tongue"), ("tongue.off", "the tongue"),
    ];
    /// What is nearer than that is measured too finely.
    const HAIR: f32 = 0.035;
    /// So near to where two ways part or meet they may touch.
    const NEAR: f32 = 3.4;

    /// Nothing that hangs, rides, stands or carries goes through anything else, in either house.
    #[test]
    fn nothing_runs_into_anything() {
        for n in [MERIDIAN, KUROGANE] {
            let g = plan::graph(n, &|_| None);
            let bad = runs_into(n, &g, &lay(n));
            assert!(bad.is_empty(), "house {n}: {} things run into others: {:#?}", bad.len(), &bad[..bad.len().min(40)]);
        }
    }
    fn runs_into(n: u8, g: &Graph, l: &Layout) -> Vec<String> {
        let mut bad = vec![];
        let q = g.gears.as_deref().expect("a great house");
        let solid: Vec<(Solid, Bar)> = solids(n).into_iter().map(|s| { let b = [s.lo, s.hi]; (s, b) }).collect();
        let bodies: Vec<(&str, Bar)> = l.machines.iter().filter_map(|m| Some((m.id, body(m)?))).collect();
        for (i, (a, x)) in bodies.iter().enumerate() {
            for (b, y) in &bodies[..i] { if meet(x, y, HAIR) { bad.push(format!("{a} stands in {b}")); } }
            for (s, y) in &solid { if meet(x, y, HAIR) && !OWN.iter().any(|(m, o)| a.starts_with(m) && s.id.starts_with(o)) { bad.push(format!("{a} stands in \"{}\"", s.id)); } }
        }
        let points: Vec<Vec<Vec3>> = g.ways.iter().map(|w| samples(&rails::written(n)[w.id.as_str()])).collect();
        for r in riders(n) {
            for p in samples(&r.points) {
                let b = about(p, [r.wide, r.up, r.down]);
                for (m, x) in &bodies { if meet(&b, x, HAIR) { bad.push(format!("{} rides into {m}", r.id)); } }
                for (s, x) in solid.iter().filter(|s| !s.0.soft) { if meet(&b, x, HAIR) { bad.push(format!("{} rides into \"{}\"", r.id, s.id)); } }
                for (w, v) in g.ways.iter().zip(&points) { if v.iter().any(|o| (*o - p).abs().max_element() < 5.0 && meet(&b, &about(*o, needs(w)), HAIR)) { bad.push(format!("{} rides into {}", r.id, w.id)); } }
            }
        }
        // ---- ways against machines, and against what carries
        for (w, v) in g.ways.iter().zip(&points) {
            let own = |e: End| match e { End::At(s) => g.posts[s as usize].id, End::Node(_) => "" };
            let mut seen: FxHashSet<&str> = FxHashSet::default();
            for p in v {
                let b = about(*p, needs(w));
                for (m, x) in &bodies { if *m != own(w.from) && *m != own(w.to) && !MOUTH.contains(&(w.id.as_str(), *m)) && meet(&b, x, HAIR) && seen.insert(m) { bad.push(format!("{} goes through {m} at {p:.1}", w.id)); } }
                for (s, x) in &solid {
                    if (s.soft || s.id.contains(" pier ")) && !hard(w) { continue; }
                    // (doors a metre wide, one behind the other: whoever stands on a plate goes through all of them)
                    if w.kind == Kind::Plate && (s.id.contains(" pier ") || s.id.contains("back wall")) { continue; }
                    if SWEEP.contains(&(w.id.as_str(), s.id.as_str())) || !meet(&b, x, HAIR) || !seen.insert(&s.id) { continue; }
                    bad.push(format!("{} goes through \"{}\" at {p:.1}", w.id, s.id));
                }
            }
        }
        // ---- ways against ways; where two part or meet they may touch
        let mut cells: FxHashMap<[i32; 3], Vec<(usize, Vec3)>> = FxHashMap::default();
        let cell = |p: Vec3| [(p.x / 2.5).floor() as i32, (p.y / 4.0).floor() as i32, (p.z / 2.5).floor() as i32];
        for (i, v) in points.iter().enumerate() { for p in v { cells.entry(cell(*p)).or_default().push((i, *p)); } }
        // (which ring goes past each of the places at which a way begins or ends)
        let ring = |t: usize| q.rings.iter().position(|r| r.ways.contains(&(t as u16))).or(q.wheels.iter().position(|r| r.ways.contains(&(t as u16))).map(|k| 10 + k));
        let at: FxHashMap<End, Vec<usize>> = g.ways.iter().enumerate().fold(FxHashMap::default(), |mut m: FxHashMap<End, Vec<usize>>, (i, w)| { if let Some(r) = ring(i) { m.entry(w.from).or_default().push(r); m.entry(w.to).or_default().push(r); } m });
        let rings = |i: usize| -> Vec<usize> { [g.ways[i].from, g.ways[i].to].iter().filter_map(|e| at.get(e)).flatten().copied().collect() };
        // (whatever goes with a wall is shut off from what goes through its gates)
        let gated = |a: usize, b: usize| q.gangs.iter().any(|x| x.ways.contains(&(a as u16)) && x.gates.iter().any(|n| g.ways[b].from == End::Node(*n) || g.ways[b].to == End::Node(*n)));
        let mut seen: FxHashSet<(usize, usize)> = FxHashSet::default();
        for (c, v) in &cells {
            let near: Vec<&(usize, Vec3)> = (-1..=1).flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| [x, y, z]))).filter_map(|d| cells.get(&[c[0] + d[0], c[1] + d[1], c[2] + d[2]])).flatten().collect();
            for (i, p) in v {
                let (a, x) = (&g.ways[*i], about(*p, needs(&g.ways[*i])));
                for (j, o) in near.iter().filter(|o| o.0 < *i) {
                    if (p.x - o.x).abs() > 2.0 || (p.z - o.z).abs() > 2.0 || seen.contains(&(*i, *j)) { continue; }
                    let b = &g.ways[*j];
                    if q.goes_with(*i as u16).is_some() && q.goes_with(*j as u16).is_some() || gated(*i, *j) || gated(*j, *i) { continue; }
                    if !meet(&x, &about(*o, needs(b)), HAIR) { continue; }
                    let [e, f] = [*i, *j].map(|k| { let v = &points[k]; [v[0], v[v.len() - 1]] });
                    let shares = [a.from, a.to].iter().any(|e| *e == b.from || *e == b.to);
                    let close = |c: Vec3, r: f32| c.distance(*p).min(c.distance(*o)) < r;
                    let mut fine = shares && e.iter().chain(&f).any(|c| close(*c, NEAR));
                    // (they lie one behind the other in the same track)
                    fine |= e.iter().any(|c| f.iter().any(|d| c.distance(*d) < 1.6 && c.distance(*p).min(d.distance(*o)) < NEAR));
                    // (both belong to one ring, or part from it or join it there)
                    if !fine && rings(*i).iter().any(|r| rings(*j).contains(r)) { fine = ring(*i).is_some() && ring(*i) == ring(*j) || e.iter().any(|c| f.iter().any(|d| c.distance(*d) < 3.0 && c.distance(*p) < NEAR && d.distance(*o) < NEAR)); }
                    if fine { continue; }
                    seen.insert((*i, *j));
                    bad.push(format!("{} and {} touch at {p:.1}", a.id, b.id));
                }
            }
        }
        bad.sort();
        bad.dedup();
        bad
    }
    /// In a stroke everybody on both walls goes on at once, and nobody touches anybody; at every eighth of a beat.
    #[test]
    fn nobody_touches_anybody_in_a_stroke() {
        for n in [MERIDIAN, KUROGANE] {
            let g = plan::graph(n, &|_| None);
            let q = g.gears.as_deref().expect("a great house");
            let all: Vec<(&Stretch, Vec<Vec3>, &Gang)> = q.gangs.iter().flat_map(|a| a.ways.iter().map(move |t| (a, t))).map(|(a, t)| { let w = &g.ways[*t as usize]; (w, rails::written(n)[w.id.as_str()].clone(), a) }).collect();
            let mut bad: FxHashSet<(String, String)> = FxHashSet::default();
            for k in 0..=24 * 8 {
                let p: Vec<Vec3> = all.iter().map(|(w, v, a)| on(v, along(w, k as f64 / 8.0 - a.after() as f64, a.road) as f32 / 1e6)).collect();
                for i in 0..p.len() { for j in 0..i {
                    let (a, b) = (all[i].0, all[j].0);
                    // (whoever comes after somebody in the same row stands where they have stood)
                    if (p[i] - p[j]).abs().max_element() > 4.0 || a.from == b.to || b.from == a.to { continue; }
                    if meet(&about(p[i], needs(a)), &about(p[j], needs(b)), 0.02) { bad.insert((a.id.clone(), b.id.clone())); }
                } }
            }
            assert!(bad.is_empty(), "house {n}: {bad:?}");
        }
    }
    fn on(v: &[Vec3], mut s: f32) -> Vec3 {
        for p in v.windows(2) { let l = p[0].distance(p[1]); if s <= l { return p[0].lerp(p[1], s / l.max(1e-4)); } s -= l; }
        v[v.len() - 1]
    }
    /// Every machine stands in the house, and every way begins and ends where its machines have their mouths.
    #[test]
    fn everything_has_its_place() {
        for n in [MERIDIAN, KUROGANE] {
            let (g, l) = (plan::graph(n, &|_| None), lay(n));
            assert_eq!((l.machines.len(), l.ways.len()), (g.posts.len(), g.ways.len()));
            for m in &l.machines { let p: Vec3 = m.at.translation.into(); assert!((0.0..=numbers::WIDE).contains(&p.x) && (0.0..=numbers::WIDE).contains(&p.z), "{} stands at {p}", m.id); }
            let mut off = vec![];
            for (w, c) in g.ways.iter().zip(&l.ways) {
                let (long, plan) = (c.track.long(), w.um as f32 / 1e6);
                // (a frame that comes off a dock has five metres more to go than was measured from its gate)
                assert!(long > plan * 0.85 - 0.6 && long < plan * 1.05 + 9.5, "{n}: {} is {long:.1} m long, and the plan has it at {plan:.1}", w.id);
                for (e, name, p) in [(w.from, w.off, c.track.points()[0]), (w.to, w.into, c.track.points()[c.track.points().len() - 1])] {
                    let End::At(s) = e else { continue };
                    let m = &l.machines[s as usize];
                    // (what the fires are fed with falls the last ten metres down the flue, on to the bell)
                    let Some((q, _)) = mouth(m, name).filter(|_| !matches!(w.id.as_str(), "edge.fire" | "scrap.fire" | "magnet.fire")) else { continue };
                    if q.distance(p) > 0.05 { off.push(format!("{} {:.1} m from \"{name}\" of {}", w.id, q.distance(p), m.id)); }
                }
            }
            assert!(off.is_empty(), "house {n}: these begin or end somewhere else: {off:#?}");
        }
    }
}
