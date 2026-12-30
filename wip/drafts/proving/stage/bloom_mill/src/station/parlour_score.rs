//! What happens in the show house, room by room, on the beat: beat 0 is when the table stands. (`parlour.rs` is what it is made of, `fixture.rs` the four that stand in its rooms, `customer.rs` whoever tries them.)
//!
//! It is the same way each time. An arm of iron takes her arm off the cloth, and then herself out of the cup, and puts both where they belong from now on; the lid is shut over her, and the stage goes round. Then somebody rings, or
//! something comes by, or a thing is laid before her: and what she does is thrown out of how she takes things ([`Would`]), so that whoever watches does not know it either. At the end she is taken out of it again, as she was put in.

use super::cradle::{self, beats, kind_of, lies, ware, Table};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::customer::Acts;
use super::customer_hands as gloves;
use super::fixture::{self, Kind};
use super::parlour::{at, boxed, front, on_dish, peg, racked, sun, way_in, way_out, BOARDS, BY, CALLS, CRANK, CUSTOMER, DISH, GAZE, HANGS, HATS, HOLE, MOON, MOON_WIRE, NECK, PERCH, PULL, ROOMS, STAGE, UNDER, WAITS, YAW};
use super::porter_hands as hands;
use super::*;
use crate::body::Part;
use crate::kit::{Id, P3};
use crate::phrases::{lies_in, made_at};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Share, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// When it rings at the door: nine times, and towards the end a little sooner each time.
const RINGS: [f32; 9] = [12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 25.5, 27.0];

/// What she would do, each by itself: thrown when the job begins, out of how she takes things, whom she likes, what she is afraid of, and how much there is in her that still wants something.
struct Would {
    /// she sees that it is the same one each time
    knows: bool,
    /// so many beats longer than she has to she holds on to a wrist; and does she have the second, and the third?
    holds: f32,
    again: [bool; 2],
    /// she opens to a coat
    opens: bool,
    /// from which side it comes she says as it is
    right: bool,
    /// she rings for somebody who runs
    tells: bool,
    /// from which side it comes, that evening: that is not hers to say
    left: bool,
    /// she pushes handcuffs back over the edge
    pushes: bool,
    /// turned down, she goes on
    goes_on: bool,
    /// a name that she knows she reads out
    reads: bool,
}
impl Would {
    fn of(s: &mut Score, j: &Job, how: Temper) -> Would {
        let m = &j.mind;
        let (fear, cross, tired) = (m.fear.max(0.0), m.cross.max(0.0).max(j.fight * 0.6), m.mute.max(0.0));
        let up = |t: Temper, a: f32, b: f32| if how == t { a } else { b };
        let mut d = s.dice.fork("would");
        let mut e = d.fork("may");
        let mut may = |p: f32| e.chance(p.clamp(0.02, 0.98));
        let knows = may(0.72 + 0.2 * cross - 0.5 * tired + up(Temper::Talks, 0.2, 0.0));
        let again = [may(0.94 - 0.4 * tired), may(0.70 + 0.25 * cross - 0.5 * tired + up(Temper::Warns, 0.2, 0.0))];
        let opens = may(0.42 + 0.3 * m.glad.max(0.0) - 0.4 * cross + up(Temper::Pleads, 0.3, 0.0) - up(Temper::Fights, 0.3, 0.0));
        let right = may(0.88 - 0.3 * tired - 0.2 * fear);
        let tells = may(0.22 + 0.5 * cross - 0.2 * fear + up(Temper::Numb, 0.3, 0.0) - up(Temper::Warns, 0.2, 0.0));
        let pushes = may(0.86 + 0.2 * cross - 0.3 * tired - up(Temper::Bargains, 0.25, 0.0));
        let goes_on = may(0.80 + 0.2 * m.glad.max(0.0) - 0.6 * tired);
        let reads = may(0.45 + up(Temper::Numb, 0.4, 0.0) - 0.2 * fear);
        let left = d.chance(0.5);
        let holds = [0.0, 1.0, 1.0, 2.0, 3.0][d.below(5)] + if how == Temper::Fights { 1.0 } else { 0.0 };
        Would { knows, holds, again, opens, right, tells, left, pushes, goes_on, reads }
    }
}

struct Shows<'a> {
    rig: &'a Rig,
    j: &'a Job,
    q: Table,
    t0: f32,
    c: Acts<'a>,
    hand: Hand,
    neck: Hand,
    would: Would,
    /// which room it is, who stands in it, what its parts are called, and which neck it has
    room: usize,
    of: Kind,
    pre: &'static str,
    seat: Id,
    kind: u8,
    /// her arms: which thing it is, whether it is the right one, how it lay on the cloth
    arms: Vec<(u8, bool, Affine3A)>,
    /// somebody is in it, and awake
    on: bool,
}

/// What goes round there and does not stop at once: if it was at it when the table came, it is let come home first.
pub const HEAVY: [&str; 5] = ["stage", "hats", "run.fox", "run.beast", "run.coat"];
/// So high over her place she is held before she is let down into it, and when she comes out: clear of whatever walls there are round it.
const CLEAR: f32 = 0.64;

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    // (whoever has nothing to be tried there only looks on from the table)
    let calls = (j.option as usize) < super::parlour::MAKE.options.len();
    let room = match j.option { 1 => 1, 2 => 2, 3 => 3, _ => 0 };
    let kind = if j.kind == 0 { kind_of(["doorward", "nightwatch", "journeyman", "wireless"][room]) } else { j.kind };
    let q = Table::of(rig, j);
    let c = Acts::begins(rig, &mut s, YAW);
    let (hand, neck) = (s.hand(rig.arm("hand")), s.hand(rig.arm("neck")));
    let (of, pre, _) = ROOMS[room];
    let would = Would::of(&mut s, j, q.temper);
    // ---- her arm lies on the cloth, or both
    let l = lies(kind);
    let sides: &[bool] = if of == Kind::Bench { &[true, false] } else if j.many & cradle::with::LEFT != 0 { &[false] } else { &[true] };
    let mut arms = vec![];
    if q.she {
        for (n, right) in sides.iter().enumerate() {
            let p = if n == 0 { Vec3::from(l.at) } else { Vec3::from(l.at) * V(1.0, 1.0, -1.0) };
            let i = s.limb(if *right { Part::ArmR } else { Part::ArmL }, q.on(p.into()), l.turn);
            s.share(i, fixture::share(ware(kind)));
            for (joint, v) in l.bend.into_iter().enumerate() { s.bends(Limb::Thing(i), joint, 0.0, 0.0, Some(v), Ease::Line); }
            arms.push((i, *right, Affine3A::from_rotation_translation(l.turn, q.at + p)));
        }
    }
    let mut w = Shows { rig, j, q, t0: 0.0, c, hand, neck, would, room, of, pre, seat: rig.bone(&format!("seat{}", room + 1)), kind, arms, on: j.awake && q.she };
    w.begins(&mut s);
    w.t0 = w.comes(&mut s);
    if !w.q.she || !calls {
        let t = if calls { w.nobody(&mut s) } else { w.looks_on(&mut s) };
        let (stage, egg) = (Spot::At(at(V(0.0, 1.3, -0.9))), Spot::On(rig.bone("cust.head"), Vec3::Y * 0.10));
        let wrong = goes_wrong(&mut s, rig, &w.q, j, w.q.temper, &[Gap::new(w.b(1.0), t - 0.8)], 2);
        bides_between(&mut s, &w.q, j, w.q.temper, w.b(0.6), t - 0.4, stage, egg, [true; 2], &wrong);
        w.ends(&mut s, t);
        s.sees_in_order();
        return s.done();
    }
    let t = w.goes_in(&mut s);
    let t = match j.option { 0 => w.step(&mut s, false), 4 => w.step(&mut s, true), 1 => w.garden(&mut s), 2 => w.bench(&mut s, t), _ => w.shelf(&mut s) };
    let t = w.comes_out(&mut s, t);
    w.ends(&mut s, t);
    s.sees_in_order();
    s.done()
}

/// What is done there while nobody is tried: the stage goes round and shows its four rooms; the moon is drawn up, and let down again; a hat is looked at; or the fox goes once across the lawn, though nobody is there to see it.
pub fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let b = |n: &str| rig.bone(n);
    let stage = b("stage");
    let (mut hand, mut neck) = (s.hand(rig.arm("hand")), s.hand(rig.arm("neck")));
    s.rests(hand.arm, Spot::At(HANGS.into()), Way::Dir(V(0.10, -0.98, -0.10).normalize()));
    let (up, roll) = super::pickup::looks(PERCH.into(), GAZE.into(), 0.6);
    s.rests(neck.arm, Spot::At(Vec3::from(PERCH) - up * 0.06), Way::Dir(up));
    s.rolled(neck.arm, roll);
    let looks = |s: &mut Score, n: &mut Hand, t: f32, at: Vec3, to: Vec3| { let (up, roll) = super::pickup::looks(at, to, 0.6); n.t = n.t.max(t); s.point(n, Way::Dir(up), 1.2); s.roll(n, roll, 1.2, Ease::Soft); s.to(n, Spot::At(at - up * 0.06), 1.3, Ease::Soft); };
    let goes = |s: &mut Score, t: f32, deg: f32| { s.go(stage, Dof::RY, t, 2.6, deg, Ease::Oil); s.hum_to(t, 2.6, "arm.on.mill.turntable", Spot::At(STAGE.into()), [0.45, 0.35], [1.0, 0.9]); s.sound(t + 2.6, "arm.mill.pin", Spot::At(STAGE.into()), 0.45, 0.8); };
    match i % 4 {
        0 => {
            // (by a quarter; one looks at it; and back again)
            goes(s, 1.0, front(1));
            let (m, w) = (b("moon"), b("moon.wire"));
            s.go(m, Dof::Y, 3.4, 2.2, MOON, Ease::Oil);
            s.go(w, Dof::Long, 3.4, 2.2, 1.0 / (1.0 + MOON / MOON_WIRE) - 1.0, Ease::Oil);
            s.hum(3.4, 2.2, "arm.on.mill.winch", Spot::On(m, Vec3::ZERO), 0.25, 1.6);
            looks(s, &mut neck, 2.4, V(2.30, 2.45, -1.10), at(V(0.44, 2.2, -0.9)));
            s.go(m, Dof::Y, 8.8, 1.6, 0.0, Ease::Oil);
            s.go(w, Dof::Long, 8.8, 1.6, 0.0, Ease::Oil);
            goes(s, 10.6, 0.0);
            looks(s, &mut neck, 11.6, PERCH.into(), GAZE.into());
        }
        1 => {
            // (a hand among the hats: it turns the wheel by one, and lets go of it again)
            let h = b("hats");
            let rim = Vec3::from(HATS) + V(-0.34, -0.02, 0.06);
            s.point(&hand, Way::Dir(V(0.80, 0.05, -0.55).normalize()), 1.6);
            s.open(&hand, 0.7, 1.0, Ease::Soft);
            hand.t = 1.0;
            s.over(&mut hand, Spot::At(rim + V(-0.30, 0.0, 0.24)), 2.0, Ease::Soft, [0.0, 0.2, 0.0]);
            s.to(&mut hand, Spot::At(rim), 0.8, Ease::Stalk);
            s.open(&hand, 0.10, 0.3, Ease::Soft);
            let t = hand.t + 0.4;
            s.go(h, Dof::RY, t, 1.1, 40.0, Ease::Soft);
            hand.t = t;
            let c = Vec3::from(HATS);
            let q = c + Quat::from_rotation_y(40f32.to_radians()) * (rim - c);
            s.to(&mut hand, Spot::At(q), 1.1, Ease::Soft);
            s.open(&hand, 0.6, 0.3, Ease::Soft);
            s.sound(t + 1.1, "arm.mill.ratchet", Spot::On(h, Vec3::ZERO), 0.3, 1.0);
            s.go(h, Dof::RY, t + 2.2, 1.6, 0.0, Ease::Sway);
            s.home(&mut hand, 2.4);
            looks(s, &mut neck, 2.0, V(2.36, 2.70, -1.10), HATS.into());
            looks(s, &mut neck, 8.6, PERCH.into(), GAZE.into());
        }
        2 => {
            // (the fox: out from behind, once across, and home)
            let f = b("run.fox");
            for (t, long, d) in [(1.2f32, 3.4f32, 128.0f32), (6.6, 1.2, 160.0), (9.4, 3.8, 0.0)] { s.go(f, Dof::RY, t, long, d, Ease::Soft); s.hum(t, long, "arm.on.mill.rollers", Spot::On(f, V(0.0, 0.1, -BY[0])), 0.25, 1.5); }
            looks(s, &mut neck, 2.6, V(2.36, 2.45, -1.10), at(V(0.8, 0.3, -1.6)));
            looks(s, &mut neck, 7.2, V(2.30, 2.40, -1.15), at(V(-0.8, 0.3, -1.5)));
            looks(s, &mut neck, 11.4, PERCH.into(), GAZE.into());
        }
        _ => {
            // (the Customer is shown a room that it is to call at; and bows)
            let mut c = Acts::begins(rig, s, YAW);
            goes(s, 0.8, front(3) + 360.0);
            c.looks(s, 1.2, 0.9, at(V(0.1, 1.4, -1.2)), 0.0);
            let e = c.stoops(s, 4.0, 0.9, 0.0, 24.0);
            c.stoops(s, e + 0.8, 0.9, 0.0, 0.0);
            looks(s, &mut neck, 2.0, V(2.36, 2.45, -1.12), at(V(0.1, 1.4, -1.2)));
            looks(s, &mut neck, 5.0, V(2.45, 2.40, -1.20), c.there(V(0.0, 0.7, 0.0)));
            goes(s, 8.2, 0.0);
            c.looks_ahead(s, 8.6, 0.8);
            looks(s, &mut neck, 9.0, PERCH.into(), GAZE.into());
            c.home(s, 9.6);
        }
    }
}

