//! What the player can say there: to whoever hangs on the Line, to whoever has the lever, over the two counters, and afterwards to somebody at the other end of the town for whom there
//! is a word.
//!
//! These stand among everything else that one can say to somebody (`talk::Ask::Mill`), when there is a reason for them, and what comes of them is done by the same functions by which it is
//! done for anybody.

use super::crew::Mercy;
use super::desk::{pronouns, Found, Still, Ticks, Why, BOARD};
use super::talk::{listed, pick, times, Known};
use super::taste::Bent;
use super::victims::{manner, Word};
use super::words::{AFTER, CREW, HANGING, OWNERS, SORTED};
use super::{Id, Place};
use crate::civ::arch::RECYCLER;
use crate::droid::Berth;
use crate::life::person::{Memory, Role, PLAYER};
use crate::life::society::Society;
use crate::life::talk::{Ask, Choice, Parley};
use crate::rng::Rng;
use bloom_mill::score::Voice;
use bloom_mill::station::Temper;
use serde::{Deserialize, Serialize};

/// One of those things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Say {
    // ---- to whoever hangs there
    /// is there somebody who ought to know?
    Told,
    /// what is it that you know?
    Know,
    /// where are they taking you?
    Next,
    /// who else is here?
    Others,
    /// I'll get you out
    Out,
    // ---- to whoever has been in there, and has come out
    Been,
    // ---- to whoever works there
    Asked(Id),
    /// let that one be; and with something in one's hand
    Spare,
    Five,
    Like,
    Door,
    // ---- over the counter
    Board,
    After(Id),
    Back(Id),
    Object(Id),
    /// give one up: as it is, or off, before the fire
    Give(Id),
    GiveOff(Id),
    // ---- to somebody for whom there is a word
    Word(Id),
    /// what has become of what they had with them? To him who has had it before him, and over the counter
    Things(Id),
}
/// What it costs to have somebody look the other way.
const FIVE: f32 = 5.0;

