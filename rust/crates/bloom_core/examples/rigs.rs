//! Machines with joints, at any moment of what they do, on one sheet, with somebody in them: without the engine, in a second or two.
//!
//! ```bash
//! cargo run --profile quick -p bloom_core --example rigs -- out.ppm "kind=disassembly frame" n=12
//! ```
//!
//! `at=2,4.5,9` the moments, seconds from the beginning, or `n=12` of them spread over the whole of it (`from=` `to=` for a stretch);
//! `dice=3` another time through; `cols=4 cell=460x460`; `yaw pitch zoom up` move the eye, which looks at the machine from the front;
//! `culture tier fill`; `load=nandroid:3` whom it has (`none` for nobody, `head:3` for only a head, `arm`, `leg`, `cube`, `loose`, `metal`), `lose=left_arm,right_leg` what
//! is not on them any more, `off=1` with nobody in, `fear=0..1`; `way=2` or `way=slowly` which of its ways; `seats=6` so many heads in its places; `to=12` which place;
//! `idle=1` with nothing in it; `voice heat full jam`; `dark=1` by its own light alone; `list=1` says what the beats are;
//! `check=1` draws nothing, and says what is wrong with it.
use bloom_core::anim::{laid, servo::Make, Animator, Drive, Stance, Style};
use bloom_core::body::build::PersonLook;
use bloom_core::body::{face, shape::Condition, skeleton::NB};
use bloom_core::color::Canvas;
use bloom_core::droid::{code::Cast, form, Class, Droid, Lump, Seat};
use bloom_core::world::props::{self, Motion, Now, Quad, DEFS, Q_BLEND, Q_GLOW};
use bloom_core::world::rig::{self, place, Cargo, Cue, Does, Grip, Sort, Stuff};
use bloom_core::world::tex;
use glam::{Affine3A, Quat, Vec2, Vec3};

