//! Sent for in a hurry: whoever finds somebody bleeding in the street and has a handset rings the
//! hospital, and an ambulance comes.

use super::*;
use crate::life::beast::is_beast;
use crate::life::item::{Skill, HANDSET};
use crate::life::live::Step;
use crate::life::mind::{Errand, Goal};
use crate::life::person::{Id, Role};
use crate::life::society::Society;
use crate::life::stage::{Shade, Stage};
use crate::time::HOUR;

/// Somebody is on their way to somebody.
#[derive(Clone, Debug)]
pub struct Call {
    pub medic: Id,
    pub who: Id,
    pub due: f64,
}

impl Society {
    /// The nearest surgeon or nurse with an ambulance at the door drops what they are at and goes.
    pub fn ring_medic(&mut self, by: Id, who: Id, at: [f32; 3]) -> Option<Id> {
        if self.p(by).bag.count(HANDSET) == 0 || self.fleet.calls.iter().any(|c| c.who == who) {
            return None;
        }
        let now = self.clock.t;
        let town = self.land.town_at(at[0] as i32, at[2] as i32)?.place;
        let to = Vec3::from(at);
        let mut vans: Vec<(f32, House)> = self
            .fleet
            .all
            .values()
            .filter(|v| v.make == Make::Ambulance && v.crew == [0; 6] && v.runs_dry() && !self.fleet.trips.values().any(|t| t.id == v.id))
            .filter_map(|v| v.house.filter(|h| h.0 == town).map(|h| ((v.pos - to).length(), h)))
            .collect();
        vans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let free = |i: &Id| {
            let p = self.p(*i);
            matches!(p.role, Role::Medic | Role::Nurse) && self.fit_to_drive(*i, Make::Ambulance) && *i != who && *i != by && !self.fleet.calls.iter().any(|c| c.medic == *i)
        };
        let up = |i: &Id| self.errands[*i as usize].as_ref().is_none_or(|e| e.goal != Goal::Sleep);
        let medic = vans.iter().find_map(|(_, h)| {
            let mut v: Vec<Id> = self.people.iter().filter(|p| p.post.is_some_and(|w| (w.town, w.lot) == *h)).map(|p| p.id).filter(free).collect();
            // whoever is on their feet first, and of them whoever is nearest the house
            let door = Vec3::from(self.entry(*h));
            v.sort_by(|a, b| up(b).cmp(&up(a)).then((Vec3::from(self.whereabouts(*a)) - door).length().total_cmp(&(Vec3::from(self.whereabouts(*b)) - door).length())));
            v.first().copied()
        })?;
        if !self.live.contains(&medic) {
            self.finish(medic);
        }
        if !self.p(medic).alive() {
            return None;
        }
        self.drop_errand(medic);
        let from = self.p(medic).at;
        let arrive = now + self.journey(medic, from, at, Goal::Guard, true);
        let why = format!("called out to {}, who is hurt", self.p(who).given);
        self.set(medic, Errand { goal: Goal::Guard, lot: None, spot: u16::MAX, with: who, set_out: now, arrive, until: arrive + 0.4 * HOUR, from, to: at, why, task: 0, haste: true });
        self.fleet.calls.push(Call { medic, who, due: arrive });
        Some(medic)
    }

    /// What becomes of those calls where nobody is looking. (In sight they kneel down and do it.)
    pub(super) fn attend(&mut self) {
        let now = self.clock.t;
        for c in std::mem::take(&mut self.fleet.calls) {
            let well = !self.p(c.who).alive() || self.p(c.who).body.plight() < 0.05;
            if well || !self.p(c.medic).alive() || now > c.due + HOUR {
                continue;
            }
            let near = { let (a, b) = (self.whereabouts(c.medic), self.whereabouts(c.who)); (a[0] - b[0]).hypot(a[2] - b[2]) < 30.0 };
            if now >= c.due && near && !self.live.contains(&c.medic) {
                let k = self.p(c.medic).skill(Skill::Medicine) + 0.2;
                self.mend(c.who, c.medic, k);
                continue;
            }
            self.fleet.calls.push(c);
        }
    }
}

impl Stage {
    /// Somebody has seen that somebody is badly hurt. Those who can, ring.
    pub(in crate::life) fn fetch_medic(&mut self, a: &mut crate::life::live::Live, s: &Shade) {
        if s.hurt < 0.45 && !s.down || is_beast(s.id) {
            return;
        }
        if self.soc.ring_medic(a.id, s.id, s.pos.into()).is_some() {
            a.plan.push_front(Step::Hold { right: 0, left: 0 });
            a.plan.push_front(Step::Do { act: crate::anim::Act::Phone, secs: 3.0, at: Some(s.pos) });
            a.plan.push_front(Step::Hold { right: HANDSET, left: 0 });
            a.t = 0.0;
        }
    }
}
