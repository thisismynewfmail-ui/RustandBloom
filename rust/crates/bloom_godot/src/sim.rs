//! The simulation, on a thread of its own.
//!
//! The screen never waits for it: each step leaves a snapshot behind, and anything the
//! player does is handed over between steps.

use crate::laps::Gate;
use bloom_core::anim::servo::Make;
use bloom_core::body::build::PersonLook;
use bloom_core::droid::code::Cast as Boards;
use bloom_core::droid::{Berth, Lump};
use bloom_core::life::beast::Shape;
use bloom_core::life::doing::{Doing, Seated};
use bloom_core::life::double::Half;
use bloom_core::life::drive::{Shape as Vehicle, Vid};
use bloom_core::life::item::seat_of;
use bloom_core::life::leash::Tether;
use bloom_core::life::mill::look::Look;
use bloom_core::life::person::Id;
use bloom_core::life::stage::{Event, Puppet, Stage, You};
use bloom_core::time::Clock;
use parking_lot::Mutex;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const STEP: f32 = 0.05;

/// What the last step left for the screen.
#[derive(Default)]
pub struct Out {
    pub seq: u64,
    pub puppets: Vec<Puppet>,
    pub beasts: Vec<Shape>,
    pub events: Vec<Event>,
    /// Columns that have to be lit again, and pieces of columns that only look different now. Every one of them, however many
    /// that is: nothing else would ever have them drawn again.
    pub ground: FxHashSet<(i32, i32)>,
    pub pieces: FxHashSet<(i32, i32, i32)>,
    pub looks: Vec<(Id, u64, PersonLook)>,
    pub clock: Option<Clock>,
    /// who is on a chain, and how hard they are leaning on it
    pub tethers: Vec<Tether>,
    /// who is in the canister, in order
    pub kept: Vec<Id>,
    /// and what those of them are put together out of, who were put together
    pub makes: FxHashMap<Id, Make>,
    /// whoever is between somebody's hands, and whose; and which pieces of somebody anybody has in theirs, left and right
    pub borne: FxHashMap<Id, Id>,
    pub bears: FxHashMap<Id, [Option<Lump>; 2]>,
    /// the same for things that somebody has been made into (`goods.rs`); and the lamps among them that are lit, near by
    pub goods: FxHashMap<Id, crate::goods::Pair>,
    pub plates: FxHashMap<Id, crate::goods::Worn>,
    pub lamps: Vec<crate::goods::Lamp>,
    /// what everything that runs on a head is about, who is in which of them and how they feel, and how it stands (`life::doing`)
    pub doing: Vec<Doing>,
    pub seated: Vec<Seated>,
    pub states: Vec<(u32, f32)>,
    /// what has come off somebody, and where it is
    pub bits: Vec<crate::strewn::Lies>,
    /// everything there is to be seen of the scrap works that is near (`life::mill::look`)
    pub mills: Vec<Arc<Look>>,
    /// and whoever is being put together by hand, as far as they are (`life::double`)
    pub halves: Vec<Half>,
    /// the nest that is near, if one is (`nest_show.rs`)
    pub nest: Option<Arc<bloom_core::life::nest::look::Look>>,
    pub aloft: Vec<bloom_core::life::nest::craft::Aloft>,
    /// who is on a lead, and who has the other end; and who has hoses for fingers (`cords.rs`)
    pub leads: (Vec<(Id, Id)>, Vec<Id>),
    /// light that has hold of somebody, near by (`field.rs`)
    pub fields: Vec<crate::field::Field>,
    /// vehicles that have moved or changed since they were last fetched, and all that are there
    pub wheels: FxHashMap<Vid, Vehicle>,
    pub yard: Vec<Vid>,
    /// what the player sits in, and in which seat
    pub ride: Option<(Vid, usize)>,
    /// milliseconds the last steps took, smoothed
    pub ms: f32,
}

pub struct Sim {
    pub stage: Gate<Stage>,
    pub you: Mutex<You>,
    pub out: Mutex<Out>,
    pub stop: AtomicBool,
    pub paused: AtomicBool,
    /// how many times faster than life, as bits of an f32
    speed: AtomicU32,
    /// rain, cold, and what else is in the air
    pub climate: Mutex<(f32, f32, f32)>,
    /// whom something has gone over that is no hand, where, and how fast (`cords.rs`)
    pub touches: Mutex<Vec<(Id, bloom_core::life::med::Part, f32)>>,
    /// whose looks have been handed over, when it is stepped by hand
    sent: Mutex<FxHashMap<Id, u64>>,
}

