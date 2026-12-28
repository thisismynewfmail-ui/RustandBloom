//! Whether all of that is so: those who hang there, those who work there, and those who come in at the front.

use super::crew::{hands_of_a_house, Mercy};
use super::desk::{Still, Ticks, Why, FORTNIGHT};
use super::taste::Bent;
use super::victims::{clip, leanings, manner, About, Does};
use super::*;
use crate::civ::arch::RECYCLER;
use crate::civ::style::KURO;
use crate::droid::{Berth, Change, Seat};
use crate::life::bay::tests::{both, money, until};
use crate::life::made::tests::in_order;
use crate::life::made::Draft;
use crate::life::mind::Goal;
use crate::life::owners::Aim;
use crate::life::person::{Deed, Person, Role};
use crate::life::society::Society;
use crate::rng::Rng;
use crate::time::DAY;
use bloom_mill::flow::{Flow, Where, BEAT};
use bloom_mill::plan;
use bloom_mill::works::What;

/// A works with nothing in it but forty frames going round, in that house.
pub fn a_mill(s: &mut Society, l: Place) -> Arc<Graph> {
    let house = (s.land.towns[l.0 as usize].lots[l.1 as usize].order.culture == KURO) as u8;
    let g = Arc::new(plan::graph(house, &|_| None));
    let flow = serde_json::to_value(Flow::<Cargo>::new(&g)).expect("a clockwork");
    let m: Mill = serde_json::from_value(serde_json::json!({ "house": house, "works": { "flow": flow }, "names": [[], []], "seen": s.clock.t, "rest": 0.0 })).expect("a works");
    s.works.mills.all.retain(|m| m.0 != l);
    s.works.mills.all.push((l, m));
    s.works.mills.plans.insert(l, g.clone());
    g
}
/// They hang on such a way of it, one behind the other, and there is a page about each of them.
pub fn hung(s: &mut Society, l: Place, g: &Graph, way: &str, v: &[Id], by: Id) {
    let now = s.clock.t;
    for (k, id) in v.iter().enumerate() {
        s.towns.iter_mut().for_each(|t| t.folk.retain(|x| x != id));
        s.leave_post(*id);
        s.drop_errand(*id);
        s.works.mills.next_lot += 1;
        let no = s.works.mills.next_lot;
        let name = s.p(*id).given.clone();
        let m = s.works.mills.at_mut(l).expect("a works");
        let c = Cargo { docket: Docket { what: What::Body, lot: no, some: true, ..Default::default() }, it: It::Soul(*id) };
        let tok = m.works.flow.add(Where::Floor, None, c);
        m.works.flow.put_at(tok, g.tr(way), 9_000_000 - 2_400_000 * k as u32);
        m.lots.push(Ticket { no, who: *id, name, by, when: now, paid: 20.0, ..Default::default() });
    }
}
fn somebody(s: &mut Society, town: u16, c: Class) -> Id {
    let (at, culture) = (s.middle(town), s.land.towns[town as usize].culture);
    s.make_android(&Draft::new(c, Role::None, town, culture), at)
}
fn droid(s: &Society, id: Id) -> &crate::droid::Droid {
    s.p(id).droid.as_deref().expect("somebody who was made")
}
fn grown(s: &Society, town: u16, ok: impl Fn(&Person) -> bool) -> Id {
    s.mortals(town as usize).find(|i| { let q = s.p(*i); *i > 1 && q.adult(&s.clock) && q.home.is_some() && q.role != Role::Stock && !s.is_away(*i) && ok(q) }).expect("somebody like that")
}
/// Everything about those who were born that is nobody's business there.
fn the_born(s: &Society) -> Vec<String> {
    s.people.iter().skip(2).filter(|q| !q.made()).map(|q| format!("{} {:?} {:?} {:?} {:?} {} {:?}", q.name(), q.role, q.home, q.post, q.wear, q.coins, q.need)).collect()
}

