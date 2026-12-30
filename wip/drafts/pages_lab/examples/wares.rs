//! Pictures of things, large and small, without the game: `wares <out.ppm> <w> <h> <cells ...>`
//! a cell: kind:class/model[:key=value,...]   keys: yaw pitch set step shape near grade
use bloom_core::color::{Canvas, Rgb};
use bloom_core::droid::code::Cast;
use bloom_core::droid::wrought::*;
use bloom_core::droid::{book, Class, Limb, Seat};
use glam::{Mat3, Vec2, Vec3};

struct Easel { w: i32, px: Vec<[f32; 3]>, z: Vec<f32> }
impl Easel {
    fn new(w: i32, h: i32) -> Easel {
        let mut px = vec![[0.0; 3]; (w * h) as usize];
        for y in 0..h { for x in 0..w { let k = 0.30 + 0.12 * (1.0 - y as f32 / h as f32); px[(y * w + x) as usize] = [k * 200.0, k * 206.0, k * 214.0]; } }
        Easel { w, px, z: vec![f32::MAX; (w * h) as usize] }
    }
}

fn draw(e: &mut Easel, cell: (i32, i32, i32, i32), q: &Shaped, yaw: f32, pitch: f32, fill: f32) {
    let l = &q.loose;
    let look = Mat3::from_rotation_x(pitch.to_radians()) * Mat3::from_rotation_y((180.0 + yaw).to_radians());
    let far = (l.hi - l.lo).length() * 2.6;
    let put = |p: Vec3| { let v = look * p; let k = far / (far - v.z); Vec3::new(v.x * k, v.y * k, v.z) };
    let pos: Vec<Vec3> = l.body.pos.iter().map(|p| put((*p).into())).collect();
    let (lo, hi) = pos.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p.truncate()), b.max(p.truncate())));
    let (cx, cy, cw, ch) = cell;
    let k = ((cw as f32 * fill) / (hi.x - lo.x)).min((ch as f32 * fill) / (hi.y - lo.y));
    let mid = (lo + hi) * 0.5;
    let sun = Vec3::new(-0.45, 0.75, 0.55).normalize();
    for t in l.body.idx.chunks_exact(3) {
        let v = [0, 1, 2].map(|i| pos[t[i] as usize]);
        let p = v.map(|v| Vec3::new(cx as f32 + cw as f32 * 0.5 + (v.x - mid.x) * k, cy as f32 + ch as f32 * 0.5 - (v.y - mid.y) * k, -v.z));
        let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[2].x - p[0].x) * (p[1].y - p[0].y);
        if area.abs() < 1e-6 { continue }
        let n = look * Vec3::from(l.body.nrm[t[0] as usize]);
        let n = if n.z < 0.0 && false { -n } else { n };
        let light = 0.52 + 0.50 * n.dot(sun).max(0.0) + 0.10 * n.y;
        let uv = [0, 1, 2].map(|i| Vec2::from(l.body.uv[t[i] as usize]));
        let tint = l.body.col.get(t[0] as usize).map_or([1.0; 3], |c| [0, 1, 2].map(|k| c[k] as f32 / 255.0));
        let (a, b) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in (a.y.floor() as i32).max(cy)..=(b.y.ceil() as i32).min(cy + ch - 1) {
            for x in (a.x.floor() as i32).max(cx)..=(b.x.ceil() as i32).min(cx + cw - 1) {
                let c = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let f = |a: Vec3, b: Vec3| ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)) / area;
                let w = [f(p[1], p[2]), f(p[2], p[0]), f(p[0], p[1])];
                if w.iter().any(|v| *v < -1e-4) { continue }
                let z = p[0].z * w[0] + p[1].z * w[1] + p[2].z * w[2];
                let i = (y * e.w + x) as usize;
                if z >= e.z[i] { continue }
                let u = uv[0] * w[0] + uv[1] * w[1] + uv[2] * w[2];
                let c = l.atlas.get(((u.x * l.atlas.w as f32) as i32).clamp(0, l.atlas.w - 1), ((u.y * l.atlas.h as f32) as i32).clamp(0, l.atlas.h - 1));
                if c[3] < 128 { continue }
                let g = match c[3] { 230..=251 => 1.5, 204..=229 => light.max(1.0), _ => light };
                e.z[i] = z;
                e.px[i] = [0, 1, 2].map(|k| (c[k] as f32 * g * tint[k]).min(255.0));
            }
        }
    }
}

