//! The NPC display stand: a shallow plate of metal, and over it a field that keeps somebody in the air in the middle of it, by the wrists
//! and the ankles, for whoever wants to look at them.
//!
//! The plate is a piece of furniture like any other. It is carried about, set down, and picked up again when there is nobody over it.
//! What it is set to ([`Setting`]) and whom it has is written down here under its number ([`Standing`], `Society::stands`); what whoever
//! it has makes of that is theirs (`fast`). While they are in it nothing in them runs down: they are not hungry, not thirsty and not
//! tired, they do not bleed and do not heal. They notice.
//!
//! Whoever can turn a dial can turn these, and there is one list of them for everybody ([`DIALS`]): the page that opens on the plate, the
//! gallery of a nest, and the language model all go by it. A dial that is turned while somebody is up there is felt by them at once
//! (`feels_the_change`), and they know whose hand that was.
//!
//! The same plates stand in the gallery of a nest (`nest/gallery.rs`), each set as somebody there likes it, and one turns their dials on the same page.
//!
//! Putting somebody up there who has not asked for it is what the law calls seizing them (`law`), and everybody who sees it may say so.

use super::fast::{Ache, By, Seat};
use super::live::*;
use super::person::{Id, *};
use super::society::Society;
use super::stage::*;
use super::tidings::Tone;
use crate::anim::fasten::{grips, Fastened};
use crate::anim::Stance;
use crate::rng::{hash01, Rng};
use crate::world::props::{p, Prop};
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What a stand is set to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setting {
    /// degrees a second, to the left below nought
    pub spin: f32,
    /// how high over the plate their soles are, metres
    pub high: f32,
    /// how high the arms are held, degrees from hanging down
    pub arms: f32,
    /// how far apart the feet are: 0 side by side .. 1 under the shoulders
    pub feet: f32,
    /// how far the whole of them leans ahead, degrees, or back
    pub lean: f32,
    /// play in the cuffs, metres
    pub give: f32,
    /// how far they rise and sink with it, metres
    pub bob: f32,
    /// how much of what they try the field swallows, 0 .. 1
    pub calm: f32,
    /// colour, once round the wheel, and how bright, 0 .. 1
    pub hue: f32,
    pub glow: f32,
    /// the field itself is to be seen, and not only what is on their wrists
    pub beam: bool,
    /// nothing they say gets out
    pub hush: bool,
    /// what stands on the plate
    pub plate: String,
}
impl Default for Setting {
    fn default() -> Setting {
        Setting { spin: 9.0, high: 0.45, arms: 58.0, feet: 0.45, lean: 0.0, give: 0.06, bob: 0.03, calm: 0.25, hue: 0.47, glow: 0.7, beam: true, hush: false, plate: String::new() }
    }
}

/// One thing that can be turned: its name for ever, its name on the page, a sentence under it, how far it goes, in what steps, and in what.
/// What goes from 0 to 1 in one step is a switch.
#[derive(Clone, Copy, Debug)]
pub struct Dial {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub lo: f32,
    pub hi: f32,
    pub step: f32,
    pub unit: &'static str,
    /// which part of the page it stands on
    pub group: &'static str,
}
const fn dial(id: &'static str, name: &'static str, about: &'static str, [lo, hi, step]: [f32; 3], unit: &'static str, group: &'static str) -> Dial {
    Dial { id, name, about, lo, hi, step, unit, group }
}
/// Everything there is to turn on one of these, in order.
pub const DIALS: &[Dial] = &[
    dial("spin", "Rotation", "How fast it turns them, and which way round. Above a dozen degrees a second most people feel it.", [-60.0, 60.0, 1.0], "°/s", "Motion"),
    dial("high", "Height", "From the plate to the soles of their feet.", [0.10, 1.60, 0.05], "m", "Motion"),
    dial("bob", "Drift", "How far they rise and sink with the field.", [0.0, 0.15, 0.01], "m", "Motion"),
    dial("arms", "Arms", "How high the cuffs hold their arms: hanging, straight out, or up. Nobody likes them up for long.", [0.0, 165.0, 5.0], "°", "Hold"),
    dial("feet", "Stance", "From feet side by side to feet under the shoulders. It goes no further.", [0.0, 1.0, 0.05], "", "Hold"),
    dial("lean", "Lean", "The whole of them, ahead or back.", [-25.0, 25.0, 1.0], "°", "Hold"),
    dial("give", "Slack", "Play in the cuffs. More of it is kinder, and they have more to pull at.", [0.0, 0.25, 0.01], "m", "Hold"),
    dial("calm", "Damping", "How much of what they try the field swallows.", [0.0, 1.0, 0.05], "", "Hold"),
    dial("hue", "Colour", "Of the field, and of what is on their wrists.", [0.0, 1.0, 0.01], "hue", "Field"),
    dial("glow", "Brightness", "How much light it gives.", [0.05, 1.0, 0.05], "", "Field"),
    dial("beam", "Beam", "Is the field itself to be seen?", [0.0, 1.0, 1.0], "", "Field"),
    dial("hush", "Silence", "Nothing they say gets out. One sees that they say it.", [0.0, 1.0, 1.0], "", "Field"),
];

