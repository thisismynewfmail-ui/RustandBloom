//! What a place is made of where androids are taken apart: steel cast in the shape of bone, black rubber with rings to it, brick that
//! has stood over a fire for sixty years, and whatever is left of shells that have been through something.
//!
//! Whoever made the moulds had seen the originals. Where the Husbandry has flesh there is oil here, and where it has bone there is
//! cast steel, with the same cracks in the same places.

use super::*;

/// A colour that shines by itself.
fn lit(c: u32) -> [u8; 4] {
    hx(c).a(GLOW)
}
/// Oil that has run down over it, for years: how dark it is there, 0..1. From every joint, and never the whole way.
fn weep(p: &P, x: i32, y: i32, k: i64) -> f32 {
    let mut v = 0.0f32;
    for i in 0..5 {
        let (at, from, long) = ((p.h(i, 0, k) * 32.0) as i32, (p.h(i, 1, k) * 32.0) as i32, 9.0 + p.h(i, 2, k) * 17.0);
        let sway = ((y as f32 * 0.35 + i as f32).sin() * 0.8).round() as i32;
        let d = wrap(x - at + sway + 16) - 16;
        let l = wrap(y - from) as f32;
        if l < long && d.abs() <= (p.h(i, 3, k) < 0.4) as i32 {
            v = v.max((1.0 - l / long).powf(0.6) * 0.85);
        }
    }
    v
}
/// Which of a few colours a piece has, by its number.
fn of(p: &P, id: i32, k: i64, c: &[u32]) -> Rgb {
    hx(c[(p.h(id, 3, k) * c.len() as f32) as usize % c.len()])
}

