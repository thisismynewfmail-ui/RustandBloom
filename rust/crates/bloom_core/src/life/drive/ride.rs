//! What the player can do with a vehicle, and what other people make of that.
//!
//! Getting in and out, the back, the lock, the tank, the hammer. Whoever has the keys, or leave, or
//! nobody to ask, just gets in; anybody else is stealing it, and somebody may be looking.

use super::roll::is_team;
use super::*;
use crate::life::beast::Urge;
use crate::life::hands::{Box_, Then, Verb};
use crate::life::item::{Stack, CELL, CHARCOAL, COAL, FUEL_CAN, IRON_INGOT, KEYS, LOCKPICK, OIL, PROP0, SCRAP};
use crate::life::item::Skill;
use crate::life::live::{Live, Pace, React};
use crate::life::person::{Id, PLAYER};
use crate::life::space;
use crate::life::stage::{Event, Noise, Plea, Reach, Stage};
use crate::time::DAY;
use crate::world::block;
use crate::world::chunk::Reader;
use crate::world::props;
use glam::{Quat, Vec2};

/// Which bit of it one is standing at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side { Seat(u8), Back, Hood }

/// How much of a tank is in a can, and how much a cell or a shovel of coal is worth.
const CAN: f32 = 0.45;

impl Stage {
    /// The first vehicle along the line of sight, nearer than `far`.
    pub fn aim_wheels(&self, eye: Vec3, dir: Vec3, far: f32) -> Option<(Vid, Side, Vec3, f32)> {
        let mut best: Option<(Vid, Side, Vec3, f32)> = None;
        for v in self.soc.fleet.near.iter().filter_map(|i| self.soc.fleet.get(*i)).filter(|v| v.placed && (v.pos - eye).length() < far + 5.0) {
            let q = Quat::from_rotation_y(v.yaw) * Quat::from_rotation_x(v.m.pitch) * Quat::from_rotation_z(v.m.roll);
            let (o, d) = (q.inverse() * (eye - v.pos), q.inverse() * dir);
            let inv = d.map(|k| if k.abs() < 1e-6 { 1e6 } else { 1.0 / k });
            // (a bicycle is mostly air: one points at where it is)
            let grow = if v.spec().leans() { 0.12 } else { 0.02 };
            for h in v.spec().hull {
                let h = h.map(|k| k / 32.0);
                let Some((t, _)) = space::ray_box(o, inv, Vec3::new(h[0] - grow, (h[1] - 0.2).max(0.0), h[2] - grow), Vec3::new(h[3] + grow, h[4] + grow, h[5] + grow)) else { continue };
                if t > far || best.as_ref().is_some_and(|b| b.3 <= t) {
                    continue;
                }
                let p = o + d * t;
                best = Some((v.id, v.side(p), eye + dir * t, t));
            }
        }
        best
    }

    /// May the player simply get in?
    pub fn leave_to(&self, v: &Vehicle) -> bool {
        let me = self.soc.p(PLAYER);
        let keys = me.bag.iter().chain(me.hand.iter()).any(|s| s.id == KEYS && s.data == v.id);
        let lent = v.lent.is_some_and(|(who, till)| who == PLAYER && self.soc.clock.t < till);
        let house = v.house.is_some_and(|h| me.post.is_some_and(|w| (w.town, w.lot) == h) || self.soc.lots.get(&h).is_some_and(|f| f.owner == PLAYER));
        v.owner == PLAYER || keys || lent || house || v.owner == 0 && v.house.is_none() || v.owner != 0 && v.owner == me.partner
    }
    /// Whose is it, if taking it would be theft?
    fn wronged(&self, v: &Vehicle) -> Id {
        if self.leave_to(v) || v.thief == PLAYER { return 0 }
        if v.owner != 0 { v.owner } else { v.house.and_then(|h| self.soc.lots.get(&h)).map_or(0, |f| f.owner) }
    }

