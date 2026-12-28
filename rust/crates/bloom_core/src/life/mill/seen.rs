//! The plant with somebody standing in it: who is put where, what they hear, and what is said.
//!
//! As long as the player is near, the stage has it go, twenty times a second, by the same function as the books (`run.rs`), and after everybody has thought and
//! gone about their business it puts whoever is on the line where the line has them (`Stage::hangs_there`). They are as awake as anybody. They look at whoever is
//! being worked on in front of them, and at whoever comes along the gallery, and they say something to what is being done to them, to that and to nothing else.

use super::floor::To;
use super::*;
use crate::life::person::PLAYER;
use crate::world::rig::Touch;

impl Society {
    /// Where somebody is who is on a line: for whoever does not see them.
    pub(in crate::life) fn where_on_the_line(&self, id: Id) -> Option<[f32; 3]> {
        let (m, l) = self.on_the_line(id)?;
        let f = self.floor_of(m.lot)?;
        // (the end of the neck. Their feet are as far under that as they are long, and nobody asks)
        m.grip(f, l, 0.0).map(|g| { let p = g.at.translation; [p.x, p.y - 1.5, p.z] })
    }
    /// And in words.
    pub(crate) fn words_of_the_line(&self, id: Id) -> Option<String> {
        let (m, l) = self.on_the_line(id)?;
        let f = self.floor_of(m.lot)?;
        let house = self.lots.get(&m.lot).map_or("the yard".to_string(), |f| super::super::bidding::the(&f.name));
        Some(match l.spot {
            Spot::In { st, .. } => format!("in {}, under {house}", f.stands.get(st as usize)?.rig.calls),
            Spot::Kept { st, .. } => match f.stands.get(st as usize)?.q.kind {
                kinds::WAIT_MARK => format!("on the mark in front of the scales at {house}, waiting for their turn"),
                kinds::HATCH => format!("on the lip of the hatch at {house}, waiting for their turn"),
                kinds::STACKER => format!("in a stack with others, under {house}"),
                _ => format!("in {}, under {house}", f.stands[st as usize].rig.calls),
            },
            Spot::On { line, s } => {
                let t = f.lines.get(line as usize)?;
                if f.shop == Some(line) {
                    return Some(format!("on the rail behind the counter at {house}, with a ticket on"));
                }
                if f.cold == Some(line) {
                    return Some(format!("in the cold room under {house}, going round with the others"));
                }
                // what comes next, for them
                let next = t.stops.iter().find(|q| q.s > s + 0.05 && m.wanted(self, f, q.stand as usize, l.id)).map(|q| q.stand).or(if let To::Stand(k) = t.end { Some(k) } else { None });
                let where_ = if t.t.how == crate::civ::track::How::Rail { "on the rail" } else { "on the belt" };
                match next {
                    Some(k) => format!("{where_} under {house}, and next is {}", f.stands[k as usize].rig.calls),
                    None => format!("{where_} under {house}"),
                }
            }
        })
    }
    /// Those on the rail behind the counter, who are for sale as they are: who, and what is asked.
    pub fn whole_ones(&self, l: Place) -> Vec<(Id, f32)> {
        let Some(m) = self.mill(l) else { return vec![] };
        m.loads.iter().filter(|q| q.fate == Fate::Whole).filter_map(|q| { let i = q.what.who()?; Some((i, self.p(i).droid.as_ref()?.price?)) }).collect()
    }
}

/// Is it something that anybody who sees it would say something to?
pub fn seen_from_afar(t: Touch) -> bool {
    matches!(t, Touch::Torn(_) | Touch::Shown(_) | Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Drawn)
}
/// (Nobody who is played goes through it yet.)
pub const NOT_YET: Id = PLAYER;

// ---------------------------------------------------------------------------------------- on the stage

use super::floor::Floor;
use crate::civ::track::How;
use crate::world::props::p as kinds;
use crate::anim::expr::Signs;
use crate::anim::Stance;
use crate::droid::form::Figure;
use crate::droid::{code::Cast, Berth};
use crate::life::passion;
use crate::life::person::PLAYER as YOU;
use crate::life::live::React;
use crate::life::stage::{Event, Msg, Noise, Plea, Puppet, Stage};
use crate::life::tidings::Tone;
use crate::world::rig::{Cue, Grip, Sitter};
use glam::{Affine3A, Quat, Vec3};

