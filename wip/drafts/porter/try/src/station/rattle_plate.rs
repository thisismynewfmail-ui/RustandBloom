//! How whoever has just been weighed gets through the row behind the Intake: standing, on a round plate that runs in a slot along the floor. The same at every machine of the row, so
//! that whoever builds one can begin with them where they stand.
//!
//! The slot goes along x, in front of the machine: in at +x ([`IN`]), out at -x ([`OUT`]). On the way they look where they go, and so everybody sees what is done to the one before them.
//! In the middle ([`AT`]) the plate turns, and they have their face to the hall. Their feet are together in a shoe of felt, which shuts as they are set down in it and stays shut all the
//! way; two posts come up out of the plate with a cuff for each wrist, if the machine wants them ([`Plate::cuffs`]).
//!
//! The plate that is in the machine belongs to the machine (parts called `plate`, `plate.*`); the one on the way is not drawn meanwhile. Whatever is fastened to `plate` goes with them,
//! turns with them, and is shaken with them.

use super::*;
use crate::body::{Part, J};
use crate::kit::{Id, F, P3};
use crate::paint::{Ramp, Stuff, Weave};
use crate::rig::{Heeds, Reach, Rests, Spot, Way};
use crate::score::{Deed, Dof, Ease, What};
use crate::stuff as S;
use glam::{Affine3A, Quat};

/// How high their soles are over the floor, and how far before the middle of the machine the slot runs.
pub const HIGH: f32 = 0.14;
pub const SLOT: f32 = -0.55;
/// Where they come in, where they stand, where they leave.
pub const IN: P3 = [2.30, HIGH, SLOT];
pub const AT: P3 = [0.0, HIGH, SLOT];
pub const OUT: P3 = [-2.30, HIGH, SLOT];
/// Where the things leave: on to the belt that runs along the wall, for all of the row.
pub const BELT: P3 = [-2.30, 0.80, 1.95];
/// So wide is the plate, from its middle.
pub const R: f32 = 0.46;
/// So far to either side of the middle their ankles are, for whoever is 1.65 m tall.
pub const ANKLE: f32 = 0.060;
/// So much lower is everything about somebody of 1.65 m who has no legs: they do not stand on it, they sit.
pub const SITS: f32 = 0.66;

const FELT: Ramp = [0x241D18, 0x382E26, 0x504237, 0x6A594B, 0x857262, 0xA18E7C];
const GREY: Ramp = [0x1A1A1C, 0x29292B, 0x3B3A3B, 0x504E4D, 0x676462, 0x827E7A];
/// Felt: it drinks the light, and has no edge.
pub fn felt(black: bool) -> Stuff {
    Stuff::new(if black { GREY } else { FELT }, Weave::Cast).run(0.0).polish(0.02).edge(0.25).grain(0.9)
}

/// Its parts, by number.
#[derive(Clone, Copy, Debug)]
pub struct Plate {
    pub plate: Id,
    /// the halves of the shoe, theirs left and right
    pub shoe: [Id; 2],
    /// what stands up out of the plate beside them, and the cuff at the head of it: theirs left and right
    pub posts: [Id; 2],
    pub cuffs: [Id; 2],
    /// the half of each cuff that opens
    pub snaps: [Id; 2],
}

