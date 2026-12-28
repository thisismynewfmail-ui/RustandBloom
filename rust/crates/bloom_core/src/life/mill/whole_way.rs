//! One of them, from beginning to end: given up over the counter by somebody who had them for years, and then through all of it, as far as their letter sends them. It is written down as it
//! happens: when, and where; who had the lever; what was said, and by whom; and how it was for them. One is found by name in the middle of it, and had back; and for another one it is too late.
//!
//! `tb/current life::mill::whole_way --nocapture` prints it.

use super::desk::{Still, Ticks, Why};
use super::lives::in_there;
use super::wall::By;
use super::*;
use crate::droid::{Berth, Seat};
use crate::life::bay::tests::money;
use crate::life::made::tests::in_order;
use crate::life::person::{Deed, Role, PLAYER};
use crate::life::society::tests::world;
use crate::life::society::Society;
use crate::life::stage::Stage;
use bloom_mill::flow::Where;
use bloom_mill::plan;

/// What has been seen of somebody, one line after the other.
struct Diary {
    who: Id,
    /// where they were when it was last looked, and what was being done to them; how many steps were on their page; how afraid they were, how much hope they had, how far they had given up
    at: String,
    steps: usize,
    felt: [f32; 3],
    lines: Vec<String>,
}
impl Diary {
    fn new(who: Id) -> Diary {
        Diary { who, at: String::new(), steps: 0, felt: [-1.0; 3], lines: vec![] }
    }
    fn writes(&mut self, s: &Society, t: String) {
        let c = &s.clock;
        eprintln!("  {}  {t}", c.clock());
        self.lines.push(t);
    }
    /// A second has gone by.
    fn looks(&mut self, st: &mut Stage, l: Place, g: &Graph) {
        let id = self.who;
        // ---- where that is
        let at = {
            let s = &st.soc;
            let m = s.works.mills.at(l).expect("a works");
            match m.token_of(id).and_then(|t| m.works.flow.get(t)) {
                None if m.gate.iter().any(|a| a.who == id) => "in the hall, on the left hand of the scales".to_string(),
                None => String::new(),
                Some(t) => match t.at {
                    Where::On(w) => {
                        let w = &g.ways[w as usize];
                        let to = t.to.and_then(|s| g.posts.get(s as usize)).and_then(|p| bloom_mill::station::by_id(p.make)).map(|m| m.name);
                        match (w.kind, to) {
                            (bloom_mill::flow::Kind::Rail, Some(n)) => format!("on the Line, at {}, on the way to {n}", plan::floor_name(w.floor)),
                            (bloom_mill::flow::Kind::Rail, None) => format!("on the Line, at {}", plan::floor_name(w.floor)),
                            (bloom_mill::flow::Kind::Cups, _) => "in an iron cup, going round".into(),
                            (_, Some(n)) => format!("under way to {n}"),
                            _ => "under way".into(),
                        }
                    }
                    Where::In(k) => {
                        let make = bloom_mill::station::by_id(g.posts[k as usize].make);
                        let task = m.task(k);
                        let what = make.and_then(|m| m.options.iter().find(|c| task.is_some_and(|t| t.option == c.id))).map_or("", |c| c.name);
                        let hand = task.map_or(0, |t| t.hands);
                        format!("in {}: \u{201c}{what}\u{201d}{}", make.map_or("something", |m| m.name), if hand != 0 { format!(", and {} has the lever", s.p(hand).given) } else { String::new() })
                    }
                    Where::Kept(k, n) => format!("put away: {}, place {}", g.posts[k as usize].id, n + 1),
                    Where::Floor => "nowhere".into(),
                },
            }
        };
        if at != self.at && !at.is_empty() { self.at = at.clone(); self.writes(&st.soc, at); }
        // ---- what has been said, that has to do with them
        let said = std::mem::take(&mut st.soc.works.mills.said);
        for x in said {
            if x.victim != id && x.hands != id { continue; }
            if let Some(w) = st.soc.words_for(g, &x) { let n = st.soc.p(w.who).given.clone(); self.writes(&st.soc, format!("    {n}: \u{201c}{}\u{201d}", w.text)); }
        }
        // ---- what is written down
        let new: Vec<(f64, Step)> = st.soc.works.mills.at(l).and_then(|m| m.page_of(id)).map_or(vec![], |t| t.steps.iter().skip(self.steps).cloned().collect());
        for (_, x) in new { self.steps += 1; self.writes(&st.soc, format!("    written down: {}", slips::step_text(&x))); }
        // ---- and how that is for them
        let q = st.soc.p(id);
        if !q.alive() { return; }
        let i = st.soc.works.mills.at(l).and_then(|m| m.inside(id)).cloned().unwrap_or_default();
        let now = [q.mood.fear, i.hope, i.gone];
        if now.iter().zip(&self.felt).any(|(a, b)| (a - b).abs() > 0.16) {
            self.felt = now;
            let on = q.wakeful();
            let t = if on { format!("    (afraid {:.0} in the hundred, hope {:.0}, given up {:.0}, pain {:.0}{})", now[0] * 100.0, now[1] * 100.0, now[2] * 100.0, q.mood.pain * 100.0, i.next().map_or(String::new(), |n| format!("; they know that {n} is next"))) } else { "    (they are off, and feel nothing)".into() };
            self.writes(&st.soc, t);
        }
    }
}
/// It goes on with somebody looking, a second at a time, until that is so; how many seconds it was. Panics if it never is.
fn goes_on_until(st: &mut Stage, l: Place, g: &Graph, d: &mut Diary, most: usize, what: &str, ok: impl Fn(&Stage) -> bool) -> usize {
    let step = st.soc.pace as f64;
    for n in 0..most {
        if ok(st) { return n; }
        st.soc.clock.t += step;
        st.soc.runs_on(l, st.soc.clock.t);
        d.looks(st, l, g);
    }
    panic!("after {most} seconds it is still not so that {what}: {:?}", d.lines.last());
}
/// Somebody of the town who has one, has had it for years, and has had enough.
fn a_household(st: &mut Stage, l: Place, c: Class) -> (Id, Id) {
    let owner = st.soc.mortals(l.0 as usize).find(|i| { let q = st.soc.p(*i); *i > PLAYER && q.adult(&st.soc.clock) && q.home.is_some() && q.role != Role::Stock && !st.soc.is_away(*i) && st.soc.androids_of(*i).is_empty() }).expect("somebody grown");
    let (at, culture) = (st.soc.middle(l.0), st.soc.land.towns[l.0 as usize].culture);
    let id = st.soc.make_android(&crate::life::made::Draft { years: 11.0, ..crate::life::made::Draft::new(c, Role::Servant, l.0, culture) }, at);
    st.soc.give_android(id, owner);
    let now = st.soc.clock.t;
    for (a, b, like) in [(owner, id, 0.45), (id, owner, 0.7)] { let t = st.soc.p_mut(a).tie_mut(b, now); (t.like, t.trust, t.known) = (like, 0.6, 0.9); }
    st.soc.p_mut(owner).coins = 400.0;
    (owner, id)
}

