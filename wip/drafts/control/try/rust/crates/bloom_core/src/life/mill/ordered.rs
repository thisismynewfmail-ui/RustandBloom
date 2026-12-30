//! Whether that is so in a great house with real people in it: that whoever is brought to be made into something becomes that and nothing else, that nothing is said of it before it is so, that the money comes out even, and that nobody is
//! lost on the way.

use super::bargain::{Brought, Way};
use super::desk::{Still, Ticks, Why};
use super::pickup::{where_that_is, WINDOW};
use super::roads::{arms_for, TAKEN};
use super::wishes::{could_be, no, what_is_over, Come, Stuff, Wished};
use super::*;
use crate::droid::{Berth, Lump, Seat};
use crate::life::bay::tests::{both, visit};
use crate::life::item::Stack;
use crate::life::made::Draft;
use crate::life::person::{Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::life::wrought::wares::{ware, Goes, WARES};
use bloom_mill::flow::Where;
use bloom_mill::plan;
use bloom_mill::plan_great::{FRAMES, TABLES};
use bloom_mill::plan_great_roads::MADE;
use bloom_mill::works::What;

/// A great house on the lot of a town works. (No wall of it is drawn for that: it is only what goes on in there.)
fn a_great_one(s: &mut Society, l: Place, house: u8) {
    s.works.mills.watched = Some(l);
    s.is_a_great_one(l, house);
}
fn mill(s: &Society, l: Place) -> &Mill {
    s.works.mills.at(l).expect("a works")
}
/// So many minutes of its own clock, and everybody and everything is where the books have them.
fn goes_on(s: &mut Society, l: Place, minutes: f32, mut each: impl FnMut(&mut Society)) {
    let step = 5.0 * s.pace as f64;
    for k in 0..(minutes * 12.0) as u32 {
        s.clock.t += step;
        s.runs_on(l, s.clock.t);
        each(s);
        if k % 12 == 0 { is_sound(s, l); }
    }
}
fn is_sound(s: &Society, l: Place) {
    let m = mill(s, l);
    let g = &s.works.mills.plans[&l];
    if let Err(e) = m.sound(g) { panic!("at {}: {e}", m.works.flow.now / 1000); }
    assert_eq!((m.works.frames(), m.works.tables()), (FRAMES, TABLES), "frames and tables, at {} s", m.works.flow.now / 1000);
    for t in &m.works.flow.toks {
        let d = &t.c.docket;
        match (&t.c.it, d.what) {
            (It::Frame, What::Frame | What::Table) | (It::Work(_), What::Work) | (It::Soul(_), What::Body | What::Head | What::Cube | What::Ware) | (It::Ware(_), What::Ware | What::Load) => {}
            (It::Part(_), What::Trunk | What::Limb | What::Head | What::Cube) | (It::Block(_), What::Cube) | (It::Load(_), What::Load | What::Ware | What::Cube) | (It::Pair(..), What::Cube) => {}
            // (in the middle of a job a docket may be ahead of what hangs on it, or behind it)
            _ if matches!(t.at, Where::In(_)) => {}
            (it, what) => panic!("a docket for {what:?} on {it:?}, {:?}", t.at),
        }
        assert_eq!(d.some, t.c.who().is_some() || matches!(&t.c.it, It::Ware(Ware::Made { no, .. }) if s.soul_of(*no).is_some()) || matches!(t.at, Where::In(_)) && d.some, "{:?}: {d:?}", t.c.it);
        for id in t.c.all() { assert_eq!(s.p(id).droid.as_deref().map(|d| d.berth), Some(Berth::Line(key(l), t.id)), "{} is not where the books have them", s.p(id).name()); }
    }
}
fn somebody(s: &mut Society, l: Place, c: Class) -> Id {
    let (at, culture) = (s.middle(l.0), s.land.towns[l.0 as usize].culture);
    let id = s.make_android(&Draft::new(c, Role::None, l.0, culture), at);
    // (whole, and as good as they were made)
    if let Some(d) = s.p_mut(id).droid.as_deref_mut() { for x in Seat::ALL { if let Some(x) = d.limb_mut(x) { x.grade = x.grade.max(3); } } }
    id
}
/// The player stands in a great house, with money, and may do as they like there.
fn before_the_counter(house: u8) -> (Stage, Place) {
    let (mut st, _, y) = visit();
    a_great_one(&mut st.soc, y, house);
    st.creative = true;
    st.me().coins = 5_000.0;
    (st, y)
}
/// Somebody of theirs, of a model that is not too large for anything.
fn theirs(st: &mut Stage, l: Place, c: Class) -> Id {
    for _ in 0..40 {
        let id = somebody(&mut st.soc, l, c);
        let d = st.soc.p(id).droid.as_deref().expect("made");
        let s = Stuff::of_somebody(id, d);
        if s.arms == [true; 2] && s.back && s.kg < 110.0 && s.head < 7.0 && d.gear().legs() {
            st.soc.give_android(id, PLAYER);
            st.soc.p_mut(id).follows = PLAYER;
            return id;
        }
    }
    panic!("nobody like that is made");
}
fn wants(kind: &str) -> Wished {
    Wished { kind: kind.into(), ..Wished::default() }
}
fn come(st: &Stage, l: Place, order: u32) -> Vec<(String, Come)> {
    mill(&st.soc, l).orders.iter().find(|o| o.no == order).map_or(vec![], |o| o.things.iter().map(|t| (t.kind.clone(), t.come)).collect())
}

/// What is taken of somebody at the boxes of a road is what the row says that the thing takes: every field of the chart, and no other. And every thing has a road, and every road's things a row.
#[test]
fn what_is_taken_is_what_is_said_of_it() {
    assert_eq!(TAKEN.len(), WARES.len());
    for w in WARES {
        let t = TAKEN.iter().find(|t| t.0 == w.id).unwrap_or_else(|| panic!("nobody has written down where what of a {} is taken", w.id));
        let m = MADE.iter().find(|m| m.id == w.id).unwrap_or_else(|| panic!("there is no road for a {}", w.id));
        let mut had: Vec<u8> = t.1.iter().flat_map(|x| x.1).copied().filter(|f| *f != 0).collect();
        had.sort_unstable();
        // (what she is by her head alone is taken where she sits down)
        let says: Vec<u8> = w.takes.iter().copied().collect();
        assert_eq!(had, says, "{}", w.id);
        assert_eq!(t.1.iter().any(|x| x.1.contains(&0)), w.arm, "{}: one arm, whichever there is", w.id);
        assert!(t.1.iter().all(|x| (x.0 as usize) < m.stops.len() && !m.stops[x.0 as usize].is_empty()), "{}: something is taken at a box at which nothing is done", w.id);
        assert_eq!(m.awake(), w.awake(), "{}", w.id);
    }
}
/// Who can become what, as it is on the wall behind the counter: with two arms everything; without any only what needs none, unless the house lends one; a head by itself nothing that has to be done by a hand of her own; an arm out of a bag
/// what is made of an arm.
#[test]
fn who_can_become_what() {
    let whole = Stuff { who: 9, arms: [true; 2], back: true, shins: true, kg: 60.0, head: 4.0, quiet: false, flat: false };
    for w in WARES { assert_eq!(could_be(&whole, w.id), Ok(0), "{}", w.id); }
    let one = Stuff { arms: [true, false], ..whole };
    for (k, n) in [("roadster", 1), ("journeyman", 1), ("burden", 1), ("orderly", 1), ("hound", 1), ("lantern", 1), ("latchkey", 0), ("doorward", 0), ("sidearm", 0), ("lodestar", 0), ("scout", 0)] { assert_eq!(could_be(&one, k), Ok(n), "{k}"); }
    let none = Stuff { arms: [false; 2], ..whole };
    for (k, n) in [("hound", 0), ("scout", 0), ("shellback", 0), ("backbone", 0), ("lodestar", 0), ("valuer", 0), ("doorward", 1), ("nightwatch", 1), ("wireless", 1), ("burden", 2), ("orderly", 2), ("journeyman", 2), ("lantern", 2), ("hindsight", 2)] { assert_eq!(could_be(&none, k), Ok(n), "{k}"); }
    for k in ["latchkey", "helve", "stitch", "stick", "brolly", "roadster", "sidearm", "longeye"] { assert!(could_be(&none, k).is_err(), "{k}"); }
    let head = Stuff { who: 9, kg: 4.0, head: 4.0, ..Stuff::default() };
    for w in WARES { assert_eq!(could_be(&head, w.id).is_ok(), w.awake() && !matches!(w.id, "roadster" | "sidearm" | "longeye"), "{}", w.id); }
    assert_eq!(could_be(&Stuff { head: 9.0, ..head }, "scout"), Err(no::STAYS_DOWN));
    let arm = Stuff { arms: [false, true], kg: 4.0, ..Stuff::default() };
    for w in WARES { assert_eq!(could_be(&arm, w.id).is_ok(), w.arm && !w.awake(), "{}", w.id); }
    let trunk = Stuff { back: true, kg: 30.0, ..Stuff::default() };
    for w in WARES { assert_eq!(could_be(&trunk, w.id).is_ok(), matches!(w.id, "shellback" | "backbone"), "{}", w.id); }
    assert!(WARES.iter().all(|w| could_be(&Stuff { flat: true, ..whole }, w.id) == Err(no::A_BLOCK)));
    assert!(could_be(&Stuff { quiet: true, ..whole }, "lantern").is_err() && could_be(&Stuff { quiet: true, ..whole }, "doorward").is_ok());
    // ---- what is over: every arm and every back is taken once
    let over = |k: &str, more: &[&str]| -> Vec<&str> { what_is_over(&whole, k, &more.iter().map(|m| m.to_string()).collect::<Vec<_>>()).into_iter().filter(|o| o.1.is_ok()).map(|o| o.0).collect() };
    assert!(over("lodestar", &[]).contains(&"latchkey") && over("lodestar", &["latchkey"]).contains(&"stick") && !over("lodestar", &["latchkey", "stick"]).contains(&"helve"));
    assert!(!over("lantern", &[]).iter().any(|k| arms_for(k) > 0 && *k != "shellback") && over("lantern", &[]).contains(&"backbone"));
    assert!(!over("hound", &[]).contains(&"shellback") && over("lodestar", &["shellback"]).contains(&"backbone"));
}

/// A great house with a hundred and twenty real people in it goes on for an hour of its own clock: nobody is in two places or in none, no frame and no table is missing, some have ended, and somebody has been made into something.
#[test]
fn a_great_house_goes_on_with_real_people_in_it() {
    for house in [plan::MERIDIAN, plan::KUROGANE] {
        let (mut s, _, y) = both();
        a_great_one(&mut s, y, house);
        let there = mill(&s, y).souls().count();
        is_sound(&s, y);
        let t = std::time::Instant::now();
        goes_on(&mut s, y, 60.0, |_| {});
        let m = mill(&s, y);
        let hung = m.works.hung();
        let ended = m.lots.iter().filter(|t| t.steps.iter().any(|s| matches!(s.1, Step::Ended(_)))).count();
        let made: Vec<String> = s.wrought.values().filter(|w| w.works == y).map(|w| w.kind.clone()).collect();
        println!("house {house}: {there} people in it to begin with, {} after an hour, {hung} hang there; {ended} have ended, {} have been made into something ({}); it took {:.1} s", m.souls().count(), made.len(), made.join(" "), t.elapsed().as_secs_f32());
        assert!(there > 90 && hung > 80 && ended > 5 && made.len() > 8, "{there} {hung} {ended} {}", made.len());
        // (whoever is awake in something is in that and nowhere else)
        for w in s.wrought.values().filter(|w| w.who != 0) { assert_eq!(s.p(w.who).droid.as_deref().and_then(|d| d.into), Some(w.no)); }
    }
}

/// Somebody is brought, and becomes a lantern: signed, hung, begun, made, tried, ready, fetched, one after the other, and nothing goes back in that line. Nothing is paid for them; the money lies with the order until the thing lies behind its
/// door. Until the first cut they can be had back; and after it nobody can. In the end she is in the hand of whoever ordered her.
#[test]
fn somebody_is_ordered_made_and_fetched() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let id = theirs(&mut st, y, Class::Nandroid);
    let name = st.soc.p(id).given.clone();
    let (coins, till) = (st.soc.p(PLAYER).coins, st.soc.till(y));
    // ---- the form does not do it, and says which sheet does
    assert!(st.gives_there(y, Brought::Who(id), Way::Make, Ticks::default(), Why::None).is_err_and(|e| e.contains("green")));
    assert!(st.gives_there(y, Brought::Who(id), Way::Keep, Ticks { keep: 3, ..Ticks::default() }, Why::None).is_err());
    let sheet = st.wishes_there(y, Brought::Who(id), &[]).expect("a green sheet");
    assert!(sheet.why.is_none() && sheet.rows.len() == WARES.len() && sheet.name == name);
    let w = Wished { keeps: true, plate: "Hallway".into(), ..wants("lantern") };
    let r = st.signs_the_green_sheet(y, Brought::Who(id), &w, Why::New).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.coins, -12.0, "ten, and two for the name");
    assert!((st.soc.till(y) - till).abs() < 0.01, "it is not the house's yet");
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    let half = |st: &Stage| st.soc.p(PLAYER).bag.iter().find(|s| super::slips::lot_on(s) == Some(r.lot)).and_then(|s| s.text.clone()).unwrap_or_default();
    assert!(half(&st).contains("a lantern: ordered"), "{}", half(&st));
    // ---- on its way: every state after the one before it, and nothing said that is not so
    let (mut seen, mut had) = (vec![Come::Signed], false);
    goes_on(&mut st.soc, y, 75.0, |s| {
        let Some(t) = mill(s, y).orders.iter().find(|o| o.no == order).and_then(|o| o.things.first()).cloned() else { return };
        if seen.last() != Some(&t.come) { assert!(*seen.last().expect("one") < t.come, "from {:?} back to {:?}", seen.last(), t.come); seen.push(t.come); }
        let word = s.works.word.iter().any(|w| w.1.contains("lantern"));
        assert_eq!(word, t.come == Come::Ready, "{:?}: {:?}", t.come, s.works.word);
        let f = s.asks_after(y, id).expect("a page");
        assert_eq!(f.costs.is_some(), t.come < Come::Begun, "{:?}: {f:?}", t.come);
        if t.come >= Come::Begun && !had { had = true; assert!(s.thinks_better_before_the_cut(PLAYER, y, id).is_err()); }
        if t.come == Come::Ready { assert_eq!(f.still, Still::Made); }
    });
    println!("{seen:?}");
    assert!(seen.contains(&Come::Hung) && seen.contains(&Come::Begun) && seen.contains(&Come::Tried) && seen.last() == Some(&Come::Ready), "{seen:?}");
    assert!((st.soc.till(y) - till - 12.0).abs() < 400.0 && (st.soc.p(PLAYER).coins - (coins - 12.0)).abs() < 0.01);
    // ---- it lies there, and there is a page about it: she, her own two arms, and her name on the plate
    let t = mill(&st.soc, y).orders.iter().find(|o| o.no == order).expect("an order").things[0].clone();
    let page = st.soc.page(t.no).expect("a page").clone();
    assert_eq!((page.kind.as_str(), page.who, page.to, page.by, page.plate.as_str(), page.parts.len()), ("lantern", id, PLAYER, PLAYER, "Hallway", 2));
    assert!(page.parts.iter().all(|x| x.first == id), "they are her own hands");
    assert!(half(&st).contains(&where_that_is(t.door)), "{}", half(&st));
    // ---- and it is handed over: not at once, but when the arm has laid the one half to the other
    let said = st.fetches_there(y, order).expect("it lies there");
    assert!(said.contains("half") && st.soc.p(PLAYER).bag.iter().all(|s| s.no() == 0));
    goes_on(&mut st.soc, y, 3.0, |_| {});
    st.hands_out_what_is_theirs();
    assert!(st.soc.p(PLAYER).bag.iter().any(|s| s.no() == t.no), "it is not in one's bag: {:?}", come(&st, y, order));
    assert_eq!(st.soc.soul_of(t.no), Some(id));
    assert_eq!(st.soc.p(id).droid.as_deref().map(|d| (d.berth, d.owner)), Some((Berth::Wrought(t.no), PLAYER)));
    assert!(come(&st, y, order).is_empty() && half(&st).is_empty(), "the order is through, and the half has been given up");
    is_sound(&st.soc, y);
}