/// Eight to twelve of them; each has a place, and nobody has the same. No two arms on any of them are of one make. Two thirds like it, one does not care, and there is one who
/// cannot bear it. And nobody who was born is anybody else for it.
#[test]
fn those_who_work_there() {
    let (mut s, _, y) = both();
    a_mill(&mut s, y);
    let before = the_born(&s);
    s.hires(y);
    assert_eq!(before, the_born(&s));
    let m = s.works.mills.at(y).expect("a works").clone();
    let tier = s.land.towns[y.0 as usize].lots[y.1 as usize].order.tier;
    assert!(m.crew.len() == hands_of_a_house(tier) && (8..=12).contains(&m.crew.len()), "{}", m.crew.len());
    for (k, h) in m.crew.iter().enumerate() {
        assert!(m.crew[..k].iter().all(|o| o.post != h.post), "two at {}", h.post);
        let (q, d) = (s.p(h.id), droid(&s, h.id));
        assert!(q.adult(&s.clock) && d.firm == Some(y) && d.owner == 0 && d.on && matches!(d.model().id, "knacker" | "remnant" | "gleaner"), "{}", q.name());
        let make = |at: Seat| { let l = d.limb(at).expect("both arms"); if matches!(l.model().id, "knacker" | "remnant" | "gleaner") { crate::droid::knackers::lent(l) } else { (l.class, l.model) } };
        assert!(make(Seat::ArmL) != make(Seat::ArmR), "{}: two arms of one make", q.name());
        eprintln!("{:<10} at {:<8} {:?}, likes it {:.2}: {}", q.given, h.post, h.ways.bent, h.relish, d.describe());
    }
    let n = m.crew.len() as f32;
    let like = m.crew.iter().filter(|h| h.relish > 0.45).count() as f32;
    assert!((0.55..=0.85).contains(&(like / n)), "{like} of {n} like it");
    assert_eq!(m.crew.iter().filter(|h| h.ways.bent == Bent::Soft && h.relish < 0.1).count(), 1);
    assert!(m.crew.iter().any(|h| h.ways.bent == Bent::Sour && h.relish < 0.2));
    assert!(m.crew.iter().all(|h| h.ways.mate != 0 && h.ways.mate != h.id));
    in_order(&s);
    // (and there is no need for more of them the night after)
    s.hires(y);
    assert_eq!(s.works.mills.at(y).expect("a works").crew.len(), m.crew.len());
}

/// They know it: which one it was that they have come past, that there was somebody in it, and what comes next. And nobody knows what they have neither seen nor been told.
#[test]
fn whoever_hangs_there_knows_it() {
    let (mut s, _, y) = both();
    let g = a_mill(&mut s, y);
    let v: Vec<Id> = [Class::Nandroid, Class::Basic, Class::Labor].into_iter().map(|c| somebody(&mut s, y.0, c)).collect();
    hung(&mut s, y, &g, "loop7.2", &v, 0);
    let tok = s.works.mills.at(y).and_then(|m| m.token_of(v[1])).expect("on the Line");
    assert!(s.works.mills.at(y).and_then(|m| m.inside(v[1])).is_none_or(|i| i.seen == 0 && i.next().is_none()));
    let node = |n: &str| g.nodes.iter().position(|x| x == n).expect("a switch") as u8;
    let fear = s.p(v[1]).mood.fear;
    s.goes_past(y, &g, tok, node("@strip"));
    let i = s.works.mills.at(y).and_then(|m| m.inside(v[1])).expect("something goes on in it").clone();
    assert!(i.has_seen("strip") && !i.has_seen("header") && i.next().is_none(), "one has only gone past it");
    assert!(s.p(v[1]).mood.fear > fear);
    // ---- and now it is for them
    let st = g.st("sorter");
    s.works.mills.at_mut(y).expect("a works").works.flow.tok_mut(tok).to = Some(st);
    s.goes_past(y, &g, tok, node("@sorter"));
    s.looks_in(y, &g, tok, st);
    let i = s.works.mills.at(y).and_then(|m| m.inside(v[1])).expect("something goes on in it").clone();
    assert!(i.next() == Some("Auntie") && i.sure > 0.9 && i.has_seen("sorter"));
    // ---- whoever hangs beside them is beside them
    let a = s.about_them(y, &g, tok);
    assert_eq!(a.near, [v[0], v[2]]);
    // ---- and is told of it, by somebody who warns the next one
    let t = s.told_where_it_hangs(v[1]).expect("one can say where it is");
    assert!(t.contains("Auntie") && t.contains("rail") && !t.contains("the collar"), "{t}");
}

