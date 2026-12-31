//! What one has on, and what it does to one.
//!
//! Everybody knows what they are wearing: what it is for, what has become of it, whether it is any use against the
//! cold. They know what the place they are in asks for, and who is looking. The difference is weighed, in a small network
//! that each people keeps for itself (`mores`), or by the language model where there is one, and comes out as nine
//! numbers: so much shame, cold and pride, and so much wish to cover oneself, hide, hurry, ask somebody, go home, or not to
//! care (`Sits`). Whatever they then do they do because of those numbers, and so does whoever sees them.
//!
//! Children have no part in any of this. They are dressed, they stay dressed, and nobody can change it: `change`,
//! `take_coat` and every reaction ask for somebody grown on both sides.

use super::estate::Place;
use super::live::*;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::Society;
use super::space;
use super::stage::*;
use super::talk::Topic;
use super::tidings::Tone;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::body::wardrobe::{self, Garment, Slot};
use crate::civ::arch::{self, Cat, *};
use crate::civ::style::*;
use crate::nn::Mlp;
use crate::rng::{hash01, Rng};
use crate::world::chunk::Reader;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What a set of clothes is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Garb {
    #[default]
    Day,
    Work,
    Uniform,
    Best,
    Night,
    Bath,
    Mourning,
    Rags,
    /// nothing over what goes underneath
    Under,
}

/// What a place asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asks {
    #[default]
    Street,
    /// one's own four walls
    Home,
    Bed,
    Bath,
    Work,
    Temple,
    /// a good house: a restaurant, a theatre
    Table,
    Feast,
    Mourning,
}

/// How somebody is dressed, as they know it themselves and as anybody can see.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worn {
    pub garb: Garb,
    /// how far from fit to be seen in the street, 0..1
    pub undress: f32,
    pub torn: f32,
    pub blood: f32,
    pub wet: f32,
    pub filth: f32,
    pub warm: f32,
    pub formal: f32,
    /// in a uniform they have no right to
    pub posing: bool,
}
impl Worn {
    /// How much of a mess, 0..1.
    pub fn mess(&self) -> f32 {
        (self.torn * 0.6 + self.blood * 0.8 + self.filth * 0.7 + self.wet * 0.25).min(1.0)
    }
}

const SHAME: usize = 0;
/// Nine numbers, 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sits {
    pub shame: f32,
    pub cold: f32,
    pub pride: f32,
    pub cover: f32,
    pub hide: f32,
    pub hurry: f32,
    pub ask: f32,
    pub home: f32,
    pub brazen: f32,
}
pub const SITS: usize = 9;
impl Sits {
    pub const NAMES: [&'static str; SITS] = ["shame", "cold", "pride", "cover", "hide", "hurry", "ask", "home", "brazen"];
    pub fn of(v: &[f32]) -> Sits {
        let k = |i: usize| v.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
        Sits { shame: k(0), cold: k(1), pride: k(2), cover: k(3), hide: k(4), hurry: k(5), ask: k(6), home: k(7), brazen: k(8) }
    }
    pub fn list(&self) -> [f32; SITS] {
        [self.shame, self.cold, self.pride, self.cover, self.hide, self.hurry, self.ask, self.home, self.brazen]
    }
}

/// What somebody in sight makes of what they have on.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dress {
    pub worn: Worn,
    pub asks: Asks,
    pub sits: Sits,
    /// how many can see them
    pub eyes: u8,
    /// when they next look down at themselves
    pub t: f32,
    /// what their arms are doing about it
    pub arms: Act,
    /// when they may next do something about it
    pub seek: f32,
    /// what a language model thinks of it, and until when
    pub told: Option<(Sits, f32)>,
}

// ------------------------------------------------------------------ what it is

const NIGHT: &[&str] = &["nightshirt", "nightgown"];
const BATH: &[&str] = &["towelwrap"];
const TRADE: &[&str] = &["chefcoat", "apronshirt", "overalls", "scrubs", "labcoat", "maiddress", "firecoat"];
/// What the watch wears, of all nine peoples: whoever has one of these on is taken for one of them.
const WATCH: &[&str] = &["uniform", "wardencoat", "shellcoat", "towntabard", "watchhaori", "gatecoat", "harbourcoat", "corselet"];
/// What is exchanged when one changes. What is worn beneath is nobody's business, and stays.
const OUTER: [Slot; 7] = [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket, Slot::Hat, Slot::FeetOuter, Slot::Hands, Slot::Waist];
/// What anybody else could ever take off somebody.
const COATS: [Slot; 5] = [Slot::Jacket, Slot::Hat, Slot::Neck, Slot::Hands, Slot::Back];

/// Look at somebody.
pub fn worn(p: &Person) -> Worn {
    let on = |s: Slot| p.wear.get(s);
    let is = |s: Slot, v: &[&str]| on(s).is_some_and(|g| v.contains(&g.def().id));
    let seen: Vec<&Garment> = [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket, Slot::FeetOuter].into_iter().filter_map(on).collect();
    let n = seen.len().max(1) as f32;
    let mean = |f: &dyn Fn(&Garment) -> f32| seen.iter().map(|g| f(g)).sum::<f32>() / n;
    let torn = mean(&|g| (g.quality as f32 - 3.0).max(0.0) * 0.5);
    let mut w = Worn {
        garb: Garb::Day,
        undress: 0.0,
        torn,
        blood: seen.iter().map(|g| g.blood).fold(0.0, f32::max),
        wet: p.soaked,
        filth: ((0.35 - p.need.wash) / 0.35).clamp(0.0, 1.0),
        warm: p.wear.warmth(),
        formal: mean(&|g| g.def().formal),
        posing: false,
    };
    if p.guise.is_some() {
        // (a picture of somebody, all of a piece)
        return w;
    }
    // a coat hides most things
    let coat = on(Slot::Jacket).map_or(1.0, |g| if g.def().cut.skirt > 8.0 || g.def().id == "cloak" { 0.42 } else { 0.75 });
    let bare = p.bare().min(1.0);
    (w.garb, w.undress) = if bare >= 0.95 {
        (Garb::Under, coat)
    } else if is(Slot::OuterTop, BATH) {
        (Garb::Bath, 0.9 * coat)
    } else if is(Slot::OuterTop, NIGHT) {
        (Garb::Night, 0.72 * coat)
    } else if bare >= 0.45 {
        (Garb::Rags, 0.6 * coat)
    } else if on(Slot::Jacket).is_some_and(|g| g.def().id == "mourningcoat") {
        (Garb::Mourning, 0.0)
    } else if is(Slot::OuterTop, WATCH) {
        (Garb::Uniform, 0.0)
    } else if torn > 0.62 {
        (Garb::Rags, 0.12)
    } else if w.formal > 0.70 && torn < 0.1 {
        (Garb::Best, 0.0)
    } else if is(Slot::OuterTop, TRADE) || is(Slot::OuterBottom, TRADE) || is(Slot::Jacket, TRADE) {
        (Garb::Work, 0.0)
    } else {
        (Garb::Day, 0.0)
    };
    // (whoever has left the watch goes home in it once more, and hands it in)
    let theirs = p.garb == Garb::Work && p.suited.is_some_and(|r| r.law());
    // (whoever puts out fires was given the constable's tunic before there was a coat for that, and in old worlds some have it yet)
    w.posing = w.garb == Garb::Uniform && !p.role.law() && !matches!(p.role, Role::Soldier | Role::Gladiator | Role::Actor | Role::Ruler | Role::Firefighter) && !theirs;
    w
}
/// In the words of whoever tells it afterwards.
pub fn in_words(w: &Worn) -> &'static str {
    match w.garb {
        Garb::Under => "their underclothes",
        Garb::Bath => "nothing but a towel",
        Garb::Night => "a nightshirt",
        _ if w.posing => "a uniform they have no right to",
        _ if w.blood > 0.4 => "clothes stiff with blood",
        Garb::Rags => "rags",
        _ if w.filth > 0.6 => "a state one could smell across the street",
        _ if w.wet > 0.6 => "clothes one could have wrung out",
        Garb::Best => "their finest, for no reason anybody could see",
        Garb::Mourning => "black",
        _ => "what they always have on",
    }
}
/// How proper people are, where that is a matter of the people one belongs to.
pub fn strict(culture: u8) -> f32 {
    match culture { GRAU => 0.75, YUKI => 0.65, CROWN => 0.55, HEARTH => 0.40, OSSU => 0.45, DEEP => 0.20, SALT => 0.05, METRO => 0.10, KURO => 0.0, _ => 0.3 }
}

// ------------------------------------------------------------ what one makes of it

/// Everything there is to weigh.
#[derive(Clone, Copy, Debug, Default)]
pub struct Case {
    pub undress: f32,
    pub torn: f32,
    pub blood: f32,
    pub wet: f32,
    pub filth: f32,
    /// how much too thin for the weather
    pub thin: f32,
    /// too plain for the place, and too grand for it
    pub under: f32,
    pub over: f32,
    pub posing: f32,
    /// just as it should be, where that means something
    pub right: f32,
    /// how many eyes, and whether any of them matter
    pub eyes: f32,
    pub dear: f32,
    /// what sort of street it is
    pub good: f32,
    pub extra: f32,
    pub neuro: f32,
    pub agree: f32,
    pub strict: f32,
    pub drunk: f32,
    /// in fear of one's life
    pub danger: f32,
}
pub const CASE: usize = 19;
impl Case {
    fn list(&self) -> [f32; CASE] {
        [self.undress, self.torn, self.blood, self.wet, self.filth, self.thin, self.under, self.over, self.posing, self.right, self.eyes, self.dear, self.good, self.extra, self.neuro, self.agree, self.strict, self.drunk, self.danger]
    }
}

/// How one is brought up to see it: what the networks begin with.
fn raised(c: &Case) -> [f32; SITS] {
    let s = |x: f32| x.clamp(0.0, 1.0);
    let mess = c.torn * 0.35 + c.blood * 0.30 + c.filth * 0.45 + c.wet * 0.12;
    let looked = 0.30 + 0.70 * c.eyes + 0.18 * c.dear;
    let skin = 0.78 + 0.22 * c.neuro - 0.16 * c.extra + 0.34 * c.strict - 0.45 * c.drunk;
    let shame = s((c.undress * 1.15 + mess * (0.45 + 0.75 * c.good) + c.under * 0.55 + c.over * 0.18 + c.posing * 0.15) * looked * skin.max(0.12)) * (1.0 - 0.7 * c.danger);
    let cold = s(c.thin * 0.95 + c.wet * c.thin * 0.5 + c.wet * 0.12);
    let pride = s(c.right * (0.35 + 0.45 * c.eyes + 0.15 * c.extra) + c.over * 0.25 * (1.0 + c.extra) * 0.5 - shame * 0.6);
    let brazen = s(c.undress * (0.35 * c.extra + 0.75 * c.drunk - 0.45 * c.strict + 0.05) + (c.posing + c.over) * 0.2 * (1.0 + c.extra) * 0.5);
    let cover = s(c.undress * (0.55 + 0.75 * shame) - brazen * 0.5 + cold * 0.55 + c.torn * shame * 0.4);
    let hide = s(shame * 1.15 - 0.30 + c.undress * c.eyes * 0.25 - brazen * 0.6);
    let hurry = s(shame * 0.75 + cold * 0.45 - brazen * 0.4);
    let ask = s(c.undress * 0.55 + c.thin * 0.45 + 0.15 * c.extra + 0.10 * c.agree - 0.20 * c.neuro - 0.1);
    let home = s(c.undress * 0.95 + mess * 0.55 * (0.4 + c.good) + c.under * 0.45 + cold * 0.35 + c.posing * 0.2 - brazen * 0.45);
    [shame, cold, pride, cover, hide, hurry, ask, home, brazen]
}

