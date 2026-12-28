//! The plant, from one end to the other: whoever goes in, where they are at every moment of it, and that nobody is ever nowhere.

use super::super::bay::tests::{both, money};
use super::super::made::tests::{everyone, in_order};
use super::super::person::{Deed, Role, PLAYER};
use super::floor::Floor;
use super::stores::stores;
use super::*;
use crate::civ::track::How;
use crate::droid::{Berth, Class, Go};
use crate::time::DAY;
use crate::world::props::p;
use std::sync::Arc;

/// A yard with a plant under it that has been going all night.
fn plant() -> (Society, Place, Arc<Floor>) {
    let (mut s, _, y) = both();
    s.towns[y.0 as usize].treasury += 4000.0;
    // (and somebody has come in from the street, with a bag)
    let t = s.clock.t;
    let m = s.p_mut(PLAYER);
    (m.died, m.born, m.bag) = (None, t - 30.0 * 48.0 * DAY, crate::life::item::Bag::sized(crate::life::hands::BAG));
    s.mill_at(y).expect("there is a plant under it");
    let f = s.floor(y).expect("and it can be seen from the house");
    (s, y, f)
}
/// So many seconds of it, a second at a time.
fn run(s: &mut Society, y: Place, secs: f32) {
    let k = s.mill_at(y).expect("it is there");
    s.run_mill(k, secs, 1.0);
}
/// Somebody of that sort, whole and on, whom somebody in that town has the papers for.
fn owned(s: &mut Society, y: Place, c: Class) -> (Id, Id) {
    let (at, culture) = (s.entry(y), s.land.towns[y.0 as usize].culture);
    let id = s.make_android(&crate::life::made::Draft::new(c, Role::Servant, y.0, culture), at);
    let who = s.mortals(y.0 as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && s.p(*i).role != Role::Stock).expect("somebody lives there");
    s.give_android(id, who);
    if let Some(d) = s.p_mut(id).droid.as_deref_mut() { d.govern = 1.0 }
    (id, who)
}
/// Everything the machines have done to one of them, in the order in which it was done, and where they were in between; until something is so.
fn followed(s: &mut Society, y: Place, id: Id, most: usize, mut done: impl FnMut(&Society) -> bool) -> (Vec<u16>, Vec<String>) {
    let f = s.floor(y).expect("a floor");
    let (mut kinds, mut words): (Vec<u16>, Vec<String>) = (vec![], vec![]);
    for _ in 0..most {
        run(s, y, 1.0);
        if let Some((_, l)) = s.on_the_line(id) {
            if let Spot::In { st, .. } | Spot::Kept { st, .. } = l.spot {
                let k = f.stands[st as usize].q.kind;
                if kinds.last() != Some(&k) { kinds.push(k) }
            }
        }
        let now = s.words_of_the_line(id).unwrap_or_else(|| s.how_it_is_with(id));
        if words.last() != Some(&now) { words.push(now) }
        if done(s) { break }
    }
    (kinds, words)
}

/// Every one that is somebody is on the books of one plant and of no other, and knows it; and there is only so much of everything.
fn is_whole(s: &Society) {
    let mut there: Vec<Id> = vec![];
    for m in &s.works.mills {
        let mut ids: Vec<u32> = m.loads.iter().map(|l| l.id).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n, "two of them have one number");
        for l in &m.loads {
            if let Some(i) = l.what.who() {
                assert!(s.p(i).alive() && s.p(i).droid.as_ref().is_some_and(|d| d.berth == Berth::Line(l.id)), "{} is on the line, and does not know it: {:?}", s.p(i).name(), s.p(i).droid.as_ref().map(|d| d.berth));
                there.push(i);
            }
            if let Spot::In { st, hand } = l.spot {
                assert_eq!(m.stations[st as usize].hands[hand as usize], l.id, "a hand has something else in it");
            }
        }
        // no two things in one place
        for (k, a) in m.loads.iter().enumerate() {
            if let Spot::Kept { .. } = a.spot { assert!(m.loads[k + 1..].iter().all(|b| b.spot != a.spot), "two in one place") }
        }
        // (a silo for forty, a hundred and twenty hooks, seventy-eight blocks: and what is on its way to them)
        assert!(m.loads.len() < 280, "{} things in it", m.loads.len());
    }
    let n = there.len();
    there.sort_unstable();
    there.dedup();
    assert_eq!(there.len(), n, "somebody is in it twice");
    for q in everyone(s) {
        if let Some(Berth::Line(n)) = q.droid.as_ref().map(|d| d.berth) {
            assert!(there.contains(&q.id), "{} is on a line that nobody has: {n}", q.name());
        }
    }
}

