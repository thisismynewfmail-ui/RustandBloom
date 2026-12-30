//! What the harp does, option by option, on the beat: beat 0 is when the table stands. `harp.rs` is what it is made of.
//!
//! The music of the house leaves the strings to it while it is stringing a wheel: from beat 9 to 27, and from 31 to 49 (10.5 to 31.5 and 36 to 59.4 seconds of a great house). A spoke to every half beat; it
//! is plucked flat, a peg turns, and it is plucked again and is right.

use super::cradle::{self, beats, kind_of, Table, CUP, FELT};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::harp::*;
use super::*;
use crate::body::{FINGERS as FIST, J};
use crate::kit::Id;
use crate::phrases::{lies_in, made_at, rhythm};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, TAU};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
fn at(p: Vec3, q: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(q, p)
}
fn parts(x: Affine3A) -> (Vec3, Quat) {
    let (_, q, p) = x.to_scale_rotation_translation();
    (p, q)
}

/// What is the same all through a job.
#[derive(Clone, Copy)]
struct Ctx<'a> {
    rig: &'a Rig,
    j: &'a Job,
    house: u8,
    q: Table,
    /// when the table stands
    t0: f32,
    temper: Temper,
    kind: u8,
}
struct Harp<'a> { c: Ctx<'a>, l: Hand, r: Hand }

/// Her eight notes: when, in beats, and how much faster a spoke is to be played for it. They are hers if anybody has said which they are ([`Job::tune`]), two octaves over the `do` of the house; otherwise the dice say it.
fn hers(j: &Job) -> [(f32, f32); 8] {
    const OVER: f32 = 4.35;
    if j.tune.iter().any(|q| q.0 > 0.0) { return j.tune.map(|(u, high)| (u, 2f32.powf((high as f32 + OVER) / 12.0))); }
    std::array::from_fn(|n| ([0.0, 0.5, 1.0, 1.75, 2.25, 2.75, 3.75, 4.5][n], pitch(j.seed as usize + n * 3)))
}

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let own = ["roadster", "backbone", "roadster"][(j.option as usize).min(2)];
    let throw = s.dice.f();
    let c = Ctx { rig, j, house: sp.house, q, t0: cradle::COMES, temper: j.temper(throw), kind: if j.kind == 0 { kind_of(own) } else { j.kind } };
    let mut w = Harp { c, l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")) };
    w.all_mine(&mut s);
    q.comes(&mut s, rig, j);
    let end = match j.option {
        0 => w.wheel(&mut s),
        1 => w.lash(&mut s),
        2 => w.tuned(&mut s),
        _ => w.looks_on(&mut s),
    };
    w.leaves(&mut s, end);
    s.done()
}

impl<'a> Ctx<'a> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.q.she && self.j.awake }
    /// The lamp it works by.
    fn light(&self) -> Option<usize> { let b = self.id("swan"); self.rig.lamps.iter().position(|l| l.bone == b) }
    fn stop(&self) -> u8 { if self.q.stop > 0 { self.q.stop } else { [3, 2, 3][(self.j.option as usize).min(2)] } }
    fn ring(&self) -> Spot { Spot::On(self.id("eye"), Vec3::ZERO) }
}
/// How a hand has a wheel by its rim: from behind, four fingers over it.
fn by_the_rim() -> Affine3A {
    lies_in(REACH * 0.90, V(0.0, RIM, 0.0), V(-0.16, -0.88, -0.42).normalize(), Vec3::X)
}

impl<'a> Harp<'a> {
    // ------------------------------------------------------------- small things

    fn all_mine(&self, s: &mut Score) {
        for b in hidden(self.c.rig) { s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for b in ["hoop", "nave"] { s.mine(self.c.id(b)); }
        for i in 0..SPOKES { s.set(self.c.id(&format!("spoke{i}")), Dof::Long, -0.98); }
    }
    /// It is asked by whoever stands next to it; where nobody asks aloud a card is put up, and there is a knock on the table.
    fn asks(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.c.house == 0 { s.say(t, Voice::Staff, about); return; }
        if let Some(c) = self.c.rig.has("cradle.card") { s.go(c, Dof::RX, t, 0.25, 88.0, Ease::Snap); s.go(c, Dof::RX, t + 1.3, 0.3, 0.0, Ease::Snap); s.sound(t, "arm.mill.leaf", Spot::On(c, Vec3::ZERO), 0.4, 1.0); }
        s.sound(t + 0.3, "arm.mill.tap3", self.c.q.on([-0.17, 0.80, 0.0]), 0.30, 1.1);
    }
    /// She bides her time from beat to beat; and now and then something goes wrong meanwhile, as it does wherever anything is done by hand.
    fn waits(&self, s: &mut Score, a: f32, b: f32) {
        let c = self.c;
        let (from, to) = (c.b(a), c.b(b));
        let wrong = if s.dice.chance(0.5) { goes_wrong(s, c.rig, &c.q, c.j, c.temper, &[Gap { lamp: c.light(), ..Gap::new(from + 0.3, to - 0.3) }], 1) } else { vec![] };
        bides_between(s, &c.q, c.j, c.temper, from, to, Spot::At(HUB.into()), Spot::On(c.id("swan"), Vec3::ZERO), [true; 2], &wrong);
    }
    fn hurts(&self, s: &mut Score, t: f32, much: f32) {
        let how = s.dice.range(0.85, 1.2);
        s.cue(t, What::Hurt(much * how));
        if !self.c.awake() || much < 0.2 { return; }
        for e in 0..2 { s.lid(0, e, t, 0.06, Some(0.2)); s.lid(0, e, t + 0.24, 0.2, None); }
        let i = s.dice.below(2);
        if self.c.q.arms[i] { let d = s.dice.range(0.7, 1.1); s.bends(Limb::On(0, i), FIST, t + 0.02, 0.08, Some(60.0 * much * d), Ease::Snap); s.bends(Limb::On(0, i), FIST, t + 0.36, 0.5, Some(9.0), Ease::Soft); }
    }
    fn carries(&mut self, s: &mut Score, left: bool, lies: Affine3A, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        let mut h = if left { self.l } else { self.r };
        s.carries(self.c.rig, &mut h, lies, to, t, long, e, arc);
        if left { self.l = h } else { self.r = h }
    }
    #[allow(clippy::too_many_arguments)]
    fn fetches(&mut self, s: &mut Score, left: bool, b: Id, lies: Affine3A, from: Affine3A, t: f32, long: f32, sound: &'static str) {
        let mut h = if left { self.l } else { self.r };
        closes(s, self.c.rig, left, (t - 0.7).max(h.t), 0.3, 0.0, Ease::Soft);
        s.fetches(self.c.rig, &mut h, b, lies, from, t, long, sound);
        closes(s, self.c.rig, left, t - 0.05, 0.14, 0.72, Ease::Hit);
        if left { self.l = h } else { self.r = h }
    }
    #[allow(clippy::too_many_arguments)]
    fn puts(&mut self, s: &mut Score, left: bool, b: Id, lies: Affine3A, to: Affine3A, t: f32, long: f32, sound: &'static str) {
        let mut h = if left { self.l } else { self.r };
        s.puts_back(self.c.rig, &mut h, b, lies, to, t, long, sound);
        closes(s, self.c.rig, left, t + 0.05, 0.18, 0.0, Ease::Out);
        if left { self.l = h } else { self.r = h }
    }
    fn goes_home(&mut self, s: &mut Score, left: bool, long: f32) {
        let h = if left { &mut self.l } else { &mut self.r };
        closes(s, self.c.rig, left, h.t + 0.2, 0.5, 0.28, Ease::Soft);
        s.home(h, long);
    }
    fn on_the_cloth(&self, s: &mut Score) -> (u8, Affine3A) {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        (s.making(Spot::On(q.root, l.at.into()), l.turn), at(q.at + Vec3::from(l.at), l.turn))
    }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        let c = self.c;
        self.l.t = self.l.t.max(t - 0.2);
        self.r.t = self.r.t.max(t - 0.2);
        self.goes_home(s, true, 1.6);
        self.goes_home(s, false, 1.6);
        s.say(t + 0.7, Voice::Staff, "next");
        c.q.goes(s, c.rig, t + beats(1.4));
    }

