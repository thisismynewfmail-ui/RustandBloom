//! What a place has to say about those who were made, where everybody can read it: on the board, in the paper, on the walls, and in front of
//! whoever has the say.
//!
//! A place has no opinion. The people in it have, out of what they have been through (`dealings`), and some of them take up a pen. Somebody who
//! has been let go for one writes to the mayor. Somebody who saw what was done to one in the street writes as well, and has not slept. Somebody
//! was good to by one that belongs to the people opposite, and thinks that they ought to be told ([`reason`], [`letter`]). It hangs on the
//! board like anything that people write, and is read out in the council like anything that hangs there. The paper prints what has happened,
//! stops twenty people at the inn and asks them what they make of it, and counts right ([`column`]); after dark there is somebody with a
//! piece of chalk ([`chalked`]).
//!
//! And when there is enough of it, whoever has the say has to say something ([`Society::hears_them_out`]). What that is comes of who has written, of
//! what they make of them themselves, and of what they are like; and it holds until it is taken down ([`Ruling`]). So one town has none behind
//! its counters, and in another one is fined for leaving one out in the rain, and in most of them nothing is ever done about it.
//!
//! Where there are none, or nobody has had anything to do with them, there is nothing of this.

use super::clockwork::{regard, span};
use super::dealings::{self, named, What};
use super::inkwell;
use super::mind::{Goal, NG};
use super::pen::{Desk, Matter, Page, Paper, Why};
use super::person::{Id, *};
use super::post::Spot;
use super::society::{News, Society};
use super::talk::cap;
use crate::civ::phrase::{number, sentence};
use crate::droid::Seat;
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};
use serde::{Deserialize, Serialize};

type Lines = &'static [&'static str];
/// How good a reason to write, what sort of letter that makes, what is in it, where it goes, and what it tells whoever reads it.
type Reason = (f32, Why, Matter, Spot, Option<Memory>);

/// What a letter to the mayor is about, as it stands on the sheet (`Leaf::sum`): these begin where the things end that a place can be short
/// of, and so nobody goes and builds anything for them.
pub const PLACES: f32 = NG as f32 + 1.0;
pub const CRUELTY: f32 = NG as f32 + 2.0;
pub const SAFETY: f32 = NG as f32 + 3.0;
/// For so many days what has happened is still what has happened lately.
const LATELY: f64 = 30.0;

/// Something that has been decided about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rule {
    /// nobody is to be let go for one
    Places,
    /// whoever has the papers for one is to keep it in one piece
    Care,
    /// one that has raised its hand to anybody is to have its governor tightened
    Tighten,
}
/// By whom, and until when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ruling {
    pub rule: Rule,
    pub by: Id,
    pub when: f64,
    pub until: f64,
}
impl Rule {
    /// As it stands on the wall.
    pub fn text(self) -> &'static str {
        match self {
            Rule::Places => "Nobody is to be let go for one of those who were made. Whoever has done the sum is to do it again",
            Rule::Care => "Whoever has the papers for one of those who were made is to keep it in one piece, and is not to leave it lying where people have to step over it",
            Rule::Tighten => "One of those who were made that has raised its hand to anybody is to have its governor seen to, at the expense of whoever has the papers",
        }
    }
    /// And as somebody tells it.
    fn told(self) -> &'static str {
        match self {
            Rule::Places => "nobody is to be let go for one of those who were made",
            Rule::Care => "whoever has one of those who were made is to keep it in one piece",
            Rule::Tighten => "any of those who were made that has raised its hand to somebody is to have its governor tightened",
        }
    }
}

/// How a place stands with them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Standing {
    /// how many there are, and how many of them have work that somebody might be paid for
    pub tin: usize,
    pub posts: usize,
    /// who has been let go for one of late, and lives there still
    pub let_go: Vec<Id>,
    /// what has been done of late by one of them to somebody who was born, and what has been done to one
    pub harm: usize,
    pub wronged: usize,
    /// of so many people asked, this many call one "who", this many "which", and this many would sooner not have been asked after dark
    pub asked: usize,
    pub warm: usize,
    pub cool: usize,
    pub uneasy: usize,
}
impl Standing {
    /// How much there is in the air: 0 nobody gives them a thought .. 1 nobody talks of anything else.
    pub fn heat(&self) -> f32 {
        (0.09 * self.let_go.len() as f32 + 0.07 * self.harm as f32 + 0.05 * self.wronged as f32).min(1.0)
    }
}

// ----------------------------------------------------------------------- a reason to write

/// What somebody who was born would put on paper about one of them, and how much. Nothing, for whoever has nothing of the kind to say.
pub(super) fn reason(s: &Society, id: Id) -> Option<Reason> {
    let q = s.p(id);
    if q.made() || !q.adult(&s.clock) {
        return None;
    }
    let been = dealings::with(s, id, None);
    if been.is_empty() {
        return None;
    }
    let (now, town) = (s.clock.t, q.town);
    let ph = q.nature();
    let t = &ph.temper;
    let has = |w: &str| q.has_tag(w) as u8 as f32;
    let forward = 0.10 * (has("blunt") + has("stubborn") + has("diligent")) + 0.16 * (t.extra - 0.4) - 0.10 * (has("shy") + has("reserved"));
    // (whoever has the say does not write to themselves; and nobody writes twice about the same thing while the first letter still hangs there)
    let may = |k: f32| s.head_of(town as usize) != id && !s.leaves.iter().any(|l| l.page.by == id && l.sum == k);
    let mut v: Vec<Reason> = vec![];
    for d in &been {
        let days = (now - d.when) / DAY;
        let tin = Some((d.what, d.it));
        let told = Memory { when: d.when, act: d.act, by: d.it, to: d.other, place: town, feel: d.act.weigh().0, sure: d.sure, from: 0, note: String::new() };
        let board = |w: f32, k: f32, what: String, m: Memory| (w, Why::Complain, Matter { tin, sum: k, what, ..Default::default() }, Spot::Board(town), Some(m));
        let n = named(s, id, d.it);
        match d.what {
            What::Replaced if days < 14.0 => {
                let place = dealings::place_of(s, d.it);
                // (when one has had a night or two to think about it, there are the others to whom it has happened)
                let others = have_been_let_go(s, town as usize);
                let one = others.iter().copied().filter(|i| *i != id && s.p(*i).role == Role::None && s.p(*i).plan.is_empty()).max_by(|a, b| { let k = |i: Id| q.tie(i).map_or(0.0, |t| t.known + t.like); k(*a).total_cmp(&k(*b)) });
                if let (Some(o), Some(inn)) = (one.filter(|_| days > 1.0 && q.role == Role::None && !has_sat_down(s, id, &others, 0.0)), table(s, town)) {
                    let day = if s.clock.hour() > 11.0 { 1 } else { 0 };
                    v.push((0.36 + forward + 0.1 * t.extra.max(0.0), Why::Invite, Matter { to: o, tin, inn, hour: 20.0, day, ..Default::default() }, Spot::Sent(now + 5.0 * HOUR), None));
                }
                if may(PLACES) {
                    v.push(board(0.50 + forward + 0.2 * t.aggro, PLACES, format!("they were let go at {place} for one of those who were made, and it is not paid"), Memory { by: d.other, to: id, ..told.clone() }));
                }
                // and there is whoever did the sum
                let boss = s.p(d.other);
                if let Some(h) = boss.home.filter(|h| d.other > PLAYER && boss.alive() && h.town == town && t.aggro > 0.55 && !s.leaves.iter().any(|l| l.page.by == id && l.to == d.other)) {
                    v.push((0.32 + 0.6 * (t.aggro - 0.5), Why::Feud, Matter { to: d.other, tin, ..Default::default() }, Spot::Door(town, h.lot), None));
                }
            }
            What::Seen if d.weight > 0.13 && d.sure > 0.6 && days < 6.0 && d.other != 0 && may(CRUELTY) => {
                v.push(board(0.22 + 0.9 * d.weight + forward, CRUELTY, format!("they saw what was done to {n}, and nobody stopped it"), Memory { by: d.other, to: d.it, ..told }));
            }
            What::Hurt if days < 6.0 && may(SAFETY) => v.push(board(0.30 + 0.5 * d.weight.abs() + 0.2 * t.neuro + forward, SAFETY, format!("{n} has raised its hand to them"), Memory { to: id, ..told })),
            What::Harm if d.sure > 0.6 && days < 6.0 && may(SAFETY) => v.push(board(0.18 + 0.7 * d.weight.abs() + 0.2 * t.neuro + forward, SAFETY, format!("{n} has raised its hand to somebody"), told)),
            // whose it is ought to be told what they have there; nobody else will tell them
            What::Nursed | What::Saved if days < 6.0 => {
                let Some(k) = s.p(d.it).droid.as_ref().filter(|k| k.owned()) else { continue };
                let boss = if k.owner != 0 { k.owner } else { k.firm.and_then(|l| s.lots.get(&l)).map_or(0, |f| f.owner) };
                let o = s.p(boss);
                let near = o.home.map(|h| (h.town, h.lot)) == q.home.map(|h| (h.town, h.lot));
                if boss > PLAYER && boss != id && o.alive() && !o.made() && !near && !s.leaves.iter().any(|l| l.page.by == id && l.to == boss) {
                    v.push((0.16 + 0.45 * d.weight + 0.2 * t.agree, Why::Thanks, Matter { to: boss, tin, ..Default::default() }, Spot::Sent(now + 5.0 * HOUR + if o.town == town { 0.0 } else { DAY }), None));
                }
            }
            // there is no stone for them, and somebody has a sheet of paper
            What::Dead if days < 5.0 && q.tie(d.it).is_some_and(|t| t.known > 0.4) && !s.leaves.iter().any(|l| l.why == Why::Missing && l.page.title == s.p(d.it).given) => {
                v.push((0.10 + 0.5 * d.weight, Why::Missing, Matter { tin, ..Default::default() }, Spot::Board(town), None));
            }
            _ => {}
        }
    }
    let k = (0..v.len()).max_by(|a, b| v[*a].0.total_cmp(&v[*b].0))?;
    Some(v.swap_remove(k))
}

