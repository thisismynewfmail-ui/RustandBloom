//! Whoever has been given another body: on the flats of their own hands, with two baskets, in the air, on a stand with wheels.

use super::given::Given;
use super::tests::{grown, somebody, stage};
use super::*;
use crate::droid::form::Figure;
use crate::droid::{code::Cast, Class, Gear, Go};
use crate::life::hands::{Aim, Box_, Verb};
use crate::life::item::{BANDAGE, WIRE};
use crate::life::live::{Live, React};
use crate::life::med::{Hurt, Part, Wound};
use crate::life::mind::{Errand, Goal};
use crate::life::sayso::Order;
use crate::life::stage::{Event, Stage};
use glam::Vec3;

const AT: Vec3 = Vec3::new(4.5, 64.0, 4.5);

/// Somebody of that class is given that body, for whoever it is, and stands there. Her number, and who she is.
fn walks(st: &mut Stage, kind: &'static str, c: Class, to: Id) -> (u32, Id) {
    let her = somebody(&mut st.soc, c, to);
    let no = st.soc.is_made_at_once(her, kind, to).unwrap_or_else(|e| panic!("{kind}: {e}"));
    assert_eq!(st.is_given(no, 0, to, AT, 0.0), Ok(Given::Beside));
    if !st.soc.p(her).wakeful() { st.soc.wake(her, to) }
    (no, her)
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
fn go(st: &mut Stage, secs: f32) {
    for _ in 0..(secs / 0.05).round() as usize { st.tick(0.05) }
}
fn says(st: &mut Stage, who: Id) -> Vec<String> {
    st.events.drain(..).filter_map(|e| if let Event::Say { who: w, text, .. } = e { (w == who).then_some(text) } else { None }).collect()
}
fn hour(st: &mut Stage, h: f64) {
    let t = st.soc.clock.t;
    st.soc.clock.t = (t / DAY).floor() * DAY + h * crate::time::HOUR;
}

fn cut(depth: f32) -> Wound {
    Wound { part: Part::ForeArmL, kind: Hurt::Cut, depth, bleed: 0.25 * depth, fester: 0.0, bound: false, sewn: false, clean: false, set: false, cinched: false, age: 0.0, u: 0.0, v: 0.5, seed: 3, worst: depth }
}

/// Trunk and legs are another body's and new; the arms of a hound and of an orderly are her own; and what the row promises, that body can.
#[test]
fn whoever_is_given_another_body_is_there_like_anybody() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(1.4, 0.0, 0.0));
    for (kind, name, gear) in [("hound", "mutt", Gear::Paws), ("burden", "burro", Gear::Paws), ("scout", "bead", Gear::Hover), ("orderly", "kidney", Gear::Wheels)] {
        for c in Class::ALL {
            let (no, her) = walks(&mut st, kind, c, PLAYER);
            let q = st.soc.p(her);
            let d = q.droid.as_deref().expect("made");
            assert!(q.alive() && q.follows == PLAYER && d.owner == PLAYER && d.into == Some(no) && st.soc.soul_of(no) == Some(her), "{kind} out of {c:?}");
            let t = d.torso.expect("a trunk");
            assert!(t.model().id == name && t.coat > 0 && d.gear() == gear && d.head.class == c, "{kind} out of {c:?}");
            let parts = &st.soc.page(no).expect("a page").parts;
            for i in 0..2 {
                let hers = d.limbs[i].is_some_and(|l| parts.iter().any(|p| p.seat == l.seat && p.seed == l.seed));
                assert_eq!(hers, matches!(kind, "hound" | "orderly") && parts.iter().any(|p| p.seat.hook() == Some(i)), "{kind} out of {c:?}: arm {i}");
            }
            assert_ne!(d.go(), Go::Not, "{kind} out of {c:?}");
            assert!(Figure::of(d, Cast::plain(), 1.0).free, "nobody puts a collar on her");
            // ---- the numbers it is bought for
            let (a, w) = (d.able(), ware(kind).expect("a row"));
            let sound = t.sound();
            match kind {
                "hound" => assert!((a.hit - w.main * (0.4 + 0.6 * sound)).abs() < 1e-3 && a.speed > w.num("pace") * 0.88 && a.guard > w.num("armour") * 0.85 && q.skill(crate::life::item::Skill::Fight) > 0.5, "{c:?}: {a:?}"),
                "burden" => assert!((a.lift - w.main * sound).abs() < 1e-3 && a.speed > w.num("pace") * 0.88 && q.bag.slots.len() == 24, "{c:?}: {a:?}"),
                _ => {}
            }
            // ---- and what of hers is on it is there to be drawn
            let on = st.soc.hers_on_it(her);
            assert_eq!(on.len(), match kind { "burden" | "scout" => 3, _ => 1 }, "{kind} out of {c:?}");
            st.soc.p_mut(her).follows = 0;
        }
    }
    assert!(st.soc.hers_on_it(PLAYER).is_empty());
}

