//! What is printed there: the half of a ticket that whoever signs is handed, the docket that whoever it is about has worn, the third copy of a form, the list of dues, and what comes out of
//! the side of a desk.
//!
//! They are things (`world/goods/slips.rs`): one can carry them, read them, lose them, find somebody else's on the floor, and show them over the counter. A lot has its number once in the
//! whole world, so that a ticket is enough to find somebody by, whoever has it in their hand ([`lot_on`]); and what it says was so when it was printed.
//!
//! The words on them are lines, and a line may begin with a mark that whoever draws the sheet knows (`works_iron.gd`) and whoever reads it aloud does no harm with: `# ` in large letters,
//! `-- ` a rule, `[x] ` and `[ ] ` a box with something in it or without, `~ ` written by hand, `! ` stamped.

use super::desk::{what_is_left, Ticks, BOARD};
use super::talk::times;
use super::{Id, Place, Step, Ticket};
use crate::life::handle::capital;
use crate::life::item::{self, Stack};
use crate::life::pen::{Page, Paper};
use crate::life::person::PLAYER;
use crate::life::society::Society;
use crate::rng::{hash, Rng};
use crate::time::{Clock, DAY, MONTHS};
use crate::world::props::{p, Prop};
use bloom_mill::plan;
use bloom_mill::works::Letter;

/// So many seconds, as it is said there.
pub(in crate::life) fn secs(s: f32) -> String {
    let n = |x: f32| times(x.round().max(2.0) as u32);
    match s {
        s if s < 1.5 => "a second".into(),
        s if s < 20.5 => format!("{} seconds", n(s)),
        s if s < 50.0 => format!("{} seconds", n((s / 10.0).round() * 10.0)),
        s if s < 100.0 => "a minute".into(),
        s if s < 3000.0 => format!("{} minutes", n(s / 60.0)),
        s if s < 5400.0 => "an hour".into(),
        s => format!("{} hours", n(s / 3600.0)),
    }
}
/// A number of a lot as it stands on everything there: in threes from the back.
pub fn lot_no(n: u32) -> String {
    let s = n.to_string();
    let k = s.len() % 3;
    let mut v: Vec<&str> = if k > 0 { vec![&s[..k]] } else { vec![] };
    v.extend((k..s.len()).step_by(3).map(|i| &s[i..i + 3]));
    v.join(" ")
}
fn money(c: f32) -> String {
    format!("\u{a4}{c:.2}")
}
fn day(t: f64, c: &Clock) -> String {
    let c = Clock { t, ..*c };
    format!("{} {}", c.month_day(), MONTHS[c.month_index()])
}

