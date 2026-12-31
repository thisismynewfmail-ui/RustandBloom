//! How somebody comes to be in a lamp.
//!
//! Nobody was made for that. They were bought for a house, or stood behind a counter, and then the hands went, or the money, and
//! what was still good about them was sold off a piece at a time; and there was a head left over that knew the way to the station,
//! and somebody had a use for that. So everybody who is in something when a world begins is an android like any other
//! (`made::android`) to whom that has happened (`come_down_to`): with a name, a trade that they had, the year in which the body went,
//! and somebody whose hands they remember.
//!
//! They come after everybody else, with dice of their own, so that nobody who was there before is anybody else for it. Worlds put
//! away before there were any are given theirs when they are next opened (`save.rs`). And there is always somebody under a glass
//! bell: who that is one finds out by looking. The same goes for the first post, the first till, the first box that tells fortunes
//! that one comes to in a town, if there is nobody in any other there: a town that has such things has at least one that answers.

use super::berth::Perch;
use super::estate::Place;
use super::made::{self, Draft};
use super::person::*;
use super::society::Society;
use super::stage::*;
use crate::civ::arch::{Cat, ARCHES};
use crate::civ::history::Kind as Size;
use crate::civ::land::Land;
use crate::civ::own::machina;
use crate::civ::style::HUSK;
use crate::droid::book;
use crate::droid::{Berth, Change, Class, Past, Seat};
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY};
use crate::world::berths::{self, Trade};
use crate::world::props::{p, Prop};
use glam::{Quat, Vec3};
use rustc_hash::{FxHashMap, FxHashSet};

/// One place for one head, and how well off whoever put it there was.
struct Placeholder {
    prop: u32,
    place: u8,
    kind: u16,
    at: [f32; 3],
    yaw: f32,
    tier: u8,
}

/// What somebody did before, whose head is in such a thing now; and what that is called.
fn was_and_is(t: Trade, k: Class, r: &mut Rng) -> (Role, Role) {
    use Role::*;
    let was = *r.pick(match k {
        Class::Nandroid => &[Servant, Servant, Librarian, Nurse, Teacher, Cook, Servant][..],
        Class::Fembot => &[Waiter, Keeper, Clerk, Dancer, Barkeep, Nurse, Actor][..],
        Class::Labor => &[Labourer, Miner, Porter][..],
        Class::Misc => &[Caretaker, Gardener, Porter][..],
        Class::Basic => &[Clerk, Porter, Keeper, Caretaker, Courier, Guard, Labourer][..],
    });
    let is = match t { Trade::Light | Trade::Signal => Caretaker, Trade::Reckon | Trade::Answer => Clerk, Trade::Till => Keeper, Trade::Door => Porter, Trade::Fortune => Minstrel, Trade::Wait | Trade::Show => None };
    (was, is)
}

/// Whose head ends like that. Those above all who were bought for the house, and whose hands went first.
fn sort_of(t: Trade, r: &mut Rng) -> Class {
    // basic, fembot, nandroid, labour, service machines
    let w = match t {
        Trade::Show => [0.5, 3.0, 6.0, 0.4, 0.3],
        Trade::Fortune => [0.8, 5.0, 3.0, 0.3, 0.8],
        Trade::Reckon | Trade::Answer => [4.0, 1.5, 5.0, 0.4, 0.6],
        Trade::Light | Trade::Signal => [3.0, 2.0, 5.0, 1.0, 0.8],
        Trade::Till | Trade::Door => [3.0, 3.5, 4.0, 0.3, 0.5],
        Trade::Wait => [3.6, 3.0, 5.0, 1.2, 1.0],
    };
    Class::ALL[r.weighted(&w)]
}

/// Somebody who has come down to a head, with whatever that took: the body went, and somebody had a use for the rest.
#[allow(clippy::too_many_arguments)]
fn come_down_to(id: Id, q: &Placeholder, town: u16, culture: u8, wealth: f32, clock: &Clock, r: &mut Rng) -> Person {
    let t = berths::trade_of(q.kind).unwrap_or(Trade::Wait);
    let class = sort_of(t, r);
    let (was, is) = was_and_is(t, class, r);
    // (one that is only being woken has never been anything)
    let new = q.kind == p::WAKING_FRAME;
    let year = clock.year_days() as f64 * DAY;
    let years = if new { 0.0 } else { r.range(4.0, 26.0) };
    let means = if new { made::NEW } else { (0.55 * q.tier as f32 + 0.45 * wealth + if t == Trade::Show { 1.6 } else { 0.0 } - if matches!(t, Trade::Wait) { 0.6 } else { 0.0 }).clamp(-0.4, 4.0) };
    let mut m = made::android(id, &Draft { years, means, wretched: !new, ..Draft::new(class, was, town, culture) }, clock, r);
    let since = if new { clock.t } else { clock.t - (years as f64 * r.range(0.08, 0.7) as f64 * year).max(3.0 * DAY) };
    let temper = m.pheno().temper.clone();
    if let Some(d) = &mut m.droid {
        // ---- how it went: off with what still worked, one after another; or all of it at once
        if !new && r.chance(0.7) {
            d.remember(Past { when: since - r.range(2.0, 60.0) as f64 * DAY, what: Change::Sold, seat: None, limb: None, by: 0 });
        }
        let grade = d.head.grade;
        let body = d.take(Seat::Torso);
        d.head.grade = grade.max(1);
        if let Some(b) = body.filter(|_| !new) {
            d.remember(Past { when: since - 0.4 * DAY, what: Change::Lost, seat: Some(Seat::Torso), limb: Some(b.limb), by: 0 });
        }
        (d.on, d.boot, d.charge, d.away) = (true, 0.0, 1.0, 0.0);
        d.berth = Berth::Set(q.prop, q.place);
        d.price = None;
        // (there are those who have lain in a heap for a year with nobody to switch them off, and those who were lucky)
        if q.kind == p::HEAD_HEAP && r.chance(0.35) {
            (d.on, d.charge) = (false, 0.0);
        }
        let long = ((clock.t - since) / year) as f32;
        d.dread = if new { 0.1 } else { (0.62 + 0.10 * temper.neuro - 0.05 * long).clamp(0.12, 0.95) };
        d.shadow(&mut m.body);
    }
    (m.wear, m.closet, m.trunk, m.garb) = Default::default();
    m.role = if new { Role::None } else { is };
    m.dressed = m.outfit_key();
    (m.at, m.yaw) = (q.at, q.yaw);
    let long = ((clock.t - since) / DAY) as f32;
    let mute = if new { 0.0 } else { (long / 420.0 * (0.8 - 0.25 * temper.extra) * if t.spoken_to() { 0.35 } else { 1.0 } + r.range(-0.15, 0.15)).clamp(0.0, 0.92) };
    m.perch = Some(Box::new(Perch { turn: Quat::from_rotation_y(q.yaw).to_array(), by: 0, since, quiet: r.range(0.0, 60.0) * (0.3 + mute), mute, done: (long * if t.work() { r.range(2.0, 9.0) } else { 0.0 }) as u32, kind: Some(q.kind), seen: clock.t }));
    m.need = Needs { company: r.range(0.1, 0.6) * (1.0 - 0.5 * mute), fun: r.range(0.1, 0.5), purpose: if t.work() { r.range(0.4, 0.9) } else { r.range(0.05, 0.4) }, comfort: r.range(0.3, 0.7), safety: if t == Trade::Wait { r.range(0.3, 0.7) } else { 0.9 }, ..m.need };
    m.dream = r.pick(&WOULD_LIKE).to_string();
    m.refitted();
    m
}
/// What there is left to wish for.
const WOULD_LIKE: [&str; 12] = [
    "to walk down one flight of stairs", "to be turned round, only once, to see what is behind", "to be asked in", "to have hands again, any hands", "to know what became of the rest", "to be put where there is a window",
    "to be switched off at night, like other people", "to be remembered by the house", "to hear the end of a story that was being told two winters ago", "to hold a cup", "to be taken along, wherever it is", "to find that it has been a dream, and get up",
];