/// There is nothing to be done, and they do something: not the same thing, not all of them, and what somebody does most of is a matter of who they are.
#[test]
fn what_somebody_does_who_can_do_nothing() {
    let (mut s, _, y) = both();
    let g = a_mill(&mut s, y);
    let v: Vec<Id> = [Class::Nandroid, Class::Basic, Class::Fembot, Class::Labor, Class::Nandroid, Class::Basic].into_iter().map(|c| somebody(&mut s, y.0, c)).collect();
    hung(&mut s, y, &g, "down.7", &v, 0);
    let (tok, now) = (s.works.mills.at(y).and_then(|m| m.token_of(v[2])).expect("on the Line"), s.clock.t);
    let mut did: std::collections::BTreeMap<Does, usize> = Default::default();
    let mut r = Rng::new(5);
    for k in 0..300 {
        for id in &v {
            let t = s.works.mills.at(y).and_then(|m| m.token_of(*id));
            let Some(t) = t else { continue };
            let a = s.about_them(y, &g, t);
            if let Some(d) = s.a_turn(y, &g, *id, &a, &mut r) { *did.entry(d).or_default() += 1; }
        }
        if k == 40 { assert!(did.len() >= 7, "{did:?}"); }
    }
    eprintln!("{did:?}");
    let all: usize = did.values().sum();
    assert!(did.values().all(|n| *n < all * 6 / 10));
    let still: Vec<Id> = v.iter().copied().filter(|i| s.works.mills.at(y).is_some_and(|m| m.token_of(*i).is_some())).collect();
    // (they have got to know one another, and some of them by heart)
    assert!(still.iter().any(|i| s.works.mills.at(y).and_then(|m| m.inside(*i)).is_some_and(|x| !x.names.is_empty() || x.friend != 0)));
    assert!(still.iter().all(|i| { let q = s.p(*i); q.mood.fear.is_finite() && (0.0..=1.0).contains(&q.mood.fear) }));
    // ---- a brawler pulls at it more than somebody who is afraid; and whoever has given up does next to nothing
    let (mut hard, mut soft) = (0.0, 0.0);
    let i = s.works.mills.at_mut(y).expect("a works").inside_mut(v[2], now).clone();
    let a = About { near: [v[1], v[3]], hand: 0, ..Default::default() };
    for (aggro, x) in [(0.95, &mut hard), (0.05, &mut soft)] {
        let q = s.p_mut(v[2]);
        let mut p = (*q.nature()).clone();
        p.temper.aggro = aggro;
        q.pheno = Some(std::sync::Arc::new(p));
        *x = leanings(s.p(v[2]), &i, &a).iter().find(|l| l.0 == Does::Pulls).expect("it is one of them").1;
    }
    assert!(hard > 1.5 * soft, "{hard} and {soft}");
    let gone = super::victims::Inside { gone: 0.95, ..i.clone() };
    let w = leanings(s.p(v[2]), &gone, &a);
    let limp = w.iter().find(|l| l.0 == Does::Limp).expect("it is one of them").1;
    assert!(w.iter().filter(|l| l.0 != Does::Limp).all(|l| l.1 < limp) && manner(s.p(v[2]), Some(&gone)) == bloom_mill::station::Temper::Numb);
    let _ = tok;
}