/// Who has been let go in a place for one of them of late, and lives there still.
fn have_been_let_go(s: &Society, ti: usize) -> Vec<Id> {
    let mut v: Vec<Id> = vec![];
    for n in s.towns[ti].news.iter().filter(|n| n.act == Deed::Fired && s.clock.t - n.t < LATELY * DAY) {
        if s.p(n.to).alive() && s.p(n.to).town as usize == ti && !v.contains(&n.to) {
            v.push(n.to);
        }
    }
    v
}
/// Where people sit down with one another there: the first house that pours and has a name.
fn table(s: &Society, town: u16) -> Option<String> {
    let l = s.towns[town as usize].uses.get(Goal::Drinkup as usize)?.iter().copied().find(|l| s.lots.get(&(town, *l)).is_some_and(|f| !f.name.is_empty()))?;
    let n = s.lots[&(town, l)].name.trim_start_matches("The ").trim_start_matches("the ").to_string();
    Some(if n.contains("'s ") { n } else { format!("the {n}") })
}
/// How a note ends that is about having asked somebody to that table.
const TABLE: &str = " of us now.";
/// Have they sat down with somebody to whom it has happened as well, or been asked to? So many days ago at least.
fn has_sat_down(s: &Society, id: Id, others: &[Id], ago: f64) -> bool {
    let about = |i: Id| s.p(i).journal.iter().rev().take(80).any(|n| n.text.ends_with(TABLE) && (i == id || n.who.first() == Some(&id)) && s.clock.t - n.when > ago * DAY);
    about(id) || others.iter().any(|i| *i != id && about(*i))
}
impl Society {
    /// Somebody has asked another to whom it has happened to sit down with them.
    pub(super) fn asks_to_the_table(&mut self, by: Id, to: Id, inn: &str) {
        let (now, n) = (self.clock.t, have_been_let_go(self, self.p(by).town as usize).len());
        let line = format!("I have asked {} to {inn}. There are {}{TABLE}", self.p(to).given, number(n));
        self.p_mut(by).note(now, line, 0.4, vec![to]);
    }
}

/// The same, for whoever is in a state to write at all, and has written nothing about any of them for three days.
fn to_write(s: &Society, id: Id) -> Option<Reason> {
    let q = s.p(id);
    if id <= PLAYER || q.made() || !q.alive() || q.role == Role::Stock || q.plight.is_some() || !q.body.conscious() || s.leaves.iter().any(|l| l.tin && l.page.by == id && s.clock.t - l.page.when < 3.0 * DAY) {
        return None;
    }
    reason(s, id)
}
impl Society {
    /// Whoever something has happened to sits down and writes about it, if it was one of those who were made that it happened with. Their own dice
    /// are thrown for that: whatever else people write to one another they write.
    pub(super) fn puts_it_on_paper(&mut self, i: Id) {
        if let Some((w, why, m, spot, news)) = to_write(self, i).filter(|r| r.0 > 0.25) {
            std::mem::swap(&mut self.rng, &mut self.oil);
            if self.rng.f32() < w * 1.3 {
                self.take_up_pen(i, why, m, spot, news);
            }
            std::mem::swap(&mut self.rng, &mut self.oil);
        }
    }
    /// Once an hour, in a place that has some of them: whoever has the most to say about them, of a few who are asked.
    pub(super) fn write_about_them(&mut self, folk: &[Id], near: bool) {
        if folk.is_empty() {
            return;
        }
        std::mem::swap(&mut self.rng, &mut self.oil);
        let mut best: Option<(Id, Reason)> = None;
        for _ in 0..if near { 9 } else { 5 } {
            let i = folk[self.rng.below(folk.len())];
            if self.live.contains(&i) && self.errands[i as usize].is_none() {
                continue;
            }
            if let Some(r) = to_write(self, i) {
                if best.as_ref().is_none_or(|b| r.0 > b.1 .0) {
                    best = Some((i, r));
                }
            }
        }
        if let Some((i, (w, why, m, spot, news))) = best {
            if self.rng.f32() < if near { w * 0.6 } else { w } {
                self.take_up_pen(i, why, m, spot, news);
            }
        }
        std::mem::swap(&mut self.rng, &mut self.oil);
    }
}

// ----------------------------------------------------------------------- what is on the sheet

