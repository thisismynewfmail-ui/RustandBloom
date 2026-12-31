//! What those who were made put on paper.
//!
//! They were taught to write so that they could take things down for other people, and nobody has ever told them that it was not
//! for them. Whoever has a hand can write, and somebody has who was promised something and has waited for it long enough; whose arm
//! was given to somebody else, and who would only like to know whether it is being useful; who has gone out, for the first time, and
//! does not want anybody to find the kitchen empty and no word. The sheets go where everybody's go (`post`): into the post, on a
//! door, on the board.
//!
//! And whoever has had one, and has it no longer, puts that up there too (`Society::missed`).

use super::clockwork::{notable, Case};
use super::cogs::Lines;
use super::pen::{clock_time, Desk, Matter, Page, Paper, Why};
use super::person::{Id, *};
use super::post::Spot;
use super::society::Society;
use crate::droid::{Berth, Change, Class, Seat};
use crate::rng::{hash, Rng};
use crate::time::{DAY, HOUR};

/// A reason to write: how good a one, what sort of letter that makes, what is in it, where it goes, and what it is about.
type Reason = (f32, Why, Matter, Spot, Option<Memory>);

/// What it is that one of them would sooner write than say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pen {
    /// it has been promised something
    Owed,
    /// a part of it has gone to somebody else
    Lost,
    /// it has gone out
    Gone,
    Thanks,
    /// a part of it is giving out, and somebody else would have to pay for that
    Worn,
    /// something has been seen
    Seen,
    /// there is no reason
    Chat,
    /// it is with the watch, and somebody ought to come for it
    Cell,
    /// the place is shut, and it has been told to put up a card that says so
    Shut,
}

