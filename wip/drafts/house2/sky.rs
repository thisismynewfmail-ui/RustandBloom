fn main() { for n in 0..2u8 { let h = civ::own::mill::numbers::house(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let l = civ::own::machina::tests::lit(&p);
 // the brightest daylight inside the hall over the shaft, height by height
 let (x0, z0, x1, z1) = h.hut; let mut v = vec![];
 for y in 1..h.eaves - 1 { for z in z0 + 1..z1 { for x in x0 + 1..x1 { if world::block::full_opaque(p.c.get(x, y, z)) { continue; } let c = l(x, y, z)[3]; if c > 3 { v.push((c, x, y, z)); } } } }
 v.sort_by(|a, b| b.cmp(a)); println!("{n}: {} cells; {:?}", v.len(), v.iter().take(24).collect::<Vec<_>>()); } }
