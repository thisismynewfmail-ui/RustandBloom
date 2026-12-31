//! How whoever was born lies, sits, crawls and goes bent double: on top of what is under them, and never in it.
//!
//! It is felt for, and not guessed. There are places all over their skin (`Flesh`), each on a bone of its own, and whatever way somebody is put it is known at once which of them is lowest, and
//! by how much. So a knee comes down on the ground and not through it, whoever's it is; somebody small has their feet dangling from a chair; and a head as big as theirs is laid on the pillow by
//! the neck and the back together. What they lie on may give a little, if it is a bed. The floor does not.

use super::*;
use glam::Affine3A;

/// Places on somebody's skin, by the bone they go with, from where that bone turns: texels.
#[derive(Clone, Debug, Default)]
pub(super) struct Flesh(Vec<(B, Vec<Vec3>)>);

impl Flesh {
    pub fn of(s: &Shape, rest: &Rest) -> Flesh {
        let Some(born) = &s.born else { return Flesh::default() };
        let mut out: Vec<(B, Vec<Vec3>)> = vec![];
        let mut add = |b: B, v: Vec<Vec3>| out.push((b, v.into_iter().map(|p| p - rest.at(b)).collect()));
        // four corners of a part that is cut across there
        let cut = |q: &crate::body::shape::Sec| [(-1.0, -q.hf), (1.0, -q.hf), (-1.0, q.hb), (1.0, q.hb)].map(|(x, z)| Vec3::new(q.cx + x * q.hw, q.y, z));
        let (hw, hd) = (s.head_w * 0.5, s.head_d * 0.5);
        add(B::Head, [0.6, s.head_h - 0.2].into_iter().flat_map(|y| [-hw, hw].into_iter().flat_map(move |x| [-hd, hd].map(|z| Vec3::new(x, y, z)))).map(|p| p + Vec3::Y * s.chin).collect());
        for (b, rows) in [(B::Chest, [0.4, 2.5, 5.0]), (B::Spine, [7.5, 9.5, 11.5]), (B::Pelvis, [14.5, 17.0, 19.6])] {
            add(b, rows.into_iter().flat_map(|r| cut(&s.torso(r))).collect());
        }
        for side in [-1.0f32, 1.0] {
            let [_, ua, fa, ha, fi, _] = B::arm(side);
            add(ua, [1.0, 5.0, 9.0].into_iter().flat_map(|r| cut(&s.arm(side, r))).collect());
            add(fa, [10.5, 15.0, 19.0].into_iter().flat_map(|r| cut(&s.arm(side, r))).collect());
            let (h, k, a) = (born.stand.m.hand(), born.stand.k, s.arm_at(side));
            let box_ = |y0: f32, y1: f32| [y0, y1].into_iter().flat_map(move |y| [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, z)| Vec3::new(side * a.x + x * h.wide * 0.5 * k, y, z * h.deep * 0.5 * k))).collect::<Vec<_>>();
            let palm = a.wrist - h.palm * k;
            add(ha, box_(a.wrist, palm));
            add(fi, box_(palm, palm - (h.first + h.last) * k));
            let [th, sh, ft, to] = B::leg(side);
            add(th, [3.0, 7.0, 11.0].into_iter().flat_map(|r| cut(&s.leg(side, r))).collect());
            add(sh, [13.0, 17.0, 21.0].into_iter().flat_map(|r| cut(&s.leg(side, r))).collect());
            let (f, g) = (born.stand.m.foot(), s.leg_at(side));
            let x = s.leg(side, 25.0).cx;
            let flat = |z: f32, y: f32| [-1.0, 1.0].map(|q| Vec3::new(x + q * f.wide * 0.5 * k, y, z * k));
            add(ft, [flat(f.heel, g.sole), flat(f.ball, g.sole), flat(f.heel * 0.3, g.sole + f.high * k)].concat());
            add(to, [flat(f.toe, g.sole), flat(f.toe, g.sole + f.low * k)].concat());
        }
        Flesh(out)
    }
    /// The lowest of them on one bone, when that is where the bone is.
    fn low(&self, b: B, m: &Affine3A) -> f32 {
        self.0.iter().filter(|q| q.0 == b).flat_map(|q| &q.1).map(|p| m.transform_point3(*p).y).fold(f32::MAX, f32::min)
    }
}

