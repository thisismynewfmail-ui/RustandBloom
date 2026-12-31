//! What somebody carries about with them of their life.
//!
//! The town keeps a few hundred notes for everybody (`Person::journal`) and lets the rest go. Whoever has a model for a mind forgets
//! as well, but later, and not like that: every day is kept for a while, line by line; then the small things of it run together into
//! one ([`Past::gather`]), and what mattered stays as it was. What comes back to them ([`Past::recall`]) is what bears on the moment:
//! the words of it, who it was about, where it was, how much it mattered and how long ago, and never the same thing twice. Whatever has
//! been thought of again is remembered longer for it, and brings back what hung together with it.
//!
//! There is nothing in here that a model has to be asked for. It takes a fraction of a millisecond, on whatever there is.

use crate::life::person::Id;
use crate::time::DAY;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};

/// How it came to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// it happened to them, or before their eyes
    #[default]
    Lived,
    /// something they said, or that was said to them
    Said,
    /// somebody else told them of it
    Told,
    /// it went through their head
    Thought,
    /// what they made of it afterwards
    Learnt,
    /// something they wanted, and how it came out
    Aim,
    Dream,
    /// from before: who they are and where they come from
    Story,
    /// a day, or what is left of one
    Day,
}

/// One thing remembered.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Episode {
    pub id: u32,
    pub t: f64,
    pub text: String,
    /// 0 idle .. 1 never to be forgotten
    pub weight: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub who: Vec<Id>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<(u16, u16)>,
    pub sort: Sort,
    /// who told them, if somebody did
    #[serde(skip_serializing_if = "nobody")]
    pub from: Id,
    /// how often it has come back to them, and when it last did
    #[serde(skip_serializing_if = "never")]
    pub again: u16,
    #[serde(skip_serializing_if = "naught")]
    pub last: f64,
    /// what it hangs together with
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub with: Vec<u32>,
}
fn nobody(i: &Id) -> bool {
    *i == 0
}
fn never(i: &u16) -> bool {
    *i == 0
}
fn naught(t: &f64) -> bool {
    *t == 0.0
}
impl Episode {
    pub fn new(t: f64, sort: Sort, text: impl Into<String>, weight: f32, who: Vec<Id>) -> Episode {
        Episode { t, sort, text: text.into(), weight: weight.clamp(0.0, 1.0), who, ..Default::default() }
    }
    pub fn at(mut self, place: Option<(u16, u16)>) -> Episode {
        self.place = place;
        self
    }
    pub fn by(mut self, from: Id) -> Episode {
        self.from = from;
        self
    }
    /// How brightly it still burns: what mattered burns longer, and so does what has been thought of since.
    pub fn glow(&self, now: f64) -> f32 {
        let days = ((now - self.t.max(self.last)) / DAY).max(0.0) as f32;
        (-days / (1.5 + 45.0 * self.weight + 3.0 * (self.again as f32).sqrt())).exp()
    }
    /// How strongly it asks to be kept.
    fn hold(&self, now: f64) -> f32 {
        self.weight + 0.4 * self.glow(now) + 0.05 * (self.again as f32).min(6.0) + if self.sort == Sort::Story { 1.0 } else { 0.0 }
    }
}

/// What brings something back.
#[derive(Clone, Debug, Default)]
pub struct Cue<'a> {
    pub now: f64,
    pub about: &'a [Id],
    pub words: &'a str,
    pub place: Option<(u16, u16)>,
    /// so many at most, and so many letters
    pub n: usize,
    pub most: usize,
}

/// So many things are kept.
pub const KEPT: usize = 2400;
/// Words that say nothing about what is being talked of.
const IDLE: &[&str] = &[
    "that", "this", "with", "from", "have", "were", "they", "them", "their", "then", "than", "what", "when", "where", "which", "while", "would", "could", "should", "about", "after", "again", "been", "before", "being", "just", "like", "into", "only", "other", "some",
    "such", "there", "these", "those", "through", "very", "will", "your", "yours", "said", "says", "told", "tell", "went", "going", "come", "came", "over", "does", "doing", "done", "know", "make", "made", "more", "most", "much", "must", "also", "because", "every",
    "still", "want", "wants", "wanted", "thing", "things", "today", "here", "back", "down", "will", "shall", "upon", "well", "good", "take", "took", "give", "gave", "first", "last", "one", "two", "the", "and", "for", "but", "not", "you", "are", "was", "has", "had",
    "his", "her", "him", "she", "its", "out", "now", "how", "who", "all", "any", "can", "did", "get", "got", "let", "may", "own", "too", "way", "why", "yes",
];

