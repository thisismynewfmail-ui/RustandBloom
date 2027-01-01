//! How people pass the time: with what there is in the room.
//!
//! Nobody is told to play the piano. Whoever has nothing better to do looks round, and of what
//! stands within a few steps takes up the thing that answers what they are short of (`serves` in
//! `handle.rs`), is to their taste, and is free. They go there, do it with their own hands, and
//! are the better for it by as much as the player would be. What is picked up is put down again.
//! Out of sight it is the same, by and large: `Society::dabble`.

use super::handle::{gesture, serves, sound_of, teaches};
use super::item::goods;
use super::live::*;
use super::estate::Place;
use super::mind::{Errand, Goal};
use super::person::*;
use super::society::*;
use super::stage::*;
use crate::anim::clip::Act;
use crate::anim::Stance;
use crate::rng::Rng;
use crate::world::berths;
use crate::world::props::{self, p, Prop, Use, AWAY};
use glam::Vec3;

/// How near the player has to be for the drawers people open to be seen to open.
const SEEN: f32 = 22.0;

/// Whom it draws, apart from what they are short of.
fn taste(q: &Person, u: Use) -> f32 {
    let has = |t: &str| q.has_tag(t);
    let more = |v: bool, k: f32| if v { k } else { 1.0 };
    match u {
        Use::Read(_) | Use::Write | Use::Study(_) => more(has("bookish"), 2.0) * more(has("clever"), 1.3),
        Use::Music(_) => more(has("musical"), 2.4),
        Use::Paint => more(has("musical") || has("dreamy"), 1.6),
        Use::Train(_) => if has("sporty") { 2.2 } else { 0.5 },
        Use::Pray(_) => if has("devout") { 2.4 } else if has("sceptical") { 0.2 } else { 0.8 },
        Use::Groom(_) | Use::Dress => more(has("vain"), 2.2),
        Use::Chore(_) | Use::Table | Use::Dish | Use::Store(_) | Use::Launder => if has("tidy") || has("diligent") { 1.8 } else if has("messy") || has("careless") { 0.4 } else { 0.9 },
        Use::Dread(_) => if has("goth") || has("curious") { 1.6 } else { 0.35 },
        Use::Admire(_) => more(has("dreamy") || has("daydreamer"), 1.5),
        Use::Smoke(_) => if has("disciplined") { 0.3 } else { 1.1 },
        _ => 1.0,
    }
}

impl Stage {
    /// Whatever within `r` metres would do somebody the most good just now.
    pub(super) fn diversion(&mut self, a: &mut Live, r: f32, ok: impl Fn(Use) -> bool) -> Option<Prop> {
        let q = self.soc.p(a.id);
        let (adult, need) = (q.adult(&self.soc.clock), q.need);
        let e = self.soc.errands[a.id as usize].as_ref();
        // one does not eat what is in a shop window, nor wipe down other people's tables
        let own = e.is_some_and(|e| e.lot.is_some() && e.lot == q.home.map(|h| (h.town, h.lot)));
        let fed = own || e.is_some_and(|e| matches!(e.goal, Goal::Eat | Goal::Drink | Goal::Drinkup | Goal::Visit | Goal::Court));
        let dark = !(7.0..19.0).contains(&self.soc.clock.hour());
        let mut v: Vec<(f32, Prop)> = vec![];
        let hatched = q.hatched();
        for x in self.about(a.pos, r, 3.2, |x| x.fill > AWAY && x.kind != p::BLOSSOM && ok(x.def().what) && (adult || !props::grown(x.kind)) && (hatched || !props::of_a_nest(x.kind))) {
            let (d, u) = (x.def(), x.def().what);
            let ready = match u {
                // (it is lit by whoever is in it, and by nobody else)
                Use::Light if berths::make_of(x.kind).is_some() => false,
                Use::Eat(_) | Use::Drink(..) => x.fill > 0.4 && (!d.carry || fed && x.owner != PLAYER),
                Use::Tool | Use::Kick | Use::Spout | Use::Relieve => false,
                Use::Chore(_) | Use::Table | Use::Dish | Use::Store(_) | Use::Launder | Use::Bin | Use::Cook(_) | Use::Bench(_) | Use::Write => own,
                // up at dusk, and out again by day
                Use::Light => (x.fill > 0.5) != dark,
                _ => !(d.carry && x.owner == PLAYER),
            };
            if !ready || a.whim.contains(&x.kind) {
                continue;
            }
            let good: f32 = serves(u).iter().map(|(n, v)| v * (1.0 - need.get(n)).max(0.05).powf(1.2)).sum::<f32>() * taste(q, u) * if u == Use::Light { 5.0 } else { 1.0 };
            let far = (Vec3::from(x.pos) - a.pos).length();
            let s = good * a.rng.range(0.55, 1.45) - far * 0.0025;
            if s > 0.006 {
                v.push((s, x));
            }
        }
        v.sort_by(|x, y| y.0.total_cmp(&x.0));
        let taken = |x: &Prop| self.near(x.pos.into(), 0.75).any(|s| s.id != a.id && !s.kept) || self.live.iter().flatten().any(|o| o.plan.iter().any(|s| matches!(s, Step::Handle { id, .. } | Step::Grab { id, .. } if *id == x.id)));
        let v: Vec<Prop> = v.into_iter().map(|v| v.1).filter(|x| !taken(x)).take(4).collect();
        v.into_iter().find(|x| {
            let to = self.before(x);
            self.within_reach(a, to, if to == Vec3::from(x.pos) { 1.3 } else { 0.8 }, 500)
        })
    }

