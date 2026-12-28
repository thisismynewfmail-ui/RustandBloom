//! Shops that shut.
//!
//! A business keeps the hours of its trade, in the way of its people, as late as the quarter it stands in will bear and
//! for as long as there are hands for it. Whoever has the key does the shutting: they see people out, put the lamps out,
//! turn the sign, step out, lock up, try the handle and go home; and in the morning the other way about. What nobody is
//! there to see is reckoned by the same rules (`barred`). Homes are locked by whoever goes to bed last, if they are the
//! sort that locks, or live where one had better be.

use super::estate::Place;
use super::folk::Firm;
use super::live::*;
use super::mind::Goal;
use super::person::{Id, *};
use super::recall::{About, Haunt};
use super::society::Society;
use super::space;
use super::stage::*;
use super::talk::Topic;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::arch::{self, Cat, *};
use crate::civ::history::Kind as Size;
use crate::civ::style::*;
use crate::civ::ward::Quarter;
use crate::rng::hash01;
use crate::time::{DAY, HOUR};
use crate::world::block::{self, *};
use crate::world::props::p;
use glam::Vec3;
use std::sync::Arc;

type Cell = (i32, i32, i32);

/// A day of the week on which it never shuts.
pub const NEVER: u8 = 7;
pub fn never() -> u8 {
    NEVER
}

/// When a place opens its doors and when it shuts them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hours {
    /// the end may pass midnight; nought to twenty-four is never shut
    pub open: (f32, f32),
    /// shut in the middle of the day, from and until
    pub noon: (f32, f32),
    /// the day of the week on which it does not open at all
    pub rest: u8,
}

/// When somebody is wanted at work, where that is not simply as their trade usually has it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rota {
    pub from: f32,
    pub to: f32,
    pub noon: (f32, f32),
    pub off: u8,
}

/// The day a people keeps for resting.
pub fn rest_day(culture: u8) -> u8 {
    if culture == OSSU { 4 } else { 6 }
}

/// Places where there is always somebody up, or nothing to lock.
pub fn sleepless(a: u16) -> bool {
    matches!(
        arch::kin(a),
        HOSPITAL | CLINIC | WATCH_HOUSE | FIRE_STATION | STATION | GATEHOUSE | WATCHTOWER | PRISON | BARRACKS | LIGHTHOUSE | HOTEL | PARK | GRAVEYARD | WELLHOUSE | MONUMENT | PLAYGROUND | TRAM_STOP
            | FIELD | ORCHARD | PASTURE | CAMP | SHRINE | TOILETS | ARCH | BANDSTAND | WHARF | RUIN | QUARRY | CHAPEL | CATHEDRAL | TEMPLE | PAGODA | MONASTERY | APIARY
    ) || matches!(ARCHES[a as usize].cat, Cat::Mega | Cat::Husk)
}
/// Where people go in the evening.
pub fn merry(a: u16) -> bool {
    matches!(arch::kin(a), TAVERN | INN | CLUB | CASINO | THEATRE | MUSIC_HALL | ARCADE | NOODLES | RESTAURANT | STREETFOOD | TEAHOUSE | BATHHOUSE)
}

/// A part of town where people want to sleep.
fn quiet(q: Option<Quarter>) -> bool {
    matches!(q, Some(Quarter::Homes | Quarter::Edge | Quarter::Villas | Quarter::Faith | Quarter::College | Quarter::Garrison))
}
/// When the inns there shut.
const LAST_GLASS: f32 = 22.5;
/// Is it one of those? (A house that lives by the night was never meant for such a street, and does as it always does.)
fn last_glass(a: u16, q: Option<Quarter>) -> bool {
    merry(a) && !matches!(arch::kin(a), CLUB | CASINO) && quiet(q)
}

/// What hours such a trade keeps, when nothing else has a say in it.
fn trade(a: u16) -> (f32, f32) {
    match arch::kin(a) {
        BAKERY => (6.0, 14.5),
        DAIRY | FISHERY => (6.0, 14.0),
        MARKET_HALL => (6.5, 15.5),
        BUTCHER | GROCER => (7.5, 18.0),
        CAFE => (7.0, 18.5),
        TEAHOUSE => (10.0, 21.5),
        RESTAURANT => (11.5, 22.5),
        NOODLES | STREETFOOD => (11.0, 23.0),
        TAVERN | INN => (12.0, 24.0),
        CLUB => (20.0, 28.0),
        CASINO => (18.0, 28.0),
        THEATRE | MUSIC_HALL => (17.0, 23.5),
        ARCADE => (11.0, 23.0),
        GYM | BATHHOUSE => (8.0, 21.5),
        ARENA => (10.0, 19.0),
        MART => (0.0, 24.0),
        LIBRARY | MUSEUM => (9.5, 19.0),
        BANK => (9.5, 15.5),
        TOWN_HALL | COURTHOUSE | POST_OFFICE | GUILDHALL | EMBASSY | PRESS_HOUSE => (8.5, 16.5),
        SCHOOL | ACADEMY | ORPHANAGE => (8.0, 16.0),
        PHARMACY => (8.0, 20.0),
        PAWN => (10.0, 20.0),
        _ if sleepless(a) => (0.0, 24.0),
        _ => match ARCHES[a as usize].cat {
            Cat::Farm => (5.5, 17.0),
            Cat::Craft | Cat::Works => (7.0, 17.5),
            Cat::Civic => (8.0, 17.0),
            _ => (8.5, 18.5),
        },
    }
}

/// The hours of one place: its trade's, as its people keep them, as its quarter will bear, and as many as `hands`
/// pairs of hands can stand behind the counter for.
pub fn hours(a: u16, culture: u8, q: Option<Quarter>, size: Size, hands: usize, seed: u64) -> Hours {
    let (mut from, mut to) = trade(a);
    if (from, to) == (0.0, 24.0) && !(arch::kin(a) == MART && hands < 2) {
        return Hours { open: (0.0, 24.0), noon: (0.0, 0.0), rest: NEVER };
    }
    if arch::kin(a) == MART {
        (from, to) = (13.0, 27.0);
    }
    let cat = ARCHES[a as usize].cat;
    let (late, shop) = (merry(a), matches!(cat, Cat::Shop | Cat::Craft) || matches!(arch::kin(a), CAFE | BATHHOUSE | GYM));
    let early = to < 16.0;
    // ---- each people has its own idea of a day
    let (df, dt) = match culture {
        HEARTH => if late { (0.0, -1.0) } else { (-0.5, -0.5) },
        CROWN => if late { (0.0, 0.5) } else { (0.5, 1.0) },
        METRO => if late { (0.0, 0.5) } else { (0.5, 1.5) },
        KURO => if late { (1.0, 2.0) } else { (1.5, 3.0) },
        // there has been a curfew for so long that nobody remembers what for
        GRAU => if late { (-1.0, -2.0) } else { (0.0, -1.0) },
        YUKI => if late { (0.0, -0.5) } else { (-0.5, -1.0) },
        // when one shift goes down another comes up, thirsty
        DEEP => if arch::kin(a) == TAVERN && hands > 1 { (-6.0, 1.0) } else { (-1.0, 0.0) },
        SALT => if late { (0.0, 1.0) } else { (-1.0, -0.5) },
        OSSU => if late { (0.0, 0.0) } else { (-1.5, 2.5) },
        _ => (0.0, 0.0),
    };
    if !early || late {
        to += dt;
    }
    from += df;
    // ---- and each quarter
    if late {
        to += match q {
            Some(Quarter::Night) => 2.5,
            Some(Quarter::Harbour) => 1.0,
            Some(Quarter::Market | Quarter::Heart | Quarter::Slum | Quarter::Foreign) => 0.5,
            Some(Quarter::Works) => -0.5,
            _ => -1.0,
        } + if matches!(size, Size::Hamlet | Size::Village) { -0.5 } else { 0.0 };
    } else if q == Some(Quarter::Market) {
        from -= 0.5;
    }
    // a village shop shuts when whoever keeps it wants their supper
    let own = (hash01(seed, &[0x40, 1]) * 3.0).floor() * 0.5 - 0.5;
    (from, to) = (from + if early { 0.0 } else { own * 0.5 }, to + own);
    // (where people live the last glass is drawn by half past ten, however late that people goes to bed, and whoever draws it. Whoever
    // wants another goes where the lights are)
    if last_glass(a, q) {
        to = to.min(LAST_GLASS);
    }
    // ---- the heat of the day, and the length of a proper dinner
    let mut noon = (0.0, 0.0);
    if shop && culture == OSSU {
        noon = (12.0, 16.0);
    } else if shop && culture == CROWN && !early && hands < 4 && !matches!(arch::kin(a), CAFE | DEPARTMENT) {
        noon = (12.5, 14.0);
    }
    if noon.1 >= to {
        // (whoever shuts for the afternoon does not open again for the last of it)
        (to, noon) = (noon.0, (0.0, 0.0));
    }
    // ---- one person can only stand so long
    let most = if hands > 1 { 18.0 } else { 10.5 } + (noon.1 - noon.0);
    if to - from > most {
        if late { from = to - most } else { to = from + most }
    }
    let half = |x: f32| (x * 2.0).round() * 0.5;
    let (from, to) = (half(from).max(4.0), half(to).clamp(from + 4.0, 29.0));
    // ---- and one day off in the seven
    let rest = match arch::kin(a) {
        THEATRE | MUSIC_HALL => 0,
        MART => NEVER,
        _ if late || arch::kin(a) == CAFE => if hands > 1 { NEVER } else { (hash01(seed, &[0x40, 2]) * 5.0) as u8 },
        _ if shop && matches!(culture, METRO | KURO) => if hands > 1 { NEVER } else { (hash01(seed, &[0x40, 3]) * 7.0) as u8 },
        _ => rest_day(culture),
    };
    Hours { open: (from, to), noon, rest }
}