/// Where one had better not put one's foot: over which of them, how far to each side of its middle and from how high to how high (texels), what it does to whoever is there, and how
/// hard. (They were built with a rim that comes up to one's waist, for those who work there, and nobody has ever thought of anybody who comes down from the gallery.)
const MOUTHS: [(u16, [f32; 2], [f32; 2], crate::life::item::How, f32); 4] = [
    (kinds::JAW, [36.0, 30.0], [52.0, 96.0], crate::life::item::How::Crush, 52.0),
    (kinds::TEETH, [46.0, 26.0], [40.0, 92.0], crate::life::item::How::Edge, 46.0),
    (kinds::CRUCIBLE, [38.0, 38.0], [30.0, 122.0], crate::life::item::How::Fire, 70.0),
    (kinds::CASTER, [54.0, 54.0], [40.0, 62.0], crate::life::item::How::Fire, 16.0),
];
/// As far as this a plant is stepped with the stage, and its people are put where it has them, metres.
const NEAR: f32 = 74.0;

/// What the stage keeps of the plants near by: which there are, and how it stood a tick ago. (Not saved: `Stage::plants`.)
#[derive(Default)]
pub struct Nearby {
    pub lots: Vec<Place>,
    pub due: f32,
    /// station by station: which beat, and how far through it, at the last tick
    was: FxHashMap<(Place, u8), (u16, f32)>,
    /// when somebody in there last said something
    pub(super) spoke: f32,
    hush: f32,
    /// what whoever was in one of them last had to say about it
    pub last: Option<String>,
    /// when each of the crew last had a word for whoever stands there and looks
    pub(super) met: FxHashMap<Id, f32>,
    /// and what each of them said last
    pub(super) said: FxHashMap<Id, String>,
    /// whom one of them has gone after: since when, and how long there has been a hand on them
    pub(super) after: FxHashMap<(Id, Id), (f32, f32)>,
    /// what has been said round here in the last minutes, and when
    lately: std::collections::VecDeque<(u64, f32)>,
    /// what whoever draws it has been given
    pub pictures: Vec<Arc<view::Picture>>,
    /// what any other machine with joints round here is at, by the number of the piece of furniture (`life::engine`)
    pub busy: FxHashMap<u32, Cue>,
    /// and what each of the plant's own has taken notice of
    notice: FxHashMap<(Place, u8), super::super::engine::Notice>,
    /// where the ground has been told of the belts, and of which
    laid: FxHashMap<Place, Vec<[f32; 6]>>,
    /// how long it is until what somebody has put a foot into bites again
    bites: f32,
}

