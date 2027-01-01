//! Questions the screens ask of the world: where things are, what they cost, who is near.

use crate::conv;
use crate::play::stack_dict;
use crate::world::BloomWorld;
use bloom_core::civ::history::Kind as Size;
use bloom_core::body::folk::locks::STYLES;
use bloom_core::body::hair::{Beard, HairStyle};
use bloom_core::body::guise::Guise;
use bloom_core::life::hands::Aim;
use bloom_core::life::item::{self, *};
use bloom_core::life::person::{Id, *};
use bloom_core::life::society::Society;
use bloom_core::life::space::{self, Space};
use bloom_core::life::stage::Stage;
use bloom_core::world::chunk::Reader;
use glam::Vec3;
use godot::prelude::*;

const BEARDS: [Beard; 10] = [Beard::None, Beard::Stubble, Beard::Moustache, Beard::Goatee, Beard::Chops, Beard::Short, Beard::Full, Beard::Forked, Beard::Braided, Beard::Long];

/// Which way round the wheel a colour is, 0..1.
fn hue(c: bloom_core::color::Rgb) -> f32 {
    let (r, g, b) = (c.0 as f32, c.1 as f32, c.2 as f32);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = (hi - lo).max(1.0);
    (if hi == r { (g - b) / d } else if hi == g { 2.0 + (b - r) / d } else { 4.0 + (r - g) / d } / 6.0).rem_euclid(1.0)
}

fn place_of(l: Vector2i) -> (u16, u16) {
    (l.x as u16, l.y as u16)
}

/// Where somebody is to be found, in words.
fn whereabouts(s: &Society, id: Id) -> String {
    let p = s.p(id);
    let town = &s.land.history.places[p.town as usize].name;
    if p.home.is_some() { format!("{}, {}", p.role.title(), town) } else { format!("{}, of no fixed home, lately {}", p.role.title(), town) }
}

