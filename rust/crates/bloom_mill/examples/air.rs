//! Everything that flies, on one sheet: each word of a score by itself, so long after it began.
//!   air out.png [t=0.15,0.8,2.2] [much=1] [only=Pour,Steam] [size=300x330] [far=3.4]
//! Or a whole hall with a furnace, a pit, a ladle that spits, presses, two machines and somebody in one of them, as the game has it (`bloom_godot/src/mill_hall.rs`):
//!   air hall out.png [size=1000x570] [cam=x,y,z:x,y,z:fov;..] [cols=2] [t0=20] [t1=8] [thick=.016] [eye=1.3] [fine=0]
use bloom_mill::draw::*;
use bloom_mill::fly;
use bloom_mill::kit::Bench;
use bloom_mill::rig::{Rig, Spot};
use bloom_mill::score::{Fx, Score};
use bloom_mill::stuff as S;
use glam::{Affine3A, Vec3};

/// The hall, in its own metres: 33 wide, 19 high, 37 deep.
fn hall_rig() -> Rig {
    let mut k = Bench::new(9);
    let (w, h, d) = (33.0f32, 19.0f32, 37.0f32);
    // walls, floor, roof: sheets of plate from inside, brick below
    let wall = |k: &mut Bench, a: Vec3, b: Vec3, up: f32, n: Vec3, m| { let e = (b - a) / 6.0; for i in 0..6 { let p = a + e * i as f32; k.quad([p + Vec3::Y * up, p, p + e, p + e + Vec3::Y * up], Some(n), m); } };
    for (a, b, n) in [(Vec3::new(1.0, 1.0, d - 1.0), Vec3::new(w - 1.0, 1.0, d - 1.0), Vec3::NEG_Z), (Vec3::new(1.0, 1.0, 1.0), Vec3::new(1.0, 1.0, d - 1.0), Vec3::X), (Vec3::new(w - 1.0, 1.0, 1.0), Vec3::new(w - 1.0, 1.0, d - 1.0), Vec3::NEG_X), (Vec3::new(1.0, 1.0, 1.0), Vec3::new(w - 1.0, 1.0, 1.0), Vec3::Z)] {
        wall(&mut k, a, b, 4.0, n, S::FIREBRICK.lit(0.8));
        wall(&mut k, a + Vec3::Y * 4.0, b + Vec3::Y * 4.0, 7.0, n, S::PLATE_RUST);
        wall(&mut k, a + Vec3::Y * 11.0, b + Vec3::Y * 11.0, 6.0, n, S::PLATE_DARK);
    }
    for i in 0..6 { for j in 0..6 {
        let (x, z) = (1.0 + i as f32 * 31.0 / 6.0, 1.0 + j as f32 * 35.0 / 6.0);
        let (x1, z1) = (x + 31.0 / 6.0, z + 35.0 / 6.0);
        k.quad([Vec3::new(x, 1.0, z1), Vec3::new(x, 1.0, z), Vec3::new(x1, 1.0, z), Vec3::new(x1, 1.0, z1)], Some(Vec3::Y), S::TREAD);
        k.quad([Vec3::new(x, h - 1.0, z), Vec3::new(x, h - 1.0, z1), Vec3::new(x1, h - 1.0, z1), Vec3::new(x1, h - 1.0, z)], Some(Vec3::NEG_Y), S::PLATE_DARK);
    } }
    for z in [3.5f32, 9.5, 15.5, 21.5, 27.5, 33.5] {
        for x in [1.5, w - 1.5] { k.stand([x, 1.0, z], [1.0, 17.0, 1.0], S::BLACK_IRON); }
        k.cube([w * 0.5, h - 1.5, z], [31.0, 1.0, 1.0], S::RUSTED);
    }
    for x in [13.5, 20.5] {
        k.cube([x, h - 2.5, d * 0.5], [1.0, 1.0, 35.0], S::PLATE_RUST);
        k.stand([x, 1.0, 15.5], [0.9, 15.0, 0.9], S::BLACK_IRON);
    }
    // the furnace and its mouth
    k.cube([11.9, 5.0, 32.0], [3.8, 8.0, 7.9], S::PLATE_DARK);
    k.cube([21.1, 5.0, 32.0], [3.8, 8.0, 7.9], S::PLATE_DARK);
    k.cube([16.5, 6.9, 32.0], [5.4, 4.2, 7.9], S::FIREBRICK);
    k.cube([16.5, 13.4, 32.2], [9.2, 9.0, 7.0], S::RUSTED);
    k.cube([16.5, 1.4, 31.0], [5.4, 0.8, 4.4], S::MOLTEN);
    k.quad([Vec3::new(13.8, 4.9, 33.0), Vec3::new(13.8, 1.0, 33.0), Vec3::new(19.2, 1.0, 33.0), Vec3::new(19.2, 4.9, 33.0)], Some(Vec3::NEG_Z), S::MOLTEN);
    k.beam([13.4, 1.25, 27.4], [19.6, 1.25, 27.4], 0.5, 0.5, S::BLACK_IRON);
    k.beam([13.5, 5.1, 27.8], [19.5, 5.1, 27.8], 0.5, 0.6, S::HAZARD);
    // the pit
    for (a, b) in [([3.4, 1.3, 18.4], [10.6, 1.3, 18.4]), ([3.4, 1.3, 25.6], [10.6, 1.3, 25.6]), ([3.4, 1.3, 18.4], [3.4, 1.3, 25.6]), ([10.6, 1.3, 18.4], [10.6, 1.3, 25.6])] { k.beam(a, b, 0.8, 0.7, S::BLACK_IRON); }
    for i in 0..2 { for j in 0..2 { let (x, z) = (4.0 + i as f32 * 3.0, 19.0 + j as f32 * 3.0); k.quad([Vec3::new(x, 1.06, z + 3.0), Vec3::new(x, 1.06, z), Vec3::new(x + 3.0, 1.06, z), Vec3::new(x + 3.0, 1.06, z + 3.0)], Some(Vec3::Y), S::MOLTEN); } }
    // the walk at the left, two presses at the right
    k.cube([2.4, 7.4, d * 0.5], [2.8, 0.25, 35.0], S::IRON);
    k.beam([3.8, 8.5, 1.0], [3.8, 8.5, 36.0], 0.08, 0.08, S::STEEL);
    k.row([3.8, 7.4, 2.0], [3.8, 7.4, 35.0], 12, |k, _| { k.beam([0.0, 0.0, 0.0], [0.0, 1.1, 0.0], 0.08, 0.08, S::IRON); });
    for z in [10.5f32, 19.5] {
        for s in [-2.0, 2.0] { k.stand([28.5, 1.0, z + s], [4.0, 9.0, 1.0], S::PLATE_RUST); }
        k.stand([28.0, 9.0, z], [5.6, 6.0, 5.0], S::RUSTED).panel(bloom_mill::kit::F::Sides, 0.4);
        k.stand([28.2, 1.0, z], [4.6, 2.0, 3.0], S::BLACK_IRON);
        k.stand([27.4, 3.0, z], [2.6, 0.4, 2.6], S::EMBER);
        k.tube([28.0, 3.9, z], [28.0, 9.2, z], 0.8, 12, S::ROD);
        k.stand([28.0, 3.55, z], [3.4, 0.7, 2.8], S::BLACK_IRON);
    }
    // the ladle on its chains
    k.vessel([17.5, 10.0, 19.5], &[[1.2, 0.0], [1.7, 0.6], [1.75, 2.8]], 0.18, 12, S::RUSTED, S::MOLTEN);
    k.tube([17.5, 12.2, 19.5], [17.5, 12.4, 19.5], 1.5, 12, S::MOLTEN);
    for x in [15.9, 19.1] { k.beam([x, 12.4, 19.5], [x, 17.6, 19.5], 0.16, 0.16, S::BLACK_IRON); }
    for q in LAMPS { k.beam([q[0], q[1] + 0.4, q[2]], [q[0], 17.6, q[2]], 0.05, 0.05, S::BLACK_IRON); k.lathe([q[0], q[1] + 0.45, q[2]], [0.0, -1.0, 0.0], &[[0.06, 0.0], [0.40, 0.35]], 10, S::ENAMEL_GREEN); k.tube([q[0], q[1] + 0.12, q[2]], [q[0], q[1] - 0.04, q[2]], 0.2, 8, S::LAMP_AMBER); }
    Rig::of(k)
}
const LAMPS: [[f32; 3]; 4] = [[6.5, 9.0, 7.5], [24.5, 8.0, 5.5], [12.5, 8.0, 25.5], [22.5, 9.0, 24.5]];

