//! Whether it is so, for whoever comes in from the street with a coat on: that a lever does what is written on it, that the money comes out even, that nobody is found before the wall has turned, and
//! that whatever cannot be done says why not.

use super::bargain::{Brought, Way};
use super::crew::Ways;
use super::desk::{Still, Ticks, Why};
use super::lives::{a_mill, hung, in_there};
use super::own_hands::{has_a_lever, Counter, Desk, Stands, JAM};
use super::shop::Goods;
use super::slips::lot_on;
use super::taste::Bent;
use super::wall::{By, GROUNDS};
use super::*;
use crate::droid::{Berth, Seat};
use crate::life::bay::tests::{both, money, visit};
use crate::life::hands::{Aim, Then, Verb};
use crate::life::item::{goods, Stack, IRON_INGOT, VOICE_BOX};
use crate::life::made::Draft;
use crate::life::person::{Role, PLAYER};
use crate::life::society::tests::world;
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::world::props::p;
use bloom_mill::flow::{Where, BEAT, NO};
use bloom_mill::plan;
use bloom_mill::station::{takes, Choice};
use bloom_mill::works::{once, What};

pub(super) fn somebody(s: &mut Society, town: u16, c: Class) -> Id {
    let (at, culture) = (s.middle(town), s.land.towns[town as usize].culture);
    s.make_android(&Draft::new(c, Role::None, town, culture), at)
}
pub(super) fn mill(st: &Stage, l: Place) -> &Mill {
    st.soc.works.mills.at(l).expect("a works")
}
/// A works of that house with nobody in it but whoever is put there; and the player stands before the station of that name.
pub(super) fn at(house: usize, station: &str) -> (Stage, Place, Arc<Graph>) {
    let mut s = world(5);
    let l = s.lots.keys().copied().filter(|l| s.arch(*l) == crate::civ::arch::RECYCLER && !crate::civ::own::great::is_great(s.drawn(*l)) && s.land.stands(*l) && (s.land.towns[l.0 as usize].lots[l.1 as usize].order.culture == crate::civ::style::KURO) == (house == 1)).min().expect("a works of that house");
    let g = a_mill(&mut s, l);
    let mut st = in_there(s, l, station);
    st.me().coins = 100.0;
    (st, l, g)
}
/// Somebody, or something, has come to the gate of a station.
pub(super) fn comes(st: &mut Stage, l: Place, g: &Graph, s: St, it: It, how: impl FnOnce(&mut Docket)) -> u32 {
    let mut d = Docket { ..Docket::default() };
    st.soc.reads_the_scales(&it, &mut d);
    d.framed = matches!(d.what, What::Body | What::Trunk);
    st.soc.works.mills.next_lot += 1;
    d.lot = st.soc.works.mills.next_lot;
    how(&mut d);
    let who = Cargo { docket: d.clone(), it: it.clone() }.who();
    let (now, name) = (st.soc.clock.t, who.map_or(String::new(), |i| st.soc.p(i).given.clone()));
    let m = st.soc.works.mills.at_mut(l).expect("a works");
    let way = g.ways_in(s).find(|w| match g.ways[*w as usize].kind { bloom_mill::flow::Kind::Rail => d.framed, _ => !d.framed }).or(g.ways_in(s).next()).expect("a way in");
    let um = g.ways[way as usize].um;
    let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d.clone(), it });
    m.works.flow.put_at(t, way, um);
    if let Some(who) = who {
        m.lots.push(Ticket { no: d.lot, who, name, when: now, paid: 20.0, ..Ticket::default() });
        st.soc.p_mut(who).droid.as_deref_mut().expect("made").berth = Berth::Line(key(l), t);
    }
    t
}
/// They have been through their pockets, and have a letter: nobody gets as far as that without.
fn has_been(d: &mut Docket) {
    for c in ["weigh", "receive", "hang", "strip", "sorter"] { d.clip(c); }
}
fn desk(st: &mut Stage, l: Place, id: &str) -> Desk {
    st.desk_there(l, id).expect("a desk")
}
/// The works goes on for so many of its own seconds, and nothing else does.
pub(super) fn seconds(st: &mut Stage, l: Place, n: f32) {
    let step = |s: &mut Society| { let m = s.works.mills.at(l).expect("a works"); if m.zero.2 > 0.0 { m.zero.2 as f64 } else { 0.016 * s.pace as f64 } };
    let mut left = n;
    while left > 0.0 {
        let k = step(&mut st.soc);
        st.soc.clock.t += k * left.min(1.0) as f64;
        st.soc.runs_on(l, st.soc.clock.t);
        left -= 1.0;
    }
}

/// One comes to the gate, and nothing happens as long as somebody has a hand on the desk; then it is pulled, and it is done to them that is written under that lever, and not by the house.
#[test]
fn a_lever_does_what_is_written_under_it() {
    let (mut st, l, g) = at(0, "header");
    let s = g.st("header");
    let who = somebody(&mut st.soc, l.0, Class::Nandroid);
    let d = desk(&mut st, l, "header");
    assert_eq!((d.stands, d.within.len(), d.waits.len()), (Stands::Idle, 0, 0));
    assert!(d.notches.iter().all(|n| n.why.is_some()), "there is nobody to do it to");
    comes(&mut st, l, &g, s, It::Soul(who), |d| { (d.letter, d.begun) = (Letter::H, true); has_been(d); });
    for _ in 0..20 { st.has_hold_of(l, "header", true); seconds(&mut st, l, 2.0); }
    let d = desk(&mut st, l, "header");
    assert_eq!((d.stands, d.waits.first().map(|c| c.who)), (Stands::Waits, Some(who)), "there is a hand on the lever: {}", d.words);
    let n = d.notches.iter().find(|n| n.why.is_none()).expect("something can be done").clone();
    st.pulls_there(l, "header", n.id, 0.0).expect("it goes down");
    let d = desk(&mut st, l, "header");
    assert_eq!((d.stands, d.option, d.hand, d.within.first().map(|c| c.who)), (Stands::Works, Some(n.id), PLAYER, Some(who)));
    assert!(mill(&st, l).task(s).is_some_and(|t| t.hands == PLAYER && t.option == n.id));
    // (the slip hangs out of its side, once, and it says what is being done to whom)
    let slip = d.slip.clone().expect("a slip");
    assert!(!slip.taken && slip.lines.iter().any(|t| t.contains(&n.name.to_uppercase())) && slip.lines.iter().any(|t| t.contains(&st.soc.p(who).given)), "{:?}", slip.lines);
    st.tears_off_there(l, "header").expect("it comes off");
    assert!(st.tears_off_there(l, "header").is_err(), "there is one copy");
    assert!(st.soc.p(PLAYER).bag.iter().any(|x| x.id == goods(p::DESK_SLIP) && x.text.as_deref().is_some_and(|t| t.contains(&st.soc.p(who).given))));
    // ---- it is at work, and one thing goes after the other
    assert_eq!(st.pulls_there(l, "header", n.id, 0.0), Err("It is at work. One thing after the other.".into()));
    seconds(&mut st, l, d.long + 20.0);
    assert!(st.soc.p(who).droid.as_deref().is_some_and(|d| d.torso.is_none()), "their head is off");
    crate::life::made::tests::in_order(&st.soc);
}

