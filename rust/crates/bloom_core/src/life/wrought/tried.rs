//! What each of them does, as it stands on the sheet: tried by hand, and by the same door by which everybody has it.

use super::acts::UNWILLING;
use super::tests::{grown, made, somebody, stage};
use super::uses::Points;
use super::wares::{ware, WARES};
use super::*;
use crate::body::wardrobe::Garment;
use crate::droid::Class;
use crate::life::hands::Aim;
use crate::life::item::{self, BROLLY, HAND_LANTERN, STITCH};
use crate::life::live::{Live, React};
use crate::life::plaint::Cue;
use crate::life::stage::{Event, Stage};
use bloom_arms::Class as Arm;
use glam::Vec3;

/// The player is somebody who is grown, stands on the floor there, and has that in their hand.
fn in_hand(st: &mut Stage, kind: &'static str, c: Class) -> (u32, Id) {
    let (no, who) = made(&mut st.soc, kind, c, PLAYER);
    let bag = &mut st.soc.p_mut(PLAYER).bag.slots;
    let i = bag.iter().position(|s| s.as_ref().is_some_and(|s| s.no() == no)).expect("there");
    bag.swap(0, i);
    (st.you.slot, st.you.here) = (0, true);
    (st.you.pos, st.you.eye) = (Vec3::new(4.0, 64.0, 4.0), Vec3::new(4.0, 65.6, 4.0));
    if who != 0 && !st.soc.p(who).wakeful() { st.soc.wake(who, PLAYER) }
    (no, who)
}
fn beside(st: &mut Stage, id: Id, at: Vec3) {
    st.live.push(Some(Box::new(Live::new(id, at, 0.0, 1.7, 3))));
    st.at.insert(id, st.live.len() - 1);
}
fn likes(s: &mut Society, who: Id, to: Id, like: f32) {
    let now = s.clock.t;
    let t = s.p_mut(who).tie_mut(to, now);
    (t.like, t.trust, t.fear, t.known) = (like, 0.0, 0.0, 0.6);
}
fn said(st: &mut Stage) -> Vec<String> {
    st.events.drain(..).filter_map(|e| if let Event::Call { text, .. } = e { Some(text) } else { None }).collect()
}

#[test]
fn a_lantern_opens_half_shuts_and_shuts_and_shines_as_far_as_that() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "lantern", Class::Nandroid);
    st.soc.page_mut(no).expect("a page").grade = 3;
    assert_eq!(st.soc.shines(no), 9.0);
    let u = st.uses_a_ware(0, &Aim::None).expect("it has a use");
    assert!(!u.say.is_empty() && st.soc.shines(no) == 4.0);
    st.uses_a_ware(0, &Aim::None);
    assert_eq!(st.soc.shines(no), 0.0);
    st.uses_a_ware(0, &Aim::None);
    st.look_about_for_them(0.05);
    for _ in 0..40 { st.time += 0.05; st.look_about_for_them(0.05); }
    // ---- everybody sees by it, and is seen
    assert!(st.carried_lights.iter().any(|l| l.no == no && l.by == PLAYER && l.far == 9.0 && l.at_that(st.you.pos) == 1.0 && l.at_that(st.you.pos + Vec3::X * 20.0) == 0.0));
    let dark = ware("lantern").map(|w| (w.num("town"), w.num("outside"))).expect("a row");
    assert_eq!((st.not_alone_in_the_dark(true), st.not_alone_in_the_dark(false)), dark);
    // ---- whoever is in it is dark: then it is a glass with nothing in it
    st.soc.switch_android(who, false, PLAYER);
    assert_eq!(st.soc.shines(no), 0.0);
}

/// What is one's own and lies about there she has seen first, and says where it is, once; of what is not worth stooping for she says nothing, nor of anything while one runs, or while she is shut.
#[test]
fn what_one_looks_for_lies_in_her_light_first() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "lantern", Class::Nandroid);
    likes(&mut st.soc, who, PLAYER, 0.5);
    st.you.look = Vec3::NEG_Z;
    let lay = |st: &mut Stage, s: Stack, x: f32, z: f32| {
        let id = 900 + st.things.len() as u32;
        st.things.push(crate::life::hands::Thing { id, stack: s, pos: Vec3::new(4.0 + x, 64.0, 4.0 + z), vel: Vec3::ZERO, age: 9.0, rest: true, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 9.0 });
    };
    let cheap = item::all().find(|i| *i < item::PROP0 && item::def(*i).value < 2.0).expect("something that is hardly worth anything");
    lay(&mut st, Stack::new(cheap, 1), 0.0, -1.0);
    lay(&mut st, Stack { owner: PLAYER, ..Stack::new(cheap, 1) }, 2.2, 0.0);
    let look = |st: &mut Stage| { st.time += 20.0; st.unsaid.hush = 0.0; st.they_see_to_it(0.5); said(st) };
    st.you.vel = Vec3::X * 4.0;
    assert!(look(&mut st).is_empty(), "whoever runs is not looking for anything");
    st.you.vel = Vec3::ZERO;
    st.soc.page_mut(no).expect("a page").set = 0;
    assert!(look(&mut st).is_empty(), "she is shut");
    st.soc.page_mut(no).expect("a page").set = 2;
    let words = look(&mut st);
    assert!(words.len() == 1 && words[0].starts_with("There. To your right, three steps.") && words[0].contains("yours"), "{words:?}");
    assert!(look(&mut st).is_empty(), "each thing once, and nothing that is worth nothing");
}

