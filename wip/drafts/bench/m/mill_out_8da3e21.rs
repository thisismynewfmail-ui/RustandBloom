//! For looking at machines without starting anything.
//!
//!   mill list
//!   (a limb that lies there from the beginning, a head, somebody who is a block already: see `Score::limb`, `Score::block`)
//!   mill one <station> out.png [option=0|name] [seed=1] [t=0.5,2,4 | n=6] [size=620x520] [cols=3] [yaw=30] [pitch=10] [far=8] [high=2] [fov=45] [at=x,y,z]
//!            [doll=nan|nan_worn|..|boxes|none] [has=63] [heads=nan,basic,..|none] [crew=fem,basic,..: whoever is in it besides] [many=255] [there= on= glad= fear= cross= mute= pain= talk= class=] [near= stare= lost= empty= night= rain=] [state= place= kind= ax= ay= az= rate= mood= awake=] [light=works|plain|mill] [user=1 ux= uz= walk=] [idle=1] [cruel=0.5] [fight=0.7] [much=0.5] [wall=2] [variant=0] [house=0] [long=6]
//!            [hers=D9D6D5,..: the colours of whoever is in it, by `kit::Hers`]
//!            [things=bag,letter,key,..: what they have about them, by the names in `station::COMMON`] [to=1,3,..: where each of it is to go] [in=2,3,..: where they have it, `station::from`] [dear=0,200,..]
//!   mill film <station> out.mp4 [the same words] [fps=20] [from=0] [to=12] [turn=40]       all of it, one after the other
//!   mill trace <station> arm=left from=3 to=4 [option=0 seed=0]     where an arm is and what it was told, picture by picture
//!   mill line out.png way=rail|chute|cups|pipe
//!   mill time                   how long it takes to work out where everything is
//!   mill cube out.png [doll=nan,labor] [has=63,15,3,1] [size=300x300] [yaw=30] [k=0,0.4,0.8,1] [side=0.5 | plate=1 | strips=1] [seed=7] [fov=34]    what the cube makes of somebody, from outside to shut
//!   mill all out.png [ids..] [cols=7] [size=300x260] [at=0.4] [option=0] [house=0] [idle=1]    every machine side by side
//!   mill check [station] [who=6]        what is wrong with them; and with everybody there might be, so many runs of each option
<<<<<<< m/mill.mine
=======
//!   mill weight <station> [house=0]        what it is made of: parts and triangles, by the names of its parts
>>>>>>> m/mill.theirs
//!   mill deeds <station> [the words of `one`]        what happens in a score, and when: in seconds, and in beats from the eighth on
//!
//! Whoever is put into them comes out of a folder: `cargo run --profile quick -p bloom_core --example doll -- dolls` makes it. If it is not called `dolls`, say so in `DOLLS`.
//!
//! Without `t` it is shown at `n` moments from beginning to end. Dolls are real androids; `cargo run -p bloom_core --example doll -- folder` writes them, and
//! they are looked for in `$DOLLS`.

use bloom_mill::body::{boxy, Body, Figure, Held, Vert4};
use bloom_mill::doll::Doll;
use bloom_mill::draw::*;
use bloom_mill::rig::{Frame, Pose, Rig, Spot};
use bloom_mill::station::throat;
use bloom_mill::station::{self, Clocks, Job, Make, Mind, Now, Sort, Spec};
use bloom_mill::{check, fly};
use glam::{Affine3A, Vec3};
use std::collections::HashMap;

struct Stage<'a> {
    rig: Rig,
    spec: Spec,
    /// whoever sits in its places, if it is built round heads
    heads: Vec<Doll>,
    now: Now,
    job: Job,
    /// where whoever uses it stands, and how fast they walk by (metres a second, to their right)
    by: (Affine3A, Vec3),
    make: &'a Make,
    score: Option<bloom_mill::score::Score>,
    figure: Figure,
    fine: Option<Doll>,
    /// they have something on, and what is under it is of this colour: for plates that come off them
    casing: Option<[u8; 3]>,
    /// whoever is in it besides, if several are at once: the second, the third, and round again
    crew: Vec<Doll>,
    far: std::sync::OnceLock<bloom_mill::squash::Far>,
    /// whoever has been pressed in it, once the walls have shut: as they will be from then on
    baled: std::sync::OnceLock<Rig>,
    shows_user: bool,
    /// the rail of the Line, where it passes through
    rails: Vec<Rig>,
    /// a few of those who are kept there, made once; and which of them is in which place
    stock: Vec<Rig>,
    kept: Vec<Option<usize>>,
<<<<<<< m/mill.mine
    /// what is made of somebody, as it has been drawn already, by its file
    wares: std::sync::Mutex<HashMap<String, Option<std::sync::Arc<Doll>>>>,
=======
    /// what is made of people, by its place among the wares, out of files; and which of them lies in which place
    wares: HashMap<u8, Doll>,
    shelf: Vec<(u16, u8)>,
    /// what is being made at the table for two, as far as it has got at every stop, by the name of its file
    steps: std::sync::Mutex<HashMap<String, Option<std::sync::Arc<Doll>>>>,
>>>>>>> m/mill.theirs
}

/// The bodies that are made in the great works, as long as nobody has drawn them better: of iron, with a barrel of plates; whatever is hers on one (`hers`: her parts) is drawn as hers always is.
fn of_iron(b: &Body, g: &bloom_mill::body::Goes, hers: u8, bike: bool) -> Rig {
    use bloom_mill::{body::{Gait, Part, J}, kit::Bench, stuff as S};
    let mut k = Bench::new(11);
    let p = |j: J| b.pos(j);
    let (plate, iron, brass) = (S::PLATE_DARK.rust(0.12, 6.0), S::BLACK_IRON.rust(0.08, 5.0), S::BRASS.rust(0.06, 5.0));
    let (seat, chest, neck) = (p(J::Seat), p(J::Chest), p(J::Neck));
    let (m, d) = (b.at(J::Seat), chest - seat);
    let x = m.transform_vector3(Vec3::X);
    // ---- a barrel, three hoops, a rail down the back of it, and a ring for a neck
    k.gut(&[(seat - d * 0.42, 0.055), (seat - d * 0.30, 0.105), (seat + d * 0.10, 0.128), (seat + d * 0.60, 0.112), (chest, 0.150), (chest + (neck - chest) * 0.55, 0.120), (neck - (neck - chest).normalize_or(Vec3::Y) * 0.035, 0.062)], 9, plate);
    for u in [-0.10f32, 0.42, 1.02] { let r = [0.128, 0.122, 0.156][(u * 2.0 + 0.4) as usize]; let c = seat + d * u; let (a, e) = (x, d.cross(x).normalize_or(Vec3::Z)); let ring: Vec<[f32; 3]> = (0..=12).map(|i| { let t = i as f32 / 12.0 * std::f32::consts::TAU; (c + (a * t.cos() + e * t.sin()) * r).into() }).collect(); k.pipe(&ring, 0.013, 5, brass); }
    k.lathe((neck - Vec3::Y * 0.03).into(), [0.0, 1.0, 0.0], &[[0.070, 0.0], [0.074, 0.02], [0.060, 0.045]], 10, brass);
    let limb = |k: &mut Bench, a: Vec3, e: Vec3, w: Vec3, foot: Vec3| {
        k.gut(&[(a, 0.062), (a + (e - a) * 0.35, 0.050), (e, 0.030)], 7, plate);
        k.gut(&[(e, 0.032), (e + (w - e) * 0.4, 0.036), (w, 0.020)], 6, iron);
        for (q, r) in [(a, 0.058f32), (e, 0.044)] { k.tube((q - x * 0.05).into(), (q + x * 0.05).into(), r, 9, S::STEEL); }
        k.gut(&[(w, 0.026), (w + foot * 0.05, 0.040), (w + foot * 0.12, 0.030)], 6, S::RUBBER);
    };
    let front = g.at.transform_vector3(Vec3::NEG_Z);
    if matches!(g.gait, Gait::Fours | Gait::Legs) {
        for (h, n, a, part) in [(J::HipL, J::KneeL, J::AnkleL, Part::LegL), (J::HipR, J::KneeR, J::AnkleR, Part::LegR)] { if b.has & part.bit() != 0 { limb(&mut k, p(h), p(n), p(a), (Vec3::NEG_Y * 0.4 + front * 0.6).normalize()); } }
        for (h, n, a, part) in [(J::ShoulderL, J::ElbowL, J::WristL, Part::ArmL), (J::ShoulderR, J::ElbowR, J::WristR, Part::ArmR)] { if b.has & part.bit() & !hers != 0 { limb(&mut k, p(h), p(n), p(a), if g.gait == Gait::Fours { (Vec3::NEG_Y * 0.4 + front * 0.6).normalize() } else { Vec3::NEG_Y }); } }
    }
    let at = |v: [f32; 3]| -> [f32; 3] { m.transform_point3(Vec3::from(v)).into() };
    let ax: [f32; 3] = x.into();
    match g.gait {
        Gait::Wheels if bike => for z in [-0.52f32, 0.52] {
            k.lathe(at([-0.035, -0.44, z]), ax, &[[0.10, 0.0], [0.26, 0.008], [0.29, 0.035], [0.26, 0.062], [0.10, 0.070]], 16, S::RUBBER);
            k.gut(&[(at([0.0, -0.44, z]).into(), 0.024), (at([0.0, -0.10, z * 0.7]).into(), 0.030), (at([0.0, 0.0, 0.0]).into(), 0.040)], 6, brass);
        },
        Gait::Wheels => {
            k.gut(&[(at([0.0, -0.44, -0.26]).into(), 0.10), (at([0.0, -0.40, 0.0]).into(), 0.13), (at([0.0, -0.44, 0.26]).into(), 0.10)], 8, plate);
            k.tube(at([0.0, -0.40, 0.0]), at([0.0, 0.0, 0.0]), 0.05, 8, S::STEEL);
            for (a, z) in [(-0.17f32, -0.24f32), (0.17, -0.24), (-0.17, 0.24), (0.17, 0.24)] { k.lathe(at([a - 0.02, -0.56, z]), ax, &[[0.05, 0.0], [0.125, 0.004], [0.130, 0.02], [0.125, 0.036], [0.05, 0.040]], 12, S::RUBBER); }
        }
        Gait::Rotors => for (a, z) in [(-0.46f32, -0.34f32), (0.46, -0.34), (-0.46, 0.34), (0.46, 0.34)] {
            k.pipe(&[at([a * 0.2, 0.22, z * 0.2]), at([a * 0.7, 0.36, z * 0.7]), at([a, 0.40, z])], 0.018, 5, iron);
            k.lathe(at([a, 0.42, z]), m.transform_vector3(Vec3::Y).into(), &[[0.30, 0.0], [0.30, 0.006]], 16, S::STEEL);
            k.pipe(&[at([a * 0.3, -0.10, z * 0.4]), at([a * 0.4, -0.36, z * 0.7])], 0.014, 5, iron);
        },
        _ => {}
    }
    Rig::of(k)
}

