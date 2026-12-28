//! What an animal notices, and what it makes of it.
//!
//! Nobody leads a herd and nobody plans a hunt. Each of them looks round a few times a second, and once
//! every few seconds, when nothing is the matter, asks its own body what it wants: water, food, sleep,
//! company. That a herd goes to the river at dusk, or a pack brings down the one that limps, comes of all
//! of them doing so at once in the same place.

use super::nature::*;
use super::*;

/// What one look round found.
#[derive(Default)]
struct View {
    /// how bad, from where, and is it on its way here
    fear: Option<(f32, Vec3, bool)>,
    /// worth looking at, no more
    odd: Option<Vec3>,
    /// to be hunted: the lower the easier
    prey: Option<(f32, Id)>,
    /// somebody has come between it and its young
    foe: Option<(f32, Id)>,
}

impl Stage {
    /// So many times a second: who is about, and is anybody running?
    pub(super) fn look_about_beast(&mut self, c: &mut Creature, r: &mut Reader, sun: f32) {
        let (n, q) = (nature(c.kind), c.kind());
        let me = c.pos;
        let asleep = c.doing == Doing::Sleep;
        // ---- company
        let (mut many, mut mid, mut vel, mut caught, mut up) = (0.0f32, Vec3::ZERO, Vec3::ZERO, None, 0.0f32);
        for o in &self.herd {
            if o.id == 0 || o.id == c.id || o.pack != c.pack || !o.alive() {
                continue;
            }
            let d = (o.pos - me).length();
            if d > 46.0 {
                continue;
            }
            many += 1.0;
            mid += o.pos;
            vel += o.vel;
            up += o.air as u8 as f32;
            // fear goes from one to the next, and takes a moment over each
            if o.alarm > 0.55 && o.alarm > c.alarm + 0.08 && d < 13.0 && caught.is_none_or(|k: (f32, Vec3)| o.alarm > k.0) {
                caught = Some((o.alarm, o.from));
            }
        }
        c.kin = many;
        if many > 0.0 {
            (c.kin_at, c.kin_vel) = (mid / many, vel / many);
            c.kin_up = up / many;
        }
        let v = self.view(c, n, q, r, sun, asleep);
        // ---- nothing with a mother goes unguarded
        if let Some((d, id)) = v.foe {
            // (out of breath she stands in the way, and goes for it only if it comes right up to them)
            if d < if c.pant > 0.0 { 3.5 } else { 9.0 } && !matches!(c.urge, Urge::Hunt(_)) && c.hp > q.hp * 0.3 {
                // a short rush: she does not leave them alone for longer than that
                (c.urge, c.t, c.alarm, c.chase) = (Urge::Hunt(id), 0.0, 1.0, (n.wind - 5.0).max(0.0));
                self.cry(c, true);
                return;
            }
        }
        if let Some((bad, from, close)) = v.fear {
            if bad > 0.5 || close {
                self.startle(c, from, bad);
                return;
            }
            if c.alarm < 0.35 && !matches!(c.urge, Urge::Hunt(_) | Urge::Flee(_)) {
                // up goes every head
                (c.alarm, c.from) = (0.40, from);
                (c.urge, c.t) = (Urge::Alert(from), 0.0);
                if c.kind == MARMOT || c.kind == CHAMOIS || c.kind == CROW || c.kind == GOOSE {
                    self.cry(c, true);
                }
            }
            return;
        }
        if let Some((bad, from)) = caught {
            self.startle(c, from, bad * 0.94);
            return;
        }
        if let Some(at) = v.odd.filter(|_| matches!(c.urge, Urge::Graze | Urge::Rest) && c.rng(3) < 0.4) {
            (c.urge, c.t) = (Urge::Alert(at), 0.0);
            return;
        }
        if let Urge::Hunt(_) | Urge::Stalk(_) = c.urge {
            return;
        }
        if let Some((_, id)) = v.prey.filter(|_| !matches!(c.urge, Urge::Flee(_) | Urge::Spar(_)) && c.pant <= 0.0) {
            c.t = 0.0;
            c.chase = 0.0;
            c.urge = if matches!(c.kind, SOLIFUGE | RASPER | RUST_RAT | SHARK) { Urge::Hunt(id) } else { Urge::Stalk(id) };
        }
    }