/// Over the counter, onto the mark, down through the floor and round: the pockets, the water, the lamp, the arms and the legs one after another, and the head goes to the others.
#[test]
fn somebody_goes_all_the_way_through() {
    let (mut s, y, _) = plant();
    let (id, who) = owned(&mut s, y, Class::Basic);
    s.p_mut(id).coins = 3.0;
    let had = s.p(who).coins;
    let n = s.is_handed_over(id, who, y, Some(Fate::Apart));
    assert!(n > 0.0 && (s.p(who).coins - had - n).abs() < 0.01, "it is paid for on the spot");
    assert!(matches!(s.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Line(_))) && s.p(id).wakeful(), "they stand on the mark, and are awake");
    let (kinds, words) = followed(&mut s, y, id, 5200, |s| s.p(id).droid.as_ref().is_some_and(|d| matches!(d.berth, Berth::Set(..)) && d.torso.is_none()));
    eprintln!("{}", words.join("\n"));
    for k in [p::WEIGH_CRADLE, p::HANGER, p::VALET, p::HOSE_CAGE, p::ASSAYER, p::SPREAD, p::CROWN_LIFT, p::CHOIR] {
        assert!(kinds.contains(&k), "they never came to {}: {kinds:?}", rig_name(k));
    }
    // (in that order, and through none of them twice, but for the rack at the end)
    let order: Vec<usize> = [p::WEIGH_CRADLE, p::HANGER, p::VALET, p::HOSE_CAGE, p::ASSAYER, p::SPREAD, p::CROWN_LIFT].iter().map(|k| kinds.iter().position(|q| q == k).expect("just looked")).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{kinds:?}");
    let q = s.p(id);
    let d = q.droid.as_ref().expect("made");
    assert!(q.alive() && d.on && d.torso.is_none() && d.owner == 0 && d.firm == Some(y) && d.price.is_some(), "{:?}", d.berth);
    assert!(q.coins == 0.0 && q.wear.items.is_empty() && q.memory.iter().filter(|m| m.act == Deed::Unlimbed).count() >= 3, "nothing in their pockets, and they remember it");
    is_whole(&s);
    in_order(&s);
}
fn rig_name(k: u16) -> &'static str {
    crate::world::rig::of(k).map_or("nothing", |r| r.calls)
}

/// Whatever has been ticked on the form is what becomes of them.
#[test]
fn what_is_ticked_is_done() {
    for (wish, by) in [(Fate::Box, p::BOX_PRESS), (Fate::Hammer, p::HAMMER), (Fate::Jaw, p::JAW), (Fate::Remade, p::STITCHER), (Fate::Whole, p::ASSAYER)] {
        let (mut s, y, f) = plant();
        let (id, who) = owned(&mut s, y, Class::Fembot);
        s.is_handed_over(id, who, y, Some(wish));
        let shop = f.lines.iter().position(|l| l.t.round).expect("a rail in the shop") as u8;
        let (kinds, words) = followed(&mut s, y, id, 6500, |s| match wish {
            Fate::Box | Fate::Hammer => s.p(id).droid.as_ref().is_some_and(|d| d.press.is_some()) || !s.p(id).alive(),
            Fate::Whole => s.on_the_line(id).is_some_and(|(_, l)| matches!(l.spot, Spot::On { line, .. } if line == shop)),
            Fate::Remade => s.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free),
            _ => !s.p(id).alive(),
        });
        assert!(kinds.contains(&by), "{wish:?}: they never came to {}\n{}", rig_name(by), words.join("\n"));
        let q = s.p(id);
        match wish {
            Fate::Jaw => assert!(!q.alive() && matches!(q.cause.as_str(), "the teeth" | "the fire"), "{}", q.cause),
            Fate::Whole => assert!(q.alive() && q.droid.as_ref().is_some_and(|d| d.whole() && d.price.is_some()) && s.whole_ones(y).iter().any(|w| w.0 == id)),
            Fate::Remade => assert!(q.alive() && q.droid.as_ref().is_some_and(|d| d.torso.is_some() && d.go() != Go::Not), "{:?}", q.droid.as_ref().map(|d| d.describe())),
            _ => {
                let d = q.droid.as_ref().expect("made");
                eprintln!("{wish:?}: {} is {}", q.name(), if q.alive() { "in there, awake" } else { "in there, and dark" });
                assert!(!q.alive() || d.press.as_ref().is_some_and(|q| q.with.is_some()) && d.torso.is_none(), "all of them is in it");
            }
        }
        is_whole(&s);
        in_order(&s);
    }
}

