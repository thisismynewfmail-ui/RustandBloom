//! What those of a great house do all day, by the books and where somebody is looking.
//!
//! By the books each of the twenty-four has a turn once in fifty-five seconds, like anybody who works in a works (`crew.rs`): it is what they do to whoever hangs there, what comes of it, and what they get out of it. Where somebody is
//! looking the same people walk about on their own feet ([`Stage::one_of_the_twelve`]); and there it matters whether one looks: whoever is looked at for longer than a breath does it for whoever is looking, and whoever has just been
//! looked away from is quick about it ([`Eyes`]).

use super::riders::{room_of_a_rider, star};
use super::staff::{appetite, is_being_mended, Beat, Kind};
use super::staff_words::metres;
use super::taste::Bent;
use super::{key, Hand, Id, Place};
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::civ::own::mill::layout;
use crate::life::live::{dir_of, yaw_of, Focus, Live, Pace};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::life::stage::{Event, Reach, Stage};
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use bloom_mill::flow::{Graph, Kind as Sort, Ms, St, Tok, Tr, Where, BEAT};
use bloom_mill::plan;
use bloom_mill::score::Voice;
use glam::{Affine3A, Vec3};

/// Whom the player has their eyes on in there, and for how long; and whom they have just looked away from, and since when. In stage seconds, and in nobody's books.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eyes {
    pub on: Id,
    pub long: f32,
    pub off: Id,
    pub since: f32,
}
impl super::talk::Ear {
    /// Somebody is looking on, and has been for longer than one looks by mistake.
    pub(super) fn stared(&self, who: Id) -> bool {
        who != 0 && self.eyes.on == who && self.eyes.long > 1.4
    }
    /// And somebody has looked long enough, and has turned away.
    pub(super) fn spurned(&self, who: Id) -> bool {
        who != 0 && self.eyes.off == who && self.eyes.since < 14.0
    }
}
/// What one of them has just been about, for as long as somebody is there: the next place on the way round, how long they stand here yet, when they last spoke of the one who is looking on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AtIt {
    pub who: Id,
    pub next: usize,
    pub stands: f32,
    pub spoke: f32,
    pub said: &'static str,
}

/// One of those that go along the Line and tap the iron beside somebody's ear, twice, and listen. Nobody is in it, and nobody writes it down; the works' clock says how far it is with that one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tapping {
    pub no: u8,
    /// at whose frame it is, and since when
    pub tok: Tok,
    pub since: Ms,
    /// whether there was an answer, and after how many seconds; whoever says nothing gets a third, harder, and the lamp
    pub answers: Option<f32>,
}
/// What there is to be seen of all of them besides their dolls, once a step: for whoever draws it (`works_staff.rs`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Them {
    pub riders: Vec<super::riders::Rider>,
    pub taps: Vec<Tapping>,
    /// who is loose there, on which storey, and whether something has them by the heel
    pub loose: Vec<(Id, i8, bool)>,
}
/// On which ways each of the sixteen goes about: six on the ring of Receiving and under the square, six round the wheels, two at the piers, two on the floor. (In a town there are four, and one Line.)
fn beats_of_the_tappers(g: &Graph) -> Vec<Vec<Tr>> {
    let of = |w: &[&str]| -> Vec<Tr> { g.ways.iter().enumerate().filter(|x| matches!(x.1.kind, Sort::Rail | Sort::Drop) && w.iter().any(|p| x.1.id.starts_with(p))).map(|x| x.0 as Tr).collect() };
    if g.gears.is_some() {
        let [seven, square, great, small, pier, floor] = [of(&["ring7."]), of(&["square."]), of(&["great."]), of(&["small."]), of(&["pier"]), of(&["floor."])];
        return [&seven, &seven, &seven, &square, &square, &square, &great, &great, &great, &small, &small, &small, &pier, &pier, &floor, &floor].into_iter().cloned().collect();
    }
    let line: Vec<Tr> = g.ways.iter().enumerate().filter(|w| w.1.main && w.1.kind == Sort::Rail).map(|w| w.0 as Tr).collect();
    vec![line.clone(), line.clone(), line.clone(), line]
}
/// So long it is with somebody who answers, and with somebody who does not, thousandths of a second.
const PASSES: Ms = 7_000;
const STAYS: Ms = 11_650;

