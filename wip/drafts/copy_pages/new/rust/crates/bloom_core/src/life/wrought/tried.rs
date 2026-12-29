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
    assert!(st.lamps.iter().any(|l| l.no == no && l.by == PLAYER && l.far == 9.0 && l.at_that(st.you.pos) == 1.0 && l.at_that(st.you.pos + Vec3::X * 20.0) == 0.0));
    let dark = ware("lantern").map(|w| (w.num("town"), w.num("outside"))).expect("a row");
    assert_eq!((st.not_alone_in_the_dark(true), st.not_alone_in_the_dark(false)), dark);
    // ---- whoever is in it is dark: then it is a glass with nothing in it
    st.soc.switch_android(who, false, PLAYER);
    assert_eq!(st.soc.shines(no), 0.0);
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
    let v = grown(&st.soc, 1)[0];
    let u = st.uses_a_ware(0, &Aim::Person { id: v, at: st.you.pos, dist: 1.0, h: 0.5, side: 0.0 }).expect("a use");
    assert!(u.say.contains("lid shuts"));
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
    assert!(st.soc.opens_that(PLAYER, l).is_some());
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
