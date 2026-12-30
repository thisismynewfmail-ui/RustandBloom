//! The player's own weapon: what the finger does, and what the weapon in the hand makes of it.
//!
//! The hand never waits for the world. What one sees and hears of one's own shot happens in the frame in which the
//! trigger is pulled; whom it hit is worked out as soon as the simulation has a moment to spare, which is hardly
//! ever later than the next frame but one.

use crate::conv;
use crate::world::BloomWorld;
use bloom_arms::mech::{Cue, Swing};
use bloom_core::anim::wield::{Do, View};
use bloom_core::life::hands::{Aim, Then};
use bloom_core::life::item::*;
use bloom_core::life::person::PLAYER;
use bloom_core::life::stage::{Event, Stage};
use bloom_core::life::wield::{Did, Pull, Wield};
use bloom_core::life::wrought::trigger::{Before, Why, Would};
use bloom_core::rng::Rng;
use bloom_core::world::props::Use;
use glam::Vec3;
use godot::prelude::*;

/// What is under the crosshair is within reach of the hand so far off, in metres (`world.aim` in `player.gd`).
const HAND: f32 = 4.6;

/// Something that has been done and still has to be told to the simulation.
enum Owed {
    Shot { from: Vec3, look: Vec3, spread: f32, hot: f32, charge: f32, arm: Arm },
    Blow { s: Swing, charge: f32, arm: Arm },
    In(u8),
    /// whoever has been made into it has said no, or her hand has closed
    Wont(Before),
    Went(Before),
}

pub struct Trigger {
    pub wield: Wield,
    /// the stack it is, as the bag had it last
    stack: Option<Stack>,
    owed: Vec<Owed>,
    /// seconds the finger has been on it
    held: f32,
    /// it has been used for something since the finger came down
    spent: bool,
    /// for how much longer a press that came while both hands were still at something else is meant all the same, seconds
    early: f32,
    /// seconds since anything was done with it
    idle: f32,
    rng: Rng,
    pub sight: f32,
    look: Vec3,
    turn: [f32; 2],
    know: f32,
    /// pushed back by it: upward, and to one side
    pub climb: [f32; 2],
    /// a blow that was asked for from elsewhere
    pub nudge: bool,
    /// seconds of work that blows have done to a wall, or to a thing, since the last frame: `player.gd` hands them on to `dig`
    worked: f32,
    /// what has happened since the last frame, for the screen
    flashes: u32,
    ammo: u32,
    /// what whoever has been made into it makes of whoever stands before the barrel, and when she was asked last
    her: Option<Before>,
    asked: f32,
    /// after a shot the glass mists over, from the inside: 1 .. 0
    mist: f32,
}
impl Default for Trigger {
    fn default() -> Self {
        Trigger { wield: Wield::default(), stack: None, owed: vec![], held: 0.0, spent: false, early: 0.0, idle: 0.0, rng: Rng::new(0x7216), sight: 0.0, look: Vec3::NEG_Z, turn: [0.0; 2], know: 1.0, climb: [0.0; 2], nudge: false, worked: 0.0, flashes: 0, ammo: 0, her: None, asked: 0.0, mist: 0.0 }
    }
}

impl Trigger {
    pub fn armed(&self) -> bool {
        self.wield.piece.is_some()
    }
    /// A weapon that is used by holding it down until it has gathered itself.
    fn gathers(&self, a: &Arm) -> bool {
        a.has(Trick::Gather) && a.flies && a.pace >= 0.2
    }