    /// Is that one worth its while, and can it be got at?
    fn fair_game(&self, c: &Creature, n: &Nature, q: &Kind, o: &Creature) -> bool {
        let on = nature(o.kind);
        let small = on.mass * (0.25 + 0.75 * o.grown(self.soc.clock.t));
        let class = if on.way == Way::Fin { nature::FISH } else if small < 6.0 { SMALL } else if small < 75.0 { MIDDLING } else { LARGE };
        let fits = n.eats & class != 0 && small < n.mass * if c.kin > 1.0 && q.herd.1 > 2 { 9.0 } else { 2.8 };
        // (what only wants the blood does not ask how large it is)
        let drinks = n.eats & BLOOD != 0 && small > 4.0 && on.eats & SORE == 0;
        let away = (on.wet == Wet::Lives || o.depth > 0.6) && n.wet == Wet::Dry || o.air && !c.air && !n.flies();
        // (a wolf does not get up for a finch, unless it has come to that)
        let scrap = small < n.mass * 0.012 && c.fed > 0.15 && on.way != Way::Fin && n.eats & BUGS == 0;
        (fits || drinks) && !away && !scrap && o.kind != c.kind && o.alive() && !o.kind().machine && (o.owner != PLAYER || c.fed < 0.25)
    }

    fn view(&self, c: &mut Creature, n: &Nature, q: &Kind, r: &mut Reader, sun: f32, asleep: bool) -> View {
        let mut v = View::default();
        let me = c.pos;
        let age = c.grown(self.soc.clock.t);
        let tame = c.coat().tame;
        let hungry = c.fed < 0.62 && c.pant <= 0.0 && c.owner == 0 && age > 0.8 && n.awake(self.soc.clock.hour(), sun);
        let sees = if n.way == Way::Fin { 7.0 } else { n.wary * if asleep { 0.35 } else { 1.0 } * if n.hours == Hours::Day && sun < 0.0 { 0.6 } else { 1.0 } };
        let reach = sees.max(if hungry && n.meat() { 34.0 } else { 0.0 }).max(6.0);
        let wind = self.you.sky.wind;
        let air = wind.length();
        let pack = c.kin + 1.0;
        // a mother is bold for as long as they are small
        let guards = n.guards > 0.0 && !c.genes.male && self.herd.iter().any(|o| o.mother == c.id && o.id != 0 && o.alive() && (o.pos - me).length() < 22.0);
        let night = sun < 0.0;
        for s in self.near(me, reach).filter(|s| s.id != c.id && !s.kept && !(s.down && matches!(s.kind, Being::Beast))) {
            let to = s.pos - me;
            let d = to.length();
            match s.kind {
                Being::Person | Being::You => {
                    if s.id == c.owner || s.down {
                        continue;
                    }
                    let calm = (if s.id == PLAYER { c.trust } else if c.owner != 0 { 0.85 } else { 0.0 } + tame * 0.22).min(1.0);
                    // stillness and going low are both a kind of invisibility, and so is the dark. But not to a nose
                    let speed = s.vel.length();
                    let mut seen = if s.sneak { 0.5 } else { 1.0 } * if speed < 0.2 { 0.65 } else if speed > 3.0 { 1.5 } else { 1.0 } * (0.45 + 0.55 * s.lit.max(if night { 0.0 } else { 0.6 }));
                    if air > 1.5 && !n.flies() && n.way == Way::Foot {
                        let down = (me.x - s.pos.x) * wind.x + (me.z - s.pos.z) * wind.y;
                        if down > 0.6 * d * air {
                            seen = seen.max(0.95);
                        }
                    }
                    let near = d / (seen * (1.0 - calm)).max(0.02);
                    let grown = s.id == PLAYER || self.soc.p(s.id).adult(&self.soc.clock);
                    if guards && d < 8.0 * n.guards && grown && n.guards > c.rng(11) {
                        v.foe = Some((d, s.id));
                    }
                    let bad = n.dread >= 0.75 && q.harm > 0.0;
                    let bitter = matches!(c.kind, TICK | RASPER | LANCET | TEAR_MOTH | PITJAW | SOLIFUGE | CYST_SOW | CRACKER | SHARK | SLOUGH_EEL);
                    if (bad || bitter) && c.owner == 0 && grown && s.lit > 0.0 && c.pant <= 0.0 && age > 0.8 && c.trust < 0.3 {
                        // it knows what people are, and is only as brave as it is empty
                        let keen = if bitter { 0.80 } else { 0.30 + if night { 0.12 } else { 0.0 } + if pack > 2.0 { 0.06 } else { 0.0 } };
                        let range = match c.kind { PITJAW => 3.2, CROCODILE => 7.0, TICK => 14.0, SHARK => 24.0, _ => 20.0 } * seen.min(1.2);
                        let wet = n.wet == Wet::Lives;
                        let out = if wet { self.waded(s.pos) } else { self.outside(s.pos) };
                        if c.fed < keen && d < range && out && v.prey.is_none_or(|p| d < p.0) {
                            v.prey = Some((d, s.id));
                        }
                    }
                    if n.way == Way::Fin {
                        // whatever comes wading
                        if d < 3.4 && speed > 0.2 && n.dread < 0.5 && self.waded(s.pos) {
                            v.fear = Some((0.9, s.pos, true));
                        }
                        continue;
                    }
                    if c.owner != 0 && c.pen <= 0.0 || c.pen > 0.0 && d > 2.0 {
                        continue;
                    }
                    let shy = if q.bold >= 0.4 { 0.35 } else { 1.0 };
                    let run = sees * 0.40 * shy;
                    if near < run && near < 60.0 && v.fear.is_none_or(|f| 1.0 - near / run > f.0) {
                        v.fear = Some(((1.1 - near / run * 0.5).min(1.0), s.pos, d < 3.0));
                    } else if near < sees * 0.80 && speed > 0.2 && v.fear.is_none() {
                        v.fear = Some((0.3, s.pos, false));
                    }
                }
                Being::Machine => v.fear = Some((1.0, s.pos, true)),
                Being::Beast => {
                    let Some(o) = self.beast(s.id) else { continue };
                    if o.kind().machine {
                        continue;
                    }
                    let on = nature(o.kind);
                    let small = on.mass * (0.25 + 0.75 * o.grown(self.soc.clock.t));
                    // ---- does it eat the likes of me?
                    let mine = n.mass * (0.25 + 0.75 * age);
                    let eats = on.meat() && o.owner == 0 && o.kind != c.kind && on.eats & n.class() != 0 && mine < on.mass * if o.kin > 1.0 { 8.0 } else { 3.0 };
                    if eats {
                        // one that lies full in the sun is a neighbour, and one that is up is something else
                        let up = match o.urge { Urge::Hunt(k) if k == c.id => 1.6, Urge::Hunt(_) => 1.2, Urge::Stalk(_) => 0.42, Urge::Sleep | Urge::Rest | Urge::Feed(_) => 0.35, _ => 0.8 };
                        let safe = sees * 0.55 * up;
                        if guards && small < n.mass * 1.5 && d < 7.0 {
                            v.foe = Some((d, s.id));
                        } else if d < safe && (o.air == c.air || d < 12.0) {
                            let bad = (1.15 - d / safe * 0.6).min(1.0);
                            if v.fear.is_none_or(|f| bad > f.0) {
                                v.fear = Some((bad, s.pos, d < 4.0));
                            }
                        } else if d < sees * 0.8 && up > 0.5 && v.fear.is_none() {
                            v.fear = Some((0.3, s.pos, false));
                        }
                    }
                    // ---- and do I eat the likes of it?
                    if hungry && self.fair_game(c, n, q, o) {
                        // the slow, the small and the one that strays: that is all the choosing there is
                        let ease = d + o.hp / o.kind().hp * 7.0 + o.grown(self.soc.clock.t) * 7.0 + (o.kin * 0.5).min(4.0) + o.alarm * 5.0 - (o.limp > 0) as u8 as f32 * 7.0 + if self.near(o.pos, 9.0).any(|p| matches!(p.kind, Being::Person | Being::You)) { 16.0 } else { 0.0 };
                        let range = match c.kind { PITJAW => 3.0, CROCODILE => 9.0, HERON => 5.0, EAGLE | OWL | OSSIFRAGE => 40.0, _ => 32.0 };
                        if d < range && v.prey.is_none_or(|p| ease < p.0) && (d < 9.0 || space::sight(r, me + Vec3::Y * q.size[1] * 0.8, s.pos + Vec3::Y * 0.4) > 0.1) {
                            v.prey = Some((ease, s.id));
                        }
                    }
                }
            }
        }
        v
    }

