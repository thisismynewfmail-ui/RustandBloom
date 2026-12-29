//! For the studio (`godot/scripts/studio_mill.gd`): one machine by itself, with nothing round it but a few lamps, at any moment of what it does; and real androids in
//! it, held as it holds them (`milled.rs`), who lose their limbs when its score says so.

use crate::conv;
use crate::mill::{Floor, Kind};
use crate::mill_air::{Air, Bare, Works};
use crate::milled::{Goer, Milled, Pieces};
use crate::parts::{self, Bit};
use crate::pressed::Due;
use crate::rig::NpcRig;
use bloom_core::anim::expr::Signs;
use bloom_core::anim::servo::Make;
use bloom_core::anim::{Act, Drive, Stance};
use bloom_core::droid::{book, Class, Limb, Lump, Seat};
use bloom_core::mood::Mood;
use bloom_mill::body::{Body, Figure, Held, Part};
use bloom_mill::check;
use bloom_mill::rig::{Frame, Pose, Rig};
use bloom_mill::score::{Deed, Score, What};
use bloom_mill::station::{self, throat, Job, Mind, Now, Sort, Spec};
use glam::{Affine3A, Vec3};
use godot::prelude::*;
use rustc_hash::FxHashMap;

/// How long before a moment they have to have been in there for it to be true: seconds of hanging, pulling and looking round.
const BEFORE: f32 = 2.6;
/// So many times a second it is worked out what becomes of them.
const BEAT: f32 = 1.0 / 30.0;

/// Somebody who has been put into it.
struct Who {
    rig: Gd<NpcRig>,
    make: Make,
    pieces: Pieces,
    mood: Mood,
    talk: f32,
    /// what a press will have made of them
    due: Option<Due>,
}
/// How whoever is put into it is made, by words: class, model, grade, what they have on, how they feel.
#[derive(Clone, Default)]
struct Words(FxHashMap<String, String>);
impl Words {
    fn st(&self, k: &str, or: &str) -> String {
        self.0.get(k).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| or.to_string())
    }
    fn n(&self, k: &str, or: f32) -> f32 {
        self.0.get(k).and_then(|v| v.parse().ok()).unwrap_or(or)
    }
}

