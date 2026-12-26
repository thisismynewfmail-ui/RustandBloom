//! Furniture and goods on one sheet, or their sizes in a list.
//! `cargo run --example goods -- sheet.ppm [people] [class] [word|first-last|new|list:name,name|forms:name,name] [cell] [columns] [fill] [turn]`
//! `cargo run --example goods -- sizes`
//! `cargo run --example goods -- same`: those that look no different when they are in use
//!
//! `list:` shows the things named, `forms:` each of them as every class has it, a class to a column.
use bloom_core::world::props::{self, COUNT_P, DEFS};
use bloom_core::world::things;
use glam::Vec3;

/// How big it really is, over everybody who has one.
fn real(k: usize) -> ([f32; 3], [f32; 6]) {
    let d = &DEFS[k];
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for c in (0..10u8).filter(|c| d.who >> c & 1 == 1) {
        for t in d.tier.0..=d.tier.1 {
            for q in props::posed(k as u16, c, t, 7, 1.0) {
                for p in q.p {
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
        }
    }
    ([lo.x.abs().max(hi.x) * 2.0, hi.y, lo.z.abs().max(hi.z) * 2.0], [lo.x, lo.y, lo.z, hi.x, hi.y, hi.z])
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).is_none_or(|w| w == "sizes") {
        for (k, d) in DEFS.iter().enumerate() {
            let (s, b) = real(k);
            println!("{k}\t{}\t{:?}\t{:.1} {:.1} {:.1}\t{:.1?}\t{}", d.name, d.size, s[0], s[1], s[2], b, props::model(k as u16, d.who.trailing_zeros() as u8, d.tier.0, 7, 1.0).len());
        }
        return;
    }
    if a[1] == "same" {
        for (k, d) in DEFS.iter().enumerate() {
            let look = |t: u8, f: f32| props::posed(k as u16, d.who.trailing_zeros() as u8, t, 7, f).iter().map(|q| (q.p.map(|p| (p * 20.0).as_ivec3()), q.layer, q.flags, q.tint)).collect::<Vec<_>>();
            if (d.tier.0..=d.tier.1).any(|t| look(t, 1.0) == look(t, 0.3)) {
                println!("{k}\t{}\t{:?}\t{}", d.name, d.what, props::lively(k as u16) as u8);
            }
        }
        return;
    }
    let n = |i: usize, v: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(v);
    let (culture, tier) = (n(2, 0.0) as u8, n(3, 2.0) as u8);
    let which = a.get(4).map_or("fits", |s| s.as_str());
    let (cell, cols, fill, turn) = (n(5, 150.0) as i32, n(6, 10.0) as i32, n(7, 1.0), n(8, 0.55));
    let forms: Vec<(u16, u8)> = which.strip_prefix("forms:").map_or(vec![], |v| v.split(',').filter_map(props::kind).flat_map(|k| (0..5).map(move |t| (k, t))).collect());
    let named = |v: &str| v.split(',').filter_map(props::kind).map(|k| (k, tier)).collect::<Vec<_>>();
    let some: Vec<(u16, u8)> = if !forms.is_empty() { forms } else if let Some(v) = which.strip_prefix("list:") { named(v) } else { (0..COUNT_P as u16)
        .filter(|k| {
            let d = &DEFS[*k as usize];
            match which {
                "fits" => props::fits(*k, culture, tier),
                "new" => *k >= props::p::RAG_HEAP && props::fits(*k, culture, tier),
                w if w.contains('-') => {
                    let (x, y) = w.split_once('-').expect("two numbers");
                    (x.parse().unwrap_or(0)..=y.parse().unwrap_or(u16::MAX)).contains(k)
                }
                w => props::fits(*k, culture, tier) && (d.tags.contains(&w) || d.name == w),
            }
        })
        .map(|k| (k, tier))
        .collect() };
    let rows = (some.len() as i32 + cols - 1) / cols;
    let tall = cell + 14;
    let (w, h) = (cols * cell, rows * tall);
    let mut px = vec![[78u8, 74, 82]; (w * h) as usize];
    let mut names = String::new();
    for (i, (k, tier)) in some.iter().enumerate() {
        let d = &DEFS[*k as usize];
        // shown to whoever has it, when a run of numbers was asked for
        let c = if d.who >> culture & 1 == 1 { culture } else { d.who.trailing_zeros() as u8 };
        let t = (*tier).clamp(d.tier.0, d.tier.1);
        let pic = things::portrait(&props::posed(*k, c, t, 7 + i as u32, fill), cell - 8, std::f32::consts::PI + turn, 0.42);
        let (ox, oy) = ((i as i32 % cols) * cell + 4, (i as i32 / cols) * tall + 4);
        for y in 0..cell - 8 {
            for x in 0..cell - 8 {
                let p = pic.get(x, y);
                let q = &mut px[((oy + y) * w + ox + x) as usize];
                for j in 0..3 {
                    q[j] = (q[j] as u32 * (255 - p[3] as u32) / 255 + p[j] as u32 * p[3] as u32 / 255) as u8;
                }
            }
        }
        names += &format!("{}\t{}\t{k} {} t{t}\n", ox, oy + cell - 6, d.name);
    }
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend(px.iter().flatten());
    std::fs::write(&a[1], out).expect("written");
    std::fs::write(format!("{}.txt", a[1]), names).expect("written");
}
