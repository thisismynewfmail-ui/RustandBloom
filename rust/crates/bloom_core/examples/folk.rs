//! Look at people without the engine: a small rasteriser over the bodies as they are built, moved by their own animator.
//!
//! ```bash
//! cargo run --profile quick -p bloom_core --example folk -- out.ppm what=bodies
//! ```
//!
//! `what`: `bodies` (each of the five cuts, a woman and a man, from before, from the side and from behind), `ages`, `peoples` (each of them, as they are dressed), `hair`, `faces`, `wear=<garment>,<garment>`, `ways` (what a body does),
//! `marks`; `seed`, `cell=260x420` and `row=` how large and how many beside each other; `yaw` turns everybody, `close=1` shows only the heads.
use bloom_core::anim::*;
use bloom_core::body::build::{build, PersonLook, PersonMesh};
use bloom_core::body::face::{self, FaceState};
use bloom_core::body::shape::{Condition, PX};
use bloom_core::body::skeleton::{Frames, B, NB};
use bloom_core::body::wardrobe::*;
use bloom_core::color::{Canvas, Rgb};
use bloom_core::genome::{BodyForm, Genome, Pheno, Population, HUMAN};
use bloom_core::rng::Rng;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::collections::HashMap;

pub struct Shot {
    pub mesh: PersonMesh,
    pub fr: Frames,
    pub face: FaceState,
    /// which way they are turned, degrees; how far up the middle of the picture is, metres; how many metres it is high
    pub yaw: f32,
    pub pitch: f32,
    pub mid: f32,
    pub tall: f32,
    pub name: String,
}

fn draw(s: &Shot, w: i32, h: i32) -> Canvas {
    let mut c = Canvas::filled(w, h, Rgb::hex(0x8A97A6));
    let mut z = vec![f32::MAX; (w * h) as usize];
    let face = face::paint(&s.mesh.look, &s.face);
    let turn = Quat::from_rotation_x(s.pitch.to_radians()) * Quat::from_rotation_y((s.yaw + 180.0).to_radians());
    let bones: Vec<Affine3A> = (0..NB).map(|i| { let m = s.fr.skin(&s.mesh.rest, i); Affine3A { translation: m.translation / PX, ..m } }).collect();
    let px = h as f32 / s.tall;
    let sun = Vec3::new(-0.45, 0.72, 0.55).normalize();
    for (surf, tex) in [(&s.mesh.body, &s.mesh.atlas), (&s.mesh.face, &face)] {
        let v: Vec<(Vec3, Vec3, Vec2, [u8; 4])> = (0..surf.pos.len()).map(|i| {
            let (at, n) = (Vec3::from(surf.pos[i]), Vec3::from(surf.nrm[i]));
            let (mut a, mut b) = (Vec3::ZERO, Vec3::ZERO);
            for k in 0..4 { let q = surf.wgt[i][k]; if q > 0.0 { let m = &bones[surf.bone[i][k] as usize]; a += m.transform_point3(at) * q; b += m.transform_vector3(n) * q; } }
            let p = turn * (a - Vec3::Y * s.mid);
            (Vec3::new(w as f32 * 0.5 + p.x * px, h as f32 * 0.5 - p.y * px, -p.z), turn * b.normalize_or(Vec3::Y), Vec2::new(surf.uv[i][0] * tex.w as f32, surf.uv[i][1] * tex.h as f32), surf.col[i])
        }).collect();
        for t in surf.idx.chunks_exact(3) {
            let [a, b, d] = [&v[t[0] as usize], &v[t[1] as usize], &v[t[2] as usize]];
            let area = (b.0.x - a.0.x) * (d.0.y - a.0.y) - (b.0.y - a.0.y) * (d.0.x - a.0.x);
            if area.abs() < 1e-6 { continue; }
            let (x0, x1) = (a.0.x.min(b.0.x).min(d.0.x).floor().max(0.0) as i32, a.0.x.max(b.0.x).max(d.0.x).ceil().min(w as f32 - 1.0) as i32);
            let (y0, y1) = (a.0.y.min(b.0.y).min(d.0.y).floor().max(0.0) as i32, a.0.y.max(b.0.y).max(d.0.y).ceil().min(h as f32 - 1.0) as i32);
            for y in y0..=y1 { for x in x0..=x1 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let e = |q: &Vec3, r: &Vec3| ((r.x - q.x) * (p.y - q.y) - (r.y - q.y) * (p.x - q.x)) / area;
                let (k2, k0) = (e(&a.0, &b.0), e(&b.0, &d.0));
                let k1 = 1.0 - k0 - k2;
                if k0 < 0.0 || k1 < 0.0 || k2 < 0.0 { continue; }
                let depth = a.0.z * k0 + b.0.z * k1 + d.0.z * k2;
                let i = (y * w + x) as usize;
                if depth >= z[i] { continue; }
                let uv = a.2 * k0 + b.2 * k1 + d.2 * k2;
                let q = tex.get((uv.x as i32).clamp(0, tex.w - 1), (uv.y as i32).clamp(0, tex.h - 1));
                if q[3] < 128 { continue; }
                z[i] = depth;
                let mut n = (a.1 * k0 + b.1 * k1 + d.1 * k2).normalize_or(Vec3::Y);
                if n.z < 0.0 { n = -n; }
                let form = n.x * n.x * 0.74 + n.z * n.z * 0.90 + n.y * n.y * if n.y > 0.0 { 1.04 } else { 0.5 };
                let l = if (229..252).contains(&q[3]) { 1.2 } else { form * 0.72 + 0.38 * ((n.dot(sun) + 0.1) / 1.1).max(0.0) };
                let col = |m: usize| { let t = a.3[m] as f32 * k0 + b.3[m] as f32 * k1 + d.3[m] as f32 * k2; (q[m] as f32 * l * t / 255.0).clamp(0.0, 255.0) as u8 };
                c.px[i] = [col(0), col(1), col(2), 255];
            } }
        }
    }
    c
}

