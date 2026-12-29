//! What can be wrong with a machine: parts that hang in the air, arms that do not reach, choreography that jumps, cues that nobody hears. The same
//! questions are asked by the tests and by `mill check`.

use crate::body::{Body, Figure, Held, Part, J, WHOLE};
use crate::kit::{Id, BASE};
use crate::rig::{Frame, Pose, Rig};
use crate::score::{Deed, Score, What};
use crate::station::{from, Job, Make, Now, Spec, Thing, THINGS};
use glam::Vec3;

/// Whoever is there when a machine runs on heads, in the order in which a score knows them: the heads by place, held as it has them or upright in their collars; and after them whoever
/// uses it, who stands before it (`by`: where, feet and front) and has their hands at a head that is near enough.
pub fn company(rig: &Rig, f: &Frame, held: &[Held], heads: &dyn Fn(usize) -> Figure, by: (&Figure, Option<glam::Affine3A>), t: f32) -> Vec<Body> {
    let mut who = vec![];
    for i in 0..crate::station::throat::places(rig) {
        let g = heads(i);
        let g = Figure { has: Part::Head.bit(), ..g };
        let h = match held.get(i) { Some(h) if h.neck => h.clone(), _ => { let s = rig.socket(&format!("neck.{i}")); Held { seat: f.bones[s.bone as usize] * glam::Affine3A::from_translation(s.at), neck: true, fight: 0.3, ..Default::default() } } };
        who.push(g.pose(&h, t));
    }
    let (fig, Some(at)) = by else { return who };
    let b = &fig.build;
    let mut h = Held { seat: at * glam::Affine3A::from_translation(b.pos(J::Seat)), fight: 0.12, ..Default::default() };
    if let Some(n) = who.iter().min_by(|a, c| a.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))).total_cmp(&c.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))))) {
        h.sees = Some(n.pos(J::Head));
        if n.pos(J::Neck).distance(at.transform_point3(b.pos(J::Chest))) < 0.62 {
            let side = at.transform_vector3(Vec3::X) * 0.17;
            let p = n.pos(J::Neck) + Vec3::Y * 0.10;
            h.pins = vec![(J::WristL, p - side, 1.0), (J::WristR, p + side, 1.0)];
        }
    }
    // (otherwise they hold their right hand out to it: for whoever takes something out of it, or lays something in it)
    if h.pins.is_empty() { h.pins.push((J::WristR, at.transform_point3(Vec3::new(0.10, b.tall * 0.62, -0.42)), 1.0)); }
    who.push(fig.pose(&h, t));
    who
}
/// Where whoever uses a machine stands: before it, looking at it, an arm's length from the front of it.
pub fn before(m: &Make) -> glam::Affine3A {
    glam::Affine3A::from_rotation_translation(glam::Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 0.0, -(m.room[1] * 0.5 + 0.75)))
}
/// How everything stands at a moment, with somebody in it who is bent as it holds them.
pub fn moment(m: &Make, spec: &Spec, rig: &Rig, s: Option<&Score>, fig: &Figure, t: f32) -> (Pose, Frame, Vec<Body>) {
    let mut p = rig.still();
    (p.now, p.rate) = (t, 1.0);
    let mut now = Now { clock: t, run: t, rate: 1.0, t: s.map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.0, awake: 1.0, seed: 1, ..Default::default() };
    if m.sort == crate::station::Sort::Head {
        // (whoever asks whether one can see her stands there and looks)
        now.heads = [crate::station::Mind { there: true, on: true, size: HEAD[1] - HEAD[0], class: 1, ..Default::default() }; 6];
        (now.clocks.near, now.clocks.stare, now.eyes) = (6.0, 4.0, Some(Vec3::new(0.2, 1.62, -(m.room[1] * 0.5 + 1.6))));
    }
    (m.habit)(rig, spec, &mut p, &now);
    if let Some(s) = s { s.pose(&mut p, t); }
    let mut who = vec![Body::default()];
    let mut f = rig.solve(&p, &who);
    if let Some(s) = s {
        for _ in 0..4 {
            let held = s.held(rig, &p, &f, &who, t);
            who = if m.sort == crate::station::Sort::Head { company(rig, &f, &held, &|_| fig.clone(), (fig, Some(before(m))), t) } else { held.iter().map(|h| Figure { has: h.there(fig.has), ..fig.clone() }.pose(h, t)).collect() };
            f = rig.solve(&p, &who);
        }
    }
    (p, f, who)
}

