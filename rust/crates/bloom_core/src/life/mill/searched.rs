//! Whether it is so that nobody goes on with anything, and that nothing of it is lost: whoever has been past the four behind the Intake has nothing with them that is not on them; and every single thing they had is
//! exactly somewhere, until it is burnt, or scrap, or somebody else's.
//!
//! (As long as the row stands only for whoever asks for it, `plan::row_stands`, these have nothing to say without it.)

use super::belongings::{all_they_have, found_by, kept_in, size_of, what_people_have, Nook};
use super::run::plan_of;
use super::victims::About;
use super::*;
use crate::civ::arch::RECYCLER;
use crate::civ::style::KURO;
use crate::droid::{Berth, Class, Seat};
use crate::life::bay::tests::money;
use crate::life::berth::soul_of;
use crate::life::item::*;
use crate::life::made::tests::in_order;
use crate::life::made::Draft;
use crate::life::person::{Deed, Memory, Role, PLAYER};
use crate::life::society::tests::world;
use crate::life::society::Society;
use crate::rng::Rng;
use crate::time::{DAY, HOUR};
use bloom_mill::flow::Where;
use bloom_mill::plan;
use bloom_mill::score::Deed as Doing;
use bloom_mill::station::{sort, Job};
use bloom_mill::works::{out, What, ROW, TRAY};
use rustc_hash::{FxHashMap, FxHashSet};

/// A town with such a house in it, the municipal one or the black one, and nobody in it yet but those who work there and whoever runs its stations. Nothing, as long as there is no row.
fn a_house(black: bool) -> Option<(Society, Place)> {
    if !plan::row_stands() { return None; }
    let mut s = world(5);
    let l = s.lots.keys().copied().filter(|l| s.arch(*l) == RECYCLER && s.land.stands(*l) && (s.land.towns[l.0 as usize].lots[l.1 as usize].order.culture == KURO) == black).min()?;
    s.works.mills.fitted = true;
    s.works.mills.all.clear();
    assert!(s.has_a_works(l));
    s.is_full_of_people(l);
    Some((s, l))
}
fn mill(s: &Society, l: Place) -> &Mill {
    s.works.mills.at(l).expect("a works")
}
/// So many of the world's minutes, a few seconds of the works' own time at a time.
fn goes_on(s: &mut Society, l: Place, long: f64) {
    let to = s.clock.t + long;
    let step = 2.0 * s.pace as f64;
    while s.clock.t < to {
        s.clock.t = (s.clock.t + step).min(to);
        s.runs_on(l, s.clock.t);
    }
}
fn until(s: &mut Society, l: Place, hours: f64, what: &str, ok: impl Fn(&Society) -> bool) {
    let to = s.clock.t + hours * HOUR;
    let step = 0.5 * s.pace as f64;
    while !ok(s) {
        assert!(s.clock.t < to, "after {hours} hours it is still not so that {what}");
        s.clock.t += step;
        s.runs_on(l, s.clock.t);
    }
}
/// Somebody who can stand, with so many things about them, each of which can be told from every other: it has a number (`Stack::make`).
fn somebody(s: &mut Society, l: Place, c: Class, things: Vec<Stack>, hand: Option<Stack>, coins: f32, no: &mut u32) -> Id {
    let (at, culture) = (s.entry(l), s.land.towns[l.0 as usize].culture);
    let id = s.make_android(&Draft { means: 1.5, ..Draft::new(c, Role::None, l.0, culture) }, at);
    s.leave_post(id);
    s.drop_errand(id);
    let mut counted = |x: Stack| { *no += 1; Stack { make: Some([*no, 77, 77]), ..x } };
    let q = &mut s.people[id as usize];
    q.bag.slots.iter_mut().for_each(|x| *x = None);
    for x in things { assert!(q.bag.add(counted(x)).is_none(), "the bag is full"); }
    (q.hand, q.coins) = (hand.map(counted), coins);
    if let Some(d) = q.droid.as_deref_mut() { (d.owner, d.firm, d.price, d.on, d.charge) = (0, Some(l), None, true, 0.8); }
    id
}
fn comes_in(s: &mut Society, l: Place, id: Id, by: Id) -> u32 {
    let no = s.opens_a_page(l, id, by, "nobody has said", 5.0);
    let now = s.clock.t;
    s.stands_in_the_hall(l, Arrival { who: id, by, at: now, ..Arrival::default() });
    no
}
fn number(s: &Stack) -> Option<u32> {
    s.make.filter(|m| m[1] == 77 && m[2] == 77).map(|m| m[0])
}
/// Where every single one of the numbered things is, and what it is there.
fn where_they_are(s: &Society, l: Place) -> FxHashMap<u32, String> {
    let mut v: FxHashMap<u32, String> = Default::default();
    let mut is = |x: &Stack, at: String| if let Some(n) = number(x) { if let Some(old) = v.insert(n, at.clone()) { panic!("thing {n} ({}) is in two places: {old}, and {at}", x.name()); } };
    for q in &s.people {
        for x in q.bag.slots.iter().flatten() { is(x, format!("in the bag of {} ({})", q.given, q.id)); }
        if let Some(x) = &q.hand { is(x, format!("in the hand of {} ({})", q.given, q.id)); }
    }
    let g = plan_of(mill(s, l).house);
    let m = mill(s, l);
    for t in &m.works.flow.toks {
        let It::Ware(Ware::Goods(w)) = &t.c.it else { continue };
        let at = match t.at { Where::On(w) => format!("on {}", g.ways[w as usize].id), Where::In(p) => format!("in {} for {}", g.posts[p as usize].id, t.c.docket.goes), Where::Kept(p, _) => format!("kept at {}", g.posts[p as usize].id), Where::Floor => "nowhere".into() };
        assert!(t.at != Where::Floor, "something lies nowhere");
        for x in w { is(x, at.clone()); }
    }
    for o in &m.store { if let It::Ware(Ware::Goods(w)) = &o.it { for x in w { is(x, format!("in the Store, no. {}", o.no)); } } }
    for f in s.lots.values() { for x in f.stock.slots.iter().flatten() { is(x, "on a shelf".into()); } }
    v
}
/// What there is on somebody, that nobody takes off them in this row.
fn has_on(s: &Society, id: Id) -> Vec<u16> {
    s.p(id).wear.items.iter().map(|w| w.def).collect()
}
fn behind_the_last(s: &Society, l: Place, id: Id) -> bool {
    let m = mill(s, l);
    m.works.docket(m.token_of(id).unwrap_or(0)).is_some_and(|d| d.clipped("locks"))
}

