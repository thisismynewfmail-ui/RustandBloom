//! What the saddler does, option by option, on the beat: beat 0 is when the table stands. `saddler.rs` is what it is made of.
//!
//! The padded hand carries, and the two awls do everything else: they pierce what they want to lift, lay it where it is to lie, and sew it down, the one from this side and the other from that
//! ([`Saddler::sews`]). What is being made is laid on the back of the horse, and taken back to the cloth at the end.

use super::cradle::{self, beats, kind_of, ware, Table, FELT};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::saddler::*;
use super::*;
use crate::body::{Part, FINGERS as FIST, J};
use crate::kit::Id;
use crate::phrases::{lies_in, made_at, rhythm};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
struct Saddler<'a> {
    c: Ctx<'a>,
    /// the two awls, and the padded hand
    a: [Hand; 2],
    h: Hand,
    /// how far either reel has run off, in degrees
    run: [f32; 2],
}
/// What is being made: which thing, how it lay on the cloth, how the hand has it, and how it lies on the back of the horse.
#[derive(Clone, Copy)]
struct Held { n: u8, lay: Affine3A, lies: Affine3A, on: Affine3A }

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let own = ["roadster", "brolly", "shellback", "hindsight", "burden", "scout", "orderly", "backbone"][(j.option as usize).min(7)];
    let throw = s.dice.f();
    let c = Ctx { rig, j, house: sp.house, q, t0: cradle::COMES, temper: j.temper(throw), kind: if j.kind == 0 { kind_of(own) } else { j.kind } };
    let mut w = Saddler { c, a: [s.hand(rig.arm("l")), s.hand(rig.arm("r"))], h: s.hand(rig.arm("hand")), run: [0.0; 2] };
    w.all_mine(&mut s);
    q.comes(&mut s, rig, j);
    let end = match j.option {
        SADDLE => w.saddle(&mut s),
        CANOPY => w.canopy(&mut s),
        STRAPS => w.straps(&mut s),
        CAP => w.cap(&mut s),
        BASKETS => w.baskets(&mut s),
        NET => w.net(&mut s),
        BAG => w.bag(&mut s),
        GRIP => w.grip(&mut s),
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
    fn light(&self) -> Option<usize> { let b = self.id("lamp"); self.rig.lamps.iter().position(|l| l.bone == b) }
    fn stop(&self) -> u8 { if self.q.stop > 0 { self.q.stop } else { [4, 3, 4, 3, 6, 6, 6, 1][(self.j.option as usize).min(7)] } }
    fn face(&self) -> Spot { Spot::On(self.id("head"), V(0.0, 0.05, -0.20)) }
}

impl<'a> Saddler<'a> {
    // ------------------------------------------------------------- small things

