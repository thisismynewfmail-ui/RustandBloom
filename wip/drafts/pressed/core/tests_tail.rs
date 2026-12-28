
#[cfg(test)]
mod tests {
    use super::super::book;
    use super::*;
    use crate::body::shape::Condition;
    use crate::body::wardrobe::{Garment, Outfit, Pattern};

    fn look(d: &Droid) -> PersonLook {
        let mut outfit = Outfit::default();
        if d.class() == Class::Nandroid {
            outfit.put(Garment::named("nanuniform", 0x4A66C4, 0xF2F0EC, Pattern::Solid, 1));
        }
        PersonLook { pheno: d.model().build.person(0.0), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit, seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(std::sync::Arc::new(Figure::of(d, Cast::plain(), 1.0))) }
    }
    fn one(c: Class, model: u8, seed: u64) -> Droid {
        let mut d = Droid::new(c, model, &mut Rng::new(seed));
        d.head.soul = 77;
        d
    }
    fn drawn(d: &Droid) -> PersonMesh {
        crate::body::build::build(&look(d))
    }
    fn span<'a>(p: impl Iterator<Item = &'a [f32; 3]>) -> (Vec3, Vec3) {
        p.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))))
    }
    /// How much of a face is behind a hole in the painting of the front of its block, of all there is of it. (Some of them have hardly more than a slit to see through.)
    fn seen(p: &PersonMesh) -> f32 {
        // (the front is the first picture on the sheet)
        let front: Vec<Vec2> = (0..p.body.pos.len()).filter(|i| p.body.nrm[*i][2] < -0.8).map(|i| Vec2::from(p.body.uv[i]) * Vec2::new(p.atlas.w as f32, p.atlas.h as f32)).collect();
        let (lo, hi) = front.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let (mut all, mut gone) = (0, 0);
        for y in lo.y as i32..hi.y as i32 {
            for x in lo.x as i32..hi.x as i32 {
                all += 1;
                gone += (p.atlas.px[(y * p.atlas.w + x) as usize][3] < 128) as i32;
            }
        }
        let (a, b) = span(p.body.pos.iter());
        let front = gone as f32 / all.max(1) as f32 * (b.x - a.x) * (b.y - a.y);
        let whole: f32 = p.face.idx.chunks_exact(3).map(|t| { let v = [0, 1, 2].map(|k| Vec3::from(p.face.pos[t[k] as usize]).truncate()); ((v[1] - v[0]).perp_dot(v[2] - v[0]) * 0.5).abs() }).sum();
        front / whole.max(1e-5)
    }

    /// Every model of every class goes into the mould that is made for its weight and fills it: nothing stands out of it, it stands on the ground, and whoever it is looks
    /// out in front.
    #[test]
    fn every_model_fits_its_mould() {
        let t = std::time::Instant::now();
        let mut least = (1.0f32, String::new());
        for c in Class::ALL {
            for m in 0..book::models(c).len() as u8 {
                let mut d = one(c, m, 40 + m as u64);
                let kilos = d.mass();
                assert!(d.press(How::Cube, Vec3::ZERO, 0.0, m as u32 * 7 + 1, 1.0, 0));
                let side = mould(kilos);
                let p = drawn(&d);
                let (lo, hi) = span(p.body.pos.iter());
                let name = format!("{} {}", c.name(), d.model().name);
                assert!(lo.x > -side * 0.5 - 1e-3 && hi.x < side * 0.5 + 1e-3 && lo.z > -side * 0.5 - 1e-3 && hi.z < side * 0.5 + 1e-3 && lo.y > -1e-3 && hi.y < side + 1e-3, "{name}: {lo} .. {hi} in a mould of {side}");
                assert!((hi - lo).min_element() > side * 0.93, "{name} rattles in it: {:?} in {side}", hi - lo);
                let (a, b) = span(p.face.idx.iter().map(|i| &p.face.pos[*i as usize]));
                assert!(a.y > 0.0 && b.y < side && (a.z + b.z) * 0.5 < -side * 0.25, "{name}: its face is at {a} .. {b}");
                let s = seen(&p);
                if s < least.0 { least = (s, name.clone()); }
                assert!(s > 0.30, "{name}: one sees {:.1} % of its face", s * 100.0);
                assert!(p.body.idx.len() / 3 <= 5200 && p.atlas.w * p.atlas.h <= 420 * 280, "{name}: {} triangles, {} x {}", p.body.idx.len() / 3, p.atlas.w, p.atlas.h);
                assert!((p.shape.h / PX - side).abs() < 1e-3 && p.shape.block.is_some());
            }
        }
        eprintln!("{:.1} s; the least of a face: {} with {:.1} %", t.elapsed().as_secs_f32(), least.1, least.0 * 100.0);
    }

    /// Two go into one mould, one over the other, and each of them is half of the block that comes out of it: as wide as that, and half as high, with a face in front. They
    /// stand on one another like two bricks.
    #[test]
    fn two_in_one_mould() {
        for (c, m) in [(Class::Nandroid, 2), (Class::Basic, 1), (Class::Fembot, 5), (Class::Labor, 0)] {
            let mut d = one(c, m, 3);
            let room = Vec3::new(0.75, 0.375, 0.75);
            assert!(d.press(How::Cube, room, 0.0, 11, 1.0, 0) && d.describe().contains("a block"), "{}", d.describe());
            let p = drawn(&d);
            let (lo, hi) = span(p.body.pos.iter());
            assert!((lo - Vec3::new(-0.375, 0.0, -0.375)).abs().max_element() < 0.03 && (hi - Vec3::new(0.375, 0.375, 0.375)).abs().max_element() < 0.03, "{lo} .. {hi}");
            assert!(seen(&p) > 0.30, "{}: {:.3}", c.name(), seen(&p));
        }
    }

    /// The cube of somebody without legs has none in it, and of whoever was only a head there is only the head; what is in it is what was put into it, and that comes
    /// back when it is cut open: broken, or as good as.
    #[test]
    fn what_is_in_it_is_what_went_in() {
        for lose in [&[][..], &[Seat::LegL, Seat::LegR], &[Seat::ArmL, Seat::ArmR, Seat::LegR], &[Seat::Torso]] {
            for how in [How::Cube, How::Plate, How::Slag] {
                let mut d = one(Class::Basic, 2, 9);
                lose.iter().for_each(|s| { d.take(*s); });
                let (was, mass) = (d.clone(), d.mass());
                assert!(d.press(how, Vec3::ZERO, 0.4, 5, 3.0, 12));
                let q = d.pressed.clone().expect("just now");
                assert!(q.torso == was.torso && q.limbs == was.limbs && (d.mass() - mass).abs() < 1e-3 && d.key() != was.key() && d.head == was.head);
                assert!(d.go() == super::super::Go::Not && d.worth() < was.worth() + 1e-3 && d.able().sight < was.able().sight);
                let p = drawn(&d);
                assert!(!p.body.idx.is_empty() && !p.face.idx.is_empty());
                // ---- nothing in it was ever moved by a bone of a limb that was not there
                let w = whole(&Figure::of(&d, Cast::plain(), 1.0), &q);
                let r = Ready::of(&form::build(&look(&was), &w), how, q.size(), q.much, q.seed, None);
                for s in lose.iter().filter(|s| **s != Seat::Torso) {
                    assert!(r.body.idx.iter().all(|i| !crate::body::build::descends(B::from_index(holds(&r.body, *i as usize)), s.bone())), "{how:?}: there is a {} in it", s.name());
                }
                // ---- and out again
                let back = d.cut_open();
                assert_eq!(back.len(), was.all().count() - 1);
                assert!(d.pressed.is_none() && d.cut_open().is_empty() && d.head.grade + 1 == was.head.grade && d.own == was.own);
                for s in &Seat::ALL[1..] {
                    assert!(match (d.limb(*s), was.limb(*s)) { (Some(a), Some(b)) => a.grade <= 1 && a.seed == b.seed && a.first == b.first, (None, None) => true, _ => false }, "{}", s.name());
                }
            }
        }
    }

    /// Whoever is only a head by the time they go in, and does not go in alone: arms and legs that belonged to others are in one block with them, and they look out of it. A trunk
    /// would have been taken in with everything that is on it; and nothing of all that is theirs when somebody cuts it open.
    #[test]
    fn a_head_goes_in_with_what_was_lying_about() {
        let mut d = one(Class::Nandroid, 3, 5);
        let own = d.take(Seat::Torso).expect("it has one");
        let mut v: Vec<Lump> = [(Class::Basic, Seat::ArmL), (Class::Labor, Seat::ArmL), (Class::Fembot, Seat::LegR), (Class::Basic, Seat::LegL)].into_iter().map(|(c, s)| Lump::from(*one(c, 0, 7).limb(s).expect("it has one"))).collect();
        assert!(d.press(How::Cube, Vec3::splat(0.5), 0.0, 4, 1.0, 0));
        let q = d.pressed.as_deref_mut().expect("just now");
        assert!(q.size[0] < 0.3 && q.holds() == "nothing but the head", "alone in a large one it is pressed as small as it goes: {:?}", q.size);
        assert!(v.iter().all(|l| q.takes_in(l)) && q.limbs.iter().all(|l| l.is_some()) && !q.takes_in(&v[0]) && !q.takes_in(&own));
        assert_eq!(q.holds(), "the head, both arms and both legs that were lying about, and no trunk");
        let (p, side) = (drawn(&d), d.block().expect("just now").size[0]);
        let (lo, hi) = span(p.body.pos.iter());
        assert!((0.3..0.5).contains(&side) && lo.y > -1e-3 && hi.y < side + 1e-3 && (hi - lo).min_element() > side * 0.93 && !p.face.idx.is_empty() && seen(&p) > 0.30, "{lo} .. {hi} in {side}, {:.2}", seen(&p));
        assert!(d.cut_open().is_empty() && d.torso.is_none() && d.limbs == [None; 4]);
        // (and somebody with a trunk who had lost an arm has got one)
        let mut d = one(Class::Basic, 1, 8);
        d.take(Seat::ArmR);
        assert!(d.press(How::Cube, Vec3::ZERO, 0.0, 4, 1.0, 0));
        let q = d.pressed.as_deref_mut().expect("just now");
        assert!(q.takes_in(&v.remove(0)) && !q.takes_in(&v[0]) && q.holds() == "all of it");
    }

    /// There is no socket left in a block: nothing goes on it, it goes on nothing, and it says why. It cannot be made what it is already; but a cube can still be rolled out, and what is in
    /// it is what was in it before.
    #[test]
    fn nothing_goes_on_a_cube() {
        let (mut d, mut other) = (one(Class::Nandroid, 0, 3), one(Class::Basic, 0, 4));
        let arm = other.take(Seat::ArmL).expect("it has one");
        d.take(Seat::ArmL);
        assert!(d.would(&arm, Seat::ArmL).is_ok());
        assert!(d.press(How::Cube, Vec3::splat(0.5), 0.0, 1, 1.0, 0) && !d.press(How::Cube, Vec3::ZERO, 0.0, 1, 1.0, 0) && !d.clone().press(How::Strips, Vec3::ZERO, 0.0, 1, 1.0, 0));
        for s in Seat::ALL {
            assert!(matches!(d.would(&arm, s), Err(super::super::Wont::Pressed)));
        }
        let cube = Lump::pressed(&[arm, Lump::from(*other.limb(Seat::LegR).expect("it has one"))], How::Cube).expect("there is something");
        assert!(matches!(other.would(&cube, Seat::ArmL), Err(super::super::Wont::Pressed)) && cube.all().count() == 2 && cube.worth() < arm.worth());
        let (mut flat, was) = (d.clone(), d.pressed.clone().expect("just now"));
        assert!(flat.press(How::Plate, Vec3::ZERO, 0.0, 2, 5.0, 3) && flat.pressed.as_ref().is_some_and(|q| q.how == How::Plate && q.torso == was.torso && q.limbs == was.limbs && q.size[2] < 0.05 && q.size[1] > 1.0));
        assert!(d.describe().contains("a cube") && d.describe().contains(d.model().name) && !d.describe().contains("only a"), "{}", d.describe());
    }

    /// What becomes of somebody follows from how the machine will stand when it is over: walls make a cube, a hammer and rolls make a plate, jaws and teeth leave nobody, and a fire what it has
    /// not got to.
    #[test]
    fn it_is_known_before_what_will_come_out() {
        let c = Crush { room: Affine3A::IDENTITY, from: Vec3::ONE, now: Vec3::splat(0.25), fill: 1.0, nip: None, heat: 0.0, line: -9.0, through: false, torn: 0.0 };
        assert_eq!(what_comes_out(&c), (How::Cube, Vec3::splat(0.5), 0.0));
        // (two in one mould, one over the other: each is half of a block)
        assert_eq!(what_comes_out(&Crush { now: Vec3::new(0.375, 0.1875, 0.375), ..c }), (How::Cube, Vec3::new(0.75, 0.375, 0.75), 0.0));
        assert_eq!(what_comes_out(&Crush { now: Vec3::new(1.0, 0.015, 1.0), ..c }).0, How::Plate);
        let rolls = Crush { nip: Some((0.9, 0.8)), now: Vec3::new(1.0, 1.0, 0.0125), through: true, ..c };
        assert_eq!(what_comes_out(&rolls), (How::Plate, Vec3::splat(0.025), 0.0));
        assert_eq!((what_comes_out(&Crush { torn: 0.04, ..rolls }).0, what_comes_out(&Crush { through: false, ..rolls }).0), (How::Strips, How::Strips));
        let (how, _, much) = what_comes_out(&Crush { heat: 1.0, line: 0.2, now: Vec3::ONE, ..c });
        assert!(how == How::Slag && (much - 0.6).abs() < 1e-3);
        assert!(seed_of(5, 9) != seed_of(5, 10) && seed_of(5, 9) != seed_of(6, 9) && seed_of(5, 9) == seed_of(5, 9));
    }

    /// What has nobody in it is pressed as well: arms and legs of several people, a trunk and what is on it. It lies in the room that whoever asks quickly is told, more or
    /// less, and there is no face in it that lives.
    #[test]
    fn five_arms_make_a_cube() {
        let mut v = vec![];
        for k in 0..5u64 {
            let mut d = one([Class::Basic, Class::Nandroid, Class::Fembot, Class::Labor, Class::Basic][k as usize], k as u8, k);
            v.push(d.take([Seat::ArmL, Seat::ArmR, Seat::LegL][k as usize % 3]).expect("it has one"));
        }
        for how in [How::Cube, How::Plate, How::Strips] {
            let l = Lump::pressed(&v, how).expect("there is something");
            assert!((l.mass() - v.iter().map(|l| l.mass()).sum::<f32>()).abs() < 1e-3 && l.label().starts_with(how.word()), "{}", l.label());
            let q = form::loose(&l);
            assert!(q.face.idx.is_empty() && q.body.idx.len() > 300);
            let half = l.bulk().1;
            if how == How::Cube {
                assert!((q.hi - half).abs().max_element() < 0.02, "{:?} and {half:?}", q.hi);
            }
            assert!(q.lo.is_finite() && q.hi.max_element() < 1.2 && (how != How::Plate || q.hi.z < 0.05), "{how:?}: {:?}", q.hi);
        }
    }

    /// What is baked is what the card shows at the last moment: every corner of the living body is, when the walls have shut, where the block has its side, and the same numbers go
    /// to both. And whoever asks twice is given the same.
    #[test]
    fn it_is_ready_before_it_begins() {
        let d = one(Class::Fembot, 1, 6);
        let p = drawn(&d);
        let size = size_of(&Figure::of(&d, Cast::plain(), 1.0), How::Cube, Vec3::ZERO, 0.0, 8);
        let (a, b) = (Ready::of(&p, How::Cube, size, 0.0, 8, Some(417)), Ready::of(&p, How::Cube, size, 0.0, 8, Some(417)));
        assert!(a.bale == b.bale && a.far == b.far && a.lying.0.iter().zip(&b.lying.0).all(|(a, b)| a.abs_diff_eq(*b, 0.0)));
        // (cut finer, and still moved by the same bones)
        assert!(a.body.pos.len() > p.body.pos.len() && a.body.wgt.iter().all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3));
        let press = Press::shut(&a.far, a.seed);
        let m: Vec<Affine3A> = (0..NB).map(|i| a.lying.skin(&p.rest, i)).collect();
        let (mut near, mut n) = (0, 0);
        for i in 0..a.body.pos.len() {
            let q = (0..4).map(|k| m[a.body.bone[i][k] as usize].transform_point3(Vec3::from(a.body.pos[i]) * PX) / PX * a.body.wgt[i][k]).sum::<Vec3>() - a.mid;
            let q = press.inside(q) / a.bale.room;
            assert!(q.abs().max_element() < 1.0 + 1e-3, "{q}");
            n += 1;
            near += (q.abs().max_element() > 0.86) as i32;
        }
        assert!(near * 10 > n * 9, "{near} of {n} lie under its skin");
    }
}
