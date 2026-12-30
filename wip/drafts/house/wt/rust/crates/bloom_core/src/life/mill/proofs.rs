//! Whether it is so: nobody is in two places or in none, whoever goes in as somebody comes out as the same somebody, whatever shape they have, and a works goes on for as long as the world does,
//! whatever is done to it.

use super::desk::{Ticks, Why};
use super::run::{bones, plan_of, Going};
use super::*;
use crate::droid::{Berth, Seat};
use crate::life::bay::tests::{both, money};
use crate::life::made::tests::in_order;
use crate::life::person::{Deed, Person, Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::rng::{hash, Rng};
use crate::time::HOUR;
use crate::world::chunk::Store;
use bloom_mill::flow::{circuit, Where};
use bloom_mill::works::What;
use rustc_hash::FxHashSet;

/// A town with a works in it, as it stood on the first morning; and as full as it has always been, if somebody is to have come near. None of the others is run.
fn a_works(full: bool) -> (Society, Place) {
    let (mut s, _, y) = both();
    s.works.mills.fitted = true;
    s.works.mills.all.clear();
    assert!(s.has_a_works(y));
    if full { s.is_full_of_people(y); }
    (s, y)
}
fn mill(s: &Society, l: Place) -> &Mill {
    s.works.mills.at(l).expect("a works")
}
fn droid(s: &Society, id: Id) -> &crate::droid::Droid {
    s.p(id).droid.as_deref().expect("somebody who was made")
}
/// So many of the world's minutes, a step at a time; nothing else in the world goes on.
fn goes_on(s: &mut Society, l: Place, long: f64, step: f64) {
    let to = s.clock.t + long;
    while s.clock.t < to {
        s.clock.t = (s.clock.t + step).min(to);
        s.runs_on(l, s.clock.t);
    }
}
/// Everybody who is in it is there once, and is written down in the town; and is where the books say. Who that is.
fn all_there(s: &Society, l: Place) -> Vec<Id> {
    let m = mill(s, l);
    let g = plan_of(m.house);
    if let Err(e) = m.sound(g) { panic!("{e}"); }
    let mut v = vec![];
    for (tok, id, at) in m.souls() {
        let (q, d) = (s.p(id), droid(s, id));
        assert!(q.alive(), "{} is dead ({}), and hangs at {at:?}", q.name(), q.cause);
        let on_the_wall = matches!(at, Where::Kept(k, _) if g.posts[k as usize].id == "vault") && matches!(d.berth, Berth::Set(..));
        assert!(d.berth == Berth::Line(key(l), tok) || on_the_wall, "{} is at {at:?} by the books, and has {:?}", q.name(), d.berth);
        assert!(q.town == l.0 && s.towns[l.0 as usize].folk.iter().filter(|x| **x == id).count() == 1, "{} is not written down in the town", q.name());
        assert!((d.owner == 0 || m.works.docket(tok).is_some_and(|k| k.letter == Letter::K)) && d.head.soul == id);
        v.push(id);
    }
    for a in m.gate.iter().filter(|a| a.who != 0) {
        assert!(!v.contains(&a.who), "{} is called up, and hangs there", s.p(a.who).name());
    }
    // (and what is in a job is what the job says)
    for (k, p) in m.works.flow.posts.iter().enumerate() {
        let Some(r) = &p.run else { continue };
        for t in r.toks.iter().chain(r.things.iter().map(|t| &t.1)).filter(|t| **t != 0) { assert!(m.works.flow.tok(*t).at == Where::In(k as St), "{}: {t} is not in it", g.posts[k].id); }
    }
    v.sort_unstable();
    v
}
/// Everybody who has ever had a page there: where they are now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Now { Inside, Waiting, Store, Shelf, Works, Out, Dead }
fn where_now(s: &Society, l: Place, id: Id) -> Now {
    let (m, q) = (mill(s, l), s.p(id));
    if !q.alive() { return Now::Dead; }
    let d = droid(s, id);
    let v = [m.token_of(id).is_some(), m.gate.iter().any(|a| a.who == id), m.store.iter().any(|o| matches!(o.it, It::Soul(i) if i == id)), m.crew.iter().any(|h| h.id == id)];
    assert!(v.iter().filter(|x| **x).count() <= 1, "{} is in more than one of these: inside, in the hall, in the Store, on the staff {v:?}", q.name());
    if v[0] { Now::Inside } else if v[1] { Now::Waiting } else if v[2] { Now::Store } else if v[3] { Now::Works } else if d.firm == Some(l) && matches!(d.berth, Berth::Set(..)) { Now::Shelf } else {
        assert!(d.berth.line().is_none(), "{} is on the Line by their own account, and the works does not know them: {:?}", q.name(), d.berth);
        Now::Out
    }
}
/// What nobody and nothing can change about anybody, as long as they are somebody.
fn who_they_are(q: &Person) -> (String, String, u64, u32, f64) {
    let d = q.droid.as_deref().expect("made");
    (q.given.clone(), q.family.clone(), q.genome.dev, d.head.seed, q.born)
}
/// Everything about those who were born that is nobody's business there.
fn the_born(s: &Society) -> Vec<String> {
    s.people.iter().skip(2).filter(|q| !q.made()).map(|q| format!("{} {:?} {:?} {:?} {:?} {:?} {:?} {}", q.name(), q.role, q.home, q.post, q.wear, q.need, q.body, q.stand)).collect()
}
fn a_table(s: &Society, l: Place) -> String {
    let m = mill(s, l);
    let g = plan_of(m.house);
    let kept = |id: &str| g.find(id).map_or(0, |s| m.works.flow.kept(s).count());
    let line = m.works.waiting(true);
    let heads = m.souls().filter(|t| m.works.docket(t.0).is_some_and(|d| d.what == What::Head)).count();
    format!("on the Line {line} (and {} that are nobody's), in the hall {}, heads {heads} (on the wall {}), pegs {}, stack {}, crop {}, Store {}, pages {}, crew {}, orders {}", m.works.waiting(false), m.gate.len(), kept("vault"), kept("pegs"), kept("stacker"), kept("hopper"), m.store.len(), m.lots.len(), m.crew.len(), m.orders.len())
}
/// What stands, and what for: for whoever wants to know why it goes no further.
fn what_stands(s: &Society, l: Place) -> String {
    let m = mill(s, l);
    let g = plan_of(m.house);
    let f = &m.works.flow;
    let frames = f.toks.iter().filter(|t| t.c.docket.framed || t.c.docket.what == What::Frame).count();
    let on_the_line = f.toks.iter().filter(|t| t.c.docket.what == What::Frame && matches!(t.at, Where::On(_))).count();
    let mut v = vec![format!("{frames} frames, {on_the_line} of them go round with nobody in them, {} on the wheel; rush {}; paid for {}", f.kept(g.st("hang")).count(), f.rush, f.toks.iter().filter(|t| t.c.docket.errand == Errand::Owner).count())];
    for (k, p) in g.posts.iter().enumerate().filter(|p| !p.1.make.is_empty()) {
        let q = &f.posts[k];
        if q.run.is_some() && !q.stuck && !q.halt { continue; }
        let door: Vec<String> = f.at_door(g, k as St).iter().map(|d| { let c = &f.tok(d.1).c.docket; format!("{} {:?} {:?} {:?}", g.ways[d.0 as usize].id, c.what, c.letter, c.errand) }).collect();
        let can: Vec<&str> = m.works.offers(g, k as St).iter().map(|o| o.option).collect();
        let full: Vec<&str> = g.ways_out(k as St).filter(|w| f.space(g, *w) == 0).map(|w| g.ways[w as usize].id.as_str()).collect();
        if q.stuck || q.halt || !door.is_empty() { v.push(format!("{}{}{}: at the gate {door:?}, could {can:?}, no room on {full:?}", p.id, if q.stuck { " is stuck" } else { "" }, if q.halt { " is stopped" } else { "" })); }
    }
    let mut on: std::collections::BTreeMap<String, usize> = Default::default();
    for t in f.toks.iter().filter(|t| t.c.docket.framed) { if let Where::On(w) = t.at { *on.entry(format!("{:?} {:?} {:?} to {:?} on {}", t.c.docket.what, t.c.docket.letter, t.c.docket.errand, t.to.map(|s| g.posts[s as usize].id), g.ways[w as usize].id)).or_default() += 1; } }
    v.push(format!("on the Line: {on:?}"));
    v.join("\n    ")
}
fn at_work(s: &Society, l: Place) -> usize {
    mill(s, l).works.flow.posts.iter().filter(|p| p.run.is_some()).count()
}
/// Somebody in the town who has one, and the one they have.
fn owner_and_owned(s: &Society, l: Place) -> (Id, Id) {
    s.people.iter().skip(2).filter(|q| q.town == l.0 && q.alive() && q.made() && !q.prone()).find_map(|q| { let o = q.droid.as_deref()?.owner; (o > PLAYER && s.p(o).alive() && s.p(o).town == l.0).then_some((o, q.id)) }).expect("somebody has one")
}

/// Forty to forty-six hang there (in a small house thirty), a wall of faces, their arms and legs on the pegs next door, a stack of cubes. Every one of them has a name, somebody whom they belonged to, a day on which
/// they were given up and a reason that somebody has written down; and some of those who signed go about in the town, and have not forgotten it either.
#[test]
fn it_is_full_of_people_with_a_past() {
    let (s, y) = a_works(true);
    let m = mill(&s, y);
    let g = plan_of(m.house);
    let v = all_there(&s, y);
    eprintln!("{}: {}", if m.house == 1 { "the black one" } else { "the municipal one" }, a_table(&s, y));
    let kept = |id: &str| m.works.flow.kept(g.st(id)).count();
    let hung = m.works.waiting(true);
    assert!((26..=48).contains(&hung), "{hung} hang there");
    assert!((36..=95).contains(&kept("vault")) && kept("pegs") >= 60 && (18..=44).contains(&kept("stacker")));
    let mut signed: FxHashSet<Id> = FxHashSet::default();
    let mut whys: FxHashSet<String> = FxHashSet::default();
    for id in &v {
        let (q, t) = (s.p(*id), m.page_of(*id).expect("a page about everybody"));
        assert!(!q.given.is_empty() && q.adult(&s.clock) && t.name == q.given && !t.why.is_empty() && t.paid > 0.0 && t.when < s.clock.t && !t.steps.is_empty(), "{t:?}");
        assert!(t.steps.windows(2).all(|w| w[0].0 <= w[1].0), "what happened first is written first: {:?}", t.steps);
        whys.insert(t.why.clone());
        if t.by != 0 {
            signed.insert(t.by);
            let o = s.p(t.by);
            assert!(o.alive() && !o.made() && o.adult(&s.clock) && o.tie(*id).is_some() && q.tie(t.by).is_some(), "{} does not know {}", o.name(), q.name());
        }
    }
    assert!(signed.len() > 20 && whys.len() >= 5, "{} have signed, for {} reasons", signed.len(), whys.len());
    // (whoever is a head is no more than that, and is afraid; whoever is a cube is a cube)
    for (tok, id, at) in m.souls() {
        let d = droid(&s, id);
        let k = m.works.docket(tok).expect("a docket");
        match at {
            Where::Kept(x, _) if g.posts[x as usize].id == "vault" => assert!(k.what == What::Head && d.torso.is_none() && s.p(id).prone()),
            Where::Kept(x, _) if g.posts[x as usize].id == "stacker" => assert!(k.what == What::Cube && d.block().is_some(), "{:?} is no cube", k.what),
            _ => assert!(k.framed == (k.what == What::Body), "{k:?}"),
        }
    }
    let awake = v.iter().filter(|i| s.p(**i).wakeful()).count();
    eprintln!("{} in it, {awake} of them awake; {} parts that still have a lot", v.len(), m.off.len());
    assert!(awake * 10 > v.len() * 6);
    // ---- and every station that is run by a head has one, that is somebody
    for b in &m.built {
        let q = s.p(b.2);
        assert!(q.wakeful() && droid(&s, b.2).berth == Berth::Line(key(y), built_in(b.0, b.1)) && s.whereabouts(b.2) != [0.0; 3], "{}", q.name());
    }
    in_order(&s);
}

/// All of it is a clockwork. A day that has gone by at once and one that has gone by at every twentieth of a second have ended in the same place, to the last screw.
#[test]
fn a_day_in_one_piece_and_a_day_a_step_at_a_time() {
    let (mut a, y) = a_works(true);
    let (mut b, _) = a_works(true);
    let print = |s: &Society| (serde_json::to_string(&s.works.mills).expect("json"), s.people.iter().filter(|q| q.made()).map(|q| serde_json::to_string(q).expect("json")).collect::<Vec<_>>());
    assert!(print(&a) == print(&b), "twice the same works on the first morning");
    let long = 0.5 * DAY;
    goes_on(&mut a, y, long, long);
    let step = 0.05 * b.pace as f64;
    goes_on(&mut b, y, long, step);
    let (x, z) = (print(&a), print(&b));
    let (m, n) = (mill(&a, y), mill(&b, y));
    assert_eq!((m.works.jobs, m.works.flow.now, m.lots.len(), m.gate.len()), (n.works.jobs, n.works.flow.now, n.lots.len(), n.gate.len()));
    if let Some((p, q)) = x.1.iter().zip(&z.1).find(|(p, q)| p != q) { let k = p.bytes().zip(q.bytes()).position(|(a, b)| a != b).unwrap_or(0).saturating_sub(80); panic!("somebody has had another day: ..{} and ..{}", p.chars().skip(k).take(220).collect::<String>(), q.chars().skip(k).take(220).collect::<String>()); }
    if x.0 != z.0 { let k = x.0.bytes().zip(z.0.bytes()).position(|(a, b)| a != b).unwrap_or(0).saturating_sub(120); panic!("..{} and ..{}", x.0.chars().skip(k).take(300).collect::<String>(), z.0.chars().skip(k).take(300).collect::<String>()); }
    eprintln!("{} jobs in half a day; {}", m.works.jobs, a_table(&a, y));
    assert!(m.works.jobs > 100);
    all_there(&a, y);
}

/// It is written down while somebody is in the middle of it, and opened again: it goes on between the same two seconds, and ends as it would have ended.
#[test]
fn saved_in_the_middle_of_a_cut() {
    let (mut s, y) = a_works(true);
    let g = plan_of(mill(&s, y).house);
    let cut = |s: &Society| mill(s, y).works.flow.posts.iter().enumerate().find(|(k, p)| matches!(g.posts[*k].make, "undoer" | "header") && p.run.as_ref().is_some_and(|r| r.done >= 1 && (r.done as usize) < r.due.len())).map(|k| k.0 as St);
    let mut n = 0;
    while cut(&s).is_none() && n < 40_000 { goes_on(&mut s, y, 0.05, 0.05); n += 1; }
    let st = cut(&s).expect("somebody is being taken to pieces");
    let before = mill(&s, y).works.flow.posts[st as usize].run.clone().expect("a job");
    let there: Vec<(Id, Option<Berth>)> = s.people.iter().filter(|q| q.made()).map(|q| (q.id, q.droid.as_deref().map(|d| d.berth))).collect();
    eprintln!("{} at {} of {} ms, {} of {} done", g.posts[st as usize].id, before.t, before.long, before.done, before.due.len());
    // ---- once as it is, and once written down, with other numbers for everything that has a number
    let words = serde_json::to_string(&s.works.mills).expect("json");
    let (mut o, _) = a_works(true);
    o.works.mills = serde_json::from_str(&words).expect("a works");
    o.people = s.people.clone();
    o.clock.t = s.clock.t;
    for (t, u) in o.towns.iter_mut().zip(&s.towns) { t.folk = u.folk.clone(); t.treasury = u.treasury; }
    for (l, f) in &mut o.lots { if let Some(u) = s.lots.get(l) { *f = u.clone(); } }
    assert!(o.works.mills.plans.is_empty() && o.works.mills.going.is_empty());
    // (whom somebody has gone over to in this minute is not written down)
    assert_eq!(words, serde_json::to_string(&o.works.mills).expect("json"));
    goes_on(&mut o, y, 0.0005, 0.0005);
    goes_on(&mut s, y, 0.0005, 0.0005);
    let after = mill(&o, y).works.flow.posts[st as usize].run.clone().expect("the same job");
    assert!(after.done >= before.done && after.long == before.long && after.due == before.due && after.t >= before.t && after.t < before.t + 5_000, "{after:?}");
    assert_eq!(there.len(), o.people.iter().filter(|q| q.made()).count());
    goes_on(&mut s, y, 3.0 * HOUR, 7.0);
    goes_on(&mut o, y, 3.0 * HOUR, 7.0);
    let end = |s: &Society| (serde_json::to_string(&s.works.mills.all).expect("json"), s.people.iter().filter(|q| q.made()).map(|q| (q.id, q.droid.clone(), q.memory.len(), q.alive())).collect::<Vec<_>>());
    assert!(end(&s) == end(&o), "it has ended otherwise");
    // ---- and if stations and ways have been moved about meanwhile, so that they have other numbers, everybody is still in the same machine
    let mut m = mill(&s, y).clone();
    let (a, b) = (g.st("vault") as usize, g.st("pegs") as usize);
    m.names[0].swap(a, b);
    m.works.flow.posts.swap(a, b);
    for t in &mut m.works.flow.toks { if let Where::Kept(k, _) | Where::In(k) = &mut t.at { if *k as usize == a { *k = b as St } else if *k as usize == b { *k = a as St } } if let Some(w) = t.to { t.to = Some(w); } }
    for t in &mut m.tasks { if t.0 as usize == a { t.0 = b as St } else if t.0 as usize == b { t.0 = a as St } }
    for t in &mut m.built { if t.0 as usize == a { t.0 = b as St } else if t.0 as usize == b { t.0 = a as St } }
    for t in &mut m.works.last { if t.0 as usize == a { t.0 = b as St } else if t.0 as usize == b { t.0 = a as St } }
    let wall = mill(&s, y).works.flow.kept(a as St).count();
    *s.works.mills.at_mut(y).expect("a works") = m;
    s.works.mills.plans.clear();
    s.works.mills.going.clear();
    goes_on(&mut s, y, 0.0005, 0.0005);
    assert!(mill(&s, y).works.flow.kept(a as St).count().abs_diff(wall) <= 1);
    // (whoever's machine has another number now has it in their berth as well)
    goes_on(&mut s, y, 2.0 * HOUR, 7.0);
    all_there(&s, y);
}

/// Four days and nights: every hour everybody is counted. Nobody is in two places, nobody is in none, and nobody who has ever had a number there has been mislaid.
#[test]
fn nobody_is_in_two_places_or_in_none() {
    let (mut s, y) = a_works(true);
    let born = the_born(&s);
    let coins = money(&s);
    let mut were: rustc_hash::FxHashMap<Id, (String, String, u64, u32, f64)> = Default::default();
    let mut did: rustc_hash::FxHashMap<(&'static str, String), u32> = Default::default();
    let g = plan_of(mill(&s, y).house);
    let mut last: Vec<Option<u64>> = vec![None; g.posts.len()];
    let (mut busy, mut count) = (0usize, 0usize);
    for h in 0..96 * 6 {
        goes_on(&mut s, y, HOUR / 6.0, HOUR / 6.0);
        if h % 6 == 0 { all_there(&s, y); in_order(&s); }
        for t in &mill(&s, y).lots { let q = s.p(t.who); if q.alive() && q.made() { were.entry(t.who).or_insert_with(|| who_they_are(q)); } }
        for (id, w) in &were { assert_eq!(*w, who_they_are(s.p(*id)), "somebody else has come out"); }
        busy += at_work(&s, y);
        count += 1;
        for (k, t) in &mill(&s, y).tasks { if last[*k as usize] != Some(t.job.seed) { last[*k as usize] = Some(t.job.seed); *did.entry((g.posts[*k as usize].id, t.option.clone())).or_default() += 1; } }
        if h % 144 == 143 { eprintln!("day {}: {}", h / 144 + 1, a_table(&s, y)); }
    }
    let m = mill(&s, y);
    let mut tally: std::collections::BTreeMap<Now, usize> = Default::default();
    let mut seen: FxHashSet<Id> = FxHashSet::default();
    for t in &m.lots { if seen.insert(t.who) { *tally.entry(where_now(&s, y, t.who)).or_default() += 1; } }
    let mut v: Vec<_> = did.iter().collect();
    v.sort();
    eprintln!("{} jobs in four days, {:.1} at a time; seen at it: {v:?}", m.works.jobs, busy as f32 / count as f32);
    eprintln!("whoever has had a page there: {tally:?}; tanks {:?} kg; {} from somebody's pocket to somebody's pocket", m.tank.map(|t| t / 1000), money(&s) - coins);
    let end = |st: &str| m.lots.iter().filter(|t| t.steps.iter().any(|s| matches!(s.1, Step::Ended(k) if g.posts[k as usize].id == st))).count();
    eprintln!("ended: jaws {}, shredder {}, furnace {}", end("jaws"), end("shredder"), end("furnace"));
    assert_eq!(born, the_born(&s), "somebody who was born is somebody else");
    let stations: FxHashSet<&str> = did.keys().map(|k| k.0).collect();
    assert!(stations.len() >= 20, "only {} of the stations have done anything: {stations:?}", stations.len());
    assert!(m.works.jobs > 900);
}

/// Whatever somebody does there: levers, mains, whole floors, whoever hangs there taken out of the middle of it, a head off the wall, one whom somebody else has killed. It works again next day,
/// and nobody has been lost over it.
#[test]
fn whatever_is_done_to_it_it_works_again_next_day() {
    let (mut s, y) = a_works(true);
    let g = plan_of(mill(&s, y).house).clone();
    let who = s.mortals(y.0 as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && s.p(*i).role != Role::Stock).expect("somebody with two hands");
    let mut r = Rng::new(77);
    let mut stolen: Vec<Id> = vec![];
    let mut n = [0usize; 9];
    for k in 0..100 {
        let kind = k % 9;
        n[kind] += 1;
        let souls: Vec<(u32, Id, Where)> = mill(&s, y).souls().collect();
        match kind {
            0 => { let st = r.below(g.posts.len()) as St; s.has_the_lever_down(y, Lever::Station(st), true, who); }
            1 => { let w = r.below(g.ways.len()) as bloom_mill::flow::Tr; s.has_the_lever_down(y, Lever::Way(w), true, who); }
            2 => { let c = r.below(circuit::NAMES.len()) as u8; s.has_the_lever_down(y, Lever::Mains(c), true, who); }
            3 => { let f = g.posts[r.below(g.posts.len())].floor; s.has_the_lever_down(y, Lever::Floor(f), true, who); }
            4 => { s.has_the_lever_down(y, Lever::All, true, who); }
            // ---- somebody is let down, or carried off, wherever that is
            5 | 6 => if let Some(x) = souls.iter().filter(|x| (kind == 5) == matches!(x.2, Where::In(_))).nth(r.below(9)) {
                let at = s.entry(y);
                s.put_android(x.1, if s.p(x.1).prone() { Berth::Held(who) } else { Berth::Free }, at);
                stolen.push(x.1);
            },
            // ---- an iron bar
            7 => if let Some(x) = souls.get(r.below(souls.len().max(1))) { s.die_before(x.1, "an iron bar", who, &[]); },
            _ => { let st = r.below(g.posts.len()); if let Some(m) = s.works.mills.at_mut(y) { if m.works.flow.posts[st].run.is_some() { m.works.flow.posts[st].stuck = true; } } }
        }
        goes_on(&mut s, y, 7.0 + 30.0 * r.f32() as f64, 5.0);
        all_there(&s, y);
        for id in &stolen { assert!(mill(&s, y).token_of(*id).is_none(), "{} is carried off, and hangs there", s.p(*id).name()); }
        in_order(&s);
        // (somebody has another go at them now and then, and lets go of what they are holding)
        if k % 9 == 8 { for id in stolen.drain(..) { if s.p(id).alive() { let at = s.entry(y); s.put_android(id, Berth::Free, at); if let Some(d) = s.p_mut(id).droid.as_deref_mut() { d.firm = None; } } } }
    }
    eprintln!("done to it: {n:?}; {}; stopped yet {:?}", a_table(&s, y), mill(&s, y).stopped);
    // ---- a night's sleep, and nobody does anything to it
    goes_on(&mut s, y, DAY, 10.0);
    all_there(&s, y);
    let m = mill(&s, y);
    assert!(m.stopped.is_empty(), "nobody has turned it on again: {:?}", m.stopped);
    let was = m.works.jobs;
    goes_on(&mut s, y, 6.0 * HOUR, 10.0);
    let m = mill(&s, y);
    eprintln!("next day: {} jobs in six hours; {}", m.works.jobs - was, a_table(&s, y));
    assert!(m.works.jobs - was > 40, "it has not got over it: {} jobs", m.works.jobs - was);
    all_there(&s, y);
    in_order(&s);
}

/// Somebody has been handed over the counter, and somebody has thought better of it. As long as anything is left of them they are found by their number, go to the front, and stand on the scales
/// again: the same one, with the same face, and with what they have seen.
#[test]
fn somebody_is_asked_for_and_is_found() {
    let (mut s, y) = a_works(true);
    let (by, id) = owner_and_owned(&s, y);
    s.p_mut(by).coins += 500.0;
    s.towns[y.0 as usize].treasury += 5000.0;
    let was = who_they_are(s.p(id));
    assert!(s.gives_up(id, by, y, Ticks::default(), Why::None).is_some());
    assert!(mill(&s, y).gate.iter().any(|a| a.who == id));
    let mut hours = 0.0;
    while mill(&s, y).token_of(id).is_none() && hours < 24.0 { goes_on(&mut s, y, 5.0, 5.0); hours += 1.0 / 12.0; }
    assert!(mill(&s, y).token_of(id).is_some(), "nobody has called them up");
    eprintln!("on the scales after {hours:.1} hours");
    goes_on(&mut s, y, 40.0, 5.0);
    let there = s.where_it_hangs(id);
    eprintln!("the Clerk: {there:?}; {:?}", mill(&s, y).page_of(id).map(|t| t.steps.clone()));
    assert!(there.is_some() && s.p(id).alive());
    s.fetches_back(by, y, id).unwrap_or_else(|_| panic!("they are not there"));
    let mut hours = 0.0;
    while droid(&s, id).owner != by && hours < 48.0 { goes_on(&mut s, y, 5.0, 5.0); hours += 1.0 / 12.0; all_there(&s, y); }
    eprintln!("handed back after {hours:.1} hours: {}; {:?}", droid(&s, id).describe(), mill(&s, y).page_of(id).map(|t| t.steps.clone()));
    let q = s.p(id);
    assert!(q.alive() && droid(&s, id).owner == by && droid(&s, id).berth.line().is_none(), "{:?}", droid(&s, id).berth);
    assert_eq!(was, who_they_are(q));
    assert!(q.memory.iter().any(|m| m.act == Deed::Hung) && droid(&s, id).marks.is_some(), "it has left nothing in them");
    assert!(mill(&s, y).orders.iter().all(|o| o.by != by));
    in_order(&s);
}

/// Of whatever there is in the street that nobody at all is in the town orders somebody first. (There are sixty lamps in a town and one niche: by chance alone it would stay empty for years.)
#[test]
fn what_nobody_is_in_at_all_is_ordered_first() {
    let (mut s, y) = a_works(true);
    let all: Vec<_> = s.places_outside(y.0).iter().filter(|q| crate::world::berths::trade_of(q.kind).is_some_and(|t| t.work())).copied().collect();
    let many = |k: u16| all.iter().filter(|q| q.kind == k).count();
    // ---- the rarest thing there is, and everybody out of it
    let rare = all.iter().map(|q| q.kind).min_by_key(|k| (many(*k), *k)).expect("there is a street with something in it");
    for q in all.iter().filter(|q| q.kind == rare) {
        for (_, id) in s.whoever_is_in(q.prop) {
            s.people[id as usize].droid.as_deref_mut().expect("made").berth = Berth::Free;
            s.noted(id);
        }
    }
    let bare = |s: &Society, k: u16| all.iter().filter(|q| q.kind == k).all(|q| s.whoever_is_in(q.prop).iter().all(|o| o.0 != q.place));
    assert!(bare(&s, rare) && all.len() > many(rare), "{} of {}", many(rare), all.len());
    let (mut r, mut n) = (Rng::new(9), 0);
    for _ in 0..400 {
        s.towns[y.0 as usize].treasury = 9000.0;
        s.works.mills.at_mut(y).expect("a works").orders.clear();
        s.the_town_orders(y, &mut r);
        let Some(to) = mill(&s, y).orders.iter().find_map(|o| o.to).filter(|t| all.iter().any(|q| (q.prop, q.place) == (t.prop, t.place))) else { continue };
        n += 1;
        assert!(bare(&s, to.kind), "there is somebody in one of those already: {to:?}");
        // (and while one is on the way there nobody sends a second)
        s.the_town_orders(y, &mut r);
        let v: Vec<_> = mill(&s, y).orders.iter().filter_map(|o| o.to).map(|t| (t.prop, t.place)).collect();
        assert!(v.iter().enumerate().all(|(i, a)| !v[..i].contains(a)), "two of them for one place: {v:?}");
    }
    assert!(n > 20, "{n}");
}

/// The town wants a head for a lamp, and pays; somebody wants an arm of a certain make; somebody has set their heart on one that stands on the wall. They have what they have paid for, and it is what
/// they have paid for.
#[test]
fn what_is_ordered_is_carried_out() {
    let (mut s, y) = a_works(true);
    let who = s.mortals(y.0 as usize).find(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && s.p(*i).role != Role::Stock && !s.p(*i).made()).expect("somebody");
    s.towns[y.0 as usize].treasury += 9000.0;
    let mut r = Rng::new(3);
    for _ in 0..60 { if mill(&s, y).orders.iter().any(|o| o.to.is_some()) { break; } s.the_town_orders(y, &mut r); }
    let lamp = mill(&s, y).orders.iter().find(|o| o.to.is_some()).cloned().expect("there is a lamp with nobody in it");
    // ---- an arm, of whatever make there is one hanging
    let g = plan_of(mill(&s, y).house);
    let part = mill(&s, y).works.flow.kept(g.st("pegs")).find_map(|t| if let It::Part(x) = &t.1.c.it { (x.limb.seat == Seat::ArmL && x.limb.grade > 0).then_some((x.limb.seat, x.limb.class, x.limb.model)) } else { None }).expect("an arm on a peg");
    let arm = s.orders_there(y, Order { what: Errand::Store, by: who, paid: 12.0, part: Some(part), ..Order::default() });
    let had = s.p(who).bag.iter().filter(|x| x.lump.is_some()).count();
    // ---- and one of those who look on from the wall
    let one = mill(&s, y).works.flow.kept(g.st("vault")).find_map(|t| t.1.c.who().filter(|i| s.p(*i).wakeful())).expect("somebody on the wall");
    let lot = mill(&s, y).page_of(one).expect("a page").no;
    let head = s.orders_there(y, Order { what: Errand::Store, by: who, paid: 30.0, lot, ..Order::default() });
    let mut done = vec![];
    let mut hours = 0.0;
    while hours < 72.0 && done.len() < 3 {
        goes_on(&mut s, y, 10.0, 10.0);
        hours += 1.0 / 6.0;
        for n in [lamp.no, arm, head] { if !done.iter().any(|d: &(u32, f64)| d.0 == n) && mill(&s, y).orders.iter().all(|o| o.no != n) { done.push((n, hours)); } }
    }
    eprintln!("lamp {}, arm {arm}, head {head}: done after {done:?} hours; {}", lamp.no, a_table(&s, y));
    assert_eq!(done.len(), 3, "still waiting: {:?}", mill(&s, y).orders);
    let to = lamp.to.expect("a lamp");
    let in_it = s.whoever_is_in(to.prop);
    assert!(in_it.iter().any(|x| x.0 == to.place && droid(&s, x.1).torso.is_none() && s.p(x.1).alive()), "nobody is in the lamp: {in_it:?}");
    assert!(s.p(who).bag.iter().filter(|x| x.lump.is_some()).count() > had, "no arm");
    assert!(droid(&s, one).owner == who, "{:?}", droid(&s, one).firm);
    all_there(&s, y);
    in_order(&s);
}

/// Whoever is dead is dead once: they are in no frame and on no list, there is a cause, and whoever was fond of them has heard it from somebody and grieves. And whoever has been in the press is
/// not dead: they are a cube, and awake.
#[test]
fn whoever_is_dead_is_dead_once() {
    let (mut s, y) = a_works(true);
    let now = s.clock.t;
    let folk: Vec<Id> = s.mortals(y.0 as usize).filter(|i| *i > PLAYER && s.p(*i).adult(&s.clock) && !s.p(*i).made()).take(40).collect();
    // (each of those who hang there is somebody's dearest)
    let hung: Vec<Id> = mill(&s, y).souls().filter(|t| matches!(t.2, Where::On(_))).map(|t| t.1).collect();
    for (k, id) in hung.iter().enumerate() {
        let f = folk[k % folk.len()];
        for (a, b) in [(*id, f), (f, *id)] { let t = s.p_mut(a).tie_mut(b, now); (t.like, t.known) = (0.8, 0.9); }
    }
    // (somebody looks on, and there is no short time)
    s.works.mills.been.push((y, s.clock.t + 30.0 * DAY));
    goes_on(&mut s, y, 1.5 * DAY, 10.0);
    let mut n = [0; 3];
    for t in mill(&s, y).lots.iter().filter(|t| t.who != 0) {
        let q = s.p(t.who);
        let ends = t.steps.iter().filter(|s| matches!(s.1, Step::Ended(_))).count();
        assert!(ends <= 1, "{} has ended {ends} times", q.name());
        if ends == 1 {
            n[0] += 1;
            assert!(!q.alive() && matches!(q.cause.as_str(), "the jaws" | "the shredder" | "the furnace"), "{}: {}", q.name(), q.cause);
            assert!(where_now(&s, y, t.who) == Now::Dead && s.towns.iter().all(|f| !f.folk.contains(&t.who)));
            let last = t.steps.last().expect("a step");
            assert!(matches!(last.1, Step::Ended(_)), "it goes on after that: {:?}", t.steps);
            if let Some(k) = hung.iter().position(|i| *i == t.who) {
                let f = s.p(folk[k % folk.len()]);
                n[1] += 1;
                assert!(f.memory.iter().any(|m| m.to == t.who && m.act == Deed::Died), "{} has not heard of it", f.name());
            }
        }
        if q.alive() && droid(&s, t.who).block().is_some() { n[2] += 1; assert!(droid(&s, t.who).torso.is_some_and(|b| b.grade == 0) || droid(&s, t.who).pressed.is_some()); }
    }
    eprintln!("{} have ended ({} of them had somebody), and {} are cubes and plates", n[0], n[1], n[2]);
    assert!(n[0] > 2 && n[1] > 0 && n[2] > 10);
    all_there(&s, y);
    in_order(&s);
}

/// Nobody who was born is anybody else for it, and nobody else's dice have fallen otherwise.
#[test]
fn nobody_who_was_born_has_changed_by_a_hair() {
    let (mut s, _, y) = both();
    let (was, coins) = (the_born(&s), money(&s));
    let (rng, oil) = (format!("{:?}", s.rng), format!("{:?}", s.oil));
    s.fits_out_the_mills();
    s.is_full_of_people(y);
    assert_eq!(was, the_born(&s));
    assert_eq!((rng, oil), (format!("{:?}", s.rng), format!("{:?}", s.oil)));
    assert!((money(&s) - coins).abs() < 0.05, "coins out of nothing: {} and {}", coins, money(&s));
    let n = s.works.mills.all.len();
    let there: usize = s.works.mills.all.iter().map(|m| m.1.souls().count()).sum();
    let all: usize = s.works.mills.all.iter().map(|m| m.1.souls().count() + m.1.crew.len() + m.1.built.len()).sum();
    eprintln!("{n} works, {there} people in them, {all} with those who work there and those who run them, of {} who were made and {} who were born", s.people.iter().filter(|q| q.made() && q.alive()).count(), was.len());
    in_order(&s);
}

/// All the works of a world, for a day: what that costs, and how much is written down of it.
#[test]
fn twenty_works_cost_next_to_nothing() {
    let (mut s, _, y) = both();
    let t = std::time::Instant::now();
    s.fits_out_the_mills();
    let built = t.elapsed();
    let v: Vec<Place> = s.works.mills.all.iter().map(|m| m.0).collect();
    let plain = serde_json::to_string(&s.works.mills).expect("json").len();
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        let to = s.clock.t + 4.0 * HOUR;
        while s.clock.t < to {
            s.clock.t += 2.0;
            for l in &v { s.runs_on(*l, s.clock.t); }
        }
        best = best.min(t.elapsed().as_secs_f64());
    }
    let jobs: u64 = s.works.mills.all.iter().map(|m| m.1.works.jobs).sum();
    s.is_full_of_people(y);
    s.works.mills.watched = Some(y);
    let t = std::time::Instant::now();
    let step = 0.016 * s.pace as f64;
    goes_on(&mut s, y, 4.0 * HOUR, step);
    let one = t.elapsed().as_secs_f64();
    let frames = 4.0 * HOUR / s.pace as f64 * 60.0;
    eprintln!("{} works: built in {built:?}; four hours of all of them {:.0} ms ({:.4} ms a frame), {jobs} jobs; the one somebody stands in {:.0} ms ({:.4} ms a frame); {plain} characters", v.len(), best * 1e3, best * 1e3 / frames, one * 1e3, one * 1e3 / frames);
    // (a frame is sixteen thousandths of a second; the machine that runs this has a good deal else to do)
    assert!(best * 1e3 / frames < 0.5 && one * 1e3 / frames < 0.5);
}

/// Every option of every station has a score that says what is done and when; whoever is in it at the end has gone through what the option is called after, and it does not take all day.
#[test]
fn every_score_can_be_played() {
    let mut n = 0;
    for house in 0..2u8 {
        let g = plan_of(house);
        for s in 0..g.posts.len() as St {
            let Some(b) = bones(house, s) else { continue };
            for (k, o) in b.make.options.iter().enumerate() {
                for has in [0b11_1111, bloom_mill::body::Part::Head.bit()] {
                    let job = station::Job { option: k as u8, seed: hash(5, &[s as i64, k as i64]), has, tall: 1.68, grade: 3, awake: true, fight: 0.6, much: 0.5, many: 2, ..Default::default() };
                    let p = Going::of(b, &Task { option: o.id.into(), job, slow: 1.0, ..Task::default() });
                    assert!((500..=180_000).contains(&p.long), "{} {} takes {} ms", g.posts[s as usize].id, o.id, p.long);
                    assert!(p.deeds.windows(2).all(|w| w[0].0 <= w[1].0) && p.deeds.iter().all(|d| d.0 <= p.long));
                    n += 1;
                }
            }
        }
    }
    eprintln!("{n} scores");
    assert!(n > 150);
}

/// A house out of a world that was put away when there were half as many frames is given the others as soon as it is opened. Whoever hangs there hangs where they hung, and nobody is missing.
#[test]
fn an_old_house_has_as_many_frames_as_the_others_when_it_is_opened() {
    let (mut s, y) = a_works(true);
    let g = plan_of(mill(&s, y).house);
    let old = if mill(&s, y).house == 1 { 45 } else { 51 };
    let m = s.works.mills.at_mut(y).expect("a works");
    let empty: Vec<Tok> = m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Frame).map(|t| t.id).collect();
    let all = m.works.frames();
    assert_eq!(all, bloom_mill::plan::frames(m.house) + 5);
    // (as many as there is nobody in; if there are not so many of those, as few as there can be)
    for t in empty.into_iter().take(all - old) { m.works.flow.gone(t); }
    m.works.rules.keep = [14, 10];
    let (few, there) = (m.works.frames(), all_there(&s, y));
    assert!(few < all);
    let kept = serde_json::to_string(&s.works.mills).expect("json");
    s.works.mills = serde_json::from_str(&kept).expect("what was put away");
    assert!(s.plan_at(y).is_some());
    let m = mill(&s, y);
    assert_eq!((m.works.frames(), m.works.rules.keep[0] >= 28), (all, true));
    m.works.sound(g).expect("in order");
    let now = all_there(&s, y);
    assert_eq!(there, now, "somebody is missing");
    s.works.mills.watched = Some(y);
    goes_on(&mut s, y, 6.0 * HOUR, 1.0);
    all_there(&s, y);
    in_order(&s);
}

