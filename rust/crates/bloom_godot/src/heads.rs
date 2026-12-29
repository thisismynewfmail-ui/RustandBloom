//! Everything that runs on a head, as it moves: tills, lamps, racks, the post on the corner.
//!
//! What stands in the room is only its foot (`goods/heads.rs`), built into the ground like any furniture. The rest of it has been grown on to whoever is
//! in there, and is drawn here: a machine of the millwright's (`bloom_mill::station`, `mill.rs`), found by the piece of furniture it stands on, as
//! `quick.rs` finds a pendulum. Near by it is worked out every frame, farther off a few times a second, and beyond that there is only the foot; but
//! a lamp and a signal are to be seen from the other end of the street.
//!
//! What it is about is decided in the simulation (`life/doing.rs`): that comes with every word from there, and the same score is written from it here.
//! How whoever is in it feels comes with it as well. Everything else (since when somebody has been standing before it, or has been looking at
//! her; how long ago the one beside her was taken) is a matter of clocks, and they are kept here.
//!
//! A head that sits in one of these is where the machine has it just then, and nowhere else: `Heads::place`, which `cast.rs` asks. The simulation has
//! put her in, or taken her out, long before the last finger has shut, or opened.

use crate::cast::Cast;
use crate::conv;
use crate::mill::{Floor, Kind};
use crate::mill_air::{Air, Blocks, Step};
use crate::parts::Bit;
use crate::world::BloomWorld;
use bloom_core::droid::{book, Class, Limb, Lump, Seat};
use bloom_core::rng::{hash, Rng};
use bloom_core::body::skeleton::B;
use bloom_core::life::doing::{only_a_head, Doing, Seated};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::stage::You;
use bloom_core::world::berths;
use bloom_core::world::block::full_opaque;
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit;
use bloom_core::world::props::{p, Prop};
use bloom_mill::body::{Body, Mask, J, NJ};
use bloom_mill::heard::{Ear, Heard, Hums, Sight};
use bloom_mill::rig::Rig;
use bloom_mill::score::{Score, What};
use bloom_mill::station::throat;
use bloom_mill::station::{self, Clocks, Make, Mind, Now, Spec};
use glam::{Affine3A, Mat3, Quat, Vec3};
use godot::classes::Node3D;
use godot::prelude::*;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// Every frame, up to here; so many times a second, up to there. (What is looked at from down the street keeps its last pose beyond `STILL`.)
const NEAR: f32 = 12.0;
const HABIT: f32 = 40.0;
const FAR: f32 = 110.0;
const STILL: f32 = 45.0;
/// Whoever comes so near is somebody who has come.
const COMES: f32 = 3.0;
/// The numbers they go by on the sheet they share with everything else that is drawn from it.
const MINE: u64 = 1 << 40;
/// Seconds in which it finds its way from where it was into something new.
const TURNS: f32 = 0.35;

struct Running {
    doing: Doing,
    score: Score,
    /// seconds into it, as it is seen: this runs between one word from the simulation and the next, and keeps to what they say
    t: f32,
    heard: f32,
}
struct One {
    prop: u32,
    kind: u16,
    make: &'static Make,
    spec: Spec,
    /// where its foot is, and what it stands in
    at: Affine3A,
    pos: Vec3,
    fill: f32,
    wanted: bool,
    rig: Option<Arc<Rig>>,
    /// which of its bones carries which place, and where the end of the neck is on it
    necks: Vec<(u16, Affine3A)>,
    heads: [Option<Seated>; 6],
    clocks: Clocks,
    /// and each of its places by itself: since when eyes have rested on that face, and since when somebody has been in it, or nobody (0: longer ago than anybody remembers)
    stares: [f32; 6],
    sits: [f32; 6],
    running: Option<Running>,
    state: f32,
    /// how it stood when it was last worked out, and when it last turned to something else; and how long ago that was
    bones: Vec<Affine3A>,
    was: Vec<Affine3A>,
    since: f32,
    /// where every head is, in the world, and what is done to its face; and where whoever has only just come into it came from
    seats: [Option<(Id, Affine3A, Mask)>; 6],
    came: Option<(Id, Affine3A, f32)>,
    owed: f32,
    beat: u32,
    /// has it been looked into, who is in it?
    met: bool,
    /// those who lie there with it and are nobody any more: what they are, which bone each lies on, and what one sees of them; and are they all there to be seen?
    dealt: Vec<Lump>,
    lies: Vec<(u16, Affine3A)>,
    shells: Vec<Bit>,
    real: bool,
    light: Vector4,
    /// its own lamps as they burnt last: where, what colour, how far they are seen by
    burns: Vec<(Vec3, [f32; 3], f32)>,
    /// somebody listens to it; and what went on when they did last
    ear: Ear,
    hums: Vec<Hums>,
}

#[derive(Default)]
pub struct Heads {
    pub floor: Floor,
    all: FxHashMap<u32, One>,
    doing: Vec<Doing>,
    seated: Vec<Seated>,
    states: FxHashMap<u32, f32>,
    look: f32,
    clock: f32,
    turn: usize,
    /// what has been heard of them since somebody last asked (`mill_heard` in `ask.rs`), and what goes on
    pub heard: Vec<Heard>,
    pub hums: Vec<Hums>,
    /// what will be heard in the next few seconds, for whoever has to make that first
    pub soon: Vec<&'static str>,
    /// whom one looks at, and what sits for the small window
    pub sitter: Id,
}

