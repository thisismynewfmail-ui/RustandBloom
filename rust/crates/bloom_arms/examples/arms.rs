//! For looking at weapons without starting anything.
//!
//!   arms story <name or number> out.png [w h yaw pitch near fill roll]     one of the storied ones
//!   arms one <maker> <class> <grade> <seed> out.png [w h yaw pitch near fill roll]
//!   arms sheet out.png [maker|all] [class|all] [columns] [seed] [grade]    a wall of them, each different
//!   arms part <slot> out.png                                               every part of one slot, on a plain frame
//!   arms check [maker|all] [class|all] [how many]                           what is wrong with them
//!   arms ammo out.png                                                      what goes into them
//!   arms count                                                             how many there could be
//!   arms blend <story|maker/class/grade/seed> dir                           everything Blender wants of one (`tools/blender/arms.py`)

use bloom_arms::dice::Dice;
use bloom_arms::draw::{Picture, View};
use bloom_arms::parts::PARTS;
use bloom_arms::story::STORIES;
use bloom_arms::{Class, Maker, Piece};
use glam::Affine3A;

fn view(a: &[String]) -> (i32, i32, View) {
    let f = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    (f(0, 960.0) as i32, f(1, 300.0) as i32, View { yaw: f(2, 26.0), pitch: f(3, 8.0), near: f(4, 1.4), fill: f(5, 1.0), roll: f(6, 0.0), dim: 1.0 })
}
fn named<T: Copy>(v: &[T], n: &str, name: impl Fn(T) -> String) -> Option<T> {
    v.iter().copied().find(|x| name(*x).eq_ignore_ascii_case(n))
}
/// `pose=Bolt:1,Mag:0.5` anywhere among the words moves parts that far.
fn posed(a: &[String]) -> Vec<(String, f32)> {
    a.iter().filter_map(|w| w.strip_prefix("pose=")).flat_map(|w| w.split(',')).filter_map(|w| { let (b, k) = w.split_once(':')?; Some((b.to_string(), k.parse().ok()?)) }).collect()
}
fn show(p: &Piece, out: &str, a: &[String]) {
    let (w, h, v) = view(a);
    let m = p.model();
    let how = posed(a);
    let share = |b: bloom_arms::kit::Bone| { let k = how.iter().find(|h| h.0 == format!("{b:?}")).map_or(0.0, |h| h.1); (k, k) };
    let q = m.picture(w, h, &View { roll: v.roll, ..v }, |b| m.moved(b, &share));
    for f in bloom_arms::check::faults(p) {
        eprintln!("  ! {f}");
    }
    std::fs::write(out, q.png()).expect("written");
    let w = p.weapon();
    eprintln!("{}: {} triangles, painting {}x{}, {:.2} m; harm {:.0}x{}, {:.0} coins, {:?}", w.name, m.triangles(), m.w, m.h, m.long(), w.damage, w.pellets, w.value, p.part);
}

