fn main() { for n in 0..2u8 { let h = civ::own::mill::numbers::house(n);
 let o = civ::plan::Order { arch: if n == 1 { 301 } else { 299 }, culture: if n == 1 { civ::style::KURO } else { civ::style::METRO }, tier: 2, seed: 7, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None };
 let p = civ::plan::build(&o); let l = civ::own::machina::tests::lit(&p); let s = h.sh;
 for y0 in [-5, -1] { let mut q = ((s.0 + s.2) / 2, y0, (s.1 + s.3) / 2); let mut c = l(q.0, q.1, q.2)[3]; let mut out = vec![(q, c)]; if c == 0 { println!("{n} {y0}: dark"); continue }
  for _ in 0..40 { let near = [(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)].iter().map(|d| (q.0 + d.0, q.1 + d.1, q.2 + d.2)).filter(|q| q.0 >= 0 && q.2 >= 0 && q.0 < h.w && q.2 < h.d).max_by_key(|q| l(q.0, q.1, q.2)[3]); let Some(m) = near else { break }; let v = l(m.0, m.1, m.2)[3]; if v <= c { break; } q = m; c = v; out.push((q, c)); }
  println!("{n} {y0}: {out:?}"); } } }