impl Heads {
    /// The latest word from the simulation: what is being done, who is in which of them, and how they stand.
    pub fn hear(&mut self, doing: Vec<Doing>, seated: Vec<Seated>, states: Vec<(u32, f32)>) {
        (self.doing, self.seated) = (doing, seated);
        self.states = states.into_iter().collect();
    }
    /// How many are drawn, for the overlay.
    pub fn count(&self) -> usize {
        self.all.len()
    }
    /// Where somebody's head is who sits in one of them, or is just being put in, or taken out: the end of the neck, in the world; what is done to their
    /// face; and does it hold still?
    pub fn place(&self, id: Id) -> Option<(Affine3A, Mask, bool)> {
        self.all.values().find_map(|o| o.seats.iter().flatten().find(|s| s.0 == id).map(|s| (s.1, s.2, o.running.is_none() && o.since > TURNS)))
    }
    /// All of them.
    pub fn places(&self) -> FxHashMap<Id, (Affine3A, Mask, bool)> {
        self.all.values().flat_map(|o| { let still = o.running.is_none() && o.since > TURNS; o.seats.iter().flatten().map(move |s| (s.0, (s.1, s.2, still))) }).collect()
    }
    /// The same, for whoever knows only which thing it is.
    pub fn socket(&self, prop: u32, place: u8) -> Option<Affine3A> {
        self.all.get(&prop)?.seats.get(place as usize)?.as_ref().map(|s| s.1)
    }

    /// Once a frame, before people are drawn: they are drawn where this has them.
    #[allow(clippy::too_many_arguments)]
    pub fn show(&mut self, dt: f32, cam: Vec3, facing: Vec3, you: &You, night: f32, rain: f32, cast: &Cast, parent: &mut Gd<Node3D>, store: &Store, air: &mut Air) {
        self.clock += dt;
        self.floor.frame();
        self.look -= dt;
        if self.look <= 0.0 {
            self.look = 0.3;
            self.survey(cam, store);
        }
        // ---- set up whatever has been finished meanwhile
        let mut r = Reader::new(store);
        for o in self.all.values_mut().filter(|o| o.rig.is_none()) {
            let key = MINE | o.prop as u64;
            if self.floor.put(key, Kind::of(o.make.id, &o.spec), o.at, parent, false) {
                let Some(rig) = self.floor.rig(key) else { continue };
                o.necks = (0..6).map_while(|i| rig.sockets.iter().find(|s| s.name == format!("neck.{i}")).map(|s| (s.bone, Affine3A::from_translation(s.at)))).collect();
                if o.kind == p::HEAD_HEAP {
                    o.lies = (0..9).map_while(|i| rig.sockets.iter().find(|s| s.name == format!("shell.{i}")).map(|s| (s.bone, Affine3A::from_translation(s.at)))).collect();
                    o.dealt = nobody(o.prop, o.lies.len());
                }
                o.rig = Some(rig);
                self.floor.light(key, &mut |q| round_it(&mut r, q));
            }
        }
        // ---- the light round one of them after another is looked at again
        let mut keys: Vec<u32> = self.all.values().filter(|o| o.rig.is_some()).map(|o| o.prop).collect();
        keys.sort_unstable();
        if !keys.is_empty() {
            self.turn = (self.turn + 1) % keys.len();
            // (whichever is near is looked at more often than its turn comes)
            let near = keys.iter().copied().min_by(|a, b| (self.all[a].pos - cam).length().total_cmp(&(self.all[b].pos - cam).length()));
            for k in [Some(keys[self.turn]), near.filter(|_| self.turn % 8 == 0)].into_iter().flatten() {
                self.floor.light(MINE | k as u64, &mut |q| round_it(&mut r, q));
            }
        }
        // ---- who is where, and what is being done
        for o in self.all.values_mut() {
            o.takes_in(dt, &self.seated, &self.doing, cast);
            let to = if o.dealt.is_empty() { self.states.get(&o.prop).copied().unwrap_or(o.fill.clamp(0.0, 1.0)) } else { o.real as u8 as f32 };
            // (a shop is shut, or somebody sits down to work: what one could see jump goes over into it, within the second)
            o.state = if matches!(o.make.id, "till" | "terminal") { o.state + (to - o.state).clamp(-1.2 * dt, 1.2 * dt) } else { to };
        }
        self.keep_the_clocks(dt, cam, facing, you, cast);
        for o in self.all.values_mut() {
            let Some(rig) = o.rig.clone() else { continue };
            let d = o.pos - cam;
            let dist = d.length();
            let street = matches!(o.kind, p::HEAD_LAMP | p::HEAD_SIGNAL);
            let behind = dist > 6.0 && d.dot(facing) < -1.0;
            let (busy, sits) = (o.running.is_some() || o.since < TURNS + 0.1, o.seats.iter().flatten().any(|s| s.0 == self.sitter));
            // (it goes on being heard, and whoever is in it goes on being where it is, behind one's back as well: only not so smoothly)
            let every = if sits || dist < NEAR && !behind { 1 } else if busy && dist < STILL { if behind { 4 } else if dist < 24.0 { 1 } else { 3 } } else if dist < HABIT { if behind { 24 } else { 6 } } else if street { 40 } else { 60 };
            o.owed += dt;
            o.beat = o.beat.wrapping_add(1);
            if o.beat % every != 0 && !o.bones.is_empty() {
                // (it stands as it stood; but its lamps burn in every picture)
                if dist < STILL {
                    for (i, l) in o.burns.iter().enumerate() { air.lamp((MINE | o.prop as u64) ^ (i as u64) << 48, l.0, l.1, l.2) }
                }
                continue;
            }
            let step = std::mem::take(&mut o.owed);
            o.works(&rig, step, self.clock, night, rain, you, cast, dist, &mut self.floor, &mut self.heard, &mut |s| air.machine(s, &mut Blocks(Reader::new(store))));
            if let Some(n) = self.floor.node(MINE | o.prop as u64) {
                conv::layers(n, if sits { 1 | 8 } else { 1 });
            }
            if !o.dealt.is_empty() { o.lays_them_out(dist, parent, store) }
        }
        // (the sheet goes to the card when everybody has written on it: `BloomWorld::show_life`)
        // ---- and what is heard of all of them. (It goes on until it is said to have stopped: whichever has not been worked out in this picture goes on as it did in the last)
        self.hums.clear();
        for o in self.all.values_mut() {
            self.hums.extend(&o.hums);
            for n in o.ear.soon.drain(..) { if !self.soon.contains(&n) { self.soon.push(n) } }
        }
        if self.heard.len() > 64 {
            let n = self.heard.len() - 64;
            self.heard.drain(..n);
        }
        self.soon.truncate(64);
    }

