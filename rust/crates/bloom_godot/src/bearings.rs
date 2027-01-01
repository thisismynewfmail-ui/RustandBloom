//! The map: the chart itself, who and what is on it, what the player has written on it, and going there.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::civ::history::Kind as Size;
use bloom_core::civ::land;
use bloom_core::color::Canvas;
use bloom_core::life::bearings::{self, sort_of, Book, By, Ken};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::trek::{Leg, Sort as Kind};
use bloom_core::world::chart::{self, Layers, View, Way};
use bloom_core::world::map::Map;
use bloom_core::world::seals::REALM;
use godot::classes::ImageTexture;
use godot::prelude::*;
use std::sync::Arc;
use std::thread::JoinHandle;

const PEOPLES: [&str; 10] = ["Hearthvale", "the Crownlands", "Meridian", "Kurogane", "Grauholt", "Yukimori", "the Deepworks", "Saltmarch", "Ossuun", "the Husbandry"];

/// What there is to find on the map besides settlements, by the names the scripts know it under and in the order of the key.
const FINDS: [&str; 13] = ["wonder", "cave", "ore", "gem", "wood", "herb", "fish", "room", "camp", "home", "work", "shop", "reclaim"];

/// Charts are drawn while the screen goes on: one for the large map and one for the small.
#[derive(Default)]
pub struct Charts {
    jobs: [Option<JoinHandle<(View, Canvas)>>; 2],
    /// what was asked for in the meantime: only the last of it matters
    next: [Option<(View, Layers)>; 2],
    /// the roads and the paths as lines, and how many there were when they were drawn up
    ways: Option<Arc<(usize, Vec<Way>, Vec<Way>)>>,
    /// how long that is still good for
    pub ways_t: f32,
}

fn begin(map: Arc<Map>, ways: Arc<(usize, Vec<Way>, Vec<Way>)>, v: View, l: Layers) -> Option<JoinHandle<(View, Canvas)>> {
    std::thread::Builder::new().name("chart".into()).spawn(move || (v, chart::draw(&map, &v, &ways.1, &ways.2, l))).ok()
}

fn layers(bits: i64) -> Layers {
    Layers { rivers: bits & 1 != 0, roads: bits & 2 != 0, paths: bits & 4 != 0, signs: bits & 8 != 0 }
}

pub fn realm_colour(c: u8) -> Color {
    let q = REALM[(c as usize).min(9)];
    Color::from_rgba8(q.0, q.1, q.2, 255)
}

