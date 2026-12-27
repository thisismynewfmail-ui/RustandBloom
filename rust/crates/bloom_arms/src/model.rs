//! From the bench to something that can be drawn: one painting for the whole weapon, and a mesh
//! for each part that moves.

use crate::kit::{Bench, Bone, Joint, Points};
use crate::paint::{Rgba, Tile, HOLE};
use glam::{Affine3A, Quat, Vec2, Vec3};

#[derive(Clone, Debug, Default)]
pub struct PartMesh {
    pub bone: Bone,
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    /// shares of the whole painting
    pub uv: Vec<Vec2>,
    /// counter-clockwise from outside
    pub idx: Vec<u32>,
}

/// A weapon as it looks: in texels, the middle of the trigger hand's fist at the origin.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Rgba>,
    pub parts: Vec<PartMesh>,
    pub joints: Vec<Joint>,
    pub at: Points,
}

impl Model {
    pub fn of(b: Bench) -> Model {
        let o = b.at.grip;
        let mut at = b.at;
        shift(&mut at, -o);
        let joints = b.joints.into_iter().map(|j| Joint { pivot: j.pivot - o, ..j }).collect();
        let (w, h, place) = pack(&b.tiles);
        let mut px = vec![HOLE; (w * h) as usize];
        for (t, (x, y)) in b.tiles.iter().zip(&place) {
            // a rim one square wide, so that nothing bleeds in from next door from afar
            for v in -1..=t.h {
                for u in -1..=t.w {
                    px[((y + v) * w + x + u) as usize] = t.get(u, v);
                }
            }
        }
        let mut parts: Vec<PartMesh> = vec![];
        let size = Vec2::new(w as f32, h as f32);
        for f in &b.faces {
            let k = parts.iter().position(|p| p.bone == f.bone).unwrap_or_else(|| {
                parts.push(PartMesh { bone: f.bone, ..Default::default() });
                parts.len() - 1
            });
            let (x, y) = place[f.tile as usize];
            let t = &b.tiles[f.tile as usize];
            let (tw, th) = (t.w as f32, t.h as f32);
            // a hair inside its own edges
            let uv = f.uv.map(|q| (Vec2::new(x as f32, y as f32) + q.clamp(Vec2::splat(0.02), Vec2::new(tw - 0.02, th - 0.02))) / size);
            let ccw = (f.p[1] - f.p[0]).cross(f.p[2] - f.p[0]).dot(f.n) + (f.p[2] - f.p[0]).cross(f.p[3] - f.p[0]).dot(f.n) > 0.0;
            for (flip, n) in [(false, f.n), (true, -f.n)] {
                if flip && !f.two {
                    continue;
                }
                let m = &mut parts[k];
                let i = m.pos.len() as u32;
                m.pos.extend(f.p.map(|p| p - o));
                m.nrm.extend([n; 4]);
                m.uv.extend(uv);
                let q: [u32; 6] = if ccw != flip { [0, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] };
                m.idx.extend(q.map(|q| q + i));
            }
        }
        parts.sort_by_key(|p| p.bone);
        Model { w, h, px, parts, joints, at }
    }

    /// What is swung was drawn lying along the bore, edge downward. Stood up, the haft runs through the
    /// fist as a grip does and the edge looks forward.
    pub fn stand(&mut self) {
        let up = |p: &mut Vec3| *p = Vec3::new(p.x, -p.z, p.y);
        for m in &mut self.parts {
            m.pos.iter_mut().chain(m.nrm.iter_mut()).for_each(up);
        }
        for j in &mut self.joints {
            [&mut j.pivot, &mut j.axis, &mut j.slide].into_iter().for_each(up);
        }
        turn_points(&mut self.at, up);
    }

    /// Where a part has got to, when it has turned and slid by such shares of its way. Whatever it is
    /// fastened to takes it along.
    pub fn moved(&self, bone: Bone, share: &dyn Fn(Bone) -> (f32, f32)) -> Affine3A {
        moved(&self.joints, bone, share)
    }

    /// The corners of the box it fits in.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.parts.iter().flat_map(|p| &p.pos).fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p)))
    }
    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.idx.len() / 3).sum()
    }
}

pub fn moved(joints: &[Joint], bone: Bone, share: &dyn Fn(Bone) -> (f32, f32)) -> Affine3A {
    let Some(j) = joints.iter().find(|j| j.bone == bone) else { return Affine3A::IDENTITY };
    let (turn, slide) = share(bone);
    let own = Affine3A::from_translation(j.pivot + j.slide * slide) * Affine3A::from_quat(Quat::from_axis_angle(j.axis.normalize_or(Vec3::X), (j.turn * turn).to_radians())) * Affine3A::from_translation(-j.pivot);
    if j.on == Bone::Body || j.on == bone { own } else { moved(joints, j.on, share) * own }
}

/// Places, joints and size of it as it is held, without painting anything.
pub fn bare(b: Bench, stood: bool) -> (Points, Vec<Joint>, Vec3, Vec3) {
    let o = b.at.grip;
    let mut m = Model { at: b.at, joints: b.joints.into_iter().map(|j| Joint { pivot: j.pivot - o, ..j }).collect(), ..Default::default() };
    shift(&mut m.at, -o);
    let p = b.faces.iter().flat_map(|f| f.p.map(|p| p - o)).collect::<Vec<_>>();
    m.parts.push(PartMesh { pos: p, ..Default::default() });
    if stood {
        m.stand();
    }
    let (lo, hi) = m.bounds();
    (m.at, m.joints, lo.min(hi), hi.max(lo))
}

fn shift(at: &mut Points, d: Vec3) {
    turn_points(at, |p| *p += d);
}
fn turn_points(at: &mut Points, one: impl Fn(&mut Vec3) + Copy) {
    [&mut at.grip, &mut at.eye, &mut at.muzzle].into_iter().for_each(one);
    [&mut at.butt, &mut at.eject, &mut at.mag, &mut at.bolt, &mut at.gate, &mut at.hammer, &mut at.ram].into_iter().flatten().for_each(one);
    at.fore.iter_mut().for_each(|f| one(&mut f.0));
    at.bores.iter_mut().for_each(one);
    at.lamp.iter_mut().for_each(|l| one(&mut l.0));
    for q in at.sling.iter_mut().chain(at.edge.iter_mut()).chain(at.prongs.iter_mut()) {
        q.iter_mut().for_each(one);
    }
}

/// Lay the paintings out on one sheet, tall ones first, in rows.
fn pack(v: &[Tile]) -> (i32, i32, Vec<(i32, i32)>) {
    let area: i32 = v.iter().map(|t| (t.w + 2) * (t.h + 2)).sum();
    let wide = v.iter().map(|t| t.w + 2).max().unwrap_or(1);
    let mut w = 64;
    while w * w < area * 5 / 4 || w < wide {
        w *= 2;
    }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by_key(|i| (-v[*i].h, -v[*i].w));
    let mut place = vec![(0, 0); v.len()];
    let (mut x, mut y, mut row) = (0, 0, 0);
    for i in order {
        let (tw, th) = (v[i].w + 2, v[i].h + 2);
        if x + tw > w {
            (x, y) = (0, y + row);
            row = 0;
        }
        place[i] = (x + 1, y + 1);
        x += tw;
        row = row.max(th);
    }
    let used = (y + row).max(1);
    let mut h = 16;
    while h < used {
        h *= 2;
    }
    (w, h, place)
}