impl Stage<'_> {
    fn ware(&self, name: &str) -> Option<std::sync::Arc<Doll>> {
<<<<<<< m/mill.mine
        self.wares.lock().unwrap().entry(name.into()).or_insert_with(|| Doll::load(&format!("{}/{name}.doll", std::env::var("WARES").ok()?)).map(std::sync::Arc::new)).clone()
=======
        self.steps.lock().unwrap().entry(name.into()).or_insert_with(|| Doll::load(&format!("{}/{name}.doll", std::env::var("WARES").ok()?)).map(std::sync::Arc::new)).clone()
>>>>>>> m/mill.theirs
    }
    /// Whoever is the n-th in it.
    fn nth<'b>(&'b self, first: &'b Option<Doll>, n: usize) -> Option<&'b Doll> {
        if n == 0 || self.crew.is_empty() { first.as_ref() } else { self.crew.get((n - 1) % self.crew.len()) }
    }
    fn fine(&self) -> Option<&Doll> {
        self.fine.as_ref()
    }
    /// How far out they are in every direction once they are folded into the chamber: asked once.
    fn far(&self) -> bloom_mill::squash::Far {
        self.far.get_or_init(|| {
            let (Some(d), Some(s)) = (&self.fine, &self.score) else { return bloom_mill::squash::Far::of([]) };
            // (where the walls stand at the end of it)
            let (_, _, who, held) = self.at(s.long * 0.999);
            let Some((b, h, c)) = who.first().zip(held.first()).and_then(|(b, h)| h.crush.map(|c| (b, h, c))) else { return bloom_mill::squash::Far::of([]) };
            let ball = self.lies(b.has, h.seat);
            bloom_mill::squash::Press::measure(&c, &d.corners(&ball))
        }).clone()
    }
    /// How somebody lies who is to be pressed: folded up as small as they go; or smoothed out, if it is a plate that will come of it.
    fn lies(&self, has: u8, seat: Affine3A) -> Body {
        let flat = self.score.as_ref().and_then(|s| s.in_the_end(0)).is_some_and(|c| c.heat <= 0.0 && c.now.min_element() < 0.05);
        if flat { bloom_mill::squash::laid_out(&self.figure.build, has, seat) } else { bloom_mill::squash::folded(&self.figure.build, has, seat) }
    }
    /// Pressed for good, wherever the block is just now.
    fn baled(&self, d: &Doll, has: u8, seat: Affine3A, c: &bloom_mill::body::Crush) -> Rig {
        let mut r = self.baled.get_or_init(|| {
            let ball = self.lies(has, c.room.inverse() * seat);
            let flat = self.far().shut.max_element() > 1.5;
            d.baled(&ball, self.far().shut, if flat { bloom_mill::bale::Form::Plate } else { bloom_mill::bale::Form::Block }, 7)
        }).clone();
        for v in &mut r.verts { (v.p, v.n) = (c.room.transform_point3(v.p), c.room.transform_vector3(v.n)); }
        r
    }
    /// The heads in their places, and whoever uses it.
    fn company(&self, f: &Frame, held: &[Held], t: f32) -> Vec<Body> {
        let at = Affine3A::from_translation(self.by.1 * t) * self.by.0;
        check::company(&self.rig, f, held, &|i| self.heads.get(i).map_or(self.figure.clone(), |d| d.figure.clone()), (&Figure { has: 63, ..Figure::new(1.7) }, Some(at)), t)
    }
    fn pose(&self, t: f32) -> Pose {
        let mut p = self.rig.still();
        (p.now, p.rate) = (t, 1.0);
        let mut now = Now { clock: t, run: t, t: self.score.as_ref().map(|_| t), ..self.now };
        if let (Some(s), Sort::Head) = (&self.score, self.make.sort) { throat::meanwhile(&mut now, self.make, s, &self.job); }
        (self.make.habit)(&self.rig, &self.spec, &mut p, &now);
        if let Some(s) = &self.score { s.pose(&mut p, t); }
        p
    }
    /// Everything at a moment: worked out a few times over, so that arms and whoever they have hold of agree.
    fn at(&self, t: f32) -> (Pose, Frame, Vec<Body>, Vec<Held>) {
        let p = self.pose(t);
        let mut who = vec![Body::default()];
        let mut f = self.rig.solve(&p, &who);
        let mut held = vec![];
        for _ in 0..4 {
            held = self.score.as_ref().map(|s| s.held(&self.rig, &p, &f, &who, t)).unwrap_or_default();
            let has = self.score.as_ref().map_or(self.figure.has, |s| s.left(self.figure.has, t));
            who = if self.make.sort == Sort::Head { self.company(&f, &held, t) } else { held.iter().enumerate().map(|(i, h)| Figure { has: h.there(has), ..self.nth(&None, if h.iron.is_some() { 0 } else { i }).map_or(self.figure.clone(), |d| d.figure.clone()) }.pose(h, t)).collect() };
            f = self.rig.solve(&p, &who);
        }
        (p, f, who, held)
    }
}