/// In the same order as `Class`: a basic humanoid, a fembot, a nandroid, a labour robot, a service machine. The words in braces
/// are those of `life/cogs.rs`, and `{news}` is something that happened.
fn lines(k: Pen) -> [Lines; 5] {
    match k {
        Pen::Owed => [
            &["You said that {vow}. I have it down. It has not been done. This is not a complaint. This is a copy.", "Item: {vowed}. Status: said. I look at it in the mornings. I am writing in case it was the other person who forgot."],
            &["Somebody said that {vow}, and I've gone about telling people that it was you. I do hope that I shan't have to think of somebody else to tell them.", "I've been put off by professionals. I know what it looks like. It doesn't look like you. That's all. It's about {vowed}."],
            &["I don't like to write. It's only about {vowed}. I expect that you've been busy. I expect that there's been a great deal to do. I've kept myself tidy, in case it was today.", "Please don't think that I'm asking again. I'm not. I only thought that a letter might be easier to come across than I am. It was about {vowed}."],
            &["You said. {vowed}. Still here.", "Not angry. You said that {vow}. I put it with the things people say. I'd like to take it out again."],
            &["About {vowed}. I've gone past your door four times. I didn't knock. I did the step.", "You said that {vow}! I've been so good about it. I've hardly told anybody."],
        ],
        Pen::Lost => [
            &["MISSING: one {part}. {model}. It was reallocated {since} ago. If you have it: it pulls a little to one side when it is wet. Nobody will have told you that. I am telling you.", "NOT STOLEN. NOT LOST. GIVEN TO SOMEBODY ELSE: one {part}, {model}. No action required. I wanted it written down somewhere that it was mine."],
            &["To whoever has got my {part}. It was never as steady as they'll have told you. It likes to be admired. Be good to it. You may write.", "Would the owner of a {part} that catches the light rather well kindly look after it. It used to belong to somebody. It's the only part of me that ever got a round of applause."],
            &["GONE, {since} ago: a {part}, with a small chip in it that was entirely my own fault. If you have it, it is quite all right. I should only like to know whether it is being useful.", "If somebody has been given my {part}, would they be so kind as to keep it warm in the winter? It never complained, so you mightn't know. It's nothing. It's only that I used to do it at about this time."],
            &["MY {part}. Who has it. Keep it oiled.", "One {part}. Yellow paint or no yellow paint. If it still lifts, say so."],
            &["FOUND: nearly everything. LOST: one {part}, about so big. It knows the way home. If you see it, don't chase it.", "Has anybody got my {part}? I don't want it back if you're using it. I'd only like to see where it goes."],
        ],
        Pen::Gone => [
            &["I have gone out. There is no entry for this. The lamp oil is in the second cupboard.", "Location: elsewhere. Reason: asked. I have left the figures for the week on the table. They are correct."],
            &["Don't wait up. I've always wanted to write that.", "I was asked, and I said yes, and it wasn't a line. I've hung up the good dress. Somebody else will want it."],
            &["I've gone out for a little. There is soup. The small blue cup isn't broken, it's behind the clock. I'm sorry. I'll say so properly when I come back. I do mean to come back.", "Somebody asked me to come, and I said yes before I'd thought, and then I thought, and it was still yes. The stairs are done. The left stove wants a kick. I've written out everybody's birthdays."],
            &["Gone out. Door's mended.", "Went. Not far. Wanted to see how far far is."],
            &["Gone to look at another street. I did yours first.", "Back soon! Or late! I've never been either!"],
        ],
        Pen::Thanks => [
            &["You did something for which I could find no instruction. I have looked. Thank you. That is the whole of the letter.", "This is to confirm receipt of a kindness. There is no form for it. I have ruled one."],
            &["I say thank you forty times a day. I've had to find another way of writing it, so that you'd know that this one was mine.", "I practised this in the mirror and it came out charming. So I've written it instead. Thank you. I mean it, and it isn't charming at all."],
            &["I've started this five times. Thank you. There. I only wanted to say it somewhere where nobody need be embarrassed. I keep thinking of it on the stairs.", "You'll have forgotten by now. I haven't. I go over it of an evening, like a good spoon. Thank you ever so much."],
            &["Thanks. Meant it.", "That was good of you. I don't write. I wrote this."],
            &["Thank you for the other day. I've left something outside your door. It's clean. I cleaned it.", "Nobody's stopped for me before. You did! I've gone past the place twice since."],
        ],
        Pen::Worn => [
            &["The {part} is failing. This has been reported. This is the report. There will be another.", "Condition of the {part}: not good. Condition of the rest: adjusting to it. No action is an action."],
            &["I've been standing with my good side to the door. I'm running out of doors. If there were ever a spare hour, and somebody with a small screwdriver.", "It's the {part}. They haven't noticed yet, out in front. I'd like it seen to before they do. You know what they do when they notice."],
            &["If it's convenient, and only if it is. It's the {part}. It's quite all right, only it isn't. I'm telling you because of the good cups.", "I don't like to bring it up at dinner. It's the {part}. I can manage. I've been managing. I thought that you'd sooner know before than after."],
            &["{part}. Going. Mend it or don't. Say which.", "Load's the same. {part} isn't."],
            &["There's a noise. It isn't the road. It's me. It's the {part}.", "I'm slower than I was. It isn't laziness. It's the {part}. I start earlier, so that you shouldn't see."],
        ],
        Pen::Seen => [
            &["I was there. {news}. I am not asked what I see. I am putting it where it can be read.", "Entered here because there is nobody at the desk: {news}."],
            &["I don't gossip. I'm asked to, and I don't. But somebody ought to know. {news}.", "They talk in front of me as if I were a lamp. So does whatever it was. {news}."],
            &["Please forgive the liberty. I thought that somebody ought to put it up, and there wasn't anybody else about. {news}. Do please see that the children are in.", "I haven't told the little ones. {news}. I've been leaving the lamp on. Perhaps everybody might."],
            &["Saw it. {news}. Shut your doors.", "{news}. Was standing there. Nobody asks."],
            &["I go round at night, so I see things. {news}. I've swept it up. I thought that you'd want to know what I swept.", "It isn't dirt. I know dirt. {news}."],
        ],
        Pen::Chat => [
            &["There is no reason for this letter. I have checked. I wanted to see whether I would send it.", "All is well here. I have now written that eleven times, on eleven sheets, and this is the one that looked most like it."],
            &["I'm told that one ends with a question, so that they have to write back. How are you? There. Now you have to.", "Nobody has asked me to write this. You can't think how I've been enjoying it."],
            &["It's nothing in particular. It rained, and I did the grate, and I thought of you, and I thought, well, there's paper.", "I'm quite well. Everybody's quite well. I only wanted to write something that wasn't a list."],
            &["Hello. Still here. You?", "Moved some things. Thought of you. That's all."],
            &["I went by where you used to be. It's very clean. I thought that you'd like to know that somebody's keeping it up.", "I found something, and I hadn't anybody to show it to. So this is about that."],
        ],
        Pen::Cell => [
            &["This is to inform you of my location. It is a cell. {news}. I have counted the bricks. The figure is available.", "I am with the watch. {news}. I shall be late in the morning. This has not occurred before, and there is no box for it."],
            &["You'll laugh. I'm in a cell. {news}. I've been as charming as I know how, and they've gone on writing. Do come.", "They have taken my shoes, so that I shan't. I don't know what. {news}. Would you come? You needn't say that you know me. You need only pay."],
            &["I am so very sorry to trouble you. I'm quite all right. I'm with the watch. {news}. There's a pan on the stove. I shall understand perfectly if it isn't convenient.", "Please don't be worried. {news}. They've been very civil. I've tidied the cell, and now I don't know what to do. I'm so sorry."],
            &["In the cell. {news}. Come or don't. Say which.", "{news}. They want money. Haven't any."],
            &["I'm in a very small room! It's clean now. {news}. Who's doing the step?", "There's one window, and I can't reach it to do it. {news}. When are you coming?"],
        ],
        // (the reason is the house's. It has only been asked to write it down)
        Pen::Shut => [
            &["This shop is shut until {hour}. I was given a reason to put here. \"{news}.\" I am inside. I have not been told to open.", "SHUT. Reason, as told to me: \"{news}.\" It opens at {hour}. That part I have checked."],
            &["Shut till {hour}, darlings. I'm to say: \"{news}.\" There, I've said it. Do come back. I shall be exactly where you left me.", "We're shut. \"{news}.\" I didn't think of that, I only wrote it down. Come at {hour}, and I'll be pleased to see you. I always am."],
            &["I'm so sorry, we're shut until {hour}. I was asked to put: \"{news}.\" I'm in here, if anybody would only like to say good morning through the door.", "Shut, I'm afraid. \"{news}.\" That's what I was told, and I'm sure that it's so. Do come at {hour}. Mind the step, I've only just done it."],
            &["Shut. \"{news}.\" That's what they said. Open at {hour}.", "Shut till {hour}. \"{news}.\" Don't try the door. It's a good door. I hung it."],
            &["Shut! Until {hour}! I was told to write: \"{news}.\" I've done the glass as well.", "There's nobody in but me, and I can't reach the bolt. \"{news}.\" Come at {hour}!"],
        ],
    }
}
/// What stands under it.
fn signed(c: Class) -> &'static str {
    match c {
        Class::Basic => "{me}. ({model}, one of several.)",
        Class::Fembot => "Ever so sincerely, and I checked,\n{me}",
        Class::Nandroid => "Yours, if that's the word,\n{me}",
        Class::Labor => "{me}",
        Class::Misc => "{me}\n(I do your street.)",
    }
}