/// `{job}` `{place}` `{it}` `{other}` `{ago}` `{inn}` `{home}`
const LET_GO: Lines = &[
    "To the mayor, or whoever opens these. I was a {job} at {place}. There is one of those who were made there now, by day and by night, and it is not paid for it, and so I was too dear. I should like to be told [what I ought to have cost|how much less than nothing I ought to have asked for]. I [can start on Moonday|still have the key]",
    "Sir, or Madam. {other} has let me go from {place}, and has something in my place that does not eat. {home}. I have nothing against it. It [held the door for me|said that it was sorry to hear it]. But it pays no tithe, and I did, and [I should like that to be written down somewhere|somebody ought to have noticed]",
    "With respect. It is about {it}, at {place}. It does what I did, and it does it without looking up, and that is not what I am writing about. I am writing about who is to buy what it sells, when nobody has been paid",
];
/// From somebody who has sat down with the others.
const WE_HAVE_TALKED: Lines = &[
    "With respect. We have talked about it at {inn}, those of us whom it has happened to. There are {n} of us in this town. I was a {job}, at {place}. We do not want anything broken. We want to be told who is to buy what they sell, when nobody has been paid, and [we have the time to wait for the answer|we would come and hear it, if there were chairs]",
    "Sir, or Madam. There are {n} of us who have been let go here for one of those who were made, and we have sat at a table about it, at {inn}. It is [no quarrel with them|nothing against them]. It was not they who did the sums. Will you ask those who did [to come and sit there as well|what they think that we do all day]",
];
/// To somebody else to whom it has happened. `{n}` `{inn}` `{on}` `{hour}`
const COME_ALONG: Lines = &[
    "I was a {job} at {place}, and there is one of those who were made there now. It has happened to you as well, and so I am asking you. {on}, {hour}, at {inn}. Nobody is going to [break|do] anything. I should only like to sit at a table with somebody who [does not tell me that there are other places|still wakes up in time for it]",
    "There are {n} of us now whom they have let go for one of those who were made. I have counted. {on}, {hour}, at {inn}. [Bring whoever else it has happened to|I shall have my back to the wall and my old apron on]. If it comes to nothing we shall have sat somewhere warm",
];
/// The same, from somebody whose patience was the first thing to go.
const LET_GO_HARD: Lines = &[
    "There is a thing standing where I stood, at {place}, and it has my apron on. Somebody did a sum there, and I was what was left over. I do not say that anybody is going to put a hammer to it. I say [what is being said|that there are hammers], and I ask for it to be looked into by somebody who can be let go himself",
    "You will have had other letters about this, and you will have other letters. I was a {job}. {it} is a {job}. One of us [has rent to pay|gets cold]. If it is all the same to you which, say so, and sign it",
];
/// To whoever let them go, on their own door.
const YOUR_SUM: Lines = &[
    "I have done your sum again. You left out [what I know about the cellar|the back door, which does not shut unless one knows how|the eleven people a day who only ever came in to talk]. {it} will not tell you, because you have not asked it. I would have told you",
    "It does not steal, you said. I should like to know what made you think of that. I was a {job} for you, and I [never took so much as a nail|counted your till right when you counted it wrong]. I hope that it [breaks|is very happy] there",
];
/// `{other}` `{did}` `{it}` `{ago}`
const ILL_USED: Lines = &[
    "To whoever it is that one writes to about this, for there is nobody at the window. {other} {did} one of those who were made, {ago}, and I was there. I know whose it is, before the law. I am writing about [whose it is otherwise|who it is]. It asked whether it had done something wrong. Is there [a rule|anything] against that? If there is none, I should like to know who forgot it",
    "Sir, or Madam. {other} {did} {it}, {ago}. 'It is only one of those,' said everybody who went by, and I said so too. I have not slept well since. They leave them switched on, while they do that. They [might at least switch them off|must know that they are switched on]. I put it where [it can be read|somebody else can have it]",
    "With respect, and I do not write as a rule. When {other} {did} {it}, {ago}, it said 'please'. I cannot find [out who taught it to|anybody who thinks that this is a matter for the watch]. I think that somebody who can say 'please' [is a matter for somebody|ought not to have to]",
];
/// `{it}` `{did}` `{whom}` `{ago}`
const RAISED_A_HAND: Lines = &[
    "To the mayor. {it} {did} {whom}, {ago}. We are told that they cannot. I should like whoever tells us that to [say it again, standing next to one|come and live in our street]. I ask for something to be done about it before it [is done about by itself|happens to somebody with more friends]",
    "With respect. One of those who were made {did} {whom}. It was a fault, we are told, and has been seen to. I [asked to be shown the fault|asked who had the papers for it, and was told that it was being looked into]. A dog is shut up for less, and nobody has ever told me that a dog cannot",
];
/// To whoever has the papers. `{it}` `{they}` `{them}` `{did}` `{ago}`
const YOURS_WAS_GOOD: Lines = &[
    "It is about {it}, who is yours, as it says on the paper. {They} {did} me, {ago}, and {they} will not have told you, because nobody will have asked. I do not know what one does. One cannot very well send {them} a cake. So I am telling you. [Be good to {them}|If ever you mean to sell {them}, would you come to me first]",
    "You have one of those who were made about the place, {it}. I had always walked past {them}. {They} {did} me, {ago}, and I have been thinking since about how many times I have walked past {them}. I thought that you ought to know what you have there. [Does {they} have everything {they} needs?|I do not know what {they} would like. Do you?]",
];
/// `{it}` `{long}` `{They}` `{cause}`
const NO_FLOWERS: Lines = &[
    "{it}. With us for {long}. {cause}. We asked about a stone, and were asked what we wanted it for. No flowers: {they} would only have [put them in water|had to clear them up]",
    "{it} is gone, after {long}. {cause}. [The step has not been done since|Nobody else ever knew where anything was]. We are told that there was nobody in there. Somebody used to [wait up for us|ask us how we had slept], and we should like it to be known that it was {it}",
];

/// The sheet itself, for whoever has a reason of that sort (`Matter::tin`).
pub(super) fn letter(d: &mut Desk, by: Id, why: Why, m: &Matter) -> Page {
    let s = d.s;
    let Some((what, it)) = m.tin else { return Page::default() };
    let been = dealings::with(s, by, Some(it));
    let Some(x) = been.iter().find(|x| x.what == what) else { return Page::default() };
    let (q, o) = (s.p(by), s.p(it));
    let ph = q.nature();
    let here = s.land.history.places[q.town as usize].name.clone();
    let [they, them, ..] = o.spoken_of();
    let person = |i: Id| if i == 0 { "somebody".to_string() } else if i == by { "me".into() } else { super::say::whom(s, by, i) };
    // (how many of them there are at home is asked of the house, and not made up)
    let n = q.home.map_or(1, |h| s.dwellers((h.town, h.lot)).len().max(1));
    let home = if n < 2 { "I do, and I am not used to going without".to_string() } else { format!("I do, and there are {} of us at home who do", number(n)) };
    let ago = super::say::ago(((s.clock.t - x.when) / DAY).max(0.0));
    let long = span(&s.clock, (s.clock.t - q.tie(it).map_or(x.when, |_| o.born.max(q.born))).max(DAY));
    let name = named(s, by, it);
    let cause = if o.cause.is_empty() { "It was very quick, we are told".to_string() } else { format!("It was {}", o.cause) };
    let (place, inn, whom) = (dealings::place_of(s, it), d.inn(), person(x.other));
    let whom = if x.what == What::Hurt { "me".to_string() } else { whom };
    let up = cap(they);
    let others = have_been_let_go(s, q.town as usize);
    let (n, on) = (number(others.len().max(1)), crate::time::DAYS[(s.clock.day() + m.day as i64).rem_euclid(7) as usize]);
    let (inn, hour) = (if m.inn.is_empty() { table(s, q.town).unwrap_or(inn) } else { m.inn.clone() }, super::pen::clock_time(m.hour));
    let slots: Vec<(&str, &str)> = vec![("n", &n), ("on", on), ("hour", &hour), ("They", &up), ("job", dealings::trade_of(s, by, it)), ("place", &place), ("it", &name), ("they", they), ("them", them), ("other", &whom), ("whom", &whom), ("did", dealings::did(x.act)), ("ago", &ago), ("inn", &inn), ("home", &home), ("long", &long), ("cause", &cause)];
    let hard = ph.temper.aggro > 0.6 || q.has_tag("hot-tempered") || q.has_tag("blunt");
    let lines = match (why, what) {
        (Why::Feud, _) => YOUR_SUM,
        (Why::Thanks, _) => YOURS_WAS_GOOD,
        (Why::Missing, _) => NO_FLOWERS,
        (Why::Invite, _) => COME_ALONG,
        (_, What::Replaced) if others.len() > 1 && has_sat_down(s, by, &others, 1.0) => WE_HAVE_TALKED,
        (_, What::Replaced) => if hard { LET_GO_HARD } else { LET_GO },
        (_, What::Seen) => ILL_USED,
        _ => RAISED_A_HAND,
    };
    let body = sentence(&mut d.r, lines, &slots);
    let to = if m.to > 0 { s.p(m.to).given.clone() } else { String::new() };
    let c = q.culture.min(8);
    let mut v = vec![];
    if matches!(why, Why::Complain | Why::Thanks | Why::Invite) {
        v.push(format!("{here}, {}", d.date(s.clock.t)));
    }
    if matches!(why, Why::Thanks | Why::Invite) {
        v.push(sentence(&mut d.r, inkwell::dear(c), &[("to", &to), ("season", s.clock.season_name())]).trim_end_matches('.').to_string());
    }
    v.push(body);
    match why {
        Why::Complain | Why::Invite => v.push(q.name()),
        Why::Thanks => v.push(q.given.clone()),
        _ => {}
    }
    let title = match why { Why::Complain => format!("To the mayor of {here}"), Why::Missing => o.given.clone(), Why::Feud => format!("To {to}"), _ => format!("{} to {to}", q.given) };
    let text = v.join("\n\n");
    let mut must = if text.contains(&o.given) { vec![o.given.clone()] } else { vec![] };
    if why == Why::Invite {
        must.extend([on.to_string(), inn.trim_start_matches("the ").to_string()]);
    }
    Page { paper: match why { Why::Missing => Paper::Poster, Why::Feud => Paper::Note, _ => Paper::Letter }, title, text, by, hand: q.name(), when: s.clock.t, must, ..Default::default() }
}

