//! What happens in the proof, option by option, on the beat: beat 0 is when the table stands. (`proof.rs` is what it is made of, `customer.rs` whoever tries things.)
//!
//! It is the same way each time. The fist takes the thing off the cloth, from above; it holds it itself, or gives it to the Customer; it is used; it comes back to where it lay; and a card rises out of a pocket. What she who
//! is in it says to that is written where it happens. Whether it has gone well is thrown when the job begins ([`Tries::again`]): one in five and twenty has to be done once more; and whether she would shoot at whoever has
//! ordered her goes by how she takes things.

use super::cradle::{self, beats, kind_of, ware, Table};
use super::cradle_asks::{bides_between, goes_wrong, Gap};
use super::customer::Acts;
use super::customer_hands as gloves;
use super::porter_hands as hands;
use super::proof::{end, half, lamp_of, lock, loud, perch, shift, tread, with, BLIND, CLEVIS, COATS, DIAL, DOORS, FLIGHT, GUN, HANGS, JAW, LANE, LOW, STAIR, STEPS, STONE, THIMBLE, UP, WIDE, YAW};
use super::*;
use crate::kit::{Id, P3};
use crate::phrases::{lies_in, made_at, stood};
use crate::rig::{Spot, Way};
use crate::score::{Deed, Dof, Ease, Fx, Hand, Voice, What};
use glam::{Affine3A, Quat};
use std::f32::consts::{FRAC_PI_2, PI};

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

struct Tries<'a> {
    rig: &'a Rig,
    sp: &'a Spec,
    j: &'a Job,
    q: Table,
    t0: f32,
    /// so far to the fire everything stands
    o: f32,
    c: Acts<'a>,
    fist: Hand,
    neck: Hand,
    kind: u8,
    /// which thing it is; how it lies on the cloth, in the room; how it lies in the fist, and how far that is open when it has it
    i: u8,
    cloth: Affine3A,
    grip: Affine3A,
    shut: f32,
    /// somebody is in it, and is awake
    in_it: bool,
    temper: Temper,
    /// it has to be done once more
    again: bool,
}

pub fn score(rig: &Rig, sp: &Spec, j: &Job) -> Score {
    let mut s = Score::new(rig, j.seed);
    let own = ["sidearm", "longeye", "shellback", "helve", "stick", "latchkey", "lantern", "lodestar"][(j.option as usize).min(7)];
    let kind = if j.kind == 0 { kind_of(own) } else { j.kind };
    let q = Table::of(rig, j);
    let c = Acts::begins(rig, &mut s, YAW);
    let (fist, neck) = (s.hand(rig.arm("fist")), s.hand(rig.arm("neck")));
    let within = matches!(ware(kind), "sidearm" | "longeye" | "hindsight" | "lantern" | "lodestar" | "valuer");
    let (at, turn) = gloves::on_cloth(kind);
    let i = s.making(q.on(at), turn);
    let again = s.dice.chance(0.04) && j.much < 0.9 || j.much < -0.5;
    let mut w = Tries { rig, sp, j, q, t0: 0.0, o: shift(sp), c, fist, neck, kind, i, cloth: Affine3A::from_rotation_translation(turn, q.at + Vec3::from(at)), grip: Affine3A::IDENTITY, shut: 0.1, in_it: j.awake && within, temper: q.temper, again };
    (w.grip, w.shut) = w.has_it();
    w.begins(&mut s);
    w.t0 = w.comes(&mut s);
    // (the long one alone has a lane, and a blind before the hall: elsewhere those two are only looked at)
    let long = sp.long > 10.0;
    w.goes_astray(&mut s);
    let t = match j.option { 0 if long => w.picture(&mut s), 1 if long => w.far(&mut s), 2 => w.plate(&mut s), 3 => w.strike(&mut s), 4 => w.stair(&mut s), 5 => w.locks(&mut s), 6 => w.dark(&mut s), 7 => w.names(&mut s), _ => w.looks_on(&mut s) };
    // ---- and she looks on, as she takes things; what the hands over there do meanwhile is hers as well; and now and then something goes wrong with that
    let (thing, egg) = (Spot::Thing(i, Vec3::ZERO), Spot::On(rig.bone("cust.head"), Vec3::Y * 0.10));
    let wrong = goes_wrong(&mut s, rig, &w.q, j, w.temper, &[Gap::new(w.b(3.0), w.b(25.0)), Gap::new(w.b(28.0), t - 1.0)], 2);
    bides_between(&mut s, &w.q, j, w.temper, w.b(0.6), t - 0.4, thing, egg, [true; 2], &wrong);
    w.ends(&mut s, t);
    s.sees_in_order();
    s.done()
}

/// What is done there while nothing is: the Customer lifts its hat to somebody who is not there; the fist goes over the four coats, and has hold of a sleeve for a moment; the iron shuts on nothing; or he goes over their faces, one
/// after another, though nobody has shot.
pub fn rehearses(s: &mut Score, rig: &Rig, sp: &Spec, i: u64) {
    let o = shift(sp);
    let p = |x: f32, y: f32, z: f32| V(o + x, y, z);
    let (mut fist, mut neck) = (s.hand(rig.arm("fist")), s.hand(rig.arm("neck")));
    s.rests(fist.arm, Spot::At(p(HANGS[0], HANGS[1], HANGS[2])), Way::Dir(V(-0.20, -0.96, -0.20).normalize()));
    let (at, to) = perch(o);
    let (up, roll) = super::pickup::looks(at, to, 0.7);
    s.rests(neck.arm, Spot::At(at - up * 0.06), Way::Dir(up));
    s.rolled(neck.arm, roll);
    let looks = |s: &mut Score, n: &mut Hand, t: f32, at: Vec3, to: Vec3| { let (up, roll) = super::pickup::looks(at, to, 0.6); n.t = n.t.max(t); s.point(n, Way::Dir(up), 1.2); s.roll(n, roll, 1.2, Ease::Soft); s.to(n, Spot::At(at - up * 0.06), 1.3, Ease::Soft); };
    match i % 4 {
        0 => {
            let mut c = Acts::begins(rig, s, YAW);
            let to = p(1.0, 1.6, -5.0);
            c.looks(s, 1.0, 0.9, to, 0.0);
            let e = c.turns(s, 1.4, 6.0);
            let e = c.tips_hat(s, e + 0.4);
            looks(s, &mut neck, 2.0, p(0.60, 2.36, 0.06), c.there(V(0.0, 0.7, 0.0)));
            looks(s, &mut neck, 8.4, at, to);
            c.home(s, e + 1.4);
        }
        1 => {
            // (a coat, as somebody does who wants to know what it is made of)
            let k = s.dice.below(4);
            let c = COATS[k];
            let way = V(0.10, -0.42, 0.90).normalize();
            let at_it = p(c[0] + 0.22, 1.42, c[2] - 0.08);
            s.point(&fist, Way::Dir(way), 1.8);
            s.open(&fist, 0.7, 1.2, Ease::Soft);
            fist.t = 1.0;
            s.to(&mut fist, Spot::At(at_it - way * 0.20), 2.2, Ease::Soft);
            s.to(&mut fist, Spot::At(at_it), 0.9, Ease::Stalk);
            s.open(&fist, 0.12, 0.4, Ease::Soft);
            s.sound(fist.t + 0.2, "arm.mill.felt", Spot::At(at_it), 0.3, 1.1);
            let b = rig.bone(&format!("coat{k}"));
            s.go(b, Dof::RX, fist.t + 0.5, 0.9, 9.0, Ease::Soft);
            s.go(b, Dof::RX, fist.t + 1.9, 1.1, 0.0, Ease::Soft);
            s.wait(&mut fist, 0.5);
            s.to(&mut fist, Spot::At(at_it + V(0.0, 0.0, -0.14)), 0.9, Ease::Soft);
            s.wait(&mut fist, 0.5);
            s.open(&fist, 0.6, 0.4, Ease::Soft);
            s.home(&mut fist, 2.2);
            looks(s, &mut neck, 2.4, p(0.70, 2.30, 0.40), at_it);
            looks(s, &mut neck, 8.0, at, to);
        }
        2 => {
            for (b, z) in [("jaw.a", 1.0f32), ("jaw.b", -1.0)] { let b = rig.bone(b); s.go(b, Dof::Z, 2.4, 0.8, z * (JAW - 0.02), Ease::Oil); s.go(b, Dof::Z, 5.6, 0.5, 0.0, Ease::Snap); }
            s.sound(3.2, "arm.mill.clamp", Spot::At(p(CLEVIS[0], CLEVIS[1], CLEVIS[2])), 0.4, 0.8);
            looks(s, &mut neck, 1.4, p(0.42, 2.20, 0.10), p(CLEVIS[0], CLEVIS[1], CLEVIS[2]));
            looks(s, &mut neck, 7.4, at, to);
        }
        _ => {
            let d = rig.bone("loud");
            for (k, x) in [-2.2f32, 0.4, 2.0].into_iter().enumerate() {
                let t = 1.2 + 2.9 * k as f32;
                looks(s, &mut neck, t, p(0.40, 2.36, 0.02), p(x, 1.6, -4.8));
                let v = s.dice.range(0.05, 0.30);
                s.go(d, Dof::RZ, t + 1.5, 0.3, v * 120.0, Ease::Snap);
                s.go(d, Dof::RZ, t + 2.3, 0.5, 0.0, Ease::Soft);
                s.sound(t + 1.6, "arm.mill.index", Spot::On(d, Vec3::ZERO), 0.16, 1.4);
            }
            looks(s, &mut neck, 10.2, at, to);
        }
    }
}

