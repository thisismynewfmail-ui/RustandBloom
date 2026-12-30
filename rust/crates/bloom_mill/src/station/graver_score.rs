//! What happens at the hand that signs, on the beat: beat 0 is when the table stands. (`graver.rs` is what it is made of, `graver_letters.rs` how a name is written.)
//!
//! While the two points go along the name she is asked what she is; and it is asked again, every four beats, until she says it. When that is goes by how she takes things. The stamp falls when both have been done: on the beat.

use super::cradle::{beats, kind_of, ware, Table};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::customer_hands as gloves;
use super::graver::{CUT, GAZE, HEAD, INK, LIES, PAPER, PIECE, PLATE, POINTS, SHEET, WAITS, WAYS};
use super::graver_letters::{scrawled, thinned, written};
use super::*;
use crate::kit::Id;
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use glam::{Quat, Vec2};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;
/// How much smaller it is in brass.
const SMALLER: f32 = 11.0;
/// So far over the sheet, and over the brass, is what is written there.
const OVER: [f32; 2] = [-0.0045, -0.0036];

struct Signs<'a> {
    rig: &'a Rig,
    sp: &'a Spec,
    j: &'a Job,
    q: Table,
    t0: f32,
    follows: Hand,
    cuts: Hand,
    neck: Hand,
    kind: u8,
    i: u8,
    in_it: bool,
    temper: Temper,
    paper: Id,
    plate: Id,
    vice: Id,
    lever: Id,
    /// how many pieces of the one line and of the other have been used
    used: [usize; 2],
}

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let q = Table::of(rig, j);
    // (if nobody has said what it is that is signed: one of those that can say so themselves, or something with nobody in it)
    const ASKED: [&str; 15] = ["lantern", "hound", "burden", "scout", "orderly", "post", "hindsight", "doorward", "nightwatch", "journeyman", "wireless", "sidearm", "longeye", "lodestar", "valuer"];
    let own = match j.option { 0 | 2 => ASKED[(j.seed % 15) as usize], 1 => "backbone", 3 => "latchkey", 4 => "stick", _ => "lodestar" };
    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
    let within = !matches!(ware(kind), "shellback" | "brolly" | "backbone" | "helve" | "latchkey" | "stick" | "stitch" | "roadster");
    let (at, turn) = gloves::on_cloth(kind);
    let i = s.making(q.on(at), turn);
    let b = |n: &str| rig.bone(n);
    let mut w = Signs { rig, sp, j, q, t0: 0.0, follows: s.hand(rig.arm("follows")), cuts: s.hand(rig.arm("cuts")), neck: s.hand(rig.arm("neck")), kind, i, in_it: j.awake && within, temper: q.temper, paper: b("paper"), plate: b("plate"), vice: b("vice"), lever: b("lever"), used: [0; 2] };
    w.begins(&mut s);
    w.t0 = q.comes(&mut s, rig, j);
    w.goes_astray(&mut s, [25.0, 14.0, 25.0, 9.0, 5.0, 18.0][(j.option as usize).min(5)]);
    let t = match j.option { 0 => w.ask(&mut s, false), 1 => w.once(&mut s), 2 => w.ask(&mut s, true), 3 => w.number(&mut s), 4 => w.blank(&mut s), _ => w.looks_on(&mut s) };
    // ---- she looks at the brass, or at who asks her; and the hands over there do what she does not say
    let asks = Spot::On(rig.arms[rig.arm("neck")].tool, Vec3::ZERO);
    let wrong = goes_wrong(&mut s, rig, &w.q, j, w.temper, &[Gap::new(w.b(1.0), w.b(25.0).min(t - 0.8)), Gap::new(w.b(28.0), t - 0.8)], 2);
    bides_between(&mut s, &w.q, j, w.temper, w.b(0.6), t - 0.4, Spot::At(PLATE.into()), asks, [true; 2], &wrong);
    w.ends(&mut s, t);
    s.sees_in_order();
    s.done()
}
/// The word that comes with a job, as it is written.
fn word(j: &Job) -> String {
    let n = j.word.iter().position(|b| *b == 0).unwrap_or(j.word.len());
    j.word[..n].iter().map(|b| *b as char).collect()
}