/// One machine by itself.
#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct MillShow {
    base: Base<Node3D>,
    floor: Floor,
    kind: Option<Kind>,
    score: Option<Score>,
    job: Job,
    words: Words,
    lights: Vec<(Vec3, [f32; 3], f32)>,
    /// whoever is in it, in the order in which the score knows them; and heads that run it, or sit in it otherwise
    who: Vec<Who>,
    seated: Vec<Who>,
    bodies: Vec<Body>,
    bits: FxHashMap<u8, Bit>,
    /// seconds into it
    t: f32,
    begun: bool,
    /// what it sprays, drips and lights up
    air: Air,
}
#[godot_api]
impl MillShow {
    /// Every make there is, by the names they are saved by.
    #[func]
    fn makes() -> PackedStringArray {
        station::ALL.iter().map(|m| GString::from(m.id)).collect()
    }
    /// From where it is best looked at: at which height, degrees round it, above it, and how far off.
    #[func]
    fn view(id: GString) -> Vector4 {
        station::by_id(&id.to_string()).map_or(Vector4::new(2.4, 28.0, 10.0, 8.5), |m| Vector4::new(m.view[0], m.view[1], m.view[2], m.view[3]))
    }
    /// Set one up: `{variant, house, long, option, seed, has, tall, grade, cruel, fight, much, kind, idle}`, and whoever is put into it: `{droid, model, who, wear, mood, talk}` (`droid` a
    /// class by its name, `none` for nobody; `who` a number for which one of them; `mood=fear:0.8,pain:0.3`; `wear=nanuniform:4a66c4`). Says how long it takes.
    #[func]
    fn set_up(&mut self, id: GString, o: VarDictionary) -> f32 {
        let words = Words(o.keys_array().iter_shared().map(|k| (k.to_string(), o.get(&k).map(|v| v.to_string()).unwrap_or_default())).collect());
        let n = |k: &str, d: f32| words.n(k, d);
        let Some(make) = station::by_id(&id.to_string()) else { return 0.0 };
        let spec = Spec { variant: n("variant", 0.0) as u8, long: n("long", 6.0), house: n("house", 0.0) as u8 };
        let kind = Kind::of(make.id, &spec);
        let mut me = self.base().clone().upcast::<Node3D>();
        self.floor.keep(|_| false);
        self.floor.put(1, kind, Affine3A::IDENTITY, &mut me, true);
        self.kind = Some(kind);
        let Some(rig) = self.floor.rig(1) else { return 0.0 };
        self.words = words.clone();
        (self.who, self.seated, self.bodies, self.begun, self.t) = (vec![], vec![], vec![], false, 0.0);
        self.bits.clear();
        let has = n("has", 63.0) as u8;
        // (the machine is told how tall whoever comes to it is, and so they come first)
        let first = self.somebody(0, 63);
        let tall = first.as_ref().and_then(|w| w.rig.bind().measure).map_or(1.65, |m| m.tall);
        let mind = Mind { there: true, on: n("awake", 1.0) > 0.5, glad: n("glad", 0.0), fear: n("fear", 0.1), cross: n("cross", 0.0), mute: n("mute", 0.0), pain: n("pain", 0.0), ..Default::default() };
        self.job = Job { option: n("option", 0.0) as u8, seed: n("seed", 1.0) as u64, has, tall: n("tall", tall), grade: n("grade", 4.0) as u8, awake: n("awake", 1.0) > 0.5, cruel: n("cruel", 0.5), fight: n("fight", 0.7), much: n("much", 0.5), kind: n("kind", 0.0) as u8, many: n("many", 0.0) as u32, place: n("place", 0.0) as u8, mind, ..Default::default() };
        self.score = (n("idle", 0.0) < 0.5).then(|| (make.score)(&rig, &spec, &self.job));
        if let Some(w) = first { w.rig.free(); }
        // ---- whoever is in it, with everything on that they have at any time while they are in there
        if words.st("droid", "") != "none" {
            let (p, places) = (self.pose_at(&rig, 0.0), throat::places(&rig));
            let f = rig.solve(&p, &[]);
            // (which of them it has by the neck: that is a head, and nothing else)
            let held: Vec<bool> = self.score.as_ref().map(|s| s.held(&rig, &p, &f, &[Body::default()], 0.0).iter().map(|h| h.neck).collect()).unwrap_or_default();
            if make.sort == Sort::Head {
                self.who = (0..places).filter_map(|i| self.somebody(i, Part::Head.bit())).collect();
            } else {
                let on = self.score.as_ref().map_or(has, |s| s.cues.iter().fold(has, |h, c| h | s.left(has, c.t)));
                self.who = held.iter().enumerate().filter_map(|(i, neck)| self.somebody(i, if *neck { Part::Head.bit() } else if i == 0 { on } else { 63 })).collect();
                self.seated = (0..places).filter_map(|i| self.somebody(20 + i, Part::Head.bit())).collect();
            }
        }
        // ---- and if it presses anybody, that is worked out now
        if let Some(s) = &self.score {
            for (i, w) in self.who.iter_mut().enumerate() {
                let mut r = w.rig.bind_mut();
                w.due = r.figure().and_then(|f| Due::of(s, i as u8, f, bloom_core::droid::pressed::seed_of(self.job.seed, i as u32), Some(n("lot", 417.0) as u32).filter(|l| *l > 0)));
                if let Some(d) = w.due { r.press_soon(d); r.press_ready(true); }
            }
        }
        self.score.as_ref().map_or(6.0, |s| s.long)
    }
    /// Light as a hall has it: from here, so bright in each colour, fading so far.
    #[func]
    fn lamp(&mut self, at: Vector3, hue: Color, far: f32) {
        self.lights.push((conv::g3(at), [hue.r, hue.g, hue.b], far));
        let l = self.lights.clone();
        self.floor.light(1, &mut |p| shine(&l, p));
    }
    /// It stands in the works: by the light of a furnace that everything answers to, in air that is full of soot (`Works::bay`). For one of those that are shown, and
    /// it does for all of them.
    #[func]
    fn hall(&mut self) {
        let o = conv::g3(self.base().get_global_transform().origin);
        self.air.house(Some(Works::bay(o)));
    }
    /// How it is so many seconds into it.
    #[func]
    fn moment(&mut self, t: f32) {
        if !self.begun || t < self.t || t > self.t + BEFORE {
            self.begin((t - self.words.n("before", BEFORE)).max(0.0));
        }
        while self.t + BEAT < t {
            self.pass(BEAT, false);
        }
        self.pass((t - self.t).max(1e-4), true);
    }
    /// It goes on, by so much, and over again when it has come to its end: for whoever has a screen.
    #[func]
    fn go_on(&mut self, dt: f32) {
        let long = self.score.as_ref().map_or(f32::MAX, |s| s.long + 1.0);
        if !self.begun || self.t > long {
            self.begin(0.0);
        }
        // (whoever has had to wait for a picture has not missed anything)
        let mut left = dt.clamp(1e-4, 0.25);
        while left > BEAT * 1.5 {
            self.pass(BEAT, false);
            left -= BEAT;
        }
        self.pass(left, true);
    }
    /// How far into it one is, seconds; and what whoever is in it is in the middle of.
    #[func]
    fn now(&self) -> f32 {
        self.t
    }
    #[func]
    fn doing(&self) -> GString {
        GString::from(&self.who.first().and_then(|w| w.rig.bind().anim.as_ref().map(|a| a.doing())).unwrap_or_default())
    }
}

