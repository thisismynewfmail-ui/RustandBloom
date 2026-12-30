//! What one does with them, and what they do by themselves while one has them.
//!
//! There is one button for whatever is in the hand, and behind it, for all of them, one door (`Stage::uses_a_ware`): a lantern opens, half shuts, shuts; a brolly goes up; a lodestar turns to the
//! next person she has met, or to whoever one is looking at; a valuer looks at what is held up to her; a hand with a needle sews; a hand with bits in its fingers sees to a lock.
//!
//! And twice a second whoever is in the hand of the player, or on their head, looks about for themselves (`Stage::they_see_to_it`): who hides, who follows, who draws. What the others do for whoever has
//! them stands where the world asks (`helps.rs`).

use super::acts::UNWILLING;
use super::helps::{measure, At};
use super::wares::{ease, ware, Does};
use super::*;
use crate::anim::clip::Act;
use crate::life::hands::{Aim, Then, Verb};
use crate::life::item::{self, Med, Skill, What, BROLLY, HAND_LANTERN, LATCHKEY, LODESTAR, STITCH, VALUER, WALKING_STICK};
use crate::life::live::{dir_of, wrap, Live, React};
use crate::life::mind::Goal;
use crate::life::plaint::Cue;
use crate::anim::Stance;
use crate::life::stage::{Event, Noise, Plea, Stage};
use crate::life::talk::compass;
use crate::life::tidings::Tone;
use crate::time::HOUR;
use crate::world::block;
use glam::Vec3;

/// What came of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Used {
    pub say: String,
    /// what one's hands are doing meanwhile, and for how long
    pub act: Option<(Act, f32)>,
    /// something that one has on does not look as it did
    pub worn: bool,
}
impl Used {
    fn says(s: impl Into<String>) -> Used {
        Used { say: s.into(), ..Used::default() }
    }
}

/// Which way a lodestar points, for whoever has it in their hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Points {
    pub to: Id,
    /// as `Live::yaw`: which way that is; and how far, as far as she knows, metres
    pub yaw: f32,
    pub far: f32,
    /// she points somewhere else, and her pupil is as small as a pin
    pub lies: bool,
    /// they are asleep, and it is quite still
    pub still: bool,
}

impl Society {
    /// Whom she can be asked for: whoever gave her up first, and then whoever she has met, those she knows best before the others. Nobody who is not grown is ever looked for.
    pub fn could_be_looked_for(&self, no: u32) -> Vec<Id> {
        let Some(w) = self.page(no).filter(|w| w.who != 0) else { return vec![] };
        let ok = |i: Id| i != w.who && i != PLAYER && self.people.get(i as usize).is_some_and(|q| q.alive()) && !self.too_young(i);
        let mut v: Vec<(f32, Id)> = self.p(w.who).ties.iter().filter(|t| t.known > 0.05 && ok(t.who) && t.who != w.by).map(|t| (t.known, t.who)).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        (w.by != 0 && ok(w.by)).then_some(w.by).into_iter().chain(v.into_iter().take(12).map(|q| q.1)).collect()
    }
    /// Are they in bed, as far as anybody can tell from here?
    fn is_abed(&self, id: Id) -> bool {
        self.errands.get(id as usize).and_then(|e| e.as_ref()).is_some_and(|e| e.goal == Goal::Sleep && self.clock.t >= e.arrive && self.clock.t < e.until)
    }
    /// Whoever saw a hand of theirs open the door has had the lock changed by now, and has paid for it.
    pub(super) fn locks_are_changed(&mut self) {
        let now = self.clock.t;
        let mut done: Vec<Place> = vec![];
        for w in self.wrought.values_mut().filter(|w| !w.barred.is_empty()) {
            let v: Vec<Place> = w.barred.iter().filter(|b| b.1 <= now).map(|b| b.0).collect();
            w.barred.retain(|b| b.1 > now);
            w.opens.retain(|l| !v.contains(l));
            done.extend(v);
        }
        let fee = ware("latchkey").map_or(6.0, |w| w.num("lock fee"));
        for l in done {
            if let Some(p) = self.people.iter_mut().skip(2).find(|p| p.died.is_none() && p.home.is_some_and(|h| (h.town, h.lot) == l) && p.coins >= fee) { p.coins -= fee }
        }
    }
    /// Does it stand before a door that it has opened for years? Then the hand opens, a step too early.
    pub fn before_its_door(&self, no: u32, at: [f32; 3]) -> bool {
        self.page(no).is_some_and(|w| w.opens.iter().any(|l| (Vec3::from(self.entry(*l)) - Vec3::from(at)).length() < 4.0))
    }
    /// How it is with one of them just now, as whoever has it in their hand can tell, for its card. Nothing, if there is nothing to tell.
    pub fn how_it_is(&self, no: u32, holder: Id) -> String {
        let Some(w) = self.page(no) else { return String::new() };
        let mut v: Vec<String> = vec![];
        if w.who == 0 {
            if w.ware().awake() { v.push("There is nobody in it any more.".into()) }
        } else if !self.p(w.who).wakeful() {
            v.push("It is dark. It wants a full cell: take one into your hand, and use it.".into());
        } else {
            if w.lit() < BEADS as u32 { v.push(format!("{} of its eleven beads are alight.", w.lit())) }
            match self.will(no, holder) {
                x if x < UNWILLING => v.push("It does what iron does, and no more.".into()),
                x if x > 0.8 => v.push("It has got used to whoever has it.".into()),
                _ => {}
            }
            if w.points != 0 && w.kind == "lodestar" { v.push(format!("It is to look for {}.", self.p(w.points).given)) }
        }
        match w.opens.len() {
            0 => {}
            1 => v.push("It knows one door.".into()),
            n => v.push(format!("It knows {n} doors.")),
        }
        if self.squeaks(no) { v.push("It wants oil: take some into your hand, and use it.".into()) }
        v.join(" ")
    }
    /// How she feels about somebody, -1 to 1.
    fn her_like(&self, no: u32, of: Id) -> f32 {
        self.soul_of(no).and_then(|w| self.p(w).tie(of)).map_or(0.0, |t| t.like)
    }
    /// Where she points for whoever has her, from there. Nothing, if there is nobody she looks for, if they are further off than she goes, or if she is dark.
    pub fn points(&self, no: u32, by: Id, from: [f32; 3]) -> Option<Points> {
        let w = self.page(no).filter(|w| w.who != 0 && self.p(w.who).wakeful())?;
        let k = w.ware();
        // (whoever had her gone comes first, unless she has been asked for somebody)
        let to = if w.points != 0 && self.people.get(w.points as usize).is_some_and(|q| q.alive()) { w.points } else { *self.could_be_looked_for(no).first()? };
        let at = self.whereabouts(to);
        let (dx, dz) = (at[0] - from[0], at[2] - from[2]);
        let far = dx.hypot(dz);
        if far > k.num("far") {
            return None;
        }
        let day = (self.clock.t / DAY).floor() as i64;
        // for those she is fond of she lies, and the less the fonder she is of whoever asks. For a day she keeps to what she has said
        let p = k.num("lies") + k.num("for them") * self.her_like(no, to) - k.num("for you") * self.her_like(no, by);
        let lies = whereis::chance(self.seed, no, day as f64 * DAY, to as i64 ^ 0x11E5) < p;
        let off = |k: i64| whereis::chance(self.seed, no, day as f64 * DAY, to as i64 ^ k) * 2.0 - 1.0;
        let wrong = if lies { let s = off(0x5A); s.signum() * (1.0 + 1.9 * s.abs()) } else { off(0x0FF).signum() * k.bold(w.grade).to_radians() };
        Some(Points { to, yaw: wrap(crate::life::live::yaw_of(Vec3::new(dx, 0.0, dz)) + wrong), far, lies, still: self.is_abed(to) })
    }
    /// How her eye stands then, for whoever looks that way: which of eight ways, and how wide open (`droid::wrought`).
    pub(super) fn how_she_looks(&self, no: u32, by: Id, from: [f32; 3], yaw: f32, t: f32) -> u8 {
        let near = ware("lodestar").map_or(50.0, |w| w.num("near"));
        // (somebody is there whom she came up the road with: for so long there is no other way to look)
        let other = self.page(no).and_then(|w| w.sees).map(|q| Vec3::new(q[0] - from[0], 0.0, q[2] - from[2])).filter(|d| d.length() > 0.4);
        if let Some(d) = other {
            let a = wrap(yaw - crate::life::live::yaw_of(d));
            return ((a / std::f32::consts::FRAC_PI_4).round() as i32 + 4).rem_euclid(8) as u8 + 16;
        }
        let Some(p) = self.points(no, by, from) else { return 12 };
        // (she trembles when they come nearer)
        let stir = if p.far < near && !p.still && !p.lies { (t * 9.0).sin() * 0.35 } else { 0.0 };
        // to the right of where one is looking is to the right of her
        let a = wrap(yaw - p.yaw) + stir;
        let way = ((a / std::f32::consts::FRAC_PI_4).round() as i32 + 4).rem_euclid(8) as u8;
        way + 8 * if p.lies { 0 } else if p.far < near { 2 } else { 1 }
    }
}