/// A night and a day of it. Everything that is in there has something to do, nobody is lost, and nothing is heaped up that does not go on.
#[test]
fn it_goes_all_night() {
    let (mut s, y, f) = plant();
    let coins = money(&s);
    for hour in 0..9 {
        for _ in 0..12 { run(&mut s, y, 300.0); }
        is_whole(&s);
        let m = s.mill(y).expect("it is there");
        let of = |g: fn(&What) -> bool| m.loads.iter().filter(|l| g(&l.what)).count();
        eprintln!("hour {hour}: {} people, {} husks, {} parts, {} yokes, {} other; came {:?}; {:.0} kilos of metal", of(|w| matches!(w, What::Who(_))), of(|w| matches!(w, What::Husk(_))), of(|w| matches!(w, What::Part(..))), of(|w| matches!(w, What::Yoke)), of(|w| matches!(w, What::Loose(..) | What::Metal(_) | What::Ingot(_) | What::Thing(_))), m.count, m.metal);
    }
    let m = s.mill(y).expect("it is there");
    let idle: Vec<String> = m.stations.iter().zip(&f.stands).filter(|(q, st)| q.count == 0 && !st.rig.ways.is_empty() && !matches!(st.q.kind, p::CONSOLE | p::STOP_POST)).map(|(q, st)| format!("{} ({}, {:?})", st.rig.calls, if q.idle() { "waiting" } else { "busy" }, q.halt.map(|h| h.why))).collect();
    for (q, st) in m.stations.iter().zip(&f.stands) { eprint!("{} {}; ", st.rig.calls, q.count) }
    eprintln!();
    // (nobody has handed anything in at the counter)
    let idle: Vec<&String> = idle.iter().filter(|n| !["the scales", "the hatch", "the cradle"].iter().any(|w| n.contains(w))).collect();
    assert!(idle.len() < 3, "these have had nothing to do all night: {idle:?}");
    assert!(money(&s) <= coins + 0.5, "coins out of nothing");
    in_order(&s);
}

/// Somebody presses the red one. It stands, all of it, and nobody is any further on; and when it goes again it goes on from there.
#[test]
fn it_can_be_stopped() {
    let (mut s, y, _) = plant();
    let (id, who) = owned(&mut s, y, Class::Nandroid);
    s.is_handed_over(id, who, y, None);
    run(&mut s, y, 200.0);
    assert!(s.mill_mut(y).expect("there").stops(desk::Which::All, PLAYER));
    run(&mut s, y, 8.0);
    let of = |s: &Society| -> Vec<(u32, Spot, u16)> { let m = s.mill(y).expect("there"); m.loads.iter().filter(|l| !matches!(l.spot, Spot::On { .. }) || l.what.who().is_some()).map(|l| (l.id, l.spot, if let Spot::In { st, .. } = l.spot { m.stations[st as usize].i } else { 0 })).collect() };
    let was = of(&s);
    run(&mut s, y, 60.0);
    assert_eq!(was, of(&s), "something has gone on");
    assert!(s.mill_mut(y).expect("there").starts(desk::Which::All));
    run(&mut s, y, 60.0);
    assert_ne!(was, of(&s), "nothing goes on");
    // (and nobody who works there leaves it standing for ever)
    assert!(s.mill_mut(y).expect("there").stops(desk::Which::All, PLAYER));
    run(&mut s, y, 260.0);
    assert!(!s.mill(y).expect("there").stands_still(), "it stands, and nobody minds");
    is_whole(&s);
}

