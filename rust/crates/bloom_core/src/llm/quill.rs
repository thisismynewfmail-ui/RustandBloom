//! Whatever is written, said in somebody's own words.
//!
//! The pen (`life/pen.rs`) has always written something already, by grammar, and it is right: who, to whom, when, how much,
//! which way. That is the draft. When there is a model to ask, the draft goes to it with whoever is supposed to have written it,
//! and comes back in their voice. It has to come back with everything in it that matters (`Page::must`), of a length one can
//! read, and not like anything that has been read before (`judge`); or else the draft stands. It is asked for before anybody
//! needs it: what lies and hangs near the player, nearest first, while nobody else wants anything (`look_ahead`). What has once been
//! read is never changed again, and what one can see on a wall is what one reads there (`as_it_hangs`).

use super::brain::*;
use super::wire::{Reply, Turn, Who};
use crate::civ::style::PEOPLES;
use crate::life::hands::Then;
use crate::life::pen::{Page, Paper};
use crate::life::person::PLAYER;
use crate::life::post::{Spot, LEAF};
use crate::life::stage::Stage;
use crate::world::props::Prop;
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Which copy it is: the number it was made with, and what kind of thing it is.
pub type Key = (u32, u16);

/// Everything that has been read, or that hangs where one can see it: so that it says the same thing twice.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Library {
    /// what was kept before there was anything but a title and a text
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<(Key, String, String)>,
    #[serde(default)]
    pub kept: Vec<(Key, Page)>,
    /// which of them the player has read: those stay as they are
    #[serde(default)]
    pub read: rustc_hash::FxHashSet<Key>,
}
/// So many are kept. What was never read goes first.
const KEPT: usize = 1500;

impl Library {
    /// Written by an older world: brought up to date.
    pub fn grown(mut self) -> Library {
        for (k, title, text) in std::mem::take(&mut self.pages) {
            let paper = Paper::of(k.1).unwrap_or_default();
            self.read.insert(k);
            self.kept.push((k, Page { paper, title, text, told: true, ..Default::default() }));
        }
        self
    }
    pub fn get(&self, k: Key) -> Option<&Page> {
        self.kept.iter().rev().find(|x| x.0 == k).map(|x| &x.1)
    }
    pub fn keep(&mut self, k: Key, g: Page) {
        if let Some(x) = self.kept.iter_mut().find(|x| x.0 == k) {
            x.1 = g;
            return;
        }
        self.kept.push((k, g));
        if self.kept.len() > KEPT {
            let i = self.kept.iter().position(|x| !self.read.contains(&x.0)).unwrap_or(0);
            let (k, _) = self.kept.remove(i);
            self.read.remove(&k);
        }
    }
    /// Has anybody read these words before, on something else?
    pub fn known(&self, k: Key, text: &str) -> bool {
        self.kept.iter().any(|x| x.0 != k && x.1.text == text)
    }
}

/// Words that do not go on a wall that children walk past, nor into anything they may pick up. (In the other half of the alphabet,
/// so that nobody trips over them here; a star is for whatever begins like that.)
const UNFIT: &str = "shpx* fuvg* phag* pbpxfhpx* cbea* cravf* intvan* qvyqb* juber* fyhg* frk frkl frkhny frkhnyyl ahqr ahqrf ahqvgl anxrq oebgury* encr encrq encrf encvat encvfg encvfgf rebgvp* betl betvrf obbo obbof gvgf phz wvmm nany nahf ovgpu* avttre* avttn* snttbg* xvxr xvxrf fcvp fcvpf genaal genaavrf ergneq ergneqf ergneqrq cnxv cnxvf tbbx tbbxf anmv* uvgyre* urvy fjnfgvxn*";

/// Could it be read out to a child?
pub fn decent(t: &str) -> bool {
    let turned = |c: char| if c.is_ascii_lowercase() { ((c as u8 - b'a' + 13) % 26 + b'a') as char } else { c };
    !t.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| w.len() > 2).any(|w| {
        let w: String = w.chars().map(turned).collect();
        UNFIT.split(' ').any(|u| u.strip_suffix('*').map_or(w == u, |stem| w.starts_with(stem)))
    })
}

/// How long it may be, in words. Whoever had little to say need not say more.
fn length(g: &Page) -> (usize, usize) {
    let (least, most) = match g.paper {
        Paper::Scrawl => (1, 16),
        Paper::Stone => (3, 45),
        Paper::Board => (4, 45),
        Paper::Plaque => (10, 80),
        Paper::Note => (8, 60),
        Paper::Poster => (12, 90),
        Paper::Recipe => (40, 170),
        Paper::Letter => (40, 260),
        Paper::Diary | Paper::Ship => (70, 320),
        Paper::News => (90, 380),
        _ => (110, 480),
    };
    let has = g.text.split_whitespace().count();
    // (what is cut or scratched is short, unless there was more to be said)
    if g.paper.headed() { (least.min(has * 3 / 4).max(4), most) } else { (least.min(has * 3 / 4).max(1), most.max(has * 5 / 4)) }
}

