//! Writes somebody down for looking at without the game: `cargo run --profile quick -p bloom_sculpt --example bust -- out.bin [man]`
use bloom_sculpt::{body::*, cloth::*, hair::*, head::*, mesh::*, paint::*, skin::*, some::somebody};
use glam::Vec3;
use std::io::Write;

pub fn save(path: &str, surfs: &[Surf], sheet: &Sheet, face: &[(&str, [f32; 4])]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).expect("a file"));
    let u = |f: &mut dyn Write, v: u32| f.write_all(&v.to_le_bytes()).unwrap();
    u(&mut f, surfs.len() as u32);
    for s in surfs {
        u(&mut f, s.pos.len() as u32);
        u(&mut f, s.idx.len() as u32);
        let mut fl = |v: &mut dyn Iterator<Item = f32>| for x in v { f.write_all(&x.to_le_bytes()).unwrap() };
        fl(&mut s.pos.iter().flatten().copied());
        fl(&mut s.nrm.iter().flatten().copied());
        fl(&mut s.ink.iter().flatten().copied());
        fl(&mut s.uv.iter().flatten().copied());
        fl(&mut s.col.iter().flatten().map(|c| *c as f32 / 255.0));
        for i in &s.idx { f.write_all(&i.to_le_bytes()).unwrap(); }
    }
    u(&mut f, sheet.side as u32);
    u(&mut f, sheet.high as u32);
    for p in &sheet.px { f.write_all(p).unwrap(); }
    u(&mut f, face.len() as u32);
    for (n, v) in face { u(&mut f, n.len() as u32); f.write_all(n.as_bytes()).unwrap(); for x in v { f.write_all(&x.to_le_bytes()).unwrap(); } }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or("/tmp/bust.bin".into());
    let male = args.iter().any(|a| a == "man");
    let t0 = std::time::Instant::now();
    let b = somebody(male, if male { 178.0 } else { 165.0 });
    let mut sheet = Sheet::new(2048, 11.0);
    let c = Flesh::of(hex(0xFBE3D6));
    let (mut body, mut face) = (Mesh::default(), Mesh::default());
    let f = Fine { k: 1.0 };
    let l = Lines::new(&Skull { masc: male as i32 as f32, ..Skull::default() });
    let seat = Seat { at: Vec3::new(0.0, b.b.chin + CHIN, 0.0), k: 1.0 };
    head(&mut face, &l, &seat, &b.n, f, &Neck { at: &|a, y| b.neck(a, y), ring: b.ring() });
    let e = ear_skin(&mut sheet, c.base, c.rose, c.line);
    ears(&mut body, &l, &seat, &b.n, f, &e, 1.0, 0.0);
    skin(&mut body, &mut sheet, &b, &c, f, &Bare { trunk: Some((999.0, 0.0)), arms: [Some(0.0); 2], legs: [Some((999.0, 0.0)); 2] });
    under_layer(&mut body, &mut sheet, &b, f, hex(if male { 0x3C4048 } else { 0x3E434E }), &Under { top: true, low: true });
    let h = hand_skin(&mut sheet, &c, hex(0xF7C9BE));
    let q = foot_skin(&mut sheet, &c, hex(0xF7C9BE));
    for s in 0..2 { hand(&mut body, &b, s, f, &Glove { off: 0.0, skin: &h, stuff: Stuff::Skin, short: false }); foot(&mut body, &b, s, f, &q, 0.0); }
    let comb = Comb { fringe: Fringe::Swept, tail: Some(Tail::Low), locks: 7.0, ahoge: true, hair: hex(0xC4622A), ..PLAIN };
    let sw = if args.iter().any(|a| a == "bald") { vec![] } else { hair(&mut body, &mut sheet, &l, &seat, &b.n, f, &comb) };
    println!("{} swing", sw.len());
    println!("{} and {} faces, {:.0} ms, {} dots down, {} times full", body.tris.len(), face.tris.len(), t0.elapsed().as_secs_f32() * 1000.0, sheet.high, sheet.full);
    if args.iter().any(|a| a == "down") { body.lay(&b.spread); }
    let v = |c: Hue| [c.x, c.y, c.z, 1.0];
    save(&out, &[body.finish(0.01, sheet.down()), face.finish(0.01, 1.0)], &sheet, &[("skin", v(c.base)), ("deep", v(c.deep)), ("rose", v(c.rose)), ("line", v(c.line)), ("lash", v(hex(0x2E1A16))), ("hair", v(hex(0x9A4A1E))), ("iris_r", v(hex(0x4FA060))), ("iris_l", v(hex(0x4FA060)))]);
    let _ = Fit { ..SKIN };
}