/// Those on the rail behind the counter are for sale. It brings them round, and lets them down.
#[test]
fn whoever_is_bought_is_let_down() {
    let (mut s, y, f) = plant();
    let (id, who) = owned(&mut s, y, Class::Basic);
    s.is_handed_over(id, who, y, Some(Fate::Whole));
    let shop = f.lines.iter().position(|l| l.t.round).expect("a rail in the shop") as u8;
    followed(&mut s, y, id, 6000, |s| s.on_the_line(id).is_some_and(|(_, l)| matches!(l.spot, Spot::On { line, .. } if line == shop)));
    let price = s.whole_ones(y).iter().find(|w| w.0 == id).expect("a ticket on them").1;
    s.p_mut(PLAYER).coins = price + 1.0;
    assert!(s.bought(id, PLAYER, y, price) && s.is_sent_for(id, PLAYER, y));
    let (_, words) = followed(&mut s, y, id, 400, |s| s.p(id).droid.as_ref().is_some_and(|d| d.berth == Berth::Free));
    let d = s.p(id).droid.as_ref().expect("made");
    assert!(d.berth == Berth::Free && d.owner == PLAYER && d.whole() && s.is_in(id, y), "{:?}\n{}", d.berth, words.join("\n"));
    is_whole(&s);
}

/// Somebody has paid for one of the heads in the silo. It is fetched out, goes along the belt and up on the chain, and is on a rack in the shop.
#[test]
fn a_head_is_fetched_up() {
    let (mut s, y, f) = plant();
    let silo = f.find(p::CHOIR).expect("a silo");
    let v = s.whoever_is_in(f.stands[silo].q.id);
    assert!(v.len() > 6, "{} of them in it on the first morning", v.len());
    let id = v[v.len() / 2].1;
    assert!(s.is_down_there(id, y));
    s.p_mut(id).droid.as_mut().expect("made").owner = PLAYER;
    assert!(s.is_sent_for(id, PLAYER, y));
    let mut chain = false;
    let (kinds, words) = followed(&mut s, y, id, 900, |s| {
        chain |= s.on_the_line(id).is_some_and(|(_, l)| matches!(l.spot, Spot::On { line, .. } if f.lines[line as usize].t.how == How::Lift));
        chain && matches!(s.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(..)))
    });
    eprintln!("{}", words.join("\n"));
    assert!(chain && kinds.contains(&p::CHOIR), "{words:?}");
    let up = s.furniture(y, |k| k == p::HEAD_SHELF).iter().any(|q| s.whoever_is_in(q.id).iter().any(|o| o.1 == id));
    assert!(up && s.p(id).droid.as_ref().is_some_and(|d| d.owner == PLAYER && d.price.is_none()), "{}", s.how_it_is_with(id));
    is_whole(&s);
}

/// The stores are full on the first morning, and what is in them is where it was put.
#[test]
fn what_is_put_away_is_still_there() {
    let (mut s, y, f) = plant();
    let of = |s: &Society| -> Vec<(u16, u8, u32)> { let m = s.mill(y).expect("there"); (0..f.stands.len()).filter(|k| stores(f.stands[*k].q.kind)).flat_map(|k| m.kept(k).map(move |q| (k as u16, q.0, q.1.id)).collect::<Vec<_>>()).collect() };
    let was = of(&s);
    let n = |v: &Vec<(u16, u8, u32)>, k: u16| v.iter().filter(|q| f.stands[q.0 as usize].q.kind == k).count();
    eprintln!("{} limbs on hooks, {} cubes, {} dark heads in the silo", n(&was, p::LIBRARY), n(&was, p::STACKER), n(&was, p::CHOIR));
    assert!(n(&was, p::LIBRARY) >= 10 && n(&was, p::STACKER) >= 6);
    run(&mut s, y, 240.0);
    let now = of(&s);
    let same = was.iter().filter(|q| now.contains(q)).count();
    assert!(same * 10 >= was.len() * 7, "{same} of {} are where they were", was.len());
    // ---- and somebody is in one of the cubes
    let m = s.mill(y).expect("there");
    let inside: Vec<Id> = m.loads.iter().filter(|l| l.cargo.is_some_and(|c| c.sort == crate::world::rig::Sort::Cube)).filter_map(|l| l.what.who()).collect();
    assert!(!inside.is_empty() && inside.iter().all(|i| s.p(*i).alive()), "nobody is in any of them");
}