/// How it stands: a thing that lies along `-y` of its own, pointing there, with that of its own directions `x` uppermost as nearly as it can.
fn aimed(at: Vec3, way: Vec3, x: Vec3) -> Affine3A {
    stood(at, -way, x)
}

impl Tries<'_> {
    fn b(&self, n: f32) -> f32 { self.t0 + beats(n) }
    fn p(&self, x: f32, y: f32, z: f32) -> Vec3 { V(self.o + x, y, z) }
    fn id(&self, n: &str) -> Id { self.rig.bone(n) }
    fn says(&self, s: &mut Score, t: f32, about: &'static str) { if self.in_it { talks(s, t, Voice::Victim, about); } }

    // ------------------------------------------------------------- how it begins, and how it ends

    /// How the fist has hold of each: where on it, along which way it comes when it takes it off the cloth, and what runs across its palm.
    fn has_it(&self) -> (Affine3A, f32) {
        let l = self.rig.arms[self.fist.arm].l3;
        let turn = self.cloth.to_scale_rotation_translation().1.inverse();
        let has = |at: P3, from: P3, x: P3, open: f32| (lies_in(l, at.into(), turn * Vec3::from(from), x.into()), open);
        match ware(self.kind) {
            // (by her hand, from behind and above)
            "sidearm" => has([-0.055, -0.275, 0.0], [0.50, -0.62, 0.60], [1.0, 0.0, 0.0], 0.14),
            "longeye" => has([0.0, -0.14, 0.0], [-0.15, -0.98, 0.0], [0.0, 1.0, 0.0], 0.30),
            // (this side of her hands, which lie to the left and the right of the end of it)
            "helve" => has([0.0, -0.125, 0.0], [0.0, -0.64, 0.77], [0.0, 1.0, 0.0], 0.50),
            "backbone" => has([0.0, -0.005, 0.0], [0.0, -0.98, 0.17], [0.0, 1.0, 0.0], 0.12),
            "stick" => has([0.0, -0.35, 0.0], [0.0, -0.98, 0.17], [0.0, 1.0, 0.0], 0.22),
            "brolly" => has([0.0, 0.38, 0.0], [0.0, -0.98, 0.17], [0.0, 1.0, 0.0], 0.14),
            "latchkey" => has([0.0, -0.03, 0.0], [0.0, -0.98, 0.17], [0.0, 1.0, 0.0], 0.16),
            "lantern" => has([0.105, -0.135, 0.0], [0.0, -1.0, 0.0], [0.92, 0.40, 0.0], 0.10),
            "hindsight" => has([0.0, 0.11, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], 0.95),
            "lodestar" => has([0.0, 0.025, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], 0.24),
            "shellback" => has([0.0, 0.0, -0.05], [0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 0.92),
            _ => has([0.0, 0.02, 0.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0], 0.30),
        }
    }
    fn begins(&mut self, s: &mut Score) {
        let rig = self.rig;
        for b in ["sheet", "loud", "plate", "thimble", "gun", "hammer", "lanyard", "jaw.a", "jaw.b", "lamp", "somebody", "coat2"] { s.over_from(self.id(b), 0.0, 0.8); }
        for j in 0..5 { s.mine(self.id(&format!("leaf{j}"))); }
        for n in ["hole0", "hole1", "hole2", "hole3", "hole4", "dent", "cup"] { let b = self.id(n); s.mine(b); s.set(b, Dof::Size, GONE - 1.0); }
        s.set(self.id("loud"), Dof::RZ, loud(0.0));
        if rig.has("sway").is_some() {
            for n in ["target", "sway", "cord", "hung", "sleeve.a", "sleeve.b", "shot", "slats", "hem", "roller"] { s.mine(self.id(n)); }
            s.set(self.id("shot"), Dof::Size, GONE - 1.0);
            s.set(self.id("hung"), Dof::Y, UP);
            s.set(self.id("cord"), Dof::Long, -UP / LOW);
            s.set(self.id("slats"), Dof::Long, -0.98);
            s.set(self.id("hem"), Dof::Y, BLIND[3] * 0.98);
        }
        let l = lamp_of(rig, "glow.table");
        s.mine_lamp(l);
        s.lamp(l, 0.0, 0.01, 0.0);
        let l = lamp_of(rig, "lamp");
        s.lamp_from(l, 0.0, 0.5);
        // ---- fist and neck are where the habit has them
        s.rests(self.fist.arm, Spot::At(self.p(HANGS[0], HANGS[1], HANGS[2])), Way::Dir(V(-0.20, -0.96, -0.20).normalize()));
        let (at, to) = perch(self.o);
        let (up, roll) = super::pickup::looks(at, to, 0.7);
        s.rests(self.neck.arm, Spot::At(at - up * 0.06), Way::Dir(up));
        s.rolled(self.neck.arm, roll);
        // ---- over the chair lies a cloth, down here
        if self.q.trunk { let b = self.q.chair_cloth; s.shown(b, 0.0, 0.0, true); s.mine(b); }
    }
    /// The table comes, and everybody looks at it. (In the long one the gates are further apart.)
    fn comes(&mut self, s: &mut Score) -> f32 {
        let at = self.q.at;
        let t0 = if self.sp.long > 10.0 {
            self.q.sets(s, self.rig, self.j);
            if self.j.awake && self.q.she { s.sees(0, 0.0, Some(self.q.over_there())); }
            let g = [cradle::GATE[0] + 3.0, cradle::GATE[1], cradle::GATE[2]];
            let over = cradle::way_in(at.into())[2];
            self.q.travels(s, self.rig, &[g, [g[0], g[1], over[2]], over])
        } else { self.q.comes(s, self.rig, self.j) };
        let gate = at + V(2.4, 3.4, -2.0);
        self.c.looks(s, 0.4, 1.4, gate, 0.0);
        self.c.looks(s, 2.0, 2.4, at + V(0.0, 1.6, 0.0), 0.0);
        self.master(s, 1.8, 1.4, self.p(0.42, 2.46, 0.06), gate, Ease::Soft);
        self.master(s, 4.6, 2.2, self.p(0.40, 2.30, 0.12), at + V(-0.2, 0.8, 0.0), Ease::Soft);
        t0
    }
    /// It lies there again, the card has been read, and it goes.
    fn ends(&mut self, s: &mut Score, t: f32) {
        let t = crate::pulse::on_beat(t);
        let out = if self.j.many & with::GOODS != 0 || !(self.q.she || self.q.trunk) { self.q.goes_empty(s, self.rig, t) } else if self.sp.long > 10.0 {
            let at = cradle::way_out(self.q.at.into())[0];
            let g = [cradle::AWAY[0] - 3.0, cradle::AWAY[1], cradle::AWAY[2]];
            self.q.goes_by(s, self.rig, t, &[at, [g[0], g[1], at[2]], g])
        } else { self.q.goes(s, self.rig, t) };
        // ---- everybody is where they are by themselves
        let mut h = self.fist;
        h.t = h.t.max(t - 0.8);
        s.open(&h, 0.3, 0.8, Ease::Soft);
        s.home(&mut h, 1.8);
        let (at, to) = perch(self.o);
        let n = self.neck.t.max(t + 0.3);
        self.master(s, n + 1.6, 1.6, at, to, Ease::Soft);
        let c = self.c.home(s, (t - beats(0.5)).max(self.c.busy));
        for (n, d) in [("loud", Dof::RZ), ("lanyard", Dof::X), ("gun", Dof::X)] { let v = if n == "loud" { loud(0.0) } else { 0.0 }; s.go(self.id(n), d, t, 0.8, v, Ease::Soft); }
        s.end(out.max(c).max(h.t).max(n + 1.7) + 0.1);
    }

    // ------------------------------------------------------------- the Proofmaster

    /// His head is there at that second, and looks at that.
    fn master(&mut self, s: &mut Score, t: f32, long: f32, at: Vec3, to: Vec3, e: Ease) {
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
    /// He looks into somebody's face, and writes down how loud it was.
    fn reads(&mut self, s: &mut Score, t: f32, v: f32) {
        let x = s.dice.range(-2.4, 2.4);
        let i = s.dice.below(3);
        let whose = if i == 0 { self.c.there(V(0.0, 0.70, 0.0)) } else { self.p(x, 1.6, -4.6) };
        self.master(s, t + 0.55, 0.42, self.p(0.40, 2.34, 0.02), whose, Ease::Out);
        let d = self.id("loud");
        s.go(d, Dof::RZ, t + 0.62, 0.22, loud(v), Ease::Snap);
        s.go(d, Dof::RZ, t + 1.7, 1.6, loud(v * 0.12), Ease::Soft);
        s.sound(t + 0.64, "arm.mill.index", Spot::On(d, Vec3::ZERO), 0.22, 1.4);
    }

    // ------------------------------------------------------------- the fist

    /// What the fist has is there at that second, like that.
    fn brings(&mut self, s: &mut Score, x: Affine3A, t: f32, long: f32, e: Ease, arc: P3) {
        let mut h = self.fist;
        s.carries(self.rig, &mut h, self.grip, x, t, long, e, arc);
        self.fist = h;
    }
    /// It is there at that second, with nothing in it, as it would be if it had something there: so far short of it.
    fn nears(&mut self, s: &mut Score, x: Affine3A, short: f32, t: f32, long: f32, e: Ease, arc: P3) {
        let way = (x * self.grip.inverse()).transform_vector3(Vec3::NEG_Y).normalize();
        self.brings(s, Affine3A::from_translation(-way * short) * x, t, long, e, arc);
    }
    /// It comes over it, opens, goes down, and has it at that second.
    fn takes(&mut self, s: &mut Score, t: f32, long: f32, x: Affine3A, sound: &'static str) {
        let h = self.fist;
        let t = t.max(h.t + 0.7);
        s.open(&Hand { t: h.t.max(t - long), ..h }, (self.shut + 0.55).min(1.0), 0.45, Ease::Out);
        self.nears(s, x, 0.24, t - 0.46, long - 0.46, Ease::Soft, [0.0, 0.10, 0.0]);
        self.brings(s, x, t - 0.09, 0.36, Ease::Stalk, [0.0; 3]);
        s.open(&Hand { t: t - 0.12, ..h }, self.shut, 0.13, Ease::Hit);
        s.sound(t, sound, Spot::Thing(self.i, Vec3::ZERO), 0.45, 1.0);
        let mut h = self.fist;
        h.t = h.t.max(t);
        s.takes_as_it_is(self.rig, &mut h, self.i, self.grip);
        self.fist = h;
    }
    /// It lets go of it at that second, and draws back.
    fn lets_go(&mut self, s: &mut Score, x: Affine3A, t: f32) {
        let mut h = self.fist;
        h.t = h.t.max(t);
        s.open(&h, (self.shut + 0.50).min(1.0), 0.22, Ease::Out);
        h.t += 0.14;
        self.fist = h;
        let t = h.t + 0.34;
        self.nears(s, x, 0.28, t, 0.34, Ease::Out, [0.0; 3]);
    }
    /// It lays it down where it lay when it came; or, if nobody has asked for it, on the belt behind.
    fn lays(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        if self.j.many & with::GOODS != 0 { return self.goods(s, t, long); }
        let x = self.cloth;
        self.brings(s, Affine3A::from_translation(Vec3::Y * 0.12) * x, t - 0.36, long - 0.36, Ease::Soft, [0.0, 0.22, 0.0]);
        self.brings(s, x, t, 0.36, Ease::Oil, [0.0; 3]);
        let t = self.fist.t;
        let (at, turn) = gloves::on_cloth(self.kind);
        s.lay(self.i, t, 0.05, self.q.on(at), turn, Ease::Line, [0.0; 3]);
        s.sound(t, "arm.mill.set", self.q.on(at), 0.35, 1.15);
        self.lets_go(s, x, t + 0.05);
        t
    }
    /// What has nobody in it, and nobody has ordered, goes by the belt behind: over the rail of the stair, down, and away.
    fn goods(&mut self, s: &mut Score, t: f32, long: f32) -> f32 {
        let turn = self.cloth.to_scale_rotation_translation().1;
        let out = Affine3A::from_rotation_translation(turn, V(0.30f32.max(self.o * 0.2), 1.02, 2.46));
        self.brings(s, Affine3A::from_translation(Vec3::Y * 0.8) * out, t - 0.5, long - 0.5, Ease::Soft, [0.0, 0.5, 0.0]);
        self.brings(s, out, t, 0.5, Ease::Oil, [0.0; 3]);
        let t = self.fist.t;
        let (_, q, at) = out.to_scale_rotation_translation();
        s.lay(self.i, t, 0.05, Spot::At(at), q, Ease::Line, [0.0; 3]);
        s.lay(self.i, t + 0.2, 0.9, Spot::At(at + V(0.0, -0.10, 0.60)), q, Ease::In, [0.0; 3]);
        s.deed(t + 0.6, Deed::Out(self.i, 1));
        s.size(self.i, t + 1.1, 0.03, 0.0, Ease::Line);
        s.hum(t + 0.1, 1.2, "arm.on.mill.belt", Spot::At(at), 0.3, 1.0);
        self.lets_go(s, out, t + 0.05);
        t
    }
    /// It is passed on: at that second it is in that glove of the Customer's (0 the left one, 1 the right), lying in it like that, and the fist lets go.
    #[allow(clippy::too_many_arguments)]
    fn gives(&mut self, s: &mut Score, t: f32, x: Affine3A, side: usize, lies: Affine3A, open: &hands::Shape, shut: &hands::Shape) -> f32 {
        let w = x * lies.inverse();
        self.c.free[side] = false;
        self.c.shape(s, side, t - 1.0, 0.4, open);
        self.c.reaches(s, side, t - 0.36, 0.85, w * Affine3A::from_translation(V(0.0, 0.03, 0.12)), Ease::Soft);
        self.c.reaches(s, side, t - 0.06, 0.30, w, Ease::Oil);
        self.c.shape(s, side, t - 0.10, 0.18, shut);
        self.c.takes(s, side, self.i, lies, t);
        s.sound(t, "arm.mill.glove", Spot::Thing(self.i, Vec3::ZERO), 0.35, 1.0);
        self.lets_go(s, x, t + 0.12);
        t + 0.20
    }
    /// And back again: the fist has it at that second, and the glove opens.
    fn gets(&mut self, s: &mut Score, t: f32, long: f32, x: Affine3A, side: usize, open: &hands::Shape) -> f32 {
        self.takes(s, t, long, x, "arm.mill.clamp");
        let t = self.fist.t;
        self.c.shape(s, side, t, 0.25, open);
        self.c.h[side].t = self.c.h[side].t.max(t + 0.10);
        let back = self.c.wrists[side] * Affine3A::from_translation(V(0.0, 0.04, 0.12));
        self.c.glove(s, side, t + 0.40, 0.28, back, Ease::Out);
        self.c.free[side] = true;
        t + 0.42
    }
    /// The card, as the last thing there is; and what is done by it.
    fn verdict(&mut self, s: &mut Score, t: f32, again: bool, wrong: u8) -> f32 {
        let turned = self.c.turns(s, t - beats(1.3), 16.0);
        let t = t.max(turned);
        self.c.folds(s, turned, 0.6);
        self.c.looks_ahead(s, t - 0.4, 0.6);
        self.c.card(s, t, again, beats(2.0));
        s.deed(t + 0.3, if again { Deed::Wrong(wrong) } else { Deed::Serve(if self.q.stop > 0 { self.q.stop } else { 6 }) });
        talks(s, t + 0.9, Voice::Head, if again { "again" } else { "it is good" });
        self.c.busy = t + beats(2.0) + 1.0;
        t
    }
    /// Its own way about, from where it is, in the time there is: it sets out so that it stands there by then.
    fn stands_by(&mut self, s: &mut Score, t: f32, to: Vec3, yaw: f32) -> f32 {
        let t = t.max(self.c.busy);
        let e = self.c.walks(s, t, to, yaw);
        self.c.busy = e;
        e
    }

    // ------------------------------------------------------------- a shot

    /// What the fist has goes off. `x`: how it is held; `muzzle`, `way`: where on it, and where to; `kick`: so far back, and so many degrees up.
    #[allow(clippy::too_many_arguments)]
    fn fires(&mut self, s: &mut Score, t: f32, x: Affine3A, muzzle: Vec3, way: Vec3, kick: [f32; 2], name: &'static str) {
        let at = x.transform_point3(muzzle);
        s.sound(t, name, Spot::At(at), 0.95, 1.0);
        s.fx(t, 0.07, Fx::Fire, Spot::At(at), way.into(), 0.5);
        s.fx(t, 0.05, Fx::Sparks, Spot::At(at), way.into(), 0.5);
        s.fx(t + 0.03, 0.9, Fx::Smoke, Spot::At(at), (way + Vec3::Y * 0.5).into(), 0.35);
        s.cue(t, What::Jolt(0.05));
        // (it is thrown back and up about the wrist that holds it, and comes to rest again)
        let hold = (x * self.grip.inverse()).transform_point3(Vec3::ZERO);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        let back = |k: f32| Affine3A::from_translation(-way * kick[0] * k) * Affine3A::from_translation(hold) * Affine3A::from_quat(Quat::from_axis_angle(side, (kick[1] * k).to_radians())) * Affine3A::from_translation(-hold) * x;
        self.fist.t = self.fist.t.max(t);
        self.brings(s, back(1.0), t + 0.07, 0.07, Ease::Out, [0.0; 3]);
        self.brings(s, back(-0.12), t + 0.42, 0.35, Ease::Soft, [0.0; 3]);
        self.brings(s, x, t + 0.80, 0.38, Ease::Soft, [0.0; 3]);
    }
    /// The plate is struck: a hole; it swings, and sings.
    fn struck(&self, s: &mut Score, t: f32, i: usize, much: f32) {
        let b = self.id("sheet");
        let h = self.id(&format!("hole{}", i % 5));
        s.shown(h, t, 0.02, true);
        s.sound(t, "arm.mill.clang", Spot::On(h, Vec3::ZERO), 0.6, 1.05 + 0.04 * (i % 3) as f32);
        s.fx(t, 0.10, Fx::Sparks, Spot::On(h, Vec3::X * 0.02), [1.0, 0.3, 0.0], 0.7);
        let mut q = t;
        for (deg, long) in [(-4.2f32, 0.12f32), (2.6, 0.42), (-1.4, 0.46), (0.6, 0.46), (0.0, 0.5)] { q = s.go(b, Dof::RZ, q, long, deg * much, if long < 0.2 { Ease::Out } else { Ease::Soft }); }
    }

    // ------------------------------------------------------------- the options

    /// *Whoever has ordered it.* Five shots into plate, one to a bar; then somebody's coat, and she is asked.
    fn picture(&mut self, s: &mut Score) -> f32 {
        let e = self.stands_by(s, self.b(-2.0), self.p(1.78, 0.0, 1.06), 84.0);
        self.c.folds(s, e, 0.6);
        let sheet = V(end(self.sp), 1.4, LANE[1]);
        self.c.looks(s, e, 0.8, sheet, 0.0);
        self.takes(s, self.b(1.6), 2.2, self.cloth, "arm.mill.clamp");
        // (the muzzle to the plate, the sight up)
        let g = self.p(0.98, LANE[0], LANE[1]);
        let aim = move |up: f32, off: Vec3| aimed(g + off, Vec3::X, Vec3::Y) * Affine3A::from_rotation_z(up.to_radians());
        let (muzzle, way) = (V(0.0, 0.11, 0.0), Vec3::NEG_X);
        self.brings(s, aim(0.0, Vec3::ZERO), self.b(4.3), self.b(4.3) - self.fist.t, Ease::Soft, [0.10, 0.55, 0.0]);
        self.master(s, self.b(4.0), 1.6, self.p(0.40, 2.34, 0.02), g, Ease::Soft);
        // ---- one, two, three, four, five
        for i in 0..5 {
            let t = self.b(6.0 + 4.0 * i as f32);
            let (a, y, z) = (s.dice.range(-0.7, 0.7), s.dice.range(-0.012, 0.012), s.dice.range(-0.012, 0.012));
            let x = aim(a, V(0.0, y, z));
            self.brings(s, x, t - 0.5, 0.9, Ease::Soft, [0.0; 3]);
            self.fires(s, t, x, muzzle, way, [0.055, 8.0], "arm.shot.0.3.0");
            self.struck(s, t + 0.02, i, 0.8);
            let v = s.dice.range(0.62, 0.92);
            if i != 4 { self.reads(s, t, v); }
            if i == 1 || i == 3 { let tilt = s.dice.range(3.0, 7.0) * s.dice.sign(); self.c.looks(s, t + 1.0, 0.9, sheet, tilt); }
        }
        talks(s, self.b(23.2), Voice::Head, "five into one");
        // ---- a coat comes along the rail, and is let down on the way
        let (tr, hung, cord, sway) = (self.id("target"), self.id("hung"), self.id("cord"), self.id("sway"));
        let from = end(self.sp) + 0.62;
        let to = self.o - 0.20 - from;
        let t1 = self.b(22.7);
        let stop = self.b(27.0);
        s.go(tr, Dof::X, t1, 0.8, to * 0.10, Ease::In);
        s.go(tr, Dof::X, t1 + 0.8, stop - t1 - 0.8, to, Ease::Line);
        s.hum_to(t1, stop - t1, "arm.on.mill.rail", Spot::On(tr, Vec3::ZERO), [0.25, 0.60], [0.9, 1.2]);
        s.go(hung, Dof::Y, t1 + 0.5, 2.6, 0.0, Ease::Oil);
        s.go(cord, Dof::Long, t1 + 0.5, 2.6, 0.0, Ease::Oil);
        s.hum(t1 + 0.5, 2.6, "arm.on.mill.winch", Spot::On(tr, Vec3::ZERO), 0.25, 1.3);
        s.go(sway, Dof::RZ, t1, 0.8, -7.0, Ease::Soft);
        s.go(sway, Dof::RZ, t1 + 0.8, 1.2, 1.5, Ease::Soft);
        s.go(sway, Dof::RZ, t1 + 2.0, stop - t1 - 2.0, -1.0, Ease::Soft);
        s.sound(stop, "arm.mill.stop", Spot::On(tr, Vec3::ZERO), 0.8, 0.9);
        s.cue(stop, What::Jolt(0.05));
        s.cue(stop, What::Dread(0.6));
        let mut q = stop;
        for (deg, long) in [(12.0f32, 0.42f32), (-8.0, 0.86), (5.0, 0.86), (-2.6, 0.86), (1.0, 0.86), (0.0, 0.8)] { q = s.go(sway, Dof::RZ, q, long, deg, Ease::Soft); }
        let chest = V(self.o - 0.08, 1.38, LANE[1]);
        let face = chest + V(0.0, 0.56, 0.0);
        self.master(s, stop - 0.2, 1.6, self.p(0.40, 2.28, 0.10), face, Ease::Soft);
        self.c.looks(s, stop - 0.8, 1.0, face, 0.0);
        // ---- would she? It is thrown now, both times: at once, and when it holds up its sleeves
        let p = match self.temper { Temper::Fights => 0.34, Temper::Proud => 0.20, Temper::Warns => 0.12, Temper::Numb => 0.26, Temper::Bargains => 0.10, Temper::Talks => 0.07, Temper::Pleads => 0.03, _ => 0.12 };
        let would = if self.j.much > 0.9 { true } else if self.j.much < -0.5 { false } else { self.in_it && s.dice.chance(p) };
        // (some would only when it does not hold still; some thought better of it)
        let (first, then) = if would { *s.dice.pick(&[(true, true), (true, false), (false, true)]) } else { (false, false) };
        let level = aim(0.0, Vec3::ZERO);
        self.brings(s, level, stop + 0.4, 0.6, Ease::Soft, [0.0; 3]);
        talks(s, stop + 0.35, Voice::Head, if self.in_it { "would you" } else { "nobody to ask" });
        if self.in_it { s.deed(stop + 0.4, Deed::Ask); }
        self.answers(s, self.b(29.0), level, first, chest);
        let up = self.b(32.0);
        for (n, deg) in [("sleeve.a", -154.0f32), ("sleeve.b", 154.0)] { let b = self.id(n); s.go(b, Dof::RX, up - beats(0.9), beats(0.9), deg, Ease::Soft); s.go(b, Dof::RX, self.b(35.4), 1.2, 0.0, Ease::Drop); }
        s.sound(up, "arm.mill.taut", Spot::On(hung, Vec3::ZERO), 0.45, 1.2);
        talks(s, up + 0.35, Voice::Head, if self.in_it { "and now" } else { "it does not mind" });
        self.answers(s, self.b(34.0), level, then, chest);
        talks(s, self.b(35.0), Voice::Head, if would { "will" } else { "will not" });
        // ---- the coat goes home, and she on to her cloth
        let b = self.b(35.8);
        s.go(tr, Dof::X, b, beats(3.6), 0.0, Ease::Soft);
        s.go(hung, Dof::Y, b, 2.6, UP, Ease::Soft);
        s.go(cord, Dof::Long, b, 2.6, -UP / LOW, Ease::Soft);
        s.hum_to(b, beats(3.6), "arm.on.mill.rail", Spot::On(tr, Vec3::ZERO), [0.4, 0.2], [1.1, 0.8]);
        s.shown(self.id("shot"), b + 3.0, 0.02, false);
        let e = self.lays(s, self.b(37.2), beats(2.0));
        self.verdict(s, (e + 0.3).max(self.b(37.6)), would, 3);
        self.b(39.4)
    }
    /// She does; or the hand does not close, and there is a click, and a word.
    fn answers(&mut self, s: &mut Score, t: f32, x: Affine3A, does: bool, chest: Vec3) {
        if does {
            self.fires(s, t, x, V(0.0, 0.11, 0.0), Vec3::NEG_X, [0.055, 8.0], "arm.shot.0.3.0");
            let sway = self.id("sway");
            s.shown(self.id("shot"), t + 0.02, 0.02, true);
            s.sound(t + 0.02, "arm.mill.felt", Spot::At(chest), 0.8, 0.8);
            s.fx(t + 0.02, 0.15, Fx::Dust, Spot::At(chest), [-1.0, 0.2, 0.0], 0.8);
            let mut q = t + 0.02;
            for (deg, long) in [(-13.0f32, 0.34f32), (7.0, 0.86), (-3.0, 0.86), (0.0, 0.8)] { q = s.go(sway, Dof::RZ, q, long, deg, Ease::Soft); }
            self.says(s, t + 1.0, "would");
            let v = 0.8;
            self.reads(s, t, v);
            talks(s, t + 1.3, Voice::Watcher, "she did");
        } else {
            s.sound(t, "arm.mill.dry", Spot::Thing(self.i, Vec3::ZERO), 0.5, 1.1);
            // (it sinks by a hand's breadth, and is held up again)
            let hold = (x * self.grip.inverse()).transform_point3(Vec3::ZERO);
            let low = Affine3A::from_translation(hold) * Affine3A::from_rotation_z(9f32.to_radians()) * Affine3A::from_translation(-hold) * x;
            self.fist.t = self.fist.t.max(t);
            self.brings(s, low, t + 0.7, 0.7, Ease::Soft, [0.0; 3]);
            self.brings(s, x, t + 2.0, 0.9, Ease::Soft, [0.0; 3]);
            self.says(s, t + 0.35, "would not");
        }
    }

    /// *Who is that?* The blind goes up, and she says who hangs over there; the third looks back. Then one shot along the lane.
    fn far(&mut self, s: &mut Score) -> f32 {
        let (slats, hem, roller) = (self.id("slats"), self.id("hem"), self.id("roller"));
        let blind = |s: &mut Score, t: f32, long: f32, shut: bool, e: Ease| {
            s.go(slats, Dof::Long, t, long, if shut { 0.0 } else { -0.98 }, e);
            s.go(hem, Dof::Y, t, long, if shut { 0.0 } else { BLIND[3] * 0.98 }, e);
            s.go(roller, Dof::RX, t, long, if shut { 0.0 } else { 1080.0 }, e);
        };
        s.set(roller, Dof::RX, 1080.0);
        blind(s, beats(2.0), beats(2.4), true, Ease::Oil);
        s.hum(beats(2.0), beats(2.4), "arm.on.mill.chainrun", Spot::On(roller, Vec3::ZERO), 0.30, 1.1);
        s.sound(beats(4.4), "arm.mill.flapdown", Spot::On(hem, Vec3::ZERO), 0.5, 0.8);
        let e = self.stands_by(s, self.b(-2.0), self.p(1.98, 0.0, 0.30), 12.0);
        self.c.folds(s, e, 0.6);
        self.takes(s, self.b(1.6), 2.2, self.cloth, "arm.mill.clamp");
        // ---- behind the blind, the muzzle to the hall
        let hold = self.p(1.26, 2.34, -0.70);
        let point = |a: f32, b: f32, off: Vec3| { let (sa, ca) = a.to_radians().sin_cos(); let (sb, cb) = b.to_radians().sin_cos(); let d = V(sa * cb, sb, -ca * cb); aimed(hold + off - d * 0.14, d, Vec3::NEG_Y) };
        self.brings(s, point(0.0, 0.0, Vec3::ZERO), self.b(4.0), self.b(4.0) - self.fist.t, Ease::Soft, [0.25, 0.65, 0.0]);
        self.master(s, self.b(4.0), 1.6, self.p(0.44, 2.44, 0.04), hold + V(0.0, 0.1, -0.5), Ease::Soft);
        blind(s, self.b(3.0), beats(0.9), false, Ease::Snap);
        s.sound(self.b(3.0), "arm.mill.unlatch", Spot::On(roller, Vec3::ZERO), 0.6, 0.8);
        s.hum_to(self.b(3.0), beats(0.9), "arm.on.mill.chainrun", Spot::On(roller, Vec3::ZERO), [0.6, 0.4], [1.0, 1.5]);
        // ---- three times: over there; and she has them, and a hair to the left, and there they are
        let m = s.dice.sign();
        let dirs: [(f32, f32); 3] = [(m * s.dice.range(9.0, 24.0), s.dice.range(2.0, 12.0)), (-m * s.dice.range(6.0, 22.0), s.dice.range(-6.0, 8.0)), (m * s.dice.range(-5.0, 5.0), s.dice.range(6.0, 16.0))];
        for (i, (a, b)) in dirs.into_iter().enumerate() {
            let t = self.b([6.0, 14.0, 22.0][i]);
            talks(s, t, Voice::Head, if !self.in_it { "nobody to ask" } else { ["who is that", "and what do they do", "and that one"][i] });
            let far = point(a, b, Vec3::ZERO);
            let d = V(a.to_radians().sin(), b.to_radians().sin(), -1.0) * 40.0;
            self.c.looks(s, t + 0.5, 1.0, self.p(1.2, 1.6, 0.0) + d, 0.0);
            self.master(s, t + 1.6, 1.0, self.p(0.44, 2.44, 0.04), self.p(0.4, 2.4, 0.0) + d, Ease::Soft);
            let (x, y) = (s.dice.range(1.6, 3.0) * s.dice.sign(), s.dice.range(-1.4, 1.4));
            self.brings(s, point(a + x, b + y, Vec3::ZERO), t + 1.9, 1.5, Ease::Soft, [0.0; 3]);
            self.brings(s, far, t + 2.8, 0.7, Ease::Stalk, [0.0; 3]);
            let known = t + beats(if i == 2 { 3.2 } else { 3.4 });
            self.says(s, known, ["it is somebody", "they are", "it is somebody"][i]);
            if i < 2 { self.brings(s, point(a - x * 0.2, b - y * 0.2, Vec3::ZERO), t + beats(6.4), 1.6, Ease::Soft, [0.0; 3]); }
        }
        // ---- and that one lifts their head, forty metres off, and looks straight into the glass
        let t = self.b(27.0);
        let (a, b) = dirs[2];
        self.fist.t = self.fist.t.max(t);
        self.brings(s, point(a + 1.2, b + 5.0, V(0.0, 0.03, 0.07)), t + 0.16, 0.16, Ease::Out, [0.0; 3]);
        s.sound(t, "arm.mill.jolted", Spot::Thing(self.i, Vec3::ZERO), 0.6, 1.0);
        s.cue(t, What::Dread(0.7));
        self.says(s, t + 0.35, "looks back");
        self.brings(s, point(a, b + 1.0, V(0.0, 0.0, 0.02)), t + 1.3, 0.7, Ease::Soft, [0.0; 3]);
        talks(s, t + 2.0, Voice::Head, "shut it");
        // ---- down with the blind
        let d = self.b(30.0);
        blind(s, d - 0.38, 0.38, true, Ease::Drop);
        s.sound(d, "arm.mill.gate", Spot::On(hem, Vec3::ZERO), 0.9, 1.2);
        s.cue(d, What::Jolt(0.06));
        // ---- and one along the lane, into the sand
        let g = self.p(1.20, LANE[0] - 0.10, LANE[1]);
        let level = aimed(g, Vec3::NEG_X, Vec3::NEG_Y);
        let e = self.stands_by(s, self.b(29.6), self.p(2.10, 0.0, 1.04), 78.0);
        self.c.folds(s, e, 0.5);
        self.brings(s, Affine3A::from_translation(V(0.10, 0.10, 0.0)) * level, self.b(32.8), self.b(32.8) - d - 0.1, Ease::Soft, [0.25, 0.30, 0.0]);
        self.master(s, self.b(32.6), 1.4, self.p(0.42, 2.36, 0.06), g, Ease::Soft);
        let sheet = V(end(self.sp), 1.4, LANE[1]);
        self.c.looks(s, self.b(32.0), 1.0, sheet, 0.0);
        self.brings(s, level, self.b(33.5), 0.6, Ease::Oil, [0.0; 3]);
        self.fires(s, self.b(34.0), level, V(-0.10, -0.87, 0.0), Vec3::NEG_X, [0.10, 6.0], "arm.shot.1.4.1");
        self.struck(s, self.b(34.0) + 0.02, 2, 1.5);
        self.reads(s, self.b(34.0), 0.98);
        blind(s, self.b(35.5), beats(2.0), false, Ease::Oil);
        let e = self.lays(s, self.b(37.0), beats(2.4));
        self.verdict(s, (e + 0.3).max(self.b(37.4)), self.again, 3);
        self.b(39.2)
    }

    /// *What it holds.* The Customer puts it on, goes eight paces, and turns its back, which is the front.
    fn plate(&mut self, s: &mut Score) -> f32 {
        let a = self.p(1.24, 0.0, 0.34);
        let e = self.stands_by(s, self.b(-1.6), a, 90.0);
        self.c.looks_ahead(s, e, 0.6);
        self.takes(s, self.b(1.8), 2.2, self.cloth, "arm.mill.clamp");
        // ---- it holds its arms off its sides, as one does at a tailor's; and it is hung on it from behind
        let on = Affine3A::from_translation(V(0.0, 0.17, 0.158)) * Affine3A::from_rotation_y(PI);
        let t = e.max(self.b(1.6));
        for i in 0..2 { self.c.free[i] = false; let x = if i == 0 { -1.0 } else { 1.0 }; self.c.shape(s, i, t, 0.5, &hands::REST); self.c.glove(s, i, t + 1.2, 1.2, gloves::wrist([x * 0.455, 0.015, 0.10], [x * 0.05, -1.0, -0.04], [-x, 0.0, 0.1]), Ease::Soft); }
        let worn = |c: &Acts| c.trunk() * on;
        let at = worn(&self.c);
        self.brings(s, Affine3A::from_translation(V(0.34, 0.10, 0.0)) * at, self.b(5.2), self.b(5.2) - self.fist.t, Ease::Soft, [0.25, 0.55, 0.10]);
        self.brings(s, at, self.b(6.4), beats(0.9), Ease::Oil, [0.0; 3]);
        s.sound(self.b(6.4), "arm.mill.collar", Spot::Thing(self.i, Vec3::ZERO), 0.45, 0.9);
        let (_, q, p) = on.to_scale_rotation_translation();
        s.lay(self.i, self.b(6.4) + 0.02, 0.05, Spot::On(self.c.chest, p), q, Ease::Line, [0.0; 3]);
        // (three straps; at each it is drawn back a finger's breadth, and does not mind)
        for (k, n) in [7.4f32, 8.6, 9.8].into_iter().enumerate() {
            let t = self.b(n);
            s.sound(t, "arm.mill.strap", Spot::On(self.c.chest, V([0.12, -0.12, 0.0][k], [0.3, 0.3, 0.0][k], -0.13)), 0.5, 0.95 + 0.06 * k as f32);
            s.go(self.c.chest, Dof::RX, t - 0.10, 0.12, 3.0, Ease::Out);
            s.go(self.c.chest, Dof::RX, t + 0.05, 0.35, 0.0, Ease::Soft);
        }
        self.lets_go(s, at, self.b(10.2));
        talks(s, self.b(10.6), Voice::Head, "eight paces");
        // ---- so far away from the muzzle; it shows its front, which is nothing; and turns round
        let muzzle = half(self.sp) - GUN[0] - GUN[1];
        let there = V(muzzle - 4.2, 0.0, LANE[1]);
        let e = self.stands_by(s, self.b(11.2), there, 90.0);
        let e = self.c.turns(s, e + 0.15, -90.0);
        self.c.looks(s, e, 0.6, V(muzzle, 1.4, LANE[1]), 0.0);
        self.master(s, self.b(16.6), 1.6, self.p(0.40, 2.34, 0.02), there + V(0.0, 1.4, 0.0), Ease::Soft);
        let t = self.b(18.0).max(e + 0.6);
        let e = self.c.turns(s, t, 90.0);
        self.c.looks_ahead(s, e, 0.6);
        talks(s, e + 0.4, Voice::Head, "turn round");
        if s.dice.chance(0.6) { talks(s, self.b(23.4), Voice::Watcher, "it does not mind"); }
        // ---- the fist goes to the lanyard; and waits
        let l = self.id("lanyard");
        let knob = Vec3::from(made_at(self.rig, l).translation) + V(0.01, -0.36, -0.06);
        let mut h = self.fist;
        s.open(&Hand { t: self.b(19.0), ..h }, 0.5, 0.5, Ease::Soft);
        h.t = h.t.max(self.b(19.2));
        let way = V(0.30, -0.90, -0.30).normalize();
        s.point(&h, Way::Dir(way), 1.8);
        s.over(&mut h, Spot::At(knob - way * 0.16), 2.4, Ease::Soft, [0.0, 0.2, 0.0]);
        s.over(&mut h, Spot::At(knob), 0.8, Ease::Oil, [0.0; 3]);
        s.open(&h, 0.04, 0.2, Ease::Out);
        s.sound(h.t, "arm.mill.take", Spot::At(knob), 0.3, 1.3);
        let boom = self.b(27.0);
        h.t = h.t.max(self.b(25.4));
        s.over(&mut h, Spot::At(knob + V(0.02, -0.03, 0.0)), 0.5, Ease::Soft, [0.0; 3]);
        s.go(l, Dof::RZ, self.b(25.4), 0.5, 4.0, Ease::Soft);
        h.t = boom - 0.12;
        s.over(&mut h, Spot::At(knob + V(0.12, -0.07, 0.0)), 0.13, Ease::In, [0.0; 3]);
        s.go(l, Dof::RZ, boom - 0.12, 0.13, 19.0, Ease::In);
        s.go(l, Dof::RZ, boom + 0.25, 0.5, 0.0, Ease::Drop);
        s.open(&h, 0.6, 0.2, Ease::Out);
        h.t += 0.3;
        self.fist = h;
        self.shot(s, boom);
        // ---- it is thrown forward by a step; stands; looks over its shoulder; and puts its hat straight
        self.c.leans(s, boom + 0.02, 0.10, 17.0);
        let hat = self.id("cust.hat");
        s.go(hat, Dof::RX, boom + 0.05, 0.14, -13.0, Ease::Out);
        s.go(hat, Dof::Z, boom + 0.05, 0.14, -0.020, Ease::Out);
        let on_it = there + V(-0.36, 0.0, 0.0);
        let e = self.c.step(s, boom + 0.04, on_it, 90.0, 0.36, false, "arm.mill.step");
        self.c.leans(s, boom + 0.45, 0.9, 0.0);
        let e = self.c.stands(s, e + 0.35, 0.6, "arm.mill.sole");
        self.c.looks(s, e, 0.9, V(muzzle, 1.4, LANE[1]), 0.0);
        self.reads(s, boom, 0.94);
        let e = self.c.straightens_hat(s, e + 0.8);
        talks(s, e, Voice::Head, "it held");
        // ---- and back with it
        self.c.looks_ahead(s, e, 0.5);
        let b = self.p(1.18, 0.0, 0.36);
        let e = self.stands_by(s, e + 0.1, b, -90.0);
        let at = worn(&self.c);
        self.takes(s, (e + 0.3).max(self.fist.t + 1.7), 2.2, at, "arm.mill.clamp");
        for i in 0..2 { self.c.free[i] = true; }
        let t = self.fist.t;
        s.sound(t, "arm.mill.unclip", Spot::On(self.c.chest, V(0.0, 0.2, -0.13)), 0.5, 1.0);
        self.brings(s, Affine3A::from_translation(V(-0.34, 0.14, 0.0)) * at, t + 0.8, 0.8, Ease::Oil, [0.0; 3]);
        self.c.busy = t + 0.9;
        let e = self.lays(s, t + beats(2.9), beats(2.1));
        let again = self.again;
        let t = self.verdict(s, e + 0.2, again, 3);
        t + beats(1.7)
    }
    /// The gun of the house goes off, and what it hits is hit.
    fn shot(&mut self, s: &mut Score, t: f32) {
        let (gun, hammer, dent) = (self.id("gun"), self.id("hammer"), self.id("dent"));
        s.go(hammer, Dof::RZ, t - beats(1.4), 0.4, -58.0, Ease::Soft);
        s.sound(t - beats(1.4) + 0.38, "arm.mill.ratchet", Spot::On(hammer, Vec3::ZERO), 0.5, 1.1);
        s.go(hammer, Dof::RZ, t - 0.04, 0.05, 12.0, Ease::Hit);
        let m = self.rig.at("muzzle");
        s.sound(t, "arm.shot.1.0.1", m, 1.0, 0.94);
        s.fx(t, 0.08, Fx::Fire, m, [-1.0, 0.0, 0.0], 0.8);
        s.fx(t + 0.03, 1.6, Fx::Smoke, m, [-0.8, 0.5, 0.0], 0.6);
        s.go(gun, Dof::X, t, 0.06, 0.13, Ease::Out);
        s.go(gun, Dof::X, t + 0.10, 0.7, 0.0, Ease::Oil);
        s.cue(t, What::Jolt(0.10));
        // (a finger's breadth deep, a hand from the middle; and it stays in)
        let at = V(s.dice.range(-0.07, 0.07), s.dice.range(-0.12, 0.04), -0.088);
        s.rides(self.rig, dent, 0.0, 0.0, Spot::Thing(self.i, at), Quat::from_rotation_y(FRAC_PI_2), Ease::Line, [0.0; 3]);
        s.shown(dent, t + 0.01, 0.02, true);
        s.sound(t + 0.01, "arm.mill.anvil", Spot::Thing(self.i, at), 0.9, 1.1);
        s.fx(t + 0.01, 0.12, Fx::Sparks, Spot::Thing(self.i, at), [1.0, 0.5, 0.0], 1.0);
        s.fx(t + 0.01, 0.10, Fx::Shards, Spot::Thing(self.i, at), [1.0, 0.4, 0.0], 0.4);
        s.cue(t, What::Dread(0.4));
    }

    /// *Eleven strokes.* At a stone; at what the Customer holds out to it; and the last three with nobody holding on.
    fn strike(&mut self, s: &mut Score) -> f32 {
        let axe = ware(self.kind) != "backbone";
        // (where the iron has the shaft; where on the thing it strikes with; at which angle that is on the stone)
        let (g, tip) = if axe { (V(0.0, -0.135, 0.0), V(-0.09, -0.64, 0.37)) } else { (V(0.0, -0.13, 0.0), V(0.0, -0.84, 0.0)) };
        let c = self.p(CLEVIS[0], CLEVIS[1], CLEVIS[2]);
        // how it stands with its shaft over the iron, its far end so many degrees up
        let up = move |deg: f32, off: Vec3| { let (sn, cs) = deg.to_radians().sin_cos(); let along = V(-cs, sn, 0.0); let y = -along; let x = if axe { Vec3::NEG_Z } else { V(-sn, -cs, 0.0) }; let r = stood(Vec3::ZERO, y, x); Affine3A::from_translation(c + off - r.transform_vector3(g)) * r };
        let on = {
            let mut deg = 60.0f32;
            while up(deg, Vec3::ZERO).transform_point3(tip).y > STONE[1] + 0.004 && deg > -60.0 { deg -= 0.25; }
            deg
        };
        let hits = up(on, Vec3::ZERO).transform_point3(tip);
        let e = self.stands_by(s, self.b(-1.6), self.p(-0.92, 0.0, 0.98), -64.0);
        self.c.folds(s, e, 0.6);
        self.c.looks(s, e, 0.8, hits, 0.0);
        self.takes(s, self.b(1.6), 2.2, self.cloth, "arm.mill.clamp");
        self.brings(s, up(64.0, V(0.14, 0.46, 0.0)), self.b(4.6), self.b(4.6) - self.fist.t, Ease::Soft, [0.20, 0.45, 0.0]);
        self.master(s, self.b(4.4), 1.6, self.p(0.42, 2.44, 0.02), hits, Ease::Soft);
        for q in ["jaw.a", "jaw.b"] { s.go(self.id(q), Dof::Z, 0.0, 0.3, 0.0, Ease::Soft); }
        // (a cup, held out to it: the sixth is for that)
        let cup = self.id("cup");
        let offered = !axe;
        let held = 5usize;
        let high = 19.0f32;
        let at = up(high, Vec3::ZERO).transform_point3(tip) + V(-0.015, -0.03, 0.0);
        if offered {
            let g1 = self.c.g[1];
            let lies = g1.edge(V(0.0, -0.035, 0.0), V(1.0, 0.0, 0.0), V(0.0, -0.5, -0.85));
            let x = Affine3A::from_translation(at);
            let t = self.b(6.0 + 2.0 * held as f32);
            self.c.free[1] = false;
            self.c.shape(s, 1, t - beats(5.0), 0.5, &hands::pinch(0.055));
            s.rides(self.rig, cup, 0.0, 0.0, Spot::On(self.c.chest, V(0.10, -0.02, -0.16)), Quat::IDENTITY, Ease::Line, [0.0; 3]);
            s.shown(cup, t - beats(4.2), 0.10, true);
            g1.has(s, self.rig, cup, lies, t - beats(4.2));
            self.c.brings(s, 1, t - beats(2.0), beats(2.0), lies, x, Ease::Soft);
            // (it stays where it was held, for as long as it takes to see that there is only half of it left)
            s.shown(cup, t + 0.01, 0.02, false);
            s.sound(t + 0.01, "arm.mill.glass", Spot::At(at), 0.8, 1.2);
            s.fx(t + 0.01, 0.12, Fx::Shards, Spot::At(at), [-0.8, 0.6, 0.2], 0.9);
            self.c.looks(s, t + 1.2, 0.9, at, 6.0);
            self.c.shape(s, 1, t + 2.6, 0.6, &hands::REST);
            self.c.free[1] = true;
            self.c.h[1].t = self.c.h[1].t.max(t + 2.6);
            let w = super::customer::hanging(true, 0.0);
            self.c.glove(s, 1, t + 3.9, 1.2, w, Ease::Soft);
        }
        let sound = if axe { "arm.mill.crack" } else { "arm.mill.whip" };
        for i in 0..11usize {
            let t = self.b(6.0 + 2.0 * i as f32);
            let alone = i >= 8;
            let cupped = offered && i == held;
            let top = s.dice.range(56.0, 76.0) + if i == 10 { 14.0 } else { 0.0 };
            let to = if cupped { high } else { on };
            let (dx, dz) = if alone { (0.0, 0.0) } else { (s.dice.range(-0.05, 0.05), s.dice.range(-0.04, 0.04)) };
            let lift = V(0.10, if alone { 0.0 } else { s.dice.range(0.30, 0.46) }, 0.0);
            let from = if cupped { on.max(high + 8.0) } else { top };
            if !alone {
                // (up behind it, a moment, and down: faster than one had thought)
                self.brings(s, up(from, lift), t - 0.34, 0.95, Ease::Soft, [0.0; 3]);
                self.brings(s, up(to, V(dx, 0.0, dz)), t, 0.17, Ease::In, [0.0; 3]);
                self.fist.t = t + 0.16;
            } else {
                let x = |deg: f32| up(deg, Vec3::ZERO);
                let lay = |s: &mut Score, t: f32, long: f32, deg: f32, e: Ease| { let (_, q, p) = x(deg).to_scale_rotation_translation(); s.lay(self.i, t, long, Spot::At(p), q, e, [0.0; 3]); };
                // (in so many short pieces that it goes round the iron, and not across)
                let t1 = t - beats(1.35);
                let long = beats(0.85);
                let n = 8;
                for k in 0..n { let v = Ease::Soft.at((k + 1) as f32 / n as f32); lay(s, t1 + long * k as f32 / n as f32, long / n as f32, on + (top - on) * v, Ease::Line); }
                for k in 0..4 { let v = ((k + 1) as f32 / 4.0).powi(2); lay(s, t - 0.17 + 0.0425 * k as f32, 0.0425, top + (on - top) * v, Ease::Line); }
                s.hum_to(t1, long, "arm.on.mill.tremble", Spot::Thing(self.i, Vec3::ZERO), [0.3, 0.6], [0.8, 1.2]);
                s.sound(t1, "arm.mill.strain", Spot::At(c), 0.5, 1.2);
            }
            let at = up(to, V(dx, 0.0, dz)).transform_point3(tip);
            let hard = if i == 10 { 1.0 } else { 0.75 };
            s.sound(t, sound, Spot::At(at), hard, 0.94 + 0.03 * (i % 4) as f32);
            if !cupped {
                s.fx(t, 0.10, Fx::Shards, Spot::At(at), [-0.5, 0.9, -0.3], if axe { 0.7 } else { 0.4 });
                s.fx(t, 0.25, Fx::Dust, Spot::At(at), [0.0, 0.8, 0.0], 0.6);
                if axe { s.fx(t, 0.06, Fx::Sparks, Spot::At(at), [-0.8, 0.7, 0.0], 0.6); s.cue(t, What::Jolt(0.03)); }
            }
            if i % 3 == 1 && !alone { let v = s.dice.range(0.30, 0.55); self.reads(s, t, v); }
            if i == 7 {
                // ---- the shaft falls into the iron; the iron shuts; and the fist opens, and is taken away
                let gap = if axe { 0.092 } else { 0.026 };
                for (q, z) in [("jaw.a", 1.0f32), ("jaw.b", -1.0)] { s.go(self.id(q), Dof::Z, t + 0.25, 0.35, z * (JAW - gap), Ease::Oil); }
                s.sound(t + 0.60, "arm.mill.clamp", Spot::At(c), 0.7, 0.8);
                let (_, q, p) = up(on, Vec3::ZERO).to_scale_rotation_translation();
                s.lay(self.i, t + 0.45, 0.10, Spot::At(p), q, Ease::Soft, [0.0; 3]);
                self.lets_go(s, up(on, V(dx, 0.0, dz)), t + 0.62);
                let mut h = self.fist;
                s.open(&h, 1.0, 0.3, Ease::Soft);
                let away = self.p(1.02, 1.72, 0.30);
                s.point(&h, Way::Dir(V(-0.45, -0.86, 0.1).normalize()), 0.7);
                s.to(&mut h, Spot::At(away), 0.7, Ease::Soft);
                self.fist = h;
                self.master(s, t + 1.6, 1.0, self.p(0.40, 2.30, 0.12), c, Ease::Soft);
                talks(s, t + 1.0, Voice::Head, "nobody holds it");
                s.cue(t + 1.8, What::Dread(0.5));
            }
            if i == 9 { self.c.looks(s, t + 0.4, 0.8, c + V(0.0, 0.2, 0.0), 5.0); }
        }
        talks(s, self.b(26.7), Voice::Watcher, "by itself");
        s.cue(self.b(27.0), What::Dread(0.4));
        // ---- it goes on trembling for a while, as a dog does that has been called back
        let u = self.b(26.0) + 0.25;
        for k in 0..14 { let (_, q, p) = up(on + if k % 2 == 0 { 1.6 } else { 0.2 } * (1.0 - k as f32 / 14.0), Vec3::ZERO).to_scale_rotation_translation(); s.lay(self.i, u + 0.11 * k as f32, 0.11, Spot::At(p), q, Ease::Line, [0.0; 3]); }
        s.hum_to(u, 1.7, "arm.on.mill.tremble", Spot::At(c), [0.5, 0.05], [1.2, 0.8]);
        let e = self.stands_by(s, self.b(27.2), self.p(-0.56, 0.0, 1.06), -72.0);
        self.c.folds(s, e, 0.5);
        let rests = up(on, Vec3::ZERO);
        self.takes(s, self.b(28.6), 1.9, rests, "arm.mill.clamp");
        for q in ["jaw.a", "jaw.b"] { s.go(self.id(q), Dof::Z, self.fist.t, 0.3, 0.0, Ease::Oil); }
        self.brings(s, up(on + 14.0, V(0.05, 0.40, 0.0)), self.b(29.6), beats(0.9), Ease::Soft, [0.0; 3]);
        let e = self.lays(s, self.b(31.4), beats(1.8));
        let again = self.again;
        let t = self.verdict(s, e + 0.2, again, 3);
        t + beats(1.7)
    }
    // (the rest of them have the Customer at work: `proof_tries.rs`)

    /// Something small goes its own way meanwhile, two or three times, and never when it did the last time: a drop off a rib, on the brim of a hat; sand that runs out of the butt; a hose in the wall that swallows.
    fn goes_astray(&self, s: &mut Score) {
        let first = s.dice.below(4);
        for k in 0..2 + s.dice.below(2) {
            let t = self.b(s.dice.range(1.0, 26.0));
            let wall = self.p(s.dice.range(-2.4, 2.4), 1.6, 2.6);
            match (first + k) % 4 {
                0 => { let hat = Spot::On(self.id("cust.hat"), V(0.04, 0.09, -0.06)); s.sound(t, "arm.mill.drip", hat, 0.30, 1.2); s.fx(t, 0.06, Fx::Oil, hat, [0.0, 0.5, 0.0], 0.15); }
                1 => s.sound(t, "arm.mill.crumble", Spot::At(V(end(self.sp) + 0.4, 0.5, LANE[1])), 0.30, 0.9),
                2 => s.sound(t, "arm.mill.swallow", Spot::At(wall), 0.35, 0.7),
                _ => s.sound(t, "arm.mill.joint", Spot::At(self.p(0.3, 4.6, 1.2)), 0.30, 0.6),
            }
        }
    }
    /// Nothing is to be tried: it stands here because there is a stand here.
    fn looks_on(&mut self, s: &mut Score) -> f32 {
        // (what wants the long hall is not tried in a short one: whoever sends it here all the same sees a hat lifted, on the beat on which there it is shot)
        let sent = self.j.option < 2;
        let long = if sent { 30.0 } else if self.j.much > 1.5 { self.j.much } else { 20.0 };
        let e = self.stands_by(s, self.b(0.5), self.p(1.62, 0.0, 0.46), 62.0);
        self.c.folds(s, e, 0.6);
        let who = self.q.there([-0.6, 1.3, 0.0]);
        self.c.looks(s, e, 0.9, who, 5.0);
        self.master(s, self.b(3.0), 1.8, self.p(0.10, 2.10, 0.02), who, Ease::Soft);
        let mut t = self.b(6.0);
        while t < self.b(long) - 3.0 {
            let to = if s.dice.chance(0.5) { self.q.there([0.4, 1.2, 0.0]) } else { self.p(s.dice.range(-3.0, 3.0), 1.6, -5.0) };
            let (a, b) = (s.dice.range(0.0, 0.3), s.dice.range(2.10, 2.40));
            self.master(s, t, 1.8, self.p(0.14 + a, b, 0.04), to, Ease::Soft);
            t += s.dice.range(2.4, 5.0);
        }
        // (it lifts its hat to whoever is sitting there)
        if sent || self.q.trunk || self.q.she { let t = if sent { self.b(27.0) - 0.64 } else { self.b(long * 0.55) }; let e = self.c.tips_hat(s, t); self.c.busy = e + 1.0; }
        talks(s, self.b(long * 0.4), Voice::Head, "nothing for us");
        self.b(long)
    }
}
/// Somebody says something. (Only what is heavy falls on the beat; whoever talks does not.)
fn talks(s: &mut Score, t: f32, who: Voice, about: &'static str) {
    let t = t + s.dice.range(0.0, 0.26);
    s.say(t, who, about);
}
#[path = "proof_tries.rs"]
mod tries;
