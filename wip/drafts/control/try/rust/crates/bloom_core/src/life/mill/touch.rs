//! What somebody can do in a works with what goes past them, hangs on a wall or lies on a stack, with nothing but their own two hands.
//!
//! Whoever hangs in a frame is let down (`loose.rs`), and whoever is only a head, or a block, is carried off like any other (`berth.rs`): the frame goes on without them, and it is written down that
//! they are missing. What is nobody is taken by the same rule (`Stage::takes_from_the_works`): an arm off a belt, a leg off the washing line, a basket with somebody's coat in it. And all of it can be
//! put back, or put there in the first place: a head in a cup that goes by empty, an arm between the others, whoever has nothing to stand on into an empty frame. The house does not ask who that was.
//! It reads the zinc, and there is a number on that.
//!
//! What one points at is known to whoever draws it, for by now it has swung to one side (`works_hand.rs` in the bridge); it goes by its docket from there on. What it says on the docket is all that
//! anybody can know who looks at it ([`Stage::on_the_plate`]).

use super::desk::what_is_left;
use super::talk::{pick, Known};
use super::victims::{is_flat, manner};
use super::{key, place_of, Bulk, Cargo, Id, It, Mill, Place, Ware, BUILT, GATE};
use crate::droid::{Berth, Seat};
use crate::life::hands::{Then, Verb};
use crate::life::item::Stack;
use crate::life::person::PLAYER;
use crate::life::stage::{Event, Stage};
use crate::rng::{hash, Rng};
use bloom_mill::flow::{End, Graph, Kind, Tok, Tr, Um, Where};
use bloom_mill::score::Voice;
use bloom_mill::station::{self, Line, Temper};
use bloom_mill::works::{Docket, Letter, What, TRAY};
use glam::Vec3;

/// What one reads off something that one has before one there, and what can be done with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Touch {
    pub name: String,
    pub sub: String,
    pub verbs: Vec<Verb>,
    /// what it would be in one's bag, for whoever draws a card of it
    pub stack: Option<Stack>,
}
/// Somewhere in a works where one could let go of something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum There {
    /// on a way, so many metres along it as it has been laid
    On(Tr, f32),
    /// in the frame that wears this docket
    Frame(Tok),
    /// on the n-th of the pegs
    Peg(u16),
}

macro_rules! lines {
    ($($name:ident: $v:ident { $($about:literal { $($t:ident $($l:literal)+;)+ })+ })+) => {
        $(static $name: &[Line] = &[$($($(Line { who: Voice::$v, about: $about, temper: Temper::$t, text: $l },)+)+)+];)+
    };
}
lines! {
// ---- whoever hangs on the Line, to somebody who has just been taken up by it with their coat on
HUNG: Victim {
    "beside" {
        Any "You've still got your coat on. They always have the coat first." "You weren't on the plate. I'd have heard them call you." "Don't pull. It's the pulling that shuts it.";
        Pleads "Tell them there's been a mistake. They might listen to you. Say that there were two mistakes." "You can get down. I can see that you can. Take me with you. Take my hand, only my hand, and hold on to it.";
        Bargains "I can tell you where that hook opens. I'll tell you, if you open mine." "There's a hook on mine that doesn't lock. We might change.";
        Fights "Kick! It swings. If it swings far enough it lets go. Mine didn't.";
        Talks "It's quite comfortable, once one has stopped waiting to be put down." "One sees a good deal of the house like this. That's the bath there. That one isn't the bath." "One gets used to the draught.";
        Warns "Get off before the edge. There's nothing under one after that. It's a long way, and then there's the fire." "Not at the corner. It shuts tighter at the corner.";
        Proud "One keeps one's chin up. It looks better, and the hook sits better." "You'll excuse my not getting down.";
        Numb "Oh. Another one." "It goes round. That's all. It goes round.";
    }
}
// ---- and whoever has the say there
FLOOR: Staff {
    "beside" {
        Exact "There is one on the Line without a number. Will the one without a number please get down." "That is not a ride. There is a board about it on every floor.";
        Fond "Oh, look at that one. Look at its face. They do look so surprised.";
        Sour "Get down off that. If it takes you to the wheel I've got to write it up.";
        Soft "Let go! Now, while it's over the grating! Let go!";
        Keen "Can they stay on? Can we see what they weigh?";
    }
}
}