    /// What is in the slot, as the bag has it now.
    pub fn sees(&mut self, st: &mut Stage, slot: usize, free: bool) {
        let s = st.soc.p(PLAYER).bag.slots.get(slot).cloned().flatten().filter(|s| free && class_of(s.id).is_some());
        let want = s.as_ref().and_then(|s| s.arms());
        if want != self.wield.piece {
            if self.wield.piece.is_some() {
                // down with the one before up with the other
                if self.wield.what != Do::Stow {
                    self.wield.begin(Do::Stow, 0.20);
                }
            } else if let (Some(s), Some(p)) = (&s, want) {
                let f = p.facts();
                self.know = st.soc.p(PLAYER).know(&f);
                self.wield.take(p, s.data as u16, 1.7);
                // (a hand that likes whoever draws it is there by itself)
                if st.soc.is_quick_with_it(&p, PLAYER) {
                    self.wield.of *= 0.5;
                }
                (self.held, self.spent, self.early, self.idle) = (0.0, true, 0.0, 0.0);
                if self.know < 0.3 && st.soc.p(PLAYER).lore.hand(p.class) < 0.05 {
                    st.me().lore.learn(&p, 0.08);
                }
                st.events.push(Event::Sound { name: if p.class.flies() { "arm.draw" } else if p.class.base().harm == How::Edge { "arm.unsheathe" } else { "cloth" }, at: st.you.pos + Vec3::Y, loud: 0.4 });
            }
        }
        if let Some(a) = s.as_ref().and_then(|s| s.arm()) {
            self.ammo = st.soc.p(PLAYER).bag.count(a.ammo) as u32;
        }
        self.stack = s;
        self.wield.left = st.soc.p(PLAYER).body.arms()[1] < 0.2 && self.wield.piece.is_some_and(|p| !p.class.two());
        // ---- whoever has been made into it is asked beforehand, ten times a second, so that whoever pulls need not wait for the answer
        let mine = self.wield.piece.filter(|p| st.soc.has_to_agree(p));
        if mine.is_none() || self.her.is_some_and(|h| mine.is_some_and(|p| p.wrought != h.no)) {
            self.her = None;
        }
        if let Some(p) = mine.filter(|_| self.her.is_none() || st.time - self.asked >= 0.1 || st.time < self.asked) {
            let (eye, look) = (st.you.eye, st.you.look);
            self.her = st.before_the_barrel(&p, PLAYER, eye, look, self.sight > 0.5);
            self.asked = st.time;
            // (now and then she does not wait to be asked)
            if self.her.is_some_and(|h| h.herself) && self.wield.ready() {
                self.nudge = true;
            }
        }
        self.wield.is_told(self.her.as_ref());
    }

    /// Everything that is owed to the simulation, now that it is listening. Says what came of it if a thing was struck.
    pub fn pays(&mut self, st: &mut Stage, slot: usize, eye: Vec3, look: Vec3) -> Then {
        let mut then = Then::Nothing;
        for o in std::mem::take(&mut self.owed) {
            match o {
                Owed::Shot { from, look, spread, hot, charge, arm } => {
                    st.discharge(PLAYER, &arm, from, look, spread, hot, charge);
                    if let Some(p) = arm.piece {
                        st.me().lore.learn(&p, 0.01);
                    }
                    st.me().practise(Skill::Aim, 0.08);
                }
                Owed::Blow { s, charge, arm } => then = self.lands(st, s, charge, &arm, eye, look),
                Owed::In(n) => st.feed_in(PLAYER, &mut self.wield, n),
                Owed::Wont(b) => st.she_refuses(&b, PLAYER),
                Owed::Went(b) => st.it_has_gone_off(&b, PLAYER),
            }
            // whatever is in it is written on it, so that it is still in it when it changes hands
            if let Some(s) = st.me().bag.slots.get_mut(slot).and_then(|s| s.as_mut()).filter(|s| s.arms() == self.wield.piece) {
                s.data = self.wield.load as u32;
            }
        }
        then
    }