/// Somebody who does that for so long, seen at the end of it.
pub fn posed(l: &PersonLook, secs: f32, set: &dyn Fn(&mut Drive, f32)) -> (PersonMesh, Animator) {
    let m = build(l);
    let mut a = Animator::new(m.shape.clone(), Style::of(l.pheno.male, l.pheno.temper.extra, l.pheno.temper.neuro, 0.6), true, l.seed);
    let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
    let mut pos = Vec3::ZERO;
    for i in 0..(secs * 60.0) as i32 {
        let mut d = Drive { pos, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: Some(pos + Vec3::new(0.0, m.shape.h / PX * 0.8, -3.0)), mood: Default::default(), signs: bloom_core::anim::expr::Signs { light: 0.8, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &ground };
        set(&mut d, i as f32 / 60.0);
        pos += d.vel / 60.0;
        d.pos = pos;
        a.update(1.0 / 60.0, &d);
    }
    (m, a)
}
/// The same as a picture: where they have got to in the middle of it.
fn moving(l: &PersonLook, yaw: f32, secs: f32, name: &str, set: &dyn Fn(&mut Drive, f32)) -> Shot {
    let (m, a) = posed(l, secs, set);
    let h = m.shape.h / PX;
    Shot { mesh: m, fr: a.frames.clone(), face: a.face.clone(), yaw, pitch: 0.0, mid: h * 0.50, tall: h * 1.24, name: name.into() }
}
/// Everything a body does by itself.
#[allow(clippy::type_complexity)]
fn ways() -> Vec<(&'static str, f32, Box<dyn Fn(&mut Drive, f32) + Sync>)> {
    let go = |st: Stance, v: f32, seat: f32| move |d: &mut Drive, _: f32| { d.stance = st; d.vel = Vec3::new(0.0, 0.0, -v); d.seat = seat; };
    let mut v: Vec<(&'static str, f32, Box<dyn Fn(&mut Drive, f32) + Sync>)> = vec![];
    for (n, t, st, sp, seat) in [
        ("stand", 2.0, Stance::Stand, 0.0, 0.0), ("walk", 2.0, Stance::Stand, 1.3, 0.0), ("walk", 2.22, Stance::Stand, 1.3, 0.0), ("walk", 2.45, Stance::Stand, 1.3, 0.0), ("run", 2.0, Stance::Stand, 4.2, 0.0), ("run", 2.12, Stance::Stand, 4.2, 0.0), ("run", 2.24, Stance::Stand, 4.2, 0.0),
        ("crouch", 1.5, Stance::Crouch, 0.0, 0.0), ("crouch on", 2.0, Stance::Crouch, 0.8, 0.0), ("crawl", 1.5, Stance::Crawl, 0.0, 0.0), ("crawl on", 2.0, Stance::Crawl, 0.6, 0.0), ("climb", 2.0, Stance::Climb, 0.0, 0.0), ("swim", 2.0, Stance::Swim, 0.8, 0.0),
        ("sit", 2.0, Stance::Sit, 0.0, 0.45), ("floor", 2.0, Stance::Floor, 0.0, 0.0), ("kneel", 2.0, Stance::Kneel, 0.0, 0.0), ("lie", 2.0, Stance::Lie, 0.0, 0.0), ("side", 2.0, Stance::Side, 0.0, 0.0), ("fall", 1.0, Stance::Fall, 0.0, 0.0), ("hang", 1.0, Stance::Hang, 0.0, 0.0), ("down", 1.5, Stance::Down, 0.0, 0.0),
    ] { v.push((n, t, Box::new(go(st, sp, seat)))); }
    v
}
fn still(l: &PersonLook, yaw: f32) -> Shot {
    let m = build(l);
    let fr = Frames::solve(&m.rest, &Default::default());
    let h = m.shape.h / PX;
    Shot { mesh: m, fr, face: FaceState::default(), yaw, pitch: 0.0, mid: h * 0.52, tall: h * 1.14, name: String::new() }
}

pub fn someone(male: bool, seed: u64, age: f32) -> PersonLook {
    let mut r = Rng::new(seed);
    let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r));
    PersonLook { cond: Condition::natural(&p, age), hair: bloom_core::body::hair::HairStyle::random(male, age, &mut r), outfit: Outfit::default(), seed, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None, cuckoo: None, pheno: p }
}