/// A corner, as the painter wants it: where, which way the face looks, and where on the picture.
#[derive(Clone, Copy)]
struct V {
    p: Vec3,
    uv: Vec2,
}
/// What a triangle is painted with.
#[derive(Clone, Copy)]
enum Ink<'a> {
    Tile(u16, Vec3, bool, bool),
    Sheet(&'a Canvas),
}
struct Lamp {
    at: Vec3,
    far: f32,
    hue: Vec3,
}
struct Easel {
    w: usize,
    h: usize,
    c: Vec<Vec3>,
    z: Vec<f32>,
    eye: Vec3,
    turn: Quat,
    zoom: f32,
    lamps: Vec<Lamp>,
    dark: bool,
}
fn hue(v: u32) -> Vec3 {
    Vec3::new((v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32).powf(2.2) / 255f32.powf(2.2)
}
impl Easel {
    fn see(&self, p: Vec3) -> Vec3 {
        self.turn.inverse() * (p - self.eye)
    }
    /// The light on a face that looks that way, there.
    fn light(&self, p: Vec3, n: Vec3) -> Vec3 {
        let k = if self.dark { 0.10 } else { 1.0 };
        let key = Vec3::new(-0.45, 0.75, -0.62).normalize();
        let rim = Vec3::new(0.55, -0.35, 0.75).normalize();
        let mut l = (Vec3::new(0.10, 0.095, 0.10) + Vec3::new(0.62, 0.55, 0.46) * n.dot(key).max(0.0) + Vec3::new(0.55, 0.22, 0.07) * n.dot(rim).max(0.0) + Vec3::new(0.05, 0.05, 0.06) * n.y.max(0.0)) * k;
        for q in &self.lamps {
            let d = q.at - p;
            let r = d.length();
            if r < q.far {
                l += q.hue * (1.0 - r / q.far).powi(2) * (0.25 + 0.75 * (d / r.max(0.1)).dot(n).max(0.0)) * 1.5;
            }
        }
        l
    }
    fn tri(&mut self, v: [V; 3], n: Vec3, ink: Ink) {
        const NEAR: f32 = 4.0;
        let q = v.map(|v| (self.see(v.p), v));
        // what is behind the eye is cut off
        let mut poly: Vec<(Vec3, Vec2)> = vec![];
        for i in 0..3 {
            let (a, b) = (q[i], q[(i + 1) % 3]);
            if a.0.z < -NEAR {
                poly.push((a.0, a.1.uv));
            }
            if (a.0.z < -NEAR) != (b.0.z < -NEAR) {
                let k = (-NEAR - a.0.z) / (b.0.z - a.0.z);
                poly.push((a.0.lerp(b.0, k), a.1.uv.lerp(b.1.uv, k)));
            }
        }
        let mid = (v[0].p + v[1].p + v[2].p) / 3.0;
        let n = if n.dot(self.eye - mid) < 0.0 { -n } else { n };
        // (light is worked out at the corners of a face, as the game does it, and in the middle of it)
        let lit = self.light(mid, n);
        for i in 1..poly.len().max(2) - 1 {
            let t = [poly[0], poly[i], poly[i + 1]];
            let f = self.zoom * self.h as f32 * 0.5;
            let s = t.map(|(p, uv)| (Vec2::new(self.w as f32 * 0.5 + p.x / -p.z * f, self.h as f32 * 0.5 - p.y / -p.z * f), 1.0 / -p.z, uv));
            let area = (s[1].0 - s[0].0).perp_dot(s[2].0 - s[0].0);
            if area.abs() < 1e-6 {
                continue;
            }
            let (lo, hi) = (s[0].0.min(s[1].0).min(s[2].0), s[0].0.max(s[1].0).max(s[2].0));
            for y in lo.y.floor().max(0.0) as usize..=(hi.y.ceil().min(self.h as f32 - 1.0)).max(0.0) as usize {
                for x in lo.x.floor().max(0.0) as usize..=(hi.x.ceil().min(self.w as f32 - 1.0)).max(0.0) as usize {
                    let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let a = (s[1].0 - p).perp_dot(s[2].0 - p) / area;
                    let b = (s[2].0 - p).perp_dot(s[0].0 - p) / area;
                    let c = 1.0 - a - b;
                    if a < 0.0 || b < 0.0 || c < 0.0 {
                        continue;
                    }
                    let iz = a * s[0].1 + b * s[1].1 + c * s[2].1;
                    let i = y * self.w + x;
                    if iz <= self.z[i] {
                        continue;
                    }
                    let uv = (s[0].2 * s[0].1 * a + s[1].2 * s[1].1 * b + s[2].2 * s[2].1 * c) / iz;
                    match ink {
                        Ink::Tile(layer, tint, glow, sheer) => {
                            let t = tex::all()[layer as usize].get(((uv.x - uv.x.floor()) * 32.0) as i32 & 31, ((uv.y - uv.y.floor()) * 32.0) as i32 & 31);
                            if t[3] < 40 {
                                continue;
                            }
                            let col = Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32).powf(2.2) / 255f32.powf(2.2) * tint;
                            let shine = glow || t[3] == tex::GLOW;
                            let out = if shine { col * 2.6 } else { col * lit };
                            if sheer {
                                self.c[i] = self.c[i].lerp(out, 0.42);
                            } else {
                                (self.c[i], self.z[i]) = (out, iz);
                            }
                        }
                        Ink::Sheet(c) => {
                            let t = c.get((uv.x * c.w as f32) as i32, (uv.y * c.h as f32) as i32);
                            if t[3] < 128 {
                                continue;
                            }
                            let col = Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32).powf(2.2) / 255f32.powf(2.2);
                            (self.c[i], self.z[i]) = (if t[3] == tex::GLOW { col * 2.4 } else { col * lit * 1.1 }, iz);
                        }
                    }
                }
            }
        }
    }
    fn quad(&mut self, q: &Quad, m: &Affine3A) {
        let p = q.p.map(|p| m.transform_point3(p));
        let n = m.transform_vector3(q.n).normalize_or(Vec3::Y);
        let ink = Ink::Tile(q.layer, Vec3::new(q.tint[0] as f32, q.tint[1] as f32, q.tint[2] as f32).powf(2.2) / 255f32.powf(2.2), q.flags & Q_GLOW != 0, q.flags & Q_BLEND != 0);
        let v = |i: usize| V { p: p[i], uv: q.uv[i] };
        self.tri([v(0), v(1), v(2)], n, ink);
        self.tri([v(0), v(2), v(3)], n, ink);
    }
    /// Something bright and soft, that nothing is hidden by.
    fn blob(&mut self, at: Vec3, r: f32, col: Vec3) {
        let p = self.see(at);
        if p.z > -4.0 {
            return;
        }
        let f = self.zoom * self.h as f32 * 0.5 / -p.z;
        let (x, y, r) = (self.w as f32 * 0.5 + p.x * f, self.h as f32 * 0.5 - p.y * f, (r * f).max(0.7));
        for j in (y - r).floor().max(0.0) as usize..=((y + r).ceil().min(self.h as f32 - 1.0)).max(0.0) as usize {
            for i in (x - r).floor().max(0.0) as usize..=((x + r).ceil().min(self.w as f32 - 1.0)).max(0.0) as usize {
                let d = (i as f32 + 0.5 - x).hypot(j as f32 + 0.5 - y) / r;
                if d < 1.0 && self.z[j * self.w + i] < 1.0 / -p.z * 1.02 {
                    self.c[j * self.w + i] += col * (1.0 - d).powf(1.6);
                }
            }
        }
    }
}