/// Somebody is brought in at the front, goes over the scales, down the tongue, through their pockets, past Auntie, and into whatever their letter says; they are found by their name when they have
/// one arm less; and are had back, and stand on the scales again, and are who they were. And somebody else is asked for a day too late.
#[test]
fn one_of_them_from_beginning_to_end() {
    let mut s = world(5);
    let l = s.lots.keys().copied().filter(|l| s.arch(*l) == crate::civ::arch::RECYCLER && s.land.stands(*l) && s.drawn(*l) != crate::civ::own::machina::RECLAIM_YARD).max_by_key(|l| (s.land.towns[l.0 as usize].lots[l.1 as usize].order.tier, std::cmp::Reverse(*l))).expect("a municipal works");
    s.works.mills.fitted = true;
    assert!(s.has_a_works(l));
    s.towns[l.0 as usize].treasury += 5000.0;
    let mut st = in_there(s, l, "tally");
    st.creative = true;
    st.soc.is_looked_into(l);
    st.soc.works.mills.been.push((l, st.soc.clock.t));
    let g = st.soc.plan_at(l).expect("a plan");
    // ---- the first of the two
    let (owner, id) = a_household(&mut st, l, Class::Nandroid);
    let (name, by) = (st.soc.p(id).given.clone(), st.soc.p(owner).name());
    let was = (st.soc.p(id).genome.dev, st.soc.p(id).droid.as_deref().expect("made").head.seed);
    eprintln!("{name}, {}, who has been with {by} for eleven years:", st.soc.p(id).droid.as_deref().expect("made").describe());
    let coins = money(&st.soc);
    let given = st.soc.gives_up(id, owner, l, Ticks::default(), Why::Mother).expect("they have the papers");
    assert!((money(&st.soc) - coins).abs() < 0.05, "coins out of nothing");
    let mut d = Diary::new(id);
    d.writes(&st.soc, format!("{by} has signed: \u{201c}{}\u{201d}, and been given \u{a4}{:.2}. {}", Why::Mother.text(), given.coins, if given.turned { "They looked round once." } else { "They did not look round." }));
    // (somebody has written the letter on the slip already: whoever is worth it is taken apart with care)
    if let Some(a) = st.soc.works.mills.at_mut(l).and_then(|m| m.gate.iter_mut().find(|a| a.who == id)) { a.letter = Letter::A; }
    let lost = |st: &Stage, id: Id| Seat::LIMBS.iter().filter(|q| !st.soc.p(id).droid.as_deref().is_some_and(|d| d.has(**q))).count();
    let n = goes_on_until(&mut st, l, &g, &mut d, 2400, "they have lost an arm", |st| lost(st, id) > 0);
    eprintln!("  that was {:.0} minutes after they came in", n as f32 / 60.0);
    // ---- and there somebody stands at the wall of drums, and asks for them by their name
    st.asks_the_wall(l, &name.to_lowercase()[..4], By::Name).expect("it turns");
    let mut card = None;
    for _ in 0..120 {
        let t = st.soc.clock.t + st.soc.pace as f64;
        st.soc.clock.t = t;
        st.soc.runs_on(l, t);
        d.looks(&mut st, l, &g);
        if let Some(w) = st.the_wall_says(l).filter(|w| w.done) { card = w.found.iter().find(|f| f.who == id).cloned(); break; }
    }
    let f = card.expect("the wall has found them");
    d.writes(&st.soc, format!("the wall says: {}", st.soc.as_a_slip(&f)));
    assert!(matches!(f.still, Still::Hangs | Still::Kept) && f.costs.is_some() && !f.state.starts_with("whole"), "{f:?}");
    let c = st.soc.card_of(l, f.lot).expect("a card");
    d.writes(&st.soc, format!("on the card: signed by {}, {}; so far {}; next {}", c.by, c.why, c.steps.iter().map(|s| s.1.as_str()).collect::<Vec<_>>().join(", "), c.next.iter().take(3).map(|n| n.name.as_str()).collect::<Vec<_>>().join(", then ")));
    // ---- somebody has thought better of it
    st.soc.fetches_back(owner, l, id).unwrap_or_else(|f| panic!("they cannot be had: {f:?}"));
    d.writes(&st.soc, format!("{by} has paid \u{a4}{:.0} to have {name} back", f.costs.unwrap_or(0.0)));
    let n = goes_on_until(&mut st, l, &g, &mut d, 3000, "they are had back", |st| st.soc.p(id).droid.as_deref().is_some_and(|d| d.owner == owner));
    let q = st.soc.p(id);
    let b = q.droid.as_deref().expect("made");
    eprintln!("  {name} stands on the scales again {:.0} minutes later: {}", n as f32 / 60.0, b.describe());
    assert!(q.alive() && b.berth.line().is_none() && (q.genome.dev, b.head.seed) == was && b.marks.is_some());
    assert!(q.memory.iter().any(|m| m.act == Deed::Hung && m.by == owner) && q.journal.iter().any(|n| n.text.contains("hooks")));
    for n in q.journal.iter().rev().take(2) { eprintln!("  {name} has written: \u{201c}{}\u{201d}", n.text); }
    // ---- and it is all there, in the order in which it was
    let page = st.soc.works.mills.at(l).and_then(|m| m.page_of(id)).expect("a page").clone();
    let has = |f: &dyn Fn(&Step) -> bool| page.steps.iter().position(|s| f(&s.1));
    let order = [has(&|s| matches!(s, Step::In(_))), has(&|s| *s == Step::Hung), has(&|s| *s == Step::Emptied), has(&|s| matches!(s, Step::Sorted(_))), has(&|s| matches!(s, Step::Lost(_))), has(&|s| matches!(s, Step::Fetched(_)))];
    assert!(order.iter().all(|o| o.is_some()) && order.windows(2).all(|w| w[0] < w[1]), "{:?}", page.steps);
    assert!(d.lines.iter().filter(|t| t.contains('\u{201c}') && t.starts_with("    ")).count() >= 6, "hardly a word was said");
    // ================================================================ and the other one
    let (owner, id) = a_household(&mut st, l, Class::Basic);
    let (name, by) = (st.soc.p(id).given.clone(), st.soc.p(owner).name());
    eprintln!("\n{name}, {}, who has been with {by} for eleven years:", st.soc.p(id).droid.as_deref().expect("made").describe());
    let given = st.soc.gives_up(id, owner, l, Ticks::default(), Why::New).expect("they have the papers");
    if let Some(a) = st.soc.works.mills.at_mut(l).and_then(|m| m.gate.iter_mut().find(|a| a.who == id)) { a.letter = Letter::D; }
    let mut d = Diary::new(id);
    d.writes(&st.soc, format!("{by} has signed: \u{201c}{}\u{201d}, and been given \u{a4}{:.2}", Why::New.text(), given.coins));
    let n = goes_on_until(&mut st, l, &g, &mut d, 4200, "it has come to an end", |st| !st.soc.p(id).alive());
    d.looks(&mut st, l, &g);
    eprintln!("  there was an end of {name} after {:.0} minutes: {}", n as f32 / 60.0, st.soc.p(id).cause);
    let f = st.soc.asks_after(l, id).expect("it is written down");
    assert!(f.still == Still::Ended && f.costs.is_none());
    let now = st.soc.clock.t;
    st.soc.works.wants.insert(owner, crate::life::owners::Want { aim: crate::life::owners::Aim::Fetch, whom: id, seat: None, much: 0.9, coins: 0.0, since: now, tried: 0 });
    let r = st.soc.about_a_part(owner, Some(l)).expect("they are told");
    assert!(r.late.is_some() && st.soc.p(owner).mood.grief > 0.1);
    for n in st.soc.p(owner).journal.iter().rev().take(2) { eprintln!("  {by} has written: \u{201c}{}\u{201d}", n.text); }
    let page = st.soc.works.mills.at(l).and_then(|m| m.page_of(id)).expect("a page").clone();
    assert!(matches!(page.steps.last(), Some((_, Step::Ended(_)))), "{:?}", page.steps);
    assert!(!matches!(st.soc.p(id).droid.as_deref().map(|d| d.berth), Some(Berth::Line(..))));
    in_order(&st.soc);
}
