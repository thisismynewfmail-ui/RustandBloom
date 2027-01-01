//! Look at buildings without the engine: a small ray tracer over the real blocks, textures and furniture.
//!
//! ```bash
//! cargo run --profile quick -p bloom_core --example look -- out.ppm arch=bakery,tavern culture=1 tier=3 seed=2
//! ```
//!
//! `arch` one or several names (underscores for blanks), side by side; `culture` and `tier` may be lists too, and then
//! every combination stands in the row. `yaw pitch zoom` move the eye, `hour` the sun; `cut=y` takes the roof off at that
//! height, `cut=z` slices the front away to that depth; `size=960x600`; `ground=grass|paved|sand|snow|sea` (`sea`: water beyond the first six rows); `row=1` builds
//! them as a street, wall to wall, and `look=3` in the third family their people have; `t` is the moment, for what moves; `at=x,y,z` puts the eye there and looks along `yaw pitch`, inside a room for instance.
//! `form=3` takes the third design of theirs (`guild::gene`), `stray=0.5` lets each house fall so far from it, `form=0` draws houses as they were before, `graft=15` lets something grow in (`guild::graft`); `w d high` give the plot and the storeys, `face=1` a street on the east side too.
//! `furniture=chair,head_rack` stands pieces of furniture on a bare floor instead of buildings (`across=12` metres to a row).
//! `town=5,2` shows the first building named as it stands in a town of the second people of world 5, with what is round it.
//! `place=5,2,capital` shows a whole place of the second people of world 5 and no single building: `off=120,-40` so far from the middle of it, `wide=100` so far to each
//! side (`bare=1` without the furniture, for a view of all of it), `see=10` at the first thing of that sort in its plan (`town::run`), `lot=gatehouse` at the first of that kind of building, the next with `nth=1`; `call=Garrison` as if it lived by that, `with=grafts:3;dense:1.8` in a world with its dials turned.
//! `heads=0.8` puts somebody into so many of the places furniture has for a head (`world::berths`), `bodies=0.6` somebody
//! on so many of the plinths and posts, and `parts=1` something on every peg.
use bloom_core::civ::{arch::*, canvas::KEEP, guild, plan};
use bloom_core::world::{block::*, props, tex};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct World {
    n: [i32; 3],
    b: Vec<State>,
    /// furniture and modelled benches, cut into triangles' worth of quads, by the cells they touch
    q: Vec<props::Quad>,
    at: HashMap<(i32, i32, i32), Vec<u32>>,
    /// androids, in triangles, and the pictures they are painted with
    tri: Vec<Tri>,
    near: HashMap<(i32, i32, i32), Vec<u32>>,
    skin: Vec<bloom_core::color::Canvas>,
}
struct Tri {
    p: [Vec3; 3],
    uv: [Vec2; 3],
    skin: usize,
}
impl World {
    /// Somebody, as they are drawn by whoever draws people.
    fn body(&mut self, b: &Painted, at: Affine3A) {
        for (s, tex) in [(&b.body, &b.atlas), (&b.face, &b.mien)] {
            let skin = self.skin.len();
            self.skin.push(tex.clone());
            for t in s.idx.chunks_exact(3) {
                let i = [t[0] as usize, t[1] as usize, t[2] as usize];
                let p = i.map(|i| at.transform_point3(Vec3::from(s.pos[i])));
                let (lo, hi) = p.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), p| (a.min(*p), b.max(*p)));
                let k = self.tri.len() as u32;
                for y in (lo.y - 0.01).floor() as i32..=(hi.y + 0.01).floor() as i32 {
                    for z in (lo.z - 0.01).floor() as i32..=(hi.z + 0.01).floor() as i32 {
                        for x in (lo.x - 0.01).floor() as i32..=(hi.x + 0.01).floor() as i32 {
                            self.near.entry((x, y, z)).or_default().push(k);
                        }
                    }
                }
                self.tri.push(Tri { p, uv: i.map(|i| Vec2::from(s.uv[i])), skin });
            }
        }
    }
    fn get(&self, x: i32, y: i32, z: i32) -> State {
        if x < 0 || y < 0 || z < 0 || x >= self.n[0] || y >= self.n[1] || z >= self.n[2] { AIR } else { self.b[((y * self.n[2] + z) * self.n[0] + x) as usize] }
    }
    fn put(&mut self, x: i32, y: i32, z: i32, s: State) {
        if x >= 0 && y >= 0 && z >= 0 && x < self.n[0] && y < self.n[1] && z < self.n[2] {
            let i = ((y * self.n[2] + z) * self.n[0] + x) as usize;
            self.b[i] = s;
        }
    }
    fn model(&mut self, v: &[props::Quad], at: Vec3, yaw: f32) {
        self.turned(v, at, Quat::from_rotation_y(yaw));
    }
    fn turned(&mut self, v: &[props::Quad], at: Vec3, r: Quat) {
        for q in v {
            let mut q = *q;
            q.p = q.p.map(|p| at + r * (p / 32.0));
            q.n = r * q.n;
            let k = self.q.len() as u32;
            let (lo, hi) = q.p.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |(a, b), p| (a.min(*p), b.max(*p)));
            for y in (lo.y - 0.01).floor() as i32..=(hi.y + 0.01).floor() as i32 {
                for z in (lo.z - 0.01).floor() as i32..=(hi.z + 0.01).floor() as i32 {
                    for x in (lo.x - 0.01).floor() as i32..=(hi.x + 0.01).floor() as i32 {
                        self.at.entry((x, y, z)).or_default().push(k);
                    }
                }
            }
            self.q.push(q);
        }
    }
}

