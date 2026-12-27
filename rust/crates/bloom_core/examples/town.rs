//! Town plans as pictures: `cargo run --example town seed out.ppm kind` with one panel per culture. The ground is tinted
//! by neighbourhood; a fourth word, `purse`, colours the buildings by wealth instead of by what they are.
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::town::*;
use bloom_core::world::map::Map;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let kind = match a.get(3).map(String::as_str) { Some("village") => Kind::Village, Some("town") => Kind::Town, Some("hamlet") => Kind::Hamlet, Some("works") => Kind::Works, _ => Kind::Capital };
    let m = Map::generate(seed);
    let h = History::write(&m);
    if a.get(3).is_some_and(|k| k == "scan") {
        // every living place there is, and whether its people have beds
        let v: Vec<_> = h.living().filter(|p| p.culture < 9 && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village | Kind::Hamlet)).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| while let Some(s) = v.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let t = plan_town(&m, s, &[(0.9, 0.4), (-0.3, -0.95)]);
                    let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
                    out.lock().unwrap().push((beds as f32 / s.people as f32, format!("{:20} {:?} of {}: {} people, {beds} beds, {} lots", s.name, s.kind, s.culture, s.people, t.lots.len())));
                });
            }
        });
        let mut v = out.into_inner().unwrap();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for q in v.iter().take(24) { println!("{:.2} {}", q.0, q.1) }
        println!("{} places, {} with fewer beds than people", v.len(), v.iter().filter(|q| q.0 < 1.0).count());
        return;
    }
    let side = 520usize;
    let purse = a.get(4).is_some_and(|w| w == "purse");
    let tints: [[u8; 3]; 13] = [[150, 120, 60], [160, 140, 70], [84, 112, 66], [70, 130, 80], [96, 84, 70], [104, 96, 104], [70, 110, 120], [120, 60, 110], [140, 140, 120], [110, 80, 70], [80, 90, 140], [104, 130, 60], [150, 100, 70]];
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
                img[(py + y) * side * 3 + px + x] = match t.tile.at(i) {
                    ROAD => [92, 88, 84],
                    WALK => [150, 142, 130],
                    PLAZA_T => [206, 192, 160],
                    WALL_T => [40, 40, 52],
                    LOT => {
                        let l = t.lots.iter().find(|l| { let (w, d) = l.stand.span(); wx >= l.stand.x && wx < l.stand.x + w && wz >= l.stand.z && wz < l.stand.z + d });
                        use bloom_core::civ::arch::Cat::*;
                        let c = if purse { l.map_or([0, 0, 0], |l| [[92, 70, 60], [140, 104, 72], [186, 158, 104], [222, 206, 150], [250, 236, 180]][l.order.tier.min(4) as usize]) } else { l.map_or([0, 0, 0], |l| match l.arch().cat { Home => [214, 122, 92], Shop => [236, 196, 74], Table => [240, 150, 60], Civic => [86, 130, 214], Faith => [226, 226, 240], Craft => [150, 108, 170], Farm => [146, 182, 84], Works => [120, 140, 150], Play => [230, 96, 160], Mega => [255, 246, 200], Husk => [120, 24, 34] }) };
                        let edge = l.is_some_and(|l| { let (w, d) = l.stand.span(); wx == l.stand.x || wz == l.stand.z || wx == l.stand.x + w - 1 || wz == l.stand.z + d - 1 });
                        if edge { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c }
                    }
                    _ => if t.wet.at(i) { [62, 104, 150] } else if let Some(w) = t.ward_ix(wx, wz) { let c = tints[t.wards[w].kind as usize]; let k = if w % 2 == 0 { 0 } else { 9 }; [c[0] + k, c[1] + k, c[2] + k] } else { [84, 112, 66] },
                };
            }
        }
        let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
        println!("{:18} {:4} people {:4} lots {:4} beds {:4} streets", s.name, s.people, t.lots.len(), beds, t.streets.len());
        let own: Vec<&str> = t.lots.iter().filter(|l| l.arch().own.is_some()).map(|l| l.arch().name).collect();
        println!("      their own: {}", own.join(", "));
        for w in &t.wards {
            let here = t.lots.iter().filter(|l| t.ward_at(l.stand.x + l.stand.w / 2, l.stand.z + l.stand.d / 2).is_some_and(|q| q == w)).count();
            println!("      {:26} {:22} {:9} purse {:.1} look {} {:3} lots", w.name, w.quarter, format!("{:?}", w.kind), w.tier, w.look, here);
        }
    }
    let mut b = format!("P6\n{} {}\n255\n", side * 3, side * 3).into_bytes();
    b.extend(img.iter().flatten());
    std::fs::write(a.get(2).map(String::as_str).unwrap_or("town.ppm"), b).unwrap();
}