impl Stage {
    /// The one button, with one of them in the hand. Nothing, if what is in that place of the bag has no use of that sort, and may be used as any such thing is.
    pub fn uses_a_ware(&mut self, slot: usize, a: &Aim) -> Option<Used> {
        let s = self.soc.p(PLAYER).bag.slots.get(slot)?.as_ref()?;
        let (no, id, q, print) = (s.no(), s.id, s.q, s.data);
        if matches!(id, item::CELL | item::OIL) {
            return self.looks_after_ones_things(id);
        }
        if !matches!(id, HAND_LANTERN | BROLLY | LODESTAR | VALUER | STITCH | LATCHKEY) {
            return None;
        }
        if self.soc.too_young(PLAYER) {
            return Some(Used::says(NOT_FOR_YOU));
        }
        let grade = 6 - q.clamp(1, 5);
        let w = wares::of_item(id)?;
        Some(match id {
            HAND_LANTERN => self.opens_and_shuts(no),
            BROLLY => self.goes_up(no),
            LODESTAR => self.asks_for_somebody(no, a),
            VALUER => self.values(no, grade, slot, a),
            STITCH => self.sews(no, measure(w, Does::Sew, grade, of_print(print))),
            _ => self.sees_to_the_lock(a),
        })
    }

    /// With a cell in one's hand, or with oil: for whichever of one's things wants it most, in the bag or on oneself. Nothing, if none of them does: then it is a cell like any other.
    fn looks_after_ones_things(&mut self, id: u16) -> Option<Used> {
        if self.soc.wrought.is_empty() || self.soc.too_young(PLAYER) { return None }
        let q = self.soc.p(PLAYER);
        let mine: Vec<u32> = q.bag.iter().map(|s| s.no()).chain(q.wear.items.iter().map(|g| g.wrought)).filter(|n| *n != 0).collect();
        let name = |s: &Stage, no: u32| s.soc.page(no).map_or("", |w| w.ware().name);
        let at = self.you.pos + Vec3::Y * 1.1;
        if id == item::OIL {
            let no = mine.into_iter().filter(|n| self.soc.squeaks(*n)).min_by(|a, b| { let of = |n: &u32| self.soc.page(*n).map_or(0.0, |w| w.oil); of(a).total_cmp(&of(b)) })?;
            if self.me().bag.take(item::OIL, 1) == 0 { return None }
            self.soc.is_oiled(no);
            return Some(Used { act: Some((Act::PickUp, 0.6)), ..Used::says(format!("A drop of oil for the {}. Nobody hears it any more.", name(self, no))) });
        }
        // (whoever has gone dark comes first, and then whoever has least)
        let left = |n: u32| self.soc.soul_of(n).and_then(|w| self.soc.p(w).droid.as_deref()).map(|d| if d.on { d.charge } else { -1.0 });
        let (no, had) = mine.into_iter().filter_map(|n| Some((n, left(n)?))).filter(|q| q.1 < 0.6).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if !self.soc.is_given_a_cell(no, PLAYER) { return None }
        if let Some(rest) = self.me().bag.add(Stack::new(item::SPENT_CELL, 1)) { self.drop_at(rest, at, Vec3::ZERO) }
        self.events.push(Event::Sound { name: if had < 0.0 { "servo" } else { "click" }, at, loud: 0.5 });
        self.one_of_her_notes(no, at, 0.26);
        let what = name(self, no);
        Some(Used { act: Some((Act::PickUp, 0.8)), ..Used::says(if had < 0.0 { format!("You knock three times, and give the {what} a full cell. Somebody is there again.") } else { format!("A full cell for the {what}.") }) })
    }

