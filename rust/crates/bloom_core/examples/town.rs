//! Town plans as pictures: `cargo run --example town seed out.ppm kind` with one panel per culture.
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::town::*;
use bloom_core::world::map::Map;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let kind = match a.get(3).map(String::as_str) { Some("village") => Kind::Village, Some("town") => Kind::Town, Some("hamlet") => Kind::Hamlet, Some("works") => Kind::Works, _ => Kind::Capital };
    let m = Map::generate(seed);
    let h = History::write(&m);
    let side = 520usize;
    let mut img = vec![[24u8, 26, 28]; side * 3 * side * 3];
    let list: Vec<_> = (0..9u8).filter_map(|c| h.living().find(|p| p.kind == kind && p.culture == c)).collect();
    for (k, s) in list.iter().enumerate() {
        let t = plan_town(&m, s, &[(0.9, 0.4), (-0.3, -0.95)]);
        let (px, py) = (k % 3 * side, k / 3 * side);
        let f = t.n as f32 / side as f32;
        for y in 0..side {
            for x in 0..side {
                let i = ((y as f32 * f) as i32 * t.n + (x as f32 * f) as i32) as usize;
                let (wx, wz) = (t.x0 + (x as f32 * f) as i32, t.z0 + (y as f32 * f) as i32);
                img[(py + y) * side * 3 + px + x] = match t.tile[i] {
                    ROAD => [92, 88, 84],
                    WALK => [150, 142, 130],
                    PLAZA_T => [206, 192, 160],
                    WALL_T => [40, 40, 52],
                    LOT => {
                        let l = t.lots.iter().find(|l| { let (w, d) = l.stand.span(); wx >= l.stand.x && wx < l.stand.x + w && wz >= l.stand.z && wz < l.stand.z + d });
                        use bloom_core::civ::arch::Cat::*;
                        let c = l.map_or([0, 0, 0], |l| match l.arch().cat { Home => [214, 122, 92], Shop => [236, 196, 74], Table => [240, 150, 60], Civic => [86, 130, 214], Faith => [226, 226, 240], Craft => [150, 108, 170], Farm => [146, 182, 84], Works => [120, 140, 150], Play => [230, 96, 160], Mega => [255, 246, 200], Husk => [120, 24, 34] });
                        let edge = l.is_some_and(|l| { let (w, d) = l.stand.span(); wx == l.stand.x || wz == l.stand.z || wx == l.stand.x + w - 1 || wz == l.stand.z + d - 1 });
                        if edge { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c }
                    }
                    _ => if t.wet[i] { [62, 104, 150] } else { [84, 112, 66] },
                };
            }
        }
        let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
        println!("{:18} {:4} people {:4} lots {:4} beds", s.name, s.people, t.lots.len(), beds);
    }
    let mut b = format!("P6\n{} {}\n255\n", side * 3, side * 3).into_bytes();
    b.extend(img.iter().flatten());
    std::fs::write(a.get(2).map(String::as_str).unwrap_or("town.ppm"), b).unwrap();
}