    /// Does whoever stands there stand in water?
    pub(super) fn waded(&self, at: Vec3) -> bool {
        self.store.get(at.x.floor() as i32, (at.y + 0.3).floor() as i32, at.z.floor() as i32).is_some_and(|s| crate::world::block::fast()[crate::world::block::id(s) as usize].kind == crate::world::block::Kind::Liquid)
    }

    /// Something is wrong. What it does about it is a matter of what it is.
    pub(super) fn startle(&mut self, c: &mut Creature, from: Vec3, bad: f32) {
        let (n, q) = (nature(c.kind), c.kind());
        let fresh = c.alarm < 0.5;
        c.alarm = c.alarm.max(bad.clamp(0.6, 1.0));
        c.from = from;
        if matches!(c.kind, TORTOISE | IRON_SNAIL | JELLYFISH) || matches!(c.urge, Urge::Hunt(_)) && c.hp > q.hp * 0.35 {
            return;
        }
        if q.bold >= 0.4 && c.hp > q.hp * 0.45 && n.mass > 60.0 && !n.meat() {
            // the great ones turn round and look at it first
            if (c.pos - from).length() > 7.0 || c.rng(5) > n.guards {
                if fresh {
                    (c.urge, c.t) = (Urge::Alert(from), 0.0);
                    self.cry(c, true);
                }
                return;
            }
        }
        if !matches!(c.urge, Urge::Flee(_)) {
            c.t = 0.0;
            c.chase = 0.0;
            if fresh {
                self.cry(c, true);
            }
        }
        c.urge = Urge::Flee(from);
        c.perch = false;
        if n.way == Way::Wing && !matches!(c.kind, HEN) {
            c.air = true;
            c.goal = None;
        }
    }