    /// Where one stands to use it.
    pub(super) fn before(&mut self, q: &Prop) -> Vec3 {
        let at = Vec3::from(q.pos);
        let d = q.def();
        if d.carry || matches!(d.what, Use::Sit(_)) {
            return at;
        }
        let f = at + dir_of(q.yaw) * (d.size[2] / 64.0 + 0.42);
        // (what hangs on a wall hangs over somebody's head)
        let f = Vec3::new(f.x, (at.y - if d.solid { 0.0 } else { 1.2 }).max(0.0), f.z);
        match self.step_off(f, 1, |p| (p - f).length()) { Some(p) if (p - f).length() < 0.9 => p, _ => at }
    }
    /// Go to it, and then do what one does with it.
    pub(super) fn take_up(&mut self, a: &mut Live, q: &Prop) {
        let at = Vec3::from(q.pos);
        let to = self.before(q);
        a.whim = [q.kind, a.whim[0]];
        a.act = Act::None;
        a.tgt = None;
        a.plan.push_front(Step::Handle { id: q.id, kind: q.kind, at, yaw: q.yaw });
        a.plan.push_front(Step::Go { to, ok: if to == at { 1.3 } else { 0.45 }, pace: Pace::Walk });
        a.t = 0.0;
    }
    /// The step that uses a certain thing: for an errand that is about one.
    pub(super) fn use_it(q: &Prop) -> Step {
        Step::Handle { id: q.id, kind: q.kind, at: q.pos.into(), yaw: q.yaw }
    }

    /// Pick something up and keep it in the hand. It goes back when they let go of it.
    pub(super) fn grab(&mut self, a: &mut Live, id: u32, kind: u16, at: Vec3, dt: f32) -> bool {
        self.turn(a, yaw_of(at - a.pos), dt);
        (a.act, a.tgt) = (Act::PickUp, Some(at));
        if a.t < 0.7 {
            return false;
        }
        (a.act, a.tgt) = (Act::None, None);
        a.hold = [0, goods(kind)];
        if let Some(q) = self.find_prop(a.pos, 3.4, |q| q.id == id && q.fill > AWAY) {
            self.borrow(&q, left_of(&q), a.id);
        }
        true
    }

