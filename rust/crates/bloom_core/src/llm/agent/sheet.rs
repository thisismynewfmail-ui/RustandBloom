//! What is laid before the model when somebody is to think: who they are, what they want and owe, where they stand, what pulls at them,
//! what comes back to them, and what has just happened.
//!
//! All of it comes in pieces (`prompt::Brief`), each with how soon one could do without it, and there is as much of it as there is room for.
//! A small model with little room is told who somebody is, what they want, what is before them and what was said last. One with more is told
//! the rest of it as well. Nothing is cut through the middle: a piece is there or it is not. What drops out first is what lies longest ago,
//! and that has been gathered up in a few sentences before it goes ([`Stage::fold`]), so that nothing is there one moment and gone the next.
//!
//! The order is that in which it is best read: first what stays the same from one question to the next (and a server that remembers how the last
//! one began need not read that again), then what is so now, and at the end, next to the question itself, what has only just been said.

use super::cycle::Ask;
use super::heed::short;
use super::past::Cue;
use super::{Agent, Beat, Kind};
use crate::genome::Temper;
use crate::life::beast;
use crate::life::folk;
use crate::life::item::Skill;
use crate::life::mind::{self, Goal};
use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::llm::prompt::{self, Brief};
use crate::llm::wire::Dial;
use crate::time::{DAY, HOUR};

/// So many letters of the stream are kept as they were. When there is more, the oldest of it is gathered up.
pub const STREAM: usize = 7200;
/// and so many of what has been gathered.
pub const GIST: usize = 1500;

/// How clearly somebody can think, 0..1: it goes by the blood that gets to the head, and the air in it; by fever, drink, pain, and by whatever has been
/// put into them; and for those who were made by what there is left in the cell.
pub fn clarity(q: &Person) -> f32 {
    let b = &q.body;
    if let Some(d) = q.droid.as_ref() {
        return ((d.charge / 0.15).clamp(0.25, 1.0) * (1.0 - 0.6 * b.shock.min(1.0)) * b.wits.clamp(0.1, 1.0)).clamp(0.0, 1.0);
    }
    let blood = ((b.blood - 0.45) / 0.35).clamp(0.05, 1.0);
    let air = ((b.air - 0.3) / 0.5).clamp(0.05, 1.0);
    let fever = (1.0 - (b.heat - 38.6).max(0.0) * 0.22).clamp(0.3, 1.0) * (1.0 - (35.2 - b.heat).max(0.0) * 0.2).clamp(0.2, 1.0);
    let sleepy = (1.0 - 0.7 * b.drowsy) * if q.need.sleep < 0.12 { 0.75 } else { 1.0 };
    (b.wits.clamp(0.0, 1.0) * blood * air * fever * sleepy * (1.0 - 0.65 * b.drunk) * (1.0 - 0.3 * b.pain.min(1.0)) * (1.0 - 0.3 * b.shock.min(1.0)) * (1.0 - 0.3 * b.ring.min(1.0))).clamp(0.0, 1.0)
}
/// The same, in words, to whoever it is the case with; nothing, for a clear head.
pub fn haze(q: &Person) -> String {
    let b = &q.body;
    let c = clarity(q);
    if c > 0.82 {
        return String::new();
    }
    let mut v = vec![];
    if q.made() {
        if q.droid.as_ref().is_some_and(|d| d.charge < 0.15) { v.push("there is hardly anything left in your cell, and every thought has to be waited for") }
        if b.shock > 0.2 { v.push("the current has gone through you, and there are words missing") }
        if b.wits < 0.8 { v.push("something in your head has come loose") }
    } else {
        if b.blood < 0.8 { v.push("you have lost a lot of blood, and are cold, and everything is a long way off") }
        if b.air < 0.7 { v.push("you cannot get enough air") }
        if b.heat > 38.6 { v.push("you are burning with fever") }
        if b.heat < 35.2 { v.push("you are so cold that you have stopped shivering") }
        if b.drunk > 0.25 { v.push("you are drunk") }
        if b.drowsy > 0.25 { v.push("something you were given pulls you under") }
        if q.need.sleep < 0.12 { v.push("you have not slept") }
        if b.pain > 0.4 { v.push("there is not much in your head besides the pain") }
        if b.ring > 0.3 { v.push("your ears are ringing") }
        if b.wits < 0.7 && v.is_empty() { v.push("you have had a blow on the head") }
    }
    let how = if c > 0.6 { "Your head is not quite clear" } else if c > 0.35 { "You can hardly hold on to a thought" } else { "You are barely there; what you think comes in pieces" };
    format!("\n{how}{}.{}", if v.is_empty() { String::new() } else { format!(": {}", v.join(", and ")) }, if c < 0.6 { " It shows in how you speak: short, slow, some of it wrong. You make no long plans now." } else { "" })
}