/// For every station of either house, every sort of thing that can stand at its gate, and every lever: one that says nothing against it goes down, and one that says why not does nothing at all
/// and says the same again.
#[test]
fn whatever_cannot_be_pulled_says_why() {
    let mut said: std::collections::BTreeMap<String, u32> = Default::default();
    let (mut went, mut not) = (0, 0);
    for house in 0..2 {
        let (mut st, l, g) = at(house, "header");
        st.creative = true;
        for post in g.posts.clone() {
            let Some(make) = bloom_mill::station::by_id(post.make) else { continue };
            let s = g.st(post.id);
            for sort in if house == 0 { &["nobody", "body", "off", "bare", "head", "limb", "trunk"][..] } else { &["body", "head", "trunk"] } {
                // (nobody ever comes to the wall of drums, but on their own feet)
                if *sort != "nobody" && g.ways_in(s).next().is_none() { continue; }
                // (whoever has been made for it stays in the town; the works is as it was before)
                let was = mill(&st, l).clone();
                let one = |st: &mut Stage, take: &[Seat]| { let i = somebody(&mut st.soc, l.0, Class::Nandroid); for q in take { st.soc.p_mut(i).droid.as_deref_mut().expect("made").take(*q); } i };
                match *sort {
                    "body" => { let i = one(&mut st, &[]); comes(&mut st, l, &g, s, It::Soul(i), |d| d.begun = true); }
                    "off" => { let i = one(&mut st, &[]); st.soc.switch_android(i, false, 0); comes(&mut st, l, &g, s, It::Soul(i), |d| d.begun = true); }
                    "bare" => { let i = one(&mut st, &Seat::LIMBS); comes(&mut st, l, &g, s, It::Soul(i), |d| d.begun = true); }
                    "head" => { let i = one(&mut st, &[Seat::Torso]); comes(&mut st, l, &g, s, It::Soul(i), |d| d.begun = true); }
                    "limb" | "trunk" => { let i = one(&mut st, &[]); let x = st.soc.p_mut(i).droid.as_deref_mut().expect("made").take(if *sort == "limb" { Seat::ArmL } else { Seat::Torso }).expect("it had one"); comes(&mut st, l, &g, s, It::Part(x), |d| d.begun = true); }
                    _ => {}
                }
                let d = desk(&mut st, l, post.id);
                let before = mill(&st, l).clone();
                for c in make.options.iter().filter(|c| has_a_lever(&g, make.id, c.id)) {
                    let n = d.notches.iter().find(|n| n.id == c.id).expect("a lever for each");
                    match (&n.why, st.pulls_there(l, post.id, c.id, 0.5)) {
                        (None, Ok(())) => { went += 1; assert!(mill(&st, l).works.flow.posts[s as usize].run.is_some(), "{} {}: nothing has begun", post.id, c.id); }
                        (Some(a), Err(b)) => {
                            not += 1;
                            assert_eq!(*a, b, "{} {} with {sort}", post.id, c.id);
                            assert!(*a != "" && a.ends_with('.') && a.starts_with(char::is_uppercase), "{a}");
                            assert_eq!(before.works.flow, mill(&st, l).works.flow, "{} {}: something has happened", post.id, c.id);
                            *said.entry(a.clone()).or_default() += 1;
                        }
                        (a, b) => panic!("{} {} with {sort}: the page says {a:?}, and the works {b:?}", post.id, c.id),
                    }
                    *st.soc.works.mills.at_mut(l).expect("a works") = before.clone();
                }
                *st.soc.works.mills.at_mut(l).expect("a works") = was;
            }
        }
    }
    for (t, n) in &said { eprintln!("{n:>5}  {t}"); }
    eprintln!("{went} went down, and {not} did not");
    assert!(went > 60 && said.len() >= 7, "{went} of them, {} reasons", said.len());
    // (one that is not meant for somebody like that says so, and does not say it of everything)
    assert!(said.get("Not with this one.").copied().unwrap_or(0) * 4 < not, "it says why");
}

/// There is somebody for every lever: with them at the gate it goes down. The first of each station runs for as long as the desk says, and is over; whoever was in it is in one place afterwards, and
/// what the books say about them has changed. (`TOLD=1` has that done with all of them, and prints a line for each: what was there before, and what has become of it.)
#[test]
fn there_is_somebody_for_every_lever() {
    let told = std::env::var("TOLD").is_ok();
    let (mut never, mut same, mut went): (Vec<String>, Vec<String>, u32) = (vec![], vec![], 0);
    for house in 0..2 {
        let (mut st, l, g) = at(house, "header");
        st.creative = true;
        for post in g.posts.clone() {
            let mut one = false;
            let Some(make) = bloom_mill::station::by_id(post.make).filter(|_| !matches!(post.id, "weigh" | "tally")) else { continue };
            let s = g.st(post.id);
            for c in make.options.iter().filter(|c| has_a_lever(&g, make.id, c.id)) {
                let what = format!("{} {} {}", ["metro", "kuro"][house], post.id, c.id);
                let was = mill(&st, l).clone();
                let how = |st: &Stage, who: Id| -> String {
                    if who == 0 { return String::new(); }
                    let (q, m) = (st.soc.p(who), mill(st, l));
                    let page = m.page_of(who).map_or(String::new(), |t| t.steps.iter().map(|k| super::slips::step_text(&k.1)).collect::<Vec<_>>().join(", "));
                    format!("{}: {}; {}", q.given, st.soc.asks_after(l, who).map_or(String::new(), |f| f.state), page)
                };
                match st.stands_at_the_gate(l, post.id, c.id) {
                    Err(e) => { never.push(format!("{what}: {e} ({})", desk(&mut st, l, post.id).notches.iter().find(|n| n.id == c.id).and_then(|n| n.why.clone()).unwrap_or_default())); }
                    Ok(who) => {
                        let before = how(&st, who);
                        st.pulls_there(l, post.id, c.id, 0.5).unwrap_or_else(|e| panic!("{what}: {e}"));
                        let d = desk(&mut st, l, post.id);
                        assert_eq!((d.stands, d.option), (Stands::Works, Some(c.id)), "{what}");
                        went += 1;
                        let mut t = 0.0;
                        // (and those where two are one afterwards, or one is two)
                        while (told || !one || matches!(c.id, "rejoin" | "pair" | "give" | "moved" | "likeness")) && mill(&st, l).works.flow.posts[s as usize].run.is_some() && t < d.long + 40.0 {
                            if mill(&st, l).works.flow.posts[s as usize].stuck { st.unjams_there(l, post.id, "bar").expect("it lets go"); }
                            st.has_hold_of(l, post.id, true);
                            seconds(&mut st, l, 1.0);
                            t += 1.0;
                        }
                        one = true;
                        let after = how(&st, who);
                        assert!(t < d.long + 40.0, "{what}: it is still at it after {t} seconds, and it said {}", d.long);
                        if let Err(e) = mill(&st, l).sound(&g) { panic!("{what}: {e}"); }
                        if told { eprintln!("{what:<24} {:>5.1} s, {} things\n        {before}\n        {after}", d.long, d.done[1]); }
                        if t > 0.0 && who != 0 && before == after { same.push(what.clone()); }
                    }
                }
                // (the works is as it was; whoever has been made for it stays in the town)
                *st.soc.works.mills.at_mut(l).expect("a works") = was;
                for q in st.soc.people.iter_mut() { if let Some(d) = q.droid.as_deref_mut().filter(|d| d.berth.line().is_some()) { d.berth = Berth::Free; } }
            }
        }
    }
    for t in &never { eprintln!("nobody for {t}"); }
    for t in &same { eprintln!("nothing to be seen of it: {t}"); }
    eprintln!("{went} levers went down; for {} there was nobody", never.len());
    assert!(never.is_empty(), "levers that nobody could ever pull: {never:?}");
}

/// Held in the middle, it stands exactly where it is, with whoever is in it; and let go of, it goes on from there.
#[test]
fn it_is_held_in_the_middle() {
    let (mut st, l, g) = at(0, "header");
    let s = g.st("header");
    let who = somebody(&mut st.soc, l.0, Class::Basic);
    st.creative = true;
    assert_eq!(st.holds_there(l, "header", true), Err("There is nothing going on that one could hold.".into()));
    assert_eq!(st.holds_there(l, "header", false), Err("Nobody is holding it.".into()));
    comes(&mut st, l, &g, s, It::Soul(who), |d| (d.letter, d.begun) = (Letter::H, true));
    let o = desk(&mut st, l, "header").notches.iter().find(|n| n.why.is_none()).expect("one that goes").id;
    st.pulls_there(l, "header", o, 0.5).expect("it goes down");
    seconds(&mut st, l, 4.0);
    let t = desk(&mut st, l, "header").t;
    st.holds_there(l, "header", true).expect("it stops");
    seconds(&mut st, l, 9.0);
    let d = desk(&mut st, l, "header");
    assert!((d.t - t).abs() < 0.2 && d.stands == Stands::Held && d.words.starts_with("It is held."), "{} and then {}: {}", t, d.t, d.words);
    assert_eq!(st.holds_there(l, "header", true), Err("It is held already.".into()));
    assert!(st.pulls_there(l, "header", o, 0.5).is_err());
    st.holds_there(l, "header", false).expect("it goes on");
    seconds(&mut st, l, 3.0);
    assert!(desk(&mut st, l, "header").t > t + 2.0);
}

