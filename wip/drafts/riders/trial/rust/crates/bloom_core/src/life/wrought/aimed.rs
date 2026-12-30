//! Whoever has been made into a weapon, and what she makes of it.

use super::tests::{grown, somebody, stage};
use super::trigger::{Before, Why, Would};
use super::*;
use crate::droid::Class;
use crate::life::live::{Live, React};
use crate::life::stage::{Event, Stage};
use bloom_arms::{Class as Arm, Piece};
use glam::Vec3;

const FROM: Vec3 = Vec3::new(4.0, 65.6, 4.0);

/// The player is grown and stands on the floor there, and has somebody of that class in their hand, made into that.
fn in_hand(st: &mut Stage, kind: &'static str, c: Class) -> (Piece, Id) {
    let t = st.soc.clock.t;
    let m = st.me();
    (m.died, m.born) = (None, t - 30.0 * 48.0 * DAY);
    (st.you.here, st.you.pos, st.you.eye, st.you.look) = (true, FROM - Vec3::Y * 1.6, FROM, Vec3::NEG_Z);
    let (no, who) = super::tests::made(&mut st.soc, kind, c, PLAYER);
    if !st.soc.p(who).wakeful() { st.soc.wake(who, PLAYER) }
    let bag = &mut st.soc.p_mut(PLAYER).bag.slots;
    let i = bag.iter().position(|s| s.as_ref().is_some_and(|s| s.no() == no)).expect("there");
    bag.swap(0, i);
    st.you.slot = 0;
    let p = st.soc.p(PLAYER).bag.slots[0].as_ref().and_then(|s| s.piece).expect("a weapon");
    // (she has no opinion of them yet)
    let now = st.soc.clock.t;
    let tie = st.soc.p_mut(who).tie_mut(PLAYER, now);
    (tie.like, tie.trust, tie.fear, tie.known) = (0.0, 0.0, 0.0, 0.6);
    (p, who)
}
fn stands(st: &mut Stage, id: Id, at: Vec3) {
    st.live.push(Some(Box::new(Live::new(id, at, 0.0, 1.7, 3))));
    st.at.insert(id, st.live.len() - 1);
    st.soc.live.insert(id);
}
fn asked(st: &mut Stage, p: &Piece, raised: bool) -> Before {
    st.glance();
    st.before_the_barrel(p, PLAYER, FROM, Vec3::NEG_Z, raised).expect("she has something to say")
}
fn likes(st: &mut Stage, who: Id, to: Id, like: f32) {
    let now = st.soc.clock.t;
    let t = st.soc.p_mut(who).tie_mut(to, now);
    (t.like, t.known) = (like, 0.6);
}
fn heard(st: &mut Stage) -> Vec<String> {
    st.events.drain(..).filter_map(|e| if let Event::Call { text, .. } = e { Some(text) } else { None }).collect()
}
const AHEAD: Vec3 = Vec3::new(4.0, 64.0, -4.0);

/// Whose arm it was says which weapon that is, and that weapon is as good as any of its kind.
#[test]
fn whose_arm_it_was_says_what_it_fires() {
    let mut st = stage();
    for (c, a, harm, load) in [(Class::Basic, Arm::Pistol, 30.0, 9), (Class::Fembot, Arm::Revolver, 44.0, 6), (Class::Nandroid, Arm::Pistol, 30.0, 9), (Class::Labor, Arm::Shotgun, 13.0, 6), (Class::Misc, Arm::Pistol, 30.0, 9)] {
        let id = somebody(&mut st.soc, c, PLAYER);
        let no = st.soc.is_made_at_once(id, "sidearm", PLAYER).expect("made");
        let p = st.soc.goods_of(no, 0)[0].piece.expect("a weapon");
        let b = a.base();
        assert_eq!((p.class, b.damage, b.load, p.maker), (a, harm, load, bloom_arms::Maker::Works), "{c:?}");
        let f = p.facts();
        assert!((f.damage / harm - 1.0).abs() < 0.35 && f.value > 0.4 * b.value, "{c:?}: {} for {}", f.damage, f.value);
        assert_eq!(f.noise < 0.6 * b.noise, c == Class::Nandroid, "{c:?}: heard {} m off", f.noise);
        assert_eq!(p.has(bloom_arms::quirk::Trick::True), c == Class::Nandroid);
    }
    let id = somebody(&mut st.soc, Class::Basic, PLAYER);
    let no = st.soc.is_made_at_once(id, "longeye", PLAYER).expect("made");
    let p = st.soc.goods_of(no, 0)[0].piece.expect("a weapon");
    assert_eq!((p.class, p.class.base().damage, p.class.base().load, p.class.base().reach), (Arm::Long, 94.0, 4, 260.0));
    assert!(p.glass() >= 2.2 && p.glass() <= 5.0);
}