fn written(m: &Case, k: Pen, news: &str, r: &mut Rng) -> String {
    timed(m, k, news, 0.0, r)
}
/// The same, with an hour of the day in it.
fn timed(m: &Case, k: Pen, news: &str, hour: f32, r: &mut Rng) -> String {
    let l = r.pick(lines(k)[m.class as usize]).replace("{hour}", &clock_time(hour));
    // (what happened is a sentence without its stop, and stands where one begins)
    m.written(&l.replace("{news}", super::talk::cap(news).trim_end_matches('.')), r)
}

/// What one of them has on its mind and would sooner write than say, and how much. Nobody writes who has nothing to write with.
pub(super) fn reason(s: &Society, id: Id) -> Option<Reason> {
    let now = s.clock.t;
    let q = s.p(id);
    let d = q.droid.as_deref()?;
    if !d.on || d.boot > 0.0 || d.berth != Berth::Free || d.able().hands == 0 {
        return None;
    }
    let mut r = Rng::new(hash(s.seed, &[id as i64, s.clock.day(), 0x9E7]));
    let ph = q.nature();
    let t = &ph.temper;
    let town = q.town;
    let post = |to: Id| Spot::Sent(now + 5.0 * HOUR + if s.p(to).town == town { 0.0 } else { DAY });
    let ok = |i: Id| i > 0 && i != id && s.p(i).alive() && s.p(i).role != Role::Stock && (i != PLAYER || q.tie(PLAYER).is_some());
    let mut v: Vec<Reason> = vec![];
    // ---- it is with the watch, and whoever has the papers may not know that (`custody`). There is a table in there, and they lend one a pencil
    if let Some(c) = s.with_the_watch(id).filter(|c| !c.told) {
        let boss = s.holder(id);
        if ok(boss) && boss != PLAYER {
            let m = Case::new(s, id, boss, None)?;
            let did = s.tell_as(&Memory { when: c.since, act: c.act, by: id, to: c.to, place: c.lot.0, feel: -0.4, sure: 1.0, from: 0, note: String::new() }, id);
            let news = format!("{}. They want {:.0} coins for it", did.trim_end_matches('.'), c.due);
            v.push((2.0, Why::Chat, Matter { to: boss, what: written(&m, Pen::Cell, &news, &mut r), ..Default::default() }, post(boss), None));
        }
    }
    // ---- it was promised something, and half of the time has gone by
    if let Some(w) = q.gist().and_then(|g| g.vows.iter().find(|w| ok(w.by) && now - w.when > 0.4 * (w.till - w.when))) {
        let m = Case::new(s, id, w.by, None)?;
        v.push((0.55 + 0.3 * t.neuro, Why::Chat, Matter { to: w.by, what: written(&m, Pen::Owed, "", &mut r), ..Default::default() }, post(w.by), None));
    }
    // ---- a part of it is on somebody else, or in a drawer
    let gone = d.past.iter().rev().find(|p| matches!(p.what, Change::Lost) && p.seat.is_some() && p.limb.is_some_and(|l| l.first == id) && p.by != id && now - p.when < 60.0 * DAY);
    if let Some(p) = gone.filter(|p| p.seat.is_none_or(|s| d.limb(s).is_none_or(|l| l.first != id))) {
        if !s.leaves.iter().any(|l| l.page.by == id && l.why == Why::Missing) {
            let m = Case::new(s, id, 0, p.seat)?;
            v.push((0.30 + 0.35 * t.neuro, Why::Missing, Matter { what: written(&m, Pen::Lost, "", &mut r), ..Default::default() }, Spot::Board(town), None));
        }
    }
    // ---- somebody has been good to it
    if let Some(m) = q.memory.iter().filter(|m| m.to == id && ok(m.by) && now - m.when < 4.0 * DAY && matches!(m.act, Deed::Saved | Deed::Healed | Deed::Gift | Deed::Kind) && m.feel > 0.25).max_by(|a, b| a.feel.total_cmp(&b.feel)) {
        let c = Case::new(s, id, m.by, None)?;
        v.push((0.35 + 0.25 * t.agree, Why::Thanks, Matter { to: m.by, what: written(&c, Pen::Thanks, "", &mut r), ..Default::default() }, post(m.by), None));
    }
    // ---- it has seen something, from wherever it stands of a night
    if let Some(m) = q.memory.iter().filter(|m| m.sure > 0.6 && m.from == 0 && now - m.when < 4.0 * DAY && matches!(m.act, Deed::Machine | Deed::Snatched | Deed::Unmasked | Deed::Vanished | Deed::Killed)).max_by(|a, b| a.when.total_cmp(&b.when)) {
        let c = Case::new(s, id, 0, None)?;
        v.push((0.40 + 0.2 * t.consc, Why::Warn, Matter { what: written(&c, Pen::Seen, &s.tell_as(m, id), &mut r), ..Default::default() }, Spot::Board(town), Some(m.clone())));
    }
    // ---- a part of it is giving out, and it is somebody else's money
    if ok(d.owner) && d.owner != PLAYER {
        let worst = Seat::ALL[1..].iter().filter_map(|x| Some((*x, d.limb(*x)?.sound()))).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((at, x)) = worst.filter(|w| w.1 < 0.42) {
            let m = Case::new(s, id, d.owner, Some(at))?;
            v.push((0.20 + 0.4 * (0.42 - x) + 0.1 * t.consc, Why::Chat, Matter { to: d.owner, what: written(&m, Pen::Worn, "", &mut r), ..Default::default() }, post(d.owner), None));
        }
    }
    // ---- and there is paper
    if let Some(x) = q.ties.iter().filter(|x| ok(x.who) && x.like > 0.3 && s.p(x.who).home.map(|h| (h.town, h.lot)) != q.home.map(|h| (h.town, h.lot))).max_by(|a, b| a.like.total_cmp(&b.like)) {
        let m = Case::new(s, id, x.who, None)?;
        v.push((0.12 + 0.12 * t.bond, Why::Chat, Matter { to: x.who, what: written(&m, Pen::Chat, "", &mut r), ..Default::default() }, post(x.who), None));
    }
    let k = (0..v.len()).max_by(|a, b| v[*a].0.total_cmp(&v[*b].0))?;
    Some(v.swap_remove(k))
}