/// Days and days of one works, with nobody but the cart and the lorry to feed it, and the town that buys: once as it is when somebody has been there yesterday, and once for a whole week in which
/// somebody never goes home. What has come, what has become of it, what has been taken over the counter.
#[test]
fn a_works_that_goes_on_for_days_does_not_fill_up_or_run_dry() {
    for (looked_at, days) in [(false, 5), (true, 7)] {
        let (mut s, y) = a_works(true);
        s.works.mills.been.push((y, 0.0));
        if looked_at { s.works.mills.watched = Some(y); }
        let g = plan_of(mill(&s, y).house);
        let started = std::time::Instant::now();
        eprintln!("{}", if looked_at { "a week in which somebody stands there day and night" } else { "five days after somebody has been there" });
        let mut lies: FxHashMap<Tok, (Tr, f64)> = Default::default();
        for d in 0..days {
            let (jobs, lot, people) = (mill(&s, y).works.jobs, s.works.mills.next_lot, s.people.len());
            for _ in 0..24 {
                s.works.mills.been[0].1 = s.clock.t - 60.0;
                s.works.mills.said.clear();
                goes_on(&mut s, y, HOUR, 5.0);
                // (one single thing that has nowhere to go is enough, in the end everybody hangs where they hang: so nothing at all lies at the end of a way for ever)
                let (f, now) = (&mill(&s, y).works.flow, s.clock.t);
                let ends: Vec<(Tok, Tr)> = f.lanes.iter().enumerate().filter_map(|(w, l)| l.q.first().filter(|q| q.1 == g.ways[w].um).map(|q| (q.0, w as Tr))).collect();
                lies.retain(|k, v| ends.contains(&(*k, v.0)));
                for (t, w) in ends {
                    let at = lies.entry(t).or_insert((w, now)).1;
                    let d = &f.tok(t).c.docket;
                    assert!(now - at < 2.5 * DAY, "at the end of {} lies {:?} with an errand to {:?}, and has lain there for {:.0} hours; {}", g.ways[w as usize].id, d.what, d.errand, (now - at) / HOUR, what_stands(&s, y));
                }
            }
            s.a_night_at_the_mill(y);
            let m = mill(&s, y);
            let kept = |id: &str| m.works.flow.kept(g.st(id)).count();
            let hung = m.works.flow.toks.iter().filter(|t| t.c.docket.framed && t.c.docket.some).count();
            let dead = m.lots.iter().filter(|t| t.steps.iter().any(|x| matches!(x.1, Step::Ended(_)) && x.0 > s.clock.t - DAY)).count();
            eprintln!("day {}: {} jobs, {} new numbers, {} new people, {dead} ended, {hung} hang, haste {:.2}; {}", d + 1, m.works.jobs - jobs, s.works.mills.next_lot - lot, s.people.len() - people, m.works.rules.haste, a_table(&s, y));
            if looked_at && hung < 24 { eprintln!("    {}", what_stands(&s, y)); }
            assert!(hung >= if looked_at { 16 } else { 12 }, "nobody hangs there any more");
            assert!(m.gate.len() < 12 && hung < 84, "it fills up");
            assert!(kept("vault") > 12 && kept("vault") <= g.posts[g.st("vault") as usize].keeps as usize);
            assert!(kept("pegs") <= g.posts[g.st("pegs") as usize].keeps as usize && kept("stacker") <= g.posts[g.st("stacker") as usize].keeps as usize);
        }
        let real = days as f64 * DAY / s.pace as f64;
        eprintln!("that was {:.0} minutes of ours, and has taken {:.1} s to reckon: {:.4} ms for every sixtieth of a second", real / 60.0, started.elapsed().as_secs_f64(), started.elapsed().as_secs_f64() * 1e3 / (real * 60.0));
        all_there(&s, y);
        in_order(&s);
    }
}

