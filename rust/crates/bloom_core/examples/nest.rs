//! What is wrong with the drawing of a nest: where nobody can stand or walk, where the rail goes through a wall, who would be kept in the rock. And where the joints of somebody are who is in one of its forms, for
//! whoever builds something round them.
//!
//! ```bash
//! cargo run --profile quick -p bloom_core --example nest -- 3
//! cargo run --profile quick -p bloom_core --example nest -- poses
//! cargo run --profile quick -p bloom_core --example nest -- runs 0.3
//! ```
use bloom_core::anim::{Animator, Drive, Stance, Style};
use bloom_core::body::shape::{Condition, Shape};
use bloom_core::body::skeleton::B;
use bloom_core::civ::own::nest::{faults, plan, walk, Form};
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::life::nest::held::sits_in;
use bloom_core::rng::Rng;
use glam::{Affine3A, Vec3};

fn poses() {
    let flat = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
    let joints = [("head", B::Head), ("chest", B::Chest), ("hips", B::Pelvis), ("elbow", B::FArmR), ("hand", B::HandR), ("knee", B::ShinR), ("foot", B::FootR)];
    println!("{:8} {}", "", joints.map(|j| format!("{:^20}", j.0)).join(" "));
    for f in Form::ALL {
        let mut sum = [Vec3::ZERO; 7];
        for n in 0..4u64 {
            let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), false, &mut Rng::new(n + 3)));
            let mut a = Animator::new(Shape::new(&p, &Condition::natural(&p, 24.0 + 8.0 * n as f32)), Style::of(false, 0.5, 0.5, 0.5), true, 3);
            let (own, how, stance) = sits_in(f, 7, 0, 0.0);
            for _ in 0..150 {
                if stance == Stance::Held { a.held_by(Some(how.hold(&a, &own, None))); }
                a.update(1.0 / 60.0, &Drive { stance, pos: own.translation.into(), ..Drive::still(&flat) });
            }
            let node = a.node().unwrap_or(Affine3A::IDENTITY);
            for (s, (_, b)) in sum.iter_mut().zip(joints) { *s += node.transform_point3(a.frames.pos(b) / 32.0) * 0.25; }
        }
        println!("{:8} {}", f.name(), sum.map(|s| format!("{:6.2}{:6.2}{:6.2}  ", s.x, s.y, s.z)).join(" "));
    }
}

/// How a full one gets on by itself for an hour, with as many in it as one says, a share of what there is room for.
fn runs(share: f32) {
    use bloom_core::life::nest::{At, Hap, Held, Nest, Works};
    let mut r = Rng::new(5);
    let mut n = Nest::new(0, 0.0, 0.0, &mut r);
    let l = plan();
    for id in 0..(l.room() as f32 * share) as u32 {
        let mut h = Held { gift: [r.f32(), r.f32(), r.f32(), r.f32()], wear: r.range(0.0, 0.5), read: true, bare: true, ..Default::default() };
        let f = Form::ALL[r.below(15)];
        match (r.chance(0.55), n.free_seat(f, &mut r)) {
            (true, Some(k)) if !matches!(f, Form::Caged | Form::Jarred) => (h.at, h.form) = (At::Seat(f, k), Some(f)),
            _ => match (r.chance(0.5), n.free_seat(Form::Celled, &mut r)) { (true, Some(k)) => (h.at, h.form) = (At::Seat(Form::Celled, k), Some(Form::Celled)), _ => match (0..l.racks() as u16).find(|k| n.on_rack(*k).is_none()) { Some(k) => h.at = At::Rack(k), None => continue } },
        }
        n.held.insert(100 + id, h);
    }
    let mut busy = [0.0f32; 17];
    for hour in 0..4 {
        let mut haps = vec![];
        for _ in 0..9000 { n.step(0.1, &mut r, &mut haps); for w in Works::ALL { if n.benches[w as usize].who.is_some() { busy[w as usize] += 1.0 / 36000.0; } } }
        let made = haps.iter().filter(|h| matches!(h, Hap::Formed(..))).count();
        println!("a quarter of an hour: {made} made, {} undone; {:?}", haps.iter().filter(|h| matches!(h, Hap::Undone(_))).count(), n.stock);
        if hour == 3 { println!("{}", Form::ALL.map(|f| format!("{} {}/{:.0}", f.name(), n.have(f), n.wants(f))).join(", ")); println!("on the rail {}, called {}, of the machines busy: {}", n.held.values().filter(|h| matches!(h.at, At::Rack(_))).count(), n.calls.len(), Works::ALL.map(|w| format!("{} {:.0}%", w.name(), busy[w as usize] * 100.0)).join(", ")); }
    }
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_default();
    if arg == "poses" { return poses(); }
    if arg == "runs" { return runs(std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(0.3)); }
    if arg == "column" {
        // (what stands over one another at a spot: `column 46 77 -18 -6`)
        let n: Vec<i32> = std::env::args().skip(2).filter_map(|s| s.parse().ok()).collect();
        let c = faults::drawn(3);
        for y in (n[2]..=n[3]).rev() { let b = c.get(n[0], y, n[1]); println!("{y}: {} ({})", bloom_core::world::block::BLOCKS.get(bloom_core::world::block::id(b) as usize).map_or("-", |b| b.name), bloom_core::world::block::meta(b)); }
        return;
    }
    let l = plan();
    println!("room for {} people, {} of them on the rail; {:.0} m of rail; {} places one goes by", l.room(), l.racks(), l.long, walk::net().at.len());
    let v = faults::all(arg.parse().unwrap_or(3));
    for f in v.iter().take(60) { println!("{f}"); }
    println!("{} faults", v.len());
}
