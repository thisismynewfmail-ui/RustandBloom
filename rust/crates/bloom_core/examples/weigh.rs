//! What a neighbourhood weighs: triangles by what they belong to, above the ground and under it.
//! `cargo run -p bloom_core --example weigh -- [seed] [culture] [kind] [radius in columns]`
use bloom_core::civ::history::{History, Kind as Size};
use bloom_core::civ::land::Land;
use bloom_core::world::{chunk::*, gen::Generator, light, map::Map, mesh};
use std::sync::{Arc, Mutex};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: &str| a.get(i).cloned().unwrap_or(d.into());
    let seed: u64 = arg(1, "5").parse().unwrap_or(5);
    let culture: u8 = arg(2, "0").parse().unwrap_or(0);
    let kind = match arg(3, "village").as_str() { "capital" => Size::Capital, "town" => Size::Town, "hamlet" => Size::Hamlet, _ => Size::Village };
    let r: i32 = arg(4, "9").parse().unwrap_or(9);
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let s = land.history.living().find(|p| p.culture == culture && p.kind == kind).expect("such a place").clone();
    let gen = Generator { map: m, over: Some(land.clone()) };
    let store = Arc::new(Store::default());
    let (cx, cz) = (s.x >> 5, s.z >> 5);
    let spread = |r: i32| -> Vec<(i32, i32)> { (-r..=r).flat_map(|a| (-r..=r).map(move |b| (a, b))).filter(|(a, b)| a * a + b * b <= r * r).map(|(a, b)| (cx + a, cz + b)).collect() };
    let each = |jobs: Vec<(i32, i32)>, f: &(dyn Fn(i32, i32) + Sync)| {
        let q = Mutex::new(jobs);
        std::thread::scope(|sc| {
            for _ in 0..4 {
                sc.spawn(|| loop {
                    let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                    f(x, z);
                });
            }
        });
    };
    let t = std::time::Instant::now();
    each(spread(r + 2), &|x, z| { store.insert(gen.column(x, z)); });
    println!("made in {:?}", t.elapsed());
    let near = |x: i32, z: i32| -> Option<[ColRef; 9]> { (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))).map(|(a, b)| store.col(x + a, z + b)).collect::<Option<Vec<_>>>()?.try_into().ok() };
    let t = std::time::Instant::now();
    each(spread(r + 1), &|x, z| {
        if let Some(n) = near(x, z) {
            let l = light::solve(&n, &mut light::Scratch::default());
            let mut c = n[4].write();
            c.light = l;
            c.lit = true;
        }
    });
    println!("lit in {:?}", t.elapsed());
    // sections, and triangles of solid, cut, blend, plant, small; over the ground, under it
    let sum = Mutex::new([[0usize; 7]; 2]);
    let kinds = Mutex::new([0usize; 5]);
    let hulls = std::sync::atomic::AtomicUsize::new(0);
    let t = std::time::Instant::now();
    each(spread(r), &|x, z| {
        let Some(n) = near(x, z) else { return };
        let low = { let c = n[4].read(); c.top.iter().copied().min().unwrap_or(0) as i32 };
        for sy in 0..SECTIONS as i32 {
            if let Some(m) = mesh::build_for(&n, sy, if std::env::var("FAR").is_ok() { mesh::Look::Far } else { mesh::Look::Near }).filter(|m| !m.is_empty()) {
                hulls.fetch_add(if sy * 32 + 32 < low - 2 { 0 } else { m.hull.idx.len() / 3 }, std::sync::atomic::Ordering::Relaxed);
                let under = (sy * 32 + 32 < low - 2) as usize;
                if under == 0 {
                    let mut k = kinds.lock().expect("no panics");
                    for q in m.solid.idx.chunks(6) {
                        let i = *q.iter().min().expect("six") as usize;
                        let (a, b) = (m.solid.uv[i], m.solid.uv[i + 2]);
                        let area = ((a[0] - b[0]) * (a[1] - b[1])).abs();
                        let whole = (0..4).all(|c| m.solid.pos[i + c].iter().all(|v| (v - v.round()).abs() < 1e-4));
                        if m.solid.info[i][2] & 32 != 0 { k[2] += 2 } else if whole && area > 0.99 { k[0] += 2; k[3] += 2 * area as usize } else { k[1] += 2 }
                    }
                    k[4] += m.cut.info.chunks(4).filter(|q| q[0][2] & 64 != 0).count() * 2;
                }
                let mut v = sum.lock().expect("no panics");
                let q = &mut v[under];
                q[0] += 1;
                for (i, k) in [&m.solid, &m.cut, &m.blend, &m.plant, &m.small].into_iter().enumerate() {
                    q[1 + i] += k.idx.len() / 3;
                    q[6] += (!k.idx.is_empty()) as usize;
                }
            }
        }
    });
    println!("meshed in {:?}", t.elapsed());
    if std::env::var("THINGS").is_ok() {
        // which things all those faces belong to
        use bloom_core::world::props;
        let mut by: std::collections::BTreeMap<u16, (usize, usize, usize)> = Default::default();
        for (x, z) in spread(r) {
            let Some(c) = store.col(x, z) else { continue };
            for q in &c.read().props {
                let n = props::still(q.kind, q.culture, q.tier, q.seed, q.fill).len();
                let e = by.entry(q.kind).or_default();
                *e = (e.0 + 1, e.1 + n, e.2.max(n));
            }
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.1 .1));
        println!("{} things, {} thousand faces", v.iter().map(|e| e.1 .0).sum::<usize>(), v.iter().map(|e| e.1 .1).sum::<usize>() / 1000);
        for (k, (n, faces, most)) in v.iter().take(30) {
            println!("{:28} {n:6} of them, {:7.0} thousand faces, {:6} each, {most:6} at most", props::DEFS[*k as usize].name, *faces as f32 / 1e3, faces / n);
        }
    }
    // in megabytes, as the game holds it: every corner with a light of its own near by; farther off whole faces, and nothing small
    let t = std::time::Instant::now();
    let rings = Mutex::new([[0usize; 7]; 4]);
    each(spread(r), &|x, z| {
        let Some(n) = near(x, z) else { return };
        let d = (x - cx).pow(2) + (z - cz).pow(2);
        let ring = if d <= 5 { 0 } else if d <= 16 { 1 } else if d <= 30 { 2 } else { 3 };
        for sy in 0..SECTIONS as i32 {
            if let Some(m) = mesh::build_for(&n, sy, if d <= 16 { mesh::Look::Near } else if std::env::var("ALL").is_ok() { mesh::Look::Far } else { mesh::Look::Bare }).filter(|m| !m.is_empty()) {
                let w = [&m.solid, &m.cut, &m.blend, &m.plant, &m.small].map(|p| p.pack()).into_iter().chain([m.hull.pack(), m.fence.pack()]).map(|p| p.map_or(0, |p| p.verts.len() + p.looks.len() + p.index.len()));
                let mut v = rings.lock().expect("no panics");
                w.enumerate().for_each(|(i, b)| v[ring][i] += b);
            }
        }
    });
    let v = rings.lock().expect("no panics");
    println!("made as the game makes it in {:?}", t.elapsed());
    println!("megabytes       {}", ["solid", "cut", "blend", "plant", "small", "hull", "fence", "all"].map(|n| format!("{n:>7}")).join(""));
    for (k, n) in v.iter().zip(["within 70 m", "within 130 m", "within 175 m", "beyond"]) {
        println!("{n:15} {}{:7.1}", k.map(|b| format!("{:7.1}", b as f32 / 1e6)).join(""), k.iter().sum::<usize>() as f32 / 1e6);
    }
    {
        // what the solid of it is made of, over the ground: whole blocks, cut ones, furniture; and how many of the blocks are merged
        let v = kinds.lock().expect("no panics");
        println!("solid over the ground, thousand triangles: blocks {:.0} (standing for {:.0}), cut blocks and the like {:.0}, models {:.0}; crowns {:.0}", v[0] as f32 / 1e3, v[3] as f32 / 1e3, v[1] as f32 / 1e3, v[2] as f32 / 1e3, v[4] as f32 / 1e3);
    }
    println!("what throws the shadows: {} thousand", hulls.load(std::sync::atomic::Ordering::Relaxed) / 1000);
    let v = sum.lock().expect("no panics");
    for (k, n) in v.iter().zip(["over the ground", "under it"]) {
        println!("{n:16} {:5} sections, {:5} surfaces; thousand triangles: solid {:6.0}, cut {:6.0}, blend {:5.0}, plant {:6.0}, small {:6.0}", k[0], k[6], k[1] as f32 / 1e3, k[2] as f32 / 1e3, k[3] as f32 / 1e3, k[4] as f32 / 1e3, k[5] as f32 / 1e3);
    }
}