    /// Nothing is the matter. What does it want?
    pub(super) fn choose(&mut self, c: &mut Creature, r: &mut Reader, sun: f32) {
        let (n, q) = (nature(c.kind), c.kind());
        let me = c.pos;
        let mut g = Rng::new(hash(c.id as u64, &[(self.time * 4.0) as i64, 77]));
        c.seek = g.range(2.5, 6.0);
        let now = self.soc.clock.t;
        let age = c.grown(now);
        let hour = self.soc.clock.hour();
        // ---- somebody's
        if c.owner != 0 && c.pen < 0.0 || c.owner == PLAYER && c.pen <= 0.0 {
            if !matches!(c.urge, Urge::Heel(_)) {
                (c.urge, c.t) = (Urge::Heel(c.owner), 0.0);
            }
            return;
        }
        // ---- small, and there is a mother
        if age < 0.75 && c.mother != 0 {
            if self.beast(c.mother).is_some_and(|m| m.alive() && (m.pos - me).length() < 70.0) {
                (c.urge, c.t) = (Urge::Follow(c.mother), 0.0);
                return;
            }
            c.mother = 0;
        }
        if n.way == Way::Cloud {
            self.waft(c, &mut g, sun);
            return;
        }
        if n.way == Way::Fin {
            c.urge = Urge::Roam;
            c.goal = None;
            return;
        }
        let awake = n.awake(hour, sun);
        let away = |p: Vec3| (p.x - me.x).hypot(p.z - me.z);
        // ---- the flock is up already
        if n.way == Way::Wing && c.kin > 1.0 && !c.air && c.kin_up > 0.45 && awake {
            c.goal = Some(c.kin_at + Vec3::new(g.range(-8.0, 8.0), 0.0, g.range(-8.0, 8.0)));
            (c.urge, c.air, c.perch, c.t) = (Urge::Roam, true, false, 0.0);
            return;
        }
        // ---- bed
        if !awake && n.hours == Hours::Dusk && sun > 0.0 && c.rest > 0.25 && c.alarm < 0.3 {
            // the middle of the day goes by lying down, with the head up, and now and then a mouthful
            if g.chance(0.72) {
                (c.urge, c.t, c.seek) = (Urge::Rest, 0.0, g.range(18.0, 50.0));
                if !matches!(c.doing, Doing::Lie) {
                    c.goal = self.seek(me, 26.0, |p| p.cover as f32, |p| p.tree_at);
                }
                return;
            }
        } else if (!awake || c.rest < 0.12) && c.alarm < 0.3 {
            self.to_bed(c, n, r, &mut g);
            return;
        }
        if matches!(c.urge, Urge::Sleep | Urge::Perch) && c.rest < 0.75 && !(awake && g.chance(0.2)) {
            return;
        }
        // ---- drink
        if c.water < 0.38 && !matches!(c.urge, Urge::Drink) {
            if c.depth > 0.05 {
                (c.urge, c.goal, c.t) = (Urge::Drink, None, 0.0);
                return;
            }
            if let Some(w) = self.seek(me, 104.0, |p| (p.water > 0) as u8 as f32 * (1.0 + (p.water < 12) as u8 as f32), |p| p.wet_at) {
                (c.urge, c.goal, c.t) = (Urge::Drink, Some(w), 0.0);
                if n.way == Way::Wing && away(w) > 9.0 {
                    c.air = true;
                }
                return;
            }
            // none that it knows of: it makes do with the dew
            c.water = 0.7;
        }
        // ---- what is dead already
        if n.eats & (CARRION | BONES) != 0 && c.fed < 0.8 {
            let nose = if n.flies() { 120.0 } else { 55.0 };
            let bones = n.eats & BONES != 0;
            let found = self.herd.iter().filter(|o| o.id != 0 && !o.alive() && !o.kind().machine && o.kind != c.kind && (o.left > 0.12 || bones && o.left > 0.02) && nature(o.kind).way != Way::Cloud && nature(o.kind).mass > 0.4 && away(o.pos) < nose).min_by(|a, b| away(a.pos).total_cmp(&away(b.pos))).map(|o| (o.id, o.pos));
            if let Some((id, at)) = found {
                (c.urge, c.goal, c.t) = (Urge::Feed(id), Some(at), 0.0);
                if n.way == Way::Wing && away(at) > 8.0 {
                    c.air = true;
                }
                return;
            }
        }
        // ---- the season
        let season = self.soc.clock.season();
        let rut = n.rut >= 0.0 && { let d = (season - n.rut).rem_euclid(4.0); d.min(4.0 - d) < 0.36 };
        if rut && c.genes.male && age >= 1.0 && c.hp > q.hp * 0.7 && n.horned != Horned::She(1.0) && g.chance(0.35) {
            let rival = self.herd.iter().find(|o| o.id != 0 && o.id != c.id && o.kind == c.kind && o.genes.male && o.alive() && o.grown(now) >= 1.0 && away(o.pos) < 20.0 && !matches!(o.urge, Urge::Flee(_)) && o.pant <= 0.0).map(|o| o.id);
            if let Some(id) = rival.filter(|_| n.way == Way::Foot && n.mass > 20.0 && !n.meat() && c.pant <= 0.0) {
                (c.urge, c.t) = (Urge::Spar(id), 0.0);
                return;
            }
            c.act(Doing::Rut, g.range(2.0, 4.0));
            self.cry(c, false);
            c.urge = Urge::Graze;
            return;
        }
        if n.way == Way::Wing {
            self.choose_bird(c, n, r, &mut g, sun);
            return;
        }
        // ---- too far from the others
        if c.kin > 0.0 && c.pen <= 0.0 {
            let d = away(c.kin_at);
            let wide = 5.0 + q.size[2] * 2.2 + c.kin * 0.5;
            if d > wide * 1.5 || d > wide && c.kin_vel.length() > 0.5 {
                c.goal = Some(c.kin_at + Vec3::new(g.range(-wide, wide), 0.0, g.range(-wide, wide)) * 0.4 + c.kin_vel * 3.0);
                (c.urge, c.t) = (Urge::Roam, 0.0);
                return;
            }
        }
        // ---- eat
        if c.fed < 0.90 || !n.meat() && c.fed < 0.97 {
            if self.to_table(c, n, &mut g) {
                return;
            }
            if n.meat() && c.fed < 0.62 {
                // what it has in its nose it goes up to, as near as it may without being noticed; from there it is eyes
                // and patience. (Whoever waits for its dinner to come by does not go looking for it)
                if !matches!(c.kind, PITJAW | CROCODILE | HERON | VIPER) && c.pant <= 0.0 {
                    let nose = if n.flies() { 135.0 } else { 115.0 };
                    let scent = self.herd.iter().filter(|o| o.id != 0 && o.id != c.id && self.fair_game(c, n, q, o)).map(|o| (away(o.pos), o.pos)).filter(|e| e.0 < nose && (e.1 - c.home).length() < 175.0).min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((_, at)) = scent.filter(|e| e.0 > 25.0) {
                        (c.urge, c.goal, c.t) = (Urge::Roam, Some(at + (me - at).normalize_or_zero() * 22.0), 0.0);
                        return;
                    }
                }
                // nothing here: it goes to look
                let far = if c.kin > 1.0 { 60.0 } else { 44.0 };
                let a = c.yaw + g.range(-0.9, 0.9);
                let mut to = me + dir_of(a) * g.range(0.5, 1.0) * far;
                if (to - c.home).length() > 130.0 {
                    to = c.home + Vec3::new(g.range(-40.0, 40.0), 0.0, g.range(-40.0, 40.0));
                }
                (c.urge, c.goal, c.t) = (Urge::Roam, Some(to), 0.0);
                return;
            }
        }
        // ---- nothing at all: this and that
        c.urge = Urge::Graze;
        let hot = self.you.sky.temp > 26.0 && (11.0..16.0).contains(&hour);
        let k = g.f32();
        if k < if n.meat() { 0.45 } else if hot { 0.55 } else { 0.20 } && c.pen <= 0.0 {
            (c.urge, c.t, c.seek) = (Urge::Rest, 0.0, g.range(14.0, 40.0));
            if hot {
                if let Some(p) = self.seek(me, 30.0, |p| p.cover as f32, |p| p.tree_at) {
                    c.goal = Some(p);
                }
            }
        } else if k < 0.62 {
            let v: &[Doing] = if q.size[1] > 2.4 { &[Doing::Alert, Doing::Browse] } else if n.meat() { &[Doing::Scratch, Doing::Shake, Doing::Groom, Doing::Alert] } else { &[Doing::Scratch, Doing::Shake, Doing::Alert, Doing::Groom, Doing::Stand] };
            let d = *g.pick(v);
            c.act(d, match d { Doing::Shake => 0.9, Doing::Scratch => 2.2, _ => g.range(2.0, 5.0) });
        } else {
            let far = if c.pen > 0.0 { c.pen } else { 14.0 };
            let mid = if c.pen > 0.0 { c.home } else { me };
            c.goal = Some(mid + Vec3::new(g.range(-1.0, 1.0), 0.0, g.range(-1.0, 1.0)) * far);
            (c.urge, c.t) = (Urge::Roam, 0.0);
        }
    }