/// She is a guard, and may lay hold of whoever was born. Of nobody who is not grown, and of nobody she is fond of: before those she sits down, whoever says so.
#[test]
fn a_hound_goes_for_whoever_was_born_and_never_for_a_child_or_for_whom_she_likes() {
    let mut st = stage();
    let v = grown(&st.soc, 2);
    let (_, her) = walks(&mut st, "hound", Class::Basic, PLAYER);
    st.soc.p_mut(her).droid.as_deref_mut().expect("made").govern = 1.0;
    let child = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && !q.adult(&st.soc.clock) }).expect("a child");
    assert!(st.soc.may_strike(her, v[0]), "she is a guard");
    assert!(!st.soc.may_strike(her, child), "never a child");
    likes(&mut st.soc, her, v[0], 0.6);
    assert!(!st.soc.may_strike(her, v[0]), "he used to hold the door for her");
    // (of anybody else who was made the governor has as firm a hold as ever)
    let other = somebody(&mut st.soc, Class::Basic, PLAYER);
    st.soc.p_mut(other).droid.as_deref_mut().expect("made").govern = 1.0;
    assert!(!st.soc.may_strike(other, v[1]));
}

/// Somebody holds up a weapon at whoever used to hold the door for her: she is between them.
#[test]
fn before_whoever_she_is_fond_of_she_stands_between() {
    let mut st = stage();
    here(&mut st, AT);
    let (foe, him) = { let v = grown(&st.soc, 2); (v[0], v[1]) };
    let (_, her) = walks(&mut st, "hound", Class::Fembot, foe);
    for (id, at) in [(foe, AT + Vec3::X * 2.0), (him, AT + Vec3::X * 7.0), (her, AT + Vec3::new(2.0, 0.0, 1.5))] { beside(&mut st, id, at) }
    likes(&mut st.soc, her, him, 0.7);
    st.tick(0.05);
    if let Some(a) = st.get_mut(foe) { a.react = React::Fight { foe: him, t: 5.0 } }
    let mut between = false;
    for _ in 0..40 {
        if let Some(a) = st.get_mut(foe) { a.react = React::Fight { foe: him, t: 5.0 }; a.pos = AT + Vec3::X * 2.0 }
        st.tick(0.05);
        between |= st.get(her).is_some_and(|a| matches!(a.react, React::Shield { who, from, .. } if who == him && from == foe));
    }
    assert!(between, "{:?}", st.get(her).map(|a| a.react));
}

/// Something of somebody's is held out to her, and she goes to where they are, and does not run away from whoever is behind her.
#[test]
fn a_hound_finds_whoever_a_thing_belongs_to() {
    let mut st = stage();
    here(&mut st, AT);
    let him = grown(&st.soc, 1)[0];
    let (_, her) = walks(&mut st, "hound", Class::Nandroid, PLAYER);
    st.soc.p_mut(him).town = st.soc.p(her).town;
    beside(&mut st, him, AT + Vec3::new(11.0, 0.0, -3.0));
    if let Some(a) = st.get_mut(him) { a.anchored = true }
    st.you.slot = 0;
    st.me().bag.slots = vec![Some(Stack { owner: him, ..Stack::new(WIRE, 1) })];
    assert_eq!(st.could_point(), Some((her, true)));
    let text = st.points().expect("she looks at it");
    assert!(text.contains("goes ahead"), "{text}");
    assert_eq!(st.soc.p(her).told.as_deref().map(|t| t.what), Some(Order::Seek(him)));
    let mut near = f32::MAX;
    for _ in 0..400 {
        // (whoever plays keeps up)
        if let Some(p) = st.get(her).map(|a| a.pos) { st.you.pos = p + Vec3::new(0.0, 0.0, 3.0); st.you.eye = st.you.pos + Vec3::Y * 1.6 }
        if let Some(a) = st.get_mut(him) { (a.pos, a.vel) = (AT + Vec3::new(11.0, 0.0, -3.0), Vec3::ZERO) }
        st.tick(0.05);
        if let Some(p) = st.get(her).map(|a| a.pos) { near = near.min((p - AT - Vec3::new(11.0, 0.0, -3.0)).length()) }
    }
    assert!(near < 3.6, "she came as near as {near:.1} m");
    assert!(st.soc.p(her).follows == PLAYER && st.soc.p(her).told.is_none(), "and goes with whoever sent her again");
    // ---- nobody is sent after a child
    let child = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && !q.made() && !q.adult(&st.soc.clock) }).expect("a child");
    st.me().bag.slots = vec![Some(Stack { owner: child, ..Stack::new(WIRE, 1) })];
    assert!(st.is_shown_something(her).contains("stays where she is") && st.soc.p(her).told.is_none());
}

