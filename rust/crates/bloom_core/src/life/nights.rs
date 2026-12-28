//! Nights, feasts and market days.
//!
//! Nobody is sent out to make a street look lively. Some people cannot sit at home when tomorrow is a day off and
//! somebody they like is going; some have the price of a drink and nobody to talk to; most are tired. They go where it is
//! lit (`draw`), which is one quarter and hardly any other. The rest follows: a full house makes a queue at the door, a
//! crowd makes a fiddler, drink makes people ill round the corner, somebody sees somebody home, and the watch goes where
//! there will be trouble.

use super::estate::Place;
use super::item::goods;
use super::live::*;
use super::mind::{Errand, Goal};
use super::person::{Id, *};
use super::society::Society;
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::arch::{self, *};
use crate::civ::style::*;
use crate::civ::ward::Quarter;
use crate::rng::hash01;
use crate::time::{DAY, HOUR};
use crate::world::chunk::Reader;
use crate::world::props::{p, Use};
use glam::Vec3;

/// What a day is kept for, and so what is done on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood_ {
    /// music in the square until late
    Dance,
    /// something burning for whoever is not there
    Remember,
    /// a table in the street
    Table,
}

/// A day in the year that is not like the others.
pub struct Feast {
    pub name: &'static str,
    pub culture: u8,
    /// month from 0, day from 1
    pub month: usize,
    pub day: i64,
    pub mood: Mood_,
    /// what one says of it to a stranger
    pub says: &'static str,
}
const fn on(name: &'static str, culture: u8, month: usize, day: i64, mood: Mood_, says: &'static str) -> Feast {
    Feast { name, culture, month, day, mood, says }
}
use Mood_::{Dance, Remember, Table};

/// The calendar of the nine peoples.
pub const FEASTS: &[Feast] = &[
    on("Seed Supper", HEARTH, 1, 2, Table, "We eat the last of the old grain before the new goes in."),
    on("Harvest Home", HEARTH, 5, 3, Dance, "It's in. That's all. It's in, and we're not hungry yet."),
    on("Lantern Eve", HEARTH, 10, 4, Remember, "A light in every window, for whoever is still on the road."),
    on("the Carnival", CROWN, 0, 3, Dance, "Nobody is anybody tonight. That's the whole point of it."),
    on("Coronation Day", CROWN, 3, 1, Table, "The wine is free. The speeches are not optional."),
    on("the Long Supper", CROWN, 10, 4, Table, "One sits down at eight and gets up when the year is over."),
    on("Founders' Day", METRO, 4, 2, Dance, "There used to be a parade. Now there's a sale, and a band."),
    on("the Count-Down", METRO, 11, 4, Dance, "We stand in the cold and count backwards. Don't ask me."),
    on("the Neon Matsuri", KURO, 4, 3, Dance, "The Husbandry turned the grid off once. We've been turning it up ever since."),
    on("Signal Night", KURO, 7, 4, Remember, "You ring the numbers of the dead. Sometimes it rings."),
    on("Fool's Mass", GRAU, 2, 4, Dance, "The bishop sweeps the floor and the pig gives the sermon."),
    on("All Bones", GRAU, 8, 3, Remember, "We wash them, and we put them back. It's only manners."),
    on("First Blossom", YUKI, 2, 2, Table, "We sit under the trees and say nothing. It is considered loud."),
    on("Floating Lamps", YUKI, 4, 4, Remember, "They know the way back by the water."),
    on("the Payday Fair", DEEP, 6, 2, Dance, "A year's wages and one night to be rid of them."),
    on("Lamp Night", DEEP, 9, 1, Remember, "We read out the names. It takes until morning."),
    on("the Blessing of the Boats", SALT, 1, 4, Dance, "The priest wets the boats, and we wet the priest."),
    on("the Drowned Supper", SALT, 8, 4, Remember, "You lay a place, and you leave the door open. Wide."),
    on("the Rising", OSSU, 3, 3, Dance, "The water comes up, and everybody goes in with their clothes on."),
    on("the Return", OSSU, 7, 2, Remember, "They come for one night. One dresses, naturally."),
    on("the Even Night", KEEPERS, 3, 2, Table, "Every lamp at once, and nobody on the stairs. We sit and look at it."),
    on("the Knock", KEEPERS, 9, 3, Remember, "Somebody heard a knock, once. We go down to the gate and are quiet, in case."),
];
/// And of those who live in the cities that nobody has found (`civ::fallen`), who are nobody's people.
pub const KEEPERS: u8 = 10;

/// Whose work can wait for a day.
pub fn spared(r: Role) -> bool {
    !matches!(r, Role::Barkeep | Role::Cook | Role::Waiter | Role::Minstrel | Role::Dancer | Role::Dealer | Role::Actor | Role::Guard | Role::Captain | Role::Soldier | Role::Medic | Role::Nurse | Role::Firefighter | Role::Priest | Role::Monk | Role::Herder)
}
/// Does such a place stay open on a feast day?
pub fn serves_feasts(a: u16) -> bool {
    super::hours::sleepless(a) || super::hours::merry(a) || matches!(arch::kin(a), BAKERY | CAFE)
}