    /// Where the food is, for whoever does not have to catch it.
    fn to_table(&mut self, c: &mut Creature, n: &Nature, g: &mut Rng) -> bool {
        let me = c.pos;
        if c.pen > 0.0 {
            c.urge = Urge::Graze;
            if g.chance(0.3) {
                c.goal = Some(c.home + Vec3::new(g.range(-1.0, 1.0), 0.0, g.range(-1.0, 1.0)) * c.pen);
                (c.urge, c.t) = (Urge::Roam, 0.0);
            }
            return true;
        }
        let eats = n.eats;
        if eats & !(SMALL | MIDDLING | LARGE | nature::FISH | CARRION | BONES | BLOOD) == 0 {
            return false;
        }
        // into the fields when nobody is there to see it
        let bold = self.soc.clock.is_night() || c.fed < 0.3;
        let folk = self.near(me, 26.0).any(|s| matches!(s.kind, Being::Person | Being::You) && !s.down);
        let worth = move |p: &lay::Plot| {
            let mut v = 0.0;
            if eats & GRASS != 0 { v += p.grass as f32 }
            if eats & (LEAF | SWEET) != 0 { v += (p.cover > 0) as u8 as f32 * 6.0 + p.grass as f32 * 0.4 }
            if eats & BUGS != 0 { v += 3.0 + p.grass as f32 * 0.3 }
            if eats & CROP != 0 { v += if bold && !folk { p.crop as f32 * 4.0 } else { 0.0 } + p.grass as f32 * 0.3 }
            if eats & SORE != 0 { v += p.sore as f32 }
            if eats & RUST != 0 { v += p.rust as f32 }
            v
        };
        let here = self.plot_at(me.x, me.z).map_or(0.0, |p| worth(&p));
        if here > 3.0 && !g.chance(0.12) {
            c.urge = Urge::Graze;
            return true;
        }
        let Some(to) = self.seek(me, 52.0, |p| worth(p) - 1.0, |p| if p.crop > 3 { p.crop_at } else if p.cover > 0 && eats & LEAF != 0 && eats & GRASS == 0 { p.tree_at } else { (4, 4) }) else {
            c.urge = Urge::Graze;
            return here > 0.0;
        };
        if (to - me).length() < 5.0 {
            c.urge = Urge::Graze;
        } else {
            (c.urge, c.goal, c.t) = (Urge::Roam, Some(to + Vec3::new(g.range(-3.0, 3.0), 0.0, g.range(-3.0, 3.0))), 0.0);
        }
        true
    }