/// A sheet of paper of one sort or another.
pub(super) fn printed(kind: u16, lot: u32, title: &str, lines: &[String]) -> Stack {
    Stack { text: Some(format!("{title}\n\n{}", lines.join("\n"))), data: lot, ..Stack::new(item::goods(kind), 1) }
}
/// Which lot a piece of paper is about, if it is one of those. That is what somebody shows over the counter.
pub fn lot_on(s: &Stack) -> Option<u32> {
    if ![p::WORKS_TICKET, p::WORKS_DOCKET, p::WORKS_FORM].iter().any(|k| item::goods(*k) == s.id) { return None; }
    // (what has lain somewhere has only its words left)
    if s.data != 0 { return Some(s.data); }
    s.text.as_deref()?.lines().find_map(|l| l.strip_prefix("# ")).and_then(|l| l.replace(' ', "").parse().ok())
}
/// What a step in the ledger is called, in the fewest words.
pub fn step_text(s: &Step) -> String {
    match s {
        Step::In(c) if *c > 0.0 => format!("received, {}", money(*c)),
        Step::In(_) => "received".into(),
        Step::Emptied => "emptied".into(),
        Step::Hung => "hung up".into(),
        Step::Sorted(l) => format!("{}: {}", l.letter(), l.means()),
        Step::Lost(s) => format!("{} off", s.name()),
        Step::HeadOff => "head off".into(),
        Step::Looked => "looked at".into(),
        Step::Quiet => "put out".into(),
        Step::Woken => "woken".into(),
        Step::Wiped(n) => format!("{:.0} in the hundred combed out", n * 100.0),
        Step::Racked(n) => format!("on the wall, place {}", n + 1),
        Step::Stacked(n) => format!("in the stack, place {}", n + 1),
        Step::Grafted(k) => format!("built into a {}", crate::world::props::DEFS.get(*k as usize).map_or("machine", |d| d.name)),
        Step::Copied(_) => "copied".into(),
        Step::Rebuilt => "put together".into(),
        Step::Pressed => "pressed".into(),
        Step::Flat => "rolled out".into(),
        Step::Sold(_, c) if *c > 0.0 => format!("sold, {}", money(*c)),
        Step::Sold(..) => "sold".into(),
        Step::Fetched(_) => "fetched".into(),
        Step::Missing => "not where it ought to be".into(),
        Step::Ended(_) => "ended".into(),
        Step::Sent(_) => "sent on to another house".into(),
        Step::CoatOff => "hat, coat and shoes off".into(),
        Step::Begun(k) => format!("begun: is to be {}", super::wishes::a(k)),
        Step::Tried => "tried once, and will be tried again".into(),
        Step::Made(no, k) => format!("made into {}, number {no}", super::wishes::a(k)),
        Step::Ready(n, k) => format!("{} lies ready, {}", super::wishes::a(k), super::pickup::where_that_is(*n)),
    }
}
/// The board by the door, with what somebody has ticked on it.
fn ticked(t: &Ticks) -> Vec<String> {
    let on = [t.off, t.days, t.unseen, t.whole, t.keep > 0];
    BOARD.iter().zip(on).map(|(b, on)| {
        let n = if b.0 == "keep" && on { format!(" ({} times)", times(t.keep as u32)) } else { String::new() };
        format!("[{}] {}{n}: {}", if on { "x" } else { " " }, b.1, money(b.2))
    }).collect()
}

/// What a desk has printed: it is torn off at the last line.
pub(super) fn slip(lines: &[String]) -> Stack {
    let title = lines.iter().find_map(|l| l.strip_prefix("# ")).unwrap_or("A slip").to_string();
    printed(p::DESK_SLIP, 0, &title, lines)
}

