//! Hair, sashes and shirt tails: position-based chains that lag, swing and collide. (What hangs
//! from the hips all the way round is a net: `cloth`.)

use crate::body::skeleton::{Frames, Pose, Rest, B, NB, PARENT};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
struct Pt {
    /// world metres
    p: Vec3,
    q: Vec3,
}

#[derive(Clone, Debug)]
struct Chain {
    bones: Vec<B>,
    /// rest direction and length of each segment, texels
    seg: Vec<Vec3>,
    pts: Vec<Pt>,
    /// where it was fastened, and how that was turned
    held: (Vec3, Quat),
    stiff: f32,
    drag: f32,
    gravity: f32,
    /// how much of its shape it keeps when turned upside down: hair falls, cloth cut to hang does not
    limp: f32,
}

/// Capsule in model-space texels.
#[derive(Clone, Copy, Debug)]
pub struct Cap {
    pub a: Vec3,
    pub b: Vec3,
    pub r: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Chains {
    list: Vec<Chain>,
    ready: bool,
    /// where whoever wears them stood, which way they faced, and where their limbs were
    pos: Vec3,
    yaw: Quat,
    caps: Vec<Cap>,
}

impl Chains {
    pub fn new(rest: &Rest, tail: bool, k: f32) -> Chains {
        let mut list = vec![];
        let mut add = |bones: &[B], tip: Vec3, stiff: f32, drag: f32, gravity: f32| {
            let mut seg: Vec<Vec3> = bones.windows(2).map(|w| rest.at(w[1]) - rest.at(w[0])).collect();
            seg.push(tip);
            let limp = match bones[0] { B::Tail1 => 0.05, B::LockL1 | B::LockR1 => 0.25, _ => 1.0 };
            list.push(Chain { bones: bones.to_vec(), pts: vec![Pt { p: Vec3::ZERO, q: Vec3::ZERO }; seg.len()], seg, held: (Vec3::ZERO, Quat::IDENTITY), stiff, drag, gravity, limp });
        };
        if tail {
            add(&[B::Tail1, B::Tail2, B::Tail3, B::Tail4], Vec3::new(0.0, -3.4 * k, 0.0), 0.06, 0.955, 1.0);
        }
        add(&[B::LockL1, B::LockL2], Vec3::new(0.0, -5.0 * k, 0.0), 0.30, 0.93, 0.6);
        add(&[B::LockR1, B::LockR2], Vec3::new(0.0, -5.0 * k, 0.0), 0.30, 0.93, 0.6);
        add(&[B::Ahoge], Vec3::new(0.0, 4.0 * k, 0.0), 0.34, 0.95, 0.1);
        add(&[B::Sash1, B::Sash2], Vec3::new(0.0, -3.4 * k, 0.0), 0.07, 0.95, 1.0);
        add(&[B::FlapF], Vec3::new(0.0, -4.0 * k, 0.0), 0.14, 0.94, 0.9);
        add(&[B::FlapB], Vec3::new(0.0, -4.0 * k, 0.0), 0.14, 0.94, 0.9);
        Chains { list, ..Default::default() }
    }

    pub fn reset(&mut self) {
        self.ready = false;
    }