/// What somebody is like, as a doctor would write it down rather than a neighbour: whatever is furthest from what most people are.
fn grain(t: &Temper) -> String {
    let mut v: Vec<(f32, &str)> = vec![];
    for (x, hi, lo) in [
        (t.extra, "you come alive among people", "people tire you, and you would rather watch than talk"),
        (t.agree, "you would rather give way than quarrel", "you do not mind being disliked"),
        (t.consc, "you finish what you begin", "you begin more than you finish"),
        (t.neuro, "you expect the worst, and lie awake over it", "it takes a great deal to shake you"),
        (t.novelty, "you cannot leave a new thing alone", "you like things as they were"),
        (t.aggro, "your temper is quick, and you say so with your hands", "you hate it when anybody shouts"),
        (t.empathy, "you feel what others feel, whether you want to or not", "other people's troubles are other people's"),
        (t.self_control, "you do nothing before you have thought about it", "you act first"),
        (t.open, "you are given to odd ideas", "you have no patience with ideas that nobody can use"),
        (t.bond, "whoever is yours is yours for good", "you do not hold on to people"),
        (t.passion, "when you want something you want all of it", "you keep your wanting to yourself"),
        (t.learn, "you see quickly how a thing works", "you have to do a thing with your hands before you understand it"),
    ] {
        v.push((x.abs(), if x > 0.0 { hi } else { lo }));
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let v: Vec<&str> = v.into_iter().take(4).filter(|x| x.0 > 0.6).map(|x| x.1).collect();
    if v.is_empty() { String::new() } else { format!(" Underneath: {}.", v.join("; ")) }
}
/// What they can do better than most.
fn able(q: &Person) -> String {
    let mut v: Vec<(f32, String)> = Skill::ALL.iter().map(|s| (q.skill(*s), s.name().to_lowercase())).filter(|x| x.0 > 0.35).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.truncate(4);
    if v.is_empty() { String::new() } else { format!(" You are good at {}.", folk::list(&v.into_iter().map(|x| x.1).collect::<Vec<_>>())) }
}
/// What they have got into the way of doing, and out of the way of.
fn ways(q: &Person) -> String {
    let mut v: Vec<(f32, Goal)> = Goal::ALL.iter().map(|g| (q.habit.get(*g as usize).copied().unwrap_or(0.0), *g)).filter(|x| x.0.abs() > 0.25 && !matches!(x.1, Goal::Captive | Goal::Relieve | Goal::Report)).collect();
    v.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
    let line = |v: Vec<&(f32, Goal)>| v.into_iter().take(3).map(|x| x.1.text().to_string()).collect::<Vec<_>>();
    let (up, down) = (line(v.iter().filter(|x| x.0 > 0.0).collect()), line(v.iter().filter(|x| x.0 < 0.0).collect()));
    let mut o = String::new();
    if !up.is_empty() {
        o += &format!(" It has become a habit with you to {}.", folk::list(&up));
    }
    if !down.is_empty() {
        o += &format!(" You have gone off this: to {}.", folk::list(&down));
    }
    o
}

/// How long ago, as anybody would say it.
pub fn ago(s: &Society, t: f64) -> String {
    let now = s.clock.t;
    let d = (now - t) / DAY;
    if d < 0.02 { "just now".into() } else if d < 0.3 { format!("{:.0} hours ago", (d * 24.0).max(1.0)).replace("1 hours", "an hour") } else if (now / DAY).floor() == (t / DAY).floor() { "earlier today".into() } else if d < 1.6 { "yesterday".into() } else if d < 40.0 { format!("{d:.0} days ago") } else {
        let years = d / s.clock.year_days() as f64;
        if years < 1.5 { format!("{:.0} months ago", (d / s.clock.month as f64).max(1.0)).replace("1 months", "a month") } else { format!("{years:.0} years ago") }
    }
}

impl Society {
    /// What pulls at somebody just now, the strongest first, and why: what the network and the needs would have them do, if nobody thought about
    /// it (`mind::weigh`).
    pub fn leanings(&self, id: Id) -> Vec<(Goal, f32, &'static str)> {
        let q = self.p(id);
        let ph = q.nature();
        let m = self.moment(id);
        let net = &self.nets[(q.culture as usize).min(9)];
        let t = net.think(mind::senses(q, &ph, &self.clock, &m));
        let mut v = mind::weigh(q, &ph, &self.clock, &m, &t);
        if self.ear.bent.contains_key(&id) {
            v.iter_mut().for_each(|g| g.1 += self.bend(id, g.0));
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        v
    }
}

impl Stage {
    /// So many letters may all of it be. What there is room for; and with a great deal of room no more than anybody could take in, for every
    /// word of it is read each time.
    fn breadth(&self, d: &Dial, kit: usize, besides: usize) -> usize {
        let all = (d.context.saturating_sub(d.most + 160) as usize * 7 / 2).saturating_sub(kit + besides);
        let most = 16_000 + (d.context.saturating_sub(8192) as usize) * 3 / 8;
        all.min(most.min(44_000)).max(1200)
    }

    /// Everything that is laid before them, for that question: `about` is whom it concerns, `words` what is being talked of.
    pub(super) fn sheet(&mut self, id: Id, ask: &Ask, about: &[Id], words: &str, d: &Dial, kit: usize, besides: usize) -> String {
        let room = self.breadth(d, kit, besides);
        let mut o = Brief::default();
        let now = self.soc.clock.t;
        // ---- what comes back to them: by whoever is concerned, by what is being said, by what they are about
        let place = self.lot_of(id);
        let mut cue = words.to_string();
        let mut whom: Vec<Id> = about.to_vec();
        if let Some(a) = self.brain.agents.get(id) {
            for b in a.mind.lately.iter().rev().filter(|b| b.kind != Kind::Time).take(3) {
                cue.push(' ');
                cue += &b.text;
            }
            if let Some(k) = a.now.run.as_ref().and_then(|r| a.mind.wants.aim(r.aim)) {
                cue += &format!(" {} {}", k.what, k.at().map_or("", |i| k.steps[i].text.as_str()));
            }
            if let Ask::Plan(k) | Ask::Lesson(k) = ask {
                if let Some(k) = a.mind.wants.aim(*k) {
                    cue += &format!(" {} {}", k.what, k.why);
                }
            }
        }
        if whom.is_empty() {
            if let Some(l) = self.get(id) {
                let mut v: Vec<(f32, Id)> = self.near(l.pos, 9.0).filter(|x| x.id != id && x.id < beast::BEAST0).map(|x| ((x.pos - l.pos).length(), x.id)).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                whom.extend(v.into_iter().take(3).map(|x| x.1));
            }
        }
        // (a fifth of it is for memories: at a great table there is more of them)
        let share = (room / 5).clamp(500, 6000);
        let n = (share / 130).clamp(4, 30);
        let got = self.brain.agents.get_mut(id).map(|a| a.past.recall(&Cue { now, about: &whom, words: &cue, place, n, most: share })).unwrap_or_default();
        let s = &self.soc;
        let remembered: Vec<String> = got.iter().map(|e| format!("{}: {}", ago(s, e.t), e.text)).collect();
        // ---- who they are
        prompt::who(s, id, &mut o);
        let q = s.p(id);
        let ph = q.nature();
        if !q.made() {
            o.say(2, grain(&ph.temper));
        }
        o.say(3, able(q));
        o.say(4, ways(q));
        let Some(a) = self.brain.agents.get(id) else { return o.fit(room) };
        if !a.conf.persona.trim().is_empty() {
            o.say(0, format!("\n{}", a.conf.persona.trim()));
        }
        if !a.mind.story.is_empty() && *ask != Ask::Wake {
            o.say(1, format!("\n\nHow you would tell it yourself: {}", a.mind.story));
        }
        // ---- what they want, and owe, and have set going
        self.wanted(a, &mut o);
        // ---- what anybody knows who lives there
        prompt::known(self, id, &mut o);
        // ---- what comes back
        if !remembered.is_empty() {
            let k = remembered.len().div_ceil(2);
            // (all in the order in which it happened; the ones that bear on it least are the first to go)
            let mut by: Vec<usize> = (0..got.len()).collect();
            by.sort_by(|a, b| (got[*b].weight + got[*b].who.iter().any(|w| whom.contains(w)) as u8 as f32).total_cmp(&(got[*a].weight + got[*a].who.iter().any(|w| whom.contains(w)) as u8 as f32)));
            let near: Vec<usize> = { let mut v = by[..k].to_vec(); v.sort_unstable(); v };
            let far: Vec<usize> = { let mut v = by[k..].to_vec(); v.sort_unstable(); v };
            let line = |v: &[usize]| v.iter().map(|i| remembered[*i].clone()).collect::<Vec<_>>().join("\n- ");
            o.say(2, format!("\n\nWhat comes back to you:\n- {}", line(&near)));
            if !far.is_empty() {
                o.say(4, format!("\n- {}", line(&far)));
            }
        }
        // ---- where they stand, and what they make of whoever is there
        prompt::here(self, id, &mut o);
        for w in whom.iter().take(4) {
            if let Some(v) = a.mind.views.get(w) {
                o.say(2, format!("\nWhat you have come to think of {}: {}.", short(s, id, *w), v.iter().rev().map(|x| x.1.trim_end_matches('.').to_string()).collect::<Vec<_>>().join("; ")));
            }
        }
        o.say(0, haze(q));
        if !matches!(ask, Ask::Dream) {
            o.say(1, self.pulls(id));
        }
        // ---- what has been, in short, and then moment by moment
        if !a.mind.gist.is_empty() {
            o.say(3, format!("\n\nEarlier, in short: {}", a.mind.gist));
        }
        self.stream(a, &mut o);
        let rules = prompt::rules(s, id);
        // (whoever is thinking is not speaking, and has to be told which of the two it is)
        let rules = if matches!(ask, Ask::Answer(_) | Ask::Words(..)) { rules } else { format!("{} What you write now nobody hears: it is what goes through your head. Whatever you want to say to somebody, you say with the tool for it.", rules.replace("Say only what you say aloud: short", "When you speak, be short")) };
        o.say(0, format!("\n\n{rules}"));
        let text = o.fit(room);
        if let Some(a) = self.brain.agents.get_mut(id) {
            a.now.recalled = remembered;
        }
        text
    }

    /// The same, for whoever is spoken to by the player.
    pub(crate) fn sheet_for_talk(&mut self, id: Id, words: &str, d: &Dial, kit: usize, besides: usize) -> String {
        self.sheet(id, &Ask::Answer(PLAYER), &[PLAYER], words, d, kit, besides)
    }
    /// And what they have in hand meanwhile.
    pub(crate) fn tools_in_talk(&self, id: Id) -> Vec<&'static crate::llm::wire::Tool> {
        let d = self.brain.dial().unwrap_or_default();
        self.hand_them(id, true, &Ask::Answer(PLAYER), d.context.saturating_sub(d.most) as usize * 7 / 6)
    }

    /// What they want, owe, and have set going.
    fn wanted(&self, a: &Agent, o: &mut Brief) {
        let (s, now) = (&self.soc, self.soc.clock.t);
        let open = a.mind.wants.open();
        if !open.is_empty() {
            let line = |v: &[&super::aims::Aim]| v.iter().map(|x| x.line(s, now)).collect::<Vec<_>>().join("\n- ");
            o.say(1, format!("\n\nWhat you are after:\n- {}", line(&open[..open.len().min(3)])));
            if open.len() > 3 {
                o.say(3, format!("\n- {}", line(&open[3..])));
            }
        }
        let v: Vec<String> = a.mind.wants.owed().take(6).map(|p| p.line(s, a.id, now)).collect();
        if !v.is_empty() {
            o.say(1, format!("\nPromised: {}.", v.join("; ")));
        }
        let v: Vec<String> = a.mind.wants.threads.iter().rev().take(5).map(|t| format!("{}{}", t.what, if t.taker != 0 { format!(" ({} has said they will)", short(s, a.id, t.taker)) } else { " (nobody has answered yet)".into() })).collect();
        if !v.is_empty() {
            o.say(2, format!("\nYou have asked for this, and it is out of your hands for now: {}.", v.join("; ")));
        }
        let v: Vec<String> = a.mind.wants.resolves.iter().filter(|r| r.till > now).map(|r| format!("{} {}{}", if r.much < 0.0 { "not to" } else { "to" }, r.goal.text(), if r.why.is_empty() { String::new() } else { format!(", because {}", r.why) })).collect();
        if !v.is_empty() {
            o.say(2, format!("\nYou have resolved {}.", v.join("; ")));
        }
    }
    /// What pulls at them, and what they are doing about it.
    fn pulls(&self, id: Id) -> String {
        let v = self.soc.leanings(id);
        let v: Vec<String> = v.iter().take(5).filter(|x| x.1 > 0.12).map(|(g, u, why)| format!("{}{} ({why})", if *u > 1.1 { "strongly, to " } else if *u > 0.55 { "to " } else { "a little, to " }, g.text())).collect();
        if v.is_empty() { String::new() } else { format!("\nWhat pulls at you, whether you like it or not: {}.", v.join("; ")) }
    }
    /// The stream, each moment by itself: whatever lies longest ago is the first that can be done without.
    fn stream(&self, a: &Agent, o: &mut Brief) {
        let v: Vec<&Beat> = a.mind.lately.iter().collect();
        if v.is_empty() {
            return;
        }
        o.say(1, "\n\nWhat has gone on, up to this moment:");
        let n = v.len();
        let mut hour = i64::MIN;
        for (i, b) in v.iter().enumerate() {
            let back = n - 1 - i;
            let k = match back { 0..=5 => 1, 6..=13 => 2, 14..=25 => 3, 26..=45 => 4, _ => 5 };
            // (the hour is said when it has changed)
            let h = (b.t / (HOUR / 2.0)).floor() as i64;
            let at = if h != hour && b.kind != Kind::Time { hour = h; let mut c = self.soc.clock; c.t = b.t; format!("[{}] ", c.clock()) } else { String::new() };
            let text = match b.kind { Kind::Thought => format!("You thought: {}", b.text), Kind::Judged => format!("On second thoughts: {}", b.text), _ => b.text.clone() };
            o.say(k, format!("\n{at}{text}"));
        }
    }

    /// The oldest of the stream is to be gathered up: so much of it, as text, and how many moments that is. Nothing, while there is room.
    pub(super) fn overflowing(a: &Agent) -> Option<(usize, String)> {
        let size: usize = a.mind.lately.iter().map(|b| b.text.len() + 12).sum();
        if size <= STREAM {
            return None;
        }
        let (mut k, mut n) = (0, 0);
        while n < size - STREAM * 11 / 20 && k + 8 < a.mind.lately.len() {
            n += a.mind.lately[k].text.len() + 12;
            k += 1;
        }
        let t = a.mind.lately.iter().take(k).map(|b| match b.kind { Kind::Thought => format!("You thought: {}", b.text), _ => b.text.clone() }).collect::<Vec<_>>().join("\n");
        (k > 0).then_some((k, t))
    }
    /// It has been gathered up, in those words; or, if nobody has found any, in what weighed most of it.
    pub(super) fn fold(&mut self, id: Id, k: usize, words: Option<&str>) {
        let Some(a) = self.brain.agents.get_mut(id) else { return };
        let k = k.min(a.mind.lately.len());
        let old: Vec<Beat> = a.mind.lately.drain(..k).collect();
        a.mind.gist = match words {
            Some(w) => super::super::wire::one_line(w, GIST),
            None => {
                let mut v: Vec<(usize, &Beat)> = old.iter().enumerate().filter(|(_, b)| b.kind != Kind::Time).collect();
                v.sort_by(|a, b| b.1.weight.total_cmp(&a.1.weight).then(b.0.cmp(&a.0)));
                let (mut keep, mut n) = (vec![], 0);
                for (i, b) in v {
                    if n + b.text.len() > GIST * 2 / 5 || keep.len() > 7 {
                        break;
                    }
                    n += b.text.len();
                    keep.push((i, b.text.clone()));
                }
                keep.sort_by_key(|x| x.0);
                let new = keep.into_iter().map(|x| x.1).collect::<Vec<_>>().join(" ");
                let all = format!("{} {new}", a.mind.gist).trim().to_string();
                if all.len() <= GIST { all } else {
                    // (the beginning of it goes, as far as the end of a sentence)
                    let from = (all.len() - GIST..all.len()).find(|i| all.is_char_boundary(*i)).unwrap_or(0);
                    let cut = all[from..].find(". ").map_or(from, |i| from + i + 2);
                    all[cut..].to_string()
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_head_that_is_not_clear() {
        let s = crate::life::society::tests::world(5);
        let mut q = s.people.iter().skip(2).find(|p| p.alive() && !p.made() && p.age(&s.clock) > 20.0 && p.body == Default::default()).expect("somebody well").clone();
        assert!(clarity(&q) > 0.9 && haze(&q).is_empty());
        q.body.blood = 0.6;
        assert!(clarity(&q) < 0.6 && haze(&q).contains("blood"), "{} {}", clarity(&q), haze(&q));
        q.body = Default::default();
        q.body.drunk = 0.8;
        assert!(clarity(&q) < 0.6 && haze(&q).contains("drunk") && haze(&q).contains("no long plans"));
        q.body = Default::default();
        q.body.heat = 40.4;
        assert!(haze(&q).contains("fever"));
    }
}
