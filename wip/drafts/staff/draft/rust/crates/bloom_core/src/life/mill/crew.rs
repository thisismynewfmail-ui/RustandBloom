//! Those who work there.
//!
//! Eight to twelve of them go about in a works, and they were put together out of what came in: a trunk, a face, and whichever two arms still closed. Each has a post and a
//! way of going about it ([`Bent`]). Most of them like it. One does not care, and wants to go home, and has none. And one cannot bear it: she stands at the lamps, and speaks
//! in the noise of the water, where nobody hears her but whoever it is for; and once in a while she does something about it, and is afraid for a fortnight.
//!
//! What they do is the same whether anybody is looking or not: whoever has the lever chooses ([`super::taste::Humour`]), gets tired, gets bored, gets to know those who hang
//! there, takes a coat. They wear out like anybody, and then they are on the list; and they have read it.
//!
//! Whoever comes down to look is looked at ([`Guest`]).

use super::taste::{Bent, Humour};
use super::victims::Word;
use super::{Id, Mill, Place};
use crate::anim::clip::Act;
use crate::body::wardrobe::Slot;
use crate::civ::own::mill::{in_the_world, layout};
use crate::droid::{book, Class, Limb, Lump, Seat};
use crate::life::item::Stack;
use crate::life::live::{dir_of, yaw_of, Focus, Live, Pace, React};
use crate::life::made::Draft;
use crate::life::owners::{Aim, Want};
use crate::life::person::{Deed, Memory, Person, Role, PLAYER};
use crate::life::mind::{Errand, Goal};
use crate::life::society::Society;
use crate::life::stage::{Reach, Stage};
use crate::life::works::Leave;
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use bloom_mill::flow::{Graph, St};
use bloom_mill::score::Voice;
use bloom_mill::works::Letter;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// What is saved of one of them besides where they stand.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ways {
    pub bent: Bent,
    /// whom they would rather stand beside
    pub mate: Id,
    /// whom they have heard once too often; and who has got away from them, or tried to
    pub sick_of: Id,
    pub sore_at: Id,
    /// somebody they keep back, because they like to have them there
    pub keeps: Id,
    /// how much of it has gathered in them that they cannot bear, 0 .. 1; and when they last did something about it
    pub sorry: f32,
    pub did: f64,
    pub helped: u16,
    /// bets won, less bets lost
    pub up: i16,
    /// since when they have been on the list; nought: they are not
    pub listed: f64,
    /// they lie in one of the machines themselves, until then
    pub rests: f64,
    /// how many they have had through their hands
    pub done: u32,
    /// in a great house: how much of what they live on they have had lately, 0 .. 1; and whose face is in the glass, or is worn (`staff.rs`)
    #[serde(skip_serializing_if = "none_of_it")]
    pub fed: f32,
    #[serde(skip_serializing_if = "nobody")]
    pub wears: Id,
    /// whom they have gone over to, and until when: somebody who hangs there, for the face; or the one they would rather stand beside
    #[serde(skip)]
    pub by: (Id, f64),
}
fn not_yet(v: &u16) -> bool {
    *v == 0
}
fn none_of_it(v: &f32) -> bool {
    *v == 0.0
}
fn nobody(v: &Id) -> bool {
    *v == 0
}
/// Somebody with a coat on who comes down there, or only as far as the window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guest {
    pub who: Id,
    /// on how many days they have come, and which was the last
    pub days: u16,
    pub day: i64,
    /// how many they have let down, and what they have carried off
    pub freed: u16,
    pub took: u16,
    /// somebody has shown them out
    pub out: f64,
    /// and for how many of those things: whoever has been put out for it is not put out for it again
    #[serde(skip_serializing_if = "not_yet")]
    pub paid: u16,
    /// on which floors they have been: a bit each, from the street down (`plan::floors`). That is what is on a map in their hand
    #[serde(skip_serializing_if = "not_yet")]
    pub knows: u16,
    /// they are there now, and on which floor
    #[serde(skip)]
    pub there: bool,
    #[serde(skip)]
    pub floor: i8,
}

/// A place to be filled: at which station, and at which besides; what sort of somebody, and what they are called for it.
struct Opening {
    post: &'static str,
    also: &'static str,
    make: &'static str,
    role: Role,
    given: &'static str,
    bent: Bent,
    relish: [f32; 2],
}
macro_rules! openings { ($($p:literal $a:literal $m:literal $r:ident $g:literal $b:ident $x:literal $y:literal;)+) => { &[$(Opening { post: $p, also: $a, make: $m, role: Role::$r, given: $g, bent: Bent::$b, relish: [$x, $y] }),+] } }
/// In the order in which a house fills them: a small one has the first eight, and those of the row behind the Intake.
const OPENINGS: &[Opening] = openings! {
    "hang" "strip" "knacker" Labourer "Slip" Keen 0.74 0.95;
    "lamps" "unwind" "remnant" Porter "Sister" Soft 0.0 0.05;
    "pull" "hang" "knacker" Labourer "Lever" Fond 0.80 1.0;
    "strip" "lamps" "remnant" Porter "Attendant" Fond 0.66 0.90;
    "graft" "rebuild" "gleaner" Mechanic "Gardener" Exact 0.55 0.80;
    "stacker" "ladle" "knacker" Labourer "Mason" Sour 0.05 0.14;
    "ladle" "stacker" "knacker" Labourer "Kettleman" Exact 0.50 0.72;
    "mangle" "book" "knacker" Labourer "Laundress" Fond 0.62 0.85;
    "unwind" "pull" "gleaner" Mechanic "Seamstress" Fond 0.70 0.92;
    "rebuild" "graft" "gleaner" Mechanic "Outfitter" Exact 0.36 0.52;
    "book" "mangle" "gleaner" Mechanic "Pattern" Keen 0.56 0.78;
    "pegs" "rebuild" "remnant" Porter "Tally" Sour 0.30 0.44;
    "porter" "locks" "remnant" Porter "Boots" Fond 0.58 0.80;
    "locks" "porter" "gleaner" Mechanic "Tumbler" Exact 0.44 0.66;
};
/// Of the row behind the Intake there are two that somebody works, the last of the list: every house has them, however small it is.
const ROW: usize = 2;
/// The places there are in a house.
fn openings(house: u8, tier: u8) -> impl Iterator<Item = &'static Opening> {
    let (old, row) = OPENINGS.split_at(OPENINGS.len() - ROW);
    // (the black house has no book)
    old.iter().filter(move |o| !(house == 1 && o.post == "book")).take(hands_of_a_house(tier) - row.len()).chain(row)
}
/// The levers of a house that somebody has.
pub fn posts_of_a_house(house: u8) -> impl Iterator<Item = &'static str> {
    // (the black house has no book)
    openings(house, 4).map(|o| o.post)
}
/// How many a house has.
pub fn hands_of_a_house(tier: u8) -> usize {
    8 + ROW + tier.min(4) as usize
}
/// How long somebody who has found themselves on the list goes on working there, days.
pub(super) const NOTICE: f64 = 3.0;

impl Ways {
    pub(in crate::life) fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        [&mut self.mate, &mut self.sick_of, &mut self.sore_at, &mut self.keeps, &mut self.by.0, &mut self.wears].into_iter().for_each(re);
    }
}

/// How much somebody who was made would like that sort of work, who was never asked: whoever is built into a station and runs it, and whoever has taken the offer.
pub fn takes_to_it(q: &Person) -> (Bent, f32) {
    let n = q.nature();
    let t = &n.temper;
    let tag = |v: &[&str]| v.iter().any(|w| q.has_tag(w)) as u8 as f32;
    let relish = (0.34 + 0.75 * t.aggro - 0.62 * t.empathy + 0.22 * (1.0 - t.agree) + 0.30 * tag(&["cruel", "proud", "sly"]) - 0.25 * tag(&["gentle", "timid", "kind"]) + 0.10 * (hash01(q.genome.dev, &[0x3E1]) - 0.5)).clamp(0.0, 1.0);
    let bent = if relish < 0.16 && t.empathy > 0.45 { Bent::Soft } else {
        let v = [(Bent::Exact, 0.9 * t.consc + 0.3 * tag(&["exact", "precise", "formal"])), (Bent::Fond, 0.6 * t.agree + 0.5 * t.bond), (Bent::Sour, 0.55 * (1.0 - t.extra) + 0.5 * (1.0 - t.agree) + 0.3 * tag(&["gruff", "blunt"])), (Bent::Keen, 0.7 * t.extra + 0.3 * t.novelty + 0.3 * tag(&["cheerful", "curious"]))];
        v.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(Bent::Exact, |v| v.0)
    };
    (bent, relish)
}