    /// Advance and write the resulting rotations into the pose. `to_world` maps
    /// model texels to world metres.
    #[allow(clippy::too_many_arguments)]
    pub fn step(&mut self, rest: &Rest, pose: &mut Pose, fr: &mut Frames, pos: Vec3, yaw: Quat, caps: &[Cap], wind: Vec3, dt: f32) {
        // as much of a long step as can be worked out; for the rest of the way they come along
        let real = dt;
        let dt = dt.clamp(0.0, 0.1);
        let sub = (dt * 90.0).ceil().max(1.0) as i32;
        let h = dt / sub as f32;
        let f60 = h * 60.0;
        // (carried off somewhere, they start as they hang)
        self.ready &= (pos - self.pos).length_squared() < 9.0;
        if !self.ready {
            (self.pos, self.yaw, self.caps) = (pos, yaw, caps.to_vec());
        }
        let along = (pos - self.pos) * (1.0 - dt / real.max(1e-4)).max(0.0);
        let (from, turned) = (self.pos + along, self.yaw);
        let was = std::mem::replace(&mut self.caps, caps.to_vec());
        (self.pos, self.yaw) = (pos, yaw);
        let mut held = Vec::with_capacity(self.list.len());
        for c in &mut self.list {
            let root = c.bones[0];
            let parent = PARENT[root.i()];
            let anchor = fr.0[parent.i()].transform_point3(rest.local(root.i()));
            let prot = fr.rot(parent);
            if !self.ready {
                let mut p = anchor;
                for (s, pt) in c.seg.iter().zip(c.pts.iter_mut()) {
                    p += prot * *s;
                    let w = pos + yaw * (p / 32.0);
                    *pt = Pt { p: w, q: w };
                }
                c.held = (anchor, prot);
            }
            for pt in &mut c.pts {
                (pt.p, pt.q) = (pt.p + along, pt.q + along);
            }
            held.push((std::mem::replace(&mut c.held, (anchor, prot)), (anchor, prot)));
        }
        for i in 0..sub {
            // the body moves through the step with them. (If it stood where it ends up from the
            // first moment, whatever hangs from it would be thrown.)
            let t = (i + 1) as f32 / sub as f32;
            let (at, turn) = (from.lerp(pos, t), turned.slerp(yaw, t));
            let inv = turn.inverse();
            let wp = |v: Vec3| at + turn * (v / 32.0);
            let mp = |v: Vec3| inv * (v - at) * 32.0;
            let caps: Vec<Cap> = was.iter().zip(caps).map(|(a, b)| Cap { a: a.a.lerp(b.a, t), b: a.b.lerp(b.b, t), r: b.r }).collect();
            for (c, ((anchor0, prot0), (anchor, prot))) in self.list.iter_mut().zip(&held) {
                let root = c.bones[0];
                let g = Vec3::new(0.0, -9.8 * c.gravity, 0.0) + wind * 2.2;
                let damp = c.drag.powf(f60);
                let mut prev = anchor0.lerp(*anchor, t);
                let mut rot = prot0.slerp(*prot, t);
                let side = rot * Vec3::X;
                for (s, pt) in c.seg.iter().zip(c.pts.iter_mut()) {
                    let v = (pt.p - pt.q) * damp;
                    pt.q = pt.p;
                    pt.p += v.clamp_length_max(0.35) + g * h * h;
                    let len = s.length();
                    let rest_dir = rot * *s;
                    // the further from hanging, the less there is to hold it
                    let up = ((rest_dir.y / len.max(1e-3) + 0.75) / 1.1).clamp(0.0, 1.0);
                    let stiff = 1.0 - (1.0 - c.stiff * (1.0 + (c.limp - 1.0) * up)).powf(f60);
                    let mut m = mp(pt.p);
                    m = m.lerp(prev + rest_dir, stiff);
                    for cp in &caps {
                        let ab = cp.b - cp.a;
                        let t = ((m - cp.a).dot(ab) / ab.length_squared().max(1e-4)).clamp(0.0, 1.0);
                        let c0 = cp.a + ab * t;
                        let d = m - c0;
                        let l = d.length();
                        if l < cp.r && l > 1e-4 {
                            m = c0 + d * (cp.r / l);
                        }
                    }
                    if matches!(root, B::FlapF | B::FlapB) {
                        // as wide as the hips, it is pushed forward by a leg and not aside
                        m -= side * (m - prev - rest_dir).dot(side) * 0.9;
                    }
                    m = prev + (m - prev).normalize_or(rest_dir.normalize_or(Vec3::NEG_Y)) * len;
                    pt.p = wp(m);
                    rot = Quat::from_rotation_arc(rest_dir.normalize_or(Vec3::NEG_Y), (m - prev).normalize_or(Vec3::NEG_Y)) * rot;
                    prev = m;
                }
            }
        }
        let inv = yaw.inverse();
        let mp = |v: Vec3| inv * (v - pos) * 32.0;
        for (c, (_, (anchor, prot))) in self.list.iter().zip(&held) {
            // read the shape back as local rotations
            let mut prev = *anchor;
            let mut prot = *prot;
            for ((s, pt), b) in c.seg.iter().zip(&c.pts).zip(&c.bones) {
                let m = mp(pt.p);
                let want = (m - prev).normalize_or(Vec3::NEG_Y);
                let have = (prot * *s).normalize_or(Vec3::NEG_Y);
                let world = Quat::from_rotation_arc(have, want) * prot;
                pose.rot[b.i()] = (prot.inverse() * world).normalize();
                prot = world;
                prev = m;
            }
        }
        self.ready = true;
        fr.update_from(rest, pose, B::Tail1.i());
        debug_assert!(NB > B::Tail1.i());
    }
}