/// Somebody, or a piece of them, ready to be drawn.
struct Body {
    mesh: bloom_core::body::build::PersonMesh,
    an: Animator,
    make: Make,
}
fn somebody(d: &Droid, seed: u64) -> Body {
    let cast = Cast::plain();
    let f = form::Figure::of(d, cast, 0.9);
    let look = PersonLook { pheno: d.model().build.person(cast.size), cond: Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: Some(std::sync::Arc::new(f.clone())) };
    let mesh = form::build(&look, &f);
    Body { an: Animator::new(mesh.shape.clone(), Style::of(false, 0.5, 0.7, 0.4), true, seed), mesh, make: Make::of(d, &cast) }
}
/// What lies in one of its hands.
#[derive(Clone)]
enum It {
    Who(Box<Droid>),
    Bit(Lump),
    Cube,
    Heap,
    Melt,
}
fn droid(c: Class, i: u8, seed: u64) -> Droid {
    let mut d = Droid::new(c, i, &mut bloom_core::rng::Rng::new(seed ^ 0xD01));
    d.head.soul = 7;
    d
}
fn only_a_head(mut d: Droid) -> Droid {
    d.take(Seat::Torso);
    d
}
fn whom(what: &str, lose: &str, off: bool, seed: u64) -> Option<(It, Cargo)> {
    let (c, i) = what.split_once(':').map_or((what, 0), |(a, b)| (a, b.parse().unwrap_or(0)));
    let bit = |s: Seat| droid(Class::Fembot, i, seed).take(s).map(|l| (It::Bit(l), Cargo::a_limb(!s.arm())));
    let c = match c {
        "none" => return None,
        "arm" => return bit(Seat::ArmL),
        "leg" => return bit(Seat::LegL),
        "cube" => { let mut l = Cargo::somebody(); l.undergoes(Does::Cubes, &mut 0); return Some((It::Cube, l)) }
        "loose" => return Some((It::Heap, Cargo { sort: Sort::Loose, half: Vec3::new(10.0, 4.0, 8.0), has: 0, soul: false, awake: false, ..Cargo::somebody() })),
        "metal" => return Some((It::Melt, Cargo { sort: Sort::Metal, half: Vec3::new(8.0, 3.0, 5.0), has: 0, soul: false, awake: false, ..Cargo::somebody() })),
        "head" => Class::Nandroid,
        c => Class::by_name(c).unwrap_or(Class::Basic),
    };
    let mut d = droid(c, i, seed);
    d.on = !off;
    if what.starts_with("head") {
        d = only_a_head(d);
    }
    for s in Seat::ALL.into_iter().filter(|s| lose.split(',').any(|l| l == s.name().replace(' ', "_"))) {
        d.take(s);
    }
    let c = rig::cargo(&d, 0.9);
    Some((It::Who(Box::new(d)), c))
}
/// What has become of all of it, so many seconds into a plan.
fn after(first: &It, plan: &[rig::Beat], secs: f32, seed: u64) -> Vec<(u8, It)> {
    let mut v: Vec<(u8, It)> = vec![(0, first.clone())];
    let mut sum = 0.0;
    for (n, b) in plan.iter().enumerate() {
        if sum + b.secs * b.when > secs {
            break;
        }
        sum += b.secs;
        let at = |v: &Vec<(u8, It)>, h: u8| v.iter().position(|x| x.0 == h);
        match b.does {
            Does::Takes(s, h) => if let Some(It::Who(d)) = v.first().map(|x| x.1.clone()).filter(|_| v[0].0 == 0) {
                let mut d = *d;
                if s == Seat::Head {
                    // the head is whoever it was, and what stays is only a thing
                    if let Some(l) = d.torso.is_some().then(|| { let mut e = d.clone(); e.take(Seat::Torso) }).flatten() {
                        v[0].1 = It::Bit(l);
                    }
                    v.push((h, It::Who(Box::new(only_a_head(d)))));
                } else if let Some(l) = d.take(s) {
                    v[0].1 = It::Who(Box::new(d));
                    v.push((h, It::Bit(l)));
                }
            },
            Does::Fits(s, h) => if let (Some(i), Some(It::Who(d))) = (at(&v, h), v.first().map(|x| x.1.clone())) {
                let mut d = *d;
                if let It::Bit(l) = &v[i].1 { d.fit(*l, s); }
                v[0].1 = It::Who(Box::new(d));
                v.remove(i);
            },
            Does::Fetches(s, h) => if let Some(l) = droid(Class::ALL[(n + seed as usize) % Class::ALL.len()], n as u8, seed + n as u64).take(s) { v.push((h, It::Bit(l))) },
            Does::Copies(h) => match v.first().cloned() {
                Some((_, It::Who(d))) => { let mut e = only_a_head(*d); e.on = false; v.push((h, It::Who(Box::new(e)))) }
                Some((_, it)) => v.push((h, it)),
                None => {}
            },
            Does::Gives(h, _) => v.retain(|x| x.0 != h),
            Does::Joins(h) => v.retain(|x| x.0 != h),
            Does::Sleeps(h) | Does::Wakes(h) => if let Some(i) = at(&v, h) { if let It::Who(d) = &mut v[i].1 { d.on = matches!(b.does, Does::Wakes(_)) } },
            Does::Cubes | Does::Flattens => if let Some(x) = v.first_mut() { x.1 = It::Cube },
            Does::Shreds => if let Some(x) = v.first_mut() { x.1 = It::Heap },
            Does::Melts => if let Some(x) = v.first_mut() { x.1 = It::Melt },
            _ => {}
        }
    }
    v
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or("rigs.ppm".into());
    let opt = |k: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}=")).map(|s| s.to_string()));
    let num = |k: &str, d: f32| opt(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let name = opt("kind").unwrap_or("disassembly frame".into()).replace('_', " ");
    let Some(q) = rig::all().find(|r| r.calls == name || DEFS[r.kind as usize].name == name) else {
        for r in rig::all() {
            println!("{} ({}): {}", DEFS[r.kind as usize].name, r.calls, r.ways.iter().map(|w| w.calls).collect::<Vec<_>>().join(", "));
        }
        return;
    };
    let kind = q.kind;
    if num("check", 0.0) > 0.0 {
        let bad = rig::faults(q);
        println!("{}: {}", q.calls, if bad.is_empty() { "there is nothing wrong with it".into() } else { format!("{} things are wrong with it:\n  {}", bad.len(), bad.join("\n  ")) });
        return;
    }
    let (cw, ch) = opt("cell").and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((460usize, 460usize));
    let dice = num("dice", 3.0) as u32;
    let way = opt("way").map_or(0, |w| q.ways.iter().position(|x| x.calls == w.replace('_', " ")).unwrap_or(w.parse().unwrap_or(0))) as u8;
    let first = whom(&opt("load").unwrap_or("basic".into()), &opt("lose").unwrap_or_default(), num("off", 0.0) > 0.0, dice as u64);
    let load = first.as_ref().map(|d| Cargo { fear: num("fear", 0.9), to: num("to", (dice % 7) as f32) as u8, ..d.1 });
    let seats = num("seats", 0.0) as u8;
    let sat: Vec<Droid> = (0..seats).map(|i| only_a_head(droid([Class::Nandroid, Class::Fembot, Class::Basic, Class::Labor, Class::Misc][i as usize % 5], i * 3 + dice as u8, i as u64 + 5))).collect();
    let plan = load.map_or(vec![], |l| q.planned(way, &l, dice));
    let whole: f32 = plan.iter().map(|b| b.secs).sum::<f32>().max(if plan.is_empty() { 12.0 } else { 0.0 });
    let (culture, tier, fill) = (num("culture", DEFS[kind as usize].who.trailing_zeros() as f32) as u8, num("tier", 2.0) as u8, num("fill", 1.0));
    let (still, loose) = props::built(q.draw, culture, tier, 5, fill);
    if num("list", 0.0) > 0.0 {
        let mut t = 0.0;
        for b in &plan {
            println!("{t:6.2}  beat {:2} about {} for {:.2} s{}  {:?}", b.what, b.arg, b.secs, if b.does == Does::Nothing { String::new() } else { format!(": {:?} at {:.2}", b.does, b.when) }, (q.feels)(b));
            t += b.secs;
        }
        println!("ways: {}", q.ways.iter().map(|w| w.calls).collect::<Vec<_>>().join(", "));
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let whole_of_it = loose.iter().flat_map(|(p, v)| v.iter().map(|q| Quad { p: q.p.map(|x| x + p.at), ..*q })).collect::<Vec<_>>();
    for x in still.iter().chain(&whole_of_it) {
        for p in x.p {
            (lo, hi) = (lo.min(p), hi.max(p));
        }
    }
    println!("{}: {} faces that stand still, {} on {} parts; {whole:.1} s; from {:.0} to {:.0}", q.calls, still.len(), loose.iter().map(|q| q.1.len()).sum::<usize>(), loose.len(), lo, hi);
    let n = num("n", 12.0) as usize;
    let (a, b) = (num("from", 0.0), num("to_s", whole));
    let moments: Vec<f32> = opt("at").map_or_else(|| (0..n).map(|i| a + (b - a) * (i as f32 + 0.5) / n as f32).collect(), |v| v.split(',').filter_map(|x| x.parse().ok()).collect());
    let cols = (num("cols", 4.0) as usize).min(moments.len()).max(1);
    let (yaw, pitch, zoom) = (num("yaw", 26.0), num("pitch", 6.0), num("zoom", 1.0) * 1.7);
    let [w, h, d] = DEFS[kind as usize].size;
    let dark = num("dark", 0.0) > 0.0;
    let cells: Vec<Vec<Vec3>> = std::thread::scope(|sc| {
        let work: Vec<_> = moments.iter().enumerate().map(|(cell, t)| {
            let (still, loose, first, opt, plan, sat) = (&still, &loose, &first, &opt, &plan, &sat);
            let run = move || {
                let turn = Quat::from_rotation_y((180.0 + yaw).to_radians()) * Quat::from_rotation_x(-pitch.to_radians());
                let far = (h.max(w * 0.8)) * 1.62 / zoom + d * 0.5;
                let mid = Vec3::new(num2(opt, "x", 0.0), h * num2(opt, "up", 0.5), num2(opt, "z", 0.0));
                let mut e = Easel { w: cw, h: ch, c: vec![], z: vec![0.0; cw * ch], eye: mid + turn * Vec3::Z * far, turn, zoom: 1.45, lamps: vec![], dark };
                for y in 0..ch {
                    for _ in 0..cw {
                        let k = y as f32 / ch as f32;
                        e.c.push(Vec3::new(0.012, 0.010, 0.012).lerp(Vec3::new(0.075, 0.034, 0.016), k * k) * if dark { 0.4 } else { 1.0 });
                    }
                }
                let cue_at = |t: f32| -> Cue {
                    let mut c = match load { Some(l) if !plan.is_empty() => q.moment(way, l, dice, t.max(0.0)), l => Cue { t, now: t, dice, load: l, way, k: (t / 6.0).fract(), ..Cue::default() } };
                    c.eye = Some(Vec3::new(20.0, 50.0, -110.0));
                    c.voice = num2(opt, "voice", 0.0) * (0.5 + 0.5 * (t * 9.0).sin());
                    for (i, s) in c.seats.iter_mut().enumerate().take(sat.len()) {
                        *s = rig::Sitter { here: true, awake: 1.0, voice: if (t * 0.4) as usize % sat.len().max(1) == i { c.voice } else { 0.0 }, fear: 0.2 + 0.1 * i as f32 };
                    }
                    if sat.is_empty() && load.is_some() {
                        c.seats[0] = rig::Sitter { here: true, awake: 1.0, voice: c.voice, fear: c.load.map_or(0.0, |l| l.fear) };
                    }
                    c.heat = num2(opt, "heat", 0.0);
                    c.full = num2(opt, "full", 0.5);
                    c.jam = num2(opt, "jam", 0.0);
                    if num2(opt, "idle", 0.0) > 0.0 {
                        c.load = None;
                    }
                    c
                };
                let c = cue_at(*t);
                let j = q.posed(&c);
                let mut fx = vec![];
                (q.fx)(&c, &j, &mut fx);
                for f in &fx {
                    match f.what {
                        Stuff::Glow => e.lamps.push(Lamp { at: f.at, far: f.way.length(), hue: hue(f.hue) * f.much * 1.6 }),
                        Stuff::Flame | Stuff::Molten => e.lamps.push(Lamp { at: f.at, far: 90.0, hue: hue(f.hue) * f.much }),
                        _ => {}
                    }
                }
                // ---- the floor, for something to stand on
                let g = tex::id("tread_plate");
                for x in -5..5 {
                    for z in -5..5 {
                        let (a, b) = (Vec3::new(x as f32 * 32.0, 0.0, z as f32 * 32.0), 32.0);
                        e.quad(&Quad { p: [a + Vec3::new(0.0, 0.0, b), a, a + Vec3::new(b, 0.0, 0.0), a + Vec3::new(b, 0.0, b)], n: Vec3::Y, uv: [Vec2::Y, Vec2::ZERO, Vec2::X, Vec2::ONE], layer: g, tint: [120, 112, 104], flags: 0 }, &Affine3A::IDENTITY);
                    }
                }
                // ---- the machine
                for v in still {
                    e.quad(v, &Affine3A::IDENTITY);
                }
                let now = Now { t: c.now, hour: 3.0, wind: 0.0 };
                let mut at: Vec<Option<Affine3A>> = vec![];
                for (p, v) in loose {
                    let on = p.on.map_or(Some(Affine3A::IDENTITY), |i| at[i as usize]);
                    let own = match p.how {
                        Motion::Joint(id) => Some(j.at(id)),
                        m => on.and_then(|o| m.pose(&now).map(|(by, turn, s)| o * Affine3A::from_scale_rotation_translation(Vec3::splat(s), turn, p.at + by) * Affine3A::from_translation(-p.at))),
                    };
                    at.push(own);
                    if let Some(m) = own {
                        let m = m * Affine3A::from_translation(p.at);
                        for x in v {
                            e.quad(x, &m);
                        }
                    }
                }
                // ---- whoever is in it, and whatever it has in its other hands
                let idle = num2(opt, "idle", 0.0) > 0.0;
                let mut all: Vec<(u8, It)> = match first { Some(f) if !idle => after(&f.0, plan, *t, dice as u64), _ => vec![] };
                all.extend(sat.iter().enumerate().filter(|(i, _)| first.is_none() || idle || *i > 0).map(|(i, d)| (i as u8, It::Who(Box::new(d.clone())))));
                for (h, it) in &all {
                    if (q.hold)(&c, &j, *h).is_none() {
                        continue;
                    }
                    match it {
                        It::Who(who) => {
                            let mut b = somebody(who, 9 + *h as u64);
                            // (it has been going on for a while: whatever hangs, hangs)
                            let mut node = Affine3A::IDENTITY;
                            let mut last = None;
                            for i in 0..70 {
                                let c = cue_at(*t - (69 - i) as f32 / 60.0);
                                let j = q.posed(&c);
                                let Some(g) = (q.hold)(&c, &j, *h) else { continue };
                                let lie = metres(&g);
                                let make = laid::told(&Make { grip: who.torso.is_some().then_some(g.held), ..b.make }, &lie);
                                let ground = |_: f32, _: f32, _: f32| (-9.0, Vec3::Y);
                                let (gaze, wind) = laid::askew(&node, Vec3::ZERO, 0.0, Vec3::new(0.6, 1.6, -3.4), Vec3::ZERO);
                                let mut mood = bloom_core::mood::Mood::default();
                                mood.fear = c.load.map_or(0.4, |l| l.fear);
                                b.an.update(1.0 / 60.0, &Drive { pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: if who.torso.is_some() { Stance::Hang } else { Stance::Stand }, act: bloom_core::anim::Act::None, rate: 1.0, tgt: None, gaze: Some(gaze), mood, signs: bloom_core::anim::expr::Signs { light: 1.0, dread: mood.fear * 0.8, ..Default::default() }, talk: c.voice, hurt: [0.0; 6], shock: 0.0, seat: 0.0, wind, hold: [0, 0], arm: None, view: None, reel: None, woe: Default::default(), make: Some(&make), ground: &ground });
                                node = laid::node(&b.an, &lie, 0.0);
                                last = Some(g);
                            }
                            let Some(g) = last else { continue };
                            // squeezed from where it is held, and only as much of it as there is yet
                            let base = place(Vec3::from(g.at.translation), Quat::from_mat3a(&g.at.matrix3).normalize());
                            let squash = base * Affine3A::from_scale(g.held.size) * base.inverse();
                            let mats: Vec<Affine3A> = (0..NB).map(|i| b.an.frames.skin(&b.mesh.rest, i)).collect();
                            let mien = face::paint(&b.mesh.look, &b.an.face);
                            let mut verts: Vec<(Vec<Vec3>, &bloom_core::body::mesh::Surf, &Canvas)> = vec![];
                            for (s, ink) in [(&b.mesh.body, &b.mesh.atlas), (&b.mesh.face, &mien)] {
                                let p: Vec<Vec3> = (0..s.pos.len()).map(|i| {
                                    let q = Vec3::from(s.pos[i]) * 32.0;
                                    let v: Vec3 = (0..4).filter(|k| s.wgt[i][*k] > 0.0).map(|k| mats[s.bone[i][k] as usize].transform_point3(q) * s.wgt[i][k]).sum();
                                    squash.transform_point3(node.transform_point3(v / 32.0) * 32.0)
                                }).collect();
                                verts.push((p, s, ink));
                            }
                            // (from its own foot to its own crown)
                            let up = base.transform_vector3(Vec3::Y);
                            let (mut a, mut z) = (f32::MAX, f32::MIN);
                            for p in verts.iter().flat_map(|v| v.0.iter()) {
                                (a, z) = (a.min(p.dot(up)), z.max(p.dot(up)));
                            }
                            let edge = a + (z - a) * g.held.shown;
                            for (p, s, ink) in &verts {
                                for t in s.idx.chunks_exact(3) {
                                    let v = [0, 1, 2].map(|k| V { p: p[t[k] as usize], uv: Vec2::from(s.uv[t[k] as usize]) });
                                    if g.held.shown < 1.0 && (v[0].p + v[1].p + v[2].p).dot(up) / 3.0 > edge {
                                        continue;
                                    }
                                    let n = (v[1].p - v[0].p).cross(v[2].p - v[0].p).normalize_or(Vec3::Y);
                                    e.tri(v, n, Ink::Sheet(ink));
                                }
                            }
                        }
                        It::Bit(x) => {
                            let Some(g) = (q.hold)(&c, &j, *h) else { continue };
                            let b = form::loose(x);
                            // (a trunk that is still held by the neck, and not by its middle)
                            let by = if *h == 0 && matches!(first, Some((It::Who(_), _))) { Vec3::Y * -b.hi.y * 32.0 } else { Vec3::ZERO };
                            for (s, ink) in [(&b.body, &b.atlas), (&b.face, &b.mien)] {
                                for t in s.idx.chunks_exact(3) {
                                    let v = [0, 1, 2].map(|k| V { p: g.at.transform_point3((Vec3::from(s.pos[t[k] as usize]) * 32.0 + by) * g.held.size), uv: Vec2::from(s.uv[t[k] as usize]) });
                                    let n = (v[1].p - v[0].p).cross(v[2].p - v[0].p).normalize_or(Vec3::Y);
                                    e.tri(v, n, Ink::Sheet(ink));
                                }
                            }
                        }
                        // (only as large as they will be, and of what they will be: what they look like is not known here)
                        It::Cube | It::Heap | It::Melt => {
                            let Some(g) = (q.hold)(&c, &j, *h) else { continue };
                            let half = c.load.map_or(Vec3::splat(6.0), |l| l.half) * g.held.size;
                            let (t, glow) = match it { It::Cube => ("crushed", 0), It::Heap => ("shreds", 0), _ => ("melt", Q_GLOW) };
                            for (n, u) in [(Vec3::X, Vec3::Z), (Vec3::NEG_X, Vec3::Z), (Vec3::Y, Vec3::X), (Vec3::NEG_Y, Vec3::X), (Vec3::Z, Vec3::X), (Vec3::NEG_Z, Vec3::X)] {
                                let w = n.cross(u);
                                let p = |a: f32, b: f32| (n + u * a + w * b) * half;
                                let (lu, lw) = ((u * half).length() / 16.0, (w * half).length() / 16.0);
                                e.quad(&Quad { p: [p(-1.0, 1.0), p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0)], n, uv: [Vec2::new(0.0, lw), Vec2::ZERO, Vec2::new(lu, 0.0), Vec2::new(lu, lw)], layer: tex::id(t), tint: [255; 3], flags: glow }, &g.at);
                            }
                        }
                    }
                }
                // ---- what flies
                let mut r = bloom_core::rng::Rng::new((t * 60.0) as u64);
                for f in &fx {
                    let c = hue(f.hue);
                    match f.what {
                        Stuff::Sparks | Stuff::Embers => for _ in 0..(70.0 * f.much) as usize {
                            let (k, a) = (r.f32(), Vec3::new(r.range(-1.0, 1.0), r.range(-0.6, 1.0), r.range(-1.0, 1.0)));
                            let p = f.at + (f.way + a * f.way.length() * 0.45) * k * 0.7 - Vec3::Y * k * k * 20.0;
                            e.blob(p, 0.55, c * 3.0 * (1.0 - k));
                        },
                        Stuff::Arc => for i in 0..40 {
                            let k = i as f32 / 40.0;
                            e.blob(f.at + f.way * k + Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * 1.8 * rig::hump(k), 0.8, c * 2.0 * f.much);
                        },
                        Stuff::Steam | Stuff::Smoke | Stuff::Dust | Stuff::Flame | Stuff::Jet => for _ in 0..(26.0 * f.much) as usize {
                            let k = r.f32();
                            let a = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)) * f.way.length() * 0.22 * k;
                            e.blob(f.at + f.way * k + a, 2.0 + 7.0 * k, c * if f.what == Stuff::Flame { 0.5 } else { 0.05 } * (1.0 - k));
                        },
                        Stuff::Molten => for i in 0..60 {
                            let k = i as f32 / 60.0;
                            e.blob(f.at + f.way * k, 1.0 + 2.2 * f.much, c * 0.9);
                        },
                        Stuff::Drip | Stuff::Shards => for _ in 0..(8.0 * f.much).ceil() as usize {
                            let k = r.f32();
                            e.blob(f.at + f.way * k, 0.5, c * 0.8);
                        },
                        Stuff::Glow => e.blob(f.at, 5.0, c * 0.35 * f.much),
                    }
                }
                let _ = cell;
                e.c
            };
            (cell, run)
        }).collect();
        // (four at a time: there are no more hands than that)
        let work = std::sync::Mutex::new(work.into_iter());
        let done = std::sync::Mutex::new(vec![vec![]; moments.len()]);
        std::thread::scope(|sc2| {
            for _ in 0..4 {
                sc2.spawn(|| loop {
                    let Some((i, f)) = work.lock().expect("nobody has died of it").next() else { return };
                    let v = f();
                    done.lock().expect("nobody has died of it")[i] = v;
                });
            }
        });
        let _ = sc;
        done.into_inner().expect("all of them")
    });
    // ---- on one sheet, with a line between them
    let rows = moments.len().div_ceil(cols);
    let (w, h) = (cols * (cw + 3), rows * (ch + 3));
    let mut px = vec![0u8; w * h * 3];
    for (i, c) in cells.iter().enumerate() {
        let (ox, oy) = (i % cols * (cw + 3), i / cols * (ch + 3));
        for y in 0..ch {
            for x in 0..cw {
                let v = c[y * cw + x];
                let v = v * 1.25;
                let v = (v / (Vec3::ONE + v * 0.55)).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2) * 255.0;
                let k = ((oy + y) * w + ox + x) * 3;
                (px[k], px[k + 1], px[k + 2]) = (v.x as u8, v.y as u8, v.z as u8);
            }
        }
    }
    let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
    f.extend(px);
    std::fs::write(&out, f).expect("somewhere to write to");
    println!("{out}: {:?}", moments.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>());
}
fn num2(opt: &impl Fn(&str) -> Option<String>, k: &str, d: f32) -> f32 {
    opt(k).and_then(|v| v.parse().ok()).unwrap_or(d)
}
/// The end of the neck, metres.
fn metres(g: &Grip) -> Affine3A {
    Affine3A { translation: g.at.translation / 32.0, ..g.at }
}