/// The slot, and the plate in it. Call it before whatever is to be fastened to `plate`.
pub fn build(k: &mut Bench, s: &Spec) {
    let black = s.house == 1;
    let brass = if black { S::STEEL } else { S::BRASS };
    // ---- the slot: two strips of steel, and a chain between them that has been worn bright
    for z in [-0.215f32, 0.215] {
        k.cube([0.0, 0.0175, SLOT + z], [4.60, 0.035, 0.29], S::PLATE_DARK).clad(F::Top, S::TREAD);
        k.cube([0.0, 0.030, SLOT + z * 0.36], [4.60, 0.030, 0.030], S::STEEL);
    }
    k.cube([0.0, 0.008, SLOT], [4.60, 0.016, 0.13], S::OIL);
    k.row([-2.22, 0.018, SLOT], [2.22, 0.018, SLOT], 38, |k, i| { k.cube([0.0; 3], if i % 2 == 0 { [0.085, 0.012, 0.050] } else { [0.085, 0.022, 0.022] }, S::STEEL); });
    // ---- the plate
    let p = k.bone("plate", AT);
    k.on(p, |k| disc(k, s, brass));
    k.socket("in", IN, [-1.0, 0.0, 0.0]);
    k.socket("out.0", OUT, [-1.0, 0.0, 0.0]);
}
/// A plate as it is on the way from one machine to the next, their soles at nought, looking to -z: for whoever draws the way. (Its parts are called as in a machine.)
pub fn disc(k: &mut Bench, s: &Spec, brass: Stuff) {
    let black = s.house == 1;
    let cast = if black { S::BLACK_IRON } else { S::BONE };
    let soft = felt(black);
    // a disc with a rim of rubber; it is worn down round the shoe, by whoever has shifted from one foot to the other
    k.lathe([0.0, -0.088, 0.0], [0.0, 1.0, 0.0], &[[0.17, 0.0], [0.40, 0.012], [0.445, 0.028], [0.445, 0.070]], 20, S::IRON);
    k.lathe([0.0, -0.066, 0.0], [0.0, 1.0, 0.0], &[[R - 0.012, 0.0], [R, 0.010], [R, 0.040], [R - 0.012, 0.050]], 20, S::RUBBER);
    k.lathe([0.0, -0.030, 0.0], [0.0, 1.0, 0.0], &[[0.442, 0.0], [0.442, 0.022], [0.425, 0.028]], 20, if black { S::PLATE_DARK } else { S::ENAMEL.rust(0.10, 6.0) }).clad(F::Top, S::TREAD);
    k.ring([0.0, -0.002, 0.0], 12, 0.408, |k, _| k.bolt([0.0; 3], [0.0, 1.0, 0.0], 0.013, brass));
    // the dog that the chain has hold of
    k.tube([0.0, -0.105, 0.0], [0.0, -0.080, 0.0], 0.075, 8, S::IRON);
    // what one stands on, and the two halves that shut round it
    k.loft(&[([0.0, -0.003, 0.0], [0.30, 0.38], 3.0), ([0.0, 0.0, 0.0], [0.29, 0.37], 3.0)], [0.0, 1.0, 0.0], 12, soft.lit(0.7));
    for (n, x) in [("plate.shoe.l", -1.0f32), ("plate.shoe.r", 1.0)] {
        k.part(n, [x * 0.02, 0.0, 0.0], |k| {
            let q = |a: f32, b: f32, c: f32| Vec3::new(x * (a - 0.02), b, c);
            k.gut(&[(q(0.022, 0.036, 0.120), 0.034), (q(0.085, 0.040, 0.112), 0.040), (q(0.146, 0.040, 0.040), 0.043), (q(0.152, 0.036, -0.070), 0.040), (q(0.118, 0.032, -0.175), 0.036), (q(0.022, 0.030, -0.215), 0.032)], 8, soft);
            // what it runs on, and a stud
            k.cube([x * 0.155, 0.004, -0.02], [0.13, 0.012, 0.035], S::STEEL);
            k.bolt([x * 0.165, 0.052, -0.02], [x, 0.35, 0.0], 0.012, brass);
        });
    }
    // a strap over both insteps, on the one half; it finds its buckle on the other
    k.part("plate.strap", [-0.118, 0.066, -0.078], |k| { k.gut(&[(Vec3::ZERO, 0.007), (Vec3::new(0.050, 0.030, 0.004), 0.008), (Vec3::new(0.118, 0.040, 0.004), 0.008), (Vec3::new(0.186, 0.030, 0.004), 0.008), (Vec3::new(0.236, 0.0, 0.0), 0.007)], 5, S::HIDE); k.cube([0.214, 0.018, 0.002], [0.030, 0.012, 0.034], brass); });
    // ---- the posts: one at either hand, and a cuff at the head of each
    for (i, x) in [-1.0f32, 1.0].into_iter().enumerate() {
        k.tube([x * 0.262, -0.02, 0.015], [x * 0.262, 0.016, 0.015], 0.030, 8, cast);
        k.part(POST[i], [x * 0.262, 0.0, 0.015], |k| { k.tube([0.0, -0.01, 0.0], [0.0, 0.70, 0.0], 0.0125, 6, S::ROD); });
        k.part(CUFF[i], [x * 0.262, 0.70, 0.015], |k| {
            k.lathe([0.0, -0.055, 0.0], [0.0, 1.0, 0.0], &[[0.016, 0.0], [0.024, 0.012], [0.018, 0.040], [0.022, 0.060]], 7, brass);
            // half of it is fast, and lined; the other half shuts
            shell(k, x, 1.0, brass, soft);
            k.part(SNAP[i], [0.0, 0.0, 0.052], |k| k.moved([0.0, 0.0, -0.052], |k| shell(k, x, -1.0, brass, soft)));
        });
    }
}
/// Half a cuff: a wrist goes through it from above. `f`: 1 the half behind, -1 the one before.
fn shell(k: &mut Bench, x: f32, f: f32, brass: Stuff, soft: Stuff) {
    let ring = |r: f32, t: f32| -> Vec<(Vec3, f32)> { (0..=5).map(|i| { let a = std::f32::consts::PI * (i as f32 / 5.0); (Vec3::new(a.cos() * r * x, 0.0, a.sin() * r * f), t) }).collect() };
    for y in [-0.020f32, 0.020] { k.moved([0.0, y, 0.0], |k| { k.gut(&ring(0.052, 0.0085), 5, brass); }); }
    k.gut(&ring(0.043, 0.017), 6, soft);
}
const POST: [&str; 2] = ["plate.post.l", "plate.post.r"];
const CUFF: [&str; 2] = ["plate.cuff.l", "plate.cuff.r"];
const SNAP: [&str; 2] = ["plate.snap.l", "plate.snap.r"];