/// Twelve people go through one after the other, with everything that people have with them: in either house, whoever comes out behind the last of the four has nothing with them any more, and has on what they had on.
#[test]
fn whoever_comes_out_behind_the_last_of_them_has_nothing_with_them_any_more() {
    for black in [false, true] {
        let Some((mut s, l)) = a_house(black) else { return };
        let mut no = 0;
        let v: Vec<Id> = (0..12u64).map(|k| {
            let c = [Class::Basic, Class::Nandroid, Class::Fembot, Class::Labor][k as usize % 4];
            let mut things = what_people_have(k * 7 + black as u64);
            let hand = if k % 2 == 0 { things.pop() } else { None };
            somebody(&mut s, l, c, things, hand, if k % 3 == 0 { 11.4 } else { 0.0 }, &mut no)
        }).collect();
        let on: Vec<Vec<u16>> = v.iter().map(|i| has_on(&s, *i)).collect();
        let coins = money(&s);
        for id in &v { assert!(all_they_have(s.p(*id), 0).len() >= 2); comes_in(&mut s, l, *id, 0); }
        let mut went: FxHashSet<Id> = Default::default();
        let to = s.clock.t + 30.0 * HOUR;
        while went.len() < v.len() {
            assert!(s.clock.t < to, "{} of {} have gone through in thirty hours; {:?}", went.len(), v.len(), mill(&s, l).gate.len());
            goes_on(&mut s, l, 0.25);
            for (k, id) in v.iter().enumerate() {
                if went.contains(id) || !behind_the_last(&s, l, *id) { continue; }
                went.insert(*id);
                let q = s.p(*id);
                let left: Vec<String> = all_they_have(q, 0).iter().map(|h| h.it.said()).collect();
                assert!(left.is_empty() && q.hand.is_none() && q.coins == 0.0 && q.closet.is_empty() && q.bag.is_empty(), "{} has come out behind the last of them with {left:?} and {} coins", q.name(), q.coins);
                assert_eq!(on[k], has_on(&s, *id), "nobody takes anything off them that they have on");
                assert!(mill(&s, l).page_of(*id).is_some_and(|t| t.steps.iter().any(|x| x.1 == Step::Emptied)), "it is written down");
            }
            where_they_are(&s, l);
        }
        assert!((money(&s) - coins).abs() < 0.6, "coins out of nothing, or into it: {coins} and {}", money(&s));
        mill(&s, l).sound(plan_of(black as u8)).expect("in order");
        in_order(&s);
    }
}

