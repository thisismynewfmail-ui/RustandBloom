//! pic <what> out.png [who=nan:0,fem:4,..] [grade=5] [seed=1] [lose=..] [wear=..] [yaw=24,115,205] ..
#[path = "pressed.rs"] mod pressed;
#[path = "view.rs"] mod view;
use bloom_core::body::build::{build, PersonLook, PersonMesh};
use bloom_core::body::face::{paint, FaceState};
use bloom_core::body::shape::Condition;
use bloom_core::body::wardrobe::{Garment, Outfit, Pattern, def};
use bloom_core::color::Canvas;
use bloom_core::droid::{book, code, form, founder, Class, Droid, Seat};
use bloom_core::rng::Rng;
use bloom_mill::bale::Skin;
use bloom_mill::draw::{Eye, Picture};
use glam::Vec3;
use std::collections::HashMap;
use std::sync::Arc;
use view::*;

pub struct Who { pub name: String, pub mesh: PersonMesh, pub face: Canvas, pub fig: form::Figure, pub tall: f32, pub kilos: f32 }
pub fn who(class: Class, model: u8, seed: u64, grade: u8, lose: &str, wear: bool) -> Who {
    let mut r = Rng::new(977 + seed * 131 + model as u64);
    let mut d = Droid::new(class, model, &mut r);
    for s in lose.split('+').filter_map(Seat::by_name) { d.take(s); }
    let cast = code::Cast::of(&founder(class, &mut r));
    for s in Seat::ALL { if let Some(l) = d.limb_mut(s) { l.grade = grade; cast.stamp(l); } }
    d.on = true;
    let f = form::Figure::of(&d, cast, 0.9);
    let mut outfit = Outfit::default();
    if wear && class.wears() {
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => [0x3A4A6A, 0x6A2E34, 0x3C5A40, 0x54452E][seed as usize % 4] };
        let ids: &[&str] = if class == Class::Nandroid { &["nanuniform", "lobecap"] } else { [&["shirt", "slacks"][..], &["maiddress"], &["shirt"], &["overalls"]][(seed as usize + model as usize) % 4] };
        for id in ids {
            if def(id).is_none() { eprintln!("no {id}"); continue; }
            let g = if *id == "lobecap" { Garment::make(def(id).unwrap(), 1, &mut Rng::new(5)) } else { Garment::named(id, dress, 0xE8E4DC, Pattern::Solid, 1) };
            outfit.put(g);
        }
    }
    let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit, seed: 7 + seed, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f.clone())) };
    let mesh = build(&look);
    let face = paint(&mesh.look, &FaceState::default());
    Who { name: format!("{} {}", d.model().name, model), tall: d.tall(), kilos: d.mass(), mesh, face, fig: f }
}
pub fn room(p: impl IntoIterator<Item = Vec3>) -> (Vec3, Vec3) {
    let (lo, hi) = p.into_iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}
