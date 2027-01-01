//! `BloomWorld`: the running game, as the engine sees it.

use crate::laps::lap;
use crate::cast::Cast;
use crate::conv;
use crate::sim::Sim;
use crate::sky::{BloomSky, Place};
use crate::terrain::BloomTerrain;
use bloom_core::life::folk;
use bloom_core::save::{self, Keeper};
use bloom_core::world::chunk::{Reader, Store};
use bloom_core::world::lit;
use bloom_core::life::society::Society;
use bloom_core::life::stage::{Event, Stage, You};
use parking_lot::Mutex;
use bloom_core::time::{Clock, DAY, HOUR};
use bloom_core::civ::arch;
use bloom_core::civ::history::{History, Kind};
use bloom_core::civ::land::Land;
use bloom_core::civ::place::Exhibit;
use bloom_core::civ::plan::Order;
use bloom_core::world::gen::{Generator, Overlay};
use bloom_core::world::map::{mi, Biome, Map, CELL, MAP};
use bloom_core::world::weather::{Drifts, Local, Weather};
use godot::classes::{ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

type Kept = (std::sync::Weak<Sim>, std::sync::Weak<Land>, std::sync::Weak<Store>);
/// Every world there has been since the game was started.
static WORLDS: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct BloomWorld {
    base: Base<Node3D>,
    #[var]
    pub terrain: Option<Gd<BloomTerrain>>,
    #[var]
    pub sky: Option<Gd<BloomSky>>,
    #[init(val = Clock::new(612, 4))]
    pub clock: Clock,
    pub weather: Option<Weather>,
    /// Test hook: pins the local weather to one state.
    pub pinned: Option<Local>,
    shown: Vec<(String, Vector3, Vector3, VarArray)>,
    pub land: Option<Arc<Land>>,
    pub sim: Option<Arc<Sim>>,
    pub cast: Option<Cast>,
    pub strewn: crate::strewn::Strewn,
    pub fields: crate::field::Fields,
    pub herd: crate::herd::Herd,
    /// furniture with something moving in it
    pub quick: crate::quick::Quick,
    /// tills, lamps, racks, and whatever else runs on somebody's head
    pub heads: crate::heads::Heads,
    /// the scrap works that is near: every machine in it, and whoever they have hold of
    pub works: crate::works::Works,
    /// where everybody in it was in the last picture, for whoever looks for seams (`works_hand.rs`)
    pub seams: crate::works_hand::Seams,
    /// weapons where they are kept
    pub racks: crate::racks::Racks,
    /// and pieces of androids on the racks of whoever deals in them
    pub pegs: crate::parts::Pegs,
    /// lights that somebody has in their hand
    pub lanterns: crate::goods::Lanterns,
    /// something that went less than well in the making, told once
    slip: Arc<Mutex<String>>,
    /// a storyteller is being listened to while the world waits; and: enough of that
    listening: Arc<AtomicBool>,
    enough: Arc<AtomicBool>,
    pub engines: crate::herd::Engines,
    /// parts of buildings that turn
    pub(crate) movers: crate::movers::Movers,
    pub yard: crate::carts::Yard,
    /// fire, air and light of whichever works is near
    pub nest_show: crate::nest_show::NestShow,
    cords: crate::cords::Cords,
    frost: crate::frost::Frost,
    leads: (Vec<(bloom_core::life::person::Id, bloom_core::life::person::Id)>, Vec<bloom_core::life::person::Id>),
    pub air: crate::mill_air::Air,
    /// maps being drawn
    pub charts: crate::bearings::Charts,
    /// chains, link by link
    pub iron: crate::iron::Iron,
    /// the player's end of them, and the capsules
    pub grip: crate::powers::Grip,
    pub(crate) marks: crate::marks::Marks,
    /// frames that words have been kept waiting
    pub late: u8,
    pub lid: crate::lid::Lid,
    /// the small map, when it has been drawn
    pub mini: Arc<Mutex<Option<(bloom_core::color::Canvas, bloom_core::world::chart::View)>>>,
    engine_t: f32,
    heard: u64,
    pub news: Vec<Event>,
    pub play: crate::play::Play,
    /// whose eyes the world is seen with, if they are not the player's own (`agents.rs`)
    pub(crate) peep: crate::agents::Peep,
    pub last_aim: Option<VarDictionary>,
    /// and what stood on the compass and in the canister
    pub last_marks: Option<VarArray>,
    pub last_kept: Option<VarArray>,
    making: Option<std::thread::JoinHandle<Result<Fresh, String>>>,
    /// why the last world could not be made or opened
    trouble: String,
    pub keep: Arc<Mutex<Keeper>>,
    pub keeping: Option<std::thread::JoinHandle<Result<usize, String>>>,
    told: Arc<Mutex<(String, f32)>>,
    opts: VarDictionary,
    #[init(val = Vector3::FORWARD)]
    facing: Vector3,
    /// from where one looked a frame ago
    eye_was: Vector3,
    /// how bright what one looks at is, as a logarithm, and how many glances it took to know
    glare: f32,
    glances: u32,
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

/// A world made but not yet shown.
struct Fresh {
    map: Arc<Map>,
    land: Option<Arc<Land>>,
    soc: Option<Society>,
    /// a world that was put away: its stage, and the ground people have changed
    old: Option<(Box<Stage>, Arc<Store>, Keeper)>,
    weather: Weather,
}

/// Where the folders of those are who have a model for a mind (`agent_npcs`), and the name of this world among them; nothing, if it is one that is never put away.
fn minds_of(opts: &VarDictionary) -> Option<(String, String)> {
    let named = |k: &str| opts.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string()).filter(|s| !s.is_empty());
    named("minds").zip(named("name"))
}
pub fn shader(path: &str) -> Gd<ShaderMaterial> {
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
        // (`mill=metro` or `kuro`: a scrap works by itself, with everything in it: `works_trial.rs`; `hall=meridian` or `kurogane`: the hall of a great one, to try things in, `mill_hall.rs`)
        if opts.contains_key("mill") || opts.contains_key("hall") {
            let (over, room, all) = if opts.contains_key("hall") { crate::mill_hall::raise(map, opts)? } else { crate::works_trial::raise(map, opts)? };
            // (where its own room begins; and every machine: what it is called and which it is, where its foot is, and which way it looks)
            self.shown = vec![("mill".into(), conv::v3(room.translation.into()), Vector3::ZERO, VarArray::new())];
            self.shown.extend(all.into_iter().map(|(n, at, way)| (n, conv::v3(at), conv::v3(way), VarArray::new())));
            return Some(over);
        }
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
                Order { arch: a, culture, tier, seed: int("vary").unwrap_or(1) as u64 * 7919 + a as u64, attached: [false; 4], w: 0, d: 0, look: int("look").unwrap_or(0) as u8, wear: int("wear").unwrap_or(0) as u8, fit: None }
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
                    arch::title(p.plan.order.works_as(), culture).to_string(),
                    Vector3::new(s.x as f32 + w as f32 * 0.5, y as f32 + 1.0, s.z as f32 + d as f32 * 0.5),
                    Vector3::new(w as f32, h as f32, d as f32),
                    // and what is inside it, room by room
                    p.plan.c.rooms.iter().map(|r| {
                        let (a, b) = (s.point(r.x0 as f32, r.z0 as f32), s.point(r.x1 as f32 + 1.0, r.z1 as f32 + 1.0));
                        let lo = Vector3::new(a.0.min(b.0), (s.y + r.y) as f32, a.1.min(b.1));
                        // (the corner with the least standing in it, to look from, and the one across)
                        let corner = |k: usize| (if matches!(k, 1 | 2) { r.x1 as f32 + 0.62 } else { r.x0 as f32 + 0.38 }, if k > 1 { r.z1 as f32 + 0.62 } else { r.z0 as f32 + 0.38 });
                        let clear = |k: usize| {
                            let c = corner(k);
                            p.plan.c.props.iter().filter(|q| (q.pos[1] - r.y as f32).abs() < 2.4).map(|q| { let d = &bloom_core::world::props::DEFS[q.kind as usize].size; (q.pos[0] - c.0).hypot(q.pos[2] - c.1) - d[0].max(d[2]) / 64.0 }).fold(9.0f32, f32::min)
                        };
                        let k = (0..4).max_by(|a, b| clear(*a).total_cmp(&clear(*b))).unwrap_or(0);
                        let at = |k: usize| { let c = corner(k); let w = s.point(c.0, c.1); Vector3::new(w.0, (s.y + r.y) as f32, w.1) };
                        vdict! { "eye" => at(k), "to" => at((k + 2) % 4), "kind" => r.kind, "box" => Aabb::new(lo, Vector3::new((a.0 - b.0).abs(), 3.0, (a.1 - b.1).abs())) }.to_variant()
                    }).collect(),
                )
            })
            .collect();
        Some(Arc::new(e))
    }
}