/// The mind each people begins with about clothes. Taught once, and the same for everybody; what they learn from one
/// another afterwards is their own.
pub fn mores() -> Mlp {
    static N: std::sync::OnceLock<Mlp> = std::sync::OnceLock::new();
    N.get_or_init(|| {
        let mut n = Mlp::new(&[CASE, 20, 14, SITS], 0xC107E5);
        let mut r = Rng::new(0xC107E5);
        const ROUNDS: usize = 26_000;
        for k in 0..ROUNDS {
            let c = chance(&mut r);
            n.lean(&c.list(), &raised(&c), 0.045 * (1.0 - k as f32 / ROUNDS as f32) + 0.004);
        }
        n.seen = 0;
        n
    })
    .clone()
}
/// Any case at all, the common ones oftener than not.
fn chance(r: &mut Rng) -> Case {
    let some = |r: &mut Rng, p: f32| if r.chance(p) { r.f32() } else { 0.0 };
    Case {
        undress: if r.chance(0.5) { r.range(0.2, 1.0) } else { 0.0 },
        torn: some(r, 0.4), blood: some(r, 0.2), wet: some(r, 0.3), filth: some(r, 0.4), thin: some(r, 0.4), under: some(r, 0.35), over: some(r, 0.2),
        posing: r.chance(0.1) as u8 as f32, right: r.chance(0.25) as u8 as f32, eyes: r.f32() * r.f32().sqrt(), dear: r.chance(0.25) as u8 as f32, good: r.f32(),
        extra: r.range(-1.0, 1.0), neuro: r.range(-1.0, 1.0), agree: r.range(-1.0, 1.0), strict: r.range(0.0, 0.9), drunk: some(r, 0.25), danger: some(r, 0.1),
    }
}

impl Society {
    /// Would it go on them, and is it for somebody like them? (Whoever was made has a body that was made for some things and not for others.)
    pub fn may_wear(&self, id: Id, g: &Garment) -> bool {
        let q = self.p(id);
        (q.adult(&self.clock) || g.def().for_minors()) && q.droid.as_deref().is_none_or(|d| crate::droid::form::goes_on(&crate::droid::form::Figure::of(d, crate::droid::code::Cast::plain(), 1.0), g.slot()))
    }
    /// What the spot somebody is on asks of them.
    pub fn asks(&self, id: Id, at: Vec3) -> Asks {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let e = self.errands.get(id as usize).and_then(|e| e.as_ref());
        let Some(l) = self.land.lot_at(x, z) else {
            let kept = self.land.town_at(x, z).is_some_and(|t| self.feast(t.place).is_some_and(|f| f.mood != super::nights::Mood_::Remember));
            return if kept && e.is_some_and(|e| e.goal == Goal::Revel) { Asks::Feast } else { Asks::Street };
        };
        let q = self.p(id);
        let a = self.drawn(l);
        if q.home.is_some_and(|h| (h.town, h.lot) == l) && !(q.post.is_some_and(|p| (p.town, p.lot) == l) && e.is_some_and(|e| e.goal == Goal::Work)) {
            return Asks::Home;
        }
        let tier = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier;
        match arch::kin(a) {
            BATHHOUSE => Asks::Bath,
            GRAVEYARD => Asks::Mourning,
            RESTAURANT | THEATRE | CASINO | HOTEL | JEWELLER | EMBASSY if tier >= 3 => Asks::Table,
            _ if e.is_some_and(|e| e.goal == Goal::Sleep && e.lot == Some(l)) => Asks::Bed,
            _ if ARCHES[a as usize].cat == Cat::Faith => Asks::Temple,
            _ if e.is_some_and(|e| e.goal == Goal::Work && e.lot == Some(l)) => Asks::Work,
            _ => Asks::Street,
        }
    }
    /// Lay it all out: the clothes, the place, the company, and who one is.
    pub fn case(&self, id: Id, w: &Worn, asks: Asks, at: Vec3, eyes: usize, dear: bool, roofed: bool) -> Case {
        let q = self.p(id);
        let t = q.pheno.as_ref().map(|p| p.temper.clone()).unwrap_or_default();
        let tier = self.land.towns.iter().find(|t| { let (x, z) = (at.x as i32, at.z as i32); t.ix(x, z).is_some() }).map_or(1.0, |t| t.tier_of(at.x as i32, at.z as i32));
        let good = (tier / 4.0).clamp(0.0, 1.0);
        // what is asked for, from nothing at all to a tie
        let want = match asks { Asks::Home | Asks::Bed | Asks::Bath => 0.0, Asks::Street => 0.12 * good, Asks::Work => 0.10, Asks::Temple => 0.32, Asks::Feast => 0.36, Asks::Table => 0.46, Asks::Mourning => 0.38 };
        let private = match asks { Asks::Bed | Asks::Bath => 0.0, Asks::Home => if eyes == 0 { 0.0 } else { 0.25 }, _ => 1.0 };
        let fit = matches!((asks, w.garb), (Asks::Mourning, Garb::Mourning) | (Asks::Feast | Asks::Table | Asks::Temple, Garb::Best) | (Asks::Work, Garb::Work | Garb::Uniform));
        let need = 0.55 + 2.0 * self.cold;
        Case {
            undress: w.undress * private,
            torn: w.torn * private.max(0.3),
            blood: w.blood,
            wet: w.wet,
            filth: w.filth,
            thin: if roofed { 0.0 } else { ((need - w.warm * (1.0 - 0.45 * w.wet)) / 1.3).clamp(0.0, 1.0) },
            under: if fit { 0.0 } else { ((want - w.formal - 0.06) * 2.6).clamp(0.0, 1.0) },
            over: if matches!(asks, Asks::Street | Asks::Work) { ((w.formal - 0.72 - 0.25 * good) * 2.2).clamp(0.0, 1.0) } else { 0.0 },
            posing: (w.posing && asks != Asks::Home) as u8 as f32,
            right: if fit && w.mess() < 0.2 { 1.0 } else { 0.0 },
            eyes: eyes as f32 / (eyes as f32 + 2.5),
            dear: dear as u8 as f32,
            good,
            extra: t.extra,
            neuro: t.neuro,
            agree: t.agree,
            strict: (strict(q.culture) + 0.2 * q.has_tag("proper") as u8 as f32 - 0.2 * q.has_tag("careless") as u8 as f32).clamp(0.0, 1.0),
            drunk: q.body.drunk,
            danger: q.mood.fear.max(0.0),
        }
    }
    fn mores_of(&mut self, culture: u8) -> &mut Mlp {
        if self.mores.first().is_none_or(|n| n.size.first() != Some(&CASE) || n.size.last() != Some(&SITS)) {
            self.mores = vec![mores(); 10];
        }
        let n = self.mores.len();
        &mut self.mores[(culture as usize).min(n - 1)]
    }
    /// Weigh it.
    pub fn weigh_dress(&mut self, id: Id, c: &Case) -> Sits {
        let k = self.p(id).culture;
        let v = self.mores_of(k).layers(&c.list()).pop().unwrap_or_default();
        Sits::of(&v)
    }
    /// What came of it teaches a people what is done and what is not: each laugh in the street makes the next one blush
    /// sooner, and each shrug later.
    pub fn learn_dress(&mut self, culture: u8, c: &Case, by: f32) {
        let n = self.mores_of(culture);
        let mut v = n.layers(&c.list()).pop().unwrap_or_default();
        v[SHAME] = (v[SHAME] + by).clamp(0.0, 1.0);
        n.lean(&c.list(), &v, 0.02);
    }

    /// What one puts on for an errand. Nothing, if what one has on will do.
    pub fn garb_for(&self, id: Id, e: &Errand) -> Garb {
        let q = self.p(id);
        let own = |k: i64| hash01(id as u64 ^ 0xD4E5, &[k, (self.clock.t / crate::time::DAY) as i64]);
        let arch = e.lot.map(|l| (arch::kin(self.arch(l)), self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier));
        match e.goal {
            Goal::Sleep if e.lot.is_some() => Garb::Night,
            Goal::Wash if arch.is_some_and(|a| a.0 == BATHHOUSE) => Garb::Bath,
            Goal::Work | Goal::Guard if !q.closet.is_empty() || q.trunk.iter().any(|t| t.0 == Garb::Work) || super::folk::has_work_clothes(q) => Garb::Work,
            Goal::Revel => match self.feast(q.town).map(|f| f.mood) { Some(super::nights::Mood_::Remember) => Garb::Mourning, Some(_) if q.class() > 0 => Garb::Best, _ => Garb::Day },
            Goal::Mourn if q.mood.grief > 0.2 || own(1) < 0.4 => Garb::Mourning,
            Goal::Worship if self.clock.weekday() == super::hours::rest_day(q.culture) as usize && q.class() > 0 => Garb::Best,
            Goal::Court | Goal::Eat | Goal::Fun if q.class() > 1 && arch.is_some_and(|a| matches!(a.0, RESTAURANT | THEATRE | HOTEL | CASINO) && a.1 >= 3) => Garb::Best,
            // (one does not go home from the forge to change for the baker's)
            _ if q.garb == Garb::Work && q.home.is_none_or(|h| { let l = (h.town, h.lot); let e = self.entry(l); (e[0] - q.at[0]).hypot(e[2] - q.at[2]) > 14.0 }) => Garb::Work,
            _ => Garb::Day,
        }
    }