impl Mill {
    pub(in crate::life) fn hand(&self, id: Id) -> Option<&super::Hand> {
        self.crew.iter().find(|h| h.id == id)
    }
    pub(in crate::life) fn hand_mut(&mut self, id: Id) -> Option<&mut super::Hand> {
        self.crew.iter_mut().find(|h| h.id == id)
    }
    pub(in crate::life) fn guest(&self, id: Id) -> Option<&Guest> {
        self.guests.iter().find(|g| g.who == id)
    }
    pub(in crate::life) fn guest_mut(&mut self, id: Id) -> &mut Guest {
        let k = match self.guests.iter().position(|g| g.who == id) { Some(k) => k, None => { self.guests.push(Guest { who: id, ..Default::default() }); self.guests.len() - 1 } };
        &mut self.guests[k]
    }
}

/// Before some of the levers there is a pillar, or a rail, just where one would stand, or one would be shut in between two machines: in which house, at which station, and where one stands instead, in the station's
/// own room. (`TRIAL=levers`, `trial::levers`, says where one could.)
const BESIDE: &[(u8, &str, [f32; 2])] = &[
    (0, "lamps", [-2.5, -1.5]), (0, "graft", [-2.5, -3.0]), (0, "pull", [-3.0, -3.0]), (0, "strip", [-3.0, -3.0]), (0, "ladle", [-3.0, -1.5]), (0, "unwind", [-2.5, -1.5]), (0, "rebuild", [-2.0, -1.5]), (0, "pegs", [-2.5, -1.5]),
    (1, "ladle", [-3.0, -1.0]), (1, "rebuild", [-3.0, -1.0]), (1, "pegs", [-2.5, -1.5]), (1, "locks", [2.4, -2.9]), (1, "porter", [-3.0, -1.5]),
];

impl Society {
    /// Does somebody work there, and how much do they like it? Nothing, for anybody else.
    pub(in crate::life) fn relish(&self, id: Id) -> Option<f32> {
        let l = self.p(id).droid.as_ref()?.firm?;
        self.works.mills.at(l)?.hand(id).map(|h| h.relish)
    }
    /// The works somebody is on the staff of.
    pub(in crate::life) fn works_there(&self, id: Id) -> Option<Place> {
        let l = self.p(id).droid.as_ref()?.firm?;
        self.works.mills.at(l)?.hand(id).map(|_| l)
    }

    // ------------------------------------------------------------- who they are