/// "7 till 18", "6 till 12 and 16 till 21, not on Restday", "always open".
pub fn board(f: &Firm) -> String {
    let c = |h: f32| {
        let m = ((h.rem_euclid(24.0)) * 60.0).round() as i32 % 1440;
        if m % 60 == 0 { format!("{}", m / 60) } else { format!("{}:{:02}", m / 60, m % 60) }
    };
    if f.open == (0.0, 24.0) {
        return "always open".into();
    }
    let span = |a: f32, b: f32| format!("{} till {}", c(a), c(b));
    let day = if f.rest < NEVER { format!(", not on {}", crate::time::DAYS[f.rest as usize]) } else { String::new() };
    if f.noon.1 > f.noon.0 { format!("{} and {}{day}", span(f.open.0, f.noon.0), span(f.noon.1, f.open.1)) } else { format!("{}{day}", span(f.open.0, f.open.1)) }
}

impl Firm {
    /// Would the door be open at such a time, if everybody is where they ought to be?
    pub fn open_at(&self, t: f64) -> bool {
        let hour = ((t / HOUR) % 24.0) as f32;
        if !self.is_open(hour) {
            return false;
        }
        // (the small hours belong to the evening before)
        let day = (t / DAY).floor() as i64 - (hour < self.open.0 && self.open.0 > 0.0) as i64;
        self.rest >= NEVER || day.rem_euclid(7) != self.rest as i64
    }
    /// Game hours until it next shuts; nothing if it is shut, or never does.
    pub fn left(&self, t: f64) -> Option<f32> {
        if self.open == (0.0, 24.0) || !self.open_at(t) {
            return None;
        }
        let hour = ((t / HOUR) % 24.0) as f32;
        let h = if hour < self.open.0 { hour + 24.0 } else { hour };
        Some(if self.noon.1 > self.noon.0 && h < self.noon.0 { self.noon.0 - h } else { self.open.1 - h })
    }
    /// When it opened its doors this time, if it is open.
    fn since(&self, t: f64) -> Option<f64> {
        let hour = ((t / HOUR) % 24.0) as f32;
        let h = if hour < self.open.0 { hour + 24.0 } else { hour };
        let from = if self.noon.1 > self.noon.0 && h >= self.noon.1 { self.noon.1 } else { self.open.0 };
        self.open_at(t).then(|| t - (h - from) as f64 * HOUR)
    }
}

/// Who stands in front, and has a key.
fn serves_there(r: Role) -> bool {
    !matches!(r, Role::Guard | Role::Captain | Role::Soldier | Role::Dancer | Role::Minstrel | Role::Actor | Role::Porter | Role::Caretaker | Role::Servant | Role::Labourer | Role::None | Role::Child | Role::Gladiator | Role::Courier)
}

/// When one of the staff is wanted: the `k`th of `n` of their sort.
pub fn rota(role: Role, a: u16, h: &Hours, k: usize, n: usize) -> Rota {
    let (from, to) = h.open;
    let all_day = h.open == (0.0, 24.0);
    let mk = |from: f32, to: f32| Rota { from, to, noon: if from < h.noon.0 && to > h.noon.1 { h.noon } else { (0.0, 0.0) }, off: h.rest };
    // three watches, or two, or whoever there is, when it is darkest
    let watch = match (n, k % 3) {
        (1, _) => (15.0, 25.5),
        (2, 0) => (7.0, 17.5),
        (2, _) => (17.0, 27.5),
        (_, 0) => (6.0, 14.5),
        (_, 1) => (14.0, 22.5),
        _ => (22.0, 30.5),
    };
    match role {
        Role::Captain | Role::Judge | Role::Mayor | Role::Ruler => mk(8.0, 17.5),
        Role::Guard | Role::Soldier | Role::Firefighter if all_day || !merry(a) => Rota { from: watch.0, to: watch.1, noon: (0.0, 0.0), off: NEVER },
        Role::Medic | Role::Nurse if all_day && n > 1 => Rota { from: watch.0, to: watch.1, noon: (0.0, 0.0), off: NEVER },
        // the trades that go with the evening
        Role::Dancer | Role::Minstrel | Role::Actor | Role::Dealer | Role::Guard if !all_day => mk((to - 8.0).max(from), to),
        _ if all_day => {
            let (f, t) = role.shift();
            if n > 1 && !matches!(role, Role::Priest | Role::Monk | Role::Farmer | Role::Miner | Role::Mason | Role::Gardener | Role::Herder | Role::Gravedigger | Role::Beekeeper | Role::Sailor | Role::Gladiator) { mk(watch.0, watch.1) } else { Rota { from: f, to: t, noon: (0.0, 0.0), off: rest_day(9) } }
        }
        // the oven is lit long before anybody wants bread
        Role::Baker => mk(from - 1.5, (from + 8.5).min(to + 0.2)),
        _ if to - from - (h.noon.1 - h.noon.0) <= 11.0 => mk(from - 0.4, to + 0.2),
        // two of them: the first opens, the second shuts
        _ if n > 1 && k % 2 == 1 => mk(from - 0.4, (from + 9.2).min(to)),
        _ => mk((to - 9.2).max(from - 0.4), to + 0.2),
    }
}

impl Society {
    /// Who is wanted where and when, for everybody who lives in a place. Seen to every midnight, for people come and
    /// go, and a shop with one pair of hands shuts sooner than one with two.
    pub fn keep_hours(&mut self, ti: u16) {
        let Some(t) = self.land.towns.get(ti as usize).cloned() else { return };
        let folk = self.towns[ti as usize].folk.clone();
        for id in &folk {
            self.p_mut(*id).rota = None;
        }
        for (li, l) in t.lots.iter().enumerate() {
            let key = (ti, li as u16);
            let (a, c) = (l.order.works_as(), l.order.culture);
            if ARCHES[a as usize].cat == Cat::Home || !self.land.stands(key) {
                continue;
            }
            let Some(staff) = self.lots.get(&key).map(|f| f.staff.clone()) else { continue };
            let staff: Vec<(Id, Role)> = staff.into_iter().map(|i| (i, self.p(i).role)).filter(|(i, _)| self.p(*i).alive() && self.p(*i).post.is_some_and(|q| (q.town, q.lot) == key)).collect();
            // (whoever does not sleep is there when nobody else is, and makes nobody else's day any shorter)
            let (tin, staff): (Vec<_>, Vec<_>) = staff.into_iter().partition(|s| self.p(s.0).tireless());
            let front = staff.iter().filter(|s| serves_there(s.1)).count();
            let q = t.ward_at(l.stand.x + l.stand.w / 2, l.stand.z + l.stand.d / 2).map(|w| w.kind);
            let h = hours(a, c, q, t.kind, front.max(1), l.order.seed);
            // and where there is one of those behind the counter there is no call for shutting; but where people live they do not pour all
            // night either
            let sleeps = last_glass(a, q);
            let round = !sleeps && tin.iter().any(|s| serves_there(s.1) && self.able(s.0));
            if let Some(f) = self.lots.get_mut(&key) {
                (f.open, f.noon, f.rest) = if round { ((0.0, 24.0), (0.0, 0.0), NEVER) } else { (h.open, h.noon, h.rest) };
            }
            for (i, _) in tin {
                self.p_mut(i).rota = Some(if sleeps { Rota { from: h.open.0, to: h.open.1, noon: h.noon, off: h.rest } } else { Rota { from: 0.0, to: 24.0, noon: (0.0, 0.0), off: NEVER } });
            }
            // each sort of work divides the day among those who do it
            let kind = |r: Role| if serves_there(r) && !matches!(r, Role::Medic | Role::Nurse | Role::Baker) { Role::Keeper } else if matches!(r, Role::Guard | Role::Soldier) { Role::Guard } else { r };
            let mut had: Vec<(Role, usize)> = vec![];
            for (i, r) in &staff {
                let g = kind(*r);
                let n = staff.iter().filter(|s| kind(s.1) == g).count();
                let k = match had.iter_mut().find(|h| h.0 == g) { Some(h) => { h.1 += 1; h.1 } None => { had.push((g, 0)); 0 } };
                self.p_mut(*i).rota = Some(rota(*r, a, &h, k, n));
            }
        }
    }
    /// The same for every place there is.
    pub fn keep_all_hours(&mut self) {
        for t in 0..self.towns.len() as u16 {
            self.keep_hours(t);
        }
    }

