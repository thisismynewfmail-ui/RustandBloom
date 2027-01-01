//! Violence, and the ways people avoid it.
//!
//! Who has a weapon uses it as that weapon is used: a rifle from across the street and from behind the sights, a
//! shotgun from the other side of the room, a blade from as near as one dares. Who has one they do not
//! understand turns it over, pulls at things, and in the end hits somebody with it.

use super::arms::best_slot;
use super::bolts::{down_the, part_at};
use super::item::{self, *};
use super::live::*;
use super::med::{Blow, Hit, Part};
use super::person::{Id, *};
use super::space;
use super::stage::*;
use super::talk::{Say, Topic};
use super::wield::{Pull, Wield};
use crate::droid::Go;
use crate::anim::clip::Act;
use crate::anim::reel::Reel;
use crate::anim::wield::Do;
use crate::body::wardrobe::Slot;
use crate::rng::Rng;
use crate::world::chunk::Reader;
use bloom_arms::mech::Swing;
use glam::Vec3;

/// Coins for each point somebody is wanted for.
pub(super) const FINE: f32 = 1.5;

/// Protection over a part, 0..1, from what someone is wearing.
pub fn armour(p: &Person, part: Part) -> f32 {
    let slots: &[Slot] = match part.region() {
        0 => &[Slot::Hat, Slot::Face],
        1 => &[Slot::OuterTop, Slot::Jacket],
        2 | 3 => &[Slot::Jacket, Slot::Hands, Slot::OuterTop],
        _ => &[Slot::OuterBottom, Slot::FeetOuter],
    };
    // (what was somebody's back has a number of its own, and covers what it covers)
    slots.iter().filter_map(|s| p.wear.get(*s)).map(|g| if g.wrought != 0 { super::wrought::helps::covers(g, part) } else { g.def().armor * (1.15 - 0.15 * g.quality as f32) }).fold(0.0, f32::max)
}

/// The best thing to hand for hurting someone, or for stopping them.
pub fn best_arm(p: &Person, gentle: bool) -> Option<(u16, Arm)> {
    let s = p.bag.slots[best_slot(p, 6.0, gentle)?].as_ref()?;
    Some((s.id, s.arm()?))
}

/// How near is too near to use one, and from how far off anybody would try.
fn comfort(c: Class) -> (f32, f32) {
    match c {
        Class::Pistol | Class::Revolver | Class::Ray => (3.0, 22.0),
        Class::Smg => (3.5, 20.0),
        Class::Carbine => (6.0, 38.0),
        Class::Rifle => (8.0, 48.0),
        Class::Long | Class::Rail => (12.0, 70.0),
        Class::Shotgun | Class::Scatter => (2.4, 13.0),
        Class::Rotary => (5.0, 34.0),
        Class::Thumper => (9.0, 34.0),
        Class::Arc => (2.4, 9.0),
        Class::Flamer => (2.2, 7.0),
        Class::Emitter => (4.0, 18.0),
        Class::Bow | Class::Crossbow => (6.0, 34.0),
        _ => (0.0, 0.0),
    }
}
/// How much of an unsteady hand gets as far as the target: a stock, a long barrel and something to look through take
/// most of it out.
fn wavers(c: Class) -> f32 {
    match c {
        Class::Rotary => 1.25,
        Class::Pistol | Class::Revolver => 1.1,
        Class::Ray | Class::Smg | Class::Flamer => 1.0,
        Class::Scatter | Class::Thumper | Class::Arc | Class::Emitter | Class::Bow => 0.8,
        Class::Shotgun | Class::Carbine => 0.72,
        Class::Crossbow | Class::Rifle => 0.55,
        Class::Rail => 0.40,
        Class::Long => 0.32,
        _ => 1.0,
    }
}
/// Which way to send something so that it comes down at `to` (from here): its speed, and how fast it falls.
fn lob(to: Vec3, speed: f32, fall: f32) -> Vec3 {
    let far = Vec3::new(to.x, 0.0, to.z).length();
    if speed <= 0.0 || fall <= 0.0 || far < 1.0 {
        return to;
    }
    let v = speed * speed;
    let under = v * v - fall * (fall * far * far + 2.0 * to.y * v);
    // (out of reach: as far as it will go)
    let slope = if under > 0.0 { (v - under.sqrt()) / (fall * far) } else { 1.0 };
    Vec3::new(to.x, slope * far, to.z)
}
/// How long they hold the trigger: shots at a time.
fn burst(c: Class) -> (i32, i32) {
    match c {
        Class::Smg => (4, 9),
        Class::Carbine => (2, 5),
        Class::Rotary => (12, 34),
        Class::Arc | Class::Emitter => (6, 14),
        Class::Flamer => (8, 18),
        _ => (1, 1),
    }
}
/// What a blow of each kind goes for: from how high up to how low down, and which side of them it comes in from
/// (their own right is positive; most people hit with the right hand).
fn goes_for(s: Swing) -> (f32, f32, f32) {
    match s {
        Swing::Down => (0.56, 0.86, -0.45),
        Swing::Back => (0.48, 0.80, 0.45),
        Swing::Across => (0.50, 0.76, -0.55),
        Swing::Over => (0.70, 0.97, 0.0),
        Swing::Thrust => (0.46, 0.76, 0.0),
        Swing::Low => (0.06, 0.34, -0.2),
        Swing::Lash => (0.28, 0.88, -0.3),
        Swing::Butt => (0.70, 0.92, -0.2),
    }
}
/// The sound of it arriving in somebody.
fn thud(how: How) -> &'static str {
    match how {
        How::Shock => "arm.touch",
        How::Edge | How::Point => "slash",
        How::Blunt | How::Club | How::Force => "thud",
        How::Crush => "arm.crunch",
        How::Whip => "arm.lash",
        How::Fire | How::Plasma | How::Beam => "arm.burn",
        How::Cold => "arm.freeze",
        How::Acid => "arm.fizz",
        How::Sonic => "arm.hum",
        _ => "flesh",
    }
}
/// What somebody died of, in the words of whoever writes it down.
fn died_of(how: How, c: Option<Class>) -> &'static str {
    match (how, c) {
        (How::Gun | How::Heavy, _) => "a gunshot",
        (How::Shot, _) => "a load of shot",
        (How::Bow, _) => "an arrow",
        (How::Edge | How::Point, _) => "a blade",
        (How::Shock, _) => "the current",
        (How::Whip, _) => "a whipping",
        (How::Fire, _) => "burning",
        (How::Cold, _) => "the cold out of a barrel",
        (How::Acid, _) => "acid",
        (How::Plasma | How::Beam, _) => "a weapon nobody could name",
        (How::Sonic, _) => "a sound",
        (How::Toxin, _) => "venom",
        (How::Blast, _) => "an explosion",
        (How::Club | How::Crush | How::Blunt | How::Force, _) => "a beating",
    }
}
/// For how long after it nothing can be done, seconds.
pub(super) fn stunned(how: How, part: Part, b: &Blow) -> f32 {
    let limb = part.is_limb();
    let d = b.depth;
    match how {
        How::Shock => if limb { 0.75 + d } else { 1.5 + 2.0 * d },
        How::Gun | How::Bow | How::Plasma | How::Beam | How::Toxin => 0.30 + 0.6 * d,
        How::Heavy | How::Shot => 0.55 + 0.9 * d,
        How::Blunt | How::Club | How::Crush => if part.region() == 0 { 0.6 + 2.6 * d } else if b.winded { 1.1 + d } else { 0.35 + 0.7 * d },
        How::Whip => 0.45 + 0.5 * d,
        How::Fire | How::Acid => 0.35,
        How::Cold => 0.6 + d,
        How::Sonic => 1.0 + 1.5 * d,
        How::Force => 0.7 + d,
        How::Blast => 1.2 + 1.6 * d,
        How::Edge | How::Point => 0.28 + 0.6 * d,
    }
}

impl Stage {
    /// One step of a fight or an arrest. Returns where the feet want to go.
    pub fn fight(&mut self, a: &mut Live, foe: Id, t: f32, dt: f32, arrest: bool) -> Vec3 {
        let mut want = Vec3::ZERO;
        let Some(s) = self.shade(foe).copied() else {
            self.stand_down(a);
            return want;
        };
        if !self.soc.may_strike(a.id, foe) {
            // (something in there has hold of the arm before it has been lifted)
            self.stand_down(a);
            return want;
        }
        let me = self.soc.p_mut(a.id).pheno();
        let now = self.soc.clock.t;
        let q = self.soc.p(a.id);
        let (plight, muscle) = (q.body.plight(), q.muscle);
        let grown = q.adult(&self.soc.clock);
        let d = s.pos - a.pos;
        let dist = d.length();
        // enough is enough; and what is being pointed at one has a say in it
        let awe = s.arm.filter(|g| g.what.raised()).map_or(0.0, |g| { let f = g.piece.facts(); 0.45 * q.flinches(&f, now) + if q.sees_weapon(&f) { 0.10 * f.dire } else { 0.0 } });
        let nerve = 0.55 + 0.18 * me.temper.aggro + 0.15 * me.temper.self_control - 0.18 * me.temper.neuro + if q.role.armed() { 0.25 } else { 0.0 } - awe;
        // (nor does anybody take in the dead, or somebody else's prisoner)
        let settled = arrest && !super::beast::is_beast(foe) && (!self.soc.p(foe).alive() || !s.drawn && self.soc.holds_against(a.id, foe) <= 0.0);
        if plight > nerve || (s.down && !arrest) || settled || !grown || t > 60.0 {
            let run = plight > nerve;
            self.stand_down(a);
            if run {
                a.react = if dist < 3.0 && a.rng.chance(0.5) { React::Yield { to: foe, t: 5.0 } } else { React::Flee { from: s.pos, t: 12.0 } };
                self.utter(a, foe, &if dist < 3.0 { Topic::Yield } else { Topic::Fear });
            }
            return want;
        }
        let yields = matches!(self.get(foe).map(|f| f.react), Some(React::Yield { .. })) || s.down;
        if arrest && (yields || foe == PLAYER && !s.drawn && t > 0.5) && dist < 1.8 {
            self.take_in(a, foe);
            return want;
        }
        if t <= 0.0 && a.say.is_none() {
            self.utter(a, foe, &if arrest { Topic::Halt } else { Topic::Threat });
        }
        a.focus = Focus { at: s.eye, who: foe, pull: 2.0, until: self.time + 0.3 };
        self.turn(a, yaw_of(d), dt * 1.6);
        self.choose_arm(a, dist, arrest, dt);
        if arrest && yields {
            // their hands are up, or they are on the ground: nobody shoots at that. It is kept on them, and one goes and
            // takes them by the arm
            a.calm = 0.0;
            (a.aim, a.burst) = (0.0, 0);
            a.wield.at = Some(s.eye - Vec3::Y * 0.4);
            if a.wield.ready() {
                a.wield.go_on(if a.wield.class().is_some_and(Class::flies) { Do::Aim } else { Do::Ready });
            }
            match self.go(a, s.pos, 0.9, Pace::Run, dt) {
                Reach::Going(v) => want = v,
                Reach::There => {}
                Reach::Cannot => {
                    self.stand_down(a);
                    return want;
                }
            }
            if let React::Arrest { t, .. } = &mut a.react {
                *t += dt;
            }
            return want;
        }
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let clear = dist < 2.0 || space::sight(&mut r, a.eye(), s.eye - Vec3::Y * 0.4) > 0.4;
        let arm = self.arm_in_hand(a, muscle);
        let shooter = arm.flies && a.wield.piece.is_some();
        let know = a.wield.facts().map_or(1.0, |f| self.soc.p(a.id).know(&f));
        a.calm = 0.0;
        if shooter && (know > 0.22 || a.wield.shots > 0) && !(dist < 1.7 && arm.class().is_some_and(Class::is_long)) {
            want = self.shoot_it_out(a, &s, &arm, dist, clear, know, dt);
        } else if shooter && know <= 0.22 && !a.wield.busy() && a.fumble < 1.0 {
            // which end does it come out of?
            want = self.fumble(a, &s, &arm, know, dt);
        } else {
            want = self.close_in(a, &s, &arm, dist, clear, arrest, dt, want);
        }
        // still at it
        match &mut a.react {
            React::Fight { t, .. } | React::Arrest { t, .. } => *t += dt,
            _ => {}
        }
        want
    }

