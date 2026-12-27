//! What the player is told as it happens, and what can be read off somebody at a glance.
//!
//! Anything that puts a line at the edge of the picture says what sort of line it is (`Tone`);
//! the interface gives each its own colour and picture. Nothing here decides what happens: it is
//! only the telling of it.

use super::item::How;
use super::live::{Bound, React};
use super::med::Part;
use super::person::{Id, *};
use super::society::doing;
use super::stage::*;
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

    /// One blow in words, when the player gives or takes it.
    pub(super) fn say_blow(&mut self, who: Id, by: Id, how: How, part: Part) {
        let at = part.name();
        let line = if who == PLAYER {
            let verb = match how { How::Edge => "cuts you in", How::Point => "gets you in", How::Shock => "burns you in", How::Gun => "shoots you in", How::Bow => "puts an arrow in", How::Blunt => "hits you in" };
            let n = self.called(by).0;
            let n = n[..1].to_uppercase() + &n[1..];
            if how == How::Bow { format!("{n} {verb} your {at}.") } else { format!("{n} {verb} the {at}.") }
        } else if by == PLAYER {
            let verb = match how { How::Edge => "cut", How::Point => "stab", How::Shock => "shock", How::Gun | How::Bow => "shoot", How::Blunt => "hit" };
            format!("You {verb} {} in the {at}.", self.called(who).0)
        } else {
            return;
        };
        self.toast(Tone::Harm, line);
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
        if self.news_t > 0.0 {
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
    pub fn about(&self, id: Id) -> String {
        let p = self.soc.p(id);
        if !p.alive() {
            return "dead".into();
        }
        let a = self.get(id);
        if !p.body.conscious() {
            return "out cold".into();
        }
        if let Some(a) = a {
            match a.bound {
                Bound::Free => {}
                Bound::Led => return "on a chain".into(),
                _ => return "bound".into(),
            }
            match a.react {
                React::Flee { .. } => return "running away".into(),
                React::Cower { .. } => return "cowering".into(),
                React::Yield { .. } => return "giving in".into(),
                React::Fight { foe, .. } => return if foe == PLAYER { "after you".into() } else { "fighting".into() },
                React::Arrest { who, .. } => return if who == PLAYER { "come to arrest you".into() } else { "making an arrest".into() },
                React::Help { .. } => return "helping".into(),
                React::Down { .. } => return "down".into(),
                React::Follow { who } => return if who == PLAYER { "with you".into() } else { format!("with {}", self.called(who).0) },
                React::Held { .. } | React::Startle { .. } | React::Gawk { .. } | React::None => {}
            }
        }
        if p.plight.as_ref().is_some_and(|q| q.sure > 0.55) {
            return "held here".into();
        }
        let Some(e) = &self.soc.errands[id as usize] else { return p.doing.text().into() };
        let home = e.lot.is_some() && e.lot == p.home.map(|h| (h.town, h.lot));
        if self.soc.clock.t < e.arrive && a.is_none_or(|a| !a.arrived) {
            let to = e.lot.and_then(|l| self.soc.lots.get(&l)).map(|f| f.name.trim_start_matches("the ").to_string()).filter(|n| !n.is_empty());
            return if home { "going home".into() } else { to.map_or("out walking".into(), |n| format!("off to the {}", n.trim_start_matches("The "))) };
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
                Some(Face { id: a.id, name, known, doing: self.about(a.id), health: if p.alive() { (p.body.health() * 0.01).clamp(0.0, 1.0) } else { 0.0 }, foe, far: d })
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
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
        st.say_blow(id, PLAYER, How::Edge, Part::Chest);
        st.say_blow(PLAYER, id, How::Blunt, Part::ThighL);
        st.say_blow(id, id + 1, How::Blunt, Part::ThighL);
        let v = told(&mut st);
        let what = st.soc.p(id).stranger(&c);
        assert_eq!(v, [(Tone::Harm, format!("You cut the {what} in the chest.")), (Tone::Harm, format!("The {what} hits you in the left thigh."))]);
    }

    /// Whoever is a stranger is what they are, and whoever is not has a name; and it can be seen
    /// what they are doing.
    #[test]
    fn a_face_has_a_name_once_one_knows_it() {
        let mut st = Stage::new(world(5), floor());
        let c = st.soc.clock;
        let id = (20..9000).find(|i| { let p = st.soc.p(*i); p.alive() && p.adult(&c) && p.role != Role::Stock }).expect("somebody");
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
}