/// What came back, looked over before anybody else sees it: or why it will not do.
pub fn judge(draft: &Page, r: &Reply, lib: &Library, k: Key) -> Result<Page, String> {
    let t = r.text.trim();
    if t.is_empty() {
        return Err("nothing came".into());
    }
    let t = t.trim_start_matches("```").trim_end_matches("```").trim();
    let (a, b) = t.split_once('\n').unwrap_or(("", t));
    // (what is cut in stone or scratched into a wall has no heading: and if one was given to it all the same, it goes)
    let bare = |x: &str| x.trim().trim_matches(['#', '*', '"', ':', ' ']).to_lowercase();
    let (a, b) = if draft.paper.headed() { (a, b) } else if draft.paper != Paper::Stone && bare(a) == bare(&draft.title) { ("", b) } else { ("", t) };
    let title: String = a.trim().trim_start_matches(['#', '*', ' ']).trim_start_matches("Title:").trim().trim_matches(['"', '*', '_', ' ', '#']).chars().take(90).collect();
    // *emphasis* and # headings are nobody's handwriting
    let mut text: String = b.trim().lines().map(|l| l.trim_end().trim_start_matches(['#', '>']).trim_start_matches("- ").to_string()).collect::<Vec<_>>().join("\n").replace("**", "").replace("__", "").replace('*', "");
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    let mut text = text.trim().to_string();
    if !draft.paper.headed() {
        text = text.trim_matches(['"', '“', '”']).trim().to_string();
    }
    if draft.paper == Paper::Scrawl {
        text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.chars().count() > (draft.text.chars().count() * 5 / 4).max(96) {
            return Err("it does not go on the wall".into());
        }
    }
    let words = |t: &str| t.split_whitespace().count();
    let (least, most) = length(draft);
    if r.cut || words(&text) > most * 3 / 2 {
        // as far as it goes, to the end of a sentence
        let mut end = 0;
        let mut n = 0;
        for (i, c) in text.char_indices() {
            if c.is_whitespace() { n += 1 }
            if n > most { break }
            if matches!(c, '.' | '!' | '?') { end = i + c.len_utf8() }
        }
        text.truncate(end);
    }
    let low = format!("{title}\n{text}").to_lowercase();
    if words(&text) < least {
        return Err("too little of it".into());
    }
    if ["as an ai", "language model", "i can't help", "i cannot help", "i'm sorry, but", "i am sorry, but i can", "[insert", "{name}", "[name]"].iter().any(|x| low.contains(x)) {
        return Err("it would not".into());
    }
    if !decent(&low) {
        return Err("not with children about".into());
    }
    if let Some(m) = draft.must.iter().find(|m| !m.trim().is_empty() && !low.contains(&m.trim().to_lowercase())) {
        return Err(format!("it left out {m}"));
    }
    let head = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).take(48).collect::<String>().to_lowercase();
    let mine = head(&text);
    if lib.kept.iter().any(|x| x.0 != k && x.1.told && (head(&x.1.text) == mine || !title.is_empty() && matches!(draft.paper, Paper::Book) && x.1.title.eq_ignore_ascii_case(&title))) {
        return Err("it has been written before".into());
    }
    Ok(Page { title: if title.chars().count() < 3 { draft.title.clone() } else { title }, text, told: true, ..draft.clone() })
}