impl Society {
    /// What is being kept in a place today, if anything. The day goes on until five in the morning.
    pub fn feast(&self, town: u16) -> Option<&'static Feast> {
        self.feast_at(town, self.clock.t)
    }
    pub fn feast_at(&self, town: u16, t: f64) -> Option<&'static Feast> {
        let c = if self.land.history.places.get(town as usize)?.kept() { KEEPERS } else { self.land.towns.get(town as usize)?.culture };
        let d = crate::time::Clock { t: t - 5.0 * HOUR, ..self.clock };
        // (however long somebody has made the month, its last day is its last)
        FEASTS.iter().find(|f| f.culture == c && f.month == d.month_index() && f.day.min(d.month as i64) == d.month_day())
    }
    /// The day of the week on which people come in from round about with what they have to sell.
    pub fn market_day(&self, town: u16) -> usize {
        if self.land.towns.get(town as usize).is_some_and(|t| t.culture == OSSU) { 3 } else { 5 }
    }
    /// How much of an evening it promises to be, for one person: nothing to get up for, money in the pocket, friends out.
    pub fn eve(&self, id: Id) -> f32 {
        let q = self.p(id);
        let hour = self.clock.hour();
        let day = (self.clock.weekday() + if hour < 5.0 { 6 } else { 0 }) % 7;
        let free = super::mind::day_off(q, (day + 1) % 7) || q.role == Role::None;
        let pals = q.ties.iter().filter(|t| t.like > 0.3 && t.who > PLAYER).take(12).filter(|t| self.errands.get(t.who as usize).and_then(|e| e.as_ref()).is_some_and(|e| matches!(e.goal, Goal::Drinkup | Goal::Fun | Goal::Revel) && e.arrive <= self.clock.t)).count();
        (if free { 0.52 } else { 0.0 } + pals.min(3) as f32 * 0.16 + if q.coins > 40.0 { 0.08 } else { 0.0 }).min(1.0)
    }
    pub fn quarter_of(&self, l: Place) -> Option<Quarter> {
        let t = self.land.towns.get(l.0 as usize)?;
        let s = &t.lots.get(l.1 as usize)?.stand;
        let (w, d) = s.span();
        t.ward_at(s.x + w / 2, s.z + d / 2).map(|w| w.kind)
    }
    /// How strongly a place calls to somebody who wants an evening out: by where it is, and what hour it is.
    pub fn draw(&self, l: Place) -> f32 {
        let hour = self.clock.hour();
        let night = !(5.0..19.0).contains(&hour);
        if !night {
            return 0.0;
        }
        let late = if hour < 5.0 || hour > 22.0 { 1.0 } else { 0.55 };
        late * match self.quarter_of(l) {
            Some(Quarter::Night) => 0.85,
            Some(Quarter::Harbour) => 0.35,
            Some(Quarter::Heart | Quarter::Market) => 0.20,
            Some(Quarter::Foreign | Quarter::Slum) => 0.08,
            Some(_) => -0.25,
            None => 0.0,
        }
    }
    /// How many a house takes before the one at the door puts out an arm.
    pub fn room_for_more(&self, l: Place) -> i32 {
        let lot = &self.land.towns[l.0 as usize].lots[l.1 as usize];
        let (w, d) = lot.stand.span();
        let floor = (w * d) as f32;
        let most = match self.arch(l) {
            CLUB => floor / 9.0,
            CASINO => floor / 11.0,
            MUSIC_HALL | THEATRE => floor / 9.0,
            TAVERN | INN => floor / 6.0,
            NOODLES => floor / 7.0,
            _ => return 99,
        };
        most.max(8.0) as i32 - self.present(l).count() as i32
    }

    /// Where a people keeps a feast: in the square, unless it is one for the dead.
    pub(super) fn revel_place(&mut self, id: Id) -> Option<(Option<Place>, [f32; 3])> {
        let town = self.p(id).town;
        let f = self.feast(town)?;
        if f.mood == Remember && self.rng.chance(0.6) {
            let v: Vec<u16> = self.towns[town as usize].uses[Goal::Mourn as usize].iter().chain(&self.towns[town as usize].uses[Goal::Worship as usize]).copied().collect();
            if !v.is_empty() {
                let l = (town, *self.rng.pick(&v));
                return Some((Some(l), self.entry(l)));
            }
        }
        let c = self.middle(town);
        let r = match self.land.towns[town as usize].kind { crate::civ::history::Kind::Capital => 15.0, crate::civ::history::Kind::Town => 11.0, _ => 7.0 };
        for _ in 0..10 {
            let (a, d) = (self.rng.f32() * std::f32::consts::TAU, r * self.rng.f32().sqrt());
            let (x, z) = (c[0] + a.cos() * d, c[2] + a.sin() * d);
            if self.land.lot_at(x.floor() as i32, z.floor() as i32).is_none() {
                return Some((None, [x, self.land.level(x, z), z]));
            }
        }
        Some((None, c))
    }

    /// Where somebody with a fiddle goes: outside a door that a good many people use, in the evening.
    pub(super) fn corner_for(&mut self, id: Id) -> Option<(Place, [f32; 3])> {
        let town = self.p(id).town;
        let at = self.p(id).at;
        let t = self.land.towns[town as usize].clone();
        let hour = self.clock.hour();
        let mut v: Vec<(f32, u16)> = (0..t.lots.len() as u16)
            .filter(|l| { let a = self.arch((town, *l)); super::hours::merry(a) || (8.0..15.0).contains(&hour) && a == MARKET_HALL })
            .filter(|l| self.land.stands((town, *l)) && self.keeps_open((town, *l), self.clock.t))
            .map(|l| { let e = t.lots[l as usize].entry; (self.draw((town, l)) * 1.5 + self.present((town, l)).count().min(8) as f32 * 0.12 - (e[0] as f32 - at[0]).hypot(e[2] as f32 - at[2]) / 260.0, l) })
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let k = v.len().min(4);
        if k == 0 {
            return None;
        }
        let l = (town, v[self.rng.below(k)].1);
        let e = self.entry(l);
        // across the way, or a little along
        let s = self.land.street_by(e[0] as i32 + self.rng.int(-5, 5), e[2] as i32 + self.rng.int(-5, 5))?;
        Some((l, s))
    }

    /// Which door one of the watch goes to look at next: at night, where there is drink; by day, anywhere.
    pub(super) fn beat(&mut self, town: u16) -> Option<Place> {
        let n = self.land.towns[town as usize].lots.len();
        if n == 0 {
            return None;
        }
        let night = !(6.0..20.0).contains(&self.clock.hour());
        let mut best: Option<(f32, Place)> = None;
        for _ in 0..if night { 7 } else { 1 } {
            let l = (town, self.rng.below(n) as u16);
            let w = match self.quarter_of(l) { Some(Quarter::Night) => 1.0, Some(Quarter::Harbour | Quarter::Market) => 0.75, Some(Quarter::Slum | Quarter::Heart) => 0.6, _ => 0.25 } + super::hours::merry(self.arch(l)) as u8 as f32 * 0.4 + self.ajar.contains(&l) as u8 as f32 * 0.2 + self.rng.f32();
            if best.is_none_or(|b| w > b.0) {
                best = Some((w, l));
            }
        }
        best.map(|b| b.1)
    }

    /// The evening is over, out of sight: what it cost, who was sick, and who saw whom home.
    pub(super) fn after_hours(&mut self, id: Id, e: &Errand, hours: f32) {
        let now = self.clock.t;
        let hour = self.clock.hour();
        if self.p(id).body.drunk > 0.62 && self.rng.chance(0.5) {
            let p = self.p_mut(id);
            p.body.drunk *= 0.55;
            p.need.wash = (p.need.wash - 0.35).max(0.0);
            p.need.food = (p.need.food - 0.25).max(0.0);
            p.mood.shame = (p.mood.shame + 0.15).min(1.0);
        }
        if hours < 0.6 || !(21.0..24.0).contains(&hour) && hour > 5.0 {
            return;
        }
        let Some(l) = e.lot else { return };
        let v: Vec<Id> = self.present(l).filter(|x| *x != id && self.fond(id, *x) > 0.35).take(4).collect();
        let Some(w) = v.first().copied().filter(|_| self.rng.chance(0.25)) else { return };
        // a walk in the dark is worth an hour at a table
        for (a, b) in [(id, w), (w, id)] {
            let t = self.p_mut(a).tie_mut(b, now);
            t.trust = (t.trust + 0.05).min(1.0);
            t.known = (t.known + 0.02).min(1.0);
        }
    }
}