impl Sim {
    pub fn start(stage: Stage) -> Arc<Sim> {
        let s = Arc::new(Sim {
            stage: Gate::new(stage),
            you: Mutex::default(),
            out: Mutex::default(),
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(true),
            speed: AtomicU32::new(1f32.to_bits()),
            climate: Mutex::new((0.0, 0.3, 0.0)),
            touches: Mutex::default(),
            sent: Mutex::default(),
        });
        let t = s.clone();
        bloom_core::crew::deep("life", 8 << 20, move || t.run());
        s
    }
    pub fn set_speed(&self, v: f32) {
        self.speed.store(v.clamp(0.0, 40.0).to_bits(), Relaxed);
    }
    pub fn speed(&self) -> f32 {
        f32::from_bits(self.speed.load(Relaxed))
    }

    fn run(&self) {
        let mut sent: FxHashMap<Id, u64> = FxHashMap::default();
        let mut due = Instant::now();
        while !self.stop.load(Relaxed) {
            let speed = self.speed();
            if self.paused.load(Relaxed) || speed <= 0.0 {
                {
                    // (somebody may look about in it all the same, and before a world is entered it stands still as well)
                    let mut st = self.stage.lock();
                    st.you.pos = self.you.lock().pos;
                    // (or wherever they are whose eyes it is seen with)
                    st.ride_along(0.0);
                    st.new_ground();
                }
                std::thread::sleep(Duration::from_millis(8));
                due = Instant::now();
                continue;
            }
            let t0 = Instant::now();
            {
                let mut st = self.stage.lock();
                st.you = self.you.lock().clone();
                (st.soc.rain, st.soc.cold, st.soc.choke) = *self.climate.lock();
                for (id, part, force) in self.touches.lock().drain(..) { st.mail.push((id, bloom_core::life::stage::Msg::Felt(bloom_core::life::live::Felt { part, by: 0, force, t: 0.0, kind: bloom_core::life::live::Feel::Crawl }))); }
                st.tick(STEP);
                self.publish(&mut st, &mut sent, t0);
            }
            due += Duration::from_secs_f32(STEP / speed);
            let now = Instant::now();
            if due > now {
                std::thread::sleep(due - now);
            } else if now - due > Duration::from_millis(400) {
                // too far behind to catch up: let it go
                due = now;
            }
            // (whoever is behind takes no rest, and nobody else would get at it)
            if due < now + Duration::from_millis(4) { self.stage.lets_in(); }
        }
    }

    /// Step by hand, for photographs and tests.
    pub fn step(&self, n: i32) {
        let mut sent = self.sent.lock();
        let mut st = self.stage.lock();
        st.you = self.you.lock().clone();
        for i in 0..n {
            // (an audience that nobody on the stage can see still wants something to look at)
            if !st.you.here && i % 30 == 0 && st.soc.land.towns.len() < 2 {
                st.stock();
            }
            st.tick(STEP);
        }
        self.publish(&mut st, &mut sent, Instant::now());
    }

