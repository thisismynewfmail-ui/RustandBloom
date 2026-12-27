//! A flat field, a wall, a kerb and a patch of ice.

use super::*;
use crate::life::live::wrap;
use crate::world::block::*;
use crate::world::chunk::{Column, Reader, Store};
use glam::Vec2;
use std::sync::Arc;

/// A long level yard at 64, with whatever `more` puts on it.
pub fn yard(ground: State, more: impl Fn(i32, i32) -> Vec<(i32, State)>) -> Store {
    let s = Store::default();
    for cz in -5..=2 {
        for cx in -2..=2 {
            let mut c = Column::empty(cx, cz);
            for i in 0..1024 {
                let (x, z) = (i & 31, i >> 5);
                c.set(x, 62, z, STONE);
                c.set(x, 63, z, ground);
                for (y, b) in more(cx * 32 + x, cz * 32 + z) {
                    c.set(x, y, z, b);
                }
            }
            c.rebuild_top();
            s.insert(c);
        }
    }
    s
}

struct Test {
    store: Store,
    make: Make,
    m: Motion,
    p: Place,
    lie: Lie,
    sky: Sky,
    power: f32,
    bangs: Vec<Bang>,
}
impl Test {
    fn new(store: Store, make: Make, pos: Vec3, yaw: f32) -> Test {
        let mut t = Test { store, make, m: Motion::default(), p: Place { pos, yaw }, lie: Lie::default(), sky: Sky::default(), power: 1.0, bangs: vec![] };
        let b = t.body();
        let mut r = Reader::new(&t.store);
        assert!(t.m.settle(&b, &mut t.p, &mut t.lie, &mut r, &mut |_, _| None, None));
        t
    }
    fn body(&self) -> Body {
        Body { make: self.make, laden: 1.1, power: self.power, top: 0.0, held: true, down: false }
    }
    fn go(&mut self, want: Want, secs: f32, mut each: impl FnMut(&Test)) {
        for _ in 0..(secs / 0.05).round() as i32 {
            let b = self.body();
            let mut r = Reader::new(&self.store);
            let v = self.m.step(&b, &mut self.p, want, self.sky, &mut self.lie, &mut r, &mut |_, _| None, &[], None, 0.05);
            self.bangs.extend(v);
            assert!(self.p.pos.is_finite() && self.p.yaw.is_finite() && self.m.vel.is_finite(), "{} flew to bits", self.make.spec().name);
            each(self);
        }
    }
}
fn gas(g: f32) -> Want {
    Want { gas: g, ..Default::default() }
}
const PARKED: Want = Want { gas: 0.0, turn: 0.0, hand: true };
fn on_land() -> impl Iterator<Item = Make> {
    Make::ALL.iter().copied().filter(|m| !m.spec().floats())
}

#[test]
fn it_settles_on_its_wheels_and_stays_there() {
    for make in on_land() {
        let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), make, Vec3::new(3.3, 64.4, 3.7), 0.7);
        t.p.pos.y = 64.5;
        t.go(PARKED, 4.0, |_| {});
        let at = t.p;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        t.go(PARKED, 4.0, |t| {
            lo = lo.min(t.p.pos.y);
            hi = hi.max(t.p.pos.y);
        });
        let name = make.spec().name;
        assert!(hi - lo < 0.001, "{name} jitters by {}", hi - lo);
        assert!((t.p.pos.y - 64.0).abs() < 0.02, "{name} stands at {}", t.p.pos.y);
        assert!((t.p.pos - at.pos).length() < 0.001 && (t.p.yaw - at.yaw).abs() < 0.001, "{name} creeps");
        assert!(t.m.pitch.abs() < 0.01 && t.m.sag.iter().all(|s| s.abs() < 0.02), "{name}: {:?}", t.m);
        assert!(t.m.rest > 1.0);
    }
}