/// Solids that touch nothing they belong to: each has to rest against another of its own part, or of what its part is on.
pub fn floating(rig: &Rig) -> Vec<String> {
    let f = rig.solve(&rig.still(), &[]);
    let boxes: Vec<(Id, Vec3, Vec3)> = rig.lumps.iter().map(|l| {
        let x = f.bones[l.bone as usize];
        let (lo, hi) = crate::kit::boxed((0..8).map(|i| x.transform_point3(Vec3::new(if i & 1 == 0 { l.lo.x } else { l.hi.x }, if i & 2 == 0 { l.lo.y } else { l.hi.y }, if i & 4 == 0 { l.lo.z } else { l.hi.z }))));
        (l.bone, lo, hi)
    }).collect();
    let touch = |a: &(Id, Vec3, Vec3), b: &(Id, Vec3, Vec3)| (0..3).all(|i| a.1[i] < b.2[i] + 0.03 && b.1[i] < a.2[i] + 0.03);
    let n = boxes.len();
    let mut held: Vec<bool> = boxes.iter().map(|b| (b.0 == BASE && b.1.y < 0.05) || rig.bones[b.0 as usize].free).collect();
    loop {
        let mut more = false;
        for i in 0..n {
            if !held[i] && (0..n).any(|j| held[j] && touch(&boxes[i], &boxes[j])) { held[i] = true; more = true; }
        }
        if !more { break; }
    }
    (0..n).filter(|i| !held[*i]).map(|i| format!("something of \"{}\" hangs in the air at {:.2} ({:.2} large)", rig.bones[boxes[i].0 as usize].name, (boxes[i].1 + boxes[i].2) * 0.5, boxes[i].2 - boxes[i].1)).take(8).collect()
}

/// How large a head is, round the end of its neck: from its left below behind to its right above in front.
pub const HEAD: [Vec3; 2] = [Vec3::new(-0.18, 0.0, -0.20), Vec3::new(0.18, 0.39, 0.18)];

/// What is wrong with the places for heads (sockets called `neck.0`, `neck.1` ..): nothing may be where a head is but what is made to touch one (parts whose
/// names begin with `tip`), and one has to be able to see who it is. (While something is being done some have lids that they shut: parts whose names begin with `lid`.)
fn heads(m: &Make, rig: &Rig, f: &Frame, who: &[Body], said: &str) -> Vec<String> {
    let mut bad = vec![];
    for i in 0..6 {
        let Some(s) = rig.sockets.iter().find(|s| s.name == format!("neck.{i}")) else { break };
        // (on its way from hand to hand it is where the score has it)
        let at = who.get(i).map_or(f.bones[s.bone as usize] * glam::Affine3A::from_translation(s.at), |b| b.at(J::Neck));
        let back = at.inverse();
        let mut inside = 0;
        let mut who = String::new();
        let v: Vec<Vec3> = rig.verts.iter().map(|v| back.transform_point3(f.bones[v.bone as usize].transform_point3(v.p))).collect();
        for (q, v) in v.iter().zip(&rig.verts) {
            if (0..3).all(|k| q[k] > HEAD[0][k] + 0.012 && q[k] < HEAD[1][k] - 0.012) && q.y > 0.02 && !rig.bones[v.bone as usize].name.starts_with("tip") { inside += 1; who = rig.bones[v.bone as usize].name.clone(); }
        }
        if inside > 0 { bad.push(format!("{}, {said}: {inside} corners of \"{who}\" and others are inside the head in place {i}", m.id)); }
        // from two metres before it, at the height of its eyes, one sees most of its face
        let lids: Vec<bool> = rig.bones.iter().map(|b| said != "left alone" && b.name.starts_with("lid")).collect();
        let eye = Vec3::new(0.0, 0.25, -2.0);
        let mut hid = 0;
        for a in 0..5 { for b in 0..5 {
            let to = Vec3::new(-0.12 + 0.06 * a as f32, 0.09 + 0.06 * b as f32, -0.21);
            let d = to - eye;
            let hit = rig.idx.chunks_exact(3).any(|t| {
                if lids[rig.verts[t[0] as usize].bone as usize] { return false; }
                let [p, q, r] = [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]];
                let (e1, e2) = (q - p, r - p);
                let h = d.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-9 { return false; }
                let s = eye - p;
                let u = s.dot(h) / det;
                if !(0.0..=1.0).contains(&u) { return false; }
                let w = s.cross(e1);
                let vv = d.dot(w) / det;
                vv >= 0.0 && u + vv <= 1.0 && (0.05..0.99).contains(&(e2.dot(w) / det))
            });
            hid += hit as i32;
        } }
        // (whoever is being mended has been tipped over, so that one has her nape before one)
        if hid > 9 && !said.starts_with("mend") { bad.push(format!("{}, {said}: {hid} of 25 looks at the face in place {i} are stopped by something", m.id)); }
    }
    bad
}

