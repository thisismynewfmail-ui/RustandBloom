//! Everything that flies, on one sheet: each word of a score by itself, so long after it began. `air out.png [t=0.15,0.8,2.2] [much=1] [only=Pour,Steam] [size=300x330] [far=3.4]`
use bloom_mill::draw::*;
use bloom_mill::fly;
use bloom_mill::kit::Bench;
use bloom_mill::rig::{Rig, Spot};
use bloom_mill::score::{Fx, Score};
use bloom_mill::stuff as S;
use glam::{Affine3A, Vec3};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |k: &str| a.iter().find_map(|w| w.strip_prefix(&format!("{k}="))).map(|s| s.to_string());
    let n = |k: &str, d: f32| get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let times: Vec<f32> = get("t").unwrap_or("0.15,0.9,2.6".into()).split(',').filter_map(|v| v.parse().ok()).collect();
    let (w, h) = get("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((300, 330));
    use Fx::*;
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