/// At nobody, at whoever was made and is nobody to her: yes. At whoever was born and has done nothing: no; at whom she likes: no, whatever they are.
#[test]
fn she_says_yes_or_no_beforehand() {
    let mut st = stage();
    let (p, her) = in_hand(&mut st, "sidearm", Class::Nandroid);
    assert_eq!(asked(&mut st, &p, false).would, Would::Yes);
    let iron = somebody(&mut st.soc, Class::Basic, 0);
    stands(&mut st, iron, AHEAD);
    let b = asked(&mut st, &p, false);
    assert_eq!((b.whom, b.would), (iron, Would::Yes));
    likes(&mut st, her, iron, 0.5);
    assert_eq!(asked(&mut st, &p, false).would, Would::No(Why::Fond));
    let i = st.at.remove(&iron).expect("there");
    st.live[i] = None;
    let folk = grown(&st.soc, 2);
    stands(&mut st, folk[0], AHEAD);
    let b = asked(&mut st, &p, false);
    assert_eq!((b.whom, b.would), (folk[0], Would::No(Why::Born)));
    // ---- until they have gone for whoever has her: for twenty seconds
    st.somebody_has_gone_for(folk[0], PLAYER);
    assert_eq!(asked(&mut st, &p, false).would, Would::Yes);
    st.time += 19.0;
    assert_eq!(asked(&mut st, &p, false).would, Would::Yes);
    st.time += 2.0;
    assert_eq!(asked(&mut st, &p, false).would, Would::No(Why::Born));
    // ---- what somebody has done to somebody else is no reason
    st.somebody_has_gone_for(folk[0], folk[1]);
    assert_eq!(asked(&mut st, &p, false).would, Would::No(Why::Born));
}

/// Whoever pays, whatever they have done, governor or none.
#[test]
fn near_a_child_it_never_goes_off() {
    let mut st = stage();
    let (p, _) = in_hand(&mut st, "sidearm", Class::Labor);
    let child = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && !q.adult(&st.soc.clock) && !q.made() }).expect("a child");
    let foe = grown(&st.soc, 1)[0];
    stands(&mut st, foe, AHEAD);
    st.somebody_has_gone_for(foe, PLAYER);
    if let Some(w) = st.soc.page_mut(p.wrought) { w.free = true }
    assert_eq!(asked(&mut st, &p, false).would, Would::Yes);
    stands(&mut st, child, AHEAD + Vec3::new(1.8, 0.0, 2.0));
    for _ in 0..3 {
        let b = asked(&mut st, &p, false);
        assert_eq!((b.would, b.herself), (Would::No(Why::Child), false));
        st.she_refuses(&b, PLAYER);
        st.time += 1.0;
    }
    // (further away than that it is a matter between the others)
    st.get_mut(child).expect("there").pos = AHEAD + Vec3::new(4.0, 0.0, 2.0);
    assert_ne!(asked(&mut st, &p, false).would, Would::No(Why::Child));
    st.get_mut(child).expect("there").pos = AHEAD + Vec3::new(1.2, 0.0, -3.0);
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::No(Why::Child), "behind them as well");
    st.events.clear();
    st.time += 30.0;
    st.she_refuses(&b, PLAYER);
    assert_eq!(heard(&mut st).len(), 1, "and it is said why");
}