/// By the tick and by the second it is the same plant: after some minutes everybody is at about the same place.
#[test]
fn seen_or_unseen_it_is_the_same() {
    let at = |step: f32| {
        let (mut s, y, _) = plant();
        let (id, who) = owned(&mut s, y, Class::Basic);
        s.is_handed_over(id, who, y, Some(Fate::Apart));
        let k = s.mill_at(y).expect("there");
        for _ in 0..10 { s.run_mill(k, 60.0, step); }
        let m = s.mill(y).expect("there");
        (s.words_of_the_line(id), m.count, m.loads.len())
    };
    let (a, b) = (at(1.0), at(0.05));
    eprintln!("{a:?}\n{b:?}");
    // (what has gone down is counted by the piece, and there are a great many pieces)
    assert!((0..6).all(|i| a.1[i].abs_diff(b.1[i]) <= 3 + a.1[i] / 12) && a.2.abs_diff(b.2) < 14, "{a:?} and {b:?}");
}

/// A plant that has been written down goes on where it was.
#[test]
fn it_can_be_written_down() {
    let (mut s, y, _) = plant();
    run(&mut s, y, 300.0);
    let m = s.mill(y).expect("there").clone();
    let text = serde_json::to_string(&m).expect("it can be");
    let mut back: Mill = serde_json::from_str(&text).expect("and read");
    eprintln!("{} loads, {} kB", m.loads.len(), text.len() / 1024);
    assert_eq!(back.loads.len(), m.loads.len());
    assert!(back.loads.iter().zip(&m.loads).all(|(a, b)| (a.id, &a.what, a.spot, a.fate) == (b.id, &b.what, b.spot, b.fate)));
    let k = s.works.mills.iter().position(|q| q.lot == y).expect("there");
    back.news.clear();
    let f = s.floor(y).expect("there");
    let where_ = |m: &Mill| m.loads.iter().map(|l| (l.id, m.grip(&f, l, 0.0).map(|g| glam::Vec3::from(g.at.translation)))).collect::<Vec<_>>();
    let was = where_(&m);
    s.works.mills[k] = back;
    // (and everything is where it was, each in its own place: nothing of that is written down, for it can be measured)
    let k = s.mill_at(y).expect("there");
    let moved = where_(&s.works.mills[k]).into_iter().zip(&was).filter(|(a, b)| match (a.1, b.1) { (Some(x), Some(y)) => x.distance(y) > 0.12, (None, None) => false, _ => true }).count();
    assert!(moved * 12 <= was.len(), "{moved} of {} are somewhere else", was.len());
    run(&mut s, y, 300.0);
    is_whole(&s);
    let _ = DAY;
}

/// People come there on foot, with somebody or for something, every day that it is open: it is a shop. And whoever has bought a new one brings the old one along, sooner or later.
#[test]
fn people_come_to_it() {
    let (mut s, y, _) = plant();
    let staff = s.lots[&y].staff.clone();
    let (mut hours, mut came): (Vec<usize>, std::collections::BTreeSet<(i64, Id)>) = (vec![], Default::default());
    let (from, days) = (s.clock.t, 4);
    let before = s.mill(y).map_or(0, |m| m.count[tally::IN]);
    let mut brought = 0;
    while s.clock.t < from + days as f64 * DAY {
        let t = s.clock.t + 20.0;
        s.advance(t);
        let day = (s.clock.t / DAY) as i64;
        let there: Vec<Id> = s.present(y).filter(|i| *i > PLAYER && !staff.contains(i) && !s.p(*i).droid.as_ref().is_some_and(|d| d.berth != Berth::Free) && s.p(*i).post.is_none_or(|w| (w.town, w.lot) != y)).collect();
        if (9.0..18.0).contains(&s.clock.hour()) { hours.push(there.len()) }
        came.extend(there.into_iter().map(|i| (day, i)));
        brought += s.works.mills.iter().filter(|m| m.lot == y).flat_map(|m| m.loads.iter()).filter(|l| l.from != 0 && l.fresh < 40.0).count().min(1);
    }
    let took = s.mill(y).map_or(0, |m| m.count[tally::IN]) - before;
    eprintln!("{} came in {days} days; at any hour of the day {:.1} there on average, {} of {} hours with nobody; {took} went down, and {brought} times there was somebody on the way who had been brought", came.len(), hours.iter().sum::<usize>() as f32 / hours.len().max(1) as f32, hours.iter().filter(|n| **n == 0).count(), hours.len());
    assert!(came.len() >= 6 * days, "hardly anybody comes: {}", came.len());
    is_whole(&s);
    in_order(&s);
}