    /// A blow arrives, in whatever is in front of one.
    fn lands(&mut self, st: &mut Stage, s: Swing, charge: f32, arm: &Arm, eye: Vec3, look: Vec3) -> Then {
        let (muscle, skill) = (st.soc.p(PLAYER).muscle, st.soc.p(PLAYER).skill(Skill::Fight));
        let k = (0.75 + 0.5 * muscle + 0.35 * skill) * (1.0 - (arm.brawn - muscle).max(0.0) * 0.5) * if arm.how == How::Shock { 1.0 } else { 1.0 + 0.7 * charge };
        let reach = arm.reach + 0.5;
        if let Some(p) = arm.piece.filter(|p| p.wrought != 0) { st.it_cracks(PLAYER, Vec3::new(eye.x, eye.y - 1.5, eye.z), &p) }
        let hit = match st.aim(eye, look, reach) {
            Aim::Person { id, h, side, dist, .. } if dist < reach => Some((id, h, side)),
            Aim::Beast { id, dist, .. } if dist < reach + 0.3 => Some((id, 0.5, 0.0)),
            _ => None,
        };
        let flat = Vec3::new(look.x, 0.0, look.z).normalize_or(Vec3::NEG_Z);
        let foe = hit.map_or(0, |h| h.0);
        let others: Vec<_> = st.in_the_way(PLAYER, Vec3::new(eye.x, eye.y - 1.5, eye.z), flat, arm.reach, foe, arm, s).into_iter().map(|q| q.id).filter(|i| *i != foe).collect();
        let (mut any, mut then) = (false, Then::Nothing);
        if let Some((id, h, side)) = hit {
            st.strike_with(PLAYER, &mut self.wield, id, h, side, arm, k, look, charge);
            any = true;
        }
        // a wide one takes in whoever else is standing there; so does one that was a little off
        for (n, id) in others.into_iter().enumerate() {
            if n > 0 && hit.is_none() && !arm.has(Trick::Sweep) {
                break;
            }
            let h = self.rng.range(0.45, 0.8);
            let side = self.rng.range(-0.6, 0.6);
            st.strike_with(PLAYER, &mut self.wield, id, h, side, arm, k * 0.8, look, charge);
            any = true;
        }
        if any {
            st.me().practise(Skill::Fight, 0.2);
            if let Some(p) = arm.piece {
                st.me().lore.learn(&p, 0.012);
            }
        } else {
            // the wall, then; or whatever stands there, as far off as it would come to pieces under a fist
            let there = st.aim(eye, look, HAND);
            // (at an archery target a blow is practice, and only what has been gathered behind it tells on the thing; a cone just flies)
            let tells = match &there {
                Aim::Block { dist, .. } | Aim::Wheels { dist, .. } if *dist >= reach => 0.0,
                a if !st.absorbs(a) => 1.0 + charge,
                Aim::Prop { prop, .. } if matches!(prop.def().what, Use::Train(_)) => charge * 0.5,
                _ => 0.0,
            };
            if matches!(there, Aim::Prop { .. } | Aim::Block { .. } | Aim::Wheels { .. }) {
                self.worked += arm.pace.max(0.3) * tells;
            }
            match there {
                a @ Aim::Prop { .. } => then = st.knock(&a),
                Aim::Block { at, normal, state, dist, .. } if dist < reach => {
                    st.events.push(Event::Scar { at, normal, on: bloom_core::world::block::id(state), how: arm.how, size: 0.35 });
                    st.events.push(Event::Sound { name: if arm.how == How::Shock && self.wield.load > 0 { "arm.spit" } else { "arm.clash" }, at, loud: 0.5 });
                }
                Aim::Wheels { dist, .. } if dist < reach => st.events.push(Event::Sound { name: "arm.clash", at: eye + look * arm.reach, loud: 0.5 }),
                _ => {}
            }
        }
        let w = &mut st.me().body.wind;
        *w = (*w - 0.05).max(0.0);
        then
    }