/// What there is to be seen of a house while somebody walks about in it, for half an hour of ours: how much of it each station is at work; how long whoever is next has to stand at its gate and look
/// in; and why nothing begins where nothing begins. The great ones are at work for more than half of the time, twenty stations of them within any five minutes, and no two bays do the same.
#[test]
fn it_is_at_work_while_somebody_looks() {
    let only = std::env::var("HOUSE").ok().and_then(|h| h.parse::<u8>().ok());
    let halves = std::env::var("HALVES").ok().and_then(|h| h.parse::<usize>().ok()).unwrap_or(2);
    for house in [0u8, 1].into_iter().filter(|h| only.is_none_or(|o| o == *h)) {
        let mut s = crate::life::society::tests::world(5);
        let l = s.lots.keys().copied().filter(|l| s.arch(*l) == crate::civ::arch::RECYCLER && !crate::civ::own::great::is_great(s.drawn(*l)) && s.land.stands(*l) && (s.drawn(*l) == crate::civ::own::machina::RECLAIM_YARD) == (house == 1)).max_by_key(|l| (s.land.towns[l.0 as usize].lots[l.1 as usize].order.tier, std::cmp::Reverse(*l))).expect("a works of that house");
        s.has_a_works(l);
        s.works.mills.fitted = true;
        s.works.mills.watched = Some(l);
        s.is_looked_into(l);
        assert_eq!(mill(&s, l).house, house);
        let g = plan_of(house).clone();
        let n = g.posts.len();
        let second = 1.0 * s.pace as f64;
        for half in 0..halves {
            let mut at = vec![0u32; n];
            let mut jobs = vec![0u32; n];
            let mut turn = vec![0u64; n];
            let mut why: Vec<std::collections::BTreeMap<String, u32>> = vec![Default::default(); n];
            let mut door: rustc_hash::FxHashMap<Tok, (St, u32)> = Default::default();
            let mut waits: Vec<Vec<u32>> = vec![vec![]; n];
            let mut five: Vec<FxHashSet<St>> = vec![];
            let mut did: Vec<std::collections::BTreeMap<String, u32>> = vec![Default::default(); n];
            let (mut alike, mut twice, mut again) = (0u32, 0u32, vec![String::new(); n]);
            let mut seen: FxHashSet<Id> = FxHashSet::default();
            let (mut hung, mut low, mut high) = (0usize, 999usize, 0usize);
            let lots = s.works.mills.next_lot;
            for t in 0..1800usize {
                goes_on(&mut s, l, second, second);
                s.works.mills.said.clear();
                if t % 300 == 0 { five.push(FxHashSet::default()); }
                let m = mill(&s, l);
                let f = &m.works.flow;
                let h = f.toks.iter().filter(|x| x.c.docket.framed && x.c.docket.some).count();
                (hung, low, high) = (hung + h, low.min(h), high.max(h));
                seen.extend(m.souls().map(|x| x.1));
                let mut gate: Vec<Tok> = vec![];
                let mut on: Vec<(&str, String)> = vec![];
                for k in 0..n {
                    let st = k as St;
                    if g.posts[k].make.is_empty() { continue; }
                    let there: Vec<Tok> = f.at_door(&g, st).into_iter().map(|d| d.1).filter(|x| f.tok(*x).c.docket.what != What::Frame).collect();
                    for x in &there { door.entry(*x).or_insert((st, 0)).1 += 1; gate.push(*x); }
                    if let Some(task) = m.task(st).filter(|_| f.posts[k].run.is_some()) {
                        at[k] += 1;
                        five.last_mut().expect("five minutes").insert(st);
                        on.push((g.posts[k].make, task.option.clone()));
                        if turn[k] != task.job.seed {
                            turn[k] = task.job.seed;
                            jobs[k] += 1;
                            twice += (again[k] == task.option) as u32;
                            again[k] = task.option.clone();
                            *did[k].entry(task.option.clone()).or_default() += 1;
                        }
                        continue;
                    }
                    let reason = if f.posts[k].halt { "has been stopped".to_string() } else if there.is_empty() {
                        if f.toks.iter().any(|x| x.to == Some(st) && matches!(x.at, Where::On(_)) && x.c.docket.what != What::Frame) { "somebody is on the way".into() } else { "nobody is called".into() }
                    } else {
                        let v = m.works.offers(&g, st);
                        if v.is_empty() { let full: Vec<&str> = g.ways_out(st).filter(|w| f.space(&g, *w) == 0).map(|w| g.ways[w as usize].id.as_str()).collect(); if full.is_empty() { "waits for something else".into() } else { format!("no room: {}", full.join(" ")) } }
                        else if f.posts[k].not_before > f.now { "somebody has hold of it".into() } else { "whoever has the lever thinks about it".into() }
                    };
                    *why[k].entry(reason).or_default() += 1;
                }
                on.sort();
                alike += on.windows(2).filter(|w| w[0] == w[1]).count() as u32;
                let gone: Vec<Tok> = door.keys().copied().filter(|x| !gate.contains(x)).collect();
                for x in gone { if let Some((st, n)) = door.remove(&x) { waits[st as usize].push(n); } }
            }
            let share = |id: &str| g.find(id).map_or(1.0, |s| at[s as usize] as f32 / 1800.0);
            eprintln!("== {}, half hour {}: {} hang there, {low} at the least and {high} at the most; {} came, {} of them somebody, {} were in it; {}", if house == 0 { "the municipal one" } else { "the black one" }, half + 1, hung / 1800, s.works.mills.next_lot - lots, mill(&s, l).lots.iter().filter(|t| t.no > lots && t.who != 0).count(), seen.len(), a_table(&s, l));
            eprintln!("   at work within five minutes: {:?}; the same twice running {twice} times; two bays alike for {alike} s", five.iter().map(|f| f.len()).collect::<Vec<_>>());
            eprintln!("   {:<10} {:>5} {:>5} {:>13}   why nothing begins", "station", "at it", "jobs", "at the gate");
            for k in 0..n {
                if g.posts[k].make.is_empty() { continue; }
                let w = &waits[k];
                let mut y: Vec<_> = why[k].iter().collect();
                y.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
                eprintln!("   {:<10} {:>4.0}% {:>5} {:>4} s, {:>4} s   {}   [{}]", g.posts[k].id, at[k] as f32 / 18.0, jobs[k], w.iter().sum::<u32>() / w.len().max(1) as u32, w.iter().max().unwrap_or(&0),
                    y.iter().take(3).map(|(t, n)| format!("{t} {:.0}%", **n as f32 / 18.0)).collect::<Vec<_>>().join(", "), did[k].iter().map(|(o, n)| format!("{o} {n}")).collect::<Vec<_>>().join(", "));
            }
            let slow: Vec<String> = ["undoer.a", "undoer.b", "header", "strip", "sorter", "drain", "jaws", "shredder", "cuber", "furnace", "ladle", "cast"].iter().filter(|id| share(id) < 0.5).map(|id| format!("{id} {:.0}%", share(id) * 100.0)).collect();
            eprintln!("   less than half of the time: {slow:?}");
            assert!(five.iter().all(|f| f.len() >= 20), "in some five minutes hardly anything is at work: {:?}", five.iter().map(|f| f.len()).collect::<Vec<_>>());
            assert!(low >= 16, "there was a time when only {low} hung there");
            // (the second careful bay takes what the first has not got the time for. And whoever comes to the strip has been through the row, one after the other, with nothing in their pockets any more: as a rule it is at
            // work for six tenths of the time, and in one half hour of ten for less than half of it)
            assert!(slow.iter().all(|t| ["undoer.b", "cuber", "strip"].iter().any(|s| t.starts_with(s))) && share("undoer.b") > 0.2 && share("cuber") > 0.3 && share("strip") > 0.35, "{slow:?}");
        }
        all_there(&s, l);
        in_order(&s);
    }
}

