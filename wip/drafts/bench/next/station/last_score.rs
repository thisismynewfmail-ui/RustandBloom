//! What the cobbler does, option by option, on the beat: beat 0 is when the table stands. `last.rs` is what it is made of, and has the shapes a plate can have.
//!
//! What lies on the cloth is drawn by whoever draws what is being made ([`Score::work`]). Under the lid over the coals it gives way to a plate of twenty-four fields in the same colours, and that is what one
//! sees being beaten: every hammer that comes down lays the field under it a little nearer to what it is going to be ([`Cobbler::lays`]). At the end, in the steam, it is what is being made once more, a
//! step further on.

use super::cradle::{self, beats, kind_of, Table, CUP, FELT};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::last::*;
use super::*;
use crate::body::{Gait, Part, FINGERS, J};
use crate::kit::Id;
use crate::phrases::{lies_in, rhythm};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Limb, Voice, What};
use glam::{Affine3A, Mat3, Quat};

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
    q: Table,
    /// when the table stands
    t0: f32,
    temper: Temper,
    kind: u8,
}
struct Cobbler<'a> {
    c: Ctx<'a>,
    /// the glove, and the tongs
    l: Hand,
    r: Hand,
    /// how far the plate has turned, in degrees
    deg: f32,
    /// where every field is just now, in the plate it is a part of
    fields: [[Affine3A; COLUMNS]; ROWS],
}
/// What was on the cloth: which thing it is, and how it lay there.
type Lay = (u8, Affine3A);

