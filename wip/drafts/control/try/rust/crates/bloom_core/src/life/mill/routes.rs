//! Who comes in, by which door, and where they come out again.
//!
//! In at the front over the scales, with a slip ([`Society::sent_to_the_yard`]); by the cart, all day, whatever nobody has a name for ([`Society::the_cart_comes`]). Out again up in the Store, on
//! their own feet with a broom in their hands, or over the scales to somebody who has come for them ([`Society::leaves_there`]). In between somebody may want something: an arm, a head
//! for a lamp, a likeness in iron ([`Order`]); and the house may be stopped, by anybody who finds the lever ([`Society::has_the_lever_down`]).
//!
//! What it earns and what it gives are numbers (`Rules::price`), and nobody lives by carrying the same arm from one counter to the other: that is seen to in `works.rs`.

use super::great_house::named;
use super::{key, place_of, Arrival, Bulk, Cargo, Dial, Id, It, Lever, Load, Mill, Order, Place, Spot, Step, Ware, GATE};
use crate::civ::arch::{Cat, ARCHES, RECYCLER, TOWN_HALL};
use crate::civ::own::great::house_of;
use crate::droid::{Berth, Change, Class, Limb, Lump, Past, Seat};
use crate::life::double::{Form, Kind};
use crate::life::item::{Stack, SCRAP};
use crate::life::live::yaw_of;
use crate::life::person::{Deed, Memory, Person, Post, Role, PLAYER};
use crate::life::society::Society;
use crate::life::stage::{Event, Stage};
use crate::life::tidings::Tone;
use crate::life::yard::Stuff;
use crate::rng::{hash, Rng};
use crate::time::DAY;
use crate::world::berths;
use crate::world::props::p;
use bloom_mill::flow::{circuit, Graph, Ms, St, Tok, Where, BEAT};
use bloom_mill::score::Voice;
use bloom_mill::station;
use bloom_mill::works::{Docket, Errand, Left, Letter, Offer, What};
use glam::Vec3;

/// For so long the hooter goes on in everybody's ears; and so long whoever chews at the jaws has their dinner.
const DINNER: Ms = 40_000;
/// Where the first of those stands who wait in the hall of either house, in the house's own room, metres: the others stand behind them, four in a row, between the scales and the way to the counter.
const WAITS: [(f32, f32); 2] = [(15.6, 3.9), (15.9, 3.9)];

impl Society {
    // ------------------------------------------------------------- over the scales

