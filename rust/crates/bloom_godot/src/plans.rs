//! What a place is up to, for whoever has the back off it (F7): what the council wants and why, what is going up,
//! which block each builder has in mind, whom they are working with, and who is a long way from home.

use crate::conv;
use crate::world::BloomWorld;
use bloom_core::civ::arch;
use bloom_core::life::build::{Phase, WEIGHED};
use bloom_core::life::council::{Choice, MINDFUL, NOTICED};
use bloom_core::life::person::{Id, PLAYER};
use bloom_core::life::trek::Leg;
use bloom_core::life::yard::Stuff;
use bloom_core::world::block::{self, BLOCKS};
use godot::prelude::*;

fn floats(v: &[f32]) -> PackedFloat32Array {
    PackedFloat32Array::from(v.to_vec())
}
fn words(v: &[&str]) -> PackedStringArray {
    v.iter().map(|s| GString::from(*s)).collect::<Vec<_>>().into()
}

impl BloomWorld {
    /// A look at the stage, if nobody is busy with it.
    pub fn peek<R>(&self, f: impl FnOnce(&bloom_core::life::stage::Stage) -> R) -> Option<R> {
        self.sim.as_ref()?.stage.try_lock().map(|st| f(&st))
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// Which builder has which block in mind, what else they had an eye on, why this one, and with whom.
    #[func]
    fn build_claims(&self) -> VarArray {
        let Some(sim) = &self.sim else { return VarArray::new() };
        let Some(st) = sim.stage.try_lock() else { return VarArray::new() };
        st.live
            .iter()
            .flatten()
            .filter_map(|a| {
                let j = a.job.as_ref()?;
                let eyed: VarArray = j.eyed.iter().map(|(c, v)| vdict! { "at" => Vector3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), "v" => *v }.to_variant()).collect();
                let mate = st.get(j.with).map(|b| conv::v3(b.pos + glam::Vec3::Y));
                let what = match (j.haul, j.what) { (Some(k), _) => format!("a load of {}", k.text()), (_, block::AIR) => "clearing".to_string(), (_, s) => BLOCKS[(block::id(s) as usize).min(BLOCKS.len() - 1)].name.to_string() };
                let mut d = vdict! {
                    "id" => a.id as i64, "name" => st.soc.p(a.id).given.as_str(), "from" => conv::v3(a.pos), "to" => Vector3::new(j.at[0] as f32 + 0.5, j.at[1] as f32 + 0.5, j.at[2] as f32 + 0.5),
                    "what" => what.as_str(), "why" => j.why(), "eyed" => &eyed, "with" => if j.with != 0 { st.soc.p(j.with).given.as_str() } else { "" }, "x" => &floats(&j.x),
                    "phase" => match j.phase { Phase::Fetch => "fetching it", Phase::Walk => "on the way", Phase::Lay => "laying it", Phase::Carry => "carrying it back" },
                };
                if let Some(p) = mate {
                    d.set("mate", p);
                }
                Some(d.to_variant())
            })
            .collect()
    }
    /// Where the last few blocks went in, and how strong the scent of them still is.
    #[func]
    fn build_scent(&self) -> VarArray {
        self.peek(|st| st.crew.scent.iter().map(|(c, v)| vdict! { "at" => Vector3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), "v" => *v }.to_variant()).collect()).unwrap_or_default()
    }
    #[func]
    fn weigh_names() -> PackedStringArray {
        words(&WEIGHED)
    }

    /// The place nearest the player, with its lid off.
    #[func]
    fn council(&self) -> VarDictionary {
        let at = self.play.pos;
        self.peek(|st| {
            let s = &st.soc;
            let t = s.land.towns.iter().filter(|t| !s.towns[t.place as usize].folk.is_empty() && t.culture < 9).min_by(|a, b| { let d = |t: &bloom_core::civ::town::Town| ((t.x0 + t.n / 2) as f32 - at.x).hypot((t.z0 + t.n / 2) as f32 - at.z) - t.radius; d(a).total_cmp(&d(b)) })?.clone();
            let ti = t.place as usize;
            let q = &s.towns[ti];
            let c = (t.culture as usize).min(9);
            let title = |a: u16| GString::from(arch::title(a, t.culture));
            let wants = s.wants(ti);
            let list: VarArray = wants.iter().take(7).map(|w| vdict! { "name" => &title(w.arch), "v" => w.score, "why" => w.why.as_str(), "x" => &floats(&w.x) }.to_variant()).collect();
            let layers: VarArray = wants.first().map_or(VarArray::new(), |w| s.councils[c].layers(&w.x).iter().map(|l| floats(l).to_variant()).collect());
            let sites: VarArray = q
                .sites
                .iter()
                .map(|x| {
                    let l = &t.lots[x.lot as usize];
                    let (w, d) = l.stand.span();
                    let bill = s.bill((t.place, x.lot));
                    let need: Vec<String> = Stuff::ALL.into_iter().filter(|k| bill[*k as usize] >= 1.0).map(|k| format!("{} {:.0}", k.text(), bill[k as usize])).collect();
                    let short: Vec<String> = x.short.iter().map(|k| format!("{} ({:.0}% still set on it)", k.what.text(), k.wish * 100.0)).collect();
                    let instead: Vec<String> = x.instead.iter().map(|k| format!("{} for {}", k.1.text(), k.0.text())).collect();
                    let hands = st.live.iter().flatten().filter(|a| a.job.as_ref().is_some_and(|j| j.lot == (t.place, x.lot))).count();
                    vdict! {
                        "name" => &title(l.order.works_as()), "why" => x.why.as_str(), "done" => x.done, "foreman" => if x.foreman > PLAYER { s.p(x.foreman).given.as_str() } else { "" }, "hands" => hands as i64, "looks" => x.looks,
                        "need" => need.join(", ").as_str(), "short" => short.join(", ").as_str(), "instead" => instead.join(", ").as_str(),
                        "lo" => Vector3::new(l.stand.x as f32, l.stand.y as f32, l.stand.z as f32), "size" => Vector3::new(w as f32, l.mass.iter().map(|m| m.hi[1] - m.lo[1]).fold(4.0, f32::max), d as f32),
                    }
                    .to_variant()
                })
                .collect();
            let chosen: VarArray = s
                .chosen
                .iter()
                .filter(|x| x.town() == t.place)
                .map(|x| {
                    let (stand, arch, why, y) = match x {
                        Choice::Plot { lot, idea, .. } => (t.lots[*lot as usize].stand, t.lots[*lot as usize].order.arch, &idea.why, &idea.y),
                        Choice::Ground { draft, idea, .. } => (draft.stand, draft.order.arch, &idea.why, &idea.y),
                        Choice::Better { old, order, idea } => (t.lots[old.1 as usize].stand, order.works_as(), &idea.why, &idea.y),
                    };
                    let (w, d) = stand.span();
                    vdict! { "name" => &title(arch), "why" => why.as_str(), "y" => &floats(y), "lo" => Vector3::new(stand.x as f32, stand.y as f32, stand.z as f32), "size" => Vector3::new(w as f32, 6.0, d as f32) }.to_variant()
                })
                .collect();
            let yard: VarArray = Stuff::ALL.into_iter().filter(|k| *k != Stuff::Flesh || q.yard.have[*k as usize] > 1.0).map(|k| vdict! { "name" => k.text(), "have" => q.yard.have[k as usize], "want" => q.yard.want[k as usize] }.to_variant()).collect();
            let news: PackedStringArray = q.news.iter().rev().filter(|n| matches!(n.act, bloom_core::life::person::Deed::Built | bloom_core::life::person::Deed::Explored | bloom_core::life::person::Deed::Paid | bloom_core::life::person::Deed::Joined)).take(5).map(|n| GString::from(&n.text)).collect::<Vec<_>>().into();
            let (beds, jobs) = s.openings(ti);
            Some(vdict! {
                "name" => s.land.history.places[ti].name.as_str(), "kind" => format!("{:?}", t.kind).to_lowercase().as_str(), "people" => s.souls(ti) as i64, "purse" => q.treasury, "zeal" => q.zeal, "call" => s.call(t.place),
                "beds" => beds as i64, "jobs" => jobs as i64, "wants" => &list, "layers" => &layers, "minds" => &words(&MINDFUL), "noticed" => &words(&NOTICED), "sites" => &sites, "chosen" => &chosen, "yard" => &yard, "news" => &news,
                "road" => q.road.as_ref().map_or(String::new(), |r| format!("a road toward {}, {} of {} stretches", s.land.history.places[r.to as usize].name, r.done, r.line.len())).as_str(),
            })
        })
        .flatten()
        .unwrap_or_default()
    }

    /// People who have gone to see what is there: everybody's, or only those within so many metres.
    #[func]
    fn treks(&self, within: f32) -> VarArray {
        let at = self.play.pos;
        self.peek(|st| {
            let s = &st.soc;
            let now = s.clock.t;
            s.treks
                .iter()
                .filter(|t| t.leg != Leg::Pack)
                .filter_map(|t| {
                    let p = t.at(now);
                    let d = (p[0] - at.x).hypot(p[2] - at.z);
                    (within <= 0.0 || d < within).then(|| {
                        let path: PackedVector2Array = t.path.iter().rev().take(24).rev().map(|c| Vector2::new(c.0 as f32 * 32.0 + 16.0, c.1 as f32 * 32.0 + 16.0)).collect::<Vec<_>>().into();
                        let who: PackedStringArray = t.who.iter().map(|i: &Id| GString::from(&s.p(*i).given)).collect::<Vec<_>>().into();
                        vdict! {
                            "id" => t.id as i64, "lead" => s.p(t.lead).given.as_str(), "lead_id" => t.lead as i64, "who" => &who, "at" => Vector3::new(p[0], p[1], p[2]), "home" => t.home as i64, "from" => s.land.history.places[t.home as usize].name.as_str(),
                            "culture" => s.land.history.places[t.home as usize].culture as i64, "aim" => t.aim.text(s).as_str(), "leg" => match t.leg { Leg::Pack => "packing", Leg::Walk => if t.back { "going home" } else { "walking" }, Leg::Look => "looking at something", Leg::Rest => "resting their feet", Leg::Camp => "camped", Leg::Fall => if s.clock.is_night() { "in among the houses, with blackened faces" } else { "in among the houses, with their hands in the tills" } },
                            "goal" => Vector2::new(t.goal.0 as f32 * 32.0 + 16.0, t.goal.1 as f32 * 32.0 + 16.0), "path" => &path, "food" => t.food, "nights" => t.nights as i64, "found" => t.finds.len() as i64, "back" => t.back,
                        }
                        .to_variant()
                    })
                })
                .collect()
        })
        .unwrap_or_default()
    }
    /// A town is given something out of the bag: what it came to, and what they say.
    #[func]
    fn donate(&self, town: i64, item: i64, n: i64) -> GString {
        self.stage(|st| {
            let (item, n) = (item as u16, n.max(0) as u16);
            if town < 0 || town as usize >= st.soc.towns.len() || st.soc.p(PLAYER).bag.count(item) < n as u32 || n == 0 {
                return GString::new();
            }
            match st.soc.donate(PLAYER, town as u16, item, n as u32) {
                Some((_, say)) => {
                    st.soc.p_mut(PLAYER).bag.take(item, n);
                    GString::from(&say)
                }
                None => GString::new(),
            }
        })
        .unwrap_or_default()
    }
}
