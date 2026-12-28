use civ::own::mill::{self, numbers::house}; use world::block::*; use civ::canvas::KEEP;
fn main() { for n in 0..2u8 { let h = house(n);
    let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
    let mut r = rng::Rng::new(5); let s = civ::style::style_as(o.culture, 2, 0, 3); let mut k = civ::own::kit::Work::new(&o, &s, h.w, h.d, &mut r); mill::draw(&mut k, h); let c = &k.c;
    let w = civ::ways::Walk::of(c);
    for q in c.props.iter() { if matches!(world::props::DEFS[q.kind as usize].what, world::props::Use::Sleep(_) | world::props::Use::Sit(_)) { let p = (q.pos[0].floor() as i32, q.pos[1].round() as i32, q.pos[2].floor() as i32); if !w.near(p.0, p.1, p.2) { println!("{n}: {} at {p:?}", world::props::DEFS[q.kind as usize].name); } } }
    for y in -c.below..c.h { for z in 0..c.d { for x in 0..c.w { let s = c.get(x, y, z); if s != KEEP && fast()[id(s) as usize].kind == Kind::Model && !w.near(x, y, z) { println!("{n}: {} at {x} {y} {z}", BLOCKS[id(s) as usize].name); } } } }
    let p = civ::plan::build(&o); let l = mill::layout(n);
    for (i, r) in l.racks.iter().enumerate() { let q = &p.c.props[i]; if q.kind != world::props::p::HEAD_SHELF || glam::Vec3::from(q.pos).distance(r.translation.into()) > 0.01 { println!("{n}: rack {i} at {:.2}: there is {} at {:?}", glam::Vec3::from(r.translation), world::props::DEFS[q.kind as usize].name, q.pos); break; } }
} }
