use bloom_mill::score::Voice;
use bloom_mill::station::{Line, Temper};
use super::words::{AFTER, CREW, HANGING, KEEPERS, OWNERS, PRESSED, RIDING, SHELVED};
use crate::rng::Rng;
/// What there is to fill in, as far as whoever speaks knows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    v: Vec<(&'static str, String)>,
}
impl Known {
    pub fn new() -> Known {
        Known::default()
    }
    /// They know that. (What is empty is not known.)
    pub fn with(mut self, slot: &'static str, what: impl Into<String>) -> Known {
        self.set(slot, what);
        self
    }
    pub fn maybe(mut self, slot: &'static str, what: Option<String>) -> Known {
        if let Some(w) = what { self.set(slot, w); }
        self
    }
    pub fn set(&mut self, slot: &'static str, what: impl Into<String>) {
        let what = what.into();
        self.v.retain(|q| q.0 != slot);
        if !what.is_empty() { self.v.push((slot, what)); }
    }
    pub fn get(&self, slot: &str) -> Option<&str> {
        self.v.iter().find(|q| q.0 == slot).map(|q| q.1.as_str())
    }
}

/// The line with everything in its place; nothing, if there is something in it that they do not know.
pub fn fill(line: &str, k: &Known) -> Option<String> {
    let mut out = String::with_capacity(line.len() + 16);
    let mut rest = line;
    while let Some(i) = rest.find('{') {
        let j = i + rest[i..].find('}')?;
        out.push_str(&rest[..i]);
        let what = k.get(&rest[i + 1..j])?;
        // (at the beginning of a sentence it begins as sentences do)
        let first = out.is_empty() || out.ends_with(". ") || out.ends_with("? ") || out.ends_with("! ");
        let mut c = what.chars();
        match c.next() {
            Some(a) if first => { out.extend(a.to_uppercase()); out.push_str(c.as_str()); }
            _ => out.push_str(what),
        }
        // (a sentence that is said within a sentence has brought its own full stop)
        rest = &rest[j + 1..];
        if out.ends_with(['.', '!', '?']) && rest.starts_with('.') { rest = &rest[1..]; }
    }
    out.push_str(rest);
    Some(out)
}

/// How readily somebody who is like that says something that was written for somebody who is like this.
fn near(is: Temper, said: Temper) -> f32 {
    use Temper::*;
    if is == said { return 3.0; }
    match (is, said) {
        (_, Any) => 1.0,
        // whoever talks so as not to hear also warns, and whoever is too proud to beg does not do it; whoever has given up says least of all
        (Pleads, Talks) | (Talks, Pleads) | (Pleads, Bargains) | (Bargains, Pleads) => 0.35,
        (Talks, Warns) | (Warns, Talks) | (Proud, Warns) | (Fights, Warns) => 0.3,
        (Fond, Keen) | (Keen, Fond) => 0.2,
        (Sour, Exact) | (Exact, Sour) => 0.15,
        _ => 0.0,
    }
}

/// One of them, about that, by somebody who is like that; and not one of those they have said just now.
pub fn pick(from: &[&[Line]], who: Voice, about: &str, temper: Temper, k: &Known, said: &dyn Fn(&str) -> bool, r: &mut Rng) -> Option<String> {
    let all = || from.iter().flat_map(|v| v.iter()).filter(|l| l.who == who && l.about == about);
    let good = |odd: f32| -> Vec<(f32, String)> {
        all().filter_map(|l| {
            let w = near(temper, l.temper).max(odd);
            if w <= 0.0 { return None; }
            let t = fill(l.text, k)?;
            let w = if said(&t) { w * 0.02 } else { w };
            Some((w, t))
        }).collect()
    };
    let mut v = good(0.0);
    // (somebody has to say something, and nobody has written anything for the like of them)
    if v.is_empty() { v = good(0.1); }
    if v.is_empty() { return None; }
    let w: Vec<f32> = v.iter().map(|q| q.0).collect();
    Some(v.swap_remove(r.weighted(&w)).1)
}
/// Is there anything to be said about it at all, by that sort of voice?
pub fn has(from: &[&[Line]], who: Voice, about: &str) -> bool {
    from.iter().flat_map(|v| v.iter()).any(|l| l.who == who && l.about == about)
}
/// How many times, in words.
pub fn times(n: u32) -> String {
    const N: [&str; 21] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
    N.get(n as usize).map_or_else(|| n.to_string(), |s| s.to_string())
}


/// Two or three things in a row, as one says them: a, b and c.
pub fn listed(v: &[&str]) -> String {
    match v { [] => String::new(), [a] => a.to_string(), [rest @ .., last] => format!("{} and {last}", rest.join(", ")) }
}

