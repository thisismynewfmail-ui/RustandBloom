// see <2|3> <a,b,y:a,b,y[:fov]|..> <beats, commas> out.png [w=640] [h=360] [falls=12] [home=14] [nobody=1] [dim=0]
mod hull;
#[path = "fall_try.rs"]
mod fall_try;
use bloom_mill::body::{Figure, Held, Vert4, J};
use bloom_mill::doll::Doll;
use bloom_mill::draw::{picture, Eye, Hall, Picture, Room, Scene};
use bloom_mill::hall::{Cone, Dusk, Haze, Hearth};
use bloom_mill::rig::{Frame, Rig, Vert};
use bloom_mill::station::{self, hanger, Now, Spec};
use fall_try::*;
use glam::*;
use hull::*;
use std::collections::HashMap;

/// a rig without what is finer than a grain
fn less(r: &Rig, grain: f32) -> Rig {
    let mut q = r.clone();
    q.verts.clear();
    let (at, part): (Vec<Vec3>, Vec<u16>) = r.verts.iter().map(|v| (v.p, v.bone)).unzip();
    let mut of = |idx: &[u32]| -> Vec<u32> {
        let c = coarse_try::coarse(&at, &part, idx, grain);
        let n = q.verts.len() as u32;
        q.verts.extend(c.at.iter().zip(&c.was).map(|(p, w)| Vert { p: *p, ..r.verts[*w as usize] }));
        c.idx.iter().map(|i| i + n).collect()
    };
    let (idx, open) = (of(&r.idx), of(&r.open));
    (q.idx, q.open) = (idx, open);
    q
}
#[path = "coarse_try.rs"]
mod coarse_try;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let opt = |k: &str, d: f32| a.iter().find_map(|w| w.strip_prefix(&format!("{k}=")).and_then(|v| v.parse::<f32>().ok())).unwrap_or(d);
    let house: u8 = a[1].parse().unwrap();
    let (w, h) = (opt("w", 640.0) as i32, opt("h", 360.0) as i32);
    let beats: Vec<f32> = a[3].split(',').map(|b| b.parse().unwrap()).collect();
    let stroke = Stroke { falls: opt("falls", 12.0), home: opt("home", 14.0), ..Stroke::default() };
    let room = |a: f32, b: f32, y: f32| Vec3::new(92.0 - a, y, b);
    // ---- (does anybody hang in a wall?)
    if a[4] == "check" {
        let mut hit: std::collections::BTreeMap<(i32, i32, i32), (f32, usize, u16)> = Default::default();
        for i in 0..=240 {
            let b = i as f32 * 0.1;
            for (p, _, n) in everybody(house, b, &stroke) {
                for dy in 0..10 { for (dx, dz) in [(0.0, 0.0), (0.42, 0.0), (-0.42, 0.0), (0.0, 0.42), (0.0, -0.42)] {
                    let q = p + Vec3::new(dx, -0.12 - 0.33 * dy as f32, dz);
                    let c = q.floor().as_ivec3();
                    let s = block(house, 91 - c.x, c.y, c.z).unwrap_or(0);
                    let f = q - q.floor();
                    let in_ = match s >> 10 { 0 => s != 0 && s != LAMPLIGHT, 22 => f.z < 0.12, 23 => f.x > 0.88, 24 => f.z > 0.88, 25 => f.x < 0.12, 17 => (f.y - 0.5).abs() < 0.2 && (f.z - 0.5).abs() < 0.2, 18 => (f.y - 0.5).abs() < 0.2 && (f.x - 0.5).abs() < 0.2, _ => f.y < 0.75 };
                    if in_ { hit.entry((91 - c.x, c.z, c.y)).or_insert((b, n, s)); }
                } }
            }
        }
        for ((a, b, y), (beat, n, s)) in &hit { println!("a {a} b {b} y {y}: block {} shape {}, rider {n} at beat {beat:.1}", s & 1023, s >> 10); }
        println!("{} blocks in the way", hit.len());
        return;
    }
    // ---- the hull: whichever faces look into air, in strips
    let t0 = std::time::Instant::now();
    let top = if house == 3 { 57 } else { 32 };
    let get = |x: i32, y: i32, z: i32| -> u16 { if y < -57 || y > top { return 0; } block(house, 91 - x, y, z).unwrap_or(0) };
    let solid = |s: u16| s != 0 && s >> 10 == 0 && s != LAMPLIGHT;
    let mut loose: Vec<Vert4> = vec![];
    let mut cells: HashMap<(i32, i32, i32), u16> = HashMap::new();
    for y in -57..=top { for z in 20..92 { for x in 10..82 { let s = get(x, y, z); if s != 0 { cells.insert((x, y, z), s); } } } }
    let at = |x: i32, y: i32, z: i32| cells.get(&(x, y, z)).copied().unwrap_or(0);
    let _ = &solid;
    let colour = |s: u16| COLOURS[(s & 1023) as usize];
    for y in -57..=top { for z in 24..91 { for x in 11..81 {
        let s = at(x, y, z);
        if s == 0 || s == LAMPLIGHT { continue; }
        let o = Vec3::new(x as f32, y as f32, z as f32);
        if s >> 10 != 0 {
            // (something thin: a rail, a beam, a stair)
            let (lo, hi) = match s >> 10 { 22 => (Vec3::ZERO, Vec3::new(1.0, 1.0, 0.1)), 23 => (Vec3::new(0.9, 0.0, 0.0), Vec3::ONE), 24 => (Vec3::new(0.0, 0.0, 0.9), Vec3::ONE), 25 => (Vec3::ZERO, Vec3::new(0.1, 1.0, 1.0)), 17 => (Vec3::new(0.0, 0.35, 0.35), Vec3::new(1.0, 0.65, 0.65)), 18 => (Vec3::new(0.35, 0.35, 0.0), Vec3::new(0.65, 0.65, 1.0)), _ => (Vec3::ZERO, Vec3::new(1.0, 0.75, 1.0)) };
            let bars: Vec<(Vec3, Vec3)> = if (22..26).contains(&(s >> 10)) { [0.45f32, 0.95].iter().map(|k| (lo.with_y(*k - 0.05), hi.with_y(*k))).collect() } else { vec![(lo, hi)] };
            for (lo, hi) in bars { bloom_mill::body::boxy(&mut loose, Affine3A::from_translation(o + (lo + hi) * 0.5), hi - lo, colour(s)); }
            continue;
        }
        for (n, u, v) in [(IVec3::X, IVec3::Y, IVec3::Z), (IVec3::NEG_X, IVec3::Z, IVec3::Y), (IVec3::Y, IVec3::Z, IVec3::X), (IVec3::NEG_Y, IVec3::X, IVec3::Z), (IVec3::Z, IVec3::X, IVec3::Y), (IVec3::NEG_Z, IVec3::Y, IVec3::X)] {
            let q = at(x + n.x, y + n.y, z + n.z);
            if q != 0 && q != LAMPLIGHT && q >> 10 == 0 { continue; }
            let base = o + 0.5 + n.as_vec3() * 0.5;
            let (u, v) = (u.as_vec3() * 0.5, v.as_vec3() * 0.5);
            quad(&mut loose, [base - u - v, base + u - v, base + u + v, base - u + v], n.as_vec3(), colour(s));
        }
    } } }
    let loose = loose;
    // ---- what stands in it
    let spec = |v: u8, long: f32| Spec { variant: v, long, house: house & 1 };
    let mut rigs: Vec<(Rig, Frame)> = vec![];
    let mut of: HashMap<String, usize> = HashMap::new();
    let mut puts: Vec<(usize, Affine3A)> = vec![];
    for (id, make, f, aa, b, way) in STANDS {
        let Some(m) = station::by_id(make).or_else(|| station::by_id(stands_in(make))) else { println!("nothing for {id}"); continue };
        let key = m.id.to_string();
        let n = *of.entry(key).or_insert_with(|| {
            let sp = spec(1, if m.id == "ladle" { 24.0 } else { 1.0 });
            let r = m.rig(&sp);
            let mut p = r.still();
            (m.habit)(&r, &sp, &mut p, &Now { clock: 3.0, run: 3.0, rate: 1.0, awake: 1.0, ..Default::default() });
            let fr = r.solve(&p, &[]);
            println!("{}: {} triangles, {} at 6 cm, {} at 13", m.id, r.triangles(), less(&r, 0.06).idx.len() / 3, less(&r, 0.13).idx.len() / 3);
            rigs.push((less(&r, opt("grain", 0.06)), fr));
            rigs.len() - 1
        });
        let i = inset(house, *f) as f32;
        let aa = if *aa < 27.0 && *way == 'E' { aa + i } else if *aa > 65.0 && *way == 'W' { aa - i } else { *aa };
        let turn = match way { 'E' => std::f32::consts::FRAC_PI_2, 'W' => -std::f32::consts::FRAC_PI_2, 'S' => 0.0, _ => std::f32::consts::PI };
        puts.push((n, Affine3A::from_rotation_translation(Quat::from_rotation_y(turn), room(aa, *b, *f as f32 + 1.0))));
    }
    // ---- whoever hangs there
    let hr = station::by_id("hanger").unwrap().rig(&spec(0, 1.0));
    let mut hp = hr.still();
    hanger::lives(&hr, "", &mut hp, &Now { clock: 5.0, run: 1.0, rate: 1.0, awake: 1.0, ..Default::default() });
    let hf = hr.solve(&hp, &[]);
    let v = |n: &str| Vec3::from(hf.bones[hr.bone(n) as usize].translation);
    let held = Held { seat: hf.bones[hr.bone("swing") as usize] * Affine3A::from_translation(Vec3::new(0.0, 0.32 - hanger::SEAT, 0.0)), pins: vec![(J::WristL, v("cuff.l"), 1.0), (J::WristR, v("cuff.r"), 1.0), (J::AnkleL, v("loop.l"), 0.7), (J::AnkleR, v("loop.r"), 0.7)], ..Default::default() };
    let body = Figure::new(1.65).pose(&held, 0.0);
    rigs.push((less(&hr, 0.04), hf));
    let frame = rigs.len() - 1;
    let mut folk = vec![];
    if opt("nobody", 0.0) < 0.5 {
        for f in ["basic", "nan", "labor", "fem", "misc"] {
            if let Some(d) = Doll::load(&format!("{}/{f}.doll", std::env::var("DOLLS").unwrap())) { let r = d.rig(&body, None); let fr = r.solve(&r.still(), &[]); rigs.push((less(&r, 0.03), fr)); folk.push(rigs.len() - 1); }
        }
    }
    println!("{} loose, {} rigs, {} stand, {:.1} s", loose.len() / 3, rigs.len(), puts.len(), t0.elapsed().as_secs_f32());
    let views: Vec<&str> = a[2].split('|').collect();
    let mut pics: Vec<Picture> = vec![];
    for view in &views { for b in &beats {
        let mut all = puts.clone();
        let mut hang = |p: Vec3, yaw: f32, n: usize| { let x = Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), p); all.push((frame, x)); if !folk.is_empty() { all.push((folk[n % folk.len()], x)); } };
        for (p, yaw, n) in everybody(house, *b, &stroke) { hang(p, yaw, n); }
        // ---- light
        let d = Dusk::of(house);
        let mut blocks: Vec<(Vec3, [f32; 3])> = vec![];
        for f in (-49..=0).step_by(7) { for k in 0..7 { let i = inset(house, f) as f32; blocks.push((room(18.5 + i, 30.0 + 8.0 * k as f32, f as f32 + 5.5), [13.0, 9.0, 4.0])); blocks.push((room(73.5 - i, 30.0 + 8.0 * k as f32, f as f32 + 5.5), [11.0, 12.0, 13.0])); } }
        if opt("edge", 1.0) > 0.5 { for n in 0..=5 { let f = -7 - 7 * n; blocks.push((room(26.4 + inset(house, f) as f32, 42.5 + 8.0 * n as f32, f as f32 + 6.4), [14.0, 10.0, 5.0])); } }
        for (p, q) in [((46.0, 80.5, -47.0), [15.0, 9.0, 3.0]), ((36.6, 79.5, -46.0), [15.0, 9.0, 3.0]), ((55.4, 79.5, -46.0), [15.0, 9.0, 3.0]), ((46.0, 54.0, -54.0), [15.0, 9.0, 3.0]), ((46.0, 54.0, -22.0), [15.0, 11.0, 6.0])] { blocks.push((room(p.0, p.1, p.2), q)); }
        let fire = |a: f32, b: f32, y: f32, power: f32, reach: f32| (Hearth { at: room(a, b, y), power, reach, ..Default::default() }, 1.0);
        let fires = vec![fire(46.0, 78.9, -46.4, 1.35, 60.0), fire(36.6, 78.6, -45.4, 0.95, 60.0), fire(55.4, 78.6, -45.4, 0.95, 60.0), fire(46.0, 54.0, -49.0, 0.95, 60.0), fire(40.0, 70.6, -39.0, 0.75, 60.0), fire(38.0, 76.6, 18.5, 0.55, 60.0)];
        let mut lamps: Vec<Cone> = vec![];
        for (y, b, a) in BELLS { for a in a { lamps.push(Cone { at: room(a, b as f32 + 0.5, y as f32), way: Vec3::NEG_Y, hue: if house == 3 { [0.9, 0.95, 1.0] } else { [1.0, 0.58, 0.20] }, power: 2.2, reach: 16.0, wide: 0.83 }); } }
        let dim = opt("dim", 0.0);
        let r = Room { dim: [dim; 3], lights: vec![], haze: ([0.0; 3], 0.0), floor: false, wall: None, hall: Some(Hall { blocks, fires, glims: vec![], haze: Haze { lo: room(78.0, 26.0, -49.0), hi: room(14.0, 90.0, 1.0), thick: 0.014, hue: d.haze.map(|c| c * opt("brown", 0.08)), glow: Haze::default().glow * opt("glow", 0.5), ..Default::default() }, lamps, eye: opt("eye", 2.0) }) };
        let p: Vec<f32> = view.split([',', ':']).map(|q| q.parse().unwrap()).collect();
        let eye = Eye { at: room(p[0], p[1], p[2]), to: room(p[3], p[4], p[5]), fov: p.get(6).copied().unwrap_or(60.0) };
        let zero = vec![0.0f32; 4096];
        let s = Scene { rigs: all.iter().map(|(n, x)| (&rigs[*n].0, &rigs[*n].1, *x, &zero[..], &zero[..])).collect(), loose: loose.clone(), motes: vec![] };
        let t = std::time::Instant::now();
        let mut pic = picture(w, h, &eye, &r, &s);
        pic.note(6, 6, &format!("BEAT {b}"), 2);
        println!("a picture of {} rigs in {:.1} s", s.rigs.len(), t.elapsed().as_secs_f32());
        pics.push(pic);
    } }
    let cols = opt("cols", if views.len() > 1 { beats.len() as f32 } else { (beats.len() as f32).min(3.0) }) as i32;
    let rows = (pics.len() as i32 + cols - 1) / cols;
    let mut sheet = Picture::new(w * cols, h * rows, [0, 0, 0, 255]);
    for (i, p) in pics.iter().enumerate() { sheet.stamp(p, i as i32 % cols * w, i as i32 / cols * h); }
    std::fs::write(&a[4], sheet.png()).unwrap();
}
fn quad(loose: &mut Vec<Vert4>, p: [Vec3; 4], n: Vec3, c: [u8; 3]) { for i in [0, 1, 2, 0, 2, 3] { loose.push(Vert4 { p: p[i], n, c }) } }