// ----------------------------------------------------------------------- in the paper, and on the wall

/// `{inn}` `{n}` `{warm}` `{cool}` `{uneasy}`: the paper has gone and asked.
fn asked(st: &Standing, inn: &str, r: &mut Rng) -> String {
    let say = |k: usize, one: &str, many: &str| match k { 0 => String::new(), 1 => format!(" One {one}."), k => format!(" {} {many}.", cap(&number(k))) };
    let end = *r.pick(&["The rest wanted to know what it paid.", "One of them turned out to be one. She was very nice about it.", "The answers were read back to them, and three changed theirs.", "We did not ask any of those who were built. We did not think of it until we were home."]);
    format!("WE ASKED. {} people were stopped at {inn}, and asked what they make of those who were built.{}{}{} {end}", cap(&number(st.asked)), say(st.warm, "said 'who'", "said 'who'"), say(st.cool, "said 'which'", "said 'which'"), say(st.uneasy, "asked to be walked home", "asked to be walked home"))
}
/// What the paper has to say about them, if there is anything that it could say: what has been decided, who has been let go, what hangs on the
/// board, and what people answered who were asked.
pub(super) fn column(s: &Society, place: u16, inn: &str, r: &mut Rng) -> Vec<String> {
    let ti = place as usize;
    let st = s.stands_with_them(ti);
    let mut v = vec![];
    if st.tin == 0 || st.asked < 5 {
        return v;
    }
    let now = s.clock.t;
    if let Some(k) = s.towns[ti].ruling.filter(|k| now - k.when < 9.0 * DAY) {
        v.push(format!("BY ORDER. {}. {}", k.rule.text(), r.pick(&["It is nailed up at the hall, and has been read by several of those whom it is about.", "It was read out. Somebody clapped, and was looked at.", "The paper has asked what is to happen to whoever does not, and has been thanked for its interest."])));
    }
    if !st.let_go.is_empty() {
        let names: Vec<String> = st.let_go.iter().take(4).map(|i| s.name(*i)).collect();
        v.push(format!("LET GO, for one of those who were made: {}. {}", super::folk::list(&names), r.pick(&["We print the names, and not the reasons. The reasons are standing behind the counters.", "There used to be a column here for marriages.", "They may be found at home, at any hour."])));
    }
    if let Some(l) = s.on_board(place).filter(|l| l.why == Why::Complain && l.sum > NG as f32 && !s.p(l.page.by).made()).max_by(|a, b| a.page.when.total_cmp(&b.page.when)) {
        // (as much of it as there is room for, and never half a sentence)
        let body = l.page.text.split("\n\n").nth(1).unwrap_or("");
        let mut o = String::new();
        for p in body.split_inclusive(". ").skip(1).take(3) {
            o += p;
        }
        if o.len() > 30 {
            v.push(format!("FROM A LETTER, that hangs on the board for whoever wants the rest of it: \u{201C}{}\u{201D} It is signed {}.", o.trim(), l.page.hand));
        }
    }
    if v.is_empty() && r.chance(0.35) || !v.is_empty() && r.chance(0.6) {
        v.push(asked(&st, inn, r));
    }
    if v.is_empty() && r.chance(0.3) {
        v.push(format!("At the last count there were {} of those who were built in {}, and {} of them at work. {}", number(st.tin), s.land.history.places[ti].name, number(st.posts), r.pick(&["The count was made by one of them, and is right.", "It was made at night, when they are easier to count.", "They were asked to stand still for it, and did."])));
    }
    v
}

/// Against them, for them, and by one of them who does the street.
const CHALK: [Lines; 3] = [
    &["IT DOESN'T EAT. WE DO", "WHOSE APRON", "{given} HAD THAT JOB", "hands that get tired made this wall", "ASK IT WHAT IT COSTS", "it waved. DON'T wave back", "they never blink. {place} blinks", "HOW MANY OF US DOES ONE OF THEM MAKE. do the sum"],
    &["there is somebody in there", "THEY LEAVE THEM ON", "say good night to the lamp. it says it back", "IT SAID PLEASE", "who is 'it'", "I counted the heads at the yard. they had counted me", "somebody hit one here and it apologised", "ask one what it wants. nobody has"],
    &["please disregard the above", "I am to wash this off. I have read it first", "(this wall has been washed on nine occasions. it is a good wall)", "we don't mind waiting", "I do this street. I know who wrote that. I shan't say"],
];
/// Somebody has been out with a piece of chalk, if there is anything about them in the air there: which side they are on is a matter of what
/// people make of them, and of what has happened.
pub(super) fn chalked(s: &Society, place: u16, r: &mut Rng) -> Option<String> {
    let ti = place as usize;
    // (hardly anywhere is there one at all, and nobody goes and asks twenty people about it before that is known)
    if !s.towns[ti].folk.iter().any(|i| s.p(*i).made()) {
        return None;
    }
    let st = s.stands_with_them(ti);
    if !r.chance((0.04 + 0.7 * st.heat()).min(0.45)) {
        return None;
    }
    let against = 0.3 + st.let_go.len() as f32 + 1.5 * st.harm as f32 + 0.2 * (st.cool + st.uneasy) as f32;
    let for_ = 0.3 + 1.2 * st.wronged as f32 + 0.25 * st.warm as f32;
    let k = r.weighted(&[against, for_, 0.5]);
    // (nobody's name is on a wall for that to whom it has not happened)
    let who = st.let_go.first().map(|i| s.p(*i).given.clone());
    let v: Vec<&str> = CHALK[k].iter().copied().filter(|l| who.is_some() || !l.contains("{given}")).collect();
    let l = v[r.below(v.len())];
    Some(l.replace("{given}", who.as_deref().unwrap_or("NOBODY")).replace("{place}", &s.land.history.places[ti].name))
}

// ----------------------------------------------------------------------- and what is done about it