impl Nearby {
    /// When whoever is in one of them may say something again; and somebody has. (There are forty of them, and one hears nothing if all of them speak.)
    pub(in crate::life) fn quiet_until(&self) -> f32 {
        self.hush
    }
    pub(in crate::life) fn has_spoken(&mut self, until: f32) {
        self.hush = until;
    }
    /// Has somebody just said that, word for word? Forty of them have forty heads between them, and as many ways of putting it.
    pub(in crate::life) fn echoes(&self, text: &str, now: f32) -> bool {
        let h = crate::rng::hash_str(0xEC40, text);
        self.lately.iter().any(|q| q.0 == h && now - q.1 < 240.0)
    }
    pub(in crate::life) fn is_said(&mut self, text: &str, now: f32) {
        self.lately.push_back((crate::rng::hash_str(0xEC40, text), now));
        if self.lately.len() > 60 { self.lately.pop_front(); }
    }
}
impl Stage {
    /// What there is to hear of a plant from where the player stands, all of it together: from the lowest floors, from a gallery over the well, and through a pane of glass, 0..1 each. And whether it goes.
    pub fn air_of_the_plant(&self) -> [f32; 3] {
        let (p, mut v) = (self.you.pos, [0.0f32; 3]);
        for q in &self.plants.pictures {
            let Some(hall) = q.floor.stands.iter().find(|s| s.q.kind == kinds::WEIGH_CRADLE).map(|s| s.at.translation) else { continue };
            let s = &self.soc.land.towns[q.lot.0 as usize].lots[q.lot.1 as usize].stand;
            let (w, d) = s.span();
            let off = |a: f32, lo: i32, n: i32| (lo as f32 - a).max(a - (lo + n) as f32).max(0.0);
            let far = off(p.x, s.x, w).hypot(off(p.z, s.z, d));
            let down = hall.y - p.y;
            // (it takes breath when somebody has stopped it)
            let goes = if q.mill.stands_still() { 0.12 } else { 0.55 + 0.45 * q.mill.pace.min(1.4) };
            if down > 2.5 {
                let k = (1.0 - far / 5.0).clamp(0.0, 1.0) * goes;
                let low = ((down - 13.0) / 10.0).clamp(0.0, 1.0);
                v[0] = v[0].max(k * low);
                v[1] = v[1].max(k * (1.0 - 0.75 * low));
            } else {
                v[2] = v[2].max((1.0 - far / 26.0).clamp(0.0, 1.0).powi(2) * goes * if far > 0.0 { 0.55 } else { 1.0 });
            }
        }
        v
    }
    /// The plants there are round here, a tick of each; and whoever is in them is where they have got to.
    pub(in crate::life) fn the_plants(&mut self, dt: f32) {
        self.plants.due -= dt;
        if self.plants.due <= 0.0 {
            self.plants.due = 1.0;
            let c = self.you.pos;
            let here = |l: &Place| {
                let s = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].stand;
                let (w, d) = s.span();
                let (x, z) = (s.x as f32 + w as f32 * 0.5 - c.x, s.z as f32 + d as f32 * 0.5 - c.z);
                self.you.here && x.hypot(z) < NEAR && self.store.loaded(s.x + w / 2, s.z + d / 2)
            };
            let now: Vec<Place> = self.soc.yards().into_iter().filter(here).collect();
            // (what has happened while nobody was near is not news any more. What somebody has done to a lever a moment ago is: that is read below)
            for l in now.iter().filter(|l| !self.plants.lots.contains(l)) {
                if let Some(m) = self.soc.mill_mut(*l) { m.news.clear() }
            }
            self.plants.lots = now;
            for l in self.plants.lots.clone() { self.lays_the_belts(l) }
        }
        let lots = self.plants.lots.clone();
        let mut pictures = vec![];
        for l in lots {
            let Some(k) = self.soc.mill_at(l) else { continue };
            let Some(f) = self.soc.floor(l) else { continue };
            // (it is stepped by the stage's own seconds: nobody wants to see it run faster because the days are short)
            self.soc.run_mill(k, dt, dt);
            self.soc.works.mills[k].seen = self.soc.clock.t;
            self.stirred();
            self.teases(l, k, &f, dt);
            self.what_is_heard(l, k, &f);
            self.what_is_said(l, k, &f, dt);
            self.they_talk(l, k, &f, dt);
            self.what_lies_on_it(l, k, &f);
            self.has_a_foot_in_it(k, &f, dt);
            let mut cues = self.cues_of(k, &f);
            for (i, c) in cues.iter_mut().enumerate() {
                self.plants.notice.entry((l, i as u8)).or_default().takes(c, dt);
            }
            let q = view::Picture::new(l, f, self.soc.works.mills[k].clone(), cues);
            for load in &q.mill.loads {
                let Some(id) = load.what.who().filter(|i| self.at.contains_key(i)) else { continue };
                let on_foot = matches!(load.spot, Spot::Kept { st, .. } if q.floor.stands[st as usize].q.kind == kinds::WAIT_MARK);
                if let Some(g) = q.held(load, 0.0) {
                    if on_foot { self.stands_there(id, g, dt) } else { self.hangs_there(id, g.hangs()) }
                }
            }
            self.in_the_choir(&q);
            pictures.push(Arc::new(q));
        }
        self.plants.pictures = pictures;
        // whoever has come off it stands, or falls, like anybody
        let off: Vec<Id> = self.live.iter().flatten().filter(|a| (a.grip.is_some() || a.dangle.is_some()) && !matches!(self.soc.p(a.id).droid.as_ref().map(|d| d.berth), Some(Berth::Line(_)))).map(|a| a.id).collect();
        for id in off {
            if let Some(a) = self.get_mut(id) {
                (a.grip, a.dangle) = (None, None);
                if a.lay.is_none() {
                    (a.lie, a.anchored, a.stance) = (None, false, Stance::Stand);
                }
            }
            self.refit(id);
        }
    }
    /// The belts are in everybody's way, as tables are: the ground is told, and told again when it has been taken up and laid anew.
    fn lays_the_belts(&mut self, l: Place) {
        let Some(f) = self.soc.floor(l) else { return };
        let id = 0xB000_0000 | (l.0 as u32) << 16 | l.1 as u32;
        let new = f.blocks.clone();
        let old = self.plants.laid.get(&l).cloned().unwrap_or_default();
        let gone = |b: &[f32; 6]| {
            let k = (((b[0] + b[3]) * 0.5).floor() as i32 >> 5, ((b[2] + b[5]) * 0.5).floor() as i32 >> 5);
            self.store.col(k.0, k.1).is_some_and(|c| c.try_read().is_some_and(|c| !c.guests.iter().any(|g| g.0 == id)))
        };
        if new != old || new.iter().any(gone) {
            crate::life::drive::roll::guest(&self.store.clone(), id, &old, &new);
            self.plants.laid.insert(l, new);
        }
    }
    /// Somebody who has no business there is standing in one of the mouths, and it goes. It makes no difference to it.
    fn has_a_foot_in_it(&mut self, k: usize, f: &Floor, dt: f32) {
        use crate::life::med::Part;
        self.plants.bites = (self.plants.bites - dt).max(0.0);
        if !self.you.here || self.plants.bites > 0.0 || self.god || self.creative || self.you.drive.is_some() || !self.soc.p(YOU).alive() {
            return;
        }
        let m = &self.soc.works.mills[k];
        let Some((s, how, hard)) = f.stands.iter().enumerate().find_map(|(i, s)| {
            let (_, wide, high, how, hard) = MOUTHS.into_iter().find(|q| q.0 == s.q.kind)?;
            let p = s.at.inverse().transform_point3(self.you.pos) * 32.0;
            // (metal is as hot when it stands still)
            let runs = if how == crate::life::item::How::Fire { 0.4 + m.stations[i].heat } else { m.stations[i].run };
            (p.x.abs() < wide[0] && p.z.abs() < wide[1] && (high[0]..high[1]).contains(&p.y) && runs > 0.15).then_some((i, how, hard * (0.5 + 0.5 * runs)))
        }) else { return };
        self.plants.bites = 0.45;
        // (it begins with the feet, and has them before one has understood what it is)
        let mut r = self.rng.fork("mouth");
        let part = *r.pick(&[Part::FootL, Part::FootR, Part::ShinL, Part::ShinR, Part::ThighL, Part::ThighR]);
        let b = self.soc.p_mut(YOU).hurt(part, how, hard, 0.0, &mut r);
        self.events.push(Event::Hurt { part, force: b.depth.max(0.4), how });
        self.events.push(Event::Sound { name: if how == crate::life::item::How::Fire { "quench_hiss" } else { "deep_crunch" }, at: self.you.pos, loud: 0.8 });
        self.plants.last = Some(f.stands[s].rig.calls.to_string());
        if b.killed || !self.soc.p(YOU).alive() {
            self.soc.die(YOU, &format!("one step too far into {}", f.stands[s].rig.calls), 0);
            self.events.push(Event::Died { who: YOU });
        }
    }
    /// Whatever lies on one of the belts goes where that goes, whoever put it there: a head, an arm, somebody's coat. And what has been let fall into a mouth that is open is in it.
    fn what_lies_on_it(&mut self, l: Place, k: usize, f: &Floor) {
        // (three times in a second is soon enough)
        if ((self.time * 20.0) as u32 + k as u32) % 7 != 0 {
            return;
        }
        let over = |p: Vec3| -> Option<(u8, f32)> {
            for (i, q) in f.lines.iter().enumerate() {
                let How::Belt = q.t.how else { continue };
                let (s, _) = q.t.near(p);
                let c = q.t.at(s).0;
                if (c.x - p.x).hypot(c.z - p.z) < 0.44 && (-0.12..0.42).contains(&(p.y - c.y)) {
                    return Some((i as u8, s));
                }
            }
            // (over the rim of it, and down)
            f.stands.iter().enumerate().filter(|s| matches!(s.1.q.kind, kinds::TEETH | kinds::CRUCIBLE | kinds::SEPARATOR)).find_map(|(i, st)| {
                let m = st.port(0)?;
                let r = if st.q.kind == kinds::SEPARATOR { 0.5 } else { 1.05 };
                if (m.x - p.x).hypot(m.z - p.z) > r || !(-1.6..0.35).contains(&(p.y - m.y)) {
                    return None;
                }
                let line = f.lines.iter().position(|l| l.end == To::Stand(i as u8))?;
                Some((line as u8, f.lines[line].t.long()))
            })
        };
        let mut found: Vec<(What, u8, f32, Id, Vec<Id>, Vec3, [f32; 4])> = vec![];
        for n in (0..self.things.len()).rev() {
            let t = &self.things[n];
            if t.vel.length() > 1.6 || t.stack.piece.is_some_and(|w| w.story != 0) || t.stack.lump.as_ref().is_some_and(|x| x.limb.soul != 0) {
                continue;
            }
            let Some((line, s)) = over(t.pos) else { continue };
            if !self.soc.works.mills[k].room(line as usize, s, 0.45, f) {
                continue;
            }
            let t = self.things.swap_remove(n);
            let turn = t.turn.map_or(Quat::from_rotation_y(t.yaw), |q| q.0).to_array();
            let what = match t.stack.lump.as_deref() { Some(x) => What::Part(*x, None), None => What::Thing(t.stack) };
            found.push((what, line, s, 0, vec![], t.pos, turn));
        }
        // ---- and whoever has nothing to get off it with
        let lying: Vec<(Id, Vec3)> = self.live.iter().flatten().filter(|a| a.put && !a.anchored && a.go == crate::droid::Go::Not && a.vel.length() < 1.6).map(|a| (a.id, a.pos)).collect();
        for (id, p) in lying {
            let Some((line, s)) = over(p) else { continue };
            if !matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Free)) || !self.soc.works.mills[k].room(line as usize, s, 0.45, f) {
                continue;
            }
            let lay = self.get(id).and_then(|a| a.lay.as_ref());
            // (whose hand was it? It takes a moment to come to rest, and nobody else has touched them since)
            let by = lay.filter(|l| l.t < 60.0).map_or(0, |l| l.by);
            let turn = lay.map_or(Quat::IDENTITY, |l| l.fall.turn).to_array();
            let mut seen = if by != 0 { self.onlookers(&[by, id]) } else { vec![] };
            seen.retain(|w| *w != by && *w != id);
            found.push((What::Who(id), line, s, by, seen, p, turn));
        }
        for (what, line, s, by, seen, p, turn) in found {
            let mut m = std::mem::take(&mut self.soc.works.mills[k]);
            let n = m.thrown(&mut self.soc, what, Spot::On { line, s });
            let c = f.lines[line as usize].t.at(s).0;
            if let Some(q) = m.load_mut(n) {
                (q.hand, q.seen_by, q.turn, q.seen_to) = (by, seen, turn, 31);
                q.off = [(p.x - c.x).clamp(-0.4, 0.4), 0.0, (p.z - c.z).clamp(-0.4, 0.4)];
            }
            self.soc.works.mills[k] = m;
            self.events.push(Event::Sound { name: "knock", at: p, loud: 0.3 });
        }
        let _ = l;
    }
    /// They stand on their mark, or are on the way to it. Nobody holds them. They have been told to.
    fn stands_there(&mut self, id: Id, g: Grip, dt: f32) {
        let long = self.soc.p(id).droid.as_deref().map(collar);
        let Some(a) = self.get_mut(id) else { return };
        let long = a.dangle.or(long).unwrap_or(1.5);
        let to = g.at.transform_point3(Vec3::NEG_Y * long);
        let v = (to - a.pos) / dt.max(1e-3);
        let far = v.length() > 9.0;
        let flat = Vec3::new(v.x, 0.0, v.z);
        let look = g.at.transform_vector3(Vec3::NEG_Z);
        let yaw = if !far && flat.length() > 0.3 { view::yaw_along(flat) } else { (-look.x).atan2(-look.z) };
        let turn = (yaw - a.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        a.yaw += if far { turn } else { turn.clamp(-3.4 * dt, 3.4 * dt) };
        (a.pos, a.vel, a.bearing) = (to, if far { Vec3::ZERO } else { flat }, a.yaw);
        (a.stance, a.seat, a.lie, a.grip, a.dangle, a.anchored) = (Stance::Stand, 0.0, None, None, Some(long), true);
        self.soc.p_mut(id).at = to.into();
    }
    /// They are where the plant has them, to a hair, and held as it holds them.
    pub(in crate::life) fn hangs_there(&mut self, id: Id, g: Grip) {
        let Some(d) = self.soc.p(id).droid.as_deref() else { return };
        let trunk = d.torso.is_some();
        // (a machine says where the middle of a cube is; whoever is in it is where its underside is)
        let g = d.press.as_ref().map_or(g, |q| Grip { at: q.press.under(&g.at), ..g });
        let Some(a) = self.get(id) else { return };
        // (from the end of the neck to the soles, which is asked for once)
        let long = if trunk { a.dangle.unwrap_or_else(|| collar(d)) } else { 0.0 };
        let was = a.lie.map_or(g.at.translation, |m| m.translation);
        let v = Vec3::from(g.at.translation - was) / 0.05;
        self.sits_on(id, g.at, if v.length() < 14.0 { v } else { Vec3::ZERO }, g.at.translation.y - long - 1.0);
        let Some(a) = self.get_mut(id) else { return };
        a.dangle = trunk.then_some(long);
        if a.lay.is_none() {
            let f = g.at.transform_vector3(Vec3::NEG_Z);
            let yaw = if f.x.hypot(f.z) > 0.2 { (-f.x).atan2(-f.z) } else { a.yaw };
            (a.pos, a.yaw, a.bearing) = (g.at.transform_point3(Vec3::NEG_Y * long), yaw, yaw);
            (a.stance, a.seat, a.grip) = (Stance::Hang, 0.0, trunk.then_some(g.held));
        }
        let at = a.pos;
        self.soc.p_mut(id).at = at.into();
    }
    /// The forty of them, who go round. (They sit in it like anybody in a rack: only that the rack turns.)
    fn in_the_choir(&mut self, q: &view::Picture) {
        for s in q.floor.all(crate::world::props::p::CHOIR) {
            let st = &q.floor.stands[s];
            let j = q.joints(s, 0.0);
            for (place, id) in self.soc.whoever_is_in(st.q.id) {
                if !self.at.contains_key(&id) {
                    continue;
                }
                if let Some(g) = (st.rig.hold)(&j.0, &j.1, place) {
                    let m = st.at * Affine3A { translation: g.at.translation / 32.0, ..g.at };
                    self.sits_on(id, m, Vec3::ZERO, m.translation.y - 0.3);
                }
            }
        }
    }
    /// What every machine has to know besides its own business: who stands before it, who in it is speaking, and where they look.
    fn cues_of(&self, k: usize, f: &Floor) -> Vec<Cue> {
        let m = &self.soc.works.mills[k];
        // (whoever waits on the first of the marks is the next)
        let next = f.all(kinds::WAIT_MARK).find(|i| m.loads.iter().any(|l| matches!(l.spot, Spot::Kept { st, .. } if st as usize == *i)));
        (0..f.stands.len()).map(|i| {
            let mut c = m.cue(f, i);
            let st = &f.stands[i];
            let at = Vec3::from(st.at.translation);
            if (at - self.you.pos).length() > 30.0 {
                return c;
            }
            c.now = self.time;
            // whoever is nearest, on that floor, and is not in anything themselves
            let near = self.near(at + Vec3::Y, 9.0).filter(|s| !s.kept && (s.pos.y - at.y).abs() < 3.0 && !matches!(s.stance, Stance::Hang)).min_by(|a, b| (a.pos - at).length_squared().total_cmp(&(b.pos - at).length_squared()));
            c.eye = near.map(|s| st.own(s.eye));
            if let Some(a) = m.whoever_is_in(i).and_then(|id| self.get(id)) {
                c.voice = a.say.as_ref().map_or(0.0, |l| if l.t < l.secs - 0.25 { l.loud } else { 0.0 });
                c.look = Some(st.own(a.gaze));
                let fear = passion::felt(self.soc.p(a.id), &a.heat).fear;
                if let Some(l) = &mut c.load { l.fear = l.fear.max(fear) }
                c.seats[0] = Sitter { here: true, awake: c.load.map_or(0.0, |l| l.awake as u8 as f32), voice: c.voice, fear };
            }
            if st.q.kind == kinds::WAIT_MARK {
                let who = m.loads.iter().filter(|l| matches!(l.spot, Spot::Kept { st, .. } if st as usize == i)).find_map(|l| l.what.who());
                if let Some(id) = who {
                    c.seats[0] = Sitter { here: true, awake: self.soc.p(id).wakeful() as u8 as f32, voice: 0.0, fear: self.soc.p(id).mood.fear };
                    c.full = (next == Some(i)) as u8 as f32;
                }
            }
            if st.rig.places > 0 {
                for (p, id) in self.soc.whoever_is_in(st.q.id).into_iter().filter(|q| q.0 < 40) {
                    let Some(a) = self.get(id) else { continue };
                    let voice = a.say.as_ref().map_or(0.0, |l| if l.t < l.secs - 0.25 { l.loud } else { 0.0 });
                    c.voice = c.voice.max(voice);
                    if let Some(s) = c.seats.get_mut(p as usize) {
                        *s = Sitter { here: true, awake: self.soc.p(id).wakeful() as u8 as f32, voice, fear: self.soc.p(id).mood.fear };
                    }
                }
            }
            c
        }).collect()
    }

    /// The sounds of it, each at its moment; and who turns round for them.
    fn what_is_heard(&mut self, l: Place, k: usize, f: &Floor) {
        let ear = self.you.eye;
        let mut out: Vec<Event> = vec![];
        for (i, st) in f.stands.iter().enumerate() {
            let q = &self.soc.works.mills[k].stations[i];
            let now = (q.i, if q.idle() { -1.0 } else { q.t / q.beat().secs.max(0.05) });
            let was = self.plants.was.insert((l, i as u8), now);
            if q.idle() || Vec3::from(st.at.translation).distance(ear) > 40.0 {
                continue;
            }
            // (from where it was a tick ago; from the beginning, if it is a new one)
            let from = match was { Some((i, t)) if i == now.0 && t >= 0.0 => t, _ => -1e-3 };
            for h in (st.rig.heard)(&q.beat()).iter().filter(|h| h.0 > from && h.0 <= now.1) {
                let c = self.soc.works.mills[k].cue(f, i);
                let at = q.hands.iter().enumerate().find(|h| *h.1 != 0).and_then(|(h, _)| (st.rig.hold)(&c, &st.rig.posed(&c), h as u8)).map_or(st.out(Vec3::Y * 40.0), |g| st.out(g.at.translation.into()));
                out.push(Event::Sound { name: h.1, at, loud: h.2 * q.run });
            }
        }
        self.events.extend(out);
    }

    /// Whoever it is being done to says something to it, if there is anything left to say it with; and so does whoever hangs behind them, and sees it.
    fn what_is_said(&mut self, l: Place, k: usize, f: &Floor, dt: f32) {
        self.plants.spoke -= dt;
        let news = std::mem::take(&mut self.soc.works.mills[k].news);
        for n in news {
            match n {
                News::Beat { st, .. } => {
                    let m = &self.soc.works.mills[k];
                    let touch = (f.stands[st as usize].rig.feels)(&m.stations[st as usize].beat());
                    // (whoever it is may be in its other hand by now: that is where a head is when it has come off)
                    let Some(id) = m.whoever_is_in(st as usize) else {
                        // (nobody is in there. It is only work, and one of them says so, once in a while)
                        if matches!(touch, Touch::Taken | Touch::Looked) && self.plants.spoke <= 0.0 && self.rng.chance(0.12) {
                            if let Some(by) = self.at_the_lever(l, st as usize, f.stands[st as usize].out(Vec3::Y * 60.0)) {
                                if self.gloats(by, hands::NOBODY_IN, None, 0.45) { self.plants.spoke = 3.0 }
                            }
                        }
                        continue;
                    };
                    if touch == Touch::Nothing || !self.at.contains_key(&id) || !self.soc.p(id).wakeful() {
                        continue;
                    }
                    let at = f.stands[st as usize].out(Vec3::Y * 60.0);
                    // ---- they look at what it is that has hold of them
                    let work = self.soc.works.mills[k].cue(f, st as usize);
                    let _ = work;
                    self.mail.push((id, Msg::Look { at: at + Vec3::Y * 0.6, who: 0, pull: 0.7 }));
                    if let Some(a) = self.get_mut(id) {
                        a.feel("fear", 0.45 * flow::harm(touch));
                    }
                    let loud = 0.35 + 0.6 * flow::harm(touch);
                    // ---- whoever minds the machine has a word for it, and is answered
                    let crew = self.at_the_lever(l, st as usize, at);
                    let mut r = crate::rng::Rng::new(crate::rng::hash(self.soc.seed, &[id as i64, (self.time * 10.0) as i64, 0x5A1D]));
                    let mut late = 0.0;
                    if let (Some(by), Some(g), true) = (crew, hands::worth_a_word(touch), self.plants.spoke <= 0.6 && r.chance(0.55)) {
                        // (somebody has got away before, and they have not forgotten it either)
                        let g = if self.has_got_away(id) { hands::once_more(g) } else { g };
                        if self.gloats_about(by, g, Some(id), Some(id), hands::of_what(touch), 0.5) {
                            late = 2.4;
                            self.plants.spoke = self.plants.spoke.max(3.0);
                        }
                    }
                    if (self.plants.spoke <= 0.0 || late > 0.0) && r.chance(0.35 + 0.6 * flow::harm(touch)) {
                        if let Some(text) = super::super::gloat::pleads(&self.soc, id, touch, &mut r) {
                            self.plants.last = Some(text.clone());
                            self.plants.spoke = late + 1.6 + 0.05 * text.len() as f32;
                            if late > 0.0 { self.mail.push((id, Msg::Later { from: crew.unwrap_or(0), text, secs: late })) } else { self.says_aloud(id, 0, text, loud) }
                        }
                    }
                    // ---- and whoever sees it
                    if seen_from_afar(touch) {
                        self.noises.push(Noise { at, loud: 1.4 * loud, by: id, dire: true, plea: Plea::None });
                        self.is_seen_by_the_others(l, k, id, touch, at, &mut r);
                    }
                }
                // (that was the last of somebody)
                News::Did { st, who } if who != 0 && !self.soc.p(who).alive() => {
                    let at = f.stands[st as usize].out(Vec3::Y * 60.0);
                    if let Some(by) = self.at_the_lever(l, st as usize, at).or_else(|| self.nearest_of_them(l, at, 9.0)) {
                        if self.gloats_about(by, hands::DONE, None, Some(who), None, 0.55) { self.plants.spoke = 3.4 }
                    }
                    // (what there is of them now is gravel, or metal, or a block with nobody in it, and is drawn as that)
                    self.gone_for_good(who);
                }
                News::Halted { st } | News::Started { st } => {
                    let on = matches!(n, News::Started { .. });
                    let stuck = st.is_some_and(|q| self.soc.works.mills[k].stations[q as usize].halt.is_some_and(|h| h.why == Why::Jam));
                    let at = st.map_or_else(|| self.near_you(f), |k| f.stands[k as usize].out(Vec3::Y * 50.0));
                    self.events.push(Event::Sound { name: if on { "hydraulic" } else { "klaxon" }, at, loud: 0.6 });
                    // (whoever of them is nearest has something to say about it, to whoever did it)
                    if let Some(by) = self.nearest_of_them(l, at, 26.0) {
                        if self.gloats(by, if on { hands::RESTARTS } else if stuck { hands::STUCK } else { hands::STOPPED }, None, 0.85) { self.plants.spoke = 3.2 }
                    }
                }
                News::Brought { who, by: YOU } => {
                    let given = self.soc.p(who).given.clone();
                    let whole = self.soc.p(who).droid.as_ref().is_some_and(|d| d.go() != crate::droid::Go::Not);
                    self.toast(Tone::Gift, if whole { format!("{given} is let down, and stands there, and looks at the door, and then at you.") } else { format!("{given} has come up. {}", if matches!(self.soc.p(who).droid.as_ref().map(|d| d.berth), Some(Berth::Set(..))) { "They are on the rack in the shop." } else { "There was no room on the racks. They have been put down by the door." }) });
                    if let Some(a) = self.get_mut(who).filter(|_| whole) { a.react = React::Follow { who: YOU } }
                }
                _ => {}
            }
        }
    }
    fn near_you(&self, f: &Floor) -> Vec3 {
        f.stands.iter().map(|s| Vec3::from(s.at.translation)).min_by(|a, b| a.distance(self.you.pos).total_cmp(&b.distance(self.you.pos))).unwrap_or(self.you.pos)
    }
    /// Those behind them on the rail, those in the choir who can see so far, and anybody who happens to stand there.
    fn is_seen_by_the_others(&mut self, l: Place, k: usize, id: Id, touch: Touch, at: Vec3, r: &mut crate::rng::Rng) {
        let _ = (l, k);
        let near: Vec<Id> = self.near(at, 13.0).filter(|s| s.id != id && s.id != YOU && (s.pos.y - at.y).abs() < 6.0).map(|s| s.id).collect();
        for w in near {
            if !self.soc.p(w).alive() || self.soc.p(w).made() && !self.soc.p(w).wakeful() {
                continue;
            }
            self.mail.push((w, Msg::Look { at, who: id, pull: 1.2 }));
            if super::super::gloat::cruel(self.soc.p(w)) {
                if let Some(a) = self.get_mut(w) { a.feel("joy", 0.35) }
                continue;
            }
            let hung = matches!(self.soc.p(w).droid.as_ref().map(|d| d.berth), Some(Berth::Line(_)));
            let k = flow::harm(touch) * if hung { 0.55 } else { 0.3 };
            if let Some(a) = self.get_mut(w) {
                a.feel("fear", k);
                a.feel("sadness", 0.5 * k);
            }
            if hung && self.plants.spoke <= 0.0 && r.chance(0.25) {
                if let Some(text) = super::super::gloat::sees_it(&self.soc, w, id, touch, r) {
                    self.plants.spoke = 1.8 + 0.05 * text.len() as f32;
                    self.says_aloud(w, id, text, 0.5);
                }
            }
        }
    }
    pub(in crate::life) fn says_aloud(&mut self, id: Id, to: Id, text: String, loud: f32) {
        let Some(i) = self.at.get(&id).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.speak(&mut a, to, text, loud);
        self.live[i] = Some(a);
    }
}
// ---------------------------------------------------------------------------------------- the bodies that nobody is in

