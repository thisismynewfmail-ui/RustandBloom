//! see built|parts|bent out.png [who=nan:0,fem:4,misc:0-5] [how=cube,plate,slag] [seed=1,2] [side= much= lot=] [grade=4 lose= wear=1] [yaw=24,205] ..   (against the laboratory)
#[path = "view.rs"] mod view;
use bloom_mill::bale::Skin;
use bloom_mill::draw::{Eye, Picture};
use glam::{Vec2, Vec3};
use lab::body::build::{build, PersonLook, PersonMesh};
use lab::body::face::{paint, FaceState};
use lab::body::mesh::Surf;
use lab::body::shape::Condition;
use lab::body::wardrobe::{def, Garment, Outfit, Pattern};
use lab::color::Canvas;
use lab::droid::pressed::{self, How};
use lab::droid::{book, code, form, founder, Class, Droid, Lump, Seat};
use lab::rng::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use view::*;

fn skin(s: &Surf, c: &Canvas) -> Skin {
    Skin { pos: s.pos.iter().map(|p| Vec3::from(*p)).collect(), uv: s.uv.iter().map(|u| Vec2::from(*u)).collect(), tint: s.col.clone(), idx: s.idx.clone(), w: c.w, h: c.h, px: c.px.clone() }
}
fn droid(class: Class, model: u8, body: u64, grade: u8, lose: &str) -> (Droid, code::Cast) {
    let mut r = Rng::new(977 + body * 131 + model as u64);
    let mut d = Droid::new(class, model, &mut r);
    for s in lose.split('+').filter_map(Seat::by_name) { d.take(s); }
    let cast = code::Cast::of(&founder(class, &mut r));
    for s in Seat::ALL { if let Some(l) = d.limb_mut(s) { l.grade = grade; cast.stamp(l); } }
    (d, cast)
}
fn look(d: &Droid, cast: code::Cast, wear: bool, body: u64) -> PersonLook {
    let (class, model) = (d.class(), d.head.model as usize);
    let f = form::Figure::of(d, cast, 0.9);
    let mut outfit = Outfit::default();
    if wear && class.wears() {
        let dress = match d.model().art { book::Art::Nan(a) => a.dress, _ => [0x3A4A6A, 0x6A2E34, 0x3C5A40, 0x54452E][body as usize % 4] };
        let ids: &[&str] = if class == Class::Nandroid { &["nanuniform", "lobecap"] } else { [&["shirt", "slacks"][..], &["maiddress"], &["shirt"], &["overalls"]][(body as usize + model) % 4] };
        for id in ids {
            let Some(k) = def(id) else { continue };
            outfit.put(if *id == "lobecap" { Garment::make(k, 1, &mut Rng::new(5)) } else { Garment::named(id, dress, 0xE8E4DC, Pattern::Solid, 1) });
        }
    }
    PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit, seed: 7 + body, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(f)) }
}
#[test]
#[ignore]
fn show_it() {
    let a: Vec<String> = format!("see {}", std::env::var("SEE").unwrap_or_default()).split_whitespace().map(|s| s.to_string()).collect::<Vec<_>>().into_iter().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |k: &str, d: &str| o.get(k).copied().unwrap_or(d).split(',').map(|s| s.to_string()).collect::<Vec<_>>();
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((300, 300));
    let yaws: Vec<f32> = list("yaw", "24,205").iter().map(|v| v.parse().unwrap()).collect();
    let mut cells: Vec<(String, Vec<Skin>)> = vec![];
    let hows: Vec<How> = list("how", "cube").iter().map(|h| How::by_name(h).expect("a way")).collect();
    let lot = o.get("lot").map(|v| v.parse().unwrap());
    let people: Vec<(Class, u8)> = list("who", "nan:0").iter().flat_map(|q| {
        let (c, m) = q.split_once(':').unwrap_or((q, "0"));
        let class = Class::by_name(c).expect("a class");
        let ms: Vec<u8> = if m == "all" { (0..book::models(class).len() as u8).collect() } else if let Some((a, b)) = m.split_once('-') { (a.parse().unwrap()..=b.parse().unwrap()).collect() } else { vec![m.parse().unwrap()] };
        ms.into_iter().map(|m| (class, m)).collect::<Vec<_>>()
    }).collect();
    let grade = n("grade", 4.0) as u8;
    match words[0] {
        "built" => for (c, m) in &people { for l in list("lose", "") { for how in &hows { for s in list("seed", "1") {
            let (mut d, cast) = droid(*c, *m, n("body", 1.0) as u64, grade, &l);
            d.press(*how, Vec3::new(n("side", 0.0), n("high", n("side", 0.0)), n("side", 0.0)), n("much", 0.5), s.parse().unwrap(), 0.0, 0);
            if let Some(q) = &mut d.pressed { q.lot = lot; }
            let p = look(&d, cast, n("wear", 1.0) > 0.5, 1);
            let t = std::time::Instant::now();
            let q: PersonMesh = build(&p);
            let e = t.elapsed().as_millis();
            let (lo, hi) = q.body.pos.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(Vec3::from(*p)), b.max(Vec3::from(*p))));
            println!("{} | {} | {:?} | {} triangles, sheet {}x{}, {} ms | {:.2} {:.2} {:.2} .. {:.2} {:.2} {:.2} | eyes {:?}", d.describe(), d.mass(), how, q.body.idx.len() / 3, q.atlas.w, q.atlas.h, e, lo.x, lo.y, lo.z, hi.x, hi.y, hi.z, q.face.pos.iter().map(|p| p[1]).sum::<f32>() / q.face.pos.len().max(1) as f32 / hi.y);
            cells.push((format!("{c:?} {m} {l}"), vec![skin(&q.body, &q.atlas), skin(&q.face, &paint(&q.look, &FaceState::default()))]));
        } } } },
        "parts" => for how in &hows { for s in list("seed", "1") {
            // (`of=arm:4,torso:1,head:1`)
            let mut v: Vec<Lump> = vec![];
            for (i, q) in list("of", "torso:1").iter().enumerate() {
                let (seat, k) = q.split_once(':').unwrap_or((q, "1"));
                for j in 0..k.parse::<usize>().unwrap() {
                    let (c, m) = people[(i + j) % people.len()];
                    let (mut d, _) = droid(c, m, (j + i * 7) as u64 + s.parse::<u64>().unwrap() * 13, grade, "");
                    if seat == "head" { v.push(Lump::from(d.head)); continue; }
                    let seat = match seat { "arm" => [Seat::ArmL, Seat::ArmR][j % 2], "leg" => [Seat::LegL, Seat::LegR][j % 2], "trunk" => { for l in Seat::LIMBS { d.take(l); } Seat::Torso } _ => Seat::Torso };
                    if let Some(l) = d.take(seat) { v.push(l); }
                }
            }
            let t = std::time::Instant::now();
            let q = pressed::of_parts(&v, *how, n("side", 0.0), s.parse().unwrap(), lot);
            println!("{:?}: {} pieces, {:.0} kg, {} triangles, {} ms, {:?}; {}", how, v.len(), v.iter().map(|l| l.mass()).sum::<f32>(), q.body.idx.len() / 3, t.elapsed().as_millis(), q.hi * 2.0, Lump::pressed(&v, *how).map_or(String::new(), |l| l.label()));
            cells.push((format!("{how:?} {s}"), vec![skin(&q.body, &q.atlas)]));
        } },
        _ => panic!("what?"),
    }
    let per = (n("per", 6.0) as usize).max(1);
    let rows = cells.len().div_ceil(per);
    let mut out = Picture::new(w * (per.min(cells.len()) * yaws.len()) as i32, h * rows as i32, [0, 0, 0, 255]);
    for (i, (name, v)) in cells.iter().enumerate() {
        let (lo, hi) = v.iter().flat_map(|s| s.idx.iter().map(|i| s.pos[*i as usize])).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        for (k, yaw) in yaws.iter().enumerate() {
            let eye = Eye { fov: 30.0, ..Eye::round(mid, *yaw, n("pitch", 22.0), half.length() * n("far", 4.9)) };
            let mut p = draw((w * 2, h * 2), &eye, &Light::hall(), [0.02, 0.012, 0.008], &v.iter().collect::<Vec<_>>()).half();
            p.note(3, 3, name, 1);
            out.stamp(&p, ((i % per) * yaws.len() + k) as i32 * w, (i / per) as i32 * h);
        }
    }
    std::fs::write(words[1], out.png()).unwrap();
}