/// A cuff gives, and there is nobody about; and one of them stands in the street, and is nobody's. The frame goes on without them. They do not forget it, not in a month; nor do they
/// care for a hand at the back of the neck.
#[test]
fn somebody_gets_out_and_it_stays_with_them() {
    let (mut s, w, y) = both();
    let g = a_mill(&mut s, y);
    let owner = grown(&s, y.0, |_| true);
    let (id, friend) = (somebody(&mut s, y.0, Class::Fembot), somebody(&mut s, y.0, Class::Nandroid));
    hung(&mut s, y, &g, "up", &[id, friend], owner);
    let hang = |s: &Society| s.works.mills.at(y).expect("a works").works.flow.toks.len();
    let n = hang(&s);
    let now = s.clock.t;
    for m in ["strip", "header", "furnace"] { s.works.mills.at_mut(y).expect("a works").inside_mut(id, now).seen |= 1 << clip(m).expect("one of them"); }
    s.works.mills.at_mut(y).expect("a works").inside_mut(id, now).names.push(friend);
    (s.works.mills.at_mut(y).expect("a works").inside_mut(id, now).cuff, s.works.mills.at_mut(y).expect("a works").inside_mut(id, now).whispered) = (1.0, true);
    s.clock.t += 0.8 * DAY;
    let mut r = Rng::new(11);
    let mut turns = 0;
    while s.works.mills.at(y).is_some_and(|m| m.token_of(id).is_some()) {
        turns += 1;
        assert!(turns < 4000, "it is open, and nobody goes");
        let t = s.works.mills.at(y).and_then(|m| m.token_of(id)).expect("just looked");
        if let Some(m) = s.works.mills.at_mut(y) { let i = m.inside_mut(id, now); (i.cuff, i.whispered) = (1.0, true); }
        let a = s.about_them(y, &g, t);
        s.a_turn(y, &g, id, &a, &mut r);
    }
    assert_eq!(hang(&s), n, "the frame goes on without them");
    in_order(&s);
    let d = droid(&s, id);
    assert!(d.owner == 0 && d.firm.is_none() && d.berth == Berth::Free && s.p(id).town == y.0 && s.towns[y.0 as usize].folk.contains(&id));
    let m = d.marks.as_deref().expect("it has left something").clone();
    assert!(m.by == owner && m.neck > 0.2 && m.chain > 0.2 && m.heat > 0.2 && m.names.iter().any(|n| n.0 == friend) && m.hours > 10.0, "{m:?}");
    assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Hung && m.by == owner) && s.p(id).journal.iter().any(|n| n.text.contains("hooks")));
    // ---- a month later
    for _ in 0..30 {
        s.clock.t += DAY;
        s.night_of(id);
    }
    let l = droid(&s, id).marks.as_deref().expect("still").clone();
    assert!(l.neck < m.neck && l.neck > 0.35 * m.neck, "{} and then {}", m.neck, l.neck);
    let q = s.p(id);
    assert!(q.memory.iter().any(|m| m.act == Deed::Hung && m.vivid(s.clock.t) > 0.1), "they have forgotten it");
    assert!(q.tie(owner).is_some_and(|t| t.trust < 0.3));
    let t = s.what_it_has_left(id).expect("one can say so");
    assert!(t.contains("neck") && t.contains(&s.p(friend).given) && t.contains(&s.name(owner)), "{t}");
    let _ = w;
}