/// The red one stops everything on that floor, whoever is in anything, and nothing on any other. Nobody can be kept from it.
#[test]
fn the_red_one_stops_the_floor() {
    let (mut st, l, g) = at(0, "header");
    st.soc.works.mills.at_mut(l).expect("a works").guest_mut(PLAYER).out = st.soc.clock.t;
    let floor = g.posts[g.st("header") as usize].floor;
    assert_eq!(st.strikes_there(l, "header", false), Err("It is going.".into()));
    st.strikes_there(l, "header", true).expect("it is struck");
    assert_eq!(mill(&st, l).works.flow.still, vec![floor]);
    assert_eq!(st.strikes_there(l, "header", true), Err("It stands already.".into()));
    for q in g.posts.iter().filter(|q| q.make != "") {
        let d = desk(&mut st, l, q.id);
        assert_eq!(d.stands == Stands::Struck, q.floor == floor, "{}: {:?}", q.id, d.stands);
    }
    st.strikes_there(l, "header", false).expect("and drawn out again");
    assert!(mill(&st, l).works.flow.still.is_empty());
}

/// Three ways to deal with what is between its teeth: the bar goes through it, and somebody is a grade worse for that; turned back, they are as they were; and rung for, somebody comes, if there is
/// somebody.
#[test]
fn something_is_between_its_teeth() {
    for (how, _, _) in JAM {
        let (mut st, l, g) = at(0, "header");
        st.creative = true;
        let s = g.st("header");
        let who = somebody(&mut st.soc, l.0, Class::Nandroid);
        assert_eq!(st.unjams_there(l, "header", how), Err("There is nothing between its teeth.".into()));
        comes(&mut st, l, &g, s, It::Soul(who), |d| (d.letter, d.begun) = (Letter::H, true));
        let o = desk(&mut st, l, "header").notches.iter().find(|n| n.why.is_none()).expect("one that goes").id;
        st.pulls_there(l, "header", o, 0.5).expect("it goes down");
        seconds(&mut st, l, 2.0);
        st.soc.works.mills.at_mut(l).expect("a works").works.flow.posts[s as usize].stuck = true;
        assert_eq!(desk(&mut st, l, "header").stands, Stands::Stuck);
        let grades = |st: &Stage| -> i32 { st.soc.p(who).droid.as_deref().expect("made").all().map(|x| x.1.grade as i32).sum() };
        let was = grades(&st);
        let r = st.unjams_there(l, "header", how);
        let stuck = mill(&st, l).works.flow.posts[s as usize].stuck;
        match how {
            "bar" => { assert!(r.is_ok_and(|t| t.contains("went through")) && !stuck); assert_eq!(grades(&st), was - 1); assert!(st.soc.p(who).tie(PLAYER).is_some_and(|t| t.trust < 0.0)); }
            "back" => { assert!(r.is_ok() && !stuck); assert_eq!(grades(&st), was); seconds(&mut st, l, 3.0); assert_ne!(desk(&mut st, l, "header").within.first().map(|c| c.who), Some(who), "it has let go of them"); }
            // (there is nobody there who works there)
            _ => { assert_eq!(r, Err("It rings, and nobody comes. There is nobody on this floor who is awake.".into())); assert!(stuck); }
        }
    }
}

/// How one has turned the dial is in what is done: as fast as it goes there is nothing cruel about it, and slowly there is.
#[test]
fn the_dial_is_in_the_job() {
    let mut had = vec![];
    for slow in [0.0, 1.0] {
        let (mut st, l, g) = at(0, "header");
        st.creative = true;
        let who = somebody(&mut st.soc, l.0, Class::Nandroid);
        comes(&mut st, l, &g, g.st("header"), It::Soul(who), |d| (d.letter, d.begun) = (Letter::H, true));
        let o = desk(&mut st, l, "header").notches.iter().find(|n| n.why.is_none()).expect("one that goes").id;
        st.pulls_there(l, "header", o, slow).expect("it goes down");
        had.push(mill(&st, l).task(g.st("header")).expect("at work").job.cruel);
    }
    assert!(had[0] < 0.1 && had[1] > 0.9, "{had:?}");
}

/// Whoever has the lever there has something to say about it. The one who goes by the sheet will not have a stranger at it; the others let them; and whoever has been shown out that day has not
/// come back for nothing.
#[test]
fn whoever_works_there_may_not_have_it() {
    let mut had = vec![];
    for bent in [Bent::Exact, Bent::Fond, Bent::Sour, Bent::Soft, Bent::Keen] {
        let (mut st, l, g) = at(0, "pull");
        let s = g.st("pull");
        let hand = somebody(&mut st.soc, l.0, Class::Basic);
        st.soc.works.mills.at_mut(l).expect("a works").crew.push(Hand { id: hand, post: "pull".into(), at: Some(s), relish: 0.6, bored: 0.0, ways: Ways { bent, ..Ways::default() } });
        let at = st.you.pos + glam::Vec3::X;
        st.put_here(hand, at);
        st.soc.p_mut(hand).at = at.into();
        let who = somebody(&mut st.soc, l.0, Class::Nandroid);
        comes(&mut st, l, &g, s, It::Soul(who), |d| { (d.letter, d.begun) = (Letter::B, true); has_been(d); });
        let d = desk(&mut st, l, "pull");
        assert!(d.hand == hand && d.hands.contains(&st.soc.p(hand).given), "{}", d.hands);
        let Some(o) = d.notches.iter().find(|n| n.why.is_none()).map(|n| n.id) else { panic!("nothing goes at the pull: {:?}", d.notches) };
        if st.get(hand).is_none() { panic!("nobody is seen at the lever"); }
        let r = st.pulls_there(l, "pull", o, 0.5);
        had.push((bent, r.is_ok()));
        if bent == Bent::Exact {
            assert!(r.clone().is_err_and(|t| t.contains(&st.soc.p(hand).given) && t.ends_with('\u{201d}')), "{r:?}");
            assert!(mill(&st, l).works.flow.posts[s as usize].run.is_none());
            // ---- somebody who comes every week is on it, in a way
            st.soc.works.mills.at_mut(l).expect("a works").guest_mut(PLAYER).days = 4;
            st.pulls_there(l, "pull", o, 0.5).expect("they have got used to one");
        } else if bent == Bent::Sour {
            st.soc.works.mills.at_mut(l).expect("a works").guest_mut(PLAYER).out = st.soc.clock.t;
            assert!(st.holds_there(l, "pull", true).is_err_and(|t| t.contains("shown out")));
        }
    }
    assert_eq!(had.iter().filter(|h| !h.1).map(|h| h.0).collect::<Vec<_>>(), vec![Bent::Exact]);
}

/// From the other end of the house nobody has a hand on anything.
#[test]
fn one_has_to_stand_at_it() {
    let (mut st, l, _) = at(0, "header");
    assert_eq!(st.strikes_there(l, "furnace", true), Err("One would have to stand at it.".into()));
    assert!(st.pulls_there(l, "sorter", "full", 0.5).is_err());
    assert!(mill(&st, l).works.flow.still.is_empty());
    assert_eq!(st.strikes_there(l, "nothing of the sort", true), Err("Nothing stands here that has a desk.".into()));
}

/// Every desk is the desk of the machine that it stands before; the one by the scales is the Intake, and the one by the wall of drums the counting-house.
#[test]
fn every_desk_is_the_desk_of_something() {
    use crate::civ::own::mill::layout;
    for house in 0..2 {
        let (st, l, g) = at(house, "header");
        let room = st.soc.where_it_stands(l).expect("a house");
        for (k, m) in layout(house as u8).machines.iter().enumerate().filter(|m| m.1.make != "") {
            let pos = room.transform_point3(m.desk());
            let q = crate::world::props::Prop { id: 7, kind: p::WORKS_DESK, pos: pos.into(), yaw: 0.0, culture: 2, tier: 2, seed: 1, fill: 1.0, owner: 0 };
            let is = st.counter_at(l, &q, true).expect("a desk of something");
            assert_eq!(is, match m.id { "weigh" => Counter::Intake, "tally" => Counter::Tally, _ => Counter::Desk(k as u8) }, "{}", m.id);
            // (and that is what one reads on it, and the one thing there is to do there)
            let name = bloom_mill::station::by_id(m.make).expect("a machine").name;
            assert_eq!(st.which_desk(&q).map(|t| t.0), Some(format!("the desk of {name}")));
            // (nobody carries it off, whether the house belongs to anybody or not)
            assert_eq!(st.uses(&q), vec![is.verb()], "{}", m.id);
            assert_eq!(g.posts[k].id, m.id);
        }
    }
}