impl Setting {
    pub fn get(&self, id: &str) -> Option<f32> {
        Some(match id {
            "spin" => self.spin, "high" => self.high, "bob" => self.bob, "arms" => self.arms, "feet" => self.feet, "lean" => self.lean, "give" => self.give, "calm" => self.calm, "hue" => self.hue, "glow" => self.glow,
            "beam" => self.beam as u8 as f32, "hush" => self.hush as u8 as f32, _ => return None,
        })
    }
    /// Turn one of them, as far as it goes. False, if there is none that is called that.
    pub fn set(&mut self, id: &str, v: f32) -> bool {
        let Some(d) = DIALS.iter().find(|d| d.id == id) else { return false };
        if !v.is_finite() { return false }
        let v = v.clamp(d.lo, d.hi);
        match id {
            "spin" => self.spin = v, "high" => self.high = v, "bob" => self.bob = v, "arms" => self.arms = v, "feet" => self.feet = v, "lean" => self.lean = v, "give" => self.give = v, "calm" => self.calm = v, "hue" => self.hue = v, "glow" => self.glow = v,
            "beam" => self.beam = v > 0.5, "hush" => self.hush = v > 0.5, _ => return false,
        }
        true
    }
    /// How it is to hang in it, 0 as in a warm bath .. 1 nobody could bear it for long, and what is the worst of it.
    pub fn strain(&self) -> (f32, Ache) {
        // (a shoulder does not mind being level. Above that the blood has to go uphill)
        let arms = ((self.arms - 95.0) / 70.0).clamp(0.0, 1.0) * 0.85;
        let tight = ((0.035 - self.give) / 0.035).clamp(0.0, 1.0) * 0.50;
        // (what is in the inner ear stops answering at some two degrees a second squared, and not before; so it is the speed that one feels, and every change of it)
        let giddy = ((self.spin.abs() - 12.0) / 48.0).clamp(0.0, 1.0).sqrt() * 0.95;
        let lean = (self.lean.abs() / 25.0).powi(2) * 0.55;
        let high = ((self.high - 0.9) / 0.7).clamp(0.0, 1.0) * 0.40;
        let all = [(arms, Ache::Arms), (tight, Ache::Tight), (giddy, Ache::Giddy), (lean, Ache::Lean), (high, Ache::High)];
        let worst = all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).expect("five of them");
        let sum = 1.0 - all.iter().map(|a| 1.0 - a.0).product::<f32>();
        (sum.clamp(0.0, 1.0), if worst.0 > 0.12 { worst.1 } else { Ache::None })
    }
    /// How one is held by it, as whoever hangs there would tell it.
    pub fn told(&self) -> String {
        let mut v = vec![match self.arms { a if a < 25.0 => "Your arms hang at your sides.", a if a < 72.0 => "Your arms are held out from your sides.", a if a < 110.0 => "Your arms are held straight out.", _ => "Your arms are held up over your head." }];
        match self.spin.abs() { s if s < 1.0 => {} s if s < 13.0 => v.push("It turns you round, slowly."), s if s < 30.0 => v.push("It turns you round and round."), _ => v.push("It spins you until everything swims.") }
        if self.lean > 6.0 { v.push("You are tipped forward.") } else if self.lean < -6.0 { v.push("You are tipped back.") }
        if self.high > 0.9 { v.push("It is a long way down to the floor.") }
        if self.hush { v.push("Nothing you say gets out of it.") }
        v.join(" ")
    }
    /// One word for that, for the page.
    pub fn comfort(&self) -> &'static str {
        match self.strain().0 { x if x < 0.10 => "Comfortable", x if x < 0.28 => "Bearable", x if x < 0.50 => "Hard on them", x if x < 0.75 => "Painful", _ => "Cruel" }
    }
    /// Set by somebody whose stand it is and who has taste: no two in a gallery are alike.
    pub fn by_chance(r: &mut Rng) -> Setting {
        let spin = if r.chance(0.2) { 0.0 } else { r.range(4.0, 16.0) * if r.chance(0.5) { 1.0 } else { -1.0 } };
        Setting {
            spin, high: r.range(0.25, 1.1), arms: *r.pick(&[12.0, 35.0, 58.0, 74.0, 90.0, 118.0, 140.0]), feet: r.range(0.0, 0.9), lean: if r.chance(0.6) { 0.0 } else { r.range(-14.0, 14.0) }, give: r.range(0.02, 0.12), bob: r.range(0.0, 0.08),
            calm: r.range(0.1, 0.9), hue: *r.pick(&[0.33, 0.38, 0.45, 0.50, 0.78, 0.86, 0.02, 0.12]), glow: r.range(0.45, 1.0), beam: r.chance(0.85), hush: r.chance(0.4), plate: String::new(),
        }
    }
    pub fn fastened(&self) -> Fastened {
        Fastened { grips: grips::ALL, arms: self.arms, ahead: 4.0, reach: 0.97, feet: self.feet, lean: self.lean, give: self.give, lifts: self.give.min(0.10), ..Default::default() }.sane()
    }
}