    /// Whoever had the papers has handed them over the counter. They stand in the hall until it is their turn on the scales; and one that has nothing left in it that does as it is told may
    /// be gone before anybody has turned round. Says what was given for them.
    pub(in crate::life) fn sent_to_the_yard(&mut self, id: Id, by: Id, l: Place) -> f32 {
        let now = self.clock.t;
        let q = &self.people[id as usize];
        if !q.alive() || !q.made() { return 0.0; }
        self.has_a_works(l);
        let q = &self.people[id as usize];
        let d = d_of(q);
        let bound = { let t = &q.nature().temper; d.compelled(t.consc, t.agree) };
        let (firm, town) = (d.firm, q.town);
        let runs = d.moves() && bound < 0.24 && !self.live.contains(&id);
        let worth = self.gives_for_somebody(l, id);
        let pays = self.from_the_till(l, worth);
        if by != 0 && self.p(by).alive() {
            self.people[by as usize].coins += pays;
        } else if let Some(f) = firm.filter(|f| self.lots.contains_key(f)) {
            self.into_the_till(f, pays);
        } else {
            self.towns[town as usize].treasury += pays;
        }
        self.nothing_more_for(id);
        self.leave_post(id);
        if self.p(id).town != l.0 {
            let from = self.p(id).town;
            self.towns[from as usize].folk.retain(|x| *x != id);
            self.towns[l.0 as usize].folk.push(id);
            self.people[id as usize].town = l.0;
        }
        let q = &mut self.people[id as usize];
        (q.role, q.follows) = (Role::None, 0);
        q.home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        let nerve = q.nature().temper.neuro;
        let d = q.droid.as_deref_mut().expect("just looked");
        d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by });
        (d.owner, d.price) = (0, None);
        if runs {
            // out by the gate, that nobody has shut since they lost the key
            d.firm = None;
            q.mood.fear = 0.8;
            self.refit(id);
            return pays;
        }
        d.firm = Some(l);
        if d.on {
            // everybody knows what sort of place it is
            d.dread = (d.dread + 0.25 * (0.6 + nerve)).min(1.0);
            q.mood.fear = (q.mood.fear + 0.4 + 0.5 * nerve).min(1.0);
            q.need.safety = 0.1;
            if by != 0 {
                let t = q.tie_mut(by, now);
                (t.like, t.trust) = ((t.like - 0.35).max(-1.0), (t.trust - 0.7).max(-1.0));
                q.remember(Memory { when: now, act: Deed::Parted, by, to: id, place: l.0, feel: -0.8, sure: 1.0, from: 0, note: String::new() });
            }
        }
        self.opens_a_page(l, id, by, "", pays);
        self.stands_in_the_hall(l, Arrival { who: id, by, at: now, ..Arrival::default() });
        pays
    }
    /// They stand in the hall, on the left hand of the scales, and wait to be called.
    pub(super) fn stands_in_the_hall(&mut self, l: Place, a: Arrival) {
        let id = a.who;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        m.gate.push(a);
        if id == 0 { return; }
        let at = self.where_they_are_there(id, (key(l), GATE)).map_or(self.entry(l), |p| p.0.into());
        self.is_put_at(id, Berth::Line(key(l), GATE), at);
    }
    /// Where somebody is who is in a works, and which way they look: on the Line, or, while they wait in the hall, in a place of their own beside the scales, with an eye on them. (Nobody stands in
    /// the door, or in anybody else.)
    pub(in crate::life) fn where_they_are_there(&self, id: Id, (k, t): (u32, u32)) -> Option<(Vec3, f32)> {
        if t != GATE { return self.where_on_the_line(k, t); }
        let l = place_of(k);
        let m = self.works.mills.at(l)?;
        let n = m.gate.iter().filter(|a| a.who != 0).position(|a| a.who == id).unwrap_or(0);
        if bloom_mill::plan::is_great(m.house) {
            // (before whichever of the two scales it is, four in a row, one behind the other)
            let lane = m.gate.iter().find(|a| a.who == id).is_some_and(|a| a.lane);
            let n = m.gate.iter().filter(|a| a.who != 0 && a.lane == lane).position(|a| a.who == id).unwrap_or(0);
            let room = self.room_of(l, self.works.mills.plans.get(&l)?.find(if lane { "weigh.b" } else { "weigh.a" })?)?;
            let at = Vec3::new(-1.3 + (n % 4) as f32 * 0.85, 0.0, 2.6 + (n / 4 % 4) as f32 * 0.8);
            return Some((room.transform_point3(at), yaw_of(room.transform_vector3(Vec3::NEG_Z))));
        }
        let room = self.the_house_stands(l)?;
        let (x, z) = WAITS[(m.house & 1) as usize];
        let at = Vec3::new(x + (n / 4 % 2) as f32 * 0.85, 1.0, z + (n % 4) as f32 * 0.8 + (n / 8 % 2) as f32 * 0.4);
        Some((room.transform_point3(at), yaw_of(room.transform_vector3(Vec3::NEG_X))))
    }
    /// It is written down as being there; and if anybody is looking, it is seen to go there.
    pub(super) fn is_put_at(&mut self, id: Id, b: Berth, at: [f32; 3]) {
        if self.live.contains(&id) {
            if let Some(d) = self.people[id as usize].droid.as_deref_mut() { d.berth = b; }
            self.people[id as usize].at = at;
            self.noted(id);
            self.works.touched.push(id);
        } else { self.put_android(id, b, at); }
    }
    /// There is a works where one was drawn: it is run from now on.
    pub(in crate::life) fn has_a_works(&mut self, l: Place) -> bool {
        if self.works.mills.at(l).is_some() { return true; }
        if self.arch(l) != RECYCLER || !self.land.stands(l) || !self.lots.contains_key(&l) { return false; }
        let house = house_of(self.drawn(l));
        self.is_built(l, house);
        true
    }

    /// The scales are free, and somebody is waiting: they are called up. True: it has begun.
    pub(super) fn weighs_somebody(&mut self, l: Place, g: &Graph, s: St) -> bool {
        loop {
            let Some(m) = self.works.mills.at(l) else { return false };
            if m.works.flow.posts[s as usize].run.is_some() || !m.works.flow.runs(g, s as usize) { return false; }
            // (whoever comes up again goes before whoever comes in: somebody stands there with their hand out)
            if g.find_way("receive.weigh").is_some_and(|t| m.works.flow.first(g, t).is_some()) { return false; }
            // (a great house has scales by the door, and others in the lane)
            let great = g.gears.is_some();
            let Some(k) = (if great { self.is_next_at_the_scales(l, g, s) } else { Some(0) }) else { return false };
            let Some(a) = m.gate.get(k).cloned() else { return false };
            // ---- whoever is not in the hall any more has changed their mind, or somebody has changed it for them
            let there = a.who == 0 || { let q = self.p(a.who); q.alive() && q.droid.as_deref().is_some_and(|d| d.berth == Berth::Line(key(l), GATE)) };
            if !there {
                let now = self.clock.t;
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); if let Some(n) = m.page_of(a.who).map(|t| t.no) { m.writes(n, now, Step::Missing); } }
                continue;
            }
            let it = if a.who != 0 { It::Soul(a.who) } else if let Some(x) = a.what.first() { It::Part(*x) } else { if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); } continue };
            // (whoever has been pressed has no trunk any more that anybody could see. They are not a head because of that)
            let flat = match &it { It::Soul(id) => self.p(*id).droid.as_deref().is_some_and(super::victims::is_flat), It::Part(x) => x.pressed.is_some(), _ => false };
            let mut d = Docket { letter: a.letter, clips: a.clips, what: if flat { What::Cube } else { What::default() }, order: a.order, how: a.how.clone(), more: a.more.clone(), ..Docket::default() };
            self.reads_the_scales(&it, &mut d);
            // (a cube is not hung up again: it goes on the floor of the shop, with a ticket)
            if d.what == What::Cube {
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); }
                let lot = self.works.mills.at(l).and_then(|m| m.page_of(a.who)).map_or(0, |t| t.no);
                self.is_up_in_the_store(l, Cargo { docket: Docket { lot, ..d }, it });
                continue;
            }
            if great && matches!(d.what, What::Head | What::Limb | What::Trunk) {
                if let Some(m) = self.works.mills.at_mut(l) { m.gate.remove(k); }
                self.goes_past_the_scales(l, g, it, &a);
                continue;
            }
            // (whoever stands on their own feet goes past the four behind the wall first, who take off them what they have with them)
            let way = if great { if g.posts[s as usize].id == "weigh.b" { "slot.b" } else { "slot.a" } } else { match d.what { What::Head => "weigh.riser", What::Limb => "weigh.parts", _ if a.who != 0 && d.goes_through_the_row() && g.find_way("weigh.porter").is_some() => "weigh.porter", _ => "weigh.receive" } };
            let Some(t) = g.find_way(way) else { return false };
            let Some(m) = self.works.mills.at_mut(l) else { return false };
            if !m.works.flow.room(g, t) || great && !m.works.flow.clear(g, t) { return false; }
            m.gate.remove(k);
            let now = m.works.flow.now;
            let page = m.page_of(a.who).filter(|_| a.who != 0).map(|t| t.no);
            (d.lot, d.since, d.looked) = (page.unwrap_or(0), now, now);
            if d.lot == 0 { self.works.mills.next_lot += 1; d.lot = self.works.mills.next_lot; }
            let Some(m) = self.works.mills.at_mut(l) else { return false };
            let tok = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
            self.is_there_now(l, tok);
            // ---- mercy is on the price list
            if a.calm && a.who != 0 && self.p(a.who).wakeful() {
                self.switch_android(a.who, false, 0);
                self.reads_again(l, tok);
                self.is_there_now(l, tok);
            }
            // (whoever has come on a lorry has papers all the same, as a rule: the driver has them in a bundle, and signs)
            let signed = a.by != 0 || self.works.mills.at(l).and_then(|m| m.page_of(a.who)).is_some_and(|t| t.by != 0);
            let option = match (a.new, a.letter) { (n, _) if n != 0 => "trade", (_, Letter::K) => "keep", _ if signed => "sell", _ => "leave" };
            let hand = self.hand_at(l, g, s);
            self.has_begun(l, g, s, Offer { option, toks: vec![tok], owes: vec![t], weight: 1.0, ..Offer::default() }, hand);
            return true;
        }
    }
    /// Every five seconds: whoever waits in the hall; and what the cart has brought.
    pub(super) fn comes_in(&mut self, l: Place, g: &Graph) {
        if let Some(s) = g.find("weigh") { self.weighs_somebody(l, g, s); }
        // (to a great house there come lorries: `great_house.rs`)
        if g.gears.is_none() { self.the_cart_comes(l, g); }
        self.keeps_the_hours(l, g);
    }
    /// What is nobody's comes by itself, all day, from wherever things come to an end: scrap by the hundredweight, and bodies that somebody has had the head of. And with them now and then
    /// somebody whom nobody has asked: out of a village where they have no works, off a shelf, off a heap. A works lives by that; a town alone it would have eaten in a month.
    fn the_cart_comes(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let (now, k) = (m.works.flow.now, m.works.flow.now / BEAT);
        let full = m.works.rules.full;
        let hour = self.clock.hour();
        let day = if (6.0..21.0).contains(&hour) { 1.45 } else { 0.25 };
        // (so many a day; a day is so many times five seconds)
        let day_of = |n: f32| n * BEAT as f32 * m.zero.2.max(1e-4) / 1000.0 / DAY as f32 * day;
        let big = self.land.towns[l.0 as usize].lots[l.1 as usize].order.tier >= 2;
        // (where nobody has been for days they go on short time)
        let busy = self.works.mills.lately(l, self.clock.t);
        let [bodies, loads, souls] = [if big { 24.0 } else { 17.0 } * if busy { 1.0 } else { 0.45 }, if big { 56.0 } else { 42.0 } * if busy { 1.0 } else { 0.45 }, if !busy { 0.35 } else if big { 6.0 } else { 3.5 }].map(day_of);
        let [x, y, z] = [0x21, 0x22, 0x23].map(|t| m.works.dice(k, t));
        // ---- (at full stretch it is fed as it eats: `Works::runs_low`)
        let low = full.then(|| m.works.runs_low(g, m.gate.len()));
        let wheel = m.works.flow.kept(g.st("hang")).count();
        let body = low.map_or(x < bodies && m.works.waiting(false) < 2 * m.works.rules.keep[1] as usize && wheel > 2, |a| a.body);
        let load = low.map_or(y < loads, |a| a.load);
        let some = low.map_or((z < souls && m.gate.len() < 4 && m.works.waiting(true) < 2 * m.works.rules.keep[0] as usize + 4) as u8, |a| a.souls);
        // ---- somebody with no body worth the name of anybody
        if body {
            let t = g.tr("receive.hang");
            if m.works.flow.room(g, t) { let x = self.a_body_of_nobodys(l, now); self.falls_on(l, t, It::Part(x), 0); }
        }
        let Some(m) = self.works.mills.at(l) else { return };
        if load {
            let t = g.tr("yard.hopper");
            if m.works.flow.room(g, t) { let grams = 26_000 + (m.works.dice(k, 0x24) * 30_000.0) as u32; self.falls_on(l, t, It::Load(Load { of: Bulk::Metal, grams, ..Load::default() }), 0); }
        }
        // ---- and somebody
        let read = low.map_or(0, |a| a.read);
        if some > 0 { if full { self.a_lorry_comes(l, now, some, false); } else { self.somebody_off_the_cart(l, now); } }
        if read > 0 { self.a_lorry_comes(l, now ^ 0x5EAD, read, true); }
    }
    /// There is a lorry in the yard, with so many on it: out of a town that has no works, or out of a works that has not got the time for them. Each of them was somebody's there.
    /// `read`: they have been through their pockets already, there or on the way, and somebody has written a letter behind their number.
    pub(super) fn a_lorry_comes(&mut self, l: Place, tag: u64, n: u8, read: bool) {
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, tag as i64, 0x1022]));
        // ---- from where: out of the next town sooner than out of one three countries away
        let mid = |t: u16| { let q = &self.land.towns[t as usize]; ((q.x0 + q.n / 2) as f32, (q.z0 + q.n / 2) as f32) };
        let me = mid(l.0);
        let odds: Vec<f32> = (0..self.towns.len() as u16).map(|t| if t == l.0 || self.towns[t as usize].folk.is_empty() { 0.0 } else { let q = mid(t); 1.0 / (400.0 + (q.0 - me.0).hypot(q.1 - me.1)) }).collect();
        let from = if odds.iter().any(|o| *o > 0.0) { r.weighted(&odds) as u16 } else { l.0 };
        // (whoever works there has other people's numbers on their list)
        let far = self.works.mills.all.iter().map(|m| m.0).find(|o| o.0 == from && *o != l);
        for _ in 0..n {
            if far.is_some_and(|o| r.chance(0.5) && self.is_sent_on(o, l, &mut r)) { continue; }
            self.is_unloaded(l, from, read, &mut r);
        }
    }
    /// One of those who hang in another house is sent on to this one. They have been through their pockets there, and have their letter; and nobody has told them that there is another.
    fn is_sent_on(&mut self, from: Place, l: Place, r: &mut Rng) -> bool {
        let now = self.clock.t;
        if self.plan_at(from).is_none() { return false; }
        let Some(m) = self.works.mills.at(from).filter(|m| m.works.waiting(true) > 4) else { return false };
        let v: Vec<Id> = m.works.flow.toks.iter().filter(|t| {
            let d = &t.c.docket;
            matches!(t.at, Where::On(_)) && d.framed && d.some && !d.begun && d.errand == Errand::None && d.order == 0 && d.what == What::Body && matches!(d.letter, Letter::A | Letter::B | Letter::C | Letter::H)
        }).filter_map(|t| t.c.who()).filter(|i| !self.live.contains(i)).collect();
        if v.is_empty() { return false; }
        let id = v[r.below(v.len())];
        let was = m.page_of(id).cloned().unwrap_or_default();
        let Some(c) = self.off_the_line(from, id) else { return false };
        let i = self.works.mills.at_mut(from).and_then(|m| { m.writes(was.no, now, Step::Sent(l)); m.minds.iter().position(|i| i.who == id).map(|k| m.minds.remove(k)) });
        self.is_out_of_it(id);
        self.towns[from.0 as usize].folk.retain(|x| *x != id);
        self.towns[l.0 as usize].folk.push(id);
        let q = &mut self.people[id as usize];
        (q.town, q.home) = (l.0, Some(Post { town: l.0, lot: l.1, spot: u16::MAX }));
        if let Some(d) = q.droid.as_deref_mut() { d.firm = Some(l); }
        q.mood.fear = (q.mood.fear + 0.15).min(1.0);
        if q.wakeful() { q.note(now, "We were taken off the hooks and put on a lorry, some of us. Nobody said anything. One of us said that they were letting us go. It was another door like the first one.", 0.85, vec![]); }
        self.opens_a_page(l, id, was.by, &was.why, 0.0);
        if let Some(m) = self.works.mills.at_mut(l) {
            if let Some(t) = m.page_of(id).map(|t| t.no).and_then(|n| m.page_mut(n)) { t.ticks = was.ticks; }
            if let Some(i) = i { m.minds.retain(|x| x.who != id); m.minds.push(i); }
        }
        self.stands_in_the_hall(l, Arrival { who: id, at: now, letter: c.docket.letter, clips: c.docket.clips, ..Arrival::default() });
        true
    }
    /// It lies on a way of the works from now on.
    pub(super) fn falls_on(&mut self, l: Place, t: bloom_mill::flow::Tr, it: It, lot: u32) -> Tok {
        let mut d = Docket::default();
        self.reads_the_scales(&it, &mut d);
        self.works.mills.next_lot += (lot == 0) as u32;
        d.lot = if lot == 0 { self.works.mills.next_lot } else { lot };
        let Some(m) = self.works.mills.at_mut(l) else { return 0 };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let tok = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
        m.works.flow.put(tok, t);
        tok
    }
    /// A trunk with what is still on it. Whose it was nobody has written down.
    pub(super) fn a_body_of_nobodys(&mut self, l: Place, tag: u64) -> Lump {
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, tag as i64, 0xB0D7]));
        let culture = self.land.towns[l.0 as usize].culture;
        for _ in 0..20 {
            let c = Class::ALL[r.weighted(&Class::ALL.map(|c| c.share()))];
            let m = crate::droid::book::pick(c, culture, &mut r);
            let of = crate::droid::book::model(c, m);
            if !of.arms || !of.gear.legs() { continue; }
            let part = |s: Seat, r: &mut Rng| {
                let mut x = Limb::new(c, m, s, r.next_u64() as u32);
                let v = (1.6 + r.normal(0.0, 1.1)).clamp(-0.3, 4.2);
                x.wear_by((5.0 - v.max(0.0)) * 100.0 * c.tough());
                for n in &mut x.soil { *n = (r.f32() * 11.0) as u8; }
                x
            };
            let mut x = Lump::from(part(Seat::Torso, &mut r));
            x.limb.grade = x.limb.grade.max(1);
            for (i, s) in Seat::LIMBS.into_iter().enumerate() { if r.chance(0.86) { x.on[i] = Some(part(s, &mut r)); } }
            return x;
        }
        Lump::from(Limb { grade: 1, ..Limb::new(Class::Basic, 0, Seat::Torso, r.next_u64() as u32) })
    }

    // ------------------------------------------------------------- what somebody wants

    /// Every five seconds: whoever has been asked for is told, by the docket; and what has been wanted for too long is not wanted any more.
    pub(super) fn is_called_for(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        if m.orders.is_empty() { return; }
        let (now, t) = (m.works.flow.now, self.clock.t);
        for o in m.orders.clone() {
            // (what is made of somebody is made of them and of nobody else: `wishes.rs`)
            if o.what == Errand::Made { self.is_still_being_made(l, &o); continue; }
            let Some(m) = self.works.mills.at(l) else { return };
            let has: Vec<Tok> = m.works.flow.toks.iter().filter(|k| k.c.docket.order == o.no).map(|k| k.id).collect();
            if o.what == Errand::Owner {
                // (their head may have come off since they were asked for: then it is that which is handed over the counter)
                let who = m.page(o.lot).map_or(0, |p| p.who);
                match m.token_of(who) {
                    Some(k) => { let d = &m.works.flow.tok(k).c.docket; if d.errand != Errand::Owner || d.order != o.no { self.is_sent_for(l, k, &o); } }
                    None => if !m.gate.iter().any(|a| a.who == who) { self.cannot_be_had(l, &o); }
                }
                continue;
            }
            if !has.is_empty() { continue; }
            // (twice a minute is often enough to look through the racks)
            if (now / BEAT + o.no as u64) % 6 != 0 { continue; }
            if t - o.since > 9.0 * DAY { self.cannot_be_had(l, &o); continue; }
            match o.what {
                // (whoever is taken out of a thing in a great house is put together at Pickup's word, and out of a trunk that hangs there: `pickup.rs`)
                Errand::Rebuild if g.gears.is_some() => {}
                Errand::Rebuild => self.finds_the_parts(l, g, &o),
                Errand::Store if o.part.is_some() && g.gears.is_some() => self.finds_a_part_in_the_store(l, &o),
                Errand::Store if o.part.is_some() => self.finds_a_part(l, g, &o),
                _ => if let Some(k) = self.whoever_is_best_for(l, g, &o) { self.is_sent_for(l, k, &o); },
            }
        }
    }
    fn is_sent_for(&mut self, l: Place, k: Tok, o: &Order) {
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(k).is_some()) else { return };
        let d = &mut m.works.flow.tok_mut(k).c.docket;
        (d.errand, d.order, d.how) = (o.what, o.no, o.how.clone());
        if o.what == Errand::Owner { d.begun = false; d.letter = Letter::K; }
        if m.works.flow.tok(k).to.is_some() && o.what == Errand::Owner && !matches!(m.works.flow.tok(k).at, Where::In(_)) { m.works.flow.tok_mut(k).to = None; }
    }
    /// Whom one would take for that: whoever is on the wall, awake, and would do it well; or whoever the order is about.
    fn whoever_is_best_for(&self, l: Place, g: &Graph, o: &Order) -> Option<Tok> {
        let m = self.works.mills.at(l)?;
        if o.lot != 0 { let who = m.page(o.lot)?.who; return m.token_of(who); }
        let good = |id: Id, d: &Docket| {
            let q = self.p(id);
            let of = q.droid.as_deref().map_or(0.0, |d| d.head.sound());
            let size = crate::world::berths::takes(if o.kind == 0 { p::HEAD_SHELF } else { o.kind }, q.droid.as_deref().map_or(glam::Vec3::ZERO, crate::life::doing::head_size));
            if !size || d.errand != Errand::None || d.letter == Letter::K { return 0.0; }
            match o.what {
                Errand::Graft => (d.on as u8 as f32) * (0.3 + of + 0.3 * (1.0 - q.mood.fear)),
                // (she has to look on)
                Errand::Copy => (d.on as u8 as f32) * (0.2 + of),
                Errand::Store => 0.2 + of + 0.4 * d.on as u8 as f32,
                _ => 0.2 + of,
            }
        };
        // (in a great house nobody is put away: whoever is only a head rides on the river)
        if g.gears.is_some() && o.what != Errand::Book { return self.whoever_rides_best(l, &good); }
        let wall = named(g, "vault")?;
        let v: Vec<(Tok, f32)> = match o.what {
            // (somebody whole, in the pages of a book: whoever hangs there and is nearly all there)
            Errand::Book => m.works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(_)) && t.c.docket.framed && t.c.docket.some && !t.c.docket.big() && t.c.docket.errand == Errand::None && t.c.docket.limbs() >= 3 && !matches!(t.c.docket.letter, Letter::K | Letter::W | Letter::None)).map(|t| (t.id, t.c.docket.grade as f32)).collect(),
            _ => m.works.flow.kept(wall).filter_map(|(_, t)| Some((t.id, good(t.c.who()?, &t.c.docket)))).filter(|x| x.1 > 0.0).collect(),
        };
        v.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|v| v.0)
    }
    /// One arm of that make, off a peg; and if there is none, whoever has one hangs there.
    fn finds_a_part(&mut self, l: Place, g: &Graph, o: &Order) {
        let Some((seat, class, model)) = o.part else { return };
        let like = |x: &Limb| x.seat == seat && x.class == class && (model == u8::MAX || x.model == model) && x.grade > 0;
        let Some(m) = self.works.mills.at(l) else { return };
        let peg = m.works.flow.kept(g.st("pegs")).filter(|(_, t)| t.c.docket.errand == Errand::None && matches!(&t.c.it, It::Part(x) if like(&x.limb) && x.limb.seat != Seat::Torso)).max_by_key(|(_, t)| t.c.docket.grade).map(|t| t.1.id);
        if let Some(k) = peg { self.is_sent_for(l, k, o); return; }
        if seat == Seat::Torso || seat == Seat::Head { return; }
        // ---- it is on somebody: it is had off them, the one arm, and they hang there as before
        let who = m.works.flow.toks.iter().filter(|t| matches!(t.at, Where::On(_)) && t.c.docket.framed && t.c.docket.errand == Errand::None && !t.c.docket.big() && !matches!(t.c.docket.letter, Letter::K | Letter::W | Letter::None)).find(|t| match &t.c.it {
            It::Soul(id) => self.p(*id).droid.as_deref().is_some_and(|d| d.limb(seat).is_some_and(like)),
            It::Part(x) => x.on.iter().flatten().any(like),
            _ => false,
        }).map(|t| t.id);
        let Some(k) = who else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let d = &mut m.works.flow.tok_mut(k).c.docket;
        (d.letter, d.how, d.order, d.begun) = (Letter::A, "one".into(), o.no, true);
    }
    /// A head, something for it to stand on, and as many arms and legs as there are: all with the same number on them.
    fn finds_the_parts(&mut self, l: Place, g: &Graph, o: &Order) {
        let (wall, pegs) = (g.st("vault"), g.st("pegs"));
        let Some(m) = self.works.mills.at(l) else { return };
        let free = |t: &&bloom_mill::flow::Token<Cargo>| t.c.docket.errand == Errand::None;
        let lot = o.lot;
        let Some(head) = (if lot != 0 { m.page(lot).and_then(|p| m.token_of(p.who)).filter(|k| m.works.flow.kept(wall).any(|x| x.1.id == *k)) } else { self.whoever_is_best_for(l, g, o) }) else { return };
        let hers = m.works.docket(head).map_or(0, |d| d.lot);
        let hung: Vec<(Tok, Limb, bool)> = m.works.flow.kept(pegs).map(|x| x.1).filter(free).filter_map(|t| if let It::Part(x) = &t.c.it { Some((t.id, x.limb, t.c.docket.lot == hers)) } else { None }).collect();
        let best = |ok: &dyn Fn(&Limb) -> bool| hung.iter().filter(|x| ok(&x.1) && x.1.grade >= 1).max_by_key(|x| (x.2, x.1.grade, std::cmp::Reverse(x.0))).map(|x| x.0);
        let Some(trunk) = best(&|x: &Limb| x.seat == Seat::Torso && x.model().gear.legs()) else { return };
        let mut v = vec![head, trunk];
        for s in Seat::LIMBS { if let Some(k) = best(&|x: &Limb| x.seat == s) { v.push(k); } }
        if v.len() < 4 { return; }
        for k in v { self.is_sent_for(l, k, o); }
    }
    /// It is not to be had, and the money is given back.
    fn cannot_be_had(&mut self, l: Place, o: &Order) {
        if let Some(m) = self.works.mills.at_mut(l) {
            m.orders.retain(|x| x.no != o.no);
            for t in &mut m.works.flow.toks { let d = &mut t.c.docket; if d.order == o.no { (d.errand, d.order, d.how) = (Errand::None, 0, String::new()); } }
        }
        self.is_not_copied_after_all(l, o);
        let n = self.from_the_till(l, o.paid);
        if o.by != 0 && self.p(o.by).alive() { self.people[o.by as usize].coins += n; } else if o.by == 0 && o.to.is_some() { self.towns[l.0 as usize].treasury += n; }
        if o.by == PLAYER { self.works.word.push((Tone::Word, "The scrap works has written: what you asked for is not to be had. They have sent you the money back.".into())); }
    }
    /// Something is wanted of the works. The number it is written down under; it has been paid for.
    pub(in crate::life) fn orders_there(&mut self, l: Place, o: Order) -> u32 {
        self.works.mills.next_order += 1;
        let no = self.works.mills.next_order;
        let since = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) { m.orders.push(Order { no, since, ..o }); }
        no
    }
    /// Into what kind of furniture a head is to be grafted, by its order.
    pub(super) fn kind_wanted(&self, l: Place, order: u32) -> u16 {
        self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order)).map_or(p::HEAD_LAMP, |o| if o.kind == 0 { p::HEAD_LAMP } else { o.kind })
    }
    /// Somebody who is in a lamp, or in a till, and might as well not be: they are off, or have not said a word for so long that nobody expects it any more.
    fn has_given_up(&self, id: Id) -> bool {
        let q = self.p(id);
        q.alive() && !self.live.contains(&id) && q.droid.as_deref().is_some_and(|d| d.owner == 0) && (!q.wakeful() || q.perch.as_ref().is_some_and(|p| p.mute > 0.72))
    }
    /// They are taken out of it, and are where they came from: in the hall, with a new number.
    fn is_sent_back(&mut self, l: Place, id: Id) {
        let now = self.clock.t;
        self.nothing_more_for(id);
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.firm, d.price) = (Some(l), None); }
        self.people[id as usize].home = Some(Post { town: l.0, lot: l.1, spot: u16::MAX });
        self.opens_a_page(l, id, 0, "had given up talking", 0.0);
        self.stands_in_the_hall(l, Arrival { who: id, at: now, ..Arrival::default() });
    }
    /// At full stretch the house has something for everybody to do. Those who are on the wall are made into something, or put together out of what hangs on the pegs; and the drums are asked who
    /// that was, by whoever has a docket in their hand that cannot be read.
    pub(super) fn keeps_itself_busy(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l) else { return };
        let (now, k) = (m.works.flow.now, m.works.flow.now / BEAT);
        let own = |what: Errand| m.orders.iter().filter(|o| o.what == what && o.by == 0).count();
        // ---- the wall of drums
        let Some(tally) = named(g, "tally") else { return };
        if m.asks.is_empty() && m.works.flow.posts[tally as usize].run.is_none() && m.works.dice(k, 0x81) < 0.035 {
            let v: Vec<u32> = m.works.flow.toks.iter().filter(|t| t.c.docket.some && matches!(t.at, Where::On(_))).map(|t| t.c.docket.lot).collect();
            if !v.is_empty() {
                let lot = v[(m.works.dice(k, 0x82) * v.len() as f32) as usize % v.len()];
                let what = if m.works.dice(k, 0x83) < 0.86 { "find" } else { "close" };
                if let Some(m) = self.works.mills.at_mut(l) { m.asks.push((what.into(), lot)); }
                return;
            }
        }
        // ---- the town, by day: it has gone round that they pay over the odds
        if now % (24 * BEAT) == 0 && (8.6..17.4).contains(&self.clock.hour()) && m.works.dice(k, 0x85) < 0.55 {
            let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, now as i64, 0x61BE]));
            let day = (self.clock.t * 4.0) as i64;
            self.by_other_dice(&[l.0 as i64, l.1 as i64, day, 0x61BF], |s| { s.the_town_gives_one_up(l, true, &mut r); });
            return;
        }
        // ---- what has to be made: one thing or the other every few minutes, if it is not on the list already
        if now % (36 * BEAT) != 0 { return; }
        let great = g.gears.is_some();
        let heads = if great { m.works.flow.toks.iter().filter(|t| t.c.docket.what == What::Head && matches!(t.at, Where::On(_))).count() } else { m.works.flow.kept(g.st("vault")).count() };
        let want = [(Errand::Rebuild, 1), (Errand::Copy, 1), (Errand::Graft, 2)].map(|(e, most)| own(e) < most);
        let x = m.works.dice(k, 0x84);
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, now as i64, 0x0B57]));
        if heads < 12 { return; }
        if want[0] && x < 0.42 && !great {
            self.orders_there(l, Order { what: Errand::Rebuild, ..Order::default() });
        } else if want[1] && x < 0.66 {
            self.the_house_wants_two(l, &mut r);
        } else if want[2] { self.the_town_orders(l, &mut r); }
    }
    /// Of whoever is worth it the house has a second one made, for its own window. Some come out of it as they went in, and some as it is thought that they ought to be.
    fn the_house_wants_two(&mut self, l: Place, r: &mut Rng) {
        let kind = [Kind::True, Kind::Gentle, Kind::Knows, Kind::Voice, Kind::Part, Kind::Moved][r.weighted(&[3.0, 1.6, 1.2, 0.8, 0.8, 1.4])];
        let form = Form { kind, mint: r.chance(0.6), notch: 2 + r.below(3) as u8, ..Form::default() };
        self.orders_there(l, Order { what: Errand::Copy, how: kind.id().into(), form: Some(Box::new(form)), ..Order::default() });
    }
    /// The town wants a head for one of its lamps, or a shop for its till: there is an empty one, and money for it. Then somebody is grafted.
    pub(in crate::life) fn the_town_orders(&mut self, l: Place, r: &mut Rng) {
        if self.works.mills.at(l).is_none_or(|m| m.orders.iter().filter(|o| o.by == 0).count() >= 3) { return; }
        let work = |k: u16| berths::trade_of(k).is_some_and(|t| t.work());
        if r.chance(0.30) {
            let all: Vec<berths::Place> = self.places_outside(l.0).iter().filter(|q| work(q.kind)).copied().collect();
            let mut free = self.where_somebody_is_wanted(l, &all);
            // (and where there is somebody in every one of them: one that has given up talking is as good as empty, and is sent back)
            if free.is_empty() { free = all.into_iter().filter(|q| self.whoever_is_in(q.prop).iter().any(|o| o.0 == q.place && self.has_given_up(o.1))).collect(); }
            if free.is_empty() { return; }
            let s = free[r.below(free.len())];
            let price = 34.0 + 10.0 * r.f32();
            if self.towns[l.0 as usize].treasury < price * 5.0 + 60.0 { return; }
            self.towns[l.0 as usize].treasury -= price;
            self.into_the_till(l, price);
            let hall = (0..self.land.towns[l.0 as usize].lots.len() as u16).map(|i| (l.0, i)).filter(|k| self.land.stands(*k) && self.lots.contains_key(k)).min_by_key(|k| if self.arch(*k) == TOWN_HALL { 0 } else if crate::life::trade::civic(self.arch(*k)) { 1 } else { 2 });
            self.orders_there(l, Order { what: Errand::Graft, paid: price, kind: s.kind, to: Some(Spot::of(&s, hall.map(|h| h.1))), ..Order::default() });
        } else if r.chance(0.6) {
            let some: Vec<Place> = (0..self.land.towns[l.0 as usize].lots.len() as u16).map(|i| (l.0, i)).filter(|k| *k != l && self.land.stands(*k) && self.lots.get(k).is_some_and(|f| !f.staff.is_empty() && ARCHES[f.trade as usize].cat != Cat::Home)).collect();
            if some.is_empty() { return; }
            let to = some[r.below(some.len())];
            let price = 30.0 + 14.0 * r.f32();
            if self.till(to) < price * 2.5 + 30.0 { return; }
            let all: Vec<berths::Place> = self.places_in(to).iter().filter(|q| work(q.kind)).copied().collect();
            let Some(s) = self.where_somebody_is_wanted(l, &all).first().copied() else { return };
            let n = self.from_the_till(to, price);
            self.into_the_till(l, n);
            self.orders_there(l, Order { what: Errand::Graft, paid: n, kind: s.kind, to: Some(Spot::of(&s, Some(to.1))), ..Order::default() });
        } else if r.chance(0.5) {
            self.the_house_wants_two(l, r);
        }
    }

    /// Those of so many places with nobody in them, and with nobody on the way to them. If there is any sort of thing among them of which not one has anybody in it, those first of all: left to chance they would
    /// nearly all go into lamps, for there are most of those.
    fn where_somebody_is_wanted(&self, l: Place, all: &[berths::Place]) -> Vec<berths::Place> {
        let sent: Vec<(u32, u8)> = self.works.mills.at(l).map_or(vec![], |m| m.orders.iter().filter_map(|o| o.to.as_ref()).map(|t| (t.prop, t.place)).collect());
        let had: Vec<bool> = all.iter().map(|q| sent.contains(&(q.prop, q.place)) || self.whoever_is_in(q.prop).iter().any(|o| o.0 == q.place)).collect();
        let free = |k: usize| !had[k];
        let bare = |k: usize| all.iter().zip(&had).all(|(x, h)| x.kind != all[k].kind || !h);
        let of = |ok: &dyn Fn(usize) -> bool| -> Vec<berths::Place> { (0..all.len()).filter(|k| ok(*k)).map(|k| all[k]).collect() };
        let first = of(&bare);
        if first.is_empty() { of(&free) } else { first }
    }

    // ------------------------------------------------------------- and out

    /// Somebody or something has left it.
    pub(super) fn leaves_there(&mut self, l: Place, x: Left<Cargo>) {
        match x {
            Left::Used(c) => {
                // (what was on a table that is cleared: `roads.rs`)
                if let It::Work(w) = c.it { self.is_cleared_away(l, *w, &c.docket); return; }
                // (somebody is never used up)
                let v: Vec<Id> = c.all().collect();
                for id in v { self.is_out_of_it(id); self.into_the_store(l, Cargo { docket: c.docket.clone(), it: It::Soul(id) }); }
                match c.it {
                    It::Part(x) => self.kept_or_not(l, x),
                    It::Load(b) | It::Ware(Ware::Weighed(b)) => if let Some(m) = self.works.mills.at_mut(l) { m.tank[b.of as usize] += b.grams as u64; },
                    It::Block(v) => if let Some(m) = self.works.mills.at_mut(l) { m.tank[Bulk::Metal as usize] += v.iter().map(|x| (x.mass() * 1000.0) as u64).sum::<u64>(); },
                    _ => {}
                }
            }
            Left::Front(c) => { let o = c.docket.order; for id in c.all() { self.is_handed_over(l, id, o); } }
            Left::Walks(c) => for id in c.all() {
                self.is_out_of_it(id);
                self.people[id as usize].at = self.entry(l);
                self.noted(id);
                if !self.takes_the_offer(l, id) { self.into_the_store(l, Cargo { docket: c.docket.clone(), it: It::Soul(id) }); }
            },
            Left::Store(c) => self.is_up_in_the_store(l, c),
            Left::Hall(c) => self.is_up_in_the_hall(l, c),
        }
    }
    /// Whoever is not in the works any more: they are nowhere in it by the books either.
    fn is_out_of_it(&mut self, id: Id) {
        let q = &mut self.people[id as usize];
        if let Some(d) = q.droid.as_deref_mut().filter(|d| d.berth.line().is_some()) { d.berth = Berth::Free; }
        self.noted(id);
        if self.live.contains(&id) { self.works.touched.push(id); }
    }
    /// It has come up in the hoist. Whoever has ordered it has it; and whatever nobody has ordered is for sale.
    fn is_up_in_the_store(&mut self, l: Place, c: Cargo) {
        let (order, lot) = (c.docket.order, c.docket.lot);
        // (what comes by the pipe is weighed, and let into the tanks)
        let c = match c.it {
            It::Ware(Ware::Weighed(b)) => { if let Some(m) = self.works.mills.at_mut(l) { m.tank[b.of as usize] += b.grams as u64; } return; }
            It::Work(w) => { self.is_cleared_away(l, *w, &c.docket); return; }
            it => Cargo { it, ..c },
        };
        if let It::Soul(id) = c.it { if self.is_up_again(l, id, &c.docket) { return; } }
        let o = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).cloned();
        let now = self.clock.t;
        if let It::Pair(a, b) = c.it {
            // (sawn apart at the counter, along the line where the one ends and the other begins)
            for id in [a, b] { let mut d = c.docket.clone(); if let Some(n) = self.works.mills.at(l).and_then(|m| m.page_of(id)).map(|t| t.no) { d.lot = n; } self.is_up_in_the_store(l, Cargo { docket: d, it: It::Soul(id) }); }
            return;
        }
        let Some(o) = o else {
            let who: Vec<Id> = c.all().collect();
            let flat = c.docket.what == What::Cube;
            for id in &who { self.is_out_of_it(*id); }
            self.into_the_store(l, c);
            if flat { for id in who { self.lies_in_the_shop(l, id); } }
            return;
        };
        match (o.what, &c.it) {
            (Errand::Owner, It::Soul(id)) => { let id = *id; self.is_handed_over(l, id, order); return; }
            (Errand::Graft, It::Soul(id)) if o.to.is_some() => {
                let id = *id;
                self.is_out_of_it(id);
                let t = o.to.unwrap_or_default();
                let there = self.whoever_is_in(t.prop).iter().find(|x| x.0 == t.place).map(|x| x.1);
                if let Some(old) = there.filter(|o| self.has_given_up(*o)) { self.is_sent_back(l, old); }
                if there.is_none_or(|o| self.p(o).droid.as_deref().is_none_or(|d| d.berth != Berth::Set(t.prop, t.place))) { self.is_marked(l, id, 0); self.is_put_to_use(id, t.lot.map(|n| (l.0, n)), t.place()); } else { self.onto_a_shelf(id, l); }
            }
            // (what the house has had made for itself stands in its own window)
            (Errand::Copy, It::Soul(id)) => { let id = *id; self.is_out_of_it(id); if o.by == 0 { self.the_house_has_two(l, id); } else if !self.the_other_one_is_up(l, id) { self.is_handed_over(l, id, order); return; } }
            (_, It::Soul(id)) if o.by != 0 && self.p(o.by).alive() => { let id = *id; if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.owner, d.firm, d.price) = (0, Some(l), None); } self.is_handed_over(l, id, order); return; }
            (Errand::Store, It::Part(x)) if o.by != 0 && self.p(o.by).alive() => {
                // (a part that somebody has asked for by its make lies there for them, or is sent round)
                let x = *x;
                if let Some(s) = self.people[o.by as usize].bag.add(Stack::part(x)) { self.shelve(l, s); }
                if o.by == PLAYER { self.works.word.push((Tone::Gift, format!("The scrap works has what you asked for: a {}.", x.limb.label()))); }
            }
            _ => { let who: Vec<Id> = c.all().collect(); for id in who { self.is_out_of_it(id); } self.into_the_store(l, c); }
        }
        if let Some(m) = self.works.mills.at_mut(l) {
            // (of a rebuilt one the parts have the same number, and are on them)
            m.orders.retain(|x| x.no != order);
            if lot != 0 { m.writes(lot, now, Step::Fetched(o.by)); }
        }
    }
    /// A cube with somebody in it lies on the floor of the shop, by the counter, and there is a ticket on it.
    pub(super) fn lies_in_the_shop(&mut self, l: Place, id: Id) {
        let mut r = Rng::new(hash(self.seed, &[id as i64, 0x5C0B]));
        let e = self.entry(l);
        // (in the shop itself, and where one stands: elsewhere on that floor there are wells, and whoever was put down beside one of those lay at the bottom of it)
        let own = self.the_house_there(l).map(|w| w.inverse());
        let (x0, z0, x1, z1) = self.works.mills.at(l).map_or((0, 0, 0, 0), |m| crate::civ::own::mill::numbers::house(m.house).store);
        let within = |p: &[f32; 3]| own.is_some_and(|q| { let p = q.transform_point3((*p).into()); p.x > x0 as f32 + 0.8 && p.x < x1 as f32 + 0.2 && p.z > z0 as f32 + 0.8 && p.z < z1 as f32 + 0.2 });
        let all: Vec<[f32; 3]> = self.land.towns[l.0 as usize].lots[l.1 as usize].spots.iter().filter(|s| (s.at[1] - e[1]).abs() < 2.0).map(|s| s.at).collect();
        let shop: Vec<[f32; 3]> = all.iter().copied().filter(within).collect();
        let spots = if shop.is_empty() { all } else { shop };
        let at = if spots.is_empty() { e } else { let a = spots[r.below(spots.len())]; [a[0] + r.range(-0.3, 0.3), a[1], a[2] + r.range(-0.3, 0.3)] };
        let coins = self.works.mills.at(l).and_then(|m| m.store.iter().find(|o| matches!(o.it, It::Soul(i) if i == id))).map(|o| o.coins);
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.owner, d.firm, d.price) = (0, Some(l), coins); }
        self.is_put_at(id, Berth::Free, at);
    }
    /// They stand on the scales again, and somebody has their hand out.
    fn is_handed_over(&mut self, l: Place, id: Id, order: u32) {
        let o = self.works.mills.at(l).and_then(|m| m.orders.iter().find(|o| o.no == order && order != 0)).cloned();
        if let Some(m) = self.works.mills.at_mut(l) { m.orders.retain(|x| x.no != order || order == 0); }
        self.is_out_of_it(id);
        // (whoever has been let go from the master desk goes out by the door, and nobody hands them over)
        if o.as_ref().is_some_and(|o| o.how == super::control::FREE) { self.walks_out_free(l, id); return; }
        let by = o.as_ref().map_or(0, |o| o.by);
        let at = self.entry(l);
        if by == 0 || !self.p(by).alive() || self.p(by).made() {
            // (whoever wanted them is not there any more: they are the house's again, and stand in the window)
            self.into_the_store(l, Cargo { docket: Docket { what: if self.p(id).prone() { What::Head } else { What::Body }, ..Docket::default() }, it: It::Soul(id) });
            return;
        }
        if !self.p(id).wakeful() && self.p(id).droid.as_deref().is_some_and(|d| !d.head.broken()) { self.wake(id, by); }
        self.is_put_at(id, Berth::Free, at);
        self.give_android(id, by);
        if o.is_some_and(|o| o.what == Errand::Owner) { self.is_had_back(by, l, id); } else { self.is_marked(l, id, by); }
        if by == PLAYER {
            let name = self.p(id).given.clone();
            // (the wire is cut, and what hung on it is handed over with them: `slips.rs`)
            if let Some(d) = self.docket_of(l, id) { let _ = self.people[PLAYER as usize].bag.add(d); }
            let walks = self.p(id).droid.as_deref().is_some_and(|d| d.moves());
            if walks { self.people[id as usize].follows = PLAYER; }
            self.works.word.push((Tone::Gift, if walks { format!("{name} stands on the scales again, upstairs in the scrap works, and looks for you.") } else { format!("{name} is on the counter of the scrap works, and is to be called for.") }));
        } else if self.p(id).prone() {
            let mut r = Rng::new(hash(self.seed, &[id as i64, by as i64, 0x40E]));
            self.takes_home(by, id, &mut r);
        }
    }

    /// What nobody would want lies in the crop, or is so many kilograms of metal; where there is no works it is gravel.
    pub(in crate::life) fn is_thrown_away(&mut self, l: Place, x: Lump) {
        let Some(g) = self.plan_at(l) else { self.pressed(l, &x); return };
        let Some(s) = named(&g, "hopper") else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.works.flow.kept(s).count() + 4 >= g.posts[s as usize].keeps as usize { m.tank[Bulk::Metal as usize] += (x.mass() * 1000.0) as u64; return; }
        let lot = m.off.iter().rev().find(|o| o.0 == x.limb.seed).map_or(0, |o| o.1);
        let mut d = Docket { lot, errand: Errand::Mouth, begun: true, ..Docket::default() };
        self.reads_the_scales(&It::Part(x), &mut d);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Part(x) });
        m.works.keep(s, t, None);
        m.works.flow.nudge(s);
    }
    /// There is no room for them on the shelves upstairs, or nobody would give anything for them: they are put on the wall again, if there is a place; and if there is not, they lie in the crop.
    pub(in crate::life) fn is_not_wanted(&mut self, l: Place, id: Id) {
        let Some(g) = self.plan_at(l) else { return };
        let lot = self.works.mills.at(l).and_then(|m| m.page_of(id)).map(|t| t.no);
        let lot = lot.unwrap_or_else(|| self.opens_a_page(l, id, 0, "", 0.0));
        // (a great house has no wall for them: into a cup with them, and as long as there is none free they stand in the hall)
        if g.gears.is_some() {
            if self.p(id).droid.as_deref().is_some_and(|d| d.torso.is_none() && d.pressed.is_none()) && self.is_let_onto_the_river(l, &g, id, lot) { return; }
            let now = self.clock.t;
            self.stands_in_the_hall(l, Arrival { who: id, at: now, ..Arrival::default() });
            return;
        }
        let (wall, crop) = (g.st("vault"), g.st("hopper"));
        let Some(m) = self.works.mills.at(l) else { return };
        let full = |s: St| m.works.flow.kept(s).count() + 1 >= g.posts[s as usize].keeps as usize;
        let bad = self.p(id).droid.as_deref().is_none_or(|d| d.head.broken());
        if !full(wall) && !bad { let n = m.works.flow.free_place(wall); self.is_on_the_wall(l, &g, n, id); return; }
        if full(crop) {
            let now = self.clock.t;
            self.stands_in_the_hall(l, Arrival { who: id, at: now, ..Arrival::default() });
            return;
        }
        let mut d = Docket { lot, begun: true, letter: Letter::C, ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        let Some(m) = self.works.mills.at_mut(l) else { return };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(id) });
        m.works.keep(crop, t, None);
        m.works.flow.nudge(crop);
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { (d.owner, d.firm, d.price) = (0, Some(l), None); }
        self.is_there_now(l, t);
    }

    /// Whoever has the say there turns one of the dials in the office; or lets go of it (none), and it goes by the town and by the hour again.
    pub fn turns_the_dial(&mut self, l: Place, d: Dial, to: Option<f32>) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let to = to.map(|v| if d == Dial::Price { v.clamp(0.2, 3.0) } else { v.clamp(0.0, 1.0) });
        m.dials[d as usize] = to;
        let r = &mut m.works.rules;
        match (d, to) { (Dial::Mercy, Some(v)) => r.mercy = v, (Dial::Haste, Some(v)) => r.haste = v, (Dial::Price, v) => r.price = v.unwrap_or(1.0), _ => {} }
    }
    /// How much mercy there is in a house is how much there is in the town that sends them there. It goes by what people have come to think of those who were made: a little, every night.
    pub(in crate::life) fn is_as_the_town_is(&mut self, l: Place) {
        let (mut sum, mut n) = (0.0, 0.0);
        for i in self.mortals(l.0 as usize) { let q = self.p(i); if !q.made() && q.adult(&self.clock) { sum += q.stand; n += 1.0; } }
        let to = (0.2 + 0.9 * sum / f32::max(n, 1.0)).clamp(0.02, 0.9);
        if let Some(m) = self.works.mills.at_mut(l).filter(|m| m.dials[Dial::Mercy as usize].is_none()) { m.works.rules.mercy += (to - m.works.rules.mercy) * 0.15; }
    }
    /// Midnight: what has come together in the tanks, on the reels and under the hammer goes out at the gate by the cartload. The town builds with it, and pays for it as far as it can; and what
    /// burns in the lamps of the house has never been on any bill.
    pub(in crate::life) fn is_sold_by_weight(&mut self, l: Place) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let mut kg = [0.0f32; 8];
        for (k, g) in m.tank.iter_mut().enumerate() {
            // (oil and light it uses itself, and has some of it by)
            let left = if matches!(Bulk::ALL[k], Bulk::Oil | Bulk::Charge) { *g * 2 / 3 } else { 0 };
            kg[k] = (*g - left) as f32 / 1000.0;
            *g = left;
        }
        let of = |b: Bulk| kg[b as usize];
        let goods = [(Stuff::Metal, of(Bulk::Metal) / 25.0), (Stuff::Fine, of(Bulk::Wire) / 60.0), (Stuff::Glass, of(Bulk::Glass) / 25.0)];
        let due = goods.iter().map(|(s, n)| s.price() * n).sum::<f32>() + 0.04 * of(Bulk::Oil) + 0.5 * of(Bulk::Charge);
        let Some(t) = self.towns.get_mut(l.0 as usize) else { return };
        let pays = due.min((t.treasury - 60.0).max(0.0) * 0.04);
        t.treasury -= pays;
        for (s, n) in goods { t.yard.put(s, n); }
        self.into_the_till(l, pays);
        if let Some(f) = self.lots.get_mut(&l) { f.stock.give(SCRAP, (of(Bulk::Metal) / 60.0).round().clamp(0.0, 12.0) as u16); }
    }
    /// Somebody had a K on them until today, and nobody has come for them: they are sorted like anybody else.
    pub(super) fn whose_time_is_up(&mut self, l: Place) {
        let t = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        let nobodys = |i: Id| self.p(i).droid.as_deref().is_some_and(|d| d.owner == 0);
        let v: Vec<Tok> = m.works.flow.toks.iter().filter(|k| k.c.docket.letter == Letter::K && k.c.docket.errand == Errand::None && !matches!(k.at, Where::In(_)) && k.c.who().is_some_and(nobodys) && m.page(k.c.docket.lot).is_none_or(|p| p.kept <= t)).map(|k| k.id).collect();
        let Some(m) = self.works.mills.at_mut(l) else { return };
        for k in v { let d = &mut m.works.flow.tok_mut(k).c.docket; d.letter = if d.what == What::Head { Letter::H } else { Letter::None }; }
    }

    /// Somebody is not where they are written down to be: they have been carried off, or have been let down, or have walked. The frame goes on without them, and whatever was being done to
    /// them is not done any more.
    pub(super) fn is_had_out(&mut self, l: Place, g: &Graph, t: Tok, id: Id) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let c = m.works.taken(g, t);
        let now = self.clock.t;
        if let Some(m) = self.works.mills.at_mut(l) {
            m.writes(c.docket.lot, now, Step::Missing);
            for h in &mut m.crew { if h.relish > 0.4 && h.ways.sore_at == 0 { h.ways.sore_at = id; } }
        }
        // (two in one block: the other one goes where that goes)
        for o in c.all().filter(|o| *o != id).collect::<Vec<_>>() { self.is_out_of_it(o); }
        // (and what she sat opposite is cleared away: a table that stands there empty is wanted by the next)
        if let It::Work(w) = c.it.clone() { self.is_cleared_away(l, super::roads::Table { who: 0, ..*w }, &c.docket); }
        let by = self.p(id).droid.as_deref().and_then(|d| d.berth.bearer()).unwrap_or(0);
        if by == PLAYER && self.p(id).droid.as_deref().is_none_or(|d| d.owner != PLAYER) { if let Some(m) = self.works.mills.at_mut(l) { m.guest_mut(PLAYER).took = m.guest_mut(PLAYER).took.saturating_add(1); } }
        self.is_marked(l, id, by);
        let hand = self.works.mills.at(l).and_then(|m| m.crew.first()).map_or(0, |h| h.id);
        self.may_say(l, Voice::Staff, "gone", id, hand, 900);
    }
    /// Whoever was in it is dead by some other hand than the house's: what hangs there is a thing, and goes the way of things.
    pub(super) fn is_only_a_thing(&mut self, l: Place, t: Tok, id: Id) {
        let (mut trunk, mut head) = (None, None);
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() {
            trunk = d.take(Seat::Torso);
            head = Some(Lump::from(Limb { soul: 0, grade: 0, ..d.head }));
            d.berth = Berth::Free;
        }
        self.people[id as usize].refitted();
        self.noted(id);
        self.goes_quiet(l, id);
        let what = self.works.mills.at(l).and_then(|m| m.works.docket(t)).map_or(What::Load, |d| d.what);
        // (at a table it is only she who is not there any more: what is being made of her is made to the end, and nobody is in it)
        if what == What::Work {
            if let Some(w) = self.table_mut(l, t) { w.who = 0; }
            if let Some(m) = self.works.mills.at_mut(l) { m.works.flow.tok_mut(t).c.docket.some = false; m.minds.retain(|i| i.who != id); }
            return;
        }
        let it = match (what, trunk, head) { (What::Body, Some(x), _) => It::Part(x), (What::Cube, ..) => It::Block(head.into_iter().collect()), (_, _, Some(x)) => It::Part(x), _ => It::Load(Load::default()) };
        self.is_now(l, t, it);
        if let Some(m) = self.works.mills.at_mut(l) {
            let d = &mut m.works.flow.tok_mut(t).c.docket;
            if d.what == What::Head { d.errand = Errand::Furnace; }
            m.minds.retain(|i| i.who != id);
        }
    }
    /// Somebody has put a head on that wall who has no business there, or it has always stood in that rack: it is one of those from now on, with a number.
    pub(super) fn is_on_the_wall(&mut self, l: Place, g: &Graph, n: u16, id: Id) {
        let Some(m) = self.works.mills.at(l) else { return };
        let lot = m.page_of(id).map(|t| t.no);
        let lot = lot.unwrap_or_else(|| self.opens_a_page(l, id, self.p(id).perch.as_ref().map_or(0, |p| p.by), "was found on the wall", 0.0));
        // (whoever is somebody's all the same, and has only been put down there, is left alone by the house)
        let theirs = self.p(id).droid.as_deref().is_some_and(|d| d.owner != 0);
        let mut d = Docket { lot, letter: if theirs { Letter::K } else { Letter::H }, begun: true, ..Docket::default() };
        self.reads_the_scales(&It::Soul(id), &mut d);
        for c in ["strip", "sorter", "header", "headline", "exam", "vault"] { d.clip(c); }
        let now = self.clock.t;
        let Some(s) = g.find("vault") else { return };
        let Some(m) = self.works.mills.at_mut(l) else { return };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Soul(id) });
        m.works.keep(s, t, Some(n));
        m.writes(lot, now, Step::Racked(n));
        if let Some(d) = self.people[id as usize].droid.as_deref_mut() { if d.owner == 0 { (d.firm, d.price) = (Some(l), None); } }
        self.is_there_now(l, t);
    }

    // ------------------------------------------------------------- the levers

    /// Somebody has their hand on one of them: a station, a way, a floor, one of the mains, or all of it. Nothing asks who that is.
    pub fn has_the_lever_down(&mut self, l: Place, what: Lever, stop: bool, by: Id) -> bool {
        let g = self.plan_at(l);
        let Some(m) = self.works.mills.at_mut(l) else { return false };
        let now = m.works.flow.now;
        if !m.pulls(g.as_deref(), what, stop) { return false; }
        m.stopped.retain(|s| s.0 != what);
        if stop { m.stopped.push((what, by, now)); }
        if by == PLAYER && stop { self.is_heard_of(l); }
        true
    }
    /// It is very quiet all at once. Everybody who hangs there hears it, and some of them think that it is for them.
    fn is_heard_of(&mut self, l: Place) {
        let now = self.clock.t;
        let v: Vec<Id> = self.works.mills.at(l).map_or(vec![], |m| m.souls().map(|s| s.1).collect());
        for id in v {
            if !self.p(id).wakeful() { continue; }
            if let Some(m) = self.works.mills.at_mut(l) { let i = m.inside_mut(id, now); i.hope = (i.hope + 0.08).min(1.0); }
        }
    }
    /// The hours of the house: the hooter, whoever has their dinner, how far behind the shift is; and those who come and turn on again what somebody has turned off.
    fn keeps_the_hours(&mut self, l: Place, g: &Graph) {
        let hour = self.clock.hour();
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let now = m.works.flow.now;
        let shift = (self.clock.t / (DAY / 3.0) - 0.75).floor() as i64;
        if m.shift.0 != shift {
            m.shift = (shift, 0);
            m.asked = (0.0, self.clock.t);
            m.hooter = now;
            m.works.rules.short = m.works.rules.short.saturating_add(2).min(10);
        }
        // ---- the jaws stand still while whoever chews has their dinner, whoever is in them
        if let Some(j) = named(g, "jaws") {
            let dinner = now < m.hooter + DINNER && now > DINNER;
            if dinner != m.dinner && !m.stopped.iter().any(|s| s.0 == Lever::Station(j)) { m.dinner = dinner; m.works.flow.posts[j as usize].halt = dinner; }
        }
        // ---- what there is to be done in a shift, and how much of it has been; nobody hurries at four in the morning
        // (of the time before somebody came no more is asked than there was then. A house that was put away before this was written down has always gone as it goes now)
        let gone = (self.clock.t / (DAY / 3.0) - 0.75).rem_euclid(1.0);
        if m.asked.1 <= 0.0 { m.asked = (m.pace() * gone, self.clock.t); }
        m.asked = (m.asked.0 + m.pace() * ((self.clock.t - m.asked.1) / (DAY / 3.0)).clamp(0.0, 1.0), self.clock.t);
        let behind = ((m.asked.0 as f32 * m.asks_for() as f32 / 10.0 - m.shift.1 as f32) / m.quota().max(1) as f32).clamp(0.0, 1.0);
        let to = (0.22 + 0.9 * behind + if (1.0..5.0).contains(&hour) { -0.10 } else { 0.0 }).clamp(0.05, 1.0);
        if m.dials[Dial::Haste as usize].is_none() { m.works.rules.haste += (to - m.works.rules.haste) * 0.01; }
        // ---- somebody comes, sees that it stands, and wonders why
        let at_the_desk = self.works.mills.is_somebody_at_the_desk(l);
        let awake = self.works.mills.at(l).map_or(0, |m| if m.unseen() { 6 } else { m.crew.iter().filter(|h| h.relish > 0.1 && self.p(h.id).wakeful()).count() });
        let Some(m) = self.works.mills.at_mut(l) else { return };
        // (as long as somebody stands at the master desk nobody down there turns anything on again: they look up, and wait)
        if m.stopped.is_empty() || awake == 0 || at_the_desk { return; }
        let v: Vec<(Lever, Id, Ms)> = m.stopped.iter().copied().filter(|s| now > s.2 + 60_000).collect();
        for (k, (what, by, at)) in v.into_iter().enumerate() {
            let Some(m) = self.works.mills.at_mut(l) else { return };
            if m.works.dice(now / BEAT + k as u64 * 977, at ^ 0x57A7) > 0.004 * awake as f32 { continue; }
            m.pulls(Some(g), what, false);
            m.stopped.retain(|s| s.0 != what);
            if by != 0 { if let Some(h) = m.crew.iter_mut().find(|h| h.ways.sore_at == 0 && h.relish > 0.4) { h.ways.sore_at = by; } }
        }
    }
    /// Somebody stands at the wall of drums and wants to know something, or has pulled a chain there. (Nobody goes in by that, and nobody comes out.)
    pub(super) fn somebody_asks(&mut self, l: Place, g: &Graph, s: St) {
        let Some(m) = self.works.mills.at_mut(l) else { return };
        if m.works.flow.posts[s as usize].run.is_some() || m.asks.is_empty() || !m.works.flow.runs(g, s as usize) { return; }
        let (o, lot) = m.asks.remove(0);
        let Some(option) = station::by_id("tally").and_then(|k| k.options.iter().find(|c| c.id == o)).map(|c| c.id) else { return };
        let hand = self.hand_at(l, g, s);
        self.has_begun(l, g, s, Offer { option, weight: 1.0, ..Offer::default() }, hand);
        // (whom it is about: nought, and it is whoever stands before it who wants to know)
        if let Some(t) = self.works.mills.at_mut(l).and_then(|m| m.tasks.iter_mut().find(|t| t.0 == s)) { t.1.order = lot; }
    }
    /// The Clerk is asked for something, by its word (`find`, `close`, `quota`, `appeal`, `hooter`, `stop`): about which lot.
    pub fn asks_the_clerk(&mut self, l: Place, what: &str, lot: u32) {
        if let Some(m) = self.works.mills.at_mut(l).filter(|m| m.asks.len() < 6) { m.asks.push((what.into(), lot)); }
        if what == "hooter" { if let Some(m) = self.works.mills.at_mut(l) { m.hooter = m.works.flow.now; } }
    }

    // ------------------------------------------------------------- what is decided

    /// What becomes of them: the letter. What they would fetch, what somebody has asked for, what whoever brought them has ticked; and how much of a hurry the house is in.
    pub(super) fn which_letter(&self, l: Place, d: &Docket, who: Id, option: &str) -> Letter {
        let Some(m) = self.works.mills.at(l) else { return Letter::B };
        let r = m.works.rules;
        let x = |tag: u64| m.works.dice(d.lot as u64, tag);
        let page = m.page(d.lot);
        if let Some(t) = page {
            if t.kept > self.clock.t { return Letter::K; }
            if t.ticks.whole { return Letter::W; }
        }
        let good = d.grade as f32 / 5.0;
        let wanted = m.orders.iter().filter_map(|o| o.part).any(|(s, c, _)| self.p(who).droid.as_deref().is_some_and(|d| d.limb(s).is_some_and(|l| l.class == c)));
        let heads = m.orders.iter().filter(|o| matches!(o.what, Errand::Graft | Errand::Copy | Errand::Rebuild | Errand::Store) && o.lot == 0 && o.part.is_none()).count() as f32;
        let b = |v: bool| v as u8 as f32;
        let hurry = r.haste;
        // (whoever gives out the letters looks up now and then. Where the careful bays stand about, more of them are taken apart with care; where the press does, more of them are pressed)
        let g = self.works.mills.plans.get(&l).filter(|_| r.full);
        let [bays, press] = [("undoer", 6.0), ("cuber", 3.2)].map(|(s, k)| g.map_or(1.0, |g| 1.0 + k * m.works.hungry(g, s)));
        let w = if who == 0 {
            [(0.55 * good * b(d.grade >= 3) + 0.05) * bays, 0.32 + 0.2 * hurry, 0.18 * press, 0.0, 0.0, 0.0, 0.0, 0.24 + 0.3 * (1.0 - good), 0.0]
        } else {
            [
                (0.12 + 0.55 * good * good + 0.9 * b(wanted)) * (1.25 - 0.6 * hurry) * bays,
                0.20 + 0.30 * hurry,
                (0.24 + 0.20 * (1.0 - good) + 0.15 * hurry) * press,
                // (what is worn through is not worth the trouble: it goes into the fire as it is, whoever is in it)
                0.04 + 0.24 * b(d.grade <= 1) + 0.10 * b(d.grade == 2) + 0.04 * hurry,
                (0.12 + 0.16 * heads.min(3.0) + 0.05 * good) * bays,
                0.04 + 0.22 * b(self.has_an_opening(l)) * b(d.walks && d.grade >= 2),
                0.0, 0.0,
                0.03 + 0.20 * b(d.grade >= 4 && d.has.count_ones() == 6),
            ]
        };
        // (big ones do not go into a frame for being taken apart, nor through the rolls)
        let w = if d.big() { [0.0, w[1] + 0.3, w[2], w[3], w[4], 0.0, 0.0, w[7], 0.0] } else { w };
        let all: f32 = w.iter().sum();
        // (at a glance she is wrong once in eight)
        let mut k = x(if option == "glance" { 0x61 } else { 0x62 }) * all;
        for (i, w) in w.iter().enumerate() { if k < *w { return Letter::ALL[i]; } k -= w; }
        Letter::B
    }
    /// And what it is when she has heard them out: now and then another one than she had meant to say. Mostly it changes nothing.
    pub(super) fn after_all(&self, l: Place, d: &Docket, who: Id, x: Letter) -> Letter {
        let Some(m) = self.works.mills.at(l).filter(|_| who != 0) else { return x };
        let odds = 0.06 + 0.20 * self.how_well_they_put_it(who) + 0.25 * m.works.rules.mercy;
        if m.works.dice(d.lot as u64, 0x63) >= odds { return x; }
        match x { Letter::D | Letter::C | Letter::B => Letter::H, Letter::A | Letter::H | Letter::S => Letter::W, x => x }
    }
    /// It is her last word, and it is written on the docket.
    pub(super) fn is_sorted(&mut self, l: Place, s: St, t: Tok, who: Id, pleaded: bool) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) else { return };
        let x = m.task(s).map_or(Letter::B, |t| t.letter);
        m.works.flow.tok_mut(t).c.docket.letter = x;
        if pleaded && who != 0 {
            let heard = !matches!(x, Letter::B | Letter::C | Letter::D);
            let i = m.inside_mut(who, now);
            i.hope = if heard { (i.hope + 0.2).min(1.0) } else { i.hope * 0.6 };
        }
        self.is_written(l, t, Step::Sorted(x));
    }
    /// How well somebody speaks for themselves, 0 .. 1.
    pub(super) fn how_well_they_put_it(&self, who: Id) -> f32 {
        if who == 0 || !self.p(who).wakeful() { return 0.0; }
        let q = self.p(who);
        let t = &q.nature().temper;
        (0.25 + 0.35 * t.extra + 0.25 * t.agree - 0.35 * q.mood.fear + 0.2 * self.what_they_know(who).is_some() as u8 as f32).clamp(0.0, 1.0)
    }
    /// The desk with nobody at it has been told something: a name, what one can do, whether one is quite well.
    pub(super) fn is_written_up(&mut self, l: Place, t: Tok, who: Id, n: u8) {
        let now = self.clock.t;
        let opening = self.has_an_opening(l);
        let Some(m) = self.works.mills.at_mut(l).filter(|m| m.works.flow.get(t).is_some()) else { return };
        let x = m.works.dice(who as u64, 0x64 + n as u64);
        let d = &mut m.works.flow.tok_mut(t).c.docket;
        match n {
            // (it is whether they could be of use there. Whoever could not is only what they were before)
            2 if d.letter == Letter::S && !opening => d.letter = Letter::A,
            // "is there anybody else we ought to ask?" And then there is not
            1 => { let i = m.inside_mut(who, now); i.hope *= 0.7; }
            // (a statement is read by somebody, one in nine)
            4 if x < 0.11 => { d.letter = Letter::K; let lot = d.lot; if let Some(p) = m.page_mut(lot) { p.kept = now + 3.0 * DAY; } }
            _ => {}
        }
    }
    /// Is there a place to be filled among those who work there?
    pub(super) fn has_an_opening(&self, l: Place) -> bool {
        let Some(m) = self.works.mills.at(l) else { return false };
        let tier = self.land.towns[l.0 as usize].lots.get(l.1 as usize).map_or(2, |q| q.order.tier);
        m.crew.len() < super::crew::hands_of_a_house(tier) - (m.house == 1) as usize
    }
    /// What there is to be said for one thing and against another, besides who has the lever: what somebody waits for, and what cannot be done at all with whoever stands there.
    pub(super) fn what_there_is_to_be_said(&self, l: Place, g: &Graph, s: St, v: &mut Vec<Offer>) {
        let Some(m) = self.works.mills.at(l) else { return };
        let id = g.posts[s as usize].id;
        let it = |t: Tok| m.works.flow.get(t).map(|t| &t.c.it);
        v.retain(|o| match (id, o.option) {
            ("header", "rejoin") => match (o.toks.first().and_then(|t| it(*t)), o.toks.get(1).and_then(|t| it(*t))) {
                (Some(It::Part(x)), Some(It::Soul(h))) => self.p(*h).droid.as_deref().is_some_and(|d| d.would(x, Seat::Torso).is_ok()),
                _ => false,
            },
            ("rebuild", "limb") => o.things.first().and_then(|t| it(t.1)).is_some_and(|x| if let It::Part(x) = x { o.toks.first().and_then(|t| it(*t)).is_some_and(|b| matches!(b, It::Soul(i) if self.p(*i).droid.as_deref().is_some_and(|d| d.place_for(x).is_ok()))) } else { false }),
            // (nobody is stood in the pages of the book who has been nobody for some time)
            ("copyist", _) => o.toks.first().and_then(|t| it(*t)).is_some_and(|x| matches!(x, It::Soul(i) if self.p(*i).droid.as_deref().is_some_and(|d| !d.head.broken()) && self.being_copied(*i).is_none())),
            _ => true,
        });
        for o in v.iter_mut() {
            match (id, o.option) {
                ("sorter", "wanted") => o.weight *= if m.orders.iter().any(|x| x.part.is_some()) { 4.0 } else { 0.5 },
                // (whoever has been let off the showing is let off)
                ("wipe", "show") => if let Some(p) = o.toks.first().and_then(|t| m.works.docket(*t)).and_then(|d| m.page(d.lot)) { if p.ticks.unseen { o.weight = 0.0; } },
                ("wipe", "days") => if let Some(p) = o.toks.first().and_then(|t| m.works.docket(*t)).and_then(|d| m.page(d.lot)) { if p.ticks.days { o.weight *= 20.0; } },
                _ => {}
            }
        }
        v.retain(|o| o.weight > 0.0);
    }
}