impl BloomWorld {
    /// Hand the finished world to the renderer.
    fn raise(&mut self, f: Fresh) {
        // (of the world before this one)
        bloom_core::crew::sweep();
        let opts = self.opts.clone();
        let int = |k: &str, d: i64| opts.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(d);
        let map = f.map;
        let (stage, store) = match f.old {
            Some((s, c, k)) => {
                self.keep = Arc::new(Mutex::new(k));
                (Some(*s), c)
            }
            None => (None, Arc::default()),
        };
        let kept = store.clone();
        let mut over = self.exhibit(&opts, &map);
        if over.is_none() {
            self.land = f.land.clone();
            over = f.land.map(|l| l as Arc<dyn Overlay>);
        }
        let mut terrain = BloomTerrain::new_alloc();
        let mut sky = BloomSky::new_alloc();
        self.base_mut().add_child(&sky);
        let mats = ["solid", "cut", "blend", "loose"].map(|n| shader(&format!("res://shaders/voxel_{n}.gdshader")));
        let far = shader("res://shaders/far.gdshader");
        {
            let mut t = terrain.bind_mut();
            t.start(mats.clone(), far, int("view", 9) as i32, Arc::new(Generator { map: map.clone(), over }), store.clone());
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
        sky.bind_mut().set_ground(f.weather.picture(), true);
        terrain.bind_mut().whiten(f.weather.drifts(), true);
        self.weather = Some(f.weather);
        let begun = |s| {
            let mut st = Stage::new(s, store);
            // (there may be somebody of that name and number in the drawer, from a world that was called the same: they are begun with anew)
            if let Some((root, name)) = minds_of(&opts) { st.minds_at(root, &name); }
            st
        };
        if let Some(st) = stage.or_else(|| f.soc.map(begun)) {
            self.clock = st.soc.clock;
            self.sim = Some(Sim::start(st));
            self.cast = Some(Cast::new());
        }
        // (so that somebody can ask one day whether a world that has been put away is really gone)
        let weak = |s: &Option<Arc<Sim>>| s.as_ref().map(Arc::downgrade).unwrap_or_default();
        WORLDS.lock().push((weak(&self.sim), self.land.as_ref().map(Arc::downgrade).unwrap_or_default(), Arc::downgrade(&kept)));
        self.terrain = Some(terrain);
        self.sky = Some(sky);
        self.roof_age = 99.0;
    }

    /// Every fixed machine within sight: which, what, where, and the way it faces.
    fn machinery(&self, c: glam::Vec3) -> Vec<((u16, u16, u16), u8, glam::Vec3, f32)> {
        use bloom_core::civ::canvas::MarkKind;
        let Some(land) = &self.land else { return vec![] };
        let mut v = vec![];
        for t in &land.towns {
            let (dx, dz) = ((t.x0 + t.n / 2) as f32 - c.x, (t.z0 + t.n / 2) as f32 - c.z);
            if dx.hypot(dz) > t.radius + 170.0 {
                continue;
            }
            for (li, l) in t.lots.iter().enumerate() {
                let (w, d) = l.stand.span();
                let far = (l.stand.x as f32 + w as f32 * 0.5 - c.x).hypot(l.stand.z as f32 + d as f32 * 0.5 - c.z);
                if far > 130.0 || !l.geared || !land.stands((t.place, li as u16)) {
                    continue;
                }
                let Some(p) = land.at_hand(t.place, li as u16) else { continue };
                for (k, m) in p.plan.c.marks.iter().enumerate() {
                    if let MarkKind::Machine(n) = m.kind {
                        let (x, z) = l.stand.point(m.at.0 as f32 + 0.5, m.at.2 as f32 + 0.5);
                        let yaw = -(l.stand.dir(m.dir as u8) as f32) * std::f32::consts::FRAC_PI_2;
                        v.push(((t.place, li as u16, k as u16), n, glam::Vec3::new(x, (l.stand.y + m.at.1) as f32 + 0.5, z), yaw));
                    }
                }
            }
        }
        v.sort_by(|a, b| (a.2 - c).length_squared().total_cmp(&(b.2 - c).length_squared()));
        v
    }

    /// The air of the works, once everything that stirs it has been said.
    fn breathe(&mut self) {
        let Some(t) = self.terrain.clone() else { return };
        let store = t.bind().store.clone();
        let mut me: Gd<Node3D> = self.base().clone().upcast();
        lap("mill: air", || self.air.finish(&mut me, &mut crate::mill_air::Blocks(Reader::new(&store))));
    }

    /// Everybody who has set a foot down, or rolled over something, out of doors.
    fn leave_prints(&mut self) {
        let mut v: Vec<(glam::Vec3, f32, f32)> = self.play.print.take().into_iter().collect();
        if let Some(c) = &mut self.cast {
            v.append(&mut c.prints);
        }
        v.append(&mut self.herd.prints);
        let mut ruts = std::mem::take(&mut self.yard.ruts);
        if let Some(c) = &mut self.cast {
            ruts.append(&mut c.ruts);
        }
        let Some(t) = &mut self.terrain else { return };
        if v.is_empty() && ruts.is_empty() {
            return;
        }
        let mut t = t.bind_mut();
        let store = t.store.clone();
        let mut r = Reader::new(&store);
        let mut out = |p: glam::Vec3| r.light(p.x.floor() as i32, (p.y + 0.5).floor() as i32, p.z.floor() as i32) >> 12 == 15;
        for (p, yaw, w) in v {
            if out(p) {
                t.tread.press(p, yaw, w * 2.5, w, 1.0);
            }
        }
        for (a, b, w) in ruts {
            if out(b) {
                t.tread.roll(a, b, w, 0.55);
            }
        }
    }

    /// Take in what the simulation has done and show it.
    fn show_life(&mut self, dt: f32, cam: Vector3, look: Vector3, wind: glam::Vec2) {
        // (whatever the gunsmith has finished meanwhile, one of them a frame; and the fitter)
        crate::arms::frame();
        crate::parts::frame();
        let air = self.sky.as_ref().map_or_else(Default::default, |s| s.bind().air);
        (self.yard.air, self.movers.air) = (air, air);
        if let (None, Some(t)) = (&self.sim, &self.terrain) {
            let (store, night) = (t.bind().store.clone(), self.clock.is_night() as u8 as f32);
            let mut me: Gd<Node3D> = self.base().clone().upcast();
            self.herd.show(dt, conv::g3(cam), conv::g3(look), &mut me, &store, false);
            self.yard.exhibit(&store, conv::g3(cam));
            for _ in 0..24 {
                self.yard.show(dt / 24.0, conv::g3(cam), night, &mut me, &store, false);
            }
        }
        let (Some(sim), Some(mut terrain)) = (self.sim.clone(), self.terrain.clone()) else { return };
        let Some(mut cast) = self.cast.take() else { return };
        let (mut fresh, mut ground, mut pieces) = (vec![], Default::default(), Default::default());
        {
            let mut o = sim.out.lock();
            if o.seq != self.heard {
                self.heard = o.seq;
                if let Some(c) = o.clock {
                    self.clock = c;
                }
                for (id, key, look) in o.looks.drain(..) {
                    cast.order(id, key, look);
                }
                fresh = std::mem::take(&mut o.events);
                (ground, pieces) = (std::mem::take(&mut o.ground), std::mem::take(&mut o.pieces));
                let v = std::mem::take(&mut o.puppets);
                let b = std::mem::take(&mut o.beasts);
                self.grip.tethers.clone_from(&o.tethers);
                cast.kept.clone_from(&o.kept);
                (cast.makes, cast.borne, cast.bears) = (std::mem::take(&mut o.makes), std::mem::take(&mut o.borne), std::mem::take(&mut o.bears));
                (cast.goods, cast.plates) = (std::mem::take(&mut o.goods), std::mem::take(&mut o.plates));
                self.lanterns.hear(std::mem::take(&mut o.lamps));
                self.strewn.hear(std::mem::take(&mut o.bits));
                self.fields.hear(std::mem::take(&mut o.fields));
                self.nest_show.hear(o.nest.take());
                self.nest_show.aloft(std::mem::take(&mut o.aloft));
                self.leads = std::mem::take(&mut o.leads);
                self.heads.hear(std::mem::take(&mut o.doing), std::mem::take(&mut o.seated), std::mem::take(&mut o.states));
                let mills = std::mem::take(&mut o.mills);
                self.works.halves = std::mem::take(&mut o.halves);
                let w: Vec<_> = o.wheels.drain().map(|w| w.1).collect();
                let (all, ride) = (std::mem::take(&mut o.yard), o.ride);
                drop(o);
                self.yard.hear(w, Some(all));
                self.play.rides(ride);
                self.yard.mine = ride.map_or(0, |r| r.0);
                self.works.hear(mills, self.land.as_deref());
                let mut v = v;
                v.extend(self.works.puppets(&cast));
                cast.sucked.extend(fresh.iter().filter_map(|e| if let Event::Sucked { who, .. } = e { Some(*who) } else { None }));
                cast.hear(v);
                if !self.herd.posed {
                    self.herd.hear(b);
                }
            }
        }
        if !ground.is_empty() || !pieces.is_empty() {
            let mut t = terrain.clone();
            let mut t = t.bind_mut();
            // (a column that is lit again is drawn again altogether when that is done, and a piece of it on its own would only get in the way)
            for (x, y, z) in pieces.into_iter().filter(|q: &(i32, i32, i32)| !ground.contains(&(q.0, q.2))) {
                t.redraw(x * 32, y * 32, z * 32);
            }
            // from the middle of a column no light gets out of it: this one and no other, and once
            for (x, z) in ground {
                t.touched(x * 32 + 16, z * 32 + 16);
            }
        }
        for e in &fresh {
            match e {
                Event::Strike { who, part, dir, force, how, .. } => cast.strike(*who, *part, *dir, *force, *how),
                Event::Tugged { dir, force } => {
                    self.grip.jerk += *dir * *force;
                    self.grip.strain = 1.0;
                }
                _ => {}
            }
        }
        self.news.append(&mut fresh);
        cast.wind = glam::Vec3::new(wind.x, 0.0, wind.y);
        (cast.air, self.herd.air, self.engines.air) = (air, air, air);
        let store = terrain.bind().store.clone();
        terrain.bind_mut().tended = self.sim.is_some();
        let mut me: Gd<Node3D> = self.base().clone().upcast();
        let at = conv::g3(cam).floor().as_ivec3();
        let bare = terrain.bind().lidless || store.get(at.x, at.y, at.z).is_some_and(bloom_core::world::block::full_opaque);
        (cast.bare, self.herd.flocks.bare) = (bare, bare);
        let zoom = if self.play.trig.sight > 0.5 { self.play.trig.wield.piece.map_or(1.0, |p| p.glass()) } else { 1.0 };
        (self.herd.flocks.zoom, self.quick.zoom) = (zoom, zoom);
        let eye = if zoom > 1.01 { me.get_viewport().and_then(|v| v.get_camera_3d()).map(|c| c.get_global_transform()) } else { None };
        terrain.bind_mut().glass(zoom, eye.map(|t| (t.origin, -t.basis.col_c())));
        cast.palm = self.grip.palm;
        cast.shackled = self.grip.tethers.iter().map(|t| t.who).collect();
        let night = (0.12 - self.clock.sun_height() * 1.6).clamp(0.0, 1.0);
        let frozen = cast.frozen;
        // (whoever sits in something is drawn where that is, so it goes first)
        lap("- carts", || self.yard.show(if frozen { 0.0 } else { dt }, conv::g3(cam), night, &mut me, &store, false));
        // (and so is whoever sits in a till)
        let mut one = self.sim.as_ref().map(|s| s.you.lock().clone()).unwrap_or_default();
        // (whoever looks out of somebody else is not there to be looked at)
        let away = self.peep.view.who != 0;
        one.here &= !away;
        let rain = self.play.sky.rain;
        self.heads.sitter = cast.sitter;
        lap("- heads and what they run", || self.heads.show(if frozen { 0.0 } else { dt }, conv::g3(cam), conv::g3(look), &one, night, rain, &cast, &mut me, &store, &mut self.air));
        cast.set = self.heads.places();
        // (and whoever a machine of the scrap works has hold of: that goes round them twice, before they are drawn and after)
        let (step, eye_at, facing) = (if frozen { 0.0 } else { dt }, conv::g3(cam), conv::g3(look));
        lap("works: before people", || self.works.before(step, eye_at, facing, &one, night, rain, &mut cast, &mut self.heads.floor, &mut self.air, &mut me, &store));
        lap("- people", || cast.show(dt, cam, look, &mut me, &terrain, &store, &self.yard));
        self.strewn.show(dt, &mut me, &store, &cast.air);
        lap("- fields", || self.fields.show(if frozen { 0.0 } else { dt }, conv::g3(cam), &cast, &mut me));
        if self.nest_show.is_up() { let now = godot::classes::Time::singleton().get_ticks_msec() as f32 / 1000.0; self.nest_show.ships(if frozen { 0.0 } else { dt * sim.speed() }, now, &mut me, &store); }
        if self.nest_show.is_there() { lap("- the nest", || self.nest_show.show(if frozen { 0.0 } else { dt * sim.speed() }, conv::g3(cam), &cast, &mut me, &store, None)); }
        if self.nest_show.is_there() || !self.leads.0.is_empty() || !self.leads.1.is_empty() {
            let want = self.nest_show.cords(&cast, &self.leads);
            let wind = cast.wind;
            lap("- cords", || self.cords.show(if frozen { 0.0 } else { dt }, conv::g3(cam), want, &cast, &mut me, &store, wind));
            if !self.cords.touches.is_empty() { sim.touches.lock().append(&mut self.cords.touches); }
        } else { self.cords.show(0.0, conv::g3(cam), vec![], &cast, &mut me, &store, glam::Vec3::ZERO); }
        { let (cold, wind) = (sim.climate.lock().1, cast.wind); self.frost.show(if frozen { 0.0 } else { dt }, conv::g3(cam), cold, wind, &cast, &mut me, &store); }
        lap("works: after people", || self.works.after(step, eye_at, facing, &one, night, rain, &mut cast, &mut self.heads.floor, &mut self.air, &mut me, &store));
        lap("works: the sheet", || self.heads.floor.flush());
        let shaken = self.works.shakes(if away { conv::g3(cam) } else { self.play.eye });
        if shaken > 0.03 && !frozen { self.news.push(Event::Jolt { force: shaken * 3.0 }); }
        let you = crate::powers::trunk(self.play.pos, self.play.tall, self.play.vel);
        self.iron.show(if frozen { 0.0 } else { dt }, &self.grip.tethers, self.grip.palm, you, &cast, &mut me, &store, cast.wind);
        // (one's own: it is before the eye, a little to the right, and never in a wall)
        if let (Some(no), false) = (self.play.lamp(), frozen || away) { cast.lamps.insert(no, self.play.eye + self.play.look * 0.34 + self.play.look.cross(glam::Vec3::Y).normalize_or_zero() * 0.22 - glam::Vec3::Y * 0.30); }
        lap("- lanterns", || self.lanterns.show(dt, conv::g3(cam), night, &cast.lamps, &mut me));
        cast.lamps.clear();
        self.cast = Some(cast);
        let c = conv::g3(cam);
        lap("- animals", || self.herd.show(dt, c, conv::g3(look), &mut me, &store, frozen));
        let began = crate::laps::began();
        if let Some(land) = self.land.clone() {
            let sim = self.sim.clone();
            let amb = self.sky.as_ref().map_or(Vector3::ONE, |s| s.bind().ambient);
            // whoever is thinking can finish the thought: the smoke will wait
            let st = sim.as_ref().and_then(|s| s.stage.try_lock());
            self.marks.show(if frozen { 0.0 } else { dt }, c, glam::Vec3::new(wind.x, 0.0, wind.y), amb, &mut me, &land, st.as_deref());
        }
        self.engine_t -= dt;
        if self.engine_t <= 0.0 {
            self.engine_t = 0.4;
            let marks = self.machinery(c);
            self.engines.stock(marks, &mut me);
            let near = self.moving(c);
            self.movers.stock(&near, c, &terrain, &mut me);
        }
        self.movers.show(if frozen { 0.0 } else { dt }, c, wind.length(), self.clock.hour(), &store);
        // held still, they are still lit
        self.engines.show(if frozen { 0.0 } else { dt }, c, wind.length(), self.clock.is_night(), &store);
        crate::laps::put("- smoke, machines", began.ms());
    }
}

#[godot_api]
impl BloomWorld {
    /// Raise a world and wait for it. Options: `seed`, `view`, `wild`, `exhibit`, `empty`.
    /// Which scripts this library belongs to.
    #[func]
    fn edition() -> GString {
        crate::EDITION.into()
    }
    #[func]
    fn open(&mut self, opts: VarDictionary) {
        self.begin(opts);
        while !self.poll() && self.trouble.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Start making a world in the background; `poll` until it is there.
    #[func]
    fn begin(&mut self, opts: VarDictionary) {
        let int = |k: &str, d: i64| opts.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(d);
        let seed = int("seed", 1) as u64;
        let wild = int("wild", 0) != 0 || opts.contains_key("exhibit");
        let empty = int("empty", 0) != 0;
        let beasts = wild && int("beasts", 0) != 0;
        let month = int("month", 4).clamp(1, 30) as u32;
        let pace = opts.get("pace").and_then(|v| v.try_to::<f64>().ok()).unwrap_or(0.6) as f32;
        let told = self.told.clone();
        let lore = opts.get("lore").and_then(|v| v.try_to::<VarDictionary>().ok()).map(|d| (crate::mind::dial(&d), d.get("first").and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0) as u8));
        self.enough = Arc::default();
        let (slip, listening, enough) = (self.slip.clone(), self.listening.clone(), self.enough.clone());
        slip.lock().clear();
        listening.store(false, Relaxed);
        self.clock = Clock::new(612, month);
        let clock = self.clock;
        let from = opts.get("load").and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string());
        // (where the folders are of whoever has a model for a mind, and by what name this world goes among them. A world that is never put away has none)
        let minds = minds_of(&opts);
        self.opts = opts;
        self.trouble.clear();
        *told.lock() = (String::new(), 0.0);
        self.making = Some(std::thread::spawn(move || {
            // (a storyteller takes as long as all the rest of it put together)
            let told_by = lore.is_some();
            let say = |t: &str, f: f32| *told.lock() = (t.to_string(), if told_by && f > 0.14 { 0.55 + (f - 0.14) / 0.86 * 0.45 } else { f });
            if let Some(dir) = from {
                let mut k = Keeper::new(dir);
                let card = k.card()?;
                say("the ground remembers its shape", 0.05);
                let map = Arc::new(Map::of(card.seed, card.version));
                say("the chronicle is opened", 0.35);
                let land = Arc::new(k.land(map.clone(), &say)?);
                say("everyone is called by name", 0.80);
                let store: Arc<Store> = Arc::default();
                let mut st = k.open(land.clone(), store.clone())?;
                st.soc.pace = pace;
                if let Some((root, name)) = &minds {
                    st.minds_at(root, name);
                }
                let mut weather = k.weather().unwrap_or_else(|| {
                    let mut w = Weather::new(&map);
                    w.spin_up(&st.soc.clock);
                    w
                });
                weather.mend(&map);
                say("ready", 1.0);
                return Ok(Fresh { map, land: Some(land), soc: None, old: Some((Box::new(st), store, k)), weather });
            }
            say("the plates settle, the first rain falls", 0.02);
            let map = Arc::new(Map::generate(seed));
            let mut weather = Weather::new(&map);
            weather.spin_up(&clock);
            if beasts {
                // nobody in it but the animals
                let mut soc = bloom_core::life::beast::web::wilderness(map.clone(), clock, seed);
                soc.pace = pace;
                say("ready", 1.0);
                return Ok(Fresh { map, land: None, soc: Some(soc), old: None, weather });
            }
            if wild {
                say("ready", 1.0);
                return Ok(Fresh { map, land: None, soc: None, old: None, weather });
            }
            say("six centuries begin", 0.14);
            let mut history = History::write(&map);
            if let Some((d, first)) = lore {
                // the reckoning stands whatever the model says, or does not say, and nobody waits for it for ever
                use bloom_core::llm::lore::{weave, Errand};
                listening.store(true, Relaxed);
                let w = weave(&mut history, &d, &|t, f| *told.lock() = (t.to_string(), 0.14 + 0.41 * f), &Errand { first, halt: enough.clone(), ..Default::default() });
                listening.store(false, Relaxed);
                *slip.lock() = w.slip;
            }
            for (i, e) in history.events.iter().enumerate() {
                if i % 40 == 0 {
                    say(&format!("{}: {}", e.year, e.text), 0.14 + 0.14 * i as f32 / history.events.len() as f32);
                }
            }
            let land = Arc::new(Land::settle(map.clone(), history, &say));
            let soc = (!empty).then(|| {
                let (people, lots) = folk::populate(&land, &clock, seed, &say);
                let mut s = Society::new(land.clone(), clock, people, lots, seed);
                s.pace = pace;
                say("something comes down where nobody is looking", 0.99);
                s.the_nests_come();
                s
            });
            say("ready", 1.0);
            Ok(Fresh { map, land: Some(land), soc, old: None, weather })
        }));
    }