/// The cold room is what a pond is to a mill: there is always somebody in it, there are never too many, some of them are awake, and everybody's turn comes.
#[test]
fn the_cold_room_is_never_empty() {
    let (mut s, y, f) = plant();
    let line = f.cold.expect("there is one") as usize;
    assert!(f.shop.is_some() && f.shop != f.cold && f.leaves.is_some());
    let there = |s: &Society| -> Vec<(u32, bool)> { s.mill(y).expect("there").in_the_cold(&f).iter().map(|l| (l.id, l.what.who().is_some_and(|i| s.p(i).wakeful()))).collect() };
    let first = there(&s);
    let places = f.lines[line].t.long() / cold::CLOSE;
    assert!(first.len() >= 8 && first.iter().filter(|q| q.1).count() >= 3, "{} hang there, and {} of them are awake", first.len(), first.iter().filter(|q| q.1).count());
    let (mut few, mut many) = (usize::MAX, 0);
    for _ in 0..70 {
        run(&mut s, y, 60.0);
        let n = there(&s).len();
        (few, many) = (few.min(n), many.max(n));
    }
    is_whole(&s);
    let last = there(&s);
    let gone = first.iter().filter(|q| last.iter().all(|o| o.0 != q.0)).count();
    let m = s.mill(y).expect("there");
    eprintln!("{} at first, never fewer than {few} nor more than {many} of {places:.0}; {gone} of the first have had their turn, and there are {} now; the valet has been at it {} times, and the frames {:?}", first.len(), last.len(), m.stations[f.find(p::VALET).expect("one")].count, f.all(p::SPREAD).map(|k| m.stations[k].count).collect::<Vec<_>>());
    assert!(few >= 6 && (many as f32) < places * 0.8, "{few} to {many}");
    assert!(gone * 3 > first.len() * 2, "{gone} of {} have had their turn", first.len());
}

/// Somebody comes down the stairs and stands before them. They are looked at, and spoken to; and nobody says what somebody else has just said.
#[test]
fn they_speak_to_whoever_comes_down() {
    let (mut st, y, f) = down_there();
    let t = &f.lines[f.cold.expect("there is one") as usize].t;
    let (p, d) = t.at(t.long() * 0.5);
    let floor = f.stands[f.find(p::VALET).expect("a valet")].at.translation.y;
    let at = glam::Vec3::new(p.x, floor, p.z) + glam::Vec3::new(d.z, 0.0, -d.x) * 1.4;
    let (mut said, mut before): (Vec<(Id, Id, String)>, std::collections::HashMap<Id, String>) = (vec![], Default::default());
    let inside = |st: &crate::life::stage::Stage, i: Id| st.soc.on_the_line(i).is_some_and(|(_, l)| matches!(l.spot, Spot::On { line, .. } if f.cold == Some(line)));
    stands(&mut st, at, 100.0, |st| for a in st.live.iter().flatten() {
        let Some(l) = a.say.as_ref().filter(|_| inside(st, a.id)) else { before.remove(&a.id); continue };
        if before.get(&a.id) != Some(&l.text) { said.push((a.id, l.to, l.text.clone())); before.insert(a.id, l.text.clone()); }
    });
    for (i, to, l) in &said { eprintln!("{}{}: {l}", st.soc.p(*i).given, if *to == PLAYER { ", to you" } else if *to != 0 { ", to the next" } else { "" }) }
    let mut once: Vec<&String> = said.iter().map(|q| &q.2).collect();
    once.sort();
    once.dedup();
    assert!(said.len() >= 8 && once.len() * 10 >= said.len() * 9, "{} things said, {} of them different", said.len(), once.len());
    assert!(said.iter().any(|q| q.1 == PLAYER), "nobody has said anything to whoever stands there");
}

