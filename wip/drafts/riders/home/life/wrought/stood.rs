//! The four who stand at home: whoever rings, whatever comes by night, whatever has been left on the bench, and what is read out at five past nine.

use super::home::AT_HOME;
use super::tests::{grown, somebody, stage};
use super::wares::Does;
use super::*;
use crate::droid::Class;
use crate::life::berth::tests::put_prop;
use crate::life::hands::{Then, Verb};
use crate::life::item::{self, RECIPES};
use crate::life::live::Live;
use crate::life::stage::{Event, Stage};
use crate::world::berths::{self, Trade};
use crate::world::props::{p, Prop};
use glam::Vec3;

const AT: Vec3 = Vec3::new(4.5, 64.0, 4.5);

/// Somebody of that class has been made into that for whoever it is, and it stands there. The furniture, its number, and who she is.
fn stands(st: &mut Stage, kind: &'static str, c: Class, to: Id, at: Vec3) -> (Prop, u32, Id) {
    let her = somebody(&mut st.soc, c, to);
    let no = st.soc.is_made_at_once(her, kind, to).unwrap_or_else(|e| panic!("{kind}: {e}"));
    let k = AT_HOME[["doorward", "nightwatch", "journeyman", "wireless"].iter().position(|w| *w == kind).expect("one of the four")];
    let q = put_prop(st, k, at, 0.0);
    st.soc.stands_there_now(no, q.id, q.pos);
    if !st.soc.p(her).wakeful() { st.soc.wake(her, to) }
    (q, no, her)
}
/// The player is somebody who is grown, and there.
fn here(st: &mut Stage, at: Vec3) {
    let t = st.soc.clock.t;
    let m = st.me();
    (m.died, m.born) = (None, t - 30.0 * 48.0 * DAY);
    m.body = Default::default();
    (st.you.here, st.you.pos, st.you.eye, st.you.look) = (true, at, at + Vec3::Y * 1.6, Vec3::NEG_Z);
}
fn beside(st: &mut Stage, id: Id, at: Vec3) {
    if let Some(a) = st.get_mut(id) { a.pos = at; return }
    st.live.push(Some(Box::new(Live::new(id, at, 0.0, 1.7, 3))));
    st.at.insert(id, st.live.len() - 1);
}
fn likes(s: &mut Society, who: Id, to: Id, like: f32) {
    let now = s.clock.t;
    let t = s.p_mut(who).tie_mut(to, now);
    (t.like, t.trust, t.fear, t.known) = (like, 0.0, 0.0, 0.6);
}
fn hour(st: &mut Stage, h: f64) {
    let t = st.soc.clock.t;
    st.soc.clock.t = (t / DAY).floor() * DAY + h * HOUR;
}
fn go(st: &mut Stage, secs: f32) {
    for _ in 0..(secs / 0.05).round() as usize { st.tick(0.05) }
}
fn says(st: &mut Stage, who: Id) -> Vec<String> {
    st.events.drain(..).filter_map(|e| if let Event::Say { who: w, text, .. } = e { (w == who).then_some(text) } else { None }).collect()
}

/// Each of the four is a piece of furniture with one place in it, and whoever is in it is there and nowhere else, however often it is carried off and set down.
#[test]
fn whoever_stands_at_home_is_in_it_and_stays_in_it() {
    let mut st = stage();
    here(&mut st, AT);
    for (i, kind) in ["doorward", "nightwatch", "journeyman", "wireless"].into_iter().enumerate() {
        let w = ware(kind).expect("a row");
        assert_eq!(w.items(), vec![item::goods(AT_HOME[i])], "{kind}");
        assert!(berths::sockets(AT_HOME[i]) == 1 && berths::make_of(AT_HOME[i]) == Some(w.id) && bloom_mill::station::by_id(w.id).is_some(), "{kind}");
        let (q, no, her) = stands(&mut st, kind, Class::ALL[i], PLAYER, AT + Vec3::X * (3.0 + 2.0 * i as f32));
        assert_eq!(st.whoever_is_in(q.id), vec![(0, her)], "{kind}");
        assert!(!st.with_whoever_stands_there(&q).is_empty(), "{kind}");
        // ---- lifted, she is in it: it is a thing in somebody's bag with her number on it
        assert!(st.soc.goes_with_it(her), "{kind}");
        assert!(st.soc.p(her).droid.as_deref().is_some_and(|d| d.berth == Berth::Wrought(no) && d.into == Some(no)));
        st.soc.stands_there_now(no, q.id, q.pos);
        assert_eq!(st.whoever_is_in(q.id), vec![(0, her)], "{kind}");
    }
    assert_eq!(berths::trade_of(p::DOORWARD), Some(Trade::Door));
}