pub(super) static LIST: &[(&str, Paint)] = &[
    // ---- steel, cast the way something else was grown
    ("cast_bone", |p| {
        let r = tones(hx(0xA29C90), 0.92);
        p.paint(|p, x, y| r.at(3 + p.fleck(x, y, 3, 0.20) + p.patch(x, y, 3, 5, 0.30).min(0)));
        p.run(9, Way { n: 3, long: 19, wide: 0.30, bend: 0.40, fork: 0.10, lean: Some((1.2, 0.2)) }, |_, _, _, c, d| if d > 0.25 { c.scale(0.44) } else { c });
        // pits where the sand stuck to it, and oil out of the cracks
        p.over(|p, x, y, c| {
            let pit = |x: i32, y: i32| p.h(wrap(x), wrap(y), 5) < 0.022;
            if pit(x, y) { return c.scale(0.40) }
            if pit(x, y - 1) { return c.shift(0.07, 1.0, 0.0) }
            c.mix(hx(0x241C18), weep(p, x, y, 40) * 0.62)
        });
    }),
    ("cast_black", |p| {
        let r = tones(hx(0x3C3E46), 1.10);
        p.paint(|p, x, y| r.at((3 + p.fleck(x, y, 3, 0.18) + p.patch(x, y, 3, 5, 0.26)).max(1)));
        p.run(9, Way { n: 3, long: 19, wide: 0.30, bend: 0.40, fork: 0.10, lean: Some((1.2, 0.2)) }, |_, _, _, c, d| if d > 0.25 { hx(0x0E0E12) } else { c });
        p.over(|p, x, y, c| if p.h(x, y, 5) < 0.02 { hx(0x101014) } else { c.mix(hx(0x5A2A1A), weep(p, x, y, 41) * 0.42) });
    }),
    // as it comes out of the sand, and nobody has touched it since
    ("cast_iron", |p| {
        let r = tones(hx(0x544A44), 1.05);
        p.paint(|p, x, y| r.at(3 + p.fleck(x, y, 3, 0.30) + p.patch(x, y, 7, 5, 0.44)));
        p.over(|p, x, y, c| { let v = p.n(x, y, 5, 9); if v > 0.60 { c.mix(hx(0x8A4A26), ((v - 0.60) * 3.4).min(0.72)) } else if p.h(x, y, 6) < 0.05 { c.scale(0.55) } else { c } });
    }),
    // steel that has been hot too often: straw, purple, blue, and grey again
    ("blued", |p| {
        let ramp = [0x6A6E78u32, 0xB89A56, 0x9A5A48, 0x6A4672, 0x3E5A92, 0x6A8AA8, 0x7A7E88];
        p.paint(|p, x, y| {
            let v = (p.n(x, y, 2, 5) * 0.75 + p.n(x, y, 5, 6) * 0.25) * 1.15 * (ramp.len() - 1) as f32;
            let i = (v as usize).min(ramp.len() - 2);
            let c = hx(ramp[i]).mix(hx(ramp[i + 1]), (((v - i as f32) * 4.0).floor() / 4.0).clamp(0.0, 1.0));
            c.scale(0.86 + 0.10 * p.stroke(x, y, 4, 0.30) as f32)
        });
    }),
    // a plate of the floor there, trodden, and burnt in rings where something was set down
    ("scorched", |p| {
        p.metal(hx(0x5A5450), true, 32);
        p.over(|p, x, y, c| {
            let mut k = 0.0f32;
            for i in 0..3 {
                let (cx, cy, r) = (p.h(i, 1, 6) * 32.0, p.h(i, 2, 6) * 32.0, 5.0 + p.h(i, 3, 6) * 5.0);
                let (dx, dy) = ((wrap((x as f32 - cx) as i32 + 16) - 16) as f32, (wrap((y as f32 - cy) as i32 + 16) - 16) as f32);
                k = k.max(1.0 - ((dx.hypot(dy) - r).abs() / 2.2)).max(0.35 * (1.0 - dx.hypot(dy) / r));
            }
            let c = c.mix(hx(0x1A1412), k.clamp(0.0, 1.0) * 0.78);
            if p.h(x, y, 8) < 0.02 { hx(0xA85A2A) } else { c }
        });
    }),
    // ---- what runs from one thing to another
    ("cable_black", |p| p.sinew(hx(0x43454E))),
    ("cable_red", |p| p.sinew(hx(0x6E3A34))),
    ("windpipe", |p| {
        // rings, close together, black, and one long light down all of them
        let r = tones(hx(0x41434B), 1.35);
        p.paint(|p, x, y| {
            let l = y % 4;
            let t = [4, 5, 2, 0][l as usize] + match x % 16 { 4 => 1, 5 => 1, 11..=14 => -1, _ => 0 } + if l < 2 { p.fleck(x, y, 3, 0.10).min(0) } else { 0 };
            r.at(t.clamp(0, 6))
        });
    }),
    ("vertebrae", |p| p.spine(hx(0xA8A49C), hx(0x3A2A28))),
    ("ribbed", |p| p.ribs(hx(0x6E6C6A), hx(0x1E1614), 8, false)),
    // ---- fire, and what has been in it
    ("melt", |p| {
        // white where it moves, orange where it has thought of setting
        p.each(|p, x, y| {
            let v = p.n(x + (p.n(x, y, 3, 8) * 9.0) as i32, y, 4, 5) * 0.7 + p.n(x, y, 9, 6) * 0.3;
            lit(if v > 0.64 { 0xD8501A } else if v > 0.56 { 0xF07A1E } else if v > 0.46 { 0xFFA83A } else if v > 0.34 { 0xFFD064 } else { 0xFFF2B8 })
        });
    }),
    ("red_hot", |p| {
        // it holds its shape, and scale comes off it
        p.each(|p, x, y| {
            let (e, id, ..) = p.cell(x, y, 5, 0.4);
            if e < 0.07 { return lit(0xFFC04A) }
            if id > 0.86 { return hx(if e < 0.16 { 0x5A2014 } else { 0x3A1A14 }).a(255) }
            lit(if e < 0.16 { 0xF88A28 } else if id > 0.45 { 0xD84E18 } else { 0xE8661C })
        });
    }),
    ("slag", |p| {
        // a black skin, and under it it is still going on
        let r = tones(hx(0x37302E), 1.20);
        p.each(|p, x, y| {
            let (e, id, ox, oy) = p.cell(x, y, 5, 0.1);
            let hot = p.n(x, y, 2, 7);
            if e < 0.075 && hot > 0.40 { return lit(if e < 0.03 { 0xFFC24A } else { 0xF06A1A }) }
            if e < 0.14 && hot > 0.44 { return hx(0x8A2A10).a(255) }
            r.at((3 - ((ox + oy) * 5.0) as i32 + p.fleck(x, y, 3, 0.3) - (id > 0.7) as i32).clamp(0, 6)).a(255)
        });
    }),
    ("clinker", |p| {
        let r = tones(hx(0x3E3836), 1.25);
        p.clods(&r, hx(0x151110), 6, 0.1, 0.10);
        p.over(|p, x, y, c| if p.h(x, y, 5) < 0.03 { hx(0x8A5A34) } else if p.n(x, y, 4, 6) > 0.66 { c.mix(hx(0x74503C), 0.5) } else { c });
    }),
    // ---- walls
    ("soot_brick", |p| {
        p.bond(hx(0x6E4032), hx(0x2C2624), 0.62);
        p.over(|p, x, y, c| {
            let v = (p.n(x, y, 3, 6) * 0.8 + p.n(x, y, 8, 7) * 0.2 - 0.34).max(0.0) * 1.5;
            c.mix(hx(0x16120F), (v + weep(p, x, y, 42) * 0.5).min(0.80))
        });
    }),
    ("fire_brick", |p| {
        p.bond(hx(0xB08A5E), hx(0x4A3A2C), 0.45);
        // glazed, where it was hottest
        p.over(|p, x, y, c| { let v = p.n(x, y, 3, 6); if v > 0.60 { c.mix(hx(0x2A1E18), 0.72) } else if v > 0.52 { c.mix(hx(0x6A3420), 0.5) } else { c } });
    }),
    ("wash_tile", |p| {
        p.tiles(hx(0xC4C8BE), hx(0x4E4A40), 8, 0.6, true);
        p.over(|p, x, y, c| {
            let v = weep(p, x, y, 43).max((p.n(x, y, 4, 6) - 0.60).max(0.0) * 2.0);
            let c = c.mix(hx(0x4A3622), v.min(0.75));
            if p.h(x / 8, y / 8, 9) < 0.10 { c.scale(0.42) } else { c }
        });
    }),
    // a white face behind glass, with figures round it and the last quarter of them red; the needle is somebody else's business
    ("gauge_face", |p| {
        p.each(|_, x, y| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let d = dx.hypot(dy);
            // (from seven o'clock round to five)
            let a = dx.atan2(-dy) / std::f32::consts::PI * 180.0;
            let c = if d > 15.6 { hx(0x2A2622) } else if d > 13.8 { if dx + dy < 0.0 { hx(0xD8B060) } else { hx(0x8A6830) } } else if a.abs() < 140.0 && d > 9.6 && ((a + 140.0) / 28.0).fract() < if ((a + 140.0) / 28.0) as i32 % 5 == 0 { 0.26 } else { 0.14 } { hx(0x241E1C) }
                else if (78.0..140.0).contains(&a) && (11.6..13.2).contains(&d) { hx(0xB83028) } else if d < 2.0 { hx(0x3A3230) } else if dy > 5.0 && dy < 8.0 && dx.abs() < 4.0 { hx(0x8A8070) } else { hx(0xEAE2CC).scale(if d > 12.6 { 0.86 } else { 1.0 }) };
            c.a(255)
        });
    }),
    // faces, or what is pressed out of the same mould: a wall of them
    ("masks", |p| p.choir(hx(0x6A6C74))),
    // ---- what is left
    ("shreds", |p| {
        // shell, in all the colours it is sold in, and the wire out of it
        let ids = p.strewn(6, 0.35, 0.10);
        p.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 { return hx(if p.h(x, y, 5) < 0.18 { 0xB8743A } else { 0x17141A }) }
            let c = of(p, id, 4, &[0xE8DCC0, 0xD6D2CC, 0x9AA2AC, 0xE8E4DC, 0x5A6A8A, 0xC88A7A, 0x6A6E76, 0xB8A070, 0x7AA09A, 0x3E424C]);
            c.scale(match ids.edge(x, y, 1) { 1 => 1.12, -1 => 0.62, _ => 0.90 } * (1.0 - 0.34 * p.h(id, 6, 6)))
        });
        p.run(5, Way { n: 5, long: 20, wide: 0.25, bend: 0.8, fork: 0.0, lean: None }, |p, x, _, c, d| if d > 0.25 { of(p, x / 16, 7, &[0xC87A3A, 0xA8322A, 0x2A2A30]) } else { c });
    }),
    ("crushed", |p| {
        // pressed until no more air would come out: sheets lying in sheets
        let ids = p.pieces(|p, x, y| {
            let yy = y as f32 + ((x as f32 / 32.0 * std::f32::consts::TAU).sin() * 2.3 + (x as f32 / 32.0 * std::f32::consts::TAU * 2.0 + 1.0).sin() * 1.4);
            let row = (yy / 5.4).floor() as i32;
            let l = wrap(x + (p.h(wrap(row * 5) / 5, 0, 3) * 32.0) as i32);
            if yy.rem_euclid(5.4) < 1.0 { -1 } else { wrap(row * 5) * 4 + (l > 12) as i32 + (l > 22) as i32 }
        });
        p.paint(|p, x, y| {
            let id = ids.at(x, y);
            if id < 0 { return hx(if p.h(x / 2, y, 6) < 0.13 { 0xB06A34 } else { 0x1A171C }) }
            let c = of(p, id, 4, &[0xD8CCB2, 0xB4B0AA, 0x7E868E, 0xCFCBC4, 0x54607A, 0xA8746A, 0x60646C, 0xD8CCB2]);
            c.scale(match ids.edge(x, y, 1) { 1 => 1.14, -1 => 0.60, _ => 0.88 } + 0.06 * p.fleck(x, y, 3, 0.3) as f32)
        });
        p.run(6, Way { n: 3, long: 12, wide: 0.3, bend: 0.5, fork: 0.1, lean: None }, |_, _, _, c, d| if d > 0.3 { c.scale(0.45) } else { c });
    }),
    ("nest", |p| {
        // a drum of wire that has come out of a hundred people
        p.paint(|p, x, y| if p.h(x, y, 5) < 0.2 { hx(0x1E1A1E) } else { hx(0x121014) });
        for (i, c) in [0x6A6E78u32, 0xA8322A, 0xC87A3A, 0x3A5A9A, 0xD8A83A, 0x8A8E96, 0xC87A3A].into_iter().enumerate() {
            p.run(50 + i as u64, Way { n: 3, long: 34, wide: 0.45, bend: 0.42, fork: 0.0, lean: None }, move |p, x, y, was, d| if d > 0.45 { hx(c).scale(0.95 + 0.2 * (p.h(x, y, 9) - 0.5)) } else if d > 0.2 { was.scale(0.6) } else { was });
        }
    }),
    // ---- what it looks with, and what one reads off it
    ("lens", |p| {
        p.metal(hx(0x34363C), false, 32);
        p.over(|_, x, y, c| {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
            let (d, up) = (dx.hypot(dy), dx + dy < 0.0);
            if d > 14.5 { return c }
            if d > 12.4 { return hx(if up { 0xB8A070 } else { 0x5A4A30 }) }
            if d > 11.0 { return hx(0x0C0C10) }
            if (dx + 4.0).hypot(dy + 4.5) < 2.0 { return hx(0xE8F4FF) }
            if (dx - 3.5).hypot(dy - 4.0) < 1.1 { return hx(0x6A8AB8) }
            let ring = (d * 1.1) as i32 % 3 == 0;
            hx(if d < 2.6 { 0x050508 } else if ring { 0x2A3450 } else if up { 0x141A2A } else { 0x1E2840 })
        });
    }),
    ("board", |p| {
        // switches in rows, somebody's writing over each, and most of the lamps red
        p.metal(hx(0x4A4E46), true, 32);
        let s = p.c.clone();
        p.each(|p, x, y| {
            let (cx, cy) = ((x - 4) / 6, (y - 5) / 8);
            let (lx, ly) = ((x - 4) % 6, (y - 5) % 8);
            if !(0..4).contains(&cx) || !(0..3).contains(&cy) || x < 4 || y < 5 { return s.get(x, y) }
            let k = p.h(cx, cy, 5);
            match (lx, ly) {
                (1..=3, 0) if p.h(x, cy, 6) < 0.8 => hx(0xC8C4B0).a(255),
                (2, 2) => if k < 0.5 { lit(0xFF3A20) } else if k < 0.74 { lit(0xFFB030) } else { hx(0x3A1A14).a(255) },
                (1..=3, 4..=6) => hx(if lx == 2 { if (ly == 4) == (k < 0.6) { 0xD8D4C8 } else { 0x8A8880 } } else { 0x16161A }).a(255),
                _ => s.get(x, y),
            }
        });
    }),
    // whoever works there keeps count. Nobody asked them to
    ("tally", |p| {
        p.paint(|p, x, y| { let r = tones(hx(0x3C3C42), 0.8); r.at((3 + p.fleck(x, y, 3, 0.16) + p.patch(x, y, 4, 5, 0.3)).max(1)) });
        p.over(|p, x, y, c| {
            let (row, ly) = (y / 8, y % 8);
            let (n, lx) = (x / 11, x % 11);
            if !(1..=6).contains(&ly) || row == 3 && n > 0 { return c }
            let lean = (p.h(n, row, 7) * 2.0) as i32;
            let on = lx < 9 && lx % 2 == 0 && lx > 0 && p.h(x, y, 8) > 0.12 || (lx - (1 + ly * 9 / 7 + lean - 1)).abs() < 1 && lx < 10;
            if on { hx(0xC8C6BC).scale(0.8 + 0.2 * p.h(x, y, 9)) } else { c }
        });
    }),
    // ---- a fence of it, a net, a curtain
    ("link", |p| {
        let r = tones(hx(0x8A8E92), 1.2);
        p.each(|_, x, y| {
            let (a, b) = (wrap(x + y) % 8, wrap(x - y) % 8);
            if a == 0 { r.at(5).a(255) } else if b == 0 { r.at(3).a(255) } else if a == 1 && b > 1 { r.at(1).a(255) } else { [0; 4] }
        });
    }),
    ("strips", |p| {
        // rubber, hung in a doorway; what has been pushed through it has left something on it
        let r = tones(hx(0x5A5248), 1.0);
        p.each(|p, x, y| {
            let (k, l) = (x / 8, x % 8);
            if l == 7 { return [0; 4] }
            let c = r.at((3 + (l == 1) as i32 - (l == 6) as i32 * 2 + p.fleck(y, x, 3, 0.14)).max(1)).mix(hx(0x1E1612), weep(p, x, y, 44 + k as i64) * 0.7);
            c.a(255)
        });
    }),
    ("apron", |p| {
        p.weave(2);
        p.over(|p, x, y, c| {
            let c = Rgb((c.0 as f32 * 0.50) as u8, (c.1 as f32 * 0.44) as u8, (c.2 as f32 * 0.36) as u8);
            // wiped on, with both hands, always in the same two places
            let v = p.n(x, y, 7, 6) * 0.55 + p.n(x, y, 3, 7) * 0.45 + 0.10 * ((y - 16) as f32 / 9.0).cos();
            let c = c.mix(hx(0x1A1410), ((v - 0.52) * 5.0).clamp(0.0, 0.8));
            c.mix(hx(0x2A1C14), weep(p, x, y, 45) * 0.6)
        });
    }),
];