impl Society {
    /// Those whom the player might ask after in a house: whoever is theirs, or was, or is somebody to them, and has a page in the ledger there.
    pub fn whom_one_asks_after(&self, l: Place) -> Vec<Id> {
        let me = self.p(PLAYER);
        let Some(m) = self.works.mills.at(l) else { return vec![] };
        let mut v: Vec<(f32, Id)> = vec![];
        for t in m.lots.iter().rev().filter(|t| t.who != 0) {
            if v.iter().any(|x| x.1 == t.who) { continue; }
            let q = self.p(t.who);
            let tie = me.tie(t.who);
            let w = tie.map_or(0.0, |t| t.known + t.like) + if t.by == PLAYER { 1.0 } else { 0.0 } + if q.favourite { 2.0 } else { 0.0 } + if q.tie(PLAYER).is_some_and(|t| t.known > 0.25) { 0.6 } else { 0.0 };
            if w > 0.3 { v.push((w, t.who)); }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        v.into_iter().take(3).map(|x| x.1).collect()
    }
    /// Which counter somebody stands behind, if it is one of the two up there: the house, and is it the one with the scales? (Where that cannot be said, the first of them has the scales.)
    pub(in crate::life) fn keeps_a_counter(&self, id: Id) -> Option<(Place, bool)> {
        let q = self.p(id);
        let w = q.post.filter(|_| !q.made() && q.role == Role::Keeper)?;
        let l = (w.town, w.lot);
        if self.arch(l) != RECYCLER { return None; }
        // (by where their counter stands: beside the scales, or in the shop next door)
        let lot = self.land.towns.get(l.0 as usize)?.lots.get(l.1 as usize)?;
        let house = crate::civ::own::mill::numbers::house(self.works.mills.at(l).map_or(0, |m| m.house));
        if let Some(at) = self.spot(l, w.spot).map(|s| crate::civ::own::mill::in_the_world(&lot.stand).inverse().transform_point3(glam::Vec3::from(s.at))) {
            let within = |q: (i32, i32, i32, i32)| at.x >= q.0 as f32 && at.x <= q.2 as f32 + 1.0 && at.z >= q.1 as f32 && at.z <= q.3 as f32 + 1.0;
            if within(house.intake) { return Some((l, true)); }
            if within(house.store) { return Some((l, false)); }
        }
        let first = self.lots.get(&l).and_then(|f| f.staff.iter().copied().find(|i| self.p(*i).role == Role::Keeper && !self.p(*i).made()));
        Some((l, first == Some(id)))
    }
    /// Is that he who sits at the end of the belt behind the Intake, and says what a thing is worth?
    fn sits_at_the_belt(&self, id: Id) -> Option<Place> {
        self.works.mills.all.iter().find_map(|(l, m)| { let s = self.works.mills.plans.get(l)?.find("broker")?; m.built.iter().any(|b| b.0 == s && b.2 == id).then_some(*l) })
    }
    /// What has become of what somebody had with them, as one says it: "The locket: in the Store. The letter: ..". Their number as well.
    fn says_where_it_is(&self, l: Place, w: Id) -> Option<(u32, String)> {
        let no = self.works.mills.at(l)?.page_of(w)?.no;
        Some((no, self.what_became_of_it(l, no).iter().take(5).map(|(a, b)| format!("{}: {b}.", crate::life::handle::capital(a))).collect::<Vec<_>>().join(" ")))
    }
    /// What the player may do to somebody who hangs there, or lies there, and stands before them. (For whoever draws the list of what one's hands can do.)
    pub fn hangs_there(&self, id: Id) -> bool {
        self.works.mills.all.iter().any(|m| m.1.token_of(id).is_some())
    }
}

impl Parley {
    /// Whoever hangs there does not begin with the weather, and whoever has the lever in their hand does not either.
    pub(in crate::life) fn first_words_there(s: &Society, with: Id, r: &mut Rng) -> Option<String> {
        let k = Known::new().with("day", if s.clock.hour() < 12.0 { "morning" } else { "afternoon" }).with("today", crate::time::DAYS[s.clock.weekday()]);
        if s.hangs_there(with) {
            let q = s.p(with);
            if !q.wakeful() { return None; }
            let i = s.how_it_is_in_there(with).map(|x| x.1);
            let k = k.with("name", q.given.clone()).maybe("bay", i.and_then(|i| i.next()).map(|b| b.to_string()));
            // (somebody has come back who said that they would)
            let about = if i.is_some_and(|i| i.bearer == PLAYER && i.word == Word::Promised) && r.chance(0.5) { "promise" } else { "begs" };
            return pick(&[HANGING], Voice::Victim, about, manner(q, i), &k, &|_| false, r);
        }
        let l = s.works_there(with)?;
        let m = s.works.mills.at(l)?;
        let h = m.hand(with)?;
        let g = m.guest(PLAYER);
        let about = if g.is_some_and(|g| g.freed > 0) { "freer" } else if g.is_some_and(|g| g.days >= 3) { "regular" } else { "you" };
        pick(&[CREW], Voice::Staff, about, h.ways.bent.temper(), &k.with("n", times(g.map_or(0, |g| g.days as u32))), &|_| false, r)
    }
    /// What there is to be said that has to do with the works.
    pub(in crate::life) fn of_the_mill(&self, s: &Society) -> Vec<Choice> {
        let mut v = vec![];
        let mut add = |k: Say, text: String| if !self.used.contains(&Ask::Mill(k)) { v.push(Choice { ask: Ask::Mill(k), text, check: None }) };
        let (id, me) = (self.with, s.p(PLAYER));
        if self.phone { return v; }
        let q = s.p(id);
        // ---- a word for them, from somebody down there
        for (dear, from) in s.words_to_take(PLAYER) { if dear == id { add(Say::Word(from), format!("I have a word for you, from {}.", s.p(from).given)); } }
        if let Some((_, i)) = s.how_it_is_in_there(id) {
            if i.word < Word::Promised { add(Say::Told, "Is there anybody who ought to know where you are?".into()); }
            add(Say::Know, "What is it that you know?".into());
            add(Say::Next, "Do you know where they're taking you?".into());
            add(Say::Others, "Who else is here?".into());
            add(Say::Out, "I'll get you out of there.".into());
            return v;
        }
        if let Some(l) = s.works_there(id) {
            for w in s.whom_one_asks_after(l) { add(Say::Asked(w), format!("Where is {}?", s.p(w).given)); }
            add(Say::Spare, "Let that one be.".into());
            if self.used.contains(&Ask::Mill(Say::Spare)) && me.coins >= FIVE { add(Say::Five, "There's five in it for you.".into()); }
            add(Say::Like, "Do you like it here?".into());
            if s.works.mills.at(l).and_then(|m| m.hand(id)).is_some_and(|h| h.ways.bent == Bent::Soft) { add(Say::Door, "Is there another way out?".into()); }
            return v;
        }
        // ---- whoever has had all of it before him behind the Intake
        let had = |l: Place, w: Id| s.works.mills.at(l).and_then(|m| m.page_of(w)).is_some_and(|t| !t.goods.is_empty());
        if let Some(l) = s.sits_at_the_belt(id) {
            for w in s.whom_one_asks_after(l).into_iter().filter(|w| had(l, *w)) { add(Say::Things(w), format!("What has become of {}'s things?", s.p(w).given)); }
            return v;
        }
        if let Some((l, intake)) = s.keeps_a_counter(id) {
            let asked = |w: Id| self.used.contains(&Ask::Mill(Say::After(w)));
            for w in s.whom_one_asks_after(l) {
                add(Say::After(w), format!("I'm looking for somebody. {}.", s.p(w).name()));
                let Some(f) = s.asks_after(l, w).filter(|_| asked(w)) else { continue };
                if had(l, w) { add(Say::Things(w), format!("What has become of {} things?", pronouns(s.p(w))[2])); }
                if let Some(c) = f.costs { add(Say::Back(w), format!("I'd like {} back. (\u{a4}{c:.0})", pronouns(s.p(w))[1])); }
                if f.still == Still::Hangs { add(Say::Object(w), "I object to this. In writing.".into()); }
            }
            if intake {
                add(Say::Board, "What's that on the board?".into());
                for w in s.androids_of(PLAYER).into_iter().filter(|w| { let q = s.p(*w); q.alive() && q.droid.as_deref().is_some_and(|d| matches!(d.berth, Berth::Held(PLAYER)) || d.berth == Berth::Free && s.is_in(*w, l)) }).take(2) {
                    add(Say::Give(w), format!("I've come to give {} up.", s.p(w).given));
                    if me.coins >= BOARD[0].2 { add(Say::GiveOff(w), format!("I've come to give {} up. Off, first. (\u{a4}{:.0})", s.p(w).given, BOARD[0].2)); }
                }
            }
            return v;
        }
        if q.droid.as_deref().is_some_and(|d| d.on && d.marks.as_deref().is_some_and(|m| m.deep() > 0.02)) && q.tie(PLAYER).is_some_and(|t| t.known > 0.1) { add(Say::Been, "What was it like, in there?".into()); }
        v
    }
    /// It has been said, and this is what comes of it, and what is said to that.
    pub(in crate::life) fn the_mill_answers(&mut self, s: &mut Society, a: Ask, r: &mut Rng) -> Option<String> {
        let Ask::Mill(k) = a else { return None };
        let (id, now) = (self.with, s.clock.t);
        let given = |s: &Society, i: Id| s.p(i).given.clone();
        let feel = |s: &mut Society, like: f32, trust: f32| { let t = s.p_mut(id).tie_mut(PLAYER, now); (t.like, t.trust) = ((t.like + like).clamp(-1.0, 1.0), (t.trust + trust).clamp(-1.0, 1.0)); };
        let hour = if s.clock.hour() < 12.0 { "morning" } else { "afternoon" };
        let k0 = Known::new().with("day", hour).with("today", crate::time::DAYS[s.clock.weekday()]);
        // ---- whoever hangs there
        let temper = |s: &Society| manner(s.p(id), s.how_it_is_in_there(id).map(|x| x.1));
        let hung = |s: &Society, about: &str, k: &Known, r: &mut Rng| pick(&[HANGING], Voice::Victim, about, temper(s), k, &|_| false, r);
        let slip = |s: &Society, l: Place, w: Id| s.asks_after(l, w).map(|f| (k0.clone().with("name", f.name.clone()).with("no", f.lot.to_string()).with("state", crate::life::handle::capital(&f.state)).with("when", when(s, &f)), f));
        Some(match k {
            Say::Told => {
                let l = s.how_it_is_in_there(id)?.0;
                let dear = { let d = s.how_it_is_in_there(id)?.1.dear; if d != 0 { d } else { s.dearest_of(id, l) } };
                if dear == 0 { return hung(s, "nobody", &k0, r); }
                let i = s.works.mills.at_mut(l)?.inside_mut(id, now);
                (i.dear, i.word, i.bearer) = (dear, Word::Promised, PLAYER);
                i.hope = (i.hope + 0.15).min(1.0);
                feel(s, 0.12, 0.10);
                // (now one knows whom to look for, and where)
                let (town, t) = (s.p(dear).town, s.p_mut(PLAYER).tie_mut(dear, now));
                t.known = t.known.max(0.05);
                let place = s.land.history.places.get(town as usize).map_or(String::new(), |p| p.name.clone());
                let at = s.p(dear).home.and_then(|h| s.lots.get(&(h.town, h.lot))).map(|f| f.name.clone());
                let l = hung(s, "word", &k0.clone().with("dear", given(s, dear)), r)?;
                format!("{l} {}, in {place}{}.", s.name(dear), at.map_or(String::new(), |a| format!(": {a}")))
            }
            Say::Know => match s.what_they_know(id) {
                Some(t) => {
                    let m = s.p(id).memory.iter().filter(|m| m.by > PLAYER && m.by != id && m.sure > 0.4 && t.contains(&s.name(m.by))).max_by(|a, b| a.sure.total_cmp(&b.sure)).cloned();
                    if let Some(m) = m { s.p_mut(PLAYER).remember(Memory { sure: m.sure * 0.85, from: id, ..m }); }
                    feel(s, 0.03, 0.05);
                    hung(s, "offer", &k0.clone().with("know", t), r)?
                }
                None => hung(s, "nothing", &k0, r)?,
            },
            Say::Next => { let bay = s.how_it_is_in_there(id).and_then(|x| x.1.next()).map(|b| b.to_string()); hung(s, "ahead", &k0.clone().maybe("bay", bay), r)? }
            Say::Others => {
                let v: Vec<Id> = s.how_it_is_in_there(id).map_or(vec![], |x| x.1.names.iter().copied().chain([x.1.friend]).filter(|i| *i != 0).collect());
                if v.is_empty() { return hung(s, "no others", &k0, r); }
                let mut n: Vec<String> = v.iter().map(|i| given(s, *i)).collect();
                n.dedup();
                for i in v { let t = s.p_mut(PLAYER).tie_mut(i, now); t.known = t.known.max(0.06); }
                hung(s, "others", &k0.clone().with("others", listed(&n.iter().map(|x| x.as_str()).collect::<Vec<_>>())), r)?
            }
            Say::Out => {
                let l = s.how_it_is_in_there(id)?.0;
                let i = s.works.mills.at_mut(l)?.inside_mut(id, now);
                (i.hope, i.gone) = (1.0, (i.gone - 0.15).max(0.0));
                feel(s, 0.10, 0.06);
                hung(s, "promise", &k0, r)?
            }
            Say::Been => {
                feel(s, 0.02, 0.04);
                let m = s.p(id).droid.as_deref()?.marks.as_deref()?.clone();
                let about = if !m.names.is_empty() && r.chance(0.35) { "names_kept" } else { "tell" };
                let k = k0.clone().maybe("other", m.names.first().map(|n| n.1.clone())).with("n", times(m.names.len() as u32));
                pick(&[AFTER], Voice::Victim, about, temper(s), &k, &|_| false, r)?
            }
            // ---- whoever works there
            Say::Asked(w) => {
                let l = s.works_there(id)?;
                let bent = s.works.mills.at(l)?.hand(id)?.ways.bent;
                let (k, f) = slip(s, l, w)?;
                if bent == Bent::Fond { if let Some(h) = s.works.mills.at_mut(l).and_then(|m| m.hand_mut(id)) { h.ways.keeps = w; } }
                let gone = matches!(f.still, Still::Ended | Still::Went);
                pick(&[CREW], Voice::Staff, if gone { "asked, gone" } else { "asked" }, bent.temper(), &k, &|_| false, r)?
            }
            Say::Spare | Say::Five => {
                let l = s.works_there(id)?;
                let h = s.works.mills.at(l)?.hand(id)?.clone();
                let five = k == Say::Five;
                if five { if s.p(PLAYER).coins < FIVE { return None; } s.p_mut(PLAYER).coins -= FIVE; s.p_mut(id).coins += FIVE; }
                // whoever is nearest to being next there
                let who = s.whoever_waits(l, &h.post);
                let odds = match h.ways.bent { Bent::Soft => 0.55, Bent::Sour => 0.02, Bent::Exact => 0.03, _ => 0.02 } + if five { match h.ways.bent { Bent::Sour => 0.75, Bent::Soft => 0.4, Bent::Exact => 0.12, Bent::Keen => 0.45, Bent::Fond => 0.15 } } else { 0.0 };
                let done = who != 0 && r.chance(odds);
                if done { s.does_her_a_kindness(l, id, who, Mercy::Zinc); }
                pick(&[CREW], Voice::Staff, if done { "spared" } else { "spare" }, h.ways.bent.temper(), &k0, &|_| false, r)?
            }
            Say::Like | Say::Door => {
                let l = s.works_there(id)?;
                let bent = s.works.mills.at(l)?.hand(id)?.ways.bent;
                feel(s, 0.01, 0.02);
                pick(&[CREW], Voice::Staff, if k == Say::Like { "like" } else { "door" }, bent.temper(), &k0, &|_| false, r)?
            }
            // ---- over the counter
            Say::Board => {
                let bent = super::desk::behind_a_counter(s.p(id));
                let l = super::talk::over_the_counter("list", &k0, bent, r)?;
                format!("{l} {}", BOARD.iter().map(|b| format!("{}: \u{a4}{:.0}", b.1, b.2)).collect::<Vec<_>>().join(". ") + ".")
            }
            Say::After(w) => {
                let (l, _) = s.keeps_a_counter(id)?;
                let bent = super::desk::behind_a_counter(s.p(id));
                let Some((k, f)) = slip(s, l, w) else { return super::talk::over_the_counter("nobody", &k0, bent, r) };
                super::talk::over_the_counter(if matches!(f.still, Still::Ended | Still::Went | Still::Built) { "too late" } else { "found" }, &k, bent, r)?
            }
            Say::Back(w) => {
                let (l, _) = s.keeps_a_counter(id)?;
                let bent = super::desk::behind_a_counter(s.p(id));
                match s.fetches_back(PLAYER, l, w) {
                    Ok(_) => super::talk::over_the_counter("called up", &k0, bent, r)?,
                    Err(f) if f.costs.is_some_and(|c| c > s.p(PLAYER).coins) => super::talk::over_the_counter("poor", &k0, bent, r)?,
                    Err(f) => super::talk::over_the_counter("too late", &k0.clone().with("no", f.lot.to_string()).with("when", when(s, &f)), bent, r)?,
                }
            }
            Say::Object(w) => {
                let (l, _) = s.keeps_a_counter(id)?;
                let bent = super::desk::behind_a_counter(s.p(id));
                let a = super::talk::over_the_counter("appeal", &k0, bent, r)?;
                let b = super::talk::over_the_counter(if s.appeals(PLAYER, l, w) { "appeal heard" } else { "appeal not" }, &k0, bent, r)?;
                format!("{a} {b}")
            }
            Say::Give(w) | Say::GiveOff(w) => {
                let (l, _) = s.keeps_a_counter(id)?;
                let bent = super::desk::behind_a_counter(s.p(id));
                let [they, them, their] = pronouns(s.p(w));
                let k1 = k0.clone().with("they", they).with("them", them).with("their", their);
                let g = s.gives_up(w, PLAYER, l, Ticks { off: matches!(k, Say::GiveOff(_)), ..Default::default() }, Why::None)?;
                s.is_handed_a_ticket(PLAYER, l, w);
                format!("{} \u{a4}{:.2}.", super::talk::over_the_counter("intake", &k1, bent, r)?, g.coins.max(0.0))
            }
            Say::Things(w) => {
                let l = s.sits_at_the_belt(id).or_else(|| s.keeps_a_counter(id).map(|x| x.0))?;
                let (no, v) = s.says_where_it_is(l, w)?;
                let k = k0.clone().with("name", given(s, w)).with("no", no.to_string());
                feel(s, 0.01, 0.02);
                if s.sits_at_the_belt(id).is_none() { return Some(if v.is_empty() { format!("Lot {no}. There was nothing.") } else { format!("Lot {no}. {v}") }); }
                pick(&[SORTED], Voice::Head, if v.is_empty() { "no things" } else { "things" }, Temper::Any, &k.with("things", v), &|_| false, r)?
            }
            // ---- and whoever ought to know
            Say::Word(from) => {
                s.word_has_come(PLAYER, id, from);
                let goes = s.works.wants.get(&id).is_some_and(|w| w.whom == from);
                feel(s, 0.05, 0.10);
                pick(&[OWNERS], Voice::Watcher, if goes { "word.goes" } else { "word.not" }, Temper::Any, &k0, &|_| false, r)?
            }
        })
    }
}
/// When that was, as somebody says it who has it before them in writing.
fn when(s: &Society, f: &Found) -> String {
    super::desk::ago((s.clock.t - f.when) / crate::time::DAY, s.clock.hour())
}
impl Society {
    /// Whoever is next at a post, or hangs nearest to being so; nobody, if nobody hangs on that floor.
    fn whoever_waits(&self, l: Place, post: &str) -> Id {
        let (Some(m), Some(g)) = (self.works.mills.at(l), self.works.mills.plans.get(&l)) else { return 0 };
        let Some(st) = g.find(post) else { return 0 };
        let floor = g.posts[st as usize].floor;
        let mut v: Vec<(u8, Id)> = m.works.flow.toks.iter().filter_map(|t| { let id = t.c.who()?; let bloom_mill::flow::Where::On(w) = t.at else { return None }; Some((if t.to == Some(st) { 0 } else if g.ways[w as usize].floor == floor { 1 } else { return None }, id)) }).collect();
        v.sort_unstable();
        v.first().map_or(0, |x| x.1)
    }
}