pub fn score(rig: &Rig, _: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    let own = ["shellback", "hound", "hound", "doorward", "hindsight", "shellback"][(j.option as usize).min(5)];
    let throw = s.dice.f();
    let c = Ctx { rig, j, q, t0: cradle::COMES, temper: j.temper(throw), kind: if j.kind == 0 { kind_of(own) } else { j.kind } };
    let mut w = Cobbler { c, l: s.hand(rig.arm("l")), r: s.hand(rig.arm("r")), deg: 0.0, fields: [[Affine3A::IDENTITY; COLUMNS]; ROWS] };
    w.all_mine(&mut s);
    q.comes(&mut s, rig, j);
    let end = match j.option {
        0 => w.suit(&mut s),
        1 => w.flank(&mut s),
        2 => w.blank(&mut s),
        3 => w.over_one(&mut s, false),
        4 => w.over_one(&mut s, true),
        5 => w.spare(&mut s),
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
    fn light(&self) -> Option<usize> { let b = self.id("specs"); self.rig.lamps.iter().position(|l| l.bone == b) }
    fn stop(&self) -> u8 { if self.q.stop > 0 { self.q.stop } else { [3, 2, 3, 2, 2, 3][(self.j.option as usize).min(5)] } }
    fn f(&self, r: usize, c: usize) -> Id { self.id(&format!("f{r}.{c}")) }
    fn mouth(&self) -> Spot { Spot::On(self.id("nod"), V(0.0, 0.20, -0.10)) }
}
/// How the tongs have a plate by its edge to the fire: one jaw over it and one under, coming from the side and from above. (In the space of the plate.)
fn by_the_edge() -> Affine3A {
    lies_in(TONGS, V(0.152, -0.046, 0.02), V(-0.80, -0.58, -0.10).normalize(), Vec3::Z)
}
/// How the glove has it: the palm over it.
fn under_the_palm() -> Affine3A {
    lies_in(GLOVE * 0.80, V(-0.02, 0.026, 0.02), V(0.10, -0.90, -0.42).normalize(), Vec3::X)
}
/// Where a last has what lies on it, on the plate that turns.
fn on_last(i: usize) -> (Vec3, Quat) {
    let q = Quat::from_rotation_y((60.0 * i as f32).to_radians());
    (q * (Vec3::from(WORK) - Vec3::from(WHEEL)), q)
}

impl<'a> Cobbler<'a> {
    // ------------------------------------------------------------- small things

    fn all_mine(&self, s: &mut Score) {
        for b in hidden(self.c.rig) { s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
    }
    /// Its place on the cloth, as whatever it is now.
    fn on_the_cloth(&self, s: &mut Score, there: bool) -> Lay {
        let (c, q) = (self.c, self.c.q);
        let l = cradle::lies(c.kind);
        let n = s.making(Spot::On(q.root, l.at.into()), l.turn);
        if !there { s.size(n, 0.0, 0.001, 0.0, Ease::Line); }
        (n, at(q.at + Vec3::from(l.at), l.turn))
    }
    /// All the fields of the plate as they lie in such a form, from the first second on.
    fn begins_as(&mut self, s: &mut Score, f: Form, gap: f32) {
        for r in 0..ROWS { for k in 0..COLUMNS {
            self.fields[r][k] = field(f, r, k, gap);
            let (p, q) = parts(self.fields[r][k]);
            s.rides(self.c.rig, self.c.f(r, k), 0.0, 0.0, Spot::On(self.c.id("piece"), p), q, Ease::Line, [0.0; 3]);
        } }
    }
    fn glows(&self, s: &mut Score, t: f32, long: f32, heat: f32) {
        for r in 0..ROWS { for k in 0..COLUMNS { s.go(self.c.f(r, k), Dof::Heat, t, long, heat, Ease::Soft); } }
        for n in ["shins.0", "shins.1", "cuffs.0", "cuffs.1"] { s.go(self.c.id(n), Dof::Heat, t, long, heat, Ease::Soft); }
    }
    /// The last that is wanted comes to the front, by the shorter way.
    fn brings(&mut self, s: &mut Score, last: usize, t: f32, long: f32) {
        let want = -60.0 * last as f32;
        let d = (want - self.deg + 540.0).rem_euclid(360.0) - 180.0;
        if d.abs() < 1.0 { return; }
        self.deg += d;
        turns_the_wheel(s, self.c.rig, t, long, self.deg);
    }
    fn tongs(&mut self, s: &mut Score, lies: Affine3A, to: Affine3A, t: f32, long: f32, e: Ease, arc: [f32; 3]) {
        s.carries(self.c.rig, &mut self.r, lies, to, t, long, e, arc);
    }
    /// The tongs draw back from wherever they are.
    fn off(&mut self, s: &mut Score, left: bool, by: [f32; 3], long: f32) {
        let h = if left { &mut self.l } else { &mut self.r };
        s.open(h, 0.95, 0.16, Ease::Out);
        let to = s.told(h).off(by);
        s.to(h, to, long, Ease::Out);
    }
    /// It hums, from `a` to `b`, and stops for whatever is in `but`.
    fn hums(&self, s: &mut Score, a: f32, b: f32, but: &[(f32, f32)]) {
        let mut t = a;
        for (x, y) in but.iter().copied().chain([(b, b)]) {
            if x - t > 1.2 { s.hum_to(self.c.b(t), beats(x - t), "arm.on.mill.hums", self.c.mouth(), [0.13, 0.13], [1.12, 1.12]); }
            t = y;
        }
    }
    /// It hurts, over there: what is struck is still hers.
    fn winces(&self, s: &mut Score, t: f32, much: f32) {
        let how = s.dice.range(0.85, 1.2);
        s.cue(t, What::Hurt(much * how));
        if !self.c.awake() { return; }
        for e in 0..2 { s.lid(0, e, t, 0.06, Some(0.15)); s.lid(0, e, t + 0.22 + 0.3 * much, 0.2, None); }
        for i in 0..2 { if self.c.q.arms[i] { let d = s.dice.range(0.7, 1.1); s.bends(Limb::On(0, i), FINGERS, t + 0.03, 0.10, Some(70.0 * much * d), Ease::Snap); s.bends(Limb::On(0, i), FINGERS, t + 0.45, 0.6, Some(10.0), Ease::Soft); } }
    }
    /// Until then she looks at whatever she looks at, as her temper is.
    /// She bides her time from beat to beat; and now and then something goes wrong meanwhile, as it does wherever anything is done by hand.
    fn waits(&self, s: &mut Score, a: f32, b: f32) {
        let c = self.c;
        let (from, to) = (c.b(a), c.b(b));
        let wrong = if s.dice.chance(0.5) { goes_wrong(s, c.rig, &c.q, c.j, c.temper, &[Gap { lamp: c.light(), ..Gap::new(from + 0.3, to - 0.3) }], 1) } else { vec![] };
        bides_between(s, &c.q, c.j, c.temper, from, to, Spot::At(WORK.into()), c.mouth(), [true; 2], &wrong);
    }
    fn leaves(&mut self, s: &mut Score, t: f32) {
        let c = self.c;
        for h in [&mut self.l, &mut self.r] { h.t = h.t.max(t - 0.2); s.home(h, 1.5); }
        let d = (0.0 - self.deg + 540.0).rem_euclid(360.0) - 180.0;
        if d.abs() > 1.0 { self.deg += d; turns_the_wheel(s, c.rig, t + 0.1, 1.5, self.deg); }
        s.say(t + 0.7, Voice::Head, "next");
        c.q.goes(s, c.rig, t + beats(1.4));
    }

    // ------------------------------------------------------------- the coals, the trough

    /// From the cloth on to the grid; the lid comes down over it, and the bellows. What comes out from under it is a plate of twenty-four fields, and glows. In beats: when it is on the grid, when
    /// the lid shuts, and when it opens.
    #[allow(clippy::too_many_arguments)]
    fn heats(&mut self, s: &mut Score, (n, x): Lay, form: Form, gap: f32, [grid, shuts, opens]: [f32; 3], with: &[&str]) {
        let (c, q) = (self.c, self.c.q);
        self.begins_as(s, form, gap);
        let edge = q.at + V(FELT[0] + s.dice.range(0.02, 0.12), FELT[1] + 0.045, 0.165);
        let way = V(-0.16, -0.68, -0.71).normalize();
        let inv = x.inverse();
        let lies = lies_in(TONGS, inv.transform_point3(edge), inv.transform_vector3(way), inv.transform_vector3(Vec3::X));
        let from = |d: Vec3| Affine3A::from_translation(d) * x;
        let takes = grid - 1.5;
        s.open(&self.r, 1.0, 0.5, Ease::Soft);
        self.tongs(s, lies, from(V(0.0, 0.22, 0.20)), c.b(takes) - 0.45, 1.6, Ease::Soft, [0.0, 0.1, 0.0]);
        self.tongs(s, lies, x, c.b(takes) - 0.08, 0.35, Ease::Oil, [0.0; 3]);
        s.open(&self.r, 0.16, 0.12, Ease::Hit);
        s.sound(c.b(takes), "arm.mill.clip", Spot::thing(n), 0.40, 0.9);
        if c.awake() { s.sees(0, c.b(takes) - 0.3, Some(Spot::thing(n))); }
        self.r.t = self.r.t.max(c.b(takes) + 0.04);
        { let mut h = self.r; s.takes_as_it_is(c.rig, &mut h, n, lies); self.r = h; }
        let there = Affine3A::from_translation(Vec3::from(COALS) - (q.at + V(FELT[0], FELT[1], 0.0))) * x;
        self.tongs(s, lies, from(V(0.05, 0.34, 0.10)), c.b(takes) + 0.45, 0.4, Ease::Out, [0.0; 3]);
        self.tongs(s, lies, Affine3A::from_translation(Vec3::Y * 0.16) * there, c.b(grid) - 0.25, 1.0, Ease::Soft, [0.0, 0.16, 0.0]);
        self.tongs(s, lies, there, c.b(grid), 0.25, Ease::Oil, [0.0; 3]);
        s.sound(c.b(grid), "arm.mill.plate", Spot::At(COALS.into()), 0.38, 0.9);
        let (p, r) = parts(there);
        s.lay(n, c.b(grid) + 0.06, 0.02, Spot::At(p), r, Ease::Line, [0.0; 3]);
        self.off(s, false, [-0.24, 0.42, -0.06], 0.45);
        // ---- the lid
        let (lid, shut) = (c.id("lid"), c.b(shuts));
        s.go(lid, Dof::RX, shut - 0.42, 0.42, -96.0, Ease::In);
        s.sound(shut, "arm.mill.lid", Spot::At(COALS.into()), 0.62, 0.75);
        s.say(shut + 0.4, Voice::Victim, "over the coals");
        s.size(n, shut + 0.02, 0.01, 0.0, Ease::Line);
        let piece = c.id("piece");
        s.rides(c.rig, piece, 0.0, 0.0, Spot::At(Vec3::from(COALS) + Vec3::Y * 0.040), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.shown(piece, shut + 0.03, 0.02, true);
        for (i, b) in with.iter().enumerate() {
            // (what else lies there lies on it, and goes with it)
            s.rides(c.rig, c.id(b), 0.0, 0.0, Spot::On(piece, V([-0.005, 0.02][i], 0.026 + 0.020 * i as f32, [-0.055, 0.075][i])), Quat::from_rotation_y([1.57, 1.50][i]), Ease::Line, [0.0; 3]);
            s.shown(c.id(b), shut + 0.03, 0.02, true);
        }
        // ---- three strokes of the bellows, or two
        let open = c.b(opens);
        let n = ((open - shut) / 0.85).floor().max(1.0) as usize;
        s.hum_to(shut, open - shut, "arm.on.mill.coals", Spot::At(COALS.into()), [0.18, 0.46], [0.9, 1.15]);
        for i in 0..n {
            let t = shut + 0.18 + (open - shut - 0.2) * i as f32 / n as f32;
            s.go(c.id("bellows"), Dof::Long, t, 0.34, -0.28, Ease::Soft);
            s.go(c.id("bellows.top"), Dof::Y, t, 0.34, -0.087, Ease::Soft);
            s.go(c.id("bellows"), Dof::Long, t + 0.36, 0.40, 0.0, Ease::Soft);
            s.go(c.id("bellows.top"), Dof::Y, t + 0.36, 0.40, 0.0, Ease::Soft);
            s.sound(t, "arm.mill.breath", Spot::On(c.id("bellows.top"), Vec3::ZERO), 0.30, 0.7);
            s.go(c.id("embers"), Dof::Heat, t + 0.1, 0.25, 0.34, Ease::Out);
            s.go(c.id("embers"), Dof::Heat, t + 0.5, 0.35, 0.18, Ease::Soft);
            s.fx(t + 0.1, 0.5, Fx::Embers, Spot::At(Vec3::from(COALS) + V(0.0, 0.06, -0.38)), [0.0, 1.0, -0.4], 0.7);
        }
        s.go(c.id("embers"), Dof::Heat, open + 0.6, 1.6, 0.0, Ease::Soft);
        self.glows(s, shut + 0.05, 0.1, 0.60);
        s.go(lid, Dof::RX, open, 0.55, 0.0, Ease::Soft);
        s.sound(open, "arm.mill.unlatch", Spot::At(COALS.into()), 0.40, 0.8);
        s.fx(open + 0.1, 0.7, Fx::Embers, Spot::At(COALS.into()), [0.0, 1.0, 0.0], 1.0);
        s.fx(open + 0.05, 1.2, Fx::Smoke, Spot::At(COALS.into()), [0.0, 1.0, 0.1], 0.35);
        s.say(open + 0.7, Voice::Head, "straw yellow");
    }
    /// The tongs take it off the grid and lay it on the last that is in front, on the beat.
    fn on_to_the_last(&mut self, s: &mut Score, last: usize, beat: f32, takes: f32) {
        let c = self.c;
        let lies = by_the_edge();
        let piece = c.id("piece");
        let grid = at(Vec3::from(COALS) + Vec3::Y * 0.040, Quat::IDENTITY);
        self.brings(s, last, c.b(takes) - 1.5, 1.4);
        { let mut h = self.r; s.fetches(c.rig, &mut h, piece, lies, grid, c.b(takes), 1.2, "arm.mill.clip"); self.r = h; }
        self.tongs(s, lies, Affine3A::from_translation(V(-0.10, 0.42, -0.05)) * grid, c.b(takes) + 0.55, 0.45, Ease::Out, [0.0; 3]);
        let t = c.b(beat);
        let to = Affine3A::from_translation(WORK.into());
        self.tongs(s, lies, Affine3A::from_translation(V(0.05, 0.16, -0.02)) * to, t - 0.22, t - 0.22 - c.b(takes) - 0.55, Ease::Soft, [0.0, 0.10, -0.12]);
        self.tongs(s, lies, to, t, 0.20, Ease::In, [0.0; 3]);
        s.sound(t, "arm.mill.set", Spot::At(WORK.into()), 0.52, 1.2);
        s.fx(t, 0.4, Fx::Embers, Spot::At(WORK.into()), [0.0, 1.0, 0.0], 0.5);
        self.fixes(s, last, t + 0.02);
        if c.awake() { s.sees(0, t - 0.6, Some(Spot::At(WORK.into()))); }
        // (they stay by it: it may want turning)
        s.open(&self.r, 0.45, 0.2, Ease::Out);
        let by = s.told(&self.r).off([0.20, 0.13, 0.05]);
        s.to(&mut self.r, by, 0.6, Ease::Soft);
    }
    /// From then on it lies on that last, and goes round with it.
    fn fixes(&self, s: &mut Score, last: usize, t: f32) {
        let (p, q) = on_last(last);
        s.rides(self.c.rig, self.c.id("piece"), t, 0.03, Spot::On(self.c.id("wheel"), p), q, Ease::Line, [0.0; 3]);
    }
    /// Off the last, and into the water on the beat: it screams.
    fn quenches(&mut self, s: &mut Score, takes: f32, plunges: f32, out: f32) {
        let c = self.c;
        let (lies, piece) = (by_the_edge(), c.id("piece"));
        let here = Affine3A::from_translation(WORK.into());
        self.r.t = self.r.t.max(c.b(takes) - 0.9);
        self.tongs(s, lies, here, c.b(takes), 0.7, Ease::Soft, [0.0; 3]);
        s.open(&self.r, 0.16, 0.14, Ease::Hit);
        s.sound(c.b(takes) + 0.05, "arm.mill.clip", Spot::At(WORK.into()), 0.35, 1.0);
        s.holds(c.rig, self.r.arm, piece, lies, c.b(takes) + 0.05);
        self.r.t = self.r.t.max(c.b(takes) + 0.12);
        // (on its edge, as one puts a plate in a rack)
        let wet = Vec3::from(TROUGH);
        let edge = Quat::from_rotation_z(-0.95) * Quat::from_rotation_y(0.25);
        self.tongs(s, lies, at(Vec3::from(WORK) + V(-0.10, 0.34, -0.06), Quat::from_rotation_z(-0.3)), c.b(takes) + 0.75, 0.55, Ease::Out, [0.0; 3]);
        self.tongs(s, lies, at(wet + V(0.0, 0.42, 0.0), edge), c.b(plunges) - 0.24, c.b(plunges) - 0.24 - c.b(takes) - 0.75, Ease::Soft, [0.0, 0.12, 0.0]);
        self.tongs(s, lies, at(wet + V(0.0, -0.05, 0.0), edge), c.b(plunges), 0.22, Ease::In, [0.0; 3]);
        let top = Spot::At(wet + Vec3::Y * 0.02);
        s.sound(c.b(plunges), "arm.mill.quench", top, 0.75, 0.9);
        s.fx(c.b(plunges), beats(out - plunges) + 0.4, Fx::Steam, top, [0.0, 1.0, 0.0], 1.0);
        s.fx(c.b(plunges), 0.3, Fx::Water, top, [0.0, 1.0, 0.0], 0.8);
        s.hum_to(c.b(plunges) + 0.2, beats(out - plunges) + 1.0, "arm.on.mill.steamwait", top, [0.45, 0.10], [1.1, 0.7]);
        s.go(c.id("water"), Dof::Y, c.b(plunges), 0.12, 0.018, Ease::Out);
        s.go(c.id("water"), Dof::Y, c.b(plunges) + 0.2, 0.9, 0.0, Ease::Soft);
        self.glows(s, c.b(plunges), 0.5, 0.0);
        self.winces(s, c.b(plunges), 0.55);
        s.say(c.b(plunges) + 0.8, Voice::Victim, "into the water");
        s.shake(&self.r, beats(out - plunges) * 0.8, 0.004, 17.0);
        self.tongs(s, lies, at(wet + V(0.0, 0.40, -0.06), edge), c.b(out) + 0.5, 0.5, Ease::Out, [0.0; 3]);
        s.fx(c.b(out) + 0.3, 1.8, Fx::Water, Spot::On(piece, V(0.0, -0.03, 0.10)), [0.0, -1.0, 0.0], 0.30);
        s.fx(c.b(out) + 0.2, 2.6, Fx::Steam, Spot::On(piece, Vec3::ZERO), [0.0, 1.0, 0.0], 0.35);
    }
    /// It is held up before her, its outside to her; until when.
    fn shows_her(&mut self, s: &mut Score, from: f32, until: f32) {
        let c = self.c;
        let p = c.q.there(CUP) + V(0.66, 0.235, 0.0);
        let q = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y));
        let lies = by_the_edge();
        self.tongs(s, lies, at(p, q), c.b(from), beats(1.5), Ease::Soft, [0.0, 0.14, 0.0]);
        if c.awake() { s.sees(0, c.b(from) - 0.5, Some(Spot::At(p))); for e in 0..2 { s.lid(0, e, c.b(from), 0.2, Some(1.15)); s.lid(0, e, c.b(until), 0.4, None); } }
        let mid = (from + until) * 0.5;
        let tilt = s.dice.sign() * s.dice.range(0.14, 0.24);
        self.tongs(s, lies, at(p, Quat::from_rotation_y(tilt) * q), c.b(mid), 0.8, Ease::Soft, [0.0; 3]);
        self.tongs(s, lies, at(p, q), c.b(until), 0.7, Ease::Soft, [0.0; 3]);
    }
    /// It is laid on the cloth and steams; and in the steam it is what is being made, a step further on. Says when.
    fn lays_down(&mut self, s: &mut Score, (n, x): Lay, beat: f32, long: f32) -> f32 {
        let c = self.c;
        let (lies, piece) = (by_the_edge(), c.id("piece"));
        let on = at(c.q.at + V(FELT[0], FELT[1] + 0.075, 0.0), Quat::IDENTITY);
        let t = c.b(beat);
        self.tongs(s, lies, Affine3A::from_translation(Vec3::Y * 0.16) * on, t - 0.3, beats(long) - 0.3, Ease::Soft, [0.0, 0.10, 0.0]);
        self.tongs(s, lies, on, t, 0.28, Ease::Oil, [0.0; 3]);
        s.sound(t, "arm.mill.plate", c.q.on([-0.17, 0.8, 0.0]), 0.42, 0.95);
        let (p, r) = parts(on);
        s.rides(c.rig, piece, t + 0.02, 0.03, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        // (it goes up and to the machine, away from both of them)
        s.fx(t - 0.1, 1.5, Fx::Steam, c.q.on([-0.10, 0.84, 0.10]), [0.10, 1.0, 0.60], 0.55);
        s.sound(t + 0.05, "arm.mill.hiss", c.q.on([-0.17, 0.84, 0.0]), 0.30, 1.2);
        self.off(s, false, [0.20, 0.34, 0.24], 0.5);
        let (p, r) = parts(x);
        // (nobody sees it on its way: it is what lies there)
        s.lay(n, t - 2.5, 2.4, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        s.size(n, t + 0.42, 0.06, 1.0, Ease::Soft);
        s.shown(piece, t + 0.44, 0.05, false);
        for b in ["shins", "cuffs", "slot", "rivet0", "rivet1"] { s.shown(c.id(b), t + 0.44, 0.02, false); }
        for i in 0..EYES { s.shown(c.id(&format!("eye{i}")), t + 0.44, 0.02, false); }
        s.deed(t + 0.5, Deed::Serve(c.stop()));
        if c.awake() { s.sees(0, t, Some(Spot::thing(n))); }
        t + 0.55
    }

    // ------------------------------------------------------------- two players

    /// One row runs along the keys, from left to right (`up`) or back, in so many beats. Says when each of the eight columns had its last blow.
    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, s: &mut Score, row: usize, from: f32, long: f32, up: bool, form: Form, loud: f32) -> [f32; COLUMNS] {
        let mut at = [0.0f32; COLUMNS];
        let keeps = rhythm(&mut s.dice);
        for k in 0..ROW {
            let i = if up { k } else { ROW - 1 - k };
            let late = s.dice.range(-0.010, 0.012);
            let t = self.c.b(from) + beats(long) * (k as f32 + 0.8 * keeps[k % 4]) / ROW as f32 + late;
            let x = (i as f32 - 5.0) * STEP + if row == 1 { STEP * 0.5 } else { 0.0 };
            let l = loud * s.dice.range(0.8, 1.1);
            stroke(s, self.c.rig, (row, i), t, dips(form, x), l);
            at[((i as f32 + 0.5) / ROW as f32 * COLUMNS as f32) as usize] = t;
        }
        at
    }
    /// All of them at once, on the beat.
    fn chord(&mut self, s: &mut Score, n: f32, form: Form, loud: f32) -> [f32; COLUMNS] {
        let t = self.c.b(n);
        for row in 0..2 { for i in 0..ROW { let x = (i as f32 - 5.0) * STEP + if row == 1 { STEP * 0.5 } else { 0.0 }; stroke(s, self.c.rig, (row, i), t + 0.004 * row as f32, dips(form, x), 0.0); } }
        let on = Spot::At(WORK.into());
        let pitch = s.dice.range(1.10, 1.22);
        s.sound(t, "arm.mill.hammer", on, loud, pitch);
        s.sound(t + 0.01, "arm.mill.tack", on, loud * 0.6, 0.8);
        s.cue(t, What::Jolt(0.02 * loud));
        s.fx(t, 0.35, Fx::Slag, on, [0.0, 1.0, -0.6], 0.35 * loud);
        // (now and then one of them stays where it is, for it is hot there. It comes away by itself, a little late, and everybody has heard it)
        if s.dice.chance(0.20) {
            let (row, i) = (s.dice.below(2), s.dice.below(ROW));
            let q = self.c.id(&format!("ham{row}.{i}"));
            let (down, late) = (s.now(q, Dof::RX, t + 0.005), t + s.dice.range(0.55, 0.85));
            s.go(q, Dof::RX, t + 0.008, 0.01, down, Ease::Line);
            s.go(q, Dof::RX, late, 0.08, -LIFTED[row] * 0.15, Ease::Snap);
            s.go(q, Dof::RX, late + 0.09, 0.30, 0.0, Ease::Soft);
            s.sound(late, "arm.mill.unstick", on, 0.35, 1.5);
            s.sound(late + 0.09, "arm.mill.tack", on, 0.22, 1.6);
        }
        [t; COLUMNS]
    }
    /// The fields of those rows come so much nearer to what they are to be, each at its own blow.
    fn lays(&mut self, s: &mut Score, rows: &[usize], form: Form, gap: f32, u: f32, when: &[f32; COLUMNS]) {
        let piece = self.c.id("piece");
        for r in rows { for k in 0..COLUMNS {
            let to = between(self.fields[*r][k], field(form, *r, k, gap), u);
            self.fields[*r][k] = to;
            let (p, q) = parts(to);
            s.rides(self.c.rig, self.c.f(*r, k), when[k] + 0.006, 0.055, Spot::On(piece, p), q, Ease::Out, [0.0; 3]);
        } }
    }
    /// A round for both of them: the one runs up, the other back, and so on; and at the end all at once.
    fn round(&mut self, s: &mut Score, from: f32, runs: usize, form: Form, loud: f32) -> ([f32; COLUMNS], [f32; COLUMNS]) {
        let up = s.dice.chance(0.5);
        let first = s.dice.below(2);
        let mut last = [self.c.b(from); COLUMNS];
        for i in 0..runs {
            // (in the third they run against one another)
            if i == 2 { let a = self.run(s, first, from + 2.0, 0.95, up, form, loud * 0.8); let b = self.run(s, 1 - first, from + 2.0, 0.95, !up, form, loud * 0.8); for k in 0..COLUMNS { last[k] = a[k].max(b[k]); } }
            else { last = self.run(s, (first + i) % 2, from + i as f32, 0.95, up ^ (i == 1), form, loud); }
        }
        (last, self.chord(s, from + runs as f32, form, 0.62 + 0.10 * loud))
    }

    // ------------------------------------------------------------- back, shins, cuffs

    /// *Back, shins, cuffs*, over the shape of whoever has ordered.
    fn suit(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let work = self.on_the_cloth(s, true);
        self.heats(s, work, Form::Back, 0.0, [2.3, 3.0, 5.6], &["shins", "cuffs"]);
        self.on_to_the_last(s, WOOD, 9.0, 6.6);
        self.glows(s, c.b(9.5), beats(12.0), 0.22);
        self.hums(s, 0.4, 9.0, &[(3.0, 4.6)]);
        self.waits(s, 1.6, 6.4);
        // ---- the glove has the small ones off it, and lays each pair on a last of its own
        for (i, (b, last, takes, puts)) in [("cuffs", PLAIN, 9.7f32, 10.6f32), ("shins", HORN, 11.2, 11.9)].into_iter().enumerate() { self.sets_aside(s, b, last, takes, puts, i); }
        // ---- "where has it been mended?"
        let said = self.asks_where(s, 9.6);
        let splits = !said && s.dice.chance(0.25);
        if splits { return self.goes_on_with_a_plain_one(s, work); }
        let eyes = self.eyes(s);
        // ---- eight rounds: breast, shins, cuffs, shins; the breast; cuffs, shins; and the breast once more
        for (n, what) in [0u8, 1, 2, 1, 0, 2, 1, 0].into_iter().enumerate() {
            let from = 12.0 + 3.0 * n as f32;
            let form = if what == 0 { Form::Breast } else { Form::Flank };
            let runs = 2;
            let (_, end) = if what == 0 {
                let a = self.run(s, n % 2, from, 0.95, n != 4, Form::Back, 0.34);
                let u = [0.36f32, 0.62, 1.0][[0, 0, 0, 0, 1, 1, 1, 2][n]];
                self.lays(s, &[0, 1], Form::Breast, 0.0, u, &a);
                let b = self.run(s, 1 - n % 2, from + 1.0, 0.95, n == 4, Form::Back, 0.34);
                self.lays(s, &[2], Form::Breast, 0.0, u, &b);
                (b, self.chord(s, from + 2.0, Form::Breast, 0.66))
            } else {
                let (a, b) = self.round(s, from, runs, form, 0.26);
                // (every time a little narrower; and the second time a ring of brass goes round them)
                let name = ["", "shins", "cuffs"][what as usize];
                let nth = match n { 1 | 2 => 1.0, 3 | 5 => 2.0, _ => 3.0 };
                for q in 0..2 { s.go(c.id(&format!("{name}.{q}")), Dof::Wide, b[0], 0.06, -0.045 * nth, Ease::Hit); }
                if n == 3 || n == 5 { for q in 0..2 { s.shown(c.id(&format!("{name}.rim{q}")), b[0], 0.04, true); } s.sound(b[0] + 0.05, "arm.mill.ring1", Spot::At(WORK.into()), 0.35, 1.1); }
                (a, b)
            };
            self.winces(s, end[0], if n == 0 { 0.5 } else { 0.22 });
            if n == 0 { s.say(end[0] + 0.5, Voice::Victim, "the first blow"); }
            if n == 2 { s.say(end[0] - 0.8, Voice::Victim, "in time"); }
            // ---- the fifth is done: the holes have been gone over, and left
            if n == 4 {
                let t = c.b(27.0);
                self.chord(s, 27.0, Form::Breast, 0.85);
                for (i, (p, q)) in eyes.iter().enumerate() {
                    let b = c.id(&format!("eye{i}"));
                    s.rides(c.rig, b, 0.0, 0.0, Spot::On(c.id("piece"), *p), *q, Ease::Line, [0.0; 3]);
                    s.shown(b, t, 0.03, true);
                }
                s.sound(t + 0.02, "arm.mill.rivet", Spot::At(WORK.into()), 0.75, 1.1);
                s.sound(t + 0.10, "arm.mill.ring3", Spot::At(WORK.into()), 0.30, 1.2);
                if c.awake() { s.sees(0, t - 0.4, Some(Spot::At(WORK.into()))); s.lips(0, t + 0.2, 0.2, Some(0.3)); s.lips(0, t + 1.4, 0.5, None); }
                s.say(t + 1.0, Voice::Victim, "ringed with brass");
                if s.dice.chance(0.5) { s.say(t + 2.6, Voice::Watcher, "brass"); }
            }
            // ---- round goes the plate
            if n < 7 { let next = [WOOD, HORN, PLAIN][[1usize, 2, 1, 0, 2, 1, 0][n]]; let t = if n == 4 { 27.3 } else { from + 2.25 }; self.brings(s, next, c.b(t), beats(0.62)); if n % 2 == 1 || n == 4 { self.pushes(s, c.b(t), beats(0.62)); } }
            if n == 1 { self.waits(s, from, from + 5.0); }
            if n == 5 { self.waits(s, from + 0.4, from + 5.0); }
        }
        let (a, b) = (s.dice.range(28.6, 29.6), s.dice.range(33.0, 34.0));
        self.hums(s, 15.0, 36.0, &[(23.6, 28.0), (a, b)]);
        if c.awake() { s.say(c.b(a) - 0.2, Voice::Victim, "hums with him"); s.say(c.b(a) + 1.8, Voice::Head, "stops humming"); }
        // ---- the water; and the small ones after it
        self.quenches(s, 36.4, 38.0, 44.0);
        self.into_the_water(s, "shins", HORN, 38.6, 40.4);
        self.into_the_water(s, "cuffs", PLAIN, 41.4, 43.0);
        self.shows_her(s, 48.0, 50.6);
        s.say(c.b(48.4), Voice::Victim, "somebody else's shape");
        s.say(c.b(46.0), Voice::Head, "holds it up");
        self.lays_down(s, work, 52.4, 1.6)
    }
    /// The glove lifts a pair off the plate, and lays it on a last beside it.
    fn sets_aside(&mut self, s: &mut Score, b: &str, last: usize, takes: f32, puts: f32, i: usize) {
        let c = self.c;
        let id = c.id(b);
        let lies = lies_in(GLOVE * 0.84, V(0.0, 0.020, 0.0), V(0.05, -0.92, -0.38).normalize(), Vec3::X);
        let here = at(Vec3::from(WORK) + V([0.02, -0.005][i], [0.046, 0.026][i], [0.075, -0.055][i]), Quat::from_rotation_y([1.50, 1.57][i]));
        { let mut h = self.l; s.fetches(c.rig, &mut h, id, lies, here, c.b(takes), 1.0, "arm.mill.glove"); self.l = h; }
        let (p, q) = self.beside(last, V(0.0, -0.004, [0.0, -0.045][i]));
        { let mut h = self.l; s.puts_back(c.rig, &mut h, id, lies, at(p, q), c.b(puts), beats(puts - takes) - 0.1, "arm.mill.plate"); self.l = h; }
        let (p, q) = on_last(last);
        s.rides(c.rig, id, c.b(puts) + 0.08, 0.02, Spot::On(c.id("wheel"), p + q * V(0.0, -0.004, [0.0, -0.045][i])), q, Ease::Line, [0.0; 3]);
    }
    /// Where a last is just now, with what lies on it.
    fn beside(&self, last: usize, d: Vec3) -> (Vec3, Quat) {
        let turned = Quat::from_rotation_y(self.deg.to_radians());
        let (p, q) = on_last(last);
        (Vec3::from(WHEEL) + turned * (p + q * d), turned * q)
    }
    /// The glove takes a pair from its last, wherever that has got to, and lets it slide into the water.
    fn into_the_water(&mut self, s: &mut Score, b: &str, last: usize, takes: f32, drops: f32) {
        let c = self.c;
        let id = c.id(b);
        let lies = lies_in(GLOVE * 0.84, V(0.0, 0.020, 0.0), V(0.05, -0.92, -0.38).normalize(), Vec3::X);
        let (p, q) = self.beside(last, V(0.0, -0.004, if b == "shins" { -0.045 } else { 0.0 }));
        { let mut h = self.l; h.t = h.t.max(c.b(takes) - 1.4); s.fetches(c.rig, &mut h, id, lies, at(p, q), c.b(takes), 1.3, "arm.mill.glove"); self.l = h; }
        let wet = Vec3::from(TROUGH) + V(-0.30, 0.0, -0.06);
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, at(wet + Vec3::Y * 0.26, q), c.b(drops) - 0.3, beats(drops - takes) - 0.4, Ease::Soft, [0.0, 0.16, 0.0]); self.l = h; }
        s.open(&self.l, 0.95, 0.2, Ease::Out);
        s.rides(c.rig, id, c.b(drops) - 0.22, 0.24, Spot::At(wet - Vec3::Y * 0.10), Quat::from_rotation_z(0.6) * q, Ease::In, [0.0; 3]);
        s.sound(c.b(drops), "arm.mill.quench", Spot::At(wet), 0.42, 1.35);
        s.fx(c.b(drops), 1.6, Fx::Steam, Spot::At(wet), [-0.15, 1.0, 0.55], 0.42);
        for q in 0..2 { s.shown(c.id(&format!("{b}.rim{q}")), c.b(drops) + 0.3, 0.02, false); }
        s.shown(id, c.b(drops) + 0.3, 0.02, false);
        self.l.t = self.l.t.max(c.b(drops) + 0.1);
        self.off(s, true, [0.0, 0.34, 0.10], 0.5);
        if b == "cuffs" { s.home(&mut self.l, 1.4); }
    }
    /// The glove gives the plate that turns a push.
    fn pushes(&mut self, s: &mut Score, t: f32, long: f32) {
        let rim = Vec3::from(WHEEL) + V(-0.60, 0.05, -0.18);
        if self.l.t > t - 0.35 { return; }
        s.point(&self.l, Way::Dir(V(0.35, -0.80, -0.48).normalize()), 0.6);
        s.by(&mut self.l, t, 0.9, Spot::At(rim), Ease::Soft, [0.0, 0.08, 0.0]);
        s.sound(t, "arm.mill.glove", Spot::At(rim), 0.18, 0.8);
        s.by(&mut self.l, t + long, long, Spot::At(rim + V(0.30, 0.0, -0.36)), Ease::Soft, [0.0; 3]);
        s.home(&mut self.l, 1.2);
    }
    /// "Where has it been mended?" Only she knows. Says whether she has said it.
    fn asks_where(&mut self, s: &mut Score, n: f32) -> bool {
        let c = self.c;
        s.say(c.b(n), Voice::Head, "where mended");
        if !c.awake() { s.say(c.b(n + 1.6), Voice::Head, "nobody says"); return false; }
        s.deed(c.b(n) + 0.1, Deed::Ask);
        s.sees(0, c.b(n) + 0.2, Some(c.mouth()));
        let not = match c.temper { Temper::Fights => 0.60, Temper::Numb => 0.45, Temper::Proud => 0.40, Temper::Warns => 0.25, _ => 0.10 };
        if s.dice.chance(not) { s.say(c.b(n + 1.2), Voice::Victim, "does not say"); s.say(c.b(n + 2.3), Voice::Head, "nobody says"); return false; }
        s.sees(0, c.b(n + 1.0), Some(Spot::At(WORK.into())));
        s.say(c.b(n + 1.2), Voice::Victim, "mended there");
        true
    }
    /// Where the holes are in it: more of them the more she has been through.
    fn eyes(&self, s: &mut Score) -> Vec<(Vec3, Quat)> {
        let many = ((5 - self.c.j.grade.clamp(1, 5) as i32) + s.dice.int(1, 2)).clamp(1, EYES as i32) as usize;
        let mut free: Vec<(usize, usize)> = (0..ROWS).flat_map(|r| (1..COLUMNS - 1).map(move |k| (r, k))).collect();
        s.dice.shuffle(&mut free);
        // (where they will be when it has the shape it is getting: between the fourth round and the fifth it does not change much)
        free.into_iter().take(many).map(|(r, k)| { let x = between(field(Form::Back, r, k, 0.0), field(Form::Breast, r, k, 0.0), 0.88); let (p, q) = parts(x); (p + q * V(0.006, 0.007, -0.012), q) }).collect()
    }

    /// It splits there. A plain one off the shelf has to do; and what is beaten from then on was nobody's.
    fn goes_on_with_a_plain_one(&mut self, s: &mut Score, work: Lay) -> f32 {
        let c = self.c;
        let a = self.run(s, 0, 12.0, 0.95, true, Form::Back, 0.34);
        self.lays(s, &[0, 1], Form::Breast, 0.0, 0.3, &a);
        self.run(s, 1, 13.0, 0.95, false, Form::Back, 0.34);
        self.chord(s, 14.0, Form::Back, 0.8);
        self.cracks(s, 14.0);
        s.deed(c.b(14.0) + 0.3, Deed::Wrong(1));
        s.say(c.b(14.6), Voice::Victim, "it has split");
        s.say(c.b(16.2), Voice::Head, "it has split");
        // ---- into the basket with it
        self.throws_away(s, 16.6, 19.0);
        self.a_plain_one(s, 21.0, 23.4);
        for (i, n) in [24.0f32, 27.0, 30.0, 33.0].into_iter().enumerate() {
            self.round(s, n - if i == 1 { 2.0 } else { 0.0 }, 2, Form::Back, 0.24);
        }
        s.say(c.b(27.0) + 0.9, Voice::Victim, "a plain one");
        self.waits(s, 28.0, 34.0);
        self.plain_to_the_cloth(s, work, 37.4)
    }
    /// The plate comes apart down the middle.
    fn cracks(&mut self, s: &mut Score, n: f32) {
        let c = self.c;
        let t = c.b(n);
        let piece = c.id("piece");
        for r in 0..ROWS { for k in 0..COLUMNS {
            let side = if k < COLUMNS / 2 { -1.0f32 } else { 1.0 };
            let half = at(V(side * 0.022, -0.006 - 0.006 * r as f32, 0.0), Quat::from_rotation_y(side * -0.10) * Quat::from_rotation_z(side * -0.12));
            self.fields[r][k] = half * self.fields[r][k];
            let (p, q) = parts(self.fields[r][k]);
            s.rides(c.rig, c.f(r, k), t + 0.02, 0.07, Spot::On(piece, p), q, Ease::Snap, [0.0; 3]);
        } }
        s.sound(t + 0.02, "arm.mill.crack", Spot::At(WORK.into()), 0.85, 1.0);
        s.fx(t, 0.5, Fx::Shards, Spot::At(WORK.into()), [0.0, 1.0, -0.3], 0.8);
        self.winces(s, t, 0.9);
        s.cue(t + 0.1, What::Dread(0.5));
    }
    /// The glove takes it from the last (or from wherever it lies: `from`) and lets it fall into the basket, on the beat.
    fn throws_away(&mut self, s: &mut Score, takes: f32, falls: f32) {
        let c = self.c;
        let (piece, lies) = (c.id("piece"), under_the_palm());
        let here = Affine3A::from_translation(WORK.into());
        { let mut h = self.l; s.fetches(c.rig, &mut h, piece, lies, here, c.b(takes), 1.2, "arm.mill.glove"); self.l = h; }
        self.into_the_basket(s, lies, takes, falls);
    }
    fn into_the_basket(&mut self, s: &mut Score, lies: Affine3A, takes: f32, falls: f32) {
        let c = self.c;
        let piece = c.id("piece");
        let over = at(Vec3::from(BASKET) + Vec3::Y * 1.02, Quat::from_rotation_y(0.8) * Quat::from_rotation_x(0.5));
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, over, c.b(falls) - 0.42, beats(falls - takes) - 0.6, Ease::Soft, [0.0, 0.25, 0.0]); self.l = h; }
        s.open(&self.l, 0.95, 0.16, Ease::Out);
        s.rides(c.rig, piece, c.b(falls) - 0.36, 0.36, Spot::At(Vec3::from(BASKET) + Vec3::Y * 0.50), Quat::from_rotation_y(1.4) * Quat::from_rotation_x(1.2), Ease::In, [0.0; 3]);
        s.sound(c.b(falls), "arm.mill.clang", Spot::At(Vec3::from(BASKET) + Vec3::Y * 0.4), 0.55, 1.15);
        s.shown(piece, c.b(falls) + 1.0, 0.05, false);
        self.l.t = self.l.t.max(c.b(falls) - 0.1);
    }
    /// One off the shelf, on to the last that has no particular shape.
    fn a_plain_one(&mut self, s: &mut Score, takes: f32, puts: f32) {
        let c = self.c;
        let plain = c.id("plain");
        let was = crate::phrases::made_at(c.rig, plain);
        { let mut h = self.l; s.fetches(c.rig, &mut h, plain, on_the_shelf(), was, c.b(takes), 1.4, "arm.mill.plate"); self.l = h; }
        self.brings(s, PLAIN, c.b(takes) - 0.4, 1.3);
        let to = at(Vec3::from(WORK) + V(0.0, 0.004, 0.0), flat());
        { let mut h = self.l; s.puts_back(c.rig, &mut h, plain, on_the_shelf(), to, c.b(puts), beats(puts - takes) - 0.1, "arm.mill.set"); self.l = h; }
        let (p, q) = on_last(PLAIN);
        s.rides(c.rig, plain, c.b(puts) + 0.08, 0.02, Spot::On(c.id("wheel"), p + V(0.0, 0.004, 0.0)), q * flat(), Ease::Line, [0.0; 3]);
        s.home(&mut self.l, 1.4);
    }
    /// And from there on to the cloth: under a cloud of steam from a wet rag it is what is being made.
    fn plain_to_the_cloth(&mut self, s: &mut Score, (n, x): Lay, beat: f32) -> f32 {
        let c = self.c;
        let plain = c.id("plain");
        let was = crate::phrases::made_at(c.rig, plain);
        let lies = on_the_shelf();
        let here = at(Vec3::from(WORK) + V(0.0, 0.004, 0.0), flat());
        { let mut h = self.l; h.t = h.t.max(c.b(beat - 3.0)); s.fetches(c.rig, &mut h, plain, lies, here, c.b(beat - 1.9), 1.1, "arm.mill.glove"); self.l = h; }
        let on = at(c.q.at + V(FELT[0], FELT[1] + 0.06, 0.0), flat());
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, Affine3A::from_translation(Vec3::Y * 0.15) * on, c.b(beat) - 0.28, beats(1.6), Ease::Soft, [0.0, 0.14, 0.0]); s.carries(c.rig, &mut h, lies, on, c.b(beat), 0.26, Ease::Oil, [0.0; 3]); self.l = h; }
        let t = c.b(beat);
        s.sound(t, "arm.mill.plate", c.q.on([-0.17, 0.8, 0.0]), 0.45, 0.8);
        let (p, r) = parts(on);
        s.rides(c.rig, plain, t + 0.02, 0.03, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        s.fx(t - 0.1, 1.4, Fx::Steam, c.q.on([-0.10, 0.84, 0.10]), [0.10, 1.0, 0.60], 0.5);
        s.sound(t + 0.05, "arm.mill.hiss", c.q.on([-0.17, 0.84, 0.0]), 0.30, 1.2);
        self.off(s, true, [-0.14, 0.34, 0.24], 0.5);
        let (p, r) = parts(x);
        // (nobody sees it on its way: it is what lies there)
        s.lay(n, t - 2.5, 2.4, Spot::On(c.q.root, p - c.q.at), r, Ease::Line, [0.0; 3]);
        s.size(n, t + 0.42, 0.06, 1.0, Ease::Soft);
        // (behind every one that is taken stands another)
        s.shown(plain, t + 0.44, 0.04, false);
        let (p, q) = parts(was);
        s.rides(c.rig, plain, t + 0.6, 0.02, Spot::At(p), q, Ease::Line, [0.0; 3]);
        s.shown(plain, t + 1.0, 0.3, true);
        s.deed(t + 0.5, Deed::Serve(c.stop()));
        if c.awake() { s.sees(0, t, Some(Spot::thing(n))); }
        t + 0.55
    }

    // ------------------------------------------------------------- a flank

    /// *A flank.* Six rounds, four beats each, and every one of them lays a row over. Until the fourth is done one sees a back in it.
    fn flank(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let work = self.on_the_cloth(s, true);
        self.heats(s, work, Form::Back, 0.0, [2.3, 3.0, 5.2], &[]);
        self.on_to_the_last(s, BARREL, 8.0, 6.0);
        self.glows(s, c.b(8.5), beats(14.0), 0.20);
        self.hums(s, 0.4, 26.0, &[(3.0, 4.6), (15.0, 17.0)]);
        self.waits(s, 1.6, 6.0);
        s.say(c.b(9.0), Voice::Head, "what it is going to be");
        s.say(c.b(10.4), Voice::Victim, "still a back");
        let mut rows = [0usize, 1, 2];
        if s.dice.chance(0.5) { rows.reverse(); }
        for n in 0..6 {
            let from = 12.0 + 4.0 * n as f32;
            let now = if n < 4 { Form::Back } else { Form::Flank };
            let (last, end) = self.round(s, from, 3, now, 0.30);
            match n {
                0..=2 => self.lays(s, &[rows[n]], Form::Flank, 0.0, 0.26, &last),
                3 => {
                    // ---- and then one does not
                    self.lays(s, &rows, Form::Flank, 0.0, 0.10, &last);
                    self.lays(s, &rows, Form::Flank, 0.0, 0.84, &end);
                    s.sound(end[0] + 0.02, "arm.mill.give", Spot::At(WORK.into()), 0.62, 0.9);
                    s.cue(end[0], What::Dread(0.5));
                    if c.awake() { s.sees(0, end[0] - 0.5, Some(Spot::At(WORK.into()))); for e in 0..2 { s.lid(0, e, end[0] + 0.1, 0.12, Some(1.2)); s.lid(0, e, end[0] + 1.9, 0.5, None); } }
                    s.say(end[0] + 1.2, Voice::Victim, "not any more");
                }
                4 => self.lays(s, &rows, Form::Flank, 0.0, 0.7, &last),
                _ => self.lays(s, &rows, Form::Flank, 0.0, 1.0, &last),
            }
            self.winces(s, end[0], [0.5, 0.35, 0.25, 0.6, 0.15, 0.15][n]);
            if n == 0 { s.say(end[0] + 0.5, Voice::Victim, "the first blow"); }
            if n == 4 { self.waits(s, from + 1.0, from + 6.5); s.say(c.b(from + 1.4), Voice::Victim, "whose side is that"); }
        }
        if s.dice.chance(0.5) { s.say(c.b(33.0), Voice::Watcher, "a flank"); }
        self.quenches(s, 36.2, 38.0, 39.4);
        self.lays_down(s, work, 41.0, 1.1)
    }

    // ------------------------------------------------------------- one out of two

    /// *A little roof*, or, over a head of wood, *a shoulder over either ear*: two caps side by side, and in the end there is no seam between them.
    fn over_one(&mut self, s: &mut Score, helm: bool) -> f32 {
        let c = self.c;
        let work = self.on_the_cloth(s, true);
        let (form, last) = if helm { (Form::Helm, SKULL) } else { (Form::Roof, ARCH) };
        let gap = 0.030;
        self.heats(s, work, Form::Caps, gap, [1.5, 2.0, 3.8], &[]);
        self.on_to_the_last(s, last, 6.0, 4.4);
        self.glows(s, c.b(6.5), beats(14.0), 0.20);
        self.hums(s, 0.4, 25.0, &[(12.0, 15.0)]);
        s.say(c.b(7.0), Voice::Victim, "side by side");
        self.waits(s, 7.6, 12.0);
        if helm { s.say(c.b(8.6), Voice::Head, "the head it is for"); s.say(c.b(18.6), Voice::Victim, "whose head is that"); } else { s.say(c.b(8.6), Voice::Head, "what the roof is for"); s.say(c.b(18.6), Voice::Victim, "what is it over"); }
        for n in 0..4 {
            let from = 10.0 + 4.0 * n as f32;
            let (at, end) = self.round(s, from, 3, if n < 2 { Form::Caps } else { form }, 0.30);
            let g = gap * [0.9f32, 0.75, 0.55, 0.40][n];
            // (from the outside inwards: the ears first, and the crown last)
            self.lays(s, &[0, 1, 2], form, g, [0.30f32, 0.45, 0.60, 0.80][n], &at);
            self.winces(s, end[0], [0.45, 0.3, 0.25, 0.2][n]);
            if n == 0 { s.say(end[0] + 0.5, Voice::Victim, "the first blow"); }
        }
        // ---- the seam
        let t = c.b(27.0);
        let all = self.chord(s, 27.0, form, 0.90);
        self.lays(s, &[0, 1, 2], form, 0.0, 1.0, &all);
        s.sound(t + 0.02, "arm.mill.bite", Spot::At(WORK.into()), 0.60, 0.8);
        s.fx(t, 0.7, Fx::Slag, Spot::At(Vec3::from(WORK) + Vec3::Y * 0.02), [0.0, 1.0, 0.0], 0.8);
        s.cue(t, What::Dread(0.4));
        self.winces(s, t, 0.6);
        if c.awake() { s.sees(0, t - 0.6, Some(Spot::At(WORK.into()))); }
        s.say(t + 0.9, Voice::Victim, "no seam");
        if s.dice.chance(0.5) { s.say(t + 2.6, Voice::Watcher, "two into one"); }
        if !helm {
            self.quenches(s, 30.0, 32.0, 33.4);
            self.shows_her(s, 35.6, 36.8);
            s.say(c.b(35.9), Voice::Victim, "a roof");
            return self.lays_down(s, work, 38.4, 1.4);
        }
        // ---- a slot at the nape, for whoever is to look out behind; and two rivets
        self.chisels(s, 30.0);
        s.say(c.b(30.8), Voice::Victim, "a slot");
        for (i, n) in [34.0f32, 35.0].into_iter().enumerate() {
            let t = c.b(n);
            let b = c.id(&format!("rivet{i}"));
            stroke(s, c.rig, (i, [4, 5][i]), t, 0.0, 0.0);
            s.shown(b, t, 0.03, true);
            s.sound(t, "arm.mill.rivet", Spot::At(WORK.into()), 0.70, 1.1 + 0.05 * i as f32);
            self.winces(s, t, 0.2);
        }
        self.quenches(s, 36.0, 37.0, 38.0);
        self.lays_down(s, work, 39.6, 1.1)
    }
    /// The glove holds a chisel to it, and one blow of a hammer goes through.
    fn chisels(&mut self, s: &mut Score, n: f32) {
        let c = self.c;
        let b = c.id("chisel");
        let was = crate::phrases::made_at(c.rig, b);
        let lies = lies_in(GLOVE * 0.80, V(0.0, 0.10, 0.018), V(0.0, -0.75, -0.66).normalize(), Vec3::X);
        { let mut h = self.l; s.fetches(c.rig, &mut h, b, lies, was, c.b(n - 2.6), 1.1, "arm.mill.poise"); self.l = h; }
        // (it stands on the rim of the helm, on the side of the hall, and leans a little)
        let on = at(Vec3::from(WORK) + V(0.0, -0.046, -0.142), Quat::from_rotation_x(-0.62));
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, Affine3A::from_translation(V(0.0, 0.06, -0.05)) * on, c.b(n) - 0.6, 1.2, Ease::Soft, [0.0, 0.1, -0.1]); s.carries(c.rig, &mut h, lies, on, c.b(n) - 0.25, 0.3, Ease::Oil, [0.0; 3]); self.l = h; }
        let t = c.b(n);
        stroke(s, c.rig, (1, 5), t, 0.02, 0.0);
        s.sound(t, "arm.mill.stroke", Spot::At(WORK.into()), 0.75, 1.25);
        s.sound(t + 0.01, "arm.mill.punch", Spot::At(WORK.into()), 0.50, 1.1);
        s.shown(c.id("slot"), t, 0.03, true);
        self.winces(s, t, 0.5);
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, Affine3A::from_translation(V(0.0, -0.014, 0.010)) * on, t + 0.05, 0.06, Ease::Hit, [0.0; 3]); s.puts_back(c.rig, &mut h, b, lies, was, c.b(n + 2.4), 1.5, "arm.mill.poise"); s.home(&mut h, 1.3); self.l = h; }
    }

    // ------------------------------------------------------------- a plain one

    /// *A plain one.* Hers has split. It is held up to her, and thrown away; and one off the shelf is given two rounds, for form's sake.
    fn spare(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let work = self.on_the_cloth(s, false);
        self.begins_as(s, Form::Back, 0.0);
        // (it lies there as it came apart, in two halves)
        for r in 0..ROWS { for k in 0..COLUMNS {
            let side = if k < COLUMNS / 2 { -1.0f32 } else { 1.0 };
            self.fields[r][k] = at(V(side * 0.020, -0.004, 0.0), Quat::from_rotation_y(side * -0.09) * Quat::from_rotation_z(side * -0.10)) * self.fields[r][k];
            let (p, q) = parts(self.fields[r][k]);
            s.rides(c.rig, c.f(r, k), 0.0, 0.0, Spot::On(c.id("piece"), p), q, Ease::Line, [0.0; 3]);
        } }
        let piece = c.id("piece");
        let on = at(c.q.at + V(FELT[0], FELT[1] + 0.066, 0.0), Quat::IDENTITY);
        let (p, _) = parts(on);
        s.rides(c.rig, piece, 0.0, 0.0, Spot::On(c.q.root, p - c.q.at), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        s.set(piece, Dof::Size, 0.0);
        let lies = under_the_palm();
        { let mut h = self.l; s.fetches(c.rig, &mut h, piece, lies, on, c.b(0.8), 1.7, "arm.mill.glove"); self.l = h; }
        // ---- held up against the lamp of the spectacles: a line of light down the middle
        let p = c.q.there(CUP) + V(0.64, 0.24, 0.05);
        let q = Quat::from_mat3(&Mat3::from_cols(Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y));
        { let mut h = self.l; s.carries(c.rig, &mut h, lies, at(p, q), c.b(2.4), beats(1.4), Ease::Soft, [0.0, 0.16, 0.0]); s.carries(c.rig, &mut h, lies, at(p, Quat::from_rotation_y(0.2) * q), c.b(3.8), 0.9, Ease::Soft, [0.0; 3]); self.l = h; }
        if c.awake() { s.sees(0, c.b(1.9), Some(Spot::At(p))); }
        s.say(c.b(2.2), Voice::Head, "it has split");
        s.say(c.b(3.2), Voice::Victim, "it has split");
        self.into_the_basket(s, lies, 4.2, 6.0);
        s.say(c.b(6.0) + 0.8, Voice::Victim, "away with it");
        self.a_plain_one(s, 8.4, 10.0);
        s.say(c.b(10.0) + 0.5, Voice::Victim, "a plain one");
        self.hums(s, 11.0, 21.0, &[]);
        for n in 0..2 { self.round(s, 12.0 + 4.0 * n as f32, 3, Form::Back, 0.20); }
        s.say(c.b(16.6), Voice::Head, "for form's sake");
        self.waits(s, 12.0, 20.0);
        self.plain_to_the_cloth(s, work, 22.6)
    }

    // ------------------------------------------------------------- on to the new one

    /// *On to the new one.* A body without a head comes through the flap, paper round its feet; her flank is laid on, eight rivets, one to a beat; it flinches at the first. Then what it stands on is drawn away.
    fn blank(&mut self, s: &mut Score) -> f32 {
        let (c, q) = (self.c, self.c.q);
        let work = self.on_the_cloth(s, true);
        let (gait, tall) = match cradle::ware(c.kind) { "scout" => (Gait::Rotors, 1.10), "orderly" => (Gait::Wheels, 1.60), "post" => (Gait::Legs, 1.60), "burden" => (Gait::Fours, 1.75), _ => (Gait::Fours, 1.65) };
        let four = matches!(gait, Gait::Fours | Gait::Rotors);
        let k = tall / 1.65;
        // ---- it comes in, standing on a plate, and looks nowhere
        let cart = c.id("cart");
        let gate = Vec3::from(GATE);
        s.rides(c.rig, cart, 0.0, 0.0, Spot::At(gate + V(0.0, 0.0, 0.95)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
        let on = Spot::On(cart, V(0.0, 0.002, 0.0));
        s.goes(1, 0.0, 0.0, gait, tall, on, Quat::IDENTITY, Ease::Line);
        s.consists(1, 0.0, Part::Torso.bit() | Part::ArmL.bit() | Part::ArmR.bit() | Part::LegL.bit() | Part::LegR.bit());
        s.fight(1, 0.0, 0.01, 0.0);
        let comes = c.b(0.2);
        s.shown(cart, comes - 0.1, 0.05, true);
        for i in 0..4 { let b = c.id(&format!("strip{i}")); s.go(b, Dof::RX, comes + 0.3 + 0.08 * (i % 2) as f32, 0.5, -46.0, Ease::Out); s.go(b, Dof::RX, comes + 2.3, 0.8, 0.0, Ease::Soft); }
        s.sound(comes + 0.3, "arm.mill.slide", Spot::At(gate), 0.45, 0.8);
        s.hum_to(comes, beats(3.6), "arm.on.mill.rail", Spot::On(cart, Vec3::ZERO), [0.30, 0.22], [0.9, 0.8]);
        s.rides(c.rig, cart, comes, beats(2.4), Spot::At(V(GATE[0], GATE[1], STANDS[2] + 0.62)), Quat::IDENTITY, Ease::In, [0.0; 3]);
        s.rides(c.rig, cart, comes + beats(2.4), beats(1.3), Spot::At(STANDS.into()), Quat::from_rotation_y((-60.0f32).to_radians()), Ease::Out, [0.0; 3]);
        s.sound(comes + beats(3.7), "arm.mill.home", Spot::On(cart, Vec3::ZERO), 0.45, 0.8);
        // (it sways when that stops, and is still again)
        s.falls(1, comes + beats(3.6), 0.25, 0.03, Ease::Out);
        s.falls(1, comes + beats(3.6) + 0.3, 0.7, 0.0, Ease::Soft);
        let feet: &[J] = if gait == Gait::Fours { &[J::WristL, J::WristR, J::AnkleL, J::AnkleR] } else if gait == Gait::Legs { &[J::AnkleL, J::AnkleR] } else { &[] };
        for (i, f) in feet.iter().enumerate() {
            let b = c.id(&format!("paper{i}"));
            s.rides(c.rig, b, 0.0, 0.0, Spot::Of(1, *f, V(0.0, -0.015, 0.0)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(b, comes - 0.1, 0.05, true);
        }
        if c.awake() { s.sees(0, comes + 0.6, Some(Spot::Of(1, J::Chest, Vec3::ZERO))); s.sees(0, c.b(5.4), Some(Spot::Of(1, J::Neck, Vec3::ZERO))); }
        s.say(c.b(2.6), Voice::Victim, "a new one");
        s.say(c.b(5.6), Voice::Victim, "paper round its feet");
        // ---- hers once more through the water, for it has cooled unevenly; and so it is a plate of fields again
        self.begins_as(s, Form::Flank, 0.0);
        let piece = c.id("piece");
        let edge = q.at + V(FELT[0] + 0.06, FELT[1] + 0.045, 0.165);
        let way = V(-0.16, -0.68, -0.71).normalize();
        let inv = work.1.inverse();
        let grip = lies_in(TONGS, inv.transform_point3(edge), inv.transform_vector3(way), inv.transform_vector3(Vec3::X));
        s.open(&self.r, 1.0, 0.5, Ease::Soft);
        self.tongs(s, grip, Affine3A::from_translation(V(0.0, 0.22, 0.20)) * work.1, c.b(0.8) - 0.45, 1.6, Ease::Soft, [0.0, 0.1, 0.0]);
        self.tongs(s, grip, work.1, c.b(0.8) - 0.08, 0.35, Ease::Oil, [0.0; 3]);
        s.open(&self.r, 0.16, 0.12, Ease::Hit);
        s.sound(c.b(0.8), "arm.mill.clip", Spot::thing(work.0), 0.40, 0.9);
        self.r.t = self.r.t.max(c.b(0.8) + 0.04);
        { let mut h = self.r; s.takes_as_it_is(c.rig, &mut h, work.0, grip); self.r = h; }
        let wet = Vec3::from(TROUGH);
        let dips = |y: f32| Affine3A::from_translation(wet + V(0.0, y, 0.0) - (q.at + V(FELT[0], FELT[1], 0.0))) * work.1;
        self.tongs(s, grip, Affine3A::from_translation(V(-0.05, 0.36, 0.10)) * work.1, c.b(1.4), 0.5, Ease::Out, [0.0; 3]);
        self.tongs(s, grip, dips(0.34), c.b(3.0) - 0.24, 1.3, Ease::Soft, [0.0, 0.10, 0.0]);
        self.tongs(s, grip, dips(-0.16), c.b(3.0), 0.22, Ease::In, [0.0; 3]);
        s.sound(c.b(3.0), "arm.mill.quench", Spot::At(wet), 0.45, 1.2);
        s.fx(c.b(3.0), 1.6, Fx::Steam, Spot::At(wet), [-0.15, 1.0, 0.55], 0.63);
        s.size(work.0, c.b(3.0) + 0.30, 0.02, 0.0, Ease::Line);
        let lies = by_the_edge();
        let up = at(wet + V(0.0, 0.40, 0.0), Quat::from_rotation_z(-0.6));
        let under = Affine3A::from_translation(V(0.0, -0.52, 0.0)) * up;
        self.tongs(s, lies, under, c.b(3.8), 0.7, Ease::Soft, [0.0; 3]);
        s.holds(c.rig, self.r.arm, piece, lies, c.b(3.0) + 0.40);
        s.shown(piece, c.b(3.0) + 0.55, 0.05, true);
        self.tongs(s, lies, up, c.b(4.5), 0.7, Ease::Out, [0.0; 3]);
        s.fx(c.b(4.2), 1.6, Fx::Water, Spot::On(piece, V(0.0, -0.03, 0.10)), [0.0, -1.0, 0.0], 0.3);
        // ---- it is laid on its side, the one that she and the hall can see
        let (side, turn) = if four { (V(-0.168 * k, -0.06 * k, 0.015), Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_X, Vec3::Z))) } else { (V(0.0, 0.0, 0.128 * k), Quat::from_mat3(&Mat3::from_cols(Vec3::X, Vec3::Z, Vec3::NEG_Y))) };
        // (where that is in the room, near enough to bring it there; from then on it goes by the body)
        let stands = Quat::from_rotation_y((-60.0f32).to_radians());
        let chest = Vec3::from(STANDS) + if four { stands * V(0.0, 0.66 * k, -0.20 * k) } else { V(0.0, 1.03 * k, 0.0) };
        let pitched = if four { stands * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2) } else { stands };
        let there = at(chest, pitched) * at(side, turn);
        let out = there.transform_vector3(Vec3::Y).normalize();
        self.tongs(s, lies, Affine3A::from_translation(out * 0.30 + V(0.0, 0.20, 0.0)) * there, c.b(8.4), beats(3.2), Ease::Soft, [0.0, 0.20, 0.0]);
        self.tongs(s, lies, there, c.b(10.0), 0.8, Ease::Oil, [0.0; 3]);
        s.rides(c.rig, piece, c.b(10.0) + 0.02, 0.05, Spot::Of(1, J::Chest, side), turn, Ease::Line, [0.0; 3]);
        s.sound(c.b(10.0), "arm.mill.set", Spot::On(piece, Vec3::ZERO), 0.50, 1.1);
        s.say(c.b(10.6), Voice::Victim, "it fits");
        self.waits(s, 6.4, 9.6);
        s.open(&self.r, 0.8, 0.2, Ease::Out);
        // ---- eight rivets
        let mut holes = [(0usize, 0usize), (0, 7), (2, 7), (2, 0), (0, 2), (2, 5), (0, 5), (2, 2)];
        s.dice.shuffle(&mut holes);
        // (the last of them is in the upper row: from down there the arm does not get away again so far)
        if holes[7].0 != 0 { let k = (0..7).rev().find(|k| holes[*k].0 == 0).unwrap_or(0); holes.swap(k, 7); }
        // (on the beat, or on the half of it)
        let late = [[0.0f32; 4], [0.0, 0.0, 0.0, 0.5], [0.0, 0.5, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]][s.dice.below(4)];
        for (i, (r, k)) in holes.into_iter().enumerate() {
            let t = c.b(12.0 + i as f32 + late[i % 4]);
            let (p, f) = parts(field(Form::Flank, r, k, 0.0));
            let spot = Spot::On(piece, p + f * V(0.0, 0.004, 0.0));
            // (the hand goes by the body itself: the plate on it is worked out only after the hand)
            let on = |v: Vec3| Spot::Of(1, J::Chest, side + turn * v);
            s.point(&self.r, Way::Dir(there.transform_vector3(V([0.25, -0.25][(k > 3) as usize], -0.72, -0.64)).normalize()), 0.35);
            s.by(&mut self.r, t - 0.16, 0.45, on(p + f * V(0.0, 0.07, 0.03)), Ease::Soft, [0.0; 3]);
            s.by(&mut self.r, t, 0.13, on(p + f * V(0.0, 0.004, 0.0)), Ease::Hit, [0.0; 3]);
            s.open(&self.r, 0.15, 0.08, Ease::Hit);
            let b = c.id(&format!("stud{i}"));
            s.rides(c.rig, b, 0.0, 0.0, spot, f, Ease::Line, [0.0; 3]);
            s.shown(b, t, 0.03, true);
            s.sound(t, "arm.mill.rivet", spot, 0.72, 0.95 + 0.03 * i as f32);
            s.fx(t, 0.25, Fx::Sparks, spot, [out.x, 0.3, out.z], 0.35);
            self.winces(s, t, if i == 0 { 0.5 } else { 0.18 });
            // (some are given a second one, a small one, for good measure)
            if i > 0 && late[i % 4] == 0.0 && late[(i + 1) % 4] == 0.0 && s.dice.chance(0.5) { s.by(&mut self.r, t + 0.22, 0.10, on(p + f * V(0.0, 0.030, 0.012)), Ease::Out, [0.0; 3]); s.by(&mut self.r, t + 0.33, 0.09, on(p + f * V(0.0, 0.004, 0.0)), Ease::Hit, [0.0; 3]); s.sound(t + 0.33, "arm.mill.tack", spot, 0.32, 1.35); }
            if i == 0 {
                // ---- it flinches, and there is nobody in it
                s.falls(1, t + 0.03, 0.12, 0.10, Ease::Snap);
                s.falls(1, t + 0.35, 0.8, 0.0, Ease::Soft);
                s.sits_down(1, t + 0.03, 0.14, 0.10, Ease::Snap);
                s.sits_down(1, t + 0.40, 0.8, 0.0, Ease::Soft);
                s.cue(t, What::Dread(0.5));
                s.say(t + 1.0, Voice::Victim, "it flinched");
            } else if i % 3 == 1 { s.falls(1, t + 0.02, 0.10, 0.025, Ease::Out); s.falls(1, t + 0.2, 0.5, 0.0, Ease::Soft); }
            s.open(&self.r, 0.7, 0.12, Ease::Out);
        }
        self.off(s, false, [out.x * 0.35, 0.40, out.z * 0.30 + 0.20], 0.7);
        s.say(c.b(20.2), Voice::Head, "eight");
        s.say(c.b(22.4), Voice::Victim, "nobody in it");
        self.waits(s, 20.6, 26.0);
        // ---- what it stands on is drawn away. It gives, and stands by itself
        let t = c.b(27.0);
        let floor = Spot::At(V(STANDS[0], 0.030, STANDS[2]));
        s.goes(1, t - 0.02, 0.16, gait, tall, floor, stands, Ease::In);
        s.rides(c.rig, cart, t - 0.10, 0.55, Spot::At(Vec3::from(STANDS) + V(0.90, 0.0, 0.62)), Quat::from_rotation_y(-0.6), Ease::In, [0.0; 3]);
        s.rides(c.rig, cart, t + 0.45, 1.6, Spot::At(gate + V(0.0, 0.0, 0.95)), Quat::IDENTITY, Ease::Soft, [0.0; 3]);
        s.sound(t, "arm.mill.step", floor, 0.80, 0.8);
        s.sound(t + 0.02, "arm.mill.draw", Spot::On(cart, Vec3::ZERO), 0.45, 0.9);
        s.cue(t, What::Jolt(0.03));
        s.sits_down(1, t + 0.05, 0.22, 0.28, Ease::Out);
        s.sits_down(1, t + 0.35, 0.9, 0.0, Ease::Soft);
        s.falls(1, t + 0.08, 0.3, -0.10, Ease::Out);
        s.falls(1, t + 0.5, 0.6, 0.05, Ease::Soft);
        s.falls(1, t + 1.2, 0.7, 0.0, Ease::Soft);
        s.fight(1, t + 0.1, 0.4, 0.12);
        for i in 0..4 { let b = c.id(&format!("strip{i}")); s.go(b, Dof::RX, t + 1.4, 0.5, 40.0, Ease::Out); s.go(b, Dof::RX, t + 2.5, 0.8, 0.0, Ease::Soft); }
        if c.awake() { s.sees(0, t - 0.6, Some(Spot::Of(1, J::Chest, Vec3::ZERO))); for e in 0..2 { s.lid(0, e, t + 0.1, 0.12, Some(1.25)); s.lid(0, e, t + 2.2, 0.5, None); } }
        s.say(t + 1.2, Voice::Victim, "it stands");
        if s.dice.chance(0.5) { s.say(t + 2.8, Voice::Watcher, "by itself"); }
        s.shown(cart, t + 2.2, 0.05, false);
        // ---- by its back, up, and on to the hooks behind the table
        let y = match gait { Gait::Fours => 0.62, Gait::Rotors => 0.90, _ => 0.36 };
        let hook = Spot::On(q.root, V(-0.06, y, 0.78));
        let hold = Spot::Of(1, J::Chest, if four { V(0.0, 0.0, 0.17) } else { V(0.0, 0.12, 0.13) });
        self.brings(s, SKULL, c.b(29.6), 1.2);
        turns_the_wheel(s, c.rig, c.b(29.6) + 0.01, 1.2, self.deg + 30.0);
        self.deg += 30.0;
        s.point(&self.r, Way::Dir(V(0.0, -0.96, -0.28).normalize()), 1.2);
        s.open(&self.r, 0.95, 0.4, Ease::Out);
        s.by(&mut self.r, c.b(30.6), 1.4, hold, Ease::Soft, [0.0, 0.16, 0.0]);
        s.open(&self.r, 0.15, 0.16, Ease::Hit);
        s.sound(c.b(30.6) + 0.1, "arm.mill.clamp", hold, 0.45, 0.9);
        let (lift, over, down) = (c.b(31.2), c.b(33.6), c.b(35.6));
        s.goes(1, lift, beats(1.0), gait, tall, Spot::At(V(STANDS[0], 0.72, STANDS[2] + 0.10)), stands, Ease::Soft);
        s.goes(1, over - beats(1.4), beats(1.4), gait, tall, Spot::At(q.at + V(0.10, y + 0.42, 0.98)), cradle::faces_street(), Ease::Soft);
        s.goes(1, down - beats(1.0), beats(1.0), gait, tall, hook, cradle::faces_street(), Ease::Oil);
        self.r.t = self.r.t.max(down);
        s.by(&mut self.r, down, down - c.b(30.6) - 0.2, hold, Ease::Line, [0.0; 3]);
        s.sound(down, "arm.mill.hook", hook.off([0.0, 0.9, 0.0]), 0.55, 0.9);
        s.hum_to(lift, down - lift, "arm.on.mill.servo", hold, [0.22, 0.18], [0.8, 0.7]);
        s.say(c.b(32.0), Voice::Victim, "goes up with me");
        self.r.t = self.r.t.max(down + 0.1);
        self.off(s, false, [0.0, 0.34, 0.20], 0.5);
        if c.awake() { s.sees(0, down + 0.4, Some(Spot::Of(1, J::Neck, Vec3::ZERO))); }
        s.deed(c.b(37.0), Deed::Serve(c.stop()));
        s.deed(c.b(37.0) - 0.05, Deed::Fit(work.0));
        c.b(38.0)
    }

    // ------------------------------------------------------------- nothing to be done

    /// The table only stands here: the players practise, softly, and it looks at whoever sits there.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let c = self.c;
        let long = if c.j.much > 1.0 && c.j.option as usize >= MAKE.options.len() { c.j.much } else { 20.0 };
        let mut n = 1.0f32.max(0.0);
        self.hums(s, 0.4, long - 1.0, &[(long * 0.45, long * 0.60)]);
        while n + 5.0 < long {
            let (row, up) = (s.dice.below(2), s.dice.chance(0.5));
            self.run(s, row, n.round(), 1.9, up, Form::Back, 0.14);
            if s.dice.chance(0.6) { self.brings(s, [PLAIN, BARREL, ARCH, SKULL, HORN, WOOD][((n * 7.0) as usize + c.j.seed as usize) % 6], c.b(n.round() + 2.6), 1.3); }
            n += s.dice.range(4.0, 7.0);
        }
        if c.awake() { let a = s.dice.range(2.5, 6.0); s.say(c.b(a), Voice::Victim, "what is it doing"); self.waits(s, 1.0, long - 1.0); }
        c.b(long)
    }
}
/// How the glove has a plain one by its upper rim; and how that lies on a last.
fn on_the_shelf() -> Affine3A {
    lies_in(GLOVE * 0.84, V(0.0, 0.120, -0.036), V(0.16, -0.58, 0.79).normalize(), Vec3::X)
}
fn flat() -> Quat {
    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
}