/// Whoever is in the lamps, tills and glass bells of the towns of those who build them, and on the shelves of the two houses: once
/// in the life of a world, after everybody else, and with dice of its own. Nobody who was there before is any different for it, but
/// for knowing a face or two more.
pub fn people_the_places(land: &Land, all: &mut Vec<Person>, lots: &super::folk::Lots, clock: &Clock, seed: u64) {
    for (ti, s) in land.history.places.iter().enumerate() {
        let t = &land.towns[ti];
        if s.ended.is_some() || s.kept() || s.culture >= HUSK || matches!(s.kind, Size::Ruin | Size::Works | Size::Nest) || t.lots.is_empty() {
            continue;
        }
        let modern = book::MAKERS.contains(&t.culture);
        let folk: Vec<Id> = all.iter().skip(2).filter(|p| p.town as usize == ti && p.alive() && !p.made() && p.role != Role::Stock).map(|p| p.id).collect();
        if folk.is_empty() {
            continue;
        }
        let mut r = Rng::new(hash(seed, &[ti as i64, 0x4EAD5]));
        // (as many as there are people to have used them up: a town of sixty has not had as many bodies wear out as one of a hundred and
        // forty, and is still a town of people)
        let souls = folk.len() as f32;
        let most = match (modern, s.kind) {
            (true, Size::Capital) => r.int(40, 62).min((0.17 * souls) as i32).max(12),
            (true, Size::Town) => ((5.0 + 0.13 * souls) * r.range(0.85, 1.15)).round().clamp(7.0, 24.0) as i32,
            (true, Size::Village) => r.int(3, 7).min((0.18 * souls).round() as i32).max(1),
            (true, _) => 1,
            (false, Size::Capital) => 2,
            (false, Size::Town) => 1,
            _ => 0,
        } as usize;
        if most == 0 {
            continue;
        }
        // ---- the yard, where they wait to be fetched: one rack after another, from the door on. Whoever comes in is looked at
        let yard = (0..t.lots.len() as u16).find(|l| { let q = &t.lots[*l as usize]; q.plot == 0 && machina::unmakes(q.order.arch) && land.stands((ti as u16, *l)) }).filter(|_| modern && matches!(s.kind, Size::Capital | Size::Town));
        let mut chosen: Vec<berths::Place> = vec![];
        if let Some(l) = yard {
            let hall = if s.kind == Size::Capital { r.int(20, 30) } else { r.int(8, 14) }.min(4 + (0.16 * souls) as i32) as usize;
            let door = Vec3::from(t.lots[l as usize].entry.map(|v| v as f32));
            let mut v: Vec<berths::Place> = berths::in_house(&land.raise(ti as u16, l), l).into_iter().filter(|q| q.kind == p::HEAD_SHELF).collect();
            let mut far: FxHashMap<u32, f32> = FxHashMap::default();
            for q in &v {
                let d = far.entry(q.prop).or_insert(f32::MAX);
                *d = d.min((Vec3::from(q.at) - door).length());
            }
            v.sort_by(|a, b| far[&a.prop].total_cmp(&far[&b.prop]).then(a.prop.cmp(&b.prop)).then(a.place.cmp(&b.place)));
            // (one of them has been sold this morning)
            chosen.extend(v.into_iter().filter(|_| r.chance(0.92)).take(hall));
        }
        // (and where there is a yard, those who would have been on its shelves are)
        let most = if yard.is_some() { (most * 2).div_ceil(3) } else { most };
        let v = if modern { berths::by_turns(land, ti as u16, most, &mut r) } else { berths::in_street(t) };
        // ---- how likely each of them is to have somebody in it
        let mut want: Vec<(f32, berths::Place)> = v.into_iter().filter(|q| q.kind != p::HEAD_SHELF || q.lot.is_none() || q.lot != yard).map(|q| {
            let k = match berths::trade_of(q.kind) {
                _ if !modern => 0.6,
                Some(Trade::Show) => 1.0,
                Some(Trade::Wait) if q.kind == p::WAKING_FRAME => 0.3,
                Some(Trade::Wait) => 0.35,
                Some(Trade::Light | Trade::Signal | Trade::Till) => 0.52,
                Some(Trade::Door) => 0.3,
                _ => 0.5,
            };
            (k, q)
        }).collect();
        // (a third of these on somebody's shelf at the most: there are to be some in the streets as well)
        if !modern { r.shuffle(&mut want) }
        let (mut n, mut racked) = (0, 0);
        for (k, q) in want {
            if n >= most {
                break;
            }
            let wait = berths::trade_of(q.kind) == Some(Trade::Wait);
            if !r.chance(k) || wait && racked * 4 >= most {
                continue;
            }
            racked += wait as usize;
            n += 1;
            chosen.push(q);
        }
        for q in chosen {
            settles_in(land, all, lots, ti as u16, &q, yard, &folk, clock, &mut r);
        }
    }
}
/// Somebody for one such place, as if they had been there for years: whose they are, and who knows them.
#[allow(clippy::too_many_arguments)]
fn settles_in(land: &Land, all: &mut Vec<Person>, lots: &super::folk::Lots, ti: u16, q: &berths::Place, yard: Option<u16>, folk: &[Id], clock: &Clock, r: &mut Rng) {
    let t = &land.towns[ti as usize];
    let id = all.len() as Id;
    let slot = Placeholder { prop: q.prop, place: q.place, kind: q.kind, at: q.at, yaw: q.yaw, tier: q.tier };
    let culture = q.lot.map_or(t.culture, |l| t.lots[l as usize].order.culture);
    let mut m = come_down_to(id, &slot, ti, culture, t.wealth, clock, r);
    for _ in 0..12 {
        // (there are heads that do not go into a lantern, and nobody has tried it with a saw)
        if m.droid.as_deref().is_none_or(|d| berths::takes(q.kind, super::doing::head_size(d))) { break }
        m = come_down_to(id, &slot, ti, culture, t.wealth, clock, r);
    }
    let home = q.lot.filter(|l| (*l as usize) < t.lots.len()).unwrap_or_else(|| town_house(land, ti));
    m.home = Some(Post { town: ti, lot: home, spot: u16::MAX });
    let boss = lots.get(&(ti, home)).map_or(0, |f| f.owner);
    let private = q.lot.is_some() && ARCHES[t.lots[home as usize].order.arch as usize].cat == Cat::Home;
    if let Some(d) = &mut m.droid {
        let boss = all.get(boss as usize).filter(|p| p.id > PLAYER && p.alive() && !p.made()).map(|p| p.id);
        (d.owner, d.firm) = match boss.filter(|_| private) { Some(o) => (o, None), None => (0, Some((ti, home))) };
    }
    m.house = Some(q.tier.min(4));
    all.push(m);
    // ---- whom it knows: whoever goes past, and whoever put it there
    let near: Vec<Id> = lots.get(&(ti, home)).map(|f| f.staff.iter().copied().chain([f.owner]).filter(|i| *i > PLAYER && all.get(*i as usize).is_some_and(|p| p.alive())).take(if Some(home) == yard { 1 } else { 4 }).collect()).unwrap_or_default();
    let by = if near.is_empty() { *r.pick(folk) } else { *r.pick(&near) };
    faces(all, id, by, &near, folk, clock, r);
}