/// Every one of the twenty-three, each of somebody else, and all of them signed in one morning: every road reaches Pickup, and there is the real thing behind the door, or the money is back. And nobody stands before a box for ever.
#[test]
fn every_road_hands_over_the_real_thing() {
    let (mut st, y) = before_the_counter(plan::KUROGANE);
    let classes = [Class::Nandroid, Class::Basic, Class::Fembot];
    let mut v: Vec<(u32, &str, Id)> = vec![];
    for (i, w) in WARES.iter().enumerate() {
        let id = theirs(&mut st, y, classes[i % 3]);
        st.signs_the_green_sheet(y, Brought::Who(id), &wants(w.id), Why::None).unwrap_or_else(|e| panic!("{}: {e}", w.id));
        v.push((mill(&st.soc, y).orders.iter().filter(|o| o.by == PLAYER).map(|o| o.no).max().expect("an order"), w.id, id));
    }
    let coins = st.soc.p(PLAYER).coins;
    let mut minutes = 0.0;
    while minutes < 240.0 && v.iter().any(|x| come(&st, y, x.0).iter().any(|c| c.1 < Come::Ready)) { goes_on(&mut st.soc, y, 5.0, |_| {}); minutes += 5.0; }
    let mut back = 0.0;
    for (order, kind, id) in &v {
        let Some(o) = mill(&st.soc, y).orders.iter().find(|o| o.no == *order).cloned() else { println!("{kind}: could not be made"); back += st.soc.fee_for(kind, 3); continue };
        let t = &o.things[0];
        assert_eq!(t.come, Come::Ready, "{kind} after {minutes} minutes");
        let page = st.soc.page(t.no).unwrap_or_else(|| panic!("{kind}: there is no page about it"));
        let w = ware(kind).expect("a row");
        assert_eq!((page.kind.as_str(), page.of, page.who), (*kind, *id, if w.awake() { *id } else { 0 }));
        assert_eq!(page.parts.iter().filter(|x| x.seat.arm()).count(), if *kind == "shellback" { 2 } else { arms_for(kind) as usize }, "{kind}: {:?}", page.parts);
        // (whoever goes about on a body stands there; and whoever has only given an arm for it is somebody else's business by now)
        if let Goes::Walks(models) = w.goes { let d = st.soc.p(*id).droid.as_deref().expect("made"); assert!(d.torso.is_some_and(|x| models.contains(&x.model().id)) && d.into == Some(t.no), "{kind}"); }
    }
    println!("all of them after {minutes} minutes; {back} of it could not be made");
    assert!(minutes < 240.0 && st.soc.p(PLAYER).coins >= coins);
    is_sound(&st.soc, y);
}
/// Several things are ordered of one person: they are made one after the other, she sits there through all of them, and is the last of them herself.
#[test]
fn what_is_over_is_made_first() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let id = theirs(&mut st, y, Class::Basic);
    let w = Wished { more: vec!["backbone".into(), "latchkey".into(), "stick".into()], ..wants("lodestar") };
    let b = st.comes_to_there(y, Brought::Who(id), &w).expect("it can be done");
    assert_eq!(b.things.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["latchkey", "stick", "backbone", "lodestar"]);
    assert_eq!(b.all(), 8.0 + 5.0 + 12.0 + 11.0);
    st.signs_the_green_sheet(y, Brought::Who(id), &w, Why::Rent).expect("signed");
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    let mut when: Vec<(String, f32)> = vec![];
    let mut t = 0.0;
    while t < 200.0 && come(&st, y, order).iter().any(|c| c.1 < Come::Ready) {
        goes_on(&mut st.soc, y, 1.0, |_| {});
        t += 1.0;
        for (k, c) in come(&st, y, order) { if c == Come::Ready && !when.iter().any(|w| w.0 == k) { when.push((k, t)); } }
    }
    println!("{when:?}");
    let o = mill(&st.soc, y).orders.iter().find(|o| o.no == order).cloned().expect("an order");
    let ready: Vec<&str> = o.things.iter().filter(|x| x.come == Come::Ready).map(|x| x.kind.as_str()).collect();
    assert_eq!(when.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ready, "one after the other");
    assert!(ready.len() >= 3 && ready.last() == Some(&"lodestar"), "{:?}", o.things);
    // (all of it of the same person, and two arms of hers, no arm twice)
    let mut arms: Vec<u32> = o.things.iter().filter_map(|x| st.soc.page(x.no)).filter(|p| p.kind == "latchkey" || p.kind == "stick").flat_map(|p| p.parts.iter().map(|x| x.seed)).collect();
    arms.dedup();
    assert_eq!(arms.len(), 2);
}
/// Whatever cannot be made gives the whole fee back, that minute, and says which it was: she has been let out of it on her way there, before the first cut or after it.
#[test]
fn what_cannot_be_made_gives_the_whole_fee_back() {
    for after in [false, true] {
        let (mut st, y) = before_the_counter(plan::MERIDIAN);
        let id = theirs(&mut st, y, Class::Fembot);
        let coins = st.soc.p(PLAYER).coins;
        st.signs_the_green_sheet(y, Brought::Who(id), &Wished { bare: true, more: vec!["backbone".into()], ..wants("lantern") }, Why::None).expect("signed");
        let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
        assert!(st.soc.p(PLAYER).coins < coins);
        let mut n = 0;
        while n < 40 && !come(&st, y, order).iter().any(|c| if after { c.1 >= Come::Begun } else { c.1 >= Come::Hung }) { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
        assert!(mill(&st.soc, y).token_of(id).is_some() && n < 40);
        st.soc.off_the_line(y, id).expect("she is out of it");
        if let Some(d) = st.soc.p_mut(id).droid.as_deref_mut() { d.berth = Berth::Free; }
        st.soc.works.word.clear();
        goes_on(&mut st.soc, y, 0.5, |_| {});
        assert!((st.soc.p(PLAYER).coins - coins).abs() < 0.01, "{} are back, of {coins}", st.soc.p(PLAYER).coins);
        assert!(come(&st, y, order).is_empty() && st.soc.works.word.iter().any(|w| w.1.contains("lantern") && w.1.contains("cannot be made")), "{:?}", st.soc.works.word);
    }
}
/// Whoever thinks better of it before the first cut has them back, for two coins less than what was paid.
#[test]
fn before_the_first_cut_they_can_be_had_back() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let id = theirs(&mut st, y, Class::Basic);
    let coins = st.soc.p(PLAYER).coins;
    st.signs_the_green_sheet(y, Brought::Who(id), &wants("hound"), Why::Cross).expect("signed");
    let mut n = 0;
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    while n < 40 && !come(&st, y, order).iter().any(|c| c.1 >= Come::Hung) { goes_on(&mut st.soc, y, 0.5, |_| {}); n += 1; }
    st.soc.thinks_better_before_the_cut(PLAYER, y, id).expect("it has not been begun");
    assert!((coins - st.soc.p(PLAYER).coins - 2.0).abs() < 0.01);
    goes_on(&mut st.soc, y, 45.0, |_| {});
    assert!(mill(&st.soc, y).token_of(id).is_none() && st.soc.p(id).droid.as_deref().is_some_and(|d| d.owner == PLAYER && d.torso.is_some()), "{:?}", st.soc.asks_after(y, id));
}
/// An arm out of a bag is laid on an empty table, and comes back as a key; and nobody is in it.
#[test]
fn an_arm_out_of_a_bag_comes_back_as_a_key() {
    let (mut st, y) = before_the_counter(plan::KUROGANE);
    let arm = Limb::new(Class::Fembot, 0, Seat::ArmR, 4711);
    let i = { let b = &mut st.me().bag; let i = b.slots.iter().position(|s| s.is_none()).expect("room"); b.slots[i] = Some(Stack::part(Lump::from(arm))); i };
    assert!(st.signs_the_green_sheet(y, Brought::Slot(i), &wants("lantern"), Why::None).is_err());
    st.signs_the_green_sheet(y, Brought::Slot(i), &wants("latchkey"), Why::None).expect("signed");
    assert!(st.soc.p(PLAYER).bag.slots[i].is_none());
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    let mut n = 0;
    while n < 60 && come(&st, y, order).iter().any(|c| c.1 < Come::Ready) { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
    let t = mill(&st.soc, y).orders.iter().find(|o| o.no == order).expect("an order").things[0].clone();
    let p = st.soc.page(t.no).expect("a page");
    assert!(t.come == Come::Ready && p.who == 0 && p.parts.iter().map(|x| x.seed).collect::<Vec<_>>() == [4711], "{t:?} {p:?}");
}
/// At four a bell goes: what nobody has bought goes round, on a table, and is somebody again; and whoever has been made into something three times goes by the slot, and is dead in the books that second.
#[test]
fn whoever_goes_by_the_slot_is_dead_in_the_books_that_second() {
    let (mut s, _, y) = both();
    a_great_one(&mut s, y, plan::MERIDIAN);
    let mut n = 0;
    while s.in_the_window(y).iter().filter(|w| s.soul_of(w.2).is_some()).count() < 4 && n < 90 { goes_on(&mut s, y, 2.0, |_| {}); n += 2; }
    let v: Vec<(u32, Id)> = s.in_the_window(y).iter().filter_map(|w| Some((w.2, s.soul_of(w.2)?))).collect();
    assert!(v.len() >= 4, "only {} stand in the window after {n} minutes", v.len());
    // (one of them has been made into something twice before)
    let old = v[0].1;
    let now = s.clock.t;
    for _ in 0..2 { s.p_mut(old).droid.as_deref_mut().expect("made").past.push(crate::droid::Past { when: now, what: crate::droid::Change::Wrought, seat: None, limb: None, by: 0 }); }
    s.works.mills.at_mut(y).expect("a works").four = (s.clock.t / crate::time::DAY).floor() as i64 - 1;
    // ---- until five minutes to four nothing happens to any of them
    while !(15.5..16.0).contains(&s.clock.hour()) { goes_on(&mut s, y, 0.25, |_| {}); if s.works.mills.at(y).expect("a works").four as f64 >= (s.clock.t / crate::time::DAY).floor() { s.works.mills.at_mut(y).expect("a works").four -= 1; } }
    let there: Vec<(u32, Id)> = s.in_the_window(y).iter().filter_map(|w| Some((w.2, s.soul_of(w.2)?))).collect();
    let (mut dead, mut slot) = (0, vec![]);
    while s.clock.hour() < 16.2 {
        goes_on(&mut s, y, 0.1, |_| {});
        for (_, id) in &there { if !s.p(*id).alive() && !slot.contains(id) { slot.push(*id); dead += 1; } }
    }
    println!("{} stood in the window at four, {dead} went by the slot", there.len());
    for (no, id) in &there {
        assert!(s.page(*no).is_none() || matches!(s.page(*no).expect("a page").ware().goes, Goes::Walks(_)) || s.soul_of(*no).is_none(), "she is a {} still", s.page(*no).expect("a page").kind);
        if s.p(*id).alive() { assert!(mill(&s, y).token_of(*id).is_some(), "{} is nowhere", s.p(*id).name()); } else { assert!(mill(&s, y).lots.iter().rev().find(|t| t.who == *id).is_some_and(|t| matches!(t.steps.last(), Some((_, Step::Ended(_))))), "there is an end of {}, and nobody has written it down", s.p(*id).name()); }
    }
    if there.iter().any(|t| t.1 == old) { assert!(!s.p(old).alive(), "whoever has been made three times goes by the slot"); }
    goes_on(&mut s, y, 20.0, |_| {});
}
/// Somebody of the town, by themselves and unseen: they give up one of theirs and have something made of them, they go for it when it lies there and not before, and they have it, and have written down what that is like.
#[test]
fn somebody_of_the_town_orders_something_and_fetches_it() {
    let (mut s, _, y) = both();
    a_great_one(&mut s, y, plan::MERIDIAN);
    let v: Vec<Id> = s.mortals(y.0 as usize).filter(|i| *i > PLAYER && { let q = s.p(*i); q.adult(&s.clock) && !q.made() && q.role != Role::Stock && q.home.is_some() }).take(60).collect();
    let mut ordered = None;
    for by in v {
        s.p_mut(by).coins = 400.0;
        let id = somebody(&mut s, y, Class::Basic);
        s.give_android(id, by);
        s.p_mut(id).town = y.0;
        let before = s.p(by).coins;
        if let Some(d) = s.has_something_made_of_them(by, id, y, Why::Worn) { assert!((before - s.p(by).coins - d.bill).abs() < 0.01, "{d:?}"); ordered = Some((by, id)); break; }
    }
    let (by, id) = ordered.expect("one in sixty wants something made");
    let o = mill(&s, y).orders.iter().find(|o| o.by == by).cloned().expect("an order");
    println!("{} has ordered {:?} of {}", s.p(by).name(), o.things.iter().map(|t| t.kind.as_str()).collect::<Vec<_>>(), s.p(id).given);
    assert!(s.calls_for_theirs(by, y).is_none(), "there is nothing there yet");
    let mut n = 0;
    while n < 120 && mill(&s, y).orders.iter().find(|x| x.no == o.no).is_some_and(|o| o.things.iter().any(|t| t.come < Come::Ready)) { goes_on(&mut s, y, 1.0, |_| {}); n += 1; }
    assert!(s.works.wants.get(&by).is_some_and(|w| w.aim == crate::life::owners::Aim::Call), "they have heard of it: {:?}", s.works.wants.get(&by));
    assert!(s.calls_for_theirs(by, y).is_some());
    goes_on(&mut s, y, 5.0, |_| {});
    let kinds: Vec<u32> = s.works.mills.handed.iter().filter(|h| h.to == by).map(|h| h.no).collect();
    assert!(!kinds.is_empty() && kinds.iter().all(|no| s.page(*no).is_some_and(|w| w.to == by)), "{kinds:?}");
}
/// Out of the window somebody buys what they have not ordered, for half as much again; and nobody else can have it from then on.
#[test]
fn what_stands_in_the_window_can_be_had_until_four() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let mut n = 0;
    while st.soc.in_the_window(y).is_empty() && n < 90 { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
    let (_, _, no, coins) = *st.soc.in_the_window(y).first().expect("something in the window");
    let w = st.soc.page(no).expect("a page").clone();
    assert_eq!(coins, (st.soc.fee_for(w.ware().id, w.grade) * WINDOW).round());
    let shown = st.store_there(y).into_iter().find(|s| s.stall.what == super::shop::Goods::Made(no)).expect("on a board of the Store");
    assert!(shown.stall.board == "made" && shown.story.iter().any(|t| t.contains("until four")));
    let before = st.soc.p(PLAYER).coins;
    st.buys_there(y, super::shop::Goods::Made(no)).expect("bought");
    assert!((before - st.soc.p(PLAYER).coins - coins).abs() < 0.01 && st.buys_there(y, super::shop::Goods::Made(no)).is_err());
    goes_on(&mut st.soc, y, 4.0, |_| {});
    st.hands_out_what_is_theirs();
    assert_eq!(st.soc.page(no).map(|w| w.to), Some(PLAYER));
}
/// One of the lanterns, and somebody in it, out of that works, in the hands of whoever that is.
fn has_a_lantern(st: &mut Stage, l: Place, to: Id, seed: u32) -> u32 {
    let no = st.soc.is_had_for_nothing("lantern", (Class::Nandroid, 0, seed), 3, 0, to).unwrap_or_else(|e| panic!("{e}"))[0].no();
    let w = st.soc.page_mut(no).expect("a page");
    (w.works, w.to, w.last.1) = (l, to, to);
    no
}
/// There are never more of them about who can speak than it says on the wall. From a hundred on the window sells none any more; from a hundred and twenty on the people of the town have it done silent, or wait. Whoever plays is never refused,
/// and what is theirs is not counted.
#[test]
fn there_are_never_more_about_than_it_says_on_the_wall() {
    use super::pickup::{LICENCE, SHY};
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let folk: Vec<Id> = st.soc.mortals(y.0 as usize).filter(|i| *i > PLAYER && { let q = st.soc.p(*i); q.adult(&st.soc.clock) && !q.made() && q.role != Role::Stock && q.home.is_some() }).take(40).collect();
    for n in 0..SHY as u32 { has_a_lantern(&mut st, y, folk[n as usize % folk.len()], n); }
    has_a_lantern(&mut st, y, PLAYER, 900);
    assert_eq!(st.soc.are_about(y), SHY);
    // ---- the window
    let mut n = 0;
    while !st.soc.in_the_window(y).iter().any(|w| st.soc.soul_of(w.2).is_some()) && n < 90 { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
    let no = st.soc.in_the_window(y).iter().map(|w| w.2).find(|no| st.soc.soul_of(*no).is_some()).expect("somebody in the window");
    st.soc.p_mut(folk[0]).coins = 900.0;
    assert!(st.soc.buys_out_of_the_window(y, folk[0], no).is_err_and(|e| e.contains("silent")));
    st.soc.buys_out_of_the_window(y, PLAYER, no).expect("whoever plays is never refused");
    // ---- and the scales
    for n in SHY as u32..LICENCE as u32 { has_a_lantern(&mut st, y, folk[n as usize % folk.len()], n); }
    assert_eq!(st.soc.are_about(y), LICENCE);
    let mut silent = 0;
    for by in &folk[1..] {
        st.soc.p_mut(*by).coins = 900.0;
        let id = somebody(&mut st.soc, y, Class::Basic);
        st.soc.give_android(id, *by);
        st.soc.p_mut(id).town = y.0;
        if st.soc.has_something_made_of_them(*by, id, y, Why::Worn).is_none() { continue; }
        let o = mill(&st.soc, y).orders.iter().rev().find(|o| o.by == *by).expect("an order");
        assert!(o.things.iter().all(|t| !ware(&t.kind).expect("a row").awake()), "{:?}", o.things);
        silent += 1;
    }
    println!("{silent} of {} had something with nobody in it", folk.len() - 1);
    assert_eq!(st.soc.are_about(y), LICENCE);
    let mine = theirs(&mut st, y, Class::Nandroid);
    st.signs_the_green_sheet(y, Brought::Who(mine), &wants("lodestar"), Why::None).expect("whoever plays is never refused");
}
/// Whoever comes along is seen: it takes a third of the fear off whoever is fond of them, and whoever has reason to be afraid of them has a third more of it; once. Nobody who waits in the street is seen by anybody.
#[test]
fn whoever_comes_along_is_seen() {
    for (like, k) in [(0.6, 2.0 / 3.0), (-0.5, 4.0 / 3.0)] {
        let (mut st, y) = before_the_counter(plan::MERIDIAN);
        let id = theirs(&mut st, y, Class::Nandroid);
        st.signs_the_green_sheet(y, Brought::Who(id), &wants("lodestar"), Why::None).expect("signed");
        let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
        let box_ = st.soc.works.mills.plans[&y].find("usher.a").expect("the ushers");
        let (now, at) = (st.soc.clock.t, st.soc.room_of(y, box_).expect("a room").translation);
        st.soc.p_mut(id).tie_mut(PLAYER, now).like = like;
        st.soc.p_mut(id).mood.fear = 0.6;
        st.soc.works.mills.watched = Some(y);
        st.soc.works.mills.eye = Some(glam::Vec3::from(at) + glam::Vec3::new(40.0, 0.0, 0.0));
        st.soc.somebody_has_come_along(y, box_, order, id);
        assert!((st.soc.p(id).mood.fear - 0.6).abs() < 1e-3, "nobody is there");
        st.soc.works.mills.eye = Some(glam::Vec3::from(at) + glam::Vec3::new(2.0, 1.6, 0.0));
        for _ in 0..2 { st.soc.somebody_has_come_along(y, box_, order, id); }
        assert!((st.soc.p(id).mood.fear - 0.6 * k).abs() < 1e-3, "{like}: {}", st.soc.p(id).mood.fear);
    }
}
/// After six days whoever is in something asks whoever has it to have them taken out of it again: once, and not a second time.
#[test]
fn after_six_days_they_ask_once() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let no = has_a_lantern(&mut st, y, PLAYER, 7);
    let now = st.soc.clock.t;
    for (days, asks) in [(1.0, false), (2.5, false), (6.5, true), (7.0, false), (30.0, false)] {
        st.soc.page_mut(no).expect("a page").made = now - days * crate::time::DAY;
        assert_eq!(st.asks_to_be_taken_out(no, PLAYER).is_some(), asks, "after {days} days");
    }
}
/// It is not quiet behind the little doors: whoever is meant hears one's step and says the number before one has said it, once; and as long as one stands there somebody hums, or says something through the door.
#[test]
fn it_is_not_quiet_behind_the_little_doors() {
    let (mut st, y) = before_the_counter(plan::MERIDIAN);
    let id = theirs(&mut st, y, Class::Nandroid);
    st.signs_the_green_sheet(y, Brought::Who(id), &wants("lodestar"), Why::None).expect("signed");
    let order = mill(&st.soc, y).orders.iter().find(|o| o.by == PLAYER).expect("an order").no;
    let mut n = 0;
    while n < 90 && come(&st, y, order).iter().any(|c| c.1 < Come::Ready) { goes_on(&mut st.soc, y, 1.0, |_| {}); n += 1; }
    assert!(come(&st, y, order).iter().all(|c| c.1 == Come::Ready));
    let s = st.soc.works.mills.plans[&y].find("pickup").expect("the little doors");
    let at = st.soc.room_of(y, s).expect("a room").transform_point3(glam::Vec3::new(-1.3, 0.0, -2.0));
    st.soc.works.mills.watched = Some(y);
    let (mut calls, mut notes) = (vec![], 0);
    for (far, steps) in [(40.0, 50), (0.0, 1200), (40.0, 50), (0.0, 50)] {
        st.you.pos = at + glam::Vec3::X * far;
        for _ in 0..steps {
            st.time += 0.1;
            st.events.clear();
            st.hands_out_what_is_theirs();
            for e in &st.events { match e { crate::life::stage::Event::Call { whose, text, .. } => calls.push((far, *whose, text.clone())), crate::life::stage::Event::Sound { name, .. } if name.starts_with("own.") => notes += 1, _ => {} } }
        }
    }
    println!("{calls:?}, {notes} notes");
    assert!(calls.iter().all(|c| c.0 == 0.0) && calls.iter().filter(|c| c.1 == id).count() >= 2 && notes + calls.len() > 8, "{calls:?}, {notes} notes");
}