    fn opens_and_shuts(&mut self, no: u32) -> Used {
        let at = self.you.pos + Vec3::Y * 1.1;
        let Some(who) = self.soc.soul_of(no) else { return Used::says("There is nobody in it, and no light.") };
        self.events.push(Event::Sound { name: "click", at, loud: 0.3 });
        self.one_of_her_notes(no, at, 0.26);
        if !self.soc.p(who).wakeful() {
            return Used::says("It stays dark. It wants a full cell, and knocking.");
        }
        let w = self.soc.page_mut(no).expect("there is somebody in it");
        w.set = match w.set { 2 => 1, 1 => 0, _ => 2 };
        let say = ["The hands close.", "The hands close halfway.", "The hands open."][w.set as usize];
        self.soc.is_used(no, PLAYER);
        Used { act: Some((Act::PickUp, 0.35)), ..Used::says(say) }
    }
    fn goes_up(&mut self, no: u32) -> Used {
        let up = self.brolly(no, None);
        Used { act: Some((Act::PickUp, 0.35)), ..Used::says(if up { "It opens. It has you by the hand." } else { "It folds, and holds on." }) }
    }
    /// Up, or down; or the other of the two. Is it up now?
    pub fn brolly(&mut self, no: u32, up: Option<bool>) -> bool {
        let at = self.you.pos + Vec3::Y * 1.8;
        let Some(w) = self.soc.page_mut(no) else { return up.unwrap_or(false) };
        let was = w.set == 2;
        let now = up.unwrap_or(!was);
        w.set = if now { 2 } else { 0 };
        if now != was {
            self.events.push(Event::Sound { name: "cloth", at, loud: 0.5 });
            self.one_of_her_notes(no, at, 0.26);
        }
        now
    }
    /// The brolly in the player's hand, if it is one: its number, and whether it is up.
    pub fn brolly_in_hand(&self) -> Option<(u32, bool)> {
        let s = self.soc.p(PLAYER).bag.slots.get(self.you.slot)?.as_ref().filter(|s| s.id == BROLLY)?;
        Some((s.no(), self.soc.page(s.no()).is_none_or(|w| w.set == 2)))
    }

    fn asks_for_somebody(&mut self, no: u32, a: &Aim) -> Used {
        let Some(her) = self.soc.soul_of(no).filter(|w| self.soc.p(*w).wakeful()) else { return Used::says("It does not look anywhere.") };
        if let Aim::Person { id, .. } = a {
            // (that one, from now on: if she has ever met them)
            if self.soc.too_young(*id) {
                return Used::says("She shuts her eye.");
            }
            let known = self.soc.p(her).tie(*id).is_some_and(|t| t.known > 0.0) || self.soc.page(no).is_some_and(|w| w.by == *id);
            let name = self.soc.p(*id).given.clone();
            if !known {
                let now = self.soc.clock.t;
                self.soc.p_mut(her).tie_mut(*id, now).known += 0.06;
            }
            if let Some(w) = self.soc.page_mut(no) { w.points = *id }
            return Used::says(if known { format!("{name}. She has them.") } else { format!("She has a good look. {name}, from now on.") });
        }
        // ---- the next of those she knows
        let v = self.soc.could_be_looked_for(no);
        if v.is_empty() {
            return Used::says("She has never met anybody. She looks at you.");
        }
        let now = self.soc.page(no).map_or(0, |w| w.points);
        let next = v[v.iter().position(|i| *i == now).map_or(0, |i| (i + 1) % v.len())];
        if let Some(w) = self.soc.page_mut(no) { w.points = next }
        self.soc.is_used(no, PLAYER);
        self.one_of_her_notes(no, self.you.pos + Vec3::Y * 1.1, 0.24);
        let name = self.soc.p(next).name();
        let from = self.you.pos;
        let say = match self.soc.points(no, PLAYER, from.into()) {
            None => format!("{name}. She turns round and round. They are further off than she goes."),
            Some(p) => {
                let d = dir_of(p.yaw);
                let way = compass((d.x * 100.0) as i32, (d.z * 100.0) as i32);
                match (p.lies, p.still) {
                    (true, _) => format!("{name}. To the {way}. Her pupil is as small as a pin."),
                    (_, true) => format!("{name}. To the {way}, and it has gone quite still."),
                    _ => format!("{name}. To the {way}{}.", if p.far < 50.0 { ", and not far" } else if p.far < 400.0 { ", some streets off" } else { ", a good way off" }),
                }
            }
        };
        Used { act: Some((Act::LookAround, 0.6)), ..Used::says(say) }
    }

