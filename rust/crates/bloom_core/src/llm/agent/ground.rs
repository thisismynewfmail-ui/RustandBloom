//! Plain words, and what in the world they are about.
//!
//! A plan is written the way anybody would write it: *Ask Toma at the Crooked Kettle at seven whether he would see to the roof*. What the
//! world has to know of that is with whom, where, when, and whether one can do it without thinking. All of it is read out of the words
//! here, against what there really is: the people they know and those who are standing about, the houses of the town, the hours of the
//! day. Whatever is not in it is simply left open, for the mind to see to when it has got that far. Nothing is ever refused for the way it
//! is put; a step of which nothing can be made out is still a step.
//!
//! [`doubts`] is the other half: what speaks against it, as far as somebody could know. The shop is shut at that hour; that is more money
//! than they have; whoever it is lives in another town. It is said to them before they set out, and they may make of it what they like.

use super::aims::{Kind, Step};
use crate::civ::arch::{self, *};
use crate::life::item::{self, What};
use crate::life::mind::Goal;
use crate::life::person::{Id, *};
use crate::life::society::Society;
use crate::life::stage::Stage;
use crate::time::{DAY, DAYS, HOUR};

/// What the body can see to by itself. The words are looked for in this order.
const BODY: &[(&str, Goal)] = &[
    ("go to bed", Goal::Sleep), ("sleep", Goal::Sleep), ("take a nap", Goal::Sleep), ("nap", Goal::Sleep), ("turn in", Goal::Sleep), ("lie down", Goal::Sleep),
    ("go to work", Goal::Work), ("get to work", Goal::Work), ("open the shop", Goal::Work), ("open up the shop", Goal::Work), ("finish my shift", Goal::Work), ("do my shift", Goal::Work), ("mind the shop", Goal::Work), ("keep working", Goal::Work), ("work", Goal::Work),
    ("have breakfast", Goal::Eat), ("have lunch", Goal::Eat), ("have dinner", Goal::Eat), ("have supper", Goal::Eat), ("eat", Goal::Eat), ("get some food", Goal::Eat), ("find something to eat", Goal::Eat), ("a meal", Goal::Eat),
    ("go out for the evening", Goal::Drinkup), ("go out drinking", Goal::Drinkup), ("have a few drinks", Goal::Drinkup), ("get drunk", Goal::Drinkup), ("have a beer", Goal::Drinkup),
    ("have a drink", Goal::Drink), ("drink water", Goal::Drink), ("drink", Goal::Drink), ("wash", Goal::Wash), ("bathe", Goal::Wash), ("have a bath", Goal::Wash), ("clean up", Goal::Wash),
    ("sit down", Goal::Rest), ("rest", Goal::Rest), ("relax", Goal::Rest), ("put my feet up", Goal::Rest), ("pray", Goal::Worship), ("worship", Goal::Worship), ("light a candle", Goal::Worship),
    ("read a book", Goal::Read), ("read for", Goal::Read), ("reading", Goal::Read), ("read", Goal::Read), ("mourn", Goal::Mourn), ("grieve", Goal::Mourn), ("visit the grave", Goal::Mourn), ("graveside", Goal::Mourn),
    ("explore", Goal::Explore), ("scout", Goal::Explore), ("gather", Goal::Forage), ("forage", Goal::Forage), ("go hunting", Goal::Forage), ("collect wood", Goal::Forage), ("chop wood", Goal::Forage),
    ("keep watch", Goal::Guard), ("stand guard", Goal::Guard), ("patrol", Goal::Guard), ("hide", Goal::Hide), ("lie low", Goal::Hide), ("stay out of sight", Goal::Hide), ("be alone", Goal::Solitude), ("get away from everybody", Goal::Solitude), ("time to myself", Goal::Solitude),
    ("play music", Goal::Busk), ("busk", Goal::Busk), ("help build", Goal::Build), ("help with the building", Goal::Build), ("lend a hand at the site", Goal::Build), ("see a doctor", Goal::Heal), ("see the doctor", Goal::Heal), ("get treated", Goal::Heal), ("get my wounds", Goal::Heal),
    ("charge", Goal::Charge), ("fill up at", Goal::Charge), ("plug in", Goal::Charge), ("find a socket", Goal::Charge), ("have fun", Goal::Fun), ("enjoy myself", Goal::Fun), ("go to the theatre", Goal::Fun), ("play cards", Goal::Fun),
    ("stroll", Goal::Stroll), ("take a walk", Goal::Stroll), ("go for a walk", Goal::Stroll), ("wander", Goal::Stroll), ("take the air", Goal::Stroll), ("clear my head", Goal::Stroll), ("do the shopping", Goal::Shop), ("go shopping", Goal::Shop),
];
/// What one has to be there for with one's wits.
const WITS: &[&str] = &[
    "ask", "tell", "talk", "speak", "say", "meet", "apologi", "confront", "thank", "invite", "warn", "persuade", "convince", "negotiate", "haggle", "bargain", "propose", "court", "confess", "explain", "promise", "agree", "offer", "sell", "buy", "purchase", "hire", "pay", "lend", "borrow", "repay",
    "give", "bring", "deliver", "hand over", "take back", "collect", "fetch", "pick up", "return the", "post a", "pin a", "put up", "advertise", "write", "send", "ring", "call", "message", "order", "make", "craft", "bake", "forge", "mend", "repair", "fix", "treat", "bandage", "heal", "steal",
    "rob", "attack", "kill", "fight", "threaten", "follow", "spy", "watch who", "find out", "check", "look for", "look at", "look into", "search", "inspect", "investigate", "decide", "think", "consider", "choose", "plan", "read the board", "read the notice", "notice board", "compare", "count", "learn", "teach", "show",
    "switch", "free", "set free", "marry", "comfort", "console", "help", "report", "sign", "settle", "visit", "see if", "see whether", "see about", "try", "convince", "gift", "surprise",
];
/// Another word for a sort of house.
const HOUSES: &[(&str, &[u16])] = &[
    ("pub", &[TAVERN, INN]), ("tavern", &[TAVERN, INN]), ("inn", &[INN, TAVERN]), ("bar", &[TAVERN, NOODLES, CLUB]), ("nightclub", &[CLUB]), ("club", &[CLUB]), ("casino", &[CASINO]), ("cafe", &[CAFE, TEAHOUSE]), ("coffee house", &[CAFE]), ("tea house", &[TEAHOUSE]), ("restaurant", &[RESTAURANT, TAVERN, NOODLES]),
    ("noodle", &[NOODLES]), ("hotel", &[HOTEL, INN]), ("bakery", &[BAKERY]), ("baker", &[BAKERY]), ("butcher", &[BUTCHER]), ("grocer", &[GROCER, GENERAL, MART]), ("general store", &[GENERAL, MART]), ("store", &[GENERAL, MART, GROCER]), ("market", &[MARKET_HALL, GENERAL, GROCER]), ("tailor", &[TAILOR]), ("cobbler", &[COBBLER]),
    ("jeweller", &[JEWELLER]), ("bookshop", &[BOOKSHOP]), ("florist", &[FLORIST]), ("barber", &[BARBER]), ("apothecary", &[PHARMACY]), ("pharmacy", &[PHARMACY]), ("ironmonger", &[TOOLSHOP]), ("tool shop", &[TOOLSHOP]), ("arms dealer", &[ARMS, SMITHY]), ("gunsmith", &[ARMS]), ("pawnbroker", &[PAWN]), ("pawn shop", &[PAWN]),
    ("electronics", &[ELECTRONICS]), ("android works", &[ANDROID_FACTORY]), ("android shop", &[ANDROID_FACTORY, ELECTRONICS]), ("android factory", &[ANDROID_FACTORY]), ("scrapyard", &[RECYCLER]), ("scrap yard", &[RECYCLER]), ("scrap works", &[RECYCLER]), ("smithy", &[SMITHY]), ("forge", &[SMITHY]), ("carpenter", &[JOINERY]),
    ("church", &[CHAPEL, CATHEDRAL, TEMPLE, SHRINE]), ("chapel", &[CHAPEL, CATHEDRAL]), ("temple", &[TEMPLE, SHRINE, PAGODA]), ("shrine", &[SHRINE, TEMPLE]), ("graveyard", &[GRAVEYARD]), ("cemetery", &[GRAVEYARD]), ("hospital", &[HOSPITAL, CLINIC]), ("clinic", &[CLINIC, HOSPITAL]), ("healer", &[CLINIC, HOSPITAL]), ("doctor", &[CLINIC, HOSPITAL]),
    ("watch house", &[WATCH_HOUSE, BARRACKS]), ("police", &[WATCH_HOUSE]), ("guard house", &[WATCH_HOUSE, BARRACKS]), ("town hall", &[TOWN_HALL]), ("library", &[LIBRARY]), ("school", &[SCHOOL, ACADEMY]), ("post office", &[POST_OFFICE]), ("bank", &[BANK]), ("museum", &[MUSEUM]), ("bath house", &[BATHHOUSE]), ("baths", &[BATHHOUSE]),
    ("bathhouse", &[BATHHOUSE]), ("theatre", &[THEATRE, MUSIC_HALL]), ("music hall", &[MUSIC_HALL]), ("arcade", &[ARCADE]), ("park", &[PARK]), ("well", &[WELLHOUSE]), ("garage", &[GARAGE]), ("station", &[STATION]), ("tram stop", &[TRAM_STOP]), ("field", &[FIELD]), ("orchard", &[ORCHARD]), ("wharf", &[WHARF]), ("harbour", &[WHARF]),
];
const NUMBERS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
/// Words for an hour, and whether they need a word before them to be one ("in the morning", and not "good morning").
const HOURS: &[(&str, f32, bool)] = &[
    ("dawn", 6.0, true), ("sunrise", 6.0, true), ("breakfast", 7.5, true), ("morning", 8.5, true), ("noon", 12.0, false), ("midday", 12.0, false), ("lunchtime", 12.5, false), ("lunch", 12.5, true), ("afternoon", 15.0, true), ("dusk", 18.5, true), ("sunset", 18.5, true), ("supper", 19.0, true), ("dinner", 19.0, true),
    ("evening", 19.0, true), ("tonight", 20.0, false), ("nightfall", 20.5, false), ("midnight", 23.8, false), ("night", 21.0, true),
];