/// Somebody who was pressed long ago, about the middle of what they are now: their corners, their colours.
fn block(d: &Doll, has: u8, half: f32, at: Affine3A) -> Rig {
    let ball = bloom_mill::squash::folded(&d.figure.build, has, Affine3A::from_translation(Vec3::Y * 0.35));
    let mut r = d.baled(&ball, Vec3::splat(half), bloom_mill::bale::Form::Block, 7);
    for v in &mut r.verts { (v.p, v.n) = (at.transform_point3(v.p), at.transform_vector3(v.n)); }
    r
}
/// The same body, cast: the colours of its skin say no more than where it is lighter and where darker. What is thin has cooled further than what is thick: its corners are dealt out to
/// four parts, the first the hottest.
fn in_iron(r: &mut Rig, b: &Body) {
    for p in &mut r.px {
        if p[3] == 0 { continue; }
        let l = (p[0] as f32 * 0.30 + p[1] as f32 * 0.55 + p[2] as f32 * 0.15) / 255.0;
        let v = 16.0 + 120.0 * l * l;
        *p = [v as u8, v as u8, v as u8, 255];
    }
    while r.bones.len() < 4 { r.bones.push(r.bones[0].clone()); }
    use bloom_mill::body::J;
    let (a, c, f) = (b.pos(J::Seat), b.pos(J::Neck), b.pos(J::Face));
    for t in r.idx.chunks_exact(3) {
        let m = t.iter().map(|i| r.verts[*i as usize].p).sum::<Vec3>() / 3.0;
        let k = ((m - a).dot(c - a) / (c - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
        let far = (m.distance(a.lerp(c, k)) - 0.10).min((m.distance(f) - 0.05) * 0.9);
        let n = if far < 0.05 { 0 } else if far < 0.13 { 1 } else if far < 0.24 { 2 } else { 3 };
        for i in t { let v = &mut r.verts[*i as usize]; (v.bone, v.tint, v.polish) = (n, [255; 3], 0.55); }
    }
}
/// How much of its heat each of those four still has.
const COOLED: [f32; 4] = [1.0, 0.90, 0.78, 0.66];
/// The rail that the house brings to whatever has a dock.
fn rails(rig: &Rig, house: u8) -> Vec<Rig> {
    use bloom_mill::station::dock::*;
    use bloom_mill::station::cradle;
    let v = |p: [f32; 3]| Vec3::from(p);
    // (the one for tables, to where one stands in this machine)
    if let (true, Some(b)) = (rig.sockets.iter().any(|s| s.name == "in" && s.at.distance(v(cradle::GATE)) < 0.01), rig.has("cradle")) {
        let at: [f32; 3] = rig.bones[b as usize].rest.translation.into();
        let (mut i, mut o) = (cradle::way_in(at), cradle::way_out(at));
        (i[0][2], o[2][2]) = (-6.0, -6.0);
        i[2] = [o[0][0] - 0.05, i[2][1], i[2][2]];
        return [i, o].iter().map(|p| bloom_mill::line::build(&bloom_mill::track::Track::new(&p.map(v), 1.0, false), bloom_mill::line::Way::Rail, house)).collect();
    }
    if rig.sockets.iter().all(|s| s.name != "dock") { return vec![]; }
    let (i, o) = (way_in(), way_out());
    let a = [Vec3::new(i[0][0], RAIL, -6.0), v(i[1]), v(i[2]) + Vec3::X * PIECE];
    let b = [v(o[0]) - Vec3::X * PIECE, v(o[1]), Vec3::new(o[2][0], RAIL, -6.0)];
    [a, b].iter().map(|p| bloom_mill::line::build(&bloom_mill::track::Track::new(p, 1.0, false), bloom_mill::line::Way::Rail, house)).collect()
}
/// The colours of whoever is in it, laid over the parts of a machine that have them (`Rig::hers`, in the order of `kit::Hers`). The game knows the real ones; these are for pictures, and `hers=D9D6D5,..` says others.
fn dyed(rig: &mut Rig, doll: &str, said: Option<&str>) {
    let c = colours(doll, said);
    let of: HashMap<u16, bloom_mill::kit::Hers> = rig.hers.iter().copied().collect();
    for v in &mut rig.verts { if v.mark == bloom_mill::rig::HERS { if let Some(h) = of.get(&v.bone) { v.tint = c[*h as usize]; } } }
}
fn colours(doll: &str, said: Option<&str>) -> [[u8; 3]; 7] {
    let all: [u32; 7] = match doll.split('_').next().unwrap_or("nan") {
        "basic" => [0xE4D8BC, 0x7A5A3C, 0x3E4A56, 0x8A8478, 0x5A6A48, 0xB8A888, 0x6AD0E0],
        "fem" => [0xEADCCB, 0x6A4A8A, 0x2C2A34, 0x4A2A22, 0x7A2E3A, 0xD8C8B0, 0x7AC0A0],
        "labor" => [0xE2A828, 0x2E3238, 0xB03A20, 0x3A3A3E, 0x3C5A7A, 0x8A7A5A, 0xF0B040],
        "misc" => [0x6CB4A2, 0xD8D0B8, 0x3A5A54, 0x5A5A60, 0x3E6A8A, 0xC8B890, 0x9AE0C0],
        _ => [0xDCD8D4, 0x8FA4D0, 0x3E5CA4, 0xE8862A, 0x3456A2, 0xEDE4D4, 0x6A78E0],
    };
    let mut c = all.map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    for (q, w) in c.iter_mut().zip(said.unwrap_or("").split(',')) { if let Ok(v) = u32::from_str_radix(w, 16) { *q = [(v >> 16) as u8, (v >> 8) as u8, v as u8]; } }
    c
}
/// How a head feels, by words.
fn mind(n: &dyn Fn(&str, f32) -> f32) -> Mind {
    Mind { tag: n("tag", 240.0), since: n("since", 0.0), stare: n("stared", 0.0), there: n("there", 1.0) > 0.5, on: n("on", 1.0) > 0.5, glad: n("glad", 0.0), fear: n("fear", 0.1), cross: n("cross", 0.0), mute: n("mute", 0.0), pain: n("pain", 0.0), talk: n("talk", 0.0), size: Vec3::new(0.36, 0.38, 0.37), class: n("class", 2.0) as u8, gaze: Some(Vec3::new(1.5, 1.6, -5.0)) }
}
/// A thing somebody has about them, as large as it is and of its sort, about its middle: the real ones are only to be had in the game.
fn stand_in(v: &mut Vec<Vert4>, q: &station::Thing, x: Affine3A) {
    use station::sort;
    let s = Vec3::from(q.size).max(Vec3::splat(0.004));
    // (so far from the middle, so large, as shares of the whole)
    let mut bit = |at: [f32; 3], k: [f32; 3], c: [u8; 3]| boxy(v, x * Affine3A::from_translation(Vec3::from(at) * s), Vec3::from(k) * s, c);
    let small = s.max_element() < 0.12;
    match q.sort {
        sort::PAPER => { bit([0.0; 3], [1.0; 3], [226, 218, 196]); bit([-0.1, 0.6, -0.2], [0.6, 0.3, 0.08], [96, 84, 92]); bit([-0.1, 0.6, 0.0], [0.6, 0.3, 0.08], [96, 84, 92]); bit([0.0, 0.6, 0.2], [0.4, 0.3, 0.08], [96, 84, 92]); }
        sort::MONEY => for (i, (a, b)) in [(-0.3f32, -0.1f32), (0.25, 0.2), (0.0, -0.3), (0.1, 0.1)].into_iter().enumerate() { bit([a, -0.35 + 0.22 * i as f32, b], [0.42, 0.2, 0.42], if i % 2 == 0 { [214, 176, 82] } else { [186, 178, 164] }); },
        // (whatever is long is a key: a ring, a stem, a bit; whatever is not is a watch)
        sort::TRINKET if s.y > s.x * 2.0 => { bit([0.0, 0.38, 0.0], [1.0, 0.24, 1.0], [198, 160, 72]); bit([0.0, -0.05, 0.0], [0.3, 0.9, 0.8], [198, 160, 72]); bit([0.32, -0.36, 0.0], [0.5, 0.2, 0.8], [198, 160, 72]); }
        sort::TRINKET => { bit([0.0; 3], [1.0; 3], [204, 170, 84]); bit([0.0, 0.0, -0.45], [0.74, 0.74, 0.2], [236, 232, 214]); bit([0.0, 0.1, -0.58], [0.08, 0.4, 0.1], [20, 20, 24]); }
        sort::TOOL | sort::WEAPON => { bit([0.0, -0.18, 0.0], [0.34, 0.64, 0.6], [96, 62, 36]); bit([0.0, 0.32, 0.0], [1.0, 0.36, 1.0], [150, 154, 160]); }
        sort::FOOD => { bit([0.0; 3], [1.0; 3], if small { [176, 40, 30] } else { [172, 116, 58] }); if small { bit([0.0, 0.6, 0.0], [0.1, 0.3, 0.1], [70, 50, 30]); } }
        sort::BOTTLE => { bit([0.0, -0.15, 0.0], [1.0, 0.7, 1.0], [34, 74, 54]); bit([0.0, 0.32, 0.0], [0.42, 0.36, 0.42], [34, 74, 54]); bit([0.0, -0.15, -0.5], [0.7, 0.3, 0.04], [214, 200, 160]); }
        sort::CLOTH => { bit([0.0, -0.25, 0.0], [1.0, 0.5, 1.0], [140, 44, 40]); bit([0.03, 0.25, 0.02], [0.94, 0.5, 0.94], [160, 58, 50]); }
        sort::BOOK => { bit([0.0; 3], [1.0; 3], [60, 78, 104]); bit([0.03, 0.0, 0.0], [0.98, 0.7, 0.96], [222, 212, 186]); }
        sort::PART => { bit([0.0, 0.3, 0.0], [0.8, 0.4, 0.8], [214, 209, 203]); bit([0.0, 0.06, 0.0], [0.5, 0.12, 0.5], [52, 49, 50]); bit([0.0, -0.18, 0.0], [0.7, 0.38, 0.7], [214, 209, 203]); bit([0.0, -0.43, 0.0], [0.6, 0.14, 0.4], [52, 49, 50]); }
        sort::SOMEBODY => { bit([0.0; 3], [0.9, 0.9, 0.9], [214, 209, 203]); bit([0.0, 0.3, 0.05], [1.0, 0.42, 1.0], [90, 60, 40]); for a in [-0.2f32, 0.2] { bit([a, -0.05, -0.46], [0.16, 0.2, 0.04], [120, 226, 255]); } }
        sort::BAG => { bit([0.0, -0.15, 0.0], [1.0, 0.7, 1.0], [104, 68, 40]); bit([0.0, 0.05, -0.45], [1.02, 0.35, 0.14], [82, 52, 30]); }
        _ if q.mass > 8.0 => { bit([0.0, -0.05, 0.0], [1.0, 0.8, 1.0], [172, 150, 108]); bit([0.0, 0.38, 0.0], [0.5, 0.12, 0.5], [120, 100, 70]); bit([0.0, 0.46, 0.0], [0.7, 0.08, 0.7], [172, 150, 108]); }
        _ => bit([0.0; 3], [1.0; 3], [112, 104, 98]),
    }
}
/// One moment of it. `fine`: drawn at twice the size first.
#[allow(clippy::too_many_arguments)]
fn moment(st: &Stage, doll: &Option<Doll>, t: f32, w: i32, h: i32, eye: &Eye, room: &Room, nobody: bool, fine: bool) -> (Picture, f32) {
    let (p, f, who, held) = st.at(t);
    let mut seen: HashMap<i32, (Pose, Frame, Vec<Body>)> = HashMap::new();
    let motes = st.score.as_ref().map(|s| fly::all(s, t, &mut |spot: Spot, way: Vec3, t: f32| {
        let k = (t * 30.0).round() as i32;
        let (p, f, who) = seen.entry(k).or_insert_with(|| { let (p, f, w, _) = st.at(k as f32 / 30.0); (p, f, w) });
        let x = st.rig.frame(spot, p, who, &f.bones, 0);
        (x.translation.into(), x.transform_vector3(way).normalize_or(Vec3::Y))
    })).unwrap_or_default();
    let mut loose = vec![];
    let mut dolls = vec![];
    let mut hots: Vec<(usize, f32)> = vec![];
    let mut burns = vec![];
    if !nobody && st.make.sort != Sort::Head && st.make.id != "copyist" {
        for (i, (b, h)) in who.iter().zip(&held).enumerate() {
            // (a casting is nobody; before it has been poured it is not there)
            if let Some((has, heat)) = h.iron {
                if heat < 0.0 { continue; }
                let mut b = b.clone();
                b.has &= has;
                if let Some(d) = doll { let mut r = d.rig(&b, None); in_iron(&mut r, &b); hots.push((dolls.len(), heat)); dolls.push(r); } else { loose.extend(Figure { has: b.has, ..st.figure.clone() }.boxes(&b)); }
                continue;
            }
            let b = if h.fold > 0.0 { bloom_mill::squash::between(b, &st.lies(b.has, h.seat), h.fold) } else { b.clone() };
            if let (Some(_), true) = (doll, h.block > 0.0) { if let Some(d) = st.fine() { dolls.push(block(d, b.has, h.block, h.seat)); } continue; }
            // (what has been drawn apart from them does as if it were on them, somewhere else)
            let fist = h.fist.map(|f| f.unwrap_or(0.0));
            let mut whole = b.clone();
            for (part, k) in st.score.as_ref().map(|s| s.apart(t)).unwrap_or_default() {
                let Some(x) = f.things.get(k as usize) else { continue };
                // (a piece of an arm, bent by itself, is drawn with the other pieces)
                if st.score.as_ref().is_some_and(|s| s.limb_of(k).is_some_and(|l| s.share_of(k) != bloom_mill::score::Share::All || s.bent(l, t).iter().any(|b| b.is_some()))) { continue; }
                whole.has = part.bit();
                let q = whole.moved(*x * b.at(part.root()).inverse());
                match doll { Some(d) => { let mut r = d.rig_with(&q, fist, None); if part == bloom_mill::body::Part::Head { d.masked(&mut r, &h.mask); } dolls.push(r) } None => loose.extend(Figure { has: part.bit(), ..st.figure.clone() }.boxes(&q)) }
            }
            match (doll, &h.crush) {
                (Some(d), Some(c)) if c.fill > 0.999 && c.nip.is_none() && c.heat <= 0.0 => dolls.push(st.baled(d, b.has, h.seat, c)),
                (Some(d), Some(c)) => { let p = bloom_mill::squash::Press::of(c, 7, Some(st.far())); dolls.push(st.fine().unwrap_or(d).rig(&b, Some(&|q| p.at(q)))); }
                // (what is done to their face is seen here as well)
                // (somebody on another body: it is of iron, and on it is her head, and her arms, if they have been given back to her)
                (Some(_), None) if h.goes.is_some_and(|g| g.gait != bloom_mill::body::Gait::Legs || i > 0 || st.make.id == "round") => {
                    use bloom_mill::{body::{Gait, Part}, score::{Deed, Limb, What}, station::cradle};
                    let g = h.goes.expect("they go");
                    let kind = if st.job.kind != 0 { cradle::ware(st.job.kind) } else { match (st.make.id, st.job.option) { ("round", 1) => "roadster", ("round", 2) | ("fitting", 1) => "burden", ("round", 3) => "scout", _ => "hound" } };
                    let mut hers = Part::Head.bit();
                    if st.make.id == "round" && g.gait == Gait::Fours && kind == "hound" || g.gait == Gait::Wheels && kind == "roadster" { hers |= Part::ArmL.bit() | Part::ArmR.bit(); }
                    if let Some(s) = &st.score { for c in s.cues.iter().filter(|c| c.t <= t) { if let What::Deed(Deed::Fit(k)) = c.what { if let Some(Limb::On(_, side)) = s.limb_of(k) { hers |= [Part::ArmL, Part::ArmR][side & 1].bit(); } } } }
                    dolls.push(of_iron(&b, &g, hers, kind == "roadster"));
                    let d = st.nth(doll, 0).expect("there is one");
                    let mut q = b.clone();
                    q.has &= hers;
                    let mut r = d.rig_held(&q, h); d.faced(&mut r, &q, h); burns.push((dolls.len(), h.mask.power.unwrap_or(1.0))); dolls.push(r);
                }
<<<<<<< m/mill.mine
                (Some(_), None) => {
                    let d = st.nth(doll, i).expect("there is one");
                    // (what has been peeled off them is not on them: whoever wears something has that on as before)
                    let off = st.score.as_ref().filter(|_| i == 0).map(|s| s.peeled(t)).unwrap_or_default();
                    let d = if off.is_empty() { d } else { st.fine().unwrap_or(d) };
                    let mut v = d.rig_without(&b, h, &off, st.casing.is_some());
                    d.faced(&mut v[0], &b, h);
                    burns.push((dolls.len(), h.mask.power.unwrap_or(1.0)));
                    dolls.extend(v);
                }
=======
                (Some(_), None) => { let d = st.nth(doll, i).expect("there is one"); let mut r = d.rig_held(&b, h); d.faced(&mut r, &b, h); burns.push((dolls.len(), h.mask.power.unwrap_or(1.0))); dolls.push(r); }
>>>>>>> m/mill.theirs
                _ => loose.extend(Figure { has: b.has, ..st.figure.clone() }.boxes(&b)),
            }
            // (a head that is theirs and stands somewhere else)
            if let Some(q) = st.figure.head_of(h, t).filter(|_| h.has.unwrap_or(st.score.as_ref().map_or(63, |s| s.left(st.figure.has, 0.0))) & 1 != 0) {
                // (in the game it has the face of how they feel. Here they all have one that smiles a little, and nobody does that there)
                let h = &Held { mask: bloom_mill::body::Mask { smile: h.mask.smile.or(Some(-0.3)), ..h.mask }, ..h.clone() };
                match st.nth(doll, i) { Some(d) => { let q = d.figure.head_of(h, t).unwrap_or(q); let mut r = d.rig(&q, None); d.faced(&mut r, &q, h); burns.push((dolls.len(), h.mask.power.unwrap_or(1.0))); dolls.push(r); } None => loose.extend(Figure { has: 1, ..st.figure.clone() }.boxes(&q)) }
            }
        }
        // plates of theirs, once they have come off them, until the thing they are for is so far that it is drawn itself
        if let (Some(s), Some(d)) = (st.score.as_ref(), st.fine()) {
            use bloom_mill::score::{Deed, What};
            let off = s.peeled(t);
            let done = s.cues.iter().any(|c| c.t <= t && matches!(c.what, What::Deed(Deed::Serve(_)))) && st.ware(&format!("{}_1", bloom_mill::station::cradle::ware(st.job.kind))).is_some();
            for (i, x) in f.things.iter().enumerate().filter(|(i, _)| p.things[*i].grow > 0.05 && !done) {
                if let Some(q) = s.plate_of(i as u8).filter(|q| off.contains(q)) { dolls.extend(d.plate(q, *x, st.casing)); }
            }
        }
        // whatever it handles that was a part of somebody
        for (i, x) in f.things.iter().enumerate() {
            let Some(part) = st.score.as_ref().and_then(|s| { let k = i as u8; let piece = s.limb_of(k).is_some_and(|l| s.share_of(k) != bloom_mill::score::Share::All || s.bent(l, t).iter().any(|b| b.is_some())); if !piece && s.apart(t).iter().any(|q| q.1 == k) { None } else { s.part_of(k, t) } }) else { continue };
            // (a head that has come off somebody who is still there in two halves has been drawn already)
            if part == bloom_mill::body::Part::Head && held.first().is_some_and(|h| h.apart.is_some()) { continue; }
            let s = st.score.as_ref().expect("there is something it handles");
            if let Some(l) = s.limb_of(i as u8) {
                let (bend, right) = (s.bent(l, t), part == bloom_mill::body::Part::ArmR);
                if bend.iter().any(|b| b.is_some()) || s.share_of(i as u8) != bloom_mill::score::Share::All {
                    match doll { Some(_) => dolls.push(st.fine().expect("there is one").arm(right, &bend, s.share_of(i as u8), *x)), None => loose.extend(Figure { has: part.bit(), ..st.figure.clone() }.boxes(&st.figure.arm_bent(right, &bend).moved(*x))) }
                    continue;
                }
            }
            let b = st.figure.piece(part).moved(*x);
            match doll { Some(d) => dolls.push(d.rig(&b, None)), None => loose.extend(Figure { has: part.bit(), ..st.figure.clone() }.boxes(&b)) }
        }
    }
<<<<<<< m/mill.mine
    // what is being made of them, as far as it has got: out of a folder ($WARES) if it has been drawn, or else the limbs it is made of, bent as they are going to be
    if let (Some(s), Some(d)) = (st.score.as_ref(), st.fine().filter(|_| !nobody)) {
=======
    let at_table = st.rig.has("cradle").is_some();
    // what is being made of them, as far as it has got: out of a folder ($WARES) if it has been drawn, or else the limbs it is made of, bent as they are going to be
    if let (Some(s), Some(d)) = (st.score.as_ref().filter(|_| at_table), st.fine().filter(|_| !nobody)) {
>>>>>>> m/mill.theirs
        use bloom_mill::{score::{Deed, Limb, Share, What}, station::cradle};
        let deeds = |f: &dyn Fn(Deed) -> bool| s.cues.iter().any(|c| c.t <= t && matches!(c.what, What::Deed(d) if f(d)));
        let kind = if st.job.kind != 0 { st.job.kind } else { cradle::kind_of(match (st.make.id, st.job.option) { ("clasp", 0) | ("crossing", 0 | 3 | 4 | 5) => "sidearm", ("clasp", 1) => "stick", ("clasp", 3) => "helve", ("clasp", 4) => "stitch", ("clasp", 6) | ("crossing", 1) => "lantern", ("clasp", 7) => "latchkey", ("crossing", 2) => "lodestar", _ => "" }) };
        // (at which stop it is when it comes, and at which when it leaves)
        let stop = s.cues.iter().find_map(|c| match c.what { What::Deed(Deed::Serve(n)) => Some((c.t, n)), _ => None });
        let step = stop.map_or(3, |(at, n)| if t >= at { n } else { n.saturating_sub(1) });
        let ware = st.ware(&if step > 4 { cradle::ware(kind).to_string() } else { format!("{}_{step}", cradle::ware(kind)) });
        for (i, x) in f.things.iter().enumerate().filter(|(i, _)| p.things[*i].grow > 0.05 && !deeds(&|d| matches!(d, Deed::Out(n, _) if n as usize == *i))) {
            let k = i as u8;
            let limb = s.limb_of(k).filter(|_| s.work.is_some() && deeds(&|d| d == Deed::Fit(k)));
<<<<<<< m/mill.mine
            if s.work == Some(k) && !matches!(st.make.id, "fitting" | "usher") {
                if let Some(w) = &ware { dolls.push(w.thing(*x)); continue; }
                if s.limb_of(k).is_some() { continue; }
=======
            // (what is made of a limb of theirs is that limb, until it has been said how far it is now)
            let done = stop.is_some_and(|q| t >= q.0);
            if s.work == Some(k) && !matches!(st.make.id, "fitting" | "usher") && (done || s.limb_of(k).is_none()) {
                if let Some(w) = &ware {
                    use bloom_mill::body::J;
                    let b = &w.figure.build;
                    let (upper, fore) = if b.long(J::ElbowR, J::WristR) > 0.05 { (b.long(J::ShoulderR, J::ElbowR), b.long(J::ElbowR, J::WristR)) } else { let b = &d.figure.build; (b.long(J::ShoulderR, J::ElbowR), b.long(J::ElbowR, J::WristR)) };
                    dolls.push(w.thing(*x * Affine3A::from_translation(Vec3::Y * cradle::below_the_shoulder(kind, upper, fore))));
                    continue;
                }
>>>>>>> m/mill.theirs
                let l = cradle::lies(kind);
                for h in 0..l.hands {
                    let y = *x * if h == 0 { Affine3A::IDENTITY } else { let q = Affine3A::from_quat(l.turn); q.inverse() * Affine3A::from_translation(Vec3::new(0.0, 0.0, -2.0 * l.at[2])) * q };
                    dolls.push(d.arm(h == 0, &l.bend.map(Some), if l.share == Share::All { Share::Lower } else { l.share }, y));
                }
<<<<<<< m/mill.mine
            } else if let Some(l) = limb.filter(|_| ware.is_none() || stop.is_none_or(|q| t < q.0)) {
=======
            } else if s.work == Some(k) && st.make.id == "usher" {
                // (whatever she has been in, by its shoulders)
                let build = bloom_mill::body::Figure::new(1.45);
                let g = bloom_mill::body::Goes { at: *x * Affine3A::from_translation(Vec3::NEG_Y * build.build.pos(bloom_mill::body::J::Neck).y), gait: bloom_mill::body::Gait::Legs, ..Default::default() };
                let b = build.pose(&Held { seat: g.at, goes: Some(g), ..Default::default() }, t);
                dolls.push(of_iron(&Body { has: 62, ..b }, &g, 0, false));
            } else if let Some(l) = limb.filter(|_| ware.is_none() || !done) {
>>>>>>> m/mill.theirs
                let right = matches!(l, Limb::On(_, 1)) || s.part_of(k, 0.0) == Some(bloom_mill::body::Part::ArmR);
                dolls.push(d.arm(right, &s.bent(l, t), s.share_of(k), *x));
            }
        }
    }
<<<<<<< m/mill.mine
=======
    // what is being made there, or handed over, or tried: the real thing, if it is there in a file
    let ware = |k: u8, x: Affine3A| st.wares.get(&k).map(|d| d.thing(x * Affine3A::from_translation(Vec3::Y * station::customer_hands::begins_at(k))));
    if let Some((i, x)) = st.score.as_ref().filter(|_| !at_table).and_then(|s| s.work).and_then(|i| f.things.get(i as usize).map(|x| (i as usize, *x))).filter(|(i, _)| p.things[*i].grow > 0.05) { let _ = i; dolls.extend(ware(st.job.kind, x)); }
    for (n, k) in &st.shelf { if st.score.is_some() && *n == st.job.place as u16 { continue; } dolls.extend(ware(*k, station::pickup::lies(&st.spec, *k, *n))); }
>>>>>>> m/mill.theirs
    // what they had about them, for as long as there is anything to be seen of it
    if st.score.is_some() {
        for (i, x) in f.things.iter().enumerate().filter(|(i, _)| p.things[*i].grow > 0.05) {
            let Some(q) = st.job.things.get(i).filter(|q| q.there()) else { continue };
            if st.score.as_ref().and_then(|s| s.part_of(i as u8, t)).is_none() { stand_in(&mut loose, q, *x); }
        }
    }
    // whoever is a head in it sits where its collar is just now
    let seated = if held.is_empty() || st.score.is_none() { st.company(&f, &[], t) } else { who.clone() };
    for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort == Sort::Head) {
        let Some(b) = seated.get(i) else { continue };
        // (a place where nobody is)
        if !(seated.len() > i && st.now.heads[i].there) && !(st.score.is_some() && st.job.place as usize == i) { continue; }
        let mut r = d.rig(b, None);
        let mut mask = held.get(i).map(|h| h.mask).unwrap_or_default();
        if !st.now.heads[i].on && held.is_empty() { mask.power = Some(0.0); mask.lid = [Some(0.1); 2]; }
        d.masked(&mut r, &mask);
        burns.push((dolls.len(), mask.power.unwrap_or(1.0)));
        dolls.push(r);
    }
    // (whoever uses it, if one wants to see them)
    if st.make.sort == Sort::Head && st.shows_user { if let Some(b) = seated.last() { loose.extend(Figure::new(1.7).boxes(b)); } }
    for (i, d) in st.heads.iter().enumerate().filter(|_| st.make.sort != Sort::Head && st.make.id != "copyist") {
        let Some(s) = st.rig.sockets.iter().find(|s| s.name == format!("neck.{i}")) else { continue };
        let at = f.bones[s.bone as usize] * Affine3A::from_translation(s.at);
        dolls.push(d.rig(&d.figure.piece(bloom_mill::body::Part::Head).moved(at), None));
    }
    // the copyist: one in the cradle, and the other in as many pieces as there are of it yet
    if st.make.id == "copyist" {
        use bloom_mill::station::copyist::COATS;
        if held.is_empty() { for (i, d) in st.heads.iter().enumerate().filter(|(i, _)| st.now.heads[*i].there) { let s = st.rig.socket(&format!("neck.{i}")); dolls.push(d.rig(&d.figure.piece(bloom_mill::body::Part::Head).moved(f.bones[s.bone as usize] * Affine3A::from_translation(s.at)), None)); } }
        let coats = std::array::from_fn(|i| p.things.get(COATS + i).map_or(1.0, |r| r.grow));
        for r in bloom_mill::doll::both(&st.heads, &held, &who, &f.things, coats) { dolls.push(r); }
    }
    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
    let mut rigs = vec![(&st.rig, &f, Affine3A::IDENTITY, &p.heat[..], &p.lamp[..])];
    rigs.extend(st.rails.iter().map(|r| (r, &one, Affine3A::IDENTITY, &[][..], &[][..])));
    let lit: Vec<[f32; 1]> = (0..dolls.len()).map(|i| [burns.iter().find(|b| b.0 == i).map_or(1.0, |b| b.1.max(0.02))]).collect();
    let four = Frame { bones: vec![Affine3A::IDENTITY; 4], ..Default::default() };
    let warm: Vec<Option<[f32; 4]>> = (0..dolls.len()).map(|i| hots.iter().find(|h| h.0 == i).map(|h| COOLED.map(|k| h.1 * k))).collect();
    rigs.extend(dolls.iter().zip(&lit).zip(&warm).map(|((d, l), h)| match h { Some(h) => (d, &four, Affine3A::IDENTITY, &h[..], &l[..]), None => (d, &one, Affine3A::IDENTITY, &[][..], &l[..]) }));
    // whoever is kept there between jobs, but for the one it is about just now
    let busy = st.score.is_some().then_some(st.job.place as usize);
    rigs.extend(st.kept.iter().enumerate().filter(|(i, _)| Some(*i) != busy).filter_map(|(i, d)| d.as_ref().and_then(|d| station::place(st.make.id, &st.spec, i as u16).map(|x| (&st.stock[*d], &one, x, &[][..], &[1.0f32][..])))));
    // (its own lamps light it as well)
    let mut room = room.clone();
    for (l, k) in st.rig.lamps.iter().zip(&p.lamp) { room.lights.push((f.bones[l.bone as usize].transform_point3(l.at), l.rgb.map(|c| c * k), l.reach)); }
    // (and whatever flashes, sprays or is poured just then)
    if let (Some(q), Some(s)) = (&mut room.hall, &st.score) {
        for (h, g) in &mut q.fires { *g = h.gain(t, false); }
        q.glims = fly::glims(s, t, false, &mut |spot: Spot, way: Vec3, _: f32| { let x = st.rig.frame(spot, &p, &who, &f.bones, 0); (x.translation.into(), x.transform_vector3(way).normalize_or(Vec3::Y)) });
    }
    let k = if fine { 2 } else { 1 };
    let q = picture(w * k, h * k, eye, &room, &Scene { rigs, loose, motes });
    (if fine { q.half() } else { q }, f.short.iter().copied().fold(0.0, f32::max))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = a.iter().filter(|w| !w.contains('=')).map(|w| w.as_str()).collect();
    let o: HashMap<&str, &str> = a.iter().filter_map(|w| w.split_once('=')).collect();
    let n = |k: &str, d: f32| o.get(k).and_then(|v| v.split(',').next()).and_then(|v| v.parse().ok()).unwrap_or(d);
    // (a word with several numbers has one for each place)
    let at = |i: usize| { let o = &o; move |k: &str, d: f32| -> f32 { o.get(k).and_then(|v| v.split(',').nth(i).or(v.split(',').last())).and_then(|v| v.parse().ok()).unwrap_or(d) } };
    match words.first().copied().unwrap_or("list") {
        // (`mill check clasp who=6`: with everybody there might be, so many runs of each option in each of four ways of building it; some minutes)
        "check" => {
            let mut bad = 0;
            for m in station::ALL.iter().filter(|m| words.get(1).is_none_or(|w| *w == m.id)) {
                let v = if o.contains_key("who") { check::everybody(m, n("who", 4.0) as u64) } else { check::station(m) };
                let (all, on) = check::strikes(m);
                if all > 0 { println!("{}: {on} of {all} heavy sounds fall on the beat", m.id); }
                bad += v.len();
                println!("{}: {}", m.id, if v.is_empty() { "nothing wrong".into() } else { v.join("\n    ") });
            }
            std::process::exit((bad > 0) as i32);
        }
<<<<<<< m/mill.mine
=======
        "weight" => {
            let m = station::by_id(words[1]).unwrap_or_else(|| panic!("there is no {:?}", words[1]));
            let rig = m.rig(&Spec { long: n("long", 6.0), house: n("house", 0.0) as u8, variant: 0 });
            let mut v: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
            // (what is numbered is one thing: "lead.a0.3" and "lead.a1.0")
            let name = |b: u16| rig.bones[b as usize].name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_string();
            for b in 0..rig.bones.len() { v.entry(name(b as u16)).or_default().0 += 1; }
            for t in rig.idx.chunks_exact(3) { v.entry(name(rig.verts[t[0] as usize].bone as u16)).or_default().1 += 1; }
            let mut v: Vec<_> = v.into_iter().collect();
            v.sort_by_key(|q| std::cmp::Reverse(q.1 .1 + q.1 .0 * 40));
            for (n, (parts, tris)) in v { println!("{tris:6} {parts:4}  {n}"); }
            println!("{}: {} parts, {} triangles", m.id, rig.bones.len(), rig.triangles());
        }
>>>>>>> m/mill.theirs
        "deeds" => {
            let m = station::by_id(words[1]).unwrap_or_else(|| panic!("there is no {:?}", words[1]));
            let spec = Spec { long: n("long", 6.0), house: n("house", 0.0) as u8, variant: 0 };
            let rig = m.rig(&spec);
            for (i, c) in m.options.iter().enumerate().filter(|(_, c)| o.get("option").is_none_or(|v| *v == c.id)) {
                let job = Job { option: i as u8, seed: n("seed", 1.0) as u64, has: n("has", 63.0) as u8, tall: n("tall", 1.65), grade: 4, awake: n("awake", 1.0) > 0.5, cruel: 0.5, fight: n("fight", 0.4), much: n("much", 0.5), place: n("place", 0.0) as u8, kind: n("kind", 0.0) as u8, many: n("many", 0.0) as u32, at: Vec3::new(0.6, 1.5, -2.0), temper: n("temper", 0.0) as u8, asked: n("asked", 0.0) as u8, ..Default::default() };
                let s = (m.score)(&rig, &spec, &job);
                println!("{} {}: {:.1} s, {:.1} beats, work {:?}", m.id, c.id, s.long, (s.long - 8.8) / 1.1, s.work);
<<<<<<< m/mill.mine
                for q in &s.cues { match &q.what { bloom_mill::score::What::Deed(d) => println!("  {:7.2} s {:7.2}  {d:?}", q.t, (q.t - 8.8) / 1.1), bloom_mill::score::What::Say(w, a) if o.contains_key("said") => println!("  {:7.2} s {:7.2}      {w:?} {a:?}", q.t, (q.t - 8.8) / 1.1), _ => {} } }
=======
                for q in &s.cues { match &q.what { bloom_mill::score::What::Deed(d) => println!("  {:7.2} s {:7.2}  {d:?}", q.t, (q.t - 8.8) / 1.1), bloom_mill::score::What::Sound(x, _, loud, _) if o.contains_key("off") && *loud >= 0.5 && bloom_mill::pulse::heavy(x) && { let u = q.t / 0.55; (u - u.round()).abs() * 0.55 > 0.06 } => println!("  {:7.2} s {:7.2}      {x} is off the beat", q.t, (q.t - 8.8) / 1.1), bloom_mill::score::What::Say(w, a) if o.contains_key("said") => println!("  {:7.2} s {:7.2}      {w:?} {a:?}", q.t, (q.t - 8.8) / 1.1), _ => {} } }
>>>>>>> m/mill.theirs
            }
        }
        "one" | "film" => {
            let m = station::by_id(words[1]).unwrap_or_else(|| panic!("there is no {:?}; `mill list` says what there is", words[1]));
            let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
            let mut rig = m.rig(&spec);
            dyed(&mut rig, o.get("doll").copied().unwrap_or("nan"), o.get("hers").copied());
            let doll = match o.get("doll").copied().unwrap_or("nan") { "boxes" => None, d => Doll::load(&format!("{}/{d}.doll", std::env::var("DOLLS").unwrap_or_else(|_| "dolls".into()))) };
            let mut figure = doll.as_ref().map(|d| d.figure.clone()).unwrap_or_else(|| Figure::new(1.7));
            figure.has = n("has", 63.0) as u8;
            // (by its number or by its name)
            let option = o.get("option").map_or(0, |v| v.parse().ok().or_else(|| m.option(v)).unwrap_or_else(|| panic!("{} has no {v:?}", m.id)));
            let mut things = [station::Thing::default(); station::THINGS];
            for (q, w) in things.iter_mut().zip(o.get("things").copied().unwrap_or("").split(',')) { *q = station::Thing::common(w); }
            for (i, q) in things.iter_mut().enumerate() { (q.to, q.from, q.dear) = (at(i)("to", 1.0) as u8, at(i)("in", 0.0) as u8, at(i)("dear", 0.0) as u8); }
<<<<<<< m/mill.mine
            let job = Job { option, seed: n("seed", 1.0) as u64, has: figure.has, tall: figure.build.tall, grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), place: n("place", 0.0) as u8, at: Vec3::new(n("ax", 0.6), n("ay", 1.5), n("az", -2.0)), kind: n("kind", 0.0) as u8, mind: mind(&n), many: n("many", 0.0) as u32, things, temper: n("temper", 0.0) as u8, asked: n("asked", 0.0) as u8, beat: n("beat", 0.0) as u32 };
=======
            let job = Job { option, seed: n("seed", 1.0) as u64, has: figure.has, tall: figure.build.tall, grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), place: n("place", 0.0) as u8, at: Vec3::new(n("ax", 0.6), n("ay", 1.5), n("az", -2.0)), kind: n("kind", 0.0) as u8, mind: mind(&n), many: n("many", 0.0) as u32, things, temper: n("temper", 0.0) as u8, asked: n("asked", 0.0) as u8, beat: n("beat", 0.0) as u32, word: { let mut w = [0u8; 20]; for (a, b) in w.iter_mut().zip(o.get("word").copied().unwrap_or("Elsie Brandt").bytes()) { *a = b; } w } };
>>>>>>> m/mill.theirs
            let score = (n("idle", 0.0) < 0.5).then(|| (m.score)(&rig, &spec, &job));
            let long = score.as_ref().map(|s| s.long).unwrap_or(6.0);
            let (lo, hi) = rig.bounds();
            println!("{}: {} triangles, {} parts, {} arms, painting {}x{}, {:.1} x {:.1} x {:.1} m; {:.1} s", m.name, rig.triangles(), rig.bones.len(), rig.arms.len(), rig.w, rig.h, hi.x - lo.x, hi.y - lo.y, hi.z - lo.z, long);
            let dir = std::env::var("DOLLS").unwrap_or_else(|_| "dolls".into());
            let places = rig.sockets.iter().filter(|s| s.name.starts_with("neck.")).count();
            let who: Vec<&str> = o.get("heads").copied().unwrap_or("nan,basic,fem,nan_grey,labor,fem_worn").split(',').collect();
            let heads: Vec<Doll> = who.iter().take(places).filter_map(|d| Doll::load(&format!("{dir}/{d}.doll"))).collect();
            let mut now = Now { rate: n("rate", 1.0), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: n("mood", 0.3), awake: n("awake", 1.0), seed: 1, clocks: Clocks { near: n("near", -999.0), stare: n("stare", -999.0), stood: 0.0, lost: n("lost", -999.0), empty: n("empty", -999.0), night: n("night", 0.0), rain: n("rain", 0.0) }, state: n("state", 0.0), show: [0, 1, 2, 3].map(|i| at(i)("show", 0.0) as u32), ..Default::default() };
            // (each is as large as it is, and of its own class)
            let like = |d: &Doll, name: &str| {
                let c = d.corners(&d.figure.piece(bloom_mill::body::Part::Head));
                let (lo, hi) = c.iter().fold((Vec3::MAX, Vec3::MIN), |a, p| (a.0.min(*p), a.1.max(*p)));
                (hi - lo.max(Vec3::new(-9.0, 0.0, -9.0)), ["basic", "fem", "nan", "labor", "misc"].iter().position(|k| name.starts_with(k)).unwrap_or(2) as u8)
            };
            for (i, h) in now.heads.iter_mut().take(heads.len()).enumerate() { *h = mind(&at(i)); (h.size, h.class) = like(&heads[i], who[i]); }
            let place = (n("place", 0.0) as usize).min(5);
            let job = if now.heads[place].there && m.sort == Sort::Head { Job { mind: now.heads[place], awake: now.heads[place].on, ..job } } else { job };
            let score = if m.sort == Sort::Head { score.map(|_| (m.score)(&rig, &spec, &job)) } else { score };
            let fine = doll.as_ref().map(|d| d.finer(0.04));
            let named = o.get("doll").copied().unwrap_or("nan");
            let casing = (named.starts_with("nan") && !named.ends_with("_bare") || named.starts_with("fem")).then(|| colours(named, o.get("hers").copied())[0]);
            let rails = rails(&rig, spec.house);
            let by = (Affine3A::from_translation(Vec3::new(n("ux", 0.0), 0.0, n("uz", 0.0))) * check::before(m), Vec3::new(n("walk", 0.0), 0.0, 0.0));
            let shows_user = n("user", 0.0) > 0.5;
            let crew: Vec<Doll> = o.get("crew").map(|v| v.split(',').filter_map(|d| Doll::load(&format!("{dir}/{d}.doll"))).collect()).unwrap_or_default();
            // (`kept=60`: so many are kept there; `gap=31,40`: nobody is in those places)
            let gaps: Vec<usize> = o.get("gap").map(|v| v.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
            let mut stock = vec![];
            if n("kept", 0.0) > 0.0 {
                for d in ["nan", "basic_worn", "labor", "fem", "nan_grey", "misc", "basic", "fem_worn", "nan_worn"] { for has in if d == "misc" || d == "labor" { vec![63u8] } else { vec![63u8, 15, 1] } { if let Some(q) = Doll::load(&format!("{dir}/{d}.doll")) { stock.push(block(&q.finer(0.07), has, 0.25, Affine3A::IDENTITY)); } } }
            }
            let kept = (0..n("kept", 0.0) as usize).map(|i| (!gaps.contains(&i) && !stock.is_empty()).then(|| (bloom_mill::dice::mix(i as u64 * 31 + 5) % stock.len() as u64) as usize)).collect();
<<<<<<< m/mill.mine
            let st = Stage { stock, kept, crew, rig, spec, heads, now, job, by, shows_user, make: m, score, figure, fine, casing, rails, far: Default::default(), baled: Default::default(), wares: Default::default() };
=======
            // (`wares`: what is made of people, out of the folder `$WARES`. `shelf=1`: the window of Pickup is full of it)
            let wares: HashMap<u8, Doll> = std::env::var("WARES").ok().map(|w| station::cradle::WARES.iter().enumerate().filter_map(|(i, k)| Doll::load(&format!("{w}/{k}.doll")).or_else(|| Doll::load(&format!("{dir}/misc.doll")).filter(|_| station::customer_hands::size(i as u8 + 1) != station::customer_hands::Size::Small)).map(|d| (i as u8 + 1, d))).collect()).unwrap_or_default();
            let of = |v: &[&str], i: u16| station::cradle::kind_of(v[(bloom_mill::dice::mix(i as u64 * 17 + 3) % v.len() as u64) as usize]);
            let shelf: Vec<(u16, u8)> = if n("shelf", 0.0) < 0.5 { vec![] } else { (27..64u16).filter(|i| i % 7 != 3).map(|i| (i, if i < 39 { of(&["stick", "backbone", "helve", "stick", "latchkey"], i) } else { of(&["lantern", "lodestar", "hindsight", "lantern", "stitch", "valuer", "hindsight"], i) })).collect() };
            let st = Stage { wares, shelf, steps: Default::default(), stock, kept, crew, rig, spec, heads, now, job, by, shows_user, make: m, score, figure, fine, rails, far: Default::default(), baled: Default::default() };
>>>>>>> m/mill.theirs
            let times: Vec<f32> = match o.get("t") { Some(v) => v.split(',').filter_map(|v| v.parse().ok()).collect(), None => { let k = n("n", 6.0) as usize; (0..k).map(|i| long * (i as f32 + 0.35) / k as f32).collect() } };
            let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((620, 520));
            let cols = (n("cols", 3.0) as i32).min(times.len() as i32).max(1);
            let mut out = Picture::new(w * cols, h * ((times.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]);
            let to = o.get("at").map(|v| { let v: Vec<f32> = v.split(',').filter_map(|v| v.parse().ok()).collect(); Vec3::new(v[0], v[1], v[2]) }).unwrap_or(Vec3::new(0.0, n("high", m.view[0]), 0.0));
            let eye = Eye { fov: n("fov", 45.0), ..Eye::round(to, n("yaw", m.view[1]), n("pitch", m.view[2]), n("far", m.view[3])) };
            let mut room = match o.get("light").copied() { Some("plain") => Room::plain(), Some("mill") => Room::mill(), _ => Room::works() };
            if let Some(w) = o.get("wall") { room.wall = w.parse().ok(); }
            for (i, t) in times.iter().enumerate() {
                let (mut q, short) = moment(&st, &doll, *t, w, h, &eye, &room, o.get("doll") == Some(&"none"), true);
                q.note(4, 4, &format!("{t:.1}"), 2);
                out.stamp(&q, i as i32 % cols * w, i as i32 / cols * h);
                if short > 0.03 { println!("at {t:.1} an arm stays {:.0} cm short of where it is wanted", short * 100.0); }
            }
            if words[0] == "film" {
                // (so many pictures a second, four at a time, and then in a row)
                let fps = n("fps", 20.0);
                let (t0, t1) = (n("from", 0.0), n("to", long));
                let count = ((t1 - t0) * fps) as usize;
                let dir = std::env::temp_dir().join(format!("mill_film_{}", std::process::id()));
                std::fs::create_dir_all(&dir).expect("somewhere for the pictures");
                let next = std::sync::atomic::AtomicUsize::new(0);
                let turn = n("turn", 0.0);
                std::thread::scope(|sc| for _ in 0..3 { sc.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= count { return; }
                    let t = t0 + i as f32 / fps;
                    let eye = Eye { fov: n("fov", 45.0), ..Eye::round(to, n("yaw", m.view[1]) + turn * i as f32 / count as f32, n("pitch", m.view[2]), n("far", m.view[3])) };
                    let (q, _) = moment(&st, &doll, t, w, h, &eye, &room, o.get("doll") == Some(&"none"), false);
                    std::fs::write(dir.join(format!("{i:05}.png")), q.png()).expect("a picture");
                }); });
                let ok = std::process::Command::new("ffmpeg").args(["-y", "-loglevel", "error", "-framerate", &fps.to_string(), "-i"]).arg(dir.join("%05d.png")).args(["-pix_fmt", "yuv420p", "-crf", "20", words[2]]).status();
                let _ = std::fs::remove_dir_all(&dir);
                println!("{count} pictures: {}", ok.map(|s| if s.success() { "in a row" } else { "ffmpeg would not" }).unwrap_or("there is no ffmpeg here"));
                return;
            }
            std::fs::write(words[2], out.png()).expect("somewhere to write to");
        }
        "all" => {
            // every machine there is, side by side, a third of the way into what is asked of it
            let ids: Vec<&Make> = station::ALL.iter().filter(|m| words.len() < 3 || words[2..].contains(&m.id)).collect();
            let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((300, 260));
            let cols = (n("cols", 7.0) as i32).min(ids.len() as i32).max(1);
            let next = std::sync::atomic::AtomicUsize::new(0);
            let out = std::sync::Mutex::new(Picture::new(w * cols, h * ((ids.len() as i32 + cols - 1) / cols), [0, 0, 0, 255]));
            let doll = Doll::load(&format!("{}/{}.doll", std::env::var("DOLLS").unwrap_or_else(|_| "dolls".into()), o.get("doll").copied().unwrap_or("nan")));
            std::thread::scope(|sc| for _ in 0..3 { sc.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(m) = ids.get(i) else { return };
                let spec = Spec { long: 6.5, house: n("house", 0.0) as u8, ..Default::default() };
                let rig = m.rig(&spec);
                let figure = doll.as_ref().map(|d| d.figure.clone()).unwrap_or_else(|| Figure::new(1.7));
                let job = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has: 63, tall: figure.build.tall, grade: 4, awake: true, cruel: 0.6, fight: 0.6, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), many: 0b10110111, ..Default::default() };
                let score = (n("idle", 0.0) < 0.5).then(|| (m.score)(&rig, &spec, &job));
                let t = score.as_ref().map_or(3.0, |s| s.long) * n("at", 0.4);
                let now = Now { rate: 1.0, eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.3, awake: 1.0, seed: 1, ..Default::default() };
                let rails = rails(&rig, spec.house);
                let fine = doll.as_ref().map(|d| d.finer(0.05));
<<<<<<< m/mill.mine
                let casing = None;
                let st = Stage { stock: vec![], kept: vec![], crew: vec![], rig, spec, heads: vec![], now, make: m, score, figure, fine, casing, rails, far: Default::default(), baled: Default::default(), wares: Default::default(), by: (Affine3A::from_translation(Vec3::new(0.0, 0.9, -2.0)), Vec3::new(0.0, 1.2, -1.5)), job, shows_user: false };
=======
                let st = Stage { wares: Default::default(), shelf: vec![], steps: Default::default(), stock: vec![], kept: vec![], crew: vec![], rig, spec, heads: vec![], now, make: m, score, figure, fine, rails, far: Default::default(), baled: Default::default(), by: (Affine3A::from_translation(Vec3::new(0.0, 0.9, -2.0)), Vec3::new(0.0, 1.2, -1.5)), job, shows_user: false };
>>>>>>> m/mill.theirs
                let eye = Eye { fov: 45.0, ..Eye::round(Vec3::new(0.0, m.view[0], 0.0), m.view[1], m.view[2], m.view[3] * n("far", 1.0)) };
                let room = if o.get("light") == Some(&"plain") { Room::plain() } else { Room::works() };
                let (mut q, _) = moment(&st, &doll, t, w, h, &eye, &room, false, false);
                q.note(4, 4, m.id, 2);
                out.lock().unwrap().stamp(&q, i as i32 % cols * w, i as i32 / cols * h);
            }); });
            std::fs::write(words[1], out.into_inner().unwrap().png()).expect("somewhere to write to");
        }
        "trace" => {
            // where an arm is, picture by picture: for finding out why it jumps
            let m = station::by_id(words[1]).expect("there is no such station");
            let spec = Spec { long: 6.0, ..Default::default() };
            let rig = m.rig(&spec);
            let seed = n("seed", 0.0) as u64;
            let fig = Figure { has: [63, 63, 0b001111, 0b000011][seed as usize & 3], ..Figure::new([1.65, 1.9, 1.6, 1.75][seed as usize & 3]) };
            let s = (m.score)(&rig, &spec, &Job { option: n("option", 0.0) as u8, seed, has: fig.has, tall: fig.build.tall, grade: 5 - (seed as u8 & 3), awake: seed != 2, cruel: seed as f32 / 3.0, fight: seed as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), things: check::about_them(seed), ..Default::default() });
            let k = rig.arm(o.get("arm").copied().unwrap_or("left"));
            let (a, b) = (n("from", 0.0), n("to", 1.0));
            let mut t = a;
            while t < b {
                let (p, f, _) = check::moment(m, &spec, &rig, Some(&s), &fig, t);
                let x = f.bones[rig.arms[k].tool as usize];
                let r = p.reach[k].unwrap();
                println!("{t:6.2}  wrist {:.2}  tip {:.2}  {:?} -> {:?} {:.2}   way {:?} -> {:?} {:.2}  short {:.2}", Vec3::from(x.translation), x.transform_point3(Vec3::NEG_Y * rig.arms[k].l3), r.from, r.to, r.mix, r.way.0, r.way.1, r.way.2, f.short[k]);
                t += n("step", 1.0 / 30.0);
            }
        }
        "line" => {
            // a way of every sort, and somebody on it
            use bloom_mill::{line, track::Track};
            let t = Track::new(&[Vec3::new(-3.5, 3.4, 1.5), Vec3::new(3.2, 2.6, 1.5), Vec3::new(3.2, 1.8, -3.0), Vec3::new(-2.0, 1.2, -3.6)], 1.1, false);
            let w = match o.get("way").copied().unwrap_or("rail") { "chute" => line::Way::Chute, "cups" => line::Way::Cups, "pipe" => line::Way::Pipe(70), _ => line::Way::Rail };
            let rig = line::build(&t, w, n("house", 0.0) as u8);
            println!("{} triangles, painting {}x{}, {:.1} m", rig.triangles(), rig.w, rig.h, t.long());
            let f = rig.solve(&rig.still(), &[]);
            let eye = Eye::round(Vec3::new(0.0, 1.8, -1.0), n("yaw", 20.0), n("pitch", 14.0), n("far", 8.0));
            std::fs::write(words[1], picture(1000, 640, &eye, &Room::works(), &Scene { rigs: vec![(&rig, &f, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes: vec![] }).png()).expect("somewhere to write to");
        }
        "time" => {
            for m in station::ALL {
                let spec = Spec { long: 6.0, ..Default::default() };
                let t0 = std::time::Instant::now();
                let rig = m.rig(&spec);
                let made = t0.elapsed();
                let s = (m.score)(&rig, &spec, &Job { seed: 3, has: 63, tall: 1.65, grade: 4, awake: true, cruel: 0.5, fight: 0.5, ..Default::default() });
                let fig = Figure::new(1.65);
                let t0 = std::time::Instant::now();
                let n = 400;
                for i in 0..n { let _ = check::moment(m, &spec, &rig, Some(&s), &fig, s.long * i as f32 / n as f32); }
                println!("{:<10} made in {:>4} ms; {:>5} triangles, {:>3} parts, {:>4}x{:<4}; one moment (five times over) {:>5.0} us", m.id, made.as_millis(), rig.triangles(), rig.bones.len(), rig.w, rig.h, t0.elapsed().as_micros() as f32 / n as f32);
            }
        }
        "cube" => {
            let (w, h) = o.get("size").and_then(|s| s.split_once('x')).map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((330, 330));
            let list = |k: &str, d: &str| o.get(k).copied().unwrap_or(d).split(',').map(|s| s.to_string()).collect::<Vec<_>>();
            let (dolls, has, ks) = (list("doll", "nan"), list("has", "63"), list("k", "0,0.35,0.7,1,1,1"));
            let rows = dolls.len() * has.len();
            let mut out = Picture::new(w * ks.len() as i32, h * rows as i32, [0, 0, 0, 255]);
            for (r, (d, hs)) in dolls.iter().flat_map(|d| has.iter().map(move |h| (d, h))).enumerate() {
                let doll = Doll::load(&format!("{}/{d}.doll", std::env::var("DOLLS").unwrap_or_else(|_| "dolls".into()))).expect("no such doll").finer(0.035);
                let has: u8 = hs.parse().unwrap();
                let flat = o.contains_key("plate") || o.contains_key("strips");
                let lying = if flat {
                    use bloom_mill::body::J;
                    Figure { has, ..doll.figure.clone() }.pose(&Held { seat: Affine3A::from_translation(Vec3::Y * 0.8), pins: vec![(J::WristL, Vec3::new(-0.5, 0.75, 0.0), 1.0), (J::WristR, Vec3::new(0.5, 0.75, 0.0), 1.0)], ..Default::default() }, 0.0)
                } else {
                    bloom_mill::squash::folded(&doll.figure.build, has, Affine3A::from_translation(Vec3::Y * 0.35))
                };
                let form = if flat { bloom_mill::bale::Form::Plate } else { bloom_mill::bale::Form::Block };
                let pts = doll.corners(&lying);
                let (mid, half) = bloom_mill::squash::room(pts.iter().copied());
                let (side, seed) = (n("side", 0.5) * 0.5, n("seed", 7.0) as u64);
                let shut = if flat { Vec3::new(9.0, 9.0, 0.0125) } else { Vec3::splat(side) };
                let side = if flat { half.max_element() * 0.8 } else { side };
                println!("{d} {has}: folded {:.2} x {:.2} x {:.2}", half.x * 2.0, half.y * 2.0, half.z * 2.0);
                let far = bloom_mill::squash::Far::of(pts.iter().map(|p| *p - mid)).into(shut);
                let done = if o.contains_key("strips") { doll.stripped(&lying, seed) } else { doll.baled(&lying, shut, form, seed) };
                for (c, k) in ks.iter().enumerate() {
                    let k: f32 = k.parse().unwrap();
                    let press = bloom_mill::squash::Press { room: Affine3A::from_translation(mid), ..bloom_mill::squash::Press::on(&far, far.half.lerp(shut, (k / 0.75).min(1.0)), ((k - 0.75) / 0.25).clamp(0.0, 1.0), seed) };
                    let mid = if k < 1.0 { mid } else { Vec3::ZERO };
                    let shown = if k < 1.0 { doll.rig(&lying, (k > 0.0).then_some(&(|p: Vec3| press.at(p)) as &dyn Fn(Vec3) -> Vec3)) } else { done.clone() };
                    let one = Frame { bones: vec![Affine3A::IDENTITY], ..Default::default() };
                    let eye = Eye { fov: n("fov", 34.0), ..Eye::round(mid, n("yaw", 24.0) + if c >= 4 { (c - 3) as f32 * 95.0 } else { 0.0 }, 22.0, 1.75 * (side / 0.25).max(1.0)) };
                    let room = Room { floor: false, haze: ([0.02, 0.012, 0.008], 0.0), ..Room::plain() };
                    out.stamp(&picture(w * 2, h * 2, &eye, &room, &Scene { rigs: vec![(&shown, &one, Affine3A::IDENTITY, &[], &[])], loose: vec![], motes: vec![] }).half(), c as i32 * w, r as i32 * h);
                }
            }
            std::fs::write(words[1], out.png()).expect("somewhere to write to");
        }
        _ => for m in station::ALL { println!("{:<12} {:<28} {}", m.id, m.name, m.options.iter().map(|o| o.id).collect::<Vec<_>>().join(", ")); },
    }
}