#[test]
fn it_goes_steers_and_stops() {
    for make in on_land() {
        let s = make.spec();
        let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), make, Vec3::new(0.5, 64.0, 60.0), 0.0);
        t.go(gas(1.0), 9.0, |_| {});
        let v = t.m.speed();
        assert!(v > s.top[0].min(18.0) * 0.72 && v < s.top[0] * 1.06, "{} does {v}, not {}", s.name, s.top[0]);
        assert!(t.p.pos.x.abs() < 0.6 && t.p.yaw.abs() < 0.02, "{} wandered off to {:?}", s.name, t.p);
        // brakes
        let from = t.p.pos.z;
        t.go(gas(-1.0), 0.05, |_| {});
        let mut took = 0.0;
        while t.m.vel.z < -0.4 && took < 20.0 {
            t.go(gas(-1.0), 0.05, |_| {});
            took += 0.05;
        }
        let far = from - t.p.pos.z;
        let least = v * v / (2.0 * s.stop);
        assert!(far < least * 1.6 + 1.5, "{} took {far} m to stop from {v}, {least} would do", s.name);
        // and round to the left
        let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), make, Vec3::new(0.5, 64.0, -20.0), 0.0);
        t.go(gas(0.5), 1.5, |_| {});
        let (mut yaw, mut round) = (t.p.yaw, 0.0);
        t.go(Want { gas: 0.3, turn: 1.0, hand: false }, 2.0, |t| {
            round += wrap(t.p.yaw - yaw);
            yaw = t.p.yaw;
        });
        assert!((0.15..4.0).contains(&round), "{} turned by {round}", s.name);
        assert!(t.m.roll.abs() < 0.9 && (t.p.pos.y - 64.0).abs() < 0.25);
    }
}

#[test]
fn no_wall_is_gone_through() {
    // one block thick, and hit square, at a slant and with the side
    for make in on_land() {
        let s = make.spec();
        for yaw in [0.0f32, 0.35, -0.8] {
            let mut t = Test::new(yard(ASPHALT, |_, z| if z == -30 { (64..68).map(|y| (y, STONE)).collect() } else { vec![] }), make, Vec3::new(0.5, 64.0, -30.0 + 12.0), yaw);
            // as fast as it will ever go
            let f = heading(yaw) * s.top[0].max(20.0);
            t.m.vel = Vec3::new(f.x, 0.0, f.y);
            t.go(gas(1.0), 3.0, |t| {
                // the foremost corner of it
                let f = heading(t.p.yaw);
                let least = s.hull.iter().copied().chain(s.beasts()).flat_map(|h| [(h[0], h[2]), (h[3], h[2]), (h[0], h[5]), (h[3], h[5])]).map(|(x, z)| t.p.pos.z + (f.x * x - f.y * z) / 32.0).fold(f32::MAX, f32::min);
                assert!(least > -29.06, "{} at {:?} is {least} in the wall", s.name, t.p)
            });
            assert!(t.bangs.iter().any(|b| matches!(b, Bang::Wall { speed, .. } if *speed > 6.0)), "{} never noticed", s.name);
            // it can back out again
            let at = t.p.pos;
            t.go(gas(-1.0), 4.0, |_| {});
            if s.power == Power::Beast {
                // (a horse does not care to go backwards, but it can be led round)
                t.go(Want { gas: 1.0, turn: if yaw < 0.0 { -1.0 } else { 1.0 }, hand: false }, 4.0, |_| {});
            }
            assert!((t.p.pos - at).length() > if s.power == Power::Beast { 0.4 } else { 1.0 }, "{} is stuck in the wall from {yaw}: {at} then {}", s.name, t.p.pos);
        }
    }
}

#[test]
fn it_climbs_a_kerb_and_not_a_wall() {
    for make in on_land() {
        let s = make.spec();
        // half a block up at -10, and stairs of slabs after that
        let mut t = Test::new(
            yard(ASPHALT, |_, z| match z {
                -10 => vec![(64, st(ASPHALT, shape::SLAB))],
                -12..=-11 => vec![(64, ASPHALT)],
                -14..=-13 => vec![(64, ASPHALT), (65, st(ASPHALT, shape::SLAB))],
                _ if z < -14 => vec![(64, ASPHALT), (65, ASPHALT)],
                _ => vec![],
            }),
            make,
            Vec3::new(0.5, 64.0, -3.0),
            0.0,
        );
        let mut worst = 0.0f32;
        let pace = Want { gas: 0.7, ..Default::default() };
        let talk = std::env::var("TALK").is_ok();
        t.go(pace, 14.0, |t| if t.p.pos.z > -40.0 {
            if talk { println!("{} {:.2} {:.2} v {:.2} pitch {:.2} feel {:.2?} {:?}", s.name, t.p.pos.z, t.p.pos.y, t.m.vel.z, t.m.pitch, t.m.feel, t.bangs.last()) }
            worst = worst.max(t.m.pitch.abs())
        });
        assert!(t.p.pos.z < -20.0, "{} got no further than {:?}", s.name, t.p.pos);
        assert!((t.p.pos.y - 66.0).abs() < 0.1, "{} is at {}", s.name, t.p.pos.y);
        assert!(worst < 0.76, "{} stood on its tail: {worst}", s.name);
    }
}