/// Could somebody play for money in the street? They have it in them, and nothing better to do.
pub fn musical(p: &Person) -> bool {
    p.role == Role::Minstrel || p.has_tag("musical") && matches!(p.role, Role::None | Role::Beggar | Role::Wanderer)
}

// ------------------------------------------------------------- where it can be seen

impl Stage {
    /// How many of those a house is reckoned to have in it stand outside in the line, or are on the last steps to it.
    pub(super) fn in_the_line(&self, l: Place, me: Option<Id>) -> i32 {
        let there = |i: Id| self.soc.errands[i as usize].as_ref().is_some_and(|e| e.lot == Some(l) && e.arrive <= self.soc.clock.t);
        self.live.iter().flatten().filter(|o| o.plan.iter().any(|s| matches!(s, Step::Line { lot } if *lot == l)) && Some(o.id) != me && there(o.id)).count() as i32 + me.is_some_and(there) as i32
    }
    /// They get to the door and there is no room. How long does one stand in the cold for that?
    pub(super) fn stand_in_line(&mut self, a: &mut Live, l: Place, dt: f32) -> (Vec3, bool) {
        let e = Vec3::from(self.soc.entry(l));
        let patience = 40.0 + 60.0 * (self.soc.p(a.id).id % 7) as f32 / 7.0 - 25.0 * self.soc.cold;
        let line: Vec<Id> = {
            let mut v: Vec<(f32, Id)> = self.live.iter().flatten().filter(|o| matches!(o.plan.front(), Some(Step::Line { lot }) if *lot == l)).map(|o| (-o.t, o.id)).chain([(-a.t, a.id)]).collect();
            v.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            v.into_iter().map(|x| x.1).collect()
        };
        let k = line.iter().position(|i| *i == a.id).unwrap_or(0);
        if k == 0 && a.t > 2.0 && self.soc.room_for_more(l) + self.in_the_line(l, Some(a.id)) > 0 {
            return (Vec3::ZERO, true);
        }
        if a.t > patience {
            // another night
            self.utter_at(a, 0, &Topic::Nobody, 0.4);
            if let Some(q) = &mut self.soc.errands[a.id as usize] {
                // (an evening on the pavement is not an evening out)
                (q.arrive, q.until) = (self.soc.clock.t, self.soc.clock.t);
            }
            a.arrived = true;
            a.plan.clear();
            return (Vec3::ZERO, true);
        }
        // along the wall, one behind the other
        let d = self.front_door(l).map(|d| Vec3::new(d.0 as f32 + 0.5, e.y, d.2 as f32 + 0.5)).unwrap_or(e);
        let out = Vec3::new(e.x - d.x, 0.0, e.z - d.z).normalize_or(Vec3::NEG_Z);
        let along = Vec3::new(-out.z, 0.0, out.x) * if l.1 % 2 == 0 { 1.0 } else { -1.0 };
        let to = e + along * (1.1 + 0.95 * k as f32) - out * 0.15;
        let to = self.step_off(to, 2, |q| (q - to).length()).unwrap_or(to);
        let far = Vec3::new(to.x - a.pos.x, 0.0, to.z - a.pos.z).length();
        if far > 0.55 {
            let t = a.t;
            let r = self.go(a, to, 0.35, Pace::Stroll, dt);
            a.t = t;
            if let Reach::Going(v) = r {
                return (v, false);
            }
        }
        self.turn(a, yaw_of(-along), dt * 0.7);
        a.sub -= dt;
        if a.sub <= 0.0 {
            a.sub = a.rng.range(3.0, 8.0);
            let cold = self.soc.cold > 0.5;
            a.act = *a.rng.pick(if cold { &[Act::HugSelf, Act::Shiver, Act::None, Act::Tap][..] } else { &[Act::None, Act::CrossArms, Act::LookAround, Act::Tap, Act::HandOnHip][..] });
            if a.rng.chance(0.2) && a.say.is_none() {
                self.utter_at(a, line.get(k.wrapping_sub(1)).copied().unwrap_or(0), &Topic::InLine, 0.4);
            }
        }
        (Vec3::ZERO, false)
    }

