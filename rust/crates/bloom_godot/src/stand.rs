//! What the page about a display stand asks of the world (`godot/scripts/ui/stand.gd`): its dials, whom it has, how that is to bear, and who could be put up there.
//!
//! Nothing is decided here (`bloom_core::life::stand`): there is one list of dials for everybody, and the page is drawn off it. Whatever comes back as words is a whole
//! sentence saying why not; no words, and it has been done.

use crate::world::BloomWorld;
use bloom_core::life::fast::Ache;
use bloom_core::life::stage::Stage;
use bloom_core::life::stand::{colour, is_stand, Setting, DIALS};
use bloom_core::life::person::PLAYER;
use bloom_core::time::HOUR;
use bloom_core::world::props::Prop;
use glam::Vec3;
use godot::prelude::*;

/// How far one may be from it with the page open.
const FAR: f32 = 7.0;

/// The plate with that number, if it is anywhere near.
fn plate(st: &Stage, prop: i64) -> Option<Prop> {
    st.find_prop(st.you.pos, FAR, |q| q.id == prop as u32 && is_stand(q.kind))
}
fn said(r: Result<(), String>) -> GString {
    r.err().map_or(GString::new(), |e| GString::from(e.as_str()))
}
const GONE: &str = "It is not there any more.";

#[godot_api(secondary)]
impl BloomWorld {
    /// Everything on the page. Empty, if there is no such stand near by.
    #[func]
    fn stand_page(&self, prop: i64) -> VarDictionary {
        self.stage(|st| {
            let Some(q) = plate(st, prop) else { return VarDictionary::new() };
            let next = st.one_for_the_stand(&q);
            let s = st.standing(&q);
            // (one of a nest's: whoever is to be up there is for the house to say)
            let theirs = st.plate_of_theirs(&q).is_some();
            let (strain, ache) = s.set.strain();
            let c = colour(s.set.hue);
            let dials: VarArray = DIALS.iter().map(|d| vdict! {
                "id" => d.id, "name" => d.name, "about" => d.about, "lo" => d.lo, "hi" => d.hi, "step" => d.step, "unit" => d.unit, "group" => d.group, "v" => s.set.get(d.id).unwrap_or(0.0),
            }.to_variant()).collect();
            let worst = match ache { Ache::None => "", Ache::Arms => "their shoulders", Ache::Tight => "the cuffs", Ache::Giddy => "their balance", Ache::Lean => "the blood in their head", Ache::High => "the height", Ache::Work => "the work" };
            let mut out = vdict! {
                "prop" => prop, "dials" => &dials, "comfort" => s.set.comfort(), "strain" => strain, "worst" => worst, "plate" => s.set.plate.as_str(), "colour" => Color::from_rgb(c[0], c[1], c[2]),
                "at" => crate::conv::v3(Vec3::from(q.pos)), "who" => s.who as i64, "next" => next.map_or(0, |i| i as i64), "next_name" => next.map_or(String::new(), |i| st.soc.p(i).given.clone()).as_str(),
            };
            out.set("theirs", theirs);
            let kept: VarArray = st.canister.iter().filter(|_| !theirs).map(|k| vdict! { "id" => k.who as i64, "name" => st.soc.p(k.who).given.as_str() }.to_variant()).collect();
            out.set("capsules", &kept);
            if s.who != 0 {
                let p = st.soc.p(s.who);
                let hours = ((st.soc.clock.t - s.since) / HOUR) as f32;
                out.set("name", p.name().as_str());
                out.set("given", p.given.as_str());
                out.set("hours", hours);
                out.set("tall", st.get(s.who).map_or(1.65, |a| a.tall));
                out.set("hope", p.plight.as_ref().map_or(1.0, |q| q.hope));
                out.set("says", st.get(s.who).and_then(|a| a.say.as_ref()).map_or(String::new(), |l| l.text.clone()).as_str());
                out.set("doing", st.get(s.who).and_then(|a| a.fast.as_ref()).map_or("", |f| doing(f.way)));
                out.set("fear", p.mood.fear);
                out.set("like", p.tie(PLAYER).map_or(0.0, |t| t.like));
            }
            out
        }).unwrap_or_default()
    }
    /// Turn one of its dials.
    #[func]
    fn stand_dial(&self, prop: i64, id: GString, v: f32) -> GString {
        self.stage(|st| match plate(st, prop) { Some(q) => said(st.turns_the_dial(&q, &id.to_string(), v, PLAYER)), None => GONE.into() }).unwrap_or_default()
    }
    /// All of them back to where they were when it was new; or set at a venture, as somebody would with taste.
    #[func]
    fn stand_reset(&self, prop: i64, anyhow: bool) -> GString {
        self.stage(|st| {
            let Some(q) = plate(st, prop) else { return GONE.into() };
            let to = if anyhow { Setting::by_chance(&mut st.rng.fork("stand")) } else { Setting::default() };
            for d in DIALS {
                if let Some(v) = to.get(d.id) { if let Err(e) = st.turns_the_dial(&q, d.id, v, PLAYER) { return GString::from(e.as_str()) } }
            }
            GString::new()
        }).unwrap_or_default()
    }
    /// What is written on it.
    #[func]
    fn stand_plate(&self, prop: i64, text: GString) {
        self.stage(|st| if let Some(q) = plate(st, prop) { st.names_the_plate(&q, &text.to_string()) });
    }
    /// The field goes off, and whoever is in it comes down.
    #[func]
    fn stand_down(&self, prop: i64) -> GString {
        self.stage(|st| { let Some(q) = plate(st, prop) else { return GONE.into() }; match st.lets_them_down(&q) { Ok(s) | Err(s) => GString::from(s.as_str()) } }).unwrap_or_default()
    }
    /// Whoever one has with one goes up; or, with `capsule` from nought, whoever is in that one.
    #[func]
    fn stand_up(&self, prop: i64, capsule: i64) -> GString {
        self.stage(|st| {
            let Some(q) = plate(st, prop) else { return GONE.into() };
            if capsule >= 0 { return said(st.out_onto_the_stand(capsule as usize, &q).map(|_| ())) }
            match st.one_for_the_stand(&q) { Some(id) => said(st.onto_the_stand(&q, id)), None => "There is nobody near enough to it.".into() }
        }).unwrap_or_default()
    }
}

/// What they are about, for the page.
fn doing(w: bloom_core::life::fast::Way) -> &'static str {
    use bloom_core::life::fast::Way::*;
    match w {
        Dazed => "does not know yet what has happened", Look => "looks how it is made", Wrench => "pulls at it", Plead => "asks to be let down", Shout => "calls for help", Reason => "talks it over", Rage => "is furious", Limp => "hangs there",
        Weep => "is crying", Pray => "is praying", Count => "is counting", Warn => "warns somebody", Sing => "sings under their breath", Rest => "has stopped fighting it", Jest => "makes light of it", Shut => "has shut their eyes",
    }
}
