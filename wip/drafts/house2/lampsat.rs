fn main() { // lamps of a house on a floor: lampsat kuro -21
 let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let f: i32 = a[1].parse().unwrap(); let h = civ::own::mill::numbers::house(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let l = civ::own::machina::tests::lit(&p);
 for q in civ::own::mill::lamps::lamps(n) { if q.floor != f { continue } let c = q.blocks[0].0; println!("{:?} {} at {:.1}, first block {c}: there is {} ; light {:?} - {}", q.make, q.of, q.at, { let s = p.c.get(c.x, c.y, c.z); if s == civ::canvas::KEEP { "keep".into() } else { world::block::BLOCKS[world::block::id(s) as usize].name.to_string() } }, l(c.x, c.y, c.z), q.why); }
}