    /// Which of them are near enough, and has any been carried off, or put down?
    fn survey(&mut self, cam: Vec3, store: &Store) {
        self.all.values_mut().for_each(|o| o.wanted = false);
        for cx in ((cam.x - FAR) as i32) >> 5..=((cam.x + FAR) as i32) >> 5 {
            for cz in ((cam.z - FAR) as i32) >> 5..=((cam.z + FAR) as i32) >> 5 {
                let Some(c) = store.col(cx, cz) else { continue };
                let Some(c) = c.try_read() else {
                    // (somebody is digging there. What stood there a moment ago stands there still)
                    self.all.values_mut().filter(|o| (o.pos.x as i32) >> 5 == cx && (o.pos.z as i32) >> 5 == cz).for_each(|o| o.wanted = true);
                    continue;
                };
                for q in c.props.iter() {
                    let Some(make) = berths::make_of(q.kind) else { continue };
                    let until = if matches!(q.kind, p::HEAD_LAMP | p::HEAD_SIGNAL) { FAR } else { HABIT };
                    // (and it does not come and go on the line)
                    let until = until + if self.all.contains_key(&q.id) { 3.0 } else { 0.0 };
                    if (Vec3::from(q.pos) - cam).length() > until {
                        continue;
                    }
                    self.stands(q, make);
                }
            }
        }
        self.all.retain(|_, o| o.wanted);
        let all = &self.all;
        self.floor.keep(|k| k & MINE == 0 || all.contains_key(&(k as u32)));
    }
    fn stands(&mut self, q: &Prop, make: &'static str) {
        let at = Affine3A::from_rotation_translation(Quat::from_rotation_y(q.yaw), q.pos.into());
        if let Some(o) = self.all.get_mut(&q.id).filter(|o| o.kind == q.kind && o.at == at) {
            (o.wanted, o.fill) = (true, q.fill);
            return;
        }
        // (nobody has built one yet: then there is the foot of it, and whoever is in it sits on that)
        let Some(make) = station::by_id(make) else { return };
        let spec = berths::spec_of(q);
        self.all.insert(q.id, One {
            prop: q.id, kind: q.kind, make, spec, at, pos: q.pos.into(), fill: q.fill, wanted: true, rig: None, necks: vec![], heads: [None; 6], clocks: Clocks::default(), stares: [-999.0; 6], sits: [0.0; 6], running: None, state: 0.0, bones: vec![], was: vec![], since: 9.0,
            seats: Default::default(), came: None, owed: 0.0, beat: q.id % 60, met: false, dealt: vec![], lies: vec![], shells: vec![], real: false, light: Vector4::ZERO, burns: vec![], ear: Ear::default(), hums: vec![],
        });
    }

    /// Since when has somebody been standing there, or looking at her; and has one of them been taken who was next to another?
    fn keep_the_clocks(&mut self, dt: f32, cam: Vec3, facing: Vec3, you: &You, cast: &Cast) {
        let taken: Vec<(Vec3, u32)> = self.all.values().filter(|o| o.running.as_ref().is_some_and(|r| matches!(r.doing.what, "out" | "torn" | "sold" | "thief") && r.t < 0.4)).map(|o| (o.pos, o.prop)).collect();
        for o in self.all.values_mut() {
            if (o.pos - cam).length() > HABIT {
                continue;
            }
            let mid = o.seats.iter().flatten().next().map_or(o.pos + Vec3::Y * 1.2, |s| Vec3::from(s.1.translation) + Vec3::Y * 0.2);
            let foot = Vec3::new(mid.x, o.pos.y, mid.z);
            let far = if o.clocks.near >= 0.0 { COMES + 0.5 } else { COMES };
            let near = you.here && (you.pos - foot).length() < far || cast.near(foot, far).any(|v| (v.0.y - foot.y).abs() < 2.2);
            // (one's own eyes, and everybody else's)
            let rests = |s: &(Id, Affine3A, Mask)| {
                let face = s.1.transform_point3(Vec3::new(0.0, 0.2, -0.18));
                let d = face - cam;
                d.length() < 7.0 && d.normalize_or(Vec3::X).dot(facing.normalize_or(Vec3::NEG_Z)) > 1.0 - 0.012 - 0.02 / d.length().max(1.0) || cast.looked_at(face, 5.0, s.0)
            };
            let stared = o.seats.iter().flatten().any(rests);
            let each: [bool; 6] = std::array::from_fn(|i| o.seats[i].as_ref().is_some_and(rests));
            let lost = taken.iter().any(|t| (t.0 - o.pos).length() < 8.0);
            let tick = |c: &mut f32, on: bool| *c = if on { if *c < 0.0 { 0.0 } else { *c + dt } } else if *c >= 0.0 { -dt } else { *c - dt };
            tick(&mut o.clocks.near, near);
            tick(&mut o.clocks.stare, stared);
            let there = o.clocks.near.max(o.clocks.stare);
            if there >= 0.0 { o.clocks.stood = there; }
            for (c, on) in o.stares.iter_mut().zip(each) { tick(c, on) }
            tick(&mut o.clocks.empty, o.heads.iter().all(|h| h.is_none()));
            if lost { o.clocks.lost = 0.0 } else if o.clocks.lost >= 0.0 { o.clocks.lost += dt; if o.clocks.lost > 600.0 { o.clocks.lost = -1.0 } }
        }
    }
}