    /// With dice of their own: whatever is thrown for down there, everybody else's fall as they would have.
    pub(in crate::life) fn by_other_dice<T>(&mut self, what: &[i64], f: impl FnOnce(&mut Society) -> T) -> T {
        let d = hash(self.seed, what);
        let kept = (std::mem::replace(&mut self.rng, Rng::new(d)), std::mem::replace(&mut self.oil, Rng::new(d ^ 0x011)));
        let out = f(self);
        (self.rng, self.oil) = kept;
        out
    }
    /// Every place that is not filled is filled, with one that is put together for it.
    pub(in crate::life) fn hires(&mut self, l: Place) {
        let day = (self.clock.t / DAY).floor() as i64;
        self.by_other_dice(&[l.0 as i64, l.1 as i64, day, 0xC4E0], |s| s.fills_the_places(l));
    }
    fn fills_the_places(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        // (in the great works nobody is put together: `staff.rs`)
        if m.has_the_twelve() { self.fills_a_great_house(l); self.finds_a_mate(l); return; }
        let tier = self.land.towns[l.0 as usize].lots.get(l.1 as usize).map_or(2, |q| q.order.tier);
        let have = |p: &str| m.crew.iter().any(|h| h.post == p);
        let open: Vec<&Opening> = openings(m.house, tier).filter(|o| !have(o.post)).collect();
        for o in open { self.puts_one_together(l, o); }
        self.finds_a_mate(l);
    }
    /// A trunk, a head, a name that goes with the post; and for arms and legs whatever hangs on the pegs, if it closes.
    fn puts_one_together(&mut self, l: Place, o: &Opening) -> Id {
        let Some((class, model)) = book::by_id(o.make) else { return 0 };
        let before = self.works.mills.at(l).map_or(0, |m| m.hired) as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, before, o.post.len() as i64, 0xC4E3]));
        let culture = self.land.towns[l.0 as usize].culture;
        let q = Draft { model: Some(model), years: r.range(0.6, 9.0), means: 1.8, ..Draft::new(class, o.role, l.0, culture) };
        let at = self.entry(l);
        let id = self.make_android(&q, at);
        let number = format!("S{:02}", (before + 11) % 100);
        let p = self.p_mut(id);
        (p.given, p.family) = (o.given.into(), number);
        // (they were made to do as they are told there, and by nobody else)
        if let Some(d) = p.droid.as_deref_mut() { d.govern = d.govern.max(0.72); d.charge = r.range(0.5, 1.0); d.dread *= 0.3; }
        self.assign_android(id, l, o.role);
        self.wears_what_there_is(l, id, &mut r);
        let relish = r.range(o.relish[0], o.relish[1]);
        self.p_mut(id).coins = 0.0;
        self.is_on_the_staff(l, super::Hand { id, post: o.post.into(), at: None, relish, bored: r.range(0.0, 0.4), ways: Ways { bent: o.bent, ..Default::default() } });
        id
    }
    /// They are on the books, and at their lever; and the bench upstairs, if somebody has given them one, is anybody's again.
    pub(super) fn is_on_the_staff(&mut self, l: Place, h: super::Hand) {
        let id = h.id;
        if let Some(f) = self.lots.get_mut(&l) { f.benches.iter_mut().filter(|b| b.1 == id).for_each(|b| b.1 = 0); }
        if let Some(w) = &mut self.p_mut(id).post { w.spot = u16::MAX; }
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.hired += 1;
        m.crew.push(h);
        if !self.live.contains(&id) { self.drop_errand(id); self.is_at_the_lever(id); }
    }
    /// Somebody's arm, off the pegs, where theirs was not worth having. It does not have to match. It has to close.
    fn wears_what_there_is(&mut self, l: Place, id: Id, r: &mut Rng) {
        let heavy = self.p(id).droid.as_ref().is_some_and(|d| d.class() == Class::Labor);
        for s in Seat::LIMBS {
            if !r.chance(if s.arm() { 0.6 } else { 0.35 }) { continue; }
            let there: Vec<Lump> = self.lots.get(&l).into_iter().flat_map(|f| f.stock.iter()).filter_map(|x| x.lump.as_deref().copied()).filter(|x| x.limb.seat == s && x.limb.first > PLAYER && x.limb.grade >= 2 && (x.limb.class == Class::Labor) == heavy && x.limb.class != Class::Misc).collect();
            if there.is_empty() { continue; }
            let x = there[r.below(there.len())];
            if !self.out_of_stock(l, &x) { continue; }
            // (what they were made with goes where everything goes there)
            if let Some(old) = self.comes_off(id, 0, Leave::Own, s) { self.kept_or_not(l, old); }
            if let Err((x, _)) = self.goes_on(id, 0, Leave::Own, s, x) { self.shelve(l, Stack::part(x)); }
        }
        // ---- there is a lever, and somebody has to stand before it: whatever is not there, or does not close, they are given a new one of
        for s in Seat::LIMBS {
            let Some(d) = self.p(id).droid.as_deref().filter(|d| d.limb(s).is_none_or(|x| x.broken())) else { continue };
            let mut x = Limb::new(d.class(), d.head.model, s, r.next_u64() as u32);
            x.wear_by(r.range(60.0, 220.0) * x.class.tough());
            let _ = self.comes_off(id, 0, Leave::Own, s);
            let _ = self.goes_on(id, 0, Leave::Own, s, Lump::from(x));
        }
        // ---- and no two arms of one make: that is how one knows them
        let make = |x: &Limb| if matches!(x.model().id, "knacker" | "remnant" | "gleaner") { crate::droid::knackers::lent(x) } else { (x.class, x.model) };
        for _ in 0..12 {
            let Some(d) = self.p(id).droid.as_deref() else { break };
            let (Some(a), Some(b)) = (d.limb(Seat::ArmL), d.limb(Seat::ArmR)) else { break };
            if make(a) != make(b) { break; }
            let mut x = Limb::new(d.class(), d.head.model, Seat::ArmR, r.next_u64() as u32);
            x.wear_by(r.range(60.0, 220.0) * x.class.tough());
            if let Some(old) = self.comes_off(id, 0, Leave::Own, Seat::ArmR) { self.kept_or_not(l, old); }
            let _ = self.goes_on(id, 0, Leave::Own, Seat::ArmR, Lump::from(x));
        }
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() { d.own = [1.0; 5]; }
        self.works.unfelt.retain(|u| u.id != id);
    }
    /// Whoever is nobody yet and is told that there is a place: a real somebody, who has taken the offer. They stand where somebody is wanted.
    pub(in crate::life) fn takes_the_offer(&mut self, l: Place, id: Id) -> bool {
        self.by_other_dice(&[l.0 as i64, l.1 as i64, id as i64, 0xC4E4], |s| s.has_said_yes(l, id))
    }
    fn has_said_yes(&mut self, l: Place, id: Id) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        let tier = self.land.towns[l.0 as usize].lots.get(l.1 as usize).map_or(2, |q| q.order.tier);
        let Some(o) = openings(m.house, tier).find(|o| !m.crew.iter().any(|h| h.post == o.post)) else { return false };
        let (bent, relish) = takes_to_it(self.p(id));
        self.assign_android(id, l, o.role);
        let now = self.clock.t;
        let q = self.p_mut(id);
        q.note(now, "They asked whether I would rather work there. I said yes. I said it before they had finished asking.", 0.9, vec![]);
        // (nobody who has hung there likes it to begin with. It comes, with most of them)
        self.is_on_the_staff(l, super::Hand { id, post: o.post.into(), at: None, relish: relish * 0.4, bored: 0.0, ways: Ways { bent, sorry: 0.35 * (1.0 - relish), ..Default::default() } });
        true
    }
    /// Whom they would rather stand beside: of those on the same floor, one who goes about it as they do.
    fn finds_a_mate(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        let now = self.clock.t;
        let v: Vec<(Id, Bent, f32)> = m.crew.iter().map(|h| (h.id, h.ways.bent, h.relish)).collect();
        let seed = self.seed;
        let pairs: Vec<(Id, Id)> = v.iter().map(|a| {
            let b = v.iter().filter(|b| b.0 != a.0).max_by(|x, y| { let k = |b: &(Id, Bent, f32)| 1.0 - (b.2 - a.2).abs() + 0.5 * hash01(seed, &[a.0 as i64, b.0 as i64, 0x3A7E]); k(x).total_cmp(&k(y)) });
            (a.0, b.map_or(0, |b| b.0))
        }).collect();
        for (a, b) in pairs {
            if b == 0 || self.works.mills.at(l).and_then(|m| m.hand(a)).is_none_or(|h| h.ways.mate != 0 && v.iter().any(|x| x.0 == h.ways.mate)) { continue; }
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(a)) { h.ways.mate = b; }
            let t = self.p_mut(a).tie_mut(b, now);
            (t.like, t.trust, t.known) = (t.like.max(0.3), t.trust.max(0.25), t.known.max(0.5));
        }
        for (a, ..) in &v { for (b, ..) in &v { if a != b { let t = self.p_mut(*a).tie_mut(*b, now); t.known = t.known.max(0.35); if t.kin == crate::life::person::Kin::None { t.kin = crate::life::person::Kin::Colleague; } } } }
    }

    // ------------------------------------------------------------- the lever

    /// Whoever has the lever at a station: whose it is, if they are up to it and have not their hands full; else whoever sees to it besides. Nobody, if there is nobody.
    pub(in crate::life) fn has_the_lever(&self, l: Place, st: St, g: &Graph) -> Id {
        let Some(m) = self.works.mills.at(l) else { return 0 };
        if m.has_the_twelve() { let id = self.has_a_great_lever(l, st, g); if id != 0 { return id; } }
        let post = g.posts[st as usize].id;
        let make = post.split('.').next().unwrap_or(post);
        let now = self.clock.t;
        let free = |h: &super::Hand| {
            let q = self.p(h.id);
            // (whoever is in sight has to be near enough to lay a hand on it)
            let near = || !self.live.contains(&h.id) || self.lever_of(l, post).is_none_or(|x| (x.0 - Vec3::from(q.at)).length() < 8.0);
            q.alive() && q.wakeful() && h.ways.rests <= now && q.droid.as_deref().is_some_and(|d| d.able().hands > 0 && d.charge > 0.03) && !m.tasks.iter().any(|t| t.1.hands == h.id && t.0 != st) && near()
        };
        let own = m.crew.iter().find(|h| h.post == make && free(h));
        let also = || { let v = OPENINGS.iter().find(|o| o.post == make).map_or("", |o| o.also); m.crew.iter().find(|h| (h.post == v || OPENINGS.iter().any(|o| o.post == h.post && o.also == make)) && free(h)) };
        own.or_else(also).map_or(0, |h| h.id)
    }
    /// How they are about it just now, with that one in it: one of the staff, or whoever is built in there and runs it.
    pub(in crate::life) fn humour_of(&self, l: Place, who: Id, victim: Id) -> Humour {
        let Some(m) = self.works.mills.at(l) else { return Humour::default() };
        let haste = m.works.rules.haste;
        if who == 0 { return Humour { relish: 0.35 * (1.0 - m.works.rules.mercy), haste, ..Default::default() }; }
        // (whoever has come in from the street goes about it as they have turned the dial: `own_hands.rs`)
        if who == crate::life::person::PLAYER { return Humour { relish: self.works.mills.desks.dial, haste: 0.0, ..Default::default() }; }
        let q = self.p(who);
        let tie = q.tie(victim).map_or(0.0, |t| t.like).clamp(-1.0, 1.0);
        let guest = |f: i8| m.guests.iter().any(|v| v.there && v.floor == f && v.days >= 3);
        // (whoever is a part of a great house is what the body has made of them, and hungry or not)
        if let Some((bent, relish, fed, bored)) = self.humour_of_a_rider(l, who) {
            return Humour { bent, relish, haste: 0.5 * haste, bored, kind: 0.4 * tie, watched: self.works.mills.ear.stared(who), fed, ..Default::default() };
        }
        let Some(h) = m.hand(who) else {
            let (bent, relish) = takes_to_it(q);
            // (whoever is sore that day is quick about it, and whoever is glad takes their time)
            return Humour { bent, relish: (relish + 0.3 * (q.mood.joy - q.mood.fear)).clamp(0.0, 1.0), haste: (haste + 0.3 * q.mood.anger).min(1.0), bored: q.mood.boredom, kind: tie, ..Default::default() };
        };
        let charge = q.droid.as_deref().map_or(1.0, |d| d.charge);
        let w = &h.ways;
        let kind = (0.8 * tie + if w.keeps == victim && victim != 0 { 0.4 } else { 0.0 } - if (w.sick_of == victim || w.sore_at == victim) && victim != 0 { 0.8 } else { 0.0 }).clamp(-1.0, 1.0);
        let floor = h.at.and_then(|s| self.works.mills.plans.get(&l).and_then(|g| g.posts.get(s as usize)).map(|p| p.floor));
        // (in a great house it is not enough to be there: they do it more for whoever does not take their eyes off it, and are quick about it when somebody turns away)
        let (watched, fed) = if m.has_the_twelve() { (self.works.mills.ear.stared(who), w.fed) } else { (floor.is_some_and(guest), 0.5) };
        let haste = if m.has_the_twelve() && self.works.mills.ear.spurned(who) { (haste + 0.6).min(1.0) } else { haste };
        Humour { bent: w.bent, relish: h.relish, haste, bored: h.bored, tired: (1.0 - charge * 2.5).clamp(0.0, 1.0), kind, watched, fed }
    }
    /// Of all that a station could do now they take one: by what there is to be said for it, and by who they are. Of each: how much there is to be said for it, its word
    /// (`Choice::id`), and who would be in it.
    pub(in crate::life) fn picks_among(&self, l: Place, make: &str, last: &str, v: &[(f32, &str, Id)], hand: Id, r: &mut Rng) -> Option<usize> {
        if v.is_empty() { return None; }
        // ---- now and then she cannot. She stands there with her hand on it, for as long as it takes, and then she does
        if let Some(h) = self.works.mills.at(l).and_then(|m| m.hand(hand)).filter(|h| h.ways.bent == Bent::Soft && h.ways.sorry > 0.3) {
            let who = v[0].2;
            if who != 0 && self.p(who).wakeful() && r.chance(0.45 * h.ways.sorry) { return None; }
        }
        let w: Vec<f32> = v.iter().map(|(weight, option, who)| {
            let h = self.humour_of(l, hand, *who);
            // (nobody does the same twice running, if there is anything else)
            weight * h.leans(make, option) * if *option == last && v.len() > 1 { 0.45 } else { 1.0 }
        }).collect();
        Some(r.weighted(&w))
    }

    /// It is done. What that was like for whoever did it; and what they make of whoever it was done to.
    pub(in crate::life) fn has_done(&mut self, l: Place, hand: Id, victim: Id, make: &str, option: &str, awake: bool, r: &mut Rng) {
        let t = super::taste::taste(make, option);
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let great = m.has_the_twelve();
        let same = m.hand(hand).is_some_and(|h| h.bored > 0.0) && t.show <= 2;
        let Some(h) = m.hand_mut(hand) else { return };
        h.ways.done += 1;
        h.bored = (h.bored + if same { 0.03 } else { -0.05 - 0.02 * t.show.max(0) as f32 }).clamp(0.0, 1.0);
        let relish = h.relish;
        if awake {
            // (it grows on those who have a taste for it. It does not grow on her)
            if relish > 0.3 { h.relish = (h.relish + 0.0004 * t.cruel.max(0) as f32).min(1.0); }
            if h.ways.bent == Bent::Soft || relish < 0.2 { h.ways.sorry = (h.ways.sorry + (0.0025 + 0.0012 * t.cruel.max(0) as f32) * (1.0 - 2.0 * relish).max(0.0) * if h.ways.bent == Bent::Soft { 1.0 } else { 0.25 }).min(1.0); }
            // (in a great house whoever has taken a fancy to somebody has it to the end, on every floor)
            if h.ways.keeps == victim && !great { h.ways.keeps = 0; }
            if h.ways.sick_of == victim { h.ways.sick_of = 0; }
        }
        let bet = option == "bet";
        let mate = h.ways.mate;
        if bet {
            let won = r.chance(0.5);
            let d = if won { 1 } else { -1 };
            h.ways.up = h.ways.up.saturating_add(d);
            if let Some(o) = m.hand_mut(mate) { o.ways.up = o.ways.up.saturating_sub(d); }
        }
        // ---- a word over it, one time in three: to whoever has only just come, about whatever was on it, or that it is done
        let word = if bet { "won" } else if make == "hang" && awake { "welcome" } else { "done" };
        if r.chance(if bet { 0.8 } else { 0.34 }) { self.may_say(l, Voice::Staff, word, victim, hand, 500); }
        let q = self.p_mut(hand);
        if awake && relish > 0.4 { q.mood.add("joy", 0.02 * t.cruel.max(0) as f32 / 10.0); }
        if awake && relish < 0.15 { q.mood.add("sadness", 0.03); q.mood.add("shame", 0.03); }
        if victim != 0 && awake {
            let t = q.tie_mut(victim, now);
            t.known = (t.known + 0.05).min(1.0);
        }
    }
    /// Somebody has asked them for something, again. What they make of it is a matter of who they are.
    pub(in crate::life) fn is_begged(&mut self, l: Place, hand: Id, by: Id) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let n = m.inside(by).map_or(0, |i| i.begged);
        let Some(h) = m.hand_mut(hand) else { return };
        match h.ways.bent {
            Bent::Soft => h.ways.sorry = (h.ways.sorry + 0.004).min(1.0),
            // (one listens to that, and keeps them back a while, for they put it so well)
            Bent::Fond | Bent::Keen if n < 6 => { h.bored = (h.bored - 0.03).max(0.0); if h.ways.keeps == 0 && n >= 2 { h.ways.keeps = by; } }
            _ if n > 7 && h.ways.sick_of == 0 => h.ways.sick_of = by,
            _ => {}
        }
        let kind = matches!(h.ways.bent, Bent::Soft);
        let t = self.p_mut(hand).tie_mut(by, now);
        t.known = (t.known + 0.02).min(1.0);
        t.like = (t.like + if kind { 0.012 } else if n > 8 { -0.02 } else { 0.0 }).clamp(-1.0, 1.0);
    }
    /// Somebody has something to give for being let be: something that they know. Mostly it is noted, and changes nothing; now and then a letter on a docket is another
    /// one afterwards, and then their head is wanted.
    pub(in crate::life) fn is_offered(&mut self, l: Place, hand: Id, by: Id, r: &mut Rng) {
        let knows = self.what_they_know(by).is_some();
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(h) = m.hand(hand) else { return };
        let ear = match h.ways.bent { Bent::Exact => 0.05, Bent::Soft => 0.06, Bent::Keen => 0.02, Bent::Fond => 0.03, Bent::Sour => 0.01 };
        if !knows || !r.chance(ear) { return; }
        let Some(tok) = m.token_of(by) else { return };
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let d = &mut m.works.flow.tok_mut(tok).c.docket;
        if matches!(d.letter, Letter::B | Letter::C | Letter::D | Letter::A) && !d.begun {
            d.letter = Letter::H;
            m.inside_mut(by, now).hope = (m.inside_mut(by, now).hope + 0.3).min(1.0);
        }
    }

    // ------------------------------------------------------------- by night

    /// Once a night in every works: who is worn out, who is on the list, who has had enough of it; and somebody new, where somebody is missing.
    pub(in crate::life) fn the_crew_by_night(&mut self, l: Place) {
        let now = self.clock.t;
        let day = (now / DAY).floor() as i64;
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, day, 0xC4E1]));
        // ---- whoever is not there any more is not on the books
        let gone: Vec<Id> = self.works.mills.at(l).map_or(vec![], |m| m.crew.iter().map(|h| h.id).filter(|i| { let q = self.p(*i); !q.alive() || q.droid.as_deref().is_none_or(|d| d.firm != Some(l)) }).collect());
        for id in gone { self.leaves_the_crew(l, id); }
        let crew: Vec<(Id, Ways, f32)> = self.works.mills.at(l).map_or(vec![], |m| m.crew.iter().map(|h| (h.id, h.ways.clone(), h.relish)).collect());
        for (id, w, relish) in crew {
            if self.live.contains(&id) { continue; }
            // ---- the oil can, and the lamps, the other way about: they lie down in the same machines
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() { if d.charge < 0.5 { d.charge = 0.9; } if !d.on && !d.head.broken() { d.on = true; } }
            // ---- one arm sticks, and then it is an arm less. They are not mended: there are others
            let health = self.p(id).droid.as_deref().map_or(0.0, |d| if d.able().hands == 0 { 0.0 } else { d.health() });
            let tired = 1.0 - health;
            if w.listed > 0.0 {
                if now - w.listed > NOTICE * DAY { self.goes_up_the_line(l, id); continue; }
            } else if health < 0.34 || w.sorry > 0.97 || r.chance(0.0016 + 0.010 * (tired - 0.45).max(0.0)) {
                self.is_on_the_list(l, id);
            }
            if relish < 0.3 && w.sorry > 0.12 { self.has_had_enough(l, id, &w, &mut r); }
        }
        self.hires(l);
        self.a_night_for_those_who_ride(l);
        // ---- and whoever used to come every day, and does not any more
        if let Some(m) = self.works.mills.at_mut(l) { m.guests.retain(|g| day - g.day < 30 || g.freed + g.took > 0); }
    }
    /// Midnight in there. The fires do not go out, and nobody goes home; upstairs the shutters are down, and in a kitchen somewhere somebody cannot sleep.
    pub(in crate::life) fn a_night_at_the_mill(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        // (where nobody has been near yet nobody has been counted: `fitted`)
        let staffed = !m.unseen();
        let day = (self.clock.t / DAY).floor() as i64;
        self.by_other_dice(&[l.0 as i64, l.1 as i64, day, 0x417E], |s| {
            if staffed { s.the_crew_by_night(l); }
            s.thinks_better_of_it(l);
            // (one of the town two days out of three: more there are not)
            let mut r = Rng::new(hash(s.seed, &[l.0 as i64, l.1 as i64, day, 0x61BD]));
            if r.chance(0.7) { s.the_town_gives_one_up(l, false, &mut r); }
            s.a_day_in_the_store(l);
        });
    }
    fn leaves_the_crew(&mut self, l: Place, id: Id) {
        if let Some(m) = self.works.mills.at_mut(l) {
            m.crew.retain(|h| h.id != id);
            for h in &mut m.crew { if h.ways.mate == id { h.ways.mate = 0; } }
        }
    }
    /// They have read it. It is in alphabetical order, and there they are.
    pub(in crate::life) fn is_on_the_list(&mut self, l: Place, id: Id) {
        let now = self.clock.t;
        let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) else { return };
        if h.ways.listed > 0.0 { return; }
        h.ways.listed = now;
        let exact = h.ways.bent == Bent::Exact;
        let q = self.p_mut(id);
        q.mood.add("fear", if exact { 0.1 } else { 0.35 });
        q.need.safety = q.need.safety.min(0.35);
        q.note(now, "I am on the list. I have hung it up myself. It is in alphabetical order.", 0.9, vec![]);
    }
    /// The proper way round, this time. Those who stood beside them stand there.
    fn goes_up_the_line(&mut self, l: Place, id: Id) {
        self.leaves_the_crew(l, id);
        let mates: Vec<Id> = self.works.mills.at(l).map_or(vec![], |m| m.crew.iter().map(|h| h.id).collect());
        let (now, town) = (self.clock.t, l.0);
        for o in mates.into_iter().take(4) {
            let like = self.p(o).tie(id).map_or(0.0, |t| t.like);
            self.p_mut(o).remember(Memory { when: now, act: Deed::Hung, by: 0, to: id, place: town, feel: -0.2 - 0.6 * like.max(0.0), sure: 1.0, from: 0, note: String::new() });
        }
        self.sent_to_the_yard(id, 0, l);
    }
    /// It gathers. And one night there is so much of it that something has to be done; and then for a fortnight there is not, for she is afraid.
    fn has_had_enough(&mut self, l: Place, id: Id, w: &Ways, r: &mut Rng) {
        let now = self.clock.t;
        let nerve = self.p(id).nature().temper.neuro;
        let since = ((now - w.did) / DAY) as f32;
        let dares = 0.22 * w.sorry * w.sorry * (1.0 - (-since / 9.0).exp()) * (1.25 - nerve).max(0.3);
        if !r.chance(dares) { return; }
        let Some(m) = self.works.mills.at(l) else { return };
        // ---- for whom: whoever she has got to know, or whoever still thinks that somebody may come
        let mut v: Vec<(f32, Id)> = m.souls().filter(|s| { let q = self.p(s.1); q.wakeful() && !self.live.contains(&s.1) && m.works.flow.get(s.0).is_some_and(|t| t.c.docket.framed) }).map(|s| {
            let i = m.inside(s.1);
            (0.2 + self.p(id).tie(s.1).map_or(0.0, |t| t.known + t.like.max(0.0)) + i.map_or(0.3, |i| i.hope), s.1)
        }).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        v.truncate(6);
        if v.is_empty() { return; }
        let who = v[r.weighted(&v.iter().map(|x| x.0).collect::<Vec<_>>())].1;
        let watched = m.crew.iter().filter(|h| h.id != id && h.relish > 0.4).count() as f32;
        let what = [Mercy::Whisper, Mercy::Cuff, Mercy::Zinc, Mercy::Word, Mercy::Door][r.weighted(&[1.0, 0.8, 0.7, 0.8, 0.35])];
        self.does_her_a_kindness(l, id, who, what);
        let caught = r.chance((0.05 + 0.02 * watched) * if what == Mercy::Door { 2.0 } else { 1.0 });
        if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) {
            (h.ways.did, h.ways.sorry) = (now, h.ways.sorry * 0.35);
            h.ways.helped = h.ways.helped.saturating_add(1);
        }
        let name = self.p(who).given.clone();
        let q = self.p_mut(id);
        q.mood.add("fear", 0.35);
        q.note(now, format!("{} {name}. Nobody has seen. I do not know if that is kind.", match what { Mercy::Whisper => "I told", Mercy::Cuff => "I did not shut it for", Mercy::Zinc => "I wrote a K on the zinc of", Mercy::Word => "I sent word about", Mercy::Door => "I left the small door for" }), 0.85, vec![who]);
        if caught { self.is_on_the_list(l, id); }
    }
    /// One of the few things that somebody can do who works there.
    pub(in crate::life) fn does_her_a_kindness(&mut self, l: Place, hand: Id, who: Id, what: Mercy) {
        let now = self.clock.t;
        let dear = self.dearest_of(who, l);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let tok = m.token_of(who);
        let i = m.inside_mut(who, now);
        i.hope = (i.hope + 0.35).min(1.0);
        i.gone = (i.gone - 0.2).max(0.0);
        match what {
            Mercy::Whisper => i.whispered = true,
            Mercy::Cuff => { i.whispered = true; i.cuff = 1.0; self.may_say(l, Voice::Staff, "loosens", who, hand, 200); }
            // the house goes by the zinc, and never by the face
            Mercy::Zinc => if let Some(t) = tok {
                let d = &mut m.works.flow.tok_mut(t).c.docket;
                if !d.begun { d.letter = Letter::K; }
                if let Some(t) = m.lots.iter_mut().rev().find(|t| t.who == who) { t.kept = now + 14.0 * DAY; }
            },
            Mercy::Word => {
                i.word = Word::Taken;
                if dear != 0 { self.hears_where_they_are(dear, who, l, hand); }
            }
            Mercy::Door => { self.gets_out(l, who, hand); }
        }
        let t = self.p_mut(who).tie_mut(hand, now);
        (t.like, t.trust, t.known) = ((t.like + 0.4).min(1.0), (t.trust + 0.4).min(1.0), t.known.max(0.4));
    }
    /// Somebody has been told where one of theirs is, and may yet go and fetch them. (Whoever is not grown is told nothing.)
    pub(in crate::life) fn hears_where_they_are(&mut self, who: Id, whom: Id, l: Place, from: Id) {
        if who == 0 || !self.p(who).alive() { return; }
        let now = self.clock.t;
        self.p_mut(who).remember(Memory { when: now, act: Deed::Hung, by: 0, to: whom, place: l.0, feel: -0.6, sure: 0.9, from, note: String::new() });
        let q = self.p(who);
        if who == PLAYER || q.made() || !q.adult(&self.clock) || q.town != l.0 || self.is_away(who) { return; }
        let like = q.tie(whom).map_or(0.0, |t| t.like);
        if like < 0.05 || self.works.wants.get(&who).is_some_and(|w| w.aim == Aim::Fetch) { return; }
        self.works.wants.insert(who, Want { aim: Aim::Fetch, whom, seat: None, much: (0.62 + 0.4 * like).min(1.0), coins: 0.0, since: now, tried: 0 });
    }

    // ------------------------------------------------------------- whoever comes down to look

    /// They have been seen there today.
    pub(in crate::life) fn is_seen_there(&mut self, l: Place, who: Id, floor: i8) {
        let day = (self.clock.t / DAY).floor() as i64;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let house = m.house;
        let g = m.guest_mut(who);
        if g.day != day || g.days == 0 { g.days = g.days.saturating_add(1); g.day = day; }
        (g.there, g.floor) = (true, floor);
        let k = bloom_mill::plan::floors(house).iter().position(|f| *f == floor);
        if let Some(k) = k { g.knows |= 1 << k; }
    }
    /// They have let somebody down, and those who work there know it.
    pub(in crate::life) fn has_let_one_down(&mut self, l: Place, who: Id, whom: Id) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.guest_mut(who).freed += 1;
        let v: Vec<(Id, f32)> = m.crew.iter().map(|h| (h.id, h.relish)).collect();
        for (h, relish) in v {
            let t = self.p_mut(h).tie_mut(who, now);
            t.known = (t.known + 0.2).min(1.0);
            let d = if relish < 0.2 { 0.35 } else { -0.35 * relish };
            (t.like, t.trust) = ((t.like + d).clamp(-1.0, 1.0), (t.trust + d).clamp(-1.0, 1.0));
        }
        if let Some(q) = self.people.get_mut(whom as usize).filter(|q| q.alive()) {
            let t = q.tie_mut(who, now);
            (t.like, t.trust) = ((t.like + 0.6).min(1.0), (t.trust + 0.6).min(1.0));
        }
    }
}
/// What somebody can do for somebody there who only works there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mercy {
    /// tell them which hook does not lock, and where the small door is
    Whisper,
    /// not shut a cuff
    Cuff,
    /// write a K on the zinc
    Zinc,
    /// send word to somebody
    Word,
    /// leave the small door open, and look the other way
    Door,
}