/// Somebody she likes comes for whoever has her: once she says no, and the second time within four seconds it goes, and she says what she thinks of that.
#[test]
fn never_twice_running_against_somebody_who_attacks() {
    let mut st = stage();
    let (p, her) = in_hand(&mut st, "sidearm", Class::Fembot);
    let foe = grown(&st.soc, 1)[0];
    stands(&mut st, foe, AHEAD);
    likes(&mut st, her, foe, 0.6);
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::No(Why::Fond));
    st.she_refuses(&b, PLAYER);
    assert_eq!(asked(&mut st, &p, false).would, Would::No(Why::Fond), "they have done nothing yet");
    st.get_mut(foe).expect("there").react = React::Fight { foe: PLAYER, t: 0.0 };
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::Yes);
    st.time += 4.5;
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::No(Why::Fond), "after that it is a new day");
    st.she_refuses(&b, PLAYER);
    st.time += 2.0;
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::Yes);
    let was = st.soc.p(her).tie(PLAYER).map(|t| t.like).expect("a tie");
    st.it_has_gone_off(&b, PLAYER);
    assert!(st.soc.p(her).tie(PLAYER).is_some_and(|t| t.like < was));
}

/// Without a governor she goes for anybody who is grown; and now and then for whoever signed, and nobody has pulled. Never more often than one time in twenty, and never never.
#[test]
fn without_a_governor_she_has_a_mind_of_her_own() {
    let mut st = stage();
    let (p, _) = in_hand(&mut st, "sidearm", Class::Nandroid);
    let by = grown(&st.soc, 1)[0];
    stands(&mut st, by, AHEAD);
    if let Some(w) = st.soc.page_mut(p.wrought) { (w.free, w.by) = (true, by) }
    let mut n = 0;
    for i in 0..1200 {
        // (they come round the corner again, a minute later)
        (st.time, st.soc.clock.t) = (st.time + 60.0, st.soc.clock.t + 1.0 + i as f64 * 0.01);
        let b = asked(&mut st, &p, false);
        assert_eq!(b.would, Would::Yes);
        n += b.herself as i32;
        assert!(!asked(&mut st, &p, false).herself, "one time is one time");
    }
    assert!((12..=60).contains(&n), "{n} of 1200");
    if let Some(w) = st.soc.page_mut(p.wrought) { w.free = false }
    st.time += 60.0;
    let b = asked(&mut st, &p, false);
    assert!(!b.herself && b.would == Would::No(Why::Born));
}

/// Whoever lies dark has no hand that closes. That is so for a weapon that nobody is in any more, as well.
#[test]
fn a_finger_does_not_do_it_alone() {
    let mut st = stage();
    let (p, her) = in_hand(&mut st, "sidearm", Class::Basic);
    st.soc.switch_android(her, false, PLAYER);
    assert_eq!(asked(&mut st, &p, false).would, Would::No(Why::Dark));
    assert_eq!(asked(&mut st, &Piece { wrought: 9999, ..p }, false).would, Would::No(Why::Dark));
    assert_eq!(st.before_the_barrel(&Piece { wrought: 0, ..p }, PLAYER, FROM, Vec3::NEG_Z, false), None, "any other weapon is a weapon");
    // ---- and in the hand itself nothing comes of it, with a full load
    let mut w = crate::life::wield::Wield::default();
    w.take(p, 5, 9.0);
    for _ in 0..60 { w.step(0.05); }
    let mut r = crate::rng::Rng::new(3);
    w.wont = true;
    assert_eq!((w.pull(&mut r, 0.0), w.load), (crate::life::wield::Pull::Wont, 5));
    w.wont = false;
    assert!(matches!(w.pull(&mut r, 0.0), crate::life::wield::Pull::Bang | crate::life::wield::Pull::Jam));
}