impl Society {
    /// What such a house is called, and where it is.
    fn letterhead(&self, l: Place) -> String {
        let house = self.lots.get(&l).map_or("The scrap works".to_string(), |f| f.name.clone());
        match self.land.history.places.get(l.0 as usize) { Some(t) if !house.contains(&t.name) => format!("{house}, {}", t.name), _ => house }
    }
    /// The half that somebody is given for whoever they have given up; `now`: it is being printed this moment, and says what they looked like on the scales.
    pub(in crate::life) fn ticket_for(&self, l: Place, lot: u32, now: bool) -> Option<Stack> {
        let t = self.works.mills.at(l)?.page(lot)?;
        Some(printed(p::WORKS_TICKET, lot, &format!("Ticket {}", lot_no(lot)), &self.on_the_ticket(l, t, now)))
    }
    /// Whoever has given somebody up is handed their half. False: they had no room for it, or there is no page about it.
    pub(in crate::life) fn is_handed_a_ticket(&mut self, by: Id, l: Place, whom: Id) -> bool {
        let Some(no) = self.works.mills.at(l).and_then(|m| m.page_of(whom)).map(|t| t.no) else { return false };
        let Some(t) = self.ticket_for(l, no, true) else { return false };
        self.p_mut(by).bag.add(t).is_none()
    }
    /// It has been shown and used: whoever had it has it no more.
    pub(in crate::life) fn gives_up_the_ticket(&mut self, by: Id, lot: u32) {
        for s in &mut self.p_mut(by).bag.slots { if s.as_ref().is_some_and(|s| s.id == item::goods(p::WORKS_TICKET) && lot_on(s) == Some(lot)) { *s = None; } }
    }
    fn on_the_ticket(&self, l: Place, t: &Ticket, now: bool) -> Vec<String> {
        let q = self.p(t.who);
        let mut v = vec![self.letterhead(l), format!("# {}", lot_no(t.no))];
        v.push(match q.droid.as_deref().filter(|_| now) { Some(d) => format!("{}: {}, {:.0} kilos.", t.name, what_is_left(d), d.mass()), None => format!("{}.", t.name) });
        v.push(format!("Received {}: {}.", day(t.when, &self.clock), if t.why.is_empty() { "no reason given" } else { &t.why }));
        v.push(if t.paid > 0.0 { format!("Paid out: {}", money(t.paid)) } else { "Paid out: nothing. Nothing was asked.".into() });
        v.push("--".into());
        // (nothing is said there of what has been ordered but how far it has got)
        let made = self.works.mills.at(l).map_or(vec![], |m| m.orders.iter().filter(|o| o.no == t.order && t.order != 0).flat_map(|o| &o.things).map(super::wishes::as_it_stands).collect::<Vec<_>>());
        if t.order != 0 {
            v.push(if made.is_empty() { "To be: nothing any more. It has been fetched, or it stands in the window, or it could not be made.".into() } else { "To be:".into() });
            v.extend(made);
            v.push("--".into());
            v.push("Keep this half. The other half is on the counter by the street.".into());
            v.push("Whoever shows it is handed what lies there. After a fortnight it stands in the window, and this is a piece of paper.".into());
            return v;
        }
        v.extend(ticked(&t.ticks));
        v.push("--".into());
        v.push("Keep this half. The other half is round their neck.".into());
        v.push(if t.kept > t.when { format!("Whoever shows it may have them back, against payment, until {}. After that it is a piece of paper.", day(t.kept, &self.clock)) } else { "Whoever shows it may have them back, against payment, for as long as there is somebody to be had back.".into() });
        v
    }
    /// What hung round somebody's neck, and is cut off them when they are had back: all that has been done to them there, in the order in which it was.
    pub(in crate::life) fn docket_of(&self, l: Place, who: Id) -> Option<Stack> {
        let t = self.works.mills.at(l)?.page_of(who)?;
        let letter = t.steps.iter().rev().find_map(|s| if let Step::Sorted(l) = s.1 { Some(l) } else { None }).unwrap_or(Letter::None);
        let mut v = vec![format!("# {}", lot_no(t.no)), format!("{}: {}", letter.letter(), letter.means()), "--".into()];
        v.extend(t.steps.iter().map(|(when, s)| format!("{}: {}", day(*when, &self.clock), step_text(s))));
        v.push("--".into());
        v.push("Not to be taken off by whoever wears it.".into());
        Some(printed(p::WORKS_DOCKET, t.no, &format!("Docket {}", lot_no(t.no)), &v))
    }
    /// Form nine: what somebody has objected to, on what grounds, and what came of it; and what whoever it is about had to say to that, by wire.
    pub(super) fn third_copy(&self, l: Place, t: &Ticket, grounds: &str, heard: bool, said: Option<&str>) -> Stack {
        let mut v = vec![self.letterhead(l), "Form 9: objection, in triplicate".into(), format!("# {}", lot_no(t.no)), format!("About: {}", t.name), format!("~ {grounds}"), "--".into()];
        v.push("Heard by wire, from where they hang:".into());
        v.push(match said { Some(s) => format!("~ {s}"), None => "~ (nothing)".into() });
        v.push("--".into());
        v.push(if heard { "! GRANTED".into() } else { "! NOTED".into() });
        v.push(if heard { format!("It is stopped for three days, until {}. After that it is as it was.", day(self.clock.t + 3.0 * DAY, &self.clock)) } else { "It has been noted that somebody objects.".into() });
        v.push("Third copy. For whoever asks.".into());
        printed(p::WORKS_FORM, t.no, "Form 9", &v)
    }
    /// The sheet that lies in a pile on the counter: what is given, what is asked, and what is not asked.
    pub(in crate::life) fn dues(&self, l: Place) -> Stack {
        let mut v = vec![self.letterhead(l), "# WE PAY BY THE PIECE".into()];
        v.push("As new, in full. Worn, less. Broken, by the kilo.".into());
        v.push("--".into());
        v.push("On request, and against payment:".into());
        v.extend(BOARD.iter().map(|b| format!("[ ] {}: {}", b.1, money(b.2))));
        v.push("--".into());
        v.push("Had back: what was paid, and a third, and a coin a day.".into());
        v.push("Nobody under eighteen. Nothing that is not theirs to give.".into());
        v.push("What is in their pockets is ours.".into());
        printed(p::WORKS_DUES, 0, "List of dues", &v)
    }
    /// The books of a shift: so many kilograms in, so many out, and what has been made up.
    pub(super) fn the_books(&self, l: Place) -> Option<Stack> {
        let m = self.works.mills.at(l)?;
        let kg = |g: u64| format!("{} kilos", lot_no((g / 1000) as u32));
        let day0 = self.clock.t - DAY;
        let came: Vec<&Ticket> = m.lots.iter().filter(|t| t.when > day0).collect();
        let ended = m.lots.iter().filter(|t| t.steps.iter().any(|s| s.0 > day0 && matches!(s.1, Step::Ended(_) | Step::Pressed))).count() as u32;
        // (what they have come to and what has come of it never comes out even. It is made up, and the last three figures are always the same)
        let gone = m.shift.1;
        let made_up = 3 + (hash(m.works.seed, &[m.shift.0]) % 23);
        let mut v = vec![self.letterhead(l), format!("# SHIFT {}", lot_no(m.shift.0.max(0) as u32)), format!("In since yesterday: {}, by name", times(came.len() as u32)), format!("Of whom there is an end: {}", times(ended)), "--".into()];
        v.push(format!("Due: {}", kg(m.quota())));
        v.push(format!("Through teeth, rolls and fire: {}", kg(gone)));
        v.push(format!("Missing: {made_up} kilos"));
        v.push(format!("~ made up: {made_up} kilos"));
        v.push("--".into());
        v.push(format!("Waiting: {}. On the wall: {}.", times(m.works.waiting(true) as u32), times(m.souls().filter(|t| m.works.docket(t.0).is_some_and(|d| d.what == bloom_mill::works::What::Head)).count() as u32)));
        v.push("! CLOSED".into());
        Some(printed(p::WORKS_FORM, 0, "The books", &v))
    }
    /// The slip of a job that has begun: by which number it goes, and what stands on it.
    pub(super) fn slip_of(&self, l: Place, s: bloom_mill::flow::St) -> Option<(u64, Vec<String>)> {
        let m = self.works.mills.at(l)?;
        let g = self.works.mills.plans.get(&l)?;
        let post = &g.posts[s as usize];
        let make = bloom_mill::station::by_id(post.make)?;
        let t = m.task(s)?;
        let r = m.works.flow.posts[s as usize].run.as_ref()?;
        let c = make.options.get(t.job.option as usize)?;
        let mut v = vec![if post.bay == 0 { format!("{}, {}", capital(make.name), bloom_mill::plan::whereabouts(post)) } else { format!("{}, bay {}", capital(make.name), post.bay) }, format!("# {}", c.name.to_uppercase())];
        for tok in r.toks.iter().filter(|t| **t != 0) {
            let q = self.as_on_a_desk(m, m.works.flow.get(*tok)?, 0.0);
            v.push(format!("Lot {}: {}", lot_no(q.no), if q.who != 0 { format!("{}, {}", q.name, q.state) } else { q.name }));
            v.push(format!("{:.1} kilos. {}: {}", q.kg, q.letter.letter(), q.letter.means()));
        }
        // (behind the Intake it is written down what somebody had with them)
        if !t.goods.is_empty() { v.push(format!("With them: {}", crate::droid::list(&t.goods.iter().take(6).map(|h| crate::life::item::def(h.id).name.to_string()).collect::<Vec<_>>()))); }
        v.push("--".into());
        v.push(format!("At {}, {}", self.clock.clock(), plan::floor_name(post.floor)));
        v.push(format!("It takes {}.", secs(r.long as f32 / 1000.0)));
        v.push(if t.hands == PLAYER { "~ by a visitor".into() } else if t.hands != 0 { format!("~ {}", self.p(t.hands).given) } else { "~ (nobody)".into() });
        // (two in three have a line under that which nobody reads)
        let small = ["Do not lean on the glass.", "What falls through is ours.", "Count your fingers.", "In case of doubt, it is in order.", "Talking is allowed.", "This slip is not a receipt.", "Whoever finds a tooth hands it in."];
        let k = (t.job.seed % 11) as usize;
        if let Some(l) = small.get(k) { v.push(l.to_string()); }
        Some((t.job.seed, v))
    }
    /// One of these sheets that nobody has written on, because it has lain there since before anybody looked: a ticket about somebody who is really there, or was.
    pub(in crate::life) fn a_stray_slip(&self, q: &Prop) -> Page {
        let mut r = Rng::new(hash(q.seed as u64, &[q.kind as i64, 0x57E4]));
        let near = self.works.mills.all.iter().min_by(|a, b| {
            let far = |l: Place| { let e = self.entry(l); (e[0] - q.pos[0]).hypot(e[2] - q.pos[2]) };
            far(a.0).total_cmp(&far(b.0))
        });
        let page = |s: Option<Stack>, paper: Paper| {
            let text = s.and_then(|s| s.text).unwrap_or_else(|| "A slip\n\nIt has been wet, and there is nothing to be read on it but a nought.".into());
            let (title, text) = text.split_once("\n\n").unwrap_or(("A slip", ""));
            Page { paper, title: title.into(), text: text.into(), when: self.clock.t, ..Page::default() }
        };
        let paper = Paper::of(q.kind).unwrap_or_default();
        let Some((l, m)) = near else { return page(None, paper) };
        let some: Vec<&Ticket> = m.lots.iter().filter(|t| t.who != 0 && t.by > PLAYER).collect();
        let t = (!some.is_empty()).then(|| some[r.below(some.len())]);
        page(match q.kind {
            p::WORKS_DUES => Some(self.dues(*l)),
            p::WORKS_DOCKET => t.and_then(|t| self.docket_of(*l, t.who)),
            p::WORKS_FORM => t.map(|t| self.third_copy(*l, t, "There has been a mistake.", false, None)),
            p::WORKS_TICKET => t.and_then(|t| self.ticket_for(*l, t.no, false)),
            _ => None,
        }, paper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_said_in_threes_from_the_back() {
        assert_eq!([7, 40, 407, 4_071, 40_712, 407_120, 1_000_001].map(lot_no), ["7", "40", "407", "4 071", "40 712", "407 120", "1 000 001"]);
        for n in [1.0f32, 3.2, 17.0, 44.0, 71.0, 200.0, 3_300.0, 20_000.0] {
            let t = secs(n);
            assert!(!t.contains("one second") && !t.contains("no ") && !t.starts_with("one "), "{n}: {t}");
        }
    }
    #[test]
    fn a_slip_of_paper_says_which_lot_it_is_about_whether_or_not_it_has_lain_in_the_wet() {
        let mut s = printed(p::WORKS_TICKET, 40_712, "Ticket 40 712", &["# 40 712".into(), "Clementine.".into()]);
        assert_eq!(lot_on(&s), Some(40_712));
        s.data = 0;
        assert_eq!(lot_on(&s), Some(40_712), "it can still be read");
        assert_eq!(lot_on(&slip(&["# SLOWLY".into()])), None, "what a desk prints is about nobody in particular");
        assert_eq!(lot_on(&Stack::new(item::goods(p::LETTER), 1)), None);
    }
}