    /// Use a thing. True when it is done with.
    pub(super) fn handling(&mut self, a: &mut Live, id: u32, kind: u16, at: Vec3, yaw: f32, dt: f32) -> bool {
        let d = &props::DEFS[kind as usize];
        let (act, secs) = gesture(kind);
        let near = (a.pos - self.you.pos).length() < SEEN;
        let attended = berths::make_of(kind).is_some();
        if a.t - dt <= 0.0 {
            let Some(q) = self.find_prop(a.pos, 3.4, |q| q.id == id && q.fill > AWAY) else { return true };
            a.sub = 0.4;
            match d.what {
                Use::Sit(_) => {
                    if !self.free_seat(at) {
                        return true;
                    }
                    let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * props::elbow_room(kind) * a.rng.range(-1.0, 1.0);
                    self.mount(a, at + side, yaw, props::rest_height(kind, q.culture, q.tier), Stance::Sit);
                }
                Use::Sleep(_) => self.mount(a, at, yaw, props::rest_height(kind, q.culture, q.tier), Stance::Lie),
                _ if attended => {}
                Use::Light => self.flick(&q),
                // into the hand with it
                Use::Eat(_) | Use::Drink(..) | Use::Read(_) | Use::Music(_) | Use::Play(_) | Use::Smoke(_) | Use::Groom(_) | Use::Dish | Use::Scent(_) if d.carry => {
                    a.hold = [0, goods(kind)];
                    self.borrow(&q, left_of(&q), a.id);
                }
                _ if near => self.start(&q, secs),
                _ => {}
            }
        }
        if !a.anchored {
            self.turn(a, yaw_of(at - a.pos), dt);
        }
        (a.act, a.rate) = (act, 1.0);
        a.tgt = (!d.carry && !a.anchored).then(|| at + Vec3::Y * (d.size[1] / 32.0 * 0.62).clamp(0.3, 1.15));
        if attended {
            // it is asked one thing after another, for as long as they stand there; and they do not walk off while it is about the last of them
            a.sub -= dt;
            if a.sub <= 0.0 && a.t < secs - 0.5 {
                let more = self.find_prop(a.pos, 3.4, |q| q.id == id).and_then(|q| { let (what, much, of) = self.would_put(a, &q); self.asks_for(a.id, &q, what, much, of) });
                a.sub = more.unwrap_or(secs).min(20.0) + 0.4;
            }
            if a.t > 2.2 && !matches!(kind, p::HEAD_CRADLE | p::WAKING_FRAME) {
                // (and then one waits for it)
                (a.act, a.tgt) = (Act::None, None);
            }
            a.focus = Focus { at: at + Vec3::Y * 1.35, who: 0, pull: 1.0, until: self.time + 0.3 };
            if a.sub > 0.0 && a.t < 40.0 {
                return false;
            }
        } else if a.sub <= 0.0 && near {
            // what one hears of it: a phrase at a time, or once
            let again = matches!(d.what, Use::Music(_) | Use::Chore(_) | Use::Train(_) | Use::Write | Use::Paint);
            a.sub = if again { a.rng.range(2.6, 4.2) } else { 1e6 };
            self.events.push(Event::Sound { name: sound_of(kind), at: at + Vec3::Y * 0.6, loud: 0.45 });
        }
        if !attended { a.sub -= dt }
        if a.t < secs {
            return false;
        }
        // ---- and what they have of it
        let adult = self.soc.p(a.id).adult(&self.soc.clock);
        let q = self.soc.p_mut(a.id);
        for (n, v) in serves(d.what) {
            q.need.add(n, v);
        }
        if let Some(s) = teaches(d.what) {
            q.practise(s, 0.2);
        }
        match d.what {
            Use::Drink(_, _, strong) if adult && strong > 0.0 => q.body.drunk = (q.body.drunk + strong * 0.4).min(0.85),
            Use::Wash(_) => q.wear.items.iter_mut().for_each(|g| g.blood *= 0.4),
            Use::Dread(v) => {
                q.mood.fear = (q.mood.fear + 0.12 * v).min(1.0);
                a.feel("fear", 0.35 * v);
                a.feel("disgust", 0.2 * v);
            }
            Use::Music(_) => {
                for o in self.live.iter_mut().flatten().filter(|o| (o.pos - at).length() < 9.0) {
                    o.feel("joy", 0.12);
                }
                a.feel("joy", 0.2);
            }
            Use::Play(_) | Use::Admire(_) | Use::Dress | Use::Company(_) => a.feel("joy", 0.15),
            // it is not given away
            Use::Vend => {
                let n = q.coins.clamp(0.0, 1.5);
                q.coins -= n;
                if let Some(f) = self.soc.land.lot_at(at.x as i32, at.z as i32).and_then(|l| self.soc.lots.get_mut(&l)) {
                    f.coins += n;
                    f.took += n;
                }
            }
            _ => {}
        }
        if a.anchored {
            self.dismount(a);
        }
        (a.act, a.tgt, a.hold) = (Act::None, None, [0; 2]);
        true
    }

    /// Lamps are lit at dusk by whoever is in, and put out by whoever goes to bed last.
    fn flick(&mut self, q: &Prop) {
        let to = if q.fill > 0.5 { 0.0 } else { 1.0 };
        self.lamp(q, to);
        if (Vec3::from(q.pos) - self.you.pos).length() < SEEN {
            self.events.push(Event::Sound { name: if matches!(q.culture, 2 | 3) { "click" } else if to > 0.5 { "match" } else { "breath" }, at: q.pos.into(), loud: 0.35 });
        }
    }