    /// One frame of it. `pull` while the finger is down, `alt` while the other one is.
    #[allow(clippy::too_many_arguments)]
    fn frame(&mut self, dt: f32, pull: bool, alt: bool, load: bool, admire: bool, eye: Vec3, look: Vec3, speed: f32, skill: [f32; 2], out: &mut Vec<Event>) {
        // how fast one is turning, for whatever is a moment behind
        let (a, b) = (bloom_core::life::live::yaw_of(self.look), bloom_core::life::live::yaw_of(look));
        let q = [bloom_core::life::live::wrap(b - a).to_degrees() / dt.max(1e-3), (look.y.asin() - self.look.y.asin()).to_degrees() / dt.max(1e-3)];
        self.turn = [0, 1].map(|i| self.turn[i] + (q[i] - self.turn[i]) * (1.0 - (-dt * 22.0).exp()));
        self.look = look;
        self.idle += dt;
        for c in &mut self.climb {
            *c *= (-dt * 9.0).exp();
        }
        let Some(arm) = self.stack.as_ref().and_then(|s| s.arm()).filter(|a| a.piece == self.wield.piece) else {
            // whatever was in the hand is on its way down
            self.wield.step(dt);
            self.sight *= (-dt * 12.0).exp();
            return;
        };
        let f = self.wield.facts().expect("there is one in the hand");
        let gun = arm.flies;
        let bow = f.action == Action::Draw;
        let spins = f.action == Action::Spin;
        let hums = !gun && arm.how == How::Shock;
        let gathers = self.gathers(&arm);
        let sights = alt && gun && !self.wield.busy();
        self.sight += ((sights || alt && gun && matches!(self.wield.what, Do::Fire)) as u8 as f32 - self.sight) * (1.0 - (-dt * if arm.brawn > 0.4 { 8.0 } else { 13.0 }).exp());
        self.wield.sure = (0.45 + 0.35 * skill[0] + 0.2 * self.know - 0.05 * speed).clamp(0.05, 1.0);
        if let Some(h) = self.her {
            // (she holds her breath with one)
            self.wield.sure = 1.0 - (1.0 - self.wield.sure) * h.sway;
        }
        self.mist = (self.mist - dt * 0.42).max(0.0);
        self.wield.at = Some(eye + look * 24.0);
        if load && gun | hums {
            if self.wield.jammed {
                self.wield.unjam(0.3 + 0.7 * self.know);
            } else if self.wield.reload(self.ammo.min(999) as u16, 0.35 + 0.35 * skill[0] + 0.3 * self.know) {
                self.idle = 0.0;
            } else if self.ammo == 0 && (self.wield.load as u32) < arm.load as u32 && !self.wield.busy() {
                out.push(Event::Sound { name: "arm.dry", at: eye, loud: 0.4 });
            }
        }
        if admire && !self.wield.busy() {
            self.wield.begin(if self.know < 0.25 { Do::Puzzle } else { Do::Admire }, 4.2);
            self.idle = 0.0;
        }
        // ---- the finger
        let down = pull || std::mem::take(&mut self.nudge);
        let (was, held) = (self.held, if down { self.held + dt } else { 0.0 });
        self.held = held;
        let first = down && was <= 0.0;
        let let_go = !down && was > 0.0;
        if first {
            self.spent = false;
        }
        // (whoever is a little early means it: with the finger still on it, the first moment that will do is the one; and a
        // tap is remembered for as long as it takes to notice that nothing came of it)
        self.early = if first { f32::MAX } else if down { self.early } else { (self.early - dt).min(if gun { 0.22 } else { 0.40 }) };
        if down || let_go || alt {
            self.idle = 0.0;
        }
        let looking = matches!(self.wield.what, Do::Admire | Do::Puzzle);
        if (down || alt) && looking {
            self.wield.go_on(Do::Ready);
        }
        // loading one at a time can be broken off to use what is in it already
        if first && self.wield.what == Do::Load && self.wield.load > 0 && bloom_arms::mech::Works::of(&f).singly() {
            self.wield.begin(Do::Ready, 0.0);
        }
        if gun {
            let free = self.wield.ready();
            if bow {
                if down && free && self.wield.load > 0 {
                    self.wield.go_on(Do::Charge);
                    self.wield.charge = (self.wield.charge + dt * (0.85 + 0.6 * skill[0])).min(1.0);
                } else if let_go && self.wield.what == Do::Charge {
                    if self.wield.charge > 0.22 {
                        self.shoots(&arm, eye, look, alt, speed, skill[0], out);
                    } else {
                        self.wield.go_on(Do::Ready);
                    }
                } else if free && self.wield.load == 0 {
                    // the next one comes by itself, as long as there are any
                    self.wield.reload(self.ammo.min(9) as u16, 0.5 + 0.5 * skill[0]);
                }
            } else if gathers {
                if down && free && self.wield.load > 0 {
                    if held > 0.16 {
                        self.wield.go_on(Do::Charge);
                        self.wield.charge = (self.wield.charge + dt * 1.1).min(1.0);
                    }
                } else if let_go && !self.spent {
                    self.shoots(&arm, eye, look, alt, speed, skill[0], out);
                }
                if first && self.wield.load == 0 {
                    self.shoots(&arm, eye, look, alt, speed, skill[0], out);
                }
            } else if spins {
                if down {
                    if free {
                        self.wield.go_on(Do::Charge);
                    }
                    self.wield.spin = (self.wield.spin + dt * 1.5).min(1.0);
                    if self.wield.spin >= 1.0 {
                        self.shoots(&arm, eye, look, alt, speed, skill[0], out);
                    }
                } else if self.wield.what == Do::Charge {
                    self.wield.go_on(Do::Ready);
                }
            } else {
                let auto = matches!(f.action, Action::Auto | Action::Open | Action::Cell | Action::Tank) && arm.pace < 0.2;
                if (self.early > 0.0 || down && auto) && self.shoots(&arm, eye, look, alt, speed, skill[0], out) {
                    self.early = 0.0;
                }
            }
            if self.wield.ready() && !matches!(self.wield.what, Do::Charge | Do::Admire | Do::Puzzle) {
                self.wield.go_on(if alt { Do::Aim } else if speed > 4.3 || self.idle > 14.0 { Do::Carry } else { Do::Ready });
            }
        } else {
            // ---- what is held in the hand: a tap, or held down and let go
            let free = self.wield.ready();
            if down && free && !self.spent && held > 0.20 && (hums && self.wield.load > 0 || !hums) {
                self.wield.go_on(Do::Charge);
                let was = self.wield.charge;
                self.wield.charge = (self.wield.charge + dt * if hums { 0.95 } else { 1.3 }).min(1.0);
                if hums && (was * 9.0) as i32 != (self.wield.charge * 9.0) as i32 {
                    out.push(Event::Sound { name: "arm.spit", at: eye + look * 1.2, loud: 0.25 + 0.4 * self.wield.charge });
                }
            }
            if !down && free && (let_go && !self.spent || self.early > 0.0) {
                (self.spent, self.early) = (true, 0.0);
                let c = self.wield.charge;
                if self.wield.swing(0.95 + 0.35 * skill[1]) {
                    self.wield.charge = c;
                    out.push(Event::Sound { name: if f.weight > 1.9 { "arm.heave" } else { "swish" }, at: eye, loud: 0.4 });
                    if hums && self.wield.load == 0 {
                        out.push(Event::Sound { name: "arm.dry", at: eye, loud: 0.4 });
                    }
                }
            }
            if self.wield.ready() && self.wield.what != Do::Charge && !looking {
                if alt && hums {
                    // held out in front of them, crackling
                    self.wield.go_on(Do::Warn);
                    if self.wield.load > 0 {
                        self.wield.charge = (self.wield.charge + dt * 2.6).min(0.55);
                        if self.rng.chance(dt * 9.0) {
                            out.push(Event::Sound { name: "arm.spit", at: eye + look * 1.2, loud: 0.45 });
                        }
                    }
                } else if alt {
                    self.wield.go_on(Do::Block);
                } else {
                    self.wield.go_on(if speed > 4.3 || self.idle > 14.0 { Do::Carry } else { Do::Ready });
                }
            }
        }
        // ---- and the works of it
        for d in self.wield.step(dt) {
            match d {
                Did::Heard(c) => out.push(Event::Worked { by: PLAYER, cue: c, at: eye }),
                Did::In(n) => self.owed.push(Owed::In(n)),
                Did::Lands(s) => {
                    let charge = self.wield.charge;
                    self.owed.push(Owed::Blow { s, charge, arm: if gun { bloom_core::life::fight::butt(&arm) } else { arm } });
                    if hums && self.wield.load > 0 {
                        self.climb[0] += 0.010 + 0.02 * charge;
                    }
                }
                Did::Done(_) => {}
            }
        }
    }