    /// Put on what one has for an occasion, and hang up what one had on. False if there is nothing to be changed, or it is
    /// not for them to change it: children, the player, and whoever is shut in somewhere.
    pub fn change(&mut self, id: Id, to: Garb) -> bool {
        let clock = self.clock;
        let q = self.p(id);
        if id <= PLAYER || q.made() || q.bare_faced() || !q.adult(&clock) || !q.alive() || q.guise.is_some() || q.role == Role::Stock || q.plight.as_ref().is_some_and(|p| p.sure > 0.4) || q.follows == PLAYER {
            return false;
        }
        let whole = q.wear.items.iter().any(|g| g.slot() == Slot::OuterTop) && q.wear.exposure() < 0.45;
        // new work, new clothes for it; what belonged to the old one is handed in. The same where nothing is left of them, and in a world put
        // away before it was noted what work they were made for: nobody can say any more
        let refit = to == Garb::Work && (q.suited != Some(q.role) || q.closet.is_empty() && !q.trunk.iter().any(|t| t.0 == Garb::Work));
        if q.garb == to && whole && !refit {
            return false;
        }
        if refit {
            let shed = q.garb == Garb::Work && self.change(id, Garb::Day);
            let of = self.land.towns[self.p(id).town as usize].culture;
            let mut r = Rng::new(self.p(id).genome.dev ^ (self.p(id).role as u64) << 7).fork("work");
            let v = super::folk::work_clothes(self.p(id), of, self.cold, &mut r);
            let q = self.p_mut(id);
            q.trunk.retain(|t| t.0 != Garb::Work);
            (q.closet, q.suited) = (v, Some(q.role));
            if q.closet.is_empty() {
                // (there are no clothes for it: one goes in what one wears by day, and not in what one got up in)
                return self.change(id, Garb::Day) || shed;
            }
        }
        let had = self.p(id).garb;
        // ---- off with whatever is not of the day, back into the wardrobe
        let mut set = match self.p(id).trunk.iter().position(|t| t.0 == to) {
            Some(k) if to != Garb::Day => self.p_mut(id).trunk.remove(k).1,
            _ if to == Garb::Work => std::mem::take(&mut self.p_mut(id).closet),
            _ => vec![],
        };
        if to != Garb::Day && set.is_empty() {
            set = self.make_up(id, to);
            if set.is_empty() {
                return false;
            }
        }
        let q = self.p_mut(id);
        if had != Garb::Day {
            let out = |q: &mut Person, g: Garb| q.trunk.iter().position(|t| t.0 == g).map(|k| q.trunk.remove(k).1).unwrap_or_default();
            let (day, list) = (out(q, Garb::Day), out(q, had));
            let off: Vec<Garment> = OUTER.iter().filter_map(|s| q.wear.take(*s)).collect();
            // (what is not on the list was kept on from the day)
            let (away, keep): (Vec<Garment>, Vec<Garment>) = off.into_iter().partition(|g| list.iter().any(|l| (l.def, l.seed) == (g.def, g.seed)));
            for g in keep.into_iter().chain(day) {
                q.wear.put(g);
            }
            if !away.is_empty() {
                q.trunk.push((had, away));
            }
        }
        // ---- somebody took it: there is always something at the bottom of the trunk
        if to == Garb::Day && q.wear.exposure() > 0.45 {
            let need: Vec<Slot> = [Slot::OuterTop, Slot::OuterBottom, Slot::FeetOuter].into_iter().filter(|s| q.wear.get(*s).is_none()).collect();
            let tag = super::folk::CULTURE_TAG[q.culture as usize % super::folk::CULTURE_TAG.len()];
            let mut r = Rng::new(q.genome.dev ^ clock.t as u64);
            let old = if q.elder { wardrobe::elder(q.male, true, &q.family, 0.0, 0.0, &mut r) } else { wardrobe::dress(q.male, true, &[(tag, 1.0), ("poor", 0.8)], 0.12, 0.2, 0.4, &mut r) };
            for mut g in old.items.into_iter().filter(|g| need.contains(&g.slot())) {
                g.quality = g.quality.max(3);
                q.wear.put(g);
            }
        }
        // ---- and on with the other
        if to != Garb::Day {
            let bed = matches!(to, Garb::Night | Garb::Bath);
            let dress = set.iter().any(|g| g.slot() == Slot::OuterTop && g.def().cut.skirt > 6.0);
            // (over a coat that goes with the work nobody wears a jacket of their own: it would not be seen what they are)
            let coat = to == Garb::Work && set.iter().any(|g| g.slot() == Slot::OuterTop && g.def().private());
            let mut hung = vec![];
            for s in OUTER {
                if set.iter().any(|g| g.slot() == s) || bed || dress && s == Slot::OuterBottom || coat && s == Slot::Jacket {
                    hung.extend(q.wear.take(s));
                }
            }
            // (a list of what belongs together stays behind)
            q.trunk.retain(|t| t.0 != Garb::Day && t.0 != to);
            q.trunk.extend([(Garb::Day, hung), (to, set.clone())]);
            for g in set {
                q.wear.put(g);
            }
        }
        q.garb = to;
        // (their own doing)
        q.dressed = 0;
        true
    }
    /// What they have for an occasion, the first time they need it.
    fn make_up(&self, id: Id, g: Garb) -> Vec<Garment> {
        let q = self.p(id);
        let mut r = Rng::new(q.genome.dev).fork(match g { Garb::Night => "night", Garb::Bath => "bath", Garb::Best => "best", _ => "black" });
        let class = q.class() as f32;
        let worn = |r: &mut Rng| (3.6 - 0.6 * class + r.range(-0.6, 0.6)).round().clamp(1.0, 4.0) as u8;
        let one = |id: &str, r: &mut Rng| { let w = worn(r); wardrobe::def(id).map(|d| Garment::make(d, w, r)).into_iter().collect::<Vec<_>>() };
        match g {
            Garb::Night => one(if !q.male && r.chance(0.65) { "nightgown" } else { "nightshirt" }, &mut r),
            Garb::Bath => one("towelwrap", &mut r),
            Garb::Mourning => one("mourningcoat", &mut r),
            Garb::Best => {
                let w = [0.2, 0.45, 0.62, 0.85, 1.0][q.class() as usize % 5];
                let tag = super::folk::CULTURE_TAG[q.culture as usize % super::folk::CULTURE_TAG.len()];
                let o = if q.elder { wardrobe::elder(q.male, true, &q.family, 0.85, 0.2 + self.cold * 0.4, &mut r) } else { wardrobe::dress(q.male, true, &[(tag, 1.0), ("rich", 0.6), ("noble", 0.2 * w)], w, 0.86, 0.25 + self.cold * 0.4, &mut r) };
                o.items.into_iter().filter(|g| matches!(g.slot(), Slot::OuterTop | Slot::OuterBottom | Slot::FeetOuter | Slot::Jacket)).map(|mut g| { g.quality = g.quality.min(2); g }).collect()
            }
            _ => vec![],
        }
    }
    /// Take somebody's coat, hat, scarf, gloves or bag from them: whatever is outermost, and never more than that. From
    /// nobody who is not grown, and from nobody who could object.
    pub fn take_coat(&mut self, from: Id) -> Option<Garment> {
        let clock = self.clock;
        let q = self.p_mut(from);
        if !q.adult(&clock) {
            return None;
        }
        let s = COATS.into_iter().find(|s| q.wear.get(*s).is_some())?;
        let g = q.wear.take(s);
        q.dressed = 0;
        g
    }

    /// Would whoever keeps a good house let them in as they are? What is said at the door, if not.
    pub fn turned_away(&self, id: Id, l: Place) -> Option<&'static str> {
        let lot = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
        let k = arch::kin(self.arch(l));
        let q = self.p(id);
        if !q.adult(&self.clock) || self.lots.get(&l).is_some_and(|f| f.owner == id || f.staff.contains(&id)) {
            return None;
        }
        let w = worn(q);
        let fussy = matches!(k, RESTAURANT | THEATRE | CASINO | HOTEL | JEWELLER | BANK | EMBASSY | TEAHOUSE | DEPARTMENT | TAILOR) as u8 as f32 * lot.order.tier as f32 / 4.0;
        if w.undress > 0.55 && !matches!(k, BATHHOUSE | TAILOR | CLINIC | HOSPITAL | WATCH_HOUSE) && ARCHES[self.arch(l) as usize].cat != Cat::Home {
            Some("Not like that. Put something on, for pity's sake, and then we'll see.")
        } else if fussy > 0.5 && w.mess() > 1.05 - fussy * 0.75 {
            Some("I'm afraid we can't serve you in that state. The baths are open.")
        } else if fussy > 0.7 && w.garb == Garb::Rags {
            Some("The kitchen door is round the back, if it's scraps you're after.")
        } else {
            None
        }
    }
    /// What the language model is told: what somebody has on, what is asked for, and how it sits.
    pub fn dress_words(&self, id: Id) -> String {
        let q = self.p(id);
        let w = worn(q);
        let list = [Slot::OuterTop, Slot::OuterBottom, Slot::Jacket, Slot::Hat, Slot::FeetOuter].into_iter().filter_map(|s| q.wear.get(s)).map(|g| g.label()).collect::<Vec<_>>().join(", ");
        let at = Vec3::from(q.at);
        let place = match self.asks(id, at) {
            Asks::Street => "the street, where one is expected to be dressed", Asks::Home => "your own home", Asks::Bed => "a bed", Asks::Bath => "the baths, where a towel will do", Asks::Work => "your work",
            Asks::Temple => "a holy place, where one dresses decently", Asks::Table => "a good house, where one dresses well", Asks::Feast => "a feast, where one wears one's best", Asks::Mourning => "a place of mourning, where one wears black",
        };
        let mut o = format!("You have on: {}. You are in {place}.", if list.is_empty() { "only what goes underneath".into() } else { list });
        if w.undress > 0.4 {
            o += &format!(" You are out in {}, and you know it.", in_words(&w));
        } else if w.mess() > 0.4 || w.posing {
            o += &format!(" You are in {}.", in_words(&w));
        }
        o
    }
}

// ------------------------------------------------------------- where it can be seen