/// It gathers in her, and one night she does something about it. Not every night, and not every week; and mostly nobody has seen. And whoever likes it never does.
#[test]
fn the_one_who_cannot_bear_it() {
    let (mut s, _, y) = both();
    let g = a_mill(&mut s, y);
    s.hires(y);
    let v: Vec<Id> = (0..9).map(|k| somebody(&mut s, y.0, Class::ALL[k % 4])).collect();
    hung(&mut s, y, &g, "down.14", &v, 0);
    let mut r = Rng::new(8);
    let (mut nights, mut last) = (vec![], 0);
    let mut others = 0;
    for day in 0..120 {
        s.clock.t += DAY;
        let m = s.works.mills.at(y).expect("a works").clone();
        for h in &m.crew {
            // (a dozen go through her hands in a day, and as many through everybody else's)
            for k in 0..12 { s.has_done(y, h.id, v[(k + day) % v.len()], &h.post, "cell", true, &mut r); }
        }
        s.the_crew_by_night(y);
        let m = s.works.mills.at(y).expect("a works");
        let she = m.crew.iter().filter(|h| h.ways.bent == Bent::Soft).map(|h| h.ways.helped).sum::<u16>();
        if she > last { nights.push(day); }
        last = she;
        others = others.max(m.crew.iter().filter(|h| h.relish > 0.45).map(|h| h.ways.helped).sum::<u16>());
        in_order(&s);
        // (whoever she has let out by the small door is not there any more: somebody else has come in)
        let there: Vec<Id> = m.souls().map(|x| x.1).collect();
        if there.len() < 5 { let v: Vec<Id> = (0..4).map(|k| somebody(&mut s, y.0, Class::ALL[k % 4])).collect(); hung(&mut s, y, &g, "down.28", &v, 0); }
    }
    eprintln!("in a hundred and twenty nights, on {nights:?}");
    assert!((2..=26).contains(&nights.len()), "{nights:?}");
    assert_eq!(others, 0);
}

/// They wear out like anybody. They read it on the list, and three days later they go up the Line; and there is somebody at the lever, made for it.
#[test]
fn they_are_on_the_list_themselves() {
    let (mut s, _, y) = both();
    a_mill(&mut s, y);
    s.hires(y);
    let h = s.works.mills.at(y).expect("a works").crew.iter().find(|h| h.post == "pull").expect("somebody pulls").clone();
    for q in Seat::ALL { if let Some(l) = s.p_mut(h.id).droid.as_mut().and_then(|d| d.limb_mut(q)) { l.grade = 1; } }
    s.clock.t += DAY;
    s.the_crew_by_night(y);
    let now = s.works.mills.at(y).and_then(|m| m.hand(h.id)).expect("still there").clone();
    assert!(now.ways.listed > 0.0 && s.p(h.id).journal.iter().any(|n| n.text.contains("alphabetical")));
    assert!(s.how_it_works_there(h.id).is_some_and(|t| t.contains("on the list")));
    for _ in 0..4 { s.clock.t += DAY; s.the_crew_by_night(y); }
    let m = s.works.mills.at(y).expect("a works");
    assert!(m.hand(h.id).is_none() && m.crew.iter().any(|o| o.post == "pull" && o.id != h.id));
}

