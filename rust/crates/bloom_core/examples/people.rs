//! Everybody who was born, in numbers: how they are built, painted and dressed, how they look when they feel something, how they move, who
//! there is in a new world, and what becomes of them. Run it on two versions and hold one against the other:
//! `cargo run --profile quick -p bloom_core --example people -- <folder> [looks|faces|moves|folk|days|street ..] [seed]`
//!
//! There are no androids in it, and that is what it is for: whatever has been added for them, nobody who was born may come out of it
//! any different. A line for each thing, a name and then what it came to; `diff` does the rest.
use bloom_core::anim::*;
use bloom_core::body::build::{build, PersonMesh};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::shape::{Condition, Shape};
use bloom_core::civ::history::{History, Kind as Size, NOW};
use bloom_core::civ::land::Land;
use bloom_core::genome::{Genome, Pheno, Population, HUMAN};
use bloom_core::life::{folk, person::Person, society::Society, stage::*};
use bloom_core::rng::{splitmix, Rng};
use bloom_core::time::Clock;
use bloom_core::world::{chunk::*, gen::Generator, map::Map};
use glam::Vec3;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};

/// A number for a row of numbers.
#[derive(Clone, Copy)]
struct Sum(u64);
impl Sum {
    fn new() -> Sum {
        Sum(0x9E37)
    }
    fn n(&mut self, v: u64) {
        self.0 = splitmix(self.0 ^ v);
    }
    fn f(&mut self, v: f32) {
        self.n(if v == 0.0 { 0 } else { v.to_bits() as u64 });
    }
    fn all(mut self, v: impl IntoIterator<Item = f32>) -> Sum {
        v.into_iter().for_each(|x| self.f(x));
        self
    }
    fn bytes(mut self, v: impl IntoIterator<Item = u8>) -> Sum {
        v.into_iter().for_each(|x| self.n(x as u64));
        self
    }
}

fn shape_of(s: &Shape) -> Vec<f32> {
    let mut v = vec![s.h, s.s, s.hip, s.crotch, s.waist, s.chest, s.shoulder, s.chin, s.head_h, s.head_w, s.head_d, s.shoulder_x, s.shoulder_y(), s.hip_x, s.elbow, s.wrist, s.hand_len, s.knee, s.ankle, s.foot_len, s.foot_w, s.neck_r, s.jaw, s.stoop, s.mass()];
    for i in 0..=26 {
        let r = i as f32;
        for q in [s.torso(r.min(20.0)), s.arm(1.0, r.min(20.0)), s.arm(-1.0, r.min(20.0)), s.leg(1.0, r), s.leg(-1.0, r)] {
            v.extend([q.y, q.cx, q.cz, q.hw, q.hf, q.hb, q.ch, q.bu]);
        }
    }
    v
}

fn mesh_line(m: &PersonMesh) -> String {
    let mut o = String::new();
    for (n, s) in [("body", &m.body), ("head", &m.face)] {
        let a = Sum::new().all(s.pos.iter().flatten().copied()).0;
        let b = Sum::new().all(s.nrm.iter().flatten().copied()).0;
        let c = Sum::new().all(s.uv.iter().flatten().copied()).0;
        let d = Sum::new().bytes(s.col.iter().flatten().copied()).0;
        let e = Sum::new().bytes(s.bone.iter().flatten().copied()).all(s.wgt.iter().flatten().copied()).0;
        write!(o, " {n}:{}v,{}i,at={a:016x},way={b:016x},uv={c:016x},tint={d:016x},hung={e:016x}", s.pos.len(), s.idx.len()).unwrap();
    }
    write!(o, " painted={:016x}", Sum::new().bytes(m.atlas.px.iter().flatten().copied()).0).unwrap();
    o
}

/// Faces that have something the matter with them.
fn states() -> Vec<(&'static str, FaceState)> {
    let d = FaceState::default;
    vec![
        ("plain", d()),
        ("glad", FaceState { smile: 0.9, open: 0.4, wide: 0.6, blush: 0.6, squint: [0.6; 2], ..d() }),
        ("afraid", FaceState { lid: [1.25; 2], brow: [0.8; 2], furrow: [-0.8; 2], pupil: [0.1; 2], open: 0.5, pallor: 0.7, sweat: 0.8, ..d() }),
        ("angry", FaceState { furrow: [1.0; 2], brow: [-0.6; 2], teeth: 0.8, smile: -0.7, ..d() }),
        ("asleep", FaceState { lid: [0.0; 2], tired: 0.8, ..d() }),
        ("beaten", FaceState { bruise: [0.9, 0.2], ruined: [0.0, 1.0], nosebleed: 0.8, mouth_blood: 0.7, dirt: 0.6, tears: 0.7, clock: 1.3, ..d() }),
        ("ill", FaceState { cyanosis: 0.7, jaundice: 0.5, gaze: [[0.6, -0.4]; 2], smirk: 0.5, ..d() }),
    ]
}