/// The light of all the lamps there, at a place, as the lattice round a machine has it.
fn shine(l: &[(Vec3, [f32; 3], f32)], p: Vec3) -> [f32; 4] {
    let mut c = [0.0f32; 4];
    for (at, rgb, far) in l {
        let k = (1.0 - (*at - p).abs().element_sum() / far).max(0.0);
        (0..3).for_each(|i| c[i] = c[i].max(rgb[i] * k));
    }
    c
}

impl MillShow {
    /// The n-th of them, with those parts on. Nobody, if there is nobody of that name.
    fn somebody(&self, n: usize, on: u8) -> Option<Who> {
        let w = &self.words;
        let class = w.st("droid", "nandroid");
        let c = Class::by_name(&class)?;
        // (the first is as the words have it; those that come after are others of the same trade)
        let others = [Class::Basic, Class::Fembot, Class::Nandroid];
        let (c, model) = if n < 20 { (c, w.n("model", 0.0) as usize + n) } else { (others[(n + 1) % 3], n * 3) };
        let dress = if c == Class::Nandroid && n < 20 { "nanuniform:4a66c4,lobecap:f2f0ec" } else { "" };
        let lose: Vec<String> = Seat::ALL.into_iter().filter(|s| on & 1 << s.i() == 0).map(parts::seat_word).collect();
        let mut o = VarDictionary::new();
        for (k, v) in &w.0 {
            // (the state of a part as it says elsewhere: `parts::fared`)
            if !["class", "model", "seed", "lose", "wear", "mood", "kind", "has"].contains(&k.as_str()) { o.set(k.as_str(), v.as_str()); }
        }
        o.set("class", c.name());
        o.set("model", (model % book::models(c).len()).to_string().as_str());
        o.set("grade", w.st("grade", "4").as_str());
        o.set("seed", (w.n("who", 1.0) as usize + n).to_string().as_str());
        o.set("wear", if n == 0 { let v = w.st("wear", dress); if v == "none" { String::new() } else { v } } else { dress.to_string() }.as_str());
        o.set("lose", lose.join(",").as_str());
        let mut rig = NpcRig::new_alloc();
        self.base().clone().upcast::<Node3D>().add_child(&rig);
        let make = { let mut r = rig.bind_mut(); r.dress_defaults(); r.build_droid(o); r.made_of() }?;
        let mut mood = Mood::default();
        for q in w.st("mood", "fear:0.75").split(',') {
            if let Some((k, v)) = q.split_once(':') { mood.add(k, v.parse().unwrap_or(0.0)); }
        }
        let make = Make { on: w.n("awake", 1.0) > 0.5, charge: w.n("charge", 0.9), ..make };
        Some(Who { rig, make, pieces: Pieces::default(), mood, talk: w.n("talk", 0.0), due: None })
    }
    /// How the machine itself stands at a moment.
    fn pose_at(&self, rig: &Rig, t: f32) -> Pose {
        let mut p = rig.still();
        (p.now, p.rate) = (t, 1.0);
        let Some((make, spec)) = self.kind.and_then(|k| Some((station::by_id(k.make)?, k.spec()))) else { return p };
        let mut now = Now { clock: t, run: t, rate: 1.0, t: self.score.as_ref().map(|_| t), eyes: Some(Vec3::new(1.5, 1.6, -5.0)), mood: 0.3, awake: 1.0, seed: 1, state: self.words.n("state", 0.0), ..Default::default() };
        for h in now.heads.iter_mut().take(throat::places(rig)) {
            *h = Mind { size: Vec3::new(0.38, 0.38, 0.38), class: 2, gaze: now.eyes, ..self.job.mind };
        }
        if let (Some(s), Sort::Head) = (&self.score, make.sort) { throat::meanwhile(&mut now, make, s, &self.job); }
        (make.habit)(rig, &spec, &mut p, &now);
        if let Some(s) = &self.score { s.pose(&mut p, t); }
        p
    }
    /// How whoever is in it is held at that moment: as the score has it, and a head in a collar otherwise.
    fn held_at(&self, rig: &Rig, p: &Pose, f: &Frame, t: f32) -> Vec<Held> {
        let mut held = self.score.as_ref().map(|s| s.held(rig, p, f, &self.bodies, t)).unwrap_or_default();
        if self.kind.and_then(|k| station::by_id(k.make)).is_some_and(|m| m.sort == Sort::Head) {
            for i in 0..throat::places(rig) {
                if held.get(i).is_none_or(|h| !h.neck) {
                    let h = collar(rig, f, i);
                    if i < held.len() { held[i] = h } else { held.push(h) }
                }
            }
        }
        held
    }