/// Only a hand, as it is bent in some thing: to see what there is to work with.
fn bare_hand(d: &Drawn, bend: [i16; 4]) -> Shaped {
    let l = d.parts.iter().find(|l| l.seat == Seat::ArmR).unwrap();
    let q = bit(l, bend, Share::Hand(0.9));
    let (lo, hi) = q.s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    let mid = (lo + hi) * 0.5;
    let mut s = q.s.clone();
    // (upright, and the palm to whoever looks)
    s.pos.iter_mut().for_each(|p| *p = (glam::Quat::from_rotation_z(std::f32::consts::PI) * (Vec3::from(*p) - mid)).into());
    s.nrm.iter_mut().for_each(|p| *p = (glam::Quat::from_rotation_z(std::f32::consts::PI) * Vec3::from(*p)).into());
    let l = bloom_core::droid::form::Loose { body: s, face: Default::default(), atlas: q.atlas, mien: Canvas::filled(1, 1, Rgb::BLACK), lo: lo - mid, hi: hi - mid, mid, root: glam::Affine3A::IDENTITY };
    Shaped { loose: l, hold: Hold::default() }
}

/// A weapon out of the great works, as gunsmiths draw it; `set` 2 as it hangs, 1 unrolled.
fn weapon(d: &Drawn, seed: u32) -> Shaped {
    use bloom_arms::{of, Class as Kind, Piece};
    let l = d.parts[0];
    let t = bloom_core::droid::shell::tints(&l, &l.model().paint);
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    of::tell(d.no, of::Of { class: l.class as u8, model: l.model, holes: 0, grade: 4, shell: hex(t.shell), second: hex(t.second), trim: hex(t.trim), gaps: hex(t.rubber), glow: hex(t.glow), hair: d.hair, iris: d.iris, steel: d.steel });
    let kind = match d.kind { "whip" => Kind::Whip, "pistol" => Kind::Pistol, _ => Kind::Long };
    let p = Piece::great(kind, l.class == Class::Labor, 2, seed, d.no);
    let m = if d.set == 1 { p.lash(210.0).unwrap_or_else(|| p.model()) } else { p.model() };
    let mut s = bloom_core::body::mesh::Surf::default();
    for (n, q) in m.parts.iter().enumerate() {
        let base = s.pos.len() as u32;
        // (each joint of it stands on the last)
        let off = if d.set == 1 { Vec3::new((n as f32 * 0.8).sin() * 7.0, n as f32 * 210.0 / 14.0, 0.0) } else { Vec3::ZERO };
        s.pos.extend(q.pos.iter().map(|p| <[f32; 3]>::from((*p + off) / 48.0)));
        s.nrm.extend(q.nrm.iter().map(|p| <[f32; 3]>::from(*p)));
        s.uv.extend(q.uv.iter().map(|p| <[f32; 2]>::from(*p)));
        s.idx.extend(q.idx.chunks_exact(3).flat_map(|t| [t[0] + base, t[2] + base, t[1] + base]));
    }
    let mut c = Canvas::new(m.w, m.h);
    for (i, p) in m.px.iter().enumerate() { c.px[i] = [p[0], p[1], p[2], if p[3] == 0 { 0 } else if p[3] < 200 { 245 } else { 255 }]; }
    let (lo, hi) = s.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
    let mid = (lo + hi) * 0.5;
    s.pos.iter_mut().for_each(|p| *p = (Vec3::from(*p) - mid).into());
    let w = p.weapon();
    println!("{}: {:.1} a stroke, one in {:.2} s, {:.2} m, {:.1} kg, {:.0} coins", w.name, w.damage, w.pace, w.reach, w.weight, w.value);
    Shaped { loose: bloom_core::droid::form::Loose { body: s, face: Default::default(), atlas: c, mien: Canvas::filled(1, 1, Rgb::BLACK), lo: lo - mid, hi: hi - mid, mid, root: glam::Affine3A::IDENTITY }, hold: Hold::default() }
}