    fn to_bed(&mut self, c: &mut Creature, n: &Nature, r: &mut Reader, g: &mut Rng) {
        let me = c.pos;
        c.seek = g.range(8.0, 16.0);
        if matches!(c.urge, Urge::Sleep) {
            return;
        }
        if n.way == Way::Wing && matches!(n.home, Home::Roost | Home::Nest) && !matches!(c.kind, CRANE | FLAMINGO | GROUSE | GOOSE | DUCK | HEN | GULL | LANCET) {
            if c.perch {
                (c.urge, c.t) = (Urge::Sleep, 0.0);
            } else if !(c.air && c.goal.is_some()) {
                let near = if c.kin > 0.0 { c.kin_at } else { me };
                if let Some(p) = self.perch_by(r, near, 40.0, g) {
                    (c.goal, c.air, c.urge, c.t) = (Some(p), true, Urge::Perch, 0.0);
                } else {
                    (c.urge, c.t) = (Urge::Sleep, 0.0);
                }
            }
            return;
        }
        let far = (c.home - me).length();
        if matches!(n.home, Home::Den | Home::Burrow | Home::Hive) && (4.0..140.0).contains(&far) && c.pen <= 0.0 {
            (c.urge, c.goal, c.t) = (Urge::Roam, Some(c.home), 0.0);
            return;
        }
        // or under something, by the others
        if c.pen <= 0.0 && n.wet != Wet::Both && c.kin < 3.0 && g.chance(0.6) && !self.plot_at(me.x, me.z).is_some_and(|p| p.cover > 2) {
            if let Some(p) = self.seek(me, 36.0, |p| p.cover as f32, |p| p.tree_at) {
                if (p - me).length() > 5.0 {
                    (c.urge, c.goal, c.t) = (Urge::Roam, Some(p), 0.0);
                    return;
                }
            }
        }
        (c.urge, c.t) = (Urge::Sleep, 0.0);
    }