impl Stage {
    /// Who is looking at a spot: how many, and does it matter to one what any of them thinks?
    fn eyes_on(&self, id: Id, at: Vec3) -> (usize, bool) {
        let (mut n, mut dear) = (0, false);
        let house = self.soc.p(id).home;
        for s in self.near(at, 15.0) {
            // (nobody counts the one on the shelf. The one on the shelf counts them)
            if s.id == id || s.head || !matches!(s.kind, Being::Person | Being::You) || s.down || matches!(s.stance, Stance::Lie | Stance::Side) {
                continue;
            }
            // (they look where they are going)
            let d = at - s.pos;
            if d.length() > 3.0 && dir_of(s.yaw).dot(d.normalize_or_zero()) < 0.1 {
                continue;
            }
            let o = self.soc.p(s.id);
            if house.is_some() && o.home.zip(house).is_some_and(|(a, b)| (a.town, a.lot, a.spot) == (b.town, b.lot, b.spot)) || o.partner == id && o.partner != 0 {
                continue;
            }
            n += 1;
            dear |= self.soc.p(id).tie(s.id).is_some_and(|t| t.like > 0.4 || t.love > 0.3);
        }
        (n, dear)
    }
    /// Look down at oneself, now and then, and draw one's conclusions.
    pub(super) fn mind_dress(&mut self, a: &mut Live) {
        if self.time < a.dress.t {
            return;
        }
        a.dress.t = self.time + 1.0 + (a.id % 7) as f32 * 0.07;
        let roofed = self.roofed(a.pos);
        self.get_wet(a.id, a.touch.water, roofed, 1.2);
        a.dress.worn = worn(self.soc.p(a.id));
        // (whatever happens to a child's clothes, it is no business of theirs or of anybody's)
        // (and whoever has never had anything on does not miss it: `life/nest`)
        if !self.soc.p(a.id).adult(&self.soc.clock) || self.soc.p(a.id).made() || self.soc.p(a.id).bare_faced() {
            a.dress.sits = Sits { cold: a.dress.sits.cold, ..Default::default() };
            a.dress.worn.undress = 0.0;
            return;
        }
        let w = a.dress.worn;
        a.dress.asks = self.soc.asks(a.id, a.pos);
        let ordinary = w.undress < 0.05 && w.mess() < 0.15 && !w.posing && matches!(a.dress.asks, Asks::Street | Asks::Home | Asks::Bed | Asks::Bath | Asks::Work) && w.formal < 0.7;
        let (n, dear) = if ordinary { (0, false) } else { self.eyes_on(a.id, a.pos) };
        a.dress.eyes = n.min(255) as u8;
        let case = self.soc.case(a.id, &w, a.dress.asks, a.pos, n, dear, roofed);
        let to = match a.dress.told {
            Some((s, till)) if self.time < till => s,
            _ => self.soc.weigh_dress(a.id, &case),
        };
        // (one gets used to things, but slowly)
        let mut v = a.dress.sits.list();
        for (x, y) in v.iter_mut().zip(to.list()) {
            *x += (y - *x) * 0.6;
        }
        a.dress.sits = Sits::of(&v);
        let s = a.dress.sits;
        if s.shame > 0.22 {
            // it is felt for as long as it lasts
            let more = (s.shame - a.heat.shame).max(0.0);
            a.feel("shame", more * 0.7);
        }
        if s.pride > 0.3 {
            let more = (s.pride * 0.8 - a.heat.pride).max(0.0);
            a.feel("pride", more * 0.6);
        }
        self.do_about_it(a);
    }
    /// Rain, water, a roof, a coat.
    fn get_wet(&mut self, id: Id, water: f32, roofed: bool, secs: f32) {
        let rain = if roofed { 0.0 } else { self.soc.rain };
        let q = self.soc.p_mut(id);
        let keeps = q.wear.get(Slot::Jacket).map_or(1.0, |g| if matches!(g.def().id, "parka" | "cloak" | "longcoat" | "techcoat" | "leatherjacket") { 0.3 } else { 0.75 });
        if water > 0.35 {
            q.soaked = (q.soaked + secs * 0.6).min(1.0);
        } else if rain > 0.15 {
            q.soaked = (q.soaked + rain * keeps * secs / 70.0).min(1.0);
        } else if q.soaked > 0.0 {
            q.soaked = (q.soaked - secs / if roofed { 110.0 } else { 260.0 }).max(0.0);
        }
    }

    /// Enough is enough: home for some clothes, a friend with a coat, or a doorway until it is quiet.
    fn do_about_it(&mut self, a: &mut Live) {
        let (w, s) = (a.dress.worn, a.dress.sits);
        if self.time < a.dress.seek || !a.react.is_none() || a.bound != Bound::Free || a.ride.is_some() || a.posed || a.dizzy > 0.0 {
            return;
        }
        a.dress.seek = self.time + a.rng.range(2.0, 4.0);
        if a.plan.iter().take(6).any(|q| matches!(q, Step::Dress { .. } | Step::Borrow { .. } | Step::Lie { .. } | Step::Stay(Stay::Bed))) {
            return;
        }
        let bad = w.undress > 0.35 || s.cold > 0.62 || w.mess() > 0.75 && s.home > 0.4;
        if !bad || matches!(a.dress.asks, Asks::Bed | Asks::Bath) || s.home.max(s.hide).max(s.ask) < 0.34 {
            return;
        }
        let me = a.pos;
        let home = self.soc.p(a.id).home.map(|h| (h.town, h.lot));
        let now = self.soc.clock.t;
        let hold = |st: &mut Stage, a: &mut Live, mins: f64| {
            if let Some(e) = &mut st.soc.errands[a.id as usize] {
                e.until = e.until.max(now + mins);
            }
            a.chat = None;
            a.halt();
            a.t = 0.0;
        };
        if a.dress.asks == Asks::Home {
            if w.undress > 0.35 && w.garb != Garb::Night || a.dress.eyes > 0 && w.undress > 0.35 {
                hold(self, a, 6.0);
                a.plan.push_front(Step::Dress { garb: Garb::Day });
            }
            a.dress.seek = self.time + 12.0;
            return;
        }
        // ---- somebody here who would not see one go about like this
        let lender = (s.ask > 0.42).then(|| self.lender(a.id, me, 13.0)).flatten();
        if let Some(who) = lender.filter(|w| !a.gaped.iter().any(|g| g.0 == *w && self.time - g.1 < 60.0 && g.2)) {
            hold(self, a, 8.0);
            a.gaped.push((who, self.time, true));
            for q in [Step::Near { who, gap: 1.3, pace: Pace::Brisk }, Step::Borrow { from: who }].into_iter().rev() {
                a.plan.push_front(q);
            }
            a.dress.seek = self.time + 14.0;
            return;
        }
        let road = home.map(|l| Vec3::from(self.soc.entry(l))).filter(|e| (*e - me).length() < 260.0);
        // ---- too many people: out of their sight first
        if s.hide > 0.62 && a.dress.eyes >= 3 && a.rng.chance(0.7) {
            if let Some(to) = self.corner(a, me).or_else(|| self.hideaway(a, me)) {
                hold(self, a, 12.0);
                let act = if s.cold > 0.5 { Act::HugSelf } else { Act::CoverUp };
                for q in [Step::Go { to, ok: 0.8, pace: Pace::Run }, Step::Do { act, secs: a.rng.range(6.0, 14.0), at: None }].into_iter().rev() {
                    a.plan.push_front(q);
                }
                a.dress.seek = self.time + 20.0;
                return;
            }
        }
        if let Some(e) = road.filter(|_| s.home > 0.34 && !a.plan.iter().take(3).any(|q| matches!(q, Step::Go { pace: Pace::Brisk, ok, .. } if *ok == 1.31))) {
            hold(self, a, 60.0);
            let bed = home.zip(self.soc.p(a.id).home).and_then(|(l, h)| self.soc.spot(l, h.spot)).map(|s| Vec3::from(s.at));
            let pace = if s.hurry > 0.7 { Pace::Run } else { Pace::Brisk };
            a.plan.push_front(Step::Dress { garb: Garb::Day });
            if let Some(b) = bed {
                a.plan.push_front(Step::Go { to: b, ok: 1.6, pace: Pace::Brisk });
            }
            a.plan.push_front(Step::Go { to: e, ok: 1.31, pace });
            a.dress.seek = self.time + 45.0;
        } else if road.is_none() && s.hide > 0.45 {
            if let Some(to) = self.hideaway(a, me) {
                hold(self, a, 20.0);
                a.plan.push_front(Step::Do { act: Act::HugSelf, secs: a.rng.range(10.0, 20.0), at: None });
                a.plan.push_front(Step::Go { to, ok: 0.8, pace: Pace::Brisk });
                a.dress.seek = self.time + 30.0;
            }
        }
    }
    /// Somebody near who likes them, has a coat on, and is the kind that would.
    fn lender(&self, id: Id, at: Vec3, r: f32) -> Option<Id> {
        self.near(at, r)
            .filter(|s| s.id != id && s.kind == Being::Person && !s.down && !matches!(s.stance, Stance::Lie | Stance::Side))
            .filter(|s| self.soc.p(s.id).adult(&self.soc.clock) && self.soc.p(s.id).wear.get(Slot::Jacket).is_some() && self.get(s.id).is_some_and(|l| l.react.is_none() && l.bound == Bound::Free))
            .map(|s| (self.would_lend(s.id, id), s.id))
            .filter(|v| v.0 > 0.0)
            .max_by(|x, y| x.0.total_cmp(&y.0))
            .map(|v| v.1)
    }
    fn would_lend(&self, id: Id, to: Id) -> f32 {
        let q = self.soc.p(id);
        let t = q.pheno.as_ref().map_or((0.0, 0.0), |p| (p.temper.empathy, p.temper.agree));
        let tie = q.tie(to).map_or(0.0, |t| t.like + 0.6 * t.love + 0.3 * t.trust);
        tie * 0.8 + t.0 * 0.35 + t.1 * 0.15 + 0.2 * q.has_tag("kind") as u8 as f32 + 0.15 * q.role.law() as u8 as f32 - 0.12 - 0.35 * self.soc.cold
    }
    /// A coat goes from one pair of shoulders to another.
    pub(super) fn lend_coat(&mut self, from: Id, to: Id) -> bool {
        let clock = self.soc.clock;
        if !self.soc.p(from).adult(&clock) || !self.soc.p(to).adult(&clock) || from <= PLAYER {
            return false;
        }
        let Some(g) = self.soc.p_mut(from).wear.take(Slot::Jacket) else { return false };
        let name = self.soc.p(from).given.clone();
        let what = g.def().name;
        if to == PLAYER {
            if let Some(old) = self.soc.p_mut(to).wear.put(g) {
                self.soc.p_mut(to).bag.add(super::item::Stack::garment(old));
            }
            self.toast(Tone::Gift, format!("{name} puts a {what} round your shoulders."));
        } else {
            self.soc.p_mut(to).wear.put(g);
        }
        let now = clock.t;
        let place = self.soc.p(to).town;
        self.soc.lives_through(to, Memory { when: now, act: Deed::Kind, by: from, to, place, feel: 0.6, sure: 1.0, from: 0, note: format!("a {what}, when I had nothing on my back") });
        let t = self.soc.p_mut(to).tie_mut(from, now);
        (t.like, t.trust) = ((t.like + 0.25).min(1.0), (t.trust + 0.2).min(1.0));
        for i in [from, to] {
            let k = self.soc.p(i).look_key();
            if let Some(l) = self.get_mut(i) {
                l.look_key = k;
                l.dress.t = 0.0;
            }
        }
        self.events.push(Event::Sound { name: "cloth", at: self.shade(to).map_or(self.you.pos, |s| s.pos) + Vec3::Y, loud: 0.4 });
        true
    }

    /// Has somebody a coat, or a hat, or anything else that comes off without more ado, and are they grown?
    pub(super) fn has_coat(&self, id: Id) -> bool {
        let q = self.soc.p(id);
        q.adult(&self.soc.clock) && COATS.iter().any(|s| q.wear.get(*s).is_some())
    }