    /// From here: everybody is in it as if they had always been.
    fn begin(&mut self, t: f32) {
        let Some(rig) = self.floor.rig(1) else { return };
        let mut me = self.base().clone().upcast::<Node3D>();
        for w in self.who.iter_mut().chain(&mut self.seated) {
            w.pieces.let_go(&mut w.rig.bind_mut());
        }
        (self.t, self.begun) = (t, true);
        let tall = self.job.tall;
        self.bodies = vec![Figure::new(tall).pose(&Held { seat: Affine3A::from_translation(Vec3::Y * 1.2), ..Default::default() }, 0.0); self.who.len().max(1)];
        let p = self.pose_at(&rig, t);
        let mut f = rig.solve(&p, &self.bodies);
        // (arms and whoever they have hold of have to agree about it: a few times round)
        for _ in 0..4 {
            f = self.moved(&rig, &p, &f, t, BEAT, true, &mut me);
        }
    }
    /// So much later. `seen`: this is a picture that somebody looks at.
    fn pass(&mut self, dt: f32, seen: bool) {
        let (Some(kind), Some(rig)) = (self.kind, self.floor.rig(1)) else { return };
        let mut me = self.base().clone().upcast::<Node3D>();
        self.t += dt;
        let t = self.t;
        let p = self.pose_at(&rig, t);
        let f = rig.solve(&p, &self.bodies);
        let f = self.moved(&rig, &p, &f, t, dt, false, &mut me);
        if !seen {
            return;
        }
        // ---- the light that falls on them: of the hall, and of its own lamps
        let mut l = self.lights.clone();
        for (q, k) in rig.lamps.iter().zip(&p.lamp) {
            l.push((f.bones[q.bone as usize].transform_point3(q.at), q.rgb.map(|c| (c * k * 0.8).min(1.0)), q.reach * 1.4));
        }
        let mut on = |p: Vec3| { let c = shine(&l, p); Vector4::new(c[0], c[1], c[2], 0.0) };
        for w in self.who.iter_mut().chain(&mut self.seated) {
            let mut r = w.rig.bind_mut();
            let node = r.anim.as_ref().and_then(|a| a.node()).unwrap_or(Affine3A::IDENTITY);
            r.base_mut().set_transform(conv::xf(&node, 1.0));
            let mid = r.anim.as_ref().map_or(Vec3::ZERO, |a| a.frames.pos(bloom_core::body::skeleton::B::Chest) / 32.0);
            let v = on(node.transform_point3(mid));
            r.light(v);
            r.show(Some(0.0));
            drop(r);
            w.pieces.light(&mut on);
        }
        // ---- whatever lies in it that belonged to somebody else, or will be theirs
        let things: Vec<(u8, Part)> = self.score.as_ref().map(|s| (0..f.things.len() as u8).filter(|i| !came_off(s, *i, t)).filter_map(|i| Some((i, s.part_of(i, t)?))).collect()).unwrap_or_default();
        self.bits.retain(|k, _| things.iter().any(|q| q.0 == *k));
        for (i, part) in things {
            let l = self.loose(i, part);
            parts::look_now(&l);
            let b = self.bits.entry(i).or_default();
            let joint = f.things[i as usize];
            b.hang(&mut me, &l, &joint, 1);
            b.cell(on(joint.translation.into()));
        }
        self.floor.pose(1, &p, &f);
        self.floor.flush();
        self.sprays(kind, &rig, t);
    }
    /// What a thing is that was there from the beginning: theirs, if it is to be put on them; or anybody's.
    fn loose(&self, i: u8, part: Part) -> Lump {
        let s = Seat::ALL[part as usize];
        let theirs = self.score.as_ref().is_some_and(|s| s.cues.iter().any(|c| c.what == What::Deed(Deed::Fit(i))));
        if let Some(l) = self.who.first().filter(|_| theirs).and_then(|w| { let r = w.rig.bind(); let f = r.figure()?; match s { Seat::Head => f.head, Seat::Torso => f.torso, s => f.limbs[s.hook()?] } }) {
            return l.into();
        }
        let class = [Class::Basic, Class::Nandroid, Class::Fembot][i as usize % 3];
        let mut l = Limb::new(class, (i as usize * 5 % book::models(class).len()) as u8, s, 40 + i as u32);
        l.grade = self.job.grade.clamp(1, 5);
        if s == Seat::Head { l.soul = 1; }
        l.into()
    }
    /// Everybody in it does what they do, for so long; and the machine takes its places round where that has got them.
    #[allow(clippy::too_many_arguments)]
    fn moved(&mut self, rig: &Rig, p: &Pose, f: &Frame, t: f32, dt: f32, first: bool, me: &mut Gd<Node3D>) -> Frame {
        let held = self.held_at(rig, p, f, t);
        let hurts = self.score.as_ref().filter(|_| !first).map_or(0.0, |s| s.between(t - dt, t).iter().map(|c| match c.what { What::Hurt(v) => v, What::Deed(Deed::Off(..)) => 1.0, _ => 0.0 }).fold(0.0, f32::max));
        let taken = |f: &Frame| -> (Vec<(Part, Affine3A)>, Vec<(Part, Affine3A)>) {
            let Some(s) = &self.score else { return Default::default() };
            let off = (0..f.things.len() as u8).filter(|i| came_off(s, *i, t)).filter_map(|i| Some((s.part_of(i, t)?, f.things[i as usize]))).collect();
            (off, s.apart(t).into_iter().filter_map(|(p, k)| Some((p, *f.things.get(k as usize)?))).collect())
        };
        // (what is not on them yet has not come off them)
        let yet = self.score.as_ref().map_or(self.job.has, |s| s.left(self.job.has, t));
        let (off, apart) = taken(f);
        let far = |_: f32, _: f32, y: f32| (y - 60.0, Vec3::Y);
        let mut all: Vec<Milled> = held.iter().enumerate().map(|(i, h)| Milled { room: Affine3A::IDENTITY, held: h.clone(), off: if i == 0 { off.clone() } else { vec![] }, apart: if i == 0 { apart.clone() } else { vec![] }, hurts: if i == 0 { hurts } else { 0.0 }, due: self.who.get(i).and_then(|w| w.due), every: 0 }).collect();
        if self.who.is_empty() {
            // (nobody of flesh or tin: somebody made of boxes, whom one does not see)
            self.bodies = held.iter().map(|h| Figure { has: yet, ..Figure::new(self.job.tall) }.pose(h, t)).collect();
        }
        for (i, w) in self.who.iter_mut().enumerate() {
            let Some(m) = all.get(i) else { continue };
            breathes(w, m, dt, first, me, &far);
            // (what is still to be put on them is lying somewhere, and is not seen on them)
            if i == 0 {
                let mut r = w.rig.bind_mut();
                let later = !yet & !off.iter().chain(&apart).fold(0, |b, p| b | p.0.bit());
                let gone = r.gone() | later;
                r.without(gone);
            }
            if let Some(b) = w.pieces.body(&w.rig.bind(), &m.room, Goer::of(m).map(|g| g.node)) {
                if i < self.bodies.len() { self.bodies[i] = b } else { self.bodies.push(b) }
            }
        }
        // whoever uses a machine that is built round heads stands before it
        if let Some(make) = self.kind.and_then(|k| station::by_id(k.make)).filter(|m| m.sort == Sort::Head) {
            let n = throat::places(rig);
            self.bodies.truncate(n);
            let mut all = check::company(rig, f, &held, &|_| Figure::new(1.65), (&Figure::new(1.7), Some(check::before(make))), t);
            self.bodies.extend(all.drain(self.bodies.len().min(all.len())..));
        }
        let f = rig.solve(p, &self.bodies);
        // ---- and whatever has come off them is where the machine has it now
        let (off, apart) = taken(&f);
        if let (Some(w), Some(m)) = (self.who.first_mut(), all.first_mut()) {
            (m.off, m.apart) = (off, apart);
            w.pieces.hang(&mut w.rig.bind_mut(), m, if first { 1e-3 } else { dt });
        }
        for (i, w) in self.seated.iter_mut().enumerate() {
            breathes(w, &Milled { held: collar(rig, &f, i), ..Default::default() }, dt, first, me, &far);
        }
        f
    }