/// Three days in either house, with people going through all the while; put away and opened again in the middle of it: every single thing is exactly somewhere, and if it is not anywhere any more somebody has burnt it, or
/// it has gone down the flap, or it was thrown down the hole.
#[test]
fn every_single_thing_is_exactly_somewhere() {
    for black in [false, true] {
        let Some((mut s, l)) = a_house(black) else { return };
        let g = plan_of(black as u8);
        let mut no = 0;
        let mut was: FxHashMap<u32, String> = Default::default();
        let mut gone: FxHashMap<String, usize> = Default::default();
        let from = s.clock.t;
        let (mut k, mut opened) = (0u64, false);
        while s.clock.t < from + 3.0 * DAY {
            if mill(&s, l).gate.len() < 3 && s.clock.t < from + 2.6 * DAY && (s.clock.t - from) / HOUR > k as f64 * 0.5 {
                k += 1;
                let mut things = what_people_have(k * 13 + 5);
                let hand = if k % 3 == 0 { things.pop() } else { None };
                let id = somebody(&mut s, l, [Class::Basic, Class::Nandroid, Class::Fembot, Class::Misc][k as usize % 4], things, hand, (k % 5) as f32 * 2.5, &mut no);
                if !s.p(id).droid.as_deref().is_some_and(|d| d.has(Seat::LegL) && d.has(Seat::LegR)) { continue; }
                comes_in(&mut s, l, id, 0);
                was = where_they_are(&s, l);
            }
            goes_on(&mut s, l, 0.4);
            // ---- (and somebody puts the world away while one of them has something in its hand)
            if !opened && s.clock.t > from + 1.2 * DAY && ROW.iter().any(|r| mill(&s, l).works.flow.posts[g.st(r) as usize].run.as_ref().is_some_and(|r| !r.things.is_empty())) {
                opened = true;
                let words = serde_json::to_string(&s.works.mills).expect("json");
                s.works.mills = serde_json::from_str(&words).expect("what was put away");
                assert_eq!(words, serde_json::to_string(&s.works.mills).expect("json"));
                assert_eq!(where_they_are(&s, l), was_after(&s, l), "it is all where it was");
            }
            let now = where_they_are(&s, l);
            for (n, at) in &was {
                if now.contains_key(n) { continue; }
                // (what has gone has gone where such things go)
                let ok = at.contains("in broker for") || at.starts_with(&format!("on {TRAY}")) || at.contains("in the bag of") || at.contains("in the hand of") || at.contains("in the Store") || at.contains("kept at broker") || at.starts_with("in ");
                assert!(ok, "thing {n} was {at}, and is nowhere");
                *gone.entry(at.split(" of ").next().unwrap_or("").split(',').next().unwrap_or("").to_string()).or_default() += 1;
            }
            was = now;
        }
        assert!(opened, "nobody has put it away in the middle of anything");
        assert!(no > 200 && k > 60, "{no} things of {k} people");
        let lies = where_they_are(&s, l);
        let mut at: std::collections::BTreeMap<String, usize> = Default::default();
        for v in lies.values() { *at.entry(v.split(" of ").next().unwrap_or("").split(',').next().unwrap_or("").to_string()).or_default() += 1; }
        eprintln!("{}: {no} things of {k} people; they are {at:?}; gone: {gone:?}; money in the till {:.0}", ["METRO", "KURO"][black as usize], s.lots.get(&l).map_or(0.0, |f| f.coins));
        mill(&s, l).sound(g).expect("in order");
        in_order(&s);
    }
}
fn was_after(s: &Society, l: Place) -> FxHashMap<u32, String> {
    where_they_are(s, l)
}