/// Two that came up the road under one lot are in one room again: each of them knows where the other is, and only for so long. In a bag they are in no room, and those of another lot are nobody to them.
#[test]
fn two_of_one_lot_know_one_another() {
    let mut st = stage();
    let (one, _) = in_hand(&mut st, "lodestar", Class::Nandroid);
    let (two, _) = made(&mut st.soc, "helve", Class::Basic, PLAYER);
    let (three, _) = made(&mut st.soc, "helve", Class::Labor, PLAYER);
    for (no, lot) in [(one, 7), (two, 7), (three, 8)] { st.soc.page_mut(no).expect("a page").lot = lot }
    let sees = |st: &mut Stage| {
        for _ in 0..12 { st.time += 0.05; st.look_about_for_them(0.05); }
        st.they_know_one_another();
        [one, two, three].map(|n| st.soc.page(n).and_then(|w| w.sees).is_some())
    };
    assert_eq!(sees(&mut st), [false; 3], "the other is in the bag");
    for no in [two, three] {
        let i = st.soc.p(PLAYER).bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.no() == no)).expect("there");
        let s = st.soc.p_mut(PLAYER).bag.slots[i].take().expect("there");
        st.things.push(crate::life::hands::Thing { id: 900 + no, stack: s, pos: Vec3::new(4.0, 64.0, 1.0), vel: Vec3::ZERO, age: 9.0, rest: true, yaw: 0.0, turn: None, spin: Vec3::ZERO, still: 9.0 });
    }
    assert_eq!(sees(&mut st), [true, true, false]);
    // (and the needle looks there, and nowhere else: straight on is the fourth of her eight ways)
    assert_eq!(st.soc.how_she_looks(one, PLAYER, st.you.pos.into(), crate::life::live::yaw_of(Vec3::NEG_Z), 0.0), 4 + 16);
    st.you.pos.z += 9.0;
    assert_eq!(sees(&mut st), [false; 3]);
}

#[test]
fn a_lantern_shuts_for_whoever_she_likes_when_somebody_draws_and_opens_for_whom_she_cannot_bear() {
    for (like, before, after) in [(1.0, 2, 0), (-1.0, 0, 2)] {
        let mut st = stage();
        let (no, who) = in_hand(&mut st, "lantern", Class::Fembot);
        likes(&mut st.soc, who, PLAYER, like);
        st.soc.page_mut(no).expect("a page").set = before;
        let foe = grown(&st.soc, 1)[0];
        let at = st.you.pos + Vec3::new(0.0, 0.0, -6.0);
        beside(&mut st, foe, at);
        let a = st.get_mut(foe).expect("there");
        (a.drawn, a.react) = (true, React::Fight { foe: PLAYER, t: 0.0 });
        st.they_see_to_it(0.5);
        assert_eq!(st.soc.page(no).map(|w| w.set), Some(after), "{like}: {}", st.soc.will(no, PLAYER));
    }
}

/// Six degrees off for the third grade; for those she is fond of she lies, and the less the fonder she is of whoever asks. And no child is ever looked for.
#[test]
fn a_lodestar_points_to_one_person_and_lies_for_those_she_is_fond_of() {
    let mut st = stage();
    let v = grown(&st.soc, 2);
    let (no, who) = in_hand(&mut st, "lodestar", Class::Fembot);
    st.soc.page_mut(no).expect("a page").grade = 3;
    let to = v[0];
    st.soc.errands[to as usize] = None;
    st.soc.p_mut(to).at = [4.0, 64.0, -500.0];
    st.soc.page_mut(no).expect("a page").points = to;
    let of = |st: &mut Stage, like: f32, you: f32| -> Vec<Points> {
        likes(&mut st.soc, who, to, like);
        likes(&mut st.soc, who, PLAYER, you);
        (0..400).map(|_| { st.soc.clock.t += DAY; st.soc.points(no, PLAYER, [4.0, 64.0, 4.0]).expect("within two kilometres") }).collect()
    };
    let share = |v: &[Points]| v.iter().filter(|p| p.lies).count() as f32 / v.len() as f32;
    let plain = of(&mut st, 0.0, 0.0);
    assert!((share(&plain) - 0.1).abs() < 0.05, "{}", share(&plain));
    assert!(plain.iter().filter(|p| !p.lies).all(|p| p.yaw.abs() < 6.01f32.to_radians() && p.yaw.abs() > 0.05 && (p.far - 504.0).abs() < 1.0), "north, and six degrees off");
    assert!(plain.iter().filter(|p| p.lies).all(|p| p.yaw.abs() > 0.9));
    let fond = of(&mut st, 1.0, 0.0);
    assert!((share(&fond) - 0.6).abs() < 0.08, "{}", share(&fond));
    let both = of(&mut st, 1.0, 1.0);
    assert!((share(&both) - 0.2).abs() < 0.07, "{}", share(&both));
    // ---- further off than she goes
    st.soc.p_mut(to).at = [4.0, 64.0, -5000.0];
    assert!(st.soc.points(no, PLAYER, [4.0, 64.0, 4.0]).is_none());
    // ---- the next of those she knows, and never anybody who is not grown
    let child = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && !q.adult(&st.soc.clock) && !q.made() }).expect("a child");
    likes(&mut st.soc, who, child, 0.9);
    assert!(!st.soc.could_be_looked_for(no).contains(&child));
    let at = st.you.pos + Vec3::Z;
    assert_eq!(st.uses_a_ware(0, &Aim::Person { id: child, at, dist: 1.0, h: 0.5, side: 0.0 }).map(|u| u.say).as_deref(), Some("She shuts her eye."));
    assert_eq!(st.soc.page(no).map(|w| w.points), Some(to));
    st.uses_a_ware(0, &Aim::Person { id: v[1], at, dist: 1.0, h: 0.5, side: 0.0 });
    assert_eq!(st.soc.page(no).map(|w| w.points), Some(v[1]));
}