impl BloomWorld {
    /// Every road and every path there is just now.
    pub(crate) fn ways(&mut self) -> Option<Arc<(usize, Vec<Way>, Vec<Way>)>> {
        let l = self.land.clone()?;
        let n = l.roads.count();
        let fresh = self.charts.ways.as_ref().is_some_and(|w| w.0 == n) && self.charts.ways_t > 0.0;
        if !fresh {
            let at = |i: usize| { let p = land::node(&l.map, i); [p.0, p.1] };
            let roads = match &self.charts.ways {
                Some(w) if w.0 == n => w.1.clone(),
                _ => l.roads.all().into_iter().map(|(a, b)| (at(a), at(b))).collect(),
            };
            let worn = self.peek(|st| st.soc.tracks.iter().filter(|t| *t.1 >= 2.0).map(|t| *t.0).collect::<Vec<_>>());
            let paths = match worn {
                Some(v) => v.into_iter().map(|(a, b)| (at(a as usize), at(b as usize))).collect(),
                None => self.charts.ways.as_ref().map_or(vec![], |w| w.2.clone()),
            };
            self.charts.ways = Some(Arc::new((n, roads, paths)));
            self.charts.ways_t = 20.0;
        }
        self.charts.ways.clone()
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- the chart

    /// Ask for the chart of a part of the world: from `x`, `z` on, `step` metres to a pixel, `w` by `h` pixels.
    /// `which`: 0 the large map, 1 the small one. `what`: rivers 1, roads 2, paths 4, hills and trees 8. It comes with `map_got`.
    #[func]
    fn map_ask(&mut self, which: i64, x: f32, z: f32, step: f32, w: i32, h: i32, what: i64) {
        let k = which.clamp(0, 1) as usize;
        let v = View { x, z, step: step.max(0.05), w: w.clamp(8, 4096), h: h.clamp(8, 4096) };
        let l = layers(what);
        if self.charts.jobs[k].is_some() {
            self.charts.next[k] = Some((v, l));
            return;
        }
        let Some(map) = self.land.as_ref().map(|l| l.map.clone()) else { return };
        let Some(ways) = self.ways() else { return };
        self.charts.jobs[k] = begin(map, ways, v, l);
    }
    /// The chart that was asked for, once it is there: `image`, and `at`, the piece of the world it shows.
    #[func]
    fn map_got(&mut self, which: i64) -> VarDictionary {
        let k = which.clamp(0, 1) as usize;
        if !self.charts.jobs[k].as_ref().is_some_and(|j| j.is_finished()) {
            return VarDictionary::new();
        }
        let Some(Ok((v, c))) = self.charts.jobs[k].take().map(|j| j.join()) else { return VarDictionary::new() };
        if let Some((v, l)) = self.charts.next[k].take() {
            if let (Some(map), Some(ways)) = (self.land.as_ref().map(|l| l.map.clone()), self.ways()) {
                self.charts.jobs[k] = begin(map, ways, v, l);
            }
        }
        vdict! { "image" => &conv::texture(&c, false), "at" => Rect2::new(Vector2::new(v.x, v.z), Vector2::new(v.w as f32 * v.step, v.h as f32 * v.step)) }
    }
    /// One at once, for a photograph.
    #[func]
    fn map_chart(&mut self, x: f32, z: f32, step: f32, w: i32, h: i32) -> Option<Gd<ImageTexture>> {
        let map = self.land.as_ref()?.map.clone();
        let ways = self.ways()?;
        Some(conv::texture(&chart::draw(&map, &View { x, z, step: step.max(0.05), w: w.clamp(8, 4096), h: h.clamp(8, 4096) }, &ways.1, &ways.2, Layers::default()), false))
    }
    /// How many metres of world the map shows from edge to edge.
    #[func]
    fn map_wide(&self) -> f32 {
        self.land.as_ref().map_or(32768.0, |l| l.map.metres())
    }

    // ------------------------------------------------------------- who and what is on it

    /// Everywhere the player knows of; and in creative mode, everywhere.
    #[func]
    fn map_places(&self) -> VarArray {
        let Some(l) = &self.land else { return VarArray::new() };
        self.stage(|st| {
            let s = &st.soc;
            let mine = s.p(PLAYER).home.map(|h| h.town);
            l.history
                .places
                .iter()
                .filter_map(|p| {
                    let ken = s.bearings.of(p.id);
                    if ken == Ken::Not && !st.creative {
                        return None;
                    }
                    let folk = if (p.id as usize) < s.towns.len() { s.souls(p.id as usize) } else { 0 };
                    let (sort, size) = sort_of(l, p.id as usize, folk);
                    Some(
                        vdict! {
                            "id" => p.id as i64, "name" => p.name.as_str(), "sort" => sort as i64, "what" => sort.text(), "size" => size as i64, "culture" => p.culture as i64, "people_name" => if p.lost() { "whoever was here before" } else if p.kind == Size::Nest { "the cuckoos" } else { PEOPLES[(p.culture as usize).min(9)] },
                            "at" => Vector3::new(p.x as f32, 0.0, p.z as f32), "founded" => bloom_core::civ::history::said(p.founded).as_str(), "gone" => (p.ended.is_some() || p.kind == Size::Ruin) && folk == 0, "hidden" => p.kept(), "ken" => ken as i64, "folk" => folk as i64,
                            "wealth" => p.wealth, "radius" => l.towns[p.id as usize].radius, "mine" => mine == Some(p.id), "capital" => p.kind == Size::Capital, "tone" => realm_colour(p.culture),
                        }
                        .to_variant(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
    }
    /// The kinds of settlement, in the order of the key: what each is called.
    #[func]
    fn map_sorts() -> PackedStringArray {
        bearings::Sort::ALL.iter().map(|s| GString::from(s.text())).collect::<Vec<_>>().into()
    }
    #[func]
    fn map_realms() -> VarArray {
        (0..10u8).map(|c| vdict! { "name" => PEOPLES[c as usize], "tone" => realm_colour(c) }.to_variant()).collect()
    }
    /// Every kind of thing that `map_finds` may come up with. Each of them needs a line in the key.
    #[func]
    fn map_kinds() -> PackedStringArray {
        FINDS.iter().map(|k| GString::from(*k)).collect::<Vec<_>>().into()
    }
    /// Landmarks one has seen, whatever one has been told is lying about, camps, one's own four walls, and where androids are taken apart in
    /// the towns one has heard of.
    #[func]
    fn map_finds(&self) -> VarArray {
        let Some(l) = &self.land else { return VarArray::new() };
        self.stage(|st| {
            let s = &st.soc;
            let mut v = VarArray::new();
            let mut add = |kind: &str, at: [f32; 2], name: &str, note: String| v.push(&vdict! { "kind" => kind, "at" => Vector3::new(at[0], 0.0, at[1]), "name" => name, "note" => note.as_str() }.to_variant());
            for (i, w) in l.map.wonders.iter().enumerate() {
                if st.creative || s.bearings.sights.contains(&(i as u16)) {
                    add("wonder", [w.x as f32, w.z as f32], &bloom_core::life::talk::cap(&w.name()), "You have stood in front of it.".into());
                }
            }
            for f in s.found_for_you() {
                let kind = match f.sort { Kind::Wonder => "wonder", Kind::Cave => "cave", Kind::Ore => "ore", Kind::Gems => "gem", Kind::Timber => "wood", Kind::Plants => "herb", Kind::Fish => "fish", Kind::Room => "room", _ => continue };
                if kind == "wonder" && l.map.wonders.iter().enumerate().any(|(i, w)| (w.x - f.at[0]).abs() + (w.z - f.at[2]).abs() < 40 && s.bearings.sights.contains(&(i as u16))) {
                    continue;
                }
                let who = if f.by > PLAYER { s.p(f.by).given.clone() } else { "somebody".into() };
                add(kind, [f.at[0] as f32, f.at[2] as f32], &bloom_core::life::talk::cap(&f.what), format!("{who} came upon it, {} ago.", days((s.clock.t - f.t) / 1440.0)));
            }
            // (what is left of a fire is remembered for some days, by those who go looking for people)
            for c in s.camps.iter().filter(|c| s.clock.t < c.until) {
                let home = s.treks.iter().find(|t| t.id == c.trek).map(|t| t.home);
                if st.creative || home.is_some_and(|h| s.bearings.of(h) >= Ken::Told) {
                    add("camp", [c.at[0], c.at[2]], "A camp", format!("{} of them round a fire.", c.n));
                }
            }
            let me = s.p(PLAYER);
            if let Some(h) = me.home {
                let e = s.entry((h.town, h.lot));
                add("home", [e[0], e[2]], "Home", "Your own bed.".into());
            }
            if let Some(h) = me.post {
                let e = s.entry((h.town, h.lot));
                add("work", [e[0], e[2]], "Work", "Where you are expected.".into());
            }
            for q in s.premises.iter().filter(|q| q.owner == PLAYER) {
                add("shop", [(q.lo.0 + q.hi.0) as f32 * 0.5, (q.lo.2 + q.hi.2) as f32 * 0.5], &q.firm.name, "You built it.".into());
            }
            for y in s.yards_known(st.creative) {
                add("reclaim", y.at, &y.name, y.note);
            }
            v
        })
        .unwrap_or_default()
    }
    /// Who is abroad: parties of explorers from places one knows of, carts and coaches on the road, whoever is with one,
    /// those one keeps an eye on, one's animals, and machines that have been seen.
    #[func]
    fn map_life(&self) -> VarArray {
        let me = self.play.pos;
        self.stage(|st| {
            let s = &st.soc;
            let now = s.clock.t;
            let near = |p: [f32; 3], r: f32| (p[0] - me.x).hypot(p[2] - me.z) < r;
            let mut v = VarArray::new();
            for t in s.treks.iter().filter(|t| t.leg != Leg::Pack) {
                let p = t.at(now);
                if !(st.creative || s.bearings.of(t.home) >= Ken::Told || near(p, 500.0)) {
                    continue;
                }
                let h = &s.land.history.places[t.home as usize];
                let path: PackedVector2Array = t.path.iter().rev().take(26).rev().map(|c| Vector2::new(c.0 as f32 * 32.0 + 16.0, c.1 as f32 * 32.0 + 16.0)).collect::<Vec<_>>().into();
                let who: Vec<&str> = t.who.iter().filter(|i| **i != t.lead).map(|i: &Id| s.p(*i).given.as_str()).collect();
                let doing = match t.leg { Leg::Pack => "packing", Leg::Walk => if t.back { "on the way home" } else { "walking" }, Leg::Look => "looking at something", Leg::Rest => "resting their feet", Leg::Camp => "camped for the night", Leg::Fall => if s.clock.is_night() { "in among the houses, with blackened faces" } else { "in among the houses, with their hands in the tills" } };
                let note = format!("Of {}, {}. {doing}{}.", h.name, t.aim.text(s), if who.is_empty() { String::new() } else { format!(", with {}", who.join(", ")) });
                v.push(&vdict! { "kind" => "party", "id" => t.id as i64, "who" => t.lead as i64, "at" => Vector3::new(p[0], p[1], p[2]), "name" => s.p(t.lead).given.as_str(), "more" => who.len() as i64, "culture" => h.culture as i64, "tone" => realm_colour(h.culture), "note" => bloom_core::life::talk::cap(&note).as_str(), "path" => &path }.to_variant());
            }
            for (who, t) in s.fleet.trips.iter().filter(|t| t.1.gone && t.1.far > 260.0) {
                let (at, _) = t.at(now);
                let (Some(c), p) = (s.fleet.get(t.id), s.p(*who)) else { continue };
                let home = p.town;
                if !(st.creative || s.bearings.of(home) >= Ken::Told || near([at.x, 0.0, at.y], 500.0)) {
                    continue;
                }
                let culture = s.land.history.places[home as usize].culture;
                v.push(&vdict! { "kind" => "cart", "id" => t.id as i64, "who" => *who as i64, "at" => Vector3::new(at.x, 0.0, at.y), "name" => p.given.as_str(), "more" => 0, "culture" => culture as i64, "tone" => realm_colour(culture), "note" => format!("In a {}, on the road from {}.", c.title(), s.land.history.places[home as usize].name).as_str() }.to_variant());
            }
            for a in st.live.iter().flatten().filter(|a| s.p(a.id).follows == PLAYER) {
                v.push(&vdict! { "kind" => "with", "id" => a.id as i64, "who" => a.id as i64, "at" => conv::v3(a.pos), "name" => s.p(a.id).given.as_str(), "more" => 0, "tone" => Color::from_rgb(0.62, 0.96, 0.62), "note" => "With you." }.to_variant());
            }
            for p in s.people.iter().skip(2).filter(|p| p.alive() && (p.favourite || p.partner == PLAYER || p.mother == PLAYER || p.father == PLAYER) && p.follows != PLAYER) {
                let w = s.whereabouts(p.id);
                v.push(&vdict! { "kind" => "dear", "id" => p.id as i64, "who" => p.id as i64, "at" => Vector3::new(w[0], w[1], w[2]), "name" => p.given.as_str(), "more" => 0, "tone" => Color::from_rgb(1.0, 0.56, 0.72), "note" => s.status(p.id).as_str() }.to_variant());
            }
            for b in st.herd.iter().filter(|b| b.alive()) {
                let q = b.kind();
                let (kind, note) = if b.owner == PLAYER { ("tame", "Yours.") } else if q.machine { ("machine", "Keep away from it.") } else if q.size[1] > 0.55 && b.owner == 0 && b.pen == 0.0 && b.hitch == 0 { ("herd", "") } else { continue };
                v.push(&vdict! { "kind" => kind, "id" => b.id as i64, "who" => 0, "at" => conv::v3(b.pos), "name" => q.name, "more" => 0, "tone" => if q.machine { realm_colour(9) } else { Color::from_rgb(0.86, 0.80, 0.58) }, "note" => note }.to_variant());
            }
            for id in s.fleet.of(PLAYER) {
                if let Some(c) = s.fleet.get(*id) {
                    v.push(&vdict! { "kind" => "mine", "id" => *id as i64, "who" => 0, "at" => conv::v3(c.pos), "name" => bloom_core::life::talk::cap(&c.title()).as_str(), "more" => 0, "tone" => Color::from_rgb(0.62, 0.86, 0.96), "note" => "Where you left it." }.to_variant());
                }
            }
            v
        })
        .unwrap_or_default()
    }
    /// Lines from place to place: `trade`, between those that deal with one another; `trail`, the way one has come oneself.
    #[func]
    fn map_lines(&self) -> VarDictionary {
        let q = self.play.sky;
        let what = if q.thunder > 0.35 { "a thunderstorm" } else if q.snowing && q.rain > 0.04 { "snow" } else if q.rain > 0.5 { "heavy rain" } else if q.rain > 0.04 { "rain" } else if q.fog > 0.5 { "fog" } else if q.cloud > 0.7 { "an overcast sky" } else if q.cloud > 0.3 { "clouds" } else { "a clear sky" };
        let sky = format!("{what}, {:.0}°", q.temp);
        self.stage(|st| {
            let s = &st.soc;
            let at = |i: u16| { let p = &s.land.history.places[i as usize]; Vector2::new(p.x as f32, p.z as f32) };
            let known = |i: u16| st.creative || s.bearings.of(i) >= Ken::Told;
            let mut pairs: Vec<(u16, u16)> = s.near.iter().flat_map(|(a, v)| v.iter().map(move |b| (*a.min(b), *a.max(b)))).chain(s.pacts.iter().filter(|p| *p.1 > 0.0).map(|p| (p.0 .0.min(p.0 .1), p.0 .0.max(p.0 .1)))).filter(|(a, b)| a != b && known(*a) && known(*b)).collect();
            pairs.sort_unstable();
            pairs.dedup();
            let trade: PackedVector2Array = pairs.iter().flat_map(|(a, b)| [at(*a), at(*b)]).collect::<Vec<_>>().into();
            let trail: PackedVector2Array = s.bearings.trail.iter().map(|c| Vector2::new(c.0 as f32 * 32.0 + 16.0, c.1 as f32 * 32.0 + 16.0)).collect::<Vec<_>>().into();
            vdict! { "trade" => &trade, "trail" => &trail, "roads" => s.land.roads.count() as i64, "paths" => s.tracks.values().filter(|v| **v >= 2.0).count() as i64, "rivers" => s.land.map.reaches.len() as i64, "sky" => sky.as_str() }
        })
        .unwrap_or_default()
    }
    /// The ground plan of a settlement: `houses` (four numbers each: where its corner is, how wide
    /// and how deep), `names` and `signs` to go with them, and `streets` (five each: from where to
    /// where, and how wide). `ground` is a picture of what lies open, as wide as `wide` metres, and `over` what goes over the streets on legs, or over the
    /// water (five each again: from where to where, and what it is: `town::run`).
    #[func]
    fn town_plan(&self, id: i64) -> VarDictionary {
        let Some(t) = self.land.as_ref().and_then(|l| l.towns.get(id as usize)) else { return VarDictionary::new() };
        let (mut houses, mut names, mut signs) = (PackedFloat32Array::new(), PackedStringArray::new(), PackedStringArray::new());
        let called: Vec<String> = self.stage(|st| (0..t.lots.len()).map(|i| st.soc.lots.get(&(t.place, i as u16)).map_or(String::new(), |f| f.name.clone())).collect()).unwrap_or_default();
        for (i, l) in t.lots.iter().enumerate().filter(|l| self.land.as_ref().is_some_and(|q| q.stands((t.place, l.0 as u16)))) {
            let (w, d) = l.stand.span();
            for v in [l.stand.x as f32, l.stand.z as f32, w as f32, d as f32] {
                houses.push(v);
            }
            let a = l.arch();
            let n = called.get(i).filter(|n| !n.is_empty()).map_or_else(|| a.name.to_string(), |n| format!("{n}, {}", a.name));
            names.push(&GString::from(&n));
            signs.push(bloom_core::civ::arch::house_sign(l.order.works_as()));
        }
        let streets: PackedFloat32Array = t.streets.iter().flat_map(|s| [s.a[0], s.a[1], s.b[0], s.b[1], s.half * 2.0]).collect::<Vec<_>>().into();
        // each neighbourhood about the middle of its share, and each street along its longest stretch
        let mut mid: Vec<(i64, i64, i64)> = vec![(0, 0, 0); t.wards.len()];
        for b in (0..t.n).step_by(8) {
            for a in (0..t.n).step_by(8) {
                let (x, z) = (t.x0 + a, t.z0 + b);
                if let Some(k) = t.ward_ix(x, z).filter(|_| ((x - t.x0 - t.n / 2) as f32).hypot((z - t.z0 - t.n / 2) as f32) < t.radius) {
                    let m = &mut mid[k];
                    *m = (m.0 + x as i64, m.1 + z as i64, m.2 + 1);
                }
            }
        }
        let wards: VarArray = t.wards.iter().zip(&mid).filter(|(_, m)| m.2 > 2).map(|(w, m)| vdict! { "name" => w.name.as_str(), "says" => w.kind.says(), "kind" => format!("{:?}", w.kind).as_str(), "at" => Vector2::new((m.0 / m.2) as f32, (m.1 / m.2) as f32), "size" => m.2 * 64 }.to_variant()).collect();
        let ways: VarArray = t.ways.iter().enumerate().filter_map(|(k, n)| {
            let s = t.streets.iter().filter(|s| s.name as usize == k + 1).max_by(|a, b| { let l = |s: &bloom_core::civ::town::Street| (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]); l(a).total_cmp(&l(b)) })?;
            Some(vdict! { "name" => n.as_str(), "a" => Vector2::new(s.a[0], s.a[1]), "b" => Vector2::new(s.b[0], s.b[1]) }.to_variant())
        }).collect();
        let side = (t.n / 2).clamp(16, 1024);
        let mut open = bloom_core::color::Canvas::new(side, side);
        bloom_core::civ::ground::chart(&mut open, &View { x: t.x0 as f32, z: t.z0 as f32, step: t.n as f32 / side as f32, w: side, h: side }, t);
        let over: PackedFloat32Array = t.runs.iter().filter(|r| bloom_core::civ::town::run::over(r.sort) || r.sort == bloom_core::civ::town::run::SPAN).flat_map(|r| [r.a[0], r.a[1], r.b[0], r.b[1], r.sort as f32]).collect::<Vec<_>>().into();
        vdict! { "ground" => &conv::texture(&open, false), "over" => &over, "wards" => &wards, "ways" => &ways, "houses" => &houses, "names" => &names, "signs" => &signs, "streets" => &streets, "at" => Vector2::new(t.x0 as f32, t.z0 as f32), "wide" => t.n as f32 }
    }
    /// Everywhere with a name, whether one knows of it or not: for whoever is testing.
    #[func]
    fn places(&self) -> VarArray {
        let Some(l) = &self.land else { return VarArray::new() };
        let folk: Vec<usize> = self.stage(|st| (0..st.soc.towns.len()).map(|t| st.soc.souls(t)).collect()).unwrap_or_default();
        l.history
            .places
            .iter()
            .map(|p| {
                vdict! {
                    "id" => p.id as i64, "name" => p.name.as_str(), "kind" => format!("{:?}", p.kind).as_str(), "culture" => p.culture as i64, "people_name" => if p.lost() { "whoever was here before" } else { PEOPLES[(p.culture as usize).min(9)] }, "at" => Vector3::new(p.x as f32, 0.0, p.z as f32),
                    "founded" => bloom_core::civ::history::said(p.founded).as_str(), "gone" => p.ended.is_some(), "folk" => folk.get(p.id as usize).copied().unwrap_or(0) as i64, "wealth" => p.wealth, "purpose" => p.purpose.as_str(),
                }
                .to_variant()
            })
            .collect()
    }
    /// What is remembered of a place, and what has lately happened there.
    #[func]
    fn place_story(&self, id: i64) -> VarDictionary {
        let Some(l) = &self.land else { return VarDictionary::new() };
        let past: PackedStringArray = l.history.about(id as u16).iter().map(|e| GString::from(&format!("{}. {}", bloom_core::civ::history::said(e.year), e.text))).collect::<Vec<_>>().into();
        let news: PackedStringArray = self.stage(|st| st.soc.towns[id as usize].news.iter().rev().take(8).map(|n| GString::from(n.text.as_str())).collect::<Vec<_>>()).unwrap_or_default().into();
        let p = &l.history.places[id as usize];
        // what is told of it (`civ::annals`): how it began, who came of it, how it stands with the others, and what is only said
        let w = &l.history.lore;
        let id = id as u16;
        let list = |v: Vec<String>| -> PackedStringArray { v.iter().map(|s| GString::from(s.as_str())).collect::<Vec<_>>().into() };
        let said = list(w.legends_of(id).map(str::to_string).collect());
        let began = list(w.founding(id).map(str::to_string).into_iter().collect());
        let souls = list(w.souls_of(id).map(|q| q.text.clone()).collect());
        let bonds = list(w.bonds_of(id).map(|b| b.text.clone()).collect());
        // and what the player has found out that nobody will say
        let secret = self.stage(|st| {
            let k = w.secret_of(id)?;
            if st.soc.truths.contains(&id) { Some(vec![k.truth.clone()]) } else if st.soc.clues.contains(&id) { Some(vec![format!("{} Something may still lie {}.", k.clue, k.spot)]) } else { None }
        }).flatten().unwrap_or_default();
        let secret = list(secret);
        let folk = list(bearings::folklore(&l.history, id));
        vdict! { "past" => &past, "news" => &news, "said" => &said, "folk" => &folk, "began" => &began, "souls" => &souls, "bonds" => &bonds, "secret" => &secret, "ruler" => l.history.ruler(p.culture) }
    }

    // ------------------------------------------------------------- what one has written on it

    #[func]
    fn map_books(&self) -> VarArray {
        self.stage(|st| st.soc.bearings.books.iter().map(|b| vdict! { "place" => b.place.map_or(-1, |p| p as i64), "at" => Vector2::new(b.at[0], b.at[1]), "name" => b.name.as_str() }.to_variant()).collect()).unwrap_or_default()
    }
    /// Write an address down, or strike it out. Whether it is there now. `place`: which settlement, or -1.
    #[func]
    fn map_book(&self, place: i64, at: Vector2, name: GString) -> bool {
        self.stage(|st| st.soc.bearings.book(Book { place: (place >= 0).then_some(place as u16), at: [at.x, at.y], name: name.to_string() })).unwrap_or(false)
    }
    #[func]
    fn map_pins(&self) -> VarArray {
        self.stage(|st| st.soc.bearings.pins.iter().map(|b| vdict! { "id" => b.id as i64, "at" => Vector2::new(b.at[0], b.at[1]), "name" => b.name.as_str() }.to_variant()).collect()).unwrap_or_default()
    }
    /// Put a pin in, or take out the one that is there already (within so many metres). Whether there is one now.
    #[func]
    fn map_pin(&self, at: Vector2, within: f32) -> bool {
        self.stage(|st| {
            let b = &mut st.soc.bearings;
            if b.unpin([at.x, at.y], within) {
                return false;
            }
            let n = b.pins.len() + 1;
            b.pin([at.x, at.y], format!("Pin {n}"));
            true
        })
        .unwrap_or(false)
    }
    /// How close one last looked (0 if one never has); and to remember it.
    #[func]
    fn map_zoom(&self, set: f32) -> f32 {
        self.stage(|st| {
            if set > 0.0 {
                st.soc.bearings.zoom = set;
            }
            st.soc.bearings.zoom
        })
        .unwrap_or(0.0)
    }
    /// A map that somebody drew here is unfolded: how many places one had not heard of are on it.
    #[func]
    fn map_unfold(&self) -> i64 {
        self.stage(|st| st.unfold() as i64).unwrap_or(0)
    }
    /// For testing: somebody founds a hamlet on open ground not far from here. Which place it is, or -1.
    #[func]
    fn show_new_place(&self) -> i64 {
        let me = self.play.pos;
        self.stage(|st| {
            let land = st.soc.land.clone();
            let near = land.history.places.iter().filter(|p| p.culture < 9).min_by_key(|p| ((p.x as f32 - me.x).powi(2) + (p.z as f32 - me.z).powi(2)) as i64)?;
            let spot = land.open_ground((near.x, near.z), 500.0)?;
            let id = land.found(bloom_core::civ::history::Settlement { id: 0, name: "Nowhere Before".into(), kind: Size::Hamlet, people: 14, ended: None, purpose: String::new(), x: spot.0, z: spot.1, ..near.clone() });
            st.soc.towns.resize_with(land.towns.len(), Default::default);
            Some(id as i64)
        })
        .flatten()
        .unwrap_or(-1)
    }
    /// For testing: somebody who comes along wherever one goes.
    #[func]
    fn show_friend(&self, id: i64) {
        self.stage(|st| {
            let id = id as Id;
            if st.soc.people.get(id as usize).is_some_and(|p| p.alive()) {
                st.soc.p_mut(id).follows = PLAYER;
                st.soc.drop_errand(id);
                if let Some(a) = st.get_mut(id) {
                    a.halt();
                    a.react = bloom_core::life::live::React::Follow { who: PLAYER };
                }
            }
        });
    }
    /// For testing: know a place as well as this (0 not, 1 told, 2 seen, 3 been).
    #[func]
    fn map_learn(&self, place: i64, ken: i64) {
        self.stage(|st| st.soc.bearings.learn(place as u16, [Ken::Not, Ken::Told, Ken::Seen, Ken::Been][ken.clamp(0, 3) as usize]));
    }

    // ------------------------------------------------------------- going there

    /// What it would be to go to a place from here: `far` in metres, `foot` in hours, `coach` in hours and `fare` in coins (or
    /// `no_coach`, why not), `why` one cannot go at all, and `line`, the way.
    #[func]
    fn travel_quote(&self, to: i64) -> VarDictionary {
        self.stage(|st| {
            let q = st.quote(to.clamp(0, u16::MAX as i64) as u16);
            let line: PackedVector2Array = q.line.iter().map(|p| Vector2::new(p[0], p[1])).collect::<Vec<_>>().into();
            vdict! { "far" => q.far, "foot" => q.foot, "wheels" => q.wheels, "coach" => q.coach.map_or(-1.0, |c| c.0), "fare" => q.coach.map_or(0.0, |c| c.1), "no_coach" => q.no_coach, "why" => q.why.as_deref().unwrap_or(""), "line" => &line }
        })
        .unwrap_or_default()
    }
    /// Set out. Nothing, or why not.
    #[func]
    fn travel(&mut self, to: i64, coach: bool) -> GString {
        let r = self.stage(|st| st.set_off(to.clamp(0, u16::MAX as i64) as u16, if coach { By::Coach } else { By::Foot }));
        match r {
            Some(Ok(())) => {
                self.play.ride = None;
                GString::new()
            }
            Some(Err(e)) => GString::from(&e),
            None => "Not now.".into(),
        }
    }
    /// How far along one is: `on`, `done` 0..1, `left` in hours, `where` on the map, `time`, `notes`; and `at`, once one is there.
    #[func]
    fn travelling(&self) -> VarDictionary {
        self.peek(|st| {
            let Some(t) = &st.trip else { return vdict! { "on" => false } };
            let w = t.whereabouts();
            let notes: PackedStringArray = t.notes.iter().map(|n| GString::from(n)).collect::<Vec<_>>().into();
            let line: PackedVector2Array = t.line.iter().map(|p| Vector2::new(p[0], p[1])).collect::<Vec<_>>().into();
            let c = st.soc.clock;
            let mut d = vdict! {
                "on" => true, "done" => t.done(), "left" => t.left, "hours" => t.hours, "where" => Vector2::new(w[0], w[1]), "notes" => &notes, "line" => &line, "to" => t.to as i64, "with" => t.with.len() as i64,
                "coach" => t.by == By::Coach, "hour" => c.hour(), "time" => format!("{}, {:02}:{:02}", c.date(), c.hour() as i32, (c.hour().fract() * 60.0) as i32).as_str(),
            };
            if let Some(at) = t.at {
                d.set("at", conv::v3(at));
            }
            d
        })
        .unwrap_or_default()
    }
    /// Turn round. One is where one was, some hours later.
    #[func]
    fn travel_off(&self) -> bool {
        self.stage(|st| st.turn_back()).unwrap_or(false)
    }
    /// One is there and there is ground to stand on: get down. Where one has come to, and what there is to tell of the road.
    #[func]
    fn travel_end(&mut self, at: Vector3) -> VarDictionary {
        let r = self.stage(|st| st.step_down(conv::g3(at))).flatten();
        self.player_at(at);
        match r {
            Some((name, notes)) => {
                let v: PackedStringArray = notes.iter().map(|n| GString::from(n)).collect::<Vec<_>>().into();
                vdict! { "name" => name.as_str(), "notes" => &v }
            }
            None => VarDictionary::new(),
        }
    }
}

fn days(d: f64) -> String {
    let n = (d / 1.0).max(0.0);
    if n < 1.0 { "less than a day".into() } else if n < 2.0 { "a day".into() } else { format!("{} days", n as i32) }
}