/// The root of a word, near enough: `baking`, `bakes` and `baker` are not far from one another.
fn root(w: &str) -> Option<u32> {
    let mut w: String = w.to_lowercase();
    if w.chars().count() < 3 || IDLE.contains(&w.as_str()) {
        return None;
    }
    for s in ["ingly", "edly", "ings", "ing", "ers", "ies", "ied", "er", "es", "ed", "ly", "s"] {
        if w.len() > s.len() + 3 && w.ends_with(s) {
            w.truncate(w.len() - s.len());
            break;
        }
    }
    while w.chars().count() > 3 && w.ends_with(['e', 'y', 'i']) {
        w.pop();
    }
    let w: String = w.chars().take(8).collect();
    Some(crate::rng::hash_str(0x9A57, &w) as u32)
}
/// Everything in a line that one could look it up by.
pub fn roots(t: &str) -> Vec<u32> {
    let mut v: Vec<u32> = t.split(|c: char| !c.is_alphanumeric()).filter_map(root).collect();
    v.sort_unstable();
    v.dedup();
    v
}
/// How much two lines are the same line, 0..1.
fn alike(a: &[u32], b: &[u32]) -> f32 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let n = a.iter().filter(|x| b.binary_search(x).is_ok()).count();
    n as f32 / a.len().min(b.len()) as f32
}

/// All of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Past {
    pub all: Vec<Episode>,
    pub next: u32,
    /// the roots of every line, beside it, and how many lines each root is in
    #[serde(skip)]
    index: Vec<Vec<u32>>,
    #[serde(skip)]
    common: FxHashMap<u32, u32>,
}

