//! For looking at weapons without starting anything. A weapon is named by its story ("Shock Stick") or by
//! `maker/class/grade/seed`, and, if one likes, `/finish`; `worn=60` anywhere among the words ages it.
//!
//!   arms one <weapon> out.png [w h yaw pitch near fill roll]        from the right, or from wherever one says
//!   arms hand <weapon> out.png [w h]                                as whoever holds it sees it
//!   arms look <weapon> out.png                                      both flanks, from above, and in the hand, large
//!   arms beside <picture.png> <weapon> out.png [yaw pitch near roll]  under one of the reference pictures, as large
//!   arms sheet out.png [maker|all] [class|all] [columns] [seed] [grade] [rows]   a wall of them, each different
//!   arms hands out.png [maker|all] [class|all] [columns] [seed] [grade] [rows]   the same, each in the hand
//!   arms finishes <maker> out.png [class] [seed]                    one weapon in every finish its maker has
//!   arms book <maker> out.png [class] [seed]                        and with every page of the pattern book laid over it
//!   arms steel <maker> out.png [class] [seed]                       a blade of theirs with every page of the book of blades
//!   arms marks <maker> out.png                                      every mark
//!   arms mats <maker|common> out.png                                every material: on a flank, on top, underneath, on a bar
//!   arms weaves out.png                                             every way of working one
//!   arms skins out.png [weapon]                                     every drawing that is for everybody (`skin.rs`)
//!   arms mine <maker> out.png [slot|all] [from] [how many] [finish]    every part this maker makes, on something of theirs
//!   arms part <slot> out.png                                        every part of one slot, on a plain frame
//!   arms clean [maker|all] [how many]                               how cleanly they are painted, in numbers (`paint::measure`)
//!   arms check [maker|all] [class|all] [how many]                   what is wrong with them
//!   arms faces <material:wide:high:way> ..                          faces of a material, as numbers
//!   arms ammo out.png                                               what goes into them
//!   arms count                                                      how many there could be
//!   arms blend <weapon> dir                                         everything Blender wants of one (`tools/blender/arms.py`)

use bloom_arms::dice::Dice;
use bloom_arms::draw::{Picture, View};
use bloom_arms::finish::FINISHES;
use bloom_arms::kit::Bench;
use bloom_arms::mark::written;
use bloom_arms::paint::{measure, Facing, Mat, Tile, Weave};
use bloom_arms::parts::PARTS;
use bloom_arms::story::STORIES;
use bloom_arms::{coats, Action, Class, Hold, Maker, Piece};
use glam::Affine3A;

/// The grey-green the reference pictures stand on.
const WALL: [u8; 4] = [77, 105, 113, 255];

