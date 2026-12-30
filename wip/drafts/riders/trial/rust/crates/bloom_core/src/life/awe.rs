//! What a weapon does to people before anybody has used it, and for a while after somebody has.
//!
//! Having one pointed at them, people do what they are like: put their hands up, go for their own, run, or ask
//! what on earth that is supposed to be. Whoever has felt one before does not need to be shown it twice. Carried
//! past them, a fine one is looked at. Left lying about, one is picked up by somebody who wants it, and wants it
//! for their own reasons: because theirs is worse, because it would fetch something, because it goes with the
//! coat.

use super::arms::{best_slot, nerve, worth_taking, Wish};
use super::item::*;
use super::live::*;
use super::person::{Id, *};
use super::space;
use super::stage::*;
use super::talk::{Say, Topic};
use super::wield::Pull;
use crate::anim::clip::Act;
use crate::anim::wield::Do;
use crate::anim::Stance;
use crate::world::chunk::Reader;
use glam::Vec3;

impl Live {
    /// How far they shrink from whatever is being held up in front of them, 0 .. 1.
    pub fn cringe(&self) -> f32 {
        if self.under.0 == 0 || self.wield.what.raised() { 0.0 } else { (self.heat.fear * 1.2 * (self.under.1 * 4.0).min(1.0)).min(1.0) }
    }
}

