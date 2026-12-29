//! What a picture of one station costs, by its parts, in time of this thread alone.
use bloom_mill::body::{Body, Figure};
use bloom_mill::rig::Frame;
use bloom_mill::station::{self, Job, Now, Spec};
#[repr(C)] struct Ts { s: i64, n: i64 }
extern "C" { fn clock_gettime(k: i32, t: *mut Ts) -> i32; }
fn now() -> f64 { let mut t = Ts { s: 0, n: 0 }; unsafe { clock_gettime(3, &mut t) }; t.s as f64 * 1e6 + t.n as f64 / 1e3 }
fn main() {
    for id in ["undoer", "cuber", "hanger", "belt", "cup"] {
        let m = station::by_id(id).unwrap();
        let spec = Spec { long: 6.0, ..Default::default() };
        let rig = m.rig(&spec);
        let t0 = now();
        let s = (m.score)(&rig, &spec, &Job { seed: 3, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.5, ..Default::default() });
        let write = now() - t0;
        let fig = Figure::new(1.65);
        let (mut p, mut f, mut who) = (rig.still(), Frame::default(), vec![Body::default()]);
        let mut c = [0.0f64; 6];
        let n = 600;
        for i in 0..n {
            let t = s.long * i as f32 / n as f32;
            let a = now();
            rig.still_into(&mut p);
            (m.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: Some(t), awake: 1.0, seed: 1, ..Default::default() });
            let b = now();
            s.pose(&mut p, t);
            let d = now();
            rig.solve_parts(&p, &who, &mut f);
            let e = now();
            let held = s.held(&rig, &p, &f, &who, t);
            let g = now();
            who = held.iter().map(|h| fig.pose(h, t)).collect();
            let h = now();
            rig.solve_into(&p, &who, &mut f);
            let k = now();
            for (i, v) in [b - a, d - b, e - d, g - e, h - g, k - h].into_iter().enumerate() { c[i] += v / n as f64; }
        }
        println!("{id:<8} {} parts, {} arms, {} cords; written in {write:.0} us; habit {:.1}  pose {:.1}  parts {:.1}  held {:.1}  (doll {:.1})  whole {:.1} us", rig.bones.len(), rig.arms.len(), f.bows.len(), c[0], c[1], c[2], c[3], c[4], c[5]);
    }
}