/// What four sorts of people have about them, for whatever takes it off them: one thing in the hand; as much as there is room for, from a needle to a sack; nothing at all; three things that
/// are hard to hold.
pub fn about_them(seed: u64) -> [Thing; THINGS] {
    let v: &[(&str, u8, u8)] = match seed % 4 {
        0 => &[("key", from::HAND_R, 200)],
        1 => &[("bag", from::NOWHERE, 90), ("loaf", from::BAG, 10), ("needle", from::POCKET_L, 40), ("sack", from::BAG, 20), ("watch", from::POCKET_R, 220), ("letter", from::LINING, 250), ("coins", from::POCKET_R, 60), ("head", from::BAG, 255)],
        2 => &[],
        _ => &[("sack", from::HAND_L, 30), ("letter", from::FIST, 250), ("rifle", from::HAND_R, 120)],
    };
    let mut out = [Thing::default(); THINGS];
    for (q, (name, from, dear)) in out.iter_mut().zip(v) { *q = Thing { to: 1, from: *from, dear: *dear, ..Thing::common(name) }; }
    out
}
/// How a machine stands in a house. Most stand in one way; the great ones in either house, and those that are several (`Spec::long` says which) as each of them.
pub fn stands(m: &Make) -> Vec<Spec> {
    let longs: &[f32] = match m.id { "tower" => &[1.0, 2.0], "stand" => &[1.0, 5.0, 2.0, 3.0, 4.0], "regulator" | "two" | "points" | "old" | "hat" => &[6.0], _ => return vec![Spec { long: 6.0, ..Default::default() }] };
    longs.iter().flat_map(|l| (0..2).map(move |house| Spec { long: *l, house, variant: house })).collect()
}
/// Everything that is wrong with a station, in words.
pub fn station(m: &Make) -> Vec<String> {
    looked_at(m, &stands(m), &[0, 1, 2, 3], 1.0)
}
/// The same with one sort of person for each option, and three times as few looks: a twentieth of the work, for whoever asks after all of them at once.
pub fn quick(m: &Make) -> Vec<String> {
    let mut v = stands(m);
    v.truncate(3);
    looked_at(m, &v, &[], 3.0)
}
/// How many heavy sounds there are in all it does with somebody, and how many of them fall on a beat or half way between two.
pub fn strikes(m: &Make) -> (usize, usize) {
    let spec = Spec { long: 6.0, ..Default::default() };
    let rig = m.rig(&spec);
    let of = |o: usize, seed: u64| crate::pulse::kept(&(m.score)(&rig, &spec, &Job { option: o as u8, seed, has: WHOLE, tall: 1.65, grade: 4, awake: true, much: 0.5, ..Default::default() }).cues);
    (0..m.options.len()).flat_map(|o| (0..2).map(move |k| (o, k))).map(|(o, k)| of(o, k)).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}
