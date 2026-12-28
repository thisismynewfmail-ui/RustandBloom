use bloom_mill::body::*; use bloom_mill::doll::Doll; use glam::*;
pub fn upright(f: &Figure) -> Body {
    let g = Figure { build: f.build, has: Part::Head.bit() };
    let mut b = g.pose(&Held { seat: Affine3A::from_translation(f.build.pos(J::Seat)), fight: 0.0501, ..Default::default() }, 0.0);
    let n = f.build.pos(J::Neck);
    // straight up
    for j in [J::Neck, J::Head, J::Face] { b.at[j as usize] = Affine3A::from_translation(f.build.pos(j) - n); }
    b
}
fn main() {
    for d in ["nan","nan_grey","nan_worn","nan_bare","fem","fem_worn","basic","basic_worn","labor","misc"] {
        let doll = Doll::load(&format!("/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{d}.doll")).unwrap();
        let b = upright(&doll.figure);
        let c = doll.corners(&b);
        let (lo, hi) = c.iter().fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(*p), a.1.max(*p)));
        let tri: Vec<[Vec3; 3]> = c.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect();
        // how far one gets from outside towards the axis, at a height, from a direction
        let hit = |y: f32, deg: f32| { let (s, k) = deg.to_radians().sin_cos(); let o = Vec3::new(s * 0.8, y, k * 0.8); let dir = Vec3::new(-s, 0.0, -k); let mut best = 9.0f32; for [p, q, r] in &tri { let (e1, e2) = (*q - *p, *r - *p); let h = dir.cross(e2); let a = e1.dot(h); if a.abs() < 1e-9 { continue; } let f = 1.0 / a; let w = o - *p; let u = f * w.dot(h); if !(0.0..=1.0).contains(&u) { continue; } let q2 = w.cross(e1); let v = f * dir.dot(q2); if v < 0.0 || u + v > 1.0 { continue; } let t = f * e2.dot(q2); if t > 0.0 { best = best.min(t); } } if best > 8.0 { f32::NAN } else { 0.8 - best } };
        println!("{d:<10} lo {lo:.2} hi {hi:.2} face {:.3}", b.pos(J::Face));
        for (n, deg) in [("behind", 0.0f32), ("side 122", 122.0), ("side -122", -122.0), ("ear 90", 90.0), ("jaw -30", -30.0), ("front", 180.0)] {
            println!("     {n:<10} {}", [0.02, 0.05, 0.08, 0.12, 0.16, 0.20, 0.24, 0.30].map(|y| format!("{y:.2}:{:.3}", hit(y, deg))).join("  "));
        }
    }
}
