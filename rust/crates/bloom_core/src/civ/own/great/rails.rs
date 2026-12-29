//! The ways of the two great houses, as points in the house's own room, and what becomes of them on the way there: how round a corner is, where a frame comes off its dock, where somebody is who falls.
//!
//! `ways.txt` was measured when the house was drawn: `both`, `meridian` or `kurogane`, the name the way has in the plan, and then its points, `x,y,z`. A rail is written down as the line on which the trolleys run; a belt, a chute and a
//! chain of cups as the line on which whatever lies there lies. Whoever moves something moves it there, and asks the test in `course.rs` whether anything goes through it now.

use bloom_mill::flow::{Car, Kind, Stretch};
use bloom_mill::plan;
use bloom_mill::station::dock;
use bloom_mill::track::Track;
use glam::{Affine3A, Vec3};
use rustc_hash::FxHashMap;
use std::sync::OnceLock;

const WAYS: &str = include_str!("ways.txt");

/// Every way of a great house by its name.
pub fn written(n: u8) -> &'static FxHashMap<&'static str, Vec<Vec3>> {
    static BOTH: [OnceLock<FxHashMap<&'static str, Vec<Vec3>>>; 2] = [const { OnceLock::new() }; 2];
    let look = plan::look(n) as usize;
    BOTH[look].get_or_init(|| {
        WAYS.lines().filter_map(|l| {
            let (house, rest) = l.split_once(' ')?;
            if house != "both" && house != ["meridian", "kurogane"][look] { return None; }
            let (id, points) = rest.split_once(' ')?;
            let v: Vec<f32> = points.split([' ', ',']).filter_map(|x| x.parse().ok()).collect();
            Some((id, v.chunks_exact(3).map(|c| Vec3::new(c[0], c[1], c[2])).collect()))
        }).collect()
    })
}
/// How round the corners of such a way are. Whoever hangs in a frame is drawn round them gently; where they go over the edge of a slab it is as sharp as a rail can be.
fn round_of(k: Kind) -> f32 {
    match k { Kind::Rail => 0.9, Kind::Drop => 0.30, Kind::Belt => 0.7, Kind::Chute | Kind::Plate => 0.9, Kind::Cups => 0.45, Kind::Pipe => 0.4, _ => 0.35 }
}
/// Where a way of the plan goes, from the place at which something leaves one machine to that at which it comes to the next: each as the machine itself says, if it says so, and with where it stands.
pub fn lies(w: &Stretch, points: &[Vec3], from: Option<(Vec3, &Affine3A)>, to: Option<(Vec3, &Affine3A)>) -> Track {
    let mut v = points.to_vec();
    if let Some((p, at)) = from { joins(&mut v, p, at, w); }
    if let Some((p, at)) = to { v.reverse(); joins(&mut v, p, at, w); v.reverse(); }
    Track::new(&v, round_of(w.kind), false)
}
/// So far from its gate a machine may have the place at which it takes somebody.
pub const FAR: f32 = 7.5;
/// The first point of a way goes to where a machine has its mouth. Frames come off a dock: along it, round the corner, and out to the gate.
fn joins(v: &mut Vec<Vec3>, p: Vec3, at: &Affine3A, w: &Stretch) {
    let off = p.distance(v[0]);
    // (farther than that it is not that mouth which was meant)
    if !(0.02..FAR).contains(&off) { return; }
    let own = at.inverse().transform_point3(p);
    if w.car != Car::Any && w.car != Car::Cup && (own.y - dock::RAIL).abs() < 0.1 {
        let gate = at.inverse().transform_point3(v[0]);
        // (the wheel in the cloakroom has its rail at its side: there one goes along its front first)
        let corner = if own.x.abs() > 2.8 { Vec3::new(own.x, own.y, gate.z) } else { Vec3::new(gate.x, own.y, own.z) };
        if (own.z - gate.z).abs() > 0.5 && (own.x - gate.x).abs() > 0.3 { v.insert(0, at.transform_point3(corner)); }
        v.insert(0, p);
        return;
    }
    // (as far as a machine has moved its mouth since, the end of the way goes with it)
    if off < 1.6 && v.len() > 2 { let d = p - v[0]; v[1] += Vec3::new(d.x, 0.0, d.z) * 0.6; v[0] = p; } else if off < 1.6 { v[0] = p; } else { v.insert(0, p); }
}
/// Of a way on which one goes straight down or up for more than a man's height: so many metres along it that begins, and so many it is.
pub fn falls(t: &Track) -> Option<[f32; 2]> {
    let (mut along, mut best) = (0.0, None);
    let mut run: Option<[f32; 2]> = None;
    for w in t.points().windows(2) {
        let d = w[1] - w[0];
        let l = d.length();
        if d.x.hypot(d.z) < 0.05 * l { run = Some(run.map_or([along, l], |r| [r[0], r[1] + l])); if run.is_some_and(|r| best.is_none_or(|b: [f32; 2]| r[1] > b[1])) { best = run; } } else { run = None; }
        along += l;
    }
    best.filter(|b| b[1] > 3.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloom_mill::plan_great::{KUROGANE, MERIDIAN};

    /// Every way there is in the plan is written down, once for each house, and is as long there as the plan has it; and nothing else is.
    #[test]
    fn every_way_is_written_down() {
        for n in [MERIDIAN, KUROGANE] {
            let (g, all) = (plan::graph(n, &|_| None), written(n));
            assert_eq!(all.len(), g.ways.len());
            for w in &g.ways {
                let v = all.get(w.id.as_str()).unwrap_or_else(|| panic!("{n}: nobody has written down where {} goes", w.id));
                let long: f32 = v.windows(2).map(|p| p[0].distance(p[1])).sum();
                let plan = w.um as f32 / 1e6;
                assert!((long - plan).abs() < 0.12 + plan * 0.004, "{n}: {} is {long:.2} m long, and the plan has it at {plan:.2}", w.id);
            }
        }
    }
    /// Whoever goes on with a wall goes out to the edge, falls or rises seven metres, and goes in again.
    #[test]
    fn whoever_goes_with_a_wall_falls_seven_metres() {
        for n in [MERIDIAN, KUROGANE] {
            let g = plan::graph(n, &|_| None);
            let mut seen = 0;
            for w in g.ways.iter().filter(|w| w.fall[1] > 0) {
                let t = Track::new(&written(n)[w.id.as_str()], round_of(w.kind), false);
                let [from, far] = falls(&t).unwrap_or_else(|| panic!("{n}: on {} nobody falls", w.id));
                assert!((far - 7.0).abs() < 0.75, "{n}: on {} it is {far} m", w.id);
                assert!((from - w.fall[0] as f32 / 1e6).abs() < 0.6, "{n}: {}", w.id);
                seen += 1;
            }
            assert_eq!(seen, 67, "{n}: twelve at the piers, twenty-two in the rows, thirty-three on the roads");
        }
    }
}