/// The liking of whoever is in it is in the numbers: from 1.3 times as wide to .8.
#[test]
fn it_shakes_less_for_whom_she_likes() {
    let mut st = stage();
    let (p, her) = in_hand(&mut st, "sidearm", Class::Nandroid);
    st.soc.a_word_for(p.wrought);
    let mut last = f32::MAX;
    for like in [-0.8, 0.0, 0.9] {
        likes(&mut st, her, PLAYER, like);
        let w = st.soc.will(p.wrought, PLAYER);
        let b = asked(&mut st, &p, false);
        assert!((b.shaky - (1.3 - 0.5 * w)).abs() < 1e-4 && (b.sway - (1.0 - 0.5 * w)).abs() < 1e-4 && b.shaky < last);
        assert_eq!(st.soc.is_quick_with_it(&p, PLAYER), w > 0.6);
        last = b.shaky;
    }
}

/// The long one: who that is comes first, and for a second and a half after it nothing.
#[test]
fn the_long_one_says_who_it_is_before_it_goes_off() {
    let mut st = stage();
    let (p, _) = in_hand(&mut st, "longeye", Class::Basic);
    let foe = grown(&st.soc, 1)[0];
    stands(&mut st, foe, AHEAD);
    st.somebody_has_gone_for(foe, PLAYER);
    st.events.clear();
    assert_eq!(asked(&mut st, &p, true).would, Would::No(Why::Named));
    assert!(heard(&mut st).is_empty());
    let mut said = None;
    for i in 1..60 {
        st.time += 0.05;
        st.somebody_has_gone_for(foe, PLAYER);
        let b = asked(&mut st, &p, true);
        let v = heard(&mut st);
        if said.is_none() && !v.is_empty() {
            assert!((0.79..0.95).contains(&(i as f32 * 0.05)), "after {}", i as f32 * 0.05);
            let q = st.soc.p(foe);
            assert!(v[0].starts_with("Eight.") || v[0].starts_with("Seven.") || v[0].starts_with("Nine."), "{}", v[0]);
            assert!(v[0].contains(&q.given) || v[0].contains("Nobody I know"), "{}", v[0]);
            said = Some(st.time);
        } else if let Some(t) = said {
            assert_eq!(b.would == Would::Yes, st.time - t >= 1.5 - 1e-3, "{} after it", st.time - t);
        }
    }
    assert!(said.is_some());
    // ---- whoever pulls sooner than that is told all the same, and has to wait
    st.time += 100.0;
    let b = asked(&mut st, &p, false);
    assert_eq!(b.would, Would::No(Why::Named));
    st.events.clear();
    st.she_refuses(&b, PLAYER);
    assert_eq!(heard(&mut st).len(), 1);
}

/// Of whom she has met she keeps the day, and by whose hand; and a guard who asks her has a witness.
#[test]
fn she_remembers_whom_she_has_hit() {
    let mut st = stage();
    let (p, her) = in_hand(&mut st, "sidearm", Class::Nandroid);
    let foe = grown(&st.soc, 1)[0];
    stands(&mut st, foe, AHEAD);
    st.glance();
    let arm = Stack::armed(p).arm().expect("numbers");
    st.wound(foe, PLAYER, 0.6, 0.0, &arm, 0.5, Vec3::NEG_Z);
    assert!(st.soc.p(her).memory.iter().any(|m| matches!(m.act, Deed::Shot | Deed::Killed) && m.by == PLAYER && m.to == foe && m.sure == 1.0));
    let guard = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && q.role.law() && !q.made() }).expect("one of the watch");
    assert!(st.soc.word_of(guard, her) > 0.3);
}