/// One of these plates, whom it has, and how it is set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub prop: u32,
    pub at: [f32; 3],
    pub yaw: f32,
    #[serde(default)]
    pub set: Setting,
    /// nobody: 0
    #[serde(default)]
    pub who: Id,
    #[serde(default)]
    pub by: Id,
    #[serde(default)]
    pub since: f64,
    /// how far round they have got, degrees, and how fast they are going round just now: it takes a moment to get there
    #[serde(default)]
    pub round: f32,
    #[serde(default)]
    pub pace: f32,
    /// how high they are, on the way to where they are to be
    #[serde(default)]
    pub up: f32,
    /// whom they followed before
    #[serde(default)]
    pub before: Id,
}
impl Standing {
    pub fn new(q: &Prop) -> Standing {
        Standing { prop: q.id, at: q.pos, yaw: q.yaw, set: Setting::default(), who: 0, by: 0, since: 0.0, round: 0.0, pace: 0.0, up: 0.0, before: 0 }
    }
    /// Their soles, and which way they face, as the diary has it.
    pub fn has_them_at(&self) -> ([f32; 3], f32) {
        ([self.at[0], self.at[1] + PLATE + self.up, self.at[2]], wrap(self.yaw + self.round.to_radians()))
    }
    pub(super) fn lets_go(&mut self) {
        (self.who, self.by, self.before, self.pace, self.up) = (0, 0, 0, 0.0, 0.0);
    }
    /// How it has them at such a moment.
    pub(super) fn seat(&self, time: f32) -> Seat {
        let (at, yaw) = self.has_them_at();
        let bob = self.set.bob * ((time * 0.9 + self.prop as f32 * 1.7).sin() * 0.7 + (time * 0.43 + self.prop as f32).sin() * 0.3);
        let (strain, ache) = self.set.strain();
        Seat { at: Vec3::from(at) + Vec3::Y * bob, yaw, how: self.set.fastened(), stance: Stance::Held, strain, ache, hushed: self.set.hush, damps: self.set.calm }
    }
}
/// How thick the plate is, metres.
pub const PLATE: f32 = 5.0 / 32.0;
/// How near one has to stand to work one, and how near to it whoever one has with one.
pub const REACH: f32 = 3.4;
const BESIDE: f32 = 4.5;

pub fn is_stand(kind: u16) -> bool {
    kind == p::DISPLAY_STAND
}

impl Society {
    pub fn stand(&self, prop: u32) -> Option<&Standing> {
        self.stands.iter().find(|s| s.prop == prop)
    }
    /// What is written down about a stand, or what there is to be written about one that nobody has touched yet.
    pub fn stand_of(&mut self, q: &Prop) -> &mut Standing {
        if let Some(i) = self.stands.iter().position(|s| s.prop == q.id) {
            let s = &mut self.stands[i];
            // (it may have been carried somewhere else meanwhile)
            (s.at, s.yaw) = (q.pos, q.yaw);
            return s;
        }
        self.stands.push(Standing::new(q));
        self.stands.last_mut().expect("just now")
    }
}