impl One {
    /// Who is in it by now, and is it about something else?
    fn takes_in(&mut self, dt: f32, seated: &[Seated], doing: &[Doing], cast: &Cast) {
        let mut now: [Option<Seated>; 6] = [None; 6];
        for s in seated.iter().filter(|s| s.prop == self.prop && s.place < 6) {
            now[s.place as usize] = Some(*s);
        }
        for i in 0..6 {
            if self.met && self.heads[i].map(|h| h.id) != now[i].map(|h| h.id) { self.sits[i] = 1e-3 } else if self.sits[i] > 0.0 { self.sits[i] += dt }
        }
        self.heads = now;
        if !std::mem::replace(&mut self.met, true) && now.iter().all(|h| h.is_none()) {
            // (it has been empty for as long as anybody remembers, and does not start looking for whoever was in it because somebody comes round the corner)
            self.clocks.empty = 99_999.0;
        }
        let word = doing.iter().find(|d| d.prop == self.prop);
        self.since += dt;
        if let Some(r) = &mut self.running {
            r.t += dt * r.doing.rate;
        }
        match (word, &mut self.running) {
            (Some(d), Some(r)) if d.turn == r.doing.turn => {
                // (the word comes twenty times a second, and not to the beat: it is kept to, and not jumped to)
                let off = d.t - r.t;
                r.t += if off.abs() > 0.4 { off } else { off * (dt * 3.0).min(1.0) };
                r.doing.t = d.t;
            }
            (Some(d), _) => {
                let Some(rig) = &self.rig else { return };
                let Some(score) = d.score(self.make, rig) else { return };
                self.turns_to_something_else();
                // (out of somebody's hands, that is. Whoever has been put there in the books does not come flying from the other end of the town)
                let near = |n: &Affine3A| (Vec3::from(n.translation) - self.pos).length() < 4.5;
                self.came = (d.what == "in").then(|| cast.neck(d.head).filter(near).map(|n| (d.head, n, 0.0))).flatten();
                self.running = Some(Running { doing: *d, score, t: d.t, heard: if d.t < 0.3 { -1.0 } else { d.t } });
            }
            (None, Some(r)) if r.t >= r.score.long || r.t > 0.3 => {
                self.turns_to_something_else();
                self.running = None;
            }
            _ => {}
        }
    }
    /// From here on it does something else, and gets there from where it is.
    fn turns_to_something_else(&mut self) {
        (self.was, self.since) = (self.bones.clone(), 0.0);
    }