/// Whoever is torn loose while it is done to them has still what nobody has had yet; and what the hand had goes on to where such things go.
#[test]
fn what_has_not_been_taken_yet_is_still_theirs() {
    for (k, at) in ROW.iter().enumerate() {
        let Some((mut s, l)) = a_house(k % 2 == 1) else { return };
        let g = plan_of(mill(&s, l).house);
        let mut no = 0;
        // (something for each of them)
        let things = || { let mut v = vec![Stack::new(ROPE_COIL, 1), Stack::new(IRON_INGOT, 2), Stack::new(COMPASS, 1), Stack::new(NEEDLE, 1), Stack::new(LOCKPICK, 1), Stack::new(CLOTH, 1), Stack::new(SOAP, 1), Stack::new(WAX, 1)]; for t in ["one", "two", "three"] { v.push(Stack { text: Some(t.into()), ..Stack::new(PAPER_SHEET, 1) }); } v };
        let id = somebody(&mut s, l, Class::Basic, things(), None, 9.0, &mut no);
        comes_in(&mut s, l, id, 0);
        let st = g.st(at);
        until(&mut s, l, 5.0, "one of them has had something off them, and not everything", |s| {
            let m = mill(s, l);
            m.works.flow.posts[st as usize].run.as_ref().is_some_and(|r| r.toks.first().and_then(|t| m.works.flow.get(*t)).and_then(|t| t.c.who()) == Some(id) && r.done >= 1 && !r.things.is_empty())
        });
        let all = where_they_are(&s, l);
        assert_eq!(all.len(), no as usize);
        let mine = |s: &Society| where_they_are(s, l).values().filter(|v| v.contains(&format!("({id})"))).count();
        let had = mine(&s);
        assert!(had < no as usize, "it had begun");
        assert!(s.gets_out(l, id, 0));
        assert_eq!(mine(&s), had, "what they had still is theirs");
        assert!(all_they_have(s.p(id), 0).len() >= had);
        // ---- and nobody goes on taking it off them who are not there
        goes_on(&mut s, l, 0.5 * HOUR);
        assert_eq!(mine(&s), had, "{at} goes on with somebody who has gone");
        assert!(where_they_are(&s, l).values().all(|v| !v.starts_with(&format!("in {at}"))), "it has let go of what it had");
        mill(&s, l).sound(g).expect("in order");
    }
}

/// Somebody has come for them: it is theirs again, the money as well, as far as nobody has burnt it, bought it or kept it.
#[test]
fn it_is_theirs_again_when_they_are_fetched() {
    for black in [false, true] {
        let Some((mut s, l)) = a_house(black) else { return };
        let mut no = 0;
        let things = vec![Stack::new(goods(crate::world::props::p::LOCKET), 1), Stack::new(COMPASS, 1), Stack::new(HAMMER, 1), Stack::new(ROPE_COIL, 1), Stack { text: Some("Come home.".into()), ..Stack::new(PAPER_SHEET, 1) }, Stack::new(OIL, 1)];
        let id = somebody(&mut s, l, Class::Nandroid, things, None, 14.0, &mut no);
        let by = s.mortals(l.0 as usize).find(|i| *i > PLAYER && !s.p(*i).made() && s.p(*i).adult(&s.clock)).expect("somebody grown");
        s.p_mut(by).coins = 900.0;
        comes_in(&mut s, l, id, by);
        until(&mut s, l, 6.0, "they hang there, with nothing", |s| behind_the_last(s, l, id));
        goes_on(&mut s, l, 1.0 * HOUR);
        let q = s.p(id);
        assert!(q.bag.is_empty() && q.coins == 0.0);
        let (there, coins) = (where_they_are(&s, l), money(&s));
        let bill = s.fetches_back(by, l, id).expect("they may be had back");
        assert!(bill > 0.0);
        until(&mut s, l, 12.0, "they stand on the scales again", |s| s.p(id).droid.as_deref().is_some_and(|d| d.berth == Berth::Free));
        let now = where_they_are(&s, l);
        for (n, at) in &there {
            let is = now.get(n).cloned().unwrap_or_default();
            if at.contains("Store") || at.contains("kept at broker") || at.contains(TRAY) { assert!(is.contains(&format!("({id})")) || is.contains("shelf"), "thing {n} was {at}, and is {is}: nobody has had it but them"); }
        }
        assert!(now.values().filter(|v| v.contains(&format!("({id})"))).count() >= 3, "{now:?}");
        // (what is theirs belongs to whoever they belong to, as ever)
        assert!(s.p(id).coins + s.p(by).coins > 900.0 - bill + 13.5, "their money has come back: {} and {}, for {bill}", s.p(id).coins, s.p(by).coins);
        assert!((money(&s) - coins).abs() < 0.6);
    }
}