    /// How the making goes: a line of history, how far along, and whether it is waiting for a storyteller (`hush`).
    #[func]
    fn progress(&self) -> VarDictionary {
        let t = self.told.lock();
        vdict! { "text" => t.0.as_str(), "done" => t.1 as f64, "listening" => self.listening.load(Relaxed) }
    }
    /// Enough of the storyteller: go on with what has been told by now.
    #[func]
    fn hush(&self) {
        self.enough.store(true, Relaxed);
    }
    /// Leave off making a world. Whatever is still at work on it finishes by itself, and nobody looks at it.
    #[func]
    fn give_up(&mut self) {
        self.enough.store(true, Relaxed);
        if let Some(h) = self.making.take() {
            bloom_core::crew::watch(h);
        }
        self.trouble.clear();
    }
    /// How much of the lore a storyteller has told (0 if none was asked, or had anything to say).
    #[func]
    fn woven(&self) -> i64 {
        self.land.as_ref().map_or(0, |l| l.history.lore.woven as i64)
    }

    /// True once the world stands.
    #[func]
    fn poll(&mut self) -> bool {
        if self.making.as_ref().is_none_or(|h| !h.is_finished()) {
            return self.terrain.is_some();
        }
        match self.making.take().expect("checked above").join() {
            Ok(Ok(f)) => {
                self.raise(f);
                true
            }
            Ok(Err(e)) => {
                self.trouble = e;
                false
            }
            Err(_) => {
                self.trouble = "The making of the world went wrong.".into();
                false
            }
        }
    }
    /// Something that fell short in the making without spoiling it. Said once.
    #[func]
    fn slip(&self) -> GString {
        GString::from(&std::mem::take(&mut *self.slip.lock()))
    }
    /// What went wrong while making or opening a world, if anything did.
    #[func]
    fn trouble(&self) -> GString {
        GString::from(&self.trouble)
    }