    /// Work it out: what it does by itself, over that what it is about, and with it everybody who has to do with it.
    #[allow(clippy::too_many_arguments)]
    fn works(&mut self, rig: &Arc<Rig>, dt: f32, clock: f32, night: f32, rain: f32, you: &You, cast: &Cast, dist: f32, floor: &mut Floor, heard: &mut Vec<Heard>, air: &mut dyn FnMut(&Step)) {
        let back = self.at.inverse();
        let mut now = Now {
            clock, run: clock, rate: 1.0,
            t: self.running.as_ref().map(|r| r.t),
            eyes: nearest_eyes(self.pos, you, cast).map(|e| back.transform_point3(e)),
            mood: self.heads.iter().flatten().next().map_or(0.0, |h| (h.mind.glad - 0.6 * h.mind.fear - h.mind.pain).clamp(-1.0, 1.0)),
            awake: self.heads.iter().flatten().any(|h| h.mind.awake()) as u8 as f32,
            lean: [0.0; 2],
            seed: self.prop,
            heads: Default::default(),
            clocks: Clocks { night, rain, ..self.clocks },
            state: self.state,
            beat: 0.0, ..Default::default()
        };
        for (m, h) in now.heads.iter_mut().zip(&self.heads) {
            if let Some(h) = h {
                *m = Mind { gaze: cast.gaze(h.id).map(|g| back.transform_point3(g)), ..h.mind };
            }
        }
        for (i, m) in now.heads.iter_mut().enumerate() { (m.stare, m.since) = (self.stares[i], self.sits[i]) }
        let run = self.running.as_ref();
        if let Some(r) = run {
            throat::meanwhile(&mut now, self.make, &r.score, &r.doing.job);
        }
        let mut pose = rig.still();
        (pose.now, pose.rate) = (clock, 1.0);
        (self.make.habit)(rig, &self.spec, &mut pose, &now);
        if let Some(r) = run {
            r.score.pose(&mut pose, r.t);
        }
        // ---- the bodies it is handed: the heads by place, and then whoever uses it
        let sizes: Vec<Vec3> = (0..self.necks.len()).map(|i| self.heads[i].map(|h| h.mind.size).or_else(|| run.filter(|r| r.doing.place as usize == i).map(|r| r.doing.job.mind.size)).filter(|s| s.x > 0.05).unwrap_or(berths::HEAD)).collect();
        let mut who: Vec<Body> = self.necks.iter().zip(&sizes).enumerate().map(|(i, ((b, at), size))| {
            let seat = self.seats[i].as_ref().map(|s| back * s.1).unwrap_or_else(|| self.bones.get(*b as usize).copied().unwrap_or_else(|| rig.solve(&rig.still(), &[]).bones[*b as usize]) * *at);
            only_a_head(&seat, *size)
        }).collect();
        if let Some(by) = run.map(|r| r.doing.by) {
            // (if there is nobody, or nobody one could see, it goes by where somebody would stand)
            let b = if by == 0 { None } else { body_of(by, you, cast) };
            who.push(b.map_or_else(|| Body::default().moved(Affine3A::from_rotation_translation(Quat::from_rotation_y(std::f32::consts::PI), Vec3::new(0.0, 0.0, -1.1))), |b| b.moved(back)));
        }
        let mut f = rig.solve(&pose, &who);
        let mut held = vec![];
        for _ in 0..if run.is_some() && dist < 24.0 { 2 } else { 1 } {
            held = run.map(|r| r.score.held(rig, &pose, &f, &who, r.t)).unwrap_or_default();
            for (i, (b, at)) in self.necks.iter().enumerate() {
                let seat = held.get(i).filter(|h| h.neck).map_or(f.bones[*b as usize] * *at, |h| h.seat);
                who[i] = only_a_head(&seat, sizes[i]);
            }
            if run.is_some() { f = rig.solve(&pose, &who) }
        }
        // ---- out of whatever it was about before into this, without a jerk
        let k = if self.since < TURNS && self.was.len() == f.bones.len() { let x = self.since / TURNS; x * x * (3.0 - 2.0 * x) } else { 1.0 };
        if k < 1.0 {
            for (b, w) in f.bones.iter_mut().zip(&self.was) { *b = between(w, b, k) }
        }
        // ---- and where that has everybody's heads
        // (whoever has been paid for is in somebody's hands in the books; here it is punched first, and then they are let go of)
        let gone = run.filter(|r| r.doing.what == "sold" || matches!(r.doing.what, "out" | "torn" | "thief") && r.t < r.score.carried_until(r.doing.place as usize).max(served(&r.score, r.doing.long))).map(|r| (r.doing.place as usize, r.doing.head));
        for i in 0..self.necks.len() {
            let id = self.heads[i].map(|h| h.id).or_else(|| gone.filter(|g| g.0 == i && g.1 != 0).map(|g| g.1));
            let Some(id) = id else { self.seats[i] = None; continue };
            let (b, at) = self.necks[i];
            let h = held.get(i).filter(|h| h.neck);
            let mut seat = self.at * h.map_or(f.bones[b as usize] * at, |h| h.seat);
            if let Some((_, from, t)) = self.came.as_mut().filter(|c| c.0 == id) {
                // (out of the hands it was in: from where one last saw it)
                *t += dt.max(0.0);
                let x = (*t / TURNS).min(1.0);
                seat = between(from, &seat, x * x * (3.0 - 2.0 * x));
            } else if let (true, Some(w)) = (k < 1.0, &self.seats[i]) {
                if w.0 == id { seat = between(&w.1, &seat, (k * 1.2).min(1.0)) }
            }
            // (what it does to a face by itself, and over that whatever is being done to it just now)
            let mut mask = laid_on(throat::face(self.make.id, &self.spec, &now, i), h.map(|h| h.mask).unwrap_or_default());
            mask.gaze = mask.gaze.or(h.and_then(|h| h.sees)).map(|g| self.at.transform_point3(g));
            self.seats[i] = Some((id, seat, mask));
        }
        if self.came.as_ref().is_some_and(|c| c.2 > TURNS) { self.came = None }
        floor.pose(MINE | self.prop as u64, &pose, &f);
        // ---- what flies off it, and what it lights up
        if dist < STILL {
            let (from, to) = self.running.as_ref().map_or((0.0, 0.0), |r| (r.heard.max(r.t - dt.max(0.001) * 2.0).max(0.0), r.t));
            self.burns.clear();
            self.burns.extend(rig.lamps.iter().zip(&pose.lamp).map(|(l, k)| ((self.at * f.bones[l.bone as usize]).transform_point3(l.at), l.rgb.map(|c| c * k.max(0.0)), l.reach)));
            air(&Step { key: MINE | self.prop as u64, rig, pose: &pose, frame: &f, who: &who, score: self.running.as_ref().map(|r| &r.score), from, to, run: clock, at: self.at });
        }
        // ---- what one hears of it
        self.hums.clear();
        let (from, to) = self.running.as_ref().map_or((0.0, 0.0), |r| (r.heard, r.t));
        if dist < 30.0 {
            let m = Sight { id: self.make.id, rig, score: self.running.as_ref().map(|r| &r.score), pose: &pose, frame: &f, who: &who, at: &self.at };
            self.ear.listen(&m, from, to, dt, 1.0, (self.prop as u64) << 8, heard, &mut self.hums);
        }
        if let Some(r) = &mut self.running { r.heard = r.t.max(r.heard) }
        self.bones = f.bones;
    }
}