/// How long each way is as the houses have laid it: for whoever tries the clockwork without the houses (`bloom_mill`, `examples/busy.rs`).
#[test]
fn the_ways_as_they_are_laid() {
    for house in 0..2u8 {
        let g = plan_of(house);
        assert!(g.check().is_empty(), "{:?}", g.check());
        for w in &g.ways { println!("{house} {} {:.2}", w.id, w.um as f32 / 1e6); }
        let round: f32 = g.ways.iter().filter(|w| w.main && w.kind == bloom_mill::flow::Kind::Rail && !w.id.starts_with("loop")).map(|w| w.um as f32 / 1000.0 / w.mm_s as f32).sum();
        println!("# once round {house}: {:.1} minutes", round / 60.0);
    }
}

/// Mercy, haste and money are numbers that somebody can turn. Where there is a good deal of it more of them are switched off first; where there is none they are asked how they feel; and
/// whoever sells somebody has more for them where the house gives more.
#[test]
fn mercy_haste_and_money_are_numbers() {
    let mut kind = [0.0f32; 2];
    for (k, x) in [0.02, 0.98].into_iter().enumerate() {
        let (mut s, y) = a_works(true);
        s.turns_the_dial(y, Dial::Mercy, Some(x));
        let g = plan_of(mill(&s, y).house);
        let mut last: Vec<u64> = vec![0; g.posts.len()];
        let (mut sum, mut n) = (0.0, 0.0);
        for _ in 0..24 * 12 {
            goes_on(&mut s, y, HOUR / 12.0, HOUR / 12.0);
            for (p, t) in &mill(&s, y).tasks {
                if last[*p as usize] == t.job.seed { continue; }
                last[*p as usize] = t.job.seed;
                // (how kind that is, as the clockwork reckons it: against a house that does not care either way)
                let make = g.posts[*p as usize].make;
                sum += bloom_mill::works::suits(make, &t.option, 0.35, 0.0, 1.0).ln();
                n += 1.0;
            }
        }
        assert!(mill(&s, y).works.rules.mercy == x && n > 100.0);
        kind[k] = sum / n;
    }
    eprintln!("how kind it is, with hardly any mercy and with all there is: {kind:?}");
    assert!(kind[1] > kind[0] + 0.02);
    // ---- and what is given for somebody
    let mut paid = [0.0; 2];
    for (k, x) in [0.6, 1.5].into_iter().enumerate() {
        let (mut s, y) = a_works(false);
        s.towns[y.0 as usize].treasury += 5000.0;
        s.turns_the_dial(y, Dial::Price, Some(x));
        let (by, id) = owner_and_owned(&s, y);
        paid[k] = s.sent_to_the_yard(id, by, y);
    }
    assert!(paid[1] > paid[0] * 2.0, "{paid:?}");
}