    /// What they sit down to, in this house, at this hour of their life.
    pub(super) fn fare(&mut self, id: Id, goal: Goal, lot: Option<Place>) -> u16 {
        let q = self.soc.p(id);
        let adult = q.adult(&self.soc.clock);
        let (c, t) = lot.map_or((q.culture, q.class()), |l| { let o = &self.soc.land.towns[l.0 as usize].lots[l.1 as usize].order; (o.culture, o.tier) });
        let tags: &[&str] = match goal { Goal::Eat => &["dish", "dish", "dish", "bread", "sweet", "fruit"], Goal::Drinkup if adult => &["strong"], _ => &["drink"] };
        let ok = |k: u16| props::DEFS[k as usize].carry && (adult || !props::grown(k)) && matches!(props::DEFS[k as usize].what, Use::Eat(_) | Use::Drink(..));
        let tag = *self.rng.pick(tags);
        props::choose(tag, c, t, &[], &mut self.rng, &ok).unwrap_or(if goal == Goal::Eat { p::BREAD } else { p::GLASS_CUP })
    }
    /// Something to eat or drink that is standing about where they are going.
    pub(super) fn laid_out(&self, id: Id, goal: Goal, to: Vec3) -> Option<Prop> {
        let adult = self.soc.p(id).adult(&self.soc.clock);
        self.find_prop(to, 5.0, |q| {
            let right = match q.def().what { Use::Eat(v) => goal == Goal::Eat && v > 0.15, Use::Drink(w, _, a) => match goal { Goal::Drinkup if adult => a > 0.05, Goal::Eat => false, _ => a <= 0.05 && w > 0.1 }, _ => false };
            right && q.def().carry && q.fill > 0.4 && q.owner != PLAYER && (adult || !props::grown(q.kind))
        })
    }
}

/// How much there will be of it when they put it down.
fn left_of(q: &Prop) -> f32 {
    match q.def().what {
        Use::Eat(_) if q.fill > 0.6 => q.fill - 0.5,
        // (eaten up)
        Use::Eat(_) => AWAY,
        Use::Drink(..) => (q.fill - 0.5).max(0.0),
        _ => q.fill,
    }
}

