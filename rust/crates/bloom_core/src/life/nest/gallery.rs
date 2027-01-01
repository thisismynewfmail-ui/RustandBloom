//! The gallery of a nest: a loft with display stands in it, and somebody over most of them, for whoever has done with the day and wants something to look at.
//!
//! They are the same plates that one has one of in one's own bag, with the same dials ([`DIALS`]), and the page that opens on one of these is the same page (`life/stand.rs`). No two of them are set alike ([`Setting::by_chance`]), and they do not
//! stay as they are either: whoever comes to look has a taste of its own ([`tastes`]), and now and then turns something a little nearer to that ([`Stage::turns_something`]). Whoever hangs there feels it, and knows whose hand it was.
//!
//! How a plate is set belongs to the plate, and not to whoever is over it ([`Nest::plates`]). They are let into the floor: one can turn every dial, read what is written there and write something else, and let her down; but one cannot carry one
//! off, and nobody goes up there whom the house has not brought.

use super::held::Holds;
use super::{Form, Nest};
use crate::anim::Stance;
use crate::civ::own::nest::plan;
use crate::life::hands::Then;
use crate::anim::Act;
use crate::life::live::{yaw_of, Live};
use crate::life::person::Id;
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::stand::{is_stand, Setting, Standing, DIALS, PLATE};
use crate::rng::{hash, Rng};
use crate::world::props::Prop;
use glam::{Affine3A, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// One of the plates: how it is set, and how far round, how fast and how high whoever is over it is by now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plate {
    pub set: Setting,
    pub round: f32,
    pub pace: f32,
    pub up: f32,
}
/// (furniture has numbers of its own, from below: these come from above)
const THEIRS: u32 = 0xC000_0000;
/// So far off one sees anything of them.
const FAR: f32 = 60.0;
/// Why nobody goes up there.
pub const NOT_YOURS: &str = "The plate is let into the floor. It takes nobody whom the house has not brought to it.";

/// How one of them would have it.
pub fn tastes(who: Id) -> Setting {
    Setting::by_chance(&mut Rng::new(hash(who as u64, &[0x7A57E])))
}

impl Nest {
    /// As many as there are places for them, and each set otherwise.
    pub(super) fn sets_its_plates(&mut self) {
        for k in self.plates.len()..plan().seats(Form::Shown).len() {
            let set = Setting::by_chance(&mut Rng::new(hash(self.town as u64, &[0x9A11, k as i64])));
            self.plates.push(Plate { up: set.high, pace: set.spin, set, ..Default::default() });
        }
    }
    /// Once a step they go round, and get to where they are to be, as over anybody's stand.
    pub(super) fn plates_turn(&mut self, dt: f32) {
        self.sets_its_plates();
        for k in 0..self.plates.len() {
            let full = self.in_seat(Form::Shown, k as u16).is_some();
            let p = &mut self.plates[k];
            if !full { (p.pace, p.up) = (0.0, 0.0); continue }
            p.pace += (p.set.spin - p.pace).clamp(-14.0 * dt, 14.0 * dt);
            p.round = (p.round + p.pace * dt).rem_euclid(360.0);
            p.up += (p.set.high - p.up).clamp(-0.55 * dt, 0.55 * dt);
        }
    }
    /// How whoever is over one of them is held, so many seconds from now, in the nest's own room.
    pub(super) fn over(&self, k: u16, wear: f32, ahead: f32) -> Option<Holds> {
        let seat = *plan().seats(Form::Shown).get(k as usize)?;
        let p = self.plates.get(k as usize).cloned().unwrap_or_default();
        let (t, own) = ((self.time + ahead as f64) as f32, k as f32 * 1.7);
        let bob = p.set.bob * ((t * 0.9 + own).sin() * 0.7 + (t * 0.43 + own).sin() * 0.3);
        let at = seat * Affine3A::from_translation(Vec3::Y * (PLATE + p.up + bob)) * Affine3A::from_quat(Quat::from_rotation_y((p.round + p.pace * ahead).to_radians()));
        let (strain, ache) = p.set.strain();
        Some(Holds { at, how: p.set.fastened(), stance: Stance::Held, strain: (0.12 + 0.88 * strain + 0.3 * wear).clamp(0.0, 1.0), ache, hushed: p.set.hush, damps: p.set.calm })
    }
}

