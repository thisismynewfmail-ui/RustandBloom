//! Whether all of that is so: those who hang there, those who work there, and those who come in at the front.

use super::crew::{hands_of_a_house, Mercy};
use crate::civ::land::Land;
use crate::life::stage::Stage;
use crate::world::chunk::Store;
use crate::world::gen::Generator;
use glam::Vec3;
use super::desk::{Still, Ticks, Why, FORTNIGHT};
use super::taste::Bent;
use super::victims::{clip, leanings, manner, About, Does};
use super::*;
use crate::civ::arch::RECYCLER;
use crate::civ::style::KURO;
use crate::droid::{Berth, Change, Seat};
use crate::life::bay::tests::{both, money};
use crate::life::made::tests::in_order;
use crate::life::made::Draft;
use crate::life::mind::Goal;
use crate::life::owners::Aim;
use crate::life::person::{Deed, Person, Role, PLAYER};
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
    let (w, behind) = (g.tr(way), 2_400_000 * v.len().saturating_sub(1) as u32);
    let first = g.ways[w as usize].um.min(9_000_000.max(behind));
    for (k, id) in v.iter().enumerate() { hangs_at(s, l, w, first.saturating_sub(2_400_000 * k as u32), *id, by); }
}
/// Somebody hangs in a frame, so many thousandths of a millimetre along such a way.
fn hangs_at(s: &mut Society, l: Place, way: bloom_mill::flow::Tr, um: u32, id: Id, by: Id) {
    let now = s.clock.t;
    s.towns.iter_mut().for_each(|t| t.folk.retain(|x| *x != id));
    s.towns[l.0 as usize].folk.push(id);
    s.leave_post(id);
    s.drop_errand(id);
    let q = s.p_mut(id);
    (q.town, q.home) = (l.0, Some(crate::life::person::Post { town: l.0, lot: l.1, spot: u16::MAX }));
    let name = q.given.clone();
    s.works.mills.next_lot += 1;
    let no = s.works.mills.next_lot;
    let mut docket = Docket { lot: no, framed: true, ..Default::default() };
    s.reads_the_scales(&It::Soul(id), &mut docket);
    let m = s.works.mills.at_mut(l).expect("a works");
    let tok = m.works.flow.add(Where::Floor, None, Cargo { docket, it: It::Soul(id) });
    m.works.flow.put_at(tok, way, um);
    m.lots.push(Ticket { no, who: id, name, by, when: now, paid: 20.0, ..Default::default() });
    s.people[id as usize].droid.as_deref_mut().expect("made").berth = Berth::Line(key(l), tok);
    s.works.mills.at_mut(l).expect("a works").inside_mut(id, now);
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
    assert!(m.crew.len() == hands_of_a_house(tier) && (8..=14).contains(&m.crew.len()), "{}", m.crew.len());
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
    let node = |n: &str| g.nodes.iter().position(|x| x == n).expect("a switch") as bloom_mill::flow::Nd;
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
    // ---- and so they are told what is on their zinc, that it can still be undone, and who might do that
    let lot = s.works.mills.at(y).and_then(|m| m.page_of(v[1])).expect("a page").no;
    assert!(t.contains(&format!("lot {lot} ")) && t.contains("no letter behind the number yet") && !t.contains("undo your cuffs"), "{t}");
    let floor = plan::floors(s.works.mills.at(y).expect("a works").house)[1];
    s.works.mills.at_mut(y).expect("a works").guests.push(super::crew::Guest { who: PLAYER, there: true, floor, ..Default::default() });
    let k = s.works.mills.at_mut(y).expect("a works").works.flow.tok_mut(tok);
    k.c.docket.letter = Letter::C;
    let t = s.told_where_it_hangs(v[1]).expect("one can say where it is");
    assert!(t.contains("C: into the cube") && (floor != -7 || t.contains("undo your cuffs")), "{t}");
    // ---- whoever waits in the hall yet has been told something else
    let who = somebody(&mut s, y.0, Class::Fembot);
    let by = s.mortals(y.0 as usize).find(|i| *i > PLAYER && !s.p(*i).made() && s.p(*i).adult(&s.clock)).expect("somebody of the town");
    s.give_android(who, by);
    s.gives_up(who, by, y, super::desk::Ticks::default(), super::desk::Why::New).expect("they have the papers");
    let t = s.told_where_it_hangs(who).expect("one can say where it is");
    assert!(t.contains("front hall") && t.contains(&s.p(by).given), "{t}");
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

/// The house itself, block by block, with whoever is in it, and somebody with a coat on on one of its galleries, before the station of that name.
pub fn in_there(s: Society, l: Place, at: &str) -> Stage {
    let lot = &s.land.towns[l.0 as usize].lots[l.1 as usize];
    let (w, d) = lot.stand.span();
    let store = Arc::new(Store::default());
    let gen = Generator { map: s.land.map.clone(), over: Some(s.land.clone()) };
    for cx in (lot.stand.x >> 5) - 1..=((lot.stand.x + w) >> 5) + 1 { for cz in (lot.stand.z >> 5) - 1..=((lot.stand.z + d) >> 5) + 1 { store.insert(gen.column(cx, cz)); } }
    let mut st = Stage::new(s, store);
    // (whoever is given something, or somebody, has to be there to take it)
    let t = st.soc.clock.t;
    (st.me().died, st.me().born) = (None, t - 30.0 * 48.0 * DAY);
    let (stand, face, _) = st.soc.lever_of(l, at).expect("there is such a station");
    let to = st.step_off(stand + (stand - face).with_y(0.0).normalize() * 2.5, 3, |q| (q - stand).length() + 9.0 * (q.y - stand.y).abs()).unwrap_or(stand);
    (st.you.here, st.you.pos, st.you.eye) = (true, to, to + Vec3::Y * 1.62);
    st.soc.works.mills.watched = Some(l);
    st
}
/// One works of either house: the town's, and the black one. (Not one of the great ones in the capitals: those are otherwise.)
fn both_houses(land: &Land, s: &Society) -> [Option<Place>; 2] {
    [false, true].map(|black| s.lots.keys().copied().filter(|l| s.arch(*l) == RECYCLER && !crate::civ::own::great::is_great(s.drawn(*l)) && land.stands(*l) && (land.towns[l.0 as usize].lots[l.1 as usize].order.culture == KURO) == black).min())
}

/// Every lever has a place before it where one can stand, on the floor on which the plan has it, in both houses; and the face of whoever is in it is before one's eyes from there.
#[test]
fn every_lever_can_be_got_at() {
    let s = crate::life::society::tests::world(5);
    let land = s.land.clone();
    let mut bad = vec![];
    for (n, l) in both_houses(&land, &s).into_iter().enumerate() {
        let Some(l) = l else { panic!("no works of house {n}") };
        let mut s = crate::life::society::tests::world(5);
        let g = a_mill(&mut s, l);
        let mut st = in_there(s, l, "hang");
        let street = st.soc.entry(l)[1];
        for o in super::crew::posts_of_a_house(n as u8) {
            let (at, face, yaw) = st.soc.lever_of(l, o).expect("it stands somewhere");
            let floor = g.posts[g.find(o).expect("it is in the plan") as usize].floor;
            assert!((at.y - street - floor as f32).abs() < 1.6 && (face - at).with_y(0.0).dot(crate::life::live::dir_of(yaw)) > 1.0, "{o}: {at} {face}");
            assert_eq!(st.floor_there(l, at), floor, "{o}");
            if !st.standable(at) {
                // (where one could, in the machine's own room: the nearest first)
                let q = crate::civ::own::mill::layout(n as u8);
                let m = q.machine(o).or_else(|| q.machines.iter().find(|q| q.make == o)).expect("a machine");
                let room = crate::civ::own::mill::in_the_world(&st.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand);
                let mut v: Vec<(f32, [f32; 2])> = (-9..=9).flat_map(|x| (-12..=2).map(move |z| [x as f32 * 0.5, z as f32 * 0.5])).filter(|p| st.standable(room.transform_point3(m.spot([p[0], 0.0, p[1]])))).map(|p| ((p[0] + 3.0).hypot(p[1] + 1.7), p)).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                bad.push(format!("{n}: {o}, on {floor}, at {at}; one could at {:?}", v.iter().take(10).map(|p| p.1).collect::<Vec<_>>()));
            }
        }
    }
    assert!(bad.is_empty(), "nobody can stand there:\n{}", bad.join("\n"));
}

/// And from every lever one gets to the stairs on foot, with all the machines set up as they stand: whoever works there is not shut in between two of them, and does not jump down the shaft when they want to go
/// after somebody. (`TRIAL=levers`, `trial::levers`, says what stands in the way, and where one could stand instead.)
#[test]
fn from_every_lever_one_gets_to_the_stairs() {
    let s = crate::life::society::tests::world(5);
    let land = s.land.clone();
    let mut bad = vec![];
    for (n, l) in both_houses(&land, &s).into_iter().enumerate() {
        let l = l.expect("a works of either house");
        let mut s = crate::life::society::tests::world(5);
        a_mill(&mut s, l);
        let id = somebody(&mut s, l.0, Class::Basic);
        let mut st = in_there(s, l, "hang");
        st.set_up_the_machines();
        let (street, store, first) = (Vec3::from(st.soc.entry(l)), st.store.clone(), st.soc.lever_of(l, "hang").expect("a lever").0);
        st.put_here(id, first);
        let legs = { let a = st.get(id).expect("they stand there"); st.legs(a) };
        for o in super::crew::posts_of_a_house(n as u8) {
            let at = st.soc.lever_of(l, o).expect("it stands somewhere").0;
            let to = st.soc.by_the_stairs(at, street).first().copied().unwrap_or(street);
            if !st.space.path(&store, at, to, 1.0, &legs, 20_000).1 { bad.push(format!("{}: {o}, at {at}", ["the municipal one", "the black one"][n])); }
        }
    }
    assert!(bad.is_empty(), "nobody gets away from there:\n{}", bad.join("\n"));
}

/// They are at their levers, in sight as well as out of it: whoever comes down finds them there, on their feet, each at the station that is theirs; and nobody is up in the shop.
#[test]
fn they_are_at_their_levers() {
    let (mut s, _, y) = both();
    a_mill(&mut s, y);
    s.hires(y);
    let crew: Vec<(Id, String)> = s.works.mills.at(y).expect("a works").crew.iter().map(|h| (h.id, h.post.clone())).collect();
    for (id, post) in &crew {
        let at = s.lever_of(y, post).expect("it stands somewhere").0;
        assert!((Vec3::from(s.whereabouts(*id)) - at).length() < 0.1, "{} at {post}", s.p(*id).given);
        assert!(!s.present(y).any(|i| i == *id), "nobody meets them upstairs");
    }
    // ---- three days later, and somebody has come down
    let t = s.clock.t + 3.0 * DAY;
    s.advance(t);
    let mut st = in_there(s, y, "lamps");
    for _ in 0..240 { st.tick(1.0 / 12.0); }
    let floor = st.floor_there(y, st.you.pos);
    assert_eq!(floor, -14);
    let g = st.soc.works.mills.plans.get(&y).expect("a plan").clone();
    let (mut seen, mut late) = (0, Vec::<(Id, String)>::new());
    for (id, post) in &crew {
        // (whoever has gone to lend a hand has another lever before them just now)
        let now = st.soc.works.mills.at(y).and_then(|m| m.hand(*id)?.at).map_or(post.as_str(), |s| g.posts[s as usize].id);
        let Some(at) = st.soc.lever_of(y, now).map(|x| x.0) else { continue };
        let Some(a) = st.get(*id) else { continue };
        let far = (a.pos - at).length();
        eprintln!("{:<10} at {now:<8} {far:.1} m from it, {:?}, {:?}", st.soc.p(*id).given, a.stance, a.act);
        if far > 5.0 {
            let e = st.soc.errands[*id as usize].as_ref().map_or_else(|| "nothing".into(), |e| format!("{:?}, {:?}", e.goal, e.why));
            eprintln!("{:<10} is at {:.1}, and the lever at {at:.1}; is about: {e}; works there: {}; loose are {:?}", "", a.pos, st.soc.works_there(*id) == Some(y), st.soc.works.mills.ear.loose.iter().map(|x| (st.soc.p(x.who).given.clone(), x.held, x.after == *id)).collect::<Vec<_>>());
        }
        if st.floor_there(y, at) == floor { if far < 16.0 && (a.pos.y - at.y).abs() < 1.2 { seen += 1; } else { late.push((*id, post.clone())); } }
    }
    assert!(seen >= 2, "there is nobody at the levers of that floor");
    // ---- (everybody sees to two of them, and whoever has just gone from the one to the other is on their way: on foot, and in the black house that is up one stair and down another. But they get there)
    for _ in 0..2400 {
        if late.is_empty() { break; }
        st.tick(1.0 / 12.0);
        late.retain(|(id, post)| {
            let now = st.soc.works.mills.at(y).and_then(|m| m.hand(*id)?.at).map_or(post.as_str(), |s| g.posts[s as usize].id);
            st.soc.lever_of(y, now).zip(st.get(*id)).is_some_and(|(x, a)| (a.pos - x.0).length() > 4.0)
        });
    }
    assert!(late.is_empty(), "never got to their levers: {:?}", late.iter().map(|q| st.soc.p(q.0).given.clone()).collect::<Vec<_>>());
}

/// Somebody undoes somebody's cuffs, and there they stand on their own feet, and everybody who hangs there has seen it. Whoever works on that floor and likes it comes after them, has them by the
/// wrists, and hangs them on the next frame that comes by empty; and if somebody makes them let go, and there is a street at the end of it, they are out, and nobody's.
#[test]
fn somebody_is_let_down() {
    let (mut s, _, y) = both();
    s.works.mills.fitted = true;
    s.works.mills.all.clear();
    assert!(s.has_a_works(y), "there is a house for it");
    let mut st = in_there(s, y, "strip");
    // (somebody has come near: then it is as full of people as it has always been, and somebody is at every lever)
    st.soc.is_looked_into(y);
    for _ in 0..30 { st.tick(1.0 / 15.0); }
    let g = st.soc.works.mills.plans.get(&y).expect("a plan").clone();
    // (whoever strips there does not like to lose anybody: in another town it is somebody who looks the other way)
    if let Some(h) = st.soc.works.mills.at_mut(y).expect("a works").crew.iter_mut().find(|h| h.post == "strip") { (h.relish, h.ways.bent) = (0.7, Bent::Keen); }
    let hand = st.soc.works.mills.at(y).expect("a works").crew.iter().find(|h| h.post == "strip").expect("somebody strips").clone();
    // (it is the dice that say who works there, and not everybody goes after somebody: this one does)
    // (and it is the hour that says at which lever they stand: at this one)
    if let Some(h) = st.soc.works.mills.at_mut(y).and_then(|m| m.crew.iter_mut().find(|h| h.id == hand.id)) { (h.ways.bent, h.relish, h.at) = (Bent::Keen, 0.7, Some(g.st("strip"))); }
    let lever = st.soc.lever_of(y, "strip").expect("a lever").0;
    let floor = st.floor_there(y, lever);
    // ---- somebody hangs on the loop of that floor, as near to the lever as there is a place to stand under them
    let v: Vec<Id> = [Class::Nandroid, Class::Fembot].into_iter().map(|c| somebody(&mut st.soc, y.0, c)).collect();
    // (one stands where whoever has that lever comes past on their way to the stairs: not everywhere under the loop is a floor that anybody gets to on foot)
    // (they have two levers, and may have been at the other one, a floor further down, with somebody in it: now they are here, and have nothing in hand)
    let comes_here = |st: &mut Stage| {
        st.put_here(hand.id, lever);
        if let Some(m) = st.soc.works.mills.at_mut(y) { for t in m.tasks.iter_mut().filter(|t| t.1.hands == hand.id) { t.1.hands = 0; } if let Some(h) = m.crew.iter_mut().find(|h| h.id == hand.id) { h.at = Some(g.st("strip")); } }
        if let Some(a) = st.get_mut(hand.id) { a.halt(); a.pos = lever; }
    };
    comes_here(&mut st);
    let legs = { let a = st.get(hand.id).expect("at the lever"); st.legs(a) };
    let (store, stairs) = (st.store.clone(), st.soc.by_the_stairs(lever, Vec3::from(st.soc.entry(y))));
    let (way, good) = st.space.path(&store, lever, *stairs.first().expect("there is a stair on every floor"), 1.0, &legs, 20_000);
    assert!(good && way.len() > 1, "one does not get from that lever to the stairs: {} steps of it", way.len());
    let mut under: Option<(f32, bloom_mill::flow::Tr, u32, Vec3)> = None;
    for w in (0..g.ways.len()).filter(|w| g.ways[*w].floor == floor && g.ways[*w].id.starts_with("loop")) {
        for k in 1..12u32 {
            let um = g.ways[w].um / 12 * k;
            let f = |st: &mut Stage| -> bloom_mill::flow::Tok { let f = &mut st.soc.works.mills.at_mut(y).expect("a works").works.flow; let t = f.add(Where::Floor, None, Cargo::default()); f.put_at(t, w as bloom_mill::flow::Tr, um); t };
            let tok = f(&mut st);
            let at = st.soc.where_on_the_line(key(y), tok).expect("it is somewhere").0;
            st.soc.works.mills.at_mut(y).expect("a works").works.flow.gone(tok);
            for p in way.iter().map(|p| p.at).filter(|p| (p.y - lever.y).abs() < 0.8 && (*p - lever).length() < 14.0) {
                let far = (p - at).with_y(0.0).length();
                if under.is_none_or(|u| far < u.0) { under = Some((far, w as bloom_mill::flow::Tr, um, p)); }
            }
        }
    }
    let (far, w, um, q) = under.expect("there is a loop on that floor");
    assert!(far < 7.0, "nobody who hangs there comes nearer than {far} metres to where one can stand");
    for (k, id) in v.iter().enumerate() { hangs_at(&mut st.soc, y, w, um.saturating_sub(2_400_000 * k as u32), *id, 0); }
    (st.you.pos, st.you.eye) = (q, q + Vec3::Y * 1.62);
    st.muster();
    comes_here(&mut st);
    assert!(st.get(v[0]).is_some_and(|a| a.put) && st.could_be_let_down(v[0]), "they hang there, in sight");
    let hope = st.soc.works.mills.at(y).and_then(|m| m.inside(v[1])).map_or(0.6, |i| i.hope);
    st.lets_down(v[0], PLAYER).expect("one has only to undo it");
    assert!(st.soc.works.mills.at(y).expect("a works").token_of(v[0]).is_none() && droid(&st.soc, v[0]).berth == Berth::Free && droid(&st.soc, v[0]).marks.is_some());
    let a = st.get(v[0]).expect("still in sight");
    assert!(!a.put && (a.pos - q).length() < 3.0 && (a.pos.y - q.y).abs() < 1.2, "{} and {q}", a.pos);
    assert!(st.soc.works.mills.at(y).and_then(|m| m.guest(PLAYER)).is_some_and(|g| g.freed == 1) && st.soc.p(hand.id).tie(PLAYER).is_some_and(|t| t.like < 0.0));
    assert!(st.soc.works.mills.at(y).and_then(|m| m.inside(v[1])).is_some_and(|i| i.hope > hope - 0.1));
    // ---- and here comes whoever strips
    let held = |st: &Stage| st.soc.works.mills.ear.loose.first().map_or(0, |x| x.held);
    let mut t = 0.0;
    while held(&st) == 0 && t < 40.0 { st.tick(1.0 / 15.0); t += 1.0 / 15.0; }
    eprintln!("after {t:.1} s {} has hold of them; whoever strips is at {:?}, they are at {:?}", st.soc.p(held(&st)).given, st.get(hand.id).map(|a| a.pos), st.get(v[0]).map(|a| a.pos));
    assert!(held(&st) != 0, "nobody has come after them");
    assert!(st.soc.works.mills.at(y).and_then(|m| m.hand(held(&st))).is_some_and(|h| h.relish > 0.2 && h.ways.bent != Bent::Soft));
    // ---- somebody makes them let go, and it is a short way out
    let by = held(&st);
    st.get_mut(by).expect("in sight").react = crate::life::live::React::Startle { t: 60.0 };
    st.tick(1.0 / 15.0);
    assert_eq!(held(&st), 0);
    let out = Vec3::from(st.soc.land.street_by(st.soc.entry(y)[0] as i32, st.soc.entry(y)[2] as i32).expect("a street"));
    if let Some(a) = st.get_mut(v[0]) { a.halt(); a.pos = out; }
    (st.you.pos, st.you.eye) = (out + Vec3::X * 1.5, out + Vec3::new(1.5, 1.62, 0.0));
    st.tick(1.0 / 15.0);
    assert!(st.soc.works.mills.ear.loose.is_empty() && st.soc.p(v[0]).memory.iter().any(|m| m.act == Deed::Escaped), "they are out");
    assert!(droid(&st.soc, v[0]).owner == 0 && droid(&st.soc, v[0]).firm.is_none());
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
}

/// All of it, and nobody has a hand in it but they themselves: there is one in a kitchen, and somebody has made up their mind. They walk there, the two of them, in their own time; they come
/// back, and it is another one. And the one that did not come back hangs on the Line, and can be asked after by its name; and by the end of the week there is less of it, or nothing.
#[test]
fn from_a_kitchen_to_the_line() {
    let (mut s, w, y) = both();
    let t = s.clock.t + 30.0;
    s.advance(t);
    if s.works.mills.at(y).is_none() { eprintln!("there is no works yet that runs"); return; }
    s.towns[y.0 as usize].treasury += 3000.0;
    // ---- somebody who has one, and lives with it
    let kitchen = |s: &Society| s.mortals(y.0 as usize).filter(|i| *i > 1).find_map(|i| {
        let q = s.p(i);
        if !q.adult(&s.clock) || q.home.is_none() || s.is_away(i) || q.role == Role::Stock || s.works.wants.contains_key(&i) { return None; }
        let it = s.androids_of(i).into_iter().find(|a| { let a = s.p(*a); a.alive() && a.wakeful() && a.town == y.0 && !a.put() && a.home.map(|h| (h.town, h.lot)) == q.home.map(|h| (h.town, h.lot)) })?;
        Some((i, it))
    });
    let (owner, old) = kitchen(&s).unwrap_or_else(|| {
        let o = grown(&s, y.0, |_| true);
        let i = somebody(&mut s, y.0, Class::Nandroid);
        s.give_android(i, o);
        (o, i)
    });
    s.p_mut(owner).coins = 3000.0;
    if s.on_offer(w).is_empty() { let n = somebody(&mut s, w.0, Class::Nandroid); s.into_the_window(w, n, 200.0); }
    let (name, home) = (s.p(old).given.clone(), s.p(owner).home.map(|h| (h.town, h.lot)));
    assert!(s.would_trade(owner, old, 1.0));
    s.works.wants.insert(owner, crate::life::owners::Want { aim: Aim::Trade, whom: old, seat: None, much: 0.95, coins: 0.0, since: s.clock.t, tried: 0 });
    // ---- the day goes on, and so do they
    let mut went = false;
    let from = s.clock.t;
    while s.clock.t < from + 5.0 * DAY && droid(&s, old).owner == owner {
        let t = s.clock.t + 5.0;
        s.advance(t);
        went |= s.errands[owner as usize].as_ref().is_some_and(|e| e.lot == Some(y) && e.goal == Goal::Refit);
    }
    assert!(went && droid(&s, old).owner == 0, "nobody has gone anywhere in five days");
    eprintln!("after {:.1} hours {} has given up {name}", (s.clock.t - from) / crate::time::HOUR, s.name(owner));
    let new = s.androids_of(owner).into_iter().find(|i| *i != old && s.p(*i).journal.iter().any(|n| n.who.contains(&old))).expect("and has another one");
    assert_eq!(s.p(new).home.map(|h| (h.town, h.lot)), home, "it lives where the old one lived");
    // ---- and there is the old one
    let f = s.who_is_there(y, &name);
    let f = f.iter().find(|f| f.who == old).expect("it is written down");
    eprintln!("{} · {}", f.lot, s.as_a_slip(f));
    let mut been: Vec<String> = vec![];
    let t0 = s.clock.t;
    while s.clock.t < t0 + 7.0 * DAY {
        let t = s.clock.t + 20.0;
        s.advance(t);
        let Some(f) = s.asks_after(y, old) else { break };
        if been.last() != Some(&f.state) { been.push(f.state.clone()); }
        if f.still == Still::Ended { break; }
    }
    for b in &been { eprintln!("  {b}"); }
    assert!(been.iter().any(|b| b.contains("on the Line") || b.contains("just now")), "{been:?}");
    let q = s.p(old);
    assert!(!q.alive() || q.memory.iter().any(|m| matches!(m.act, Deed::Parted | Deed::Hung) && m.by == owner), "it has forgotten who signed");
    in_order(&s);
}

/// A fortnight, and nobody lifts a finger for it. In at the front come those whom somebody has had for years, with somebody beside them who has a reason, or none; some go home with a new one, some
/// come back within the week and want theirs again, and some of those are too late. All of it over the counter, all of it paid, and everybody who signs is grown.
#[test]
fn a_fortnight_over_the_counter() {
    let (mut s, _, _) = both();
    let from = s.clock.t;
    while s.clock.t < from + 14.0 * DAY { let t = s.clock.t + 30.0; s.advance(t); }
    let (mut signed, mut why, mut back, mut late) = (0, std::collections::BTreeMap::<String, usize>::new(), 0, 0);
    let had_one_before = |s: &Society| -> usize { s.works.mills.all.iter().map(|(l, _)| s.towns[l.0 as usize].folk.iter().filter(|i| s.p(**i).journal.iter().any(|n| n.when > from && n.text.contains("There was one before me"))).count()).sum() };
    let mut new = had_one_before(&s);
    // (there are more works than towns that anybody lives in yet)
    let works = s.works.mills.all.iter().filter(|(l, _)| s.mortals(l.0 as usize).next().is_some()).count();
    for (l, m) in &s.works.mills.all {
        for t in m.lots.iter().filter(|t| t.by > 1 && t.when > from) {
            let q = s.p(t.by);
            assert!(q.age(&s.clock) >= 18.0 && !q.made(), "{} has signed", q.name());
            signed += 1;
            *why.entry(t.why.clone()).or_default() += 1;
            back += t.steps.iter().any(|x| matches!(x.1, Step::Fetched(_))) as usize;
        }
        late += s.mortals(l.0 as usize).filter(|i| s.p(*i).journal.iter().any(|n| n.when > from && n.text.contains("It was too late"))).count();
    }
    eprintln!("{works} works in a fortnight: {signed} given up, {new} of them for a new one, {back} had back, {late} too late; {why:?}");
    assert!(signed >= 2 * works, "hardly anybody comes");
    assert!((signed as f32) < 9.0 * works as f32, "there will be nobody left to give up");
    assert!(why.len() >= 3);
    // (seven or eight in a fortnight, and of so few it may be that not one takes a new one home for the old: that is luck, and in five weeks somebody has)
    while new == 0 && s.clock.t < from + 35.0 * DAY {
        let to = s.clock.t + DAY;
        while s.clock.t < to { let t = s.clock.t + 30.0; s.advance(t); }
        new = had_one_before(&s);
    }
    assert!(new > 0, "nobody has had a new one for the old in {:.0} days", (s.clock.t - from) / DAY);
    in_order(&s);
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
        s.works.mills.ear = Default::default();
        for k in 0..6 {
            // (whoever has said all that there is to be said about it is silent; but once there was something)
            let Some(w) = s.words_for(&g, &line) else { assert!(k > 0, "nothing about {about}"); break };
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