#[cfg(test)]
mod tests {
    use super::super::words::BROUGHT;
    use super::*;

    const ALL: [&[Line]; 9] = [HANGING, RIDING, PRESSED, SHELVED, AFTER, CREW, OWNERS, BROUGHT, KEEPERS];
    fn known() -> Known {
        let mut k = Known::new();
        for s in ["name", "you", "other", "dear"] { k.set(s, "Winifred"); }
        for (s, w) in [("no", "4711"), ("bay", "the collar"), ("n", "three"), ("know", "the baker has a second set of books"), ("part", "arm"), ("hook", "nine"), ("day", "morning"), ("today", "Moonday"), ("they", "she"), ("them", "her"), ("their", "her"), ("state", "one arm, no legs, awake"), ("when", "yesterday, at four"), ("others", "Bess, Rusty and somebody who would not say"), ("long", "eleven years")] { k.set(s, w); }
        k
    }

    /// Short, whole, and nothing in them that has no meaning here. (The word for the things that come at night is not a word for these.)
    #[test]
    fn what_is_said_there_can_be_said() {
        let k = known();
        let mut seen: std::collections::BTreeMap<&str, &str> = Default::default();
        for l in ALL.iter().flat_map(|v| v.iter()) {
            let t = fill(l.text, &k).unwrap_or_else(|| panic!("nobody knows what belongs into '{}'", l.text));
            assert!(t.ends_with(['.', '?', '!']) && !t.contains("..") && !t.contains("  ") && !t.contains('{'), "{t}");
            assert!(l.text.chars().count() <= 130, "too long to be said there: {}", l.text);
            assert!(!t.to_lowercase().contains("machine"), "{t}");
            assert!(t.chars().next().is_some_and(|c| !c.is_lowercase()), "{t}");
            if let Some(other) = seen.insert(l.text, l.about) { panic!("'{}' is said about {} and about {other}", l.text, l.about); }
        }
        assert!(seen.len() > 330, "{}", seen.len());
    }
    /// For everything that there is to be said about there is something for everybody, in one of the ways that they have.
    #[test]
    fn everybody_finds_words() {
        let mut r = Rng::new(3);
        let k = known();
        let victims = [Temper::Pleads, Temper::Bargains, Temper::Fights, Temper::Talks, Temper::Warns, Temper::Proud, Temper::Numb];
        let hands = [Temper::Exact, Temper::Fond, Temper::Sour, Temper::Soft, Temper::Keen];
        for v in ALL {
            let mut about: Vec<(Voice, &str)> = v.iter().map(|l| (l.who, l.about)).collect();
            about.dedup();
            for (who, a) in about {
                for t in if who == Voice::Staff { &hands[..] } else { &victims[..] } {
                    let mut said: Vec<String> = vec![];
                    for _ in 0..3 {
                        let l = pick(&[v], who, a, *t, &k, &|x| said.iter().any(|s| s == x), &mut r).unwrap_or_else(|| panic!("{t:?} has nothing to say about {a}"));
                        said.push(l);
                    }
                }
            }
        }
    }
    /// Nobody says what they do not know.
    #[test]
    fn whoever_does_not_know_does_not_say() {
        assert_eq!(fill("That's {other}. Up there.", &Known::new()), None);
        assert_eq!(fill("{bay}. You will hear two clips.", &Known::new().with("bay", "the collar")).as_deref(), Some("The collar. You will hear two clips."));
        assert_eq!(fill("I know one. {know}. There's more.", &Known::new().with("know", "he waters the milk.")).as_deref(), Some("I know one. He waters the milk. There's more."));
        assert_eq!(fill("Not {bay}.", &Known::new().with("bay", "")), None);
        let mut r = Rng::new(9);
        for _ in 0..200 {
            let l = pick(&[HANGING], Voice::Victim, "ahead", Temper::Proud, &Known::new(), &|_| false, &mut r).expect("something without a name in it");
            assert!(!l.contains('{') && !l.contains("collar"));
        }
    }
    /// And nobody says the same thing twice running, if there is anything else.
    #[test]
    fn not_twice_running() {
        let (mut r, k) = (Rng::new(4), known());
        let (mut last, mut again) = (String::new(), 0);
        for _ in 0..400 {
            let l = pick(&[CREW], Voice::Staff, "begged", Temper::Sour, &k, &|x| x == last, &mut r).expect("something");
            again += (l == last) as u32;
            last = l;
        }
        assert!(again < 20, "{again} times out of four hundred");
    }
}