    fn publish(&self, st: &mut Stage, sent: &mut FxHashMap<Id, u64>, t0: Instant) {
        let v = st.puppets();
        let beasts = st.shapes();
        let clock = st.soc.clock;
        // whoever is new, or has changed, needs a new body
        let mut looks = vec![];
        for p in &v {
            if sent.get(&p.id) != Some(&p.key) && looks.len() < 24 {
                sent.insert(p.id, p.key);
                looks.push((p.id, p.key, st.soc.p_mut(p.id).look(&clock)));
            }
        }
        // whoever was in a capsule when the world was put away has to be made again too
        let kept: Vec<Id> = st.canister.iter().map(|c| c.who).collect();
        for id in &kept {
            if !sent.contains_key(id) {
                let key = st.soc.p(*id).look_key();
                sent.insert(*id, key);
                looks.push((*id, key, st.soc.p_mut(*id).look(&clock)));
            }
        }
        // (whoever is not among those who are shown has lost their doll by the next frame, wherever else they may be: in a bag, say. They
        // are to have another when they come out of it)
        let here: rustc_hash::FxHashSet<Id> = v.iter().map(|p| p.id).collect();
        sent.retain(|k, _| here.contains(k) || kept.contains(k));
        let made = |id: &Id| st.soc.p(*id).droid.as_deref().map(|d| (d, &st.soc.p(*id).genome));
        let makes = kept.iter().filter_map(|id| { let (d, g) = made(id)?; Some((*id, Make::of(d, &Boards::of(g)))) }).collect();
        let borne = v.iter().filter(|p| p.make.is_some()).filter_map(|p| if let Berth::Held(by) = made(&p.id)?.0.berth { Some((p.id, by)) } else { None }).collect();
        // which arm it is that somebody has under their own: the first of the kind that is in their bag
        let bears = v
            .iter()
            .filter(|p| p.hold.iter().any(|h| seat_of(*h).is_some()))
            .map(|p| {
                let bag = &st.soc.p(p.id).bag;
                (p.id, p.hold.map(|h| seat_of(h).and_then(|_| bag.iter().find(|s| s.id == h && !s.locked())).and_then(|s| s.lump.as_deref().copied())))
            })
            .collect();
        // (and which lantern, which brolly: that very one)
        let goods = v.iter().filter(|p| p.hold.iter().any(|h| crate::goods::maybe(*h))).map(|p| (p.id, p.hold.map(|h| crate::goods::in_hand_of(&st.soc, p.id, h)))).collect();
        let plates = v.iter().map(|p| p.id).chain([bloom_core::life::person::PLAYER]).filter(|i| st.soc.p(*i).wear.items.iter().any(|g| g.wrought != 0)).map(|i| (i, crate::goods::worn_by(&st.soc, i))).collect();
        let lamps = crate::goods::lamps(st);
        let near = st.soc.fleet.near.clone();
        let mut wheels = vec![];
        let mut yard = Vec::with_capacity(near.len());
        for id in near {
            let Some(v) = st.soc.fleet.get_mut(id).filter(|v| v.placed) else { continue };
            yard.push(id);
            if v.news || !v.m.asleep {
                wheels.push((id, v.shape()));
                v.news = false;
            }
        }
        let ride = st.ridden();
        let heads = (st.doings(), st.seated_heads(), st.how_they_stand());
        let (mills, halves) = (crate::works::looks(st), st.halves());
        let bits = st.bits.iter().map(Into::into).collect();
        let fields = st.stands_in_sight().iter().map(Into::into).collect();
        let (nest, aloft, leads) = (st.nest_look(), st.aloft(), st.on_leads());
        // (a works to try things in has people of its own, whom nobody in the books knows)
        let mut v = v;
        crate::works_trial::folk(&mut v, &mut looks);
        let ms = t0.elapsed().as_secs_f32() * 1e3;
        let mut o = self.out.lock();
        o.wheels.extend(wheels);
        (o.yard, o.ride) = (yard, ride);
        o.seq += 1;
        o.puppets = v;
        o.beasts = beasts;
        for e in st.events.drain(..) {
            match e {
                // (a night's work of two crews is thousands of blocks, and light reaches 15 of them: up to four columns each)
                Event::Block { x, z, .. } => o.ground.extend([(0, 0), (-15, 0), (15, 0), (0, -15), (0, 15), (-15, -15), (15, 15), (-15, 15), (15, -15)].map(|(a, b)| ((x + a) >> 5, (z + b) >> 5))),
                // (and what is at the top of its piece may reach into the next one)
                Event::Door { x, y, z } => o.pieces.extend([y, y + 1].map(|y| (x >> 5, y >> 5, z >> 5))),
                e => o.events.push(e),
            }
        }
        if o.events.len() > 600 {
            let n = o.events.len() - 600;
            o.events.drain(..n);
        }
        o.looks.extend(looks);
        o.clock = Some(clock);
        o.tethers = st.tethers();
        (o.kept, o.makes, o.borne, o.bears) = (kept, makes, borne, bears);
        (o.goods, o.plates, o.lamps) = (goods, plates, lamps);
        (o.doing, o.seated, o.states) = heads;
        (o.mills, o.halves, o.bits) = (mills, halves, bits);
        o.fields = fields;
        (o.nest, o.aloft, o.leads) = (nest, aloft, leads);
        o.ms += (ms - o.ms) * 0.05;
    }
}
