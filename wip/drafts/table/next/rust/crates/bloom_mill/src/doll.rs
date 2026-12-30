//! A real android out of the game, for pictures: `cargo run -p bloom_core --example doll -- folder` writes some of them down. Without such a file
//! machines are shown with somebody made of boxes in them, and nothing else changes.

use crate::body::{Body, Build, Figure, Part, J, NJ, WHOLE};
use crate::kit::BASE;
use crate::bale::{bale, strips, Bale, Form, Grain, Skin};
use crate::peel::Plate;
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
    /// what make they are, by the name of the file ([`kind_of`])
    pub kind: u8,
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
        Some(Doll { kind: kind_of(file.rsplit('/').next().unwrap_or(file)), rest, body, face, figure: Figure { build: Build { tall, at }, has: WHOLE } })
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
        self.bones_bent(b, fist.map(|f| [f * 88.0, f * 34.0]), 0.0)
    }
    /// The same, fingers and thumb of either hand by degrees, and sitting or not (0 .. 1): then their skirt lies over their knees.
    pub fn bones_bent(&self, b: &Body, hands: [[f32; 2]; 2], sits: f32) -> Vec<Affine3A> {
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
            10 | 11 | 16 | 17 if hands[i / 16][(i % 6 != 4) as usize] != 0.0 => {
                let s = if i < 12 { 1.0 } else { -1.0 };
                let deg = hands[i / 16][(i % 6 != 4) as usize];
                of(FIRST[i]) * Affine3A::from_translation(self.rest[i]) * Affine3A::from_rotation_z((s * deg).to_radians()) * Affine3A::from_translation(-self.rest[i])
            }
            0..=23 => of(FIRST[i]),
            24 | 25 => of(J::AnkleR),
            26..=34 => of(J::Head),
            // a skirt lies over the knees of whoever sits: before them it is over their thighs, and behind them under
            _ if sits > 0.0 => {
                let s = of(J::Seat);
                let hip = Vec3::new(self.rest[i].x, self.rest[1].y, self.rest[i].z);
                let wide = self.rest[35..].iter().map(|r| (r.z - self.rest[1].z).abs()).fold(0.02, f32::max);
                let front = -(self.rest[i].z - self.rest[1].z) / wide;
                // (straight up, however far they lean over; and if their knees are higher than their hips, over their knees all the same)
                let at = s.transform_point3(hip) + Vec3::Y * sits * self.figure.build.tall / 1.65 * (0.012 + 0.060 * front);
                let x = b.at(J::Seat).transform_vector3(Vec3::X);
                let x = Vec3::new(x.x, 0.0, x.z).normalize_or(Vec3::X);
                let z = x.cross(Vec3::Y);
                let thigh = [(J::HipL, J::KneeL), (J::HipR, J::KneeR)].into_iter().map(|(h, k)| { let d = Vec3::from(b.at(k).translation - b.at(h).translation); (-d.dot(z)).atan2(-d.y).to_degrees() }).fold(84.0, f32::max).min(104.0);
                let down = Affine3A::from_mat3_translation(Mat3::from_cols(x, Vec3::Y, z), at);
                down * Affine3A::from_rotation_x((thigh * sits).to_radians()) * Affine3A::from_translation(-hip)
            }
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
        self.skinned(b, self.bones_with(b, fist), press, &|_, _| true)
    }
    /// The same as somebody who is held like that has them: their hands joint by joint, and sitting, if they sit.
    pub fn rig_held(&self, b: &Body, h: &crate::body::Held) -> Rig {
        use crate::body::{FINGERS, THUMB};
        let hands = std::array::from_fn(|i| { let f = h.fist[i].unwrap_or(0.0); [h.bent[i][FINGERS].unwrap_or(f * 88.0), h.bent[i][THUMB].unwrap_or(f * 34.0)] });
        self.skinned(b, self.bones_bent(b, hands, h.sits), None, &|_, _| true)
    }
    /// Where a plate of theirs is cut out of them ([`Plate`]), as they stand: from how high to how high, a place on the plane behind which it does not go, which way is out, and its middle. Nothing, if
    /// there is nothing of that sort on them.
    fn cut(&self, p: Plate) -> Option<([f32; 2], Vec3, Vec3, Vec3)> {
        let s = &self.body;
        // (of the part by itself: a skirt is not a part of anybody)
        let own: Vec<Vec3> = (0..s.pos.len()).filter(|i| { let k = (0..4).max_by(|a, b| s.wgt[*i][*a].total_cmp(&s.wgt[*i][*b])).unwrap_or(0); let b = s.bone[*i][k] as usize; b < 35 && Self::part(b) == p.of() }).map(|i| s.pos[i]).collect();
        let boxed = |v: &mut dyn Iterator<Item = Vec3>| v.fold((Vec3::MAX, Vec3::MIN), |b, q| (b.0.min(q), b.1.max(q)));
        let (lo, hi) = boxed(&mut own.iter().copied());
        if lo.x > hi.x { return None; }
        let band = p.band(lo.y, hi.y);
        let (lo, hi) = boxed(&mut own.iter().copied().filter(|q| q.y >= band[0] && q.y <= band[1]));
        if lo.x > hi.x { return None; }
        let (at, out) = p.half(lo, hi);
        let (lo, hi) = boxed(&mut own.iter().copied().filter(|q| q.y >= band[0] && q.y <= band[1] && (*q - at).dot(out) >= 0.0));
        (lo.x < hi.x).then(|| (band, at, out, (lo + hi) * 0.5))
    }
    /// A plate of theirs by itself: where its middle is, its outside to -z of that. Its inside is dark. What is thinner than a hand is cut as finely as this doll is made ([`Doll::finer`]).
    /// `casing`: they have something on, and what is under that is of such a colour.
    pub fn plate(&self, p: Plate, at: Affine3A, casing: Option<[u8; 3]>) -> Option<Rig> {
        let (band, on, out, mid) = self.cut(p)?;
        let m = at * Affine3A::from_quat(p.turn().inverse()) * Affine3A::from_translation(-mid);
        let b = Body { has: p.of().bit(), ..Body::default() };
        let mut r = self.skinned(&b, vec![m; self.rest.len()], None, &|bone, q| bone < 35 && Self::part(bone) == p.of() && q.y >= band[0] && q.y <= band[1] && (q - on).dot(out) >= 0.0);
        if let Some(c) = casing {
            let w = r.w as usize;
            for (i, q) in r.px.iter_mut().enumerate() { let k = 0.90 + 0.10 * crate::dice::at((i % w) as i32 / 2, (i / w) as i32 / 2, 7); if q[3] > 0 { *q = [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8, 255]; } }
            for v in &mut r.verts { v.tint = [255; 3]; }
        }
        Self::lined(&mut r);
        Some(r)
    }
    /// What is left of them without such plates: held like that, and where a back has been one sees what is behind it. `cloth`: they have something on, and that stays as it is.
    pub fn rig_without(&self, b: &Body, h: &crate::body::Held, off: &[Plate], cloth: bool) -> Vec<Rig> {
        let mut out = vec![];
        if cloth || off.is_empty() { return vec![self.rig_held(b, h)]; }
        let cuts: Vec<(Plate, _)> = off.iter().filter_map(|p| self.cut(*p).map(|c| (*p, c))).collect();
        use crate::body::{FINGERS, THUMB};
        let hands = std::array::from_fn(|i| { let f = h.fist[i].unwrap_or(0.0); [h.bent[i][FINGERS].unwrap_or(f * 88.0), h.bent[i][THUMB].unwrap_or(f * 34.0)] });
        let mut r = self.skinned(b, self.bones_bent(b, hands, h.sits), None, &|bone, q| !cuts.iter().any(|(p, (band, on, out, _))| bone < 35 && Self::part(bone) == p.of() && q.y >= band[0] && q.y <= band[1] && (q - *on).dot(*out) >= 0.0));
        Self::lined(&mut r);
        out.push(r);
        if off.contains(&Plate::Back) {
            let mut k = crate::kit::Bench::new(5);
            crate::peel::under(&mut k);
            let mut f = Rig::of(k);
            let x = b.at(J::Chest) * Affine3A::from_scale(Vec3::splat(b.tall / 1.65));
            for v in &mut f.verts { (v.p, v.n) = (x.transform_point3(v.p), x.transform_vector3(v.n).normalize_or(Vec3::Y)); }
            out.push(f);
        }
        out
    }
    /// The same shell seen from within: dark, and a little farther in.
    fn lined(r: &mut Rig) {
        let base = r.verts.len() as u32;
        let inner: Vec<Vert> = r.verts.iter().map(|v| Vert { p: v.p - v.n * 0.006, n: -v.n, tint: v.tint.map(|c| (c as f32 * 0.26) as u8), ..*v }).collect();
        r.verts.extend(inner);
        let back: Vec<u32> = r.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]).collect();
        r.idx.extend(back);
    }
    /// An arm by itself, or so much of it as is wanted, bent like that, and lying there: `at` is where the joint is that it begins at ([`crate::score::Share`]).
    pub fn arm(&self, right: bool, bend: &crate::body::Bend, share: crate::score::Share, at: Affine3A) -> Rig {
        use crate::body::{FINGERS, HANGS, THUMB};
        use crate::score::Share;
        let b = self.figure.arm_bent(right, bend);
        let first = if right { 13 } else { 7 };
        let begins = b.at(match (share, right) { (Share::All | Share::Upper, false) => J::ShoulderL, (Share::All | Share::Upper, true) => J::ShoulderR, (Share::Lower, false) => J::ElbowL, (Share::Lower, true) => J::ElbowR, (Share::Hand, false) => J::WristL, (Share::Hand, true) => J::WristR });
        // (a wrist that is bent is bent against what there is over it: the hand is measured from the forearm)
        let begins = if share == Share::Hand { let e = b.at(if right { J::ElbowR } else { J::ElbowL }); Affine3A { matrix3: e.matrix3, translation: begins.translation } } else { begins };
        let b = b.moved(at * begins.inverse());
        let hand = [bend[FINGERS].unwrap_or(HANGS[FINGERS]), bend[THUMB].unwrap_or(HANGS[THUMB])];
        let (wrist, k) = (self.rest[first + 2].y, self.figure.build.tall / 1.65);
        self.skinned(&b, self.bones_bent(&b, [hand; 2], 0.0), None, &|bone, p| match share { Share::All => true, Share::Upper => bone == first, Share::Lower => bone > first, Share::Hand => bone > first + 1 || bone == first + 1 && p.y < wrist + 0.115 * k })
    }
    /// Something that has been written to a file in the same way and is not somebody, or not any more: all of it, as it is, there.
    pub fn thing(&self, at: Affine3A) -> Rig {
        self.skinned(&Body { has: WHOLE, ..Default::default() }, vec![at; 256], None, &|_, _| true)
    }
    /// `keep`: which of their corners are wanted at all, by the bone each hangs on and where it is as they stand.
    fn skinned(&self, b: &Body, m: Vec<Affine3A>, press: Option<&dyn Fn(Vec3) -> Vec3>, keep: &dyn Fn(usize, Vec3) -> bool) -> Rig {
        let w = self.body.w.max(self.face.w);
        let mut out = Rig::bare(w, self.body.h + self.face.h);
        out.px = vec![[0; 4]; (w * out.h) as usize];
        for (s, y0) in [(&self.body, 0), (&self.face, self.body.h)] {
            for y in 0..s.h { for x in 0..s.w { let mut p = s.px[(y * s.w + x) as usize]; p[3] = if p[3] < 128 { 0 } else if (230..252).contains(&p[3]) { 190 } else if (204..228).contains(&p[3]) { 236 } else { 255 }; out.px[((y0 + y) * w + x) as usize] = p; } }
            let base = out.verts.len() as u32;
            let mut own = vec![];
            let mut wanted = vec![];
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
                wanted.push(keep(top.1, s.pos[i]));
                let c = s.col[i];
                out.verts.push(Vert { p, n: n.normalize_or(Vec3::Y), uv: Vec2::new(s.uv[i].x * s.w as f32 / w as f32, (y0 as f32 + s.uv[i].y * s.h as f32) / out.h as f32), bone: BASE, polish: 0.3, tint: [c[0], c[1], c[2]], mark: 0 });
            }
            for t in s.idx.chunks_exact(3) {
                if t.iter().any(|i| b.has & own[*i as usize].bit() == 0 || !wanted[*i as usize]) { continue; }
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

// ---------------------------------------------------------------- a head in pieces, for the copyist

/// What a face is doing, as far as it can be painted on a real one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// -1 .. 1: to their right, and up
    pub gaze: [f32; 2],
    /// theirs, left and right
    pub lid: [f32; 2],
    pub smile: Option<f32>,
    /// how far the mouth is open
    pub open: f32,
    pub power: f32,
    pub show: Option<(crate::body::Feeling, f32)>,
    /// a lamp behind the skull
    pub through: f32,
    /// how much of each coat of paint is on it: ground, cheeks, lids with all that is between them, brows, mouth
    pub coats: [f32; 5],
}
impl Default for Face {
    fn default() -> Face {
        Face { gaze: [0.0; 2], lid: [1.0; 2], smile: None, open: 0.0, power: 1.0, show: None, through: 0.0, coats: [1.0; 5] }
    }
}
impl Face {
    /// What a machine does to somebody's face just now, and where they look: `sees` in the room, `b` themselves.
    pub fn of(h: &crate::body::Held, b: &Body) -> Face {
        let m = &h.mask;
        let look = m.gaze.or(h.sees).map(|p| {
            let d = b.at(J::Head).inverse().transform_vector3(p - b.pos(J::Face)).normalize_or(Vec3::NEG_Z);
            [(d.x.atan2(-d.z) / 0.75).clamp(-1.0, 1.0), (d.y.asin() / 0.50).clamp(-1.0, 1.0)]
        }).unwrap_or([0.0; 2]);
        Face { gaze: look, lid: [m.lid[0].unwrap_or(1.0), m.lid[1].unwrap_or(1.0)], smile: m.smile, open: m.lips.unwrap_or(0.0), power: m.power.unwrap_or(1.0), show: m.show, through: m.through.unwrap_or(0.0), coats: [1.0; 5] }
    }
}
/// Where on a face of that make what is: brows (from, to, how high), the mouth (its middle, half its width), the cheeks (middles, half their size), a square of bare skin. In squares of the picture;
/// what is their right is on its left.
struct Plan { brow: [[i32; 3]; 2], mouth: [i32; 3], cheek: [[i32; 2]; 2], wide: i32, skin: [i32; 2] }
fn plan(kind: u8) -> Option<Plan> {
    match kind {
        2 => Some(Plan { brow: [[8, 20, 11], [32, 44, 11]], mouth: [25, 44, 5], cheek: [[7, 40], [43, 40]], wide: 6, skin: [16, 46] }),
        1 => Some(Plan { brow: [[8, 21, 13], [30, 43, 13]], mouth: [25, 41, 4], cheek: [[8, 34], [43, 34]], wide: 3, skin: [17, 33] }),
        _ => None,
    }
}
/// What make somebody is, by the name of their file: 0 basic, 1 fembot, 2 nandroid, 3 labour, 4 service.
pub fn kind_of(name: &str) -> u8 {
    match &name[..name.len().min(3)] { "bas" => 0, "fem" => 1, "nan" => 2, "lab" => 3, _ => 4 }
}

impl Doll {
    /// Paint what the face does on something that [`Doll::rig`] or [`Kit`] has made of them.
    pub fn wears(&self, r: &mut Rig, kind: u8, f: &Face) {
        let (w, y0) = (r.w as usize, self.body.h as usize);
        let (fw, fh) = (self.face.w, self.face.h);
        let was: Vec<[u8; 4]> = (0..fh).flat_map(|y| (0..fw).map(move |x| (x, y))).map(|(x, y)| r.px[(y0 + y as usize) * w + x as usize]).collect();
        let at = |x: i32, y: i32| was[(y.clamp(0, fh - 1) * fw + x.clamp(0, fw - 1)) as usize];
        let shines = |p: [u8; 4]| p[3] == 190 || p[3] == 236;
        let mut now = was.clone();
        let put = |now: &mut Vec<[u8; 4]>, x: i32, y: i32, c: [u8; 4]| if (0..fw).contains(&x) && (0..fh).contains(&y) { now[(y * fw + x) as usize] = c };
        // a feeling is lids, brows and a mouth
        use crate::body::Feeling as E;
        let k = f.show.map_or(0.0, |s| s.1.clamp(0.0, 1.0));
        let (lid, tilt, high, smile, open, tears) = match f.show.map(|s| s.0) {
            None => (1.0, 0.0, 0.0, None, 0.0, 0.0),
            Some(E::Joy) => (0.92, 0.2, 0.5, Some(1.0), 0.15, 0.0),
            Some(E::Fear) => (1.2, 1.0, 0.8, Some(-0.5), 0.35, 0.0),
            Some(E::Grief) => (0.62, 1.0, 0.0, Some(-1.0), 0.0, 1.0),
            Some(E::Anger) => (0.72, -1.0, -0.6, Some(-0.8), 0.0, 0.0),
            Some(E::Pain) => (0.22, -0.8, -0.4, Some(-0.9), 0.75, 0.4),
            Some(E::Surprise) => (1.2, 0.1, 1.0, Some(0.0), 0.8, 0.0),
            Some(E::Nothing) => (0.80, 0.0, 0.0, Some(0.0), 0.0, 0.0),
        };
        // ---- eyes: whatever shines, and moves in its frame
        let mut eyes = [[i32::MAX, 0, i32::MAX, 0]; 2];
        for y in 0..fh { for x in 0..fw { if shines(at(x, y)) { let e = &mut eyes[(x >= fw / 2) as usize]; *e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)]; } } }
        if kind == 1 || kind == 2 {
            let far = if kind == 2 { [6.0, 5.0] } else { [2.6, 1.4] };
            let (dx, dy) = ((-f.gaze[0] * far[0]).round() as i32, (-f.gaze[1] * far[1]).round() as i32);
            for e in &eyes {
                if e[0] > e[1] { continue; }
                // (round what moves there is the rim of the same eye, or the white of it)
                let rim = if kind == 2 { at(e[0] + 2, (e[2] + e[3]) / 2) } else { [38, 24, 32, 255] };
                for y in e[2]..=e[3] { for x in e[0]..=e[1] {
                    if kind == 2 { if shines(at(x, y)) { let q = at(x - dx, y - dy); let inside = (x - dx - 2 >= e[0]) && (x - dx + 2 <= e[1]) && y - dy > e[2] && y - dy < e[3] && shines(q); let edge = x <= e[0] + 1 || x >= e[1] - 1 || y >= e[3] - 1; put(&mut now, x, y, if edge { at(x, y) } else if inside { q } else { rim }); } }
                    else if shines(at(x, y)) { put(&mut now, x, y, rim); }
                } }
                if kind == 1 { for y in e[2]..=e[3] { for x in e[0]..=e[1] { if shines(at(x, y)) { put(&mut now, x + dx, y + dy, at(x, y)); } } } }
            }
        }
        // ---- what burns behind them
        for p in now.iter_mut().filter(|p| shines(**p)) {
            let white = (f.power - 1.0).clamp(0.0, 1.0);
            let dim = 0.10 + 0.90 * f.power.min(1.0);
            for c in 0..3 { p[c] = ((p[c] as f32 * dim) * (1.0 - white) + 255.0 * white) as u8; }
            if f.power < 0.3 { p[3] = 255; }
        }
        // ---- the lids come down over them
        for (i, e) in eyes.iter().enumerate() {
            if e[0] > e[1] { continue; }
            // (theirs on the right is on the left of the picture)
            let open = f.lid[1 - i] * (1.0 - k) + lid * f.lid[1 - i].min(1.0) * k;
            let skin = plan(kind).map_or([70, 62, 56, 255], |p| at(p.skin[0], p.skin[1]));
            let shut = (((e[3] - e[2] + 1) as f32) * (1.0 - open.clamp(0.0, 1.0))).round() as i32;
            for y in 0..shut { for x in e[0]..=e[1] { let q = if y + 1 == shut { 0.30 } else { 0.90 }; put(&mut now, x, e[2] + y, [(skin[0] as f32 * q) as u8, (skin[1] as f32 * q) as u8, (skin[2] as f32 * q) as u8, 255]); } }
        }
        if let Some(p) = plan(kind) {
            let skin = at(p.skin[0], p.skin[1]);
            let line = |a: [u8; 4], q: f32| [(a[0] as f32 * q) as u8, (a[1] as f32 * q) as u8, (a[2] as f32 * q) as u8, 255];
            let differs = |a: [u8; 4], b: [u8; 4]| (0..3).map(|i| (a[i] as i32 - b[i] as i32).abs()).sum::<i32>() > 40;
            // ---- brows, where a feeling has taken hold of them
            if k > 0.05 {
                for (i, b) in p.brow.iter().enumerate() {
                    let ink = (b[0]..=b[1]).flat_map(|x| (b[2] - 2..=b[2] + 2).map(move |y| (x, y))).map(|(x, y)| at(x, y)).min_by_key(|c| c[0] as u32 + c[1] as u32 + c[2] as u32).unwrap_or([60, 40, 30, 255]);
                    for x in b[0] - 1..=b[1] + 1 { for y in b[2] - 3..=b[2] + 3 { if differs(at(x, y), skin) { put(&mut now, x, y, skin); } } }
                    for x in b[0]..=b[1] {
                        let u = (x - b[0]) as f32 / (b[1] - b[0]) as f32;
                        let inner = if i == 0 { u } else { 1.0 - u };
                        put(&mut now, x, b[2] - ((tilt * k * (inner - 0.4) * 5.0) + high * k * 2.0).round() as i32, ink);
                    }
                }
            }
            // ---- the mouth
            let bend = match (smile, f.smile) { (Some(a), b) => Some(a * k + b.unwrap_or(0.12) * (1.0 - k)), (None, b) => b };
            let gape = (open * k).max(f.open);
            if bend.is_some() || gape > 0.04 {
                let [cx, cy, hw] = p.mouth;
                let ink = line(at(cx, cy), if kind == 2 { 0.55 } else { 0.8 });
                for y in cy - 4..=cy + 5 { for x in cx - hw - 2..=cx + hw + 2 { if differs(at(x, y), skin) { put(&mut now, x, y, skin); } } }
                let v = bend.unwrap_or(0.12);
                let half = if gape > 0.3 { hw - 1 } else { hw };
                for x in -half..=half {
                    let u = x as f32 / half as f32;
                    let y = cy as f32 + v * 2.6 * (0.5 - u * u);
                    let h = (gape * 6.0 * (1.0 - u * u).max(0.0).sqrt()).round() as i32;
                    for q in 0..=h { put(&mut now, cx + x, y.round() as i32 - h / 2 + q, if h > 1 && q > 0 && q < h { [34, 10, 14, 255] } else { ink }); }
                }
            }
            if tears * k > 0.1 { for e in &eyes { let x = (e[0] + e[1]) / 2 + 2; for y in e[3] + 1..=(e[3] as f32 + 1.0 + 13.0 * k * tears) as i32 { put(&mut now, x + (y / 5) % 2, y, [150, 190, 226, 255]); } } }
            // ---- how far it has been painted
            if f.coats.iter().any(|c| *c < 0.999) {
                for y in 0..fh { for x in 0..fw {
                    let c = now[(y * fw + x) as usize];
                    let near = |m: [i32; 2], r: i32| (x - m[0]).pow(2) + (y - m[1]).pow(2) <= r * r;
                    let eye = eyes.iter().any(|e| e[0] <= e[1] && x >= e[0] - 2 && x <= e[1] + 2 && y >= e[2] - 2 && y <= e[3] + 2);
                    let hole = eyes.iter().any(|e| e[0] <= e[1] && x >= e[0] && x <= e[1] && y >= e[2] && y <= e[3]) && shines(at(x, y));
                    let odd = differs(at(x, y), skin);
                    let coat = if eye && (odd || hole) { 2 } else if odd && p.brow.iter().any(|b| x >= b[0] - 1 && x <= b[1] + 1 && (y - b[2]).abs() <= 3) { 3 } else if odd && (y - p.mouth[1]).abs() <= 5 && (x - p.mouth[0]).abs() <= p.mouth[2] + 2 { 4 } else if odd && p.cheek.iter().any(|m| near(*m, p.wide + 1)) { 1 } else { 0 };
                    // (it goes on in strokes, from side to side)
                    let on = |i: usize| { let u = ((x + (y / 4) % 2 * 9) as f32 / (fw + 9) as f32 * 0.25 + (y / 4) as f32 / (fh / 4) as f32 * 0.70) + crate::dice::at(x / 2, y, 5) * 0.05; u < f.coats[i] };
                    let bare = { let q = 0.62 + 0.10 * crate::dice::soft(x as f32 / 5.0, y as f32 / 5.0, 9); [(196.0 * q) as u8, (188.0 * q) as u8, (174.0 * q) as u8, 255] };
                    let ground = if on(0) { skin } else { bare };
                    let c = match coat { 0 => if on(0) { c } else { bare }, 2 if !on(2) => if hole { [0; 4] } else { ground }, i if on(i) => c, _ => ground };
                    put(&mut now, x, y, c);
                } }
            }
        }
        // ---- a lamp behind it: the shell glows, and what is in it stands before the light
        if f.through > 0.02 {
            for y in 0..fh { for x in 0..fw {
                let (u, v) = ((x as f32 - 25.5) / 26.0, (y as f32 - 25.5) / 26.0);
                let socket = [(-0.48f32, -0.05f32), (0.48, -0.05)].iter().any(|c| { let d = ((u - c.0) / 0.34).hypot((v - c.1) / 0.36); (0.72..1.0).contains(&d) });
                let teeth = (0.46..0.86).contains(&v) && u.abs() < 0.62 && (x % 5 < 4) && (y % 9 != 0);
                let cog = { let d = ((u.abs() - 0.86) / 0.2).hypot((v - 0.42) / 0.2); d < 1.0 && ((v - 0.42).atan2(u.abs() - 0.86) * 4.0).sin() > -0.4 };
                let wire = crate::dice::soft(u * 9.0, v * 5.0 + 3.0, 17);
                let dark = socket || teeth || cog || (v < -0.45 && (wire - 0.5).abs() < 0.10) || (v.abs() < 0.9 && u.abs() < 0.05 && v < 0.35 && v > 0.05);
                let q = if dark { [120.0f32, 30.0, 14.0] } else { [255.0, 158.0 - 34.0 * (u * u + v * v), 84.0 - 30.0 * (u * u + v * v)] };
                let c = now[(y * fw + x) as usize];
                let m = f.through.min(1.0) * 0.86;
                put(&mut now, x, y, [(c[0] as f32 * (1.0 - m) + q[0] * m) as u8, (c[1] as f32 * (1.0 - m) + q[1] * m) as u8, (c[2] as f32 * (1.0 - m) + q[2] * m) as u8, if c[3] == 0 { 0 } else if m > 0.3 && !dark { 236 } else { c[3] }]);
            } }
        }
        for y in 0..fh { for x in 0..fw { r.px[(y0 + y as usize) * w + x as usize] = now[(y * fw + x) as usize]; } }
    }
}