impl Stage {
    /// Somebody takes something that is nobody: an arm off a peg, a leg off the washing line, a trunk out of a frame, a parcel that is on its way up. It is in their bag now, and there is a
    /// number on it. (Whoever is somebody is let down, or carried off: that is another matter, and is done with their own hands.) What it was; or why not.
    pub fn takes_from_the_works(&mut self, l: Place, tok: Tok) -> Result<String, String> {
        let no = |t: &str| Err(t.to_string());
        let Some(g) = self.soc.plan_at(l) else { return no("There is no works here.") };
        let Some(t) = self.soc.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).cloned() else { return no("It is not there any more.") };
        let far = self.soc.where_on_the_line(key(l), tok).map_or(99.0, |w| (w.0 - self.you.pos).length());
        // (whatever hangs on a wall of its own is somewhere on that wall)
        if !self.creative && far > if matches!(t.at, Where::Kept(..)) { 8.0 } else { 4.5 } { return no("That is out of reach."); }
        if let Where::In(s) = t.at {
            let what = station::by_id(g.posts[s as usize].make).map_or("Something", |m| m.name);
            if self.soc.works.mills.at(l).is_some_and(|m| m.works.flow.runs(&g, s as usize)) { return Err(format!("{what} has hold of it. It would have to be stopped first.")); }
        }
        let v: Vec<Stack> = match &t.c.it {
            It::Part(x) => vec![Stack::part(*x)],
            It::Ware(Ware::Made { .. }) => return no("It is behind a little door, and the door is shut. One hands over one's half, or one buys it."),
            It::Ware(w) => self.soc.into_the_bag(w),
            It::Block(_) => return no("That is half a metre each way, and weighs what a piano weighs."),
            It::Load(_) => return no("There is nothing about it that one could take hold of."),
            It::Frame => return no("It is an empty frame, and hangs on a chain."),
            It::Soul(_) | It::Pair(..) => return no("That is somebody."),
            It::Work(_) => return no("It is held by seven ribs, and somebody looks on."),
        };
        let free = self.soc.p(PLAYER).bag.slots.iter().filter(|s| s.is_none()).count();
        if v.is_empty() || free < v.len() { return no(if v.is_empty() { "There is nothing in it." } else { "Your hands are full." }); }
        let name = v.first().map_or(String::new(), |s| s.name());
        let Some(m) = self.soc.works.mills.at_mut(l) else { return no("There is no works here.") };
        // (whose it was is on the zinc, and the zinc stays on the belt: so it is written down)
        if let It::Part(x) = &t.c.it { m.is_off(t.c.docket.lot, x); }
        m.works.taken(&g, tok);
        if let It::Ware(Ware::Goods(v)) = &t.c.it { for x in v { self.soc.is_listed(l, t.c.docket.lot, x, super::belongings::MISSING); } }
        for s in v { let _ = self.soc.p_mut(PLAYER).bag.add(s); }
        self.events.push(Event::Sound { name: "metal", at: self.you.pos + glam::Vec3::Y, loud: 0.5 });
        Ok(name)
    }
}