    /// The numbers of whatever is in their hand; their fists, if there is nothing.
    pub(super) fn arm_in_hand(&self, a: &Live, muscle: f32) -> Arm {
        let q = self.soc.p(a.id);
        let bare = Arm { damage: 9.0 + 9.0 * muscle, ..Arm::BARE };
        let bare = q.droid.as_ref().map_or(bare, |d| d.fists(bare));
        let Some(p) = a.wield.piece else { return bare };
        q.bag.slots.iter().flatten().find(|s| s.arms() == Some(p)).and_then(|s| s.arm()).unwrap_or(bare)
    }

    /// Is what they have in their hand the thing for this? It is thought about now and then, not all the time.
    fn choose_arm(&mut self, a: &mut Live, dist: f32, gentle: bool, dt: f32) {
        a.mull -= dt;
        let none = a.wield.piece.is_none();
        if a.mull > 0.0 && !none || a.wield.busy() {
            return;
        }
        a.mull = a.rng.range(1.2, 2.6);
        let q = self.soc.p(a.id);
        let Some(i) = best_slot(q, dist, gentle) else {
            // nothing that is any use. What is in the hand is dropped, or put away
            if a.wield.piece.is_some_and(|p| p.class.flies()) && a.wield.load == 0 {
                a.wield.stow();
            }
            return;
        };
        let s = q.bag.slots[i].as_ref().expect("chosen from it");
        if none {
            self.draw(a, i);
            return;
        }
        let (Some(p), Some(mine)) = (s.arms(), a.wield.facts()) else { return };
        if a.wield.piece == Some(p) {
            return;
        }
        // (changing over takes time one may not have: it has to be a good deal better)
        let dry = mine.piece.class.flies() && a.wield.load == 0 && q.bag.count(feed(mine.piece.class)) == 0;
        let v = |s: &Stack| q.trusts(&s.arm().expect("a weapon"), &s.facts().expect("a weapon"), dist, gentle);
        let have = q.bag.slots.iter().flatten().find(|s| s.arms() == a.wield.piece).map_or(0.0, v);
        if dry || v(s) > have * 1.5 + 8.0 && dist > 3.0 {
            a.wield.stow();
        }
    }

    /// From a distance.
    #[allow(clippy::too_many_arguments)]
    fn shoot_it_out(&mut self, a: &mut Live, s: &Shade, arm: &Arm, dist: f32, clear: bool, know: f32, dt: f32) -> Vec3 {
        let mut want = Vec3::ZERO;
        let c = arm.class().expect("somebody made it");
        let d = s.pos - a.pos;
        let (near, far) = comfort(c);
        let far = far.min(arm.reach * 0.9);
        let me = self.soc.p_mut(a.id).pheno();
        let q = self.soc.p(a.id);
        let (skill, arms, fear) = (q.skill(Skill::Aim), q.body.arms(), a.heat.fear);
        let moving = Vec3::new(a.vel.x, 0.0, a.vel.z).length();
        a.wield.sure = (0.28 + 0.50 * skill + 0.22 * know - 0.30 * fear * me.temper.neuro - 0.25 * (1.0 - arms[1]) - 0.05 * moving - 0.2 * self.soc.p(a.id).body.pain.min(1.0)).clamp(0.05, 1.0);
        a.wield.at = Some(s.eye - Vec3::Y * 0.35);
        a.tgt = a.wield.at;
        let side = if (self.time * 0.4 + a.id as f32).sin() > 0.0 { 1.0 } else { -1.0 };
        let round = Vec3::new(-d.z, 0.0, d.x).normalize_or_zero() * side;
        // nobody shoots through their friends
        let line = self.first_body(a.eye() - Vec3::Y * 0.2, (s.eye - Vec3::Y * 0.4 - a.eye()).normalize_or(Vec3::NEG_Z), dist, &[a.id]).is_none_or(|h| h.1.id == s.id);
        let loading = matches!(a.wield.what, Do::Load | Do::Clear);
        if loading {
            // out of the way, and as small as possible
            want = if dist < 9.0 { -d.normalize_or_zero() * 1.5 + round * 0.6 } else { round * 0.7 };
        } else if !clear || dist > far {
            match self.go(a, s.pos, far * 0.7, Pace::Run, dt) {
                Reach::Going(v) => want = v,
                Reach::There => {}
                Reach::Cannot => {
                    self.stand_down(a);
                    return want;
                }
            }
            a.aim = 0.0;
        } else if dist < near {
            want = -d.normalize_or_zero() * 2.2 + round * 0.8;
        } else if !line {
            want = round * 1.8;
        } else if a.cool > 0.35 {
            // not standing where one was
            want = round * 1.1;
        }
        if !clear || a.wield.busy() || dist > far + 0.6 {
            if a.wield.ready() && a.wield.what != Do::Ready {
                a.wield.go_on(Do::Ready);
            }
            return want;
        }
        // ---- up, on them, and wait for it
        let bow = a.wield.facts().is_some_and(|f| f.action == Action::Draw);
        if a.wield.load == 0 {
            self.load_it(a, arm, know);
            return want;
        }
        if a.wield.jammed {
            a.wield.unjam(0.3 * skill + 0.7 * know);
            return want;
        }
        let spun = a.wield.facts().is_some_and(|f| f.action == Action::Spin);
        a.wield.go_on(if bow || spun { Do::Charge } else { Do::Aim });
        a.aim += dt;
        if bow {
            a.wield.charge = (a.wield.charge + dt * (0.9 + 0.5 * skill)).min(1.0);
        }
        if spun {
            a.wield.spin = (a.wield.spin + dt * 1.5).min(1.0);
        }
        // the longer one looks the better it goes; the frightened do not look
        let steady = (0.30 + 0.85 * (1.0 - skill) + if c.is_long() { 0.25 } else { 0.0 }) * (1.0 - 0.45 * fear) * if a.burst > 0 { 0.0 } else { 1.0 };
        if a.aim < steady || a.cool > 0.0 || !line || bow && a.wield.charge < 0.98 {
            return want;
        }
        let (lo, hi) = burst(c);
        if a.burst == 0 {
            a.burst = a.rng.int(lo, hi) as u8;
        }
        let rest = if arm.pace > 0.3 { a.rng.range(0.05, 0.45) * (1.3 - skill) } else { 0.0 };
        let mut r = a.rng.fork("trigger");
        match a.wield.pull(&mut r, rest) {
            Pull::Bang => {
                a.burst -= 1;
                if a.burst == 0 {
                    a.cool = if hi > 1 { a.rng.range(0.45, 1.2) } else { a.rng.range(0.05, 0.3) };
                    a.aim = if hi > 1 { 0.0 } else { steady * 0.6 };
                }
                let lead = if arm.speed > 0.0 { dist / arm.speed } else { 0.04 };
                let aim = s.eye - Vec3::Y * (0.30 + 0.25 * a.rng.f32()) + s.vel * lead * (0.3 + 0.7 * skill);
                let from = a.eye() - Vec3::Y * 0.12 + dir_of(a.yaw) * 0.45;
                // what falls on its way has to be sent up a little
                let aim = from + lob(aim - from, arm.speed, super::bolts::weighs(arm.how, arm.class()));
                // (and taking one's time helps)
                let hasty = 1.25 - 0.35 * (a.aim - steady).clamp(0.0, 1.0);
                let wild = (4.6 * (1.0 - skill) * (1.0 + 0.7 * fear) + (1.0 - a.wield.sure) * 3.0) * wavers(c) * hasty + a.wield.heat * 1.6;
                let charge = if bow { 0.0 } else { a.wield.charge };
                let hot = if arm.has(Trick::Heat) { 1.0 + 0.5 * a.wield.heat } else { 1.0 };
                self.discharge(a.id, arm, from, aim - from, wild, hot, charge);
                if arm.has(Trick::Whim) && a.rng.chance(0.03) {
                    self.goes_wrong(a, arm);
                }
                a.wield.charge = 0.0;
                if let Some(p) = arm.piece {
                    let q = self.soc.p_mut(a.id);
                    q.lore.learn(&p, 0.012);
                    q.practise(Skill::Aim, 0.10);
                }
                self.tell_bag(a);
            }
            Pull::Click => self.load_it(a, arm, know),
            Pull::Jam => {
                a.burst = 0;
                self.events.push(Event::Sound { name: "arm.dry", at: a.eye(), loud: 0.6 });
                if a.say.is_none() && a.rng.chance(0.5) {
                    self.utter(a, s.id, &Topic::Arms(Say::Jam, String::new()));
                }
                a.wield.unjam(0.3 * skill + 0.7 * know);
            }
            Pull::Not => {}
        }
        want
    }

