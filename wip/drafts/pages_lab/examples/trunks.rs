//! Of every arm and every back: what goes when everything loose is had off it; and whether anything goes when it is done once more.
use bloom_core::body::skeleton::{Pose as Bent, Rest, B};
use bloom_core::body::shape::PX;
use bloom_core::droid::form::{loose_as, Figure};
use bloom_core::droid::wrought::husk;
use bloom_core::droid::{book, Class, Limb, Lump, Seat};
use glam::Vec3;
fn main() {
    for c in Class::ALL { for (i, m) in book::sold(c) {
        let l = Lump::from(Limb::new(c, i, Seat::ArmR, 7));
        let q = loose_as(&l, &Bent::default());
        let rest = Rest::new(&Figure::lump(&l).shape());
        let [_, ua, fa, ha, ..] = B::arm(1.0);
        let at = |b: B| rest.at(b) / PX - q.mid;
        let v = [(ua.i() as u8, at(ua), at(fa)), (fa.i() as u8, at(fa), at(ha))];
        let (a, h) = husk::of_a_limb(&q.body, &v);
        let (b, h2) = husk::of_a_limb(&a, &v);
        let size = |s: &bloom_core::body::mesh::Surf| { let (lo, hi) = s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p)))); hi - lo };
        let t = Lump::from(Limb::new(c, i, Seat::Torso, 7));
        let t = loose_as(&t, &Bent::default());
        let line = |y: f32| Vec3::new(-t.mid.x, y, -t.mid.z);
        let back = husk::bare(&t.body, line(t.lo.y), line(t.hi.y)).map(|(s, h)| { let again = husk::bare(&s, line(t.lo.y), line(t.hi.y)).map(|(s, h)| (s.idx.len() / 3, h.len())); (t.body.idx.len() / 3, s.idx.len() / 3, h.len(), again) });
        println!("{:?}/{i} {}: arm {} -> {} ({} holes) -> {} ({}), {:.2} to {:.2}; back {:?}", c, m.id, q.body.idx.len() / 3, a.idx.len() / 3, h.len(), b.idx.len() / 3, h2.len(), size(&q.body), size(&a), back);
    } }
}