/// Of these there is somebody in two of three wherever there are people about who want something of them: in a shop that has somebody to keep it, in an office, beside a door behind which somebody lives, and along
/// the streets.
pub const AT_WORK: [u16; 6] = [p::HEAD_TILL, p::HEAD_CRADLE, p::DOOR_NICHE, p::HEAD_KIOSK, p::FORTUNE_BOX, p::HEAD_SIGNAL];
const OF_THREE: f32 = 2.0;
/// And of these in two at the least, in any place that is larger than a village.
pub const TO_BE_SEEN: [u16; 2] = [p::HEAD_BELL, p::WAKING_FRAME];
/// For every so many who are in a town one may come to it for that, and no more: whatever is thought and written down is thought and written down for each of them. (Nor may there be more there who were made than were born.)
const FOR_EVERY: usize = 8;

/// Every such thing in a town where there is a trade or an office going on, or a door with somebody behind it (`lived`: the houses in which somebody lives). A house has to be drawn before one knows what is in it: those in which
/// there can be nothing of the kind are left out.
pub fn wanted_there(land: &Land, ti: u16, lots: &super::folk::Lots, lived: &FxHashSet<u16>) -> Vec<berths::Place> {
    let t = &land.towns[ti as usize];
    let mut out: Vec<berths::Place> = berths::in_street(t).into_iter().filter(|q| AT_WORK.contains(&q.kind)).collect();
    for (i, l) in t.lots.iter().enumerate().map(|(i, l)| (i as u16, l)) {
        let o = &l.order;
        if !land.stands((ti, i)) || !book::MAKERS.contains(&o.culture) || machina::unmakes(o.arch) {
            continue;
        }
        let home = ARCHES[o.arch as usize].cat == Cat::Home;
        if home {
            if lived.contains(&i) && (o.tier >= 3 || crate::civ::lately::is_answered(o)) {
                out.extend(berths::in_house(&land.raise(ti, i), i).into_iter().filter(|q| matches!(q.kind, p::DOOR_NICHE | p::HEAD_BELL)));
            }
        } else if lots.get(&(ti, i)).is_some_and(|f| !f.staff.is_empty()) {
            out.extend(berths::in_house(&land.raise(ti, i), i).into_iter().filter(|q| AT_WORK.contains(&q.kind) || TO_BE_SEEN.contains(&q.kind)));
        }
    }
    out
}