    /// Put the world away while life goes on. `dir` is a real path.
    #[func]
    fn save(&mut self, dir: GString, name: GString, lore: bool) {
        let Some(sim) = self.sim.clone() else { return };
        if self.keeping.as_ref().is_some_and(|h| !h.is_finished()) {
            return;
        }
        let keep = self.keep.clone();
        let (dir, name) = (std::path::PathBuf::from(dir.to_string()), name.to_string());
        let weather = self.weather.clone();
        self.keeping = Some(std::thread::spawn(move || {
            let mut k = keep.lock();
            if k.dir != dir {
                *k = Keeper::new(dir);
            }
            let mut c = {
                let mut st = sim.stage.lock();
                if let Some(root) = k.dir.parent().and_then(|p| p.parent()) { st.minds_are_kept(root.join("agent_npcs"), &name); }
                save::copy(&st, &name, lore)
            };
            c.weather = weather;
            k.write(&c)
        }));
    }
    /// How saving goes: `busy`, `done`, or what went wrong.
    #[func]
    fn saving(&mut self) -> GString {
        match &self.keeping {
            None => "idle".into(),
            Some(h) if !h.is_finished() => "busy".into(),
            Some(_) => match self.keeping.take().expect("checked above").join() {
                Ok(Ok(_)) => "done".into(),
                Ok(Err(e)) => GString::from(&e),
                Err(_) => "The world could not be written down.".into(),
            },
        }
    }

