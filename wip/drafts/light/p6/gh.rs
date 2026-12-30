//! The two great works of the metropolises, as the picture has to know them. The core knows where everything stands in them, how every way goes, which lamp hangs where, and what they are built of; here all of that is put together once,
//! in the shape in which `great.rs` hands it on, on a thread of its own the first time one comes near such a house. (The hall in which things are tried, `mill_hall.rs`, says the same of itself. What air there is in it, where its great lamp
//! hangs and what stands in glass cases is the same in both, for that hall was laid out by the numbers of these.)

use crate::great::{self, Great};
use crate::great_window::Window;
use crate::mill_hall::{air, at, cases, shade};
use crate::mill_lamps::Lamp;
use bloom_core::civ::canvas::KEEP;
use bloom_core::civ::own::great::{course, GREAT_WORKS, GREAT_YARD};
use bloom_core::civ::own::mill::{lamps, Layout};
use bloom_core::civ::plan::{build, Order};
use bloom_core::civ::style::{KURO, METRO};
use bloom_core::rng::hash01;
use bloom_core::world::block::{boxes, AIR};
use bloom_mill::fall::Stroke;
use bloom_mill::gears;
use bloom_mill::lights::HEAD;
use bloom_mill::plan;
use bloom_mill::ride::Net;
use glam::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicBool, Ordering};

/// Into the left wall, for whoever hangs before it.
const WALL: f32 = -FRAC_PI_2;

/// Is all of that known of a house? If not, somebody goes and looks it over: that takes a second or two, and is done once.
pub fn surveyed(house: u8) -> bool {
    if great::known(house).is_some() { return true; }
    static ASKED: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];
    if !ASKED[great::black(house) as usize].swap(true, Ordering::Relaxed) { bloom_core::crew::run("surveyor", move || great::tells(told(house))); }
    false
}
fn told(house: u8) -> Great {
    let plan = course::lay(house);
    let g = plan::graph(house, &|id| plan.long(id));
    let mut net = Net::new(&g, &|id| plan.way(id).filter(|c| c.drawn).map(|c| c.track.clone()));
    // (whoever goes with a wall looks out into the hall as they fall, or rise, and turns to where they go when they are there)
    for (w, l) in g.ways.iter().zip(&mut net.ways) {
        if w.fall[1] == 0 { continue; }
        // (down a pier they hang with their faces to the wall, for that is where one stands and looks on: on the gallery)
        *l = if w.id.starts_with("pier") { l.clone().turned(WALL, WALL) } else { l.clone().falls((w.fall[0] + w.fall[1]) as f32 / 1e6 * l.k) };
    }
    let drawn = g.ways.iter().map(|w| plan.way(&w.id).is_some_and(|c| c.drawn)).collect();
    Great {
        house, wide: [bloom_core::civ::own::great::numbers::WIDE; 2], net, drawn, solid: solid(house), lamps: hang(house, &plan), air: air(house), doors: vec![("furnace.a", 1), ("furnace.b", 2), ("ladle.a", 4), ("ladle.b", 5)], cases: cases(),
        stroke: Stroke::default(), window: Some(window(house)), shade: shade(house), plan,
    }
}
/// Whether there is anything of it at a place, as it is drawn: whoever wants to screw a bracket to a wall has to know where one is.
fn solid(house: u8) -> Box<dyn Fn(Vec3) -> bool + Send + Sync> {
    let (arch, culture) = if great::black(house) == 1 { (GREAT_YARD, KURO) } else { (GREAT_WORKS, METRO) };
    let c = build(&Order { arch, culture, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }).c;
    Box::new(move |p| {
        let q = p.floor();
        let (x, y, z) = (q.x as i32, q.y as i32, q.z as i32);
        // (round it there is rock, as far down as it goes)
        if !c.inside(x, y, z) { return p.y < -0.5; }
        let s = c.get(x, y, z);
        if s == KEEP { return p.y < -0.5; }
        if s == AIR { return false; }
        let (mut v, f) = (vec![], p - q);
        boxes(s, 0, &mut v);
        v.iter().any(|b| f.x >= b[0] && f.y >= b[1] && f.z >= b[2] && f.x <= b[3] && f.y <= b[4] && f.z <= b[5])
    })
}
/// Every lamp that is a thing, out of the list of the house; those of one storey are one model.
fn hang(house: u8, plan: &Layout) -> Vec<Lamp> {
    let k = great::black(house);
    let lowest = -56;
    lamps::lamps(house).iter().filter_map(|q| {
        let (is, hook) = q.fixture?;
        let p = Vec3::from(hook.translation);
        let r = is.rig(k);
        let rest = r.solve(&r.still(), &[]).bones[HEAD];
        let of = plan.machines.iter().position(|m| !q.of.is_empty() && m.id == q.of).map(|i| i as u8);
        let storey = ((great::storey(p.y - 1.0).clamp(lowest, 21) - lowest) / 7) as u8;
        let seed = (hash01(house as u64, &[p.x as i64 * 97, p.y as i64 * 13, p.z as i64 * 31]) * 9e4) as u32;
        Some(Lamp { is, hook, of, storey, seed, rest })
    }).collect()
}
/// What the street sees of whoever goes by up there: the dial over the word, within the ring of its twelve lamps; and in Kurogane there is no pane in the slit, and one sees nothing of them but that they go by before what burns there.
fn window(house: u8) -> Window {
    if great::black(house) == 0 { Window { at: at(46.0, 23.96, 21.5), half: Vec2::splat(5.6), round: true, bars: 2.8 } } else { Window { at: at(46.0, 22.96, 30.0), half: Vec2::new(2.0, 22.0), round: false, bars: -1.0 } }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both are told whole: every way that is to be seen has a course, every lamp over a machine knows which, and nobody who falls turns their back on the hall before they are at the foot of it.
    #[test]
    fn both_great_houses_are_told_whole() {
        for house in [2u8, 3] {
            let t = told(house);
            assert!(t.plan.machines.len() > 120 && t.net.ways.len() == t.drawn.len() && t.drawn.iter().filter(|d| **d).count() > 440, "{house}: {} machines, {} ways", t.plan.machines.len(), t.net.ways.len());
            assert!(t.lamps.len() > 100 && t.lamps.iter().filter(|l| l.of.is_some()).count() > 80, "{house}: {} lamps", t.lamps.len());
            let g = plan::graph(house, &|_| None);
            let mut n = 0;
            for (w, l) in g.ways.iter().zip(&t.net.ways).filter(|(w, _)| w.fall[1] > 0 && w.fall[0] > 0) {
                // (in the middle of the fall, and where they are at home)
                let mid = l.looks((w.fall[0] + w.fall[1] / 2) as f32 / 1e6 * l.k);
                let foot = l.looks((w.fall[0] + w.fall[1]) as f32 / 1e6 * l.k);
                assert!(bloom_mill::ride::wrap(mid - foot).abs() < 0.2, "{house}: on {} one turns from {mid:.2} to {foot:.2} while one falls", w.id);
                n += 1;
            }
            assert!(n > 40, "{house}: {n} ways on which somebody falls");
            // (and there is something of the house where it says there is a wall, and nothing in the middle of the hall)
            assert!((t.solid)(at(46.5, 95.0, -20.0)) && !(t.solid)(at(46.5, 40.5, -20.5)));
        }
    }
}
