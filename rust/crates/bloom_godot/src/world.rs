//! `BloomWorld`: the running game, as the engine sees it.

use crate::sky::BloomSky;
use crate::terrain::BloomTerrain;
use bloom_core::time::{Clock, DAY, HOUR};
use bloom_core::civ::arch;
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::land::Land;
use bloom_core::civ::place::Exhibit;
use bloom_core::civ::plan::Order;
use bloom_core::world::gen::{Generator, Overlay};
use bloom_core::world::map::{mi, Biome, Map, CELL, MAP};
use bloom_core::world::weather::{Local, Weather};
use godot::classes::{ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;
use std::sync::Arc;

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomWorld {
    base: Base<Node3D>,
    #[var]
    terrain: Option<Gd<BloomTerrain>>,
    #[var]
    sky: Option<Gd<BloomSky>>,
    #[init(val = Clock::new(612, 4))]
    clock: Clock,
    weather: Option<Weather>,
    /// Test hook: pins the local weather to one state.
    pinned: Option<Local>,
    shown: Vec<(String, Vector3, Vector3)>,
    pub land: Option<Arc<Land>>,
    roof_at: (i32, i32),
    roof_age: f32,
    ground_age: f32,
    #[export]
    #[init(val = 1.0)]
    time_scale: f64,
    #[export]
    #[init(val = 2.5)]
    budget_ms: f32,
}

fn shader(path: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    if let Some(s) = ResourceLoader::singleton().load(path).and_then(|r| r.try_cast::<Shader>().ok()) {
        m.set_shader(&s);
    }
    m
}

impl BloomWorld {
    /// `exhibit=<culture>` lays its buildings out on a field: `only` filters by name,
    /// `first`/`count` page through them, `tier` fixes wealth.
    fn exhibit(&mut self, opts: &VarDictionary, map: &Map) -> Option<Arc<dyn Overlay>> {
        let int = |k: &str| opts.get(k).and_then(|v| v.try_to::<i64>().ok());
        let culture = int("exhibit")? as u8;
        let only = opts.get("only").and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).unwrap_or_default();
        let (first, count) = (int("first").unwrap_or(0) as usize, int("count").unwrap_or(12) as usize);
        let list: Vec<Order> = (0..arch::COUNT as u16)
            .filter(|a| arch::builds(culture, *a) && (only.is_empty() || only.split(',').any(|o| arch::ARCHES[*a as usize].name == o.replace('_', " "))))
            .skip(first)
            .take(count)
            .map(|a| {
                let t = arch::ARCHES[a as usize].tier;
                let tier = int("tier").map_or((t.0 + t.1 + 1) / 2, |v| (v as u8).clamp(t.0, t.1));
                Order { arch: a, culture, tier, seed: int("vary").unwrap_or(1) as u64 * 7919 + a as u64, attached: [false; 4], w: 0, d: 0 }
            })
            .collect();
        // somewhere green and dry near the middle
        let i = (0..(MAP * MAP) as usize)
            .filter(|i| map.biome[*i] == Biome::Meadow as u8 && map.near[*i].is_empty() && map.lake[*i] == 0.0)
            .min_by_key(|i| (*i as i32 % MAP - MAP / 2).pow(2) + (*i as i32 / MAP - MAP / 2).pow(2))? as i32;
        let (x, z) = (i % MAP * 32, i / MAP * 32);
        let y = map.ground(x as f32, z as f32).0 as i32 + 3;
        let e = Exhibit::new(x, z, y, int("wide").unwrap_or(120) as i32, &list);
        self.shown = e
            .items
            .iter()
            .map(|p| {
                let s = &p.stand;
                let (w, d) = s.span();
                let h = p.plan.bulk.iter().map(|b| b.hi[1]).max().unwrap_or(5);
                (
                    arch::title(p.plan.order.arch, culture).to_string(),
                    Vector3::new(s.x as f32 + w as f32 * 0.5, y as f32 + 1.0, s.z as f32 + d as f32 * 0.5),
                    Vector3::new(w as f32, h as f32, d as f32),
                )
            })
            .collect();
        Some(Arc::new(e))
    }
}

#[godot_api]
impl BloomWorld {
    /// Raise a world. Options: `seed`, `view`, `horizon`.
    #[func]
    fn open(&mut self, opts: VarDictionary) {
        let int = |k: &str, d: i64| opts.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(d);
        let map = Arc::new(Map::generate(int("seed", 1) as u64));
        let mut over = self.exhibit(&opts, &map);
        if over.is_none() && int("wild", 0) == 0 {
            let land = Arc::new(Land::settle(map.clone(), History::write(&map), &|_, _| {}));
            self.land = Some(land.clone());
            over = Some(land);
        }
        let mut terrain = BloomTerrain::new_alloc();
        let mut sky = BloomSky::new_alloc();
        self.base_mut().add_child(&sky);
        let mats = ["solid", "cut", "blend"].map(|n| shader(&format!("res://shaders/voxel_{n}.gdshader")));
        let far = shader("res://shaders/far.gdshader");
        {
            let mut t = terrain.bind_mut();
            t.start(mats.clone(), far, int("view", 9) as i32, Arc::new(Generator { map: map.clone(), over }), Arc::default());
        }
        let tiles = BloomTerrain::textures();
        let climate = terrain.bind().climate();
        for mut m in mats {
            if let Some(t) = &tiles {
                m.set_shader_parameter("tiles", &t.to_variant());
            }
            if let Some(c) = &climate {
                m.set_shader_parameter("climate", &c.to_variant());
            }
            sky.bind_mut().listen(m);
        }
        for mut m in terrain.bind().far_materials().iter_shared() {
            if let Some(c) = &climate {
                m.set_shader_parameter("climate", &c.to_variant());
            }
            sky.bind_mut().listen_far(m);
        }
        self.base_mut().add_child(&terrain);
        let mut w = Weather::new(&map);
        w.spin_up(&self.clock);
        sky.bind_mut().set_ground(w.picture());
        self.weather = Some(w);
        self.terrain = Some(terrain);
        self.sky = Some(sky);
        self.roof_age = 99.0;
    }