/// Heads that lie on a heap with nobody in them, out of the number that the heap goes by: whoever they were, whatever became of them.
fn nobody(prop: u32, n: usize) -> Vec<Lump> {
    let mut r = Rng::new(hash(prop as u64, &[0x4EAD]));
    (0..n).map(|_| {
        let c = Class::ALL[r.weighted(&[0.34, 0.24, 0.20, 0.14, 0.08])];
        let mut l = Limb { grade: r.below(3) as u8, wear: r.below(90) as u8, holes: r.below(4) as u8, ..Limb::new(c, r.below(book::models(c).len().max(1)) as u8, Seat::Head, r.next_u64() as u32) };
        for s in &mut l.soil { *s = r.range(20.0, 190.0) as u8 }
        Lump::from(l)
    }).collect()
}
impl One {
    /// They lie where the machine has them, and shift when it does. Until all of them have been made there are the castings that it has there itself.
    fn lays_them_out(&mut self, dist: f32, parent: &mut Gd<Node3D>, store: &Store) {
        if dist > 26.0 || self.dealt.iter().filter(|l| crate::parts::look(l).is_none()).count() > 0 {
            self.shells.clear();
            self.real = false;
            return;
        }
        if self.shells.is_empty() || self.beat % 32 == 0 {
            let c = (self.pos + Vec3::Y * 0.7).floor().as_ivec3();
            let l = store.light(c.x, c.y, c.z);
            let level = |s: u32| (l >> s & 15) as f32 / 15.0;
            self.light = Vector4::new(level(8), level(4), level(0), level(12));
        }
        self.shells.resize_with(self.dealt.len(), Bit::default);
        let mut all = true;
        for ((bit, what), (b, at)) in self.shells.iter_mut().zip(&self.dealt).zip(&self.lies) {
            let at = self.at * self.bones[*b as usize] * *at;
            // (the middle of it is where its own nought is, and it lies by the end of its neck)
            all &= bit.show(parent, Some(what), &|lo, _| at * Affine3A::from_translation(Vec3::Y * -lo.y), Vector2::new(1.0, 0.0), 1);
            bit.cell(self.light);
        }
        self.real = all;
    }
}

/// One hand on a face, and another over it: whatever the second has hold of is the second's.
fn laid_on(a: Mask, b: Mask) -> Mask {
    Mask { lid: [b.lid[0].or(a.lid[0]), b.lid[1].or(a.lid[1])], smile: b.smile.or(a.smile), power: b.power.or(a.power), gaze: b.gaze.or(a.gaze), show: b.show.or(a.show), lips: b.lips.or(a.lips), like: b.like.or(a.like), through: b.through.or(a.through) }
}

/// What light there is at a place near one of them; and none that counts, inside a wall.
pub(crate) fn round_it(r: &mut Reader, q: Vec3) -> [f32; 4] {
    let c = q.floor().as_ivec3();
    if full_opaque(r.get(c.x, c.y, c.z)) { [0.0, 0.0, 0.0, -1.0] } else { lit::light(r, q) }
}

/// The second at which whoever is being taken out is free.
fn served(s: &Score, long: f32) -> f32 {
    s.cues.iter().find(|c| matches!(c.what, What::Deed(bloom_mill::score::Deed::Serve(_)))).map_or(long * 0.85, |c| c.t)
}