struct World {
    land: Arc<Land>,
    gen: Generator,
    clock: Clock,
    people: Vec<Person>,
    lots: folk::Lots,
    seed: u64,
}
fn world(seed: u64) -> World {
    let m = Arc::new(Map::generate(seed));
    let h = History::write(&m);
    let land = Arc::new(Land::settle(m.clone(), h, &|_, _| {}));
    let clock = Clock::new(NOW, 4);
    let (people, lots) = folk::born(&land, &clock, seed, &|_, _| {});
    World { gen: Generator { map: m, over: Some(land.clone()) }, land, clock, people, lots, seed }
}

/// How somebody is built, painted and dressed.
fn looks(w: &mut World, out: &mut Vec<String>, faces: bool) {
    let n = w.people.len();
    let step = (n / 420).max(1);
    let clock = w.clock.clone();
    let jobs: Vec<(usize, _)> = (2..n).step_by(step).map(|i| (i, w.people[i].look(&clock))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((i, l)) = jobs.get(k) else { return };
                let who = format!("{:05} {} {:.0}y {}", i, if l.pheno.male { "man" } else { "woman" }, l.cond.age, w.people[*i].given);
                let mut v = vec![];
                if faces {
                    if k % 5 == 0 {
                        let m = build(l);
                        for (n, st) in states() {
                            v.push(format!("face {who} {n} : {:016x}", Sum::new().bytes(paint(&m.look, &st).px.iter().flatten().copied()).0));
                        }
                    }
                } else {
                    let s = Shape::new(&l.pheno, &l.cond);
                    v.push(format!("shape {who} : {:016x} tall {:.3} kilos {:.3}", Sum::new().all(shape_of(&s)).0, s.h / 32.0, s.mass()));
                    v.push(format!("look {who} :{}", mesh_line(&build(l))));
                }
                done.lock().unwrap().extend(v);
            });
        }
    });
    let mut v = done.into_inner().unwrap();
    v.sort();
    out.extend(v);
}

