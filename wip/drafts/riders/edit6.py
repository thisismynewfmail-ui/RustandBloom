# whoever has to agree: the places in the fight, the hand and the common ground
import sys
R=sys.argv[1]+'/rust/crates/'
def ed(f,*prs):
    p=R+f; t=open(p).read()
    for a,b in prs:
        n=t.count(a)
        if n!=1: print(f'!! {f}: {n} x {a[:90]!r}'); continue
        t=t.replace(a,b)
    open(p,'w').write(t)
ed('bloom_core/src/life/wield.rs',
 ("""    /// how many of `need` are in
    put: u8,
}
""","""    /// how many of `need` are in
    put: u8,
    /// whoever has been made into it will not, just now (`wrought::trigger`)
    pub wont: bool,
}
"""),
 ("""    /// in the middle of something else, or not up to speed yet
    Not,
}
""","""    /// in the middle of something else, or not up to speed yet
    Not,
    /// there is somebody in it who has to agree, and does not
    Wont,
}
"""),
 ("""        if f.action == Action::Spin && self.spin < 1.0 {
            return Pull::Not;
        }
        if self.load == 0 {""","""        if f.action == Action::Spin && self.spin < 1.0 {
            return Pull::Not;
        }
        if self.wont {
            return Pull::Wont;
        }
        if self.load == 0 {"""),
 ("""        a.wield.take(p, s.data as u16, 0.7 + 0.6 * hot);
""","""        a.wield.take(p, s.data as u16, 0.7 + 0.6 * hot);
        // (a hand that likes whoever draws it is there by itself)
        if self.soc.is_quick_with_it(&p, a.id) {
            a.wield.of *= 0.5;
        }
"""),
)
ed('bloom_core/src/life/fight.rs',
 ("""use super::wield::{Pull, Wield};
""","""use super::wield::{Pull, Wield};
use super::wrought::trigger::Would;
"""),
 ("""        let rest = if arm.pace > 0.3 { a.rng.range(0.05, 0.45) * (1.3 - skill) } else { 0.0 };
        let mut r = a.rng.fork("trigger");
""","""        let rest = if arm.pace > 0.3 { a.rng.range(0.05, 0.45) * (1.3 - skill) } else { 0.0 };
        // ---- whoever has been made into it has a say in it
        let her = a.wield.piece.and_then(|p| self.before_the_barrel(&p, a.id, a.eye() - Vec3::Y * 0.12, s.eye - Vec3::Y * 0.25 - a.eye(), true));
        a.wield.wont = her.is_some_and(|h| h.would != Would::Yes);
        let mut r = a.rng.fork("trigger");
"""),
 ("""                let wild = (4.6 * (1.0 - skill) * (1.0 + 0.7 * fear) + (1.0 - a.wield.sure) * 3.0) * wavers(c) * hasty + a.wield.heat * 1.6;
""","""                let wild = (4.6 * (1.0 - skill) * (1.0 + 0.7 * fear) + (1.0 - a.wield.sure) * 3.0) * wavers(c) * hasty * her.map_or(1.0, |h| h.sway) + a.wield.heat * 1.6;
                let arm = &her.map_or(*arm, |h| Arm { spread: arm.spread * h.shaky, ..*arm });
"""),
 ("""                self.discharge(a.id, arm, from, aim - from, wild, hot, charge);
                if arm.has(Trick::Whim) && a.rng.chance(0.03) {""","""                self.discharge(a.id, arm, from, aim - from, wild, hot, charge);
                if let Some(h) = &her {
                    self.it_has_gone_off(h, a.id);
                }
                if arm.has(Trick::Whim) && a.rng.chance(0.03) {"""),
 ("""            Pull::Not => {}
        }
        want
    }
""","""            Pull::Not => {}
            Pull::Wont => {
                // (again, then. And after that it is something heavy with a hand on it: `choose_arm`)
                (a.burst, a.aim) = (0, 0.0);
                a.cool = a.rng.range(1.3, 2.4);
                a.mull = a.mull.min(a.cool);
                if let Some(h) = &her {
                    self.she_refuses(h, a.id);
                }
            }
        }
        want
    }
"""),
 ("""                let mut r = a.rng.fork("thumb");
                a.wield.go_on(Do::Aim);
""","""                let mut r = a.rng.fork("thumb");
                a.wield.go_on(Do::Aim);
                // (a thumb does not close somebody else's hand)
                a.wield.wont = self.soc.has_to_agree(&p);
"""),
 ("""        let s = q.bag.slots[i].as_ref().expect("chosen from it");
        if none {
            self.draw(a, i);
            return;
        }
""","""        let s = q.bag.slots[i].as_ref().expect("chosen from it");
        // (one that has said no twice is no use to anybody for a while)
        if s.arms().is_some_and(|p| self.she_will_not_for(p.wrought, a.id)) {
            if a.wield.piece == s.arms() && !a.wield.busy() {
                a.wield.stow();
            }
            return;
        }
        if none {
            self.draw(a, i);
            return;
        }
"""),
 ("""        self.tell_blow(who, by, arm, part);
        // blood finds its way onto everything
""","""        self.tell_blow(who, by, arm, part);
        // (whoever has been made into a weapon goes by who has gone for whom; and remembers whom she has met)
        self.somebody_has_gone_for(by, who);
        if let Some(p) = arm.piece.filter(|p| self.soc.has_to_agree(p)) {
            self.she_has_hit(p.wrought, by, who, b.killed);
        }
        // blood finds its way onto everything
"""),
)
ed('bloom_core/src/life/awe.rs',
 ("""            let mut r = a.rng.fork("thumb");
            if a.wield.pull(&mut r, 0.5) == Pull::Bang {""","""            let mut r = a.rng.fork("thumb");
            a.wield.wont = self.soc.has_to_agree(&f.piece);
            if a.wield.pull(&mut r, 0.5) == Pull::Bang {"""),
)
ed('bloom_core/src/life/bolts.rs',
 ("""        let dir = dir.normalize_or(Vec3::NEG_Z);
        let mut k = k * (1.0 + 1.1 * charge);
""","""        let dir = dir.normalize_or(Vec3::NEG_Z);
        self.somebody_has_shot_past(by, from, dir, arm.reach);
        let mut k = k * (1.0 + 1.1 * charge);
"""),
)
ed('bloom_core/src/life/wrought/mod.rs',
 ("""pub mod given;
""","""pub mod given;
pub mod trigger;
"""),
 ("""//! * `ride.rs`: whoever has been made into two wheels;""","""//! * `trigger.rs`: whoever has been made into a weapon, and has to agree;
//! * `ride.rs`: whoever has been made into two wheels;"""),
 ("""#[cfg(test)]
mod ridden;
""","""#[cfg(test)]
mod ridden;
#[cfg(test)]
mod aimed;
"""),
)
ed('bloom_core/src/life/wrought/acts.rs',
 ("""    /// the world's clock, the last time that anybody looked about: when it has jumped, whoever plays has had their eyes shut
    pub(super) last: f64,
""","""    /// the world's clock, the last time that anybody looked about: when it has jumped, whoever plays has had their eyes shut
    pub(super) last: f64,
    /// what whoever has been made into a weapon has had before her (`trigger`), by number; and who has gone for whom, and when
    pub(super) eyes: FxHashMap<u32, super::trigger::Seen>,
    pub(super) struck: Vec<(Id, Id, f32)>,
"""),
)
ed('bloom_core/src/life/wrought/ride.rs',
 ("""            if self.soc.p(who).body.conscious() { self.she_says(who, to, text, loud) }
""","""            if !self.soc.p(who).body.conscious() { continue }
            // (whoever is in something that is carried is nowhere to be seen, and is heard all the same)
            let inside = self.soc.p(who).droid.as_deref().and_then(|d| if let Berth::Wrought(no) = d.berth { Some(no) } else { None });
            match inside.and_then(|no| self.where_is_it(no)) { Some((at, by)) => self.is_heard(who, by, at, text, loud), None => self.she_says(who, to, text, loud) }
"""),
)
ed('bloom_core/src/life/stage.rs',
 ("""    fn glance(&mut self) {""","""    pub(super) fn glance(&mut self) {"""),
)
