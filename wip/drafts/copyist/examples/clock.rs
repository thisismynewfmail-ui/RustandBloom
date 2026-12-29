//! (mine only) how long the making takes, and where
use bloom_mill::kit::Bench;
use bloom_mill::rig::Rig;
use bloom_mill::station::{by_id, Spec};
fn main() {
    for id in ["copyist", "cuber"] {
        let m = by_id(id).unwrap();
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let mut b = Bench::new(5);
            (m.build)(&mut b, &Spec::default());
            let a = t.elapsed();
            let (f, px): (usize, i32) = (b.faces.len(), b.tiles.iter().map(|t| t.w * t.h).sum());
            let n = b.tiles.len();
            let t = std::time::Instant::now();
            let r = Rig::of(b);
            println!("{id}: bench {:?}, rig {:?}; {f} faces, {n} tiles, {px} squares, {} triangles", a, t.elapsed(), r.triangles());
        }
    }
}