    /// Says whether anything came of it, if only a click.
    #[allow(clippy::too_many_arguments)]
    fn shoots(&mut self, arm: &Arm, eye: Vec3, look: Vec3, alt: bool, speed: f32, skill: f32, out: &mut Vec<Event>) -> bool {
        self.spent = true;
        let charge = self.wield.charge;
        let mut r = self.rng.fork("trigger");
        match self.wield.pull(&mut r, 0.0) {
            Pull::Bang => {
                let bow = self.wield.facts().is_some_and(|f| f.action == Action::Draw);
                let aimed = self.sight;
                let true_ = arm.has(Trick::True) && self.wield.heat < 0.12;
                // (whose hand that is says how far it shakes with one's own)
                let (shaky, sway) = self.her.map_or((1.0, 1.0), |h| (h.shaky, h.sway));
                let arm = &Arm { spread: arm.spread * shaky, ..*arm };
                let spread = if true_ { -arm.spread } else { arm.spread * (0.5 - 0.9 * aimed) + (speed.min(5.0) * 0.5 + 3.0 * (1.0 - skill) * (1.0 - 0.6 * aimed)) * sway + self.wield.heat * 2.2 };
                let from = eye + look * 0.35 - Vec3::Y * 0.05;
                let hot = if arm.has(Trick::Heat) { 1.0 + 0.5 * self.wield.heat } else { 1.0 };
                let (hot, c) = if bow { (0.35 + 0.65 * charge, 0.0) } else { (hot, charge) };
                let arm = if bow { Arm { speed: arm.speed * (0.45 + 0.55 * charge), ..*arm } } else { *arm };
                self.owed.push(Owed::Shot { from, look, spread, hot, charge: c, arm });
                if let Some(h) = self.her {
                    self.owed.push(Owed::Went(h));
                    self.mist = 1.0;
                }
                self.wield.charge = 0.0;
                self.flashes += 1;
                let up = (0.010 + 0.055 * arm.kick) * (1.0 - 0.25 * alt as u8 as f32) * (1.0 + 0.5 * charge);
                self.climb[0] = (self.climb[0] + up).min(0.16);
                self.climb[1] += self.rng.range(-0.5, 0.5) * up;
            }
            Pull::Click => {
                out.push(Event::Sound { name: "arm.dry", at: eye, loud: 0.5 });
                if self.ammo > 0 {
                    self.wield.reload(self.ammo.min(999) as u16, 0.35 + 0.35 * skill + 0.3 * self.know);
                }
            }
            Pull::Jam => {
                out.push(Event::Sound { name: "arm.dry", at: eye, loud: 0.7 });
                out.push(Event::Worked { by: PLAYER, cue: Cue::Latch, at: eye });
            }
            Pull::Not => return false,
            Pull::Wont => {
                // nothing closes. One feels it in the wrist
                self.climb[0] -= 0.006;
                self.owed.extend(self.her.map(Owed::Wont));
            }
        }
        true
    }