    /// Nothing left in it: is there more?
    fn load_it(&mut self, a: &mut Live, arm: &Arm, know: f32) {
        let have = self.soc.p(a.id).bag.count(arm.ammo) as u16;
        let deft = (0.4 * self.soc.p(a.id).skill(Skill::Aim) + 0.6 * know - 0.4 * a.heat.fear).clamp(0.0, 1.0);
        if have == 0 || !a.wield.reload(have, deft) {
            // (then it is a stick)
            a.mull = 0.0;
            a.fumble = 2.0;
            return;
        }
        a.burst = 0;
        a.aim = 0.0;
        if a.say.is_none() && arm.how != How::Bow && a.rng.chance(0.18) {
            self.utter(a, 0, &Topic::Arms(Say::Dry, String::new()));
        }
    }

    /// In the hands of somebody who does not know what it is.
    fn fumble(&mut self, a: &mut Live, s: &Shade, arm: &Arm, know: f32, dt: f32) -> Vec3 {
        if a.wield.what != Do::Puzzle {
            a.wield.begin(Do::Puzzle, 0.0);
            a.fumble = a.fumble.min(0.0) - a.rng.range(1.8, 3.6);
            if a.say.is_none() {
                self.utter(a, 0, &Topic::Arms(Say::Puzzle, String::new()));
            }
        }
        a.fumble += dt;
        let d = s.pos - a.pos;
        if a.fumble >= 0.0 {
            let p = arm.piece.expect("somebody made it");
            self.soc.p_mut(a.id).lore.learn(&p, 0.06);
            // something moves under the thumb
            if a.wield.load > 0 && a.rng.chance(0.25 + know) {
                let mut r = a.rng.fork("thumb");
                a.wield.go_on(Do::Aim);
                if a.wield.pull(&mut r, 0.4) == Pull::Bang {
                    let from = a.eye() - Vec3::Y * 0.12 + dir_of(a.yaw) * 0.45;
                    // which way it was pointing is anybody's guess
                    let wild = d.normalize_or(Vec3::NEG_Z) + Vec3::new(a.rng.gauss() * 0.4, a.rng.gauss() * 0.3, a.rng.gauss() * 0.4);
                    self.discharge(a.id, arm, from, wild, 12.0, 1.0, 0.0);
                    a.feel("surprise", 0.9);
                    self.utter(a, 0, &Topic::Arms(Say::Oops, String::new()));
                    self.soc.p_mut(a.id).lore.learn(&p, 0.35);
                    self.tell_bag(a);
                    a.fumble = -0.6;
                    return Vec3::ZERO;
                }
            }
            // no. It is heavy, though, and has a hard end
            a.fumble = 2.0;
            a.wield.go_on(Do::Ready);
        }
        if d.length() < 6.0 { -d.normalize_or_zero() * 1.6 } else { Vec3::ZERO }
    }

    /// Hand to hand.
    #[allow(clippy::too_many_arguments)]
    fn close_in(&mut self, a: &mut Live, s: &Shade, arm: &Arm, dist: f32, clear: bool, arrest: bool, dt: f32, mut want: Vec3) -> Vec3 {
        let d = s.pos - a.pos;
        let q = self.soc.p(a.id);
        let (skill, arms, wits, muscle) = (q.skill(Skill::Fight), q.body.arms(), q.body.wits, q.muscle);
        let gun = arm.flies && a.wield.piece.is_some();
        let reach = if gun { 1.5 } else { arm.reach };
        let far = reach * 0.82 + 0.2;
        a.wield.at = Some(s.eye - Vec3::Y * 0.4);
        a.wield.sure = (0.5 + 0.5 * skill - 0.3 * a.heat.fear).clamp(0.1, 1.0);
        if !clear || dist > far {
            match self.go(a, s.pos, 0.9, Pace::Run, dt) {
                Reach::Going(v) => want = v,
                Reach::There => {}
                Reach::Cannot => {
                    self.stand_down(a);
                    return want;
                }
            }
        } else if a.cool > 0.0 {
            // circle, never standing where one was
            let side = if (self.time * 0.4 + a.id as f32).sin() > 0.0 { 1.0 } else { -1.0 };
            want = Vec3::new(-d.z, 0.0, d.x).normalize_or_zero() * side * 1.1;
        }
        let armed = a.wield.piece.is_some();
        if armed && a.wield.busy() {
            return want;
        }
        let hum = arm.how == How::Shock && a.wield.load > 0 && !gun;
        // (one of plate that has no arms left has its weight)
        if clear && dist <= far + 0.4 && (arms[1].max(arms[0]) > 0.15 || self.soc.p(a.id).made()) && wits > 0.3 && a.cool <= 0.0 {
            if hum && arrest && a.wield.what != Do::Warn && a.warned < 1 {
                // shown it first. Most people have seen one used
                a.warned += 1;
                a.wield.begin(Do::Warn, 0.9);
                a.wield.charge = 0.6;
                a.cool = 1.0;
                if a.say.is_none() {
                    self.utter(a, s.id, &Topic::Arms(Say::Warn, arm.piece.map_or(String::new(), |p| p.class.name().into())));
                }
                self.events.push(Event::Sound { name: "arm.spit", at: a.eye(), loud: 0.7 });
                return want;
            }
            a.cool = arm.pace * a.rng.range(1.1, 1.9);
            if armed {
                if hum {
                    a.wield.charge = a.rng.range(0.0, 0.7);
                }
                a.wield.swing(0.8 + 0.4 * skill);
                self.events.push(Event::Sound { name: if arm.class().is_some_and(|c| c.base().weight > 1.9) { "arm.heave" } else { "swish" }, at: a.pos + Vec3::Y, loud: 0.35 });
            } else {
                // fists, and now and then a boot
                let kick = if self.soc.p(a.id).made() { a.hands == 0 } else { a.rng.chance(0.25) };
                a.act = if kick && a.go != Go::Walk { Act::None } else if kick { Act::Kick } else { Act::Punch };
                let dodge = 0.10 + 0.35 * self.soc.p(s.id).skill(Skill::Fight) * (s.vel.length() > 0.5) as u8 as f32;
                if a.rng.chance(0.55 + 0.4 * skill - dodge) {
                    let h = if kick { a.rng.range(0.08, 0.5) } else { a.rng.normal(0.76, 0.12).clamp(0.4, 0.96) };
                    let k = 0.75 + 0.5 * muscle + 0.3 * skill;
                    let side = a.rng.range(-0.8, 0.8);
                    // (whoever has stepped between has it)
                    let who = self.shielded(s.id, a.pos).map_or(s.id, |q| q.id);
                    self.wound(who, a.id, h, side, arm, k, d.normalize_or_zero());
                } else {
                    self.events.push(Event::Sound { name: "swish", at: a.pos + Vec3::Y, loud: 0.4 });
                }
            }
            self.soc.p_mut(a.id).practise(Skill::Fight, 0.15);
        } else if armed {
            // up between them and whatever is coming
            let coming = s.arm.is_some_and(|g| matches!(g.what, Do::Swing(_))) && dist < 3.2;
            a.wield.go_on(if coming && !gun && a.rng.chance(0.25 + 0.6 * skill) { Do::Block } else if a.wield.what == Do::Block && coming { Do::Block } else { Do::Ready });
        } else {
            a.act = if a.cool > 0.0 && a.cool >= arm.pace * 0.55 { a.act } else { Act::Guard };
        }
        want
    }