/// The lines of a plan, whatever they were numbered or strung together with.
pub fn lines(t: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let t = t.replace("\\n", "\n");
    for l in t.lines() {
        // (several on one line: `1. This 2. That`)
        let mut parts: Vec<String> = vec![String::new()];
        let w: Vec<&str> = l.split_whitespace().collect();
        let marks = |i: usize| w.get(i).is_some_and(|x| { let n = x.trim_end_matches(['.', ')', ':']); n.len() < x.len() && n.parse::<u32>().is_ok_and(|n| n < 20) && i + 1 < w.len() });
        for (i, x) in w.iter().enumerate() {
            if marks(i + 1) && x.trim_matches(['*', '-', '#']).eq_ignore_ascii_case("step") {
                continue;
            }
            let mark = marks(i);
            if mark && !parts.last().is_some_and(|p| p.is_empty()) {
                parts.push(String::new());
            }
            if !mark {
                let p = parts.last_mut().expect("there is one");
                if !p.is_empty() { p.push(' '); }
                p.push_str(x);
            }
        }
        for p in parts {
            v.extend(p.split(';').map(tidy).filter(|x| x.chars().filter(|c| c.is_alphabetic()).count() > 2));
        }
    }
    // two things in one breath are two steps, if both of them are something to do
    let mut out = vec![];
    for l in v {
        let mut rest = l.as_str();
        while let Some((a, b)) = [", and then ", " and then ", ", then ", ". Then ", ". "].iter().filter_map(|c| rest.find(c).map(|i| (i, i + c.len()))).min_by_key(|x| x.0) {
            let (one, two) = (&rest[..a], &rest[b..]);
            // ("Ask Mr. Harl" is one thing)
            let short = one.split_whitespace().next_back().is_some_and(|w| matches!(w, "Mr" | "Mrs" | "Ms" | "Dr" | "St" | "no" | "No"));
            if short || !is_a_deed(one) || !is_a_deed(two) {
                break;
            }
            out.push(tidy(one));
            rest = two;
        }
        out.push(tidy(rest));
    }
    out.truncate(8);
    out
}
/// Without the number, the dash, the stars and the quotes round it.
fn tidy(t: &str) -> String {
    let mut s = t.trim().trim_matches(['*', '"', '\'', '`', '-', '•', ' ']).trim();
    for w in ["step ", "Step "] {
        if let Some(r) = s.strip_prefix(w) {
            s = r.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches([':', '.', ')', ' ', '-']);
        }
    }
    let r = s.trim_start_matches(|c: char| c.is_ascii_digit());
    if r.len() < s.len() && r.starts_with(['.', ')', ':']) {
        s = r.trim_start_matches(['.', ')', ':', ' ']);
    }
    let s = s.trim_start_matches(['*', '-', ' ']).trim_end_matches(['*', ' ', ',']);
    super::super::wire::one_line(s, 200)
}
fn low(t: &str) -> String {
    format!(" {} ", t.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == ':' || c == '\'')).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
}
/// Is a word in it, as it stands or as it is bent: `ask`, `asks`, `asking`? (But *planks* are no *plan*.)
fn has(l: &str, w: &str) -> bool {
    l.match_indices(&format!(" {w}")).any(|(i, m)| {
        let end = l[i + m.len()..].split(' ').next().unwrap_or("");
        w.ends_with("apologi") || matches!(end, "" | "s" | "es" | "ed" | "d" | "ing" | "ting" | "ning" | "ping" | "ling" | "ging" | "'s" | "ch")
    })
}
fn is_a_deed(t: &str) -> bool {
    let l = low(t);
    WITS.iter().any(|w| has(&l, w)) || BODY.iter().any(|w| has(&l, w.0)) || has(&l, "go to") || has(&l, "wait") || has(&l, "walk") || has(&l, "head") || has(&l, "return")
}