    pub fn view(&self, eye: Vec3, speed: f32) -> View {
        View { eye, sight: self.sight, turn: self.turn, run: (speed / 5.0).min(1.0) }
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    /// The weapon in the hand, for a frame: is the finger down, is the other button, is it to be loaded, or looked
    /// at? What the screen has to show of it at once: `shots` that have gone off, and what the camera does about it.
    #[func]
    fn trigger(&mut self, dt: f32, pull: bool, alt: bool, load: bool, admire: bool) -> VarDictionary {
        let speed = Vec3::new(self.play.vel.x, 0.0, self.play.vel.z).length();
        let (eye, look) = (self.play.eye, self.play.look);
        let skill = self.play.skill;
        let mut out = vec![];
        self.play.trig.frame(dt.min(0.1), pull, alt, load, admire, eye, look, speed, skill, &mut out);
        let mut then = Then::Nothing;
        if let Some(st) = self.sim.clone().as_ref().and_then(|s| s.stage.try_lock()).as_deref_mut() {
            let slot = self.play.slot;
            then = self.play.trig.pays(st, slot, eye, look);
        }
        self.news.extend(out);
        let t = &mut self.play.trig;
        let (shots, worked) = (std::mem::take(&mut t.flashes), std::mem::take(&mut t.worked));
        let mut d = vdict! { "shots" => shots as i64, "climb" => t.climb[0], "swerve" => t.climb[1], "sight" => t.sight, "charge" => t.wield.charge, "heat" => t.wield.heat, "worked" => worked, "glass" => t.wield.piece.map_or(1.0, |p| p.glass()) };
        if let Some(p) = t.wield.piece {
            d.set("weapon", &crate::arms::brief(&p));
        }
        // what whoever has been made into it would say: 0 yes; 1 there is nobody awake in it, 2 a child, 3 somebody she likes, 4 somebody who was born, 5 not before she has said who that is
        if let Some(h) = t.her {
            let no = match h.would { Would::Yes => 0, Would::No(Why::Dark) => 1, Would::No(Why::Child) => 2, Would::No(Why::Fond) => 3, Would::No(Why::Born) => 4, Would::No(Why::Named) => 5 };
            d.set("wont", no);
            d.set("mist", t.mist);
        }
        // (cups go to pieces under a sword as well, and one is told so)
        let then = self.then(then);
        if !then.is_empty() {
            d.set("then", &then);
        }
        d
    }
}

#[godot_api(secondary)]
impl BloomWorld {
    // ------------------------------------------------------------- for trying weapons on people