    fn choose_bird(&mut self, c: &mut Creature, n: &Nature, r: &mut Reader, g: &mut Rng, sun: f32) {
        let me = c.pos;
        let hunts = n.meat() && n.eats & nature::FISH == 0 || n.eats & CARRION != 0 && n.mass > 4.0;
        let k = g.f32();
        let wander = |g: &mut Rng, d: f32| me + dir_of(g.range(-3.1, 3.1)) * g.range(0.4, 1.0) * d;
        if hunts && !matches!(c.kind, CROW | GULL) {
            // round and round, for as long as the air carries; or on a branch, watching
            if matches!(c.kind, OWL) || k < 0.35 || sun < 0.05 {
                if let Some(p) = self.perch_by(r, me, 46.0, g) {
                    (c.goal, c.air, c.urge, c.t, c.seek) = (Some(p), true, Urge::Perch, 0.0, g.range(16.0, 40.0));
                    return;
                }
            }
            if c.kind != LANCET {
                (c.urge, c.air, c.goal, c.t, c.seek) = (Urge::Soar, true, Some(wander(g, 40.0)), 0.0, g.range(24.0, 60.0));
                return;
            }
        }
        // water birds stay by the water
        if matches!(c.kind, HERON | DUCK | FLAMINGO | GOOSE | CRANE) && c.depth <= 0.0 && k < 0.5 {
            if let Some(w) = self.seek(me, 90.0, |p| (p.water > 0) as u8 as f32 * if c.kind == HERON && p.water > 13 { 0.2 } else { 1.0 }, |p| p.wet_at) {
                let far = (w - me).length();
                (c.urge, c.goal, c.t) = (Urge::Roam, Some(w), 0.0);
                c.air = far > 14.0;
                return;
            }
        }
        if k < 0.62 || c.air && k < 0.8 {
            c.urge = Urge::Graze;
            if c.air {
                let to = wander(g, 24.0);
                (c.urge, c.goal, c.t) = (Urge::Roam, Some(to), 0.0);
            }
            c.seek = g.range(6.0, 16.0);
        } else if k < 0.80 {
            c.goal = Some(wander(g, 9.0));
            (c.urge, c.t) = (Urge::Roam, 0.0);
        } else if matches!(c.kind, CROW | GULL) && k < 0.92 {
            if let Some(p) = self.perch_by(r, me, 40.0, g) {
                (c.goal, c.air, c.urge, c.t, c.seek) = (Some(p), true, Urge::Perch, 0.0, g.range(8.0, 24.0));
            }
        } else if c.kind != HEN {
            (c.goal, c.air, c.urge, c.t) = (Some(wander(g, 70.0)), true, Urge::Roam, 0.0);
        }
    }