    /// The blow somebody has been swinging arrives: in whoever is still there.
    pub(super) fn swung(&mut self, a: &mut Live, s: Swing) {
        let muscle = self.soc.p(a.id).muscle;
        let arm = self.arm_in_hand(a, muscle);
        // (whoever has taken up the quarrel of the one they go about with has their eyes on them)
        let foe = match a.react { React::Fight { foe, .. } => foe, React::Arrest { who, .. } => who, _ => a.focus.who };
        let skill = self.soc.p(a.id).skill(Skill::Fight);
        let charge = a.wield.charge;
        let k = (0.75 + 0.5 * muscle + 0.3 * skill) * (1.0 - (arm.brawn - muscle).max(0.0) * 0.6);
        let gun = arm.flies;
        let arm = if gun { butt(&arm) } else { arm };
        let foe = self.shielded(foe, a.pos).map_or(foe, |q| q.id);
        let v = self.in_the_way(a.id, a.pos, dir_of(a.yaw), arm.reach, foe, &arm, s);
        if let Some(p) = a.wield.piece.filter(|p| p.wrought != 0) { self.it_cracks(a.id, a.pos, &p) }
        if v.is_empty() {
            return;
        }
        let mut hit = false;
        for (n, q) in v.into_iter().enumerate() {
            let dodge = 0.10 + 0.35 * self.soc.p(q.id).skill(Skill::Fight) * (q.vel.length() > 0.5) as u8 as f32;
            if !a.rng.chance(0.62 + 0.35 * skill - dodge) {
                continue;
            }
            let (lo, hi, from) = goes_for(s);
            let h = a.rng.range(lo, hi);
            let side = (from + a.rng.range(-0.45, 0.45)).clamp(-1.0, 1.0);
            let d = (q.pos - a.pos).normalize_or(dir_of(a.yaw));
            self.strike_with(a.id, &mut a.wield, q.id, h, side, &arm, k * 0.75f32.powi(n as i32), d, charge);
            hit = true;
        }
        if hit {
            if let Some(p) = a.wield.piece {
                self.soc.p_mut(a.id).lore.learn(&p, 0.01);
            }
        }
    }
    /// Who a blow could land on: the one it is meant for first, and whoever else is in the way of a wide one.
    #[allow(clippy::too_many_arguments)]
    pub fn in_the_way(&self, by: Id, at: Vec3, dir: Vec3, reach: f32, foe: Id, arm: &Arm, s: Swing) -> Vec<Shade> {
        let mut v: Vec<(f32, Shade)> = self
            .near(at, reach + 1.2)
            .filter(|q| q.id != by)
            .filter_map(|q| {
                // (a head in a lamp is over there and up there, whatever stands under it)
                let d = if q.head { Vec3::new(q.eye.x, if q.kept { q.eye.y - 1.0 } else { q.pos.y }, q.eye.z) } else { q.pos } - at;
                let far = Vec3::new(d.x, 0.0, d.z).length() - q.wide;
                let ahead = Vec3::new(d.x, 0.0, d.z).normalize_or(dir).dot(dir);
                (far < reach && d.y.abs() < 2.0 && ahead > if q.id == foe { 0.3 } else { 0.72 }).then_some((far - if q.id == foe { 10.0 } else { 0.0 }, *q))
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wide = arm.has(Trick::Sweep) || matches!(s, Swing::Across) && arm.reach > 2.2;
        v.truncate(if wide { 4 } else { 1 });
        v.into_iter().map(|q| q.1).collect()
    }
    /// A weapon held in the hand touches somebody. What hums gives them some of what is in it.
    #[allow(clippy::too_many_arguments)]
    pub fn strike_with(&mut self, by: Id, w: &mut Wield, who: Id, h: f32, side: f32, arm: &Arm, k: f32, dir: Vec3, charge: f32) {
        let mut arm = *arm;
        let mut k = k;
        if arm.how == How::Shock && arm.load > 0 {
            if w.load == 0 {
                // flat: it is a stick with two nails in it
                arm = Arm { how: How::Blunt, damage: 9.0, extra: None, ..arm };
            } else {
                w.load = w.load.saturating_sub(1 + (charge * 4.0) as u16);
                k *= 1.0 + 1.6 * charge;
                w.shots += 1;
            }
        }
        if arm.has(Trick::Heat) {
            w.warm(0.12);
            k *= 1.0 + 0.4 * w.heat;
        }
        if arm.how.bleeds() {
            w.blood = (w.blood + 0.14).min(1.0);
        }
        self.wound(who, by, h, side, &arm, k, dir);
        if let Some(p) = w.piece.filter(|p| p.wrought != 0) { self.it_has_what_they_held(by, who, &p) }
    }
    /// A weapon with a mind of its own does something nobody asked it to.
    fn goes_wrong(&mut self, a: &mut Live, arm: &Arm) {
        self.events.push(Event::Sound { name: "arm.catch", at: a.eye(), loud: 0.8 });
        let at = a.eye() - Vec3::Y * 0.3 + dir_of(a.yaw) * 0.5;
        self.events.push(Event::Burst { at, how: How::Fire, size: 0.5 });
        self.soc.p_mut(a.id).suffer(&Hit { part: Part::HandR, how: How::Fire, power: 5.0, cover: 0.2, place: None, touch: true }, &mut a.rng);
        a.wield.jammed = true;
        a.feel("surprise", 0.8);
        let _ = arm;
    }

    pub fn stand_down(&mut self, a: &mut Live) {
        a.react = React::None;
        a.act = Act::None;
        a.tgt = None;
        a.wield.at = None;
        a.wield.charge = 0.0;
        // (it is put away when they have calmed down, and not before)
        if a.wield.ready() {
            a.wield.go_on(Do::Ready);
        } else if a.wield.piece.is_none() {
            a.hold = [0; 2];
        }
        a.drawn = a.wield.piece.is_some();
        (a.aim, a.burst, a.warned, a.fumble) = (0.0, 0, 0, 0.0);
        a.halt();
    }

    /// What it would cost the player to be taken by the arm just now.
    pub fn bounty(&self) -> f32 {
        self.fine(PLAYER)
    }
    /// And what it would cost anybody else.
    pub fn fine(&self, id: Id) -> f32 {
        self.soc.p(id).wanted * FINE
    }

    /// Taken by the arm: a fine if they can pay, a cell if they cannot.
    fn take_in(&mut self, a: &mut Live, who: Id) {
        if self.takes_one_in(a, who) {
            // (it belongs to somebody, and that is who will hear of it; or it was not that one at all: `custody`)
            return;
        }
        let town = self.soc.p(a.id).town;
        let known = self.soc.holds_against(a.id, who);
        let q = self.soc.p_mut(who);
        let fine = q.wanted.max(known) * FINE;
        let paid = fine.min(q.coins);
        q.coins -= paid;
        let owed = fine - paid;
        self.soc.settle_up(who);
        self.soc.towns[town as usize].treasury += paid;
        self.soc.deed(Deed::Arrested, a.id, who, town, None, String::new());
        if who == PLAYER {
            if owed > 0.5 {
                let hours = (6.0 + owed * 1.5).min(24.0);
                self.toast(super::tidings::Tone::Warn, format!("Arrested. They took {paid:.0} coins, and will have {hours:.0} hours of your life for the rest."));
                self.events.push(Event::Jailed { hours });
            } else {
                self.toast(super::tidings::Tone::Warn, format!("Arrested and fined {paid:.0} coins."));
            }
        } else {
            let hours = 6.0 + owed * 1.5;
            let cell = self.cell(town);
            if let Some(b) = self.get_mut(who) {
                b.react = React::None;
                b.act = Act::None;
                b.drawn = false;
                if let Some(c) = cell {
                    b.plan.clear();
                    b.halt();
                    b.plan.push_back(Step::Go { to: c, ok: 1.5, pace: Pace::Walk });
                    b.plan.push_back(Step::Stay(Stay::Seat));
                }
            }
            let until = self.soc.clock.t + hours as f64 * 60.0;
            if let Some(e) = &mut self.soc.errands[who as usize] {
                e.until = until;
                e.why = "behind bars".into();
            }
        }
        self.soc.p_mut(a.id).practise(Skill::Fight, 0.5);
        self.stand_down(a);
    }
    fn cell(&self, town: u16) -> Option<Vec3> {
        let t = &self.soc.land.towns[town as usize];
        t.lots.iter().flat_map(|l| &l.spots).find(|s| matches!(s.room, "cell" | "cells")).map(|s| Vec3::from(s.at))
    }

    /// A blow lands: on whom, at what height, from whose hand. Which way round they are standing says the rest.
    #[allow(clippy::too_many_arguments)]
    pub fn wound(&mut self, who: Id, by: Id, h: f32, side: f32, arm: &Arm, k: f32, dir: Vec3) {
        let turn = self.shade(who).map_or(0.0, |s| {
            // it comes from where they are being hit from, and a little to the side it landed on
            let from = -dir;
            let (x, z) = (from.dot(Vec3::new(s.yaw.cos(), 0.0, -s.yaw.sin())), from.dot(dir_of(s.yaw)));
            ((x.atan2(z) + side * 0.6) / std::f32::consts::TAU).rem_euclid(1.0)
        });
        self.wound_at(who, by, h, side, turn, arm, k, dir);
    }

    /// That is done to that part of them, out of nowhere and from straight ahead of them, so and so hard: for whoever wants to see what comes of it (F6, the drills). Is there such a part, where they are?
    pub fn harm(&mut self, who: Id, part: Part, how: How, power: f32) -> bool {
        let Some(s) = self.shade(who).copied() else { return false };
        let (made, high, mut r) = (self.soc.p(who).made(), self.heights(who), Rng::new(7));
        let arm = Arm { how, damage: power, ..Arm::BARE };
        // (from the crown of their head down, until it is found there. Of what there are two of neither is in the middle: there it would be either)
        let two = part.is_limb() || matches!(part, Part::EyeR | Part::EyeL);
        for (h, side) in (0..104).flat_map(|i| [0.0, 0.4, -0.4, 0.95, -0.95].map(|s| (1.03 - i as f32 * 0.01, s))).filter(|q| !two || q.1 != 0.0) {
            let (on, aside) = if made { (h, side) } else { high.on(h, side) };
            if part_at(on, aside, 0.0, &mut r) == part {
                self.wound_at(who, 0, h, side, 0.0, &arm, 1.0, -dir_of(s.yaw));
                return true;
            }
        }
        false
    }

    /// Where the joints of somebody are, for whatever hits them.
    pub(super) fn heights(&self, who: Id) -> super::bolts::Heights {
        let q = self.soc.p(who);
        super::bolts::Heights::of(&crate::body::shape::Shape::new(&q.nature(), &crate::body::shape::Condition { age: q.age(&self.soc.clock), fat: q.fat, muscle: q.muscle, pregnant: 0.0 }))
    }

    /// The same, `turn` of the way round them from the middle of the front.
    #[allow(clippy::too_many_arguments)]
    pub fn wound_at(&mut self, who: Id, by: Id, h: f32, side: f32, turn: f32, arm: &Arm, k: f32, dir: Vec3) {
        if self.wound_other(who, by, arm, k, dir) || who == PLAYER && (self.god || self.creative) {
            return;
        }
        let Some(s) = self.shade(who).copied() else { return };
        let mut r = self.rng.fork("wound");
        // (which height of theirs that is, as a body counts them: `bolts::Heights`)
        let (on, aside) = if self.soc.p(who).made() { (h, side) } else { self.heights(who).on(h, side) };
        let part = match &self.soc.p(who).droid { Some(d) => d.part_at(h, side, turn, &mut r), None => part_at(on, aside, turn, &mut r) };
        let at = if s.head { s.eye - dir * 0.12 } else { s.pos + Vec3::Y * (s.eye.y - s.pos.y) / s.brow * h - dir * 0.2 };
        let mut k = k;
        // caught on what they were holding up
        if arm.reach < 4.5 && !arm.flies && turn != turn.clamp(0.28, 0.72) && s.arm.is_some_and(|g| g.what == Do::Block) && r.chance(0.8) {
            k *= if arm.how == How::Shock { 0.5 } else { 0.18 };
            self.events.push(Event::Sound { name: "arm.clash", at, loud: 0.9 });
            self.events.push(Event::Spark { at });
            if k < 0.3 && arm.how != How::Crush {
                return;
            }
        }
        // wet through, one is a better conductor
        if arm.how == How::Shock && (self.you.sky.rain > 0.25 && !self.you.sky.snowing || self.soc.p(who).need.wash > 0.97 || who == PLAYER && self.you.wet > 0.3) {
            k *= 1.3;
        }
        let now = self.soc.clock.t;
        let (cover, made) = (armour(self.soc.p(who), part), self.soc.p(who).made());
        let was = self.soc.p(who).body.conscious();
        let hit = Hit { part, how: arm.how, power: arm.damage * k * if arm.has(Trick::Tame) { 0.6 } else { 1.0 }, cover, place: Some([super::med::round_the(part, turn), down_the(part, on)]), touch: arm.reach < 4.5 };
        let had = if made { vec![] } else { self.soc.p(who).severed() };
        let mut b = self.soc.p_mut(who).suffer(&hit, &mut self.rng);
        if let Some((how, share)) = arm.extra {
            // and whatever it was loaded with
            let c = self.soc.p_mut(who).suffer(&Hit { how, power: arm.damage * k * share, ..hit }, &mut self.rng);
            b = Blow { depth: b.depth.max(c.depth), broke: b.broke | c.broke, severed: b.severed | c.severed, blinded: b.blinded | c.blinded, downed: b.downed | c.downed, killed: b.killed | c.killed, winded: b.winded | c.winded, numbed: b.numbed.or(c.numbed) };
        }
        {
            let body = &mut self.soc.p_mut(who).body;
            if arm.has(Trick::Bleed) {
                body.wounds.iter_mut().rev().take(2).for_each(|w| w.bleed *= 1.7);
            }
            if arm.has(Trick::Tame) && !made {
                body.shock = (body.shock + 0.25).min(1.0);
                body.limp.iter_mut().for_each(|l| *l = (*l + 0.15).min(1.0));
            }
        }
        if arm.has(Trick::Thirst) && by > 0 && !super::beast::is_beast(by) && !made {
            let body = &mut self.soc.p_mut(by).body;
            body.blood = (body.blood + 0.02 * b.depth).min(1.0);
        }
        if self.soc.p(who).fate.deathless {
            // it hurts, and that is all it does
            (b.killed, b.downed) = (false, false);
            let whole = &mut self.soc.p_mut(who).body;
            whole.endure(whole.health(), 0.0);
        }
        if made {
            // (what is not flesh has a sound of its own, and what comes out of it another colour)
            self.soc.p_mut(who).bears_it(by, arm.how, b.depth);
            self.resounds(who, part, arm.how, &b, dir, at);
        }
        self.events.push(Event::Strike { who, part, dir, force: b.depth, how: arm.how, at });
        self.holed(who);
        self.tell_blow(who, by, arm, part);
        if b.severed && !made {
            // (it does not go up in smoke)
            for cut in self.soc.p(who).severed() { if !had.contains(&cut) { self.comes_off(who, cut, had.clone(), dir, b.depth); } }
        }
        // blood finds its way onto everything
        if !made && (arm.how.bleeds() || b.depth > 0.6 && !matches!(arm.how, How::Shock | How::Fire | How::Cold | How::Beam)) {
            self.events.push(Event::Blood { at, dir, amount: b.depth });
            for g in &mut self.soc.p_mut(who).wear.items {
                g.blood = (g.blood + b.depth * 0.12).min(1.0);
            }
            if arm.reach < 3.0 && by > 0 && !super::beast::is_beast(by) {
                for g in &mut self.soc.p_mut(by).wear.items {
                    g.blood = (g.blood + b.depth * 0.05).min(1.0);
                }
            }
        }
        if !made {
            self.events.push(Event::Sound { name: thud(arm.how), at, loud: 0.8 });
        }
        self.noises.push(Noise { at, loud: 8.0, by, dire: b.depth > 0.3 && !made, plea: Plea::None });
        let town = self.soc.p(who).town;
        let act = if arm.how == How::Shock { Deed::Shocked } else if arm.flies { Deed::Shot } else { Deed::Hit };
        let known = self.soc.p(who).memory.iter().any(|m| m.act == act && m.by == by && (m.when - now).abs() < 20.0);
        let person = by != 0 && !super::beast::is_beast(by);
        if !known && person {
            self.soc.deed(act, by, who, town, None, arm.piece.map_or(String::new(), |p| p.class.name().to_string()));
            // everyone who saw it knows, and some of them will do something about it
            let seen = self.onlookers(&[by, who]);
            if made {
                self.soc.wrong_iron(act, by, who, b.broke || b.severed || b.killed, s.pos.into(), &seen);
            } else {
                self.soc.wrong(act, by, who, act.weigh().0, s.pos.into(), &seen);
            }
        }
        // what it was done with goes in as deep as the wound does
        let dread = if arm.piece.is_some() || matches!(arm.how, How::Shock | How::Fire | How::Whip) { self.soc.p_mut(who).brand(arm.how, arm.piece.as_ref(), part, if person { by } else { 0 }, b.depth.max(if arm.how == How::Shock { 0.35 } else { 0.0 }), now) } else { 0.0 };
        if made && arm.how == How::Shock {
            self.soc.p_mut(who).never_forgets();
        }
        let force = b.depth.max(if arm.how == How::Shock { (0.25 + k * 0.25).min(1.0) } else { 0.0 });
        if who == PLAYER {
            let n = self.blow.map_or(0, |r| r.n) + 1;
            self.blow = Some(Reel { part, how: arm.how, force, t: 0.0, dir, n, at: self.soc.p(PLAYER).body.place(part) });
            self.events.push(Event::Hurt { part, force: b.depth, how: arm.how });
            if b.downed || b.killed || b.depth > 0.5 || matches!(part.region(), 2 | 3) && b.depth > 0.15 {
                // (nobody holds on to anybody else through that)
                self.lets_fall(PLAYER, dir * 1.8 + Vec3::Y);
            }
            if b.killed {
                self.soc.die(PLAYER, "violence", by);
                self.events.push(Event::Died { who });
            }
            return;
        }
        let i = self.at.get(&who).copied();
        let mut a = i.and_then(|i| self.live[i].take());
        if let Some(a) = &mut a {
            if made { self.rattled(a, by, part, arm, &b, force, dread, was, dir, hit.place.unwrap_or([0.0, 0.5])) } else { self.shaken(a, by, part, arm, &b, force, dread, was, dir) }
        }
        if let Some(i) = i {
            self.live[i] = a;
        }
        if made {
            self.shed(who, by, dir, b.depth);
            self.bystanders(who, if person { by } else { 0 }, s.pos);
        }
        if b.killed {
            self.kill(who, by, if made { super::spark::ended(arm.how) } else { died_of(arm.how, arm.class()) });
        }
    }

    /// What somebody does about having been struck: first the body by itself, then whoever is in it.
    #[allow(clippy::too_many_arguments)]
    fn shaken(&mut self, a: &mut Live, by: Id, part: Part, arm: &Arm, b: &Blow, force: f32, dread: f32, was: bool, dir: Vec3) {
        let ph = self.soc.p_mut(a.id).pheno();
        let t = &ph.temper;
        let how = arm.how;
        if a.lay.is_none() {
            self.dismount(a);
        }
        a.chat = None;
        let n = a.reel.map_or(0, |r| r.n) + 1;
        a.reel = Some(Reel { part, how, force, t: 0.0, dir, n, at: self.soc.p(a.id).body.place(part) });
        a.feel("pain", (force * ph.med.pain * if matches!(how, How::Shock | How::Whip | How::Fire | How::Acid) { 1.4 } else { 1.0 }).min(1.0));
        a.feel("fear", (0.35 + 0.5 * dread + if arm.has(Trick::Dread) { 0.3 } else { 0.0 }).min(1.0));
        a.feel("surprise", 0.7);
        {
            // and what is still there when the fright itself is over
            let m = &mut self.soc.p_mut(a.id).mood;
            m.add("fear", 0.14 + 0.55 * dread);
            m.add("sadness", 0.06 + 0.22 * dread);
            m.fade_one("joy", 0.35);
        }
        if a.rng.chance(0.4) {
            a.feel("anger", 0.25 + 0.3 * t.aggro);
        }
        let feel = match how { How::Shock => Feel::Current, How::Fire | How::Plasma | How::Beam | How::Acid | How::Cold => Feel::Heat, _ => Feel::Blow };
        a.felt.push(Felt { part, by, force: b.depth, t: 0.0, kind: feel });
        // it takes them along with it
        let shove = match how { How::Force | How::Blast => 5.5, How::Heavy | How::Shot | How::Crush => 3.4, How::Shock => 0.7, How::Whip => 0.9, _ => 2.2 } * if arm.has(Trick::Knock) { 1.7 } else { 1.0 };
        a.vel += dir * (0.8 + shove * b.depth.min(1.0));
        a.halt();
        if a.lay.is_some() {
            self.jarred(a, by, how, b.depth);
        }
        a.daze = a.daze.max(stunned(how, part, b) * (1.2 - 0.4 * t.self_control));
        // an arm that will not do as it is told lets go of what is in it
        let main = if a.wield.left { 0 } else { 1 };
        let hurt_arm = part.region() == 3 - main || b.severed;
        if a.wield.piece.is_some() && (b.numbed == Some(main) || hurt_arm && a.rng.chance(0.15 + force) || how == How::Shock && !part.is_limb() || b.downed || b.killed) {
            let v = dir * 1.6 + Vec3::new(a.rng.range(-1.0, 1.0), 1.4, a.rng.range(-1.0, 1.0));
            self.drop_arm(a, v);
        }
        // and whoever has somebody in their hands has nobody in them now
        if self.in_hand(a.id).is_some() && (b.downed || b.killed || matches!(part.region(), 2 | 3) || a.rng.chance(0.3 + force)) {
            let v = dir * 1.4 + Vec3::new(a.rng.range(-0.8, 0.8), 0.8, a.rng.range(-0.8, 0.8));
            self.lets_fall(a.id, v);
        }
        // a leg folds up
        if b.numbed.is_some_and(|l| l >= 2) {
            a.knee = a.knee.max(1.2 + 1.8 * force);
        }
        let swept = matches!(how, How::Heavy | How::Blast | How::Force | How::Crush) && b.depth > 0.5 || how == How::Shot && b.depth > 0.75 || arm.has(Trick::Knock) && b.depth > 0.35 || how == How::Shock && !part.is_limb() && self.soc.p(a.id).body.shock > 0.7;
        let q = self.soc.p(a.id);
        let grown = q.adult(&self.soc.clock);
        let armed = best_slot(q, 5.0, false).is_some_and(|i| q.bag.slots[i].as_ref().is_some_and(|s| s.facts().is_some_and(|f| q.know(&f) > 0.2)));
        let bold = 0.35 * t.aggro - 0.3 * t.neuro + if armed { 0.7 } else { 0.0 } + q.muscle + super::arms::nerve(q.role) - 0.6 - 1.1 * dread - 0.5 * (1.0 - q.health() / 100.0).clamp(0.0, 1.0) - if how == How::Shock { 0.25 } else { 0.0 };
        let near = self.shade(by).map_or(9.0, |s| (s.pos - a.pos).length());
        a.react = if b.downed || b.killed || !q.body.conscious() || swept {
            React::Down { t: if b.downed || b.killed { 3.0 + b.depth * 6.0 } else { 1.4 + b.depth * 2.0 } }
        } else if grown && bold > 0.1 && q.body.plight() < 0.6 && by != 0 {
            React::Fight { foe: by, t: 0.01 }
        } else if grown && near < 4.0 && dread > 0.45 && a.rng.chance(0.5) {
            // nowhere to go, and it might happen again
            if a.rng.chance(0.5) { React::Yield { to: by, t: 6.0 } } else { React::Cower { t: 5.0 } }
        } else {
            React::Flee { from: a.pos - dir * 2.0, t: 12.0 }
        };
        if a.lay.is_some() {
            if was && !b.killed && a.say.is_none() {
                self.cries(a, super::plaint::Cue::Struck, by, 0.9);
            }
        } else if was && !b.killed && a.say.is_none() {
            let again = self.soc.p(a.id).lore.dread.iter().any(|d| d.how == how && d.times > 1);
            let t = if again && a.rng.chance(0.5) { Topic::Arms(Say::Again, arm.piece.map_or(String::new(), |p| p.class.name().into())) } else { Topic::Pain };
            self.utter(a, by, &t);
        }
        a.look_key = self.soc.p(a.id).look_key();
    }

    pub fn kill(&mut self, who: Id, by: Id, how: &str) {
        if self.soc.p(who).fate.deathless {
            return;
        }
        let by = if super::beast::is_beast(by) { 0 } else { by };
        let seen = self.onlookers(&[by, who]);
        self.unleash(who, false);
        for h in self.soc.borne_by(who) {
            // (whoever they had with them is on the ground beside them)
            self.drops(who, h, Vec3::Y * 0.4);
        }
        self.soc.live.remove(&who);
        self.soc.die_before(who, how, by, &seen);
        for w in seen {
            if let Some(a) = self.get_mut(w) {
                a.pressed = 0.0;
            }
        }
        if by > 0 && !self.soc.p(by).role.law() {
            let (town, now) = (self.soc.p(who).town, self.soc.clock.t);
            self.soc.lives_through(by, Memory { when: now, act: Deed::Killed, by, to: who, place: town, feel: -0.6, sure: 1.0, from: 0, note: how.into() });
        }
        if let Some(a) = self.get_mut(who) {
            a.react = React::Down { t: 1e9 };
            a.plan.clear();
        }
        if self.soc.p(who).prone() {
            // (for a while it is still somebody who has just died, and then it is what is left of them)
            self.heads.gone.insert(who, self.time + 14.0);
        }
        self.events.push(Event::Died { who });
    }

    /// What has just gone through somebody went through what they have on first, and that keeps the hole. (What a child
    /// is wearing stays whole.)
    fn holed(&mut self, who: Id) {
        let q = self.soc.p(who);
        let marks: Vec<_> = if q.adult(&self.soc.clock) { q.body.fresh().collect() } else { vec![] };
        for m in &marks {
            self.soc.p_mut(who).wear.tear(m);
        }
    }

    /// Bodies go on bleeding, healing and failing while they are in sight.
    pub fn bodies(&mut self, dt: f32) {
        let ambient = super::keep::outdoors(self.soc.cold);
        self.twitch(dt);
        for i in 0..self.live.len() {
            let Some(a) = &self.live[i] else { continue };
            let id = a.id;
            let still = a.vel.length_squared() < 0.04;
            if !self.soc.p(id).alive() || still && self.soc.p(id).body == Default::default() {
                continue;
            }
            if self.soc.p(id).made() {
                self.ticks_over(i, dt);
                continue;
            }
            if self.soc.p(id).fast.is_some_and(|b| b.stills()) {
                // (where nothing in one goes on, nothing runs out of one either)
                continue;
            }
            let effort = (a.vel.length() / 5.0).min(1.0);
            let (pos, down) = (a.pos, matches!(a.react, React::Down { .. }));
            let ph = self.soc.p_mut(id).pheno();
            let mut r = self.rng.fork("body");
            let fate = self.soc.p(id).fate;
            let (was, whole) = (self.soc.p(id).body.wind, self.soc.p(id).body.health());
            let mut gone = self.soc.p_mut(id).body.live(dt * 1.0, effort, ambient, &ph.med, &mut r);
            if fate.deathless {
                self.soc.p_mut(id).body.endure(whole, dt);
                gone = false;
            }
            if fate.paused {
                let b = &mut self.soc.p_mut(id).body;
                b.wind = b.wind.max(was);
            }
            let bleed = self.soc.p(id).body.bleeding();
            if bleed > 0.02 && self.rng.chance((bleed * 3.0 * dt).min(0.5)) {
                self.events.push(Event::Blood { at: pos + Vec3::Y * 0.6, dir: Vec3::NEG_Y, amount: bleed.min(0.4) });
            }
            // (fire goes on making holes in them and in what they have on; and what has closed since, or been dressed,
            // is there to be seen)
            self.holed(id);
            let key = self.soc.p(id).look_key();
            if let Some(a) = &mut self.live[i] {
                a.look_key = key;
            }
            if gone {
                self.kill(id, 0, "their wounds");
            } else if !self.soc.p(id).body.conscious() && !down {
                if let Some(a) = self.get_mut(id) {
                    a.react = React::Down { t: 4.0 };
                }
            }
        }
        if self.you.here && self.soc.p(PLAYER).alive() {
            let ph = self.soc.p_mut(PLAYER).pheno();
            let effort = (self.you.vel.length() / 5.5).min(1.0);
            let mut r = self.rng.fork("you");
            let skin = super::keep::ambient(self.keep.feels + effort * 3.0);
            if self.soc.p_mut(PLAYER).body.live(dt, effort, skin, &ph.med, &mut r) {
                self.soc.die(PLAYER, "your wounds", 0);
                self.events.push(Event::Died { who: PLAYER });
            }
            self.holed(PLAYER);
        }
    }

    /// Beasts and machines take blows their own way. True if this was one of them.
    fn wound_other(&mut self, who: Id, by: Id, arm: &Arm, k: f32, dir: Vec3) -> bool {
        if !super::beast::is_beast(who) {
            return false;
        }
        let iron = self.beast(who).is_some_and(|c| c.kind().machine);
        if arm.how == How::Shock || arm.extra.is_some_and(|e| e.0 == How::Shock) {
            if let Some(c) = self.beast_mut(who) {
                c.stun = c.stun.max(if iron { 3.5 } else { 2.0 } * (0.7 + 0.3 * k));
            }
        }
        let harm = arm.damage * k * if iron { super::iron::bites(arm.how) } else { 1.0 };
        if self.goad(who, by, arm, dir) {
            let at = self.beast(who).map(|c| c.pos + Vec3::Y * c.kind().size[1] * 0.55).unwrap_or_default();
            self.events.push(Event::Strike { who, part: Part::Hips, dir, force: 0.4, how: How::Shock, at });
            self.events.push(Event::Sound { name: thud(How::Shock), at, loud: 0.8 });
            return true;
        }
        let at = self.beast(who).map(|c| c.pos).unwrap_or_default();
        self.noises.push(Noise { at, loud: 9.0, by, dire: iron, plea: Plea::None });
        self.hurt_beast(who, by, harm, dir);
        true
    }
}

/// Any gun, held by the wrong end.
pub fn butt(a: &Arm) -> Arm {
    let w = a.piece.map_or(2.0, |p| p.facts().weight);
    Arm { how: if w > 3.0 { How::Club } else { How::Blunt }, damage: 13.0 + w * 3.2, reach: 1.6, pace: 0.85, flies: false, pellets: 1, extra: None, ..*a }
}

/// The box a shot has to pass through.
pub fn hull(s: &Shade) -> (Vec3, Vec3) {
    use crate::anim::Stance;
    let r = s.wide;
    if s.head {
        // (as large as it is, and where it is: nobody means the shelf below it)
        let mid = if s.kept { s.eye - dir_of(s.yaw) * 0.13 } else { Vec3::new(s.pos.x, s.eye.y, s.pos.z) };
        let low = if s.kept { mid.y - if r > 0.2 { 0.62 } else { 0.21 } } else { s.pos.y };
        return (Vec3::new(mid.x - r, low, mid.z - r), Vec3::new(mid.x + r, (mid.y + 0.22).max(low + 0.2), mid.z + r));
    }
    match s.stance {
        Stance::Lie | Stance::Side | Stance::Down => (s.pos - Vec3::new(0.75, 0.0, 0.75), s.pos + Vec3::new(0.75, 0.6 + (s.eye.y - s.pos.y).max(0.0) * 0.6, 0.75)),
        _ => (s.pos - Vec3::new(r, 0.0, r), Vec3::new(s.pos.x + r, s.eye.y + 0.16, s.pos.z + r)),
    }
}

/// Name of the thing in someone's hand, for lines and labels.
pub fn arm_name(id: u16) -> &'static str {
    if id == 0 { "bare hands" } else { item::def(id).name }
}

#[cfg(test)]
mod tests {
    use super::super::med::Hurt;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::*;
    use crate::anim::wield::Grasp;

