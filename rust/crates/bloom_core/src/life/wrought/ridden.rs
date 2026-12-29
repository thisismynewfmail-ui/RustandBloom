//! Whoever has been made into two wheels: ridden, refused, run into a wall, left standing overnight.

use super::given::Given;
use super::ride::Built;
use super::tests::{grown, somebody, stage};
use super::*;
use crate::droid::Class;
use crate::life::drive::{heading, Make, Side, Vid, Want};
use crate::life::hands::{Aim, Then, Verb};
use crate::life::live::Live;
use crate::life::stage::{Event, Stage};
use glam::Vec3;

const AT: Vec3 = Vec3::new(4.5, 64.0, 4.5);

/// Somebody of that class, made into a roadster for whoever it is, and it stands on the floor there, its front to the north. Which vehicle, its number, and who she is.
fn wheels(st: &mut Stage, c: Class, to: Id) -> (Vid, u32, Id) {
    let her = somebody(&mut st.soc, c, to);
    let no = st.soc.is_made_at_once(her, "roadster", to).expect("made");
    assert_eq!(st.is_given(no, 0, to, AT, 0.0), Ok(Given::Leans));
    if !st.soc.p(her).wakeful() { st.soc.wake(her, to) }
    let id = st.soc.fleet.all.values().find(|v| v.wrought == no).expect("it stands there").id;
    (id, no, her)
}
/// The player is somebody who is grown, and there.
fn here(st: &mut Stage, at: Vec3) {
    let t = st.soc.clock.t;
    let m = st.me();
    (m.died, m.born) = (None, t - 30.0 * 48.0 * DAY);
    m.body = Default::default();
    (st.you.here, st.you.pos, st.you.eye, st.you.look) = (true, at, at + Vec3::Y * 1.6, Vec3::NEG_Z);
}
fn likes(s: &mut Society, who: Id, to: Id, like: f32) {
    let now = s.clock.t;
    let t = s.p_mut(who).tie_mut(to, now);
    (t.like, t.trust, t.fear, t.known) = (like, 0.0, 0.0, 0.6);
}
fn go(st: &mut Stage, secs: f32) {
    for _ in 0..(secs / 0.05).round() as usize { st.tick(0.05) }
}
fn speeches(st: &mut Stage, who: Id) -> Vec<(String, f32)> {
    st.events.drain(..).filter_map(|e| if let Event::Say { who: w, text, loud, .. } = e { (w == who).then_some((text, loud)) } else { None }).collect()
}

/// Her arms say how fast she is, how much goes on behind, and how far she sees; and if she likes whoever rides her it goes a quarter faster than that.
#[test]
fn whose_arms_those_are_says_how_she_goes() {
    let mut st = stage();
    let want = [(Class::Basic, 8.6, 6, 15.0), (Class::Fembot, 9.4, 4, 14.0), (Class::Nandroid, 9.0, 4, 13.0), (Class::Labor, 7.4, 16, 34.0), (Class::Misc, 8.0, 9, 17.0)];
    for (c, top, room, mass) in want {
        let (id, _, _) = wheels(&mut st, c, PLAYER);
        let v = st.soc.fleet.get_mut(id).expect("it");
        let Built { mass: m, top: t, room: r, lamp, pull } = v.built();
        assert_eq!((t, r, m), (top, room, mass), "{c:?}");
        assert_eq!((lamp > 13.0, pull > 1.7), (c == Class::Fembot, c == Class::Nandroid));
        v.mind.will = 1.0;
        assert!((v.flat_out() - top * 1.25).abs() < 1e-3 && (v.body().top - v.flat_out()).abs() < 1e-3);
        assert_eq!(v.unpack().slots.len(), room);
        st.soc.fleet.scrap(id);
    }
}