/// The hour that is meant, if there is one in it.
pub fn hour_of(t: &str) -> Option<f32> {
    let l = low(t);
    let w: Vec<&str> = l.split_whitespace().collect();
    let late = ["evening", "afternoon", "tonight", "night", "pm"].iter().any(|x| w.contains(x));
    let early = ["morning", "am", "dawn"].iter().any(|x| w.contains(x));
    let of = |h: f32| if h < 12.0 && late && !early { h + 12.0 } else { h };
    let number = |x: &str| x.parse::<u32>().ok().or_else(|| NUMBERS.iter().position(|n| *n == x).map(|n| n as u32)).filter(|n| *n <= 24);
    for (i, x) in w.iter().enumerate() {
        let next = w.get(i + 1).copied().unwrap_or("");
        let prev = if i > 0 { w[i - 1] } else { "" };
        if let Some((h, m)) = x.split_once(':') {
            if let (Ok(h), Ok(m)) = (h.parse::<u32>(), m.parse::<u32>()) {
                if h <= 24 && m < 60 {
                    let h = h as f32 + m as f32 / 60.0;
                    return Some(if next == "pm" && h < 12.0 { h + 12.0 } else if next == "am" && h >= 12.0 { h - 12.0 } else { h } % 24.0);
                }
            }
        }
        for (s, k) in [("pm", 12.0), ("am", 0.0)] {
            if let Some(h) = x.strip_suffix(s).and_then(|h| h.parse::<u32>().ok()).filter(|h| (1..=12).contains(h)) {
                return Some((h % 12) as f32 + k);
            }
        }
        if let Some(n) = number(x) {
            if matches!(next, "o'clock" | "oclock") || matches!(next, "am" | "pm") {
                return Some(if next == "pm" { (n % 12) as f32 + 12.0 } else if next == "am" { (n % 12) as f32 } else { of(n as f32) } % 24.0);
            }
            let half = prev == "past" && i > 1 && w[i - 2] == "half";
            // ("at 7", and not "at 7 coins")
            let on = matches!(next, "" | "in" | "on" | "to" | "go" | "and" | "or" | "with" | "for" | "sharp" | "tomorrow" | "tonight" | "today" | "this" | "the" | "every" | "at" | "i" | "we" | "when" | "ask" | "meet" | "eat" | "until" | "till" | "about");
            if half || matches!(prev, "at" | "by" | "around" | "until" | "till" | "after" | "before") && on {
                return Some((of(n as f32) + half as u8 as f32 * 0.5) % 24.0);
            }
        }
    }
    HOURS.iter().filter_map(|(n, h, needs)| {
        let i = w.iter().position(|x| x == n)?;
        let prev = if i > 0 { w[i - 1] } else { "" };
        (!needs || matches!(prev, "in" | "this" | "the" | "tomorrow" | "by" | "at" | "until" | "till" | "every" | "next" | "late" | "early" | "after" | "before" | "around" | "during" | "over")).then_some((i, *h))
    }).min_by_key(|x| x.0).map(|x| x.1)
}
/// Not before then: *tomorrow*, *in three hours*, *on Ashday*. Nought, for no such thing.
pub fn from_when(t: &str, now: f64) -> f64 {
    let l = low(t);
    let today = (now / DAY).floor() * DAY;
    if l.contains(" day after tomorrow ") {
        return today + 2.0 * DAY;
    }
    if l.contains(" tomorrow ") {
        return today + DAY;
    }
    if l.contains(" next week ") {
        return today + 7.0 * DAY;
    }
    let w: Vec<&str> = l.split_whitespace().collect();
    for k in 0..w.len().saturating_sub(2) {
        if !matches!(w[k], "in" | "for" | "wait") {
            continue;
        }
        let n = w[k + 1].parse::<f64>().ok().or_else(|| NUMBERS.iter().position(|n| *n == w[k + 1]).map(|n| n as f64)).or_else(|| matches!(w[k + 1], "a" | "an").then_some(1.0)).or_else(|| (w[k + 1] == "half").then_some(0.5)).filter(|n| *n <= 400.0);
        let Some(n) = n else { continue };
        let unit = if w[k + 2] == "an" { w.get(k + 3).copied().unwrap_or("") } else { w[k + 2] };
        if unit.starts_with("hour") {
            return now + n * HOUR;
        }
        if unit.starts_with("minute") {
            return now + n;
        }
        if unit.starts_with("day") && w[k] != "for" {
            return today + n * DAY;
        }
        if unit.starts_with("week") && w[k] != "for" {
            return today + 7.0 * n * DAY;
        }
    }
    if let Some(d) = DAYS.iter().position(|d| has(&l, &d.to_lowercase())) {
        let at = (now / DAY).floor() as i64;
        let on = (d as i64 - at).rem_euclid(7);
        return today + if on == 0 { 0.0 } else { on as f64 * DAY };
    }
    0.0
}