impl Society {
    /// How a place stands with those who were made, as it is today.
    pub fn stands_with_them(&self, ti: usize) -> Standing {
        let t = &self.towns[ti];
        let now = self.clock.t;
        let mut st = Standing::default();
        for i in &t.folk {
            let q = self.p(*i);
            if let Some(d) = q.droid.as_ref().filter(|_| q.alive()) {
                st.tin += 1;
                st.posts += (d.on && q.post.is_some() && !matches!(q.role, Role::None | Role::Servant)) as usize;
            }
        }
        if st.tin == 0 {
            return st;
        }
        let made = |i: Id| i != 0 && (i as usize) < self.people.len() && self.p(i).made();
        for n in t.news.iter().filter(|n| now - n.t < LATELY * DAY) {
            if n.act != Deed::Fired && n.act.weigh().0 < -0.3 {
                st.harm += (made(n.by) && n.to != 0 && !made(n.to)) as usize;
                st.wronged += (made(n.to) && !made(n.by)) as usize;
            }
        }
        st.let_go = have_been_let_go(self, ti);
        // twenty people, and tomorrow twenty others
        let folk: Vec<Id> = self.mortals(ti).filter(|i| *i > PLAYER && self.p(*i).adult(&self.clock) && self.p(*i).role != Role::Stock).collect();
        let step = (folk.len() / 20).max(1);
        let from = hash(self.seed, &[ti as i64, self.clock.day(), 0x9071]) as usize % step;
        for i in folk.iter().skip(from).step_by(step).take(20) {
            let (warm, uneasy) = regard(self, *i, None);
            st.asked += 1;
            if warm > 0.18 { st.warm += 1 } else if warm < -0.12 { st.cool += 1 }
            st.uneasy += (uneasy > 0.45) as usize;
        }
        st
    }
    /// What there is to be said about them in the council, for whoever has to decide something (`talk_it_over`). Nothing, where there are none.
    pub(super) fn what_is_said_of_them(&self, ti: usize) -> Vec<String> {
        let st = self.stands_with_them(ti);
        let mut v = vec![];
        if st.tin == 0 {
            return v;
        }
        v.push(format!("There are {} androids there, and {} of them have work that people used to be paid for.", number(st.tin), number(st.posts)));
        if !st.let_go.is_empty() {
            v.push(format!("{} been let go for one lately: {}.", if st.let_go.len() == 1 { "One person has".to_string() } else { format!("{} people have", cap(&number(st.let_go.len()))) }, super::folk::list(&st.let_go.iter().take(4).map(|i| self.name(*i)).collect::<Vec<_>>())));
        }
        if st.asked > 4 {
            let is = |k: usize, one: &str, many: &str| format!("{} {}", number(k), if k == 1 { one } else { many });
            v.push(format!("Of {} people asked about them, {} of one as somebody, {} as a thing, and {} afraid of them.", number(st.asked), is(st.warm, "thinks", "think"), number(st.cool), is(st.uneasy, "is", "are")));
        }
        if let Some(r) = self.towns[ti].ruling {
            v.push(format!("It has been ruled that {}.", r.rule.told()));
        }
        v
    }
    /// So many letters of one sort hang on the board of a place.
    fn letters_about(&self, ti: usize, k: f32) -> usize {
        self.on_board(ti as u16).filter(|l| l.why == Why::Complain && l.sum == k).count()
    }
    /// How much sooner or later a place would have a works for them than it otherwise would, for what people there have been through: what whoever has the say
    /// makes of them, and how many have lost their places to one. Nought, where there are none yet.
    pub(super) fn leans_to_the_works(&self, ti: usize) -> f32 {
        if !self.towns[ti].folk.iter().any(|i| self.p(*i).made()) {
            return 0.0;
        }
        let (warm, uneasy) = regard(self, self.head_of(ti), None);
        let st = self.stands_with_them(ti);
        (0.20 * warm - 0.25 * (uneasy - 0.3).max(0.0) - 0.07 * st.let_go.len().min(5) as f32 - 0.05 * (self.letters_about(ti, PLACES) + self.letters_about(ti, SAFETY)).min(5) as f32 + 0.02 * (st.warm as f32 - st.cool as f32)).clamp(-0.5, 0.25)
    }
    /// Would whoever has that business send somebody home, now that there is one there who does not want paying? Not where it has been
    /// forbidden; sooner if they are fonder of money than of people; and not so soon while everybody can read on the board what came of the last time.
    pub(super) fn would_let_go(&self, ti: usize, owner: Id) -> f32 {
        let now = self.clock.t;
        if self.towns[ti].ruling.is_some_and(|r| r.rule == Rule::Places && r.until > now) {
            return 0.0;
        }
        let q = self.p(owner);
        let ph = q.nature();
        let t = &ph.temper;
        let has = |w: &str| q.has_tag(w) as u8 as f32;
        (1.10 - 0.6 * (t.empathy - 0.5) - 0.4 * (t.agree - 0.5) + 0.25 * has("greedy") - 0.25 * (has("kind") + has("generous")) - 0.15 * self.letters_about(ti, PLACES).min(4) as f32).clamp(0.05, 1.0)
    }

    /// Every night. Whoever has the say reads what hangs on the board about them; and now and then there is enough of it, or it comes near enough
    /// to what they think themselves, and something is nailed up beside it.
    pub(super) fn hears_them_out(&mut self, ti: usize) {
        let now = self.clock.t;
        if self.towns[ti].ruling.is_some_and(|r| r.until < now) {
            self.towns[ti].ruling = None;
        }
        let (places, cruelty, safety) = (self.letters_about(ti, PLACES) as f32, self.letters_about(ti, CRUELTY) as f32, self.letters_about(ti, SAFETY) as f32);
        if places + cruelty + safety == 0.0 || self.towns[ti].ruling.is_some() {
            return;
        }
        let head = self.head_of(ti);
        if head <= PLAYER {
            return;
        }
        let st = self.stands_with_them(ti);
        let (warm, uneasy) = regard(self, head, None);
        let q = self.p(head);
        let ph = q.nature();
        let t = &ph.temper;
        let has = |w: &str| q.has_tag(w) as u8 as f32;
        let w = [
            (Rule::Places, places, 0.07 * places + 0.05 * st.let_go.len() as f32 + 0.35 * (t.agree - 0.5) + 0.15 * uneasy - 0.25 * has("greedy")),
            (Rule::Care, cruelty, 0.10 * cruelty + 0.35 * warm + 0.015 * st.warm as f32),
            (Rule::Tighten, safety, 0.12 * safety + 0.05 * st.harm as f32 + 0.25 * uneasy + 0.2 * (t.neuro - 0.5) - 0.2 * warm.max(0.0)),
        ];
        let Some((rule, _, much)) = w.into_iter().filter(|x| x.1 > 0.0).max_by(|a, b| a.2.total_cmp(&b.2)) else { return };
        let mut r = Rng::new(hash(self.seed, &[ti as i64, self.clock.day(), 0x4EA2]));
        // (one letter is one letter; it takes several, or somebody who has been waiting for one)
        if much > 0.2 && r.chance((much - 0.1).min(0.8)) {
            self.rules_on_them(ti, head, rule, &mut r);
        }
    }
    /// It is decided, nailed up and in the paper; and it is done.
    pub(super) fn rules_on_them(&mut self, ti: usize, head: Id, rule: Rule, r: &mut Rng) {
        let (now, town) = (self.clock.t, ti as u16);
        self.towns[ti].ruling = Some(Ruling { rule, by: head, when: now, until: now + 40.0 * DAY });
        let here = self.land.history.places[ti].name.clone();
        let n = News { t: now, town, act: Deed::Told, by: head, to: 0, text: format!("It has been ruled in {here} that {}", rule.told()) };
        self.towns[ti].news.push(n.clone());
        self.notable.push(n);
        let text = format!("{}.\n\n{}\n\n{}, for {here}", rule.text(), r.pick(&["This is to be read by everybody whom it is about, and to everybody who cannot.", "It holds until it is taken down. Whoever takes it down will be asked why.", "There have been letters. They have been read."]), self.name(head));
        let page = Page { paper: Paper::Poster, title: "BY ORDER".into(), text, by: head, hand: self.name(head), when: now, ..Default::default() };
        self.leave_aside(true, Why::Warn, 0, page, Spot::Board(town), 9.0);
        let written: Vec<Id> = self.on_board(town).filter(|l| l.why == Why::Complain && l.sum > NG as f32).map(|l| l.page.by).collect();
        // (whoever wrote has been heard, for once)
        for i in written {
            if i > PLAYER && i != head && self.p(i).alive() {
                let q = self.p_mut(i);
                q.mood.add("joy", 0.15);
                let t = q.tie_mut(head, now);
                (t.like, t.trust) = ((t.like + 0.08).min(1.0), (t.trust + 0.08).min(1.0));
            }
        }
        match rule {
            Rule::Places => {
                for who in self.stands_with_them(ti).let_go {
                    self.has_the_place_back(who);
                }
            }
            Rule::Care => self.have_theirs_seen_to(ti),
            Rule::Tighten => self.are_tightened(ti),
        }
    }
    /// Whoever was let go for one, and has found nothing since, is taken on again, if the place is still there and is still whose it was. It
    /// is not as if nothing had been said; and the one that did it meanwhile stands there as well.
    fn has_the_place_back(&mut self, who: Id) {
        let now = self.clock.t;
        let been = dealings::with(self, who, None);
        let Some(d) = been.iter().find(|d| d.what == What::Replaced).copied().filter(|_| self.p(who).role == Role::None && self.p(who).post.is_none()) else { return };
        let Some(w) = self.p(d.it).post.filter(|w| self.lots.get(&(w.town, w.lot)).is_some_and(|f| f.owner == d.other)) else { return };
        let role = self.p(who).suited.filter(|r| !matches!(r, Role::None | Role::Child)).unwrap_or(self.p(d.it).role);
        let (place, it) = (self.house_of((w.town, w.lot)), self.p(d.it).given.clone());
        if let Some(f) = self.lots.get_mut(&(w.town, w.lot)).filter(|f| !f.staff.contains(&who)) {
            f.staff.push(who);
        }
        let live = self.live.contains(&who);
        let q = self.p_mut(who);
        (q.role, q.post) = (role, Some(Post { spot: u16::MAX, ..w }));
        q.mood.add("joy", 0.35);
        q.mood.anger *= 0.5;
        q.note(now, format!("I am at {place} again. It had to be nailed up in the square before they would. {it} has kept my hook free."), 0.7, vec![d.other, d.it]);
        // (it had not asked for it. That is easier to see from in there)
        let t = q.tie_mut(d.it, now);
        t.like = (t.like + 0.25).min(0.4);
        if !live {
            self.drop_errand(who);
            self.next(who);
        }
    }
    /// Whoever has one that is coming to pieces has it seen to, now that everybody is looking; and who has not got the money for it has not.
    fn have_theirs_seen_to(&mut self, ti: usize) {
        let bad: Vec<(Id, Seat, u8)> = self.towns[ti].folk.iter().filter_map(|i| {
            let d = self.p(*i).droid.as_ref().filter(|d| d.owned() && d.price.is_none())?;
            let (g, s) = Seat::ALL.into_iter().filter_map(|s| d.limb(s).filter(|l| !l.broken()).map(|l| (l.grade, s))).min_by_key(|x| x.0)?;
            (g < 3).then_some((*i, s, g))
        }).take(12).collect();
        for (i, s, g) in bad {
            self.have_seen_to(i, s, g + 1);
        }
    }
    /// One that has raised its hand to somebody is taken by the arm, and somebody opens the plate at the back of its neck.
    fn are_tightened(&mut self, ti: usize) {
        let now = self.clock.t;
        let made = |i: Id| i != 0 && (i as usize) < self.people.len() && self.p(i).made();
        let mut who: Vec<Id> = self.towns[ti].news.iter().filter(|n| now - n.t < LATELY * DAY && n.act.weigh().0 < -0.3 && made(n.by) && !made(n.to) && n.to != 0).map(|n| n.by).filter(|i| self.p(*i).alive()).collect();
        who.sort();
        who.dedup();
        for i in who {
            let boss = self.p(i).droid.as_ref().map_or(0, |d| d.owner);
            let q = self.p_mut(i);
            if let Some(d) = q.droid.as_deref_mut() {
                (d.govern, d.dread) = (d.govern.max(0.95), (d.dread + 0.18).min(1.0));
            }
            q.mood.add("fear", 0.35);
            q.note(now, "They have opened the plate, and turned something, and shut it. I know that there was more to that thought than this. I can feel where it stops.", 0.8, vec![]);
            if boss > PLAYER && self.p(boss).alive() {
                let c = self.p(boss).coins.min(12.0);
                self.p_mut(boss).coins -= c;
                self.towns[ti].treasury += c;
            }
        }
    }
}