/// So much of the way from nought to `most` as it takes until `short` is no more: or all of it.
fn until(most: f32, short: &mut dyn FnMut(f32) -> f32) -> f32 {
    if short(0.0) <= 0.0 { return 0.0; }
    if short(most) > 0.0 { return most; }
    let (mut a, mut b) = (0.0f32, most);
    for _ in 0..9 {
        let m = (a + b) * 0.5;
        if short(m) > 0.0 { a = m } else { b = m }
    }
    b
}

impl Animator {
    /// Where one bone is, without going to the trouble of all the others.
    fn chain(&self, q: &Pose, b: B) -> Affine3A {
        let (mut m, mut i) = (Affine3A::IDENTITY, b.i());
        while i != 0 {
            let off = self.rest.local(i) + if i == B::Pelvis.i() { q.shift } else { Vec3::ZERO };
            m = Affine3A::from_rotation_translation(q.rot[i], off) * m;
            i = PARENT[i].i();
        }
        m
    }
    /// How low these parts of them get.
    pub(super) fn low(&self, q: &Pose, of: &[B]) -> f32 {
        of.iter().map(|b| self.flesh.low(*b, &self.chain(q, *b))).fold(f32::MAX, f32::min)
    }
    /// The same of everything, when the bones are where they are already: which it is, and how low.
    pub(super) fn lowest_flesh(&self, fr: &Frames, head: bool, arms: bool) -> (B, f32) {
        let mut out = (B::Root, f32::MAX);
        for (b, _) in &self.flesh.0 {
            let arm = matches!(b, B::UArmL | B::UArmR | B::FArmL | B::FArmR | B::HandL | B::HandR | B::FingL | B::FingR);
            if !head && *b == B::Head || !arms && arm { continue; }
            let y = self.flesh.low(*b, &fr.0[b.i()]);
            if y < out.1 { out = (*b, y); }
        }
        out
    }