/// Whoever is in the tills, the terminals and the boxes beside the doors where people go in and out all day: once in the life of a world, after everybody there is, whoever stands in a window with a ticket on as well, and with
/// dice of its own. Nobody who was there before is any different for it, but for knowing a face or two more. Worlds put away before there were so many have them when they are next opened (`save.rs`); and there nobody is put
/// where somebody has been taken out: `left` are the places of which that is known, `looked` those by which whoever plays has been.
pub fn and_more(land: &Land, all: &mut Vec<Person>, lots: &super::folk::Lots, clock: &Clock, seed: u64, left: &[(u32, u8)], looked: &[u32]) {
    let towns: Vec<u16> = land.history.places.iter().enumerate().filter(|(ti, s)| s.ended.is_none() && !s.kept() && !matches!(s.kind, Size::Ruin | Size::Works | Size::Nest) && book::MAKERS.contains(&land.towns[*ti].culture) && !land.towns[*ti].lots.is_empty()).map(|(ti, _)| ti as u16).collect();
    // ---- who lives where, who is in what, and which of these houses have lost somebody
    let mut lived: FxHashMap<u16, FxHashSet<u16>> = FxHashMap::default();
    let mut folk: FxHashMap<u16, Vec<Id>> = FxHashMap::default();
    // (how many there are in a town; and how many of them were made, but for those on the racks, whom nobody meets who does not go in there)
    let mut souls: FxHashMap<u16, (usize, usize)> = FxHashMap::default();
    let mut has: FxHashMap<u32, bool> = FxHashMap::default();
    let mut lost: FxHashSet<Place> = FxHashSet::default();
    for q in all.iter().skip(2) {
        if let Some(d) = &q.droid {
            match d.berth {
                Berth::Set(k, _) if q.alive() => *has.entry(k).or_default() |= d.on,
                // (whoever was in something once, and is not now: there it belongs, by the papers or by where it was kept)
                _ => if q.perch.as_ref().is_some_and(|k| k.since > 0.0) { lost.extend(d.firm.or(q.home.map(|h| (h.town, h.lot)))) }
            }
        }
        if !q.alive() || q.role == Role::Stock { continue }
        let n = souls.entry(q.town).or_default();
        n.0 += 1;
        if q.made() {
            n.1 += q.perch.as_ref().is_none_or(|k| k.kind != Some(p::HEAD_SHELF)) as usize;
            continue;
        }
        folk.entry(q.town).or_default().push(q.id);
        if let Some(h) = q.home { lived.entry(h.town).or_default().insert(h.lot); }
    }
    let left: FxHashSet<u32> = left.iter().map(|q| q.0).collect();
    let looked: FxHashSet<u32> = looked.iter().copied().collect();
    // ---- what there is: by four hands at once, for every house has to be drawn for it
    let none = FxHashSet::default();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let found: Vec<parking_lot::Mutex<Vec<berths::Place>>> = towns.iter().map(|_| Default::default()).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(ti) = towns.get(i).copied() else { return };
                if folk.contains_key(&ti) { *found[i].lock() = wanted_there(land, ti, lots, lived.get(&ti).unwrap_or(&none)) }
            });
        }
    });
    let mut room = all.len() / 8;
    for (ti, v) in towns.into_iter().zip(found) {
        let (Some(folk), v) = (folk.get(&ti), v.into_inner()) else { continue };
        let mut r = Rng::new(hash(seed, &[ti as i64, 0x7_EA4D5]));
        let large = matches!(land.history.places[ti as usize].kind, Size::Capital | Size::Town);
        let keeper = (ti, town_house(land, ti));
        // (what stands in the street belongs to the house that keeps the town. If somebody of those is gone it may have been out of any of them that somebody has been by)
        let bare = |q: &berths::Place| {
            let kept = match q.lot {
                // (where they are made they come and go)
                Some(l) => !lost.contains(&(ti, l)) || machina::makes(land.towns[ti as usize].lots[l as usize].order.arch),
                None => !lost.contains(&keeper) || !looked.is_empty() && !looked.contains(&q.prop),
            };
            kept && !has.contains_key(&q.prop) && !left.contains(&q.prop)
        };
        // ---- of each sort how many there are to be, how many there are, and those that are free
        let mut sorts: Vec<(usize, usize, Vec<berths::Place>)> = AT_WORK.iter().chain(&TO_BE_SEEN).map(|k| {
            // (one thing is one, however many it has places for)
            let one: Vec<&berths::Place> = v.iter().filter(|q| q.kind == *k && q.place == 0).collect();
            let want = if AT_WORK.contains(k) { (one.len() as f32 * OF_THREE / 3.0).round() as usize } else if large { one.len().min(2) } else { 0 };
            let mut free: Vec<berths::Place> = one.iter().filter(|q| bare(q)).map(|q| **q).collect();
            r.shuffle(&mut free);
            (want, one.iter().filter(|q| has.get(&q.prop) == Some(&true)).count(), free)
        }).collect();
        // ---- first of whichever sort lacks most (and where there are not enough of them for all, whatever people go up to comes before whatever only waves at them)
        let (there, others) = souls.get(&ti).copied().unwrap_or_default();
        let most = (there / FOR_EVERY).min(folk.len().saturating_sub(others)).min(room);
        for _ in 0..most {
            let short = |i: usize| sorts[i].1 as f32 / sorts[i].0.max(1) as f32 * [1.0, 1.0, 1.0, 1.2, 1.2, 1.4, 0.9, 0.9][i];
            let Some(i) = (0..sorts.len()).filter(|i| sorts[*i].1 < sorts[*i].0 && !sorts[*i].2.is_empty()).min_by(|a, b| short(*a).total_cmp(&short(*b)).then(a.cmp(b))) else { break };
            let Some(q) = sorts[i].2.pop() else { break };
            sorts[i].1 += 1;
            room -= 1;
            settles_in(land, all, lots, ti, &q, None, folk, clock, &mut r);
        }
    }
}
/// The house that keeps the town.
fn town_house(land: &Land, ti: u16) -> u16 {
    let t = &land.towns[ti as usize];
    t.lots.iter().position(|l| crate::civ::arch::kin(l.order.arch) == crate::civ::arch::TOWN_HALL).or_else(|| t.lots.iter().position(|l| super::trade::civic(l.order.arch))).unwrap_or(0) as u16
}
fn faces(all: &mut [Person], id: Id, by: Id, near: &[Id], folk: &[Id], clock: &Clock, r: &mut Rng) {
    let since = all[id as usize].perch.as_ref().map_or(clock.t, |k| k.since);
    let place = all[id as usize].town;
    let mut v: Vec<(Id, f32)> = near.iter().map(|i| (*i, 0.5)).collect();
    for _ in 0..2 {
        v.push((*r.pick(folk), 0.25));
    }
    v.push((by, 0.55));
    v.dedup_by_key(|x| x.0);
    let grown = all[by as usize].adult(clock);
    for (o, known) in v {
        if o == id || all[id as usize].tie(o).is_some() {
            continue;
        }
        let last = clock.t - r.range(0.02, 3.0) as f64 * DAY;
        let soft = all[o as usize].nature().temper.empathy;
        let (like, back) = ((0.10 + 0.15 * soft + r.normal(0.0, 0.16)).clamp(-0.7, 0.8), (0.04 + 0.12 * soft + r.normal(0.0, 0.10)).clamp(-0.5, 0.6));
        let like = if o == by { (like - 0.2).max(-0.8) } else { like };
        for (a, b, like) in [(id, o, like), (o, id, back)] {
            let t = all[a as usize].tie_mut(b, last);
            (t.like, t.trust, t.known, t.last) = (like, (like * 0.7).clamp(-0.6, 0.6), known * r.range(0.7, 1.1f32), last);
        }
    }
    if grown {
        all[id as usize].perch_mut().by = by;
        all[id as usize].remember(Memory { when: since.min(clock.t), act: Deed::Seized, by, to: id, place, feel: -0.35, sure: 1.0, from: 0, note: String::new() });
    }
}

impl Society {
    /// Somebody for a place that nobody has looked into yet: they have been there for years.
    fn somebody_for(&mut self, q: &Placeholder, l: Place) -> Id {
        let mut r = Rng::new(hash(self.seed, &[q.prop as i64, q.place as i64, 0x6E11]));
        let id = self.people.len() as Id;
        let t = &self.land.towns[l.0 as usize];
        let (culture, wealth) = (t.lots[l.1 as usize].order.culture, t.wealth);
        let clock = self.clock;
        let mut m = come_down_to(id, q, l.0, culture.min(8), wealth, &clock, &mut r);
        for _ in 0..12 {
            if m.droid.as_deref().is_none_or(|d| berths::takes(q.kind, super::doing::head_size(d))) { break }
            m = come_down_to(id, q, l.0, culture.min(8), wealth, &clock, &mut r);
        }
        m.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        m.house = Some(q.tier.min(4));
        m.fate = self.decree;
        // (what stands in a shop or in the street is the house's, and not that of whoever happens to keep it)
        let private = q.kind == p::HEAD_BELL || ARCHES[t.lots[l.1 as usize].order.arch as usize].cat == Cat::Home;
        let boss = self.lots.get(&l).map(|f| f.owner).filter(|o| private && *o > PLAYER && self.p(*o).alive() && !self.p(*o).made());
        if let Some(d) = &mut m.droid {
            (d.owner, d.firm) = match boss { Some(o) => (o, None), None => (0, Some(l)) };
        }
        self.people.push(m);
        self.grow();
        self.towns[l.0 as usize].folk.push(id);
        let near: Vec<Id> = self.mortals(l.0 as usize).filter(|i| self.p(*i).home.is_some_and(|h| (h.town, h.lot) == l)).take(4).collect();
        let folk: Vec<Id> = self.mortals(l.0 as usize).collect();
        if !folk.is_empty() {
            let by = boss.unwrap_or_else(|| *r.pick(&folk));
            faces(&mut self.people, id, by, &near, &folk, &clock, &mut r);
        }
        self.noted(id);
        self.shown_round(id);
        self.next(id);
        id
    }
}

