//! For looking at the great machines as they stand in a house (`docs/systems/great-machines.md`): several of them on one beat, with somebody beside them for size, or from so far off that only the outline is left.
//!
//!   great out.png <id>[:long][@x,y,z[,deg]][#option|-] .. [seed=1] [beat=0: on which beat it begins] [t=0.5,2,4 | n=6] [size=620x520] [cols=3] [yaw=] [pitch=] [far=] [at=x,y,z] [fov=45]
//!         [doll=nan] [has=63] [tall=1.65] [much=] [place=] [state=] [awake=1] [cruel=] [fight=] [heads=nan,basic] [beside=x,y,z,deg;..] [house=0] [variant=0] [light=works|plain|mill] [grain=0.13] [near=-999] [wall=]
//!
//!   great out.png tower:1@6,0,0#brick tower:2@-6,0,0#- beside=1,0,-6,20
//!
//! `#-`: nobody is in it. Whoever goes through the rolls is a bar before they are bitten, and flat afterwards. Dolls as for `mill`: `$DOLLS`.

use bloom_mill::bale::Form;
use bloom_mill::body::{Body, Figure, Held, Part, J};
use bloom_mill::doll::Doll;
use bloom_mill::draw::*;
use bloom_mill::rig::{Frame, Pose, Rig, Spot, Vert};
use bloom_mill::score::{Deed, Score, What, BEAT};
use bloom_mill::squash::{self, Far, Press};
use bloom_mill::station::{self, stand, tower, Clocks, Job, Make, Mind, Now, Spec};
use bloom_mill::fly;
use glam::{Affine3A, Quat, Vec3};
use std::collections::HashMap;

/// One of them, and who is in it.
struct Placed<'a> {
    make: &'a Make,
    spec: Spec,
    rig: Rig,
    at: Affine3A,
    score: Option<Score>,
    job: Job,
    far: Far,
    /// as they are when they come, and once it has been done: for whoever is a thing already
    forms: Vec<Rig>,
    when: f32,
    heads: Vec<Rig>,
}
struct Hands {
    beat: f64,
    state: f32,
    near: f32,
    eyes: Vec3,
}