/// One weapon as plain files: its parts, its joints, its painting, and what all of it does while it is fired and loaded.
fn blend(p: &Piece, dir: &str) {
    use bloom_arms::kit::Bone;
    use bloom_arms::mech::Works;
    use glam::Vec3;
    let m = p.model();
    let w = p.weapon();
    std::fs::create_dir_all(dir).expect("somewhere to put it");
    std::fs::write(format!("{dir}/paint.png"), Picture { w: m.w, h: m.h, px: m.px.clone() }.png()).expect("written");
    let v3 = |v: Vec3| format!("[{:.4},{:.4},{:.4}]", v.x, v.y, v.z);
    let list = |v: Vec<String>| format!("[{}]", v.join(","));
    let parts = list(m.parts.iter().map(|q| format!("{{\"bone\":\"{:?}\",\"pos\":{},\"uv\":{},\"idx\":{:?}}}", q.bone, list(q.pos.iter().map(|v| v3(*v)).collect()), list(q.uv.iter().map(|v| format!("[{:.6},{:.6}]", v.x, v.y)).collect()), q.idx)).collect());
    let joints = list(m.joints.iter().map(|j| format!("{{\"bone\":\"{:?}\",\"on\":\"{:?}\",\"pivot\":{}}}", j.bone, j.on, v3(j.pivot))).collect());
    // sampled thirty times a second: where each part is
    let works = Works::of(&w);
    let film = |secs: f32, at: &dyn Fn(f32) -> bloom_arms::mech::Moment| {
        let n = (secs * 30.0).ceil() as i32;
        list((0..=n).map(|i| {
            let q = at(i as f32 / 30.0);
            let share = |b: Bone| q.shares.of(b);
            let t = list(m.joints.iter().map(|j| { let (_, r, t) = m.moved(j.bone, &share).to_scale_rotation_translation(); format!("[\"{:?}\",{:.5},{:.5},{:.5},{:.5},{:.4},{:.4},{:.4}]", j.bone, r.w, r.x, r.y, r.z, t.x, t.y, t.z) }).collect());
            format!("{{\"tip\":{:?},\"push\":{:?},\"parts\":{t}}}", q.tip, q.push)
        }).collect())
    };
    let load = works.loading(w.load.max(1));
    let films = format!("{{\"fire\":{},\"load\":{}}}", film(w.pace.max(0.5), &|t| works.firing(t)), if w.load > 0 { film(load.secs(), &|t| load.at(t)) } else { "[]".into() });
    let points = format!("{{\"grip\":{},\"muzzle\":{},\"eye\":{},\"fore\":{}}}", v3(m.at.grip), v3(m.at.muzzle), v3(m.at.eye), m.at.fore.map_or("null".into(), |f| v3(f.0)));
    let out = format!("{{\"name\":{:?},\"class\":{:?},\"maker\":{:?},\"texel\":{},\"parts\":{parts},\"joints\":{joints},\"points\":{points},\"films\":{films}}}\n", w.name, p.class.name(), p.maker.of(), 1.0 / 48.0);
    std::fs::write(format!("{dir}/weapon.json"), out).expect("written");
    println!("{}", w.name);
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let s = |i: usize| a.get(i).map(|s| s.as_str()).unwrap_or("");
    let n = |i: usize, d: u64| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    match s(0) {
        "story" => {
            let k = STORIES.iter().position(|q| q.name.eq_ignore_ascii_case(s(1))).or_else(|| s(1).parse().ok()).expect("no such story");
            show(&Piece::storied(k, &mut Dice::new(1)), s(2), &a[3..]);
        }
        "one" => {
            let m = named(Maker::ALL, s(1), |m| format!("{m:?}")).expect("no such maker");
            let c = named(Class::ALL, s(2), |c| format!("{c:?}")).expect("no such kind");
            show(&Piece::forge(m, c, n(3, 2) as u8, &mut Dice::new(n(4, 1))), s(5), &a[6..]);
        }
        "blend" => {
            let k = STORIES.iter().position(|q| q.name.eq_ignore_ascii_case(s(1)));
            let p = k.map(|k| Piece::storied(k, &mut Dice::new(1))).unwrap_or_else(|| {
                let v: Vec<&str> = s(1).split('/').collect();
                let g = |i: usize| v.get(i).copied().unwrap_or("");
                let m = named(Maker::ALL, g(0), |m| format!("{m:?}")).expect("no such maker, and no such story");
                let c = named(Class::ALL, g(1), |c| format!("{c:?}")).expect("no such kind");
                Piece::forge(m, c, g(2).parse().unwrap_or(2), &mut Dice::new(g(3).parse().unwrap_or(1)))
            });
            blend(&p, s(2));
        }
        "sheet" => {
            let m: Vec<Maker> = named(Maker::ALL, s(2), |m| format!("{m:?}")).map_or(Maker::ALL.to_vec(), |m| vec![m]);
            let cs: Vec<Class> = named(Class::ALL, s(3), |c| format!("{c:?}")).map_or(Class::ALL.to_vec(), |c| vec![c]);
            let cols = n(4, 6) as i32;
            let mut d = Dice::new(n(5, 1));
            let mut v = vec![];
            let mut tries = 0;
            while v.len() < (cols * 8) as usize && tries < 4000 {
                tries += 1;
                let (m, c) = (m[d.below(m.len())], cs[d.below(cs.len())]);
                if m.can_make(c) {
                    let g = a.get(6).and_then(|g| g.parse().ok()).unwrap_or(d.below(5) as u8);
                    v.push(Piece::forge(m, c, g, &mut d));
                }
            }
            let (w, h) = (250, 130);
            let mut out = Picture::new(w * cols, h * v.len().div_ceil(cols as usize) as i32, [90, 96, 104, 255]);
            for (i, p) in v.iter().enumerate() {
                let q = p.model().picture(w - 8, h - 8, &View::default(), |_| Affine3A::IDENTITY);
                out.stamp(&q, (i as i32 % cols) * w + 4, (i as i32 / cols) * h + 4);
            }
            std::fs::write(s(1), out.png()).expect("written");
        }
        "part" => {
            let v: Vec<_> = PARTS.iter().enumerate().filter(|p| format!("{:?}", p.1.slot).eq_ignore_ascii_case(s(1))).collect();
            let (w, h, cols) = (300, 150, 5);
            let mut out = Picture::new(w * cols, h * v.len().div_ceil(cols as usize).max(1) as i32, [90, 96, 104, 255]);
            for (i, (k, p)) in v.iter().enumerate() {
                let mut q = Piece::forge(p.from[0].0, p.fits[0], 2, &mut Dice::new(i as u64 + 3));
                q.part[p.slot as usize] = *k as u16 + 1;
                let r = q.model().picture(w - 8, h - 8, &View::default(), |_| Affine3A::IDENTITY);
                out.stamp(&r, (i as i32 % cols) * w + 4, (i as i32 / cols) * h + 4);
                eprintln!("{i:3} {}", p.id);
            }
            std::fs::write(s(2), out.png()).expect("written");
        }
        "check" => {
            let mut d = Dice::new(9);
            let mut bad = std::collections::BTreeMap::<String, usize>::new();
            let mut all = 0;
            let mut look = |p: Piece, what: &str| {
                all += 1;
                for f in bloom_arms::check::faults(&p) {
                    let ids: Vec<&str> = p.part.iter().filter_map(|n| bloom_arms::piece::part(*n)).map(|q| q.id).collect();
                    *bad.entry(format!("{what}: {f}  [{}]", ids.join(", "))).or_default() += 1;
                }
            };
            for (k, q) in STORIES.iter().enumerate().filter(|q| s(1) == "all" || s(1).is_empty() || format!("{:?}", q.1.maker).eq_ignore_ascii_case(s(1))) {
                look(Piece::storied(k, &mut d), q.name);
            }
            for m in Maker::ALL.iter().filter(|m| s(1) == "all" || s(1).is_empty() || format!("{m:?}").eq_ignore_ascii_case(s(1))) {
                for (c, _) in m.makes().iter().filter(|c| s(2) == "all" || s(2).is_empty() || format!("{:?}", c.0).eq_ignore_ascii_case(s(2))) {
                    for i in 0..n(3, 10) {
                        look(Piece::forge(*m, *c, (i % 5) as u8, &mut d), &format!("{m:?} {c:?}"));
                    }
                }
            }
            let mut v: Vec<_> = bad.into_iter().collect();
            v.sort_by_key(|v| std::cmp::Reverse(v.1));
            v.iter().take(40).for_each(|(f, n)| println!("{n:3} {f}"));
            println!("{} faults of {} sorts in {all}", v.iter().map(|v| v.1).sum::<usize>(), v.len());
        }
        "ammo" => {
            let v = bloom_arms::ammo::Ammo::ALL;
            let (w, h, cols) = (200, 200, 6);
            let mut out = Picture::new(w * cols, h * v.len().div_ceil(cols as usize) as i32, [90, 96, 104, 255]);
            for (i, a) in v.iter().enumerate() {
                let q = a.model().picture(w - 20, h - 20, &View { yaw: 30.0, pitch: 22.0, roll: 24.0, ..View::default() }, |_| Affine3A::IDENTITY);
                out.stamp(&q, (i as i32 % cols) * w + 10, (i as i32 / cols) * h + 10);
            }
            std::fs::write(s(1), out.png()).expect("written");
        }
        _ => println!("{} parts, {:.3e} weapons", PARTS.len(), bloom_arms::piece::how_many()),
    }
}