/// An arm off a peg is an arm in a bag, with a number on it; and there is one less on the wall. Nobody is taken like that, and nothing that a machine has hold of.
#[test]
fn an_arm_off_a_peg() {
    let (s, y) = a_works(true);
    let mut st = Stage::new(s, Arc::new(Store::default()));
    let g = plan_of(mill(&st.soc, y).house);
    let peg = g.st("pegs");
    let (tok, arm) = mill(&st.soc, y).works.flow.kept(peg).find_map(|t| if let It::Part(x) = &t.1.c.it { (x.limb.seat != Seat::Torso).then_some((t.1.id, x.limb.seed)) } else { None }).expect("something on a peg");
    let n = mill(&st.soc, y).works.flow.kept(peg).count();
    let at = st.soc.where_on_the_line(key(y), tok).expect("it is somewhere").0;
    (st.you.here, st.you.pos) = (true, at + Vec3::new(40.0, 0.0, 0.0));
    st.soc.p_mut(PLAYER).bag = crate::life::item::Bag::sized(8);
    assert!(st.takes_from_the_works(y, tok).is_err(), "from forty metres away");
    st.you.pos = at + Vec3::new(1.0, 0.0, 0.0);
    let name = st.takes_from_the_works(y, tok).expect("it is within reach");
    assert!(st.soc.p(PLAYER).bag.iter().any(|x| x.lump.as_deref().is_some_and(|l| l.limb.seed == arm)), "{name} is not in the bag");
    assert!(mill(&st.soc, y).works.flow.get(tok).is_none() && mill(&st.soc, y).works.flow.kept(peg).count() == n - 1 && st.takes_from_the_works(y, tok).is_err());
    let one = mill(&st.soc, y).souls().next().expect("somebody").0;
    st.you.pos = st.soc.where_on_the_line(key(y), one).expect("somewhere").0;
    assert!(st.takes_from_the_works(y, one).is_err_and(|t| t.contains("somebody")));
    all_there(&st.soc, y);
}

/// The house, the plan and the books speak of the same machines; and whoever runs one has a name.
#[test]
fn the_books_agree() {
    for house in 0..2u8 {
        let g = plan_of(house);
        let h = crate::civ::own::mill::layout(house);
        assert_eq!(h.machines.len(), g.posts.len());
        for (m, q) in h.machines.iter().zip(&g.posts) { assert!(m.id == q.id && m.make == q.make, "{} and {}", m.id, q.id); }
        for q in &g.posts {
            // (whoever runs one has a name for it)
            if let bloom_mill::flow::Runs::Heads(n) = q.runs { assert!(n >= 1 && super::fitted::is_run_by(q.id).is_some(), "nobody runs {}", q.id); }
        }
    }
}