    /// Clouds of small things go where what they live on is: flowers, lamps, each other.
    fn waft(&mut self, c: &mut Creature, g: &mut Rng, sun: f32) {
        let me = c.pos;
        c.seek = g.range(3.0, 8.0);
        c.air = true;
        let around = |g: &mut Rng, m: Vec3, d: f32| m + Vec3::new(g.range(-d, d), 0.0, g.range(-d, d));
        (c.urge, c.t) = (Urge::Roam, 0.0);
        c.goal = Some(match c.kind {
            // out for an hour, and home again
            BEES => if g.chance(0.4) { around(g, c.home, 2.0) } else { self.seek(c.home, 24.0, |p| p.grass as f32, |p| (p.grass % 8, 4)).unwrap_or(around(g, c.home, 9.0)) },
            MOTH | TEAR_MOTH => {
                // whichever way it is brighter
                let lamp = |s: &Stage, p: Vec3| { let l = s.store.light(p.x as i32, p.y as i32 + 1, p.z as i32); (l >> 8 & 15) + (l >> 4 & 15) + (l & 15) };
                let mut best = (lamp(self, me), around(g, me, 6.0));
                for _ in 0..8 {
                    let p = around(g, me, 14.0);
                    let l = lamp(self, p);
                    if l > best.0 {
                        best = (l, p);
                    }
                }
                best.1
            }
            STARLING if sun < 0.25 && sun > -0.05 => {
                // before they settle for the night they do what nobody has explained
                c.seek = g.range(1.5, 4.0);
                (c.urge, c.up) = (Urge::Soar, g.range(9.0, 26.0));
                around(g, if c.kin > 0.0 { c.kin_at } else { me }, 26.0)
            }
            STARLING | FINCH if sun < -0.02 || !g.chance(0.45) => {
                // down among the grass, or in the tree for the night
                c.seek = g.range(9.0, 24.0);
                (c.air, c.urge) = (false, if sun < -0.02 { Urge::Sleep } else { Urge::Graze });
                me
            }
            _ => {
                let m = if c.kin > 0.0 && g.chance(0.6) { c.kin_at } else if (me - c.home).length() > 60.0 { c.home } else { me };
                around(g, m, if c.kind == BAT { 22.0 } else { 12.0 })
            }
        });
    }

    /// A voice. In alarm it carries further, and everybody of the kind knows what it means.
    pub(super) fn cry(&mut self, c: &mut Creature, alarm: bool) {
        let q = c.kind();
        if q.call.is_empty() || c.mute > 0.0 {
            return;
        }
        c.mute = if alarm { 1.6 } else { 3.0 };
        c.voice = 1.0;
        let n = nature(c.kind);
        let loud = if alarm { 0.85 } else { 0.55 } * (0.45 + (n.mass.max(0.2) / 60.0).powf(0.22)).clamp(0.35, 1.35);
        self.events.push(Event::Sound { name: q.call, at: c.pos + Vec3::Y * q.size[1] * 0.8, loud });
    }
}

impl Creature {
    /// A number of its own that changes every second or so.
    pub(super) fn rng(&self, k: i64) -> f32 {
        hash01(self.id as u64, &[(self.t * 0.8) as i64, k])
    }
    /// Do something for a while.
    pub(super) fn act(&mut self, d: Doing, secs: f32) {
        (self.busy, self.busy_t) = (d, secs);
    }
}
