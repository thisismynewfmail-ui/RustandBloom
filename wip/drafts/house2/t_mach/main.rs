#![allow(warnings)]
//! The drawing of the house as it stands in my copy, with everything else out of the ready-made core: its own tests (rustc --test), and whatever program is called for at the end.
pub mod life { pub use bloom_core::life::*; pub mod space; }
pub use bloom_core::{anim, body, color, crew, droid, genome, ledger, mood, noise, rng, sound, time};
pub mod world { pub use bloom_core::world::*; pub mod block; pub mod tex; }
/// A block the ready-made core does not know yet, as one that lets as much light through.
pub fn known(s: u16) -> u16 { use world::block::*; if s == u16::MAX || (id(s) as usize) < bloom_core::world::block::COUNT { s } else if fast()[id(s) as usize].kind == Kind::Mat { st(STEEL_DARK, meta(s)) } else { st(GRATE, meta(s)) } }
pub mod lay;
pub mod civ {
    pub use bloom_core::civ::*;
    pub mod ways;
    pub mod plan {
        pub use bloom_core::civ::plan::*;
        use bloom_core::civ::style::style_as;
        pub fn build(o: &Order) -> Plan {
            let kuro = o.arch == bloom_core::civ::own::machina::RECLAIM_YARD;
            let h = crate::civ::own::mill::numbers::house(kuro as u8);
            let mut r = crate::rng::Rng::new(o.seed ^ (o.arch as u64) << 40 ^ (o.culture as u64) << 52).fork("body");
            let st = style_as(o.culture, o.tier, o.look, r.next_u64());
            let mut k = bloom_core::civ::own::kit::Work::new(o, &st, h.w, h.d, &mut r);
            crate::civ::own::mill::draw(&mut k, h);
            let (mut c, bulk, storeys) = (std::mem::replace(&mut k.c, bloom_core::civ::canvas::Canvas::new(1, 1, 1, 1)), std::mem::take(&mut k.bulk), k.storeys);
            crate::civ::ways::open_up(&mut c);
            Plan { order: *o, c, bulk, storeys }
        }
    }
    pub mod own {
        pub use bloom_core::civ::own::*;
        pub mod mill;
        pub mod machina {
            pub use bloom_core::civ::own::machina::*;
            pub mod tests {
                use crate::civ::canvas::KEEP;
                use crate::civ::plan::Plan;
                use crate::world::block::STONE;
                pub fn lit(q: &Plan) -> impl Fn(i32, i32, i32) -> [u8; 4] {
                    use crate::world::chunk::{ix, ColRef, Column};
                    const UP: i32 = 56;
                    let v: Vec<ColRef> = (0..16).map(|i| {
                        let (cx, cz) = (i % 4 - 1, i / 4 - 1);
                        let mut c = Column::empty(cx, cz);
                        for z in 0..32 { for x in 0..32 {
                            for y in 0..=UP { c.set(x, y, z, STONE); }
                            for y in -q.c.below..q.c.h { let s = q.c.get(cx * 32 + x, y, cz * 32 + z); if s != KEEP { c.set(x, UP + y, z, crate::known(s)); } }
                        } }
                        c.rebuild_top();
                        std::sync::Arc::new(parking_lot::RwLock::new(c))
                    }).collect();
                    let l: Vec<_> = (0..4).map(|i| crate::world::light::solve(&std::array::from_fn(|k| v[(i / 2 + k / 3) * 4 + i % 2 + k % 3].clone()), &mut Default::default())).collect();
                    move |x, y, z| { let v = l[((z >> 5) * 2 + (x >> 5)) as usize][((UP + y) >> 5) as usize].get(ix(x & 31, UP + y, z & 31)); [8, 4, 0, 12].map(|s| (v >> s & 15) as u8) }
                }
            }
        }
    }
}
fn main() {}
#[cfg(test)]
mod mach {
use bloom_core::civ::own::machina::*; use crate::civ::own::machina::tests::lit; use crate::civ::plan::{build, Order, Plan}; use crate::civ::canvas::KEEP; use crate::civ::ways::Walk; use crate::civ::arch::ARCHES; use crate::world::block::*; use crate::world::props::{p, DEFS}; use crate::world::berths; use crate::life::space::prop_box; use bloom_core::civ::style::{KURO, METRO}; use bloom_core::life::person::Role; use bloom_core::life::folk::role_at; use std::collections::{BTreeSet, VecDeque};
const ALL: [u16; 2] = [299, 301];
    fn order(a: u16, tier: u8, seed: u64) -> Order {
        Order { arch: a, culture: if ARCHES[a as usize].who == 1 << KURO { KURO } else { METRO }, tier, seed, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None }
    }
    fn some() -> Vec<Plan> {
        let mut v = vec![];
        for a in ALL {
            for tier in 2..3u8 {
                for seed in 0..1u64 {
                    v.push(build(&order(a, tier, 40 + seed * 17 + tier as u64)));
                }
            }
        }
        v
    }
    fn name(p: &Plan) -> String {
        format!("{} (class {}, seed {})", ARCHES[p.order.arch as usize].name, p.order.tier, p.order.seed)
    }
    fn held(bad: Vec<String>) {
        let n = bad.len();
        assert!(bad.is_empty(), "{n} things are wrong:\n  {}", bad.into_iter().take(400).collect::<Vec<_>>().join("\n  "));
    }
#[test]
    fn it_is_not_done_in_the_dark() {
        let (mut bad, mut least, mut n) = (vec![], [15u8; 2], [0; 2]);
        for q in some() {
            let l = lit(&q);
            for t in &q.c.props {
                let bench = matches!(t.kind, p::ASSEMBLY_BENCH | p::DIAGNOSTIC_FRAME);
                if !bench && berths::sockets(t.kind) == 0 {
                    continue;
                }
                let [x, y, z] = t.pos.map(|v| v.floor() as i32);
                // (whoever lies out in the yard has the sky)
                if !bench && l(x, y + 1, z)[3] >= 12 {
                    continue;
                }
                // (along the wall of faces of a works somebody goes with a lamp before her brow, and the racks have lamps of their own: `bloom_mill::station::vault`)
                if unmakes(q.order.arch) && !bench && y < -14 && x < 4 {
                    continue;
                }
                // (whatever is over it, or before it)
                let k = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|(a, b)| l(x + a, y + 1, z + b)).map(|c| c[0].max(c[1]).max(c[2])).max().unwrap_or(0);
                let i = !bench as usize;
                (least[i], n[i]) = (least[i].min(k), n[i] + 1);
                if k < [9, 5][i] {
                    bad.push(format!("{}: {} at {:?} has {k}", name(&q), DEFS[t.kind as usize].name, t.pos));
                }
            }
        }
        eprintln!("{} benches with at least {} on them, {} places for a head with {}", n[0], least[0], n[1], least[1]);
        held(bad);
    }