    /// On a mild night half the house stands in front of it, by twos and threes, where it is cooler and one can hear oneself speak.
    /// Where this one would stand, and what they would stand round, if they are of that mind.
    pub(super) fn out_in_front(&mut self, a: &Live, l: Place) -> Option<(Vec3, Vec3)> {
        let hour = self.soc.clock.hour();
        if !super::hours::merry(self.soc.arch(l)) || (3.5..17.0).contains(&hour) || self.soc.rain > 0.3 || self.soc.cold > 0.62 || !self.soc.keeps_open(l, self.soc.clock.t) {
            return None;
        }
        let q = self.soc.p(a.id);
        let extra = q.pheno.as_ref().map_or(0.0, |p| p.temper.extra);
        let like = 0.36 + 0.14 * extra + 0.22 * self.soc.draw(l) - 0.45 * (self.soc.cold - 0.25).max(0.0) - 0.5 * self.soc.rain;
        if hash01(self.soc.seed ^ 0x0DD7, &[a.id as i64, l.1 as i64, (self.soc.clock.t / DAY).floor() as i64]) > like {
            return None;
        }
        // (somebody has to be in there for others to have come out)
        let there = self.live.iter().flatten().filter(|o| o.id != a.id && matches!(o.plan.back(), Some(Step::Stay(Stay::Outside))) && self.soc.errands[o.id as usize].as_ref().is_some_and(|e| e.lot == Some(l))).count();
        if there >= (self.soc.present(l).count() * 3 / 5).clamp(2, 12) {
            return None;
        }
        // out of the doorway, to one side of it and to the other, three to a ring
        let e = Vec3::from(self.soc.entry(l));
        let d = self.front_door(l).map(|d| Vec3::new(d.0 as f32 + 0.5, e.y, d.2 as f32 + 0.5))?;
        let out = Vec3::new(e.x - d.x, 0.0, e.z - d.z).normalize_or(Vec3::NEG_Z);
        let along = Vec3::new(-out.z, 0.0, out.x);
        let (ring, k) = (there / 3, there % 3);
        let mid = e + along * (2.4 + 2.5 * (ring / 2) as f32) * if ring % 2 == 0 { 1.0 } else { -1.0 } + out * (0.5 + 0.8 * (ring % 3) as f32);
        let w = k as f32 * 2.09 + ring as f32 * 1.3;
        let to = mid + (along * w.cos() + out * w.sin()) * 0.8;
        let taken: Vec<Vec3> = self.near(mid, 5.0).filter(|s| s.id != a.id).map(|s| s.pos).collect();
        let at = self.step_off(to, 3, |q| (q - to).length() + taken.iter().filter(|p| (**p - q).length() < 0.6).count() as f32 * 3.0 + if (q - d).length() < 1.6 { 6.0 } else { 0.0 })?;
        Some((at, mid))
    }
    /// Standing about there: a mouthful, a laugh, whoever goes by.
    pub(super) fn stand_outside(&mut self, a: &mut Live, dt: f32) {
        let now = self.soc.clock.t;
        let l = self.soc.errands[a.id as usize].as_ref().and_then(|e| e.lot);
        // the lamps go out behind them, or it begins to rain
        if a.sub <= 0.0 && (l.is_some_and(|l| !self.soc.keeps_open(l, now)) || self.soc.rain > 0.45) {
            if let Some(e) = &mut self.soc.errands[a.id as usize] {
                e.until = e.until.min(now);
            }
            a.hold = [0; 2];
            return;
        }
        if a.sub <= 0.0 {
            a.sub = a.rng.range(3.0, 9.0);
            let drink = crate::life::item::prop_of(a.hold[1]).is_some_and(|k| matches!(crate::world::props::DEFS[k as usize].what, Use::Drink(..)));
            let merry = self.soc.p(a.id).body.drunk;
            a.act = if drink && a.rng.chance(0.40) { Act::Drink } else { *a.rng.pick(if merry > 0.3 { &[Act::None, Act::Laugh, Act::Laugh, Act::Gesture, Act::Cheer, Act::LookAround][..] } else { &[Act::None, Act::None, Act::Laugh, Act::CrossArms, Act::Gesture, Act::LookAround, Act::HandOnHip][..] }) };
            if a.act == Act::Drink {
                a.sub = 2.6;
            } else if a.act == Act::Laugh {
                self.events.push(Event::Sound { name: "laugh", at: a.pos + Vec3::Y, loud: 0.35 });
            }
        }
        self.fidget(a, dt);
        self.strike_up(a, 0.02);
    }