    /// Where the exhibited buildings stand: centre and size, for the camera.
    #[func]
    fn exhibits(&self) -> VarArray {
        self.shown.iter().map(|(n, a, b)| vdict! { "name" => n.as_str(), "at" => *a, "size" => *b }.to_variant()).collect()
    }

    /// The middle of the largest place of a kind: `capital town village hamlet works ruin`.
    #[func]
    fn find_place(&self, culture: i32, kind: GString) -> Vector3 {
        let Some(l) = &self.land else { return Vector3::ZERO };
        let k = match kind.to_string().as_str() { "town" => Kind::Town, "village" => Kind::Village, "hamlet" => Kind::Hamlet, "works" => Kind::Works, "ruin" => Kind::Ruin, "outpost" => Kind::Outpost, _ => Kind::Capital };
        let p = l.history.places.iter().filter(|p| p.kind == k && (p.culture as i32 == culture || culture < 0)).max_by_key(|p| p.people);
        p.map_or(Vector3::ZERO, |p| {
            let t = &l.towns[p.id as usize];
            let y = t.ix(p.x, p.z).map_or(80.0, |i| t.h2[i] as f32 * 0.5 + 1.0);
            Vector3::new(p.x as f32 + 0.5, y, p.z as f32 + 0.5)
        })
    }

    #[func]
    fn set_time(&mut self, hour: f32, season: f32) {
        // season 0 is mid-spring; the year opens half a season earlier
        let y = ((season + 0.5) / 4.0).rem_euclid(1.0) as f64;
        let days = (y * self.clock.year_days() as f64).floor();
        self.clock.t = (612.0 * self.clock.year_days() as f64 + days) * DAY + hour as f64 * HOUR;
        if let (Some(w), Some(s)) = (&mut self.weather, &mut self.sky) {
            w.spin_up(&self.clock);
            s.bind_mut().set_ground(w.picture());
        }
    }

    /// Hold the weather still: `cloud rain temp wind fog snow wet`.
    #[func]
    fn pin_weather(&mut self, d: VarDictionary) {
        let f = |k: &str, v: f32| d.get(k).and_then(|x| x.try_to::<f64>().ok()).map_or(v, |x| x as f32);
        let l = Local {
            temp: f("temp", 14.0), humid: f("humid", 0.6), cloud: f("cloud", 0.3), rain: f("rain", 0.0), snowing: f("temp", 14.0) < 0.8,
            wind: glam::Vec2::new(f("wind", 4.0), f("wind", 4.0) * 0.3), fog: f("fog", 0.0), thunder: f("thunder", 0.0), snow: f("snow", 0.0), wet: f("wet", 0.0), front: 0.0,
        };
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        if let Some(s) = &mut self.sky {
            s.bind_mut().set_ground([q(l.snow * 1.4), q(l.wet), q(l.cloud), q(l.rain)].repeat(64 * 64));
        }
        self.pinned = Some(l);
    }

    /// Advance and stream around `cam`. Returns how much is still on its way.
    #[func]
    fn frame(&mut self, dt: f64, cam: Vector3) -> i32 {
        self.clock.t += dt * self.time_scale;
        let (Some(t), Some(s)) = (self.terrain.clone(), self.sky.clone()) else { return 0 };
        let (mut t, mut s) = (t, s);
        let left = t.bind_mut().stream(cam, self.budget_ms);
        let mut tb = t.bind_mut();
        let Some(gen) = tb.gen.clone() else { return left };
        self.roof_age += dt as f32;
        self.ground_age += dt as f32;
        let r = ((cam.x as i32 - 32).div_euclid(4) * 4, (cam.z as i32 - 32).div_euclid(4) * 4);
        if r != self.roof_at || self.roof_age > 1.0 {
            self.roof_at = r;
            self.roof_age = 0.0;
            let h = tb.roofs(r.0, r.1);
            s.bind_mut().set_roof(r.0, r.1, &h);
        }
        if let Some(w) = &mut self.weather {
            w.advance(&self.clock);
            if self.ground_age > 1.0 && self.pinned.is_none() {
                self.ground_age = 0.0;
                s.bind_mut().set_ground(w.picture());
            }
            let l = self.pinned.unwrap_or_else(|| w.at(cam.x, cam.y, cam.z, &self.clock));
            let inside = tb.store.light(cam.x.floor() as i32, cam.y.floor() as i32, cam.z.floor() as i32);
            let inside = (inside >> 12) as f32 / 15.0;
            let (cx, cz) = ((cam.x / CELL) as i32, (cam.z / CELL) as i32);
            let b = gen.map.biome[mi(cx.clamp(0, MAP - 1), cz.clamp(0, MAP - 1))];
            s.bind_mut().drive(dt as f32, &self.clock, &l, inside, b, if b == Biome::Blight as u8 { 1.0 } else { 0.0 });
        }
        tb.sway(dt as f32);
        left
    }

    #[func]
    fn weather_text(&self, at: Vector3) -> GString {
        let Some(w) = &self.weather else { return GString::new() };
        let l = w.at(at.x, at.y, at.z, &self.clock);
        GString::from(&format!("{}  {}  {}, {:.0} C, wind {:.0} m/s", self.clock.date(), self.clock.clock(), l.describe(), l.temp, l.wind.length()))
    }
}
