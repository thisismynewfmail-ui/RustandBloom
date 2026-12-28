use bloom_mill::{body::*, doll::Doll};
use glam::Vec3;
fn main() {
    for n in ["nan","nan_grey","nan_worn","nan_bare","fem","fem_worn","basic","basic_worn","labor","misc"] {
        let d = Doll::load(&format!("/tmp/claude-0/s/988394540130/scratchpad/mill/dolls/{n}.doll")).unwrap();
        let b = d.figure.piece(Part::Head);
        let v = d.corners(&b);
        let (lo, hi) = v.iter().fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(*p), a.1.max(*p)));
        // the front of the face: the foremost corner within 6 cm of the middle, by height
        let f = |y0: f32, y1: f32| v.iter().filter(|p| p.x.abs() < 0.07 && p.y > y0 && p.y < y1).map(|p| p.z).fold(1.0f32, f32::min);
        println!("{n:11} neck {:.2} head {:.2} face {:.2} lo {:.2} hi {:.2}  chin z {:.2} mouth {:.2} eyes {:.2} brow {:.2}", b.pos(J::Neck), b.pos(J::Head), b.pos(J::Face), lo, hi, f(0.0,0.08), f(0.08,0.17), f(0.17,0.30), f(0.30,0.40));
    }
}