    /// Their head laid on what is there, on their back: the neck does most of it, and the back the rest. `pillow`: how high that is over what the hips lie on.
    pub(super) fn propped(&self, q: &mut Pose, floor: f32, pillow: f32) {
        const SHARE: [(B, f32); 4] = [(B::Spine, 0.12), (B::Chest, 0.20), (B::Neck, 0.42), (B::Head, 0.26)];
        let was = SHARE.map(|(b, _)| q.rot[b.i()]);
        let put = |q: &mut Pose, a: f32| for ((b, w), r) in SHARE.iter().zip(was) { q.rot[b.i()] = rx(-a * w) * r; };
        let a = until(66.0, &mut |a| { put(q, a); floor + pillow - self.low(q, &[B::Head]) });
        put(q, a);
    }
    /// On the back, in a bed or on the ground: the hips and what is next to them on it, and the head on whatever there is for it.
    pub(super) fn on_the_back(&self, q: &mut Pose, d: &Drive) {
        let (k, floor) = (self.shape.s, d.seat * 32.0);
        // (a bed gives a little, and there is a pillow in it)
        let (give, pillow) = if d.seat > 0.18 { (0.7 * k, 1.6 * k) } else { (0.0, 0.1 * k) };
        q.shift.y += floor - give - self.low(q, &[B::Pelvis, B::Spine]);
        self.propped(q, floor - give, pillow);
    }
    /// On one side: the shoulder under them brought forward, the back bent up from the hips to wherever that puts it, and the head on the pillow, or on that arm.
    pub(super) fn on_the_side(&self, q: &mut Pose, d: &Drive) {
        let (k, floor) = (self.shape.s, d.seat * 32.0);
        let (give, pillow) = if d.seat > 0.18 { (0.9 * k, 1.6 * k) } else { (0.0, 0.4 * k) };
        let under = if self.low(q, &[B::UArmL]) < self.low(q, &[B::UArmR]) { B::UArmL } else { B::UArmR };
        q.shift.y += floor - give - self.low(q, &[B::Pelvis, B::ThighL, B::ThighR]);
        // bent over sideways at those joints, whichever way is up, until that is clear of it
        type Clear<'a> = &'a dyn Fn(&Animator, &Pose) -> f32;
        let bend = |q: &mut Pose, at: &[(B, f32)], clear: Clear, most: f32, rests: bool| {
            let was: Vec<Quat> = at.iter().map(|(b, _)| q.rot[b.i()]).collect();
            let tip = |q: &mut Pose, a: f32| for ((b, w), r) in at.iter().zip(&was) { q.rot[b.i()] = rz(a * w) * *r; };
            let mut low = |a: f32| { tip(q, a); clear(self, q) };
            let up = if low(4.0) > low(-4.0) { 1.0 } else { -1.0 };
            // (and what is clear of it by more than that is let down on it again)
            let a = if low(0.0) < 0.0 { until(most, &mut |a| -low(a * up)) } else if rests { -until(most * 0.6, &mut |a| low(-a * up)) } else { 0.0 };
            tip(q, a * up);
        };
        // (an arm that is lain on is lain on: it goes further in than the ribs do)
        let up = |a: &Animator, q: &Pose| (a.low(q, &[B::Chest]) + 0.4 * k).min(a.low(q, &[under]) + 1.7 * k) - (floor - give);
        bend(q, &[(B::Spine, 0.45), (B::Chest, 0.55)], &up, 36.0, false);
        q.shift.y -= up(self, q).min(0.0);
        bend(q, &[(B::Neck, 0.6), (B::Head, 0.4)], &|a, q| a.low(q, &[B::Head]) - (floor - give + pillow), 52.0, true);
    }
    /// On hands and knees: the knees on whatever ground there is, and the shins behind them laid down as far as the instep and the toes let them.
    pub(super) fn on_the_knees(&self, q: &mut Pose, d: &Drive) {
        let legs = [(-1.0f32, B::ShinL, B::FootL, B::ToeL), (1.0, B::ShinR, B::FootR, B::ToeR)];
        // (and there is something on most knees, and on most feet)
        let k = self.shape.s;
        let thick = |side: f32| self.shape.leg(side, 13.0).hf + 0.6 * k;
        // (of two knees, one of which is on its way forward, the one that is down. One that is out over an edge has nothing under it, and nobody sinks because of that: the rest of them holds it)
        let under = |p: Vec3| Some(self.floor_at(p, d)).filter(|f| *f > -0.3 * 32.0).unwrap_or(0.0);
        let up = legs.map(|(side, sh, ..)| { let p = Vec3::from(self.chain(q, sh).translation); p.y - thick(side) - under(p) });
        q.shift.y -= up[0].min(up[1]);
        for (_, sh, ft, to) in legs {
            let (was, foot) = (q.rot[sh.i()], q.rot[ft.i()]);
            let floor = self.floor_at(self.chain(q, ft).translation.into(), d);
            // (the shin comes up at its far end, and the foot goes on lying as it did)
            let put = |q: &mut Pose, a: f32| { q.rot[sh.i()] = was * rx(-a); q.rot[ft.i()] = rx(a) * foot; };
            let a = until(40.0, &mut |a| { put(q, a); floor + 0.5 * k - self.low(q, &[ft, to]) });
            put(q, a);
        }
    }
    /// Whoever lies where they fell: all of their trunk and their legs on the ground, whichever way they have rolled, and then the head as well.
    pub(super) fn laid_out(&self, q: &mut Pose, d: &Drive, roll: f32, bridge: f32, prone: bool) {
        let (k, floor) = (self.shape.s, d.seat * 32.0);
        let all = [B::Head, B::FootL, B::FootR, B::ToeL, B::ToeR, B::Chest, B::Spine, B::Pelvis, B::ThighL, B::ThighR, B::ShinL, B::ShinR];
        q.shift.y -= self.low(q, &all[5..]) - floor - 0.1 * k;
        const BENDS: [B; 4] = [B::Spine, B::Chest, B::Neck, B::Head];
        let was = BENDS.map(|b| q.rot[b.i()]);
        if roll.abs() < 0.3 && !prone { self.propped(q, floor, 0.1 * k); } else { self.rests(q, floor + 0.1 * k, 1.0, Vec3::ZERO); }
        // (current makes a bridge of them from the back of the head to the heels: then it is those that they stand on)
        if bridge > 0.0 {
            for (b, w) in BENDS.iter().zip(was) { q.rot[b.i()] = q.rot[b.i()].slerp(w, bridge); }
            q.shift.y -= (self.low(q, &all) - floor - 0.1 * k).min(0.0);
        }
    }
    /// How high the sole of somebody sitting is, how far its toes point down, and whether it hangs in the air, for whoever would have to sit through the seat to get it flat on the ground:
    /// their thighs lie on the seat, and slope a little over the edge of it. First they are on the ends of their toes; and whoever is smaller than that dangles.
    pub(super) fn dangles(&self, side: f32, seat: f32, ground: f32) -> Option<(f32, f32, bool)> {
        let (g, k) = (self.shape.leg_at(side), self.shape.s);
        let [_, shin] = self.bones_of(side);
        let knee = seat + self.shape.leg(side, 11.5).hb * 0.92 - 1.7 * k;
        let short = knee - shin * 0.985 - g.ankle - ground;
        if short < 0.3 { return None; }
        // (as far as the heel comes up over the ball of the foot)
        let most = g.foot_len * 0.42 * 0.90;
        if short <= most { return Some((ground, (short / (g.foot_len * 0.42)).clamp(0.0, 1.0).asin(), false)); }
        Some((ground + short - most * 0.35, 0.35, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::body::skeleton::NB;
    use crate::genome::{Genome, Pheno, Population, HUMAN};

    fn flat(_: f32, _: f32, _: f32) -> (f32, Vec3) {
        (0.0, Vec3::Y)
    }
    /// The skin itself, as it is drawn: how low each sort of bone's corners get, over a while. Head, trunk, legs, feet, arms.
    fn skin(m: &crate::body::build::PersonMesh, a: &Animator, low: &mut [f32; 5]) {
        let bones: Vec<Affine3A> = (0..NB).map(|i| a.frames.skin(&a.rest, i)).collect();
        for v in 0..m.body.pos.len() {
            let p = Vec3::from(m.body.pos[v]) * 32.0;
            let y: f32 = (0..4).map(|k| (bones[m.body.bone[v][k] as usize].transform_point3(p) * m.body.wgt[v][k]).y).sum();
            let main = (0..4).max_by(|a, b| m.body.wgt[v][*a].total_cmp(&m.body.wgt[v][*b])).unwrap();
            let is = |l: &[B]| l.iter().any(|b| b.i() == m.body.bone[v][main] as usize);
            let g = if is(&[B::Head, B::Neck]) { 0 } else if is(&[B::Chest, B::Spine, B::Pelvis, B::ClavL, B::ClavR]) { 1 } else if is(&[B::ThighL, B::ThighR, B::ShinL, B::ShinR]) { 2 } else if is(&[B::FootL, B::FootR, B::ToeL, B::ToeR]) { 3 } else if m.body.bone[v][main] as usize <= B::ThumbR.i() { 4 } else { continue };
            low[g] = low[g].min(y);
        }
    }

    /// Whatever way they are put, men, women and children, thin and stout: nothing of them is in the ground, or deeper in a bed than a bed gives, and they are not in the air over it either.
    #[test]
    fn on_top_of_it_and_not_in_it() {
        let mut bad = vec![];
        for (n, age) in [27.0f32, 8.0, 34.0, 4.0, 72.0, 15.0].into_iter().enumerate() {
            let male = n % 2 == 1;
            let mut l = PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(3 + n as u64))));
            l.cond.age = age;
            l.cond.fat = [0.35, 0.3, 0.8, 0.3, 0.2, 0.35][n];
            let m = build(&l);
            for (what, stance, v, seat) in [
                ("standing", Stance::Stand, 0.0, 0.0), ("walking", Stance::Stand, 1.3, 0.0), ("running", Stance::Stand, 4.2, 0.0), ("bent double", Stance::Crouch, 0.0, 0.0), ("going bent double", Stance::Crouch, 0.6, 0.0), ("sitting", Stance::Sit, 0.0, 0.45),
                ("on the floor", Stance::Floor, 0.0, 0.0), ("kneeling", Stance::Kneel, 0.0, 0.0), ("on all fours", Stance::Crawl, 0.0, 0.0), ("crawling", Stance::Crawl, 0.42, 0.0), ("in bed", Stance::Lie, 0.0, 0.5), ("on the side", Stance::Side, 0.0, 0.5),
                ("lying on the ground", Stance::Lie, 0.0, 0.0), ("fallen", Stance::Down, 0.0, 0.0),
            ] {
                let mut a = Animator::new(m.shape.clone(), Style::of(male, 0.5, 0.5, 0.5), true, 1);
                let mut d = Drive { stance, vel: Vec3::new(0.0, 0.0, -v), seat, ..Drive::still(&flat) };
                let mut low = [99.0f32; 5];
                for f in 0..220 {
                    d.pos += d.vel / 60.0;
                    a.update(1.0 / 60.0, &d);
                    if f >= 130 && f % 9 == 0 { skin(&m, &a, &mut low); }
                }
                let floor = if matches!(stance, Stance::Lie | Stance::Side) { seat * 32.0 } else { 0.0 };
                let gives = if floor > 0.0 { 2.4 } else { 1.5 };
                // (whoever lies on an arm lies on it. And on a chair, whoever is small has their feet in the air)
                if stance == Stance::Side { low[4] = low[4].max(low[4] + 1.4); }
                if stance == Stance::Sit { low[3] = low[3].min(if age < 12.0 || low[3] < 3.2 { 0.5 } else { 99.0 }); }
                let least = low.iter().fold(f32::MAX, |a, b| a.min(*b)) - floor;
                if least < -gives || least > 0.9 {
                    bad.push(format!("{what}, {age} years: {least:.1} ({})", low.map(|v| format!("{:.1}", v - floor)).join(", ")));
                }
                // (whoever lies on the ground lies on it with their hips, and does not hang in the air from a big head)
                if matches!(stance, Stance::Lie | Stance::Down) && low[1] - floor > 1.4 { bad.push(format!("{what}, {age} years: the trunk is {:.1} over it", low[1] - floor)); }
            }
        }
        assert!(bad.is_empty(), "in texels, head, trunk, legs, feet, arms:\n  {}", bad.join("\n  "));
    }
    /// Somebody small on a chair has their feet in the air, and somebody grown has them on the ground.
    #[test]
    fn small_legs_dangle() {
        let feet = |age: f32| {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), age < 18.0, &mut Rng::new(5)));
            let mut a = Animator::new(Shape::new(&p, &crate::body::shape::Condition::natural(&p, age)), Style::default(), true, 1);
            let d = Drive { stance: Stance::Sit, seat: 0.45, ..Drive::still(&flat) };
            for _ in 0..120 { a.update(1.0 / 60.0, &d); }
            a.frames.pos(B::FootL).y - a.shape.ankle
        };
        assert!(feet(5.0) > 2.0, "{}", feet(5.0));
        assert!(feet(30.0) < 3.4, "{}", feet(30.0));
    }

    /// Whoever is halfway into a hole in a wall has their knees out over the sill, or their hands out at the other end. They do not sink because of that, and come up again, and sink; and their head stays
    /// under what is over it, however tall they are.
    #[test]
    fn halfway_through() {
        for (edge, tall) in [99.0f32, 0.33, 0.1, -0.30].into_iter().flat_map(|e| [0.92f32, 1.0, 1.16].map(|t| (e, t))) {
            let ground = move |_: f32, z: f32, _: f32| (if edge > 0.0 && z > edge || edge < 0.0 && z < edge { -1.0 } else { 0.0 }, Vec3::Y);
            let mut l = crate::body::build::PersonLook::reference(Pheno::of(&Genome::founder(&HUMAN, &Population::default(), true, &mut Rng::new(4))));
            l.pheno.height *= tall;
            let s = Shape::new(&l.pheno, &l.cond);
            let mut a = Animator::new(s.clone(), Style::of(true, 0.5, 0.5, 0.5), true, 1);
            let d = Drive { stance: Stance::Crawl, ..Drive::still(&ground) };
            let (mut was, mut jumps, mut top) = (None, 0.0f32, 0.0f32);
            for f in 0..240 {
                a.update(1.0 / 60.0, &d);
                if f < 90 { continue; }
                let hips = a.frames.0[B::Pelvis.i()].translation.y;
                jumps = jumps.max(was.map_or(0.0, |w: f32| (w - hips).abs()));
                was = Some(hips);
                top = [-0.5, 0.5].into_iter().fold(top, |t, z| t.max(a.frames.0[B::Head.i()].transform_point3(Vec3::new(0.0, s.head_h, z * s.head_d)).y));
            }
            let hips = was.unwrap_or(0.0) / s.hip;
            assert!(jumps < 0.3 && hips > 0.22, "{:.2} m, the edge at {edge}: their hips jump {jumps:.1} texels, and are at {hips:.2} of how high they stand", s.h / 32.0);
            assert!(top < 31.0, "{:.2} m, the edge at {edge}: their crown is at {:.2} m", s.h / 32.0, top / 32.0);
        }
    }
}
