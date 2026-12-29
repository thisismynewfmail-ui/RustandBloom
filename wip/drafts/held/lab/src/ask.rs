use bloom_core::body::skeleton::*;
use bloom_core::droid::{*, code::Cast, form::{self, Figure}};
use bloom_core::rng::Rng;
use glam::Vec3;
fn main() {
    for c in Class::ALL { for i in [0u8, 3, 7] {
        let mut d = Droid::new(c, i, &mut Rng::new(4));
        let w = Figure::of(&d, Cast::plain(), 1.0).shape();
        let r = Rest::new(&w);
        let end = Vec3::Y * (w.chin - 0.55 * w.head_h / 12.6);
        d.take(Seat::Torso);
        let h = Figure::of(&d, Cast::plain(), 1.0).shape();
        let q = Rest::new(&h);
        let l = form::loose(&Lump::from(d.head));
        println!("{} {i}: whole: neck joint {:.2}, neck end {:.2}, head joint {:.2} | only a head: neck joint {:.2}, end {:.2}, head joint {:.2} | loose mid {:.2} lo {:.2}", c.name(), r.at(B::Neck), end.y, r.at(B::Head), q.at(B::Neck), h.chin - 0.55 * h.head_h / 12.6, q.at(B::Head), l.mid * 32.0, l.lo * 32.0);
    } }
}
