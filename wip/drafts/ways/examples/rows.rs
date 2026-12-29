//! The ways by themselves: rows <what> out.png [yaw= pitch= far= at=x,y,z fov= size=WxH house= light=plain|works run=]
use bloom_mill::draw::*;
use bloom_mill::flow::{End, Kind};
use bloom_mill::ride::{Lay, Net};
use bloom_mill::rig::{Frame, Rig};
use bloom_mill::station::{self, Now, Spec};
use bloom_mill::track::Track;
use bloom_mill::ways::*;
use glam::{Affine3A, Quat, Vec3};
fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| a.iter().find_map(|q| q.strip_prefix(&format!("{k}=")).map(|s| s.to_string()));
    let n = |k: &str, d: f32| get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let house = n("house", 0.0) as u8;
    let e = |i: u8| End::Node(i);
    let mut ways = vec![];
    let mut add = |id: &str, k: Kind, ends: [End; 2], pitch: f32, r: f32, p: &[Vec3]| ways.push(Lay::new(id, k, ends, -14, pitch, Track::new(p, r, false)));
    // a loop past two bays, a spur into one of them; and a rail that winds down with another over it
    add("loop14.1", Kind::Rail, [e(0), e(1)], 2.4, 1.4, &[v(-9.0, 5.05, -3.0), v(-2.0, 5.05, -3.0)]);
    add("loop14.2", Kind::Rail, [e(1), e(2)], 2.4, 1.0, &[v(-2.0, 5.05, -3.0), v(6.0, 5.05, -3.0), v(6.0, 5.05, 5.0)]);
    add("in.header", Kind::Rail, [e(1), End::At(0)], 2.4, 0.9, &[v(-2.0, 5.05, -3.0), v(-1.3, 5.05, -3.0), v(-0.4, 5.05, -2.2), v(-0.4, 5.05, 1.4)]);
    add("ring21.1", Kind::Cups, [e(3), e(4)], 0.8, 0.45, &[v(-9.0, 3.0, 2.0), v(-3.0, 3.0, 2.0), v(-3.0, 3.0, 5.0), v(-3.0, 6.6, 5.0)]);
    add("undoer.belt", Kind::Belt, [e(5), e(6)], 0.9, 0.7, &[v(-8.0, 1.0, -7.0), v(-1.0, 1.0, -7.0), v(-1.0, 1.6, -11.0)]);
    add("parts.wash", Kind::Chute, [e(7), e(8)], 0.5, 0.9, &[v(2.0, 5.0, -10.0), v(2.0, 3.0, -7.0), v(5.0, 0.6, -6.0)]);
    add("yard.hopper", Kind::Chute, [e(9), e(10)], 0.5, 0.9, &[v(9.0, 6.6, -9.0), v(9.0, 4.2, -5.0), v(8.0, 3.4, 0.0), v(8.0, 0.3, 4.0), v(4.0, 0.3, 6.0)]);
    add("pegs.store", Kind::Lift, [e(11), e(12)], 2.0, 0.35, &[v(-7.0, 0.3, 6.6), v(-7.0, 6.8, 6.6)]);
    add("strip.store", Kind::Wire, [e(13), e(14)], 0.7, 0.35, &[v(-9.0, 4.4, -9.0), v(4.0, 4.4, -9.0), v(4.0, 6.5, -9.0)]);
    add("wash.store", Kind::Line, [e(15), e(16)], 1.1, 0.3, &[v(-9.0, 3.6, 8.0), v(0.0, 3.6, 8.0), v(0.0, 6.6, 8.0)]);
    add("in.furnace", Kind::Lift, [e(17), e(18)], 2.0, 0.35, &[v(-9.0, 5.05, -5.0), v(-7.0, 5.05, -5.0), v(-7.0, 1.0, -5.0), v(-4.0, 1.0, -5.0)]);
    // the shaft: a way down, and one up between its turns
    let turn = |y: f32| (0..=60).map(|i| { let a = i as f32 / 60.0 * std::f32::consts::TAU; v(24.0 + a.cos() * 4.0, y - i as f32 / 60.0 * 7.0, a.sin() * 5.0) }).collect::<Vec<_>>();
    add("down.7", Kind::Rail, [e(20), e(21)], 2.4, 0.0, &turn(14.0));
    add("down.14", Kind::Rail, [e(21), e(22)], 2.4, 0.0, &turn(7.0));
    add("up", Kind::Rail, [e(23), e(24)], 2.4, 0.0, &turn(10.5).into_iter().rev().collect::<Vec<_>>());
    let net = Net { ways };
    let solid = |p: Vec3| if p.x < 14.0 { p.y > 6.05 || p.y < 0.0 || p.z > 9.5 || p.x < -10.0 } else { (p.x - 24.0).hypot(p.z) > 5.9 && (p.y.rem_euclid(7.0) > 6.0) || p.y > 18.0 };
    let what = a[0].as_str();
    let which: Vec<u8> = match what { "all" => (0..net.ways.len() as u8 - 3).collect(), "shaft" => (net.ways.len() as u8 - 3..net.ways.len() as u8).collect(), id => vec![net.find(id).unwrap_or_else(|| panic!("no way {id}"))] };
    let t0 = std::time::Instant::now();
    let r = rows(&net, &which, house, &solid);
    println!("{} ways: {} triangles, {} parts, painting {}x{}, {:.0} ms", which.len(), r.rig.triangles(), r.rig.bones.len(), r.rig.w, r.rig.h, t0.elapsed().as_secs_f32() * 1e3);
    let mut p = r.rig.still();
    let run = n("run", 0.07);
    for q in &r.runs { for i in q.from..q.from + q.n { p.slide[i as usize] = Vec3::NEG_Z * run.rem_euclid(LINK); } }
    let f = r.rig.solve(&p, &[]);
    // ---- and what goes on them
    let spec = Spec { variant: 0, house, long: 1.0 };
    let mut rigs: Vec<(Rig, Frame, Affine3A, Vec<f32>)> = vec![];

    let hanger = station::by_id("hanger").unwrap();
    for (k, w) in net.ways.iter().enumerate().filter(|w| which.contains(&(w.0 as u8))) {
        let step = match w.kind { Kind::Belt => 1.7, Kind::Chute => 9.0, _ => w.pitch };
        let mut s = 0.5 + k as f32 * 0.17;
        while s < w.long() - 0.2 {
            let (at, yaw) = net.stands(k as u8, s, None);
            let m = Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), at);
            match w.kind {
                Kind::Rail => { let q = hanger.rig(&spec); let mut p = q.still(); (hanger.habit)(&q, &spec, &mut p, &Now { clock: s, seed: k as u32, ..Default::default() }); let f = q.solve(&p, &[]); let l = p.lamp.clone(); rigs.push((q, f, m, l)); continue_(&mut s, step); continue; }
                Kind::Cups => rigs_push(&mut rigs, carrier(Carrier::Cup, &spec), m),
                Kind::Lift if has_frames(&w.id) => rigs_push(&mut rigs, hanger.rig(&spec), m),
                Kind::Lift => rigs_push(&mut rigs, carrier(if (s as i32) % 4 < 2 { Carrier::Tray } else { Carrier::Tub }, &spec), m),
                Kind::Wire => rigs_push(&mut rigs, carrier(Carrier::Basket, &spec), m),
                Kind::Line => rigs_push(&mut rigs, carrier(Carrier::Peg, &spec), m),
                Kind::Belt => rigs_push(&mut rigs, heap((s * 3.0) as usize % HEAPS), m),
                _ => {}
            }
            s += step;
        }
    }
    let dim = [get("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()))).unwrap_or((900, 640))][0];
    let at = get("at").map(|s| { let q: Vec<f32> = s.split(',').map(|v| v.parse().unwrap()).collect(); v(q[0], q[1], q[2]) }).unwrap_or(v(0.0, 3.5, 0.0));
    let mut eye = Eye::round(at, n("yaw", 30.0), n("pitch", 8.0), n("far", 9.0));
    eye.fov = n("fov", 55.0);
    let mut room = if get("light").as_deref() == Some("works") { Room::works() } else { Room::plain() };
    room.wall = None;
    let still = r.rig.still();
    let mut s = Scene { rigs: vec![(&r.rig, &f, Affine3A::IDENTITY, &still.heat, &still.lamp)], loose: vec![], motes: vec![] };
    for (c, f, at, l) in &rigs { s.rigs.push((c, f, *at, &[], l)); }
    std::fs::write(&a[1], picture(dim.0, dim.1, &eye, &room, &s).png()).unwrap();
}
fn continue_(s: &mut f32, step: f32) { *s += step; }
fn rigs_push(v: &mut Vec<(Rig, Frame, Affine3A, Vec<f32>)>, c: Rig, at: Affine3A) { let s = c.still(); let f = c.solve(&s, &[]); let l = s.lamp.clone(); v.push((c, f, at, l)); }
