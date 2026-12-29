//! A real android out of the game, for pictures: `cargo run -p bloom_core --example doll -- folder` writes some of them down. Without such a file
//! machines are shown with somebody made of boxes in them, and nothing else changes.

use crate::body::{Body, Build, Figure, Part, J, NJ, WHOLE};
use crate::kit::BASE;
use crate::rig::{Rig, Vert};
use glam::{Affine3A, Mat3, Vec2, Vec3};

#[derive(Clone, Debug, Default)]
struct Surf {
    pos: Vec<Vec3>,
    nrm: Vec<Vec3>,
    uv: Vec<Vec2>,
    wgt: Vec<[f32; 4]>,
    col: Vec<[u8; 4]>,
    bone: Vec<[u8; 4]>,
    idx: Vec<u32>,
    w: i32,
    h: i32,
    px: Vec<[u8; 4]>,
}

/// Which joint each bone of theirs goes with (`body/skeleton.rs`), in the order they are numbered.
const FIRST: [J; 24] = [J::Seat, J::Seat, J::Seat, J::Chest, J::Neck, J::Head, J::Chest, J::ShoulderL, J::ElbowL, J::WristL, J::WristL, J::WristL, J::Chest, J::ShoulderR, J::ElbowR, J::WristR, J::WristR, J::WristR, J::HipL, J::KneeL, J::AnkleL, J::AnkleL, J::HipR, J::KneeR];

#[derive(Clone, Debug)]
pub struct Doll {
    rest: Vec<Vec3>,
    body: Surf,
    face: Surf,
    pub figure: Figure,
}

struct Read<'a>(&'a [u8], usize);
impl Read<'_> {
    fn b<const N: usize>(&mut self) -> [u8; N] {
        let r = self.0[self.1..self.1 + N].try_into().expect("a whole file");
        self.1 += N;
        r
    }
    fn u(&mut self) -> usize {
        u32::from_le_bytes(self.b()) as usize
    }
    fn f(&mut self) -> f32 {
        f32::from_le_bytes(self.b())
    }
    fn v(&mut self) -> Vec3 {
        Vec3::new(self.f(), self.f(), self.f())
    }
    fn surf(&mut self) -> Surf {
        let mut s = Surf::default();
        for _ in 0..self.u() {
            s.pos.push(self.v());
            s.nrm.push(self.v());
            s.uv.push(Vec2::new(self.f(), self.f()));
            s.wgt.push([self.f(), self.f(), self.f(), self.f()]);
            s.col.push(self.b());
            s.bone.push(self.b());
        }
        let n = self.u();
        s.idx = (0..n).map(|_| self.u() as u32).collect();
        (s.w, s.h) = (self.u() as i32, self.u() as i32);
        s.px = (0..s.w * s.h).map(|_| self.b()).collect();
        s
    }
}