/// What the body does about it, if the body can: and whether it takes one's wits besides.
pub fn deed_of(t: &str) -> (Option<Goal>, bool) {
    let l = low(t);
    // (one reads a book with one's body, and a notice board with one's wits; and to go and work *something out* is not to go to work)
    let l = l.replace(" work out ", " think ").replace(" homework ", " think ").replace(" for work ", " ").replace(" after work ", " ").replace(" before work ", " ").replace(" at work ", " ").replace(" some work ", " ").replace(" a drink ", " a drinks ").replace(" have a drinks ", " have a drink ");
    let wits = WITS.iter().any(|w| has(&l, w));
    let body = BODY.iter().filter_map(|(w, g)| l.find(&format!(" {w}")).filter(|i| l[i + 1 + w.len()..].starts_with([' ', 's', 'i', '\''])).map(|i| (i, -(w.len() as i32), *g))).min_by_key(|x| (x.0, x.1)).map(|x| x.2);
    (body, wits)
}

/// Whoever is named in it: by name, by what they are to them, or by their trade.
pub fn whom(st: &Stage, who: Id, t: &str) -> Option<Id> {
    let s = &st.soc;
    let q = s.p(who);
    let l = low(t);
    for (w, k) in [("wife", Kin::Spouse), ("husband", Kin::Spouse), ("spouse", Kin::Spouse), ("mother", Kin::Parent), ("father", Kin::Parent), ("mum", Kin::Parent), ("dad", Kin::Parent), ("son", Kin::Child), ("daughter", Kin::Child), ("child", Kin::Child), ("brother", Kin::Sibling), ("sister", Kin::Sibling), ("sweetheart", Kin::Sweetheart), ("boss", Kin::Boss), ("employer", Kin::Boss)] {
        if l.contains(&format!(" my {w} ")) || l.contains(&format!(" my {w}'s ")) {
            let male = match w { "husband" | "father" | "dad" | "son" | "brother" => Some(true), "wife" | "mother" | "mum" | "daughter" | "sister" => Some(false), _ => None };
            let hit = q.ties.iter().filter(|x| x.kin == k && s.people.get(x.who as usize).is_some_and(|p| male.is_none_or(|m| p.male == m))).max_by(|a, b| (s.p(a.who).alive() as u8 as f32 + a.like).total_cmp(&(s.p(b.who).alive() as u8 as f32 + b.like)));
            if let Some(x) = hit {
                return Some(x.who);
            }
        }
    }
    if [" the traveller ", " the traveler ", " the stranger "].iter().any(|w| l.contains(w)) {
        return Some(PLAYER);
    }
    // ---- names: whoever is near or known, by the first name they go by; the first that is said is the one that is meant
    let at: glam::Vec3 = st.get(who).map_or(s.whereabouts(who).into(), |a| a.pos);
    let near: Vec<Id> = st.near(at, 40.0).filter(|x| x.id != who && x.id < crate::life::beast::BEAST0).map(|x| x.id).collect();
    let all = q.ties.iter().map(|t| t.who).chain(near).filter(|i| *i != who && (*i as usize) < s.people.len());
    let mut best: Option<(bool, usize, i32, Id)> = None;
    for i in all {
        let o = s.p(i);
        let g = o.given.to_lowercase();
        if g.is_empty() {
            continue;
        }
        let hit = l.find(&format!(" {g} ")).or_else(|| l.find(&format!(" {g}'s ")));
        let Some(k) = hit else { continue };
        let f = o.family.to_lowercase();
        let full = !f.is_empty() && l.contains(&format!(" {f}"));
        // (of two of that name, whoever is meant by both names; then whoever they know better, or have before them)
        let know = q.tie(i).map_or(0.0, |t| t.known + t.like.abs() + (t.kin != Kin::None) as u8 as f32) + st.shade(i).map_or(0.0, |s| (1.2 - (s.pos - at).length() * 0.04).max(0.0));
        let c = (!full, k, -(know * 100.0) as i32, i);
        if best.is_none_or(|b| (c.0, c.1, c.2) < (b.0, b.1, b.2)) {
            best = Some(c);
        }
    }
    if let Some(b) = best {
        return Some(b.3);
    }
    // ---- somebody of the town whom they do not know: both names, or one that nobody else has
    let words: Vec<&str> = t.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\'')).filter(|w| w.chars().next().is_some_and(char::is_uppercase) && w.len() > 2).collect();
    if !words.is_empty() {
        let folk = &s.towns[q.town as usize].folk;
        let lows: Vec<String> = words.iter().map(|w| w.trim_end_matches("'s").to_lowercase()).collect();
        let both = folk.iter().copied().find(|i| *i != who && { let o = s.p(*i); lows.contains(&o.given.to_lowercase()) && lows.contains(&o.family.to_lowercase()) });
        if both.is_some() {
            return both;
        }
        let one: Vec<Id> = folk.iter().copied().filter(|i| *i != who && lows.contains(&s.p(*i).given.to_lowercase())).take(2).collect();
        if one.len() == 1 {
            return Some(one[0]);
        }
    }
    // ---- "the smith", "a carpenter"
    let me = s.p(who).at;
    let far = |i: Id| { let a = s.whereabouts(i); (a[0] - me[0]).hypot(a[2] - me[2]) };
    let of: Vec<Id> = s.towns[q.town as usize].folk.iter().copied().filter(|i| *i != who && { let r = s.p(*i).role; !matches!(r, Role::None | Role::Child | Role::Stock) && [" the ", " a ", " an ", " some ", " our "].iter().any(|a| l.contains(&format!("{a}{} ", r.title()))) }).collect();
    of.into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b)))
}