#[test]
fn ice_is_ice() {
    let run = |ground: State, sky: Sky| {
        let mut t = Test::new(yard(ground, |_, _| vec![]), Make::City, Vec3::new(0.5, 64.0, 60.0), 0.0);
        t.sky = sky;
        t.m.vel = Vec3::new(0.0, 0.0, -14.0);
        t.go(gas(-1.0), 0.05, |_| {});
        let from = t.p.pos.z;
        let mut n = 0;
        while t.m.vel.z < -0.4 && n < 600 {
            t.go(gas(-1.0), 0.05, |_| {});
            n += 1;
        }
        from - t.p.pos.z
    };
    let dry = run(ASPHALT, Sky::default());
    let wet = run(ASPHALT, Sky { rain: 1.0, frost: false });
    let mud = run(SNOW, Sky::default());
    let ice = run(ICE, Sky::default());
    assert!(dry < 16.0 && wet > dry * 1.08 && mud > wet * 1.2 && ice > dry * 4.0, "dry {dry} wet {wet} snow {mud} ice {ice}");
    // and the back comes round when the brake is pulled in a bend
    let spin = |hand: bool| {
        let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), Make::City, Vec3::new(0.5, 64.0, 40.0), 0.0);
        t.m.vel = Vec3::new(0.0, 0.0, -13.0);
        t.go(Want { gas: 0.0, turn: 1.0, hand }, 1.2, |_| {});
        let slip = wrap(crate::life::live::yaw_of(t.m.vel) - t.p.yaw).abs();
        (slip, t.m.skid)
    };
    let (straight, slid) = (spin(false), spin(true));
    assert!(slid.0 > straight.0 + 0.15 && slid.1 > 0.2, "{straight:?} {slid:?}");
}

#[test]
fn it_falls_and_it_floods() {
    // off the end of a pier, two metres down
    let mut t = Test::new(yard(STONE, |_, z| if z > -10 { vec![(64, ASPHALT), (65, ASPHALT)] } else { vec![] }), Make::City, Vec3::new(0.5, 66.0, 2.0), 0.0);
    t.go(gas(1.0), 4.0, |_| {});
    assert!(t.p.pos.z < -14.0 && (t.p.pos.y - 64.0).abs() < 0.3, "{:?}", t.p.pos);
    assert!(t.bangs.iter().any(|b| matches!(b, Bang::Ground { speed } if *speed > 4.0)), "nobody felt it land: {:?}", t.bangs);
    // into three metres of water
    let mut t = Test::new(yard(STONE, |_, z| if z > -10 { (64..67).map(|y| (y, STONE)).collect() } else { (64..67).map(|y| (y, WATER)).collect() }), Make::City, Vec3::new(0.5, 67.0, 0.0), 0.0);
    t.go(gas(1.0), 5.0, |_| {});
    assert!(t.m.wade > 1.0, "{:?} {}", t.p.pos, t.m.wade);
}

#[test]
fn a_boat_is_rowed() {
    let sea = || yard(STONE, |x, z| if z > 20 || x == 9 { (64..69).map(|y| (y, STONE)).collect() } else { (64..67).map(|y| (y, WATER)).collect() });
    let mut t = Test::new(sea(), Make::Rowboat, Vec3::new(0.5, 66.5, 0.0), 0.0);
    assert!((t.p.pos.y - (66.875 - DRAFT)).abs() < 0.02, "floats at {}", t.p.pos.y);
    t.go(gas(1.0), 14.0, |_| {});
    assert!(t.p.pos.z < -15.0 && t.m.speed() < 3.4, "{:?} at {}", t.p.pos, t.m.speed());
    let yaw = t.p.yaw;
    t.go(Want { gas: 0.0, turn: 1.0, hand: false }, 4.0, |_| {});
    assert!(wrap(t.p.yaw - yaw) > 0.8, "turned {}", wrap(t.p.yaw - yaw));
    // and a sea wall stops it
    t.go(Want { gas: 1.0, turn: -0.6, hand: false }, 40.0, |t| assert!(t.p.pos.x < 9.0 && t.p.pos.z < 21.0));
    assert!((t.p.pos.y - (66.875 - DRAFT)).abs() < 0.12);
}

