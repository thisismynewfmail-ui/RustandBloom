//! A real android out of the game, for pictures: `cargo run -p bloom_core --example doll -- folder` writes some of them down. Without such a file
//! machines are shown with somebody made of boxes in them, and nothing else changes.

use crate::body::{Body, Build, Figure, Part, J, NJ, WHOLE};
use crate::kit::BASE;
use crate::bale::{bale, strips, Bale, Form, Grain, Skin};
use crate::rig::{Rig, Vert};
use crate::squash::{Far, Press};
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
        self.bones_with(b, [0.0; 2])
    }
    /// The same with their hands shut so far, left and right.
    pub fn bones_with(&self, b: &Body, fist: [f32; 2]) -> Vec<Affine3A> {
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
            // (fingers, and a thumb across them)
            10 | 11 | 16 | 17 if fist[i / 16] > 0.0 => {
                let s = if i < 12 { 1.0 } else { -1.0 };
                let deg = fist[i / 16] * if i % 6 == 4 { 88.0 } else { 34.0 };
                of(FIRST[i]) * Affine3A::from_translation(self.rest[i]) * Affine3A::from_rotation_z((s * deg).to_radians()) * Affine3A::from_translation(-self.rest[i])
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
    /// What is done to a face, painted on it: lids that a hook has drawn over what shines, and how much of it still shines. `r` is what [`Doll::rig`] has made of them.
    pub fn masked(&self, r: &mut Rig, m: &crate::body::Mask) {
        let (w, y0) = (r.w as usize, self.body.h as usize);
        let (fw, fh) = (self.face.w as usize, self.face.h as usize);
        // (an eye is whatever shines, on this side of the middle or on that)
        let shines = |p: &[u8; 4]| p[3] == 190 || p[3] == 236;
        let mut eyes = [[usize::MAX, 0, usize::MAX, 0]; 2];
        for y in 0..fh { for x in 0..fw {
            if !shines(&r.px[(y0 + y) * w + x]) { continue; }
            let e = &mut eyes[(x >= fw / 2) as usize];
            *e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)];
        } }
        for (i, e) in eyes.iter().enumerate() {
            let Some(open) = m.lid[i] else { continue };
            if e[0] > e[1] { continue; }
            // the colour of the cheek under it
            let skin = r.px[(y0 + (e[3] + 2).min(fh - 1)) * w + (e[0] + e[1]) / 2];
            let skin = if shines(&skin) || skin[3] == 0 { [96, 88, 82, 255] } else { skin };
            let high = e[3] - e[2] + 1;
            let shut = (high as f32 * (1.0 - open.clamp(0.0, 1.0))).round() as usize;
            for y in 0..shut { for x in e[0]..=e[1] {
                let k = if y + 1 == shut { 0.35 } else { 0.86 };
                let p = &mut r.px[(y0 + e[2] + y) * w + x];
                *p = [(skin[0] as f32 * k) as u8, (skin[1] as f32 * k) as u8, (skin[2] as f32 * k) as u8, 255];
            } }
        }
        if let Some(k) = m.power {
            for y in 0..fh { for x in 0..fw {
                let p = &mut r.px[(y0 + y) * w + x];
                if shines(p) {
                    let white = (k - 1.0).clamp(0.0, 1.0);
                    let dim = 0.10 + 0.90 * k.min(1.0);
                    for c in 0..3 { p[c] = ((p[c] as f32 * dim) * (1.0 - white) + 255.0 * white) as u8; }
                }
            } }
        }
    }
    /// The whole of a face as somebody who is held like that has it: where the eyes look, the lips, the corners of the mouth, a feeling that has been put on it; and then lids and
    /// light ([`Doll::masked`]). Roughly, and for pictures only: the game has faces of its own.
    pub fn faced(&self, r: &mut Rig, b: &Body, h: &crate::body::Held) {
        use crate::body::Feeling as F;
        let (w, y0) = (r.w as usize, self.body.h as usize);
        let (fw, fh) = (self.face.w as i32, self.face.h as i32);
        let mut m = h.mask;
        let is = |p: &[u8; 4]| p[3] == 190 || p[3] == 236;
        let at = |x: i32, y: i32| (y0 + y.clamp(0, fh - 1) as usize) * w + x.clamp(0, fw - 1) as usize;
        let mut eyes = [[i32::MAX, -1, i32::MAX, -1]; 2];
        for y in 0..fh { for x in 0..fw { if is(&r.px[at(x, y)]) { let e = &mut eyes[(x >= fw / 2) as usize]; *e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)]; } } }
        if eyes.iter().any(|e| e[0] > e[1]) { self.masked(r, &m); return; }
        let was = r.px.clone();
        // ---- a feeling is all of it at once
        let (mut smile, mut lips, mut brow) = (m.smile, m.lips, 0i32);
        if let Some((f, k)) = m.show {
            let (s, l, lid, b) = match f { F::Joy => (0.9, 0.15, 0.85, -1), F::Fear => (-0.4, 0.40, 1.15, -2), F::Grief => (-0.9, 0.15, 0.55, -2), F::Anger => (-0.6, 0.10, 0.70, 2), F::Pain => (-0.7, 0.60, 0.25, 2), F::Surprise => (0.0, 0.85, 1.20, -3), F::Nothing => (0.0, 0.0, 0.80, 0) };
            smile = smile.or(Some(s * k));
            lips = lips.or(Some(l * k));
            for i in 0..2 { m.lid[i] = m.lid[i].or(Some(1.0 + (lid - 1.0) * k)); }
            brow = (b as f32 * k).round() as i32;
        }
        // ---- the brows go up or down
        if brow != 0 {
            let (top, from) = (eyes[0][2] - 2, (eyes[0][2] - 9).max(1));
            for y in from..top { for x in 1..fw - 1 { r.px[at(x, y)] = was[at(x, from - 1)]; } }
            for y in from..top { for x in 1..fw - 1 { let p = was[at(x, y)]; if (p[0] as i32) < was[at(x, from - 1)][0] as i32 - 40 && y + brow > 0 && y + brow < top + 2 { r.px[at(x, y + brow)] = p; } } }
        }
        // ---- the eyes turn to what they look at
        if let Some(q) = m.gaze.or(h.sees) {
            let d = b.at(J::Head).inverse().transform_point3(q);
            let z = (-d.z).max(0.05);
            for e in eyes {
                let (wide, high) = ((e[1] - e[0] + 1) as f32, (e[3] - e[2] + 1) as f32);
                // (their left is at -x, and on the left of the painting for whoever looks at it from inside: it is painted as it is seen)
                let dx = (-(d.x / z).clamp(-1.2, 1.2) * wide * 0.24).round() as i32;
                let dy = (-(d.y / z).clamp(-1.0, 1.0) * high * 0.24).round() as i32;
                for y in e[2]..=e[3] { for x in e[0]..=e[1] {
                    if !is(&was[at(x, y)]) { continue; }
                    let (mut sx, sy) = ((x - dx).clamp(e[0], e[1]), (y - dy).clamp(e[2], e[3]));
                    let step = if sx * 2 < e[0] + e[1] { 1 } else { -1 };
                    while !is(&was[at(sx, sy)]) && sx > e[0] - 1 && sx < e[1] + 1 && (sx * 2 - e[0] - e[1]).abs() > 1 { sx += step; }
                    let a = r.px[at(x, y)][3];
                    let c = was[at(sx, sy)];
                    r.px[at(x, y)] = [c[0], c[1], c[2], a];
                } }
            }
        }
        // ---- the mouth
        if smile.is_some() || lips.is_some() {
            let (cx, cy) = (fw / 2, fh * 43 / 52);
            let skin = was[at(cx, cy + 5)];
            for y in cy - 3..=cy + 3 { for x in cx - 6..=cx + 6 { r.px[at(x, y)] = skin; } }
            let (s, l) = (smile.unwrap_or(0.0), lips.unwrap_or(0.0));
            let half = 5 - (l * 1.5) as i32;
            for x in -half..=half {
                let u = x as f32 / half as f32;
                let mid = cy - (s * 2.2 * u * u).round() as i32;
                let open = (l * 3.4 * (1.0 - u * u).max(0.0).sqrt()).round() as i32;
                for y in -open / 2..=open - open / 2 { r.px[at(cx + x, mid + y)] = if open > 2 && y == -open / 2 + 1 && x.abs() < half - 1 { [206, 200, 192, 255] } else { [44, 22, 26, 255] }; }
            }
        }
        // (the painting is as somebody who stands before them sees it: their left is on its right)
        m.lid.swap(0, 1);
        self.masked(r, &m);
    }
    /// Where all their corners are.
    pub fn corners(&self, b: &Body) -> Vec<Vec3> {
        let r = self.rig(b, None);
        r.idx.iter().map(|i| r.verts[*i as usize].p).collect()
    }
    /// Them, or what there is of them, as something to draw. `press` may do more to every corner.
    pub fn rig(&self, b: &Body, press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        self.rig_with(b, [0.0; 2], press)
    }
    /// The same with their hands shut so far, left and right.
    pub fn rig_with(&self, b: &Body, fist: [f32; 2], press: Option<&dyn Fn(Vec3) -> Vec3>) -> Rig {
        let m = self.bones_with(b, fist);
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

// ---- pressed (`squash.rs`, `bale.rs`)
impl Doll {
    /// Them, or what there is of them, bent so: the body and the face, each with its painting.
    pub fn skins(&self, b: &Body) -> [Skin; 2] {
        let m = self.bones(b);
        [&self.body, &self.face].map(|s| {
            let top = |i: usize| (0..4).max_by(|a, b| s.wgt[i][*a].total_cmp(&s.wgt[i][*b])).map_or(0, |k| s.bone[i][k] as usize);
            Skin {
                pos: (0..s.pos.len()).map(|i| (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| m[s.bone[i][k] as usize].transform_point3(s.pos[i]) * s.wgt[i][k]).sum()).collect(),
                uv: s.uv.clone(),
                tint: s.col.clone(),
                idx: s.idx.chunks_exact(3).filter(|t| t.iter().all(|i| b.has & Self::part(top(*i as usize)).bit() != 0)).flatten().copied().collect(),
                w: s.w,
                h: s.h,
                px: s.px.clone(),
            }
        })
    }
    /// Pressed for good, about the middle of what they are now: folded so, into a block or a plate half as large as that.
    fn done(&self, ball: &Body, shut: Vec3, form: Form, living: bool, seed: u64) -> Bale {
        let mut s = self.skins(ball);
        let (mid, _) = crate::squash::room(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])));
        for s in &mut s {
            s.pos.iter_mut().for_each(|p| *p -= mid);
            *s = s.finer(0.035).0;
        }
        let far = Far::of(s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize]))).into(shut);
        let b = bale(&s, living, &Press::shut(&far, seed), form, &Grain::of(seed, form));
        let face = Skin { w: s[1].w, h: s[1].h, px: s[1].px.clone(), ..b.face };
        Bale { face, ..b }
    }
    /// The same as something to draw.
    pub fn baled(&self, ball: &Body, shut: Vec3, form: Form, seed: u64) -> Rig {
        let b = self.done(ball, shut, form, true, seed);
        painted(&[&b.body, &b.face])
    }
    /// And torn lengthwise, once they have been rolled flat: what lies there then, on the ground.
    pub fn stripped(&self, lying: &Body, seed: u64) -> Rig {
        let mut s = strips(&self.done(lying, Vec3::new(9.0, 9.0, 0.0125), Form::Plate, false, seed), seed);
        // (seen from either side)
        let back: Vec<u32> = s.idx.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        s.idx.extend(back);
        painted(&[&s])
    }
}
/// Whatever has a painting of its own, as something to draw.
fn painted(of: &[&Skin]) -> Rig {
    let w = of.iter().map(|s| s.w).max().unwrap_or(1);
    let mut out = Rig::bare(w, of.iter().map(|s| s.h).sum());
    out.px = vec![[0; 4]; (w * out.h) as usize];
    let mut y0 = 0;
    for s in of {
        for y in 0..s.h {
            for x in 0..s.w {
                let mut p = s.px[(y * s.w + x) as usize];
                p[3] = if p[3] < 128 { 0 } else if (230..252).contains(&p[3]) { 190 } else if (204..228).contains(&p[3]) { 236 } else { 255 };
                out.px[((y0 + y) * w + x) as usize] = p;
            }
        }
        for t in s.idx.chunks_exact(3) {
            let v = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
            let n = (v[2] - v[0]).cross(v[1] - v[0]).normalize_or(Vec3::Y);
            for i in t {
                let (uv, c) = (s.uv[*i as usize], s.tint[*i as usize]);
                out.idx.push(out.verts.len() as u32);
                out.verts.push(Vert { p: s.pos[*i as usize], n, uv: Vec2::new(uv.x * s.w as f32 / w as f32, (y0 as f32 + uv.y * s.h as f32) / out.h as f32), bone: BASE, polish: 0.3, tint: [c[0], c[1], c[2]], mark: 0 });
            }
        }
        y0 += s.h;
    }
    out
}