fn main() {
    let mut a = std::env::args().skip(1);
    let out = a.next().unwrap_or("folk.ppm".into());
    let o: HashMap<String, String> = a.filter_map(|v| v.split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
    let num = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let what = o.get("what").map_or("bodies", |s| s.as_str());
    let seed = num("seed", 5.0) as u64;
    let (cw, ch) = o.get("cell").and_then(|v| v.split_once('x')).map_or((230, 400), |(a, b)| (a.parse().unwrap_or(230), b.parse().unwrap_or(400)));
    let mut shots: Vec<Shot> = vec![];
    let mut row = num("row", 0.0) as i32;
    let yaw = num("yaw", 0.0);
    match what {
        "bodies" => {
            for male in [false, true] { for y in [0.0, 90.0, 180.0] { for f in BodyForm::ALL {
                let mut l = someone(male, seed, 26.0);
                (l.pheno.form, l.pheno.height, l.cond.fat, l.cond.muscle) = (f, if male { 177.0 } else { 165.0 }, 0.35, 0.4);
                shots.push(still(&l, y + yaw));
            } } }
            if row == 0 { row = 10; }
        }
        "ages" => {
            for (i, age) in [0.5, 2.0, 4.0, 7.0, 10.0, 13.0, 16.0, 18.0, 21.0, 35.0, 55.0, 72.0, 85.0].into_iter().enumerate() { for y in [0.0, 60.0] {
                let mut s = still(&someone(i % 2 == 1, seed + i as u64, age), y + yaw);
                (s.mid, s.tall) = (0.95, 2.0);
                shots.push(s);
            } }
            if row == 0 { row = 13; }
        }
        "hair" => {
            use bloom_core::body::folk::locks::STYLES;
            for (i, _) in STYLES.iter().enumerate() {
                let male = matches!(i, 19..=30 | 41 | 42 | 44 | 46 | 49 | 53) && num("she", 0.0) == 0.0;
                let mut l = someone(male, seed + i as u64 % 7, 27.0);
                (l.hair.style, l.hair.len, l.hair.volume, l.hair.locks, l.hair.ahoge) = (i as u8 + 1, 0.5, 0.5, true, true);
                l.pheno.curl = num("curl", 0.2);
                shots.push(still(&l, yaw));
            }
            if row == 0 { row = 14; }
        }
        // everybody of one people after the other, as they dress themselves: poor on the left and rich on the right
        "peoples" => {
            const TAG: [&str; 9] = ["hearth", "crown", "metro", "kuro", "grau", "yuki", "deep", "salt", "ossu"];
            const COLD: [f32; 9] = [0.3, 0.35, 0.25, 0.2, 0.4, 0.85, 0.3, 0.45, 0.0];
            if row == 0 { row = 14; }
            let only = o.get("only").and_then(|n| TAG.iter().position(|t| t == n));
            for (c, tag) in TAG.iter().enumerate() { if only.is_some_and(|x| x != c) { continue; } for i in 0..row as u64 * num("rows", 1.0) as u64 {
                let mut l = someone(i % 2 == 1, seed + i + c as u64 * 40, 19.0 + (i * 7 % 30) as f32);
                let w = i as f32 / (row as f32 * num("rows", 1.0) - 1.0);
                l.outfit = dress(l.pheno.male, true, &[(tag, 1.0), if w > 0.75 { ("rich", 0.6) } else { ("young", 0.2) }], w, 0.2 + w * 0.6, COLD[c], &mut Rng::new(seed * 77 + i * 5 + c as u64));
                (l.outfit.custom, l.outfit.means) = (c as u8 + 1, (w * 3.4) as u8);
                shots.push(still(&l, yaw));
            } }
        }
        // whatever a body does by itself, from the side and from before; and every gesture there is
        "ways" => {
            let mut l = someone(num("he", 0.0) > 0.0, seed, num("age", 26.0));
            let mut r = Rng::new(seed + num("dice", 1.0) as u64);
            if num("bare", 0.0) == 0.0 { for id in o.get("in").map_or("camisole,briefs,socks,alexshirt,trousers,slateboots", |s| s.as_str()).split(',') { if let Some(i) = def(id) { l.outfit.put(Garment::make(i, 1, &mut r)); } } }
            l.hair.style = bloom_core::body::folk::locks::named(o.get("hair").map_or("ponytail", |s| s.as_str())) as u8 + 1;
            for y in [90.0, 25.0] { for (n, t, f) in ways() { shots.push(moving(&l, y + yaw, t, n, &*f)); } }
            if row == 0 { row = 21; }
        }
        "acts" => {
            let mut l = someone(num("he", 0.0) > 0.0, seed, 26.0);
            let mut r = Rng::new(seed + 1);
            for id in ["camisole", "briefs", "socks", "alexshirt", "trousers", "slateboots"] { if let Some(i) = def(id) { l.outfit.put(Garment::make(i, 1, &mut r)); } }
            for a in Act::ALL {
                let c = a.clip().expect("a gesture");
                let at = if c.beat > 0.0 { c.beat } else { c.len * 0.5 };
                shots.push(moving(&l, 25.0 + yaw, 0.6 + at, a.name(), &move |d, t| { d.act = if t > 0.6 - 1e-3 { *a } else { Act::None }; d.tgt = Some(d.pos + Vec3::new(0.12, 1.0, -0.55)); }));
            }
            if row == 0 { row = 21; }
        }
        // what can be done to somebody: shot, cut, burnt, bound, a limb gone (new, and long ago), blood in their clothes; eyes, and a jaw
        "marks" => {
            use bloom_core::body::build::{Mark, MarkKind as K};
            let m = |part: u8, x: i16, y: i16, kind: K, size: f32, heal: f32| Mark { part, x, y, kind, size, heal, seed: 7 + x as u32 * 31 + y as u32 };
            let all: Vec<(Vec<Mark>, Option<B>, f32)> = vec![
                (vec![m(0, 5, 6, K::Bullet, 2.0, 0.0), m(0, 9, 10, K::Exit, 2.4, 0.0)], None, 0.1), (vec![m(3, 2, 6, K::Slash, 2.6, 0.0), m(0, 6, 9, K::Slash, 3.0, 0.0)], None, 0.0), (vec![m(1, 4, 8, K::Scorch, 2.4, 0.0), m(4, 2, 12, K::Burn, 2.4, 0.0)], None, 0.0),
                (vec![m(10, 8, 6, K::Bandage, 1.8, 0.1), m(3, 2, 14, K::Bandage, 1.8, 0.1), m(2, 4, 8, K::Bandage, 2.0, 0.1), m(0, 7, 9, K::Bandage, 2.0, 0.1)], None, 0.0), (vec![m(3, 2, 12, K::Slash, 3.0, 0.0)], Some(B::FArmR), 0.0), (vec![], Some(B::FArmL), 0.0),
                (vec![m(1, 4, 16, K::Slash, 3.0, 0.0)], Some(B::ShinR), 0.0), (vec![], Some(B::ShinL), 0.0), (vec![m(4, 2, 3, K::Slash, 3.0, 0.0)], Some(B::UArmL), 0.0), (vec![m(9, 2, 2, K::Slash, 3.0, 0.0)], Some(B::HandL), 0.0),
                (vec![m(0, 6, 7, K::Pellets, 3.0, 0.0), m(0, 3, 12, K::Pellets, 2.4, 0.0)], None, 0.5), (vec![m(0, 6, 7, K::Bullet, 1.8, 1.0), m(1, 3, 6, K::Slash, 2.6, 1.0), m(10, 9, 9, K::Slash, 1.6, 1.0)], None, 1.0),
            ];
            for bare in [false, true] { for (i, (marks, gone, blood)) in all.iter().enumerate() {
                let mut l = someone(i % 2 == 1, seed + 3, 27.0);
                let mut r = Rng::new(seed + 2);
                if !bare { for id in ["camisole", "briefs", "socks", "shirt", "jeans", "workboots"] { if let Some(i) = def(id) { l.outfit.put(Garment { blood: *blood, ..Garment::make(i, 1, &mut r) }); } } }
                for q in marks { if q.heal < 1.0 && q.kind != K::Bandage { l.outfit.tear(q); } }
                l.marks = marks.clone();
                l.severed.extend(*gone);
                let mut s = still(&l, yaw);
                if i == 2 { s.face.ruined = [0.0, 1.0]; s.face.bruise = [0.0, 0.8]; }
                if i == 3 { s.face.bruise = [0.9, 0.0]; }
                if i == 6 { s.face.jaw = 1.0; s.face.open = 0.4; }
                shots.push(s);
            } }
            if row == 0 { row = 12; }
        }
        // every garment there is, or those that are asked for, over plain things
        "wear" => {
            let some: Vec<&str> = o.get("id").map_or(vec![], |s| s.split(',').collect());
            let slot = o.get("slot").cloned().unwrap_or_default();
            for d in DEFS.iter().filter(|d| (some.is_empty() || some.contains(&d.id)) && (slot.is_empty() || format!("{:?}", d.slot).to_lowercase() == slot.to_lowercase())) {
                let mut l = someone(d.sex == Sex::M || d.sex == Sex::Any && num("he", 0.0) > 0.0, seed, 26.0);
                let q = num("q", 1.0) as u8;
                let mut r = Rng::new(seed + num("dice", 0.0) as u64);
                for id in ["camisole", "briefs", "socks", "shirt", "jeans", "loafers"] { if let Some(i) = def(id) { l.outfit.put(Garment::make(i, 1, &mut r)); } }
                if d.cut.skirt > 9.0 && d.slot == Slot::OuterTop { l.outfit.take(Slot::OuterBottom); }
                l.outfit.put(Garment::make(def(d.id).expect("there"), q, &mut r));
                l.outfit.custom = num("of", 0.0) as u8;
                for y in [0.0, num("back", 0.0)] { if y == 0.0 || num("back", 0.0) > 0.0 { shots.push(still(&l, yaw + y)); } if num("back", 0.0) == 0.0 { break; } }
            }
            if row == 0 { row = 14; }
        }
        _ => for i in 0..24u64 { shots.push(still(&someone(i % 2 == 1, seed + i, 18.0 + (i * 7 % 60) as f32), yaw)); },
    }
    if num("close", 0.0) > 0.0 { for s in &mut shots { let h = s.mesh.shape.h / PX; (s.mid, s.tall) = (h * 0.88, h * 0.36); } }
    if row == 0 { row = 8; }
    let n = shots.len() as i32;
    let rows = (n + row - 1) / row;
    let mut sheet = Canvas::filled(row * cw, rows * ch, Rgb::hex(0x24262B));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![]);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(s) = shots.get(i) else { return };
        done.lock().unwrap().push((i as i32, draw(s, cw - 2, ch - 2)));
    }); });
    for (i, c) in done.into_inner().unwrap() { sheet.blit(&c, i % row * cw + 1, i / row * ch + 1); }
    let mut buf = format!("P6\n{} {}\n255\n", sheet.w, sheet.h).into_bytes();
    for p in &sheet.px { buf.extend_from_slice(&p[..3]); }
    std::fs::write(out, buf).unwrap();
    let _ = (B::Head, posed as usize);
}