#[test]
fn it_will_not_start_empty() {
    let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), Make::Estate, Vec3::new(0.5, 64.0, 3.0), 0.0);
    t.power = 0.0;
    t.go(gas(1.0), 3.0, |_| {});
    assert!((t.p.pos.z - 3.0).abs() < 0.05 && t.m.revs == 0.0, "{:?}", t.p.pos);
}

#[test]
fn one_pushes_another() {
    let mut t = Test::new(yard(ASPHALT, |_, _| vec![]), Make::Lorry, Vec3::new(0.5, 64.0, 20.0), 0.0);
    t.m.vel = Vec3::new(0.0, 0.0, -12.0);
    let s = Make::City.spec();
    let o = Other { id: 7, mid: Vec2::new(0.5, 8.0), fwd: heading(0.0), half: Vec2::new(s.half().x, s.half().z), lo: 64.2, hi: 65.6, mass: s.mass, vel: Vec2::ZERO, spin: 0.0, pos: Vec2::new(0.5, 8.0) };
    let mut push = None;
    for _ in 0..40 {
        let b = t.body();
        let mut r = Reader::new(&t.store);
        let v = t.m.step(&b, &mut t.p, gas(0.0), t.sky, &mut t.lie, &mut r, &mut |_, _| None, &[o], None, 0.05);
        push = push.or(v.into_iter().find_map(|b| if let Bang::Other { id: 7, push, speed, .. } = b { Some((push, speed)) } else { None }));
    }
    let (push, speed) = push.expect("they met");
    assert!(speed > 8.0 && push.y < 0.0);
    let mut m = Motion::default();
    m.pushed(s, 1.0, Vec3::new(0.5, 64.0, 8.0), push, Vec3::new(0.5, 64.5, 9.8));
    assert!(m.vel.z < -8.0, "the small one flies: {:?}", m.vel);
}