/// The same with a stage round it: the ground, and the house in it, as deep as it goes.
fn down_there() -> (crate::life::stage::Stage, Place, Arc<Floor>) {
    let (s, y, f) = plant();
    let mut st = crate::life::stage::Stage::new(s, Default::default());
    let q = st.soc.land.towns[y.0 as usize].lots[y.1 as usize].stand;
    let g = crate::world::gen::Generator { map: st.soc.land.map.clone(), over: Some(st.soc.land.clone()) };
    let (w, d) = q.span();
    for z in (q.z >> 5) - 1..=((q.z + d) >> 5) + 1 {
        for x in (q.x >> 5) - 1..=((q.x + w) >> 5) + 1 { st.store.insert(g.column(x, z)); }
    }
    st.god = true;
    (st, y, f)
}
/// So many seconds with the player standing there, as in the street.
fn stands(st: &mut crate::life::stage::Stage, at: glam::Vec3, secs: f32, mut each: impl FnMut(&mut crate::life::stage::Stage)) {
    for _ in 0..(secs * 20.0) as usize {
        (st.you.here, st.you.pos, st.you.eye) = (true, at, at + glam::Vec3::Y * 1.62);
        st.tick(0.05);
        st.events.clear();
        each(st);
    }
}

/// Somebody stops it, and lets one of them down. As long as those two keep together nobody lays a hand on them. Then the one goes up the stairs without looking round; and it does not take a minute.
#[test]
fn whoever_is_let_down_is_fetched_back() {
    use super::desk::Which;
    use crate::life::live::React;
    use glam::Vec3;
    let (mut st, y, f) = down_there();
    // ---- where most of them hang
    let first = f.stands[f.find(p::VALET).expect("a valet")].at.translation;
    let at = f.beside[f.find(p::VALET).expect("a valet")][0];
    stands(&mut st, at, 12.0, |_| ());
    st.stops_it(PLAYER, y, Which::All).expect("there is a button");
    stands(&mut st, at, 4.0, |_| ());
    let hung: Vec<(f32, Id, Vec3)> = st.soc.mill(y).expect("there").loads.iter().filter(|l| matches!(l.spot, Spot::On { line, .. } if f.lines[line as usize].t.how == How::Rail)).filter_map(|l| {
        let a = st.get(l.what.who()?)?;
        (st.soc.p(a.id).wakeful() && (a.pos.y - at.y).abs() < 3.0 && a.go != Go::Not).then(|| ((a.pos - Vec3::from(first)).length(), a.id, a.pos))
    }).collect();
    let (_, id, there) = *hung.iter().min_by(|a, b| a.0.total_cmp(&b.0)).expect("somebody hangs there who is awake");
    let foot = Vec3::new(there.x, at.y, there.z);
    stands(&mut st, foot, 0.2, |_| ());
    st.takes_them_down(PLAYER, id).expect("it stands still, and they are within reach");
    let berth = |st: &crate::life::stage::Stage| st.soc.p(id).droid.as_ref().expect("made").berth;
    assert!(berth(&st) == Berth::Free && st.get(id).is_some_and(|a| a.react == React::Follow { who: PLAYER }), "they are on their feet, and hold on to that sleeve");
    assert!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Saved && m.by == PLAYER));
    st.stops_it(PLAYER, y, Which::All).expect("and it goes on");
    // ---- side by side
    for _ in 0..16 {
        let by = st.get(id).map_or(foot, |a| a.pos + Vec3::new(0.9, 0.0, 0.0));
        stands(&mut st, by, 1.0, |_| ());
        assert!(berth(&st) == Berth::Free, "somebody has taken them from beside you");
    }
    // ---- and alone: they do not go up with whoever has let them down, but stand there and look about them
    let away = Vec3::new(foot.x, st.soc.land.towns[y.0 as usize].lots[y.1 as usize].stand.y as f32 + 1.0, foot.z);
    st.soc.p_mut(id).follows = 0;
    if let Some(a) = st.get_mut(id) { a.react = React::None }
    let (mut secs, mut said) = (0, false);
    while secs < 90 && berth(&st) == Berth::Free {
        stands(&mut st, away, 1.0, |st| said |= st.live.iter().flatten().any(|a| crate::life::gloat::cruel(st.soc.p(a.id)) && a.say.as_ref().is_some_and(|l| l.to == id)));
        secs += 1;
    }
    eprintln!("{} is back on it after {secs} seconds: {}", st.soc.p(id).name(), st.soc.words_of_the_line(id).unwrap_or_default());
    assert!(matches!(berth(&st), Berth::Line(_)) && said, "{:?} after {secs} seconds", berth(&st));
    is_whole(&st.soc);
}