impl Society {
    /// They roll from frame to frame, against the way the Line goes, and tap. Whoever answers is passed.
    fn they_go_along_the_line(&mut self, l: Place, g: &Graph) {
        if self.works.mills.watched != Some(l) { if !self.works.mills.ear.taps.is_empty() { self.works.mills.ear.taps.clear(); } return; }
        let Some(m) = self.works.mills.at(l) else { return };
        let now = m.works.flow.now;
        let mut taps = std::mem::take(&mut self.works.mills.ear.taps);
        let mut said: Vec<(Id, bool)> = vec![];
        for (no, ways) in beats_of_the_tappers(g).into_iter().enumerate() {
            let no = no as u8;
            let had = taps.iter().position(|t| t.no == no);
            if had.is_some_and(|k| now < taps[k].since + if taps[k].answers.is_some() { PASSES } else { STAYS }) { continue; }
            // ---- all who hang on its beat, in the order in which they come by: which way, and how far along it
            let place = |t: Tok| -> Option<(usize, u64)> { let (w, um) = m.works.flow.along(t)?; Some((ways.iter().position(|x| *x == w)?, um)) };
            let mut v: Vec<((usize, u64), Tok, Id)> = m.works.flow.toks.iter().filter_map(|t| Some((place(t.id)?, t.id, t.c.who().filter(|w| self.p(*w).alive())?))).collect();
            if v.is_empty() { if let Some(k) = had { taps.remove(k); } continue; }
            v.sort_unstable();
            let taken = |t: Tok| taps.iter().any(|x| x.no != no && x.tok == t);
            // (whoever hangs behind the one that it was with last; and if there is nobody behind that one, whoever is furthest on)
            let from = had.and_then(|k| place(taps[k].tok));
            let start = match from { Some(p) => v.iter().rposition(|x| x.0 < p).unwrap_or(v.len() - 1), None => (no as usize * 7 + 3) % v.len() };
            let Some((_, tok, who)) = (0..v.len()).map(|k| v[(start + v.len() - k) % v.len()]).find(|x| !taken(x.1)) else { continue };
            let gone = m.inside(who).map_or(0.0, |i| i.gone);
            let d = hash01(self.seed, &[tok as i64, (now / 1000) as i64, 0x7A9]);
            let up = self.p(who).wakeful() && d < 0.94 - 0.75 * gone;
            let t = Tapping { no, tok, since: now, answers: up.then_some(1.1 + 1.9 * hash01(self.seed, &[tok as i64, now as i64, 0x7AA])) };
            match had { Some(k) => taps[k] = t, None => taps.push(t) }
            if self.p(who).wakeful() { said.push((who, up)); }
        }
        self.works.mills.ear.taps = taps;
        for (who, up) in said {
            self.frightens(who, if up { 0.008 } else { 0.05 });
            self.may_say(l, Voice::Victim, if up { "tap" } else { "tap.not" }, who, 0, if up { 1_300 } else { 8_500 });
        }
    }
    /// All that is to be seen of them besides their dolls.
    pub(super) fn what_there_is_of_them(&self, l: Place) -> Them {
        let Some(m) = self.works.mills.at(l).filter(|m| m.has_the_twelve()) else { return Them::default() };
        let ear = &self.works.mills.ear;
        let street = self.entry(l)[1];
        let floor = |y: f32| plan::floors(m.house).iter().copied().find(|f| y - street > *f as f32 - 1.6).unwrap_or(-49);
        Them { riders: m.riders.clone(), taps: ear.taps.clone(), loose: ear.loose.iter().filter(|x| x.of == l).map(|x| (x.who, floor(self.p(x.who).at[1]), x.heel > 0.0)).collect() }
    }
    /// Five seconds have gone by in a great house, for those who are a part of it, and for what all of them live on.
    pub(super) fn those_of_a_great_house(&mut self, l: Place, g: &Graph) {
        let Some(m) = self.works.mills.at(l).filter(|m| m.has_the_twelve()) else { return };
        let beat = m.works.flow.now / BEAT;
        let hours = (m.minute(m.works.flow.now) - m.minute(m.works.flow.now.saturating_sub(BEAT))) as f32 / 60.0;
        if beat % 12 == 0 { self.who_is_part_of_it(l, g); }
        self.grows_hungry(l, hours);
        self.those_who_ride(l, g);
        self.they_go_along_the_line(l, g);
        if beat % 9 == 4 { self.one_of_those_who_ride_says_something(l); }
    }
    /// Where the neck is of somebody who is built into one of those that ride: from the end of it, in the house's own room.
    pub(super) fn where_a_rider_has_its_neck(&self, l: Place, s: St, k: u8) -> Option<Affine3A> {
        let m = self.works.mills.at(l)?;
        let q = layout(m.house).machines.get(s as usize)?;
        let r = m.rider(q.id, 0).filter(|_| super::riders::rides(q.make))?;
        let face = if r.whom != 0 { self.face_in_there(l, r.whom) } else { None };
        let room = room_of_a_rider(m.house, r, m.works.flow.now, face)?;
        let neck = q.places.iter().find(|p| p.0 == format!("neck.{k}")).map_or(Vec3::new(0.0, -2.9, -0.9), |p| q.at.inverse().transform_point3(p.1));
        Some(room * Affine3A::from_translation(neck))
    }
    /// Of all who work there whoever is nearest to somebody who hangs there, on foot or on a rail, within hearing. Nobody, if there is nobody.
    pub(super) fn whoever_is_nearest(&self, l: Place, tok: Tok, floor: i8) -> Id {
        let Some((m, at)) = self.works.mills.at(l).and_then(|m| Some((m, self.where_on_the_line(key(l), tok)?.0))) else { return 0 };
        let street = self.entry(l)[1];
        let on = |y: f32| (y - street - floor as f32).abs() < 4.5;
        let feet = m.crew.iter().filter(|h| self.p(h.id).wakeful()).map(|h| (h.id, Vec3::from(self.p(h.id).at)));
        let rails = m.riders.iter().filter(|r| r.who != 0 && self.p(r.who).wakeful()).filter_map(|r| Some((r.who, Vec3::from(self.the_house_there(l)?.transform_point3(room_of_a_rider(m.house, r, m.works.flow.now, None)?.translation.into())) - Vec3::Y * 3.0)));
        feet.chain(rails).filter(|x| on(x.1.y)).map(|x| ((x.1 - at).with_y(0.0).length(), x.0)).filter(|x| x.0 < 18.0).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map_or(0, |x| x.1)
    }
    /// What those who hang there tell one another about those who work there: of somebody whom they have met, or have just heard.
    pub(super) fn what_goes_round(&self, l: Place, id: Id, r: &mut Rng) -> Option<&'static str> {
        let m = self.works.mills.at(l).filter(|m| m.has_the_twelve())?;
        if !r.chance(0.16) { return None; }
        let q = self.p(id);
        // (whom they are afraid of they speak of before the others)
        let known = |i: Id| i != 0 && q.tie(i).is_some_and(|t| t.known > 0.04 || t.fear > 0.1);
        let mut v: Vec<&'static str> = m.crew.iter().filter(|h| known(h.id)).filter_map(|h| Some(match Kind::of(self.p(h.id))? { Kind::Glassman => "of.glassman", Kind::Barrow => "of.barrow", Kind::Fetch => "of.fetch", Kind::Notary => "of.notary" })).collect();
        v.extend(m.riders.iter().filter(|r| known(r.who)).filter_map(|r| Some(match r.id.split('.').next()? { "matron" => "of.matron", "tailor" => "of.tailor", "tuner" => "of.tuner", "points" => "of.points", "two" => "of.two", "control" => "of.foreman", _ => return None })));
        // (and of those who have no name everybody has heard)
        v.extend(["of.tapper", "of.underfoot"]);
        Some(*r.pick(&v))
    }
    /// Where somebody stands who has no lever, by the books.
    pub(super) fn stands_there(&self, l: Place, id: Id) -> Option<(Vec3, f32)> {
        match self.beat_of(l, id)? {
            Beat::Stands(at, yaw) => Some((at, yaw)),
            Beat::Rounds => {
                let v = self.rounds_of(l, id);
                if v.is_empty() { return None; }
                // (a storey is once round in six minutes of the house, and by that anybody can say where he is)
                let m = self.works.mills.at(l)?;
                let k = (m.works.flow.now as f64 / 1000.0 / 24.0 + id as f64 * 0.37) % v.len() as f64;
                let (i, j) = (k as usize % v.len(), (k as usize + 1) % v.len());
                let at = v[i].lerp(v[j], k.fract() as f32);
                Some((at, yaw_of((v[j] - v[i]).with_y(0.0).normalize_or(Vec3::Z))))
            }
        }
    }

    // ------------------------------------------------------------- a turn of each of them

    /// It is somebody's turn who works in a great house. True, if they do: all others go about it as in any works.
    pub(super) fn a_moment_of_the_twelve(&mut self, l: Place, g: &Graph, id: Id, r: &mut Rng) -> bool {
        let Some((_, kind)) = self.is_one_of_the_twelve(id).filter(|x| x.0 == l) else { return false };
        if !self.p(id).wakeful() { return true; }
        // (they have not to lie down anywhere: there is current in the plates they walk on)
        if let Some(d) = self.p_mut(id).droid.as_deref_mut() { if d.charge < 0.4 { d.charge = 0.95; } }
        let Some(h) = self.works.mills.at(l).and_then(|m| m.hand(id)).cloned() else { return true };
        match kind {
            Kind::Glassman => self.a_moment_with_the_glass(l, g, &h, r),
            Kind::Barrow => self.a_moment_on_the_round(l, g, &h, r),
            Kind::Fetch => self.a_night_on_the_step(l, g, &h, r),
            Kind::Notary => self.a_moment_at_the_desk(l, g, &h, r),
        }
        true
    }
    /// Of those who hang near a place, and are awake, one: a favourite before the others; and the hungrier somebody is, the more it is whoever is afraid.
    fn whom_they_go_to(&self, l: Place, h: &Hand, at: Vec3, far: f32, r: &mut Rng) -> Id {
        let Some(m) = self.works.mills.at(l) else { return 0 };
        let want = 1.0 + 0.8 * appetite(h.ways.fed);
        let v: Vec<(f32, Id)> = m.souls().filter(|s| matches!(s.2, Where::On(_) | Where::In(_) | Where::Kept(..)) && self.p(s.1).wakeful()).filter_map(|s| {
            let p = self.where_on_the_line(key(l), s.0)?.0;
            let d = (p - at).with_y(0.0).length();
            if d > far || !(-1.5..5.5).contains(&(p.y - at.y)) { return None; }
            Some((0.2 + 1.5 * want * self.p(s.1).mood.fear + if h.ways.keeps == s.1 { 3.0 } else { 0.0 } + 0.5 / (1.0 + d), s.1))
        }).collect();
        if v.is_empty() { 0 } else { v[r.weighted(&v.iter().map(|x| x.0).collect::<Vec<_>>())].1 }
    }
    /// A Glassman: at the lever that he has just now, or before somebody who hangs near it. He bends down, and there they are.
    fn a_moment_with_the_glass(&mut self, l: Place, g: &Graph, h: &Hand, r: &mut Rng) {
        let now = self.clock.t;
        let Some(m) = self.works.mills.at(l) else { return };
        if is_being_mended(m.house, &h.post, now) {
            if h.at.is_some() { if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(h.id)) { (h.at, h.ways.by) = (None, (0, 0.0)); } }
            if !self.live.contains(&h.id) { self.stands_at_the_lever(l, h.id); }
            return;
        }
        let has = m.tasks.iter().rev().find(|t| t.1.hands == h.id).map(|t| t.0);
        let own = m.duty_of(h).and_then(|d| d.levers.first()).and_then(|p| g.find(p));
        let at = has.or(own);
        if h.at != at {
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(h.id)) { h.at = at; }
            if !self.live.contains(&h.id) { self.stands_at_the_lever(l, h.id); }
        }
        let who = match has { Some(s) => self.at_it(l, s).1, None => self.whom_they_go_to(l, h, Vec3::from(self.p(h.id).at), 13.0, r) };
        if who == 0 || !self.p(who).wakeful() { return; }
        if has.is_none() {
            let until = now + 7.0 + 9.0 * r.f32() as f64;
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(h.id)) { h.ways.by = (who, until); }
        }
        self.sees_themselves(l, h.id, who, r);
    }
    /// Somebody has a looking-glass before them, and in it they see themselves as they look at that very moment. Some shut their eyes; then he waits.
    pub(in crate::life) fn sees_themselves(&mut self, l: Place, hand: Id, who: Id, r: &mut Rng) {
        let t = self.p(who).nature().temper;
        let last = self.works.mills.at(l).and_then(|m| m.hand(hand)).map_or(0, |h| h.ways.wears);
        let shut = r.chance((0.16 + 0.30 * t.self_control - 0.22 * t.open + if self.p(who).droid.as_deref().is_some_and(|d| d.head.broken()) { 1.0 } else { 0.0 }).clamp(0.04, 0.6));
        let before = self.p(who).mood.fear;
        self.frightens(who, if shut { 0.03 } else { 0.05 + 0.06 * t.neuro });
        if !shut {
            self.p_mut(who).mood.add("shame", 0.10);
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(hand)) { h.ways.wears = who; }
        }
        let felt = (self.p(who).mood.fear - before).max(0.0);
        self.is_fed(l, hand, 0.5 * felt + if shut { 0.0 } else { 0.015 });
        if felt > 0.03 && r.chance(0.08) { self.takes_a_fancy(l, hand, who); }
        let now = self.clock.t;
        let tie = self.p_mut(who).tie_mut(hand, now);
        (tie.known, tie.fear) = ((tie.known + 0.06).min(1.0), (tie.fear + 0.05).min(1.0));
        if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(hand)) { h.bored = (h.bored - 0.04).max(0.0); }
        self.may_say(l, Voice::Staff, "glass", who, hand, 700);
        let about = if shut { "glass.shut" } else if last != 0 && last != who && r.chance(0.2) { "glass.last" } else { "glass" };
        self.may_say(l, Voice::Victim, about, who, hand, 2_300);
    }
    /// A Barrow: whoever hangs along its way is told what there is on this storey, and how far it is.
    fn a_moment_on_the_round(&mut self, l: Place, g: &Graph, h: &Hand, r: &mut Rng) {
        let live = self.live.contains(&h.id);
        if !live { self.stands_at_the_lever(l, h.id); }
        let at = Vec3::from(self.p(h.id).at);
        let who = self.whom_they_go_to(l, h, at, 9.0, r);
        let Some(m) = self.works.mills.at(l) else { return };
        let Some(d) = m.duty_of(h) else { return };
        let floor = plan::floors(m.house).get(d.storey).copied().unwrap_or(0);
        let i = m.inside(who).cloned().unwrap_or_default();
        let guest = m.guests.iter().any(|v| v.there && v.floor == floor);
        let begged = matches!(i.last, Some(super::victims::Does::Pleads | super::victims::Does::Bargains | super::victims::Does::Counts));
        let w = [("limp", if who != 0 && i.gone > 0.6 { 1.0 } else { 0.0 }), ("begged", if who != 0 && begged { 1.4 } else { 0.0 }), ("tells", if who != 0 { 0.8 } else { 0.0 }), ("floor", if who != 0 || guest { 1.0 } else { 0.1 }), ("mates", 0.25), ("", 0.3)];
        let about = match w[r.weighted(&w.map(|x| x.1))].0 { "floor" => of_the_floor(floor), a => a };
        if about.is_empty() { return; }
        if who != 0 {
            let next = m.token_of(who).and_then(|t| m.works.flow.get(t)).and_then(|t| t.to).and_then(|s| g.posts.get(s as usize)).and_then(|p| super::victims::clip(p.make));
            let now = self.clock.t;
            if about == "tells" { if let (Some(n), Some(m)) = (next, self.works.mills.at_mut(l)) { let i = m.inside_mut(who, now); (i.ahead, i.sure) = (Some(n), 0.9); } }
            // (asked how far it is, it says: nearly. One is a little less sure each time what that means)
            self.frightens(who, 0.03);
            if let Some(m) = self.works.mills.at_mut(l) { let i = m.inside_mut(who, now); i.hope = (i.hope - 0.015).max(0.0); if about == "limp" { i.gone = (i.gone - 0.05).max(0.0); } }
            self.is_fed(l, h.id, if about == "begged" { 0.05 } else { 0.02 });
            if about == "begged" && r.chance(0.10) { self.takes_a_fancy(l, h.id, who); }
            if let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(h.id)) { h.ways.by = (who, now + 9.0 + 6.0 * r.f32() as f64); }
        }
        self.may_say(l, Voice::Staff, about, who, h.id, 500);
    }
    /// Fetch lies there. And if for a day nobody has run it goes along the Line by night, and opens a cuff itself: that of whoever hopes most.
    fn a_night_on_the_step(&mut self, l: Place, _: &Graph, h: &Hand, r: &mut Rng) {
        if !self.live.contains(&h.id) { self.stands_at_the_lever(l, h.id); }
        let now = self.clock.t;
        let hour = self.clock.hour();
        let Some(m) = self.works.mills.at(l) else { return };
        if h.post != "fetch.stair" && r.chance(0.7) || !(hour >= 23.0 || hour < 4.0) || now - m.ran < DAY || m.ran_free >= (now / DAY).floor() as i64 { return; }
        // (of those who hang where there is something to stand on, and have feet; and hope)
        let v: Vec<(f32, Id)> = m.souls().filter(|s| matches!(s.2, Where::On(_)) && self.p(s.1).wakeful()).filter(|s| m.works.docket(s.0).is_some_and(|d| d.framed)).filter(|s| {
            self.p(s.1).droid.as_deref().is_some_and(|d| d.gear().legs() && d.has(crate::droid::Seat::LegL) && d.has(crate::droid::Seat::LegR) && !super::victims::is_flat(d))
        }).map(|s| (m.inside(s.1).map_or(0.3, |i| i.hope), s.1)).collect();
        let Some((_, who)) = v.into_iter().max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))) else { return };
        let day = (now / DAY).floor() as i64;
        if let Some(m) = self.works.mills.at_mut(l) {
            m.ran_free = day;
            let i = m.inside_mut(who, now);
            (i.cuff, i.hope) = (1.0, (i.hope + 0.3).min(1.0));
        }
        self.may_say(l, Voice::Victim, "of.fetch", who, h.id, 1_500);
    }
    /// The Notary: somebody is asked for the last thing that they would like to have said; it is read back to them, and filed. A sentence that he has not had yet he keeps to himself.
    fn a_moment_at_the_desk(&mut self, l: Place, _: &Graph, h: &Hand, r: &mut Rng) {
        if !self.live.contains(&h.id) { self.stands_at_the_lever(l, h.id); }
        let at = Vec3::from(self.p(h.id).at);
        let who = self.whom_they_go_to(l, h, at, 12.0, r);
        if who == 0 { if r.chance(0.2) { self.may_say(l, Voice::Staff, "mates", 0, h.id, 400); } return; }
        let now = self.clock.t;
        let Some(m) = self.works.mills.at_mut(l) else { return };
        let i = m.inside_mut(who, now);
        let asked = i.word_taken;
        // (once for each of them. After that he comes back to it)
        let about = match asked { 0 => "last", 1 => "reads", 2 => "files", _ => if r.chance(0.5) { "tells" } else { "keeps" } };
        i.word_taken = (asked + 1).min(3);
        if asked == 2 { i.hope = (i.hope + 0.05).min(1.0); }
        if let Some(h) = m.hand_mut(h.id) { h.ways.by = (who, now + 12.0); }
        self.frightens(who, if about == "last" { 0.08 } else { 0.03 });
        self.p_mut(who).mood.add("grief", 0.06);
        self.is_fed(l, h.id, 0.035);
        if asked == 2 && r.chance(0.18) { self.takes_a_fancy(l, h.id, who); }
        self.may_say(l, Voice::Staff, about, who, h.id, 400);
        if about == "last" { self.may_say(l, Voice::Victim, "last.words", who, h.id, 4_200); }
    }
    /// One of those who are a part of the house says something of their own accord: that they are new to it, that they are on the list, that nothing has happened, or that they have had enough.
    fn one_of_those_who_ride_says_something(&mut self, l: Place) {
        let Some(m) = self.works.mills.at(l) else { return };
        if self.works.mills.watched != Some(l) || m.riders.is_empty() { return; }
        let mut r = Rng::new(hash(self.seed, &[l.0 as i64, l.1 as i64, (m.works.flow.now / BEAT) as i64, 0x51D5]));
        let v: Vec<&super::riders::Rider> = m.riders.iter().filter(|x| x.who != 0 && self.p(x.who).wakeful()).collect();
        if v.is_empty() { return; }
        let x = v[r.below(v.len())].clone();
        let guest = m.guests.iter().find(|g| g.there).cloned();
        let about = if let Some(a) = x.is_new() { a } else if x.listed > 0.0 && r.chance(0.6) { "listed" } else if let Some(a) = guest.as_ref().filter(|_| r.chance(0.45)).map(|g| if g.freed > 0 { "freer" } else if g.days >= 3 { "regular" } else { "you" }) { a } else if x.fed < 0.2 { "hungry" } else if x.fed > 0.82 { "fed" } else if r.chance(0.4) { "mates" } else { return };
        let whom = if matches!(about, "you" | "regular" | "freer") { guest.map_or(0, |g| g.who) } else { x.keeps };
        self.may_say(l, Voice::Head, about, whom, x.who, 200);
    }
    /// Whose face is in somebody's glass, or on them; nobody's, for all but a few.
    pub(in crate::life) fn whose_face_is_on(&self, id: Id) -> Id {
        self.is_one_of_the_twelve(id).and_then(|(l, _)| self.works.mills.at(l)?.hand(id)).map_or(0, |h| h.ways.wears)
    }
    /// Who is nearest to somebody who asks after somebody who is gone; and that one's words, in that one's voice. (The Notary puts the face on, and says it.)
    pub(in crate::life) fn puts_their_face_on(&mut self, l: Place, hand: Id, of: Id) -> bool {
        let Some(h) = self.works.mills.at_mut(l).and_then(|m| m.hand_mut(hand)) else { return false };
        h.ways.wears = of;
        self.may_say(l, Voice::Staff, "enquiry", of, hand, 300);
        self.may_say(l, Voice::Staff, "speaks", of, hand, 4_600);
        true
    }
}
/// What there is on a storey, as it is said on the way over it.
fn of_the_floor(floor: i8) -> &'static str {
    match floor { -7 | -6 | -11 => "floor.-7", -14 | -16 | -20 => "floor.-14", -21 => "floor.-21", -28 | -29 => "floor.-28", -35 | -38 => "floor.-35", -42 => "floor.-42", f if f < -42 => "floor.-49", _ => "floor.0" }
}