/// What one of them does by itself, one thing after another (`act`), and when somebody comes near (`notice`): as long as nobody asks anything of it. When there is work it lets go of that
/// within a second, and it takes it up again once they have gone. What an act moves and a job as well would otherwise be moved twice as far. Call it when the habit has said how everything
/// is at rest, for that is what it goes back to.
#[allow(clippy::too_many_arguments)]
pub fn plays(rig: &Rig, s: &Spec, p: &mut Pose, n: &Now, id: &str, secs: f32, act: &dyn Fn(&mut Score, u64), notice: &dyn Fn(&mut Score)) {
    let k = idle(n);
    if k <= 0.0 { return; }
    let plays = |p: &mut Pose| { idle::acts(rig, s, p, n, id, secs, act); idle::notices(rig, s, p, n, id, notice); };
    if std::env::var_os("OLD").is_some() { if n.t.is_none() { plays(p); } return; } // PRIVATE
    if k >= 1.0 { plays(p); return; }
    // (how it would be if nobody asked anything of it, and as much of that as is left)
    let mut q = p.clone();
    plays(&mut q);
    for i in 0..q.slide.len() {
        p.slide[i] = p.slide[i].lerp(q.slide[i], k);
        p.turn[i] = p.turn[i].slerp(q.turn[i], k);
        p.grow[i] = p.grow[i].lerp(q.grow[i], k);
        p.heat[i] += (q.heat[i] - p.heat[i]) * k;
    }
    for (l, v) in p.lamp.iter_mut().zip(&q.lamp) { *l += (v - *l) * k; }
    for (i, r) in q.reach.iter().enumerate() {
        let Some(r) = r else { continue };
        // (an arm the job has no use for goes back to where it hangs)
        let a = &rig.arms[i];
        let (on, x) = (rig.bones[a.foot as usize].on, rig.bones[a.foot as usize].rest);
        let (at, way) = (Spot::On(on, x.transform_point3(a.home.0)), Way::With(on, x.transform_vector3(a.home.1)));
        let hangs = Reach { from: at, to: at, mix: 1.0, arc: Vec3::ZERO, way: (way, way, 1.0), roll: 0.0, open: 0.4, shake: Vec3::ZERO };
        p.was[i] = Some((p.reach[i].unwrap_or(hangs), 1.0 - k));
        p.reach[i] = Some(*r);
    }
    for (c, o) in p.cords.iter_mut().zip(&q.cords) {
        if let Some(l) = o.long { c.long = Some(c.long.map_or(l, |w| w + (l - w) * k)); }
        c.live += (o.live - c.live) * k;
        if o.wave[1] != 0.0 { c.wave = [o.wave[0], o.wave[1] * k]; }
    }
    // (what hung on nothing, or on somebody, comes home from there)
    for r in q.rides {
        let was = p.rides.iter().find(|w| w.0 == r.0).map(|w| w.1).unwrap_or_else(|| {
            let b = &rig.bones[r.0 as usize];
            let (_, turn, at) = b.rest.to_scale_rotation_translation();
            let still = (Spot::On(b.on, at), turn);
            Rests { from: still, to: still, mix: 1.0, arc: Vec3::ZERO, grow: 1.0 }
        });
        p.rides.retain(|w| w.0 != r.0);
        p.rode.push((r.0, was, 1.0 - k));
        p.rides.push(r);
    }
    let had = p.heeds.len();
    p.heeds.extend(q.heeds.into_iter().skip(had).map(|h| Heeds { much: h.much * k, ..h }));
    p.says = q.says;
}
/// What the plate does by itself: call it in the machine's habit. With nobody in the machine there is none.
pub fn habit(rig: &Rig, p: &mut Pose, n: &Now) {
    if n.t.is_none() { p.grow[rig.bone("plate") as usize] = Vec3::splat(GONE); }
}