#[test]
fn a_valuer_is_out_by_a_fifth_and_by_a_twentieth_after_years_at_a_till_and_values_nobody() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "valuer", Class::Basic);
    st.soc.page_mut(no).expect("a page").grade = 3;
    likes(&mut st.soc, who, PLAYER, 0.5);
    let told = |st: &mut Stage, id: u16| -> f32 {
        st.soc.p_mut(PLAYER).bag.slots.resize(3, None);
        st.soc.p_mut(PLAYER).bag.slots[1] = Some(Stack::new(id, 1));
        let u = st.uses_a_ware(0, &Aim::None).expect("a use");
        u.say.split(['.', ' ']).filter_map(|w| w.parse::<f32>().ok()).next().unwrap_or(1.0)
    };
    let dear: Vec<u16> = item::all().filter(|i| *i < item::PROP0 && item::def(*i).value > 40.0 && item::def(*i).stack == 1 && item::class_of(*i).is_none()).take(12).collect();
    assert!(dear.len() > 4);
    let far = |st: &mut Stage| dear.iter().map(|i| { let v = Stack::new(*i, 1).value(); (told(st, *i) - v).abs() / v }).fold(0.0, f32::max);
    let before = far(&mut st);
    assert!(before > 0.05 && before <= 0.21, "{before}");
    st.soc.p_mut(who).role = Role::Keeper;
    let after = far(&mut st);
    assert!(after <= 0.06, "{after}");
    // ---- while one bargains it clicks: take it; leave it; and the same the other way round
    let (one, worth) = (Stack::new(dear[0], 1), Stack::new(dear[0], 1).value());
    assert_eq!([st.clicks(&one, worth, false), st.clicks(&one, worth * 2.0, false), st.clicks(&one, worth * 0.8, true), st.clicks(&one, worth * 0.4, true)], [1, 2, 1, 2]);
    let v = grown(&st.soc, 1)[0];
    let u = st.uses_a_ware(0, &Aim::Person { id: v, at: st.you.pos, dist: 1.0, h: 0.5, side: 0.0 }).expect("a use");
    assert!(u.say.contains("lid shuts"));
}

/// With a cell in one's hand one looks after whoever has gone dark, and with oil after whatever is heard for want of it; and where nothing wants any it is a cell like any other. Townspeople do so by themselves.
#[test]
fn whoever_has_a_cell_or_oil_in_their_hand_looks_after_what_wants_it() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "lantern", Class::Nandroid);
    let (stick, _) = made(&mut st.soc, "stick", Class::Basic, PLAYER);
    // (these two, and nothing else, but for what is in the sixth place)
    let slots = &mut st.soc.p_mut(PLAYER).bag.slots;
    let mut own: Vec<Option<Stack>> = std::mem::take(slots).into_iter().filter(|s| s.as_ref().is_some_and(|s| s.no() != 0)).collect();
    own.resize(8, None);
    *slots = own;
    let put = |st: &mut Stage, id: u16| { st.soc.p_mut(PLAYER).bag.slots[5] = Some(Stack::new(id, 3)); };
    put(&mut st, item::CELL);
    assert!(st.uses_a_ware(5, &Aim::None).is_none(), "nobody wants one");
    st.soc.switch_android(who, false, PLAYER);
    if let Some(d) = st.soc.p_mut(who).droid.as_deref_mut() { d.charge = 0.0 }
    assert!(st.soc.how_it_is(no, PLAYER).contains("cell"));
    let u = st.uses_a_ware(5, &Aim::None).expect("whoever is dark");
    let bag = &st.soc.p(PLAYER).bag;
    assert!(u.say.contains("lantern") && st.soc.p(who).wakeful() && (bag.count(item::CELL), bag.count(item::SPENT_CELL)) == (2, 1), "{}", u.say);
    // ---- after ten days without oil it is heard, eight metres off, whenever it moves
    put(&mut st, item::OIL);
    assert!(st.uses_a_ware(5, &Aim::None).is_none(), "nothing squeaks");
    if let Some(w) = st.soc.page_mut(stick) { w.oil -= 11.0 * DAY }
    let heard = |st: &mut Stage| { st.events.clear(); st.noises.clear(); let at = st.you.pos; st.one_of_her_notes(stick, at, 0.2); (st.events.iter().any(|e| matches!(e, Event::Sound { name: "hinge", .. })), st.noises.iter().any(|n| n.loud == 8.0)) };
    assert_eq!(heard(&mut st), (true, true));
    assert!(st.uses_a_ware(5, &Aim::None).is_some_and(|u| u.say.contains("stick")));
    assert_eq!(heard(&mut st), (false, false));
    // ---- and somebody who has one at home does all of it in the course of a day
    let v = grown(&st.soc, 1)[0];
    let (hers, her) = made(&mut st.soc, "lantern", Class::Basic, v);
    if let Some(w) = st.soc.page_mut(hers) { (w.last.1, w.oil) = (v, w.oil - 20.0 * DAY) }
    if let Some(d) = st.soc.p_mut(her).droid.as_deref_mut() { d.charge = 0.1 }
    st.soc.is_looked_after(hers);
    assert!(!st.soc.squeaks(hers) && st.soc.p(her).droid.as_deref().is_some_and(|d| d.charge > 0.9 && d.on));
}