/// A house that is meant: by the name over its door, by what it is to them, or by what sort of house it is.
pub fn whereto(s: &Society, who: Id, t: &str) -> Option<(u16, u16)> {
    let q = s.p(who);
    let l = low(t);
    let (home, work) = (q.home.map(|h| (h.town, h.lot)), q.post.map(|h| (h.town, h.lot)));
    // by name, the longest first
    let named = s.lots.iter().filter(|(l, f)| l.0 == q.town && f.name.chars().count() > 4 && s.land.stands(**l)).filter(|(_, f)| { let n = low(&f.name); l.contains(&n) || n.strip_prefix(" the ").is_some_and(|n| n.trim().len() > 4 && l.contains(&format!(" {n}"))) }).max_by_key(|(l, f)| (f.name.len(), std::cmp::Reverse(**l))).map(|(l, _)| *l);
    if named.is_some() {
        return named;
    }
    if [" at home ", " go home ", " my home ", " my house ", " my room ", " home "].iter().any(|w| l.contains(w)) && home.is_some() && !l.contains(" 's home ") {
        return home;
    }
    if [" my shop ", " my work ", " my bench ", " the shop ", " at work ", " my counter "].iter().any(|w| l.contains(w)) && work.is_some() {
        return work;
    }
    let at = q.at;
    let lots = &s.land.towns.get(q.town as usize)?.lots;
    let nearest = |of: &dyn Fn(u16) -> bool| {
        (0..lots.len() as u16).map(|i| (q.town, i)).filter(|p| s.land.stands(*p) && of(s.arch(*p)) && !s.dead_ends.get(&(who, *p)).is_some_and(|t| *t > s.clock.t)).min_by(|a, b| {
            let d = |p: &(u16, u16)| { let e = s.entry(*p); (e[0] - at[0]).hypot(e[2] - at[2]) };
            d(a).total_cmp(&d(b))
        })
    };
    // (a word for the house, or the sort of house as the town calls it)
    let mut hits: Vec<(usize, usize, &[u16])> = HOUSES.iter().filter_map(|(w, a)| l.find(&format!(" {w}")).filter(|i| l[i + 1 + w.len()..].starts_with([' ', 's', '\''])).map(|i| (i, usize::MAX - w.len(), *a))).collect();
    hits.sort_unstable_by_key(|h| (h.0, h.1));
    for (_, _, sorts) in hits {
        for a in sorts {
            if let Some(p) = nearest(&|x| arch::kin(x) == *a || x == *a) {
                return Some(p);
            }
        }
    }
    let own: Vec<u16> = (0..arch::ARCHES.len() as u16).filter(|a| { let n = arch::ARCHES[*a as usize].name; n.len() > 4 && !matches!(arch::ARCHES[*a as usize].cat, Cat::Home) && l.contains(&format!(" {n} ")) }).collect();
    if own.is_empty() { None } else { nearest(&|x| own.contains(&x)) }
}