    // ------------------------------------------------------------- a wheel

    /// Its head goes to where its hands are. (The ring is in its bill: it cannot turn far while a wire runs there.)
    fn looks(&self, s: &mut Score, n: f32, at: Spot) {
        s.heeds(self.c.id("swan"), self.c.b(n), 0.9, Some(at), 24.0, 13.0);
    }
    /// The wire comes out of the collar at the table, up through the ring, down to the nave; it runs until `until`. The end of it stays in the ring, for the next.
    fn wire(&mut self, s: &mut Score, from: f32, until: f32) {
        let c = self.c;
        let (root, end) = (c.id("wire.root"), c.id("wire.end"));
        let (a, b) = (c.rig.cord("wire.a"), c.rig.cord("wire.b"));
        let out = Spot::limb(J::Neck, [0.0, 0.045, 0.020]);
        s.rides(c.rig, root, 0.0, 0.0, out, Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.pays(c.rig, a, 0.0, 0.0, 0.0, Ease::Line);
        s.pays(c.rig, b, 0.0, 0.0, 0.0, Ease::Line);
        // ---- a hand has the end of it that stands out of the collar; nobody reaches in. Up it goes, through the ring, and down
        let t = c.b(from);
        s.rides(c.rig, end, t - 0.02, 0.02, out.off([0.0, 0.06, 0.0]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let mut h = self.l;
        closes(s, c.rig, true, t - 1.0, 0.3, 0.1, Ease::Soft);
        s.point(&h, Way::Dir(V(0.28, -0.80, -0.52).normalize()), 1.0);
        s.by(&mut h, t, 1.2, out.off([0.0, 0.07, 0.0]), Ease::Soft, [0.0, 0.1, 0.0]);
        closes(s, c.rig, true, t - 0.08, 0.12, 0.85, Ease::Hit);
        s.sound(t, "arm.mill.zing", out, 0.30, 1.5);
        s.shown(root, t, 0.05, true);
        s.shown(end, t, 0.05, true);
        for i in 0..14 { s.shown(c.id(&format!("wire.a.{i}")), t + 0.02, 0.03, true); }
        self.hurts(s, t, 0.4);
        s.by(&mut h, t + beats(1.0), beats(1.0), c.ring().off([0.0, 0.0, 0.0]), Ease::Soft, [0.0, 0.0, -0.10]);
        s.rides(c.rig, end, t + 0.02, beats(1.0) - 0.02, c.ring(), Quat::IDENTITY, Ease::Soft, [0.0, 0.0, -0.10]);
        for i in 0..9 { s.shown(c.id(&format!("wire.b.{i}")), t + beats(1.0), 0.03, true); }
        let nave = Spot::At(Vec3::from(HUB) + V(0.0, 0.034, -0.030));
        s.by(&mut h, t + beats(1.8), beats(0.75), nave.off([0.0, 0.02, -0.02]), Ease::Soft, [0.0, 0.0, -0.06]);
        s.rides(c.rig, end, t + beats(1.05), beats(0.75), nave, Quat::IDENTITY, Ease::Soft, [0.0, 0.0, -0.06]);
        closes(s, c.rig, true, t + beats(1.85), 0.2, 0.1, Ease::Out);
        self.l = h;
        s.sound(t + beats(1.8), "arm.mill.hook", nave, 0.40, 1.3);
        self.runs(s, from, until);
    }
    /// It runs, as fast as it is wanted; and is cut at the nave.
    fn runs(&self, s: &mut Score, from: f32, until: f32) {
        let c = self.c;
        let t = c.b(from);
        s.hum_to(t + beats(1.0), beats(until - from - 1.0), "arm.on.mill.wire", c.ring(), [0.16, 0.24], [0.90, 1.15]);
        s.hum_to(t + 0.2, beats(until - from) - 0.2, "arm.on.mill.winder", Spot::limb(J::Neck, [0.0; 3]), [0.10, 0.16], [1.1, 1.4]);
        s.rattles(c.rig.cord("wire.a"), t + beats(1.8), beats(until - from - 1.8), 0.006);
        let u = c.b(until);
        s.sound(u, "arm.mill.snip", Spot::At(HUB.into()), 0.45, 1.2);
        for i in 0..9 { s.shown(c.id(&format!("wire.b.{i}")), u + 0.20 + 0.02 * (8 - i) as f32, 0.05, false); }
        s.shown(c.id("wire.end"), u + 0.2, 0.05, false);
    }
    /// The end of it is still in the ring. It is let down to the next nave, by itself, and is hooked in on that beat.
    fn wire_again(&mut self, s: &mut Score, there: f32, until: f32) {
        let c = self.c;
        let end = c.id("wire.end");
        let t = c.b(there);
        s.rides(c.rig, end, t - 1.3, 0.02, c.ring(), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(end, t - 1.2, 0.05, true);
        for i in 0..9 { s.shown(c.id(&format!("wire.b.{i}")), t - 1.2, 0.05, true); }
        let nave = Spot::At(Vec3::from(HUB) + V(0.0, 0.034, -0.030));
        s.rides(c.rig, end, t - 1.0, 1.0, nave, Quat::IDENTITY, Ease::In, [0.0, 0.0, -0.10]);
        s.sound(t, "arm.mill.hook", nave, 0.40, 1.3);
        self.hurts(s, t, 0.4);
        self.runs(s, there - 1.0, until);
        // ---- and this time it goes back to where it came from
        let u = c.b(until);
        for i in 0..14 { s.shown(c.id(&format!("wire.a.{i}")), u + 0.02 * (13 - i) as f32, 0.05, false); }
        s.shown(c.id("wire.root"), u + 0.32, 0.05, false);
    }
    /// So many spokes, one to every half beat from `from` on: out of the nave to the rim, plucked flat, tightened, plucked. Every ninth she is asked to say when.
    fn strings(&mut self, s: &mut Score, from: f32, nth: usize) {
        let c = self.c;
        let hub = Vec3::from(HUB);
        let wheel = c.id("wheel");
        let turn = s.dice.sign();
        // (it is turned on as it is strung, so that the next is always at the top)
        s.go(wheel, Dof::RZ, c.b(from), beats(17.7), turn * 330.0, Ease::Line);
        s.go(c.id("nave"), Dof::RZ, c.b(from), beats(17.7), turn * 330.0, Ease::Line);
        s.go(c.id("hoop"), Dof::RZ, c.b(from), beats(17.7), turn * 330.0, Ease::Line);
        let mut left = s.dice.chance(0.5);
        // (one of them may give way, and is strung again)
        let snaps = if s.dice.chance(0.55) { s.dice.int(7, 30) as usize } else { SPOKES };
        for n in 0..SPOKES {
            let t = c.b(from + 0.5 * n as f32);
            let b = c.id(&format!("spoke{n}"));
            s.shown(b, t - 0.06, 0.02, true);
            s.go(b, Dof::Long, t - 0.05, 0.13, 0.0, Ease::Oil);
            let (_, rim) = spoke(n);
            let on = Spot::On(wheel, rim * 0.62);
            // ---- flat, by so much; and it hurts by so much
            let flat = s.dice.range(0.90, 0.965);
            let p = pitch(n + nth * 3);
            // (four and four: a hand plays a run, and then the other has it)
            if n % 8 == 0 { left = !left; self.over_the_wheel(s, left, t, 0.5 * (SPOKES - n).min(8) as f32); }
            plucks(s, c.rig, left, if left { 3 - n % 4 } else { n % 4 }, t + 0.09, 1.0);
            s.sound(t + 0.09, "arm.mill.spoke", on, 0.30, p * flat);
            // (whatever runs in it is hers, and one sees it run)
            s.go(b, Dof::Heat, t + 0.09, 0.05, 0.22, Ease::Out);
            self.hurts(s, t + 0.09, (1.0 - flat) * if n % 4 == 0 { 3.2 } else { 1.2 });
            let peg = c.id(&format!("peg{}", n % 8));
            s.go(peg, Dof::RZ, t + 0.14, 0.14, 40.0 * ((n / 8 + 1) as f32) * turn, Ease::Oil);
            let at = t + 0.09 + beats(0.25);
            plucks(s, c.rig, left, if left { 3 - n % 4 } else { n % 4 }, at, 0.8);
            s.sound(at, "arm.mill.spoke", on, 0.36, p);
            s.go(b, Dof::Heat, at, 0.05, 0.46, Ease::Out);
            s.go(b, Dof::Heat, at + 0.10, 1.5, 0.0, Ease::Soft);
            if n == snaps {
                // ---- it springs back to where it came from, and stands out there; and on the next half beat it is done again
                let u = at + 0.03;
                s.sound(u, "arm.mill.zing", on, 0.65, 0.72);
                s.sound(u + 0.01, "arm.mill.twang", on, 0.45, 1.5);
                s.fx(u, 0.10, Fx::Sparks, on, [0.0, 0.2, -1.0], 0.35);
                s.go(b, Dof::Long, u, 0.05, -0.62, Ease::Hit);
                s.go(b, Dof::RX, u, 0.05, 34.0, Ease::Hit);
                s.go(b, Dof::RX, u + 0.06, 0.40, 21.0, Ease::Soft);
                let again = u + beats(0.5);
                s.go(b, Dof::RX, again - 0.08, 0.06, 0.0, Ease::Snap);
                s.go(b, Dof::Long, again, 0.10, 0.0, Ease::Oil);
                s.sound(again + 0.09, "arm.mill.spoke", on, 0.40, p);
                s.go(b, Dof::Heat, again + 0.09, 0.05, 0.46, Ease::Out);
                s.go(b, Dof::Heat, again + 0.20, 1.5, 0.0, Ease::Soft);
                s.shake(if left { &self.l } else { &self.r }, 0.25, 0.012, 21.0);
                self.hurts(s, u, 0.8);
                s.heeds(c.id("swan"), u + 0.1, 0.15, Some(on), 24.0, 13.0);
                s.say(u + 0.7, Voice::Victim, "one has gone");
            }
            if n % 12 == 11 { let k = n / 12; self.asks(s, t - beats(0.9), "=say when"); if c.awake() { s.sees(0, t - beats(0.8), Some(Spot::At(hub))); s.say(at - 0.05, Voice::Victim, if k == 2 && nth == 0 { "=there" } else { "=there" }); s.lips(0, at, 0.15, Some(0.3)); s.lips(0, at + 0.6, 0.3, None); } }
        }
    }
    /// A hand comes over the wheel from its side, its fingers hanging among the spokes, for so many beats.
    fn over_the_wheel(&mut self, s: &mut Score, left: bool, t: f32, stays: f32) {
        let x = if left { -1.0f32 } else { 1.0 };
        let hub = Vec3::from(HUB);
        let mut h = if left { self.l } else { self.r };
        closes(s, self.c.rig, left, t - 0.5, 0.3, 0.28, Ease::Soft);
        s.point(&h, Way::Dir(V(-x * 0.72, -0.60, -0.34).normalize()), 0.7);
        s.roll(&h, x * 60.0, 0.6, Ease::Soft);
        s.by(&mut h, t - 0.05, 0.9, Spot::At(hub + V(x * 0.10, 0.18, -0.045)), Ease::Soft, [x * 0.10, 0.10, -0.10]);
        s.by(&mut h, t + beats(stays - 0.4), beats(stays - 0.5), Spot::At(hub + V(x * 0.10, 0.13, -0.045)), Ease::Soft, [0.0; 3]);
        s.by(&mut h, t + beats(stays + 0.4), 0.7, Spot::At(hub + V(x * 0.46, 0.34, 0.02)), Ease::Soft, [0.0; 3]);
        if left { self.l = h } else { self.r = h }
    }
    /// A hoop off its hook, and into the crook; it is there on that beat.
    fn hoop(&mut self, s: &mut Score, takes: f32, there: f32) {
        let c = self.c;
        let (hoop, nave) = (c.id("hoop"), c.id("nave"));
        let (was, lies) = (made_at(c.rig, hoop), by_the_rim());
        s.go(hoop, Dof::RZ, c.b(takes) - 0.5, 0.05, 0.0, Ease::Line);
        self.fetches(s, false, hoop, lies, was, c.b(takes), 1.4, "arm.mill.ring1");
        self.puts(s, false, hoop, lies, Affine3A::from_translation(HUB.into()), c.b(there), beats(there - takes) - 0.1, "arm.mill.hook_home");
        s.shown(nave, c.b(there) - 0.9, 0.05, true);
        s.sound(c.b(there) + 0.05, "arm.mill.ring3", Spot::At(HUB.into()), 0.35, 0.9);
        s.go(c.id("wheel"), Dof::RZ, c.b(there), 0.01, 0.0, Ease::Line);
        s.go(nave, Dof::RZ, c.b(there), 0.01, 0.0, Ease::Line);
    }
    /// It is spun, and stands still on that beat; true, or not.
    fn stands_true(&mut self, s: &mut Score, beat: f32, says: bool) {
        let c = self.c;
        let t = c.b(beat);
        let was = 330.0;
        for b in ["wheel", "nave", "hoop"] { let q = c.id(b); let now = s.now(q, Dof::RZ, t - 1.0); s.go(q, Dof::RZ, t - 0.95, 0.93, now + 750.0, Ease::Out); }
        s.hum_to(t - 0.95, 0.9, "arm.on.mill.reels", Spot::At(HUB.into()), [0.35, 0.10], [1.5, 0.7]);
        for i in 0..8 { s.sound(t - 0.85 + 0.09 * i as f32, "arm.mill.spoke", Spot::At(HUB.into()), 0.16 + 0.02 * i as f32, pitch(i)); }
        s.sound(t, "arm.mill.taut", Spot::At(HUB.into()), 0.72, 1.25);
        s.cue(t, What::Jolt(0.02));
        if says { s.cue(t, What::Dread(0.5)); if c.awake() { s.sees(0, t - 0.8, Some(Spot::At(HUB.into()))); s.smile(0, t + 0.2, 0.5, Some(0.35)); s.smile(0, t + 2.6, 0.8, None); } s.say(t + 0.8, Voice::Victim, "it stands true"); }
        let _ = was;
    }
    /// What is in the crook is a whole wheel from that beat on: one part instead of thirty-eight.
    fn is_whole(&self, s: &mut Score, n: usize, beat: f32) -> Id {
        let c = self.c;
        let done = c.id(&format!("done{n}"));
        let t = c.b(beat);
        // (one for the other, as it stands still)
        s.rides(c.rig, done, 0.0, 0.0, Spot::At(HUB.into()), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(done, t - 0.30, 0.02, true);
        for i in 0..SPOKES { let b = c.id(&format!("spoke{i}")); s.shown(b, t - 0.29, 0.02, false); s.go(b, Dof::Long, t - 0.2, 0.02, -0.98, Ease::Line); }
        for b in ["nave", "hoop"] { s.shown(c.id(b), t - 0.29, 0.02, false); }
        let (p, q) = parts(made_at(c.rig, c.id("hoop")));
        s.rides(c.rig, c.id("hoop"), t - 0.1, 0.02, Spot::At(p), q, Ease::Line, [0.0; 3]);
        done
    }
    /// It is taken out by its rim, and hung on a hook.
    fn hangs_up(&mut self, s: &mut Score, takes: f32, hangs: f32) {
        let c = self.c;
        let done = self.is_whole(s, 0, takes);
        self.fetches(s, true, done, by_the_rim(), Affine3A::from_translation(HUB.into()), c.b(takes), 0.9, "arm.mill.ring1");
        self.puts(s, true, done, by_the_rim(), Affine3A::from_translation(DONE.into()), c.b(hangs), beats(hangs - takes) - 0.1, "arm.mill.hook");
        s.go(done, Dof::RZ, c.b(hangs) + 0.1, 0.5, 7.0, Ease::Out);
        s.go(done, Dof::RZ, c.b(hangs) + 0.7, 1.6, 0.0, Ease::Soft);
        // (behind the one that has been taken hangs the next)
        s.shown(c.id("hoop"), c.b(hangs) - 0.4, 0.2, true);
    }

    /// *Two wheels.* Thirty-six spokes each, a spoke to every half beat, out of what sits there.
    fn wheel(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let (work, _) = self.on_the_cloth(s);
        self.waits(s, 0.4, 6.4);
        self.looks(s, 1.4, Spot::At(HOOPS.into()));
        self.hoop(s, 1.6, 6.0);
        s.say(c.b(3.2), Voice::Victim, "a hoop");
        self.looks(s, 5.6, Spot::At(HUB.into()));
        self.wire(s, 6.8, 27.0);
        s.say(c.b(7.4), Voice::Victim, "a wire");
        self.strings(s, 9.0, 0);
        s.say(c.b(11.4), Voice::Victim, "it is flat");
        s.say(c.b(17.0), Voice::Victim, "where it comes from");
        self.waits(s, 19.5, 24.6);
        if s.dice.chance(0.5) { s.say(c.b(21.6), Voice::Watcher, "it is playing"); }
        self.stands_true(s, 27.0, true);
        self.hangs_up(s, 28.2, 30.2);
        self.looks(s, 29.6, Spot::At(DONE.into()));
        self.hoop(s, 28.6, 30.4);
        self.looks(s, 31.2, Spot::At(HUB.into()));
        self.wire_again(s, 30.9, 49.2);
        self.strings(s, 31.0, 1);
        s.say(c.b(33.4), Voice::Victim, "the second one");
        self.waits(s, 34.0, 41.4);
        s.say(c.b(43.0), Voice::Victim, "nearly nothing left");
        self.stands_true(s, 50.0, false);
        s.deed(c.b(51.0), Deed::Unwind(0.4));
        // ---- the second is held up against the lamp; the first comes off its hook; and both go over the table, where they are going to run, and are spun
        let place = [c.q.at + V(-0.46, 1.20, 0.44), c.q.at + V(0.36, 1.20, 0.44)];
        let second = self.is_whole(s, 1, 51.6);
        self.fetches(s, false, second, by_the_rim(), Affine3A::from_translation(HUB.into()), c.b(51.6), 0.9, "arm.mill.ring1");
        self.carries(s, false, by_the_rim(), at(V(-0.10, 2.36, -0.20), Quat::from_rotation_y(0.30)), c.b(53.0), beats(1.2), Ease::Soft, [0.0, 0.06, -0.06]);
        self.looks(s, 53.2, Spot::On(second, Vec3::ZERO));
        self.carries(s, false, by_the_rim(), at(V(-0.10, 2.36, -0.20), Quat::from_rotation_y(-0.24)), c.b(54.2), beats(1.0), Ease::Soft, [0.0; 3]);
        for (n, left) in [(0usize, true), (1, false)] {
            let done = c.id(&format!("done{n}"));
            if left { self.fetches(s, true, done, by_the_rim(), Affine3A::from_translation(DONE.into()), c.b(53.6), 1.4, "arm.mill.ring1"); }
            self.carries(s, left, by_the_rim(), Affine3A::from_translation(place[n]), c.b(56.0 + 0.4 * n as f32), beats(1.9), Ease::Soft, [0.0, 0.15, 0.0]);
            s.sound(c.b(56.0 + 0.4 * n as f32), "arm.mill.hook_home", Spot::At(place[n]), 0.45, 1.2);
            s.rides(c.rig, done, c.b(56.0 + 0.4 * n as f32) + 0.02, 0.03, Spot::At(place[n]), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            closes(s, c.rig, left, c.b(56.6 + 0.4 * n as f32), 0.2, 0.2, Ease::Out);
            let h = if left { &mut self.l } else { &mut self.r };
            h.t = h.t.max(c.b(56.8 + 0.4 * n as f32));
            s.by(h, c.b(57.4), 0.4, Spot::At(place[n] + V(0.0, RIM + 0.06, 0.10)), Ease::Soft, [0.0; 3]);
            s.go(done, Dof::RZ, c.b(57.0), beats(5.4), if n == 0 { 1.0 } else { -1.0 } * 1180.0, Ease::Out);
        }
        s.hum_to(c.b(57.0), beats(5.2), "arm.on.mill.wheel", Spot::At(place[0].lerp(place[1], 0.5)), [0.30, 0.06], [1.6, 0.7]);
        // ---- eight notes, and it is the first time that one hears them. The last is left out
        for (n, (u, high)) in hers(c.j).into_iter().take(7).enumerate() { s.sound(c.b(57.2 + u), "arm.mill.spoke", Spot::At(place[n % 2]), 0.40, high); }
        if c.awake() { s.sees(0, c.b(57.0), Some(Spot::At(place[0]))); s.lips(0, c.b(57.4), 0.4, Some(0.3)); s.lips(0, c.b(61.0), 0.6, None); }
        s.say(c.b(58.2), Voice::Victim, "eight notes");
        self.looks(s, 57.6, Spot::At(place[0].lerp(place[1], 0.5)));
        s.say(c.b(61.4), Voice::Staff, "one is missing");
        for n in 0..2 { s.shown(c.id(&format!("done{n}")), c.b(62.0) + 0.05, 0.06, false); }
        s.deed(c.b(62.0), Deed::Serve(c.stop()));
        let _ = work;
        c.b(62.4)
    }

    // ------------------------------------------------------------- fourteen on a cord

    /// *Fourteen on a cord.* Bone after bone runs down it, one to a beat; it is drawn up until they click; and then one crack.
    fn lash(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let (work, lay) = self.on_the_cloth(s);
        self.waits(s, 0.3, 4.0);
        // ---- all of them off the cloth and into the dish
        let inv = lay.inverse();
        let mid = lay.transform_point3(V(0.0, -0.40, 0.0));
        let way = V(-0.20, -0.86, -0.46).normalize();
        let lies = lies_in(REACH * 0.92, inv.transform_point3(mid + Vec3::Y * 0.01), inv.transform_vector3(way), inv.transform_vector3(Vec3::X));
        closes(s, c.rig, false, c.b(0.2), 0.3, 0.0, Ease::Soft);
        self.carries(s, false, lies, Affine3A::from_translation(V(0.0, 0.16, 0.05)) * lay, c.b(0.6), 1.4, Ease::Soft, [0.0, 0.1, 0.0]);
        self.carries(s, false, lies, lay, c.b(1.0), 0.35, Ease::Oil, [0.0; 3]);
        closes(s, c.rig, false, c.b(1.0) - 0.05, 0.14, 0.80, Ease::Hit);
        s.sound(c.b(1.0), "arm.mill.bones", Spot::thing(work), 0.40, 1.1);
        self.r.t = self.r.t.max(c.b(1.0) + 0.05);
        { let mut h = self.r; s.takes_as_it_is(c.rig, &mut h, work, lies); self.r = h; }
        let dish = Vec3::from(DISH);
        let over = |y: f32| Affine3A::from_translation(dish + V(0.0, y, 0.0) - mid) * lay;
        self.carries(s, false, lies, Affine3A::from_translation(V(0.0, 0.34, 0.08)) * lay, c.b(1.5), 0.45, Ease::Out, [0.0; 3]);
        self.carries(s, false, lies, over(0.24), c.b(2.3), 0.8, Ease::Soft, [0.0, 0.08, 0.0]);
        closes(s, c.rig, false, c.b(2.35), 0.15, 0.0, Ease::Out);
        s.size(work, c.b(2.40), 0.05, 0.0, Ease::Line);
        for i in 0..BONES {
            // (they fall apart as they fall)
            let b = c.id(&format!("bone{i}"));
            let from = lay.transform_point3(V(0.0, -0.05 - 0.052 * i as f32, 0.0)) + dish + V(0.0, 0.24, 0.0) - mid;
            let (x, z) = (s.dice.range(-0.10, 0.10), s.dice.range(-0.10, 0.10));
            let y = -0.018 + 0.030 * (i / 5) as f32;
            s.rides(c.rig, b, 0.0, 0.0, Spot::At(from), Quat::from_rotation_z(-FRAC_PI_2), Ease::Line, [0.0; 3]);
            s.shown(b, c.b(2.40), 0.03, true);
            let q = Quat::from_rotation_y(s.dice.range(0.0, TAU)) * Quat::from_rotation_z(s.dice.range(-1.6, 1.6));
            s.rides(c.rig, b, c.b(2.42) + 0.008 * i as f32, 0.24, Spot::At(dish + V(x, y, z)), q, Ease::In, [0.0; 3]);
            if i % 3 == 0 { s.sound(c.b(2.42) + 0.24 + 0.03 * i as f32, "arm.mill.bones", Spot::At(dish), 0.32, 1.2 + 0.04 * i as f32); }
        }
        s.say(c.b(2.9), Voice::Victim, "all of them");
        // ---- the cord: twisted out of wire that was in the same back
        let strung = Vec3::from(STRUNG);
        s.shown(c.id("cord"), c.b(2.0), 0.3, true);
        s.shown(c.id("lash.tip"), c.b(2.0), 0.3, true);
        s.hum_to(c.b(2.0), beats(1.0), "arm.on.mill.winder", Spot::At(strung + Vec3::Y * 1.2), [0.20, 0.10], [1.2, 1.5]);
        // ---- and down it they run, one to a beat
        let top = strung + V(0.0, 1.60, 0.0);
        let keeps = rhythm(&mut s.dice);
        for i in 0..BONES {
            let n = 3.0 + i as f32 + 0.8 * keeps[i % 4];
            // (the smallest first: it is the last)
            let k = BONES - 1 - i;
            let b = c.id(&format!("bone{k}"));
            let left = i % 2 == 0;
            let t = c.b(n);
            let hold = lies_in(REACH * 0.98, V(0.0, 0.0, 0.0), V(if left { 0.55 } else { -0.55 }, -0.70, -0.45).normalize(), Vec3::X);
            let mut h = if left { self.l } else { self.r };
            h.t = h.t.max(t - beats(1.7));
            let from = s.told(&h);
            let _ = from;
            closes(s, c.rig, left, h.t, 0.2, 0.05, Ease::Soft);
            s.point(&h, Way::Dir(V(if left { 0.62 } else { -0.10 }, -0.78, -0.10).normalize()), 0.5);
            s.by(&mut h, t - beats(1.05), 0.6, Spot::At(dish + V(0.0, 0.03, 0.0)), Ease::Soft, [0.0, 0.10, -0.08]);
            closes(s, c.rig, left, t - beats(1.05) - 0.05, 0.10, 0.80, Ease::Hit);
            s.rides(c.rig, b, t - beats(1.05), 0.05, Spot::On(c.rig.arms[h.arm].tool, V(0.0, -REACH * 0.96, 0.0)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
            if left { self.l = h } else { self.r = h }
            self.carries(s, left, hold, at(top + V(0.0, 0.05, 0.0), Quat::IDENTITY), t - 0.34, 0.75, Ease::Soft, [0.0, 0.05, -0.12]);
            self.carries(s, left, hold, at(top, Quat::IDENTITY), t - 0.26, 0.10, Ease::Oil, [0.0; 3]);
            // (it falls, turning, as beads do on a string)
            let rests = strung + V(0.0, (i as f32 + 0.5) * BONE * 1.42 + 0.012, 0.0);
            s.rides(c.rig, b, t - 0.25, 0.25, Spot::At(rests), Quat::from_rotation_y(5.5 + 0.3 * i as f32), Ease::In, [0.0; 3]);
            closes(s, c.rig, left, t - 0.25, 0.10, 0.1, Ease::Out);
            s.sound(t, "arm.mill.bones", Spot::At(rests), 0.55, 1.35 - 0.035 * i as f32);
            self.hurts(s, t, 0.10 + 0.012 * i as f32);
        }
        s.say(c.b(7.4), Voice::Victim, "they know each other");
        s.say(c.b(13.4), Voice::Victim, "counts bones");
        self.waits(s, 8.0, 15.6);
        self.l.t = self.l.t.max(c.b(17.0));
        self.goes_home(s, true, 1.6);
        // ---- drawn up. They click, from the end on, one after another; and are one thing
        let t = c.b(17.4);
        let mut h = self.r;
        s.point(&h, Way::Dir(V(-0.60, -0.62, -0.50).normalize()), 0.8);
        s.by(&mut h, t - 0.1, 0.9, Spot::At(strung + V(0.02, BONES as f32 * BONE * 1.42 + 0.16, 0.0)), Ease::Soft, [0.1, 0.1, -0.1]);
        closes(s, c.rig, false, t - 0.15, 0.12, 0.85, Ease::Hit);
        s.sound(t, "arm.mill.clicked", Spot::At(strung + Vec3::Y * 0.5), 0.80, 1.0);
        let mut u = t;
        for i in 0..BONES {
            let b = c.id(&format!("bone{}", BONES - 1 - i));
            s.rides(c.rig, b, u, 0.05, Spot::At(strung + V(0.0, (i as f32 + 0.5) * BONE + 0.012, 0.0)), Quat::from_rotation_y(TAU), Ease::Hit, [0.0; 3]);
            u += 0.082 * 0.90f32.powi(i as i32);
        }
        self.hurts(s, u, 0.7);
        s.cue(u, What::Dread(0.4));
        s.say(u + 0.5, Voice::Victim, "one again");
        // ---- a handle for a hand: from now on it is that
        let whole = u + 0.6;
        let grip = c.id("lash.grip");
        let head = strung + V(0.0, BONES as f32 * BONE + 0.012, 0.0);
        s.rides(c.rig, grip, 0.0, 0.0, Spot::At(head + V(0.10, 0.10, -0.30)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(grip, whole - 0.5, 0.1, true);
        s.rides(c.rig, grip, whole - 0.5, 0.5, Spot::At(head), Quat::IDENTITY, Ease::Oil, [0.0; 3]);
        s.sound(whole, "arm.mill.hook_home", Spot::At(head), 0.42, 1.4);
        for i in 0..BONES { s.shown(c.id(&format!("bone{i}")), whole + 0.02, 0.02, false); s.shown(c.id(&format!("lash.{i}")), whole + 0.02, 0.02, true); }
        s.shown(c.id("cord"), whole + 0.02, 0.05, false);
        self.r = h;
        // ---- it is lifted by that, and drawn back; and on the beat it is there and back
        let lash = c.rig.cord("lash");
        let tip = c.id("lash.tip");
        let held = lies_in(REACH * 0.86, V(0.0, 0.10, 0.0), V(-0.55, -0.35, -0.76).normalize(), Vec3::X);
        let long = BONES as f32 * BONE;
        let hang = |g: Vec3, lean: f32| (at(g, Quat::from_rotation_z(lean)), g + Quat::from_rotation_z(lean) * V(0.0, -long * 0.97, 0.0));
        self.r.t = self.r.t.max(whole);
        let (a, e) = hang(head, 0.0);
        self.carries(s, false, held, a, whole + 0.5, 0.5, Ease::Soft, [0.0; 3]);
        s.holds(c.rig, self.r.arm, grip, held, whole + 0.5);
        let _ = e;
        let crack = c.b(27.0);
        // (over the table and out towards the hall, high: up to the lamp)
        let (up, back, out) = (V(0.34, 2.52, 0.10), V(0.98, 2.88, 0.34), V(-0.10, 2.74, -0.62));
        for (g, tp, u, l, ease) in [
            (up, up + V(0.10, -long * 0.96, 0.0), c.b(21.4), beats(2.0), Ease::Soft),
            (up + V(0.10, 0.12, 0.05), up + V(-0.05, -long * 0.90, -0.10), c.b(23.2), beats(1.4), Ease::Soft),
            (back, back + V(0.52, -long * 0.74, 0.30), c.b(25.8), beats(1.8), Ease::Soft),
            (out, out + V(-0.34, 0.62, -0.34), crack, beats(0.62), Ease::In),
            (out + V(0.02, -0.02, 0.02), out + V(-0.22, -0.30, -0.42), crack + 0.35, 0.33, Ease::Out),
            (up, up + V(0.0, -long * 0.96, 0.0), c.b(28.8), beats(1.3), Ease::Soft),
        ] {
            let lean = (tp - g).normalize();
            let q = Quat::from_rotation_arc(Vec3::NEG_Y, lean);
            self.carries(s, false, held, at(g, Quat::IDENTITY.slerp(q, 0.55)), u, l, ease, [0.0, 0.06, 0.0]);
            let start = (u - l).max(whole + 0.55);
            s.rides(c.rig, tip, start, u - start, Spot::At(tp), q, ease, if ease == Ease::In { [0.0, 0.62, 0.10] } else { [0.0, -0.05, 0.0] });
        }
        s.whips(lash, crack - 0.30, 0.34, 0.16, false);
        s.sound(crack - 0.42, "arm.mill.gore", Spot::At(out), 0.35, 1.5);
        s.sound(crack, "arm.mill.crack", Spot::At(out + V(-0.34, 0.62, -0.34)), 1.0, 1.35);
        s.sound(crack + 0.002, "arm.mill.whip", Spot::At(out + V(-0.34, 0.62, -0.34)), 0.95, 1.0);
        s.fx(crack, 0.25, Fx::Dust, Spot::At(out + V(-0.34, 0.62, -0.34)), [0.0, -1.0, 0.0], 0.6);
        s.cue(crack, What::Jolt(0.10));
        s.cue(crack, What::Dread(0.8));
        if c.awake() { s.sees(0, c.b(25.4), Some(Spot::On(grip, Vec3::ZERO))); for e in 0..2 { s.lid(0, e, crack, 0.05, Some(0.05)); s.lid(0, e, crack + 0.5, 0.2, Some(1.25)); s.lid(0, e, crack + 2.4, 0.5, None); } }
        s.say(c.b(22.4), Voice::Victim, "it hangs straight");
        s.say(crack + 1.0, Voice::Victim, "a crack");
        s.say(crack + 2.4, Voice::Watcher, "a crack");
        // ---- and is laid down as it is wanted
        let g = lay.transform_point3(V(0.0, 0.10, 0.0));
        let e = lay.transform_point3(V(0.0, -long * 0.96, 0.0));
        let (_, q) = parts(lay);
        s.rides(c.rig, tip, c.b(28.9), beats(1.2), Spot::At(e + V(0.0, 0.04, 0.0)), q, Ease::Soft, [0.0, 0.10, 0.0]);
        self.carries(s, false, held, at(g + V(0.0, 0.16, 0.0), q), c.b(30.0), beats(1.1), Ease::Soft, [0.0, 0.05, 0.0]);
        self.carries(s, false, held, at(g + V(0.0, 0.012, 0.0), q), c.b(30.6), beats(0.55), Ease::Oil, [0.0; 3]);
        s.rides(c.rig, tip, c.b(30.1), beats(0.5), Spot::At(e), q, Ease::Oil, [0.0; 3]);
        for i in 0..3 { s.sound(c.b(30.2) + 0.12 * i as f32, "arm.mill.bones", Spot::At(e), 0.28, 1.3 + 0.05 * i as f32); }
        let t = c.b(30.6) + 0.05;
        let (p, r) = parts(lay);
        s.lay(work, c.b(18.0), 4.0, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        s.size(work, t, 0.03, 1.0, Ease::Line);
        for i in 0..BONES { s.shown(c.id(&format!("lash.{i}")), t + 0.01, 0.03, false); }
        s.shown(tip, t + 0.01, 0.03, false);
        s.shown(grip, t + 0.01, 0.03, false);
        closes(s, c.rig, false, t, 0.15, 0.0, Ease::Out);
        s.deed(t + 0.05, Deed::Serve(c.stop()));
        t + 0.2
    }

    // ------------------------------------------------------------- tuned again

    /// *Tuned again.* The wheel of one that has been on the road for long: nine spokes, one to every two beats, plucked, tightened, plucked; and it is spun.
    fn tuned(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let (work, _) = self.on_the_cloth(s);
        self.waits(s, 0.3, 5.0);
        // ---- the wheel out of its fork, and into the crook
        let done = c.id("done0");
        let from = Affine3A::from_translation(c.q.at + V(-0.46, 1.20, 0.44));
        let (p, _) = parts(from);
        s.rides(c.rig, done, 0.0, 0.0, Spot::At(p), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(done, c.b(0.6), 0.25, true);
        self.fetches(s, true, done, by_the_rim(), from, c.b(3.0), 1.6, "arm.mill.unhook");
        self.puts(s, true, done, by_the_rim(), Affine3A::from_translation(HUB.into()), c.b(5.0), beats(1.9), "arm.mill.hook_home");
        s.say(c.b(3.4), Voice::Victim, "long on the road");
        let mut left = false;
        for i in 0..9usize {
            let t = c.b(6.0 + 2.0 * i as f32);
            if i % 3 == 0 { left = !left; self.over_the_wheel(s, left, t, 5.4); }
            let p = pitch(i * 3 + c.j.seed as usize % 5);
            let flat = s.dice.range(0.86, 0.94);
            s.go(done, Dof::RZ, t - 0.55, 0.45, 40.0 * (i + 1) as f32, Ease::Soft);
            plucks(s, c.rig, left, i % 4, t, 1.0);
            s.sound(t, "arm.mill.spoke", Spot::At(HUB.into()), 0.38, p * flat);
            self.hurts(s, t, 0.35);
            let peg = c.id(&format!("peg{}", i % 8));
            s.go(peg, Dof::RZ, t + 0.35, 0.40, 70.0 * (i / 8 + 1) as f32, Ease::Oil);
            s.sound(t + 0.45, "arm.mill.squeak", Spot::At(HUB.into()), 0.14, 1.5);
            // (some want more of it than others: plucked in between, once or twice, and nearer every time)
            for q in 0..s.dice.below(3) { let u = t + beats(0.42 + 0.27 * q as f32); plucks(s, c.rig, left, (i + 1) % 4, u, 0.6); s.sound(u, "arm.mill.spoke", Spot::At(HUB.into()), 0.28, p * (flat + (1.0 - flat) * (0.4 + 0.3 * q as f32))); }
            plucks(s, c.rig, left, i % 4, t + beats(1.0), 0.9);
            s.sound(t + beats(1.0), "arm.mill.spoke", Spot::At(HUB.into()), 0.42, p);
            if i % 3 == 2 { self.asks(s, t - 0.5, "=say when"); if c.awake() { s.say(t + beats(1.0) + 0.1, Voice::Victim, "=there"); } }
        }
        s.say(c.b(9.2), Voice::Victim, "it is flat");
        // ---- and spun
        let t = c.b(24.0);
        let now = s.now(done, Dof::RZ, t);
        s.go(done, Dof::RZ, t - 0.05, 2.2, now + 1260.0, Ease::Out);
        s.hum_to(t, 2.1, "arm.on.mill.wheel", Spot::At(HUB.into()), [0.35, 0.06], [1.7, 0.7]);
        s.sound(t, "arm.mill.taut", Spot::At(HUB.into()), 0.62, 1.4);
        for (u, high) in hers(c.j).into_iter().take(7) { s.sound(t + 0.30 + 0.44 * u, "arm.mill.spoke", Spot::At(HUB.into()), 0.34, high); }
        s.say(t + 1.2, Voice::Victim, "right again");
        s.shown(done, c.b(26.6), 0.25, false);
        s.deed(c.b(26.0), Deed::Serve(c.stop()));
        let _ = work;
        c.b(26.4)
    }

    /// The table only stands here: it plays, softly, and leaves out the last note.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let long = if c.j.much > 1.0 && c.j.option as usize >= MAKE.options.len() { c.j.much } else { 20.0 };
        let mut n = 1.0f32;
        while n + 6.0 < long {
            for i in 0..7usize { let t = c.b(n + [0.0f32, 0.5, 1.0, 2.0, 2.5, 3.0, 4.0][i]); let q = c.id(&format!("string{}", (i * 5 + n as usize) % 12)); plucks(s, c.rig, i % 2 == 0, i / 2, t, 0.8); s.sound(t, "arm.mill.spoke", Spot::On(q, Vec3::NEG_Y), 0.24, pitch(i * 3 + n as usize)); }
            n += s.dice.range(7.0, 9.0).round();
        }
        if c.awake() { let a = s.dice.range(2.5, 6.0); s.say(c.b(a), Voice::Victim, "it leaves one out"); self.waits(s, 1.0, long - 1.0); }
        let _ = (CUP, FELT);
        c.b(long)
    }
}