/// She keeps in mind who has been, the last nine; and she draws the bolt for whom she has been told to, for whom she likes over .35, and for whoever has both arms full.
#[test]
fn a_doorward_knows_who_has_been_and_whom_she_lets_in() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(0.0, 0.0, -1.5));
    let v = grown(&st.soc, 14);
    let (q, no, her) = stands(&mut st, "doorward", Class::Nandroid, PLAYER, AT);
    for w in &v[..11] {
        beside(&mut st, *w, AT + Vec3::new(0.0, 0.0, -1.4));
        st.soc.clock.t += 60.0;
        st.has_been_at_the_door(her, *w, &q);
    }
    let came: Vec<Id> = st.soc.page(no).expect("a page").came.iter().map(|c| c.1).collect();
    assert_eq!(came, v[2..11].to_vec(), "the last nine");
    st.asks_whoever_stands_there(Verb::Been, &q);
    go(&mut st, 6.0);
    let told = says(&mut st, her).join(" ");
    assert!(told.contains(&st.soc.p(v[10]).given), "{told:?}");
    // ---- whom
    assert!(st.soc.is_to_let_in(no, v[12]) && !st.soc.is_to_let_in(no, v[12]), "told once, and told again that it is not so any more");
    likes(&mut st.soc, her, v[13], 0.36);
    assert!(st.soc.page(no).is_some_and(|w| w.lets.is_empty()));
    assert!(st.soc.p(her).tie(v[13]).is_some_and(|t| t.like > ware("doorward").expect("a row").num("likes")));
}

/// A hand at a lock that she minds is held for eight seconds, or as many of them as she cares to; and she calls. Whoever lives there may pick at it as long as they like.
#[test]
fn a_hand_at_her_lock_is_held() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(0.0, 0.0, -1.0));
    let whose = grown(&st.soc, 1)[0];
    let (_, no, her) = stands(&mut st, "doorward", Class::Basic, whose, AT);
    likes(&mut st.soc, her, whose, 1.0);
    st.soc.a_word_for(no);
    let c = (AT.x as i32, AT.y as i32, AT.z as i32);
    assert!(st.holds_on_to_the_hand(PLAYER, c));
    st.events.clear();
    st.you.pos = AT + Vec3::new(0.0, 0.0, -2.6);
    let mut t = 0.0;
    let mut held = 0.0;
    while t < 12.0 {
        go(&mut st, 0.25);
        t += 0.25;
        if st.events.iter().any(|e| matches!(e, Event::Tugged { .. })) { held = t }
        st.events.retain(|e| !matches!(e, Event::Tugged { .. }));
    }
    let long = 8.0 * st.soc.will(no, whose);
    assert!((held - long).abs() < 0.8, "held for {held} s, and it was to be {long}");
    assert!(says(&mut st, her).len() < 4);
    if let Some(d) = st.soc.p_mut(her).droid.as_deref_mut() { d.owner = PLAYER }
    assert!(!st.holds_on_to_the_hand(PLAYER, c), "whoever has her papers is not held");
}