impl Stage {
    /// Whoever stands near enough to a stand to be put up there by the player: on the end of their chain, before anybody who only comes along.
    pub fn one_for_the_stand(&self, q: &Prop) -> Option<Id> {
        if self.plate_of_theirs(q).is_some() { return None }
        let at = Vec3::from(q.pos);
        let near = |id: Id| self.get(id).is_some_and(|a| (a.pos - at).length() < BESIDE) && self.soc.may_be_held(id).is_ok();
        self.leashes.iter().filter(|l| l.held).map(|l| l.who).find(|i| near(*i)).or_else(|| self.live.iter().flatten().filter(|a| self.soc.p(a.id).follows == PLAYER || matches!(a.react, React::Follow { who } if who == PLAYER)).map(|a| a.id).find(|i| near(*i)))
    }

    /// The field takes somebody who is on the stage.
    pub fn onto_the_stand(&mut self, q: &Prop, who: Id) -> Result<(), String> {
        if self.plate_of_theirs(q).is_some() { return Err(super::nest::gallery::NOT_YOURS.into()) }
        self.soc.may_be_held(who)?;
        if self.soc.stand(q.id).is_some_and(|s| s.who != 0) { return Err("There is somebody in it already.".into()) }
        let Some(at) = self.get(who).map(|a| a.pos) else { return Err(String::new()) };
        let now = self.soc.clock.t;
        let before = self.soc.p(who).follows;
        let fond = self.soc.p(who).tie(PLAYER).map_or(0.0, |t| (t.like + t.trust * 0.5).clamp(0.0, 1.0));
        let given = self.soc.p(who).given.clone();
        self.unbind(who, PLAYER);
        self.soc.p_mut(who).follows = 0;
        {
            let s = self.soc.stand_of(q);
            (s.who, s.by, s.since, s.before, s.pace) = (who, PLAYER, now, before, 0.0);
            // (up from where they stood, and facing as they did)
            s.up = (at.y - s.at[1] - PLATE).clamp(0.0, 0.6);
        }
        let yaw = self.get(who).map_or(0.0, |a| a.yaw);
        if let Some(s) = self.soc.stands.iter_mut().find(|s| s.prop == q.id) { s.round = wrap(yaw - s.yaw).to_degrees() }
        self.takes_hold_of(who, By::Stand(q.id), PLAYER);
        let at = Vec3::from(q.pos);
        self.events.push(Event::Sound { name: "stand_on", at: at + Vec3::Y, loud: 0.9 });
        self.noises.push(Noise { at, loud: 7.0, by: PLAYER, dire: false, plea: Plea::None });
        {
            let t = self.soc.p_mut(who).tie_mut(PLAYER, now);
            t.like = (t.like - 0.40 * (1.0 - fond * 0.75)).max(-1.0);
            t.trust = (t.trust - 0.6 * (1.0 - fond * 0.6)).max(-1.0);
            t.fear = (t.fear + 0.4 * (1.0 - fond)).min(1.0);
        }
        if let Some(a) = self.get_mut(who) {
            a.feel("fear", 0.6 * (1.0 - fond * 0.8));
            a.feel("anger", 0.3 * (1.0 - fond));
        }
        let seen = self.onlookers(&[PLAYER, who]);
        self.soc.wrong(Deed::Seized, PLAYER, who, -0.9, at.into(), &seen);
        for w in seen {
            if let Some(a) = self.get_mut(w) {
                a.feel("surprise", 0.8);
                a.feel("fear", 0.3);
                a.pressed = 0.0;
            }
        }
        self.soc.p_mut(who).keep_word(now, Voice::Deed, format!("You had {given} lifted up in the field of a display stand."));
        Ok(())
    }
    /// The same, straight out of a capsule. (What they remember is that they stood somewhere else a moment ago.)
    pub fn out_onto_the_stand(&mut self, k: usize, q: &Prop) -> Result<Id, String> {
        let Some(who) = self.canister.get(k).map(|c| c.who) else { return Err("There is nobody in the canister.".into()) };
        if self.plate_of_theirs(q).is_some() { return Err(super::nest::gallery::NOT_YOURS.into()) }
        self.soc.may_be_held(who)?;
        if self.soc.stand(q.id).is_some_and(|s| s.who != 0) { return Err("There is somebody in it already.".into()) }
        let at = Vec3::from(q.pos) + Vec3::Y * (PLATE + 0.02);
        let to = self.you.pos - at;
        let yaw = yaw_of(Vec3::new(to.x, 0.0, to.z).normalize_or(Vec3::Z));
        self.let_out(k, at, yaw);
        if self.get(who).is_none() { return Err("There is no room over it.".into()) }
        self.onto_the_stand(q, who)?;
        Ok(who)
    }
    /// The field goes off, and whoever was in it comes down.
    pub fn down_from_the_stand(&mut self, prop: u32, by: Id) -> Option<Id> {
        let s = self.soc.stand(prop)?.clone();
        if s.who == 0 { return None }
        let at = Vec3::from(s.at);
        let same = by == s.by;
        self.comes_down(s.who);
        if self.soc.p(s.who).alive() { self.soc.p_mut(s.who).follows = 0 }
        self.events.push(Event::Sound { name: "stand_off", at: at + Vec3::Y, loud: 0.8 });
        let now = self.soc.clock.t;
        if by == PLAYER {
            let given = self.soc.p(s.who).given.clone();
            self.soc.p_mut(s.who).keep_word(now, Voice::Deed, format!("You let {given} down off the display stand."));
            // (whoever did it is not thanked for undoing it: somebody who comes along and does is)
            if same { self.with_their_neck_their_own(s.who) } else { self.somebody_was_let_out(s.who, by) }
        } else if by > PLAYER {
            self.somebody_was_let_out(s.who, by);
        }
        Some(s.who)
    }
    /// They were in something, and somebody who had not put them there has got them out.
    pub(super) fn somebody_was_let_out(&mut self, who: Id, by: Id) {
        if who == by || by == 0 || !self.soc.p(who).alive() { return }
        let now = self.soc.clock.t;
        let t = self.soc.p_mut(who).tie_mut(by, now);
        (t.like, t.trust, t.fear) = ((t.like + 0.45).min(1.0), (t.trust + 0.45).min(1.0), t.fear * 0.4);
        let town = self.soc.p(who).town;
        self.soc.deed(Deed::Saved, by, who, town, None, String::new());
        let eye = if by == PLAYER { self.you.eye } else { self.get(by).map_or(Vec3::ZERO, |a| a.eye()) };
        let time = self.time;
        if let Some(a) = self.get_mut(who) {
            a.feel("joy", 0.6);
            a.heat.fade_one("fear", 0.4);
            a.focus = Focus { at: eye, who: by, pull: 1.6, until: time + 3.0 };
            a.react = React::Follow { who: by };
            a.led_out = 16.0;
        }
    }