    /// Everything that is in the air at that moment, and what flashes: one call to `Air::moment`, with a way to know how it all stood a moment ago.
    fn sprays(&mut self, kind: Kind, rig: &Rig, t: f32) {
        let Some(make) = station::by_id(kind.make) else { return };
        let (spec, score, fig) = (kind.spec(), self.score.as_ref(), Figure::new(self.job.tall));
        let at = conv::af(&self.base().get_global_transform());
        let mut me = self.base().clone().upcast::<Node3D>();
        let cell = self.lights.iter().fold([0.0f32; 3], |c, l| [0, 1, 2].map(|i| c[i] + l.1[i] * 0.22)).map(|v| (v.min(1.0) * 15.0) as u32);
        let (now, bodies) = (self.t, self.bodies.clone());
        self.air.alone = true;
        self.air.begin(0.0, Vec3::from(at.translation) + Vec3::Y * 1.8, 2, false);
        self.air.moment(&mut me, 1, rig, score, at, t, &mut |t| {
            let mut p = rig.still();
            (p.now, p.rate) = (t, 1.0);
            (make.habit)(rig, &spec, &mut p, &Now { clock: t, run: t, rate: 1.0, t: score.map(|_| t), seed: 1, awake: 1.0, ..Default::default() });
            if let Some(s) = score { s.pose(&mut p, t); }
            // (just now they are where they are; a moment ago they were about there)
            if (t - now).abs() < 0.02 {
                let f = rig.solve(&p, &bodies);
                return (p, f, bodies.clone());
            }
            let (mut f, mut who) = (rig.solve(&p, &[]), vec![]);
            for _ in 0..2 {
                who = score.map(|s| s.held(rig, &p, &f, &who, t)).unwrap_or_default().iter().map(|h| fig.pose(h, t)).collect();
                f = rig.solve(&p, &who);
            }
            (p, f, who)
        }, &mut Bare(at.translation.y, cell[0] << 8 | cell[1] << 4 | cell[2]));
    }
}

