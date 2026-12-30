P=[
("""#[cfg(test)]
mod tests {""","""/// A whole machine, or whatever goes along a way, without what is finer than that: the same parts, the same paint.
pub fn less(r: &Rig, grain: f32) -> Rig {
    let mut q = r.clone();
    q.verts.clear();
    let (at, part): (Vec<Vec3>, Vec<u16>) = r.verts.iter().map(|v| (v.p, v.bone)).unzip();
    let mut of = |idx: &[u32]| -> Vec<u32> {
        let c = coarse(&at, &part, idx, grain);
        let n = q.verts.len() as u32;
        q.verts.extend(c.at.iter().zip(&c.was).map(|(p, w)| Vert { p: *p, ..r.verts[*w as usize] }));
        c.idx.iter().map(|i| i + n).collect()
    };
    let (idx, open) = (of(&r.idx), of(&r.open));
    (q.idx, q.open) = (idx, open);
    q
}

#[cfg(test)]
mod tests {"""),
("""use glam::Vec3;
use rustc_hash::FxHashMap;
""","""use crate::rig::{Rig, Vert};
use glam::Vec3;
use rustc_hash::FxHashMap;
"""),
("""    use super::*;
    use crate::rig::Rig;
    use crate::station""","""    use super::*;
    use crate::station"""),
("""    /// A bar as thin as a finger""","""    /// Of a frame that travels there is less from the beginning, and it is a frame still: as large as it was, with all its parts.
    #[test]
    fn what_travels_is_made_of_less() {
        let r = station::by_id("hanger").unwrap().rig(&Spec { variant: 0, long: 1.0, house: 0 });
        let q = less(&r, 0.025);
        let (a, b) = (r.bounds(), q.bounds());
        assert!(q.triangles() < r.triangles() * 9 / 10 && q.bones.len() == r.bones.len(), "{} of {}", q.triangles(), r.triangles());
        assert!(a.0.distance(b.0) < 0.05 && a.1.distance(b.1) < 0.05);
    }
    /// A bar as thin as a finger"""),
]