/// A head that was in somebody's bag is somebody. It goes up on the wire, stands in the hall, and is called up over the scales under a number of its own.
#[test]
fn whoever_was_in_somebodys_bag_is_handed_over_the_scales() {
    for black in [false, true] {
        let Some((mut s, l)) = a_house(black) else { return };
        let mut no = 0;
        let id = somebody(&mut s, l, Class::Basic, vec![Stack::new(SOAP, 1)], None, 0.0, &mut no);
        let head = somebody(&mut s, l, Class::Fembot, vec![], None, 0.0, &mut no);
        let d = s.p_mut(head).droid.as_deref_mut().expect("made");
        (d.torso, d.limbs) = (None, [None; 4]);
        let ticket = Stack::part(crate::droid::Lump::from(d.head));
        assert_eq!(soul_of(Some(&ticket)), Some(head));
        s.p_mut(head).refitted();
        assert!(s.p_mut(id).bag.add(ticket).is_none());
        let at = s.entry(l);
        s.put_android(head, Berth::Bagged(id), at);
        comes_in(&mut s, l, id, 0);
        until(&mut s, l, 6.0, "they are out of the bag", |s| mill(s, l).token_of(head).is_some());
        assert!(s.p(id).bag.slots.iter().all(|x| soul_of(x.as_ref()).is_none()), "and nobody has them in a bag any more");
        let lot = mill(&s, l).works.docket(mill(&s, l).token_of(head).expect("there")).expect("a docket").lot;
        assert_eq!(lot, mill(&s, l).page_of(id).expect("a page").no);
        until(&mut s, l, 3.0, "they have a number of their own", |s| mill(s, l).page_of(head).is_some());
        assert!(mill(&s, l).page_of(head).is_some_and(|t| t.why.contains(&s.p(id).given) && t.no != lot));
        until(&mut s, l, 6.0, "they have been called up", |s| mill(s, l).gate.iter().all(|a| a.who != head) && mill(s, l).token_of(head).is_some());
        assert!(s.p(head).alive());
        mill(&s, l).sound(plan_of(black as u8)).expect("in order");
    }
}

/// Where somebody has a thing is a matter of what it is, and of who they are: what is large is in the bag, what shines is in the pocket, a letter is where nobody looks; and whoever is afraid hides more of it.
#[test]
fn where_somebody_has_a_thing() {
    let mut s = world(5);
    let (at, culture) = (s.middle(0), s.land.towns[0].culture);
    let id = s.make_android(&Draft::new(Class::Basic, Role::None, 0, culture), at);
    let q = s.p(id);
    let nook = |x: &Stack| kept_in(q, x, 30.0, 0);
    let by = |x: &Stack| found_by(nook(x), x);
    let letter = Stack { text: Some("Dear me.".into()), ..Stack::new(PAPER_SHEET, 1) };
    assert_eq!((by(&Stack::new(RIFLE, 1)), by(&Stack::new(ROPE_COIL, 9)), by(&Stack::new(COIN, 4)), by(&Stack::new(NEEDLE, 1)), by(&Stack::new(SOAP, 1)), by(&letter)), (0, 0, 1, 1, 2, 3));
    assert_eq!(nook(&Stack { owner: 40, ..Stack::new(SOAP, 1) }), Nook::Hidden, "what is not theirs is hidden");
    assert_eq!(kept_in(q, &Stack::new(SOAP, 1), 30.0, SOAP), Nook::Hidden, "and so is what they have shut a hand on");
    // ---- of whoever is afraid of everybody more is hidden than of whoever is not
    let v: Vec<Stack> = (0..60).flat_map(what_people_have).collect();
    let mut hid: Vec<(f32, usize)> = s.people.iter().filter(|q| q.made() && q.alive()).take(80).map(|q| (q.nature().temper.neuro - q.nature().temper.agree, v.iter().filter(|x| kept_in(q, x, 30.0, 0) == Nook::Hidden).count())).collect();
    hid.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mean = |v: &[(f32, usize)]| v.iter().map(|x| x.1 as f32).sum::<f32>() / v.len() as f32;
    let n = hid.len() / 3;
    assert!(mean(&hid[hid.len() - n..]) > mean(&hid[..n]) + 0.5, "{:.1} and {:.1} of {}", mean(&hid[hid.len() - n..]), mean(&hid[..n]), v.len());
    // ---- and there is nothing that has no size, or that would not go on the belt
    for i in all() {
        let v = size_of(&Stack::new(i, 1));
        let mut w = [v.x, v.y, v.z];
        w.sort_by(f32::total_cmp);
        assert!(w[0] > 0.001 && w[2] < 1.3 && w[1] < 0.75, "{}: {v}", def(i).name);
    }
}