// ---------------------------------------------------------------------------------------- between one job and the next

impl Society {
    /// Five seconds have gone by in there: for one in so many of those who work there it is their turn to do something besides.
    pub(in crate::life) fn those_who_work(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let beat = m.works.flow.now / bloom_mill::flow::BEAT;
        let turn: Vec<Id> = m.crew.iter().filter(|h| (h.id as u64 * 7 + beat) % 11 == 0).map(|h| h.id).collect();
        for id in turn {
            let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, id as i64, beat as i64, 0xC4E5]));
            if self.a_moment_of_the_twelve(l, g, id, &mut r) { continue; }
            self.a_moment_of(l, g, id, &mut r);
        }
    }
    fn a_moment_of(&mut self, l: Place, g: &Graph, id: Id, r: &mut Rng) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(h) = m.hand(id).cloned() else { return };
        if !self.p(id).wakeful() { return; }
        // ---- where they are: at whichever lever they have; else at their own
        let has = m.tasks.iter().find(|t| t.1.hands == id).map(|t| t.0);
        let own = g.find(&h.post);
        let at = has.or(own);
        if h.at != at {
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.at = at; }
            // (off to the other one. Whoever is in sight goes there on their own feet)
            if !self.live.contains(&id) { self.stands_at_the_lever(l, id); }
        }
        let Some(st) = at else { return };
        let charge = self.p(id).droid.as_deref().map_or(1.0, |d| d.charge);
        if charge < 0.16 && has.is_none() && h.ways.rests <= now {
            // (four minutes, lying down. The lamps, the other way about)
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.ways.rests = now + 100.0; }
            if let Some(d) = self.p_mut(id).droid.as_deref_mut() { d.charge = (d.charge + 0.75).min(1.0); }
            self.may_say(l, Voice::Staff, "tired", 0, id, 400);
            return;
        }
        let Some(m) = self.works.mills.at(l) else { return };
        let floor = g.posts[st as usize].floor;
        let mate = (h.ways.mate != 0 && m.hand(h.ways.mate).and_then(|o| o.at).is_some_and(|s| g.posts.get(s as usize).is_some_and(|p| p.floor == floor)) && self.p(h.ways.mate).wakeful()) as u8 as f32;
        let guest = m.guests.iter().find(|v| v.there && v.floor == floor).cloned();
        // whoever hangs on that floor, and is awake: those who are next at their station before the others
        let mut near: Vec<(f32, Id)> = m.works.flow.toks.iter().filter_map(|t| { let who = t.c.who()?; let on = match t.at { bloom_mill::flow::Where::On(w) => g.ways[w as usize].floor == floor && matches!(g.ways[w as usize].kind, bloom_mill::flow::Kind::Rail | bloom_mill::flow::Kind::Cups), _ => false }; (on && self.p(who).wakeful()).then(|| (if t.to == Some(st) { 3.0 } else { 1.0 }, who)) }).collect();
        near.truncate(12);
        let victim = if near.is_empty() { 0 } else { near[r.weighted(&near.iter().map(|n| n.0).collect::<Vec<_>>())].1 };
        let begged = m.inside(victim).is_some_and(|i| i.last == Some(super::victims::Does::Pleads) || i.last == Some(super::victims::Does::Bargains));
        let limp = m.inside(victim).is_some_and(|i| i.gone > 0.6);
        let v = victim != 0 && has.is_none();
        let b = |x: [f32; 5]| x[h.ways.bent as usize];
        let busy = has.is_some();
        let w = [
            ("tells", if v && !begged && !limp { b([0.6, 1.1, 0.12, 0.35, 1.0]) } else { 0.0 }),
            ("begged", if v && begged { b([1.0, 1.4, 1.0, 1.2, 1.4]) } else { 0.0 }),
            ("limp", if v && limp { 0.7 } else { 0.0 }),
            ("mates", if busy { 0.1 } else { mate * b([0.5, 0.7, 0.5, 0.35, 0.9]) }),
            ("worn", if h.ways.listed > 0.0 { 1.4 } else { 0.0 }),
            ("tired", if charge < 0.3 { 0.8 } else { 0.0 }),
            ("hurry", if busy { m.works.rules.haste * 0.5 } else { 0.0 }),
            ("you", if guest.as_ref().is_some_and(|g| g.freed == 0 && g.days < 3) { 1.3 } else { 0.0 }),
            ("regular", if guest.as_ref().is_some_and(|g| g.freed == 0 && g.days >= 3) { 1.3 } else { 0.0 }),
            ("freer", if guest.as_ref().is_some_and(|g| g.freed > 0) { 1.8 } else { 0.0 }),
            ("", 0.7 + 0.5 * h.bored),
        ];
        let k = w[r.weighted(&w.map(|x| x.1))].0;
        match k {
            "" => { if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.bored = (h.bored + 0.01).min(1.0); } return; }
            "tells" => {
                // now they know it, whether they wanted to or not
                let next = m.token_of(victim).and_then(|t| m.works.flow.get(t)).and_then(|t| t.to).and_then(|s| g.posts.get(s as usize)).and_then(|p| super::victims::clip(p.make));
                let kind = h.ways.bent == Bent::Soft;
                if let Some(i) = self.works.mills.at_mut(l).map(|m| m.inside_mut(victim, now)) {
                    if let Some(n) = next { (i.ahead, i.sure) = (Some(n), 0.9); }
                    i.hope = (i.hope + if kind { 0.02 } else { -0.03 }).clamp(0.0, 1.0);
                }
                self.p_mut(victim).mood.add("fear", if kind { -0.05 } else { 0.05 });
            }
            "mates" => {
                let mate = h.ways.mate;
                for (a, b) in [(id, mate), (mate, id)] { let t = self.p_mut(a).tie_mut(b, now); t.like = (t.like + 0.004).min(0.9); t.known = (t.known + 0.004).min(1.0); }
                let q = self.p_mut(id);
                q.need.company = (q.need.company + 0.05).min(1.0);
                if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.bored = (h.bored - 0.04).max(0.0); }
            }
            _ => {}
        }
        // ---- and they go over there: to somebody who hangs there, to look up into the face; or to stand beside whoever they get on with
        let over = match k { "tells" | "begged" | "limp" => victim, "mates" => h.ways.mate, _ => 0 };
        if over != 0 && has.is_none() {
            let until = now + 11.0 + 14.0 * r.f32() as f64;
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.ways.by = (over, until); }
        }
        self.may_say(l, Voice::Staff, k, victim, id, 300);
        if k == "begged" { self.is_begged(l, id, victim); }
    }
    /// She has asked to do the straps, in the gills, where nobody can hear them; and now and then she says something.
    pub(in crate::life) fn in_the_noise_of_the_water(&mut self, l: Place, victim: Id) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(h) = m.crew.iter().find(|h| h.ways.bent == Bent::Soft && h.ways.rests <= now && self.p(h.id).wakeful()).cloned() else { return };
        if !self.p(victim).wakeful() || m.inside(victim).is_some_and(|i| i.whispered) { return; }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, victim as i64, 0x9111]));
        // (one in five, and one in three when it has gathered in her. The others only hear the water)
        if !r.chance(0.10 + 0.25 * h.ways.sorry) { return; }
        self.may_say(l, Voice::Staff, "gills", victim, h.id, 2_500);
        if r.chance(0.35) { self.does_her_a_kindness(l, h.id, victim, Mercy::Whisper); }
    }
    /// A coat has come off somebody, and it is a good one; and nobody has written it down yet.
    pub(in crate::life) fn keeps_the_coat(&mut self, l: Place, hand: Id, lot: u32, goods: &mut Vec<Stack>) {
        let Some(h) = self.works.mills.at(l).and_then(|m| m.hand(hand)).cloned() else { return };
        let odds = match h.ways.bent { Bent::Fond => 0.10, Bent::Sour => 0.08, Bent::Keen => 0.09, Bent::Soft => 0.05, Bent::Exact => 0.0 };
        let mut r = Rng::new(hash(self.seed, &[hand as i64, lot as i64, 0xC0A7]));
        let Some(k) = goods.iter().position(|s| s.wear.as_ref().is_some_and(|w| matches!(w.slot(), Slot::Jacket | Slot::Hat))) else { return };
        if !r.chance(odds) { return; }
        let Some(w) = goods.remove(k).wear else { return };
        let now = self.clock.t;
        let slot = w.slot();
        // (whatever they had on there goes where everything goes)
        let old: Vec<_> = { let q = self.p_mut(hand); let (a, b): (Vec<_>, Vec<_>) = std::mem::take(&mut q.wear.items).into_iter().partition(|g| g.slot() == slot); q.wear.items = b; q.wear.items.push(w); a };
        goods.extend(old.into_iter().map(Stack::garment));
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.lots.iter_mut().rev().find(|t| t.no == lot && lot != 0)) { t.steps.push((now, super::Step::Missing)); }
        self.may_say(l, Voice::Staff, "coat", 0, hand, 600);
        if self.live.contains(&hand) { self.works.touched.push(hand); }
    }

    /// Where whoever has the lever of a station stands, where the face is of whoever is in it, and which way one looks from there.
    /// (`lives::every_lever_can_be_got_at` says where one could stand, if there is a pillar now where somebody stood.)
    pub(in crate::life) fn lever_of(&self, l: Place, post: &str) -> Option<(Vec3, Vec3, f32)> {
        let lot = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
        let h = layout(self.works.mills.at(l)?.house);
        let q = h.machine(post).or_else(|| h.machines.iter().find(|q| q.make == post))?;
        let room = in_the_world(&lot.stand);
        let house = self.works.mills.at(l)?.house;
        let foot = BESIDE.iter().find(|b| b.0 == house && b.1 == q.id).map_or(q.beside(), |b| q.spot([b.2[0], 0.0, b.2[1]]));
        let (at, face) = (room.transform_point3(foot), room.transform_point3(q.spot([0.0, 1.75, -0.85])));
        Some((at, face, yaw_of(face - at)))
    }
    /// The station that one of them is at: whichever lever they have, or their own.
    fn is_at(&self, l: Place, id: Id) -> Option<&'static str> {
        let m = self.works.mills.at(l)?;
        let h = m.hand(id)?;
        let house = layout(m.house);
        if let Some(d) = m.duty_of(h) { if d.levers.is_empty() || super::staff::is_being_mended(m.house, d.post, self.clock.t) { return None; } }
        h.at.and_then(|s| house.machines.get(s as usize)).or_else(|| house.machine(m.duty_of(h).and_then(|d| d.levers.first().copied()).unwrap_or(&h.post))).map(|q| q.id)
    }
    /// They stand there from now on, by the books.
    pub(super) fn stands_at_the_lever(&mut self, l: Place, id: Id) {
        let Some((at, yaw)) = self.is_at(l, id).and_then(|p| self.lever_of(l, p)).map(|x| (x.0, x.2)).or_else(|| self.stands_there(l, id)) else { return };
        let q = &mut self.people[id as usize];
        (q.at, q.yaw) = (at.into(), yaw);
        if let Some(e) = &mut self.errands[id as usize] { (e.from, e.to) = (at.into(), at.into()); }
    }
    /// Whoever works there is there. The fires do not go out, and nobody goes home: for an hour or so at a time they are at whichever lever they have. True, if that is what they do.
    /// (They are not among those who are in the shop upstairs, and nobody meets them there.)
    pub(in crate::life) fn is_at_the_lever(&mut self, id: Id) -> bool {
        let Some(l) = self.works_there(id) else { return false };
        if self.p(id).follows == PLAYER { return false; }
        let Some((at, yaw)) = self.is_at(l, id).and_then(|p| self.lever_of(l, p)).map(|x| (x.0, x.2)).or_else(|| self.stands_there(l, id)) else { return false };
        let now = self.clock.t;
        let long = 45.0 + 60.0 * hash01(self.seed, &[id as i64, (now * 4.0) as i64, 0x1E7E]) as f64;
        let live = self.live.contains(&id);
        let q = &mut self.people[id as usize];
        if !live { (q.at, q.yaw) = (at.into(), yaw); }
        let from = q.at;
        self.set(id, Errand { goal: Goal::Work, lot: None, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + long, from, to: at.into(), why: "there is a lever".into(), task: 0, haste: false });
        true
    }
}

