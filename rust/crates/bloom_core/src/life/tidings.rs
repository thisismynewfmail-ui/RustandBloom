//! What the player is told as it happens, and what can be read off somebody at a glance.
//!
//! Anything that puts a line at the edge of the picture says what sort of line it is (`Tone`);
//! the interface gives each its own colour and picture. Nothing here decides what happens: it is
//! only the telling of it.

use super::item::{Arm, How};
use super::live::{Bound, React};
use super::med::Part;
use super::person::{Id, *};
use super::society::doing;
use super::stage::*;
use crate::anim::wield::Do;
use glam::Vec3;

/// What sort of thing a line is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// something that is simply so
    Word,
    /// something comes to the player
    Gift,
    /// somebody is hurt
    Harm,
    /// what people are talking about
    News,
    /// nobody could say what it was
    Omen,
    /// it cannot be done, or had better not be
    Warn,
}
impl Tone {
    pub fn name(self) -> &'static str {
        ["word", "gift", "harm", "news", "omen", "warn"][self as usize]
    }
}

/// Somebody near by, as the player sees them.
#[derive(Clone, Debug)]
pub struct Face {
    pub id: Id,
    pub name: String,
    /// is that their name, or only what they are?
    pub known: bool,
    pub doing: String,
    /// 1 for somebody with nothing wrong with them
    pub health: f32,
    pub foe: bool,
    pub far: f32,
}

/// Somebody has had a blow from somebody: when the last of it came, and when there was a line about it.
#[derive(Clone, Copy, Debug)]
pub struct Told {
    who: Id,
    by: Id,
    last: f32,
    said: f32,
}
/// What comes in a stream (so many seconds from one to the next, or less) is told when it begins, and again when it has
/// gone on for this long; and it is over when there has been nothing for a moment.
const STREAM: f32 = 0.2;
const AGAIN: f32 = 4.0;
const OVER: f32 = 0.5;

/// How long after one piece of news the next may come, seconds.
const PAUSE: f32 = 14.0;
/// How old news may be and still be news, in minutes of the world.
const STALE: f64 = 180.0;

/// What goes before they are seen, for whoever notices such things.
const OMENS: [&str; 6] = [
    "Something large passes overhead, quite silent.", "The crickets have stopped, all of them at once.", "There is hot iron on the wind.", "The ground trembles once, and is still.", "Far off, something is counting.",
    "Every dog in the place has gone under a table.",
];

impl Stage {
    pub fn toast(&mut self, tone: Tone, s: impl Into<String>) {
        self.events.push(Event::Toast(tone, s.into()));
    }

    /// As the player would call them: by name, or by what they are.
    pub fn called(&self, id: Id) -> (String, bool) {
        if super::beast::is_beast(id) {
            return self.beast(id).map_or(("something".into(), false), |c| if c.name.is_empty() { (format!("the {}", c.kind().name), false) } else { (c.name.clone(), true) });
        }
        if id == 0 {
            return ("something".into(), false);
        }
        let q = self.soc.p(id);
        let known = q.tie(PLAYER).is_some_and(|t| t.known > 0.05) || self.soc.p(PLAYER).tie(id).is_some_and(|t| t.known > 0.05);
        if known { (q.given.clone(), true) } else { (format!("the {}", q.stranger(&self.soc.clock)), false) }
    }