/// Of whatever there is for a head in the streets, shops and houses of a town there is somebody in one at the least. (On the racks there are plenty, and in a heap one lies because nobody wants one.)
fn one_at_least(kind: u16) -> bool {
    berths::trade_of(kind).is_some_and(|t| t != Trade::Wait) || kind == p::WAKING_FRAME
}

impl Stage {
    /// There is always somebody under a glass bell. Who it is has been settled for years, and is found out by looking. And with those who build them there is somebody in the first of any sort that one
    /// comes to in a town, if there is nobody in any other: one can ask the way there, and hear one's fortune.
    pub(super) fn under_glass(&mut self) {
        if !self.you.here {
            return;
        }
        let mut v = self.about(self.you.pos, 46.0, 14.0, |q| one_at_least(q.kind) && q.id >> 31 == 0);
        // (where two of a sort are in sight it is the nearer one that one comes to first)
        let far = |q: &Prop| (Vec3::from(q.pos) - self.you.pos).length_squared();
        v.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for q in v {
            if self.soc.heads.looked.contains(&q.id) {
                continue;
            }
            self.soc.heads.looked.insert(q.id);
            let (x, z) = (q.pos[0].floor() as i32, q.pos[2].floor() as i32);
            // (what stands in the street is the town's, and is kept by the house that keeps the town)
            let in_street = || { let t = self.soc.land.town_at(x, z)?; Some((t.place, town_house(&self.soc.land, t.place))).filter(|l| (l.1 as usize) < t.lots.len()) };
            let Some(l) = self.soc.land.lot_at(x, z).or_else(in_street) else { continue };
            if !self.whoever_is_in(q.id).is_empty() || self.soc.land.towns[l.0 as usize].culture >= HUSK || !self.soc.land.stands(l) || self.soc.has_been_emptied(q.id) {
                continue;
            }
            if q.kind != p::HEAD_BELL {
                let theirs = book::MAKERS.contains(&self.soc.land.towns[l.0 as usize].culture) && self.soc.souls(l.0 as usize) > 0;
                let another = self.soc.towns[l.0 as usize].folk.iter().any(|i| { let o = self.soc.p(*i); o.alive() && o.perch.as_ref().is_some_and(|k| k.kind == Some(q.kind)) && matches!(o.droid.as_ref().map(|d| d.berth), Some(Berth::Set(..))) });
                if !theirs || another {
                    continue;
                }
            }
            let id = self.soc.somebody_for(&Placeholder { prop: q.id, place: 0, kind: q.kind, at: berths::placed(&q, 0).translation.into(), yaw: q.yaw, tier: q.tier }, l);
            self.embody(id);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::folk;
    use super::super::society::tests::world;
    use super::*;
    use crate::civ::history::NOW;
    use crate::civ::style::{KURO, METRO};
    use std::collections::BTreeMap;
    use std::sync::Arc;

    /// Whoever is in something because it has a place for a head. (Those who stand in a window with a ticket on them have come there by
    /// another door.)
    fn within(s: &Society) -> Vec<Id> {
        s.people.iter().skip(2).filter(|p| p.alive() && p.perch.as_ref().is_some_and(|k| k.kind.is_some()) && p.droid.as_ref().is_some_and(|d| matches!(d.berth, Berth::Set(..)))).map(|p| p.id).collect()
    }

    /// In every town of those who build them there is somebody in the lamps, on the shelves and in the tills: some, and not a multitude.
    /// Each has a place of its own, a past that says how it got there, and somebody who knows it. Nobody who was there before is anybody
    /// else for it, and twice the same seed is twice the same heads.
    #[test]
    fn there_is_somebody_in_every_other_lamp() {
        let s = world(5);
        let v = within(&s);
        let mut towns: BTreeMap<u16, Vec<Id>> = BTreeMap::new();
        for i in &v {
            towns.entry(s.p(*i).town).or_default().push(*i);
        }
        let mut trades: BTreeMap<String, usize> = BTreeMap::new();
        let mut taken = std::collections::HashSet::new();
        for h in s.land.history.living().filter(|h| matches!(h.culture, METRO | KURO) && s.souls(h.id as usize) > 0) {
            let n = towns.get(&h.id).map_or(0, |v| v.len());
            // (and as many again as an eighth of those who live there, at the most, in the tills, terminals and boxes)
            let more = s.towns[h.id as usize].folk.len() / FOR_EVERY;
            let ok = match h.kind { Size::Capital => (20..=74 + more).contains(&n), Size::Town => (10..=31 + more).contains(&n), Size::Village => n <= 7 + more, _ => n <= 1 + more };
            assert!(ok, "{} ({:?}) has {n}", h.name, h.kind);
        }
        for i in &v {
            let p = s.p(*i);
            let d = p.droid.as_ref().expect("made");
            let Berth::Set(q, k) = d.berth else { unreachable!() };
            assert!(taken.insert((q, k)), "two in one place");
            assert!(p.prone() && d.torso.is_none() && p.put() && !d.head.broken() && p.wear.items.is_empty(), "{}", p.name());
            let t = s.trade_there(*i).expect("it does something, or waits");
            *trades.entry(format!("{t:?}")).or_default() += 1;
            let k = p.perch.as_ref().expect("somebody put it there");
            assert!(k.kind.is_some() && k.since > 0.0 && k.since <= s.clock.t && k.turned().is_some());
            assert!(p.home.is_some_and(|h| h.town == p.town) && p.post.is_none());
            assert!(!p.ties.is_empty() || s.mortals(p.town as usize).count() < 4, "nobody knows {}", p.name());
            if k.since < s.clock.t - DAY {
                assert!(d.past.iter().any(|x| x.what == Change::Lost && x.seat == Some(Seat::Torso)), "how did {} get there?", p.name());
            }
            assert!(!s.status(*i).is_empty() && !s.status(*i).contains("machine"));
            // whoever it was that did it was grown
            assert!(k.by == 0 || s.p(k.by).adult(&s.clock) || k.since < s.clock.t);
        }
        assert!(trades.len() >= 6 && trades.get("Light").is_some_and(|n| *n > 5), "{trades:?}");
        let awake = v.iter().filter(|i| s.p(**i).wakeful()).count();
        assert!(awake * 10 > v.len() * 8, "{awake} of {}", v.len());
        // ---- the others are who they were
        let clock = Clock::new(NOW, 4);
        let (with, lots) = folk::populate(&s.land, &clock, 5, &|_, _| {});
        // (whoever stands in a window with a ticket on has been stood there by somebody as well)
        let put = |p: &Person| p.perch.is_some() && p.droid.as_ref().is_some_and(|d| d.price.is_none());
        let first = with.iter().position(put).expect("some");
        let last = first + with[first..].iter().take_while(|p| put(p)).count() - 1;
        // (they come after everybody else; after them whoever stands in a window with a ticket on, `bay::open_houses`; and then the rest of them)
        let shown = last + 1 + with[last + 1..].iter().take_while(|p| p.droid.as_ref().is_some_and(|d| d.price.is_some())).count();
        assert!(shown > last + 1 && with.len() > shown && with[shown..].iter().all(put), "{last} {shown} of {}", with.len());
        let mut again = with[..first].to_vec();
        people_the_places(&s.land, &mut again, &lots, &clock, 5);
        assert_eq!(again.len(), last + 1);
        for (a, b) in with.iter().zip(&again).skip(first) {
            assert!(a.given == b.given && a.droid == b.droid && a.perch == b.perch && a.at == b.at);
        }
        again.extend(with[last + 1..shown].iter().cloned());
        and_more(&s.land, &mut again, &lots, &clock, 5, &[], &[]);
        assert_eq!(again.len(), with.len());
        for (a, b) in with.iter().zip(&again).skip(shown) {
            assert!(a.given == b.given && a.droid == b.droid && a.perch == b.perch && a.at == b.at);
        }
        assert!(v.len() < 2000, "{}", v.len());
        // ---- and whoever goes into a yard is looked at: the racks nearest the door are the full ones
        let (mut halls, mut row) = (0, 0);
        for h in s.land.history.living().filter(|h| matches!(h.culture, METRO | KURO) && matches!(h.kind, Size::Capital | Size::Town)) {
            let mut racks: BTreeMap<u32, usize> = BTreeMap::new();
            for i in towns.get(&h.id).into_iter().flatten().filter(|i| s.p(**i).perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_SHELF)) && s.p(**i).home.is_some_and(|q| machina::unmakes(s.arch((q.town, q.lot))) || machina::unmakes(s.land.towns[q.town as usize].lots[q.lot as usize].order.arch))) {
                if let Some(Berth::Set(q, _)) = s.p(*i).droid.as_ref().map(|d| d.berth) {
                    *racks.entry(q).or_default() += 1;
                }
            }
            halls += 1;
            row += racks.values().any(|n| *n >= 4) as usize;
        }
        eprintln!("{} heads; {row} of {halls} yards have a rack of them that is as good as full", v.len());
        assert!(row * 10 >= halls * 9, "{row} of {halls}");
    }