    /// Give somebody a weapon, with enough to feed it, and have them take it in hand. Its name comes back.
    #[func]
    fn arm_person(&self, id: i64, o: VarDictionary) -> GString {
        let st = |k: &str| o.get(k).map(|v| v.to_string()).unwrap_or_default();
        let Some(p) = crate::arms::made(&st("story"), &st("maker"), &st("class"), st("grade").parse().unwrap_or(2), st("seed").parse().unwrap_or(1)) else { return GString::new() };
        let id = id as bloom_core::life::person::Id;
        self.stage(|s| {
            let who = s.soc.p_mut(id);
            for q in who.bag.slots.iter_mut().filter(|q| q.as_ref().is_some_and(|q| q.arms().is_some())) {
                *q = None;
            }
            who.bag.add(Stack::armed(p));
            let f = feed(p.class);
            if f != 0 {
                who.bag.give(f, 60);
            }
            if let Some(a) = s.get_mut(id) {
                a.wield = Wield::default();
                a.wield.take(p, p.facts().load as u16, 4.0);
                a.hold = [0, id_of(p.class)];
                a.calm = 0.0;
            }
            GString::from(&p.facts().name)
        })
        .unwrap_or_default()
    }
    /// Have somebody wait where they are, looking at whoever is there.
    #[func]
    fn wait_here(&self, id: i64) {
        use bloom_core::life::live::{Stay, Step};
        self.stage(|s| {
            if let Some(e) = &mut s.soc.errands[id as usize] {
                // (they have all day)
                e.until = f64::MAX;
            }
            if let Some(a) = s.get_mut(id as u32) {
                a.plan.clear();
                a.plan.push_back(Step::Stay(Stay::Still));
                a.t = 0.0;
            }
        });
    }
    /// How somebody is, in a line: for whoever is watching from outside.
    #[func]
    fn how_is(&self, id: i64) -> GString {
        self.stage(|s| {
            let clock = s.soc.clock;
            let Some(a) = s.get(id as u32) else { return GString::from("nowhere") };
            let q = s.soc.p(id as u32);
            let b = &q.body;
            let t = format!(
                "{} {:?}/{:?}/{:?} daze {:.1} knee {:.1} | health {:.0} pain {:.2} shock {:.2} blood {:.2} limp {:.1?} alight {:.1} | {} fear {:.2} dread {:.2?} | {:?} {} in it{}",
                if q.alive() { if b.conscious() { "awake" } else { "out cold" } } else { "dead" }, a.stance, a.react, a.act, a.daze, a.knee, b.health(), b.pain, b.shock, b.blood, b.limp, b.alight,
                q.mood.top().0, q.mood.fear, q.lore.dread.first().map(|d| (d.now(clock.t), d.how)), a.wield.what, a.wield.load, a.say.as_ref().map_or(String::new(), |l| format!(" | \"{}\"", l.text)));
            // (and of whoever was put together what is the matter inside)
            let t = q.droid.as_ref().map_or(t.clone(), |d| {
                let w = b.wires.as_deref().cloned().unwrap_or_default();
                format!("{t} | {} current {:.1} s, dark {:.1}, voice {:.2}, smoulders {:.2}, run out {:.2}, torn {:.1?}, had {:.2} of enough; {}", if d.on { "on" } else { "OFF" }, w.fit, d.boot, w.garble, w.smoulder, w.low, w.torn, w.enough, d.describe())
            });
            GString::from(&t)
        })
        .unwrap_or_default()
    }
    /// Set one of them on another.
    #[func]
    fn set_on(&self, id: i64, foe: i64) {
        self.stage(|s| {
            if let Some(a) = s.get_mut(id as u32) {
                a.plan.clear();
                a.react = bloom_core::life::live::React::Fight { foe: foe as u32, t: 0.0 };
            }
        });
    }
    /// Have somebody struck with something: which kind of harm, how high up them, how far to their right, how hard,
    /// from which way.
    #[func]
    fn smite(&self, id: i64, how: i64, h: f32, side: f32, power: f32, dir: Vector3) {
        use bloom_core::life::item::How;
        let how = How::ALL[(how as usize).min(How::ALL.len() - 1)];
        let arm = Arm { how, damage: power, reach: if matches!(how, How::Gun | How::Heavy | How::Shot | How::Bow | How::Plasma | How::Beam | How::Blast) { 40.0 } else { 2.0 }, ..Arm::BARE };
        self.stage(|s| s.wound(id as u32, 0, h, side, &arm, 1.0, conv::g3(dir).normalize_or(Vec3::NEG_Z)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloom_arms::Piece;

    /// Somebody with a plain one of these in the hand, so many shots in it and so many more in the bag.
    fn holds(c: Class, load: u16, ammo: u32) -> Trigger {
        let p = Piece::plain(c);
        let mut t = Trigger { stack: Some(Stack { data: load as u32, ..Stack::armed(p) }), ammo, ..Trigger::default() };
        t.wield.take(p, load, 2.0);
        for _ in 0..90 {
            t.wield.step(1.0 / 60.0);
        }
        t
    }
    /// So many seconds of it, with this finger down or not; says how often it went off, or came down on something.
    fn go(t: &mut Trigger, secs: f32, pull: bool, load: bool) -> usize {
        let mut out = vec![];
        let was = t.owed.iter().filter(|o| !matches!(o, Owed::In(_))).count();
        for i in 0..(secs * 60.0).round() as i32 {
            t.frame(1.0 / 60.0, pull, false, load && i == 0, false, Vec3::Y * 1.6, Vec3::NEG_Z, 0.0, [0.5; 2], &mut out);
            for o in &t.owed {
                if let Owed::In(n) = o { t.wield.load += *n as u16 }
            }
            t.owed.retain(|o| !matches!(o, Owed::In(_)));
        }
        t.owed.iter().filter(|o| !matches!(o, Owed::In(_))).count() - was
    }

    /// The finger is on it before the last cartridge is home: it goes off as soon as it can, once, and not again until
    /// it is pulled again.
    #[test]
    fn a_finger_that_is_early_is_not_forgotten() {
        let mut t = holds(Class::Pistol, 3, 40);
        assert_eq!(go(&mut t, 0.1, false, true), 0);
        assert!(t.wield.what == Do::Load && t.wield.of > 0.5, "{:?} for {}", t.wield.what, t.wield.of);
        assert_eq!(go(&mut t, 6.0, true, false), 1);
        assert_eq!(go(&mut t, 0.5, false, false), 0);
        assert_eq!(go(&mut t, 0.5, true, false), 1);
    }
    /// A tap just before a rifle is ready again counts; one long before that does not, or people would shoot when they
    /// have thought better of it.
    #[test]
    fn a_tap_is_remembered_for_a_moment() {
        let shots = |ahead: f32| {
            let mut t = holds(Class::Rifle, 5, 40);
            assert_eq!(go(&mut t, 0.1, true, false), 1);
            let left = t.wield.of - t.wield.t;
            assert!(left > 0.5, "a rifle is worked by hand: {left}");
            assert_eq!(go(&mut t, left - ahead, false, false), 0);
            go(&mut t, 0.05, true, false) + go(&mut t, 1.0, false, false)
        };
        assert_eq!((shots(0.15), shots(0.5)), (1, 0));
    }
    /// And so does a second blow while the first is still on its way.
    #[test]
    fn one_blow_follows_another() {
        let mut t = holds(Class::Mace, 0, 0);
        let mut n = go(&mut t, 0.05, true, false) + go(&mut t, 0.1, false, false);
        let left = t.wield.of - t.wield.t;
        assert!(matches!(t.wield.what, Do::Swing(_)) && left > 0.3);
        n += go(&mut t, left - 0.25, false, false);
        n += go(&mut t, 0.05, true, false) + go(&mut t, 2.0, false, false);
        assert_eq!(n, 2);
    }
}