impl Mill {
    /// The mains and the levers. False, if there is no such thing.
    fn pulls(&mut self, g: Option<&Graph>, what: Lever, stop: bool) -> bool {
        let f = &mut self.works.flow;
        match what {
            Lever::Station(s) => match f.posts.get_mut(s as usize) { Some(p) => p.halt = stop, None => return false },
            Lever::Way(t) => match f.lanes.get_mut(t as usize) { Some(w) => w.halt = stop, None => return false },
            Lever::Floor(n) => { f.still.retain(|x| *x != n); if stop { f.still.push(n); } }
            Lever::Mains(c) => { if c as usize >= circuit::NAMES.len() { return false; } if stop { f.power &= !(1 << c) } else { f.power |= 1 << c } }
            // (all but the current in the hooks: they are to be awake when it begins again)
            Lever::All => f.power = if stop { 1 << circuit::FEED | 1 << circuit::CHUTES } else { u8::MAX },
            // (what goes all at once: `control.rs`)
            Lever::Gang(_) | Lever::Wheel(_) | Lever::Ring(_) | Lever::Brake => return g.is_some_and(|g| self.pulls_all_of_it(g, what, stop)),
        }
        true
    }
    /// So many kilograms are due in a shift: grams. What was due until now, and what is due until the end of it if the house goes on as it goes just now.
    pub fn quota(&self) -> u64 {
        let left = 1.0 - (self.asked.1 / (DAY / 3.0) - 0.75).rem_euclid(1.0);
        let usual = if self.asked.1 <= 0.0 { self.pace() } else { self.asked.0 + self.pace() * left };
        // (in whole kilos; and if somebody has asked for more, more)
        (usual / 1000.0).round() as u64 * 1000 * self.asks_for() / 10
    }
    /// Tenths of what is usual.
    fn asks_for(&self) -> u64 {
        (10 + 2 * self.due.clamp(-2, 2) as i64) as u64
    }
    /// About as many grams as go through in a shift when nobody asks for anything (`TRIAL=kilos` measures it): with somebody there, and on short time, when nobody has been there for days. So
    /// the shift is now a little behind and now a little ahead, and whoever wants more of it has them hurry.
    fn pace(&self) -> f64 {
        if bloom_mill::plan::is_great(self.house) { return if self.works.rules.full { 9_000_000.0 } else { 1_300_000.0 }; }
        match (self.house == 1, self.works.rules.full) { (false, true) => 6_600_000.0, (true, true) => 7_000_000.0, (false, false) => 700_000.0, (true, false) => 520_000.0 }
    }
    /// So much has been got through.
    pub(super) fn got_through(&mut self, grams: u32) {
        self.shift.1 += grams as u64;
    }
}
/// What there is of somebody who was made.
fn d_of(q: &Person) -> &crate::droid::Droid {
    q.droid.as_deref().expect("somebody who was made")
}