fn view(a: &[String]) -> (i32, i32, View) {
    let f = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    (f(0, 960.0) as i32, f(1, 300.0) as i32, View { yaw: f(2, 26.0), pitch: f(3, 8.0), near: f(4, 1.4), fill: f(5, 0.96), roll: f(6, 0.0), dim: 1.0 })
}
fn named<T: Copy>(v: &[T], n: &str, name: impl Fn(T) -> String) -> Option<T> {
    v.iter().copied().find(|x| name(*x).eq_ignore_ascii_case(n))
}
fn maker(n: &str) -> Option<Maker> {
    named(Maker::ALL, n, |m| format!("{m:?}"))
}
fn class(n: &str) -> Option<Class> {
    named(Class::ALL, n, |c| format!("{c:?}"))
}
/// The one somebody means.
fn piece(n: &str, all: &[String]) -> Piece {
    let mut p = STORIES.iter().position(|q| q.name.eq_ignore_ascii_case(n)).or_else(|| n.parse().ok()).map(|k| Piece::storied(k, &mut Dice::new(1))).unwrap_or_else(|| {
        let v: Vec<&str> = n.split('/').collect();
        let g = |i: usize| v.get(i).copied().unwrap_or("");
        let m = maker(g(0)).expect("no such maker, and no such story");
        let c = class(g(1)).unwrap_or(m.makes()[0].0);
        let mut p = Piece::forge(m, c, g(2).parse().unwrap_or(2), &mut Dice::new(g(3).parse().unwrap_or(1)));
        if let Some(f) = FINISHES.iter().position(|f| !g(4).is_empty() && f.id.eq_ignore_ascii_case(g(4))) {
            p.finish = f as u16;
        }
        p
    });
    p.worn = all.iter().find_map(|w| w.strip_prefix("worn=")?.parse().ok()).unwrap_or(p.worn);
    p
}
/// `pose=Bolt:1,Mag:0.5` anywhere among the words moves parts that far.
fn posed(a: &[String]) -> Vec<(String, f32)> {
    a.iter().filter_map(|w| w.strip_prefix("pose=")).flat_map(|w| w.split(',')).filter_map(|w| { let (b, k) = w.split_once(':')?; Some((b.to_string(), k.parse().ok()?)) }).collect()
}
fn from_side(p: &Piece, w: i32, h: i32, v: &View, a: &[String]) -> Picture {
    let m = p.model();
    let how = posed(a);
    let share = |b: bloom_arms::kit::Bone| { let k = how.iter().find(|h| h.0 == format!("{b:?}")).map_or(0.0, |h| h.1); (k, k) };
    m.picture(w, h, v, |b| m.moved(b, &share))
}
fn in_hand(p: &Piece, w: i32, h: i32) -> Picture {
    let stood = p.class.action() == Action::Hand;
    p.model().held(w, h, stood, !matches!(p.class.hold(), Hold::Pistol), |_| Affine3A::IDENTITY)
}
fn on_wall(w: i32, h: i32, v: &[(Picture, i32, i32)]) -> Picture {
    let mut out = Picture::new(w, h, WALL);
    v.iter().for_each(|(p, x, y)| out.stamp(p, *x, *y));
    out
}
fn save(p: &Picture, out: &str) {
    std::fs::write(out, p.png()).expect("written");
}
fn tell(p: &Piece) {
    for f in bloom_arms::check::faults(p) {
        eprintln!("  ! {f}");
    }
    let (m, w) = (p.model(), p.weapon());
    let ids: Vec<&str> = p.part.iter().filter_map(|n| bloom_arms::piece::part(*n)).map(|q| q.id).collect();
    eprintln!("{}: {:?} {:?} grade {}, \"{}\"; {} triangles, painting {}x{}, {:.2} m; {}", w.name, p.maker, p.class, p.grade, FINISHES[p.finish as usize].id, m.triangles(), m.w, m.h, m.long(), ids.join(", "));
}
/// Words, `k` picture squares to each of theirs.
fn words(out: &mut Picture, s: &str, x: i32, y: i32, k: i32) {
    for (v, r) in written(s, '#').iter().enumerate() {
        for (u, _) in r.chars().enumerate().filter(|c| c.1 == '#') {
            for i in 0..k * k {
                let (a, b) = (x + u as i32 * k + i % k, y + v as i32 * k + i / k);
                if a >= 0 && b >= 0 && a < out.w && b < out.h {
                    out.px[(b * out.w + a) as usize] = [232, 232, 224, 255];
                }
            }
        }
    }
}
/// A wall of pictures with a word under each.
fn wall(v: &[(Picture, String)], cols: i32) -> Picture {
    let (w, h) = v.iter().fold((1, 1), |b, q| (b.0.max(q.0.w + 8), b.1.max(q.0.h + 20)));
    let mut out = Picture::new(w * cols, h * (v.len() as i32 + cols - 1).div_euclid(cols), WALL);
    for (i, (p, s)) in v.iter().enumerate() {
        let (x, y) = ((i as i32 % cols) * w + 4, (i as i32 / cols) * h + 4);
        out.stamp(p, x, y);
        words(&mut out, s, x, y + h - 18, 2);
    }
    out
}
/// So many of them, no two alike.
fn many(m: &str, c: &str, n: usize, seed: u64, grade: Option<u8>) -> Vec<Piece> {
    let ms = maker(m).map_or(Maker::ALL.to_vec(), |m| vec![m]);
    let cs = class(c).map_or(Class::ALL.to_vec(), |c| vec![c]);
    let mut d = Dice::new(seed);
    let mut v = vec![];
    for _ in 0..8000 {
        let (m, c) = (ms[d.below(ms.len())], cs[d.below(cs.len())]);
        if m.can_make(c) {
            let g = grade.unwrap_or(d.below(5) as u8);
            v.push(Piece::forge(m, c, g, &mut d));
        }
        if v.len() >= n {
            break;
        }
    }
    v
}
/// A material as it lies on a weapon: from the side, on top, underneath, on the two faces of a bar, and on something thin.
fn swatch(m: Mat, k: i32) -> Picture {
    let mut d = Dice::new(7);
    let mut out = Picture::new(34, 16, WALL);
    for (w, h, way, x, y, l) in [(14, 7, Facing::Side, 0, 0, 0.8), (14, 4, Facing::Top, 0, 8, 1.06), (14, 3, Facing::Under, 0, 13, 0.5), (18, 3, Facing::Upper, 15, 0, 0.92), (18, 3, Facing::Lower, 15, 3, 0.5), (18, 2, Facing::Side, 15, 7, 0.8), (5, 5, Facing::End, 15, 10, 0.72), (5, 5, Facing::Side, 21, 10, 0.8), (6, 1, Facing::Side, 27, 10, 0.8), (6, 3, Facing::Side, 27, 12, 0.8f32)] {
        let t = Tile::of(m, w, h, way, &mut d);
        let px = t.px.iter().map(|p| { let l = if p[3] < 255 { 1.0f32 } else { l }; [(p[0] as f32 * l) as u8, (p[1] as f32 * l) as u8, (p[2] as f32 * l) as u8, 255] }).collect();
        out.stamp(&Picture { w: t.w, h: t.h, px }, x, y);
    }
    out.larger(k)
}