/// Whatever comes out of the dark, she rings before it is within forty metres of the house; and whoever sleeps there wakes.
#[test]
fn a_night_watch_wakes_the_house_before_anything_is_within_forty_metres() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(3.0, 0.0, 3.0));
    let whose = grown(&st.soc, 1)[0];
    let (_, no, her) = stands(&mut st, "nightwatch", Class::Basic, whose, AT);
    likes(&mut st.soc, her, whose, 1.0);
    st.soc.a_word_for(no);
    hour(&mut st, 23.0);
    let id = st.spawn(crate::life::beast::HOUND, AT + Vec3::new(0.0, 0.0, -72.0), 5);
    let (mut rang, mut far) = (None, 72.0f32);
    for _ in 0..500 {
        far = (far - 3.4 * 0.05).max(5.0);
        if let Some(b) = st.beast_mut(id) { (b.pos, b.vel) = (AT + Vec3::new(0.0, 0.0, -far), Vec3::ZERO) }
        st.tick(0.05);
        if says(&mut st, her).iter().any(|s| s.contains("north")) { rang = Some(far); break }
    }
    let far = rang.expect("she rang");
    assert!(far > 40.0, "she rang when it was {far:.0} m off");
    // ---- by day she does not
    let mut st = stage();
    here(&mut st, AT);
    let (_, _, her) = stands(&mut st, "nightwatch", Class::Basic, PLAYER, AT + Vec3::X * 2.0);
    hour(&mut st, 12.0);
    let id = st.spawn(crate::life::beast::HOUND, AT + Vec3::new(0.0, 0.0, -30.0), 5);
    for _ in 0..80 { if let Some(b) = st.beast_mut(id) { (b.pos, b.vel) = (AT + Vec3::new(0.0, 0.0, -30.0), Vec3::ZERO) } st.tick(0.05); }
    assert!(!says(&mut st, her).iter().any(|s| s.contains("north")));
}

/// A bench is worth a grade more with her at the back of it, and two if her hands are deft; and what has been left to her she makes, one thing an hour, five at the most.
#[test]
fn a_journeyman_goes_on_with_what_has_been_left_to_her() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(0.0, 0.0, -1.0));
    let (q, no, her) = stands(&mut st, "journeyman", Class::Nandroid, PLAYER, AT);
    go(&mut st, 0.2);
    let c = (AT.x as i32, AT.y as i32, AT.z as i32);
    assert!((1..=2).contains(&st.lent_a_hand(c)), "{}", st.lent_a_hand(c));
    assert!(st.helped(PLAYER, Does::Bench).is_some_and(|h| h.no == no));
    st.at_bench = Some(c);
    assert_eq!(st.would_go_on_with_it(), Some(no));
    let k = RECIPES.iter().position(|r| r.take.len() == 1 && r.make.1 == 1 && !item::def(r.make.0).name.contains("hook")).expect("something plain");
    let r = &RECIPES[k];
    let mut n = 0;
    for _ in 0..7 {
        for (id, n) in r.take { st.me().bag.add(Stack::new(*id, *n)); }
        n += st.is_left_to_her(k).is_ok() as usize;
    }
    assert_eq!(n, 5, "five, and not more");
    // ---- hooks and cuffs she pushes back
    let bad = RECIPES.iter().position(|r| r.make.0 == item::CUFFS).expect("cuffs are made");
    assert!(st.is_left_to_her(bad).is_err());
    st.soc.clock.t += 3.2 * HOUR;
    st.soc.they_work_on();
    assert_eq!(st.soc.page(no).map(|w| w.bench.len()), Some(2), "one an hour");
    let had = st.me().bag.count(r.make.0);
    assert!(matches!(st.asks_whoever_stands_there(Verb::Collect, &q), Some(Then::Nothing)));
    assert!(st.me().bag.count(r.make.0) >= had + 3 || st.things.iter().any(|t| t.stack.id == r.make.0), "and one has it from her");
    assert_eq!(st.soc.p(her).bag.iter().count(), 0);
}

/// At seven the news, at five past nine whoever hangs there; and whoever hears a name that is theirs hears it. Turned to one of eleven marks she tells that day.
#[test]
fn a_wireless_reads_the_news_and_the_names() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(0.0, 0.0, -1.5));
    let (q, _, her) = stands(&mut st, "wireless", Class::Fembot, PLAYER, AT);
    hour(&mut st, 19.05);
    go(&mut st, 4.0);
    let v = says(&mut st, her);
    assert!(v.iter().any(|s| s.contains("news")), "{v:?}");
    hour(&mut st, 21.0 + 6.0 / 60.0);
    go(&mut st, 8.0);
    let v = says(&mut st, her);
    assert!(v.iter().any(|s| s.starts_with("It is five past nine.")), "{v:?}");
    let days: std::collections::BTreeSet<String> = (0..11).filter_map(|_| { st.asks_whoever_stands_there(Verb::Dial, &q); go(&mut st, 9.0); says(&mut st, her).into_iter().next() }).collect();
    assert!(days.len() >= 6, "{days:?}");
    // ---- turned down she goes on, and says nothing
    st.asks_whoever_stands_there(Verb::SwitchOff, &q);
    assert_eq!(st.soc.made_into(her).map(|w| w.set), Some(0));
}