impl Stage {
    /// On their feet again. Is whoever did it still about, and what does one do about that?
    pub(super) fn up_again(&mut self, a: &mut Live) -> React {
        if self.soc.p(a.id).made() {
            return self.on_its_feet(a);
        }
        let now = self.soc.clock.t;
        let last = self.soc.p(a.id).lore.dread.iter().filter(|d| d.by != 0 && now - d.when < 240.0).max_by(|x, y| x.when.total_cmp(&y.when)).copied();
        let Some(d) = last else { return React::Startle { t: 0.6 } };
        let there = self.shade(d.by).copied().filter(|s| (s.pos - a.pos).length() < 24.0);
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let deep = d.now(now);
        let Some(s) = there else {
            // gone. And only now does it come to them what that was
            a.feel("fear", 0.3 + 0.4 * deep);
            a.feel("sadness", 0.35 + 0.3 * deep);
            return if a.rng.chance(0.3 + 0.5 * deep) { React::Cower { t: 3.0 + 5.0 * deep } } else { React::Startle { t: 0.8 } };
        };
        a.feel("fear", 0.35 + 0.5 * deep);
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.6, until: self.time + 3.0 };
        let q = self.soc.p(a.id);
        let grown = q.adult(&self.soc.clock);
        let armed = best_slot(q, 5.0, false).is_some_and(|i| q.bag.slots[i].as_ref().is_some_and(|s| s.facts().is_some_and(|f| q.know(&f) > 0.2)));
        let bold = 0.4 * t.aggro - 0.3 * t.neuro + if armed { 0.7 } else { 0.0 } + q.muscle + nerve(q.role) - 0.65 - 1.1 * deep - 0.5 * (1.0 - q.health() / 100.0).clamp(0.0, 1.0);
        if grown && bold > 0.1 && q.body.plight() < 0.6 {
            a.feel("anger", 0.5);
            return React::Fight { foe: s.id, t: 0.01 };
        }
        if a.say.is_none() && a.rng.chance(0.8) {
            let what = d.class.map_or("thing", |c| c.name()).to_string();
            self.utter(a, s.id, &Topic::Arms(Say::After, what));
        }
        let far = (s.pos - a.pos).length();
        if far < 2.4 && s.drawn && a.rng.chance(0.2 + 0.4 * deep) {
            // it is still being held over them
            return if a.rng.chance(0.5) { React::Yield { to: s.id, t: 6.0 } } else { React::Cower { t: 5.0 } };
        }
        React::Flee { from: s.pos, t: 9.0 + 14.0 * deep }
    }

    /// For a moment after a blow nothing gets decided. While that lasts, where their feet take them.
    pub(super) fn reeling(&mut self, a: &mut Live, dt: f32) -> Option<Vec3> {
        if let Some(r) = &mut a.reel {
            r.t += dt;
            if r.t > 40.0 {
                a.reel = None;
            }
        }
        if let Some(v) = self.iron_moment(a, dt) {
            return Some(v);
        }
        let body = &self.soc.p(a.id).body;
        let (alight, limp) = (body.alight, body.limp);
        if a.knee > 0.0 {
            a.knee -= dt;
            if !matches!(a.react, React::Down { .. }) {
                a.stance = if a.knee > 0.0 { Stance::Kneel } else { Stance::Stand };
            }
        }
        if alight > 0.12 && !a.anchored {
            return Some(self.on_fire(a, alight, dt));
        }
        // it takes a moment to find out that an arm is not answering
        if a.ache_t > 0.0 {
            a.ache_t -= dt;
            if a.ache_t <= 0.0 && a.say.is_none() && limp.iter().any(|l| *l > 0.3) && a.daze <= 0.0 {
                let arm = limp[0].max(limp[1]) >= limp[2].max(limp[3]);
                self.utter(a, 0, &Topic::Arms(Say::Numb, if arm { "arm" } else { "leg" }.into()));
            }
        } else if limp.iter().any(|l| *l > 0.85) {
            a.ache_t = 2.6;
        }
        if a.daze > 0.0 {
            a.daze -= dt;
            if !matches!(a.react, React::Down { .. }) {
                a.act = Act::None;
                a.tgt = None;
                return Some(Vec3::ZERO);
            }
        }
        None
    }

    /// Somebody burning runs, and then remembers what one is supposed to do.
    fn on_fire(&mut self, a: &mut Live, alight: f32, dt: f32) -> Vec3 {
        if a.say.is_none() {
            self.utter(a, 0, &Topic::Arms(Say::Burning, String::new()));
        }
        a.feel("fear", dt * 2.0);
        a.feel("pain", dt * 1.5);
        let wits = self.soc.p_mut(a.id).pheno().temper.self_control;
        a.sub += dt;
        if a.sub < 1.4 + 1.6 * (1.0 - wits) {
            // anywhere, as long as it is away from themselves
            let turn = (self.time * 2.3 + a.id as f32).sin() * 1.4;
            let v = dir_of(a.yaw + turn * dt * 3.0);
            self.turn(a, yaw_of(v), dt * 2.0);
            a.act = Act::None;
            a.stance = Stance::Stand;
            return v * 3.4;
        }
        // down, and over and over
        a.stance = Stance::Down;
        a.act = Act::None;
        let b = &mut self.soc.p_mut(a.id).body;
        b.alight = (alight - dt * 0.55).max(0.0);
        if b.alight <= 0.12 {
            b.alight = 0.0;
            a.sub = 0.0;
            a.react = React::Down { t: 1.4 };
        }
        Vec3::ZERO
    }

    /// Weapons in sight: pointed at them, pointed at somebody else, or simply carried by.
    pub(super) fn under_arms(&mut self, a: &mut Live, dt: f32) {
        a.calm += dt;
        a.minds_t -= dt;
        let tick = (self.time * 20.0) as u32 + a.id;
        // put away what is not needed any more; and whoever stands guard stands there with something in their hands
        if tick % 10 == 0 && (a.react.is_none() || matches!(a.react, React::Follow { .. })) && a.calm > 5.0 {
            if a.wield.ready() {
                self.at_ease(a);
            } else if a.wield.piece.is_none() && a.chat.is_none() && !a.busy_with_you && a.hold[1] == 0 && self.on_duty(a) {
                self.shoulder(a);
            }
        }
        // nobody runs, or begs, with it still at their cheek; and nobody goes on holding it on anybody when there is no
        // quarrel any more. (Whoever goes about with somebody fights without leaving off going about with them: while it
        // lasts there is no calm)
        let quarrel = matches!(a.react, React::Fight { .. } | React::Arrest { .. }) || a.calm < 0.3 || matches!(a.plan.front(), Some(Step::Goad { .. }));
        if a.wield.what.raised() && (!quarrel || matches!(a.react, React::Flee { .. } | React::Cower { .. } | React::Yield { .. } | React::Help { .. })) {
            a.wield.begin(Do::Carry, 0.0);
        }
        if tick % 4 != 0 {
            return;
        }
        let me = a.pos + Vec3::Y * a.tall * 0.66;
        let mut worst: Option<(f32, Shade, Glimpse)> = None;
        for s in self.near(a.pos, 32.0) {
            let Some(g) = s.arm.filter(|_| s.id != a.id) else { continue };
            let far = (s.pos - a.pos).length();
            if far > 3.0 && !a.seen.iter().any(|q| q.id == s.id && q.sure > 0.4 && q.t < 0.8) {
                continue;
            }
            let at_me = (g.at(s.eye, me) || g.at(s.eye, a.eye())) && !self.past_them(a, s, &g);
            let v = if at_me { 100.0 } else if g.what.raised() { 20.0 } else { 0.0 } - far;
            if worst.is_none_or(|w| v > w.0) {
                worst = Some((v, *s, g));
            }
        }
        let Some((v, s, g)) = worst else {
            a.under = (0, 0.0);
            return;
        };
        if v > 60.0 {
            a.under = (s.id, if a.under.0 == s.id { a.under.1 + dt * 4.0 } else { dt });
            // (not twitching at everybody who swings round with something in their hand)
            if a.under.1 > 0.22 && (a.minds_t <= 0.0 || matches!(a.react, React::Yield { .. })) && a.daze <= 0.0 {
                self.covered(a, &s, &g);
            }
            return;
        }
        a.under = (0, 0.0);
        if v < 0.0 && a.minds_t <= 0.0 && a.react.is_none() && !a.busy_with_you && (s.pos - a.pos).length() < 8.0 && a.rng.chance(0.03) {
            self.looks_it_over(a, &s, &g);
        }
    }

    /// Does one of the two go about with the other, or both with a third?
    fn along(&self, a: &Live, with: Id) -> bool {
        let (p, q) = (self.soc.p(a.id), self.soc.p(with));
        p.follows == with || a.react == React::Follow { who: with } || q.follows == a.id || p.follows != 0 && p.follows == q.follows
    }
    /// It points this way. But it is in the hands of one of their own, of the watch, of their band, or of whoever they go
    /// about with, and there is a quarrel on: then it is meant for somebody who stands behind them, and they know that.
    fn past_them(&self, a: &Live, s: &Shade, g: &Glimpse) -> bool {
        if s.id == 0 || super::beast::is_beast(s.id) {
            return false;
        }
        let (p, q) = (self.soc.p(a.id), self.soc.p(s.id));
        // (whoever has come with others to rob a town has them for a band, whatever they are at home)
        let party = self.soc.raider(a.id);
        let mates = s.id != PLAYER && (p.role.law() && q.role.law() || p.role == Role::Raider && q.role == Role::Raider && p.town == q.town || party.is_some() && party == self.soc.raider(s.id));
        let quarrel = || matches!(g.what, Do::Fire | Do::Swing(_)) || if s.id == PLAYER { self.shades.iter().any(|q| q.foe == PLAYER || q.kind == Being::Machine && !q.down) } else { self.get(s.id).is_some_and(|l| l.calm < 0.3 || l.react.urgent()) };
        (mates || self.along(a, s.id)) && quarrel()
    }
    /// It is pointed at them.
    fn covered(&mut self, a: &mut Live, s: &Shade, g: &Glimpse) {
        if let React::Yield { to, t } = a.react {
            // nobody puts their hands down before it is lowered, nor before the others are, if there are more of them
            a.react = React::Yield { to, t: t.max(1.6) };
            return;
        }
        if a.react.urgent() || a.bound != Bound::Free || a.ride.is_some() || matches!(a.plan.front(), Some(Step::Stay(Stay::Bed))) {
            return;
        }
        let (f, now) = (g.piece.facts(), self.soc.clock.t);
        let ph = self.soc.p_mut(a.id).pheno();
        let q = self.soc.p(a.id);
        let grown = q.adult(&self.soc.clock);
        let far = (s.pos - a.pos).length();
        let name = g.piece.class.name().to_string();
        a.minds_t = a.rng.range(3.0, 6.0);
        a.focus = Focus { at: s.eye, who: s.id, pull: 1.6, until: self.time + 2.0 };
        if g.piece.class.reach_is_short() && far > f.reach + 1.6 {
            // a blade at the other end of the street is a man with a blade
            a.feel("fear", 0.12);
            return;
        }
        if !q.sees_weapon(&f) {
            // some sort of lamp?
            a.feel("surprise", 0.45);
            if a.say.is_none() {
                self.utter(a, s.id, &Topic::Arms(Say::What, f.name.clone()));
            }
            a.react = React::Gawk { at: s.pos, who: s.id, t: 2.4 };
            a.minds_t = 9.0;
            return;
        }
        let dread = q.flinches(&f, now);
        let t = q.tie(s.id).copied();
        let (like, trust) = t.map_or((0.0, 0.0), |t| (t.like, t.trust));
        let law = q.role.law();
        if (like > 0.5 && trust > 0.2 || self.along(a, s.id)) && dread < 0.3 && !matches!(g.what, Do::Fire | Do::Swing(_)) {
            a.feel("surprise", 0.3);
            if a.say.is_none() {
                self.utter(a, s.id, &Topic::Arms(Say::Elsewhere, name));
            }
            a.minds_t = 12.0;
            return;
        }
        let armed = super::fight::best_arm(q, false).is_some();
        let hum = 0.25 * g.charge * (f.harm == How::Shock) as u8 as f32;
        let awe = 0.55 * f.dire + 0.9 * dread + hum;
        a.feel("fear", (0.30 + awe + 0.2 * ph.temper.neuro).min(1.0));
        a.feel("surprise", 0.5);
        let bold = 0.45 * ph.temper.aggro + 0.35 * ph.temper.self_control - 0.45 * ph.temper.neuro + 0.5 * q.role.armed() as u8 as f32 + 0.6 * law as u8 as f32 + 0.25 * armed as u8 as f32 + 0.25 * q.skill(Skill::Fight) - awe - 0.2;
        // to have a weapon held on one is something done to one
        if s.id != 0 && s.kind != Being::Machine {
            let town = q.town;
            if !q.memory.iter().any(|m| m.act == Deed::Menaced && m.by == s.id && (now - m.when).abs() < 60.0) {
                self.soc.deed(Deed::Menaced, s.id, a.id, town, None, name.clone());
                let seen = self.onlookers(&[s.id, a.id]);
                self.soc.wrong(Deed::Menaced, s.id, a.id, Deed::Menaced.weigh().0, a.pos.into(), &seen);
                let k = self.soc.p_mut(a.id).tie_mut(s.id, now);
                (k.fear, k.trust, k.like) = ((k.fear + 0.25 + 0.3 * awe).min(1.0), (k.trust - 0.3).max(-1.0), (k.like - 0.15).max(-1.0));
            }
        }
        a.chat = None;
        a.halt();
        let mut say = Topic::Arms(if dread > 0.18 { Say::Again } else { Say::Covered }, name);
        a.react = if !grown {
            React::Flee { from: s.pos, t: 10.0 }
        } else if bold > 0.42 && (armed || far < 2.5) {
            say = if law { Topic::Halt } else { Topic::Threat };
            if law && s.kind != Being::Machine { React::Arrest { who: s.id, t: 0.0 } } else { React::Fight { foe: s.id, t: 0.0 } }
        } else if far > 13.0 || f.piece.class.reach_is_short() && far > 3.2 {
            React::Flee { from: s.pos, t: 9.0 }
        } else if dread > 0.55 && a.rng.chance(0.4) {
            // they would do anything not to have that again
            React::Cower { t: 5.0 }
        } else {
            React::Yield { to: s.id, t: 3.0 }
        };
        if a.say.is_none() || dread > 0.18 {
            self.utter(a, s.id, &say);
        }
    }

    /// Somebody goes by with a weapon on them, or in their hand and lowered.
    fn looks_it_over(&mut self, a: &mut Live, s: &Shade, g: &Glimpse) {
        let (f, now) = (g.piece.facts(), self.soc.clock.t);
        let grown = self.soc.p(a.id).adult(&self.soc.clock);
        let liking = self.soc.p_mut(a.id).fancy(&f, now);
        let q = self.soc.p(a.id);
        let dread = q.flinches(&f, now);
        a.minds_t = a.rng.range(20.0, 60.0);
        let name = f.name.clone();
        if dread > 0.15 {
            // it is only being carried. They know that
            a.feel("fear", 0.3 + 0.6 * dread);
            a.focus = Focus { at: s.pos + Vec3::Y, who: s.id, pull: 1.4, until: self.time + 1.6 };
            a.elbow = Some(s.pos);
            if dread > 0.5 && (s.pos - a.pos).length() < 4.5 && !self.soc.p(a.id).role.law() {
                self.utter(a, s.id, &Topic::Arms(Say::Again, g.piece.class.name().into()));
                a.react = React::Flee { from: s.pos, t: 4.0 };
            }
            return;
        }
        if !q.sees_weapon(&f) {
            if a.rng.chance(0.4) {
                a.focus = Focus { at: s.pos + Vec3::Y, who: s.id, pull: 1.2, until: self.time + 2.5 };
                self.utter(a, s.id, &Topic::Arms(Say::What, f.name.clone()));
            }
            return;
        }
        if liking > 0.34 && grown {
            a.focus = Focus { at: s.pos + Vec3::Y, who: s.id, pull: 1.3, until: self.time + 3.0 };
            a.feel("joy", 0.15);
            if a.chat.is_none() && a.rng.chance(0.55) {
                self.utter(a, s.id, &Topic::Arms(Say::Nice, name));
            }
            let w = &mut self.soc.p_mut(a.id).lore.wish;
            if w.is_none_or(|w| w.want < liking) {
                *w = Some(Wish { class: g.piece.class, maker: Some(g.piece.maker), piece: Some(g.piece), want: liking, since: now, whose: s.id });
            }
        } else if liking < -0.42 && grown && a.chat.is_none() && a.rng.chance(0.3) {
            self.utter(a, s.id, &Topic::Arms(Say::Ugly, name));
        }
    }

    /// Nothing has happened for a while. Whoever carries one for a living has it in their hands all the same, when
    /// they are on duty; everybody else puts it away.
    fn at_ease(&mut self, a: &mut Live) {
        let long = a.wield.class().is_some_and(|c| c.is_long());
        if long && self.on_duty(a) {
            a.wield.go_on(Do::Carry);
        } else {
            // (also one that they were turning over when something else came up)
            a.wield.stow();
        }
        (a.fumble, a.burst, a.warned) = (0.0, 0, 0);
    }

    /// Standing guard, walking a beat, out after game.
    fn on_duty(&self, a: &Live) -> bool {
        self.soc.p(a.id).role.armed() && a.bound == Bound::Free && !a.anchored && self.soc.errands[a.id as usize].as_ref().is_some_and(|e| matches!(e.goal, super::mind::Goal::Guard) || matches!(self.soc.p(a.id).role, Role::Hunter | Role::Raider) && matches!(e.goal, super::mind::Goal::Work | super::mind::Goal::Forage | super::mind::Goal::Explore))
    }
    /// The longest thing they have, in both hands and pointed at nobody.
    fn shoulder(&mut self, a: &mut Live) {
        let q = self.soc.p(a.id);
        let best = q.bag.slots.iter().enumerate().filter_map(|(i, s)| { let p = s.as_ref()?.piece?; (p.class.is_long() && q.know(&p.facts()) > 0.3).then(|| (p.facts().value, i)) }).max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = best {
            self.draw(a, i);
        }
    }

    // ------------------------------------------------------------- what is lying about

    /// Is there a weapon in sight that nobody is holding, and do they want it?
    pub(super) fn eye_arms(&mut self, a: &mut Live) -> bool {
        if a.wield.busy() || a.bound != Bound::Free || a.ride.is_some() || a.chat.is_some() || a.busy_with_you {
            return false;
        }
        let clock = self.soc.clock;
        // (a child, or somebody who has been told not to)
        if !self.soc.p(a.id).adult(&clock) || self.soc.p(a.id).made() {
            return false;
        }
        let danger = a.heat.fear.max(1.0 - self.soc.p(a.id).need.safety);
        let mut best: Option<(f32, Step, Vec3)> = None;
        let mut add = |v: f32, s: Step, at: Vec3| if v > 0.34 && best.as_ref().is_none_or(|b| v > b.0) {
            best = Some((v, s, at));
        };
        let around: Vec<(u32, Vec3, Stack)> = self.things.iter().filter(|t| t.rest && t.stack.piece.is_some() && (t.pos - a.pos).length() < 14.0).map(|t| (t.id, t.pos, t.stack.clone())).collect();
        for (id, at, s) in around {
            let far = (at - a.pos).length();
            let v = worth_taking(self.soc.p_mut(a.id), &s, &clock, danger) - far * 0.012;
            add(v, Step::Arm { thing: id }, at);
        }
        // and whoever is past needing theirs
        let dead: Vec<(Id, Vec3)> = self.shades.iter().filter(|s| s.kind == Being::Person && s.down && (s.pos - a.pos).length() < 12.0 && !self.soc.p(s.id).alive()).map(|s| (s.id, s.pos)).collect();
        for (id, at) in dead {
            let v: Vec<Stack> = self.soc.p(id).bag.slots.iter().flatten().filter(|s| s.piece.is_some()).cloned().collect();
            for mut s in v {
                s.owner = id;
                let v = worth_taking(self.soc.p_mut(a.id), &s, &clock, danger) - (at - a.pos).length() * 0.012 - 0.10;
                add(v, Step::Strip { who: id }, at);
            }
        }
        let Some((_, step, at)) = best else { return false };
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        if space::sight(&mut r, a.eye(), at + Vec3::Y * 0.4) < 0.4 {
            return false;
        }
        a.plan.push_front(step);
        a.plan.push_front(Step::Go { to: at, ok: 1.0, pace: if danger > 0.5 { Pace::Run } else { Pace::Walk } });
        a.t = 0.0;
        true
    }

    /// Down on one knee, and it is theirs. True when that is over.
    pub(super) fn pick_arm(&mut self, a: &mut Live, thing: u32, dt: f32) -> bool {
        let Some(i) = self.things.iter().position(|t| t.id == thing) else { return true };
        let at = self.things[i].pos;
        if (at - a.pos).length() > 2.4 {
            return true;
        }
        self.turn(a, yaw_of(at - a.pos), dt);
        a.stance = Stance::Kneel;
        a.act = Act::PickUp;
        a.tgt = Some(at);
        a.sub += dt;
        if a.sub < 0.85 {
            return false;
        }
        a.sub = 0.0;
        a.stance = Stance::Stand;
        a.act = Act::None;
        a.tgt = None;
        let t = self.things.swap_remove(i);
        self.has_got(a, t.stack);
        true
    }
    /// The same off somebody who will not miss it.
    pub(super) fn strip(&mut self, a: &mut Live, who: Id, dt: f32) -> bool {
        let Some(s) = self.shade(who).copied().filter(|s| (s.pos - a.pos).length() < 2.6) else { return true };
        if self.soc.p(who).alive() {
            return true;
        }
        self.turn(a, yaw_of(s.pos - a.pos), dt);
        a.stance = Stance::Kneel;
        a.act = Act::Sew;
        a.tgt = Some(s.pos + Vec3::Y * 0.2);
        a.sub += dt;
        if a.sub < 1.9 {
            return false;
        }
        a.sub = 0.0;
        a.stance = Stance::Stand;
        a.act = Act::None;
        a.tgt = None;
        let clock = self.soc.clock;
        let v: Vec<(usize, Stack)> = self.soc.p(who).bag.slots.iter().enumerate().filter_map(|(i, s)| s.clone().filter(|s| s.piece.is_some()).map(|s| (i, s))).collect();
        let mut best: Option<(f32, usize)> = None;
        for (i, s) in v {
            let w = worth_taking(self.soc.p_mut(a.id), &s, &clock, 0.3);
            if best.is_none_or(|b| w > b.0) {
                best = Some((w, i));
            }
        }
        if let Some((_, i)) = best {
            let mut s = self.soc.p_mut(who).bag.slots[i].take().expect("found it there");
            // (a dead man's gun is nobody's; everybody who saw it knows whose it was)
            s.owner = 0;
            // and what goes in it
            let ammo = s.arms().map_or(0, |p| feed(p.class));
            if ammo != 0 {
                let n = self.soc.p(who).bag.count(ammo).min(40) as u16;
                let n = self.soc.p_mut(who).bag.take(ammo, n);
                if n > 0 {
                    self.soc.p_mut(a.id).bag.add(Stack::new(ammo, n));
                }
            }
            self.has_got(a, s);
        }
        true
    }
    /// It is in their hands. Now what is it?
    pub(super) fn has_got(&mut self, a: &mut Live, s: Stack) {
        let (Some(p), Some(f)) = (s.arms(), s.facts()) else { return };
        let now = self.soc.clock.t;
        self.events.push(Event::Sound { name: "arm.draw", at: a.pos + Vec3::Y, loud: 0.5 });
        let load = s.data as u16;
        // (what belonged to somebody else belongs to them now, as far as they are concerned)
        let theft = s.owner != 0 && s.owner != a.id && self.soc.p(s.owner).alive();
        let from = s.owner;
        if self.soc.p_mut(a.id).bag.add(Stack { owner: 0, ..s }).is_some() {
            return;
        }
        if theft {
            let seen = self.onlookers(&[a.id]);
            self.soc.wrong(Deed::Stole, a.id, from, Deed::Stole.weigh().0 * 0.5, a.pos.into(), &seen);
        }
        let liking = self.soc.p_mut(a.id).fancy(&f, now);
        let q = self.soc.p_mut(a.id);
        let know = q.know(&f);
        q.lore.learn(&p, 0.04);
        if q.lore.wish.is_some_and(|w| w.piece == Some(p) || w.class == p.class) {
            q.lore.wish = None;
        }
        let note = bloom_arms::name::called(&f);
        q.remember(Memory { when: now, act: Deed::Found, by: a.id, to: 0, place: q.town, feel: 0.2 + 0.4 * liking.max(0.0), sure: 1.0, from: 0, note });
        a.wield.manner = (a.id.wrapping_mul(0x9E37_79B9) >> 24) as u8;
        a.wield.take(p, load, 3.0);
        a.hold = [0, id_of(p.class)];
        a.calm = 0.0;
        a.feel("joy", 0.25 * liking.max(0.0));
        a.wield.begin(if know < 0.25 { Do::Puzzle } else { Do::Admire }, 0.0);
        let secs = if know < 0.25 { a.rng.range(3.5, 7.0) } else { 1.4 + 3.0 * liking.max(0.0) };
        a.plan.push_front(Step::Admire { secs });
        a.t = 0.0;
        if a.say.is_none() {
            let t = if know < 0.25 { Say::Puzzle } else if liking > 0.1 { Say::Mine } else { return };
            self.utter(a, 0, &Topic::Arms(t, f.name.clone()));
        }
    }
    /// Turned over for a while. Whoever does not know what it is may find out.
    pub(super) fn turn_over(&mut self, a: &mut Live, secs: f32, dt: f32) -> bool {
        let Some(f) = a.wield.facts() else { return true };
        a.calm = 0.0;
        let at = a.pos + dir_of(a.yaw) * 0.4 + Vec3::Y * a.tall * 0.62;
        a.focus = Focus { at, who: 0, pull: 1.5, until: self.time + 0.3 };
        if a.wield.what == Do::Puzzle && a.wield.load > 0 && a.rng.chance(dt * 0.05) {
            let mut r = a.rng.fork("thumb");
            a.wield.wont = self.soc.has_to_agree(&f.piece);
            if a.wield.pull(&mut r, 0.5) == Pull::Bang {
                let arm = self.arm_in_hand(a, 0.5);
                let dir = Vec3::new(a.rng.gauss() * 0.7, a.rng.range(-0.8, 1.0), a.rng.gauss() * 0.7).normalize_or(Vec3::Y);
                self.discharge(a.id, &arm, at + dir * 0.3, dir, 2.0, 1.0, 0.0);
                self.soc.p_mut(a.id).lore.learn(&f.piece, 0.4);
                self.tell_bag(a);
                a.feel("surprise", 1.0);
                a.feel("fear", 0.5);
                self.utter(a, 0, &Topic::Arms(Say::Oops, String::new()));
                a.react = React::Startle { t: 0.9 };
                return true;
            }
        }
        if a.t < secs {
            return false;
        }
        let now = self.soc.clock.t;
        self.soc.p_mut(a.id).lore.learn(&f.piece, 0.05);
        // not worth the weight of it?
        if self.soc.p_mut(a.id).fancy(&f, now) < -0.30 && f.value < 30.0 && !self.soc.p(a.id).role.armed() {
            let v = dir_of(a.yaw) * 1.2 + Vec3::Y;
            self.drop_arm(a, v);
        } else {
            a.wield.stow();
        }
        true
    }
}