/// By night she is across the door of whoever has her; and one night in nine across one that she knows better.
#[test]
fn one_night_in_nine_she_lies_across_her_old_door() {
    let mut st = stage();
    let v: Vec<Id> = grown(&st.soc, 400).into_iter().filter(|i| st.soc.p(*i).home.is_some()).collect();
    let (to, old) = (v[0], v.iter().copied().find(|i| st.soc.p(*i).town == st.soc.p(v[0]).town && st.soc.p(*i).home.map(|h| h.lot) != st.soc.p(v[0]).home.map(|h| h.lot)).expect("another house"));
    let (no, her) = walks(&mut st, "hound", Class::Basic, to);
    st.soc.page_mut(no).expect("a page").by = old;
    let door = |s: &Society, i: Id| s.entry(s.p(i).home.map(|h| (h.town, h.lot)).expect("a house"));
    let (mut there, mut here) = (0, 0);
    let t0 = (st.soc.clock.t / DAY).floor() * DAY;
    for night in 0..180 {
        st.soc.clock.t = t0 + night as f64 * DAY + 23.0 * crate::time::HOUR;
        let t = st.soc.lies_across_a_door(her).expect("it is night");
        let late = { st.soc.clock.t += 4.0 * crate::time::HOUR; st.soc.lies_across_a_door(her).expect("it is night") };
        assert_eq!(t.at, late.at, "one night is one night");
        if t.at == door(&st.soc, old) { there += 1 } else { assert_eq!(t.at, door(&st.soc, to)); here += 1 }
    }
    assert!((8..36).contains(&there), "{there} nights at the old door, {here} at the other");
    st.soc.clock.t = t0 + 10.0 * crate::time::HOUR;
    assert!(st.soc.lies_across_a_door(her).is_none(), "by day she has other things to do");
}

/// Whoever goes past the house in the middle of the night, and does not belong to it, is heard at fourteen metres; and that is the end of the night.
#[test]
fn whoever_sleeps_behind_a_hound_is_woken_by_a_strange_step() {
    let mut st = stage();
    let c = { let t = st.soc.land.history.living().find(|p| st.soc.souls(p.id as usize) > 40).expect("a town").id; Vec3::from(st.soc.middle(t)) };
    here(&mut st, c);
    let (_, her) = walks(&mut st, "hound", Class::Labor, PLAYER);
    st.soc.p_mut(her).at = c.into();
    let t = st.soc.land.town_at(c.x as i32, c.z as i32).expect("a town").place;
    let who = st.soc.towns[t as usize].folk.iter().copied().find(|i| { let q = st.soc.p(*i); *i > PLAYER && q.adult(&st.soc.clock) && !q.made() && !q.role.law() && !st.live.iter().flatten().any(|a| a.id == *i) }).expect("somebody");
    hour(&mut st, 2.0);
    let now = st.soc.clock.t;
    let past = |st: &mut Stage, far: f32| {
        let (a, b) = ((c + Vec3::new(far, 0.0, -1.0)).into(), (c + Vec3::new(far, 0.0, 1.0)).into());
        for e in st.soc.errands.iter_mut().flatten() { if e.arrive > now { e.arrive = now } }
        st.soc.errands[who as usize] = Some(Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: now - 5.0, arrive: now + 5.0, until: now + 10.0, from: a, to: b, why: String::new(), task: 0, haste: false });
        st.a_strange_step()
    };
    assert_eq!(past(&mut st, 9.0), Some((her, who)));
    assert_eq!(past(&mut st, 25.0), None, "that is too far off");
    likes(&mut st.soc, PLAYER, who, 0.6);
    assert_eq!(past(&mut st, 9.0), None, "that is no strange step");
    assert!(st.soc.is_minded_at_night(PLAYER));
}