    /// Turn one of its dials.
    pub fn turns_the_dial(&mut self, q: &Prop, id: &str, v: f32, by: Id) -> Result<(), String> {
        if !is_stand(q.kind) { return Err("That has no dials.".into()) }
        if let Some((nest, k)) = self.plate_of_theirs(q) { return self.turns_their_dial(nest, k, id, v, by) }
        let s = self.soc.stand_of(q);
        let was = s.set.strain().0;
        if !s.set.set(id, v) { return Err("There is no such dial on it.".into()) }
        let (who, is) = (s.who, s.set.strain().0);
        if who != 0 { self.feels_the_change(who, by, was, is) }
        Ok(())
    }
    /// What stands on the plate.
    pub fn names_the_plate(&mut self, q: &Prop, text: &str) {
        let t: String = text.chars().filter(|c| !c.is_control()).take(48).collect();
        let t = t.trim().to_string();
        if let Some((nest, k)) = self.plate_of_theirs(q) { if let Some(p) = self.soc.nest_mut(nest).and_then(|n| n.plates.get_mut(k as usize)) { p.set.plate = t; } return }
        self.soc.stand_of(q).set.plate = t;
    }

    /// Once a step: they go round, they get to where they are to be, and a stand that is not there any more has nobody.
    pub(super) fn stands_turn(&mut self, dt: f32) {
        if self.soc.stands.is_empty() { return }
        let near = |s: &Standing, c: Vec3| (s.at[0] - c.x).hypot(s.at[2] - c.z) < 150.0;
        let c = self.you.pos;
        for s in &mut self.soc.stands {
            if s.who == 0 { continue }
            // (whatever has a weight does not go round at once)
            s.pace += (s.set.spin - s.pace).clamp(-14.0 * dt, 14.0 * dt);
            s.round = (s.round + s.pace * dt).rem_euclid(360.0);
            s.up += (s.set.high - s.up).clamp(-0.55 * dt, 0.55 * dt);
        }
        // a look at each of them, one after another: is it there, and is whoever is in it still somebody who may be?
        let n = self.soc.stands.len();
        let k = (self.time * 20.0) as usize % n.max(20);
        let Some(s) = self.soc.stands.get(k).cloned() else { return };
        if s.who != 0 {
            let q = self.soc.p(s.who);
            if !q.alive() || !q.adult(&self.soc.clock) || q.fast != Some(By::Stand(s.prop)) {
                if q.fast == Some(By::Stand(s.prop)) { self.comes_down(s.who) } else if let Some(s) = self.soc.stands.get_mut(k) { s.lets_go() }
                return;
            }
        }
        if near(&s, c) && self.store.loaded(s.at[0] as i32, s.at[2] as i32) && self.find_prop(Vec3::from(s.at), 0.7, |q| q.id == s.prop).is_none() {
            // somebody has carried it off, or broken it
            if s.who != 0 {
                let name = self.soc.p(s.who).given.clone();
                self.comes_down(s.who);
                self.events.push(Event::Sound { name: "stand_off", at: Vec3::from(s.at) + Vec3::Y, loud: 0.8 });
                if near(&s, c) && (Vec3::from(s.at) - c).length() < 20.0 { self.toast(Tone::Word, format!("The light goes out, and {name} comes down with it.")) }
            }
            // (how it was set goes with it in the bag, and is there again when it is set down)
            let i = self.soc.stands.iter().position(|x| x.prop == s.prop);
            if let Some(i) = i { self.soc.stands.remove(i); }
        }
    }
    /// All of them that are near, for whoever draws them.
    pub fn stands_in_sight(&self) -> Vec<Standing> {
        let c = self.you.pos;
        self.soc.stands.iter().filter(|s| (s.at[0] - c.x).hypot(s.at[2] - c.z) < 120.0).cloned().chain(self.their_stands()).collect()
    }
}