// ---------------------------------------------------------------------------------------- the counters

/// The player at the counter of the municipal house, with somebody of theirs beside them and somebody's arm in their bag.
fn at_the_counter() -> (Stage, Place, Place, Id) {
    let (mut st, w, y) = visit();
    st.soc.works.mills.fitted = true;
    st.soc.works.mills.all.clear();
    assert!(st.soc.has_a_works(y));
    let e = st.soc.entry(y);
    (st.you.pos, st.you.eye) = (e.into(), glam::Vec3::from(e) + glam::Vec3::Y * 1.6);
    st.soc.p_mut(PLAYER).at = e;
    let id = somebody(&mut st.soc, y.0, Class::Nandroid);
    st.soc.give_android(id, PLAYER);
    st.soc.p_mut(id).follows = PLAYER;
    let at = st.you.pos + glam::Vec3::X;
    st.put_here(id, at);
    st.me().coins = 20.0;
    st.soc.towns[y.0 as usize].treasury += 2_000.0;
    (st, w, y, id)
}
fn full(st: &mut Stage) {
    for s in &mut st.soc.p_mut(PLAYER).bag.slots { if s.is_none() { *s = Some(Stack { text: Some("x".into()), ..Stack::new(goods(p::LETTER), 1) }); } }
}

/// Given up for money, left without a name, or kept for a fortnight: not a coin comes into being by it, or goes. What is written on the form is on their page and on the ticket; and whoever
/// is left without a name has none, and no ticket either.
#[test]
fn what_is_signed_is_what_is_done() {
    for how in [Way::Sell, Way::Leave, Way::Keep] {
        let (mut st, _, y, id) = at_the_counter();
        let v = st.brings_there(y);
        let h = v.iter().find(|h| h.what == Brought::Who(id)).expect("somebody is with one").clone();
        assert!(h.why.is_none() && h.pays > 1.0 && h.kg > 10.0, "{h:?}");
        let before = (money(&st.soc), st.soc.p(PLAYER).coins);
        let ticks = Ticks { off: true, days: how == Way::Sell, keep: 5, ..Ticks::default() };
        let r = st.gives_there(y, Brought::Who(id), how, ticks, Why::Mother).expect("it is signed");
        assert!((money(&st.soc) - before.0).abs() < 0.02, "money has come from somewhere, or gone");
        let asks = if how == Way::Keep { 2.0 + 5.0 } else if how == Way::Sell { 7.0 } else { 2.0 };
        let gets = if how == Way::Sell { h.pays } else { 0.0 };
        assert!((r.coins - (gets - asks)).abs() < 0.02 && (st.soc.p(PLAYER).coins - before.1 - r.coins).abs() < 0.02, "{how:?}: {} for {gets} less {asks}", r.coins);
        let m = mill(&st, y);
        let t = m.page_of(id).expect("a page").clone();
        let a = m.gate.iter().find(|a| a.who == id).expect("they stand in the hall").clone();
        assert!(a.calm && st.soc.p(id).droid.as_deref().is_some_and(|d| d.owner == 0));
        let tickets = st.tickets_with_one();
        match how {
            Way::Leave => assert!(t.by == 0 && a.by == 0 && t.paid == 0.0 && r.lot == 0 && tickets.is_empty() && t.why == ""),
            Way::Keep => assert!(t.by == PLAYER && t.kept > st.soc.clock.t + 4.9 * DAY && a.letter == Letter::K && t.paid == 0.0 && tickets.first().map(|t| t.1) == Some(t.no)),
            _ => assert!(t.by == PLAYER && (t.paid - h.pays).abs() < 0.02 && t.why == Why::Mother.text() && t.ticks.days && t.ticks.keep == 0 && tickets.first().map(|t| t.1) == Some(t.no)),
        }
        if let Some((i, no)) = tickets.first() {
            let s = st.soc.p(PLAYER).bag.slots[*i].clone().expect("a ticket");
            let text = s.text.clone().unwrap_or_default();
            assert!(lot_on(&s) == Some(*no) && text.contains(&st.soc.p(id).given) && text.contains("[x] Off"), "{text}");
            assert_eq!(st.shows_a_ticket(y, *i), Ok(*no));
        }
        crate::life::made::tests::in_order(&st.soc);
    }
}

/// Whatever the counter will not do it says why, in a sentence, and nothing is any different afterwards.
#[test]
fn the_counter_says_why_not() {
    let (mut st, _, y, id) = at_the_counter();
    let arm = somebody(&mut st.soc, y.0, Class::Basic);
    let x = st.soc.p_mut(arm).droid.as_deref_mut().and_then(|d| d.take(Seat::ArmL)).expect("an arm");
    st.me().bag.slots[7] = Some(Stack::part(x));
    st.me().bag.slots[8] = Some(Stack::new(IRON_INGOT, 3));
    st.me().bag.slots[9] = Some(Stack::new(goods(p::LETTER), 1));
    let none = Ticks::default();
    let who = Brought::Who(id);
    let was = (money(&st.soc), st.me().bag.clone(), mill(&st, y).gate.len());
    let no = |st: &mut Stage, what: Brought, how: Way, t: Ticks, starts: &str| {
        let e = st.gives_there(y, what, how, t, Why::None).expect_err(starts);
        assert!(e.starts_with(starts), "{e}  (and not: {starts})");
    };
    no(&mut st, Brought::Who(PLAYER), Way::Sell, none, "You have not got that with you.");
    no(&mut st, Brought::Slot(3), Way::Sell, none, "You have not got that with you.");
    no(&mut st, Brought::Slot(9), Way::Sell, none, "You have not got that with you.");
    no(&mut st, Brought::Slot(7), Way::Keep, none, "Parts are not kept.");
    no(&mut st, Brought::Slot(7), Way::Trade(5), none, "One thing is not given for another here.");
    no(&mut st, who, Way::Keep, none, "Kept for how many days?");
    let gone = if st.newer_there(y).is_empty() { "There is no new one to be had" } else { "That one has been sold." };
    no(&mut st, who, Way::Trade(PLAYER), none, gone);
    st.me().coins = 0.5;
    no(&mut st, who, Way::Leave, Ticks { days: true, ..none }, "That comes to \u{a4}5.00.");
    if let Some(n) = st.newer_there(y).last().cloned() { no(&mut st, who, Way::Trade(n.who), none, "That comes to"); }
    st.me().coins = 20.0;
    let here = st.you.pos;
    st.you.pos += glam::Vec3::new(400.0, 0.0, 0.0);
    st.soc.p_mut(PLAYER).at = st.you.pos.into();
    no(&mut st, who, Way::Sell, none, "One would have to go there.");
    st.you.pos = here;
    st.soc.p_mut(PLAYER).at = here.into();
    assert_eq!((money(&st.soc) - was.0).abs() < 0.02 && st.me().bag == was.1, true, "nothing has changed hands");
    assert_eq!(mill(&st, y).gate.len(), was.2);
    // ---- and an arm, and iron, go down the chute
    let coins = st.me().coins;
    let a = st.gives_there(y, Brought::Slot(7), Way::Sell, none, Why::None).expect("they take arms");
    let b = st.gives_there(y, Brought::Slot(8), Way::Sell, none, Why::None).expect("and iron");
    assert!(a.coins > 0.0 && b.coins > 0.0 && (st.me().coins - coins - a.coins - b.coins).abs() < 0.02 && st.me().bag.slots[7].is_none() && st.me().bag.slots[8].is_none());
    assert!((money(&st.soc) - was.0).abs() < 0.02);
    assert!(mill(&st, y).tank[Bulk::Metal as usize] >= 1_000);
}