/// Somebody posed and painted: the end of the neck of a head, or the soles of whoever has any, at nought.
struct Painted {
    body: bloom_core::body::mesh::Surf,
    face: bloom_core::body::mesh::Surf,
    atlas: bloom_core::color::Canvas,
    mien: bloom_core::color::Canvas,
}
/// Whoever it is that is there: of a class that goes about here, and no better kept than the place. `part`: that part of
/// them and nothing else.
fn android(culture: u8, tier: u8, seed: u64, part: Option<bloom_core::droid::Seat>) -> Painted {
    use bloom_core::anim::{Animator, Drive, Stance, Style};
    use bloom_core::body::{build::PersonLook, face, shape::Condition, skeleton::NB};
    use bloom_core::droid::{book, code, form, founder, Class, Droid, Lump, Seat};
    let mut r = bloom_core::rng::Rng::new(seed);
    let c = [Class::Basic, Class::Basic, Class::Fembot, Class::Nandroid, Class::Nandroid, Class::Labor, Class::Misc][r.below(if part.is_none() { 5 } else { 7 })];
    let mut d = Droid::new(c, book::pick(c, culture, &mut r), &mut r);
    let cast = code::Cast::of(&founder(c, &mut r));
    let grade = (tier as i32 + 1 + r.int(-1, 1)).clamp(1, 5) as u8;
    for l in std::iter::once(&mut d.head).chain(d.limbs.iter_mut().flatten()).chain(d.torso.iter_mut()) {
        l.grade = grade;
        cast.stamp(l);
    }
    let f = match part {
        Some(Seat::Head) => form::Figure::lump(&Lump::from(d.head)),
        Some(s) => {
            let l = d.take(s).map(|l| Lump::from(l.limb)).unwrap_or(Lump::from(d.head));
            let q = form::loose(&l);
            // (hung up by its first joint)
            let top = Vec3::new(0.0, q.hi.y - if s == Seat::Torso { 0.02 } else { 0.05 }, 0.0);
            let mut b = Painted { body: q.body, face: q.face, atlas: q.atlas, mien: q.mien };
            b.body.pos.iter_mut().chain(&mut b.face.pos).for_each(|p| *p = (Vec3::from(*p) - top).into());
            return b;
        }
        None => form::Figure::of(&d, cast, 0.9),
    };
    let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(std::sync::Arc::new(f.clone())), cuckoo: None };
    let mut m = form::build(&look, &f);
    let mut state = face::FaceState::default();
    if part.is_none() {
        let mut an = Animator::new(m.shape.clone(), Style::of(false, 0.5, 0.4, 0.6), true, seed);
        let ground = |_: f32, _: f32, _: f32| (0.0, Vec3::Y);
        for _ in 0..90 {
            an.update(1.0 / 60.0, &Drive { pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: bloom_core::anim::Act::from_name(""), rate: 1.0, tgt: None, gaze: Some(Vec3::new(0.0, 1.5, -4.0)), mood: Default::default(), signs: bloom_core::anim::expr::Signs { light: 1.0, ..Default::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: None, ground: &ground });
        }
        state = an.face;
        let mats: Vec<Affine3A> = (0..NB).map(|b| an.frames.skin(&m.rest, b)).collect();
        for s in [&mut m.body, &mut m.face] {
            for i in 0..s.pos.len() {
                let q = Vec3::from(s.pos[i]) * 32.0;
                s.pos[i] = (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| mats[s.bone[i][k] as usize].transform_point3(q) / 32.0 * s.wgt[i][k]).sum::<Vec3>().into();
            }
        }
    }
    let mien = face::paint(&m.look, &state);
    Painted { body: m.body, face: m.face, atlas: m.atlas, mien }
}
/// Put them where the furniture has a place for them.
fn people(w: &mut World, q: &props::Prop, at: Affine3A, (heads, bodies, parts): (f32, f32, f32)) {
    use bloom_core::world::berths;
    let mut r = bloom_core::rng::Rng::new(q.seed as u64 ^ 0xB0D1);
    for i in 0..berths::sockets(q.kind) as u8 {
        if r.chance(heads) {
            let b = android(q.culture, q.tier, r.next_u64(), Some(bloom_core::droid::Seat::Head));
            w.body(&b, at * berths::seat_at(q.kind, i));
        }
    }
    if berths::how_held(q.kind) == Some(berths::Hold::Standing) && r.chance(bodies) {
        let b = android(q.culture, q.tier, r.next_u64(), None);
        w.body(&b, at * berths::stand_at(q.kind));
    }
    for i in 0..berths::pegs(q.kind) as u8 {
        if r.chance(parts) {
            let s = berths::hangs(q.kind).expect("something");
            let s = if i % 2 == 1 { s } else { match s { bloom_core::droid::Seat::ArmL => bloom_core::droid::Seat::ArmR, bloom_core::droid::Seat::LegL => bloom_core::droid::Seat::LegR, s => s } };
            let b = android(q.culture, q.tier, r.next_u64(), Some(s));
            w.body(&b, at * berths::peg_at(q.kind, i));
        }
    }
}

