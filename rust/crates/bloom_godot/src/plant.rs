//! What the windows ask about a plant under a yard, and about whatever holds a head: what is at which machine, who is next, what can be asked of it; and what is ticked on the form at the counter.
//!
//! Nothing is decided here either (`life/mill/desk.rs`, `life/mill/verbs.rs`, `life/engine.rs`). What comes back as words is a whole sentence saying why not, and no words at all
//! means that it is done.

use crate::droids::{head_dict, lot_of, said};
use crate::world::BloomWorld;
use bloom_core::life::engine::Op;
use bloom_core::life::mill::desk::Which;
use bloom_core::life::mill::{tally, Fate};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::world::props::DEFS;
use godot::prelude::*;

/// What can be ticked, as the form has it; nothing, for whoever leaves that to the yard.
fn wish(w: &str) -> Option<Fate> {
    Some(match w { "whole" => Fate::Whole, "apart" => Fate::Apart, "remade" => Fate::Remade, "box" => Fate::Box, "hammer" => Fate::Hammer, "jaw" => Fate::Jaw, _ => return None })
}
fn which(st: i64) -> Which {
    match st { s if (0..200).contains(&s) => Which::Stand(s as u8), s if s >= 1000 => Which::Line((s - 1000) as u8), _ => Which::All }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ---- at the desk

    /// Everything that stands in a plant: `rows`, each `st calls says ways floor who name what keeps places way busy left halted jam heat full done asked`; `line`, whoever is on the way, in order; `halted
    /// pace metal`, the counts, and `crew`. Nothing, if there is none.
    #[func]
    fn plant(&self, lot: Vector2i) -> VarDictionary {
        let l = lot_of(lot);
        self.stage(|st| {
            let Some(b) = st.desk_of(l) else { return VarDictionary::new() };
            let rows: VarArray = b.rows.iter().map(|r| {
                let ways: VarArray = r.ways.iter().map(|w| vdict! { "calls" => w.0.as_str(), "says" => w.1.as_str() }.to_variant()).collect();
                let mut d = vdict! {
                    "st" => r.st as i64, "calls" => r.calls.as_str(), "says" => r.says.as_str(), "ways" => &ways, "floor" => r.floor as i64, "what" => r.what.as_str(), "keeps" => r.keeps as i64, "places" => r.places as i64,
                    "way" => r.way as i64, "busy" => r.busy, "left" => r.left, "halted" => r.halted, "jam" => r.jam, "heat" => r.heat, "full" => r.full, "done" => r.done as i64, "asked" => r.asked.map_or(-1, |a| a as i64), "name" => DEFS[r.kind as usize].name
                };
                if let Some((i, n)) = &r.who {
                    d.set("who", *i as i64);
                    d.set("given", n.as_str());
                }
                d.to_variant()
            }).collect();
            let line: VarArray = b.line.iter().map(|q| vdict! { "id" => q.0 as i64, "given" => q.1.as_str(), "where" => q.2.as_str(), "on" => q.3 }.to_variant()).collect();
            let crew: VarArray = b.crew.iter().map(|q| vdict! { "id" => q.0 as i64, "given" => q.1.as_str(), "at" => q.2.as_str() }.to_variant()).collect();
            let c = b.count;
            let name = st.soc.lots.get(&l).map_or("The yard".to_string(), |f| f.name.clone());
            vdict! {
                "name" => name.as_str(), "rows" => &rows, "line" => &line, "crew" => &crew, "halted" => b.halted, "pace" => b.pace, "metal" => b.metal,
                "came" => c[tally::IN] as i64, "apart" => c[tally::APART] as i64, "whole" => c[tally::WHOLE] as i64, "down" => c[tally::DOWN] as i64, "somebody" => c[tally::SOMEBODY] as i64, "remade" => c[tally::REMADE] as i64
            }
        })
        .unwrap_or_default()
    }
    /// The button: of one machine (by its `st`), or of all of it (below nought). Pressed again it goes on.
    #[func]
    fn plant_stop(&self, lot: Vector2i, st: i64) -> GString {
        said(self.stage(|s| s.stops_it(PLAYER, lot_of(lot), which(st)).map(|_| ())))
    }
    /// What it does with whatever comes next.
    #[func]
    fn plant_ask(&self, lot: Vector2i, st: i64, way: i64) -> GString {
        said(self.stage(|s| s.asks_of_it(PLAYER, lot_of(lot), st.clamp(0, 199) as u8, way.clamp(0, 20) as u8)))
    }
    /// Faster, or slower. How fast it goes then, 1 being as it was built.
    #[func]
    fn plant_pace(&self, lot: Vector2i, by: f64) -> f64 {
        self.stage(|s| s.sets_the_pace(lot_of(lot), by as f32).unwrap_or(1.0)).unwrap_or(1.0) as f64
    }
    /// The lever with the seal on it: whoever hangs on the rail goes down, whatever had been decided about them.
    #[func]
    fn plant_down(&self, lot: Vector2i) -> GString {
        said(self.stage(|s| s.sends_them_down(PLAYER, lot_of(lot)).map(|_| ())))
    }

    // ---- at the counter

    /// Somebody is handed over, for what is counted out for them. `wish` is what has been ticked: `whole apart remade box hammer jaw`, or nothing. `coins`, or `word`.
    #[func]
    fn yard_hand_in(&self, lot: Vector2i, id: i64, what: GString) -> VarDictionary {
        let r = self.stage(|st| {
            st.near_enough(PLAYER, id as Id)?;
            st.over_the_counter(PLAYER, lot_of(lot), id as Id, wish(&what.to_string()))
        });
        match r {
            Some(Ok(v)) => vdict! { "word" => "", "coins" => v },
            Some(Err(e)) => vdict! { "word" => e.as_str(), "coins" => 0.0 },
            None => vdict! { "word" => "There is no world to do that in.", "coins" => 0.0 },
        }
    }
    /// Those who hang on the rail behind the counter, with a ticket on them: as in `yard`'s `heads`.
    #[func]
    fn yard_whole(&self, lot: Vector2i) -> VarArray {
        let l = lot_of(lot);
        self.stage(|st| {
            st.soc.whole_ones(l).into_iter().filter_map(|(id, price)| {
                let p = st.soc.p(id);
                let d = p.droid.as_deref()?;
                let mut q = head_dict(d);
                q.extend_dictionary(&vdict! { "id" => id as i64, "price" => price, "called" => p.name().as_str(), "given" => p.given.as_str(), "say" => st.speaks_of_itself(id).as_str(), "body" => d.describe().as_str(), "on" => d.on, "charge" => d.charge, "sort" => d.class().name() }, true);
                Some(q.to_variant())
            }).collect()
        })
        .unwrap_or_default()
    }

    // ---- a machine with a collar in it

    /// The nearest piece of furniture that is called that, for whoever is taking pictures: `id at yaw size`. Nothing, if there is none so far away.
    #[func]
    fn furniture_near(&self, name: GString, far: f64) -> VarDictionary {
        let n = name.to_string();
        self.stage(|st| {
            let Some(q) = st.find_prop(st.you.pos, far as f32, |q| q.def().name == n) else { return VarDictionary::new() };
            let [w, h, d] = q.def().size;
            vdict! { "id" => q.id as i64, "at" => Vector3::new(q.pos[0], q.pos[1], q.pos[2]), "yaw" => q.yaw, "size" => Vector3::new(w, h, d) / 32.0 }
        }).unwrap_or_default()
    }

    /// What it is, who is in it, and what can be asked of it: `name says who with ops`, whoever is with one and would go in, and each of the last `op name says coins hours`, and `word` if that is not to be had just now. Nothing, if one is not standing before it.
    #[func]
    fn engine(&self, prop: i64) -> VarDictionary {
        self.stage(|st| {
            let Some((kind, who, ops)) = st.asked_of(prop as u32) else { return VarDictionary::new() };
            let r = bloom_core::world::rig::of(kind);
            let v: VarArray = who.iter().filter_map(|(i, n, on)| {
                let d = st.soc.p(*i).droid.as_deref()?;
                let mut q = head_dict(d);
                q.extend_dictionary(&vdict! { "id" => *i as i64, "called" => n.as_str(), "given" => st.soc.p(*i).given.as_str(), "on" => *on, "body" => d.describe().as_str() }, true);
                Some(q.to_variant())
            }).collect();
            let o: VarArray = ops.iter().map(|(o, r)| {
                let (name, says) = o.words();
                let k = Op::ALL.iter().position(|x| x == o).unwrap_or(0);
                match r {
                    Ok(b) => vdict! { "op" => k as i64, "name" => name, "says" => says, "coins" => b.coins, "hours" => b.hours, "word" => "" },
                    Err(e) => vdict! { "op" => k as i64, "name" => name, "says" => says, "coins" => 0.0, "hours" => 0.0, "word" => e.as_str() },
                }.to_variant()
            }).collect();
            let with: VarArray = st.could_go_in(PLAYER, prop as u32).into_iter().map(|i| vdict! { "id" => i as i64, "given" => st.soc.p(i).given.as_str() }.to_variant()).collect();
            let busy = st.soc.works.engines.iter().find(|e| e.prop == prop as u32).map_or(-1.0, |e| e.st.left() as f64);
            vdict! { "name" => DEFS[kind as usize].name, "says" => r.map_or("", |r| r.says), "calls" => r.map_or("", |r| r.calls), "who" => &v, "with" => &with, "ops" => &o, "busy" => busy, "coins" => st.soc.p(PLAYER).coins }
        })
        .unwrap_or_default()
    }
    /// Whoever that is stands in it, or is set in it (`go_in`), or comes out again.
    #[func]
    fn engine_seat(&self, prop: i64, id: i64, go_in: bool) -> GString {
        said(self.stage(|st| if go_in { st.goes_into_it(PLAYER, prop as u32, id as Id) } else { st.comes_out_of_it(PLAYER, prop as u32, id as Id) }))
    }
    /// It is paid for, and begins.
    #[func]
    fn engine_do(&self, prop: i64, op: i64) -> GString {
        let Some(o) = Op::ALL.get(op.max(0) as usize).copied() else { return "It is not made for that.".into() };
        said(self.stage(|st| st.has_it_done(PLAYER, prop as u32, o, 0)))
    }
    /// What has just been read out, once: `title` and `lines`. Nothing, if nothing has been.
    #[func]
    fn engine_paper(&self) -> VarDictionary {
        let Some((title, lines)) = self.glance(|st| st.engines.paper.take()).flatten() else { return VarDictionary::new() };
        let v: PackedStringArray = lines.iter().map(GString::from).collect::<Vec<_>>().into();
        vdict! { "title" => title.as_str(), "lines" => &v }
    }
}