    /// Ask for a loan of a coat, to somebody's face.
    pub(super) fn beg_coat(&mut self, a: &mut Live, from: Id, dt: f32) -> bool {
        let Some(s) = self.shade(from).copied().filter(|s| (s.pos - a.pos).length() < 4.0) else { return true };
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        if a.t - dt <= 0.0 {
            self.utter(a, from, &Topic::LendMe);
        }
        if a.t < 2.2 {
            return false;
        }
        if a.t - dt < 2.2 {
            let yes = self.would_lend(from, a.id) > 0.0;
            self.mail.push((from, Msg::Say { from: a.id, topic: if yes { Topic::TakeMyCoat } else { Topic::NoCoat }, secs: 0.0 }));
            if yes {
                // (the hand that gives it is lifted while it is given)
                let i = self.at.get(&from).copied();
                if let Some(l) = i.and_then(|i| self.live[i].as_mut()) {
                    l.plan.push_front(Step::Do { act: Act::Serve, secs: 1.6, at: Some(a.pos + Vec3::Y * 1.2) });
                    l.t = 0.0;
                }
            }
        }
        if a.t < 3.6 {
            return false;
        }
        if self.would_lend(from, a.id) > 0.0 && self.lend_coat(from, a.id) {
            a.look_key = self.soc.p(a.id).look_key();
            a.feel("joy", 0.2);
            a.dress.t = 0.0;
        } else {
            a.feel("sadness", 0.15);
        }
        true
    }
    /// Get into something else: a few seconds with one's arms in the air.
    pub(super) fn change_into(&mut self, a: &mut Live, garb: Garb) -> bool {
        if a.act != Act::Preen {
            if self.soc.p(a.id).garb == garb && self.soc.p(a.id).wear.exposure() < 0.45 || !self.soc.p(a.id).adult(&self.soc.clock) {
                return true;
            }
            (a.act, a.tgt) = (Act::Preen, None);
            self.events.push(Event::Sound { name: "cloth", at: a.pos + Vec3::Y, loud: 0.3 });
        }
        if a.t < 2.6 {
            return false;
        }
        a.act = Act::None;
        if self.soc.change(a.id, garb) {
            a.look_key = self.soc.p(a.id).look_key();
            a.dress.t = 0.0;
        }
        true
    }

    /// How it shows in the way one goes about: the arms, the pace, the side of the street.
    pub(super) fn carry_oneself(&mut self, a: &mut Live, want: Vec3) -> Vec3 {
        let s = a.dress.sits;
        // ---- arms, when nothing else is being done with them
        let free = !a.anchored && a.stance == Stance::Stand && a.hold == [0; 2] && a.react.is_none() && a.chat.is_none() && a.bound == Bound::Free;
        let on = a.dress.arms != Act::None && a.act == a.dress.arms;
        if free && (a.act == Act::None || on) {
            let to = if s.cover > 0.36 && a.dress.worn.undress > 0.3 {
                // (what is too short is pulled at, now and then)
                if a.dress.worn.garb == Garb::Night && ((self.time + a.id as f32) * 0.21).fract() < 0.35 { Act::Tug } else { Act::CoverUp }
            } else if s.cold > 0.45 {
                if want.length() < 0.2 && ((self.time + a.id as f32) * 0.13).fract() < 0.4 { Act::Shiver } else { Act::HugSelf }
            } else if s.shame > 0.42 && a.dress.worn.mess() > 0.35 {
                Act::Tug
            } else {
                Act::None
            };
            (a.act, a.dress.arms) = (to, to);
        } else if !on {
            a.dress.arms = Act::None;
        }
        let v = Vec3::new(want.x, 0.0, want.z);
        if v.length_squared() < 0.09 || s.hurry.max(s.hide) < 0.3 {
            return want;
        }
        // ---- eyes on the ground
        if s.shame > 0.4 && a.focus.until < self.time {
            a.focus = Focus { at: a.pos + v.normalize() * 2.2, who: 0, pull: 0.9, until: self.time + 0.8 };
        }
        // ---- fast, and close to the wall
        let mut v = v * (1.0 + 0.42 * s.hurry);
        if s.hide > 0.34 && a.wi < a.way.len() && !self.roofed(a.pos) {
            let side = Vec3::new(-v.z, 0.0, v.x).normalize_or_zero();
            let store = self.store.clone();
            let mut r = Reader::new(&store);
            let from = a.pos + Vec3::Y * 0.9;
            let gap = |r: &mut Reader, d: Vec3| (1..=5).map(|k| k as f32 * 0.6).find(|k| space::sight(r, from, from + d * *k) < 0.5).unwrap_or(9.0);
            let (l, q) = (gap(&mut r, side), gap(&mut r, -side));
            let (d, to) = if l < q { (l, side) } else { (q, -side) };
            if d > 0.65 && d < 3.1 {
                v += to * 0.55 * s.hide * v.length().min(1.6);
            }
        }
        Vec3::new(v.x, want.y, v.z)
    }