/// A house of a real town, and everything round it.
struct Settled {
    land: std::sync::Arc<bloom_core::civ::land::Land>,
    map: std::sync::Arc<bloom_core::world::map::Map>,
    lot: (usize, usize),
}
impl Settled {
    /// The first of its kind in the first town of these people that has one.
    fn find(seed: u64, culture: u8, a: u16) -> Option<Settled> {
        use bloom_core::civ::{history::{History, Kind}, land::Land};
        let map = std::sync::Arc::new(bloom_core::world::map::Map::generate(seed));
        let h = History::write(&map);
        let land = std::sync::Arc::new(Land::settle(map.clone(), h, &|_, _| {}));
        let lot = land.towns.iter().enumerate().filter(|(_, t)| t.culture == culture && matches!(t.kind, Kind::Town | Kind::Capital)).find_map(|(ti, t)| t.lots.iter().position(|l| l.order.arch == a && l.plot == 0).map(|li| (ti, li)))?;
        eprintln!("{}, lot {}", land.history.places[lot.0].name, lot.1);
        Some(Settled { land, map, lot })
    }
    /// A whole place, and nothing else in that world has been laid out: one waits long enough as it is.
    fn place(seed: u64, culture: u8, kind: &str, call: Option<&str>, set: &str) -> Option<Settled> {
        use bloom_core::civ::{history::{History, Kind}, land::Land};
        let map = std::sync::Arc::new(bloom_core::world::map::Map::made(seed, &bloom_core::world::genesis::Genesis::said(set.replace(':', "=").split(';'))));
        let mut h = History::write(&map);
        let kind = match kind { "capital" => Kind::Capital, "town" => Kind::Town, "village" => Kind::Village, _ => Kind::Hamlet };
        let i = h.places.iter().position(|p| p.culture == culture && p.kind == kind && p.ended.is_none())?;
        for k in 0..h.places.len() { if k != i { if let Some(p) = h.places.get_mut(k) { if !p.kind.theirs() { p.kind = Kind::Outpost; } } } }
        if let (Some(p), Some(c)) = (h.places.get_mut(i), call.and_then(|c| serde_json::from_str(&format!("\"{c}\"")).ok())) { p.calling = c; }
        let land = std::sync::Arc::new(Land::settle(map.clone(), h, &|_, _| {}));
        Some(Settled { land, map, lot: (i, 0) })
    }
    /// So much of it, with its lowest corner at `o`.
    fn cut(&self, w: &mut World, o: (i32, i32, i32), who: (f32, f32, f32), bare: bool) {
        use bloom_core::world::{chunk::{Column, CS}, gen::Generator};
        let gen = Generator { map: self.map.clone(), over: Some(self.land.clone()) };
        let keys: Vec<(i32, i32)> = (o.2.div_euclid(CS)..=(o.2 + w.n[2] - 1).div_euclid(CS)).flat_map(|z| (o.0.div_euclid(CS)..=(o.0 + w.n[0] - 1).div_euclid(CS)).map(move |x| (x, z))).collect();
        let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::<Column>::new()));
        let t0 = std::time::Instant::now();
        std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop { let Some(k) = keys.get(next.fetch_add(1, Ordering::Relaxed)) else { return }; let c = gen.column(k.0, k.1); done.lock().expect("no panics").push(c); }); });
        let cols = done.into_inner().expect("no panics");
        eprintln!("{} columns in {} ms", cols.len(), t0.elapsed().as_millis());
        for c in &cols {
            for z in 0..CS { for x in 0..CS { for y in 0..w.n[1] { if o.1 + y > 0 && o.1 + y < 384 { w.put(c.cx * CS + x - o.0, y, c.cz * CS + z - o.2, c.get(x, o.1 + y, z)); } } } }
            for q in c.props.iter().filter(|_| !bare) {
                let p = Vec3::new(q.pos[0] - o.0 as f32, q.pos[1] - o.1 as f32, q.pos[2] - o.2 as f32);
                if p.x < 0.0 || p.z < 0.0 || p.x > w.n[0] as f32 || p.z > w.n[2] as f32 { continue }
                people(w, q, Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), p), who);
                w.model(&props::model(q.kind, q.culture, q.tier, q.seed, q.fill), p, q.yaw);
            }
        }
    }
    /// The ground, the streets and the neighbours, as they are in the world, turned so that the house stands as it was drawn.
    fn lay(&self, w: &mut World, at: (i32, i32, i32), who: (f32, f32, f32)) {
        use bloom_core::civ::canvas::rotate;
        use bloom_core::world::{chunk::{Column, CS}, gen::Generator};
        let s = self.land.towns[self.lot.0].lots[self.lot.1].stand;
        let gen = Generator { map: self.map.clone(), over: Some(self.land.clone()) };
        let mut cols: HashMap<(i32, i32), Column> = HashMap::new();
        for z in 0..w.n[2] {
            for x in 0..w.n[0] {
                let (wx, wz) = s.cell(x - at.0, z - at.2);
                let c = cols.entry((wx.div_euclid(CS), wz.div_euclid(CS))).or_insert_with_key(|k| gen.column(k.0, k.1));
                for y in 0..w.n[1] {
                    w.put(x, y, z, rotate(c.get(wx.rem_euclid(CS), s.y + y - at.1, wz.rem_euclid(CS)), (4 - s.rot) % 4));
                }
            }
        }
        for q in cols.values().flat_map(|c| &c.props) {
            let (a, b) = (q.pos[0] - s.x as f32, q.pos[2] - s.z as f32);
            let (x, z) = match s.rot { 0 => (a, b), 1 => (b, s.d as f32 - a), 2 => (s.w as f32 - a, s.d as f32 - b), _ => (s.w as f32 - b, a) };
            // (what is in the house itself is set down with the house)
            if x > 0.0 && z > 0.0 && x < s.w as f32 && z < s.d as f32 {
                continue;
            }
            let p = Vec3::new(at.0 as f32 + x, at.1 as f32 + q.pos[1] - s.y as f32, at.2 as f32 + z);
            if p.x < 0.0 || p.z < 0.0 || p.x > w.n[0] as f32 || p.z > w.n[2] as f32 {
                continue;
            }
            let yaw = q.yaw + s.rot as f32 * std::f32::consts::FRAC_PI_2;
            people(w, q, Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw), p), who);
            w.model(&props::model(q.kind, q.culture, q.tier, q.seed, q.fill), p, yaw);
        }
    }
}

struct Hit {
    t: f32,
    n: Vec3,
    c: Vec3,
    glow: f32,
    /// lets this much of what is behind it through
    clear: f32,
}

