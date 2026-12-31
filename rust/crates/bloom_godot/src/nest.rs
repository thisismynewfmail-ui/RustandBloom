//! What the interface asks about cuckoos and their nests, and what it can do to them from above (F6).

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::civ::own::nest::plan;
use bloom_core::life::nest::{words, Caste};
use bloom_core::life::person::Id;
use godot::prelude::*;

#[godot_api(secondary)]
impl BloomWorld {
    /// The nine sorts there are.
    #[func]
    fn cuckoo_castes() -> PackedStringArray {
        Caste::ALL.iter().map(|c| GString::from(c.name())).collect::<Vec<_>>().into()
    }
    /// One of them, set down here: `caste` by its name, and with a man's face on if so wished. Nought: there is no such sort.
    #[func]
    fn cuckoo_here(&self, caste: GString, masked: bool, at: Vector3) -> i64 {
        let Some(c) = Caste::ALL.into_iter().find(|c| c.name() == caste.to_string()) else { return 0 };
        self.stage(|st| {
            let here = st.soc.land.map_at(at.x as i32, at.z as i32).map(|t| t.place);
            let nest = here.unwrap_or_else(|| { let p = conv::g3(at); st.soc.land.history.places.iter().min_by_key(|s| ((s.x as f32 - p.x).powi(2) + (s.z as f32 - p.z).powi(2)) as i64).map_or(0, |s| s.id) });
            let mut r = st.rng.fork("cuckoo");
            let id = st.soc.hatch(c, nest, conv::g3(at).into(), &mut r);
            if masked { if let Some(of) = st.soc.face_for(nest) { st.soc.puts_on(id, of); } }
            st.soc.next(id);
            st.put_here(id, conv::g3(at));
            id as i64
        }).unwrap_or(0)
    }
    /// A face put on, or taken off.
    #[func]
    fn cuckoo_mask(&self, id: i64, on: bool) -> bool {
        self.stage(|st| {
            let id = id as Id;
            let town = st.soc.p(id).town;
            let ok = if on { st.soc.face_for(town).is_some_and(|of| st.soc.puts_on(id, of)) } else { st.soc.takes_off(id) };
            let k = st.soc.p(id).look_key();
            if let Some(a) = st.get_mut(id) { a.look_key = k }
            ok
        }).unwrap_or(false)
    }
}

/// Nests, as the interface asks for them.
#[godot_api(secondary)]
impl BloomWorld {
    /// Every nest there is: its number as a place, what it is called, where, how many it has and has room for, and where its gate is.
    #[func]
    fn nests(&self) -> VarArray {
        self.stage(|st| st.soc.nests.iter().map(|n| {
            let p = &st.soc.land.history.places[n.town as usize];
            let gate = st.soc.nest_place(n.town, glam::Vec3::new(48.0, 1.0, -6.0));
            vdict! { "id" => n.town as i64, "name" => p.name.as_str(), "at" => conv::v3(st.soc.nest_place(n.town, glam::Vec3::new(48.0, 1.0, 48.0))), "gate" => conv::v3(gate), "held" => n.held.len() as i64, "room" => plan().room() as i64, "own" => st.soc.towns[n.town as usize].folk.iter().filter(|i| st.soc.p(**i).hatched()).count() as i64 }.to_variant()
        }).collect()).unwrap_or_default()
    }
    /// From a nest's own room into the world (`civ/own/nest/numbers.rs`: x to the right, z away from the gate, y up from the yard).
    #[func]
    fn nest_spot(&self, nest: i64, at: Vector3) -> Vector3 {
        self.stage(|st| conv::v3(st.soc.nest_place(nest as u16, conv::g3(at)))).unwrap_or(at)
    }
    /// One comes down near the town that is nearest to a spot, so many metres beyond its last houses; `full` 0 .. 1. Its number, or nought and why not.
    #[func]
    fn nest_comes(&self, at: Vector3, full: f64) -> VarDictionary {
        self.stage(|st| {
            let p = conv::g3(at);
            let near = st.soc.land.history.living().filter(|s| s.culture < 9 && !s.kept() && st.soc.towns[s.id as usize].folk.len() > 6).min_by_key(|s| ((s.x as f32 - p.x).powi(2) + (s.z as f32 - p.z).powi(2)) as i64).map(|s| s.id);
            let Some(near) = near else { return vdict! { "why" => "There is nobody anywhere near." } };
            match st.a_nest_comes(near, full as f32, p) {
                Some(id) => vdict! { "id" => id as i64, "name" => st.soc.land.history.places[id as usize].name.as_str(), "near" => st.soc.land.history.places[near as usize].name.as_str() },
                None => vdict! { "why" => "There is no dry and level piece of ground out of sight of that town." },
            }
        }).unwrap_or_default()
    }
    /// Everybody a nest has: who, what they are there, and where.
    #[func]
    fn nest_has(&self, nest: i64) -> VarArray {
        self.stage(|st| {
            let Some(n) = st.soc.nest(nest as u16) else { return VarArray::new() };
            n.held.iter().map(|(id, h)| {
                let at = st.soc.nest_seat(nest as u16, *id, 0.0).map_or(glam::Vec3::ZERO, |s| s.at);
                vdict! { "id" => *id as i64, "name" => st.soc.p(*id).name().as_str(), "is" => words::plate(n, h).as_str(), "form" => h.form.map_or("", |f| f.name()), "wear" => h.wear, "at" => conv::v3(at) }.to_variant()
            }).collect()
        }).unwrap_or_default()
    }
    /// It goes on for so many seconds at once, as if one had been away.
    #[func]
    fn nest_goes_on(&self, nest: i64, secs: f64) {
        self.stage(|st| st.soc.nest_goes_on(nest as u16, secs as f32));
    }
}