    fn all_mine(&self, s: &mut Score) {
        for b in hidden(self.c.rig).into_iter().chain(coat_of(self.c.rig)) { s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for b in ["head", "dummy", "block", "pouch", "cell", "can"] { s.mine(self.c.id(b)); }
        s.set(self.c.id("dummy"), Dof::RY, 208.0);
    }
    /// It is asked by whoever stands next to it; where nobody asks aloud a card is put up, and there is a knock on the table.
    fn asks(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.c.house == 0 { s.say(t, Voice::Staff, about); return; }
        if let Some(c) = self.c.rig.has("cradle.card") { s.go(c, Dof::RX, t, 0.25, 88.0, Ease::Snap); s.go(c, Dof::RX, t + 1.4, 0.3, 0.0, Ease::Snap); s.sound(t, "arm.mill.leaf", Spot::On(c, Vec3::ZERO), 0.4, 1.0); }
        s.sound(t + 0.3, "arm.mill.tap3", self.c.q.on([-0.17, 0.80, 0.0]), 0.30, 1.1);
    }
    /// She bides her time from beat to beat; and now and then something goes wrong meanwhile, as it does wherever anything is done by hand.
    fn waits(&self, s: &mut Score, a: f32, b: f32) {
        let c = self.c;
        let (from, to) = (c.b(a), c.b(b));
        let wrong = if s.dice.chance(0.5) { goes_wrong(s, c.rig, &c.q, c.j, c.temper, &[Gap { lamp: c.light(), ..Gap::new(from + 0.3, to - 0.3) }], 1) } else { vec![] };
        bides_between(s, &c.q, c.j, c.temper, from, to, Spot::At(HORSE.into()), c.face(), [true; 2], &wrong);
    }
    fn winces(&self, s: &mut Score, t: f32, much: f32) {
        let how = s.dice.range(0.85, 1.2);
        s.cue(t, What::Hurt(much * how));
        if !self.c.awake() || much < 0.2 { return; }
        for e in 0..2 { s.lid(0, e, t, 0.06, Some(0.2)); s.lid(0, e, t + 0.24, 0.2, None); }
        let i = s.dice.below(2);
        if self.c.q.arms[i] { let d = s.dice.range(0.7, 1.1); s.bends(Limb::On(0, i), FIST, t + 0.02, 0.10, Some(60.0 * much * d), Ease::Snap); s.bends(Limb::On(0, i), FIST, t + 0.42, 0.5, Some(9.0), Ease::Soft); }
    }
    /// The lamp of the horse on its joint: turned out of the way, so many degrees round and so many over, or back.
    fn lamp_to(&self, s: &mut Score, t: f32, round: f32, over: f32) {
        let neck = self.c.id("lamp.neck");
        s.go(neck, Dof::RY, t, 1.1, round, Ease::Soft);
        s.go(neck, Dof::RZ, t, 1.1, over, Ease::Soft);
        s.sound(t, "arm.mill.joint", Spot::On(neck, Vec3::ZERO), 0.22, 1.4);
    }
    /// Its head is turned to the work, or to one side of it: all at once, as they do.
    fn looks(&self, s: &mut Score, t: f32, y: f32, x: f32) {
        s.go(self.c.id("head"), Dof::RY, t, 0.22, y, Ease::Snap);
        s.go(self.c.id("head"), Dof::RX, t, 0.22, x, Ease::Snap);
    }
    /// The padded hand carries what it has (`lies`) there, at `t`.
    fn carries(&mut self, s: &mut Score, lies: Affine3A, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        let mut h = self.h;
        s.carries(self.c.rig, &mut h, lies, to, t, long, e, arc);
        self.h = h;
    }
    fn fetches(&mut self, s: &mut Score, b: Id, lies: Affine3A, from: Affine3A, t: f32, long: f32, sound: &'static str) {
        let mut h = self.h;
        s.fetches(self.c.rig, &mut h, b, lies, from, t, long, sound);
        self.h = h;
    }
    fn puts(&mut self, s: &mut Score, b: Id, lies: Affine3A, to: Affine3A, t: f32, long: f32, sound: &'static str) {
        let mut h = self.h;
        s.puts_back(self.c.rig, &mut h, b, lies, to, t, long, sound);
        self.h = h;
    }
    /// The hand has a thing from above and from behind, by such a place on it. (In the space of the thing, which stands like that.)
    fn from_above(stands: Affine3A, p: Vec3) -> Affine3A {
        let inv = stands.inverse();
        lies_in(HAND * 0.84, inv.transform_point3(p), inv.transform_vector3(V(0.14, -0.86, -0.48).normalize()), inv.transform_vector3(Vec3::X))
    }
    /// What lies on the cloth is taken by the padded hand, and laid on the back of the horse, as it lay; `mid`: where it is held, measured from where it lies.
    fn takes(&mut self, s: &mut Score, takes: f32, lies_down: f32, up: f32) -> Held {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        let n = s.making(Spot::On(q.root, l.at.into()), l.turn);
        let lay = at(q.at + Vec3::from(l.at), l.turn);
        let mid = q.at + V(FELT[0], FELT[1] + 0.05, 0.02);
        let lies = Self::from_above(lay, mid);
        let over = |d: Vec3| Affine3A::from_translation(d) * lay;
        s.open(&self.h, 0.95, 0.5, Ease::Soft);
        self.carries(s, lies, over(V(-0.02, 0.22, 0.14)), c.b(takes) - 0.45, 1.6, Ease::Soft, [0.0, 0.10, 0.0]);
        self.carries(s, lies, lay, c.b(takes) - 0.06, 0.38, Ease::Oil, [0.0; 3]);
        s.open(&self.h, 0.30, 0.2, Ease::Soft);
        s.sound(c.b(takes), "arm.mill.glove", Spot::thing(n), 0.45, 0.95);
        self.h.t = self.h.t.max(c.b(takes) + 0.05);
        { let mut h = self.h; s.takes_as_it_is(c.rig, &mut h, n, lies); self.h = h; }
        let on = Affine3A::from_translation(Vec3::from(HORSE) + Vec3::Y * up - mid) * lay;
        self.carries(s, lies, over(V(0.0, 0.32, 0.06)), c.b(takes) + 0.55, 0.5, Ease::Out, [0.0; 3]);
        self.carries(s, lies, Affine3A::from_translation(Vec3::Y * 0.14) * on, c.b(lies_down) - 0.30, beats(lies_down - takes) - 0.9, Ease::Soft, [0.0, 0.10, 0.0]);
        self.carries(s, lies, on, c.b(lies_down), 0.28, Ease::Oil, [0.0; 3]);
        s.sound(c.b(lies_down), "arm.mill.felt", Spot::At(HORSE.into()), 0.40, 0.9);
        let (p, r) = parts(on);
        s.lay(n, c.b(lies_down) + 0.05, 0.02, Spot::At(p), r, Ease::Line, [0.0; 3]);
        self.lets_go(s, c.b(lies_down) + 0.08);
        if c.awake() { s.sees(0, c.b(takes) - 0.2, Some(Spot::thing(n))); }
        self.looks(s, c.b(lies_down) - 0.2, 0.0, 9.0);
        Held { n, lay, lies, on }
    }
    /// The hand draws back from wherever it is.
    fn lets_go(&mut self, s: &mut Score, t: f32) {
        self.h.t = self.h.t.max(t);
        s.open(&self.h, 0.95, 0.2, Ease::Out);
        let up = s.told(&self.h).off([-0.26, 0.34, 0.18]);
        s.to(&mut self.h, up, 0.6, Ease::Out);
    }
    /// From the horse back to the cloth, and with everything that has been sewn on to it: from that second on that is a part of what is drawn. Says when.
    fn gives_back(&mut self, s: &mut Score, h: &Held, takes: f32, beat: f32, gone: &[Id]) -> f32 {
        let c = self.c;
        self.h.t = self.h.t.max(c.b(takes) - 1.3);
        self.carries(s, h.lies, Affine3A::from_translation(V(0.0, 0.10, 0.03)) * h.on, c.b(takes) - 0.25, 1.0, Ease::Soft, [0.0; 3]);
        self.carries(s, h.lies, h.on, c.b(takes), 0.24, Ease::Oil, [0.0; 3]);
        s.open(&self.h, 0.30, 0.15, Ease::Soft);
        { let mut a = self.h; a.t = a.t.max(c.b(takes) + 0.05); s.takes_as_it_is(c.rig, &mut a, h.n, h.lies); self.h = a; }
        self.carries(s, h.lies, Affine3A::from_translation(V(0.0, 0.26, -0.04)) * h.on, c.b(takes) + 0.6, 0.5, Ease::Out, [0.0; 3]);
        self.carries(s, h.lies, Affine3A::from_translation(V(0.0, 0.18, 0.06)) * h.lay, c.b(beat) - 0.32, beats(beat - takes) - 0.95, Ease::Soft, [0.0, 0.10, 0.0]);
        self.carries(s, h.lies, h.lay, c.b(beat), 0.30, Ease::Oil, [0.0; 3]);
        let t = c.b(beat);
        s.sound(t, "arm.mill.felt", c.q.on([-0.17, 0.8, 0.0]), 0.42, 1.0);
        let (p, r) = parts(h.lay);
        s.lay(h.n, t + 0.03, 0.02, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        for b in gone { s.shown(*b, t + 0.10, 0.05, false); }
        self.h.t = self.h.t.max(t + 0.1);
        s.open(&self.h, 0.95, 0.2, Ease::Out);
        let up = s.told(&self.h).off([-0.10, 0.30, 0.22]);
        s.to(&mut self.h, up, 0.5, Ease::Out);
        if c.awake() { s.sees(0, t, Some(Spot::thing(h.n))); }
        s.deed(t + 0.12, Deed::Serve(c.stop()));
        t + 0.2
    }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        let c = self.c;
        for h in &mut self.a { h.t = h.t.max(t - 0.4); s.home(h, 1.5); }
        self.h.t = self.h.t.max(t - 0.2);
        s.home(&mut self.h, 1.5);
        self.looks(s, t, 0.0, 0.0);
        s.go(c.id("dummy"), Dof::RY, t, 1.4, 208.0, Ease::Soft);
        // (behind everything that has been used stands another)
        for b in ["pouch", "cell", "can"] { let (p, q) = parts(made_at(c.rig, c.id(b))); s.shown(c.id(b), t, 0.05, false); s.rides(c.rig, c.id(b), t + 0.1, 0.02, Spot::At(p), q, Ease::Line, [0.0; 3]); s.shown(c.id(b), t + 0.3, 0.2, true); }
        s.say(t + 0.7, Voice::Staff, "next");
        c.q.goes(s, c.rig, t + beats(1.4));
    }

    // ------------------------------------------------------------- the awls

    /// One of them goes in there at `t`, on the beat or off it, and draws the thread after it.
    fn pierces(&mut self, s: &mut Score, i: usize, p: Spot, t: f32, inward: Vec3, loud: f32, pitch: f32) {
        let x = if i == 0 { -1.0f32 } else { 1.0 };
        let way = (inward + V(-x * 0.42, 0.0, 0.0)).normalize();
        let h = &mut self.a[i];
        s.point(h, Way::Dir(way), 0.4);
        s.by(h, t - 0.10, 0.55, p.off((-way * 0.10).into()), Ease::Soft, [x * 0.04, 0.05, -0.02]);
        s.by(h, t, 0.09, p, Ease::Hit, [0.0; 3]);
        s.sound(t, "arm.mill.awl", p, loud, pitch);
        s.by(h, t + 0.16, 0.10, p.off((-way * 0.05).into()), Ease::Out, [0.0; 3]);
        s.by(h, t + 0.50, 0.32, p.off([x * 0.22, 0.24, -0.06]), Ease::Out, [0.0; 3]);
        self.run[i] += 34.0;
        s.go(self.c.id(&format!("reel{i}")), Dof::RX, t + 0.02, 0.40, self.run[i], Ease::Out);
    }
    /// A seam: so many stitches along a line, a stitch to every `every` beats, the two of them by turns. Says when the last is in.
    #[allow(clippy::too_many_arguments)]
    fn sews(&mut self, s: &mut Score, line: &dyn Fn(f32) -> (Spot, Quat), first: usize, n: usize, from: f32, every: f32, inward: Vec3, loud: f32) -> f32 {
        let c = self.c;
        let lead = s.dice.below(2);
        // (the thread may break; then that stitch is made a second time, across the first)
        let breaks = if n >= 8 && s.dice.chance(0.45) { s.dice.int(3, n as i32 - 4) as usize } else { usize::MAX };
        let last = if breaks < n { n - 2 } else { n.max(2) - 1 };
        let keeps = rhythm(&mut s.dice);
        for k in 0..n {
            let t = c.b(from + every * (k as f32 + 0.7 * keeps[k % 4]));
            let (p, mut q) = line(if n > 1 { (if k > breaks { k - 1 } else { k }) as f32 / last as f32 } else { 0.5 });
            if breaks < n && k == breaks + 1 { q *= Quat::from_rotation_y(0.9); }
            let pitch = 0.96 + 0.08 * ((k * 5) % 4) as f32 / 3.0;
            self.pierces(s, (lead + k) % 2, p, t, inward, loud, pitch);
            let b = c.id(&format!("stitch{}", (first + k) % STITCHES));
            s.rides(c.rig, b, 0.0, 0.0, p, q, Ease::Line, [0.0; 3]);
            s.shown(b, t + 0.05, 0.04, true);
            if k == breaks {
                // (the reel runs back a turn, and the other one is at it already)
                let i = (lead + k) % 2;
                s.sound(t + 0.13, "arm.mill.snip", p, 0.45, 0.8);
                s.sound(t + 0.15, "arm.mill.twang", p, 0.30, 1.9);
                self.run[i] -= 150.0;
                s.go(c.id(&format!("reel{i}")), Dof::RX, t + 0.14, 0.35, self.run[i], Ease::Out);
                self.winces(s, t + 0.13, 0.15);
            }
        }
        c.b(from + every * (n.max(1) - 1) as f32)
    }
    fn stitches(&self, from: usize, to: usize) -> Vec<Id> {
        (from..to).map(|i| self.c.id(&format!("stitch{i}"))).collect()
    }
    /// An awl sticks a light thing up, and lays it there at `t`.
    #[allow(clippy::too_many_arguments)]
    fn lifts(&mut self, s: &mut Score, i: usize, b: Id, from: Affine3A, by: Vec3, to: (Spot, Quat), t: f32, long: f32, sound: &'static str, arc: [f32; 3]) {
        let c = self.c;
        let x = if i == 0 { -1.0f32 } else { 1.0 };
        let way = V(-x * 0.22, -0.90, -0.36).normalize();
        let (p, q) = parts(from);
        let takes = t - long;
        let h = &mut self.a[i];
        h.t = h.t.max(takes - 0.9);
        s.point(h, Way::Dir(way), 0.6);
        s.by(h, takes - 0.12, 0.7, Spot::At(p + q * by - way * 0.12), Ease::Soft, [0.0, 0.08, 0.0]);
        s.by(h, takes, 0.10, Spot::At(p + q * by), Ease::Hit, [0.0; 3]);
        s.sound(takes, "arm.mill.awl", Spot::At(p), 0.30, 1.15);
        // (it swings along, hanging from the point)
        let (there, turn) = to;
        s.by(h, t, long - 0.04, there.off((turn * by).into()), Ease::Soft, arc);
        s.rides(c.rig, b, takes + 0.02, long - 0.02, there, turn, Ease::Soft, arc);
        s.sound(t, sound, there, 0.55, 1.0);
        s.by(h, t + 0.45, 0.35, there.off([x * 0.24, 0.30, -0.04]), Ease::Out, [0.0; 3]);
    }

    // ------------------------------------------------------------- a plain saddle

    /// *A plain saddle.* Saddle, tyres, leather round the grips. The padded hand takes her head out of the cup; the ring on the stem shuts under it, and she looks ahead, over the wheel.
    fn saddle(&mut self, s: &mut Score) -> f32 {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        let _work = s.making(Spot::On(q.root, l.at.into()), l.turn);
        let horse = Vec3::from(HORSE);
        self.waits(s, 0.3, 11.0);
        // ---- the stem into the clamp; it looks to the fire
        let (stem, seat) = (c.id("stem"), c.id("seat"));
        let ahead = Quat::from_rotation_y(-FRAC_PI_2);
        s.shown(stem, 0.0, 0.0, true);
        s.shown(seat, 0.0, 0.0, true);
        let stood = at(horse + V(0.30, 0.005, 0.0), ahead);
        let grip = lies_in(HAND * 0.84, V(0.0, 0.10, 0.0), V(0.35, -0.80, -0.48).normalize(), Vec3::X);
        for (n, x) in [("half.l", -1.0f32), ("half.r", 1.0)] { s.set(c.id(n), Dof::RY, x * 74.0); }
        self.fetches(s, stem, grip, made_at(c.rig, stem), c.b(1.0), 1.6, "arm.mill.poise");
        self.puts(s, stem, grip, stood, c.b(3.0), 1.7, "arm.mill.hook_home");
        s.say(c.b(3.4), Voice::Victim, "what is that for");
        // ---- the saddle behind it, and five stitches
        let sat = at(horse + V(-0.16, 0.085, 0.0), ahead);
        self.lifts(s, 0, seat, made_at(c.rig, seat), V(0.0, 0.03, 0.02), (Spot::At(parts(sat).0), ahead), c.b(5.0), 1.3, "arm.mill.felt", [0.0, 0.25, -0.10]);
        let line = |u: f32| (Spot::At(horse + V(-0.30 + 0.17 * u, 0.112 - 0.012 * (u * 2.0 - 1.0).powi(2), -0.055)), Quat::from_rotation_x(-0.5));
        let sewn = 4 + s.dice.below(3);
        self.sews(s, &line, 0, sewn, 6.0, 0.5, V(0.0, -0.80, 0.58), 0.34);
        s.say(c.b(6.4), Voice::Victim, "somebody will sit on that");
        // ---- two wheels that have come up with her get their tyres; they stand at either end of the horse
        let first = s.dice.sign();
        for (i, x) in [first, -first].into_iter().enumerate() {
            let t = c.b(9.0 + 1.5 * i as f32);
            let tyre = c.id(&format!("tyre{i}"));
            let to = horse + V(x * 0.98, -0.36, 0.0);
            s.rides(c.rig, tyre, 0.0, 0.0, Spot::At(to + V(x * 0.30, 0.55, -0.55)), Quat::from_rotation_y(0.5 * x), Ease::Line, [0.0; 3]);
            s.shown(tyre, t - 0.95, 0.10, true);
            s.rides(c.rig, tyre, t - 0.9, 0.9, Spot::At(to), Quat::IDENTITY, Ease::Soft, [0.0, 0.10, 0.0]);
            let h = &mut self.a[1 - i];
            s.point(h, Way::Dir(V(x * 0.60, -0.70, -0.38).normalize()), 0.7);
            s.by(h, t - 0.9, 0.8, Spot::At(to + V(x * 0.30, 0.90, -0.55)), Ease::Soft, [0.0; 3]);
            s.by(h, t, 0.86, Spot::At(to + V(0.0, 0.352, 0.0)), Ease::Soft, [0.0, 0.10, 0.0]);
            s.sound(t, "arm.mill.strap", Spot::At(to), 0.50, 0.7);
            s.sound(t + 0.3, "arm.mill.hiss", Spot::At(to), 0.30, 1.4);
            s.by(h, t + 0.6, 0.45, Spot::At(to + V(-x * 0.20, 0.72, -0.05)), Ease::Out, [0.0; 3]);
            s.home(h, 1.0);
        }
        self.looks(s, c.b(11.0), -24.0, 12.0);
        // ---- her head. The lock, the leads; and it is in a hand. (The lamp turns away before that, and looks where she is going to look)
        self.lamp_to(s, c.b(18.0), -158.0, 0.0);
        // (where it stands as long as it stands in the clamp: the hand is worked out before what it holds)
        let ring = Spot::At(stood.transform_point3(V(0.0, 0.262, 0.0)));
        let takes = c.b(13.7);
        let head = if q.she { Some(self.lifts_head(s, takes)) } else { None };
        let t = c.b(27.0);
        if let Some(n) = head {
            // (slowly, and up over the cloth, so that she sees all of it from there)
            let up = q.there([-0.08, 1.92, 0.16]);
            s.lay(n, takes + 0.05, beats(3.6), Spot::At(up), Quat::from_rotation_y(-1.15), Ease::Soft, [0.0; 3]);
            s.lay(n, c.b(18.4), beats(2.6), Spot::At(horse + V(-0.05, 0.86, -0.16)), Quat::from_rotation_y(-1.4), Ease::Soft, [0.0, 0.05, 0.0]);
            s.lay(n, c.b(23.0), beats(2.0), ring.off([0.0, 0.18, 0.0]), ahead, Ease::Soft, [0.0; 3]);
            s.lay(n, c.b(25.8), beats(1.0), ring, ahead, Ease::Oil, [0.0; 3]);
            s.point(&self.h, Way::Dir(V(0.42, -0.80, -0.42).normalize()), 2.0);
            s.by(&mut self.h, takes + 0.10, 0.05, Spot::Thing(n, V(0.0, 0.03, 0.045)), Ease::Line, [0.0; 3]);
            self.h.t = self.h.t.max(t);
            if c.awake() { s.sees(0, c.b(15.0), Some(q.over_there())); s.sees(0, c.b(17.6), Some(Spot::At(horse))); s.sees(0, c.b(20.4), Some(ring)); s.sees(0, c.b(24.0), Some(Spot::At(horse + V(3.0, 0.4, 0.0)))); }
            s.say(c.b(15.2), Voice::Victim, "lifted");
            s.say(c.b(19.4), Voice::Victim, "from above");
        } else { s.by(&mut self.h, c.b(25.0), 2.0, ring.off([-0.10, 0.10, 0.10]), Ease::Soft, [0.0; 3]); }
        // ---- the ring shuts, on the beat; and from there she looks ahead
        for (n, x) in [("half.l", -1.0f32), ("half.r", 1.0)] { s.go(c.id(n), Dof::RY, t - 0.22, 0.22, 0.0, Ease::Hit); let _ = x; }
        s.sound(t, "arm.mill.hook_home", ring, 0.80, 1.05);
        s.sound(t + 0.03, "arm.mill.collar", ring, 0.60, 1.0);
        s.cue(t, What::Dread(0.6));
        if let Some(n) = head {
            s.deed(t, Deed::Fit(n));
            if c.awake() { s.sees(0, t + 0.4, Some(Spot::At(horse + V(3.4, 0.30, -0.10)))); for e in 0..2 { s.lid(0, e, t, 0.08, Some(1.25)); s.lid(0, e, t + 1.8, 0.5, None); } s.fight(0, t, 0.3, 0.75); s.fight(0, t + 1.6, 1.2, 0.35); }
        }
        self.lets_go(s, t + 0.25);
        self.asks(s, c.b(28.4), "high enough");
        s.say(c.b(30.0), Voice::Victim, "high enough for you");
        // ---- three leads into the stem; the lamp; and does it stop? Twice
        let (mut leads, keeps) = ([0usize, 1, 2], rhythm(&mut s.dice));
        s.dice.shuffle(&mut leads);
        for (i, k) in leads.into_iter().enumerate() {
            let n = 32.6 + i as f32 + 0.6 * keeps[i];
            let p = Spot::On(stem, V(0.018 * (k as f32 - 1.0), 0.205, 0.024));
            self.pierces(s, i % 2, p, c.b(n), V(0.0, -0.75, 0.60), 0.20, 1.3);
            s.sound(c.b(n), "arm.mill.plug", p, 0.50, 1.0 + 0.1 * i as f32);
        }
        for h in &mut self.a { h.t = h.t.max(c.b(35.4)); s.home(h, 1.3); }
        let lamp = c.id("headlamp");
        s.go(lamp, Dof::Heat, c.b(36.0), 0.08, 0.85, Ease::Hit);
        s.sound(c.b(36.0), "arm.mill.switch", Spot::On(lamp, Vec3::ZERO), 0.45, 1.3);
        s.say(c.b(36.4), Voice::Victim, "a lamp");
        // (one, and the other; or one of them once more, because it had squealed)
        let stops: &[(f32, usize)] = [&[(38.0f32, 0usize), (40.0, 1)][..], &[(38.0, 1), (40.0, 0)], &[(37.6, 0), (38.9, 0), (40.2, 1)], &[(37.6, 1), (39.0, 0), (40.2, 0)]][s.dice.below(4)];
        for (n, i) in stops.iter().copied() {
            let w = c.id(&format!("tyre{i}"));
            s.go(w, Dof::RZ, c.b(n - 1.1), beats(1.1), -520.0, Ease::In);
            s.hum_to(c.b(n - 1.1), beats(1.1), "arm.on.mill.wheel", Spot::On(w, Vec3::ZERO), [0.10, 0.30], [0.9, 1.6]);
            s.sound(c.b(n), "arm.mill.squeak", Spot::On(w, Vec3::ZERO), 0.50, 0.8 + 0.1 * i as f32);
            s.go(w, Dof::RZ, c.b(n), 0.12, -545.0, Ease::Out);
        }
        s.say(c.b(38.5), Voice::Victim, "the brake");
        self.lamp_to(s, c.b(42.4), 0.0, 0.0);
        // ---- off the horse with it, and to the table, where the rest of it is
        let gone: Vec<Id> = vec![stem, seat, c.id("tyre0"), c.id("tyre1")];
        self.fetches(s, stem, grip, stood, c.b(40.8), 1.1, "arm.mill.glove");
        let place = q.at + V(0.02, FELT[1] + 0.02, 0.0);
        self.carries(s, grip, Affine3A::from_translation(V(0.0, 0.26, 0.10)) * at(place, ahead), c.b(42.6) - 0.3, beats(1.6), Ease::Soft, [0.0, 0.16, 0.0]);
        self.carries(s, grip, at(place, ahead), c.b(42.6), 0.28, Ease::Oil, [0.0; 3]);
        s.sound(c.b(42.6), "arm.mill.felt", q.on([0.0, 0.8, 0.0]), 0.45, 0.9);
        if let Some(n) = head { s.lay(n, c.b(40.7), 0.02, Spot::On(stem, V(0.0, 0.262, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]); }
        for b in self.stitches(0, sewn).into_iter().chain([seat, c.id("tyre0"), c.id("tyre1")]) { s.shown(b, c.b(42.6) + 0.1, 0.10, false); }
        if let Some(n) = head { let p = place + V(0.0, 0.262, 0.0); s.lay(n, c.b(42.6) + 0.02, 0.02, Spot::On(q.root, p - q.at), ahead, Ease::Line, [0.0; 3]); }
        s.shown(gone[0], c.b(42.6) + 0.12, 0.05, false);
        s.go(lamp, Dof::Heat, c.b(42.6) + 0.1, 0.1, 0.0, Ease::Line);
        s.open(&self.h, 0.95, 0.2, Ease::Out);
        s.deed(c.b(42.6) + 0.15, Deed::Serve(c.stop()));
        c.b(42.6) + 0.3
    }
    /// Her head is lifted out of the cup by the ring of its neck, from behind; from that second on it is a thing in a hand. Says which.
    fn lifts_head(&mut self, s: &mut Score, t: f32) -> u8 {
        let (c, q) = (self.c, self.c.q);
        let n = s.thing(q.cup(c.rig), cradle::faces_fire());
        s.point(&self.h, Way::Dir(V(-0.24, -0.78, -0.58).normalize()), 1.0);
        s.open(&self.h, 0.95, 0.4, Ease::Out);
        let hold = q.cup(c.rig).off([-0.03, 0.03, 0.04]);
        s.by(&mut self.h, t - 0.4, 1.7, hold, Ease::Soft, [0.0, 0.18, 0.05]);
        s.open(&self.h, 0.16, 0.2, Ease::Soft);
        s.sound(t - 0.3, "arm.mill.glove", q.cup(c.rig), 0.5, 1.0);
        s.go(q.lock, Dof::RY, t - 0.45, 0.35, -90.0, Ease::Hit);
        s.sound(t - 0.33, "arm.mill.keyturn", q.cup(c.rig), 0.45, 1.1);
        for i in 0..3 { for l in 0..3 { s.shown(c.id(&format!("cradle.lead.a{i}.{l}")), t - 0.12 + 0.03 * i as f32, 0.10, false); } s.sound(t - 0.12 + 0.1 * i as f32, "arm.mill.unplug", q.cup(c.rig), 0.45, 1.0 + 0.1 * i as f32); }
        s.deed(t, Deed::Off(Part::Head, n));
        s.parted(0, t, 0.0, Spot::thing(n), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        self.winces(s, t, 0.35);
        // (what sits there does not hear her any more)
        for p in [Part::Torso, Part::ArmL, Part::ArmR, Part::LegL, Part::LegR] { s.numbs(0, p, t, true); }
        n
    }

    // ------------------------------------------------------------- the same coat

    /// *The same coat.* Eight cuts; eight gores swing over the ribs, two beats each; the fifth is the one with the pocket. And the buttons round the edge.
    fn canopy(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let l = cradle::lies(c.kind);
        let work = s.making(Spot::On(c.q.root, l.at.into()), l.turn);
        for b in coat_of(c.rig) { s.shown(b, 0.0, 0.0, true); }
        self.waits(s, 0.3, 5.4);
        if c.awake() { s.sees(0, c.b(1.0), Some(Spot::At(Vec3::from(PEG) - Vec3::Y * 0.4))); }
        s.say(c.b(1.6), Voice::Victim, "my coat");
        self.asks(s, c.b(3.2), "the same coat");
        // ---- the ribs go up, on the back of the horse
        let frame = c.id("frame");
        s.shown(frame, c.b(3.6), 0.05, true);
        s.go(frame, Dof::Wide, 0.0, 0.01, -0.88, Ease::Line);
        s.go(frame, Dof::Wide, c.b(4.4), 0.35, 0.0, Ease::Snap);
        s.sound(c.b(4.4), "arm.mill.umbrella", Spot::At(TOP.into()), 0.50, 1.25);
        self.pierces(s, 1, Spot::At(Vec3::from(TOP) + Vec3::Y * 0.03), c.b(4.3), V(0.0, -0.85, 0.40), 0.12, 1.4);
        // ---- eight cuts, from the outside inwards. (Which of the eight pieces of the coat becomes which gore: the one with the pocket is the fifth)
        // (the lamp bends down, for what is made over the ribs is made over it as well: it shines through the cloth)
        self.lamp_to(s, c.b(4.8), 0.0, 21.0);
        self.lamp_to(s, c.b(43.4), 0.0, 0.0);
        let peg = Vec3::from(PEG);
        let order: [usize; 8] = if s.dice.chance(0.5) { [4, 7, 5, 6, 2, 0, 3, 1] } else { [7, 4, 6, 5, 0, 2, 1, 3] };
        let keeps = rhythm(&mut s.dice);
        let heap = Vec3::from(HORSE) + V(0.0, 0.020, -0.02);
        for (n, piece) in order.into_iter().enumerate() {
            let t = c.b(6.0 + 1.5 * n as f32 + 0.6 * keeps[n % 4]);
            let i = n % 2;
            let a = -0.165 + 0.110 * (piece % 4) as f32;
            let (top, hem) = (peg + V(a, -0.10, -0.08), peg + V(a * 1.22, -0.90, -0.10));
            // down along it, and it is off
            let h = &mut self.a[i];
            s.point(h, Way::Dir(V(0.42, -0.36, 0.83).normalize()), 0.5);
            s.by(h, t - 0.62, 0.55, Spot::At(top), Ease::Soft, [0.0, 0.08, -0.10]);
            s.by(h, t, 0.60, Spot::At(hem), Ease::Oil, [0.0; 3]);
            s.hum_to(t - 0.60, 0.58, "arm.on.mill.brush", Spot::At(top.lerp(hem, 0.5)), [0.14, 0.24], [1.3, 1.7]);
            s.sound(t, "arm.mill.snip", Spot::At(hem), 0.55, 0.9 + 0.04 * (n % 3) as f32);
            self.winces(s, t, if n == 0 { 0.35 } else { 0.10 });
            s.shown(c.id(&format!("coat.{piece}")), t + 0.02, 0.03, false);
            if piece == 1 { for j in 0..5 { s.shown(c.id(&format!("fast{j}")), t + 0.02, 0.03, false); } }
            // (from there on it is a gore, over an awl; and lies on the heap)
            let g = c.id(&format!("gore{n}"));
            s.rides(c.rig, g, 0.0, 0.0, Spot::At(top + V(0.0, -0.10, -0.02)), Quat::from_rotation_x(-1.45), Ease::Line, [0.0; 3]);
            s.shown(g, t + 0.02, 0.03, true);
            let lies = heap + V(-0.30 + 0.085 * n as f32, 0.006 * n as f32, 0.18);
            s.rides(c.rig, g, t + 0.05, 0.75, Spot::At(lies), Quat::from_rotation_y(0.10 * (n % 3) as f32 - 0.1) * Quat::from_rotation_x(0.10), Ease::Soft, [0.0, 0.22, -0.18]);
            let h = &mut self.a[i];
            s.by(h, t + 0.80, 0.72, Spot::At(lies + V(0.0, 0.02, -0.06)), Ease::Soft, [0.0, 0.22, -0.18]);
            s.sound(t + 0.80, "arm.mill.felt", Spot::At(lies), 0.18, 1.3);
        }
        s.shown(c.id("coat"), c.b(17.6), 0.25, false);
        s.say(c.b(8.4), Voice::Victim, "cut up");
        self.asks(s, c.b(12.6), "only turned it");
        s.say(c.b(15.6), Voice::Victim, "what was in it");
        // ---- eight gores, two beats each: those behind first, and the fifth straight in front
        let places: [f32; 8] = [180.0, 135.0, -135.0, 90.0, 0.0, -90.0, 45.0, -45.0];
        for (n, deg) in places.into_iter().enumerate() {
            let t = c.b(19.0 + 2.0 * n as f32);
            let g = c.id(&format!("gore{n}"));
            let turn = Quat::from_rotation_y(deg.to_radians());
            let i = if deg > 0.0 { 0 } else { 1 };
            // (whichever has just made the stitch at the last one and is wanted for this one is quick about both)
            let quick = |n: usize| n > 0 && n < places.len() && (places[n] > 0.0) != (places[n - 1] > 0.0);
            let from = at(heap + V(-0.30 + 0.085 * n as f32, 0.006 * n as f32, 0.18), Quat::from_rotation_x(0.10));
            let by = V(0.0, -0.10, -0.38);
            self.lifts(s, i, g, from, by, (Spot::At(TOP.into()), turn), t, if quick(n) { 0.80 } else { 1.05 }, "arm.mill.gore", [0.0, 0.42, -0.05]);
            // (a stitch where it meets the next)
            let rim = Vec3::from(TOP) + turn * V(-0.20, -0.115, -0.44);
            let when = if quick(n + 1) { s.dice.range(0.36, 0.45) } else { s.dice.range(0.62, 0.95) };
            self.pierces(s, 1 - i, Spot::At(rim), t + beats(when), V(0.0, -0.90, 0.35), 0.28, 1.1);
            if n == 4 {
                s.cue(t, What::Dread(0.5));
                s.sound(t, "arm.mill.pocket", Spot::At(Vec3::from(TOP) + V(0.0, -0.05, -0.35)), 0.45, 1.0);
                if c.awake() { s.sees(0, t - 0.8, Some(Spot::At(Vec3::from(TOP) + V(0.0, -0.05, -0.35)))); s.lips(0, t + 0.4, 0.2, Some(0.3)); s.lips(0, t + 1.5, 0.5, None); }
                s.say(t + 0.9, Voice::Victim, "the pocket");
                if s.dice.chance(0.5) { s.say(t + 2.4, Voice::Watcher, "a coat"); }
            }
        }
        s.say(c.b(22.0), Voice::Victim, "the lining");
        self.waits(s, 29.0, 34.0);
        // ---- the buttons, round the edge
        for i in 0..CUTS {
            let t = c.b(35.0 + 0.5 * i as f32);
            let b = c.id(&format!("button{i}"));
            let (p, _) = parts(made_at(c.rig, b));
            self.pierces(s, i % 2, Spot::At(p), t, V(0.0, -0.80, 0.50), 0.22, 1.25);
            s.shown(b, t, 0.03, true);
            s.sound(t + 0.01, "arm.mill.button", Spot::At(p), 0.38, 1.0 + 0.03 * i as f32);
        }
        s.say(c.b(37.0), Voice::Victim, "all the buttons");
        // ---- shut: it falls together round its stick, is fetched, and is on what it belongs to
        let shut = c.b(40.4);
        for (n, deg) in places.into_iter().enumerate() {
            let g = c.id(&format!("gore{n}"));
            let turn = Quat::from_rotation_y(deg.to_radians());
            s.rides(c.rig, g, shut - 0.40, 0.42, Spot::At(TOP.into()), turn * Quat::from_rotation_x(-1.16), Ease::Soft, [0.0; 3]);
            s.go(g, Dof::Wide, shut - 0.40, 0.42, -0.55, Ease::Soft);
        }
        for i in 0..CUTS { let b = c.id(&format!("button{i}")); let a = (i as f32 + 0.5) / CUTS as f32 * TAU; s.rides(c.rig, b, shut - 0.40, 0.42, Spot::At(Vec3::from(TOP) + V(-a.sin() * 0.075, -0.52, -a.cos() * 0.075)), Quat::from_rotation_y(a), Ease::Soft, [0.0; 3]); }
        s.go(frame, Dof::Wide, shut - 0.40, 0.42, -0.90, Ease::Soft);
        s.sound(shut, "arm.mill.furl", Spot::At(TOP.into()), 0.55, 1.1);
        let grip = lies_in(HAND * 0.84, V(0.0, -0.42, 0.0), V(0.30, -0.52, -0.80).normalize(), Vec3::X);
        let up = at(TOP.into(), Quat::IDENTITY);
        self.fetches(s, frame, grip, up, c.b(41.8), 1.4, "arm.mill.glove");
        let mut with: Vec<Id> = (0..CUTS).map(|n| c.id(&format!("gore{n}"))).collect();
        with.extend((0..CUTS).map(|i| c.id(&format!("button{i}"))));
        for b in &with { let (p, q) = s_told(s, *b); s.rides(c.rig, *b, c.b(41.8), 0.03, Spot::On(frame, p - Vec3::from(TOP)), q, Ease::Line, [0.0; 3]); }
        // (from corner to corner of the cloth: as the thing lies there)
        let (p, r) = parts(at(c.q.at + Vec3::from(l.at), l.turn));
        let lies = at(p + r * V(0.0, 0.88, 0.0) + V(0.0, 0.03, 0.0), r);
        self.carries(s, grip, Affine3A::from_translation(V(0.0, 0.24, 0.14)) * lies, c.b(44.0) - 0.35, beats(1.9), Ease::Soft, [0.0, 0.12, 0.0]);
        self.carries(s, grip, lies, c.b(44.0), 0.32, Ease::Oil, [0.0; 3]);
        s.sound(c.b(44.0), "arm.mill.snick", Spot::thing(work), 0.55, 0.8);
        for b in with.into_iter().chain([frame]) { s.shown(b, c.b(44.0) + 0.10, 0.06, false); }
        self.lets_go(s, c.b(44.0) + 0.1);
        s.deed(c.b(44.0) + 0.12, Deed::Serve(c.stop()));
        if c.awake() { s.sees(0, c.b(44.0), Some(Spot::thing(work))); }
        s.say(c.b(45.0), Voice::Victim, "it will rain on it");
        c.b(45.4)
    }

    // ------------------------------------------------------------- straps, a cap, baskets, a net, a bag, a grip

    /// *Straps and felt.* Four buckles, a pouch, oil, a fresh cell; and it is tried on: a dummy as large as whoever has ordered goes round once, and she sees it from behind.
    fn straps(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let h = self.takes(s, 0.8, 3.4, 0.06);
        self.waits(s, 1.6, 5.4);
        let horse = Vec3::from(HORSE);
        let mut order = [0usize, 1, 2, 3];
        s.dice.shuffle(&mut order);
        for i in 0..4 {
            let j = order[i];
            let n = 6.0 + 4.0 * i as f32;
            let (strap, pin, tongue) = (c.id(&format!("strap{i}")), c.id(&format!("pin{i}")), c.id(&format!("tongue{i}")));
            s.shown(strap, 0.0, 0.0, true);
            // (one over either end of it, and two across)
            let p = horse + V([-0.21f32, 0.21, -0.075, 0.075][j], 0.105, [-0.075f32, -0.075, -0.115, -0.115][j]);
            let q = Quat::from_rotation_y([1.35f32, 1.80, 1.52, 1.62][j]) * Quat::from_rotation_z(-0.30);
            // (the first is there already; the others the padded hand brings, while the two of them are still at the last)
            if i == 0 { self.lifts(s, 0, strap, made_at(c.rig, strap), V(-0.08, 0.006, 0.0), (Spot::At(p), q), c.b(n - 1.5), 0.85, "arm.mill.felt", [0.0, 0.20, -0.12]); }
            else {
                let hold = lies_in(HAND * 0.86, V(-0.04, 0.004, 0.0), V(0.06, -0.985, -0.16).normalize(), Vec3::X);
                self.fetches(s, strap, hold, made_at(c.rig, strap), c.b(n - 2.5), 1.1, "arm.mill.glove");
                self.puts(s, strap, hold, at(p, q), c.b(n - 1.2), beats(1.3), "arm.mill.felt");
            }
            // ---- through, back, and the pin finds its hole
            s.set(tongue, Dof::X, 0.055);
            s.go(tongue, Dof::X, c.b(n - 1.1), 0.45, 0.012, Ease::Oil);
            s.go(tongue, Dof::X, c.b(n) - 0.18, 0.12, -0.012, Ease::Hit);
            s.go(tongue, Dof::X, c.b(n) - 0.04, 0.10, 0.0, Ease::Out);
            s.set(pin, Dof::RZ, 62.0);
            s.go(pin, Dof::RZ, c.b(n) - 0.05, 0.06, 0.0, Ease::Hit);
            self.pierces(s, 1 - i % 2, Spot::On(strap, V(0.05, 0.004, 0.0)), c.b(n) - 0.02, V(0.0, -0.80, 0.55), 0.10, 1.4);
            s.sound(c.b(n), "arm.mill.strap", Spot::On(strap, Vec3::ZERO), 0.60, 0.95 + 0.04 * i as f32);
            self.winces(s, c.b(n), 0.22);
            // two stitches, so that it stays
            let at_ = |u: f32| (Spot::On(strap, V(-0.045 - 0.05 * u, 0.0045, 0.0)), Quat::IDENTITY);
            self.sews(s, &at_, 2 * i, 2, n + 1.0, 0.5, V(0.0, -0.80, 0.55), 0.26);
            match i { 0 => s.say(c.b(n) + 0.6, Voice::Victim, "a buckle"), 2 => s.say(c.b(n) + 0.6, Voice::Victim, "somebody's back"), _ => {} }
        }
        self.waits(s, 11.0, 17.0);
        // ---- a pouch; oil; a cell
        let (pouch, can, cell) = (c.id("pouch"), c.id("can"), c.id("cell"));
        let bag_hold = lies_in(HAND * 0.86, V(0.0, 0.05, 0.0), V(0.10, -0.96, -0.26).normalize(), Vec3::X);
        self.fetches(s, pouch, bag_hold, made_at(c.rig, pouch), c.b(18.4), 1.1, "arm.mill.glove");
        self.puts(s, pouch, bag_hold, at(horse + V(0.15, 0.10, -0.150), Quat::from_rotation_x(-0.25)), c.b(20.0), beats(1.6), "arm.mill.felt");
        let line = |u: f32| (Spot::At(horse + V(0.115 + 0.07 * u, 0.142, -0.158)), Quat::IDENTITY);
        self.sews(s, &line, 8, 4, 21.0, 0.5, V(0.0, -0.60, 0.75), 0.28);
        let hold = lies_in(HAND * 0.80, V(0.0, 0.040, 0.0), V(0.35, -0.80, -0.48).normalize(), Vec3::X);
        self.fetches(s, can, hold, made_at(c.rig, can), c.b(22.2), 1.2, "arm.mill.glove");
        let tips = at(horse + V(0.03, 0.36, -0.03), Quat::from_rotation_y(PI) * Quat::from_rotation_x(-1.10));
        self.carries(s, hold, tips, c.b(24.0) - 0.05, beats(1.5), Ease::Soft, [0.0, 0.12, 0.0]);
        s.sound(c.b(24.0), "arm.mill.drip", Spot::At(horse + Vec3::Y * 0.12), 0.45, 1.0);
        s.fx(c.b(24.0) - 0.05, 0.5, Fx::Oil, Spot::On(can, V(0.0, 0.205, -0.085)), [0.0, -1.0, 0.0], 0.5);
        let was = made_at(c.rig, can);
        self.puts(s, can, hold, was, c.b(25.2), beats(1.1), "arm.mill.poise");
        self.lifts(s, 1, cell, made_at(c.rig, cell), V(0.0, 0.05, 0.0), (Spot::At(horse + V(-0.02, 0.10, -0.02)), Quat::from_rotation_z(FRAC_PI_2)), c.b(25.0), 0.9, "arm.mill.plug", [0.0, 0.22, -0.10]);
        s.shown(cell, c.b(25.0) + 0.25, 0.06, false);
        s.say(c.b(25.0) + 0.5, Voice::Victim, "a fresh cell");
        // ---- on to the dummy's back with it; and on the beat that back is turned to her
        let dummy = c.id("dummy");
        let sewn: Vec<Id> = (0..4).map(|i| c.id(&format!("strap{i}"))).chain(self.stitches(0, 12)).chain([pouch]).collect();
        self.h.t = self.h.t.max(c.b(25.3));
        self.carries(s, h.lies, h.on, c.b(25.8), 0.5, Ease::Soft, [0.0, 0.10, 0.0]);
        // (where all of them are is asked before any of them is told to go along: the stitches sit on the straps)
        let told: Vec<(Vec3, Quat)> = sewn.iter().map(|b| s_told_on(s, c.rig, *b)).collect();
        for (b, (p, q)) in sewn.iter().zip(told) { let (p, q) = parts(h.on.inverse() * at(p, q)); s.rides(c.rig, *b, c.b(25.8), 0.02, Spot::Thing(h.n, p), q, Ease::Line, [0.0; 3]); }
        { let mut a = self.h; s.takes_as_it_is(c.rig, &mut a, h.n, h.lies); self.h = a; }
        // (upright, what is outside to the outside)
        let (_, r) = parts(h.on);
        let out = Quat::from_rotation_y(PI) * Quat::from_rotation_x(-FRAC_PI_2);
        let d = Vec3::from(DUMMY) + V(0.0, 1.24, 0.0);
        let back = at(d + V(-0.02, 0.0, -0.19), out * r);
        self.carries(s, h.lies, back, c.b(26.5), beats(0.66), Ease::Soft, [0.0, 0.10, -0.10]);
        let turned = |deg: f32| Quat::from_rotation_y((deg - 208.0).to_radians());
        let on_dummy = |s: &Score, t: f32| { let deg = s.now(dummy, Dof::RY, t); let q = turned(deg).inverse(); let _ = q; };
        on_dummy(s, 0.0);
        // it hangs from there on, and goes round with it
        let (bp, bq) = parts(back);
        let round = Quat::from_rotation_y(208.0f32.to_radians());
        let local = round.inverse() * (bp - (Vec3::from(DUMMY) + V(0.0, 0.80, 0.0)));
        s.lay(h.n, c.b(26.55), 0.03, Spot::On(dummy, local), round.inverse() * bq, Ease::Line, [0.0; 3]);
        self.lets_go(s, c.b(26.55));
        s.go(dummy, Dof::RY, c.b(26.7), beats(0.3), 208.0 + 60.0, Ease::In);
        s.go(dummy, Dof::RY, c.b(27.0), beats(2.0), 208.0 + 360.0, Ease::Out);
        s.sound(c.b(27.0), "arm.mill.turn", Spot::On(dummy, Vec3::ZERO), 0.60, 1.2);
        s.cue(c.b(27.0), What::Dread(0.4));
        if c.awake() { s.sees(0, c.b(26.4), Some(Spot::On(dummy, V(0.0, 0.45, 0.0)))); }
        self.looks(s, c.b(26.6), -40.0, 4.0);
        s.say(c.b(27.0) + 0.9, Voice::Victim, "from behind");
        // ---- off again, and on to the cloth
        self.h.t = self.h.t.max(c.b(29.2));
        self.carries(s, h.lies, back, c.b(30.0), 0.7, Ease::Soft, [0.0, 0.08, -0.08]);
        { let mut a = self.h; s.takes_as_it_is(c.rig, &mut a, h.n, h.lies); self.h = a; }
        self.carries(s, h.lies, Affine3A::from_translation(V(0.0, 0.20, 0.08)) * h.lay, c.b(32.6) - 0.32, beats(2.0), Ease::Soft, [0.0, 0.20, 0.0]);
        self.carries(s, h.lies, h.lay, c.b(32.6), 0.30, Ease::Oil, [0.0; 3]);
        let t = c.b(32.6);
        s.sound(t, "arm.mill.felt", c.q.on([-0.17, 0.8, 0.0]), 0.42, 1.0);
        let (p, r) = parts(h.lay);
        s.lay(h.n, t + 0.03, 0.02, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        for b in sewn { s.shown(b, t + 0.10, 0.05, false); }
        s.deed(t + 0.12, Deed::Serve(c.stop()));
        self.h.t = self.h.t.max(t + 0.1);
        s.open(&self.h, 0.95, 0.2, Ease::Out);
        t + 0.25
    }
    /// *Under the helm.* Leather over a block, seventeen stitches, a strap, two rivets.
    fn cap(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let l = cradle::lies(c.kind);
        let work = s.making(Spot::On(c.q.root, l.at.into()), l.turn);
        self.waits(s, 0.4, 5.6);
        let horse = Vec3::from(HORSE);
        let (block, cap) = (c.id("block"), c.id("cap"));
        let hold = lies_in(HAND * 0.84, V(0.0, 0.13, 0.03), V(0.14, -0.86, -0.48).normalize(), Vec3::X);
        let was = made_at(c.rig, block);
        self.fetches(s, block, hold, was, c.b(0.8), 1.5, "arm.mill.glove");
        let on = at(horse + V(0.0, 0.165, 0.0), Quat::IDENTITY);
        self.puts(s, block, hold, on, c.b(2.0), beats(1.1), "arm.mill.set");
        // ---- leather over it, on the beat
        s.shown(cap, c.b(2.0), 0.1, true);
        s.rides(c.rig, cap, 0.0, 0.0, Spot::At(horse + V(-0.40, 0.62, -0.10)), Quat::from_rotation_z(0.5), Ease::Line, [0.0; 3]);
        s.rides(c.rig, cap, c.b(2.1), beats(0.9) - 0.02, Spot::At(horse + V(0.0, 0.167, 0.0)), Quat::IDENTITY, Ease::In, [0.0, 0.10, 0.0]);
        s.by(&mut self.a[0], c.b(2.1), 0.9, Spot::At(horse + V(-0.40, 0.70, -0.10)), Ease::Soft, [0.0; 3]);
        s.by(&mut self.a[0], c.b(3.0), 0.9, Spot::At(horse + V(-0.12, 0.26, -0.06)), Ease::In, [0.0; 3]);
        s.sound(c.b(3.0), "arm.mill.gore", Spot::At(horse + Vec3::Y * 0.3), 0.55, 0.9);
        s.say(c.b(3.6), Voice::Victim, "leather");
        let line = |u: f32| { let a = -2.2 + 4.4 * u; (Spot::At(horse + V(a.sin() * 0.114, 0.150, -a.cos() * 0.136)), Quat::from_rotation_y(-a) * Quat::from_rotation_x(-FRAC_PI_2)) };
        self.sews(s, &line, 0, 17, 6.0, 1.0, V(0.0, -0.45, 0.88), 0.34);
        s.say(c.b(9.4), Voice::Victim, "stitch by stitch");
        s.say(c.b(16.4), Voice::Victim, "whose sweat");
        self.waits(s, 10.6, 22.0);
        for (i, n) in [24.0f32, 26.0].into_iter().enumerate() {
            let r = c.id(&format!("rivet{i}"));
            let p = horse + V([-0.075f32, 0.075][i], 0.170, -0.122);
            s.rides(c.rig, r, 0.0, 0.0, Spot::At(p), Quat::from_rotation_y([0.6f32, -0.6][i]), Ease::Line, [0.0; 3]);
            self.pierces(s, i, Spot::At(p), c.b(n), V(0.0, -0.40, 0.90), 0.15, 0.9);
            s.shown(r, c.b(n), 0.03, true);
            s.sound(c.b(n), "arm.mill.rivet", Spot::At(p), 0.68, 1.1 + 0.05 * i as f32);
            self.winces(s, c.b(n), 0.25);
        }
        // ---- the strap is tried once, on the beat: it holds
        s.by(&mut self.a[1], c.b(26.7), 0.6, Spot::At(horse + V(0.09, 0.20, -0.17)), Ease::Soft, [0.0; 3]);
        s.by(&mut self.a[1], c.b(27.0), 0.10, Spot::At(horse + V(0.12, 0.12, -0.21)), Ease::Hit, [0.0; 3]);
        s.sound(c.b(27.0), "arm.mill.strap", Spot::At(horse + V(0.08, 0.16, -0.14)), 0.62, 1.25);
        s.cue(c.b(27.0), What::Dread(0.25));
        s.home(&mut self.a[1], 0.9);
        s.say(c.b(27.0) + 0.4, Voice::Victim, "for a head");
        // ---- off the block, and in under what lies on the cloth
        let gone: Vec<Id> = self.stitches(0, 17).into_iter().chain([c.id("rivet0"), c.id("rivet1")]).collect();
        for b in &gone { let (p, q) = s_told_on(s, c.rig, *b); s.rides(c.rig, *b, c.b(27.6), 0.02, Spot::On(cap, p - (horse + V(0.0, 0.167, 0.0))), q, Ease::Line, [0.0; 3]); }
        self.fetches(s, cap, hold, at(horse + V(0.0, 0.167, 0.0), Quat::IDENTITY), c.b(28.0), 1.2, "arm.mill.glove");
        let there = at(c.q.at + V(FELT[0], FELT[1] + 0.12, 0.0), Quat::from_rotation_y(-FRAC_PI_2));
        self.carries(s, hold, Affine3A::from_translation(V(0.0, 0.22, 0.10)) * there, c.b(29.8) - 0.3, beats(1.5), Ease::Soft, [0.0, 0.12, 0.0]);
        self.carries(s, hold, there, c.b(29.8), 0.28, Ease::Oil, [0.0; 3]);
        s.sound(c.b(29.8), "arm.mill.felt", Spot::thing(work), 0.45, 0.9);
        for b in gone.into_iter().chain([cap]) { s.shown(b, c.b(29.8) + 0.10, 0.05, false); }
        s.deed(c.b(29.8) + 0.12, Deed::Serve(c.stop()));
        // (the block goes back to where it stood)
        let t = c.b(29.8);
        self.lets_go(s, t + 0.1);
        let (p, q) = parts(was);
        let h = &mut self.a[1];
        s.point(h, Way::Dir(V(-0.20, -0.88, -0.42).normalize()), 0.5);
        s.by(h, c.b(28.9), 0.8, Spot::At(horse + V(0.0, 0.30, 0.0)), Ease::Soft, [0.0; 3]);
        s.by(h, c.b(30.4), beats(1.4), Spot::At(p + V(0.0, 0.135, 0.0)), Ease::Soft, [0.0, 0.16, 0.0]);
        s.rides(c.rig, block, c.b(29.0), beats(1.4), Spot::At(p), q, Ease::Soft, [0.0, 0.16, 0.0]);
        c.b(30.6)
    }
    /// *Two baskets.* Wire, lids, and for clasps two hands. "Open. Shut. Open." One of them she keeps for herself.
    fn baskets(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let horse = Vec3::from(HORSE);
        self.waits(s, 0.4, 11.0);
        // ---- one over either end of the horse, on two hooks of leather
        let first = s.dice.sign();
        for (i, x) in [first, -first].into_iter().enumerate() {
            let b = c.id(&format!("basket{i}"));
            let from = made_at(c.rig, b);
            s.shown(b, 0.0, 0.0, true);
            s.set(c.id(&format!("cover{i}")), Dof::RX, 104.0);
            let n = 3.0 + 5.0 * i as f32;
            let to = (Spot::At(horse + V(x * 0.30, -0.115, -0.33)), Quat::from_rotation_y(-x * 0.10));
            self.lifts(s, i, b, from, V(0.05, 0.19, 0.20), to, c.b(n), 1.5, "arm.mill.hook", [x * 0.10, 0.45, -0.30]);
            let line = |u: f32| (Spot::At(horse + V(x * 0.30 - 0.05 + 0.10 * u, 0.045, -0.11)), Quat::IDENTITY);
            self.sews(s, &line, 4 * i, 4, n + 1.0, 0.5, V(0.0, -0.80, 0.55), 0.30);
        }
        s.say(c.b(3.8), Voice::Victim, "a basket");
        // ---- her two hands, and four screws
        let h = self.takes(s, 12.0, 14.0, 0.05);
        s.say(c.b(14.6), Voice::Victim, "my hands");
        let (mut screws, keeps) = ([0usize, 1, 2, 3], rhythm(&mut s.dice));
        s.dice.shuffle(&mut screws);
        for (i, j) in screws.into_iter().enumerate() {
            let n = 15.0 + 2.0 * i as f32 + keeps[i];
            let p = horse + V([-0.16f32, 0.16, -0.10, 0.10][j], 0.07, [-0.06f32, -0.06, 0.05, 0.05][j]);
            self.pierces(s, i % 2, Spot::At(p), c.b(n), V(0.0, -0.95, 0.15), 0.12, 0.9);
            s.sound(c.b(n), "arm.mill.screw", Spot::At(p), 0.55, 1.0 + 0.05 * i as f32);
            self.winces(s, c.b(n), 0.30);
        }
        self.waits(s, 15.6, 22.6);
        // ---- open; shut; open
        for (n, word, deg) in [(24.0f32, "=open", 104.0f32), (25.0, "=shut", 0.0), (26.0, "=open", 104.0)] {
            self.asks(s, c.b(n) - 0.50, word);
            for i in 0..2 { let k = c.id(&format!("cover{i}")); let late = 0.04 * i as f32; s.go(k, Dof::RX, c.b(n) - 0.20 + late, 0.20, deg, Ease::Hit); s.sound(c.b(n) + late, "arm.mill.lid", Spot::On(k, Vec3::ZERO), 0.55, 1.2 + 0.1 * i as f32); }
        }
        // ---- and one shuts by itself, and stays so
        let keeps = s.dice.below(2);
        let k = c.id(&format!("cover{keeps}"));
        s.go(k, Dof::RX, c.b(27.0) - 0.30, 0.30, 0.0, Ease::Oil);
        s.sound(c.b(27.0), "arm.mill.latch", Spot::On(k, Vec3::ZERO), 0.65, 1.3);
        s.cue(c.b(27.0), What::Dread(0.3));
        if c.awake() { s.sees(0, c.b(26.4), Some(Spot::On(k, Vec3::ZERO))); s.smile(0, c.b(27.4), 0.4, Some(0.3)); s.smile(0, c.b(30.0), 0.8, None); }
        self.asks(s, c.b(28.4), "that one as well");
        s.say(c.b(29.6), Voice::Victim, "mine");
        if s.dice.chance(0.5) { s.say(c.b(31.2), Voice::Watcher, "one stays shut"); }
        let mut gone = self.stitches(0, 8);
        gone.extend([c.id("basket0"), c.id("basket1")]);
        self.gives_back(s, &h, 34.6, 37.6, &gone)
    }
    /// *Tied down.* Her hair, so that it does not get into the rotors: a net of the same colour, from behind, and nine knots.
    fn net(&mut self, s: &mut Score) -> f32 {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        let _ = s.making(Spot::On(q.root, l.at.into()), l.turn);
        self.waits(s, 0.4, 2.4);
        let net = c.id("net");
        let cup = q.cup(c.rig);
        // (over the top of her head from behind, and it ends where the hair begins: it does not touch her face)
        let turn = cradle::faces_fire();
        s.shown(net, 0.0, 0.0, true);
        let from = made_at(c.rig, net);
        let (p, _) = parts(from);
        s.rides(c.rig, net, 0.0, 0.0, Spot::At(p), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let over = q.there([-0.98, 1.60, 0.0]);
        for (i, z) in [0.13f32, -0.13].into_iter().enumerate() {
            let h = &mut self.a[i];
            s.point(h, Way::Dir(V(-0.30, -0.80, -0.52).normalize()), 0.9);
            s.by(h, c.b(0.8), 1.4, Spot::At(p + V(-0.10 + 0.2 * i as f32, 0.10, 0.0)), Ease::Soft, [0.0, 0.1, 0.0]);
            s.by(h, c.b(2.2), beats(1.3), Spot::At(over + V(-0.02, 0.16, z)), Ease::Soft, [0.0, 0.25, 0.0]);
            s.by(h, c.b(3.0), beats(0.7), cup.off([-0.30, 0.20, z * 1.6]), Ease::Oil, [0.0; 3]);
        }
        s.rides(c.rig, net, c.b(0.85), beats(1.35), Spot::At(over), turn, Ease::Soft, [0.0, 0.25, 0.0]);
        // (it is drawn wide before it goes over, by both of them: there is more of her hair than one would think)
        s.go(net, Dof::Size, c.b(1.0), 0.6, 0.42, Ease::Oil);
        s.go(net, Dof::Wide, c.b(1.7), 0.5, 0.40, Ease::Oil);
        s.rides(c.rig, net, c.b(2.25), beats(0.75), cup, turn, Ease::Oil, [0.0; 3]);
        s.sound(c.b(3.0), "arm.mill.gore", cup, 0.40, 1.3);
        s.say(c.b(3.6), Voice::Victim, "a net");
        // ---- nine knots, one to every two beats, round the back from ear to ear
        let (from, keeps) = (s.dice.sign(), rhythm(&mut s.dice));
        for i in 0..9usize {
            let t = c.b(6.0 + 2.0 * i as f32 + keeps[i % 4]);
            let u = from * (i as f32 / 8.0 - 0.5);
            let a = u * 2.5;
            let p = cup.off([-a.cos() * 0.322, 0.222, a.sin() * 0.340]);
            let k = if u < 0.0 { 1 } else { 0 };
            // (from behind and outside: no point of theirs comes to her, only to the edge of the net)
            self.pierces(s, k, p.off([-0.030, 0.012, 0.0]), t, V(0.80, -0.42, 0.0), 0.16, 1.4);
            s.sound(t, "arm.mill.knot", p, 0.42, 0.95 + 0.02 * i as f32);
            if s.dice.chance(0.5) { s.sound(t + beats(0.45), "arm.mill.thread", p, 0.22, 1.3); }
            let b = c.id(&format!("stitch{i}"));
            s.rides(c.rig, b, 0.0, 0.0, p, Quat::from_rotation_y(a), Ease::Line, [0.0; 3]);
            s.shown(b, t, 0.04, true);
            if i % 3 == 0 { self.winces(s, t, 0.22); }
        }
        self.waits(s, 7.0, 21.0);
        s.say(c.b(9.0), Voice::Victim, "tied down");
        s.say(c.b(17.0), Voice::Victim, "in the wind");
        self.asks(s, c.b(23.0), "does it pull");
        s.say(c.b(24.4), Voice::Victim, "it does not pull");
        s.deed(c.b(25.6), Deed::Serve(c.stop()));
        s.shown(net, c.b(29.0), 0.2, false);
        for b in self.stitches(0, 9) { s.shown(b, c.b(29.0), 0.2, false); }
        c.b(26.0)
    }
    /// *Six dressings.* A bag is cut and sewn, and filled; and a chart hangs from its hook.
    fn bag(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let l = cradle::lies(c.kind);
        let work = s.making(Spot::On(c.q.root, l.at.into()), l.turn);
        self.waits(s, 0.4, 12.0);
        let horse = Vec3::from(HORSE);
        let (bag, flap) = (c.id("bag"), c.id("flap"));
        let stands = at(horse + V(0.0, 0.125, -0.02), Quat::IDENTITY);
        s.shown(bag, 0.0, 0.0, true);
        s.set(flap, Dof::RX, 150.0);
        self.lifts(s, 0, bag, made_at(c.rig, bag), V(-0.08, 0.09, -0.05), (Spot::At(parts(stands).0), Quat::IDENTITY), c.b(2.0), 1.5, "arm.mill.set", [0.0, 0.25, -0.10]);
        // ---- three cuts for the edge, and twelve stitches round it
        for i in 0..3 { let t = c.b(3.0 + i as f32); let p = horse + V(-0.14 + 0.14 * i as f32, 0.21, -0.09); self.pierces(s, i % 2, Spot::At(p), t, V(0.0, -0.85, 0.40), 0.10, 1.0); s.sound(t, "arm.mill.snip", Spot::At(p), 0.55, 0.85 + 0.05 * i as f32); }
        let line = |u: f32| (Spot::On(bag, V(-0.135 + 0.27 * u, 0.066 - 0.140 * (1.0 - (u * 2.0 - 1.0).abs().powi(4)), -0.0705)), Quat::from_rotation_x(-FRAC_PI_2));
        self.sews(s, &line, 0, 12, 6.0, 0.5, V(0.0, -0.40, 0.90), 0.30);
        s.say(c.b(6.6), Voice::Victim, "a bag");
        // ---- six dressings, one to every two beats
        let keeps = rhythm(&mut s.dice);
        for i in 0..6usize {
            let t = c.b(14.0 + 2.0 * i as f32 + 0.6 * keeps[i % 4]);
            let d = c.id(&format!("dressing{i}"));
            let to = (Spot::On(bag, V(-0.095 + 0.095 * (i % 3) as f32, -0.052 + 0.048 * (i / 3) as f32, 0.0)), Quat::IDENTITY);
            self.lifts(s, i % 2, d, made_at(c.rig, d), V(0.0, 0.02, 0.0), to, t, 0.95, "arm.mill.felt", [0.0, 0.34, -0.06]);
        }
        s.say(c.b(15.0), Voice::Victim, "dressings");
        self.waits(s, 16.0, 25.0);
        s.go(flap, Dof::RX, c.b(25.4), 0.45, 0.0, Ease::Soft);
        s.sound(c.b(25.4) + 0.45, "arm.mill.snick", Spot::On(flap, Vec3::ZERO), 0.45, 1.0);
        // ---- the chart, on its hook
        let chart = c.id("chart");
        s.shown(chart, 0.0, 0.0, true);
        self.lifts(s, 1, chart, made_at(c.rig, chart), V(0.0, 0.02, 0.0), (Spot::On(bag, V(0.205, 0.060, -0.02)), Quat::from_rotation_y(0.12)), c.b(27.0), 1.0, "arm.mill.hook", [0.05, 0.26, -0.10]);
        s.go(chart, Dof::RZ, c.b(27.0) + 0.05, 0.25, 9.0, Ease::Out);
        s.go(chart, Dof::RZ, c.b(27.0) + 0.35, 1.3, 0.0, Ease::Soft);
        s.cue(c.b(27.0), What::Dread(0.2));
        if c.awake() { s.sees(0, c.b(26.4), Some(Spot::On(chart, Vec3::ZERO))); }
        s.say(c.b(27.0) + 0.7, Voice::Victim, "a chart");
        // ---- to her with it
        let hold = lies_in(HAND * 0.84, V(-0.06, 0.10, 0.02), V(0.14, -0.86, -0.48).normalize(), Vec3::X);
        self.fetches(s, bag, hold, stands, c.b(29.4), 1.3, "arm.mill.glove");
        let there = at(c.q.at + V(FELT[0], FELT[1] + 0.105, 0.05), Quat::IDENTITY);
        self.carries(s, hold, Affine3A::from_translation(V(0.0, 0.22, 0.10)) * there, c.b(31.6) - 0.3, beats(1.8), Ease::Soft, [0.0, 0.14, 0.0]);
        self.carries(s, hold, there, c.b(31.6), 0.28, Ease::Oil, [0.0; 3]);
        s.sound(c.b(31.6), "arm.mill.felt", Spot::thing(work), 0.45, 0.85);
        for i in 0..6 { let (p, q) = parts(made_at(c.rig, c.id(&format!("dressing{i}")))); let d = c.id(&format!("dressing{i}")); s.shown(d, c.b(31.6) + 0.12, 0.05, false); s.rides(c.rig, d, c.b(31.6) + 0.4, 0.02, Spot::At(p), q, Ease::Line, [0.0; 3]); s.shown(d, c.b(33.0), 0.3, true); }
        for b in self.stitches(0, 12).into_iter().chain([bag, chart]) { s.shown(b, c.b(31.6) + 0.12, 0.05, false); }
        self.lets_go(s, c.b(31.6) + 0.1);
        s.deed(c.b(31.6) + 0.15, Deed::Serve(c.stop()));
        c.b(31.6) + 0.3
    }
    /// *Something to hold.* Leather round it, and nineteen turns of cord in the colour of her hair; and the knot.
    fn grip(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let h = self.takes(s, 0.6, 2.4, 0.055);
        self.waits(s, 1.2, 5.6);
        // (where it is taken hold of, and how thick it is there)
        let (from, to, r) = match ware(c.kind) { "helve" => (V(0.0, -0.06, 0.0), V(0.0, -0.22, 0.0), 2.5f32), _ => (V(0.0, -0.045, 0.0), V(0.0, -0.170, 0.0), 1.0) };
        let mid = (from + to) * 0.5;
        let sleeve = c.id("sleeve");
        let long = (from - to).length() / 0.180;
        s.shown(sleeve, 0.0, 0.0, true);
        s.go(sleeve, Dof::Wide, 0.0, 0.01, r - 1.0, Ease::Line);
        s.go(sleeve, Dof::Long, 0.0, 0.01, long - 1.0, Ease::Line);
        let (_, turn) = parts(h.on);
        let there = h.on.transform_point3(mid);
        self.lifts(s, 0, sleeve, made_at(c.rig, sleeve), V(0.0, 0.03, -0.02), (Spot::At(there), turn), c.b(3.0) + 0.9, 1.2, "arm.mill.strap", [0.0, 0.22, -0.12]);
        s.rides(c.rig, sleeve, c.b(4.2), 0.02, Spot::Thing(h.n, mid), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.say(c.b(4.6), Voice::Victim, "something to hold");
        // ---- the cord goes round and round; the thing is turned under it, a turn to a beat
        let keeps = rhythm(&mut s.dice);
        for i in 0..TURNS {
            let t = c.b(6.0 + i as f32 + 0.6 * keeps[i % 4]);
            let u = (i as f32 + 0.5) / TURNS as f32;
            let p = from.lerp(to, u);
            let b = c.id(&format!("turn{i}"));
            s.rides(c.rig, b, 0.0, 0.0, Spot::Thing(h.n, p), Quat::from_rotation_y(0.4 * i as f32), Ease::Line, [0.0; 3]);
            s.go(b, Dof::Wide, 0.0, 0.01, r - 1.0, Ease::Line);
            s.shown(b, t + 0.10, 0.08, true);
            // (one leads it round, the other draws it tight)
            let k = i % 2;
            let on = h.on.transform_point3(p);
            let x = if k == 0 { -1.0f32 } else { 1.0 };
            let a = &mut self.a[k];
            s.point(a, Way::Dir(V(-x * 0.35, -0.80, 0.44).normalize()), 0.4);
            s.by(a, t - 0.30, 0.40, Spot::At(on + V(0.0, 0.07, -0.09)), Ease::Soft, [0.0; 3]);
            s.by(a, t, 0.30, Spot::At(on + V(0.0, 0.045 * r.min(1.6), 0.01)), Ease::Soft, [0.0, 0.02, -0.03]);
            s.by(a, t + 0.35, 0.33, Spot::At(on + V(x * 0.10, 0.16, 0.10)), Ease::Soft, [0.0, 0.0, 0.03]);
            s.sound(t, "arm.mill.thread", Spot::At(on), 0.34, 0.9 + 0.015 * i as f32);
            self.run[1] += 40.0;
            s.go(c.id("reel1"), Dof::RX, t - 0.25, 0.45, self.run[1], Ease::Soft);
        }
        s.say(c.b(9.6), Voice::Victim, "the colour of my hair");
        s.say(c.b(17.6), Voice::Victim, "round and round");
        self.waits(s, 10.4, 25.6);
        // ---- the knot
        let t = c.b(27.0);
        let on = h.on.transform_point3(to);
        for (k, x) in [(0usize, -1.0f32), (1, 1.0)] {
            let a = &mut self.a[k];
            s.point(a, Way::Dir(V(-x * 0.55, -0.70, 0.40).normalize()), 0.6);
            s.by(a, t - 0.5, 0.7, Spot::At(on + V(x * 0.02, 0.06, -0.02)), Ease::Soft, [0.0; 3]);
            s.by(a, t, 0.18, Spot::At(on + V(x * 0.17, 0.10, -0.05)), Ease::Hit, [0.0; 3]);
        }
        s.sound(t, "arm.mill.knot", Spot::At(on), 0.62, 0.9);
        s.sound(t + 0.02, "arm.mill.taut", Spot::At(on), 0.55, 1.6);
        self.winces(s, t, 0.45);
        s.cue(t, What::Dread(0.3));
        s.say(t + 0.9, Voice::Victim, "a knot");
        let mut gone: Vec<Id> = (0..TURNS).map(|i| c.id(&format!("turn{i}"))).collect();
        gone.push(sleeve);
        self.gives_back(s, &h, 28.6, 30.6, &gone)
    }

    /// The table only stands here: it sways, and looks at whoever sits there, now from the one side and now from the other.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let long = if c.j.much > 1.0 && c.j.option as usize >= MAKE.options.len() { c.j.much } else { 20.0 };
        let mut n = 0.8f32;
        let mut side = s.dice.sign();
        while n + 3.0 < long {
            let far = s.dice.range(14.0, 34.0);
            self.looks(s, c.b(n), side * far, 14.0);
            s.sound(c.b(n), "arm.mill.joint", c.face(), 0.15, 1.6);
            let i = s.dice.below(2);
            let x = if i == 0 { -1.0f32 } else { 1.0 };
            let h = &mut self.a[i];
            s.by(h, c.b(n + 1.0), 0.8, Spot::At(V(x * 0.14, 1.98, -0.10)), Ease::Soft, [0.0; 3]);
            s.home(h, 1.0);
            side = -side;
            n += s.dice.range(3.4, 5.6);
        }
        if c.awake() { let a = s.dice.range(2.5, 6.0); s.say(c.b(a), Voice::Victim, "it sways"); self.waits(s, 1.0, long - 1.0); }
        let _ = J::Neck;
        c.b(long)
    }
}
/// Where a part has been told to be last, as long as that is a place in the room.
fn s_told(s: &Score, b: Id) -> (Vec3, Quat) {
    match s.rode_to(b) { Some((Spot::At(p), q)) => (p, q), Some((_, q)) => (Vec3::ZERO, q), None => (Vec3::ZERO, Quat::IDENTITY) }
}
/// The same, if it is on another part that is in the room itself.
fn s_told_on(s: &Score, rig: &Rig, b: Id) -> (Vec3, Quat) {
    match s.rode_to(b) {
        Some((Spot::At(p), q)) => (p, q),
        Some((Spot::On(o, p), q)) => { let (op, oq) = match s.rode_to(o) { Some((Spot::At(p), q)) => (p, q), _ => parts(made_at(rig, o)) }; (op + oq * p, oq * q) }
        Some((_, q)) => (Vec3::ZERO, q),
        None => parts(made_at(rig, b)),
    }
}