    /// What can be done with it, likeliest first.
    pub fn wheel_verbs(&self, id: Vid, side: Side) -> Vec<Verb> {
        let Some(v) = self.soc.fleet.get(id) else { return vec![] };
        let s = v.spec();
        let mut out = vec![];
        let free = self.leave_to(v);
        let shut = v.locked && !free;
        let bag = &self.soc.p(PLAYER).bag;
        let (fuel, tools) = (self.fuel_in_hand(v).is_some(), bag.count(PROP0 + props::p::TOOLBOX) > 0);
        if v.down {
            out.push(Verb::Right);
        }
        let hauls = v.crew[0] > PLAYER && v.m.speed() < 2.5;
        let mut seat = vec![];
        if hauls && !self.friendly(v.crew[0]) {
            seat.push(Verb::Haul);
        }
        if shut {
            seat.push(Verb::Force);
            if bag.count(LOCKPICK) > 0 {
                seat.insert(0, Verb::Pick);
            }
        } else if v.free_seat(v.crew[0] == 0).is_some() && !v.down {
            seat.insert(0, if s.power == Power::Hands { Verb::Shafts } else if s.leans() || matches!(s.power, Power::Beast | Power::Oars) { Verb::Mount } else { Verb::Board });
        }
        match side {
            Side::Seat(_) => out.extend(seat.iter().copied()),
            Side::Back => {
                if s.boot > 0 && !shut { out.push(Verb::Back) }
                out.extend(seat.iter().copied());
            }
            Side::Hood => {}
        }
        if s.floats() && !v.m.afloat && v.crew == [0; 6] {
            out.insert(0, Verb::Launch);
        }
        if s.team > 0 && v.team.len() < s.team && self.spare_beast(v).is_some() {
            out.insert(0, Verb::Harness);
        }
        if s.motor() && fuel && v.fuel < 0.95 { out.push(Verb::Fill) }
        if tools && (v.wear() > 0.02 || v.harm.glass != 0 || v.harm.lamps != 0) { out.push(Verb::Mend) }
        if side == Side::Hood { out.extend(seat) }
        if free && s.motor() && v.crew == [0; 6] { out.push(if v.locked { Verb::Unlock } else { Verb::Lock }) }
        if tools && v.harm.works > 0.9 && (free || v.owner == 0) { out.push(Verb::Strip) }
        out.dedup();
        out
    }

    /// Its name, and what can be seen of the state it is in.
    pub fn wheel_label(&self, id: Vid, _side: Side) -> (String, String) {
        let Some(v) = self.soc.fleet.get(id) else { return Default::default() };
        let mut say: Vec<String> = vec![];
        if v.owner == PLAYER {
            say.push("yours".into());
        } else if v.owner != 0 {
            let q = self.soc.p(v.owner);
            let known = self.soc.p(PLAYER).tie(v.owner).is_some_and(|t| t.known > 0.05) || v.lent.is_some();
            say.push(if known { format!("{}'s", q.given) } else { "somebody's".into() });
        } else if let Some(h) = v.house {
            say.push(crate::civ::arch::title(self.soc.arch(h), self.soc.land.towns[h.0 as usize].culture).to_string());
        }
        if v.locked && v.crew == [0; 6] { say.push("locked".into()) }
        if v.down { say.push("on its side".into()) }
        if v.harm.works > 0.9 { say.push("wrecked".into()) } else if v.wear() > 0.35 { say.push("badly knocked about".into()) } else if v.wear() > 0.12 { say.push("dented".into()) }
        if v.spec().motor() && v.fuel < 0.12 && (self.leave_to(v)) { say.push(if v.fuel <= 0.0 { "empty".into() } else { "nearly empty".into() }) }
        if v.blood > 0.25 { say.push("blood on it".into()) }
        if v.spec().team > 0 && v.team.is_empty() { say.push("nothing to pull it".into()) }
        (v.title(), say.join(", "))
    }