    /// With those who build them there is somebody in the first post, or box, or till that one comes to in a town, if there is nobody in any other there: one can ask them. They have been there for years, and are
    /// known to somebody. And there is nobody in the next one for it.
    #[test]
    fn whoever_looks_for_one_finds_somebody_in_it() {
        let mut s = world(5);
        // (there is hardly a town left in which there is nobody in any of a sort: so whoever is in the posts, the boxes and the signals has never been there)
        let there: Vec<Id> = within(&s).into_iter().filter(|i| s.p(*i).perch.as_ref().is_some_and(|k| matches!(k.kind, Some(p::HEAD_KIOSK | p::FORTUNE_BOX | p::HEAD_SIGNAL)))).collect();
        for i in there {
            let at = s.p(i).at;
            s.put_android(i, Berth::Free, at);
            s.p_mut(i).perch_mut().kind = None;
        }
        s.have_been_emptied(vec![]);
        let mut lacks: Vec<(u16, berths::Place, Option<berths::Place>)> = vec![];
        for h in s.land.history.living().filter(|h| matches!(h.culture, METRO | KURO) && matches!(h.kind, Size::Capital | Size::Town) && s.souls(h.id as usize) > 0) {
            let has: Vec<u16> = within(&s).into_iter().filter(|i| s.p(*i).town == h.id).filter_map(|i| s.p(i).perch.as_ref()?.kind).collect();
            let street = berths::in_street(&s.land.towns[h.id as usize]);
            for k in [p::HEAD_KIOSK, p::FORTUNE_BOX, p::HEAD_SIGNAL].into_iter().filter(|k| !has.contains(k)) {
                let mut v = street.iter().filter(|q| q.kind == k);
                if let Some(q) = v.next() { lacks.push((h.id, *q, v.next().copied())) }
            }
        }
        eprintln!("{} sorts of them with nobody in, in all the towns", lacks.len());
        // (one of each sort, and of those towns first in which there is another one)
        lacks.sort_by_key(|x| (x.2.is_none(), x.1.kind));
        // (and each in a town of its own: whoever stands before a post finds somebody in the signal beside it as well)
        let mut had: Vec<(u16, u16)> = vec![];
        lacks.retain(|x| { let new = had.iter().all(|h| h.0 != x.0 && h.1 != x.1.kind); if new { had.push((x.0, x.1.kind)) } new });
        assert!(!lacks.is_empty());
        let mut st = Stage::new(s, Default::default());
        // (where a box stands beside a post there is somebody in both of them by the time that one gets to the second)
        let people = st.soc.people.len();
        for (ti, q, next) in lacks.into_iter().take(3) {
            for (at, there) in [(q, true)].into_iter().chain(next.map(|n| (n, false))) {
                super::super::hours::tests::lay(&st, at.at, 1);
                (st.you.here, st.you.pos, st.you.eye) = (true, at.at.into(), at.at.into());
                for _ in 0..24 { st.under_glass() }
                let who = st.soc.whoever_is_in(at.prop);
                assert_eq!(!who.is_empty(), there, "{} in {}", berths::make_of(at.kind).unwrap_or("?"), st.soc.land.history.places[ti as usize].name);
                let Some((_, id)) = who.first().copied() else { continue };
                let m = st.soc.p(id);
                assert!(id as usize >= people && m.wakeful() && m.home.is_some_and(|h| h.town == ti), "{id} of {people}, awake {}, at home {:?}", m.wakeful(), m.home);
                assert!(!m.ties.is_empty() && st.soc.trade_there(id) == berths::trade_of(at.kind), "{} know them, and they are {:?}", m.ties.len(), st.soc.trade_there(id));
                assert!(m.droid.as_ref().is_some_and(|d| d.owner == 0 && d.firm.is_some_and(|f| f.0 == ti) && d.torso.is_none() && d.price.is_none()));
                assert!(m.perch.as_ref().is_some_and(|k| k.since < st.soc.clock.t - DAY) && st.get(id).is_some(), "for years, and to be seen");
            }
            // ---- and when they have been taken out of it there is nobody else in it who has been there for years, however often one comes by
            let id = st.soc.whoever_is_in(q.prop)[0].1;
            (st.you.pos, st.you.eye) = (q.at.into(), q.at.into());
            st.put_android(id, Berth::Free, q.at.into());
            assert!(st.soc.emptied().iter().any(|x| x.0 == q.prop) && st.soc.has_been_emptied(q.prop));
            st.soc.look_into_bells(vec![]);
            for _ in 0..24 { st.under_glass() }
            assert!(st.soc.whoever_is_in(q.prop).is_empty(), "somebody else has been in there for years");
        }
    }

