//! The table a world is made on, for the menu: every dial there is, the ready-made worlds, and a look at the land before
//! anybody has to live on it. What the dials do stands in `bloom_core::world::genesis`; the menu is drawn from that list, so
//! a dial that is added there is on the menu.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::civ::style::PEOPLES;
use bloom_core::world::chart::{self, Layers, View};
use bloom_core::world::genesis::{Genesis, How, Page, Shape, KNOBS, LEAST, MOST, PRESETS, WHO};
use bloom_core::world::map::{Biome, Map};
use godot::classes::ImageTexture;
use godot::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::JoinHandle;

/// What somebody has settled: a dictionary of the menu's under `genesis`, and after it whatever has been said on the command line.
pub(crate) fn of(opts: &VarDictionary) -> Genesis {
    let mut words: Vec<String> = vec![];
    if let Some(d) = opts.get("genesis").and_then(|v| v.try_to::<VarDictionary>().ok()) {
        words.extend(d.iter_shared().map(|(k, v)| format!("{k}={}", plain(&v))));
    }
    for k in ["preset", "size", "shape", "peoples", "plans"].into_iter().chain(KNOBS.iter().map(|k| k.key)) {
        // (these mean something else already to whoever takes pictures)
        if let Some(v) = opts.get(format!("with_{k}")).or_else(|| (!matches!(k, "pace" | "beasts" | "nests")).then(|| opts.get(k)).flatten()) {
            words.push(format!("{k}={}", plain(&v)));
        }
    }
    // (a ready-made world first, and then what is different about this one)
    words.sort_by_key(|w| !w.starts_with("preset="));
    Genesis::said(words.iter().map(String::as_str))
}
fn plain(v: &Variant) -> String {
    v.try_to::<bool>().map(|b| (b as i32).to_string()).unwrap_or_else(|_| v.to_string())
}
/// The same for the menu: everything by its name.
fn told(g: &Genesis) -> VarDictionary {
    let mut d = vdict! { "size" => g.size as i64, "shape" => g.shape as i64, "peoples" => g.peoples as i64, "text" => g.text().as_str() };
    for k in KNOBS {
        d.set(k.key, g.get(k.key).unwrap_or(k.usual) as f64);
    }
    d
}

