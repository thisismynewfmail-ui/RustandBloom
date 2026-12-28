//! Every stuff there is, on one sheet: how it looks from the side, from above, on something small. `sheet out.png [scale]`
use bloom_mill::draw::Picture;
use bloom_mill::paint::{Facing, Tile};
use bloom_mill::stuff;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let k = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(3);
    let cols = 7;
    let (cw, ch) = (74 * k + 6, 62 * k + 6);
    let n = stuff::ALL.len() as i32;
    let mut out = Picture::new(cols * cw, (n + cols - 1) / cols * ch, [26, 24, 26, 255]);
    for (i, (name, m)) in stuff::ALL.iter().enumerate() {
        let (x, y) = (i as i32 % cols * cw + 3, i as i32 / cols * ch + 3);
        let mut lay = |t: &Tile, x: i32, y: i32| {
            for v in 0..t.h * k { for u in 0..t.w * k { let p = t.get(u / k, v / k); if p[3] > 0 { let i = ((y + v) * out.w + x + u) as usize; if x + u < out.w && y + v < out.h { out.px[i] = [p[0], p[1], p[2], 255]; } } } }
        };
        lay(&Tile::of(*m, 50, 50, Facing::Side, 11 + i as u64), x, y);
        lay(&Tile::of(*m, 20, 20, Facing::Top, 12 + i as u64), x + 52 * k, y);
        lay(&Tile::of(*m, 20, 8, Facing::Side, 13 + i as u64), x + 52 * k, y + 22 * k);
        lay(&Tile::of(*m, 20, 14, Facing::Under, 14 + i as u64), x + 52 * k, y + 32 * k);
        out.note(x + 2, y + 52 * k, name, 2);
    }
    std::fs::write(&a[1], out.png()).unwrap();
}