impl Society {
    /// And out of sight the same: nobody spends an evening in a house without laying a hand on
    /// anything in it. What there is, is what people of that sort have.
    pub(super) fn dabble(&mut self, id: Id, e: &Errand, hours: f32) {
        let Some(l) = e.lot else { return };
        let Some(o) = self.land.towns.get(l.0 as usize).and_then(|t| t.lots.get(l.1 as usize)).map(|l| (l.order.culture, l.order.tier)) else { return };
        let tags: &[&str] = match e.goal {
            Goal::Rest => &["easy", "seat", "game", "tune", "read", "smoke", "bloom"],
            Goal::Read => &["read", "books", "desk"],
            Goal::Fun | Goal::Play => &["game", "plaything", "tune", "music", "wall"],
            Goal::Chat | Goal::Visit | Goal::Court => &["seat", "drink", "game", "wall"],
            Goal::Eat => &["table", "seat", "drink"],
            Goal::Drink | Goal::Drinkup => &["seat", "game", "wall"],
            Goal::Wash => &["wash", "bath", "mirror", "toilet"],
            Goal::Sleep => &["bed"],
            Goal::Worship => &["holy", "votive", "shrine", "holywall"],
            Goal::Learn => &["books", "desk", "lab"],
            _ => return,
        };
        let adult = self.people[id as usize].adult(&self.clock);
        let mut r: Rng = self.rng.fork("dabble");
        let tag = *r.pick(tags);
        let Some(k) = props::choose(tag, o.0, o.1, &[], &mut r, &|k| adult || !props::grown(k)) else { return };
        let u = props::DEFS[k as usize].what;
        let q = &mut self.people[id as usize];
        let much = 0.5 * hours.min(1.0) * taste(q, u).min(1.6);
        for (n, v) in serves(u) {
            // (what is eaten and drunk is reckoned elsewhere)
            if !matches!(n, "food" | "water" | "sleep") {
                q.need.add(n, v * much);
            }
        }
        if let Some(s) = teaches(u) {
            q.practise(s, 0.2 * hours.min(1.0));
        }
        if let Use::Dread(v) = u {
            q.mood.fear = (q.mood.fear + 0.1 * v).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::handle::tests::*;
    use super::*;
    use crate::world::props::DEFS;

    fn somebody(st: &mut Stage, adult: bool, at: Vec3) -> Box<Live> {
        let id = (20..6000).find(|i| { let q = st.soc.p(*i); q.adult(&st.soc.clock) == adult && q.alive() && !q.made() && q.age(&st.soc.clock) > 7.0 && !st.at.contains_key(i) }).expect("somebody");
        let q = st.soc.p_mut(id);
        q.need = Needs { food: 0.4, water: 0.4, sleep: 0.5, relief: 0.4, wash: 0.4, company: 0.4, fun: 0.4, comfort: 0.4, safety: 0.6, purpose: 0.4 };
        Box::new(Live::new(id, at, 0.0, 1.6, 3))
    }

    /// Nothing in any room is there only to be looked at by the player: people use all of it,
    /// and it does them good; or, some of it, no good at all.
    #[test]
    fn every_thing_is_of_use_to_people() {
        let mut st = room();
        let at = Vec3::new(4.5, 64.0, 2.5);
        for (k, d) in DEFS.iter().enumerate().filter(|k| !crate::life::drive::fleet::is_vehicle(k.0 as u16)) {
            assert!(serves(d.what).iter().any(|s| s.1 != 0.0), "the {} is no use to anybody", d.name);
            clear(&mut st);
            let q = stand(&mut st, k as u16, at, 1.0);
            let mut a = somebody(&mut st, true, at + Vec3::new(0.0, 0.0, -0.8));
            let was = st.soc.p(a.id).need;
            a.act = Act::None;
            let mut acted = false;
            for i in 0..400 {
                a.t += 0.25;
                if st.handling(&mut a, q.id, q.kind, at, q.yaw, 0.25) {
                    break;
                }
                acted |= a.act != Act::None || a.anchored;
                assert!(i < 399, "never done with the {}", d.name);
            }
            let is = st.soc.p(a.id).need;
            assert!(serves(d.what).iter().any(|(n, v)| *v > 0.0 && is.get(n) > was.get(n)), "nobody is the better for the {}", d.name);
            assert!(acted || gesture(k as u16).0 == Act::None, "nobody can see that they use the {}", d.name);
            if let Use::Dread(_) = d.what {
                assert!(is.safety < was.safety && a.heat.fear > 0.0, "the {} frightens nobody", d.name);
            }
            // what they had in their hands is back where it was
            assert_eq!(a.hold, [0; 2]);
            st.wind_down();
            assert!(st.going.iter().all(|g| !g.held()), "{} was not put back", d.name);
        }
    }

    /// Somebody with an evening to themselves and a room full of things does not stand in the
    /// middle of it. They go from one to the next, and what they pick up they put down again.
    #[test]
    fn an_evening_in() {
        let mut st = room();
        let c = Vec3::new(8.5, 64.0, 8.5);
        for (i, k) in [p::BOOKCASE, p::PIANO, p::CHESS, p::MIRROR, p::HEARTH, p::AQUARIUM].into_iter().enumerate() {
            let w = i as f32 * std::f32::consts::TAU / 6.0;
            stand(&mut st, k, c + Vec3::new(w.sin(), 0.0, w.cos()) * 4.0, 1.0);
        }
        stand(&mut st, p::ARMCHAIR, c, 1.0);
        let t = stand(&mut st, p::TABLE, c + Vec3::X * 1.4, 1.0);
        let h = props::top(t.kind, t.culture, t.tier).expect("a top").0;
        let mug = stand(&mut st, p::MUG, Vec3::from(t.pos) + Vec3::Y * h, 1.0);
        let mut a = somebody(&mut st, true, c + Vec3::Z * 1.5);
        let id = a.id;
        // at home for the evening
        let home = st.soc.p(id).home.map(|h| (h.town, h.lot));
        let now = st.soc.clock.t;
        st.soc.errands[id as usize] = Some(Errand { goal: Goal::Rest, to: c.into(), lot: home, spot: u16::MAX, with: 0, set_out: now, arrive: now, until: now + 1e6, ..st.soc.errands[id as usize].clone().expect("they were up to something") });
        a.plan = std::iter::once(Step::Stay(Stay::Mill)).collect();
        a.arrived = true;
        st.live.push(Some(a));
        st.at.insert(id, st.live.len() - 1);
        let was = st.soc.p(id).need;
        let mut done: Vec<u16> = vec![];
        let mut held = false;
        for i in 0..(20 * 60 * 6) {
            if i % 600 == 0 && std::env::var("SHOW").is_ok() {
                let l = st.get(id).expect("still there");
                eprintln!("{:3} s at {:.1} act {:?} t {:.1} sub {:.1} goal {:?} react {:?} whim {:?} plan {:?}", i / 20, l.pos, l.act, l.t, l.sub, l.goal, l.react, l.whim, l.plan);
            }
            st.time += 0.05;
            st.sit_in(0.05);
            st.wind_down();
            let l = st.get(id).expect("still there");
            held |= l.hold.contains(&goods(p::MUG)) && super::super::handle::tests::now(&st, mug.pos.into()).fill <= AWAY;
            if let Some(Step::Handle { kind, .. }) = l.plan.front() {
                if done.last() != Some(kind) {
                    done.push(*kind);
                }
            }
        }
        let names: Vec<_> = done.iter().map(|k| DEFS[*k as usize].name).collect();
        eprintln!("six minutes: {}", names.join(", "));
        let mut sorts = done.clone();
        sorts.sort();
        sorts.dedup();
        assert!(sorts.len() >= 4, "{names:?}");
        let is = st.soc.p(id).need;
        assert!(is.fun > was.fun + 0.1 || is.comfort > was.comfort + 0.1, "{was:?} {is:?}");
        if sorts.contains(&p::MUG) {
            assert!(held, "one sees them take it");
        }
    }

    /// What stands about in a nest is for whoever lives there. Nobody else opens a box of theirs, reads in their book or sits down on a stool of theirs, whatever they are short of.
    #[test]
    fn what_is_theirs_is_theirs() {
        let mut st = room();
        let c = Vec3::new(4.5, 64.0, 2.5);
        for (i, k) in (p::NEST_COFFER..=p::NEST_LAMP).enumerate() {
            stand(&mut st, k, c + Vec3::new((i % 5) as f32 * 1.6 - 3.2, 0.0, (i / 5) as f32 * 1.6 - 1.6), 1.0);
        }
        let mut a = somebody(&mut st, true, c);
        st.soc.p_mut(a.id).need.fun = 0.0;
        st.soc.p_mut(a.id).need.comfort = 0.0;
        for _ in 0..60 {
            let x = st.diversion(&mut a, 9.0, |_| true).map(|x| DEFS[x.kind as usize].name);
            assert!(x.is_none(), "{x:?}");
        }
        let id = st.soc.hatch(crate::life::nest::Caste::Teller, 0, c.into(), &mut crate::rng::Rng::new(4));
        st.soc.p_mut(id).need.fun = 0.0;
        let mut one = Box::new(Live::new(id, c, 0.0, 1.9, 3));
        assert!((0..60).any(|_| st.diversion(&mut one, 9.0, |_| true).is_some()), "nor does one of them");
    }

    /// No drink, no pipe, no cards for money, and nothing made to hurt anybody, for the young.
    #[test]
    fn not_for_the_young() {
        let mut st = room();
        let c = Vec3::new(4.5, 64.0, 2.5);
        for (i, (k, _)) in DEFS.iter().enumerate().filter(|(k, _)| props::grown(*k as u16)).enumerate() {
            stand(&mut st, k as u16, c + Vec3::new((i % 9) as f32 - 4.0, 0.0, (i / 9) as f32 - 3.0), 1.0);
        }
        let mut kid = somebody(&mut st, false, c);
        for _ in 0..40 {
            assert!(st.diversion(&mut kid, 9.0, |_| true).is_none());
        }
        for g in [Goal::Drinkup, Goal::Drink, Goal::Eat] {
            for _ in 0..60 {
                let k = st.fare(kid.id, g, None);
                assert!(!props::grown(k), "{}", DEFS[k as usize].name);
            }
        }
        let mut old = somebody(&mut st, true, c);
        assert!((0..40).any(|_| st.diversion(&mut old, 9.0, |_| true).is_some()));
        // out of sight it is no different
        let e = Errand { goal: Goal::Rest, ..st.soc.errands.iter().flatten().find(|e| e.lot.is_some()).cloned().expect("somebody is somewhere") };
        for _ in 0..200 {
            let was = st.soc.p(kid.id).mood.fear;
            st.soc.dabble(kid.id, &e, 1.0);
            assert_eq!(st.soc.p(kid.id).mood.fear, was);
        }
        assert!(st.soc.p(kid.id).need.comfort + st.soc.p(kid.id).need.fun > 0.9);
    }
}