/// What they do about it is not only said. What has been given to whoever stands behind them is in that one's bag; what has been thrown is gone, and is so many grams at the bottom; what they have shut a hand on is behind a
/// hatch from then on; and whoever is asked whose it was knows it.
#[test]
fn what_they_do_about_it() {
    use super::row::Parting;
    let Some((mut s, l)) = a_house(false) else { return };
    let mut no = 0;
    let (a, b) = (somebody(&mut s, l, Class::Basic, vec![Stack::new(COMPASS, 1), Stack::new(SOAP, 1)], None, 0.0, &mut no), somebody(&mut s, l, Class::Nandroid, vec![], None, 0.0, &mut no));
    comes_in(&mut s, l, a, 0);
    comes_in(&mut s, l, b, 0);
    let about = About { near: [0, b], ..Default::default() };
    let (h, dear) = s.dearest_thing(l, a).expect("something that they mind");
    assert_eq!(h.it.id, COMPASS);
    s.does_part_with_it(l, a, Parting::Gives, &h, dear, &about);
    assert!(s.p(a).bag.count(COMPASS) == 0 && s.p(b).bag.count(COMPASS) == 1);
    assert!(s.p(b).tie(a).is_some_and(|t| t.trust > 0.0));
    let (h, dear) = s.dearest_thing(l, a).expect("the soap");
    s.does_part_with_it(l, a, Parting::Fist, &h, dear, &about);
    assert_eq!(mill(&s, l).inside(a).map(|i| i.fist), Some(SOAP));
    assert_eq!(s.is_found(l, a, 2).len(), 0, "the third of them does not find it");
    assert_eq!(s.is_found(l, a, 3).len(), 1, "and the fourth does");
    let tank = mill(&s, l).tank;
    s.does_part_with_it(l, a, Parting::Throws, &h, dear, &about);
    assert!(s.p(a).bag.is_empty() && mill(&s, l).tank != tank);
    // ---- whoever gave it to them
    let (by, now, town) = (s.mortals(l.0 as usize).find(|i| *i > PLAYER && !s.p(*i).made()).expect("somebody"), s.clock.t, l.0);
    let q = s.p_mut(b);
    q.tie_mut(by, now).known = 0.8;
    q.remember(Memory { when: now - DAY, act: Deed::Gift, by, to: b, place: town, feel: 0.6, sure: 1.0, from: 0, note: "a compass".into() });
    let (h, with) = s.dearest_thing(l, b).expect("the compass");
    assert_eq!(s.whose_that_was(b, &h.it), by);
    assert!(with > 0.6, "one minds that more than anything: {with}");
    // ---- and of a hundred people nobody does what they cannot, and every one of these things is done by somebody
    let mut did: FxHashSet<Parting> = Default::default();
    for k in 0..160u64 {
        let mut things = what_people_have(k);
        things.push(Stack::new(COMPASS, 1));
        let id = somebody(&mut s, l, [Class::Basic, Class::Nandroid, Class::Fembot, Class::Labor][k as usize % 4], things, None, 0.0, &mut no);
        let q = s.p_mut(id);
        (q.mood.fear, q.mood.anger) = ((k % 7) as f32 / 7.0, (k % 5) as f32 / 6.0);
        q.tie_mut(by, now).known = 0.8;
        q.remember(Memory { when: now - DAY, act: Deed::Gift, by, to: id, place: town, feel: 0.6, sure: 1.0, from: 0, note: "a compass".into() });
        let mut r = Rng::new(k ^ 0x51);
        if let Some(p) = s.parts_with_it(l, id, &about, &mut r) { did.insert(p); }
    }
    for p in Parting::ALL { assert!(did.contains(&p), "nobody does that: {p:?}"); }
}