// ---------------------------------------------------------------------------------------- where it can be seen

impl Stage {
    /// Whom the player is looking at of all who work there: whoever has the lever of whatever is before their eyes, or the one whose body that is, or the one themselves.
    pub(super) fn whom_they_stare_at(&mut self, l: Place, dt: f32) {
        if !self.soc.works.mills.at(l).is_some_and(|m| m.has_the_twelve()) { return; }
        let (eye, look) = (self.you.eye, self.you.look.normalize_or(Vec3::NEG_Z));
        let ahead = |p: Vec3| { let d = p - eye; let far = d.length(); if far > 17.0 || far < 0.4 { return None; } let c = look.dot(d / far); (c > 0.955).then_some(far * (1.2 - c)) };
        let mut best: Option<(f32, Id)> = None;
        let mut take = |k: Option<f32>, who: Id| if let Some(k) = k { if who != 0 && best.is_none_or(|b| k < b.0) { best = Some((k, who)); } };
        if self.you.here {
            let Some(m) = self.soc.works.mills.at(l) else { return };
            for h in &m.crew { if let Some(a) = self.get(h.id) { take(ahead(a.eye()), h.id); } }
            for (s, t) in &m.tasks { if let Some(room) = self.soc.room_of(l, *s) { take(ahead(room.transform_point3(Vec3::new(0.0, 1.7, -0.8))), t.hands); } }
            for r in &m.riders { if let Some(a) = self.get(r.who) { take(ahead(a.eye()), r.who); } }
        }
        let e = &mut self.soc.works.mills.ear.eyes;
        e.since += dt;
        let on = best.map_or(0, |b| b.1);
        if on == e.on { e.long += dt; return; }
        // (whoever looks away for a moment has not looked away)
        if e.on != 0 && e.long > 2.5 { (e.off, e.since) = (e.on, 0.0); }
        (e.on, e.long) = (on, 0.0);
    }
    /// One of the four who go about on foot in a great house, for as long as somebody is there to see it.
    pub(super) fn one_of_the_twelve(&mut self, a: &mut Live, l: Place, kind: Kind, dt: f32) -> Option<Vec3> {
        a.hold = [0; 2];
        if let Some(v) = self.carries_somebody_out(a, l, dt) { return Some(v); }
        if let Some(v) = self.hunts(a, l, kind, dt) { return Some(v); }
        let v = match kind {
            Kind::Glassman => self.holds_the_glass(a, l, dt),
            Kind::Barrow => self.goes_round(a, l, dt),
            Kind::Fetch => self.lies_on_the_step(a, l, dt),
            Kind::Notary => self.stands_at_his_desk(a, l, dt),
        };
        self.has_seen_who_is_there(a, l, kind, dt);
        v
    }
    fn at_it(&mut self, id: Id) -> &mut AtIt {
        let v = &mut self.soc.works.mills.ear.at_it;
        let k = match v.iter().position(|x| x.who == id) { Some(k) => k, None => { v.push(AtIt { who: id, ..Default::default() }); v.len() - 1 } };
        &mut v[k]
    }
    /// Two and a half metres, and hands that hang to the ankles. He pulls the lever; and then he goes round to the front, bends down, and holds up his face.
    fn holds_the_glass(&mut self, a: &mut Live, l: Place, dt: f32) -> Option<Vec3> {
        let now = self.soc.clock.t;
        let m = self.soc.works.mills.at(l)?;
        let h = m.hand(a.id)?.clone();
        if let Some(Beat::Stands(at, yaw)) = self.soc.beat_of(l, a.id) {
            // ---- two of them are always being mended. They hang there by their shoulders, and see one another
            if let Some(v) = self.walks_to(a, at, 0.5, dt) { return Some(v); }
            self.turn(a, yaw, dt);
            (a.act, a.tgt, a.rate) = (Act::Serviced, None, 1.0);
            return Some(Vec3::ZERO);
        }
        let g = self.soc.works.mills.plans.get(&l)?.clone();
        let m = self.soc.works.mills.at(l)?;
        // (of all that he has begun whatever has begun last)
        let job = m.tasks.iter().filter(|t| t.1.hands == a.id).filter_map(|t| { let r = m.works.flow.posts.get(t.0 as usize)?.run.as_ref()?; Some((r.t, t.0, r.long.saturating_sub(r.t))) }).min_by_key(|x| x.0);
        if let Some((t, st, left)) = job {
            let (t, left) = (t as f32 / 1000.0, left as f32 / 1000.0);
            let post = g.posts.get(st as usize)?.id;
            let (stand, face, yaw) = self.soc.lever_of(l, post)?;
            let who = self.soc.at_it(l, st).1;
            let awake = who != 0 && self.soc.p(who).wakeful();
            if t < 3.4 || !awake || left < 2.0 {
                if let Some(v) = self.walks_to(a, stand, 0.5, dt) { return Some(v); }
                self.turn(a, yaw, dt);
                if t < 3.4 { (a.act, a.tgt, a.rate) = (Act::Operate, Some(stand + dir_of(yaw) * 0.9 + Vec3::Y * 1.05), 1.0); a.sub = 0.0; } else if a.sub <= 0.0 { (a.act, a.tgt, a.sub) = (Act::None, None, 3.0); }
                return Some(Vec3::ZERO);
            }
            return self.bends_down_to(a, l, &h, who, face, stand, dt);
        }
        let _ = now;
        let over = Some(h.ways.by).filter(|b| b.0 != 0 && b.1 > self.soc.clock.t).map(|b| b.0);
        let stand = self.soc.stands_where_the_lever_is(l, a.id)?;
        if let Some(who) = over { if let Some(e) = self.get(who).map(|o| o.eye()) { if let Some(v) = self.bends_down_to_whoever_hangs(a, l, &h, who, e, stand.0, dt) { return Some(v); } } }
        if let Some(v) = self.walks_to(a, stand.0, 0.5, dt) { return Some(v); }
        // ---- nobody there. He looks for somebody; and if it is somebody with a coat on he holds it up to them as well
        let you = self.you.pos;
        if self.you.here && (you - a.pos).with_y(0.0).length() < 3.4 && (you.y - a.pos.y).abs() < 1.2 {
            let eye = self.you.eye;
            self.turn(a, yaw_of(eye - a.pos), dt * 0.6);
            a.focus = Focus { at: eye, who: PLAYER, pull: 1.6, until: self.time + 0.4 };
            if a.sub <= 0.0 { self.is_in_the_glass(l, a.id, PLAYER); (a.act, a.tgt, a.sub, a.rate) = (Act::Own, None, 9.0, 1.0); }
            return Some(Vec3::ZERO);
        }
        self.turn(a, stand.1 + 0.4 * (self.time * 0.04 + a.id as f32).sin(), dt * 0.4);
        if a.sub <= 0.0 { (a.act, a.tgt, a.sub, a.rate) = (*a.rng.pick(&[Act::None, Act::None, Act::Behold, Act::Own]), None, a.rng.range(6.0, 13.0), 0.9); }
        Some(Vec3::ZERO)
    }
    /// Before the face of whoever is in a station, as near as an arm's length and no nearer; and down with the glass.
    #[allow(clippy::too_many_arguments)]
    fn bends_down_to(&mut self, a: &mut Live, l: Place, h: &Hand, who: Id, face: Vec3, stand: Vec3, dt: f32) -> Option<Vec3> {
        // (from the side on which he stands already: it is out of the way of whatever is at work there)
        let out = (stand - face).with_y(0.0).normalize_or(Vec3::Z);
        let to = Vec3::new(face.x, stand.y, face.z) + out * 1.35;
        let to = self.step_off(to, 2, |q| (q - to).length() + if (q.y - stand.y).abs() > 0.8 { 50.0 } else { 0.0 }).unwrap_or(stand);
        if let Some(v) = self.walks_to(a, to, 0.45, dt) { return Some(v); }
        self.is_before_them(a, l, h, who, face, dt);
        Some(Vec3::ZERO)
    }
    fn bends_down_to_whoever_hangs(&mut self, a: &mut Live, l: Place, h: &Hand, who: Id, eye: Vec3, stand: Vec3, dt: f32) -> Option<Vec3> {
        if (eye - stand).with_y(0.0).length() > 15.0 { return None; }
        let v = self.goes_across_to(a, l, h, who, stand, dt)?;
        if v == Vec3::ZERO { self.is_before_them(a, l, h, who, eye, dt); }
        Some(v)
    }
    /// He is before them. The glass comes down, and is turned until they are in it; and he waits for them to look.
    fn is_before_them(&mut self, a: &mut Live, l: Place, _: &Hand, who: Id, eye: Vec3, dt: f32) {
        self.turn(a, yaw_of(eye - a.pos), dt);
        a.focus = Focus { at: eye, who, pull: 2.0, until: self.time + 0.4 };
        self.is_in_the_glass(l, a.id, who);
        // (once. After that he only stands there with it)
        if a.sub <= 0.0 || a.act != Act::Own { (a.act, a.tgt, a.rate, a.sub) = (Act::Own, None, 1.0, 11.0); }
    }
    /// Whose face it is that is in the glass now, for whoever paints it.
    fn is_in_the_glass(&mut self, l: Place, hand: Id, who: Id) {
        if let Some(h) = self.soc.works.mills.at_mut(l).and_then(|m| m.hand_mut(hand)) { if h.ways.wears != who { h.ways.wears = who; } }
    }
    /// Round and round, over every joint in the floor; and before whoever hangs there it stops for as long as it takes to say it.
    fn goes_round(&mut self, a: &mut Live, l: Place, dt: f32) -> Option<Vec3> {
        let v = self.soc.rounds_of(l, a.id);
        if v.is_empty() { a.halt(); return Some(Vec3::ZERO); }
        let by = self.soc.works.mills.at(l)?.hand(a.id)?.ways.by;
        let near = Some(by).filter(|b| b.0 != 0 && b.1 > self.soc.clock.t).and_then(|b| self.get(b.0).map(|o| (b.0, o.eye()))).filter(|x| (x.1 - a.pos).with_y(0.0).length() < 5.0);
        if let Some((who, eye)) = near {
            a.halt();
            self.turn(a, yaw_of(eye - a.pos), dt);
            a.focus = Focus { at: eye, who, pull: 1.4, until: self.time + 0.4 };
            if a.sub <= 0.0 { (a.act, a.tgt, a.sub, a.rate) = (*a.rng.pick(&[Act::Own, Act::Point, Act::Gesture]), Some(eye), a.rng.range(3.0, 6.0), 1.0); }
            return Some(Vec3::ZERO);
        }
        let (next, stands) = { let x = self.at_it(a.id); x.stands = (x.stands - dt).max(0.0); (x.next % v.len(), x.stands) };
        if stands > 0.0 { a.halt(); if a.sub <= 0.0 { (a.act, a.tgt, a.sub) = (Act::LookAround, None, 3.6); } return Some(Vec3::ZERO); }
        match self.go(a, v[next], 1.1, Pace::Walk, dt) {
            Reach::Going(w) => { (a.act, a.tgt) = (Act::None, None); Some(w) }
            _ => {
                let long = if a.rng.chance(0.3) { a.rng.range(3.0, 7.0) } else { 0.0 };
                let x = self.at_it(a.id);
                (x.next, x.stands) = (next + 1, long);
                Some(Vec3::ZERO)
            }
        }
    }
    /// It lies across the top step. One can step over it. Its ears are up.
    fn lies_on_the_step(&mut self, a: &mut Live, l: Place, dt: f32) -> Option<Vec3> {
        let Some(Beat::Stands(at, yaw)) = self.soc.beat_of(l, a.id) else { return None };
        if let Some(v) = self.walks_to(a, at, 0.5, dt) { a.stance = Stance::Stand; return Some(v); }
        self.turn(a, yaw, dt);
        a.stance = Stance::Floor;
        // (whoever comes near is looked at, and it does not lift its head for that)
        let you = self.you.eye;
        if self.you.here && (you - a.pos).length() < 5.0 { a.focus = Focus { at: you, who: PLAYER, pull: 1.2, until: self.time + 0.4 }; }
        if a.sub <= 0.0 { (a.act, a.tgt, a.sub, a.rate) = (Act::None, None, 8.0, 1.0); }
        Some(Vec3::ZERO)
    }
    /// At his desk, that is: with it. He writes; and looks up at whoever is to say something.
    fn stands_at_his_desk(&mut self, a: &mut Live, l: Place, dt: f32) -> Option<Vec3> {
        let Some(Beat::Stands(at, yaw)) = self.soc.beat_of(l, a.id) else { return None };
        if let Some(v) = self.walks_to(a, at, 0.5, dt) { return Some(v); }
        let by = self.soc.works.mills.at(l)?.hand(a.id)?.ways.by;
        let who = Some(by).filter(|b| b.0 != 0 && b.1 > self.soc.clock.t).and_then(|b| self.get(b.0).map(|o| (b.0, o.eye())));
        if let Some((id, eye)) = who { self.turn(a, yaw_of(eye - a.pos), dt * 0.7); a.focus = Focus { at: eye, who: id, pull: 1.3, until: self.time + 0.4 }; } else { self.turn(a, yaw, dt); }
        if a.sub <= 0.0 {
            a.act = *a.rng.pick(&[Act::Write, Act::Write, Act::Own, Act::Nod, Act::Think]);
            a.tgt = (a.act == Act::Write).then_some(a.pos + dir_of(a.yaw) * 0.42 + Vec3::Y * 1.08);
            (a.sub, a.rate) = (a.rng.range(3.0, 7.0), 0.9);
        }
        Some(Vec3::ZERO)
    }
    /// Whoever is there and does not work there is spoken to, now and then: by who they are, and by whether they look.
    fn has_seen_who_is_there(&mut self, a: &mut Live, l: Place, kind: Kind, dt: f32) {
        if !self.you.here || matches!(kind, Kind::Glassman | Kind::Fetch) { return; }
        let far = (self.you.pos - a.pos).with_y(0.0).length();
        if far > 7.0 || (self.you.pos.y - a.pos.y).abs() > 2.0 || a.say.is_some() { return; }
        let Some(g) = self.soc.works.mills.at(l).and_then(|m| m.guest(PLAYER)).cloned() else { return };
        let ear = &self.soc.works.mills.ear;
        let (stared, spurned) = (ear.stared(a.id), ear.spurned(a.id));
        let today = (self.soc.clock.t / DAY).floor() as i64;
        let about = if g.out > 0.0 && (g.out / DAY).floor() as i64 == today { "barred" } else if spurned { "away" } else if stared { "stares" } else if g.freed > 0 { "freer" } else if g.took > 0 { "thief" } else if g.days >= 3 { "regular" } else { "you" };
        let t = self.time;
        let x = self.at_it(a.id);
        // (each thing once in a while; and what one does changes what is said at once)
        if t - x.spoke < if x.said == about { 48.0 } else { 9.0 } { return; }
        if hash01(a.id as u64, &[(t * 2.0) as i64, 0x5EE]) > dt * 1.4 { return; }
        (x.spoke, x.said) = (t, about);
        self.soc.may_say(l, Voice::Staff, about, PLAYER, a.id, 100);
    }
}