/// On the first of the month she says what she would fetch herself, once, and it is never more than it was the month before, not even after somebody has mended her.
#[test]
fn a_valuer_says_on_the_first_of_the_month_what_she_would_fetch() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "valuer", Class::Nandroid);
    likes(&mut st.soc, who, PLAYER, 0.5);
    let mut last = f32::MAX;
    for grade in [4u8, 4, 2, 5] {
        while st.soc.clock.month_day() != 1 || st.soc.page(no).and_then(|w| w.tells).is_some_and(|t| t.0 == (st.soc.clock.year() * 12) as i32 + st.soc.clock.month_index() as i32) {
            st.soc.clock.t += DAY;
            assert!(st.soc.clock.month_day() == 1 || st.says_what_she_would_fetch(no, PLAYER).is_none(), "on no other day");
            st.soc.a_word_for(no);
        }
        st.soc.page_mut(no).expect("a page").grade = grade;
        st.soc.shows_its_grade(no, PLAYER);
        let says = st.says_what_she_would_fetch(no, PLAYER).expect("it is the first");
        let now = st.soc.page(no).and_then(|w| w.tells).expect("she has said it").1;
        assert!(now <= last && says.starts_with("It is the first."), "{says}: {now} after {last}");
        assert!(st.says_what_she_would_fetch(no, PLAYER).is_none(), "and that once");
        last = now;
    }
}

/// Whoever has gone where one goes for six seconds is told of; whoever only stands there is not; and whom she is fond of she does not give away.
#[test]
fn a_pair_of_eyes_at_the_back_of_ones_head_says_who_follows() {
    for (fond, told) in [(0.0, true), (0.9, false)] {
        let mut st = stage();
        let v = grown(&st.soc, 2);
        let (no, who) = made(&mut st.soc, "hindsight", Class::Fembot, PLAYER);
        if !st.soc.p(who).wakeful() { st.soc.wake(who, PLAYER) }
        let i = st.soc.p(PLAYER).bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.no() == no)).expect("there");
        let g = st.soc.p_mut(PLAYER).bag.slots[i].take().and_then(|s| s.wear).expect("it is worn");
        st.soc.p_mut(PLAYER).wear.put(g);
        likes(&mut st.soc, who, PLAYER, 0.8);
        likes(&mut st.soc, who, v[0], fond);
        (st.you.here, st.you.look, st.you.vel) = (true, Vec3::NEG_Z, Vec3::NEG_Z * 3.0);
        (st.you.pos, st.you.eye) = (Vec3::new(4.0, 64.0, 4.0), Vec3::new(4.0, 65.6, 4.0));
        beside(&mut st, v[0], Vec3::new(4.0, 64.0, 16.0));
        beside(&mut st, v[1], Vec3::new(9.0, 64.0, 18.0));
        st.get_mut(v[0]).expect("there").vel = Vec3::NEG_Z * 3.0;
        for _ in 0..10 { st.time += 0.5; st.they_see_to_it(0.5); }
        assert!(said(&mut st).is_empty(), "only going the same way");
        for _ in 0..6 { st.time += 0.5; st.they_see_to_it(0.5); }
        let words = said(&mut st);
        assert_eq!(words.len(), 1, "{words:?}");
        assert_eq!(st.behind_you().iter().any(|b| b.0 == v[0]), told, "{words:?}");
        assert_eq!(words[0] == "Nobody. A dog.", !told);
        assert!(st.behind_you().iter().all(|b| b.0 != v[1]));
    }
}

#[test]
fn a_hand_with_a_needle_mends_what_one_has_on_and_is_never_used_up() {
    let mut st = stage();
    let (no, _) = in_hand(&mut st, "stitch", Class::Nandroid);
    let coat = crate::body::wardrobe::DEFS.iter().find(|d| d.slot == crate::body::wardrobe::Slot::Jacket && d.id != "backplate").expect("a coat");
    st.soc.p_mut(PLAYER).wear.items.clear();
    st.soc.p_mut(PLAYER).wear.items.push(Garment { quality: 4, ..Garment::make(crate::body::wardrobe::def(coat.id).expect("there"), 4, &mut Rng::new(3)) });
    for q in [3, 2, 1] {
        let u = st.uses_a_ware(0, &Aim::None).expect("a use");
        assert!(u.worn && st.soc.p(PLAYER).wear.items[0].quality == q, "{u:?}");
    }
    assert!(st.soc.p(PLAYER).bag.slots[0].as_ref().is_some_and(|s| s.id == STITCH) && st.soc.page(no).is_some_and(|w| w.uses == 3));
    // ---- and what is open on oneself
    let mut r = Rng::new(4);
    st.soc.p_mut(PLAYER).hurt(crate::life::med::Part::ForeArmL, item::How::Edge, 30.0, 0.0, &mut r);
    assert!(st.soc.p(PLAYER).body.bleeding() > 0.0);
    let was = st.soc.p(PLAYER).body.bleeding();
    assert!(st.uses_a_ware(0, &Aim::None).is_some_and(|u| u.worn) && st.soc.p(PLAYER).body.bleeding() < was);
}