/// By a name, or by a number, whoever hangs there is found, and what there is left of them; and is had back, for so many coins, if one has them. Whoever comes after it is over is told when that was.
#[test]
fn found_by_name_and_had_back() {
    let (mut s, _, y) = both();
    let g = a_mill(&mut s, y);
    let owner = grown(&s, y.0, |_| true);
    let (id, other) = (somebody(&mut s, y.0, Class::Nandroid), somebody(&mut s, y.0, Class::Basic));
    hung(&mut s, y, &g, "down.7", &[id, other], owner);
    let name = s.p(id).given.clone();
    let v = s.who_is_there(y, &name.to_lowercase()[..4]);
    let f = v.iter().find(|f| f.who == id).expect("it is written down").clone();
    assert!(f.still == Still::Hangs && f.state.starts_with("whole, awake; on the Line") && f.costs.is_some_and(|c| c > 4.0), "{f:?}");
    assert_eq!(s.who_is_there(y, &format!("lot {}", f.lot)).first().map(|f| f.who), Some(id));
    assert!(s.who_is_there(y, "nobody of that name").is_empty());
    // ---- nobody has it on account
    s.p_mut(owner).coins = 1.0;
    assert!(s.fetches_back(owner, y, id).is_err());
    s.p_mut(owner).coins = 500.0;
    let all = money(&s);
    let n = s.fetches_back(owner, y, id).expect("it can be had");
    assert!(n > 0.0 && (money(&s) - all).abs() < 0.05);
    let m = s.works.mills.at(y).expect("a works");
    let d = &m.works.flow.get(m.token_of(id).expect("still on the way")).expect("a docket").c.docket;
    assert!(d.errand == Errand::Owner && m.orders.iter().any(|o| o.by == owner && o.lot == f.lot && o.no == d.order) && m.inside(id).is_some_and(|i| i.hope == 1.0));
    // ---- and there they stand
    let now = s.clock.t;
    s.p_mut(owner).tie_mut(id, now).like = 0.4;
    s.is_had_back(owner, y, id);
    assert!(s.p(id).memory.iter().any(|m| m.act == Deed::Fetched && m.by == owner) && droid(&s, id).marks.is_some());
    assert!(s.p(id).tie(owner).is_some_and(|t| t.trust <= 0.0), "it was they who signed");
    // ---- somebody else has waited too long
    s.die(other, "the fire", 0);
    let f = s.asks_after(y, other).expect("it is written down");
    assert!(f.still == Still::Ended && f.costs.is_none());
    s.works.wants.insert(owner, crate::life::owners::Want { aim: Aim::Fetch, whom: other, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
    let d = s.about_a_part(owner, Some(y)).expect("they are told");
    assert!(d.late.is_some_and(|f| f.who == other) && s.p(owner).mood.grief > 0.2 && !s.works.wants.contains_key(&owner));
}

/// The old one goes in over the scales and the new one goes home; and what one purse has less another has more. The one who comes has been told which stair.
#[test]
fn the_old_for_the_new() {
    let (mut s, w, y) = both();
    a_mill(&mut s, y);
    s.towns[y.0 as usize].treasury += 3000.0;
    let owner = grown(&s, y.0, |_| true);
    s.p_mut(owner).coins = 4000.0;
    let old = somebody(&mut s, y.0, Class::Nandroid);
    s.give_android(old, owner);
    for q in Seat::LIMBS { if let Some(l) = s.p_mut(old).droid.as_mut().and_then(|d| d.limb_mut(q)) { l.grade = 2; } }
    if s.on_offer(w).is_empty() { let n = somebody(&mut s, w.0, Class::Nandroid); s.into_the_window(w, n, 200.0); }
    assert!(s.would_trade(owner, old, 1.0), "there is one in the window, and money in the house");
    s.works.wants.insert(owner, crate::life::owners::Want { aim: Aim::Trade, whom: old, seat: None, much: 0.8, coins: 0.0, since: s.clock.t, tried: 0 });
    assert_eq!(s.where_about_parts(owner), Some((y, old)));
    let all = money(&s);
    let d = s.about_a_part(owner, Some(y)).expect("they take anything");
    assert!((money(&s) - all).abs() < 0.1, "{} and then {}", all, money(&s));
    let new = d.with;
    assert!(new != 0 && droid(&s, new).owner == owner && droid(&s, old).owner == 0 && !s.works.wants.contains_key(&owner));
    assert!(s.p(new).journal.iter().any(|n| n.text.contains(&s.p(old).given)) && s.p(new).tie(old).is_some());
    assert!(s.p(old).memory.iter().any(|m| matches!(m.act, Deed::Parted | Deed::Hung) && m.by == owner));
    assert!(s.towns[y.0 as usize].news.iter().any(|n| n.act == Deed::Hung && n.by == owner), "the town has heard of it");
    assert!(droid(&s, old).past.iter().any(|p| p.what == Change::Sold));
    let _ = until;
}

/// What may be ticked costs what it says on the board, and is written on the slip; and nobody pays with what they have not got.
#[test]
fn mercy_is_on_the_price_list() {
    let (mut s, _, y) = both();
    a_mill(&mut s, y);
    s.towns[y.0 as usize].treasury += 1000.0;
    let owner = grown(&s, y.0, |_| true);
    let mut got = vec![];
    for ticks in [Ticks::default(), Ticks { off: true, days: true, keep: 7, ..Default::default() }] {
        let id = { let c = Class::Basic; let at = s.middle(y.0); s.make_android(&Draft { model: Some(1), ..Draft::new(c, Role::None, y.0, 2) }, at) };
        s.give_android(id, owner);
        s.p_mut(owner).coins = 100.0;
        let n = s.gives_up(id, owner, y, ticks, Why::Worn).expect("the papers are in order");
        got.push((s.p(owner).coins, n.coins, ticks.costs()));
    }
    assert!((got[0].0 - got[1].0 - 14.0).abs() < 1.5 && got[1].2 == 14.0, "{got:?}");
    // (somebody else's is not theirs to give)
    let (id, thief) = (somebody(&mut s, y.0, Class::Basic), grown(&s, y.0, |q| q.id != owner));
    s.give_android(id, owner);
    assert!(s.gives_up(id, thief, y, Ticks::default(), Why::None).is_none());
    assert!(FORTNIGHT > 13.0 * DAY);
}

/// Whoever is not grown is not let in: they do not look for it, do not find it, and are not sent.
#[test]
fn nobody_who_is_not_grown() {
    let (mut s, _, y) = both();
    let small: Vec<Id> = s.mortals(y.0 as usize).filter(|i| *i > 1 && !s.p(*i).adult(&s.clock)).collect();
    assert!(!small.is_empty() && small.iter().all(|i| !s.is_let_in(*i, y)) && s.arch(y) == RECYCLER);
    let from = s.clock.t;
    let (mut came, mut shopped) = (0, 0);
    while s.clock.t < from + 6.0 * DAY {
        let t = s.clock.t + 20.0;
        s.advance(t);
        for i in &small {
            let Some(e) = &s.errands[*i as usize] else { continue };
            shopped += (e.goal == Goal::Shop) as usize;
            came += (e.lot == Some(y) && matches!(e.goal, Goal::Shop | Goal::Refit | Goal::Charge | Goal::Work)) as usize;
        }
    }
    eprintln!("{} of them, {shopped} times in a shop, {came} times there", small.len());
    assert_eq!(came, 0);
}

/// Whatever a score asks for, or anybody has on their mind there, there are words for it, and nobody says what they do not know.
#[test]
fn there_is_something_to_be_said() {
    let (mut s, _, y) = both();
    let g = a_mill(&mut s, y);
    s.hires(y);
    let v: Vec<Id> = (0..4).map(|k| somebody(&mut s, y.0, Class::ALL[k])).collect();
    hung(&mut s, y, &g, "loop7.3", &v, 0);
    s.works.mills.watched = Some(y);
    let hand = s.works.mills.at(y).expect("a works").crew.iter().find(|h| h.post == "strip").expect("somebody").id;
    for (who, about) in [(Voice::Victim, "hung"), (Voice::Victim, "names"), (Voice::Victim, "sing"), (Voice::Staff, "tells"), (Voice::Staff, "begged"), (Voice::Staff, "mates"), (Voice::Staff, "worn")] {
        s.may_say(y, who, about, v[1], hand, 0);
        let line = s.works.mills.said.pop().expect("on the list");
        for _ in 0..6 {
            let Some(w) = s.words_for(&g, &line) else { panic!("nothing about {about}") };
            assert!(!w.text.contains('{') && w.text.len() > 1 && w.who == if who == Voice::Staff { hand } else { v[1] }, "{w:?}");
        }
    }
    // (whoever is off says nothing)
    s.p_mut(v[1]).droid.as_mut().expect("made").on = false;
    s.may_say(y, Voice::Victim, "hung", v[1], 0, 0);
    let line = s.works.mills.said.pop().expect("on the list");
    assert!(s.words_for(&g, &line).is_none());
    let _ = (BEAT, Mercy::Cuff);
}