/// The letter on somebody's zinc, and what it means there.
fn lettered(d: &Docket) -> String {
    match d.letter { Letter::None => "no letter yet".into(), l => format!("{}, {}", l.letter(), l.means()) }
}
/// So much of it, as anybody would say it.
fn weighs(kg: f32) -> String {
    if kg >= 10.0 { format!("{:.0} kg", kg) } else { format!("{:.1} kg", kg) }
}

impl Mill {
    /// Where something would go on a way that somebody lays there: as near to that place as the others leave room, micrometres of the way's own. None: they lie too close.
    fn gap_near(&self, g: &Graph, t: Tr, at: Um) -> Option<Um> {
        let w = &g.ways[t as usize];
        let q = &self.works.flow.lanes[t as usize].q;
        // (a hand's breadth less than what the belt would leave between them: it is a hand that does it)
        let far = w.pitch / 10 * 9;
        let free = |x: Um| q.iter().all(|o| o.1.abs_diff(x) >= far);
        let most = w.um.saturating_sub(w.pitch / 4);
        let at = at.min(most);
        (0..=14u32).flat_map(|k| { let by = k * (w.pitch / 10); [at.checked_sub(by), at.checked_add(by).filter(|x| *x <= most)] }).flatten().find(|x| free(*x))
    }
}