    /// Is this a blow of its own? A dozen pellets are one shot, and so is a bomb with six people round it, and current
    /// that jumps from one to the next; and a flame is one long one. (`gap`: how long there has to be nothing before
    /// the next one is another.)
    pub(super) fn tells(&mut self, who: Id, by: Id, gap: f32) -> bool {
        let now = self.time;
        self.told.retain(|t| now - t.last < AGAIN);
        let same = self.told.iter().any(|t| t.by == by && t.who != who && t.last == now);
        let Some(t) = self.told.iter_mut().find(|t| t.who == who && t.by == by) else {
            self.told.push(Told { who, by, last: now, said: now });
            return !same;
        };
        let more = now == t.last || now - t.last < gap && now - t.said < AGAIN;
        t.last = now;
        if !same && !more {
            t.said = now;
        }
        !same && !more
    }
    /// Whatever has just come out of a weapon into somebody, if there is a line in it.
    pub(super) fn tell_blow(&mut self, who: Id, by: Id, arm: &Arm, part: Part) {
        if (who == PLAYER || by == PLAYER) && self.tells(who, by, if arm.pace < STREAM { OVER } else { 0.0 }) {
            self.say_blow(who, by, arm.how, part);
        }
    }

    /// One blow in words, when the player gives or takes it.
    pub(super) fn say_blow(&mut self, who: Id, by: Id, how: How, part: Part) {
        // (# is whoever is not the player)
        let (line, them) = if who == PLAYER && by == PLAYER {
            (match how { How::Blast => "You catch yourself in the @ with your own blast.", _ => "You hurt yourself in the @." }, by)
        } else if who == PLAYER {
            let line = match how {
                How::Edge => "# cuts you in the @.", How::Point => "# gets you in the @.", How::Shock => "# burns you in the @.", How::Gun | How::Heavy => "# shoots you in the @.", How::Shot => "# puts a load of shot in your @.",
                How::Bow => "# puts an arrow in your @.", How::Blunt => "# hits you in the @.", How::Club => "# clubs you across the @.", How::Crush => "# brings something heavy down on your @.", How::Whip => "# lashes you across the @.",
                How::Fire => "# sets fire to your @.", How::Cold => "# freezes your @.", How::Acid => "# gets acid on your @.", How::Plasma => "# sears your @.", How::Beam => "# draws a line of light across your @.",
                How::Sonic => "# sends a sound through your @.", How::Force => "# knocks you in the @ from where they stand.", How::Toxin => "# stings you in the @.", How::Blast => "# catches you in the @ with a blast.",
            };
            (line, by)
        } else if by == PLAYER {
            let line = match how {
                How::Edge => "You cut # in the @.", How::Point => "You stab # in the @.", How::Shock => "You shock # in the @.", How::Gun | How::Heavy | How::Shot | How::Bow => "You shoot # in the @.",
                How::Blunt => "You hit # in the @.", How::Club => "You club # across the @.", How::Crush => "You bring it down on #'s @.", How::Whip => "You lash # across the @.",
                How::Fire => "You set fire to #'s @.", How::Cold => "You freeze #'s @.", How::Acid => "You get acid on #'s @.", How::Plasma => "You sear #'s @.", How::Beam => "You draw a line of light across #'s @.",
                How::Sonic => "You send a sound through #'s @.", How::Force => "You knock # in the @ from where you stand.", How::Toxin => "You sting # in the @.", How::Blast => "You catch # in the @ with a blast.",
            };
            (line, who)
        } else {
            return;
        };
        let line = line.replace('@', part.name()).replace('#', &self.called(them).0);
        self.toast(Tone::Harm, super::talk::cap(&line));
    }

    /// Whatever goes before a raid, if one is out of doors to notice.
    pub(super) fn forebode(&mut self) {
        let c = (self.you.pos + Vec3::Y * 1.5).floor().as_ivec3();
        if self.you.here && self.store.light(c.x, c.y, c.z) >> 12 > 9 {
            let s = *self.rng.pick(&OMENS);
            self.toast(Tone::Omen, s);
        }
    }