    /// Stand one of each cart, bicycle and boat on the ground at `at`, in rows, for the camera: `culture`, `tier`,
    /// `make` whole names between commas, `across` how many to a row, `harm`, `load`, `night`, `turn`, `open`.
    #[func]
    fn line_up(&mut self, at: Vector3, opts: VarDictionary) -> VarArray {
        use bloom_core::life::drive::{Make, Shape};
        use bloom_core::world::carts::{Dress, Harm};
        let num = |k: &str, d: f32| opts.get(k).and_then(|v| v.try_to::<f64>().ok()).map_or(d, |v| v as f32);
        let only = opts.get("make").and_then(|v| v.try_to::<GString>().ok()).map(|s| s.to_string().replace('_', " ")).unwrap_or_default();
        let (across, harm, seed) = (num("across", 6.0) as usize, num("harm", 0.0), num("vary", 1.0) as u32);
        let mut v = vec![];
        let mut out = VarArray::new();
        let list: Vec<Make> = Make::ALL.iter().copied().filter(|m| only.is_empty() || only.split(',').any(|o| m.spec().name == o)).collect();
        let times = num("times", 1.0) as usize;
        for i in 0..list.len() * times {
            let make = list[i % list.len()];
            let culture = if opts.contains_key("culture") { num("culture", 2.0) as u8 } else { match make { Make::Coach => 1, Make::Rowboat => 7, Make::Bicycle => 2, _ => 0 } };
            let tier = if opts.contains_key("tier") { num("tier", 2.0) as u8 } else { [2, 3, 1, 2, 4, 0][i % 6] };
            let (col, row) = (i % across, i / across);
            let pos = conv::g3(at) + glam::Vec3::new(col as f32 * num("gap", 4.4), 0.0, row as f32 * 7.6);
            let h = Harm { front: harm, left: harm * 0.7, rear: harm * 0.4, glass: (harm > 0.6) as u8 * 5, lamps: (harm > 0.5) as u8, ..Default::default() };
            let dress = Dress { make, culture, tier, seed: seed * 7919 + i as u32 * 131, harm: h, load: num("load", 0.6) };
            v.push(Shape {
                id: 2 + i as u32 * 2, dress, pos, yaw: num("turn", 0.5), pitch: 0.0, roll: 0.0, vel: glam::Vec3::ZERO, steer: num("steer", 0.0), rolled: [0.3; 2], sag: [0.0; 4], front: 0.0,
                open: [num("open", 0.0); 3], lit: num("night", 0.0) > 0.0, worn: [dress.rust(), num("dirt", 0.12), num("blood", 0.0)], go: 0.0, turns: 0.1, oars: [0.0; 2], still: true, reins: false,
            });
            out.push(&vdict! { "name" => make.spec().name, "at" => conv::v3(pos) }.to_variant());
        }
        self.yard.hear(v, None);
        out
    }