/// How a field of that colour looks, 0 .. 1 each.
pub fn colour(hue: f32) -> [f32; 3] {
    let h = hue.rem_euclid(1.0) * 6.0;
    let k = |n: f32| { let x = (n + h).rem_euclid(6.0); (2.0 - (x - 3.0).abs()).clamp(0.0, 1.0) };
    // (never quite pure: light that has been through a field has some of everything in it)
    [k(3.0), k(1.0), k(5.0)].map(|v| 0.10 + 0.90 * v)
}
/// Which of a few ways of standing about it starts with: so that two on one square do not go round in step.
pub fn starts_at(prop: u32) -> f32 {
    hash01(prop as u64, &[0x57A2D]) * 360.0
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::{room, stand};
    use super::super::society::tests::world;
    use super::super::ropes::tests::floor;
    use super::*;
    use crate::life::hands::BELT;
    use crate::life::item::goods;

    /// A stand on a level floor, and so many people round it.
    fn some(n: usize, ok: impl Fn(&Person, &crate::time::Clock) -> bool) -> (Stage, Prop, Vec<Id>) {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let q = stand(&mut st, p::DISPLAY_STAND, Vec3::new(5.5, 64.0, 5.5), 1.0);
        let v: Vec<Id> = (20..20000).filter(|i| (*i as usize) < st.soc.people.len()).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.role != Role::Stock && ok(p, &c) }).take(n).collect();
        for (k, id) in v.iter().enumerate() {
            st.live.push(Some(Box::new(Live::new(*id, Vec3::new(3.0 + k as f32 * 1.4, 64.0, 7.5), 0.0, 1.7, 3))));
            st.at.insert(*id, k);
            st.soc.live.insert(*id);
        }
        st.you = You { pos: Vec3::new(5.5, 64.0, 9.0), eye: Vec3::new(5.5, 65.6, 9.0), look: Vec3::NEG_Z, here: true, ..Default::default() };
        (st, q, v)
    }
    fn grown(p: &Person, c: &crate::time::Clock) -> bool {
        p.adult(c) && p.body.gait() > 0.9
    }

    /// They hang where it has them, go round with it, need nothing, and are on their feet again when it goes off.
    #[test]
    fn up_round_and_down_again() {
        let (mut st, q, v) = some(1, grown);
        let id = v[0];
        st.soc.p_mut(id).need.food = 0.37;
        st.soc.p_mut(id).need.water = 0.21;
        st.soc.p_mut(id).need.sleep = 0.44;
        let need = st.soc.p(id).need;
        assert_eq!(st.onto_the_stand(&q, id), Ok(()));
        assert!(st.onto_the_stand(&q, id).is_err(), "once is enough");
        let (mut yaws, mut said) = (vec![], 0);
        for i in 0..20 * 40 {
            st.tick(0.05);
            let a = st.get(id).expect("in sight");
            assert!(a.stance == Stance::Held && a.bound == Bound::Fast, "{:?} {:?} at {i}", a.stance, a.bound);
            if i % 20 == 0 { yaws.push(a.yaw) }
            said += st.events.drain(..).filter(|e| matches!(e, Event::Say { who, .. } if *who == id)).count();
        }
        let a = st.get(id).expect("in sight");
        let set = Setting::default();
        assert!((a.pos.y - (64.0 + PLATE + set.high)).abs() < 0.1 && (a.pos.x - 5.5).abs() < 0.02, "at {}", a.pos);
        let turned: f32 = yaws.windows(2).map(|w| wrap(w[1] - w[0])).sum();
        assert!((turned.to_degrees() - set.spin * 39.0).abs() < 40.0, "turned by {}", turned.to_degrees());
        assert!(said > 0, "not a word out of them in forty seconds");
        let q2 = st.soc.p(id);
        assert_eq!((q2.need.food, q2.need.water, q2.need.sleep), (need.food, need.water, need.sleep), "something in them ran down");
        assert!(q2.plight.as_ref().is_some_and(|p| p.taken && p.by == PLAYER && p.sure > 0.8), "they have not noticed");
        assert!(q2.memory.iter().any(|m| m.act == Deed::Seized && m.by == PLAYER));
        assert!(st.as_fastened(st.get(id).expect("there")).is_some_and(|f| f.grips == grips::ALL));
        assert_eq!(st.down_from_the_stand(q.id, PLAYER), Some(id));
        for _ in 0..60 { st.tick(0.05) }
        let a = st.get(id).expect("in sight");
        assert!(a.bound == Bound::Free && a.fast.is_none() && a.pos.y < 64.2 && st.soc.p(id).fast.is_none(), "{:?} at {}", a.stance, a.pos);
        assert!(st.soc.stand(q.id).is_some_and(|s| s.who == 0));
    }
    /// Never a child, whatever is asked; and whoever is made one is out of it at once. Nor anybody who was put together, nor the player.
    #[test]
    fn never_a_child() {
        let (mut st, q, v) = some(3, |p, c| !p.adult(c) && p.age(c) > 5.0);
        for id in &v { assert!(st.onto_the_stand(&q, *id).is_err() && st.soc.p(*id).fast.is_none()) }
        assert!(st.onto_the_stand(&q, PLAYER).is_err());
        let (mut st, q, v) = some(1, grown);
        assert!(st.onto_the_stand(&q, v[0]).is_ok());
        st.set_age(v[0], 12.0);
        assert!(st.soc.p(v[0]).fast.is_none() && st.get(v[0]).is_some_and(|a| a.bound == Bound::Free));
        for _ in 0..40 { st.tick(0.05) }
        assert!(st.soc.stand(q.id).is_some_and(|s| s.who == 0) && st.onto_the_stand(&q, v[0]).is_err());
        let made = st.soc.people.iter().find(|p| p.made() && p.alive()).map(|p| p.id);
        if let Some(m) = made { assert!(st.soc.may_be_held(m).is_err()) }
    }
    /// Out of a capsule and straight up there; and nobody loses an hour of their life by not being looked at.
    #[test]
    fn out_of_the_capsule_and_off_the_stage() {
        let (mut st, q, v) = some(1, grown);
        let id = v[0];
        assert!(st.draw_in(id));
        assert_eq!(st.out_onto_the_stand(0, &q), Ok(id));
        assert!(st.canister.is_empty() && st.soc.p(id).fast == Some(By::Stand(q.id)));
        for _ in 0..40 { st.tick(0.05) }
        let need = st.soc.p(id).need;
        st.dismiss(id);
        assert!(st.get(id).is_none());
        let to = st.soc.clock.t + 9.0 * 60.0;
        st.soc.advance(to);
        let p = st.soc.p(id);
        assert!(p.fast == Some(By::Stand(q.id)) && st.soc.errands[id as usize].as_ref().is_some_and(|e| e.goal == super::super::mind::Goal::Captive), "somebody has been living their life for them");
        assert_eq!((p.need.food, p.need.water, p.need.sleep), (need.food, need.water, need.sleep));
        let w = st.soc.whereabouts(id);
        assert!((w[0] - q.pos[0]).abs() < 0.1 && (w[2] - q.pos[2]).abs() < 0.1, "{w:?}");
        st.embody(id);
        assert!(st.get(id).is_some_and(|a| a.bound == Bound::Fast && a.stance == Stance::Held));
        // and back into a capsule out of it
        assert!(st.draw_in(id) && st.soc.p(id).fast.is_none() && st.soc.stand(q.id).is_some_and(|s| s.who == 0));
    }
    /// Take the thing away from under somebody, and they come down.
    #[test]
    fn whoever_carries_it_off_lets_them_down() {
        let (mut st, q, v) = some(1, grown);
        assert!(st.onto_the_stand(&q, v[0]).is_ok());
        for _ in 0..30 { st.tick(0.05) }
        assert!(st.lift_prop(q.id, 0, 0).is_some());
        for _ in 0..80 { st.tick(0.05) }
        assert!(st.soc.p(v[0]).fast.is_none() && st.soc.stands.is_empty() && st.get(v[0]).is_some_and(|a| a.bound == Bound::Free && a.pos.y < 64.3));
    }
    /// What is turned is felt: harder is held against one, and easier is a little to one's credit.
    #[test]
    fn they_feel_the_dial() {
        let (mut st, q, v) = some(1, grown);
        let id = v[0];
        st.onto_the_stand(&q, id).expect("up");
        for _ in 0..90 { st.tick(0.05) }
        let like = |st: &Stage| st.soc.p(id).tie(PLAYER).expect("they know who that was").like;
        let was = like(&st);
        st.turns_the_dial(&q, "arms", 165.0, PLAYER).expect("it turns");
        st.turns_the_dial(&q, "spin", 60.0, PLAYER).expect("it turns");
        let worse = like(&st);
        assert!(worse < was - 0.02, "{was} {worse}");
        assert!(st.soc.stand(q.id).is_some_and(|s| s.set.strain().0 > 0.7 && s.set.comfort() == "Cruel"));
        st.turns_the_dial(&q, "arms", 40.0, PLAYER).expect("it turns");
        st.turns_the_dial(&q, "spin", 0.0, PLAYER).expect("it turns");
        assert!(like(&st) > worse);
        assert!(st.turns_the_dial(&q, "legs", 1.0, PLAYER).is_err() && st.turns_the_dial(&q, "arms", f32::NAN, PLAYER).is_err());
        assert_eq!(Setting::default().comfort(), "Comfortable");
    }
    /// Every dial on the page is one there is, goes from one end to the other, and stops there.
    #[test]
    fn every_dial_turns() {
        let mut s = Setting::default();
        for d in DIALS {
            assert!(d.lo < d.hi && d.step > 0.0 && s.get(d.id).is_some_and(|v| v >= d.lo && v <= d.hi), "{}", d.id);
            for (v, is) in [(d.lo - 99.0, d.lo), (d.hi + 99.0, d.hi)] { assert!(s.set(d.id, v) && (s.get(d.id).expect("there") - is).abs() < 1e-4, "{}", d.id) }
        }
        let mut r = Rng::new(4);
        for _ in 0..200 {
            let s = Setting::by_chance(&mut r);
            for d in DIALS { assert!(s.get(d.id).is_some_and(|v| v >= d.lo && v <= d.hi), "{} is {:?}", d.id, s.get(d.id)) }
            assert!(s.strain().0 < 0.75, "{s:?}");
        }
    }
    /// Everybody has one to begin with.
    #[test]
    fn one_is_in_the_bag() {
        let mut st = room();
        st.gifts = 0;
        st.welcome();
        let it = goods(p::DISPLAY_STAND);
        assert!(st.soc.p(PLAYER).bag.slots[..BELT].iter().flatten().any(|s| s.id == it), "not on the belt");
        assert_eq!(st.soc.p(PLAYER).bag.count(it), 1);
    }
}
