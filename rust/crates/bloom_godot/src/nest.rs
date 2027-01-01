//! What the interface asks about cuckoos and their nests, and what it can do to them from above (F6).

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::civ::own::nest::plan;
use bloom_core::life::nest::{desk, words, At, Caste, Form, Works};
use bloom_core::life::person::Id;
use godot::prelude::*;

#[godot_api(secondary)]
impl BloomWorld {
    /// The nine sorts there are.
    #[func]
    fn cuckoo_castes() -> PackedStringArray {
        Caste::ALL.iter().map(|c| GString::from(c.name())).collect::<Vec<_>>().into()
    }
    /// What one of a sort is for.
    #[func]
    fn cuckoo_word(caste: GString) -> GString {
        Caste::ALL.into_iter().find(|c| c.name() == caste.to_string()).map_or("", |c| bloom_core::life::nest::words::caste(c)).into()
    }
    /// One of them, set down here: `caste` by its name, and with a man's face on if so wished. Nought: there is no such sort.
    #[func]
    fn cuckoo_here(&self, caste: GString, masked: bool, at: Vector3) -> i64 {
        let Some(c) = Caste::ALL.into_iter().find(|c| c.name() == caste.to_string()) else { return 0 };
        self.stage(|st| {
            // (of the nest that is nearest; and if there is none, of whatever place that is)
            let p = conv::g3(at);
            let near = |st: &bloom_core::life::stage::Stage, v: Vec<u16>| v.into_iter().min_by_key(|t| { let s = &st.soc.land.history.places[*t as usize]; ((s.x as f32 - p.x).powi(2) + (s.z as f32 - p.z).powi(2)) as i64 });
            let Some(nest) = near(st, st.soc.nests.iter().map(|n| n.town).collect()).or_else(|| near(st, st.soc.land.history.places.iter().map(|s| s.id).collect())) else { return 0 };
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
    /// Every nest there is: its number as a place, what it is called, where, how many it has and has room for, where its gate is, and what goes on in it, in a line each.
    #[func]
    fn nests(&self) -> VarArray {
        self.stage(|st| st.soc.nests.iter().map(|n| {
            let p = &st.soc.land.history.places[n.town as usize];
            let gate = st.soc.nest_place(n.town, glam::Vec3::new(48.0, 1.0, -6.0));
            let brood = st.soc.towns[n.town as usize].folk.iter().filter(|i| st.soc.p(**i).hatched() && st.soc.p(**i).alive()).count();
            let [does, knows] = words::in_a_line(&st.soc, n);
            vdict! { "id" => n.town as i64, "name" => p.name.as_str(), "at" => conv::v3(st.soc.nest_place(n.town, glam::Vec3::new(48.0, 1.0, 48.0))), "gate" => conv::v3(gate), "held" => n.held.len() as i64,
                "room" => plan().room() as i64, "brood" => brood as i64, "fetched" => n.tally.fetched as i64, "lost" => n.tally.lost as i64, "does" => does.as_str(), "knows" => knows.as_str() }.to_variant()
        }).collect()).unwrap_or_default()
    }
    /// Why somebody would not be fetched; nothing, if they would.
    #[func]
    fn nest_not(&self, id: i64) -> GString {
        self.stage(|st| GString::from(st.not_to_be_fetched(id as Id).unwrap_or_default().as_str())).unwrap_or_default()
    }
    /// Somebody is to be fetched by them, by name. What comes of it, in words.
    #[func]
    fn nest_fetch(&self, id: i64) -> VarDictionary {
        self.stage(|st| match st.have_fetched(id as Id) { Ok(t) => vdict! { "ok" => true, "text" => t.as_str() }, Err(t) => vdict! { "ok" => false, "text" => t.as_str() } }).unwrap_or_default()
    }
    /// Those who live there: who, of which caste, what each of them is about, where, and whether they are on the stage.
    #[func]
    fn nest_brood(&self, nest: i64) -> VarArray {
        self.stage(|st| {
            let v: Vec<Id> = st.soc.towns.get(nest as usize).map_or(vec![], |t| t.folk.iter().copied().filter(|i| st.soc.p(*i).hatched() && st.soc.p(*i).alive()).collect());
            v.into_iter().map(|id| {
                let p = st.soc.p(id);
                let c = p.cuckoo.as_deref();
                let to = st.soc.errands[id as usize].as_ref().map_or([0.0; 3], |e| e.to);
                vdict! { "id" => id as i64, "name" => p.name().as_str(), "caste" => c.map_or("", |c| c.caste.name()), "at" => conv::v3(st.get(id).map_or(st.soc.whereabouts(id).into(), |a| a.pos)), "to" => conv::v3(to.into()),
                    "does" => st.soc.status(id).as_str(), "duty" => format!("{:?}", c.map(|c| c.duty)).as_str(), "live" => st.get(id).is_some(), "out" => c.is_some_and(|c| c.out.is_some()) }.to_variant()
            }).collect()
        }).unwrap_or_default()
    }
    /// Do they take notice of the player?
    #[func]
    fn nest_minds_you(&self) -> bool {
        self.stage(|st| !st.soc.unseen()).unwrap_or(true)
    }
    /// They take no notice of the player from now on, or they do again; whoever has the player lets go.
    #[func]
    fn nest_lets_you_be(&self, on: bool) {
        self.stage(|st| st.let_you_be(on));
    }
    /// Somebody of theirs goes out, whatever the hour. What comes of it, in words.
    #[func]
    fn nest_sends(&self, nest: i64) -> GString {
        self.stage(|st| GString::from(st.soc.sends_somebody_out(nest as u16).as_str())).unwrap_or_default()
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
                vdict! { "id" => *id as i64, "name" => st.soc.p(*id).name().as_str(), "is" => words::plate(n, *id).as_str(), "form" => h.form.map_or("", |f| f.name()), "wear" => h.wear, "at" => conv::v3(at) }.to_variant()
            }).collect()
        }).unwrap_or_default()
    }
    /// All there is on the desk of a machine: what that is doing, with whom, what is set for the whole house, how it is with it, and everybody it has.
    #[func]
    fn nest_desk(&self, nest: i64, at: GString) -> VarDictionary {
        self.stage(|st| {
            let nest = nest as u16;
            let Some(n) = st.soc.nest(nest) else { return VarDictionary::new() };
            let l = plan();
            let machine = |w: Works| {
                let b = &n.benches[w as usize];
                let who = b.who.map(|id| (id, st.soc.p(id).given.clone()));
                vdict! { "id" => w.name(), "on" => b.on, "pace" => b.pace, "back" => b.back, "t" => b.t, "runs" => b.runs as i64, "who" => who.as_ref().map_or(0, |w| w.0) as i64, "name" => who.as_ref().map_or("", |w| w.1.as_str()),
                    "manned" => n.manned >> w as u32 & 1 == 1, "makes" => w.makes().map_or("", |f| f.name()), "one_way" => matches!(w, Works::Count | Works::Table | Works::Hang | Works::Let), "does" => words::does(w) }
            };
            let here = Works::ALL.into_iter().find(|w| w.name() == at.to_string()).unwrap_or(Works::Undo);
            let all: VarArray = Works::ALL.into_iter().map(|w| machine(w).to_variant()).collect();
            let dials: VarArray = desk::DIALS.iter().map(|(k, lo, hi, about)| {
                let d = &n.desk;
                let v = match *k { "pace" => d.pace, "rail" => d.rail, "care" => d.care, "belt" => d.belt, "glow" => d.glow, "calm" => d.calm, _ => d.doors as f32 };
                vdict! { "id" => *k, "lo" => *lo, "hi" => *hi, "v" => v, "about" => *about }.to_variant()
            }).collect();
            let forms: VarArray = Form::ALL.into_iter().filter(|f| !matches!(f, Form::Caged | Form::Celled)).map(|f| vdict! { "id" => f.name(), "want" => n.desk.want[f as usize], "have" => n.have(f) as i64, "room" => l.seats(f).len() as i64 }.to_variant()).collect();
            let s = &n.stock;
            let held: VarArray = n.held.iter().map(|(id, h)| {
                let p = st.soc.p(*id);
                let from = st.soc.land.history.places.get(h.from as usize).map_or(String::new(), |p| p.name.clone());
                let known = st.soc.p(bloom_core::life::person::PLAYER).tie(*id).is_some_and(|t| t.known > 0.1 || t.like.abs() > 0.1) || p.tie(bloom_core::life::person::PLAYER).is_some_and(|t| t.known > 0.1);
                vdict! { "id" => *id as i64, "name" => p.name().as_str(), "is" => words::plate(n, *id).as_str(), "wear" => h.wear, "from" => from.as_str(), "days" => (st.soc.clock.t - h.gone) / bloom_core::time::DAY, "out" => h.out, "kept" => h.kept,
                    "rail" => matches!(h.at, At::Rack(_)), "wait" => st.nest_wait(nest, *id).unwrap_or(-1.0), "loose" => h.at == At::Loose, "known" => known, "sort" => h.form.map_or("", |f| f.name()) }.to_variant()
            }).collect();
            vdict! { "nest" => nest as i64, "name" => st.soc.land.history.places[nest as usize].name.as_str(), "here" => &machine(here), "all" => &all, "dials" => &dials, "forms" => &forms, "held" => &held,
                "air" => s.air, "heat" => s.heat, "light" => s.light, "count" => s.count, "cord" => s.cord, "stones" => s.stones as i64, "quick" => n.quick(), "alarm" => n.alarm, "you" => n.sought.get(&bloom_core::life::person::PLAYER).map_or(0.0, |s| s.sure), "made" => n.tally.made as i64, "undone" => n.tally.undone as i64, "fetched" => n.tally.fetched as i64, "lost" => n.tally.lost as i64 }
        }).unwrap_or_default()
    }
    /// Something is set on a desk (`life/nest/desk.rs`). Nothing, or what stood in the way of it.
    #[func]
    fn nest_set(&self, nest: i64, key: GString, v: f64) -> GString {
        self.stage(|st| GString::from(st.nest_set(nest as u16, &key.to_string(), v as f32).err().unwrap_or_default().as_str())).unwrap_or_default()
    }
    /// Somebody is to be got out of whatever they are in: carried to the undoing, or taken off the rail at the next arch. False: that is no longer how it is with them.
    #[func]
    fn nest_takes_down(&self, nest: i64, id: i64) -> bool {
        self.stage(|st| st.nest_takes_down(nest as u16, id as Id)).unwrap_or(false)
    }
    /// Somebody is to stay as she is.
    #[func]
    fn nest_keeps(&self, nest: i64, id: i64, on: bool) {
        self.stage(|st| st.nest_keeps(nest as u16, id as Id, on));
    }
    /// What one hears of a nest, and of what they came in: `[on, once]`, `on` everything that goes on ([key, name, where, how loud, how high, how far it carries]), `once` what has just happened ([name, where, how loud]).
    #[func]
    fn nest_hears(&mut self) -> VarArray {
        let on: VarArray = self.nest_show.hums().into_iter().map(|(k, n, at, loud, high, far)| varray![k as i64, n, conv::v3(at), loud, high, far].to_variant()).collect();
        let once: VarArray = self.nest_show.happened().into_iter().map(|(n, at, loud)| varray![n, conv::v3(at), loud].to_variant()).collect();
        varray![&on, &once]
    }
    /// It goes on for so many seconds at once, as if one had been away.
    #[func]
    fn nest_goes_on(&self, nest: i64, secs: f64) {
        self.stage(|st| st.soc.nest_goes_on(nest as u16, secs as f32));
    }
}