    /// Stand one of each kind of animal on the ground at `at`, in rows, for the camera: `names` whole names between
    /// commas (or `first` and `count`), `doing` as in `Doing`, `gait` stand, walk or run, `age`, `sex`, `season`,
    /// `eaten`, `air`, `across` and `gap`. They go through the motions on the spot.
    #[func]
    fn parade(&mut self, at: Vector3, opts: VarDictionary) -> VarArray {
        let t = self.terrain.clone();
        self.herd.posed = true;
        let store = t.as_ref().map(|t| t.bind().store.clone()).unwrap_or_default();
        let mut r = bloom_core::world::chunk::Reader::new(&store);
        crate::flock::parade(&mut self.herd, conv::g3(at), &opts, |x, z| {
            let h = t.as_ref().map_or(at.y, |t| t.bind().ground_height(x, z));
            // (as deep in the snow as a foot goes, and no deeper)
            bloom_core::life::space::footing(&mut r, x, h + 1.4, z).0
        })
    }
    /// Every animal about: what, where, how it is turned, how large, and what it is doing.
    #[func]
    fn beasts(&self) -> VarArray {
        let Some(sim) = &self.sim else { return VarArray::new() };
        let mut st = sim.stage.lock();
        st.shapes()
            .iter()
            .map(|s| {
                let k = bloom_core::life::beast::kind(s.kind);
                vdict! { "id" => s.id, "name" => k.name, "at" => conv::v3(s.pos), "yaw" => s.yaw, "tall" => k.size[1] * s.size, "long" => k.size[2] * s.size, "doing" => format!("{:?}", s.doing).as_str(), "urge" => format!("{:?}", s.urge).split('(').next().unwrap_or(""), "air" => s.air, "age" => s.age }.to_variant()
            })
            .collect()
    }
    /// How many of them are drawn, and how many hides are still wet.
    #[func]
    fn herd_size(&self) -> Vector2i {
        let (a, b) = self.herd.flocks.count();
        Vector2i::new(a as i32, b as i32)
    }

    /// Milliseconds a frame of them takes: on the average, and the most since this was last asked.
    #[func]
    fn herd_cost(&mut self) -> Vector2 {
        let m = &mut self.herd.flocks.ms;
        Vector2::new(m.0, std::mem::take(&mut m.1))
    }

    /// How much of what flies is about just now: hard things, clouds, pools.
    #[func]
    fn in_the_air(&self) -> PackedInt32Array {
        self.air.count().map(|n| n as i32).into()
    }

    /// Where the exhibited buildings stand: centre and size, for the camera.
    #[func]
    fn exhibits(&self) -> VarArray {
        let mut v: VarArray = self.shown.iter().map(|(n, a, b, r)| vdict! { "name" => n.as_str(), "at" => *a, "size" => *b, "rooms" => r }.to_variant()).collect();
        // (and what stands in the scrap works that is near, with the way from its own room into the world: `studio_works.gd`)
        if let Some((room, all)) = self.works.stands().filter(|_| self.shown.is_empty()) {
            let r: VarArray = [conv::xf(&room, 1.0).to_variant()].into_iter().collect();
            v.push(&vdict! { "name" => "mill", "at" => conv::v3(room.translation.into()), "size" => Vector3::ZERO, "rooms" => &r }.to_variant());
            for (n, at, way) in all { v.push(&vdict! { "name" => n.as_str(), "at" => conv::v3(at), "size" => conv::v3(way), "rooms" => &VarArray::new() }.to_variant()); }
        }
        v
    }

