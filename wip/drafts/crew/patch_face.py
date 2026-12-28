p='tree/rust/crates/bloom_core/src/droid/knackers.rs'
s=open(p).read()
a=s.index("/// The face does what a face does: it has been wired up to it.")
b=s.index("// ================================================================ the remnant: it helps them into it")
new='''/// Somebody's face, down to the end of the nose; under that it has a jaw of its own. One of the eyes has been knocked out of the china, and out of the hole
/// looks what it looks with. The other is a doll's: it is half shut, and it follows nobody.
pub fn knacker_face(m: &Mask, st: &FaceState) -> Canvas {
    let l = look(m, st);
    let own = (hash01(m.head.seed as u64, &[0xE7E, 1]) < 0.5) as usize;
    let away = if own == 0 { 0.55 } else { -0.55 };
    let worn = FaceState { smile: 0.6, open: 0.0, teeth: 0.0, blush: 0.0, tears: 0.0, tired: 0.0, squint: [0.0; 2], furrow: [-0.35; 2], gaze: [[away, -0.35]; 2], lid: [0.66 - 0.2 * l.pain; 2], ..*st };
    let mut c = face_from(m, &worn);
    for i in 0..2usize {
        let cx = if i == 0 { 13.5f32 } else { 38.5 };
        for y in 9..42 {
            for x in 0..FACE {
                let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - 26.0);
                if i != own {
                    // (the colour has gone out of it, as it does)
                    if visage::oval(px, py, 9.5, 10.0, 2.6) < 1.12 {
                        let q = c.rgb(x, y);
                        let g = (q.0 as f32 * 0.35 + q.1 as f32 * 0.5 + q.2 as f32 * 0.15) as u8;
                        c.set(x, y, q.mix(Rgb(g, g, g), 0.78).mix(Rgb::hex(0x8C877C), 0.18).scale(0.86));
                    }
                    continue;
                }
                let turn = ((py.atan2(px) + 3.2) * 2.4) as i64;
                let d = visage::oval(px, py, 9.0, 9.6, 2.0) + 0.30 * (m.h(turn, 731) - 0.5);
                if d >= 1.0 {
                    // the edge of the china, as thick as it is
                    if d < 1.13 { c.set(x, y, Rgb::hex(if py > 0.0 { 0xF1EBE0 } else { 0x8F877B })) }
                    continue;
                }
                c.set(x, y, Rgb::hex(0x0B0909));
                let (gx, gy) = (px - l.gaze[0] * 2.6, py + l.gaze[1] * 2.4);
                let far = gx.hypot(gy);
                let r = 3.1 + 1.0 * l.fear - 0.7 * l.slant[i].max(0.0);
                let lid = l.lid[i].min(1.2);
                if far < 6.6 && far >= 5.2 { c.set(x, y, Rgb::hex(if gy < -2.0 { 0x7C766C } else if (gy.atan2(gx) * 3.0) as i32 % 2 == 0 { 0x3E3833 } else { 0x57504A })) }
                if far < 5.2 { c.set(x, y, Rgb::hex(0x1C0F0A)) }
                // (a shutter comes down over it, from above and from below)
                if far < 5.2 && gy.abs() > 5.2 * lid { c.set(x, y, Rgb::hex(0x4A443E)); continue }
                if far < r { light(&mut c, x, y, Rgb::hex(if far < r * 0.42 { 0xFFF0C4 } else { 0xFF7A1C }), Rgb::hex(0x3A1608), l.power * if far < r * 0.42 { 1.0 } else { 0.86 }) }
                else if far < 5.2 && l.power > 0.0 { c.over(x, y, Rgb::hex(0x9A3E10), 0.55 * l.power * (1.0 - (far - r) / (5.4 - r))) }
            }
        }
        if i == own {
            // it went off like a plate does
            for (k, (dx, dy)) in [(-11.0f32, -13.0f32), (9.0, -17.0), (12.0, 7.0), (-9.0, 13.0)].into_iter().enumerate() { visage::crack(&mut c, m, (cx + dx * 0.72, 26.0 + dy * 0.62), (cx + dx * 1.35, 26.0 + dy * 1.4), 740 + k as i64 * 7, 1.0) }
        }
    }
    // it is not hers any more: grey at the edges, and hair-fine cracks from every wire
    for (i, (p, q)) in [((3.0f32, 5.0f32), (17.0f32, 15.0f32)), ((49.0, 5.0), (36.0, 13.0)), ((2.0, 36.0), (9.0, 39.0)), ((50.0, 33.0), (43.0, 38.0))].into_iter().enumerate() { visage::crack(&mut c, m, p, q, 700 + i as i64 * 11, 0.8) }
    for y in 0..42 { for x in 0..FACE { let d = x.min(51 - x).min(y); if d < 6 { c.over(x, y, Rgb::hex(0x4A443E), 0.55 - 0.09 * d as f32) } } }
    // and under it, a row of steel
    for y in 42..FACE {
        for x in 0..FACE {
            let u = (x as f32 + 0.5 - 26.0) / 22.0;
            let gap = 0.5 + 3.4 * l.open + if l.teeth > 0.45 { 0.6 } else { 0.0 };
            let v = y as f32 + 0.5 - 47.0 + l.smile * 1.6 * u.abs().powf(1.6);
            let tooth = (x + (v > 0.0) as i32 * 2).rem_euclid(5);
            let col = if v.abs() < gap { Rgb::hex(0x0C0A0A) } else if tooth == 0 { Rgb::hex(0x24201E) } else { Rgb::hex(0x9A948A).scale(if tooth == 1 { 1.15 } else { 0.86 - 0.05 * (v.abs() - gap) }) };
            c.set(x, y, col);
            // (there is something burning, further in)
            if v.abs() < gap - 0.6 && l.power > 0.0 { light(&mut c, x, y, Rgb::hex(0xFF8A2C), Rgb::hex(0x0C0A0A), l.power * (0.38 + 0.4 * l.open)) }
        }
    }
    visage::wear(&mut c, m, st, false);
    c
}

'''
s=s[:a]+new+s[b:]
open(p,'w').write(s)