    /// What something is worth to whoever has her on, how worn it is, and whose it was. People she does not value.
    fn values(&mut self, no: u32, grade: u8, slot: usize, a: &Aim) -> Used {
        let Some(her) = self.soc.soul_of(no).filter(|w| self.soc.p(*w).wakeful()) else { return Used::says("The wheels turn, and stand still, and mean nothing.") };
        if self.soc.will(no, PLAYER) < UNWILLING {
            return Used::says("The lid stays shut.");
        }
        let what: Option<Stack> = match a {
            Aim::Person { .. } => return Used::says("The lid shuts. She could, and she does not."),
            Aim::Thing { id, .. } => self.things.iter().find(|t| t.id == *id).map(|t| t.stack.clone()),
            Aim::Prop { prop, .. } => Some(Stack::new(item::goods(prop.kind), 1)),
            // (nothing is held up to her: then what lies next to her in the bag)
            _ => { let v = &self.soc.p(PLAYER).bag.slots; (1..v.len()).find_map(|i| v[(slot + i) % v.len()].as_ref()).cloned() }
        };
        let Some(s) = what.filter(|s| s.id != VALUER) else { return Used::says("There is nothing before her to look at.") };
        let k = ware("valuer").expect("there is one");
        // (whoever has stood at a till for years is hardly ever wrong)
        let off = if self.soc.life_has_taught(her).iter().any(|t| t.0 == "valuer") { k.num("till") } else { k.bold(grade) } / 100.0;
        let side = whereis::chance(self.soc.seed, no, s.id as f64 * HOUR, (s.q as i64) << 8 ^ s.data as i64) * 2.0 - 1.0;
        let worth = (s.value() * s.n as f32 * (1.0 + off * side)).max(0.0);
        self.events.push(Event::Sound { name: "click", at: self.you.pos + Vec3::Y * 1.1, loud: 0.25 });
        self.one_of_her_notes(no, self.you.pos + Vec3::Y * 1.1, 0.24);
        self.soc.is_used(no, PLAYER);
        let mut say = if worth < 0.75 { format!("{}. Nothing.", capital(&s.name())) } else { format!("{}. {}.", capital(&s.name()), coins(worth)) };
        say += match s.q { 1 => " As good as new.", 2 => "", 3 => " It has been used.", 4 => " Worn.", _ => " Hardly worth carrying." };
        let named = |i: Id| self.soc.people.get(i as usize).filter(|_| i != 0 && i != PLAYER).map(|p| p.name());
        if let Some(l) = s.lump.as_deref() {
            if let Some(n) = named(l.limb.first) { say += &format!(" That was {n}'s."); }
        } else if let Some(p) = self.soc.page(s.no()).filter(|p| !p.plate.is_empty()) {
            say += &format!(" It was made of {}. So was she.", p.plate);
        } else if let Some(n) = named(s.owner) {
            say += &format!(" It is {n}'s, and they do not know that you have it.");
        }
        Used { act: Some((Act::LookAround, k.num("looks"))), ..Used::says(say) }
    }

    /// What the eye on one's wrist makes of a price, one click, two or three: take it; leave it; that is not what they say it is. None, if nobody looks, or if she keeps it to herself.
    pub fn clicks(&self, s: &Stack, price: f32, selling: bool) -> u8 {
        if self.soc.helped(PLAYER, Does::Worth).is_none_or(|h| h.will < UNWILLING) {
            return 0;
        }
        // (what is on a ticket is what somebody has written there)
        if !selling && s.ticket().is_some() {
            return 3;
        }
        let v = s.value().max(0.05);
        if selling && price >= v * 0.66 || !selling && price <= v * 1.10 { 1 } else { 2 }
    }

    /// One's own clothes first, the worst of them; and then whatever is open on oneself. It is never used up.
    fn sews(&mut self, no: u32, skill: f32) -> Used {
        let worst = self.me().wear.items.iter_mut().filter(|g| g.quality > 1 && g.wrought == 0).max_by_key(|g| g.quality).map(|g| { g.quality -= 1; g.def().name });
        if let Some(what) = worst {
            self.soc.is_used(no, PLAYER);
            self.one_of_her_notes(no, self.you.pos + Vec3::Y, 0.24);
            return Used { say: format!("You hold it to your {what}, and it does the rest."), act: Some((Act::Sew, 2.0)), worn: true };
        }
        if self.me().body.treat(Med::Suture, skill, None, None) {
            self.me().practise(Skill::Medicine, 0.1);
            self.soc.is_used(no, PLAYER);
            return Used { say: "It closes what is open on you. It does not hurry, and it does not stop.".into(), act: Some((Act::Sew, 2.0)), worn: true };
        }
        Used::says("It goes over your sleeve, and finds nothing to do.")
    }

    fn sees_to_the_lock(&mut self, a: &Aim) -> Used {
        let Aim::Block { cell, state, .. } = a else { return Used::says("It is a hand. It wants a door.") };
        if block::fast()[block::id(*state) as usize].kind != block::Kind::Door {
            return Used::says("It is a hand. It wants a door.");
        }
        let locked = block::meta(*state) & 16 != 0;
        let v = if block::meta(*state) & 4 != 0 { Verb::Close } else if locked && !self.has_key(*cell) { Verb::Pick } else { Verb::Open };
        let say = match self.enact(v, a) { Then::Say(s) => s, _ => String::new() };
        Used { act: Some((Act::PickUp, 0.5)), ..Used::says(say) }
    }