    /// What comes after an evening out: into the next plan, in front of it.
    pub(super) fn homeward(&mut self, a: &mut Live, from: Option<Place>) {
        let hour = self.soc.clock.hour();
        let me = a.pos;
        let q = self.soc.p(a.id);
        if !q.adult(&self.soc.clock) {
            return;
        }
        let drunk = q.body.drunk;
        // ---- it was the last one that did it
        if drunk > 0.5 && a.rng.chance((drunk - 0.35) * 1.3) {
            let door = from.map_or(me, |l| Vec3::from(self.soc.entry(l)));
            let to = self.corner(a, door).unwrap_or(door);
            for s in [Step::Go { to, ok: 0.9, pace: Pace::Brisk }, Step::Sick, Step::Do { act: Act::WipeBrow, secs: 1.5, at: None }].into_iter().rev() {
                a.plan.push_front(s);
            }
            a.t = 0.0;
            return;
        }
        if (5.0..20.5).contains(&hour) || drunk > 0.5 {
            return;
        }
        // ---- and somebody ought not to walk by themselves
        let brave = q.pheno.as_ref().map_or(0.0, |p| p.temper.empathy * 0.2 + p.temper.bond * 0.15);
        let v: Vec<Id> = self.near(me, 9.0).filter(|s| s.id != a.id && s.id != PLAYER && s.kind == Being::Person && !s.down).map(|s| s.id).collect();
        let who = v.into_iter().filter(|w| {
            let o = self.soc.p(*w);
            o.adult(&self.soc.clock) && o.home.is_some() && o.home != q.home && self.get(*w).is_some_and(|l| l.react.is_none() && l.bound == Bound::Free)
        }).map(|w| {
            let o = self.soc.p(w);
            let t = q.tie(w).map_or((0.0, 0.0), |t| (t.like, t.love));
            let rough = o.home.map_or(0.0, |h| if matches!(self.soc.quarter_of((h.town, h.lot)), Some(Quarter::Slum | Quarter::Harbour | Quarter::Works)) { 0.15 } else { 0.0 });
            (t.0 * 0.6 + t.1 * 0.7 + o.body.drunk * 0.8 + rough + brave - 0.35, w)
        }).max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((k, w)) = who.filter(|w| w.0 > 0.0) {
            if a.rng.chance((0.2 + k).min(0.85)) {
                self.see_home(a, w);
            }
        }
    }
    /// One goes home, and the other goes with them as far as the door.
    fn see_home(&mut self, a: &mut Live, who: Id) {
        let Some(i) = self.at.get(&who).copied() else { return };
        let Some(mut b) = self.live[i].take() else { return };
        let home = self.soc.p(who).home.map(|h| (h.town, h.lot));
        if let Some(l) = home {
            let at = Vec3::from(self.soc.entry(l));
            if (at - b.pos).length() < 260.0 && !matches!(b.plan.front(), Some(Step::Stay(Stay::Bed | Stay::Serve | Stay::Bench | Stay::Tend))) {
                self.utter_at(a, who, &Topic::SeeHome, 0.5);
                self.dismount(&mut b);
                b.chat = None;
                b.plan.push_front(Step::Go { to: at, ok: 1.3, pace: Pace::Stroll });
                b.t = 0.0;
                a.plan.push_front(Step::Along { who, lot: l });
                a.t = 0.0;
            }
        }
        self.live[i] = Some(b);
    }
    /// Beside somebody until they are at their door.
    pub(super) fn bring_home(&mut self, a: &mut Live, who: Id, l: Place, dt: f32) -> (Vec3, bool) {
        let Some(s) = self.shade(who).copied() else { return (Vec3::ZERO, true) };
        let door = Vec3::from(self.soc.entry(l));
        let drunk = self.soc.p(who).body.drunk;
        if (s.pos - door).length() < 2.6 || a.t > 260.0 {
            if (a.pos - s.pos).length() < 6.0 {
                self.turn(a, yaw_of(s.pos - a.pos), dt);
                self.utter_at(a, who, &Topic::GoodNight, 0.45);
                self.mail.push((who, Msg::Say { from: a.id, topic: Topic::GoodNight, secs: 0.0 }));
                let now = self.soc.clock.t;
                for (x, y) in [(a.id, who), (who, a.id)] {
                    let t = self.soc.p_mut(x).tie_mut(y, now);
                    (t.trust, t.like) = ((t.trust + 0.08).min(1.0), (t.like + 0.04).min(1.0));
                }
                let dear = self.soc.p(a.id).tie(who).is_some_and(|t| t.love > 0.45);
                a.plan.insert(1.min(a.plan.len()), Step::Do { act: if dear { Act::Hug } else { Act::Wave }, secs: if dear { 2.6 } else { 1.4 }, at: Some(s.pos + Vec3::Y * 1.1) });
            }
            return (Vec3::ZERO, true);
        }
        // on the side of the road; and a hand under the elbow of whoever needs it
        let ahead = if s.vel.length() > 0.3 { s.vel.normalize_or_zero() } else { dir_of(s.yaw) };
        let side = Vec3::new(-ahead.z, 0.0, ahead.x) * if a.id % 2 == 0 { 0.72 } else { -0.72 };
        let to = s.pos + side + ahead * 0.25;
        let gap = Vec3::new(to.x - a.pos.x, 0.0, to.z - a.pos.z).length();
        a.act = if drunk > 0.45 && gap < 0.9 { Act::HoldHands } else { Act::None };
        a.tgt = (a.act == Act::HoldHands).then_some(s.pos + Vec3::Y * 1.0);
        let t = a.t;
        let r = if gap > 0.4 { self.go(a, to, 0.3, if gap > 3.0 { Pace::Brisk } else { Pace::Walk }, dt) } else { Reach::There };
        a.t = t;
        match r { Reach::Going(v) => (v.clamp_length_max(if gap < 1.2 { s.vel.length().max(0.5) + 0.35 } else { 9.0 }), false), _ => (Vec3::ZERO, false) }
    }
    /// Round the corner, out of the light: a wall at one's back, and as few eyes as may be.
    pub(super) fn corner(&mut self, a: &Live, from: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let eyes: Vec<Vec3> = self.near(from, 24.0).filter(|q| q.id != a.id).map(|q| q.eye).collect();
        let mut best: Option<(f32, Vec3)> = None;
        for k in 0..14 {
            let w = (k as f32 + self.rng.f32() * 0.7) * 0.449;
            let r = 4.0 + (k % 5) as f32 * 2.6;
            let to = from + Vec3::new(w.cos(), 0.0, w.sin()) * r;
            let Some(q) = self.step_off(Vec3::new(to.x, from.y, to.z), 1, |q| (q - to).length()) else { continue };
            if self.roofed(q) || self.soc.land.lot_at(q.x as i32, q.z as i32).is_some_and(|l| self.soc.awake_in(l)) {
                continue;
            }
            let mut rd = Reader::new(&store);
            let wall = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().filter(|d| space::sight(&mut rd, q + Vec3::Y, q + Vec3::Y + Vec3::new(d.0, 0.0, d.1) * 1.6) < 0.5).count().min(2) as f32;
            let seen = eyes.iter().map(|e| space::sight(&mut rd, *e, q + Vec3::Y * 1.2)).sum::<f32>();
            let v = wall * 0.7 - seen * 0.8 - r * 0.03;
            if best.is_none_or(|b| v > b.0) {
                best = Some((v, q));
            }
        }
        best.map(|b| b.1).filter(|q| self.handy(a, *q, 2500))
    }
    /// Better out than in.
    pub(super) fn be_sick(&mut self, a: &mut Live, dt: f32) -> bool {
        (a.act, a.tgt) = (if a.t < 1.4 { Act::Retch } else { Act::Vomit }, None);
        if a.t - dt < 1.4 && a.t >= 1.4 {
            self.events.push(Event::Sound { name: "retch", at: a.pos + Vec3::Y, loud: 0.6 });
            let p = self.soc.p_mut(a.id);
            p.body.drunk *= 0.55;
            p.need.wash = (p.need.wash - 0.35).max(0.0);
            p.need.food = (p.need.food - 0.25).max(0.0);
            a.feel("shame", 0.3);
            a.feel("disgust", 0.3);
            let me = a.pos;
            for o in self.live.iter_mut().flatten().filter(|o| (o.pos - me).length() < 7.0 && o.react.is_none()) {
                o.feel("disgust", 0.35);
                o.focus = Focus { at: me, who: a.id, pull: 1.0, until: self.time + 1.2 };
            }
        }
        if a.t < 4.4 {
            return false;
        }
        a.act = Act::None;
        true
    }