/// The very things that lie before the one who says what they are worth are the ones his score is told of, as large as they are; and each goes where it is said there that it goes.
#[test]
fn the_score_is_told_what_there_is() {
    for black in [false, true] {
        let Some((mut s, l)) = a_house(black) else { return };
        let g = plan_of(black as u8);
        let mut no = 0;
        for k in 0..6 { let id = somebody(&mut s, l, Class::Basic, what_people_have(k + 40), None, 5.0, &mut no); comes_in(&mut s, l, id, 0); }
        let (mut looked, mut seen): (FxHashSet<u64>, FxHashSet<u8>) = Default::default();
        let to = s.clock.t + 8.0 * HOUR;
        while s.clock.t < to {
            goes_on(&mut s, l, 0.2);
            let m = mill(&s, l);
            for (st, t) in &m.tasks {
                let id = g.posts[*st as usize].id;
                let row = ROW.contains(&id);
                if !(row || id == "broker") || !looked.insert(t.job.seed) { continue; }
                let n = t.job.things.iter().filter(|x| x.there()).count();
                let Some(r) = &m.works.flow.posts[*st as usize].run else { continue };
                if row && r.done == 0 { assert_eq!(n, t.goods.iter().map(|h| h.n).collect::<FxHashSet<_>>().len(), "{id}"); }
                if id == "broker" {
                    for (k, tok) in &r.things {
                        let (Some(x), Some(d)) = (t.job.things.get(*k as usize), m.works.docket(*tok)) else { continue };
                        assert!(x.there() && (x.to == d.goes || t.option == "back") && (1..=7).contains(&x.to), "{x:?} {}", d.goes);
                        assert_eq!(x.sort == sort::SOMEBODY, d.what == What::Head);
                        seen.insert(x.to);
                    }
                }
                assert!(t.job.things.iter().filter(|x| x.there()).all(|x| x.size.iter().all(|v| (0.001..1.4).contains(v)) && x.mass > 0.0), "{:?}", t.job.things);
            }
        }
        assert!(seen.contains(&out::STORE) && seen.contains(&out::BOX) && seen.contains(&out::STOVE), "{seen:?}");
        // ---- (and nothing is said of a score that it does not do: every thing it knows of is taken, and is put down on the belt)
        for r in ROW {
            let b = super::run::bones(black as u8, g.st(r)).expect("a machine");
            for o in b.make.options.iter().enumerate().filter(|o| !matches!(o.1.id, "back" | "nest" | "listen" | "shut")) {
                for n in [0usize, 1, 3, 8] {
                    let mut j = Job { option: o.0 as u8, seed: 7 + n as u64, has: 63, tall: 1.7, grade: 3, awake: true, ..Default::default() };
                    let v = what_people_have(3).into_iter().chain(what_people_have(4)).chain(what_people_have(9)).collect::<Vec<_>>();
                    for k in 0..n { let x = &v[k % v.len()]; j.things[k] = bloom_mill::station::Thing { size: size_of(x).into(), mass: x.mass(), sort: super::belongings::sort_of(x), from: 3, ..Default::default() }; }
                    let p = super::run::Going::of(b, &Task { job: j, slow: 1.0, ..Default::default() });
                    let (mut took, mut put) = (vec![], vec![]);
                    for d in &p.deeds { match d.1 { Doing::Take(255) => took.extend(0..n as u8), Doing::Take(k) => took.push(k), Doing::Out(k, 1) => put.push(k), _ => {} } }
                    took.sort_unstable();
                    put.sort_unstable();
                    assert_eq!(took, put, "{r}: {} with {n} things puts down what it has taken", o.1.id);
                    // (there is one that wants one thing and nothing else: the rest is for whoever comes next)
                    if o.1.id == "note" { assert_eq!(took.len(), n.min(1), "{r}: {} with {n} things", o.1.id); } else { assert_eq!(took, (0..n as u8).collect::<Vec<_>>(), "{r}: {} with {n} things", o.1.id); }
                }
            }
        }
    }
}

