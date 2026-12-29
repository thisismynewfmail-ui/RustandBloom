//! What has to be kept in mind from one picture of a works to the next, by whoever draws it: what time it is there, how far a job has got, and who had whom.
//!
//! The simulation says where everything is twenty times a second, and not to the beat; a picture is wanted sixty times a second, or fourteen. [`Clock`] goes on evenly between one
//! word and the next. And when a hand lets go of somebody and another takes them, the two do not agree to the inch where that was: [`Hands`] takes them from the one to the other.

use crate::body::{Held, Part, J};
use crate::rig::Frame;
use crate::score::{Deed, Score, What};
use glam::{Affine3A, Vec3};
use rustc_hash::FxHashMap;

/// The simulation says it twenty times a second, not to the beat: so far behind it one goes, to have something to go by.
const LAG: f64 = 0.05;
/// Seconds in which somebody is taken from one hand into another; and so much more for every metre there is between the two: nobody flies.
pub const HANDS: f32 = 0.40;
const AMETRE: f32 = 0.24;
/// Whoever turns up farther away than that has been carried there while nobody looked, metres.
const FAR: f32 = 3.5;
/// For so many pictures one remembers where somebody was whom nobody has had since: the one who lets go and the one who takes hold do not always see it in the same picture.
const MINDS: u32 = 15;

/// The clock of a works as it is shown: it goes on evenly between one word from the simulation and the next, keeps to what they say, and never goes back. How fast it goes
/// against ours it finds out by itself: twice as fast, if somebody has the world run twice as fast; and not at all as soon as no word comes any more.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    pub shown: f64,
    /// what the last word said, and how long ago, by our clock, that came
    said: f64,
    ago: f64,
    /// how far theirs has gone from word to word, and ours, the latest counting most
    gone: [f64; 2],
    begun: bool,
}
impl Clock {
    /// A word has come.
    pub fn hears(&mut self, now: f64) {
        if !std::mem::replace(&mut self.begun, true) {
            (self.shown, self.said, self.ago, self.gone) = (now, now, 0.0, [0.25; 2]);
            return;
        }
        let d = now - self.said;
        if d == 0.0 { return; }
        // (somebody has slept for a night, or the world has stood still for a while: that says nothing about how fast it goes)
        if (0.0..2.5).contains(&d) && self.ago < 0.6 { self.gone = [self.gone[0] * 0.95 + d, self.gone[1] * 0.95 + self.ago.max(1e-3)]; }
        (self.said, self.ago) = (now, 0.0);
    }
    /// How fast it goes against ours just now; 0: the world stands still.
    pub fn pace(&self) -> f32 {
        if !self.begun || self.ago > 0.3 { 0.0 } else { (self.gone[0] / self.gone[1]).clamp(0.0, 40.0) as f32 }
    }
    /// So much of our time has gone by.
    pub fn goes(&mut self, dt: f32) {
        self.ago += dt as f64;
        let pace = self.pace() as f64;
        let gone = dt as f64 * pace;
        // (if no word comes it does not go on for ever by itself)
        let goal = self.said + (self.ago.min(0.12) - LAG) * pace;
        let was = self.shown;
        let off = goal - (was + gone);
        self.shown = if off.abs() > 0.6 * pace.max(1.0) { goal } else { (was + gone + off * (dt as f64 * 4.0).min(1.0)).max(was) };
    }
    /// Seconds since the last word, by that clock. (Just now and then a hair less than nought: it has not got quite so far yet.)
    pub fn since(&self) -> f32 {
        (self.shown - self.said) as f32
    }
}
/// How far a job is shown to have got, in seconds of its score: `t` they say, so long ago, and it goes so fast; but it does not go back, unless it has really been set back, and does not
/// run past its end. `was`: what was shown in the last picture, if it is the same job.
pub fn along(was: Option<f32>, t: f32, rate: f32, long: f32, since: f32) -> f32 {
    let t = (t + since * rate).clamp(0.0, long.max(0.0));
    match was { Some(w) if t < w && w - t < 0.35 => w, _ => t }
}