#[test]
fn a_brolly_opens_by_itself_and_under_it_it_does_not_rain() {
    let mut st = stage();
    let (no, _) = in_hand(&mut st, "brolly", Class::Labor);
    st.soc.page_mut(no).expect("a page").set = 0;
    assert_eq!(st.brolly_in_hand(), Some((no, false)));
    (st.soc.rain, st.soc.cold) = (1.0, 0.7);
    let wet = st.air();
    assert!(st.brolly(no, Some(true)) && st.under_a_brolly());
    assert!(st.air() > wet, "{} and {wet}", st.air());
    st.uses_a_ware(0, &Aim::None);
    assert!(!st.under_a_brolly());
    assert_eq!(st.soc.p(PLAYER).bag.slots[0].as_ref().map(|s| s.id), Some(BROLLY));
    let fall = st.soc.helped(PLAYER, wares::Does::Fall).expect("it does that");
    assert!((fall.much - 4.5 / wares::ease(fall.grade)).abs() < 1e-3 && fall.much < 10.2);
}

/// Sixteen a stroke, one in .95 s, and 4.4 m of it; out of somebody who was built to lift 22, one in 1.2 s.
#[test]
fn a_backbone_strikes_as_hard_and_as_far_as_it_is_sold_for() {
    let k = ware("backbone").expect("a row");
    for (heavy, blow, pace) in [(false, k.main, k.num("pace")), (true, k.num("labour"), k.num("labour pace"))] {
        let p = Piece::great(Arm::Whip, heavy, 2, 77, 5);
        let w = p.weapon();
        assert!((w.damage / blow - 1.0).abs() < 0.05 && (w.pace / pace - 1.0).abs() < 0.03 && (w.reach / k.num("reach") - 1.0).abs() < 0.01, "{} {} {}", w.damage, w.pace, w.reach);
        assert!(w.name == "Backbone" && w.piece.wrought == 5 && p.lash(210.0).is_some_and(|m| m.parts.len() >= bloom_arms::piece::LASH));
    }
    // ---- and nobody forges one by chance
    assert!(!bloom_arms::Maker::ALL.contains(&bloom_arms::Maker::Works) && bloom_arms::Maker::ALL.len() == 16);
}

/// Its crack sends off what goes on four feet and makes whoever stands there step back; and one time in three it has what the other held, and lays it at one's feet.
#[test]
fn a_backbone_cracks_and_has_what_the_other_held() {
    let mut st = stage();
    let k = ware("backbone").expect("a row");
    let v = grown(&st.soc, 2);
    (st.you.here, st.you.pos, st.you.eye) = (true, Vec3::new(4.0, 64.0, 4.0), Vec3::new(4.0, 65.6, 4.0));
    let (near, far) = (Vec3::new(4.0, 64.0, 7.0), Vec3::new(4.0, 64.0, 24.0));
    beside(&mut st, v[0], near);
    beside(&mut st, v[1], far);
    let (whip, plain) = (Piece::great(Arm::Whip, false, 2, 77, 5), Piece::plain(Arm::Whip));
    st.noises.clear();
    st.it_cracks(PLAYER, st.you.pos, &plain);
    assert!(st.noises.is_empty() && st.get(v[0]).is_some_and(|a| a.react.is_none()), "any other whip only cracks");
    st.it_cracks(PLAYER, st.you.pos, &whip);
    assert!(st.noises.len() == 1 && st.noises[0].loud == k.num("startles") && k.num("startles") >= 15.0);
    assert!(matches!(st.get(v[0]).map(|a| a.react), Some(React::Startle { .. })) && st.get(v[1]).is_some_and(|a| a.react.is_none()));
    // ---- four hundred strokes at somebody with a knife in their hand
    let knife = Piece::plain(Arm::Knife);
    let mut had = 0;
    for i in 0..400 {
        st.time = i as f32 * 0.95;
        st.soc.p_mut(v[0]).bag.slots.clear();
        st.soc.p_mut(v[0]).bag.slots.push(Some(Stack::armed(knife)));
        st.get_mut(v[0]).expect("there").wield.take(knife, 0, 1.0);
        st.things.clear();
        st.it_has_what_they_held(PLAYER, v[0], &whip);
        if let Some(t) = st.things.first() {
            assert!(t.stack.arms() == Some(knife) && t.stack.owner == v[0] && t.vel.z < -1.0, "it comes to whoever struck, and stays whose it is");
            had += 1;
        }
        assert_eq!(st.things.is_empty(), st.get(v[0]).is_some_and(|a| a.wield.piece.is_some()));
    }
    assert!((had as f32 / 400.0 - k.num("disarms")).abs() < 0.06, "{had}");
}