    /// What has happened in the town the player is in, a line at a time.
    pub(super) fn hear_news(&mut self, dt: f32) {
        self.news_t -= dt;
        // (whoever looks out of somebody else's eyes hears what those hear, and nothing of what is told to the player)
        if self.news_t > 0.0 || self.host() != 0 {
            return;
        }
        self.news_t = 1.5;
        let n = self.soc.notable.len();
        let Some(at) = self.heard.filter(|h| *h <= n) else {
            // whatever happened before one came is an old story
            self.heard = Some(n);
            return;
        };
        let c = self.you.pos;
        let here = self.soc.land.town_at(c.x as i32, c.z as i32).map(|t| t.place);
        let now = self.soc.clock.t;
        let next = (at..n).find(|i| { let q = &self.soc.notable[*i]; Some(q.town) == here && now - q.t < STALE && q.by != PLAYER && q.to != PLAYER });
        self.heard = Some(next.map_or(n, |i| i + 1));
        if let Some(i) = next {
            let s = &self.soc.notable[i].text;
            let mut line: String = s.chars().take(1).flat_map(char::to_uppercase).chain(s.chars().skip(1)).collect();
            if !line.ends_with(['.', '!', '?']) {
                line.push('.');
            }
            self.news_t = PAUSE;
            self.toast(Tone::News, line);
        }
    }

    /// In two or three words, what somebody is about.
    pub fn doing(&self, id: Id) -> String {
        let p = self.soc.p(id);
        if !p.alive() {
            return "dead".into();
        }
        // (one of those who were made may be off, or in a lamp, or in somebody's hands)
        if let Some(t) = self.state_of(id) {
            return t;
        }
        let a = self.get(id);
        if let Some(d) = p.droid.as_ref().filter(|d| !d.on) {
            return if d.charge <= 0.0 { "run down".into() } else { "switched off".into() };
        }
        if !p.body.conscious() {
            return if p.made() { "dark" } else { "out cold" }.into();
        }
        if p.body.wires.as_ref().is_some_and(|w| w.fit > 0.0) {
            return "seized up".into();
        }
        if p.body.alight > 0.12 {
            return "on fire".into();
        }
        if let Some(a) = a {
            match a.bound {
                Bound::Free => {}
                Bound::Led => return "on a chain".into(),
                Bound::Fast => return "held in the air".into(),
                _ => return "bound".into(),
            }
            if a.daze > 0.3 && !matches!(a.react, React::Down { .. }) {
                return "dazed".into();
            }
            match a.react {
                React::Flee { .. } => return "running away".into(),
                React::Cower { .. } => return "cowering".into(),
                React::Yield { .. } => return "giving in".into(),
                React::Shield { who, .. } => return if who == PLAYER { "in front of you".into() } else { format!("in front of {}", self.called(who).0) },
                React::Fight { foe, .. } => return if foe == PLAYER { "after you".into() } else { "fighting".into() },
                React::Arrest { who, .. } => return if who == PLAYER { "come to arrest you".into() } else { "making an arrest".into() },
                React::Help { .. } => return "helping".into(),
                React::Down { .. } => return "down".into(),
                React::Follow { who } => return if who == PLAYER { "with you".into() } else { format!("with {}", self.called(who).0) },
                React::Held { .. } | React::Startle { .. } | React::Gawk { .. } | React::None => {}
            }
            if let Some(c) = a.wield.class().filter(|_| matches!(a.wield.what, Do::Admire | Do::Puzzle)) {
                return format!("looking at {}", super::say::art(self.soc.p(PLAYER).word_for(c)));
            }
        }
        if p.plight.as_ref().is_some_and(|q| q.sure > 0.55) {
            return "held here".into();
        }
        if let Some(w) = self.at_what(id) {
            return w.into();
        }
        let Some(e) = &self.soc.errands[id as usize] else { return p.doing.text().into() };
        let home = self.soc.is_home(id, e.lot);
        if self.soc.clock.t < e.arrive && a.is_none_or(|a| !a.arrived) {
            let to = e.lot.and_then(|l| self.soc.lots.get(&l)).map(|f| f.name.trim_start_matches("the ").to_string()).filter(|n| !n.is_empty());
            return if home { "going home".into() } else { to.map_or("out walking".into(), |n| format!("off to the {}", n.trim_start_matches("The "))) };
        }
        if e.goal == super::mind::Goal::Charge {
            // (with a lead in its side; or with its face to a wall, and no lead)
            return if a.is_none_or(|a| a.tend.fed) { "on the lead" } else { "looking for a socket" }.into();
        }
        if e.goal == super::mind::Goal::Refit {
            return if p.made() { "waiting to be seen to" } else { "seeing about a part" }.into();
        }
        let what = doing(e.goal);
        if what == Doing::Sleeping && e.lot.is_none() {
            return "sleeping rough".into();
        }
        format!("{}{}", what.text(), if home { " at home" } else { "" })
    }

