//! Many heads at once, each combed another way: `heads out.bin [from]`. What they have on is nothing but hair.
use bloom_sculpt::{bones::Bones, hair::*, head::*, mesh::*, paint::*, skin::Flesh};
use glam::Vec3;
#[path = "bust.rs"]
#[allow(dead_code)]
mod bust;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let k = |f: Fringe| Comb { fringe: f, ..PLAIN };
    let c = |h: u32, q: Comb| Comb { hair: hex(h), ..q };
    let all = [
        c(0x2C2A38, Comb { side: -6.5, back: -7.5, bob: 7.0, full: 0.78, ..k(Fringe::Blunt) }), c(0xE9DFA6, Comb { side: -6.5, back: -7.5, curtain: 28.0, locks: 22.0, wave: 1.0, full: 0.75, ..k(Fringe::Swept) }), c(0xF08A9E, Comb { tail: Some(Tail::Twin), locks: 14.0, full: 0.66, ..k(Fringe::Blunt) }),
        c(0xB9C2D6, Comb { side: -6.5, back: -7.5, bob: 6.5, sharp: true, full: 0.5, ..k(Fringe::Side) }), c(0x3A2A22, Comb { braid: Some(Plait::Back), locks: 9.0, full: 0.6, ..k(Fringe::Parted) }), c(0x8C5A30, Comb { bun: Some(Bun::Messy), locks: 9.0, full: 0.72, ..k(Fringe::Wispy) }),
        c(0x4A3424, Comb { side: 0.4, back: -5.6, full: 0.58, tufts: 6, ..k(Fringe::Messy) }), c(0x23232B, Comb { side: 6.6, back: 3.4, full: 0.52, shaved: true, ..k(Fringe::SideM) }), c(0xC8CCD4, Comb { side: 0.6, back: -5.0, full: 0.36, beard: Beard::Long, ..k(Fringe::Crop) }),
        c(0x6A3A20, Comb { side: 0.6, back: -5.0, full: 0.12, beard: Beard::Short, ..k(Fringe::Edge) }), c(0x2A1C16, Comb { side: -4.0, back: -6.0, full: 0.95, curl: 1.0, coil: true, ..k(Fringe::Curls) }), c(0x56B08A, Comb { hawk: true, shaved: true, full: 0.1, ..k(Fringe::Hawk) }),
        c(0x5A3A2A, Comb { locs: true, beads: true, side: -6.0, back: -7.0, full: 0.6, ..k(Fringe::Locs) }), c(0x9A4A2A, Comb { side: -1.0, back: -6.0, full: 0.42, ..k(Fringe::Slick) }), c(0xD8B878, Comb { ringlets: true, side: -5.5, back: -7.0, full: 0.7, crown: true, ..k(Fringe::Parted) }), c(0x7A4AA0, Comb { side: -6.5, back: -7.5, curtain: 12.0, tufts: 3, flick: true, locks: 11.0, full: 0.86, ..k(Fringe::Messy) }),
    ];
    let from: usize = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut sheet = Sheet::new(2048, 8.0);
    let (mut body, mut face) = (Mesh::default(), Mesh::default());
    let f = Fine { k: 1.0 };
    let s = Flesh::of(hex(0xFBE3D6));
    let e = ear_skin(&mut sheet, s.base, s.rose, s.line);
    for (i, c) in all.iter().skip(from).take(8).enumerate() {
        let male = matches!(from + i, 6 | 7 | 8 | 9 | 13);
        let l = Lines::new(&Skull { masc: male as i32 as f32, ..Skull::default() });
        let seat = Seat { at: Vec3::new(((3 - i as i32 % 4) as f32 - 1.5) * 38.0, if i < 4 { 62.0 } else { 20.0 }, 0.0), k: 1.0 };
        let b = Bones { links: [(40, 200), (0, 0), (0, 0)], ..Bones::any() };
        let who = bloom_sculpt::some::somebody(male, if male { 178.0 } else { 165.0 });
        let off = seat.at - Vec3::new(0.0, who.b.chin + CHIN, 0.0);
        head(&mut face, &l, &seat, &b, f, &Neck { at: &|a, y| { let (p, n, h) = who.neck(a, y - off.y); (p + off, n, h) }, ring: who.ring() - 3.0 + off.y });
        ears(&mut body, &l, &seat, &b, f, &e, 1.0, 0.0);
        let n = body.tris.len();
        let sw = hair(&mut body, &mut sheet, &l, &seat, &b, f, &Comb { seed: 7 + i as u64, ..*c });
        println!("{}: {} faces, {} links", from + i, body.tris.len() - n, sw.iter().map(|s| s.links.len()).sum::<usize>());
    }
    println!("{} dots down, {} times full", sheet.high, sheet.full);
    let v = |c: Hue| [c.x, c.y, c.z, 1.0];
    bust::save(&args[0], &[body.finish(0.01, sheet.down()), face.finish(0.01, 1.0)], &sheet, &[("skin", v(s.base)), ("deep", v(s.deep)), ("rose", v(s.rose)), ("line", v(s.line)), ("lash", v(hex(0x2E1A16))), ("hair", v(hex(0x4A3424))), ("iris_r", v(hex(0x4F80B0))), ("iris_l", v(hex(0x4F80B0)))]);
}