/// Is it something that has to touch one to do anything?
pub trait Short {
    fn reach_is_short(self) -> bool;
}
impl Short for Class {
    fn reach_is_short(self) -> bool {
        !self.flies()
    }
}

#[cfg(test)]
mod tests {
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::trek::{Aim, Leg};
    use super::*;
    use crate::anim::wield::Grasp;

    /// Somebody grown, of no particular trade, on a level floor, with nothing on them but this.
    fn somebody(st: &mut Stage, at: Vec3, p: Piece) -> Id {
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && !p.role.armed() && p.role != Role::Stock && !st.at.contains_key(i) }).expect("somebody");
        st.live.push(Some(Box::new(Live::new(id, at, 0.0, 1.7, 7))));
        st.at.insert(id, st.live.len() - 1);
        st.soc.live.insert(id);
        let q = st.soc.p_mut(id);
        (q.bag, q.lore) = (Bag::sized(12), Default::default());
        q.ties.clear();
        q.bag.add(Stack::armed(p));
        id
    }

    /// However a quarrel has ended, by a word, by a bribe, or because there is nobody left to have it with, the weapon is
    /// not held on anybody a moment later, and is put away after a while. So is one that they were turning over when
    /// something else came up; and whoever goes about with somebody does not go about with a rifle at their cheek.
    #[test]
    fn it_is_put_away_in_the_end() {
        let mut st = Stage::new(world(5), floor());
        let p = Piece::plain(Class::Rifle);
        let id = somebody(&mut st, Vec3::new(5.0, 64.0, 5.0), p);
        for react in [React::None, React::Follow { who: PLAYER }] {
            for what in [Do::Aim, Do::Warn, Do::Block, Do::Fire, Do::Ready, Do::Admire, Do::Puzzle, Do::Offer] {
                let mut a = st.live[0].take().expect("there");
                a.wield.take(p, 3, 9.0);
                a.wield.begin(what, 0.0);
                (a.react, a.calm) = (react, 0.0);
                let mut held = 0.0f32;
                for k in 0..200 {
                    a.react = react;
                    st.time += 0.05;
                    st.handle_arms(&mut a, 0.05);
                    st.under_arms(&mut a, 0.05);
                    if a.wield.what.raised() {
                        held = (k + 1) as f32 * 0.05;
                    }
                }
                assert!(held < 0.5, "{what:?}, {react:?}: held up for {held} s, with nobody there");
                assert!(a.wield.piece.is_none(), "{what:?}, {react:?}: ten seconds later {:?}", a.wield.what);
                st.live[0] = Some(a);
            }
        }
        assert!(st.soc.p(id).bag.iter().any(|s| s.piece == Some(p) && s.data == 3));
    }

    /// Two of the watch with whoever they are after between them: each has the other's weapon pointing his way, and knows
    /// whom it is meant for. So do two out of one band, also when it is a baker and a smith who have come with others to rob a
    /// town; and a baker who only stands there does not know it, and is afraid.
    #[test]
    fn the_watch_does_not_take_itself_in() {
        let mut st = Stage::new(world(5), floor());
        let (a, b) = (somebody(&mut st, Vec3::new(5.0, 64.0, 5.0), Piece::plain(Class::Pistol)), somebody(&mut st, Vec3::new(5.0, 64.0, 7.4), Piece::plain(Class::Carbine)));
        let town = st.soc.p(a).town;
        for (x, y, party, ours) in [(Role::Guard, Role::Guard, false, true), (Role::Soldier, Role::Captain, false, true), (Role::Raider, Role::Raider, false, true), (Role::Baker, Role::Guard, false, false), (Role::Guard, Role::Raider, false, false), (Role::Baker, Role::Smith, false, false), (Role::Baker, Role::Smith, true, true)] {
            (st.soc.p_mut(a).role, st.soc.p_mut(b).role) = (x, y);
            st.soc.storming = party;
            if party {
                let t = &mut st.soc.treks[0];
                (t.leg, t.aim, t.who) = (Leg::Fall, Aim::Raid(town), vec![a, b]);
            }
            for i in [a, b] {
                let q = st.soc.p_mut(i);
                (q.town, q.memory) = (town, vec![]);
                q.ties.clear();
            }
            let at = st.get(a).expect("there").eye();
            let l = st.get_mut(b).expect("there");
            l.wield.take(Piece::plain(Class::Carbine), 9, 9.0);
            l.wield.begin(Do::Aim, 0.0);
            l.wield.at = Some(at);
            let mut l = st.live[0].take().expect("there");
            (l.react, l.minds_t, l.under) = (React::None, 0.0, (0, 0.0));
            st.live[0] = Some(l);
            for _ in 0..40 {
                st.glance_for_test();
                let mut l = st.live[0].take().expect("there");
                st.time += 0.05;
                st.under_arms(&mut l, 0.05);
                st.live[0] = Some(l);
            }
            let did = st.get(a).expect("there").react;
            assert_eq!(did.is_none(), ours, "{x:?} in front of {y:?}, {party}: {did:?}");
            assert_eq!(st.soc.p(a).memory.iter().any(|m| m.act == Deed::Menaced && m.to == a), !ours, "{x:?} in front of {y:?}");
        }
    }

    /// Whoever goes about with the player and has got between his rifle and what it is meant for does not take it for a
    /// quarrel. Anybody else who stands there does something about it, and remembers it.
    #[test]
    fn it_is_meant_for_somebody_else() {
        for what in [Do::Aim, Do::Fire] {
            for friend in [true, false] {
                let mut st = Stage::new(world(5), floor());
                let id = somebody(&mut st, Vec3::new(5.0, 64.0, 5.0), Piece::plain(Class::Pistol));
                if friend {
                    st.soc.p_mut(id).follows = PLAYER;
                }
                let start = if friend { React::Follow { who: PLAYER } } else { React::None };
                st.get_mut(id).expect("there").react = start;
                st.you = You { pos: Vec3::new(5.0, 64.0, 7.4), eye: Vec3::new(5.0, 65.6, 7.4), look: Vec3::new(0.0, -0.16, -1.0).normalize(), here: true, drawn: true, arm: Some(Grasp { what, ..Grasp::of(Piece::plain(Class::Rifle)) }), ..Default::default() };
                let mut did = React::None;
                for _ in 0..40 {
                    st.glance_for_test();
                    let mut a = st.live[0].take().expect("there");
                    st.time += 0.05;
                    st.under_arms(&mut a, 0.05);
                    if a.react != start {
                        did = a.react;
                    }
                    st.live[0] = Some(a);
                }
                assert_eq!(did.is_none(), friend, "{what:?}: {did:?}");
                assert_eq!(st.soc.p(id).memory.iter().any(|m| m.act == Deed::Menaced), !friend);
            }
        }
    }
}
