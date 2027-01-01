//! The desks of a nest. They were not made for hands like ours; but there is a pane on each with signs that move, a lever, and three things that turn, and anybody who watches for a while finds out what they do.
//!
//! What can be set for one machine: whether it goes, how fast, and which way round. And because every desk hangs on the same cords as all the others, everything that concerns the whole house can be set from any of them:
//! how fast it all goes, the rail, which way that goes, how many are to be made into what, how the lamps burn, how calm the heart is kept, whom the doors let through. What the house wants is not asked again by anybody
//! until somebody of theirs notices that it is not what it was ([`Stage::it_has_a_sign`]).

use super::{At, Form, Works};
use crate::civ::own::nest::plan;
use crate::life::person::{Id, PLAYER};
use crate::life::stage::Stage;
use bloom_mill::nest::score;

/// Something on a desk that turns: what it is called there, its least and its most, and what it is for.
pub const DIALS: [(&str, f32, f32, &str); 7] = [
    ("pace", 0.0, 2.0, "How fast everything goes"),
    ("rail", -2.0, 2.0, "How fast the rail goes, and which way round"),
    ("care", 0.0, 1.0, "How it deals with those it has: as with coal, or as with something that is not to be had again"),
    ("belt", 0.0, 2.0, "How fast the belt goes that the stones drop on"),
    ("glow", 0.0, 1.4, "How bright the lamps are"),
    ("calm", 0.0, 1.0, "How calm the heart is kept: the calmer it is the slower everything goes"),
    ("doors", 0.0, 2.0, "Whom the doors open for: those they know, everybody, nobody"),
];

impl Stage {
    /// Something is set on a desk: one of the dials by its name; `want.` and a form, how many of it there are to be, 0 .. 1; `run.`, `turn.` or `back.` and a machine. Says what could not be done, if something could not.
    pub fn nest_set(&mut self, nest: u16, key: &str, v: f32) -> Result<(), String> {
        let here = self.soc.nest_room(nest).map(|r| r.inverse().transform_point3(self.you.pos)).ok_or("There is no nest there.")?;
        let Some(n) = self.soc.nest_mut(nest) else { return Err("There is no nest there.".into()) };
        let of = |s: &str| Works::ALL.into_iter().find(|w| w.name() == s).ok_or("There is no such machine.".to_string());
        if let Some(f) = key.strip_prefix("want.") {
            let Some(f) = Form::ALL.into_iter().find(|q| q.name() == f) else { return Err("Nobody is made into that here.".into()) };
            n.desk.want[f as usize] = v.clamp(0.0, 1.0);
            return Ok(());
        }
        if let Some(w) = key.strip_prefix("run.") { let w = of(w)?; self.nest_switch(nest, w, v > 0.5); return Ok(()); }
        if let Some(w) = key.strip_prefix("turn.") { let w = of(w)?; n.benches[w as usize].pace = v.clamp(0.2, 2.0); return Ok(()); }
        if let Some(w) = key.strip_prefix("back.") {
            // ---- whoever is in it comes out of it the way they went in, and is not hung up again
            let w = of(w)?;
            let b = &mut n.benches[w as usize];
            let Some(id) = b.who else { return Err("There is nobody in it.".into()) };
            if matches!(w, Works::Count | Works::Table | Works::Hang | Works::Let) { return Err("That one only goes one way. It has nothing to take back.".into()) }
            (b.back, b.on) = (true, true);
            n.held_mut(id).out = true;
            self.it_has_a_sign(nest, PLAYER, here, 0.12);
            return Ok(());
        }
        let Some(d) = DIALS.iter().find(|d| d.0 == key) else { return Err("There is nothing like that on it.".into()) };
        let v = v.clamp(d.1, d.2);
        let q = &mut n.desk;
        let was = match key { "pace" => std::mem::replace(&mut q.pace, v), "rail" => std::mem::replace(&mut q.rail, v), "care" => std::mem::replace(&mut q.care, v), "belt" => std::mem::replace(&mut q.belt, v), "glow" => std::mem::replace(&mut q.glow, v), "calm" => std::mem::replace(&mut q.calm, v), _ => std::mem::replace(&mut q.doors, v.round() as u8) as f32 };
        // (nobody notices that somebody has turned something a hair's breadth. If the light goes out, everybody does)
        if matches!(key, "glow" | "rail" | "pace") && (was - v).abs() > 0.6 { self.it_has_a_sign(nest, PLAYER, here, 0.05); }
        Ok(())
    }
    /// Somebody is to stay as she is, or is to be let alone no longer.
    pub fn nest_keeps(&mut self, nest: u16, id: Id, on: bool) {
        if let Some(h) = self.soc.nest_mut(nest).and_then(|n| n.held.get_mut(&id)) { h.kept = on; }
    }
    /// Somebody who hangs on the rail is to be taken down at the next arch under the stair, and undone, and let go.
    pub fn nest_takes_down(&mut self, nest: u16, id: Id) -> bool {
        let Some(n) = self.soc.nest_mut(nest) else { return false };
        let Some(h) = n.held.get_mut(&id) else { return false };
        match h.at {
            At::Rack(_) => { (h.out, h.next) = (true, None); true }
            At::Seat(..) | At::On(_) => self.is_to_be_undone(nest, id),
            _ => false,
        }
    }
    /// How long until whoever hangs on the rail comes by the place where she can be taken down, seconds.
    pub fn nest_wait(&self, nest: u16, id: Id) -> Option<f32> {
        let n = self.soc.nest(nest)?;
        let At::Rack(k) = n.held.get(&id)?.at else { return None };
        let l = plan();
        let hook = l.stand(Works::Let)?.hook?;
        let v = n.rail_goes();
        if v.abs() < 0.02 { return None }
        let far = (hook - n.rack_at(k, 0.0)).rem_euclid(l.long);
        Some(if v > 0.0 { far / v } else { (l.long - far) / -v })
    }
    /// So far has whatever is in a machine got: what it is doing with whom, 0 .. 1, and whether it has closed.
    pub fn nest_far(&self, nest: u16, w: Works) -> Option<(Id, f32, bool)> {
        let b = self.soc.nest(nest)?.benches[w as usize];
        Some((b.who?, b.t, b.t > score::WORK.0))
    }
}