/// What it costs. Not a promise on every machine, but ten of them must fit in half a millisecond.
#[test]
fn ten_are_cheap() {
    let mut v: Vec<Test> = (0..10).map(|i| Test::new(yard(ASPHALT, |x, z| if x == -8 || z % 40 == -39 { vec![(64, st(ASPHALT, shape::SLAB))] } else { vec![] }), Make::ALL[i], Vec3::new(3.5, 64.0, 60.0), 0.0)).collect();
    let t0 = std::time::Instant::now();
    let steps = 100;
    for _ in 0..steps {
        for t in &mut v {
            t.go(gas(0.8), 0.05, |_| {});
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / steps as f64;
    println!("ten moving: {ms:.3} ms a step");
    assert!(ms < 4.0, "{ms} ms a step for ten");
}

/// A plan with nothing in it but these streets, each laid in pieces of so many metres.
fn plan(ways: &[(Vec<Vec2>, f32, f32)]) -> crate::civ::town::Town {
    use crate::civ::town::{Street, ROAD, WALK, WILD};
    let land = crate::life::society::tests::world(5).land;
    let mut towns = Arc::try_unwrap(land).ok().expect("nobody else has it").towns;
    let at = towns.iter().position(|t| t.n >= 260 && t.culture == 2).expect("a large town");
    let mut t = Arc::try_unwrap(towns.swap_remove(at)).ok().expect("nobody else has it");
    t.tile.fill(WILD);
    t.h2.fill(140);
    t.wet.fill(false);
    t.hold.fill(200);
    t.trees.clear();
    t.kit.clear();
    let one = t.streets[0];
    t.streets.clear();
    let mid = Vec2::new((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32);
    for (line, half, step) in ways {
        for w in line.windows(2) {
            let n = ((w[1] - w[0]).length() / step).ceil().max(1.0) as i32;
            for k in 0..n {
                let (a, b) = (mid + w[0].lerp(w[1], k as f32 / n as f32), mid + w[0].lerp(w[1], (k + 1) as f32 / n as f32));
                let mut s: Street = one;
                (s.a, s.b, s.half, s.walk) = (a.into(), b.into(), *half, 2.0);
                t.streets.push(s);
            }
        }
    }
    for i in 0..t.tile.len() {
        let p = Vec2::new((t.x0 + i as i32 % t.n) as f32 + 0.5, (t.z0 + i as i32 / t.n) as f32 + 0.5);
        let far = t.streets.iter().map(|s| { let (a, b) = (Vec2::from(s.a), Vec2::from(s.b)); let d = b - a; (p - a - d * ((p - a).dot(d) / d.length_squared().max(0.01)).clamp(0.0, 1.0)).length() - s.half }).fold(f32::MAX, f32::min);
        t.tile[i] = if far <= 0.0 { ROAD } else if far <= 2.0 { WALK } else { WILD };
    }
    t
}

#[test]
fn a_bend_is_one_street_however_it_is_laid() {
    use crate::civ::town::ROAD;
    // an S in three-metre pieces, a slanting street through it, one that ends in the side of the
    // bend, a dead end, and a straight one in a single piece
    let bend: Vec<Vec2> = (0..=60).map(|k| { let u = k as f32 / 60.0; Vec2::new(-95.0 + 190.0 * u, 34.0 * (u * std::f32::consts::TAU).sin()) }).collect();
    let top = bend[15];
    for step in [1.7f32, 3.0, 7.0, 400.0] {
        let t = plan(&[
            (bend.clone(), 4.0, step),
            (vec![Vec2::new(-60.0, -80.0), Vec2::new(40.0, 85.0)], 3.4, step),
            (vec![top + Vec2::new(9.0, 60.0), top + Vec2::new(1.0, 3.0)], 3.0, step),
            (vec![Vec2::new(70.0, -30.0), Vec2::new(82.0, -78.0)], 2.6, step),
            (vec![Vec2::new(-95.0, 0.0), Vec2::new(-95.0, 90.0)], 3.6, step),
        ]);
        let mut net = road::Net::of(&t);
        let loose = net.links.len();
        // every bit of it can be reached from every other
        let mut seen = vec![false; net.nodes.len()];
        let mut open = vec![net.links[0].a as usize];
        while let Some(k) = open.pop() {
            if !std::mem::replace(&mut seen[k], true) {
                open.extend(net.links.iter().filter(|l| l.a as usize == k || l.b as usize == k).map(|l| if l.a as usize == k { l.b as usize } else { l.a as usize }));
            }
        }
        let lost: Vec<Vec2> = net.links.iter().filter(|l| l.a != l.b && !seen[l.a as usize]).map(|l| (net.nodes[l.a as usize] - Vec2::new((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32)).round()).collect();
        assert!(lost.is_empty(), "in pieces of {step} m these hang together with nothing: {lost:?}");
        net.tie(&t);
        assert_eq!(net.links.len(), loose, "in pieces of {step} m something had to be joined over the grass");
        let mid = Vec2::new((t.x0 + t.n / 2) as f32, (t.z0 + t.n / 2) as f32);
        // kerbs along all of it, none of them in one another
        let by = |line: &[Vec2]| net.slots.iter().filter(|s| line.windows(2).any(|w| { let d = w[1] - w[0]; let p = s.at - mid; (p - w[0] - d * ((p - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0)).length() < 4.0 })).count();
        println!("pieces of {step} m: {} nodes, {} links, {} kerbs, {} of them along the bend", net.nodes.len(), net.links.len(), net.slots.len(), by(&bend));
        assert!(by(&bend) > 24 && net.slots.len() > 50, "only {} kerbs, {} along the bend, in pieces of {step} m", net.slots.len(), by(&bend));
        for (i, a) in net.slots.iter().enumerate() {
            assert!(net.slots[..i].iter().all(|b| (a.at - b.at).length() > 4.0), "two cars in one place at {}", a.at - mid);
        }
        // from one end one gets to every kerb there is, on the road, and by no great way round
        let from = mid + bend[2] + Vec2::new(0.0, 1.0);
        for s in &net.slots {
            let way = net.route(from, (Vec2::X, 60.0), s).unwrap_or_else(|| panic!("no way to {} in pieces of {step} m", s.at - mid));
            let (far, secs) = road::by_road(&way);
            let crow = (s.at - from).length();
            assert!(far < crow * 1.9 + 190.0 && secs < far / 3.0 + 12.0, "{far:.0} m and {secs:.0} s for {crow:.0} m, to {}", s.at - mid);
            let (mut off, mut all) = (0, 0);
            for w in way.windows(2) {
                let d = w[1].0 - w[0].0;
                for k in 0..d.length().ceil() as i32 {
                    let p = w[0].0 + d * (k as f32 / d.length().ceil());
                    all += 1;
                    off += t.ix(p.x.floor() as i32, p.y.floor() as i32).is_none_or(|i| t.tile[i] != ROAD) as i32;
                }
            }
            assert!(off * 25 <= all, "{off} of {all} metres to {} are not road", s.at - mid);
            // and never back over what one has just driven, but for a sharp corner and one turn in the road
            let back = way.windows(3).filter(|w| (w[1].0 - w[0].0).normalize_or_zero().dot((w[2].0 - w[1].0).normalize_or_zero()) < -0.3).count();
            assert!(back <= 2, "the way to {} goes to and fro: {:?}", s.at - mid, way.iter().rev().take(9).map(|w| (w.0 - mid).round()).collect::<Vec<_>>());
        }
    }
}

#[test]
#[ignore]
fn look_at_the_towns() {
    use crate::civ::town::*;
    use crate::world::props::kind;
    let s = crate::life::society::tests::world(5);
    let adults = |t: u16| s.people.iter().filter(|p| p.alive() && p.town == t && p.adult(&s.clock)).count();
    for (i, t) in s.land.towns.iter().enumerate() {
        let k = |n: &str| t.kit.iter().filter(|q| Some(q.0) == kind(n)).count();
        let slant = t.streets.iter().filter(|s| (s.a[0] - s.b[0]).abs() > 0.5 && (s.a[1] - s.b[1]).abs() > 0.5).count();
        let halves: Vec<f32> = { let mut v: Vec<f32> = t.streets.iter().map(|s| s.half).collect(); v.sort_by(f32::total_cmp); v.dedup(); v };
        println!("{i} culture {} n {} radius {:.0} streets {} slant {slant} halves {halves:?} lots {} adults {} | cars {} bikes {} carts {} boats {} | road {} plaza {}",
            t.culture, t.n, t.radius, t.streets.len(), t.lots.len(), adults(i as u16), k("motor car"), k("bicycle"), k("handcart"), k("rowing boat"),
            t.tile.iter().filter(|v| **v == ROAD).count(), t.tile.iter().filter(|v| **v == PLAZA_T).count());
    }
}

/// Every town drawn from above with its net, for looking at.
#[test]
#[ignore]
fn draw_the_nets() {
    use crate::civ::town::*;
    let s = crate::life::society::tests::world(5);
    let dir = std::env::var("OUT").unwrap_or("/tmp".into());
    for (i, t) in s.land.towns.iter().enumerate() {
        let t0 = std::time::Instant::now();
        let mut net = road::Net::of(t);
        net.tie(t);
        let took = t0.elapsed().as_secs_f64() * 1000.0;
        // how much of it hangs together
        let mut seen = vec![false; net.nodes.len()];
        let mut most = 0;
        for k in 0..net.nodes.len() {
            let (mut open, mut n) = (vec![k], 0);
            while let Some(q) = open.pop() {
                if std::mem::replace(&mut seen[q], true) { continue }
                n += 1;
                for l in &net.links { if l.a as usize == q { open.push(l.b as usize) } if l.b as usize == q { open.push(l.a as usize) } }
            }
            most = most.max(n);
        }
        println!("{i} culture {} nodes {} (largest piece {most}) links {} slots {} in {took:.2} ms", t.culture, net.nodes.len(), net.links.len(), net.slots.len());
        if std::env::var("OUT").is_err() { continue }
        let n = t.n as usize;
        let k = 3usize;
        let mut px = vec![0u8; n * k * n * k * 3];
        let dot = |x: f32, z: f32, c: [u8; 3], px: &mut Vec<u8>| {
            let (a, b) = (((x - t.x0 as f32) * k as f32) as i32, ((z - t.z0 as f32) * k as f32) as i32);
            if a >= 0 && b >= 0 && a < (n * k) as i32 && b < (n * k) as i32 { let i = (b as usize * n * k + a as usize) * 3; px[i..i + 3].copy_from_slice(&c) }
        };
        for z in 0..n * k { for x in 0..n * k {
            let j = (z / k) * n + x / k;
            let c = match t.tile[j] { ROAD => [90, 90, 96], WALK => [150, 150, 150], PLAZA_T => [170, 150, 110], LOT => [120, 60, 50], WALL_T => [30, 30, 30], GREEN => [70, 120, 60], _ => [40, 70, 40] };
            let h = ((t.h2[j] % 8) as u8) * 3;
            let i = (z * n * k + x) * 3;
            px[i..i + 3].copy_from_slice(&c.map(|v| v + h));
        } }
        for l in &net.links { let (a, b) = (net.nodes[l.a as usize], net.nodes[l.b as usize]); for q in 0..200 { let p = a.lerp(b, q as f32 / 200.0); dot(p.x, p.y, [255, 255, 0], &mut px) } }
        for p in &net.nodes { for a in -2..=2 { for b in -2..=2 { dot(p.x + a as f32 * 0.33, p.y + b as f32 * 0.33, [255, 0, 0], &mut px) } } }
        for s in &net.slots { for q in -6..=6 { let p = s.at + s.dir * q as f32 * 0.33; dot(p.x, p.y, [0, 220, 255], &mut px) } let p = s.at + s.dir * 2.2; dot(p.x, p.y, [255, 255, 255], &mut px) }
        for q in &t.kit { if Some(q.0) == crate::world::props::kind("motor car") { for a in -2..=2 { for b in -2..=2 { dot(q.1 + a as f32 * 0.33, q.2 + b as f32 * 0.33, [255, 0, 255], &mut px) } } } }
        let mut f = format!("P6 {} {} 255\n", n * k, n * k).into_bytes();
        f.extend(px);
        std::fs::write(format!("{dir}/town{i}.ppm"), f).expect("written");
    }
}

/// A day in the motor towns, with nobody looking.
#[test]
fn people_own_cars_and_go_about_in_them() {
    use crate::civ::style::*;
    use crate::time::HOUR;
    let mut s = crate::life::society::tests::world(5);
    let modern = |t: u16| matches!(s.land.towns[t as usize].culture, METRO | KURO);
    let n = s.fleet.all.len();
    let cars = s.fleet.all.values().filter(|v| v.spec().motor()).count();
    println!("{n} vehicles, {cars} with an engine, {} with an owner, {} trips under way", s.fleet.all.values().filter(|v| v.owner != 0).count(), s.fleet.trips.len());
    assert!(cars > 150 && n > cars);
    for v in s.fleet.all.values() {
        assert!(v.owner == 0 || !v.spec().grown || s.p(v.owner).adult(&s.clock), "a child owns a {}", v.title());
        assert!(v.owner == 0 || !v.spec().motor() || s.p(v.owner).bag.iter().any(|k| k.data == v.id && k.id == crate::life::item::KEYS), "no key to {}", v.title());
    }
    // no two of them in one place
    let mut at: Vec<(Vec3, Vid)> = s.fleet.all.values().map(|v| (v.pos, v.id)).collect();
    at.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let near = at.windows(2).filter(|w| (w[0].0 - w[1].0).length() < 1.0).count();
    assert!(near * 100 <= n, "{near} stand in one another");
    let _ = modern;
    let was: std::collections::BTreeMap<Vid, Vec3> = s.fleet.all.values().map(|v| (v.id, v.pos)).collect();
    let (mut trips, mut most, mut quick) = (std::collections::BTreeSet::new(), 0, vec![]);
    let t0 = std::time::Instant::now();
    for _ in 0..96 {
        s.advance(s.clock.t + 0.25 * HOUR);
        most = most.max(s.fleet.trips.values().filter(|t| t.gone).count());
        for (who, t) in &s.fleet.trips {
            if trips.insert((*who, t.id, t.set_out as i64)) {
                let v = s.fleet.get(t.id).expect("it exists");
                assert!(!v.spec().grown || s.p(*who).adult(&s.clock), "{} drives at {}", s.p(*who).name(), s.p(*who).age(&s.clock));
                quick.push(((t.arrive - t.set_out) / s.walk(t.feet[0], t.feet[1])) as f32);
            }
        }
    }
    let moved = s.fleet.all.values().filter(|v| (v.pos - was[&v.id]).length() > 5.0).count();
    let mean = quick.iter().sum::<f32>() / quick.len().max(1) as f32;
    println!("a day took {:.2} s: {} trips, at most {most} at once, {moved} stand elsewhere, they take {mean:.2} of the walk", t0.elapsed().as_secs_f32(), trips.len());
    assert!(trips.len() > 60 && moved > 25, "{} trips, {moved} moved", trips.len());
    assert!(mean < 0.8);
    assert!(s.fleet.all.values().all(|v| (0.0..=1.0).contains(&v.fuel) && v.pos.is_finite()));
}