fn shape_of(w: &World, x: i32, y: i32, z: i32, s: State, out: &mut Vec<[f32; 6]>) {
    let q = &fast()[id(s) as usize];
    let m = meta(s) & 31;
    let near = |d: usize| w.get(x + DIR[d].0, y, z + DIR[d].1);
    let c = if q.kind == Kind::Mat || q.kind == Kind::Glass {
        if (shape::STAIR..shape::PANEL).contains(&m) { stair_form(s, near) } else if matches!(m, shape::WALL | shape::FENCE | shape::PANE) { (0..4).fold(0u8, |a, d| a | (joins(s, near(d)) as u8) << d) } else { 0 }
    } else {
        0
    };
    boxes(s, c, out);
}

fn sample(layer: u16, u: f32, v: f32) -> [u8; 4] {
    let c = &tex::all()[layer as usize];
    c.get(((u - u.floor()) * 32.0) as i32 & 31, ((v - v.floor()) * 32.0) as i32 & 31)
}

fn trace(w: &World, o: Vec3, d: Vec3, far: f32, shadow: bool, bx: &mut Vec<[f32; 6]>) -> Option<Hit> {
    let ft = fast();
    let mut p = [o.x.floor() as i32, o.y.floor() as i32, o.z.floor() as i32];
    let dd = [d.x, d.y, d.z];
    let oo = [o.x, o.y, o.z];
    let step = dd.map(|v| if v > 0.0 { 1 } else { -1 });
    let inv = dd.map(|v| if v.abs() < 1e-9 { 1e9 } else { 1.0 / v });
    let mut next = [0.0f32; 3];
    for i in 0..3 {
        let edge = if dd[i] > 0.0 { p[i] as f32 + 1.0 } else { p[i] as f32 };
        next[i] = (edge - oo[i]) * inv[i];
        if next[i] < 0.0 { next[i] = 1e9 }
    }
    let mut t = 0.0;
    for _ in 0..1600 {
        let s = w.get(p[0], p[1], p[2]);
        let mut best: Option<Hit> = None;
        if s != AIR {
            let q = &ft[id(s) as usize];
            let base = Vec3::new(p[0] as f32, p[1] as f32, p[2] as f32);
            if matches!(q.kind, Kind::Plant | Kind::Crop | Kind::Vine) {
                if !shadow {
                    // two crossed sheets, or one against a wall
                    let sheets: &[(Vec3, Vec3)] = if q.kind == Kind::Vine {
                        &[[(Vec3::new(0.0, 0.0, 0.04), Vec3::new(1.0, 0.0, 0.04))], [(Vec3::new(0.96, 0.0, 0.0), Vec3::new(0.96, 0.0, 1.0))], [(Vec3::new(0.0, 0.0, 0.96), Vec3::new(1.0, 0.0, 0.96))], [(Vec3::new(0.04, 0.0, 0.0), Vec3::new(0.04, 0.0, 1.0))]][(meta(s) & 3) as usize]
                    } else {
                        &[(Vec3::new(0.05, 0.0, 0.05), Vec3::new(0.95, 0.0, 0.95)), (Vec3::new(0.95, 0.0, 0.05), Vec3::new(0.05, 0.0, 0.95))]
                    };
                    for (a, b) in sheets {
                        let (a, e) = (base + *a, *b - *a);
                        let n = e.cross(Vec3::Y).normalize();
                        let k = d.dot(n);
                        if k.abs() < 1e-5 { continue }
                        let tt = (a - o).dot(n) / k;
                        let h = o + d * tt - a;
                        let (u, v) = (h.dot(e) / e.dot(e), h.y);
                        if tt > 1e-3 && (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) && best.as_ref().is_none_or(|b| tt < b.t) {
                            let c = sample(q.layers[1], u, 1.0 - v);
                            if c[3] > 40 {
                                best = Some(Hit { t: tt, n: Vec3::Y, c: colour(c, q.flags), glow: (c[3] == tex::GLOW) as u8 as f32, clear: 0.0 });
                            }
                        }
                    }
                }
            } else if q.kind == Kind::Model {
                // (its quads are in the other list)
            } else {
                shape_of(w, p[0], p[1], p[2], s, bx);
                if q.kind == Kind::Liquid {
                    bx.push([0.0, 0.0, 0.0, 1.0, if ft[id(w.get(p[0], p[1] + 1, p[2])) as usize].kind == Kind::Liquid { 1.0 } else { 0.875 }, 1.0]);
                }
                for b in bx.iter() {
                    let (mut t0, mut t1, mut ax, mut sg) = (-1e9f32, 1e9f32, 0usize, 1.0f32);
                    let mut miss = false;
                    for i in 0..3 {
                        let (lo, hi) = (p[i] as f32 + b[i], p[i] as f32 + b[i + 3]);
                        if dd[i].abs() < 1e-9 {
                            if oo[i] < lo || oo[i] > hi { miss = true }
                            continue;
                        }
                        let (mut a, mut c) = ((lo - oo[i]) * inv[i], (hi - oo[i]) * inv[i]);
                        let mut s = -1.0;
                        if a > c { std::mem::swap(&mut a, &mut c); s = 1.0 }
                        if a > t0 { (t0, ax, sg) = (a, i, s) }
                        t1 = t1.min(c);
                    }
                    if miss || t0 > t1 || t0 < 1e-3 || best.as_ref().is_some_and(|b| t0 >= b.t) {
                        continue;
                    }
                    let h = o + d * t0;
                    let l = h - base;
                    let (u, v, f) = match ax { 0 => (if sg > 0.0 { 1.0 - l.z } else { l.z }, 1.0 - l.y, 1), 2 => (if sg > 0.0 { l.x } else { 1.0 - l.x }, 1.0 - l.y, 1), _ => (l.x, l.z, if sg > 0.0 { 0 } else { 2 }) };
                    let upper = q.kind == Kind::Door && meta(s) & 8 != 0;
                    let c = sample(q.layers[if upper { 0 } else { f }], u, v);
                    if c[3] < 40 && q.kind != Kind::Liquid {
                        continue;
                    }
                    let see = matches!(q.kind, Kind::Glass | Kind::Liquid) && q.flags & f::CUT == 0 || q.kind == Kind::Door && q.flags & f::CUT == 0 && c[3] < 180;
                    let mut n = Vec3::ZERO;
                    n[ax] = sg;
                    let solid = if see { (c[3] as f32 / 255.0).clamp(0.12, 1.0) } else { 1.0 };
                    best = Some(Hit { t: t0, n, c: colour(c, q.flags), glow: if q.flags & f::GLOW != 0 || c[3] == tex::GLOW { 1.0 } else { 0.0 }, clear: if matches!(c[3], tex::GLOW | tex::TINT) { 0.0 } else { 1.0 - solid } });
                }
            }
        }
        if let Some(v) = w.at.get(&(p[0], p[1], p[2])) {
            for k in v {
                let q = &w.q[*k as usize];
                let n = q.n.normalize_or(Vec3::Y);
                let e = d.dot(n);
                if e.abs() < 1e-6 { continue }
                let tt = (q.p[0] - o).dot(n) / e;
                if tt < 1e-3 || best.as_ref().is_some_and(|b| tt >= b.t) { continue }
                let h = o + d * tt;
                // p goes top left, bottom left, bottom right, top right
                let (a, b) = (q.p[2] - q.p[1], q.p[0] - q.p[1]);
                let r = h - q.p[1];
                let (u, v) = (r.dot(a) / a.dot(a).max(1e-9), r.dot(b) / b.dot(b).max(1e-9));
                if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) { continue }
                let uv = q.uv[1] + (q.uv[2] - q.uv[1]) * u + (q.uv[0] - q.uv[1]) * v;
                let c = sample(q.layer, uv.x, uv.y);
                if c[3] < 40 { continue }
                let g = if q.flags & props::Q_GLOW != 0 { 1.0 } else { 0.0 };
                let col = colour(c, 0) * Vec3::new(q.tint[0] as f32, q.tint[1] as f32, q.tint[2] as f32) / 255.0;
                best = Some(Hit { t: tt, n: if e > 0.0 { -n } else { n }, c: col, glow: g, clear: if q.flags & props::Q_BLEND != 0 { 0.5 } else { 0.0 } });
            }
        }
        for k in w.near.get(&(p[0], p[1], p[2])).into_iter().flatten() {
            let q = &w.tri[*k as usize];
            let (e1, e2) = (q.p[1] - q.p[0], q.p[2] - q.p[0]);
            let h = d.cross(e2);
            let a = e1.dot(h);
            if a.abs() < 1e-10 { continue }
            let s = o - q.p[0];
            let u = s.dot(h) / a;
            let c = s.cross(e1);
            let v = d.dot(c) / a;
            if u < 0.0 || v < 0.0 || u + v > 1.0 { continue }
            let tt = e2.dot(c) / a;
            if tt < 1e-3 || best.as_ref().is_some_and(|b| tt >= b.t) { continue }
            let uv = q.uv[0] * (1.0 - u - v) + q.uv[1] * u + q.uv[2] * v;
            let tex = &w.skin[q.skin];
            let c = tex.get((uv.x * tex.w as f32) as i32, (uv.y * tex.h as f32) as i32);
            if c[3] < 128 { continue }
            let n = e1.cross(e2).normalize_or(Vec3::Y);
            best = Some(Hit { t: tt, n: if n.dot(d) > 0.0 { -n } else { n }, c: colour([c[0], c[1], c[2], 255], 0), glow: 0.10, clear: 0.0 });
        }
        let leave = next[0].min(next[1]).min(next[2]);
        if let Some(b) = best {
            if b.t <= leave + 1e-3 {
                return Some(b);
            }
        }
        let i = if next[0] < next[1] { if next[0] < next[2] { 0 } else { 2 } } else if next[1] < next[2] { 1 } else { 2 };
        t = next[i].max(t);
        if t > far || (step[i] < 0 && p[i] < -2) || (step[i] > 0 && p[i] > w.n[i] + 2) {
            return None;
        }
        p[i] += step[i];
        next[i] = ((if step[i] > 0 { p[i] as f32 + 1.0 } else { p[i] as f32 }) - oo[i]) * inv[i];
    }
    None
}

