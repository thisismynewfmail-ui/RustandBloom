//! Places where nobody lives any more.
//!
//! A village that fell silent was a village: it is planned as it stood on its last evening, with its own
//! streets and its people's way of building, and then left out in the weather for as many years as it has
//! been empty. If that is not many, the plates are still on the tables. The cities under the trees are
//! older than any of the nine peoples and belong to none of them. Whoever built those knew all the ways of
//! building that people have now, and used them all at once, in black stone.

use super::history::{Kind, Settlement, NOW};
use super::names;
use super::plan::Order;
use super::style::{ELDER, METRO, KURO};
use super::town::{inspect, plan_town, Town, GREEN, LOT, PLAZA_T, ROAD, WALK, WILD};
use crate::noise::fbm2;
use crate::rng::{hash, hash01, Rng};
use crate::world::map::Map;
use crate::world::props::p;

/// Is this one of the cities nobody remembers?
pub fn elder(s: &Settlement) -> bool {
    s.kind == Kind::Ruin && s.purpose.starts_with("lost")
}

/// How far gone a place is, from the years since anybody swept the step.
pub fn neglect(s: &Settlement) -> u8 {
    let years = (NOW - s.ended.unwrap_or(NOW)).max(0) as f32;
    // a generation to lose the roof, a couple of centuries to lose the walls
    (22.0 + years.sqrt() * 5.6).min(88.0) as u8
}

/// Plan a place as it was, and then as it is.
pub fn plan_fallen(map: &Map, s: &Settlement, ways: &[(f32, f32)]) -> Town {
    let lost = elder(s);
    let mut was = s.clone();
    was.kind = if lost { Kind::Town } else if s.people >= 24 { Kind::Village } else { Kind::Hamlet };
    was.purpose = if lost { format!("great:{}", hash(s.seed, &[0x64]) % 3) } else { String::new() };
    was.people = if lost { 84 } else { s.people.clamp(9, 40) };
    was.ended = None;
    let mut t = plan_town(map, &was, ways);
    let mut r = Rng::new(s.seed).fork("fallen");
    let gone = if lost { 74 } else { neglect(s) };
    let lots = std::mem::take(&mut t.lots);
    for l in &lots {
        // plots that were still only drawn stay drawn; and of the oldest places not every house has left a trace
        if l.plot > 0 || lost && r.chance(0.2) && l.stand.w < 40 {
            clear(&mut t, &l.stand);
            continue;
        }
        let great = l.stand.w >= 40;
        let wear = (gone as i32 + r.int(-9, 9) - if great { 14 } else { 0 }).clamp(18, 97) as u8;
        // (the elder people did not build two houses the same way)
        let mut o = Order { wear, look: if lost { ELDER } else { l.order.look }, ..l.order };
        if lost && !great {
            let c = [0u8, 1, 4, 5, 8][r.below(5)];
            if super::arch::builds(c, o.arch) && super::plan::footprint(&Order { culture: c, w: l.stand.w, d: l.stand.d, ..o }) == (l.stand.w, l.stand.d) {
                (o.culture, o.w, o.d) = (c, l.stand.w, l.stand.d);
            }
        }
        t.lots.push(inspect(&o, l.stand));
    }
    // the streets go too, in patches, from the edges in
    let n = t.n;
    let most = gone as f32 / 100.0;
    for i in 0..(n * n) as usize {
        if !matches!(t.tile.at(i), ROAD | WALK | PLAZA_T | GREEN) {
            continue;
        }
        let (x, z) = ((t.x0 + i as i32 % n) as f32, (t.z0 + i as i32 / n) as f32);
        let keep = fbm2(s.seed as u32 ^ 0x77, x * 0.06, z * 0.06, 3) * 0.5 + 0.5 + hash01(3, &[x as i64, z as i64]) * 0.18;
        if keep < most * if t.tile.at(i) == PLAZA_T { 0.55 } else { 0.85 } && !t.wet.at(i) {
            t.tile.set(i, WILD);
        }
    }
    // stone outlasts whatever else stood at the kerb
    let modern = matches!(s.culture, METRO | KURO);
    t.kit = std::mem::take(&mut t.kit).iter().copied().filter(|k| match k.0 {
        p::STATUE | p::FOUNTAIN | p::WELL => r.chance(0.8),
        p::STREET_LAMP | p::HYDRANT | p::ROAD_SIGN => modern && r.chance(1.1 - most),
        p::BARREL | p::CRATE_S | p::CART | p::SIGNPOST | p::BENCH => r.chance((0.62 - most).max(0.0)),
        _ => false,
    }).collect();
    t.trees = std::mem::take(&mut t.trees).iter().copied().filter(|_| r.chance(0.5)).collect();
    t.wards = Default::default();
    t.chart = super::grow::Field::all(0, 0);
    (t.kind, t.wealth) = (Kind::Ruin, s.wealth);
    t
}

/// Give the ground of a plot back.
fn clear(t: &mut Town, s: &super::canvas::Stand) {
    let (w, d) = s.span();
    for z in s.z..s.z + d {
        for x in s.x..s.x + w {
            if let Some(i) = t.ix(x, z).filter(|i| t.tile.at(*i) == LOT) {
                t.tile.set(i, WILD);
                t.hold.set(i, 0);
            }
        }
    }
}

/// A name in a language there is nobody left to ask about.
pub fn elder_name(r: &mut Rng) -> String {
    let a = ["Ys", "Uth", "Nahl", "Oom", "Thess", "Vor", "Ilm", "Qar", "Xeth", "Aun", "Mhor", "Zha", "Ulai", "Ebb", "Hyr"];
    let b = ["amarth", "gal", "veshet", "ruun", "arune", "ennar", "ithil", "oth", "uumai", "akkar", "esh", "ophane", "irrim", "undaal"];
    let c = ["", "", " the Under", " Between", " of the Tenth", " Unroofed", " Below"];
    match r.below(3) {
        0 => format!("{}-{}{}", r.pick(&a), names::cap(r.pick(&b)), r.pick(&c)),
        1 => format!("{}{}{}", r.pick(&a), r.pick(&b), r.pick(&c)),
        _ => format!("{} {}", r.pick(&a), names::cap(r.pick(&b))),
    }
}
