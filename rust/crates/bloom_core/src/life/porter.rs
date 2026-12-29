//! What one's own hands can do with somebody who is only a head.
//!
//! One points at somebody who lies there, and picks them up, or does not. With somebody in one's hands everything else one looks at
//! is somewhere to put them: a table, the collar of a lamp, a body that has nobody on it. What there is to be done is asked here
//! (`with_a_head`), said in the same words by the key and by the crosshair, and done by the same doors as everybody else goes
//! through (`berth.rs`). And whoever is in a piece of furniture is asked first, when one makes use of it: they are what makes it work.

use super::berth::soul_of;
use super::carry::Onto;
use super::hands::{Aim, Then, Verb};
use super::handle::capital;
use super::item::Stack;
use super::person::*;
use super::stage::*;
use crate::droid::Berth;
use crate::world::berths;
use crate::world::props::{p, Prop};
use glam::Vec3;

/// How near one has to be to lay hands on anything, metres of looking.
const NEAR: f32 = 3.4;

impl Stage {
    /// Who that is, if it is only a head, or a head on a trunk.
    fn only_a_head(&self, id: Id) -> bool {
        self.soc.p(id).prone()
    }
    /// What can be done with a head that one looks at; or, with a head in one's hands, with whatever one looks at. The second says
    /// whether that is all there is to do. Nothing, if there is no head in it.
    pub(super) fn with_a_head(&self, a: &Aim) -> Option<(Vec<Verb>, bool)> {
        if let Aim::Person { id, dist, .. } = a {
            if !self.only_a_head(*id) {
                return None;
            }
            let q = self.soc.p(*id);
            let d = q.droid.as_ref()?;
            if *dist >= NEAR || !q.alive() {
                return Some((vec![], true));
            }
            let mut v = vec![if q.wakeful() { Verb::Talk } else { Verb::SwitchOn }];
            match d.berth {
                Berth::Set(..) => v.push(Verb::Out),
                Berth::Free => {
                    v.push(Verb::Take);
                    // (as near as one's boot reaches, and only what there is no more of than a boot will move)
                    if self.bootable(a) {
                        v.push(Verb::Kick);
                    }
                }
                // (a head that is part of what it is on is not lifted out of it)
                Berth::Rig(..) if d.into.is_some() => {}
                Berth::Rig(..) | Berth::Line(..) => v.push(Verb::Take),
                _ => {}
            }
            if self.soc.asked_for_them(*id).is_some() {
                // (there is a number on it, and somebody who will want to see the money)
                v.push(Verb::Trade);
            }
            return Some((v, true));
        }
        self.in_hand(PLAYER)?;
        // (a door or a loom is to be used, whoever one has in one's hands; there is the other button for putting them down on it)
        let fixture = matches!(a, Aim::Block { state, .. } if matches!(crate::world::block::fast()[crate::world::block::id(*state) as usize].kind, crate::world::block::Kind::Door | crate::world::block::Kind::Model));
        let v = self.would_go(a).filter(|v| *v != Verb::Down || !fixture)?;
        Some((vec![v], false))
    }
    /// Where whoever is in one's hands would go, if one let go of them just here. (Which place of it, and whether there is room, is
    /// said in one place for the key and for the button: `Stage::onto`.)
    fn would_go(&self, a: &Aim) -> Option<Verb> {
        match self.onto(a)?.ok()? {
            Onto::In(..) | Onto::Aboard(..) => Some(Verb::In),
            Onto::Crown(_) => Some(Verb::On),
            Onto::Down(_) => Some(Verb::Down),
            _ => None,
        }
    }
    /// How far off somebody may be who is in the thing one is looking at, and still be the one that is meant.
    pub(super) fn behind_glass(&self, best: &Aim, id: Id, far: f32) -> f32 {
        if let Aim::Wheels { id: v, dist, .. } = best {
            // (between the boards of a cart)
            return if matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Rig(q, _)) if q == *v) { dist + 1.6 } else { far };
        }
        let Aim::Prop { prop, dist, .. } = best else { return far };
        let within = matches!(self.soc.p(id).droid.as_ref().map(|d| d.berth), Some(Berth::Set(q, _)) if q == prop.id);
        if within { dist + 0.9 } else { far }
    }

    /// Does it. Nothing, if it is not about a head.
    pub(super) fn does_with_a_head(&mut self, v: Verb, a: &Aim) -> Option<Then> {
        let said = |r: Result<(), String>, ok: Then| Some(match r { Ok(()) => ok, Err(e) => Then::Say(e) });
        match (v, a) {
            (Verb::Take | Verb::Out, Aim::Person { id, .. }) if self.only_a_head(*id) => {
                let r = self.lift(PLAYER, *id);
                said(r, Then::Nothing)
            }
            (Verb::Kick, Aim::Person { id, .. }) if self.only_a_head(*id) => {
                let dir = self.you.look;
                let r = self.punt(PLAYER, *id, dir);
                said(r, Then::Nothing)
            }
            (Verb::SwitchOn, Aim::Person { id, .. }) => {
                let r = self.throw_switch(PLAYER, *id, true);
                let given = self.soc.p(*id).given.clone();
                said(r, Then::Say(format!("You find the switch at the back of {given}'s neck.")))
            }
            (Verb::Kick, Aim::Thing { id, .. }) => {
                let i = self.things.iter().position(|t| t.id == *id && t.stack.lump.is_some())?;
                let dir = self.you.look;
                let r = self.punt_thing(PLAYER, i, dir);
                said(r, Then::Nothing)
            }
            (Verb::On | Verb::In | Verb::Down, _) if self.in_hand(PLAYER).is_some() => {
                // (it is set down facing whoever sets it down. One does that without thinking)
                let r = self.hand_on(a, self.you.yaw)?;
                said(r.map(|_| ()), Then::Nothing)
            }
            (_, Aim::Prop { prop, .. }) if berths::sockets(prop.kind) > 0 => self.asks_whoever_is_in(v, prop),
            _ => None,
        }
    }
    /// Use what is in the hand on what one is looking at, when it is somebody. Nothing, if it is not.
    pub(super) fn heads_by_hand(&mut self, slot: usize, a: &Aim) -> Option<Then> {
        let id = self.held_ticket(slot)?;
        if self.in_hand(PLAYER) != Some(id) {
            if let Err(e) = self.lift(PLAYER, id) {
                return Some(Then::Say(e));
            }
        }
        let v = self.with_a_head(a).and_then(|(v, _)| v.into_iter().find(|v| matches!(v, Verb::In | Verb::On | Verb::Down)));
        Some(v.and_then(|v| self.does_with_a_head(v, a)).unwrap_or(Then::Nothing))
    }
    fn held_ticket(&self, slot: usize) -> Option<Id> {
        let s: Option<&Stack> = self.soc.p(PLAYER).bag.slots.get(slot).and_then(|s| s.as_ref()).filter(|s| s.locked());
        soul_of(s).filter(|i| self.soc.p(*i).prone())
    }
    /// What that would be, in a word or two.
    pub(super) fn head_does(&self, slot: usize, a: &Aim) -> Option<&'static str> {
        self.held_ticket(slot)?;
        self.with_a_head(a)?.0.into_iter().find(|v| matches!(v, Verb::In | Verb::On | Verb::Down)).map(|v| v.text())
    }

    // ------------------------------------------------------------- a thing with somebody in it

    /// What can be done with a thing that runs on a head, besides carrying it off: what the furniture is for, and what only whoever is in it can do.
    /// (A lamp that wants somebody to see to it has no switch: there is nothing on it for a hand to turn.)
    pub(super) fn with_somebody_in(&self, q: &Prop) -> Vec<Verb> {
        let awake = self.whoever_is_in(q.id).into_iter().any(|v| self.soc.p(v.1).wakeful());
        let only = |v: Verb, more: &[Verb]| std::iter::once(v).chain(more.iter().copied().filter(|_| awake)).collect();
        match q.kind {
            p::HEAD_LAMP | p::HEAD_SIGNAL => if awake { vec![if q.fill > 0.5 { Verb::SwitchOff } else { Verb::SwitchOn }] } else { vec![] },
            p::HEAD_TILL => {
                let l = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32);
                let open = l.is_some_and(|l| super::folk::sells(self.soc.arch(l)) && self.soc.keeps_open(l, self.soc.clock.t));
                only(Verb::Weigh, if open { &[Verb::Trade] } else { &[] })
            }
            p::HEAD_CRADLE => only(Verb::Study, &[Verb::Print]),
            p::HEAD_KIOSK => only(Verb::Read, &[Verb::Way]),
            p::HEAD_BELL => only(Verb::Look, &[Verb::Tap]),
            p::DOOR_NICHE => vec![Verb::Ring],
            p::FORTUNE_BOX => vec![Verb::Play],
            p::WAKING_FRAME => vec![Verb::Study],
            p::HEAD_SHELF => vec![Verb::Store],
            _ => super::closely::disguise(q),
        }
    }
    /// What is asked of a till, a terminal or a fortune box is asked of whoever is in it. With nobody in it there is not much to it. (What they say to it
    /// one hears when they have done it: `doing`.)
    pub(super) fn asks_whoever_is_in(&mut self, v: Verb, q: &Prop) -> Option<Then> {
        let awake = self.whoever_is_in(q.id).into_iter().find(|v| self.soc.p(v.1).wakeful()).map(|v| v.1);
        let what = match (q.kind, v) {
            // (it is asked round and round, and it has three things to say)
            (p::HEAD_CRADLE, Verb::Study) => ["sum", "way", "staff"][self.goes_round(q.id, 3)],
            (p::HEAD_CRADLE, Verb::Print) => "print",
            (p::HEAD_TILL, Verb::Weigh) => "price",
            (p::HEAD_TILL, Verb::Trade) => return awake.map(Then::OpenTrade),
            (p::FORTUNE_BOX, Verb::Play) => "tell",
            (p::DOOR_NICHE, Verb::Ring) => "answer",
            (p::HEAD_KIOSK, Verb::Read) => {
                self.asks(PLAYER, q, "map");
                self.enjoy(q);
                return Some(self.open_page(q));
            }
            (p::HEAD_KIOSK, Verb::Way) => {
                let Some((l, to)) = self.where_one_would_go(q) else { self.asks(PLAYER, q, "lost"); return Some(Then::Nothing) };
                self.asks_for(PLAYER, q, "way", 0.0, Some(to));
                let (from, now) = (awake.unwrap_or(0), self.soc.clock.t);
                let told = super::recall::Haunt { from, times: 1, when: now, ..super::recall::Haunt::new(super::recall::About::Place, Some(l), to.into(), now) };
                self.me().impress(told, 0.55);
                return Some(Then::Nothing);
            }
            (p::HEAD_BELL, Verb::Look) => "look",
            (p::HEAD_BELL, Verb::Tap) => "tap",
            (p::WAKING_FRAME, Verb::Study) => "study",
            (p::HEAD_LAMP | p::HEAD_SIGNAL, Verb::SwitchOn | Verb::SwitchOff) => "pull",
            (p::HEAD_SHELF, Verb::Store) | (p::HEAD_HEAP, _) if v != Verb::Take => {
                // (what there is in the drawers, and what lies there, one sees for oneself)
                self.asks(PLAYER, q, "look");
                return None;
            }
            _ => return None,
        };
        self.enjoy(q);
        self.asks(PLAYER, q, what);
        Some(Then::Nothing)
    }
    /// Which of so many things it is that one is told this time.
    fn goes_round(&mut self, prop: u32, n: usize) -> usize {
        let k = self.heads.busy.rounds.entry(prop).or_insert(0);
        *k += 1;
        (*k - 1) % n
    }
    /// Where the player would want to go, as anybody can see: to eat, to lie down, to be seen to; and otherwise to one place after another that a stranger
    /// asks for.
    fn where_one_would_go(&mut self, q: &Prop) -> Option<((u16, u16), Vec3)> {
        use super::mind::Goal;
        let at = Vec3::from(q.pos);
        let town = self.soc.land.town_at(at.x as i32, at.z as i32)?.place;
        let me = self.soc.p(PLAYER);
        let n = me.need;
        let hurt = me.body.plight() > 0.25;
        let k = self.goes_round(q.id, 4);
        let goals = if hurt { [Goal::Heal, Goal::Eat, Goal::Shop, Goal::Fun] } else if n.food < 0.4 { [Goal::Eat, Goal::Shop, Goal::Heal, Goal::Fun] } else { [Goal::Shop, Goal::Eat, Goal::Refit, Goal::Heal] };
        let far = |l: (u16, u16)| (Vec3::from(self.soc.entry(l)) - at).length();
        (0..4).map(|i| goals[(k + i) % 4]).find_map(|g| self.soc.towns[town as usize].uses[g as usize].iter().map(|l| (town, *l)).filter(|l| self.soc.land.stands(*l) && far(*l) > 9.0).min_by(|a, b| far(*a).total_cmp(&far(*b)))).map(|l| (l, Vec3::from(self.soc.entry(l))))
    }
    /// Who is behind that door, and how many, as somebody would say it who cannot very well lie about it, and has not been told to.
    pub(super) fn who_is_in(&self, l: (u16, u16)) -> (usize, String) {
        let v: Vec<String> = self.soc.present(l).filter(|i| !self.soc.p(*i).prone() && *i != PLAYER).map(|i| self.soc.p(i).given.clone()).take(4).collect();
        let text = match v.len() {
            0 => { let o = self.soc.lots.get(&l).map_or(0, |f| f.owner); if o > PLAYER && self.soc.p(o).alive() { format!("There is nobody in. {} went out. I will say that you were here.", self.soc.p(o).given) } else { "There is nobody in. There has not been anybody in for some time.".into() } }
            1 => format!("{} is in, and has not said that they are not. I will ring.", v[0]),
            _ => format!("{} are in. I will ring.", crate::droid::list(&v)),
        };
        (v.len(), text)
    }
    /// Somebody has knocked where there is somebody in the wall beside the door whose work that is. True, if they see to it.
    pub(super) fn answers_the_door(&mut self, at: Vec3) -> bool {
        let q = self.about(at, 3.2, 3.0, |q| q.kind == p::DOOR_NICHE).into_iter().find(|q| self.whoever_is_in(q.id).into_iter().any(|v| self.soc.p(v.1).wakeful()));
        q.is_some_and(|q| self.asks(PLAYER, &q, "answer").is_some())
    }
}