pub fn corners<'a>(s: &'a [Skin]) -> impl Iterator<Item = Vec3> + 'a { s.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])) }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |k: &str, d: &str| o.get(k).copied().unwrap_or(d).split(',').map(|s| s.to_string()).collect::<Vec<_>>();
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((300, 300));
    let mut people = vec![];
    for q in list("who", "nan:0") {
        let (c, m) = q.split_once(':').unwrap_or((&q, "0"));
        let class = Class::by_name(c).expect("a class");
        let ms: Vec<u8> = if m == "all" { (0..book::models(class).len() as u8).collect() } else if let Some((a, b)) = m.split_once('-') { (a.parse().unwrap()..=b.parse().unwrap()).collect() } else { vec![m.parse().unwrap()] };
        for m in ms { for g in list("grade", "4") { for s in list("seed", "1") { for l in list("lose", "") { people.push((class, m, g.parse::<u8>().unwrap(), s.parse::<u64>().unwrap(), l)); } } } }
    }
    let yaws: Vec<f32> = list("yaw", "24,115,205,295").iter().map(|v| v.parse().unwrap()).collect();
    match words[0] {
        "ball" => {
            let per = n("per", 1.0) as usize;
            let rows = people.len().div_ceil(per);
            let mut out = Picture::new(w * (yaws.len() * per) as i32, h * rows as i32, [0, 0, 0, 255]);
            for (i, (c, m, g, s, l)) in people.iter().enumerate() {
                let q = who(*c, *m, *s, *g, l, n("wear", 1.0) > 0.5);
                let fr = if n("stand", 0.0) > 0.5 { bloom_core::body::skeleton::Frames::solve(&q.mesh.rest, &Default::default()) } else if n("pack", 1.0) > 0.5 { pressed::packed(&q.mesh, *s as u32, bloom_mill::squash::cube(q.kilos)) } else { pressed::ball(&q.mesh.rest, &q.mesh.shape, *s as u32) };
                let sk = pressed::skins(&q.mesh, &q.face, &fr);
                let (mid, half) = room(corners(&sk));
                println!("{i}: {} {} kg {:.2} m: {:.2} x {:.2} x {:.2}, {} triangles", q.name, q.kilos as i32, q.tall, half.x * 2.0, half.y * 2.0, half.z * 2.0, sk[0].idx.len() / 3);
                for (k, yaw) in yaws.iter().enumerate() {
                    let eye = Eye { fov: 30.0, ..Eye::round(mid, *yaw, n("pitch", 14.0), half.length() * n("far", 4.4)) };
                    let mut p = draw((w * 2, h * 2), &eye, &Light::hall(), [0.02, 0.012, 0.008], &sk.iter().collect::<Vec<_>>()).half();
                    p.note(3, 3, &format!("{} {:?} {}", i, c, m), 1);
                    out.stamp(&p, ((i % per) * yaws.len() + k) as i32 * w, (i / per) as i32 * h);
                }
            }
            std::fs::write(words[1], out.png()).unwrap();
        }
        "cube" => {
            let per = n("per", 1.0) as usize;
            let rows = people.len().div_ceil(per);
            let ks: Vec<f32> = list("k", "9").iter().map(|v| v.parse().unwrap()).collect();
            let cols = ks.len() * yaws.len();
            let mut out = Picture::new(w * (cols * per) as i32, h * rows as i32, [0, 0, 0, 255]);
            for (i, (c, m, g, s, l)) in people.iter().enumerate() {
                let q = who(*c, *m, *s, *g, l, n("wear", 1.0) > 0.5);
                let t0 = std::time::Instant::now();
                let side = o.get("side").and_then(|s| s.parse().ok()).unwrap_or_else(|| bloom_mill::squash::cube(q.kilos)) * 0.5;
                let plate = o.contains_key("plate");
                let fr = if plate { pressed::laid(&q.mesh, *s as u32) } else { pressed::packed(&q.mesh, *s as u32, side * 2.0) };
                let mut sk = pressed::skins(&q.mesh, &q.face, &fr);
                let (mid, half) = room(corners(&sk));
                for s in &mut sk { for p in &mut s.pos { *p -= mid; } }
                let sk = sk.map(|s| s.finer(n("fine", 0.03)).0);
                let mut far = bloom_mill::squash::Far::weighed(sk.iter().flat_map(|s| s.idx.chunks_exact(3).map(|t| { let v = [0, 1, 2].map(|k| s.pos[t[k] as usize]); ((v[0] + v[1] + v[2]) / 3.0, (v[1] - v[0]).cross(v[2] - v[0]).length()) }))).into(if plate { Vec3::new(9.0, 9.0, 0.0125) } else { Vec3::splat(side) });
                if n("even", 1.0) < 0.5 { far.even = bloom_mill::squash::EVEN; }
                let shut = bloom_mill::squash::Press::shut(&far, *s);
                let t1 = std::time::Instant::now();
                let form = if o.contains_key("plate") { bloom_mill::bale::Form::Plate } else { bloom_mill::bale::Form::Block };
                let grain = bloom_mill::bale::Grain { wires: n("wires", 0.0) as u8, number: o.get("number").map(|v| v.parse().unwrap()), ..bloom_mill::bale::Grain::of(*s, form) };
                let b = bloom_mill::bale::bale(&sk, &shut, form, &grain);
                println!("{i}: {} {} kg {:.2} m: {:.2} x {:.2} x {:.2} into {:.2}, {}+{} triangles, {} baked, sheet {}x{}; {} + {} ms", q.name, q.kilos as i32, q.tall, half.x * 2.0, half.y * 2.0, half.z * 2.0, side * 2.0, sk[0].idx.len() / 3, sk[1].idx.len() / 3, b.body.idx.len() / 3, b.body.w, b.body.h, (t1 - t0).as_millis(), t1.elapsed().as_millis());
                let face = Skin { w: q.face.w, h: q.face.h, px: q.face.px.clone(), ..b.face.clone() };
                for (kk, k) in ks.iter().enumerate() {
                    // 9: baked; else how far the walls have come
                    let now: Vec<Skin> = if *k > 2.0 { vec![b.body.clone(), face.clone()] } else {
                        let p = bloom_mill::squash::Press::on(&far, far.half.lerp(shut.now, (k / 0.75).min(1.0)), ((k - 0.75) / 0.25).clamp(0.0, 1.0), *s);
                        sk.iter().map(|s| Skin { pos: s.pos.iter().map(|v| if *k > 0.0 { p.inside(*v) } else { *v }).collect(), ..s.clone() }).collect()
                    };
                    for (y, yaw) in yaws.iter().enumerate() {
                        let eye = Eye { fov: 30.0, ..Eye::round(Vec3::ZERO, *yaw, n("pitch", 22.0), if plate { half.y * 1.1 } else { side } * n("far", 8.4)) };
                        let mut p = draw((w * 2, h * 2), &eye, &Light::hall(), [0.02, 0.012, 0.008], &now.iter().collect::<Vec<_>>()).half();
                        p.note(3, 3, &format!("{} {:?} {}", i, c, m), 1);
                        out.stamp(&p, ((i % per) * cols + kk * yaws.len() + y) as i32 * w, (i / per) as i32 * h);
                    }
                }
            }
            std::fs::write(words[1], out.png()).unwrap();
        }
        "melt" => {
            let lines: Vec<f32> = list("line", "0,0.2,0.4,0.6,0.8").iter().map(|v| v.parse().unwrap()).collect();
            let mut out = Picture::new(w * (lines.len() * yaws.len()) as i32, h * people.len() as i32, [0, 0, 0, 255]);
            for (i, (c, m, g, s, l)) in people.iter().enumerate() {
                let q = who(*c, *m, *s, *g, l, n("wear", 1.0) > 0.5);
                let fr = if n("ball", 0.0) > 0.5 { pressed::packed(&q.mesh, *s as u32, 0.5) } else { bloom_core::body::skeleton::Frames::solve(&q.mesh.rest, &Default::default()) };
                let mut sk = pressed::skins(&q.mesh, &q.face, &fr);
                let (mid, half) = room(corners(&sk));
                for s in &mut sk { for p in &mut s.pos { *p -= mid; } }
                let sk = sk.map(|s| s.finer(n("fine", 0.03)).0);
                for (kk, k) in lines.iter().enumerate() {
                    let p = bloom_mill::squash::Press { heat: 1.0, line: -half.y + k * half.y * 2.0, ..bloom_mill::squash::Press::on(&bloom_mill::squash::Far { half: half * 1.01, ..Default::default() }, Vec3::new(half.x + 0.35, half.y * 1.01, half.z + 0.35), 0.0, *s) };
                    let now: Vec<Skin> = sk.iter().map(|s| Skin { pos: s.pos.iter().map(|v| if *k > 0.0 { p.inside(*v) } else { *v }).collect(), tint: s.pos.iter().zip(&s.tint).map(|(v, t)| { let k = ((p.line - v.y) * 9.0).clamp(0.0, 1.0); std::array::from_fn(|i| (t[i] as f32 * (1.0 - 0.8 * k)) as u8) }).collect(), ..s.clone() }).collect();
                    for (y, yaw) in yaws.iter().enumerate() {
                        let eye = Eye { fov: 30.0, ..Eye::round(Vec3::ZERO, *yaw, n("pitch", 14.0), half.y * n("far", 5.0)) };
                        let mut p = draw((w * 2, h * 2), &eye, &Light::hall(), [0.02, 0.012, 0.008], &now.iter().collect::<Vec<_>>()).half();
                        p.note(3, 3, &format!("{} {:?} {} {k}", i, c, m), 1);
                        out.stamp(&p, (kk * yaws.len() + y) as i32 * w, i as i32 * h);
                    }
                }
            }
            std::fs::write(words[1], out.png()).unwrap();
        }
        _ => panic!("what?"),
    }
}