/// The two hands on the lids open for whoever has her papers. Anybody else has to bend them, for three quarters of a minute, and meanwhile she calls.
#[test]
fn a_burden_opens_for_whoever_has_her_papers_and_for_nobody_else_before_forty_five_seconds() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(1.2, 0.0, 0.0));
    let whose = grown(&st.soc, 1)[0];
    let (no, her) = walks(&mut st, "burden", Class::Basic, whose);
    go(&mut st, 0.6);
    let aim = |st: &Stage| Aim::Person { id: her, at: st.get(her).expect("there").pos, dist: 1.0, h: 0.9, side: 0.0 };
    assert!(st.verbs(&aim(&st)).contains(&Verb::Baskets));
    assert!(st.may_look_in(her).is_err() && st.belongs(Box_::Person(her)) == her, "it would be theft");
    st.events.clear();
    let (mut t, mut calls) = (0.0, 0);
    while st.may_look_in(her).is_err() && t < 80.0 {
        if let Some(p) = st.get(her).map(|a| a.pos) { st.you.pos = p + Vec3::X }
        go(&mut st, 0.5);
        t += 0.5;
        calls += says(&mut st, her).len();
    }
    assert!((44.0..52.0).contains(&t) && calls > 3, "after {t} s, and she called {calls} times");
    // ---- and hers, when she cares to, lie in the order in which they will be wanted
    if let Some(d) = st.soc.p_mut(her).droid.as_deref_mut() { d.owner = PLAYER }
    likes(&mut st.soc, her, PLAYER, 1.0);
    st.soc.a_word_for(no);
    st.soc.p_mut(her).bag.slots = (0..24).map(|i| match i { 0..=5 => Some(Stack::new(WIRE, 1)), 9 => Some(Stack::new(BANDAGE, 2)), _ => None }).collect();
    st.me().body.wounds.push(cut(0.9));
    assert!(st.soc.will(no, PLAYER) > 0.5, "{}", st.soc.will(no, PLAYER));
    assert_eq!(st.may_look_in(her), Ok(()));
    assert_eq!(st.soc.p(her).bag.slots[0].as_ref().map(|s| s.id), Some(BANDAGE), "it lies on top");
    assert_eq!(st.soc.page(no).map(|w| w.set), Some(0));
    go(&mut st, 0.6);
    assert_eq!(st.soc.page(no).map(|w| w.set), Some(1), "one sees that the lids are up");
}

/// One points, and she goes there, looks round, is back before three quarters of a minute are over, and says whom she saw.
#[test]
fn a_scout_goes_where_one_points_and_says_whom_she_saw() {
    let mut st = stage();
    here(&mut st, AT);
    let who = grown(&st.soc, 3);
    let (_, her) = walks(&mut st, "scout", Class::Nandroid, PLAYER);
    let there = AT + Vec3::new(0.0, 0.0, -34.0);
    for (i, w) in who.iter().enumerate() { beside(&mut st, *w, there + Vec3::new(i as f32 * 2.0 - 2.0, 0.0, 0.0)); if let Some(a) = st.get_mut(*w) { a.anchored = true } }
    likes(&mut st.soc, PLAYER, who[0], 0.3);
    go(&mut st, 0.5);
    let cell = st.soc.p(her).droid.as_ref().map_or(0.0, |d| d.charge);
    (st.you.eye, st.you.look) = (AT + Vec3::Y * 1.6, (there + Vec3::Y * 1.0 - AT - Vec3::Y * 1.6).normalize());
    assert_eq!(st.could_point(), Some((her, false)));
    let text = st.points().expect("she knows what is meant");
    assert!(text.contains("goes to look"), "{text}");
    assert!((cell - st.soc.p(her).droid.as_ref().map_or(0.0, |d| d.charge) - 0.1).abs() < 0.01, "it costs her a tenth of her cell");
    st.events.clear();
    let (mut t, mut said, mut far) = (0.0, vec![], 0.0f32);
    while said.is_empty() && t < 60.0 {
        for (i, w) in who.iter().enumerate() { if let Some(a) = st.get_mut(*w) { (a.pos, a.vel) = (there + Vec3::new(i as f32 * 2.0 - 2.0, 0.0, 0.0), Vec3::ZERO) } }
        go(&mut st, 0.25);
        t += 0.25;
        if let Some(a) = st.get(her) { far = far.max((a.pos - AT).length()) }
        said = says(&mut st, her).into_iter().filter(|s| s.contains(&st.soc.p(who[0]).given)).collect();
    }
    assert!(far > 24.0, "she went {far:.0} m");
    assert!(t <= 45.0, "after {t} s");
    assert!(said[0].starts_with("Three.") || said[0].starts_with("Four."), "{said:?}");
    assert!(st.soc.p(her).follows == PLAYER && st.soc.p(her).told.is_none());
}