/// One step, tied to the world as far as it goes.
pub fn step(st: &Stage, who: Id, t: &str) -> Step {
    let s = &st.soc;
    let now = s.clock.t;
    let mut o = Step { text: tidy(t), hour: hour_of(t).unwrap_or(-1.0), from: from_when(t, now), ..Default::default() };
    let l = low(t);
    let (goal, wits) = deed_of(t);
    (o.who, o.lot) = (whom(st, who, t).unwrap_or(0), whereto(s, who, t));
    let waits = [" wait ", " wait for ", " wait until ", " see what ", " see who ", " give it "].iter().any(|w| l.contains(w)) && !l.contains(" wait on ");
    if waits && !l.contains(" ask ") {
        o.kind = Kind::Wait;
        // (nobody waits for ever)
        o.till = if o.from > now { o.from } else if o.hour >= 0.0 { let d = (o.hour as f64 * HOUR - now.rem_euclid(DAY)).rem_euclid(DAY); now + d } else { now + if o.who != 0 { 20.0 * HOUR } else { 30.0 * HOUR } };
        (o.from, o.hour) = (0.0, -1.0);
        return o;
    }
    o.goal = goal.filter(|g| (*g != Goal::Charge || s.p(who).made()) && may(s, who, *g));
    o.kind = if o.goal.is_some() && !wits { Kind::Body } else { Kind::Mind };
    if o.kind == Kind::Body && o.goal == Some(Goal::Work) {
        // (one's work is where one's work is)
        o.lot = s.p(who).post.map(|p| (p.town, p.lot)).or(o.lot);
    }
    if o.kind == Kind::Mind && o.goal.is_none() && o.who == 0 && o.lot.is_none() && [" go to ", " walk to ", " head to ", " return to ", " head back "].iter().any(|w| l.contains(w)) && !wits {
        // somewhere of which nobody knows where it is: a turn about the town, and one's eyes open
        o.goal = Some(Goal::Stroll);
    }
    o
}
/// Is that for somebody of their age and sort at all? (`Society::intend` asks it again.)
fn may(s: &Society, who: Id, g: Goal) -> bool {
    let q = s.p(who);
    let grown = q.adult(&s.clock);
    match g {
        Goal::Drinkup | Goal::Court | Goal::Revel | Goal::Steal | Goal::Guard => grown && !(q.made() && matches!(g, Goal::Drinkup | Goal::Court | Goal::Steal)),
        Goal::Sleep | Goal::Eat | Goal::Drink | Goal::Relieve | Goal::Wash | Goal::Heal => !q.made(),
        Goal::Work => q.post.is_some(),
        _ => true,
    }
}
/// The way there, for a step for which one has to be there with one's wits: what the feet are about, that does nothing else.
pub fn way_there(s: &Society, st: &Step) -> Goal {
    if st.who != 0 {
        return Goal::Chat;
    }
    match st.lot.map(|l| s.arch(l)) {
        Some(a) if crate::life::society::serves(a).contains(&Goal::Shop) => Goal::Shop,
        Some(a) if crate::life::society::serves(a).contains(&Goal::Refit) || arch::kin(a) == ANDROID_FACTORY => Goal::Stroll,
        Some(a) if arch::ARCHES[a as usize].cat == Cat::Table || arch::ARCHES[a as usize].cat == Cat::Home => Goal::Rest,
        _ => Goal::Stroll,
    }
}