    /// The middle of the largest place of a kind: `capital town village hamlet works ruin`; or `kept`, a lost city that is lived in.
    #[func]
    fn find_place(&self, culture: i32, kind: GString) -> Vector3 {
        let Some(l) = &self.land else { return Vector3::ZERO };
        let k = match kind.to_string().as_str() { "town" => Kind::Town, "village" => Kind::Village, "hamlet" => Kind::Hamlet, "works" => Kind::Works, "ruin" | "kept" => Kind::Ruin, "outpost" => Kind::Outpost, _ => Kind::Capital };
        let p = l.history.places.iter().filter(|p| p.kind == k && (kind.to_string() != "kept" || p.kept()) && (p.culture as i32 == culture || culture < 0)).max_by_key(|p| p.people);
        p.map_or(Vector3::ZERO, |p| {
            let t = &l.towns[p.id as usize];
            let y = t.ix(p.x, p.z).map_or(80.0, |i| t.h2.at(i) as f32 * 0.5 + 1.0);
            Vector3::new(p.x as f32 + 0.5, y, p.z as f32 + 0.5)
        })
    }

    #[func]
    fn set_time(&mut self, hour: f32, season: f32) {
        // season 0 is mid-spring; the year opens half a season earlier
        let y = ((season + 0.5) / 4.0).rem_euclid(1.0) as f64;
        let days = (y * self.clock.year_days() as f64).floor();
        self.clock.t = (612.0 * self.clock.year_days() as f64 + days) * DAY + hour as f64 * HOUR;
        if let Some(sim) = &self.sim {
            // people live through the hours between; the date itself is only for looks
            let mut st = sim.stage.lock();
            let now = st.soc.clock;
            let ahead = (hour - now.hour()).rem_euclid(24.0) as f64 * HOUR;
            st.let_pass(now.t + ahead);
            self.clock = st.soc.clock;
        }
        if let (Some(w), Some(s)) = (&mut self.weather, &mut self.sky) {
            w.spin_up(&self.clock);
            s.bind_mut().set_ground(w.picture(), true);
        }
    }

    /// Move only the hour, on the same day.
    #[func]
    fn set_hour(&mut self, hour: f32) {
        if let Some(sim) = &self.sim {
            let mut st = sim.stage.lock();
            let day = (st.soc.clock.t / DAY).floor() * DAY;
            st.soc.clock.t = day + hour as f64 * HOUR;
            st.look_again();
            self.clock = st.soc.clock;
        } else {
            self.clock.t = (self.clock.t / DAY).floor() * DAY + hour as f64 * HOUR;
        }
    }

    /// Hold the weather still: `cloud rain temp wind humid fog snow wet thunder dust ash`. It is so at once,
    /// or with `slow` it becomes so, as weather does.
    #[func]
    fn pin_weather(&mut self, d: VarDictionary) {
        // (whole numbers come out of a script as whole numbers)
        let f = |k: &str, v: f32| d.get(k).and_then(|x| x.try_to::<f64>().ok().or_else(|| x.try_to::<i64>().ok().map(|n| n as f64))).map_or(v, |x| x as f32);
        let l = Local {
            temp: f("temp", 14.0), humid: f("humid", 0.6), cloud: f("cloud", 0.3), rain: f("rain", 0.0), snowing: f("temp", 14.0) < 0.8,
            wind: glam::Vec2::new(f("wind", 4.0), f("wind", 4.0) * 0.3), fog: f("fog", 0.0), thunder: f("thunder", 0.0), snow: f("snow", 0.0), wet: f("wet", 0.0), front: 0.0,
            dust: f("dust", 0.0), ash: f("ash", 0.0),
        };
        let now = f("slow", 0.0) < 0.5;
        if let Some(s) = &mut self.sky {
            s.bind_mut().set_ground(l.everywhere(), now);
        }
        if let Some(t) = &mut self.terrain {
            t.bind_mut().whiten(Drifts::even(l.snow), now);
        }
        self.pinned = Some(l);
    }

    /// Let the weather go its own way again.
    #[func]
    fn free_weather(&mut self) {
        self.pinned = None;
        self.ground_age = 99.0;
    }

    /// Advance and stream around `cam`. Returns how much is still on its way.
    #[func]
    fn frame(&mut self, dt: f64, cam: Vector3) -> i32 {
        if self.sim.is_none() {
            self.clock.t += dt * self.time_scale;
        }
        self.charts.ways_t -= dt as f32;
        // whatever the gunsmith has finished meanwhile
        crate::arms::frame();
        let (Some(t), Some(s)) = (self.terrain.clone(), self.sky.clone()) else { return 0 };
        let (mut t, mut s) = (t, s);
        crate::laps::mark();
        let left = lap("ground: what has come in", || t.bind_mut().stream(cam, self.budget_ms));
        let began = crate::laps::began();
        let mut tb = t.bind_mut();
        let Some(gen) = tb.gen.clone() else { return left };
        self.roof_age += dt as f32;
        self.ground_age += dt as f32;
        let r = ((cam.x as i32 - 32).div_euclid(4) * 4, (cam.z as i32 - 32).div_euclid(4) * 4);
        if r != self.roof_at || self.roof_age > 1.0 {
            self.roof_at = r;
            self.roof_age = 0.0;
            let (h, lamps) = tb.roofs(r.0, r.1, cam.y);
            s.bind_mut().set_roof(r.0, r.1, &h, lamps);
        }
        if let Some(w) = &mut self.weather {
            w.advance(&self.clock);
            if self.ground_age > 1.0 {
                self.ground_age = 0.0;
                if self.pinned.is_none() {
                    s.bind_mut().set_ground(w.picture(), false);
                }
                tb.whiten(self.pinned.map_or_else(|| w.drifts(), |l| Drifts::even(l.snow)), false);
            }
            let l = self.pinned.unwrap_or_else(|| w.at(cam.x, cam.y, cam.z, &self.clock));
            if let Some(sim) = &self.sim {
                *sim.climate.lock() = (l.rain, 0.3 + (17.0 - l.temp) / 22.0, l.choking());
            }
            let inside = tb.store.light(cam.x.floor() as i32, cam.y.floor() as i32, cam.z.floor() as i32);
            let inside = (inside >> 12) as f32 / 15.0;
            let (cx, cz) = ((cam.x / CELL) as i32, (cam.z / CELL) as i32);
            let b = gen.map.biome[mi(cx.clamp(0, MAP - 1), cz.clamp(0, MAP - 1))];
            // what the eye has to get used to: a few glances a frame, and the mean of the last half second
            let store = tb.store.clone();
            let mut rd = Reader::new(&store);
            let air = s.bind().air;
            let looks = if self.glare == 0.0 { 34 } else { 4 };
            let v = (0..looks).map(|i| lit::glance(&mut rd, conv::g3(cam), conv::g3(self.facing).normalize_or(glam::Vec3::NEG_Z), &air, self.glances + i, 1.0).max(1e-3).ln()).sum::<f32>() / looks as f32;
            self.glances = self.glances.wrapping_add(looks);
            self.glare = if self.glare == 0.0 { v } else { self.glare + (v - self.glare) * (1.0 - (-dt as f32 * 5.0).exp()).min(0.5) };
            s.bind_mut().drive(dt as f32, &self.clock, &l, &Place { inside, biome: b, blight: if b == Biome::Blight as u8 { 1.0 } else { 0.0 }, glare: self.glare.exp(), fume: self.air.fume().0, blaze: self.air.fume().1, works: self.air.indoors(), jump: std::mem::replace(&mut self.eye_was, cam).distance_to(cam) > 5.0 });
            // snow and wind fill the prints again
            let fall = if l.snowing { l.rain } else { 0.0 };
            tb.show_tread(dt as f32, cam, 0.0006 + 0.014 * fall + if l.snowing { 0.0 } else { 0.02 * l.rain } + 0.0005 * (l.wind.length() - 3.0).max(0.0) + 0.02 * l.dust);
        }
        tb.sway(dt as f32);
        drop(tb);
        crate::laps::put("sky, weather, prints", began.ms());
        let sky = self.pinned.or_else(|| self.weather.as_ref().map(|w| w.at(cam.x, cam.y, cam.z, &self.clock))).unwrap_or_default();
        self.play.sky = sky;
        let wind = sky.wind;
        if let Some(t) = self.terrain.clone() {
            let store = t.bind().store.clone();
            let mut me: Gd<Node3D> = self.base().clone().upcast();
            lap("small life", || self.quick.show(dt as f32, conv::g3(cam), conv::g3(self.facing), self.clock.hour(), glam::Vec3::new(wind.x, 0.0, wind.y), &mut me, &t, &store));
            if let Some(sim) = self.sim.clone() {
                lap("weapons on racks", || self.racks.show(dt as f32, conv::g3(cam), &mut me, &store, &sim));
                lap("what is kept on shelves", || self.pegs.show(dt as f32, conv::g3(cam), &mut me, &store, &sim));
            }
        }
        // (whatever sprays, smokes and burns is said between these two)
        let still = self.cast.as_ref().is_some_and(|c| c.frozen);
        let tried = s.bind_mut().others();
        if !tried.is_empty() { self.air.tries(&tried); }
        self.air.begin(if still { 0.0 } else { dt as f32 }, conv::g3(cam), s.bind().fine(), bloom_core::anim::reel::CALM.load(Relaxed));
        lap("life, all of it", || self.show_life(dt as f32, cam, self.facing, wind));
        self.breathe();
        lap("footprints", || self.leave_prints());
        left
    }