/// The old one for a new one: the difference is paid, the one who comes stands beside whoever has paid, and has been told which stair; and whoever has no room for a ticket has none.
#[test]
fn the_old_one_for_a_new_one() {
    let (mut st, w, y, id) = at_the_counter();
    let v = st.newer_there(y);
    let Some(n) = v.first().cloned() else { panic!("nobody stands in the window") };
    assert!(v.windows(2).all(|p| p[0].price <= p[1].price) && st.soc.p(n.who).droid.as_deref().is_some_and(|d| d.firm == Some(w)));
    st.me().coins = n.price + 5.0;
    full(&mut st);
    let (was, pays) = (money(&st.soc), st.brings_there(y).iter().find(|h| h.who == id).expect("there").pays);
    let r = st.gives_there(y, Brought::Who(id), Way::Trade(n.who), Ticks::default(), Why::New).expect("it is agreed");
    assert!((r.coins - (pays - n.price)).abs() < 0.02 && r.new == n.who && (money(&st.soc) - was).abs() < 0.02, "{} for {} less {}", r.coins, pays, n.price);
    let q = st.soc.p(n.who);
    assert!(q.follows == PLAYER && q.droid.as_deref().is_some_and(|d| d.owner == PLAYER && d.berth == Berth::Free));
    assert!(!q.wakeful() || q.journal.iter().any(|j| j.text.contains("There was one before me")), "nobody has told it which stair");
    assert_eq!(mill(&st, y).gate.iter().find(|a| a.who == id).map(|a| a.new), Some(n.who), "they stand on the two pans");
    assert!(st.tickets_with_one().is_empty(), "there was no room for it");
    crate::life::made::tests::in_order(&st.soc);
}

/// The Store: whoever asks whether that is the last word pays less, or does not, three times a day at the most; what is agreed on is what is paid; and everything there has a story in which its
/// number is somebody.
#[test]
fn a_price_comes_down_or_it_does_not() {
    let (mut st, _, y, id) = at_the_counter();
    st.soc.is_full_of_people(y);
    st.creative = true;
    st.me().coins = 5_000.0;
    let v = st.store_there(y);
    assert!(v.len() > 10 && v.iter().all(|s| (s.asks - s.stall.coins).abs() < 0.51 && s.stall.coins > 0.0), "{} things", v.len());
    let told = v.iter().filter(|s| s.stall.lot != 0 && mill(&st, y).page(s.stall.lot).is_some_and(|t| s.story.iter().any(|l| l.contains(&t.name)))).count();
    let known = v.iter().filter(|s| s.stall.lot != 0 && mill(&st, y).page(s.stall.lot).is_some()).count();
    eprintln!("{} things, {known} with a page, {told} with a name in their story", v.len());
    for s in v.iter().take(12) { eprintln!("  {} \u{a4}{:.0}: {}", s.stall.name, s.asks, s.story.join(" ")); }
    assert!(known > 3 && told == known);
    for s in &v { for l in &s.story { assert!(l.is_empty() || l.ends_with('.') && l.starts_with(|c: char| c.is_uppercase() || c.is_numeric()) && !l.contains(".."), "{l:?}"); } }
    // ---- there is nobody there to be talked down, or there is
    let keeper = st.soc.lots[&y].staff.iter().copied().find(|i| st.soc.keeps_a_counter(*i).is_some()).expect("a keeper");
    let part = v.iter().find(|s| matches!(s.stall.what, Goods::Part(_)) && s.asks > 3.0).expect("a part").clone();
    let mut asks = part.asks;
    let mut down = 0;
    for _ in 0..3 {
        let (n, less) = st.haggles_there(y, part.stall.what).expect("they can be asked");
        assert!(if less { n < asks - 0.01 } else { (n - asks).abs() < 0.01 }, "{asks}, and then {n}");
        (asks, down) = (n, down + less as i32);
    }
    assert_eq!(st.haggles_there(y, part.stall.what), Err("They have said what it costs. They will not say it again today.".into()));
    eprintln!("{} asked, it came down {down} times, from {} to {asks}", st.soc.p(keeper).given, part.asks);
    let (was, coins) = (money(&st.soc), st.me().coins);
    st.buys_there(y, part.stall.what).expect("it is had");
    assert!((coins - st.me().coins - asks).abs() < 0.02 && (money(&st.soc) - was).abs() < 0.03, "{} was paid for {asks}", coins - st.me().coins);
    assert_eq!(st.buys_there(y, part.stall.what), Err("Somebody else has had it.".into()));
    assert!(st.me().bag.iter().any(|s| s.lump.as_deref().map(|x| x.limb.seed) == part.lump.map(|x| x.limb.seed)));
    // ---- too poor for it, and too full
    let other = st.store_there(y).into_iter().find(|s| matches!(s.stall.what, Goods::Part(_)) && s.asks > 1.0).expect("another");
    st.me().coins = 0.2;
    assert!(st.buys_there(y, other.stall.what).is_err_and(|e| e.contains("you have not got that")) && st.me().coins == 0.2);
    st.me().coins = 500.0;
    full(&mut st);
    assert_eq!(st.buys_there(y, other.stall.what), Err("There is no room left in the bag.".into()));
    assert!((st.me().coins - 500.0).abs() < 1e-3, "and it has cost nothing");
    // ---- held against whoever stands there; and nobody else, and nothing that is not worn
    let mut fits = 0;
    for s in st.store_there(y) {
        match st.tries_there(y, s.stall.what, id) {
            Ok(t) => { fits += 1; assert!(t.words.ends_with('.') && st.with_that_on(y, s.stall.what, id).and_then(|d| d.limb(t.seat).copied()).map(|l| l.seed) == s.lump.map(|x| x.limb.seed), "{}: {}", s.stall.name, t.words); }
            Err(e) => assert!(e.ends_with('.'), "{e}"),
        }
        assert!(st.tries_there(y, s.stall.what, PLAYER).is_err());
    }
    assert!(fits > 3, "{fits} things can be tried on");
}

/// Whoever goes from one of the two houses to the other finds it at work. (What had just been said in the first was looked for in the second, which has one station less, and everything stood still from
/// then on, in the whole world.)
#[test]
fn one_can_go_from_the_one_house_to_the_other() {
    let (mut st, l, g) = at(0, "header");
    let at_kuro = |s: &Society, l: &Place| s.land.towns[l.0 as usize].lots[l.1 as usize].order.culture == crate::civ::style::KURO;
    let other = st.soc.lots.keys().copied().filter(|l| st.soc.arch(*l) == crate::civ::arch::RECYCLER && !crate::civ::own::great::is_great(st.soc.drawn(*l)) && st.soc.land.stands(*l) && at_kuro(&st.soc, l)).min().expect("the other house");
    let h = a_mill(&mut st.soc, other);
    assert!(h.posts.len() < g.posts.len(), "{} stations and {}", h.posts.len(), g.posts.len());
    st.soc.works.mills.told = (0..g.posts.len() as St).map(|s| (s, 1, 0)).collect();
    st.soc.works.mills.watched = Some(other);
    seconds(&mut st, other, 3.0);
    assert!(st.soc.works.mills.told.iter().all(|t| (t.0 as usize) < h.posts.len()) && l != other);
}

/// Whoever waits for the scales does so in the hall, everybody in a place of their own, and not in the door, where whoever comes in from the street would have to climb over them.
#[test]
fn nobody_waits_in_the_door() {
    for house in 0..2 {
        let (mut st, l, _) = at(house, "weigh");
        for _ in 0..9 { let id = somebody(&mut st.soc, l.0, Class::Basic); st.soc.sent_to_the_yard(id, 0, l); }
        let (room, hall) = (st.soc.the_house_stands(l).expect("it stands").inverse(), crate::civ::own::mill::numbers::house(house as u8).intake);
        let all: Vec<glam::Vec3> = mill(&st, l).gate.iter().filter(|a| a.who != 0).map(|a| room.transform_point3(glam::Vec3::from(st.soc.whereabouts(a.who)))).collect();
        assert!(all.len() > 4, "only {} of them have stayed", all.len());
        for (i, p) in all.iter().enumerate() {
            assert!(p.x > hall.0 as f32 + 1.2 && p.x < hall.2 as f32 - 0.2 && p.z > hall.1 as f32 + 1.2 && p.z < hall.3 as f32 - 0.2 && (p.y - 1.0).abs() < 0.1, "house {house}: {p} is not in the hall");
            for q in &all[..i] { assert!((*p - *q).length() > 0.35, "house {house}: two of them stand at {p}"); }
        }
    }
}