fn hall(a: &[String]) {
    use bloom_mill::doll::Doll;
    use bloom_mill::hall::{Cone, Haze, Hearth};
    use bloom_mill::score::Emit;
    use bloom_mill::station::{self, Job, Now, Spec};
    use glam::Quat;
    let get = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).map(|s| s.to_string());
    let n = |k: &str, d: f32| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (w, h) = get("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((1000, 570));
    let house = hall_rig();
    let hf = house.solve(&house.still(), &[]);
    let v = Vec3::new;
    let fires = [Hearth { at: v(16.5, 2.9, 26.8), reach: 38.0, power: 1.5, seed: 1, ..Default::default() }, Hearth { at: v(17.3, 14.0, 19.4), reach: 28.0, power: 0.85, seed: 2, ..Default::default() }, Hearth { at: v(7.0, 2.0, 22.0), reach: 22.0, power: 0.70, seed: 3, ..Default::default() }, Hearth { at: v(25.7, 3.5, 10.5), reach: 13.0, power: 0.30, seed: 4, ..Default::default() }];
    let ember = [14.0, 7.0, 2.0];
    let mut blocks = vec![(v(16.5, 2.5, 28.0), ember), (v(14.5, 2.5, 28.0), ember), (v(18.5, 2.5, 28.0), ember), (v(5.0, 1.5, 20.0), [11.0, 5.0, 1.0]), (v(9.0, 1.5, 24.0), [11.0, 5.0, 1.0]), (v(9.0, 1.5, 20.0), [11.0, 5.0, 1.0]), (v(5.0, 1.5, 24.0), [11.0, 5.0, 1.0]), (v(27.0, 3.5, 10.5), ember), (v(27.0, 3.5, 19.5), ember), (v(17.5, 13.0, 19.5), [11.0, 5.0, 1.0])];
    blocks.extend(LAMPS.iter().map(|q| (Vec3::from(*q), [15.0, 11.0, 6.0])));
    // whatever burns, smokes and spits there all the while
    let mut born = vec![];
    let vent = |p: Vec3, way: Vec3, what: Fx, much: f32| Emit { t: -30.0, long: 90.0, what, at: Spot::At(p), way: way.normalize(), much };
    let vents = [
        vent(v(15.2, 2.1, 29.2), v(0.0, 1.0, -0.55), Fire, 9.0), vent(v(16.6, 2.0, 28.9), v(0.0, 1.0, -0.6), Fire, 11.0), vent(v(18.0, 2.1, 29.4), v(0.0, 1.0, -0.5), Fire, 8.0), vent(v(16.5, 3.6, 28.0), v(0.0, 0.5, -1.0), Embers, 2.4), vent(v(16.5, 4.6, 27.8), v(0.0, 1.0, -0.35), Smoke, 3.0),
        vent(v(17.5, 13.1, 19.5), v(-0.3, 1.0, -0.1), Fire, 13.0), vent(v(17.0, 13.0, 19.0), v(-0.6, 1.0, -0.4), Embers, 3.0), vent(v(16.2, 12.9, 18.4), v(-0.6, 0.7, -0.5), Slag, 0.9), vent(v(17.8, 13.6, 19.5), v(0.2, 1.0, 0.0), Smoke, 3.5),
        vent(v(7.0, 1.3, 21.5), v(0.0, 1.0, 0.0), Embers, 1.6), vent(v(6.0, 1.4, 22.5), v(0.1, 1.0, 0.0), Smoke, 2.0), vent(v(30.8, 4.2, 25.5), v(-1.0, 0.25, -0.2), Steam, 1.6),
    ];
    for (i, e) in vents.iter().enumerate() { fly::births(e, i as u64 * 91 + 5, 10.0, 20.0, 1.0, &mut |q, w, _| (match q { Spot::At(p) => p, _ => Vec3::ZERO }, w), &mut |_| (1.0, 18.0), &mut born); }
    let mut motes = fly::shown(&born, 20.0);
    // two machines at work, and somebody in the one of them
    let dolls = std::env::var("DOLLS").unwrap_or_else(|_| "/tmp/claude-0/s/988394540130/scratchpad/mill/dolls".into());
    let doll = Doll::load(&format!("{dolls}/nan.doll"));
    let mut kept = vec![];
    let mut lamps = vec![];
    for (i, (id, at, t)) in [("undoer", v(22.0, 1.0, 11.5), n("t0", 20.0)), ("cuber", v(9.0, 1.0, 11.0), n("t1", 6.0))].into_iter().enumerate() {
        let m = station::by_id(id).unwrap();
        let spec = Spec::default();
        let rig = m.rig(&spec);
        let s = (m.score)(&rig, &spec, &Job { option: n("option", 1.0) as u8 * (i == 0) as u8, seed: 1 + i as u64, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.7, much: 0.5, ..Default::default() });
        let fig = doll.as_ref().map(|d| d.figure.clone()).unwrap_or_else(|| bloom_mill::body::Figure::new(1.65));
        let stood = |t: f32| {
            let mut p = rig.still();
            (p.now, p.rate) = (t, 1.0);
            (m.habit)(&rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: Some(t), seed: 1, awake: 1.0, ..Default::default() });
            s.pose(&mut p, t);
            let (mut f, mut who) = (rig.solve(&p, &[]), vec![]);
            for _ in 0..3 { who = s.held(&rig, &p, &f, &who, t).iter().map(|h| fig.pose(h, t)).collect(); f = rig.solve(&p, &who); }
            (p, f, who)
        };
        let (p, f, who) = stood(t);
        let x = Affine3A::from_rotation_translation(Quat::IDENTITY, at);
        for q in fly::all(&s, t, &mut |q, w, t| { let (p, f, who) = stood((t * 15.0).round() / 15.0); let x = rig.frame(q, &p, &who, &f.bones, 0); (x.translation.into(), x.transform_vector3(w)) }) { motes.push(Mote { p: q.p + at, q: q.q + at, ..q }); }
        for (l, k) in rig.lamps.iter().zip(&p.lamp) { lamps.push((f.bones[l.bone as usize].transform_point3(l.at) + at, l.rgb.map(|c| c * k), l.reach)); }
        let body = if s.held(&rig, &p, &f, &who, t).first().is_some_and(|h| h.crush.is_none()) { doll.as_ref().zip(who.first()).map(|(d, b)| d.rig(b, None)) } else { None };
        kept.push((rig, f, p, x, body));
    }
    let by = doll.as_ref().map(|d| d.rig(&d.figure.pose(&bloom_mill::body::Held { seat: Affine3A::from_rotation_translation(Quat::from_rotation_y(1.2), v(14.2, 1.0 + d.figure.build.pos(bloom_mill::body::J::Seat).y, 14.5)), ..Default::default() }, 0.0), None));
    let one = bloom_mill::rig::Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let mut rigs = vec![(&house, &hf, Affine3A::IDENTITY, &[][..], &[][..])];
    for (r, f, p, x, b) in &kept { rigs.push((r, f, *x, &p.heat[..], &p.lamp[..])); if let Some(b) = b { rigs.push((b, &one, *x, &[][..], &[][..])); } }
    if let Some(b) = &by { rigs.push((b, &one, Affine3A::IDENTITY, &[][..], &[][..])); }
    let haze = Haze { lo: v(1.0, 1.0, 1.0), hi: v(32.0, 18.0, 36.0), thick: n("thick", Haze::default().thick), roof: n("roof", 0.05), hangs: 5.0, glow: n("glow", Haze::default().glow), ..Default::default() };
    let room = Room { floor: false, wall: None, lights: lamps, hall: Some(Hall { blocks, fires: fires.iter().map(|h| (*h, h.gain(3.0, false))).collect(), glims: vec![], haze, lamps: LAMPS.iter().map(|q| Cone { at: Vec3::from(*q) - Vec3::Y * 0.05, way: Vec3::NEG_Y, hue: [1.0, 0.70, 0.30], power: n("lamp", 1.1), reach: 6.5, wide: 0.52 }).collect(), eye: n("eye", 1.3) }), ..Room::plain() };
    let cams = get("cam").unwrap_or("15.5,3.4,3.0:16.5,5.2,22:72;9.5,2.7,15.0:21.5,3.2,15.5:62;4.6,2.7,12.6:11.0,5.4,26.0:74;2.0,8.7,30.0:20,4.0,12:70".into());
    let cams: Vec<&str> = cams.split(';').collect();
    let cols = (n("cols", 2.0) as i32).min(cams.len() as i32).max(1);
    let mut out = Picture::new(w * cols, h * ((cams.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]);
    let k = if n("fine", 1.0) > 0.5 { 2 } else { 1 };
    for (i, c) in cams.iter().enumerate() {
        let q: Vec<Vec<f32>> = c.split(':').map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect()).collect();
        let eye = Eye { at: v(q[0][0], q[0][1], q[0][2]), to: v(q[1][0], q[1][1], q[1][2]), fov: q.get(2).map_or(70.0, |f| f[0]) };
        let p = picture(w * k, h * k, &eye, &room, &Scene { rigs: rigs.clone(), loose: vec![], motes: motes.clone() });
        out.stamp(&if k == 2 { p.half() } else { p }, i as i32 % cols * w, i as i32 / cols * h);
    }
    std::fs::write(&a[1], out.png()).expect("somewhere to write to");
}
use Fx::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().is_some_and(|w| w == "hall") { return hall(&a); }
    let get = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).map(|s| s.to_string());
    let n = |k: &str, d: f32| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let times: Vec<f32> = get("t").unwrap_or("0.15,0.9,2.6".into()).split(',').filter_map(|v| v.parse().ok()).collect();
    let (w, h) = get("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((300, 330));
    let every = [Sparks, Arc, Slag, Pour, Fire, Embers, Steam, Smoke, Dust, Oil, Gush, Coolant, Water, Shards, Crackle];
    let every: Vec<Fx> = every.into_iter().filter(|e| get("only").is_none_or(|o| o.split(',').any(|q| q == format!("{e:?}")))).collect();
    // something for it to come out of, and something for it to fall on
    let mut k = Bench::new(3);
    k.main_pipe(&[[0.75, 0.0, 0.55], [0.75, 1.75, 0.55], [0.2, 1.75, 0.2]], 0.10, S::RUSTED);
    k.tube([0.24, 1.75, 0.23], [0.06, 1.72, 0.05], 0.075, 8, S::IRON);
    k.stand([-0.55, 0.0, 0.3], [0.5, 0.9, 0.5], S::PLATE_DARK);
    k.stand([-0.55, 0.9, 0.3], [0.56, 0.05, 0.56], S::STEEL);
    let rig = Rig::of(k);
    let f = rig.solve(&rig.still(), &[]);
    let per = (n("cols", 15.0) as usize).max(1);
    let rows = every.len().div_ceil(per);
    let mut out = Picture::new(w * per.min(every.len()) as i32, h * (times.len() * rows) as i32, [0, 0, 0, 255]);
    for (i, e) in every.iter().enumerate() {
        let mut s = Score::new(&rig, 5 + i as u64);
        let way = match e { Steam | Smoke | Fire | Embers => [-0.35, 0.5, -0.6], Pour | Oil => [-0.1, -1.0, -0.1], Dust | Shards => [-0.2, 0.7, -0.7], _ => [-0.75, 0.25, -0.6] };
        s.fx(0.0, n("long", 1.8), *e, Spot::at([0.0, 1.70, 0.0]), way, n("much", 1.0));
        let s = s.done();
        for (j, t) in times.iter().enumerate() {
            let mut at = |q: Spot, way: Vec3, _: f32| (match q { Spot::At(p) => p, _ => Vec3::ZERO }, way);
            let motes = fly::all(&s, *t, &mut at);
            let mut room = Room { wall: Some(1.6), ..Room::works() };
            if let Some(q) = &mut room.hall { q.glims = fly::glims(&s, *t, false, &mut at); }
            let eye = Eye { fov: 42.0, ..Eye::round(Vec3::new(-0.15, 1.05, 0.0), n("yaw", 14.0), n("pitch", 9.0), n("far", 3.6)) };
            let mut p = picture(w * 2, h * 2, &eye, &room, &Scene { rigs: vec![(&rig, &f, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes }).half();
            if j == 0 { p.note(4, 4, &format!("{e:?}"), 2); }
            p.note(4, h - 14, &format!("{t}"), 1);
            out.stamp(&p, (i % per) as i32 * w, (i / per * times.len() + j) as i32 * h);
        }
    }
    std::fs::write(&a[0], out.png()).expect("somewhere to write to");
}