/// Of plates every piece keeps off what stands on the sheet; those of china keep off one blow, and then there is one piece less.
#[test]
fn plates_keep_off_what_they_are_sold_for() {
    let mut st = stage();
    let k = ware("shellback").expect("a row");
    for (c, v) in [(Class::Basic, [k.main, k.num("shins"), k.num("forearms")]), (Class::Labor, [k.num("labour back"), k.num("labour shins"), k.num("labour forearms")]), (Class::Nandroid, [k.num("china"); 3])] {
        let (no, _) = made(&mut st.soc, "shellback", c, PLAYER);
        st.soc.page_mut(no).expect("a page").grade = 3;
        st.soc.shows_its_grade(no, PLAYER);
        let pieces: Vec<Garment> = st.soc.p(PLAYER).bag.iter().filter(|s| s.no() == no).filter_map(|s| s.wear.clone()).collect();
        assert_eq!(pieces.len(), 3);
        for (g, much) in pieces.iter().zip(v) {
            assert!((helps::bears(g).expect("a plate") - much).abs() < 1e-3, "{c:?} {}: {:?} and not {much}", g.def().id, helps::bears(g));
            assert_eq!(helps::is_china(g), c == Class::Nandroid);
        }
        st.soc.p_mut(PLAYER).bag.slots.clear();
    }
}

/// Whoever saw that hand open their door has another lock three days later; until then it opens it still.
#[test]
fn they_have_the_lock_changed() {
    let mut st = stage();
    let v = grown(&st.soc, 1);
    let id = somebody(&mut st.soc, Class::Nandroid, v[0]);
    let no = st.soc.is_made_at_once(id, "latchkey", PLAYER).expect("made");
    let l = *st.soc.page(no).expect("a page").opens.first().expect("a door");
    let s = st.soc.goods_of(no, 0).remove(0);
    st.soc.p_mut(PLAYER).bag.slots.push(Some(s));
    let late = st.soc.clock.t + 3.0 * DAY;
    st.soc.page_mut(no).expect("a page").barred.push((l, late));
    st.soc.locks_are_changed();
    let step = st.soc.entry(l);
    assert!(st.soc.opens_that(PLAYER, l).is_some() && st.soc.before_its_door(no, step) && !st.soc.before_its_door(no, [step[0] + 60.0, step[1], step[2]]));
    st.soc.clock.t = late + 1.0;
    st.soc.locks_are_changed();
    assert!(st.soc.opens_that(PLAYER, l).is_none() && st.soc.page(no).is_some_and(|w| w.barred.is_empty()));
}

/// On the page with everything there is one has one of them out of any model; there is a page about it, and somebody in it who was nowhere before; and nobody who is not grown has any.
#[test]
fn whoever_has_plenty_of_everything_has_these_too() {
    let mut st = stage();
    st.creative = true;
    let mut had = 0;
    for w in WARES.iter().filter(|w| matches!(w.goes, Goes::Thing(_) | Goes::Worn(_) | Goes::Arm(_))) {
        let row = crate::life::plenty::sorts().iter().flat_map(|s| &s.rows).find(|r| r.good().is_some_and(|k| k.id == w.id)).unwrap_or_else(|| panic!("{} is on no page", w.id));
        let s = row.sample(0);
        st.soc.p_mut(PLAYER).bag.slots.clear();
        let n = st.soc.wrought.len();
        let at = st.help_yourself(&s, 1, None).unwrap_or_else(|e| panic!("{}: {e}", w.id)).expect("in the bag");
        let got = st.soc.p(PLAYER).bag.slots[at].clone().expect("there");
        let page = st.soc.page(got.no()).unwrap_or_else(|| panic!("there is no page about the {}", w.id));
        assert!(st.soc.wrought.len() == n + 1 && page.kind == w.id && (page.who != 0) == w.awake() && page.grade == 5, "{}: {page:?}", w.id);
        assert!(got.id == s.id && what_it_is(&got).is_some_and(|k| k.0.id == w.id && k.3 == 5), "{}: {got:?}", w.id);
        had += 1;
    }
    assert_eq!(had, 13);
    let t = st.soc.clock.t;
    st.soc.p_mut(PLAYER).born = t - 12.0 * 48.0 * 1440.0;
    let row = crate::life::plenty::sorts().iter().flat_map(|s| &s.rows).find(|r| r.good().is_some_and(|k| k.id == "lantern")).expect("a row");
    assert!(st.help_yourself(&row.sample(0), 1, None).is_err());
}

/// Whoever has been taken from somebody calls out for eight seconds; and when she sees them she calls them by their name, once a minute. If she would rather stay she says nothing.
#[test]
fn whoever_is_stolen_calls_for_whose_she_is() {
    for (rather, called) in [(0.0, true), (0.9, false)] {
        let mut st = stage();
        let own = grown(&st.soc, 1)[0];
        let (no, who) = in_hand(&mut st, "lantern", Class::Fembot);
        likes(&mut st.soc, who, own, 0.1);
        likes(&mut st.soc, who, PLAYER, rather);
        st.soc.page_mut(no).expect("a page").last = ([4.0, 64.0, 4.0], own);
        st.soc.p_mut(PLAYER).bag.slots[0].as_mut().expect("there").owner = own;
        let mut words: Vec<String> = vec![];
        let on = |st: &mut Stage, words: &mut Vec<String>, secs: usize| { let mut loud = 0; for _ in 0..secs * 20 { st.time += 0.05; st.look_about_for_them(0.05); loud += st.noises.drain(..).filter(|n| n.by == who).count(); words.extend(said(st)); } loud };
        let loud = on(&mut st, &mut words, 12);
        assert!((14..=18).contains(&loud), "{loud}");
        assert_eq!(st.soc.p(who).droid.as_ref().map(|d| d.owner), Some(own), "the papers stay where they are");
        assert!(words::TAKEN.contains(&words[0].as_str()), "{words:?}");
        words.clear();
        beside(&mut st, own, Vec3::new(4.0, 64.0, -2.0));
        on(&mut st, &mut words, 40);
        let name = st.soc.p(own).given.clone();
        assert_eq!(words.iter().filter(|w| w.contains(&format!("{name}!"))).count(), called as usize, "{words:?}");
    }
}