/// How somebody was held in the last picture: in the world, metres.
#[derive(Clone, Debug, Default)]
struct Grip {
    seat: Affine3A,
    neck: bool,
    pins: Vec<(J, Vec3, f32)>,
}
impl Grip {
    fn of(room: &Affine3A, h: &Held, head: Option<&Affine3A>) -> Grip {
        // (whose head has just come off is where that is)
        match head {
            Some(joint) => Grip { seat: *room * *joint, neck: true, pins: vec![] },
            None => Grip { seat: *room * h.seat, neck: h.neck, pins: h.pins.iter().map(|p| (p.0, room.transform_point3(p.1), p.2)).collect() },
        }
    }
}
struct Had<T> {
    by: u64,
    now: T,
    from: Option<T>,
    /// seconds since it has gone from one to the other, and how many it takes; and in which picture it was last asked after
    t: f32,
    long: f32,
    beat: u32,
}
/// Where everybody and everything was in the last picture, and who had it.
#[derive(Default)]
pub struct Hands {
    who: FxHashMap<u32, Had<Grip>>,
    what: FxHashMap<u64, Had<Affine3A>>,
    beat: u32,
}
fn takes(d: f32) -> f32 {
    HANDS + AMETRE * (d - 0.6).max(0.0)
}
fn ease(t: f32, long: f32) -> f32 {
    let x = (t / long).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
/// Part of the way from the one to the other.
pub fn between(a: &Affine3A, b: &Affine3A, k: f32) -> Affine3A {
    let ((sa, qa, ta), (sb, qb, tb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_scale_rotation_translation(sa.lerp(sb, k), qa.slerp(qb, k), ta.lerp(tb, k))
}
impl Hands {
    /// From here on it is the next picture. Whoever has not been asked after for a while is not remembered.
    pub fn turns(&mut self) {
        let b = self.beat;
        self.who.retain(|_, h| b.wrapping_sub(h.beat) < MINDS);
        self.what.retain(|_, h| b.wrapping_sub(h.beat) < MINDS);
        self.beat = b.wrapping_add(1);
    }
    /// `by` has hold of `id` in this picture, in its own `room`, so. If it was somebody else in the last one they are not there yet: how they are held is changed to something on the way from
    /// there. `head`: where the joint under their head is, if that has come off them here, for then they are that. Whoever is the first to say so in a picture has them: for the next it
    /// says no, and nothing is changed.
    pub fn holds(&mut self, id: u32, by: u64, room: &Affine3A, held: &mut Held, head: Option<&Affine3A>, dt: f32) -> bool {
        let (to, beat) = (Grip::of(room, held, head), self.beat);
        let h = self.who.entry(id).or_insert_with(|| Had { by, now: to.clone(), from: None, t: 0.0, long: HANDS, beat: beat.wrapping_sub(1) });
        if h.beat == beat { return false; }
        if h.by != by {
            let d = Vec3::from(h.now.seat.translation).distance(to.seat.translation.into());
            (h.by, h.from, h.t, h.long) = (by, (d < FAR).then(|| h.now.clone()), 0.0, takes(d));
        }
        h.t += dt;
        h.beat = beat;
        let k = ease(h.t, h.long);
        if k >= 1.0 { h.from = None; }
        if let (Some(f), None) = (&h.from, head) {
            // (a head that has been on a body until now begins where the neck of that was, and the other way round)
            let up = Affine3A::from_translation(Vec3::Y * 0.436);
            let from = match (f.neck, held.neck) { (false, true) => f.seat * up, (true, false) => f.seat * up.inverse(), _ => f.seat };
            let back = room.inverse();
            held.seat = between(&(back * from), &held.seat, k);
            for p in &mut held.pins {
                if let Some(q) = f.pins.iter().find(|q| q.0 == p.0) { p.1 = back.transform_point3(q.1).lerp(p.1, k); } else { p.2 *= k; }
            }
            if !held.neck {
                for q in &f.pins { if held.pins.iter().all(|p| p.0 != q.0) { held.pins.push((q.0, back.transform_point3(q.1), q.2 * (1.0 - k))); } }
            }
        }
        h.now = Grip::of(room, held, head);
        true
    }
    /// Has anything had them lately?
    pub fn knows(&self, id: u32) -> bool {
        self.who.contains_key(&id)
    }
    /// They are on their own feet yet, and the bottom of their spine is there, in the world: whatever takes hold of them now takes them from where they stand.
    pub fn stood(&mut self, id: u32, seat: Affine3A) {
        let beat = self.beat.wrapping_sub(1);
        self.who.entry(id).or_insert_with(|| Had { by: 0, now: Grip { seat, neck: false, pins: vec![] }, from: None, t: 0.0, long: HANDS, beat });
    }
    /// Nobody has them in this picture, and they are where they were in the last one.
    pub fn stays(&mut self, id: u32) {
        if let Some(h) = self.who.get_mut(&id) { h.beat = self.beat; }
    }
    /// The same for something that nobody is. Says where it is in this picture.
    pub fn goes(&mut self, what: u64, by: u64, to: Affine3A, dt: f32) -> Affine3A {
        let beat = self.beat;
        let h = self.what.entry(what).or_insert_with(|| Had { by, now: to, from: None, t: 0.0, long: HANDS, beat: beat.wrapping_sub(1) });
        if h.beat == beat { return h.now; }
        if h.by != by {
            let d = Vec3::from(h.now.translation).distance(to.translation.into());
            (h.by, h.from, h.t, h.long) = (by, (d < FAR).then_some(h.now), 0.0, takes(d));
        }
        h.t += dt;
        h.beat = beat;
        let k = ease(h.t, h.long);
        if k >= 1.0 { h.from = None; }
        h.now = h.from.map_or(to, |f| between(&f, &to, k));
        h.now
    }
    /// Nobody has seen it go from where it was to there: it is there, and is not brought from anywhere.
    pub fn is_there(&mut self, what: u64, by: u64, at: Affine3A) {
        self.what.insert(what, Had { by, now: at, from: None, t: 0.0, long: HANDS, beat: self.beat.wrapping_sub(1) });
    }
    /// Where somebody was in the last picture: the bottom of their spine, or the end of their neck. In the world.
    pub fn was(&self, id: u32) -> Option<Vec3> {
        self.who.get(&id).map(|h| h.now.seat.translation.into())
    }
}

/// Is the k-th thing something that has come off whoever is in it by then? (Otherwise it was there from the beginning.)
pub fn came_off(s: &Score, k: u8, t: f32) -> bool {
    s.cues.iter().take_while(|c| c.t <= t).any(|c| matches!(c.what, What::Deed(Deed::Off(_, q)) if q == k))
}
/// The how-manieth of its deeds takes that thing off them.
pub fn deed_off(s: &Score, k: u8) -> Option<usize> {
    s.cues.iter().filter(|c| matches!(c.what, What::Deed(_))).position(|c| matches!(c.what, What::Deed(Deed::Off(_, q)) if q == k))
}
/// Which part, and where the joint is now that it was on them by.
pub type Taken = Vec<(Part, Affine3A)>;
/// What has come off the first of them by then and is still there (`there`: the simulation says so of the k-th thing); and what is drawn apart from them, and theirs.
pub fn taken(s: &Score, t: f32, f: &Frame, there: &dyn Fn(u8) -> bool) -> (Taken, Taken) {
    let off = (0..f.things.len() as u8).filter(|k| came_off(s, *k, t) && there(*k)).filter_map(|k| Some((s.part_of(k, t)?, f.things[k as usize]))).collect();
    (off, s.apart(t).into_iter().filter_map(|(p, k)| Some((p, *f.things.get(k as usize)?))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Figure};
    use crate::station::{self, takes, Job, Now, Sort, Spec};
    use glam::Quat;

    /// Between one word and the next the clock goes on evenly; it is never put back, and never far from what they say.
    #[test]
    fn the_clock_goes_on_between_two_words() {
        for speed in [1.0f64, 2.0, 0.5] {
            let (mut c, mut said, mut was, mut next, mut t) = (Clock::default(), 100.0, 0.0, 0.05f64, 0.0f64);
            c.hears(said);
            for i in 0..3000 {
                // (sixty pictures a second, now and then one that takes three times as long; and words that do not come to the beat)
                let dt = if i % 97 == 0 { 0.05 } else { 0.0167 };
                t += dt;
                while t > next { said += 0.05; c.hears(said); next += if i % 13 == 0 { 0.07 } else { 0.0485 } / speed; }
                c.goes(dt as f32);
                if i > 120 {
                    let gone = c.shown - was;
                    assert!(gone >= 0.0 && gone < dt * speed * 1.7 + 0.004, "{speed}/{i}: it went on by {gone} in {dt}");
                    assert!((c.since() as f64).abs() < 0.17 * speed.max(1.0), "{speed}/{i}: {}", c.since());
                    assert!((c.pace() as f64 / speed - 1.0).abs() < 0.12, "{speed}/{i}: {}", c.pace());
                }
                was = c.shown;
            }
            // ---- and when no word comes any more it stands still
            for _ in 0..60 { c.goes(0.0167); }
            let stood = c.shown;
            for _ in 0..60 { c.goes(0.0167); }
            assert_eq!(c.shown, stood);
        }
    }
    /// Somebody has slept for a night: then it is morning there as well.
    #[test]
    fn it_does_not_run_after_a_night() {
        let mut c = Clock::default();
        c.hears(10.0);
        for i in 1..40 { c.hears(10.0 + i as f64 * 0.05); c.goes(0.05); }
        c.hears(9000.0);
        c.goes(0.016);
        assert!((c.shown - 9000.0).abs() < 0.2, "{}", c.shown);
    }
    #[test]
    fn a_job_never_goes_back_by_a_hair() {
        assert_eq!(along(Some(5.0), 4.98, 1.0, 20.0, -0.01), 5.0);
        // (but if it has been wound back, it has)
        assert_eq!(along(Some(15.0), 4.0, 1.0, 20.0, 0.0), 4.0);
        // (stopped, it stands; and it does not run past its end)
        assert_eq!(along(None, 7.0, 0.0, 20.0, 0.3), 7.0);
        assert_eq!(along(None, 19.95, 1.0, 20.0, 0.3), 20.0);
    }
    /// What hung on a peg behind a wall, where nobody saw it, and lies on a tray in the next picture lies there: it does not come flying through the room.
    #[test]
    fn what_nobody_has_seen_go_does_not_fly() {
        let (mut h, dt) = (Hands::default(), 1.0 / 60.0);
        let (peg, tray) = (Affine3A::from_translation(Vec3::new(3.0, 2.2, 0.0)), Affine3A::from_translation(Vec3::new(0.0, 1.0, 0.7)));
        h.turns();
        assert_eq!(h.goes(9, 1, peg, dt), peg);
        // (seen, it goes there; and unseen it is there)
        h.turns();
        assert!(Vec3::from(h.goes(9, 2, tray, dt).translation).distance(peg.translation.into()) < 0.1);
        h.turns();
        h.is_there(9, 1, peg);
        assert_eq!(h.goes(9, 1, peg, dt), peg);
        h.turns();
        h.is_there(9, 2, tray);
        assert_eq!(h.goes(9, 2, tray, dt), tray);
    }
    /// Whoever has stood in the hall until now, on their own feet, is not on the scales in the next picture: they are taken there from where they stood.
    #[test]
    fn whoever_is_called_up_comes_from_where_they_stood() {
        let mut h = Hands::default();
        let hall = Vec3::new(2.1, 0.95, 0.4);
        assert!(!h.knows(7));
        h.stood(7, Affine3A::from_translation(hall));
        let mut was = hall;
        for i in 0..90 {
            h.turns();
            let mut q = Held { seat: Affine3A::from_translation(Vec3::new(0.0, 1.0, 0.0)), ..Default::default() };
            assert!(h.holds(7, 3, &Affine3A::IDENTITY, &mut q, None, 1.0 / 60.0));
            let at = Vec3::from(q.seat.translation);
            assert!(at.distance(was) < 0.09, "{i}: {} at once", at.distance(was));
            was = at;
        }
        assert!(h.knows(7) && was.distance(Vec3::new(0.0, 1.0, 0.0)) < 1e-4, "{was}");
    }
    /// Whoever goes from one hand into another goes there, and does not jump; and nobody who was not there is taken from anywhere.
    #[test]
    fn whoever_is_handed_on_does_not_jump() {
        let mut h = Hands::default();
        let room = |x: f32| Affine3A::from_rotation_translation(Quat::from_rotation_y(x), Vec3::new(x * 4.0, 1.0, 0.0));
        let held = |x: f32, neck: bool| Held { seat: Affine3A::from_translation(Vec3::new(x, 1.4, 0.0)), neck, pins: if neck { vec![] } else { vec![(J::WristL, Vec3::new(x - 0.3, 2.0, 0.0), 1.0)] }, ..Default::default() };
        let (dt, mut was) = (1.0 / 60.0, None::<Vec3>);
        for i in 0..240 {
            h.turns();
            // (first the rail has them, then a machine that takes them by the same wrist a good way off, and then only their head)
            let (by, r, mut q) = if i < 80 { (1, room(0.0), held(0.0, false)) } else if i < 160 { (2, room(0.1), held(0.2, false)) } else { (3, room(0.1), held(0.4, true)) };
            assert!(h.holds(7, by, &r, &mut q, None, dt));
            // (somebody else is a picture late in letting go: they do not get them back)
            let mut late = held(-1.0, false);
            assert!(!h.holds(7, 8, &room(0.3), &mut late, None, dt) && late.seat.abs_diff_eq(held(-1.0, false).seat, 1e-6));
            let at = r.transform_point3(q.seat.translation.into());
            // (a neck is so much higher up than a seat)
            let at = if q.neck { at - Vec3::Y * 0.436 } else { at };
            if let Some(w) = was { assert!(at.distance(w) < 0.075, "{i}: {}", at.distance(w)); }
            was = Some(at);
            let k = h.goes(99, by, r, dt);
            if i == 239 { assert!(k.abs_diff_eq(r, 1e-4)); }
        }
        // ---- for a picture or two nobody has them: they come from where they were all the same
        for _ in 0..4 { h.turns(); }
        let mut q = held(0.9, true);
        h.holds(7, 4, &room(0.1), &mut q, None, dt);
        assert!(Vec3::from(q.seat.translation).distance(Vec3::new(0.4, 1.4, 0.0)) < 0.05, "{:?}", q.seat.translation);
        // ---- and when nobody has had them for a while, from nowhere: they are there
        for _ in 0..40 { h.turns(); }
        let mut q = held(0.0, false);
        h.holds(7, 9, &room(0.0), &mut q, None, dt);
        assert!(q.seat.abs_diff_eq(held(0.0, false).seat, 1e-6));
    }

    /// Whoever is in a job is held in every picture of it, somewhere in the room; and between two pictures nobody's seat and none of their clamps jumps.
    #[test]
    fn whoever_is_in_it_is_held_in_every_picture() {
        let spec = Spec { long: 6.0, ..Default::default() };
        let mut bad = vec![];
        for m in station::ALL.iter().filter(|m| m.sort == Sort::Station) {
            let rig = m.bones(&spec);
            for (o, c) in m.options.iter().enumerate().filter(|(_, c)| c.takes & (takes::BODY | takes::HEAD) != 0) {
                let has = if c.takes & takes::BODY != 0 { 63 } else { 1 };
                let job = Job { option: o as u8, seed: 3 + o as u64, has, tall: 1.68, grade: 3, awake: true, cruel: 0.6, fight: 0.6, much: 0.5, ..Default::default() };
                let s = (m.score)(&rig, &spec, &job);
                let (fig, step) = (Figure { has, ..Figure::new(1.68) }, 1.0 / 20.0);
                let (mut p, mut f, mut who) = (rig.still(), Frame::default(), vec![Body::default()]);
                let mut was: Vec<Held> = vec![];
                // (over the wheel of the cloakroom they are on their way at once, and the wheel goes on without them)
                let gone = if m.id == "hang" { s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Pass(_)))).map_or(s.long, |c| c.t) } else { s.long };
                for i in 0..(gone / step) as usize {
                    let t = i as f32 * step;
                    rig.still_into(&mut p);
                    (m.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: Some(t), awake: 1.0, seed: 1, ..Default::default() });
                    s.pose(&mut p, t);
                    for _ in 0..if i == 0 { 4 } else { 1 } {
                        rig.solve_parts(&p, &who, &mut f);
                        who = s.held(&rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect();
                    }
                    let now = s.held(&rig, &p, &f, &who, t);
                    if now.is_empty() { bad.push(format!("{}.{}: at {t:.2} nobody is held", m.id, c.id)); break; }
                    let there = |h: &Held| h.seat.is_finite() && h.seat.translation.length() < 16.0;
                    if !there(&now[0]) { bad.push(format!("{}.{}: at {t:.2} they are at {:?}", m.id, c.id, now[0].seat.translation)); break; }
                    if let Some(w) = was.first() {
                        let far = now[0].seat.translation.distance(w.seat.translation);
                        // (sixteen metres a second: so fast somebody falls down the shaft, and so fast the crop coughs somebody up)
                        if far > 0.80 { bad.push(format!("{}.{}: at {t:.2} their seat jumps {far:.2} m", m.id, c.id)); break; }
                        for q in &now[0].pins { if let Some(v) = w.pins.iter().find(|v| v.0 == q.0) { if q.2 > 0.9 && v.2 > 0.9 && q.1.distance(v.1) > 0.85 { bad.push(format!("{}.{}: at {t:.2} their {:?} jumps {:.2} m", m.id, c.id, q.0, q.1.distance(v.1))); } } }
                    }
                    was = now;
                    if bad.len() > 30 { break; }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    /// What has come off somebody is one thing, that is where the machine has it, from that second on; and what has not come off yet is not.
    #[test]
    fn a_limb_is_theirs_until_it_is_not() {
        let m = station::by_id("undoer").expect("it stands");
        let spec = Spec::default();
        let rig = m.bones(&spec);
        let s = (m.score)(&rig, &spec, &Job { seed: 5, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.4, ..Default::default() });
        let mut p = rig.still();
        let off: Vec<(f32, u8)> = s.cues.iter().filter_map(|c| if let What::Deed(Deed::Off(_, k)) = c.what { Some((c.t, k)) } else { None }).collect();
        assert_eq!(off.len(), 4);
        for (n, (t, k)) in off.iter().enumerate() {
            assert!(!came_off(&s, *k, t - 0.01) && came_off(&s, *k, t + 0.01));
            s.pose(&mut p, t + 0.02);
            let f = rig.solve(&p, &[Body::default()]);
            assert_eq!(taken(&s, t + 0.02, &f, &|_| true).0.len(), n + 1);
            // (and once somebody else has it, it is not here any more)
            assert_eq!(taken(&s, t + 0.02, &f, &|q| q != *k).0.len(), n);
            assert_eq!(s.left(63, t + 0.02).count_ones(), 6 - n as u32 - 1);
            assert!(deed_off(&s, *k).is_some());
        }
    }
}
