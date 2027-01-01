//! Town plans as pictures: `cargo run --example town seed out.ppm kind` with one panel per people. Roads, squares, gardens and water are
//! drawn as what they are, and houses by what they are for; a fourth word colours them otherwise: `purse` by wealth, `ward` by neighbourhood,
//! `high` by how many storeys there are. `WHO=2,3` shows only those peoples, `NTH=1` the second such place each of them has, `SIDE=900` the
//! size of a panel, `PLANS=0` towns as they used to be laid out. `kind` may also be `scan`: every place there is, and whether its people have beds.
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::town::*;
use bloom_core::world::genesis::Genesis;
use bloom_core::world::map::Map;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let var = |n: &str| std::env::var(n).ok();
    let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let word = a.get(3).map(String::as_str).unwrap_or("capital");
    let kind = match word { "village" => Kind::Village, "town" => Kind::Town, "hamlet" => Kind::Hamlet, "works" => Kind::Works, _ => Kind::Capital };
    let mut g = Genesis::default();
    if let Some(p) = var("PLANS").and_then(|p| p.parse().ok()) { g.plans = p; }
    if let Some(s) = var("SIZE").and_then(|p| p.parse().ok()) { g.size = s; }
    let m = Map::of(seed, 3, Some(&g));
    let h = History::write(&m);
    let ways = [(0.9, 0.4), (-0.3, -0.95), (-0.8, 0.6)];
    if word == "scan" {
        let v: Vec<_> = h.living().filter(|p| p.culture < 9 && matches!(p.kind, Kind::Capital | Kind::Town | Kind::Village | Kind::Hamlet)).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| while let Some(s) = v.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let was = std::time::Instant::now();
                    let t = plan_town(&m, s, &ways);
                    let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
                    out.lock().unwrap().push((beds as f32 / s.people as f32, s.kind, format!("{:20} {:?} of {}: {} people, {beds} beds, {} lots, {} streets, {:.0} ms", s.name, s.kind, s.culture, s.people, t.lots.len(), t.streets.len(), was.elapsed().as_secs_f32() * 1000.0)));
                });
            }
        });
        let mut v = out.into_inner().unwrap();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        for q in v.iter().take(24) { println!("{:.2} {}", q.0, q.2) }
        println!("...");
        for q in v.iter().rev().take(8) { println!("{:.2} {}", q.0, q.2) }
        for k in [Kind::Capital, Kind::Town, Kind::Village, Kind::Hamlet] {
            let w: Vec<f32> = v.iter().filter(|q| q.1 == k).map(|q| q.0).collect();
            if !w.is_empty() { println!("{k:?}: {} places, beds to a head {:.2} at least, {:.2} in the middle, {} with too few", w.len(), w[0], w[w.len() / 2], w.iter().filter(|q| **q < 1.0).count()); }
        }
        return;
    }
    let side: usize = var("SIDE").and_then(|s| s.parse().ok()).unwrap_or(560);
    let by = a.get(4).map(String::as_str).unwrap_or("");
    let who: Vec<u8> = var("WHO").map_or((0..9).collect(), |w| w.split(',').filter_map(|k| k.parse().ok()).collect());
    let nth: usize = var("NTH").and_then(|k| k.parse().ok()).unwrap_or(0);
    let list: Vec<_> = who.iter().filter_map(|c| h.living().filter(|p| p.kind == kind && p.culture == *c).nth(nth)).collect();
    // (`CALL=Garrison`: as if they all lived by that)
    let call: Option<bloom_core::civ::terms::Calling> = var("CALL").and_then(|c| serde_json::from_str(&format!("\"{c}\"")).ok());
    let list: Vec<_> = list.into_iter().cloned().map(|mut s| { if let Some(c) = call { s.calling = c; } s }).collect();
    let across = list.len().clamp(1, 3);
    let down = list.len().div_ceil(across).max(1);
    let mut img = vec![[24u8, 26, 28]; side * across * side * down];
    let tints: [[u8; 3]; 13] = [[150, 120, 60], [160, 140, 70], [84, 112, 66], [70, 130, 80], [96, 84, 70], [104, 96, 104], [70, 110, 120], [120, 60, 110], [140, 140, 120], [110, 80, 70], [80, 90, 140], [104, 130, 60], [150, 100, 70]];
    for (k, s) in list.iter().enumerate() {
        let was = std::time::Instant::now();
        let t = plan_town(&m, s, &ways);
        let took = was.elapsed().as_secs_f32();
        // which lot stands on each cell
        let mut on = vec![0u16; (t.n * t.n) as usize];
        for (i, l) in t.lots.iter().enumerate() {
            let (w, d) = l.stand.span();
            for z in l.stand.z..l.stand.z + d { for x in l.stand.x..l.stand.x + w { if let Some(j) = t.ix(x, z) { on[j] = i as u16 + 1; } } }
        }
        let (px, py) = (k % across * side, k / across * side);
        let f = t.n as f32 / side as f32;
        for y in 0..side {
            for x in 0..side {
                let (cx, cz) = ((x as f32 * f) as i32, (y as f32 * f) as i32);
                let i = (cz * t.n + cx) as usize;
                let (wx, wz) = (t.x0 + cx, t.z0 + cz);
                let high = |x: i32, z: i32| t.h2.at((z.clamp(0, t.n - 1) * t.n + x.clamp(0, t.n - 1)) as usize) as f32 * 0.5;
                let light = ((high(cx - 1, cz - 1) - high(cx + 1, cz + 1)) * -0.10 + 1.0 + (high(cx, cz) - high(t.n / 2, t.n / 2)) * 0.006).clamp(0.72, 1.24);
                let tree = t.trees.iter().any(|q| { let (a, b) = (q.0 as f32 + 0.5 - (t.x0 as f32 + x as f32 * f), q.1 as f32 + 0.5 - (t.z0 as f32 + y as f32 * f)); a * a + b * b < 4.4 });
                let c: [u8; 3] = match t.tile.at(i) {
                    _ if t.wet.at(i) && !matches!(t.tile.at(i), ROAD | WALK | PLAZA_T | LOT) => [62, 104, 150],
                    ROAD => if t.wet.at(i) { [150, 112, 70] } else { [104, 100, 96] },
                    WALK => [160, 152, 140],
                    PLAZA_T => [212, 198, 168],
                    WALL_T | TOWER_T => [40, 40, 52],
                    PATH_T => [190, 172, 130],
                    CANAL | POND => [70, 124, 172],
                    LAWN => [118, 158, 84],
                    BED => [196, 120, 140],
                    YARD => [142, 128, 108],
                    CROP => if (wx + wz) % 4 < 2 { [150, 148, 70] } else { [170, 160, 84] },
                    RAIL_T => [70, 60, 56],
                    GRAVE_T => [96, 122, 96],
                    GROVE => [60, 102, 56],
                    HEDGE_T => [44, 88, 44],
                    GREEN => [102, 132, 78],
                    LOT => {
                        let l = &t.lots[on[i].max(1) as usize - 1];
                        use bloom_core::civ::arch::Cat::*;
                        let c = match by {
                            "purse" => [[92, 70, 60], [140, 104, 72], [186, 158, 104], [222, 206, 150], [250, 236, 180]][l.order.tier.min(4) as usize],
                            "high" => { let h = l.mass.iter().map(|m| m.hi[1]).fold(0.0f32, f32::max) - l.stand.y as f32; let k = (h / 70.0).clamp(0.0, 1.0); [(90.0 + k * 165.0) as u8, (60.0 + k * 150.0) as u8, (70.0 + k * 40.0) as u8] }
                            "ward" => t.ward_ix(wx, wz).map_or([128, 128, 128], |w| tints[t.wards[w].kind as usize].map(|c| (c as f32 * 1.3).min(255.0) as u8)),
                            _ => match l.arch().cat { Home => [206, 122, 96], Shop => [240, 200, 80], Table => [240, 150, 60], Civic => [86, 130, 214], Faith => [232, 232, 244], Craft => [160, 112, 178], Farm => [150, 176, 96], Works => [124, 146, 160], Play => [232, 100, 164], Mega => [255, 246, 200], Husk => [120, 24, 34] },
                        };
                        let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| t.ix(wx + a, wz + b).is_none_or(|j| on[j] != on[i]));
                        if l.plot > 0 { [c[0] / 2 + 60, c[1] / 2 + 60, c[2] / 2 + 60] } else if edge { [c[0] / 2, c[1] / 2, c[2] / 2] } else { c }
                    }
                    _ => if by == "ward" { t.ward_ix(wx, wz).map_or([84, 112, 66], |w| { let c = tints[t.wards[w].kind as usize]; let k = if w % 2 == 0 { 0 } else { 9 }; [c[0] + k, c[1] + k, c[2] + k] }) } else { [84, 112, 66] },
                };
                let c = if tree { [52, 96, 50] } else { c };
                // whatever runs over one's head
                let (fx, fz) = (wx as f32 + 0.5, wz as f32 + 0.5);
                let over = t.runs.iter().any(|r| run::over(r.sort) && { let (dx, dz) = (r.b[0] - r.a[0], r.b[1] - r.a[1]); let l = (dx * dx + dz * dz).max(0.01); let u = (((fx - r.a[0]) * dx + (fz - r.a[1]) * dz) / l).clamp(0.0, 1.0); (fx - r.a[0] - dx * u).hypot(fz - r.a[1] - dz * u) < r.half });
                let c = if over { [40, 44, 60] } else { c };
                img[(py + y) * side * across + px + x] = c.map(|v| (v as f32 * light).clamp(0.0, 255.0) as u8);
            }
        }
        let beds: u32 = t.lots.iter().map(|l| l.beds_for_locals()).sum();
        println!("{:18} of {} {:?}: {:4} people {:4} lots {:4} beds {:4} streets, {} runs, {:.2} s", s.name, s.culture, s.kind, s.people, t.lots.len(), beds, t.streets.len(), t.runs.len(), took);
        let own: Vec<&str> = t.lots.iter().filter(|l| l.arch().own.is_some()).map(|l| l.arch().name).collect();
        println!("      their own: {}", own.join(", "));
        if var("WARDS").is_some() {
            for w in &t.wards {
                let here = t.lots.iter().filter(|l| t.ward_at(l.stand.x + l.stand.w / 2, l.stand.z + l.stand.d / 2).is_some_and(|q| q == w)).count();
                println!("      {:26} {:22} {:9} purse {:.1} look {} {:3} lots", w.name, w.quarter, format!("{:?}", w.kind), w.tier, w.look, here);
            }
        }
    }
    let mut b = format!("P6\n{} {}\n255\n", side * across, side * down).into_bytes();
    b.extend(img.iter().flatten());
    std::fs::write(a.get(2).map(String::as_str).unwrap_or("town.ppm"), b).unwrap();
}