impl Stage {
    /// Is it out of one of the cities that nobody has found? They have no years there, and have heard of nobody.
    fn from_within(&self, g: &Page) -> bool {
        let s = &self.soc;
        if g.by > PLAYER && (g.by as usize) < s.people.len() {
            return s.p(g.by).elder;
        }
        s.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).is_some_and(|t| s.land.history.places[t.place as usize].kept())
    }
    /// Whose hand it is, for whoever is to write in it.
    fn hand_of(&self, g: &Page) -> String {
        let s = &self.soc;
        let c = &s.clock;
        if g.by > PLAYER && (g.by as usize) < s.people.len() {
            let q = s.p(g.by);
            let h = &s.land.history;
            let people = if q.elder { "a city that nobody knows of" } else { PEOPLES[q.culture.min(8) as usize] };
            let own = h.lore.people(q.culture).filter(|_| !q.elder).map_or(String::new(), |x| x.brief());
            let f = q.mood.top();
            return format!("You are the hand of {}, {}, {} at {}, of {people}. {}. {}{own}", q.name(), super::clockwork::aged(s, g.by), q.role.title(), h.places[q.town as usize].name, crate::life::folk::traits(&q.tags), if f.1 > 0.2 { format!("They are full of {} today. ", f.0) } else { String::new() });
        }
        let town = s.land.town_at(self.you.pos.x as i32, self.you.pos.z as i32).map_or(0, |t| t.place);
        let c = s.land.history.places[town as usize].culture.min(8);
        // (the houses there are built in the way of one of the nine peoples, and that is all they have of them)
        let (people, own) = if self.from_within(g) { ("a city that nobody knows of", String::new()) } else { (PEOPLES[c as usize], s.land.history.lore.people(c).map_or(String::new(), |x| x.brief())) };
        let hand = match g.paper {
            _ if !g.hand.is_empty() => g.hand.as_str(),
            Paper::Stone => "the mason who cuts the stones in the graveyard, and is paid by the letter",
            Paper::Plaque => "a mason who cuts letters into walls for the council, for good",
            Paper::Scrawl => "somebody who writes on walls after dark, and would rather not be asked",
            Paper::Board => "the teacher, five minutes before the children come in",
            _ => "somebody who did not sign",
        };
        format!("You are the hand of {hand}, of {people}. {own}")
    }

    /// Have this said better, if there is anybody to ask and it has not been asked.
    pub fn have_told(&mut self, k: Key, g: &Page) -> bool {
        if !self.brain.up() || g.told || !g.paper.wordy() || self.brain.library.read.contains(&k) || !self.brain.asked.insert(k) {
            return false;
        }
        let (least, most) = length(g);
        let what = self.soc.leaves.iter().find(|l| LEAF + l.id == k.0).map_or(g.paper.kind(), |l| l.why.text());
        let before: Vec<String> = self.brain.library.kept.iter().rev().filter(|x| x.1.told && x.1.paper == g.paper).take(5).map(|x| x.1.text.chars().take(60).collect::<String>().replace('\n', " ")).collect();
        let world = if self.from_within(g) {
            "This is from a city of black stone in the wild, older than years, which its people keep swept for whoever built it. Nobody has ever gone out by the gate. They count no years there, and have never heard of machines or of any other people.".to_string()
        } else {
            format!("It is the year {}. Machines come at night and count people. Nobody knows where the nine peoples came from.", self.soc.clock.year())
        };
        let sys = format!(
            "You are the many hands that write what people read in a dark, strange, pastoral world. {world}\n\n{}\n\nWrite plainly and particularly, a little sideways, as a real person of that trade and age would: no purple, no lists of three, no moral at the end. Nothing explicit. Never mention games, players or models. No markdown.",
            self.hand_of(g)
        );
        let must = if g.must.is_empty() { String::new() } else { format!(" These have to stand in it exactly as they are: {}.", g.must.join("; ")) };
        let head = if g.paper.headed() { "First line: its title, and nothing else." } else { "Give only the words that stand there: no heading, no quotation marks, nothing about them." };
        let ask = format!(
            "Here is the bare sense of {what}. Write it again as they would really have put it, in {least} to {most} words. {head} Keep every name, number, date, place and direction that is in it, and claim nothing that goes against it.{must}{}\n\n{}\n{}",
            if before.is_empty() { String::new() } else { format!(" Do not begin like any of these, which have been used: \"{}\".", before.join("\"; \"")) },
            g.title,
            g.text
        );
        self.brain.send(Aim::Write { key: k }, g.by, vec![Turn::new(Who::System, sys), Turn::new(Who::User, ask)], vec![], 0, Instant::now());
        true
    }

    /// The answer to that.
    pub(super) fn put_in_words(&mut self, k: Key, r: &Reply) {
        if self.brain.library.read.contains(&k) {
            // they have read the other one by now, and it is not going to change under their eyes
            return;
        }
        let leaf = self.soc.leaves.iter().position(|l| LEAF + l.id == k.0);
        let Some(draft) = leaf.map(|i| self.soc.leaves[i].page.clone()).or_else(|| self.brain.library.get(k).cloned()) else { return };
        match judge(&draft, r, &self.brain.library, k) {
            Ok(g) => {
                if let Some(i) = leaf {
                    self.soc.leaves[i].page = g.clone();
                }
                // (it may be in one's bag by now, or open in one's hand, with the old words on it)
                let (was, is) = (draft.bound(), g.bound());
                for s in self.soc.p_mut(PLAYER).bag.slots.iter_mut().flatten().filter(|s| s.text.as_ref() == Some(&was)) {
                    s.text = Some(is.clone());
                }
                self.brain.library.keep(k, g);
            }
            Err(e) => {
                if let Some(l) = self.brain.log.front_mut() {
                    l.came = format!("Not used, {e}. {}", l.came);
                }
            }
        }
    }

    /// Is it still being written? Whoever has opened it will wait a few seconds for the better words, and no longer.
    pub fn page_due(&self, seed: u32, kind: u16) -> bool {
        !self.brain.library.read.contains(&(seed, kind)) && self.brain.writing((seed, kind))
    }
    /// What hangs on a wall has been read from across the street, as much of it as one can see from there. So whoever opens it, or takes
    /// it down, has those words, and not what somebody has thought of since; and it goes on saying so.
    fn as_it_hangs(&mut self, q: &Prop) {
        // (of an inscription one sees no more than how it is headed, and that stays what it is, whoever says the rest of it better: `judge`)
        let Some(u) = self.papers.get(&q.id).filter(|u| !u.label.is_empty() && !u.page.told && !u.page.paper.fleeting() && u.page.paper != Paper::Plaque) else { return };
        let (k, g) = ((q.seed, q.kind), u.page.clone());
        // (and better words that look the same from the street are welcome)
        if self.brain.library.get(k).is_some_and(|b| b.told && b.glance() == u.label) {
            return;
        }
        if self.soc.leaf_of(q.seed, q.kind).is_some() {
            if let Some(l) = self.soc.leaves.iter_mut().find(|l| LEAF + l.id == q.seed) {
                l.page = g.clone();
            }
        }
        self.brain.library.keep(k, g);
        self.brain.library.read.insert(k);
    }
    /// Somebody opens it. If better words are on their way and will not be long, it says so (`key`).
    pub fn open_page(&mut self, q: &Prop) -> Then {
        self.as_it_hangs(q);
        let g = self.written_on(q);
        let k = (q.seed, q.kind);
        if self.brain.pace < 7.0 {
            self.have_told(k, &g);
        }
        let due = self.page_due(q.seed, q.kind);
        if !due && !g.paper.fleeting() {
            self.brain.library.read.insert(k);
        }
        self.have_read(q.seed, &g);
        Then::OpenBook { title: g.title, text: g.text, paper: g.paper, key: due.then_some(k) }
    }
    /// The same for what is in one's own hand, and has its words on it.
    pub fn open_words(&mut self, kind: u16, title: &str, text: &str) -> Then {
        let leaf = self.soc.leaves.iter().find(|l| l.page.text == text).map(|l| (LEAF + l.id, l.page.clone()));
        let g = leaf.or_else(|| self.brain.library.kept.iter().find(|x| x.1.text == text).map(|x| (x.0 .0, x.1.clone())));
        let paper = g.as_ref().map(|g| g.1.paper).or(Paper::of(kind)).unwrap_or_default();
        if let Some((seed, g)) = g {
            // (whatever else somebody would have liked to write there comes too late)
            self.brain.library.read.insert((seed, kind));
            self.have_read(seed, &g);
        }
        Then::OpenBook { title: title.into(), text: text.into(), paper, key: None }
    }
    /// The words on something that has been opened, once they are settled. They are, from then on.
    pub fn page(&mut self, seed: u32, kind: u16, enough: bool) -> Option<Page> {
        let k = (seed, kind);
        if self.page_due(seed, kind) {
            // (nothing else goes on while somebody holds a sheet of paper, so it is looked for here)
            self.gather_answers();
        }
        if self.page_due(seed, kind) && !enough {
            return None;
        }
        self.brain.library.read.insert(k);
        self.soc.leaf_of(seed, kind).map(|l| l.page.clone()).or_else(|| self.brain.library.get(k).cloned())
    }

    /// What is written on something. It is what one could see of it from across the street, and what it was last time.
    pub fn written_on(&mut self, q: &Prop) -> Page {
        if let Some(l) = self.soc.leaf_of(q.seed, q.kind) {
            return l.page.clone();
        }
        let k = (q.seed, q.kind);
        let fleeting = Paper::of(q.kind).unwrap_or_default().fleeting();
        if let Some(g) = self.brain.library.get(k).filter(|_| !fleeting) {
            return g.clone();
        }
        if let Some(u) = self.papers.get(&q.id).filter(|_| !fleeting) {
            return u.page.clone();
        }
        let g = self.fresh(q);
        if !fleeting {
            self.brain.library.keep(k, g.clone());
        }
        g
    }
    /// Written for the first time, and not in the words of anything else that is about.
    pub fn fresh(&self, q: &Prop) -> Page {
        let k = (q.seed, q.kind);
        let mut g = self.compose(q);
        for n in 1..6u32 {
            if g.paper.fleeting() || !self.brain.library.known(k, &g.text) {
                break;
            }
            g = self.compose(&Prop { seed: q.seed ^ n.wrapping_mul(0x9E37_79B1), ..q.clone() });
        }
        g
    }

    /// While nobody else has anything to ask: whatever the player may be about to read.
    pub(super) fn look_ahead(&mut self) -> bool {
        let me = self.you.pos;
        // letters that are waiting for them, before anything
        let town = self.soc.land.town_at(me.x as i32, me.z as i32).map(|t| t.place);
        let due = self.soc.leaves.iter().filter(|l| !l.read && !l.page.told && l.page.paper.wordy()).filter(|l| match l.spot { Spot::Waiting(_) => true, Spot::Sent(_) => l.to == PLAYER, Spot::Board(t) => Some(t) == town, _ => false }).map(|l| (LEAF + l.id, l.page.clone())).find(|(k, g)| !self.brain.asked.contains(&(*k, g.paper.prop())));
        if let Some((k, g)) = due {
            return self.have_told((k, g.paper.prop()), &g);
        }
        // then what hangs in the street ahead, as long as nobody can read it yet
        let far = |p: [f32; 3]| (p[0] - me.x).hypot(p[2] - me.z);
        let up = self.papers.values().filter(|u| !u.page.told && u.page.paper.wordy() && (9.0..34.0).contains(&far(u.q.pos)) && !self.brain.asked.contains(&(u.q.seed, u.q.kind))).min_by(|a, b| far(a.q.pos).total_cmp(&far(b.q.pos))).map(|u| ((u.q.seed, u.q.kind), u.page.clone()));
        if let Some((k, g)) = up {
            if self.soc.leaf_of(k.0, k.1).is_none() {
                self.brain.library.keep(k, g.clone());
            }
            return self.have_told(k, &g);
        }
        // and what lies about in the room
        let v = self.about(me, 9.0, 2.6, |q| Paper::of(q.kind).is_some_and(|p| p.wordy()));
        let next = v.into_iter().filter(|q| !self.brain.asked.contains(&(q.seed, q.kind)) && !self.brain.library.read.contains(&(q.seed, q.kind))).min_by(|a, b| far(a.pos).total_cmp(&far(b.pos)));
        if let Some(q) = next {
            let g = self.written_on(&q);
            if g.told {
                self.brain.asked.insert((q.seed, q.kind));
                return false;
            }
            return self.have_told((q.seed, q.kind), &g);
        }
        false
    }

    /// Hand a written thing its words, so that it keeps them wherever it is carried.
    pub fn bind_text(&mut self, s: &mut crate::life::item::Stack, q: &Prop) {
        if s.text.is_none() && s.n == 1 && Paper::of(q.kind).is_some() {
            self.as_it_hangs(q);
            s.text = Some(self.written_on(q).bound());
        }
    }
    /// And when it is laid down again, whoever reads it where it lies reads the same.
    pub fn unbind_text(&mut self, s: &crate::life::item::Stack, q: &mut Prop) {
        let (Some(t), Some(paper)) = (&s.text, Paper::of(q.kind)) else { return };
        let (title, text) = t.split_once('\n').unwrap_or(("", t));
        let text = text.trim_start_matches('\n').to_string();
        if self.soc.leaf_of(q.seed, q.kind).is_some_and(|l| l.page.text == text) || self.brain.library.get((q.seed, q.kind)).is_some_and(|g| g.text == text) {
            return;
        }
        if self.brain.library.get((q.seed, q.kind)).is_some() || self.soc.leaf_of(q.seed, q.kind).is_some() || q.seed == 0 {
            q.seed = crate::rng::hash_str(q.seed as u64 ^ 0x1EA, &text) as u32 & 0x0FFF_FFFF | 1;
        }
        let k = (q.seed, q.kind);
        self.brain.library.keep(k, Page { paper, title: title.into(), text, ..Default::default() });
        self.brain.library.read.insert(k);
    }
}