    /// Worlds that have been put away and are still there all the same: how many people's lives, lands and grounds. Three noughts is right.
    #[func]
    fn leftovers(&self) -> PackedInt32Array {
        let mut v = WORLDS.lock();
        v.retain(|w| w.0.strong_count() + w.1.strong_count() + w.2.strong_count() > 0);
        let mine = |s: *const Sim| self.sim.as_ref().is_some_and(|q| Arc::as_ptr(q) == s);
        let old: Vec<_> = v.iter().filter(|w| !mine(w.0.as_ptr())).collect();
        [old.iter().filter(|w| w.0.strong_count() > 0).count(), old.iter().filter(|w| w.1.strong_count() > 0).count(), old.iter().filter(|w| w.2.strong_count() > 0).count()].map(|n| n as i32).into()
    }
    /// A script tells what something has taken it, in milliseconds.
    #[func]
    fn took(name: StringName, ms: f64) {
        crate::laps::put_named(&name.to_string(), ms);
    }
    /// What the frames since the last time it was asked have cost: for each piece its name, milliseconds together, the longest, how many.
    #[func]
    fn laps() -> VarArray {
        crate::laps::take().into_iter().map(|l| varray![l.name, l.sum, l.worst, l.n].to_variant()).collect()
    }

    /// Where the camera looks, so that nobody behind it is animated for nothing.
    #[func]
    fn face(&mut self, dir: Vector3) {
        self.facing = dir;
    }

    /// Let life run, or hold it still.
    #[func]
    fn live(&self, on: bool, speed: f32) {
        if let Some(s) = &self.sim {
            s.set_speed(speed);
            s.paused.store(!on, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// So much more of it by hand, whoever is looking on staying where they are.
    #[func]
    fn live_on(&self, seconds: f32) {
        if let Some(s) = &self.sim {
            s.step((seconds / crate::sim::STEP).round().max(1.0) as i32);
        }
    }
    /// For photographs: put the audience here and run the stage by hand.
    #[func]
    fn rehearse(&mut self, at: Vector3, seconds: f32) {
        self.herd.posed = false;
        if let Some(s) = &self.sim {
            *s.you.lock() = You { pos: conv::g3(at), ..Default::default() };
            // (in a works to try things in somebody really stands there, and looks: the machines take notice)
            if self.opts.contains_key("mill") {
                let (eye, look) = (conv::g3(at), conv::g3(self.facing));
                *s.you.lock() = You { pos: eye - glam::Vec3::Y * 1.6, eye, look, yaw: (-look.x).atan2(-look.z), hand: eye, here: true, ..Default::default() };
            }
            s.step((seconds / crate::sim::STEP) as i32);
        }
    }

    /// Everyone on screen: who, where, and what they are about.
    #[func]
    fn people(&self) -> VarArray {
        let (Some(c), Some(sim)) = (&self.cast, &self.sim) else { return VarArray::new() };
        let st = sim.stage.lock();
        st.live
            .iter()
            .flatten()
            .filter_map(|a| {
                let (at, tall) = c.at(a.id)?;
                let p = st.soc.p(a.id);
                Some(vdict! { "id" => a.id, "name" => p.name().as_str(), "role" => p.role.title(), "at" => conv::v3(at), "tall" => tall, "yaw" => a.yaw, "status" => st.soc.status(a.id).as_str(), "act" => a.act.name(), "stance" => format!("{:?}", a.stance).as_str() }.to_variant())
            })
            .collect()
    }

    /// Bodies on screen, and bodies still being made.
    #[func]
    fn cast_size(&self) -> Vector2i {
        self.cast.as_ref().map_or(Vector2i::ZERO, |c| Vector2i::new(c.len() as i32, c.waiting() as i32))
    }

    #[func]
    fn weather_text(&self, at: Vector3) -> GString {
        let Some(w) = &self.weather else { return GString::new() };
        let l = w.at(at.x, at.y, at.z, &self.clock);
        GString::from(&format!("{}  {}  {}, {:.0} C, wind {:.0} m/s", self.clock.date(), self.clock.clock(), l.describe(), l.temp, l.wind.length()))
    }
}

#[godot_api]
impl INode3D for BloomWorld {
    fn exit_tree(&mut self) {
        if let Some(s) = self.sim.take() {
            s.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        // a world half written down is finished first; one half made is nobody's any more
        if let Some(h) = self.keeping.take() {
            let _ = h.join();
        }
        if let Some(h) = self.making.take() {
            bloom_core::crew::watch(h);
        }
    }
}