/// Whoever has not been called up to the scales yet has only to turn round: thought better of, and paid for, they stand beside one again and come along. If one asks for them from below they wait
/// upstairs. And as long as they stand there it is on their card what whoever signed has had written down.
#[test]
fn whoever_stands_in_the_hall_has_only_to_turn_round() {
    for below in [false, true] {
        let (mut st, _, y, id) = at_the_counter();
        let ticks = Ticks { keep: 3, ..Ticks::default() };
        let lot = st.gives_there(y, Brought::Who(id), Way::Keep, ticks, Why::None).expect("it is signed").lot;
        assert_eq!(st.soc.card_of(y, lot).expect("a card").letter, Letter::K);
        assert_ne!(st.soc.p(id).follows, PLAYER);
        st.me().coins = 300.0;
        if below { st.you.pos.y -= 7.0; }
        let said = st.has_back(y, lot, false).expect("they can be had");
        let q = st.soc.p(id);
        assert!(q.follows == PLAYER && q.droid.as_deref().is_some_and(|d| d.owner == PLAYER && d.berth == Berth::Free), "{said}");
        assert!(said.contains(if below { "upstairs" } else { "handed to you" }), "{said}");
        if !below { let at = st.get(id).map_or(glam::Vec3::from(q.at), |a| a.pos); assert!((at - st.you.pos).length() < 6.0, "{:.1} m away", (at - st.you.pos).length()); }
        assert!(mill(&st, y).gate.iter().all(|a| a.who != id), "they are not called up any more");
        assert!(st.tickets_with_one().is_empty(), "the half has been handed in");
        crate::life::made::tests::in_order(&st.soc);
    }
}

/// Whoever is half a metre each way is one piece, and is paid for as one, whoever is in it: nobody gets rich by selling the same one every morning.
#[test]
fn nobody_gets_rich_with_a_cube() {
    let (mut st, _, y, id) = at_the_counter();
    let whole = st.brings_there(y).iter().find(|h| h.who == id).expect("they are there").pays;
    assert!(st.soc.is_pressed(id, PLAYER, crate::life::works::Leave::Papers, crate::droid::pressed::How::Cube, glam::Vec3::ZERO, 0.0, 7, None));
    let h = st.brings_there(y).into_iter().find(|h| h.who == id).expect("they are there yet");
    let asks = st.soc.worth_there(&It::Soul(id));
    assert!(h.pays > 0.5 && h.pays < asks && h.pays < whole, "{} for what costs {asks} next door, and {whole} before", h.pays);
    let was = st.me().coins;
    st.gives_there(y, Brought::Who(id), Way::Sell, Ticks::default(), Why::None).expect("they take cubes");
    assert!((st.me().coins - was - h.pays).abs() < 0.02, "{} is paid, and {} was offered", st.me().coins - was, h.pays);
}

/// A voice out of the Store is somebody's: it says nine things that they do say, the one after the other, and the number of the lot is none of them.
#[test]
fn a_voice_out_of_the_store_has_nine_things_to_say() {
    let (mut st, _, y, id) = at_the_counter();
    let name = st.soc.p(id).given.clone();
    st.soc.into_the_store(y, Cargo { docket: Docket { lot: 77, ..Docket::default() }, it: It::Ware(Ware::Voice { lot: 77, who: id, name: name.clone() }) });
    st.me().coins = 500.0;
    let v = st.store_there(y).into_iter().find(|s| s.stall.name.contains("voice")).expect("it is on the shelf");
    st.buys_there(y, v.stall.what).expect("it is had");
    let k = st.me().bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.id == VOICE_BOX)).expect("it is in the bag");
    let mut said = std::collections::BTreeSet::new();
    for i in 0..40 {
        st.time = i as f32 * 0.6;
        let Some(Then::Say(t)) = st.by_hand(k, &Aim::None, 0.0) else { panic!("it says something") };
        assert!(t.starts_with('"') && t.contains(&name) && !t.contains("77"), "{t}");
        said.insert(t);
    }
    assert_eq!(said.len(), 9, "{said:?}");
}

/// The list of dues lies in a pile, and one of them is enough.
#[test]
fn one_list_is_enough() {
    let (mut st, _, y, _) = at_the_counter();
    st.takes_the_dues(y).expect("there is a pile of them");
    assert_eq!(st.takes_the_dues(y), Err("You have one of those already.".into()));
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    full(&mut st);
    assert_eq!(st.takes_the_dues(y), Err("There is no room left in the bag.".into()));
}

// ---------------------------------------------------------------------------------------- the counting-house

/// Nobody is found before the wall has run through them all; it is asked one thing at a time; and where there is no current it does not turn, and says so.
#[test]
fn the_wall_takes_its_time() {
    let (mut st, l, g) = at(0, "tally");
    let v: Vec<Id> = [Class::Nandroid, Class::Basic, Class::Labor].into_iter().map(|c| somebody(&mut st.soc, l.0, c)).collect();
    hung(&mut st.soc, l, &g, "loop7.2", &v, 0);
    let name = st.soc.p(v[1]).given.clone();
    assert!(st.the_wall_says(l).is_none(), "nobody has asked");
    for (words, by, says) in [("", By::Name, "A name. Any of it will do."), ("  ", By::Looks, "What did they look like?"), ("rosalind", By::Number, "It wants a number."), ("", By::Whose, "Whose were they?")] { assert_eq!(st.asks_the_wall(l, words, by), Err(says.into())); }
    st.asks_the_wall(l, &name, By::Name).expect("it turns");
    assert_eq!(st.asks_the_wall(l, "somebody", By::Name), Err("It is turning. One question after the other.".into()));
    let (mut t, mut seen) = (0, false);
    let w = loop {
        let w = st.the_wall_says(l).expect("somebody has asked");
        if w.done { break w; }
        assert!(w.found.is_empty() && w.why.is_none(), "nobody knows yet");
        seen |= w.long > 0.0;
        seconds(&mut st, l, 1.0);
        t += 1;
        assert!(t < 60, "it never ends");
    };
    assert!(seen && t >= 4, "after {t} seconds");
    assert_eq!(w.found.first().map(|f| f.who), Some(v[1]));
    // ---- the current is off in the middle of it
    st.asks_the_wall(l, &name, By::Name).expect("once more");
    seconds(&mut st, l, 2.0);
    st.throws_a_main(l, bloom_mill::flow::circuit::UPPER, true).expect("it is thrown");
    seconds(&mut st, l, 40.0);
    let w = st.the_wall_says(l).expect("asked");
    assert!(!w.done && w.why.as_deref() == Some("The drums do not turn. There is no current here."), "{w:?}");
    assert!(st.pulls_the_hooter(l).is_err() && st.sets_what_is_due(l, 1).is_err() && st.closes_the_books(l).is_err());
    st.throws_a_main(l, bloom_mill::flow::circuit::UPPER, false).expect("and put back");
    assert_eq!(st.throws_a_main(l, bloom_mill::flow::circuit::UPPER, false), Err("It is on.".into()));
    assert_eq!(st.throws_a_main(l, bloom_mill::flow::circuit::CHUTES, true), Err("What falls, falls. There is no switch for that.".into()));
}

/// By a name or half of one, by the number, by what they looked like, by whose they were: the same one is found every time, and nobody is who was never there.
#[test]
fn they_are_found_by_whatever_is_known_of_them() {
    let (mut s, _, y) = both();
    s.works.mills.fitted = true;
    s.works.mills.all.clear();
    assert!(s.has_a_works(y));
    s.is_full_of_people(y);
    let pages: Vec<Ticket> = s.works.mills.at(y).expect("a works").lots.iter().rev().filter(|t| t.who != 0).take(24).cloned().collect();
    assert!(pages.len() > 12);
    for t in &pages {
        let has = |v: Vec<super::desk::Found>| v.iter().any(|f| f.who == t.who);
        assert_eq!(s.looks_through(y, &format!("lot {}", super::slips::lot_no(t.no)), By::Number).first().map(|f| f.who), Some(t.who));
        let same = s.looks_through(y, &t.name, By::Name);
        assert!(same.len() >= 24 || has(same), "{}", t.name);
        let make = t.head.as_ref().map(|h| h.model().name).unwrap_or_default();
        let v = s.looks_through(y, &format!("a {make}"), By::Looks);
        assert!(v.len() >= 24 || has(v), "{make}");
        if t.by != 0 { let who = s.p(t.by).name(); let v = s.looks_through(y, &who, By::Whose); assert!(v.len() >= 24 || has(v), "{who}'s"); }
    }
    for by in By::ALL { assert!(s.looks_through(y, "zzxq 99999999", by).is_empty() && s.looks_through(y, "", by).is_empty()); }
}