/// She has something to say when she is put on, when she is put away, when she is used, and when somebody comes by with whom she had lived.
#[test]
fn she_notices_what_is_done_with_her() {
    let mut st = stage();
    let old = grown(&st.soc, 1)[0];
    let (no, who) = made(&mut st.soc, "hindsight", Class::Nandroid, PLAYER);
    if !st.soc.p(who).wakeful() { st.soc.wake(who, PLAYER) }
    likes(&mut st.soc, who, PLAYER, 0.5);
    likes(&mut st.soc, who, old, 0.5);
    (st.you.here, st.you.slot, st.you.pos, st.you.eye) = (true, 0, Vec3::new(4.0, 64.0, 4.0), Vec3::new(4.0, 65.6, 4.0));
    let of = |c: Cue, v: &[String]| v.iter().any(|w| words::lines(c, Class::Nandroid).contains(&w.as_str()));
    let on = |st: &mut Stage| { let mut v = vec![]; for _ in 0..600 { st.time += 0.05; st.look_about_for_them(0.05); v.extend(said(st)); } v };
    let first = on(&mut st);
    assert!(of(Cue::Handed, &first) || of(Cue::Lent, &first), "{first:?}");
    let i = st.soc.p(PLAYER).bag.slots.iter().position(|s| s.as_ref().is_some_and(|s| s.no() == no)).expect("there");
    let g = st.soc.p_mut(PLAYER).bag.slots[i].take().and_then(|s| s.wear).expect("it is worn");
    st.soc.p_mut(PLAYER).wear.put(g);
    let worn = on(&mut st);
    assert!(of(Cue::Worn, &worn), "{worn:?}");
    beside(&mut st, old, Vec3::new(4.0, 64.0, -1.0));
    let met = on(&mut st);
    assert!(of(Cue::Kin, &met), "{met:?}");
    // ---- and a hand that lies on it for a while is as good as a word
    let (no, who) = in_hand(&mut st, "lantern", Class::Nandroid);
    let late = st.soc.clock.t - 9.0 * DAY;
    st.soc.page_mut(no).expect("a page").spoken = late;
    let cold = st.soc.will(no, PLAYER);
    on(&mut st);
    assert!(st.soc.will(no, PLAYER) > cold + 0.3 && st.soc.page(no).is_some_and(|w| w.spoken > late) && who != 0);
}

/// Whoever knew her stops and looks, and says so; whoever signed for it speaks of the weather; and whoever has never seen her goes on. Each of them once.
#[test]
fn whoever_knew_her_says_so_and_whoever_signed_speaks_of_the_weather() {
    for (kind, c) in [("lantern", Class::Nandroid), ("helve", Class::Labor), ("lodestar", Class::Fembot)] {
        let mut st = stage();
        let v = grown(&st.soc, 3);
        let (no, _) = in_hand(&mut st, kind, c);
        let her = st.soc.page(no).map_or(0, |w| if w.who != 0 { w.who } else { w.of });
        assert!(her != 0, "{kind} is of somebody");
        st.soc.page_mut(no).expect("a page").by = v[1];
        likes(&mut st.soc, v[0], her, 0.4);
        for (i, id) in v.iter().enumerate() {
            beside(&mut st, *id, Vec3::new(3.0 + i as f32, 64.0, 7.0));
            let (at, a) = (st.you.pos, st.get_mut(*id).expect("there"));
            a.seen.push(crate::life::live::Seen { id: PLAYER, at, sure: 1.0, clear: 1.0, t: 0.0 });
        }
        for _ in 0..12 { st.time += 0.05; st.look_about_for_them(0.05); }
        st.events.clear();
        st.unsaid.spoken.clear();
        // (whoever never knew her has something to say now and then as well: not in here)
        st.unsaid.hush = 99.0;
        for a in st.live.iter_mut().flatten() { a.react = React::None; a.say = None; }
        let mut says = vec![];
        for _ in 0..6 {
            st.time += 5.0;
            st.they_are_known();
            says.extend(st.events.drain(..).filter_map(|e| if let Event::Say { who, text, .. } = e { Some((who, text)) } else { None }));
            for a in st.live.iter_mut().flatten() { a.react = React::None; a.say = None; }
        }
        assert_eq!(says.len(), 2, "{kind}: {says:?}");
        for (who, text) in says {
            assert!(who == v[0] && !words::WEATHER.contains(&text.as_str()) || who == v[1] && words::WEATHER.contains(&text.as_str()), "{kind}: {text}");
        }
    }
}

