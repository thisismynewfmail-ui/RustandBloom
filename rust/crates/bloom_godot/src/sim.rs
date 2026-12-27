//! The simulation, on a thread of its own.
//!
//! The screen never waits for it: each step leaves a snapshot behind, and anything the
//! player does is handed over between steps.

use bloom_core::body::build::PersonLook;
use bloom_core::life::beast::Shape;
use bloom_core::life::drive::{Shape as Vehicle, Vid};
use bloom_core::life::leash::Tether;
use bloom_core::life::person::Id;
use bloom_core::life::stage::{Event, Puppet, Stage, You};
use bloom_core::time::Clock;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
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
    pub looks: Vec<(Id, u64, PersonLook)>,
    pub clock: Option<Clock>,
    /// who is on a chain, and how hard they are leaning on it
    pub tethers: Vec<Tether>,
    /// who is in the canister, in order
    pub kept: Vec<Id>,
    /// vehicles that have moved or changed since they were last fetched, and all that are there
    pub wheels: FxHashMap<Vid, Vehicle>,
    pub yard: Vec<Vid>,
    /// what the player sits in, and in which seat
    pub ride: Option<(Vid, usize)>,
    /// milliseconds the last steps took, smoothed
    pub ms: f32,
}

pub struct Sim {
    pub stage: Mutex<Stage>,
    pub you: Mutex<You>,
    pub out: Mutex<Out>,
    pub stop: AtomicBool,
    pub paused: AtomicBool,
    /// how many times faster than life, as bits of an f32
    speed: AtomicU32,
    /// rain, cold, and what else is in the air
    pub climate: Mutex<(f32, f32, f32)>,
    /// whose looks have been handed over, when it is stepped by hand
    sent: Mutex<FxHashMap<Id, u64>>,
}

impl Sim {
    pub fn start(stage: Stage) -> Arc<Sim> {
        let s = Arc::new(Sim {
            stage: Mutex::new(stage),
            you: Mutex::default(),
            out: Mutex::default(),
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(true),
            speed: AtomicU32::new(1f32.to_bits()),
            climate: Mutex::new((0.0, 0.3, 0.0)),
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
                std::thread::sleep(Duration::from_millis(8));
                due = Instant::now();
                continue;
            }
            let t0 = Instant::now();
            {
                let mut st = self.stage.lock();
                st.you = self.you.lock().clone();
                (st.soc.rain, st.soc.cold, st.soc.choke) = *self.climate.lock();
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
        if sent.len() > v.len() + 40 {
            let here: rustc_hash::FxHashSet<Id> = v.iter().map(|p| p.id).collect();
            sent.retain(|k, _| here.contains(k) || kept.contains(k));
        } else {
            sent.retain(|k, _| st.at.contains_key(k) || kept.contains(k));
        }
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
        let ms = t0.elapsed().as_secs_f32() * 1e3;
        let mut o = self.out.lock();
        o.wheels.extend(wheels);
        (o.yard, o.ride) = (yard, ride);
        o.seq += 1;
        o.puppets = v;
        o.beasts = beasts;
        o.events.append(&mut st.events);
        if o.events.len() > 600 {
            let n = o.events.len() - 600;
            o.events.drain(..n);
        }
        o.looks.extend(looks);
        o.clock = Some(clock);
        o.tethers = st.tethers();
        o.kept = kept;
        o.ms += (ms - o.ms) * 0.05;
    }
}