/// How some of them move: every stance at several paces, everything there is to do with one's hands, in a skirt and without.
fn moves(out: &mut Vec<String>, only: Option<&str>) {
    let names: Vec<&'static str> = Act::ALL.iter().map(|a| a.name()).collect();
    let flat = |x: f32, z: f32, _: f32| ((x * 0.7).sin() * 0.04 + (z * 0.9).cos() * 0.03, Vec3::Y);
    let who = |n: u64| {
        let male = n % 2 == 0;
        let p = Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut Rng::new(100 + n)));
        let age = [28.0, 23.0, 9.0, 41.0, 71.0, 16.0][n as usize % 6];
        let mut s = Shape::new(&p, &Condition::natural(&p, age));
        if n % 6 == 1 {
            s.drape = Some(bloom_core::body::drape::Drape { from: 14.0, len: 21.0, flare: 0.55, stiff: 0.55, ..Default::default() });
        }
        Animator::new(s, Style::of(male, 0.2 + 0.1 * n as f32, 0.6 - 0.05 * n as f32, 0.5), n % 6 == 3, n)
    };
    let mut run = |key: String, n: u64, set: &dyn Fn(&mut Drive, f32), secs: f32| {
        if only.is_some_and(|o| !key.contains(o)) {
            return;
        }
        let mut a = who(n);
        let (mut s, mut end) = (Sum::new(), String::new());
        let mut pos = Vec3::new(0.3, 0.0, 0.4);
        let total = (secs * 60.0) as i32;
        for f in 0..total {
            let t = f as f32 / 60.0;
            let mut d = Drive {
                pos, yaw: 0.2 + 0.1 * t, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: None, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0,
                wind: Vec3::new(0.6, 0.0, 0.3), hold: [0; 2], arm: None, view: None, reel: None, woe: Default::default(), ground: &flat,
                make: None, //new
            };
            set(&mut d, t);
            pos += d.vel / 60.0;
            d.pos = pos;
            a.update(1.0 / 60.0, &d);
            if f % 6 == 5 {
                for m in a.frames.0.iter() {
                    s = s.all(m.to_cols_array());
                }
                let q = &a.face;
                s = s.all(q.gaze.iter().flatten().copied().chain(q.lid).chain(q.brow).chain(q.furrow).chain([q.smile, q.open, q.wide, q.teeth, q.blush, q.tears, q.sweat]));
            }
        }
        let p = a.frames.pos(bloom_core::body::skeleton::B::Head);
        write!(end, "head {:.3} {:.3} {:.3}", p.x, p.y, p.z).unwrap();
        out.push(format!("move {key} : {:016x} {end}", s.0));
    };
    for n in 0..6u64 {
        for (si, st) in [Stance::Stand, Stance::Crouch, Stance::Crawl, Stance::Climb, Stance::Swim, Stance::Sit, Stance::Floor, Stance::Kneel, Stance::Lie, Stance::Side, Stance::Fall, Stance::Hang, Stance::Down].into_iter().enumerate() {
            for v in [0.0f32, 0.5, 1.4, 3.8] {
                if v > 0.0 && !(si < 5) { continue }
                run(format!("p{n} {st:?} at {v}"), n, &|d, _| { d.stance = st; d.vel = glam::Quat::from_rotation_y(d.yaw) * Vec3::NEG_Z * v; d.seat = 0.45; }, 1.6);
            }
        }
        run(format!("p{n} limps"), n, &|d, _| { d.hurt = [0.2, 0.3, 0.0, 0.6, 0.9, 0.0]; d.vel = glam::Quat::from_rotation_y(d.yaw) * Vec3::NEG_Z; }, 2.0);
        run(format!("p{n} is shocked"), n, &|d, t| { d.shock = if t < 0.8 { 1.0 } else { 0.0 }; }, 1.6);
        run(format!("p{n} carries"), n, &|d, _| { d.hold = [1, 2]; d.vel = glam::Quat::from_rotation_y(d.yaw) * Vec3::NEG_Z * 1.2; d.talk = 0.6; }, 1.6);
        run(format!("p{n} looks"), n, &|d, t| { d.gaze = Some(Vec3::new(2.0 * t.sin(), 1.6, -3.0)); }, 1.6);
    }
    for (k, a) in names.iter().enumerate() {
        let act = Act::from_name(a);
        for n in [k as u64 % 6, (k as u64 + 1) % 6] {
            run(format!("p{n} does {a}"), n, &|d, _| { d.act = act; d.tgt = Some(d.pos + glam::Quat::from_rotation_y(d.yaw) * Vec3::new(0.15, 1.0, -0.5)); }, 1.8);
        }
    }
    // and with something in their hands that goes off
    use bloom_core::anim::wield::{Do, Grasp};
    for (k, c) in bloom_core::life::item::Class::ALL.iter().enumerate() {
        for (m, what) in [Do::Carry, Do::Aim, Do::Fire, Do::Load, Do::Swing(0), Do::Warn].into_iter().enumerate() {
            let mut g = Grasp::of(bloom_core::life::item::Piece::plain(*c));
            g.at = Some(Vec3::new(0.0, 1.3, -9.0));
            g.what = what;
            g.need = 5;
            g.of = if matches!(what, Do::Swing(_)) { 0.8 } else { 0.0 };
            let g = std::cell::RefCell::new(g);
            // (a grasp is lent for one frame at a time)
            let key = format!("p{} {c:?} {m}", k as u64 % 4);
            if only.is_some_and(|o| !key.contains(o)) {
                continue;
            }
            let mut a = who(k as u64 % 4);
            let mut s = Sum::new();
            for f in 0..48 {
                g.borrow_mut().t = f as f32 / 60.0 * if g.borrow().of > 0.0 { 0.42 } else { 1.0 };
                let gg = g.borrow();
                a.update(1.0 / 60.0, &Drive {
                    pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: gg.at, mood: Default::default(), signs: Default::default(), talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0,
                    wind: Vec3::ZERO, hold: [0; 2], arm: Some(&gg), view: None, reel: None, woe: Default::default(), ground: &flat,
                    make: None, //new
                });
                if f % 6 == 5 {
                    for m in a.frames.0.iter() {
                        s = s.all(m.to_cols_array());
                    }
                }
            }
            out.push(format!("wield {key} : {:016x}", s.0));
        }
    }
}

/// One of them as they would be saved, without anybody they know who was made.
fn written(p: &Person, first: usize) -> String {
    let mut p = p.clone();
    p.ties.retain(|t| (t.who as usize) < first);
    serde_json::to_string(&p).expect("json")
}

fn file(dir: &str, name: &str, v: &[String]) {
    std::fs::write(format!("{dir}/{name}.txt"), v.join("\n") + "\n").expect("somewhere to write");
    println!("{name}: {} lines", v.len());
}