#[test]
fn her_head_is_part_of_it_and_nobody_lifts_it_out() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(1.2, 0.0, 0.0));
    let (id, no, her) = wheels(&mut st, Class::Nandroid, PLAYER);
    go(&mut st, 1.0);
    assert!(st.soc.p(her).droid.as_deref().is_some_and(|d| d.berth == Berth::Rig(id, 0) && d.into == Some(no)));
    // ---- she is where the neck is: before the handlebar, over the front wheel; and turns with it
    let at = Vec3::from(st.soc.whereabouts(her));
    let v = st.soc.fleet.get(id).expect("it");
    let f = heading(v.yaw);
    let d = at - v.pos;
    assert!(v.placed && d.y > 0.8 && d.y < 1.15 && d.x * f.x + d.z * f.y > 0.35, "{d}");
    // ---- one talks to her, and does not take her; nor is there room for anybody else's head
    let v = st.verbs(&Aim::Person { id: her, at, dist: 1.0, h: 0.9, side: 0.0 });
    assert!(v.contains(&Verb::Talk) && !v.contains(&Verb::Take) && !v.contains(&Verb::Out), "{v:?}");
    let other = somebody(&mut st.soc, Class::Basic, PLAYER);
    st.put_android(other, Berth::Held(PLAYER), at);
    assert!(st.put_aboard(PLAYER, other, id, None).is_err());
    // ---- and nobody takes her apart for the iron, however little there is left of it
    st.me().bag.add(Stack::new(crate::life::item::PROP0 + crate::world::props::p::TOOLBOX, 1));
    st.soc.fleet.get_mut(id).expect("it").harm.works = 0.95;
    let v = st.wheel_verbs(id, Side::Seat(0));
    assert!(v.contains(&Verb::Mend) && !v.contains(&Verb::Strip), "{v:?}");
}

#[test]
fn a_stranger_is_shouted_at_and_finds_the_brake_on_for_eight_seconds() {
    let mut st = stage();
    let whose = grown(&st.soc, 1)[0];
    let (id, no, her) = wheels(&mut st, Class::Fembot, whose);
    here(&mut st, AT + Vec3::new(1.0, 0.0, 0.3));
    go(&mut st, 1.0);
    st.events.clear();
    st.with_vehicle(Verb::Mount, id, Side::Seat(0));
    assert_eq!(st.ridden(), Some((id, 0)));
    let said = speeches(&mut st, her);
    assert!(said.iter().any(|s| s.1 > 0.9), "{said:?}");
    st.you.drive = Some(Want { go: 1.0, ..Default::default() });
    let from = st.soc.fleet.get(id).expect("it").pos;
    go(&mut st, 7.0);
    let at = st.soc.fleet.get(id).expect("it").pos;
    assert!((at - from).length() < 0.3, "it went {:.2} m", (at - from).length());
    go(&mut st, 4.0);
    assert!((st.soc.fleet.get(id).expect("it").pos - from).length() > 2.0, "after that she gives in");
    // ---- whoever has her papers finds nothing of the sort, and she remembers who did
    assert!(st.soc.p(her).tie(PLAYER).is_some_and(|t| t.like < 0.0));
    assert!(st.soc.page(no).is_some());
}

/// Somebody steps out before her. If she cares to, she stops, whatever whoever rides her means to do; if she does not, she does what the iron does.
#[test]
fn she_brakes_for_whoever_steps_into_the_road() {
    let run = |like: f32| -> (f32, bool) {
        let mut st = stage();
        here(&mut st, AT + Vec3::new(1.0, 0.0, 0.3));
        let (id, _, her) = wheels(&mut st, Class::Basic, PLAYER);
        likes(&mut st.soc, her, PLAYER, like);
        go(&mut st, 0.6);
        st.with_vehicle(Verb::Mount, id, Side::Seat(0));
        let who = grown(&st.soc, 1)[0];
        let there = AT + Vec3::new(0.0, 0.0, -14.0);
        st.live.push(Some(Box::new(Live::new(who, there, 0.0, 1.7, 3))));
        st.at.insert(who, st.live.len() - 1);
        st.you.drive = Some(Want { go: 1.0, ..Default::default() });
        let (mut least, mut said) = (f32::MAX, false);
        for _ in 0..140 {
            // (they stand there, and look at a window)
            if let Some(a) = st.get_mut(who) { (a.pos, a.vel, a.leap, a.leap_t) = (there, Vec3::ZERO, None, f32::MAX); }
            st.tick(0.05);
            let v = st.soc.fleet.get(id).expect("it");
            least = least.min(v.outside(there).0);
            said |= speeches(&mut st, her).iter().any(|_| true);
        }
        (least, said)
    };
    let (far, said) = run(0.9);
    assert!(far > 0.25 && said, "she stopped {far:.2} m before them");
    let (far, _) = run(-1.0);
    assert!(far < 0.25, "and did not, though she had nothing to say in it: {far:.2}");
}