/// Whoever draws people goes by their numbers. These are nobody, and have numbers that nobody will ever have.
pub const NOBODY: Id = 1 << 30;

/// One of them as whoever draws people wants it: hung by the neck, as heavy as it is, and dark.
pub fn husk(l: &Load, d: &Droid, g: &Grip) -> Puppet {
    let trunk = d.torso.is_some() && d.press.is_none();
    let long = if trunk { collar(d) } else { 0.0 };
    let f = g.at.transform_vector3(Vec3::NEG_Z);
    let yaw = (-f.x).atan2(-f.z);
    let at = g.at.transform_point3(Vec3::NEG_Y * long);
    let make = crate::anim::servo::Make::of(d, &Cast::plain());
    Puppet {
        id: NOBODY | l.id, key: d.key() ^ l.seed as u64, pos: at, yaw, vel: Vec3::ZERO, stance: Stance::Hang, act: crate::anim::Act::None, rate: 1.0, tgt: None, gaze: Vec3::from(g.at.translation) + f * 1.2 - Vec3::Y * 2.4,
        mood: Default::default(), signs: Signs { light: 0.0, ..Signs::default() }, talk: 0.0, hurt: [0.0; 6], shock: 0.0, seat: 0.0, bearing: yaw, hold: [0; 2], tall: long.max(0.3), ride: None, arm: None, slung: [None; 2], reel: None,
        woe: Default::default(), lie: Some(d.press.as_ref().map_or(g.at, |q| q.press.under(&g.at))), make: Some(crate::anim::servo::Make { grip: trunk.then_some(g.held), ..make }),
    }
}
/// And what it looks like.
pub fn husk_look(d: &Droid, seed: u32) -> crate::body::build::PersonLook {
    let c = Cast::plain();
    crate::body::build::PersonLook {
        pheno: d.model().build.person(c.size), cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed: seed as u64, makeup: 0.0,
        marks: vec![], severed: vec![], guise: None, droid: Some(Arc::new(Figure::of(d, c, 0.0))),
    }
}

/// From the end of the neck to the soles, metres.
fn collar(d: &Droid) -> f32 {
    let s = Figure::of(d, Cast::plain(), 1.0).shape();
    (s.chin - 0.55 * s.head_h / 12.6 + 1.0) / 32.0
}