    /// A door has been opened that somebody's hand has opened for years. Whoever is at home thinks that they know who it is; and whoever sees it knows better, and has the lock changed.
    pub(in crate::life) fn a_door_it_knows(&mut self, c: (i32, i32, i32)) {
        let Some(l) = self.soc.land.lot_at(c.0, c.2) else { return };
        let Some(h) = self.soc.opens_that(PLAYER, l) else { return };
        let me = self.soc.p(PLAYER);
        if self.soc.lots.get(&l).is_some_and(|f| f.owner == PLAYER) || [me.home, me.post].iter().flatten().any(|h| (h.town, h.lot) == l) {
            return;
        }
        self.soc.is_used(h.no, PLAYER);
        let at = Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5);
        self.one_of_her_notes(h.no, at, 0.30);
        let Some(w) = self.soc.page(h.no) else { return };
        let k = w.ware();
        let own = if w.of != 0 { self.soc.p(w.of).given.clone() } else { w.plate.clone() };
        // ---- who is in, and whether they can see the step
        let home = |s: &Stage, id: Id| { let q = s.soc.p(id); q.alive() && !s.soc.too_young(id) && q.home.is_some_and(|h| (h.town, h.lot) == l) };
        let v: Vec<(Id, Vec3, bool)> = self.live.iter().flatten().filter(|a| (a.pos - at).length() < 18.0 && home(self, a.id)).map(|a| (a.id, a.pos, a.seen.iter().any(|s| s.id == PLAYER && s.sure > 0.4 && s.t < 2.5))).collect();
        let Some((id, pos, sees)) = v.iter().find(|q| q.2).or(v.first()).copied() else { return };
        if !self.unsaid.told(id, self.time, 40.0) { return }
        let now = self.soc.clock.t;
        let text = if sees {
            let late = now + k.num("lock days") as f64 * DAY;
            if let Some(w) = self.soc.page_mut(h.no).filter(|w| w.barred.iter().all(|b| b.0 != l)) { w.barred.push((l, late)) }
            k.says[2].replace("{her}", &own)
        } else {
            k.says[(whereis::chance(self.soc.seed, h.no, now, 0xD00) < 0.5) as usize].replace("{name}", &own)
        };
        self.speak_from(id, PLAYER, pos + Vec3::Y * 1.5, text, 0.8);
    }

    /// A stroke with a backbone, whether it meets anybody or not. The crack of it sends off whatever has ears and goes on four feet; and whoever stands close by, and has nothing to do with it, steps back.
    pub fn it_cracks(&mut self, by: Id, at: Vec3, p: &Piece) {
        let Some(k) = ware("backbone").filter(|_| p.wrought != 0 && p.class == bloom_arms::Class::Whip) else { return };
        self.noises.push(Noise { at: at + Vec3::Y, loud: k.num("startles"), by, dire: false, plea: Plea::None });
        self.one_of_her_notes(p.wrought, at + Vec3::Y, 0.35);
        let (reach, now) = (k.num("reach"), self.time);
        let v: Vec<Id> = self.live.iter().flatten().filter(|a| a.id != by && a.react.is_none() && !a.anchored && !a.put && a.stance == Stance::Stand && (a.pos - at).length() < reach + 0.8).map(|a| a.id).collect();
        for id in v {
            let Some(a) = self.get_mut(id) else { continue };
            a.focus = crate::life::live::Focus { at: at + Vec3::Y, who: by, pull: 1.4, until: now + 1.2 };
            a.react = React::Startle { t: 0.7 };
            a.feel("fear", 0.15);
        }
    }
    /// And when it meets somebody: one time in three it has what they held, and lays that at the feet of whoever has struck.
    pub(in crate::life) fn it_has_what_they_held(&mut self, by: Id, who: Id, p: &Piece) {
        let Some(k) = ware("backbone").filter(|_| p.wrought != 0 && p.class == bloom_arms::Class::Whip) else { return };
        if whereis::chance(self.soc.seed, p.wrought, self.time as f64, who as i64) >= k.num("disarms") { return }
        // (whoever is just having their turn is not among the others)
        let at = |s: &Stage, id: Id| if id == PLAYER { Some(s.you.pos) } else { s.get(id).map(|a| a.pos).or_else(|| s.shade(id).map(|q| q.pos)) };
        let (Some(from), Some(to)) = (at(self, who), at(self, by)) else { return };
        let vel = (to - from).normalize_or(Vec3::Z) * 3.2 + Vec3::Y * 2.2;
        if who == PLAYER {
            let slot = self.you.slot;
            let Some(mut s) = self.soc.p_mut(PLAYER).bag.slots.get_mut(slot).filter(|q| q.as_ref().is_some_and(|q| q.arms().is_some())).and_then(|q| q.take()) else { return };
            s.owner = if s.owner == 0 { PLAYER } else { s.owner };
            self.drop_at(s, from + Vec3::Y * 1.05, vel);
            self.events.push(Event::Sound { name: "arm.drop", at: from, loud: 0.8 });
            self.toast(Tone::Warn, "It goes round what you hold, and has it out of your hand.");
            return;
        }
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut b) = self.live[i].take() else { return };
        if self.drop_arm(&mut b, vel) {
            b.feel("surprise", 0.7);
            b.feel("fear", 0.35);
            if by == PLAYER { self.toast(Tone::Word, "It goes round what they hold, and has it out of their hand.") }
        }
        self.live[i] = Some(b);
    }

    /// A hand with a needle in it that has been left lying indoors has not been idle: in the morning something of that house is a grade better.
    pub(super) fn a_night_with_a_needle(&mut self) {
        let lying: Vec<(u32, Vec3)> = self.things.iter().filter(|t| t.stack.id == STITCH && t.stack.wrought != 0 && t.rest && self.roofed(t.pos)).map(|t| (t.stack.wrought, t.pos)).collect();
        for (no, at) in lying {
            let c = at.floor().as_ivec3();
            let lot = self.soc.land.lot_at(c.x, c.z);
            let me = self.soc.p(PLAYER);
            let mine = lot.is_some_and(|l| self.soc.lots.get(&l).is_some_and(|f| f.owner == PLAYER) || me.home.is_some_and(|h| (h.town, h.lot) == l)) || self.soc.premises.iter().any(|q| q.owner == PLAYER && q.holds((c.x, c.y, c.z)));
            let whose: Vec<Id> = if mine { vec![PLAYER] } else { lot.map_or(vec![], |l| self.soc.people.iter().skip(2).filter(|p| p.alive() && p.home.is_some_and(|h| (h.town, h.lot) == l)).map(|p| p.id).collect()) };
            let worst = whose.iter().flat_map(|i| { let p = self.soc.p(*i); p.closet.iter().enumerate().filter(|g| g.1.quality > 1 && g.1.wrought == 0).map(|(k, g)| (g.quality, *i, k)).collect::<Vec<_>>() }).max_by_key(|q| (q.0, std::cmp::Reverse((q.1, q.2))));
            let Some((_, who, k)) = worst else { continue };
            let g = &mut self.soc.p_mut(who).closet[k];
            g.quality -= 1;
            let what = g.def().name;
            self.soc.is_used(no, who);
            if who == PLAYER {
                let small = ware("stitch").map_or(0.2, |w| w.num("initials"));
                let signed = whereis::chance(self.soc.seed, no, self.soc.clock.t, 0x111) < small;
                self.toast(Tone::Word, format!("In the night something has been mended: your {what}.{}", if signed { " There are two small initials inside the collar, and they are not yours." } else { "" }));
            }
        }
    }

    /// Anybody, once a second: whoever has a lantern takes it out in the dark, whoever has a brolly puts it up in the rain, and whoever does not walk well leans on a stick; in the right hand, if there is
    /// nothing else in it and nothing else for it to do.
    pub(in crate::life) fn takes_out_what_it_is_for(&mut self, a: &mut Live) {
        const OURS: [u16; 3] = [WALKING_STICK, BROLLY, HAND_LANTERN];
        let held = OURS.contains(&a.hold[1]);
        if self.soc.wrought.is_empty() || !held && a.hold[1] != 0 {
            return;
        }
        let q = self.soc.p(a.id);
        let has = |id: u16| q.bag.iter().find(|s| s.id == id && s.wrought != 0).map(|s| s.wrought);
        if !held && OURS.iter().all(|i| has(*i).is_none()) || self.soc.too_young(a.id) {
            return;
        }
        let busy = a.act != Act::None || a.react.urgent() || a.anchored || a.drawn;
        let out = !self.roofed(a.pos);
        let want = if busy { None } else if q.own_gait() < 0.80 && has(WALKING_STICK).is_some() { has(WALKING_STICK).map(|n| (WALKING_STICK, n)) }
            else if out && self.soc.rain > 0.12 && has(BROLLY).is_some() { has(BROLLY).map(|n| (BROLLY, n)) }
            else if self.soc.clock.is_night() && (out || held) { has(HAND_LANTERN).map(|n| (HAND_LANTERN, n)) } else { None };
        a.hold[1] = want.map_or(0, |w| w.0);
        if let Some(w) = want.filter(|w| w.0 != WALKING_STICK).and_then(|w| self.soc.page_mut(w.1)) { w.set = 2 }
    }

    // ------------------------------------------------------------- by themselves

    /// Twice a second: whoever is in the player's hand, on their wrist or on their head sees to what they are there for.
    pub(super) fn they_see_to_it(&mut self, dt: f32) {
        let me = self.soc.p(PLAYER);
        let held = me.bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).filter(|s| s.no() != 0).map(|s| (s.id, s.no()));
        let helm = me.wear.items.iter().find(|g| g.wrought != 0 && g.def().id == "hindsight").map(|g| g.wrought);
        // (a hand laid on it for two seconds is as good as a word)
        self.unsaid.laid = match held { Some((_, no)) if no == self.unsaid.laid.0 => (no, self.unsaid.laid.1 + dt), Some((_, no)) => (no, 0.0), None => (0, 0.0) };
        if self.unsaid.laid.1 >= 2.0 { self.soc.a_word_for(self.unsaid.laid.0) }
        match held {
            Some((HAND_LANTERN, no)) => self.a_lantern_looks_about(no),
            Some((LODESTAR, no)) => {
                let set = self.soc.how_she_looks(no, PLAYER, self.you.pos.into(), self.you.yaw, self.time);
                if let Some(w) = self.soc.page_mut(no) { w.set = set }
            }
            _ => {}
        }
        if let Some(no) = helm { self.somebody_looks_behind(no, dt) }
        self.sticks_are_heard();
        // (those that others have in their hand)
        let theirs: Vec<(Id, u32, [f32; 3], f32)> = self.live.iter().flatten().filter(|a| a.hold.contains(&LODESTAR)).filter_map(|a| Some((a.id, self.soc.p(a.id).bag.iter().find(|s| s.id == LODESTAR && s.wrought != 0)?.wrought, a.pos.into(), a.yaw))).collect();
        for (by, no, at, yaw) in theirs {
            let set = self.soc.how_she_looks(no, by, at, yaw, self.time);
            if let Some(w) = self.soc.page_mut(no) { w.set = set }
        }
        self.knocks_in_the_dark();
    }

    /// The foot of a stick on the pavement, once for every two steps of whoever leans on it.
    fn sticks_are_heard(&mut self) {
        if (self.time * 2.0) as u32 % 2 == 0 { return }
        let own = self.you.vel.length() > 0.4 && self.you.here;
        let me = self.soc.p(PLAYER).bag.slots.get(self.you.slot).and_then(|s| s.as_ref()).filter(|s| own && s.id == WALKING_STICK && s.wrought != 0).map(|s| (s.wrought, self.you.pos));
        let here = self.you.pos;
        let v: Vec<(u32, Vec3)> = self.live.iter().flatten().filter(|a| a.hold.contains(&WALKING_STICK) && a.vel.length() > 0.4 && (a.pos - here).length() < 12.0)
            .filter_map(|a| Some((self.soc.p(a.id).bag.iter().find(|s| s.id == WALKING_STICK && s.wrought != 0)?.wrought, a.pos))).chain(me).collect();
        for (no, at) in v { self.one_of_her_notes(no, at, 0.16) }
    }

    /// She sees what her light falls on: who hides, who comes up from behind; and what she makes of one shows when somebody draws.
    fn a_lantern_looks_about(&mut self, no: u32) {
        let Some(her) = self.soc.soul_of(no).filter(|w| self.soc.p(*w).wakeful()) else { return };
        let k = ware("lantern").expect("there is one");
        let (set, will) = (self.soc.page(no).map_or(0, |w| w.set), self.soc.will(no, PLAYER));
        // ---- three nights on a cell
        if set > 0 {
            let hours = (self.soc.clock.t - std::mem::replace(&mut self.unsaid.clock, self.soc.clock.t)).clamp(0.0, HOUR) / HOUR;
            let used = (hours / (k.num("nights") as f64 * 10.0)) as f32 * if set == 1 { 0.5 } else { 1.0 };
            if let Some(d) = self.soc.p_mut(her).droid.as_deref_mut() { d.charge = (d.charge - used).max(0.0) }
        }
        // ---- somebody draws: whoever likes one shuts, and whoever cannot bear one opens
        let here = self.you.pos;
        let drawn = self.live.iter().flatten().any(|a| a.drawn && matches!(a.react, React::Fight { foe: PLAYER, .. }) && (a.pos - here).length() < 16.0);
        if drawn && set != 0 && will > 0.62 || drawn && set != 2 && will < UNWILLING {
            let to = if will > 0.62 { 0 } else { 2 };
            if let Some(w) = self.soc.page_mut(no) { w.set = to }
            self.events.push(Event::Sound { name: "click", at: here + Vec3::Y, loud: 0.3 });
            // (she never does that without a word)
            let until = self.soc.clock.t + 10.0;
            if to == 2 { self.unsaid.due.insert(no, (Some(Cue::Wont), PLAYER, until)); }
            return;
        }
        if set == 0 || will < UNWILLING { return }
        // ---- who is there that does not want to be seen
        let look = self.you.look;
        let found = self.live.iter().flatten().filter(|a| a.id != PLAYER && self.soc.p(a.id).alive() && !self.soc.too_young(a.id)).filter_map(|a| {
            let to = a.pos - here;
            let d = to.length();
            let behind = to.dot(look) < 0.0;
            let hides = matches!(a.stance, Stance::Crouch) && d < k.num("hides");
            let comes = behind && d < k.num("behind") && a.vel.length() > 0.4 && a.vel.dot(-to) > 0.0;
            (hides || comes).then_some((d, a.id, hides))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, who, hides)) = found else { self.it_lies_in_her_light(no); return };
        if !self.unsaid.told(who, self.time, 60.0) { return }
        // (somebody who is only frightened she does not give away, if she thinks well enough of one: she turns aside, and says nothing)
        let afraid = self.soc.p(who).mood.fear > 0.5 && !self.get(who).is_some_and(|a| a.drawn);
        if hides && afraid && will > 0.5 { return }
        let says = if hides { k.says[0].to_string() } else { "Behind you. Somebody is coming up. They have seen the light.".to_string() };
        self.says_in_ones_ear(no, says, 0.35);
    }

    /// What one is looking for lies in her light first. Whoever goes slowly with a lantern hears of what is theirs and lies about there, of what is worth picking up, and of whoever lies there; of each thing once.
    fn it_lies_in_her_light(&mut self, no: u32) {
        if self.you.vel.length() > 2.0 || self.unsaid.hush > 0.0 { return }
        let (here, eye) = (self.you.pos, self.you.eye);
        let far = self.soc.shines(no).min(9.0);
        let worth = ware("lantern").map_or(6.0, |w| w.num("worth"));
        let mut v: Vec<(f32, u32, Vec3)> = self.things.iter().filter(|t| t.rest && t.age > 2.5 && (t.pos - here).length() < far && !self.unsaid.shown.contains(&t.id))
            .filter(|t| t.stack.owner == PLAYER || t.stack.no() != 0 || t.stack.lump.is_some() || t.stack.value() >= worth).map(|t| ((t.pos - here).length(), t.id, t.pos)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let store = self.store.clone();
        let mut r = crate::world::chunk::Reader::new(&store);
        let Some((d, id, at)) = v.into_iter().find(|q| q.0 < 1.2 || crate::life::space::sight(&mut r, eye, q.2 + Vec3::Y * 0.15) > 0.4) else { return };
        if self.unsaid.shown.len() > 60 { self.unsaid.shown.remove(0); }
        self.unsaid.shown.push(id);
        let Some(s) = self.things.iter().find(|t| t.id == id).map(|t| t.stack.clone()) else { return };
        let to = at - here;
        let ahead = Vec3::new(self.you.look.x, 0.0, self.you.look.z).normalize_or(Vec3::NEG_Z);
        let (f, x) = (to.dot(ahead), to.dot(Vec3::new(-ahead.z, 0.0, ahead.x)));
        let side = if f.abs() > x.abs() { if f > 0.0 { "In front of you" } else { "Behind you" } } else if x > 0.0 { "To your right" } else { "To your left" };
        let steps = match (d / 0.75).round() as i32 { ..=1 => "at your feet".to_string(), 2 => "two steps".into(), 3 => "three steps".into(), n => format!("{n} steps") };
        let what = match self.soc.soul_in(&s) {
            Some(w) if self.soc.p(w).wakeful() => "It is somebody, and they are awake".to_string(),
            _ if s.owner == PLAYER => format!("{}, and it is yours", capital(&s.said())),
            _ => capital(&s.said()),
        };
        self.says_in_ones_ear(no, format!("There. {side}, {steps}. {what}."), 0.3);
    }

    /// A pair of eyes at the back of one's head: who has followed for a while, who draws, who comes up quietly.
    fn somebody_looks_behind(&mut self, no: u32, dt: f32) {
        let Some(her) = self.soc.soul_of(no).filter(|w| self.soc.p(*w).wakeful()) else { return };
        let k = ware("hindsight").expect("there is one");
        let will = self.soc.will(no, PLAYER);
        let far = self.soc.page(no).map_or(0.0, |w| k.bold(w.grade));
        let (here, look, moving) = (self.you.pos, self.you.look, self.you.vel.length() > 0.6);
        let store = self.store.clone();
        let mut r = crate::world::chunk::Reader::new(&store);
        let mut worst: Option<(f32, Id, u8)> = None;
        for a in self.live.iter().flatten().filter(|a| a.id != PLAYER) {
            let to = a.pos - here;
            let d = to.length();
            if d > far || d < 0.5 || to.normalize().dot(Vec3::new(look.x, 0.0, look.z).normalize_or_zero()) > -0.10 { self.unsaid.behind.remove(&a.id); continue }
            if !self.soc.p(a.id).alive() || crate::life::space::sight(&mut r, self.you.eye, a.pos + Vec3::Y * 1.4) < 0.4 { continue }
            let after = a.drawn && matches!(a.react, React::Fight { foe: PLAYER, .. });
            let creeps = matches!(a.stance, Stance::Crouch) && d < 14.0 && a.vel.dot(-to) > 0.0;
            // (whoever goes where one goes, as fast, for so long, is behind one and not only going the same way)
            let t = self.unsaid.behind.entry(a.id).or_insert(0.0);
            *t = if moving && a.vel.length() > 0.5 && a.vel.normalize().dot(self.you.vel.normalize_or_zero()) > 0.6 { *t + dt } else { (*t - dt * 0.4).max(0.0) };
            let kind = if after { 3 } else if creeps { 2 } else if *t > k.num("follows") { 1 } else { continue };
            if worst.is_none_or(|w| (kind, -d) > (w.2, -w.0)) { worst = Some((d, a.id, kind)) }
        }
        let Some((_, who, kind)) = worst else { return };
        if self.soc.too_young(who) || !self.unsaid.told(who, self.time, if kind == 3 { 12.0 } else { 90.0 }) { return }
        // ---- whom she is fond of she does not give away; and whoever she does not care for hears of it late
        let fond = self.soc.p(her).tie(who).is_some_and(|t| t.like > 0.45);
        let coat = self.soc.p(who).wear.items.iter().find(|g| g.def().tags.contains(&"coat")).map(|g| g.def().name);
        let says = if fond { "Nobody. A dog.".to_string() } else {
            match kind {
                3 => "Down. Behind you. It is out, and it is on you.".to_string(),
                2 => "Do not turn round. Somebody is coming up behind you, and is taking trouble not to be heard.".to_string(),
                _ => match coat { Some(c) => format!("{}. For a while now. They stop when you stop.", capital(c)), None => k.says[0].to_string() },
            }
        };
        if will < k.num("dull") {
            self.unsaid.late.push((self.time + k.num("late"), no, says));
        } else {
            self.says_in_ones_ear(no, says, k.num("loud"));
        }
        if !fond { self.unsaid.marks.retain(|m| m.0 != who); self.unsaid.marks.push((who, self.time + 8.0)); }
    }
    /// Whoever a pair of eyes behind one has just spoken of, for the compass: who, and where they are.
    pub fn behind_you(&self) -> Vec<(Id, Vec3)> {
        self.unsaid.marks.iter().filter(|m| m.1 > self.time).filter_map(|m| Some((m.0, self.get(m.0)?.pos))).collect()
    }

    /// Whoever is in it says so, close to one's ear: nobody else hears it, and it does not wait its turn.
    pub(super) fn says_in_ones_ear(&mut self, no: u32, text: String, loud: f32) {
        let Some(who) = self.soc.soul_of(no) else { return };
        let now = self.soc.clock.t;
        self.unsaid.hush = 2.0 + text.chars().count() as f32 * 0.052;
        self.soc.p_mut(who).keep_word(now, crate::life::person::Voice::Them, text.clone());
        self.events.push(Event::Call { whose: who, at: self.you.eye, text, loud });
    }

    /// She will not be shut in a chest.
    fn knocks_in_the_dark(&mut self) {
        if self.time < self.unsaid.knocks { return }
        self.unsaid.knocks = self.time + 9.0 + 14.0 * whereis::chance(self.soc.seed, 0, self.soc.clock.t, 0xC4E5);
        let here = self.you.pos;
        let at = self.chests.iter().filter(|(c, b)| (Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5) - here).length() < 14.0 && b.iter().any(|s| s.id == HAND_LANTERN && self.soc.soul_in(s).is_some_and(|w| self.soc.p(w).wakeful()))).map(|(c, _)| *c).min();
        if let Some(c) = at {
            self.events.push(Event::Sound { name: "knock", at: Vec3::new(c.0 as f32 + 0.5, c.1 as f32 + 0.5, c.2 as f32 + 0.5), loud: 0.35 });
        }
    }

    /// While one sleeps: a lantern burns low, and a pair of eyes at the back of one's head stays open. Is there somebody who would wake one, for whoever comes?
    pub fn somebody_stays_awake(&mut self) -> bool {
        let me = self.soc.p(PLAYER);
        let lamp: Vec<u32> = me.bag.iter().filter(|s| s.id == HAND_LANTERN && s.wrought != 0).map(|s| s.wrought).collect();
        for no in lamp {
            if let Some(w) = self.soc.page_mut(no).filter(|w| w.set == 2) { w.set = 1 }
        }
        self.helped(PLAYER, Does::Behind).is_some_and(|h| h.will >= UNWILLING && (h.at != At::Bag))
    }
}