/// What stands on the card is what happens: whoever is said to go to such a place next goes there, and not very much sooner or later than it says; and whoever is found on the drawing is where the
/// works has them.
#[test]
fn what_comes_next_comes_next() {
    let (mut st, l, g) = at(0, "tally");
    let who = somebody(&mut st.soc, l.0, Class::Nandroid);
    hung(&mut st.soc, l, &g, "loop7.2", &[who], 0);
    let lot = mill(&st, l).page_of(who).expect("a page").no;
    let c = st.soc.card_of(l, lot).expect("a card");
    eprintln!("{}: {:?}", c.found.name, c.next.iter().map(|n| (n.name.as_str(), n.secs)).collect::<Vec<_>>());
    assert!(c.at.is_some() && c.floor.is_some() && c.next.len() >= 2 && c.next.windows(2).all(|w| w[0].secs <= w[1].secs));
    let (first, says) = (c.next[0].st, c.next[0].secs);
    let mut t = 0.0;
    loop {
        seconds(&mut st, l, 1.0);
        t += 1.0;
        let m = mill(&st, l);
        let k = m.token_of(who).expect("in it");
        if let Where::In(s) = m.works.flow.tok(k).at { assert_eq!(s, first, "in {}, and not in {}", g.posts[s as usize].id, g.posts[first as usize].id); break; }
        assert!(t < 600.0, "they never get there");
    }
    assert!(t > says * 0.3 - 10.0 && t < says * 2.5 + 30.0, "after {t} seconds, and it said {says}");
    let n = st.soc.the_house_now(l).expect("a drawing");
    let h = crate::civ::own::mill::layout(0);
    for d in &n.dots { assert!((-2.0..36.0).contains(&d.at.x) && (-2.0..40.0).contains(&d.at.z) && (-49.0..9.0).contains(&d.at.y), "{d:?}"); }
    assert_eq!(n.lamps.len(), h.machines.len());
}

/// From the scales as far as Auntie, in either house: whoever is given up is, each time, where it was said before that they would be next.
#[test]
fn from_the_scales_on_it_is_said_where_they_go() {
    for house in 0..2 {
        let (mut st, l, g) = at(house, "weigh");
        let m = st.soc.works.mills.at_mut(l).expect("a works");
        let t = m.works.flow.add(Where::Floor, None, Cargo { docket: Docket { what: What::Frame, ..Docket::default() }, ..Cargo::default() });
        m.works.keep(g.st("hang"), t, None);
        // (one or the other is out by the gate again before anybody has turned round)
        let who = (0..20).find_map(|_| { let i = somebody(&mut st.soc, l.0, Class::Basic); st.soc.sent_to_the_yard(i, 0, l); mill(&st, l).gate.iter().any(|a| a.who == i).then_some(i) }).expect("somebody stays");
        let (mut said, mut was, mut n): (Option<St>, Option<St>, u32) = (None, None, 0);
        for _ in 0..1500 {
            seconds(&mut st, l, 1.0);
            let Some(k) = mill(&st, l).token_of(who) else { continue };
            let Where::In(s) = mill(&st, l).works.flow.tok(k).at else { continue };
            if was == Some(s) { continue; }
            if let Some(x) = said { assert_eq!(g.posts[x as usize].id, g.posts[s as usize].id, "house {house}: what was said, and where they are"); n += 1; }
            let lot = mill(&st, l).page_of(who).expect("a page").no;
            if g.posts[s as usize].make == "hang" { assert!(st.soc.card_of(l, lot).is_some_and(|c| c.next.iter().all(|n| n.st == NO || g.posts[n.st as usize].make != "hopper")), "house {house}: whoever is hung up is not told of the crop"); }
            if g.posts[s as usize].make == "sorter" { break; }
            (said, was) = (st.soc.card_of(l, lot).and_then(|c| c.next.first().map(|n| n.st)), Some(s));
        }
        assert!(n >= 4, "house {house}: only {n} times");
    }
}

/// Whatever letter somebody has, and in either house: of what comes next no place is named twice running, and there is no place for heads in it before the one where the head comes off. (Whoever was to go
/// to the pull in the black one was told so six times.)
#[test]
fn nobody_is_told_the_same_thing_twice() {
    for house in 0..2 {
        let (mut st, l, g) = at(house, "tally");
        let who = somebody(&mut st.soc, l.0, Class::Nandroid);
        let way = g.ways.iter().map(|w| w.id.clone()).find(|w| w.starts_with("loop7.")).expect("a loop");
        hung(&mut st.soc, l, &g, &way, &[who], 0);
        let (lot, k) = (mill(&st, l).page_of(who).expect("a page").no, mill(&st, l).token_of(who).expect("in it"));
        for letter in [Letter::A, Letter::B, Letter::C, Letter::D, Letter::H, Letter::S, Letter::W, Letter::X] {
            let d = &mut st.soc.works.mills.at_mut(l).expect("a works").works.flow.tok_mut(k).c.docket;
            (d.letter, d.begun) = (letter, true);
            has_been(d);
            let c = st.soc.card_of(l, lot).expect("a card");
            let v: Vec<&str> = c.next.iter().map(|n| g.posts.get(n.st as usize).map_or("", |p| p.make)).collect();
            assert!(c.next.windows(2).all(|w| w[0].st != w[1].st), "house {house}, {letter:?}: {v:?}");
            // (and nobody is only a head before they have been in the collar)
            let head = v.iter().position(|m| matches!(*m, "headline" | "exam" | "wipe" | "quiet" | "vault"));
            assert!(head.is_none_or(|k| v[..k].contains(&"header")), "house {house}, {letter:?}: {v:?}");
        }
    }
}

/// They are had back for what is on the card, once; whoever has not got that keeps what they have; and whoever comes too late is told so.
#[test]
fn they_are_had_back_or_it_is_too_late() {
    let (mut st, l, g) = at(0, "tally");
    let v: Vec<Id> = [Class::Nandroid, Class::Basic].into_iter().map(|c| somebody(&mut st.soc, l.0, c)).collect();
    hung(&mut st.soc, l, &g, "loop7.2", &v, 0);
    let lot = |st: &Stage, i: usize| mill(st, l).page_of(v[i]).expect("a page").no;
    let (a, b) = (lot(&st, 0), lot(&st, 1));
    let costs = st.soc.card_of(l, a).expect("a card").found.costs.expect("they can be had");
    st.me().coins = costs - 0.5;
    assert!(st.has_back(l, a, false).is_err_and(|e| e.contains("you have not got that")) && st.me().coins == costs - 0.5);
    assert!(st.has_back(l, a, true).is_err_and(|e| e.contains("cannot be put together")), "there is nothing the matter with them");
    st.me().coins = costs + 1.0;
    let was = money(&st.soc);
    assert!(st.has_back(l, a, false).expect("it is paid for").contains(&st.soc.p(v[0]).given));
    assert!((st.me().coins - 1.0).abs() < 0.02 && (money(&st.soc) - was).abs() < 0.02);
    st.me().coins = 500.0;
    assert_eq!(st.has_back(l, a, false), Err("It has been paid for. They are being called up.".into()));
    assert!((st.me().coins - 500.0).abs() < 1e-3);
    // ---- and they come up over the scales
    let mut t = 0;
    while mill(&st, l).token_of(v[0]).is_some() { seconds(&mut st, l, 5.0); t += 5; assert!(t < 2_000, "they never come"); }
    let (q, page) = (st.soc.p(v[0]), mill(&st, l).page(a).map(|t| t.steps.clone()));
    assert!(q.droid.as_deref().is_some_and(|d| d.owner == PLAYER) && q.follows == PLAYER, "after {t} seconds {} belongs to {:?}, goes after {}; {:?}; orders {:?}; {page:?}", q.given, q.droid.as_deref().map(|d| (d.owner, d.firm, d.berth)), q.follows, st.soc.p(PLAYER).alive(), mill(&st, l).orders);
    eprintln!("they came up after {t} seconds");
    // ---- the other one was not so lucky
    st.kill(v[1], 0, "it was the furnace");
    let e = st.has_back(l, b, false).expect_err("it is too late");
    assert!(e.contains("nobody left"), "{e}");
    let f = st.soc.card_of(l, b).expect("a card all the same");
    assert_eq!(f.found.still, Still::Ended);
    assert!(st.objects_to(l, b, "none").is_err_and(|e| e.contains("nothing to object to")));
    assert!(st.has_back(l, 999_999, false).is_err_and(|e| e.contains("no page")));
}