fn thing(kind: &'static str, c: Class, m: u8, seed: u32) -> Drawn {
    let limb = |s: Seat, k: u32| Limb::new(c, m, s, seed * 131 + k);
    let head = limb(Seat::Head, 9);
    let (hair, eyes) = hair_and_eyes(&head, &Cast::plain());
    let hex = |c: Rgb| (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32;
    let pose = match kind { "lantern" => [[0, 20, 35, 20]; 2], "helve" => [[0, 0, 88, 60]; 2], "latchkey" => [[0, 0, 70, 40]; 2], "whip" | "pistol" | "long" => [[0; 4]; 2], "stitch" => [[0, -35, 48, 46]; 2], "stick" => [[0, -62, 30, 25]; 2], "brolly" => [[0, 90, 30, 25]; 2], "sidearm" => [[0, 78, 84, 58]; 2], "longeye" => [[0, 0, 12, 30]; 2],
        "roadster" => [[4, 12, 80, 55]; 2], "doorward" => [[0, 0, 40, 40]; 2], "nightwatch" => [[35, 0, 84, 60]; 2], "wireless" => [[30, 25, 50, 45]; 2], "journeyman" => [[80, 0, 60, 50]; 2], "burden" => [[0, 0, 60, 40]; 2], _ => [[0; 4]; 2] };
    let one = matches!(kind, "helve" | "latchkey" | "stitch" | "stick" | "brolly" | "sidearm" | "longeye" | "doorward" | "nightwatch" | "wireless");
    let parts = if one { vec![limb(Seat::ArmR, 1)] } else { vec![limb(Seat::ArmL, 1), limb(Seat::ArmR, 2), limb(Seat::Torso, 3), limb(Seat::LegL, 4), limb(Seat::LegR, 5)] };
    Drawn { kind, parts, head: Some(head), pose, hair: hex(hair), iris: hex(eyes), no: 100 + seed, plate: book::model(c, m).name.split(' ').last().unwrap_or("").to_string(), ..Drawn::default() }
}

/// A thing as the picture tool of the machines reads somebody (`bloom_mill/src/doll.rs`), for every step it is made in: nought is where the root joint of its first part is, and that goes from there along -y.
fn dolls(dir: &str) {
    std::fs::create_dir_all(dir).unwrap();
    let u = |o: &mut Vec<u8>, v: u32| o.extend(v.to_le_bytes());
    for (kind, c, m) in [("lantern", Class::Nandroid, 0u8), ("lodestar", Class::Nandroid, 3), ("latchkey", Class::Fembot, 0), ("stitch", Class::Nandroid, 3), ("helve", Class::Labor, 0), ("stick", Class::Fembot, 1), ("brolly", Class::Nandroid, 1), ("valuer", Class::Fembot, 0),
        ("hindsight", Class::Nandroid, 2), ("shellback", Class::Labor, 0), ("backbone", Class::Basic, 3), ("sidearm", Class::Fembot, 1), ("longeye", Class::Labor, 2)] {
        let mut last = 0;
        for step in [0u8, 1, 2, 3, 4, 5, 6, WHOLE] {
            let q = shaped(&Drawn { step, ..thing(kind, c, m, 5) });
            let l = &q.loose;
            if step == WHOLE || l.body.idx.len() != last {
                last = l.body.idx.len();
            }
            let back = l.root.inverse();
            let mut o = b"DOLL1".to_vec();
            u(&mut o, 40);
            for _ in 0..120 { o.extend(0f32.to_le_bytes()) }
            o.extend(0.26f32.to_le_bytes());
            u(&mut o, l.body.pos.len() as u32);
            for i in 0..l.body.pos.len() {
                let (p, n) = (back.transform_point3(l.body.pos[i].into()), back.transform_vector3(l.body.nrm[i].into()));
                for v in p.to_array().into_iter().chain(n.to_array()).chain(l.body.uv[i]).chain([1.0, 0.0, 0.0, 0.0]) { o.extend(v.to_le_bytes()) }
                o.extend(l.body.col.get(i).copied().unwrap_or([255; 4]));
                o.extend([0u8; 4]);
            }
            u(&mut o, l.body.idx.len() as u32);
            for i in &l.body.idx { u(&mut o, *i) }
            u(&mut o, l.atlas.w as u32);
            u(&mut o, l.atlas.h as u32);
            for y in 0..l.atlas.h { for x in 0..l.atlas.w { o.extend(l.atlas.get(x, y)) } }
            // (nobody has a face here)
            u(&mut o, 0); u(&mut o, 0); u(&mut o, 1); u(&mut o, 1); o.extend([0u8; 4]);
            let name = if step == WHOLE { format!("{kind}.doll") } else { format!("{kind}_{step}.doll") };
            std::fs::write(format!("{dir}/{name}"), &o).unwrap();
            let (lo, hi) = l.body.pos.iter().map(|p| back.transform_point3((*p).into())).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            println!("{name}: {} triangles, from {:.2} {:.2} {:.2} to {:.2} {:.2} {:.2}", l.body.idx.len() / 3, lo.x, lo.y, lo.z, hi.x, hi.y, hi.z);
        }
    }
}

/// As they are in the squares of a bag and on their card.
fn icons(to: &str) {
    let (w, h) = (1900i32, 1250i32);
    let mut px = vec![[18u8, 60, 51]; (w * h) as usize];
    let mut put = |c: &Canvas, x0: i32, y0: i32| for y in 0..c.h { for x in 0..c.w { let p = c.get(x, y); let i = ((y0 + y) * w + x0 + x) as usize; if i < px.len() && p[3] > 0 { let a = p[3] as f32 / 255.0; px[i] = [0, 1, 2].map(|k| (p[k] as f32 * a + px[i][k] as f32 * (1.0 - a)) as u8) } } };
    for (n, kind) in ["lantern", "lodestar", "latchkey", "stitch", "helve", "stick", "brolly", "valuer", "hindsight", "shellback", "backbone", "sidearm", "longeye"].into_iter().enumerate() {
        for (j, (c, m)) in [(Class::Nandroid, 0u8), (Class::Fembot, 1), (Class::Labor, 0)].into_iter().enumerate() {
            let q = shaped(&Drawn { set: if kind == "brolly" { 0 } else { 2 }, ..thing(kind, c, m, 5 + n as u32) });
            let l = for_a_picture(kind, q.loose.clone());
            let (x, y) = (10 + (n as i32 % 7) * 270, 10 + (n as i32 / 7) * 620 + j as i32 * 130);
            put(&bloom_core::painter::drawn(&l, 112, 112), x, y);
            put(&bloom_core::painter::drawn(&l, 64, 64), x + 120, y);
            put(&bloom_core::painter::drawn(&l, 40, 40), x + 190, y);
            if j == 0 { put(&bloom_core::painter::drawn(&l, 258, 180), x, y + 400) }
        }
    }
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    px.iter().for_each(|p| t.extend(p));
    std::fs::write(to, t).unwrap();
}

/// The same questions that the test in the core asks, of every model and not of every third.
fn check() {
    for kind in ["lantern", "lodestar", "hindsight", "valuer", "latchkey", "stitch", "helve", "stick", "brolly", "shellback", "backbone", "sidearm", "longeye"] {
        let (mut n, mut most, mut wide) = (0, 0, (0, 0));
        for c in Class::ALL { for (i, m) in book::sold(c).filter(|(_, m)| m.arms && m.gear.legs()) {
            let q = shaped(&thing(kind, c, i, 77));
            let l = &q.loose;
            let (size, tris) = (l.hi - l.lo, l.body.idx.len() / 3);
            most = most.max(tris); wide = (wide.0.max(l.atlas.w), wide.1.max(l.atlas.h));
            if !(tris > 40 && tris < 7000) { println!("{kind} of {}: {tris} triangles", m.id) }
            if !(size.min_element() > 0.01 && size.max_element() < 1.7) { println!("{kind} of {}: {size:.2}", m.id) }
            if !(l.atlas.w >= 128 && l.atlas.w <= 512 && l.atlas.h <= 512) { println!("{kind} of {}: a painting of {} by {}", m.id, l.atlas.w, l.atlas.h) }
            if !(l.body.pos.iter().flatten().chain(l.body.nrm.iter().flatten()).chain(l.body.uv.iter().flatten()).all(|v| v.is_finite()) && l.body.uv.iter().flatten().all(|v| (-0.001..=1.001).contains(v))) { println!("{kind} of {}: not all there", m.id) }
            let at = Vec3::from(q.hold.grip.translation);
            if !(at.cmpge(l.lo - 0.12).all() && at.cmple(l.hi + 0.12).all()) { println!("{kind} of {}: held at {at:.2}, and it goes from {:.2} to {:.2}", m.id, l.lo, l.hi) }
            if q.hold.lamp.is_some() != (kind == "lantern") { println!("{kind} of {}: a lamp or none", m.id) }
            n += 1;
        } }
        println!("-- {kind}: {n}, {most} triangles at the most, paintings to {wide:?}");
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("check") { return check(); }
    if std::env::args().nth(1).as_deref() == Some("icons") { return icons(&std::env::args().nth(2).unwrap()); }
    if std::env::args().nth(1).as_deref() == Some("dolls") { return dolls(&std::env::args().nth(2).unwrap()); }
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (i32, i32) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut cells: Vec<String> = a[3..].to_vec();
    if let Some(k) = cells.first().and_then(|c| c.strip_prefix("all:")) {
        let k = k.to_string();
        let armed = !matches!(k.split('?').next().unwrap(), "lodestar" | "valuer" | "backbone" | "shellback" | "whip");
        cells = Class::ALL.into_iter().flat_map(|c| { let k = k.clone(); book::sold(c).filter(move |(_, m)| !armed || m.arms).map(move |(i, _)| { let (a, b) = k.split_once('?').unwrap_or((&k, "")); format!("{a}:{}/{i}{}", c as usize, if b.is_empty() { String::new() } else { format!(":{b}") }) }).collect::<Vec<_>>() }).collect();
    }
    let n = cells.len() as i32;
    let cols = ((n as f32 * h as f32 / w as f32).sqrt().ceil() as i32).max(1);
    let cols = (1..=n).min_by_key(|c| { let r = (n + c - 1) / c; let s = (w / c).min(h / r); (-s, *c) }).unwrap_or(cols);
    let rows = (n + cols - 1) / cols;
    let mut e = Easel::new(w, h);
    let (mut slow, mut most) = (0.0f32, 0);
    for (i, c) in cells.iter().enumerate() {
        let v: Vec<&str> = c.split(':').collect();
        let kind: &'static str = Box::leak(v[0].to_string().into_boxed_str());
        let (cl, m) = v[1].split_once('/').unwrap();
        let mut d = thing(kind, Class::ALL[cl.parse::<usize>().unwrap()], m.parse().unwrap(), i as u32 + 3);
        let (mut yaw, mut pitch) = (28.0, 14.0);
        let mut bend = [0i16, 20, 35, 20];
        for kv in v.get(2).into_iter().flat_map(|s| s.split(',')) {
            let (k, x) = kv.split_once('=').unwrap();
            match k {
                "yaw" => yaw = x.parse().unwrap(), "pitch" => pitch = x.parse().unwrap(), "set" => d.set = x.parse().unwrap(), "step" => d.step = x.parse().unwrap(), "shape" => d.shape = x.parse().unwrap(),
                "wrist" => bend[1] = x.parse().unwrap(), "fingers" => bend[2] = x.parse().unwrap(), "thumb" => bend[3] = x.parse().unwrap(), "steel" => d.steel = true, "dark" => d.awake = false, "beads" => d.beads = x.parse().unwrap(), "grade" => d.parts.iter_mut().for_each(|l| l.grade = x.parse().unwrap()), _ => {}
            }
        }
        let t = std::time::Instant::now();
        let q = if matches!(kind, "whip" | "pistol" | "long") { weapon(&d, i as u32 + 3) } else if kind == "hand" { bare_hand(&thing("shellback", d.head.unwrap().class, d.head.unwrap().model, i as u32 + 3), bend) } else { shaped(&d) };
        slow = slow.max(t.elapsed().as_secs_f32() * 1000.0);
        most = most.max(q.loose.body.idx.len() / 3);
        if n < 8 { println!("{c}: {} triangles, painting {}x{}, size {:.2} {:.2} {:.2}, {:.0} ms", q.loose.body.idx.len() / 3, q.loose.atlas.w, q.loose.atlas.h, (q.loose.hi - q.loose.lo).x, (q.loose.hi - q.loose.lo).y, (q.loose.hi - q.loose.lo).z, t.elapsed().as_secs_f32() * 1000.0); }
        let (cw, ch) = (w / cols, h / rows);
        draw(&mut e, (i as i32 % cols * cw + 2, i as i32 / cols * ch + 2, cw - 4, ch - 4), &q, yaw, pitch, 0.92);
        if std::env::var("ATLAS").is_ok() {
            let mut t = format!("P6\n{} {}\n255\n", q.loose.atlas.w, q.loose.atlas.h).into_bytes();
            q.loose.atlas.px.iter().for_each(|p| t.extend(&p[..3]));
            std::fs::write(std::env::var("ATLAS").unwrap(), t).unwrap();
        }
    }
    println!("{n} cells, {cols} x {rows}; the slowest {slow:.0} ms, the most triangles {most}");
    let mut t = format!("P6\n{w} {h}\n255\n").into_bytes();
    e.px.iter().for_each(|p| t.extend(p.map(|v| v as u8)));
    std::fs::write(&a[0], t).unwrap();
    let _ = Canvas::new(1, 1);
}