    /// Somebody with a guitar, and whoever stops to listen.
    pub(super) fn busk(&mut self, a: &mut Live) {
        a.stance = Stance::Stand;
        if a.sub > 0.0 {
            return;
        }
        a.sub = a.rng.range(3.4, 4.6);
        (a.act, a.hold) = (Act::Strum, [0, goods(p::GUITAR)]);
        self.events.push(Event::Sound { name: "phrase_string", at: a.pos + Vec3::Y, loud: 0.6 });
        let (me, skill) = (a.pos, self.soc.p(a.id).skill(super::item::Skill::Art));
        let v: Vec<Id> = self.near(me, 9.0).filter(|s| s.id != a.id && s.kind == Being::Person && !s.down).map(|s| s.id).collect();
        let mut got = 0.0;
        for w in v {
            let Some(o) = self.get_mut(w) else { continue };
            o.feel("joy", 0.05 + 0.12 * skill);
            let stops = o.react.is_none() && o.chat.is_none() && !o.anchored && o.rng.chance(0.10 + 0.25 * skill) && matches!(o.plan.front(), Some(Step::Go { .. })) && !o.plan.iter().any(|s| matches!(s, Step::Along { .. } | Step::Sick | Step::Usher { .. } | Step::Key { .. }));
            if stops {
                // a coin, and a minute
                o.halt();
                o.plan.push_front(Step::Do { act: *o.rng.pick(&[Act::Clap, Act::Groove, Act::None, Act::Nod]), secs: 5.0, at: None });
                o.plan.push_front(Step::Face(me));
                o.t = 0.0;
                let q = self.soc.p_mut(w);
                let n = (0.2 + q.coins * 0.01).min(1.5).min(q.coins);
                q.coins -= n;
                got += n;
            }
        }
        let q = self.soc.p_mut(a.id);
        q.coins += got;
        q.need.fun = (q.need.fun + 0.01).min(1.0);
        if got > 0.0 {
            self.events.push(Event::Sound { name: "coin", at: me, loud: 0.25 });
        }
    }