    /// Somebody is not dressed as one is, there and then. What one does about it depends on who one is.
    pub(super) fn sees_dress(&mut self, a: &mut Live, s: &Shade) -> bool {
        let w = s.worn;
        let clock = self.soc.clock;
        if s.id == a.id || !matches!(s.kind, Being::Person | Being::You) || !self.soc.p(a.id).adult(&clock) || !self.soc.p(s.id).adult(&clock) {
            return false;
        }
        let asks = if s.id == PLAYER { self.yours.asks } else { self.get(s.id).map_or(Asks::Street, |l| l.dress.asks) };
        if matches!(asks, Asks::Bed | Asks::Bath | Asks::Home) && !(asks == Asks::Home && self.soc.p(a.id).home.is_none_or(|h| self.soc.p(s.id).home.is_none_or(|g| (g.town, g.lot) != (h.town, h.lot)))) {
            return false;
        }
        let good = self.soc.land.town_at(s.pos.x as i32, s.pos.z as i32).map_or(0.3, |t| t.tier_of(s.pos.x as i32, s.pos.z as i32) / 4.0);
        let odd = w.undress.max(w.mess() * (0.35 + 0.75 * good)).max(w.posing as u8 as f32 * 0.8);
        if odd < 0.36 {
            return self.raised_brow(a, s, asks);
        }
        a.gaped.retain(|g| self.time - g.1 < 200.0);
        if a.gaped.iter().any(|g| g.0 == s.id && !g.2) {
            return false;
        }
        a.gaped.push((s.id, self.time, false));
        let q = self.soc.p(a.id);
        let t = q.pheno.as_ref().map(|p| p.temper.clone()).unwrap_or_default();
        let (like, love) = q.tie(s.id).map_or((0.0, 0.0), |t| (t.like, t.love));
        let (law, c) = (q.role.law(), q.culture);
        let proper = strict(c);
        let drunk = q.body.drunk;
        let working = matches!(a.plan.front(), Some(Step::Stay(Stay::Serve | Stay::Bench | Stay::Tend)));
        let near = (s.pos - a.pos).length();
        // ---- one of the watch knows who is of the watch, and who is not
        if w.posing {
            if law && q.town == self.soc.p(s.id).town || law && near < 9.0 {
                self.utter(a, s.id, &Topic::NotYours);
                self.soc.wrong(Deed::Posed, s.id, a.id, -0.4, s.pos.into(), &[a.id]);
                a.react = React::Gawk { at: s.pos, who: s.id, t: 2.0 };
                return true;
            }
            if !law && near < 6.0 && a.rng.chance(0.5) {
                // anybody else sees a uniform, and stands up straighter
                self.utter_at(a, s.id, &Topic::Officer, 0.4);
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.0, until: self.time + 1.5 };
            }
            return false;
        }
        let bare = w.undress > 0.35;
        // away, stare, laugh, lend, say so, nothing
        let hurt = s.hurt > 0.3 || w.blood > 0.4;
        let p = [
            0.45 + 0.35 * t.neuro + 0.6 * proper + if bare { 0.3 } else { 0.0 },
            0.55 + 0.30 * t.novelty - 0.2 * t.empathy,
            if hurt { 0.0 } else { (0.30 - 0.45 * t.empathy + 0.25 * t.extra + 0.6 * drunk - 0.3 * proper - 0.6 * like - love).max(0.0) },
            if near < 11.0 && (bare || w.wet > 0.6 && self.soc.cold > 0.4) && self.soc.p(a.id).wear.get(Slot::Jacket).is_some() && !working { (self.would_lend(a.id, s.id) * 2.2).max(0.0) } else { 0.0 },
            (0.10 + 0.55 * proper - 0.3 * t.empathy + law as u8 as f32 * 1.6 + if love > 0.3 { 0.5 } else { 0.0 }).max(0.0),
            0.30 + match c { METRO | KURO => 0.9, SALT => 0.4, _ => 0.0 } + if bare { 0.0 } else { 0.8 },
        ];
        let what = in_words(&w);
        if odd > 0.5 {
            let m = Memory { when: clock.t, act: Deed::Exposed, by: s.id, to: 0, place: self.soc.p(a.id).town, feel: if like > 0.3 { -0.1 } else { 0.05 }, sure: 1.0, from: 0, note: what.into() };
            self.soc.p_mut(a.id).remember(m);
        }
        let k = a.rng.weighted(&p);
        a.feel("surprise", 0.25 + 0.35 * w.undress);
        match k {
            0 => {
                a.feel("shame", 0.12);
                a.focus = Focus { at: a.pos - (s.pos - a.pos).normalize_or_zero() * 4.0 + Vec3::Y * 1.2, who: 0, pull: 1.4, until: self.time + 2.2 };
                if bare && a.rng.chance(0.4) {
                    self.utter(a, s.id, &Topic::Naked);
                }
            }
            1 => {
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.4, until: self.time + 3.4 };
                if !working && !a.anchored && a.chat.is_none() {
                    a.react = React::Gawk { at: s.pos, who: s.id, t: 2.2 };
                }
                self.sting(s.id, a.id, 0.05);
            }
            2 => {
                a.feel("joy", 0.3);
                a.plan.push_front(Step::Do { act: if near < 7.0 && a.rng.chance(0.5) { Act::Point } else { Act::Laugh }, secs: 2.2, at: None });
                a.plan.push_front(Step::Face(s.pos));
                a.t = 0.0;
                a.halt();
                self.events.push(Event::Sound { name: "laugh", at: a.pos + Vec3::Y, loud: 0.5 });
                self.utter(a, s.id, &if bare { Topic::Dress(0) } else { Topic::Dress(1) });
                self.sting(s.id, a.id, 0.22);
            }
            3 => {
                a.chat = None;
                a.plan.push_front(Step::Lend { to: s.id });
                a.plan.push_front(Step::Near { who: s.id, gap: 1.2, pace: Pace::Brisk });
                a.t = 0.0;
            }
            4 => {
                self.utter(a, s.id, &if bare { Topic::Decent } else { Topic::Dress(1) });
                a.focus = Focus { at: s.eye, who: s.id, pull: 1.3, until: self.time + 2.4 };
                self.sting(s.id, a.id, 0.12);
                if law && bare && !working && s.id != PLAYER && like > -0.5 {
                    // and home with them, whether they like it or not
                    if let Some(h) = self.soc.p(s.id).home.map(|h| (h.town, h.lot)).filter(|l| (Vec3::from(self.soc.entry(*l)) - s.pos).length() < 200.0) {
                        a.plan.push_front(Step::Along { who: s.id, lot: h });
                        a.t = 0.0;
                    }
                }
            }
            _ => {}
        }
        // a people makes up its mind in the street
        let case = self.soc.case(s.id, &w, asks, s.pos, 3, false, false);
        let of = self.soc.p(s.id).culture;
        self.soc.learn_dress(of, &case, match k { 2 | 4 => 0.25, 5 => -0.20, 3 => -0.05, _ => 0.05 });
        k != 5
    }
    /// Nothing to stare at, and still not right: an apron at the feast, silk where people go hungry. Most only look. Those to whom such
    /// things matter say so, and whoever has nothing has a thought about what the silk cost.
    fn raised_brow(&mut self, a: &mut Live, s: &Shade, asks: Asks) -> bool {
        a.gaped.retain(|g| self.time - g.1 < 200.0);
        let near = (s.pos - a.pos).length();
        if near > 9.0 || a.gaped.iter().any(|g| g.0 == s.id) {
            return false;
        }
        let case = self.soc.case(s.id, &s.worn, asks, s.pos, 1, false, false);
        let grand = case.over > case.under;
        // (on the boulevard silk is silk; it is among the poor that it is seen)
        if case.under < 0.45 && case.over < 0.18 {
            return false;
        }
        a.gaped.push((s.id, self.time, false));
        let q = self.soc.p(a.id);
        let t = q.pheno.as_ref().map(|p| p.temper.clone()).unwrap_or_default();
        let (proper, poor) = (strict(q.culture) + 0.2 * q.has_tag("proper") as u8 as f32, q.class() == 0);
        let like = q.tie(s.id).map_or(0.0, |t| t.like);
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.1, until: self.time + 1.4 };
        if grand && poor && like < 0.3 {
            let now = self.soc.clock.t;
            let t = self.soc.p_mut(a.id).tie_mut(s.id, now);
            t.like = (t.like - 0.04).max(-1.0);
        }
        let speak = 0.12 + 0.35 * proper + 0.15 * t.extra + if grand && poor { 0.2 } else { 0.0 } - 0.3 * t.empathy.max(0.0);
        if a.say.is_none() && near < 6.0 && a.rng.chance(speak.clamp(0.02, 0.7)) {
            self.utter(a, s.id, &Topic::Dress(if grand { 3 } else { 2 }));
            self.sting(s.id, a.id, if grand { 0.05 } else { 0.12 });
            return true;
        }
        self.sting(s.id, a.id, 0.03);
        false
    }
    /// It has been noticed, and they have noticed that.
    fn sting(&mut self, who: Id, by: Id, how: f32) {
        if who == PLAYER {
            let q = self.soc.p_mut(PLAYER);
            q.mood.shame = (q.mood.shame + how).min(1.0);
            return;
        }
        self.mail.push((who, Msg::Stung { from: by, how }));
    }
    pub(super) fn stung(&mut self, a: &mut Live, from: Id, how: f32) {
        let now = self.soc.clock.t;
        a.feel("shame", how * (0.6 + 0.6 * a.dress.sits.shame));
        if how > 0.15 {
            let hot = self.soc.p(a.id).has_tag("hot-tempered");
            if hot {
                a.feel("anger", 0.3);
            }
            let t = self.soc.p_mut(a.id).tie_mut(from, now);
            t.like = (t.like - 0.06).max(-1.0);
            if a.dress.sits.brazen > 0.35 && a.say.is_none() {
                self.utter(a, from, &Topic::Brazen);
            }
        }
    }

    /// The player's own clothes: what they feel like, said once, and what they do to the company.
    pub(super) fn mind_yours(&mut self) {
        if !self.you.here || self.time < self.yours.t || !self.soc.p(PLAYER).alive() {
            return;
        }
        let secs = 0.7;
        self.yours.t = self.time + secs;
        self.soc.p_mut(PLAYER).pheno();
        let at = self.you.pos;
        let roofed = self.roofed(at);
        let wet = { let c = at.floor().as_ivec3(); self.store.get(c.x, c.y, c.z).is_some_and(|s| crate::world::block::fast()[crate::world::block::id(s) as usize].kind == crate::world::block::Kind::Liquid) };
        self.get_wet(PLAYER, wet as u8 as f32, roofed, secs);
        let was = self.yours;
        let w = worn(self.soc.p(PLAYER));
        self.yours.worn = w;
        if !self.soc.p(PLAYER).adult(&self.soc.clock) {
            self.yours.worn.undress = 0.0;
            return;
        }
        let asks = self.soc.asks(PLAYER, at);
        let (n, dear) = self.eyes_on(PLAYER, at);
        let case = self.soc.case(PLAYER, &w, asks, at, n, dear, roofed);
        let s = self.soc.weigh_dress(PLAYER, &case);
        (self.yours.asks, self.yours.eyes, self.yours.sits) = (asks, n.min(255) as u8, s);
        let m = &mut self.soc.p_mut(PLAYER).mood;
        if s.shame > m.shame {
            m.shame += (s.shame - m.shame) * 0.08;
        }
        if s.pride > m.pride {
            m.pride += (s.pride - m.pride) * 0.05;
        }
        // said when it begins, and not again for a while
        let new = |a: f32, b: f32, at: f32| a < at && b >= at;
        let line = if n > 0 && new(was.sits.shame, s.shame, 0.45) && w.undress > 0.35 {
            Some(format!("You are standing here in {}, and people are looking.", in_words(&w).replace("their ", "your ").replace("they have", "you have")))
        } else if n > 0 && new(was.sits.shame, s.shame, 0.40) && w.mess() > 0.35 {
            Some(format!("You are in {}. It is noticed.", in_words(&w).replace("their ", "your ")))
        } else if new(was.sits.cold, s.cold, 0.6) {
            Some(if w.wet > 0.5 { "You are wet through, and the wind has found out.".into() } else { "This is no coat for this weather.".into() })
        } else if new(was.sits.pride, s.pride, 0.4) && n > 0 {
            Some("You are dressed for it, and it shows.".into())
        } else {
            None
        };
        if let Some(l) = line.filter(|_| self.time > self.yours.seek) {
            self.yours.seek = self.time + 40.0;
            self.toast(Tone::Word, l);
        }
    }

    /// Dressed for whatever they are about, by the time anybody sees them.
    pub(super) fn dressed_for(&mut self, id: Id, there: bool) {
        let Some(e) = self.soc.errands[id as usize].clone() else { return };
        let g = self.soc.garb_for(id, &e);
        // (nobody goes through the streets to the baths in a towel)
        let g = if !there && matches!(g, Garb::Night | Garb::Bath) { Garb::Day } else { g };
        self.soc.change(id, g);
    }
    /// Changing, on the way from one thing to the next: at home, or where one took one's things off.
    pub(super) fn change_between(&mut self, a: &mut Live) {
        let q = self.soc.p(a.id);
        if !q.adult(&self.soc.clock) || a.ride.is_some() {
            return;
        }
        let Some(e) = self.soc.errands[a.id as usize].clone() else { return };
        let here = self.soc.land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32);
        let home = q.home.map(|h| (h.town, h.lot));
        let (now, to) = (q.garb, self.soc.garb_for(a.id, &e));
        let same = e.lot.is_some() && e.lot == here;
        // ---- on arriving: into the nightshirt, or the towel
        if matches!(to, Garb::Night | Garb::Bath) && now != to {
            let k = a.plan.iter().position(|s| matches!(s, Step::Lie { .. })).or_else(|| a.plan.iter().position(|s| matches!(s, Step::Handle { .. } | Step::Stay(_))));
            if let Some(k) = k {
                a.plan.insert(k, Step::Dress { garb: to });
            }
            return;
        }
        // ---- before leaving: out of it again
        let shed = matches!(now, Garb::Night | Garb::Bath) && !matches!(to, Garb::Night | Garb::Bath);
        // (three steps to the privy and back, in the middle of the night, are done as one is)
        let privy = now == Garb::Night && matches!(e.goal, Goal::Relieve | Goal::Drink) && !(6.0..22.0).contains(&self.soc.clock.hour());
        if shed && !privy && (here == home || self.soc.p(a.id).town != 0 && a.dress.asks != Asks::Street || same) || here == home && here.is_some() && now != to && !shed {
            a.plan.push_front(Step::Dress { garb: to });
            a.t = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::time::{DAY, HOUR};

    fn someone(s: &Society, k: usize) -> Id {
        (20..s.people.len() as Id).filter(|i| { let q = s.p(*i); q.adult(&s.clock) && q.alive() && q.role != Role::Stock && q.home.is_some() && q.guise.is_none() }).nth(k).expect("somebody")
    }

    /// The network says what it was brought up to say; and that is what one would expect of people.
    #[test]
    fn what_one_makes_of_it() {
        let n = mores();
        let mut r = Rng::new(77);
        let (mut off, mut worst) = (0.0f32, 0.0f32);
        for _ in 0..600 {
            let c = chance(&mut r);
            let v = n.layers(&c.list()).pop().expect("an answer");
            for (a, b) in v.iter().zip(raised(&c)) {
                let d = (a.clamp(0.0, 1.0) - b).abs();
                off += d / (600.0 * SITS as f32);
                worst = worst.max(d);
            }
        }
        eprintln!("off by {off:.3} on average, {worst:.2} at worst");
        assert!(off < 0.07, "{off}");
        let say = |c: Case| Sits::of(&n.layers(&c.list()).pop().expect("an answer"));
        let street = Case { undress: 0.72, eyes: 0.6, good: 0.4, strict: 0.4, ..Default::default() };
        let (seen, alone, plain) = (say(street), say(Case { eyes: 0.0, ..street }), say(Case { undress: 0.0, ..street }));
        assert!(seen.shame > alone.shame + 0.15 && alone.shame > plain.shame + 0.05 && plain.shame < 0.15, "{seen:?} {alone:?} {plain:?}");
        assert!(seen.cover > 0.4 && seen.home > 0.4 && seen.hide > 0.2, "{seen:?}");
        let merry = say(Case { drunk: 0.9, extra: 0.8, strict: 0.0, ..street });
        assert!(merry.brazen > seen.brazen + 0.2 && merry.shame < seen.shame, "{merry:?}");
        let grey = say(Case { strict: 0.8, ..street });
        assert!(grey.shame > say(Case { strict: 0.0, ..street }).shame + 0.1);
        let feast = say(Case { right: 1.0, eyes: 0.7, extra: 0.4, ..Default::default() });
        assert!(feast.pride > 0.4 && feast.shame < 0.12, "{feast:?}");
        let ice = say(Case { thin: 0.9, wet: 0.5, ..Default::default() });
        assert!(ice.cold > 0.7 && ice.hurry > 0.25, "{ice:?}");
    }

    /// Off with one thing and on with another, and at the end everybody has on what they had on.
    #[test]
    fn a_change_of_clothes() {
        let mut s = world(5);
        for k in [3, 40, 400] {
            let id = someone(&s, k);
            let was: Vec<u16> = { let mut v: Vec<u16> = s.p(id).wear.items.iter().map(|g| g.def).collect(); v.sort(); v };
            for (g, bare) in [(Garb::Night, true), (Garb::Bath, true), (Garb::Best, false), (Garb::Mourning, false), (Garb::Night, true), (Garb::Work, false)] {
                assert!(s.change(id, g), "{g:?} from {:?}", s.p(id).garb);
                let w = worn(s.p(id));
                // (not every trade has clothes of its own: to the others one goes in what one wears by day)
                assert_eq!(s.p(id).garb, if g == Garb::Work && !crate::life::folk::has_work_clothes(s.p(id)) { Garb::Day } else { g });
                assert_eq!(w.undress > 0.35, bare, "{g:?} {w:?}");
                assert!(s.p(id).wear.items.iter().filter(|g| matches!(g.slot(), Slot::InnerTop | Slot::InnerBottom)).count() == 2, "what is beneath stays where it is");
            }
            s.change(id, Garb::Day);
            let now: Vec<u16> = { let mut v: Vec<u16> = s.p(id).wear.items.iter().map(|g| g.def).collect(); v.sort(); v };
            assert_eq!(was, now, "{}", s.p(id).name());
        }
        // somebody has been robbed of everything: there is something in the trunk
        let id = someone(&s, 90);
        for q in OUTER { s.p_mut(id).wear.take(q); }
        assert_eq!(worn(s.p(id)).garb, Garb::Under);
        assert!(s.change(id, Garb::Day) && worn(s.p(id)).undress < 0.3);
    }

    /// Children are dressed, and nobody and nothing can change that.
    #[test]
    fn nobody_is_dealt_a_uniform() {
        let s = world(5);
        let mut r = Rng::new(3);
        let mut n = 0;
        for i in (20..s.people.len() as Id).filter(|i| { let q = s.p(*i); q.alive() && q.adult(&s.clock) && matches!(q.culture, CROWN | METRO) && !q.role.law() }).take(700) {
            let mut q = s.p(i).clone();
            let of = s.land.towns[q.town as usize].culture;
            crate::life::folk::clothe(&mut q, of, &s.clock, 0.3, &mut r);
            assert!(!worn(&q).posing, "{}, a {}, was dealt a uniform", q.name(), q.role.title());
            n += 1;
        }
        assert!(n > 500, "only {n}");
    }

    #[test]
    fn children_stay_dressed() {
        let mut s = world(5);
        let v: Vec<Id> = (2..s.people.len() as Id).filter(|i| s.p(*i).alive() && !s.p(*i).adult(&s.clock)).collect();
        assert!(v.len() > 500);
        for id in v {
            let was = s.p(id).wear.clone();
            for g in [Garb::Night, Garb::Bath, Garb::Best, Garb::Work, Garb::Mourning, Garb::Under, Garb::Rags, Garb::Day] {
                assert!(!s.change(id, g));
            }
            assert!(s.take_coat(id).is_none() && s.turned_away(id, (0, 0)).is_none());
            assert_eq!(was, s.p(id).wear);
            assert!(s.p(id).wear.exposure() < 0.45 && s.p(id).wear.items.iter().all(|g| g.def().for_minors()));
        }
        // nor do the new things ever get near them
        for d in ["nightshirt", "nightgown", "towelwrap", "dressinggown", "mourningcoat"] {
            assert!(!wardrobe::DEFS[wardrobe::def(d).expect("made") as usize].for_minors());
        }
    }

    /// Eleven in the morning, in the middle of town, in a nightshirt. They cover themselves, they are looked at, they go home
    /// by the shortest way and put something on; and it is remembered.
    #[test]
    fn in_a_nightshirt_in_the_street() {
        let mut st = Stage::new(world(5), Default::default());
        let town = (0..st.soc.towns.len() as u16).filter(|t| st.soc.land.history.places[*t as usize].culture == HEARTH).max_by_key(|t| st.soc.towns[*t as usize].folk.len()).expect("a town");
        let day = (st.soc.clock.t / DAY).floor() * DAY;
        st.soc.advance(day + 11.0 * HOUR);
        let c = st.soc.middle(town);
        super::super::hours::tests::lay(&st, c, 4);
        // somebody who lives near, and is not made of brass
        let id = st.soc.towns[town as usize].folk.iter().copied().filter(|i| { let q = st.soc.p(*i); !q.made() && q.adult(&st.soc.clock) && q.body.gait() > 0.9 && q.guise.is_none() }).min_by(|a, b| {
            let d = |i: Id| st.soc.p(i).home.map_or(1e9, |h| { let e = st.soc.entry((h.town, h.lot)); ((e[0] - c[0]).hypot(e[2] - c[2]) - 45.0).abs() });
            d(*a).total_cmp(&d(*b))
        }).expect("somebody");
        assert!(st.soc.change(id, Garb::Night));
        let at = st.step_off(Vec3::from(c) + Vec3::new(3.0, 0.0, 3.0), 6, |q| (q - Vec3::from(c)).length()).expect("a place to stand");
        st.you.pos = at + Vec3::new(14.0, 1.0, 0.0);
        st.soc.p_mut(id).at = at.into();
        let t = st.soc.clock.t;
        st.soc.set(id, Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 40.0, from: at.into(), to: at.into(), why: String::new(), haste: false, task: 0 });
        // (and there is somebody there to see it)
        let some: Vec<Id> = st.soc.towns[town as usize].folk.iter().copied().filter(|i| *i != id && { let q = st.soc.p(*i); !q.made() && q.adult(&st.soc.clock) && q.body.gait() > 0.9 && !q.role.law() && !st.soc.live.contains(i) }).take(5).collect();
        for (k, o) in some.into_iter().enumerate() {
            let to: [f32; 3] = (at + Vec3::new(4.0 + k as f32 * 1.5, 0.0, 3.0 - k as f32 * 1.6)).into();
            st.soc.set(o, Errand { goal: Goal::Stroll, lot: None, spot: u16::MAX, with: 0, set_out: t, arrive: t, until: t + 25.0, from: to, to, why: String::new(), haste: false, task: 0 });
        }
        for _ in 0..40 { st.tick(0.05); }
        let i = match st.at.get(&id).copied() { Some(i) => i, None => { st.embody(id); st.at[&id] } };
        {
            let a = st.live[i].as_mut().expect("on the stage");
            (a.pos, a.anchored) = (at, false);
        }
        st.soc.change(id, Garb::Night);
        assert!(!st.soc.p(id).pheno.as_ref().is_none_or(|p| p.temper.extra > 5.0));
        let (mut covered, mut shame, mut fast, mut dressed) = (false, 0.0f32, 0.0f32, None);
        let from = st.time;
        for k in 0..4400 {
            st.tick(0.05);
            let Some(a) = st.get(id) else { break };
            covered |= matches!(a.act, Act::CoverUp | Act::Tug | Act::HugSelf);
            shame = shame.max(a.heat.shame);
            fast = fast.max(Vec3::new(a.vel.x, 0.0, a.vel.z).length());
            if k % 200 == 0 {
                eprintln!("{:5.0} s {:?} act {:?} sits {:.2?} eyes {} garb {:?} at {:.0} plan {:?}", st.time - from, a.dress.asks, a.act, a.dress.sits.list(), a.dress.eyes, st.soc.p(id).garb, a.pos, a.plan.iter().take(3).map(|s| format!("{s:?}").chars().take(26).collect::<String>()).collect::<Vec<_>>());
            }
            if dressed.is_none() && !matches!(st.soc.p(id).garb, Garb::Night) {
                dressed = Some(st.time - from);
                break;
            }
        }
        let saw = st.soc.people.iter().filter(|p| p.memory.iter().any(|m| m.act == Deed::Exposed && m.by == id)).count();
        eprintln!("{} (home {:.0} m off): covered {covered}, shame {shame:.2}, {fast:.1} m/s, dressed after {dressed:?} s, {saw} will not forget it", st.soc.p(id).name(), (Vec3::from(st.soc.entry(st.soc.p(id).home.map(|h| (h.town, h.lot)).expect("a home"))) - at).length());
        assert!(covered && shame > 0.35 && fast > 1.6, "covered {covered}, shame {shame}, {fast} m/s");
        assert!(dressed.is_some(), "still in a nightshirt");
        assert!(saw > 0, "nobody noticed");
    }

    /// In an apron at the feast, in silk among people who have not eaten: nobody stares, and it is noticed all the same.
    #[test]
    fn out_of_place() {
        let mut st = Stage::new(world(5), Default::default());
        let day = (st.soc.clock.t / DAY).floor() * DAY;
        st.soc.advance(day + 11.0 * HOUR);
        // (where nobody has much)
        let town = (0..st.soc.towns.len() as u16).filter(|t| st.soc.land.history.places[*t as usize].culture == GRAU && st.soc.towns[*t as usize].folk.len() > 38).min_by(|a, b| { let w = |t: &u16| st.soc.land.towns[*t as usize].wealth; w(a).total_cmp(&w(b)) }).expect("a village");
        let c = st.soc.middle(town);
        super::super::hours::tests::lay(&st, c, 3);
        let v: Vec<Id> = st.soc.towns[town as usize].folk.iter().copied().filter(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) && q.guise.is_none() && q.body.gait() > 0.9 }).take(61).collect();
        for i in &v {
            st.embody(*i);
        }
        let v: Vec<Id> = v.into_iter().filter(|i| st.at.contains_key(i)).collect();
        assert!(v.len() > 14, "only {} came", v.len());
        let (one, others) = v.split_first().expect("somebody");
        let at = Vec3::from(c) + Vec3::Y;
        let mut seen = |w: Worn, asks: Asks| {
            let (mut said, mut looked) = (0, 0);
            for i in others {
                let k = st.at[i];
                let mut a = st.live[k].take().expect("on the stage");
                (a.pos, a.say) = (at + Vec3::new(3.0, 0.0, 0.0), None);
                a.gaped.clear();
                let s = Shade { id: *one, pos: at, vel: Vec3::ZERO, yaw: 0.0, eye: at + Vec3::Y * 1.5, tall: 1.7, brow: 0.88, stance: Default::default(), drawn: false, sneak: false, hurt: 0.0, blood: 0.0, bare: 0.0, worn: w, foe: 0, down: false, lit: 1.0, kind: Being::Person, wide: 0.3, arm: None, head: false, kept: false, made: None };
                said += st.raised_brow(&mut a, &s, asks) as usize;
                looked += (a.focus.who == *one) as usize;
                assert!(!st.raised_brow(&mut a, &s, asks), "once is enough");
                a.focus.who = 0;
                st.live[k] = Some(a);
            }
            (said, looked)
        };
        let (apron, silk) = (Worn { garb: Garb::Work, formal: 0.05, ..Default::default() }, Worn { garb: Garb::Best, formal: 1.0, ..Default::default() });
        let all = [(apron, Asks::Street), (apron, Asks::Feast), (silk, Asks::Feast), (silk, Asks::Work)].map(|(w, k)| seen(w, k));
        eprintln!("of {}: in an apron in the street {:?} (said, looked), at the feast {:?}; in silk at the feast {:?}, at work {:?}", others.len(), all[0], all[1], all[2], all[3]);
        assert!(all[0] == (0, 0) && all[2] == (0, 0), "an apron is right in the street, and silk at a feast");
        assert!(all[1].1 == others.len() && (1..others.len()).contains(&all[1].0), "at the feast everybody sees an apron and some say so");
        assert!(all[3].1 == others.len(), "and everybody sees silk at a workbench");
    }

    /// In bed at three in the morning people have on what one has on in bed; at ten the smith is dressed for the forge.
    #[test]
    fn each_thing_in_its_place() {
        let mut st = Stage::new(world(5), Default::default());
        let t = st.soc.clock.t;
        let e = |goal, lot| Errand { goal, lot, spot: 0, with: 0, set_out: t, arrive: t, until: t + 60.0, from: [0.0; 3], to: [0.0; 3], why: String::new(), haste: false, task: 0 };
        let id = someone(&st.soc, 12);
        let l = st.soc.p(id).home.map(|h| (h.town, h.lot));
        st.soc.set(id, e(Goal::Sleep, l));
        st.dressed_for(id, true);
        assert_eq!(st.soc.p(id).garb, Garb::Night);
        st.soc.set(id, e(Goal::Shop, None));
        st.dressed_for(id, false);
        assert_eq!(st.soc.p(id).garb, Garb::Day);
        let smith = (20..st.soc.people.len() as Id).find(|i| st.soc.p(*i).role == Role::Guard && !st.soc.p(*i).closet.is_empty() && st.soc.p(*i).post.is_some()).expect("one of the watch");
        let l = st.soc.p(smith).post.map(|h| (h.town, h.lot));
        st.soc.set(smith, e(Goal::Work, l));
        st.dressed_for(smith, true);
        assert_eq!(st.soc.p(smith).garb, Garb::Work);
        assert!(!worn(st.soc.p(smith)).posing);
        // the same clothes on somebody else
        let set = st.soc.p(smith).wear.clone();
        let other = (20..st.soc.people.len() as Id).find(|i| st.soc.p(*i).role == Role::Baker).expect("a baker");
        st.soc.p_mut(other).wear = set;
        let w = worn(st.soc.p(other));
        assert!(w.garb != Garb::Uniform || w.posing, "{w:?}");
        // and by the next morning whoever wore them first keeps a shop. There are no clothes for that: straight out of bed one stands
        // behind the counter in what one wears by day
        st.soc.set(smith, e(Goal::Sleep, l));
        st.dressed_for(smith, true);
        assert_eq!(st.soc.p(smith).garb, Garb::Night);
        st.soc.p_mut(smith).role = Role::Keeper;
        st.soc.set(smith, e(Goal::Work, l));
        st.dressed_for(smith, true);
        let (q, w) = (st.soc.p(smith), worn(st.soc.p(smith)));
        assert!(q.garb == Garb::Day && w.undress < 0.3, "behind the counter in {}", in_words(&w));
        assert!(q.closet.is_empty() && q.trunk.iter().all(|t| t.0 != Garb::Work), "and the uniform has not been handed in");
    }

    /// Nine peoples, nine watches: each in clothes of its own, wherever its men and women were born; and whoever puts out fires in
    /// theirs. Nobody else is ever dealt any of it, and nobody who goes to work in what they were given is taken for an impostor.
    #[test]
    fn every_watch_in_its_own() {
        let mut s = world(5);
        let clock = s.clock;
        let v: Vec<Id> = (2..s.people.len() as Id).filter(|i| s.p(*i).alive() && !s.p(*i).made() && s.p(*i).adult(&clock) && s.p(*i).role != Role::Stock && s.p(*i).guise.is_none()).collect();
        let tag = |g: &Garment| g.def().tags.iter().find_map(|t| t.strip_prefix("watch").and_then(|k| k.parse::<u8>().ok()).map(|_| g.def().tags.iter().filter_map(|t| t.strip_prefix("watch").and_then(|k| k.parse::<u8>().ok())).collect::<Vec<_>>()));
        let mut seen: std::collections::BTreeMap<u8, std::collections::BTreeSet<(&str, &str)>> = Default::default();
        let (mut watch, mut fire, mut old) = (0, 0, 0);
        for id in v {
            // in what they wear by day there is nothing of the kind
            assert!(s.p(id).wear.items.iter().all(|g| !g.def().private()), "{} by day", s.p(id).name());
            s.change(id, Garb::Work);
            let (q, w) = (s.p(id), worn(s.p(id)));
            assert!(!w.posing, "{} the {} is taken for an impostor", q.name(), q.role.title());
            let of = s.land.towns[q.town as usize].culture;
            let mine: Vec<Vec<u8>> = q.wear.items.iter().filter_map(tag).collect();
            let red = q.wear.items.iter().filter(|g| g.def().tags.contains(&"fire")).count();
            if q.elder {
                // (whoever was here before keeps watch in what they have always worn, and not in what the people wear who came after)
                old += 1;
                assert!(mine.is_empty() && red == 0 && w.garb == Garb::Day && q.closet.is_empty(), "{} the {}: {:?}", q.name(), q.role.title(), q.wear.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
            } else if q.role == Role::Soldier && of < 9 {
                // (whoever is a soldier has armour on, and of the watch no more than the hat)
                assert!(mine.len() <= 1 && mine.iter().all(|k| k.contains(&of)) && red == 0 && w.garb != Garb::Uniform, "{} the soldier of {of}: {mine:?}", q.name());
            } else if q.role.law() && of < 9 {
                watch += 1;
                assert_eq!(w.garb, Garb::Uniform, "{} of the watch: {:?}", q.name(), q.wear.items.iter().map(|g| g.def().id).collect::<Vec<_>>());
                // (a linen coat to the knee goes without trousers)
                assert!((2..=3).contains(&mine.len()) && mine.iter().all(|k| k.contains(&of)), "a coat, a hat and trousers of {of}, and of nobody else: {mine:?}");
                let id = |x: Slot| q.wear.get(x).map_or("", |g| g.def().id);
                seen.entry(of).or_default().insert((id(Slot::OuterTop), id(Slot::Hat)));
            } else if q.role == Role::Firefighter {
                fire += 1;
                // (their trousers are those of any duty)
                assert!(red == 3 && w.garb == Garb::Work, "{red} things of the brigade on {}, who looks {:?}: {:?}", q.name(), w.garb, q.wear.items.iter().map(|g| (g.def().id, g.quality)).collect::<Vec<_>>());
            } else if q.role != Role::Soldier {
                assert!(mine.is_empty() && red == 0, "{} the {} has something of the watch on", q.name(), q.role.title());
            }
        }
        for (c, k) in &seen { eprintln!("{c}: {k:?}"); }
        eprintln!("{watch} of the watch, {fire} who put out fires, {old} of whoever was here before");
        assert!(watch > 100 && fire > 3 && old > 40 && seen.len() == 9 && seen.values().all(|k| k.len() == 1), "one uniform to a people");
        assert_eq!(seen.values().flatten().collect::<std::collections::BTreeSet<_>>().len(), 9, "and no two alike");
    }

    /// Somebody leaves the watch and bakes bread: the uniform is handed in. And in a world put away before it was noted what work clothes
    /// were made for, whoever puts out fires has the constable's tunic, and so may a baker have who was once of the watch.
    #[test]
    fn new_work_new_clothes() {
        let mut s = world(5);
        let id = (20..s.people.len() as Id).find(|i| s.p(*i).role == Role::Guard && s.p(*i).alive() && s.p(*i).guise.is_none()).expect("one of the watch");
        s.change(id, Garb::Work);
        assert_eq!(worn(s.p(id)).garb, Garb::Uniform);
        s.p_mut(id).role = Role::Baker;
        assert!(!worn(s.p(id)).posing, "on the way home for the last time");
        assert!(s.change(id, Garb::Work));
        assert!(worn(s.p(id)).garb != Garb::Uniform && s.p(id).suited == Some(Role::Baker));
        assert!(s.p(id).closet.iter().chain(s.p(id).trunk.iter().flat_map(|t| &t.1)).all(|g| !WATCH.contains(&g.def().id)), "nothing of it is left in the wardrobe");
        s.change(id, Garb::Day);
        assert_eq!(s.p(id).garb, Garb::Day);
        // whatever became of the apron, there is another
        let q = s.p_mut(id);
        q.closet.clear();
        q.trunk.clear();
        assert!(s.change(id, Garb::Work) && s.p(id).garb == Garb::Work, "nothing to bake in");
        // and whoever goes on to a trade without clothes of its own comes out of it: that is a change too, and there is only the one
        s.p_mut(id).role = Role::Keeper;
        assert!(s.change(id, Garb::Work) && s.p(id).garb == Garb::Day && !s.change(id, Garb::Work), "minding a shop in an apron");
        // ---- out of an old world
        let mut r = Rng::new(9);
        let old = ["uniform", "trousers"].map(|d| Garment::make(wardrobe::def(d).expect("made"), 2, &mut r));
        for (role, k, busy) in [(Role::Firefighter, 0, false), (Role::Firefighter, 1, true), (Role::Baker, 3, false)] {
            let id = (20..s.people.len() as Id).filter(|i| { let q = s.p(*i); q.role == role && q.alive() && !q.elder && q.guise.is_none() }).nth(k).expect("somebody of that trade");
            let q = s.p_mut(id);
            (q.closet, q.trunk, q.garb, q.suited) = (old.to_vec(), vec![], Garb::Day, Some(role));
            if busy {
                // (they were at work in it when the world was put away)
                s.change(id, Garb::Work);
                assert_eq!(worn(s.p(id)).garb, Garb::Uniform);
            }
            s.p_mut(id).suited = None;
            assert!(!worn(s.p(id)).posing, "{} the {} is asked where they got it", s.p(id).name(), role.title());
            assert!(s.change(id, Garb::Work));
            let q = s.p(id);
            assert!(q.garb == Garb::Work && !worn(q).posing, "{} the {} is taken for an impostor", q.name(), role.title());
            assert!(q.suited == Some(role) && q.wear.items.iter().chain(&q.closet).chain(q.trunk.iter().flat_map(|t| &t.1)).all(|g| !WATCH.contains(&g.def().id)), "{} the {} has kept the tunic", q.name(), role.title());
            // (one in a hundred of those who put out fires had it on by day as well)
            let mut q = q.clone();
            (q.garb, q.role) = (Garb::Day, Role::Firefighter);
            old.iter().for_each(|g| { q.wear.put(g.clone()); });
            assert!(worn(&q).garb == Garb::Uniform && !worn(&q).posing);
        }
    }
}