/// The sheet itself. Whatever it is about has been found out already (`Matter::what`); if it is about nothing, that is said.
pub(super) fn letter(d: &mut Desk, by: Id, why: Why, m: &Matter) -> Page {
    let s = d.s;
    let Some(c) = Case::new(s, by, m.to, None) else { return Page::default() };
    let q = s.p(by);
    if why == Why::Shut {
        // (a card on a door has no date, and is to nobody)
        let text = timed(&c, Pen::Shut, if m.what.is_empty() { "Stock-taking" } else { m.what.as_str() }, m.hour, &mut d.r);
        let text = format!("{text}\n\n{}", c.written(signed(c.class), &mut d.r));
        return Page { paper: Paper::Note, title: "On the door".into(), text, by, hand: q.name(), when: s.clock.t, ..Default::default() };
    }
    let body = if !m.what.is_empty() { m.what.clone() } else {
        let k = match why { Why::Thanks => Pen::Thanks, Why::Farewell => Pen::Gone, Why::Missing => Pen::Lost, Why::Warn => Pen::Seen, _ => Pen::Chat };
        written(&c, k, if m.news.is_empty() { "It was very quiet, and then it was not" } else { &m.news }, &mut d.r)
    };
    let here = &s.land.history.places[q.town as usize].name;
    let to = if m.to > 0 { s.p(m.to).given.clone() } else { String::new() };
    let open = matches!(why, Why::Missing | Why::Warn);
    let mut v = vec![];
    if !open {
        v.push(format!("{here}, a {}", crate::time::DAYS[s.clock.weekday()]));
        if why != Why::Farewell && !to.is_empty() {
            v.push(match c.class { Class::Basic => format!("To: {to}"), Class::Labor => format!("{to}."), Class::Fembot => format!("{to}, darling,"), _ => format!("Dear {to},") });
        }
    }
    v.push(body);
    v.push(c.written(signed(c.class), &mut d.r));
    let title = match why { Why::Missing => "Lost".into(), Why::Warn => "Seen".into(), Why::Farewell => "Left on the door".into(), _ => format!("{} to {to}", q.given) };
    Page { paper: match why { Why::Missing => Paper::Poster, Why::Warn | Why::Farewell => Paper::Note, _ => Paper::Letter }, title, text: v.join("\n\n"), by, hand: q.name(), when: s.clock.t, ..Default::default() }
}

