//! What the instruments at the edges of the picture go by: where one is and what is thought of
//! one there, the weather, whose face that is, and the way to the next town.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::anim::clip::Act;
use bloom_core::civ::arch::Cat;
use bloom_core::life::hands::{Aim, Box_, BELT};
use bloom_core::life::item::{self, Tool, What};
use bloom_core::life::person::PLAYER;
use bloom_core::life::space;
use bloom_core::life::talk;
use bloom_core::world::chart::{self, House, Layers, View};
use bloom_core::world::chunk::Reader;
use bloom_core::world::map::{mi, Biome, CELL};
use bloom_core::world::props::{self, Use};
use bloom_core::world::weather::Local;
use godot::prelude::*;

/// Which picture goes with the weather (`emblem.rs`).
fn sky_sign(l: &Local, night: bool) -> &'static str {
    match l.describe() {
        "blizzard" | "heavy snow" | "light snow" => "snowing",
        "thunderstorm" => "storm",
        "downpour" | "rain" | "drizzle" => "rain",
        "fog" => "foggy",
        "overcast" => "cloudy",
        "gale" => "windy",
        "broken cloud" if !night => "fair",
        "broken cloud" => "cloudy",
        _ if night => "night",
        _ => "clear",
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Can the world be asked something just now without waiting for it?
    #[func]
    fn at_rest(&self) -> bool {
        self.sim.as_ref().is_none_or(|s| s.stage.try_lock().is_some())
    }
    /// Where one is, for the plates under the small map. Asked for once a second: `place` (its
    /// number, or -1 out in the country), `name`, `kind`, what they call one there (`word`), what
    /// one is there by law (`rank`), `bounty` and `tithe` in coins, and `sky` (its picture),
    /// `weather` (its word), `temp`, `wind`, `season` (0 mid-spring, 1 mid-summer...) and how
    /// fast the seasons `turn`.
    #[func]
    fn around(&self) -> VarDictionary {
        let at = self.play.pos;
        let (x, z) = (at.x as i32, at.z as i32);
        let mut d = VarDictionary::new();
        if let Some(l) = self.pinned.or_else(|| self.weather.as_ref().map(|w| w.at(at.x, at.y, at.z, &self.clock))) {
            d.set("sky", sky_sign(&l, self.clock.is_night()));
            d.set("weather", l.describe());
            d.set("temp", l.temp);
            d.set("wind", l.wind.length());
        }
        d.set("season", self.clock.season());
        d.set("turn", self.clock.turn);
        let Some(land) = &self.land else { return d };
        self.stage(|st| {
            let s = &st.soc;
            let me = s.p(PLAYER);
            d.set("bounty", st.bounty());
            d.set("tithe", s.owed);
            match land.town_at(x, z).map(|t| t.place) {
                Some(t) => {
                    let p = &land.history.places[t as usize];
                    d.set("place", t as i64);
                    d.set("name", p.name.as_str());
                    d.set("kind", format!("{:?}", p.kind).as_str());
                    d.set("word", talk::standing(s, Some(t)).first().map_or("known", |w| w.0));
                    let home = me.home.is_some_and(|h| h.town == t) || s.premises.iter().any(|q| q.owner == PLAYER && land.town_at(q.door.0, q.door.2).is_some_and(|w| w.place == t));
                    d.set("rank", if p.ended.is_some() { "Nobody lives here" } else if home { "Householder" } else if me.town == t { "Resident" } else { "Outsider" });
                }
                None => {
                    let map = &land.map;
                    let b = Biome::from_u8(map.biome[mi((at.x / CELL) as i32, (at.z / CELL) as i32)]);
                    d.set("place", -1);
                    d.set("name", b.name());
                    d.set("kind", "wild");
                    d.set("word", "");
                    d.set("rank", "");
                }
            }
        });
        d
    }

    /// Have the small map drawn for a part of the world, somewhere else: `mini_drawn` has it when
    /// it is done. From `x`, `z` on, `step` metres to a pixel.
    #[func]
    fn mini_draw(&mut self, x: f32, z: f32, step: f32, w: i32, h: i32) {
        let Some(land) = self.land.clone() else { return };
        let Some(ways) = self.ways() else { return };
        let v = View { x, z, step: step.clamp(0.05, 64.0), w: w.clamp(8, 2048), h: h.clamp(8, 2048) };
        let out = self.mini.clone();
        bloom_core::crew::run("surveyor", move || {
            // (hills and trees are signs for whoever looks from further up)
            let mut c = chart::draw(&land.map, &v, &ways.1, &ways.2, Layers { signs: false, ..Default::default() });
            let (x1, z1) = (v.x + v.step * v.w as f32, v.z + v.step * v.h as f32);
            for t in land.towns.iter().filter(|t| (t.x0 as f32) < x1 && (t.z0 as f32) < z1 && (t.x0 + t.n) as f32 > v.x && (t.z0 + t.n) as f32 > v.z) {
                let streets: Vec<_> = t.streets.iter().map(|s| (s.a, s.b, s.half * 2.0)).collect();
                let houses: Vec<House> = t
                    .lots
                    .iter()
                    .enumerate()
                    .filter(|(i, l)| l.plot == 0 || land.stands((t.place, *i as u16)))
                    .map(|(_, l)| {
                        let (w, d) = l.stand.span();
                        House { at: [l.stand.x as f32, l.stand.z as f32], size: [w as f32, d as f32], door: [l.entry[0] as f32 + 0.5, l.entry[2] as f32 + 0.5], open: l.arch().cat != Cat::Home }
                    })
                    .collect();
                chart::plan(&mut c, &v, &streets, &houses);
            }
            *out.lock() = Some((c, v));
        });
    }
    /// The small map that was asked for, once: `picture`, and `rect`, the part of the world it shows.
    #[func]
    fn mini_drawn(&self) -> VarDictionary {
        let Some((c, v)) = self.mini.lock().take() else { return VarDictionary::new() };
        let size = Vector2::new(v.w as f32, v.h as f32) * v.step;
        vdict! { "picture" => &conv::texture(&c, false), "rect" => Rect2::new(Vector2::new(v.x, v.z), size) }
    }

    /// Everybody within `far` whose face can be seen: `id name known doing health foe`.
    #[func]
    fn faces(&self, far: f32) -> VarArray {
        let (Some(sim), Some(t)) = (&self.sim, &self.terrain) else { return VarArray::new() };
        // mid-step there will be another chance in a moment
        let Some(st) = sim.stage.try_lock() else { return VarArray::new() };
        let v: Vec<_> = st.faces(far).into_iter().take(28).filter_map(|f| {
            // (whoever is only a head has it where that lies; and one need not be told the name of whoever one has in one's hands)
            let a = st.get(f.id).filter(|a| Some(a.id) != self.play.palms.id)?;
            Some((a.lie.map_or(a.pos + glam::Vec3::Y * a.tall * 0.92, |l| l.transform_point3(glam::Vec3::Y * 0.2)), f))
        }).collect();
        drop(st);
        let store = t.bind().store.clone();
        let mut r = Reader::new(&store);
        let eye = self.play.eye;
        v.into_iter()
            .filter(|(head, _)| { let d = *head - eye; space::cast(&mut r, eye, d, (d.length() - 0.3).max(0.0), false).is_none() })
            .map(|(_, f)| vdict! { "id" => f.id as i64, "name" => f.name.as_str(), "known" => f.known, "doing" => f.doing.as_str(), "health" => f.health, "foe" => f.foe }.to_variant())
            .collect()
    }

    /// Put what is in the bag in order, all but the belt.
    #[func]
    fn tidy(&self) {
        self.stage(|st| st.me().bag.tidy(BELT));
    }

    /// The obvious thing to do with something in the bag: eat or drink it, treat oneself with it,
    /// read it, look at it; or else take it in the hand. `wear` says that it wants putting on.
    #[func]
    fn use_from(&mut self, i: i64) -> VarDictionary {
        let (i, slot) = (i.max(0) as usize, self.play.slot);
        let mut act = None;
        let mut then = None;
        let d = self.stage(|st| {
            let mut d = VarDictionary::new();
            let Some(s) = st.me().bag.slots.get(i).cloned().flatten() else { return d };
            let sheet = item::prop_of(s.id).is_some_and(|k| matches!(props::DEFS[k as usize].what, Use::Read(_)));
            match s.def().kind {
                // (as when one has it in the hand: a ticket is a ticket, and no page out of a book; and a box with a voice in it says something)
                _ if s.text.is_some() && (sheet || s.id == item::VOICE_BOX) => then = st.by_hand(i, &Aim::None, 0.0),
                What::Food { .. } | What::Heal(_) => {
                    if let Some(m) = st.consume(i) {
                        d.set("say", m.as_str());
                        act = Some(if matches!(s.def().kind, What::Heal(_)) { Act::Sew } else { Act::Eat });
                    }
                }
                What::Wear => d.set("wear", true),
                What::Use(Tool::Map) => d.set("map", true),
                What::Use(Tool::Phone) => d.set("phone", true),
                // (whatever anybody has written on its ticket)
                What::Weapon(_) if i != slot => d.set("hand", st.shift((Box_::Me, i), (Box_::Me, slot), s.n)),
                _ => match &s.text {
                    Some(t) => {
                        d.set("book", s.name().as_str());
                        d.set("text", t.as_str());
                    }
                    None if i != slot => d.set("hand", st.shift((Box_::Me, i), (Box_::Me, slot), s.n)),
                    None => {}
                },
            }
            d
        });
        if let Some(a) = act {
            self.play.gesture(a, 1.0);
        }
        if let Some(t) = then {
            return self.then(t);
        }
        d.unwrap_or_default()
    }
}