impl Stage {
    /// What it says on the zinc that somebody wears who is in a works, and what one sees of them besides: their number, their letter, how they are. Nothing, of whoever is not in one.
    pub fn on_the_plate(&self, id: Id) -> Option<String> {
        let d = self.soc.p(id).droid.as_deref()?;
        let (k, tok) = d.berth.line()?;
        let l = place_of(k);
        let m = self.soc.works.mills.at(l)?;
        if tok == GATE { return Some(format!("waits for the scales; {}", what_is_left(d))); }
        if tok >= BUILT {
            let g = self.soc.works.mills.plans.get(&l)?;
            let name = station::by_id(g.posts.get((tok & 0xFF) as usize)?.make)?.name;
            return Some(format!("bolted into {name}, and runs it"));
        }
        let t = m.works.flow.get(tok)?;
        let c = &t.c.docket;
        let is = format!("{}{}", what_is_left(d), if is_flat(d) { ", pressed" } else { "" });
        let with = if let It::Pair(_, o) = t.c.it { format!(", with {} in the same block", self.soc.p(o).given) } else { String::new() };
        Some(format!("lot {}: {}; {is}{with}", c.lot, lettered(c)))
    }
    /// The same of something there that is nobody, under such a docket: what it is, whose it was, what one could do with it. None: it is not there any more, or it is somebody.
    pub fn of_the_works(&self, l: Place, tok: Tok) -> Option<Touch> {
        // (the front of a machine that one can stand to: `control.rs`)
        if tok >= super::control::FRONT { return self.the_front_of(l, tok); }
        let m = self.soc.works.mills.at(l)?;
        let g = self.soc.works.mills.plans.get(&l)?;
        let t = m.works.flow.get(tok)?;
        let c = &t.c.docket;
        let given = |lot: u32| m.lots.iter().rev().find(|t| t.no == lot && lot != 0).map(|t| t.name.clone()).filter(|n| !n.is_empty());
        let whose = |lot: u32| match (lot, given(lot)) { (0, _) => "no number on it".to_string(), (n, None) => format!("lot {n}"), (n, Some(w)) => format!("lot {n}: it was {w}'s") };
        // (what a machine has hold of one can look at, and that is all, unless it stands)
        let held = matches!(t.at, Where::In(s) if m.works.flow.runs(g, s as usize));
        let take = |v: Vec<Verb>| if held { vec![] } else { v };
        Some(match &t.c.it {
            It::Soul(_) | It::Pair(..) => return None,
            // (whoever looks on is somebody, and one speaks to them; and if there is nobody it is a table with something on it)
            It::Work(w) => { if w.who != 0 { return None; } Touch { name: format!("{}, half made", super::wishes::a(&c.how)), sub: whose(c.lot), verbs: vec![], stack: None } }
            It::Part(x) => {
                let (lot, _) = self.soc.whose_limb_it_was(l, x);
                let small = x.seat() != Seat::Torso || x.pressed.is_some();
                Touch { name: x.label(), sub: whose(if lot != 0 { lot } else { c.lot }), verbs: take(if small || !c.framed { vec![Verb::Take] } else { vec![] }), stack: Some(Stack::part(*x)) }
            }
            It::Block(v) => Touch { name: "cube".into(), sub: format!("{}; {} of nobody in particular", weighs(c.grams as f32 / 1000.0), if v.len() == 1 { "one piece".into() } else { format!("{} pieces", v.len()) }), verbs: vec![], stack: None },
            It::Load(b) => Touch {
                name: match b.of { Bulk::Metal if b.hot => "metal, running".into(), Bulk::Metal => "scrap".into(), o => o.name().to_string() },
                sub: format!("{}; {}", weighs(b.grams as f32 / 1000.0), match b.lots.as_slice() { [] => "nobody in it".to_string(), [a] => format!("lot {a} is in it"), [a, b] => format!("lots {a} and {b} are in it"), v => format!("{} lots are in it, {} among them", v.len(), v[v.len() - 1]) }),
                verbs: vec![], stack: None,
            },
            It::Ware(w) => {
                let v = super::shop::as_goods(w);
                // (one thing is called what it is. A heap of them is somebody's)
                let one = if let Ware::Goods(v) = w { v.first().filter(|_| v.len() == 1) } else { None };
                let name = match w {
                    Ware::Goods(_) if one.is_some() => one.map_or(String::new(), |s| if s.n > 1 || s.text.is_some() { super::belongings::a(s) } else { s.name() }),
                    Ware::Goods(_) => given(c.lot).map_or("somebody's things".to_string(), |n| format!("{n}'s things")),
                    Ware::Likeness { name, .. } => format!("{name}, in iron"), Ware::Reel { name, .. } => format!("a reel of {name}"), Ware::Voice { name, .. } => format!("{name}'s voice"),
                    Ware::Grafted { who, .. } => format!("{}, potted", self.soc.p(*who).given),
                    Ware::Made { no, .. } => self.soc.page(*no).map_or("something".into(), |w| format!("{}{}", super::wishes::a(&w.kind), if w.plate.is_empty() { String::new() } else { format!(": {}", w.plate) })),
                    Ware::Weighed(b) => b.of.name().to_string(),
                    _ => v.first().map_or("iron".into(), |s| s.name()),
                };
                let sub = match w { Ware::Goods(_) if one.is_some() => whose(c.lot), Ware::Goods(v) if !v.is_empty() => format!("lot {}: {}", c.lot, crate::droid::list(&v.iter().take(4).map(|s| s.name()).collect::<Vec<_>>())), Ware::Goods(_) => format!("lot {}: nothing in the pockets", c.lot), _ => whose(c.lot) };
                Touch { name, sub, verbs: take(if v.is_empty() { vec![] } else { vec![Verb::Take] }), stack: v.first().cloned() }
            }
            It::Frame => {
                let to = t.to.and_then(|s| g.posts.get(s as usize)).map(|p| p.id);
                Touch { name: "empty frame".into(), sub: match to { Some("hang") => "on its way back to the wheel".into(), Some(_) => "it has been sent for".into(), None => "its hooks stand open".into() }, verbs: if matches!(t.at, Where::On(_)) { vec![Verb::Cling] } else { vec![] }, stack: None }
            }
        })
    }

    /// It is in one's hand now. (Somebody's things go into the bag as they are.) What is said about it, if anything is.
    pub fn takes_it_there(&mut self, l: Place, tok: Tok) -> Then {
        if let Some(t) = self.stands_to_the_front(l, tok) { return t; }
        let things = self.soc.works.mills.at(l).and_then(|m| m.works.flow.get(tok)).map_or(0, |t| if let It::Ware(Ware::Goods(v)) = &t.c.it { v.len() } else { 0 });
        let of = self.of_the_works(l, tok);
        match self.into_the_hand(|st| st.takes_from_the_works(l, tok)) {
            Ok(_) if things == 1 => Then::Say(of.map_or(String::new(), |t| format!("{}. It is in your bag now.", crate::life::handle::capital(&t.sub)))),
            Ok(_) if things > 1 => Then::Say(format!("It is in your bag now: {}.", of.map(|t| t.sub).unwrap_or_default())),
            Ok(_) => Then::Nothing,
            Err(e) => Then::Say(e),
        }
    }

