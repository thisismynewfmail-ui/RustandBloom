//! What swings on whoever was born: long hair and braids, the ends of a sash, a cape, an earring (`body::folk::strand` says what of that there is, and how each of it is worn).
//!
//! Each link's end is a point in the world, on a string, hung from a place on the head, the chest or the hips. It has weight and is late: hair lifts behind somebody who runs, swings round
//! when they turn, falls past the face of whoever bends down, and settles. It goes back to the shape it is worn in as far as it holds that at all, and is kept out of the head, the back,
//! the arms and the legs of whoever wears it, and out of the floor. The bones along it (`B::H00`, `B::C00`, `B::P00` and what follows them) are then turned to run from point to point.
//!
//! It answers to everything that moves the body, a step, a blow, a hand, a fall, without being told. Of whoever is far off nothing is reckoned at all: it hangs as it is worn. (What hangs
//! from whoever was put together is a matter of its own, `chain`; and a skirt is a net, `cloth`.)

use crate::body::folk::rings::J;
use crate::body::folk::strand::{keep, Strand};
use crate::body::shape::Shape;
use crate::body::skeleton::{Frames, Rest};
use glam::{Affine3A, Quat, Vec3};

/// Texels to the metre.
const TX: f32 = 32.0;
/// This much of a frame is worked out, seconds: for the rest of a long one they come along.
const MOST: f32 = 0.12;
/// Further than this at once is not a step, metres: they are hung afresh.
const JUMP: f32 = 1.2;

/// A box it stays out of: which bone that goes with, where its middle is when they stand straight, and half its size. Texels.
#[derive(Clone, Copy, Debug)]
struct Wall { bone: usize, c: Vec3, h: Vec3 }

#[derive(Clone, Debug)]
struct Hung {
    of: Strand,
    dir: Vec<Vec3>,
    len: Vec<f32>,
    thick: f32,
    /// the end of each link, where it is and where it was, metres
    pts: Vec<[Vec3; 2]>,
    /// where it was fastened, and how that was turned: model texels
    was: (Vec3, Quat),
    walls: Vec<usize>,
    new: bool,
}

/// All that swings on one of them.
#[derive(Clone, Debug, Default)]
pub struct Strands {
    list: Vec<Hung>,
    walls: Vec<Wall>,
    pos: Vec3,
    yaw: Quat,
    t: f32,
    ready: bool,
}

/// What is about them, as far as it matters to a braid.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub wind: Vec3,
    /// how high the ground is under them, model texels; far down, for whoever has none
    pub floor: f32,
    /// are they in the water?
    pub wet: bool,
    /// so far off that nobody sees it
    pub far: bool,
}

