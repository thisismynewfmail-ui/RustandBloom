//! ask <station> <part>.. t=1 : where parts are at a moment of the habit or of a score
use bloom_mill::body::Figure;
use bloom_mill::station::{self, Clocks, Job, Now, Spec};
use glam::Vec3;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |k: &str, d: f32| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).and_then(|v| v.parse().ok()).unwrap_or(d);
    let m = station::by_id(&a[0]).unwrap();
    let spec = Spec { long: n("long", 6.5), house: n("house", 0.0) as u8, variant: n("variant", 0.0) as u8 };
    let rig = m.rig(&spec);
    let j = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: 1.65, grade: 4, awake: true, cruel: n("cruel", 0.5), fight: 0.5, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), place: n("place", 0.0) as u8, kind: n("kind", 0.0) as u8, many: n("many", 0.0) as u32, ..Default::default() };
    let s = (n("idle", 0.0) < 0.5).then(|| (m.score)(&rig, &spec, &j));
    let t = n("t", 1.0);
    let (p, f) = match &s {
        Some(s) => { let (p, f, w) = bloom_mill::check::moment(m, &spec, &rig, Some(s), &Figure::new(1.65), t); println!("who: {:?}", w.iter().map(|b| (b.pos(bloom_mill::body::J::Neck), b.pos(bloom_mill::body::J::Face))).collect::<Vec<_>>()); (p, f) }
        None => { let mut p = rig.still(); (p.now, p.rate) = (t, 1.0); (m.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, eyes: Some(Vec3::new(1.5, 1.6, -5.0)), clocks: Clocks { near: n("near", -999.0), empty: 100.0, ..Default::default() }, awake: 1.0, seed: 1, ..Default::default() }); let f = rig.solve(&p, &[]); (p, f) }
    };
    for w in a.iter().skip(1).filter(|w| !w.contains('=')) {
        for (i, b) in rig.bones.iter().enumerate().filter(|b| b.1.name.starts_with(w.as_str())) {
            let x = f.bones[i];
            println!("{i:3} {:<14} at {:.2}  x {:.2} y {:.2} z {:.2}  grown {:.2} slid {:.2}", b.name, Vec3::from(x.translation), x.transform_vector3(Vec3::X), x.transform_vector3(Vec3::Y), x.transform_vector3(Vec3::Z), p.grow[i], p.slide[i]);
        }
    }
    println!("lamps: {}", rig.lamps.iter().zip(&p.lamp).map(|(l, k)| format!("{} {:.2}", rig.bones[l.bone as usize].name, k)).collect::<Vec<_>>().join(", "));
    for (i, a) in rig.arms.iter().enumerate() { println!("arm {} stays {:.2} short", a.name, f.short[i]); }
}