    /// Everybody near enough to be told apart, the nearest first.
    pub fn faces(&self, far: f32) -> Vec<Face> {
        let c = self.you.pos;
        let mut v: Vec<Face> = self
            .live
            .iter()
            .flatten()
            .filter_map(|a| {
                let d = (a.pos - c).length();
                if d > far {
                    return None;
                }
                let p = self.soc.p(a.id);
                let known = self.called(a.id).1;
                let name = if known { p.name() } else { p.stranger(&self.soc.clock).to_string() };
                let foe = matches!(a.react, React::Fight { foe: PLAYER, .. } | React::Arrest { who: PLAYER, .. });
                Some(Face { id: a.id, name, known, doing: self.doing(a.id), health: if p.alive() { (p.health() * 0.01).clamp(0.0, 1.0) } else { 0.0 }, foe, far: d })
            })
            .collect();
        v.sort_by(|a, b| a.far.total_cmp(&b.far));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::super::live::Live;
    use super::super::ropes::tests::floor;
    use super::super::society::tests::world;
    use super::super::society::News;
    use super::*;

    fn told(st: &mut Stage) -> Vec<(Tone, String)> {
        std::mem::take(&mut st.events).into_iter().filter_map(|e| if let Event::Toast(t, s) = e { Some((t, s)) } else { None }).collect()
    }

    /// Old news is not told, new news is, once; and not everything at the same moment.
    #[test]
    fn news_is_told_once_and_in_turn() {
        let mut st = Stage::new(world(5), floor());
        let t = st.soc.land.towns.iter().position(|t| t.radius > 60.0 && !st.soc.towns[t.place as usize].folk.is_empty()).expect("a town");
        let s = &st.soc.land.history.places[t];
        st.you.pos = Vec3::new(s.x as f32, 70.0, s.z as f32);
        st.you.here = true;
        let place = st.soc.land.town_at(s.x, s.z).expect("the middle of a town is in it").place;
        let news = |k: &str, town: u16, t: f64| News { t, town, act: Deed::Found, by: 0, to: 0, text: format!("somebody found {k}") };
        let now = st.soc.clock.t;
        st.soc.notable.push(news("an old shoe", place, now));
        st.hear_news(5.0);
        assert!(told(&mut st).is_empty(), "that was before one came");
        st.soc.notable.extend([news("a seam of tin", place, now), news("nothing", place ^ 1, now), news("a spring", place, now), news("a bone", place, now - 1000.0)]);
        st.hear_news(2.0);
        assert_eq!(told(&mut st), [(Tone::News, "Somebody found a seam of tin.".to_string())]);
        st.hear_news(2.0);
        assert!(told(&mut st).is_empty(), "one thing at a time");
        st.hear_news(PAUSE);
        assert_eq!(told(&mut st).len(), 1);
        for _ in 0..10 {
            st.hear_news(PAUSE);
        }
        assert!(told(&mut st).is_empty(), "other people's news, or yesterday's");
    }

    #[test]
    fn a_blow_can_be_told() {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.say_blow(id, PLAYER, How::Edge, Part::Chest);
        st.say_blow(PLAYER, id, How::Blunt, Part::ThighL);
        st.say_blow(id, id + 1, How::Blunt, Part::ThighL);
        let v = told(&mut st);
        let what = st.soc.p(id).stranger(&c);
        assert_eq!(v, [(Tone::Harm, format!("You cut the {what} in the chest.")), (Tone::Harm, format!("The {what} hits you in the left thigh."))]);
    }

    /// Every kind of harm there is has words of its own, whoever gives it and whoever gets it.
    #[test]
    fn there_are_words_for_every_harm() {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        let what = st.soc.p(id).stranger(&c).to_string();
        for how in How::ALL {
            for (who, by) in [(id, PLAYER), (PLAYER, id), (PLAYER, PLAYER), (PLAYER, 0)] {
                st.say_blow(who, by, how, Part::ForeArmL);
                let v = told(&mut st);
                let [(Tone::Harm, line)] = v.as_slice() else { panic!("{how:?}: {v:?}") };
                assert!(line.contains("left forearm") && line.ends_with('.') && line.starts_with(char::is_uppercase) && !line.contains(['#', '@']), "{how:?}: {line}");
                assert_eq!(line.to_lowercase().contains(&what), who != by && by != 0, "{how:?}: {line}");
                eprintln!("{line}");
            }
        }
    }

    /// One shot is one line, whatever there was in it and whoever else was in the way. A flame is told when it begins, and
    /// not twelve times a second; and what goes on burning by itself is nobody's blow.
    #[test]
    fn one_shot_is_one_line() {
        use super::super::item::{Class, Piece, Stack};
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let ids: Vec<Id> = (20..9000).filter(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).take(2).collect();
        for (k, id) in ids.iter().enumerate() {
            st.soc.p_mut(*id).fate.deathless = true;
            st.live.push(Some(Box::new(Live::new(*id, Vec3::new(3.0 + 0.5 * k as f32, 64.0, 5.0), 0.0, 1.7, 3))));
            st.at.insert(*id, k);
            st.soc.live.insert(*id);
        }
        let step = |st: &mut Stage, dt: f32| { st.time += dt; st.glance_for_test() };
        let arm = |c: Class| Stack::armed(Piece::plain(c)).arm().expect("a weapon");
        let hits = |st: &Stage| st.events.iter().filter(|e| matches!(e, Event::Strike { .. })).count();
        // a load of shot, from close by
        step(&mut st, 1.0);
        let (from, to) = (Vec3::new(3.25, 65.2, 8.0), Vec3::new(0.0, 0.0, -1.0));
        st.discharge(PLAYER, &arm(Class::Shotgun), from, to, 0.0, 1.0, 0.0);
        assert!(hits(&st) > 3);
        assert_eq!(told(&mut st).len(), 1);
        // a revolver, as fast as it will go: each of them counts
        for _ in 0..3 {
            step(&mut st, 0.45);
            st.wound(ids[0], PLAYER, 0.7, 0.0, &arm(Class::Revolver), 1.0, to);
        }
        assert_eq!(told(&mut st).len(), 3);
        // current that jumps from one to the other, for a second and a half
        step(&mut st, 6.0);
        for _ in 0..10 {
            step(&mut st, 0.15);
            st.discharge(PLAYER, &arm(Class::Arc), from, to, 0.0, 1.0, 0.0);
        }
        assert!(hits(&st) > 12);
        assert_eq!(told(&mut st).len(), 1);
        // six seconds of a flame thrower, over the player
        step(&mut st, 6.0);
        st.me().fate.deathless = true;
        for _ in 0..60 {
            step(&mut st, 0.1);
            st.shades[0].id = PLAYER;
            st.wound(PLAYER, ids[1], 0.6, 0.0, &arm(Class::Flamer), 1.0, to);
        }
        let v = told(&mut st);
        assert!((1..=2).contains(&v.len()), "{v:?}");
        assert!(st.me().body.alight > 0.2);
        // and afterwards
        for _ in 0..40 {
            step(&mut st, 0.05);
            st.bodies(0.05);
        }
        assert!(told(&mut st).is_empty());
    }

    /// Whoever is a stranger is what they are, and whoever is not has a name; and it can be seen
    /// what they are doing.
    #[test]
    fn a_face_has_a_name_once_one_knows_it() {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.you.pos = Vec3::new(3.0, 64.0, 2.0);
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(3.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        let f = &st.faces(12.0)[0];
        assert!(f.id == id && !f.known && f.name == st.soc.p(id).stranger(&c) && f.health > 0.9 && !f.foe && !f.doing.is_empty(), "{f:?}");
        assert!(st.faces(2.0).is_empty(), "too far off to say");
        st.soc.p_mut(id).tie_mut(PLAYER, c.t).known = 0.5;
        st.get_mut(id).expect("there").react = React::Fight { foe: PLAYER, t: 1.0 };
        let f = &st.faces(12.0)[0];
        assert!(f.known && f.name == st.soc.p(id).name() && f.foe && f.doing == "after you", "{f:?}");
    }

    /// What has hold of somebody can be seen on them, whatever they had meant to do today: hands up, on fire, dazed, or
    /// something in their hands that they cannot stop looking at. And whoever holds a weapon on the player is after them
    /// only if they are.
    #[test]
    fn one_can_see_what_has_hold_of_them() {
        use super::super::item::{Class, Piece, Stack};
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && !p.made() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.you.pos = Vec3::new(3.0, 64.0, 2.0);
        st.live.push(Some(Box::new(Live::new(id, Vec3::new(3.0, 64.0, 5.0), 0.0, 1.7, 3))));
        st.at.insert(id, 0);
        st.soc.live.insert(id);
        st.soc.p_mut(id).plight = None;
        // (with nothing to do. Where somebody is off to has a name, and that is as long as it is)
        st.soc.drop_errand(id);
        let usual = st.doing(id);
        let see = |st: &mut Stage, f: &dyn Fn(&mut Live, &mut crate::life::med::Body)| {
            let mut a = st.live[0].take().expect("there");
            let mut b = Default::default();
            (a.react, a.daze, a.wield) = (React::None, 0.0, Default::default());
            f(&mut a, &mut b);
            st.live[0] = Some(a);
            st.soc.p_mut(id).body = b;
            let f = st.faces(12.0).remove(0);
            assert!(f.doing.split(' ').count() <= 4 && f.doing == st.doing(id), "{f:?}");
            (f.doing, f.foe)
        };
        let p = Piece::plain(Class::Rifle);
        assert!(Stack::armed(p).facts().is_some());
        assert_eq!(see(&mut st, &|_, _| {}), (usual.clone(), false));
        assert_eq!(see(&mut st, &|a, _| a.react = React::Yield { to: PLAYER, t: 3.0 }), ("giving in".into(), false));
        assert_eq!(see(&mut st, &|a, _| a.daze = 1.4), ("dazed".into(), false));
        // (running, and it can be seen why)
        assert_eq!(see(&mut st, &|a, b| (a.react, b.alight) = (React::Flee { from: Vec3::ZERO, t: 9.0 }, 0.7)), ("on fire".into(), false));
        let hold = |what: Do| move |a: &mut Live, _: &mut crate::life::med::Body| { a.wield.take(p, 3, 1.0); a.wield.begin(what, 0.0); };
        for what in [Do::Admire, Do::Puzzle] {
            assert_eq!(see(&mut st, &hold(what)), ("looking at a rifle".into(), false));
        }
        // carried, or on the shoulder, it says nothing about them
        for what in [Do::Carry, Do::Ready] {
            assert_eq!(see(&mut st, &hold(what)), (usual.clone(), false));
        }
        assert_eq!(see(&mut st, &|a, _| { a.wield.take(p, 3, 1.0); a.react = React::Fight { foe: PLAYER, t: 1.0 } }), ("after you".into(), true));
    }

    /// Shot in the street, and lying there: what the town says of it is in whole words, says with what, and is told once.
    /// So is it when somebody goes through the pockets of whoever will not miss what is in them.
    #[test]
    fn shootings_get_about() {
        use super::super::item::{Class, Piece, Stack};
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let t = st.soc.land.towns.iter().position(|t| t.radius > 60.0 && st.soc.towns[t.place as usize].folk.len() > 60).expect("a town");
        let s = &st.soc.land.history.places[t];
        st.you.pos = Vec3::new(s.x as f32, 70.0, s.z as f32);
        st.you.here = true;
        let place = st.soc.land.town_at(s.x, s.z).expect("the middle of a town is in it").place;
        // (who comes after somebody who ruled the place is news as well, and other news)
        let ids: Vec<Id> = st.soc.towns[place as usize].folk.iter().copied().filter(|i| { let p = st.soc.p(*i); *i > PLAYER && p.alive() && !p.made() && p.adult(&c) && !matches!(p.role, Role::Stock | Role::Mayor | Role::Ruler) }).take(3).collect();
        for (k, id) in ids.iter().enumerate() {
            st.live.push(Some(Box::new(Live::new(*id, Vec3::new(3.0 + 2.0 * k as f32, 64.0, 5.0), 0.0, 1.7, 3))));
            st.at.insert(*id, k);
            st.soc.live.insert(*id);
        }
        st.hear_news(5.0);
        told(&mut st);
        let news = |st: &mut Stage| {
            let mut v = vec![];
            for _ in 0..20 {
                st.hear_news(PAUSE);
                v.extend(told(st).into_iter().filter(|l| l.0 == Tone::News).map(|l| l.1));
            }
            v
        };
        // (what they have on them is seen to by whoever is there, as long as anybody is: `settle_estates`)
        for i in [PLAYER, ids[0], ids[1], ids[2]] {
            st.soc.p_mut(i).at = st.you.pos.into();
        }
        // one shoots, one is shot, and one sees it
        let arm = Stack::armed(Piece::plain(Class::Revolver)).arm().expect("a weapon");
        st.glance_for_test();
        st.soc.p_mut(ids[1]).fate.deathless = true;
        st.wound(ids[1], ids[0], 0.6, 0.0, &arm, 1.0, Vec3::X);
        let v = news(&mut st);
        assert_eq!(v.len(), 1, "{v:?}");
        let (a, b, here) = (st.soc.p(ids[0]).name(), st.soc.p(ids[1]).name(), st.soc.land.history.places[place as usize].name.clone());
        assert_eq!(v[0], format!("{a} shot {b} with a revolver in {here}."));
        // and this time that is the end of it
        st.soc.p_mut(ids[1]).fate.deathless = false;
        st.soc.p_mut(ids[1]).bag.add(Stack::armed(Piece::plain(Class::Pistol)));
        st.kill(ids[1], ids[0], "a gunshot");
        let v = news(&mut st);
        eprintln!("{v:#?}");
        assert!(!v.is_empty() && v.iter().all(|l| l.contains(&b) && l.starts_with(char::is_uppercase) && l.ends_with('.') && !l.contains("  ") && !l.contains("..")), "{v:?}");
        // whoever goes through the pockets of the dead is not in the paper for it; what is taken off somebody who is there to say so, is
        let n = st.soc.notable.len();
        let mut a = st.live[2].take().expect("there");
        a.pos = Vec3::new(5.0, 64.0, 5.5);
        for _ in 0..60 {
            st.glance_for_test();
            if st.strip(&mut a, ids[1], 0.05) {
                break;
            }
        }
        st.live[2] = Some(a);
        assert!(st.soc.p(ids[2]).bag.iter().any(|s| s.piece.is_some_and(|p| p.class == Class::Pistol)), "it is still on him");
        assert_eq!(st.soc.notable.len(), n);
        assert!(news(&mut st).is_empty());
    }
}
