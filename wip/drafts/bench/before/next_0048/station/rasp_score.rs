//! What the cricket does, option by option, on the beat: beat 0 is when the table stands. `rasp.rs` is what it is made of.
//!
//! One small arm holds the thing by its butt, as it lay on the cloth, and brings that end of it to the files that wants something ([`places`]). They come by turns, from either side, a stroke to every
//! half beat or as slowly as is wanted ([`Cricket::files`]); and with every stroke a tooth of the shadow on the pane goes a little nearer to what it is to be ([`Cricket::cuts`]).

use super::cradle::{self, beats, kind_of, ware, Table, CUP, FELT};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::rasp::*;
use super::*;
use crate::body::{FINGERS as FIST, J};
use crate::kit::Id;
use crate::phrases::{lies_in, made_at, rhythm};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, What};
use glam::{Affine3A, Quat};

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
struct Cricket<'a> {
    c: Ctx<'a>,
    /// the one that holds, the one that fetches, and the two files
    l: Hand,
    r: Hand,
    f: [Hand; 2],
    /// how high every tooth on the pane stands just now, in shares of what it is high when nothing has been cut
    teeth: [f32; TEETH],
}
/// What is being made: which thing, how it lay on the cloth, how it is held, and how it stands before the files.
#[derive(Clone, Copy)]
struct Held { n: u8, lay: Affine3A, lies: Affine3A, at: Affine3A }

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let own = ["latchkey", "sidearm", "sidearm", "helve", "stitch", "stick", "lantern"][(j.option as usize).min(6)];
    let throw = s.dice.f();
    let c = Ctx { rig, j, house: sp.house, q, t0: cradle::COMES, temper: j.temper(throw), kind: if j.kind == 0 { kind_of(own) } else { j.kind } };
    let mut w = Cricket { c, l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")), f: [s.hand(rig.arm("fl")), s.hand(rig.arm("fr"))], teeth: [0.6; TEETH] };
    w.all_mine(&mut s);
    q.comes(&mut s, rig, j);
    let end = match j.option {
        BIT => w.bits(&mut s),
        TRIGGER => w.trigger(&mut s),
        GOVERNOR => w.governor(&mut s),
        EDGE => w.edge(&mut s),
        POINT => w.point(&mut s),
        FOOT => w.foot(&mut s),
        GLOSS => w.gloss(&mut s),
        _ => w.looks_on(&mut s),
    };
    w.leaves(&mut s, end);
    s.done()
}

/// Where a thing of that kind is worked at, and where it is held: from the joint it begins at, along its own axes. (The measures are those of the drawings in `droid/wrought`.)
fn places(option: u8, kind: &str) -> (Vec3, Vec3) {
    match (option, kind) {
        (BIT, _) => (V(-0.035, -0.160, 0.0), V(0.0, 0.055, 0.0)),
        (TRIGGER | GOVERNOR, "longeye") => (V(0.0, -0.30, 0.0), V(0.0, -0.10, 0.0)),
        (TRIGGER, _) => (V(0.030, -0.175, 0.0), V(0.0, -0.060, 0.0)),
        (GOVERNOR, _) => (V(-0.045, 0.020, 0.0), V(0.0, -0.100, 0.0)),
        (EDGE, "backbone") => (V(0.0, -0.40, 0.0), V(0.0, -0.10, 0.0)),
        (EDGE, _) => (V(-0.110, -0.640, -0.270), V(0.0, -0.280, 0.0)),
        (POINT, _) => (V(0.030, -0.130, 0.0), V(0.0, 0.045, 0.0)),
        (FOOT, "brolly") => (V(0.0, 0.900, 0.0), V(0.0, 0.380, 0.0)),
        (FOOT, _) => (V(0.0, 0.310, 0.0), V(0.0, -0.160, 0.0)),
        (_, "lantern") => (V(0.10, -0.030, 0.0), V(-0.02, 0.110, 0.0)),
        (_, "shellback") => (V(0.0, 0.0, -0.080), V(0.0, 0.240, 0.0)),
        (_, "hindsight") => (V(0.0, 0.180, 0.0), V(0.16, 0.0, 0.0)),
        _ => (V(0.0, 0.020, 0.0), V(0.0, -0.040, 0.0)),
    }
}
/// The way a file comes over the work, from the side of the street (0) or of the fire: across its own breast, as a bow goes, and away from whoever sits there. Neither its tip nor what flies off it ever comes near them.
fn way(i: usize) -> Vec3 {
    let x = if i == 0 { -1.0f32 } else { 1.0 };
    V(-x * 0.86, -0.42, 0.12).normalize()
}

impl<'a> Ctx<'a> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn awake(&self) -> bool { self.q.she && self.j.awake }
    /// The lamp it works by.
    fn light(&self) -> Option<usize> { let b = self.id("pane"); self.rig.lamps.iter().position(|l| l.bone == b) }
    fn stop(&self) -> u8 { if self.q.stop > 0 { self.q.stop } else { [2, 2, 4, 2, 1, 2, 5][(self.j.option as usize).min(6)] } }
    fn pane(&self) -> usize { let b = self.id("pane"); self.rig.lamps.iter().position(|l| l.bone == b).unwrap_or(0) }
    fn face(&self) -> Spot { Spot::On(self.id("head"), V(0.0, 0.05, -0.26)) }
    /// Where whoever holds the glass stands, if anybody does: beside the bench, on the side of the street.
    fn beside(&self) -> Spot { Spot::At(V(-1.55, 1.55, -0.55)) }
}

impl<'a> Cricket<'a> {
    // ------------------------------------------------------------- small things