impl Doll {
    pub fn load(file: &str) -> Option<Doll> {
        let d = std::fs::read(file).ok()?;
        if !d.starts_with(b"DOLL1") {
            return None;
        }
        let mut r = Read(&d, 5);
        let n = r.u();
        let rest: Vec<Vec3> = (0..n).map(|_| r.v()).collect();
        let head_h = r.f();
        let (body, face) = (r.surf(), r.surf());
        let tall = body.pos.iter().map(|p| p.y).fold(0.0, f32::max);
        let mut at = [Vec3::ZERO; NJ];
        let mut set = |j: J, p: Vec3| at[j as usize] = p;
        set(J::Seat, rest[1]);
        set(J::Chest, rest[3]);
        set(J::Neck, rest[4]);
        let head = rest[5] + Vec3::Y * head_h * 0.48;
        set(J::Head, head);
        let front = face.pos.iter().map(|p| p.z).fold(head.z - 0.12, f32::min);
        set(J::Face, Vec3::new(0.0, head.y, front));
        for (a, l, u, t) in [([J::ShoulderL, J::ElbowL, J::WristL, J::HandL], [J::HipL, J::KneeL, J::AnkleL], 7, 18), ([J::ShoulderR, J::ElbowR, J::WristR, J::HandR], [J::HipR, J::KneeR, J::AnkleR], 13, 22)] {
            for (i, j) in a.into_iter().enumerate() { set(j, rest[u + i]); }
            for (i, j) in l.into_iter().enumerate() { set(j, rest[t + i]); }
        }
        Some(Doll { rest, body, face, figure: Figure { build: Build { tall, at }, has: WHOLE } })
    }
    /// Which part a bone belongs to.
    fn part(b: usize) -> Part {
        match b { 0..=3 | 6 | 12 => Part::Torso, 4 | 5 | 26..=34 => Part::Head, 7..=11 => Part::ArmL, 13..=17 => Part::ArmR, 18..=21 => Part::LegL, 22..=25 => Part::LegR, _ => Part::Torso }
    }
    /// What moves each of their bones, by where their joints are.
    pub fn bones(&self, b: &Body) -> Vec<Affine3A> {
        let of = |j: J| {
            // (a joint and the bone that turns about it are at the same place, but for the head, whose middle is meant)
            b.at(j) * Affine3A::from_translation(-self.figure.build.pos(j))
        };
        (0..self.rest.len()).map(|i| match i {
            2 => {
                let (_, qa, _) = b.at(J::Seat).to_scale_rotation_translation();
                let (_, qb, _) = b.at(J::Chest).to_scale_rotation_translation();
                let at = b.at(J::Seat).transform_point3(self.rest[2] - self.rest[1]).lerp(b.at(J::Chest).transform_point3(self.rest[2] - self.rest[3]), 0.5);
                Affine3A::from_rotation_translation(qa.slerp(qb, 0.5), at) * Affine3A::from_translation(-self.rest[2])
            }
            0..=23 => of(FIRST[i]),
            24 | 25 => of(J::AnkleR),
            26..=34 => of(J::Head),
            // a skirt hangs, and hangs down
            _ => { let s = of(J::Seat); let hip = Vec3::new(self.rest[i].x, self.rest[1].y, self.rest[i].z); let at = s.transform_point3(hip); let x = b.at(J::Seat).transform_vector3(Vec3::X); let x = Vec3::new(x.x, 0.0, x.z).normalize_or(Vec3::X); Affine3A::from_mat3_translation(Mat3::from_cols(x, Vec3::Y, x.cross(Vec3::Y)), at) * Affine3A::from_translation(-hip) }
        }).collect()
    }
    /// The same body cut into smaller pieces: no edge longer than so many metres. What is to be bent needs somewhere to bend.
    pub fn finer(&self, long: f32) -> Doll {
        let mut d = self.clone();
        for s in [&mut d.body, &mut d.face] {
            let mut todo: Vec<[u32; 3]> = s.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
            let mut done = vec![];
            while let Some(t) = todo.pop() {
                let e = [0, 1, 2].map(|i| (s.pos[t[i] as usize] - s.pos[t[(i + 1) % 3] as usize]).length());
                let k = (0..3).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(0);
                if e[k] <= long { done.extend(t); continue; }
                let (a, b, c) = (t[k] as usize, t[(k + 1) % 3] as usize, t[(k + 2) % 3]);
                let m = s.pos.len() as u32;
                s.pos.push((s.pos[a] + s.pos[b]) * 0.5);
                s.nrm.push(s.nrm[a]);
                s.uv.push((s.uv[a] + s.uv[b]) * 0.5);
                s.wgt.push(s.wgt[a]);
                s.bone.push(s.bone[a]);
                s.col.push(s.col[a]);
                todo.push([a as u32, m, c]);
                todo.push([m, b as u32, c]);
            }
            s.idx = done;
        }
        d
    }
    /// Where all their corners are.
    pub fn corners(&self, b: &Body) -> Vec<Vec3> {
        let r = self.rig(b, None);
        r.idx.iter().map(|i| r.verts[*i as usize].p).collect()
    }
    /// Them, or what there is of them, as something to draw. `press` may do more to every corner.
    pub fn rig(&self, b: &Body, press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        let m = self.bones(b);
        let w = self.body.w.max(self.face.w);
        let mut out = Rig::bare(w, self.body.h + self.face.h);
        out.px = vec![[0; 4]; (w * out.h) as usize];
        for (s, y0) in [(&self.body, 0), (&self.face, self.body.h)] {
            for y in 0..s.h { for x in 0..s.w { let mut p = s.px[(y * s.w + x) as usize]; p[3] = if p[3] < 128 { 0 } else if (230..252).contains(&p[3]) { 190 } else if (204..228).contains(&p[3]) { 236 } else { 255 }; out.px[((y0 + y) * w + x) as usize] = p; } }
            let base = out.verts.len() as u32;
            let mut own = vec![];
            for i in 0..s.pos.len() {
                let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO);
                let mut top = (0.0, 0usize);
                for k in 0..4 {
                    let g = s.wgt[i][k];
                    if g <= 0.0 { continue; }
                    let x = &m[s.bone[i][k] as usize];
                    p += x.transform_point3(s.pos[i]) * g;
                    n += x.transform_vector3(s.nrm[i]) * g;
                    if g > top.0 { top = (g, s.bone[i][k] as usize); }
                }
                if let Some(f) = press { p = f(p); }
                own.push(Self::part(top.1));
                let c = s.col[i];
                out.verts.push(Vert { p, n: n.normalize_or(Vec3::Y), uv: Vec2::new(s.uv[i].x * s.w as f32 / w as f32, (y0 as f32 + s.uv[i].y * s.h as f32) / out.h as f32), bone: BASE, polish: 0.3, tint: [c[0], c[1], c[2]], mark: 0 });
            }
            for t in s.idx.chunks_exact(3) {
                if t.iter().any(|i| b.has & own[*i as usize].bit() == 0) { continue; }
                // (pressed, a face looks wherever it has got to)
                let q = [t[0] + base, t[1] + base, t[2] + base];
                if press.is_some() {
                    let v = q.map(|i| out.verts[i as usize].p);
                    let n = (v[2] - v[0]).cross(v[1] - v[0]);
                    let n = n.normalize_or(Vec3::Y);
                    for i in q { out.verts[i as usize].n = n; }
                }
                out.idx.extend(q);
            }
        }
        out
    }
}

// ---- for whatever is pressed (`bale.rs`): the corners themselves, moved by all of their bones
impl Doll {
    /// Where their bones are when they stand, metres, in the order the game numbers them.
    pub fn rest(&self) -> &[Vec3] {
        &self.rest
    }
    /// Them, or what there is of them, with each bone moved so (from how they stand to where it is): the body and the face.
    pub fn moved_by(&self, m: &[Affine3A], has: u8) -> [crate::bale::Skin; 2] {
        [&self.body, &self.face].map(|s| {
            let top = |i: usize| (0..4).max_by(|a, b| s.wgt[i][*a].total_cmp(&s.wgt[i][*b])).map_or(0, |k| s.bone[i][k] as usize);
            crate::bale::Skin {
                pos: (0..s.pos.len()).map(|i| (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_point3(s.pos[i]) * s.wgt[i][k]).sum()).collect(),
                uv: s.uv.clone(),
                tint: s.col.clone(),
                idx: s.idx.chunks_exact(3).filter(|t| t.iter().all(|i| has & Self::part(top(*i as usize)).bit() != 0)).flatten().copied().collect(),
                w: s.w,
                h: s.h,
                px: s.px.clone(),
            }
        })
    }
}