// ---------------------------------------------------------------------------------------- where it can be seen

impl Stage {
    /// Somebody who works there is at their post: they pull the lever when it is time, and after that it is a matter of who they are. One comes nearer, to see the face. One
    /// writes it down. One looks at the clock. And one turns round, with her hands before her eyes, and stays there until it is over.
    pub(in crate::life) fn at_the_lever(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        use Bent::*;
        let l = self.soc.works_there(a.id)?;
        self.soc.p_mut(a.id).at = a.pos.into();
        // (those of a great house have a way of their own: `staff_seen.rs`)
        if let Some((l, kind)) = self.soc.is_one_of_the_twelve(a.id) { return self.one_of_the_twelve(a, l, kind, dt); }
        let now = self.soc.clock.t;
        let m = self.soc.works.mills.at(l)?;
        let h = m.hand(a.id)?.clone();
        let g = self.soc.works.mills.plans.get(&l)?.clone();
        let st = h.at.or(g.find(&h.post))?;
        let (stand, face, yaw) = self.soc.lever_of(l, g.posts.get(st as usize)?.id)?;
        let run = m.works.flow.posts.get(st as usize)?.run.as_ref();
        let mine = m.tasks.iter().any(|t| t.0 == st && t.1.hands == a.id);
        let into = run.map(|r| r.t as f32 / 1000.0).filter(|_| mine);
        let left = run.map_or(0.0, |r| (r.long.saturating_sub(r.t)) as f32 / 1000.0);
        let who = run.and_then(|r| r.toks.first().copied()).and_then(|t| m.works.flow.get(t)).and_then(|t| t.c.who()).unwrap_or(0);
        let awake = who != 0 && self.soc.p(who).wakeful();
        // (somebody stands at the gate: then it is not the time to go and see anybody)
        let waits = !m.works.flow.at_door(&g, st).is_empty();
        a.hold = [0; 2];
        // ---- somebody is loose (and what has been begun goes on without them, once the lever is down)
        if let Some(v) = Some(()).filter(|_| into.is_none_or(|t| t > 2.4) || h.ways.bent == Keen).and_then(|_| self.goes_after(a, l, &h.ways, h.relish, dt)) { return Some(v); }
        if h.ways.rests > now {
            // ---- four minutes, on their feet, with their back to the wall; and there is nobody in
            if let Some(v) = self.walks_to(a, stand, 0.5, dt) { return Some(v); }
            self.turn(a, yaw + std::f32::consts::PI, dt);
            (a.act, a.tgt, a.rate) = (Act::Charge, None, 1.0);
            return Some(Vec3::ZERO);
        }
        let over = Some(h.ways.by).filter(|b| b.0 != 0 && b.1 > now && into.is_none() && !waits).map(|b| b.0);
        if let Some(v) = over.and_then(|o| self.goes_across_to(a, l, &h, o, stand, dt)) { return Some(v); }
        let near = into.is_some_and(|t| t > 2.4) && left > 2.0 && awake && matches!(h.ways.bent, Fond | Keen) && h.relish > 0.4;
        if let Some(v) = self.walks_to(a, if near { stand + (face - stand).with_y(0.0) * 0.46 } else { stand }, 0.4, dt) { return Some(v); }
        match into {
            // ---- the lever
            Some(t) if t < 2.4 => {
                self.turn(a, yaw, dt);
                (a.act, a.tgt, a.rate) = (Act::Operate, Some(stand + dir_of(yaw) * 0.75 + Vec3::Y * 1.05), 1.0);
                a.sub = 0.0;
            }
            Some(_) => {
                let away = h.ways.bent == Soft && h.relish < 0.2;
                self.turn(a, if away { yaw + std::f32::consts::PI * 0.8 } else { yaw_of(face - a.pos) }, dt);
                if !away { a.focus = Focus { at: face, who, pull: 1.2, until: self.time + 0.4 }; }
                if a.sub <= 0.0 {
                    let v: &[Act] = match h.ways.bent {
                        Fond => &[Act::Behold, Act::Behold, Act::None, Act::Think, Act::HandsOnHips, Act::Explain],
                        Keen => &[Act::Clap, Act::Giggle, Act::Bounce, Act::None, Act::Point, Act::Laugh],
                        Exact => &[Act::Write, Act::Write, Act::Nod, Act::None, Act::CrossArms],
                        Sour => &[Act::CrossArms, Act::HandOnHip, Act::CheckNails, Act::Slouch, Act::Tap],
                        Soft => &[Act::HideFace, Act::HugSelf, Act::Wring, Act::HoldHead, Act::HideFace],
                    };
                    a.act = *a.rng.pick(v);
                    a.tgt = matches!(a.act, Act::Write | Act::Point).then_some(if a.act == Act::Point { face } else { a.pos + dir_of(a.yaw) * 0.4 + Vec3::Y * 1.1 });
                    (a.sub, a.rate) = (a.rng.range(2.2, 6.0), if h.ways.bent == Keen { 1.25 } else { a.rng.range(0.8, 1.05) });
                }
            }
            None => self.has_nothing_to_do(a, &h, stand, yaw, dt),
        }
        Some(Vec3::ZERO)
    }
    /// As far as there, on foot. Nothing: they are there, or there is no way.
    pub(super) fn walks_to(&mut self, a: &mut Live, to: Vec3, ok: f32, dt: f32) -> Option<Vec3> {
        if (a.pos - to).with_y(0.0).length() > ok && (a.act != Act::None || (a.pos - to).length() > ok + 0.25) {
            if let Reach::Going(v) = self.go(a, to, ok, Pace::Walk, dt) {
                (a.act, a.tgt) = (Act::None, None);
                return Some(v);
            }
        }
        a.halt();
        None
    }
    /// Over to somebody. One stands under them, and looks up into the face, and they cannot look anywhere else for long; or beside whoever one gets on with, and it is Tuesday.
    pub(super) fn goes_across_to(&mut self, a: &mut Live, l: Place, h: &super::Hand, who: Id, stand: Vec3, dt: f32) -> Option<Vec3> {
        use Bent::*;
        let (pos, eye) = self.get(who).map(|o| (o.pos, o.eye()))?;
        let mate = who == h.ways.mate;
        // (as far as the ends of their own floor, and no farther)
        if (pos - stand).with_y(0.0).length() > 15.0 || !(-1.5..5.5).contains(&(pos.y - stand.y)) { return None; }
        let to = if mate { pos + (a.pos - pos).with_y(0.0).normalize_or(Vec3::X) * 1.25 } else {
            // (they are moving. One goes along with them, a few steps at a time)
            let c = [(pos.x / 1.6).round() as i32, (pos.z / 1.6).round() as i32];
            let had = self.soc.works.mills.ear.walks.iter().find(|w| w.0 == a.id && w.1 == c).map(|w| w.2);
            let at = match had {
                Some(at) => at,
                None => {
                    let to = Vec3::new(c[0] as f32 * 1.6, stand.y, c[1] as f32 * 1.6);
                    let at = self.step_off(to, 3, |q| (q - to).length() + if (q.y - stand.y).abs() > 0.8 { 50.0 } else { 0.0 }).filter(|q| (q.y - stand.y).abs() < 0.8);
                    let w = &mut self.soc.works.mills.ear.walks;
                    w.retain(|w| w.0 != a.id);
                    w.push((a.id, c, at));
                    at
                }
            };
            at?
        };
        let _ = l;
        if let Some(v) = self.walks_to(a, to, if mate { 0.7 } else { 0.9 }, dt) { return Some(v); }
        self.turn(a, yaw_of(eye - a.pos), dt);
        a.focus = Focus { at: eye, who, pull: 1.6, until: self.time + 0.4 };
        if a.sub <= 0.0 {
            let v: &[Act] = match (mate, h.ways.bent) {
                (true, Keen) => &[Act::Giggle, Act::Laugh, Act::Gesture, Act::Bounce],
                (true, Fond) => &[Act::Gesture, Act::Explain, Act::Nod, Act::Giggle],
                (true, Sour) => &[Act::Shrug, Act::CrossArms, Act::None, Act::Sigh],
                (true, _) => &[Act::Nod, Act::Gesture, Act::None, Act::Explain],
                (_, Fond) => &[Act::Behold, Act::Behold, Act::None, Act::Explain],
                (_, Keen) => &[Act::Point, Act::Clap, Act::Wave, Act::Giggle],
                (_, Exact) => &[Act::Write, Act::Write, Act::Nod],
                (_, Sour) => &[Act::CrossArms, Act::HandOnHip, Act::ShakeHead],
                (_, Soft) => &[Act::Wring, Act::HugSelf, Act::None, Act::Nod],
            };
            a.act = *a.rng.pick(v);
            a.tgt = matches!(a.act, Act::Write | Act::Point).then_some(if a.act == Act::Write { a.pos + dir_of(a.yaw) * 0.4 + Vec3::Y * 1.1 } else { eye });
            (a.sub, a.rate) = (a.rng.range(2.0, 5.0), a.rng.range(0.85, 1.1));
        }
        Some(Vec3::ZERO)
    }
    /// Nothing to do, and it does not suit them. Whoever has come up behind them with a coat on is looked at.
    fn has_nothing_to_do(&mut self, a: &mut Live, h: &super::Hand, stand: Vec3, yaw: f32, dt: f32) {
        use Bent::*;
        let guest = self.near(a.pos, 4.6).filter(|s| s.id != a.id && s.made.is_none() && !s.down).min_by(|x, y| (x.pos - a.pos).length().total_cmp(&(y.pos - a.pos).length())).map(|s| (s.id, s.eye));
        if let Some((id, eye)) = guest.filter(|_| h.ways.bent != Sour) {
            self.turn(a, yaw_of(eye - a.pos), dt * 0.7);
            a.focus = Focus { at: eye, who: id, pull: 1.4, until: self.time + 0.4 };
        } else {
            self.turn(a, yaw + 0.5 * (self.time * 0.05 + a.id as f32).sin(), dt * 0.4);
        }
        if a.sub > 0.0 { return; }
        let v: &[Act] = match h.ways.bent {
            // (whoever is on the list has read it)
            _ if h.ways.listed > 0.0 => &[Act::Droop, Act::SeeHand, Act::Wring, Act::HugSelf, Act::None],
            // (and what only this one does, all of them: `anim::habit`)
            Fond => &[Act::None, Act::None, Act::Scrub, Act::Dust, Act::Preen, Act::Own, Act::Own],
            Keen => &[Act::Tap, Act::Fidget, Act::LookAround, Act::Bounce, Act::None, Act::Own, Act::Own],
            Exact => &[Act::Write, Act::None, Act::WristRound, Act::SelfTest, Act::LookAround, Act::Own, Act::Own],
            Sour => &[Act::Slouch, Act::CrossArms, Act::RubNeck, Act::Sigh, Act::None, Act::Own, Act::Own],
            Soft => &[Act::Wring, Act::HugSelf, Act::None, Act::SeeHand, Act::Droop, Act::Own, Act::Own],
        };
        a.act = *a.rng.pick(v);
        a.tgt = matches!(a.act, Act::Scrub | Act::Write | Act::Dust).then_some(stand + dir_of(yaw) * 0.75 + Vec3::Y * 1.0);
        (a.sub, a.rate) = (a.rng.range(4.0, 11.0), 1.0);
    }
    /// Whoever is there and does not work there is watched: what they have under their coat, and what they do to a catch.
    pub(in crate::life) fn at_the_levers(&mut self, l: Place, _g: &Graph, dt: f32) {
        // ---- something is going up the stairs that has a number on it, and has not been paid for
        let Some(m) = self.soc.works.mills.at(l) else { return };
        if self.soc.works.mills.ear.floor.is_none_or(|f| f >= 0) || !self.you.here { return; }
        let took = m.guest(PLAYER).map_or(0, |g| g.took);
        let carries = self.soc.p(PLAYER).bag.iter().filter(|s| s.lump.as_deref().is_some_and(|x| m.off.iter().any(|o| o.0 == x.limb.seed) && s.owner == 0 && !s.locked())).count();
        let _ = (took, dt);
        if carries == 0 { return; }
        let eye = self.you.eye;
        let saw = m.crew.iter().filter(|h| h.relish > 0.2).map(|h| h.id).filter(|i| self.get(*i).is_some_and(|a| { let d = eye - a.eye(); d.length() < 7.0 && dir_of(a.yaw).dot(d.normalize_or_zero()) > 0.3 && a.react.is_none() })).min();
        let Some(h) = saw else { return };
        let mut r = Rng::new(hash(self.soc.seed, &[h as i64, (self.time * 2.0) as i64, 0x7EEF]));
        if !r.chance(dt * 0.5) { return; }
        self.soc.may_say(l, Voice::Staff, "thief", 0, h, 0);
        if let Some(m) = self.soc.works.mills.at_mut(l) { m.guest_mut(PLAYER).took = m.guest_mut(PLAYER).took.saturating_add(1); }
        let me = self.you.pos;
        if let Some(a) = self.get_mut(h) { a.react = React::Gawk { at: me, who: PLAYER, t: 5.0 }; a.play(Act::Point, 2.0); }
    }
}