impl Society {
    /// Where somebody of them stands at their own lever, whatever they are at: and which way they look.
    fn stands_where_the_lever_is(&self, l: Place, id: Id) -> Option<(Vec3, f32)> {
        let m = self.works.mills.at(l)?;
        let d = m.duty_of(m.hand(id)?)?;
        let own = d.levers.first()?;
        self.lever_of(l, own).map(|x| (x.0, x.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::mill::talk::Ear;

    /// One is not stared at by somebody who only looks round; and whoever turns away after a while has turned away for a quarter of a minute.
    #[test]
    fn it_is_noticed_who_looks_and_who_looks_away() {
        let mut e = Ear::default();
        e.eyes = Eyes { on: 7, long: 0.6, off: 0, since: 0.0 };
        assert!(!e.stared(7));
        e.eyes.long = 3.0;
        assert!(e.stared(7) && !e.stared(8) && !e.stared(0));
        e.eyes = Eyes { on: 0, long: 0.0, off: 7, since: 3.0 };
        assert!(e.spurned(7) && !e.stared(7));
        e.eyes.since = 20.0;
        assert!(!e.spurned(7));
    }
    /// Every storey of a great house has something of its own to be said about it.
    #[test]
    fn every_storey_is_announced() {
        let mut had = vec![];
        for f in plan::floors(plan::MERIDIAN) {
            let a = of_the_floor(*f);
            assert!(!had.contains(&a), "{a}");
            assert!(super::super::staff_words::BARROW.iter().any(|l| l.about == a) && super::super::staff_words::BARROW_DARK.iter().any(|l| l.about == a), "{a}");
            had.push(a);
        }
        let _ = (metres(3.0), star("two", 0), Bent::Exact);
    }
}