    /// Would somebody who works there turn up at all today: alive, at large, and on their feet?
    pub fn able(&self, id: Id) -> bool {
        let q = self.p(id);
        q.alive() && q.role != Role::Stock && q.droid.as_ref().is_none_or(|d| d.moves() && d.charge > 0.02) && q.follows == 0 && q.plight.as_ref().is_none_or(|p| p.sure < 0.5) && q.body.ill < 0.6 && self.trek_of(id).is_none()
    }
    /// When somebody whom a place cannot open without has next to be there: in the morning, after the dinner hour, and
    /// when the lamps have to be seen to and the key turned.
    pub fn due(&self, id: Id) -> Option<f64> {
        let q = self.p(id);
        let (r, w, t) = (q.rota?, q.post?, self.clock.t);
        if w.town != q.town || r.to - r.from > 23.0 {
            return None;
        }
        let day = (t / DAY).floor();
        let noon = (r.noon.1 > r.noon.0).then_some(r.noon.1);
        (0..2)
            .flat_map(|d| [Some(r.from), noon, (r.to < 24.0).then_some(r.to - 0.75)].into_iter().flatten().map(move |h| (day + d as f64, h)))
            .filter(|(d, _)| !super::mind::day_off(q, (*d as i64).rem_euclid(7) as usize))
            .map(|(d, h)| d * DAY + h as f64 * HOUR)
            .find(|x| *x > t)
            .filter(|x| !(super::nights::spared(q.role) && self.feast_at(q.town, *x).is_some()))
    }
    /// The latest they can leave a place and be at their own door in time. The careless cut it fine.
    fn leave_by(&self, id: Id, there: [f32; 3]) -> Option<f64> {
        let (due, w, q) = (self.due(id)?, self.p(id).post?, self.p(id));
        let slack = if q.has_tag("careless") { 16.0 } else if q.has_tag("diligent") { -8.0 } else { 0.0 };
        Some(due - self.walk_of(id, there, self.entry((w.town, w.lot))) + slack)
    }
    /// Until when they can go on with something at such a place, if they have to be at work after it.
    pub(super) fn by_the_clock(&self, id: Id, there: [f32; 3], arrive: f64, until: f64) -> f64 {
        self.leave_by(id, there).map_or(until, |t| until.min(t.max(arrive + 4.0)))
    }
    /// The last hour of the day belongs to whoever shuts up: wherever they have been, that is where they are wanted now.
    pub(super) fn last_hour(&self, id: Id) -> bool {
        let q = self.p(id);
        let (Some(r), Some(w)) = (q.rota, q.post) else { return false };
        self.able(id) && w.town == q.town && r.to <= 24.0 && r.to - r.from < 23.0 && (r.to - 0.95..r.to - 0.1).contains(&self.clock.hour()) && !super::mind::day_off(q, self.clock.weekday()) && !(super::nights::spared(q.role) && self.feast_at(q.town, self.clock.t).is_some())
    }
    /// Is it time to put everything down and go? (Not with a house on fire, or for somebody who has to be excused.)
    pub(super) fn time_to_go(&self, id: Id) -> bool {
        let q = self.p(id);
        self.leave_by(id, q.at).is_some_and(|t| self.clock.t >= t - 2.0) && self.able(id) || self.last_hour(id) && self.towns[q.town as usize].alarm < 0.3 && [q.need.food, q.need.water, q.need.relief, q.need.sleep].iter().all(|n| *n > 0.13) && q.mood.grief < 0.6
    }
    /// Does it keep open house at such a time? What is so, and not what anybody thinks. A shop whose keeper has been
    /// carried off stays shut, whatever its board says.
    pub fn keeps_open(&self, l: Place, t: f64) -> bool {
        let Some(f) = self.lots.get(&l) else { return true };
        if !f.open_at(t) {
            return false;
        }
        let a = self.arch(l);
        if !super::nights::serves_feasts(a) && ARCHES[a as usize].cat != Cat::Home && self.feast_at(l.0, t).is_some() {
            // (there are those behind some counters whom nobody has told about it)
            return f.staff.iter().any(|i| self.p(*i).tireless() && serves_there(self.p(*i).role) && self.able(*i)) || self.minds_the_till(l);
        }
        // (and where there is somebody in the till, it does not matter who has come in to work)
        sleepless(a) || ARCHES[a as usize].cat == Cat::Home || f.owner == PLAYER || f.staff.iter().any(|i| self.able(*i)) || self.minds_the_till(l)
    }
    /// Is anybody at their place there, who would serve one? (Whoever is in the till serves in the hours of the place. When those are over the
    /// key is turned, the lamps are put out, and there they are.)
    pub fn attended(&self, l: Place) -> bool {
        let Some(f) = self.lots.get(&l) else { return false };
        self.present(l).any(|i| f.staff.contains(&i) && self.errands[i as usize].as_ref().is_some_and(|e| matches!(e.goal, Goal::Work | Goal::Guard))) || f.open_at(self.clock.t) && self.minds_the_till(l)
    }
    /// Anybody in there with their eyes open? (Those who never shut them need no lamp to see by, and the house is locked over their
    /// heads when everybody else has gone to bed.)
    pub fn awake_in(&self, l: Place) -> bool {
        self.present(l).any(|i| !self.p(i).made() && self.errands[i as usize].as_ref().is_some_and(|e| e.goal != Goal::Sleep))
    }
    /// How sure one can be that the people of a house turn the key at night, 0..1: where they live, and how frightened
    /// they are.
    pub fn wary(&self, l: Place) -> f32 {
        let lot = &self.land.towns[l.0 as usize].lots[l.1 as usize];
        let t = &self.land.towns[l.0 as usize];
        let base = match t.ward_at(lot.stand.x + lot.stand.w / 2, lot.stand.z + lot.stand.d / 2).map(|w| w.kind) {
            Some(Quarter::Villas) => 0.97,
            Some(Quarter::Slum) => 0.95,
            Some(Quarter::Harbour | Quarter::Night | Quarter::Works | Quarter::Market | Quarter::Heart) => 0.88,
            Some(Quarter::Foreign | Quarter::College | Quarter::Faith) => 0.80,
            Some(Quarter::Homes) => 0.72,
            Some(Quarter::Garrison) => 0.60,
            Some(Quarter::Edge) => 0.45,
            None => if t.kind == Size::Hamlet { 0.18 } else { 0.32 },
        } + match lot.order.culture { KURO => 0.25, METRO => 0.12, HEARTH => -0.12, YUKI => -0.15, SALT => -0.08, _ => 0.0 };
        // whoever has the house, and what they have been through
        let who = self.lots.get(&l).map_or(0, |f| f.owner);
        let q = self.p(who);
        let hurt = q.memory.iter().any(|m| m.to == who && matches!(m.act, Deed::Stole | Deed::Robbed | Deed::Trespass)) as u8 as f32;
        let soul = if q.alive() { q.mood.fear * 0.35 + (0.7 - q.need.safety).max(0.0) * 0.5 + hurt * 0.4 + 0.12 * q.has_tag("anxious") as u8 as f32 - 0.18 * q.has_tag("careless") as u8 as f32 } else { 0.0 };
        (base + soul + self.towns[l.0 as usize].alarm * 0.4).clamp(0.03, 1.0)
    }
    /// Is the key turned in the door just now?
    pub fn barred(&self, l: Place) -> bool {
        let a = self.drawn(l);
        if sleepless(a) || super::sense::public(a) {
            return false;
        }
        let hour = self.clock.hour();
        if ARCHES[a as usize].cat == Cat::Home {
            let night = !(6.0..21.5).contains(&hour);
            // the evening and the morning after are one night
            let day = ((self.clock.t - 9.0 * HOUR) / DAY).floor() as i64;
            let will = hash01(self.seed ^ 0xBA2, &[l.0 as i64, l.1 as i64, day]) < self.wary(l);
            return if self.awake_in(l) { night && will && self.wary(l) > 0.8 } else { will };
        }
        if self.attended(l) {
            return false;
        }
        let Some(f) = self.lots.get(&l) else { return false };
        // the keeper has only stepped out; and somebody may simply have forgotten
        let out = self.keeps_open(l, self.clock.t) && f.since(self.clock.t).is_some_and(|t| f.tended > t - 1.5 * HOUR);
        !out && !self.ajar.contains(&l)
    }
    /// Somebody has left off work for now. Are they the last, and is it time? Then that was the key. Says whether the
    /// place is shut.
    pub fn leave_off(&mut self, id: Id, l: Place) -> bool {
        let now = self.clock.t;
        if let Some(f) = self.lots.get_mut(&l) {
            f.tended = now;
        }
        if self.keeps_open(l, now + 0.1 * HOUR) || sleepless(self.drawn(l)) || self.present(l).any(|i| i != id && self.lots.get(&l).is_some_and(|f| f.staff.contains(&i)) && self.errands[i as usize].as_ref().is_some_and(|e| e.goal == Goal::Work)) {
            return false;
        }
        let q = self.p(id);
        let slip = 0.008 + 0.05 * q.has_tag("careless") as u8 as f32 + 0.02 * q.has_tag("daydreamer") as u8 as f32 + 0.25 * q.body.drunk + 0.04 * (0.3 - q.need.sleep).max(0.0);
        if self.rng.chance(slip) {
            self.ajar.insert(l);
        } else {
            self.ajar.remove(&l);
        }
        true
    }
    /// One of the watch, going round in the dark, has put a hand to a door that ought not to have opened. They pull it
    /// to and see to it that it is locked, and whoever forgot it hears of it.
    pub fn found_ajar(&mut self, guard: Id, l: Place) {
        if !self.ajar.remove(&l) {
            return;
        }
        let who = self.lots.get(&l).map_or(0, |f| f.owner);
        if who > PLAYER && self.p(who).alive() {
            let now = self.clock.t;
            let name = self.p(guard).given.clone();
            let q = self.p_mut(who);
            q.mood.shame = (q.mood.shame + 0.25).min(1.0);
            let t = q.tie_mut(guard, now);
            (t.trust, t.like) = ((t.trust + 0.06).min(1.0), (t.like + 0.04).min(1.0));
            q.note(now, format!("I left the door unlocked, and {name} of the watch found it so."), 0.4, vec![guard]);
        }
    }