/// Forty metres before a scrap works she stops, and not on the way back from it; and whoever she cannot bear gets as far as the gate.
#[test]
fn she_does_not_pass_a_scrap_works() {
    let mut st = stage();
    let (id, _, her) = wheels(&mut st, Class::Nandroid, PLAYER);
    let l = (0..st.soc.land.towns.len() as u16).find_map(|t| st.soc.house_in(t, false)).expect("a works");
    let s = st.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
    let (w, d) = s.span();
    let mut v = st.soc.fleet.all.remove(&id).expect("it");
    let mut asked = |st: &mut Stage, far: f32, to_it: bool| -> bool {
        (v.pos, v.yaw) = (Vec3::new((s.x + w) as f32 + far, st.soc.land.level((s.x + w) as f32, (s.z + d / 2) as f32), (s.z + d / 2) as f32), if to_it { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 });
        assert!((heading(v.yaw).x < 0.0) == to_it);
        (v.m.vel, v.crew[0]) = (Vec3::ZERO, PLAYER);
        v.mind = Default::default();
        v.want = Want { go: 1.0, ..Default::default() };
        st.she_has_a_say(&mut v, 0.05);
        v.want.go <= 0.0 && v.want.hold
    };
    likes(&mut st.soc, her, PLAYER, 0.5);
    let inside = |st: &Stage, far: f32| st.soc.land.town_at((s.x + w) as i32 + far as i32, s.z + d / 2).is_some();
    if inside(&st, 48.0) { assert!(!asked(&mut st, 48.0, true)) }
    assert!(inside(&st, 36.0) && asked(&mut st, 36.0, true) && !asked(&mut st, 36.0, false));
    likes(&mut st.soc, her, PLAYER, -1.0);
    assert!(!asked(&mut st, 36.0, true));
}

/// What hits a wall costs her what a fall costs: at a walk nothing, flat out a good deal; and she stays where she is.
#[test]
fn a_wall_costs_her_what_a_fall_does() {
    let hurt = |speed: f32| {
        let mut st = stage();
        here(&mut st, AT + Vec3::new(1.2, 0.0, 0.0));
        let (id, _, her) = wheels(&mut st, Class::Basic, PLAYER);
        go(&mut st, 0.6);
        let was = st.soc.p(her).droid.as_deref().map(|d| (d.head.wear as i32, d.head.grade as i32)).expect("a head");
        let v = st.soc.fleet.all.remove(&id).expect("it");
        st.jolts_heads(&v, speed);
        st.it_goes_through_her(&v, speed);
        st.soc.fleet.all.insert(id, v);
        let is = st.soc.p(her).droid.as_deref().map(|d| (d.head.wear as i32, d.head.grade as i32)).expect("a head");
        assert!(st.soc.p(her).droid.as_deref().is_some_and(|d| d.berth == Berth::Rig(id, 0)), "she is thrown nowhere");
        (is.0 - was.0) + 100 * (was.1 - is.1)
    };
    let (slow, fast) = (hurt(3.0), hurt(8.0));
    assert!(slow == 0 && fast > 0, "{slow} and {fast}");
}

/// The door of whoever gave her up; until she has liked whoever has her for five days on end. Then she stays where she is left.
#[test]
fn in_the_morning_she_is_where_she_likes_to_be() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(1.2, 0.0, 0.0));
    let signed = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && q.adult(&st.soc.clock) && !q.made() && q.home.is_some() }).expect("somebody with a door");
    let her = somebody(&mut st.soc, Class::Nandroid, signed);
    let no = st.soc.is_made_at_once(her, "roadster", PLAYER).expect("made");
    assert_eq!(st.soc.page(no).map(|w| w.by), Some(signed));
    st.is_given(no, 0, PLAYER, AT, 0.0).expect("given");
    if !st.soc.p(her).wakeful() { st.soc.wake(her, PLAYER) }
    likes(&mut st.soc, her, PLAYER, 0.0);
    let id = st.soc.fleet.all.values().find(|v| v.wrought == no).expect("it").id;
    let home = st.soc.p(signed).home.map(|h| Vec3::from(st.soc.entry((h.town, h.lot)))).expect("a door");
    let (to, yaw) = st.soc.where_she_leans(no).expect("somewhere else");
    let f = heading(yaw);
    let d = home - to;
    assert!(d.length() < 3.0 && (d.x * f.x + d.z * f.y) > 0.8 * d.length(), "beside the step, and her face to the door: {d}, {f}");
    // ---- nobody sees her go. In the night, when whoever has her sleeps, she goes
    st.look_everywhere_for_them();
    st.they_slip_away(false);
    assert!((st.soc.fleet.get(id).expect("it").pos - AT).length() < 1.0);
    st.they_slip_away(true);
    assert!((st.soc.fleet.get(id).expect("it").pos - to).length() < 0.1);
    // ---- five days later she has got used to it
    likes(&mut st.soc, her, PLAYER, 0.6);
    st.soc.a_day_with_her(no);
    assert!(st.soc.where_she_leans(no).is_some(), "not at once");
    st.soc.clock.t += 5.1 * DAY;
    st.soc.a_day_with_her(no);
    assert_eq!(st.soc.where_she_leans(no), None);
    // ---- and one bad day is enough for her to begin again
    likes(&mut st.soc, her, PLAYER, 0.1);
    st.soc.a_day_with_her(no);
    assert!(st.soc.where_she_leans(no).is_some());
}