/// What it does by itself while nothing lies there: the two points go along something in the air, and lift, and go along it again; or the lever is tried; or she bends down and reads what there is to be read on the empty cloth.
pub fn rehearses(s: &mut Score, rig: &Rig, i: u64) {
    let (mut a, mut b, mut n) = (s.hand(rig.arm("follows")), s.hand(rig.arm("cuts")), s.hand(rig.arm("neck")));
    for (h, k) in [(&a, 0), (&b, 1)] { s.rests(h.arm, Spot::At(POINTS[k].into()), Way::Dir(Vec3::from(WAYS[k]).normalize())); }
    let (up, roll) = super::pickup::looks(HEAD.into(), GAZE.into(), 0.6);
    s.rests(n.arm, Spot::At(Vec3::from(HEAD) - up * 0.06), Way::Dir(up));
    s.rolled(n.arm, roll);
    let looks = |s: &mut Score, n: &mut Hand, t: f32, at: Vec3, to: Vec3| {
        let (up, roll) = super::pickup::looks(at, to, 0.6);
        n.t = n.t.max(t);
        s.point(n, Way::Dir(up), 1.3);
        s.roll(n, roll, 1.3, Ease::Soft);
        s.to(n, Spot::At(at - up * 0.06), 1.4, Ease::Soft);
    };
    match i % 3 {
        0 => {
            // (a word of one letter, twice)
            let v = [[0.0f32, 0.0f32], [0.10, 0.16], [0.16, 0.02], [0.05, -0.10], [0.22, 0.02], [0.30, 0.06]];
            for r in 0..2 {
                for (k, p) in v.into_iter().enumerate() {
                    let t = 1.0 + 4.4 * r as f32 + 0.42 * k as f32;
                    let o = V(-p[0], p[1], 0.0);
                    s.by(&mut a, t + 0.4, 0.42, Spot::At(Vec3::from(POINTS[0]) + o), Ease::Soft, [0.0; 3]);
                    s.by(&mut b, t + 0.4, 0.42, Spot::At(Vec3::from(POINTS[1]) + o * 0.12), Ease::Soft, [0.0; 3]);
                }
            }
            s.home(&mut a, 1.2);
            s.home(&mut b, 1.2);
            looks(s, &mut n, 1.6, Vec3::from(HEAD) + V(-0.10, -0.06, -0.10), V(-0.9, 1.9, 0.3));
            looks(s, &mut n, 8.6, HEAD.into(), GAZE.into());
        }
        1 => {
            let l = rig.bone("lever");
            s.over_from(l, 0.0, 0.8);
            s.set(l, Dof::RZ, WAITS);
            let t = beats(3.0);
            s.go(l, Dof::RZ, t - 1.2, 1.1, 34.0, Ease::Oil);
            s.go(l, Dof::RZ, t + 0.5, 0.9, 40.0, Ease::Soft);
            s.go(l, Dof::RZ, t + 2.0, 1.6, WAITS, Ease::Soft);
            s.sound(t - 0.1, "arm.mill.pawl", Spot::On(l, Vec3::ZERO), 0.25, 1.1);
            s.sound(t + 3.5, "arm.mill.latch", Spot::On(l, Vec3::ZERO), 0.25, 0.9);
            looks(s, &mut n, 1.4, Vec3::from(HEAD) + V(-0.16, -0.10, -0.06), V(-1.0, 1.6, -0.2));
            looks(s, &mut n, 7.0, HEAD.into(), GAZE.into());
        }
        _ => {
            looks(s, &mut n, 1.0, V(0.10, 2.86, 0.16), V(-0.1, 0.9, -0.9));
            looks(s, &mut n, 4.6, V(0.22, 2.84, 0.18), V(0.5, 0.9, -0.9));
            looks(s, &mut n, 8.6, HEAD.into(), GAZE.into());
        }
    }
}