fn looked_at(m: &Make, stands: &[Spec], seeds: &[u64], coarse: f32) -> Vec<String> {
    let mut bad = vec![];
    // (what has been written for a great house strikes with it: eight in ten of what one waits for)
    if crate::pulse::GREAT.contains(&m.id) {
        let (all, on) = strikes(m);
        if all >= 5 && on * 10 < all * 8 { bad.push(format!("only {on} of {all} heavy sounds fall on the beat or half way between two (`pulse::on_beat`)")); }
    }
    for spec in stands {
        let v = as_it_stands(m, spec, seeds, coarse);
        bad.extend(if stands.len() > 1 { v.into_iter().map(|b| format!("house {}, {}: {b}", spec.house, spec.long)).collect() } else { v });
    }
    bad
}
fn as_it_stands(m: &Make, spec: &Spec, seeds: &[u64], coarse: f32) -> Vec<String> {
    let rig = m.rig(spec);
    let mut bad = floating(&rig);
    if m.sort == crate::station::Sort::Head {
        for k in 0..8 {
            let (_, f, _) = moment(m, spec, &rig, None, &Figure::new(1.65), k as f32 * 3.7);
            let v = heads(m, &rig, &f, &[], "left alone");
            if !v.is_empty() { bad.extend(v); break; }
        }
    }
    if rig.triangles() > 60_000 { bad.push(format!("{} triangles are too many", rig.triangles())); }
    if rig.w > 2048 || rig.h > 2048 { bad.push(format!("its painting is {}x{}", rig.w, rig.h)); }
    for (o, name) in m.options.iter().map(|o| o.id).enumerate() {
        let one = [o as u64 % 4];
        for seed in if seeds.is_empty() { &one[..] } else { seeds }.iter().copied() {
            let fig = Figure { has: [WHOLE, WHOLE, 0b001111, 0b000011][seed as usize], ..Figure::new([1.65, 1.9, 1.6, 1.75][seed as usize]) };
            let j = Job { option: o as u8, seed, has: fig.has, tall: fig.build.tall, grade: 5 - seed as u8, awake: seed != 2, cruel: seed as f32 / 3.0, fight: seed as f32 / 3.0, much: 0.5, at: Vec3::new(0.6, 1.5, -2.0), things: about_them(seed), ..Default::default() };
<<<<<<< /tmp/claude-0/s/988394540130/scratchpad/mill/bench/next/check.rs
            bad.extend(through(m, &spec, &rig, &fig, &j, (coarse, false), name));
        }
    }
    bad
}
/// Everybody there might be: in both houses and in three ways of building it, large and small, with one arm or none, awake and asleep, in every temper; so many runs of every option (one after another they
/// differ in all of that). For whoever has written a machine and wants to know whether it is through with it.
pub fn everybody(m: &Make, runs: u64) -> Vec<String> {
    let mut bad = vec![];
    for (house, variant) in [(0u8, 0u8), (1, 1), (0, 2), (1, 0)] {
        let spec = Spec { long: 6.0, house, variant };
        let rig = m.rig(&spec);
        bad.extend(floating(&rig));
        for (o, name) in m.options.iter().map(|o| o.id).enumerate() {
            for n in (0..runs).map(|n| n * 4 + house as u64 * 2 + variant as u64 / 2) {
                let (fig, j) = somebody(o as u8, n);
                bad.extend(through(m, &spec, &rig, &fig, &j, (1.0, true), &format!("house {house}, variant {variant}, {name}")));
            }
        }
    }
    bad
}
/// One of a hundred people a machine may be given, by number.
pub fn somebody(option: u8, n: u64) -> (Figure, Job) {
    let mut d = crate::dice::Dice::new(crate::dice::mix(n.wrapping_mul(0x9E37) ^ (option as u64) << 32));
    let has = [WHOLE, WHOLE, WHOLE & !Part::ArmL.bit(), WHOLE & !Part::ArmR.bit(), WHOLE, WHOLE & !(Part::ArmL.bit() | Part::ArmR.bit()), WHOLE & !Part::LegR.bit(), 0b000011][(n % 8) as usize];
    let fig = Figure { has, ..Figure::new(d.range(1.42, 2.05)) };
    let j = Job {
        option,
        seed: n,
        has,
        tall: fig.build.tall,
        grade: 1 + d.below(5) as u8,
        awake: n % 5 != 4,
        cruel: d.f(),
        fight: d.f(),
        much: [0.5, 0.0, 9.0, 26.0][(n / 2 % 4) as usize],
        place: [0, 0, 3][(n % 3) as usize],
        temper: (n % 8) as u8,
        asked: [0, 0, 1, 2][(n / 3 % 4) as usize],
        at: Vec3::new(d.range(-1.2, 1.2), d.range(1.4, 1.8), d.range(-3.2, -2.0)),
        things: about_them(n % 4),
        ..Default::default()
    };
    (fig, j)
}
/// How it stands when whoever was in it has gone a moment ago ([`crate::station::Clocks::empty`]): what it does to pass the time it has not taken up again yet.
fn at_rest(m: &Make, spec: &Spec, rig: &Rig, t: f32) -> Frame {
    let mut p = rig.still();
    (p.now, p.rate) = (t, 1.0);
    let clocks = crate::station::Clocks { empty: 0.0, ..Default::default() };
    (m.habit)(rig, spec, &mut p, &Now { clock: t, run: t, rate: 1.0, eyes: Some(Vec3::new(1.5, 1.6, -5.0)), awake: 1.0, seed: 1, clocks, ..Default::default() });
    rig.solve(&p, &[])
}
/// One run of one machine with somebody in it, looked at from beginning to end. `closely`: every part it has, and not its arms alone; and whether it stands in the end as it does by itself.
fn through(m: &Make, spec: &Spec, rig: &Rig, fig: &Figure, j: &Job, (coarse, closely): (f32, bool), name: &str) -> Vec<String> {
    let mut bad = vec![];
    let seed = j.seed;
    let s = (m.score)(rig, spec, j);
    if !(0.5..=600.0).contains(&s.long) { bad.push(format!("{name}, {seed}: it takes {:.1} s", s.long)); }
    if s.cues.windows(2).any(|w| w[0].t > w[1].t) { bad.push(format!("{name}, {seed}: its cues are not in order (`done` was not said)")); }
    if m.sort == crate::station::Sort::Head && seed < 2 && m.options[j.option as usize].takes != crate::station::takes::NOTHING {
        for k in 0..6 {
            let t = s.long * (k as f32 + 0.5) / 6.0;
            let (_, f, who) = moment(m, spec, rig, Some(&s), fig, t);
            let v = heads(m, rig, &f, &who, &format!("{name}, {seed}, at {t:.2}"));
            if !v.is_empty() { bad.extend(v); break; }
        }
    }
    let mut last: Option<Frame> = None;
    let mut seen: Option<(Vec<glam::Affine3A>, Vec<Body>)> = None;
    // (what takes a minute is looked at half as often)
    let step = coarse * if s.long > 30.0 { 1.0 / 15.0 } else { 1.0 / 30.0 };
    let jump = 0.75 * step * 30.0;
    let mut said = 0;
    for i in 0..(s.long / step) as usize {
        let t = i as f32 * step;
        let (_, f, who) = moment(m, spec, rig, Some(&s), fig, t);
        if f.bones.iter().chain(&f.things).any(|x| !x.is_finite()) { bad.push(format!("{name}, {seed}: at {t:.2} something is nowhere")); break; }
        for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.06) {
            if said < 3 { let a = &rig.arms[k]; let foot = Vec3::from(f.bones[a.foot as usize].translation); let at = f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3); bad.push(format!("{name}, {seed}: at {t:.2} arm \"{}\" stays {:.0} cm short: its foot is at {foot:.2}, its tool got to {at:.2}, and it is {:.2} long without that", a.name, short * 100.0, a.l1 + a.l2)); said += 1; }
        }
        // whoever is held by a joint is held there, and not beside it
        if said < 6 && i % 5 == 0 {
            let mut p = rig.still();
            s.pose(&mut p, t);
            for (h, b) in s.held(rig, &p, &f, &who, t).iter().zip(&who) {
                for (jt, at, w) in &h.pins {
                    // (what they never had is not held; and what has come off them is not theirs any more, and hangs from whatever has it)
                    if !b.has(Part::of(*jt)) || s.cues.iter().any(|c| c.t <= t + 0.1 && matches!(c.what, What::Deed(Deed::Off(q, _)) if q == Part::of(*jt))) { continue; }
                    let off = b.pos(*jt).distance(*at);
                    if *w > 0.95 && off > 0.07 && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} their {jt:?} is {:.0} cm from where it is held", off * 100.0)); said += 1; }
=======
            let s = (m.score)(&rig, spec, &j);
            if !(0.5..=600.0).contains(&s.long) { bad.push(format!("{name}, {seed}: it takes {:.1} s", s.long)); }
            if s.cues.windows(2).any(|w| w[0].t > w[1].t) { bad.push(format!("{name}, {seed}: its cues are not in order (`done` was not said)")); }
            if m.sort == crate::station::Sort::Head && seed < 2 && m.options[o].takes != crate::station::takes::NOTHING {
                for k in 0..6 {
                    let t = s.long * (k as f32 + 0.5) / 6.0;
                    let (_, f, who) = moment(m, spec, &rig, Some(&s), &fig, t);
                    let v = heads(m, &rig, &f, &who, &format!("{name}, {seed}, at {t:.2}"));
                    if !v.is_empty() { bad.extend(v); break; }
                }
            }
            let mut last: Option<Frame> = None;
            // (what takes a minute is looked at half as often)
            let step = coarse * if s.long > 30.0 { 1.0 / 15.0 } else { 1.0 / 30.0 };
            let jump = 0.75 * step * 30.0;
            let mut said = 0;
            for i in 0..(s.long / step) as usize {
                let t = i as f32 * step;
                let (_, f, who) = moment(m, spec, &rig, Some(&s), &fig, t);
                if f.bones.iter().chain(&f.things).any(|x| !x.is_finite()) { bad.push(format!("{name}, {seed}: at {t:.2} something is nowhere")); break; }
                for (k, short) in f.short.iter().enumerate().filter(|(_, d)| **d > 0.06) {
                    if said < 3 { let a = &rig.arms[k]; let foot = Vec3::from(f.bones[a.foot as usize].translation); let at = f.bones[a.tool as usize].transform_point3(Vec3::NEG_Y * a.l3); bad.push(format!("{name}, {seed}: at {t:.2} arm \"{}\" stays {:.0} cm short: its foot is at {foot:.2}, its tool got to {at:.2}, and it is {:.2} long without that", a.name, short * 100.0, a.l1 + a.l2)); said += 1; }
                }
                // whoever is held by a joint is held there, and not beside it
                if said < 6 && i % 5 == 0 {
                    let mut p = rig.still();
                    s.pose(&mut p, t);
                    for (h, b) in s.held(&rig, &p, &f, &who, t).iter().zip(&who) {
                        for (jt, at, w) in &h.pins {
                            // (what they never had is not held; and what has come off them is not theirs any more, and hangs from whatever has it)
                            if !b.has(Part::of(*jt)) || s.cues.iter().any(|c| c.t <= t + 0.1 && matches!(c.what, What::Deed(Deed::Off(q, _)) if q == Part::of(*jt))) { continue; }
                            let off = b.pos(*jt).distance(*at);
                            if *w > 0.95 && off > 0.07 && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} their {jt:?} is {:.0} cm from where it is held", off * 100.0)); said += 1; }
                        }
                    }
>>>>>>> /tmp/claude-0/s/988394540130/scratchpad/copy/bench/rust/crates/bloom_mill/src/check.rs
                }
            }
        }
        if let Some(l) = &last {
            for (k, a) in rig.arms.iter().enumerate() {
                let far = (f.bones[a.tool as usize].translation - l.bones[a.tool as usize].translation).length();
                if far > jump && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} arm \"{}\" jumps {far:.1} m", rig.arms[k].name)); said += 1; }
            }
            for (k, (a, b)) in f.things.iter().zip(&l.things).enumerate() {
                let far = (a.translation - b.translation).length();
                if far > jump && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} thing {k} jumps {far:.1} m")); said += 1; }
            }
        }
        if let (Some(l), true) = (&seen, closely) {
            let there = |x: &glam::Affine3A| x.matrix3.x_axis.length() > 0.2;
            for (k, (a, b)) in f.bones.iter().zip(&l.0).enumerate() {
                let far = (a.translation - b.translation).length();
                if there(a) && there(b) && far > jump && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} \"{}\" jumps {far:.1} m", rig.bones[k].name)); said += 1; }
            }
            for (k, (a, b)) in who.iter().zip(&l.1).enumerate() {
                for q in [J::Head, J::Chest] {
                    let far = a.pos(q).distance(b.pos(q));
                    if a.has & b.has & Part::of(q).bit() != 0 && far > jump && said < 6 { bad.push(format!("{name}, {seed}: at {t:.2} the {q:?} of number {k} jumps {far:.1} m")); said += 1; }
                }
            }
        }
        if closely { seen = Some((f.bones.clone(), who)); }
        last = Some(f);
    }
    // (what goes over to what it does by itself within a blink ought not to have far to go)
    if closely {
        let t = s.long - 0.23;
        let (a, b) = (moment(m, spec, rig, Some(&s), fig, t).1, if m.sort == crate::station::Sort::Head { moment(m, spec, rig, None, fig, t).1 } else { at_rest(m, spec, rig, t) });
        for (k, (x, y)) in a.bones.iter().zip(&b.bones).enumerate() {
            let far = (x.translation - y.translation).length();
            if x.matrix3.x_axis.length() > 0.2 && y.matrix3.x_axis.length() > 0.2 && far > 0.16 && said < 9 { bad.push(format!("{name}, {seed}: in the end \"{}\" is {far:.2} m from where it stands by itself", rig.bones[k].name)); said += 1; }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use crate::station::{Spec, ALL};

    /// Whoever only asks where things are gets the same answer as whoever sees the machine.
    #[test]
    fn a_machine_has_the_same_bones_with_and_without_its_skin() {
        for m in ALL {
            for s in [Spec { long: 6.5, ..Default::default() }, Spec { long: 13.0, house: 1, variant: 1 }] {
                let (a, b) = (m.rig(&s), m.bones(&s));
                assert!(b.verts.is_empty(), "{}: something is skinned that ought not to be", m.id);
                assert_eq!(a.bones.len(), b.bones.len(), "{}", m.id);
                for (x, y) in a.bones.iter().zip(&b.bones) { assert!(x.name == y.name && x.on == y.on && x.rest.abs_diff_eq(y.rest, 1e-5), "{}: {} and {}", m.id, x.name, y.name); }
                assert_eq!((a.joins.len(), a.arms.len(), a.lamps.len()), (b.joins.len(), b.arms.len(), b.lamps.len()), "{}", m.id);
                for (x, y) in a.sockets.iter().zip(&b.sockets) { assert!(x.name == y.name && x.bone == y.bone && x.at.abs_diff_eq(y.at, 1e-5), "{}: {}", m.id, x.name); }
            }
        }
    }
    /// All of them, a few at a time.
    fn every(f: impl Fn(&crate::station::Make) -> Vec<String> + Sync) {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|sc| for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get().min(4)) { sc.spawn(|| while let Some(m) = ALL.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let v = f(m);
            bad.lock().unwrap().extend(v.into_iter().map(|b| format!("{}: {b}", m.id)));
        }); });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
    #[test]
    fn there_is_nothing_wrong_with_any_station() {
        every(super::quick);
    }
    /// Every option with four sorts of people, thirty times a second: some minutes (`mill check` does it for one).
    #[test]
    #[ignore]
    fn there_is_nothing_wrong_with_any_station_at_any_moment() {
        every(super::station);
    }
}