#[test]
fn nobody_who_is_not_grown_rides_her_or_is_given_her() {
    let mut st = stage();
    let child = (20..).find(|i| { let q = st.soc.p(*i); q.alive() && !q.adult(&st.soc.clock) && !q.made() && q.age(&st.soc.clock) > 12.0 }).expect("somebody of fourteen");
    let me = grown(&st.soc, 1)[0];
    let (_, no, _) = wheels(&mut st, Class::Basic, me);
    assert!(!st.soc.fit_to_drive(child, Make::Roadster) && st.soc.fit_to_drive(me, Make::Roadster));
    assert_eq!(st.is_given(no, 0, child, AT, 0.0), Err(NOT_FOR_YOU));
    let t = st.soc.clock.t;
    st.me().born = t - 15.0 * 48.0 * DAY;
    if st.soc.too_young(PLAYER) {
        let id = st.soc.fleet.all.values().find(|v| v.wrought == no).expect("it").id;
        let (at, e) = (AT + Vec3::X, Vec3::Y * 1.6);
        (st.you.here, st.you.pos, st.you.eye) = (true, at, at + e);
        assert_eq!(st.with_vehicle(Verb::Mount, id, Side::Seat(0)), Then::Say(NOT_FOR_YOU.into()));
    }
}

/// It is smashed: she lies there, a head, and her two arms beside her; and nobody is lost.
#[test]
fn whoever_breaks_her_up_has_her_at_his_feet() {
    let mut st = stage();
    here(&mut st, AT + Vec3::new(1.2, 0.0, 0.0));
    let (id, no, her) = wheels(&mut st, Class::Fembot, PLAYER);
    go(&mut st, 0.6);
    let v = st.soc.fleet.get(id).expect("it");
    let a = Aim::Wheels { id, side: Side::Back, at: v.pos + Vec3::Y * 0.6, dist: 1.2 };
    let before = st.things.len();
    assert!(st.undo(&a));
    assert!(st.soc.page(no).is_none() && st.soc.fleet.get(id).is_none());
    assert!(st.soc.p(her).alive() && st.soc.p(her).droid.as_deref().is_some_and(|d| d.berth == Berth::Free && d.into.is_none() && d.limbs.iter().all(|l| l.is_none())));
    let arms = st.things[before..].iter().filter(|t| t.stack.id == crate::life::item::DROID_ARM).count();
    assert_eq!(arms, 2);
}

/// The world is put away and taken out again: the same wheels, the same number, the same person on them.
#[test]
fn a_world_that_is_put_away_has_her_where_she_stood() {
    let mut st = stage();
    let me = grown(&st.soc, 1)[0];
    let (id, no, her) = wheels(&mut st, Class::Labor, me);
    let dir = std::env::temp_dir().join(format!("bloom-roadster-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::save::Keeper::new(&dir).write(&crate::save::copy(&st, "Oakacre", false)).expect("written");
    let again = crate::save::Keeper::new(&dir).open(st.soc.land.clone(), Default::default()).expect("opened");
    let _ = std::fs::remove_dir_all(&dir);
    let v = again.soc.fleet.get(id).expect("it stands there");
    assert_eq!((v.make, v.wrought, v.owner), (Make::Roadster, no, me));
    assert!(again.soc.page(no).is_some_and(|w| w.who == her && w.kind == "roadster"));
    assert!(again.soc.p(her).droid.as_deref().is_some_and(|d| d.berth == Berth::Rig(id, 0) && d.into == Some(no)));
}
