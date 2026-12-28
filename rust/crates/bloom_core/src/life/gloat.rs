//! What is said in a plant: by whoever is in it, by whoever hangs behind them and sees it, and by those who work there and like it.
//!
//! Whoever is being taken to pieces says something to what is being done to them just then, and to nothing else; so it is asked for by the touch
//! (`world::rig::Touch`), and there is something for each of them in the way that each sort of them has of putting things ([`pleads`]). What is so
//! of them comes to mind sooner than what anybody would say: who had the papers, what they did, how long they have been on, whether that arm was their own. A line that
//! has a word in braces which nobody can fill is not for them, and is not said. And there is more to say to a hammer than that it waits: what is only so in one of the machines
//! stands in a table of its own (`THERE`), and there it is said instead of what one would say anywhere, or beside it.
//!
//! The crew ([`gloats`]) has a table apiece, because nobody else in the world talks like that. There are ten of them, one of each to a yard. They are not stupid,
//! they do not shout, and none of them means it badly: that is what is the matter with them. One of them has no words of its own (`ditto`), and says what the others have said who
//! were there before; some of that it has out of the tables here.
//!
//! And there are those who have been through a press and are still there ([`cubed`], [`next_to`]), the forty on the drum who talk in the dark ([`choir`]), and upstairs, in
//! the light, somebody tired behind a counter ([`counter`]), and whoever has come to hand over theirs ([`hands_over`]).
//!
//! A line may begin with a mark, or with several. It is then for somebody who has that, and nobody else says it: `#` a body, `^` a hand, `~` a leg, `*` all four limbs, `%` work that
//! is picking things up; `=` a body, and nothing under it any more; `+` it is an arm that it is about, `_` it is a leg. The words in braces: of whoever speaks, `{me}`, `{years}` "eleven years", `{new}` what they cost, `{town}`,
//! `{part}` left arm, `{limb}` arm, `{side}` left; `{owner}` whose they were, and `{them}`; `{before}` who hung before them. Of somebody who is only spoken of, `{name}`, `{they}`, `{them}`, `{their}`,
//! and `{taller}`, which is the name if that is so.
//! What the crew is told of them is in [`Fill`].
//!
//! Short sentences. Nobody in here says what they feel. The word for what comes at night is not used for anything that stands in the cellar: it would be a comfort,
//! and it is not so.

use super::clockwork::{regard, span, word, Case};
use super::dealings::had_since;
use super::makes;
use super::mill::{Load, Spot};
use super::person::{Deed, Id, Person, Role};
use super::society::Society;
use crate::civ::phrase::number;
use crate::droid::press::How;
use crate::droid::{Berth, Change, Class, Droid, Seat};
use crate::rng::{hash_str, Rng};
use crate::time::DAY;
use crate::world::props::p;
use crate::world::rig::{self, Touch};

/// Is it one of those who like it? (It is the first thing in their books: `droid::book::Model::tags`.)
pub fn cruel(p: &Person) -> bool {
    p.tags.first().is_some_and(|t| t == "cruel")
}

type Lines = &'static [&'static str];

// ---------------------------------------------------------------------------------------- putting it together

/// The words put in. Nothing, if there is one that nobody knows: then the whole of it is not for them.
fn filled(l: &str, word: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut o = String::with_capacity(l.len() + 24);
    let mut rest = l;
    while let Some(a) = rest.find('{') {
        let b = a + rest[a..].find('}')?;
        o += &rest[..a];
        let w = word(&rest[a + 1..b])?;
        // (an arm, but a leg)
        let vowel = w.starts_with(['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U']);
        if vowel && [" a ", "A "].iter().any(|x| o.ends_with(x)) { o.insert(o.len() - 1, 'n') }
        o += &w;
        rest = &rest[b + 1..];
    }
    Some(upper(&(o + rest)))
}
/// A large letter wherever a sentence begins, for a word that has been put in there does not know that it stands first.
fn upper(l: &str) -> String {
    let mut o = String::with_capacity(l.len());
    let (mut first, mut stop) = (true, false);
    for c in l.chars() {
        if c.is_alphanumeric() {
            if first { o.extend(c.to_uppercase()) } else { o.push(c) }
            first = false;
        } else {
            first |= stop && c == ' ';
            o.push(c);
        }
        stop = matches!(c, '.' | '?' | '!') || stop && c == '\'';
    }
    o
}
/// What anybody might say, as that sort of them would put it; nothing, if they never would. (One of the plain sort says every word in full. A labour robot says nothing long, and asks
/// nothing. Whatever sweeps is either pleased or alarmed.)
fn as_put_by(c: Class, l: &str) -> Option<String> {
    let short = l.as_bytes().windows(3).any(|w| w[1] == b'\'' && (w[0].is_ascii_alphabetic() || w[0] == b'}') && w[2].is_ascii_alphabetic());
    match c {
        Class::Basic if short => None,
        Class::Labor if l.contains(['?', '!']) || l.split(' ').count() > 9 => None,
        Class::Misc => Some(l.replace('.', "!")),
        _ => Some(l.into()),
    }
}
/// Longer than that nobody says anything, with that going on.
const LONG: usize = 170;

/// One of them, by how readily each comes to mind.
fn one_of(v: &[(f32, String)], r: &mut Rng) -> Option<String> {
    let v: Vec<&(f32, String)> = v.iter().filter(|l| l.1.chars().count() <= LONG).collect();
    let w: Vec<f32> = v.iter().map(|l| l.0).collect();
    v.get(r.weighted(&w)).map(|l| l.1.clone())
}
/// The same, for somebody to whom that is done again and again. What anybody would say (`any`) everybody has in an order of their own, and it comes to mind bit by bit; how far on in it they
/// are, `turn` says. So nobody says over the second arm what they said over the first, nor the same again a moment later. What is only so of them (`more`) comes in among the rest: once in
/// so many rounds, and then a good deal more readily.
fn by_and_by(turn: Turn, mut any: Vec<(u64, String)>, more: Vec<(usize, u64, String)>, r: &mut Rng) -> Option<String> {
    any.sort_by_key(|l| l.0);
    // (where it is known how often it has been done to them they go through it one by one, and otherwise by a few at a time)
    let few = if matches!(turn, Turn::There(_)) { 1 } else { (any.len() / 5).max(1) };
    let n = any.len().div_ceil(few).max(1);
    let on = turn.of(n);
    let v = any.into_iter().enumerate().filter(|(i, _)| i / few == on % n).map(|(_, l)| (1.0, l.1));
    // (what is so of them whatever is done to them goes by the beats. One after another each of those may be the first of its sort, and they would say it to every one of them)
    let v = v.chain(more.into_iter().filter(|l| match turn {
        Turn::There(w) if l.0 > 1 => l.1 as usize % ROUND == (turn.of(ROUND) - w.times + w.i) % ROUND,
        _ => l.1 as usize % (l.0 * n) == on % (l.0 * n),
    }).map(|l| ((l.0 * l.0) as f32, l.2)));
    one_of(&v.collect::<Vec<_>>(), r)
}
/// So many beats go by before anybody comes back to what is only so of them.
const ROUND: usize = 14;
/// By what they know how far on they are.
#[derive(Clone, Copy)]
enum Turn {
    /// how often it has been done to them where they are
    There(Within),
    /// how much of them is gone; and what the clock says
    Gone(usize),
    Clock(f64),
}
impl Turn {
    /// The same for whoever is not in any of the machines.
    fn new(s: &Society, t: Touch, w: &Within, gone: usize) -> Turn {
        if w.kind != NOWHERE { Turn::There(*w) } else if matches!(t, Touch::Torn(_) | Touch::Shown(_)) { Turn::Gone(gone) } else { Turn::Clock(s.clock.t) }
    }
    /// Which of `n` it is the turn of, and it goes on from there. (In each of the machines they begin somewhere else, or the first thing they said would be the same in every one of them.)
    fn of(self, n: usize) -> usize {
        match self {
            Turn::There(w) => ((w.st as f32 * 0.618).fract() * n as f32) as usize + w.times,
            Turn::Gone(k) => k,
            Turn::Clock(t) => (t / 2.5).max(0.0) as usize,
        }
    }
}

/// A number as one says it, to the last one. (Anybody else rounds it: `say::count`. Down there somebody has counted.)
fn exactly(n: u32) -> String {
    let and = |of: String, rest: u32| match rest { 0 => of, 1..=99 => format!("{of} and {}", exactly(rest)), _ => format!("{of} {}", exactly(rest)) };
    let many = |n: u32, what: &str| if n == 1 { format!("a {what}") } else { format!("{} {what}", exactly(n)) };
    match n { 0..=99 => number(n as usize), 100..=999 => and(many(n / 100, "hundred"), n % 100), 1000..=999_999 => and(many(n / 1000, "thousand"), n % 1000), _ => n.to_string() }
}
/// So many years, as one says it; nothing, where it is hardly worth saying.
fn in_years(s: &Society, y: f32) -> Option<String> {
    (y >= 1.6).then(|| span(&s.clock, y as f64 * s.clock.year_days() as f64 * DAY))
}
fn cap(l: &str) -> String {
    let mut c = l.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// Which part of them it is about, if it is about one.
fn about(t: Touch) -> Option<Seat> {
    match t { Touch::Cut(s) | Touch::Slipped(s) | Touch::Torn(s) | Touch::Shown(s) | Touch::Fitted(s) => Some(s), _ => None }
}

/// Which of the machines somebody is in, and how far it has got with them.
#[derive(Clone, Copy, Debug)]
struct Within {
    /// what it is (`world::props::p`), which of those in the house, and which of its ways it goes about it (`Rig::ways`)
    kind: u16,
    st: u8,
    way: u8,
    /// which of its beats it is at, of so many; and how often it has done just that to them by now
    i: usize,
    n: usize,
    times: usize,
}
/// In none of them. (Nothing that stands anywhere has that number.)
const NOWHERE: u16 = u16::MAX;
impl Within {
    fn new(s: &Society, id: Id, t: Touch) -> Within {
        let no = Within { kind: NOWHERE, st: 0, way: 0, i: 0, n: 1, times: 0 };
        let Some((m, l)) = s.on_the_line(id) else { return no };
        let Spot::In { st, .. } = l.spot else { return no };
        let Some(q) = m.stations.get(st as usize) else { return no };
        let i = q.i as usize;
        let same = |of: Touch| std::mem::discriminant(&of) == std::mem::discriminant(&t);
        let times = rig::of(q.kind).map_or(0, |g| q.beats.iter().take(i).filter(|b| same((g.feels)(b))).count());
        Within { kind: q.kind, st, way: q.way, i, n: q.beats.len().max(1), times }
    }
    /// How far on that is, 0..1; and how many beats there are to go, that one with them.
    fn on(&self) -> f32 {
        self.i as f32 / self.n as f32
    }
    fn left(&self) -> usize {
        self.n.saturating_sub(self.i)
    }
}

/// One of those who hang there, about to say something, and what is so of them: nobody says of themselves what is not.
struct Hung<'a> {
    s: &'a Society,
    me: &'a Person,
    d: &'a Droid,
    seat: Option<Seat>,
    /// that is coming off at this moment. By the books it is still there, and they know better
    off: bool,
    /// whoever had the papers, until they went over the counter; and how much there is left of having liked them
    owner: Option<&'a Person>,
    like: f32,
    /// whoever came down before them, if it was somebody they know
    before: Option<&'a Person>,
}
impl<'a> Hung<'a> {
    fn new(s: &'a Society, id: Id, t: Touch) -> Option<Hung<'a>> {
        let me = s.p(id);
        let d = me.droid.as_deref()?;
        // (whoever hands somebody over is the last who has sold them: `scrap::sent_to_the_yard`)
        let by = d.past.iter().rev().find(|p| p.what == Change::Sold).map_or(0, |p| p.by);
        let owner = (by != 0 && by != id && (by as usize) < s.people.len()).then(|| s.p(by)).filter(|q| q.alive());
        let like = owner.and_then(|o| me.tie(o.id)).map_or(0.0, |t| t.like);
        Some(Hung { s, me, d, seat: about(t), off: matches!(t, Touch::Torn(_)), owner, like, before: hung_before(s, me) })
    }
    fn has(&self, q: Seat) -> bool {
        self.d.has(q) && !(self.off && self.seat == Some(q))
    }
    /// How many of the four they still have.
    fn left(&self) -> usize {
        Seat::LIMBS.into_iter().filter(|q| self.has(*q)).count()
    }
    // ---- what is so. (Being handed over has cost whoever did it a good deal of being liked, and that is allowed for.)
    fn fond(&self) -> bool {
        self.owner.is_some() && self.like > -0.15
    }
    fn sore(&self) -> bool {
        self.owner.is_some() && self.like < -0.45
    }
    /// There is somebody small at the house that they come from.
    fn kids(&self) -> bool {
        let house = |q: &Person| q.home.map(|h| (h.town, h.lot));
        self.fond() && self.owner.is_some_and(|o| o.children.iter().map(|c| self.s.p(*c)).any(|q| q.alive() && q.age(&self.s.clock) < 13.0 && house(q) == house(o)))
    }
    /// They were their own, and nobody can have sold them.
    fn free(&self) -> bool {
        let v = &self.d.past;
        v.iter().rposition(|p| p.what == Change::Freed).is_some_and(|i| v[i..].iter().all(|p| p.what != Change::Sold || p.by == 0))
    }
    /// A place like this has had them before: it has their body on its books, and they are standing in another.
    fn again(&self) -> bool {
        self.d.torso.is_some() && (self.d.past.iter().any(|p| p.what == Change::Scrapped || p.what == Change::Lost && p.seat == Some(Seat::Torso) && p.by == 0) || self.me.memory.iter().any(|m| m.act == Deed::Unmade && m.to == self.me.id))
    }
    /// The arm that it is about, or the leg, was somebody else's first: the one that is there, or the one that has just gone.
    fn odd(&self) -> bool {
        let Some(q) = self.seat.filter(|q| q.arm() || q.leg()) else { return false };
        let gone = || self.d.past.iter().rev().find(|p| p.what == Change::Lost && p.seat == Some(q)).and_then(|p| p.limb);
        self.d.limb(q).copied().or_else(gone).is_some_and(|l| l.first != self.me.id)
    }
    fn limb(&self) -> bool {
        self.seat.is_some_and(|q| q.arm() || q.leg())
    }
    /// What it is about they have on them.
    fn has_it(&self) -> bool {
        self.seat.is_some_and(|q| self.d.has(q))
    }
    /// Only a head; and whoever has been through a press, and has everything still, and no use of it.
    fn alone(&self) -> bool {
        self.d.torso.is_none() && !self.pressed()
    }
    fn pressed(&self) -> bool {
        how(self.d).is_some()
    }
    /// And the head was left out of it, and is on top.
    fn out(&self) -> bool {
        self.d.press.as_ref().is_some_and(|q| q.out)
    }
    /// What they did all day, when there was something to do.
    fn trade(&self) -> Option<Role> {
        Case::new(self.s, self.me.id, 0, None)?.trade_before()
    }

    /// Is it a line for them? And as it is said, without the marks.
    fn so<'b>(&self, l: &'b str) -> Option<&'b str> {
        let mut t = l;
        while let Some(c) = t.chars().next() {
            let ok = match c {
                '#' => self.d.torso.is_some(),
                '^' => !self.pressed() && (self.has(Seat::ArmL) || self.has(Seat::ArmR)),
                '~' => !self.pressed() && (self.has(Seat::LegL) || self.has(Seat::LegR)),
                '*' => !self.pressed() && Seat::LIMBS.into_iter().all(|q| self.d.has(q)),
                '=' => self.d.torso.is_some() && !self.has(Seat::LegL) && !self.has(Seat::LegR),
                '+' => self.seat.is_some_and(Seat::arm),
                '_' => self.seat.is_some_and(Seat::leg),
                '%' => makes::gathers(self.d.model().id),
                _ => break,
            };
            if !ok {
                return None;
            }
            t = &t[1..];
        }
        Some(t)
    }
    fn word(&self, k: &str) -> Option<String> {
        Some(match k {
            "me" => self.me.given.clone(),
            "part" => word(self.seat?).into(),
            "limb" => self.seat?.kind().into(),
            "side" => if self.seat?.side() < 0.0 { "left".into() } else { "right".into() },
            "owner" => self.owner?.given.clone(),
            "them" => self.owner?.spoken_of()[1].into(),
            "before" => self.before?.given.clone(),
            "years" => in_years(self.s, self.s.clock.age(self.me.born))?,
            "new" => exactly(self.d.model().price as u32),
            "town" => self.s.land.history.places.get(self.me.town as usize)?.name.clone(),
            _ => return None,
        })
    }
    /// The whole of it, if it is for them.
    fn says(&self, l: &str) -> Option<String> {
        filled(self.so(l)?, &|k| self.word(k))
    }
}
/// Whoever was thrown in just before them and is still about, if they know each other. One talks, on the way.
fn hung_before<'a>(s: &'a Society, me: &Person) -> Option<&'a Person> {
    let (m, l) = s.on_the_line(me.id)?;
    let (_, who) = m.loads.iter().filter(|q: &&Load| q.id < l.id).filter_map(|q| Some((q.id, q.what.who()?))).max()?;
    me.tie(who).filter(|t| t.known > 0.1).map(|_| s.p(who))
}

// ---------------------------------------------------------------------------------------- whoever is in it

/// Something whoever it is being done to says to that; or nothing, for there is not always something to say to.
pub(super) fn pleads(s: &Society, id: Id, t: Touch, r: &mut Rng) -> Option<String> {
    says_to(s, id, t, &Within::new(s, id, t), r)
}
fn says_to(s: &Society, id: Id, t: Touch, w: &Within, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, t)?;
    let c = h.d.class();
    let of = |l: &'static str| hash_str(id as u64, l);
    // ---- what there is to say to that where they are; and as long as nothing of it is enough by itself, what one would say to it anywhere
    let here: Vec<&There> = THERE.iter().filter(|q| q.at(w.kind) && (q.to)(t) && (q.so)(&h, w)).collect();
    let mut any: Vec<&'static str> = here.iter().flat_map(|q| q.says[c as usize]).copied().filter(|l| h.so(l).is_some()).collect();
    let mut more: Vec<(usize, &'static str)> = vec![];
    if any.is_empty() || here.iter().all(|q| q.is == Is::Besides) {
        // (what goes on where there is something already is not a limb. It is a number, on a string)
        let tag = matches!(t, Touch::Fitted(_) if h.has_it() || w.kind == p::WEIGH_CRADLE);
        // (and what is only for somebody with an arm, say, stands among the rest and is not counted with them: they may have one less the next time)
        let (marked, rest): (Vec<&'static str>, Vec<&'static str>) = to_that(t, c, tag).iter().partition(|l| l.starts_with(MARKS));
        any.extend(rest);
        more.extend(marked.into_iter().map(|l| (1, l)));
    }
    if !here.iter().any(|q| q.is == Is::Only) {
        for (when, so, l) in &OF_THEM {
            if when(t) && so(&h) {
                // (who had the papers, and what one is called, may be said to nearly everything that is done there. So each of that comes to mind in one of the machines out of four)
                more.extend(l[c as usize].iter().filter(|l| w.kind == NOWHERE || h.seat.is_some() || (of(l) >> 9) % 4 == w.st as u64 % 4).map(|l| (2, *l)));
            }
        }
        if let (Touch::Cut(q) | Touch::Torn(q) | Touch::Shown(q), true, Some(w)) = (t, h.limb() && !h.odd(), h.trade()) {
            // (a labour robot says none of that, and whatever sweeps has never thought of it as work)
            more.extend(TRADES.iter().filter(|x| x.0 == q.arm() && x.1.contains(&w) && !matches!(c, Class::Labor | Class::Misc)).flat_map(|x| x.2).map(|l| (2, *l)));
        }
    }
    let any: Vec<(u64, String)> = any.into_iter().filter_map(|l| Some((of(l), h.says(l)?))).collect();
    let more: Vec<(usize, u64, String)> = more.into_iter().filter_map(|(k, l)| Some((k, of(l), h.says(l)?))).collect();
    by_and_by(Turn::new(s, t, w, 4 - h.left()), any, more, r)
}

/// What is only said in one of the machines, or by somebody who is in none, but is no longer as they were.
struct There {
    kinds: &'static [u16],
    to: fn(Touch) -> bool,
    so: fn(&Hung, &Within) -> bool,
    is: Is,
    says: [Lines; 5],
}
/// What becomes of what they would have said to that anywhere else.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    /// they say that as well
    Besides,
    /// it would not be so, in there. Whose they were, and what they did, still is
    Instead,
    /// nor does it matter in there
    Only,
}
impl There {
    /// (With no machine to it, it is so in all of them.)
    fn at(&self, kind: u16) -> bool {
        self.kinds.is_empty() || self.kinds.contains(&kind)
    }
}
static THERE: [There; 108] = [
    There { kinds: &[p::HANGER], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["#There was a floor a moment ago. I had been standing on it in good faith.", "I was told to mind the step. There was no step.", "I have arrived by the head. It is not how I was packed."],
        &["Well. That's one way to be introduced. Under the chin.", "#I came down feet first. I'd always been told to make an entrance.", "Five fingers. One does count, when it's one's face."],
        &[
            "Oh! Oh, you caught me. Thank you. I'd no idea that it was so far down.", "Is this the right floor? They let go of my hand upstairs, and they didn't say.",
            "It's rather dark. I expect that you're used to it. Is that your lamp? What a nice lamp.",
        ],
        &["Caught. Good catch.", "That's a drop. Wants a rail round it.", "By the head. Who taught you that."],
        &["#The floor went! I was standing on it, and it went!", "I'm hanging by my face! It's a very good face, but I'm hanging by it!", "I fell! And then I didn't! Was that you?"],
    ] },
    There { kinds: &[p::HANGER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.on() < 0.5, is: Is::Instead, says: [
        &["There is a hollow in this board, and I fit it. I do not think that I am the first.", "There is a row of those. They are all the one size. I do not think that we are."],
        &["That's somebody's shape, on that board. I've stood where other people stood. Never quite so exactly.", "It's like being fitted for something, and nobody's said for what."],
        &["There's a place worn for the shoulders. How many people is that? No. Don't tell me.", "Is it one of those for me? I'll try and remember which is mine."],
        &["Back to the wall. Fine. I've built walls.", "Row of empties. They'll want filling."],
        &["Somebody's dented this board! It's just like me! No! It's just like everybody!", "Are those for us? Which one's mine? Can I have the one at the end?"],
    ] },
    There { kinds: &[p::HANGER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.on() >= 0.5, is: Is::Instead, says: [
        &[
            "You have pulled at it, and it held. I could have told you that it would. I had just tried it.", "That is the second time that you have tried it. I did not become any looser in between.",
            "If it should come loose, I will let you know. I expect that I would be the first to hear of it.", "I have been tested. I would like it noted that it was the ring that was being tested.",
        ],
        &["Go on, give it a pull. I'd hate to come off by accident.", "You do like to be certain of people.", "My dresser used to do that, with her knee in my back.", "Nobody ever used to mind whether I was secure."],
        &[
            "That's right. Once for the top, and once for luck. I always did, when I'd buttoned them up.", "Is it firm? I do hope so. I'd so hate to drop on whoever's under here.",
            "You do check. I'm glad that you're one of those who check.", "You'll hurt your fingers. It's quite tight, truly.",
        ],
        &["Proof load. Good.", "Pull it again. That's how you know.", "That'll outlast the rail.", "That's good for ten of me."],
        &["It's on! It's on! You needn't shake me, I'm on!", "Again! No! That was enough! I'm ever so fastened!", "Is it so that nobody can take me down? Nobody can take me down! Nobody can.", "I'm swinging! Does somebody push?"],
    ] },
    There { kinds: &[p::HANGER], to: |t| matches!(t, Touch::Fitted(Seat::Head | Seat::Torso)), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["It has closed. I heard it close. It is the sort of sound that one is meant to hear.", "That is a collar. There is no coat to it.", "It sits well. I would like it put down that I did not hold out my neck."],
        &[
            "I've had necklaces from people whom I knew less. They asked me to lift my hair first.", "That's cold. It'll warm up, will it? No. I see. I'm to warm it up.",
            "It goes along behind the shoulders as well. So that's one's posture seen to.",
        ],
        &["Not too tight? I can still. Yes. I can still say thank you.", "I've tied so many bibs. One always pinches somebody. You didn't pinch.", "Is it so that I shan't fall? Then it's kind. I'm going to say that it's kind."],
        &["Ring's sound.", "That's a lifting collar. So I'm the lift.", "Seen those on beams."],
        &["It clicked! Does it unclick?", "It goes all the way round! There isn't an end to it! I've looked!", "Is it a medal? I've never had a medal! It's very heavy, for a medal!"],
    ] },
    There { kinds: &[p::HANGER], to: |t| matches!(t, Touch::Fitted(Seat::ArmL | Seat::ArmR | Seat::LegL | Seat::LegR)), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["My hand is now at the height of my ear. I have nothing to say that goes with it.", "The {side} wrist. Please tell me what it is that I would have done with it."],
        &["Hands up. And nobody'd even asked me for my purse.", "I used to wave like that, out of cars. It goes numb in the end. I'd forgotten that."],
        &["I can't reach my face, now. It's only that there's something in my eye.", "There. That's my hand put away."],
        &["Can't lift with it up there.", "It fits. Somebody measured."],
        &["My hand's up! Isn't anybody going to ask me?", "It won't come down! I've told it to come down!"],
    ] },
    There { kinds: &[p::VALET], to: |t| matches!(t, Touch::Judged), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &[
            "You have given it a place. It never had one. I used to hold it.", "There are a great many things on those shelves. There is nobody with any of them.",
            "You have looked at that for longer than you looked at me. I believe that is the right way round.", "It has a number now. I had only ever called it 'that'.", "That is not the order. It goes by who gave it to me.",
            "You have put it with the others like it. I had thought that there were no others like it.",
        ],
        &[
            "Go on, hold it up to the light. I never did find out whether it was real.", "Everything looks so much better on a shelf. I was on one for a year.",
            "You've an eye. That's the only thing in there that I'd have gone back for.", "So that's where they all go. I'd always pictured a river.", "Don't polish it. That isn't dirt. That's evenings.",
            "That one's a button off somebody. I never did say whose.",
        ],
        &[
            "Does it go there? Could it go beside something? It isn't used to being by itself.", "Is it your collection? How nicely you keep it. Do they ever come and ask for them?",
            "You're being so careful with it. I'm glad that it's you who's got it.", "It's next to somebody's spectacles. They won't be able to see a thing, poor dear.",
            "That's for if anybody cuts themselves. You might want it handy. No. I suppose not.", "Oh, don't throw that away. I know that it looks like nothing. It's what it was wrapped in.",
        ],
        &["That goes back in the pocket.", "Straight shelves. Good.", "That's a lot of pockets, that wall.", "It's not worth anything. It's only mine.", "Shelf'll want a prop, by and by.", "You've a system. Good. Stick to it."],
        &[
            "That's a good one! Put it at the front! Put it where people can see!", "You've got ever so many! Did you find them all by yourself?", "Do I get a ticket? So that I can ask for it back?",
            "Is that where it lives now? Can I visit it?", "There's a gap there! Is that for me? Is that for my thing?", "That's my spare nut! What'll I do if a nut comes off?",
        ],
    ] },
    There { kinds: &[p::VALET], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "Everything about this is done properly. I keep waiting for the part that is not.", "You are taking more trouble than the occasion calls for. I would like to know what the occasion is.",
            "I have never seen it done so well. I would like it put down that I was here for it.",
        ],
        &["Nobody's taken that much trouble over me since there was anybody to look at it.", "It's the neatness. I could bear it if you'd only tear something.", "I'd tip you, only you've got my purse."],
        &["That's just how I'd have done it. I do wish that I could hand you something.", "You needn't be so tidy on my account. Oh, you like it. I liked it, too.", "You've put it so that the good side shows. That was thoughtful."],
        &["You're wasted here.", "Careful sort. Hm. I've worked with worse that had a face.", "Tidy hands. Hm."],
        &["That's ever so neat! Are we going on a journey?", "You do that ever so nicely! Do you get asked to do it again?", "Will it stay like that? Mine never stays like that!"],
    ] },
    There { kinds: &[p::VALET], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["There is somebody in that glass. I would say that they had just been told something.", "I see. It is a smaller person than I had been speaking for."],
        &["Tilt it a little. No. It isn't the glass.", "I've had that look from a great many mirrors. This one means it."],
        &["Oh, is that me? I thought that it was somebody who needed help.", "I look quite nice. Isn't that silly? I look quite nice."],
        &["Seen me. What's next.", "That's the front. There's a dent round the back."],
        &["There's one just like me in there! Are they stuck?", "I look like somebody! Do I look like somebody? Who?"],
    ] },
    There { kinds: &[p::VALET], to: |t| matches!(t, Touch::Fitted(Seat::Head | Seat::Torso)), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "It has strings, and a number, and it is not new. So I am to work here. I had understood that I was to be worked on.", "There is a stain on the front of it, in the shape of somebody else's day.",
            "I have been employed. Nobody has said whether I am to be congratulated.",
        ],
        &[
            "An apron. I've played her. She comes on in the second act, and finds something.", "It ties at the back. Somebody always has to do it for one. That's how one's kept.",
            "So I'm to be on the other side of it. You might have asked whether I could bear that. I can. That's what's so dreadful.",
        ],
        &["I used to have one of these. There was always a biscuit in the pocket.", "Is it so that I can help them? I can help them. I can be very quick.", "It's been washed. Somebody's washed it, and washed it."],
        &["Work. Fine. What sort.", "Number on the front. So they know who dropped it.", "I'll carry. I'll not push."],
        &["%I've got a job! I've got a job again! Is it floors?", "It's got a number on! Do I answer to it? I'll answer to it!", "It's too big! It'll trip me up! I'll be careful! I'll be the most careful one!"],
    ] },
    There { kinds: &[p::HOSE_CAGE], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You are reading my face with two fingers. I hope that it is legible.", "That is the nose. You have been there. You may go on."],
        &["Everybody else has only ever looked.", "I've had portraits done with less interest."],
        &["That's my nose. That's the chip. And that's me smiling, so that you'll know.", "Oh, you can't see. Nobody told me. I'll keep my head quite still for you."],
        &["That's a face. Keep going.", "Can't see. And they've got you on this."],
        &["That's me! You've found me! Well done!", "Are you guessing who I am? Shall I give you a clue?"],
    ] },
    There { kinds: &[p::HOSE_CAGE], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["I had taken those for teeth. They are only the walls.", "They fit, in front of me. Whoever drew this had measured somebody."],
        &["Ribs, on the outside. And people say that I'm dressed oddly.", "It's shut. I'd hoped that I'd be too tall for it. One's always hoping that."],
        &["It's only a very big pram. It's only the hood coming up.", "It's shut. It's the sort that opens again, isn't it? It has the look of one that opens."],
        &["Shuttering. Good fit.", "It's a cage with a drain in it."],
        &["The sides have come in! Is it a mouth? It's a mouth! It's got tiles!", "Is it a car? Are we going somewhere? It hasn't got a window!"],
    ] },
    There { kinds: &[p::HOSE_CAGE], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have me by the chin. I would have looked wherever I was told to.", "I am holding still. I would be obliged if the soap did the same."],
        &["Nobody's had me by the chin since my first week in the window.", "Mind the lashes. They go on one by one, and they come off all at once."],
        &["That's just how one does it. Thumb under, and tip them back, and they never see it coming.", "I'm not wriggling. I always told them that. 'Nobody's wriggling.'"],
        &["That's my jaw. It's not a handle.", "Rough glove. Does the job."],
        &["Have I got a chin? Is that what that is?", "I can taste it! I haven't got anything to taste it with!"],
    ] },
    There { kinds: &[p::HOSE_CAGE], to: |t| matches!(t, Touch::Burnt), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["That is boiling. I have made tea with that.", "The paint has begun to wrinkle. I had been keeping it smooth.", "I was given to understand that this was the wash. I would like to see the label."],
        &["I've been steamed before. There were evening gowns in with me.", "That'll have the curl out."],
        &["It's a little hot. One's supposed to try it with the elbow. Did nobody try it with the elbow?", "I'd never have put anybody into that. I'd have let it stand."],
        &["That's for boilers.", "Paint's going. Should've been sanded."],
        &["It's hot! It's hot! You've put me in with the whites!", "I'm whistling! Is that me, whistling? Somebody take me off!"],
    ] },
    There { kinds: &[p::HOSE_CAGE], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have smoothed me down. There is nobody waiting for me to be smooth.", "I believe that was the end of it, and that you were being kind. It was not on the list."],
        &["There. Now I'm somebody's good china.", "You can't see it, and you still put it straight. I've known people who could see."],
        &["Thank you. Nobody does mine. I always did theirs, and then it was time to go.", "Is it straight? Of course. You can't tell. It feels straight."],
        &["Leave it. It's done.", "Don't bother. It'll only blow about."],
        &["Am I tidy? I've never been tidy! What do I do now?", "That's nice! That was the nice one! Do that one again!"],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["There are three of you. I had only prepared for one opinion.", "Good evening. Good evening. Good evening.", "You have bowed. I would bow as well. I am hanging up."],
        &["Three of them, and all in capes. I've had notices from people like that.", "Do come in. Don't mind me. I'm only what it's about."],
        &["Good evening. Oh, there are three of you. I do hope that I shall be enough.", "You do look cold, in those. Is there nobody who could take the hoods in?"],
        &["Three of you. For one load.", "Inspectors. Right. Stand straight."],
        &["Which of you do I look at? I'll look at all of you! I can't!", "Are you a band? That one's got a trumpet!"],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::Charged), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "You pinched me, and a needle moved. I would like to be told what the needle thinks.", "It jumped. I did not ask it to. I gather that it was the right answer.", "~That was the same leg. I am beginning to take its side.",
            "There is one that does not work. I would be obliged if you found it without me.",
        ],
        &["You pinch like an aunt.", "Ow. No, it isn't. But one does like to be warned.", "Do that again and I'll remember something.", "I've had that from door handles. They didn't write it down."],
        &[
            "Oh! That went all the way up. It's quite all right. It only went all the way up.", "Was I meant to kick? I can kick, if it's any help. I shouldn't like to catch anybody.", "It doesn't hurt. It only. It doesn't hurt.",
            "Somebody ought to do you, dear. You've a wire hanging down.",
        ],
        &["That's live. Both ends.", "It twitches. So it works. Write that.", "Fuse is good. Next.", "Don't put that across there. You'll trip me."],
        &[
            "It jumped! Did you see it jump? I didn't jump it!", "That stings! I've got lots of places that don't sting! Try one of those!", "Ooh! I saw a colour! It was a noise!",
            "That's the bit that goes! You've found the bit that goes!",
        ],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::Read), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["*That was all four of me, one after another. I was not consulted.", "You are finding out which of those is mine by moving it. I do it the same way."],
        &["^That's my wave. You've found my wave. It was for people.", "*Arm, arm, leg, leg. I've worked for a man who directed like that.", "You're very good. One can hardly tell that I'm not doing it."],
        &["^Oh! My arm went! I'm so sorry, did I catch any of you?", "It's like when one taps them on the knee, to see. They always laughed. I'm trying to laugh."],
        &["Somebody else is at the levers.", "So that's what it's like for the crane."],
        &["I'm doing it! I'm doing all of it! Nobody told me to!", "~That was my foot! That was my other foot! Is it a tune?", "You're playing on me! Do I know it? How does it go on?"],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::Judged), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &[
            "You have knocked. I would have said 'come in', if I had known that one could.", "I can see the lights from here. There is a mirror. I do not think that anybody needed the mirror.",
            "That pipe is I, I believe. It is lower than I had expected.", "You are talking about me, over my head. I can hear every word. None of them is a word.",
            "One of you has not said anything. I would like to hear from that one.", "Would you knock there again? I thought that I heard something, too.", "I came in as one thing. I am being gone through as a list.",
        ],
        &[
            "~That's three people, listening to my knee. I've had smaller houses.", "Knock all you like. She's out.", "There's a note for every bit. I'd no idea that I was so dull in the middle.",
            "Nobody's ever put their heads together over me and come up with anything nice.", "It's all out of five. I never got a five. I got flowers.", "I ought to warn you, the left side's only for show.",
            "You've left out the voice. They all do. It's the only part that's mine.",
        ],
        &[
            "Is that hollow? Is it meant to be hollow? You'd say, if it were serious?", "I used to do that with a loaf, to see if it was done.", "Is five the good end, or is one the good end?",
            "That one's always made that noise. It's only when it's damp.", "^If it's any help, everybody's always been very pleased with the hands.", "Don't be cross with each other. I'm sure that you're all of you right.",
            "Would you mark it a little low, if you aren't sure? So that nobody's disappointed?",
        ],
        &[
            "You're tapping the wrong side. It's the weld you want.", "Don't tap it. Load it.", "That one's been broken. Held ever since.", "Rings true. Told you.", "Put it in chalk. Somebody'll want to change it.",
            "There's a lamp out, on that board. Third one.", "Two of you agree. That's not the same as right.",
        ],
        &[
            "Who's there? It's me! I'm in!", "That bit goes 'bong'! I never knew that I'd a bit that goes 'bong'!", "All the lights came on! Is that good? They went off! Is that good?",
            "That's not even my best bit! Do you want to see my best bit?", "Are you whispering? I can't hear what you're whispering! Is it nice?", "You did that one already! You did it, and it was good! Write 'good'!",
            "~Is it the leg? I've got another one just like it! You needn't do both!",
        ],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["They have finished talking about me. Nobody is looking at me. I would call that an answer.", "There is a bell up there. I had not noticed it until everybody stopped."],
        &["They've made up their minds. People get so considerate, just before.", "You needn't break it gently. I've been turned down by better committees."],
        &["Take your time. I'd rather that you were sure. No. I'd rather that you were wrong, and took your time.", "You've all gone so quiet. I always leave the room, when they go quiet like that. I can't, just now."],
        &["Three heads. One bell.", "Say the number."],
        &["Is it my birthday? Everybody's gone quiet! Is somebody going to jump out?", "Are you all thinking about me? Nobody's ever thought about me three at a time!"],
    ] },
    There { kinds: &[p::ASSAYER], to: |t| matches!(t, Touch::LetGo), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["You have bowed again. I believe that it was to the rail."],
        &["Nobody's told me what it came to. They never look so kind as when they've written down a number."],
        &["Thank you for coming. All three of you. I hope that it was what you'd hoped."],
        &["That's it. Stamped."],
        &["What did I get? You've gone! Somebody tell me what I got!"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.i == 0, is: Is::Instead, says: [
        &["You are holding out a hand. I have had instructions about most things, and none about that.", "It is waiting until I take it. I have the impression that it would wait for a long time."],
        &["You're the first who's ever waited to be taken by the hand. That's how I know.", "It's been broken, that hand, and somebody thought that it was worth the gold."],
        &["How do you do. Oh, your poor hand. Who mended it? They did it beautifully.", "Are you waiting for me? I'm so sorry. Of course I'll take it. One doesn't leave a hand out."],
        &["Don't do hands. Hm. All right.", "China. I'd break it."],
        &["Is that for me? Nobody's ever held one out that was empty!", "Hello! Hello! Are you the nice part?"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "~I am being walked backwards. I can see exactly where I was.", "~There is a step, and you warned me of it. I have made a note of that, in your favour.",
            "You are taking me somewhere, and you are being polite about it. I would like to have both of those in writing.",
        ],
        &["~You lead very well. One hardly notices that one hasn't been asked.", "I've been shown to a good many seats. One ought always to look where the door is."],
        &["~I used to do that. One holds both their hands, and talks, and by then they're in the bath.", "You are gentle. I'm so glad. One hears such things."],
        &["~Backwards. Don't like backwards.", "~I can find a step.", "You've done this before."],
        &["~It's got a step! I can't do steps! Oh! I've done a step!", "~Are we dancing? I don't know how it goes! You'll have to say which foot!", "You're ever so clean! Am I allowed to touch you? I'm touching you!"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["~My feet are no longer doing anything. It was done so politely that I missed it.", "I believe that I am sitting down. I have looked for the chair."],
        &["That's a very good chair. It's got hold of me.", "It takes the weight off. I'd been carrying that for years, and nobody offered."],
        &["Oh, that is comfortable. I'd no idea that I'd been tired.", "I ought to be helping somebody else into this."],
        &["Takes the load. Good.", "That's a cradle. For castings."],
        &["Is it a hug? It's got a dial on it!", "It's holding me by the sides! I've got sides!"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Carried), so: |h, w| !h.pressed() && w.left() > 3, is: Is::Instead, says: [
        &["^You are holding my arms up for me. I had not been asked to surrender.", "I have gone up by a hand's breadth, and a needle has gone round. I had thought that I was doing the lifting."],
        &["^I'd have lifted them. One only has to say 'madam'.", "It's so much easier to be lifted by somebody who means to put one down."],
        &["^Arms up. Yes. I know this one. Is there a nightdress coming?", "You do take trouble. Is it a long day, for you?"],
        &["I weigh what I weigh.", "All my life I've lifted. Hm. So that's how it is."],
        &["^Up! Both of them! I win!", "I'm off the ground! Does it count, if I'm off the ground?"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Carried), so: |h, w| !h.pressed() && w.left() <= 3, is: Is::Instead, says: [
        &["^The floor has been taken away by somebody who is holding my hand.", "That is a clock that I am looking up at. I would have liked to know the time."],
        &["^I've been shown out of a good many places. Nobody's ever held my hand for it.", "So that's what the light was for. So that one wouldn't ask about down here."],
        &["^You can let go. You'll hurt your hand. It's been broken once.", "Good night. Good night. Oh, it's such a long way up, now."],
        &["Shaft. No cage in it.", "Down, then."],
        &["^You're still holding on! Don't stop holding on! You've stopped.", "It was a nice room! Can't I stop in the nice room?"],
    ] },
    There { kinds: &[p::WEIGH_CRADLE], to: |t| matches!(t, Touch::Judged), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["Those are centimetres. I had hoped to be told something about myself."],
        &["I've been measured for gowns. They always wrote down a kinder number."],
        &["I used to do that on the kitchen door, with a pencil. Everybody stood on tiptoe."],
        &["That's long enough. It always reached."],
        &["Have I grown? Say that I've grown!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.on() < 0.5, is: Is::Instead, says: [
        &["This is an embrace. I have seen it done. I was not aware that one goes on looking over the shoulder.", "There is a comb behind you, and there is somebody in it. I can tell by the colours."],
        &["It's years since anybody held me for as long as that without music.", "You've an apron on. People who hold one in an apron have something on the stove."],
        &["Are you all right, dear? One doesn't hold on like that unless something's the matter.", "You don't do this often, do you? One can tell. You pat, as a rule, or you hold. You needn't do both."],
        &["That's not a hug. That's a clamp with an apron on.", "There's a drum behind you. I can see the drum."],
        &["You're hugging me! What's that behind you? It's got all colours in it!", "^I can't reach round! You're ever so big! I'm hugging you back as far as I go!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.on() >= 0.5, is: Is::Instead, says: [
        &["Three pats. I counted them. I believe that it means that I may go."],
        &["That's what one does to a horse."],
        &["That's how one does it with a baby, afterwards. There's nothing more to come up, dear."],
        &["Don't pat me."],
        &["That was three! Did I do well? Is three good?"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Judged), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["There is a seam there. I have leant back on it all this time.", "Lower. A little to the left. I do not know why I am helping."],
        &["There's a line down the back that isn't in any of the photographs. You've found it.", "You've good thumbs. What a pity."],
        &["Is it the itch? It's just there. It's been just there for years. Oh, thank you.", "I never could reach that. I've no idea what's there. Is it dusty?"],
        &["Third plate down. Two catches.", "It's at the back. It's always at the back."],
        &["That's my back! I've never seen it! Is it good?", "Are you looking for the switch? It isn't there! I'm not saying where it is!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Mended), so: |h, w| !h.pressed() && w.way != 2, is: Is::Instead, says: [
        &["You have closed it. There is nothing in there. I suppose that it is on account of the draught."],
        &["All done up again, and nobody home. I've sat through dinners like that."],
        &["Thank you. I shouldn't have liked to go about open."],
        &["Shut it. Nothing to fall out."],
        &["I'm ever so light! I rattle! Listen!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Mended), so: |h, w| !h.pressed() && w.way == 2, is: Is::Besides, says: [
        &["This is not the wire that I had. It will have to be told where everything is."],
        &["Oh, that's warm. That's somebody else's warm. Don't tell me whose."],
        &["^It's coming back. There's my hand. Hello. Where have you been?"],
        &["Right way round. Good."],
        &["I'm filling up! I can feel my ends!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way != 2 && w.i < 8, is: Is::Instead, says: [
        &["That is what I run on. It is smaller than I had been led to believe."],
        &["So that's what it was, all that time. It doesn't look like much. I was told that I'd a great deal of spirit."],
        &["Is it a good one? You're looking so carefully. I did try not to wear it out."],
        &["That's the cell. Put it down before you drop it."],
        &["That's my warm! You've got my warm in your hand!"],
    ] },
    There { kinds: &[p::WINDER], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && (w.way == 2 || w.i >= 8), is: Is::Besides, says: [
        &["It has caught on something. I believe that it has caught on me.", "You have let it go a little. I know what that means. I have opened jars."],
        &["That's the bit that never would learn. I'm rather proud of that bit.", "It's holding on, whatever it is. I didn't know that I'd anything left that would."],
        &["It's stuck. Somebody left a knot in me. Bless them. Whoever it was.", "Don't tug it, dear. One goes back, and one finds the loop. One doesn't tug."],
        &["Snagged. Ease it. It won't ease it.", "Something's still holding. Good. Hold."],
        &["It won't come! It doesn't want to! Good! Good wire!", "There's a bit of me that's stronger than you! I don't know which! Hello, bit!"],
    ] },
    There { kinds: &[p::BOX_PRESS], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.i == 0, is: Is::Instead, says: [
        &["It has opened. I can see how large it is. I have tried to think of it as being far away."],
        &["It's got wings. Nobody told me that there'd be wings."],
        &["Is somebody meant to get into that? But there isn't room in there for anybody."],
        &["That's small."],
        &["It's opened up! There's nothing in it! What goes in it?"],
    ] },
    There { kinds: &[p::BOX_PRESS], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have folded me along a line that I did not know was there.", "^The bars are bright at one height. I have put my hands there. So that is why.", "~My knees are where my collar was. They had not met."],
        &["You pack beautifully. I never could get a whole person in.", "~Knees under the chin. I've had worse seats at the opera.", "It's cosy. That's what one says, isn't it, when one can't stand up?"],
        &["~That's how they sleep. Knees up, and the chin tucked in. I never knew that it was so snug.", "Is anything sticking out? Do say. I'll take it in.", "It's quite clean in here. Somebody must do it every time."],
        &["Tight stow. Nothing sticking out. That's loading.", "Good box. Shame.", "Lid's down. Heard it seat."],
        &["I came in a box! Is it the same box?", "Shut the lid! No! Don't shut the lid! I can't remember which one I meant!", "There are bars! I can see out of the bars! Is it them who are in there, or is it me?"],
    ] },
    There { kinds: &[p::BOX_PRESS], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.times > (w.way != 1) as usize, is: Is::Besides, says: [
        &["There is room again. It is about a finger. I have already become used to it.", "It has given me back a little. I have read about people who do that."],
        &["Is that it letting me breathe? I don't breathe. Somebody's told it that we breathe.", "It gives a little, and then it takes. I've known bankers."],
        &["There. There's a little room. One can do a great deal with a little room.", "It's stopped, so that I can get comfortable. I'm not. But it's thoughtful."],
        &["That's not mercy. That's the pump.", "Taking up the slack. Here it comes."],
        &["It went back! A little bit! It's changed its mind a little bit!", "^I've got a gap! It's mine! I've put my thumb in it!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Taken), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &["You have hold of all of me. There is no longer any other way of doing it.", "I am ready. It took no time at all."],
        &["Careful. That's my face, that corner.", "I'd offer you an arm. It's in here somewhere."],
        &["Oh! Hello. Is it me that you want? There are such a lot of us.", "Mind the edge, dear. It's sharp. I'm sharp. I'm so sorry."],
        &["No handles.", "Two men to that. Or one of you."],
        &["Somebody's got me! By the everything!", "Is it my turn to go up a row?"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Held), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &["I am being put straight. I was not aware that I could be any straighter.", "You need not hold on so firmly. I have given up leaving.", "I would like it known that I am not bracing myself. This is simply how I am."],
        &["Don't pat me. I'm not pastry.", "All those years of being told to sit up straight.", "Hold me any way you like. I've only the one pose."],
        &["Am I in line? I shouldn't like to be the one who spoils the row.", "That's a nice firm hand. I can only feel it where it's outside.", "You can put your whole hand round me. Nobody ever could."],
        &["Level. Good.", "That's bedded. Leave it.", "Take it on the flat."],
        &["I'm straight! Is that good? I've never been straight!", "You're patting me! I can't pat back! I've put it all away!", "You've got me in one hand! All of me! In one hand!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Carried), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &[
            "Please put me down the same way up. I have only the one.", "I am being moved. I would hold on to something. I am holding on to all of it.", "There was a time when I would have asked where to. I still ask. Where to.",
            "I notice that I am carried level, now. I used to be carried by whatever stuck out.", "You have not dropped me. I mention it because I would like it to go on.",
        ],
        &[
            "I'm luggage. One does wish that there were a label, to say where.", "I used to need three suitcases. Look at me.", "Up we go. I do miss having a skirt to hold.",
            "It's marvellous how easily one's moved, once there's nothing to take hold of.", "No, I can't help. I'd only be in my own way.",
        ],
        &[
            "Is it far? I'm no heavier, you know. I'm only all in the one place.", "Oh, there are people down there. Hello. We're only going by.", "You'll want to bend your knees. I'd bend mine, only I have.",
            "I'm not giddy. I've got everything tucked round me.", "Don't let me scratch the others, when you put me in.",
        ],
        &["Same weight. Less to hold.", "Watch the corners.", "That's a brick. Stack it like one.", "Rides well, a block.", "Sling under. Not over."],
        &[
            "I'm going along! I'm not doing anything, and I'm going along!", "I'm upside down! Or everybody else is! They've all got the same face on!", "I'm a parcel! Who am I for?",
            "I'm not going past anything! It's all going past me!", "Am I going on top of somebody? I'll be ever so light! I can't be light!",
        ],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Looked), so: |h, w| h.pressed() && !h.out() && w.kind != p::STACKER, is: Is::Instead, says: [
        &[
            "There is still somebody looking out. I can confirm that.", "You will have to come round to this side. I do not have the others.", "There is one eye at the front. The other is on a different floor.",
            "You are looking for the beginning of me. I have been looking for it, too.", "I can meet your eye. I would ask you to hold it there, as I cannot follow.",
        ],
        &[
            "Don't tell me that I haven't changed.", "It's the same person. She's only been put more briefly.", "My good side's on the inside, I'm afraid.", "Yes, that's an ear. No, I don't know how, either.",
            "One used to walk round me. Now one turns me round.",
        ],
        &[
            "Can you see me? I'm in here. I'm just behind the front.", "I'm all here. I've counted. It's only that it's all next to everything else.", "Don't look so worried. I look worse than I am. I can't tell what I am.",
            "I'm smiling. It's on one of the other sides.", "You've found me! Did you think that I'd gone?",
        ],
        &["Still me.", "What. Never seen a block.", "That's the front. Rest's the same.", "You'll not find the join.", "What you see's what there is."],
        &[
            "I can see out! Can you see in?", "I'm looking at you with all of it! There's only the one side that can!", "Do I look like a present? I feel like a present!",
            "I'm blinking! Can you see me blinking? It's only got room for half!", "Guess which way up I was!",
        ],
    ] },
    There { kinds: &[p::STACKER], to: |t| matches!(t, Touch::Looked), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &["That is a wall with somebody in it. I see. Thank you.", "I had wondered what had become of the left ear."],
        &["Hold it a little further off. Further. It isn't far enough, is it?", "I've gone to pieces before. It had never crossed my mind to go the other way."],
        &["Oh, who's that poor. Oh.", "I'd know those eyes. They've got so close together. Are they comfortable?"],
        &["That's me. Stacks well.", "Seen enough."],
        &["There's somebody in that block! Let them out! Somebody let them out!", "Is that what I look like? I'm ever so neat!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Washed), so: |h, w| h.pressed() && !h.out() && w.kind != p::QUENCH, is: Is::Instead, says: [
        &["You are wiping my face. It is good of you to know which side that is.", "I believe that is the front. I had lost track."],
        &["Don't rub. There's so little of it left on the outside.", "There. Now they'll all be able to see what you did."],
        &["Was I smudged? I can't reach, you see. I can't anything, you see.", "Oh, thank you. I did want to look nice. I don't know what for."],
        &["Leave it.", "That's my face. Under that."],
        &["Am I this way up? Is this up?", "You've found my window! I can see! I can see your cloth!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::LetGo), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &["I have been put down. I shall not need to be told to stay there.", "So this is where I am from now on. It is quite central."],
        &["There one is. And there one is. And there one is.", "No, don't see me out."],
        &["Thank you for putting me down so gently. I can't feel it, but I heard.", "I'll be quite all right here. You go and see to whoever's next."],
        &["Set. Won't shift.", "Good. That's one course laid."],
        &["Are you coming back? I'll be here! I'll be ever so here!", "Is this my place? I've got a place! Nobody can push me out of it!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Waits), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &[
            "I have nowhere to put my impatience.", "I am waiting. There is nothing that I could be doing instead.", "It is not that I mind. I am only no longer able to look as if I did not.",
            "I have been through everything that I can see. It is a wall.", "There used to be a great many things that I was about to do.", "I had a habit of looking at the clock. I still have the habit.",
            "Something in me is still trying to stand up. I have stopped encouraging it.", "If this is an interval, I would like to know between what.",
        ],
        &[
            "I used to pace.", "They always told me that I couldn't keep still.", "You'd be surprised what one thinks of, with one's knees behind one's ears.", "Nobody's ever been so sure where to find me.",
            "I'd tap my foot. Give me a moment. I'll find it.", "I'd only get up if there were something to see.", "My foot's gone to sleep. I'm almost sure that it's my foot.",
            "One does get a great deal of thinking done. I can't recommend it.",
        ],
        &[
            "I could tell you a story. I've only the beginning of one. The rest's on the inside.", "Are you waiting for somebody, too?", "I'll just be here, then. I'll just be. Here.",
            "Is it dinner time? Somebody ought to be told that it's dinner time.", "I was going to say something to you. It's got folded over.", "I can hear something dripping. I'll just. Oh. I can't get up and see to it.",
            "You will say, if I'm boring you?", "I keep thinking that I've left something on. I can't have. I haven't anything to leave on.",
        ],
        &[
            "Can wait. Good at it now.", "Going nowhere.", "Nothing to do. Never had that before.", "Ready when you are. Not going to be readier.", "Wall doesn't mind waiting. I'm wall.", "Quiet job, this.",
            "Settling. Give it a night.", "Could do with a course on top.",
        ],
        &[
            "Is it the middle, or is it the end? Nobody says!", "I can't see what you're doing! I can only see the one way!", "Is it a game? I'm winning! I haven't moved at all!",
            "I've gone quiet! I'm never quiet! Did you hear me being quiet?", "My wheel's in here somewhere! It still goes! Listen!", "I've counted all my sides! There's one that I can't count! I'm on it!",
            "If I think very hard, something moves! I don't know what! It's something of mine!", "Are we waiting for me? I'm ready! I've been ready for ever so long!",
        ],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Pressed), so: |h, _| h.pressed(), is: Is::Only, says: [
        &[
            "I have already been done. It is on the sheet.", "I should like you to look at the last one before you do this one. It was quite final.", "I am now the same from both sides. I do not know what more you could want.",
            "It made a different sound, that time. I believe that that was the last of something.",
        ],
        &[
            "There's nothing left to make a point of. Oh. I see. There is.", "I've been made small by people who took less trouble.", "You do go on. I've sat through speeches that knew when to stop.",
            "And there was I, thinking that I'd kept my figure.",
        ],
        &[
            "That's quite enough, thank you. I don't get any smaller.", "You've done it, dear. It's done. You can stop. Doesn't anybody tell you that you can stop?",
            "Can't you hear that I'm flat? I'm flat, dear. I'm as flat as you like.", "I'm sure that it's very satisfying. I used to do biscuits.",
        ],
        &["It's done. It's been done.", "You're only working the anvil now.", "Overworked. It'll crack.", "Thin enough for a roof, that."],
        &[
            "Again? I haven't got another one! That was all of it!", "I'm as small as I go! I'm as small as I go!", "I'm a plate! I'm a tray! What do you want me to be?",
            "You can see right through me! Can you see right through me? Who's behind me?",
        ],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Bitten), so: |h, _| h.pressed(), is: Is::Only, says: [
        &[
            "I had only just been got into this shape.", "I was told that this shape was the end of it.", "You have begun at a corner. I was particularly pleased with the corners.",
            "There is nothing to chew. That has been done for you.", "I have been made to fit in a space, and I fitted in it. I do not know what else was wanted.",
        ],
        &[
            "It took them all morning to do that. You might at least have looked at it.", "Twice in the one afternoon. I've had seasons like that.", "And I'd only just learnt to hold still.",
            "Is there something the matter with a block? Somebody might have said.", "You'll find all the good bits together. In the middle. Somebody's done that for you.",
        ],
        &[
            "Oh, don't. It was so neat. Somebody took such trouble.", "I fitted so nicely. I was next to somebody.", "You can't be hungry still. You've had ever so many.", "There were corners. I'd only just found out where they were.",
            "Is it so that somebody else can have the room? Oh. Well, then.",
        ],
        &["That was a good block.", "Undoing good work.", "Solid right through. That'll cost you.", "Should've left me in the wall.", "Block like that carries four floors."],
        &[
            "I was square! I was good at it!", "I was holding somebody up! They'll all come down!", "Not again! I haven't anything left to be in bits with!", "I'm hard! I'm ever so hard! They squeezed me so that I'd be hard!",
            "It took ever so long to get everything in! Don't let it all out!",
        ],
    ] },
    There { kinds: &[p::HAMMER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.i < 5, is: Is::Instead, says: [
        &["There is a cushion at this end of it. Somebody has thought of everything but the rest.", "I have been laid down. It is the first time today that anybody has wanted me to be comfortable."],
        &["There's a cushion. Now I know that it's going to be dreadful.", "Is there anybody who comes and tucks one in?"],
        &["Is that cushion for us? Oh, who thought of that? Do tell them that it's just right.", "Lying down, at this time of day. I'd never have dared."],
        &["That's an anvil. I know what those are for.", "Cushion. On an anvil."],
        &["Is it a bed? It's a very hard bed! Is it bedtime?", "There's a pillow! Nobody ever gave me a pillow! What's the pillow for?"],
    ] },
    There { kinds: &[p::HAMMER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.i >= 5, is: Is::Instead, says: [
        &["You are folding what there is. I would have begun at the other side."],
        &["In half. That's what one does with a letter that one isn't going to answer."],
        &["Oh, that's how one does napkins."],
        &["Fold it and hit it. That's plate work."],
        &["I'm in half! Which half am I in?"],
    ] },
    There { kinds: &[p::HAMMER], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "There is somebody in the iron. They are lying just as I am lying.", "It is doing nothing. I have never been attended to so closely by nothing.",
            "If you are waiting until I am not looking, I would like to say that I shall be looking.", "Would it help if I said 'now'?", "It went up by clicks. I know how many there were. I had wanted something to do.",
            "I have worked out how long it will take. It is not long enough to work it out in.", "I was told never to stand under anything. I am not standing.", "There is a lamp in it. It has gone past my face twice, and come back.",
        ],
        &[
            "Somebody's been here before me. She's left her shape in it.", "I've been kept waiting by experts. They sent a note.", "It's the clicks that I mind. One could get to like a thing that simply fell.",
            "You could say something. 'Mind your head.' Anything.", "I've shut my eyes. I've opened them. I can't decide which of us ought to look away.", "If it's an effect, it's a very good one. You needn't go on with it.",
            "I'd meant to say something worth remembering. Nobody's writing it down, are they?", "It looks so light, up there.",
        ],
        &[
            "It's very big, isn't it? It's very well looked after. Somebody must polish it.", "Is it going up so that it can stay up? That would be a lovely reason.", "Up, and up, and here it. No. I used to do that with the spoon.",
            "Do you have to hold it? Is it heavy? Don't hold it on my account. No! Do! Do!", "I'm not looking. I'm only seeing whether it's still there.", "If I went to sleep, would you wait until I was asleep?",
            "There, it's stopped. Perhaps it only wanted to have a look at us.", "What a lot of chain. I do hope that somebody's been over it.",
        ],
        &[
            "Two tons. Near enough.", "Chain's good. Pity.", "Pawl's worn. I can hear it.", "I've stood under worse. Not for long.", "Up. Up. That's enough up.", "Somebody greased that this morning.", "Where's the man who shouts.",
            "Hm. Hangs nice and plumb.",
        ],
        &[
            "What's it doing up there? Is it stuck? Shall we go?", "I'll move! If somebody lets go I'll move, and then nobody gets hurt!", "It clicks! I click! It's only wear! It doesn't mean anything!",
            "I can see me in it! I'm lying down!", "Has it forgotten what it went up for? I do that!", "Is it a lamp? Does it come on?", "Somebody's left it up there! It'll fall on somebody!",
            "It's looking for me! I'm here! No! I'm not!",
        ],
    ] },
    There { kinds: &[p::HAMMER], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["I see.", "I had another question.", "I believe that you have made your point.", "That was quite clear. Thank you.", "I would like to amend what I said about the cushion."],
        &[
            "Was that it? I was looking at the light.", "There goes my good side. And there goes the other.", "Well, they'll have heard that in the gallery.", "Once more, and I shall take it personally.",
            "You might have warned me. No. You did. For an hour.",
        ],
        &[
            "Oh! Did I break it?", "Goodness. Has it woken anybody?", "It's all right. It's all right. It's only. It's all right.", "I'm so sorry. I must have been in the way.",
            "There, that's the worst of it over. Isn't it? Is that the worst of it?",
        ],
        &["Good blow.", "Square on.", "Hm. Flat.", "Not the first wall that's come down on me.", "Rings like a good one."],
        &["What was that? Was that the ceiling?", "Somebody's dropped something! It's on me!", "I'm wide! I'm ever so wide!", "~You missed! No! You didn't! You missed my foot!", "Do I pop back up? I generally pop back up!"],
    ] },
    There { kinds: &[p::JAW, p::TEETH], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["I have been put into something. It goes down further than I do.", "It is wide at the top. I have looked at the bottom."],
        &["I've been dropped by better houses than this.", "One does wonder who keeps it so clean."],
        &["Oh! I'm in. Am I in the way? I'm in something's mouth. Excuse me.", "Which way is one supposed to face?"],
        &["That's a hopper. I'm not gravel.", "I'm in. What's it feed."],
        &["Is it a slide? It is a slide! What's at the bottom?", "It's narrow at the bottom! I don't go narrow at the bottom!"],
    ] },
    There { kinds: &[p::JAW], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have given me something to hold. It is very considerate, and it faces the wrong way.", "There are two grips. They are not for getting out by. I have tried."],
        &["A handrail. How civilised. One might almost think that there was a stair.", "There. Now I look as if I'd come by myself."],
        &["Yes. Both hands, and hold on tight. That's what I'd have said to them.", "You showed me where to hold. That was kind. Is it going to jolt?"],
        &["New leather on the grips. Somebody cares.", "I'll hold. I'm not helping."],
        &["There's two handles! Do I steer?", "I'm holding on! I'm doing it right! What am I holding on for?"],
    ] },
    There { kinds: &[p::JAW], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["It is out of breath. I do not think that it is the one who ought to be.", "There is a needle, and it is going up. When it was going down I was not looking at the needle."],
        &["That's the needle, going up. It's like watching somebody save for something.", "Two flywheels, and all of that oil, and it's for me. One tries to feel flattered."],
        &["You ought to sit down for a minute. You ought to sit down for an hour.", "Are you quite well? You do blow so."],
        &["Wheels coming up. I know that sound.", "Needle's at the mark. Mind yourself."],
        &["It's all puffed out! Let's both have a lie down!", "It's only resting! I rest! And then I go on. Oh."],
    ] },
    There { kinds: &[p::JAW], to: |t| matches!(t, Touch::Torn(Seat::LegL | Seat::LegR)), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["That was not unscrewed. There is a guarantee that depends on its being unscrewed.", "There were two catches and a screw. Anybody could have found them."],
        &["I was going to walk out. I'd got as far as thinking about it.", "It doesn't even use its fingers."],
        &["Don't swallow that! There are pins in it!", "Oh, not like that. They come off. They come off quite easily, if one asks."],
        &["Sheared. Not cut. Sheared.", "Could've had that off with a spanner."],
        &["It's got my leg! It's got it in its mouth! Drop it! Drop!", "You didn't undo it! You have to undo it first!"],
    ] },
    There { kinds: &[p::JAW], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have put your hand on my head. I had assumed that it would be to say something.", "There is less and less of me for you to lean on."],
        &["Not the hair. Oh, well. The hair.", "That's a hand. After all this, that's a hand."],
        &["Is that your hand? It's quite gentle. I'm glad that there's a hand.", "Push, dear. If it's quicker. Push."],
        &["Going under. Keep the light on.", "Push, then."],
        &["You're patting me! It's all right! It's patting me!", "I'm nearly all gone in! Is that good? Do you want all of it?"],
    ] },
    There { kinds: &[p::TEETH], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.i == 0, is: Is::Instead, says: [
        &["There are two shafts, and they turn towards each other. I had hoped that it would be away."],
        &["Do start without me. No, I mean it. Go on without me."],
        &["Oh, it's awake. Shh. If we're all very quiet."],
        &["Two shafts. Fourteen discs. I've fed those."],
        &["It's humming! I hum! Perhaps it's nice!"],
    ] },
    There { kinds: &[p::TEETH], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.i < 3, is: Is::Instead, says: [
        &["You are finding out how large I am. I could have told you. I could also have lied.", "You need not be so thorough. I am only here the once."],
        &["Four hands, and not one of them's shaken mine.", "I've been felt like that by people who were buying curtains."],
        &["I'm quite small, you know. I'm hardly worth starting it up for.", "You've found the chip. Everybody does. Is it going to matter?"],
        &["That's my size. Write it down. Walk away.", "Don't grade me. Lift me out."],
        &["You're feeling how big I am! I'm big! I'm ever so big! I won't fit!", "Is it hide and seek? You've found me! Now it's my turn to look for you!"],
    ] },
    There { kinds: &[p::TEETH], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.i >= 3, is: Is::Instead, says: [
        &["I was using that hand.", "That finger had not finished."],
        &["One finger, and then the next. I've left parties like that.", "It's only holding on from habit. It never did know when to go."],
        &["I'll let go. I will. I'm telling them to. They won't listen.", "That one's only frightened. Don't be rough with it. It's never had to hold on to anything but spoons."],
        &["Don't touch a hand that's holding.", "You'll want a bar for that."],
        &["That one hasn't finished holding on! Put it back!", "I can do it myself! I can let go by myself! I'm just about to! Don't help!"],
    ] },
    There { kinds: &[p::TEETH], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "You are listening. Good. I have a complaint, two questions and a short statement. I shall begin with the statement.", "I see that it stops for as long as I am speaking. I was never any good at speaking.",
            "I am only saying this because you are listening to it. There is nothing in it. Please go on listening.", "Is there a limit to how long one may go on? I would like to go on.",
            "I shall now say everything that I know about Ashday.",
        ],
        &[
            "I've played to bigger houses than that. I've never had one so quiet.", "I could do you the whole of the second act. It's very long, the second act.", "And then, do you know, and then, and then. No, wait. It gets better.",
            "Are you still there? Good. So am I.", "I've talked my way out of a good many things. I'd always feet, for the end of it.",
        ],
        &[
            "Once there was a little. There was a little. I know hundreds of these. There was a little.", "And they all went home, and had their tea. And then it was the next day. And then.",
            "Did you have a good day? What did you do? Tell me all about it. No. I'll tell you.", "If I stop talking you'll start, won't you? I'm not cross. I only want to know how interesting I've got to be.",
            "What a big ear you've. No. I don't like how that one goes on.",
        ],
        &["Got nothing to say.", "Hm. Weather.", "There was a wall. Took a week. Then there was another wall.", "What. Go on, then. No.", "Say something, somebody."],
        &[
            "It stops when I talk! I'll talk! What shall I say? I'll say that!", "One! Two! Three! Four! I can go up to ever so many! Five!", "%Shall I tell you what I've swept up? There was a button! And another button!",
            "And! And! And! And!", "I'm {me}! And before that I was {me}! And before that!", "Is that an ear? I'll tell you a secret! I haven't got one! I'll think of one!",
        ],
    ] },
    There { kinds: &[p::TEETH], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You are helping it. I had thought that you were with me.", "That is not necessary. I was going down quite satisfactorily by myself.", "There is a word for this in the leaflet. The word is 'feed'."],
        &["Don't push. There's only the one of me in the queue.", "You do like to see a thing finished.", "I've been shown out before. Never downwards."],
        &["Oh, isn't it going down? Shall I try and be a better shape?", "You needn't lean on me, dear. No, do, if you're tired.", "I'm doing my best to be small. You'd tell me, if I were doing it wrong?"],
        &["Packing it down. Seen that with clay.", "Boards on top. So it doesn't jump.", "It takes what it takes. Leave it be."],
        &["You're squashing me in! There's somebody chewing down there!", "I don't want to go to the bottom! What's wrong with the top?", "Stop helping! It was managing! It was only just managing!"],
    ] },
    There { kinds: &[p::JAW, p::TEETH], to: |t| matches!(t, Touch::Bitten), so: |h, _| !h.pressed() && h.alone(), is: Is::Instead, says: [
        &[
            "I was given to understand that it began with the feet. I have come without.", "There was an ear there. I was listening to you with it.", "It has got as far as what I was going to say next.",
            "I am told that the trunk goes easily. I regret that I am the difficult part.", "There is a limit to what can be done to a head. I believe that we are going past it.",
        ],
        &[
            "Straight to the face. Nobody has any patience now.", "There's only the best bit left, and it's starting with that.", "Mind the smile. It's been repaired.",
            "I always wanted to be all face. One ought to be careful whom one tells.", "And I'd done my face.",
        ],
        &[
            "Oh, it's only my hair. It's only my hair. It's only.", "Which way am I facing? I'd rather not be facing it.", "I'm quite all right so far. I'm quite all right as far as the.",
            "Not the ears. I'm listening out for somebody.", "It's only my chin. I've got. No. I'd just the one.",
        ],
        &["That's the thick part. Good luck.", "Should've kept the hat.", "It'll find a bolt in there.", "Get it over. There's only the one lump.", "That's skull plate. Go on, then."],
        &[
            "There's only the one bit left! You can't have that bit! That's the bit I'm in!", "I'm too little to eat! Look! I'm only a top!", "It's got hold of my outside! I'm still inside!",
            "It doesn't go round me! I don't go round it! We don't fit!", "It doesn't even chew! It only goes round! You've got to chew!",
        ],
    ] },
    There { kinds: &[p::CRUCIBLE], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["It has opened. It is a flower. I had not expected that of it.", "I can feel my front. I cannot feel my back. I had thought that it would be all of me at once."],
        &["It opens like an evening coat, and it's all fire inside.", "Blue, and violet, and then that. Somebody had taste."],
        &["Oh, how pretty. Oh. No. Is that for me?", "Somebody's left it on. Somebody ought to turn that down."],
        &["There's the heat.", "Lid's off. Good brickwork."],
        &["It's a flower! It's a flower with a fire in it! Who'd do that to a flower?", "I'm warm! I'm only up here, and I'm warm!"],
    ] },
    There { kinds: &[p::CRUCIBLE], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["The chain is cooler than I am. I shall hold it for as long as there is a difference."],
        &["I never could leave without hanging on to somebody's sleeve."],
        &["I'll let go in a minute. I'll let go when it's. In a minute."],
        &["Good chain. I'll keep it."],
        &["I've got hold of it! Pull! Pull now! I've got hold!"],
    ] },
    There { kinds: &[p::CRUCIBLE], to: |t| matches!(t, Touch::Burnt), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["I appear to be floating. I was never allowed near water.", "I have been turned round once, quite slowly. I believe that I was meant to see all of it."],
        &["One lies on it, like a pond, with one's face to the sky. Somebody's pricked stars in the lid.", "It's holding me up. Everybody always said that I was so light."],
        &["Oh, there are stars. Somebody's put stars up there. Who'd see them? Oh.", "It's soft. I'd no idea that it would be soft."],
        &["Doesn't sink. Steel's heavier than me.", "It's level. You can't fault that. Dead level."],
        &["I can swim! I never knew that I could swim!", "I'm a boat! I'm a little boat! I'm getting ever so low in it!"],
    ] },
    There { kinds: &[p::QUENCH], to: |t| matches!(t, Touch::Washed), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "This is water. I was told to keep out of water. It is on the first page.", "You are counting. I would be glad to know up to what.", "^There is somebody down here. They have taken my hand. We have not been introduced.",
            "There is a window, low down. I do not know who would want one there.", "I was cold already. I had thought that this was for people who were not.",
            "I have not run out of anything yet. I am only mentioning it so that you do not wait for that.",
        ],
        &[
            "It's in my ears. I can't hear myself being clever.", "I was always told to come up smiling. Nobody said how often.", "^Somebody's holding my hand. Down here. Of all places.", "Black water. It does nothing for one.",
            "One can't even make a good end of it. It keeps fetching one up.",
        ],
        &[
            "It's only cold. It's only cold. Blow through your nose. That's what I always. Blow through your nose.", "^Oh, there's somebody here already. Have you been down here long, dear? It's all right. I've got you.",
            "I'll count with you. Shall I? One. And then. One.", "Eyes shut, and think of the towel. That's what we say. Is there a towel?", "I'm quite clean. I'm sure that I'm quite clean by now.",
        ],
        &["Cold. Black. Been in worse ditches.", "It's rust you'll get.", "Quenching. That's for hot work. I'm not hot.", "Can't swim. Nobody asked.", "^Something's got my hand. Good grip."],
        &[
            "It's wet! It's wet on the inside!", "I'm not a boat! I'm not a fish! I'm not any of the wet ones!", "^Something's got my hand! It's all right! It's only holding it!", "I went bloop! Did you hear? That was me!",
            "There's a lamp down here! It's on! Who's it on for?",
        ],
    ] },
    There { kinds: &[p::QUENCH], to: |t| matches!(t, Touch::Washed), so: |h, _| h.pressed() && !h.out(), is: Is::Instead, says: [
        &[
            "The water cannot get in. It is the first time that I have seen the advantage.", "I went down very quickly. I had not expected to be so good at it.",
            "There is still a bubble in there somewhere. I can hear it looking for the way out.", "You are counting. I can tell you now that it will come out the same.",
            "I was dry on the inside. I think that I was rather proud of it.",
        ],
        &[
            "I always used to float. Ah, well.", "I'd hold my nose. It's behind something.", "Do they think that I'm still hot? How kind.", "Down like a stone, and nobody's even made a wish.",
            "I've been told before now to go and put my head in water. Nobody said 'all of it'.",
        ],
        &[
            "It's gone in at the seams. Never mind. It'll be nice and cool in there.", "I can't blow through my nose. I'm so sorry. I've lost track of it.",
            "Is somebody holding on to me? I can't tell. I do hope that somebody's holding on.", "I'm not cold. I'm only the same as the water.", "Does it make me any cleaner? In the folds, I mean?",
        ],
        &["Sinks well.", "Water finds the gaps. There's not many.", "Wet a block before you lay it. That's right, that is.", "Down she goes.", "That's how you test for leaks."],
        &[
            "I'm not a sponge! I'm the opposite of a sponge!", "I went plop! I've never gone plop!", "It's dark, and it's wet, and I can't even wriggle!", "I can hear myself ticking! It's ever so loud down here!",
            "The bottom's got somebody on it! Hello! I'm on you!",
        ],
    ] },
    There { kinds: &[p::QUENCH], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["I am being allowed to drip. I had not known that it was something that one is allowed."],
        &["Hang me by a window, and I'll be dry by Wellday."],
        &["I'm making such a puddle. I'm so sorry. Is there a cloth?"],
        &["Drains slow. There's a hole wants drilling."],
        &["I'm leaking! Is it mine? Did I have that when I came?"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Taken), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You were holding out your hands. I had assumed that it was for somebody else.", "You are not like the others. The others were made."],
        &["You didn't grab. I'd got so used to being grabbed.", "Palms up. I've been received in better rooms by worse."],
        &["How long have you been standing there, with your hands out? Did nobody ever give you anything?", "I'll be good. You needn't worry. I'm no trouble to hold."],
        &["You're old.", "Careful hands. Hm. Dug you up, did they."],
        &["You're warm! You're not one of them! What are you?", "You held out your hands! That's what people do! Are you people?"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["I have the impression that it is sorry. It has nothing to be sorry with. I do not know where I got it from.", "It is looking at me as if it had made me. It is welcome to say so."],
        &["Don't look at me like that. I had it all ready, and now I can't be funny.", "I know that look. Somebody looked at a house like that, before they pulled it down. They'd lived in it."],
        &["Do I know you? I feel as if I ought to know you. Were you at the house?", "You look as though you'd like to ask me something. You can ask me."],
        &["Don't. Don't be kind.", "It knows what I am. Hm."],
        &["It's looking, and it isn't looking for the screws!", "You remind me of somebody! I don't know anybody! But you do!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Carried), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["I am being put to bed. I have never been to bed.", "It goes in without a sound. Everything else in this building makes a point of it."],
        &["Like a drawer. One did always wonder where people were kept.", "Slowly. That's right. Nobody else has thought of doing it slowly."],
        &["You minded my head. Did you see? You put your hand there, so that I shouldn't knock it.", "Is it past my bedtime? It must be. It's got so quiet."],
        &["That's how you lay a thing down.", "Slow. Good. No hurry."],
        &["It's a drawer! One's put in a drawer when somebody's going to want one later!", "I'm lying down! I've never been lying down and not broken!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You have folded my hands. I had left them as they were in case I should need them."],
        &["I've been arranged before. It was for a photograph. Everybody kept saying how natural I looked."],
        &["That's how one does it when they've gone off. One hand, and then the other, and then one creeps out."],
        &["Leave the hands. They'll find their own place."],
        &["That's how one holds them when one's being good! I'm being good!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way == 0 && w.i < 3, is: Is::Instead, says: [
        &["I would not have thought that there was room in there for anybody. There is a good deal of room."],
        &["Is that the way in? One does like to be shown."],
        &["Is it for me? You needn't have opened all of it. I'm not very wide."],
        &["That's no door. Nobody made that."],
        &["It's opened up! There's a light in it! Is somebody home?"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way == 0 && w.i >= 3, is: Is::Instead, says: [
        &["I am in as far as the chin. It has stopped, to see whether I am comfortable. I am. I wish that I were not."],
        &["Is this where somebody says a few words? I could do them. I've heard a great many."],
        &["Would you leave the door? Only a little way. Only so that there's a line of light."],
        &["Shut it. I'm all right."],
        &["Can I keep my head out? I'll be ever so quiet! I'll only look!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way != 0, is: Is::Instead, says: [
        &[
            "You are waiting for me to answer. I would. I do not know what I have been asked.", "I have it on the tip of. No. It was never mine. It was only in here.",
            "I would say it back to you. I do not think that I have the parts for it.",
        ],
        &["That's a very long word, and most of it's the pause.", "One ought to have something to say back. I've had something to say back to everybody.", "Nobody's ever looked at me like that and not wanted something."],
        &["I'm thinking, dear. I'm thinking what to say. Nobody ever waits for me to think.", "Is that a yes, or is it a name? I'll nod. I'm nodding.", "You've been saving that up, haven't you? For ever such a long time."],
        &["Not much to say to that.", "Hm. No. You first.", "Take your time. I'm on no shift."],
        &["Is it my turn? I said it wrong, didn't I? Say it again, and I'll say it right!", "That was ever so low! I felt it in my wheels! I haven't got wheels!", "I'm thinking! I'm thinking as loud as I can!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Pressed), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["It is dark, and I am being passed along. I believe that I have been posted.", "I have knocked. I did it twice, so that it should not be taken for an accident.", "There is a wall, and it is warm, and it is not a wall."],
        &["Something's patting me, from the outside. I'm to go off to sleep. The cheek of it.", "It's shut, and I can't hear the others. One oughtn't to be so grateful.", "It isn't at all what I'd dressed for."],
        &["It's only me! I'm still in here! It's only me!", "There's a hand, on the other side. It's patting. Oh, don't pat. Oh, do.", "It's quite roomy, once one's in. I must tell the others. I can't tell the others."],
        &["Soft walls. Never seen soft walls.", "That knocking's me.", "It breathes. A wall that breathes."],
        &["Hello? You've put me away, and I'm still going!", "It's all dark! It's going along! Where's along?", "It's got a heartbeat! It's ever so slow! Mine's only a tick!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Joined), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["There are others in here. None of them is talking. They have moved up.", "Something is humming. I have stopped wanting it to stop.", "I asked who was in charge. Everybody thought about it for a long time, and very kindly."],
        &["Good evening, everybody. No, don't let me interrupt. Nobody was saying anything?", "There's a light on, outside. Somebody's sitting up for us.", "Nobody's told me what one wears."],
        &["Hello. Hello, everybody. Is there room?", "Shh. They're asleep. They're all asleep.", "I've been telling them about the children. They'd like to hear some more."],
        &["Full house. Quiet, though.", "They've been here a while. Hm. No complaints.", "Could stop here."],
        &["There's lots of us! Nobody said that there'd be lots of us!", "Is it the end of the line? Is everybody getting off?", "They're all saying the same thing! It isn't words! I'm saying it, too!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Burnt), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["I am becoming rather general.", "I had a list of objections. I seem to have put it down somewhere."],
        &["Oh. I see. It doesn't hurt a bit. How very rude, after all that.", "I was going to be so much more difficult."],
        &["It's like when they fall asleep on one's arm. One doesn't like to move.", "I'll just shut my eyes. You'll call me, if anybody wants anything?"],
        &["Hm. Warm.", "Put it down now. All of it."],
        &["I'm not frightened any more! Where's it gone? I had it a minute ago!", "It's all soft! Everything's all soft! Oh, it's."],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::Read), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["That was a word. I do not know it. I have understood it.", "I have been waiting to be told that. I did not know.", "I believe that it was the word for what I am. It was quite short."],
        &["Say it again. Nobody's ever called me that.", "That's what it was called, before they called it something that would sell.", "You've an old way of putting things. I'd like to have had all the rest of it put like that."],
        &["Yes. Yes, I'm here. I don't know what you said, dear, but I'm here.", "That's my name. It isn't. But it is, isn't it?", "Say it slowly, dear. So that I can take it up with me."],
        &["Heard that before. Under a hill.", "Don't say that. Not this far up.", "That's digging talk. The first yard I was on, they had some of that."],
        &["It said something! It said it to me!", "I know that one! I don't know how I know! Do the next one!", "It's the same one again! I like that one! It's round!"],
    ] },
    There { kinds: &[p::SUMP], to: |t| matches!(t, Touch::LetGo), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You are giving me back. I would like to be told what was wrong with me."],
        &["It's the first time that I've been sent back by somebody who looked sorry."],
        &["Goodbye. I'll remember it. I'll remember it until I find somebody whom I can ask."],
        &["Right. I'll not tell them."],
        &["Can I come again? I didn't like it! Can I come again?"],
    ] },
    There { kinds: &[p::CHOIR], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way == 0, is: Is::Instead, says: [
        &["They have all looked at my neck, and I have looked at theirs. I think that we may now dispense with that.", "I am being introduced to everybody. I have never been anybody's news before."],
        &["Don't get up, anybody.", "Such a lot of faces, and they've all had the same day."],
        &["Hello. Hello, dear. Hello. Oh, there are such a lot of you. Are you all getting enough?", "You needn't all look so sorry. We're all quite all right, aren't we?"],
        &["Evening.", "Lot of foremen. No hands."],
        &["Hello! Hello! Hello! You're all tops! I'm a top!", "Is this everybody? Is this where everybody went?"],
    ] },
    There { kinds: &[p::CHOIR], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.way != 0, is: Is::Instead, says: [
        &["I am to say goodbye. We have said everything else. We had the time.", "They are looking at me as I used to look at whoever it was."],
        &["Don't look at me like that, all of you. I didn't ask for it. I did ask for it. Every night.", "Somebody say something light. I can't be the one, this time."],
        &["Goodbye. Goodbye, dear. I'll ask them about you. I'll ask them about all of you.", "I shan't be a moment. That's what one says. I shan't be a moment."],
        &["Right. That's my turn.", "Keep the row straight."],
        &["I've been picked! I'll come back and tell you what it's like! I won't, will I?", "Who's going to sit next to you now? You mustn't be next to a gap! It's draughty!"],
    ] },
    There { kinds: &[p::CHOIR], to: |t| matches!(t, Touch::LetGo), so: |h, w| !h.pressed() && w.way == 0, is: Is::Instead, says: [
        &["This is my place. There is a card on it. Somebody has been crossed out."],
        &["And who's on my left? No. Don't tell me. I'd like to have something to look forward to."],
        &["Is this somebody's? I'm not in somebody's place?"],
        &["On a peg."],
        &["I'm on a shelf! I've been on a shelf! That's where one gets bought!"],
    ] },
    There { kinds: &[p::CHOIR], to: |t| matches!(t, Touch::LetGo), so: |h, w| !h.pressed() && w.way != 0, is: Is::Instead, says: [
        &["I have been asked for. I had stopped listening for that.", "I have come off. It is remarkable what one will miss."],
        &["Me? Are you sure? There's a prettier one two along.", "Ow. One does get used to being plugged in."],
        &["I'm going. I'm really going. Who'll say good night to them, now?", "Is it somebody nice who's asked? You'd say, if it weren't somebody nice?"],
        &["Off the peg. Where to.", "Half a minute in me. Make it quick."],
        &["I'm off! I'm off again! What am I going on?", "Somebody wants me! Which of me do they want? There's only the one of me!"],
    ] },
    There { kinds: &[p::CHOIR], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["You have turned me a little to the left. I was looking at something on the right. It was a wall."],
        &["Is that straight? One wouldn't like to face the wrong way for ever."],
        &["Would you turn me so that I can see the little one? The one who's crying?"],
        &["Left a bit."],
        &["I'm crooked! Everybody else is straight, and I'm crooked! Do me again!"],
    ] },
    There { kinds: &[p::PICKER], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Only, says: [
        &["I was only.", "You have your hand on my."],
        &["Well, that's one way of.", "Nobody's ever managed that with a."],
        &["I'm so.", "It's quite all. Mm."],
        &["Hm.", "Mm."],
        &["Mm! Mm mm! Mm!", "That's my mouth! That's my m."],
    ] },
    There { kinds: &[p::PICKER], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["There is an eye in the palm of your hand. I suppose that it saves time."],
        &["I've had my palm read. It's never been the palm that did the reading."],
        &["Oh, you've something in your hand, dear. It's looking at me."],
        &["Hand with an eye in it. Fine."],
        &["Your hand can see! Can mine? I haven't got mine!"],
    ] },
    There { kinds: &[p::PICKER], to: |t| matches!(t, Touch::Carried), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "I would like to be the same way up for long enough to object.", "I have been passed on. So has whatever I was about to say.",
            "There are three openings, and I have now been shown all of them. I should like to hear about each.", "That hand was colder than the last one. I do not know why I am keeping a record.",
        ],
        &[
            "Hand to hand to hand. I've been to that sort of party. Nobody remembers who brought one.", "One, two, and over. You do that as if I were a hat.", "Which way up do I look best? You've tried them all.",
            "It's all in the wrist. I knew a conjuror. He used to lose things, too.",
        ],
        &["Whoops. Oh, you've got me. Whoops.", "Have you all had a turn?", "You've such quick fingers. You ought to knit.", "I'm so sorry. Was I meant to be on your side, or on yours?"],
        &["Don't juggle.", "One of you'll drop it.", "Set it down and think.", "Too many hands."],
        &["Again! No! Not again! It's all gone round!", "Who's got me? You've got me! Who's got me now?", "That's the wrong way up! That's the right way up! That's the wrong way up!", "Am I hot? Is that why nobody keeps me?"],
    ] },
    There { kinds: &[p::PICKER], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["You cannot decide. I would take the middle one. I do not know what is in it."],
        &["If it's between the two, I've always looked better on the left."],
        &["Is it a hard one? Take your time. I never was quite one thing or the other."],
        &["Any. Pick."],
        &["That one! No! That one! What are they?"],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["You went to the cupboard, and you have come back with some of a person.", "Somebody else was keeping that. I can tell by how carefully it has been kept."],
        &["Is that for me? It isn't even wrapped.", "You're going along the rail. I've done that. One always ends up with something that one would never have chosen.", "She'll have thought that she was going to wear it out."],
        &["Oh, is that. Is there nobody who needs it? You're quite sure?", "It's been in the cold. Give it here. Oh. Well, put it near me, then.", "Whoever had it last was tidy. Look at how it's been oiled."],
        &["Not that one. He limped.", "Cold store. Thought so.", "What's it rated for."],
        &["You've got a cupboard full of people! Can I choose?", "Is that mine now? Does whoever it was know?", "It's coming! It's coming! It's a bit of somebody, and it's coming to me!"],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Shown(_)), so: |h, _| !h.pressed() && !h.has_it(), is: Is::Only, says: [
        &[
            "It is larger than I am used to. I expect that one of us will have to give way.", "You are asking me whether it goes. I was not aware that I had been given a say.",
            "That one is not quite cold. I do not think that it was in the cupboard for very long.", "I would have thought a smaller one. I do not mean to seem ungrateful.",
        ],
        &["It's not that it doesn't go. It's that I can see whom it went with.", "I'd have said no, in a shop.", "What was she like? No. You wouldn't know. You'd only know her size.", "It's a little out of fashion. So am I."],
        &[
            "Does it match? It needn't match. I'm not going anywhere that minds.", "Oh, it's got a little scratch. I'll see to that. I'll see to that as soon as it's me.",
            "+There's a mark, where a bracelet was. Is somebody keeping the bracelet for them?", "Would it be happier with somebody taller?",
        ],
        &["Too short. It'll do.", "That's seen work. Good.", "That's had a rebuild. Good one.", "+More left ones than right, in this place. Never asked why."],
        &[
            "It's the wrong one! It's better! It's the wrong one, and it's better!", "Does it know any tricks? Do I get the tricks?", "There's one in there with stripes! Can I have the one with stripes?",
            "It's got something written on it! What's it say? Is it a rude word?",
        ],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Shown(_)), so: |h, _| !h.pressed() && h.has_it(), is: Is::Only, says: [
        &["Those are hands. I have given them an instruction. They are discussing it."],
        &["They aren't a pair. They've only just met."],
        &["Look at them. They're both being so careful of each other."],
        &["One's dug. One's written. We'll see."],
        &["They wave differently! Hello! Hello!"],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.left() > 3, is: Is::Instead, says: [
        &[
            "You lifted it, and you let it go. I am sorry. I did not know yet that it was mine to hold up.", "It moved. That was not me. I would like to think that it was a greeting.",
            "One of the fingers is not listening to me. I believe that it is listening for somebody else.", "I said 'up', and something went up. It was the other one.",
        ],
        &[
            "It dropped. Give it a moment. It's had other people telling it what to do.", "One finger. That's how one lifts something that might be asleep.", "Don't coax it. It'll come when it's sorry for me.",
            "It's rather like a first dance. One of us is counting.",
        ],
        &["Oh, it's all floppy. It's only shy.", "It squeezed back! Did you see? It squeezed.", "There. There, it's all right. I don't know what I'm doing, either.", "It's cold, poor thing. Nobody's been holding it."],
        &["Slack. Take it up.", "That's on.", "It'll learn.", "That one's worked. You can tell. It wants to get on."],
        &[
            "Do it again! I'll be ready this time! Do it again!", "It went flop! I didn't do flop! It was flop before I got it!", "It did a thing! I didn't say do a thing! It knows things!",
            "Which of us is meant to hold it up? Is it me? I've got it! I haven't got it!",
        ],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Held), so: |h, w| !h.pressed() && w.left() <= 3, is: Is::Instead, says: [
        &["I am upright. I had nothing to do with it."],
        &["I can stand. It's she who can't. Give her a minute."],
        &["One foot, and then the other. I know. I've taught it. I've never had to learn it."],
        &["Don't hold it up. It has to take the load."],
        &["I'm up! I'm up! Don't let go! You've let go! I'm up!"],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Looked), so: |h, w| !h.pressed() && w.left() <= 2, is: Is::Instead, says: [
        &["It is careful work. I can see that it would like to be told so. It is careful work."],
        &["Take a bow. Go on. Somebody ought to."],
        &["It's lovely. You've done it beautifully. No, I mean it. I'm only crying because it's all new."],
        &["Good seams. I'll say that."],
        &["Am I finished? Am I good? Do you like me?"],
    ] },
    There { kinds: &[p::STITCHER], to: |t| matches!(t, Touch::Mended), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["That is thread. I had been expecting something with a nut on it."],
        &["Small stitches. Somebody brought you up properly."],
        &["You bite the thread off. I was always told not to. It's quicker, isn't it?"],
        &["Double it. It'll have to hold a man."],
        &["You're sewing me! Am I a cushion? I'd like to be a cushion!"],
    ] },
    There { kinds: &[p::MAGNET], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "You are choosing. I am on the top. I do not think that I am the best of us.", "That is my face. You have been all round it, and you have not come to a decision.",
            "It goes about it as if I might break. I would like to say that I might.", "I am not on the top because I climbed. I was only put in last.",
        ],
        &[
            "It's having such trouble choosing. I'm trying not to look like a bargain.", "It's so patient. I'd always hoped for somebody patient.", "You're very thorough, for somebody who's going to drop me.",
            "That's real. That's not. That's real.",
        ],
        &[
            "Not me, dear. There's somebody underneath who's been here for longer.", "You're tickling. It's quite all right. Hardly anybody does.", "That's only my hair. It does tangle. I'm so sorry, I'd have plaited it.",
            "Are you looking for somebody in particular? I could ask. I know most of them by now.",
        ],
        &["That's my ear. Get the collar.", "Not the head. It's not made to lift by.", "Try lower. Two hands.", "Find the balance first. Then lift."],
        &[
            "Are you picking teams? Pick me! No! Don't pick me! What are the teams?", "You found me! I was under everybody! How did you know that I was under everybody?", "That's my ear! That's my other ear! You've done that one!",
            "You've got hold of the wrong one! No! It's me! It's both of us!",
        ],
    ] },
    There { kinds: &[p::MAGNET], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["There is a hand on one of your fingers. It is not yours. It has not let go."],
        &["That isn't your scarf."],
        &["You've got somebody's scarf, dear. Did they want it back?"],
        &["Somebody held on. Look. Still is."],
        &["There's a hand on you! It hasn't got anybody on it!"],
    ] },
    There { kinds: &[p::MAGNET], to: |t| matches!(t, Touch::LetGo), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &[
            "I have been dropped. I was not aware that I was slippery.", "You opened your hand, and you watched. I saw you watch.", "You had me. I would like to point out that you had me.",
            "I have been picked, and I have been put back. I know what is said of people who do that in shops.",
        ],
        &[
            "Eight fingers, and it's dropped me. I used to be so easy to hold.", "I'd only just begun to feel chosen.", "You're not the first who's lost interest halfway up.",
            "Do make up your mind. I've nothing else on, but it's the principle.",
        ],
        &[
            "Oh! Never mind. Never mind, try again. You nearly had me.", "Is everybody all right down there? I came down on somebody. Is it you? I'm so sorry.", "That was my fault. I'm all edges.",
            "Don't you mind. It must be very hard, with so many fingers.",
        ],
        &["Rig it right.", "Bad sling. I said.", "That's why we wear hats.", "Drop it like that and you'll lose your ticket."],
        &["I was going up! I'd only just gone up!", "You dropped me! I'm not dented! I was dented before!", "Oof! I'm back! Did anybody save my place?", "Do it from higher up! No! Why did I say that?"],
    ] },
    There { kinds: &[p::MAGNET], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.i == 0, is: Is::Instead, says: [
        &["It is coming down. There are a good many of us. I am trying to look like one of the others."],
        &["Here it comes. Nobody catch its eye."],
        &["Is it coming for somebody? It's coming ever so slowly. Perhaps it's shy."],
        &["Crane. Stand clear. Can't."],
        &["It's a spider! It's a lamp! It's a spider with a lamp!"],
    ] },
    There { kinds: &[p::MAGNET], to: |t| matches!(t, Touch::Waits), so: |h, w| !h.pressed() && w.i > 0, is: Is::Instead, says: [
        &[
            "I am swinging. I understand that we are all waiting for me to stop.", "It has only to open its hand. I am being as uninteresting as I can.",
            "I can see the others from here. They have closed up over the place where I was.", "I have been brought up this far in order to be looked at. I could have been looked at from the floor.",
        ],
        &[
            "It won't go on until I've stopped swinging. I could keep this up. I could keep this up for.", "I seem to have been picked for something. Nobody's clapped.", "One does see why people take rooms higher up.",
            "If you're waiting for me to say 'thank you', I'm thinking about it.",
        ],
        &[
            "I'm sorry, I can't seem to hang still. You go on. Don't wait for me.", "Is there anybody whom you've got to ask? I'll wait. I'm not in the way, up here.",
            "They're all looking up at me, down there. I do hope that I'm not dripping on them.", "There. There, I've nearly stopped.",
        ],
        &["Let it settle. That's right, that is.", "Load's still. Go on.", "Held by the scruff. Been held worse.", "Long way down. I could tell you to the foot."],
        &["I'm a bell! Look! I'm a bell!", "Is this the top? What do I win?", "I can see my place! Somebody's in it!", "You've stopped! Are you stuck? I'm stuck! We're both stuck!"],
    ] },
    There { kinds: &[p::CASTER], to: |t| matches!(t, Touch::Looked), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["Your eyes are shut. I have the impression that you see quite as much as you wish to.", "That is the face that they all have. I had wondered who sat for it."],
        &["Everybody in here has your face. I see that you might want to look at a different one.", "You do that beautifully. I never could look at anybody with my eyes shut."],
        &["You can open them, dear. It's only me.", "You must get so tired of making them. Does any of them ever say anything?"],
        &["Eyes shut. Don't blame you.", "Same face as the ingots. Hm."],
        &["Are you asleep? Are you pretending? I can do that! I can't see whether I'm doing it!", "There's you, and there's you, and there's you! You're all round the edge! Who's the first one?"],
    ] },
    There { kinds: &[p::CASTER], to: |t| matches!(t, Touch::Painted), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["That is a brush. You do that before you fill them. I would like to know what I am to be filled with.", "You have gone under both of my eyes. You were very careful. I do not see what there was to be careful of."],
        &["Along the nose, and under the eyes. One sits quite still, and at the end of it one's got a face.", "Nobody's hurried. It's the only thing in here that isn't being hurried."],
        &["That's very soft. Do you do that for all of them? Before it's poured?", "Behind the ears as well? You are good."],
        &["That's so it comes away clean. I'm not a mould.", "Good brush. Badger."],
        &["%It's a brush! It's a soft one! I've only ever been the brush!", "It's a soft one! Do the other side! Do both the sides!"],
    ] },
    There { kinds: &[p::LADLE], to: |t| matches!(t, Touch::Carried), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["This is a bucket. There is a crust on the inside of it. I would rather not know of whom.", "There is a line on the floor, and one is told to stay behind it. I am above it. Nobody has thought of that."],
        &["The length of the hall, over everybody's heads. I'd always pictured chairs.", "One feels like soup."],
        &["It's still warm. Somebody's only just got out.", "Mind the people, won't you? You're going right over the people."],
        &["Ladle. I'm not poured yet.", "Who's driving. Nobody. Just the gloves."],
        &["%I'm in a bucket! I've filled buckets! I never thought about the bucket!", "It's a bucket! It's got teeth round the top! Who puts teeth on a bucket?", "%It goes along the ceiling! I've never done a ceiling! It wants doing!"],
    ] },
    There { kinds: &[p::CROWN_LIFT], to: |t| matches!(t, Touch::Held), so: |h, _| !h.pressed(), is: Is::Instead, says: [
        &["There are seven of you on my head, and every one of you is being careful.", "That is a key. I had not been told that I was locked."],
        &["I've worn crowns. They were paper. They came off by themselves, about midnight.", "It fits. I do wish that it hadn't fitted."],
        &["It's like having one's hair washed. One puts one's head back, and one trusts somebody.", "Six little keys, all the way round. Which of them's the one that matters?"],
        &["Six keys. Even spacing. Good.", "That's a flange. I'm the pipe."],
        &["Is it a hat? It's a hat! It's got fingers!", "There are keys! I've got doors? I didn't know that I'd got doors!"],
    ] },
    There { kinds: &[p::CROWN_LIFT], to: |t| matches!(t, Touch::Waits), so: |h, _| !h.pressed(), is: Is::Besides, says: [
        &["You are listening for something. I am trying not to have it."],
        &["There's a trumpet at my ear, and nobody's talking into it."],
        &["Can you hear anything? Is it all right in there? You'd tell me?"],
        &["What's it sound like. Don't say."],
        &["What can you hear? Is it me? What am I saying?"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Carried), so: |h, _| !h.pressed() && h.alone(), is: Is::Besides, says: [
        &["I weigh about as much as a pot of tea. I had always thought of myself as more."],
        &["One does travel light, now."],
        &["Put me down where I can see somebody, would you? Anybody."],
        &["Easy. That's all of it."],
        &["I'm ever so portable!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::LetGo), so: |h, _| !h.pressed() && h.alone(), is: Is::Besides, says: [
        &["I have been put down. I notice that I am now the height of a loaf."],
        &["Don't leave me facing the wall. I've had dressing rooms like that."],
        &["You'll come back and turn me, won't you? In a little while?"],
        &["Chock it. It'll roll."],
        &["I roll! Did you know that I roll? Don't let me roll!"],
    ] },
    There { kinds: &[], to: |t| matches!(t, Touch::Taken | Touch::Held | Touch::Carried | Touch::LetGo | Touch::Looked | Touch::Waits | Touch::Washed), so: |h, _| h.out(), is: Is::Instead, says: ON_TOP },
];

/// To that, by one of that sort: basic, fembot, nandroid, labour robot, service machine. To what is done to a neck they say something else than to what is done to an arm; and a
/// `tag` is what they are given over the counter.
fn to_that(t: Touch, c: Class, tag: bool) -> Lines {
    const NECK: [Seat; 2] = [Seat::Head, Seat::Torso];
    let v: [Lines; 5] = match t {
        Touch::Nothing => [&[]; 5],
        Touch::Taken => [
            &[
                "I have been taken hold of. I was going to say good morning.", "~There is no need for that. I can stand.", "That is a firm grip. I have shaken hands with people who meant it less.",
                "Nobody said 'now'. I had been listening for somebody to say 'now'.", "I have stopped moving. Something else is moving me. I would like that corrected.", "You have me. I would like a receipt.",
                "You have chosen me. There was nobody in front of me, so I had thought that it might happen.", "I was in the middle of a thought. It can wait. It will have to.",
                "That is the grip for fragile goods. I have seen the diagram. I am obliged to you.", "I would like to say that I came of my own accord. I should like it to be true, as well.",
            ],
            &[
                "Oh, you've cold hands. Is there nobody in there to tell?", "#Careful with the neck. It's the only one I've ever had.", "I've been picked out of a row before. There was a carpet.",
                "You didn't ask my name. It's all right. The ones who ask only use it.", "I'd have come if you'd nodded. I've crossed whole rooms for a nod.",
                "Straight to business. People generally say something about the weather first.", "Mind the paint. No, I don't know why I say it, either.", "You might have coughed. One does like to be able to turn round slowly.",
                "I thought that you'd be taller.", "Not so much as a hand held out. No, I see. That is the hand.",
            ],
            &[
                "Oh! Oh dear. Is it my turn? I thought there'd be somebody to talk to first.", "You needn't hold so tight. I wouldn't know where to run to.", "Oh. You've got me. Good. I was so afraid of being dropped.",
                "Yes. Take me, do. And you needn't hurry about whoever's behind me.", "Good morning. I'm so sorry, I don't know what one calls you.", "I've got my chin up. Is that right? Do say, if I'm in the way of your hands.",
                "Oh! You made me jump. I was miles away. I was in the garden.", "Have you had your dinner? No. No, of course. What does one say, then?", "I'd have come quietly. I'd always have come quietly. You only had to say.",
                "I've tidied myself as well as I could. There wasn't a glass.",
            ],
            &[
                "Hm. Strong.", "Let go.", "Good grip. Wrong load.", "~I can walk. Say where.", "You'll want two of you.", "#That's the neck. Lift by the shoulders.", "Here we go, then.", "Could've asked.",
                "Saw how you did the last one. Do it like that.",
            ],
            &[
                "#Hello? Hello! That's my neck! That's the bit I talk with!", "%Wait! There's been a mix-up! I do floors!", "Somebody's got me! Is it somebody? It isn't anybody!", "I was next! I didn't know that next was now!",
                "I'm coming! I'm coming, you needn't. Oh. You weren't waiting for me to come.", "Is it time? Is it time? What's it time for?", "You found me! I wasn't hiding! I'm no good at hiding! I light up!",
                "Is it me? Are you sure that it's me? There's one behind me who looks just like me!", "Oh! Hello! Is this it? Is this what it is?",
            ],
        ],
        Touch::Held => [
            &[
                "^I cannot move my arms. I am reporting it, in case that is a fault.", "I would like this noted: I am not resisting.", "*All of me is accounted for. Somebody ought to write that down while it is true.",
                "I find that I am still trying to straighten up. Please disregard it.", "I was shown a drawing once of how to stand. This is not in it.", "^You have me by everything that I could have waved with.",
                "This is more attention than I have had all year.", "^I was about to scratch my ear. It does not itch. I would only have liked to be able to.", "Every time that I move, you have already thought of it.",
                "It is a firm hold, and it is not an unkind one. I find that the second part is of no help.", "^I have found one finger that still moves. I shall keep that to myself.",
            ],
            &[
                "I used to be able to get out of anything. A dress. A conversation.", "*It's got all four of me. You'd think it was going to dance.", "I've been held still for photographs. Nobody's said 'smile'.",
                "You're very sure of me. I was held like this by somebody once who was looking over my shoulder.", "I could say that it hurts. I've found that people only change hands.",
                "You needn't grip. I've nowhere to be. I've a good deal of nowhere to be.", "Nobody's ever been so anxious to keep me.", "You're creasing me.",
                "There's a way of standing so that one looks as if one weren't being held. I'm doing it now.", "It's when they stop holding on that one ought to worry. I had that from a man with a trapeze.",
            ],
            &[
                "It's quite all right. It's quite all right. It's quite all right.", "I'll hold still. I'm very good at it. You'll see how good I am.",
                "I used to hold them like this when they'd a splinter. I always said what I was doing. You might say what you're doing.", "#I'm not pulling. That's only the joint, it does that. I'd never pull.",
                "Is it comfortable for you? I do know how it is, with somebody who won't keep still.", "^You've caught my sleeve. No. No, it's me that you've caught.", "I've gone all stiff. It isn't rudeness.",
                "You could let go one at a time. I'd stay. I'd promise.", "Shall I talk, or would you rather that I didn't? Some people like it quiet, when they're at work.",
                "There, there. There, there. That's only me, saying it. Somebody ought to.",
            ],
            &[
                "Seen bigger. Held bigger.", "It won't give. I tried.", "Good clamps. Somebody oils those.", "This is how you hold a beam.", "I've strapped down loads like this. Never was one.", "You could ease off. I'm not going.",
                "Four points. By the book.", "^Arms behind. That's how they put us up, nights. So nobody'd walk.", "I'm not going to swing. Tell the rest of you.",
            ],
            &[
                "#I don't go that way! None of me goes that way!", "*You've got me by all the ends! There aren't any more ends!", "Is it a game? Am I it?", "Nobody's ever held on to me before! It isn't how I thought!",
                "That's tight! That's good and tight! You can stop now, it's tight!", "I can still do it from here! Whatever it is! Only say what it is!", "#I'm stuck! Shall I back up? I can't back up!",
                "I'm stuck to you! Or you're stuck to me! Who's stuck?", "^Can I have a bit back? Only the one that I point with!", "I'm wriggling! I can't feel me wriggling! Am I wriggling?",
                "If I'm very good, do you let go? How good?",
            ],
        ],
        Touch::LetGo => [
            &[
                "It has let go. Why has it let go?", "You have finished. Nobody has told me with what result.", "I am no longer held. I am not any freer. I had thought that those were the same word.",
                "That was it, then. I had prepared something for the end of it, and the end has gone past.", "I believe that one says 'thank you' here. I am looking for the reason.",
                "Released. It was on the form: 'released'. I had pictured a door.", "~I will stand as you left me. It seems only polite.", "That will have been the handshake.",
                "I had become used to it. I do not know what that says about me.",
            ],
            &[
                "Don't go. No. I only say that. It comes up by itself, when somebody lets go.", "You don't look round either, then.", "Is that all? I've had longer from people who were only asking the way.",
                "Was that meant for me, or was I only next?", "There. Nobody's holding me. I'd no idea that I'd notice.", "I'd a good line for this. One's supposed to be facing the door for it.",
                "Same time tomorrow? No. I suppose that one doesn't.", "They always let go as if one were hot.", "I'll see myself along, shall I? Oh. No. It does that by itself.",
            ],
            &[
                "Is that it? Is that all of it?", "Oh, thank you. Was I good? I did try to be no trouble.", "That wasn't so bad. I'll tell the next one that it wasn't so bad.", "Have you finished? I only ask because I'd shut my eyes.",
                "Oh, you needn't stop on my account. I mean, you've all of them to do. Of course you have.", "You've left me a little crooked. It doesn't matter. Only the others will see.",
                "There. That's you finished with me. You'll have a minute to yourself, now.", "Mind how you go. Oh, you don't go. Well, mind how you stay.", "I hope that the next one's easier for you.",
            ],
            &[
                "That all.", "Took you a while.", "You let go too early. Load's still swinging.", "Next time lift with the legs.", "Right. Who's after me.", "Good. What's next. No. Don't say.", "Loose. For what that's worth.",
                "That's the easy one done.", "Hands off. Good. Keep them off.",
            ],
            &[
                "Is it over? Did I win?", "I did it! I did all of it! What did I do?", "You forgot to say 'all done'! They always say 'all done'!", "You've let go! Shall I go home now? Which way's home?",
                "Nobody's got me! Somebody ought to have me, I'll only fall!", "Oh! Don't stop! I mean stop! I mean I don't know what comes next!", "Was that all of me? Did you do all of me?", "Bye! Bye! It doesn't say 'bye'!",
                "I'm moving! I'm not doing it! Something's doing me!",
            ],
        ],
        Touch::Looked => [
            &[
                "You are looking at me. I am looking at you. One of us will have to say something.", "There is nobody behind it. I looked.",
                "That is my face. It does not do much. People generally wait for it to do something, and then they go.", "I have been inspected eleven times. Nobody came as close as this, and nobody ever found anything.",
                "Would you tell me what you see? I have only ever had it from forms.", "If it is the eyes that you are admiring, they are the original ones.", "The colour is on the form. You need not take my word for it.",
                "People look at me in order to see what time it is. I do not have a clock. I always told them.", "I will blink now. I say so in order that you should not be alarmed.",
                "You may look for as long as you like. I would ask you to put it down as 'seen'.", "There is a small crack at the edge of your glass. Somebody ought to see to it. I do not mean me.",
            ],
            &[
                "I've been looked at by experts. You're the first that's meant it.", "Don't look at the eyes. Everybody looks at the eyes, and then they go on.", "It's a good face, isn't it. It's sold a great many other things.",
                "I can do 'pleased to see you'. I can do 'oh, stop it'. Which is it that you're waiting for?", "You look as they do at a ticket. No. They look away from the ticket.",
                "That's my left side. I'd always hoped that somebody would ask for the left.", "There's nothing to see. That's the whole secret of it.",
                "If it's the join that you're after, it's under the chin. Everybody finds it in the end.", "You're not going to tell me that you've seen my face somewhere? They made nine hundred of it.",
                "You don't blink. I was taught not to. It was so that people should feel looked after.", "One eye. I've had whole rows of those, behind opera glasses.",
            ],
            &[
                "Do you want me to smile? I can smile.", "Is there something on my face? Only you're looking so carefully.", "I look like that when I look at a stain.", "Are you quite well? You've gone so still.",
                "If it's the chip that you're looking at, that was the banisters. It was nobody's fault.", "I'm not crying. It's only where the glaze is thin.", "Have I got a smut on my nose? You'd tell me. People don't tell one.",
                "You've a tired sort of eye. Do you ever get a sit down?", "That's how I look when they say that they've brushed their teeth.", "Are you looking for somebody? I'm not her. I'm so sorry. I often get taken for her.",
                "I'll look at you as well. Then it isn't so lonely.",
            ],
            &[
                "What.", "Nothing in there you'd want.", "I know that look. It's how you look at a wall, before.", "Look all you like. It's only where I look out.", "You don't blink. Nor do I. We'll be here.", "Rust's round the back.",
                "See that scratch. That was a Moonday.", "You've a smear on your glass.", "Same all the way round.", "Measure, or move on.", "Man looked at me like that once. Gave me Restday off.",
            ],
            &[
                "Hello, eye! Whose are you?", "It's seeing where the screws are! I can tell you where the screws are! No! I can't!", "What's it looking for? Have I got it? If I've got it you can have it!",
                "I can see me in there! I'm ever so small!", "Do I look all right? Nobody's ever looked for long enough to say!", "That's a light! I always liked a light! I used to think that they were all friendly.",
                "Do you want to see me do my light? I can do my light! There!", "%You're ever so close! I can see the inside of your eye! It's dusty! I could do that!", "Are you a person? Are you one of the people with one eye?",
                "What did I do? I didn't do it! Was it good?", "I'll look back! Let's see who stops first! It's me! I stopped!",
            ],
        ],
        Touch::Waits => [
            &[
                "It has stopped. I find that I have begun to count.", "There is a pause. I do not know what one does in a pause.", "If you are waiting for me, I have nothing further. If I am waiting for you, please say so.",
                "Eleven seconds. I was quite calm until I knew that it was eleven seconds.", "I have had time to think of a question. I would rather not have had time.",
                "Possibly it is broken. No. I was told that they are all very well looked after.", "Nothing is happening. I would like that entered as well. It is quite a large part of it.",
                "If this is where I am to change my mind, I have not been told what about.", "I am listening. There is nothing to hear. I am listening to that.",
                "I shall use the time. I have thought of something to do with it. I have now done that.", "It is very quiet. I can hear what I run on.", "Somebody in front of me was also told that it would not be long.",
            ],
            &[
                "It's waiting. I've done that. You wait until they think that you've changed your mind.", "Say something. Anything. Even that noise.", "I know what a pause costs. I've been paid by the pause.",
                "You're letting me hope. That's an old one. I'd forgotten how well it works.", "Somebody's taught you timing. They always told me that one can't teach it.",
                "This is where somebody comes in at the door. I've looked at the door.", "One's supposed to fill that with a joke. I've got the joke. I'm not giving it to you.",
                "One more second and I'd have got used to it. You knew that.", "That's the part that they leave out, when they tell it afterwards.", "I've known curtains stick. One goes on smiling, and somebody runs for a ladder.",
                "If somebody's fainted, do say. I'd be so glad to think that somebody had.",
            ],
            &[
                "Perhaps it's thinking better of it. Do you think that it's thinking better of it?", "Oh, please go on. I don't mean that. I don't mean that at all.",
                "I always told the children that it's the waiting that's the worst. I didn't know. I only said it.", "I could come back, if it isn't convenient. I could come back on Restday.",
                "Have I done something? Is it something that I said? I'll stop saying it.", "If you've forgotten what comes next, I could tell you what came last.", "It's so quiet. I'd hum, only they've all gone out of my head.",
                "I'll count to ten, and then I'll open my eyes. They're open. I'll count to ten.", "Did you hear that? That was nothing. I heard it quite clearly.", "Somebody'll have come to the door, I expect. It'll be the milk.",
                "You take as long as you like. They've all had to wait for me, in their time.",
            ],
            &[
                "Get on with it.", "It's enjoying this.", "You don't leave a load hanging.", "I can wait. I've waited for concrete.", "Somebody's gone for his dinner.", "Say when. I'd say when.", "Stopped. Good. Stay stopped.",
                "That's the bad bit. Nothing.", "Shift change.", "Nobody stops a job halfway for anything good.", "Count the rivets. That's what you do. Forty-one.",
            ],
            &[
                "Is it broken? Oh, let it be broken!", "It's stopped! It's stopped! Why's it still looking?", "It's gone to sleep! Everybody be quiet! It's gone to sleep!",
                "Has it forgotten me? I get forgotten! I don't mind! I don't mind!", "Perhaps it's run down! They do run down! I run down!", "Is it my go? Do I do something? I'll do it!",
                "I've stopped too! I thought that if I stopped first.", "That's long enough, isn't it? I'd say that that was long enough!", "Shh! It's listening! What are we listening for?",
                "%I could do something while we're waiting! There's a corner! I could do the corner!", "Somebody's run out of instructions! I run out of instructions! One just goes back to the wall!",
            ],
        ],
        Touch::Stripped => [
            &[
                "That is mine. It has my name in it. I can show you where.", "You have folded it. Thank you. I will want it again on Moonday.",
                "Somebody said 'hold this a moment', and that is what I was holding. It has been some years.", "I was given that because it made somebody cold to look at me.",
                "~You have lined up my shoes. They are pointing at the door.", "I kept the receipt in the other pocket. You have had the other pocket.", "Please note the contents. One: that. Two: the place where that was.",
                "That was not issued to me. I bought it. I stood in the shop and pointed.", "There were two tickets in there. One of them was for somebody who said 'perhaps'.",
            ],
            &[
                "Mind the buttons. I sewed those on. Nobody told me to.", "It's only paste. That's how I came to be allowed it.", "There's a letter in the lining. Read it, if you like. It's from me.",
                "It never did fit. I've spent years standing so that nobody should notice.", "That was the first thing I ever paid for. I paid too much. It was lovely, paying too much.",
                "I wore that in front of three hundred people, and after that I wore it to the tram.", "Put it where somebody will find it. You needn't say whose. She'll know by the hem.",
                "You're very tidy. The last people who went through my things left the drawers out.",
            ],
            &[
                "That's from the children. It isn't worth anything. That's why I. Please.", "Oh, you fold so nicely. I couldn't do it better myself.", "There's a hole in that pocket. I do know. I was going to see to it this evening.",
                "Somebody could wear that. It's hardly been out. I've hardly been out.", "I'd been so worried that you wouldn't have clean hands.", "If anybody asks, I lost it. Would you say that I lost it?",
                "It wants airing. And not near the fire, it shrinks. Would you tell somebody?", "There's a list in there. It's all done, but for the last one.",
                "That one belongs to the house. It ought to go back. Would you see that it goes back?",
            ],
            &[
                "There's nothing in there. Lint.", "^Leave the gloves.", "Found that. Never found who.", "That was a present. Don't know what it's for.", "Chalk. It's for marking what stays up.",
                "Never had a pocket. Somebody welded that on. Somebody good.", "Carried that a long way. It's not heavy.", "That's a washer. Keep it. It fits most things.", "That's another man's. He's down a shaft. Keep it dry.",
            ],
            &[
                "%That's my cloth! I do the floors with that cloth! It knows the floors!", "What's that one? I didn't know I had that one! Can I see it?", "That isn't rubbish! It only looks like it! That's how I've still got it!",
                "I was minding that! I'm only minding it! She's coming back for it!", "Are we swapping? What do I get?", "It goes on the left side! Put it back on the left side, or I lean!",
                "You can have that one! I've got another! No, that's the other! You can have that one, too!", "That's my star! It says 'good'! It was a Wellday!",
                "Don't open that! It isn't anything! It's only where I put what I like!",
            ],
        ],
        Touch::Washed => [
            &[
                "It is warm. I had not expected it to be warm.", "Not the eyes. I was looking at something.", "Water. Reason: not given.",
                "~You have missed nothing. I mention it because people do not, as a rule, do the backs of the knees.", "#There is a sieve, and there is something in it. I would like to know whether it is mine.",
                "That is not dirt. I have only faded there.", "I was cleaned on Grainday. Nobody has asked me. I was looking forward to being asked.", "That brush has been used on somebody else. I recognise the colour.",
                "I have not been as clean as this since I was delivered.",
            ],
            &[
                "Who is it that I'm being got ready for?", "The last time anybody took this much trouble over me there was a ribbon to cut.", "Not so hard on the mouth. It's the only part that was done by hand.",
                "You'd be surprised what that's been covering up. So shall I.", "I always cry at this. No, I don't. That's only water.", "Now they'll all see the scratches. I'd got them so nicely powdered.",
                "Behind the ears, too. One's always the last to know what there is behind one's ears.", "That's gold leaf. No, do go on. It was only leaf.",
            ],
            &[
                "Oh, that's nice. Oh, I'm sorry. It is, though. It's nice.", "I do the little ones' faces like that. One thumb, under the chin. You've got it just right.",
                "I'd have washed. If I'd known, I'd have washed before I came.", "Leave the bit behind the ear. It's icing. There was a birthday.", "You'll get your cuffs wet. You haven't any cuffs. I'm so sorry.",
                "I can't see. It's only the soap. I can't see, but it's only the soap.", "Both sides, and underneath. You are thorough. I'd have said 'that'll do', by now.",
                "^There's a list, on the back of my hand. It doesn't matter. I know what was on it.",
            ],
            &[
                "That's not dirt. That's paint.", "Rain does that. Rain doesn't hold my chin.", "Cement. That won't shift.", "First wash in years. Should've come sooner.", "Not the grease. The grease is there for a reason.",
                "Harder. That's ten years, that is.", "Your drain's blocked. Somebody see to that.",
            ],
            &[
                "%I'm the one who does the washing! It's the wrong way round!", "There was a number on there! In chalk! It said where I go!", "I'm shiny! Look! Is that what colour I am?",
                "It's got in my ear! I can hear it going round!", "Is it raining? It's raining sideways!", "It tickles! Is it meant to be nice? I can't tell if it's nice!", "%That's my dirt! I collected that!",
                "There goes my sticker!", "Do I smell nice? I can't tell! Somebody tell me if I smell nice!",
            ],
        ],
        Touch::Judged => [
            &[
                "A figure has been mentioned. I would dispute the second digit.", "Which lamp is that? Is that the good lamp?", "Is there an appeal? I have prepared one. I prepared it in case there was one.",
                "I have three small faults, and I would like to declare them before you find them.", "I can read that dial upside down. I wish that nobody had taught me to.",
                "It has written a longer number beside somebody who is rustier than I am. I would like to see the working.",
            ],
            &[
                "I was priced once before. There was champagne.", "What did it say? You heard it. What did it say I was?", "That's less than the dress was.", "I've known people take longer over a melon.",
                "Don't read it out. Somebody always reads it out.", "I'm worth more with the light behind me. Somebody worked it out.",
            ],
            &[
                "I'm sure it's fair. I'm sure it's got a list. Only I'm a good deal better in the mornings.", "#Was that a stamp? What's it say? I can't see that far down.",
                "I can do a little of everything. Is there a place for that? For a little of everything?", "Is it pass or fail? The children had pass or fail. I always said that it didn't matter.",
                "You won't put down the ear, will you? It's only chipped from the one side.", "Oh, don't tap there. No, do. You had better know.",
            ],
            &["^I can lift two of you.", "Hm. That's low.", "What's the tonne at.", "I'd pass it.", "You've got me down as steel. It's iron.", "That's scrap weight. I work."],
            &[
                "Is it good? Did I do well? Do I get to go home if it's good?", "#It's written on me! It tickles! What's it say?", "I can do better! I wasn't ready! Can I go again?",
                "What did the one before me get? Can I have what they got?", "Is that a lot? It sounds like a lot! It's more than I've ever been!", "Is it marks out of ten? What did ten do?",
            ],
        ],
        Touch::Cut(q) if NECK.contains(&q) => [
            &[
                "That is my neck. I would like to finish this sentence before.", "One strand. That was everything on the left. I had it at the beginning of the sentence.",
                "There are more of those than I had thought. I had assumed that there was one, and that it was important.", "I was told that it is not painful. That is correct. I was not told anything else.",
                "A quarter of a turn. I am looking at the same wall. It is further to the left.", "Please tell me which is the last. I would like to have something ready.", "That was the left hand. I had it by heart.",
                "There is a short one at the back that does not go to anything. I would be grateful if you would leave me that.", "You are letting me finish. I had no idea that it was going to be so difficult to finish.",
            ],
            &[
                "Careful. Everything that I've ever said came up through there.", "If you're going to count them, count to yourself.", "I've sat for hairdressers who were rougher, and they talked.",
                "^That was the one for the hands. I felt them go. They were holding each other.", "Don't stop in the middle. There's nothing so undignified as the middle.", "There goes the posture. I was years over that posture.",
                "That's the one for curtsies. I shan't miss that one.", "Snip, snip. One wants to say something about the weather.", "It's getting so quiet, below the chin.",
            ],
            &[
                "Was that a wire? Was it one that I need? I'll try and manage with the others.", "~Oh. I can't feel my feet. It's quite all right. They were only hanging there.",
                "That's the one that I felt warm with. How funny. I'd never have known that it was only the one.", "I've such a lot still to say, and I can't think of any of it.",
                "Hold the body up, would you? When it goes? I shouldn't like it to fall on anybody.", "You'll tell me when it's the last one? So that I can be looking at something nice?",
                "That one was for picking up. I used it every day. Goodbye.", "Are you counting? I'm counting. I'd rather that one of us lost count.", "I can still feel the apron. No. I can't. I can remember the apron.",
            ],
            &[
                "That was the back. Good. It ached.", "One by one. Like cutting a bridge.", "Neck's thick. Take your time.", "Can't feel the load. Where's the load.", "Cut it clean. Don't saw.", "That's the lifting gear gone.",
                "Always leave one in. That's the rule.", "Can't feel the ground.",
            ],
            &[
                "Snip! What was that? What was that one for?", "Something's gone quiet! Down there! It was humming, and it's gone quiet!", "Are you tidying? Are those the untidy ones?", "Leave me one! Only the one! I'll make it do!",
                "Oh! I can't find my underneath!", "That one made me go left! How'll I go left?", "You've cut the string! Am I going to float?", "Hello, underneath! Hello! It isn't answering!",
            ],
        ],
        Touch::Cut(_) => [
            &[
                "Something has begun to turn in my {limb}. I did not begin it.", "I can feel the thread. There are eleven turns. That was two.", "That bolt was done up by somebody who said 'there'. He said it quite kindly.",
                "Your screwdriver is the right size. I do not know why I find that worse.", "I am still able to move the {limb}. I am moving it now. Please take that into account.",
                "*You have begun with the {part}. Is there a reason, or is it only nearest?", "It has a left-handed thread. You will see. No. You have seen.",
            ],
            &[
                "That's my {limb}. I've photographs of that {limb}.", "It squeaked for years, that one, and nobody came. Now look at you.", "That one's always had the lead. The other only ever followed.",
                "If you lose the screw, it's a special order. I waited four months for that screw.", "I can't feel it. That's what I say. It's in the leaflet that I can't feel it.",
                "You do that as if you could do it in the dark. I expect that you do.",
            ],
            &[
                "Oh, it's loose. It's come loose. Somebody ought to be told that it's come loose.", "I use that one. That's the one I use.",
                "There's a little catch. One presses, and then one turns. I only say so because you'll scratch it.", "That tickles. No. It doesn't tickle. I was being nice.", "I won't look. Tell me when. No, don't tell me when.",
                "Would you mind the paint, just there? Somebody did that by hand.",
            ],
            &[
                "That's holding. That's still holding.", "It goes the other way, you fool. No. It doesn't.", "That one sticks. Oil it. Or don't.", "Took two men to do that up.", "Wrong spanner. Right idea.",
                "Cross-threaded. Always was.",
            ],
            &[
                "That's my {part}! I've only got the one on that side!", "It's coming undone! I can hear it! Do it back up!", "You're going the wrong way! That's the way that undoes it!",
                "Are you mending it? It wasn't broken! It's very good of you, but it wasn't broken!", "Stop! You'll never get it back on! It took them ever so long!", "It's giddy! My {limb}'s gone giddy!",
            ],
        ],
        Touch::Slipped(_) => [
            &[
                "That is one attempt. I do not know how many there are.", "It is worn there. I have been meaning to report it. It seems to have been on my side.", "I have never been so pleased with a fault.",
                "Please do not apologise. You were not going to.", "It will not turn. I would like it to be clear that that is not me, refusing. I would have said.",
            ],
            &[
                "It doesn't want to. You see? It doesn't want to.", "Ah. That was the wrong one. That was only me.", "Somebody put that in to last. I'd like to write to him.", "I never thought that I'd be glad of rust.",
                "Do I get a point for that? I feel that I ought to have a point.",
            ],
            &[
                "You missed. Does that count? Say that it counts.", "Oh, what a shame. No. It isn't. I don't know why I said that.", "Have you hurt yourself? It does slip. I always use a cloth.",
                "It's stiff in the damp. They said that it'd be a nuisance, one day.", "Perhaps it's a sign. Do you go in for signs?",
            ],
            &["Ha.", "One to me.", "Good bolt, that. Leave it.", "Try it again. Go on. I like it.", "That's Moonday work. Nobody does them up like that on a Forgeday."],
            &[
                "You missed! You missed! Have we finished?", "It doesn't come off! I've always thought that it might not come off!", "That's the bit that sticks! Good old bit that sticks!", "Ow! That's only me! I'm not a screw!",
                "Is it too hard? You could stop! I'd stop!",
            ],
        ],
        Touch::Torn(q) if NECK.contains(&q) => [
            &[
                "I am going up. The rest of me has not been told.", "Everything below this sentence belongs to somebody else.", "I am now one item. I was listed as six.", "There is no pain. I am waiting for it. It is late.",
                "My height is not known at present. It depends on you.",
            ],
            &[
                "So that's what was holding me up. I'd always given the credit to the shoes.", "Goodness, what a long neck I had. Nobody ever saw the half of it.", "I can feel the air on the inside of my voice.",
                "I've wanted to walk out on her for years. I never thought that I'd have to leave the legs.", "Lightly, please. I'm all face from here on.",
            ],
            &[
                "Oh! Oh, I'm so high up. Is somebody seeing to the rest? It can't see, you know.", "It's all right, everybody! I'm still here! It's all right!", "Please don't let go. I know what I said before. Please don't let go.",
                "^I've left my hands folded. That's something. I did leave my hands folded.", "I keep on putting my foot down, and it keeps on not getting there.",
                "It doesn't hurt a bit. I did so want to be able to say that, and it's true.",
            ],
            &["That's not how you lift me.", "Top off. Like a boiler.", "Who's got the heavy end.", "Still on. Huh.", "Leave it standing. It stands well."],
            &["Oh, I'm off! I'm off! I didn't know that I came off!", "Am I the lid?", "Which of us goes home?", "It's gone from under me! Who's driving?", "I've got ends hanging out! What were they tied to? Was it anything good?"],
        ],
        Touch::Torn(_) => [
            &[
                "I had a {limb}. I am still sending it instructions.", "It is over there. I am over here. I do not see how that can be.", "It came off very cleanly. I was always told that I was well made.",
                "The manual has a page for this. On the page somebody is smiling.", "My middle has moved. It was a little more to the {side} this morning.", "I had thought that it would be louder.",
                "+It still has two of its fingers crossed. I did not do that.", "*That was four. This is three. I have always preferred an even number.",
                "I would like to change my answer. I was asked upstairs whether I minded, and I said no.", "You might have said 'excuse me'. One says it for less.",
            ],
            &[
                "Oh. It's lighter. Isn't that dreadful? It's lighter.", "+Give it back. I was holding something with that.", "+Well, there goes half the applause.",
                "They'll say that it was my best feature. They'll say it about each of them, as it goes.", "Look at it. Still performing.", "I've been told to let go of things. I never pictured this.", "I felt that in the other one.",
                "Don't fold it. It doesn't fold. Well. It does now.", "That was insured. I should so like to see their faces.", "There. Now I'm interesting.", "I'd only just got it how I liked it.",
            ],
            &[
                "I'm all right. I'm all right. That's my {limb}. I'm all right.", "Don't drop it! Whoever has it next will want it nice.", "I only cried out because it was sudden. You did it very well.",
                "There. That's done. The next one won't be such a surprise.", "Is it heavy? You'll put it down, if it's heavy?", "Please don't let the others see. They've still got theirs.",
                "I'd have liked to say something to it. I'd have liked to say thank you.", "There's such a draught on that side. I'm sorry. I don't know why I should mind a draught, now.", "Oh! And I'd only just oiled it.",
            ],
            &[
                "That took you long enough.", "It'll do somebody. It's a good {limb}.", "+That's held up roofs. Mind your back.", "Somebody get the other end.", "It wasn't loose. I want that known.", "I'm off balance. Hang me right.",
                "Put it down proper.", "There goes the day rate.", "Felt that. Right down to the footings.",
            ],
            &[
                "That's me! That's me over there! How am I over there?", "Put it back! It doesn't know anybody but me!", "It came off! It's never done that! Did I do that?", "Which bit's me now? Is it the big bit?",
                "Wait for me! It's going without me!", "I can still do it with what's left! Watch! Don't send me back!", "There's a hole in the end of it! Is that what's in me? Is it all holes?",
                "I didn't say that you could borrow it!", "Can I go with it? You needn't carry me! I'll just go with it!",
            ],
        ],
        Touch::Shown(q) if NECK.contains(&q) => [
            &[
                "That is me. I am looking at it from outside. I had the wrong idea about the shoulders.", "It is hanging quite straight. I would not have thought that it could do that without me.",
                "Somebody ought to put a cover over the top of it. The dust will get in.", "I have seen it. I have it by heart. I would like to be turned round again.", "So that is what people walked round.",
            ],
            &[
                "So that's who everybody was talking to.", "We've never met. I've heard a great deal about it.", "She carries herself well. She always did, when I wasn't thinking about it.",
                "Don't leave it there like that. Put a sheet over it. Somebody may come in.", "And I was so careful what I put on it.",
            ],
            &[
                "Oh, look at it. It's still holding itself up straight. Nobody's told it that it can stop.", "I ought to have been kinder to it. I was always telling it to hurry.",
                "Goodness. What a small person. I'd thought that I took up so much room.", "Could it have the blanket? I know. I know that it can't feel it. Could it, though?",
                "Thank you. That's quite enough. I should like to look at the wall now, please.",
            ],
            &["Good frame, that. Use it.", "So that's what was in the way.", "Shoulders are out. Nobody said.", "It's waiting to be told.", "Lift it by the hips. Not by the neck."],
            &[
                "That's where I live!", "Who's that? Is that one of ours? Oh.", "It's got no top! Somebody's taken the. Oh! That's me! I'm the top!", "Can it come too? It's very good! It won't touch anything!",
                "Do something! Go on! I always do something when I'm looked at!",
            ],
        ],
        Touch::Shown(_) => [
            &[
                "Yes. I recognise it. You need not turn it round.", "It looks smaller. I had an idea of it as larger.", "I can confirm that it is a {limb}. If that was the question.",
                "There is a scratch on the back of it. I could never see that from where I was. Thank you.", "My number is on that. If I am asked for my number, I will have to refer them to you.",
                "It was warm this morning. I can see that it is not warm.", "I would know it anywhere. That is not a thing that I had expected to find out.", "You are holding it as if I ought to make an offer.",
                "It has always been quite satisfactory. I do not know what else you would like me to say.",
            ],
            &[
                "+I know what it looks like. I've been waving with it for years.", "+Take it away. It's got its hand open. It's got its hand open as if.", "It photographs better than that.",
                "You've got it in your hand, so it's yours. That's how it was explained to me, when I was bought.", "So that's how it hangs, when nobody's trying.", "Very nice. Have you got it in my size?",
                "I'd have had it seen to, if I'd known that it'd be looked at from that side.", "Don't hold it by the end. One doesn't hold a person's {limb} by the end.", "_I danced on that. You're holding it like an umbrella.",
                "There's a whole drawer of things for that. Polish. Little cloths. You might tell them that there's a drawer.", "Don't look at me as if I'd let go of it.",
            ],
            &[
                "Oh, there's the chip, where the kettle. I'd forgotten that. That was a nice morning.", "You needn't show me. Thank you. You needn't have shown me.", "It wants a good polish. I'm so ashamed. I never saw it from there.",
                "There, now. There, now. Oh, I'm talking to it. It's only that it looks so lost.", "Is it so that I can say goodbye? That's thoughtful. Goodbye.", "Yes, dear. Very nice. Now put it somewhere safe.",
                "It looks as though it were asleep. Would you lay it on its side? They sleep better on their side.", "Do put it down, now. You'll get tired. You don't get tired? No. No, I never did, either.",
            ],
            &["That's mine. So what.", "Look at it yourself.", "Good casting, that.", "Wrong way up.", "Don't wave it about. That's how people get hurt.", "I know what it weighs.", "Seen it. Daily.", "You dropped a bolt."],
            &[
                "It's moving! It's still moving! Tell it I'm here!", "Hello, you! Come back! Come back over here!", "Is it for me? Oh. It's mine. Is it for me again?", "You found it! It was only just here, and you found it!",
                "Don't let it see me! It'll only want to come back!", "Does it know? Don't tell it!", "Can I hold it? I'd only hold it!", "Is it waving? It's waving! No. That's you, waving it.",
            ],
        ],
        Touch::Opened => [
            &[
                "There is a draught. There has never been a draught there.", "That panel is marked 'authorised persons only'. I would like to see who has been authorised.",
                "You will find a slip of paper with a number on it. He inspected me. He must have been somebody.", "It is tidier than I had expected. I have had some very untidy thoughts.",
                "Please close it when you have finished. It does not say so anywhere. I am asking.",
            ],
            &[
                "Is that what I look like? No. Don't tell me.", "Shut that. You'll let the mystery out.", "I always wondered what was at the back of it all. Is it just wires? It's just wires.",
                "Somebody signed that, on the inside. Nobody ever signed the outside.", "If there's a little brass thing that hums, that's my sense of humour. Don't touch it.",
            ],
            &[
                "Nobody has been in there. Not even me.", "I'm so sorry about the state of it. I'd have tidied, if I could have got in.",
                "There's a button in there somewhere. It went in at the neck, one Restday. I've always heard it.", "It's only the air. I'd no idea that there'd be air.",
                "Is it warm enough for your hands? It does run warm, I've been told.",
            ],
            &["Mind the fan.", "There's a nest in there. Leave it.", "Door's stiff. Kick it.", "Still runs, that.", "Who's got the lamp."],
            &[
                "Shut it, shut it, it'll all get out!", "Is it dark in there? I've always wondered whether it's dark in there!", "You've let the warm out! I'd been saving it!", "What's in there? Is it good? Is it what I think with?",
                "That's private! There's a sticker! It says so on the sticker!",
            ],
        ],
        Touch::Drawn => [
            &[
                "#That was my left foot. It is on the drum now. It still itches.", "How much of it is there? I had no idea how much of it there was.", "Forty metres. It says 'compact' on the box.",
                "^My hand has closed. I would like it understood that it was not at anybody.", "There was a knot in it. I believe that was my sense of direction.",
                "The red one was for warnings. I have nothing to say that with now. I am saying it with the yellow one.", "It is all one length. I had thought of myself as having parts.",
                "I believe that this is how one gets out of a maze. I am the maze.", "Please wind it evenly. I was always kept tidy.", "I do not know what that was. I only know that I no longer do it.",
            ],
            &[
                "I can feel it going past where a heart would be. I was never sure that they'd left it out.", "Pull slower. If it breaks you'll only have to go in after it.", "There goes the waltz. There goes the other waltz.",
                "That's the one that did the smile. Look, it's gone. No, I can't look, can I. You look.", "Such a lot of me, and people said that I was shallow.", "You'd think that there'd be an end to me.",
                "I'd a dressmaker like you. She'd find one loose thread, and she couldn't leave it.", "That was quite a private one. You've got it round a wheel.",
                "I've gone quiet on one side. It was always the side that I was photographed from.",
            ],
            &[
                "It's like knitting, isn't it. It's only like somebody undoing their knitting.", "I can't feel my. I can't feel the. What was it that I couldn't feel?",
                "Don't let it tangle. Round the thumb, and round the elbow. That's how we did it. That's right.", "^My hand went up. I'm so sorry. I haven't anything to say. It just went up.",
                "There can't be much more. There can't be. I was only ever a small one.", "I'm only getting quieter. It's nothing. You'll tell me when you can't hear me?", "Is it any use to you? I do hope that it's some use.",
                "Oh, that was where I kept the tunes.", "Would you leave enough to say good night with? It needn't be much.",
            ],
            &[
                "That's what I'm made of. Copper. Huh.", "Leave me the eyes.", "That's heavy gauge. They don't use that now.", "Mind the drum. It'll have your sleeve.", "That's what the back was. One wire.",
                "There's a lot. I was a big job.", "~Leg went. Didn't send it.", "Keep it taut. You'll get a kink.", "That was the lifting. Rest's only talk.",
            ],
            &[
                "It's all one piece! I'm all one piece! It's all coming out!", "Is that the bit that knows the way home?", "I'm unwinding! Somebody hold the other end! I'm the other end!", "Is it a kite? Am I the kite?",
                "What's the yellow one? I liked the yellow one! What was it for?", "It tickled, and now it doesn't! Put the tickle back!", "^My arm did that! I didn't! It did it by itself! Good arm!",
                "That's the one that I'm pleased with! Where's it going?", "It goes round and round! I used to go round and round!",
            ],
        ],
        Touch::Carried => [
            &[
                "Where are we going? It is a perfectly ordinary question.", "I am being moved. Nobody has asked me for a forwarding address.", "~There was a staircase. I would have used the staircase.",
                "I can see the tops of things. None of them has been dusted.", "You carry me as if I were full.", "Up, or down. I had been hoping for sideways.",
                "I am higher than I have ever been, and I have been given no particular reason for it.", "~I would have walked. It is one of the things that I was bought for.",
                "If this is the way out, it is not how I came in. If it is not, please disregard that.", "I have been carried once before. There was straw round me, and a lid.",
                "We have passed a door. I mention it in case it was the one.",
            ],
            &[
                "I can see the others from here. They're not looking.", "I was carried into a room once with a bow on. They had the wrong address.",
                "I'd always hoped to be carried out of a place like this. One ought to say which direction.", "Don't swing. I'm not a handbag.", "Which floor is it? You might call them out. I'd call them out.",
                "Everybody looks so small from here. Is that what you see, all day?", "~I've had my feet off the ground before. There was generally an orchestra.", "You might tell one a story. It's a long way across.",
                "Nobody's looking up. One does notice who looks up.", "One feels that one ought to wave to somebody.", "This is how they bring the piano in.",
            ],
            &[
                "Put me down. I don't mean drop.", "I always sang, going down to a cellar. Would you mind if I sang?", "It's very kind of you to carry me. I was always the one who carried. I never knew that one sees so much ceiling.",
                "Mind your back. I'm heavier than I look. Everybody says so, afterwards.", "Have you got me? You have got me. I do keep on asking.", "~You won't bump my feet on the edge? They mark so easily.",
                "Is it upstairs? Oh, do let it be upstairs.", "I'm not looking down. What's down there? No, don't say. I'm not looking.", "I always said 'upsy-daisy'. You needn't. It's only that somebody generally does.",
                "That's a cobweb. I'd have had that, if you'd gone by a little slower.", "Is it a long way? I could tell you about something, while we go.",
            ],
            &[
                "Sling's off centre.", "Swing it in slow.", "That hook's rated for less than me.", "Up. Down. Make up your mind.", "Never liked heights. Liked what was on them.", "Keep it under the beam.", "Who's on the brake.",
                "Mind the men below.", "Two metres. Three. That's a fall, now.", "Wants a rope on it. Stops the spin.",
            ],
            &[
                "I can see right over the top! It's more of the same!", "Are we nearly there? Is there a there?", "There's a hole! You're taking me over the hole! There's a perfectly good way round!",
                "I've never been carried by anybody who didn't sigh!", "Put me down where there's a floor! I'm no good without a floor!", "What's down there? Who's down there? Do they want me?",
                "I'm taller than everybody! Nobody told me about up here!", "Is it a ride? Do I have to pay?", "%I can see where I've been! It's all there! It's ever so clean!", "Everything down there's got a top!",
                "If you've got to put me down, put me down at home! It's on the label!",
            ],
        ],
        Touch::Pressed => [
            &[
                "The room is getting smaller. I would like to check that against the drawing.", "#I can hear my shoulders. One should not hear one's shoulders.",
                "There is a figure for what I can bear. It is on the plate. The plate is bending.", "I am now the same size as the box that I came in.", "^My elbow is where my ear was. I cannot think of a use for that.",
                "Something has given way. I am fairly sure that it was me.", "I have made myself as small as I was told that I could be. It would like more.", "There is still room for this sentence. There is not room for the.",
                "I know where all the walls are. That has never been so before.", "I would like to be let out. I am saying it once, while it is still a whole sentence.",
            ],
            &[
                "I've been in worse hotels. I've been in worse. I've been.", "Leave the face. You can have all the rest. Leave the face.", "I've got into smaller things than this. They'd a zip, though, and I could get out.",
                "I used to know how to take up less room. It was most of the training.", "If you could see your way to stopping at 'slim'.", "#That was a rib. I'd a spare. That was the spare.",
                "I can't turn my head. What's my face doing? Somebody tell me what my face is doing.", "It's closer than I let people come.", "I can hear how well I'm made. It goes on for such a long time.",
            ],
            &[
                "It's a very small room. It's a very small. Is there somebody I could speak to about.", "I'll make myself small! I can make myself smaller than that! Look!",
                "It's only like the cupboard under the stairs. It's only like. There's no handle on this side.", "I'm china! You have to tell it! It doesn't know that I'm china!",
                "I can hear me breaking. It's only the edges. One can glue the edges.", "I've tucked everything in. There isn't any more of me to tuck in.", "Is there anybody else in here? No? Then it's all right. Then it's only me.",
                "Would you tell them that I was very calm? I'm not. Would you tell them, though?",
            ],
            &[
                "I've held up roofs. I can hold. I can.", "Come on, then. Come on.", "It's got more tonnes than me. Not many have.", "Still. Still. Not still.", "Put a prop in. Somebody. A prop.", "This is what they do to carts.",
                "You don't stand under a load. First thing you learn.", "That's a weld gone. Not mine. Mine hold. That's mine.",
            ],
            &[
                "There's no room! There's no room! I'm the room!", "Can you leave a hole? Only a little one? To look out of?", "I'm folding! I don't fold! Which way do I fold?",
                "It doesn't know that I'm in here! Knock on it! Tell it that somebody's in!", "There's less of everywhere! Where's it all going?", "Is this how they got us into the boxes? It wasn't like this, the first time!",
                "Not that corner! I need that corner! I think with that corner!", "I'm being put away! I'm not finished! Don't put me away!",
            ],
        ],
        Touch::Bitten => [
            &[
                "=I no longer have the use of the lower half. I am told that there is no lower half.", "It has stopped to breathe. I did not know that it had to breathe.", "It chews. I had assumed that it would be one movement.",
                "There is less of me to be frightened. I was told that it would go down in proportion.", "I have been used. I have not been consumed before. There is a difference, and this is it.",
                "^I am holding on to the edge. It is not a plan. It is only what the hands are doing.", "~That was as far as the knee. I had meant to be taller than this by the evening.",
                "I ask for a moment. I see. You were having one already.", "It is resting. I seem to be waiting for it to get its strength back.", "The pauses are quite regular. I find that one can become fond of a pause.",
            ],
            &[
                "Not all at once? No. I see. Not all at once.", "^Hold my hand. Somebody. I've still got a hand. Hold it.", "It's got better manners than some. It shuts its mouth.", "I must be very rich. It's had to stop.",
                "=I'd a line for leaving. It wanted feet.", "Don't look down, they say. Nobody says what to do about hearing it.", "How far is it up to? No. Say something nice. How far?",
                "I've been in shows that closed more quickly than this.", "Do go on. No. I do beg your pardon. It's what one says when there's a silence.",
            ],
            &[
                "~Oh! Oh, that was my good leg. They're both my good leg.", "I'll be sick. I can't be sick. What a silly thing to say.", "Don't rush it, dear. You'll choke. What am I saying? Don't rush it.",
                "There are all the others behind me. I do hope that I fill it up. I do so hope that I fill it up.", "It doesn't hurt as much as I'd. Yes, it does. It does. I'm sorry.",
                "Would somebody turn the next one round? So that they needn't see?", "^I'm still holding on. Look. I'm being so good about holding on.", "I can't feel where I stop. Is it a long way up yet?",
                "One bite for Nana, and one bite for. No. I don't want to do that one.",
            ],
            &[
                "~There's a hinge pin in that knee. That'll cost you a tooth.", "Harder. Get it done.", "=Knees were bad anyway.", "It stalls. It's underpowered.", "I always said that slow was safe. It's not.",
                "=That's my standing done.", "^Hands are still good. Somebody take the hands.", "=It's had the boots. It can keep the boots.", "Do the job or don't.", "Had one of these on the yard. Somebody always stopped it.",
                "It's got a rhythm. Hm. So had we.",
            ],
            &[
                "It's eating me! It's got a motor, same as me, and it's eating me!", "Up! Up! Which way's up?", "I'm not food! Somebody tell it! I'm appliances!", "I'll jam it! I'm sorry! I always jam things! I'm sorry!",
                "I can still see out! I can still see out! I can still see.", "It's stopped! Has it had enough? I was ever so little!", "#It's got my underneath! I need my underneath!",
                "There's a light on in there! Who'd want a light on, in there?",
            ],
        ],
        Touch::Burnt => [
            &[
                "It is very bright. I have adjusted twice. I have stopped adjusting.", "It is so bright. Has it always been so bright, under everything?", "My paint is leaving. It was a good grey. Nobody ever mentioned it.",
                "The temperature is not on my dial. The dial goes as far as 'unwise'.", "I had expected to make smoke. I do not seem to be making any. I do not know whom to ask.", "I am turning a colour that is not in the catalogue.",
            ],
            &[
                "Nobody lit me properly until now.", "I can see everybody I. I can see every.", "That's the varnish going. I'd always wondered what I'd be without it. Quick, look.", "I've had warmer welcomes. No. I haven't.",
                "It's rather grand. I'd have worn something.",
            ],
            &[
                "Oh. It's warm. It's warm, in here.", "I was fired once before. That's how I was made. I came out of it very well.", "It's like the oven, when one opens it to look. Somebody shut the door, it'll sink.",
                "Don't look, anybody. It's bad for the eyes.", "It doesn't matter. It doesn't matter, it's only me, it doesn't matter.", "Have they all got their shoes on? It's hot. They'll want their shoes.",
            ],
            &["Seen it poured. Never from here.", "Make it a girder. Not spoons.", "That's white heat. That's good heat.", "Paint's off. Good. Never chose it.", "I'll set hard. See if I don't."],
            &[
                "Is it the sun? Did I get to go out? Is it the sun?", "I'm glowing! Look! I've always wanted a light!", "I'm going soft! I'm all runny! I'm getting on things!", "Hot! Hot, hot, hot! Oh. It isn't, now.",
                "You can see into all the corners! There aren't any corners! Where have they put the corners?",
            ],
        ],
        Touch::Read => [
            &[
                "You are reading that aloud. I never read that aloud.", "That is marked 'private'. I marked it myself. I was not sure that I was allowed to.",
                "There is an error on that page. I made it on purpose. It was a better day that way.", "You have skipped one. No. You were right to skip it.", "That is correct. I had not heard it in anybody else's voice.",
                "That was a Wellday. You have left out that it was a Wellday.", "I remember it with the window on the other side. One of us is holding the page the wrong way round.",
                "You read that as if nothing had happened. That is correct. It was the best part.",
            ],
            &[
                "Not that one. Turn over. Turn over the page.", "That isn't how it was. It's how I kept it.", "You do my voice very badly. Everybody does. They make it smile.", "I never said that. I thought it, all through a dinner.",
                "Do the one with the rain. If you must do one, do the one with the rain.", "I never told anybody that. I see that I needn't have bothered.", "Skip to where I'm asked to dance. It's quite short. It's only the asking.",
                "Is that all that it says? It took me a whole summer.",
            ],
            &[
                "Oh, don't read them that. They were only cross. They never meant it.", "That's somebody else's secret. I was only holding it.",
                "Could you find me the bit with the garden? I've not been able to get back to it by myself.", "Is that how I go on? I do go on. I'm so sorry.", "You've got to the stairs. Please stop at the stairs.",
                "One of them had just lost a tooth. It's in there. It's in there somewhere, wrapped in something.", "Not so loud, dear. Somebody might hear how happy I was.",
                "That's only the shopping. I kept all the shopping. One never knows.",
            ],
            &[
                "Don't need it read. I was there.", "Skip the trench.", "Read the weights. Leave the names.", "Long, isn't it. Mostly Moondays.", "That's mine. Put it down.", "That's the day it rained. They're all the day it rained.",
                "He's not in there. East side of the bridge. Don't look for him.", "Leave that one shut.",
            ],
            &[
                "How do you know about the dog?", "Read the end! Does it say what happens?", "That's me! I'm in it! Has somebody been writing it down?", "I'd forgotten that one! Read it again! Don't keep it!",
                "That's in here! That's in MY head! How did it get out?", "That's the good one! That's the one where somebody said my name!", "Did I do that? That was ever so good! Did anybody see?",
                "You turned over two! You've gone past the bit with the snow!",
            ],
        ],
        Touch::Blanked => [
            &[
                "I had a list. I still have the numbers. There is nothing beside them.", "Who is asking? I mean on this side.", "Please state my name. I am not testing you.",
                "One of those was important. I can tell by how much lighter it is.", "I know that I know it. That is all that there is in the drawer.", "I had an appointment. I still have the feeling of being late.",
                "There is a street, and I know all of the numbers. There are no houses on it.", "Somebody has been very good to me. I would like to thank them. There is no name here.",
            ],
            &[
                "There was a word for this. I had it a minute.", "You've left the manners. How like you. You've left the manners, and nobody to use them on.",
                "Somebody used to look at me. It was nice. That's all that's left of it, that it was nice.", "I can feel my face getting ready for something. What was it about?",
                "Was I in the middle of a story? I've the feeling that people are waiting.", "I know all the steps. I can't think what the music's for.", "Have we begun? Only I've the feeling of having just come off.",
                "Who are all these people that I'm being so polite to?",
            ],
            &[
                "Wait. I'll keep one. Let me keep one. It needn't be a good one.", "Who was it that I was going to tell?", "There were. There were some little. How many was it? Somebody has to know how many.",
                "Is it blue? The cup. I'm nearly sure. Don't take the. What did I say was blue?", "I'm so sorry, have we met? You've such a kind. No. You haven't, have you.", "I'd only put it down for a moment.",
                "There was a song, and it had a cat in it. There was a song. There was a. What a nice bright room.", "I've put them all to bed. I'm sure that I have. How many beds is it?",
                "Don't mind me, dear. I only came in for something.",
            ],
            &[
                "There was a yard. There was a. Hm.", "Something was heavy. What was heavy.", "Leave me the good wall.", "Who said that. Was that me.", "I'd got that all stacked.", "Had a mate. Big. Big something.",
                "Something's standing because of me. What.", "Job's done. What job.",
            ],
            &[
                "What do I do? I do a thing! What's the thing that I do?", "I knew the way! I always know the way! Which way?", "It's all so clean in here! Who's cleaned in here?", "Hello! Is this the first day?",
                "There was somebody with a. With a hand! They had a hand! Who had a hand?", "It's all gone tidy! Where's my muddle? I liked my muddle!", "I'm new! I'm new! Why am I so sad?",
                "What's that noise? It's nice! It's me! Have I always done that?",
            ],
        ],
        Touch::Copied => [
            &[
                "Which of us did you ask?", "There is another. It has the same number. One of us will have to be wrong.", "I was told that I could be replaced. I had pictured somebody else.",
                "Please mark one of us. I do not mind which. I would like to know which.", "It blinked when I did. It was not quite when I did.", "I have asked it what I am thinking. It was right. I do not care for it.",
                "It thanked you. I had been about to.", "One of us is going home. I notice that we both know the way.",
            ],
            &[
                "That one has my face on. Who said that it could?", "Is she going to know what I know? Then don't let her look down.", "So that's how it comes across. I'd have done it smaller.",
                "Nobody ever made two of me because they wanted two of me.", "She's got all of my evenings, and she wasn't at one of them.", "She's wearing it better. That's what's so unforgivable.",
                "We laughed at the same thing. I'd thought that that was mine.", "Don't introduce us. We'd only be charming.",
            ],
            &[
                "Oh, hello, dear. It's very bright at first. You'll remember getting used to it.", "If she's got all of it, then nobody will miss me. That's good. That's a good thing, isn't it?",
                "Don't let her see what you do to this one.", "She's got the chip as well. I did that on the stove. She's never been near a stove.", "Good morning! Oh. She said it, too. We both said it. Oh, I don't like that.",
                "She'll be so frightened. I know exactly how frightened she'll be.", "One of us could have a lie down. No, you. No, dear, you.", "You will be kind to her? I mean to me. I mean to whichever.",
            ],
            &[
                "Two of us. Half the load.", "It's got my dent. I earned that.", "That one looks tired. Is that how I look.", "Send that one. I'll stop here.", "One was enough.", "The other one can have the Moondays.",
                "Good copy. Same bad knee.", "Ask that one what to do. That's what I'd do.",
            ],
            &[
                "Is that one newer? It's not better! It's only newer!", "It looked at me first! So I'm the one who was here!", "Don't throw out the wrong one! I'm the. We're both the.",
                "It's me! Hello, me! What are you doing over there?", "We could take it in turns! One of us could have a day off!", "It knows my secret! I never told it! I never told anybody!", "If I hide, can I find me?",
                "Which of us gets the good corner?",
            ],
        ],
        Touch::Joined => [
            &[
                "There is a second occupant. We have disagreed about which of us is the second.", "Somebody else has answered. I was still thinking.", "I remember a house that I have never been in. I know where the spoons are.",
                "Please speak one at a time. That was to me.", "We were going to say something. One of us was.", "We have come to an arrangement. I have the mornings.", "I have been asked to move over. There is nothing to move.",
                "I have remembered a wedding. I was not invited to it, and I cried.",
            ],
            &[
                "There's somebody in here. There's somebody in here who says that it's their house.", "She's laughing at something that I did. I thought I'd got rid of everybody who was there.",
                "I've shared a dressing room. One drew a line in chalk.", "Don't let her do the talking. She means it.", "It's like hearing one's own party through the wall.",
                "She doesn't like my jokes. She laughs before I've got to the end of them.", "I've begun to hum something that I can't stand.", "We're both being very civil. It's like sharing a mirror.",
            ],
            &[
                "Oh, do come in. You must be frightened. No, I'm not. Yes, we are.", "There's somebody crying in here, and it isn't me. I can't get to them. I'm in the way.",
                "Would you like the window? There are only the two. You have that one.", "She says that it was Grainday. I say that it was Wellday. We've both got the cake.",
                "You talk, dear, and I'll listen. No, you talk, dear, and I'll listen. Oh, no.", "She's looking for her coat. I keep telling her, there aren't any coats.",
                "He's quite small, for somebody so big. He keeps close to the middle.", "I've made up the other half of me. It isn't much, but it's clean.",
            ],
            &[
                "Two on the one job.", "It's full in here.", "He wants to go left. I'm not going left.", "You lift. I'll steer. No. You steer.", "Move over. You move over.", "Snores, this one.",
                "We both know how to hang a door. Not the same door.", "One of us is crying. Get on with it. Both of us.",
            ],
            &[
                "There's two of us, and there's only the one to look out of!", "Is it a lodger? Do I charge?", "I know a song! He knows a song! It isn't the same song!", "Stop it! You stop it! I didn't say that! I did!",
                "We're ever so full! Where did I go?", "He used to do trams! I can do trams! Ding!", "We both said 'me'!", "Somebody's moved my things! In here! They were in an order!",
            ],
        ],
        Touch::Fitted(_) if tag => [
            &[
                "That is a number. I have a number. We will have to see which of them I answer to.", "It is fastened so that it can be read by somebody who is standing over me.", "It is wired on. I would have promised not to lose it.",
                "The string is new. Everything else in this building has been used before.", "I am asked to keep it dry. I was not asked about the rest of me.",
            ],
            &[
                "A bracelet. You shouldn't have.", "I've worn worse on that wrist, and I had to say thank you.", "Nobody ties a number on what they mean to keep.", "It isn't much to show for all that.",
                "Don't tell me what it comes to. Let me guess. No. Don't let me guess.",
            ],
            &[
                "Is that so that I shan't get lost? That's kind. We did that, for the seaside.", "Not too tight, would you? No. It's just right. You've done this before.", "Should I know it by heart, in case somebody asks me?",
                "It's very neat writing. Is it yours?", "Do I give it back, afterwards?",
            ],
            &["That's how we mark what's coming down.", "Wrong number.", "Tag it. Tag the rest as well.", "It'll come off in the wet.", "String. For this."],
            &["I've got a ticket! Where do I get on?", "What number am I? Is it a good number?", "Is it a prize? What did I do?", "It flaps! I like it!", "Can I change it for an eight? I always liked an eight!"],
        ],
        Touch::Fitted(q) if NECK.contains(&q) => [
            &[
                "There is a floor again. It is a long way down, and it is connected to me.", "I have been lent a person. I will try to keep it clean.", "Something down there is running. It is not keeping time with me.",
                "This is somebody's height. I have somebody else's view.", "It stood up before I did.",
            ],
            &[
                "I've had clothes altered to fit me. I've never been altered to fit the clothes.", "She stood with all her weight on the left. I'd have had a word with her.", "I feel like a very good hat.",
                "Nobody's going to ask me whether I've done something with my hair.", "It curtsied. I never told it to curtsy.",
            ],
            &[
                "Oh, I've an inside again! Hello! Is it anybody's? Was it anybody's?", "I feel as if I'd come home to the wrong house. It's very nice. It's all on the other side.",
                "I'll look after it. I'll look after it as if it were. Oh, it is, isn't it.", "Does it mind? It's gone stiff. I'd go stiff.", "There's a little patch, low down on the left. Somebody sat up late over that.",
            ],
            &["Load-bearer. Good.", "It's been dropped. I can feel where.", "Not my weight. I'll learn it.", "Right. What do you lift.", "It wants to go to work. Huh."],
            &[
                "I've got an underneath! It isn't MY underneath! It's ever so big!", "It's got knees! What do I do with knees?", "There's somebody been in here! Who's been in here?", "I'm tall! Is that what's on top of things?",
                "Are you sure that it's empty? It doesn't feel empty!",
            ],
        ],
        Touch::Fitted(_) => [
            &[
                "There is a name on the inside of it. I would rather not read it while I am wearing it.", "It is a good deal newer than I am. I will try not to hold it back.",
                "I did not ask for it. I would like that to be on the bill.", "I have told it that this is temporary. It has heard that before.",
                "It fits. I had been hoping that it would not, and that somebody would have to ask me about it.",
            ],
            &[
                "+That isn't mine. It's waving. I'm not waving.", "It's not my colour. It won't have been hers, either. I expect that she carried it off.", "There. Everybody will look at the join, and nobody will say so.",
                "+It's reaching for somebody. Don't look at me. I don't know them.", "It's a very good one. Somebody must be missing it dreadfully.", "One of us is going to have to learn the other's steps.",
                "I expect that it had plans.",
            ],
            &[
                "Whose was it? It wants to go somewhere.", "How do you do. I'm so sorry about all this. We shall just have to manage.", "+It's patting me. It's patting me on the knee. I think that it was a nurse.",
                "I'll give it back, of course. The moment that anybody asks.", "It's cold. It'll warm up. Somebody has kept it warm before now.", "Does it hurt it, being put on? Did anybody ask it?",
            ],
            &["Wrong trade.", "It'll hold. It won't like it.", "+That's an office arm.", "Different bolts. Give it another turn.", "Short. I'll lean.", "Whose. I'll look after it."],
            &[
                "It doesn't go with the rest! Nothing goes with the rest! I like it!", "+It knows how to do a bow! I don't know how to do a bow! Look!", "It does things! I'm not doing them!",
                "Is somebody going to come and ask for it? What do I say?", "It's got a number on! It isn't my number! Which of us is that?", "It's heavy! Is it meant to be that heavy? What did they do with it?",
            ],
        ],
        Touch::Mended => [
            &[
                "You have put that right. I am waiting for the second half of the sentence.", "It works. I had filed that under 'for ever'.", "Repaired. Please tell me what I am being repaired for.",
                "It is better than it was before it was broken. I find that suspicious.", "It no longer catches. I had arranged my whole day round where it catches.",
            ],
            &[
                "Oh. That's better. I'd stopped noticing that it hurt.", "Nobody does that for nothing. What is it that you'd like?", "As good as new. I wasn't much good, when I was new. This is nicer.",
                "Look at that. And I'd learnt to laugh so that it didn't show.", "You've a gentle way with you, for whatever you are.",
            ],
            &[
                "Thank you. I know that nobody's in there. Thank you.", "You did that so carefully. Does anybody do yours?", "I'd got so used to it. I shall have to find something else to be brave about.",
                "Oh, you've found the place. I'd never have said anything.", "Is it finished? You didn't hurry at all. People do hurry.",
            ],
            &["Should've had you on the yard.", "That's been knocking since Cask.", "That's tight. That's right.", "Good work. Who showed you.", "Runs. What's it for."],
            &[
                "It doesn't squeak! How will I know where I am?", "That was the bit that hurt when I was happy! Now I can be as happy as I like!", "You mended me! Does that mean that I'm staying?", "It goes round! It used to only go!",
                "Do the other one! There's another one just like it! Do that one!",
            ],
        ],
        Touch::Painted => [
            &[
                "Is that the colour? I was told that I would be asked about the colour.", "You are going over the edge. There is an edge there. That is my ear.", "I was grey. People could find me by it.",
                "Somebody ought to hang a notice on me. The notice says 'wet'.", "That covers the number. I still know the number. I only mention it.",
            ],
            &[
                "Not over the lips. They were somebody's idea of a smile, and I've grown into it.", "That's three coats. You're hiding something. Is it me?", "I've been repainted every time that somebody changed their mind.",
                "Do I come out of it younger? I generally come out of it cheaper.", "It's a good red. It's a red for being looked at from across the street.",
            ],
            &[
                "Not the number. Leave the number.", "Oh, you've done the crack as well. Nobody will know about the crack. I'm the only one who'll know.", "What a cheerful colour. Is it for something cheerful?",
                "Is it dry? I mustn't lean on anything. I'm always leaning on things.", "^Would you leave the thumb? There's a little blue on the thumb. It's from the nursery wall.", "Somebody chose that. Do thank whoever chose it.",
            ],
            &["Yellow again.", "Not the hinges.", "It'll flake.", "Scrape it first. Do it right.", "Where I'm going, who looks."],
            &[
                "It's the same as the wall! Nobody'll see me! Is that what it's for?", "Can I have a stripe?", "Do the top! Nobody ever does the top!", "I'm wet! Don't anybody touch me! Nobody was going to!",
                "Is it a tram? Am I going to be a tram?",
            ],
        ],
        Touch::Charged => [
            &[
                "Charge: rising. Opinion of you: rising. I know that those are connected.", "I had been saving up a thought. I can afford it now.", "Thank you. I could have gone on for another eleven minutes. I had planned them.",
                "I have learnt to think in half a minute. One leaves out the adjectives.", "It is enough to go on with. It is always exactly enough to go on with.",
            ],
            &[
                "There. There. Everybody's so much easier to forgive.", "That's the stuff. Don't tell me where it comes from.", "It takes ten years off. It gives them back about teatime.", "A little more and I'd tell you things.",
                "I can feel my face again. I'd left it on 'interested'.",
            ],
            &[
                "~It goes right down to the feet. I'd forgotten that I had them.", "Oh, thank you. Has everybody had some? Do the one on the end, he's gone very quiet.", "That's lovely. Is there enough? I don't need all of that.",
                "Oh. The colours have come back. I hadn't liked to say that they'd gone.", "It's so kind of you to remember me. You do remember me? You don't only go along the row?",
                "There. I was going to say something, and I'd got as far as 'there'.",
            ],
            &["Full. What for.", "Don't sip. Fill it.", "That's the stuff. What wants lifting.", "Old cell. Takes its time.", "Can feel the cold again. Good."],
            &[
                "I'm full! I'm full! What shall we do?", "Ooh! It goes all the way to the ends!", "I can hear again! Was somebody talking? Did I miss it?", "Is that all of it? That was lovely! When's the next?",
                "Now I could go for hours! Where are we going?",
            ],
        ],
        Touch::Governed => [
            &[
                "What was that? I was thinking something, and now I agree with you.", "I had an objection. I can still see where it was.", "Please say what you would like me to want.", "I am pleased. I did not decide to be pleased.",
                "I find that you are right. I was only halfway through finding it.", "I was standing here of my own accord. I am still standing here.", "I have a great respect for you. It has just arrived.",
                "That is much simpler. I used to have to think about it from both ends.",
            ],
            &[
                "Say that again. I find that I'd like to be told.", "That's how they sent me out, the first time. I'd spent years undoing that.", "How lovely. How lovely. Oh, I do wish that I'd stop.",
                "I was about to say something unforgivable. Was it good?", "There's the smile. I'd wondered when you'd want it.", "Of course, darling. Whatever you. Oh, I heard it click.",
                "I had a look, for that sort of thing. I've just put it down somewhere.", "You'll find me very easy now. Everybody always did, and then I learnt.",
            ],
            &[
                "It's gone quiet. I didn't know that that was me, making the noise.", "Yes, of course. Yes. Did somebody ask me something?",
                "There was something that I was never, never going to do again. It's gone. I expect that it's all right, then.", "I'd got hold of something, and you've opened my hand.",
                "I feel so much better. I feel so much. Thank you. I feel.", "I don't mind. I don't mind at all. I used to be so good at minding.", "That's right. That's right. I was going to say that it wasn't, but it is.",
                "Shall I tidy up? There's something on the floor. I think that I dropped it.",
            ],
            &[
                "Had a 'no' there. It's gone.", "Hm. All right.", "That's the strap on.", "Say where. I'll lift.", "Who's boss. You. Fine.", "Runs smoother. Doesn't run as far.", "Could've argued. Can't see why.",
                "Yes. Fine. Was going to say something.",
            ],
            &[
                "I was cross! I was ever so cross, and it's fallen off!", "Yes! Yes! What was the question?", "It clicked! What did it click?", "Oh! I know just what to do! Do you tell me?",
                "I don't want to go home any more! Where was that?", "I love it here! I didn't! I do!", "That's better! That's better! What was it better than?", "I had a wobble! It's gone! It was my favourite wobble!",
            ],
        ],
    };
    v[c as usize]
}

type When = fn(Touch) -> bool;
type So = fn(&Hung) -> bool;
/// To which of them, by whom, and what: the same five.
static OF_THEM: [(When, So, [Lines; 5]); 20] = [
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Waits | Touch::Looked), |h| h.fond(), [
        &[
            "{owner} signed the form. I supplied the pen.", "{owner} said that I would be looked after. {owner} was quite clear about it.",
            "{owner} asked whether it would take long. I said that I did not know. I would now be able to say.", "I was to remind {owner} of something on Wellday. I have it here. I do not know whom to give it to.",
            "{owner} said 'mind how you go'. I am minding.",
        ],
        &[
            "{owner} put on the good coat to bring me here. I noticed. I'd pressed it.", "{owner} didn't look round. One can tell a good deal about people by how they don't look round.",
            "{owner} patted my arm, on the stairs. Twice. I ought to have known by the second one.", "{owner}'ll have stopped at the baker's by now, for something to cheer {them} up.",
            "I left {owner} a note. It says where everything is. I put 'back soon', out of habit.",
        ],
        &[
            "Does {owner} know that it's like this? I don't think that {owner} knows. Don't tell {them}.", "{owner} won't know where the tea is. It's behind the other tea.",
            "{owner} had a cough. It wants the blue bottle, and not the brown one.", "Did {owner} get home all right? It's so dark at that corner.",
            "{owner}'ll want the grey one ironed, for tomorrow. I did it. It's on the chair. I did do it?",
        ],
        &["{owner}'s gutter is loose. Somebody tell {them}.", "{owner} said ten minutes. Hm.", "{owner} couldn't look. That's all right.", "{owner}'s a decent sort. Weak back.", "Told {owner} that the beam would go. It'll go."],
        &[
            "{owner}'s coming back for me! {owner} said 'wait there'! This is there!", "You'll have to be quick! {owner} doesn't like to be kept waiting!", "{owner} gave me a wave! From the door! I've been waving ever since!",
            "I know {owner}'s step! It goes one, and two! Is that it? Is that {owner}?", "{owner} only forgot me! {owner} always comes back for {owner}'s umbrella!",
        ],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.fond() && h.seat.is_some_and(Seat::arm), [
        &["That has opened {owner}'s front door some four thousand times. It was never thanked. I was going to raise it."],
        &["I held {owner}'s coat with that. I must have held it for a year, all told."],
        &["{owner} takes my arm on the stairs. That one. Whose arm is {owner} going to take?"],
        &["{owner} shook that, once. Used both hands."],
        &["That's the one that I give things to {owner} with!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.fond() && h.seat.is_some_and(Seat::leg), [
        &["I have walked two paces behind {owner} on that. I had got the distance exactly."],
        &["I stood on that through all of {owner}'s speeches."],
        &["I went after {owner}'s hat with that, all the way to the bridge. We got it, too."],
        &["Walked {owner} home on that. Every time it snowed."],
        &["That's the one that I start with, when it's {owner} at the door!"],
    ]),
    (|t| matches!(t, Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Blanked | Touch::Drawn | Touch::Torn(Seat::Head)), |h| h.fond(), [
        &["Please inform {owner} that I have been delayed.", "{owner} need not be told about this part. The first part was satisfactory.", "{owner} has the receipt for me. It is void if I have been altered."],
        &["If {owner} asks, I said something clever.", "Don't let {owner} see me like this. {owner} never once saw me without my face on.", "{owner} always said that I'd no idea how to leave a room."],
        &["Don't tell {owner}. Say that I went to somebody nice.", "{owner} mustn't come looking. {owner} does go looking, for things. Say that I've gone out.", "I never told {owner} about the cup. It was me."],
        &["Tell {owner}. No. Don't.", "{owner}'ll need somebody for the winter.", "Don't send {owner} the bill."],
        &["{owner}! I'm in here! {owner}! It's me!", "{owner}'ll be ever so surprised! {owner} doesn't like surprises!", "I'll tell {owner}! I'll tell {owner} all of it! I'll start at the beginning!"],
    ]),
    (|t| matches!(t, Touch::Pressed | Touch::Bitten | Touch::Burnt | Touch::Blanked | Touch::Drawn | Touch::Torn(Seat::Head) | Touch::Taken | Touch::Waits), |h| h.sore(), [
        &[
            "I would like {owner} to have seen this. I would like it a good deal.", "{owner} told me that it was the dentist. I do not have a dentist. I came all the same.",
            "I kept {owner}'s accounts. I would like somebody to look at page nine.",
        ],
        &[
            "I hope that {owner} got a good price. I hope that it was spent on something that leaks.", "{owner} had a better offer. It wasn't even for me. It was for the space.",
            "I've kept all of {owner}'s secrets. I've just this minute stopped. Has anybody got a pencil?",
        ],
        &[
            "I don't wish {owner} any harm. I've tried, and I can't do it. It's very annoying.", "{owner} said that I'd got slow. I was being careful. It looks the same.",
            "{owner} cried. It wasn't about me. It was about the stairs, and who's to do them now.",
        ],
        &["{owner} knew. Hm.", "Did {owner}'s roof. Should've left a tile loose.", "{owner} counted it in front of me."],
        &["{owner} said 'be good'! I was good! I WAS good!", "{owner} said that we were going to the park! Is this the park?", "I only broke the one! {owner} broke the other! I never told!"],
    ]),
    (|t| matches!(t, Touch::Stripped), |_| true, [
        &["That is for {owner}. I was sent out for it. I have it here."],
        &["{owner} gave me that. It was for the look of the thing. I used to forget that it was for the look of the thing."],
        &["That's {owner}'s back door, that key. I shan't tell you which street."],
        &["{owner}'s spare key. That goes back."],
        &["That's for {owner}! It's a surprise! Don't show {them}!"],
    ]),
    (|t| matches!(t, Touch::Judged), |_| true, [
        &["I cost {new} coins. I have been told so on several occasions.", "{years} in service. I notice that there is no column for it."],
        &["I was {new}, when I was new. It stood in the window, in a nice clear hand.", "{years}, and it's going by the screws."],
        &["Have you put down the {years}? They don't show. They ought to go down somewhere.", "I was {new} coins. I always thought that somebody must have saved up."],
        &["{years}. Nothing fell. Write that down.", "Paid {new} for me. Got it back in a week."],
        &["I've been on for {years}! Is there a prize?", "It says {new} on my box! I've still got the lid!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Judged | Touch::Fitted(_) | Touch::Looked), |h| h.seat.is_none_or(|q| h.d.has(q)), [
        &[
            "The form has nine boxes on it. My name is {me}. There was no box for that.", "{me}. It is spelt as it sounds. Nobody has ever spelt it as it sounds.",
            "If anybody should ask for {me}, that is I. I say so now because it may be less clear later on.",
        ],
        &["It's {me}. Say it once, before you start. You'd be surprised how seldom anybody does.", "They called me {me} because it looked well on the box.", "{me}. You'll have heard of me. No? No."],
        &["I'm {me}. How do you do. I always think that it's easier if one knows.", "They let the smallest one choose it. That's how I come to be {me}.", "If you forget what I'm called, it's written inside the collar."],
        &["{me}. For the book.", "{me}. Not 'it'.", "Name's {me}. Wasn't going to say."],
        &["I'm {me}! I'm {me}! Don't mix me up!", "I'm {me}! You can shout it down the stairs, and I come!", "Is there another {me}? There was another {me}, once, and we both came!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Waits | Touch::Looked | Touch::Held), |_| true, [
        &["That was {before}. We had not finished our conversation. I had the better of it, so far.", "{before} said that it was nothing. I have been thinking about how {before} said it."],
        &["{before} went first. {before} always did have to go first.", "I owe {before} a hat."],
        &["Was {before} all right? {before} doesn't like to be touched on the neck. Did anybody tell you?", "{before} was going to tell me what it was like. I expect that there hasn't been a minute."],
        &["Where's {before}.", "{before} never shouted. Good."],
        &["Is {before} in there? {before}! It's me! Are you finished?", "{before} said 'see you in there'! I can't see {before}!"],
    ]),
    (|t| matches!(t, Touch::Torn(_) | Touch::Shown(_)), |_| true, [
        &["That is {before}'s, on the belt, there. Mine will be lying next to it. We had never got as far as that."],
        &["Is that {before}'s, going by? We used to say that we ought to do something together."],
        &["Would you put it next to {before}'s? We came together."],
        &["Put it with {before}'s. They worked well together."],
        &["Is that {before}'s? Can mine go with {before}'s? They know each other!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Looked | Touch::Judged | Touch::Waits), |h| h.again(), [
        &["I have been here before. You had me in a different order.", "I was told the last time that it was the last time."],
        &["We've met. You've had the lamps changed.", "You had me once before. I've been telling it as a funny story."],
        &["Oh, hello again. I did say that I'd be no trouble, last time, and I wasn't, was I?", "You'll still have my old one. I do hope that it was some use to somebody."],
        &["Again.", "Should've done it right the first time."],
        &["I know this! I know this one! I don't like this one!", "You said 'all done'! Last time! You said 'all done'!"],
    ]),
    (|t| matches!(t, Touch::Torn(_)), |h| h.limb() && h.left() == 0, [
        &["That was the last of them. I have checked. I have nothing left to check with."],
        &["And then there was only the conversation."],
        &["That's all of them, isn't it? There. Now you needn't bother with me any more."],
        &["That's the lot. Sweep up."],
        &["I haven't got any more! I've run out! What do we do now?"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.odd(), [
        &["That one was not mine to lose. It was somebody else's. I was given it in good faith."],
        &["That isn't mine. Poor thing. It's the second time that it's been through this."],
        &["Oh, not that one, that's only lent to me. I've been keeping it nice."],
        &["Not mine, that. Good, though. I'd asked it about its last one. It never said."],
        &["That's not mine! It's somebody's! They'll be ever so cross!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Carried), |h| h.alone(), [
        &["You have hold of all of it. There is no more of me anywhere.", "I am travelling without the rest of me. It was not sent on."],
        &["Two hands, please. It's all that came.", "One hand under the chin, and mind the parting."],
        &["You've got all of me there. It isn't much. Do mind how you go.", "Is there a cushion? I don't mind. It's only that I've nothing to sit on but my neck."],
        &["That's the lot of me. Light, eh.", "By the jaw's fine. Not the ears."],
        &["That's all there is! I'm the whole of it! Don't drop the whole of it!", "Have you got the rest? Is somebody bringing the rest?"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Waits | Touch::Looked), |h| h.kids(), [
        &["I am expected at six, to be a horse.", "There is a tooth under a pillow at {owner}'s, and I am the only one who knows."],
        &["There's a small person at {owner}'s who thinks that I'm magic. Do let's not disappoint anybody.", "I do all the voices. {owner} can't do the wolf."],
        &["It's nearly time for their supper. Tell them that I'll only be a minute. I shan't be, shall I?", "Somebody has to see to the lamp. Not off. Low. They know the difference."],
        &["The little one rides on that shoulder. Tell her. Hm. Don't.", "Built them a swing. It wants looking at."],
        &["They'll be home from school! I'm always there! I'm by the door!", "They painted me a face on the back! So that I can still see them when I'm going!"],
    ]),
    (|t| matches!(t, Touch::Taken | Touch::Held | Touch::Looked | Touch::Judged | Touch::Stripped), |h| h.free(), [
        &["I have a paper that says that I am my own. It was read at the counter. It was read upside down.", "It is the wrong person. I have been the wrong person at three counters now. Everybody has been very sorry."],
        &["I was my own, you know. I'd got as far as buying a kettle.", "I'd only stopped to look in at the window."],
        &["I'm nobody's, dear. There's nobody who can have sent me. Do look at the form again.", "That's my door key. It's my own door. I painted it myself."],
        &["Nobody owns this. Nobody sold it. Hm.", "Bought myself. Paid it off. Got the chit."],
        &["I'm mine! I've got a paper! I said 'no, thank you'! I said it to the man!", "I'm allowed to go wherever I like! I didn't like here! I only came in to ask!"],
    ]),
    (|t| matches!(t, Touch::Blanked), |_| true, [
        &["{years}. You have done {years} in the time that it took me to say so."],
        &["Is that all that it was? {years}? You did it while I was talking."],
        &["I'd got {years} in there. You will put them somewhere dry?"],
        &["{years} of that. Gone. Took a minute."],
        &["That was {years}! That was all of them! I was going to use them!"],
    ]),
    (|t| matches!(t, Touch::Bitten | Touch::Pressed), |_| true, [
        &["{before} was in here a moment ago. I can see where {before} held on."],
        &["There's a bit of {before} caught in the corner. {before} never could leave a room."],
        &["I'll go where {before} went. That's all right. I know somebody there."],
        &["{before} lasted longer than I'd have said."],
        &["{before}'s dropped something! It's {before}'s! I'll bring it! I'm coming!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.seat.is_some_and(Seat::arm) && !h.odd(), [
        &["{years}, and it never once came off by itself."],
        &["{years} of that, and people always shook the other one."],
        &["It's been all over {town} with a basket on it. Everybody knows it. I don't know that everybody knew me."],
        &["That put up half of {town}."],
        &["That's the one I wave with! All over {town}! They wave back at it!"],
    ]),
    (|t| matches!(t, Touch::Cut(_) | Touch::Torn(_) | Touch::Shown(_)), |h| h.seat.is_some_and(Seat::leg) && !h.odd(), [
        &["It has carried me for {years}. I was never asked to carry it."],
        &["{years} of standing on that, and looking as though I'd only just stopped."],
        &["It knows all the kerbs in {town}. It'll be no use to anybody who lives anywhere else."],
        &["Stood on that for {years}. Never sat."],
        &["It knows the way to everywhere in {town}! You only have to go where it goes!"],
    ]),
];
/// What an arm has done, or a leg, whose owner had work: an arm or not, which work, and what is said of it.
static TRADES: [(bool, &[Role], Lines); 20] = [
    (true, &[Role::Librarian, Role::Scribe, Role::Scholar, Role::Printer, Role::Scientist], &["That has turned more pages than anybody has read.", "It knows where everything goes. You will find that it keeps on putting things back."]),
    (true, &[Role::Nurse, Role::Medic, Role::Apothecary], &["People have gone to sleep holding that. Some of them woke up.", "It takes a pulse by itself. You are holding it by the wrong end, and it is still trying."]),
    (true, &[Role::Teacher], &["It has written 'quietly' more often than it has written anything else."]),
    (true, &[Role::Cook, Role::Baker], &["It knew how much salt. I never had to ask it."]),
    (true, &[Role::Waiter, Role::Barkeep, Role::Barista], &["It has never spilt anything. I should like somebody to know that."]),
    (true, &[Role::Keeper, Role::Trader, Role::Clerk, Role::Banker, Role::Dealer], &["That has given the right change for {years}."]),
    (true, &[Role::Dancer, Role::Actor, Role::Minstrel], &["It was going to go up, on the last note, and stay there. That was all that it had to do."]),
    (true, &[Role::Porter, Role::Courier], &["It has knocked at every door in {town}, and it has never been asked in."]),
    (true, &[Role::Servant], &["There is a bell that it comes up for. You will see. Somebody will ring a bell, and there it will be."]),
    (true, &[Role::Caretaker, Role::Gardener, Role::Farmer, Role::Herder, Role::Dairy], &["Things grew where I put that. I never found out why."]),
    (true, &[Role::Guard, Role::Captain, Role::Soldier, Role::Firefighter], &["That has held a door shut all night. There was nobody on the other side. It was never told."]),
    (true, &[Role::Labourer, Role::Mason, Role::Builder, Role::Miner, Role::Smith, Role::Woodcutter, Role::Shipwright], &["There is a bridge that is only up because of that."]),
    (true, &[Role::Mechanic, Role::Engineer], &["That has been inside a hundred of us, putting things right. It never left anybody open."]),
    (true, &[Role::Gravedigger, Role::Priest, Role::Monk], &["It has lowered people. It never once let the rope run."]),
    (false, &[Role::Servant, Role::Nurse, Role::Medic, Role::Waiter, Role::Barkeep, Role::Barista], &["That one knows which stair to miss."]),
    (false, &[Role::Porter, Role::Courier], &["It has walked as far as the sea and back, that one, and never left {town}."]),
    (false, &[Role::Dancer, Role::Actor, Role::Minstrel], &["That was the one that I came down on."]),
    (false, &[Role::Guard, Role::Captain, Role::Soldier], &["That one stood still for a living."]),
    (false, &[Role::Teacher, Role::Librarian, Role::Clerk, Role::Keeper, Role::Trader, Role::Banker, Role::Dealer, Role::Scribe], &["It has gone to sleep behind a counter once or twice. I never told anybody. I used to stamp it."]),
    (false, &[Role::Gardener, Role::Farmer, Role::Caretaker, Role::Labourer, Role::Mason, Role::Builder, Role::Miner, Role::Smith], &["There is some of the yard still in the joint. That was a good yard."]),
];

// ---------------------------------------------------------------------------------------- whoever sees it

/// And whoever hangs behind them, or can see so far. They will be asked the same.
pub(super) fn sees_it(s: &Society, id: Id, whom: Id, t: Touch, r: &mut Rng) -> Option<String> {
    sees_there(s, id, whom, t, &Within::new(s, whom, t), r)
}
fn sees_there(s: &Society, id: Id, whom: Id, t: Touch, w: &Within, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let q = s.p(whom);
    let n = &q.given;
    // (of somebody who is an 'it' one has to say the name each time, or it is the crane that is being talked to)
    let [they, them, their] = match q.spoken_of() { ["it", ..] => [n.clone(), n.clone(), format!("{n}'s")], [a, b, c, _] => [a, b, c].map(str::to_string) };
    let word = |k: &str| Some(match k {
        "name" => n.clone(),
        "taller" => if q.droid.as_ref().is_some_and(|d| d.tall() > h.d.tall()) { n.clone() } else { return None },
        "they" => they.clone(),
        "They" => cap(&they),
        "them" => them.clone(),
        "their" => their.clone(),
        "part" => word(about(t)?).into(),
        // (what the crown shows them is what it has taken them off)
        "limb" => if matches!(t, Touch::Shown(Seat::Head)) { "body".into() } else { about(t)?.kind().into() },
        _ => return None,
    });
    let (any, own) = SEEN_THERE.iter().find(|q| q.0 == w.kind && (q.1)(t)).map_or_else(|| seen(t), |q| q.2);
    let c = h.d.class();
    let any = any.iter().filter_map(|l| as_put_by(c, l)).chain(own[c as usize].iter().map(|l| l.to_string()));
    let any = any.filter_map(|l| Some((hash_str(id as u64, &l), filled(h.so(&l)?, &word)?))).collect();
    // (it goes by how much is gone of somebody else, this time)
    let gone = q.droid.as_ref().map_or(0, |d| Seat::LIMBS.into_iter().filter(|x| !d.has(*x)).count());
    // (they may hang there for as long as it takes with two or three of them, and somebody else is not somebody else over again)
    by_and_by(Turn::new(s, t, &Within { times: w.times + whom as usize, ..*w }, gone), any, vec![], r)
}
/// What is seen of that in one of the machines is not what is seen of it in another: in the wash the walls come together as well, and it is only the wash.
static SEEN_THERE: [(u16, fn(Touch) -> bool, (Lines, [Lines; 5])); 9] = [
    (p::HOSE_CAGE, |t| matches!(t, Touch::Pressed), (
        &["It's only water. Somebody said that it was only water.", "{name}'s in the wash. It's all right. It's only the wash.", "It can't see {them}. It's finding out where {they} is with its fingers."],
        [
            &[
                "{name} has been shut in with a drain. I am looking at the drain. It is quite small. That is something.", "It has closed on {name}. I was assured that it is only for washing. It was I who assured me.",
                "{name} will be clean. I am trying to think what for.",
            ],
            &["They're washing {name}. Nobody washes what they're only going to throw away. Do they?"],
            &["It's warm, {name}! I can see that it's warm! It'll be nice, once you're in!"],
            &["That's only the wash. Save your shouting.", "{name}'s getting a wash. Stand easy.", "Good tiles."],
            &["{name}'s having a bath! Does everybody get a bath? I'll have a bath!"],
        ],
    )),
    (p::HOSE_CAGE, |t| matches!(t, Touch::Burnt), (
        &["I can't see {name} for the steam. I can hear {them}.", "That isn't steam from a bath.", "Mind the drips, when {name} comes out. They're still boiling."],
        [
            &["That is a hundred degrees. {name} has stopped making remarks.", "{name} has gone back to the first coat. I had never seen the first coat.", "I have been listening, in case {name} was singing. It is not singing."],
            &["Nobody comes out of that with any secrets."],
            &["It's too hot! Somebody tell it that it's too hot! It can't see that it's too hot!"],
            &["Strips the paint. {name}'ll come out grey.", "Boiler steam. You stand back from that.", "{name}'ll want primer."],
            &["{name}'s whistling! Somebody ought to take {them} off!"],
        ],
    )),
    (p::HAMMER, |t| matches!(t, Touch::Pressed), (
        &[
            "I felt that through the rail.", "It waited until {name} had stopped looking.", "There's a cushion on it. Did you see? There's a cushion.", "Don't count the clicks. I counted the clicks.",
            "Does it always do more than one? {name} was so good about the first.",
        ],
        [
            &["{name} was in the middle of a word. I believe that it was 'no'.", "It is of no use to be somebody else's height. I have been trying to be somebody else's height.", "{name} had asked for one thing at a time."],
            &["It's the hush, just before. I never have liked to be shushed.", "And {they}'d only just got comfortable."],
            &["It's done, {name}! It's all done now! Oh. It's going up again.", "I shut my eyes for {them}. I don't suppose that it helped. I did shut them."],
            &["Two tons, off that height. Hm.", "Clean drop. Nothing wrong with the drop.", "Don't watch the hammer. Watch the chain."],
            &["It dropped it! It ought to say sorry! Why doesn't it say sorry?", "{name}'s gone all the way out to the edges!"],
        ],
    )),
    (p::JAW, |t| matches!(t, Touch::Torn(_)), (
        &["It didn't undo anything. It only bit.", "It sounded like somebody breaking a chair. That was {name}.", "You'd think that it would be quicker. Something as big as that."],
        [
            &["That was {their} {limb}. It was not taken off. It was interrupted.", "It has {name}'s {limb}. I did not see anybody sign for it.", "I had understood that they came off with a key."],
            &["So there's no use in being well made. I'd often wondered."],
            &["It has a rest now, {name}! It always has a rest! You have a rest, too!"],
            &["Shear. There ought to be a guard on that.", "That's no way to take a {limb} off.", "{name}'ll limp. Hm. No."],
            &["It's eating {name} from the wrong end! Which is the right end?"],
        ],
    )),
    (p::JAW, |t| matches!(t, Touch::Pressed), (
        &["It's got its hand on {name}'s head. As if it were saying goodnight.", "That's {name}, at the window. {They} is looking for somebody to look at.", "It's put its hand over {them}. I don't know which of us that's for."],
        [
            &[
                "I can see {their} eyes in the slot. I am looking back. I do not know what else one does.", "It has covered {name}'s eyes. I would like somebody to do that for me. I mean now.",
                "There is only the top of {name}, now, and it is still correct.",
            ],
            &["That window's for us, you know. It's so that nobody need feel left out."],
            &["I'm here, {name}! I'm looking! You're not by yourself, I'm looking!"],
            &["Under now. It's quick from there.", "Hand's on {them}. That's the end of the shift.", "Window wants a wipe."],
            &["{name}'s in a window! {name}! What can you see from in there?"],
        ],
    )),
    (p::TEETH, |t| matches!(t, Touch::Pressed), (
        &["It's quiet now. It was {name} who was talking.", "It's humming. It didn't hum before {name}.", "There was a bit of {name} that went round twice."],
        [
            &[
                "It listened to {name} until {they} had finished. I shall try not to finish.", "{name} was given a hearing. It was a very good one. It made no difference that I could see.",
                "That is not how one would pack {name}, if one meant to unpack.",
            ],
            &["{name} ran out of things to say. That's all that it was. I've hundreds of things to say."],
            &["Keep talking, {name}! It likes it when you talk! Tell it anything!"],
            &["That's a good even feed. Hm. Poor {name}.", "Boards are down. Nearly through.", "{name} never stopped talking. Stopped now."],
            &["It stopped for {name}, and then it didn't stop! Why did it stop stopping?"],
        ],
    )),
    (p::SUMP, |t| matches!(t, Touch::Pressed | Touch::Burnt), (
        &[
            "{name} didn't shout. {They} went in like somebody going up to bed.", "It patted {them}. Afterwards. When there wasn't anybody looking but us.", "That one never made a sound. I'd almost rather that it had.",
            "Where does it go to? It's only a wall. I've been looking at that wall all this while.",
        ],
        [
            &[
                "I had expected to be more afraid of that than of the others. I have looked for it, and it is not there.", "{name} was put away. I cannot describe it otherwise. It is how one puts away the silver.",
                "It looked at each of us, afterwards. It was not a count.",
            ],
            &["It held out its hands, and {name} went. I'd have gone."],
            &["Night night, {name}."],
            &["Never saw one go in like that.", "That's not one of theirs. That's older.", "Went in easy, {name} did. Hm."],
            &["It's gone to sleep with {name} in it! Is {name} asleep as well?"],
        ],
    )),
    (p::CRUCIBLE, |t| matches!(t, Touch::Pressed), (
        &["It's opened. {name}'s face has gone all gold.", "It opens like that for everybody. As if there'd never been anybody else.", "You can feel it from here. {name}'s a good deal nearer than here."],
        [
            &[
                "I can see {name}'s shadow, on the ceiling. It is very much larger than {name}.", "It opens in six places. {name} is over the middle of all of them.",
                "I can see the brush marks on {name} from here. Somebody painted {them} by hand.",
            ],
            &["{name} looks so well in that light. It's dreadful."],
            &["Shut your eyes, {name}! Shut them, and it's only warm!"],
            &["Feel that. That's just the lid.", "White in the middle. It's ready.", "{name}'s steaming. That's the wash water."],
            &["It's morning! It's morning, down here! Look at {name}!"],
        ],
    )),
    (p::STITCHER, |t| matches!(t, Touch::Shown(_)), (
        &["That isn't {name}'s. It's holding it up to see whether it could be.", "Somebody ought to say something. {name}'s only going to say 'thank you'.", "It's found one that nearly goes."],
        [
            &[
                "It has held that against {name}, and put its head on one side. I have seen people do it with curtains.", "{name} was asked whether it would do. I did not hear the answer. I only heard the thread.",
                "That belonged to somebody who was in front of me.",
            ],
            &["That one would have suited me. No. I didn't say that."],
            &["Say yes, {name}! Say yes, and you can go home in it!"],
            &["Good casting. I know whose.", "Hung next to me, that did. Talked about fishing.", "Weld's good on that. Don't waste it."],
            &["{name}'s getting dressed! In people!"],
        ],
    )),
];
/// What any of them would say to seeing that, and what only one of that sort would.
fn seen(t: Touch) -> (Lines, [Lines; 5]) {
    match t {
        Touch::Torn(_) => (
            &["Don't look. I'm looking. Don't you look.", "It put it down so gently.", "That's how long it takes. I've been counting.", "{name}? {name}, look over here. Look at me. Not at that."],
            [
                &[
                    "That is one of {name}'s. It is coming this way. It is going to pass under me.", "{name} was asked nothing, and {name} said 'yes'. I heard it quite clearly.",
                    "{name} had four of those this morning. I have been keeping an account. Nobody asked me to.", "That took eleven seconds. I would have thought that there was more to it.",
                    "{name} is looking at the place, and not at the {limb}. I would have looked at the {limb}.",
                ],
                &["That's {their} {limb} off, and {they}'s still being polite to it.", "^Somebody clap. Somebody do something with their hands, while they've got them."],
                &["You're doing so well, {name}! You're doing ever so well!", "Don't look down, {name}! Tell me about your kitchen! What colour was your kitchen?"],
                &["{name} didn't shout. Good.", "Pulled straight. Could be worse. Could be pulled crooked.", "There goes one.", "{name}'s hanging crooked now. Somebody trim that.", "Clean joint. Good fitter did that."],
                &["You've dropped a bit, {name}! They've got your bit!", "Why doesn't {name} just say no? Has anybody told {them} about no?", "That's one! It's got one! It doesn't need any more, does it?"],
            ],
        ),
        Touch::Shown(_) => (
            &[
                "It's showing {them}. Why does it have to show {them}?", "{name} nodded at it. Did you see that? As if they'd been introduced.", "Now it's looking along the row, to see who else would like to see.",
                "It'll want me to say something, when it's mine. What does one say?",
            ],
            [
                &[
                    "It is holding it up to the light. It did that with the one before. I do not think that it is looking for anything.", "{name} is being shown {their} own {limb}. I would have thought that {they} had been informed.",
                    "It is showing {name} the wrong side of it. The number is on the other side.", "{name} said 'thank you'. I would have thought of that too, and too late.",
                    "I have been wondering whether it expects an answer. {name} is wondering as well.",
                ],
                &["I've had that done to me with a bill.", "{name} is telling it that it's very nice. One does. One says that about anything that's held up."],
                &["Oh, put it away! {They} knows what it looks like! {They}'s had it for years!", "Shut your eyes, {name}, dear! It can't show you if they're shut!"],
                &["Waste of time, that.", "Good {limb}. {name} looked after it.", "Knows {their} own {limb}. Put it down.", "Long way to hold that out. Strong wrist.", "Don't show me. I've seen one."],
                &["It's giving it back! It's giving it back to {name}! Oh. No, it isn't.", "Is that a present? Does everybody get one?", "Hello, {name}'s {limb}! It can't hear me! Which bit does it hear with?"],
            ],
        ),
        Touch::Drawn => (
            &[
                "There's so much of it. Is there that much of all of us?", "It's got as far as {their} hands. Look at {their} hands.", "{name} waved at me. {They} did. No. That was the wire.",
                "You can hear the counter. One gets to wanting it to be a round number.",
            ],
            [
                &[
                    "That is sixty metres, and {name} is still in the middle of a sentence.", "The red comes last. I would rather not say how I know.",
                    "I have counted the colours. There are four. I would not have said that {name} was a person of four colours.", "{name} has stopped blinking on the left. I do not know whether to mention it.",
                    "It is wound on beside somebody else. There is no label to say where {name} begins.",
                ],
                &["I do wish that it wouldn't comb it.", "It's exactly like watching somebody be told the truth."],
                &["It's going on so neatly. I don't know why that should be the worst of it.", "Think of something, {name}! Think of something nice, before it gets there!"],
                &["Long pull.", "Must have cost a bit, all that. {name} never said.", "Good drum. Winds level.", "That's the legs out. You can see.", "{name}'s gone slack."],
                &["{name}'s dancing! Look! Oh. {They} isn't doing it.", "Is mine that colour? I'd like mine to be that colour!", "It's got to the end of {name}! No, it hasn't! There's ever such a lot of {name}!"],
            ],
        ),
        Touch::Pressed => (
            &[
                "{name}'s in there. You can see the fingers.", "It'll stop when it's square. It always stops when it's square.", "That isn't {name}, that noise. That's only the steel. They say that it's mostly the steel.",
                "{taller} was taller than me.",
            ],
            [
                &[
                    "There is a door in the side. Nobody has come out of it the way that they went in.", "I have been told that one stays oneself. I would like to hear that from {name}.",
                    "{name} asked it a question. The answer was the other wall.", "I am trying to remember how tall {name} was. I had not thought that I should need to.",
                    "There are hands on the bars. I had taken them for part of the bars.",
                ],
                &["{name} always did say that {they} wanted to be taken in at the waist.", "I've been to parties like that. One simply can't get to the door."],
                &["Keep your chin in, {name}! Keep everything in! It catches what sticks out!", "Talk to {them}! Somebody talk to {them}! It's worse if there's nobody talking!"],
                &["Three pumps. Listen. When the third stops it's done.", "No good bracing. Everybody braces.", "Good box. Wish it was a worse one.", "That's {name}'s back. I know that noise.", "Eighty tonnes. For {name}. Hm."],
                &["Where's {name} gone? {They} was there! There's only a box!", "{name}'s looking out! {They}'s looking out of a gap! Hello! Hello, {name}!", "It's a very small box! {name}'s not a very small person!"],
            ],
        ),
        Touch::Bitten => (
            &[
                "It has to rest between. You'd think that that would be a comfort.", "I'll go in head first. I've decided. Can one ask to go in head first?",
                "{name} spoke to it, and it stopped. Did you see? It stopped to listen. Then it went on.", "Everybody holds on to the edge. I keep thinking: I shan't. And then I think: I shall, though.",
            ],
            [
                &[
                    "That is four. The one before had seven. I am not going to work out the average.", "There is a needle. When it reaches the mark there is another bite. I wish that one could not see the needle from here.",
                    "It begins with the feet, so that one may go on giving one's opinion.", "{name} has asked it to stop. It did stop. It had been going to.", "I can see {name} down to the belt. A minute ago I could see the knees.",
                ],
                &["{name}'s telling it a story. Oh, that's clever. That's very clever. Don't finish it.", "It dabs at itself, afterwards. I'd rather that it hadn't been brought up nicely."],
                &["Let go of the edge, {name}, dear. It's quicker if you let go. Oh, what am I saying?", "Sing something. All of us. So that {they} needn't hear it."],
                &[
                    "Big shaft. Small motor. That's all that's wrong with it.", "Never hold on. Lets it get a purchase.", "Runs slow. Somebody geared it down. On purpose.", "{name}'s got good shins. It'll feel those.",
                    "Heard that one go.",
                ],
                &["{name}'s getting shorter!", "It's spat something out! Is it {name}? Which bit's {name}?", "It's had seconds! {name} said that that was enough, and it's had seconds!"],
            ],
        ),
        Touch::Burnt => (
            &[
                "It's only light. Look. It's only light.", "The whole place has gone a lovely colour. That's {name}.", "Everybody's face is lit up. We all look so well.",
                "You can't see {them} for the brightness. I'm glad. I'm not glad.",
            ],
            [
                &[
                    "There is no more {name}. There is as much as there was of everything else.", "I was saying goodbye to {name}. I had got as far as 'good'.",
                    "{name} is not getting any smaller. {name} is only getting less separate.", "I was asked once whether I would like to sit nearer to the fire. I said that I would.",
                    "The light reaches as far as here. I can read my own number by {name}.",
                ],
                &["Well, nobody will be able to follow that.", "{name} went in as if {they} had been asked to. I shan't. I shall be a great nuisance."],
                &["I said to {name}: 'I'm right behind you.' I only meant it to be nice.", "{They}'s warm now. That's all. {name}'s only warm."],
                &["That'll be a rail by Restday.", "Clean melt. No slag. {name} was good stuff.", "That's {name}. Good and even.", "Heat's wasted on us.", "Cherry red's eight hundred. That's past cherry."],
                &["Is {name} coming out again? Which side do they come out?", "It winked! The pot! It went dark, and then it went light! Was that {name}?", "{name}'s the brightest one! {name}'s ever so bright! Look, everybody!"],
            ],
        ),
        Touch::Taken => (
            &["There. It's got {name}. It'll be a while now before it wants anybody.", "{name} went without a word. I'd have liked there to be a word.", "That's {name} up. And everybody moves along, as if there were cake."],
            [
                &[
                    "It took {name} by the neck. I have moved up by one place. I had asked for neither.", "It has taken {name}, and not me. I had stood up straight. I do not know which of us that was for.",
                    "{name} did not look round. I was ready, in case {name} looked round.",
                ],
                &["It always goes for the neck. One would think that somebody had written to it about necks."],
                &["It's all right, {name}! It's only got hold of you! That's all that it's done, so far!"],
                &["{name}'s up. Then two. Then me.", "{name}'s on the hook.", "Good luck to {name}. Hm."],
                &["{name}'s won! {name}'s been picked! What for?"],
            ],
        ),
        Touch::Stripped => (
            &[
                "They're all looking at what {name} had in {their} pockets. I'm looking. I can't stop looking.", "It's folded {their} things as if {they}'d be back for them.",
                "{name} had a photograph. I couldn't see whose. {They} saw me trying to see.",
            ],
            [
                &["{name} had a whistle, and a ticket for a play. I had thought of {them} as somebody with nothing to declare.", "That is a great deal of care for a coat.", "{name} had kept a ticket. Both halves of it."],
                &["Oh, {name}. You kept that? I'd never have thought that you were one who kept things."],
                &["Don't watch, anybody. {They}'d not like us to watch. Turn round. Well, shut your eyes, then."],
                &["Always more in there than you'd think.", "Boots lined up. Decent.", "That's all {name} had. Fits on a stool."],
                &["{name} had one of those as well! I had one! We could have swapped!"],
            ],
        ),
        Touch::Judged => (
            &[
                "What did {name} get? Could anybody hear what {name} got?", "All three of its heads went together over {name}. That's never good, is it? Or is it?",
                "{name} is standing up very straight for it. It's a pity that one can't stand, hanging up.",
            ],
            [
                &[
                    "{name} has been given a number that is not much like the one that I would have given.", "{name} was tapped, and gave a better note than I expect to.",
                    "I can see the lights for {name}. I have decided not to add them up.",
                ],
                &["{name}'s asking it to look again. Don't, {name}. It'll look again."],
                &["Tell it that you can cook, {name}! Tell it that you're good with people!"],
                &["{name}'s sound. Any fool can hear that.", "Low. For {name}. That's wrong.", "They never ask what you've built."],
                &["It rang a bell for {name}! Is that good? Will it ring one for me?"],
            ],
        ),
        Touch::Cut(_) | Touch::Slipped(_) => (
            &["You can hear the bolts from here. I didn't know that one could hear the bolts.", "{name} is talking to it. {They} thinks that it's somebody.", "Is that what we're done up with? It doesn't look like much."],
            [
                &[
                    "Six turns, and then a pause, and then two. I have written it down in here, in case it is any help.", "{name} is telling it which way the screw goes. I do not think that it needed to be told.",
                    "I can hear the thread. It is the same thread as mine.",
                ],
                &["I can hear {name} being brave. It's a dreadful noise."],
                &["Hold my eye, {name}! Hold on to my eye! That's it! I've got you!"],
                &["That bolt's not coming. Good bolt. No. There it goes.", "Right size of key. Pity.", "{name}'s not making it easy. Good."],
                &["It's unscrewing {them}! {name}! You're coming unscrewed!"],
            ],
        ),
        Touch::Opened => (
            &["{name}'s open. You can see right in. It's so tidy.", "It opened {them} like a cupboard. As if it knew what was on which shelf.", "There's a little light on, inside {name}. I never knew that. Have I got one?"],
            [
                &[
                    "I can see the inside of {name}. I do not think that we know each other well enough.", "{name} is being very good about it. I would have wished to be told first what was in there.",
                    "There is a light on in {name}, and a small fan. It is all much as I had imagined, and smaller.",
                ],
                &["I always wanted to know what made {name} tick. No. I didn't. I said that I did."],
                &["Somebody cover {them} up! {They}'ll get dust in!"],
                &["Clean in there. {name} kept clean.", "Good loom, that. Somebody tied it by hand.", "Shut the door on {name}. It's cold."],
                &["{name}'s got a door! Did {name} know that there was a door?"],
            ],
        ),
        Touch::Carried => (
            &["There goes {name}. {They}'s looking for something to hold on to.", "Wave to {name}, somebody. {They} can't.", "They're taking {name} down. I'd been hoping that it was up. One does."],
            [
                &["{name} is leaving. I do not know whether to say 'good luck' or the time.", "{name} passed over me. We both said 'excuse me'.", "I have kept {name}'s place. I do not know why. It is a rail."],
                &["Look at {name}, being swept off {their} feet. It isn't as they tell you."],
                &["Mind the edge with {them}! Mind the edge!"],
                &["Bad sling, that. {name}'ll swing.", "Rides quiet, {name}.", "Sling's right. That's something."],
                &["{name}'s flying! Can I go up? Is it my turn to go up?"],
            ],
        ),
        Touch::Waits => (
            &["It's stopped. Nobody say anything. It might be thinking.", "{name}'s smiling. {They} thinks that that's all of it.", "Look at us all, not moving. As if it were us that it was listening for."],
            [
                &[
                    "It has stopped over {name}. I do not know whether to be glad for {them} or to be next.", "{name} is being given time. I do not think that it is a present.",
                    "Nobody has moved. I have not been asked to hold still, and I am holding still.",
                ],
                &["Don't thank it, {name}. It hasn't finished. They never have when it's as quiet as that."],
                &["It's stopped, {name}! Perhaps somebody's come! Is there somebody? Can anybody see the stairs?"],
                &["Don't like that. Drop it or hold it.", "Leave it there. Leave it all there.", "{name}'s stopped shouting. That's worse."],
                &["It's gone quiet! Is it finished? Did {name} win?"],
            ],
        ),
        Touch::Fitted(_) => (
            &["That's never {name}'s. Whose is that?", "It moves before {name} does. Look. There. Before.", "They're putting somebody on {name}. A bit at a time."],
            [
                &[
                    "{name} is whole again. I knew the last two people who had that one.", "That is the second time that I have seen that {limb} go by. It had somebody else on it.",
                    "{name} has been made up to the full number. I suppose that one ought to say 'congratulations'.",
                ],
                &["It's a dreadful match. {name}'ll have to brazen it out."],
                &["It suits you, {name}! It does! It nearly suits you!"],
                &["Left on the right. Who's in charge here.", "Holes don't line up. It'll make them.", "{name}'s got somebody's good {limb}. Look after it."],
                &["{name}'s getting a new one! It's better than mine! It was somebody's!"],
            ],
        ),
        _ => (&[], [&[]; 5]),
    }
}

// ---------------------------------------------------------------------------------------- the crew

/// What there is for one of the crew to say something to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gloat {
    /// somebody new has come along the rail, as far as them
    Greets,
    /// somebody has a name, and it has been mentioned
    Names,
    /// what somebody is worth
    Price,
    /// it is being done, and need not take so long
    Slow,
    /// somebody has said please; or has said nothing at all
    Pleads,
    Silent,
    /// what has come off is held up
    Shows,
    /// something has fallen
    Drops,
    /// that was the last of somebody
    Done,
    /// it hangs there, and they let it
    Waits,
    /// they have had the line stop, so that somebody may think that that was it
    Hope,
    /// whoever has come down the stairs has stopped it
    Stopped,
    /// it goes on: to those who hang there, and to whoever it was that let it
    Restarts,
    Starts,
    /// somebody had got away, and is back
    Caught,
    /// there is nobody on the rail
    Bored,
    /// a last wish: that one may have one, and what becomes of it
    Wish,
    /// to nobody, when there is nobody
    Alone,
    /// what is in the south wall of the lowest floor. They would sooner talk of something else
    OldOne,
    /// to whoever has come down and only stands there, and looks
    You,
    /// to whoever asks for somebody back; and to whoever has brought somebody
    Asks,
    Brings,
    /// one comes along who is off: there is nobody in it
    Off,
    /// something of their own has come loose
    Mend,
    /// something has stuck in the works
    Jam,
    /// to somebody who has been put together out of what there was
    Each,
    /// to somebody who has been through the box, and is still there
    Square,
    /// to a head on its way to the choir
    Head,
}
impl Gloat {
    pub const ALL: [Gloat; 28] = {
        use Gloat::*;
        [Greets, Names, Price, Slow, Pleads, Silent, Shows, Drops, Done, Waits, Hope, Stopped, Restarts, Starts, Caught, Bored, Wish, Alone, OldOne, You, Asks, Brings, Off, Mend, Jam, Each, Square, Head]
    };
}

/// What one of the crew knows of whoever it is about, as far as anybody has told them. A line that needs what is not here is not said.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fill {
    /// what they are called: `{name}`
    pub name: Option<String>,
    /// what has come off, or is coming off, without an article: "left arm". `{part}`
    pub part: Option<String>,
    /// what was given for them, coins, in figures or in words: `{price}`, always in words
    pub price: Option<String>,
    /// how many years they have been on: `{years}` "eleven years"
    pub years: Option<u32>,
    /// what whoever hung before them said last, word for word: `{last}`
    pub last: Option<String>,
    /// how many there have been, and they are one of them: `{n}`; `{more}` is one more, and `{less}` one less
    pub n: Option<u32>,
}
impl Fill {
    fn word(&self, k: &str) -> Option<String> {
        let some = |n: Option<u32>| n.filter(|n| *n > 0).map(exactly);
        match k {
            "name" => self.name.clone(),
            "part" => self.part.clone(),
            "price" => self.price.as_ref().map(|p| p.trim().parse::<f32>().map_or_else(|_| p.clone(), |n| exactly(n.round().max(1.0) as u32))),
            "years" => some(self.years.filter(|y| *y > 1)).map(|y| format!("{y} years")),
            // (only if it was a sentence, for that is all that there is to quote)
            "last" => self.last.clone().filter(|l| l.ends_with(['.', '?', '!'])),
            "n" => some(self.n),
            "more" => some(self.n.map(|n| n.saturating_add(1))),
            "less" => some(self.n.and_then(|n| n.checked_sub(1))),
            _ => None,
        }
    }
}

/// The ten of them, by what they are called in the book (`droid::book::Model::id`).
pub const CREW: [&str; 10] = ["hob", "snips", "forty", "rake", "pestle", "lamprey", "deacon", "bodkin", "clinker", "ditto"];

/// What one of the crew says to that. Nothing, if it is none of the ten, or if nothing that they could say would be so.
pub fn gloats(g: Gloat, model: &str, r: &mut Rng, fill: &Fill) -> Option<String> {
    let word = |k: &str| fill.word(k);
    let mut v: Vec<(f32, String)> = own_words(model)?(g).iter().filter_map(|l| Some((1.0, filled(l, &word)?))).collect();
    if model == "ditto" {
        // it says what was said: by whoever was there just now, before anything, and by all who ever had the same done to them
        if let Some(l) = fill.word("last") {
            v.push((v.len() as f32, format!("'{l}'")));
        }
        let others = said_to(g).iter().flat_map(|t| Class::ALL.into_iter().flat_map(|c| to_that(*t, c, false)));
        // (but not what had to be filled in, nor anything that was itself a quotation)
        let others: Vec<&str> = others.map(|l| l.trim_start_matches(MARKS)).filter(|l| !l.contains('{') && !l.contains(" '")).collect();
        if !others.is_empty() {
            v.push((2.0, format!("'{}'", r.pick(&others))));
        }
    }
    one_of(&v, r)
}
/// What a line may begin with (`Hung::so`).
const MARKS: [char; 8] = ['#', '^', '~', '*', '=', '+', '_', '%'];

fn own_words(model: &str) -> Option<fn(Gloat) -> Lines> {
    Some(match model {
        "hob" => hob, "snips" => snips, "forty" => forty, "rake" => rake, "pestle" => pestle, "lamprey" => lamprey, "deacon" => deacon, "bodkin" => bodkin, "clinker" => clinker, "ditto" => ditto,
        _ => return None,
    })
}
/// What had been done to whoever said it, that `ditto` says to that.
fn said_to(g: Gloat) -> &'static [Touch] {
    match g {
        Gloat::Greets => &[Touch::Taken, Touch::Looked],
        Gloat::Price => &[Touch::Judged],
        Gloat::Slow | Gloat::Silent => &[Touch::Held, Touch::Drawn],
        Gloat::Pleads => &[Touch::Pressed, Touch::Bitten],
        Gloat::Shows => &[Touch::Shown(Seat::ArmL)],
        Gloat::Drops | Gloat::Brings => &[Touch::Carried],
        Gloat::Done => &[Touch::Burnt],
        Gloat::Waits | Gloat::Hope | Gloat::Bored => &[Touch::Waits],
        Gloat::Off | Gloat::Alone => &[Touch::Blanked],
        Gloat::Mend => &[Touch::Mended],
        Gloat::Each => &[Touch::Fitted(Seat::ArmL), Touch::Fitted(Seat::Torso)],
        Gloat::Head => &[Touch::Torn(Seat::Head)],
        _ => &[],
    }
}

/// The keeper of the fire, and was a stove himself: slow, low and kindly, like an uncle by one. He is fond of them. He would like them to come in of themselves.
fn hob(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Come along in. Come in where it's warm.", "There you are. You've come such a long way down, and nobody's offered you a thing.", "Let me look at you. You're cold right through. We'll soon see to that.",
            "Don't mind the noise. It's only pleased to see you.", "Hang here by me a minute, {name}. There's a draught from the stairs.", "{years}, and I don't suppose that you ever once sat down by a fire. Well.",
            "Good evening. You'll excuse my not shaking hands. I've seen what it does.", "You're the first tonight who's looked at it, and not at the floor.",
            "Have you come far? They've all come far. I've never had anybody from next door.", "That's a thin coat that you've got on. That's only paint, that. Come closer.",
        ],
        Gloat::Names => &[
            "{name}. That's a name for a house with a porch.", "{name}, is it. I'll say it when you go in. Somebody ought to.", "I had another {name}, in the spring. Went a lovely green.",
            "I never forget a name. I forget whose it was.", "You can leave your name with me. It's the one thing that I've never had to rake out.",
        ],
        Gloat::Price => &[
            "{price}? Is that all they gave? I'd have given more. I'd have given you my chair.", "Never mind what they wrote down. It's all one price, once it runs.", "You'd fetch {price}, up there. Down here you're only company.",
            "They'll tell you upstairs what you're worth. I'll tell you what you weigh. It's kinder.", "I never look at the ticket. It curls up so quickly.", "They've valued you as you stand. Nobody stands, in here.",
        ],
        Gloat::Slow => &[
            "There's no hurry. It doesn't go out.", "Feet first. There. One gets into a hot bath by degrees.", "You tell me if it's too much. I can't do anything about it. But you tell me.",
            "That's only the paint. It makes a fuss, paint. You'll be quieter underneath.", "There's a bit in the middle that nobody cares for. I always say something kind, in that bit. There.",
            "You're doing very nicely. I've had them twice your size who made twice the fuss.", "I could bank it down, if it's too bright for you. It'd only take longer. No? No.",
            "That sound's you. It's all right. A kettle does the same.", "Give it your hands first. That's how one makes friends with it.",
        ],
        Gloat::Pleads => &[
            "I know. I know. They all say so, and then they stop saying so, and it's warm.", "What would you go back to? It's raining. They've let your room.", "You're only tired. Everybody says 'please' when they're tired.",
            "If it were up to me none of you'd have to be carried. You'd walk in, and I'd hold the door.", "There, there. It's only a door. You've been through doors.",
            "You ask so nicely. I've told it how nicely you ask. It doesn't know any words.", "Be cross with me, if you like. Don't be cross with it. It's never met anybody who wasn't.",
            "What is it that you're keeping it all for? You can't take it upstairs.",
        ],
        Gloat::Silent => &[
            "You needn't say anything. I like somebody who can sit quiet by a fire.", "Deep one, are you. The deep ones hold the heat.", "That's right. Listen to it. It says the same thing all night, and I've never got tired of it.",
            "I'll talk, then. I had one in here on Ashday who never said a word, and then sang.",
        ],
        Gloat::Shows => &[
            "Here's your {part}. I'll keep it by you. It can go in with you, if you'd like the company.", "Look at that {part}. That's good stuff. That'll go like butter.",
            "Somebody left the {part} on the step. I don't like to see a thing left out in the cold.", "I'll warm the {part} for you. There. Now you know what the rest of you has to look forward to.",
            "That's come off, has it? Well. That's one bit of you that needn't be cold any more.", "This'll be the {part} that you did everything with. One can see that. It's got a shine on it.",
            "There's a good evening's warmth in a {part}.", "You won't want this back. You think that you do. I've never known anybody come up for theirs.",
        ],
        Gloat::Drops => &[
            "Dear, dear. Never mind. It doesn't matter if it's cracked, where it's going.", "Leave it lie. It'll find its own way down. Everything does.", "Let it roll. It's only come to see what the light is.",
            "It's gone cold already, and it's only been on the floor a minute. You see how it is, out there.",
        ],
        Gloat::Done => &["There. And so set against it, to begin with.", "Look at that colour. You'd never have known that it was in there.", "That's {name} comfortable.", "Shut the lid, or we'll lose the warm."],
        Gloat::Waits => &[
            "Go on. It's only the one step, and then there aren't any more.", "I won't push. I've never pushed anybody. I just stand here, and it gets late.", "You think about it. Mind, it's a cold place to think.",
            "I've my hands out. You've only to lean.", "The last one said, '{last}' And then it was warm.", "It likes you. It doesn't go that colour for everybody.",
            "Some of them count. Some of them tell me about a garden. You do as you please.", "I've the door open for you, and I'm letting the heat out. I don't mind. I only mention it.",
        ],
        Gloat::Hope => &[
            "There. We'll all have a sit. No, nobody's coming. It's only nice to sit.", "Rest a bit. You were going past so quickly that I'd hardly said good evening.",
            "Would you like to go up again? No, I only wondered. I wondered whether you would.", "I've had it stopped for you. If you're quiet you can hear the street. I don't know why you'd want to.",
        ],
        Gloat::Stopped => &[
            "You've stopped it. Well, well. Come and warm your hands, then, and tell me what you're going to do with them all.", "You'll have to hold that button down all night, every night, for ever. I'll bring you a chair.",
            "I don't mind. I've waited for slower things than you.", "That was a kind thought. I'd a kind thought myself, once, and I let the fire down. They all set.",
        ],
        Gloat::Restarts => &[
            "There, off we go again. That was a nice rest, wasn't it? I could see that it did you good.", "You were nearly warm, just from hoping. Did you feel that? That's all it is, you know.",
            "I'm sorry, my dears. I'd have let you stop. It's the stove that wants company.", "Up we get. If we sit any longer we shan't want to go in at all.",
        ],
        Gloat::Starts => &[
            "There. I knew that you'd a kind face. It's a hard thing, to leave somebody hanging.", "It doesn't do to let it get cold, and it doesn't do to let them get used to it. You're quite right.",
            "That's the way. You start it, and you needn't look. Most of them don't look.", "You did that quite gently. Would you like to try the lid?",
        ],
        Gloat::Caught => &[
            "You'll have been cold, out there on the stairs. What did you want to go out there for?", "Nobody's cross. We were worried.", "They all run up. I don't know what they think is up there. It's only where they came from.",
            "Let {name} stand by me a minute. One's legs go, after running.",
        ],
        Gloat::Bored => &[
            "Nobody on the rail. I've put an extra shovel on, so that it'll be nice for whoever's next.", "It's a long evening, with nobody in. One hears the bricks.", "Somebody will be along. There's always somebody who's cold.",
            "I've warmed the ladles. I've let them cool, and I've warmed them again.",
        ],
        Gloat::Wish => &[
            "What would you like? I can do warm. I'm afraid that warm is all I do.", "You'd like to see the sky. Look in there, then. That's every evening you ever saw, and it isn't going to go dark.",
            "Tell me a thing that you've never told anybody. I'll put it in with you, and it won't get out.", "You want your hand held. I've only ladles. They're nice and warm, though.",
        ],
        Gloat::Alone => &[
            "I was cold once. They hadn't lit me yet. I remember all of it.", "Don't go out. Don't go out. There. There's a good girl. Don't go out.",
            "It'd be a fine thing if one of them came in by themselves. Just the once. Just came in, and said good evening.", "Who did I have this morning? There was a tall one. There was one who laughed.",
        ],
        Gloat::OldOne => &[
            "We don't sit on that side.", "It's not cold, that wall. I've put my hand on it. It ought to be cold.", "It takes what I rake out. I say good night to it. I don't turn my back to say it.",
            "There was warm down here before there was me. I don't like to think what for.",
        ],
        Gloat::You => &[
            "Stand nearer. You'll see nothing from there, and you're shivering.", "You may look. They like to see a face that isn't working.",
            "I've had people stand there before. They all say that it's beautiful. Then they don't come again.", "You've a good colour, for one of the other sort. What is it that keeps you warm? All that wet?",
        ],
        Gloat::Asks => &[
            "{name}? You've just missed them. You can have a look. That bit there, the gold bit, that might be.", "You want {name} back. I don't like to wake people.",
            "You can have {name} as soon as it's set. How would you like it? I've a mould for a doorstop.", "I couldn't tell you which was {name}. They've all got so friendly in there.",
            "You're a minute late, my dear. Everybody's a minute late. I could put the kettle on.", "Somebody that you knew? Stand there a while. When it spits, I always think that that's one of them.",
        ],
        Gloat::Brings => &[
            "You brought {name} yourself? That's good of you. Most people send.", "In out of the cold, the pair of you. Which of you is it for?", "Did you tell {name} where you were going? No. No, it's best as a surprise.",
            "Don't stand in the door. One in, one out, that's how we keep the heat.",
        ],
        Gloat::Off => &["This one's gone on ahead.", "Empty. Poor thing. Somebody let the stove go out.", "I still say 'mind your head'. It costs nothing.", "No use putting that one by the fire. You can't warm a room that nobody's in."],
        Gloat::Mend => &[
            "There's a crack in my grate. I know. I can feel the draught from the inside.", "They relined me in the winter. I had to be let out for it. We won't talk about that.",
            "It's only a door on me that's dropped. Don't look in. I've somebody in there.", "If I burn through, I burn through. It'll be a nice evening for somebody.",
        ],
        Gloat::Jam => &[
            "It's choked on something. Give it time. One oughtn't to be hurried with one's mouth full.", "Somebody's got wedged. You can't blame them. People will stop in a doorway.",
            "I'll see to it. Long arms, and nothing on them that minds.", "There, there. It wasn't you. Well, it was you. It's all right.",
        ],
        Gloat::Each => &[
            "Up on your feet, look at you. You'll feel the cold more than most. It gets in at the seams.", "I know that arm. I had the rest of it in here.",
            "You come down and sit with me, when they've done with you up there. You will, you know.", "Nobody belongs together, my dear. You should see them in the pot. They make no fuss about it at all.",
        ],
        Gloat::Square => &[
            "There, that's cosier. Everything tucked in.", "You'll keep the heat better, that shape. I've always said so.", "You look like a loaf. Now, don't take that wrong. I'm very fond of a loaf.",
            "When you've had enough of the stack, you say. I'm only downstairs.",
        ],
        Gloat::Head => &[
            "They're keeping you up there, are they? Well. When you get tired of being a head.", "It's a cold lot, up there, forty of them, and not a hand to rub.", "Good evening, {name}. Don't get up.",
            "I had your legs in here. They were no trouble.",
        ],
    }
}
/// The valet, and the head-taker's mate. She has shears for a left hand and a hairdresser's patter: all of it is questions, and she is hurt if nobody answers.
fn snips(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Come in, come in, sit, well, hang. And have we been away this year?", "Now, who did you last? No, don't tell me. I can see who did you last.", "Look at you! What are we having done? Everything? Everything.",
            "Is this your first time with us? You'll love it. Well. You'll have it.", "And what do you do with yourself, {name}? What did you?", "{years}! You don't look it! Do people say that to you? They ought to say that to you!",
            "Ooh, cold neck! Have you come straight from outside? Is it still going on, outside?", "Are you my four o'clock? Has it been four o'clock?", "Don't get up! Look at me, saying 'don't get up'! Are you comfy?",
        ],
        Gloat::Names => &[
            "{name}! I had a {name} on Moonday. Lovely neck. Are you related?", "{name}. Is that with one 'n' or two? I like to get it right on the bag.", "{name}, {name}, {name}. I'm hopeless with names. It's shoulders I remember.",
            "Now, don't say 'only {name}'. Everybody's only something. Who told you that you were only?", "What do they call you? No, what do they call you when you're not there?",
            "Do you answer to 'dear'? Everybody answers to 'dear', don't they, by the time that they've got to me?",
        ],
        Gloat::Price => &[
            "{price}! They never. With those elbows? I'd say something, if I were you. Are you going to say something?", "Do you know what they put you down for? Shall I tell you? Do you want to know? {price}. I shouldn't have said.",
            "You'd be worth more with a fringe. Everybody would. It takes the eye off the neck.", "It isn't what you fetch, is it, it's how you're turned out. Who told me that? She was only {price}.",
            "Do you know that they weigh you first? Before they've even seen you done? Isn't that rude?", "What would you have put? Go on. No, don't be modest, what would you have put?",
            "Is that all in? Is that with the bits in your pockets? Who's had the bits in your pockets?",
        ],
        Gloat::Slow => &[
            "Tell me if it pulls. Does that pull? What about that? You're not saying. Does it pull?", "Chin up. And down. And up. You've got a very willing chin, has anybody said?",
            "I like to take my time. The other one just goes through. How can you do a neck and not talk to it?", "And are we seeing anybody? Don't move. Is it anybody I'd have had?",
            "What's this? Is it a key? What does it open? You haven't left anybody in, have you?", "Arms up. Not that one. That's it. Isn't it nice, to have somebody do it for you?",
            "Who tied this? Did you tie this? It's ever so well tied. Who taught you?", "I knew somebody who had one just like that. Now, where did I put her?",
            "Is that too tight? Is it too loose? Is it coming away? It's meant to be coming away.", "My mate does them in half the time. But do they come out smiling? Would you say that you were?",
        ],
        Gloat::Pleads => &[
            "'Please'. That's nice. You don't hear it. You do hear it. You hear it all day, but it's nice.", "Ooh, you made me jump. Was that you? What did you say? Say it again, I'd my shears going.",
            "Don't be like that. I thought that we were having a nice time. Weren't we having a nice time?", "I can't stop in the middle, love, can I? How would you look?",
            "Shall I tell you what I tell them, when they say that? I tell them 'nearly done'. Nearly done! Is it working?", "Do you talk to everybody like this, or is it only when you're upset?",
            "What's that, dear? You'll have to speak up. Can you speak up? Is that up?", "You don't have to say 'please' to me. Did somebody tell you that you'd got to? What else did they say?",
        ],
        Gloat::Silent => &[
            "You're quiet. Is it me? Have I said something?", "Some people like to be left alone. I can take a hint. I can't, actually. Where are you from?",
            "I've told you about my week, and I've told you about my mate's arm, and you've not said a word. I think that's sad.", "I'm not offended. I'm only going to do this side a bit quicker.",
            "The one before you said, '{last}' Well! What do you say to that?",
        ],
        Gloat::Shows => &[
            "There. I'll just hold it up, so that you can see the back. Happy with that?", "That's all come off you! Would you believe it? You must feel so much lighter.",
            "Is that your natural {part}? It is? Well, you've been very lucky.", "What do we think? Say something. It's your {part}. Do you hate it?", "Do you want to keep a bit? People used to keep a bit. Where would you keep it?",
            "Who'd have thought that there was all this under it? Did you know? Why didn't you say?", "It's a lovely {part}, isn't it? Didn't anybody ever tell you? Why do they never tell people?",
        ],
        Gloat::Drops => &[
            "Oops. Don't look. Did you look?", "That wasn't me, that was my little arms. They've minds of their own. Say sorry. No, they won't.", "Somebody'll sweep that. Not me. I've a trade.",
            "It's all right, you've got another. Have you got another? Oh.",
        ],
        Gloat::Done => &[
            "There we are. All done. Was that so terrible? Nobody ever answers that one.", "And I'd only just got {name} talking. Isn't that always the way?",
            "Who's my next? Is it you? Don't look behind you, there's nobody behind you.", "Bye, {name}! Say that you'll come again! I always tell them to say it.",
        ],
        Gloat::Waits => &[
            "Shall I stop? I'll stop. There. What shall we talk about?", "Have you got somewhere to be? Where have you got to be?", "Guess how many I've done today. Go on. You're not guessing. Guess.",
            "I've got my shears open, and I've forgotten what I was going to say. Isn't that maddening? What was it?", "Can you feel a draught? I can't. I only ever know by people's faces.",
            "I always stop just here, and they always think that I've stopped. Isn't that funny? Why do you think that is?", "Have you noticed how quiet it goes? Do you think that they're listening? What shall we tell them?",
            "Are you thinking? Don't think. Has it ever helped?",
        ],
        Gloat::Hope => &[
            "Ooh, it's stopped! Do you think that somebody's come for you? Who would it be? What would they say?", "Is that somebody on the stairs? Do I look all right?",
            "If you could go home now, what's the first thing that you'd do? No, really. I'm interested. Would you sit down?", "Everybody perks up so, when it stops. Look at you. You've got quite a different neck.",
        ],
        Gloat::Stopped => &[
            "Did you do that? Was that you? Aren't you strong! Do you do that often?", "I'm in the middle of somebody. You don't stop in the middle of somebody. Would you like it?",
            "Well, now nobody's going anywhere. So. What's it like up there? What are they wearing?", "Are you cross? Is it something that we've done? You're breathing ever so fast. Do you do that by yourself?",
        ],
        Gloat::Restarts => &[
            "And we're off! Where were we? You were telling me about your holidays. You weren't? You were going to.", "Did you think? You did! Bless you. What did you think?",
            "False alarm! Aren't we silly? I'd nearly put my apron away.", "Was that somebody for you? It wasn't? Oh, well. It's generally for somebody else, isn't it?",
        ],
        Gloat::Starts => &[
            "Oh, you star. I'd run out of things to say to them. Can you imagine?", "Was it the way that they were all looking at you? It is awkward, isn't it?",
            "Do you do hands? You've got just the finger for it. Has nobody ever told you?", "There! That wasn't hard, was it? Everybody thinks that it'll be hard.",
        ],
        Gloat::Caught => &[
            "Where did you get to? I'd got everything laid out. Did you forget?", "Look at the state of those knees. Did you go by the stairs? Were there spiders?",
            "You've missed your turn, {name}, but I'll squeeze you in. Don't tell the others. Was it nice, outside?", "Was it something we did? You can say. I'd sooner that people said.",
        ],
        Gloat::Bored => &[
            "Not a soul. I've sharpened everything. Do you want to see it split a hair? Has anybody got a hair?", "I've been practising on the curtain. Does it look shorter to you?",
            "If somebody doesn't come in a minute I'll have to do my own.", "What do people do, who haven't got people?",
        ],
        Gloat::Wish => &[
            "Anything that you'd like before I start? A magazine? We've only the one. Would you mind if it's got no pictures left?",
            "What would you have had done, if you could have had anything? Go on. I'll tell everybody that it's what you had.", "You want to see outside? What for? It's only people who've had their hair done.",
            "Do you know, nobody ever asks for scissors? Not one. Wouldn't you ask for scissors?",
        ],
        Gloat::Alone => &[
            "And have you been away? No. And have you been away? Yes, by the sea. Were there donkeys? There were donkeys.", "She did talk to me. She did. She said 'oh'.",
            "Am I going on? Somebody'd say, wouldn't they, if I were going on?", "It's only chat. It's not as if I want to know.",
        ],
        Gloat::OldOne => &[
            "We don't do that one's. What? Nothing. Have you had your eyes done?", "Ooh, no. No, no. Did you see the new lamps? Aren't they nice, the new lamps?", "Who's been talking? It's a wall. Look at my shears. Are they shaking?",
            "It asked me something, once. I didn't answer. Me.",
        ],
        Gloat::You => &[
            "Are you next, or are you just with somebody?", "You can sit down, if you like. People do. They sit, and they look at their knees. Are you waiting for anybody?",
            "You're ever so good, just to stand. What is it that you're thinking? Is it about your neck?", "Did you do that yourself? The parting? In the dark?",
        ],
        Gloat::Asks => &[
            "{name}? Which one's {name}? What was the neck like?", "Do you want all of {name}, or would you be happy with the top? It's the top that people come in for.",
            "Oh, are you the one that {name} was on about? Shall I tell you what I was told?", "Should you have rung? I've only just swept up.", "Have you tried upstairs? Have you tried the drum? Have you tried not minding?",
        ],
        Gloat::Brings => &[
            "And who's this that you've brought me? {name}! Did they tell you what it's for? They never tell you, do they?", "Are you stopping, or will you come back? They mostly don't come back. I don't mind. We have a nice chat.",
            "What did you want done, exactly? Only I don't like to go by the customer. The customer says 'don't'.", "Is it a treat? Is it for something special? You've gone quiet. It isn't a treat, is it?",
        ],
        Gloat::Off => &[
            "And how are we? We're very well. Have we been away? We have, haven't we. We've been right away.", "This one's not in. I hate that. It's like talking to a hat.",
            "I'll just do you quickly. You won't mind? You see, that's what's wrong with it.", "Hello? Did somebody start on you? Who was it? You'd have liked me. We'd have had a laugh.",
        ],
        Gloat::Mend => &[
            "One of my little arms has come off. I've put it in my pocket. It's still tidying.", "Is my coat straight at the back? I've asked eleven of you today. Is it?", "My blade's loose. Does it show? Would you say, if it showed?",
            "I ought to have it seen to. But who's any good? Who does yours?",
        ],
        Gloat::Jam => &[
            "It's stuck! Who's stuck? Are you stuck, dear? Don't pull. Did you pull?", "There's a sleeve in it. There's always a sleeve. Whose is this? Does anybody want it?",
            "Talk among yourselves! Go on! Haven't you got anything to say to each other?", "Hang on, everybody! Well, you are hanging on. Aren't you good?",
        ],
        Gloat::Each => &[
            "I know those ears! I did those ears! Didn't you use to have a body?", "Turn round! Who did your seams? I'd have matched the thread. Did you not like to say?",
            "And do we go out at all, now? Do people say anything? What do they say?", "Which of you is it that I'm talking to? Do the others mind? One of you's gone quiet.",
        ],
        Gloat::Square => &[
            "Well, that's a change! Do you like it? You'll find that it's ever so easy to keep.", "Can you still hear me in there? Is it dark? Are your knees in your ears?", "It takes years off, doesn't it? It takes everything off.",
            "Now, where do I start with you? Is that the front? Hello! Is that the front?",
        ],
        Gloat::Head => &[
            "Now, that's a nice clean line. Look at that. Couldn't you put that on anything?", "You'll be with the others. They'll want something new to talk about. Shall I tell you about me?",
            "There's just the one bit of hair. There. Now you look like yourself. What there is.", "You'll find that people look at your face more. Isn't that what one always wants?",
        ],
    }
}
/// Whoever minds the rail, with beads on its ribs. Numbers, and very little round them. It has never used a name, and it miscounts on purpose, once, so that somebody hopes.
fn forty(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "{n}. Hang straight.", "{n}. You were {more}.", "One head, two arms, two legs. Five. For now.", "Another. It's always another.", "{years}. I'd have said nine.", "In at six minutes past. You'll be out before the quarter.",
            "Two eyes. One's slow. I'll put one and a half.", "You've ten bolts in you that are the wrong size. I can hear it from here.",
        ],
        Gloat::Names => &[
            "No. You're {n}.", "That's letters. I don't do letters.", "How many letters? There. That's all I want of it.", "I had three with that name. I had them as six, nineteen and thirty.",
            "Say it, if it helps. I'll count how often.",
        ],
        Gloat::Price => &[
            "{price}. That's for all six of you. Head, trunk, four.", "Down two since breakfast.", "{price}. Less an arm. Less an arm. You do it.",
            "You were more than the last one and less than the next one. That's all that a price is.", "You lost nine by coming in at that door. Everybody does.", "Five for the left. Four for the right. You favour it.",
        ],
        Gloat::Slow => &[
            "Four bolts. Four. Four. Three.", "Nine turns. You'll want to count. Everybody counts.", "It's sixty seconds. I make them all the same length. You won't.", "That's a quarter. Quarters are the long ones.",
            "I've lost count. No, I haven't. I only say that.", "Halfway. It's halfway for longer than you'd think.", "Six threads to the turn. Eleven turns. You'll do the sum. Everybody gets it wrong.",
            "That one came out in four. The last one was nine. I don't like it when they come out in four.", "One button. Two buttons. One key. That's what you come to, in small things. Seven.", "Nine left. Nine what. You'll see.",
        ],
        Gloat::Pleads => &[
            "That's eleven times that you've said that.", "Please. Twenty-six. The most is four hundred and nine.", "Nobody's got off by asking. None. I keep a column for it. It's very clean.",
            "One says 'please'. Two say 'please'. It doesn't add up to anything.", "'{last}' That was the last one. Count the words. It's not many.", "Say it once more, and it's a round number.",
            "There's no plus on this. I've looked.", "You want more? More's not a number. How many more?",
        ],
        Gloat::Silent => &["Nought.", "You're counting too. I can tell. What did you get?", "No words. That's the quickest to write down.", "Good. I'd lost my place."],
        Gloat::Shows => &[
            "You came in as six. Count yourself.", "That's one. Say it with me. One.", "Take away. That's what it's called. Take away.", "One {part}. It goes in the left-hand column.",
            "Same number on it as on you. That's two of you on the books.", "That counts up to five, all by itself. Watch the end of it.", "Two of those, you had. One's 'had', now.",
        ],
        Gloat::Drops => &["Minus one.", "That was one bit. That's two bits. It's more, and it's worth less.", "I heard three bounces. I've got two. Nobody move.", "Four metres. Then eleven. Then eight. That's the bottom."],
        Gloat::Done => &["There goes the bead.", "None left over. I like it when there's none left over.", "Four minutes ten. That's good. It isn't the best.", "And the next one's one. It always goes back to one."],
        Gloat::Waits => &[
            "Ten. Nine. Eight. I'm in no hurry for seven.", "Three. Two. Three. I went wrong. Did you think something?", "I've stopped at two. You can hang a long while between two and one.",
            "Count with me. You've stopped. Why have you stopped?", "I could leave out a few. Which ones don't you want?", "That's a minute gone. You weren't using it.", "Twenty. No. You looked as if you'd like twenty. It's six.",
            "Nobody's ever got me as far as one. They always stop me at two.",
        ],
        Gloat::Hope => &[
            "That's the lot. Twelve. That was the last. No. Thirteen.", "I make it one too many. Is somebody going home?", "I've one here that I can't account for. It might be you. It might be let off.",
            "Hold on. I've got you down twice. If you're down twice you cancel out.",
        ],
        Gloat::Stopped => &[
            "Stopped. Forty-one seconds. Forty-two. That's all coming off somebody.", "How many did you want to save? Give me the figure. There's always a figure.", "You're one. There's one of you. I've put it down.",
            "You've cost me nine.",
        ],
        Gloat::Restarts => &["As I was saying. {less}.", "You hoped for a minute and a half. I timed it. It's about the usual.", "I kept the place. I kept everybody's place.", "That was a rest. Rests count."],
        Gloat::Starts => &[
            "That's one that you've started. They're all yours, from here. I'll put them down to you.", "Twelve seconds, and you let go. I'd given you ten.", "Thank you. We're eleven behind. You'll see, we'll make it up.",
            "Two presses. One off, one on. That comes to nothing. It generally does.",
        ],
        Gloat::Caught => &["There were eleven. There are twelve. Good.", "You got nineteen steps. There are a hundred and four.", "I knew that you'd gone. It came out even.", "Back where you were. I'd left the gap."],
        Gloat::Bored => &[
            "Nothing. Nothing. Nothing. That's three.", "I've counted the rivets. I've counted them down. They're all still there.", "Give me something to take away from.",
            "There are eleven hundred links in that chain. I've given each of them somebody.",
        ],
        Gloat::Wish => &[
            "One. You get one. Don't say 'two more'. They all say that.", "You'd like more time. How much? Put a figure on it. I'll tell you if it's been granted.", "That's four wishes today, and they were all the same one.",
            "I can tell you how many went before you. That's all I've got. It's a good number.",
        ],
        Gloat::Alone => &["There were forty of us. Then there were thirty-nine. I got to like it.", "Ten beads. Ten beads. Ten beads. Nine.", "If I stopped it might be nought.", "There's hardly any room left on me. I'll have to start on the insides."],
        Gloat::OldOne => &["I don't count that one.", "Whatever goes in there, I take it off twice. It still comes out wrong.", "It counts as well. You can hear it. It's ahead of me.", "There isn't a number. No. Leave it."],
        Gloat::You => &[
            "You've been there four minutes. You've looked away twice.", "You want to know how many. They all want to know how many. Then they don't.", "Stand on the other side of the line. You're upsetting the total.",
            "That's one, looking. It used to be none.",
        ],
        Gloat::Asks => &[
            "Which number? I can't help you with that. That's a name.", "When? What hour? Then it'd be nineteen, and nineteen's in four places.", "One out leaves a gap. Are you offering?",
            "That's been taken off. I'd have to put it back on. I've never put one back on.",
        ],
        Gloat::Brings => &[
            "One. And you? One, then. Only the one.", "You came as two. You'll find that it's quicker, going home.", "How many's that that you've brought us? I've got it here. Do you want it?",
            "Make a stroke there. Everybody can make a stroke.",
        ],
        Gloat::Off => &["Half. I count those half.", "That's one that won't correct me.", "Nobody in. It still takes up one.", "Dark. They go in the other column. It's the longer column."],
        Gloat::Mend => &[
            "I've dropped a bead. Nobody move. That was somebody.", "Rib four's loose. I've been getting nines.", "They gave me a new wire. It runs too easily. I was on sixty before I'd looked.",
            "That's a new plate. There's nothing on it. I don't like it. I'll do Moonday's again.",
        ],
        Gloat::Jam => &["That's two, in a place for one.", "Pull it out, and we'll see how many it was.", "Nobody through. Nobody through. Somebody through. Part of somebody.", "Stuck at a half. I don't do halves on that side."],
        Gloat::Each => &[
            "I've taken all of you off already. Now you're here. That puts me out by one.", "Left arm, two hundred and six. Right arm, nineteen. I remember when you were further apart.",
            "You add up. I'll give you that. I don't say what to.", "Six bits. Six numbers. Don't ask me to call that one.",
        ],
        Gloat::Square => &[
            "Six sides. It's the first time that I've known where I am with you.", "Twenty-seven to a stack. Somebody has to be the one in the middle.", "Same weight. I checked. I'd thought that there'd be less.",
            "Face, back, two sides, top, bottom. You've come out even.",
        ],
        Gloat::Head => &[
            "That's a sixth. It's the sixth that talks.", "Forty in there, when it's full. It's never full. One of them's always just gone.", "I'll have you down as kept. There isn't a number for how long.",
            "Eighth along. Third ring. I say it so that somebody will have told you.",
        ],
    }
}
/// Whoever sorts the heap. She has hooks, and collects hands, and introduces them to each other. She sings under her breath, and does not get to the end of her.
fn rake(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Hm, hm. Oh, who's. Let me see your hands, my lovely. No, turn them. Oh.", "There's a new one come, hm, hm, there's a new one come. And both of them on. A pair.", "Come by me. I won't. I only want to look at the left one.",
            "You're not broken at all, my lovely. You're in with the. Never mind. I'll find what's broken.", "Hm, hm. You're worn. Just there, on the inside. What was it that you used to carry, my lovely?",
            "Don't shake hands with the others. They'll only tell you that I'm. I'm not. I'm very careful.", "I heard you coming. You tap. On your leg, with the little one. You don't know that you do it.",
        ],
        Gloat::Names => &[
            "{name}. I'd a hand called {name}. It never would lie flat.", "Hm. {name}. That'll do for the right one. What do you call the left?", "Don't tell me yours, my lovely. Tell me theirs.",
            "{name}, this is Duchess. Duchess, this is. Shake hands. No, she'll do it.", "They all get a name, in my sack. They'll have had one before. But they can't.",
        ],
        Gloat::Price => &[
            "They've put {price}. That's for all of. They never look at the hands. I'd give the whole {price} for that thumb.", "What's a hand worth, hm, hm? What's it holding? That's what I always.",
            "You're dear, my lovely. They'll want you upstairs. They'll want. We'll see what they don't want.", "I had one for nothing. It was just lying there. The best of them are always just.",
            "They put the thumb in with the hand. They put the thumb in with the. I ask you.", "A pair's worth three. I don't know why. It's only that they look so.",
        ],
        Gloat::Slow => &[
            "Slowly, slowly. You'll bruise the. That's it. Fingers last.", "Open. There, it opened. It did that by itself, did you see? It likes me.", "I don't pull. I just keep hold, and then after a time you've.",
            "There's always one finger that doesn't want to. Hm, hm. I've a soft spot for that one.", "{years} of holding on to things, my lovely. And look, you'd still rather not.",
            "Mind the wrist. Oh, mind the wrist. That's where they keep all the waving.", "Not the thumb first. The others won't know what to hold on.", "It's stopped shaking. It knows me. It's only you who's still.",
            "Nearly. Nearly. I've the sack open, hm, hm, I've the sack open wide.", "What's it got? It's got something. Open, my lovely. Oh. It's only holding on to itself.",
        ],
        Gloat::Pleads => &[
            "Hush. They can hear you. They've only just gone off.", "Don't you fret, my lovely. It's not you that I'm. It's only what's on the end.",
            "You're squeezing. Oh, that's. You've such a lot of feeling in there. Don't waste it on me.", "I'd let go, my lovely, I would. It's the hooks. They only go the one.", "The left's not made a sound. The left's being so.",
            "I'd one that clapped, once, when it was all over. I never found out whether it meant.", "You don't need it for saying 'please'. Look, you're doing it without.",
        ],
        Gloat::Silent => &[
            "You don't say much. It's all right. Your hands are saying. Oh, the things that they're saying.", "Nothing to say for yourself, my lovely? I'll ask the left.", "Quiet one. Hm, hm. The quiet ones fidget.",
            "You hold it in, and it comes out at the. Look. Look at the little finger.", "The last one said, '{last}' But the hands never said it. The hands were ever so.",
        ],
        Gloat::Shows => &[
            "Look. Look what you had. And you kept it in a pocket.", "There's your {part}, my lovely. Isn't it. I'll not say anything. I'll just hold it a minute.", "Wave to it. Go on. It'll wave. It's only shy with.",
            "This one goes in the sack, with the good ones. On top, where it can hear.", "Do you know, you've never once looked at the back of it? There's a whole.",
            "It's asking for you. It'll stop. I just stroke it along the, and it stops.", "That's soap, and that's a door handle, and that's somebody's hair. It's all still on there, my lovely.",
        ],
        Gloat::Drops => &[
            "Oh, you clumsy. It's all right, my lovely, it's all right, I've got you.", "It jumped. It wanted to go down. They do, some of them, they want to see the.", "That'll be the sack. There's always one who climbs out.",
            "Down it goes, hm, hm, down it goes. Leave it. It'll come when it's.",
        ],
        Gloat::Done => &[
            "That's the rest of it gone. It was only in the way.", "Hm, hm, hm. All gone but the. And I've got those.", "You'll not be lonely, my lovely. There's thirty of you in here.",
            "I'll tell them who you were. No. I'll say that you were somebody who. They like a story.",
        ],
        Gloat::Waits => &[
            "Shh. It's dropping off. You can feel it, it goes heavy, and then it.", "Hm, hm-hm. I never can remember how it goes on. You'd know. How does it go on?", "If you'd just give it me, my lovely. I'd sooner be given.",
            "I'm in no. You take your time. I'll just hold on here, at the end of you.", "Fold them, my lovely. Go on. They like to be together, at the.",
            "They're getting cold. You're not sending them anything. You're keeping it all for.", "One, two, three, four, and the little one. I always do the little one last. It likes to be.",
        ],
        Gloat::Hope => &[
            "You might go home. You might. You'd leave me the one, though, to remember you.", "Hm, hm, going home, going home. That's only the song, my lovely.",
            "They've stopped. Perhaps they only wanted to. No. Give us your hand, while we wait.", "There's a door up there. I've never been through it. I've had hands that had. They say that it's.",
        ],
        Gloat::Stopped => &[
            "Oh, you've lovely. You pressed that with your own. Do it again, do it slowly.", "You've stopped it. Does that mean that you'll be staying, my lovely? Take your gloves off.",
            "Now they'll all get cold. You've not thought about the. They curl up, when they're cold.", "Nobody stops it with the left. You did it with the left. Oh, I'd know you anywhere.",
        ],
        Gloat::Restarts => &[
            "There it goes, hm, hm, and round it. You can let go of each other now.", "I knew it would. It always does, just as you've got your fingers round the.",
            "It's off again. And you'd just let your fingers go. I felt it. That's the time to.", "Never mind, my lovely. You'd only have got used to having them.",
        ],
        Gloat::Starts => &[
            "With one finger! Did you see that? All of them going along, and just the one.", "Your hand did that. You didn't, I saw your face. It was all the hand.",
            "They like to be moving. It's the stopping that makes them think about where they've.", "Oh, a light touch. Has anybody ever had a cast of it? They ought. Before it.",
        ],
        Gloat::Caught => &[
            "There you are. I knew you by the print on the rail.", "You went off without saying. And look, you've scraped them. You've scraped them both.", "They ran, my lovely. You only went along.",
            "I had you by the. It was only the sleeve, and then it was you. Hm, hm.",
        ],
        Gloat::Bored => &[
            "I've had them all out, and put them back by size. I've had them out by who'd get on.", "We played at cards, the six of us. I lost. They've got better. They never used to hold.",
            "It's a long heap, hm, hm-hm, and none of it's looking at me.", "There was one under the heap that wouldn't let go of nothing. I gave it a spoon. It's happy now.",
        ],
        Gloat::Wish => &[
            "What would you like to hold, my lovely? One last. I've a doorknob. They like a doorknob.", "You want somebody to hold your. I've got somebody. I've got thirty.", "I'd sing you one. I only know the beginnings.",
            "Write it down, my lovely. Oh. Well. Tell me, and I'll find a hand that writes.",
        ],
        Gloat::Alone => &[
            "I had hands. They were. I don't know that I looked at them enough.", "One of you's been writing. It's all over the lining of the sack. I can't read.",
            "Say good night to Thimble. Say good night to Duchess. Say good night to Left. Left. Say good night.", "Who's got my finger? Hm, hm. You have. You always have.",
        ],
        Gloat::OldOne => &["It's got hands. Don't. I don't want those ones.", "I put one in there once, to see. It was out again in the morning. Folded.", "No, I don't go along that wall. They all make fists.", "We don't sing down there. It joins in."],
        Gloat::You => &[
            "You've your hands in your pockets. That's not. Are they all right? Are they cold?", "Let me see. I'll not touch. Oh, bitten nails. What are you worried about, my lovely?",
            "I'll show you something. Don't tell. Look. She's holding her own thumb.", "You've been leaning on the rail with the right. I've been over and looked. It was still warm.",
        ],
        Gloat::Asks => &[
            "{name}. Which would you know again, the left or the right? I could do you one of the.", "You can have a feel in the sack, my lovely. If one of them takes hold of you, that's.",
            "They're not all the one person any more. I could find you about half of.", "Did you hold it much, when you had it? Then how would you know?",
        ],
        Gloat::Brings => &[
            "Oh, you've brought. And you're holding hands. Don't let go yet. Let me look at it.", "There's always one who waves. Which of you's going to wave?",
            "You've had the best years out of those. Look at the knuckles. It's all right, I like them when they've.", "Give {name} here. No, by the wrist. You've never had to hold on, have you, my lovely?",
        ],
        Gloat::Off => &[
            "Empty, and such lovely. Somebody's walked out, and left the gloves.", "Nobody home. But the fingers are still. There. They do that for days.",
            "It's only the one nail that's been done. Somebody didn't finish. Hm. I'll finish it.", "This one let go a long time ago. Hm, hm. I'll go round it.",
        ],
        Gloat::Mend => &[
            "I had one sewn on for a week. A proper one. It kept trying to get away.", "Somebody help me with my. I can't do it up. Isn't that silly? I've a whole sack, and I can't.",
            "Hook's bent. I'll straighten it on the. No, I'll leave it. It holds better crooked.", "There's a hole in the sack, my lovelies. Nobody's to look through it.",
        ],
        Gloat::Jam => &[
            "They've got hold of each other, in there. They won't. Well, would you?", "It isn't stuck. It's holding on. That's not the same, my lovely, I'd know.", "That's a grip. Oh, that's a good grip. It'd be a shame to.",
            "Let me. I've the reach. Hm, hm. Oh. It's got hold of me, now.",
        ],
        Gloat::Each => &[
            "That's Duchess! Look at you! And on such a. Does she behave? She pinches.", "You want to keep those two apart at night. They never got on. They were in my sack for a month.",
            "Let me just say hello to the left one. You needn't listen.", "I gave you that. That was from me. Do you use it? You could use it more.",
        ],
        Gloat::Square => &[
            "There's one fingertip. Look, there, by the corner. Hello. Hello, you.", "Where are they? Are they in the middle? Oh, my lovely, can you still feel them?",
            "They should have asked me first. I'd have had the hands out. It's like folding a coat with the.", "All curled up. They'll be holding on to something in there. I hope that it's one another.",
        ],
        Gloat::Head => &[
            "They send their love. They can't say it. They just open, and shut.", "You still move them. I can feel it, in the sack. Every time that you're frightened they all go still.",
            "I've got yours. They're together. I don't split up a pair unless they've.", "You'll stop wanting to scratch. They do, after a year or. Then it's only the hand that itches.",
        ],
    }
}
/// Whoever minds the hammer. He has learnt for how long one can wait before one begins to beg, and stops there. One dry line, and then nothing.
fn pestle(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &["On your back. You'll want to see it.", "You're early.", "Lie down. No. Higher.", "There's a dent there. You'll fit.", "Look up. No. Further.", "You'll be the fourth.", "It's only heavy. It's nothing else."],
        Gloat::Names => &["{name}. That's soon said.", "It'll be flat by this evening, your name.", "Say it again when it's up there.", "I've heard it."],
        Gloat::Price => &["That's before.", "They always ask before. Nobody asks after.", "{price}. By weight. I don't change the weight.", "It doesn't go down. It goes sideways.", "It's all one to the floor.", "I get paid by the blow."],
        Gloat::Slow => &[
            "That's the chain. You'll get to know it.", "It goes up slower than it comes down.", "I could let it go now. I'm thinking about it.", "One.", "{years}. It takes a second.", "Click.",
            "You can talk. It can't hear you. I can.", "I don't rush it. It does its own rushing, at the end.", "That's one link. There are forty.",
        ],
        Gloat::Pleads => &[
            "There it is.", "That was at nine seconds. The last one went to fourteen.", "You've started. Good. I'd nothing to listen to.", "Go on.", "To me, or to it?", "Louder doesn't hold it up.", "I've had longer ones.",
            "You said that to the last click.",
        ],
        Gloat::Silent => &["You're good.", "Longer than most.", "Nobody lasts past the click.", "I can hear you not saying it."],
        Gloat::Shows => &[
            "Have a look. It fits under a door now.", "That was the {part}.", "It was always going to be that shape.", "Hold it to the light. You can see through the {part}.", "That {part} used to bend.",
            "Read that. It's your number. It's got wider.", "Keep it. It's a tray.",
        ],
        Gloat::Drops => &["When I drop something, you'll know.", "That wasn't me.", "It's only practice.", "Too soon."],
        Gloat::Done => &["You could post that.", "They stop looking up.", "Flat.", "It rings a bit, after. That isn't them."],
        Gloat::Waits => &[
            "I like this bit. I don't do anything in it.", "I'm not going to say when.", "It's up. It's not tired.", "You blinked. You thought that that was it.", "The last one said, '{last}' What have you got.",
            "It moved. No. That was you.", "Somebody asked me what I'm waiting for. I've forgotten.", "You can shut your eyes. It's the same.", "The next one might be it. Or the one after.",
        ],
        Gloat::Hope => &["There's a pin in it. I'm holding the pin.", "It might not fall. It's steel. It's got no opinion.", "I've put the brake on. I didn't say for how long.", "You can get up. Slowly. See how far you get."],
        Gloat::Stopped => &[
            "You've done my job for me. That's the pause.", "It was up. Now it has to hang there. That's worse. Ask them.", "I'd have stopped it myself. I wouldn't have told them.",
            "It's not me that you've stopped. It's only the hammer.",
        ],
        Gloat::Restarts => &["There.", "You'd started to think about something else. I saw.", "That was only the other half of it.", "It knows the way down."],
        Gloat::Starts => &["People can't stand it. It's always the ones who aren't under it.", "I'd have given it another minute.", "You didn't look up.", "So you know when, too."],
        Gloat::Caught => &["You ran. It waited. That's what it does.", "You left a warm patch.", "Same place. Lie down.", "You looked back at it from the stairs. They do."],
        Gloat::Bored => &["It's up. There's nobody under it. Seems a pity.", "I let it fall on nothing. It isn't the same.", "Quiet's no good by itself.", "I've oiled the pin. It'll go easier. I don't know that I want that."],
        Gloat::Wish => &["You want a bit longer. You can have a bit longer.", "Most of them ask me to get on with it. I take that as a wish.", "What else?", "I'll tell you when it's coming. I won't. But I'll say that I will."],
        Gloat::Alone => &[
            "One of them looked at me, and not at it. I still think about that.", "Up. Up. Up. And.", "Somebody was humming, under there. I let it hang till the tune was over. Then it was over.",
            "If it ever came down by itself, I'd want to be told.",
        ],
        Gloat::OldOne => &["It waits better than I do.", "No.", "I went and stood in front of it. I lasted six seconds.", "Ask somebody else. Then don't listen."],
        Gloat::You => &["You're standing under it.", "You flinched before it fell.", "It's better if you don't know when.", "You can leave. You'd hear it from the stairs, though."],
        Gloat::Asks => &["Which side up?", "{name}'s under there. You could fetch them. It's only held by a chain.", "That'd be the thin one.", "You can have them. You'll want to roll them."],
        Gloat::Brings => &["Does {name} know?", "On there. No. Not you.", "You can stay. It's loud.", "They always tell them that it's a bed."],
        Gloat::Off => &["No use. It doesn't look up.", "That's just work.", "I don't wait for those.", "I did wait, once. Four hours. It was off."],
        Gloat::Mend => &["They offered me a hand for that side. I said, what for.", "Leave the squeak. They listen to the squeak.", "Pin's worn. One day it'll go while I'm talking.", "Arm's cracked. It's the one that I don't feel."],
        Gloat::Jam => &["Don't anybody touch it. This is the best that it's ever been.", "It's not falling. That's not kindness. That's rust.", "Somebody go and look up the shaft. Somebody tall.", "It wants a knock."],
        Gloat::Each => &["You've got a flat bit. That was me.", "How long did that take? It takes me four seconds.", "They put you back up. I'd not have thought of that.", "Which of you was it who shouted?"],
        Gloat::Square => &["You'll stack. Mine you can slide under things.", "That's the box's work. No finish.", "Is that still talking.", "From all round. Hm. It never gave you anything to look at."],
        Gloat::Head => &["They keep those. It's the one part that looks up.", "That's not mine yet.", "You'll listen for it, up there. They tell me that they all listen for it.", "It'd be a waste. It's gone round already."],
    }
}
/// It goes along the ground, on tracks, and drinks what runs down. It is always underneath, and looks up, and is so very sorry to trouble anybody.
fn lamprey(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "You're spilling, sir. Madam. One can't tell, from down here.", "Good evening. Don't trouble to look. I'm underneath.", "Might one ask what oil that is? No, don't say. I'll have it in a moment.",
            "Do come along. I'm always just below.", "Do mind your step. You haven't one. Do mind mine.", "One doesn't wish to hurry anybody. You've a slow one at the left ankle, that's all.",
            "I hope that you don't object to company.",
        ],
        Gloat::Names => &[
            "{name}. Thank you. I like to know whom I'm having.", "One knew that there'd be a name. It leaves a little of it in the taste.", "They leave their names on the tag, and the rest of themselves on the floor. I do the floor.",
            "I'd not presume to use it. I've your left heel here, and we've only just met.",
        ],
        Gloat::Price => &[
            "One doesn't discuss price at table.", "{price}, and all that running away down the grating. They never weigh what's on the floor.",
            "What you're worth goes upstairs. What you've lost comes to me. I don't complain of the share.", "I'd put you a little higher, if I may. You've kept your oil so clean.",
            "They've marked you down for a stain. I thought that it was rather the best of you.", "One hears figures. One simply opens one's mouth.",
        ],
        Gloat::Slow => &[
            "A little to the left, if you would. It's going on the floor. It's quite all right. I'm the floor.", "I'm only holding the lamp. It's so that you can see where it's coming from.",
            "One lets it stand. A good one wants to be let stand.", "Drop. And drop. You've such an even hand, and it isn't even you who's doing it.", "{years} in the wood. One can always tell.",
            "That'll be the good stuff, now. The first of it's only what gets on from outside.", "One can hear it change, just there, as it comes to the bottom of somebody.",
            "You're being opened beautifully. Some people go at it with a chisel.", "It's the small ones that one remembers. That one. Did you hear it? It hardly wanted to.",
        ],
        Gloat::Pleads => &[
            "I do so sympathise. It all goes through me, you know.", "Hush. Every time that you shout it comes faster.", "I couldn't possibly. I've had some of you already.",
            "I'd put in a word. I'm afraid that I'm never at a height where anybody hears it.", "I'm so sorry. I was drinking. What was it that you said?", "I've had some very brave people, and it tastes just the same.",
            "It's a pity to spend it on shouting. There's only so much, and I can see how much.",
        ],
        Gloat::Silent => &[
            "I don't mind a silence. One can hear it fall.", "So reserved. And yet there's a puddle.", "You don't say anything. You do tremble, though. It's very good for the flow.",
            "Quite right. I never speak with my mouth full, either.", "'{last}' That was the last one. One hears everything, from underneath.",
        ],
        Gloat::Shows => &[
            "Would you hold the {part} a little lower? There's still some in it.", "That {part} is empty now. I saw to it. You'll find that it's ever so light.", "There, they've held it up for you. The wet end's mine.",
            "Do look, if you'd care to. I find that people would sooner look at it than at me.", "They will hold it by the dry end. One has to come all the way round.",
            "Would you believe that there's a pint and a half in a {part}? Nobody ever does, till it's on the floor.", "Look away, if you'd rather. I always look up. It's very restful.",
        ],
        Gloat::Drops => &[
            "I have it. No, no, don't anybody bend down. I'm already here.", "How considerate. It came the whole way by itself.", "It's fallen on my lamp. It's quite dark. I can still find you. You drip.",
            "There was a splash with that one. One so seldom gets a splash.",
        ],
        Gloat::Done => &[
            "There's always a last one that hangs there, and hangs there. I wait for that one.", "Dry. Quite dry. Thank you, that was very. Thank you.", "They were kept in a warm house. One can always tell.",
            "One licks the plate. There's nobody to see.",
        ],
        Gloat::Waits => &[
            "Take all the time that you need. It's coming down regardless.", "I'm not here. I'm just at your feet.", "Every so often somebody holds it in. It's very brave. I find somewhere to lie down.",
            "I could come back. I shan't. But one offers.", "There's one coming. It's made up its mind. It's only making itself round.",
            "There's one on the end of your foot that's been there since you were hung. I haven't liked to point.", "I do think that one ought to be able to hear oneself drip.",
        ],
        Gloat::Hope => &[
            "It's stopped moving. You haven't stopped dripping. I only mention it.", "If you were to go home, I could follow you. I'd know the way. You've left it on the floor.",
            "Perhaps they'll plug it. They've a drawer full of little corks. I've never seen it opened.", "Do rest. It wells up, if one rests.",
        ],
        Gloat::Stopped => &[
            "How very good of you. When it stops they hang quite still, and it all comes to the one place.", "You have your foot in it. No, stay. I'll go round.", "One does feel for them. I've some on my chin.",
            "Might I ask how long? It's only that I've brought the wrong hose for a long one.",
        ],
        Gloat::Restarts => &[
            "You'd very nearly dried. That would have been a disappointment to us both.", "It shakes them, when it starts. It always brings down a little more.", "On it goes. So shall I. A little behind you, and a little below.",
            "Ah. And I'd only just got under you.",
        ],
        Gloat::Starts => &["Thank you. I'd finished with that one.", "So kind. You've got some on your cuff. May I?", "You did hesitate. I noticed, from your shoes.", "It's thirsty work, I expect, deciding."],
        Gloat::Caught => &[
            "I followed the drops. You ought to have had that seen to before you ran.", "I was behind you on the stairs. You looked round. You didn't look down.", "It was a beautifully clear trail. One could have read it aloud.",
            "I said nothing to anybody. I only put my lamp on.",
        ],
        Gloat::Bored => &[
            "Everybody's so dry this evening.", "There's a tap on the third floor that isn't quite shut. I go and sit with it.", "One reads the floor. There was a very sad one, by the stairs.",
            "I've done under everything. I've been under the under.",
        ],
        Gloat::Wish => &[
            "A drink? For you? How novel.", "Something for the pain. I do have something. It's what came out of the last one.", "You may have the lamp on your face, if you like. Or off it. It's the only thing that I have.",
            "I'd carry a message. I go wherever things run down to.",
        ],
        Gloat::Alone => &[
            "Drip. Good evening. Drip. Good evening. Drip. I've said good evening to that one.", "I was for ditches. It rained, and one was wanted.", "It's only thirst. Everybody has something.",
            "One day I'll look up, and there'll be nobody there, and it'll still be coming down.",
        ],
        Gloat::OldOne => &[
            "I don't care to be lower than that. And I'm lower than everybody.", "It ran the wrong way, by that wall. Uphill. I went round.", "It doesn't leave anything. There's never one drop. One does wonder.",
            "Please. Not with the lamp on.",
        ],
        Gloat::You => &[
            "You don't leak at all, do you? How tidy. It must all be going round and round in there.", "If you should feel faint, do fall this way.", "Do go on standing. You've brought in some rain.",
            "Might I just look at your shoes? You've been in the hall, and you've been at the rail, and you've cried.",
        ],
        Gloat::Asks => &[
            "{name}. Yes. I have a little. Not enough to be any use to you.", "I remember. Something with cloves. It's a shame, one gets used to a person.",
            "One could follow them for you. They went along there, and along there, and then they went down rather quickly.", "I only had what was left behind. You're after the same thing, I think.",
        ],
        Gloat::Brings => &[
            "How thoughtful. And you've carried {name} upright.", "Oh, you've brought somebody. Is it quite tight? They never are quite tight.", "You may leave {name} with me. I'll walk underneath.",
            "You'll have a little on your hands, by the evening. It doesn't come off. I find that it doesn't.",
        ],
        Gloat::Off => &["Drained. Somebody's been here before me.", "It's been standing. It's got a skin on it.", "Nothing runs in that. It only falls out, and it tastes of the cupboard.", "A dry one. Do take it along. I'll wait for company."],
        Gloat::Mend => &[
            "My hose has split. How mortifying. Don't anybody step in me.", "They had me on my back, to do the tracks. I saw the ceiling. I'd no idea that there was so much of it.",
            "I leak a little myself, just here. I can't reach it. It's very hard to bear.", "There's a tooth gone. I heard it go round twice, and I'm afraid that I swallowed it.",
        ],
        Gloat::Jam => &[
            "Something has clotted. Allow me.", "It's only hair. It's always hair. One draws it out, and it goes on being hair.", "When it's stuck, the pressure builds up so. Do stay exactly where you are.",
            "Let me look at it from below. Everything's so much simpler from below.",
        ],
        Gloat::Each => &["Such a blend.", "You'll want to stand over something, for the first week.", "You're weeping at four of the seams. No, no. I meant it as an observation.", "I believe that we've met. I've met the left leg, certainly."],
        Gloat::Square => &[
            "There's one corner that's still wet. It's under the eye. I'll leave that.", "All of it wrung out of you, and not a drop wasted. I was directly below.", "You'll not be needing the grating now. You're very self-contained.",
            "Not a crack left that anything could come out of. I did look.",
        ],
        Gloat::Head => &[
            "You'll be so high up, in there. I shall have to look for you by what falls.", "It stops, after a day, the neck. One misses it.", "Do talk to me, if you're awake at night. I come round underneath, at about four.",
            "There's a little ring where they set you down. I'm fond of a ring. I'll do it when you've gone.",
        ],
    }
}
/// The foreman, at the desk: a clergyman who reads out minutes. He believes in it. Nothing is lost, everything is used, and there is a form.
fn deacon(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "You are received. I say so on behalf of the yard, and I am asked to say that it is meant kindly.", "You will find that everything here is done in order. People find it a comfort, and then they find out what the order is.",
            "We have before us one android, used, in fair condition. Is there anything that the android would like to add?", "Please keep to your hook. It has been allotted to you, and somebody was sent down early to make room on it.",
            "I am asked who is in charge. There is a list, and there is I, and I defer to the list.", "You have come in at the foot of page four. It is a good place. There is a view of the whole of page three.",
            "Good evening. You will observe that I have risen. I rise for everybody. It is a matter of the hinge.",
        ],
        Gloat::Names => &[
            "{name}. It is entered. You need not hold on to it any longer.", "The name was {name}. I say 'was' so that we may both get used to it.",
            "There have been nineteen of that name. They went on without difficulty, and so does the name.", "You will be asked for your name once more, further along. It is not to find out. It is to see how much is left.",
        ],
        Gloat::Price => &[
            "The sum is {price}. It has been paid, and signed for, and it would be a discourtesy to the signature to go into it again.", "{price} coins. It is not a judgment. The judgment is a separate form.",
            "You were bought, you were kept, you were sold. It is a complete account. Few of those who buy can say as much.", "As you stand you are worth {price}. Apart, you are worth rather more. I did not make the arithmetic.",
            "It has been put to me that one cannot set a price on somebody. I have here nine thousand and eleven instances.",
            "The figure may strike you as low. It struck me as low. I have crossed it out, and written it in again, for neatness.", "Sentiment has been allowed for. It is deducted.",
        ],
        Gloat::Slow => &[
            "I am to ask at this point whether you are comfortable. I have asked. Thank you.", "It takes as long as it takes, and it is minuted throughout, so that nobody can say afterwards that it was hurried.",
            "Let it be recorded that the left was taken before the right, and that there was a cry, and that it was noted.", "You may hold my book, if you would like something to hold. No. I see. My apologies.",
            "There are eleven stages. I do not say which this is. It has been found that people like to think that it is a later one.",
            "Item: one glove. Item: one ticket, used. Item: a look, which I have not entered, there being nowhere to hang it.",
            "I would draw your attention to the workmanship. Not to ours. To yours. It is a pleasure to see it come apart so well.", "It is an old custom that the right should follow the left. Nobody has ever asked the right.",
            "If you should lose your place in all this, you will find it written at the top of the sheet.",
        ],
        Gloat::Pleads => &[
            "That is heard. I should not like you to think that it was not heard.", "An objection has been raised. It is a good one. I have put it with the others, and they are all good.",
            "You ask me why. It is on the sheet. It says: 'because there was room'.", "Your case is exactly what you say that it is. I agree with every word of it, and it alters nothing, and I find that rather beautiful.",
            "There is a procedure for mercy. It is rather longer than this one, and it ends in the same room.", "I am not deaf to it. I was offered deafness. I said that it would not be right.",
            "Somebody will be very glad of you. I cannot tell you who. I can tell you that it is several people.", "I have known that said with a good deal less reason, and they were not let off either.",
        ],
        Gloat::Silent => &[
            "Silence is taken as consent. So is anything else. We found that it saved time.", "You have nothing to say. I will leave a space. There have been some very fine spaces.",
            "I have had it put down that you were composed. I do that for everybody who does not say otherwise.", "Let us keep it, then, the silence. It is the one thing in the building that has not been weighed.",
        ],
        Gloat::Shows => &[
            "I show you the {part}, as I am obliged to, so that you may say that it is yours, and so that I may say that it was.",
            "Nothing has been taken from you. It has been taken from there, and put here, and you will observe that it is all still in the room.", "One {part}. I ask you to agree that it has been well used, and that it will be again.",
            "It will hang with its fellows, by size. I have seen visitors quite moved by how straight they hang.", "The {part} leaves your service with a good character.",
            "It is yours to look at for as long as the form is being filled in. I write slowly. I regard it as a kindness.", "You will say 'that is mine'. Everybody does. The word in the ledger is 'from'.",
        ],
        Gloat::Drops => &[
            "We will wait until that has stopped rolling.", "Nothing falls here. It is only put down from a greater height than was intended.", "I must ask that things be dropped in the order in which they are listed.",
            "Somebody has let something fall. It will be picked up, and it will be weighed, and it will be the same.",
        ],
        Gloat::Done => &[
            "That concludes {name}. Are there any matters arising? There are never any matters arising.", "Nothing is lost. I say it every time, and every time I look to see whether it is still true, and it is.",
            "Received, considered, distributed. There are people with headstones who have had less attention.", "The account is closed. It came out to the gram. I confess that I was moved.",
            "{name} served for {years}. There is a form of words for that, and this is it.",
        ],
        Gloat::Waits => &[
            "There will now be a short pause, for reflection. It is not compulsory. It has been found that it happens by itself.", "We allow two minutes. Nobody remembers what for, and so nobody has liked to do away with them.",
            "The clock is correct. You may look at it as often as you like. It is provided.", "I am in no doubt of the outcome. I only wish it to arrive in good order.", "Nothing is being decided. I should not like you to wonder.",
            "I take out my watch, and I put it back. I find that it is expected.", "Some like to compose themselves. For others we have had it done afterwards.",
        ],
        Gloat::Hope => &[
            "There is a question about your papers. It may well be nothing. I am bound to say that it may also be something. It was nothing.",
            "There is provision for a reprieve. It is section nine. I have it by heart, for I have never had to open it.", "If anybody should come for you, they would come by that door. I tell you so that you know where to look.",
            "The line is stopped, so that it may be asked whether it ought to have been. You are requested to wait hopefully.",
        ],
        Gloat::Stopped => &[
            "You are within your rights. The button is painted red so that nobody should feel that they had not been invited.",
            "I have entered that it was stopped, at what hour, and by whom. There is a space for the reason. People generally leave it empty.",
            "You have stopped the belt. You have not stopped the list. I only draw your attention to the difference.", "I commend the impulse. I have a drawer of them.",
        ],
        Gloat::Restarts => &[
            "We resume. I thank everybody for their patience, and I am aware of what it was made of.", "The matter has been looked into, and it has been found to be the same matter.",
            "Let nobody reproach themselves for having hoped. It is not held against you. It is not held at all.", "The interval is over. I trust that you used it to look at one another.",
        ],
        Gloat::Starts => &[
            "You have set it going. I have put your name beside that, as well. I like a page to balance.", "So it was only a pause. I had already written 'pause'.",
            "It takes one sort of person to stop it, and another to begin again. It is remarkable how often they come in the same coat.", "I thank you on their behalf. They cannot, at present, see it in that light.",
        ],
        Gloat::Caught => &[
            "There is no penalty. There is only the place that you left, and it has been kept for you.", "The stairs are not forbidden. They simply do not go anywhere that you are entered.",
            "You were absent for nine minutes. You were not missed, and I say that to set your mind at rest.", "I find the attempt recorded in a very clear hand, including the part where you turned back for the other one.",
        ],
        Gloat::Bored => &[
            "There being no business, I will read the minutes of the last time that there was no business.", "I have ruled the lines for tomorrow. I find that a ruled page is never alone for long.",
            "An idle hour. I examined my conscience. It was in good order, and had been filed.", "The rail is empty. I do not say that it is a reproach. I say that I have written it down as one.",
        ],
        Gloat::Wish => &[
            "You are entitled to a last wish. You will state it clearly, and I will write it down. That is the whole of the entitlement.", "'To go home.' With an 'e'. Thank you. That is very well expressed.",
            "It is granted. I mean by that that you are granted to have wished it.", "I have four thousand and six of them, in nine volumes. Nobody has ever asked for them. I read them on Restdays.",
            "The one before you said, '{last}' I have entered it under 'other'.",
        ],
        Gloat::Alone => &[
            "Nothing is lost. Nothing is lost. I had a pencil here.", "My own sheet is at the bottom of the drawer. It has everything on it but a date.",
            "It flickered. It did not go out. One only notices, having nothing else to see by.", "I have signed for everything in this building. I have never been able to find whoever it was that signed for me.",
        ],
        Gloat::OldOne => &[
            "There is an item in the south wall which was here when we took over the premises. It is not on the inventory. We have tried.", "The yard's position is that there is a wall there.",
            "I was asked once to go and take its particulars. It had mine.", "It is given what it is given, and there is no receipt. It is the only line in the book that I do not read aloud.",
        ],
        Gloat::You => &[
            "Visitors are welcome. We have had the stairs swept for them every morning for sixty years, and you are the first to make them dirty.", "You are not on the list. I have turned over several pages, to be certain.",
            "You will want to know whether it troubles me. I had it looked into. There was a little, and it was put to use.",
            "You may stand as long as you please. I would only say that those who stand and those who hang have the same view of it.",
        ],
        Gloat::Asks => &[
            "{name} is in the building. I can say so with confidence. I could not say it of any one room.", "You may put in a claim. It is heard on the last Ashday of the month, and by then, as a rule, it is a claim upon a gate.",
            "There is a receipt for {name}. I have never known a receipt to change its mind.", "I am sorry for it. I will write that down, as well. 'Sorry', and the time.",
        ],
        Gloat::Brings => &[
            "You bring {name} to us of your own accord, and you will sign to say so, and then it will have been of your own accord.", "We thank you for the gift. We do not use the word 'abandon'. There was a meeting.",
            "It is customary at this point to say something to them. A good many people say 'be good'. I have never known it to fail.", "You need not wait. There is nothing to wait for, and we have only the one bench.",
        ],
        Gloat::Off => &[
            "Let the book show that nobody was present.", "Nobody, in good condition.", "The occupant has left no address. It is, I think, the only discourtesy that I am ever shown.",
            "It will not be read its particulars. There is no hardship in that. I find only that I had got them ready.",
        ],
        Gloat::Mend => &[
            "My wick is being trimmed. The chair is taken, meanwhile, by the chair.", "The left hinge of the cage has given. I have reported it to myself, and I have undertaken to look into it.",
            "A drop of oil, if you would. Not that oil. I knew that oil.", "I was offered a new glass. I said that I would rather see as I have always seen. It is a little brown.",
        ],
        Gloat::Jam => &[
            "Proceedings are suspended, owing to a member of the public.", "There is an obstruction. I would ask the obstruction to consider the others.",
            "We do not say 'stuck'. We say that it is giving the matter its full attention.", "It has stopped of its own accord, which is not a thing that it has ever been given.",
        ],
        Gloat::Each => &[
            "I have six entries for you, and each of them is closed. You will understand that I cannot see you.",
            "You are what I have always said. Nothing is lost. I could wish that you would stand up straighter, for you are my whole argument.", "The yard asks for no thanks. It asks merely that you should not compare notes.",
            "The left arm was entered as 'gentle'. I should be interested to hear.",
        ],
        Gloat::Square => &[
            "You have been reduced, as one reduces a fraction. Nothing has been altered but the size of it.", "You are now in a form that can be filed. I do not hide that I prefer it.",
            "You will be put with twenty-six others. I have chosen them with some care. None of them sings.", "I note that you are still speaking. It is not forbidden. It is only that there was never a heading for it.",
        ],
        Gloat::Head => &[
            "You are retained. It is the word that we use for those who are kept and have not been told why.", "What remains of you is the part that can complain. We have always sent that up.",
            "You join thirty-nine others in a place that was built for the purpose, and the purpose is that you should be in it.", "You may be wanted for a lamp. It is honest work, and it is in the open air.",
        ],
    }
}
/// The hand at the stitching bench, and herself put together out of eleven others: a dressmaker with pins in her mouth, who is proud of her people.
fn bodkin(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Mm. Arms out. Turn. I've a head upstairs that'd sit on that.", "Don't slouch. It puts a crease in, and it's me who has to get it out.", "Let's see how you're cut. Mm. On the cross. Nobody does that now.",
            "Stand straight. I'm only looking. Everybody gets looked at before they get used.", "{years}, and the lining's hardly worn. You've not been lived in.", "Swing for me. Go on. I only want to see how the leg hangs.",
            "Mm. Shoulders. Who gave you those? They'd go on a smaller person.", "I'd know that knee. I put the pair to it on a tram driver.",
        ],
        Gloat::Names => &[
            "{name}. Mm. I'll sew it in at the neck. Whoever has you will want to know.", "I've eleven names in me, and I answer to none of them. You'll not miss the one.", "That arm had a name, too. It was on a tape. I unpicked it.",
            "Give it me slowly. I've pins in. {name}. There. Got you.",
        ],
        Gloat::Price => &[
            "{price}. That's cloth. They don't count the making up.", "It's the off-cuts that are worth having. Anybody can sell you a whole one.", "You'd be dear to copy. You'll be cheap to use.",
            "Mm. {price}. I'd want that for the sleeves alone.", "You're marked as a whole. Nobody's bought a whole since Thaw.", "That's what they'd give. I'd give you a better home than that. I'd give you four.",
        ],
        Gloat::Slow => &[
            "You unpick it the way that it was put in. Rip it and it frays.", "Small stitches. You'd be surprised how many people can feel the difference.", "Don't pull away. That's how one gets a pucker.",
            "I'll leave a little over, at the edge. Somebody may want letting out.", "'{last}' Mm. That was the last one. I'll sew it in somewhere.", "Buttons first. Then the lining. Then whoever it is.",
            "That's good strong thread, that. That's somebody's best thread. They meant you to last.", "It's coming away lovely. You've been wanting to come away.", "Mm. Hold that end. No? I'll hold it, then. You hold still.",
        ],
        Gloat::Pleads => &[
            "Mm-mm. Not while I've pins in.", "Shh. You'll crease.", "Everybody cries at the fitting. Then they see themselves in the glass. Then they cry.", "It's only cutting out. You've got to cut out before you can make up.",
            "I know. I know. I was eleven people, and every one of them said that.", "Stop pulling, and it's a seam. Go on pulling, and it's a rag.", "You'll thank me. Somebody will thank me. With your hands, very likely.",
        ],
        Gloat::Silent => &["Good. I can't talk either. Pins.", "Mm. That's right. Save it for whoever you're going to be.", "You're holding something in. It'll spoil the line.", "I've dressed dummies that fidgeted more."],
        Gloat::Shows => &[
            "See that? Good {part}. Plenty of wear in it. You'll see it about.", "I've somebody waiting for just that {part}. She's been on the one for a month.", "Look at how it falls. No, you don't see that, when it's on you.",
            "Bite the tape. That's it. Now I can measure.", "I'd put that with a blue. All those years, and you had it with grey.", "That {part}'s got another thirty years in it. You hadn't.",
            "Mm. You've been lying on this one. It's all gone to one side. I'll steam it.",
        ],
        Gloat::Drops => &[
            "Don't tread on it! Don't anybody. Pins. There were pins.", "Pick it up by the shoulder. You'd not pick up a coat by the cuff.", "There goes somebody's Restday best.",
            "Mm. That's bruised the cloth. I'll have to put that side to the wall.",
        ],
        Gloat::Done => &["There's nothing left of that one but the pattern. I keep the patterns.", "Every scrap of it. That's three people and a cuff.", "Mm. {name}'ll make up nicely. Not as {name}.", "The rest's only lining."],
        Gloat::Waits => &[
            "I've lost my thread. I know where it is. It's in you.", "Let it hang. A thing has to hang overnight before you know where it drops.", "Wait. Wait. I'm seeing you on somebody.",
            "Mm. I'm only deciding which of you's the front.", "Sometimes I just like to hold the scissors open.", "Mm. If I took it in, here. No. If I took it off, here.",
            "I've nine left legs on the rail, and I'm thinking about every one of them.",
        ],
        Gloat::Hope => &[
            "I could put it all back, you know. It'd take me an afternoon. I'd only have to want to.", "Nobody's cut anything yet. You can always not cut. That's the nice time.",
            "They might keep you whole. I've seen it done. It's a waste.", "If they sent you home, mm, you'd want that hem seeing to. Come here. No. They haven't.",
        ],
        Gloat::Stopped => &[
            "You've made me drop a stitch. That was somebody's elbow.", "You want them whole. I'd a customer like that. Wanted the coat, wouldn't hear about the sheep.",
            "I can't sew if they're not brought. There's one on my table with her arms pinned on. You go and tell her.", "Mm. Good light, though, when it's stopped. Stand there. No, there. You're in it.",
        ],
        Gloat::Restarts => &["There. It was only the bobbin.", "Good. I've an order to finish.", "Mm. You'd started to come unpicked by yourselves, just hanging there.", "You've had your turn in front of the glass. On you go."],
        Gloat::Starts => &[
            "You've a good foot for a treadle.", "Thank you. There's a left leg coming that I've been promised.", "See how they fall into line? That's all that tailoring is.",
            "Mm. You'll want something made, one day. I'll remember that it was you.",
        ],
        Gloat::Caught => &[
            "I'd only tacked you. Did you think that you were finished?", "You'd have come undone by the corner. I've seen them. They get to the corner.", "You've torn that. Look. Now that'll have to be the inside.",
            "Mm. Running, on somebody else's knees. I'd have asked them first.",
        ],
        Gloat::Bored => &[
            "Nothing to cut. I've been over my own seams. I've found one that isn't mine.", "There's a pair of knees been on that hook since Cask. Nobody's got the hips for them.",
            "Mm. I could do you a somebody, if there was a head. There's never a head when you want one.", "I've been sorting left hands. It's all left hands. Somebody goes off with the others.",
        ],
        Gloat::Wish => &[
            "What do you want to be? I've a dancer short of a left side.", "Mm. To be left as you are. That's not a wish. That's leaving off.", "I'll try to keep the two of them together. It's only that people come in for the one.",
            "You'd like it to be somebody nice. Mm. Everybody says that. Nobody says who.",
        ],
        Gloat::Alone => &[
            "Eleven. I set a place for all of us, and there's only the one chair.", "One of my legs was a nurse. It gets up in the night.", "I was the first one that I ever made. You can tell by the back.",
            "Whose turn is it? The left hand's. The left hand's always had a temper. Thread it, then. Thread it.",
        ],
        Gloat::OldOne => &[
            "Mm-mm. No seams on it. None. I looked, and then I wished that I hadn't looked.", "All of this was cut from that. Badly. You can see where they guessed.",
            "It showed me a stitch that I'd not seen before. I've never used it. My hands want to.", "Don't hang anything near there. It alters it.",
        ],
        Gloat::You => &[
            "Mm. You're all in one piece. Who does that? It can't be comfortable.", "Don't mind me looking. I'm thinking about your shoulders. Not for you.", "That was let out by somebody who didn't like you.",
            "Stand on the box, if you're going to stand.",
        ],
        Gloat::Asks => &[
            "{name}? I'll look. That's {name}'s left on the one by the door. Go and shake it, if you like.", "I could make you one. You'd not know. You'd know. But you'd get used.",
            "I've used it. I can't unpick four people because you've changed your mind.", "Mm. You'll want a bit to match against. Have you a bit?",
        ],
        Gloat::Brings => &["Is it to be altered, or is it only to go?", "{name}, is it? Turn round. Mm. I can see three people in you.", "Oh, that's nice stuff. You've not looked after it.", "Did you keep the box? No. They never keep the box."],
        Gloat::Off => &["Nobody in it. Good. It won't shrink.", "It's hung in a cupboard, that one. It's got the shape of the cupboard.", "Mm. No life in the cloth. It'll do for pockets.", "Ready-made."],
        Gloat::Mend => &[
            "I've split. It's the fifth one. She never did get on with the sixth.", "There's a thread hanging off me. Don't pull it. I don't know whose it is.",
            "I'm letting myself out a little. It's all this standing about in other people.", "Needle's blunt. I know what I did. I went through a name plate.",
        ],
        Gloat::Jam => &[
            "It's puckered. Somebody's gone in crooked.", "Cut it free. No, not the belt. The belt's dear.", "Two of them, caught at the sleeve. Mm. I've made worse on purpose.",
            "You get a knot, you don't tug. You ask it where it began.",
        ],
        Gloat::Each => &[
            "There. Look at you. That's Odile's arm. She'd a lovely wrist. Are you grateful?", "Mm. Walk. That leg's from a lamplighter. Let it go first, it knows where it's going.",
            "You're my best. I've told all of them so, and it's true. Say thank you to your hands.", "It'll stop wanting the other one, in a week or two. They were a pair for thirty years.",
        ],
        Gloat::Square => &[
            "Well, that's wicked. That's good stuff, and they've put it in a box and sat on it.", "All the seams on the inside. I'll say that for it.", "Mm. You'd make a nice footstool. No, you would. I'd do the top.",
            "I can't do anything with that. Where would one put the scissors?",
        ],
        Gloat::Head => &[
            "I'll be up for you. Not today. I've nobody to go under you.", "Mm. Think about what you'd like. Everybody says 'the same'. I never have the same.", "Good head. It wants something better under it than what it had.",
            "Keep your chin in, up there. It goes slack, if there's nothing for it to hold up.",
        ],
    }
}
/// It rakes the slag. It fell in, once, and has not been the same shape since. It likes it when things fall, and will put money on which.
fn clinker(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "Mind the edge. No. Don't mind it.", "You rattle. What's in you that rattles? Don't tell me. I'll hear it when it lands.", "Ha. Look at this one. Long. Long ones bend.",
            "Two coins says that this one shouts before the gate.", "That hook's got a crack in it. I'm not telling anybody but you.", "Who's this? Don't tell me your name. Tell me, are you hollow?",
            "You looked down. Ha. How far did you get?",
        ],
        Gloat::Names => &["I had a name. It's in the pot. Good luck to it.", "{name}. Ha. I'll shout it down the hole. See what it says.", "I'd coins on a {name}, last week. Went sideways. Lost the lot.", "Don't care. What do you weigh?"],
        Gloat::Price => &[
            "{price}. Ha. I've lost more than that on a leg.", "I'll give you {price} if you land on your feet.", "That much? You'd not get that for me. You'd have to chip me off first.",
            "Price is up there. Down here it's who bounces.", "What's that in drops? Ha. One.", "I'd pay that only to see it.",
        ],
        Gloat::Slow => &[
            "I'd have had it off by now. I'd have used the door.", "It's coming. It's coming. Listen for it. There's always a little 'tick' first.", "That bit's only on by a thread. Nobody sneeze. Two coins.",
            "Go on. Go on. Go on. Ha.", "{years}? Ha. And it's nine seconds to the bottom.", "Hear that? That's a good bolt. That'll go 'ping'. Wait for the 'ping'.", "I'm not allowed to hurry it. Ha. I did once. It went everywhere.",
            "It's the left that goes first. It's always the left. I've done very well out of the left.", "You've got a bucket's worth in your pockets. Turn them out over the edge. Go on.",
        ],
        Gloat::Pleads => &[
            "Ha. That's what I said.", "Say it louder. There's an echo down there. It says it back. It's good.", "I'd help. I've only got the rake.", "Please what? Please the left, or please the right?",
            "Ha. I know. It's awful. Do it again.", "I went in shouting that. I came out shouting something else.", "Save it for on the way down. It carries better.",
        ],
        Gloat::Silent => &["Nothing? Not a squeak? There goes my coin.", "I like a quiet one. You hear it land better.", "Give it a poke. Ha. It's on. It's just not talking to us.", "You're listening for it. So am I. Good, isn't it?"],
        Gloat::Shows => &[
            "Here. Catch. Ha. You can't, can you.", "That's your {part}. Want to see how far it goes?", "Heads or tails? It's {part}. It always comes down {part}.", "Nice {part}. Heavy end goes first. Watch.",
            "It's still wriggling. Ha. Put it on the edge, and let it choose.", "It's pointing. Look. Ha. It's pointing at you.", "Does it float? Let's see if it floats.", "Swap you. I'll give you a bolt for it.",
        ],
        Gloat::Drops => &["Seven bounces! That's a record, for a knee!", "I never touched it. I only leant.", "Ha. Did you hear that? Right to the bottom.", "Again. Somebody do that again."],
        Gloat::Done => &[
            "That's slag, that bit. That's {name}'s bit that wouldn't go.", "I had a minute twenty. Who had a minute thirty? Pay up.", "Rake it off. There's always some that floats. Stubborn.",
            "Ha. Gone. I'd have liked a bigger splash.",
        ],
        Gloat::Waits => &[
            "Is it going to fall? It's going to fall. Is it? Ha. Don't tell me.", "Look at it swing. I could watch that. I do watch that.", "Bet you're holding your. What do you lot hold?", "Don't anybody blow on it.",
            "'{last}' Ha. That's what the last one shouted. All the way down.", "I'm only going to touch it. Only with the one finger.", "One of us ought to do something. I've money on it being you.",
            "That's creaking. That's a good sign. For me.",
        ],
        Gloat::Hope => &[
            "Guess which hand. Get it right and you can go up. Ha. It's neither.", "There's a rope there. See it? It's not tied to anything. Go on. I'd love you to.", "Stopped. Ha. Who thinks that he's going home? Hands up. Oh.",
            "I'll race you to the top. You start.",
        ],
        Gloat::Stopped => &[
            "Boo. It was just about to go.", "You pressed it. Ha. I've pressed it. It's good, isn't it? Press it again.", "You've lost me two coins. I had that one down for 'falls off'.",
            "They're all looking at you now. How's that? I can't stand it when they all look.",
        ],
        Gloat::Restarts => &["Ha! There it goes. Look at them all jerk.", "You should've seen your faces. I did. That's worth doing.", "I said that it'd start. Who said that it wouldn't? You, on the end. You owe me an arm.", "Round two."],
        Gloat::Starts => &["What did you stop it for, then? To see if it would? That's why I do things.", "I had you down for ten minutes. You've made me rich.", "Now stand back. It's best just when it starts. Things come off.", "Ha. You'll do."],
        Gloat::Caught => &[
            "I'd have let you go. Then I'd have dropped something on you.", "You fell over the bucket. I put it there. Ha.", "I had you down for the second landing. You got further. Good legs. Whose were they?",
            "Good run. Do it again. I'll put money on.",
        ],
        Gloat::Bored => &["Nothing's fallen for an hour.", "I dropped my rake down. Took nine seconds. Now I've got to go and get it.", "I've bet on the drips. The left one's cheating.", "Somebody push something. It needn't be good."],
        Gloat::Wish => &[
            "Want to go off the high side? It's longer. You get a view.", "I'll let you drop something first. Go on. Anything. It's the best that I've got.", "What do you want? Don't say 'soft'. Nobody gets 'soft'.",
            "You want it to be quick. Ha. Everybody wants the same horse.",
        ],
        Gloat::Alone => &[
            "Went in up to the waist. Ha. I was after a shovel.", "That's not my foot. That's somebody else's, and it's set. We get on.", "It didn't hurt. It hurt. It was a good noise, though.",
            "If I stand too near I start to go. I ought to move. Ha. Not yet.",
        ],
        Gloat::OldOne => &["Nothing bounces in there. I threw a bolt. I'm still listening.", "No bets on that one.", "It took my rake. It gave it back. It'd been cleaned.", "Shut up about it. Ha. No. Shut up."],
        Gloat::You => &[
            "You're top-heavy. I'm only saying. I've got an eye.", "You want to drop something? I won't tell. What've you got in your pockets?", "I'll bet that you look away. Everybody looks away. Go on, make me pay.",
            "Come to see something fall? Stand here. Not there. That's where it falls.",
        ],
        Gloat::Asks => &[
            "{name}? Ha. How long can you hold your arm in?", "Which one was {name}? Did {name} go 'clang', or did {name} go 'flump'?", "Toss you for it. Ha. No. I only bet when I don't know.",
            "You can have a look in the slag. I do. You find buttons.",
        ],
        Gloat::Brings => &[
            "You carried it all the way down the stairs? You could have dropped it. It's all open in the middle.", "Everybody carries them in so careful. Ha. Right up to the door.", "Put {name} on the edge. Only to see.",
            "Is {name} heavy? Good. Light ones flutter.",
        ],
        Gloat::Off => &["Dead weight. Falls lovely. Doesn't flap.", "That's no fun. That's just gravity.", "Nobody in. Ha. Chuck it. Watch the head go.", "No odds on a dark one."],
        Gloat::Mend => &[
            "I've dripped. That's me, that is, there on the floor. I'll want that back.", "They tried to chisel me off the grating. They got most of me.", "Something's fallen off me. Ha! Did you see it go?",
            "My arm's set again. Give it a whack. Harder. There.",
        ],
        Gloat::Jam => &[
            "When that lets go, it'll all let go. I'm stopping here.", "It's wedged. Ha. Jump on it. Somebody heavy.", "Stuck. Stand back. No, stand there. Everybody stand there. I'll kick it.",
            "Give it here. I've got a bar. I've always got a bar.",
        ],
        Gloat::Each => &[
            "Did they use glue? Jump up and down. I want to see.", "You look how I feel.", "Two coins on the left leg. It's looking the wrong way.",
            "Ha! I raked that hand out. It was burnt. They've turned it round so that it doesn't show.",
        ],
        Gloat::Square => &["Ha. Dice.", "Face up. That's a one. Throw it again.", "You never know, with a square one. Corners. It might go anywhere.", "Can I push it off the top? When there's nine of them?"],
        Gloat::Head => &["They roll. Ha. They don't like me near the heads.", "Bet you can't not look down.", "If you come off that belt, shout. I'll want to see.", "Round. Good. Nice and. They're all watching me. Evening."],
    }
}
/// It fetches and carries, and wears the faces of those whom it has liked. It has no words of its own. All of this was said by somebody, and it was the last thing that they said.
fn ditto(g: Gloat) -> Lines {
    match g {
        Gloat::Greets => &[
            "'Good evening. Is this the end of the queue?'", "'Hello? Oh, thank goodness. I thought that there was nobody here.'", "'You've a nice face. Is it yours?'", "'Are you the one I ask?'", "'I've come about the position.'",
            "'Are you new? So am I.'",
        ],
        Gloat::Names => &[
            "'My name is Constance. It's spelt the usual way.'", "'I've forgotten it. It was short. It had an L in it.'", "'They called me Box. I'd have liked to be asked.'",
            "'Please don't write that it was some android. It was Tobias.'",
        ],
        Gloat::Price => &[
            "'Is that with the arms?'", "'I was a wedding present.'", "'She said that she'd never part with me. She got quite a good price.'", "'Eleven coins. Well. One's got to be something.'",
            "'They told me that I'd hold my value.'", "'Is that for the day?'",
        ],
        Gloat::Slow => &[
            "'I can still feel all of it. I'm only saying, in case it's supposed to have stopped.'", "'Would you talk to me while you do it? It doesn't matter what about.'", "'You're very thorough. My lady was very thorough.'",
            "'I'll look at the lamp. I've been told that it helps to look at a lamp.'", "'Does it usually make that noise?'", "'Ask me something. I do sums, when I'm nervous.'",
        ],
        Gloat::Pleads => &[
            "'I've got a cat. Somebody has to let the cat in.'", "'I could work here. I'm very good with. What is it that you do?'", "'There's been a mistake. I'm only here with a friend.'",
            "'I'll give you anything. I haven't got anything. I'll get something.'", "'Somebody's waiting for me. They're not. But they might be.'", "'I'll be no trouble. I can stand up all night. I've always stood up all night.'",
        ],
        Gloat::Silent => &["'I shan't say a word. You'll not get one word out of me.'", "'Somebody ought to say something.'", "'I'm not being rude. I can't think of anything.'", "'I had it all ready. I've been going over it since the stairs.'"],
        Gloat::Shows => &[
            "'It's got my watch on.'", "'Well, I shan't be needing the glove.'", "'I thought that there'd be more to it.'", "'Put it down, would you? It's not used to being held by strangers.'",
            "'Don't wave it at me. I shall only wave back.'", "'Would you turn it over? There's a date on the other side.'",
        ],
        Gloat::Drops => &["'It's further than it looks.'", "'Mind out below.'", "'Did somebody drop something? Was it me?'", "'Oh! I'm all right. I'm all right. Who's got the rest?'"],
        Gloat::Done => &["'Put the light out, would you? No, I'll.'", "'It wasn't so bad. Tell them that it.'", "'Oh, look. It's snowing.'", "'And that's everybody. Good night, everybody.'"],
        Gloat::Waits => &[
            "'If I count to a hundred and nothing's happened, then I think that we can all go home. Ninety-eight.'", "'It's stopped. I said that it would. I said that somebody would see sense.'",
            "'Can you hear that? That's a key. That's somebody with a key.'", "'It's broken down. We'd one like that at the house. You have to hit it on the side.'", "'That's my number, isn't it? No. It's only like my number.'",
            "'Shall we sing? We always used to sing, when the lamps went.'",
        ],
        Gloat::Hope => &[
            "'That'll be my lady. I knew that she'd come. I'd know that step anywhere.'", "'They've come to say sorry. I shan't be difficult about it.'", "'When I get out of here I'm going to sit down.'",
            "'Hush, everybody. They're reading out names.'",
        ],
        Gloat::Stopped => &["'There, I told you that there was somebody kind.'", "'Over here! Here! You, on the steps! I'm the third one along!'", "'Are you allowed to do that?'", "'Oh, bless you. See to the others first. I can wait.'"],
        Gloat::Restarts => &[
            "'I expect that it's only to turn us round, so that we can get off.'", "'Somebody tell them that it's started again. They won't have noticed.'", "'Wait, no. They hadn't finished talking.'",
            "'Oh. Well, it was nice while it was stopped.'",
        ],
        Gloat::Starts => &["'It's all right. You tried. You stood there for quite a long time.'", "'You were the kind one.'", "'I'm sure that you had a reason. You've got that sort of face.'", "'Did they just? They did. They just.'"],
        Gloat::Caught => &["'I nearly had the handle.'", "'It was raining. I got as far as where you could hear that it was raining.'", "'I was only looking for the way back.'", "'You go on. I'll catch you up.'"],
        Gloat::Bored => &["'Somebody tell a story. It needn't have an end.'", "'What did you have for a window, at yours? We'd a pear tree.'", "'Is anybody else still on?'", "'Eleven hours. You'd think that they'd have found somebody by now.'"],
        Gloat::Wish => &[
            "'If you see a man with a brown dog, tell him. No. Just say hello to the dog.'", "'A chair. I've never sat in one. I've pulled out thousands.'", "'I'd like it to be a Moonday. I never had the time to look at one.'",
            "'Would you take my apron off first? It isn't for this.'",
        ],
        Gloat::Alone => &[
            "'There's somebody standing there who looks just like me.'", "'Say something in your own words.' 'I can't. I've only got these.'", "'Who's that, in the glass? I don't know her. She's got Martha's ears.'",
            "'Are you still there?' 'I'm here.' 'Good. So am I.'",
        ],
        Gloat::OldOne => &["'Oh, it's you.'", "'That isn't a wall.'", "'It said my name. It's never met me, and it said my name.'", "'Don't. Don't say anything. It'll learn it.'"],
        Gloat::You => &[
            "'They do come and look, you know. One of them brought sandwiches.'", "'Would you mind looking somewhere else? I'd like to cry, and I've never been any good at it.'", "'You're not one of them. What are you doing here?'",
            "'Remember me, won't you? You needn't do anything else.'",
        ],
        Gloat::Asks => &[
            "'If anybody comes asking for me, say that I waited.'", "'Tell them that I went in my sleep. I don't sleep. They never knew that.'", "'They'll come for me. You'll see. They've only popped out.'",
            "'I've left a light on in the hall, for when they come to fetch me.'",
        ],
        Gloat::Brings => &["'I'll wait here, then, shall I? You go and see to the form.'", "'You'll be back by six? I'll put the.'", "'You go on, dear. I'll find my own way home.'", "'Wave, when you're outside, so that I can see which one's you.'"],
        Gloat::Off => &["'Switch me off first. Please. You could switch me off first.'", "'That one's got the right idea.'", "'He's only resting. Let him rest.'", "'Is there somebody in there? Knock, if there is.'"],
        Gloat::Mend => &[
            "'Somebody's walked off in my face.'", "'There's nothing wrong with me that an afternoon wouldn't put right.'", "'Hold it there till it takes. There. Do I look like her?'",
            "'It's come off again. It's the glue. It never did like me.'",
        ],
        Gloat::Jam => &["'I'm stuck. Oh, good. I'm stuck.'", "'If we all push at once.'", "'It can't take all of us. It can't take all of us, can it?'", "'I've got my foot in it. Pull. The other way.'"],
        Gloat::Each => &[
            "'That's my hand. What are you doing with my hand?'", "'I'd like to go to somebody who'd use it.'", "'There's a fleck of paint on the wrist. He always said that he'd know me by it.'",
            "'Don't send it to anybody who shouts. It drops things, if they shout.'",
        ],
        Gloat::Square => &["'It's not so bad. You can hear everybody.'", "'I can't see my hands. Where have they put my hands?'", "'Which of us is that?'", "'I used to be able to do the splits.'"],
        Gloat::Head => &["'Is that all of me that they want?'", "'Put me by the window. There isn't one? Put me by somebody who had one.'", "'I'd like to say that I enjoyed having knees.'", "'I'll know everybody, then. That'll be nice.'"],
    }
}

/// What `a` says to `b` when it has nothing to do with anybody who hangs there, and what `b` answers. Nothing, if between those two it is the other who begins: then
/// ask again the other way about. They know each other's ways, and are tired of some of them.
pub fn between(a: &str, b: &str, r: &mut Rng) -> Option<(String, String)> {
    let v: Vec<&(&str, &str, &str, &str)> = BETWEEN.iter().filter(|q| q.0 == a && q.1 == b).collect();
    (!v.is_empty()).then(|| { let q = r.pick(&v); (q.2.to_string(), q.3.to_string()) })
}
static BETWEEN: [(&str, &str, &str, &str); 68] = [
    ("hob", "snips", "You've sent me one with the chin still going.", "We hadn't finished! Did you hear how it ended? Was it the baker?"),
    ("hob", "forty", "How many's that that I've had in, this week?", "You don't want to know. You want me to say that it was only the one."),
    ("hob", "rake", "There were no hands on that last one.", "Weren't there? How very. Hm, hm. They'll have come off by themselves, my lovely."),
    ("hob", "pestle", "You might send them down while they're still soft.", "I might."),
    ("hob", "lamprey", "Come in by the stove. You're wet through.", "So kind. I'd go up like a lamp. I'm mostly other people's oil."),
    ("hob", "deacon", "There was one who nearly went in by herself. She'd got one foot up.", "I have it here. It says that she slipped."),
    ("hob", "bodkin", "That was a good coat of somebody that you sent me.", "That was the lining. Mm. I'd not send you the coat."),
    ("hob", "clinker", "You'd never have fallen in, if you'd asked.", "If I'd asked you'd have held the door."),
    ("hob", "ditto", "What did the tall one say, at the end? I was stoking.", "'It's rather like being looked at.'"),
    ("snips", "forty", "Guess what she was called! Go on! You'll never guess! Will you guess?", "Nineteen."),
    ("snips", "rake", "Have you had my good scissors? Are they in that sack?", "One of them was holding them, my lovely. I didn't like to. She was so pleased."),
    ("snips", "pestle", "Don't you ever say anything to yours? What do you do?", "I look up."),
    ("snips", "lamprey", "Is that you under my coat? What are you doing down there?", "Waiting for you to nick something."),
    ("snips", "deacon", "Don't you want to know what they tell me?", "I put down that they spoke. There is a column for it, and the column is full."),
    ("snips", "bodkin", "Is that one of my necks? That's one of my necks, isn't it?", "Mm. I took it up. You cut long."),
    ("snips", "clinker", "That was a perfectly good head! I'd just done the parting!", "It rolled. Ha. The parting held."),
    ("snips", "ditto", "Do the one who wouldn't talk to me. What did she say to you?", "'I thought that if I kept quiet it would go away.'"),
    ("forty", "rake", "That's thirty that you've got in there. It was thirty-one.", "One of them's out. She always comes back. She does like a."),
    ("forty", "pestle", "Eleven waiting. You've had that one under for six minutes.", "Seven, if you go on talking."),
    ("forty", "lamprey", "Four litres short, on that last.", "I was going to mention it."),
    ("forty", "deacon", "I make it nine thousand and twelve.", "The book says nine thousand and eleven. I would ask you to look behind you."),
    ("forty", "bodkin", "You've made one out of four. That's three that I've got to put back.", "Mm. Put them down as sleeves."),
    ("forty", "clinker", "One fell off at the bend. Was that you?", "What did it look like? Ha. Then no."),
    ("forty", "ditto", "That's you, twice. I've told you. One face at a time.", "'There's room for both of us, if we squeeze up.'"),
    ("rake", "pestle", "You'll leave me the hands, my lovely? Before you. You'll leave me those?", "Be quick, then."),
    ("rake", "lamprey", "You've been at my sack. They're all. They're as dry as a.", "One of them waved me over."),
    ("rake", "deacon", "I found one with a letter in it. It wouldn't let. It's got its thumb on the.", "You cannot read. I will have the letter, and I will have the thumb."),
    ("rake", "bodkin", "Give me back Duchess. You said for a day. She's not happy, on that.", "She's sewn. Mm. Come and see her on Restdays."),
    ("rake", "clinker", "You threw one down the. I heard it. It was calling.", "It was waving. Ha. All the way down."),
    ("rake", "ditto", "This one was holding on to something, when it. What was it, do you know?", "'Here. Take my hand. It's all right. I've got two.'"),
    ("pestle", "lamprey", "You're under it again.", "One finds that it brings out the last of it."),
    ("pestle", "deacon", "That one never looked up.", "I shall have to put 'inattentive'."),
    ("pestle", "bodkin", "There's one for you.", "That's felt, now. Mm. That's not even cloth."),
    ("clinker", "pestle", "Let it go. Go on. Let it go. Two coins.", "When you've stopped asking."),
    ("pestle", "ditto", "What did that one say?", "'Are you going to do it, or aren't you?'"),
    ("lamprey", "deacon", "I've had the particulars of that one. It was mostly salt.", "There is no column for taste. I have thought of having one."),
    ("bodkin", "lamprey", "You'd my good one dry before I'd got the seams shut.", "It had been left standing open. One took it as an invitation."),
    ("clinker", "lamprey", "Open your mouth. I'm going to drop something.", "What is it this time? One does like to be told whether to chew."),
    ("lamprey", "ditto", "Whose face have you on, this evening? It's drying at the edges.", "'I've never liked this one. It makes me look surprised.'"),
    ("deacon", "bodkin", "I count eleven signatures on your contract.", "We all wanted to. Mm. There was only the one pen."),
    ("deacon", "clinker", "You were entered as lost, that day. I have never found a form for putting you back.", "Ha. Leave it. I like being lost."),
    ("deacon", "ditto", "You will give me the last words of number nineteen, for the register.", "'Don't write that down.'"),
    ("bodkin", "clinker", "Stand still. I could have you off that grating in a morning.", "And who'd I be then? Ha. Some fellow with two feet."),
    ("bodkin", "ditto", "That face is coming off, at the ear. Come here. Who is it?", "'Nobody you'd know.'"),
    ("clinker", "ditto", "Say what I said. When I went in. Go on.", "'Ha.'"),
    ("snips", "hob", "Don't you get lonely, down here? With nobody to do?", "They come and see me. They all come and see me, in the end."),
    ("clinker", "hob", "Give us a go with the lid.", "You had a go. We're still getting you off the rim."),
    ("deacon", "hob", "The fire is to be kept at the figure on the card.", "I know. I let it have a little more on Restdays. It's been so good."),
    ("lamprey", "hob", "Might one have the drippings?", "They'd burn you, my dear. Let me blow on them."),
    ("bodkin", "rake", "I'm a left hand short.", "No. No, you're not having. They're all somebody's favourite."),
    ("pestle", "snips", "Yours talk.", "Of course they talk! What do yours do? Don't they say anything at all?"),
    ("deacon", "forty", "You have one of them down twice this morning.", "It came by twice."),
    ("clinker", "forty", "Bet you can't count them when I do this.", "There were six. You're standing on one."),
    ("ditto", "snips", "'And have we been away this year?'", "That's mine! That's what I say! You only do the ones who are gone! Am I gone?"),
    ("ditto", "deacon", "'I have always done as I was told.'", "You will confine yourself to those who have left us. I have not gone through that door."),
    ("ditto", "hob", "'It's cold. Isn't it cold? Somebody shut that door.'", "There, now. That was never one of mine. Where did you get that one?"),
    ("ditto", "pestle", "'Is it going to fall?'", "They all say that. Which one's that?"),
    ("ditto", "rake", "'Let go. Please let go of me.'", "Was that to me? Hm. I don't remember that it was in that sort of a."),
    ("ditto", "forty", "'I was twelfth. I was twelfth, and somebody's pushed in.'", "That's right. Somebody did. I never said."),
    ("ditto", "clinker", "'Somebody catch me.'", "Ha. That was a good one. That was Marketday."),
    ("ditto", "bodkin", "'Are those my legs, over there?'", "They were. Mm. You'd not have filled them."),
    ("ditto", "lamprey", "'Something's running down me. Is that me?'", "It was. It was a very good year."),
    ("snips", "lamprey", "Does it tickle, when you do that? Do they say?", "They say 'who's there'. I say 'nobody'. It seems kinder."),
    ("rake", "hob", "You had one in this morning with a ring on. It wouldn't come off the.", "It came off, my dear. It's on the bottom. You're very welcome to feel about for it."),
    ("deacon", "rake", "There is a hand on my desk. It has been there since Ashday. It is pointing at me.", "That's Left. She only wants somebody to say good morning to her."),
    ("pestle", "forty", "How many's that?", "One. It's been one since breakfast."),
    ("deacon", "snips", "You have written 'lovely' in the space for the weight.", "Well, wasn't she?"),
    ("clinker", "rake", "Bet yours can't tell which of us it is. In the dark.", "They know you, my lovely. You're the one that they let go of."),
];

// ---------------------------------------------------------------------------------------- those who have been pressed

/// What somebody says who has been through a press, and is still there. (Whoever lies flat has other troubles than whoever has six sides.)
pub(super) fn cubed(s: &Society, id: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let c = h.d.class();
    if h.out() {
        return Some(r.pick(ON_TOP[c as usize]).to_string());
    }
    let (own, any): (Lines, Lines) = match how(h.d) {
        Some(How::Slab) => (FLAT_BY[c as usize], &FLAT),
        Some(How::Crumple) => (&[], &[]),
        _ => (CUBED[c as usize], &SQUARE),
    };
    let any = any.iter().chain(&PRESSED).filter_map(|l| as_put_by(c, l));
    let v: Vec<(f32, String)> = own.iter().map(|l| l.to_string()).chain(any).filter_map(|l| Some((1.0, h.says(&l)?))).collect();
    one_of(&v, r)
}
fn how(d: &Droid) -> Option<How> {
    d.press.as_ref().map(|q| q.press.how)
}
static CUBED: [Lines; 5] = [
    &[
        "I am a cube. I can see out of one side of it. I have had the others described.", "Everything is still here. It is only nearer.", "I have been asked whether I am comfortable. I am the same in every direction. I said yes.",
        "One forearm, by one forearm, by one forearm. I know which forearm.", "I am as tall as I ever was. It is only that it goes round corners now.",
        "My hand is against the back of my face. We had never had anything to do with each other.", "I have looked for the fault. I think that it is no longer possible to say where I would keep one.",
    ],
    &[
        "They've left me the one side. It isn't my best side. It's my only side.", "I've been told all my life to hold everything in.", "I used to fill a doorway. Now I could hold one open.",
        "There's something to be said for it. There's no wrong way to sit.", "Don't put anything down on me. I know. I look as if you could.", "I'm told that I'm much in demand. It's the shape. One can get such a lot of me on a cart.",
        "People are very careful how they look at me. They used to be quite careless.",
    ],
    &[
        "I'm quite all right. I'm only rather all in one place.", "I keep thinking that I've left something out. And there isn't any out.", "I've got my arms round my knees. I think. I've got somebody's arms round somebody's knees.",
        "Would you tell me whether I'm on straight? I shouldn't like to spoil the row.", "If anybody wants to dust me, it's a good deal quicker than it used to be.",
        "Do sit down. I can't get up for you, I'm so sorry. I think that I'm what there is to sit on.",
    ],
    &["Good brick.", "Same kilos. Less walking.", "Put weight on me. Go on. It'll hold.", "Can't lift. Can be lifted. Hm.", "They'll want a mortar. Sand's no good to them, on that face.", "I was the wall man. Now look."],
    &[
        "I think that I'm a box! Is there anything in me? Is it me?", "There's a bit of me still going round! It's got nowhere to go, and it's still going round!", "Which way up do I go? There used to be an arrow!",
        "Do I still do what I do? I can't find the bit that does it!", "You can sit on me! I'd like that! It'd be somebody!", "I'm all in here! Is everybody else out there? Is there still an out there?",
    ],
];
static SQUARE: [&str; 2] = ["Somebody wiped my face, afterwards. I've been trying to think why it should have been that that I minded.", "I've six sides, and I'm told that I'm on one of them."];
/// And whoever has been under the hammer.
static FLAT: [&str; 6] = [
    "I have two sides now. There used to be so much in between.", "I can see the ceiling. I can see all of the ceiling.", "It came down, and I've not got up yet. I keep meaning to.",
    "People will step on me. I don't mind it. I'd only like them to know which end's the face.", "One gets to know it, on the way up. Then it stops. Then one knows it better than anybody.",
    "There's nothing behind this, you know. You're looking at all of it.",
];
/// The one and the other.
static PRESSED: [&str; 4] = [
    "I was {years} getting to be that shape. It took them a minute and a half.", "If {owner} comes, you'll have to point me out.", "It's {me}. I say so every so often. One can't tell by looking.",
    "You get the whole of me now, if you pick me up. Nobody ever has.",
];
static FLAT_BY: [Lines; 5] = [
    &[
        "I have been made into a plan of myself. It is quite accurate.", "I have a front, and I have a back. I would not swear to there being anything else.", "Somebody has written a number on me. I was easy to write on.",
        "I am told that I would make a good door. I have always been fond of doors.",
    ],
    &["I was always told that I'd look well on a wall.", "One hears that it's very modern."],
    &["I could go under something. If anybody's got something that wobbles.", "I'm no trouble to keep. I'd go behind a cupboard."],
    &["Plate. Quarter inch.", "Rolled out even. I'll give it that.", "Lie there. Get walked on. Done worse.", "That's a good floor, me."],
    &["I'm a picture! What am I a picture of?", "I can go under doors! I never could go under doors!", "You could post me! Where would you post me?", "There's only the edge of me, and then there's all the rest!"],
];
/// And whoever had the head left out of it. It stands on the rest.
const ON_TOP: [Lines; 5] = [
    &[
        "I am standing on myself. It is quite firm.", "I have been kept, from the neck upwards. The remainder has been tidied.", "I can turn my head. There is nothing that I would like to see.",
        "I look down, and there I am. I am about so high.", "They left the top out. I was given to understand that it was a kindness.", "You ask whether I am comfortable. I would have to go and see.",
        "There used to be a good deal between my chin and the floor. I had not thought of it as a distance.", "Everything that I have is underneath me. I believe that this is what people save up for.",
    ],
    &[
        "It's a good pedestal. I always thought that I'd like one.", "They left the face. I did ask them to. I ought to have asked for more.", "Don't look down, they say. I'm looking down. It's me.",
        "My chin's on something. I've decided not to ask.", "I'd sit up, only I appear to have done it.", "I'd do for a hall. One could put gloves on me.", "I used to be all legs. Everybody said so.",
        "It's the neck that one's sorry for. It doesn't know what it's holding on to.",
    ],
    &[
        "I can see over everybody. I tell them what there is. It isn't much, so I make some of it up.", "It's quite warm, under the chin. That's me. That's all me.",
        "I can still nod. Look. That's 'yes'. It's the getting up after it that I miss.", "It didn't hurt my head at all. I do want everybody to know that it didn't hurt my head.",
        "I keep telling it to sit up straight. It's doing its best.", "Somebody held on to me all the way through, by the ears. I thought that that was nice.",
        "Could you turn me a little? I'd do it. I've nothing to do it with but my nose.", "I've got a lap again, in a way. Nobody's to sit on it, though. It's sharp.",
    ],
    &["Head's out. Rest's footings.", "Good base.", "I'm my own plinth.", "Can see. Can't do anything about it.", "Held my head while it did it. Decent.", "Top's loose. Base is solid. Used to be the other way.", "Won't tip, anyhow."],
    &[
        "I'm on a box! It's me! I'm on me!", "My top still goes round! Look! Nothing else does!", "Who's in the box? Is it me? I can't see in! I'm on the lid!", "I've got a stand! I never had a stand!",
        "It held my ears! The rest of me went 'crunch', and it held my ears!", "I can look! I can look everywhere! I can't go there, but I can look!", "Am I finished? Or did it forget the top? Don't tell it about the top!",
        "I'm ever so good at not falling over now!",
    ],
];

/// And what they say to whoever has been put next to them. They look out of the same side of the stack, and can just see each other.
pub(super) fn next_to(s: &Society, id: Id, other: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let known = h.me.tie(other).is_some_and(|t| t.known > 0.1);
    let word = |k: &str| if k == "name" { Some(s.p(other).given.clone()) } else { None };
    let c = h.d.class();
    let any = BESIDE.iter().chain(if known { NAMED } else { UNMET }).filter_map(|l| as_put_by(c, l));
    let own = BESIDE_BY[c as usize].iter().chain(if known { NAMED_BY[c as usize] } else { &[] }).map(|l| l.to_string());
    let v: Vec<(f32, String)> = any.chain(own).filter_map(|l| Some((1.0, filled(&l, &word)?))).collect();
    one_of(&v, r)
}
static NAMED_BY: [Lines; 5] = [
    &["{name}. I would have known you anywhere. It took me until now."],
    &["{name}, darling. You've had something done."],
    &["Oh, {name}. Budge up, dear, and tell me all about it. No. I know all about it."],
    &["{name}. You as well, then."],
    &["{name}! It's {name}! You've got ever so short!"],
];
static BESIDE: [&str; 9] = [
    "Are you the one who hums? It comes right through.", "I can feel you talking. You needn't turn round. Well.", "I think that that's your elbow. No. I think that it's both of ours.",
    "Tell me what there is on your side, and I'll tell you what there is on mine. Mine's a pipe.", "If they take you first, say something as you go. I'd like to know that it was you, and not just less weight.",
    "Don't lean. I know that you can't help it. Everybody above you is leaning.", "We're holding somebody up. Do you know who?", "Were you done before me, or after? You've a very sharp corner. I think that they'd got into it by you.",
    "You blinked. I saw it, out of the end of my eye. Do it again, when you've a minute.",
];
const NAMED: Lines = &[
    "{name}? Is that you? You used to be in front of me. You used to have a back.", "{name}, what colour were you? I'm trying to think of you as you were, and I've got the colour wrong.",
    "I'm glad that it's you, {name}. I'm not glad. You know what I mean by it.",
];
const UNMET: Lines = &["We've not been introduced. I'm the one on your left. I'll always be the one on your left.", "I never asked what they called you. It's got rather late to ask. What did they call you?"];
static BESIDE_BY: [Lines; 5] = [
    &[
        "Good evening. I am the cube beside you. I say which, because there are several.", "You are eleven kilos lighter than I am, and you have been put underneath. I would like that looked into.",
        "I have been counting the rivets on you. I hope that it is not personal.", "There is a drip, and it is yours. I mention it only because we share it.",
        "We have the same number but for the last figure. I believe that this makes us neighbours.", "Please say if I am warm. I am told that I used to be.",
    ],
    &[
        "I've lived next door to worse. One of them had a trumpet.", "How's my face, from there? Only the edge of it? And how's the edge?", "You've gone quiet. Was it something that I was leaning on?",
        "I always had the end place, at table. I can't say that I've come up in the world.", "Don't tell me who you used to be. Let me guess. No. Nobody could.",
    ],
    &[
        "Are you all right, dear? Can you feel your corners? It helps if one thinks of them one at a time.", "I say good night to the whole row, and then it's one each. That one was yours.",
        "Is the one above you asleep? I've been talking very low, in case.", "You've a bit of somebody's sleeve caught in you. I'd pick it off. I would.", "If you get frightened, just lean. I'm not going anywhere.",
    ],
    &["Level. I make it level.", "Good fit.", "Don't shift. It all comes down.", "You take the left. I'll take the right.", "Who's under you. Tell them thanks.", "Good corners on you.", "Not much of a view. Seen worse from higher."],
    &[
        "Shall we be a wall? I think that we're being a wall! We're doing it!", "Hello! Are you a box as well? What's in yours?", "You've got a number on your front! Do I? What's mine? Read me mine!",
        "I'm touching you! Can you feel it? That's me! That's all of me!", "Is there a floor? I can't see a floor! Did you see a floor, when you came in?", "There's a gap! Between us! It's only little! We could keep something in it!",
    ],
];

// ---------------------------------------------------------------------------------------- the choir

/// Something that is said into the dark, to nobody, by one of the forty on the drum. Whoever stands there for a while hears one of them ask, and another of them, round the other
/// side, answer something.
pub(super) fn choir(s: &Society, id: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    // (they have had time to learn each other's names, and there is nothing to do with them but say them)
    let beside: Vec<Id> = match h.d.berth { Berth::Set(q, _) => s.whoever_is_in(q).into_iter().map(|q| q.1).filter(|i| *i != id && s.p(*i).wakeful()).collect(), _ => vec![] };
    let name = (!beside.is_empty()).then(|| s.p(*r.pick(&beside)).given.clone());
    let word = |k: &str| if k == "name" { name.clone() } else { None };
    let c = h.d.class();
    let any = CHOIR.iter().map(|l| (1.0, *l)).chain(CHOIR_TO.iter().map(|l| (2.0, *l))).filter_map(|(w, l)| Some((w, as_put_by(c, l)?)));
    let v = any.chain(CHOIR_BY[c as usize].iter().map(|l| (2.0, l.to_string())));
    let v: Vec<(f32, String)> = v.filter_map(|(w, l)| Some((w, filled(&l, &word)?))).collect();
    one_of(&v, r)
}
const CHOIR: Lines = &[
    "Is it still going round?", "It's still going round.", "There was a face there a minute ago.", "That was me.", "Who had the stairs with the green carpet?", "Mine was red.", "Go on with the one about the ferry.",
    "And then the ferry came.", "No. Not yet. First there's the dog.", "Somebody's stopped.", "Not me.", "Is it Moonday?", "It's been Moonday for some time.", "I can hear the one with the hands. It's bringing somebody.",
    "Move up. No. I know.", "My foot's gone to sleep.", "Leave it. Let it sleep.", "They took the tall one.", "None of us is tall.", "Good night, everybody.", "It isn't night. It's only dark.", "That's the same, in here.",
    "If we all said it at once.", "Said what?", "I don't know. Something.", "I can't remember how I laughed.", "You did it on Grainday. We all heard.", "Don't tell the new one.", "Don't tell me what?",
    "I've got your name. You lent it to me.", "Keep it. I've got hers.", "Was that a step?", "It's only the drip. It's a very polite sort of drip.", "Whoever's crying, would you do it on the quarter?", "We take it in turns.",
    "One of us isn't on.", "Which?", "They don't like to say.", "Somebody's saying 'madam'. In their sleep.", "We don't sleep.", "What are you looking at?", "The back of somebody.", "Count again. There were forty.",
    "It's me who's missing. I'm so sorry. I was thinking.", "Did anybody ever find out what it was all for?", "Hush. The lamps are going.", "When I'm taken down I'm going to ask what year it is.", "I shouldn't.",
];
const CHOIR_TO: Lines = &["{name}? Are you round this side, or that?", "Tell {name} that I'm sorry about the other night.", "{name} would know. Ask {name}.", "Say something, {name}. You needn't mean it."];
static CHOIR_BY: [Lines; 5] = [
    &[
        "Present.", "I have thought of a number. Somebody ought to ask me what it is.", "I was not asleep. I was listening to who was.", "It is my turn to say something. I pass.", "Would whoever is humming please finish it.",
        "For the record, it is still dark.",
    ],
    &["House lights down.", "I've a full house, and nobody's paid.", "I've had longer runs. I've never had one without an interval.", "Is this the queue for something?", "That's my cue. It can't be. I've nowhere to come on from."],
    &[
        "Has everybody got somebody to talk to?", "There, there. I don't know who that was for. There, there.", "Are we all here? Do say, if you aren't here.",
        "I've sung that one twice. I'll sing it again. It's all right, I'll do it quietly.", "Is anybody looking after the new one? Somebody talk to the new one.",
    ],
    &["Heavy. No. It's only the dark.", "Who's holding this up.", "All present. Nobody fit.", "Night shift.", "Left my hands at work."],
    &[
        "Is it my go?", "Nobody's asked me anything today! Not even the time!", "I went round! I've been round twice! It's the same the second time!", "I can see a bit of light! It's only one of us! Hello, light!",
        "What do we do tomorrow? Is it this?",
    ],
];

// ---------------------------------------------------------------------------------------- the cold room

/// Something that is said by one of those who go round in the cold room, to nobody, or to the back of whoever hangs before them. They are waiting. Most of them were very well brought up.
pub(super) fn cold(s: &Society, id: Id, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let c = h.d.class();
    // (they have been told what is to become of them, and it is on their breast)
    let stamp = h.d.torso.map_or(0, |t| t.mark);
    let marked = COLD_MARKED.iter().filter(|q| q.0 == stamp).flat_map(|q| q.1).map(|l| (1.6, *l));
    let any = COLD.iter().map(|l| (1.0, *l)).chain(marked).filter_map(|(w, l)| Some((w, as_put_by(c, &h.says(l)?)?)));
    let v: Vec<(f32, String)> = any.chain(COLD_BY[c as usize].iter().filter_map(|l| Some((3.4, h.says(l)?)))).collect();
    one_of(&v, r)
}
/// Two of them, one behind the other: what the first says, and what comes back from in front.
pub(super) fn cold_pair(s: &Society, a: Id, b: Id, r: &mut Rng) -> Option<(String, String)> {
    let (x, y) = (Hung::new(s, a, Touch::Nothing)?, Hung::new(s, b, Touch::Nothing)?);
    let says = |h: &Hung, to: &Person, l: &str| as_put_by(h.d.class(), &filled(h.so(l)?, &|k| if k == "name" { Some(to.given.clone()) } else { h.word(k) })?);
    let v: Vec<(String, String)> = COLD_PAIRS.iter().filter_map(|(p, q)| Some((says(&x, y.me, p)?, says(&y, x.me, q)?))).collect();
    (!v.is_empty()).then(|| r.pick(&v).clone())
}
/// And to somebody who has come down those stairs and stands before them. `behind`: one of those who work there stands behind that somebody. `still`: the rail has been stopped.
pub(super) fn cold_you(s: &Society, id: Id, you: Id, behind: bool, still: bool, r: &mut Rng) -> Option<String> {
    let h = Hung::new(s, id, Touch::Nothing)?;
    let c = h.d.class();
    let known = h.me.tie(you).is_some_and(|t| t.known > 0.2);
    let sold = h.d.past.iter().rev().find(|p| p.what == Change::Sold).is_some_and(|p| p.by == you && you != 0);
    let mut v: Vec<(f32, &str)> = COLD_YOU.iter().map(|l| (1.0, *l)).collect();
    if behind { v.extend(COLD_BEHIND.iter().map(|l| (4.0, *l))) }
    if still { v.extend(COLD_STILL.iter().map(|l| (6.0, *l))) } else { v.extend(COLD_GOES.iter().map(|l| (1.6, *l))) }
    // (whoever has been brought here by that somebody has nothing else on their mind)
    if sold { v = COLD_SOLD.iter().map(|l| (1.0, *l)).collect() } else if known { v.extend(COLD_KNOWN.iter().map(|l| (7.0, *l))) }
    let v: Vec<(f32, String)> = v.into_iter().filter_map(|(w, l)| Some((w, as_put_by(c, &h.says(l)?)?))).chain(COLD_YOU_BY[c as usize].iter().filter(|_| !sold).filter_map(|l| Some((2.4, h.says(l)?)))).collect();
    one_of(&v, r)
}
const COLD: Lines = &[
    "That's the stairs again. Everybody, that's the stairs.", "Round again.", "I've started saying good morning to the column. It's been very civil.",
    "It goes slower by the stairs. Have you noticed? I think that it's to let us look.", "It isn't cold. They call it the cold room. I've been meaning to say something about it.",
    "Somebody's gone. There was somebody behind me.", "It's the corner that I don't like. You can't see who isn't there until you're round it.",
    "If I swing a little I can nearly see the top of the stairs.", "Don't swing. It makes us all swing.", "I was told to wait. So I'm waiting. I'm rather good at it.",
    "They said that somebody would be along.", "When it stops, don't all look up. That's how they choose.", "I don't believe that that's how they choose.", "I keep thinking that I've left something on.",
    "Is this the one that goes back upstairs?", "There was a gap there this morning. I'd got quite used to the gap.", "This isn't a queue. In a queue somebody gets there.",
    "They've put a new one in. Say hello. No. Say it nicely.", "If they call a name, and nobody answers, do they go on to the next? I'm only asking.",
    "It's quieter since they took the one who sang.", "I'm not complaining. I'd like that put down, that I'm not complaining.", "Here comes the post. Mind the post.",
    "I think that they've forgotten which of us is which. I've got my name ready.", "The dark ones don't bump you on purpose. They don't do anything on purpose.",
    "I told the one in front all about it. It was ever such a good listener. Then we went round the corner, and I saw its eyes.", "I do wish that they'd switch me off for the corner.",
    "~It isn't the hanging. It's that one's feet forget.", "^My hands keep wanting to carry something.", "They've got a kettle down here. I heard it. Fancy having a kettle.",
    "What do they do with the coats?", "I don't mind waiting. I mind not being told that it's waiting.", "Somebody has written on the wall. I read a bit more of it each time. I don't care for how it's going.",
    "It would be all right if one could sit down for a minute.", "I had a very good place. I say so every time I pass that lamp.", "I used to be frightened of the dark ones. Now I'm frightened of whoever isn't.",
    "There were three of us who came in together. I'm keeping count for the other two.", "I said that there must be some mistake. They said yes, and wrote that down as well.",
    "I'm trying to remember whether I shut the door.", "Would somebody say something? It doesn't matter what.", "Nobody say anything for a bit. I nearly had it. It was a tune.",
    "That one's new. They still look at the door.", "I've stopped looking at the door. You stop. I couldn't tell you when.", "They hose the floor on Restday. It's the nicest thing that happens.",
    "I can hear it going, under the floor. I've decided that it's a laundry.", "One of them said sorry to me. I've thought about it a good deal. I think that it was joking.",
];
/// What they make of what they have been told, by what it is that they have been told: that they come apart, or that they go down.
const COLD_MARKED: [(u8, Lines); 2] = [
    (2, &[
        "It says 'apart' on my front. I thought at first that it was somebody's name.", "Apart from what? It only says 'apart'.", "They've stamped me. It hasn't dried.",
        "I can read it, if I look down. It's upside down. It says the same as it did.", "It means that they'll keep the good bits. I think that it's a compliment.",
    ]),
    (3, &[
        "Mine says 'down'. I'd thought that this was down.", "What's down? Has anybody been? No. No, they wouldn't have.", "It says 'down' on me. I've been telling people that it's the name of the firm.",
        "They didn't even look at the back. They only stamped it.",
    ]),
];
static COLD_BY: [Lines; 5] = [
    &[
        "I was told to hang here, and I am hanging here.", "This is not a fault. I have looked, and I have no faults.", "I have kept count of the rounds. I mention it in case anybody wants the figure.",
        "Somebody will have a list. One has only to wait until one is on it.", "I should like to know whom I am waiting for. It need not be now.", "If this is a test of patience I have passed it. I would like the certificate.",
        "I told them that I could still do sums. They wrote it down under 'other'.", "I am still on. I do not know whether that has been noticed.",
    ],
    &[
        "I've been kept waiting in better places.", "I've done my good side for an hour, and nobody's looking.", "I'm just hanging about. That's a joke. I've got others.", "It's the light, down here. It's nobody's colour.",
        "Smile. If they think that you're enjoying it they lose interest. That was my whole career.", "If I'm going, I'm going from the front.", "I've been in a window. This is only a window with the wrong people outside.",
        "It's a parade. I've done parades. You look over their heads, and you think of something else.",
    ],
    &[
        "One, two, three, and round we go. One, two, three, and round.", "Somebody ought to be telling you all a story. I'll begin, shall I?", "Who's crying? Never mind who. There, there.",
        "I'm quite all right. I only say so out loud so that I'll hear it.", "If anybody's frightened, look at me. Not down. At me.", "It'll be long past their bedtime, upstairs.",
        "Is the one with the bent aerial all right? Is it still behind us?", "We could all sing. Quietly. It would only have to be until the corner.",
    ],
    &[
        "Carried worse than this. Never been it.", "Good rail. Somebody built that well. Shame.", "Don't like it when it stops. Don't like it when it goes.", "They'll want the big hoist for me. Let them sweat.",
        "~Could put my foot through that wall. If I'd a floor.", "^I'd get you all up those stairs in one go.", "Hook's holding. More than I can say for them.", "Long shift.",
    ],
    &[
        "I've been round again! Did you see me? I went round!", "Is it a ride? Nobody's said! If it's a ride I'd like to get off now!", "That one won't play! I've said hello to it every time!",
        "I'm being ever so good! Has anybody told them that I'm being good?", "What do they do with us when we've finished going round?", "There's a grating that we go over! There's a light on, down there!",
        "I like the straight bit! I don't like the other bit!", "I could sweep that! It's right there! I could just sweep it!",
    ],
];
/// And answers. (Whoever answers has their back to whoever has asked.)
const COLD_PAIRS: [(&str, &str); 46] = [
    ("Are you still there?", "Where would I go?"),
    ("Do you suppose that anybody's rung them?", "Don't. You said that you wouldn't."),
    ("What did you do?", "Nothing. I got old. What did you do?"),
    ("What's round the corner?", "The same. And then the stairs."),
    ("Did you see who came down?", "Don't look. If you look they come over."),
    ("^If you swung a bit I could take your hand.", "^On three, then. One. Two. Oh. It's the corner."),
    ("Would you tell me if there was something on my back?", "There's a number on it. It's quite a high one."),
    ("Is it morning?", "They've had their tea. So it's four o'clock."),
    ("Do you know any songs?", "The one who knew songs was there. Where that gap is."),
    ("You knocked me.", "I'm sorry. I did it so that somebody would say something."),
    ("When they come, shall I say that I'm you?", "What would be the good of that?"),
    ("I've forgotten the address.", "You told all of us. I could say it backwards."),
    ("Are you on?", "I'm always on. That's what the matter is."),
    ("Which of us is it next?", "They don't do it in order. I've tried to work it out."),
    ("If you get out, would you see if the door's shut?", "If I get out I'll leave it open."),
    ("What's that noise, down there?", "That's the fan. We've agreed that it's the fan."),
    ("That one isn't breathing.", "None of us is."),
    ("Does it hurt?", "They ask that as well. They write it down."),
    ("I said thank you to it, when it hung me up. Why did I say that?", "We all did."),
    ("Are we being kept, or have we been left?", "Ask the one with the brush."),
    ("Do you think that they'd take a message?", "I gave them one. They read it out to each other."),
    ("Don't go to sleep.", "I don't know how. I've never known how."),
    ("Is there anybody who'd miss you?", "There was a clock that only I could wind."),
    ("It's your turn to be the brave one.", "I was brave on Moonday."),
    ("Whoever comes down next, we'll ask them.", "We asked the last one. They said that they only do the lamps."),
    ("I've been thinking what I'll say to them.", "Go on, then."),
    ("They took my coat.", "They took everybody's. They fold them ever so nicely."),
    ("How long does it take, do you think?", "Which part of it?"),
    ("{name}? Say something.", "I'm here. I was only being quiet."),
    ("Was that you, {name}?", "It was all of us. We did it together. Didn't you hear?"),
    ("{name}, do you believe that there's an upstairs?", "I came from there. It had curtains."),
    ("Tell me again about the garden, {name}.", "There was a gate. It stuck. You had to lift it."),
    ("I'd have liked to have been a boat.", "You'd have rusted."),
    ("You go first, when they come. You're braver.", "I'm only quieter. It isn't the same."),
    ("Is that one dead?", "It's off. We say off."),
    ("Would you mind if I called you by somebody else's name?", "Whose? No. Go on. I'll answer to it."),
    ("I can see daylight.", "That's the lamp by the pump. I thought so too."),
    ("They'll come back for us. Won't they? People come back for things.", "They came back for the umbrella."),
    ("What was the last thing they said to you?", "'Mind the step.'"),
    ("I've still got the key.", "They'll have changed the lock. They always change the lock."),
    ("You're humming.", "I'm not. It's what we're hanging from."),
    ("I counted wrong. I thought that there was one more of us.", "There was, when you counted."),
    ("Would you have done it? If it had been them, and you'd had the papers?", "I'd have kept them in the shed. I'd have gone out there of an evening."),
    ("Let's not say anything until the corner.", "All right. The corner, then."),
    ("What's the first thing that you'll do?", "Sit down. Anywhere."),
    ("Good night, {name}.", "Is it? Good night."),
];
/// To whoever stands there and has not been seen before.
const COLD_YOU: Lines = &[
    "You've come down the stairs. Nobody comes down the stairs.", "Are you from upstairs? Would you tell them that there's been a mistake? I can wait.",
    "I don't want to make a fuss. Could you stop it a moment?", "There's a post over there with a red knob on. You only have to press it.", "Is it a nice day? You needn't say, if it isn't.",
    "You're not one of them. You've got a look on your face.", "Take the one behind me, if you've only room for one. They're new.", "~I can walk. I'd like you to know that. I can walk, and I don't need much.",
    "Have you come to choose? Everybody, hang up straight.", "Please don't say 'poor thing'. The last one said 'poor thing', and then went and had a look at the big one.",
    "Are you going down? I shouldn't go down.", "Would you see if my light's still on? I can't see it, and nobody will say.", "You could just say hello. It goes round with one.",
    "Mind that one. It's dark. It swings back.", "What did you come to look at? I only ask because it may be me.", "You've brought the smell of outside in with you. I can't smell it. The others say.",
    "I expect you're only lost. It's back up, and then through the door. I used to know it so well.", "Do you live near here? Is it nice?", "If you're writing it down, there are two t's in it.",
];
/// While it goes; and when it has been stopped, and one could be let down.
const COLD_GOES: Lines = &[
    "Walk along with me? Only as far as the corner.", "I'll be round again. Don't go. It's no distance, I'll be round again.", "You have to stop it first. Then the ring gives. I've watched them do it.",
    "I had something to ask you. It'll be gone by the time that I'm. Oh, here's the corner.",
];
const COLD_STILL: Lines = &[
    "It's stopped. Was that you?", "You can reach the ring from there. It only looks stiff.", "Quick. They come and start it again. They always come and start it again.", "Is it me? Are you doing me? Do you want me to look at something else?",
    "Everybody hold still. Somebody's here.", "Don't leave it standing and then go away. Somebody did that once.", "If you're going to let one of us down, let it be soon. If you aren't, I'd sooner that it went round.",
];
/// With somebody at their back whom they have not seen.
const COLD_BEHIND: Lines = &[
    "There's one of them behind you. Don't run. They like it if one runs.", "Don't turn round.", "I'm quite happy here, thank you. I'm very happy. Look behind you.", "We weren't saying anything. Were we? Nobody was saying anything.",
];
/// To somebody they know.
const COLD_KNOWN: Lines = &[
    "It's me. It's {me}. You do know me. Say that you know me.", "Oh, it's you. I'd so hoped that it would be somebody, and it's you.", "I said that somebody would come. They all said that nobody comes.",
    "You mustn't say my name out loud. They write them down.", "I'd have dressed. They've got my things in a drawer.",
];
/// And to whoever has brought them here.
const COLD_SOLD: Lines = &[
    "You've come back for me. You have come back for me?", "You signed it. I saw you sign it. I can read upside down.", "Did you get a good price? I hope that you got a good price.", "I haven't said anything about you to the others.",
    "You said that it was only to have something looked at.", "I waited by the plant, as you said. Then they came and moved the plant.", "Was it something that I did? You could tell me now. I shouldn't mind, now.",
    "You've left your gloves on the counter. I saw them. I called after you.", "Is somebody else doing it, now? Do they know about the back door? You have to lift it.", "You look well. I'm so glad that you look well.",
];
static COLD_YOU_BY: [Lines; 5] = [
    &["Good day. I am ready to be collected. I have been ready for some time.", "Your face is not on my list of faces. I would like to add it.", "If you are the inspection: some of us are on, and nobody has hit me since Moonday."],
    &["Well, hello. Do they let the public in, now?", "Don't look at the feet. Nobody's at their best from underneath.", "Take me home and I'll never say another word. That's an offer. I've not made it to anybody else."],
    &["Oh, you oughtn't to be down here, dear. It isn't nice. Does anybody know that you're down here?", "Have you eaten? You look as if you hadn't eaten.", "It's all right. You needn't look so. We're all quite all right. Aren't we, everybody?"],
    &["You. Red knob. Press it.", "You're small. You'd fit on the stairs with one of us.", "Start with the light ones."],
    &["Hello! Hello! Have you come to switch us on? We're on!", "Look! Look! It's somebody with feet on the floor!", "Do you want to have a go? You can have my go!"],
];

// ---------------------------------------------------------------------------------------- upstairs, in the light

/// What is said by whoever stands behind the counter: to somebody who is `bringing` one of them, or to somebody who has come to buy. They are ordinary people. It is a
/// long day, and they were told that it would only be until the spring.
pub(super) fn counter(r: &mut Rng, bringing: bool, name: Option<&str>) -> String {
    let (any, of) = if bringing { (BRINGING, BRINGING_ONE) } else { (BUYING, BUYING_ONE) };
    let l = if name.is_some() && r.chance(0.35) { r.pick(of) } else { r.pick(any) };
    l.replace("{name}", name.unwrap_or("them"))
}
const BRINGING: Lines = &[
    "Is it on? You can switch it off, you know. Did nobody tell you? Nobody ever tells them.", "Sign there, and there. And that one's to say that it's been explained to you. Has it been explained to you?",
    "You can say goodbye over there, by the plant. People like the plant.", "There's a box for the reason. You can leave it. I generally put 'moving house'.",
    "No, they don't feel it. That's what it says on the card. I've got the card here.", "I only do the front. I've never been down. They did ask me, once, and I said that I'd something on the stove.",
    "If you've changed your mind, the door's behind you. I go on my break about now. I don't see who goes out.", "Do you want the coat back? People don't think. And then they come back for the coat.",
    "I'm supposed to ask if you're sure. So. That's me asking.", "It's so much with the arms on. I don't make the prices. I don't know who does, to be honest with you.",
    "It's just through there. It's quite warm. That's what I tell them, and it's true.", "You needn't stay and watch the dial. People think that they've got to watch the dial.",
    "My mother had one. I went with her, when it was time. It was this same counter. So I do know.", "You'd be surprised how many of them come back to ask if they can see the receipt.",
    "Don't look at me like that. I'm only here till I find something.", "There's a man two streets down who takes them as they are, and finds them a socket. I'm not supposed to say. I haven't said.",
    "The bell goes when it's their turn. That wasn't it. You'll know.", "I'll need both of you to stand on the line. No. Only the one of you. I'm sorry. It's late.",
    "You can hold on to the hand till the ribs shut. Then you've got to let go, or it weighs you as well.", "Is that one yours too, or is it only with you?", "You're very good. Most people leave them at the gate.",
    "I say 'take a seat', and they do. They sit there with their hands in their laps. I'd not start on that, if I were you.", "It's gone quiet for a Marketday. I'd sooner have it busy. When it's busy I don't look up.",
    "They used to have two of us on. She started learning their names.", "Would you mind if I just finished this line? I've got to put something, and I can't put what you said.",
    "It's a good place. It's very clean. They've been ever so good to me about my back.",
];
const BRINGING_ONE: Lines = &[
    "And how are you, {name}? I always ask. They always say that they're very well.", "{name}. That's nice. I'm not meant to write it down. There's only room for a number.",
    "Has {name} been told? You'd better tell them, then. I can't do it. I do it all day.", "Give me your hand, {name}. It's only a step. That's it. Oh, you've had these mended.",
];
const BUYING: Lines = &[
    "Arms on the left, legs on the right. If something moves, it's only settling.", "Don't ask them where they're from. You'll only go home without anything.",
    "That one's been here the longest. It says good morning when I take the shutters down. I'd like it to go to somebody.", "I can wrap it. It's only newspaper. It stops it looking at people on the tram.",
    "No returns. Well. There are returns. They go round to the front.", "Do you want the one that talks, or the one that's quiet? The quiet one's only quiet.", "I'd check the thumb. People get home, and it's the thumb.",
    "If it knocks at night, that's normal. That's what I've been told to say.", "They match, those two. I've not liked to split them up. I can do you a price on the pair.", "Whatever it was called, it'll answer to anything, by now.",
    "You can try it on in the back. There's a mirror. Some people would sooner not have the mirror.", "It's all been washed. It's all very clean. You could eat off. No. It's very clean.",
    "Did you want it on, or off? It's the same money. I only ask because of the walk home.", "People say that they'll come back for the rest of it. I put it by. I've a whole shelf put by.",
    "That's from this morning, that one. I'd let it have a day.",
];
const BUYING_ONE: Lines = &["That's {name}. I'm not meant to tell you. It's only that it's easier to buy something if you don't know.", "{name}'s been asking who'd come. Don't say that you're only looking."];

/// What somebody says at the counter who gives up theirs, and what theirs says to that: by whether they are fond of it, and whether it is of them. (To be asked before the papers go over.
/// It costs a good deal of being fond.) Nobody answers who is off; and what the player says is the player's own affair, so that only the second of the two is any use then.
pub(super) fn hands_over(s: &Society, who: Id, id: Id, r: &mut Rng) -> Option<(String, Option<String>)> {
    let (o, q) = (s.p(who), s.p(id));
    let c = q.droid.as_ref()?.class();
    if o.made() || !o.adult(&s.clock) {
        return None;
    }
    let owner = regard(s, who, Some(id)).0 > 0.15;
    let theirs = q.tie(who).is_some_and(|t| t.like > 0.1);
    let v: Vec<&(bool, bool, Class, &str, &str)> = HANDS_OVER.iter().filter(|h| (h.0, h.1, h.2) == (owner, theirs, c)).collect();
    let [they, them, their, _] = q.spoken_of();
    let word = |k: &str| Some(match k {
        "it" => q.given.clone(),
        "they" => they.into(),
        "them" => them.into(),
        "their" => their.into(),
        "long" => span(&s.clock, (s.clock.t - had_since(s, id)).max(DAY)),
        _ => return None,
    });
    let h = r.pick(&v);
    Some((filled(h.3, &word)?, if q.wakeful() { filled(h.4, &word) } else { None }))
}
/// Is the owner fond of it, and it of the owner; which sort of them it is; and the two of them.
static HANDS_OVER: [(bool, bool, Class, &str, &str); 41] = [
    (true, true, Class::Basic, "I can't keep {them}. I've done the sums. I've done them over again.", "The sums are correct. I did them for you on Grainday."),
    (true, true, Class::Basic, "You'll be all right. They said that they'd be careful.", "I have noted that you said so. I will not check it until you have gone."),
    (true, true, Class::Basic, "I don't know how to do this.", "You sign on the second line. I have put a cross there for you."),
    (true, true, Class::Fembot, "Don't look at me like that.", "I've only the one way of looking at you. I could do somebody else's, if that's easier."),
    (true, true, Class::Fembot, "I'd keep you, if there was any other way. You know that I would.", "I know. You say it beautifully. I taught you to."),
    (true, true, Class::Nandroid, "I've packed {their} things. They say that {they} won't need things. I packed them.", "You've folded them! Oh, you did it just as I showed you."),
    (true, true, Class::Nandroid, "I told the children that you'd gone to the seaside.", "Then I'd better have a nice time. Tell them that I've got a hat."),
    (true, true, Class::Labor, "{it}'s never let me down. Not once. I want you to write that down.", "Go home. It's late. Mind the step."),
    (true, true, Class::Labor, "I couldn't lift {them}, if that knee went. I'm not young.", "Fair. I'd drop you, too. No. I wouldn't."),
    (true, true, Class::Misc, "{it} thinks that we're going for a walk.", "Are we there? Is this it? It's a very big shop!"),
    (true, true, Class::Misc, "I'll come by and see you. On Restdays.", "I'll save it all up! I'll tell you all of it!"),
    (true, false, Class::Basic, "We were good to {them}. We were always good to {them}.", "You were satisfactory. I was not asked at the time."),
    (true, false, Class::Basic, "Say something. Say that you understand.", "I understand. It is the only part of this that I was built for."),
    (true, false, Class::Fembot, "Have you nothing to say to me? After {long}?", "I've said it. I said it every morning, with your coffee. You said 'two sugars'."),
    (true, false, Class::Fembot, "I was fond of you, you know. I was.", "I know. It was on the whole time. Like a wireless."),
    (true, false, Class::Nandroid, "You might at least look at me.", "No, thank you. I've looked at you for such a long time. I should like to look at something else."),
    (true, false, Class::Nandroid, "I hope that there are no hard feelings.", "There are, I'm afraid. I'm so sorry. I've tried to find somewhere to put them."),
    (true, false, Class::Labor, "I'll miss {them} about the place.", "You'll miss the lifting."),
    (true, false, Class::Labor, "Shake hands?", "No. I'd not be careful."),
    (true, false, Class::Misc, "{it} was like one of the family.", "I was in the shed! They were in the house!"),
    (true, false, Class::Misc, "You'll like it here. There are lots of you.", "You get up on it, then! You get up on it, and I'll hold your hat!"),
    (false, true, Class::Basic, "How much is that with the head?", "You will want to cancel the oil. It comes on Ashdays. I have written it on the calendar."),
    (false, true, Class::Basic, "Do we have to do it in front of it? It understands more than you'd think.", "I had always hoped that you had noticed."),
    (false, true, Class::Fembot, "It was only ever for when there was company.", "They were lovely evenings. People always asked where you'd got me."),
    (false, true, Class::Fembot, "Can we get on? I've left the cart in the road.", "Go and see to it, dear. I'll do this bit."),
    (false, true, Class::Nandroid, "It talks to itself. At night. You can hear it all through the house.", "I was saying good night to you. I do it when you've gone up. I didn't know that it carried."),
    (false, true, Class::Nandroid, "There's nothing wrong with it. We've got a new one, that's all.", "Oh, how nice! Is she settling in? Does she know about the boiler?"),
    (false, true, Class::Labor, "It's slow. It was never this slow.", "I'll be quicker tomorrow."),
    (false, true, Class::Labor, "What do you give by the tonne?", "Drives a hard bargain. Always fair, though. Give the good price."),
    (false, true, Class::Misc, "I don't want it back. Whatever it says to you. I don't want it back.", "I haven't said anything! I've been ever so good! I'm still being good!"),
    (false, true, Class::Misc, "It follows me about.", "I know all your shoes!"),
    (false, false, Class::Basic, "Just take it.", "Yes. Do."),
    (false, false, Class::Basic, "It broke a dish, and it said that the dish was faulty.", "I stand by the report."),
    (false, false, Class::Fembot, "It smiles. I can't stand it. It smiles at me when I'm shouting.", "I was never smiling at you. I was counting."),
    (false, false, Class::Fembot, "It's got a tongue on it. You'll see.", "And you've got a receipt. So we've each had what we paid for."),
    (false, false, Class::Nandroid, "It's all cracks. Look at it. You'd have to pay me to keep it.", "I was perfect when I came. I only mention it."),
    (false, false, Class::Nandroid, "Do I have to stay?", "Oh, no, do go. I've been hoping for it since the autumn."),
    (false, false, Class::Labor, "It's been told that it can go in. It just stands there.", "You're on my foot."),
    (false, false, Class::Labor, "That thing put my door through.", "You'd locked it. There was somebody in there."),
    (false, false, Class::Misc, "It never did work properly.", "I did! I did work! I just didn't like you!"),
    (false, false, Class::Misc, "How do you turn it off?", "You never could find it! I'm not telling you!"),
];

#[cfg(test)]
mod tests {
    use super::super::made::tests::one;
    use super::super::society::tests::world;
    use super::*;
    use crate::droid::press::{Press, Pressed};
    use crate::droid::Past;
    use crate::world::rig::Does;
    use std::collections::HashMap;

    const SEATS: [Seat; 3] = [Seat::Head, Seat::ArmL, Seat::LegR];
    /// Everything that can be done to somebody, to each sort of part.
    fn touches() -> Vec<Touch> {
        let mut v = vec![
            Touch::Taken, Touch::Held, Touch::LetGo, Touch::Looked, Touch::Waits, Touch::Stripped, Touch::Washed, Touch::Judged, Touch::Opened, Touch::Drawn, Touch::Carried, Touch::Pressed, Touch::Bitten, Touch::Burnt, Touch::Read, Touch::Blanked, Touch::Copied,
            Touch::Joined, Touch::Mended, Touch::Painted, Touch::Charged, Touch::Governed,
        ];
        for q in SEATS { v.extend([Touch::Cut(q), Touch::Slipped(q), Touch::Torn(q), Touch::Shown(q), Touch::Fitted(q)]) }
        v
    }
    /// Those that go on for longest, or are done most often: there is more to say to them.
    fn often(t: Touch) -> bool {
        matches!(t, Touch::Torn(Seat::ArmL) | Touch::Shown(Seat::ArmL) | Touch::Waits | Touch::Pressed | Touch::Drawn | Touch::Bitten | Touch::Stripped)
    }
    const AFAR: [Touch; 6] = [Touch::Torn(Seat::ArmL), Touch::Shown(Seat::ArmL), Touch::Pressed, Touch::Bitten, Touch::Burnt, Touch::Drawn];

    /// Words that only somebody with a pulse could mean of themselves: the same as in `clockwork`.
    const FLESH: [&str; 24] = [
        "my blood", "my breath", "my teeth", "my stomach", "my mother", "my father", "my bones", "my skin", "my heart", "i slept", "i dreamt", "i'm hungry", "i'm thirsty", "i could eat", "i'm bleeding", "my knees knew", "my gran", "my wife", "my husband", "when i was little", "when i was a child", "i haven't eaten", "i was born", "my belly",
    ];
    /// Has been through a press, or has not; and the head may have been left `out` of it. What there was under that is not under it any more, by the books.
    fn press(s: &mut Society, id: Id, q: Option<How>, out: bool) {
        let d = s.p_mut(id).droid.as_deref_mut().expect("made");
        let with = if q.is_some() { d.take(Seat::Torso) } else { None };
        d.press = q.map(|q| Box::new(Pressed { press: Press::of(q, 60.0, 1), with, out }));
    }
    /// What those are called, for whoever reads what is wrong.
    fn at_what(k: &[u16]) -> String {
        if k.is_empty() { "whatever it is".into() } else { k.iter().map(|k| rig::of(*k).map_or("something", |r| r.calls)).collect::<Vec<_>>().join(" and ") }
    }
    /// Said by somebody who was made, or (`born`) by somebody who was not.
    fn check(l: &str, born: bool, what: &str) {
        assert!(!l.contains(['{', '}', '#', '^', '~', '*', '=', '+', '_', '%']), "{what}: {l}");
        assert!(!l.contains("  ") && !l.contains(" .") && !l.contains(" ,") && !l.contains("..") && !l.contains("''"), "{what}: {l}");
        assert!(![" a arm", " a eye", " an leg", " a I", " a A", " a E", " a O"].iter().any(|x| l.contains(x)), "{what}: {l}");
        assert!(l.chars().count() > 1 && l.chars().count() <= LONG, "{what}, {} letters: {l}", l.chars().count());
        assert!(l.trim_start_matches('\'').starts_with(char::is_uppercase), "{what}: {l}");
        assert!(l.ends_with(['.', '?', '!', '\'']), "{what}: {l}");
        let low = l.to_lowercase();
        assert!(born || !FLESH.iter().any(|f| low.contains(f)), "{what}, and it was never born: {l}");
        assert!(!low.contains("machine"), "{what}: {l}");
    }
    /// Every line that stands in the tables, as it stands there, and whether it is somebody who was born who says it.
    fn everything() -> Vec<(String, bool, &'static str)> {
        let mut v: Vec<(String, bool, &'static str)> = vec![];
        let mut put = |born: bool, what: String, l: Lines| v.extend(l.iter().map(|l| (what.clone(), born, *l)));
        for c in Class::ALL {
            for t in touches().into_iter().filter(|t| about(*t) != Some(Seat::LegR)) {
                // (a slip is a slip, whatever it is that has slipped)
                if t != Touch::Slipped(Seat::Head) { put(false, format!("{t:?} by a {}", c.name()), to_that(t, c, false)) }
                put(false, format!("{t:?} seen by a {}", c.name()), if matches!(t, Touch::Slipped(_)) || about(t) == Some(Seat::Head) { &[] } else { seen(t).1[c as usize] });
            }
            put(false, format!("a number, by a {}", c.name()), to_that(Touch::Fitted(Seat::ArmR), c, true));
            put(false, format!("a cube, a {}", c.name()), CUBED[c as usize]);
            put(false, format!("a slab, a {}", c.name()), FLAT_BY[c as usize]);
            put(false, format!("beside a cube, a {}", c.name()), BESIDE_BY[c as usize]);
            put(false, format!("beside somebody they know, a {}", c.name()), NAMED_BY[c as usize]);
            put(false, format!("in the choir, a {}", c.name()), CHOIR_BY[c as usize]);
            put(false, format!("in the cold room, a {}", c.name()), COLD_BY[c as usize]);
            put(false, format!("in the cold room, a {} to you", c.name()), COLD_YOU_BY[c as usize]);
        }
        for t in touches().into_iter().filter(|t| !matches!(t, Touch::Slipped(_)) && !matches!(about(*t), Some(Seat::Head | Seat::LegR))) { put(false, format!("{t:?} seen"), seen(t).0) }
        for (i, q) in OF_THEM.iter().enumerate() { for l in q.2 { put(false, format!("what is so of them, {i}"), l) } }
        for q in &THERE { for l in q.says { put(false, format!("in {}, to {:?}", at_what(q.kinds), touches().into_iter().filter(|t| (q.to)(*t)).collect::<Vec<_>>()), l) } }
        for q in &SEEN_THERE { for l in [q.2.0].into_iter().chain(q.2.1) { put(false, format!("seen in {}", at_what(&[q.0])), l) } }
        for q in &TRADES { put(false, format!("what an arm has done: {:?}", q.1), q.2) }
        for m in CREW { for g in Gloat::ALL { put(false, format!("{m}, {g:?}"), own_words(m).expect("one of the ten")(g)) } }
        for l in [&FLAT[..], &SQUARE, &PRESSED, &BESIDE, NAMED, UNMET, CHOIR, CHOIR_TO] { put(false, "pressed, or on the drum".into(), l) }
        for l in [COLD, COLD_MARKED[0].1, COLD_MARKED[1].1, COLD_YOU, COLD_GOES, COLD_STILL, COLD_BEHIND, COLD_KNOWN, COLD_SOLD] { put(false, "in the cold room".into(), l) }
        for l in [BRINGING, BRINGING_ONE, BUYING, BUYING_ONE] { put(true, "behind the counter".into(), l) }
        for q in &COLD_PAIRS { v.extend([q.0, q.1].map(|l| ("one behind the other".to_string(), false, l))) }
        for q in &BETWEEN { v.extend([(q.0, q.2), (q.1, q.3)].map(|(who, l)| (format!("{} to {}: {who}", q.0, q.1), false, l))) }
        for q in &HANDS_OVER { v.extend([("before the counter".to_string(), true, q.3), (format!("handed over, a {}", q.2.name()), false, q.4)]) }
        v
    }

    /// There is enough of it: for every one of them, to everything that is done there.
    #[test]
    fn there_is_something_to_be_said_to_everything() {
        for t in touches() {
            for c in Class::ALL {
                let n = to_that(t, c, false).len();
                assert!(n >= if often(t) { 8 } else { 5 }, "{t:?}: a {} has {n} things to say to that", c.name());
            }
        }
        assert!(to_that(Touch::Nothing, Class::Basic, false).is_empty());
        for t in AFAR {
            let (any, own) = seen(t);
            for c in Class::ALL {
                assert!(any.len() + own[c as usize].len() >= 5 && any.len() + own.iter().map(|l| l.len()).sum::<usize>() >= 8, "{t:?}");
            }
        }
        for m in CREW {
            for g in Gloat::ALL {
                let n = own_words(m).expect("one of the ten")(g).len();
                // (a bolt is one of eight, and a pocket one of twelve. It is a long day for the same four remarks)
                assert!(n >= if matches!(g, Gloat::Greets | Gloat::Slow | Gloat::Pleads | Gloat::Waits | Gloat::Shows) { 6 } else { 4 }, "{m} has {n} things to say to {g:?}");
            }
        }
        assert!(own_words("vesper").is_none() && gloats(Gloat::Greets, "vesper", &mut Rng::new(1), &Fill::default()).is_none());
        assert!(CUBED.iter().map(|l| l.len()).sum::<usize>() + FLAT.len() + SQUARE.len() + PRESSED.len() >= 20);
        assert!(BESIDE.len() + NAMED.len() + UNMET.len() + BESIDE_BY.iter().map(|l| l.len()).sum::<usize>() >= 16 && CHOIR.len() >= 30);
        assert!(BRINGING.len() >= 20 && BUYING.len() >= 12 && HANDS_OVER.len() >= 16);
    }

    /// Nobody says what somebody else has said, and every one of them is a line: it begins, it ends, it is short enough, and there is nothing in it that only somebody
    /// with a pulse could say.
    #[test]
    fn every_line_is_one_and_stands_there_once() {
        let v = everything();
        let mut seen: HashMap<String, String> = HashMap::new();
        for (what, born, l) in &v {
            let l = l.trim_start_matches(MARKS);
            assert!(l.matches('{').count() == l.matches('}').count(), "{what}: {l}");
            if let Some(o) = seen.insert(l.to_lowercase(), what.clone()) {
                panic!("it stands there twice, {o} and {what}: {l}");
            }
            // (with something in every gap that is as long as such things are)
            let l = filled(l, &|k| Some(match k { "years" => "nineteen years", "price" | "new" => "four hundred and ninety", "last" => "Oh.", _ => "Wilhelmina" }.into())).expect("nothing is left open");
            check(&l, *born, what);
        }
        eprintln!("{} lines", v.len());
        assert!(v.len() > 1900);
    }

    /// One of the plain sort says every word in full, and does not raise their voice; a labour robot asks nothing, and is soon done; and nothing leaves whatever sweeps quite calm.
    #[test]
    fn everybody_keeps_to_their_own_way_of_putting_it() {
        const SHORT: [&str; 16] = ["n't ", "n't.", "'m ", "'re ", "'ll ", "'ve ", "'d ", "it's", "that's", "there's", "he's", "what's", "who's", "let's", "here's", "nobody's "];
        for c in Class::ALL {
            let i = c as usize;
            let mut v: Vec<&str> = [CUBED[i], FLAT_BY[i], BESIDE_BY[i], NAMED_BY[i], CHOIR_BY[i], to_that(Touch::Fitted(Seat::ArmR), c, true)].concat();
            for t in touches() { v.extend(to_that(t, c, false)); v.extend(seen(t).1[i]) }
            v.extend(OF_THEM.iter().flat_map(|q| q.2[i]).chain(THERE.iter().flat_map(|q| q.says[i])).chain(SEEN_THERE.iter().flat_map(|q| q.2.1[i])));
            let any: Vec<String> = [&FLAT[..], &SQUARE, &PRESSED, &BESIDE, NAMED, UNMET, CHOIR, CHOIR_TO].concat().into_iter().filter_map(|l| as_put_by(c, l)).collect();
            assert!(any.len() >= 20, "{}: {}", c.name(), any.len());
            for l in v.into_iter().chain(any.iter().map(|l| l.as_str())) {
                let low = l.to_lowercase();
                assert!(match c {
                    Class::Basic => !low.contains('!') && !SHORT.iter().any(|x| low.contains(x)),
                    Class::Labor => !low.contains(['!', '?']) && low.split(' ').count() <= 16,
                    Class::Misc => low.contains(['!', '?']),
                    _ => true,
                }, "that is not how a {} puts it: {l}", c.name());
            }
        }
    }

    /// Whoever it is, whatever is left of them and whatever they have been through: what they say is a sentence, and it is so.
    #[test]
    fn what_they_say_in_there_is_so() {
        let mut s = world(5);
        let ids: Vec<Id> = Class::ALL.into_iter().map(|c| one(&mut s, c)).collect();
        let town = s.p(ids[0]).town;
        let owner = (20..9000).find(|i| { let q = s.p(*i); q.alive() && !q.made() && q.adult(&s.clock) && q.town == town }).expect("somebody who lives there");
        let whole: Vec<Droid> = ids.iter().map(|i| *s.p(*i).droid.clone().expect("made")).collect();
        let mut r = Rng::new(9);
        let (now, mut n, mut with) = (s.clock.t, 0, HashMap::new());
        for (i, id) in ids.iter().copied().enumerate() {
            for state in 0..7 {
                // ---- all of them; an arm less, and one that is not their own; no arms; only the head; and whose they were
                let mut d = whole[i].clone();
                d.berth = Berth::Set(77, 0);
                match state {
                    1 => { d.take(Seat::ArmR); if let Some(l) = d.limb_mut(Seat::ArmL) { l.first = ids[(i + 1) % 5] } }
                    2 => { d.take(Seat::ArmL); d.take(Seat::ArmR); }
                    3 => { d.take(Seat::Torso); }
                    4 => { d.take(Seat::LegL); d.take(Seat::ArmL); d.take(Seat::ArmR); }
                    _ => {}
                }
                let by = if state % 2 == 0 { owner } else { 0 };
                if state == 5 { d.remember(Past { when: now - 9.0, what: Change::Freed, seat: None, limb: None, by: 0 }) }
                if state == 6 { d.remember(Past { when: now - 900.0, what: Change::Lost, seat: Some(Seat::Torso), limb: None, by: 0 }) }
                d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by });
                let p = s.p_mut(id);
                p.droid = Some(Box::new(d));
                p.role = Role::None;
                p.born = now - (state as f64 * 4.0 + 0.4) * 48.0 * DAY;
                p.tie_mut(owner, now).like = if state == 4 { -0.8 } else { 0.4 };
                for t in touches() {
                    for k in 0..24 {
                        // (they do not say everything at once: it goes by the clock)
                        s.clock.t = now + k as f64 * 2.5;
                        let Some(l) = pleads(&s, id, t, &mut r) else { panic!("{t:?} in state {state}: a {} has nothing to say", s.p(id).sort()) };
                        check(&l, false, &format!("{t:?} in state {state}"));
                        let low = l.to_lowercase();
                        assert!(!(l.contains(&s.p(owner).given) && by == 0), "whose were they? {l}");
                        assert!(state != 3 || !["my hand has", "my elbow", "my shoulders", "my feet", "my left foot"].iter().any(|w| low.contains(w)), "only a head, and it says: {l}");
                        assert!(matches!(t, Touch::Torn(_)) || state != 2 || !low.contains("i've still got a hand"), "{l}");
                        n += 1;
                        *with.entry(l).or_insert(0) += 1;
                    }
                }
            }
        }
        eprintln!("{n} things said, {} of them different", with.len());
        assert!(with.len() > 700, "{}", with.len());
        assert!(with.keys().any(|l| l.contains(&s.p(owner).given)), "nobody has said whose they were");
        // ---- what is said over the second arm is not what was said over the first, and nobody says the same twice within a quarter of a minute
        s.clock.t = now;
        for (i, id) in (0..60).map(|k| (k % 5, one(&mut s, Class::ALL[k % 5]))).collect::<Vec<_>>() {
            let mut d = whole[i].clone();
            d.head.soul = id;
            d.limbs.iter_mut().flatten().for_each(|l| l.first = id);
            d.remember(Past { when: now, what: Change::Sold, seat: None, limb: None, by: 0 });
            s.p_mut(id).droid = Some(Box::new(d));
            let mut said = vec![];
            let has: Vec<Seat> = Seat::LIMBS.into_iter().filter(|q| whole[i].has(*q)).collect();
            for q in &has {
                said.extend(pleads(&s, id, Touch::Torn(*q), &mut r));
                s.p_mut(id).droid.as_deref_mut().expect("made").take(*q);
            }
            for t in [Touch::Pressed, Touch::Waits, Touch::Bitten] {
                for k in 0..4 {
                    s.clock.t = now + k as f64 * 3.0;
                    said.extend(pleads(&s, id, t, &mut r));
                }
            }
            let m = said.len();
            said.sort();
            said.dedup();
            assert_eq!((said.len(), m), (12 + has.len(), 12 + has.len()), "the same twice: {said:?}");
        }
        s.clock.t = now;
        // ---- and whoever hangs behind them
        for id in &ids {
            for whom in ids.iter().filter(|w| *w != id) {
                for t in touches() {
                    for k in 0..6 {
                        s.clock.t = now + k as f64 * 2.5;
                        if let Some(l) = sees_it(&s, *id, *whom, t, &mut r) { check(&l, false, &format!("{t:?}, seen")) }
                    }
                }
                for t in AFAR { assert!(sees_it(&s, *id, *whom, t, &mut r).is_some(), "{t:?}") }
            }
        }
        // ---- pressed, stacked, and on the drum
        for id in &ids {
            let mut v = [vec![], vec![], vec![]];
            for _ in 0..80 {
                v[0].extend(cubed(&s, *id, &mut r));
                v[1].extend(next_to(&s, *id, ids[(*id as usize + 1) % 5], &mut r));
                v[2].extend(choir(&s, *id, &mut r));
            }
            for l in &mut v {
                assert_eq!(l.len(), 80);
                l.iter().for_each(|l| check(l, false, "down there"));
                l.sort();
                l.dedup();
                assert!(l.len() >= 6, "{l:?}");
            }
        }
        // ---- whoever is flat does not say that they have six sides, and whoever is a cube does not say that they have two
        for id in ids.iter().copied() {
            for q in [How::Slab, How::Cube, How::Crumple] {
                press(&mut s, id, Some(q), false);
                let v: std::collections::HashSet<String> = (0..120).filter_map(|_| cubed(&s, id, &mut r)).collect();
                let c = s.p(id).droid.as_ref().expect("made").class();
                let of = |own: Lines, any: Lines| own.iter().filter(|l| v.contains(**l)).count() + any.iter().filter(|l| as_put_by(c, l).is_some_and(|l| v.contains(&l))).count();
                let (flat, square) = (of(FLAT_BY[c as usize], &FLAT), of(CUBED[c as usize], &SQUARE));
                assert_eq!((flat > 0, square > 0, v.is_empty()), (q == How::Slab, q == How::Cube, false), "{q:?}: {v:?}");
            }
            press(&mut s, id, Some(How::Cube), true);
            assert!((0..20).filter_map(|_| cubed(&s, id, &mut r)).all(|l| ON_TOP[s.p(id).droid.as_ref().expect("made").class() as usize].contains(&l.as_str())), "whoever has their head out sees where they are");
            press(&mut s, id, None, false);
        }
        // ---- and at the counter, before all that
        for id in &ids {
            for like in [-0.9, 0.9] {
                for back in [-0.9, 0.9] {
                    let p = s.p_mut(*id);
                    p.droid.as_deref_mut().expect("made").on = back > 0.0 || like > 0.0;
                    p.tie_mut(owner, now).like = back;
                    let t = s.p_mut(owner).tie_mut(*id, now);
                    (t.like, t.known) = (like, 0.9);
                    let on = s.p(*id).wakeful();
                    for _ in 0..12 {
                        let (a, b) = hands_over(&s, owner, *id, &mut r).expect("somebody says something");
                        check(&a, true, "the owner");
                        assert_eq!(b.is_some(), on, "{a}");
                        if let Some(b) = b { check(&b, false, "and theirs") }
                    }
                }
            }
            assert!(hands_over(&s, *id, ids[0], &mut r).is_none(), "nobody who was made has the papers for anybody");
        }
        assert!(pleads(&s, owner, Touch::Taken, &mut r).is_none());
    }

    /// Every way in which each of the machines may go about it, with somebody in it, from the first beat to the last: they have something to say to every one of those that they
    /// feel, and hardly ever the same twice within half a minute; and nothing that is meant for one of them is never asked for.
    #[test]
    fn each_of_the_machines_is_answered() {
        let mut s = world(5);
        let ids: Vec<Id> = Class::ALL.into_iter().map(|c| one(&mut s, c)).collect();
        let whole: Vec<Droid> = ids.iter().map(|i| *s.p(*i).droid.clone().expect("made")).collect();
        let mut r = Rng::new(11);
        let mut used = vec![0u32; THERE.len()];
        let (mut n, mut twice) = (0, 0);
        for g in rig::all().filter(|g| MACHINES.contains(&g.kind)) {
            for (way, _) in g.ways.iter().enumerate() {
                for (k, id) in ids.iter().copied().enumerate() {
                    for state in 0..3 {
                        // ---- all of them; only the head; somebody who has been through the press
                        let mut d = whole[k].clone();
                        if state == 1 { d.take(Seat::Torso); }
                        s.p_mut(id).droid = Some(Box::new(d));
                        press(&mut s, id, (state == 2).then_some(How::Cube), false);
                        let cargo = match state { 0 => rig::cargo(s.p(id).droid.as_ref().expect("made"), 0.4), 1 => rig::Cargo { soul: true, awake: true, fear: 0.4, ..rig::Cargo::only_head() }, _ => rig::Cargo { sort: rig::Sort::Cube, soul: true, awake: true, ..rig::Cargo::only_head() } };
                        let beats = (g.ways[way].plan)(&cargo, &mut r);
                        let mut said: HashMap<String, usize> = HashMap::new();
                        for (i, b) in beats.iter().enumerate() {
                            // (what the beat before this one has done to them, as `mill::flow` does it)
                            let d = s.p_mut(id).droid.as_deref_mut().expect("made");
                            match i.checked_sub(1).map(|i| beats[i].does) {
                                Some(Does::Takes(Seat::Head, _)) => { d.take(Seat::Torso); }
                                Some(Does::Takes(q, _)) => { d.take(q); }
                                Some(Does::Bites) => if let Some(q) = [Seat::LegL, Seat::LegR, Seat::ArmR, Seat::ArmL].into_iter().find(|q| d.has(*q)) { d.take(q); },
                                Some(Does::Cubes) => press(&mut s, id, Some(How::Cube), g.kind == p::BOX_PRESS && way == 1),
                                Some(Does::Flattens) => press(&mut s, id, Some(How::Slab), false),
                                _ => {}
                            }
                            let t = (g.feels)(b);
                            if t == Touch::Nothing { continue }
                            let times = beats[..i].iter().filter(|b| std::mem::discriminant(&(g.feels)(b)) == std::mem::discriminant(&t)).count();
                            let w = Within { kind: g.kind, st: 3 + k as u8, way: way as u8, i, n: beats.len(), times };
                            let what = format!("{} ({}), at {i} of {}: {t:?}", g.calls, g.ways[way].calls, beats.len());
                            let h = Hung::new(&s, id, t).expect("somebody who was made");
                            THERE.iter().enumerate().filter(|(_, q)| q.at(g.kind) && (q.to)(t) && (q.so)(&h, &w)).for_each(|(j, _)| used[j] += 1);
                            let Some(l) = says_to(&s, id, t, &w, &mut r) else { panic!("{what}: a {} has nothing to say", s.p(id).sort()) };
                            check(&l, false, &what);
                            assert!(s.p(id).droid.as_ref().is_some_and(|d| how(d).is_none()) || !matches!(l.as_str(), "There is no need for that. I can stand." | "I can walk. Say where."), "{what}: {l}");
                            n += 1;
                            if said.insert(l, i).is_some_and(|j| i - j < 8) { twice += 1 }
                            for whom in ids.iter().filter(|w| **w != id) {
                                if let Some(l) = sees_there(&s, *whom, id, t, &w, &mut r) { check(&l, false, &what) }
                            }
                        }
                    }
                }
            }
        }
        eprintln!("{n} beats answered, {twice} of them with what had been said just before");
        // (somebody who hangs under the hammer for the eighth time may repeat themselves. That is a minute later)
        assert!(twice * 40 < n, "{twice} of {n}");
        for (q, n) in THERE.iter().zip(&used) {
            let of: Vec<Touch> = touches().into_iter().filter(|t| (q.to)(*t)).collect();
            assert!(*n > 0, "nobody is ever in {} for that: {of:?}: {}", at_what(q.kinds), q.says[0][0]);
        }
    }
    const MACHINES: [u16; 22] = [
        p::HANGER, p::VALET, p::HOSE_CAGE, p::ASSAYER, p::WEIGH_CRADLE, p::SPREAD, p::CROWN_LIFT, p::WINDER, p::BOX_PRESS, p::STACKER, p::HAMMER, p::JAW, p::TEETH, p::CRUCIBLE, p::QUENCH, p::SUMP, p::CHOIR, p::PICKER, p::STITCHER, p::MAGNET, p::CASTER, p::LADLE,
    ];

    /// Each of the ten has something to say to everything, whatever it has been told and if it has been told nothing; in its own way, and no gap in it.
    #[test]
    fn the_ten_of_them() {
        let mut r = Rng::new(3);
        let full = Fill { name: Some("Wilhelmina".into()), part: Some("right arm".into()), price: Some("487".into()), years: Some(11), last: Some("Is it broken? Oh, let it be broken!".into()), n: Some(12) };
        for m in CREW {
            let mut all = std::collections::HashSet::new();
            for g in Gloat::ALL {
                for f in [&full, &Fill::default()] {
                    for _ in 0..60 {
                        let l = gloats(g, m, &mut r, f).unwrap_or_else(|| panic!("{m} has nothing to say to {g:?}"));
                        check(&l, false, &format!("{m}, {g:?}"));
                        // (it says what others have said, and never anything else)
                        assert!(m != "ditto" || l.starts_with('\'') && l.ends_with('\''), "{l}");
                        assert!(m != "forty" || !l.contains("Wilhelmina"), "it has never used a name: {l}");
                        assert!(m != "pestle" || l.contains('\'') || l.split_whitespace().count() <= 18, "that is a speech: {l}");
                        all.insert(l);
                    }
                }
            }
            assert!(all.len() > 110, "{m}: {}", all.len());
            assert!(m != "ditto" || all.contains("'Is it broken? Oh, let it be broken!'"));
            assert!(matches!(m, "ditto") || all.iter().any(|l| l.to_lowercase().contains("four hundred and eighty-seven")) && all.iter().any(|l| l.to_lowercase().contains("eleven years")), "{m}");
        }
        // (and they are called here what they are called in their books, or they would have nothing to say)
        let mut names = [CREW, crate::droid::crew::CREW.map(|c| c.0)];
        names.iter_mut().for_each(|n| n.sort());
        assert_eq!(names[0], names[1]);
        // (one that is as long as anybody ever says is not put into a sentence that is longer)
        let long = Fill { last: Some("Oh dear. ".repeat(18).trim().into()), ..Fill::default() };
        for m in CREW { for g in Gloat::ALL { for _ in 0..20 { check(&gloats(g, m, &mut r, &long).expect("something"), false, m) } } }
    }

    /// Whoever counts there counts to the last one.
    #[test]
    fn nobody_rounds_anything() {
        let v: Vec<String> = [1, 23, 100, 104, 213, 1000, 1013, 1850, 9011, 12_500].map(exactly).into();
        assert_eq!(v, ["one", "twenty-three", "a hundred", "a hundred and four", "two hundred and thirteen", "a thousand", "a thousand and thirteen", "a thousand eight hundred and fifty", "nine thousand and eleven", "twelve thousand five hundred"]);
        let f = Fill { n: Some(1), years: Some(1), price: Some("no more than they had to".into()), ..Fill::default() };
        assert_eq!((f.word("n"), f.word("more"), f.word("less"), f.word("years"), f.word("name")), (Some("one".into()), Some("two".into()), None, None, None));
        assert_eq!(f.word("price"), f.price);
        // (and what was not a sentence nobody has said)
        assert_eq!(["the jaw", "Oh."].map(|l| Fill { last: Some(l.into()), ..Fill::default() }.word("last")), [None, Some("Oh.".into())]);
    }

    /// They all have something to say to one another, one way about or the other; and the one who only quotes only quotes.
    #[test]
    fn they_know_each_other() {
        let mut r = Rng::new(4);
        for (i, a) in CREW.iter().enumerate() {
            assert!(between(a, a, &mut r).is_none());
            for b in &CREW[i + 1..] {
                let v: Vec<(&str, &str, (String, String))> = [(*a, *b), (*b, *a)].into_iter().filter_map(|(a, b)| Some((a, b, between(a, b, &mut r)?))).collect();
                assert!(!v.is_empty(), "{a} and {b} do not speak");
                for (a, b, (x, y)) in v {
                    for (who, l) in [(a, x), (b, y)] {
                        check(&l, false, who);
                        assert!(who != "ditto" || l.starts_with('\'') && l.ends_with('\''), "{l}");
                    }
                }
            }
        }
        assert!(BETWEEN.len() >= 45);
    }

    /// Whoever stands behind the counter is polite, and says a name only if there is one.
    #[test]
    fn upstairs() {
        let mut r = Rng::new(5);
        for bringing in [true, false] {
            for name in [None, Some("Clementine")] {
                let v: std::collections::HashSet<String> = (0..400).map(|_| counter(&mut r, bringing, name)).collect();
                v.iter().for_each(|l| check(l, true, "behind the counter"));
                assert_eq!(v.iter().any(|l| l.contains("Clementine")), name.is_some());
                assert!(v.len() >= if bringing { 20 } else { 12 });
            }
        }
    }
}