fn store_about(w: &World, x: i32, z: i32) -> Arc<Store> {
    let store = Arc::new(Store::default());
    let q = Mutex::new((-5..=5).flat_map(|a| (-5..=5).map(move |b| ((x >> 5) + a, (z >> 5) + b))).collect::<Vec<(i32, i32)>>());
    std::thread::scope(|sc| {
        for _ in 0..3 {
            sc.spawn(|| loop {
                let Some((x, z)) = q.lock().expect("no panics").pop() else { return };
                store.insert(w.gen.column(x, z));
            });
        }
    });
    store
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dir = a.first().cloned().expect("a folder");
    std::fs::create_dir_all(&dir).expect("a folder");
    let seed = a.iter().rev().find_map(|v| v.parse::<u64>().ok()).unwrap_or(5);
    let on = |s: &str| a.iter().skip(1).any(|v| v == s) || a.iter().skip(1).all(|v| v.parse::<u64>().is_ok());
    let word = |s: &str| a.iter().find_map(|v| v.strip_prefix(s)).map(str::to_string);
    if on("moves") {
        let mut v = vec![];
        moves(&mut v, word("only=").as_deref());
        file(&dir, "moves", &v);
    }
    if !["looks", "faces", "folk", "days", "street"].iter().any(|s| on(s)) {
        return;
    }
    let mut w = world(seed);
    let n = w.people.len();
    if on("folk") {
        let v: Vec<String> = w.people.iter().map(|p| written(p, n)).collect();
        file(&dir, "folk", &v);
        let mut l: Vec<String> = w.lots.iter().map(|(k, f)| format!("{:?} {} : owner {} staff {:?} benches {:?} coins {:.2} stock {}", k, f.name, f.owner, f.staff, f.benches, f.coins, serde_json::to_string(&f.stock).unwrap_or_default())).collect();
        l.sort();
        file(&dir, "lots", &l);
        let t: Vec<String> = w.land.towns.iter().map(|t| format!("{:?} culture {} lots {} : {:?}", t.place, t.culture, t.lots.len(), t.lots.iter().map(|l| (l.order.arch, l.order.culture, l.order.tier, l.order.seed, l.order.w, l.order.d, l.entry, l.plot, l.spots.len())).collect::<Vec<_>>())).collect();
        file(&dir, "towns", &t);
    }
    if on("looks") {
        let mut v = vec![];
        looks(&mut w, &mut v, false);
        file(&dir, "looks", &v);
    }
    if on("faces") {
        let mut v = vec![];
        looks(&mut w, &mut v, true);
        file(&dir, "faces", &v);
    }
    let culture: u8 = word("culture=").and_then(|v| v.parse().ok()).unwrap_or(0);
    let hours: f64 = word("hours=").and_then(|v| v.parse().ok()).unwrap_or(24.0);
    let secs: f32 = word("secs=").and_then(|v| v.parse().ok()).unwrap_or(60.0);
    if on("days") {
        // the whole world, unseen, an hour at a time
        let people = std::mem::take(&mut w.people);
        let mut s = Society::new(w.land.clone(), w.clock.clone(), people, std::mem::take(&mut w.lots), w.seed);
        let mut v = vec![];
        for h in 0..hours as i32 {
            let t = s.clock.t + 60.0;
            s.advance(t);
            let all = s.people.iter().take(n).fold(Sum::new(), |q, p| q.bytes(written(p, n).into_bytes()));
            v.push(format!("hour {h} : {:016x} {} people", all.0, s.people.len()));
        }
        file(&dir, "days_hours", &v);
        let v: Vec<String> = s.people.iter().take(n).map(|p| written(p, n)).collect();
        file(&dir, "days", &v);
        return;
    }
    if on("street") {
        let town = w.land.history.living().find(|p| p.culture == culture && p.kind == Size::Town).or_else(|| w.land.history.living().find(|p| p.culture == culture)).expect("a town").clone();
        let store = store_about(&w, town.x, town.z);
        let people = std::mem::take(&mut w.people);
        let mut soc = Society::new(w.land.clone(), w.clock.clone(), people, std::mem::take(&mut w.lots), w.seed);
        let t = soc.clock.t + 60.0 * 3.0;
        soc.advance(t);
        let mut st = Stage::new(soc, store);
        st.you.pos = Vec3::new(town.x as f32, 90.0, town.z as f32);
        let mut v = vec![format!("{} of culture {culture}", town.name)];
        for i in 0..(secs * 20.0) as i32 {
            st.tick(0.05);
            if i % 20 == 19 {
                let mut q = Sum::new();
                let mut m = 0;
                for a in st.live.iter().flatten() {
                    q.n(a.id as u64);
                    q = q.all([a.pos.x, a.pos.y, a.pos.z, a.vel.x, a.vel.z, a.yaw]);
                    q.n(a.act as u64);
                    m += 1;
                }
                v.push(format!("second {} : {:016x} {m} in sight", i / 20 + 1, q.0));
            }
        }
        file(&dir, &format!("street_{culture}"), &v);
        let v: Vec<String> = st.soc.people.iter().take(n).map(|p| written(p, n)).collect();
        file(&dir, &format!("street_{culture}_people"), &v);
    }
}