/// The ground under somebody who goes there: the floor, or the boards of the stage.
fn ground(p: Vec3) -> f32 {
    if (p - Vec3::from(STAGE)).with_y(0.0).length() < super::parlour::R { STAGE[1] } else { 0.0 }
}

impl Shows<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn mine(&self, n: &str) -> Id { self.rig.bone(&format!("{}{n}", self.pre)) }
    /// She says something; she is asked something. (Nobody comes in on the beat who only talks.)
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { if self.on { let t = t + s.dice.range(0.0, 0.24); s.say(t, Voice::Victim, about); } }
    fn asks(&self, s: &mut Score, t: f32, about: &'static str) { let t = t + s.dice.range(0.0, 0.24); s.say(t, Voice::Head, about); }
    /// Where whatever goes by in the garden waits for it, in degrees round the post: what is half way round can set out to either side.
    fn waits(&self, n: &str) -> f32 {
        let deg = WAITS.iter().find(|w| w.0 == n).map_or(0.0, |w| w.1);
        if n == "run.beast" && self.would.left { deg - 360.0 } else { deg }
    }
    /// It has got so far on its road.
    fn is_done(&self, s: &mut Score, t: f32) { s.deed(t, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 5 })); }
    /// How a part of the stage stands in the room when that has gone round so far.
    fn when(&self, b: Id, deg: f32) -> Affine3A {
        let c = Affine3A::from_translation(STAGE.into());
        c * Affine3A::from_rotation_y(deg.to_radians()) * c.inverse() * made_at(self.rig, b)
    }
    /// How far round it is when her room is at the side of the table.
    fn aside(&self) -> f32 { front(self.room) + 90.0 }
    fn limbs(&self) -> [Option<u8>; 2] {
        let i = |n: usize| self.arms.get(n).map(|a| a.0);
        [i(0), i(1)]
    }
    /// She does one of the things that such a one does.
    fn does(&self, s: &mut Score, t: f32, id: &str, j: &Job) -> f32 { fixture::does(s, self.rig, self.of, self.pre, self.room + 1, j, self.limbs(), None, t, id) }

    // ------------------------------------------------------------- how it begins, and how it ends

    fn begins(&mut self, s: &mut Score) {
        let rig = self.rig;
        fixture::mine(s, rig, self.of, self.pre);
        s.mine(self.seat);
        for n in ["pull", "leaf", "moon", "moon.wire", "hats.wire", "wire", "dish", "crank", "sheet", "caller"] { s.over_from(self.id(n), 0.0, 0.9); }
        for n in HEAVY { cradle::heavy(s, self.id(n)); }
        for i in 1..9 { s.mine(self.id(&format!("hat{i}"))); }
        for i in 0..4 { s.mine(self.id(&format!("offer{i}"))); }
        for i in 0..BOARDS { s.mine(self.id(&format!("board{i}"))); }
        for i in 0..4 { s.mine(self.id(&format!("legs{i}"))); }
        s.set(self.id("moon"), Dof::Y, -MOON);
        s.set(self.id("moon.wire"), Dof::Long, MOON / MOON_WIRE);
        s.set(self.id("sheet"), Dof::Size, GONE - 1.0);
        for (n, _) in WAITS { let deg = self.waits(n); s.set(self.id(n), Dof::RY, -deg); }
        s.lamp_from(sun(rig), 0.0, 0.6);
        s.lamp(sun(rig), 0.0, 0.01, 0.72);
        s.rests(self.hand.arm, Spot::At(HANGS.into()), Way::Dir(V(0.10, -0.98, -0.10).normalize()));
        let (up, roll) = super::pickup::looks(PERCH.into(), GAZE.into(), 0.6);
        s.rests(self.neck.arm, Spot::At(Vec3::from(PERCH) - up * 0.06), Way::Dir(up));
        s.rolled(self.neck.arm, roll);
        // ---- over the chair lies a cloth, down here
        if self.q.trunk { let b = self.q.chair_cloth; s.shown(b, 0.0, 0.0, true); s.mine(b); }
    }
    /// The table comes along the front, and in at the far end; and her room comes round to that side meanwhile.
    fn comes(&mut self, s: &mut Score) -> f32 {
        let q = self.q;
        q.sets(s, self.rig, self.j);
        if self.on { s.sees(0, 0.0, Some(q.over_there())); s.sees(0, beats(3.4), Some(Spot::At(at(V(0.0, 1.8, 0.0))))); }
        let t0 = q.travels(s, self.rig, &way_in());
        self.turns(s, 1.6, 4.6, self.aside());
        let gate = q.at + V(3.0, 3.0, -1.4);
        self.c.looks(s, 0.6, 1.2, gate, 0.0);
        self.c.looks(s, 2.6, 2.4, q.at + V(0.0, 1.5, 0.0), 0.0);
        self.keeper(s, 1.8, 1.4, V(2.40, 2.55, -1.20), gate, Ease::Soft);
        self.keeper(s, 5.0, 2.4, V(2.30, 2.50, -1.10), q.at + V(-0.4, 1.2, 0.0), Ease::Soft);
        t0
    }
    /// The stage goes round, and is there after so long.
    fn turns(&self, s: &mut Score, t: f32, long: f32, deg: f32) -> f32 {
        let b = self.id("stage");
        if (s.now(b, Dof::RY, t) - deg).abs() < 0.5 { return t; }
        let c = Spot::At(Vec3::from(STAGE) - Vec3::Y * 0.1);
        s.sound(t, "arm.mill.knuckle", c, 0.4, 0.7);
        s.hum_to(t, long, "arm.on.mill.turntable", c, [0.55, 0.45], [1.0, 0.92]);
        s.go(b, Dof::RY, t, long, deg, Ease::Oil);
        s.sound(t + long, "arm.mill.pin", c, 0.6, 0.8);
        s.cue(t + long, What::Jolt(0.02));
        t + long
    }
    /// Nobody is in the cup: she of the keys looks, and the Customer lifts its hat, and it goes on.
    fn nobody(&mut self, s: &mut Score) -> f32 {
        let q = self.q;
        self.keeper(s, self.b(1.6), 1.6, V(2.10, 2.40, -1.40), q.there([-0.7, 1.3, 0.0]), Ease::Soft);
        self.asks(s, self.b(1.8), "nobody in it");
        let t = self.b(2.6);
        self.c.busy = self.c.tips_hat(s, t);
        self.b(5.0)
    }
    /// Nothing is to be tried with whoever sits there. She of the keys looks across all the same, and now and then at the room that is before the hall; and the Customer, who is ready for anything, lifts its hat.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let long = if self.j.much > 1.5 { self.j.much } else { 20.0 };
        let who = self.q.there([-0.6, 1.3, 0.0]);
        self.keeper(s, self.b(1.0), 1.8, V(2.10, 2.40, -1.40), who, Ease::Soft);
        self.c.looks(s, self.b(0.8), 0.9, who, 5.0);
        self.asks(s, self.b(2.4), "nobody calls");
        let t = self.b(long * 0.5);
        self.c.busy = self.c.tips_hat(s, t);
        let mut t = self.b(5.0);
        while t < self.b(long) - 3.0 {
            let to = if s.dice.chance(0.5) { who } else { at(V(s.dice.range(-0.8, 0.8), 1.2, -0.9)) };
            let p = V(s.dice.range(2.05, 2.40), s.dice.range(2.30, 2.55), -1.30);
            self.keeper(s, t, 1.6, p, to, Ease::Soft);
            t += s.dice.range(2.6, 5.0);
        }
        self.b(long).max(self.c.busy)
    }
    /// She is where she was when it came, and it goes.
    fn ends(&mut self, s: &mut Score, t: f32) {
        let t = crate::pulse::on_beat(t);
        let out = if self.q.she || self.q.trunk { self.q.goes_by(s, self.rig, t, &way_out()) } else { self.q.goes_empty(s, self.rig, t) };
        let mut h = self.hand;
        h.t = h.t.max(t - 0.6);
        s.open(&h, 0.3, 0.8, Ease::Soft);
        s.home(&mut h, 1.8);
        self.turns(s, t + 0.6, 3.4, 0.0);
        let n = self.neck.t.max(t + 0.4);
        self.keeper(s, n + 1.6, 1.6, PERCH.into(), GAZE.into(), Ease::Soft);
        let c = self.c.home(s, (t - beats(1.0)).max(self.c.busy));
        s.lamp(sun(self.rig), t, 1.6, 0.72);
        for (n, _) in WAITS { let deg = self.waits(n); s.go(self.id(n), Dof::RY, t, 1.4, -deg, Ease::Soft); }
        s.end(out.max(c).max(h.t).max(n + 1.7).max(t + 4.1) + 0.1);
    }
    /// The Housekeeper's head is there at that second, and looks at that.
    fn keeper(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) {
        // (as far as her neck lets her)
        let r = Vec3::from(NECK);
        let at = r + (at - r).clamp_length_max(3.05);
        let (up, roll) = super::pickup::looks(at, to, 0.6);
        let mut h = self.neck;
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.15);
        s.point(&h, Way::Dir(up), long * 0.95);
        let was = s.rolled_to(h.arm);
        s.roll(&h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.95, Ease::Soft);
        s.over(&mut h, Spot::At(at - up * 0.06), long, e, [0.0; 3]);
        self.neck = h;
    }

    // ------------------------------------------------------------- she is put into it, and taken out

    /// From which side the hand has to take hold of a limb, so that it can do so on the cloth, and still let go of it where it belongs: seen from the limb. `inward`: the way it is to come there.
    fn side(&self, cloth: Affine3A, there: Affine3A, inward: Vec3) -> Vec3 {
        let (a, b) = (cloth.to_scale_rotation_translation().1, there.to_scale_rotation_translation().1);
        let inward = inward.normalize();
        let good = |d: &Vec3| (-(a * *d).y).min(0.7) * 1.4 + (b * *d).dot(inward);
        (0..36).map(|k| { let u = TAU * k as f32 / 36.0; V(u.cos(), 0.0, u.sin()) }).max_by(|x, y| good(x).total_cmp(&good(y))).unwrap_or(Vec3::X)
    }
    /// How an arm of hers hangs where it belongs while her room is at the side; how the fist has it; and from where it is brought there (or back to where it is taken).
    fn hangs(&self, n: usize) -> (Affine3A, Affine3A, Affine3A) {
        let (_, right, cloth) = self.arms[n];
        let share = fixture::share(ware(self.kind));
        let deg = self.aside();
        let there = self.when(self.mine(&format!("hand.{n}")), deg) * Affine3A::from_quat(fixture::turned(right, share));
        let q = Quat::from_rotation_y((90.0 * self.room as f32 + deg).to_radians());
        // (each as its place asks for it: out of the slot it came from, or up out of its cup)
        let (inward, before) = match self.of {
            Kind::Door => (V(0.0, -0.8, 0.6), V(0.0, 0.02, -0.30)),
            Kind::Garden => (V(0.6, -0.5, 0.5), V(-0.16, 0.10, -0.22)),
            Kind::Bench => (V(0.0, -0.9, 0.2), V(0.0, 0.26, -0.10)),
            Kind::Shelf => (V(0.9, -0.2, 0.2), V(-0.30, 0.10, -0.10)),
        };
        let d = self.side(cloth, there, q * inward);
        let grip = lies_in(self.rig.arms[self.hand.arm].l3, V(0.0, if share == Share::All { -0.15 } else { -0.09 }, 0.0), d, Vec3::Y);
        (there, grip, Affine3A::from_translation(q * before) * there)
    }
    /// And she: how she stands on her neck while her room is at the side, and how the fist has her, by the crown.
    fn sits(&self) -> (Affine3A, Affine3A, Affine3A) {
        let foot = self.when(self.mine("foot"), self.aside()) * Affine3A::from_translation(fixture::neck_of(self.of));
        let cup = Affine3A::from_rotation_translation(cradle::faces_fire(), self.q.at + Vec3::from(cradle::CUP));
        (cup, foot, lies_in(self.rig.arms[self.hand.arm].l3, V(0.0, 0.385, 0.0), Vec3::NEG_Y, Vec3::X))
    }
    /// What the fist has is there at that second, like that; `lies`: how it has it.
    fn brings(&mut self, s: &mut Score, lies: Affine3A, x: Affine3A, t: f32, long: f32, e: Ease, arc: P3) {
        let mut h = self.hand;
        s.carries(self.rig, &mut h, lies, x, t, long, e, arc);
        self.hand = h;
    }
    /// The same with nothing in it: so far short of it.
    fn nears(&mut self, s: &mut Score, lies: Affine3A, x: Affine3A, short: f32, t: f32, long: f32, arc: P3) {
        let way = (x * lies.inverse()).transform_vector3(Vec3::NEG_Y).normalize();
        self.brings(s, lies, Affine3A::from_translation(-way * short) * x, t, long, Ease::Soft, arc);
    }
    /// It opens, goes down to it, and has it at that second.
    fn takes(&mut self, s: &mut Score, lies: Affine3A, x: Affine3A, t: f32, shut: f32) -> f32 {
        let h = self.hand;
        let t = t.max(h.t + 0.9);
        s.open(&Hand { t: h.t.max(t - 1.3), ..h }, (shut + 0.45).min(1.0), 0.5, Ease::Out);
        self.nears(s, lies, x, 0.26, t - 0.42, 1.6, [0.0, 0.16, 0.0]);
        self.brings(s, lies, x, t - 0.06, 0.36, Ease::Stalk, [0.0; 3]);
        s.open(&Hand { t: t - 0.12, ..h }, shut, 0.13, Ease::Hit);
        self.hand.t = self.hand.t.max(t);
        t
    }
    fn lets_go(&mut self, s: &mut Score, lies: Affine3A, x: Affine3A, t: f32, shut: f32) {
        self.hand.t = self.hand.t.max(t);
        let h = self.hand;
        s.open(&h, (shut + 0.45).min(1.0), 0.22, Ease::Out);
        self.hand.t += 0.12;
        let t = self.hand.t + 0.36;
        self.nears(s, lies, x, 0.34, t, 0.36, [0.0; 3]);
    }
    /// She is in the fist, or in the cup, or on her neck.
    fn she_is_in(&self, s: &mut Score, lies: Affine3A, t: f32) {
        let (_, q, p) = lies.to_scale_rotation_translation();
        s.parted(0, t, 0.08, Spot::On(self.rig.arms[self.hand.arm].tool, p), q, Ease::Line, [0.0; 3]);
    }

    /// Her arm (or both) and she herself go over into the room at the side; the lid is shut, and it comes round to the front. Says when it is there.
    fn goes_in(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let share = fixture::share(ware(self.kind));
        let mut t = self.b(0.8);
        self.asks(s, self.b(0.3), "and in with her");
        for n in 0..self.arms.len() {
            let (i, right, cloth) = self.arms[n];
            let (there, grip, before) = self.hangs(n);
            t = self.takes(s, grip, cloth, t, 0.16);
            s.sound(t, "arm.mill.take", Spot::Thing(i, Vec3::ZERO), 0.45, 0.95);
            { let mut h = self.hand; s.takes_as_it_is(rig, &mut h, i, grip); self.hand = h; }
            if n == 0 { if self.on { s.sees(0, t, Some(Spot::Thing(i, V(0.0, -0.3, 0.0)))); } self.says(s, t + 0.3, "where are you taking it"); }
            self.brings(s, grip, before, t + 1.55, 1.4, Ease::Soft, [0.0, 0.50, 0.0]);
            // (on the way it is bent as it will have to be)
            let b = self.mine(&format!("bent.{n}"));
            for (joint, d) in [(crate::body::ELBOW, Dof::X), (crate::body::WRIST, Dof::Y), (crate::body::FINGERS, Dof::Z)] { let v = s.now(b, d, 0.0) * 100.0; s.bends(Limb::Thing(i), joint, t + 0.5, 0.9, Some(v), Ease::Soft); if d == Dof::Z { s.bends(Limb::Thing(i), crate::body::THUMB, t + 0.5, 0.9, Some(v * 0.72), Ease::Soft); } }
            self.brings(s, grip, there, t + 2.05, 0.5, Ease::Oil, [0.0; 3]);
            t += 2.05;
            s.lay(i, t, 0.05, Spot::On(self.mine(&format!("hand.{n}")), Vec3::ZERO), fixture::turned(right, share), Ease::Line, [0.0; 3]);
            s.sound(t, "arm.mill.collar", Spot::Thing(i, Vec3::ZERO), 0.7, 1.0);
            self.lets_go(s, grip, there, t + 0.05, 0.16);
            t += beats(1.6);
        }
        // ---- the lid over the place is thrown back; and then she
        let (cup, seat, grip) = self.sits();
        fixture::opens(s, rig, self.of, self.pre, t - 0.9, 0.5, true);
        t = self.takes(s, grip, cup, t.max(self.hand.t + 1.3), 0.56);
        s.sound(t, "arm.mill.clamp", self.q.cup(rig), 0.4, 1.0);
        self.q.leads(s, rig, t - 0.25, 0.12, false);
        s.sound(t - 0.2, "arm.mill.unclip", self.q.cup(rig), 0.4, 0.8);
        self.she_is_in(s, grip, t);
        self.hand.t += 0.10;
        if self.on { s.sees(0, t + 0.2, Some(self.q.over_there())); s.sees(0, t + 1.3, Some(Spot::On(self.seat, Vec3::Y * 0.2))); s.lid(0, 0, t, 0.2, Some(1.2)); s.lid(0, 1, t + 0.05, 0.2, Some(1.2)); for e in 0..2 { s.lid(0, e, t + 2.6, 0.4, None); } }
        self.says(s, t + 0.5, "lifted");
        self.keeper(s, t + 1.2, 1.4, V(1.60, 2.55, -1.55), Vec3::from(seat.translation) + Vec3::Y * 0.2, Ease::Soft);
        self.brings(s, grip, Affine3A::from_translation(Vec3::Y * CLEAR) * seat, t + 1.75, 1.6, Ease::Soft, [0.0, 0.34, 0.0]);
        self.brings(s, grip, seat, t + 2.30, 0.55, Ease::Oil, [0.0; 3]);
        t += 2.30;
        let x = made_at(rig, self.seat).inverse() * made_at(rig, self.mine("foot")) * Affine3A::from_translation(fixture::neck_of(self.of));
        let (_, q, p) = x.to_scale_rotation_translation();
        s.parted(0, t, 0.06, Spot::On(self.seat, p), q, Ease::Line, [0.0; 3]);
        s.sound(t, "arm.mill.head.ring", Spot::On(self.seat, p), 0.7, 0.9);
        s.cue(t, What::Jolt(0.015));
        self.lets_go(s, grip, seat, t + 0.04, 0.56);
        fixture::opens(s, rig, self.of, self.pre, t + 0.42, 0.42, false);
        self.nears(s, grip, Affine3A::from_translation(V(-0.5, 0.9, 0.0)) * seat, 0.2, t + 1.4, 0.7, [0.0; 3]);
        { let mut h = self.hand; s.home(&mut h, 1.6); self.hand = h; }
        // ---- and round to the front with it
        let e = self.turns(s, t + 0.55, beats(2.2), front(self.room));
        if self.on { s.sees(0, t + 1.0, Some(Spot::At(V(0.6, 1.6, -4.2)))); }
        e
    }
    /// The same the other way round: her room goes to the side, she comes out of it, and then her arm. From that second on; says when all of it lies where it lay.
    fn comes_out(&mut self, s: &mut Score, t: f32) -> f32 {
        let rig = self.rig;
        let e = self.turns(s, t, beats(2.2), self.aside());
        let (cup, seat, grip) = self.sits();
        fixture::opens(s, rig, self.of, self.pre, e - 0.35, 0.45, true);
        // (whoever wants to get at her at the door has to lift the flap as well)
        if self.of == Kind::Door { self.flap(s, e - 0.75, 0.35, 108.0, Ease::Soft); }
        // (it is there already when she comes round)
        let mut h = self.hand;
        h.t = h.t.max(t + 0.4);
        self.hand = h;
        self.nears(s, grip, Affine3A::from_translation(V(-0.5, 0.9, 0.0)) * seat, 0.2, e - 0.2, 1.4, [0.0; 3]);
        let t = self.takes(s, grip, seat, e + 1.0, 0.56);
        s.sound(t, "arm.mill.head.ring", Spot::On(self.seat, Vec3::ZERO), 0.5, 1.1);
        self.she_is_in(s, grip, t);
        self.hand.t += 0.10;
        if self.on { s.sees(0, t + 0.3, Some(Spot::At(V(1.4, 2.2, -1.6)))); s.sees(0, t + 1.6, Some(self.q.over_there())); }
        self.brings(s, grip, Affine3A::from_translation(Vec3::Y * CLEAR) * seat, t + 0.55, 0.5, Ease::Oil, [0.0; 3]);
        fixture::opens(s, rig, self.of, self.pre, t + 0.9, 0.45, false);
        if self.of == Kind::Door { self.flap(s, t + 1.3, 0.4, 9.0, Ease::Soft); }
        self.brings(s, grip, Affine3A::from_translation(Vec3::Y * 0.16) * cup, t + 1.95, 1.4, Ease::Soft, [0.0, 0.22, 0.0]);
        self.brings(s, grip, cup, t + 2.35, 0.40, Ease::Oil, [0.0; 3]);
        let mut t = t + 2.35;
        s.parted(0, t, 0.05, self.q.cup(rig), cradle::faces_fire(), Ease::Line, [0.0; 3]);
        s.sound(t, "arm.mill.set", self.q.cup(rig), 0.5, 0.9);
        if self.q.trunk { self.q.leads(s, rig, t + 0.3, 0.2, true); s.sound(t + 0.35, "arm.mill.latch", self.q.cup(rig), 0.4, 1.1); }
        self.lets_go(s, grip, cup, t + 0.04, 0.56);
        for n in (0..self.arms.len()).rev() {
            let (i, _, cloth) = self.arms[n];
            let (there, grip, before) = self.hangs(n);
            t = self.takes(s, grip, there, self.hand.t + 1.35, 0.16);
            { let mut h = self.hand; s.takes_as_it_is(rig, &mut h, i, grip); self.hand = h; }
            s.sound(t, "arm.mill.unhook", Spot::Thing(i, Vec3::ZERO), 0.5, 1.0);
            self.brings(s, grip, before, t + 0.55, 0.45, Ease::Oil, [0.0; 3]);
            for (joint, v) in lies(self.kind).bend.into_iter().enumerate() { s.bends(Limb::Thing(i), joint, t + 0.6, 0.9, Some(v), Ease::Soft); }
            self.brings(s, grip, Affine3A::from_translation(Vec3::Y * 0.12) * cloth, t + 1.75, 1.2, Ease::Soft, [0.0, 0.45, 0.0]);
            self.brings(s, grip, cloth, t + 2.05, 0.30, Ease::Oil, [0.0; 3]);
            t += 2.05;
            let (_, q, p) = cloth.to_scale_rotation_translation();
            s.lay(i, t, 0.05, self.q.on((p - self.q.at).into()), q, Ease::Line, [0.0; 3]);
            s.sound(t, "arm.mill.set", Spot::Thing(i, Vec3::ZERO), 0.4, 1.1);
            self.lets_go(s, grip, cloth, t + 0.05, 0.16);
        }
        self.hand.t.max(t + 0.5)
    }

    // ------------------------------------------------------------- the Customer goes about

    /// It walks there: over the floor, up on to the stage, and stands. (Never half on the edge.)
    fn walks(&mut self, s: &mut Score, t: f32, to: Vec3, yaw: f32) -> f32 {
        let from = self.c.at;
        let d = (to - from).with_y(0.0);
        let far = d.length();
        if far < 0.50 { let p = to.with_y(ground(to)); return self.c.goes(s, t, &[(p, yaw)], 0.60, "arm.mill.sole"); }
        let way = (-d.x).atan2(-d.z).to_degrees();
        let near = |a: f32, b: f32| (b - a + 180.0).rem_euclid(360.0) - 180.0;
        let off = near(self.c.yaw, way);
        let mut v = vec![];
        if off.abs() > 55.0 { v.push((from + d * 0.04, self.c.yaw + off * 0.5)); }
        let n = (far / 0.46).ceil().max(2.0) as usize;
        for i in 1..=n {
            let mut p = from + d * (i as f32 / n as f32);
            // (a foot does not come down on the rim)
            let r = (p - Vec3::from(STAGE)).with_y(0.0);
            let over = r.length() - super::parlour::R;
            if over.abs() < 0.16 && i < n { p = Vec3::from(STAGE) + r.normalize() * (super::parlour::R + if over > 0.0 { 0.17 } else { -0.17 }); }
            v.push((p.with_y(ground(p)), if i == n { yaw } else if i + 1 == n { way + near(way, yaw) * 0.45 } else { way }));
        }
        self.c.goes(s, t, &v, 0.54, "arm.mill.sole")
    }
    /// Its glove over something small that lies there, its fingers down on either side: seen from where it stands.
    fn over(&self, p: Vec3, yaw: f32) -> Affine3A {
        let f = Quat::from_rotation_y(yaw.to_radians()) * Vec3::NEG_Z;
        let fingers = (Vec3::NEG_Y * 0.90 + f * 0.44).normalize();
        let palm = (f * -0.90 + Vec3::NEG_Y * 0.44).normalize();
        self.c.g[1].edge(p, fingers, palm).inverse()
    }

    // ------------------------------------------------------------- at the door

    fn flap(&self, s: &mut Score, t: f32, long: f32, deg: f32, e: Ease) -> f32 {
        let f = self.mine("lid.flap");
        if deg < 15.0 { s.sound(t + long, "arm.mill.flapdown", Spot::On(f, V(0.0, -0.4, 0.0)), 0.4, 1.2); } else { s.sound(t, "arm.mill.joint", Spot::On(f, Vec3::ZERO), 0.22, 1.4); }
        s.go(f, Dof::RX, t, long, deg, e)
    }
    /// It pulls; and it rings beside her ear.
    fn rings(&mut self, s: &mut Score, t: f32) {
        let p = at(PULL.into());
        let g = self.c.g[0];
        let near = |d: Vec3| g.edge(p + d, V(0.0, -0.20, 0.98), V(0.0, -0.98, -0.20)).inverse();
        self.c.free[0] = false;
        self.c.shape(s, 0, t - 0.55, 0.25, &hands::pinch(0.050));
        self.c.reaches(s, 0, t - 0.12, 0.45, near(V(0.0, 0.0, 0.0)), Ease::Soft);
        self.c.shape(s, 0, t - 0.14, 0.10, &hands::pinch(0.018));
        self.c.reaches(s, 0, t + 0.08, 0.16, near(V(0.0, -0.045, 0.0)), Ease::Hit);
        let b = self.id("pull");
        s.go(b, Dof::Y, t - 0.08, 0.16, -0.045, Ease::Hit);
        s.go(b, Dof::Y, t + 0.12, 0.10, 0.012, Ease::Out);
        s.go(b, Dof::Y, t + 0.22, 0.20, 0.0, Ease::Soft);
        self.c.shape(s, 0, t + 0.10, 0.10, &hands::pinch(0.050));
        self.c.reaches(s, 0, t + 0.45, 0.32, near(V(0.0, -0.02, -0.16)), Ease::Soft);
        let k = self.mine("bell");
        s.sound(t, "arm.mill.desk_bell", Spot::On(k, Vec3::ZERO), 0.55, 1.2);
        for i in 0..5 { s.go(k, Dof::RZ, t + 0.09 * i as f32, 0.09, if i == 4 { 0.0 } else { 16.0 * if i % 2 == 0 { 1.0 } else { -0.8 } * (1.0 - 0.2 * i as f32) }, Ease::Soft); }
    }
    /// The wheel comes down over it, takes the hat off its head, goes round by one, and puts on the next. `i`: which it has on now; it has the one after that at the end of it (`next` false: none).
    fn next_hat(&mut self, s: &mut Score, t: f32, i: usize, next: bool) -> f32 {
        let (w, r) = (self.id("hats"), self.id("hats.wire"));
        let head = self.id("cust.head");
        // (where the brim is on its head, and how far the wheel has to come down for that)
        let brim = made_at(self.rig, self.id("cust.hat"));
        let on_head = made_at(self.rig, head).inverse() * brim;
        let (_, q, p) = on_head.to_scale_rotation_translation();
        let low = |up: f32| brim.translation.y + STAGE[1] + UNDER - HATS[1] + up;
        let hang = 4.34 - HATS[1];
        let go = |s: &mut Score, t: f32, long: f32, y: f32, e: Ease| { s.go(w, Dof::Y, t, long, y, e); s.go(r, Dof::Long, t, long, -y / hang, e); t + long };
        let hat = |i: usize| if i == 0 { self.rig.bone("cust.hat") } else { self.rig.bone(&format!("hat{i}")) };
        let at_peg = |s: &mut Score, i: usize, t: f32| s.rides(self.rig, hat(i), t, 0.03, Spot::On(w, peg(i)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let e = go(s, t, 0.20, low(0.0), Ease::Soft);
        s.sound(e, "arm.mill.hat", Spot::On(w, peg(i)), 0.35, 1.1);
        at_peg(s, i, e);
        let e = go(s, e + 0.03, 0.14, low(0.17), Ease::Soft);
        if !next { return e; }
        s.go(w, Dof::RY, e - 0.03, 0.27, -40.0 * (i + 1) as f32, Ease::Soft);
        s.sound(e + 0.20, "arm.mill.ratchet", Spot::On(w, Vec3::ZERO), 0.3, 1.2);
        let e = go(s, e + 0.24, 0.14, low(0.0), Ease::Soft);
        s.rides(self.rig, hat(i + 1), e, 0.03, Spot::On(head, p), q, Ease::Line, [0.0; 3]);
        s.sound(e, "arm.mill.hat", Spot::On(head, p), 0.4, 0.9);
        go(s, e + 0.03, 0.22, low(0.26), Ease::Soft)
    }
    /// And before it goes, it has its own hat again: nobody goes home without. Says when it can go.
    fn its_own_hat(&mut self, s: &mut Score, t: f32) -> f32 {
        let (w, r) = (self.id("hats"), self.id("hats.wire"));
        let y = made_at(self.rig, self.id("cust.hat")).translation.y + STAGE[1] + UNDER - HATS[1];
        let hang = 4.34 - HATS[1];
        s.hum(t, 1.5, "arm.on.mill.winch", Spot::On(w, Vec3::ZERO), 0.35, 1.3);
        s.go(r, Dof::Long, t, 1.5, -y / hang, Ease::Oil);
        let e = s.go(w, Dof::Y, t, 1.5, y, Ease::Oil);
        s.returns(self.rig, self.id("cust.hat"), e, 0.04, Ease::Line, [0.0; 3]);
        s.sound(e, "arm.mill.hat", Spot::On(self.id("cust.head"), V(0.0, 0.3, 0.0)), 0.45, 0.9);
        s.go(r, Dof::Long, e + 0.06, 2.0, 0.0, Ease::Oil);
        s.go(w, Dof::Y, e + 0.06, 2.0, 0.0, Ease::Oil);
        s.hum(e + 0.06, 2.0, "arm.on.mill.winch", Spot::On(w, Vec3::ZERO), 0.30, 1.2);
        e + 0.45
    }
    /// The wheel comes down out of the dark over whoever stands there; or goes up again.
    fn wheel(&self, s: &mut Score, t: f32, long: f32, down: bool) -> f32 {
        let (w, r) = (self.id("hats"), self.id("hats.wire"));
        let y = if down { made_at(self.rig, self.id("cust.hat")).translation.y + STAGE[1] + UNDER - HATS[1] + 0.26 } else { 0.0 };
        s.hum(t, long, "arm.on.mill.winch", Spot::On(w, Vec3::ZERO), 0.35, 1.3);
        s.go(r, Dof::Long, t, long, -y / (4.34 - HATS[1]), Ease::Oil);
        s.go(w, Dof::Y, t, long, y, Ease::Oil)
    }
    /// It is day there, or night: how bright, and how it rains.
    fn day(&self, s: &mut Score, t: f32, long: f32, v: f32) { s.lamp(sun(self.rig), t, long, v); }
    fn rains(&self, s: &mut Score, t: f32, long: f32, much: f32) {
        s.hum(t, long, "arm.on.mill.rainpane", Spot::At(at(V(-0.4, 2.2, -1.2))), 0.30 + 0.35 * much, 1.0 - 0.1 * much);
        for x in [-0.75f32, -0.38, 0.0] { s.fx(t, long, Fx::Water, Spot::At(at(V(x, 2.17, -1.31))), [0.0, -1.0, -0.05], 0.12 + 0.25 * much); }
    }
    /// Its right hand is at the lock, by night, with a wire; and hers may come down on it. How long she has it: nought, if she does not. Says when it has its hand back.
    fn wire(&mut self, s: &mut Score, t: f32, holds: f32, last: bool) -> f32 {
        let h = at(HOLE.into());
        let f = V(0.0, -0.58, 0.81).normalize();
        // (how its hand stands there, so that the end of the wire is in the hole)
        let q = hands::stands(f, V(0.0, -0.81, -0.58));
        let tip = q * (pinched(&self.c.g[1]) + V(0.0, -0.150, 0.0));
        let lock = |back: f32, d: Vec3| Affine3A::from_rotation_translation(q, h + f * (0.022 - back) - tip + d);
        self.c.free[1] = false;
        self.c.looks(s, t - 1.5, 0.6, h, 4.0);
        self.c.leans(s, t - 1.6, 0.8, 13.0);
        self.c.shape(s, 1, t - 1.7, 0.3, &hands::pinch(0.012));
        self.c.reaches(s, 1, t - 0.75, 0.85, lock(0.10, Vec3::ZERO), Ease::Soft);
        self.c.reaches(s, 1, t - 0.40, 0.33, lock(0.0, Vec3::ZERO), Ease::Stalk);
        s.sound(t - 0.42, "arm.mill.wrongkey", Spot::At(h), 0.35, 1.5);
        // (it feels about in there)
        for i in 0..3 { let d = V(0.004 * if i % 2 == 0 { 1.0 } else { -1.0 }, 0.003 * i as f32, 0.0); self.c.reaches(s, 1, t - 0.28 + 0.11 * i as f32, 0.10, lock(0.0, d), Ease::Soft); }
        if holds <= 0.0 {
            // ---- it turns; and it is open. A hand's breadth, and something smooth looks in
            s.sound(t + 0.5, "arm.mill.keyturn", Spot::At(h), 0.6, 1.1);
            let leaf = self.id("leaf");
            s.go(leaf, Dof::RY, t + 0.8, 1.1, 21.0, Ease::Stalk);
            s.sound(t + 0.9, "arm.mill.groan", Spot::On(leaf, V(0.4, 1.0, 0.0)), 0.25, 1.6);
            self.c.reaches(s, 1, t + 1.2, 0.6, lock(0.14, V(0.0, 0.05, 0.0)), Ease::Soft);
            self.c.looks(s, t + 1.0, 0.8, at(V(-0.2, 1.3, -0.7)), 10.0);
            self.asks(s, t + 1.6, "it is in");
            self.says(s, t + 2.4, "it was so quiet");
            s.go(leaf, Dof::RY, t + 3.4, 0.6, 0.0, Ease::Soft);
            s.sound(t + 4.0, "arm.mill.latch", Spot::At(h), 0.5, 1.0);
            return t + 4.0;
        }
        // ---- her hand has been lying open there all the time. It shuts
        let long = beats(holds);
        let j = Job { much: long, ..*self.j };
        self.does(s, t - 0.17, "holds", &j);
        s.cue(t, What::Jolt(0.03));
        for i in 0..2 { let u = t + 0.9 + 1.5 * i as f32; if u + 0.6 < t + long { self.c.reaches(s, 1, u + 0.16, 0.16, lock(0.030, V(0.004, 0.0, 0.0)), Ease::Out); self.c.reaches(s, 1, u + 0.55, 0.30, lock(0.0, Vec3::ZERO), Ease::Snap); } }
        // (it does not pull any more. It has all the time in the world)
        self.c.looks(s, t + 0.5, 0.5, at(V(0.54, 1.40, -1.40)), 0.0);
        self.c.looks(s, t + long * 0.6, 1.2, at(V(0.54, 1.40, -1.40)), 14.0);
        self.asks(s, t + 1.2, if last { "she still has it" } else { "she has it" });
        let off = t - 0.17 + long + 0.95;
        self.c.reaches(s, 1, off + 0.60, 0.55, lock(0.20, V(0.0, 0.06, 0.0)), Ease::Soft);
        off + 0.6
    }

    /// *At the door.* Nine hats; then night, and somebody at the lock; then a coat. `twice`: the night does not end when one thinks that it does.
    fn step(&mut self, s: &mut Score, twice: bool) -> f32 {
        // ---- "Say good evening."
        let (seat, face) = (self.seat, at(V(0.62, 1.56, -1.15)));
        self.keeper(s, self.b(9.0), 1.6, V(1.80, 2.15, -1.95), face, Ease::Soft);
        self.asks(s, self.b(9.1), "say good evening");
        self.flap(s, self.b(9.6), 0.35, 96.0, Ease::Stalk);
        self.says(s, self.b(10.0), "good evening");
        s.go(seat, Dof::RY, self.b(10.7), 0.3, 12.0, Ease::Soft);
        s.go(seat, Dof::RY, self.b(11.1), 0.3, 0.0, Ease::Soft);
        self.says(s, self.b(11.0), "it was the door");
        self.flap(s, self.b(11.5), 0.18, 10.0, Ease::Soft);
        self.rains(s, self.b(8.0), beats(20.5), 0.3);
        // ---- somebody comes; and over them, out of the dark, their hats
        self.c.free[0] = true;
        let calls = at(CALLS.into());
        self.walks(s, self.b(8.0), calls, 180.0);
        self.wheel(s, self.b(9.0), beats(2.8), true);
        for (k, r) in RINGS.into_iter().enumerate() {
            let t = self.b(r);
            let long = RINGS.get(k + 1).map_or(beats(2.4), |n| beats(n - r));
            // (it holds its head straight until the hat is on)
            self.c.looks(s, t - 0.28, 0.24, face, 0.0);
            self.rings(s, t);
            let e = self.flap(s, t + 0.14, 0.18, 101.0, Ease::Snap);
            if self.on { s.sees(0, t + 0.2, Some(Spot::On(self.id("cust.head"), V(0.0, 0.17, 0.0)))); }
            let y = s.dice.range(-7.0, 7.0);
            s.go(seat, Dof::RY, t + 0.16, 0.25, y, Ease::Soft);
            match k {
                0 => { self.asks(s, t + 0.35, "is the lady in"); self.says(s, t + 1.35, "answer"); }
                2 => self.says(s, t + 0.4, "nobody"),
                3 => self.asks(s, t + 0.4, "is she in"),
                4 => if s.dice.chance(0.7) { s.say(t + 0.9, Voice::Watcher, "how many hats") },
                5 => self.says(s, t + 0.4, "another one"),
                6 => self.asks(s, t + 0.4, "and now"),
                _ => {}
            }
            if k == 8 { break; }
            // ---- down with the flap; and while it is down the next hat
            self.flap(s, (e + 0.34).max(t + long - 1.30), 0.14, 10.0, Ease::Soft);
            self.c.looks_ahead(s, t + long - 1.42, 0.22);
            self.next_hat(s, t + long - 1.17, k, true);
        }
        // ---- the ninth. She has to know that it has been the same one each time
        let t = self.b(27.0);
        if self.on { for e in 0..2 { s.lid(0, e, t + 0.25, 0.3, Some(0.45)); s.lid(0, e, t + 1.6, 0.4, None); } }
        s.cue(t + 0.2, What::Dread(0.4));
        if self.would.knows {
            self.says(s, t + 0.55, "the same one");
            let e = self.flap(s, t + beats(2.0) - 0.12, 0.12, 0.0, Ease::Hit);
            s.sound(e, "arm.mill.head.bar", Spot::On(self.mine("lid.flap"), Vec3::ZERO), 0.6, 0.8);
            s.cue(e, What::Jolt(0.025));
            self.asks(s, e + 0.5, "she knows");
        } else {
            self.says(s, t + 0.55, "good evening to the ninth");
            self.flap(s, t + beats(1.9), 0.2, 10.0, Ease::Soft);
            self.asks(s, t + beats(2.3), "she does not know");
        }
        // ---- night. The hat is taken away, the wheel goes up; and in the right hand is a wire
        let t = self.b(29.2);
        self.c.looks_ahead(s, t - 0.35, 0.3);
        self.day(s, t - 0.3, 1.8, 0.10);
        let e = self.next_hat(s, t, 8, false);
        self.wheel(s, e, beats(2.4), false);
        s.go(self.id("hats"), Dof::RY, e + 0.6, 1.8, -360.0, Ease::Soft);
        self.c.free[0] = true;
        let w = super::customer::hanging(false, 0.0);
        self.c.glove(s, 0, t + 0.8, 0.7, w, Ease::Soft);
        self.rains(s, self.b(28.5), beats(if twice { 38.0 } else { 14.0 }), 0.9);
        self.asks(s, t + 0.7, "and now it is night");
        // (out of its pocket: it was on a nail in the post, and nobody has seen it take it)
        let wire = self.id("wire");
        let hip = gloves::wrist([0.215, -0.205, -0.075], [-0.10, -0.98, 0.10], [-0.97, 0.10, -0.20]);
        self.c.free[1] = false;
        self.c.glove(s, 1, t + 1.5, 0.7, hip, Ease::Soft);
        // (the wire goes on from the ends of its fingers, as they point)
        self.has_wire(s, wire, t + 1.5);
        let mut out = self.wire(s, self.b(34.0), 4.0 + self.would.holds, false);
        if self.on && self.would.holds > 1.5 { self.says(s, out - 1.3, "not yet"); }
        if twice { return self.burglar(s, out); }
        // ---- it goes, backwards, as one who has been in nobody's way
        self.wire_goes(s, wire, out + 0.1);
        self.c.stoops(s, out + 0.2, 0.6, 0.0, 0.0);
        self.c.looks_ahead(s, out + 0.4, 0.6);
        self.c.free = [true; 2];
        self.asks(s, out + 0.9, "thank you, good night");
        out = self.its_own_hat(s, out + 0.4);
        let home = CUSTOMER.into();
        out = self.walks(s, out, home, YAW);
        self.c.folds(s, out, 0.7);
        self.c.busy = out + 0.8;
        // ---- morning; nobody rings. And there on the step hangs a coat
        let coat = self.id("run.coat");
        let t = self.b(43.6).max(out - 2.4);
        self.day(s, t - 0.6, 3.2, 1.0);
        let to = 10.5;
        s.go(coat, Dof::RY, t, beats(3.0), -360.0 + to, Ease::Oil);
        s.hum_to(t, beats(3.0), "arm.on.mill.rollers", Spot::On(coat, V(0.0, 0.1, -BY[2])), [0.10, 0.25], [1.2, 1.0]);
        let c = self.id("caller");
        s.go(c, Dof::RY, t + 1.4, 1.8, 180.0, Ease::Soft);
        for (n, v) in [9.0f32, -6.0, 3.0, 0.0].into_iter().enumerate() { s.go(c, Dof::RX, t + beats(3.0) - 0.2 + 0.55 * n as f32, 0.55, v, Ease::Sway); }
        let t = t + beats(3.0);
        s.cue(t - 0.4, What::Dread(0.5));
        let sees = Spot::On(c, V(0.0, -0.35, 0.0));
        self.flap(s, t + 0.2, 0.7, 88.0, Ease::Stalk);
        if self.on { s.sees(0, t + 0.3, Some(sees)); s.lid(0, 0, t + 0.6, 0.3, Some(1.15)); s.lid(0, 1, t + 0.65, 0.3, Some(1.15)); for e in 0..2 { s.lid(0, e, t + 3.2, 0.5, None); } }
        self.keeper(s, t + 0.8, 1.4, V(1.95, 2.20, -1.90), at(V(-0.2, 1.3, -1.6)), Ease::Soft);
        self.asks(s, t - 0.4, "somebody has come");
        if self.would.opens {
            self.says(s, t + 1.6, "come in");
            let e = self.does(s, t + beats(2.0), "bolt", self.j);
            let leaf = self.id("leaf");
            s.go(leaf, Dof::RY, e - 0.9, 1.4, 58.0, Ease::Soft);
            s.sound(e - 0.8, "arm.mill.littledoor", Spot::On(leaf, V(0.4, 1.0, 0.0)), 0.5, 0.8);
            self.asks(s, t + beats(4.6), "she has opened");
            s.go(leaf, Dof::RY, t + beats(6.4), 0.9, 0.0, Ease::Soft);
            s.sound(t + beats(6.4) + 0.9, "arm.mill.latch", Spot::On(leaf, V(0.7, 1.0, 0.0)), 0.5, 1.0);
        } else {
            self.says(s, t + 1.6, "you signed");
            let e = self.flap(s, t + beats(3.4), 0.5, 0.0, Ease::Stalk);
            self.asks(s, e + 0.6, "she has not opened");
        }
        // ---- it goes on, as it came
        let u = t + beats(5.4);
        s.go(coat, Dof::RY, u, beats(3.2), -WAITS[2].1, Ease::Oil);
        s.go(c, Dof::RY, u, 1.8, 360.0, Ease::Soft);
        self.last_question(s, t + beats(6.6))
    }
    /// The wire is in its fingers from that second on, or gone again.
    fn has_wire(&self, s: &mut Score, wire: Id, t: f32) {
        let g = &self.c.g[1];
        // (it goes on from the ends of two fingers, the way they point)
        let x = Affine3A::from_translation(pinched(g));
        s.shown(wire, t - 0.30, 0.02, false);
        g.has(s, self.rig, wire, x, t - 0.1);
        s.shown(wire, t, 0.05, true);
    }
    fn wire_goes(&self, s: &mut Score, wire: Id, t: f32) {
        s.shown(wire, t + 0.9, 0.05, false);
        s.returns(self.rig, wire, t + 1.0, 0.02, Ease::Line, [0.0; 3]);
        s.shown(wire, t + 1.4, 0.05, true);
    }
    /// The light comes, and one thinks that it is over; and then it is dark again. Twice more; and before the last of them there is nothing at all for nine beats.
    fn burglar(&mut self, s: &mut Score, out: f32) -> f32 {
        let wire = self.id("wire");
        self.c.leans(s, out + 0.2, 0.7, 6.0);
        self.day(s, self.b(43.0), 1.6, 0.85);
        self.asks(s, self.b(43.6), "that was it");
        self.flap(s, self.b(43.8), 0.6, 86.0, Ease::Soft);
        self.says(s, self.b(44.8), "is it over");
        self.c.looks_ahead(s, self.b(43.2), 0.8);
        // (it has not gone away)
        self.day(s, self.b(47.4), 0.35, 0.08);
        self.flap(s, self.b(47.6), 0.25, 8.0, Ease::Soft);
        let a = if self.would.again[0] { 3.0 } else { 0.0 };
        self.wire(s, self.b(50.0), a, false);
        self.says(s, self.b(53.6), "again");
        let e = self.wire(s, self.b(56.0), 2.0 + self.would.holds.min(1.0), false);
        self.c.leans(s, e + 0.2, 0.7, 2.0);
        self.c.looks_ahead(s, e + 0.2, 0.8);
        // ---- and now nothing. The rain; a clock somewhere. Is her hand still open?
        self.keeper(s, self.b(62.0), 2.4, V(1.85, 2.10, -1.95), at(V(0.3, 1.2, -1.3)), Ease::Stalk);
        self.asks(s, self.b(60.4), "will she still");
        s.say(self.b(63.2), Voice::Watcher, "look at her hand");
        let t = self.b(66.0);
        let c = if self.would.again[1] { 3.0 } else { 0.0 };
        s.cue(t - 0.6, What::Dread(0.6));
        let e = self.wire(s, t, c, true);
        self.is_done(s, t + 0.4);
        self.wire_goes(s, wire, e + 0.1);
        self.c.stoops(s, e + 0.2, 0.6, 0.0, 0.0);
        self.c.looks_ahead(s, e + 0.3, 0.6);
        self.c.free = [true; 2];
        self.day(s, e + 0.4, 2.0, 0.72);
        self.flap(s, e + 1.0, 0.5, 10.0, Ease::Soft);
        let e = self.its_own_hat(s, e + 0.4);
        let home = CUSTOMER.into();
        let u = self.walks(s, e, home, YAW);
        self.c.folds(s, u, 0.7);
        self.c.busy = u + 0.8;
        // (round with her as soon as it is off the stage)
        crate::pulse::on_beat(e + 2.1)
    }
    /// "Whom would you not let in?" It is written down. Says when she can be taken out again.
    fn last_question(&mut self, s: &mut Score, t: f32) -> f32 {
        let t = crate::pulse::on_beat(t);
        self.keeper(s, t, 1.2, V(1.80, 2.10, -1.95), at(V(0.54, 1.42, -1.4)), Ease::Soft);
        self.asks(s, t, "whom would you not let in");
        self.flap(s, t + 0.4, 0.4, 92.0, Ease::Soft);
        if self.on { s.sees(0, t + 0.3, Some(Spot::On(self.rig.arms[self.neck.arm].tool, V(0.0, -0.3, 0.0)))); }
        self.says(s, t + beats(1.6), "whom I would not let in");
        self.is_done(s, t + beats(2.6));
        self.flap(s, t + beats(3.4), 0.4, 10.0, Ease::Soft);
        t + beats(3.8)
    }

    // ------------------------------------------------------------- in the garden

    /// The Customer turns the crank beside it from that second on, for so long; what goes round goes round with that.
    fn cranks(&mut self, s: &mut Score, t: f32, long: f32, deg: f32) {
        let b = self.id("crank");
        let was = s.now(b, Dof::RX, t);
        let n = ((deg.abs() / 40.0).ceil() as usize).max(2);
        let grip = |a: f32| {
            let p = Vec3::from(CRANK) + Quat::from_rotation_x(a.to_radians()) * V(-0.062, -0.170, 0.0);
            self.c.g[0].round(p, 0.022, V(0.0, -0.35, 0.94), V(0.0, -0.94, -0.35)).inverse()
        };
        let v: Vec<(f32, Affine3A)> = (0..=n).map(|i| { let a = was + deg * i as f32 / n as f32; (a, grip(a)) }).collect();
        self.c.free[0] = false;
        self.c.shape(s, 0, t - 0.7, 0.3, &hands::WIDE);
        self.c.reaches(s, 0, t - 0.08, 0.55, v[0].1, Ease::Soft);
        self.c.shape(s, 0, t - 0.08, 0.12, &hands::claw(0.045));
        for i in 1..=n {
            let (u, one) = (t + long * (i - 1) as f32 / n as f32, long / n as f32);
            s.go(b, Dof::RX, u, one, v[i].0, Ease::Line);
            self.c.reaches(s, 0, u + one, one, v[i].1, Ease::Line);
        }
        s.hum(t, long, "arm.on.mill.ratchet", Spot::At(CRANK.into()), 0.3, 1.1);
        s.cue(t, What::Jolt(0.0));
    }
    /// Something comes round: to so many degrees from the front, the one side below nought, the other above it.
    fn comes_by(&self, s: &mut Score, i: usize, t: f32, long: f32, deg: f32, e: Ease) -> f32 {
        let b = self.id(WAITS[i].0);
        s.hum(t, long, "arm.on.mill.rollers", Spot::On(b, V(0.0, 0.1, -BY[i])), [0.22, 0.35, 0.30][i], [1.5, 0.8, 1.1][i]);
        s.go(b, Dof::RY, t, long, -deg, e)
    }
    /// *In the garden.* A fox; nothing; something with too many legs; and then somebody's coat, running.
    fn garden(&mut self, s: &mut Score) -> f32 {
        let rig = self.rig;
        let face = at(V(0.0, 1.62, -1.2));
        let (r, hood) = (self.mine("round"), self.mine("hood"));
        let j = Job { kind: 0, ..*self.j };
        // ---- it is evening; the moon is drawn up
        self.day(s, self.b(8.0), 3.0, 0.34);
        self.keeper(s, self.b(9.2), 1.6, V(1.75, 2.30, -1.95), face, Ease::Soft);
        self.asks(s, self.b(9.4), "it is evening");
        let (m, w) = (self.id("moon"), self.id("moon.wire"));
        s.go(m, Dof::Y, self.b(9.6), beats(3.0), 0.0, Ease::Oil);
        s.go(w, Dof::Long, self.b(9.6), beats(3.0), 0.0, Ease::Oil);
        s.hum(self.b(9.6), beats(3.0), "arm.on.mill.winch", Spot::On(m, Vec3::ZERO), 0.30, 1.6);
        // (the Customer goes to its crank)
        let e = self.walks(s, self.b(7.6), V(2.82, 0.0, -1.68), 180.0);
        self.c.looks(s, e, 0.8, face, 0.0);
        // ---- a fox. She sees it, and lets them sleep
        self.cranks(s, self.b(11.6), beats(2.8), 340.0);
        self.comes_by(s, 0, self.b(11.6), beats(2.8), 14.0, Ease::Soft);
        let sees = |i: usize| Spot::On(rig.bone(WAITS[i].0), V(0.0, 0.5, -BY[i]));
        let look = |s: &mut Score, t: f32, deg: f32| { s.go(r, Dof::RY, t, 0.5, deg, Ease::Snap); };
        if self.on { s.sees(0, self.b(13.0), Some(sees(0))); }
        look(s, self.b(13.2), -30.0);
        s.go(hood, Dof::RX, self.b(13.2), 0.4, 22.0, Ease::Snap);
        look(s, self.b(14.2), -14.0);
        self.says(s, self.b(14.6), "a fox");
        self.cranks(s, self.b(15.6), beats(1.6), 150.0);
        self.comes_by(s, 0, self.b(15.6), beats(1.6), -78.0, Ease::In);
        look(s, self.b(16.0), 40.0);
        s.go(hood, Dof::RX, self.b(17.0), 0.7, 3.0, Ease::Soft);
        // ---- nothing. That is the hardest: one hears one's own bell
        if self.on { s.sees(0, self.b(17.6), None); }
        s.go(r, Dof::RY, self.b(18.0), beats(2.6), -58.0, Ease::Sway);
        s.go(r, Dof::RY, self.b(20.8), beats(1.8), 10.0, Ease::Sway);
        self.says(s, self.b(19.2), "nothing");
        self.asks(s, self.b(21.6), "was that nothing");
        // ---- something with too many legs, from the one side or the other
        let x = if self.would.left { -1.0 } else { 1.0 };
        let from = self.waits(WAITS[1].0);
        self.cranks(s, self.b(22.4), beats(4.4), 420.0);
        self.comes_by(s, 1, self.b(22.4), beats(4.4), x * 36.0, Ease::Oil);
        let steps = |s: &mut Score, t: f32, long: f32| { let n = (long / 0.34) as usize; for i in 0..n { for g in 0..4 { let up = if (i + g) % 2 == 0 { 19.0 } else { -15.0 }; s.go(rig.bone(&format!("legs{g}")), Dof::RZ, t + 0.34 * i as f32 + 0.02 * g as f32, 0.32, up, Ease::Sway); } s.sound(t + 0.34 * i as f32, "arm.mill.finger", sees(1), 0.3, 0.6 + 0.05 * (i % 3) as f32); } };
        steps(s, self.b(22.4), beats(4.4));
        s.cue(self.b(25.0), What::Dread(0.6));
        // ---- from which side?
        let says = if self.would.right { x } else { -x };
        let t = self.b(27.0);
        look(s, t - 0.22, says * -34.0);
        s.go(hood, Dof::RX, t - 0.2, 0.25, 40.0, Ease::Snap);
        s.sound(t, "arm.mill.joint", Spot::On(hood, Vec3::ZERO), 0.6, 0.8);
        s.cue(t, What::Jolt(0.02));
        self.says(s, t, if says < 0.0 { "from the left" } else { "from the right" });
        if self.on { s.sees(0, t, Some(if self.would.right { sees(1) } else { Spot::At(at(V(-x * 1.4, 0.9, -1.8))) })); for e in 0..2 { s.lid(0, e, t - 0.2, 0.15, Some(1.25)); s.lid(0, e, t + 2.2, 0.5, None); } }
        self.keeper(s, t + 1.6, 1.0, V(1.90, 2.30, -1.90), at(V(x * 1.0, 0.8, -1.7)), Ease::Soft);
        self.asks(s, t + 1.5, if self.would.right { "that is right" } else { "that is wrong" });
        look(s, t + 1.8, x * -30.0);
        // ---- and she rings, for as long as it stands there
        let d = Job { kind: 0, ..j };
        self.bell(s, self.b(29.6), x * -30.0, &d);
        self.bell(s, self.b(34.4), x * -26.0, &d);
        if s.dice.chance(0.6) { s.say(self.b(36.0), Voice::Watcher, "it is only iron"); }
        self.cranks(s, self.b(38.4), beats(3.0), -420.0);
        self.comes_by(s, 1, self.b(38.4), beats(3.0), from, Ease::Soft);
        steps(s, self.b(38.4), beats(3.0));
        for g in 0..4 { s.go(rig.bone(&format!("legs{g}")), Dof::RZ, self.b(41.6), 0.3, 0.0, Ease::Soft); }
        if self.on { s.sees(0, self.b(40.4), None); }
        look(s, self.b(40.0), 0.0);
        s.go(hood, Dof::RX, self.b(40.4), 0.8, 6.0, Ease::Soft);
        // (the fox goes home: it has seen it too)
        self.comes_by(s, 0, self.b(41.6), beats(2.8), WAITS[0].1, Ease::Soft);
        // ---- a coat goes by, as fast as somebody can run. She knows it
        let t = self.b(48.0);
        let (coat, c) = (self.id("run.coat"), self.id("caller"));
        self.cranks(s, t - beats(1.7), beats(2.6), 520.0);
        // (round by the fire's side: from there it goes on through nought)
        s.go(coat, Dof::RY, t - beats(1.7), beats(3.4), -360.0 - 74.0, Ease::Soft);
        s.go(c, Dof::RY, t - beats(1.5), 0.5, 40.0, Ease::Soft);
        s.go(c, Dof::RZ, t - beats(1.5), 0.6, -15.0, Ease::Soft);
        for i in 0..8 { s.sound(t - beats(1.0) + 0.27 * i as f32, "arm.mill.sole", Spot::On(coat, V(0.0, 0.1, -BY[2])), 0.45, 0.95 + 0.06 * (i % 2) as f32); s.go(c, Dof::Y, t - beats(1.0) + 0.27 * i as f32, 0.13, 0.035, Ease::Out); s.go(c, Dof::Y, t - beats(1.0) + 0.27 * i as f32 + 0.13, 0.13, 0.0, Ease::In); }
        s.cue(t - 0.2, What::Dread(0.5));
        look(s, t - 0.9, 36.0);
        s.go(hood, Dof::RX, t - 0.9, 0.4, 32.0, Ease::Snap);
        if self.on { s.sees(0, t - 0.9, Some(Spot::On(c, V(0.0, -0.3, 0.0)))); }
        s.go(r, Dof::RY, t - 0.3, 1.5, -40.0, Ease::Soft);
        if self.would.tells {
            self.bell(s, t + beats(1.4), -40.0, &d);
            self.says(s, t + beats(1.2), "somebody runs");
        } else {
            // (her fist opens, and the rope hangs there)
            let i = self.arms[0].0;
            let b = self.mine("bent.0");
            let was = s.now(b, Dof::Z, t);
            s.go(b, Dof::Z, t + 0.3, 0.5, 0.18, Ease::Soft);
            s.bends(Limb::Thing(i), crate::body::FINGERS, t + 0.3, 0.5, Some(18.0), Ease::Soft);
            s.bends(Limb::Thing(i), crate::body::THUMB, t + 0.3, 0.5, Some(13.0), Ease::Soft);
            s.go(b, Dof::Z, t + beats(4.0), 0.7, was, Ease::Soft);
            s.bends(Limb::Thing(i), crate::body::FINGERS, t + beats(4.0), 0.7, Some(was * 100.0), Ease::Soft);
            s.bends(Limb::Thing(i), crate::body::THUMB, t + beats(4.0), 0.7, Some(was * 72.0), Ease::Soft);
            self.says(s, t + beats(1.8), "i saw nobody");
        }
        self.keeper(s, t + beats(2.8), 1.2, V(1.75, 2.20, -1.95), face, Ease::Soft);
        self.asks(s, t + beats(2.8), "who was that");
        self.is_done(s, t + beats(4.0));
        // ---- morning. Somebody has to tell her
        self.day(s, self.b(53.4), 3.2, 0.95);
        s.go(m, Dof::Y, self.b(53.6), beats(2.6), -MOON, Ease::Oil);
        s.go(w, Dof::Long, self.b(53.6), beats(2.6), MOON / MOON_WIRE, Ease::Oil);
        self.asks(s, self.b(54.6), "it is morning");
        self.says(s, self.b(55.8), "is it");
        s.go(hood, Dof::RX, self.b(55.0), 1.2, 3.0, Ease::Soft);
        s.go(r, Dof::RY, self.b(55.4), 1.6, 0.0, Ease::Soft);
        if self.on { s.sees(0, self.b(55.0), None); }
        // (what has gone by goes back to where it waits, while nobody looks)
        self.cranks(s, self.b(53.0), beats(2.8), -300.0);
        s.go(coat, Dof::RY, self.b(53.0), beats(4.2), -WAITS[2].1, Ease::Oil);
        for (d, u) in [(Dof::RY, 0.9f32), (Dof::RZ, 0.9)] { s.go(c, d, t + beats(1.4), u, 0.0, Ease::Soft); }
        self.c.free[0] = true;
        let home = CUSTOMER.into();
        let u = self.walks(s, self.b(56.4), home, YAW);
        self.c.busy = u;
        self.b(57.2)
    }
    /// Five pulls, and the last too hard: her round stands still towards that side.
    fn bell(&self, s: &mut Score, t: f32, deg: f32, j: &Job) -> f32 {
        let r = self.mine("round");
        let e = self.does(s, t, "rings", j);
        // (she of the parts turns it where the dice say; here one knows where it is)
        s.go(r, Dof::RY, t, 0.05, deg, Ease::Line);
        e
    }

    // ------------------------------------------------------------- at the bench

    /// *At the bench.* Four things, one after another; and then she makes a box, which is taken apart again.
    fn bench(&mut self, s: &mut Score, t: f32) -> f32 {
        let rig = self.rig;
        let foot = at(ROOMS[2].2.into());
        let face = foot + V(0.0, 1.25, 0.0);
        let dish = self.id("dish");
        let g = self.c.g[0];
        // ---- it takes the dish on its left hand, as somebody does who waits at table, and comes with it
        let u = self.b(3.0);
        let home = self.c.at;
        let low = Vec3::from(DISH);
        let e = self.walks(s, u, home + V(0.02, 0.0, -0.06), -62.0);
        self.c.looks(s, e - 0.4, 0.6, low, 0.0);
        self.c.free[0] = false;
        self.c.shape(s, 0, e, 0.4, &hands::FLAT);
        // (its hand flat under the middle of it, the fingers the way it looks)
        let lies = g.under(V(0.0, 0.002, 0.0), Quat::from_rotation_y(-62f32.to_radians()) * Vec3::NEG_Z, Vec3::Y);
        let stood = Affine3A::from_translation(DISH.into());
        self.c.brings(s, 0, e + 0.8, 0.8, lies, Affine3A::from_translation(V(0.0, -0.10, 0.0)) * stood, Ease::Soft);
        self.c.brings(s, 0, e + 1.2, 0.35, lies, stood, Ease::Soft);
        for i in 0..4 { s.rides(rig, self.id(&format!("offer{i}")), 0.0, 0.0, Spot::On(dish, on_dish(i)), Quat::from_rotation_y((-90.0 * i as f32).to_radians()), Ease::Line, [0.0; 3]); }
        g.has(s, rig, dish, lies, e + 1.25);
        s.sound(e + 1.25, "arm.mill.take", Spot::On(dish, Vec3::ZERO), 0.35, 1.5);
        let held = gloves::wrist([-0.150, -0.090, -0.250], [0.42, 0.0, -0.91], [0.0, 1.0, 0.0]);
        self.c.glove(s, 0, e + 2.0, 0.7, held, Ease::Soft);
        self.c.looks_ahead(s, e + 1.6, 0.6);
        // (it does not set foot on it before it stands)
        // (to one side, or nobody would see her for its back)
        let stand = foot + V(0.40, 0.0, -0.80);
        let go = (t - 1.55).max(e + 2.1);
        let e = self.walks(s, go, stand, 180.0);
        self.c.looks(s, e, 0.6, face, 0.0);
        self.keeper(s, t + 0.6, 1.6, V(1.75, 2.25, -1.95), foot + V(0.0, 1.0, -0.2), Ease::Soft);
        self.asks(s, t + 0.3, "what would you make of it");
        // ---- good wood, bad wood, a cup, a pair of handcuffs
        let first = crate::pulse::on_beat((e + 0.9).max(self.b(14.0)));
        let one = ((self.b(24.4) - first) / 3.0).max(3.45);
        let before = foot + fixture::before_her();
        let gr = self.c.g[1];
        let spots = [0.030f32, 0.030, 0.016, 0.012];
        let abouts = [["good wood", "that is good"], ["bad wood", "not with that"], ["a cup", "it has a crack"], ["handcuffs", "i do not hold those"]];
        self.c.free[1] = false;
        // (what lies on the board of all that when she has done with it, and how a glove had each)
        let mut gathers: Vec<(usize, Vec3, Affine3A)> = vec![];
        for i in 0..4 {
            let t = if i == 3 { self.b(24.4).max(first + one * 3.0) } else { first + one * i as f32 };
            let b = self.id(&format!("offer{i}"));
            let board = before + V(0.0, spots[i], 0.0);
            let has = Affine3A::from_translation(V(0.0, -0.004, 0.0));
            // (off the dish, which it holds before it)
            let on = self.c.trunk() * self.c.wrists[0] * lies * Affine3A::from_translation(on_dish(i));
            let on: Vec3 = on.translation.into();
            let pick = self.over(on, 180.0);
            self.c.shape(s, 1, t - 1.6, 0.3, &hands::pinch(0.075));
            self.c.reaches(s, 1, t - 0.90, 0.55, Affine3A::from_translation(V(0.0, 0.07, 0.0)) * pick, Ease::Soft);
            self.c.reaches(s, 1, t - 0.70, 0.18, pick, Ease::Soft);
            self.c.shape(s, 1, t - 0.72, 0.10, &hands::pinch(0.040));
            let q = Quat::from_rotation_y((-90.0 * i as f32).to_radians());
            let x = pick.inverse() * Affine3A::from_rotation_translation(self.c.trunk().to_scale_rotation_translation().1 * (self.c.wrists[0] * lies).to_scale_rotation_translation().1 * q, on) * has;
            gr.has(s, rig, b, x, t - 0.62);
            let lay = self.over(board, 180.0);
            self.c.reaches(s, 1, t - 0.12, 0.46, Affine3A::from_translation(V(0.0, 0.05, 0.0)) * lay, Ease::Soft);
            self.c.reaches(s, 1, t, 0.12, lay, Ease::Soft);
            // ---- it lies before her
            let mut at_it = lay * x;
            at_it.translation = board.into();
            let (_, turn, p) = at_it.to_scale_rotation_translation();
            s.rides(rig, b, t + 0.02, 0.05, Spot::At(p), turn, Ease::Line, [0.0; 3]);
            s.sound(t + 0.02, if i == 3 { "arm.mill.chain" } else { "arm.mill.set" }, Spot::At(board), 0.4, [1.2, 1.0, 1.6, 1.4][i]);
            self.c.shape(s, 1, t + 0.05, 0.12, &hands::pinch(0.080));
            self.c.reaches(s, 1, t + 0.45, 0.34, Affine3A::from_translation(V(0.10, 0.10, -0.30)) * lay, Ease::Soft);
            self.asks(s, t - 0.5, abouts[i][0]);
            if self.on { s.sees(0, t - 0.2, Some(Spot::At(board))); }
            let limbs = self.limbs();
            let aside = fixture::aside_of_her(i) + V(0.0, spots[i], 0.0);
            let tried = fixture::Tried { b, high: spots[i], turn, to: aside };
            let j = self.j;
            let does = |s: &mut Score, t: f32, id: &str| fixture::does(s, rig, Kind::Bench, "bench.", 3, j, limbs, Some(tried), t, id);
            if i < 3 {
                if self.on { does(s, t + 0.30, "weighs"); gathers.push((i, foot + aside, x)); } else { gathers.push((i, board, x)); }
                self.says(s, t + 1.6, abouts[i][1]);
                continue;
            }
            // ---- she looks at them. And at 27 they go over the edge, or stay where they are
            let m = self.b(27.0);
            if self.would.pushes || !self.on {
                if !self.on { gathers.push((i, board, x)); continue; }
                does(s, m - 1.30, "pushes");
                self.says(s, m - 0.6, abouts[3][1]);
                s.sound(m + 0.40, "arm.mill.chain", Spot::At(foot + fixture::falls_to()), 0.8, 1.7);
                s.cue(m, What::Dread(0.3));
                self.asks(s, m + 1.2, "back over the edge");
                // ---- it goes down on its knees and picks them up, though nobody has asked it to
                let p = foot + fixture::falls_to() + V(0.0, 0.012, 0.0);
                self.c.looks(s, m + 0.6, 0.5, p, 0.0);
                // (the dish stays level, whatever it does)
                let level = self.c.trunk() * self.c.wrists[0] * lies;
                let e = self.c.stoops(s, m + 1.3, 0.9, 0.46, 47.0);
                self.c.brings(s, 0, e, 0.9, lies, Affine3A::from_translation(V(0.10, -0.34, 0.10)) * level, Ease::Soft);
                let down = self.over(p, 180.0);
                self.c.shape(s, 1, e - 0.6, 0.3, &hands::pinch(0.080));
                self.c.reaches(s, 1, e + 0.35, 0.8, down, Ease::Soft);
                self.c.shape(s, 1, e + 0.33, 0.12, &hands::pinch(0.036));
                gr.has(s, rig, b, x, e + 0.45);
                s.sound(e + 0.45, "arm.mill.chain", Spot::At(p), 0.35, 1.3);
                self.c.stoops(s, e + 0.5, 0.8, 0.0, 0.0);
                self.c.brings(s, 0, e + 1.3, 0.8, lies, level, Ease::Soft);
                self.c.reaches(s, 1, e + 1.40, 0.8, Affine3A::from_translation(V(0.0, 0.05, 0.0)) * pick, Ease::Soft);
                self.c.reaches(s, 1, e + 1.55, 0.15, pick, Ease::Soft);
                s.rides(rig, b, e + 1.58, 0.05, Spot::On(dish, on_dish(i)), q, Ease::Line, [0.0; 3]);
                self.c.shape(s, 1, e + 1.6, 0.10, &hands::pinch(0.075));
                self.c.looks(s, e + 1.2, 0.6, face, 0.0);
            } else {
                does(s, m - 0.9, "leaves it");
                self.says(s, m, "are those for me");
                s.cue(m, What::Dread(0.6));
                self.asks(s, m + 1.6, "she has kept them");
                let back = m + 3.0;
                self.c.reaches(s, 1, back, 0.5, lay, Ease::Soft);
                self.c.shape(s, 1, back, 0.10, &hands::pinch(0.036));
                gr.has(s, rig, b, x, back + 0.1);
                self.c.reaches(s, 1, back + 0.7, 0.5, pick, Ease::Soft);
                s.rides(rig, b, back + 0.72, 0.05, Spot::On(dish, on_dish(i)), q, Ease::Line, [0.0; 3]);
                self.c.shape(s, 1, back + 0.73, 0.10, &hands::pinch(0.075));
            }
            self.is_done(s, m + 0.5);
        }
        if !self.on {
            // (nobody in it pushes anything away: it takes them back itself)
            s.sound(self.b(27.0), "arm.mill.chain", Spot::At(foot + fixture::before_her()), 0.5, 1.4);
            self.is_done(s, self.b(27.5));
        }
        // ---- "Make something." And meanwhile it gathers up what lies there
        let u = self.walks(s, self.b(31.6).max(self.c.h[1].t), foot + V(0.50, 0.0, -0.65), 180.0).max(self.b(32.2));
        self.c.leans(s, u, 0.7, 20.0);
        for (n, (i, p, x)) in gathers.into_iter().enumerate() {
            let t = u + 0.9 + 1.75 * n as f32;
            let b = self.id(&format!("offer{i}"));
            let q = Quat::from_rotation_y((-90.0 * i as f32).to_radians());
            let on: Vec3 = (self.c.trunk() * self.c.wrists[0] * lies * Affine3A::from_translation(on_dish(i))).translation.into();
            let (there, back) = (self.over(p, 180.0), self.over(on, 180.0));
            let up = Affine3A::from_translation(V(0.0, 0.07, 0.0));
            self.c.shape(s, 1, t - 0.6, 0.3, &hands::pinch(0.075));
            self.c.reaches(s, 1, t - 0.12, 0.5, up * there, Ease::Soft);
            self.c.reaches(s, 1, t, 0.12, there, Ease::Soft);
            self.c.shape(s, 1, t - 0.02, 0.10, &hands::pinch(0.036));
            gr.has(s, rig, b, x, t + 0.05);
            self.c.reaches(s, 1, t + 0.62, 0.5, up * back, Ease::Soft);
            self.c.reaches(s, 1, t + 0.74, 0.12, back, Ease::Soft);
            s.rides(rig, b, t + 0.76, 0.05, Spot::On(dish, on_dish(i)), q, Ease::Line, [0.0; 3]);
            s.sound(t + 0.78, "arm.mill.set", Spot::On(dish, Vec3::ZERO), 0.25, 1.7);
            self.c.shape(s, 1, t + 0.78, 0.10, &hands::pinch(0.075));
        }
        self.c.free[1] = true;
        let w = super::customer::hanging(true, 0.0);
        let u = self.c.h[1].t + 0.2;
        self.c.leans(s, u, 0.7, 0.0);
        self.c.glove(s, 1, u + 0.7, 0.7, w, Ease::Soft);
        self.c.looks(s, u + 0.6, 0.6, face, 0.0);
        self.asks(s, self.b(31.6), "make something");
        let boards: Vec<(Id, Affine3A, Affine3A)> = (0..BOARDS).map(|i| (self.id(&format!("board{i}")), racked(i), boxed(i))).collect();
        let e = if self.on { fixture::builds(s, rig, "bench.", 3, self.j, self.limbs(), self.b(32.6), beats(2.4), &boards) } else { self.b(40.0) };
        let e = crate::pulse::on_beat(e + 0.3);
        self.says(s, self.b(36.0), "hold it the other way");
        self.says(s, e, "that is a box");
        // ---- one knock, and it is five boards again; and they are put back, for whoever comes next
        if self.on {
            let t = e + beats(2.0);
            self.walks(s, e - beats(0.6), foot + V(-0.06, 0.0, -0.80), 180.0);
            self.asks(s, t - beats(0.8), "it is needed again");
            let c = foot + Vec3::from(boxed(0).translation) + V(0.0, 0.18, -0.06);
            self.c.free[1] = false;
            self.c.shape(s, 1, t - 0.9, 0.3, &hands::FIST);
            self.c.reaches(s, 1, t - 0.12, 0.7, self.over(c + V(0.0, 0.11, -0.05), 180.0), Ease::Soft);
            self.c.reaches(s, 1, t, 0.10, self.over(c + V(0.0, 0.045, -0.05), 180.0), Ease::Hit);
            s.sound(t, "arm.mill.knock", Spot::At(c), 0.8, 0.9);
            s.cue(t, What::Jolt(0.02));
            for i in 1..BOARDS {
                // (each falls outwards, flat)
                let x = boxed(i);
                let p: Vec3 = x.translation.into();
                let mid: Vec3 = boxed(0).translation.into();
                let out = (p - mid).with_y(0.0);
                let q = Quat::from_axis_angle(Vec3::Y.cross(out.normalize()), FRAC_PI_2) * x.to_scale_rotation_translation().1;
                let b = boards[i].0;
                let foot_ = rig.bone("bench.foot");
                s.rides(rig, b, t + 0.02, 0.34, Spot::On(foot_, mid + out + out.normalize() * 0.082 + V(0.0, 0.010 + 0.002 * i as f32, 0.0)), q, Ease::Drop, [0.0; 3]);
                s.sound(t + 0.34 + 0.03 * i as f32, "arm.mill.knock", Spot::At(foot + p), 0.45, 1.0 + 0.08 * i as f32);
            }
            if self.on { s.sees(0, t, Some(Spot::At(foot + V(-0.27, 0.9, -0.15)))); s.sees(0, t + 2.0, None); }
            self.says(s, t + 0.8, "every one of them");
            if s.dice.chance(0.6) { s.say(t + 3.2, Voice::Watcher, "they fell apart"); }
            // (in one sweep they go back into the rack: five times the same)
            let foot_ = rig.bone("bench.foot");
            for i in 0..BOARDS {
                let u = t + 1.0 + 0.62 * i as f32;
                let k = BOARDS - 1 - i;
                let (_, q, p) = racked(k).to_scale_rotation_translation();
                let from = if k == 0 { Vec3::from(boxed(0).translation) } else { let x = Vec3::from(boxed(k).translation); let mid = Vec3::from(boxed(0).translation); let out = (x - mid).with_y(0.0); mid + out + out.normalize() * 0.082 };
                self.c.shape(s, 1, u - 0.2, 0.12, &hands::pinch(0.060));
                self.c.reaches(s, 1, u, 0.24, self.over(foot + from + V(0.0, 0.02, -0.05), 180.0), Ease::Soft);
                self.c.shape(s, 1, u - 0.02, 0.06, &hands::pinch(0.018));
                self.c.reaches(s, 1, u + 0.36, 0.34, self.over(foot + p + V(0.0, 0.075, 0.0), 180.0), Ease::Soft);
                s.rides(rig, boards[k].0, u + 0.02, 0.34, Spot::On(foot_, p), q, Ease::Soft, [0.0, 0.10, 0.0]);
                s.sound(u + 0.36, "arm.mill.set", Spot::At(foot + p), 0.3, 1.3 + 0.05 * i as f32);
            }
            let e = t + 1.0 + 0.62 * BOARDS as f32 + 0.1;
            self.c.free[1] = true;
            let w = super::customer::hanging(true, 0.0);
            self.c.glove(s, 1, e + 0.6, 0.5, w, Ease::Soft);
            self.leaves_dish(s, e, lies);
            return crate::pulse::on_beat(e + 1.3);
        }
        self.leaves_dish(s, e, lies);
        crate::pulse::on_beat(e + 1.6)
    }
    /// It goes back to its place, and sets the dish down where it stood.
    fn leaves_dish(&mut self, s: &mut Score, t: f32, lies: Affine3A) {
        let rig = self.rig;
        let dish = self.id("dish");
        let e = self.walks(s, t, Vec3::from(CUSTOMER) + V(0.02, 0.0, -0.06), -62.0);
        let q = Affine3A::from_translation(DISH.into());
        self.c.brings(s, 0, e + 0.9, 0.8, lies, Affine3A::from_translation(V(0.0, 0.05, 0.0)) * q, Ease::Soft);
        self.c.brings(s, 0, e + 1.2, 0.28, lies, q, Ease::Soft);
        s.returns(rig, dish, e + 1.2, 0.06, Ease::Line, [0.0; 3]);
        s.sound(e + 1.22, "arm.mill.set", Spot::At(DISH.into()), 0.3, 1.5);
        self.c.brings(s, 0, e + 1.7, 0.4, lies, Affine3A::from_translation(V(0.0, -0.12, 0.0)) * q, Ease::Soft);
        self.c.free[0] = true;
        self.c.busy = e + 1.8;
    }

    // ------------------------------------------------------------- on the shelf

    /// *On the shelf.* She reads; somebody turns her down; up again; and then there is a name in it that she knows.
    fn shelf(&mut self, s: &mut Score) -> f32 {
        let foot = at(ROOMS[3].2.into());
        let face = foot + V(0.10, 0.30, -0.20);
        let sheet = self.id("sheet");
        // ---- the Customer comes, and lays a sheet before her. (It stands to one side: nobody who looks on is to have its back before them)
        let e = self.walks(s, self.b(8.0), (foot + V(-0.48, 0.0, -0.66)).with_y(0.0), 180.0);
        self.c.looks(s, e, 0.6, face, 0.0);
        self.keeper(s, self.b(9.6), 1.6, V(1.75, 2.30, -1.95), face, Ease::Soft);
        self.asks(s, self.b(9.8), "read that");
        let t = self.b(12.0);
        self.lays_sheet(s, sheet, t);
        let (from, long) = (s.dice.below(5) as f32, s.dice.int(40, 47) as f32);
        self.clock(s, self.b(8.6 + from), long);
        // ---- she reads, line by line
        self.does(s, self.b(12.8), "news", self.j);
        if self.on { s.sees(0, self.b(13.4), Some(Spot::At(foot + V(0.10, 0.0, -0.27)))); }
        // ---- somebody turns her down. Her own hand is on the knob: a glove is laid over that
        let m = self.b(27.0);
        let knob = foot + V(-0.425, 0.205, -0.115);
        let grip = |deg: f32| {
            let q = Quat::from_rotation_x(deg.to_radians());
            Affine3A::from_translation(knob) * Affine3A::from_quat(q) * gloves::wrist([-0.050, 0.060, -0.150], [0.22, -0.30, 0.93], [0.95, -0.12, -0.26])
        };
        let turn = |c: &mut Shows, s: &mut Score, t: f32, d: f32| {
            c.c.free[1] = false;
            c.c.shape(s, 1, t - 1.3, 0.3, &hands::claw(0.085));
            c.c.looks(s, t - 1.2, 0.5, knob, 6.0);
            c.c.leans(s, t - 1.3, 0.7, 8.0);
            c.c.reaches(s, 1, t - 0.45, 0.8, Affine3A::from_translation(V(-0.05, 0.02, -0.08)) * grip(0.0), Ease::Soft);
            c.c.reaches(s, 1, t - 0.15, 0.26, grip(0.0), Ease::Stalk);
            c.c.shape(s, 1, t - 0.17, 0.12, &hands::claw(0.062));
            let k = c.mine("knob");
            let was = s.now(k, Dof::RX, t);
            s.go(k, Dof::RX, t, 0.55, was + 62.0 * d, Ease::Soft);
            // (hers goes with it: she has no choice)
            let (i, b) = (c.arms[0].0, c.mine("bent.0"));
            let r = s.now(b, Dof::Y, t);
            s.go(b, Dof::Y, t, 0.55, r + 0.26 * d, Ease::Soft);
            s.bends(Limb::Thing(i), crate::body::WRIST, t, 0.55, Some((r + 0.26 * d) * 100.0), Ease::Soft);
            c.c.reaches(s, 1, t + 0.55, 0.55, grip(34.0 * d), Ease::Soft);
            s.sound(t, "arm.mill.switch", Spot::At(knob), 0.4, 1.1);
            for n in 0..s.dice.int(2, 4) { s.sound(t + 0.15 + 0.13 * n as f32, "arm.mill.index", Spot::At(knob), 0.25, 1.0 + 0.1 * n as f32 * d); }
            c.c.shape(s, 1, t + 0.75, 0.2, &hands::claw(0.095));
            c.c.reaches(s, 1, t + 1.3, 0.5, Affine3A::from_translation(V(-0.12, 0.04, -0.22)) * grip(0.0), Ease::Soft);
            c.c.leans(s, t + 0.9, 0.7, 0.0);
            c.c.looks(s, t + 1.0, 0.6, face, 0.0);
            c.c.free[1] = true;
            let w = super::customer::hanging(true, 0.0);
            c.c.glove(s, 1, t + 2.0, 0.7, w, Ease::Soft);
        };
        turn(self, s, m, -1.0);
        s.cue(m, What::Dread(0.35));
        self.asks(s, m + 1.4, "a little less");
        if self.on {
            s.sees(0, m - 0.6, Some(Spot::At(knob)));
            s.sees(0, m + 1.0, Some(Spot::On(self.id("cust.head"), V(0.0, 0.17, 0.0))));
            // ---- without a sound. Do her lips go on?
            if self.would.goes_on {
                let mut u = m + 0.7;
                while u < self.b(35.8) { let l = s.dice.range(0.09, 0.17); let v = s.dice.range(0.12, 0.42); s.lips(0, u, l, Some(v)); s.lips(0, u + l, 0.08, Some(0.03)); u += l + 0.08 + if s.dice.chance(0.16) { s.dice.range(0.3, 0.6) } else { 0.0 }; }
                self.asks(s, self.b(31.0), "her lips go on");
                if s.dice.chance(0.6) { s.say(self.b(33.4), Voice::Watcher, "she goes on"); }
            } else {
                s.lips(0, m + 0.4, 0.4, Some(0.0));
                self.asks(s, self.b(31.0), "she has stopped");
            }
        }
        // ---- up again: and one hears where she has got to
        let u = self.b(36.0);
        turn(self, s, u, 1.0);
        self.says(s, u + 0.5, if self.would.goes_on { "in the middle of it" } else { "where was i" });
        if self.on { s.lips(0, u + 0.4, 0.2, None); s.sees(0, u, None); }
        self.does(s, self.b(38.6), "hums", self.j);
        // (it listens: its smooth face goes to one side, and it does not beat time)
        self.c.looks(s, self.b(39.6), 1.4, face, 13.0);
        self.takes_sheet(s, sheet, self.b(44.2));
        self.c.looks(s, self.b(45.4), 0.8, face, 0.0);
        // ---- another sheet; and a name is on it
        let t = self.b(48.0);
        self.lays_sheet(s, sheet, t);
        self.asks(s, t - 0.9, "and that one");
        if self.on { s.sees(0, t + 0.4, Some(Spot::At(foot + V(0.10, 0.0, -0.27)))); }
        self.says(s, t + beats(0.8), "on the line tonight");
        let n = t + beats(2.6);
        s.cue(n - 0.3, What::Dread(0.5));
        if self.on { for e in 0..2 { s.lid(0, e, n - 0.4, 0.25, Some(1.2)); s.lid(0, e, n + 1.8, 0.6, None); } s.lips(0, n - 0.4, 0.2, Some(0.25)); s.lips(0, n + 0.3, 0.3, None); }
        self.says(s, n + 0.3, if self.would.reads { "that name" } else { "one i leave out" });
        self.asks(s, n + beats(1.6), if self.would.reads { "she has read it" } else { "she has left one out" });
        self.is_done(s, n + beats(1.2));
        self.takes_sheet(s, sheet, n + beats(2.2));
        let e = n + beats(2.2) + 0.9;
        let home = CUSTOMER.into();
        let u = self.walks(s, e, home, YAW);
        self.c.busy = u;
        crate::pulse::on_beat(e + 1.6)
    }
    /// A clock over the wallpaper, one beat to the swing: it is what one hears when nothing else is to be heard.
    fn clock(&self, s: &mut Score, t: f32, n: f32) {
        let c = Spot::At(at(V(-0.62, 1.86, -1.0)));
        let t = crate::pulse::on_beat(t);
        for i in 0..n as usize { s.sound(t + beats(i as f32), "arm.mill.index", c, 0.16, if i % 2 == 0 { 0.8 } else { 0.95 }); }
    }
    /// It has a sheet in its left hand, and stands it before her. (It comes from behind its back, as a card does in a trick.)
    fn lays_sheet(&mut self, s: &mut Score, sheet: Id, t: f32) {
        let rig = self.rig;
        let there = made_at_front(rig, sheet, front(3));
        let g = self.c.g[0];
        let has = by_its_edge(&g);
        self.c.free[0] = false;
        let back = gloves::wrist([-0.20, -0.30, 0.12], [0.55, -0.70, 0.40], [0.40, 0.65, 0.60]);
        self.c.glove(s, 0, t - 1.5, 0.7, back, Ease::Soft);
        self.c.shape(s, 0, t - 1.7, 0.2, &hands::pinch(0.010));
        let lies = has.inverse();
        s.shown(sheet, t - 1.55, 0.01, false);
        g.has(s, rig, sheet, lies, t - 1.5);
        s.shown(sheet, t - 1.4, 0.05, true);
        s.sound(t - 1.2, "arm.mill.head.leaf", Spot::On(sheet, Vec3::ZERO), 0.35, 1.2);
        self.c.reaches(s, 0, t - 0.25, 1.0, Affine3A::from_translation(V(0.0, 0.05, -0.10)) * there * has, Ease::Soft);
        self.c.reaches(s, 0, t, 0.22, there * has, Ease::Soft);
        s.returns(rig, sheet, t, 0.05, Ease::Line, [0.0; 3]);
        s.sound(t, "arm.mill.sheet", Spot::On(sheet, Vec3::ZERO), 0.35, 1.3);
        self.c.shape(s, 0, t + 0.04, 0.12, &hands::pinch(0.030));
        self.c.reaches(s, 0, t + 0.40, 0.32, Affine3A::from_translation(V(0.0, 0.03, -0.18)) * there * has, Ease::Soft);
        self.c.free[0] = true;
        let w = super::customer::hanging(false, 0.0);
        self.c.glove(s, 0, t + 1.1, 0.7, w, Ease::Soft);
    }
    /// And takes it away again, behind its back.
    fn takes_sheet(&mut self, s: &mut Score, sheet: Id, t: f32) {
        let rig = self.rig;
        let there = made_at_front(rig, sheet, front(3));
        let has = by_its_edge(&self.c.g[0]);
        self.c.free[0] = false;
        self.c.shape(s, 0, t - 0.6, 0.2, &hands::pinch(0.030));
        self.c.reaches(s, 0, t - 0.05, 0.7, there * has, Ease::Soft);
        self.c.shape(s, 0, t - 0.06, 0.08, &hands::pinch(0.010));
        self.c.g[0].has(s, rig, sheet, has.inverse(), t + 0.02);
        let back = gloves::wrist([-0.20, -0.30, 0.12], [0.55, -0.70, 0.40], [0.40, 0.65, 0.60]);
        self.c.glove(s, 0, t + 0.85, 0.7, back, Ease::Soft);
        s.shown(sheet, t + 0.86, 0.05, false);
        self.c.free[0] = true;
        let w = super::customer::hanging(false, 0.0);
        self.c.glove(s, 0, t + 1.5, 0.6, w, Ease::Soft);
    }
}
/// Where a glove has something thin between two fingers and its thumb, seen from its wrist.
fn pinched(g: &gloves::Glove) -> Vec3 {
    V(g.side * 0.026, -0.128, -0.076) * g.big
}
/// How its left glove has a sheet by the upper edge, from the front, as it lies there: where its wrist is then, seen from the sheet.
fn by_its_edge(g: &gloves::Glove) -> Affine3A {
    let (sn, c) = super::parlour::SLOPE.to_radians().sin_cos();
    g.edge(V(0.0, 0.142 * c, -0.142 * sn), V(0.05, -0.30, 0.95).normalize(), V(0.0, -0.95, -0.30).normalize()).inverse()
}
/// How a part of the stage stands in the room when that has gone round so far.
fn made_at_front(rig: &Rig, b: Id, deg: f32) -> Affine3A {
    let c = Affine3A::from_translation(STAGE.into());
    c * Affine3A::from_rotation_y(deg.to_radians()) * c.inverse() * made_at(rig, b)
}