/// A land somebody is having a look at.
pub(crate) struct Look {
    job: Option<JoinHandle<Option<Seen>>>,
    /// whatever was asked for while there was still one being made
    next: Option<(u64, Genesis, i32)>,
    halt: Arc<AtomicBool>,
}
struct Seen {
    chart: bloom_core::color::Canvas,
    land: f32,
    /// how much of the dry land is what
    kinds: Vec<(&'static str, f32)>,
    rivers: usize,
    high: f32,
}
impl Default for Look {
    fn default() -> Look {
        Look { job: None, next: None, halt: Arc::default() }
    }
}
fn look(seed: u64, g: Genesis, px: i32, halt: Arc<AtomicBool>) -> Option<JoinHandle<Option<Seen>>> {
    std::thread::Builder::new()
        .name("a look at it".into())
        .spawn(move || {
            let m = Map::made(seed, &g);
            if halt.load(Relaxed) {
                return None;
            }
            let chart = chart::draw(&m, &View { x: 0.0, z: 0.0, step: m.metres() / px as f32, w: px, h: px }, &[], &[], Layers::default());
            let mut n = [0usize; Biome::COUNT];
            for b in &m.biome {
                n[*b as usize] += 1;
            }
            let dry = (m.cells() - n[Biome::Ocean as usize]).max(1) as f32;
            let mut kinds: Vec<_> = Biome::ALL.iter().filter(|b| **b != Biome::Ocean).map(|b| (b.name(), n[*b as usize] as f32 / dry)).filter(|k| k.1 > 0.004).collect();
            kinds.sort_by(|a, b| b.1.total_cmp(&a.1));
            Some(Seen { chart, land: dry / m.cells() as f32, kinds, rivers: m.reaches.len(), high: m.h.iter().copied().fold(0.0, f32::max) })
        })
        .ok()
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Everything that can be settled before a world is made: `pages` with their `knobs`, `presets`, `shapes`, `peoples`, and how small and how large it may be.
    #[func]
    fn genesis_table() -> VarDictionary {
        let pages: Array<VarDictionary> = Page::ALL
            .iter()
            .map(|(p, name, sign, about)| {
                let knobs: Array<VarDictionary> = KNOBS
                    .iter()
                    .filter(|k| k.page == *p)
                    .map(|k| {
                        let how = match k.how { How::Times => "times", How::Lean => "lean", How::Share => "share", How::Count => "count", How::Years => "years" };
                        vdict! { "key" => k.key, "name" => k.name, "about" => k.about, "low" => k.ends.0, "high" => k.ends.1, "lo" => k.lo as f64, "hi" => k.hi as f64, "step" => k.step as f64, "usual" => k.usual as f64, "how" => how }
                    })
                    .collect();
                vdict! { "name" => *name, "sign" => *sign, "about" => *about, "knobs" => &knobs }
            })
            .collect();
        let presets: Array<VarDictionary> = PRESETS
            .iter()
            .map(|p| {
                let mut g = Genesis::default();
                (p.set)(&mut g);
                vdict! { "name" => p.name, "about" => p.about, "sign" => p.sign, "set" => &told(&g) }
            })
            .collect();
        let shapes: Array<VarDictionary> = Shape::ALL.iter().map(|(s, n, a)| vdict! { "id" => *s as i64, "name" => *n, "about" => *a }).collect();
        let peoples: Array<VarDictionary> = PEOPLES.iter().take(9).enumerate().map(|(i, n)| vdict! { "id" => i as i64, "name" => *n, "about" => WHO[i] }).collect();
        vdict! { "pages" => &pages, "presets" => &presets, "shapes" => &shapes, "peoples" => &peoples, "least" => LEAST as i64, "most" => MOST as i64, "usual" => &told(&Genesis::default()) }
    }
    /// Somebody would like to see what sort of a land that makes. It is made on a thread of its own, and only the last one asked for is.
    #[func]
    fn genesis_look(&mut self, seed: i64, set: VarDictionary, px: i32) {
        let g = of(&vdict! { "genesis" => &set });
        let px = px.clamp(64, 1024);
        if self.look.job.is_some() {
            self.look.halt.store(true, Relaxed);
            self.look.next = Some((seed as u64, g, px));
            return;
        }
        self.look.halt = Arc::default();
        self.look.job = look(seed as u64, g, px, self.look.halt.clone());
    }
    /// The look at it, once there is one: `image`, how much of it is `land`, `kinds` of country with their shares, `rivers`, `high`. `busy` while one is being made.
    #[func]
    fn genesis_seen(&mut self) -> VarDictionary {
        if !self.look.job.as_ref().is_some_and(|j| j.is_finished()) {
            return vdict! { "busy" => self.look.job.is_some() };
        }
        let s = self.look.job.take().and_then(|j| j.join().ok()).flatten();
        if let Some((seed, g, px)) = self.look.next.take() {
            self.look.halt = Arc::default();
            self.look.job = look(seed, g, px, self.look.halt.clone());
        }
        let Some(s) = s else { return vdict! { "busy" => self.look.job.is_some() } };
        let kinds: Array<VarDictionary> = s.kinds.iter().take(6).map(|(n, k)| vdict! { "name" => *n, "share" => *k as f64 }).collect();
        let image: Gd<ImageTexture> = conv::texture(&s.chart, false);
        vdict! { "busy" => self.look.job.is_some(), "image" => &image, "land" => s.land as f64, "kinds" => &kinds, "rivers" => s.rivers as i64, "high" => s.high as f64 }
    }
}