/// Form nine. It is granted oftener where nobody has signed than where somebody has; there is one a day for each of them; and the third copy is in the bag.
#[test]
fn an_objection_is_heard_on_the_right_grounds() {
    let (mut st, l, g) = at(0, "tally");
    let v: Vec<Id> = (0..3).map(|_| somebody(&mut st.soc, l.0, Class::Nandroid)).collect();
    hung(&mut st.soc, l, &g, "loop7.2", &v, 0);
    let lot = mill(&st, l).page_of(v[0]).expect("a page").no;
    let by = st.soc.mortals(l.0 as usize).find(|i| *i > PLAYER && !st.soc.p(*i).made()).expect("somebody of the town");
    let mut won = [[0; 5]; 2];
    let was = (mill(&st, l).clone(), st.soc.clock);
    // (and every one of them is handed a third copy)
    let again = |st: &mut Stage| { *st.soc.works.mills.at_mut(l).expect("a works") = was.0.clone(); st.soc.works.mills.desks.objected.clear(); st.soc.clock = was.1; st.me().bag.slots.iter_mut().for_each(|s| *s = None); };
    for (k, signed) in [false, true].into_iter().enumerate() {
        for (i, ground) in GROUNDS.iter().enumerate() {
            for day in 0..30 {
                again(&mut st);
                st.soc.clock.t += day as f64 * DAY;
                if signed { st.soc.works.mills.at_mut(l).and_then(|m| m.page_mut(lot)).expect("a page").by = by; }
                won[k][i] += st.objects_to(l, lot, ground.0).expect("it can be handed in") as i32;
            }
        }
    }
    eprintln!("granted of thirty, nobody has signed {:?}, somebody has {:?}", won[0], won[1]);
    assert!(won[0][0] >= 14 && won[1][0] < won[0][0] / 2 && won[0][4] < won[0][0] / 2);
    again(&mut st);
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    let heard = st.objects_to(l, lot, "mistake").expect("it can be handed in");
    let s = st.me().bag.iter().find(|s| s.id == goods(p::WORKS_FORM)).cloned().expect("a third copy");
    let text = s.text.clone().unwrap_or_default();
    assert!(lot_on(&s) == Some(lot) && text.contains(if heard { "GRANTED" } else { "NOTED" }) && text.contains("There has been a mistake."), "{text}");
    if heard { assert!(mill(&st, l).page(lot).is_some_and(|t| t.kept > st.soc.clock.t + 2.9 * DAY)); }
    assert_eq!(st.objects_to(l, lot, "mistake"), Err("It has been objected to today. The second copy has not come back.".into()));
    assert!(st.objects_to(l, lot, "because").is_err_and(|e| e.contains("wants grounds")));
}

/// More is due, or less; the hooter goes once, and the jaws stand still for as long as somebody has their dinner; a floor stands, and the others do not; and all of it.
#[test]
fn whatever_is_pulled_in_the_counting_house() {
    let (mut st, l, g) = at(0, "tally");
    let q = mill(&st, l).quota();
    st.sets_what_is_due(l, 2).expect("more");
    assert_eq!(mill(&st, l).quota(), q * 14 / 10);
    assert_eq!(st.sets_what_is_due(l, 5), Err("It cannot be more than that. There are not enough of them.".into()));
    st.sets_what_is_due(l, -2).expect("less");
    assert_eq!(mill(&st, l).quota(), q * 6 / 10);
    // ---- the hooter
    seconds(&mut st, l, 700.0);
    let jaws = g.st("jaws") as usize;
    st.pulls_the_hooter(l).expect("it goes");
    seconds(&mut st, l, 2.0 * BEAT as f32 / 1000.0);
    assert!(mill(&st, l).works.flow.posts[jaws].halt, "whoever chews has their dinner");
    assert_eq!(st.pulls_the_hooter(l), Err("It has only just gone. Nobody would believe it.".into()));
    // ---- a floor, no such floor, and all of it
    assert_eq!(st.stops_a_floor(l, Some(-13), true), Err("There is no such floor.".into()));
    st.stops_a_floor(l, Some(-21), true).expect("it stands");
    assert_eq!(mill(&st, l).works.flow.still, vec![-21]);
    assert_eq!(st.stops_a_floor(l, Some(-21), true), Err("It stands already.".into()));
    st.stops_a_floor(l, Some(-21), false).expect("it goes");
    st.stops_a_floor(l, None, true).expect("all of it");
    assert!(g.posts.iter().enumerate().filter(|p| p.1.make != "").all(|(k, _)| !mill(&st, l).works.flow.runs(&g, k)));
    st.stops_a_floor(l, None, false).expect("and on again");
    // ---- the books, on paper; and the dials, which are for somebody else
    st.me().bag.slots.iter_mut().for_each(|s| *s = None);
    st.closes_the_books(l).expect("they are closed");
    assert!(st.me().bag.iter().any(|s| s.id == goods(p::WORKS_FORM) && s.text.as_deref().is_some_and(|t| t.contains("made up"))));
    let owner = st.soc.lots[&l].owner;
    if owner != PLAYER { assert!(st.turns_a_dial(l, Dial::Mercy, Some(1.0)).is_err()); }
    st.creative = true;
    st.turns_a_dial(l, Dial::Mercy, Some(0.75)).expect("the overseer has a key");
    assert_eq!(mill(&st, l).works.rules.mercy, 0.75);
}

/// Something in an envelope, once a day for each of them: it is taken, and nobody says what for.
#[test]
fn an_envelope_is_taken() {
    let (mut st, l, g) = at(0, "tally");
    let mut off = 0;
    for k in 0..12 {
        let who = somebody(&mut st.soc, l.0, Class::Nandroid);
        hung(&mut st.soc, l, &g, ["loop7.2", "loop14.1", "loop14.2"][k % 3], &[who], 0);
        let lot = mill(&st, l).page_of(who).expect("a page").no;
        st.me().coins = 6.0;
        let was = money(&st.soc);
        assert_eq!(st.leaves_an_envelope(l, lot, 9.0), Err("You have not got that.".into()));
        st.leaves_an_envelope(l, lot, 5.0).expect("it is taken");
        assert!((st.me().coins - 1.0).abs() < 1e-3 && (money(&st.soc) - was).abs() < 0.02);
        assert!(st.leaves_an_envelope(l, lot, 1.0).is_err(), "there is one on that desk already");
        off += !st.soc.p(who).wakeful() as i32;
        if let Some(t) = mill(&st, l).token_of(who) { st.soc.works.mills.at_mut(l).expect("a works").works.taken(&g, t); }
        st.soc.p_mut(who).droid.as_deref_mut().expect("made").berth = Berth::Free;
    }
    assert!((4..=12).contains(&off), "{off} of twelve were put out for it");
}

/// Whoever has given somebody up has their half of the ticket in a pocket, like anybody else: whoever goes through it finds it, and it is as good in their hand.
#[test]
fn everybody_has_their_half() {
    let (mut s, _, y) = both();
    s.works.mills.fitted = true;
    s.works.mills.all.clear();
    assert!(s.has_a_works(y));
    let (o, q) = s.people.iter().skip(2).filter(|q| q.town == y.0 && q.alive() && q.made()).find_map(|q| { let o = q.droid.as_deref()?.owner; (o > PLAYER && s.p(o).alive() && s.p(o).adult(&s.clock)).then_some((o, q.id)) }).expect("somebody with one");
    s.gives_up(q, o, y, Ticks::default(), Why::Worn).expect("it is theirs to give");
    let lot = s.works.mills.at(y).and_then(|m| m.page_of(q)).expect("a page").no;
    let t = s.p(o).bag.iter().find(|x| lot_on(x) == Some(lot)).cloned().expect("a ticket in their pocket");
    eprintln!("{}", t.text.clone().unwrap_or_default());
    assert!(t.id == goods(p::WORKS_TICKET) && t.text.is_some_and(|t| t.contains(&s.p(q).given)));
    let d = s.docket_of(y, q).expect("and a docket").text.unwrap_or_default();
    eprintln!("{d}");
    assert!(d.contains("received"));
}

#[allow(dead_code)]
fn unused(_: &Choice, _: Then) -> (u8, u8, i8) {
    (takes::BODY, once::GIVEN, plan::floors(0)[0])
}