/// What speaks against it, as far as they could know: each in a sentence, to them.
pub fn doubts(st: &Stage, who: Id, o: &Step) -> Vec<String> {
    let s = &st.soc;
    let (q, now) = (s.p(who), s.clock.t);
    let mut v = vec![];
    if o.who != 0 && o.who != who {
        let w = s.p(o.who);
        let n = if o.who == PLAYER { "the traveller".to_string() } else { w.name() };
        let knows = q.tie(o.who).is_some_and(|t| t.known > 0.15 || t.kin != Kin::None);
        if !w.alive() && knows {
            v.push(format!("{n} is dead."));
        } else if w.role == Role::Stock && q.role != Role::Stock {
            v.push(format!("The machines have {}.", w.given));
        } else if w.town != q.town && o.who != PLAYER && !st.at.contains_key(&o.who) {
            v.push(format!("{n} lives in {}, a long way from here. One would have to write.", s.land.history.places[w.town as usize].name));
        } else if o.hour >= 0.0 && !w.made() {
            let mut w2 = w.clone();
            let ph = w2.pheno();
            if crate::life::mind::asleep_hours(o.hour, crate::life::mind::bedtime(w, &ph, w.age(&s.clock))) {
                v.push(format!("At that hour {n} will be asleep."));
            }
        }
    }
    let at = if o.hour >= 0.0 { let d = o.from.max((now / DAY).floor() * DAY); let t = (d / DAY).floor() * DAY + o.hour as f64 * HOUR; if t < now - 3.0 * HOUR { t + DAY } else { t } } else { now.max(o.from) };
    if let Some((l, f)) = o.lot.and_then(|l| Some((l, s.lots.get(&l)?))) {
        let own = Some(l) == q.home.map(|h| (h.town, h.lot)) || Some(l) == q.post.map(|h| (h.town, h.lot));
        if !own && !f.open_at(at) && arch::keeps_hours(s.arch(l)) {
            v.push(format!("{} is shut at that hour: open {}.", cap(&f.name), crate::life::hours::board(f)));
        }
    }
    let l = low(&o.text);
    let w: Vec<&str> = l.split_whitespace().collect();
    // ---- what it costs, and what one has
    let sells = [" sell ", " selling ", " earn ", " collect ", " for sale "].iter().any(|x| l.contains(x));
    if let Some(n) = (0..w.len().saturating_sub(1)).find_map(|i| w[i + 1].starts_with("coin").then(|| w[i].parse::<f32>().ok()).flatten()) {
        if !sells && n > q.coins && [" pay ", " buy ", " offer ", " give ", " lend ", " hire ", " for "].iter().any(|x| l.contains(x)) {
            v.push(format!("You have {:.0} coins, and that takes {n:.0}.", q.coins));
        }
    }
    if [" give ", " sell ", " bring ", " deliver ", " hand "].iter().any(|x| l.contains(x)) {
        if let Some(k) = thing_in(&l) {
            let d = item::def(k);
            if q.bag.count(k) == 0 && !matches!(d.kind, What::Goods) {
                v.push(format!("You have no {} on you.", d.name));
            }
        }
    }
    if o.goal == Some(Goal::Work) && q.post.is_none() {
        v.push("You have no work to go to.".into());
    }
    if o.goal.is_some_and(|g| matches!(g, Goal::Drinkup | Goal::Steal)) && !q.adult(&s.clock) {
        v.push("You are too young for that.".into());
    }
    v
}
/// Some thing that is named in it, by its whole name.
pub fn thing_in(l: &str) -> Option<u16> {
    item::all().filter(|i| { let n = item::def(*i).name; n.len() > 3 && (l.contains(&format!(" {n} ")) || l.contains(&format!(" {n}s "))) }).max_by_key(|i| item::def(*i).name.len())
}
fn cap(t: &str) -> String {
    crate::life::talk::cap(t)
}

