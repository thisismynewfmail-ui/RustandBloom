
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

