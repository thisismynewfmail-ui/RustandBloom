//! Somebody dressed, for looking at without the game: `people out.bin which [man] [out]`. They stand as they are made, or (without `out`) with their arms down.
use bloom_sculpt::{body::*, hair::*, head::*, math::*, mesh::*, paint::*, skin::*, some::somebody, wear::{stuff::*, *}};
use glam::Vec3;
#[path = "bust.rs"]
#[allow(dead_code)]
mod bust;

fn cloth(a: u32, b: u32, weave: Weave, print: Print) -> Cloth {
    Cloth { base: hex(a), second: hex(b), weave, print, worn: 0.05, seed: 7 }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let male = args.iter().any(|a| a == "man");
    let t0 = std::time::Instant::now();
    let b = somebody(male, if male { 178.0 } else { 165.0 });
    let k = b.b.k;
    let (w, _) = b.reach();
    let (waist, hip, knee) = (b.b.waist_y, b.hip_y, b.j.knee.y);
    let s = Sewn::default();
    let p = |c: Cloth| Piece::plain(c);
    let boots = |c: Cloth| Piece { how: Sewn { shoe: Some(Shoe::Boot), ..s }, leg: Some(28.0 * k), metal: hex(0xA8AEB8), ..p(c) };
    let which = args.get(1).cloned().unwrap_or("alex".into());
    let under = hex(0x3E434E);
    let trousers = |c: Cloth| Piece { how: Sewn { seams: true, patches: true, ..s }, top: waist - 4.0 * k, leg: Some(b.j.ankle.y + 2.0 * k), ..p(c) };
    let o = match which.as_str() {
        "alex" => Outfit {
            inner: Some(Piece { how: Sewn { kind: Kind::Tank, neck: Nk::Turtle, tight: true, ..s }, hem: waist, ..p(cloth(0x26262C, 0x3A3A44, Weave::Stretch, Print::None)) }),
            top: Some(Piece { how: Sewn { neck: Nk::Flaps, yoke: true, cuffs: true, tied: Tied::Knot, ..s }, hem: waist - 1.0 * k, arm: w * 0.66, ..p(cloth(0x788E5C, 0x1E1D20, Weave::Canvas, Print::None)) }),
            bottom: Some(trousers(cloth(0x53413A, 0x6A5548, Weave::Canvas, Print::None))), shoes: Some(boots(cloth(0x34363F, 0x50545F, Weave::Leather, Print::None))), under, ..Outfit::default()
        },
        "pencil" | "long" => {
            let c = if which == "pencil" { (0x3A3A44, 0x202026) } else { (0x4A5A8C, 0x293150) };
            let skirt = if which == "pencil" { Piece { how: Sewn { fall: Fall::Tight, ..s }, top: waist, skirt: Some((knee + 5.0 * k, 0.0)), ..p(cloth(c.0, c.1, Weave::Wool, Print::None)) } } else { Piece { how: Sewn { fall: Fall::Regular, ..s }, top: waist, skirt: Some((11.0 * k, 0.55)), ..p(cloth(c.0, c.1, Weave::Wool, Print::None)) } };
            Outfit { top: Some(Piece { how: Sewn { neck: Nk::Collar, bow: true, buttons: true, cuffs: true, ..s }, hem: waist - 1.0 * k, arm: w * 0.92, ..p(cloth(c.0, c.1, Weave::Silk, Print::Pinstripe)) }), bottom: Some(skirt), shoes: Some(boots(cloth(if which == "pencil" { 0x2A2A30 } else { 0x4A3426 }, 0x50545F, Weave::Leather, Print::None))), under, ..Outfit::default() }
        }
        "coat" => Outfit {
            top: Some(Piece { how: Sewn { neck: Nk::Collar, waistcoat: true, tie: true, buttons: true, cuffs: true, ..s }, hem: waist - 1.0 * k, arm: w * 0.95, ..p(cloth(0xEDE8DC, 0x7A1F33, Weave::Plain, Print::None)) }),
            bottom: Some(Piece { how: Sewn { crease: true, ..s }, top: waist - 4.0 * k, leg: Some(b.j.ankle.y), ..p(cloth(0x2E3038, 0x24262C, Weave::Wool, Print::None)) }),
            coat: Some(Piece { how: Sewn { coat: Some(Coat::Long), buttons: true, tied: Tied::Belt, ..s }, hem: waist, arm: w * 0.97, skirt: Some((knee - 4.0 * k, 0.35)), ..p(cloth(0x6B5138, 0x2E3038, Weave::Wool, Print::None)) }),
            shoes: Some(Piece { how: Sewn { shoe: Some(Shoe::Oxford), ..s }, ..p(cloth(0x3E2E26, 0x2A2220, Weave::Leather, Print::None)) }), socks: Some((cloth(0x2A2C34, 0x2A2C34, Weave::Plain, Print::None), 24.0 * k)), under, ..Outfit::default()
        },
        "hood" => Outfit {
            top: Some(Piece { how: Sewn { kind: Kind::Tee, neck: Nk::Hood, pocket: true, loose: true, zip: true, ..s }, hem: hip + 6.0 * k, arm: w * 0.97, panel: Panel::Sides, trims: vec![Trim::Bag], ..p(cloth(0x2E3038, 0xE97B3C, Weave::Plain, Print::None)) }),
            bottom: Some(Piece { how: Sewn { cargo: true, loose: true, tied: Tied::Belt, ..s }, top: waist - 5.0 * k, leg: Some(b.j.ankle.y + 2.0 * k), ..p(cloth(0x383A44, 0x21E6D1, Weave::Canvas, Print::None)) }),
            shoes: Some(Piece { how: Sewn { shoe: Some(Shoe::Sneaker), ..s }, ..p(cloth(0xE4E6EA, 0xE97B3C, Weave::Canvas, Print::None)) }), socks: Some((cloth(0xE4E6EA, 0x2E3038, Weave::Plain, Print::None), 20.0 * k)), under, ..Outfit::default()
        },
        "biker" => Outfit {
            top: Some(Piece { how: Sewn { kind: Kind::Tee, ..s }, hem: hip + 9.0 * k, arm: w * 0.34, ..p(cloth(0xD8475A, 0xEDE8DC, Weave::Plain, Print::Stripes)) }),
            bottom: Some(Piece { how: Sewn { seams: true, ..s }, top: waist - 5.0 * k, leg: Some(b.j.ankle.y), ..p(cloth(0x35507A, 0x6D8CB0, Weave::Denim, Print::None)) }),
            coat: Some(Piece { how: Sewn { coat: Some(Coat::Biker), zip: false, ..s }, hem: waist - 6.0 * k, arm: w * 0.97, metal: hex(0xB9BCC4), ..p(cloth(0x24262C, 0x3E2E26, Weave::Leather, Print::None)) }),
            shoes: Some(boots(cloth(0x3E2E26, 0x2A2220, Weave::Leather, Print::None))), under, ..Outfit::default()
        },
        "pleat" => Outfit {
            top: Some(Piece { how: Sewn { kind: Kind::Sweater, neck: Nk::Turtle, ..s }, hem: hip + 8.0 * k, arm: w * 0.98, ..p(cloth(0xE9E4DA, 0xC23B3B, Weave::Knit, Print::None)) }),
            bottom: Some(Piece { how: Sewn { fall: Fall::Pleated, ..s }, top: waist - 1.0 * k, skirt: Some((knee + 17.0 * k, 0.75)), ..p(cloth(0x7A1F33, 0xEDE8DC, Weave::Wool, Print::Plaid)) }),
            shoes: Some(Piece { how: Sewn { shoe: Some(Shoe::Loafer), ..s }, ..p(cloth(0x3E2E26, 0x2A2220, Weave::Leather, Print::None)) }), socks: Some((cloth(0x24262C, 0xEDE8DC, Weave::Knit, Print::None), knee + 9.0 * k)), under, ..Outfit::default()
        },
        _ => Outfit { under, ..Outfit::default() },
    };
    let mut sheet = Sheet::new(2048, 10.0);
    let c = Flesh::of(hex(0xFBE3D6));
    let (mut body, mut face) = (Mesh::default(), Mesh::default());
    let f = Fine { k: 1.0 };
    let l = Lines::new(&Skull { masc: male as i32 as f32, ..Skull::default() });
    let seat = Seat { at: Vec3::new(0.0, b.b.chin + CHIN, 0.0), k: 1.0 };
    head(&mut face, &l, &seat, &b.n, f, &Neck { at: &|a, y| b.neck(a, y), ring: b.ring() });
    let e = ear_skin(&mut sheet, c.base, c.rose, c.line);
    ears(&mut body, &l, &seat, &b.n, f, &e, 1.0, 0.0);
    let comb = if male { Comb { fringe: Fringe::Messy, side: 0.0, back: -5.6, full: 0.58, tufts: 5, hair: hex(0x4A3424), ..PLAIN } } else { Comb { fringe: Fringe::Swept, tail: Some(Tail::Low), locks: 7.0, ahoge: true, hair: hex(0xC4622A), ..PLAIN } };
    let mut sw = hair(&mut body, &mut sheet, &l, &seat, &b.n, f, &comb);
    // (a net of its own, as wide as whatever hangs in it is cut)
    let flare = o.bottom.as_ref().and_then(|p| p.skirt).or(o.coat.as_ref().and_then(|p| p.skirt)).or(o.top.as_ref().and_then(|p| p.skirt)).map_or(0.0, |q| q.1);
    let at = |f: f32, y: f32| {
        let (sn, cs) = (f * TAU).sin_cos();
        let (fw, fd, fb) = if y > b.split { let (a, c) = b.deep_at(y); (b.wide_at(y), -a + 0.8 * k, c + b.b.seat * 0.9 * bell((y - b.split - 7.0 * k) / (8.0 * k))) } else { let (w, f, r, m) = b.leg_at(y.max(b.j.knee.y - 2.0 * k)); (m.x + w, f, r) };
        let out = (1.0 + flare * 0.34 * (waist - y).max(0.0) / k * 0.72) * k;
        let d = if cs > 0.0 { fd } else { fb };
        Vec3::new(sn * (fw + out), y, -cs * (d + out))
    };
    let hold = |_: f32, _: f32| Hold::one(b.n.pelvis);
    dress(&mut body, &mut sheet, &b, f, &c, hex(0xF7C9BE), &o, Some(&Net { hold: &hold, at: &at }), &l, &seat, &mut sw);
    println!("{which}: {} and {} faces, {:.0} ms, {} dots down, {} times full, {} swing", body.tris.len(), face.tris.len(), t0.elapsed().as_secs_f32() * 1000.0, sheet.high, sheet.full, sw.len());
    if !args.iter().any(|a| a == "out") { body.lay(&b.spread); }
    let v = |c: Hue| [c.x, c.y, c.z, 1.0];
    bust::save(&args[0], &[body.finish(0.01, sheet.down()), face.finish(0.01, 1.0)], &sheet, &[("skin", v(c.base)), ("deep", v(c.deep)), ("rose", v(c.rose)), ("line", v(c.line)), ("lash", v(hex(0x2E1A16))), ("hair", v(hex(if male { 0x3A281C } else { 0x9A4A1E }))), ("iris_r", v(hex(0x4FA060))), ("iris_l", v(hex(0x4FA060)))]);
}
