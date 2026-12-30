use bloom_core::body::shape::{Condition, Shape};
use bloom_core::body::skeleton::{Rest, B};
fn main() {
    for (c, m) in [(0usize, 0u8), (1, 0), (2, 0), (3, 0)] {
        let k = bloom_core::droid::Class::ALL[c];
        let p = bloom_core::droid::book::model(k, m).build.person(0.0);
        let s = Shape::new(&p, &Condition { age: 30.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 });
        let r = Rest::new(&s);
        println!("{k:?}: h {:.1} s {:.2} head {:.1} x {:.1} x {:.1} chin {:.1} shoulder {:.1} crotch {:.1}", s.h, s.s, s.head_w, s.head_h, s.head_d, s.chin, s.shoulder, s.crotch);
        for i in [2.0, 6.0, 10.0, 14.0] { let t = s.torso(i); println!("  torso {i}: y {:.1} hw {:.2} hf {:.2} hb {:.2}", t.y, t.hw, t.hf, t.hb); }
        for i in [9.5, 12.0, 16.0, 19.5] { let t = s.arm(1.0, i); println!("  arm {i}: y {:.1} x {:.1} hw {:.2} hf {:.2}", t.y, t.cx, t.hw, t.hf); }
        for i in [13.0, 17.0, 21.0, 25.0] { let t = s.leg(1.0, i); println!("  leg {i}: y {:.1} x {:.1} hw {:.2} hf {:.2} hb {:.2}", t.y, t.cx, t.hw, t.hf, t.hb); }
        println!("  joints: chest {:.1} head {:.1} farm {:.1} {:.1} shin {:.1} {:.1} hand {:.1}, hand {:.2}", r.at(B::Chest), r.at(B::Head), r.at(B::FArmR), r.at(B::HandR), r.at(B::ShinR), r.at(B::FootR), r.at(B::HandR), s.hand_len);
    }
}