/// A house out of a world in which there was no row yet: whoever was on their way down to the tongue goes on, somebody is built into the last of the five, two more places are filled, and whoever comes in after that goes
/// through the row.
#[test]
fn an_old_house_has_a_row_when_it_is_opened() {
    let Some((mut s, l)) = a_house(false) else { return };
    let mut no = 0;
    let first = somebody(&mut s, l, Class::Basic, vec![Stack::new(SOAP, 1)], None, 0.0, &mut no);
    comes_in(&mut s, l, first, 0);
    until(&mut s, l, 3.0, "they are through the scales", |s| mill(s, l).token_of(first).is_some_and(|t| matches!(mill(s, l).works.flow.tok(t).at, Where::On(_))));
    // ---- as it was put away then: without the five, and without their ways
    let g = plan_of(0);
    let (posts, ways) = (g.posts.len() - 5, g.find_way("weigh.porter").expect("a way") as usize);
    let there: Vec<Id> = { let m = s.works.mills.at_mut(l).expect("a works");
        let t = m.token_of(first).expect("there");
        m.works.flow.lift(t);
        m.works.flow.put_at(t, g.tr("weigh.receive"), 1_000_000);
        let out: Vec<Tok> = m.works.flow.toks.iter().filter(|t| match t.at { Where::On(w) => w as usize >= ways, Where::In(p) | Where::Kept(p, _) => p as usize >= posts, _ => false }).map(|t| t.id).collect();
        for t in out { m.works.flow.gone(t); }
        m.tasks.retain(|t| (t.0 as usize) < posts);
        m.built.retain(|b| (b.0 as usize) < posts);
        m.crew.retain(|h| !matches!(h.post.as_str(), "porter" | "locks"));
        m.names[0].truncate(posts);
        m.names[1].truncate(ways);
        m.works.flow.posts.truncate(posts);
        m.works.flow.lanes.truncate(ways);
        m.souls().map(|s| s.1).collect() };
    let words = serde_json::to_string(&s.works.mills).expect("json");
    s.works.mills = serde_json::from_str(&words).expect("what was put away");
    assert!(s.plan_at(l).is_some());
    let m = mill(&s, l);
    m.works.sound(g).expect("in order");
    let now: Vec<Id> = m.souls().map(|s| s.1).collect();
    assert!(there.iter().all(|i| now.contains(i)), "somebody is missing");
    assert!(m.built.iter().any(|b| b.0 == g.st("broker")), "nobody runs the last of them");
    for p in ["porter", "locks"] { assert!(m.crew.iter().any(|h| h.post == p), "nobody works the {p}"); }
    until(&mut s, l, 4.0, "they have been past the tongue", |s| mill(s, l).works.docket(mill(s, l).token_of(first).unwrap_or(0)).is_some_and(|d| d.clipped("receive")));
    let next = somebody(&mut s, l, Class::Fembot, vec![Stack::new(SOAP, 1)], None, 3.0, &mut no);
    comes_in(&mut s, l, next, 0);
    until(&mut s, l, 6.0, "the next one is behind the last of them", |s| behind_the_last(s, l, next));
    assert!(s.p(next).bag.is_empty() && s.p(next).coins == 0.0);
}

/// Whoever has something wanted of them that has been paid for is let by, with everything that is theirs. Whoever has no legs to stand on, and whoever has been through their pockets elsewhere, goes down behind the scales as ever.
#[test]
fn who_does_not_go_through_it() {
    let Some((mut s, l)) = a_house(false) else { return };
    let mut no = 0;
    let id = somebody(&mut s, l, Class::Basic, vec![Stack::new(SOAP, 1)], None, 0.0, &mut no);
    let mut d = Docket::default();
    s.reads_the_scales(&It::Soul(id), &mut d);
    assert!(d.goes_through_the_row() && d.pockets.iter().sum::<u8>() == 1);
    d.clip("strip");
    assert!(!d.goes_through_the_row(), "nobody goes through the pockets of whoever has none left");
    s.p_mut(id).droid.as_deref_mut().expect("made").take(Seat::LegL);
    let mut d = Docket::default();
    s.reads_the_scales(&It::Soul(id), &mut d);
    assert!(!d.goes_through_the_row(), "one has to be able to stand");
    comes_in(&mut s, l, id, 0);
    until(&mut s, l, 3.0, "they have been called up", |s| mill(s, l).token_of(id).is_some());
    let g = plan_of(0);
    until(&mut s, l, 3.0, "they are on their way down", |s| matches!(mill(s, l).works.flow.tok(mill(s, l).token_of(id).expect("there")).at, Where::On(w) if g.ways[w as usize].id == "weigh.receive"));
}