fn coins(v: f32) -> String {
    let n = v.round().max(1.0);
    if n < 1.5 { "One coin".into() } else { format!("{n:.0} coins") }
}
/// With its first letter large.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// What the one button does with it, in a word or two, for whoever has it in their hand.
pub fn the_button(id: u16) -> &'static str {
    match id {
        HAND_LANTERN => "open the hands, or shut them",
        BROLLY => "up, or down",
        LODESTAR => "whom it is to look for",
        VALUER => "what is that worth?",
        STITCH => "have it sew",
        LATCHKEY => "try the lock",
        _ => "",
    }
}
/// How well one of them does what it was bought for, in words: for the card.
pub fn as_good_as(w: &Ware, grade: u8) -> String {
    let v = w.bold(grade);
    match w.id {
        "lantern" => format!("shines {v:.0} m"),
        "lodestar" => format!("points {v:.0} degrees off"),
        "valuer" => format!("out by {v:.0} in 100"),
        "hindsight" => format!("sees {v:.0} m back, protection {:.0}", w.num("armour") * ease(grade) * 100.0),
        "latchkey" => "opens some doors, and picks the rest".into(),
        "stitch" => format!("closes a wound as skill {v:.1} does"),
        "stick" => format!("nobody goes slower than {:.0} in 100", v.max(w.main) * 100.0),
        "brolly" => format!("one falls {v:.1} m in a second"),
        "helve" => format!("{v:.1} times as fast as bare hands"),
        _ => String::new(),
    }
}
#[allow(dead_code)]
fn is_a_use(s: &Stack) -> bool {
    matches!(s.def().kind, What::Use(_))
}