/// Is that thing something that has come off whoever is in it? (Otherwise it was there from the beginning.)
fn came_off(s: &Score, i: u8, t: f32) -> bool {
    s.cues.iter().take_while(|c| c.t <= t).any(|c| matches!(c.what, What::Deed(Deed::Off(_, k)) if k == i))
}
/// Where the end of a neck is in the n-th of its collars.
fn collar(rig: &Rig, f: &Frame, n: usize) -> Held {
    let s = rig.socket(&format!("neck.{n}"));
    Held { seat: f.bones[s.bone as usize] * Affine3A::from_translation(s.at), neck: true, fight: 0.3, ..Default::default() }
}
/// Somebody in it lives for a moment longer.
fn breathes(w: &mut Who, m: &Milled, dt: f32, first: bool, me: &mut Gd<Node3D>, ground: &dyn Fn(f32, f32, f32) -> (f32, Vec3)) {
    let mut r = w.rig.bind_mut();
    let left = w.pieces.hold(&mut r, m, &w.make, me, first);
    let d = Drive {
        pos: Vec3::ZERO, yaw: 0.0, vel: Vec3::ZERO, stance: Stance::Stand, act: Act::None, rate: 1.0, tgt: None, gaze: m.held.sees, mood: w.mood, signs: Signs { light: 0.3, ..Default::default() }, talk: w.talk, hurt: [0.0; 6], shock: 0.0, seat: 0.45, wind: Vec3::ZERO, hold: [0; 2], arm: None, view: None, reel: None,
        woe: Default::default(), make: Some(&left), ground,
    };
    let goes = Goer::of(m);
    let high = goes.map_or(0.0, |g| g.high());
    let level = |_: f32, _: f32, _: f32| (high, Vec3::Y);
    let d = match &goes { Some(g) => g.tells(m, 1.65, &d, &level), None => d };
    if let Some(a) = &mut r.anim {
        a.update(dt, &d);
    }
    drop(r);
    w.pieces.follow(dt, &d);
    if let Some(g) = goes { w.rig.set_transform(conv::xf(&g.node, 1.0)); }
}
