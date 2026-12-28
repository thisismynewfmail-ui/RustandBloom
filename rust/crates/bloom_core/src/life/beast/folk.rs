//! What people make of animals: who stands still to look at a heron, who runs from a wolf and says so to
//! everybody, and who goes out into the field with a stick.

use super::nature::{Way, CROP, LARGE, MIDDLING};
use super::*;
use crate::life::live::{Focus, Live, Pace, React, Step};
use crate::life::person::{Deed, Memory};
use crate::life::stage::Plea;
use crate::life::talk::Topic;

impl Stage {
    /// Somebody has seen an animal for the first time in a while.
    pub(in crate::life) fn meet_beast(&mut self, a: &mut Live, s: &Shade, brave: f32) {
        let Some(c) = self.beast(s.id) else { return };
        let (k, urge, owner, kept, asleep) = (c.kind, c.urge, c.owner, c.pen > 0.0 || c.hitch != 0, c.doing == Doing::Sleep);
        let (n, q) = (nature(k), kind(k));
        if s.down || kept || n.way == Way::Cloud && k != TEAR_MOTH {
            return;
        }
        let comes = matches!(urge, Urge::Hunt(p) | Urge::Stalk(p) if p == a.id);
        if owner != 0 && !comes {
            return;
        }
        let now = self.soc.clock.t;
        let d = (s.pos - a.pos).length();
        let p = self.soc.p(a.id);
        let (role, town, grown) = (p.role, p.town, p.adult(&self.soc.clock));
        let keeps = matches!(role, Role::Farmer | Role::Herder | Role::Hunter);
        // whoever has been bitten by one, or been told about somebody who was, sees them sooner
        let told = p.memory.iter().filter(|m| m.act == Deed::Beast && m.note == q.name).map(|m| 0.10 + 0.15 * m.sure + if m.to == a.id { 0.25 } else { 0.0 }).fold(0.0f32, f32::max);
        let bad = (n.dread * if asleep { 0.6 } else { 1.0 } + if n.dread > 0.2 { told } else { 0.0 } + if comes { 0.45 } else { 0.0 } - if role == Role::Hunter { 0.15 } else { 0.0 }).clamp(0.0, 1.0);
        let busy = a.chat.is_some() || a.busy_with_you;
        if bad > 0.34 && d < 7.0 + 27.0 * bad {
            let fresh = !p.memory.iter().any(|m| m.act == Deed::Beast && m.note == q.name && now - m.when < DAY * 2.0);
            if fresh {
                self.soc.hear(a.id, &Memory { when: now, act: Deed::Beast, by: 0, to: 0, place: town, feel: -0.6 * bad, sure: 1.0, from: 0, note: q.name.into() }, a.id);
            }
            a.feel("fear", (bad * 0.9 - brave * 0.3).clamp(0.05, 0.9));
            a.feel("surprise", 0.5);
            // the first to see it says so, and the others look
            if !self.near(a.pos, 12.0).any(|o| o.id != a.id && self.get(o.id).is_some_and(|l| l.say.is_some())) {
                self.utter_at(a, 0, &Topic::Beast(q.name.into(), 0), if d < 16.0 || comes { 1.0 } else { 0.6 });
            }
            for o in self.near(a.pos, 15.0).filter(|o| o.kind == Being::Person && o.id != a.id).map(|o| o.id).take(4).collect::<Vec<_>>() {
                self.mail.push((o, crate::life::stage::Msg::Look { at: s.eye, who: s.id, pull: 1.1 }));
            }
            a.chat = None;
            let armed = role.armed();
            a.react = if comes && grown && d < 7.0 && (armed || keeps) && brave > n.dread - 0.5 {
                React::Fight { foe: s.id, t: 0.0 }
            } else if comes || d < 6.0 + 12.0 * bad || !grown {
                React::Flee { from: s.pos, t: 7.0 + 5.0 * bad }
            } else {
                React::Gawk { at: s.eye, who: s.id, t: 2.4 }
            };
            return;
        }
        if busy {
            return;
        }
        // ---- a day's work
        if role == Role::Hunter && grown && owner == 0 && n.mass > 3.0 && n.way != Way::Fin && a.react.is_none() && !a.anchored && a.rng.chance(0.5) {
            // (with whatever shoots: a rifle, a load of shot, an arrow)
            if crate::life::fight::best_arm(self.soc.p(a.id), false).is_some_and(|b| b.1.flies) {
                a.react = React::Fight { foe: s.id, t: 0.01 };
                return;
            }
        }
        // ---- in somebody's field
        let robs = n.eats & CROP != 0 && self.plot_at(s.pos.x, s.pos.z).is_some_and(|p| p.crop > 0) || n.eats & (MIDDLING | LARGE) != 0 && n.meat() && n.dread <= 0.45 && self.herd.iter().any(|o| o.pen > 0.0 && (o.pos - s.pos).length() < 14.0);
        if robs && grown && (keeps || brave > 0.2) && d < 30.0 {
            self.shoo(a, s.pos, q.name);
            return;
        }
        // ---- and now and then there is nothing the matter at all
        if n.mass > 1.5 && d < 20.0 && a.react.is_none() && a.rng.chance(if n.mass > 60.0 || matches!(k, HERON | CRANE | EAGLE | OWL | FLAMINGO) { 0.35 } else { 0.10 }) {
            a.focus = Focus { at: s.eye, who: s.id, pull: 0.9, until: self.time + 3.0 };
            a.feel("joy", 0.08);
            if a.rng.chance(0.3) {
                self.utter(a, 0, &Topic::Beast(q.name.into(), 1));
            }
        }
    }

    /// Out of it! With both arms, and at a run.
    fn shoo(&mut self, a: &mut Live, at: Vec3, name: &str) {
        a.feel("anger", 0.35);
        self.utter_at(a, 0, &Topic::Beast(name.into(), 2), 0.7);
        self.noises.push(Noise { at: a.pos + (at - a.pos) * 0.5, loud: 17.0, by: a.id, dire: false, plea: Plea::None });
        if a.react.is_none() && !a.anchored {
            let d = at - a.pos;
            let to = at - d.normalize_or_zero() * 3.0;
            a.plan.push_front(Step::Go { to, ok: 2.5, pace: Pace::Run });
            a.t = 0.0;
        }
    }

    /// Somebody has been bitten. The town hears of it.
    pub(super) fn bitten(&mut self, who: Id, k: u8) {
        let now = self.soc.clock.t;
        let p = self.soc.p(who);
        if p.memory.iter().any(|m| m.act == Deed::Beast && m.to == who && now - m.when < DAY) {
            return;
        }
        let town = p.town;
        if self.soc.land.history.places.get(town as usize).is_none() {
            // there is nobody to tell
            return;
        }
        self.soc.deed(Deed::Beast, 0, who, town, None, kind(k).name.into());
    }
}