/// One weapon as plain files: its parts, its joints, its painting, and what all of it does while it is fired and loaded.
fn blend(p: &Piece, dir: &str) {
    use bloom_arms::kit::Bone;
    use bloom_arms::mech::Works;
    use glam::Vec3;
    let m = p.model();
    let w = p.weapon();
    std::fs::create_dir_all(dir).expect("somewhere to put it");
    save(&Picture { w: m.w, h: m.h, px: m.px.clone() }, &format!("{dir}/paint.png"));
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
        "one" | "story" => {
            let p = piece(s(1), &a);
            let (w, h, v) = view(&a[3.min(a.len())..]);
            save(&on_wall(w, h, &[(from_side(&p, w, h, &v, &a), 0, 0)]), s(2));
            tell(&p);
        }
        "hand" => {
            let p = piece(s(1), &a);
            let (w, h) = (n(3, 960) as i32, n(4, 720) as i32);
            save(&on_wall(w, h, &[(in_hand(&p, w, h), 0, 0)]), s(2));
            tell(&p);
        }
        "look" => {
            let p = piece(s(1), &a);
            let side = |yaw: f32, pitch: f32| from_side(&p, 860, 430, &View { yaw, pitch, near: 1.8, fill: 0.95, roll: if p.class.action() == Action::Hand { 90.0 } else { 0.0 }, dim: 1.0 }, &a);
            save(&on_wall(1740, 880, &[(side(24.0, 9.0), 5, 5), (side(204.0, 9.0), 875, 5), (side(40.0, 44.0), 5, 445), (in_hand(&p, 860, 430), 875, 445)]), s(2));
            tell(&p);
        }
        "sheet" | "hands" => {
            let hands = s(0) == "hands";
            let cols = n(4, 5) as i32;
            let v = many(s(2), s(3), cols as usize * n(7, if hands { 4 } else { 7 }) as usize, n(5, 1), a.get(6).and_then(|g| g.parse().ok()));
            let (w, h) = if hands { (380, 280) } else { (330, 176) };
            let mut out = Picture::new(w * cols, h * (v.len() as i32 + cols - 1).div_euclid(cols), WALL);
            for (i, p) in v.iter().enumerate() {
                let stood = p.class.action() == Action::Hand;
                // (what is swung lies across the picture, or one would see nothing of it)
                let q = if hands { in_hand(p, w - 8, h - 8) } else { from_side(p, w - 10, h - 10, &View { roll: if stood { 62.0 } else { 0.0 }, ..View::default() }, &[]) };
                out.stamp(&q, (i as i32 % cols) * w + 5, (i as i32 / cols) * h + 5);
            }
            save(&out, s(1));
        }
        "finishes" => {
            let m = maker(s(1)).expect("no such maker");
            let c = class(s(3)).unwrap_or(m.makes()[0].0);
            let v: Vec<(Picture, String)> = FINISHES.iter().enumerate().filter(|f| f.1.maker == m).map(|(i, f)| {
                let mut p = Piece::forge(m, c, f.least.max(1), &mut Dice::new(n(4, 3)));
                p.finish = i as u16;
                let stood = p.class.action() == Action::Hand;
                (from_side(&p, 400, 200, &View { roll: if stood { 62.0 } else { 0.0 }, ..View::default() }, &[]), format!("{} {}", f.id, f.least))
            }).collect();
            save(&wall(&v, 4), s(2));
        }
        "book" => {
            let m = maker(s(1)).expect("no such maker");
            let c = class(s(3)).unwrap_or(m.makes()[0].0);
            let v: Vec<(Picture, String)> = coats::of(m).book.iter().enumerate().map(|(i, page)| {
                let p = Piece::forge(m, c, 1, &mut Dice::new(n(4, 3) + (i / 4) as u64));
                let mut b: Bench = p.build();
                let mut d = Dice::new(i as u64 + 5);
                let look = b.look;
                bloom_arms::skin::lay(&mut b, &(page.skin)(&look, &mut d), &mut d);
                let mut q = bloom_arms::Model::of(b);
                let stood = p.class.action() == Action::Hand;
                if stood {
                    q.stand();
                }
                (q.picture(400, 200, &View { roll: if stood { 62.0 } else { 0.0 }, ..View::default() }, |_| Affine3A::IDENTITY), format!("{} {}", page.name, page.least))
            }).collect();
            save(&wall(&v, 4), s(2));
        }
        // every page of the book of blades, on the blades of one maker
        "steel" => {
            let m = maker(s(1)).expect("no such maker");
            let c = class(s(3)).unwrap_or(Class::Sword);
            let v: Vec<(Picture, String)> = coats::steel::BOOK.iter().enumerate().map(|(i, page)| {
                let p = Piece::forge(m, c, 2, &mut Dice::new(n(4, 3) + (i / 4) as u64));
                let mut b: Bench = p.build();
                let look = b.look;
                let mut d = Dice::new(i as u64 + 5);
                (page.skins)(&look, &mut d).iter().for_each(|k| bloom_arms::skin::lay(&mut b, k, &mut d));
                let mut q = bloom_arms::Model::of(b);
                q.stand();
                (q.picture(400, 200, &View { roll: 62.0, ..View::default() }, |_| Affine3A::IDENTITY), format!("{} {}-{}", page.name, page.grades[0], page.grades[1]))
            }).collect();
            save(&wall(&v, 4), s(2));
        }
        "marks" => {
            let m = maker(s(1)).expect("no such maker");
            let look = piece(&format!("{m:?}//2/3"), &[]).build().look;
            let v: Vec<(Picture, String)> = coats::of(m).marks.iter().enumerate().map(|(i, k)| {
                let mut b = Bench::new(look, Dice::new(i as u64));
                b.cube([0.0; 3], [2.0, 15.0, 32.0], look.metal);
                let there = bloom_arms::mark::stamp(&mut b, k, &mut Dice::new(i as u64 + 3));
                let t = &b.tiles[0];
                (Picture { w: t.w, h: t.h, px: t.px.clone() }.larger(9), format!("{i}{}", if there { "" } else { " NO ROOM" }))
            }).collect();
            save(&wall(&v, 4), s(2));
        }
        "mats" => {
            let v: Vec<(Picture, String)> = match maker(s(1)) {
                Some(m) => {
                    let own = format!("{m:?}").to_lowercase();
                    coats::by_name(&own).iter().map(|q| (swatch(q.1, 9), q.0.to_string())).collect()
                }
                None => bloom_arms::look::MATS.iter().map(|q| (swatch(q.1, 9), q.0.to_string())).collect(),
            };
            save(&wall(&v, 5), s(2));
        }
        "weaves" => {
            let v: Vec<(Picture, String)> = Weave::ALL.iter().flat_map(|w| [bloom_arms::look::IRON, bloom_arms::look::BRASS].map(|m| (swatch(m.weave(*w), 9), format!("{w:?}")))).collect();
            save(&wall(&v, 6), s(1));
        }
        "beside" => {
            // (what Python makes of the reference picture is a plain file: width, height, then the squares)
            let b = std::fs::read(s(1)).expect("the picture as raw squares: see `tools/beside.py`");
            let at = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().expect("four")) as i32;
            let (w, h) = (at(0), at(4));
            let r = Picture { w, h, px: b[8..].chunks_exact(4).map(|c| [c[0], c[1], c[2], 255]).collect() };
            let p = piece(s(2), &a);
            let f = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
            let v = View { yaw: f(4, 24.0), pitch: f(5, 6.0), near: f(6, 1.6), roll: f(7, 0.0), fill: f(8, 1.0), dim: 1.0 };
            let k = (1500 / w).clamp(1, 3);
            save(&on_wall(w * k, h * k * 2 + 8, &[(r.larger(k), 0, 0), (from_side(&p, w * k, h * k, &v, &a), 0, h * k + 8)]), s(3));
            tell(&p);
        }
        "skins" => {
            // every drawing that is for everybody, over the same weapon
            use bloom_arms::look::{BONE, BRASS, GOLD, IRON, LACQUER, LAVA, SILVER, STEEL, WHITE};
            use bloom_arms::skin::*;
            let (red, pale) = (LACQUER, BONE);
            let rose: &[&str] = &[".11.", "1221", "1221", ".11."];
            let key: &[&str] = &["11111.", "1...1.", "1.1.1.", "1.111.", "......"];
            let signs: &[&str] = &["1.1", "111", ".1.", "11.", ".11", "11.", ".1.", "1.1", ".1."];
            let spots: &[&str] = &[".11.", "1..1", ".11.", "11..", "1.1.", ".11.", "..11", "1..1", "11.."];
            let v: Vec<(&str, Skin)> = vec![
                ("stripes", Skin::new(stripes, red, pale).size(2.0).gap(4.0)), ("stripes 1", Skin::new(stripes, GOLD, pale).size(3.0).gap(3.0).lean(1.0)), ("regimental", Skin::new(regimental, red, GOLD).size(5.0).gap(5.0).lean(1.0)),
                ("chevrons", Skin::new(chevrons, pale, red).size(2.0).gap(4.0).lean(1.0)), ("tiger", Skin::new(tiger, GOLD, red).size(2.6).gap(1.6)), ("camo", Skin::new(camo, STEEL, BRASS).size(5.0).gap(0.3)),
                ("digital", Skin::new(digital, STEEL, WHITE).size(4.0).gap(0.4)), ("fade", Skin::new(fade, red, pale).size(5.0).at(0.55)), ("dip", Skin::new(dip, pale, GOLD).at(0.45)), ("halves", Skin::new(halves, red, pale).lean(1.0)),
                ("line", Skin::new(line, GOLD, pale).size(1.0).gap(2.0).at(0.4)), ("chequers", Skin::new(chequers, pale, IRON).size(2.0).gap(0.16).at(0.45)), ("flames", Skin::new(flames, red, GOLD).at(0.7)), ("drips", Skin::new(drips, pale, red).size(6.0)),
                ("cracks", Skin::new(cracks, GOLD, GOLD).size(7.0)), ("cracks hot", Skin::new(cracks, LAVA, LAVA).size(6.0)), ("dots", Skin::new(dots, pale, red).size(4.0)), ("tartan", Skin::new(tartan, red, GOLD).size(3.0).gap(4.0)),
                ("piping", Skin::new(piping, GOLD, GOLD)), ("corners", Skin::new(corners, GOLD, pale).size(3.0)), ("serpent", Skin::new(serpent, GOLD, pale).size(2.0).gap(9.0).lean(1.0)), ("frost", Skin::new(frost, SILVER, WHITE).size(4.0)),
                ("motif", Skin::new(motif, GOLD, red).rows(rose).gap(2.0).lean(3.0)), ("frieze", Skin::new(frieze, GOLD, red).rows(key)), ("script", Skin::new(script, GOLD, red).rows(signs).size(3.0).gap(1.0)), ("strewn", Skin::new(strewn, GOLD, red).rows(spots).size(3.0).gap(2.0).at(0.8)),
            ];
            let v: Vec<(Picture, String)> = v.iter().map(|(n, k)| {
                let p = piece(if s(2).is_empty() { "union/shotgun/2/4" } else { s(2) }, &[]);
                let mut b = p.build();
                lay(&mut b, k, &mut Dice::new(5));
                let mut q = bloom_arms::Model::of(b);
                let stood = p.class.action() == Action::Hand;
                if stood {
                    q.stand();
                }
                (q.picture(460, 200, &View { roll: if stood { 62.0 } else { 0.0 }, ..View::default() }, |_| Affine3A::IDENTITY), n.to_string())
            }).collect();
            save(&wall(&v, 4), s(1));
        }
        "faces" => {
            // material:wide:high:way, each as a line of numbers: for laying beside something measured elsewhere
            for (i, q) in a[1..].iter().enumerate() {
                let v: Vec<&str> = q.split(':').collect();
                let m = coats::mats().find(|m| m.0.eq_ignore_ascii_case(v[0])).expect("no such material").1;
                let way = if v[3] == "Upper" { Facing::Upper } else { Facing::Side };
                let t = Tile::of(m, v[1].parse().expect("a number"), v[2].parse().expect("a number"), way, &mut Dice::new(i as u64 + 1));
                println!("{{\"way\":\"{}\",\"px\":{:?}}}", v[3], t.px);
            }
        }
        "clean" => {
            let ms = maker(s(1)).map_or(Maker::ALL.to_vec(), |m| vec![m]);
            println!("{:11} {:>5} {:>7} {:>5} {:>6} {:>6} {:>7}   (the pictures: 5 to 8 colours, same 0.15 to 0.45, step 0.03 to 0.06, range 0.10 to 0.30, strewn 0)", "", "faces", "colours", "same", "step", "range", "strewn");
            for m in ms {
                let v = many(&format!("{m:?}"), "all", n(2, 60) as usize, 11, None);
                let b: Vec<Bench> = v.iter().map(|p| p.build()).collect();
                let c = measure(b.iter().flat_map(|b| &b.tiles));
                println!("{:11} {:5} {:7.1} {:5.2} {:6.3} {:6.2} {:7.4}", format!("{m:?}"), c.faces, c.colours, c.same, c.step, c.range, c.strewn);
                let mut worst = std::collections::BTreeMap::<String, (usize, f32)>::new();
                for (i, f) in FINISHES.iter().enumerate().filter(|f| f.1.maker == m) {
                    for k in 0..12 {
                        for (what, far) in (f.look)(&mut Dice::new(k * 31 + i as u64)).alike() {
                            let e = worst.entry(format!("\"{}\": {what}", f.id)).or_insert((0, 1.0));
                            (e.0, e.1) = (e.0 + 1, e.1.min(far));
                        }
                    }
                }
                worst.iter().for_each(|(w, (n, f))| println!("    too much alike, {w}, {n} of 12, as near as {f:.3}"));
            }
        }
        "part" => {
            let v: Vec<_> = PARTS.iter().enumerate().filter(|p| format!("{:?}", p.1.slot).eq_ignore_ascii_case(s(1))).collect();
            let (w, h, cols) = (300, 150, 5);
            let mut out = Picture::new(w * cols, h * v.len().div_ceil(cols as usize).max(1) as i32, WALL);
            for (i, (k, p)) in v.iter().enumerate() {
                let mut q = Piece::forge(p.from[0].0, p.fits[0], 2, &mut Dice::new(i as u64 + 3));
                q.part[p.slot as usize] = *k as u16 + 1;
                let r = from_side(&q, w - 8, h - 8, &View::default(), &[]);
                out.stamp(&r, (i as i32 % cols) * w + 4, (i as i32 / cols) * h + 4);
                eprintln!("{i:3} {}", p.id);
            }
            save(&out, s(2));
        }
        "mine" => {
            // every part this maker makes, on a weapon of theirs: from the side, and from above and behind
            let m = maker(s(1)).expect("no such maker");
            let list = a.iter().find_map(|w| w.strip_prefix("only=")).map(|f| std::fs::read_to_string(f).expect("the list"));
            let v: Vec<_> = PARTS.iter().enumerate().filter(|p| p.1.from.iter().any(|f| f.0 == m) && (s(3).is_empty() || s(3) == "all" || format!("{:?}", p.1.slot).eq_ignore_ascii_case(s(3))) && list.as_ref().is_none_or(|l| l.contains(&format!("\"{}\"", p.1.id)))).collect();
            let (from, many) = (n(4, 0) as usize, n(5, 24) as usize);
            println!("{} of them; these are {} to {}", v.len(), from, (from + many).min(v.len()));
            let sheet: Vec<(Picture, String)> = v.iter().skip(from).take(many).map(|(k, p)| {
                let c = p.fits.iter().copied().find(|c| m.can_make(*c)).unwrap_or(p.fits[0]);
                let mut q = Piece::forge(m, c, p.least.max(2), &mut Dice::new(*k as u64 + 3));
                q.finish = FINISHES.iter().enumerate().filter(|f| f.1.maker == m).map(|f| f.0 as u16).nth(if s(6).is_empty() { 0 } else { n(6, 0) as usize }).unwrap_or(q.finish);
                q.part[p.slot as usize] = *k as u16 + 1;
                let roll = if q.class.action() == Action::Hand { 62.0 } else { 0.0 };
                let mut out = Picture::new(600, 190, [0; 4]);
                out.stamp(&from_side(&q, 300, 186, &View { roll, ..View::default() }, &[]), 0, 2);
                out.stamp(&from_side(&q, 290, 186, &View { roll, yaw: 214.0, pitch: 36.0, ..View::default() }, &[]), 306, 2);
                (out, format!("{} {:?}", p.id, p.slot))
            }).collect();
            save(&wall(&sheet, 3), s(2));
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
            let mut out = Picture::new(w * cols, h * v.len().div_ceil(cols as usize) as i32, WALL);
            for (i, a) in v.iter().enumerate() {
                let q = a.model().picture(w - 20, h - 20, &View { yaw: 30.0, pitch: 22.0, roll: 24.0, ..View::default() }, |_| Affine3A::IDENTITY);
                out.stamp(&q, (i as i32 % cols) * w + 10, (i as i32 / cols) * h + 10);
            }
            save(&out, s(1));
        }
        "blend" => blend(&piece(s(1), &a), s(2)),
        _ => println!("{} parts, {} finishes, {:.3e} weapons", PARTS.len(), FINISHES.len(), bloom_arms::piece::how_many()),
    }
}