#[test]
    fn every_bench_in_them_is_somebodys() {
        let mut bad = vec![];
        for p in some() {
            let mut v = vec![];
            for y in 1..p.c.h {
                for z in 0..p.c.d {
                    for x in 0..p.c.w {
                        let s = p.c.get(x, y, z);
                        if s != KEEP && fast()[id(s) as usize].kind == Kind::Model {
                            v.push(role_at(id(s), p.order.arch));
                        }
                    }
                }
            }
            let has = |r: Role, n: usize| v.iter().filter(|q| **q == r).count() >= n;
            let known = v.iter().all(|r| *r != Role::None) && has(Role::Keeper, 2) && has(Role::Mechanic, 2) && has(Role::Clerk, 1) && has(Role::Engineer, 1) && (makes(p.order.arch) || has(Role::Guard, 1));
            if !known || !(7..=18).contains(&v.len()) {
                bad.push(format!("{}: {v:?}", name(&p)));
            }
        }
        held(bad);
    }
#[test]
    fn every_room_can_be_walked_to() {
        let mut bad = vec![];
        for p in some() {
            let k = Walk::of(&p.c);
            for r in &p.c.rooms {
                let (mut all, mut got) = (0, 0);
                for z in r.z0..=r.z1 {
                    for x in r.x0..=r.x1 {
                        let open = (0..2).all(|q| matches!(p.c.get(x, r.y + q, z), AIR | KEEP)) && full_opaque(p.c.get(x, r.y - 1, z));
                        let under = p.c.props.iter().any(|q| DEFS[q.kind as usize].solid && { let b = prop_box(q); (b[1] - r.y as f32).abs() < 1.0 && x as f32 + 0.5 > b[0] - 0.3 && (x as f32 + 0.5) < b[3] + 0.3 && z as f32 + 0.5 > b[2] - 0.3 && (z as f32 + 0.5) < b[5] + 0.3 });
                        if open && !under {
                            all += 1;
                            got += k.near(x, r.y, z) as i32;
                        }
                    }
                }
                if all < 7 || got * 100 < all * 86 {
                    bad.push(format!("{} of {}: one gets to {got} squares of {all}", r.kind, name(&p)));
                }
            }
            if p.c.rooms.len() < 5 {
                bad.push(format!("{} has only {} rooms", name(&p), p.c.rooms.len()));
            }
        }
        held(bad);
    }