impl BloomWorld {
    #[track_caller]
    pub fn stage<R>(&self, f: impl FnOnce(&mut Stage) -> R) -> Option<R> {
        let s = self.sim.as_ref()?;
        Some(f(&mut s.stage.lock()))
    }
    /// The same if nobody is busy with it just now, for what is asked over and over while the picture waits.
    pub fn glance<R>(&self, f: impl FnOnce(&mut Stage) -> R) -> Option<R> {
        self.sim.as_ref()?.stage.try_lock().map(|mut st| f(&mut st))
    }
    pub fn here(&self) -> Option<u16> {
        self.land.as_ref()?.town_at(self.play.pos.x as i32, self.play.pos.z as i32).map(|t| t.place)
    }
    /// The nearest place where androids are taken apart, as far as its noise carries: the middle of its ground, how far off that is, and how far one is inside: 0 in the
    /// street, a little in its yard, 1 under its roof or under the ground it stands on.
    fn mill_near(&self, p: Vec3, open: f32) -> Option<(Vec3, f32, f32)> {
        self.mill_seen(p, open).map(|m| (m.0, m.1, m.2))
    }
    /// The same from wherever one looks, and which of the kinds of works it is (`civ/own/machina.rs`).
    pub(crate) fn mill_by(&self, p: Vec3) -> Option<(Vec3, f32, f32, u16)> {
        self.mill_seen(p, self.light_at(conv::v3(p)).w)
    }
    fn mill_seen(&self, p: Vec3, open: f32) -> Option<(Vec3, f32, f32, u16)> {
        let l = self.land.as_ref()?;
        let t = l.map_at(p.x.floor() as i32, p.z.floor() as i32)?;
        let all = t.lots.iter().enumerate().filter(|(i, q)| bloom_core::civ::own::machina::unmakes(q.order.arch) && l.stands((t.place, *i as u16)));
        all.map(|(_, q)| {
            let (w, d) = q.stand.span();
            let mid = Vec3::new(q.stand.x as f32 + w as f32 * 0.5, q.stand.y as f32, q.stand.z as f32 + d as f32 * 0.5);
            let out = (p.x - mid.x).abs() > w as f32 * 0.5 || (p.z - mid.z).abs() > d as f32 * 0.5;
            (mid, mid.distance(p), if out { 0.0 } else if open < 0.25 || p.y < mid.y - 1.5 { 1.0 } else { 0.3 }, q.order.arch)
        })
        .filter(|q| q.1 < 190.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// What the machines near by have let be heard since one asked last, and what goes on in them just now: `hear` in `mill_noise.gd` wants it like that.
    #[func]
    fn mill_heard(&mut self) -> VarArray {
        let (mut once, mut soon) = (std::mem::take(&mut self.heads.heard), std::mem::take(&mut self.heads.soon));
        once.append(&mut self.works.heard);
        soon.append(&mut self.works.soon);
        let hums: Vec<_> = self.heads.hums.iter().chain(&self.works.hums).copied().collect();
        crate::mill_ear::told(&once, &hums, &soon)
    }
    /// How far one can look before something solid is in the way.
    #[func]
    fn clear_to(&self, from: Vector3, dir: Vector3, most: f32) -> f32 {
        let Some(t) = &self.terrain else { return most };
        let store = t.bind().store.clone();
        space::cast(&mut Reader::new(&store), conv::g3(from), conv::g3(dir), most, false).map_or(most, |h| h.dist)
    }

    /// The nearest place to a point where a body can stand up.
    #[func]
    fn settle(&self, at: Vector3) -> Vector3 {
        let Some(t) = &self.terrain else { return at };
        let store = t.bind().store.clone();
        let mut sp = Space::default();
        let p = conv::g3(at);
        // look for the ground a little above and well below
        for dy in [0.0, 1.0, -1.0, 2.0, -2.5, 4.0, -4.0, 6.0, -7.0, 9.0, -11.0, 14.0, -16.0, 20.0, -24.0, 28.0] {
            if let Some(q) = sp.beside(&store, p + Vec3::Y * dy, 3, |q| (q - p).length()) {
                return conv::v3(q + Vec3::Y * 0.02);
            }
        }
        let g = t.bind();
        let h = g.gen.as_ref().map_or(p.y, |g| { let (h, w) = g.height(p.x.floor() as i32, p.z.floor() as i32); h.max(w) as f32 + 1.0 });
        Vector3::new(at.x, h, at.z)
    }

    /// What the settings page has to say about the world: `aging oldest season day folk
    /// bright`.
    #[func]
    fn prefer(&mut self, d: VarDictionary) {
        let f = |k: &str, v: f32| d.get(k).and_then(|x| x.try_to::<f64>().ok().or_else(|| x.try_to::<i64>().ok().map(|i| i as f64)).or_else(|| x.try_to::<bool>().ok().map(|b| b as u8 as f64))).map_or(v, |x| x as f32);
        let hold = f("season", -1.0);
        self.stage(|st| {
            st.soc.aging = f("aging", 1.0) > 0.5;
            st.soc.oldest = f("oldest", 0.0);
            st.soc.clock.hold = hold;
            st.soc.pace = 1440.0 / (f("day", 40.0).max(1.0) * 60.0);
            st.most = f("folk", 120.0) as usize;
        });
        self.clock.hold = hold;
        self.works.goes_easy(f("works", 1.0) < 0.75);
        self.strewn.shown = f("gore", 1.0) > 0.5;
        if let Some(s) = &mut self.sky {
            s.set("bright_night", &(f("bright", 0.0) > 0.5).to_variant());
        }
    }

    /// Is one in, or near, one of the two great halls of the works? (What goes on in there can be made less of, if pictures come too slowly.)
    #[func]
    fn in_a_great_hall(&self) -> bool {
        self.works.is_great()
    }
    /// Somewhere to wake up inside a works.
    #[func]
    fn pen_of(&self, works: i64) -> Vector3 {
        let Some(l) = &self.land else { return Vector3::ZERO };
        let Some(t) = l.towns.get(works as usize) else { return Vector3::ZERO };
        let spot = t.lots.iter().flat_map(|q| &q.spots).find(|s| s.room == "pens" || matches!(s.what, bloom_core::civ::town::SpotKind::Bed(_))).map(|s| s.at);
        spot.map_or_else(|| t.lots.first().map_or(Vector3::ZERO, |q| Vector3::new(q.entry[0] as f32, q.entry[1] as f32, q.entry[2] as f32)), |a| Vector3::new(a[0], a[1] + 0.1, a[2] + 0.8))
    }
    /// They keep what one had in one's hands, and leave a number.
    #[func]
    fn tagged(&self) {
        self.stage(|st| {
            let p = st.me();
            for s in p.bag.slots.iter_mut() {
                if s.as_ref().is_some_and(|s| matches!(s.def().kind, What::Weapon(_) | What::Use(_))) {
                    *s = None;
                }
            }
            p.mood.fear = 1.0;
            p.bag.give(TAG, 1);
        });
    }

    #[func]
    fn player_yaw(&self) -> f32 {
        self.stage(|st| st.soc.p(PLAYER).yaw).unwrap_or(0.0)
    }
    /// Where one stands; or, looking out of somebody else, where they do.
    #[func]
    fn player_spot(&self) -> Vector3 {
        conv::v3(self.seen_from().map_or(self.play.pos, |v| v.pos))
    }
    /// Take up the player's life where it was left.
    #[func]
    fn player_resume(&mut self) -> Vector3 {
        let v = self.stage(|st| {
            let clock = st.soc.clock;
            let p = st.me();
            let ph = p.pheno();
            let s = bloom_core::body::shape::Shape::new(&ph, &bloom_core::body::shape::Condition { age: p.age(&clock), fat: p.fat, muscle: p.muscle, pregnant: 0.0 });
            (Vec3::from(p.at), s.h / 32.0)
        });
        let Some((at, tall)) = v else { return Vector3::ZERO };
        self.play.tall = tall;
        self.player_at(conv::v3(at));
        conv::v3(at)
    }

    /// Whoever is in the line of sight, however far.
    #[func]
    fn who_ahead(&self, far: f32) -> i64 {
        self.stage(|st| if let Aim::Person { id, .. } = st.aim(self.play.eye, self.play.look, far) { id as i64 } else { 0 }).unwrap_or(0)
    }
    /// The nth nearest person.
    #[func]
    fn who_near(&self, n: i64) -> i64 {
        self.stage(|st| {
            let mut v: Vec<(f32, Id)> = st.live.iter().flatten().map(|a| ((a.pos - self.play.pos).length(), a.id)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v.get(n as usize).map_or(0, |x| x.1 as i64)
        })
        .unwrap_or(0)
    }
    /// A spot in front of somebody where one could stand and talk.
    #[func]
    fn beside(&self, id: i64, off: f32) -> Vector3 {
        let Some(t) = &self.terrain else { return Vector3::ZERO };
        let store = t.bind().store.clone();
        self.stage(|st| {
            let (pos, yaw) = st.get(id as Id).map(|a| (a.pos, a.yaw))?;
            let want = pos + bloom_core::life::live::dir_of(yaw) * off;
            let mut sp = Space::default();
            let p = sp.beside(&store, want, 2, |q| (q - want).length() + if (q - pos).length() < 0.8 { 5.0 } else { 0.0 });
            Some(conv::v3(p.unwrap_or(want)))
        })
        .flatten()
        .unwrap_or_default()
    }

    /// Things worth a mark on the compass: home, work, company, and the next town.
    #[func]
    fn landmarks(&mut self) -> VarArray {
        let now = self.glance(|st| {
            let s = &st.soc;
            let me = s.p(PLAYER);
            let mut v = VarArray::new();
            let mut add = |icon: &str, at: [f32; 3], tone: Color, name: &str| v.push(&vdict! { "icon" => icon, "at" => Vector3::new(at[0], at[1], at[2]), "tone" => tone, "name" => name }.to_variant());
            if let Some(h) = me.home {
                add("house", s.entry((h.town, h.lot)), Color::from_rgb(0.95, 0.85, 0.55), "home");
            }
            if let Some(h) = me.post {
                add("hammer", s.entry((h.town, h.lot)), Color::from_rgb(0.8, 0.8, 1.0), "work");
            }
            for a in st.live.iter().flatten().filter(|a| s.p(a.id).follows == PLAYER) {
                add("person", a.pos.into(), Color::from_rgb(0.6, 0.95, 0.6), &s.p(a.id).given);
            }
            for a in st.live.iter().flatten().filter(|a| matches!(a.react, bloom_core::life::live::React::Fight { foe: PLAYER, .. })) {
                add("sword", a.pos.into(), Color::from_rgb(1.0, 0.4, 0.35), "");
            }
            // (whoever a pair of eyes at the back of one's head has just spoken of: `wrought/uses.rs`)
            for (_, at) in st.behind_you() {
                add("eye", at.into(), Color::from_rgb(1.0, 0.72, 0.30), "");
            }
            if let Some(f) = s.people.iter().skip(2).find(|p| p.favourite && p.alive()) {
                add("heart", s.whereabouts(f.id), Color::from_rgb(1.0, 0.55, 0.7), &f.given);
            }
            // where one left what one rides
            for v in s.fleet.of(PLAYER).iter().filter_map(|i| s.fleet.get(*i)).filter(|v| v.crew[0] != PLAYER && (v.pos - self.play.pos).length() > 9.0).take(4) {
                add("cart", v.pos.into(), Color::from_rgb(0.60, 0.86, 0.95), &v.title());
            }
            // what one has stuck into the map
            for p in s.bearings.pins.iter().rev().take(12) {
                add("pin", [p.at[0], self.play.pos.y, p.at[1]], Color::from_rgb(1.0, 0.72, 0.30), &p.name);
            }
            let (x, z) = (self.play.pos.x as i32, self.play.pos.z as i32);
            let away = s.land.town_at(x, z).is_none();
            if let Some(p) = s.land.history.living().filter(|p| away && !matches!(p.kind, Size::Outpost | Size::Works | Size::Nest)).min_by_key(|p| ((p.x - x) as i64).pow(2) + ((p.z - z) as i64).pow(2)) {
                add("pin", [p.x as f32, 0.0, p.z as f32], Color::from_rgb(1.0, 1.0, 1.0), &p.name);
            }
            v
        });
        // (mid-step, what was true a moment ago will do)
        if now.is_some() {
            self.last_marks = now;
        }
        self.last_marks.clone().unwrap_or_default()
    }

    /// Is the gardener's hand on the world?
    #[func]
    fn gardening(&self) -> bool {
        self.stage(|st| st.frozen).unwrap_or(false)
    }

    /// Put something in the player's bag by name.
    #[func]
    fn gain(&self, name: GString, n: i64) -> bool {
        let n16 = n.clamp(1, 999) as u16;
        let Some(id) = item::by_name(&name.to_string()) else { return false };
        self.stage(|st| {
            // (a garment is one in particular, or nobody could put it on)
            let s = if id >= item::WEAR0 { Stack::garment(bloom_core::body::wardrobe::Garment::make(id - item::WEAR0, 1, &mut st.rng)) } else { Stack::new(id, n16.min(item::def(id).stack)) };
            st.give(s);
        });
        true
    }
    /// Every item there is, for the gardener's shelves.
    #[func]
    fn all_items(&self) -> VarArray {
        item::all().map(|id| stack_dict(&Stack::new(id, 1)).to_variant()).collect()
    }

    /// Lamp and sky light in a cell, as people and loose things are lit by it.
    #[func]
    fn light_at(&self, at: Vector3) -> Vector4 {
        let Some(t) = &self.terrain else { return Vector4::new(0.0, 0.0, 0.0, 1.0) };
        let l = t.bind().store.light(at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32);
        let f = |s: u32| (l >> s & 15) as f32 / 15.0;
        Vector4::new(f(8), f(4), f(0), f(12))
    }

    // ------------------------------------------------------------- what it sounds like

    /// How high somebody speaks, 1 being the middle of all voices.
    #[func]
    fn voice(&self, id: i64) -> f32 {
        self.stage(|st| crate::play::voice_of(st, id.max(0) as Id)).unwrap_or(1.0)
    }
    #[func]
    fn culture_here(&self) -> i64 {
        self.here().and_then(|t| self.land.as_ref().map(|l| l.history.places[t as usize].culture as i64)).unwrap_or(0)
    }
    /// What the weather is doing as the player sees it, and what it has done to them so far.
    #[func]
    fn weathered(&self) -> VarDictionary {
        let a = self.sky.as_ref().map_or_else(Default::default, |s| s.bind().air);
        let l = &self.play.lit;
        vdict! { "rain" => a.rain, "snow" => a.snow, "dust" => a.dust, "wet" => l.wet, "white" => l.snow, "dusty" => l.dust, "open" => l.cell[3] > 0.96, "sun" => l.sun }
    }

    /// The air around the listener: how open the sky is, wind, rain, insects, voices.
    #[func]
    fn air(&self) -> VarDictionary {
        let (Some(t), Some(w)) = (&self.terrain, &self.weather) else { return VarDictionary::new() };
        let p = self.play.eye;
        let open = (t.bind().store.light(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32) >> 12) as f32 / 15.0;
        let l = w.at(p.x, p.y, p.z, &self.clock);
        let h = self.clock.hour();
        let night = !(5.5..20.0).contains(&h);
        let warm = l.temp > 9.0 && l.rain < 0.05;
        let crowd = self.cast.as_ref().map_or(0, |c| c.near(self.play.pos, 11.0).count()) as f32;
        let works = self.here().and_then(|t| self.land.as_ref().map(|l| l.history.places[t as usize].kind.theirs())).unwrap_or(false);
        let deep = open < 0.05 && p.y < 58.0;
        // a house that is taken to be alive has noises of its own (`mill_noise.gd`), and one hears it two streets away
        let mill = self.mill_near(p, open);
        let inside = mill.is_some_and(|m| m.2 > 0.5);
        // who sings here at this hour, and who can be heard from over the hill
        let (mut choir, mut call, mut near) = (VarDictionary::new(), "", true);
        if inside {
            // (nobody else has anything to say in there)
        } else if works || deep {
            call = "groan";
        } else if open > 0.2 && l.choking() < 0.4 {
            if let Some(g) = &t.bind().gen {
                use bloom_core::life::beast::web;
                use bloom_core::world::map::Biome;
                let b = g.map.biome_at(p.x, p.z);
                let town = if self.here().is_some() { 0.4 } else { 1.0 };
                for (n, v) in web::choir(b, &self.clock, l.temp, l.rain) {
                    choir.set(n, v * town);
                }
                if self.here().is_none() && l.rain < 0.4 {
                    let k = (self.clock.t * 7.0) as i64;
                    call = web::from_afar(b, &self.clock, bloom_core::rng::hash01(p.x as u64 >> 6 ^ (p.z as u64 >> 6) << 20, &[k]));
                    near = false;
                    if b == Biome::Volcanic {
                        call = "rumble";
                    }
                }
            }
        }
        let crickets = if night && warm && !inside && !choir.contains_key("dread") { 1.0 } else { 0.0 };
        // (how much of it runs, and by which clock its heart beats, is known as soon as one sees it: `works.rs`)
        let (run, clock) = self.works.runs().unwrap_or((1.0, self.clock.t));
        let mill = mill.map_or_else(VarDictionary::new, |(at, far, within)| vdict! { "in" => within, "at" => conv::v3(at), "far" => far, "deep" => (at.y - p.y).max(0.0), "run" => run, "clock" => clock, "hour" => h, "hooter" => self.works.hooter().unwrap_or(-1.0) });
        // (sand hisses, and it blows harder than the leaves say)
        vdict! { "open" => open, "dust" => l.choking(), "wind" => l.wind.length() * (1.0 + 0.5 * l.dust), "rain" => if l.snowing { 0.0 } else { l.rain }, "crickets" => crickets, "crowd" => (crowd - 2.0).max(0.0), "machine" => if works { 0.7 } else { 0.0 }, "call" => call, "near" => near, "choir" => &choir, "thunder" => l.thunder, "mill" => &mill }
    }
    /// Which people's music belongs here now; nothing, most of the time.
    #[func]
    fn score(&self) -> GString {
        // (whoever is inside the works hears what the works has for music, and nothing else)
        if self.terrain.is_some() && self.mill_near(self.play.eye, self.light_at(conv::v3(self.play.eye)).w).is_some_and(|m| m.2 > 0.5) {
            return "10".into();
        }
        let Some(t) = self.here() else { return GString::new() };
        let Some(l) = &self.land else { return GString::new() };
        let h = self.clock.hour();
        let p = &l.history.places[t as usize];
        // music hangs about places where people gather, after work
        let gathering = l.lot_at(self.play.pos.x as i32, self.play.pos.z as i32).is_some_and(|(a, b)| {
            use bloom_core::civ::arch::*;
            matches!(kin(l.towns[a as usize].lots[b as usize].order.works_as()), TAVERN | INN | CLUB | CASINO | CAFE | TEAHOUSE | HOTEL | RESTAURANT | MUSIC_HALL | THEATRE | TEMPLE)
        });
        // and all night in the street where the lights are, for as long as there is a door open in it
        let (x, z) = (self.play.pos.x as i32, self.play.pos.z as i32);
        let late = (19.0..24.0).contains(&h) || h < 4.0;
        let lit = late && l.towns[t as usize].ward_at(x, z).is_some_and(|w| w.kind == bloom_core::civ::ward::Quarter::Night)
            && self.sim.as_ref().and_then(|s| s.stage.try_lock()).is_none_or(|st| {
                l.towns[t as usize].lots.iter().enumerate().any(|(i, q)| bloom_core::life::hours::merry(q.order.works_as()) && (q.entry[0] - x).pow(2) + (q.entry[2] - z).pow(2) < 40 * 40 && st.soc.keeps_open((t, i as u16), st.soc.clock.t))
            });
        if p.kind.theirs() { "8".into() } else if lit || gathering || (17.0..19.5).contains(&h) || (7.0..8.5).contains(&h) { GString::from(&format!("{}", p.culture)) } else { GString::new() }
    }

    // ------------------------------------------------------------- money

    /// The town's prices, its businesses and its empty houses, and what the player owns.
    #[func]
    fn market(&self) -> VarDictionary {
        let here = self.here();
        self.stage(|st| {
            let s = &st.soc;
            let mut d = vdict! { "coins" => s.p(PLAYER).coins, "town" => here.map_or("nowhere in particular", |t| s.land.history.places[t as usize].name.as_str()) };
            let own: VarArray = s
                .holdings(PLAYER)
                .into_iter()
                .map(|(l, all, part)| {
                    let f = &s.lots[&l];
                    vdict! { "lot" => Vector2i::new(l.0 as i32, l.1 as i32), "name" => f.name.as_str(), "town" => s.land.history.places[l.0 as usize].name.as_str(), "own" => all, "part" => part, "value" => s.firm_value(l), "earn" => f.earn, "till" => f.coins }.to_variant()
                })
                .collect();
            d.set("own", &own);
            let Some(t) = here else { return d };
            let m = &s.towns[t as usize].market;
            let index: PackedFloat32Array = m.index.clone().into();
            d.set("index", &index);
            let mut goods: Vec<_> = m.goods.iter().filter(|(_, g)| g.stock > 0.5 || g.want > 0.3).collect();
            goods.sort_by(|a, b| (b.1.want * b.1.price).total_cmp(&(a.1.want * a.1.price)).then(a.0.cmp(b.0)));
            let goods: VarArray = goods.into_iter().take(160).map(|(id, g)| vdict! { "id" => *id as i64, "name" => item::def(*id).name, "price" => g.price, "usual" => item::def(*id).value, "stock" => g.stock, "want" => g.want }.to_variant()).collect();
            d.set("goods", &goods);
            let firms: VarArray = s
                .firms(t)
                .into_iter()
                .map(|l| {
                    let f = &s.lots[&l];
                    vdict! { "lot" => Vector2i::new(l.0 as i32, l.1 as i32), "name" => f.name.as_str(), "owner" => if f.owner == 0 { String::new() } else { s.p(f.owner).name() }.as_str(), "mine" => f.owner == PLAYER, "value" => s.firm_value(l), "earn" => f.earn, "staff" => f.staff.len() as i64, "part" => f.shares.iter().find(|x| x.0 == PLAYER).map_or(0.0, |x| x.1), "open" => f.is_open(s.clock.hour()) }.to_variant()
                })
                .collect();
            d.set("firms", &firms);
            let homes: VarArray = s
                .homes_for_sale(t)
                .into_iter()
                .map(|(l, price)| {
                    let q = &s.land.towns[t as usize].lots[l as usize];
                    vdict! { "lot" => Vector2i::new(t as i32, l as i32), "name" => bloom_core::civ::arch::title(q.order.arch, q.order.culture), "price" => price, "beds" => q.beds() as i64, "tier" => q.order.tier as i64, "at" => Vector3::new(q.entry[0] as f32, q.entry[1] as f32, q.entry[2] as f32) }.to_variant()
                })
                .collect();
            d.set("homes", &homes);
            d
        })
        .unwrap_or_default()
    }
    /// `invest divest firm home`: returns what went wrong, if anything did.
    #[func]
    fn deed(&self, what: GString, lot: Vector2i, coins: f32) -> GString {
        let l = place_of(lot);
        let r = self.stage(|st| match what.to_string().as_str() {
            "invest" => st.soc.invest(PLAYER, l, coins).map(|_| ()),
            "divest" => { st.soc.divest(PLAYER, l); Ok(()) }
            "firm" => st.soc.buy_firm(PLAYER, l).map(|_| ()),
            "home" => st.soc.buy_home(PLAYER, l).map(|_| ()),
            _ => Err("Nothing of the kind is for sale.".into()),
        });
        match r { Some(Err(e)) => GString::from(&e), _ => GString::new() }
    }

    // ------------------------------------------------------------- the mirror

    /// How the player's hair is worn, each part of it 0..1.
    #[func]
    fn grooming(&self) -> VarDictionary {
        self.stage(|st| {
            let clock = st.soc.clock;
            let worn = st.me().look(&clock).hair;
            let p = st.soc.p(PLAYER);
            let at = |i: usize, n: usize| i as f32 / (n - 1) as f32;
            // (as it is worn now, whether anybody ever said so or not)
            let style = (worn.style as usize).clamp(1, STYLES.len()) - 1;
            let mut d = vdict! {
                "style" => at(style, STYLES.len()), "named" => STYLES[style].name.replace('_', " ").as_str(), "length" => p.hair.len, "volume" => p.hair.volume,
                "dye" => p.hair.dye.map_or(0.0, |c| 0.04 + 0.96 * hue(c)), "part" => p.hair.part * 0.5 + 0.5, "makeup" => p.makeup,
            };
            if p.male {
                d.set("beard", at(BEARDS.iter().position(|b| *b == worn.beard).unwrap_or(0), BEARDS.len()));
            }
            d
        })
        .unwrap_or_default()
    }
    #[func]
    fn groom(&self, what: GString, v: f32) {
        self.stage(|st| {
            let clock = st.soc.clock;
            let p = st.me();
            let v = v.clamp(0.0, 1.0);
            let ix = |n: usize| ((v * (n - 1) as f32).round() as usize).min(n - 1);
            match what.to_string().as_str() {
                "style" => { let own = p.look(&clock).hair; (p.hair.style, p.hair.beard, p.hair.dye) = (ix(STYLES.len()) as u8 + 1, own.beard, own.dye); }
                "beard" => { let own = p.look(&clock).hair; (p.hair.style, p.hair.beard, p.hair.dye) = (own.style, BEARDS[ix(BEARDS.len())], own.dye); }
                "dye" => { let own = p.look(&clock).hair; (p.hair.style, p.hair.beard) = (own.style, own.beard); p.hair.dye = (v > 0.03).then(|| bloom_core::color::Rgb::hsv((v - 0.04).max(0.0) / 0.96, 0.62, 0.78)); }
                "length" => p.hair.len = v,
                "volume" => p.hair.volume = v,
                "part" => p.hair.part = v * 2.0 - 1.0,
                "makeup" => p.makeup = v,
                _ => p.hair = HairStyle::random(p.male, p.age(&clock), &mut bloom_core::rng::Rng::new((v * 1e6) as u64)),
            }
            // a change of any of it is a change of look
            p.hair.seed = p.hair.seed.wrapping_add(1);
        });
    }

    /// Dress somebody in a player skin: a 64x64 picture, or a multiple of one, as RGBA
    /// bytes. Says what is wrong with it if it will not do.
    #[func]
    fn wear_skin(&self, id: i64, name: GString, w: i64, h: i64, px: PackedByteArray) -> GString {
        let g = match Guise::new(&name.to_string(), w.max(0) as usize, h.max(0) as usize, px.as_slice()) {
            Ok(g) => std::sync::Arc::new(g),
            Err(e) => return GString::from(e),
        };
        match self.stage(|st| st.disguise(id as Id, Some(g))) {
            Some(true) => GString::new(),
            _ => GString::from("That would not fit them."),
        }
    }
    #[func]
    fn drop_skin(&self, id: i64) {
        self.stage(|st| st.disguise(id as Id, None));
    }
    /// The name of the skin somebody has on, if they have one on.
    #[func]
    fn skin_of(&self, id: i64) -> GString {
        self.stage(|st| st.soc.people.get(id as usize).and_then(|p| p.guise.as_ref()).map(|g| GString::from(&g.name))).flatten().unwrap_or_default()
    }

    // ------------------------------------------------------------- company

    /// Everyone the player knows, dearest first.
    #[func]
    fn acquaintances(&self) -> VarArray {
        self.stage(|st| {
            let s = &st.soc;
            let mut v: Vec<(f32, Id)> = s.p(PLAYER).ties.iter().filter(|t| t.who > 1).map(|t| t.who).chain(st.live.iter().flatten().filter(|a| s.p(a.id).tie(PLAYER).is_some_and(|t| t.known > 0.03)).map(|a| a.id)).collect::<std::collections::BTreeSet<_>>().into_iter().map(|id| (s.p(id).tie(PLAYER).map_or(0.0, |t| t.like.abs() + t.love + t.known), id)).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            v.into_iter()
                .take(120)
                .map(|(_, id)| {
                    let p = s.p(id);
                    let t = p.tie(PLAYER).copied().unwrap_or(Tie::new(PLAYER, 0.0));
                    vdict! { "id" => id as i64, "name" => p.name().as_str(), "where" => whereabouts(s, id).as_str(), "status" => s.status(id).as_str(), "like" => t.like, "love" => t.love, "trust" => t.trust, "fear" => t.fear, "known" => t.known, "alive" => p.alive(), "follows" => p.follows == PLAYER, "favourite" => p.favourite, "phone" => p.bag.count(HANDSET) > 0, "partner" => p.partner == PLAYER }.to_variant()
                })
                .collect()
        })
        .unwrap_or_default()
    }
    /// Those walking with the player, and how they are faring.
    #[func]
    fn party(&self) -> VarArray {
        self.stage(|st| {
            let s = &st.soc;
            s.people
                .iter()
                .skip(2)
                .filter(|p| p.follows == PLAYER && p.alive())
                .map(|p| {
                    let mut d = vdict! { "id" => p.id as i64, "name" => p.name().as_str(), "role" => p.role.title(), "blood" => p.body.blood, "food" => p.need.food, "sleep" => p.need.sleep, "mood" => p.mood.top().0, "near" => st.get(p.id).is_some(), "status" => s.status(p.id).as_str(), "like" => p.tie(PLAYER).map_or(0.0, |t| t.like) };
                    crate::droids::about(p, &mut d);
                    d.to_variant()
                })
                .collect()
        })
        .unwrap_or_default()
    }
    /// Tell a companion what to do: `follow wait home`.
    #[func]
    fn order(&self, id: i64, what: GString) {
        let id = id as Id;
        self.stage(|st| {
            use bloom_core::life::live::React;
            let w = what.to_string();
            st.soc.p_mut(id).follows = if w == "home" { 0 } else { PLAYER };
            if let Some(a) = st.get_mut(id) {
                a.halt();
                a.react = match w.as_str() { "follow" => React::Follow { who: PLAYER }, "wait" => React::Held { by: PLAYER }, _ => React::None };
            }
        });
    }
    /// Everything needed to draw somebody again without their world: the favourite waits
    /// on the title page.
    #[func]
    fn likeness(&self, id: i64) -> VarDictionary {
        self.stage(|st| {
            let clock = st.soc.clock;
            let p = st.soc.p_mut(id as Id);
            let look = p.look(&clock);
            let text = serde_json::to_string(&look).unwrap_or_default();
            vdict! { "look" => text.as_str(), "name" => p.name().as_str(), "given" => p.given.as_str(), "mood" => p.mood.top().0, "role" => p.role.title(), "culture" => p.culture as i64 }
        })
        .unwrap_or_default()
    }
    /// What the law and the lord of the place want of the player.
    #[func]
    fn bounty(&self) -> VarDictionary {
        let here = self.here();
        self.stage(|st| {
            let s = &st.soc;
            let lord = here.map(|t| s.land.history.places[t as usize].culture).map_or("nobody", |c| s.land.history.ruler(c));
            vdict! { "wanted" => st.bounty(), "lord" => lord, "owed" => s.owed }
        })
        .unwrap_or_default()
    }
    #[func]
    fn favourite(&self, id: i64, on: bool) {
        self.stage(|st| {
            for p in &mut st.soc.people {
                p.favourite = on && p.id == id as Id;
            }
        });
    }
}