impl Placed<'_> {
    fn moment(&self, h: &Hands, fig: &Figure, t: f32) -> (Pose, Frame, Vec<Body>, Vec<Held>) {
        let mut p = self.rig.still();
        (p.now, p.rate) = (t, 1.0);
        let back = self.at.inverse();
        let mut now = Now { clock: t, run: t, rate: 1.0, t: self.score.as_ref().map(|_| t), eyes: Some(back.transform_point3(h.eyes)), mood: 0.2, awake: 1.0, seed: self.job.seed as u32, state: h.state, beat: h.beat + (t / bloom_mill::score::BEAT) as f64, clocks: Clocks { near: h.near, stare: -999.0, lost: -999.0, empty: -999.0, ..Default::default() }, ..Default::default() };
        now.heads = [Mind { there: true, on: true, size: Vec3::new(0.17, 0.24, 0.20), class: 1, ..Default::default() }; 6];
        (self.make.habit)(&self.rig, &self.spec, &mut p, &now);
        if let Some(s) = &self.score { s.pose(&mut p, t); }
        let mut who = vec![Body::default()];
        let mut f = self.rig.solve(&p, &who);
        let mut held = vec![];
        for _ in 0..4 {
            held = self.score.as_ref().map(|s| s.held(&self.rig, &p, &f, &who, t)).unwrap_or_default();
            let has = self.score.as_ref().map_or(fig.has, |s| s.left(fig.has, t));
            who = held.iter().map(|h| Figure { has, ..fig.clone() }.pose(h, t)).collect();
            f = self.rig.solve(&p, &who);
        }
        (p, f, who, held)
    }
}
/// Whatever of a machine goes through whoever is in it: which part of it, through what of them, and from when to when. What they are held by is among it, and is left to whoever reads that.
fn through(p: &Placed, hands: &Hands, fig: &Figure) {
    const STEP: f32 = 0.1;
    let Some(s) = &p.score else { return };
    let mut found: std::collections::BTreeMap<(String, &str), Vec<f32>> = Default::default();
    for i in 0..(s.long / STEP) as usize {
        let t = i as f32 * STEP;
        let (_, f, who, held) = p.moment(hands, fig, t);
        for (b, h) in who.iter().zip(&held) {
            if h.block > 0.0 || h.iron.is_some() || h.crush.as_ref().is_some_and(|c| c.fill > 0.01) { continue; }
            let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
            let (at, has) = (|j: J| Vec3::from(b.at[j as usize].translation), |q: Part| b.has & q.bit() != 0);
            let on = |j: J, x: f32, y: f32, z: f32| b.at[j as usize].transform_point3(Vec3::new(x, y, z));
            // ---- what they are made of, as a few lines: the trunk and the head have some width, and what they wear hangs round their legs
            let mut lines: Vec<(&str, Vec3, Vec3)> = vec![];
            if has(Part::Torso) {
                for o in [-0.11f32, 0.0, 0.11] { lines.push(("trunk", on(J::Seat, o, 0.0, 0.0), on(J::Chest, o, 0.08, 0.0))); }
                for (x, z) in [(0.20f32, 0.0f32), (-0.20, 0.0), (0.0, 0.20), (0.0, -0.20)] { lines.push(("skirt", on(J::Seat, x * 0.6, 0.0, z * 0.6), on(J::Seat, x, -0.38, z))); }
            }
            if has(Part::Head) { for o in [-0.13f32, 0.13] { lines.push(("head", on(J::Head, o, -0.13, 0.0), on(J::Head, -o, 0.13, 0.0))); lines.push(("head", on(J::Head, 0.0, o, -0.13), on(J::Head, 0.0, -o, 0.13))); } }
            for (q, name, j) in [(Part::ArmL, "arm", [J::ShoulderL, J::ElbowL, J::WristL]), (Part::ArmR, "arm", [J::ShoulderR, J::ElbowR, J::WristR]), (Part::LegL, "leg", [J::HipL, J::KneeL, J::AnkleL]), (Part::LegR, "leg", [J::HipR, J::KneeR, J::AnkleR])] {
                if has(q) { lines.push((name, at(j[0]), at(j[1]))); lines.push((name, at(j[1]), at(j[2]))); }
                if has(q) && !q.arm() { lines.push(("shoe", at(j[2]), on(j[2], 0.0, -0.07, -0.10))); }
            }
            let (lo, hi) = lines.iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), l| (a.min(l.1).min(l.2), z.max(l.1).max(l.2)));
            let spot = |k: u32| { let v = &p.rig.verts[k as usize]; f.bones[v.bone as usize].transform_point3(v.p) };
            for c in p.rig.idx.chunks_exact(3).chain(p.rig.open.chunks_exact(3)) {
                let (a, u, w) = (spot(c[0]), spot(c[1]), spot(c[2]));
                if a.min(u).min(w).cmpgt(hi).any() || a.max(u).max(w).cmplt(lo).any() { continue; }
                for (name, from, to) in &lines {
                    let (way, e1, e2) = (*to - *from, u - a, w - a);
                    let n = way.cross(e2);
                    let det = e1.dot(n);
                    if det.abs() < 1e-9 { continue; }
                    let (d, k) = (*from - a, 1.0 / det);
                    let (x, r) = (d.dot(n) * k, d.cross(e1));
                    let (y, z) = (way.dot(r) * k, e2.dot(r) * k);
                    if x >= 0.0 && y >= 0.0 && x + y <= 1.0 && (0.0..=1.0).contains(&z) {
                        let v = found.entry((p.rig.bones[p.rig.verts[c[0] as usize].bone as usize].name.clone(), name)).or_default();
                        if v.last() != Some(&t) { v.push(t); }
                    }
                }
            }
        }
    }
    let mut v: Vec<_> = found.into_iter().collect();
    v.sort_by_key(|q| std::cmp::Reverse(q.1.len()));
    for ((part, what), at) in v { println!("   {part} through their {what}: {:.1} s, {:.1} to {:.1}", at.len() as f32 * STEP, at[0], at[at.len() - 1]); }
}
/// Whoever has their neck bent farther than a neck goes: which way, how far at the most, and from when to when; and what they look at meanwhile, seen from their neck.
fn necks(p: &Placed, hands: &Hands, fig: &Figure) {
    const STEP: f32 = 0.1;
    let Some(s) = &p.score else { return };
    let mut found: std::collections::BTreeMap<&str, (f32, Vec<f32>, Option<Vec3>)> = Default::default();
    for i in 0..(s.long / STEP) as usize {
        let t = i as f32 * STEP;
        let (_, _, who, held) = p.moment(hands, fig, t);
        for (b, h) in who.iter().zip(&held) {
            if h.block > 0.0 || h.iron.is_some() || h.neck || h.crush.as_ref().is_some_and(|c| c.fill > 0.01) || b.has & Part::Head.bit() == 0 || b.has & Part::Torso.bit() == 0 { continue; }
            let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
            let (chest, head) = (b.at[J::Chest as usize], b.at[J::Head as usize]);
            let own = |v: Vec3| chest.inverse().transform_vector3(head.transform_vector3(v)).normalize_or(v);
            let (up, face) = (own(Vec3::Y), own(Vec3::NEG_Z));
            let nods = (-up.z).atan2(up.y).to_degrees();
            let turns = if face.y.abs() < 0.8 { face.x.atan2(-face.z).to_degrees() } else { 0.0 };
            for (name, by, most) in [("to the front", nods, 62.0), ("to the back", -nods, 55.0), ("round", turns.abs(), 88.0)] {
                if by < most { continue; }
                let v = found.entry(name).or_insert((0.0, vec![], None));
                if v.0 < by { v.0 = by; v.2 = h.sees.map(|s| chest.inverse().transform_vector3(s - Vec3::from(b.at[J::Neck as usize].translation))); }
                v.1.push(t);
            }
        }
    }
    for (name, (by, at, sees)) in found { println!("   neck {by:.0} degrees {name}: {:.1} s, {:.1} to {:.1}, looking at {}", at.len() as f32 * STEP, at[0], at[at.len() - 1], sees.map_or("nothing".into(), |s| format!("{:.1} {:.1} {:.1}", s.x, s.y, s.z))); }
}
fn moved(r: &Rig, x: Affine3A) -> Rig {
    let mut r = r.clone();
    for v in &mut r.verts { (v.p, v.n) = (x.transform_point3(v.p), x.transform_vector3(v.n)); }
    r
}
/// A machine as the game shows it from far off (`coarse.rs`): without whatever is finer than so much.
fn coarse(r: &mut Rig, grain: f32) {
    let (at, part): (Vec<Vec3>, Vec<u16>) = r.verts.iter().map(|v| (v.p, v.bone)).unzip();
    let was = r.verts.clone();
    let c = bloom_mill::coarse::coarse(&at, &part, &r.idx, grain);
    r.verts = c.at.iter().zip(&c.was).map(|(p, w)| Vert { p: *p, ..was[*w as usize] }).collect();
    r.idx = c.idx;
    r.open.clear();
    println!("   and from afar: {} triangles", r.idx.len() / 3);
}
/// Somebody who stands there.
fn stands(d: &Doll, at: Vec3, deg: f32) -> Rig {
    let b = &d.figure.build;
    let x = Affine3A::from_rotation_translation(Quat::from_rotation_y(deg.to_radians()), at);
    let mut h = Held { seat: x * Affine3A::from_translation(b.pos(J::Seat)), fight: 0.05, floor: Some(at.y), sees: Some(x.transform_point3(Vec3::new(0.0, 2.4, -6.0))), ..Default::default() };
    for j in [J::AnkleL, J::AnkleR] { h.pins.push((j, x.transform_point3(b.pos(j)), 1.0)); }
    d.rig(&d.figure.pose(&h, 0.0), None)
}
/// A thing that somebody has become: its middle is nought, and the face looks out in front.
fn thing(d: &Doll, has: u8, half: Vec3, flat: bool) -> Rig {
    let b = &d.figure.build;
    let (ball, form) = if flat { (squash::laid_out(b, has, Affine3A::from_translation(b.pos(J::Seat) - Vec3::Y * b.tall * 0.5)), Form::Plate) } else { (squash::folded(b, has, Affine3A::from_translation(Vec3::new(0.0, 0.05, 0.10))), Form::Block) };
    d.baled(&ball, half, form, 7)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.split(',').next()).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |s: &str| -> Vec<f32> { s.split(',').filter_map(|v| v.parse().ok()).collect() };
    let dir = std::env::var("DOLLS").unwrap_or_else(|_| "dolls".into());
    let load = |d: &str| Doll::load(&format!("{dir}/{d}.doll")).unwrap_or_else(|| panic!("there is no doll called {d:?} in {dir:?}"));
    let doll = load(o.get("doll").copied().unwrap_or("nan"));
    let fine = doll.finer(0.04);
    let mut fig = doll.figure.clone();
    fig.has = n("has", 63.0) as u8;
    // (somebody of another height, `tall=2.4`: right in every joint, for `through` and `high`; drawn they look like a doll that has been pulled)
    if o.contains_key("tall") { fig = Figure { has: fig.has, ..Figure::new(n("tall", 1.65)) }; }
    let hands = Hands { beat: n("beat", 0.0) as f64 + 4096.0, state: n("state", 0.0), near: n("near", -999.0), eyes: Vec3::new(1.5, 1.6, -9.0) };
    let grain = n("grain", 0.0);
    let heads: Vec<Doll> = o.get("heads").copied().unwrap_or("basic,nan_grey").split(',').map(load).collect();
    let mut all: Vec<Placed> = words[1..].iter().map(|w| {
        let (w, option) = w.split_once('#').unwrap_or((w, "0"));
        let (w, at) = w.split_once('@').map_or((w, vec![]), |(w, p)| (w, list(p)));
        let (id, long) = w.split_once(':').map_or((w, 1.0), |(w, l)| (w, l.parse().expect("a number")));
        let make = station::by_id(id).unwrap_or_else(|| panic!("there is no {id:?}"));
        let spec = Spec { long, house: n("house", 0.0) as u8, variant: n("variant", 0.0) as u8 };
        let mut rig = make.rig(&spec);
        let q = |i: usize| at.get(i).copied().unwrap_or(0.0);
        let x = Affine3A::from_rotation_translation(Quat::from_rotation_y(q(3).to_radians()), Vec3::new(q(0), q(1), q(2)));
        let option = option.parse().ok().or_else(|| make.option(option));
        let block = id == "stand";
        let job = Job { option: option.unwrap_or(0), seed: n("seed", 1.0) as u64, has: if block { 3 } else { fig.has }, tall: if block { 1.0 } else { n("tall", fig.build.tall) }, grade: 4, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.6), much: n("much", 0.5), place: n("place", 0.0) as _, beat: n("beat", 0.0) as u32, at: Vec3::new(0.6, 1.6, -7.0), ..Default::default() };
        let score = option.map(|_| (make.score)(&rig, &spec, &job));
        let (lo, hi) = rig.bounds();
        println!("{}: {} triangles, {} parts, {} arms, {} lamps, painting {}x{}, {:.1} x {:.1} x {:.1} m; {:.1} beats", make.name, rig.triangles(), rig.bones.len(), rig.arms.len(), rig.lamps.len(), rig.w, rig.h, hi.x - lo.x, hi.y - lo.y, hi.z - lo.z, score.as_ref().map_or(0.0, |s| s.long / bloom_mill::score::BEAT));
        // (what is heard, said and done, and on which beat: `cues=1`)
        if n("cues", 0.0) > 0.5 {
            let mut v: Vec<(f32, String)> = score.iter().flat_map(|s| s.cues.iter()).filter_map(|c| Some((c.t, match c.what { What::Sound(n, ..) => n.trim_start_matches("arm.mill.").to_string(), What::Deed(d) => format!("{d:?}").to_uppercase(), _ => return None }))).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("   {}", v.into_iter().map(|(t, w)| format!("{:.1} {w}", t / BEAT)).collect::<Vec<_>>().join(", "));
        }
        if grain > 0.0 { coarse(&mut rig, grain); }
        let when = score.as_ref().and_then(|s| s.cues.iter().find(|c| matches!(c.what, What::Deed(Deed::Crush(_)))).map(|c| c.t)).unwrap_or(f32::MAX);
        // (as thick as it says; as long as they were, or as the bar was)
        let flat = |thick: f32, k: f32| thing(&fine, 63, Vec3::new(0.30 + 0.03 * k, fig.build.tall * 0.5 * (1.0 + 0.012 * k), thick * 0.5), true);
        let forms = if block { let k = stand::which(&spec) as f32; vec![if k < 1.0 { thing(&fine, 63, tower::comes_out(1, &spec, fig.build.tall), false) } else { flat(stand::lets_in(&spec), k - 1.0) }, flat(stand::lets_out(&spec), k)] } else { vec![] };
        let who = (0..2).filter_map(|i| rig.sockets.iter().find(|s| s.name == format!("neck.{i}")).map(|_| { let d = &heads[i % heads.len()]; d.rig(&d.figure.piece(Part::Head), None) })).collect();
        Placed { make, spec, rig, at: x, score, job, far: Far::of([]), forms, when, heads: who }
    }).collect();
    // ---- how large whoever is pressed is, and how the walls stand in the end: asked once
    for p in &mut all {
        let Some(s) = &p.score else { continue };
        if s.in_the_end(0).is_none() || !p.forms.is_empty() { continue; }
        let (_, _, who, held) = p.moment(&hands, &fig, s.long * 0.999);
        let Some((b, h, c)) = who.first().zip(held.first()).and_then(|(b, h)| h.crush.map(|c| (b, h, c))) else { continue };
        p.far = Press::measure(&c, &fine.corners(&squash::folded(&fig.build, b.has, h.seat)));
    }
    // (how high whoever is in it reaches, at each of the seconds asked for: `high=1 t=..`)
    if n("high", 0.0) > 0.5 {
        for p in &all { for t in o.get("t").map(|v| list(v)).unwrap_or_default() {
            let (_, f, who, held) = p.moment(&hands, &fig, t);
            for (b, h) in who.iter().zip(&held) {
                let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
                let (lo, hi) = fine.corners(&b).into_iter().fold((Vec3::MAX, Vec3::MIN), |(a, z), q| (a.min(q), z.max(q)));
                let jaw = p.rig.bones.iter().position(|b| b.name == "jaw").map(|i| f.bones[i].translation.y);
                println!("   {t:.2}: fold {:.2}, from {lo:.3} to {hi:.3}, head {:.3}, jaw {jaw:?}", h.fold, Vec3::from(b.at[J::Head as usize].translation));
            }
        } }
    }
    if n("through", 0.0) > 0.5 { for p in &all { through(p, &hands, &fig); necks(p, &hands, &fig); } }
    let beside: Vec<Rig> = o.get("beside").map(|v| v.split(';').map(|q| { let q = list(q); stands(&doll, Vec3::new(q[0], q[1], q[2]), q.get(3).copied().unwrap_or(0.0)) }).collect()).unwrap_or_default();
    let long = all.iter().filter_map(|p| p.score.as_ref().map(|s| s.long)).fold(0.0f32, f32::max).max(8.8);
    let times: Vec<f32> = match o.get("t") { Some(v) => list(v), None => { let k = n("n", 6.0) as usize; (0..k).map(|i| long * (i as f32 + 0.35) / k as f32).collect() } };
    let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((620, 520));
    let cols = (n("cols", 3.0) as i32).min(times.len() as i32).max(1);
    let m = all[0].make;
    let to = o.get("at").map(|v| { let v = list(v); Vec3::new(v[0], v[1], v[2]) }).unwrap_or(Vec3::new(0.0, m.view[0], 0.0));
    let eye = Eye { fov: n("fov", 45.0), ..Eye::round(to, n("yaw", m.view[1]), n("pitch", m.view[2]), n("far", m.view[3])) };
    let mut room = match o.get("light").copied() { Some("plain") => Room::plain(), Some("mill") => Room::mill(), _ => Room::works() };
    if let Some(w) = o.get("wall") { room.wall = w.parse().ok(); }
    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let out = std::sync::Mutex::new(Picture::new(w * cols, h * ((times.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..2 { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(t) = times.get(i).copied() else { return };
        let mut room = room.clone();
        let (mut motes, mut dolls) = (vec![], vec![]);
        let all: Vec<(&Placed, Pose, Frame)> = all.iter().map(|q| {
            let (p, f, who, held) = q.moment(&hands, &fig, t);
            for (b, h) in who.iter().zip(&held) {
                if h.block > 0.0 { dolls.push(moved(&q.forms[(t >= q.when) as usize], q.at * h.seat)); continue; }
                if h.iron.is_some() { continue; }
                let b = if h.fold > 0.0 { squash::between(b, &squash::folded(&fig.build, b.has, h.seat), h.fold) } else { b.clone() };
                let fist = h.fist.map(|f| f.unwrap_or(0.0));
                dolls.push(match &h.crush {
                    Some(c) if c.fill > 0.999 => { let r = fine.baled(&squash::folded(&fig.build, b.has, c.room.inverse() * h.seat), q.far.shut, Form::Block, 7); moved(&r, q.at * c.room) }
                    Some(c) => { let p = Press::of(c, 7, Some(q.far)); moved(&fine.rig(&b, Some(&|x| p.at(x))), q.at) }
                    None => { let mut r = doll.rig_with(&b, fist, None); doll.faced(&mut r, &b, h); moved(&r, q.at) }
                });
            }
            for (k, r) in q.heads.iter().enumerate() { let s = q.rig.socket(&format!("neck.{k}")); dolls.push(moved(r, q.at * f.bones[s.bone as usize] * Affine3A::from_translation(s.at))); }
            for (l, k) in q.rig.lamps.iter().zip(&p.lamp) { if *k > 0.01 { room.lights.push((q.at.transform_point3(f.bones[l.bone as usize].transform_point3(l.at)), l.rgb.map(|c| c * k), l.reach)); } }
            // (what flies, and what leaks)
            let mut born = vec![];
            let mut place = |spot: Spot, way: Vec3, at: f32| { let (p, f, w, _) = q.moment(&hands, &fig, at.max(0.0)); let x = q.at * q.rig.frame(spot, &p, &w, &f.bones, 0); (x.translation.into(), x.transform_vector3(way).normalize_or(Vec3::Y)) };
            if n("air", 1.0) > 0.5 {
                if let Some(s) = &q.score { fly::from_score(s, (t - 4.0).max(-1.0), t, 1.0, &mut place, &mut |_| (0.0, 1e3), &mut born); }
                let mut leaks = vec![];
                for k in 0..5 { fly::leaks(&q.rig, 5, t - 6.0 + 1.5 * k as f32, &mut leaks); }
                leaks.dedup_by(|a, b| a.t == b.t && a.at == b.at);
                for (k, e) in leaks.iter().enumerate() { fly::births(e, 900 + k as u64, t - 5.0, t, 1.0, &mut place, &mut |_| (0.0, 1e3), &mut born); }
            }
            motes.extend(fly::shown(&born, t));
            (q, p, f)
        }).collect();
        let lit = [1.0f32];
        let mut rigs: Vec<(&Rig, &Frame, Affine3A, &[f32], &[f32])> = all.iter().map(|(q, p, f)| (&q.rig, f, q.at, &p.heat[..], &p.lamp[..])).collect();
        rigs.extend(dolls.iter().chain(&beside).map(|d| (d, &one, Affine3A::IDENTITY, &[][..], &lit[..])));
        let q = picture(w * 2, h * 2, &eye, &room, &Scene { rigs, loose: vec![], motes });
        let mut q = q.half();
        q.note(4, 4, &format!("{t:.1}  {:.1}", t / bloom_mill::score::BEAT), 2);
        out.lock().unwrap().stamp(&q, i as i32 % cols * w, i as i32 / cols * h);
    }); });
    std::fs::write(words[0], out.into_inner().unwrap().png()).expect("somewhere to write to");
}