impl Society {
    /// It has gone out, and somebody will come down in the morning.
    pub(super) fn leave_word_of_going(&mut self, id: Id, boss: Id) {
        if self.leaves.iter().any(|l| l.page.by == id && l.why == Why::Farewell && self.clock.t - l.page.when < 5.0 * DAY) {
            return;
        }
        let Some(h) = self.p(boss).home else { return };
        let seed = hash(self.seed, &[id as i64, self.clock.t as i64, 0x90E]);
        let page = letter(&mut Desk::of(self, id, seed), id, Why::Farewell, &Matter { to: boss, ..Default::default() });
        self.leave(Why::Farewell, boss, page, Spot::Door(h.town, h.lot), 10.0);
        // (it is not nothing, to have written that)
        self.p_mut(id).mood.add("fear", 0.12);
    }
    /// How somebody would describe it who wanted it back, on a sheet of paper with a nail through it.
    pub fn wanted_words(&self, id: Id) -> String {
        let q = self.p(id);
        let Some(d) = &q.droid else { return String::new() };
        let [_, him, ..] = q.spoken_of();
        let mark = Seat::ALL[1..].iter().find(|s| d.limb(**s).is_some_and(|l| l.first != id && !l.same_make(&d.head))).map(|s| format!(" You will know {him} by the {}.", s.name())).unwrap_or_default();
        let _ = notable(d, id);
        format!("GONE FROM HOME: {}. {}. Answers to {}.{mark} {} Reward, and no questions. If you find {him} switched off, please leave {him} so until we come.", d.model().name, super::talk::cap(&d.describe()), q.given, match d.class() {
            Class::Nandroid => "Will apologise.",
            Class::Fembot => "Will say that there has been a misunderstanding.",
            Class::Labor => "Does not say much. Do not stand behind.",
            Class::Basic => "Will ask you for instructions. Do not give any.",
            Class::Misc => "Will be cleaning something.",
        })
    }
    /// Whoever had one, and does not find it where it was. It is written up, where everybody goes by. Every midnight, for whoever has
    /// been led off (`coax::Come::Along`), and for a head that has gone off in the traveller's bag.
    pub(super) fn missed(&mut self, id: Id) {
        let q = self.p(id);
        let with = match q.follows { 0 => q.droid.as_ref().and_then(|d| d.berth.bearer()).filter(|w| *w == PLAYER).unwrap_or(0), w => w };
        let Some(d) = q.droid.as_ref().filter(|d| q.alive() && d.owned() && with != 0 && d.owner != with && !self.has_the_say(with, id)) else { return };
        let boss = if d.owner != 0 { d.owner } else { d.firm.and_then(|l| self.lots.get(&l)).map_or(0, |f| f.owner) };
        if boss <= PLAYER || !self.p(boss).alive() || self.p(boss).made() {
            return;
        }
        let (town, now, given) = (self.p(boss).town, self.clock.t, q.given.clone());
        let words = self.wanted_words(id);
        // (once is enough, and as long as the sheet hangs there. Whoever has seen who it was, or has been told, puts that on it)
        let known = self.p(boss).memory.iter().rev().find(|m| m.act == Deed::Stole && now - m.when < 9.0 * DAY && m.note.contains(&given)).map(|m| m.by);
        if known == Some(0) || self.notices.iter().any(|n| n.task == super::board::Task::Return { who: id }) {
            return;
        }
        let words = match known { Some(w) => format!("{words} Last seen with {}.", self.name(w)), None => words };
        if known.is_none() {
            let like = self.p(boss).tie(id).map_or(0.0, |t| t.like);
            self.p_mut(boss).remember(Memory { when: now, act: Deed::Stole, by: 0, to: boss, place: town, feel: -0.35 - 0.3 * like.max(0.0), sure: 1.0, from: 0, note: format!("{given} is gone, and the door was not forced") });
        }
        let pay = (self.p(id).droid.as_ref().map_or(20.0, |d| d.worth()) * 0.08).clamp(4.0, 60.0).min(self.p(boss).coins * 0.5).round();
        if pay >= 1.0 {
            let _ = self.ask_for(boss, town, super::board::Task::Return { who: id }, pay, words, super::board::How::Board, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::clockwork::Vowed;
    use super::super::made::tests::one;
    use super::super::society::tests::world;
    use super::*;

    /// Whatever they write can be read, and is about what is so.
    #[test]
    fn every_sheet_can_be_read() {
        let mut s = world(5);
        let mut r = Rng::new(3);
        for c in Class::ALL {
            let id = one(&mut s, c);
            let now = s.clock.t;
            let arm = if c == Class::Misc { Seat::Torso } else { Seat::ArmL };
            if let Some(mut l) = s.p_mut(id).droid.as_deref_mut().expect("made").take(arm) {
                l.limb.first = id;
                s.p_mut(id).droid.as_deref_mut().expect("made").remember(crate::droid::Past { when: now - 9.0 * DAY, what: Change::Lost, seat: Some(arm), limb: Some(l.limb), by: 30 });
            }
            s.vow(id, PLAYER, Vowed::Mend);
            for k in [Pen::Owed, Pen::Lost, Pen::Gone, Pen::Thanks, Pen::Worn, Pen::Seen, Pen::Chat, Pen::Cell] {
                let m = Case::new(&s, id, PLAYER, Some(arm)).expect("one of them");
                for _ in 0..6 {
                    let t = written(&m, k, "Something went over the roofs", &mut r);
                    assert!(!t.contains(['{', '}']) && t.ends_with(['.', '!', '?']) && !t.contains("  "), "{c:?} {k:?}: {t}");
                }
            }
            for why in [Why::Chat, Why::Thanks, Why::Farewell, Why::Missing, Why::Warn] {
                let g = letter(&mut Desk::of(&s, id, 9), id, why, &Matter { to: if why == Why::Missing { 0 } else { PLAYER }, news: "the lamps went out all at once".into(), ..Default::default() });
                assert!(g.by == id && !g.text.contains(['{', '}']) && g.text.contains(&s.p(id).given) && g.text.len() < 700, "{}", g.text);
                if c == Class::Nandroid { eprintln!("--- {}\n{}\n", g.title, g.text) }
            }
            // (and a card on a door says what the house has told it to say, and is not a letter about its mother)
            for k in 0..6 {
                let g = letter(&mut Desk::of(&s, id, 40 + k), id, Why::Shut, &Matter { hour: 16.0, what: "My mother is ill".into(), ..Default::default() });
                assert!(g.paper == Paper::Note && g.text.contains("\"My mother is ill.\"") && g.text.contains("four") && !g.text.contains(['{', '}']), "{}", g.text);
                if k == 0 { eprintln!("--- {}\n{}\n", g.title, g.text) }
            }
        }
    }

    /// It writes when there is a reason, the best of them first, and not without a hand to do it with.
    #[test]
    fn nobody_writes_without_a_reason_or_a_hand() {
        let mut s = world(5);
        let id = one(&mut s, Class::Nandroid);
        let now = s.clock.t;
        s.p_mut(id).tie_mut(PLAYER, now).known = 0.4;
        s.people[PLAYER as usize].died = None;
        s.p_mut(id).memory.clear();
        s.vow(id, PLAYER, Vowed::Mend);
        s.clock.t = now + 3.0 * DAY;
        let (w, why, m, spot, _) = reason(&s, id).expect("it has waited for three days");
        assert!(w > 0.5 && why == Why::Chat && m.to == PLAYER && matches!(spot, Spot::Sent(_)));
        let n = s.take_up_pen(id, why, m, spot, None);
        let l = s.leaf(n).expect("written");
        eprintln!("{}", l.page.text);
        assert!(l.page.text.contains("mended") && l.page.by == id);
        // the next one is not before it has had time to be read
        let d = s.p_mut(id).droid.as_deref_mut().expect("made");
        (d.take(Seat::ArmL), d.take(Seat::ArmR));
        assert!(reason(&s, id).is_none());
        // gone out: once, and on the door of whoever has the papers
        let c = s.clock;
        let id = one(&mut s, Class::Nandroid);
        let o = (20..9000).find(|i| { let p = s.p(*i); p.alive() && !p.made() && p.adult(&c) && p.home.is_some() }).expect("somebody");
        s.give_android(id, o);
        let n = s.leaves.len();
        s.leave_word_of_going(id, o);
        s.leave_word_of_going(id, o);
        assert!(s.leaves.len() == n + 1 && matches!(s.leaves.last().expect("one").spot, Spot::Door(..)));
    }
}