/// What somebody has said they will do, if they have said so and done nothing about it: small models are fond of that. The words after *I
/// will*, as far as the end of the sentence.
pub fn resolved_in(t: &str) -> Option<String> {
    for l in t.split(['.', '!', '\n']) {
        let l = l.trim();
        for p in ["I'll go ", "I will go ", "I'm going to ", "I am going to ", "I'll ", "I will ", "I shall ", "I should go ", "I'd better ", "Time to ", "I need to go ", "I have to go ", "Let me go ", "I've decided to ", "I decide to "] {
            let Some(i) = l.find(p) else { continue };
            let rest = l[i + p.len()..].trim_end_matches([',', ' ']);
            let rest = if p.ends_with("go ") && !p.contains("going") { format!("go {rest}") } else { rest.to_string() };
            let n = low(&rest);
            // ("I will never", "I'll be fine", "I will not": that is no plan)
            if ["not ", "never ", "be ", "always ", "have to ", "need ", "probably ", "just ", "remember ", "keep that ", "see ", "think ", "miss ", "regret ", "find out "].iter().any(|x| n.trim_start().starts_with(x)) || rest.split_whitespace().count() < 2 {
                return None;
            }
            return is_a_deed(&rest).then_some(rest);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::super::super::brain::tests::staged;
    use super::*;

    #[test]
    fn what_hour_is_meant() {
        for (t, h) in [
            ("Meet Toma at 18:30 by the well", Some(18.5)), ("Meet Toma at 7 in the evening", Some(19.0)), ("Meet Toma at 7pm", Some(19.0)), ("be there at 7 am", Some(7.0)), ("wake at half past six", Some(6.5)), ("at seven o'clock go to work", Some(7.0)), ("Eat at noon", Some(12.0)),
            ("Go to the market in the morning", Some(8.5)), ("Say good morning to Harl", None), ("Pay Harl 12 coins", None), ("Sell it for 40 coins at the market", None), ("Look at 3 houses", None), ("tomorrow evening visit her", Some(19.0)), ("Have dinner with Mira", None), ("Come by after lunch", Some(12.5)), ("Work until 17", Some(17.0)), ("tonight, slip out", Some(20.0)),
        ] {
            assert_eq!(hour_of(t), h, "{t}");
        }
        let now = 3.0 * DAY + 14.0 * HOUR;
        assert_eq!(from_when("Go tomorrow", now), 4.0 * DAY);
        assert_eq!(from_when("wait for two hours", now), now + 2.0 * HOUR);
        assert_eq!(from_when("in half an hour, knock again", now), now + 0.5 * HOUR);
        assert_eq!(from_when("go now", now), 0.0);
        let d = from_when("On Marketday sell the bread", now);
        assert!(d >= 3.0 * DAY && d < 10.0 * DAY && ((d / DAY) as i64).rem_euclid(7) == 5);
    }

    #[test]
    fn a_plan_is_read_however_it_is_written() {
        assert_eq!(lines("1. Ask Toma about the roof\n2) Buy planks\n- **Go home**").len(), 3);
        assert_eq!(lines("1. Ask Toma about the roof 2. Buy planks 3. Go home"), ["Ask Toma about the roof", "Buy planks", "Go home"]);
        assert_eq!(lines("Go to the bakery, then ask for work; eat at home"), ["Go to the bakery", "ask for work", "eat at home"]);
        assert_eq!(lines("Step 1: Ask Mr. Harl for 3 planks.\nStep 2: Sleep"), ["Ask Mr. Harl for 3 planks.", "Sleep"]);
        assert!(lines("  \n--\n").is_empty());
    }

    #[test]
    fn what_the_body_can_do_by_itself() {
        for (t, g, w) in [
            ("Eat at home", Some(Goal::Eat), false), ("Go to work", Some(Goal::Work), false), ("Work until noon", Some(Goal::Work), false), ("Work out how to pay for it", None, true), ("Ask Toma for work", None, true), ("Sleep early", Some(Goal::Sleep), false), ("Read the notice board", Some(Goal::Read), true),
            ("Read a book by the fire", Some(Goal::Read), false), ("Take a walk to clear my head", Some(Goal::Stroll), false), ("Sell the cart to Harl", None, true), ("Pray at the shrine", Some(Goal::Worship), false),
        ] {
            assert_eq!(deed_of(t), (g, w), "{t}");
        }
        assert_eq!(resolved_in("I am tired of this. I'll go and ask Toma about the roof."), Some("go and ask Toma about the roof".into()));
        assert_eq!(resolved_in("I will never forgive him."), None);
        assert_eq!(resolved_in("The rain is loud tonight."), None);
    }

    /// Against a town with people in it: names, trades, kin, houses.
    #[test]
    fn it_finds_who_and_where() {
        let (mut st, v) = staged(3);
        let (a, b) = (v[0], v[1]);
        let now = st.soc.clock.t;
        let name = st.soc.p(b).name();
        st.soc.p_mut(a).tie_mut(b, now).known = 0.6;
        let s = step(&st, a, &format!("2. Ask {name} whether they would mend the roof, at 18:00"));
        assert_eq!((s.who, s.kind, s.hour), (b, Kind::Mind, 18.0));
        assert!(s.grounds(&st.soc, now).contains(&name), "{}", s.grounds(&st.soc, now));
        // a house by the name over its door, and by what sort of house it is
        let town = st.soc.p(a).town;
        let (l, f) = { let mut v: Vec<_> = st.soc.lots.iter().filter(|(l, f)| l.0 == town && f.name.len() > 6 && crate::life::folk::sells(f.trade)).map(|(l, f)| (*l, f.name.clone())).collect(); v.sort(); v[0].clone() };
        let s = step(&st, a, &format!("Buy two loaves at {f}"));
        assert_eq!((s.lot, s.kind), (Some(l), Kind::Mind));
        let home = st.soc.p(a).home.map(|h| (h.town, h.lot));
        let s = step(&st, a, "Eat at home");
        assert_eq!((s.lot, s.kind, s.goal), (home, Kind::Body, Some(Goal::Eat)));
        // the smith, whoever that is
        if let Some(smith) = st.soc.towns[town as usize].folk.iter().copied().find(|i| *i != a && st.soc.p(*i).role == Role::Baker) {
            let w = step(&st, a, "Ask the baker for work").who;
            assert!(w != 0 && st.soc.p(w).role == Role::Baker, "{smith} {w}");
        }
        let s = step(&st, a, "Wait until tomorrow for an answer");
        assert!(s.kind == Kind::Wait && s.till > now);
        // and what speaks against it
        let coins = st.soc.p(a).coins as i32;
        let d = doubts(&st, a, &step(&st, a, &format!("Pay {name} {} coins", coins + 500)));
        assert!(d.iter().any(|x| x.contains("coins")), "{d:?}");
        st.soc.p_mut(b).died = Some(now);
        let d = doubts(&st, a, &step(&st, a, &format!("Ask {name} about the roof")));
        assert!(d.iter().any(|x| x.contains("dead")), "{d:?}");
    }
}