impl Strands {
    pub fn new(s: &Shape) -> Strands {
        let Some(b) = &s.born else { return Strands::default() };
        if b.strands.is_empty() { return Strands::default(); }
        let (m, st, k) = (&b.stand.m, &b.stand, b.stand.k);
        let over = b.over;
        let mut walls: Vec<(u8, Wall)> = vec![];
        let mut add = |of: u8, j: J, c: [f32; 3], h: [f32; 3]| walls.push((of, Wall { bone: j.bone().i(), c: (st.at(j) + Vec3::from(c)) * k, h: Vec3::from(h) * k }));
        add(keep::HEAD, J::Head, [0.0, 4.0, 0.0], [m.head_w * 0.5 + 0.25, 4.1, 4.25]);
        add(keep::BACK, J::Chest, [0.0, m.chest_h * 0.45, 0.0], [m.chest_w * 0.5 + 0.2, m.chest_h * 0.6, m.chest_d * 0.5 + 0.1 + over]);
        add(keep::BACK, J::Hips, [0.0, m.hips_h * 0.6, 0.0], [m.hips_w * 0.5, m.hips_h * 0.9, m.hips_d * 0.5 + m.rear * 0.7 + 0.1 + over]);
        add(keep::CHEST, J::Chest, [0.0, m.chest_h * 0.45, -m.bust.max(m.pec) * 0.4], [m.chest_w * 0.5 + 0.1, m.chest_h * 0.55, m.chest_d * 0.5 + m.bust.max(m.pec) * 0.5 + over]);
        add(keep::LEGS, J::Hips, [0.0, m.hips_h * 0.4, 0.0], [m.hips_w * 0.5 + 0.2, m.hips_h * 0.7, m.hips_d * 0.5 + 0.2 + m.rear * 0.4 + over]);
        for s in 0..2 {
            add(keep::ARMS, J::Shoulder(s), [0.0, 1.2 - m.upper * 0.5, 0.0], [m.arm_w * 0.5 + 0.15, m.upper * 0.5, m.arm_d * 0.5 + 0.15]);
            add(keep::LEGS, J::Hip(s), [0.0, -m.thigh * 0.5, 0.0], [m.leg_w * 0.5 + 0.25, m.thigh * 0.5 + 0.6, m.leg_d * 0.5 + 0.35]);
            add(keep::LEGS, J::Knee(s), [0.0, -m.shin * 0.5, 0.0], [m.shin_w * 0.5 + 0.25, m.shin * 0.5, m.shin_w * 0.5 + 0.4]);
        }
        let list = b.strands.iter().map(|q| Hung {
            dir: q.links.iter().map(|l| l.normalize_or(Vec3::NEG_Y)).collect(), len: q.links.iter().map(|l| l.length().max(0.05)).collect(), thick: q.how.thick * k,
            pts: vec![[Vec3::ZERO; 2]; q.links.len()], was: (Vec3::ZERO, Quat::IDENTITY), new: true,
            walls: walls.iter().enumerate().filter(|(_, w)| q.how.keep & w.0 != 0).map(|(i, _)| i).collect(), of: q.clone(),
        }).collect();
        Strands { list, walls: walls.into_iter().map(|w| w.1).collect(), ..Default::default() }
    }
    /// The same person in something else: whatever they had on before goes on swinging as it did.
    pub fn refit(&mut self, s: &Shape) {
        let mut new = Strands::new(s);
        (new.pos, new.yaw, new.t, new.ready) = (self.pos, self.yaw, self.t, self.ready);
        for n in &mut new.list {
            if let Some(o) = self.list.iter().find(|o| !o.new && o.of.from == n.of.from && o.of.links == n.of.links && o.of.at.distance_squared(n.of.at) < 1.0) { (n.pts, n.was, n.new) = (o.pts.clone(), o.was, false); }
        }
        *self = new;
    }
    /// They have been set down somewhere else.
    pub fn reset(&mut self) {
        self.ready = false;
    }
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Go on by so long, and turn the bones along everything.
    pub fn step(&mut self, rest: &Rest, fr: &mut Frames, pos: Vec3, yaw: Quat, a: &Air, dt: f32) {
        if self.list.is_empty() { return; }
        if a.far {
            // (it hangs as it is worn, which is how the frames have it already)
            self.ready = false;
            return;
        }
        let inv: Vec<(Affine3A, Affine3A)> = self.walls.iter().map(|w| { let m = fr.skin(rest, w.bone); (m, m.inverse()) }).collect();
        if !self.ready || (pos - self.pos).length_squared() > JUMP * JUMP {
            (self.pos, self.yaw) = (pos, yaw);
            for h in &mut self.list { h.new = true; }
        }
        self.ready = true;
        self.t += dt;
        let took = dt.clamp(0.0, MOST);
        let n = ((took * 60.0 - 0.01).ceil() as i32).clamp(1, 8);
        let h = took / n as f32;
        // (as much of a long frame as is not worked out they are simply carried along)
        let along = (pos - self.pos) * (1.0 - took / dt.max(1e-4)).max(0.0);
        let (from, turned) = (self.pos + along, self.yaw);
        let walls = &self.walls;
        let t = self.t;
        for q in &mut self.list {
            let host = fr.0[q.of.from.i()];
            let (at, rot) = (host.transform_point3(q.of.at - rest.0[q.of.from.i()]), Quat::from_mat3a(&host.matrix3).normalize());
            if std::mem::take(&mut q.new) {
                let mut p = at;
                for (i, w) in q.pts.iter_mut().enumerate() { p += rot * q.dir[i] * q.len[i]; *w = [pos + yaw * (p / TX); 2]; }
                q.was = (at, rot);
            } else if along != Vec3::ZERO {
                for w in &mut q.pts { w[0] += along; w[1] += along; }
            }
            let (at0, rot0) = std::mem::replace(&mut q.was, (at, rot));
            let how = q.of.how;
            let f60 = h * 60.0;
            let slow = (1.0 - how.drag.clamp(0.0, 0.9)).powf(f60 * 0.5) * if a.wet { 0.86f32.powf(f60) } else { 1.0 };
            let stiff = 1.0 - (1.0 - how.stiff.clamp(0.0, 0.98)).powf(f60);
            let root = 1.0 - (1.0 - how.root.clamp(0.0, 0.98)).powf(f60);
            let links = q.pts.len();
            let fall = 9.81 * how.weight * if a.wet { 0.12 } else { 1.0 };
            for s in 1..=n {
                if h <= 0.0 { break; }
                // the body moves through the step with them: if it stood where it ends up from the first moment, whatever hangs from it would be thrown
                let u = s as f32 / n as f32;
                let (here, face) = (from.lerp(pos, u), turned.slerp(yaw, u));
                let back = face.inverse();
                let wp = |v: Vec3| here + face * (v / TX);
                let mp = |v: Vec3| back * (v - here) * TX;
                let mut prev = at0.lerp(at, u);
                let turn = rot0.slerp(rot, u);
                let gust = a.wind * h * h * 2.2;
                for (i, w) in q.pts.iter_mut().enumerate() {
                    let v = ((w[0] - w[1]) * slow).clamp_length_max(0.35);
                    let p = w[0] + v - Vec3::Y * fall * h * h + gust * (0.75 + 0.5 * (t * 2.1 + i as f32 + q.of.at.x).sin());
                    let mut m = mp(p);
                    // towards the shape it is worn in, turned as whatever it hangs from is
                    let hold = stiff * (1.0 - i as f32 / links as f32 * 0.55);
                    let hold = if i == 0 { hold.max(root) } else { hold };
                    m = m.lerp(prev + turn * q.dir[i] * q.len[i], hold);
                    for _ in 0..2 {
                        // out of the body, by the shortest way
                        for &wi in &q.walls {
                            let (b, (to, of)) = (&walls[wi], &inv[wi]);
                            let mut r = of.transform_point3(m);
                            let d = r - b.c;
                            let e = b.h + Vec3::splat(q.thick) - d.abs();
                            if e.x <= 0.0 || e.y <= 0.0 || e.z <= 0.0 { continue; }
                            if e.z <= e.x || how.flat { r.z += e.z * if how.back && d.z > -b.h.z || d.z >= 0.0 { 1.0 } else { -1.0 }; } else { r.x += e.x * if d.x < 0.0 { -1.0 } else { 1.0 }; }
                            m = to.transform_point3(r);
                        }
                        m = prev + (m - prev).normalize_or(turn * q.dir[i]) * q.len[i];
                    }
                    // (nor through the floor they are on)
                    m.y = m.y.max(a.floor + q.thick * 1.1);
                    *w = [wp(m), w[0]];
                    prev = m;
                }
            }
            // the bones along it
            let back = yaw.inverse();
            let (mut u, mut prev) = (rot, at);
            let first = q.of.first.i();
            for (i, w) in q.pts.iter().enumerate() {
                let m = back * (w[0] - pos) * TX;
                let d = u.inverse() * (m - prev).normalize_or(u * q.dir[i]);
                u = (u * Quat::from_rotation_arc(q.dir[i], d)).normalize();
                fr.0[first + i] = Affine3A::from_rotation_translation(u, prev);
                prev = m;
            }
        }
        (self.pos, self.yaw) = (pos, yaw);
    }
    /// Where the end of a strand is, model texels: the last bone's place and the way it goes.
    #[cfg(test)]
    pub fn ends(&self, fr: &Frames) -> Vec<(crate::body::skeleton::B, Vec3)> {
        self.list.iter().map(|q| { let i = q.pts.len() - 1; (q.of.from, fr.0[q.of.first.i() + i].transform_point3(q.dir[i] * q.len[i])) }).collect()
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::*;
    use super::*;
    use crate::body::build::{build, PersonLook};
    use crate::genome::{Genome, Population, HUMAN};

    fn long_haired() -> PersonLook {
        let mut r = Rng::new(4);
        let p = crate::genome::Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut r));
        let mut l = PersonLook::reference(p);
        (l.hair.style, l.hair.len) = (crate::body::folk::locks::named("high_ponytail") as u8 + 1, 0.8);
        l
    }
    pub fn with_a_tail() -> Animator {
        Animator::new(build(&long_haired()).shape.clone(), Style::of(false, 0.5, 0.5, 0.5), true, 3)
    }
    fn run(a: &mut Animator, secs: f32, dt: f32, vel: Vec3, yaw: &dyn Fn(f32) -> f32) -> Vec<Vec<(B, Vec3, Vec3)>> {
        let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        let mut pos = Vec3::ZERO;
        let mut out = vec![];
        for i in 0..(secs / dt) as i32 {
            pos += vel * dt;
            let d = Drive { pos, yaw: yaw(i as f32 * dt), vel, ..Drive::still(&ground) };
            a.update(dt, &d);
            // (as seen from the head it hangs on)
            let head = a.frames.pos(B::Head);
            out.push(a.strands.ends(&a.frames).into_iter().map(|(b, p)| (b, p, p - head)).collect());
        }
        out
    }
    /// A ponytail hangs down the back of whoever stands, flies out behind whoever runs, and is never inside them, however long a frame takes.
    #[test]
    fn hair_hangs_and_flies() {
        let m = build(&long_haired());
        assert!(!m.shape.born.as_ref().unwrap().strands.is_empty(), "there is something to swing");
        let new = || Animator::new(m.shape.clone(), Style::of(false, 0.5, 0.5, 0.5), true, 3);
        for dt in [1.0 / 60.0, 1.0 / 20.0, 1.0 / 4.0] {
            let mut a = new();
            let still = run(&mut a, 3.0, dt, Vec3::ZERO, &|_| 0.0);
            let ran = run(&mut a, 3.0, dt, Vec3::new(0.0, 0.0, -4.0), &|_| 0.0);
            let far = |v: &Vec<Vec<(B, Vec3, Vec3)>>| { let l = &v[v.len() * 2 / 3..]; l.iter().map(|q| q.iter().filter(|e| e.0 == B::Head).map(|e| e.2.z).fold(f32::MIN, f32::max)).sum::<f32>() / l.len() as f32 };
            if dt < 0.1 { assert!(far(&ran) > far(&still) + 1.0, "{dt}: {} against {}", far(&ran), far(&still)); }
            for q in still.iter().chain(&ran) { for (_, p, _) in q { assert!(p.is_finite() && p.y > -0.5 && p.length() < 120.0, "{dt}: {p}"); } }
        }
    }
    /// And whoever is set down somewhere else has it hanging as it is worn, not streaming after them from there.
    #[test]
    fn nobody_is_pulled_by_their_hair() {
        let m = build(&long_haired());
        let mut a = Animator::new(m.shape.clone(), Style::of(false, 0.5, 0.5, 0.5), true, 3);
        run(&mut a, 1.0, 1.0 / 60.0, Vec3::ZERO, &|_| 0.0);
        let before = a.strands.ends(&a.frames);
        let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        a.update(1.0 / 60.0, &Drive { pos: Vec3::new(40.0, 0.0, 7.0), ..Drive::still(&ground) });
        for (x, y) in before.iter().zip(a.strands.ends(&a.frames)) { assert!(x.1.distance(y.1) < 9.0, "{} and {}", x.1, y.1); }
    }
}