    fn all_mine(&self, s: &mut Score) {
        for b in hidden(self.c.rig) { s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        s.mine_lamp(self.c.pane());
        s.lamp(self.c.pane(), 0.0, 0.01, 0.30);
    }
    /// It is asked by whoever holds the glass; where nobody asks aloud a card is put up, and there is a knock on the table.
    fn asks(&self, s: &mut Score, t: f32, about: &'static str) {
        if self.c.house == 0 { s.say(t, Voice::Staff, about); return; }
        if let Some(c) = self.c.rig.has("cradle.card") { s.go(c, Dof::RX, t, 0.25, 88.0, Ease::Snap); s.go(c, Dof::RX, t + 1.5, 0.3, 0.0, Ease::Snap); s.sound(t, "arm.mill.leaf", Spot::On(c, Vec3::ZERO), 0.4, 1.0); }
        s.sound(t + 0.3, "arm.mill.tap3", self.c.q.on([-0.17, 0.80, 0.0]), 0.30, 1.1);
    }
    /// She bides her time from beat to beat; and now and then something goes wrong meanwhile, as it does wherever anything is done by hand.
    fn waits(&self, s: &mut Score, a: f32, b: f32) {
        let c = self.c;
        let (from, to) = (c.b(a), c.b(b));
        let wrong = if s.dice.chance(0.5) { goes_wrong(s, c.rig, &c.q, c.j, c.temper, &[Gap { lamp: c.light(), ..Gap::new(from + 0.3, to - 0.3) }], 1) } else { vec![] };
        bides_between(s, &c.q, c.j, c.temper, from, to, Spot::At(WORK.into()), c.face(), [true; 2], &wrong);
    }
    fn winces(&self, s: &mut Score, t: f32, much: f32) {
        let how = s.dice.range(0.85, 1.2);
        s.cue(t, What::Hurt(much * how));
        if !self.c.awake() { return; }
        for e in 0..2 { s.lid(0, e, t, 0.06, Some(0.15)); s.lid(0, e, t + 0.20 + 0.3 * much, 0.2, None); }
        for i in 0..2 { if self.c.q.arms[i] { let d = s.dice.range(0.7, 1.1); s.bends(Limb::On(0, i), FIST, t + 0.03, 0.10, Some(64.0 * much * d), Ease::Snap); s.bends(Limb::On(0, i), FIST, t + 0.45, 0.6, Some(10.0), Ease::Soft); } }
    }
    /// The thing lies on the cloth as it came. The one small arm has it by its butt, and brings it before the files; on beat `takes`, and at beat `stands`.
    fn takes(&mut self, s: &mut Score, takes: f32, stands: f32) -> Held {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        let n = s.making(Spot::On(q.root, l.at.into()), l.turn);
        let lay = at(q.at + Vec3::from(l.at), l.turn);
        let (end, butt) = places(c.j.option, ware(c.kind));
        // (whatever shoots does not look at her)
        let turned = if ware(c.kind) == "longeye" { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
        let inv = lay.inverse();
        let grip = |t: Quat| (t * V(0.12, -0.66, -0.74)).normalize();
        let lies = lies_in(GRIP, butt, inv.transform_vector3(grip(Quat::IDENTITY)), inv.transform_vector3(Vec3::X));
        let up = |d: Vec3| Affine3A::from_translation(d) * lay;
        s.open(&self.l, 0.95, 0.5, Ease::Soft);
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, up(V(-0.02, 0.20, 0.20)), c.b(takes) - 0.42, 1.5, Ease::Soft, [0.0, 0.08, 0.0]); s.carries(c.rig, &mut h, lies, lay, c.b(takes) - 0.08, 0.33, Ease::Oil, [0.0; 3]); self.l = h; }
        s.open(&self.l, 0.22, 0.12, Ease::Hit);
        s.sound(c.b(takes), "arm.mill.clip", Spot::thing(n), 0.32, 1.2);
        self.l.t = self.l.t.max(c.b(takes) + 0.04);
        { let mut h = self.l; s.takes_as_it_is(c.rig, &mut h, n, lies); self.l = h; }
        let (_, r) = parts(lay);
        let r = turned * r;
        let there = at(Vec3::from(WORK) - r * end, r);
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, up(V(0.0, 0.26, 0.08)), c.b(takes) + 0.5, 0.45, Ease::Out, [0.0; 3]); s.carries(c.rig, &mut h, lies, there, c.b(stands), beats(stands - takes) - 0.55, Ease::Soft, [0.0, 0.10, -0.05]); self.l = h; }
        s.sound(c.b(stands), "arm.mill.joint", Spot::At(WORK.into()), 0.22, 1.5);
        if c.awake() { s.sees(0, c.b(takes) - 0.2, Some(Spot::thing(n))); }
        // ---- the lamp behind the pane, and on it what there is so far
        s.lamp(c.pane(), c.b(stands) - 0.7, 0.4, 1.0);
        s.sound(c.b(stands) - 0.7, "arm.mill.switch", Spot::At(PANE.into()), 0.30, 1.2);
        s.shown(c.id("shade"), c.b(stands) - 0.45, 0.10, true);
        for i in 0..TEETH { let b = c.id(&format!("tooth{i}")); s.set(b, Dof::Long, self.teeth[i] - 1.0); s.shown(b, c.b(stands) - 0.45, 0.10, true); }
        Held { n, lay, lies, at: there }
    }
    fn holds_at(&mut self, s: &mut Score, h: &Held, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        let mut a = self.l;
        s.carries(self.c.rig, &mut a, h.lies, to, t, long, e, arc);
        self.l = a;
    }
    /// Back on to the cloth with it, where the next one looks for it. Says when it is done.
    fn lays_down(&mut self, s: &mut Score, h: &Held, beat: f32, long: f32) -> f32 {
        let c = self.c;
        let t = c.b(beat);
        self.holds_at(s, h, Affine3A::from_translation(V(0.0, 0.20, 0.10)) * h.lay, t - 0.34, beats(long) - 0.34, Ease::Soft, [0.0, 0.08, 0.0]);
        self.holds_at(s, h, h.lay, t, 0.30, Ease::Oil, [0.0; 3]);
        s.sound(t, "arm.mill.felt", c.q.on([-0.17, 0.8, 0.0]), 0.42, 1.0);
        s.open(&self.l, 0.95, 0.16, Ease::Out);
        let (p, r) = parts(h.lay);
        s.lay(h.n, t + 0.02, 0.03, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        self.l.t = self.l.t.max(t + 0.16);
        let up = s.told(&self.l).off([-0.05, 0.26, 0.22]);
        s.to(&mut self.l, up, 0.4, Ease::Out);
        self.pane_dark(s, t);
        s.deed(t + 0.10, Deed::Serve(c.stop()));
        t + 0.2
    }
    fn pane_dark(&self, s: &mut Score, t: f32) {
        let c = self.c;
        s.lamp(c.pane(), t, 0.4, 0.30);
        s.shown(c.id("shade"), t, 0.10, false);
        for i in 0..TEETH { s.shown(c.id(&format!("tooth{i}")), t, 0.10, false); }
    }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        let c = self.c;
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.2); s.home(h, 1.4); }
        for h in &mut self.f { h.t = h.t.max(t - 0.6); s.home(h, 1.9); }
        s.say(t + 0.7, Voice::Staff, "next");
        c.q.goes(s, c.rig, t + beats(1.4));
    }

    // ------------------------------------------------------------- the files

    /// A file over the work: so far beyond it is its tip, and so high it is lifted.
    fn over(&self, i: usize, far: f32, up: f32) -> Spot {
        let w = way(i);
        let n = (Vec3::Y - w * w.y).normalize();
        Spot::At(Vec3::from(WORK) + n * (0.012 + up) + w * far)
    }
    /// They come down off its back, and lie ready.
    fn come(&mut self, s: &mut Score, t: f32, which: &[usize]) {
        for i in which {
            let to = self.over(*i, 0.12, 0.10);
            let h = &mut self.f[*i];
            h.t = h.t.max(t - 1.7 - 0.12 * *i as f32);
            s.point(h, Way::Dir(way(*i)), 1.3);
            s.roll(h, 0.0, 1.0, Ease::Soft);
            let x = if *i == 0 { -1.0f32 } else { 1.0 };
            s.by(h, t + 0.10 * *i as f32, 1.6, to, Ease::Soft, [x * 0.35, 0.35, 0.10]);
            s.sound(t - 0.9, "arm.mill.joint", Spot::At(V(x * 0.7, 2.2, 0.9)), 0.30, 0.9);
        }
    }
    /// One stroke of one of them, from its tip nearly to its tang; and back, lifted. `long`: how long it goes forward.
    fn stroke(&mut self, s: &mut Score, i: usize, t: f32, long: f32, loud: f32, pitch: f32, sparks: f32) {
        let (a, b, c) = (self.over(i, 0.14, 0.0), self.over(i, 0.84, 0.0), self.over(i, 0.14, 0.055));
        let h = &mut self.f[i];
        s.by(h, t, 0.10, a, Ease::In, [0.0; 3]);
        s.by(h, t + long, long, b, Ease::Soft, [0.0; 3]);
        s.by(h, t + long + (long * 0.85).max(0.30), (long * 0.85).max(0.30), c, Ease::Soft, [0.0, 0.05, 0.0]);
        let on = Spot::At(WORK.into());
        s.sound(t, "arm.mill.stroke1", on, loud, pitch);
        if sparks > 0.0 { let w = way(i); s.fx(t + 0.04, long * 0.8, Fx::Sparks, on, [w.x, -0.25, w.z], sparks); }
    }
    /// It bites: half a stroke, and it stands still and screeches; and is torn out of it backwards.
    fn bites(&mut self, s: &mut Score, i: usize, t: f32, long: f32, pitch: f32) {
        let (a, b, c) = (self.over(i, 0.14, 0.0), self.over(i, 0.40, 0.0), self.over(i, 0.14, 0.10));
        let h = &mut self.f[i];
        s.by(h, t, 0.10, a, Ease::In, [0.0; 3]);
        s.by(h, t + long * 0.35, long * 0.35, b, Ease::Hit, [0.0; 3]);
        s.shake(h, long * 0.6, 0.010, 27.0);
        s.by(h, t + long + 0.28, 0.24, c, Ease::Snap, [0.0, 0.05, 0.0]);
        let (on, w) = (Spot::At(WORK.into()), way(i));
        s.sound(t, "arm.mill.stroke1", on, 0.30, pitch * 0.92);
        s.sound(t + long * 0.35, "arm.mill.caught", on, 0.50, 1.6);
        s.sound(t + long + 0.05, "arm.mill.prise", on, 0.40, 1.4);
        s.fx(t + long * 0.30, 0.16, Fx::Sparks, on, [w.x, 0.3, w.z], 1.0);
        self.winces(s, t + long * 0.35, 0.30);
    }
    /// Both of them by turns, so many strokes to a beat, from one beat to another: each a little higher than the last, until the last has the note they were after. Says when each of them began.
    #[allow(clippy::too_many_arguments)]
    fn files(&mut self, s: &mut Score, from: f32, to: f32, per: f32, loud: f32, sparks: f32, note: f32) -> Vec<f32> {
        let n = ((to - from) * per).round().max(1.0) as usize;
        let first = s.dice.below(2);
        // (one of them may bite, and stand still in the middle)
        let bites = if n >= 7 && s.dice.chance(0.45) { s.dice.int(2, n as i32 - 4) as usize } else { usize::MAX };
        let keeps = rhythm(&mut s.dice);
        (0..n).map(|k| {
            // (by hand: the first of every four is on the beat, the others somewhere about where they ought to be)
            let about = if k % 4 == 0 { 0.0 } else { s.dice.range(-0.045, 0.045) };
            let t = self.c.b(from + (k as f32 + 0.9 * keeps[k % 4]) / per) + about;
            // (it climbs, a little unevenly, and the last two are the same)
            let u = (k as f32 / (n as f32 - 1.5).max(1.0)).min(1.0);
            let pitch = note * (0.74 + 0.26 * u) * if k + 2 < n { s.dice.range(0.985, 1.015) } else { 1.0 };
            let long = (beats(1.0 / per) * 0.86).min(0.75);
            let l = loud * s.dice.range(0.9, 1.08);
            if k == bites { self.bites(s, (first + k) % 2, t, long, pitch); } else { self.stroke(s, (first + k) % 2, t, long, l, pitch, sparks); }
            t
        }).collect()
    }
    /// Which of her eight notes it climbs to: her own, if anybody has said which they are (`Job::tune`), or one of the scale they are made of.
    fn note(&self, n: usize) -> f32 {
        if self.c.j.tune.iter().any(|q| q.0 > 0.0) { return 2f32.powf((self.c.j.tune[n % 8].1 as f32 - 7.0) / 12.0); }
        const SCALE: [f32; 7] = [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0];
        2f32.powf((SCALE[(self.c.j.seed as usize * 3 + n * 2) % 7] - 4.0) / 12.0)
    }
    /// With every stroke a tooth goes nearer to what it is to be: they are taken in no particular order, and the last strokes bring all of them home.
    fn cuts(&mut self, s: &mut Score, when: &[f32], to: [f32; TEETH]) {
        let mut order: Vec<usize> = (0..TEETH).filter(|i| (to[*i] - self.teeth[*i]).abs() > 0.012).collect();
        s.dice.shuffle(&mut order);
        if order.is_empty() || when.is_empty() { return; }
        let rounds = (when.len() as f32 / order.len() as f32).max(1.0);
        for (k, t) in when.iter().enumerate() {
            let i = order[k % order.len()];
            let left = (rounds - (k / order.len()) as f32).max(1.0);
            self.teeth[i] += (to[i] - self.teeth[i]) / left.ceil();
            s.go(self.c.id(&format!("tooth{i}")), Dof::Long, t + 0.08, 0.10, self.teeth[i] - 1.0, Ease::Snap);
        }
        let last = when[when.len() - 1] + 0.2;
        for i in order { if (self.teeth[i] - to[i]).abs() > 1e-3 { self.teeth[i] = to[i]; s.go(self.c.id(&format!("tooth{i}")), Dof::Long, last, 0.15, to[i] - 1.0, Ease::Snap); } }
    }
    /// All the teeth at once.
    fn teeth_to(&mut self, s: &mut Score, t: f32, long: f32, to: [f32; TEETH]) {
        for i in 0..TEETH { self.teeth[i] = to[i]; s.go(self.c.id(&format!("tooth{i}")), Dof::Long, t + 0.012 * i as f32, long, to[i] - 1.0, Ease::Soft); }
    }
    /// The other small arm has something out of the drawer.
    fn fetches(&mut self, s: &mut Score, b: &str, t: f32, long: f32) -> (Id, Affine3A) {
        let id = self.c.id(b);
        let lies = lies_in(FINGERS * 0.90, V(0.0, 0.004, 0.0), V(-0.10, -0.93, -0.30).normalize(), Vec3::X);
        let was = made_at(self.c.rig, id);
        s.shown(id, (t - 1.0).max(0.05), 0.05, true);
        let mut h = self.r;
        s.fetches(self.c.rig, &mut h, id, lies, was, t, long, "arm.mill.poise");
        self.r = h;
        (id, lies)
    }
    fn brings(&mut self, s: &mut Score, lies: Affine3A, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        let mut h = self.r;
        s.carries(self.c.rig, &mut h, lies, to, t, long, e, arc);
        self.r = h;
    }
    fn lets_go(&mut self, s: &mut Score, t: f32, by: [f32; 3]) {
        self.r.t = self.r.t.max(t);
        s.open(&self.r, 0.9, 0.14, Ease::Out);
        let up = s.told(&self.r).off(by);
        s.to(&mut self.r, up, 0.35, Ease::Out);
    }

    // ------------------------------------------------------------- which door was that?

    /// *Which door was that?* A finger for every door: she says which one it was, it is filed, tried on the board, filed. The third she never had a key to; that one stays a finger.
    fn bits(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = [0.62; TEETH];
        let h = self.takes(s, 0.8, 4.2);
        self.come(s, c.b(8.4), &[0, 1]);
        self.waits(s, 1.6, 5.4);
        // (whoever was fond of them says one thing for another, now and then, and it says thank you all the same)
        let fond = matches!(c.temper, Temper::Warns | Temper::Fights | Temper::Pleads) && s.dice.chance(0.25);
        let doors: [(f32, f32, &'static str, &'static str, [f32; 3]); 3] = [
            // (when it is let in, when it turns, what she says, what she says when it does, and from when to when it is filed)
            (6.0, 17.0, "=the front", "it turns", [9.5, 12.5, 16.0]),
            (18.6, 27.0, "=kitchen", "my people", [21.0, 24.0, 26.0]),
            (28.6, 37.0, "=the wash-house", "let in", [31.0, 34.0, 36.0]),
        ];
        for (n, (lets_in, turns, door, after, [files, tries, again])) in doors.into_iter().enumerate() {
            self.lets_in(s, &h, n, lets_in);
            self.asks(s, c.b(lets_in + 1.0), "=which door");
            if c.awake() { s.sees(0, c.b(lets_in + 1.0), Some(c.beside())); s.sees(0, c.b(lets_in + 2.2), Some(Spot::At(WORK.into()))); s.say(c.b(lets_in + 2.1), Voice::Victim, if n == 1 && fond { "=another door" } else { door }); }
            if n == 1 && fond { s.say(c.b(lets_in + 3.4), Voice::Staff, "thank you"); }
            // ---- filed to what she has said
            let mut to = [0.62f32; TEETH];
            for (i, t) in to.iter_mut().enumerate() { if (1..11).contains(&i) { *t = [0.30f32, 0.46, 0.22, 0.52, 0.36][(i * 3 + n * 5 + s.dice.below(3)) % 5]; } }
            let half: [f32; TEETH] = std::array::from_fn(|i| self.teeth[i] + (to[i] - self.teeth[i]) * 0.72);
            let a = self.files(s, files, tries - 0.6, 2.0, 0.30, 0.30, self.note(n) * 0.92);
            self.cuts(s, &a, half);
            self.notches(s, n, &a, 0.6);
            let first = n < 2;
            // ---- tried on the board: not yet
            if first { self.tries(s, &h, n, tries + 0.55, false); }
            let b = self.files(s, if first { tries + 1.6 } else { tries - 0.4 }, again, 2.0, 0.30, 0.30, self.note(n));
            self.cuts(s, &b, to);
            self.notches(s, n, &b, 1.0);
            // ---- and now it turns; all but the third
            self.tries(s, &h, n, turns, first);
            s.say(c.b(turns) + 0.9, Voice::Victim, after);
            if n == 1 { s.cue(c.b(turns), What::Dread(0.5)); if c.awake() { s.smile(0, c.b(turns) + 0.3, 0.5, Some(0.4)); s.smile(0, c.b(turns) + 2.2, 0.8, None); } if s.dice.chance(0.5) { s.say(c.b(turns) + 2.8, Voice::Watcher, "a key"); } }
            if !first {
                // ---- it is drawn out of the finger again
                self.taken_out(s, &h, n, 38.6);
                self.teeth_to(s, c.b(38.8), 0.3, [0.05; TEETH]);
            }
        }
        // ---- the thumb, thin, and black
        s.say(c.b(39.6), Voice::Staff, "the thumb");
        let a = self.files(s, 40.0, 43.0, 3.0, 0.24, 0.10, self.note(3));
        let thin: [f32; TEETH] = std::array::from_fn(|i| 0.08 + 0.05 * i as f32 / 2.0);
        self.cuts(s, &a, thin);
        s.fx(c.b(43.2), 1.4, Fx::Smoke, Spot::At(WORK.into()), [0.0, 1.0, 0.0], 0.45);
        s.hum_to(c.b(43.1), 1.5, "arm.on.mill.gasring", Spot::At(WORK.into()), [0.20, 0.12], [1.3, 1.1]);
        s.say(c.b(41.0), Voice::Victim, "the thumb");
        for f in &mut self.f { f.t = f.t.max(c.b(43.4)); s.home(f, 1.8); }
        // ---- on to the cloth, and a ring round it
        let (ring, lies) = self.fetches(s, "ring", c.b(44.2), 1.2);
        let end = self.lays_down(s, &h, 46.0, 1.8);
        let round = h.lay * at(V(0.0, 0.022, 0.0), Quat::IDENTITY);
        self.brings(s, lies, Affine3A::from_translation(V(0.10, 0.10, 0.0)) * round, c.b(46.3) - 0.25, 1.4, Ease::Soft, [0.0, 0.10, -0.1]);
        self.brings(s, lies, round, c.b(46.4), 0.22, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, ring, c.b(46.4) + 0.02, 0.03, Spot::Thing(h.n, V(0.0, 0.022, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.sound(c.b(46.4), "arm.mill.ring1", Spot::thing(h.n), 0.45, 1.1);
        self.lets_go(s, c.b(46.4) + 0.1, [0.10, 0.22, 0.10]);
        for i in 0..3 { s.shown(c.id(&format!("bit{i}")), end + 0.1, 0.05, false); }
        if c.awake() { s.sees(0, c.b(46.0), Some(Spot::thing(h.n))); s.say(c.b(46.4) + 0.8, Voice::Victim, "a ring round it"); }
        s.shown(ring, c.b(47.8), 0.05, false);
        c.b(47.8)
    }
    /// Where the end of a finger is, on the hand, and how what is let into it stands there.
    fn finger(n: usize) -> (Vec3, Quat) {
        (V(-0.033, -0.156, [-0.042, -0.014, 0.014][n]), Quat::from_rotation_z(-0.12))
    }
    /// A bit of iron is let into the end of a finger, on the beat.
    fn lets_in(&mut self, s: &mut Score, h: &Held, n: usize, beat: f32) {
        let c = self.c;
        let (b, lies) = self.fetches(s, &format!("bit{n}"), c.b(beat) - 1.7, if n == 0 { 1.8 } else { 0.9 });
        let (p, q) = Self::finger(n);
        let to = h.at * at(p, q);
        let out = to.transform_vector3(Vec3::NEG_Y).normalize();
        self.brings(s, lies, Affine3A::from_translation(out * 0.09) * to, c.b(beat) - 0.30, 1.2, Ease::Soft, [0.0, 0.10, -0.12]);
        self.brings(s, lies, to, c.b(beat), 0.24, Ease::In, [0.0; 3]);
        s.rides(c.rig, b, c.b(beat) + 0.01, 0.02, Spot::Thing(h.n, p), q, Ease::Line, [0.0; 3]);
        s.sound(c.b(beat), "arm.mill.pin", Spot::At(WORK.into()), 0.55, 1.0);
        self.winces(s, c.b(beat), 0.35);
        self.lets_go(s, c.b(beat) + 0.06, [0.14, 0.12, -0.06]);
        s.home(&mut self.r, 1.2);
        if n > 0 { self.teeth_to(s, c.b(beat) + 0.1, 0.25, [0.62; TEETH]); }
    }
    /// Its beard gets the notches that are on the pane.
    fn notches(&self, s: &mut Score, n: usize, when: &[f32], u: f32) {
        for j in 0..4 { let b = self.c.id(&format!("bit{n}.{j}")); if let Some(t) = when.get(j * when.len() / 4) { s.go(b, Dof::Wide, *t, 0.08, -u * [0.55f32, 0.20, 0.65, 0.35][(j + n) % 4], Ease::Snap); } }
    }
    /// With that finger into one of the locks on its back: it turns, or it does not.
    fn tries(&mut self, s: &mut Score, h: &Held, n: usize, beat: f32, turns: bool) {
        let c = self.c;
        let (p, inward) = keyhole(n);
        let (f, q) = Self::finger(n);
        let tip = f + q * V(0.0, -0.066, 0.0);
        let (_, was) = parts(h.at);
        // (as it was held, only turned round to the board)
        let turned = Quat::from_rotation_arc(was * V(0.0, -1.0, 0.0), inward) * was;
        let there = at(p - turned * tip, turned);
        let t = c.b(beat);
        for i in 0..2 { let to = self.over(i, 0.02, 0.24); let g = &mut self.f[i]; g.t = g.t.max(t - 1.3); s.by(g, t - 0.7, 0.5, to, Ease::Soft, [0.0; 3]); }
        self.holds_at(s, h, Affine3A::from_translation(-inward * 0.10) * there, t - 0.42, 0.80, Ease::Soft, [0.0, 0.10, -0.05]);
        self.holds_at(s, h, there, t - 0.14, 0.26, Ease::Oil, [0.0; 3]);
        let lock = Spot::At(p);
        let roll = if turns { 78.0 } else { 9.0 };
        // (the hand turns with it)
        let about = |deg: f32| at(p, Quat::from_axis_angle(inward, deg.to_radians())) * at(-p, Quat::IDENTITY) * there;
        self.holds_at(s, h, about(-roll), t + 0.12, 0.20, if turns { Ease::Oil } else { Ease::Hit }, [0.0; 3]);
        s.go(c.id(&format!("lock{n}")), Dof::RZ, t - 0.06, 0.18, roll, if turns { Ease::Oil } else { Ease::Hit });
        if turns {
            s.sound(t, "arm.mill.rightkey", lock, 0.75, 0.95);
            s.sound(t + 0.05, "arm.mill.keyturn", lock, 0.60, 1.0);
            s.go(c.id(&format!("bolt{n}")), Dof::X, t + 0.10, 0.10, -0.030, Ease::Hit);
            s.go(c.id(&format!("bolt{n}")), Dof::X, t + 1.4, 0.4, 0.0, Ease::Soft);
        } else { s.sound(t, "arm.mill.wrongkey", lock, 0.60, 1.0); self.holds_at(s, h, about(5.0), t + 0.32, 0.16, Ease::Hit, [0.0; 3]); }
        s.go(c.id(&format!("lock{n}")), Dof::RZ, t + 0.45, 0.25, 0.0, Ease::Soft);
        self.holds_at(s, h, there, t + 0.62, 0.22, Ease::Soft, [0.0; 3]);
        self.holds_at(s, h, Affine3A::from_translation(-inward * 0.12) * there, t + 0.90, 0.26, Ease::Soft, [0.0; 3]);
        self.holds_at(s, h, h.at, t + 1.55, 0.62, Ease::Soft, [0.0, 0.08, -0.08]);
        if c.awake() { s.sees(0, t - 0.6, Some(lock)); s.sees(0, t + 1.6, Some(Spot::At(WORK.into()))); }
    }
    /// That one she never had a key to. It is drawn out again, and put back into the drawer.
    fn taken_out(&mut self, s: &mut Score, h: &Held, n: usize, beat: f32) {
        let c = self.c;
        let b = c.id(&format!("bit{n}"));
        let (p, q) = Self::finger(n);
        let to = h.at * at(p, q);
        let lies = lies_in(FINGERS * 0.90, V(0.0, 0.004, 0.0), V(-0.10, -0.93, -0.30).normalize(), Vec3::X);
        { let mut r = self.r; r.t = r.t.max(c.b(beat) - 1.2); s.fetches(c.rig, &mut r, b, lies, to, c.b(beat), 1.0, "arm.mill.unclip"); let was = made_at(c.rig, b); s.puts_back(c.rig, &mut r, b, lies, was, c.b(beat + 1.9), 1.5, "arm.mill.poise"); s.home(&mut r, 1.0); self.r = r; }
        s.say(c.b(beat) + 0.4, Voice::Victim, "stays a finger");
    }

    // ------------------------------------------------------------- a kilo and a half

    /// *A kilo and a half.* A stroke, and it is tried; a stroke, and it is tried: ten clicks. It is she who pulls, from the cup, and it clicks over there. The eleventh comes a beat later than one waits for it,
    /// and is not dry.
    fn trigger(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = std::array::from_fn(|i| if i < 6 { 0.80 } else { 0.24 });
        let h = self.takes(s, 0.8, 3.6);
        self.come(s, c.b(4.6), &[0, 1]);
        self.waits(s, 1.4, 5.0);
        // ---- a small hammer is swung before it, that falls when it lets go; the balance has it by the trigger
        let striker = c.id("striker");
        let bracket = Vec3::from(WORK) + V(0.060, 0.125, 0.035);
        s.rides(c.rig, striker, 0.0, 0.0, Spot::At(bracket), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(striker, c.b(4.4), 0.12, true);
        s.sound(c.b(4.4), "arm.mill.snick", Spot::At(bracket), 0.30, 1.3);
        let (arm, needle) = (c.id("striker.arm"), c.id("kilos"));
        self.asks(s, c.b(4.9), "a kilo and a half");
        if c.awake() { s.sees(0, c.b(4.8), Some(c.beside())); }
        let note = self.note(1);
        let keeps = rhythm(&mut s.dice);
        for n in 0..11usize {
            let last = n == 10;
            let click = if last { 27.0 } else { 6.0 + 2.0 * n as f32 };
            let t = c.b(click);
            // ---- one long stroke, or two short ones
            {
                let from = c.b(click - 1.0) + if last { -beats(1.0) } else { beats(0.3 * keeps[n % 4]) + s.dice.range(-0.05, 0.05) };
                let note = note * (0.74 + 0.026 * n as f32);
                if !last && s.dice.chance(0.35) { self.stroke(s, n % 2, from - beats(0.26), 0.30, 0.30, note * 0.97, 0.35); self.stroke(s, (n + 1) % 2, from + beats(0.12), 0.32, 0.34, note, 0.40); }
                else { self.stroke(s, n % 2, from, 0.62, 0.34, note, 0.45); }
                let mut to = self.teeth;
                to[5] = 0.80 - 0.035 * (n + 1) as f32;
                to[4] = 0.80 - 0.014 * (n + 1) as f32;
                self.cuts(s, &[from], to);
            }
            // ---- she pulls. The needle climbs, and it lets go
            let kilos = 2.4 - 0.09 * n as f32 + s.dice.range(-0.04, 0.04);
            s.go(arm, Dof::RZ, t - 0.55, 0.25, -58.0, Ease::Soft);
            s.sound(t - 0.40, "arm.mill.ratchet", Spot::At(bracket), 0.20, 1.4);
            s.go(needle, Dof::RZ, t - 0.42, 0.42, -88.0 * kilos, Ease::In);
            s.go(needle, Dof::RZ, t + 0.03, 0.35, 0.0, Ease::Out);
            s.go(arm, Dof::RZ, t - 0.02, 0.04, 6.0, Ease::Hit);
            s.go(arm, Dof::RZ, t + 0.10, 0.2, 0.0, Ease::Soft);
            if c.awake() { for i in 0..2 { if c.q.arms[i] { s.bends(Limb::On(0, i), FIST, t - 0.35, 0.33, Some(26.0), Ease::In); s.bends(Limb::On(0, i), FIST, t + 0.10, 0.4, Some(9.0), Ease::Soft); } } }
            if !last {
                s.sound(t, "arm.mill.dry", Spot::At(bracket), 0.62, 1.0 + 0.01 * n as f32);
                s.cue(t, What::Dread(0.05 + 0.03 * n as f32));
                match n { 0 => s.say(t + 0.5, Voice::Victim, "it clicks over there"), 2 | 5 | 7 => self.asks(s, t + 0.35, "=again"), 4 => s.say(t + 0.4, Voice::Victim, "pulls"), 8 => s.say(t + 0.4, Voice::Victim, "counts the clicks"), _ => {} }
                continue;
            }
            self.goes_off(s, &h, t);
        }
        // ---- the plate with the number of the barrel
        for f in &mut self.f { f.t = f.t.max(c.b(29.4)); s.home(f, 1.9); }
        s.shown(striker, c.b(29.0), 0.12, false);
        let (plate, lies) = self.fetches(s, "plate", c.b(31.0), 1.5);
        let (p, q) = (V(-0.052, -0.055, 0.0), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
        let to = h.at * at(p, q);
        let out = to.transform_vector3(Vec3::Y).normalize();
        self.brings(s, lies, Affine3A::from_translation(out * 0.10) * to, c.b(33.0) - 0.30, 1.5, Ease::Soft, [0.0, 0.12, -0.1]);
        self.brings(s, lies, to, c.b(33.0), 0.24, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, plate, c.b(33.0) + 0.01, 0.02, Spot::Thing(h.n, p), q, Ease::Line, [0.0; 3]);
        s.sound(c.b(33.0), "arm.mill.tap", Spot::thing(h.n), 0.40, 1.2);
        for n in [34.0f32, 35.0] { self.r.t = self.r.t.max(c.b(n) - 0.5); s.roll(&self.r, 170.0 * (n - 33.0), 0.5, Ease::Oil); s.sound(c.b(n), "arm.mill.screw", Spot::thing(h.n), 0.42, 1.1); }
        self.lets_go(s, c.b(35.6), [0.12, 0.18, -0.05]);
        self.asks(s, c.b(33.6), "a number for the barrel");
        s.say(c.b(35.8), Voice::Victim, "a number");
        let end = self.lays_down(s, &h, 39.0, 2.2);
        s.shown(plate, end + 0.05, 0.05, false);
        c.b(39.6)
    }
    /// It is not dry. A box of sand, and the whole hall looks up.
    fn goes_off(&mut self, s: &mut Score, h: &Held, t: f32) {
        let c = self.c;
        let (_, r) = parts(h.at);
        let along = if ware(c.kind) == "longeye" { -0.87f32 } else { 0.115 };
        let muzzle = h.at.transform_point3(V(0.0, along, 0.0));
        let ahead = (r * V(0.0, along.signum(), 0.0)).normalize();
        let m = Spot::At(muzzle);
        s.sound(t, "arm.mill.crack", m, 1.0, 0.72);
        s.sound(t + 0.004, "arm.mill.blow", m, 0.95, 1.5);
        s.sound(t + 0.05, "arm.mill.far.thud", m, 0.60, 1.2);
        s.fx(t, 0.10, Fx::Fire, m, ahead.into(), 1.0);
        s.fx(t, 0.18, Fx::Sparks, m, ahead.into(), 1.0);
        s.fx(t + 0.03, 1.3, Fx::Smoke, m, (ahead + Vec3::Y * 0.3).into(), 0.7);
        s.fx(t + 0.02, 0.8, Fx::Dust, Spot::At(Vec3::from(SAND) + V(0.10, -0.10, 0.0)), [-1.0, 0.5, 0.0], 1.0);
        s.sound(t + 0.03, "arm.mill.slide", Spot::At(SAND.into()), 0.45, 1.3);
        s.go(c.id("sand"), Dof::Y, t + 0.02, 0.06, -0.035, Ease::Hit);
        s.go(c.id("sand"), Dof::Y, t + 1.6, 1.2, 0.0, Ease::Soft);
        s.cue(t, What::Jolt(0.22));
        s.cue(t, What::Dread(0.9));
        self.winces(s, t, 0.7);
        // (it springs back in the grip, and is still)
        self.holds_at(s, h, Affine3A::from_translation(-ahead * 0.075 + V(0.0, 0.030, 0.0)) * h.at, t + 0.06, 0.06, Ease::Hit, [0.0; 3]);
        self.holds_at(s, h, h.at, t + 0.50, 0.40, Ease::Soft, [0.0; 3]);
        if c.awake() { for e in 0..2 { s.lid(0, e, t + 0.5, 0.15, Some(1.3)); s.lid(0, e, t + 3.0, 0.6, None); } s.sees(0, t + 0.6, Some(Spot::thing(h.n))); s.lips(0, t + 0.6, 0.2, Some(0.4)); s.lips(0, t + 2.6, 0.5, None); }
        s.say(t + 1.6, Voice::Victim, "it was not dry");
        s.say(t + 3.2, Voice::Watcher, "a shot");
        self.asks(s, t + 2.7, "that is that");
    }

    // ------------------------------------------------------------- it holds, or it is out

    /// *It holds, or it is out.* "Say that you may not." In the one house a seal of lead is drawn through it. In the other, if that has been ordered (`Job::much` over .5), it is turned out, as large as a
    /// hazelnut; and she is asked again.
    fn governor(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let out = c.house == 1 && c.j.much > 0.5;
        // (on the pane: five pins of a lock, and the line at which they let it turn)
        let shut: [f32; TEETH] = std::array::from_fn(|i| if i % 2 == 1 && i < 11 { [0.94f32, 0.70, 0.86, 0.62, 0.90][i / 2] } else { 0.06 });
        let line: [f32; TEETH] = std::array::from_fn(|i| if i % 2 == 1 && i < 11 { 0.68 } else { 0.06 });
        self.teeth = shut;
        let h = self.takes(s, 0.8, 3.6);
        self.waits(s, 1.4, 4.4);
        let (end, _) = places(GOVERNOR, ware(c.kind));
        let says = |s: &mut Score, me: &mut Self, asks: f32, about: &'static str, answers: f32, what: &'static str| {
            me.asks(s, c.b(asks), about);
            if c.awake() { s.deed(c.b(asks) + 0.05, Deed::Ask); s.sees(0, c.b(asks) + 0.1, Some(c.beside())); s.sees(0, c.b(answers) - 0.1, Some(Spot::thing(h.n))); s.say(c.b(answers), Voice::Victim, what); }
            // (when she has said it five pins drop to where they were)
            me.teeth_to(s, c.b(asks) + 0.3, 0.30, line);
            me.teeth_to(s, c.b(answers) + 0.2, 0.10, shut);
            s.sound(c.b(answers) + 0.25, "arm.mill.pawl", Spot::At(PANE.into()), 0.30, 1.3);
        };
        says(s, self, 5.0, "=say that you may not", 6.6, "=i may not");
        let on = h.at * at(end, Quat::IDENTITY);
        let (nut, nut_lies) = (c.id("nut"), lies_in(FINGERS * 0.90, V(0.0, 0.012, 0.0), V(-0.10, -0.93, -0.30).normalize(), Vec3::X));
        if !out {
            // ---- the wire goes through it, is drawn tight, twisted; and then the lead is pressed
            let (seal, lies) = self.fetches(s, "seal", c.b(9.6), 1.5);
            let (p, q) = (end + V(-0.012, 0.004, -0.026), Quat::from_rotation_y(0.4));
            let to = h.at * at(p, q);
            self.brings(s, lies, Affine3A::from_translation(V(0.05, 0.10, -0.12)) * to, c.b(11.4), 1.6, Ease::Soft, [0.0, 0.10, 0.0]);
            self.brings(s, lies, to, c.b(12.0), 0.45, Ease::Oil, [0.0; 3]);
            s.rides(c.rig, seal, c.b(12.0) + 0.02, 0.03, Spot::Thing(h.n, p), q, Ease::Line, [0.0; 3]);
            s.hum_to(c.b(12.0), beats(3.6), "arm.on.mill.wire", Spot::At(WORK.into()), [0.14, 0.24], [0.9, 1.3]);
            let (many, keeps) = (4 + s.dice.below(3), rhythm(&mut s.dice));
            for i in 0..many { let n = 12.6 + 0.62 * (i as f32 + 0.6 * keeps[i % 4]) + s.dice.range(-0.05, 0.05); self.r.t = self.r.t.max(c.b(n)); s.roll(&self.r, 130.0 * (i + 1) as f32, 0.5, Ease::Soft); s.sound(c.b(n), "arm.mill.twang", Spot::At(WORK.into()), 0.16, 1.4 + 0.1 * i as f32); }
            s.say(c.b(13.0), Voice::Victim, "a seal");
            self.lets_go(s, c.b(16.4), [0.14, 0.16, -0.08]);
            says(s, self, 18.4, "=once more", 20.0, "=i may not");
            // (and it is tried with a finger, whether it holds: twice, or three times)
            for i in 0..2 + s.dice.below(2) { let t = c.b(20.7 + 0.4 * i as f32) + s.dice.range(-0.05, 0.05); s.sound(t, "arm.mill.tick", Spot::At(WORK.into()), 0.30, 0.9); }
            self.asks(s, c.b(22.2), "it holds");
            self.come(s, c.b(25.4), &[1]);
            // ---- and the end of a file comes down on it, on the beat
            let w = way(1);
            let down = Vec3::from(WORK) + V(0.0, 0.010, 0.0);
            { let f = &mut self.f[1]; s.by(f, c.b(27.0) - 0.16, 0.7, Spot::At(down - w * 0.16), Ease::Soft, [0.0; 3]); s.by(f, c.b(27.0), 0.12, Spot::At(down), Ease::Hit, [0.0; 3]); }
            s.sound(c.b(27.0), "arm.mill.stampdown", Spot::At(WORK.into()), 0.72, 1.3);
            s.go(seal, Dof::Wide, c.b(27.0), 0.05, 0.30, Ease::Hit);
            self.winces(s, c.b(27.0), 0.30);
            { let f = &mut self.f[1]; s.by(f, c.b(28.0), 0.6, Spot::At(down - w * 0.30), Ease::Soft, [0.0; 3]); s.home(f, 2.0); }
            s.say(c.b(27.0) + 1.0, Voice::Victim, "sealed");
            let e = self.lays_down(s, &h, 34.0, 2.0);
            s.shown(seal, e + 0.05, 0.05, false);
            return c.b(35.0);
        }
        // ---- it is turned out: eight turns, one to a beat
        s.rides(c.rig, nut, 0.0, 0.0, Spot::Thing(h.n, end + V(-0.004, 0.0, 0.0)), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2), Ease::Line, [0.0; 3]);
        s.shown(nut, c.b(3.0), 0.1, true);
        let face = on * at(V(-0.004, 0.0, 0.0), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
        self.brings(s, nut_lies, Affine3A::from_translation(V(0.0, 0.14, -0.06)) * face, c.b(10.6), 1.6, Ease::Soft, [0.0, 0.1, -0.1]);
        self.brings(s, nut_lies, face, c.b(11.4), 0.6, Ease::Oil, [0.0; 3]);
        s.open(&self.r, 0.15, 0.15, Ease::Hit);
        let axis = face.transform_vector3(Vec3::Y).normalize();
        let keeps = rhythm(&mut s.dice);
        for i in 0..8 {
            let t = c.b(12.0 + i as f32 + 0.7 * keeps[i % 4]) + if i % 4 == 0 { 0.0 } else { s.dice.range(-0.05, 0.05) };
            self.r.t = self.r.t.max(t - 0.05);
            let was = s.rolled_to(self.r.arm);
            s.roll(&self.r, was - 150.0, 0.35, Ease::Oil);
            s.rides(c.rig, nut, t, 0.35, Spot::Thing(h.n, end + V(-0.004 - 0.0035 * (i + 1) as f32, 0.0, 0.0)), Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_y(-2.6 * (i + 1) as f32), Ease::Oil, [0.0; 3]);
            s.sound(t, "arm.mill.screw", Spot::At(WORK.into()), 0.50, 0.9 + 0.03 * i as f32);
            s.cue(t, What::Dread(0.10 + 0.05 * i as f32));
            let mut to = self.teeth; if i % 2 == 0 && i / 2 < 5 { to[i + 1] = 0.06; } self.teeth_to(s, t + 0.1, 0.12, to);
            // (between two turns the hand goes back)
            self.r.t = self.r.t.max(t + 0.5);
            s.roll(&self.r, was, 0.4, Ease::Soft);
        }
        s.say(c.b(15.0), Voice::Victim, "a nut");
        s.holds(c.rig, self.r.arm, nut, nut_lies, c.b(20.0));
        self.brings(s, nut_lies, Affine3A::from_translation(axis * 0.10 + V(0.0, 0.10, 0.0)) * face, c.b(20.6), 0.5, Ease::Out, [0.0; 3]);
        self.teeth_to(s, c.b(20.0), 0.2, [0.06; TEETH]);
        s.sound(c.b(20.0), "arm.mill.unplug", Spot::At(WORK.into()), 0.45, 1.3);
        self.asks(s, c.b(20.8), "=say that you may not");
        if c.awake() { s.deed(c.b(20.8) + 0.05, Deed::Ask); s.sees(0, c.b(20.8), Some(c.beside())); s.say(c.b(21.8), Voice::Victim, "=i may not"); }
        // ---- four beats. And once more
        self.asks(s, c.b(25.8), "=say that you may not");
        s.cue(c.b(27.0), What::Dread(1.0));
        if c.awake() { s.say(c.b(27.0), Voice::Victim, "=i may"); s.sees(0, c.b(26.0), Some(Spot::At(V(0.1, 1.6, -4.0)))); for e in 0..2 { s.lid(0, e, c.b(27.0), 0.15, Some(1.2)); s.lid(0, e, c.b(29.0), 0.5, None); } }
        s.sound(c.b(27.0), "arm.mill.rightkey", Spot::At(WORK.into()), 0.70, 0.8);
        s.say(c.b(28.4), Voice::Watcher, "she may");
        // ---- and what it was goes into the last empty place on its back: that row is full
        let (p, inward) = last_place();
        let q = Quat::from_rotation_arc(Vec3::Y, -inward);
        let to = at(p, q);
        self.brings(s, nut_lies, Affine3A::from_translation(-inward * 0.10) * to, c.b(29.6), 1.6, Ease::Soft, [0.2, 0.1, -0.2]);
        self.brings(s, nut_lies, to, c.b(30.0), 0.4, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, nut, c.b(30.0) + 0.02, 0.03, Spot::At(p), q, Ease::Line, [0.0; 3]);
        s.sound(c.b(30.0), "arm.mill.home", Spot::At(p), 0.50, 1.4);
        self.lets_go(s, c.b(30.0) + 0.1, [0.05, 0.05, -0.20]);
        self.lays_down(s, &h, 34.0, 2.0);
        s.shown(nut, c.b(35.6), 0.4, false);
        c.b(35.0)
    }

    // ------------------------------------------------------------- an edge, a point, a foot

    /// *An edge.* Forty strokes, two to a beat, by turns, and sparks; and then it goes through a hanging hair. That is not hers.
    fn edge(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = std::array::from_fn(|i| 0.46 + 0.14 * s.dice.range(-1.0, 1.0) * if i % 3 == 0 { 1.0 } else { 0.5 });
        let h = self.takes(s, 0.6, 3.0);
        self.come(s, c.b(5.4), &[0, 1]);
        self.waits(s, 1.2, 9.0);
        let when = self.files(s, 6.0, 26.0, 2.0, 0.34, 0.9, self.note(0));
        self.cuts(s, &when, std::array::from_fn(|i| 0.16 + 0.80 * (1.0 - ((i as f32 - 5.5) / 6.0).abs()).powf(1.25)));
        for (k, t) in when.iter().enumerate() { if k % 8 == 0 { self.winces(s, *t, 0.20); } else if k % 2 == 0 { s.cue(*t, What::Hurt(0.06)); } }
        s.say(c.b(9.4), Voice::Victim, "strokes");
        s.say(c.b(16.4), Voice::Victim, "it sings");
        self.waits(s, 10.0, 24.0);
        // ---- a hair, hung before it; on the beat
        let hair = [c.id("hair"), c.id("hair.end")];
        for b in hair { s.shown(b, c.b(24.4), 0.3, true); s.go(b, Dof::RZ, c.b(24.4), 0.8, 2.0, Ease::Soft); s.go(b, Dof::RZ, c.b(25.4), 0.9, -1.0, Ease::Soft); }
        for i in 0..2 { let to = self.over(i, 0.0, 0.40); let f = &mut self.f[i]; f.t = f.t.max(c.b(26.1)); s.by(f, c.b(26.7), 0.6, to, Ease::Soft, [0.0; 3]); }
        let t = c.b(27.0);
        self.holds_at(s, &h, Affine3A::from_translation(V(0.10, 0.0, -0.02)) * h.at, t - 0.22, 0.5, Ease::Soft, [0.0; 3]);
        self.holds_at(s, &h, Affine3A::from_translation(V(-0.62, -0.02, -0.02)) * h.at, t + 0.14, 0.32, Ease::Hit, [0.0; 3]);
        s.sound(t, "arm.mill.whisper", Spot::At(V(-0.42, 1.62, -0.10)), 0.35, 1.6);
        s.sound(t + 0.01, "arm.mill.zing", Spot::thing(h.n), 0.45, 1.3);
        s.go(hair[1], Dof::Y, t + 0.02, 1.1, -1.10, Ease::In);
        s.go(hair[1], Dof::RZ, t + 0.02, 1.0, 38.0, Ease::Soft);
        s.shown(hair[1], t + 1.0, 0.2, false);
        s.go(hair[0], Dof::RZ, t + 0.02, 0.10, 9.0, Ease::Out);
        s.go(hair[0], Dof::RZ, t + 0.15, 1.4, 0.0, Ease::Soft);
        s.shown(hair[0], c.b(29.0), 0.3, false);
        s.cue(t, What::Dread(0.5));
        if c.awake() { s.sees(0, t - 0.8, Some(Spot::At(V(-0.42, 1.62, -0.10)))); }
        s.say(t + 0.9, Voice::Victim, "whose hair");
        if s.dice.chance(0.5) { s.say(t + 2.2, Voice::Watcher, "a hair"); }
        self.holds_at(s, &h, Affine3A::from_translation(V(-0.30, 0.16, -0.10)) * h.at, t + 1.0, 0.7, Ease::Soft, [0.0; 3]);
        for f in &mut self.f { f.t = f.t.max(c.b(28.0)); s.home(f, 1.9); }
        self.lays_down(s, &h, 30.4, 2.2)
    }
    /// *A point.* The needle, held in her own hand, is filed round and round; an eye is drilled in it; and the thread is through.
    fn point(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = std::array::from_fn(|i| if (4..8).contains(&i) { 0.80 } else { 0.10 });
        let (needle, lies) = self.fetches(s, "needle", c.b(1.6), 1.5);
        let h = self.takes(s, 0.8, 3.4);
        let (end, _) = places(POINT, ware(c.kind));
        let q = Quat::from_rotation_z(0.10);
        let mid = end + V(0.0, 0.050, 0.0);
        let to = h.at * at(mid, q);
        // (out to the side and over: straight on it would go by right before its own shoulder, and whip the forearm round)
        self.brings(s, lies, Affine3A::from_translation(V(0.0, 0.09, -0.05)) * to, c.b(4.4), 1.4, Ease::Soft, [0.24, 0.24, -0.1]);
        self.brings(s, lies, to, c.b(5.0), 0.4, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, needle, c.b(5.0) + 0.01, 0.02, Spot::Thing(h.n, mid), q, Ease::Line, [0.0; 3]);
        s.sound(c.b(5.0), "arm.mill.pin", Spot::At(WORK.into()), 0.40, 1.4);
        s.say(c.b(5.0) + 0.7, Voice::Victim, "holds it herself");
        self.lets_go(s, c.b(5.0) + 0.08, [0.12, 0.16, -0.08]);
        self.come(s, c.b(5.6), &[0, 1]);
        // ---- round and round: every stroke from another side
        let when = self.files(s, 6.0, 22.0, 2.0, 0.24, 0.35, self.note(2) * 1.5);
        self.cuts(s, &when, std::array::from_fn(|i| [0.02, 0.02, 0.03, 0.04, 0.10, 0.99, 0.72, 0.08, 0.04, 0.03, 0.02, 0.02][i]));
        self.waits(s, 7.0, 22.0);
        s.say(c.b(13.0), Voice::Victim, "thinner");
        for f in &mut self.f { f.t = f.t.max(c.b(22.3)); s.home(f, 1.9); }
        // ---- the eye
        let eye = Spot::Thing(h.n, mid + q * V(0.0, 0.053, 0.0));
        s.point(&self.r, Way::Dir(V(0.20, -0.52, 0.83).normalize()), 0.9);
        s.by(&mut self.r, c.b(22.8), 0.9, eye.off([0.0, 0.03, -0.05]), Ease::Soft, [0.0; 3]);
        s.by(&mut self.r, c.b(23.0), 0.2, eye, Ease::Oil, [0.0; 3]);
        s.hum_to(c.b(23.0), beats(1.0), "arm.on.mill.drill", eye, [0.22, 0.30], [1.5, 1.8]);
        s.fx(c.b(23.0), beats(0.9), Fx::Sparks, eye, [0.0, 0.2, -1.0], 0.2);
        let eyelet = c.id("eyelet");
        s.rides(c.rig, eyelet, 0.0, 0.0, Spot::Thing(h.n, mid), q, Ease::Line, [0.0; 3]);
        s.shown(eyelet, c.b(24.0), 0.04, true);
        s.sound(c.b(24.0), "arm.mill.needle", eye, 0.55, 1.2);
        self.winces(s, c.b(24.0), 0.30);
        s.say(c.b(24.0) + 0.6, Voice::Victim, "an eye");
        // ---- and the thread, at the first try
        let thread = c.id("thread");
        let hung = h.at * at(mid + q * V(0.0, 0.053, 0.0), Quat::IDENTITY);
        let (p, _) = parts(hung);
        s.rides(c.rig, thread, 0.0, 0.0, Spot::At(p + V(0.20, 0.10, -0.02)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(thread, c.b(25.4), 0.1, true);
        s.by(&mut self.r, c.b(25.6), 0.7, Spot::At(p + V(0.32, 0.14, -0.02)), Ease::Soft, [0.0, 0.06, 0.0]);
        s.rides(c.rig, thread, c.b(26.4), beats(0.6), Spot::At(p), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.by(&mut self.r, c.b(27.0), beats(0.6), Spot::At(p + V(0.12, 0.05, 0.0)), Ease::Soft, [0.0; 3]);
        s.sound(c.b(27.0), "arm.mill.thread", eye, 0.55, 1.1);
        s.cue(c.b(27.0), What::Dread(0.25));
        if c.awake() { s.sees(0, c.b(26.2), Some(eye)); }
        s.say(c.b(27.0) + 0.7, Voice::Victim, "threaded");
        s.shown(thread, c.b(29.4), 0.3, false);
        self.lets_go(s, c.b(27.8), [0.10, 0.14, -0.05]);
        let e = self.lays_down(s, &h, 31.0, 2.2);
        for b in [needle, eyelet] { s.shown(b, e, 0.05, false); }
        e
    }
    /// *A foot.* An iron one goes over the end, with three blows, is filed round, and knocks twice on the floor.
    fn foot(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = std::array::from_fn(|i| if (2..10).contains(&i) { 0.66 } else { 0.06 });
        let (shoe, lies) = self.fetches(s, "shoe", c.b(0.9), 1.4);
        let h = self.takes(s, 0.4, 2.4);
        let (end, _) = places(FOOT, ware(c.kind));
        // (its hollow end goes over the thing: what is down in it is out there)
        let q = Quat::from_rotation_x(std::f32::consts::PI);
        let p = end + V(0.0, -0.018, 0.0);
        let to = h.at * at(p, q);
        let out = to.transform_vector3(Vec3::NEG_Y).normalize();
        self.brings(s, lies, Affine3A::from_translation(out * 0.11) * to, c.b(2.7), 1.4, Ease::Soft, [0.0, 0.12, -0.10]);
        self.brings(s, lies, Affine3A::from_translation(out * 0.022) * to, c.b(3.0), 0.3, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, shoe, c.b(3.0) + 0.01, 0.02, Spot::Thing(h.n, p + V(0.0, 0.022, 0.0)), q, Ease::Line, [0.0; 3]);
        s.sound(c.b(3.0), "arm.mill.clip", Spot::At(WORK.into()), 0.45, 0.8);
        s.say(c.b(3.0) + 0.6, Voice::Victim, "a shoe");
        self.lets_go(s, c.b(3.3), [0.10, 0.18, -0.10]);
        s.home(&mut self.r, 1.2);
        self.come(s, c.b(5.0), &[0, 1]);
        // ---- three blows, with the flat of a file
        let first = s.dice.below(2);
        for (i, n) in [6.0f32, 8.0, 10.0].into_iter().enumerate() {
            let t = c.b(n);
            let (up, down) = (self.over((i + first) % 2, 0.30, 0.34), self.over((i + first) % 2, 0.30, 0.004));
            let f = &mut self.f[(i + first) % 2];
            s.by(f, t - 0.16, 0.7, up, Ease::Soft, [0.0; 3]);
            s.by(f, t, 0.13, down, Ease::In, [0.0; 3]);
            s.sound(t, "arm.mill.hammer", Spot::At(WORK.into()), 0.72, 1.05 + 0.05 * i as f32);
            s.fx(t, 0.25, Fx::Sparks, Spot::At(WORK.into()), [0.3, 0.6, -0.5], 0.5);
            s.rides(c.rig, shoe, t, 0.03, Spot::Thing(h.n, p + V(0.0, 0.022 - 0.0073 * (i + 1) as f32, 0.0)), q, Ease::Hit, [0.0; 3]);
            s.by(f, t + 0.5, 0.35, up, Ease::Out, [0.0; 3]);
            self.winces(s, t, 0.45);
        }
        self.waits(s, 3.6, 12.0);
        let when = self.files(s, 12.0, 22.0, 2.0, 0.30, 0.6, self.note(4) * 0.8);
        self.cuts(s, &when, std::array::from_fn(|i| 0.10 + 0.62 * (1.0 - ((i as f32 - 5.5) / 5.8).powi(2)).max(0.0).sqrt()));
        s.say(c.b(16.0), Voice::Victim, "what is it to walk on");
        for f in &mut self.f { f.t = f.t.max(c.b(22.2)); s.home(f, 1.9); }
        // ---- does it stand? Twice, on the iron of the floor
        let (_, r) = parts(h.at);
        let stands = Quat::from_rotation_arc(r * Vec3::Y, Vec3::NEG_Y) * r;
        let floor = V(-0.16, 0.030, 0.12);
        let foot = |y: f32| at(floor + V(0.0, y, 0.0) - stands * (p + q * V(0.0, -0.056, 0.0)), stands);
        self.holds_at(s, &h, foot(0.16), c.b(24.0) - 0.20, beats(1.6), Ease::Soft, [0.0, 0.0, 0.05]);
        for (i, n) in [24.0f32, 26.0].into_iter().enumerate() {
            let t = c.b(n);
            self.holds_at(s, &h, foot(0.16), t - 0.18, 0.5, Ease::Soft, [0.0; 3]);
            self.holds_at(s, &h, foot(0.0), t, 0.16, Ease::In, [0.0; 3]);
            s.sound(t, "arm.mill.step", Spot::At(floor), 0.78, 1.2);
            s.sound(t + 0.01, "arm.mill.knock", Spot::At(floor), 0.50, 0.8);
            s.cue(t, What::Jolt(0.02));
            self.holds_at(s, &h, foot(0.10), t + 0.30, 0.26, Ease::Out, [0.0; 3]);
            if i == 0 { s.say(t + 0.7, Voice::Victim, "knocks"); }
        }
        if c.awake() { s.sees(0, c.b(23.4), Some(Spot::At(floor))); }
        let e = self.lays_down(s, &h, 28.4, 1.9);
        s.shown(shoe, e, 0.05, false);
        e
    }

    // ------------------------------------------------------------- for the window

    /// *For the window.* Felt in place of the files, ten strokes, slow. The holes stay. Whoever is in it sees it come; and then the first thing that she sees in the glass is the box, the lamp, and no one.
    fn gloss(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        self.teeth = std::array::from_fn(|i| 0.40 + 0.10 * ((i * 5) % 7) as f32 / 7.0);
        let h = self.takes(s, 0.8, 3.8);
        // ---- they go down behind it, where the felt hangs, and come up with it on
        for i in 0..2 {
            let x = if i == 0 { -1.0f32 } else { 1.0 };
            let f = &mut self.f[i];
            s.point(f, Way::Dir(V(x * 0.10, -0.96, 0.24).normalize()), 1.2);
            s.by(f, c.b(1.6) + 0.15 * i as f32, 1.6, Spot::At(V(x * 0.62, 0.62, 1.78)), Ease::Soft, [x * 0.5, 0.2, 0.2]);
            s.shown(c.id(["felt.l", "felt.r"][i]), c.b(1.6) + 0.10 + 0.15 * i as f32, 0.06, true);
            s.sound(c.b(1.6) + 0.15 * i as f32, "arm.mill.felt", Spot::At(V(x * 0.62, 0.7, 1.7)), 0.35, 0.8);
        }
        self.come(s, c.b(5.2), &[0, 1]);
        s.say(c.b(4.6), Voice::Victim, "felt");
        let note = self.note(5) * 0.5;
        let (first, keeps) = (s.dice.below(2), rhythm(&mut s.dice));
        let stay = [2 + s.dice.below(3), 7 + s.dice.below(3)];
        for n in 0..10usize {
            let t = c.b(6.0 + 2.0 * n as f32 + 0.6 * keeps[n % 4]);
            let i = (n + first) % 2;
            let (a, b, up) = (self.over(i, 0.20, 0.020), self.over(i, 0.76, 0.020), self.over(i, 0.20, 0.10));
            let f = &mut self.f[i];
            s.by(f, t, 0.25, a, Ease::Soft, [0.0; 3]);
            s.by(f, t + beats(1.55), beats(1.55), b, Ease::Soft, [0.0; 3]);
            s.by(f, t + beats(2.6), beats(0.95), up, Ease::Soft, [0.0, 0.08, 0.0]);
            s.hum_to(t, beats(1.5), "arm.on.mill.brush", Spot::At(WORK.into()), [0.16, 0.24], [note, note * (1.0 + 0.03 * n as f32)]);
            // (it is turned at the end, for a clean side of the felt; and now and then it breathes on it first)
            let turned = beats(1.55) + s.dice.range(0.0, 0.20);
            s.sound(t + turned, "arm.mill.felt", Spot::At(WORK.into()), 0.22, 1.2);
            if s.dice.chance(0.35) { let u = t - s.dice.range(0.20, 0.36); s.sound(u, "arm.mill.breath", Spot::At(WORK.into()), 0.20, 1.5); }
            // (what is rough on it lies down: but there are notches that stay)
            let to: [f32; TEETH] = std::array::from_fn(|i| if stay.contains(&i) { 0.22 } else { self.teeth[i] + (0.50 - self.teeth[i]) * 0.35 });
            self.teeth_to(s, t + 0.3, 0.8, to);
        }
        s.say(c.b(10.4), Voice::Victim, "it comes near");
        s.say(c.b(19.0), Voice::Victim, "the holes stay");
        self.waits(s, 7.0, 24.0);
        // ---- the glass is held up to it
        let g = c.id("glass");
        let was = made_at(c.rig, g);
        let lies = lies_in(FINGERS * 0.82, V(0.0, -0.205, 0.0), V(-0.75, 0.0, -0.66).normalize(), Vec3::Y);
        { let mut r = self.r; s.fetches(c.rig, &mut r, g, lies, was, c.b(23.8), 1.6, "arm.mill.poise"); self.r = r; }
        for f in &mut self.f { f.t = f.t.max(c.b(26.4)); s.home(f, 2.0); }
        // (before what looks out of it, wherever that is: from the side of the hall)
        let eyes = Vec3::from(WORK);
        let there = at(eyes + V(-0.06, 0.10, -0.40), Quat::from_rotation_y(std::f32::consts::PI));
        self.brings(s, lies, Affine3A::from_translation(V(0.30, 0.10, -0.05)) * there, c.b(26.2), 1.6, Ease::Soft, [0.0, 0.1, -0.2]);
        self.brings(s, lies, there, c.b(27.0), 0.7, Ease::Soft, [0.0; 3]);
        s.sound(c.b(27.0), "arm.mill.glint", Spot::On(g, Vec3::ZERO), 0.55, 1.0);
        s.cue(c.b(27.0), What::Dread(0.6));
        if c.awake() { s.sees(0, c.b(26.6), Some(Spot::On(g, Vec3::ZERO))); }
        s.say(c.b(27.0) + 1.0, Voice::Victim, "no one");
        { let mut r = self.r; s.puts_back(c.rig, &mut r, g, lies, was, c.b(30.4), 1.7, "arm.mill.poise"); self.r = r; }
        let e = self.lays_down(s, &h, 30.4, 1.9);
        for b in ["felt.l", "felt.r"] { s.shown(c.id(b), c.b(28.6), 0.05, false); }
        e
    }

    // ------------------------------------------------------------- nothing to be done

    /// The table only stands here. It sings to itself, and every time that whoever sits there says something it stops.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let long = if c.j.much > 1.0 && c.j.option as usize >= MAKE.options.len() { c.j.much } else { 20.0 };
        let mut n = 1.0f32;
        while n + 5.0 < long {
            for (i, f) in self.f.iter_mut().enumerate() {
                let home = s.told(&s.hand(f.arm));
                let x = if i == 0 { -1.0f32 } else { 1.0 };
                for k in 0..6 { let up = if (k + i) % 2 == 0 { 0.055 } else { -0.055 }; s.by(f, c.b(n + 0.5 * k as f32), 0.45, home.off([x * -0.165 * up, 0.98 * up, 0.0]), Ease::Soft, [0.0; 3]); }
                s.home(f, 0.4);
            }
            for k in 0..3 { s.sound(c.b(n + k as f32), "arm.mill.stroke1", Spot::At(V(0.0, 2.9, 1.2)), 0.22, 1.25 + 0.06 * k as f32); }
            n += s.dice.range(4.0, 7.0).round();
        }
        if c.awake() { let a = s.dice.range(2.5, 6.0); s.say(c.b(a), Voice::Victim, "what is that"); self.waits(s, 1.0, long - 1.0); }
        let _ = (CUP, FELT, J::Neck);
        c.b(long)
    }
}