    /// The houses of a town in which somebody lives who was born.
    fn lived_in(s: &Society, ti: u16) -> FxHashSet<u16> {
        s.mortals(ti as usize).filter_map(|i| s.p(i).home).filter(|h| h.town == ti).map(|h| h.lot).collect()
    }
    /// Whoever came last of all, for the tills and the terminals: from which number on they are.
    fn last_to_come(s: &Society) -> Id {
        1 + s.people.iter().rposition(|p| p.droid.as_ref().is_some_and(|d| d.price.is_some())).expect("there are windows with somebody in them") as Id
    }
    fn modern(s: &Society) -> Vec<(u16, String, Size)> {
        let mut v: Vec<(u16, String, Size)> = s.land.history.living().filter(|h| matches!(h.culture, METRO | KURO) && s.souls(h.id as usize) > 0 && !matches!(h.kind, Size::Works)).map(|h| (h.id, h.name.clone(), h.kind)).collect();
        v.sort_by_key(|x| (x.2 != Size::Capital, x.2 != Size::Town, x.0));
        v
    }
    /// Of such things: how many there are, how many had somebody in them before the last ones came, how many have now, and how many of those are awake.
    fn counted(s: &Society, v: &[berths::Place], k: u16, before: Id) -> [usize; 4] {
        let props: FxHashSet<u32> = v.iter().filter(|q| q.kind == k).map(|q| q.prop).collect();
        let of = |ok: &dyn Fn(Id) -> bool| props.iter().filter(|q| s.whoever_is_in(**q).iter().any(|w| ok(w.1))).count();
        [props.len(), of(&|i| i < before), of(&|_| true), of(&|i| s.p(i).wakeful())]
    }

    /// Wherever something is sold or written down, or a door has somebody behind it, there is somebody awake in two of three of the tills, the terminals, the boxes and whatever else people want something of; and in a
    /// larger place in two glasses and two frames. In two worlds. No town has more of them for it than one to every eight who are there, and nowhere are there more who were made than were born.
    #[test]
    fn there_is_somebody_in_two_of_three_tills() {
        for seed in [5, 8] {
            let s = world(seed);
            let before = last_to_come(&s);
            let new = s.people.len() - before as usize;
            assert!(new > 100 && new * 8 < s.people.len(), "{new} of {}", s.people.len());
            let mut all: BTreeMap<u16, [usize; 4]> = BTreeMap::new();
            for (ti, name, size) in modern(&s) {
                let v = wanted_there(&s.land, ti, &s.lots, &lived_in(&s, ti));
                let come = s.towns[ti as usize].folk.iter().filter(|i| **i >= before).count();
                let there = s.towns[ti as usize].folk.len() - come;
                let others = s.towns[ti as usize].folk.iter().filter(|i| s.p(**i).made() && s.p(**i).perch.as_ref().is_none_or(|k| k.kind != Some(p::HEAD_SHELF))).count();
                let full = come >= there / FOR_EVERY || others >= s.souls(ti as usize);
                assert!(come * FOR_EVERY <= there && (come == 0 || others <= s.souls(ti as usize)), "{name}: {come} of {there}, {others} of whom were made");
                for k in AT_WORK.into_iter().chain(TO_BE_SEEN) {
                    let n = counted(&s, &v, k, before);
                    let sum = all.entry(k).or_default();
                    for i in 0..4 { sum[i] += n[i] }
                    if TO_BE_SEEN.contains(&k) {
                        assert!(!matches!(size, Size::Capital | Size::Town) || n[3] >= n[0].min(2) || full, "{name} has {n:?} of {}", berths::make_of(k).unwrap_or("?"));
                    } else if size == Size::Capital {
                        assert!(n[3] * 100 >= n[0] * 55, "{name} has {n:?} of {}", berths::make_of(k).unwrap_or("?"));
                    }
                }
            }
            eprintln!("seed {seed}: {} people, {new} of them the last to come", s.people.len());
            for (k, n) in &all { eprintln!("    {:<9} {:4} where there are people about who want something of it; {:4} had somebody in them, {:4} have, {:4} of those awake", berths::make_of(*k).unwrap_or("?"), n[0], n[1], n[2], n[3]) }
            for k in AT_WORK {
                let n = all[&k];
                assert!(n[3] * 100 >= n[0] * 50, "{seed}: {n:?} of {}", berths::make_of(k).unwrap_or("?"));
            }
        }
    }