/// Somebody stands down there for a minute and a half, before the drum, and it goes on round them. Whoever is in it is where it has them, those who work there have come to their machines,
/// and there is always somebody who says something. (And it can be paid for: forty people, and everything that moves.)
#[test]
fn one_stands_there_and_listens() {
    use glam::Vec3;
    let (mut st, y, f) = down_there();
    let drum = f.find(p::CHOIR).expect("a silo");
    let at = f.beside[drum][0];
    let mut said: std::collections::BTreeMap<Id, std::collections::BTreeSet<String>> = Default::default();
    let (from, mut worst, mut off) = (std::time::Instant::now(), 0.0f32, 0.0f32);
    let ticks = 90 * 20;
    for i in 0..ticks {
        (st.you.here, st.you.pos, st.you.eye) = (true, at, at + Vec3::Y * 1.62);
        let t = std::time::Instant::now();
        st.tick(0.05);
        if i > 100 { worst = worst.max(t.elapsed().as_secs_f32() * 1000.0) }
        st.events.clear();
        for a in st.live.iter().flatten() {
            if let Some(l) = &a.say { said.entry(a.id).or_default().insert(l.text.clone()); }
        }
        if i % 40 != 39 { continue }
        // ---- to a hand's breadth
        for q in &st.plants.pictures {
            for l in &q.mill.loads {
                let Some(a) = l.what.who().and_then(|i| st.get(i)) else { continue };
                if matches!(l.spot, Spot::Kept { st, .. } if q.floor.stands[st as usize].q.kind == p::WAIT_MARK) { continue }
                let (Some(g), Some(m)) = (q.grip(l, 0.0), a.lie) else { continue };
                let g = st.soc.p(a.id).droid.as_ref().and_then(|d| d.press.as_ref()).map_or(g.at, |q| q.press.under(&g.at));
                off = off.max((g.translation - m.translation).length());
            }
        }
    }
    let each = from.elapsed().as_secs_f32() * 1000.0 / ticks as f32;
    let crew = st.soc.crew(y);
    let there = crew.iter().filter(|i| st.get(**i).is_some_and(|a| st.soc.minds_which(y, a.id).is_some_and(|m| (m.at - a.pos).length() < 2.5))).count();
    let on = st.live.iter().flatten().count();
    let (mut by_them, mut others) = (0, 0);
    for (i, v) in &said {
        if crew.contains(i) { by_them += v.len() } else { others += v.len() }
        eprintln!("{}: {}", st.soc.p(*i).name(), v.iter().cloned().collect::<Vec<_>>().join(" / "));
    }
    eprintln!("{on} people on the stage, {there} of the ten at their machines; {each:.1} ms a tick, {worst:.0} at the worst; off by {off:.3} m; {by_them} things said by those who work there, and {others} by others");
    assert!(on > 20 && there >= 3, "{on} there, {there} at work");
    assert!(off < 0.16, "somebody is {off:.2} m from where they are held");
    assert!(by_them >= 3 && others >= 4, "{said:?}");
    is_whole(&st.soc);
}