impl Paper {
    /// For whoever is to write one.
    fn kind(self) -> &'static str {
        match self {
            Paper::Letter => "a private letter that lies about", Paper::Diary => "a few days of a diary", Paper::Note => "a note pinned to a door", Paper::Poster => "a bill on a wall", Paper::News => "today's edition of a small-town newspaper", Paper::Recipe => "a recipe on a card",
            Paper::Notebook => "an explorer's notebook, kept from day to day", Paper::Ship => "a ship's papers and log", Paper::Chart => "directions to something, and a drawn map",
            Paper::Stone => "what is cut on a gravestone, the name first, with the years where there are any, and then a line or two", Paper::Plaque => "an inscription, cut into a wall for everybody", Paper::Scrawl => "something scrawled on a wall in the night, in soot or chalk", Paper::Board => "what is on the blackboard of a school",
            _ => "two or three pages of a book",
        }
    }
    /// Does it have a title of its own, which whoever writes it may choose?
    fn headed(self) -> bool {
        !matches!(self, Paper::Stone | Paper::Plaque | Paper::Scrawl | Paper::Board)
    }
}

/// Somebody who has just been given something to read, for tests.
#[cfg(test)]
pub fn reply(text: &str) -> Reply {
    Reply { text: text.into(), ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Page {
        Page { paper: Paper::Letter, title: "Ada to Tom".into(), text: "Weir, 3 Greening.\n\nTom, you owe me 22 coins, and have since the snow. I would not write if I did not need them. The roof is what it was. Bring them on Restday, or bring a reason. Ada".into(), must: vec!["22".into()], ..Default::default() }
    }
    const GOOD: &str = "# Ada to Tom\n\nTom, I was not going to write this, and then I counted the jar again, and it is still twenty-two short, which is to say 22 coins, which is to say you. I know about the roof. Everybody has a roof. Bring it on Restday and we will not speak of it, and I will have made soup.\n\nAda";

    #[test]
    fn what_comes_back_is_looked_over() {
        let (d, mut lib, k) = (draft(), Library::default(), (7, 3));
        let g = judge(&d, &reply(GOOD), &lib, k).expect("that will do");
        assert!(g.told && g.title == "Ada to Tom" && g.text.starts_with("Tom, I was not") && !g.text.contains('#'));
        lib.keep(k, g);
        assert_eq!(judge(&d, &reply(GOOD), &lib, (8, 3)), Err("it has been written before".into()), "never the same twice");
        assert!(judge(&d, &reply(GOOD), &lib, k).is_ok(), "except that it is the same one");
        for (t, why) in [("", "nothing"), ("Ada to Tom\n\nPay me.", "too little"), (&GOOD.replace("22", "some"), "left out 22"), (&format!("{GOOD}\n\nAs an AI language model I should add that"), "would not")] {
            let e = judge(&d, &reply(t), &Library::default(), k).expect_err("not that");
            assert!(e.contains(why), "{e}");
        }
        // it goes on and on, or was cut off in the middle
        let long = format!("Ada to Tom\n\nTom. 22 coins. {}", "And another thing that I have been meaning to say to you. ".repeat(80));
        let g = judge(&d, &reply(&long), &Library::default(), k).expect("as far as it goes");
        assert!(g.text.ends_with("say to you.") && g.text.split_whitespace().count() <= 262);
        let g = judge(&d, &Reply { cut: true, ..reply(&format!("{GOOD} And if you think that")) }, &Library::default(), k).expect("up to the last full stop");
        assert!(g.text.ends_with("made soup."), "{}", g.text);
    }

    /// What is cut in stone or scratched into a wall is only words, without a heading; names and years stay what they are, and
    /// nothing goes up that could not be read out to a child.
    #[test]
    fn stones_and_walls() {
        let of = |paper: Paper, title: &str, text: &str, must: &[&str]| Page { paper, title: title.into(), text: text.into(), must: must.iter().map(|m| m.to_string()).collect(), ..Default::default() };
        let (lib, k) = (Library::default(), (5, 1));
        let try_ = |d: &Page, t: &str| judge(d, &reply(t), &lib, k).map(|g| (g.title, g.text));
        let stone = of(Paper::Stone, "Ada Weir", "Ada Weir\nBaker\n540 to 602\n\nShe counted the loaves.", &["Ada Weir", "540", "602"]);
        assert_eq!(try_(&stone, "Ada Weir\nbaker\n540 to 602\n\nThe oven is still warm."), Ok(("Ada Weir".into(), "Ada Weir\nbaker\n540 to 602\n\nThe oven is still warm.".into())));
        assert_eq!(try_(&stone, "Ada Weir, baker, from 540. The oven is still warm."), Err("it left out 602".into()));
        assert_eq!(try_(&stone, "A baker. 540 to 602. The oven is still warm."), Err("it left out Ada Weir".into()), "her name is on it, and not only over it");
        let wall = of(Paper::Scrawl, "On the wall", "Tam was here", &["Tam"]);
        assert_eq!(try_(&wall, "\"TAM WAS HERE\nand left\""), Ok(("On the wall".into(), "TAM WAS HERE and left".into())));
        assert_eq!(try_(&wall, "On the wall:\nTam. Twice."), Ok(("On the wall".into(), "Tam. Twice.".into())));
        assert_eq!(try_(&wall, &format!("Tam {}", "and somebody else's brother ".repeat(5))), Err("it does not go on the wall".into()));
        assert_eq!(try_(&wall, "Tam is naked"), Err("not with children about".into()));
        let cut = of(Paper::Plaque, "Clover End", "Elsie Greenhalgh built Clover End in 362 for people who had been burned out elsewhere.", &["Clover End", "Elsie Greenhalgh", "362"]);
        assert_eq!(try_(&cut, "# Clover End\n\nIn 362 Elsie Greenhalgh put up Clover End, for whoever came with soot on them.").map(|x| x.1), Ok("In 362 Elsie Greenhalgh put up Clover End, for whoever came with soot on them.".into()));
        for t in ["Raccoon & Sons", "The Sexton's Rapeseed", "Cumin and Shiitake", "The Weathercock", "Titmouse Analysis"] {
            assert!(decent(t), "{t}");
        }
        // ---- and they are asked for, with everything that has to stand in them
        use crate::llm::brain::tests::{said, staged};
        use crate::llm::wire::{tests::serve, Dial};
        use crate::world::props::p;
        let (url, heard) = serve(|_, _| said("Hm.", vec![]));
        let (mut st, _) = staged(1);
        st.brain.set(true, false, Dial { url, ..Default::default() });
        let place = st.soc.land.history.places[0].clone();
        let mut held = 0;
        for (i, kind) in [p::TOMBSTONE, p::PLAQUE, p::SCRAWL, p::BLACKBOARD].into_iter().enumerate() {
            for seed in 1..30u32 {
                let q = Prop { id: 9, kind, pos: [place.x as f32, 70.0, place.z as f32], yaw: 0.0, culture: 0, tier: 1, seed: seed * 31 + i as u32, fill: 1.0, owner: 0 };
                let g = st.fresh(&q);
                assert!(g.must.iter().all(|m| g.text.to_lowercase().contains(&m.to_lowercase())), "{g:?}");
                assert!(judge(&g, &reply(&g.text), &Library::default(), k).is_ok(), "what it says already would do: {g:?}");
                held += (!g.must.is_empty()) as usize;
                if seed < 3 {
                    assert!(st.have_told((q.seed, kind), &g), "nobody is asked for {}", crate::world::props::DEFS[kind as usize].name);
                }
            }
        }
        assert!(held > 60, "{held} of 116 have a name or a year in them");
        // (and once more in a city that nobody has found)
        let q = st.soc.land.history.places.iter().find(|p| p.kept()).expect("a city that was never empty").clone();
        st.you.pos = glam::Vec3::new(q.x as f32, 70.0, q.z as f32);
        let g = st.fresh(&Prop { id: 9, kind: p::BLACKBOARD, pos: st.you.pos.into(), yaw: 0.0, culture: 0, tier: 1, seed: 7, fill: 1.0, owner: 0 });
        assert!(st.have_told((7, p::BLACKBOARD), &g), "nobody is asked there");
        let from = Instant::now();
        while heard.lock().expect("log").len() < 9 && from.elapsed().as_secs() < 8 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let h: Vec<String> = heard.lock().expect("log").iter().map(|x| x.1.to_string()).collect();
        for x in ["what is cut on a gravestone", "an inscription, cut into a wall", "something scrawled on a wall", "the blackboard of a school"] {
            assert!(h.iter().any(|b| b.contains(x) && b.contains("Give only the words that stand there")), "{x}");
        }
        assert!(h.iter().any(|b| b.contains("These have to stand in it exactly as they are")));
        // whoever writes there is none of the nine peoples, and has heard of nobody
        let b = h.iter().find(|b| b.contains("a city that nobody knows of")).expect("whose hand it is");
        for x in PEOPLES.iter().map(|x| x.trim_start_matches("the ")).chain(["nine peoples", "It is the year", "Machines come"]) {
            assert!(!b.contains(x), "they have heard of {x}: {b}");
        }
        assert!(h.iter().filter(|b| b.contains("nine peoples") && b.contains("It is the year")).count() == 8, "and everybody else has");
    }

    /// Before anybody needs it, it is asked for; what comes back is what one reads, and goes on being that.
    #[test]
    fn asked_for_in_time() {
        use crate::life::hands::Then;
        use crate::life::pen::{Matter, Why};
        use crate::llm::brain::tests::{said, staged, until};
        use crate::llm::wire::{tests::serve, Dial};
        use crate::world::props::p;
        // the first time it says it well, the second time it forgets whom it is about, and then it says it well again
        let n = std::sync::atomic::AtomicUsize::new(0);
        let (url, heard) = serve(move |_, b| {
            let last = b["messages"].as_array().and_then(|m| m.last()).and_then(|m| m["content"].as_str()).unwrap_or("").to_string();
            if !last.contains("bare sense of") {
                return said("Hm.", vec![]);
            }
            let draft = last.split_once("\n\n").map_or("", |x| x.1).to_string();
            let (title, text) = draft.split_once('\n').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
            match n.fetch_add(1, std::sync::atomic::Ordering::Relaxed) {
                1 => said("A letter\n\nI owe you something, and I have forgotten what it was, and how much, and I hope that you have as well, because there is a goose in the kitchen and it is looking at me while I write, and I do not think that it is ours.", vec![]),
                k => said(&format!("{title}\n\n{text}\n\nI have written this {k} times over, and burned the others."), vec![]),
            }
        });
        let (mut st, ids) = staged(3);
        let town = st.soc.p(ids[0]).town;
        let sent = |st: &mut Stage, by: usize, sum: f32| { let who = ids[by]; st.soc.take_up_pen(who, Why::Debt, Matter { to: PLAYER, sum, ..Default::default() }, Spot::Waiting(town), None) };
        let (a, b) = (sent(&mut st, 0, 31.0), 0);
        st.brain.set(true, false, Dial { url, ..Default::default() });
        assert!(until(&mut st, |st| st.soc.leaf(a).is_some_and(|l| l.page.told)), "nobody has said it better");
        let g = st.soc.leaf(a).expect("the letter").page.clone();
        assert!(g.text.contains("burned the others") && g.text.contains("31 coins") && g.by == ids[0], "{}", g.text);
        // ---- the next one comes back without the sum in it, and stays as it was
        let b = b + sent(&mut st, 1, 47.0);
        assert!(until(&mut st, |st| st.brain.log.iter().any(|l| l.came.starts_with("Not used, it left out 47"))), "{:?}", st.brain.log);
        assert!(st.soc.leaf(b).is_some_and(|l| !l.page.told && l.page.text.contains("47 coins")));
        // ---- a book that is opened before the words are there: one waits for them, a little
        st.brain.library.kept.clear();
        let q = Prop { id: 9, kind: p::BOOK, pos: [2.0, 64.0, 2.0], yaw: 0.0, culture: 1, tier: 2, seed: 4242, fill: 1.0, owner: 0 };
        let Then::OpenBook { text: draft, key: Some(k), paper: Paper::Book, .. } = st.open_page(&q) else { panic!("somebody is writing it") };
        assert_eq!(k, (4242, p::BOOK));
        assert!(until(&mut st, |st| !st.page_due(k.0, k.1)));
        let g = st.page(k.0, k.1, false).expect("the words");
        assert!(g.told && g.text.contains("burned the others") && g.text != draft);
        // and it is the same tomorrow, whoever would like to say it otherwise
        assert_eq!(st.written_on(&q).text, g.text);
        assert!(matches!(st.open_page(&q), Then::OpenBook { text, key: None, .. } if text == g.text));
        assert!(!st.have_told(k, &g) && heard.lock().expect("log").len() >= 3);
        // ---- one that is opened in the hand says what it said in the end, whenever it is opened again
        use crate::life::item::{goods, Bag, Stack};
        let book = |seed: u32| { let mut s = Stack::new(goods(p::BOOK), 1); s.make = Some([1, 2, seed]); s };
        st.soc.p_mut(PLAYER).bag = Bag::sized(36);
        st.give(book(4243));
        let slot = st.soc.p(PLAYER).bag.find(|s| s.id == goods(p::BOOK)).expect("in the bag");
        let Some(Then::OpenBook { text: draft, key: Some(k), .. }) = st.by_hand(slot, &crate::life::hands::Aim::None, 0.0) else { panic!("somebody is writing it") };
        assert!(until(&mut st, |st| !st.page_due(k.0, k.1)));
        let g = st.page(k.0, k.1, false).expect("the words");
        assert!(g.told && g.text != draft);
        let Some(Then::OpenBook { text, key: None, .. }) = st.by_hand(slot, &crate::life::hands::Aim::None, 0.0) else { panic!("it has its words") };
        assert_eq!(text, g.text, "it says something else the second time");
        // and what has been read as it was stays as it was, whatever comes afterwards
        let q = Prop { seed: 4244, ..q };
        let g = st.written_on(&q);
        assert!(st.have_told((q.seed, q.kind), &g));
        let Then::OpenBook { text, .. } = st.open_words(q.kind, &g.title, &g.text) else { panic!("it can be read") };
        assert!(until(&mut st, |st| !st.brain.writing((4244, p::BOOK))));
        assert!(text == g.text && st.written_on(&q).text == g.text, "it has changed under their eyes");
    }

    #[test]
    fn the_shelf_is_not_endless() {
        let mut l = Library { pages: vec![((1, 2), "Old".into(), "Kept from before.".into())], ..Default::default() }.grown();
        assert!(l.pages.is_empty() && l.get((1, 2)).is_some_and(|g| g.told && g.title == "Old") && l.read.contains(&(1, 2)));
        for i in 10..10 + KEPT as u32 + 40 {
            l.keep((i, 2), Page { text: format!("{i}"), ..Default::default() });
        }
        assert!(l.kept.len() <= KEPT && l.get((1, 2)).is_some() && l.get((10, 2)).is_none(), "what was read is kept longest");
        assert!(l.known((5, 5), "700") && !l.known((700, 2), "700"));
    }
}
