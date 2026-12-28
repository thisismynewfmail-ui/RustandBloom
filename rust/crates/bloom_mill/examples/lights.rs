//! The lamps of the works by themselves, for looking at them: lights out.png [house=0] [yaw=30] [pitch=-18] [far=2.2]
use bloom_mill::draw::*;
use bloom_mill::lights::Fixture;
use glam::{Affine3A, Vec3};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |k: &str, d: f32| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (w, h) = (380, 420);
    let mut all = vec![0u8; (w * h * 4) as usize * Fixture::ALL.len()];
    for (i, f) in Fixture::ALL.into_iter().enumerate() {
        let rig = f.rig(n("house", 0.0) as u8);
        let fr = rig.solve(&rig.still(), &[]);
        let room = Room { floor: false, wall: None, hall: Room::works().hall.map(|h| Hall { eye: 1.6, blocks: vec![(Vec3::new(1.5, 0.0, -1.5), [15.0, 12.0, 8.0])], ..h }), ..Room::works() };
        let (mid, far) = if f == Fixture::Hood { (Vec3::Y * -1.45, 4.6) } else { (Vec3::Y * -0.28, n("far", 1.7)) };
        let g = f.gives(n("house", 0.0) as u8);
        let at = (fr.bones[1]).transform_point3(f.bulb());
        let room = Room { hall: room.hall.map(|q| Hall { lamps: vec![bloom_mill::hall::Cone { at, way: fr.bones[1].transform_vector3(Vec3::NEG_Y), hue: g.hue, power: n("power", 0.5), reach: 4.0, wide: g.wide.to_radians().cos() }], ..q }), ..room };
        let p = picture(w, h, &Eye::round(mid, n("yaw", 30.0), n("pitch", -18.0), far), &room, &Scene { rigs: vec![(&rig, &fr, Affine3A::IDENTITY, &[], &[1.0])], loose: vec![], motes: vec![] });
        for y in 0..h { for x in 0..w { let j = ((y * w * Fixture::ALL.len() as i32 + i as i32 * w + x) * 4) as usize; all[j..j + 4].copy_from_slice(&p.px[(y * w + x) as usize]); } }
        println!("{f:?}: {} triangles, painting {}x{}", rig.triangles(), rig.w, rig.h);
    }
    let w = w * Fixture::ALL.len() as i32;
    std::fs::write(&a[0], Picture { w, h, px: all.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect() }.png()).unwrap();
}