/// Whoever is out of doors in the dark has it in their hand, whoever is in the rain is under it, and whoever is lame leans on it; and it goes back into the bag when their hands are wanted. Nobody has told
/// them to, and it is the same thing that does the same for the player.
#[test]
fn townspeople_take_out_what_they_have_when_it_is_wanted() {
    let mut st = stage();
    let v = grown(&st.soc, 1)[0];
    let of: Vec<u32> = ["lantern", "brolly", "stick"].into_iter().map(|k| made(&mut st.soc, k, Class::Basic, v).0).collect();
    let mut a = Live::new(v, Vec3::new(4.0, 64.0, 4.0), 0.0, 1.7, 3);
    let day = (st.soc.clock.t / DAY).floor() * DAY;
    let mut has = |st: &mut Stage, hour: f64, rain: f32| -> u16 {
        (st.soc.clock.t, st.soc.rain) = (day + hour * HOUR, rain);
        st.takes_out_what_it_is_for(&mut a);
        a.hold[1]
    };
    assert_eq!((has(&mut st, 12.0, 0.0), has(&mut st, 23.0, 0.0), has(&mut st, 12.0, 0.0)), (0, HAND_LANTERN, 0));
    assert_eq!((has(&mut st, 12.0, 1.0), has(&mut st, 23.0, 1.0)), (BROLLY, BROLLY));
    assert!(st.soc.page(of[0]).is_some_and(|w| w.set == 2) && st.soc.page(of[1]).is_some_and(|w| w.set == 2));
    let mut r = Rng::new(9);
    st.soc.p_mut(v).hurt(crate::life::med::Part::ShinR, item::How::Crush, 60.0, 0.0, &mut r);
    assert!(st.soc.p(v).own_gait() < 0.8 && has(&mut st, 12.0, 0.0) == item::WALKING_STICK);
    // ---- with something else to do there is nothing in their hand
    a.act = crate::anim::clip::Act::PickUp;
    st.takes_out_what_it_is_for(&mut a);
    assert_eq!(a.hold[1], 0);
}

/// Nothing, as long as there is nothing to say; and how many days are left, what it wants, and whether anybody is at home.
#[test]
fn its_card_says_how_it_is_with_it() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "lantern", Class::Basic);
    likes(&mut st.soc, who, PLAYER, 0.2);
    assert_eq!(st.soc.how_it_is(no, PLAYER), "");
    st.soc.page_mut(no).expect("a page").beads = 0b111;
    assert_eq!(st.soc.how_it_is(no, PLAYER), "3 of its eleven beads are alight.");
    st.soc.clock.t += 60.0 * DAY;
    assert!(st.soc.how_it_is(no, PLAYER).ends_with("It wants oil."));
    st.soc.switch_android(who, false, PLAYER);
    assert!(st.soc.how_it_is(no, PLAYER).starts_with("It is dark"));
}

/// She does not go off by herself, she does not like everybody, and below a certain point she does what the iron does.
#[test]
fn whoever_is_not_willing_does_what_the_iron_does() {
    let mut st = stage();
    let (no, who) = in_hand(&mut st, "valuer", Class::Nandroid);
    likes(&mut st.soc, who, PLAYER, -1.0);
    assert!(st.soc.will(no, PLAYER) < UNWILLING);
    assert_eq!(st.uses_a_ware(0, &Aim::None).map(|u| u.say).as_deref(), Some("The lid stays shut."));
    let (no, who) = in_hand(&mut st, "lantern", Class::Nandroid);
    likes(&mut st.soc, who, PLAYER, -1.0);
    st.uses_a_ware(0, &Aim::None);
    assert_eq!(st.soc.page(no).map(|w| w.set), Some(1), "a lamp is a lamp");
    assert!(st.soc.p(PLAYER).bag.slots[0].as_ref().is_some_and(|s| s.id == HAND_LANTERN));
}

/// What it costs to look round, with a hundred and twenty people about and forty of these things among them; for whoever wants to know (`-- --ignored --nocapture what_it_costs`).
#[test]
#[ignore]
fn what_it_costs_to_look_about() {
    let mut st = stage();
    let v = grown(&st.soc, 120);
    let kinds = WARES.iter().filter(|w| matches!(w.goes, Goes::Thing(_) | Goes::Worn(_) | Goes::Arm(_)));
    for (i, w) in kinds.cycle().take(40).enumerate() { made(&mut st.soc, w.id, Class::ALL[i % 4], v[i]); }
    for (i, id) in v.iter().enumerate() { beside(&mut st, *id, Vec3::new(4.0 + (i % 12) as f32 * 1.5, 64.0, 4.0 + (i / 12) as f32 * 1.5)) }
    in_hand(&mut st, "lantern", Class::Nandroid);
    let (mut all, mut worst) = (0.0f64, 0.0f64);
    for _ in 0..2000 {
        st.time += 0.05;
        let t = std::time::Instant::now();
        st.look_about_for_them(0.05);
        let us = t.elapsed().as_secs_f64() * 1e6;
        (all, worst) = (all + us, worst.max(us));
        st.events.clear();
    }
    println!("{:.1} us a step, {worst:.0} at the worst; there are twenty steps in a second", all / 2000.0);
    assert!(all / 2000.0 < 500.0);
}