    /// In a world from before that they come once, when it is opened; and nobody comes where somebody has been taken out: not into a place of which that is written down, not into a house out of which somebody is gone who belongs
    /// there, and in the street, if one of those is gone, only into what the player has never been by.
    #[test]
    fn nobody_comes_where_somebody_has_been_taken_out() {
        let s = world(5);
        let (land, clock, lots, before) = (s.land.clone(), s.clock, s.lots.clone(), last_to_come(&s) as usize);
        let mut old = s.people[..before].to_vec();
        old.iter_mut().for_each(|p| p.ties.retain(|t| (t.who as usize) < before));
        let is_in = |p: &Person| match p.droid.as_ref().map(|d| d.berth) { Some(Berth::Set(q, _)) => q, _ => 0 };
        let come = |change: &dyn Fn(&mut Vec<Person>), left: &[(u32, u8)], looked: &[u32]| -> Vec<Person> {
            let mut all = old.clone();
            change(&mut all);
            and_more(&land, &mut all, &lots, &clock, 5, left, looked);
            all.split_off(before)
        };
        let all = come(&|_| {}, &[], &[]);
        assert!(all.len() > 200 && all.iter().zip(&s.people[before..]).all(|(a, b)| a.given == b.given && is_in(a) == is_in(b)), "they are the same as in a new world");
        // ---- of one place it is written down
        let one = all.iter().find(|p| p.perch.as_ref().is_some_and(|k| k.kind == Some(p::HEAD_TILL))).expect("a till").clone();
        let v = come(&|_| {}, &[(is_in(&one), 0)], &[]);
        assert!(v.len() + 1 >= all.len() && v.iter().all(|p| is_in(p) != is_in(&one)));
        // ---- somebody belongs to that house, and is not in anything there any more
        let home = one.home.expect("a shop");
        let l = (home.town, home.lot);
        let gone = old.iter().position(|p| p.town == home.town && is_in(p) != 0 && p.perch.as_ref().is_some_and(|k| k.kind.is_some())).expect("somebody in that town");
        let v = come(&|all| { let d = all[gone].droid.as_mut().expect("made"); (d.berth, d.firm) = (Berth::Held(PLAYER), Some(l)); }, &[], &[]);
        assert!(!v.is_empty() && v.iter().all(|p| p.home.is_none_or(|h| (h.town, h.lot) != l)));
        // ---- and somebody out of the street
        let ti = home.town;
        let hall = (ti, town_house(&land, ti));
        let street: FxHashSet<u32> = berths::in_street(&land.towns[ti as usize]).into_iter().filter(|q| AT_WORK.contains(&q.kind)).map(|q| q.prop).collect();
        let outside = |v: &[Person]| -> Vec<u32> { v.iter().map(is_in).filter(|q| street.contains(q)).collect() };
        let there = outside(&all);
        assert!(!there.is_empty(), "nobody has come into the street");
        let takes = |all: &mut Vec<Person>| { let d = all[gone].droid.as_mut().expect("made"); (d.berth, d.firm) = (Berth::Held(PLAYER), Some(hall)); };
        assert!(outside(&come(&takes, &[], &[])).is_empty(), "nobody knows where the player has been");
        let seen: Vec<u32> = there[..1].to_vec();
        assert!(outside(&come(&takes, &[], &seen)).iter().all(|q| !seen.contains(q)));
    }

    /// How many of each sort there are in every town of theirs, wherever they stand: there / with somebody in before the last ones came / with somebody in now / awake. Of two worlds. (Every house has to be drawn for it:
    /// a minute or two.)
    #[test]
    #[ignore = "it only counts"]
    fn how_many_there_are_in_every_town() {
        const SORTS: [u16; 11] = [p::HEAD_TILL, p::HEAD_CRADLE, p::DOOR_NICHE, p::HEAD_KIOSK, p::FORTUNE_BOX, p::HEAD_SIGNAL, p::HEAD_BELL, p::WAKING_FRAME, p::HEAD_LAMP, p::HEAD_SHELF, p::HEAD_HEAP];
        for seed in [5, 8] {
            let s = world(seed);
            let before = last_to_come(&s);
            println!("seed {seed}: {} people, {} of them the last to come. {}", s.people.len(), s.people.len() - before as usize, SORTS.map(|k| berths::make_of(k).unwrap_or("?")).join("  "));
            let mut all: BTreeMap<&str, [[usize; 4]; 11]> = BTreeMap::new();
            for (ti, name, size) in modern(&s) {
                let v = berths::of_town(&s.land, ti, usize::MAX);
                let n = SORTS.map(|k| counted(&s, &v, k, before));
                let come = s.towns[ti as usize].folk.iter().filter(|i| **i >= before).count();
                println!("{:<22} {:<8} {:4} born {:4} made {:3} new  {}", name, format!("{size:?}"), s.souls(ti as usize), s.towns[ti as usize].folk.len() - s.souls(ti as usize), come, n.map(|n| format!("{}/{}/{}/{}", n[0], n[1], n[2], n[3])).join("  "));
                let sum = all.entry(match size { Size::Capital => "capitals", Size::Town => "towns", _ => "villages" }).or_default();
                for i in 0..11 { for j in 0..4 { sum[i][j] += n[i][j] } }
            }
            for (k, n) in all { println!("{k:<10} {}", n.iter().zip(SORTS).map(|(n, k)| format!("{} {}/{}/{}/{}", berths::make_of(k).unwrap_or("?"), n[0], n[1], n[2], n[3])).collect::<Vec<_>>().join("  ")) }
        }
    }

    /// What it costs to have them: a day of everybody out of sight, putting the world away, and opening it again, without them and with them. (Seconds of this process, so that it does not matter who else is at work.)
    #[test]
    #[ignore = "it only measures"]
    fn what_it_costs_to_have_them() {
        use crate::save::{copy, Keeper};
        let secs = || -> f64 {
            let t = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
            let v: Vec<f64> = t.rsplit(')').next().unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
            // (what stands before it has a letter in it, which is not a number: the eleventh and the twelfth of what is left)
            v.get(10).zip(v.get(11)).map_or(0.0, |(a, b)| (a + b) / 100.0)
        };
        let s = world(5);
        let (land, clock, lots, before) = (s.land.clone(), s.clock, s.lots.clone(), last_to_come(&s) as usize);
        for with in [false, true, false, true] {
            let mut people = s.people.clone();
            if !with {
                people.truncate(before);
                people.iter_mut().for_each(|p| p.ties.retain(|t| (t.who as usize) < before));
            }
            let n = people.len();
            let mut q = Society::new(Arc::new(land.twin()), clock, people, lots.clone(), 5);
            let t = secs();
            let steps = q.advance(q.clock.t + DAY);
            let day = secs() - t;
            let dir = std::env::temp_dir().join(format!("bloom-cost-{}-{with}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let st = Stage::new(q, Default::default());
            let t = secs();
            let c = copy(&st, "Oakacre", false);
            Keeper::new(&dir).write(&c).expect("written");
            let put = secs() - t;
            let t = secs();
            let again = Keeper::new(&dir).open(st.soc.land.clone(), Default::default()).expect("opened");
            let open = secs() - t;
            assert_eq!(again.soc.people.len(), st.soc.people.len());
            println!("{} ({n} people): a day {day:.2} s in {steps} steps, {:.3} ms a step; put away {put:.2} s; opened {open:.2} s", if with { "with them   " } else { "without them" }, day * 1000.0 / steps.max(1) as f64);
            let _ = std::fs::remove_dir_all(&dir);
        }
        let mut people = s.people[..before].to_vec();
        people.iter_mut().for_each(|p| p.ties.retain(|t| (t.who as usize) < before));
        let (t, wall) = (secs(), std::time::Instant::now());
        and_more(&land, &mut people, &lots, &clock, 5, &[], &[]);
        println!("and to have them come, once in the life of a world: {:.2} s of work, {:.2} s on the clock, {} of them", secs() - t, wall.elapsed().as_secs_f32(), people.len() - before);
    }
}