/// What is paid for somebody who has work in a place, and to whom, as it stands in the books there: for one of those who were made it goes to
/// whoever has the papers; and where that is the house itself, or whoever keeps it, nobody is paid.
pub(super) fn wage_of(s: &Society, lot: Option<(u16, u16)>, i: Id) -> String {
    let q = s.p(i);
    let (name, role, wage) = (s.name(i), q.role.title(), q.role.wage());
    match s.purse_of(i, lot) {
        Some(o) if o == i => format!("{name}, {role}, {wage:.0} a day"),
        Some(o) => format!("{name}, {role}, {wage:.0} a day, to {}", s.name(o)),
        None => format!("{name}, {role}, nothing by the day; current, and oil"),
    }
}
/// What a child has put into a drawing who has one of them at home. (Children of that age write as they please.)
pub(super) fn drawn(s: &Society, kid: Id, r: &mut Rng) -> Option<String> {
    let v = dealings::with(s, kid, None);
    let d = v.iter().find(|d| matches!(d.what, What::Roof | What::Raised))?;
    if !r.chance(0.35) {
        return None;
    }
    let (o, me) = (s.p(d.it), &s.p(kid).given);
    let pet = super::clockwork::pet_name(kid, o);
    let [they, them, ..] = o.spoken_of();
    let part = dealings::mark(s, d.it).filter(|m| m.1).map(|m| m.0.kind());
    let age = number(s.p(kid).age(&s.clock).max(3.0) as usize);
    Some(match part {
        Some(p) => format!("{pet}. I gave {them} the {p} back. it is the red one. {me}, {age}"),
        None => r.pick(&[format!("this is {pet}. {they} is this big and I am this big. {me} aged {age}"), format!("{pet} doing the voices. all of them are {pet}. By {me}"), format!("ME and {pet} and nobody is making {them} do anything. {me}, {age}")]).clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::dealings::tests::{folk, happened, heart, let_go};
    use super::super::made::tests::{corner, one};
    use super::super::society::tests::world;
    use super::super::stage::Stage;
    use super::*;
    use crate::civ::phrase::whole;
    use crate::droid::Class;
    use crate::world::chunk::Store;
    use crate::world::props::{p, Prop};
    use std::sync::Arc;

    /// Somebody writes it, if they have a reason, and it goes where it goes.
    fn writes(s: &mut Society, id: Id) -> Option<(u32, f32)> {
        let (w, why, m, spot, news) = reason(s, id)?;
        Some((s.take_up_pen(id, why, m, spot, news), w))
    }
    /// So many more letters of one sort on the board, by people who have none there yet. (What is in them does not matter to whoever counts them.)
    fn hang(s: &mut Society, by: &[Id], k: f32) {
        for i in by {
            let town = s.p(*i).town;
            let page = Page { paper: Paper::Letter, title: "To the mayor".into(), text: "Here, today\n\nSir. It is as I say. It is not as they say.\n\nYours".into(), by: *i, hand: s.p(*i).name(), when: s.clock.t, ..Default::default() };
            let n = s.leave_aside(true, Why::Complain, 0, page, Spot::Board(town), 6.0);
            s.leaves.iter_mut().find(|l| l.id == n).expect("just hung up").sum = k;
        }
    }

    /// Somebody has been let go for one, and it hangs on the board: what they were, where, and that it is not paid. The council hears of it.
    /// It is not one of the things that a place can be short of; and nobody else's next letter reads otherwise for it.
    #[test]
    fn whoever_was_let_go_writes_to_the_mayor() {
        let mut s = world(5);
        let ((t, l), owner, who, it) = let_go(&mut s, Class::Basic);
        let ti = t as usize;
        let (place, job, lack, next) = (s.house_of((t, l)), dealings::trade_of(&s, who, it), s.towns[ti].lack.clone(), s.next_leaf);
        s.p_mut(who).tags.clear();
        assert_ne!(s.head_of(ti), who);
        let (n, w) = writes(&mut s, who).expect("there is a reason");
        let leaf = s.leaf(n).expect("written").clone();
        eprintln!("{}\n\n{}\n", leaf.page.title, leaf.page.text);
        assert!(w > 0.3 && leaf.why == Why::Complain && leaf.spot == Spot::Board(t) && whole(&leaf.page.text) && leaf.page.text.contains(&s.p(who).name()));
        assert!([place.trim_start_matches("the "), job, &s.p(it).given].iter().any(|x| leaf.page.text.contains(x)), "{}", leaf.page.text);
        assert!(s.towns[ti].lack == lack && s.next_leaf == next && n >= 0x8000);
        assert!(leaf.news.is_some_and(|m| m.act == Deed::Fired && m.by == owner && m.to == who));
        assert!(reason(&s, who).is_none_or(|r| r.1 != Why::Complain), "and one letter is enough, while it hangs there");
        // whoever has the say has it on their desk, and anybody who is asked what to build is told
        let head = s.head_of(ti);
        assert!(s.p(head).journal.iter().any(|n| n.text.contains("let go")));
        let said = s.what_is_said_of_them(ti);
        eprintln!("{}", said.join("\n"));
        assert!(said.iter().any(|x| x.contains(&s.name(who))) && said.len() >= 3);
        // the paper has it as well, with the name
        let v: Vec<String> = (0..12).flat_map(|k| column(&s, t, "the Fox", &mut Rng::new(k))).collect();
        assert!(v.iter().any(|x| x.starts_with("LET GO") && x.contains(&s.name(who))) && v.iter().any(|x| x.starts_with("WE ASKED")) && v.iter().any(|x| x.starts_with("FROM A LETTER")), "{v:#?}");
        assert!(v.iter().all(|x| whole(x)));
    }

    /// Two of them have been let go. The one writes to the mayor, and when that has been hanging there for some days, to the other; and there they are,
    /// at a table, on the evening that it says. The next letter to the mayor is from all of them.
    #[test]
    fn they_sit_down_about_it() {
        let mut s = world(5);
        let ((t, _), _, a, _) = let_go(&mut s, Class::Basic);
        s.clock.t += 0.1 * DAY;
        let (l, _, b, it) = let_go(&mut s, Class::Labor);
        assert!(l.0 == t && a != b);
        for i in [a, b] {
            s.p_mut(i).tags.clear();
            s.p_mut(i).plan.clear();
            // (somebody hot-tempered would have written to whoever did the sum, first)
            s.p_mut(i).pheno();
            Arc::make_mut(s.p_mut(i).pheno.as_mut().expect("a nature")).temper.aggro = 0.2;
        }
        assert!(reason(&s, b).is_some_and(|r| r.1 == Why::Complain), "first things first");
        let first = writes(&mut s, b).expect("a letter").0;
        s.clock.t += 3.5 * DAY;
        let inn = table(&s, t).expect("somewhere that pours");
        let (n, _) = writes(&mut s, b).expect("and another");
        let l = s.leaf(n).expect("written").clone();
        eprintln!("{}\n\n{}\n", l.page.title, l.page.text);
        assert!(l.why == Why::Invite && l.to == a && whole(&l.page.text) && l.page.text.contains(&inn) && l.page.must.iter().all(|m| l.page.text.contains(m)));
        assert!(!s.leaf(first).expect("it still hangs there").page.text.contains(&inn));
        // both of them mean to be there, at the same hour
        s.clock.t += 0.4 * DAY;
        s.postman();
        let at = |s: &Society, i: Id| s.p(i).plan.iter().find(|p| p.goal == Goal::Drinkup).map(|p| (p.lot, p.hour));
        assert!(at(&s, b).is_some() && at(&s, a) == at(&s, b), "{:?} {:?}", at(&s, a), at(&s, b));
        // (and nobody is asked twice)
        s.clock.t += 6.0 * DAY;
        s.leaves.clear();
        for i in [a, b] {
            let (n, _) = writes(&mut s, i).expect("there is still a reason");
            let l = s.leaf(n).expect("written").clone();
            eprintln!("{}\n", l.page.text);
            assert!(l.why == Why::Complain && l.page.text.contains(&inn), "{}", l.page.text);
        }
        let _ = it;
    }

    /// Whoever has been let go is asked at the next hour whether there is something that they would write, and it hangs there within a day or two,
    /// without anybody having told them to. What the others write to one another they write as they would have.
    #[test]
    fn it_comes_to_the_board_by_itself() {
        let run = |tin: bool| {
            let mut s = world(5);
            let ((t, _), _, who, _) = let_go(&mut s, Class::Basic);
            s.p_mut(who).tags.clear();
            if !tin {
                // (as if it had never been written down, by anybody)
                s.p_mut(who).memory.retain(|m| m.act != Deed::Fired);
            }
            s.posted = 0;
            for _ in 0..30 {
                s.clock.t += 0.75 * HOUR;
                s.minded.push_back(who);
                s.postman();
            }
            let rest: Vec<String> = s.leaves.iter().filter(|l| !l.tin).map(|l| format!("{} {} {}", l.id, l.page.title, l.page.text)).collect();
            (s.leaves.iter().any(|l| l.tin && l.why == Why::Complain && l.page.by == who && l.spot == Spot::Board(t)), rest)
        };
        let ((yes, a), (no, b)) = (run(true), run(false));
        eprintln!("{} letters about other things", a.len());
        assert!(yes && !no);
        assert_eq!(a, b, "and nobody else has written a word more or less for it");
    }

    /// Every sort of sheet that somebody may write about one of them can be read, whoever writes it, and is about what is so.
    #[test]
    fn every_sheet_about_them_can_be_read() {
        let mut s = world(5);
        let it = one(&mut s, Class::Nandroid);
        let v = folk(&mut s, it, 60);
        let (owner, third) = (v[50], v[51]);
        s.give_android(it, owner);
        let now = s.clock.t;
        let name = s.p(it).given.clone();
        let mut kinds = std::collections::BTreeMap::new();
        for (k, i) in v[..40].iter().copied().enumerate() {
            heart(&mut s, i, 0.9);
            s.p_mut(i).tie_mut(it, now).known = 0.5;
            let (act, by, to) = [(Deed::Healed, it, i), (Deed::Unlimbed, third, it), (Deed::Hit, it, i), (Deed::Shot, it, third)][k % 4];
            happened(&mut s, i, act, by, to, 1.0);
            let Some((n, _)) = writes(&mut s, i) else { continue };
            let l = s.leaf(n).expect("written");
            assert!(whole(&l.page.text) && l.page.text.contains(&name) | l.page.text.contains("one of those who were made") | l.page.text.contains("One of those who were made") && l.page.by == i, "{}", l.page.text);
            assert!(l.page.must.iter().all(|m| l.page.text.contains(m)));
            if kinds.insert((l.why as u8, k % 4), ()).is_none() { eprintln!("--- {}\n{}\n", l.page.title, l.page.text) }
        }
        assert!(kinds.len() >= 4, "{kinds:?}");
        // it is gone, and there is a sheet for that too
        let i = v[45];
        let t = s.p_mut(i).tie_mut(it, now);
        (t.known, t.like) = (0.9, 0.8);
        let t = s.p_mut(it).tie_mut(i, now);
        (t.known, t.like) = (0.9, 0.8);
        s.die(it, "a blow to the head", 0);
        let (n, _) = writes(&mut s, i).expect("somebody ought to say so");
        let l = s.leaf(n).expect("written");
        eprintln!("--- {}\n{}\n", l.page.title, l.page.text);
        assert!(l.why == Why::Missing && l.page.title == name && whole(&l.page.text) && l.page.text.contains("a blow to the head"));
    }

    /// Enough letters, and somebody with an ear for them: it is ruled that nobody is to be let go for one. Then nobody is; and whoever has been
    /// has the place back. Somebody who is fonder of money than of people does not get round to it.
    #[test]
    fn there_is_a_rule_about_it_now() {
        let mut s = world(5);
        let ((t, l), owner, who, it) = let_go(&mut s, Class::Basic);
        let ti = t as usize;
        let v = folk(&mut s, it, 30);
        let v: Vec<Id> = v.into_iter().filter(|i| ![who, owner, s.head_of(ti)].contains(i)).collect();
        // (`folk` makes people forget; what happened to that one is put down again)
        let now = s.clock.t;
        s.p_mut(who).memory.retain(|m| m.act != Deed::Fired);
        s.p_mut(who).remember(Memory { when: now, act: Deed::Fired, by: owner, to: who, place: t, feel: -0.7, sure: 1.0, from: 0, note: String::new() });
        s.p_mut(who).note(now, "They have let me go.", 0.8, vec![owner, it]);
        let head = s.head_of(ti);
        let was = s.would_let_go(ti, owner);
        hang(&mut s, &v[..4], PLACES);
        assert!(was > 0.05 && s.would_let_go(ti, owner) < was, "with everybody reading it on the board one does not do it so soon again");
        let nights = |s: &mut Society, n: usize| (0..n).find(|_| { s.clock.t += DAY; s.leaves.iter_mut().for_each(|l| l.until = s.clock.t + DAY); s.hears_them_out(ti); s.towns[ti].ruling.is_some() });
        // somebody who does not care for it, and has a till of their own
        s.p_mut(head).pheno();
        let ph = |s: &mut Society, agree: f32| Arc::make_mut(s.p_mut(head).pheno.as_mut().expect("a nature")).temper.agree = agree;
        ph(&mut s, 0.02);
        s.p_mut(head).tags = vec!["greedy".into()];
        assert!(nights(&mut s, 12).is_none());
        ph(&mut s, 0.98);
        s.p_mut(head).tags.clear();
        let n = nights(&mut s, 40).expect("sooner or later");
        let r = s.towns[ti].ruling.expect("a ruling");
        eprintln!("after {n} nights: {}", r.rule.text());
        assert!(r.rule == Rule::Places && r.by == head && s.would_let_go(ti, owner) == 0.0);
        assert!(s.on_board(t).any(|l| l.page.title == "BY ORDER") && s.towns[ti].news.last().is_some_and(|n| n.text.contains("nobody is to be let go")));
        assert!(s.what_is_said_of_them(ti).iter().any(|x| x.contains("It has been ruled")));
        // back at work, and it kept the hook free
        assert!(s.p(who).post.is_some_and(|w| (w.town, w.lot) == (t, l)) && s.p(who).role != Role::None && s.lots[&(t, l)].staff.contains(&who));
        assert!(dealings::with(&s, who, Some(it)).iter().any(|d| d.what == What::Beside || d.what == What::Replaced));
        // it comes down again, in the end
        s.clock.t += 41.0 * DAY;
        s.leaves.clear();
        s.hears_them_out(ti);
        assert!(s.towns[ti].ruling.is_none() && s.would_let_go(ti, owner) > 0.0);
        // and it is all there after a night in a file
        s.rules_on_them(ti, head, Rule::Care, &mut Rng::new(1));
        let j = serde_json::to_string(&s.towns[ti]).expect("json");
        assert!(serde_json::from_str::<super::super::society::TownState>(&j).expect("and back").ruling == s.towns[ti].ruling);
    }

    /// One that has raised its hand to somebody is seen to, and there is less of it afterwards.
    #[test]
    fn there_was_more_to_that_thought() {
        let mut s = world(5);
        let it = one(&mut s, Class::Labor);
        let v = folk(&mut s, it, 6);
        let ti = s.p(it).town as usize;
        s.p_mut(it).droid.as_deref_mut().expect("made").govern = 0.2;
        s.deed(Deed::Hit, it, v[0], ti as u16, None, String::new());
        let harm = s.stands_with_them(ti).harm;
        s.rules_on_them(ti, v[1], Rule::Tighten, &mut Rng::new(1));
        let q = s.p(it);
        assert!(harm == 1 && q.droid.as_ref().is_some_and(|d| d.govern > 0.9 && d.dread > 0.1) && q.journal.iter().any(|n| n.text.contains("where it stops")));
    }

    /// Where there are none of them there is nothing of this: not in the paper, not on a wall, not in the council.
    #[test]
    fn a_town_without_them_says_nothing() {
        let mut s = world(5);
        for i in 2..s.people.len() {
            if s.people[i].made() { let t = s.people[i].town as usize; s.people[i].died = Some(0.0); s.towns[t].folk.retain(|x| *x != i as Id) }
        }
        for ti in (0..s.towns.len()).filter(|ti| s.towns[*ti].folk.len() > 30).take(6) {
            assert!((0..40).all(|k| column(&s, ti as u16, "the Fox", &mut Rng::new(k)).is_empty() && chalked(&s, ti as u16, &mut Rng::new(k)).is_none()));
            assert!(s.what_is_said_of_them(ti).is_empty() && s.leans_to_the_works(ti) == 0.0 && s.stands_with_them(ti) == Standing::default());
            assert!(s.mortals(ti).take(60).all(|i| reason(&s, i).is_none()));
        }
    }

    /// The books say what is paid for one, and to whom; and what is on the walls depends on what has happened.
    #[test]
    fn it_is_in_the_books_and_on_the_walls() {
        let mut s = world(5);
        let ((t, l), owner, who, it) = let_go(&mut s, Class::Basic);
        // whoever has the papers has the shop as well, and pays nobody
        assert!(wage_of(&s, Some((t, l)), it).contains("nothing by the day"));
        let other = folk(&mut s, it, 9).into_iter().find(|i| *i != owner && *i != who).expect("somebody else");
        s.p_mut(it).droid.as_deref_mut().expect("made").owner = other;
        let x = wage_of(&s, Some((t, l)), it);
        assert!(x.contains(&format!("to {}", s.name(other))), "{x}");
        assert!(wage_of(&s, Some((t, l)), owner).ends_with(" a day"));
        // chalk
        let quiet = (0..200).filter(|k| chalked(&s, t, &mut Rng::new(*k)).is_some()).count();
        for _ in 0..5 { s.deed(Deed::Hit, it, other, t, None, String::new()); s.clock.t += 0.1 * DAY }
        let v: Vec<String> = (0..200).filter_map(|k| chalked(&s, t, &mut Rng::new(k))).collect();
        eprintln!("{quiet} of two hundred walls, and then {}: {:?}", v.len(), &v[..v.len().min(8)]);
        assert!(v.len() > quiet + 10 && v.iter().all(|l| !l.contains(['{', '}'])));
        assert!(v.iter().any(|l| l.contains(&s.p(who).given)), "whoever had that job is on a wall by name");
        // and the paper that lies on a table there is the paper
        let c = &s.land.history.places[t as usize];
        let at = [c.x as f32, 70.0, c.z as f32];
        let st = Stage::new(s, Arc::new(Store::default()));
        let q = |kind: u16, seed: u32| Prop { id: 5, kind, pos: at, yaw: 0.0, culture: 1, tier: 2, seed, fill: 1.0, owner: 0 };
        let news = st.compose(&q(p::NEWSPAPER, 1));
        eprintln!("{}", news.text);
        assert!(news.text.contains("LET GO") && whole(&news.text));
        assert!((0..60).any(|k| CHALK.iter().flat_map(|l| l.iter()).any(|l| !l.contains('{') && st.compose(&q(p::SCRAWL, k)).text == *l)));
    }

    /// So many days of three towns, to be read: people are let go, and write, and now and then somebody listens; and all the books agree with one
    /// another. (`DAYS=40`)
    #[test]
    #[ignore = "takes minutes: to be looked at"]
    fn weeks_of_it() {
        let mut s = corner();
        let to = s.clock.t + std::env::var("DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(20.0) * DAY;
        s.advance(to);
        let all: Vec<&super::super::post::Leaf> = s.leaves.iter().filter(|l| l.sum > NG as f32 && l.why == Why::Complain).collect();
        let fired: usize = s.towns.iter().map(|t| t.news.iter().filter(|n| n.act == Deed::Fired).count()).sum();
        let ruled = s.notable.iter().filter(|n| n.text.contains("It has been ruled")).count();
        eprintln!("{fired} let go; {} letters hang there now; {ruled} rulings", all.len());
        for l in all.iter().take(3) { eprintln!("---\n{}\n", l.page.text) }
        super::super::made::tests::in_order(&s);
        for ti in 0..s.towns.len() {
            if s.towns[ti].folk.len() > 30 {
                let st = s.stands_with_them(ti);
                eprintln!("{}: {st:?}", s.land.history.places[ti].name);
                assert!(st.asked == 0 || st.warm + st.cool <= st.asked);
            }
        }
    }
}