    /// Everything there is to know about one, for whoever is looking under the skin of the world.
    pub fn bonnet(&self, id: Vid) -> Option<(String, Vec<(&'static str, String)>)> {
        let v = self.soc.fleet.get(id)?;
        let s = v.spec();
        let who = |i: Id| if i == 0 { "nobody".to_string() } else if i == PLAYER { "you".into() } else { self.soc.p(i).name() };
        let of = |h: (u16, u16)| self.soc.lots.get(&h).map(|f| f.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| crate::civ::arch::title(self.soc.arch(h), self.soc.land.towns[h.0 as usize].culture).to_string());
        let mut out = vec![("whose", if v.owner != 0 { who(v.owner) } else { v.house.map_or("nobody's".into(), of) }), ("at the wheel", who(v.crew[0]))];
        if v.thief != 0 {
            out.push(("taken by", who(v.thief)));
        }
        let trip = self.soc.fleet.trips.values().find(|t| t.id == id);
        let where_to = |p: Vec3| self.soc.land.lot_at(p.x as i32, p.z as i32).map(of).or_else(|| self.soc.land.town_at(p.x as i32, p.z as i32).map(|t| self.soc.land.history.places[t.place as usize].name.clone())).unwrap_or_else(|| "the country".into());
        if let Some(a) = &v.auto {
            let end = a.end.0;
            out.push(("going to", format!("by {}, {:.0} m", where_to(end), a.left(Vec2::new(v.pos.x, v.pos.z)))));
            out.push(("corner", format!("{} of {}, no faster than {:.0}", a.i + 1, a.line.len(), a.limit.min(30.0) * 3.6)));
            out.push(("held up by", if a.why.is_empty() { "nothing".into() } else { a.why.to_string() }));
        } else if let Some(t) = trip {
            out.push(("due", format!("by {} in {:.0} min", where_to(t.to.0), t.due - self.soc.clock.t)));
        }
        out.push(("speed", format!("{:.1} km/h, {:.0}% of its revs", v.m.speed() * 3.6, v.m.revs * 100.0)));
        out.push(("pedals", format!("{:+.2}, wheel {:+.2}{}", v.want.gas, v.want.turn, if v.want.hand { ", hand brake" } else { "" })));
        if s.motor() {
            out.push(("in the tank", format!("{:.0}%{}", v.fuel * 100.0, if v.electric() { ", a battery" } else if s.power == Power::Steam { ", of coal" } else { "" })));
        } else if s.team > 0 {
            out.push(("in front", if v.team.is_empty() { format!("{} not here", v.horses) } else { v.team.iter().filter_map(|b| self.beast(*b)).map(|b| if b.name.is_empty() { format!("a {}", crate::life::beast::KINDS[b.kind as usize].name) } else { b.name.clone() }).collect::<Vec<_>>().join(", ") }));
        }
        out.push(("under the wheels", format!("{:.2} {:.2} {:.2} {:.2}, slides {:.2}", v.m.load[0], v.m.load[1], v.m.load[2], v.m.load[3], v.m.skid)));
        out.push(("knocks", format!("front {:.2} rear {:.2} left {:.2} right {:.2}, engine {:.2}", v.harm.front, v.harm.rear, v.harm.left, v.harm.right, v.harm.works)));
        out.push(("in the back", format!("{} things, {} km behind it", v.boot.slots.iter().flatten().count(), (v.far / 1000.0).round())));
        out.push(("state", if v.m.asleep { "at rest".into() } else if v.m.afloat { "afloat".into() } else if v.m.air > 0.05 { "in the air".into() } else { "rolling".into() }));
        Some((format!("{} {}{}", v.title(), v.plate(), if v.locked { ", locked" } else { "" }), out))
    }

    fn friendly(&self, id: Id) -> bool {
        let q = self.soc.p(id);
        q.follows == PLAYER || q.partner == PLAYER || q.tie(PLAYER).is_some_and(|t| t.like > 0.35 && t.trust > 0.1) || self.get(id).is_some_and(|a| matches!(a.react, React::Follow { who: PLAYER }))
    }

    /// Something in the player's bag that this one runs on.
    fn fuel_in_hand(&self, v: &Vehicle) -> Option<u16> {
        let bag = &self.soc.p(PLAYER).bag;
        let has = |i: u16| bag.count(i) > 0;
        match v.spec().power {
            Power::Steam => [COAL, CHARCOAL].into_iter().find(|i| has(*i)),
            Power::Motor if v.electric() => has(CELL).then_some(CELL),
            Power::Motor => bag.iter().any(|s| s.id == FUEL_CAN && s.data < 100).then_some(FUEL_CAN).or(has(OIL).then_some(OIL)),
            _ => None,
        }
    }

    /// A beast of the player's, or nobody's and tame, standing near enough to be put between the
    /// shafts.
    fn spare_beast(&self, v: &Vehicle) -> Option<Id> {
        self.herd.iter().filter(|b| b.alive() && b.hitch == 0 && is_team(b.kind) && (b.owner == PLAYER || b.owner == 0 && b.trust > 0.4) && (b.pos - v.pos).length() < 7.0).min_by(|a, b| (a.pos - v.pos).length().total_cmp(&(b.pos - v.pos).length())).map(|b| b.id)
    }

    /// Carry it out.
    pub fn with_vehicle(&mut self, verb: Verb, id: Vid, side: Side) -> Then {
        let Some(v) = self.soc.fleet.get(id) else { return Then::Nothing };
        let (at, spec, owner, title) = (v.pos + Vec3::Y * 0.8, v.spec(), v.owner, v.title());
        let free = self.leave_to(v);
        let wronged = self.wronged(v);
        let price = spec.price * (1.0 - 0.6 * v.wear());
        let shut = v.locked && !free;
        match verb {
            Verb::Board | Verb::Mount | Verb::Shafts => {
                if shut {
                    self.events.push(Event::Sound { name: "door_rattle", at, loud: 0.6 });
                    return Then::Say("Locked.".into());
                }
                let want = match side { Side::Seat(s) if v.crew.get(s as usize) == Some(&0) && (s != 0 || v.crew[0] == 0) => Some(s as usize), _ => None };
                // the wheel if it is free, and otherwise wherever there is room
                let seat = if v.crew[0] == 0 { Some(0) } else { want.or_else(|| v.free_seat(false)) };
                let Some(seat) = seat else { return Then::Say("There is no room.".into()) };
                if seat == 0 && spec.grown && !self.soc.p(PLAYER).adult(&self.soc.clock) {
                    return Then::Say("Not before you are eighteen.".into());
                }
                let store = self.store.clone();
                let mut r = Reader::new(&store);
                if space::parted(&mut r, self.you.eye, v.pos + Vec3::Y * 1.2) && space::parted(&mut r, self.you.eye, v.sits(seat).0 + Vec3::Y * 0.8) {
                    return Then::Nothing;
                }
                let door = spec.seats[seat].how == How::Wheel || spec.seats[seat].how == How::Along && spec.power == Power::Motor && !spec.leans();
                if door {
                    self.events.push(Event::Sound { name: "cardoor", at, loud: 0.6 });
                }
                self.take_seat(PLAYER, id, seat);
                let mut said = None;
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.locked = false;
                    if v.owner == 0 && v.house.is_none() {
                        said = Some("Nobody seems to want it. You do.".to_string());
                    } else if seat == 0 && wronged != 0 {
                        v.thief = PLAYER;
                    }
                }
                if owner == 0 && said.is_some() {
                    self.soc.fleet.give(id, PLAYER);
                }
                if seat == 0 && wronged != 0 {
                    self.caught(wronged, price * 0.2);
                    said = Some(format!("This is not your {}.", spec.name));
                }
                said.map_or(Then::Nothing, Then::Say)
            }
            Verb::Haul => {
                let who = v.crew[0];
                if who <= PLAYER {
                    return Then::Nothing;
                }
                self.haul_out(who, id);
                Then::Nothing
            }
            Verb::Force => {
                let glass = if matches!(side, Side::Seat(s) if v.seat(s as usize).at[0] > 0.0) { 8 } else { 4 };
                let rich = v.tier >= 3;
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.locked = false;
                    v.harm.glass |= glass;
                    (v.touched, v.news) = (true, true);
                    // the better sort shout about it
                    if rich {
                        v.horn = 7.0;
                        v.blink = 3;
                    }
                }
                self.events.push(Event::Sound { name: "glass", at, loud: 1.0 });
                self.noises.push(Noise { at, loud: if rich { 40.0 } else { 16.0 }, by: PLAYER, dire: false, plea: Plea::None });
                if rich {
                    self.events.push(Event::Sound { name: "horn", at, loud: 1.2 });
                }
                if wronged != 0 {
                    self.caught(wronged, price * 0.06);
                }
                Then::Say("The window goes in all over the seat.".into())
            }
            Verb::Pick => {
                let k = self.me().skill(Skill::Stealth);
                let ok = self.rng.chance(0.30 + 0.6 * k);
                self.me().practise(Skill::Stealth, 1.0);
                self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
                if !ok {
                    self.me().bag.take(LOCKPICK, 1);
                    return Then::Say("The pick snaps.".into());
                }
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    (v.locked, v.touched) = (false, true);
                }
                if wronged != 0 {
                    self.caught(wronged, 3.0);
                }
                Then::Say("It gives.".into())
            }
            Verb::Lock | Verb::Unlock => {
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    (v.locked, v.touched) = (verb == Verb::Lock, true);
                    v.blink = 0;
                }
                self.events.push(Event::Sound { name: "click", at, loud: 0.6 });
                Then::Say(if verb == Verb::Lock { "Locked." } else { "Open." }.into())
            }
            Verb::Back => {
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.unpack();
                    v.back_t = 1.0;
                    v.ajar[4] = 1.0;
                    v.news = true;
                }
                if spec.power == Power::Motor && !spec.leans() {
                    self.events.push(Event::Sound { name: "cardoor", at, loud: 0.5 });
                }
                Then::OpenBox(Box_::Boot(id))
            }
            Verb::Fill => self.fill_up(id),
            Verb::Mend => self.mend(id),
            Verb::Right => {
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.down = false;
                }
                self.stir(id);
                self.events.push(Event::Sound { name: "bump", at, loud: 0.4 });
                Then::Nothing
            }
            Verb::Launch => self.launch(id),
            Verb::Harness => {
                let Some(b) = self.soc.fleet.get(id).and_then(|v| self.spare_beast(v)) else { return Then::Nothing };
                let n = self.soc.fleet.get(id).map_or(0, |v| v.team.len());
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.team.push(b);
                    (v.horses, v.touched, v.news) = (n as u8 + 1, true, true);
                }
                let name = self.beast_mut(b).map(|q| {
                    (q.hitch, q.urge, q.goal) = (id, Urge::Graze, None);
                    if q.name.is_empty() { format!("The {}", q.kind().name) } else { q.name.clone() }
                });
                self.stir(id);
                Then::Say(format!("{} backs in between the shafts.", name.unwrap_or_default()))
            }
            Verb::Strip => {
                let n = (spec.mass / 160.0).clamp(1.0, 24.0) as u16;
                self.events.push(Event::Sound { name: "saw", at, loud: 0.9 });
                self.give(Stack::new(SCRAP, n));
                let bag = self.soc.fleet.get_mut(id).map(|v| std::mem::take(&mut v.boot));
                for s in bag.into_iter().flat_map(|b| b.slots).flatten() {
                    self.drop_at(s, at, Vec3::Y * 1.5);
                }
                self.stir(id);
                self.soc.fleet.scrap(id);
                self.me().practise(Skill::Metal, 1.5);
                Then::Say(format!("What was a {title} is a heap of parts."))
            }
            _ => Then::Nothing,
        }
    }

    /// By the collar, onto the road.
    fn haul_out(&mut self, who: Id, id: Vid) {
        let price = self.soc.fleet.get(id).map_or(0.0, |v| v.spec().price);
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut a) = self.live[i].take() else { return };
        self.alight(&mut a);
        a.plan.clear();
        a.feel("surprise", 0.9);
        a.feel("fear", 0.6);
        a.feel("anger", 0.5);
        let ph = self.soc.p_mut(who).pheno();
        let grown = self.soc.p(who).adult(&self.soc.clock);
        let bold = 0.4 * ph.temper.aggro - 0.35 * ph.temper.neuro + self.soc.p(who).muscle - 0.55;
        a.react = if grown && bold > 0.15 { React::Fight { foe: PLAYER, t: 0.0 } } else { React::Flee { from: self.you.pos, t: 14.0 } };
        self.utter(&mut a, PLAYER, &crate::life::talk::Topic::Shock);
        self.live[i] = Some(a);
        self.soc.fleet.trips.remove(&who);
        self.soc.deed(crate::life::person::Deed::Robbed, PLAYER, who, self.soc.p(who).town, None, String::new());
        let seen = self.onlookers(&[PLAYER]);
        let at = self.you.pos.into();
        self.soc.wrong(crate::life::person::Deed::Robbed, PLAYER, who, -(0.4 + price / 6000.0).min(1.0), at, &seen);
        if let Some(v) = self.soc.fleet.get_mut(id) {
            v.thief = PLAYER;
        }
    }

    /// Out of a can, a cell, a shovel.
    fn fill_up(&mut self, id: Vid) -> Then {
        let Some(v) = self.soc.fleet.get(id) else { return Then::Nothing };
        let (at, need) = (v.pos + Vec3::Y * 0.7, 1.0 - v.fuel);
        let Some(what) = self.fuel_in_hand(v) else { return Then::Say("You have nothing it runs on.".into()) };
        let got = match what {
            FUEL_CAN => {
                let bag = &mut self.me().bag;
                let Some(i) = bag.find(|s| s.id == FUEL_CAN && s.data < 100) else { return Then::Nothing };
                let Some(s) = bag.slots[i].as_mut() else { return Then::Nothing };
                let have = (100 - s.data) as f32 / 100.0 * CAN;
                let pour = have.min(need);
                // (one can at a time is poured out of; the rest of the pile stays full)
                let left = s.data + (pour / CAN * 100.0).round() as u32;
                if s.n > 1 {
                    s.n -= 1;
                    let _ = bag.add(Stack { data: left.min(100), ..Stack::new(FUEL_CAN, 1) });
                } else {
                    s.data = left.min(100);
                }
                pour
            }
            OIL => { let n = self.me().bag.take(OIL, (need / 0.08).ceil().clamp(1.0, 6.0) as u16); n as f32 * 0.08 }
            CELL => { let n = self.me().bag.take(CELL, (need / 0.3).ceil().clamp(1.0, 4.0) as u16); n as f32 * 0.3 }
            _ => { let n = self.me().bag.take(what, (need / 0.05).ceil().clamp(1.0, 20.0) as u16); n as f32 * 0.05 }
        };
        let Some(v) = self.soc.fleet.get_mut(id) else { return Then::Nothing };
        v.fuel = (v.fuel + got).min(1.0);
        (v.touched, v.news) = (true, true);
        let said = format!("{}, {} full.", if v.electric() { "Charged" } else if what == FUEL_CAN || what == OIL { "Filled" } else { "Stoked" }, share(v.fuel));
        self.events.push(Event::Sound { name: if what == CELL { "click" } else if what == FUEL_CAN || what == OIL { "glug" } else { "stone" }, at, loud: 0.6 });
        Then::Say(said)
    }

    /// At a pump or a post: whatever stands beside it, and any cans one has along.
    pub fn at_the_pump(&mut self, q: &props::Prop) -> Then {
        let post = q.kind == props::p::CHARGER;
        let at = Vec3::from(q.pos);
        let mine = self.soc.fleet.near.iter().filter_map(|i| self.soc.fleet.get(*i)).filter(|v| v.spec().power == Power::Motor && v.electric() == post && v.outside(at).0 < 6.0 && v.fuel < 0.99 && (v.owner == PLAYER || v.thief == PLAYER || v.lent.is_some_and(|l| l.0 == PLAYER) || v.crew.contains(&PLAYER) || self.leave_to(v))).min_by(|a, b| a.outside(at).0.total_cmp(&b.outside(at).0)).map(|v| (v.id, v.fuel, v.title()));
        // what a full tank costs, and what a can does
        const TANK: f32 = 9.0;
        let mut cost = 0.0;
        let mut coins = self.me().coins;
        let mut said = vec![];
        if let Some((id, fuel, name)) = mine {
            let need = (1.0 - fuel).min(coins / TANK);
            if need > 0.01 {
                cost += need * TANK;
                coins -= need * TANK;
                if let Some(v) = self.soc.fleet.get_mut(id) {
                    v.fuel = (v.fuel + need).min(1.0);
                    (v.touched, v.news) = (true, true);
                    said.push(format!("The {name} is {} full.", share(v.fuel)));
                }
            }
        }
        if !post {
            for s in self.me().bag.slots.iter_mut().flatten().filter(|s| s.id == FUEL_CAN && s.data > 0) {
                let part = s.data as f32 / 100.0 * CAN * TANK * s.n as f32;
                if coins >= part {
                    coins -= part;
                    cost += part;
                    s.data = 0;
                    said.push("The can is full.".into());
                }
            }
        }
        if cost <= 0.0 {
            return Then::Say(if self.me().coins < 0.2 { "It wants money first.".into() } else if post { "Nothing here to plug it into.".into() } else { "Nothing here to fill. A car, or a can, would help.".into() });
        }
        self.me().coins -= cost;
        // whoever's pump it is
        if let Some(l) = self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) {
            if let Some(f) = self.soc.lots.get_mut(&l) {
                f.coins += cost;
                f.took += cost;
            }
        }
        self.events.push(Event::Sound { name: if post { "whirr" } else { "glug" }, at: at + Vec3::Y, loud: 0.8 });
        said.push(format!("{cost:.1} coins."));
        Then::Say(said.join(" "))
    }

    /// With a toolbox, and better with something to patch it with.
    fn mend(&mut self, id: Vid) -> Then {
        let k = self.me().skill(Skill::Metal);
        let parts = if self.me().bag.take(SCRAP, 1) == 1 || self.me().bag.take(IRON_INGOT, 1) == 1 { true } else { false };
        let Some(v) = self.soc.fleet.get_mut(id) else { return Then::Nothing };
        let at = v.pos + Vec3::Y * 0.7;
        let much = 0.22 + 0.45 * k;
        let h = &mut v.harm;
        if parts {
            for e in [&mut h.front, &mut h.rear, &mut h.left, &mut h.right] {
                *e = (*e - much * 1.2).max(0.0);
                if *e < 0.06 { *e = 0.0 }
            }
            h.works = (h.works - much).max(0.0);
            // one lamp, one pane
            if h.lamps != 0 { h.lamps &= h.lamps - 1 } else if h.glass != 0 { h.glass &= h.glass - 1 }
        } else {
            // it can be made to run without. It cannot be made whole
            h.works = h.works.min((h.works - much * 0.7).max(0.45));
        }
        if h.works < 0.05 { h.works = 0.0 }
        let left = v.wear();
        (v.touched, v.news) = (true, true);
        self.events.push(Event::Sound { name: "hammer", at, loud: 0.8 });
        self.noises.push(Noise { at, loud: 14.0, by: PLAYER, dire: false, plea: Plea::None });
        self.me().practise(Skill::Metal, 0.8);
        Then::Say(if left < 0.02 { "As good as it was.".into() } else if !parts { "It will go, after a fashion. Some scrap to patch it with would do more.".into() } else if left < 0.2 { "Better.".into() } else { "It is a start.".into() })
    }

    /// Down to the water with it.
    fn launch(&mut self, id: Vid) -> Then {
        let Some(v) = self.soc.fleet.get(id) else { return Then::Nothing };
        let from = v.pos;
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let wet = |s: block::State| block::fast()[block::id(s) as usize].kind == block::Kind::Liquid;
        let mut best: Option<(f32, Vec3, f32)> = None;
        for k in 0..24 {
            let a = k as f32 / 24.0 * std::f32::consts::TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            for far in 2..14 {
                let p = from + d * far as f32 * 0.7;
                let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
                let Some(y) = (from.y as i32 - 5..=from.y as i32 + 1).rev().find(|y| wet(r.get(x, *y, z)) && !wet(r.get(x, y + 1, z))) else { continue };
                // room for all of it
                let open = (-2..=2).all(|i| (-2..=2).all(|j| wet(r.get(x + i, y, z + j)) && block::passable(r.get(x + i, y + 1, z + j)))) || (-1..=1).all(|i| (-1..=1).all(|j| wet(r.get(x + i, y, z + j)) && block::passable(r.get(x + i, y + 1, z + j)))) && far > 8;
                if open && best.is_none_or(|b| (far as f32) < b.0) {
                    best = Some((far as f32, Vec3::new(p.x, y as f32 + 0.875 - DRAFT, p.z), crate::life::live::yaw_of(d)));
                }
            }
        }
        let Some((_, to, yaw)) = best else { return Then::Say("There is no water near enough to push it to.".into()) };
        self.stir(id);
        if let Some(v) = self.soc.fleet.get_mut(id) {
            (v.pos, v.yaw) = (to, yaw);
            v.m = Motion::default();
            v.m.afloat = true;
            v.m.vel = crate::life::live::dir_of(yaw) * 0.8;
            (v.placed, v.touched, v.news) = (true, true, true);
        }
        self.events.push(Event::Sound { name: "splash", at: to, loud: 0.9 });
        Then::Say("It grates over the stones, and floats.".into())
    }

    /// The player gets out. Where they stand then; nothing if there is no room to.
    pub fn you_out(&mut self) -> Option<Vec3> {
        self.leave_seat(PLAYER)
    }
    /// Out at once, wherever that leaves them: dead, seized, or gone somewhere else.
    pub fn unseat_you(&mut self) {
        if let Some((id, seat)) = self.ridden() {
            if let Some(v) = self.soc.fleet.get_mut(id) {
                v.crew[seat] = 0;
                v.news = true;
                if seat == 0 {
                    v.on = false;
                }
            }
        }
        self.soc.fleet.mine = None;
    }
    /// Out through the roof, whoever it is.
    pub(in crate::life) fn pluck(&mut self, who: Id) {
        if who == PLAYER {
            self.unseat_you();
        } else if let Some(a) = self.get_mut(who) {
            a.ride = None;
            a.anchored = false;
        }
    }
    pub fn your_horn(&mut self) {
        let Some((id, 0)) = self.ridden() else { return };
        let Some(mut v) = self.soc.fleet.all.remove(&id) else { return };
        if v.horn <= 0.35 {
            self.toot(&mut v);
        }
        self.soc.fleet.all.insert(id, v);
    }
    /// Lamps off, on, full; or the blue one round and round, where there is one.
    pub fn your_lamps(&mut self, beacon: bool) -> Option<&'static str> {
        let (id, 0) = self.ridden()? else { return None };
        let v = self.soc.fleet.get_mut(id)?;
        v.news = true;
        if beacon {
            if !matches!(v.make, Make::Cruiser | Make::Ambulance | Make::FireEngine) {
                return None;
            }
            v.beacon = !v.beacon;
            return Some(if v.beacon { "Lights and siren." } else { "Quiet again." });
        }
        if v.harm.lamps & 3 == 3 {
            return Some("The lamps are broken.");
        }
        v.lit = !v.lit;
        self.events.push(Event::Sound { name: "click", at: self.you.pos + Vec3::Y, loud: 0.4 });
        None
    }

    /// Whoever walks with somebody gets in when they do.
    pub(in crate::life) fn fall_in(&mut self, a: &mut Live, who: Id, dt: f32) -> Option<Vec3> {
        let id = if who == PLAYER { self.ridden()?.0 } else { self.get(who)?.ride?.0 };
        let v = self.soc.fleet.get(id)?;
        if v.spec().power == Power::Hands || v.m.speed() > 2.2 {
            return None;
        }
        let seat = v.free_seat(false)?;
        let to = self.door_of(v, seat);
        if v.outside(a.pos).0 < 0.9 || (to - a.pos).length() < 1.1 {
            let at = v.pos;
            self.take_seat(a.id, id, seat);
            a.ride = Some((id, seat as u8));
            a.anchored = true;
            a.halt();
            self.events.push(Event::Sound { name: "cardoor", at: at + Vec3::Y, loud: 0.5 });
            return Some(Vec3::ZERO);
        }
        match self.go(a, to, 0.6, Pace::Run, dt) {
            Reach::Going(v) => Some(v),
            _ => None,
        }
    }

    /// Somebody lets the player take their car: until this time tomorrow.
    pub fn lend(&mut self, by: Id) -> Option<String> {
        let at = self.you.pos;
        let id = self.soc.fleet.of(by).iter().copied().filter(|i| self.soc.fleet.get(*i).is_some_and(|v| (v.pos - at).length() < 90.0 && v.crew == [0; 6])).min_by(|a, b| { let d = |i: &Vid| self.soc.fleet.get(*i).map_or(f32::MAX, |v| (v.pos - at).length()); d(a).total_cmp(&d(b)) })?;
        let till = self.soc.clock.t + DAY;
        let v = self.soc.fleet.get_mut(id)?;
        (v.lent, v.locked, v.touched, v.news) = (Some((PLAYER, till)), false, true, true);
        Some(v.title())
    }
}

/// How full something is, in words.
pub fn share(f: f32) -> &'static str {
    match (f * 8.0).round() as i32 { 0 => "hardly", 1 => "an eighth", 2 => "a quarter", 3 | 4 => "half", 5 | 6 => "three quarters", 7 => "nearly", _ => "quite" }
}

impl Vehicle {
    /// Which part of it a point in its own space belongs to, metres.
    pub fn side(&self, p: Vec3) -> Side {
        let s = self.spec();
        let half = s.half();
        let motor = s.power == Power::Motor && !s.leans();
        if s.boot > 0 && p.z > half.z - if motor { 0.55 } else { half.z * 0.75 } {
            return Side::Back;
        }
        if motor && p.z < -half.z + 0.5 {
            return Side::Hood;
        }
        let near = (0..s.seats.len()).filter(|i| s.seats[*i].how != How::Laid).min_by(|a, b| {
            let d = |i: &usize| { let q = self.seat(*i); (p.x - q.at[0] / 32.0).abs() * 0.8 + (p.z - q.at[2] / 32.0).abs() };
            d(a).total_cmp(&d(b))
        });
        Side::Seat(near.unwrap_or(0) as u8)
    }
}
