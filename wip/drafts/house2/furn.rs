use world::props::DEFS; use life::space::prop_box;
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let n = (a[0] == "kuro") as u8; let v: Vec<f32> = a[1..].iter().map(|q| q.parse().unwrap()).collect();
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); println!("lane {:?} intake {:?} store {:?} hut {:?}", civ::own::mill::numbers::house(n).lane, civ::own::mill::numbers::house(n).intake, civ::own::mill::numbers::house(n).store, civ::own::mill::numbers::house(n).hut);
 for q in p.c.props.iter().filter(|q| DEFS[q.kind as usize].solid) { let b = prop_box(q); if b[0] < v[3] && b[3] > v[0] && b[2] < v[5] && b[5] > v[2] && b[1] < v[4] && b[4] > v[1] { println!("{} at {:?} yaw {:.1}: {:.2?}", DEFS[q.kind as usize].name, q.pos, q.yaw, b); } } }