    /// A floor, and on it somebody who may be anybody, at `x`, looking down the x axis one way or the other.
    fn stage() -> Stage {
        let mut st = Stage::new(world(5), floor());
        st.soc.people[PLAYER as usize].died = None;
        st.me().bag = Bag::sized(36);
        st
    }
    fn put(st: &mut Stage, x: f32, adult: bool, but: &[Id]) -> Id {
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); !but.contains(i) && p.alive() && !p.made() && p.adult(&c) == adult && p.age(&c) > 8.0 && p.role != Role::Stock && p.body.gait() > 0.9 && p.muscle > 0.25 }).expect("somebody");
        let i = st.live.len();
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(x, 64.0, 5.0), if x < 12.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 }, 1.7, id as u64))));
        st.at.insert(id, i);
        st.soc.live.insert(id);
        let p = st.soc.p_mut(id);
        p.bag = Bag::sized(24);
        p.lore = Default::default();
        id
    }
    /// A twentieth of a second, with everything in it.
    fn pass(st: &mut Stage) {
        st.glance_for_test();
        st.sit_in_loud(0.05);
        st.events.clear();
    }
    fn give(st: &mut Stage, id: Id, p: Piece, ready: bool) {
        let b = &mut st.soc.p_mut(id).bag;
        b.add(Stack::armed(p));
        if feed(p.class) != 0 {
            b.give(feed(p.class), 60);
        }
        if ready {
            let a = st.get_mut(id).expect("on the stage");
            a.wield.take(p, p.facts().load as u16, 9.0);
            a.wield.begin(Do::Ready, 0.0);
        }
    }
    fn of(m: Maker, c: Class) -> Piece {
        Piece::of_number(c, m, 2, 5)
    }

    /// Current through the arm that has the rifle in it: the rifle is on the ground, the arm hangs, there are two burnt
    /// dots on it, and the one it was done to will know a prod again. The arm comes back. The rest does not go.
    #[test]
    fn current_through_an_arm() {
        let mut st = stage();
        let id = put(&mut st, 5.0, true, &[]);
        give(&mut st, id, of(Maker::Union, Class::Rifle), true);
        st.tick(0.05);
        let stick = super::super::arms::shock_stick();
        let arm = Stack::armed(stick).arm().expect("a weapon");
        let d = Vec3::new(0.0, 0.0, 1.0);
        st.wound_at(id, PLAYER, 0.55, 0.9, 0.25, &arm, 1.6, d);
        let p = st.soc.p(id);
        let w = p.body.wounds.iter().find(|w| w.kind == Hurt::Prongs).expect("two dots");
        assert_eq!(w.part, Part::ForeArmR);
        assert!((w.u - 0.25).abs() < 0.01 && p.body.limp[1] > 0.6 && p.body.arms()[1] < 0.45, "{:?}", p.body.limp);
        let was = p.lore.dread[0];
        assert!(was.how == How::Shock && was.part == Part::ForeArmR && was.by == PLAYER && was.depth > 0.1 && was.class == Some(Class::Stick));
        assert!(st.things.iter().any(|t| t.stack.piece.is_some_and(|q| q.class == Class::Rifle)), "still in their hand");
        let a = st.get(id).expect("there");
        assert!(a.wield.piece.is_none() && a.daze > 0.3 && a.reel.is_some_and(|r| r.part == Part::ForeArmR && r.how == How::Shock));
        for _ in 0..700 {
            st.sit_in(0.05);
            st.bodies(0.05);
        }
        let p = st.soc.p(id);
        assert!(p.body.limp[1] < 0.05 && p.body.arms()[1] > 0.6, "{:?}", p.body.limp);
        assert!(p.lore.dread[0].now(st.soc.clock.t) > was.depth * 0.8);
    }

    /// Every kind of harm does its own kind of damage wherever it lands, and nobody comes out of it impossible.
    #[test]
    fn each_harm_is_its_own() {
        let mut st = stage();
        for (n, how) in How::ALL.into_iter().enumerate() {
            for (h, side, part) in [(0.90, 0.0, Part::Head), (0.68, 0.0, Part::Chest), (0.66, 0.9, Part::UpArmR), (0.55, -0.9, Part::ForeArmL), (0.35, 0.4, Part::ThighR), (0.15, -0.4, Part::ShinL)] {
                let id = put(&mut st, 5.0, true, &[]);
                st.soc.p_mut(id).body = Default::default();
                st.soc.p_mut(id).wear.items.clear();
                st.sit_in(0.05);
                let arm = Arm { how, damage: 26.0, reach: 2.0, flies: how.lead(), ..Arm::BARE };
                st.wound_at(id, 0, h, side, 0.0, &arm, 1.0, Vec3::NEG_X);
                let b = &st.soc.p(id).body;
                let w = b.wounds.iter().find(|w| w.kind != Hurt::Break).unwrap_or_else(|| panic!("{how:?} left nothing"));
                assert_eq!(w.part, part, "{how:?} at {h} {side}");
                match how {
                    How::Edge | How::Point | How::Gun | How::Bow | How::Heavy | How::Shot => assert!(b.bleeding() > 0.012, "{how:?} at {part:?}: {}", b.bleeding()),
                    How::Shock | How::Fire | How::Cold | How::Acid | How::Toxin | How::Sonic | How::Blunt => assert!(b.bleeding() < 0.012, "{how:?} at {part:?}: {}", b.bleeding()),
                    // (it depends)
                    _ => {}
                }
                assert!(b.blood.is_finite() && b.pain.is_finite() && b.pain > 0.0, "{how:?}");
                match how {
                    How::Fire => assert!(b.alight > 0.2),
                    How::Cold => assert!(b.chill > 0.2),
                    How::Acid => assert!(b.acid > 0.2),
                    How::Toxin => assert!(b.toxin > 0.1),
                    How::Sonic | How::Blast => assert!(b.ring > 0.3),
                    How::Shock => assert!(b.shock > 0.3),
                    _ => {}
                }
                // and off again, for the next one
                let i = st.at.remove(&id).expect("there");
                st.live[i] = None;
                st.soc.live.remove(&id);
                st.soc.p_mut(id).body = Default::default();
                let _ = n;
            }
        }
    }

    /// Two who know their business: they shoot, they run dry, they load again out of their own pockets.
    #[test]
    fn soldiers_shoot_and_load() {
        let mut st = stage();
        let a = put(&mut st, 4.0, true, &[]);
        let b = put(&mut st, 18.0, true, &[a]);
        for i in [a, b] {
            let q = st.soc.p_mut(i);
            (q.role, q.culture) = (Role::Soldier, 2);
            q.fate.deathless = true;
            give(&mut st, i, of(Maker::Union, Class::Carbine), false);
        }
        let full = st.soc.p(a).bag.count(ROUND);
        st.get_mut(a).expect("there").react = React::Fight { foe: b, t: 0.0 };
        st.get_mut(b).expect("there").react = React::Fight { foe: a, t: 0.0 };
        let (mut shots, mut loads, mut hits, mut aimed) = (0, 0, 0, false);
        for _ in 0..900 {
            for i in [a, b] {
                let l = st.get_mut(i).expect("there");
                if !matches!(l.react, React::Fight { .. } | React::Down { .. }) {
                    l.react = React::Fight { foe: if i == a { b } else { a }, t: 1.0 };
                }
                aimed |= l.wield.what == Do::Aim && l.wield.at.is_some();
                loads += (l.wield.what == Do::Load) as i32;
            }
            st.glance_for_test();
            st.sit_in_loud(0.05);
            for e in std::mem::take(&mut st.events) {
                match e { Event::Fired { ends, .. } => { shots += 1; hits += ends.iter().any(|e| e.who != 0) as i32 } _ => {} }
            }
        }
        assert!(shots > 30 && aimed && hits > 3, "{shots} shots, {hits} hits, aimed: {aimed}");
        assert!(loads > 10 && [a, b].iter().any(|i| st.soc.p(*i).bag.count(ROUND) < full), "nobody ever loaded: {shots} shots, {loads} steps of loading, {} of {full} left, {:?} {:?}", st.soc.p(a).bag.count(ROUND), st.get(a).map(|a| (a.wield.load, a.wield.what, a.react)), st.get(b).map(|a| (a.wield.load, a.wield.what, a.react)));
    }

    /// A farmer's daughter with something that fell with a star. She turns it over; she does not open fire like a
    /// soldier. What she finds out she keeps.
    #[test]
    fn nobody_is_born_knowing_a_ray_pistol() {
        let mut st = stage();
        let a = put(&mut st, 4.0, true, &[]);
        let b = put(&mut st, 10.0, true, &[a]);
        {
            let q = st.soc.p_mut(a);
            (q.role, q.culture) = (Role::Farmer, 0);
            q.skills = [0.1; 16];
        }
        st.soc.p_mut(b).fate.deathless = true;
        st.soc.p_mut(a).fate.deathless = true;
        let ray = of(Maker::Visitor, Class::Ray);
        give(&mut st, a, ray, true);
        assert!(st.soc.p(a).know(&ray.facts()) < 0.1);
        st.get_mut(a).expect("there").react = React::Fight { foe: b, t: 0.0 };
        let (mut puzzled, mut first, mut struck) = (0, None, false);
        for k in 0..700 {
            let l = st.get_mut(a).expect("there");
            l.react = React::Fight { foe: b, t: 1.0 };
            puzzled += (l.wield.what == Do::Puzzle) as i32;
            struck |= matches!(l.wield.what, Do::Swing(_));
            st.glance_for_test();
            st.sit_in_loud(0.05);
            if first.is_none() && st.events.iter().any(|e| matches!(e, Event::Loosed { by, .. } | Event::Fired { by, .. } if *by == a)) {
                first = Some(k);
            }
            st.events.clear();
        }
        assert!(puzzled > 25, "looked at it for {puzzled} steps");
        assert!(first.is_none_or(|k| k > 30), "fired at step {first:?}");
        assert!(struck || first.is_some(), "and then nothing at all");
        assert!(st.soc.p(a).lore.hand(Class::Ray) > 0.03);
    }

    /// Having a pistol pointed at them people do something about it; having a thing pointed at them that they do not
    /// take for a weapon, they ask what it is.
    #[test]
    fn being_pointed_at() {
        for (p, sees) in [(of(Maker::Union, Class::Revolver), true), (of(Maker::Visitor, Class::Ray), false)] {
            let mut st = stage();
            let a = put(&mut st, 5.0, true, &[]);
            {
                let q = st.soc.p_mut(a);
                (q.role, q.culture) = (Role::Baker, 0);
                q.ties.clear();
            }
            st.you = You { pos: Vec3::new(9.0, 64.0, 5.0), eye: Vec3::new(9.0, 65.6, 5.0), look: Vec3::new(-1.0, -0.12, 0.0).normalize(), yaw: std::f32::consts::FRAC_PI_2, here: true, drawn: true, arm: Some(Grasp { what: Do::Aim, ..Grasp::of(p) }), ..Default::default() };
            let mut did = None;
            for _ in 0..120 {
                pass(&mut st);
                let l = st.get_mut(a).expect("there");
                l.seen = vec![Seen { id: PLAYER, at: Vec3::new(9.0, 64.0, 5.0), sure: 1.0, clear: 1.0, t: 0.0 }];
                if !l.react.is_none() {
                    did = Some(l.react);
                    break;
                }
            }
            match did.expect("nobody stands there and does nothing") {
                React::Gawk { .. } => assert!(!sees),
                React::Yield { .. } | React::Flee { .. } | React::Cower { .. } | React::Fight { .. } => assert!(sees),
                r => panic!("{r:?}"),
            }
            assert_eq!(st.soc.p(a).memory.iter().any(|m| m.act == Deed::Menaced && m.by == PLAYER), sees);
        }
    }

    /// Somebody drops a good rifle. A grown man who could use one picks it up; a child leaves it where it is.
    #[test]
    fn a_rifle_in_the_road() {
        for adult in [true, false] {
            let mut st = stage();
            let a = put(&mut st, 5.0, adult, &[]);
            if adult {
                let q = st.soc.p_mut(a);
                (q.role, q.culture, q.muscle) = (Role::Explorer, 2, 0.6);
                q.tags = vec!["greedy".into(), "adventurous".into()];
            }
            let mut p = of(Maker::Union, Class::Rifle);
            p.grade = 4;
            st.drop_at(Stack::armed(p), Vec3::new(7.0, 64.2, 5.0), Vec3::ZERO);
            st.get_mut(a).expect("there").plan.push_back(Step::Stay(Stay::Still));
            let mut had = false;
            for _ in 0..900 {
                st.loose(0.05);
                pass(&mut st);
                had |= st.soc.p(a).bag.iter().any(|s| s.piece == Some(p));
                let l = st.get_mut(a).expect("there");
                if l.plan.is_empty() {
                    l.plan.push_back(Step::Stay(Stay::Still));
                }
            }
            assert_eq!(had, adult, "grown: {adult}");
        }
    }

    /// Whoever goes about with the player takes up their quarrel, and uses what they have as anybody does: a blow that is
    /// begun arrives, and a bolt has to be worked before there is another shot.
    #[test]
    fn a_companion_fights_as_anybody_does() {
        for c in [Class::Sword, Class::Stick, Class::Rifle, Class::Smg, Class::Bow] {
            let mut st = stage();
            let friend = put(&mut st, 5.0, true, &[]);
            let foe = put(&mut st, if c.flies() { 19.0 } else { 8.0 }, true, &[friend]);
            let (p, at) = (Piece::plain(c), Vec3::new(if c.flies() { 19.0 } else { 7.0 }, 64.0, 5.0));
            {
                let q = st.soc.p_mut(friend);
                (q.role, q.follows, q.muscle) = (Role::Soldier, PLAYER, 0.7);
                q.skills = [0.8; 16];
                q.lore.learn(&p, 1.0);
            }
            for i in [friend, foe] {
                st.soc.p_mut(i).fate.deathless = true;
            }
            give(&mut st, friend, p, true);
            st.god = true;
            st.you = You { pos: Vec3::new(3.0, 64.0, 3.0), eye: Vec3::new(3.0, 65.6, 3.0), here: true, ..Default::default() };
            let (mut shots, mut hits, mut last, mut least) = (0, 0, -9.0f32, 9.0f32);
            for _ in 0..600 {
                st.get_mut(friend).expect("there").react = React::Follow { who: PLAYER };
                // (whoever it is stands there and means it, whatever is done to them)
                st.soc.p_mut(foe).body = Default::default();
                let l = st.get_mut(foe).expect("there");
                (l.react, l.pos, l.vel, l.stance, l.daze, l.knee) = (React::Fight { foe: PLAYER, t: 1.0 }, at, Vec3::ZERO, crate::anim::Stance::Stand, 0.0, 0.0);
                st.glance_for_test();
                st.sit_in_loud(0.05);
                for e in std::mem::take(&mut st.events) {
                    match e {
                        Event::Fired { by, .. } if by == friend => {
                            least = least.min(st.time - last);
                            (last, shots) = (st.time, shots + 1);
                        }
                        Event::Strike { who, .. } if who == foe => hits += 1,
                        _ => {}
                    }
                }
            }
            eprintln!("{c:?}: {shots} shots, {hits} hits, {least:.2} s between two of them at the least, {:?} at last", st.get(friend).map(|a| a.wield.what));
            assert!(hits > 5 && (shots > 5 || !c.flies()), "{c:?}: {shots} shots, {hits} hits");
            assert!(least > p.facts().pace - 0.06, "{c:?}: one every {least} s, and it takes {}", p.facts().pace);
        }
    }

    /// Somebody the watch has something against, with a weapon in their hand, sees two of them come and puts their hands
    /// up. That is the end of it: nobody shoots them, one of the two takes them by the arm and the other lets it be, and
    /// nobody goes to the cells with a rifle held out in front of them.
    #[test]
    fn taken_in_with_a_weapon_in_the_hand() {
        for c in [Class::Rifle, Class::Knife] {
            let mut st = stage();
            let thief = put(&mut st, 15.0, true, &[]);
            let one = put(&mut st, 4.0, true, &[thief]);
            let two = put(&mut st, 27.0, true, &[thief, one]);
            let now = st.soc.clock.t;
            let town = st.soc.p(thief).town;
            for g in [one, two] {
                let q = st.soc.p_mut(g);
                (q.role, q.town, q.muscle) = (Role::Guard, town, 0.7);
                q.skills = [0.6; 16];
                q.ties.clear();
                q.remember(Memory { when: now, act: Deed::Killed, by: thief, to: 0, place: town, feel: -1.0, sure: 1.0, from: 0, note: String::new() });
                give(&mut st, g, of(Maker::Union, Class::Carbine), true);
                st.get_mut(g).expect("there").react = React::Arrest { who: thief, t: 0.0 };
            }
            {
                let q = st.soc.p_mut(thief);
                (q.role, q.coins, q.fate.deathless) = (Role::Baker, 0.0, true);
            }
            give(&mut st, thief, of(Maker::Union, c), true);
            st.get_mut(thief).expect("there").react = React::Yield { to: one, t: 6.0 };
            let (mut hits, mut taken) = (0, None);
            for k in 0..500 {
                pass_loud(&mut st, &mut |e| hits += matches!(e, Event::Strike { who, .. } if *who == thief) as i32);
                if taken.is_none() && st.soc.p(thief).memory.iter().any(|m| m.act == Deed::Arrested) {
                    taken = Some(k);
                }
                for i in taken.map_or(vec![], |t| if k > t + 6 { vec![thief, one, two] } else { vec![] }) {
                    let a = st.get(i).expect("there");
                    assert!(!a.wield.what.raised() && !a.react.urgent(), "{c:?}, {:?} steps after it: {:?} and {:?}", taken.map(|t| k - t), a.wield.what, a.react);
                }
            }
            let a = st.get(thief).expect("there");
            assert!(taken.is_some(), "{c:?}: nobody was taken in: {:?}, hit {hits} times", a.react);
            assert_eq!(hits, 0, "{c:?}: shot with their hands up");
            assert_eq!(st.soc.p(thief).memory.iter().filter(|m| m.act == Deed::Arrested).count(), 1, "{c:?}: once is enough");
            assert!(a.wield.piece.is_none(), "{c:?}: still {:?}", a.wield.what);
            assert!([one, two].iter().all(|g| st.soc.p(*g).bag.iter().any(|s| s.piece.is_some_and(|p| p.class == Class::Carbine))));
            // and nobody takes in the dead
            st.soc.p_mut(thief).fate.deathless = false;
            st.soc.p_mut(one).remember(Memory { when: now + 1.0, act: Deed::Killed, by: thief, to: 0, place: town, feel: -1.0, sure: 1.0, from: 0, note: String::new() });
            st.soc.p_mut(thief).squared = 0.0;
            st.kill(thief, 0, "a gunshot");
            st.get_mut(one).expect("there").react = React::Arrest { who: thief, t: 1.0 };
            pass(&mut st);
            assert!(st.get(one).expect("there").react.is_none(), "{c:?}: {:?}", st.get(one).map(|a| a.react));
        }
    }
    /// The same as `pass`, and what happened is looked at first.
    fn pass_loud(st: &mut Stage, see: &mut dyn FnMut(&Event)) {
        st.glance_for_test();
        st.sit_in_loud(0.05);
        std::mem::take(&mut st.events).iter().for_each(see);
    }

    /// Somebody who knows how to use it, and somebody who stands there, `far` metres off: how long until they are down
    /// (none: not in 25 seconds), and in how many hits.
    fn match_of(c: Class, far: f32, k: usize, tell: bool) -> (Option<f32>, usize, usize) {
        let mut st = stage();
        let mut but = vec![];
        for _ in 0..k {
            let id = put(&mut st, -40.0, true, &but);
            st.live.pop();
            st.at.remove(&id);
            st.soc.live.remove(&id);
            but.push(id);
        }
        let a = put(&mut st, 6.0, true, &but);
        but.push(a);
        let b = put(&mut st, 6.0 + far, true, &but);
        {
            let q = st.soc.p_mut(a);
            (q.role, q.muscle) = (Role::Soldier, 0.7);
            q.skills = [0.6; 16];
            q.fate.deathless = true;
            q.lore.learn(&Piece::plain(c), 1.0);
            st.soc.p_mut(b).body = Default::default();
        }
        give(&mut st, a, Piece::plain(c), true);
        if feed(c) != 0 {
            st.soc.p_mut(a).bag.give(feed(c), 60);
        }
        let (mut hits, mut shots) = (0, 0);
        for i in 0..500 {
            if let Some(l) = st.get_mut(b).filter(|l| !matches!(l.react, React::Down { .. })) {
                l.react = React::None;
                l.plan.clear();
                l.plan.push_back(Step::Stay(Stay::Still));
            }
            st.get_mut(a).expect("there").react = React::Fight { foe: b, t: 1.0 };
            st.glance_for_test();
            st.sit_in_loud(0.05);
            for e in std::mem::take(&mut st.events) {
                hits += matches!(e, Event::Strike { who, .. } if who == b) as usize;
                shots += matches!(e, Event::Fired { by, .. } | Event::Arced { by, .. } if by == a) as usize;
            }
            if tell && i % 10 == 0 {
                let l = st.get(a).expect("there");
                let seen = l.seen.iter().find(|q| q.id == b).map(|q| (q.sure, q.t));
                println!("{:5.2} at {:.1} m: {:?} aim {:.2} cool {:.2} burst {} load {} jammed {} seen {seen:?} vel {:.1} | {shots} shots, {hits} hits | way {}/{} tries {} vain {:?} goal {:?} pos {:.2} foe {:.2} sees {:.2} stance {:?} queue {:.1} stuck {:.1}", i as f32 * 0.05, (st.get(b).map_or(Vec3::ZERO, |l| l.pos) - l.pos).length(), l.wield.what, l.aim, l.cool, l.burst, l.wield.load, l.wield.jammed, l.vel.length(), l.wi, l.way.len(), l.tries, l.vain, l.goal, l.pos, st.get(b).map_or(Vec3::ZERO, |l| l.pos), { let to = st.get(b).map_or(Vec3::ZERO, |l| l.eye()); let store = st.store.clone(); space::sight(&mut Reader::new(&store), l.eye(), to - Vec3::Y * 0.4) }, l.stance, l.queue, l.stuck);
            }
            if !st.soc.p(b).alive() || st.get(b).is_some_and(|l| matches!(l.react, React::Down { .. })) {
                return (Some(i as f32 * 0.05), hits, shots);
            }
        }
        (None, hits, shots)
    }

    /// How long it takes with each kind, at each distance. For whoever changes a number:
    /// `cargo test -p bloom_core life::fight::tests::table -- --ignored --nocapture`, and with `KIND=rifle FAR=20 WHO=1` one of
    /// them, step by step.
    #[test]
    #[ignore = "a table to look at, not a test"]
    fn table() {
        let var = |k: &str| std::env::var(k).ok();
        let kinds: Vec<Class> = Class::ALL.iter().copied().filter(|c| var("KIND").is_none_or(|k| k.split(',').any(|k| k == c.name()))).collect();
        if let (Some(far), Some(who)) = (var("FAR"), var("WHO")) {
            println!("{:?}", match_of(kinds[0], far.parse().expect("metres"), who.parse().expect("a number"), true));
            return;
        }
        for c in kinds {
            let mut line = format!("{:14}", c.name());
            for far in [2.0f32, 8.0, 20.0, 40.0].into_iter().take(if c.flies() { 4 } else { 1 }) {
                let v: Vec<_> = (0..5).map(|k| match_of(c, far, k, false)).collect();
                let down: Vec<f32> = v.iter().filter_map(|r| r.0).collect();
                let of = |f: fn(&(Option<f32>, usize, usize)) -> usize| v.iter().map(f).sum::<usize>() as f32 / 5.0;
                line += &format!(" | {far:>2} m: {}/5 in {:4.1} s, {:4.1} of {:4.1}", down.len(), down.iter().sum::<f32>() / down.len().max(1) as f32, of(|r| r.1), of(|r| r.2));
            }
            println!("{line}");
        }
    }
}