impl Society {
    /// One of a nest's plates, written down as one's own would be.
    pub(in crate::life) fn their_standing(&self, nest: u16, k: u16, prop: u32) -> Option<Standing> {
        let n = self.nest(nest)?;
        let at = self.nest_room(nest)? * *plan().seats(Form::Shown).get(k as usize)?;
        let p = n.plates.get(k as usize).cloned().unwrap_or_default();
        let who = n.in_seat(Form::Shown, k);
        let since = who.and_then(|i| n.held.get(&i)).map_or(0.0, |h| self.clock.t - (n.time - h.since).max(0.0) * self.pace as f64);
        Some(Standing { prop, at: Vec3::from(at.translation).to_array(), yaw: yaw_of(at.transform_vector3(Vec3::NEG_Z)), set: p.set, who: who.unwrap_or(0), by: 0, since, round: p.round, pace: p.pace, up: p.up, before: 0 })
    }
    /// Whoever has come to look turns something, whether or not anybody sees it: which plate, what, and how far.
    pub(super) fn turned_by(&mut self, nest: u16, k: u16, who: Id, r: &mut Rng) -> Option<(&'static str, f32)> {
        let is = &self.nest(nest)?.plates.get(k as usize)?.set;
        let d = r.pick(DIALS);
        let (a, b) = (is.get(d.id)?, tastes(who).get(d.id)?);
        // (a switch is thrown or it is not; the rest is turned half of the way)
        let v = if d.step >= d.hi - d.lo { b } else { a + (b - a) * 0.5 };
        ((v - a).abs() >= d.step * 0.5).then_some((d.id, v))
    }
}

impl Stage {
    /// Is that one of a nest's plates? Which nest's, and the how manieth.
    pub fn plate_of_theirs(&self, q: &Prop) -> Option<(u16, u16)> {
        if !is_stand(q.kind) { return None }
        let nest = self.soc.nest_seen?;
        let p = self.soc.nest_room(nest)?.inverse().transform_point3(Vec3::from(q.pos));
        plan().seats(Form::Shown).iter().position(|s| Vec3::from(s.translation).distance(p) < 0.7).map(|k| (nest, k as u16))
    }
    /// What there is to be read off a stand, whosever it is.
    pub fn standing(&mut self, q: &Prop) -> Standing {
        self.plate_of_theirs(q).and_then(|(nest, k)| self.soc.their_standing(nest, k, q.id)).unwrap_or_else(|| self.soc.stand_of(q).clone())
    }
    /// Those of a nest that are to be seen from where one is.
    pub(in crate::life) fn their_stands(&self) -> Vec<Standing> {
        let Some(nest) = self.soc.nest_seen else { return vec![] };
        (0..plan().seats(Form::Shown).len() as u16).filter_map(|k| self.soc.their_standing(nest, k, THEIRS | (nest as u32) << 6 | k as u32)).filter(|s| Vec3::from(s.at).distance(self.you.pos) < FAR).collect()
    }
    /// A dial on one of them is turned.
    pub fn turns_their_dial(&mut self, nest: u16, k: u16, id: &str, v: f32, by: Id) -> Result<(), String> {
        let gone = || "It is not there any more.".to_string();
        let n = self.soc.nest_mut(nest).ok_or_else(gone)?;
        n.sets_its_plates();
        let who = n.in_seat(Form::Shown, k);
        let p = n.plates.get_mut(k as usize).ok_or_else(gone)?;
        let was = p.set.strain().0;
        if !p.set.set(id, v) { return Err("There is no such dial on it.".into()) }
        let is = p.set.strain().0;
        if let Some(who) = who { self.feels_the_change(who, by, was, is); }
        Ok(())
    }
    /// The field goes off, whosever stand it is, and whoever was in it comes down. What there is to be said about that; or why not.
    pub fn lets_them_down(&mut self, q: &Prop) -> Result<String, String> {
        let nobody = || "There is nobody in it.".to_string();
        let Some((nest, k)) = self.plate_of_theirs(q) else {
            let name = self.down_from_the_stand(q.id, crate::life::person::PLAYER).map(|i| self.soc.p(i).given.clone()).ok_or_else(nobody)?;
            return Ok(format!("The field goes out. {name} comes down."));
        };
        let who = self.soc.nest(nest).and_then(|n| n.in_seat(Form::Shown, k)).ok_or_else(nobody)?;
        Ok(match self.gets_her_out(who) { Then::Say(s) => s, _ => String::new() })
    }
    /// One of them stands before a plate and has it a little more as it likes it.
    pub(super) fn turns_something(&mut self, a: &mut Live, nest: u16, k: u8) {
        let Some((id, v)) = self.soc.turned_by(nest, k as u16, a.id, &mut a.rng) else { return };
        a.act = Act::Point;
        a.sub = a.rng.range(2.4, 4.0);
        let _ = self.turns_their_dial(nest, k as u16, id, v, a.id);
        self.events.push(Event::Sound { name: "nest.click", at: a.pos + Vec3::Y, loud: 0.5 });
    }
}