impl Plate {
    pub fn of(rig: &Rig) -> Plate {
        let b = |n: &str| rig.bone(n);
        Plate { plate: b("plate"), shoe: [b("plate.shoe.l"), b("plate.shoe.r")], posts: POST.map(b), cuffs: CUFF.map(b), snaps: SNAP.map(b) }
    }
    /// How large they are, 1 for 1.65 m.
    pub fn big(j: &Job) -> f32 {
        (j.tall / 1.65).clamp(0.5, 2.0)
    }
    /// How much lower than on whoever stands everything about them is ([`SITS`]), for 1.65 m.
    pub fn low(j: &Job) -> f32 {
        if j.has & (Part::LegL.bit() | Part::LegR.bit()) == 0 { SITS } else { 0.0 }
    }
    /// They stand in the shoe, wherever the plate is and however it is turned: seat, feet, floor. `stoop` lets them down in the knees, as people stand who are being shaken.
    pub fn stands(&self, s: &mut Score, j: &Job, t: f32, long: f32, stoop: f32) -> f32 {
        let k = Self::big(j);
        let on = |p: P3| Spot::on(self.plate, p);
        let end = s.seat(0, t, long, on([0.0, (0.770 - Self::low(j)) * k - stoop, 0.012]), Quat::IDENTITY, Ease::Soft);
        s.floor(0, t, Some(on([0.0; 3])));
        for (a, x) in [(J::AnkleL, -1.0f32), (J::AnkleR, 1.0)] { s.pin(0, a, t, long, on([x * ANKLE * k.min(1.25), 0.081 * k, 0.0]), 1.0, Ease::Soft); }
        end
    }
    /// They come along the slot, looking where they go, and the plate turns with them on the last of it. Says when they stand still, their face to the hall. The first thing in a score.
    pub fn comes(&self, s: &mut Score, rig: &Rig, j: &Job) -> f32 {
        let _ = rig;
        self.stands(s, j, 0.0, 0.0, 0.0);
        s.fight(0, 0.0, 0.1, (j.fight * 0.8).max(if j.awake { 0.10 } else { 0.0 }));
        for q in self.posts { s.set(q, Dof::Long, -0.985); }
        for q in self.cuffs { s.set(q, Dof::Size, -1.0); }
        let secs = s.dice.range(2.7, 3.7) * (1.0 + 0.25 * j.cruel);
        let e = *s.dice.pick(&[Ease::Oil, Ease::Oil, Ease::Soft, Ease::Notch(4)]);
        s.set(self.plate, Dof::X, IN[0] - AT[0]);
        s.set(self.plate, Dof::RY, 90.0);
        s.go(self.plate, Dof::X, 0.0, secs, 0.0, e);
        let turn = secs * s.dice.range(0.34, 0.5);
        let t = s.go(self.plate, Dof::RY, secs - turn * 0.6, turn, 0.0, Ease::Soft);
        let at = Spot::on(self.plate, [0.0, -0.08, 0.0]);
        s.hum(0.0, secs, "arm.on.mill.chainrun", at, 0.35, 0.9);
        s.hum(secs - turn * 0.6, turn, "arm.on.mill.ringgear", at, 0.35, 1.1);
        s.sound(secs, "arm.mill.carrier_stop", at, 0.5, 1.15);
        s.cue(secs, What::Jolt(0.03));
        t.max(secs)
    }
    /// The plate turns so that they look so many degrees round (0 to the hall, 90 the way they go, -90 back at those who come after them, 180 to the wall).
    pub fn turns(&self, s: &mut Score, t: f32, long: f32, deg: f32) -> f32 {
        let at = Spot::on(self.plate, [0.0, -0.08, 0.0]);
        s.hum(t, long, "arm.on.mill.ringgear", at, 0.4, 0.9);
        let t = s.go(self.plate, Dof::RY, t, long, deg, Ease::Oil);
        s.sound(t, "arm.mill.pawl", at, 0.4, 1.0);
        t
    }
    /// The posts come up and have them by the wrists: both (`None`) or one, 0 their left, 1 their right. Says when it is so. Their hands hang at their sides then.
    pub fn cuffs(&self, s: &mut Score, j: &Job, t: f32, side: Option<usize>) -> f32 {
        let k = Self::big(j);
        let mut end = t;
        for i in (0..2).filter(|i| side.is_none_or(|q| q == *i)) {
            // (a cuff for an arm that is not there stays down)
            if j.has & [Part::ArmL, Part::ArmR][i].bit() == 0 { continue; }
            let x = [-1.0f32, 1.0][i];
            let t = t + s.dice.range(0.0, 0.25);
            let (high, out) = ((0.712 - Self::low(j)).max(0.10) * k, 0.206 * k + 0.050 - 0.262);
            let up = s.dice.range(0.55, 0.8);
            s.go(self.cuffs[i], Dof::Size, t, 0.02, 0.0, Ease::Line);
            for q in [self.posts[i], self.cuffs[i]] { s.go(q, Dof::X, t, 0.05, x * out, Ease::Line); }
            s.go(self.cuffs[i], Dof::Y, t - 0.01, 0.01, -0.62, Ease::Line);
            s.go(self.snaps[i], Dof::RX, t - 0.01, 0.01, -80.0, Ease::Line);
            s.go(self.posts[i], Dof::Long, t, up, (high - 0.05) / 0.70 - 1.0, Ease::Oil);
            s.go(self.cuffs[i], Dof::Y, t + 0.001, up, high - 0.70, Ease::Oil);
            s.hum(t, up, "arm.on.mill.ram", Spot::on(self.cuffs[i], [0.0; 3]), 0.25, 1.5);
            let q = s.pin(0, [J::WristL, J::WristR][i], t + up * 0.5, up * 0.5, Spot::on(self.cuffs[i], [0.0; 3]), 1.0, Ease::Soft);
            let q = s.go(self.snaps[i], Dof::RX, q - 0.04, 0.14, 0.0, Ease::Hit);
            s.sound(q, "arm.mill.cuff", Spot::on(self.cuffs[i], [0.0; 3]), 0.5, 1.1);
            end = end.max(q);
        }
        end
    }
    /// They have their hands back, or one of them; and the posts go down again.
    pub fn uncuffs(&self, s: &mut Score, t: f32, side: Option<usize>) -> f32 {
        let mut end = t;
        for i in (0..2).filter(|i| side.is_none_or(|q| q == *i)) {
            // (whoever has never been in it is not let go of)
            if s.now(self.cuffs[i], Dof::Size, t) < -0.5 { continue; }
            let t = t + s.dice.range(0.0, 0.2);
            s.sound(t, "arm.mill.unlatch", Spot::on(self.cuffs[i], [0.0; 3]), 0.45, 1.1);
            let q = s.go(self.snaps[i], Dof::RX, t, 0.16, -80.0, Ease::Snap);
            let w = [J::WristL, J::WristR][i];
            if let Some(at) = s.pinned(0, w) { s.pin(0, w, t + 0.08, 0.35, at, 0.0, Ease::Soft); }
            s.go(self.posts[i], Dof::Long, q + 0.15, 0.55, -0.985, Ease::Oil);
            let q = s.go(self.cuffs[i], Dof::Y, q + 0.15, 0.55, -0.62, Ease::Oil);
            s.go(self.cuffs[i], Dof::Size, q - 0.02, 0.04, -1.0, Ease::Line);
            end = end.max(q);
        }
        end
    }
    /// They are turned the way the slot goes, and off they go, to the next. The last thing in a score. Says when it is over.
    pub fn goes(&self, s: &mut Score, rig: &Rig, j: &Job, t: f32) -> f32 {
        let _ = (rig, j);
        let t = self.uncuffs(s, t, None);
        let at = Spot::on(self.plate, [0.0, -0.08, 0.0]);
        // (whoever is up is let down first)
        let t = if s.now(self.plate, Dof::Y, t).abs() > 0.005 { s.go(self.plate, Dof::Y, t, 0.7, 0.0, Ease::Oil) } else { t };
        let turn = s.dice.range(0.7, 1.1);
        s.hum(t, turn, "arm.on.mill.ringgear", at, 0.35, 1.0);
        s.go(self.plate, Dof::RY, t, turn, 90.0, *s.dice.clone().pick(&[Ease::Soft, Ease::Oil, Ease::Snap]));
        let go = t + turn * 0.6;
        let secs = s.dice.range(2.3, 3.1);
        s.hum(go, secs, "arm.on.mill.chainrun", at, 0.35, 0.95);
        s.sound(go, "arm.mill.switch_rail", at, 0.35, 1.2);
        let t = s.go(self.plate, Dof::X, go, secs, OUT[0] - AT[0], *s.dice.clone().pick(&[Ease::Oil, Ease::Soft]));
        s.deed(t, Deed::Pass(0));
        s.end(t + 0.05);
        t + 0.05
    }
    /// Where a place on them is in the room, as long as the plate stands in the middle and is turned by `deg`: `p` as on somebody of 1.65 m who stands at nought and looks to -z. (Whoever has
    /// no legs has it lower.)
    pub fn place(j: &Job, deg: f32, p: P3) -> Vec3 {
        let p = [p[0], if Self::low(j) > 0.0 { (p[1] - Self::low(j)).max(0.06) } else { p[1] }, p[2]];
        Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), AT.into()).transform_point3(Vec3::from(p) * Self::big(j))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Figure, WHOLE};
    use crate::check::{about_them, moment};
    use crate::score::What;

    /// Whoever comes along the row: how tall, what is on them, with what about them.
    fn who(n: u64) -> (Figure, [Thing; THINGS]) {
        let v: [(f32, u8, &[&str]); 8] = [
            (1.65, WHOLE, &["key"]),
            (3.00, WHOLE, &["letter", "coins", "watch"]),
            (0.95, WHOLE, &["needle", "photo", "key", "coins", "letter", "watch", "needle", "knife"]),
            (1.80, WHOLE & !Part::ArmL.bit(), &["sack", "needle"]),
            (1.60, 0b001111, &["bottle", "book"]),
            (2.30, WHOLE & !Part::ArmR.bit(), &["rifle", "bag", "arm", "head", "ore", "sack", "loaf", "hammer"]),
            (1.70, 0b000011, &["key", "apple"]),
            (1.50, WHOLE, &[]),
        ];
        let (tall, has, what) = v[n as usize % 8];
        let mut things = [Thing::default(); THINGS];
        for (q, w) in things.iter_mut().zip(what) { *q = Thing { to: 1, ..Thing::common(w) }; }
        (Figure { has, ..Figure::new(tall) }, if n >= 8 { about_them(n) } else { things })
    }
    fn job(o: u8, n: u64) -> (Job, Figure) {
        let (fig, things) = who(n);
        (Job { option: o, seed: n * 977 + 5, has: fig.has, tall: fig.build.tall, grade: 4, awake: n % 5 != 4, cruel: (n % 3) as f32 / 2.0, fight: (n % 4) as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), things, place: (n % 8) as u8, ..Default::default() }, fig)
    }
    /// The machines of the row that are mine: which they are, and which of their options take one thing, and which none.
    const ROW: &[(&str, &[&str], &[&str])] = &[("porter", &[], &["back"]), ("magpie", &[], &["nest"])];

    /// Every thing somebody has about them is taken once: at a second at which the machine has it, and they have not; and by the end it has gone on to the belt, by its middle over the belt.
    #[test]
    fn every_thing_is_taken_once_while_the_machine_has_it_and_goes_on_to_the_belt() {
        let mut bad = vec![];
        for (id, one, none) in ROW {
            let m = by_id(id).expect("it is there");
            for house in 0..2 {
                let spec = Spec { long: 6.0, house, variant: house };
                let rig = m.bones(&spec);
                let on_them = |mut b: Id| loop { if rig.bones[b as usize].name == "plate" { return true } if b == crate::kit::BASE { return false } b = rig.bones[b as usize].on; };
                for (o, c) in m.options.iter().enumerate() {
                    for n in 0..12 {
                        let (j, fig) = job(o as u8, n);
                        let s = (m.score)(&rig, &spec, &j);
                        let name = format!("{id}:{}, {house}, {n}", c.id);
                        let there = j.things.iter().filter(|t| t.there()).count();
                        let mut had = 0;
                        for (i, t) in j.things.iter().enumerate() {
                            let i = i as u8;
                            let takes: Vec<f32> = s.cues.iter().filter(|c| c.what == What::Deed(Deed::Take(i))).map(|c| c.t).collect();
                            let outs: Vec<f32> = s.cues.iter().filter(|c| c.what == What::Deed(Deed::Out(i, 1))).map(|c| c.t).collect();
                            if !t.there() { if !takes.is_empty() || !outs.is_empty() { bad.push(format!("{name}: there is no {i}, and it is taken")); } continue; }
                            if takes.is_empty() && (none.contains(&c.id) || one.contains(&c.id)) { if !outs.is_empty() { bad.push(format!("{name}: {i} goes and has not been taken")); } continue; }
                            had += 1;
                            if takes.len() != 1 || outs.len() != 1 || outs[0] <= takes[0] { bad.push(format!("{name}: {i} is taken at {takes:?} and goes at {outs:?}")); continue; }
                            let (p, _, _) = moment(m, &spec, &rig, Some(&s), &fig, takes[0] + 0.001);
                            let r = &p.things[i as usize];
                            let hers = match r.to.0 { Spot::On(b, _) => !on_them(b), Spot::At(_) => true, _ => false };
                            if !hers || r.grow < 0.5 { bad.push(format!("{name}: at {:.2} {i} is taken, and is {:?}, {:.2} large", takes[0], r.to.0, r.grow)); }
                            let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, outs[0]);
                            let at = Vec3::from(f.things[i as usize].translation);
                            if !(1.72..=2.18).contains(&at.z) || !(0.78..=1.25).contains(&at.y) || at.x.abs() > 2.31 { bad.push(format!("{name}: {i} goes on to the belt at {at:.2}")); }
                            let (p, _, _) = moment(m, &spec, &rig, Some(&s), &fig, s.long - 0.01);
                            if p.things[i as usize].grow > 0.01 { bad.push(format!("{name}: {i} is still there at the end")); }
                        }
                        let want = if none.contains(&c.id) { 0 } else if one.contains(&c.id) { there.min(1) } else { there };
                        if had != want { bad.push(format!("{name}: {had} of {there} are taken")); }
                        if !(6.0..=75.0).contains(&s.long) { bad.push(format!("{name}: it takes {:.1} s", s.long)); }
                        if there == 0 && s.long > 32.0 { bad.push(format!("{name}: whoever has nothing stands there for {:.1} s", s.long)); }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
    /// Large and tiny, without an arm, without legs, asleep: no arm of the machine falls short, nothing jumps, whoever is held is held; in both houses, and in all that there are of it.
    #[test]
    fn nobody_is_too_large_or_too_small_for_the_row() {
        let mut bad = vec![];
        for (id, ..) in ROW {
            let m = by_id(id).expect("it is there");
            for v in 0..3u8 {
                let spec = Spec { long: 6.0, house: v % 2, variant: v };
                let rig = m.bones(&spec);
                for o in 0..m.options.len() {
                    for n in (v as u64..8).step_by(3) {
                        let (j, fig) = job(o as u8, n);
                        let s = (m.score)(&rig, &spec, &j);
                        let name = format!("{id}:{}, {v}, {n} ({:.2} m)", m.options[o].id, fig.build.tall);
                        let step = 1.0 / 15.0;
                        let mut last: Option<crate::rig::Frame> = None;
                        let mut said = 0;
                        for i in 0..(s.long / step) as usize {
                            let t = i as f32 * step;
                            let (_, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t);
                            for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.06) { if said < 3 { bad.push(format!("{name}: at {t:.2} arm {:?} stays {:.0} cm short", rig.arms[k].name, short * 100.0)); said += 1; } }
                            if let Some(l) = &last {
                                for (k, a) in rig.arms.iter().enumerate() { let far = (f.bones[a.tool as usize].translation - l.bones[a.tool as usize].translation).length(); if far > 1.3 && said < 3 { bad.push(format!("{name}: at {t:.2} arm {:?} jumps {far:.1} m", rig.arms[k].name)); said += 1; } }
                                for (k, (a, b)) in f.things.iter().zip(&l.things).enumerate() { let far = (a.translation - b.translation).length(); if far > 1.0 && said < 3 { bad.push(format!("{name}: at {t:.2} thing {k} jumps {far:.1} m")); said += 1; } }
                            }
                            last = Some(f);
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
    #[test]
    fn where_is_it() {
        let m = by_id("porter").expect("it is there");
        let spec = Spec { long: 6.0, house: 0, variant: 2 };
        let rig = m.bones(&spec);
        let (j, fig) = job(1, 2);
        let s = (m.score)(&rig, &spec, &j);
        for k in 0..16 { let t = 7.5 + k as f32 / 30.0; let (p, f, _) = moment(m, &spec, &rig, Some(&s), &fig, t); println!("{t:.2} {:.2} grow {:.2} {:?} -> {:?} {:.2}", f.things[7].translation, p.things[7].grow, p.things[7].from.0, p.things[7].to.0, p.things[7].mix); }
        for c in &s.cues { if let What::Deed(d) = c.what { println!("{:.2} {d:?}", c.t); } }
    }
    /// The belt behind them belongs to the house: nothing of a machine is in the way of what lies on it, and nobody in the row is run into by one.
    #[test]
    fn the_belt_and_the_slot_are_free() {
        let mut bad = vec![];
        for (id, ..) in ROW {
            let m = by_id(id).expect("it is there");
            for v in 0..3u8 {
                let spec = Spec { long: 6.0, house: v % 2, variant: v };
                let rig = m.rig(&spec);
                let mut p = rig.still();
                (m.habit)(&rig, &spec, &mut p, &Now { clock: 3.0, run: 3.0, rate: 1.0, awake: 1.0, seed: 1, ..Default::default() });
                let f = rig.solve(&p, &[]);
                let mut ways = std::collections::BTreeMap::new();
                for q in &rig.verts {
                    let w = f.bones[q.bone as usize].transform_point3(q.p);
                    if w.x.abs() > 2.36 || w.z.abs() > 2.26 || w.y > 4.45 { ways.insert((rig.bones[q.bone as usize].name.clone(), "out of the room"), w); }
                    if w.z > 1.64 && (0.47..1.68).contains(&w.y) { ways.insert((rig.bones[q.bone as usize].name.clone(), "in the way of the belt"), w); }
                    // (whoever comes along the slot is as wide as their plate, and as high as three metres)
                    if (w.z - SLOT).abs() < 0.36 && (0.06..2.9).contains(&w.y) && w.x.abs() > 0.5 { ways.insert((rig.bones[q.bone as usize].name.clone(), "in the way of whoever comes"), w); }
                }
                bad.extend(ways.into_iter().map(|((b, what), w)| format!("{id}, {v}: {b:?} is {what} at {w:.2}")));
            }
        }
        assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
    }
}