    /// They stood in front of it and read the board. Now they know.
    pub fn read_board(&mut self, id: Id, l: Place) {
        let Some(f) = self.lots.get(&l) else { return };
        let (mut open, mut shut) = (0u32, 0u32);
        for h in 0..24 {
            if f.is_open(h as f32 + 0.5) { open |= 1 << h } else { shut |= 1 << h }
        }
        let h = Haunt::new(About::Place, Some(l), self.entry(l), self.clock.t);
        let h = self.p_mut(id).impress(h, 0.5);
        (h.open, h.shut) = (open, shut);
    }

    /// Those who are in a place and have no business being there once it has shut: guests, and nobody who works or
    /// sleeps under that roof.
    fn guests(&self, l: Place) -> impl Fn(Id) -> bool + '_ {
        move |i| self.lots.get(&l).is_none_or(|f| !f.staff.contains(&i) && f.owner != i) && self.p(i).home.is_none_or(|h| (h.town, h.lot) != l)
    }
}

// ------------------------------------------------------------- where it can be seen

impl Stage {
    /// Every door that leads from the inside of a building to the outside, the front one first: lower halves.
    pub fn doors_of(&mut self, l: Place) -> Arc<Vec<Cell>> {
        if let Some(v) = self.fronts.get(&l) {
            return v.clone();
        }
        let s = self.soc.land.raise(l.0, l.1);
        let (c, stand) = (&s.plan.c, s.stand);
        let e = Vec3::from(self.soc.entry(l));
        let room = |x: i32, y: i32, z: i32| c.rooms.iter().any(|r| x >= r.x0 && x <= r.x1 && z >= r.z0 && z <= r.z1 && (r.y - y).abs() <= 1);
        let mut v: Vec<(f32, Cell)> = vec![];
        for z in 0..c.d {
            for x in 0..c.w {
                for y in 0..7.min(c.h) {
                    let s = c.get(x, y, z);
                    if fast()[id(s) as usize].kind != block::Kind::Door || meta(s) & 8 != 0 {
                        continue;
                    }
                    let d = DIR[(meta(s) & 3) as usize];
                    let sides = [(x + d.0, z + d.1), (x - d.0, z - d.1)].map(|(a, b)| room(a, y, b));
                    let (wx, wz) = stand.cell(x, z);
                    let at = (wx, stand.y + y, wz);
                    let far = Vec3::new(wx as f32 + 0.5, at.1 as f32, wz as f32 + 0.5).distance(e);
                    if sides[0] != sides[1] || far < 1.8 {
                        v.push((far, at));
                    }
                }
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let v = Arc::new(v.into_iter().map(|d| d.1).collect::<Vec<_>>());
        self.fronts.insert(l, v.clone());
        v
    }
    /// The front door, if there is one that shuts.
    pub fn front_door(&mut self, l: Place) -> Option<Cell> {
        let v = self.doors_of(l);
        v.iter().copied().find(|c| self.store.get(c.0, c.1, c.2).is_some_and(|s| fast()[id(s) as usize].kind == block::Kind::Door))
    }
    /// Turn the key in all of them. True if that changed anything.
    pub fn bolt(&mut self, l: Place, shut: bool) -> bool {
        let mut did = false;
        for d in self.doors_of(l).iter() {
            if shut && self.store.get(d.0, d.1, d.2).is_some_and(|s| meta(s) & 4 != 0) {
                self.swing(*d, false);
            }
            did |= space::latch(&self.store, d.0, d.1, d.2, shut);
        }
        did
    }
    /// The board that hangs by the door of a shop: this side out, or the other.
    pub fn board_of(&self, l: Place) -> Option<crate::world::props::Prop> {
        let e = Vec3::from(self.soc.entry(l));
        let ours = |q: &crate::world::props::Prop| q.kind == p::DOOR_BOARD && self.soc.land.lot_at(q.pos[0].floor() as i32, q.pos[2].floor() as i32) == Some(l);
        // (the door may be on the far side of a yard, and up a few steps)
        [(1.2, 4.0), (1.2, 22.0), (4.2, 22.0)].iter().find_map(|(up, r)| self.find_prop(e + Vec3::Y * *up, *r, ours))
    }
    /// Turn it. Where it hangs, if there is one.
    pub fn turn_board(&mut self, l: Place, open: bool) -> Option<Vec3> {
        let q = self.board_of(l)?;
        self.lamp(&q, if open { 1.0 } else { 0.0 });
        Some(q.pos.into())
    }

    /// The hour comes when shops are shut and houses bolted, whether or not anyone is there to see the key turned. Where
    /// somebody is about to do it with their own hand, it is left to them.
    pub(super) fn mind_doors(&mut self) {
        let c = self.you.pos;
        let Some(t) = self.soc.land.town_at(c.x as i32, c.z as i32).cloned() else { return };
        for (li, l) in t.lots.iter().enumerate() {
            let e = Vec3::new(l.entry[0] as f32 + 0.5, l.entry[1] as f32, l.entry[2] as f32 + 0.5);
            let key = (t.place, li as u16);
            if (e.x - c.x).hypot(e.z - c.z) > 80.0 || super::sense::public(l.order.works_as()) || !self.soc.land.stands(key) || !self.store.loaded(l.entry[0], l.entry[2]) {
                continue;
            }
            if self.live.iter().flatten().any(|a| a.plan.iter().take(9).any(|s| matches!(s, Step::Key { lot, .. } if *lot == key))) {
                continue;
            }
            let shut = self.soc.barred(key);
            let Some(d) = self.front_door(key) else { continue };
            // nobody has a door locked in their face
            if shut && self.near(Vec3::new(d.0 as f32 + 0.5, d.1 as f32, d.2 as f32 + 0.5), 2.4).any(|s| !s.kept) {
                continue;
            }
            let Some(s) = self.store.get(d.0, d.1, d.2) else { continue };
            if (meta(s) & 16 != 0) != shut {
                self.bolt(key, shut);
            }
            if l.arch().cat != Cat::Home {
                let open = !shut && self.soc.keeps_open(key, self.soc.clock.t);
                self.turn_board(key, open);
            }
        }
    }

    /// What whoever keeps a place does once they have finished for the day, put in front of whatever they do next.
    pub(super) fn close_up(&mut self, a: &mut Live, l: Place) {
        if !self.soc.leave_off(a.id, l) {
            return;
        }
        let e = Vec3::from(self.soc.entry(l));
        let me = a.pos;
        if self.soc.land.lot_at(me.x as i32, me.z as i32) != Some(l) && (me - e).length() > 6.0 {
            return;
        }
        let Some(d) = self.front_door(l) else {
            // a stall, an open hall: there is nothing to lock
            a.plan.push_front(Step::Lamps { lot: l, on: false });
            a.plan.push_front(Step::Usher { lot: l });
            return;
        };
        let door = Vec3::new(d.0 as f32 + 0.5, d.1 as f32, d.2 as f32 + 0.5);
        let lives = self.soc.p(a.id).home.is_some_and(|h| (h.town, h.lot) == l);
        let forgot = self.soc.ajar.contains(&l);
        let mut s = vec![Step::Usher { lot: l }, Step::Lamps { lot: l, on: false }];
        if lives {
            // up the stairs, that is all the way home there is
            s.extend([Step::Go { to: door, ok: 1.4, pace: Pace::Walk }, Step::Sign { lot: l, open: false }, Step::Key { lot: l, shut: !forgot }]);
        } else {
            s.extend([Step::Go { to: e, ok: 0.6, pace: Pace::Walk }, Step::Sign { lot: l, open: false }]);
            if !forgot {
                s.extend([Step::Key { lot: l, shut: true }, Step::Rattle { cell: d, lot: l }]);
            }
        }
        for q in s.into_iter().rev() {
            a.plan.push_front(q);
        }
        a.t = 0.0;
    }

    /// And in the morning the other way about. Nothing, if somebody else has done it already.
    pub(super) fn open_up(&mut self, a: &Live, l: Place) -> Vec<Step> {
        if !self.soc.barred(l) || !self.soc.lots.get(&l).is_some_and(|f| f.staff.contains(&a.id) || f.owner == a.id) {
            return vec![];
        }
        let e = Vec3::from(self.soc.entry(l));
        let inside = self.soc.land.lot_at(a.pos.x as i32, a.pos.z as i32) == Some(l);
        let mut v = vec![];
        if let Some(d) = self.front_door(l) {
            let door = Vec3::new(d.0 as f32 + 0.5, d.1 as f32, d.2 as f32 + 0.5);
            v.push(if inside { Step::Go { to: door, ok: 1.4, pace: Pace::Walk } } else { Step::Go { to: e, ok: 0.9, pace: Pace::Walk } });
            v.push(Step::Key { lot: l, shut: false });
            v.push(Step::Sign { lot: l, open: true });
        }
        v.push(Step::Lamps { lot: l, on: true });
        v
    }

    /// Whoever is behind a counter knows what time it is. In the last quarter of an hour they say so.
    pub(super) fn last_orders(&mut self, a: &mut Live) {
        if self.time < a.clock_t {
            return;
        }
        a.clock_t = self.time + a.rng.range(3.0, 5.0);
        let Some(l) = self.soc.errands[a.id as usize].as_ref().filter(|e| e.goal == Goal::Work).and_then(|e| e.lot) else { return };
        let now = self.soc.clock.t;
        let Some(f) = self.soc.lots.get(&l) else { return };
        if f.open == (0.0, 24.0) || !f.open_at(now - 0.3 * HOUR) || f.left(now).is_some_and(|h| h > 0.25) || a.say.is_some() {
            return;
        }
        let Some((who, at)) = self.lingerer(l, a, true) else { return };
        if (at - a.pos).length() < 11.0 {
            self.turn(a, yaw_of(at - a.pos), 0.3);
            self.see_out(a, l, who, 0);
        }
    }
    /// Is there a roof over a spot?
    pub fn roofed(&self, at: Vec3) -> bool {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        self.store.col(x >> 5, z >> 5).is_some_and(|c| c.read().top[((z & 31) << 5 | (x & 31)) as usize] as f32 > at.y + 1.9)
    }
    /// The nearest guest still in a place. With `fresh`, somebody who has not been told yet.
    fn lingerer(&self, l: Place, a: &Live, fresh: bool) -> Option<(Id, Vec3)> {
        let guest = self.soc.guests(l);
        let told = |i: Id| self.ushered.get(&i).is_some_and(|t| self.time - t < 90.0);
        self.near(a.pos, 26.0)
            .filter(|s| s.id != a.id && !s.head && matches!(s.kind, Being::Person | Being::You) && !s.down)
            .filter(|s| self.soc.land.lot_at(s.pos.x.floor() as i32, s.pos.z.floor() as i32) == Some(l) && self.roofed(s.pos))
            .filter(|s| guest(s.id) && !(fresh && told(s.id)) && !matches!(s.stance, Stance::Lie | Stance::Side))
            .min_by(|x, y| (x.pos - a.pos).length().total_cmp(&(y.pos - a.pos).length()))
            .map(|s| (s.id, s.pos))
    }
    /// Tell somebody that it is time. How it is put depends on how often it has been.
    fn see_out(&mut self, a: &mut Live, l: Place, who: Id, times: u8) {
        self.ushered.insert(who, self.time);
        let t = Topic::Shutting(times);
        self.utter(a, who, &t);
        a.act = if times > 1 { Act::Point } else { Act::Gesture };
        a.focus = Focus { at: a.eye(), who, pull: 1.2, until: self.time + 2.5 };
        if who != PLAYER {
            self.mail.push((who, Msg::Out { lot: l, now: times > 0 }));
        }
    }
    /// See them out, one after the other. True when there is nobody left who will be told.
    pub(super) fn usher(&mut self, a: &mut Live, l: Place, dt: f32) -> (Vec3, bool) {
        if a.t > 75.0 {
            return (Vec3::ZERO, true);
        }
        a.sub -= dt;
        let Some((who, at)) = self.lingerer(l, a, false) else {
            self.asked.retain(|k, _| k.0 != a.id);
            return (Vec3::ZERO, true);
        };
        let d = at - a.pos;
        if a.sub > 0.0 && d.length() < 6.0 {
            self.turn(a, yaw_of(d), dt);
            return (Vec3::ZERO, false);
        }
        a.act = Act::None;
        if d.length() > 2.6 {
            return match self.go(a, at, 2.2, Pace::Walk, dt) {
                Reach::Going(v) => (v, false),
                Reach::There => (Vec3::ZERO, false),
                Reach::Cannot => (Vec3::ZERO, true),
            };
        }
        a.halt();
        // three times is as often as anybody says it
        let times = self.asked.entry((a.id, who)).or_insert(0);
        *times += 1;
        let n = *times;
        if n > 3 {
            self.asked.remove(&(a.id, who));
            a.feel("anger", 0.5);
            let seen = vec![a.id];
            let p = a.pos.into();
            self.soc.wrong(Deed::Trespass, who, a.id, -0.35, p, &seen);
            return (Vec3::ZERO, true);
        }
        self.see_out(a, l, who, n);
        if n > 1 {
            a.feel("anger", 0.2);
        }
        a.sub = 6.5;
        (Vec3::ZERO, false)
    }
    /// They have been asked to go.
    pub(super) fn asked_out(&mut self, a: &mut Live, l: Place, at_once: bool) {
        let now = self.soc.clock.t;
        let Some(e) = &mut self.soc.errands[a.id as usize] else { return };
        if e.lot != Some(l) || matches!(e.goal, Goal::Work | Goal::Sleep) {
            return;
        }
        e.until = e.until.min(now + if at_once { 0.0 } else { a.rng.range(2.0, 7.0) as f64 });
        a.arrived = true;
        if at_once {
            a.chat = None;
            while a.plan.front().is_some_and(|s| !matches!(s, Step::Stay(_))) {
                a.plan.pop_front();
            }
        }
        self.soc.read_board(a.id, l);
    }

    /// Put a hand to a door to see whether it is locked. Whoever has just locked it is satisfied; the watch may not be.
    pub(super) fn try_door(&mut self, a: &mut Live, cell: Cell, l: Place, dt: f32) -> bool {
        let at = Vec3::new(cell.0 as f32 + 0.5, cell.1 as f32 + 1.0, cell.2 as f32 + 0.5);
        self.turn(a, yaw_of(at - a.pos), dt);
        if a.t - dt <= 0.0 {
            (a.act, a.tgt) = (Act::Open, Some(at));
            self.events.push(Event::Sound { name: "door_rattle", at, loud: 0.45 });
        }
        if a.t < 1.3 {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        let locked = self.store.get(cell.0, cell.1, cell.2).is_none_or(|s| meta(s) & 16 != 0);
        if self.soc.p(a.id).role.law() && !locked && (self.soc.ajar.contains(&l) || self.soc.barred(l)) {
            let who = self.near(at, 9.0).find(|s| s.id != a.id && !s.head && matches!(s.kind, Being::Person | Being::You) && self.soc.land.lot_at(s.pos.x as i32, s.pos.z as i32) == Some(l)).map(|s| s.id);
            self.utter_at(a, who.unwrap_or(0), &if who.is_some() { Topic::WhoIsThere } else { Topic::Ajar }, 0.7);
            self.soc.found_ajar(a.id, l);
            match who {
                // in they go, to see
                Some(w) => {
                    let owner = self.soc.lots.get(&l).map_or(0, |f| f.owner);
                    self.soc.wrong(Deed::Trespass, w, owner, -0.4, at.into(), &[a.id]);
                    a.plan.insert(1.min(a.plan.len()), Step::Near { who: w, gap: 1.8, pace: Pace::Brisk });
                }
                None => {
                    self.bolt(l, true);
                    self.turn_board(l, false);
                    self.events.push(Event::Sound { name: "click", at, loud: 0.5 });
                }
            }
        }
        true
    }
    /// A door on the way round that nobody has tried tonight.
    pub(super) fn next_door(&mut self, a: &mut Live) -> bool {
        let hour = self.soc.clock.hour();
        if (6.5..20.5).contains(&hour) || !self.soc.p(a.id).role.law() {
            return false;
        }
        let me = a.pos;
        let Some(t) = self.soc.land.town_at(me.x as i32, me.z as i32).cloned() else { return false };
        a.tried_doors.retain(|d| self.time - d.1 < 400.0);
        let mut v: Vec<(f32, Place)> = t
            .lots
            .iter()
            .enumerate()
            .map(|(i, l)| ((l.entry[0] as f32 - me.x).hypot(l.entry[2] as f32 - me.z), (t.place, i as u16), l.order.works_as()))
            .filter(|(d, l, k)| *d < 38.0 && matches!(ARCHES[*k as usize].cat, Cat::Shop | Cat::Craft | Cat::Table | Cat::Civic) && !super::sense::public(*k) && !a.tried_doors.iter().any(|q| q.0 == *l))
            .map(|(d, l, _)| (d, l))
            .collect();
        v.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (_, l) in v.into_iter().take(3) {
            a.tried_doors.push((l, self.time));
            if !self.soc.land.stands(l) || self.soc.attended(l) {
                continue;
            }
            let Some(d) = self.front_door(l) else { continue };
            let to = Vec3::from(self.soc.entry(l));
            a.plan.push_front(Step::Rattle { cell: d, lot: l });
            a.plan.push_front(Step::Go { to, ok: 0.8, pace: Pace::Walk });
            a.t = 0.0;
            return true;
        }
        false
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::society::tests::world;
    use super::*;

    fn shop(s: &Society, k: u16, ok: impl Fn(&Firm) -> bool) -> Option<Place> {
        let mut v: Vec<Place> = s.lots.iter().filter(|(l, f)| s.arch(**l) == k && f.owner > PLAYER && ok(f)).map(|x| *x.0).collect();
        v.sort();
        v.first().copied()
    }

    /// Bakers are early, taverns are late, a surgeon is never shut, and each people has its own idea of a day.
    #[test]
    fn everybody_keeps_hours() {
        let h = |a, c, q, n| hours(a, c, Some(q), Size::Capital, n, 7);
        use Quarter::*;
        assert!(h(BAKERY, HEARTH, Homes, 1).open.0 < h(TAILOR, HEARTH, Homes, 1).open.0);
        assert!(h(TAVERN, HEARTH, Homes, 2).open.1 < 24.0 && h(TAVERN, SALT, Night, 2).open.1 > 26.0);
        assert!(h(TAVERN, GRAU, Night, 2).open.1 < h(TAVERN, KURO, Night, 2).open.1 - 2.0);
        // where people live nobody pours anything after half past ten, and where the lights are the evening has hardly begun
        for c in 0..9 {
            for seed in 0..40 {
                for a in [TAVERN, INN, NOODLES, STREETFOOD, RESTAURANT, THEATRE, MUSIC_HALL, ARCADE] {
                    for q in [Homes, Villas, Edge, College, Faith, Garrison] {
                        let v = hours(a, c, Some(q), Size::Capital, 2, seed);
                        assert!(v.open.1 <= LAST_GLASS, "{} of {c} in {q:?}: {v:?}", ARCHES[a as usize].name);
                    }
                }
                let v = hours(TAVERN, c, Some(Night), Size::Capital, 2, seed);
                assert!(v.open.1 >= LAST_GLASS + 1.0, "a tavern of {c} where the lights are: {v:?}");
            }
        }
        for a in [HOSPITAL, CLINIC, WATCH_HOUSE] {
            assert_eq!(h(a, GRAU, Homes, 1), Hours { open: (0.0, 24.0), noon: (0.0, 0.0), rest: NEVER });
        }
        assert!(h(TAILOR, OSSU, Market, 1).noon == (12.0, 16.0) && h(TAILOR, OSSU, Market, 1).rest == 4);
        for a in (0..arch::PLAIN as u16).filter(|a| ARCHES[*a as usize].cat != Cat::Home) {
            for c in 0..9 {
                for n in [1, 2, 5] {
                    for q in [Night, Homes, Harbour] {
                        let v = h(a, c, q, n);
                        let long = v.open.1 - v.open.0 - (v.noon.1 - v.noon.0);
                        assert!(v.open == (0.0, 24.0) || (3.0..=18.6).contains(&long) && v.open.0 >= 4.0 && v.open.1 <= 29.0, "{} {c} {n}: {v:?}", ARCHES[a as usize].name);
                        assert!(n > 1 || v.open == (0.0, 24.0) || long <= 11.1, "nobody stands behind a counter for {long} hours: {} {c}", ARCHES[a as usize].name);
                        // and somebody has the key when it opens, and when it shuts
                        if v.open != (0.0, 24.0) {
                            let r: Vec<Rota> = (0..n).map(|k| rota(Role::Keeper, a, &v, k, n)).collect();
                            assert!(r.iter().any(|r| r.from <= v.open.0) && r.iter().any(|r| r.to >= v.open.1), "{} {c} {n}: {v:?} {r:?}", ARCHES[a as usize].name);
                        }
                    }
                }
            }
        }
        // the watch is awake when nobody else is
        let v = h(WATCH_HOUSE, METRO, Homes, 4);
        for hour in 0..24 {
            let up = (0..4).map(|k| rota(Role::Guard, WATCH_HOUSE, &v, k, 4)).any(|r| { let q = if hour as f32 + 24.0 < r.to { hour as f32 + 24.0 } else { hour as f32 }; q >= r.from && q < r.to });
            assert!(up, "nobody watches at {hour}");
        }
    }

    #[test]
    fn what_is_on_the_board() {
        let f = |open, noon, rest| Firm { open, noon, rest, ..Default::default() };
        assert_eq!(board(&f((7.0, 18.5), (0.0, 0.0), NEVER)), "7 till 18:30");
        assert_eq!(board(&f((6.5, 21.0), (12.0, 16.0), 4)), "6:30 till 12 and 16 till 21, not on Forgeday");
        let g = f((20.0, 28.0), (0.0, 0.0), 1);
        assert_eq!(board(&g), "20 till 4, not on Ashday");
        // the small hours belong to the evening before: Ashday's morning is still Moonday's night
        let at = |day: f64, h: f64| day * DAY + h * HOUR;
        assert!(g.open_at(at(0.0, 21.0)) && g.open_at(at(1.0, 2.0)) && !g.open_at(at(1.0, 21.0)) && !g.open_at(at(2.0, 2.0)) && !g.open_at(at(0.0, 5.0)));
        assert!(g.left(at(1.0, 2.0)).is_some_and(|h| (h - 2.0).abs() < 0.01));
    }

    /// A day in every shop in the world: it is open when its board says so, somebody is in it for most of that time, and at
    /// three in the morning it is locked.
    #[test]
    fn a_day_behind_the_counter() {
        let mut s = world(5);
        let shops: Vec<Place> = { let mut v: Vec<Place> = s.lots.iter().filter(|(l, f)| ARCHES[s.arch(**l) as usize].cat == Cat::Shop && !sleepless(s.arch(**l)) && !f.staff.is_empty() && f.open != (0.0, 24.0)).map(|x| *x.0).collect(); v.sort(); v };
        assert!(shops.len() > 150, "{} shops", shops.len());
        let from = s.clock.t;
        let (mut open, mut manned, mut dark, mut barred) = (0, 0, 0, 0);
        for h in 0..24 {
            s.advance(from + h as f64 * HOUR);
            for l in &shops {
                let f = &s.lots[l];
                // (a while after they opened: the first customer finds them putting their apron on)
                if s.keeps_open(*l, s.clock.t) && s.keeps_open(*l, s.clock.t - HOUR) && f.left(s.clock.t).is_some_and(|h| h > 0.5) {
                    open += 1;
                    manned += (s.attended(*l) || !s.barred(*l)) as i32;
                }
                if (2.0..4.0).contains(&s.clock.hour()) && f.open.1 < 26.0 {
                    dark += 1;
                    barred += s.barred(*l) as i32;
                }
            }
        }
        eprintln!("{} shops: attended {manned} of {open} open hours, locked {barred} of {dark} at three in the morning, {} forgotten", shops.len(), s.ajar.len());
        assert!(manned * 100 > open * 70, "{manned} of {open}");
        assert!(barred * 100 > dark * 94, "{barred} of {dark}");
        assert!(barred < dark || s.ajar.is_empty(), "and now and then one is forgotten");
    }

    /// Whoever keeps it is carried off. Nobody opens.
    #[test]
    fn no_keeper_no_shop() {
        let mut s = world(5);
        let l = shop(&s, TAILOR, |f| f.staff.len() == 1).expect("a tailor");
        let day = (0..7).map(|d| (s.clock.t / DAY).floor() * DAY + d as f64 * DAY + 11.0 * HOUR).find(|t| s.keeps_open(l, *t)).expect("open on some day");
        let who = s.lots[&l].staff[0];
        s.p_mut(who).follows = PLAYER;
        assert!(!s.keeps_open(l, day));
        s.p_mut(who).follows = 0;
        assert!(s.keeps_open(l, day));
    }

    /// In the slums everybody locks; in a hamlet hardly anybody does, until they have been robbed.
    #[test]
    fn who_turns_the_key() {
        let mut s = world(5);
        let mean = |s: &Society, ok: &dyn Fn(Option<Quarter>, Size) -> bool| {
            let v: Vec<f32> = s.land.towns.iter().flat_map(|t| t.lots.iter().enumerate().filter(|(_, l)| l.arch().cat == Cat::Home && ok(t.ward_at(l.stand.x + l.stand.w / 2, l.stand.z + l.stand.d / 2).map(|w| w.kind), t.kind)).map(|(i, _)| s.wary((t.place, i as u16))).collect::<Vec<_>>()).collect();
            (v.iter().sum::<f32>() / v.len().max(1) as f32, v.len())
        };
        let (slum, n) = mean(&s, &|q, _| q == Some(Quarter::Slum));
        let (hamlet, m) = mean(&s, &|_, k| k == Size::Hamlet);
        assert!(n > 10 && m > 10 && slum > 0.75 && hamlet < 0.4, "{slum} of {n}, {hamlet} of {m}");
        let l = s.land.towns.iter().find(|t| t.kind == Size::Hamlet).and_then(|t| t.lots.iter().position(|l| l.arch().cat == Cat::Home).map(|i| (t.place, i as u16))).expect("a house in a hamlet");
        if let Some(who) = s.lots.get(&l).map(|f| f.owner).filter(|o| *o > 1) {
            let was = s.wary(l);
            let now = s.clock.t;
            s.p_mut(who).remember(Memory { when: now, act: Deed::Stole, by: 0, to: who, place: l.0, feel: -0.5, sure: 1.0, from: 0, note: String::new() });
            assert!(s.wary(l) > was + 0.3, "once is enough: {was} then {}", s.wary(l));
        }
    }

    /// Ground round a spot, as the terrain would lay it out.
    pub(crate) fn lay(st: &Stage, at: [f32; 3], r: i32) {
        let g = crate::world::gen::Generator { map: st.soc.land.map.clone(), over: Some(st.soc.land.clone()) };
        let (cx, cz) = ((at[0] as i32) >> 5, (at[2] as i32) >> 5);
        for z in -r..=r {
            for x in -r..=r {
                if !st.store.loaded((cx + x) * 32, (cz + z) * 32) {
                    st.store.insert(g.column(cx + x, cz + z));
                }
            }
        }
    }

    /// When a place has shut nobody goes on sitting in it in the dark, whether anybody is looking or not: in no town, at no hour of the
    /// evening, not for having come late, been asked to come or promised to be there. (Before anybody saw to that there were more
    /// guests in the locked inns at eleven than in the open ones.)
    #[test]
    fn nobody_is_locked_in() {
        let mut s = world(5);
        let day = (s.clock.t / DAY).floor() + 1.0;
        for hour in [19.0, 21.0, 23.0, 25.0, 27.0] {
            s.advance(day * DAY + hour * HOUR);
            let now = s.clock.t;
            let (mut open, mut shut, mut out, mut late) = (0, 0, 0, vec![]);
            for (l, f) in s.lots.iter().filter(|(l, f)| ARCHES[s.arch(**l) as usize].cat != Cat::Home && !super::super::sense::public(s.arch(**l)) && arch::kin(s.arch(**l)) != BANDSTAND && !matches!(f.open, (0.0, 24.0) | (0.0, 0.0))) {
                let theirs = |i: &Id| f.staff.contains(i) || s.p(*i).home.is_some_and(|h| (h.town, h.lot) == *l);
                // (whoever has come to a locked door and is turning round again is not inside)
                let guests = s.present(*l).filter(|i| !theirs(i) && s.errands[*i as usize].as_ref().is_some_and(|e| s.keeps_open(*l, now) || f.open_at(e.arrive) || e.until - e.arrive > 0.1 * HOUR)).filter(|i| s.errands[*i as usize].as_ref().is_some_and(|e| matches!(e.goal, Goal::Eat | Goal::Drink | Goal::Drinkup | Goal::Fun | Goal::Shop | Goal::Read | Goal::Wash | Goal::Chat | Goal::Court | Goal::Play)));
                if s.keeps_open(*l, now) {
                    (open, out) = (open + 1, out + guests.count());
                } else if !f.open_at(now - 0.35 * HOUR) {
                    shut += 1;
                    late.extend(guests.map(|i| format!("{} in {} ({:?} till {:.1})", s.p(i).name(), f.name, s.errands[i as usize].as_ref().map(|e| e.goal), s.errands[i as usize].as_ref().map_or(0.0, |e| (e.until - now) / HOUR))));
                }
            }
            eprintln!("{:2.0}:00: {open} open, {out} guests; {shut} shut, and {} in them {:?}", hour % 24.0, late.len(), &late[..late.len().min(4)]);
            assert!(shut > 1000 && late.len() * 200 < shut, "{} people sit in the dark: {:?}", late.len(), &late[..late.len().min(12)]);
        }
    }

    /// Somebody who never sleeps pours in an inn where people live. It shuts all the same: there is nobody behind the counter, it is dark, and one
    /// tries the handle in vain. The next evening they are there again.
    #[test]
    fn who_never_sleeps_calls_last_orders_too() {
        use super::super::lamps::Part;
        let mut s = world(5);
        let ward = |s: &Society, l: Place| { let t = &s.land.towns[l.0 as usize]; let q = &t.lots[l.1 as usize].stand; t.ward_at(q.x + q.w / 2, q.z + q.d / 2).map(|w| w.kind) };
        let l = s.lots.iter().filter(|(l, f)| s.land.towns[l.0 as usize].culture == METRO && s.land.stands(**l) && !f.staff.is_empty() && last_glass(s.arch(**l), ward(&s, **l))).map(|x| *x.0).min().expect("an inn where people live");
        let id = super::super::made::tests::one(&mut s, crate::droid::Class::Fembot);
        // (somebody has the papers: whoever is their own keeps the hours that people keep)
        s.assign_android(id, l, Role::Barkeep);
        assert!(s.p(id).tireless() && s.p(id).post.is_some_and(|w| (w.town, w.lot) == l));
        let day = (s.clock.t / DAY).floor() + 1.0;
        let mut worked = 0;
        for d in 0..8 {
            for hour in [18.5, 23.3, 27.0] {
                s.advance((day + d as f64) * DAY + hour * HOUR);
                let there = s.present(l).any(|i| i == id) && s.errands[id as usize].as_ref().is_some_and(|e| e.goal == Goal::Work);
                if hour < 20.0 {
                    worked += (there && s.keeps_open(l, s.clock.t)) as usize;
                    continue;
                }
                assert!(!s.keeps_open(l, s.clock.t) && !there && !s.attended(l), "day {d}, {:.1}: {}", hour % 24.0, s.status(id));
                assert!(s.barred(l) || s.ajar.contains(&l), "the door is open at {:.1}", hour % 24.0);
                assert!(s.burns(Part::House(l.0, l.1)).is_none_or(|b| !b.0), "a light burns at {:.1}", hour % 24.0);
            }
        }
        assert!(worked >= 5, "on {worked} evenings of eight");
    }

    /// The end of a day in one shop, seen from inside it, and the beginning of the next: the last customer is told, and told
    /// again; the lamps go out, the board is turned, the key is turned, the handle is tried, and somebody goes home. In the morning
    /// the other way about.
    #[test]
    fn closing_time() {
        let mut st = Stage::new(world(5), Default::default());
        st.soc.people[1].died = None;
        let near = |s: &Society, l: Place, i: Id| s.p(i).home.is_some_and(|h| h.town == l.0 && h.lot != l.1 && { let (a, b) = (s.entry(l), s.entry((h.town, h.lot))); (a[0] - b[0]).hypot(a[2] - b[2]) < 90.0 });
        let mut v: Vec<Place> = st.soc.lots.iter().filter(|(l, f)| {
            let q = &st.soc;
            ARCHES[q.arch(**l) as usize].cat == Cat::Shop && f.staff.len() == 1 && f.owner == f.staff[0] && near(q, **l, f.staff[0]) && (16.5..19.5).contains(&f.open.1) && f.noon.1 == 0.0 && q.able(f.staff[0]) && !q.p(f.staff[0]).has_tag("careless")
        }).map(|x| *x.0).collect();
        v.sort();
        // a day on which it is open, and the next one too; and half an hour before the end of it somebody is behind the counter. (Three
        // in ten are out for a moment at any time, `a_day_behind_the_counter`, and whoever is out tells nobody to go.)
        let now = st.soc.clock.t;
        let mut ends: Vec<(f64, Place, f64)> = v.iter().flat_map(|l| (0..5).map(|d| (*l, (now / DAY).floor() + d as f64))).filter(|(l, d)| (0..2).all(|k| st.soc.keeps_open(*l, (d + k as f64) * DAY + 15.0 * HOUR))).map(|(l, d)| (d * DAY + (st.soc.lots[&l].open.1 as f64 - 0.5) * HOUR, l, d)).filter(|q| q.0 > now).collect();
        ends.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let (l, day) = ends.iter().find_map(|(t, l, d)| { st.soc.advance(*t); st.soc.attended(*l).then_some((*l, *d)) }).expect("a shop with one pair of hands");
        let (who, open, shut) = { let f = &st.soc.lots[&l]; (f.staff[0], f.open.0, f.open.1) };
        let e = st.soc.entry(l);
        lay(&st, e, 3);
        st.soc.advance(day * DAY + (shut as f64 - 0.5) * HOUR);
        // (it does happen that somebody forgets the key. Not to this one, tonight)
        let p = st.soc.p_mut(who);
        p.tags.retain(|t| *t != "careless" && *t != "daydreamer");
        p.need.sleep = 0.9;
        let door = st.front_door(l).expect("a door");
        assert!(st.board_of(l).is_some(), "a board beside it");
        let locked = |st: &Stage| st.store.get(door.0, door.1, door.2).is_some_and(|s| meta(s) & 16 != 0);
        // ---- the player stands at the counter and has all the time in the world
        let sp = Vec3::from(st.soc.p(who).post.and_then(|q| st.soc.spot(l, q.spot).map(|s| s.at)).expect("a post"));
        st.you.pos = Vec3::new(door.0 as f32 + 0.5, door.1 as f32, door.2 as f32 + 0.5).lerp(sp, 0.6);
        st.you.here = true;
        for _ in 0..40 { st.tick(0.05); }
        if std::env::var("SAY").is_ok() {
            eprintln!("you: {:?} roofed {} lot {:?} shade {:?} door {door:?} post {sp}", st.you.pos, st.roofed(st.you.pos), st.soc.land.lot_at(st.you.pos.x as i32, st.you.pos.z as i32), st.shade(PLAYER).map(|s| (s.pos, s.down, s.kind)));
            eprintln!("{}", st.wicks_in(l));
        }
        let (mut said, mut seen, mut last): (Vec<String>, Vec<String>, String) = (vec![], vec![], String::new());
        let (mut out, mut lamps) = (false, (0, 0));
        let until = day * DAY + (shut as f64 + 1.2) * HOUR;
        while st.soc.clock.t < until {
            st.tick(0.05);
            if st.soc.keeps_open(l, st.soc.clock.t) {
                lamps = st.lit_in(l);
            }
            for e in st.events.drain(..) {
                if let Event::Say { who: w, text, .. } = e {
                    if w == who { said.push(text) }
                }
            }
            if let Some(a) = st.get(who) {
                let k = format!("{:?}", a.plan.front()).chars().take(40).collect::<String>();
                if k != last {
                    seen.push(format!("{} {k}", st.soc.clock.clock()));
                    last = k;
                }
            }
            // told once more to their face, they go
            if !out && last.contains("Usher") && st.asked.get(&(who, PLAYER)).is_some_and(|n| *n > 0) {
                out = true;
                st.you.pos = Vec3::from(e) + (Vec3::from(e) - sp).normalize_or_zero() * 6.0 + Vec3::Y * 0.2;
            }
            if out && locked(&st) && st.get(who).is_none_or(|a| (a.pos - Vec3::from(e)).length() > 12.0) {
                break;
            }
        }
        eprintln!("{} of {} lamps burned while it was open", lamps.1, lamps.0);
        eprintln!("{} keeps the {} {}: {said:?}\n  {}", st.soc.p(who).name(), ARCHES[st.soc.arch(l) as usize].name, board(&st.soc.lots[&l]), seen.join("\n  "));
        assert!(out, "nobody asked the last customer to go");
        assert!(locked(&st), "it is not locked at {}", st.soc.clock.clock());
        assert!(st.board_of(l).is_some_and(|q| q.fill < 0.5), "the board still says open");
        assert!(st.lit_in(l).1 == 0, "{:?} lamps burn in a shop that is shut", st.lit_in(l));
        for k in ["Usher", "Lamps", "Sign", "Key", "Rattle"] {
            assert!(seen.iter().any(|s| s.contains(k)), "no {k} in {seen:?}");
        }
        assert!(st.soc.barred(l) && !st.soc.ajar.contains(&l));
        // ---- and in the morning (whoever is looked at does not sleep in a hurry: look away for the night)
        let at = std::mem::replace(&mut st.you.pos, Vec3::new(sp.x + 900.0, 90.0, sp.z));
        for _ in 0..60 { st.tick(0.05); }
        assert!(st.get(who).is_none(), "{} is still in sight", st.soc.p(who).name());
        // (somebody who wants for nothing goes straight to work; anybody else may have breakfast at the inn first, and be late)
        st.soc.p_mut(who).need = Needs { food: 0.95, water: 0.95, company: 0.95, ..Default::default() };
        st.soc.advance((day + 1.0) * DAY + (open as f64 - 0.9) * HOUR);
        seen.clear();
        st.you.pos = at;
        let until = (day + 1.0) * DAY + (open as f64 + 2.0) * HOUR;
        while st.soc.clock.t < until && (locked(&st) || st.board_of(l).is_none_or(|q| q.fill < 0.5)) {
            st.tick(0.05);
            if let Some(a) = st.get(who) {
                let k = format!("{:?}", a.plan.front()).chars().take(40).collect::<String>();
                if k != last {
                    seen.push(format!("{} {k}", st.soc.clock.clock()));
                    last = k;
                }
            }
        }
        eprintln!("  and in the morning\n  {}", seen.join("\n  "));
        assert!(!locked(&st) && st.board_of(l).is_some_and(|q| q.fill > 0.5), "still shut at {}", st.soc.clock.clock());
    }

    /// Somebody lies down at five in the afternoon across the way from a shop and gets up at two in the night. Nobody has been
    /// standing at the counter all that time waiting to be looked at: it is locked, dark, and its keeper is at home.
    #[test]
    fn hours_that_go_by_at_once() {
        let mut st = Stage::new(world(5), Default::default());
        st.soc.people[1].died = None;
        let mut v: Vec<Place> = st.soc.lots.iter().filter(|(l, f)| ARCHES[st.soc.arch(**l) as usize].cat == Cat::Shop && f.staff.len() == 1 && f.owner == f.staff[0] && (17.0..19.5).contains(&f.open.1) && f.noon.1 == 0.0 && st.soc.able(f.staff[0]) && st.soc.p(f.staff[0]).home.is_some_and(|h| h.lot != l.1)).map(|x| *x.0).collect();
        v.sort();
        let day = (st.soc.clock.t / DAY).floor();
        let (l, day) = v.iter().find_map(|l| (0..6).map(|d| day + d as f64).find(|d| st.soc.keeps_open(*l, d * DAY + 15.0 * HOUR)).map(|d| (*l, d))).expect("a shop");
        let who = st.soc.lots[&l].staff[0];
        st.soc.advance(day * DAY + 15.6 * HOUR);
        let e = st.soc.entry(l);
        lay(&st, e, 2);
        let door = st.front_door(l).expect("a door");
        st.you.pos = Vec3::from(e) + Vec3::new(9.0, 0.5, 9.0);
        st.you.here = true;
        for _ in 0..200 { st.tick(0.05); }
        let locked = |st: &Stage| st.store.get(door.0, door.1, door.2).is_some_and(|s| meta(s) & 16 != 0);
        let (there, open) = (st.get(who).is_some(), !locked(&st));
        eprintln!("at four {} is {}, the door is {}", st.soc.p(who).name(), if there { "in sight" } else { "elsewhere" }, if open { "open" } else { "locked" });
        st.sleep(10.4);
        // (every five seconds somebody looks to the doors)
        for _ in 0..130 { st.tick(0.05); }
        assert!(locked(&st) && st.soc.barred(l), "not locked at {}: the key was turned: {}, somebody is up in there: {}, forgotten: {}, open: {}, {}", st.soc.clock.clock(), locked(&st), st.soc.awake_in(l), st.soc.ajar.contains(&l), st.soc.keeps_open(l, st.soc.clock.t), st.soc.status(who));
        assert_eq!(st.lit_in(l).1, 0, "{:?} lamps burn", st.lit_in(l));
        assert!(st.board_of(l).is_none_or(|q| q.fill < 0.5), "the board says open");
        assert!(st.soc.errands[who as usize].as_ref().is_some_and(|e| e.goal != Goal::Work), "still at work at two in the night");
    }
}