/// So many pieces a head comes in: what is inside, two eyes, back, crown, two cheeks, jaw, face, and hair in fourteen bunches from the nape up.
pub const PIECES: usize = 23;
/// A head in pieces, measured from the end of its neck. In the game it is their own (`droid::form::kit_of`); for a picture a doll is cut up, and something is put inside.
#[derive(Clone, Debug)]
pub struct Kit {
    /// shell, face and hair: the part of a corner is the number of its piece, and one more
    shell: Rig,
    /// the same for what is inside, and the eyes
    inside: Rig,
    /// where the two eyes turn
    pub eyes: [Vec3; 2],
    pub kind: u8,
    /// half how wide, and how high, and how deep: the lowest and the highest corner of the shell
    pub lo: Vec3,
    pub hi: Vec3,
}
impl Kit {
    pub fn of(d: &Doll, kind: u8) -> Kit {
        let whole = d.rig(&d.figure.piece(Part::Head), None);
        let n = d.body.pos.len();
        // which sort of thing a triangle is: by where it is painted, by the bone it goes with, and by all that hangs together with it
        #[derive(Clone, Copy, PartialEq)]
        enum Sort { Neck, Hair, Scalp, Cap, Shell, Face }
        type Key = [i32; 3];
        let place = |i: u32| (whole.verts[i as usize].p * 2000.0).round().as_ivec3().to_array();
        let mut join: std::collections::HashMap<Key, Key> = Default::default();
        fn find(j: &mut std::collections::HashMap<Key, Key>, k: Key) -> Key { let mut k = k; loop { let p = *j.entry(k).or_insert(k); if p == k { return k; } k = p; } }
        for t in whole.idx.chunks_exact(3) { let a = find(&mut join, place(t[0])); for i in &t[1..] { let b = find(&mut join, place(*i)); join.insert(b, a); } }
        let mut room: std::collections::HashMap<Key, (Vec3, Vec3)> = Default::default();
        for t in whole.idx.chunks_exact(3) { let e = room.entry(find(&mut join, place(t[0]))).or_insert((Vec3::MAX, Vec3::MIN)); for i in t { let p = whole.verts[*i as usize].p; *e = (e.0.min(p), e.1.max(p)); } }
        let of = |j: &mut std::collections::HashMap<Key, Key>, t: &[u32]| room[&find(j, place(t[0]))];
        let sort = |j: &mut std::collections::HashMap<Key, Key>, t: &[u32]| {
            let i = t[0] as usize;
            if i >= n { return Sort::Face; }
            let uv = d.body.uv[i];
            let bone = (0..4).max_by(|a, b| d.body.wgt[i][*a].total_cmp(&d.body.wgt[i][*b])).map_or(5, |k| d.body.bone[i][k]);
            let (l, u) = of(j, t);
            if bone == 4 { Sort::Neck } else if uv.y > 0.80 || (l.y < 0.0 && u.y > 0.40) { Sort::Hair } else if uv.y > 0.66 { Sort::Scalp } else if uv.x > 0.70 { Sort::Cap } else { Sort::Shell }
        };
        let (mut lo, mut hi, mut top) = (Vec3::MAX, Vec3::MIN, 0.0f32);
        for t in whole.idx.chunks_exact(3) { match sort(&mut join, t) { Sort::Shell => for i in t { let p = whole.verts[*i as usize].p; (lo, hi) = (lo.min(p), hi.max(p)); }, Sort::Scalp => for i in t { top = top.max(whole.verts[*i as usize].p.y); }, _ => {} } }
        // (whoever's skull is only painted under the hair gets one of the same shape, bare)
        let bald = top > hi.y + 0.05;
        if bald { hi.y = top; }
        if kind == 4 { (lo.y, hi.y) = (0.40, 0.60); }
        let mid = (lo + hi) * 0.5;
        let half = (hi - lo) * 0.5;
        let front = whole.verts[n..].iter().map(|v| v.p.z).fold(f32::MAX, f32::min);
        let bare = whole.idx.chunks_exact(3).filter(|t| sort(&mut join, t) == Sort::Shell).max_by(|a, b| { let l = |t: &[u32]| { let [p, q, r] = [0, 1, 2].map(|k| whole.verts[t[k] as usize].p); (q - p).cross(r - p).length() }; l(a).total_cmp(&l(b)) }).map_or(Vec2::ZERO, |t| (whole.verts[t[0] as usize].uv + whole.verts[t[1] as usize].uv + whole.verts[t[2] as usize].uv) / 3.0);
        let mut shell = Rig::bare(whole.w, whole.h);
        shell.px = whole.px.clone();
        shell.bones = (0..PIECES + 1).map(|_| shell.bones[0].clone()).collect();
        // a lock is whatever hangs together; it goes with the bunch whose root is nearest to the top of it
        let roots: Vec<Vec3> = (0..14).map(|i| crate::station::copyist::root(i, half * 2.0) + mid).collect();
        let nearest = |p: Vec3| (0..14).min_by(|a, b| { let f = |i: &usize| { let q = roots[*i] - p; q.x * q.x + q.z * q.z + 0.1 * q.y * q.y }; f(a).total_cmp(&f(b)) }).unwrap_or(0);
        // seams, in thirteenths of the height and of the depth: crown, jaw, back, the middle, and where the face begins
        let cuts: [(Vec3, f32); 6] = [(Vec3::Y, lo.y + (hi.y - lo.y) * 10.0 / 13.0), (Vec3::Y, lo.y + (hi.y - lo.y) * 3.3 / 13.0), (Vec3::Z, lo.z + (hi.z - lo.z) * 8.5 / 13.0), (Vec3::X, 0.0), (Vec3::Z, front + 0.022), (Vec3::Y, lo.y + (hi.y - lo.y) * 2.2 / 13.0)];
        let mut add = |q: [Vert; 3], piece: usize| {
            let turned = (3..=8).contains(&piece);
            for back in [false, true] {
                if back && !turned { continue; }
                let i = shell.verts.len() as u32;
                for v in q {
                    shell.verts.push(if back { Vert { p: v.p - v.n * 0.006, n: -v.n, bone: piece as u16 + 1, tint: v.tint.map(|c| (c as f32 * 0.30) as u8), ..v } } else { Vert { bone: piece as u16 + 1, ..v } });
                }
                shell.idx.extend(if back { [i, i + 2, i + 1] } else { [i, i + 1, i + 2] });
            }
        };
        for t in whole.idx.chunks_exact(3) {
            let s = sort(&mut join, t);
            if s == Sort::Neck || s == Sort::Cap { continue; }
            let q = [0, 1, 2].map(|k| whole.verts[t[k] as usize]);
            let mid_of = |q: &[Vert; 3]| (q[0].p + q[1].p + q[2].p) / 3.0;
            match s {
                Sort::Face => { add(q, 8); continue; }
                Sort::Hair => { let (l, u) = of(&mut join, t); add(q, 9 + nearest(Vec3::new((l.x + u.x) * 0.5, u.y, (l.z + u.z) * 0.5))); continue; }
                _ => {}
            }
            // (what stands behind a screen is never seen, and the tube is to be)
            if kind == 0 && q[0].n.z < -0.9 && mid_of(&q).z > front + 0.001 && { let c = mid_of(&q); c.x.abs() < 0.14 && (0.12..0.34).contains(&c.y) } { continue; }
            // (a skin over the whole skull is cut into squares, and each goes with the hair that stands on it)
            let mut todo = vec![q];
            for (n, at) in cuts {
                todo = todo.into_iter().flat_map(|q| {
                    let far = q.map(|v| v.p.dot(n) - at);
                    if far.iter().all(|f| *f > -1e-4) || far.iter().all(|f| *f < 1e-4) { return vec![q]; }
                    // one corner is alone on its side
                    let k = (0..3).find(|k| (far[*k] > 0.0) != (far[(k + 1) % 3] > 0.0) && (far[*k] > 0.0) != (far[(k + 2) % 3] > 0.0)).unwrap_or(0);
                    let (a, b, c) = (q[k], q[(k + 1) % 3], q[(k + 2) % 3]);
                    let cut = |x: &Vert, fx: f32, y: &Vert, fy: f32| { let u = fx / (fx - fy); Vert { p: x.p.lerp(y.p, u), uv: x.uv.lerp(y.uv, u), ..*x } };
                    let (ab, ac) = (cut(&a, far[k], &b, far[(k + 1) % 3]), cut(&a, far[k], &c, far[(k + 2) % 3]));
                    vec![[a, ab, ac], [ab, b, c], [ab, c, ac]]
                }).collect();
            }
            for q in todo {
                let c = mid_of(&q);
                let u = (c - lo) / (hi - lo).max(Vec3::splat(1e-3)) * 13.0;
                let piece = if c.z < front + 0.022 && (2.2..10.0).contains(&u.y) { 8 } else if u.y > 10.0 { 4 } else if u.z > 8.5 { 3 } else if u.y < 3.3 { 7 } else if c.x < 0.0 { 5 } else { 6 };
                if s == Sort::Scalp {
                    if bald && piece != 8 && !(c.z < lo.z + 0.06 && u.y < 10.0) { add(q.map(|v| Vert { p: v.p - v.n * 0.008, uv: bare, ..v }), piece); }
                    let mut small = vec![q];
                    while let Some(q) = small.pop() {
                        let e = [0, 1, 2].map(|i| (q[i].p - q[(i + 1) % 3].p).length());
                        let k = (0..3).max_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap_or(0);
                        if e[k] > 0.07 { let (a, b, c) = (q[k], q[(k + 1) % 3], q[(k + 2) % 3]); let m = Vert { p: (a.p + b.p) * 0.5, uv: (a.uv + b.uv) * 0.5, ..a }; small.push([a, m, c]); small.push([m, b, c]); continue; }
                        add(q, 9 + nearest(mid_of(&q)));
                    }
                } else { add(q, piece); }
            }
        }
        let eyes = eye_seats(kind, lo, hi);
        let mut k = crate::kit::Bench::new(41 + kind as u64);
        inside(&mut k, kind, lo, hi, eyes);
        Kit { shell, inside: Rig::of(k), eyes, kind, lo, hi }
    }
    /// All of it at a moment, for drawing: where each piece is, and what the face does. `d` is whom it was cut from.
    pub fn shown(&self, d: &Doll, things: &[Affine3A], f: &Face) -> Vec<(Rig, crate::rig::Frame)> {
        let mut shell = self.shell.clone();
        d.wears(&mut shell, self.kind, f);
        let all = |v: &[Affine3A]| crate::rig::Frame { bones: std::iter::once(Affine3A::IDENTITY).chain(v.iter().copied()).collect(), ..Default::default() };
        let mut inner = self.inside.clone();
        // the eyes go where the other one looks; and when they are to be shut, something comes over them
        let mut own: Vec<Affine3A> = things[..3].to_vec();
        for i in 0..2 {
            let q = glam::Quat::from_rotation_y(-f.gaze[0] * 0.75) * glam::Quat::from_rotation_x(f.gaze[1] * 0.50);
            own[i + 1] = things[i + 1] * Affine3A::from_translation(self.eyes[i]) * Affine3A::from_quat(q);
        }
        if f.power < 0.9 { for v in inner.verts.iter_mut().filter(|v| v.bone == 2 || v.bone == 3) { v.tint = v.tint.map(|c| (c as f32 * (0.25 + 0.75 * f.power.max(0.0))) as u8); } }
        let lids: Vec<Affine3A> = (0..2).map(|i| { let q = glam::Quat::from_rotation_x(-(1.0 - f.lid[i].clamp(0.0, 1.0)) * 1.75); things[0] * Affine3A::from_translation(self.eyes[i]) * Affine3A::from_scale_rotation_translation(Vec3::splat(if things[i + 1].matrix3.x_axis.length() > 0.5 { 1.0 } else { 1e-4 }), q, Vec3::ZERO) }).collect();
        own.extend(lids);
        vec![(shell, all(&things[..PIECES])), (inner, all(&own))]
    }
}
impl Kit {
    /// The same with every corner where it is: for whoever draws only things that do not move.
    pub fn baked(&self, d: &Doll, things: &[Affine3A], f: &Face) -> Vec<Rig> {
        self.shown(d, things, f).into_iter().map(|(mut r, at)| {
            for v in &mut r.verts { let x = &at.bones[v.bone as usize]; (v.p, v.n, v.bone) = (x.transform_point3(v.p), x.transform_vector3(v.n).normalize_or(Vec3::Y), BASE); }
            r
        }).collect()
    }
}
/// The two on the copyist's table: who sits in the cradle, and the other in as many pieces as there are of it yet. `heads`: whose they are; `coats`: how much of the paint is on.
pub fn both(heads: &[Doll], held: &[crate::body::Held], who: &[Body], things: &[Affine3A], coats: [f32; 5]) -> Vec<Rig> {
    static KITS: std::sync::Mutex<Vec<(usize, std::sync::Arc<Kit>)>> = std::sync::Mutex::new(vec![]);
    let (Some(d), Some(h), Some(b)) = (heads.first(), held.first(), who.first()) else { return vec![] };
    let head = Body { has: Part::Head.bit(), ..b.clone() };
    let hers = Face::of(h, &head);
    let mut one = d.rig(&head, None);
    d.wears(&mut one, d.kind, &hers);
    let mut out = vec![one];
    let (Some(d), Some(h), Some(b)) = (heads.get(1).or(heads.first()), held.get(1), who.get(1)) else { return out };
    if things.len() < PIECES { return out; }
    let kit = { let mut k = KITS.lock().expect("nobody has fallen over it"); let n = d.body.pos.len(); match k.iter().find(|q| q.0 == n) { Some(q) => q.1.clone(), None => { let q = std::sync::Arc::new(Kit::of(d, d.kind)); k.push((n, q.clone())); q } } };
    let own = Face::of(h, b);
    // (where it does what the other does, it does so from where it is: the same way, not the same place)
    let f = if h.mask.like == Some(0) { Face { gaze: hers.gaze, lid: hers.lid, ..own } } else { own };
    out.extend(kit.baked(d, &things[..PIECES], &Face { coats, ..f }));
    out
}
/// Where the eyes are in a head of that make: the machine that puts them in has to know it too.
fn eye_seats(kind: u8, lo: Vec3, hi: Vec3) -> [Vec3; 2] {
    let mid = (lo + hi) * 0.5;
    [-1.0f32, 1.0].map(|q| mid + crate::station::copyist::eye_seat(kind, hi - lo, q))
}
/// What there is under a shell: a cage of iron with a nest of wire in it, sockets, teeth, wheels at the hinges of the jaw, and all of it black and wet. Parts: 0 that, 1 and 2 the eyes, 3 and 4 a lid for either.
fn inside(k: &mut crate::kit::Bench, kind: u8, lo: Vec3, hi: Vec3, eyes: [Vec3; 2]) {
    use crate::stuff as S;
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let mid = (lo + hi) * 0.5;
    // (a finger's breadth of room all round)
    let room = if kind == 1 || kind == 2 { [0.88, 0.90, 0.88] } else { [0.80, 0.80, 0.66] };
    let (w, h, d) = ((hi.x - lo.x) * 0.5 * room[0], (hi.y - lo.y) * 0.5 * room[1], (hi.z - lo.z) * 0.5 * room[2]);
    let (iron, wet) = (S::BLACK_IRON.lit(1.05).rust(0.05, 6.0).polish(0.9), S::OIL.lit(1.35));
    k.part("inside", [0.0; 3], |k| {
        // the neck of it
        let line: Vec<[f32; 2]> = (0..9).map(|i| [if i & 1 == 0 { 0.040 } else { 0.030 }, i as f32 / 8.0 * (lo.y + 0.05).max(0.08)]).collect();
        k.lathe([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], &line, 8, iron);
        for (a, r) in [(40.0f32, 0.009f32), (160.0, 0.012), (280.0, 0.008)] { let (s, c) = a.to_radians().sin_cos(); k.gut(&[(v(s * 0.040, 0.0, c * 0.040), r), (v(s * 0.056, lo.y * 0.6 + 0.02, c * 0.056), r), (v(s * 0.050, lo.y + 0.06, c * 0.050), r * 0.8)], 5, S::HOSE); }
        // the wires, and a cage over them
        k.loft(&[([mid.x, mid.y - h * 0.05, mid.z + d * 0.18], [w * 1.0, d * 0.9], 2.4), ([mid.x, mid.y + h * 0.35, mid.z + d * 0.12], [w * 1.45, d * 1.40], 2.6), ([mid.x, mid.y + h * 0.78, mid.z + d * 0.10], [w * 0.9, d * 0.95], 2.4)], [0.0, 1.0, 0.0], 9, S::SINEW_DARK.lit(0.8));
        for (i, (y, m)) in [(0.22f32, 0.74f32), (0.40, 0.80), (0.56, 0.72), (0.70, 0.56)].into_iter().enumerate() {
            let line: Vec<(Vec3, f32)> = (0..13).map(|j| { let a = j as f32 / 12.0 * std::f32::consts::TAU; let r = m * (1.0 + 0.10 * (a * 5.0 + i as f32 * 1.7).sin()); (v(mid.x + a.sin() * w * r, mid.y + h * (y + 0.07 * (a * 4.0 + i as f32).cos()), mid.z + d * 0.10 + a.cos() * d * r), h * 0.085) }).collect();
            k.gut(&line, 5, if i & 1 == 0 { S::SINEW } else { S::NEST.lit(0.55) });
        }
        for (x, r) in [(-0.92f32, 0.011f32), (-0.50, 0.010), (0.0, 0.015), (0.50, 0.010), (0.92, 0.011)] {
            let q = (1.0 - x * x * 0.55).sqrt();
            k.gut(&[(v(mid.x + x * w, mid.y + h * 0.42, mid.z - d * 0.90 * q), r), (v(mid.x + x * w * 0.95, mid.y + h * 0.90 * q, mid.z - d * 0.52 * q), r), (v(mid.x + x * w * 0.92, mid.y + h * 1.0 * q, mid.z + d * 0.10), r * 1.1), (v(mid.x + x * w * 0.95, mid.y + h * 0.80 * q, mid.z + d * 0.72 * q), r), (v(mid.x + x * w, mid.y + h * 0.05, mid.z + d * 0.95 * q), r), (v(mid.x + x * w * 0.7, mid.y - h * 0.62, mid.z + d * 0.70 * q), r * 0.8)], 5, iron);
        }
        for y in [0.42f32, -0.10] { let ring: Vec<(Vec3, f32)> = (0..9).map(|i| { let a = (i as f32 / 8.0 * 280.0 - 140.0).to_radians(); (v(mid.x + a.sin() * w * 0.99, mid.y + h * y, mid.z + a.cos() * d * 0.94), 0.0105) }).collect(); k.gut(&ring, 5, iron); }
        // wheels at the hinges
        for q in [-1.0f32, 1.0] {
            k.gear([mid.x + q * w * 0.90, mid.y - h * 0.18, mid.z + d * 0.05], [1.0, 0.0, 0.0], h * 0.25, 11, 0.012, 0.012, S::BRASS.lit(0.8));
            k.gear([mid.x + q * w * 0.82, mid.y + h * 0.16, mid.z + d * 0.34], [1.0, 0.0, 0.0], h * 0.17, 9, 0.010, 0.010, S::STEEL.lit(0.7));
        }
        match kind {
            1 | 2 => {
                // brow, cheekbones, the ridge between, and teeth above and below
                let z = mid.z - d;
                for (i, e) in eyes.iter().enumerate() {
                    let q = if i == 0 { -1.0f32 } else { 1.0 };
                    let r = (w * 0.36).min(h * 0.36);
                    let ring: Vec<(Vec3, f32)> = (0..11).map(|j| { let a = j as f32 / 10.0 * std::f32::consts::TAU; (v(e.x + a.cos() * r, e.y + a.sin() * r * 1.04, z + 0.020 + 0.012 * a.cos().abs()), 0.0105) }).collect();
                    k.gut(&ring, 5, iron);
                    k.tube([e.x, e.y, z + 0.13], [e.x, e.y, z + 0.075], r * 0.95, 9, S::SOOTED.lit(0.30));
                    k.gut(&[(v(e.x + q * r * 1.0, e.y - r * 0.4, z + 0.030), 0.014), (v(mid.x + q * w * 0.72, mid.y - h * 0.34, z + 0.026), 0.013), (v(mid.x + q * w * 0.34, mid.y - h * 0.42, z + 0.014), 0.011)], 5, iron);
                    k.gut(&[(v(mid.x + q * w * 0.88, mid.y - h * 0.20, mid.z), 0.013), (v(mid.x + q * w * 0.92, mid.y - h * 0.58, mid.z - d * 0.32), 0.014), (v(mid.x + q * w * 0.70, mid.y - h * 0.92, z + 0.060), 0.015), (v(mid.x, mid.y - h * 0.96, z + 0.026), 0.015)], 5, iron);
                }
                k.gut(&[(v(mid.x, mid.y + h * 0.40, z + 0.020), 0.012), (v(mid.x, eyes[0].y - 0.02, z + 0.012), 0.010), (v(mid.x - 0.016, mid.y - h * 0.24, z + 0.016), 0.006)], 5, iron);
                let bone = S::SHELL.lit(0.80).rust(0.10, 3.0);
                for i in 0..8 {
                    let u = (i as f32 - 3.5) / 3.5;
                    let (x, zz) = (mid.x + u * w * 0.50, z + 0.016 + u * u * 0.042);
                    k.cone([x, mid.y - h * 0.44, zz], [x, mid.y - h * 0.62, zz - 0.004], w * 0.062, w * 0.045, 4, bone);
                    k.cone([x * 0.96, mid.y - h * 0.86, zz + 0.006], [x * 0.96, mid.y - h * 0.68, zz + 0.002], w * 0.055, w * 0.042, 4, bone);
                }
                k.gut(&[(v(mid.x - w * 0.56, mid.y - h * 0.42, z + 0.058), 0.010), (v(mid.x, mid.y - h * 0.40, z + 0.020), 0.014), (v(mid.x + w * 0.56, mid.y - h * 0.42, z + 0.058), 0.010)], 5, wet);
                // the reed, behind the teeth
                k.lathe([mid.x, mid.y - h * 0.62, z + 0.085], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.024, 0.012], [0.018, 0.024]], 7, S::BRASS);
            }
            _ => {
                for q in [-1.0f32, 1.0] { for y in [-0.92f32, 0.90] { k.beam([mid.x - w * 0.95, mid.y + h * y, mid.z + q * d * 0.95], [mid.x + w * 0.95, mid.y + h * y, mid.z + q * d * 0.95], 0.016, 0.016, iron); } k.beam([mid.x + q * w * 0.95, mid.y - h * 0.92, mid.z - d * 0.95], [mid.x + q * w * 0.95, mid.y + h * 0.90, mid.z - d * 0.95], 0.016, 0.016, iron); }
                k.cube([mid.x, mid.y - h * 0.70, mid.z], [w * 1.5, 0.014, d * 1.5], S::ENAMEL_GREEN.lit(0.7));
                for (x, z) in [(-0.4f32, 0.2f32), (0.1, 0.4), (0.5, -0.1), (-0.1, -0.3)] { k.tube([mid.x + x * w, mid.y - h * 0.70, mid.z + z * d], [mid.x + x * w, mid.y - h * 0.40, mid.z + z * d], 0.014, 6, S::GLASS); }
                k.lathe([mid.x, mid.y - h * 0.80, mid.z - d * 0.80], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.024, 0.012], [0.018, 0.024]], 7, S::BRASS);
            }
        }
        // where it is still wet
        for (x, z, l) in [(-0.6f32, -0.80f32, 0.05f32), (0.35, -0.94, 0.07), (0.8, 0.2, 0.04)] { k.gut(&[(v(mid.x + x * w, mid.y - h * 0.86, mid.z + z * d), 0.007), (v(mid.x + x * w, mid.y - h * 0.95 - l, mid.z + z * d), 0.003)], 4, wet); }
    });
    for (i, e) in eyes.into_iter().enumerate() {
        k.part(&format!("eye.{i}"), e.into(), |k| match kind {
            // a tube, slid in from behind; a coil round the neck of it
            0 => if i == 0 { k.lathe([0.0, 0.0, 0.10], [0.0, 0.0, -1.0], &[[0.018, 0.0], [0.024, 0.05], [w * 0.55, 0.13], [w * 0.80, 0.19], [w * 0.72, 0.205]], 10, S::GLASS); k.tube([0.0, 0.0, -0.100], [0.0, 0.0, -0.108], w * 0.70, 10, S::SCREEN); } else { k.coil([0.0, 0.0, 0.092], [0.0, 0.0, 0.030], 0.040, 5); },
            3 | 4 => { let r = if kind == 3 { 0.046 } else { 0.040 }; k.lathe([0.0, 0.0, 0.05], [0.0, 0.0, -1.0], &[[r * 0.5, 0.0], [r, 0.02], [r, 0.075]], 9, S::STEEL); k.lathe([0.0, 0.0, -0.022], [0.0, 0.0, -1.0], &[[r * 0.9, 0.0], [r * 0.7, 0.012], [r * 0.2, 0.018]], 9, if kind == 3 { S::LAMP_AMBER } else { S::GLASS }); if kind == 4 { k.tube([0.0, 0.0, -0.034], [0.0, 0.0, -0.043], r * 0.3, 7, S::LAMP_COLD); } },
            _ => {
                let r = (w * 0.30).min(0.050);
                k.lathe([0.0; 3], [0.0, 0.0, -1.0], &[[r * 0.55, -r * 0.84], [r * 0.95, -r * 0.32], [r, r * 0.05], [r * 0.90, r * 0.44], [r * 0.60, r * 0.80]], 9, S::SHELL.rust(0.0, 4.0).lit(1.03));
                let iris = if kind == 2 { 0x4C6CE0 } else { 0xD08A20 };
                k.lathe([0.0, 0.0, -r * 0.78], [0.0, 0.0, -1.0], &[[r * 0.58, 0.0], [r * 0.54, r * 0.10]], 9, S::LAMP_COLD.dyed(iris, 1.0).lit(1.05));
                k.lathe([0.0, 0.0, -r * 0.86], [0.0, 0.0, -1.0], &[[r * 0.30, 0.0], [r * 0.26, r * 0.08]], 7, S::OIL);
                k.cube([-r * 0.20, r * 0.24, -r * 0.97], [r * 0.16, r * 0.16, r * 0.02], S::ARC);
                k.coil([0.0, 0.0, r * 0.80], [0.0, 0.0, r * 1.7], r * 0.34, 4);
            }
        });
    }
    for (i, e) in eyes.into_iter().enumerate() {
        let r = if kind == 1 || kind == 2 { (w * 0.30).min(0.050) * 1.10 } else { 0.001 };
        k.part(&format!("lid.{i}"), e.into(), |k| {
            // (half a shell, that lies above the eye while it is open)
            let ring = |a: f32| (0..7).map(|j| { let b = (j as f32 / 6.0 - 0.5) * 2.7; Vec3::new(b.sin() * r * a.cos(), a.sin() * r, -b.cos() * r * a.cos()) }).collect::<Vec<_>>();
            let rows = [ring(0.15f32 + 1.2), ring(0.15 + 0.72), ring(0.15 + 0.24)];
            for q in rows.windows(2) { for j in 0..6 { k.quad([q[0][j], q[1][j], q[1][j + 1], q[0][j + 1]], None, iron); } }
        });
    }
}