impl Signs<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { if self.in_it { talks(s, t, Voice::Victim, about); } }

    fn begins(&mut self, s: &mut Score) {
        for (h, k) in [(self.follows, 0), (self.cuts, 1)] { s.rests(h.arm, Spot::At(POINTS[k].into()), Way::Dir(Vec3::from(WAYS[k]).normalize())); }
        let (up, roll) = super::pickup::looks(HEAD.into(), GAZE.into(), 0.6);
        s.rests(self.neck.arm, Spot::At(Vec3::from(HEAD) - up * 0.06), Way::Dir(up));
        s.rolled(self.neck.arm, roll);
        for i in 0..INK { let b = self.id(&format!("ink{i}")); s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for i in 0..CUT { let b = self.id(&format!("cut{i}")); s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        for b in [self.paper, self.plate, self.vice, self.id("struck")] { s.mine(b); }
        s.set(self.id("struck"), Dof::Size, GONE - 1.0);
        s.set(self.paper, Dof::Long, super::graver::ROLLED - 1.0);
        s.over_from(self.lever, 0.0, 0.5);
        s.set(self.lever, Dof::RZ, WAITS);
        s.over_from(self.id("card"), 0.0, 0.3);
        s.set(self.id("card"), Dof::RX, -88.0);
        if self.q.trunk { let b = self.q.chair_cloth; s.shown(b, 0.0, 0.0, true); s.mine(b); }
    }
    fn ends(&mut self, s: &mut Score, t: f32) {
        let t = crate::pulse::on_beat(t);
        let out = if self.q.she || self.q.trunk { self.q.goes(s, self.rig, t) } else { self.q.goes_empty(s, self.rig, t) };
        for h in [self.follows, self.cuts] { let mut h = h; h.t = h.t.max(t - 0.6); s.home(&mut h, 1.4); }
        self.looks(s, t + 1.6, 1.4, HEAD.into(), GAZE.into());
        // (the sheet is drawn up again, and the next plate is in the vice)
        if s.now(self.paper, Dof::Long, t) > -0.5 { s.go(self.paper, Dof::Long, t - beats(0.6), beats(2.2), super::graver::ROLLED - 1.0, Ease::Oil); s.hum(t - beats(0.6), beats(2.2), "arm.on.mill.paper", Spot::At(SHEET.into()), 0.25, 0.9); }
        s.go(self.vice, Dof::RX, t, 0.9, 0.0, Ease::Soft);
        s.go(self.lever, Dof::RZ, t, 0.6, WAITS, Ease::Soft);
        s.end(out.max(t + 3.2));
    }

    // ------------------------------------------------------------- whoever is in the window

    fn looks(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3) {
        let (up, roll) = super::pickup::looks(at, to, 0.6);
        let mut h = self.neck;
        h.t = h.t.max(t - long);
        let long = (t - h.t).max(0.15);
        s.point(&h, Way::Dir(up), long * 0.95);
        let was = s.rolled_to(h.arm);
        s.roll(&h, was + (roll - was + 180.0).rem_euclid(360.0) - 180.0, long * 0.95, Ease::Soft);
        s.over(&mut h, Spot::At(at - up * 0.06), long, Ease::Soft, [0.0; 3]);
        self.neck = h;
    }
    fn at_her(&mut self, s: &mut Score, t: f32, long: f32) {
        let (x, y) = (s.dice.range(-0.10, 0.22), s.dice.range(-0.05, 0.05));
        self.looks(s, t, long, V(x, 2.84 + y, 0.18), self.q.there([-0.17, 0.95, 0.0]));
    }
    fn at_the_brass(&mut self, s: &mut Score, t: f32, long: f32) {
        self.looks(s, t, long, V(-0.10, 2.88, 0.24), PLATE.into());
    }

    // ------------------------------------------------------------- the line

    /// The sheet comes down with everything on it but the name.
    fn unrolls(&self, s: &mut Score, t: f32) {
        let t = t + s.dice.range(-0.30, 0.10);
        s.go(self.paper, Dof::Long, t, beats(1.8), 0.0, Ease::Oil);
        s.hum_to(t, beats(1.8), "arm.on.mill.paper", Spot::At(SHEET.into()), [0.30, 0.15], [1.1, 0.9]);
    }
    /// Something small goes its own way until then, once or twice, and never at the same time: a drop falls out of the pen, a curl of brass off the plate, the lever settles in its joint.
    fn goes_astray(&self, s: &mut Score, until: f32) {
        let first = s.dice.below(3);
        for k in 0..1 + s.dice.below(2) {
            let t = self.b(s.dice.range(1.0, until));
            match (first + k) % 3 {
                0 => { let p = Vec3::from(SHEET) + V(s.dice.range(-0.30, 0.30), -0.36, -0.03); s.fx(t, 0.08, Fx::Oil, Spot::At(p), [0.0, -0.4, 0.0], 0.25); s.sound(t + 0.42, "arm.mill.drip", Spot::At(p.with_y(0.79)), 0.30, 1.3); }
                1 => { s.fx(t, 0.30, Fx::Dust, Spot::At(PLATE.into()), [0.0, 0.2, -0.5], 0.25); s.sound(t, "arm.mill.wipe", Spot::At(PLATE.into()), 0.22, 1.5); }
                _ => s.sound(t, "arm.mill.joint", Spot::On(self.lever, Vec3::ZERO), 0.25, 0.8),
            }
        }
    }
    /// The two points go along a name, from `a` to `b`, and leave it behind them, on the sheet and in the brass. `line`: 0 the whole of it, 1 the upper of two, 2 the lower. Says when they are through.
    fn writes(&mut self, s: &mut Score, a: f32, b: f32, name: &str, seed: u64, line: usize) -> f32 {
        let (strokes, wide) = if name.trim().is_empty() { scrawled(seed) } else { written(name, seed) };
        let left = [INK - self.used[0], CUT - self.used[1]];
        let most = [left[0].min(if line == 1 { INK / 2 + 6 } else { INK }), left[1].min(if line == 1 { CUT / 2 + 4 } else { CUT })];
        // ---- as large as there is room for it: letters of a hand's breadth, or less
        let size = (0.0262f32).min((PAPER[0] - 0.30) / wide.max(8.0)) * if line == 0 { 1.0 } else { 0.70 };
        let high = [-0.370, -0.255, -0.450][line];
        let on_sheet = |p: Vec2| V(wide * size * 0.5 + 0.06 - p.x * size, high + p.y * size, OVER[0]);
        let low = [-0.006, 0.010, -0.022][line];
        let on_brass = |p: Vec2| V((wide * size * 0.5 - p.x * size) / SMALLER + 0.010, low + p.y * size / SMALLER, OVER[1]);
        let into = [V(0.26, -0.20, 0.94).normalize(), V(0.34, -0.80, 0.50).normalize()];
        for (k, on) in [self.paper, self.plate].into_iter().enumerate() {
            let v = thinned(&strokes, most[k]);
            // (how long it all is; to lift it and set it down again takes about as long as a finger's breadth)
            let far = |p: Vec2, q: Vec2| (q - p).length();
            let gap = |p: Vec2, q: Vec2| 1.6 + far(p, q) * 0.35;
            let mut all = 0.0;
            let mut end: Option<Vec2> = None;
            for w in &v { if let Some(e) = end { all += gap(e, w[0]); } all += w.windows(2).map(|w| far(w[0], w[1])).sum::<f32>(); end = w.last().copied(); }
            let at = |x: f32| a + (b - a) * x / all.max(0.1);
            let mut h = if k == 0 { self.follows } else { self.cuts };
            s.point(&Hand { t: h.t.max(a - 1.4), ..h }, Way::Dir(into[k]), 1.0);
            let place = |p: Vec2| if k == 0 { on_sheet(p) } else { on_brass(p) };
            let lift = V(0.0, 0.0, if k == 0 { -0.05 } else { -0.012 });
            s.by(&mut h, a - 0.25, 1.4, Spot::On(on, place(v[0][0]) + lift), Ease::Soft, [0.0; 3]);
            let (mut x, mut n) = (0.0, self.used[k]);
            let mut end: Option<Vec2> = None;
            let mut heard = -9.0f32;
            for w in &v {
                if let Some(e) = end {
                    let g = gap(e, w[0]);
                    let mid = (place(e) + place(w[0])) * 0.5 + lift;
                    s.by(&mut h, at(x + g * 0.5), at(g * 0.5) - a, Spot::On(on, mid), Ease::Soft, [0.0; 3]);
                    x += g;
                }
                s.by(&mut h, at(x), 0.2, Spot::On(on, place(w[0])), Ease::Soft, [0.0; 3]);
                if k == 1 && at(x) - heard > 0.9 { heard = at(x); s.sound(at(x), "arm.mill.burin", Spot::On(on, place(w[0])), 0.42, 0.92 + 0.16 * (n % 5) as f32 / 5.0); s.fx(at(x) + 0.1, 0.4, Fx::Dust, Spot::On(on, place(w[0])), [0.3, 0.6, -0.5], 0.10); }
                for q in w.windows(2) {
                    let (p, q) = (place(q[0]), place(q[1]));
                    let d = q - p;
                    let (t0, t1) = (at(x), at(x + far_of(d, k, size)));
                    if n < [INK, CUT][k] {
                        let b = self.id(&format!("{}{n}", ["ink", "cut"][k]));
                        let made = if k == 0 { PIECE } else { PIECE * 0.2 };
                        for (o, v) in [(Dof::X, p.x), (Dof::Y, p.y), (Dof::RZ, (-d.x).atan2(d.y).to_degrees()), (Dof::Long, 0.02 - 1.0)] { s.set(b, o, v); }
                        s.shown(b, t0, 0.01, true);
                        s.go(b, Dof::Long, t0, t1 - t0, (d.length() + if k == 0 { 0.0040 } else { 0.0008 }) / made - 1.0, Ease::Line);
                        n += 1;
                    }
                    s.by(&mut h, t1, t1 - t0, Spot::On(on, q), Ease::Line, [0.0; 3]);
                    x += far_of(d, k, size);
                }
                end = w.last().copied();
            }
            s.to(&mut h, Spot::On(on, end.map_or(Vec3::ZERO, place) + lift * 2.0), 0.35, Ease::Soft);
            self.used[k] = n;
            if k == 0 { self.follows = h; } else { self.cuts = h; }
        }
        s.hum(a, b - a, "arm.on.mill.pen", Spot::On(self.paper, V(0.0, high, 0.0)), 0.22, 0.8);
        b
    }
    /// Out of the way of the stamp.
    fn stands_back(&mut self, s: &mut Score, t: f32) {
        let mut h = self.cuts;
        h.t = h.t.max(t);
        s.point(&h, Way::Dir(Vec3::from(WAYS[1]).normalize()), 0.6);
        s.to(&mut h, Spot::At(V(-0.78, 1.66, 0.02)), 0.6, Ease::Soft);
        self.cuts = h;
        let mut h = self.follows;
        h.t = h.t.max(t);
        s.point(&h, Way::Dir(Vec3::from(WAYS[0]).normalize()), 0.9);
        s.to(&mut h, Spot::At(POINTS[0].into()), 0.9, Ease::Soft);
        self.follows = h;
    }
    /// The brass is laid flat, and the stamp falls on it, at that second.
    fn stamps(&mut self, s: &mut Score, t: f32, hard: f32, last: bool) {
        let l = self.lever;
        if s.now(self.vice, Dof::RX, t) < 1.0 { s.go(self.vice, Dof::RX, t - 1.35, 0.65, 90.0 - LIES, Ease::Oil); s.sound(t - 0.70, "arm.mill.pawl", Spot::At(PLATE.into()), 0.35, 1.2); }
        let from = s.now(l, Dof::RZ, t - 0.40);
        s.go(l, Dof::RZ, t - 0.85, 0.40, from + 7.0, Ease::Soft);
        s.go(l, Dof::RZ, t - 0.34, 0.34, -1.4, Ease::Drop);
        s.sound(t - 0.85, "arm.mill.unlatch", Spot::On(l, Vec3::ZERO), 0.4, 0.9);
        s.sound(t, "arm.mill.stampdown", Spot::At(PLATE.into()), 0.55 + 0.4 * hard, if last { 0.9 } else { 1.15 });
        s.cue(t, What::Jolt(0.03 + 0.05 * hard));
        s.fx(t, 0.12, Fx::Dust, Spot::At(Vec3::from(PLATE) + V(0.0, 0.0, -0.05)), [0.0, 0.6, -0.4], 0.5 * hard);
        s.go(l, Dof::RZ, t + 0.05, 0.12, 1.6, Ease::Out);
        s.go(l, Dof::RZ, t + 0.17, 0.10, -1.0, Ease::In);
        if last {
            s.shown(self.id("struck"), t, 0.02, true);
            s.go(l, Dof::RZ, t + 0.75, 1.4, WAITS, Ease::Oil);
            s.sound(t + 2.15, "arm.mill.latch", Spot::On(l, Vec3::ZERO), 0.35, 0.8);
        }
    }
    /// It is taken out of the vice, and screwed to what it belongs to. Says when that is done.
    fn screwed_on(&mut self, s: &mut Score, t: f32) -> f32 {
        s.go(self.vice, Dof::RX, t, 0.6, -14.0, Ease::Soft);
        s.sound(t + 0.45, "arm.mill.unclip", Spot::At(PLATE.into()), 0.4, 1.3);
        // (the arm that has cut it carries it over, on its point)
        let at = Spot::Thing(self.i, Vec3::ZERO);
        let mut h = self.cuts;
        s.by(&mut h, t + 0.45, 0.6, Spot::On(self.plate, V(0.05, 0.02, -0.012)), Ease::Soft, [0.0; 3]);
        s.rides(self.rig, self.plate, t + 0.55, 1.15, at, Quat::from_rotation_x(0.35), Ease::Soft, [0.0, 0.16, -0.04]);
        s.over(&mut h, Spot::Thing(self.i, V(0.05, 0.05, -0.02)), 1.25, Ease::Soft, [0.0, 0.16, -0.04]);
        let on = t + 1.75;
        let one = s.dice.range(0.22, 0.36);
        if s.dice.chance(0.3) { let early = s.dice.range(0.20, 0.45); s.sound(on - early, "arm.mill.tap", at, 0.35, 1.6); }
        for k in 0..2 { s.sound(on + one * k as f32, "arm.mill.screw", at, 0.35, 1.3 + 0.1 * k as f32); }
        s.deed(on, Deed::Fit(self.i));
        // (from here on it is part of it, and whoever draws that draws the plate with it)
        s.shown(self.plate, on + 0.55, 0.05, false);
        h.t = h.t.max(on + 0.7);
        s.to(&mut h, Spot::At(V(-0.60, 1.56, -0.20)), 0.6, Ease::Soft);
        self.cuts = h;
        s.returns(self.rig, self.plate, on + 1.4, 0.05, Ease::Line, [0.0; 3]);
        for i in 0..CUT { s.shown(self.id(&format!("cut{i}")), on + 1.4, 0.02, false); }
        s.shown(self.id("struck"), on + 1.4, 0.02, false);
        s.shown(self.plate, on + 2.6, 0.30, true);
        on + 0.6
    }

    // ------------------------------------------------------------- what is asked

    /// It is asked once more: aloud; or in the black house by a card.
    fn asked(&mut self, s: &mut Score, t: f32, about: &'static str) {
        let c = self.id("card");
        if self.sp.house == 1 { s.go(c, Dof::RX, t - 0.05, 0.22, 0.0, Ease::Snap); s.sound(t + 0.10, "arm.mill.leaf", Spot::On(c, V(0.0, 0.1, 0.0)), 0.5, 1.0); s.go(c, Dof::RX, t + 2.4, 0.30, -88.0, Ease::Drop); s.sound(t + 2.68, "arm.mill.flapdown", Spot::On(c, Vec3::ZERO), 0.25, 1.5); }
        else { talks(s, t, Voice::Head, about); }
    }
    /// How often it has to be asked, by how she takes things.
    fn times(&self, s: &mut Score) -> usize {
        let k = match self.temper { Temper::Numb | Temper::Fights => 0, Temper::Pleads => 2, Temper::Bargains => 3, Temper::Warns => 4, Temper::Talks => 5, Temper::Proud => 8, _ => 3 };
        match k { 0 => 0, 8 => 8, _ => (k as i32 + s.dice.int(-1, 1)).clamp(1, 7) as usize }
    }
    /// *What are you?* `hers`: she keeps her own name as well, on a second line.
    fn ask(&mut self, s: &mut Score, hers: bool) -> f32 {
        let name = word(self.j);
        self.unrolls(s, self.b(1.6));
        let seed = self.j.word.iter().fold(7u64, |a, b| crate::dice::mix(a ^ *b as u64));
        let through = self.writes(s, self.b(6.0), self.b(25.8), &name, seed, if hers { 1 } else { 0 });
        self.at_her(s, self.b(1.8), 1.6);
        // ---- every four beats, nine times at the most
        let n = if self.in_it { self.times(s) } else { 2 };
        let one = 4.0;
        let mut said = 0.0;
        let reads = 3 + s.dice.below(2);
        for k in 0..=n {
            let t = self.b(2.0 + one * k as f32);
            self.asked(s, t, if k == 0 { "what are you" } else if k < 5 { "once more" } else { "the last times" });
            s.deed(t + 0.1, Deed::Ask);
            if self.in_it { s.sees(0, t + 0.15, Some(Spot::On(self.rig.arms[self.neck.arm].tool, Vec3::ZERO))); }
            if k > 0 && k % 2 == 0 { self.at_her(s, t + 0.2, 0.9); }
            let a = t + s.dice.range(1.2, 1.8);
            if k == n { said = a; break; }
            // (what she says until then: her name; and when she has read whose name that is there, that)
            self.says(s, a, if k == reads { if name.contains('g') { "her g" } else { "reads it" } } else if k < 3 { "i am" } else { "i was" });
            if k % 2 == 1 { self.at_the_brass(s, t + 3.2, 1.1); }
        }
        if self.in_it { talks(s, said, Voice::Victim, it_is(ware(self.kind))); } else { talks(s, said, Voice::Head, "then i say it"); }
        self.at_her(s, said, 0.7);
        talks(s, said + 1.5, Voice::Head, "there");
        s.cue(said, What::Dread(0.5));
        if self.in_it && n + 1 < reads { let t = self.b(2.0 + one * reads as f32) + 1.4; self.says(s, t, if name.contains('g') { "her g" } else { "reads it" }); }
        // ---- her own, under it
        let done = if hers {
            talks(s, self.b(26.4), Voice::Head, "who it was");
            let t = self.b(27.0);
            s.sound(t, "arm.mill.burin", Spot::At(PLATE.into()), 0.45, 0.9);
            let own = own_name(self.j.seed);
            self.at_the_brass(s, t, 1.0);
            self.writes(s, t, self.b(33.8), &own, seed ^ 0x77, 2)
        } else { through };
        // ---- and when both have been done, it falls
        let t = crate::pulse::on_beat((said + 0.9).max(done + 0.95));
        // (if she has not said it by then, the lever comes a notch nearer, and waits)
        if !hers && t > self.b(27.0) + 0.1 { s.sound(self.b(27.0), "arm.mill.pawl", Spot::On(self.lever, Vec3::ZERO), 0.50, 0.7); s.cue(self.b(27.0), What::Dread(0.3)); }
        self.stands_back(s, done + 0.05);
        self.at_the_brass(s, t - 0.3, 0.8);
        self.stamps(s, t, 1.0, true);
        s.deed(t, Deed::Stamp);
        s.deed(t + 0.1, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 6 }));
        s.cue(t, What::Hurt(0.1));
        if s.dice.chance(0.6) { talks(s, t + 1.0, Voice::Watcher, "she said it"); }
        self.screwed_on(s, t + 1.5) + 0.3
    }
    /// *Only the plate.* Nobody is asked.
    fn once(&mut self, s: &mut Score) -> f32 {
        let name = word(self.j);
        let seed = self.j.word.iter().fold(7u64, |a, b| crate::dice::mix(a ^ *b as u64));
        self.unrolls(s, self.b(1.2));
        s.sound(self.b(4.0), "arm.mill.clip", Spot::At(PLATE.into()), 0.4, 1.2);
        talks(s, self.b(3.2), Voice::Head, "only the plate");
        self.at_the_brass(s, self.b(4.4), 1.4);
        let e = self.writes(s, self.b(5.6), self.b(14.0), &name, seed, 0);
        self.stands_back(s, e + 0.05);
        let t = self.b(16.0);
        self.stamps(s, t, 0.9, true);
        s.deed(t, Deed::Stamp);
        s.deed(t + 0.1, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 6 }));
        self.screwed_on(s, t + 1.4) + 0.2
    }
    /// *Only the number.* Five blows, one for each figure.
    fn number(&mut self, s: &mut Score) -> f32 {
        talks(s, self.b(1.6), Voice::Head, "five blows");
        self.at_the_brass(s, self.b(3.0), 1.4);
        self.stands_back(s, self.b(0.6));
        for k in 0..5 {
            let t = self.b(4.0 + k as f32);
            if k > 0 { let l = self.lever; s.go(l, Dof::RZ, t - 0.80, 0.40, 26.0, Ease::Out); }
            self.stamps(s, t, 0.45, k == 4);
            if k < 4 { s.go(self.plate, Dof::X, t + 0.35, 0.10, 0.010 * (k + 1) as f32, Ease::Snap); s.sound(t + 0.36, "arm.mill.ratchet", Spot::At(PLATE.into()), 0.25, 1.4); }
        }
        if s.dice.chance(0.5) { let k = s.dice.below(4); s.sound(self.b(4.4 + k as f32), "arm.mill.tap", Spot::At(PLATE.into()), 0.40, 0.8); }
        s.go(self.plate, Dof::X, self.b(8.0) + 0.4, 0.3, 0.0, Ease::Soft);
        let t = self.b(8.0);
        s.deed(t, Deed::Stamp);
        s.deed(t + 0.1, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 6 }));
        self.says(s, t + 0.9, "a number");
        self.screwed_on(s, t + 1.4) + 0.2
    }
    /// *Nothing engraved.*
    fn blank(&mut self, s: &mut Score) -> f32 {
        talks(s, self.b(1.4), Voice::Head, "smooth");
        self.at_the_brass(s, self.b(2.0), 1.4);
        let e = self.screwed_on(s, self.b(4.0) - 1.75);
        s.deed(self.b(4.0) + 0.1, Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 6 }));
        self.at_her(s, self.b(5.0), 1.0);
        self.says(s, self.b(5.0), "nobody's");
        e + 1.2
    }
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        let long = if self.j.much > 1.5 { self.j.much } else { 20.0 };
        self.at_her(s, self.b(2.0), 1.8);
        talks(s, self.b(3.0), Voice::Head, "nothing to sign");
        let mut t = self.b(6.0);
        while t < self.b(long) - 3.0 {
            let to = if s.dice.chance(0.5) { self.q.there([0.4, 1.1, 0.0]) } else { V(s.dice.range(-3.0, 3.0), 1.6, -5.0) };
            let at = V(s.dice.range(-0.25, 0.25), s.dice.range(2.82, 3.0), s.dice.range(0.2, 0.4));
            self.looks(s, t, 1.6, at, to);
            t += s.dice.range(2.4, 5.0);
        }
        self.b(long)
    }
}
/// How far that is in units of the grid.
fn far_of(d: Vec3, k: usize, size: f32) -> f32 {
    d.length() / size * if k == 0 { 1.0 } else { SMALLER }
}
/// What she signs with who has nobody to write her name down for her: the first letters of it. (The game writes the real one on the page of the thing; here it only has to look like a name.)
fn own_name(seed: u64) -> String {
    let of = ["Marigold", "Halcyon", "Clementine", "Beatrix", "Vesper", "Prudence", "Juniper", "Odette"];
    of[(crate::dice::mix(seed ^ 0x0A3E) % of.len() as u64) as usize].to_string()
}
/// What she has to say, by the word it goes by in the books: there is a line for each.
fn it_is(ware: &str) -> &'static str {
    match ware {
        "hound" => "a hound", "burden" => "a burden", "scout" => "a scout", "orderly" => "an orderly", "post" => "a post", "hindsight" => "a hindsight", "doorward" => "a doorward", "nightwatch" => "a night watch",
        "journeyman" => "a journeyman", "wireless" => "a wireless", "sidearm" => "a sidearm", "longeye" => "a longeye", "lodestar" => "a lodestar", "valuer" => "a valuer", _ => "a lantern",
    }
}
/// Somebody says something. (Only what is heavy falls on the beat; whoever talks does not.)
fn talks(s: &mut Score, t: f32, who: Voice, about: &'static str) {
    let t = t + s.dice.range(0.0, 0.26);
    s.say(t, who, about);
}
