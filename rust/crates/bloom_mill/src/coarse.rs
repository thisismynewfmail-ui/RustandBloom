//! The same thing for whoever sees it from afar: without whatever is finer than a grain, and with as few sides as that leaves.
//!
//! A machine has some twenty-six thousand triangles, and most of them are bolts, rims and hoses. Forty metres off a bolt is less than a dot of the picture, and in a hall in which a hundred machines are seen at once
//! that is what one pays for. Whoever draws hands the engine two or three of these forms along with the real one, in one model, and the engine takes the coarsest that is not to be told from it at that distance.
//!
//! The one thing that must not happen is that something long and thin goes away altogether: a rail is thinner than a hand, and is seen from the other end of the hall. So every piece is rounded by itself, and by its own
//! measure: its outermost corners stay where they are on each of its three axes, and what lies between them is moved to so many even steps as grains go into it, one at the least. A bar so remains a bar, with four sides;
//! a pipe becomes one; and only what is small on all three axes is left out.

use crate::rig::{Rig, Vert};
use glam::Vec3;
use rustc_hash::FxHashMap;

/// A form that has been made coarser: its corners, each with the number of the one it was (for its painting, its light and its part), and its sides.
#[derive(Clone, Debug, Default)]
pub struct Coarse { pub at: Vec<Vec3>, pub was: Vec<u32>, pub idx: Vec<u32> }

/// Whatever is joined to whatever: which piece each corner belongs to. (Two sides of a cube have corners of their own at the same place: they are one piece all the same.)
fn pieces(at: &[Vec3], part: &[u16], idx: &[u32]) -> Vec<u32> {
    let mut up: Vec<u32> = (0..at.len() as u32).collect();
    fn top(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize]; }
        i
    }
    let mut there: FxHashMap<(u16, [i32; 3]), u32> = FxHashMap::default();
    for t in idx.chunks_exact(3) {
        for i in t {
            let k = (part[*i as usize], (at[*i as usize] * 2000.0).round().as_ivec3().to_array());
            let j = *there.entry(k).or_insert(*i);
            let (a, b) = (top(&mut up, *i), top(&mut up, j));
            up[a.max(b) as usize] = a.min(b);
        }
        for w in [(t[0], t[1]), (t[1], t[2])] { let (a, b) = (top(&mut up, w.0), top(&mut up, w.1)); up[a.max(b) as usize] = a.min(b); }
    }
    (0..at.len() as u32).map(|i| top(&mut up, i)).collect()
}

/// It without whatever is finer than `grain` metres. `part`: which part of it each corner belongs to (each moves by itself, and is rounded by itself).
pub fn coarse(at: &[Vec3], part: &[u16], idx: &[u32], grain: f32) -> Coarse {
    let of = pieces(at, part, idx);
    let mut span: FxHashMap<u32, (Vec3, Vec3)> = FxHashMap::default();
    for i in idx { let p = at[*i as usize]; let e = span.entry(of[*i as usize]).or_insert((p, p)); *e = (e.0.min(p), e.1.max(p)); }
    let mut had = vec![u32::MAX; at.len()];
    let mut out = Coarse::default();
    for t in idx.chunks_exact(3) {
        let (lo, hi) = span[&of[t[0] as usize]];
        let size = hi - lo;
        // (no larger than a grain on any axis: nobody sees it. And something that is small on two and hardly longer on the third is a peg)
        if size.max_element() < grain * 1.25 || size.length() < grain * 1.6 { continue; }
        let steps = (size / grain).round().max(Vec3::ONE);
        let each = size / steps;
        let to = |p: Vec3| lo + Vec3::from_array(std::array::from_fn(|k| if each[k] > 1e-5 { ((p[k] - lo[k]) / each[k]).round() * each[k] } else { p[k] - lo[k] }));
        let [a, b, c] = [0, 1, 2].map(|k| to(at[t[k] as usize]));
        // (what has fallen together has no side any more)
        if (b - a).cross(c - a).length_squared() < 1e-12 { continue; }
        for (i, p) in t.iter().zip([a, b, c]) {
            let k = &mut had[*i as usize];
            if *k == u32::MAX { *k = out.at.len() as u32; out.at.push(p); out.was.push(*i); }
            out.idx.push(*k);
        }
    }
    out
}

/// A whole machine, or whatever goes along a way, without what is finer than that: the same parts, the same paint.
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
mod tests {
    use super::*;
    use crate::station::{self, Spec};

    fn of(r: &Rig, grain: f32) -> Coarse {
        let (at, part): (Vec<Vec3>, Vec<u16>) = r.verts.iter().map(|v| (v.p, v.bone)).unzip();
        coarse(&at, &part, &r.idx, grain)
    }
    /// From across a gallery a machine is half of what it is, and from across the hall a quarter.
    #[test]
    fn a_machine_is_a_fraction_of_itself_from_afar() {
        for id in ["undoer", "drain", "cuber", "hanger"] {
            let r = station::by_id(id).unwrap().rig(&Spec { variant: 0, long: 1.0, house: 0 });
            let all = r.idx.len() as f32;
            let (a, b) = (of(&r, 0.06).idx.len() as f32 / all, of(&r, 0.13).idx.len() as f32 / all);
            assert!(a < 0.65 && b < 0.38 && b > 0.05, "{id}: {a:.2} and {b:.2} of it are left");
        }
    }
    /// Of a frame that travels there is less from the beginning, and it is a frame still: as large as it was, with all its parts.
    #[test]
    fn what_travels_is_made_of_less() {
        let r = station::by_id("hanger").unwrap().rig(&Spec { variant: 0, long: 1.0, house: 0 });
        let q = less(&r, 0.025);
        let (a, b) = (r.bounds(), q.bounds());
        assert!(q.triangles() < r.triangles() * 9 / 10 && q.bones.len() == r.bones.len(), "{} of {}", q.triangles(), r.triangles());
        assert!(a.0.distance(b.0) < 0.05 && a.1.distance(b.1) < 0.05);
    }
    /// A bar as thin as a finger and four metres long is there from any distance, as long as it was; a bolt is not.
    #[test]
    fn a_rail_stays_and_a_bolt_goes() {
        let cube = |lo: Vec3, hi: Vec3, at: &mut Vec<Vec3>, idx: &mut Vec<u32>| {
            let c = |i: usize| Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            for [a, b, d, e] in [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]] {
                let n = at.len() as u32;
                at.extend([c(a), c(b), c(d), c(e)]);
                idx.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
            }
        };
        let (mut at, mut idx) = (vec![], vec![]);
        cube(Vec3::ZERO, Vec3::new(0.02, 0.03, 4.0), &mut at, &mut idx);
        cube(Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.03, 1.03, 1.03), &mut at, &mut idx);
        let q = coarse(&at, &vec![0; at.len()], &idx, 0.13);
        assert_eq!(q.idx.len(), 36, "the bar has its six sides, and the bolt none");
        let (lo, hi) = q.at.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        assert!(lo.distance(Vec3::ZERO) < 1e-4 && hi.distance(Vec3::new(0.02, 0.03, 4.0)) < 1e-4, "{lo} {hi}");
        assert!(q.was.iter().zip(&q.at).all(|(i, p)| at[*i as usize].distance(*p) < 0.13));
    }
}