impl Past {
    pub fn len(&self) -> usize {
        self.all.len()
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
    /// Look through everything that has just been read from a file.
    pub fn read_through(&mut self) {
        self.all.retain(|e| !e.text.trim().is_empty() && e.t.is_finite());
        self.index = self.all.iter().map(|e| roots(&e.text)).collect();
        self.common.clear();
        for r in self.index.iter().flatten() {
            *self.common.entry(*r).or_insert(0) += 1;
        }
        self.next = self.next.max(self.all.iter().map(|e| e.id + 1).max().unwrap_or(1)).max(1);
    }
    fn ready(&mut self) {
        if self.index.len() != self.all.len() {
            self.read_through();
        }
    }

    /// Keep something. The same thing said twice in a day is one thing, that has been thought of again.
    pub fn keep(&mut self, mut e: Episode) -> u32 {
        self.ready();
        e.text = super::super::wire::one_line(&e.text, 420);
        if e.text.is_empty() {
            return 0;
        }
        let r = roots(&e.text);
        for k in (0..self.all.len()).rev().take(60) {
            let o = &mut self.all[k];
            if (o.t - e.t).abs() < DAY && o.sort == e.sort && (o.text == e.text || r.len() > 3 && self.index[k].len() > 3 && o.who == e.who && alike(&self.index[k], &r) > 0.9) {
                (o.weight, o.again, o.last) = (o.weight.max(e.weight), o.again.saturating_add(1), e.t);
                return o.id;
            }
        }
        self.next = self.next.max(1);
        e.id = self.next;
        self.next += 1;
        e.with.retain(|w| *w != 0);
        let id = e.id;
        for w in e.with.clone() {
            if let Some(o) = self.all.iter_mut().find(|o| o.id == w) {
                if o.with.len() < 8 {
                    o.with.push(id);
                }
            }
        }
        for x in &r {
            *self.common.entry(*x).or_insert(0) += 1;
        }
        // (told in the order it happened, though it may be long ago and only now have come up)
        let at = self.all.partition_point(|o| o.t <= e.t);
        self.all.insert(at, e);
        self.index.insert(at, r);
        if self.all.len() > KEPT + KEPT / 10 {
            let now = self.all.last().map_or(0.0, |e| e.t);
            self.forget(now, KEPT);
        }
        id
    }
    pub fn get(&self, id: u32) -> Option<&Episode> {
        self.all.iter().find(|e| e.id == id)
    }

    /// What comes back to them, in the order it happened. It is remembered the better for it.
    pub fn recall(&mut self, q: &Cue) -> Vec<Episode> {
        self.ready();
        let n = self.all.len() as f32;
        let mut want: Vec<(u32, f32)> = roots(q.words).into_iter().map(|r| (r, (1.0 + n / (1.0 + self.common.get(&r).copied().unwrap_or(0) as f32)).ln())).collect();
        // (of a long speech, the words that are said least often)
        want.sort_by(|a, b| b.1.total_cmp(&a.1));
        want.truncate(24);
        let full: f32 = want.iter().take(5).map(|w| w.1).sum::<f32>().max(1.0);
        let mut v: Vec<(f32, usize)> = self
            .all
            .iter()
            .zip(&self.index)
            .enumerate()
            .filter(|(_, (e, _))| e.t <= q.now + 1.0)
            .map(|(i, (e, r))| {
                let rel = (want.iter().filter(|w| r.binary_search(&w.0).is_ok()).map(|w| w.1).sum::<f32>() / full).min(1.0);
                let who = if q.about.is_empty() { 0.0 } else { e.who.iter().filter(|w| q.about.contains(w)).count().min(2) as f32 * 0.5 + if e.who.iter().any(|w| q.about.contains(w)) { 0.4 } else { 0.0 } };
                let place = if q.place.is_some() && e.place == q.place { 0.3 } else { 0.0 };
                let k = 1.6 * rel + 0.8 * e.weight + 0.6 * e.glow(q.now) + 0.8 * who + place + match e.sort { Sort::Learnt | Sort::Aim => 0.15, Sort::Dream | Sort::Day => -0.15, _ => 0.0 };
                (k, i)
            })
            .collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(&a.1)));
        v.truncate((q.n * 6).max(24));
        // the best of it first; and of what is left whatever is not the same thing over again. What hung together with something that has come
        // back comes easier
        let mut got: Vec<usize> = vec![];
        let mut letters = 0;
        while got.len() < q.n && !v.is_empty() {
            let mut best = (f32::MIN, 0);
            for (k, (s, i)) in v.iter().enumerate() {
                let twice = got.iter().map(|g| alike(&self.index[*g], &self.index[*i])).fold(0.0, f32::max);
                let tied = got.iter().any(|g| self.all[*g].with.contains(&self.all[*i].id));
                let s = s - 1.1 * (twice - 0.35).max(0.0) + if tied { 0.45 } else { 0.0 };
                if s > best.0 {
                    best = (s, k);
                }
            }
            let (_, i) = v.swap_remove(best.1);
            let size = self.all[i].text.len() + 22;
            if letters + size > q.most.max(120) {
                if letters > 0 && v.len() > 8 {
                    v.truncate(8);
                }
                if letters > 0 {
                    continue;
                }
            }
            letters += size;
            got.push(i);
        }
        got.sort_unstable();
        got.into_iter()
            .map(|i| {
                let e = &mut self.all[i];
                if q.now - e.last > 60.0 {
                    e.again = e.again.saturating_add(1);
                }
                e.last = q.now;
                e.clone()
            })
            .collect()
    }

    /// Something from long ago that nobody has asked for: for whoever lets their thoughts wander.
    pub fn stray(&self, now: f64, dice: u64) -> Option<&Episode> {
        let v: Vec<&Episode> = self.all.iter().filter(|e| e.weight > 0.2 && now - e.last > 2.0 * DAY && now - e.t > 0.5 * DAY).collect();
        (!v.is_empty()).then(|| v[dice as usize % v.len()])
    }

    /// The small things of the days before the last few run together, a line for each day. How many days that was.
    pub fn gather(&mut self, now: f64, name: impl Fn(f64) -> String) -> usize {
        self.ready();
        let day = |t: f64| (t / DAY).floor() as i64;
        let till = day(now) - 3;
        let mut days: Vec<i64> = self.all.iter().filter(|e| small(e) && day(e.t) < till).map(|e| day(e.t)).collect();
        days.sort_unstable();
        days.dedup();
        let mut n = 0;
        for d in days {
            let of: Vec<usize> = (0..self.all.len()).filter(|i| small(&self.all[*i]) && day(self.all[*i].t) == d).collect();
            if of.len() < 4 {
                continue;
            }
            let mut best = of.clone();
            best.sort_by(|a, b| self.all[*b].weight.total_cmp(&self.all[*a].weight).then(a.cmp(b)));
            let (mut say, mut letters, mut who): (Vec<usize>, usize, Vec<Id>) = (vec![], 0, vec![]);
            for i in best {
                let l = self.all[i].text.len();
                if letters + l > 330 && !say.is_empty() || say.len() >= 5 {
                    break;
                }
                letters += l;
                say.push(i);
            }
            say.sort_unstable();
            for i in &say {
                for w in &self.all[*i].who {
                    if !who.contains(w) && who.len() < 6 {
                        who.push(*w);
                    }
                }
            }
            let text = format!("{}: {}", name(self.all[of[0]].t), say.iter().map(|i| self.all[*i].text.trim_end_matches('.').to_string()).collect::<Vec<_>>().join("; "));
            let weight = of.iter().map(|i| self.all[*i].weight).fold(0.0, f32::max).min(0.35);
            let t = self.all[of[0]].t;
            let gone: FxHashSet<usize> = of.into_iter().collect();
            self.drop_all(|i| gone.contains(&i));
            self.keep(Episode { sort: Sort::Day, ..Episode::new(t, Sort::Day, text, weight, who) });
            n += 1;
        }
        n
    }
    /// Let go of whatever asks least to be kept.
    pub fn forget(&mut self, now: f64, most: usize) {
        self.ready();
        if self.all.len() <= most {
            return;
        }
        let mut v: Vec<(f32, usize)> = self.all.iter().enumerate().map(|(i, e)| (e.hold(now), i)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let gone: FxHashSet<usize> = v.iter().take(self.all.len() - most).map(|x| x.1).collect();
        self.drop_all(|i| gone.contains(&i));
    }
    /// What has not happened yet, because the world has been put back to before it, is forgotten.
    pub fn rewind(&mut self, to: f64) -> usize {
        let was = self.all.len();
        self.ready();
        let late: Vec<bool> = self.all.iter().map(|e| e.t > to + 0.5).collect();
        self.drop_all(|i| late[i]);
        self.all.iter_mut().filter(|e| e.last > to).for_each(|e| e.last = to);
        was - self.all.len()
    }
    fn drop_all(&mut self, out: impl Fn(usize) -> bool) {
        for (_, r) in self.index.iter().enumerate().filter(|x| out(x.0)) {
            for x in r {
                if let Some(n) = self.common.get_mut(x) {
                    *n = n.saturating_sub(1);
                }
            }
        }
        let mut i = 0;
        self.all.retain(|_| { i += 1; !out(i - 1) });
        let mut i = 0;
        self.index.retain(|_| { i += 1; !out(i - 1) });
        self.common.retain(|_, n| *n > 0);
    }
    /// Everybody who is named in it goes by another number from now on.
    pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) {
        for e in &mut self.all {
            e.who.iter_mut().for_each(re);
            re(&mut e.from);
        }
    }
}
/// Nothing that one would miss by itself.
fn small(e: &Episode) -> bool {
    e.weight < 0.32 && e.again < 2 && matches!(e.sort, Sort::Lived | Sort::Said | Sort::Told | Sort::Thought | Sort::Dream)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn past(v: &[(f64, &str, f32, &[Id])]) -> Past {
        let mut p = Past::default();
        for (d, t, w, who) in v {
            p.keep(Episode::new(d * DAY, Sort::Lived, *t, *w, who.to_vec()));
        }
        p
    }

    /// What is asked for comes back, whatever has happened since, and it comes back in the order in which it happened.
    #[test]
    fn what_bears_on_it_comes_back() {
        let mut p = past(&[
            (1.0, "Toma promised to mend the roof before the rains", 0.5, &[7]),
            (2.0, "The bakery was shut and there was no bread to be had", 0.2, &[]),
            (3.0, "Mira lent me twelve coins and would not hear of a paper", 0.6, &[9]),
            (4.0, "It rained all day", 0.1, &[]),
            (5.0, "Somebody has painted the bench outside the tavern", 0.1, &[]),
        ]);
        let v = p.recall(&Cue { now: 30.0 * DAY, about: &[], words: "Who was it who was going to see about my roof when the rain comes?", place: None, n: 2, most: 4000 });
        assert!(v.iter().any(|e| e.text.contains("Toma")), "{v:?}");
        let v = p.recall(&Cue { now: 30.0 * DAY, about: &[9], words: "", place: None, n: 1, most: 4000 });
        assert!(v[0].text.contains("twelve coins"));
        let v = p.recall(&Cue { now: 30.0 * DAY, about: &[7, 9], words: "bakery", place: None, n: 5, most: 4000 });
        assert!(v.len() == 5 && v.windows(2).all(|w| w[0].t <= w[1].t));
        // and no more of it than there is room for
        let v = p.recall(&Cue { now: 30.0 * DAY, about: &[7, 9], words: "bakery", place: None, n: 5, most: 150 });
        assert!((1..=3).contains(&v.len()) && v.iter().map(|e| e.text.len()).sum::<usize>() < 200);
    }

    /// Nobody is told the same thing three times over.
    #[test]
    fn it_does_not_say_everything_twice() {
        let mut p = Past::default();
        for d in 0..6 {
            p.keep(Episode::new(d as f64 * 2.0 * DAY, Sort::Lived, format!("Harl asked after the money again, number {d}"), 0.5, vec![4]));
        }
        p.keep(Episode::new(3.0 * DAY, Sort::Lived, "Harl has a sister in the hospital, and that is what the money is for", 0.5, vec![4]));
        let v = p.recall(&Cue { now: 13.0 * DAY, about: &[4], words: "money", place: None, n: 3, most: 4000 });
        assert!(v.iter().any(|e| e.text.contains("sister")), "{v:?}");
    }

    #[test]
    fn small_things_run_together_and_great_ones_do_not() {
        let mut p = past(&[(1.1, "Ate at home", 0.1, &[]), (1.2, "Said good morning to Toma", 0.1, &[7]), (1.3, "Sold two loaves", 0.15, &[]), (1.4, "Swept the yard", 0.1, &[]), (1.5, "My mother died", 1.0, &[3]), (9.0, "Ate at home", 0.1, &[])]);
        assert_eq!(p.gather(10.0 * DAY, |t| format!("Day {}", (t / DAY) as i64)), 1);
        assert_eq!(p.len(), 3);
        assert!(p.all.iter().any(|e| e.sort == Sort::Day && e.text.starts_with("Day 1") && e.text.contains("two loaves") && e.who == vec![7]), "{:?}", p.all);
        assert!(p.all.iter().any(|e| e.text == "My mother died" && e.weight == 1.0));
        assert_eq!(p.index.len(), p.all.len());
    }

    #[test]
    fn it_fills_up_and_the_least_of_it_goes() {
        let mut p = Past::default();
        p.keep(Episode::new(0.0, Sort::Lived, "The day the machines came for my brother", 1.0, vec![5]));
        for i in 0..KEPT + 900 {
            p.keep(Episode::new(i as f64 * 9.0, Sort::Lived, format!("Counted {i} sheep on hill {}", i * 7), 0.05, vec![]));
        }
        assert!(p.len() <= KEPT + KEPT / 10 && p.all[0].text.contains("brother"));
        let n: u32 = p.common.values().sum();
        assert_eq!(n as usize, p.index.iter().map(Vec::len).sum::<usize>());
    }

    /// The world is put back to an earlier hour: nobody remembers what has not happened.
    #[test]
    fn nobody_remembers_tomorrow() {
        let mut p = past(&[(1.0, "Bought a hammer", 0.3, &[]), (5.0, "Lost the hammer down the well", 0.4, &[])]);
        p.recall(&Cue { now: 6.0 * DAY, words: "hammer", n: 4, most: 900, ..Default::default() });
        assert_eq!(p.rewind(3.0 * DAY), 1);
        assert!(p.len() == 1 && p.all[0].last <= 3.0 * DAY);
        // what has been written down and read again is the same
        let s = serde_json::to_string(&p).expect("plain data");
        let mut q: Past = serde_json::from_str(&s).expect("and back");
        q.read_through();
        assert_eq!((q.all.clone(), q.next), (p.all.clone(), p.next));
        assert_eq!(q.recall(&Cue { now: 3.0 * DAY, words: "a hammer", n: 1, most: 900, ..Default::default() }).len(), 1);
    }

    /// Three thousand things to look through, at every thought: that is not to be noticed.
    #[test]
    fn it_is_quick() {
        let mut p = Past::default();
        for i in 0..KEPT {
            p.keep(Episode::new(i as f64 * 11.0, Sort::Lived, format!("On that day number {i} somebody called Name{} brought {} planks to the yard behind the mill", i % 97, i % 13), 0.3, vec![(i % 97) as Id + 2]));
        }
        let t = std::time::Instant::now();
        for k in 0..20 {
            assert!(!p.recall(&Cue { now: 1e6, about: &[k + 2], words: "who brought the planks to the mill, and for whom?", place: None, n: 10, most: 2400 }).is_empty());
        }
        let ms = t.elapsed().as_secs_f32() * 50.0;
        println!("{ms:.2} ms a time");
        assert!(ms < 60.0, "{ms} ms (unoptimised)");
    }
}