fn between(a: &Affine3A, b: &Affine3A, k: f32) -> Affine3A {
    let ((sa, qa, ta), (sb, qb, tb)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_scale_rotation_translation(sa.lerp(sb, k), qa.slerp(qb, k), ta.lerp(tb, k))
}

/// Whoever uses it, in the world: the player as far as one knows where they are (they have an eye, and hands before it), and everybody else as they stand.
fn body_of(id: Id, you: &You, cast: &Cast) -> Option<Body> {
    if id == PLAYER {
        if !you.here { return None }
        let (yaw, tall) = (you.yaw, you.tall.max(1.2));
        let q = Quat::from_rotation_y(yaw);
        let at = |x: f32, down: f32, z: f32| Affine3A::from_rotation_translation(q, you.eye + q * Vec3::new(x, -down, z));
        let mut b = Body { at: [at(0.0, 0.45, 0.05); NJ], has: 63, tall };
        let mut set = |j: J, x: f32, down: f32, z: f32| b.at[j as usize] = at(x, down, z);
        for (j, x, down, z) in [(J::Seat, 0.0, 0.85, 0.05), (J::Neck, 0.0, 0.25, 0.04), (J::Head, 0.0, 0.0, 0.08), (J::Face, 0.0, 0.0, -0.08)] { set(j, x, down, z) }
        for (s, sh, el, wr, ha) in [(-1.0, J::ShoulderL, J::ElbowL, J::WristL, J::HandL), (1.0, J::ShoulderR, J::ElbowR, J::WristR, J::HandR)] {
            set(sh, s * 0.19, 0.32, 0.02);
            set(el, s * 0.24, 0.56, -0.05);
            set(wr, s * 0.17, 0.50, -0.30);
            set(ha, s * 0.15, 0.49, -0.37);
        }
        // (the right one is where they have it, if it is stretched out)
        if (0.15..0.9).contains(&(you.hand - you.eye).length()) {
            for (j, back) in [(J::HandR, 0.0), (J::WristR, 0.08)] { b.at[j as usize] = Affine3A::from_rotation_translation(q, you.hand + q * Vec3::Z * back) }
        }
        return Some(b);
    }
    let bone = |b: B| cast.bone(id, b);
    let p = |b: B| bone(b).map(|x| Vec3::from(x.translation));
    let (chest, neck, head, pelvis) = (p(B::Chest)?, p(B::Neck)?, p(B::Head)?, p(B::Pelvis)?);
    let q = Quat::from_rotation_y(cast.yaw(id)?);
    let back = q * Vec3::Z;
    // (y up along the limb, z behind them)
    let along = |a: Vec3, b: Vec3| { let y = (a - b).normalize_or(Vec3::Y); let z = (back - y * back.dot(y)).normalize_or(Vec3::Z); Mat3::from_cols(y.cross(z), y, z) };
    let up = Mat3::from_quat(q);
    let tall = cast.at(id).map_or(1.7, |a| a.1);
    let mut b = Body { at: [Affine3A::from_mat3_translation(up, chest); NJ], has: 63, tall };
    let mut set = |j: J, m: Mat3, at: Vec3| b.at[j as usize] = Affine3A::from_mat3_translation(m, at);
    set(J::Seat, up, pelvis);
    set(J::Neck, up, neck);
    set(J::Head, up, head + Vec3::Y * 0.2);
    set(J::Face, up, cast.face(id).unwrap_or(head) - back * 0.17);
    for (sh, el, wr, ha, bs) in [(J::ShoulderL, J::ElbowL, J::WristL, J::HandL, [B::UArmL, B::FArmL, B::HandL, B::FingL]), (J::ShoulderR, J::ElbowR, J::WristR, J::HandR, [B::UArmR, B::FArmR, B::HandR, B::FingR])] {
        let (Some(s), Some(e), Some(w), Some(h)) = (p(bs[0]), p(bs[1]), p(bs[2]), p(bs[3])) else { continue };
        set(sh, along(s, e), s);
        set(el, along(e, w), e);
        set(wr, along(e, w), w);
        set(ha, along(e, w), w.lerp(h, 0.7));
    }
    for (hi, kn, an, bs) in [(J::HipL, J::KneeL, J::AnkleL, [B::ThighL, B::ShinL, B::FootL]), (J::HipR, J::KneeR, J::AnkleR, [B::ThighR, B::ShinR, B::FootR])] {
        let (Some(h), Some(k), Some(a)) = (p(bs[0]), p(bs[1]), p(bs[2])) else { continue };
        set(hi, along(h, k), h);
        set(kn, along(k, a), k);
        set(an, along(k, a), a);
    }
    Some(b)
}
/// Whoever is nearest has their eyes there.
pub(crate) fn nearest_eyes(at: Vec3, you: &You, cast: &Cast) -> Option<Vec3> {
    let mine = you.here.then(|| ((you.pos - at).length(), you.eye));
    let theirs = cast.near(at, 7.0).filter(|v| cast.is_up(v.1)).map(|v| ((v.0 - at).length(), v.1)).min_by(|a, b| a.0.total_cmp(&b.0)).and_then(|v| cast.face(v.1).map(|f| (v.0, f)));
    match (mine, theirs) { (Some(a), Some(b)) => Some(if a.0 <= b.0 { a.1 } else { b.1 }), (a, b) => a.or(b).map(|v| v.1) }.filter(|e| (*e - at).length() < 14.0)
}
/// For whoever draws a box round it all.
impl Heads {
    pub fn standing(&self) -> usize {
        self.floor.standing()
    }
    /// How many seconds the nearest that is about something has been about it.
    pub fn how_far(&self, at: Vec3) -> f32 {
        self.all.values().filter_map(|o| o.running.as_ref().map(|r| ((o.pos - at).length(), r.t))).min_by(|a, b| a.0.total_cmp(&b.0)).map_or(-1.0, |v| v.1)
    }
    /// Every one that is near enough to be drawn, the nearest first: which thing it stands on and where, who is in it and where their neck is, and where it ought to be; what it is about, for whom,
    /// how far it has got with that, how long it takes, and at which second it has done it.
    pub fn each(&self, at: Vec3) -> VarArray {
        let mut v: Vec<&One> = self.all.values().collect();
        v.sort_by(|a, b| (a.pos - at).length().total_cmp(&(b.pos - at).length()));
        v.into_iter().map(|o| {
            let who: VarArray = o.heads.iter().enumerate().filter_map(|(i, h)| {
                let h = (*h)?;
                let ought = Vec3::from((o.at * berths::seat_at(o.kind, i as u8)).translation);
                let is = o.seats[i].as_ref().filter(|s| s.0 == h.id).map_or(Vec3::ZERO, |s| s.1.translation.into());
                Some(vdict! { "id" => h.id as i64, "place" => i as i64, "is" => conv::v3(is), "ought" => conv::v3(ought), "on" => h.mind.on, "tag" => h.mind.tag }.to_variant())
            }).collect();
            let mut d = vdict! { "prop" => o.prop as i64, "make" => o.make.id, "at" => conv::v3(o.pos), "yaw" => o.at.to_scale_rotation_translation().1.to_euler(glam::EulerRot::YXZ).0, "dist" => (o.pos - at).length(), "ready" => o.rig.is_some(), "places" => berths::sockets(o.kind) as i64, "state" => o.state, "who" => &who, "what" => "" };
            if let Some(r) = &o.running {
                let served = r.score.cues.iter().find(|c| matches!(c.what, What::Deed(bloom_mill::score::Deed::Serve(0)))).map_or(-1.0, |c| c.t);
                // (`t` by the clock of whoever goes through it, and `shown` by that of the picture, which is kept to it)
                for (k, x) in [("t", r.doing.t), ("shown", r.t), ("long", r.score.long), ("serves", served)] { d.set(k, x); }
                d.set("what", r.doing.what);
                for (k, x) in [("by", r.doing.by), ("head", r.doing.head), ("place", r.doing.place as u32), ("turn", r.doing.turn)] { d.set(k, x as i64); }
            }
            d.to_variant()
        }).collect()
    }
    /// Has everything been put together that is near? (For photographs: there nobody has the time to wait and see.)
    pub fn ready(&self) -> bool {
        self.all.values().all(|o| o.rig.is_some())
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// How many of them have been put together, and is that all there are near by? And how far the nearest has got with what it is about, in seconds: under nought, if it is about nothing.
    /// `each`: every one of them by itself, the nearest first (`Heads::each`). `used`: what all of those about have done since the world was opened, whether they are drawn or not: make, what, by whom (0 nobody, 1 the player, 2
    /// somebody else), how often.
    #[func]
    fn heads_ready(&self) -> VarDictionary {
        let (works, machines) = self.works.count();
        let used: Option<VarArray> = self.stage(|st| st.used_so_far().into_iter().map(|u| varray![u.0, u.1, u.2 as i64, u.3 as i64].to_variant()).collect());
        // (it is not said while the town is thinking: whoever wants to know asks again)
        let mut d = vdict! { "each" => &self.heads.each(self.play.pos), "works" => works as i64, "machines" => machines as i64, "standing" => self.heads.standing() as i64, "near" => self.heads.count() as i64, "ready" => self.heads.ready(), "t" => self.heads.how_far(self.play.pos), "pages" => self.heads.floor.pages() as i64, "sent" => self.heads.floor.sent as i64, "k_triangles" => self.heads.floor.weighs().0 as i64, "k_seen" => self.heads.floor.weighs().1 as i64, "heaviest" => self.heads.floor.weighs().2.as_str() };
        if let Some(v) = used { d.set("used", &v); }
        d
    }
    /// For whoever goes about and puts a hand to all of them (`drill_attended.gd`): every place for a head in a town, on its streets and in its houses; which make that is, where whoever is in it has
    /// their neck, which way they look, where one stands before it, by whom the house was built (there are quarters of one people in the towns of another), and who that is, if anybody is in it. `culture`: of that people's towns the one in which there are most sorts of them.
    #[func]
    fn heads_about(&self, culture: i64) -> VarArray {
        let Some(land) = self.land.clone() else { return VarArray::new() };
        let modern = |c: u8| matches!(c, bloom_core::civ::style::METRO | bloom_core::civ::style::KURO);
        let of = |ti: u16| -> Vec<berths::Place> {
            let t = &land.towns[ti as usize];
            if modern(t.culture) { return berths::of_town(&land, ti, 8000) }
            // (with everybody else there is one in a rich man's house, or at the fair)
            berths::in_street(t).into_iter().chain(t.lots.iter().enumerate().filter(|(i, l)| l.order.tier >= 2 && land.stands((ti, *i as u16))).take(160).flat_map(|(i, _)| berths::in_house(&land.raise(ti, i as u16), i as u16))).collect()
        };
        let mut towns: Vec<u16> = land.history.living().filter(|h| h.culture as i64 == culture && land.towns.get(h.id as usize).is_some_and(|t| !t.lots.is_empty())).map(|h| h.id).collect();
        towns.sort_by_key(|t| std::cmp::Reverse(land.towns[*t as usize].lots.len()));
        let sorts = |v: &[berths::Place]| v.iter().map(|q| q.kind).collect::<std::collections::BTreeSet<_>>().len();
        let Some((ti, v)) = towns.into_iter().take(if modern(culture.clamp(0, 255) as u8) { 3 } else { 6 }).map(|t| (t, of(t))).max_by_key(|x| (sorts(&x.1), x.1.len().min(400))) else { return VarArray::new() };
        let name = land.history.places[ti as usize].name.clone();
        self.stage(|st| {
            v.iter().map(|q| {
                let who = st.soc.whoever_is_in(q.prop).into_iter().find(|w| w.0 == q.place).map_or(0, |w| w.1);
                let f = Vec3::new(-q.yaw.sin(), 0.0, -q.yaw.cos());
                let foot = Vec3::from(q.at) - Vec3::Y * berths::seat_at(q.kind, q.place).translation.y;
                vdict! {
                    "make" => berths::make_of(q.kind).unwrap_or(""), "prop" => q.prop as i64, "place" => q.place as i64, "at" => conv::v3(q.at.into()), "look" => conv::v3(f), "stand" => conv::v3(foot + f * 1.5), "tier" => q.tier as i64, "town" => name.as_str(),
                    "lot" => q.lot.map_or(Vector2i::new(-1, -1), |l| Vector2i::new(ti as i32, l as i32)), "built" => q.lot.map_or(land.towns[ti as usize].culture, |l| land.towns[ti as usize].lots[l as usize].order.culture) as i64, "who" => who as i64, "on" => who != 0 && st.soc.p(who).wakeful(),
                }.to_variant()
            }).collect::<VarArray>()
        }).unwrap_or_default()
    }
    /// For photographs, and for whoever goes through all that there is: whichever is nearest does that now (`Choice::id`). `by` is who has asked for it: 0 nobody, 1 the player. Says how
    /// long that will take; nought, if it cannot be had.
    #[func]
    fn head_tries(&self, what: GString, by: i64) -> f32 {
        let at = self.play.pos;
        self.stage(|st| st.has_it_do(at, by.max(0) as Id, &what.to_string())).flatten().map_or(0.0, |v| v.1)
    }
}