    /// Is the town keeping a feast here and now, and which one: for the ears, the lamps and the map.
    pub fn feast_here(&self) -> Option<&'static Feast> {
        let c = self.you.pos;
        self.soc.land.town_at(c.x as i32, c.z as i32).and_then(|t| self.soc.feast(t.place))
    }
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;

    /// Midnight on the eve of a day off, in every capital: where people are out, it is one quarter and not another.
    #[test]
    fn some_quarters_sleep() {
        let mut s = world(5);
        // to the eve of the day of rest
        while s.clock.weekday() != 5 {
            s.advance(s.clock.t + 6.0 * HOUR);
        }
        s.advance((s.clock.t / DAY).floor() * DAY + 23.0 * HOUR);
        if std::env::var("SAY").is_ok() {
            let mut all = std::collections::BTreeMap::new();
            for t in s.land.towns.iter().filter(|t| t.kind == crate::civ::history::Kind::Capital && t.culture < 9) {
                for i in &s.towns[t.place as usize].folk {
                    *all.entry(s.errands[*i as usize].as_ref().map_or("nothing".into(), |e| format!("{:?}", e.goal))).or_insert(0usize) += 1;
                }
                eprintln!("---- {} of {:?}, {} souls", s.land.history.places[t.place as usize].name, t.culture, s.towns[t.place as usize].folk.len());
                for w in &t.wards {
                    let v: Vec<u16> = (0..t.lots.len() as u16).filter(|l| { let q = &t.lots[*l as usize].stand; let d = q.span(); t.ward_at(q.x + d.0 / 2, q.z + d.1 / 2).is_some_and(|x| x.name == w.name) }).collect();
                    if w.kind != Quarter::Night { eprint!(" {:?} {}", w.kind, v.len()); continue }
                    eprintln!();
                    for l in v {
                        let k = (t.place, l);
                        eprintln!("   {:?} {} {}: {} staff {}, {} in, open {}, tended {}", w.kind, l, ARCHES[t.lots[l as usize].order.arch as usize].name, s.lots.get(&k).map_or("none".into(), super::super::hours::board), s.lots.get(&k).map_or(0, |f| f.staff.len()), s.present(k).count(), s.keeps_open(k, s.clock.t), s.attended(k));
                    }
                }
                eprintln!();
            }
            let mut v: Vec<_> = all.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            eprintln!("{v:?}");
        }
        let (mut night, mut homes, mut ln, mut lh) = (0usize, 0usize, 0usize, 0usize);
        let mut out = 0;
        for t in s.land.towns.iter().filter(|t| t.kind == crate::civ::history::Kind::Capital && t.culture < 9) {
            let mut row = (0, 0, 0, 0);
            for l in 0..t.lots.len() as u16 {
                let k = (t.place, l);
                let n = s.present(k).filter(|i| s.errands[*i as usize].as_ref().is_some_and(|e| matches!(e.goal, Goal::Drinkup | Goal::Fun | Goal::Revel | Goal::Court | Goal::Busk) || e.goal == Goal::Eat && s.p(*i).home.is_none_or(|h| (h.town, h.lot) != k))).count();
                out += n;
                match s.quarter_of(k) {
                    Some(Quarter::Night) => { row.0 += n; row.1 += 1; }
                    Some(Quarter::Homes) => { row.2 += n; row.3 += 1; }
                    _ => {}
                }
            }
            eprintln!("{:12} {} out in the night quarter ({} houses), {} among the homes ({})", s.land.history.places[t.place as usize].name, row.0, row.1, row.2, row.3);
            (night, ln, homes, lh) = (night + row.0, ln + row.1, homes + row.2, lh + row.3);
        }
        eprintln!("{out} people out at eleven, in nine capitals");
        assert!(ln > 40 && lh > 100, "{ln} houses in night quarters, {lh} among homes");
        let (a, b) = (night as f32 / ln as f32, homes as f32 / lh as f32);
        assert!(a > 6.0 * b && night > 60, "{a:.2} to a house where the lights are, {b:.2} where people live");
    }

    /// Not in the capitals alone. In every town that has the one quarter and the other, on a working day and on the eve of a day off,
    /// more people are out to a house where the lights are than where people live; and hardly anywhere is it the other way about.
    #[test]
    fn every_town_has_its_street() {
        let out = |s: &Society, k: Place| s.present(k).filter(|i| s.errands[*i as usize].as_ref().is_some_and(|e| matches!(e.goal, Goal::Drinkup | Goal::Fun | Goal::Revel | Goal::Busk))).count();
        for eve in [2, 5] {
            let mut s = world(5);
            while s.clock.weekday() != eve {
                s.advance(s.clock.t + 6.0 * HOUR);
            }
            s.advance((s.clock.t / DAY).floor() * DAY + 23.0 * HOUR);
            let (mut n, mut sleepy, mut odd) = (0, 0, vec![]);
            // (on a feast the whole place is out)
            for t in s.land.towns.iter().filter(|t| t.culture < 9 && s.feast(t.place).is_none()) {
                let mut row = [(0usize, 0usize); 2];
                for k in (0..t.lots.len() as u16).map(|l| (t.place, l)).filter(|k| s.land.stands(*k) && ARCHES[s.drawn(*k) as usize].cat != crate::civ::arch::Cat::Home) {
                    let q = match s.quarter_of(k) { Some(Quarter::Night) => 0, Some(Quarter::Homes) => 1, _ => continue };
                    row[q] = (row[q].0 + out(&s, k), row[q].1 + 1);
                }
                let houses = |q: Quarter| (0..t.lots.len() as u16).filter(|l| s.land.stands((t.place, *l)) && s.quarter_of((t.place, *l)) == Some(q)).count();
                let (a, b) = (houses(Quarter::Night), houses(Quarter::Homes));
                if a == 0 || b == 0 {
                    continue;
                }
                n += 1;
                sleepy += (row[0].0 + row[1].0 == 0) as usize;
                if row[0].0 * b < row[1].0 * a {
                    odd.push(format!("{}: {} out by {a} houses where the lights are, {} by {b} where people live", s.land.history.places[t.place as usize].name, row[0].0, row[1].0));
                }
            }
            eprintln!("{n} towns with both, {sleepy} of them fast asleep, the wrong way about in {odd:?}");
            assert!(n > 15 && sleepy * 5 < n && odd.len() * 8 < n, "{sleepy} asleep and {} the wrong way about, of {n}: {odd:?}", odd.len());
        }
    }

    /// The same hour seen from the pavement: where the lights are people stand in front of the houses, glass in hand; and where people
    /// live there is hardly a soul.
    #[test]
    fn in_front_of_the_houses() {
        let mut st = Stage::new(world(5), Default::default());
        while st.soc.clock.weekday() != 5 {
            st.soc.advance(st.soc.clock.t + 6.0 * HOUR);
        }
        st.soc.advance((st.soc.clock.t / DAY).floor() * DAY + 22.5 * HOUR);
        let land = st.soc.land.clone();
        let (mut lively, mut quiet, mut n) = (0, 0, 0);
        for t in land.towns.iter().filter(|t| t.kind == crate::civ::history::Kind::Capital && t.culture < 9).step_by(2) {
            // by the house with the most people in it, in the one quarter and in the other
            let mut best = [Quarter::Night, Quarter::Homes].map(|k| (0..t.lots.len() as u16).filter(|l| land.stands((t.place, *l)) && st.soc.quarter_of((t.place, *l)) == Some(k)).max_by_key(|l| (st.soc.present((t.place, *l)).filter(|i| st.soc.errands[*i as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep)).count(), *l)).map(|l| Vec3::from(st.soc.entry((t.place, l)))).unwrap_or(Vec3::from(st.soc.middle(t.place))));
            let mut seen = [0usize; 2];
            for (k, c) in best.iter_mut().enumerate() {
                super::super::hours::tests::lay(&st, (*c).into(), 3);
                (st.you.pos, st.you.here) = (*c + Vec3::Y * 9.0, true);
                for _ in 0..120 {
                    st.tick(0.05);
                }
                let v: Vec<&Live> = st.live.iter().flatten().filter(|a| a.id > PLAYER && (a.pos - *c).length() < 50.0 && (land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32).is_none() || matches!(a.plan.back(), Some(Step::Stay(Stay::Outside))))).map(|a| &**a).collect();
                // (whoever is only on the way home lives there)
                seen[k] = v.iter().filter(|a| k == 0 || !matches!(a.plan.front(), Some(Step::Go { .. }))).count();
                if k == 0 {
                    let glass = v.iter().filter(|a| matches!(a.plan.back(), Some(Step::Stay(Stay::Outside)))).count();
                    eprintln!("{}: {} in the street ({glass} in front of a house) of {} on the stage", land.history.places[t.place as usize].name, v.len(), st.live.iter().flatten().count());
                }
            }
            eprintln!("   and {} where people live", seen[1]);
            if std::env::var("SAY").is_ok() {
                let c = best[1];
                for a in st.live.iter().flatten().filter(|a| a.id > PLAYER && (a.pos - c).length() < 50.0 && land.lot_at(a.pos.x.floor() as i32, a.pos.z.floor() as i32).is_none()) {
                    let p = st.soc.p(a.id);
                    eprintln!("      {} {:?} {:.0} m off, {:?}, {:?}, home {:?}, plan {:?}", p.name(), p.role, (a.pos - c).length(), st.soc.errands[a.id as usize].as_ref().map(|e| (e.goal, e.lot, e.arrive - st.soc.clock.t)), a.stance, p.home.map(|h| (h.town, h.lot)), a.plan.iter().map(|s| format!("{s:?}").chars().take(40).collect::<String>()).collect::<Vec<_>>());
                }
            }
            (lively, quiet, n) = (lively + seen[0], quiet + seen[1], n + 1);
        }
        assert!(n >= 4 && lively >= 7 * n && quiet * 2 < lively, "{lively} in the street where the lights are, {quiet} where people live, in {n} capitals");
    }

    /// Everybody has two feasts at least, on days that exist; on them the shops are shut and the square is full.
    #[test]
    fn a_feast_is_kept() {
        for c in 0..9u8 {
            let v: Vec<&Feast> = FEASTS.iter().filter(|f| f.culture == c).collect();
            assert!(v.len() >= 2 && v.iter().all(|f| f.month < 12 && (1..=4).contains(&f.day)), "{c}");
        }
        let mut s = world(5);
        let town = s.land.history.capital(HEARTH).expect("a capital").id;
        let year = s.clock.year_days();
        let f = &FEASTS[1];
        let day = (0..year).map(|d| (s.clock.t / DAY).floor() + d as f64).find(|d| s.feast_at(town, d * DAY + 12.0 * HOUR).is_some_and(|g| g.name == f.name)).expect("it comes round once a year");
        // (nobody has to live through a summer for it)
        s.clock.t = day * DAY - 2.0 * HOUR;
        for i in 2..s.people.len() as Id {
            if s.p(i).alive() && s.p(i).role != Role::Stock {
                s.drop_errand(i);
                s.next(i);
            }
        }
        s.advance(day * DAY + 11.0 * HOUR);
        let l = (0..s.land.towns[town as usize].lots.len() as u16).map(|l| (town, l)).find(|l| s.arch(*l) == GENERAL).expect("a shop");
        assert!(!s.keeps_open(l, s.clock.t) && s.feast(town).is_some_and(|g| g.name == "Harvest Home"));
        s.advance(day * DAY + 20.0 * HOUR);
        let c = s.middle(town);
        let n = s.towns[town as usize].folk.iter().filter(|i| s.errands[**i as usize].as_ref().is_some_and(|e| e.goal == Goal::Revel && e.arrive <= s.clock.t && (e.to[0] - c[0]).hypot(e.to[2] - c[2]) < 30.0)).count();
        let all = s.towns[town as usize].folk.len();
        eprintln!("{n} of {all} in the square at eight");
        assert!(n * 6 > all, "{n} of {all}");
    }
}
