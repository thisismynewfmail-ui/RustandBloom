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
    if lost {
        for k in finds(&t, &mut Rng::new(s.seed).fork("finds")) {
            t.kit.push(k);
        }
    }
    t.trees = std::mem::take(&mut t.trees).iter().copied().filter(|_| r.chance(0.5)).collect();
    t.wards = Default::default();
    t.chart = super::grow::Field::all(0, 0);
    (t.kind, t.wealth) = (Kind::Ruin, s.wealth);
    t
}

/// What lies about in a city nobody has swept for a thousand years: what people had on them, what fell
/// out of windows, one or two great things in the open where the squares were, and here and there something
/// that ought not to have been made.
fn finds(t: &Town, r: &mut Rng) -> Vec<(u16, f32, f32, f32)> {
    const SMALL: [u16; 13] = [p::LUCKY_COIN, p::SCARAB, p::LOCKET, p::GOBLET, p::VASE, p::SCRIMSHAW, p::GEODE, p::MINIATURE, p::ASTROLABE, p::TROPHY, p::LUCKY_COIN, p::VASE, p::MUSIC_BOX];
    const GREAT: [u16; 5] = [p::ORRERY, p::WATER_CLOCK, p::RELIQUARY, p::BUST, p::CANOPIC];
    const WRONG: [u16; 4] = [p::SOFT_BOOK, p::TOOTHED_DOLL, p::VEINED_KETTLE, p::PULSE_CLOCK];
    let mut v: Vec<(u16, f32, f32, f32)> = vec![];
    let want = r.int(20, 30) as usize;
    for _ in 0..6000 {
        if v.len() >= want {
            break;
        }
        let i = r.below((t.n * t.n) as usize);
        let (x, z) = (t.x0 + i as i32 % t.n, t.z0 + i as i32 / t.n);
        // on open ground that is dry and level, and not where two lie already
        let tile = t.tile.at(i);
        let level = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(a, b)| t.ix(x + a, z + b).is_some_and(|j| t.h2.at(j) == t.h2.at(i) && t.tile.at(j) != LOT));
        if !matches!(tile, ROAD | WALK | PLAZA_T | GREEN | WILD) || t.wet.at(i) || t.hold.at(i) != 0 || !level {
            continue;
        }
        let near = ((x - t.x0 - t.n / 2) as f32).hypot((z - t.z0 - t.n / 2) as f32);
        if near > t.radius * 0.9 || v.iter().any(|q| (q.1 - x as f32).hypot(q.2 - z as f32) < 7.0) {
            continue;
        }
        let k = v.len();
        let what = if k < 3 && matches!(tile, PLAZA_T | ROAD) { GREAT[r.below(GREAT.len())] } else if k % 9 == 8 { WRONG[r.below(WRONG.len())] } else { SMALL[r.below(SMALL.len())] };
        v.push((what, x as f32 + r.range(0.3, 0.7), z as f32 + r.range(0.3, 0.7), r.range(0.0, 4.0)));
    }
    v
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

#[cfg(test)]
mod tests {
    use super::super::history::History;
    use super::*;

    #[test]
    fn a_lost_city_is_worth_the_walk() {
        let m = Map::generate(5);
        let h = History::write(&m);
        let lost: Vec<_> = h.places.iter().filter(|s| elder(s)).take(3).collect();
        assert!(!lost.is_empty(), "nobody has lost a city");
        for s in lost {
            let t = plan_town(&m, s, &[(1.0, 0.0), (0.0, -1.0)]);
            let again = plan_town(&m, s, &[(1.0, 0.0), (0.0, -1.0)]);
            assert!(t.kit.iter().zip(again.kit.iter()).all(|(a, b)| a == b), "{}: it lies somewhere else the second time", s.name);
            let wrong = |k: u16| [p::SOFT_BOOK, p::TOOTHED_DOLL, p::VEINED_KETTLE, p::PULSE_CLOCK].contains(&k);
            let worth = |k: u16| wrong(k) || [p::LUCKY_COIN, p::SCARAB, p::LOCKET, p::GOBLET, p::VASE, p::SCRIMSHAW, p::GEODE, p::MINIATURE, p::ASTROLABE, p::TROPHY, p::MUSIC_BOX, p::ORRERY, p::WATER_CLOCK, p::RELIQUARY, p::BUST, p::CANOPIC].contains(&k);
            let found: Vec<_> = t.kit.iter().filter(|k| worth(k.0)).collect();
            eprintln!("{}: {} things lie about, {} of them wrong", s.name, found.len(), found.iter().filter(|k| wrong(k.0)).count());
            assert!(found.len() >= 12, "{}: only {}", s.name, found.len());
            assert!(found.iter().any(|k| wrong(k.0)), "{}: nothing there that ought not to be", s.name);
            for k in found {
                let i = t.ix(k.1.floor() as i32, k.2.floor() as i32).expect("off the plan");
                assert!(t.tile.at(i) != LOT && !t.wet.at(i), "{}: one lies under a house or in the water", s.name);
            }
        }
    }
}