#[test]
    fn the_large_ones_fit_in() {
        let mut bad = vec![];
        for p in some() {
            let c = &p.c;
            let furn: Vec<[f32; 6]> = c.props.iter().filter(|q| DEFS[q.kind as usize].solid && (0.0..2.0).contains(&q.pos[1])).map(prop_box).collect();
            let free = |x: i32, z: i32| {
                x >= 0 && z >= 0 && x < c.w && z < c.d
                    && (1..=3).all(|y| { let s = c.get(x, y, z); matches!(s, AIR | KEEP) || passable(s) && fast()[id(s) as usize].kind != Kind::Door })
                    && !furn.iter().any(|b| x as f32 + 0.95 > b[0] && (x as f32 + 0.05) < b[3] && z as f32 + 0.95 > b[2] && (z as f32 + 0.05) < b[5])
            };
            let mut seen = BTreeSet::new();
            let mut open: VecDeque<(i32, i32)> = (0..c.w).filter(|x| free(*x, 0)).map(|x| (x, 0)).collect();
            while let Some((x, z)) = open.pop_front() {
                for (a, b) in DIR {
                    if free(x + a, z + b) && seen.insert((x + a, z + b)) {
                        open.push_back((x + a, z + b));
                    }
                }
            }
            for kind in if makes(p.order.arch) { ["fitters", "assembly"] } else { ["scrapyard", "intake"] } {
                let n = c.rooms.iter().find(|r| r.kind == kind).map_or(0, |r| seen.iter().filter(|q| (r.x0..=r.x1).contains(&q.0) && (r.z0..=r.z1).contains(&q.1)).count());
                if n < 16 {
                    bad.push(format!("a labour robot gets to {n} squares of the {kind} of {}", name(&p)));
                }
            }
        }
        held(bad);
    }
#[test]
    fn whoever_is_in_a_rack_was_set_down_first() {
        for p in some() {
            let n = p.c.props.iter().take_while(|q| berths::sockets(q.kind) > 0).count();
            assert!(p.c.props[n..].iter().all(|q| berths::sockets(q.kind) == 0), "{}", name(&p));
            let places: usize = p.c.props.iter().map(|q| berths::sockets(q.kind)).sum();
            assert!(places >= 40, "{} has room for {places}", name(&p));
            let stands = p.c.props.iter().filter(|q| berths::holds_body(q.kind)).count();
            let pegs: usize = p.c.props.iter().map(|q| berths::pegs(q.kind)).sum();
            if makes(p.order.arch) {
                assert!(stands >= 8 && pegs >= 12, "{}: {stands} {pegs}", name(&p));
            } else {
                assert!(pegs >= 4 && p.c.props.iter().filter(|q| matches!(q.kind, p::PART_HEAP | p::HEAD_HEAP)).count() >= 4);
            }
        }
    }
#[test]
    fn nothing_floats_and_nothing_is_walled_in() {
        let mut bad = vec![];
        for p in some() {
            for (i, q) in p.c.props.iter().enumerate() {
                let d = &DEFS[q.kind as usize];
                let [x, y, z] = q.pos;
                // (what hangs on a wall has been looked at by whoever hung it: `lately`, and `plan` for the hours beside the door)
                if q.kind == p::DOOR_BOARD || !d.solid && (y - y.round()).abs() > 0.02 {
                    continue;
                }
                let foot = |a: f32, b: f32| {
                    let s = p.c.get((x + a).floor() as i32, (y - 0.01).floor() as i32, (z + b).floor() as i32);
                    // (a grating is a floor as well)
                    s == KEEP && y <= 1.01 || s != KEEP && (!passable(s) || stand_height(s).is_some_and(|v| v >= 0.94))
                };
                let on = p.c.props.iter().any(|k| { let b = prop_box(k); (b[4] - y).abs() < 0.12 && x > b[0] - 0.1 && x < b[3] + 0.1 && z > b[2] - 0.1 && z < b[5] + 0.1 });
                if !on && ![(0.0, 0.0), (0.2, 0.2), (-0.2, -0.2)].iter().all(|(a, b)| foot(*a, *b)) {
                    bad.push(format!("the {} at {:?} of {} has nothing under it", d.name, q.pos, name(&p)));
                }
                // its middle is in the open, from the floor up
                for k in 0..((d.size[1] / 32.0).min(3.0).ceil() as i32) {
                    let s = p.c.get(x.floor() as i32, y.floor() as i32 + k, z.floor() as i32);
                    if s != KEEP && !passable(s) && !(shape::PLATE..=shape::CEIL).contains(&(meta(s) & 31)) && meta(s) & 31 < shape::PLATE_L {
                        bad.push(format!("the {} at {:?} of {} stands in {}", d.name, q.pos, name(&p), BLOCKS[id(s) as usize].name));
                    }
                }
                // and no two solid things are in one place
                if d.solid {
                    let a = prop_box(q);
                    for k in p.c.props[..i].iter().filter(|k| DEFS[k.kind as usize].solid) {
                        let b = prop_box(k);
                        let deep = |n: usize| (a[n + 3].min(b[n + 3]) - a[n].max(b[n])).max(0.0);
                        // (heaps lie against one another)
                        let meant = (q.kind, k.kind) == (p::PART_HEAP, p::PART_HEAP);
                        if !meant && deep(0).min(deep(2)) > 0.25 && deep(1) > 0.2 {
                            bad.push(format!("the {} and the {} of {} are in one place, at {:?}", d.name, DEFS[k.kind as usize].name, name(&p), q.pos));
                        }
                    }
                }
            }
        }
        held(bad);
    }
}