    /// Whatever is in one's hand that is no piece of anybody.
    fn thing_in_hand(&self) -> Option<&Stack> {
        self.soc.p(PLAYER).bag.slots.get(self.you.slot)?.as_ref().filter(|s| s.lump.is_none() && !s.locked())
    }
    /// Is there anything in one's hand of which a works would know what to do with it?
    pub fn has_something_for_it(&self) -> bool {
        self.part_in_hand().is_some() || self.thing_in_hand().is_some()
    }
    /// Of all the ways there are there is one on which there lies what has been taken off people; and on that one may lay what one likes. It is looked at like all the rest.
    fn would_lie_there(&self, l: Place, at: There) -> Option<Result<&'static str, String>> {
        let There::On(t, s) = at else { return None };
        self.thing_in_hand()?;
        let (m, g) = (self.soc.works.mills.at(l)?, self.soc.works.mills.plans.get(&l)?);
        if g.ways.get(t as usize)?.id != TRAY { return None; }
        if !m.works.flow.room(g, t) || m.gap_near(g, t, um_of(g, m.house, t, s)).is_none() { return Some(Err("There is no room on it.".into())); }
        Some(Ok("Put it on the belt"))
    }
    /// And there it lies, without a number.
    fn lies_there_now(&mut self, l: Place, g: &Graph, at: There) -> Result<(), String> {
        let There::On(t, s) = at else { return Err("Not there.".into()) };
        let slot = self.you.slot;
        let x = self.thing_in_hand().cloned().ok_or("There is nothing in your hand.")?;
        let mut d = Docket { what: What::Ware, grams: (x.mass() * 1000.0).max(1.0) as u32, ..Docket::default() };
        d.goes = self.soc.is_bound_for(l, 0, &d, &x);
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        let Some(um) = m.gap_near(g, t, um_of(g, m.house, t, s)) else { return Err("There is no room on it.".into()) };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        let tok = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it: It::Ware(Ware::Goods(vec![x])) });
        m.works.flow.put_at(tok, t, um);
        let pos = self.soc.where_on_the_line(key(l), tok).map_or(self.you.hand, |p| p.0);
        self.me().bag.slots[slot] = None;
        self.events.push(Event::Sound { name: "tick", at: pos, loud: 0.5 });
        Ok(())
    }

    /// What would become of whatever is in one's hand if one let go of it there: what the key for it says. Err: why it will not do. Nothing, if nobody would think of it.
    pub fn would_go_there(&self, l: Place, at: There) -> Option<Result<&'static str, String>> {
        let Some(x) = self.part_in_hand().copied() else { return self.would_lie_there(l, at) };
        let who = x.limb.soul;
        let m = self.soc.works.mills.at(l)?;
        let g = self.soc.works.mills.plans.get(&l)?;
        let f = &m.works.flow;
        let no = |t: String| Some(Err(t));
        let d = if who != 0 { self.soc.p(who).droid.as_deref() } else { None };
        match at {
            There::Peg(n) => {
                if who != 0 || !Seat::LIMBS.contains(&x.seat()) { return None; }
                if x.pressed.is_some() { return no("There is nothing left of it that a hook would go through.".into()); }
                let s = g.find("pegs")?;
                if f.kept(s).any(|k| k.0 == n) { return no("Something hangs there already.".into()); }
                Some(Ok("Hang it up"))
            }
            There::Frame(t) => {
                if !f.get(t).is_some_and(|q| matches!(q.c.it, It::Frame) && matches!(q.at, Where::On(w) if g.ways[w as usize].kind == Kind::Rail)) { return None; }
                match d {
                    Some(d) if d.pressed.is_some() => no(format!("{} has nothing any more that a hook could go under.", self.soc.p(who).given)),
                    Some(d) if d.torso.is_some() => Some(Ok("Hang them in it")),
                    Some(_) => None,
                    None if x.seat() == Seat::Torso && x.pressed.is_none() => Some(Ok("Hang it in there")),
                    None => None,
                }
            }
            There::On(t, s) => {
                let w = g.ways.get(t as usize)?;
                let it = if who != 0 { It::Soul(who) } else { It::Part(x) };
                let flat = x.pressed.is_some() || d.is_some_and(|d| d.pressed.is_some());
                let mut k = Docket { what: if flat { What::Cube } else { What::Frame }, ..Docket::default() };
                self.soc.reads_the_scales(&it, &mut k);
                let (head, limb) = (k.what == What::Head && who != 0, k.what == What::Limb);
                let text = match w.kind {
                    Kind::Cups if head => "Put them in the cup",
                    Kind::Belt | Kind::Line if limb || k.what == What::Cube || k.what == What::Trunk => if w.kind == Kind::Line { "Peg it up" } else { "Put it on the belt" },
                    _ => return None,
                };
                if w.kind == Kind::Line && !limb { return None; }
                // (it is taken somewhere from there. What nobody at the end of it would know what to do with is not put on it)
                let ends = matches!(w.to, End::At(s) if matches!((g.posts[s as usize].id, k.what), ("pegs" | "store" | "scullery", What::Limb) | ("stacker", What::Cube)));
                if !ends && !m.works.next_for(&k).into_iter().filter_map(|s| g.find(s)).any(|s| g.gets(t, s)) { return None; }
                if !f.room(g, t) || m.gap_near(g, t, um_of(g, m.house, t, s)).is_none() { return no("There is no room on it.".into()); }
                Some(Ok(text))
            }
        }
    }
    /// And there it goes.
    pub fn lets_go_there(&mut self, l: Place, at: There) -> Result<(), String> {
        match self.would_go_there(l, at) { Some(Ok(_)) => {} Some(Err(e)) => return Err(e), None => return Err("Not there.".into()) }
        let Some(g) = self.soc.works.mills.plans.get(&l).cloned() else { return Err("There is no works here.".into()) };
        if self.part_in_hand().is_none() { return self.lies_there_now(l, &g, at); }
        let (slot, x) = (self.you.slot, *self.part_in_hand().ok_or("There is nothing in your hand.")?);
        let who = x.limb.soul;
        // ---- a number, if there is none on it yet
        let lot = if who != 0 {
            let had = self.soc.works.mills.at(l).and_then(|m| m.page_of(who)).map(|t| t.no);
            had.unwrap_or_else(|| self.soc.opens_a_page(l, who, PLAYER, "was hung there by hand", 0.0))
        } else { self.soc.whose_limb_it_was(l, &x).0 };
        // (whoever is somebody's all the same is left alone by the house, and goes round until they are fetched)
        let theirs = who != 0 && self.soc.p(who).droid.as_deref().is_some_and(|d| d.owner != 0);
        let flat = x.pressed.is_some() || who != 0 && self.soc.p(who).droid.as_deref().is_some_and(is_flat);
        let it = if who != 0 { It::Soul(who) } else { It::Part(x) };
        let mut d = Docket { what: if flat { What::Cube } else { What::Frame }, lot, letter: if theirs { Letter::K } else { Letter::None }, begun: true, ..Docket::default() };
        self.soc.reads_the_scales(&it, &mut d);
        for c in match d.what { What::Head => &["strip", "sorter", "header"][..], What::Cube => &["strip", "sorter", "cuber"], What::Limb => &["undoer"], _ => &["strip"] } { d.clip(c); }
        if d.letter == Letter::None { d.letter = match d.what { What::Head => Letter::H, What::Cube => Letter::C, What::Limb => Letter::None, _ => Letter::B }; }
        let Some(m) = self.soc.works.mills.at_mut(l) else { return Err("There is no works here.".into()) };
        (d.since, d.looked) = (m.works.flow.now, m.works.flow.now);
        // ---- and on it is
        let tok = match at {
            There::Frame(t) => {
                (d.framed, d.begun) = (true, false);
                let q = m.works.flow.tok_mut(t);
                (q.c, q.to) = (Cargo { docket: d, it }, None);
                t
            }
            There::Peg(n) => {
                let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
                m.works.keep(g.st("pegs"), t, Some(n));
                t
            }
            There::On(w, s) => {
                let Some(um) = m.gap_near(&g, w, um_of(&g, m.house, w, s)) else { return Err("There is no room on it.".into()) };
                let t = m.works.flow.add(Where::Floor, None, Cargo { docket: d, it });
                m.works.flow.put_at(t, w, um);
                t
            }
        };
        // ---- out of one's hands
        let pos = self.soc.where_on_the_line(key(l), tok).map_or(self.you.hand, |p| p.0);
        if who != 0 {
            self.soc.ticket_gone(PLAYER, who);
            if let Some(b) = self.soc.p_mut(who).droid.as_deref_mut() { if !theirs { (b.owner, b.firm, b.price) = (0, Some(l), None); } }
            self.put_android(who, Berth::Line(key(l), tok), pos);
            self.on_stage(who);
            let q = self.soc.p_mut(who);
            q.follows = 0;
            q.mood.add("fear", 0.4);
            let now = self.soc.clock.t;
            let t = self.soc.p_mut(who).tie_mut(PLAYER, now);
            (t.like, t.trust, t.fear) = ((t.like - 0.35).max(-1.0), (t.trust - 0.5).max(-1.0), (t.fear + 0.3).min(1.0));
            self.soc.may_say(l, Voice::Victim, "caught", who, PLAYER, 600);
        } else {
            self.me().bag.slots[slot] = None;
        }
        self.events.push(Event::Sound { name: match at { There::On(..) => "tick", _ => "chain" }, at: pos, loud: 0.6 });
        Ok(())
    }
}
impl Stage {
    /// One hangs on the Line oneself, with one's coat on. Whoever hangs beside one has something to say to that, and so has whoever works on that floor and sees it.
    pub fn hangs_there_oneself(&mut self, l: Place) {
        let you = self.you.pos + Vec3::Y * self.you.tall.max(1.2) * 0.5;
        let Some(m) = self.soc.works.mills.at(l) else { return };
        let mut r = Rng::new(hash(self.soc.seed, &[m.works.flow.now as i64, 0xBE51DE]));
        let far = |i: Id| self.get(i).map_or(99.0, |a| (a.pos - you).length());
        let hangs = |i: Id| self.soc.p(i).wakeful() && self.soc.p(i).droid.as_deref().is_some_and(|d| d.berth.line().is_some_and(|b| b.1 < GATE));
        let near = m.souls().map(|s| s.1).filter(|i| hangs(*i) && far(*i) < 6.5).min_by(|a, b| far(*a).total_cmp(&far(*b)));
        let hand = m.crew.iter().map(|h| (h.id, h.ways.bent)).filter(|h| self.soc.p(h.0).wakeful() && far(h.0) < 11.0).min_by(|a, b| far(a.0).total_cmp(&far(b.0)));
        let k = Known::new();
        let ear = &self.soc.works.mills.ear;
        let one = near.and_then(|i| Some((i, pick(&[HUNG], Voice::Victim, "beside", manner(self.soc.p(i), m.inside(i)), &k, &|t| ear.had(t), &mut r)?)));
        let two = hand.and_then(|(i, b)| Some((i, pick(&[FLOOR], Voice::Staff, "beside", b.temper(), &k, &|t| ear.had(t), &mut r)?)));
        for (i, t) in one.into_iter().chain(two) {
            self.soc.works.mills.ear.keep(&t);
            self.says_there(i, PLAYER, t, 0.5);
        }
    }
}
/// So many metres along a way as the house has laid it, in the way's own micrometres.
fn um_of(g: &Graph, house: u8, t: Tr, s: f32) -> Um {
    let w = &g.ways[t as usize];
    let long = crate::civ::own::mill::layout(house).ways.get(t as usize).map_or(1.0, |c| c.track.long()).max(0.01);
    ((s / long).clamp(0.0, 1.0) as f64 * w.um as f64) as Um
}