/// Whoever is worst comes first, and after the sixth she wants bandages.
#[test]
fn an_orderly_dresses_whoever_is_worst_and_six_a_day() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(0.0, 0.0, 30.0));
    let v = grown(&st.soc, 9);
    let (no, her) = walks(&mut st, "orderly", Class::Basic, v[0]);
    let bound = |st: &Stage, i: Id| st.soc.p(i).body.wounds.iter().all(|w| w.bound || w.sewn);
    // ---- two at once: the worse of them first
    for (i, d) in [(v[1], 0.4), (v[2], 0.9)] { st.soc.p_mut(i).body.wounds = vec![cut(d)]; beside(&mut st, i, AT + Vec3::new(1.5, 0.0, 0.0)) }
    let mut first = 0;
    for _ in 0..80 {
        for i in [v[1], v[2]] { if let Some(a) = st.get_mut(i) { (a.pos, a.vel) = (AT + Vec3::new(1.5, 0.0, if i == v[1] { 0.8 } else { -0.8 }), Vec3::ZERO) } }
        if let Some(a) = st.get_mut(her) { a.pos = AT }
        st.tick(0.05);
        if first == 0 { first = [v[2], v[1]].into_iter().find(|i| bound(&st, *i)).unwrap_or(0) }
    }
    assert_eq!(first, v[2]);
    // ---- six a day; and then a bandage has to come from somebody
    st.soc.page_mut(no).expect("a page").today = (0, 0);
    let n = (0..9).filter(|_| st.soc.may_dress(no, v[0])).count();
    let had = st.soc.p(v[0]).bag.count(BANDAGE) as usize;
    assert!((6..=9).contains(&n) && (n == 6 || had < 9), "{n}");
    st.soc.p_mut(v[0]).bag.slots.iter_mut().for_each(|s| *s = None);
    assert!(!st.soc.may_dress(no, v[0]));
    // ---- and wounds knit the quicker for having her in the house
    assert_eq!(st.soc.knits(v[0]), ware("orderly").expect("a row").num("knits"));
    assert_eq!(st.soc.knits(v[5]), 1.0);
}

/// Somebody who came up the road under the same lot, whatever has been made of them, is in one room with her: she lies down beside it, and says nothing.
#[test]
fn a_hound_lies_down_beside_whoever_came_up_the_road_with_her() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(3.0, 0.0, 0.0));
    let (no, her) = walks(&mut st, "hound", Class::Nandroid, PLAYER);
    let friend = somebody(&mut st.soc, Class::Labor, PLAYER);
    let spade = st.soc.is_made_at_once(friend, "helve", PLAYER).expect("a helve");
    let there = AT + Vec3::new(0.0, 0.0, 3.6);
    st.soc.page_mut(spade).expect("a page").last = (there.into(), 0);
    let far = |st: &Stage| st.get(her).map_or(99.0, |a| (a.pos - there).length());
    // ---- each by another lot: nobody stirs
    for (n, lot) in [(no, 7), (spade, 8)] { st.soc.page_mut(n).expect("a page").lot = lot }
    go(&mut st, 5.0);
    assert!(st.soc.page(no).and_then(|w| w.sees).is_none() && far(&st) > 2.0);
    // ---- the same
    for n in [no, spade] { st.soc.page_mut(n).expect("a page").lot = 7 }
    says(&mut st, her);
    let mut lay = false;
    for _ in 0..240 {
        st.tick(0.05);
        lay |= far(&st) < 1.6 && st.get(her).is_some_and(|a| a.stance == crate::anim::Stance::Floor);
    }
    assert!(lay, "she is {:.1} m from it", far(&st));
    assert!(st.soc.page(spade).and_then(|w| w.sees).is_some(), "and the hand on it opens");
    assert_eq!(says(&mut st, her), Vec::<String>::new(), "not a word");
}

/// From the page with everything there is one has them as one has anything, and they stand before one.
#[test]
fn whoever_has_plenty_of_everything_has_somebody_to_go_about_with() {
    let mut st = stage();
    here(&mut st, AT);
    for kind in ["hound", "burden", "scout", "orderly", "post"] {
        let w = ware(kind).expect("a row");
        assert!(given::can_be_had(w));
        assert_eq!(st.has_one_made(w, print_of(&crate::droid::Limb::new(Class::Nandroid, 3, crate::droid::Seat::ArmR, 5)), 4), Ok(Given::Beside), "{kind}");
        let w = st.soc.wrought.values().last().expect("a page");
        assert!(w.kind == kind && st.soc.p(w.who).follows == PLAYER && st.get(w.who).is_some_and(|a| (a.pos - AT).length() < 4.0), "{kind}");
    }
    // ---- and nobody goes in somebody's bag
    assert!(st.me().bag.iter().all(|s| s.no() == 0));
}