fn colour(c: [u8; 4], fl: u32) -> Vec3 {
    let v = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0;
    let v = if fl & (f::GRASS | f::FOLIAGE) != 0 && c[3] == tex::TINT { v * Vec3::new(0.55, 0.78, 0.36) } else { v };
    Vec3::new(v.x.powf(2.2), v.y.powf(2.2), v.z.powf(2.2))
}

fn sky(d: Vec3, sun: Vec3, night: f32) -> Vec3 {
    let k = d.y.max(0.0).powf(0.5);
    let day = Vec3::new(0.70, 0.83, 0.95).lerp(Vec3::new(0.18, 0.40, 0.78), k) + Vec3::new(1.0, 0.85, 0.6) * d.dot(sun).max(0.0).powf(300.0);
    day.lerp(Vec3::new(0.05, 0.04, 0.12).lerp(Vec3::new(0.008, 0.01, 0.035), k), night)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or("look.ppm".into());
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}=")).map(|s| s.to_string()));
    let num = |k: &str, d: f32| opt(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let list = |k: &str, d: &str| -> Vec<u8> { opt(k).unwrap_or(d.into()).split(',').filter_map(|v| v.parse().ok()).collect() };
    let (iw, ih) = opt("size").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap_or(960usize), b.parse().unwrap_or(600usize)))).unwrap_or((960, 600));
    let names: Vec<String> = opt("arch").unwrap_or(if opt("furniture").is_some() { String::new() } else { "cottage".into() }).split(',').map(|s| s.replace('_', " ")).collect();
    let row = num("row", 0.0) > 0.0;
    let look = num("look", 0.0) as u8;
    let mut plans = vec![];
    for n in &names {
        let Some(a) = find(n) else { if !n.is_empty() { eprintln!("nothing is called {n}") } continue };
        for c in list("culture", "0") {
            for t in list("tier", "2") {
                for s in list("seed", "1") {
                    if !builds(c, a) { continue }
                    // `form=3`: of the third family of houses of theirs, each a child of it; `form=0` as they were drawn once
                    let family = num("form", 1.0) as u64;
                    let form = if family == 0 { guild::gene::Gene(0) } else { guild::gene::Gene::of(c, family).child(c, num("stray", 0.3), &mut bloom_core::rng::Rng::new(s as u64 * 977 + plans.len() as u64)) };
                    let form = match opt("graft").and_then(|v| v.parse().ok()) { Some(v) => form.with(guild::gene::Of::Graft, v), None => form }.0;
                    plans.push((plans.len(), plan::Order { arch: a, culture: c, tier: t, seed: s as u64, attached: [false; 4], w: num("w", 0.0) as i32, d: num("d", 0.0) as i32, look, wear: num("wear", 0.0) as u8, fit: None, form, face: num("face", 0.0) as u8, high: num("high", 0.0) as u8 }));
                }
            }
        }
    }
    let total = plans.len();
    for (i, o) in &mut plans {
        if row {
            o.attached = [false, *i > 0, false, *i + 1 < total];
        }
    }
    // facing north, a row reads from east to west; so lay it out that way
    let mut plans: Vec<plan::Plan> = plans.iter().rev().map(|(_, o)| plan::build(o)).collect();
    if let Some(v) = opt("furniture") {
        let (c, tier) = (list("culture", "2")[0], list("tier", "2")[0]);
        let wide = num("across", 14.0);
        let v: Vec<u16> = v.split(',').filter_map(|n| { let n = n.replace('_', " "); let k = props::kind(&n); if k.is_none() { eprintln!("nothing is called {n}") } k }).collect();
        // rows of them, the tall ones no further back than they were asked for
        let (mut at, mut x, mut z, mut deep) = (vec![], 0.6f32, 0.0f32, 0.0f32);
        for k in &v {
            let [w, _, d] = props::DEFS[*k as usize].size.map(|v| v / 32.0);
            if x + w + 0.6 > wide {
                (x, z, deep) = (0.6, z + deep + num("gap", 1.4), 0.0);
            }
            at.push((*k, x + w * 0.5, z + d * 0.5));
            x += w + 0.7;
            deep = deep.max(d);
        }
        let mut p = plan::build(&plan::Order { arch: COTTAGE, culture: 0, tier: 1, seed: 1, attached: [false; 4], w: 0, d: 0, look: 0, wear: 0, fit: None, form: 0, face: 0, high: 0 });
        let (w, d) = (wide.ceil() as i32 + 1, (z + deep).ceil() as i32 + 2);
        p.c = bloom_core::civ::canvas::Canvas::new(w, d, 6, 1);
        let floor = match opt("ground").as_deref() { Some("paved") => PAVER, Some("asphalt") => ASPHALT, _ => CONCRETE_DARK };
        p.c.fill((0, 0, 0), (w - 1, 0, d - 1), floor);
        for (i, (k, x, z)) in at.into_iter().enumerate() {
            p.c.prop(k, x + 0.5, 1.0, z + 1.0, num("face", 0.0), c, tier, (num("seed", 7.0) as u32).wrapping_add(i as u32 * 77));
            if num("fill", 1.0) != 1.0 {
                p.c.props.last_mut().expect("just put there").fill = num("fill", 1.0);
            }
        }
        plans = vec![p];
    }
    let town = opt("town").and_then(|v| {
        let v: Vec<u64> = v.split(',').filter_map(|q| q.parse().ok()).collect();
        let a = find(names.first()?)?;
        Settled::find(*v.first()?, *v.get(1)? as u8, a)
    });
    if let Some(s) = &town {
        plans = vec![plan::build(&s.land.towns[s.lot.0].lots[s.lot.1].order)];
    }
    let place = opt("place").and_then(|v| {
        let v: Vec<&str> = v.split(',').collect();
        Settled::place(v.first()?.parse().ok()?, v.get(1)?.parse().ok()?, v.get(2).unwrap_or(&"town"), opt("call").as_deref(), &opt("with").unwrap_or_default())
    });
    if plans.is_empty() && place.is_none() { return }
    if place.is_some() { plans.clear(); }
    #[allow(non_snake_case)]
    let EDGE: i32 = if town.is_some() { num("wide", 44.0) as i32 } else { 10 };
    // (as much earth as the deepest cellar needs)
    #[allow(non_snake_case)]
    let G: i32 = plans.iter().map(|p| p.c.below).max().unwrap_or(0).max(if town.is_some() { 14 } else { 4 }) + 1;
    let gap = if row { 0 } else { num("gap", 5.0) as i32 };
    let front = plans.iter().map(|p| p.c.d).max().unwrap_or(1);
    let n = [EDGE * 2 + plans.iter().map(|p| p.c.w + gap).sum::<i32>(), G + plans.iter().map(|p| p.c.h).max().unwrap_or(1).max(if town.is_some() { 60 } else { 1 }), EDGE * 2 + front + 6];
    // (a whole place: so far to each side of a spot in it, from under its ground to over its roofs)
    let n = if place.is_some() { let k = num("wide", 90.0) as i32 * 2; [k, num("tall", 120.0) as i32, k] } else { n };
    let mut w = World { n, b: vec![AIR; (n[0] * n[1] * n[2]) as usize], q: vec![], at: HashMap::new(), tri: vec![], near: HashMap::new(), skin: vec![] };
    if let Some(s) = &place {
        let t = &s.land.towns[s.lot.0];
        let off: Vec<i32> = opt("off").map_or(vec![0, 0], |v| v.split(',').filter_map(|q| q.parse().ok()).collect());
        let mut c = (t.x0 + t.n / 2 + off[0], t.z0 + t.n / 2 + off[1]);
        if let Some(k) = opt("see").and_then(|k| k.parse::<u8>().ok()) {
            let v: Vec<_> = t.runs.iter().filter(|r| r.sort == k).collect();
            eprintln!("{} of those", v.len());
            if let Some(r) = v.get(num("nth", 0.0) as usize) { c = (((r.a[0] + r.b[0]) * 0.5) as i32 + off[0], ((r.a[1] + r.b[1]) * 0.5) as i32 + off[1]); }
        }
        if let Some(k) = opt("tile").and_then(|k| k.parse::<u8>().ok()) {
            let v: Vec<usize> = (0..t.tile.len()).filter(|i| t.tile.at(*i) == k).collect();
            if let Some(i) = v.get((v.len() as f32 * num("part", 0.5)) as usize) { c = (t.x0 + *i as i32 % t.n + off[0], t.z0 + *i as i32 / t.n + off[1]); }
        }
        if let Some(a) = opt("lot").and_then(|n| find(&n.replace('_', " "))) {
            let v: Vec<_> = t.lots.iter().filter(|l| l.order.arch == a).collect();
            eprintln!("{} of those", v.len());
            if let Some(l) = v.get(num("nth", 0.0) as usize) { let (w, d) = l.stand.span(); c = (l.stand.x + w / 2 + off[0], l.stand.z + d / 2 + off[1]); eprintln!("looks {}", ["north", "east", "south", "west"][l.stand.rot as usize % 4]); }
        }
        let y = s.land.level(c.0 as f32, c.1 as f32) as i32;
        eprintln!("{}: {} lots, {} runs, at {:?}, ground {y}", s.land.history.places[s.lot.0].name, t.lots.len(), t.runs.len(), (c.0 - t.x0 - t.n / 2, c.1 - t.z0 - t.n / 2));
        s.cut(&mut w, (c.0 - n[0] / 2, y - num("deep", 24.0) as i32, c.1 - n[2] / 2), (num("heads", 0.0), num("bodies", 0.0), num("parts", 0.0)), num("bare", 0.0) > 0.0);
    }
    let top = match opt("ground").as_deref() { Some("paved") => PAVER, Some("sand") => SAND, Some("snow") => SNOW, _ => GRASS };
    for z in 0..if place.is_some() { 0 } else { n[2] } {
        for x in 0..n[0] {
            for y in 0..=G { w.put(x, y, z, if y < G { DIRT } else if z < EDGE + 5 && z > EDGE - 1 { if row || top != GRASS { PAVER } else { PATH } } else { top }) }
        }
    }
    if opt("ground").as_deref() == Some("sea") {
        for z in EDGE + 12..n[2] { for x in 0..n[0] { for y in 0..=G { w.put(x, y, z, if y == G { AIR } else if y == 0 { SAND } else { WATER }) } } }
    }
    if let Some(s) = &town {
        s.lay(&mut w, (EDGE, G, EDGE + 6), (num("heads", 0.0), num("bodies", 0.0), num("parts", 0.0)));
    }
    let mut x0 = EDGE;
    let (mut tallest, mut blocks) = (0, 0);
    for p in &plans {
        for y in -p.c.below..p.c.h {
            for z in 0..p.c.d {
                for x in 0..p.c.w {
                    let s = p.c.get(x, y, z);
                    if s != KEEP {
                        w.put(x0 + x, G + y, EDGE + 6 + z, s);
                        if s != AIR && y > 0 { tallest = tallest.max(y); blocks += 1 }
                    }
                }
            }
        }
        let who = (num("heads", 0.0), num("bodies", 0.0), num("parts", 0.0));
        for q in &p.c.props {
            if who.0 + who.1 + who.2 > 0.0 {
                let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), Vec3::new(x0 as f32 + q.pos[0], G as f32 + q.pos[1], (EDGE + 6) as f32 + q.pos[2]));
                people(&mut w, q, at, who);
            }
            let v = props::model(q.kind, q.culture, q.tier, q.seed, q.fill);
            w.model(&v, Vec3::new(x0 as f32 + q.pos[0], G as f32 + q.pos[1], (EDGE + 6) as f32 + q.pos[2]), q.yaw);
        }
        for m in &p.c.movers {
            let (off, turn) = m.pose(num("t", 7.0), 4.0, num("hour", 10.0));
            w.turned(&m.quads(), Vec3::new(x0 as f32 + m.at[0], G as f32 + m.at[1], (EDGE + 6) as f32 + m.at[2]) + off, turn);
        }
        eprintln!("{} ({}, tier {}): {} x {} x {}, {} storeys, {} props, {} rooms", ARCHES[p.order.arch as usize].name, p.order.culture, p.order.tier, p.c.w, p.c.d, p.c.h, p.storeys, p.c.props.len(), p.c.rooms.len());
        x0 += p.c.w + gap;
    }
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                let s = w.get(x, y, z);
                if fast()[id(s) as usize].kind == Kind::Model {
                    let v = props::station(id(s), (meta(s) >> 2) as u8, 7);
                    w.model(&v, Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5), -((meta(s) & 3) as f32) * std::f32::consts::FRAC_PI_2);
                }
            }
        }
    }
    if let Some(c) = opt("cut") {
        let (k, v) = c.split_at(1);
        let v: i32 = v.trim_start_matches(':').parse().unwrap_or(5);
        for z in 0..n[2] { for y in G + 1..n[1] { for x in 0..n[0] {
            if k == "y" && y > G + v || k == "z" && z < EDGE + 6 + v && z >= EDGE + 6 { w.put(x, y, z, AIR) }
        } } }
        let keep = |p: Vec3| !(k == "y" && p.y > (G + v + 1) as f32 || k == "z" && p.z < (EDGE + 6 + v) as f32);
        let gone: Vec<bool> = w.q.iter().map(|q| !keep(q.p[0])).collect();
        for v in w.at.values_mut() { v.retain(|i| !gone[*i as usize]) }
        let gone: Vec<bool> = w.tri.iter().map(|q| !keep(q.p[0])).collect();
        for v in w.near.values_mut() { v.retain(|i| !gone[*i as usize]) }
    }
    // ---- where to stand
    let hour = num("hour", 10.0);
    let night = if (6.2..18.8).contains(&hour) { 0.0 } else { 1.0 };
    let a = (hour - 12.0) / 12.0 * std::f32::consts::PI;
    let sun = Vec3::new(-a.sin(), a.cos().max(0.25) * 0.85, -0.62).normalize();
    let (yaw, pitch) = (num("yaw", 24.0).to_radians(), num("pitch", -14.0).to_radians());
    let fwd = Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
    let right = fwd.cross(Vec3::Y).normalize();
    let up = right.cross(fwd);
    let fov = 0.62f32;
    let aspect = iw as f32 / ih as f32;
    let eye = if place.is_some() {
        // (looking at a spot over the middle of it, from so far away)
        let v: Vec<f32> = opt("at").map_or(vec![0.0, 8.0, 0.0], |p| p.split(',').filter_map(|v| v.parse().ok()).collect());
        Vec3::new(n[0] as f32 * 0.5 + v[0], num("deep", 24.0) + v[1], n[2] as f32 * 0.5 + v[2]) - fwd * num("far", 90.0)
    } else if let Some(p) = opt("at") {
        let v: Vec<f32> = p.split(',').filter_map(|v| v.parse().ok()).collect();
        Vec3::new(EDGE as f32 + v[0], G as f32 + v[1], (EDGE + 6) as f32 + v[2])
    } else {
        let wide = (n[0] - EDGE * 2) as f32;
        let mid = Vec3::new(n[0] as f32 * 0.5, G as f32 + tallest as f32 * num("aim", 0.42), EDGE as f32 + 6.0 + front as f32 * 0.4);
        let far = ((wide * 0.5 + front as f32 * 0.35) / (fov * aspect)).max((tallest as f32 * 0.62 + 3.0) / fov) * 1.12 / num("zoom", 1.0);
        mid - fwd * far
    };
    let mut px = vec![0u8; iw * ih * 3];
    let next = AtomicUsize::new(0);
    let rows: Vec<Mutex<&mut [u8]>> = px.chunks_mut(iw * 3).map(Mutex::new).collect();
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| {
                let mut bx = Vec::with_capacity(8);
                loop {
                    let y = next.fetch_add(1, Ordering::Relaxed);
                    if y >= ih { return }
                    let mut line = rows[y].lock().expect("a row");
                    for x in 0..iw {
                        let (u, v) = ((x as f32 + 0.5) / iw as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / ih as f32 * 2.0);
                        let d = (fwd + right * u * fov * aspect + up * v * fov).normalize();
                        let (mut c, mut left, mut o) = (Vec3::ZERO, 1.0f32, eye);
                        for _ in 0..6 {
                            let Some(h) = trace(&w, o, d, 900.0, false, &mut bx) else { c += sky(d, sun, night) * left; break };
                            let p = o + d * h.t;
                            let lit = p + h.n * 0.01;
                            let shade = if night > 0.0 { 0.0 } else if h.n.dot(sun) > 0.0 { trace(&w, lit, sun, 200.0, true, &mut bx).map_or(1.0, |q| q.clear * 0.8) } else { 0.0 };
                            // a handful of looks round about for the sky's share
                            let mut open = 0.0;
                            let j = ((x * 7 + y * 13) % 16) as f32 / 16.0;
                            for k in 0..5 {
                                let a = (k as f32 + j) * 1.2566;
                                let t = if h.n.x.abs() > 0.5 { Vec3::Y } else { Vec3::X };
                                let b = h.n.cross(t).normalize();
                                let r = (h.n * 0.62 + (t * a.cos() + b * a.sin()) * 0.78).normalize();
                                open += trace(&w, lit, r, 9.0, true, &mut bx).map_or(1.0, |q| (q.t / 9.0).min(1.0) * 0.7 + q.glow * 0.6);
                            }
                            open /= 5.0;
                            let amb = Vec3::new(0.40, 0.48, 0.62).lerp(Vec3::new(0.05, 0.055, 0.10), night) * open * (0.72 + 0.28 * h.n.y);
                            let l = Vec3::new(1.55, 1.38, 1.12) * h.n.dot(sun).max(0.0) * shade + amb + Vec3::splat(h.glow * 1.7);
                            let mut k = h.c * l;
                            if h.clear > 0.0 {
                                k += sky((d - h.n * 2.0 * d.dot(h.n)).normalize(), sun, night) * 0.22;
                            }
                            c += k * left * (1.0 - h.clear);
                            left *= h.clear;
                            if left < 0.04 { break }
                            o = p + d * 0.002;
                        }
                        for i in 0..3 {
                            let v = c[i] * 1.15;
                            let v = (v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14);
                            line[x * 3 + i] = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
                        }
                    }
                }
            });
        }
    });
    drop(rows);
    eprintln!("{blocks} blocks, {tallest} high, {} quads of furniture", w.q.len());
    let mut f = format!("P6 {iw} {ih} 255\n").into_bytes();
    f.extend(px);
    std::fs::write(out, f).expect("cannot write there");
}