impl super::society::Society {
    /// What it all comes to in a house, for somebody who has the books of it in their head and nothing else to do.
    pub fn comes_to(&self, l: (u16, u16)) -> String {
        if !self.lots.contains_key(&l) {
            return "Nothing. Nobody has ever written anything down here.".into();
        }
        format!("{} {} {}", self.taken_in(l).0, self.which_way_it_goes(l).0, self.on_the_books(l).0)
    }
    /// The three parts of it, each with the number that it is about: what has come in and gone out;
    pub(super) fn taken_in(&self, l: (u16, u16)) -> (String, f32) {
        let Some(f) = self.lots.get(&l) else { return ("Nothing. Nobody has ever written anything down here.".into(), 0.0) };
        let n = |v: f32| format!("{:.0}", v.max(0.0));
        let text = if f.took + f.paid > 0.5 { format!("{} in since midnight, {} out, and {} in the drawer.", n(f.took), n(f.paid), n(f.coins)) } else { format!("{} in the drawer, and nothing in or out since midnight.", n(f.coins)) };
        (text, f.took - f.paid)
    }
    /// whether it is getting better or worse;
    pub(super) fn which_way_it_goes(&self, l: (u16, u16)) -> (String, f32) {
        let Some(f) = self.lots.get(&l) else { return ("It comes out even. There is nothing on either side.".into(), 0.0) };
        let n = |v: f32| format!("{:.0}", v.max(0.0));
        (if f.earn > 1.0 { format!("It has been leaving {} a day.", n(f.earn)) } else if f.earn < -1.0 { format!("It has been losing {} a day, and I have said so.", n(-f.earn)) } else { "It comes out even, more or less.".into() }, f.earn)
    }
    /// and who is written down there.
    pub(super) fn on_the_books(&self, l: (u16, u16)) -> (String, f32) {
        let hands = self.lots.get(&l).map_or(0, |f| f.staff.iter().filter(|i| self.p(**i).alive()).count());
        let who = match hands { 0 => "There is nobody on the books.".to_string(), 1 => "One on the books.".into(), k => format!("{} on the books.", capital(&super::doing::number(k as i32))) };
        (format!("{who} I am not one of them."), hands as f32)
    }
    /// A line more than was asked, from somebody who has looked at it for longer than anybody: if there is anything that would account for it.
    pub(super) fn why_that_is(&self, l: (u16, u16)) -> Option<String> {
        let f = self.lots.get(&l)?;
        let ill = f.staff.iter().find(|i| self.p(**i).alive() && self.p(**i).body.ill > 0.3).map(|i| format!("{} has been ill, and has said that it is nothing.", self.p(*i).given));
        let sad = f.staff.iter().find(|i| self.p(**i).alive() && self.p(**i).mood.grief > 0.4).map(|i| format!("{} has lost somebody. It is in the figures, if one looks.", self.p(*i).given));
        ill.or(sad).or_else(|| (f.earn < -1.0 && f.owner > PLAYER && self.p(f.owner).coins < 5.0).then(|| format!("{} has put in what there was. There is not any more.", self.p(f.owner).given)))
    }
}
