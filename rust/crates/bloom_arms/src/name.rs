//! What a weapon is called.
//!
//! Every maker has a way of its own with names. The smith at the end of the lane calls a gun after whoever it was
//! made for; the arsenal gives it a number, and soldiers give the number a name; the forge in the mountains writes
//! one line about the weather. What it is loaded with, and what is peculiar about it, gets into the name as that
//! maker would put it, so that a *Smouldering Mercy* burns and a *Baron de Poche* goes in the pocket.
//!
//! How worn it is does not get in. A thing keeps its name for life, whoever has it.
//!
//! A name is a pattern with words to be filled in: `{kin}'s {noun}`. The patterns are in [`rules`], the words in
//! [`words`], what each maker calls its kinds in [`nouns`], and how each puts a peculiarity in [`hints`]. To add to
//! a maker, add to its lists; names already out in the world change when they are moved about, which hurts nobody.

use crate::class::Class;
use crate::dice::Dice;
use crate::load::Load;
use crate::maker::Maker;
use crate::piece::{Piece, Weapon};

/// How a name goes into a sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// there is only the one: Old Mercy; the Widow's Portion
    Own,
    /// it is one of a sort, and there are others: a No. 4 Bellows Gun
    One,
}
use Goes::{One, Own};

/// Which weapons a pattern is any good for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum On {
    Any,
    /// what shoots
    Flies,
}
use On::{Any, Flies};

type Words = &'static [&'static str];
type Rule = (f32, Goes, On, &'static str);

/// What it is called, as it stands on a card.
pub fn name(p: &Piece) -> String {
    given(p).0
}

/// The name in the middle of a sentence, article and all: "a No. 4 Bellows Gun", "Old Mercy", "the Widow's Portion".
pub fn called(w: &Weapon) -> String {
    let (n, goes) = given(&w.piece);
    let n = lowered(&w.piece, n);
    match goes { Own => small_the(n), One => format!("{} {n}", if vowel(&n) { "an" } else { "a" }) }
}
/// The same, once it has been spoken of: "the No. 4 Bellows Gun", "Old Mercy".
pub fn the(w: &Weapon) -> String {
    let (n, goes) = given(&w.piece);
    let n = lowered(&w.piece, n);
    match goes { Own => small_the(n), One => format!("the {n}") }
}
/// Has it a name that is nobody else's?
pub fn has_own(p: &Piece) -> bool {
    given(p).1 == Own
}

/// "The Understudy" is "the Understudy" once there is something in front of it.
fn small_the(n: String) -> String {
    if n.starts_with("The ") { format!("the {}", &n[4..]) } else { n }
}
/// What nobody made has no name, only a description.
fn lowered(p: &Piece, n: String) -> String {
    if p.maker == Maker::Nobody && p.story == 0 { n.to_lowercase() } else { n }
}

/// "an M-41", "an 8-Bore", "an Honest Deal"; but "a Union Arms", "a One-Eyed Tom". By the sound, not the letter.
pub fn vowel(n: &str) -> bool {
    let w: String = n.trim_start_matches(['‘', '“', '(', '\'', '"']).chars().take_while(|c| c.is_alphanumeric()).collect();
    let Some(c) = w.chars().next() else { return false };
    if c.is_ascii_digit() {
        return c == '8' || w == "11" || w == "18";
    }
    // letters said one by one, as on a stencil: an M-41, an RJ-40, a QL-3
    let spelt = w.chars().count() < 3 && w.chars().all(|c| c.is_ascii_uppercase()) && !matches!(w.as_str(), "OX" | "AX" | "NO" | "MR" | "DR");
    if spelt {
        return "AEFHILMNORSX".contains(c);
    }
    let l = w.to_lowercase();
    if ["one", "once", "uni", "use", "usu", "eu", "ut"].iter().any(|s| l.starts_with(s)) && !l.starts_with("unim") && !l.starts_with("unin") && !l.starts_with("utt") {
        return false;
    }
    if ["hour", "honest", "heir", "honour"].iter().any(|s| l.starts_with(s)) {
        return true;
    }
    "aeiouàâäéèêëîïôöûü".contains(l.chars().next().unwrap_or(' '))
}

fn given(p: &Piece) -> (String, Goes) {
    if let Some(s) = p.story() {
        // of those that people tell each other about there is one; of a maker's well-known models, a good many
        return (s.name.to_string(), if s.grade >= 5 { Own } else { One });
    }
    // whatever came out of a drawer, and nobody has said anything more about, is a knife and nothing else
    if (Piece { worn: 0, tally: 0, ..*p }) == Piece::plain(p.class) {
        return (p.class.name().to_string(), One);
    }
    let mut d = p.dice("name");
    let mut best = make(p, &mut d);
    // a card is only so wide, and nobody calls anything a Long Long Bow
    let ill = |n: &str| n.chars().count() + if twice(n) { 40 } else { 0 };
    for _ in 0..9 {
        if ill(&best.0) <= 30 {
            break;
        }
        let q = make(p, &mut d);
        if ill(&q.0) < ill(&best.0) {
            best = q;
        }
    }
    best
}
/// The same word over again, one after the other or either side of an "and".
fn twice(n: &str) -> bool {
    let v: Vec<&str> = n.split([' ', ',', '-']).filter(|w| !w.is_empty() && *w != "and").collect();
    v.windows(2).any(|w| w[0].eq_ignore_ascii_case(w[1]))
}

/// What is peculiar about it, if that is to be in the name: what is in it before anything else.
fn trait_of(p: &Piece, d: &mut Dice) -> Option<&'static str> {
    let q = p.quirk.map(|q| crate::quirk::at(q).map(|q| q.id));
    let w = [if p.load != Load::Plain { 5.0 } else { 0.0 }, q[0].map_or(0.0, |_| 1.6), q[1].map_or(0.0, |_| 1.0), 0.9];
    match d.weighted(&w) { 0 if p.load != Load::Plain => Some(key(p.load)), 1 => q[0], 2 => q[1], _ => None }
}
/// What a load goes by in the lists below.
fn key(l: Load) -> &'static str {
    match l { Load::Plain => "", Load::Spark => "Spark", Load::Ember => "Ember", Load::Rime => "Rime", Load::Vitriol => "Vitriol", Load::Star => "Star", Load::Hum => "Hum", Load::Shove => "Shove", Load::Sting => "Sting", Load::Burst => "Burst", Load::Marrow => "Marrow" }
}
fn is_load(k: &str) -> bool {
    Load::ALL.iter().any(|l| key(*l) == k)
}

fn make(p: &Piece, d: &mut Dice) -> (String, Goes) {
    let k = trait_of(p, d);
    let good = [0.35, 0.6, 1.0, 1.7, 2.6, 2.6][p.grade.min(5) as usize];
    let v = rules(p.maker);
    // (some put what is in it one way, and everything else another)
    let apart = v.iter().any(|r| r.3.contains("{burn}"));
    let w: Vec<f32> = v
        .iter()
        .map(|(w, goes, on, t)| {
            let fits = *on == Any || p.class.flies();
            // what says it says it, and what does not is for those of which there is nothing to say
            let says = t.contains("{eff}") || t.contains("{hint}") || t.contains("{burn}");
            let told = match k { None => !says, Some(k) => says && (!t.contains("{burn}") || is_load(k)) && (!t.contains("{hint}") || hints(p.maker, k).is_some() && !(apart && is_load(k))) };
            // the first and the last out of the shop have patterns of their own
            let (low, high) = (t.contains("{low}"), t.contains("{high}"));
            if !fits || !told || low && p.grade > 0 || high && p.grade < 4 { 0.0 } else { w * if *goes == Own { good } else { 1.0 } }
        })
        .collect();
    let i = if w.iter().all(|w| *w <= 0.0) { return (format!("{} {}", eff(k.unwrap_or("Long"))[0], nouns(p.maker, p.class)[0]), One) } else { d.weighted(&w) };
    let (_, goes, _, t) = v[i];
    (fill(p, k, t, d), goes)
}

/// Put words where the pattern asks for them. A word may ask for more words.
fn fill(p: &Piece, k: Option<&'static str>, t: &str, d: &mut Dice) -> String {
    let mut o = String::with_capacity(32);
    let mut rest = t;
    while let Some(a) = rest.find('{') {
        o += &rest[..a];
        let b = a + rest[a..].find('}').expect("a pattern closes what it opens");
        let s = &rest[a + 1..b];
        o += &match s {
            "n" => d.int(2, 12).to_string(),
            "nn" => number(d, 2, 98).to_string(),
            "nnn" => number(d, 101, 989).to_string(),
            "roman" => ROMAN[d.below(ROMAN.len())].to_string(),
            "L" => ["A", "B", "C", "D", "E", "F", "K", "S", "T", "X"][d.below(10)].to_string(),
            "of" => { let (a, b) = (number(d, 1, 98), number(d, 1, 98)); format!("{}/{}", if d.chance(0.3) { a.max(b) } else { a.min(b) }, a.max(b)) }
            "oohl" => oohl(d),
            "noun" => pick(nouns(p.maker, p.class), d),
            // (some are sparing with their words)
            "eff" => { let v = k.map_or(&["Old"][..], |k| own_eff(p.maker, k).unwrap_or(eff(k))); pick(if matches!(p.maker, Maker::Shirakawa | Maker::Elder) { &v[..1] } else { v }, d) }
            "hint" | "burn" => { let v = k.and_then(|k| hints(p.maker, k)).unwrap_or(&["Second"]); let x = v[d.below(v.len())]; fill(p, k, x, d) }
            _ => { let v = words(p.maker, s); let x = v[d.below(v.len())]; fill(p, k, x, d) }
        };
        rest = &rest[b + 1..];
    }
    o + rest
}
fn pick(v: Words, d: &mut Dice) -> String {
    v[d.below(v.len())].to_string()
}
/// A number to stamp on something. Some numbers have been used for things nobody wants on theirs.
fn number(d: &mut Dice, lo: i32, hi: i32) -> i32 {
    loop {
        let n = d.int(lo, hi);
        if !matches!(n, 14 | 16 | 18 | 28 | 69 | 88 | 420 | 666) {
            return n;
        }
    }
}
const ROMAN: [&str; 12] = ["II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "XI", "XII", "XV", "XIX"];

/// A word nobody can quite say.
fn oohl(d: &mut Dice) -> String {
    const ON: [&str; 22] = ["", "", "V", "Z", "Th", "Q", "M", "N", "Sh", "L", "Y", "Hr", "Vr", "Xh", "Ul", "Zh", "W", "Mm", "Ng", "Ll", "Hw", "Tl"];
    const OF: [&str; 14] = ["oo", "uu", "aa", "ee", "ia", "ou", "ei", "ua", "oa", "ae", "io", "u", "y", "eo"];
    const TO: [&str; 16] = ["hl", "m", "rr", "n", "th", "l", "x", "v", "sh", "ng", "", "", "lm", "hn", "mn", "zz"];
    const AND: [&str; 8] = ["", "", "", "m", "n", "l", "r", "h"];
    let n = d.weighted(&[5.0, 4.0, 0.8]);
    let mut o = String::new();
    for i in 0..=n {
        if i > 0 && d.chance(0.4) {
            o.push('\'');
        }
        o = o + ON[d.below(ON.len())] + OF[d.below(OF.len())] + if i < n { AND[d.below(AND.len())] } else { TO[d.below(TO.len())] };
    }
    let o = o.to_lowercase();
    let mut c = o.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// How each of them puts a name together: how readily, how it goes into a sentence, on what, and the pattern.
/// `{eff}` and `{hint}` say what is peculiar about it, `{burn}` what is in it; a pattern with none of these is for
/// those that are nothing out of the way. `{low}` is for the makeshift, `{high}` for the masterly.
fn rules(m: Maker) -> &'static [Rule] {
    match m {
        Maker::Hob => &[
            (3.2, Own, Any, "{kin}'s {noun}"), (2.2, Own, Any, "{old} {virtue}"), (1.4, Own, Any, "{bonny} {meg}"), (1.8, Own, Any, "{fox}'s {fate}"), (0.8, Own, Any, "{saying}"), (1.6, One, Any, "{penny} {noun}"), (1.2, One, Any, "{farm} {noun}"),
            (3.0, One, Any, "{low} {noun}"), (2.0, Own, Any, "The {high}"),
            (3.0, One, Any, "{eff} {noun}"), (2.4, Own, Any, "{eff} {virtue}"), (1.2, Own, Any, "{eff} {meg}"), (1.0, Own, Any, "{kin}'s {eff} {noun}"), (0.8, Own, Any, "The {eff} {fox}"),
        ],
        Maker::Verrier => &[
            (2.2, Own, Any, "{baron} No. {n}"), (1.6, Own, Any, "{reine} No. {n}"), (3.0, Own, Any, "{madame}'s {regret}"), (1.6, Own, Any, "{mot}"), (0.8, Own, Any, "{mot} No. {n}"), (1.4, Own, Any, "{lys} {noir}"), (1.4, Own, Any, "{rose} {noire}"),
            (1.6, One, Any, "{noun} No. {nn}"), (1.4, One, Any, "{house} {noun}"), (3.0, One, Any, "{low} {noun}"), (2.0, Own, Any, "{baron}, {high}"), (2.0, Own, Any, "{reine}, {high}"),
            (2.2, Own, Any, "{baron} {hint}"), (1.8, Own, Any, "{reine} {hint}"), (1.0, Own, Any, "{lys} {hint}"), (1.0, Own, Any, "{rose} {hint}"), (1.0, Own, Any, "{baron} {hint} No. {n}"), (0.8, Own, Any, "{reine} {hint} No. {n}"), (0.7, Own, Any, "{mot} {hint}"),
        ],
        Maker::Union => &[
            (4.0, One, Any, "M-{nn} ‘{nick}’"), (1.8, One, Any, "Pattern {n} {noun}, Type {L}"), (1.4, One, Any, "Model {nn} {noun}"), (1.2, One, Any, "M-{nn}{L} {noun}"), (1.0, One, Any, "Mk. {roman} ‘{nick}’"), (0.6, Own, Any, "The {nick}"),
            (3.0, One, Any, "{low} {noun}"), (1.6, One, Any, "{high} M-{nn} ‘{nick}’"),
            (4.0, One, Any, "M-{nn} ‘{hint}’"), (1.4, One, Any, "Mk. {roman} ‘{hint}’"), (1.2, One, Any, "M-{nn}{L} ‘{hint}’"), (0.8, One, Any, "Model {nn} ‘{hint}’"),
        ],
        Maker::Quietline => &[
            (3.6, One, Any, "QL-{n} {polite}"), (1.8, One, Any, "QL-{n}{L} {polite}"), (1.6, Own, Any, "The {role}"), (2.4, Own, Any, "The {quiet} {role}"), (0.8, Own, Any, "{polite}"), (3.0, One, Any, "{low} QL-{n}"), (1.4, One, Any, "QL-{n} {polite}, {high}"),
            (3.6, One, Any, "QL-{n} {hint}"), (1.8, One, Any, "QL-{n}{L} {hint}"), (1.0, Own, Any, "{hint}"), (0.8, Own, Any, "{hint}, {night}"),
        ],
        Maker::Raijin => &[
            (4.0, One, Any, "RJ-{nn} {word}"), (1.2, One, Any, "RJ-{nn}{L} {word}"), (1.0, One, Any, "RJ-{nn} ‘{label}’"), (1.0, Own, Any, "{word} {roman}"), (0.8, One, Any, "{word} Kai"), (3.0, One, Any, "{low} RJ-{nn}"), (1.6, One, Any, "RJ-{nn} {word} {high}"),
            (4.0, One, Any, "RJ-{nn} {burn}"), (1.0, Own, Any, "{burn} {roman}"), (0.8, One, Any, "{burn} Kai"), (1.0, One, Any, "RJ-{nn}{L} {burn}"),
            (3.0, One, Any, "RJ-{nn} {word} {hint}"), (1.4, One, Any, "{word} {hint}"),
        ],
        Maker::Eisenbart => &[
            (3.4, Own, Any, "Der {adj} {gast}"), (3.0, Own, Any, "Die {adj} {stunde}"), (2.4, Own, Any, "Das {adj} {wort}"), (3.2, Own, Any, "{weide} {nn}"), (1.4, One, Any, "Eisenbart Nr. {nn}"), (1.4, One, Any, "{noun} Nr. {nn}"), (3.0, One, Any, "{low} Nr. {n}"), (2.0, Own, Any, "{weide}, {high}"),
            (2.4, Own, Any, "{burn}{glocke}"), (1.6, Own, Any, "{burn}{glocke} {nn}"),
            (2.2, Own, Any, "Der {hint} {gast}"), (2.0, Own, Any, "Die {hint} {stunde}"), (1.6, Own, Any, "Das {hint} {wort}"),
        ],
        Maker::Shirakawa => &[
            (3.0, Own, Any, "{autumn} {crossing}"), (2.4, Own, Any, "{nine} {herons}"), (2.2, Own, Any, "{snow} {eaves}"), (1.6, Own, Any, "{crane} at {dusk}"), (2.0, Own, Any, "The {crane} That {waited}"), (1.4, Own, Any, "{autumn} {crossing}, {fold}"), (3.0, One, Any, "{low} {noun}"), (1.6, Own, Any, "{nine} {herons}, {high}"),
            (2.6, Own, Any, "{hint}"), (2.6, Own, Any, "{hint}, {fold}"), (2.0, Own, Any, "{eff} {crane}"), (1.2, Own, Any, "The {eff} {crane}"), (1.0, Own, Any, "{eff} {crane}, {fold}"), (1.4, One, Any, "{eff} {noun}"),
        ],
        Maker::Cinderlock => &[
            (4.0, One, Any, "No. {n} {bellows} {noun}"), (1.6, One, Any, "{bellows} {noun}"), (1.2, Own, Any, "{clinker}"), (2.4, Own, Any, "{boss}'s {temper}"), (1.4, Own, Any, "{shift} {clinker}"), (3.0, One, Any, "{low} {noun}"), (1.8, One, Any, "{high} {bellows} {noun}"),
            (3.4, One, Any, "{eff} {bellows} {noun}"), (1.6, One, Any, "{eff} No. {n}"), (1.8, Own, Any, "{eff} {clinker}"), (1.4, One, Any, "No. {n} {eff} {noun}"), (1.0, Own, Any, "{boss}'s {eff} {noun}"),
        ],
        Maker::Wrackham => &[
            (3.6, Own, Any, "The {widow}'s {portion}"), (2.6, Own, Any, "{gannet}'s {portion}"), (1.4, Own, Any, "{tide}"), (1.8, Own, Any, "The {good} {intent}"), (1.4, Own, Any, "{salt} {marina}"), (1.4, One, Any, "{port} {noun}"), (3.0, One, Any, "{low} {noun}"), (1.8, Own, Any, "The {high}'s {portion}"),
            (3.0, One, Any, "{eff} {noun}"), (2.2, Own, Any, "{eff} {marina}"), (1.8, Own, Any, "The {eff} {gannet}"), (1.2, Own, Any, "The {widow}'s {eff} {noun}"), (1.4, Own, Any, "The {burn}"), (1.2, Own, Any, "{gannet}'s {burn}"),
        ],
        Maker::Sethar => &[
            (3.0, Own, Any, "{noon} of {ossur}"), (3.0, Own, Any, "{noon} of {day}"), (2.6, Own, Any, "{psalm} of {day}"), (1.8, Own, Any, "{seven} {suns}"), (1.4, Own, Any, "What the {sand} {keeps}"), (1.2, One, Any, "{ossur} {noun}"), (3.0, One, Any, "{low} {noun}"), (1.8, Own, Any, "The {high} of {ossur}"),
            (2.6, Own, Any, "{eff} {noon} of {ossur}"), (2.2, Own, Any, "{eff} {psalm}"), (2.0, One, Any, "{eff} {noun}"), (1.6, Own, Any, "The {eff} {noon}"), (1.2, Own, Any, "{eff} {psalm} of {ossur}"),
        ],
        Maker::Gutter => &[
            (2.4, Own, Any, "{thatll}"), (0.9, Own, Flies, "{pipe}"), (3.0, Own, Any, "{mister} {bang}"), (2.4, Own, Any, "{nails} and {hope}"), (2.0, Own, Any, "{grit}'s {idea}"), (1.6, One, Any, "{kettle} Special"), (1.0, One, Any, "{kettle} {noun} No. {n}"), (1.0, Own, Any, "{thatll}, No. {n}"), (3.0, Own, Any, "{low}"), (2.4, Own, Any, "{high}"),
            (3.0, Own, Any, "{hint}"), (1.4, Own, Any, "{hint}, No. {n}"), (1.6, Own, Any, "{eff} {mister} {bang}"), (1.6, One, Any, "{eff} {kettle} {noun}"), (1.4, Own, Any, "{hint}, by {grit}"),
        ],
        Maker::Tarnish => &[
            (2.2, Own, Any, "{nearly}"), (0.9, Own, Flies, "{fired}"), (3.0, Own, Any, "{quick} {penny}"), (2.0, Own, Any, "Lot {nnn}, {nearly}"), (1.6, One, Any, "{third}-Hand {noun}"), (1.0, One, Any, "Restored {noun} No. {nn}"), (3.0, Own, Any, "{low}"), (2.4, Own, Any, "{high}"),
            (2.6, Own, Any, "{hint}"), (2.2, Own, Any, "Lot {nnn}, {hint}"), (1.6, One, Any, "{eff} {noun}"), (1.4, Own, Any, "{eff} {penny}"), (1.2, One, Any, "{eff} {third}-Hand {noun}"),
        ],
        Maker::Visitor => &[
            (3.0, Own, Any, "{oohl}, the {odd} {thing}"), (1.0, Own, Any, "{oohl}"), (1.0, Own, Any, "The {odd} {thing}"), (1.2, Own, Any, "{oohl}, or the {thing}"),
            (4.0, Own, Any, "{oohl}, the {hint} {thing}"), (1.4, Own, Any, "The {hint} {thing}"), (0.8, Own, Any, "{oohl}, the {hint} One"),
        ],
        Maker::Husbandry => &[
            (3.0, One, Any, "{hold}-{n}"), (2.4, One, Any, "HEAD {of} {hold}-{n}"), (1.8, One, Any, "{hold}.{abc}"), (1.8, One, Any, "{hold}/{hold}.{abc}"), (1.6, One, Any, "LOT {nnn} {hold}.{abc}"), (1.2, One, Any, "{nn} OF {nnn}: {hold}"), (3.0, One, Any, "{low} {hold}-{n}"), (1.8, One, Any, "{high} {hold}-{n}"),
            (3.0, One, Any, "{hold}-{n} {hint}"), (2.0, One, Any, "{hold}.{abc} {hint}"), (1.6, One, Any, "LOT {nnn} {hold} {hint}"), (1.4, One, Any, "HEAD {of} {hold} {hint}"), (1.2, One, Any, "{hold}/{hold} {hint}"),
        ],
        Maker::Elder => &[
            (3.0, Own, Any, "What {was} {under}"), (2.0, Own, Any, "The {first} {stone}"), (2.0, Own, Any, "{door} Without {house}"), (1.6, Own, Any, "Older Than {rain}"), (1.2, Own, Any, "Heavier Than {rain}"), (1.4, Own, Any, "The {stone} {under}"), (2.0, Own, Any, "{high} {under}"),
            (3.0, Own, Any, "What {burn} {under}"), (2.2, Own, Any, "The {eff} {stone}"), (1.4, Own, Any, "The {eff} {stone} {under}"), (1.2, Own, Any, "{eff} {door} Without {house}"),
        ],
        // (what they are called stands on their page, and until somebody has read that they are called what they are)
        Maker::Works => &[(1.0, One, Any, "{noun}")],
        Maker::Nobody => &[
            (3.4, One, Any, "{noun}, {retired}"), (1.4, Own, Any, "Somebody's {noun}"), (1.2, One, Any, "{noun}, {retired} and {retired}"), (1.0, One, Any, "Former {noun}"), (1.0, One, Any, "{nearly} {noun}"), (1.0, Own, Any, "What's Left of the {noun}"), (1.8, Own, Any, "The Good {noun}"),
            (2.4, One, Any, "{eff} {noun}"), (2.0, One, Any, "{eff} {noun}, {retired}"), (1.0, Own, Any, "Somebody's {eff} {noun}"),
        ],
    }
}

/// What each of them calls its kinds of weapon. Where nothing is said it is called what everybody calls it.
fn nouns(m: Maker, c: Class) -> Words {
    use Class::*;
    match (m, c) {
        (Maker::Works, Whip) => &["Backbone"],
        (Maker::Works, Long) => &["Longeye"],
        (Maker::Works, _) => &["Sidearm"],
        (Maker::Hob, Scatter) => &["Fowler", "Goose Gun", "Duck Gun", "Crow-Scarer", "Blunderbuss"],
        (Maker::Hob, Shotgun) => &["Rook Gun", "Barn Gun", "Fox Gun", "Bird Gun"],
        (Maker::Hob, Rifle) => &["Deer Gun", "Stalker", "Rabbit Gun", "Hill Rifle"],
        (Maker::Hob, Bow) => &["Yew Bow", "Ash Bow", "Hedge Bow", "Longbow"],
        (Maker::Hob, Crossbow) => &["Latch Bow", "Boar Bow", "Stirrup Bow"],
        (Maker::Hob, Knife) => &["Paring Knife", "Whittler", "Bread Knife", "Pruner", "Cheese Knife"],
        (Maker::Hob, Cleaver) => &["Cleaver", "Ham Knife", "Chopper"],
        (Maker::Hob, Hatchet) => &["Hatchet", "Kindling Axe", "Splitter", "Hand Axe"],
        (Maker::Hob, Bill) => &["Billhook", "Hedger", "Bramble Hook", "Slasher"],
        (Maker::Hob, Spear) => &["Boar Spear", "Eel Spear", "Hay Spear", "Toasting Fork"],
        (Maker::Hob, Sword) => &["Militia Sword", "Hanger", "Side Sword"],
        (Maker::Hob, Mace) => &["Potato Masher", "Mallet", "Mace"],
        (Maker::Hob, Cudgel) => &["Cudgel", "Knobstick", "Walking Stick", "Thumb-Stick"],
        (Maker::Hob, Sledge) => &["Maul", "Post-Driver", "Fence Hammer"],
        (Maker::Hob, Whip) => &["Cart Whip", "Drover's Whip", "Switch"],
        (Maker::Hob, Stick) => &["Cattle Prod", "Cow Persuader", "Gate Stick"],
        (Maker::Verrier, Pistol) => &["Duelling Pistol", "Salon Pistol", "Glove Pistol"],
        (Maker::Verrier, Revolver) => &["Opera Revolver", "Salon Revolver", "Carriage Revolver"],
        (Maker::Verrier, Shotgun) => &["Pheasant Gun", "Fusil de Chasse", "Partridge Gun"],
        (Maker::Verrier, Rifle) => &["Stag Rifle", "Estate Rifle", "Park Rifle"],
        (Maker::Verrier, Long) => &["Chamois Rifle", "Terrace Rifle"],
        (Maker::Verrier, Sword) => &["Court Sword", "Smallsword", "Épée de Cour"],
        (Maker::Verrier, Knife) => &["Letter Opener", "Fruit Knife", "Paper Knife"],
        (Maker::Verrier, Scatter) => &["Coach Gun", "Footman's Gun"],
        (Maker::Verrier, Crossbow) => &["Garden Crossbow", "Lawn Crossbow"],
        (Maker::Union, Pistol) => &["Service Pistol", "Sidearm"],
        (Maker::Union, Revolver) => &["Police Revolver", "Revolver"],
        (Maker::Union, Smg) => &["Machine Pistol", "Trench Broom"],
        (Maker::Union, Carbine) => &["Carbine", "Patrol Carbine"],
        (Maker::Union, Rifle) => &["Rifle", "Service Rifle"],
        (Maker::Union, Long) => &["Marksman's Rifle", "Roof Rifle"],
        (Maker::Union, Shotgun) => &["Riot Gun", "Door Gun"],
        (Maker::Union, Rotary) => &["Crew Gun", "Rotary Gun"],
        (Maker::Union, Thumper) => &["Launcher", "Thumper"],
        (Maker::Union, Baton) => &["Stun Baton", "Truncheon"],
        (Maker::Union, Knife) => &["Field Knife", "Trench Knife"],
        (Maker::Union, Stick) => &["Crowd Stick", "Cattle Prod"],
        (Maker::Union, Flamer) => &["Clearing Gun", "Flame Thrower"],
        (Maker::Eisenbart, Pistol) => &["Taschenpistole", "Pistole"],
        (Maker::Eisenbart, Revolver) => &["Trommelrevolver", "Revolver"],
        (Maker::Eisenbart, Rifle | Long) => &["Jagdbüchse", "Büchse"],
        (Maker::Eisenbart, Crossbow) => &["Armbrust"],
        (Maker::Eisenbart, Sword) => &["Langes Messer", "Haudegen"],
        (Maker::Eisenbart, Great) => &["Bidenhänder", "Zweihänder"],
        (Maker::Eisenbart, Mace) => &["Morgenstern", "Streitkolben"],
        (Maker::Eisenbart, Bill) => &["Hellebarde", "Gleve"],
        (Maker::Eisenbart, Spear) => &["Saufeder", "Spieß"],
        (Maker::Eisenbart, Knife) => &["Nicker", "Hirschfänger"],
        (Maker::Eisenbart, Thumper) => &["Handmörser"],
        (Maker::Eisenbart, Whip) => &["Fuhrmannspeitsche"],
        (Maker::Shirakawa, Curved) => &["Long Blade", "Night Blade", "River Blade"],
        (Maker::Shirakawa, Bow) => &["Pilgrim's Bow", "Mountain Bow"],
        (Maker::Shirakawa, Spear) => &["Gate Spear", "Snow Spear"],
        (Maker::Shirakawa, Knife) => &["Sleeve Knife", "Tea Knife"],
        (Maker::Shirakawa, Scatter | Rifle) => &["Hill Gun", "Matchlock"],
        (Maker::Shirakawa, Bill) => &["Crescent", "Reed Cutter"],
        (Maker::Shirakawa, Great) => &["Field Blade", "Horse Blade"],
        (Maker::Cinderlock, Shotgun | Rifle) => &["Gun", "Long Gun", "Scattergun"],
        (Maker::Cinderlock, Revolver) => &["Wheelgun", "Revolver"],
        (Maker::Cinderlock, Rotary) => &["Crank Gun", "Organ Gun"],
        (Maker::Cinderlock, Thumper) => &["Mortar", "Thumper"],
        (Maker::Cinderlock, Flamer) => &["Torch", "Blowlamp"],
        (Maker::Cinderlock, Mace) => &["Knocker", "Mace"],
        (Maker::Cinderlock, Sledge) => &["Hammer", "Sledge"],
        (Maker::Cinderlock, Hatchet) => &["Axe", "Hatchet"],
        (Maker::Cinderlock, Carbine) => &["Short Gun", "Carbine"],
        (Maker::Cinderlock, Arc) => &["Dynamo", "Spark Gun"],
        (Maker::Cinderlock, Knife) => &["Knife", "Scraper"],
        (Maker::Cinderlock, Stick) => &["Rod", "Prod"],
        (Maker::Wrackham, Scatter) => &["Deck-Sweeper", "Boarding Gun", "Blunderbuss"],
        (Maker::Wrackham, Revolver) => &["Pepperbox", "Revolver"],
        (Maker::Wrackham, Pistol) => &["Deck Pistol", "Boarding Pistol"],
        (Maker::Wrackham, Shotgun) => &["Swivel Gun", "Whaler", "Punt Gun"],
        (Maker::Wrackham, Rifle) => &["Seal Gun", "Crow's-Nest Gun"],
        (Maker::Wrackham, Sword) => &["Cutlass", "Hanger"],
        (Maker::Wrackham, Spear) => &["Harpoon", "Boat Spear", "Fish Spear"],
        (Maker::Wrackham, Hatchet) => &["Boarding Axe", "Rope Axe"],
        (Maker::Wrackham, Knife) => &["Gutting Knife", "Rope Knife", "Dirk"],
        (Maker::Wrackham, Whip) => &["Rope's End", "Starter"],
        (Maker::Wrackham, Crossbow) => &["Line-Thrower", "Crossbow"],
        (Maker::Wrackham, Bill) => &["Boathook", "Kelp Hook"],
        (Maker::Sethar, Sword) => &["Sickle-Sword", "Temple Sword"],
        (Maker::Sethar, Spear) => &["Sun Spear", "Warden's Spear"],
        (Maker::Sethar, Bow) => &["Horn Bow", "Lion Bow"],
        (Maker::Sethar, Mace) => &["Sceptre", "Lotus Mace"],
        (Maker::Sethar, Knife) => &["Offering Knife", "Flint Knife"],
        (Maker::Sethar, Whip) => &["Flail", "Charioteer's Whip"],
        (Maker::Sethar, Flamer | Emitter) => &["Burning Glass", "Sun Lamp"],
        (Maker::Sethar, Rifle) => &["Long Glass", "Dune Rifle"],
        (Maker::Sethar, Bill) => &["Reed Hook", "Palm Hook"],
        (Maker::Gutter, Pistol) => &["Banger", "Pocket Gun", "Zip Gun"],
        (Maker::Gutter, Shotgun) => &["Slam Gun", "Boomer", "Scattergun"],
        (Maker::Gutter, Smg | Carbine) => &["Rattler", "Spitter", "Chopper"],
        (Maker::Gutter, Rifle) => &["Long Pipe", "Poker Gun"],
        (Maker::Gutter, Spear) => &["Poker", "Stabber", "Pig-Sticker"],
        (Maker::Gutter, Mace) => &["Thumper", "Knocker", "Basher"],
        (Maker::Gutter, Hatchet | Cleaver) => &["Chopper", "Hacker"],
        (Maker::Gutter, Knife) => &["Shiv", "Poker", "Slicer"],
        (Maker::Gutter, Flamer) => &["Burner", "Hot Hose"],
        (Maker::Gutter, Thumper) => &["Lobber", "Pot Gun"],
        (Maker::Gutter, Rotary) => &["Grinder", "Mincer"],
        (Maker::Gutter, Whip) => &["Lasher", "Stinger"],
        (Maker::Gutter, Stick | Arc) => &["Zapper", "Buzz Stick"],
        (Maker::Gutter, Board) => &["Plank", "Swatter"],
        (Maker::Tarnish, Smg) => &["Machine Pistol", "Buzzer"],
        (Maker::Nobody, Board) => &["Fence Post", "Shelf", "Bed Slat", "Floorboard", "Barn Plank", "Door Panel", "Signpost", "Table Leaf", "Cart Board", "Pew End", "Gate Rail", "Roof Batten"],
        (Maker::Nobody, Cudgel) => &["Table Leg", "Chair Leg", "Axe Handle", "Rolling Pin", "Broom Handle", "Banister", "Spade Handle", "Tent Peg", "Oar", "Coat Peg", "Cider Bung", "Cricket Stump"],
        (Maker::Nobody, Knife) => &["Roof Slate", "Butter Knife", "File", "Bottle Neck", "Tin Lid", "Shoehorn", "Skate Blade", "Half a Pair of Shears", "Tile", "Trowel"],
        (Maker::Nobody, Spear) => &["Bean Pole", "Rake Handle", "Clothes Prop", "Curtain Rail", "Broomstick", "Punt Pole", "Flagpole", "Fire Poker", "Stair Rod", "Garden Cane"],
        (Maker::Nobody, Bow) => &["Barrel Hoop", "Bent Branch", "Hazel Rod", "Coat Hanger", "Cot Rail", "Fishing Rod"],
        (Maker::Nobody, Hatchet) => &["Coal Shovel", "Ploughshare", "Roof Slate", "Hoe Blade", "Boot Scraper", "Bread Peel", "Dinner Gong"],
        (Maker::Nobody, Mace) => &["Bedpost", "Door Knocker", "Newel Post", "Kettle Weight", "Pipe Joint", "Bed Knob", "Curling Stone", "Pestle", "Boat Rivet"],
        (Maker::Nobody, Whip) => &["Bell Rope", "Harness Strap", "Belt", "Washing Line", "Rein", "Boot Lace", "Dog Lead", "Bit of Rope"],
        (_, Pistol) => &["Pistol", "Sidearm"],
        (_, Revolver) => &["Revolver", "Wheelgun"],
        (_, Smg) => &["Machine Pistol"],
        (_, Carbine) => &["Carbine"],
        (_, Rifle) => &["Rifle"],
        (_, Long) => &["Long Rifle"],
        (_, Shotgun) => &["Shotgun"],
        (_, Scatter) => &["Blunderbuss"],
        (_, Rotary) => &["Rotary Gun"],
        (_, Thumper) => &["Thumper"],
        (_, Ray) => &["Ray Pistol"],
        (_, Rail) => &["Rail Gun"],
        (_, Arc) => &["Arc Thrower"],
        (_, Flamer) => &["Flame Thrower"],
        (_, Emitter) => &["Emitter"],
        (_, Bow) => &["Bow"],
        (_, Crossbow) => &["Crossbow"],
        (_, Knife) => &["Knife"],
        (_, Cleaver) => &["Cleaver"],
        (_, Scalpel) => &["Scalpel"],
        (_, Sword) => &["Sword"],
        (_, Curved) => &["Curved Sword"],
        (_, Great) => &["Greatsword"],
        (_, Hatchet) => &["Hatchet"],
        (_, Mace) => &["Mace"],
        (_, Cudgel) => &["Cudgel"],
        (_, Board) => &["Board"],
        (_, Sledge) => &["Sledge"],
        (_, Spear) => &["Spear"],
        (_, Bill) => &["Billhook"],
        (_, Whip) => &["Whip"],
        (_, Baton) => &["Baton"],
        (_, Prod) => &["Herding Prod"],
        (_, Stick) => &["Shock Stick"],
    }
}

/// Words to fill in, by whose they are and what the pattern calls them.
fn words(m: Maker, k: &str) -> Words {
    match (m, k) {
        // ---- the smith at the end of the lane
        (Maker::Hob, "kin") => &[
            "Granny", "Grandad", "Great-Aunt Posy", "Auntie Nell", "Uncle Wat", "Gaffer Cobb", "Widow Pell", "Mother Mallow", "Farmer Quince", "Miller Tiller", "Parson Rook", "Cousin Ned", "Goodwife Fenner", "The Sexton", "Our Elsie",
            "Old Barnaby", "Dairymaid Dell", "The Beekeeper", "The Blacksmith", "Brother Oswin", "Nan", "The Reeve", "Shepherd Lyle", "Young Tam", "Mistress Oakes", "The Midwife", "Grandpa Marsh", "The Hedger", "Aunt Marigold", "The Ploughman",
        ],
        (Maker::Hob, "old") => &["Old", "Old", "Old", "Dear", "Plain", "Good", "Poor", "Little", "Stout", "Cross"],
        (Maker::Hob, "virtue") => &[
            "Mercy", "Patience", "Charity", "Temperance", "Constance", "Prudence", "Grumble", "Thunder", "Contrary", "Bess", "Dobbin", "Harry", "Rosie", "Marrowbone", "Buttercup", "Daisy", "Bramble", "Hob", "Grievance", "Comfort", "Obedience",
            "Amity", "Honesty", "Biddy", "Clover", "Gertie", "Crabapple", "Sorrel", "Dumpling", "Thistle", "Verity", "Nuisance", "Lullaby", "Sunday", "Suet",
        ],
        (Maker::Hob, "bonny") => &["Bonny", "Long", "Sweet", "Lucky", "Fair", "Silent", "Merry", "Sleepy", "Early", "Barefoot", "Rainy", "Freckled", "Stubborn", "Thrifty", "Singing"],
        (Maker::Hob, "meg") => &["Meg", "Nell", "Kate", "Annis", "Joan", "Peg", "Sal", "Dolly", "Tess", "Bet", "Wren", "Polly", "Hollie", "Ada", "Fern", "Maren"],
        (Maker::Hob, "fox") => &["Fox", "Crow", "Rook", "Magpie", "Weasel", "Badger", "Hare", "Wolf", "Stoat", "Pigeon", "Rabbit", "Rat", "Boar", "Poacher", "Goose", "Jackdaw", "Tinker", "Mole"],
        (Maker::Hob, "fate") => &["Farewell", "Regret", "Comeuppance", "Reckoning", "Last Supper", "Surprise", "Bad Day", "Lesson", "Sorrow", "Lament", "Undoing", "Goodnight", "Dismay", "Wages", "Homecoming"],
        (Maker::Hob, "saying") => &[
            "First Frost", "Last Sheaf", "Good Fences", "Good Neighbour", "Early to Bed", "Supper Bell", "Church Mouse", "Hen's Teeth", "Muck and Brass", "Bread and Dripping", "Wet Harvest", "Sunday Manners", "Shut That Gate", "Mind the Step",
            "Over the Mantel", "Pigs Might Fly", "Cold Porridge", "Barley Moon", "Long Acre", "Rain Before Seven", "Bees in the Thatch", "Half a Loaf", "Cat Among Pigeons", "Proof of the Pudding", "Home by Dark", "Stitch in Time", "Dog in the Manger",
            "Back Before Milking", "Kettle's On", "Say Grace",
        ],
        (Maker::Hob, "penny") => &["Penny", "Two-Penny", "Three-Penny", "Sixpenny", "Ninepenny", "Shilling", "Half-Crown", "Farthing", "Florin", "Sovereign"],
        (Maker::Hob, "farm") => &["Oakacre", "Barleyford", "Millbrook", "Thistlewick", "Wrenhollow", "Hazelcroft", "Harvest", "Mantelpiece", "Churchyard", "Long Barn", "Orchard", "Market Day"],
        (Maker::Hob, "low") => &["Apprentice's", "First Try", "Wobbly", "Rainy Day", "Left-Handed", "Twice-Mended"],
        (Maker::Hob, "high") => &["Harvest Queen", "Smith's Own", "Daughter's Dowry", "Prize of the Fair", "Best of the Batch", "Last Good Iron"],

        // ---- gilt and walnut
        (Maker::Verrier, "baron") => &["Le Baron", "Le Duc", "Le Comte", "Le Chevalier", "Le Vicomte", "Le Cardinal", "Le Marquis", "Le Prétendant", "Le Notaire", "L'Abbé", "Le Cousin", "Le Rival", "Le Docteur", "Le Colonel", "Le Gendre", "Le Voisin", "Le Ministre", "Le Maestro"],
        (Maker::Verrier, "reine") => &["La Reine", "La Marquise", "La Comtesse", "La Duchesse", "La Baronne", "La Dauphine", "La Veuve", "La Soprano", "La Cousine", "La Voisine", "La Gouvernante", "La Rivale", "La Princesse", "La Tante", "La Fiancée"],
        (Maker::Verrier, "madame") => &["Madame Verrier", "Monsieur Verrier", "Young Verrier", "The Duchess", "The Late Duke", "The Dauphin", "The Ambassador", "The Cardinal", "Mademoiselle Odile", "The Prefect", "The Dowager", "Cousin Lucien", "The Soprano", "The King's Dentist", "The Vicomte", "Aunt Solange", "The Second Husband", "The Notary", "The Conductor", "The Chaperone"],
        (Maker::Verrier, "regret") => &["Regret", "Apology", "Reply", "Compliments", "Condolences", "Indiscretion", "Last Word", "Excuse", "Farewell", "Discretion", "Invitation", "Confession", "Embarrassment", "Satisfaction", "Good Name", "Patience", "Gloves", "Opinion", "Alibi", "Perfume", "Encore"],
        (Maker::Verrier, "mot") => &[
            "Pas de Deux", "Un Mot", "Adieu", "Au Revoir", "Enchanté", "Après Vous", "Sans Souci", "Coup de Grâce", "Faux Pas", "Bon Mot", "Petit Four", "Nuit Blanche", "Mille Regrets", "Toujours", "Jamais", "Sans Rancune", "À Bientôt", "Tête-à-Tête",
            "Rendez-Vous", "Dernier Cri", "Entre Nous", "Carte Blanche", "Idée Fixe", "Belle Époque", "Bonne Nuit", "En Garde", "Merci Quand Même", "Point Final", "Hors de Question", "Tant Pis", "Quel Dommage", "Savoir-Vivre", "Noblesse Oblige", "Billet-Doux", "À Demain", "L'Addition",
        ],
        (Maker::Verrier, "lys") => &["Lys", "Soupir", "Salut", "Serment", "Cygne", "Faucon", "Rossignol", "Miroir", "Velours", "Corbeau", "Secret", "Silence", "Jardin", "Menuet"],
        (Maker::Verrier, "noir") => &["Noir", "Doré", "Blanc", "Cruel", "Perdu", "Royal", "Fatal", "Discret", "Éternel", "Galant", "Superbe"],
        (Maker::Verrier, "rose") => &["Rose", "Nuit", "Perle", "Étoile", "Promesse", "Valse", "Larme", "Dame", "Épine", "Colombe", "Réponse", "Révérence", "Couronne"],
        (Maker::Verrier, "noire") => &["Noire", "Dorée", "Blanche", "Cruelle", "Perdue", "Royale", "Fatale", "Discrète", "Éternelle", "Galante", "Superbe"],
        (Maker::Verrier, "house") => &["Delacourt", "Marchand", "Rosier", "Beaumarais", "Lefèvre", "Montclair", "Duval", "Chastain", "Girault", "Belrose", "Fontanel", "Aubert"],
        (Maker::Verrier, "low") => &["Second-Best", "Servants' Hall", "Rehearsal", "Unsigned"],
        (Maker::Verrier, "high") => &["Pièce Unique", "Edition of One", "Signed", "For the Opera"],

        // ---- the arsenal
        (Maker::Union, "nick") => &[
            "Harvester", "Caretaker", "Handshake", "Paperweight", "Long Weekend", "Taxpayer", "Night Shift", "Foreman", "Commuter", "Lunch Break", "Timecard", "Ticket Inspector", "Turnstile", "Streetcar", "Nine-to-Five", "Dispatcher", "Bus Driver", "Standard Issue",
            "Crowd Pleaser", "Peacetime", "Rain Check", "Day Labourer", "Lost Property", "Right of Way", "Grey Monday", "Old Reliable", "Lamplighter", "Doorman", "Landlord", "Eviction", "Civil Servant", "Last Tram", "Stationmaster", "Typist", "Form 12",
            "Bargain Basement", "Roll Call", "Snow Day", "Payday", "Coat Check", "Janitor", "Traffic Warden", "Postman", "Registrar", "Coffee Break", "Third Floor", "Fire Drill", "Fine Print", "Sick Leave", "Moving Day", "Closing Time", "Exact Change",
            "Overcoat", "Neighbour", "Homecoming", "Plumber", "Bricklayer", "Breadwinner", "Milkman", "Substitute Teacher", "Lost Umbrella", "Queue Here",
        ],
        (Maker::Union, "low") => &["Condemned", "Training", "Twice-Repaired", "Surplus", "Evidence-Room", "Drill"],
        (Maker::Union, "high") => &["Presentation", "Commissioner's", "Retirement", "Parade"],

        // ---- for the glove box
        (Maker::Quietline, "polite") => &[
            "Courtesy", "Discretion", "Small Talk", "Previous Engagement", "Regrets Only", "Out of Office", "Quiet Word", "Exit Interview", "Any Other Business", "Kind Regards", "Yours Sincerely", "No Reply", "Early Retirement", "Second Opinion", "Cold Call",
            "Loose End", "Golden Handshake", "Severance", "Cocktail Hour", "Room Service", "Late Checkout", "Do Not Disturb", "Overnight Bag", "Duty Free", "Low Profile", "Good Manners", "Side Door", "Service Entrance", "White Lie", "Clean Break", "Soft Close",
            "Tactful Silence", "No Comment", "Working Lunch", "Business Casual", "Thank-You Note", "Personal Day", "Moment Alone", "Private Number", "Window Seat", "Gentle Reminder", "Housekeeping", "Wrong Number", "Coat Pocket", "Interlude", "Quick Question",
            "Off the Record", "Dress Code", "Table for One", "Last Orders", "Unlisted", "Weekend Away", "Change of Plan", "Mutual Friend", "Best Wishes", "Prior Notice", "Goodnight Call", "Closing Remarks", "Light Supper", "Cloakroom",
        ],
        (Maker::Quietline, "role") => &[
            "Understudy", "Silent Partner", "Substitute", "Plus One", "House Guest", "Night Porter", "Second Cousin", "Locum", "Stand-In", "Interpreter", "Accountant", "Auditor", "Neighbour", "Concierge", "Go-Between", "Ghostwriter", "Good Listener",
            "Last Guest", "Wallflower", "Usher", "Caterer", "Bystander", "Alibi", "Proofreader", "Anaesthetist", "Florist", "Lift Attendant", "Piano Tuner", "Receptionist",
        ],
        (Maker::Quietline, "quiet") => &["Discreet", "Quiet", "Polite", "Patient", "Punctual", "Invisible", "Private", "Modest", "Thoughtful", "Tidy", "Soft-Spoken", "Well-Dressed", "Absent", "Unlisted", "Prompt", "Smiling"],
        (Maker::Quietline, "night") => &["by Appointment", "Before Dinner", "After Hours", "in Confidence", "Off Season", "in Passing", "for Two", "on Request"],
        (Maker::Quietline, "low") => &["Returned", "Showroom", "Refurbished", "Trial"],
        (Maker::Quietline, "high") => &["Signed", "Black Tie", "Off List", "Final Draft"],

        // ---- coils and warning labels
        (Maker::Raijin, "word") => &[
            "Kaminari", "Inazuma", "Raimei", "Shiden", "Hibana", "Arashi", "Rakurai", "Tatsumaki", "Teiden", "Enrai", "Shunrai", "Raiju", "Namazu", "Kurage", "Hotaru", "Harigane", "Jishaku", "Denko", "Byakurai", "Unagi", "Kage", "Yoru", "Hayate", "Susanoo", "Tsubame",
            "Suzume", "Tombo", "Hannya", "Kitsune", "Tanuki", "Ronin", "Kabuto", "Kiba", "Tsuno", "Tora", "Hibiki", "Todoroki", "Ikazuchi", "Narukami", "Kumo", "Mukade", "Shachi", "Karasu", "Yamabiko", "Neon Oni", "Asagiri", "Tokage", "Kawasemi",
        ],
        (Maker::Raijin, "label") => &["Warranty Void", "Do Not Touch", "Keep Dry", "Mind the Gap", "High Voltage", "No User Parts", "Grounded", "Live Wire", "Brownout", "Surge", "Blackout", "Dead Short", "Open Circuit", "Trip Switch", "Danger of Death", "Stand Clear", "Last Train", "Static Cling", "Insulated", "Hard Reset", "Bad Sector"],
        (Maker::Raijin, "low") => &["Prototype", "Bootleg", "Unlicensed", "Cracked", "Recalled"],
        (Maker::Raijin, "high") => &["Zero", "Shogun", "Black Label", "Final"],

        // ---- black steel for black days
        (Maker::Eisenbart, "adj") => &["Letzte", "Stille", "Schwarze", "Kalte", "Späte", "Fromme", "Lange", "Bleiche", "Ewige", "Stumme", "Graue", "Verlorene", "Ungebetene", "Müde", "Gerechte", "Strenge", "Dunkle", "Einsame", "Hungrige", "Geduldige", "Nächtliche", "Siebte", "Vergessene", "Finstere"],
        (Maker::Eisenbart, "gast") => &["Gast", "Nachbar", "Richter", "Küster", "Abschied", "Winter", "Rabe", "Hirte", "Schnitter", "Zeuge", "Wirt", "Förster", "Glöckner", "Pfarrer", "Freund", "Vorhang", "Gruß", "Wächter", "Totengräber", "Mond", "Gang", "Onkel", "Notar"],
        (Maker::Eisenbart, "stunde") => &["Stunde", "Witwe", "Glocke", "Antwort", "Messe", "Krähe", "Nacht", "Frage", "Ruhe", "Mahnung", "Weide", "Buße", "Kerze", "Einladung", "Schwester", "Post", "Reise", "Rechnung", "Suppe", "Tante", "Pause"],
        (Maker::Eisenbart, "wort") => &["Wort", "Lied", "Urteil", "Gebet", "Tor", "Licht", "Amen", "Mahl", "Geleit", "Zeugnis", "Schweigen", "Erbe", "Läuten", "Kapitel", "Testament", "Formular"],
        (Maker::Eisenbart, "weide") => &[
            "Trauerweide", "Totenglocke", "Nachtwache", "Aschermittwoch", "Kreuzgang", "Krähenfuß", "Rabenlied", "Sargnagel", "Grabgesang", "Schlussakkord", "Seelenruhe", "Schwarzdorn", "Eisenkraut", "Novemberlied", "Nebelhorn", "Winterkorn", "Schlachtplatte",
            "Feierabend", "Hausordnung", "Kehrwoche", "Katzenjammer", "Donnerwetter", "Poltergeist", "Fingerhut", "Nachtschatten", "Wolfsmilch", "Allerseelen", "Totensonntag", "Weltschmerz", "Paukenschlag", "Kehraus", "Mitternacht", "Eisenhut", "Knochenmühle",
            "Galgenfrist", "Stammgast", "Schadenfreude", "Zapfenstreich", "Regenschirm", "Eulenspiegel",
        ],
        (Maker::Eisenbart, "glocke") => &["glocke", "gruß", "wächter", "lied", "gast", "schlag", "kelch", "krone", "faust", "nacht", "segen", "kerze", "ruf", "garten", "hammer", "weide", "vogel", "tor", "mahl", "mantel", "bruder", "gebet", "stunde", "post", "kammer", "tante", "walzer", "suppe"],
        (Maker::Eisenbart, "low") => &["Gesellenstück", "Ausschuss", "Übungsstück"],
        (Maker::Eisenbart, "high") => &["Meisterstück", "Sonntagsstück", "Erbstück"],

        // ---- one line about the weather
        (Maker::Shirakawa, "autumn") => &["Autumn", "First Snow", "Late Spring", "Midwinter", "Evening", "Dawn", "Rain", "Moonlit", "Windless", "Thaw", "Plum Rain", "Harvest Moon", "Mist", "Cold Morning", "Lantern", "Cedar", "Empty", "Heron", "Quiet Water", "Late Bell", "Bamboo", "Ninth Month", "Wild Plum", "Frost"],
        (Maker::Shirakawa, "crossing") => &["Crossing", "Ford", "Bridge", "Gate", "Path", "Pass", "Shore", "Garden", "Valley", "Shrine", "Field", "Pond", "Steps", "Village", "Harbour", "River", "Orchard", "Well", "Ferry", "Hut", "Ridge"],
        (Maker::Shirakawa, "nine") => &["Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten", "Eleven", "Twelve", "Forty", "A Hundred", "A Thousand", "No"],
        (Maker::Shirakawa, "herons") => &["Herons", "Cranes", "Crows", "Pines", "Lanterns", "Bells", "Carp", "Geese", "Foxes", "Maples", "Steps", "Petals", "Waves", "Moths", "Ravens", "Reeds", "Swallows", "Oxen", "Winters", "Kettles", "Farewells", "Rooftops", "Umbrellas", "Letters", "Islands", "Snowfalls", "Sleepers"],
        (Maker::Shirakawa, "snow") => &["Snow on", "Rain on", "Moon Over", "Wind in", "Frost on", "Mist Over", "Smoke Over", "Dew on", "Light in", "Footprints by", "A Bell Beyond", "Nobody at"],
        (Maker::Shirakawa, "eaves") => &["the Eaves", "the Reeds", "the Pines", "the Ferry", "the Bell Tower", "the Pass", "the Barley", "the Empty House", "the Far Shore", "the Cedars", "the Old Road", "the Temple Steps", "the Well", "the Gate", "the Orchard", "the Rice Fields", "the Teahouse", "the Bridge"],
        (Maker::Shirakawa, "crane") => &["Heron", "Crane", "Pine", "Willow", "Carp", "Moon", "Fox", "River", "Bell", "Lantern", "Crow", "Reed", "Maple", "Cicada", "Plum Tree", "Ferryman", "Pilgrim", "Kettle", "Moth", "Stone", "Sleeve", "Cat", "Umbrella"],
        (Maker::Shirakawa, "dusk") => &["Dusk", "Dawn", "Midnight", "Low Water", "the Door", "the Crossroads", "Year's End", "First Light", "the Well", "Rest"],
        (Maker::Shirakawa, "waited") => &["Waited", "Did Not Ring", "Went Home", "Turned Back", "Knew the Way", "Would Not Bow", "Came Late", "Kept Quiet", "Forgot", "Stood in Rain", "Never Landed", "Saw It All", "Left Early"],
        (Maker::Shirakawa, "fold") => &["Second Drawing", "Third Drawing", "Fourth Drawing", "Fifth Drawing", "First Folding", "Ninth Folding", "Twelfth Folding", "Forged in Snow", "Forged at Night", "Reforged"],
        (Maker::Shirakawa, "low") => &["Pupil's", "Twice-Straightened", "Unsigned", "Practice"],
        (Maker::Shirakawa, "high") => &["Never Drawn", "Signed", "the Shrine's Own", "Drawn Once"],

        // ---- red brass and steam
        (Maker::Cinderlock, "bellows") => &["Bellows", "Boiler", "Furnace", "Crucible", "Kiln", "Stoker", "Foundry", "Rivet", "Piston", "Slag", "Flywheel", "Drop-Forge", "Gantry", "Coke", "Chimney", "Valve", "Gasket", "Smelter", "Pit-Head", "Whistle", "Drayman's", "Tunnel", "Steam", "Brewer's", "Quarry"],
        (Maker::Cinderlock, "clinker") => &[
            "Clinker", "Slagheap", "Firedamp", "Pit Canary", "Tap Hole", "Blast Furnace", "Short Fuse", "Payday", "Steam Whistle", "Brimstone", "Long Drop", "Chimney Sweep", "Hard Coal", "Pig Iron", "Cave-In", "Cold Shut", "Tommy Knocker", "Beer Money", "Broken Lamp", "Ash Pan",
            "Blackdamp", "Loose Rock", "Full Tub", "Top Brass", "Hot Rivet", "Bad Seam",
        ],
        (Maker::Cinderlock, "shift") => &["First Shift", "Second Shift", "Night Shift", "Double", "Level Nine", "Forgeday", "Ashday", "Old Man's", "Bottom Level"],
        (Maker::Cinderlock, "boss") => &["Hammerfell", "Pitsworth", "Coalbeck", "Kettleblack", "Rivett", "Gantry", "Undercroft", "Tinhand", "Old Drummond", "Big Marta", "The Foreman", "The Shot-Firer", "Smelter", "The Pit Boss", "Boltwright", "Lodestone"],
        (Maker::Cinderlock, "temper") => &["Temper", "Thumb", "Opinion", "Short Cut", "Bad Knee", "Last Word", "Pension", "Lunch", "Fuse", "Overtime", "Good Eye", "Lucky Hat", "Retirement", "Round", "Tab", "Excuse", "Song", "Wager"],
        (Maker::Cinderlock, "low") => &["Moonday Morning", "Apprentice's", "Scrap-Heap", "Leaking", "Cold-Riveted"],
        (Maker::Cinderlock, "high") => &["Guild", "Master Founder's", "Exhibition", "Hallmarked"],

        // ---- for decks, in weather
        (Maker::Wrackham, "widow") => &["Widow", "Drowned Man", "Ferryman", "Harbourmaster", "Lighthouse Keeper", "Cooper", "Bosun", "Cabin Boy", "Purser", "Pilot", "Wrecker", "Whaler", "Net-Mender", "Fishwife", "Smuggler", "Excise Man", "Sexton", "Stowaway", "Mermaid", "Ship's Cat"],
        (Maker::Wrackham, "gannet") => &["Gannet", "Gull", "Cormorant", "Petrel", "Tern", "Fulmar", "Kittiwake", "Albatross", "Shearwater", "Curlew", "Heron", "Razorbill", "Skua", "Puffin", "Oystercatcher"],
        (Maker::Wrackham, "portion") => &["Portion", "Due", "Share", "Wages", "Lament", "Farewell", "Tithe", "Toll", "Luck", "Promise", "Ransom", "Debt", "Comfort", "Answer", "Knock", "Supper", "Lantern", "Burden", "Blessing", "Good Eye", "Dowry"],
        (Maker::Wrackham, "tide") => &[
            "Low Water", "Spring Tide", "Dead Reckoning", "Slack Water", "Red Sky", "Lee Shore", "Man Overboard", "Full Fathom", "Davy's Handshake", "Brine and Sorrow", "Loose Cannon", "Ballast", "Never Whistle", "Salt the Step", "No Bell at Sea", "Out Past the Bar", "Keep Her Steady", "Fair Weather Friend",
            "All Hands", "Any Port", "Home on the Ebb", "The Wrong Harbour", "Cold Berth", "Shoal Water",
        ],
        (Maker::Wrackham, "good") => &["Good", "Fair", "Merry", "Patient", "Lonely", "Faithful", "Sorry", "Brave", "Salt-Eaten", "Second", "Last", "Lucky", "Unsinkable", "Weeping", "Homeward"],
        (Maker::Wrackham, "intent") => &["Intent", "Wind", "Promise", "Margaret", "Harbour", "Adventure", "Fortune", "Morning", "Return", "Crossing", "Venture", "Endeavour", "Catch", "Passage"],
        (Maker::Wrackham, "salt") => &["Salt", "Contrary", "Barnacle", "Drowned", "Stormy", "Tarry", "Laughing", "Windward", "Leeward", "Midnight", "Seasick", "Dockside"],
        (Maker::Wrackham, "marina") => &["Marina", "Pearl", "Margaret", "Morwenna", "Nerys", "Coral", "Linnet", "Isla", "Demelza", "Tansy", "Corrie", "Skye", "Rhosyn", "Susannah"],
        (Maker::Wrackham, "port") => &["Gullhaven", "Brinewick", "Tarness", "Stormreach", "Herring-Boat", "Quayside", "Ropewalk", "Lifeboat", "Lighthouse", "Fish-Quay"],
        (Maker::Wrackham, "low") => &["Salvaged", "Dredged-Up", "Bilge", "Beachcomber's", "Water-Logged"],
        (Maker::Wrackham, "high") => &["Admiral", "Commodore", "Sea King", "Lost Fleet", "Figurehead"],

        // ---- the sun, taken indoors
        (Maker::Sethar, "noon") => &["Noon", "Dawn", "Dusk", "Zenith", "Oath", "Voice", "Mercy", "Judgement", "Breath", "Feather", "Shadow", "Vigil", "Patience", "Harvest", "Silence", "Right Hand", "Morning", "Promise", "Gold", "Watchman"],
        (Maker::Sethar, "ossur") => &["Ossur", "Kharet", "Neophis", "Osnath", "Djebeth", "Shadara", "Ureth", "Hetzir", "Senkhet", "Merneth", "Tahdara", "Amkhet", "Ibzir", "Urmar", "Khasuun", "Zubeth"],
        (Maker::Sethar, "day") => &["the Long Day", "the Ninth Step", "the Reeds", "the Lower Sun", "the Second River", "the Open Door", "the Dry Season", "the White City", "a Hundred Suns", "the Lion's Hour", "the Last Cistern", "the Salt Road", "the Lamps", "the Seventh Gate", "the Quiet Kings", "the Glass Dunes", "the Unburnt", "the Well"],
        (Maker::Sethar, "psalm") => &["Psalm", "Hymn", "Litany", "Proverb", "Lament", "Vow", "Song", "Blessing", "Verse", "Chant", "Riddle", "Parable", "Reckoning"],
        (Maker::Sethar, "seven") => &["Two", "Three", "Four", "Five", "Six", "Seven", "Nine", "Twelve", "Forty", "Seventy", "The Last of the", "The First of the"],
        (Maker::Sethar, "suns") => &["Suns", "Noons", "Days", "Steps", "Gates", "Lamps", "Wells", "Lions", "Reeds", "Kings", "Vultures", "Veils", "Jars", "Names", "Dunes", "Ancestors", "Mirrors", "Wardens"],
        (Maker::Sethar, "sand") => &["Sand", "River", "Sun", "Wind", "Well", "Desert", "Lamp", "Vulture", "Mountain", "Reed"],
        (Maker::Sethar, "keeps") => &["Keeps", "Owes", "Forgets", "Remembers", "Returns", "Takes Back", "Does Not Say", "Saw", "Was Promised"],
        (Maker::Sethar, "low") => &["Acolyte's", "Mud-Brick", "Pilgrim's", "Unblessed"],
        (Maker::Sethar, "high") => &["High Priest", "Crown", "First Light", "Lawgiver", "Great Lamp"],

        // ---- pipes, heat and optimism
        (Maker::Gutter, "thatll") => &[
            "That'll Do", "Near Enough", "Good Enough", "Mostly Safe", "Duck", "Not My Fault", "It Goes Bang", "Last Try", "Oops", "Stand Well Back", "Other End", "Trust Me", "Works Some Days", "Three Bolts Over", "Spare Parts", "Don't Drop It", "Ask the Dog", "Plan B", "Plan C",
            "Cheaper Than Talking", "Loose Screw", "Short Straw", "Lucky Dip", "Leftovers", "Rent Money", "Sorry in Advance", "Hold Still", "No Refunds", "Don't Ask", "Whose Turn Is It", "Close Your Eyes", "Seemed Clever", "Tuesday's Idea", "Bits", "Bless This Mess", "Finders Keepers",
            "You First", "Point and Pray", "Technically a Weapon", "Better Than Nothing",
        ],
        (Maker::Gutter, "pipe") => &["Pipe Dream", "Pipe Down", "Wet Powder", "Loud End First", "Mind the Muzzle", "Big Noise", "Down the Drain", "Hot Air", "Bang for the Buck", "Everybody Down", "Misfire", "Holes to Order"],
        (Maker::Gutter, "mister") => &["Mister", "Mister", "Missus", "Doctor", "Captain", "Little", "Big", "Uncle", "Auntie", "Saint", "Professor", "Young", "Lucky", "Sergeant"],
        (Maker::Gutter, "bang") => &["Bang", "Boom", "Clunk", "Rattle", "Bitey", "Sparks", "Fizz", "Ouch", "Wallop", "Thump", "Crackle", "Splinter", "Scrap", "Clatter", "Whoops", "Racket", "Pop", "Kaput", "Grumble", "Rusty", "Gasket", "Clang", "Wobble", "Hiccup", "Smoke", "Tin", "Trouble"],
        (Maker::Gutter, "nails") => &["Nails", "Pipes", "Spit", "String", "Rust", "Tape", "Tin", "Wire", "Glue", "Bolts", "Scrap", "Grease", "Springs", "Screws", "Solder", "Bent Forks"],
        (Maker::Gutter, "hope") => &["Hope", "Prayers", "Spite", "Luck", "Temper", "Thunder", "Regret", "Guesswork", "Bad Ideas", "Gravity", "Good Wishes", "Optimism", "Wishful Thinking", "Consequences", "No Manners", "a Bit of Tin"],
        (Maker::Gutter, "grit") => &["Grit", "Sump", "Muzz", "Two-Thumbs", "Old Sludge", "Nails", "Lefty", "Spanner", "Slip", "Dregs", "Patch", "Wheezy", "Cinders", "Toad", "Crowbar", "Midge", "Soot"],
        (Maker::Gutter, "idea") => &["Last Idea", "Best Idea", "Third Try", "Big Day", "Masterpiece", "Mistake", "Good Arm", "Retirement", "Birthday", "Missing Finger", "Pride", "Excuse", "Pension", "Second Go", "Eyebrows", "Funeral", "Inheritance"],
        (Maker::Gutter, "kettle") => &["Kettle", "Boiler", "Drainpipe", "Bedframe", "Stovepipe", "Bicycle", "Gutter", "Tin Bath", "Sewer", "Radiator", "Lamppost", "Biscuit Tin", "Hubcap", "Railing", "Marketday", "Moonday", "Scrapyard", "Back Alley", "Downpipe", "Hot-Water"],
        (Maker::Gutter, "low") => &["Still Attached", "Half of It", "Not Finished", "Hold It Together", "Held On by Paint", "Mind Your Fingers", "Do Not Shake", "What Could Go Wrong", "{grit}'s First Go", "{kettle} on a Stick", "{nails} and Not Much Else"],
        (Maker::Gutter, "high") => &["The One That Works", "Properly Made This Time", "Actually Rather Good", "{grit}'s Pride and Joy", "The Good {kettle}", "Measured It and Everything", "{mister} {bang} the Great"],

        // ---- one careful owner
        (Maker::Tarnish, "nearly") => &[
            "Nearly New", "Second Wind", "One Careful Owner", "Sold as Seen", "No Refunds", "Under the Counter", "Ask No Questions", "Cash Only", "Like New", "Price on Request", "Last One Left", "Found Money", "Mint, Ish", "Reconditioned", "Good Bones", "Slightly Foxed",
            "Bought in Haste", "Everything Must Go", "Discontinued", "Shop Soiled", "Clearance", "Some Assembly", "Never Collected", "Best Offer", "Serial Removed", "Lovely Condition", "Fell Off a Cart", "For a Friend", "Don't Ask Whose", "Small Dent", "Usual Discount", "Buyer Beware",
        ],
        (Maker::Tarnish, "fired") => &["Barely Fired", "Never Fired, Hardly", "Fired Once, Honest", "Blanks Only", "Range Use Only", "One Previous Hole"],
        (Maker::Tarnish, "quick") => &["Quick", "Fast", "Loose", "Easy", "Copper", "Tarnished", "Crooked", "Sharp", "Slippery", "Second", "Third", "Cheap", "Pawned", "Patched", "Hasty", "Bad", "Bent", "Counterfeit", "Unclaimed", "Honest"],
        (Maker::Tarnish, "penny") => &["Penny", "Change", "Money", "Practice", "Terms", "Bargain", "Receipt", "Ticket", "Deal", "Handshake", "Discount", "Promise", "Sale", "Interest", "Owner", "Life", "Thought", "Helping", "Honeymoon", "Alibi", "Uncle", "Guarantee"],
        (Maker::Tarnish, "third") => &["Second", "Third", "Fourth", "Fifth", "Sixth", "Seventh", "Umpteenth"],
        (Maker::Tarnish, "low") => &["As Is", "Spares or Repair", "Lot {nnn}, Water Damage", "Lot {nnn}, Some Rust", "Lot {nnn}, Bits Missing", "Lot {nnn}, No Returns"],
        (Maker::Tarnish, "high") => &["Actually New", "Worth Every Penny", "The Real Thing", "Too Good to Sell", "Lot 1, Not for Sale", "The {quick} Fortune"],

        // ---- what fell with the star
        (Maker::Visitor, "odd") => &["Pretty", "Warm", "Patient", "Listening", "Dreaming", "Soft", "Wrong", "Ticking", "Glassy", "Slippery", "Breathing", "Smiling", "Sleeping", "Upside-Down", "Unblinking", "Polite", "Wet", "Folded"],
        (Maker::Visitor, "thing") => &["Thing", "Thing", "Lamp", "Shell", "Egg", "Flute", "Lantern", "Eel", "Beetle", "Spoon", "Whistle", "Toy", "Tooth", "Snail", "Kettle", "Pebble", "Bone", "Seed", "Pod", "Cricket"],

        // ---- for handling stock
        (Maker::Husbandry, "hold") => &["HOLD", "CALM", "STILL", "DRIVE", "SORT", "COUNT", "TAG", "PEN", "TURN", "QUIET", "LEAD", "DRAW", "CULL", "FEED", "WEIGH", "GRADE", "SETTLE", "HERD", "STAND", "KNEEL", "CLOSE", "WAIT", "THIN", "REST"],
        (Maker::Husbandry, "abc") => &["a", "b", "c", "d", "e", "x"],
        (Maker::Husbandry, "low") => &["REJECT", "B-STOCK", "WORN", "RETURNED"],
        (Maker::Husbandry, "high") => &["PRIME", "BREEDER", "GRADE A", "FIRST"],

        // ---- from before anybody
        (Maker::Elder, "was") => &["Was", "Waits", "Slept", "Stood", "Lay", "Listened", "Woke", "Knelt", "Turned", "Stayed", "Remembers", "Went"],
        (Maker::Elder, "under") => &["Under the Hill", "Below the Well", "Behind the Door", "in the Stone", "Beneath the Road", "Before the Names", "Under the Ice", "Between the Walls", "at the Bottom", "After the Last Bell", "Beyond the Lamp", "Under the Floor", "Before the Sun", "Below the Cellar", "Past the Last Step"],
        (Maker::Elder, "first") => &["First", "Last", "Ninth", "Unlit", "Nameless", "Sunken", "Sleeping", "Buried", "Thirteenth", "Forgotten", "Silent", "Inward", "Lidless", "Standing", "Unanswered"],
        (Maker::Elder, "stone") => &["Stone", "Door", "Silence", "Lamp", "Name", "King", "Stair", "Bell", "Tooth", "Shadow", "Pillar", "Well", "Answer", "Hand", "Weight", "Step", "Root"],
        (Maker::Elder, "door") => &["Door", "Shadow", "Bell", "King", "Road", "Lamp", "Name", "Stair", "Prayer", "Footstep", "Key", "Voice", "Night"],
        (Maker::Elder, "house") => &["a House", "a Wall", "a Tongue", "a Face", "an End", "a Flame", "an Owner", "a Landing", "an Answer", "a Foot", "a Lock", "a Mouth", "Morning"],
        (Maker::Elder, "rain") => &["Rain", "Fear", "Names", "Counting", "Doors", "Sleep", "Grief", "Prayer", "Iron", "Kings", "the Hills", "Words", "Bread", "Mercy", "Morning"],
        (Maker::Elder, "high") => &["The King", "The Whole Night", "The Crown", "The Only Light", "The Weight of the World"],

        // ---- whatever was lying about
        (Maker::Nobody, "retired") => &[
            "Retired", "Repurposed", "Promoted", "with a Nail", "Reconsidered", "on Holiday", "Unwilling", "Out of Work", "in a New Line", "Widowed", "Disgraced", "Called Up", "Volunteered", "Doing Its Best", "Misunderstood", "Slightly Used", "Borrowed", "Never Returned", "Under Protest",
            "Seeing the World", "with Ambitions", "Acting Up", "Once Loved", "Found", "Damp", "Not Sorry", "Newly Cross", "Taking a Stand", "Beside Itself",
        ],
        (Maker::Nobody, "nearly") => &["Perfectly Good", "Upset", "Loose", "Surprised", "Runaway", "Stout", "Splintery", "Unimpressed", "Neglected", "Determined", "Ordinary", "Handy", "Reluctant"],
        _ => &["Thing"],
    }
}

/// How whoever speaks plainly puts it: what it does, in a word.
fn eff(k: &str) -> Words {
    match k {
        "Spark" => &["Crackling", "Storm-Struck", "Prickling", "Lightning-Fed", "Galvanic"],
        "Ember" => &["Smouldering", "Hearth-Lit", "Cinder-Eyed", "Red-Hot", "Kindled", "Scorching"],
        "Rime" => &["Frosted", "Hoar-Bitten", "Winter-Fed", "Rimed", "Ice-Hearted"],
        "Vitriol" => &["Vitriolic", "Corroding", "Sour", "Blistering", "Etching"],
        "Star" => &["Star-Fed", "Glimmering", "Fallen", "Too-Bright"],
        "Hum" => &["Humming", "Singing", "Bell-Tongued", "Droning"],
        "Shove" => &["Heavy-Handed", "Weighty", "Leaning", "Overbearing"],
        "Sting" => &["Nettled", "Wasp-Fed", "Stinging", "Venomous", "Hornet-Mouthed"],
        "Burst" => &["Thunderous", "Blasting", "Short-Fused", "Loud-Mouthed"],
        "Marrow" => &["Marrow-Fed", "Red-Veined", "Lukewarm"],
        "Long" => &["Long", "Far-Reaching", "Long-Armed"],
        "Short" => &["Short", "Stubby", "Cut-Down"],
        "Heavy" => &["Heavy", "Stout", "Broad-Shouldered"],
        "Light" => &["Light", "Featherweight", "Airy"],
        "Quick" => &["Quick", "Brisk", "Hasty"],
        "Hungry" => &["Hungry", "Twice-Loaded", "Deep-Pocketed", "Well-Fed"],
        "Patient" => &["Patient", "Unhurried", "Slow-Spoken"],
        "Hushed" => &["Hushed", "Soft-Spoken", "Whispering"],
        "Steady" => &["Steady", "Sober", "Level-Headed"],
        "Easy" => &["Easy", "Obliging", "Good-Natured"],
        "Mean" => &["Mean", "Spiteful", "Bad-Tempered", "Ill-Natured"],
        "Keen" => &["Keen", "Thrice-Whetted", "Hair-Splitting"],
        "Piercing" => &["Piercing", "Needling", "Far-Going"],
        "Skipping" => &["Skipping", "Stone-Skipping", "Rebounding"],
        "Twinned" => &["Twinned", "Double", "Twice-Over"],
        "Stammering" => &["Stammering", "Stuttering", "Thrice-Told"],
        "Staggering" => &["Staggering", "Floor-Finding", "Skittling"],
        "Sweeping" => &["Sweeping", "Wide-Swinging", "Scything"],
        "Dreadful" => &["Dreadful", "Ill-Omened", "Unlovely"],
        "Thirsty" => &["Thirsty", "Never-Full", "Parched"],
        "Forked" => &["Forked", "Branching", "Far-Jumping"],
        "Branding" => &["Branding", "Unforgetting", "Marking"],
        "Faithful" => &["Faithful", "Never-Failing", "True-Hearted"],
        "Wandering" => &["Wandering", "Long-Nosed", "Corner-Turning"],
        "Honest" => &["Honest", "Straight", "Plain-Dealing"],
        "Gathering" => &["Gathering", "Brooding", "Long-Breathed"],
        "Feverish" => &["Feverish", "Hot-Headed", "Overheated"],
        "Gilded" => &["Gilded", "Sunday-Best", "Well-Dressed"],
        "Borrowed" => &["Borrowed", "Never-Returned", "Wrongly Named"],
        "Inherited" => &["Inherited", "Handed-Down", "Well-Remembered"],
        // (something new: until somebody finds a better word for it, its own will do)
        _ => crate::quirk::QUIRKS.iter().find(|q| q.id == k).map_or(&["Peculiar"], |q| std::slice::from_ref(&q.id)),
    }
}
/// Those who have a word of their own for it, and still say it plainly.
fn own_eff(m: Maker, k: &str) -> Option<Words> {
    Some(match (m, k) {
        (Maker::Cinderlock, "Ember") => &["White-Hot", "Banked", "Stoked", "Smouldering", "Red-Hot"],
        (Maker::Cinderlock, "Vitriol") => &["Acid-Dipped", "Pickled", "Etching"],
        (Maker::Cinderlock, "Burst") => &["Blasting", "Short-Fused", "Firedamp"],
        (Maker::Cinderlock, "Spark") => &["Live-Wired", "Galvanised", "Dynamo-Fed"],
        (Maker::Cinderlock, "Feverish") => &["Overstoked", "Boiling", "Red-Lined"],
        (Maker::Cinderlock, "Hungry") => &["Hopper-Fed", "Twice-Loaded", "Deep-Drawn"],
        (Maker::Sethar, "Ember") => &["Burning", "Noon-Lit", "Kiln-Fired", "Sun-Struck"],
        (Maker::Sethar, "Hum") => &["Chanting", "Singing", "Bronze-Voiced"],
        (Maker::Sethar, "Sting") => &["Asp-Kissed", "Scorpion-Fed", "Venomous"],
        (Maker::Wrackham, "Rime") => &["Ice-Bound", "Frozen-In", "Frosted"],
        (Maker::Wrackham, "Sting") => &["Weever-Finned", "Stinging", "Jellyfish"],
        (Maker::Wrackham, "Shove") => &["Rolling", "Broadside", "Heavy-Weather"],
        (Maker::Shirakawa, "Shove") => &["Weighty"],
        (Maker::Elder, "Hum") => &["Humming", "Low-Voiced", "Murmuring"],
        (Maker::Elder, "Rime") => &["Cold", "Frozen", "Breathless"],
        (Maker::Elder, "Shove") => &["Leaning", "Weighty", "Pressing"],
        (Maker::Tarnish, "Borrowed") => &["Pawned", "Unreturned", "Borrowed"],
        _ => return None,
    })
}

/// And as those put it who never say anything plainly.
fn hints(m: Maker, k: &str) -> Option<Words> {
    let v: &[(&str, Words)] = match m {
        Maker::Verrier => &[
            ("Spark", &["Électrique"]), ("Ember", &["à la Flamme", "au Feu"]), ("Rime", &["sous la Neige", "au Givre"]), ("Vitriol", &["au Vitriol"]), ("Star", &["des Étoiles"]), ("Hum", &["qui Chante", "en Musique"]), ("Shove", &["qui Pousse"]), ("Sting", &["à l'Ortie", "aux Guêpes"]), ("Burst", &["en Tonnerre"]), ("Marrow", &["à la Moelle"]),
            ("Long", &["de Loin"]), ("Short", &["de Poche"]), ("Heavy", &["de Siège"]), ("Light", &["de Bal"]), ("Quick", &["à la Hâte"]), ("Hungry", &["à Table"]), ("Patient", &["à l'Aise"]), ("Hushed", &["en Sourdine"]), ("Steady", &["d'Aplomb"]), ("Easy", &["Sans Effort"]), ("Mean", &["Sans Pitié"]),
            ("Keen", &["au Fil"]), ("Piercing", &["de Part en Part"]), ("Skipping", &["par Ricochet"]), ("Twinned", &["en Double"]), ("Stammering", &["en Trois Mots"]), ("Staggering", &["à Genoux"]), ("Sweeping", &["à la Ronde"]), ("Dreadful", &["d'Effroi"]), ("Thirsty", &["à Boire"]), ("Forked", &["en Cascade"]),
            ("Branding", &["et sa Marque"]), ("Faithful", &["Sans Faute"]), ("Wandering", &["en Promenade"]), ("Honest", &["de Parole"]), ("Gathering", &["en Crescendo"]), ("Feverish", &["en Fièvre"]), ("Gilded", &["en Dorure"]), ("Borrowed", &["d'Emprunt"]), ("Inherited", &["de Famille"]),
        ],
        Maker::Union => &[
            ("Spark", &["Fuse Box", "Live Wire", "Overhead Line", "Third Rail"]), ("Ember", &["Matchbox", "Pilot Light", "Boiler Room", "Chimney Fire"]), ("Rime", &["Cold Snap", "Unheated Flat"]), ("Vitriol", &["Paint Stripper", "Sour Grapes"]), ("Star", &["Bright Idea", "Streetlight"]), ("Hum", &["Dial Tone", "Noise Complaint"]),
            ("Shove", &["Revolving Door", "Crowd Control"]), ("Sting", &["Flu Season", "Side Effect", "Bad Medicine"]), ("Burst", &["Demolition Order", "Firecracker", "Loudhailer"]), ("Marrow", &["Blood Drive"]),
            ("Long", &["Long Reach", "Cross-Town"]), ("Short", &["Short Notice", "Studio Flat"]), ("Heavy", &["Heavy Lifting", "Freight"]), ("Light", &["Light Duty", "Pocket Change"]), ("Quick", &["Express", "Quick Lunch"]), ("Hungry", &["Double Shift", "Extra Helpings"]), ("Patient", &["Waiting Room", "Take a Number"]),
            ("Hushed", &["Library Rules", "Quiet Carriage"]), ("Steady", &["Steady Job", "Level Crossing"]), ("Easy", &["Easy Terms", "Self-Service"]), ("Mean", &["Final Notice", "Bad Landlord"]), ("Keen", &["Paper Cut", "Sharp Suit"]), ("Piercing", &["Through Traffic", "Thin Walls"]), ("Skipping", &["Detour", "Rubber Cheque"]),
            ("Twinned", &["Double Decker", "Two for One"]), ("Stammering", &["Triplicate", "Bad Line"]), ("Staggering", &["Wet Floor", "Knock-On Effect"]), ("Sweeping", &["Clean Sweep", "Street Cleaner"]), ("Dreadful", &["Audit", "Tax Season"]), ("Thirsty", &["Petty Cash", "Service Charge"]), ("Forked", &["Branch Line", "Crossed Wires"]),
            ("Branding", &["Rubber Stamp", "Carbon Copy"]), ("Faithful", &["Never Late", "Pensioner"]), ("Wandering", &["House Call", "Lost Dog"]), ("Honest", &["Straight Answer", "Plain Dealing"]), ("Gathering", &["Overtime", "Compound Interest"]), ("Feverish", &["Rush Hour", "Summer in the City"]), ("Gilded", &["Gold Watch", "Corner Office"]),
            ("Borrowed", &["Not Returned", "Library Loan"]), ("Inherited", &["Pension Plan", "Hand-Me-Down"]),
        ],
        Maker::Quietline => &[
            ("Spark", &["Static", "Frisson", "Small Shock"]), ("Ember", &["Warm Welcome", "Heated Exchange"]), ("Rime", &["Cool Reception", "Cold Shoulder"]), ("Vitriol", &["Acid Remark", "Caustic Wit"]), ("Star", &["Bright Evening", "Dazzling Company"]), ("Hum", &["Background Music", "Hold Music"]), ("Shove", &["Gentle Push", "Firm Handshake"]),
            ("Sting", &["Barbed Compliment", "Slight Allergy"]), ("Burst", &["Strong Opinion", "Scene in Public"]), ("Marrow", &["Blood Relation"]),
            ("Long", &["Distant Relative", "Long Distance"]), ("Short", &["Brief Visit", "Short Stay"]), ("Heavy", &["Weighty Matter", "Serious Talk"]), ("Light", &["Light Luggage", "Carry-On"]), ("Quick", &["Punctuality", "Flying Visit"]), ("Hungry", &["Second Helping", "Open Bar"]), ("Patient", &["Long Pause", "Waiting List"]),
            ("Hushed", &["Hushed Tones", "Not a Word"]), ("Steady", &["Composure", "Steady Nerves"]), ("Easy", &["Easy Manner", "No Trouble at All"]), ("Mean", &["Candour", "Frank Exchange"]), ("Keen", &["Sharp Tongue", "Cutting Remark"]), ("Piercing", &["Pointed Question", "Incisive Comment"]), ("Skipping", &["Indirect Reply", "Passing Mention"]),
            ("Twinned", &["Plus One", "Double Booking"]), ("Stammering", &["Third Reminder", "Repeat Visit"]), ("Staggering", &["Stunning News", "Do Sit Down"]), ("Sweeping", &["Sweeping Statement", "Round of Thanks"]), ("Dreadful", &["Awkward Silence", "Bad News"]), ("Thirsty", &["Another Glass", "On the House"]), ("Forked", &["Cross-Talk", "Chain Letter"]),
            ("Branding", &["Lasting Impression", "Calling Card"]), ("Faithful", &["Good Reference", "Kept Promise"]), ("Wandering", &["Follow-Up", "Forwarding Address"]), ("Honest", &["Plain Answer", "Straight Talk"]), ("Gathering", &["Slow Build", "Dramatic Pause"]), ("Feverish", &["Hot Gossip", "Heated Debate"]), ("Gilded", &["Good Taste", "Evening Wear"]),
            ("Borrowed", &["On Loan", "Someone Else's"]), ("Inherited", &["Family Matter", "Old Money"]),
        ],
        Maker::Raijin => &[
            ("Spark", &["Kaminari", "Inazuma", "Ikazuchi", "Raimei", "Shiden"]), ("Ember", &["Hibana", "Kagaribi"]), ("Rime", &["Tsurara", "Fubuki", "Konayuki"]), ("Vitriol", &["Rokusho"]), ("Star", &["Ryusei", "Suisei", "Hoshikuzu"]), ("Hum", &["Suzumushi", "Hibiki", "Yamabiko"]), ("Shove", &["Namazu"]), ("Sting", &["Suzumebachi", "Sasori"]), ("Burst", &["Hanabi"]), ("Marrow", &["Akane"]),
            ("Long", &["Long Coil"]), ("Short", &["Compact"]), ("Heavy", &["HD"]), ("Light", &["Lite"]), ("Quick", &["Overclocked"]), ("Hungry", &["Twin Cell"]), ("Patient", &["Slow Burn"]), ("Hushed", &["Silent Mode"]), ("Steady", &["Gyro"]), ("Easy", &["Hot Swap"]), ("Mean", &["Spite Mode"]), ("Keen", &["Mono-Edge"]), ("Piercing", &["Tunnel"]),
            ("Skipping", &["Ricochet"]), ("Twinned", &["Dual Core"]), ("Stammering", &["Burst Mode"]), ("Staggering", &["Kickback"]), ("Sweeping", &["Wide Arc"]), ("Dreadful", &["Nightmare"]), ("Thirsty", &["Power Tap"]), ("Forked", &["Splitter"]), ("Branding", &["Brand Mode"]), ("Faithful", &["Failsafe"]), ("Wandering", &["Tracker"]),
            ("Honest", &["True Aim"]), ("Gathering", &["Capacitor"]), ("Feverish", &["Overheat"]), ("Gilded", &["Gold Edition"]), ("Borrowed", &["Cloned"]), ("Inherited", &["Legacy"]),
        ],
        Maker::Eisenbart => &[
            ("Spark", &["Blitz"]), ("Ember", &["Feuer", "Glut"]), ("Rime", &["Frost", "Raureif"]), ("Vitriol", &["Säure"]), ("Star", &["Stern"]), ("Hum", &["Orgel", "Brumm"]), ("Shove", &["Wucht", "Orkan"]), ("Sting", &["Nessel", "Wespen"]), ("Burst", &["Donner", "Böller"]), ("Marrow", &["Knochen"]),
            ("Long", &["Lange"]), ("Short", &["Kurze"]), ("Heavy", &["Schwere"]), ("Light", &["Leichte"]), ("Quick", &["Flinke"]), ("Hungry", &["Satte"]), ("Patient", &["Geduldige"]), ("Hushed", &["Leise"]), ("Steady", &["Ruhige"]), ("Easy", &["Bequeme"]), ("Mean", &["Böse"]), ("Keen", &["Scharfe"]), ("Piercing", &["Spitze"]),
            ("Skipping", &["Tanzende"]), ("Twinned", &["Doppelte"]), ("Stammering", &["Stotternde"]), ("Staggering", &["Umwerfende"]), ("Sweeping", &["Weite"]), ("Dreadful", &["Schreckliche"]), ("Thirsty", &["Durstige"]), ("Forked", &["Springende"]), ("Branding", &["Unvergessene"]), ("Faithful", &["Verlässliche"]),
            ("Wandering", &["Wandernde"]), ("Honest", &["Ehrliche"]), ("Gathering", &["Grollende"]), ("Feverish", &["Fiebrige"]), ("Gilded", &["Vergoldete"]), ("Borrowed", &["Geborgte"]), ("Inherited", &["Geerbte"]),
        ],
        Maker::Shirakawa => &[
            ("Rime", &["First Snow", "Snow Without Footprints", "Frozen Ford", "Ice on the Well Rope", "White Breath", "Icicle at the Eaves"]), ("Sting", &["Wasp in the Sleeve", "Monkshood", "Nettle Path", "Adder in the Rice"]), ("Ember", &["Maple Fire", "Lantern Overturned", "Charcoal Under Ash", "Autumn Burning"]),
            ("Spark", &["Summer Lightning", "Struck Pine"]), ("Hum", &["Cicadas at Noon", "Late Temple Bell"]), ("Shove", &["Landslide in Rain"]), ("Star", &["Fallen Star in Water"]), ("Burst", &["Thunder, Then Quiet"]), ("Vitriol", &["Bitter Tea"]), ("Marrow", &["Red Maple Root"]),
            ("Long", &["The Far Shore", "Long Shadow at Evening"]), ("Short", &["Short Winter Day", "Low Doorway"]), ("Heavy", &["Snow-Laden Pine", "Ox in Deep Snow"]), ("Light", &["Feather on the Stair", "Paper Boat"]), ("Quick", &["Swallow at the Gate", "Startled Quail"]), ("Hungry", &["Full Rice Jar", "Well-Filled Quiver"]),
            ("Patient", &["Heron, Waiting", "Slow River"]), ("Hushed", &["Snow at Night", "Bare Feet on Cedar"]), ("Steady", &["Stone in the Stream", "Lantern Without Wind"]), ("Easy", &["Open Sleeve", "Downhill Path"]), ("Mean", &["North Wind", "Thorn in the Mat"]), ("Keen", &["Thin Ice", "Split Plum Stone", "Parted Silk"]),
            ("Piercing", &["Wind Through Paper", "Needle and Silk"]), ("Skipping", &["Pebble on the Pond"]), ("Twinned", &["Two Moons, One Pond", "Paired Cranes"]), ("Stammering", &["Woodpecker in Fog", "Three Knocks"]), ("Staggering", &["Fallen Cedar", "Deep Bow"]), ("Sweeping", &["Wide Sleeve", "Barley Before the Scythe"]),
            ("Dreadful", &["Crow on the Lintel", "Nobody at the Loom"]), ("Thirsty", &["Dry Inkstone", "Cup Held Out"]), ("Forked", &["Parting Stream", "Rope of Lanterns"]), ("Branding", &["Seal in Red Ink"]), ("Faithful", &["Evergreen", "Dog at the Crossroads"]), ("Wandering", &["Fox Road", "Firefly Path"]),
            ("Honest", &["Straight Bamboo", "Plumb Line"]), ("Gathering", &["Held Breath", "Clouds Before Rain"]), ("Feverish", &["Kettle on the Boil", "Late Summer Heat"]), ("Gilded", &["Gold Leaf on Water"]), ("Borrowed", &["Borrowed Umbrella", "Guest's Sandals"]), ("Inherited", &["Grandmother's Comb", "Old Handwriting"]),
        ],
        Maker::Wrackham => &[
            ("Rime", &["Iceberg", "Frozen Anchor", "Cold Berth"]), ("Sting", &["Stingray", "Jellyfish", "Weever"]), ("Shove", &["Ninth Wave", "Rogue Wave", "Breaker"]), ("Spark", &["Saint's Fire", "Electric Eel"]), ("Ember", &["Fire Ship", "Beacon"]), ("Hum", &["Foghorn", "Siren"]), ("Burst", &["Powder Room", "Broadside"]),
            ("Vitriol", &["Bilge Water"]), ("Star", &["Pole Star"]), ("Marrow", &["Red Tide"]),
        ],
        Maker::Gutter => &[
            ("Spark", &["Wet Socket", "Frayed Wire", "Bad Wiring", "Fork in the Fuse Box"]), ("Ember", &["Burnt Supper", "Chip Pan", "House Fire", "Hot Dinner"]), ("Rime", &["Broken Icebox", "Cold Feet"]), ("Vitriol", &["Drain Cleaner", "Battery Juice", "Heartburn", "Sour Milk"]), ("Star", &["Shiny Bit", "Found in a Crater"]),
            ("Hum", &["Loose Fan", "Earache"]), ("Shove", &["Bar Fight", "Big Shove"]), ("Sting", &["Rusty Nail", "Bad Oysters"]), ("Burst", &["Pressure Cooker", "Big Sneeze", "Loud Idea"]), ("Marrow", &["Butcher's Bin"]),
            ("Long", &["Extra Pipe", "Too Much Pipe"]), ("Short", &["Half a Pipe", "Ran Out of Pipe"]), ("Heavy", &["Door Stop", "Anvil with Ideas"]), ("Light", &["Mostly Holes", "Tin Nothing"]), ("Quick", &["No Brakes", "In a Hurry"]), ("Hungry", &["Big Bucket", "Seconds, Please"]), ("Patient", &["Wait for It", "Give It a Minute"]),
            ("Hushed", &["Sock on the End", "Shh"]), ("Steady", &["Two Bricks", "Bolted Down"]), ("Easy", &["Just Pour It In", "Nearly Foolproof"]), ("Mean", &["Bites Back", "Bad Dog", "Out of Spite"]), ("Keen", &["Tin Lid", "Sharp Bit"]), ("Piercing", &["Out the Other Side", "Through You Too"]), ("Skipping", &["Round the Corner", "Boing"]),
            ("Twinned", &["Two of Everything", "Both at Once"]), ("Stammering", &["Hiccups", "B-B-Bang"]), ("Staggering", &["Mind the Floor", "Sit Down"]), ("Sweeping", &["Mind Your Heads", "Everybody Duck"]), ("Dreadful", &["Don't Look at It", "Ugly on Purpose"]), ("Thirsty", &["One for Me", "Leaky Bucket"]), ("Forked", &["Everybody Hold Hands"]),
            ("Branding", &["Signed by Me", "Remember Me"]), ("Faithful", &["Never Blown Up Yet", "Good Dog"]), ("Wandering", &["Knows the Way", "Sniffer"]), ("Honest", &["Straight Pipe"]), ("Gathering", &["Wind It Up", "Hold On to It"]), ("Feverish", &["Running Hot", "Too Hot to Hold"]), ("Gilded", &["Posh Pipe", "Painted It Myself"]),
            ("Borrowed", &["Was Somebody's", "Found It"]), ("Inherited", &["Dad's", "Grandad's Mistake"]),
        ],
        Maker::Tarnish => &[
            ("Spark", &["Faulty Wiring", "Static Charge"]), ("Ember", &["Fire Sale", "Old Flame", "Smoke Damage"]), ("Rime", &["Cold Stock", "Frozen Assets"]), ("Vitriol", &["Sour Deal", "Acid Test"]), ("Star", &["Fell Off a Star"]), ("Hum", &["Slight Hum", "Talking Point"]), ("Shove", &["Hard Sell", "Pushy Salesman"]), ("Sting", &["Bitter Pill", "Small Print"]),
            ("Burst", &["Boom Market"]), ("Marrow", &["Blood Money"]), ("Long", &["Long Lease", "Extended Terms"]), ("Short", &["Cut Price", "Short Change"]), ("Heavy", &["Heavy Discount", "Dead Weight"]), ("Light", &["Light Fingers", "Weighs Nothing"]), ("Quick", &["Quick Sale", "Fast Money"]), ("Hungry", &["Bulk Order", "Buy Two"]),
            ("Patient", &["Slow Payer", "Held in Reserve"]), ("Hushed", &["Hush Money", "Not a Word"]), ("Steady", &["Steady Income", "Firm Price"]), ("Easy", &["Easy Money", "Easy Terms"]), ("Mean", &["Daylight Robbery", "Hard Bargain"]), ("Keen", &["Keen Price", "Cut to the Bone"]), ("Piercing", &["Hole in the Pocket"]),
            ("Skipping", &["Bounced Cheque"]), ("Twinned", &["Two for One"]), ("Stammering", &["Three Easy Payments"]), ("Staggering", &["Staggering Savings"]), ("Sweeping", &["Everything Must Go"]), ("Dreadful", &["Repossessed", "No Reserve"]), ("Thirsty", &["Commission", "My Ten Percent"]), ("Forked", &["Pass It On"]), ("Branding", &["Trade Mark", "Price Tag"]),
            ("Faithful", &["Lifetime Guarantee", "Loyal Customer"]), ("Wandering", &["Finder's Fee"]), ("Honest", &["As Advertised", "Honest Wear"]), ("Gathering", &["Compound Interest"]), ("Feverish", &["Hot Goods", "Hot Property"]), ("Gilded", &["Gold Plate", "Respray"]), ("Borrowed", &["Pawn Ticket", "Previous Owner"]), ("Inherited", &["House Clearance", "Estate Sale"]),
        ],
        Maker::Visitor => &[
            ("Spark", &["Prickling"]), ("Ember", &["Warm"]), ("Rime", &["Cold", "Frosted", "Shivering"]), ("Vitriol", &["Weeping", "Sour", "Dripping"]), ("Star", &["Bright", "Blinking", "Shining", "Winking"]), ("Hum", &["Humming", "Singing", "Murmuring"]), ("Shove", &["Leaning", "Pushing", "Heavy"]), ("Sting", &["Stinging"]), ("Burst", &["Popping"]), ("Marrow", &["Beating"]),
            ("Long", &["Long"]), ("Short", &["Stubby"]), ("Heavy", &["Heavy"]), ("Light", &["Floating"]), ("Quick", &["Impatient"]), ("Hungry", &["Greedy"]), ("Patient", &["Waiting"]), ("Hushed", &["Quiet"]), ("Steady", &["Unmoving"]), ("Easy", &["Obliging"]), ("Mean", &["Spiteful"]), ("Keen", &["Sharp"]), ("Piercing", &["Needling"]), ("Skipping", &["Bouncing"]),
            ("Twinned", &["Two-Headed"]), ("Stammering", &["Hiccuping"]), ("Staggering", &["Dizzying"]), ("Sweeping", &["Turning"]), ("Dreadful", &["Wrong"]), ("Thirsty", &["Thirsty"]), ("Forked", &["Branching"]), ("Branding", &["Remembering"]), ("Faithful", &["Friendly"]), ("Wandering", &["Sniffing"]), ("Honest", &["Staring"]), ("Gathering", &["Swelling"]),
            ("Feverish", &["Feverish"]), ("Gilded", &["Glittering"]), ("Borrowed", &["Lost"]), ("Inherited", &["Old"]),
        ],
        Maker::Husbandry => &[
            ("Spark", &["+SPUR"]), ("Ember", &["+SEAR"]), ("Rime", &["+CHILL"]), ("Vitriol", &["+DIP"]), ("Star", &["+BRIGHT"]), ("Hum", &["+LULL"]), ("Shove", &["+PRESS"]), ("Sting", &["+DOSE"]), ("Burst", &["+CLEAR"]), ("Marrow", &["+MARROW"]),
            ("Long", &["+REACH"]), ("Short", &["+NEAR"]), ("Heavy", &["+MASS"]), ("Light", &["+EASE"]), ("Quick", &["+HASTE"]), ("Hungry", &["+STORE"]), ("Patient", &["+DELAY"]), ("Hushed", &["+HUSH"]), ("Steady", &["+FIRM"]), ("Easy", &["+SWAP"]), ("Mean", &["+MORE"]), ("Keen", &["+EDGE"]), ("Piercing", &["+THROUGH"]), ("Skipping", &["+RETURN"]),
            ("Twinned", &["x2"]), ("Stammering", &["x3"]), ("Staggering", &["+FLOOR"]), ("Sweeping", &["+ALL"]), ("Dreadful", &["+AWE"]), ("Thirsty", &["+YIELD"]), ("Forked", &["+NEXT"]), ("Branding", &["+BRAND"]), ("Faithful", &["+SURE"]), ("Wandering", &["+SEEK"]), ("Honest", &["+TRUE"]), ("Gathering", &["+BUILD"]), ("Feverish", &["+WARM"]),
            ("Gilded", &["+SHOW"]), ("Borrowed", &["(LOST)"]), ("Inherited", &["(OLD LINE)"]),
        ],
        Maker::Elder => &[
            ("Hum", &["Hums", "Sings", "Murmurs"]), ("Rime", &["Froze", "Shivers", "Never Thawed"]), ("Shove", &["Leans", "Presses", "Pushes Back"]), ("Spark", &["Crackles"]), ("Ember", &["Glows"]), ("Star", &["Shines"]), ("Vitriol", &["Seeps"]), ("Sting", &["Bites"]), ("Burst", &["Thunders"]), ("Marrow", &["Bleeds"]),
        ],
        _ => return None,
    };
    v.iter().find(|h| h.0 == k).map(|h| h.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quirk::QUIRKS;
    use crate::story::STORIES;
    use std::collections::{HashMap, HashSet};

    /// So many of them, by every maker, of every kind and grade.
    fn many(n: usize) -> Vec<Piece> {
        let mut d = Dice::new(77);
        (0..n)
            .map(|i| {
                let m = Maker::ALL[i % Maker::ALL.len()];
                let v = m.makes();
                let c = v[d.weighted(&v.iter().map(|q| q.1).collect::<Vec<_>>())].0;
                let g = d.weighted(&[1.0, 3.0, 2.4, 1.4, 0.6]) as u8;
                Piece { worn: (i % 100) as u8, ..Piece::forge(m, c, g, &mut d) }
            })
            .collect()
    }

    /// Every pattern can be filled in, and every word there is can be asked for.
    #[test]
    fn nothing_is_left_open() {
        let known = ["n", "nn", "nnn", "roman", "L", "of", "oohl", "noun", "eff", "hint", "burn"];
        let open = |t: &str| t.split('{').skip(1).map(|s| s.split('}').next().unwrap_or("").to_string()).collect::<Vec<_>>();
        for m in Maker::ALL {
            let mut next: Vec<String> = rules(*m).iter().flat_map(|r| open(r.3)).collect();
            let mut seen = HashSet::new();
            while let Some(s) = next.pop() {
                if known.contains(&s.as_str()) || !seen.insert(s.clone()) {
                    continue;
                }
                let v = words(*m, &s);
                assert!(v != ["Thing"], "{m:?} has no words for {{{s}}}");
                next.extend(v.iter().flat_map(|w| open(w)));
            }
            // whatever is peculiar about one of theirs, there is a way to say it, and one for those that are not
            for k in QUIRKS.iter().map(|q| q.id).chain(Load::ALL.iter().skip(1).map(|l| key(*l))) {
                if eff(k) == [k] {
                    // nobody has thought of a word for it yet
                    continue;
                }
                let says = rules(*m).iter().any(|r| r.3.contains("{eff}") || r.3.contains("{burn}") && is_load(k) && hints(*m, k).is_some() || r.3.contains("{hint}") && hints(*m, k).is_some());
                assert!(says, "{m:?} cannot say {k}");
            }
            assert!(rules(*m).iter().any(|r| !["{eff}", "{hint}", "{burn}", "{low}", "{high}"].iter().any(|s| r.3.contains(s))));
        }
    }

    /// Hardly two alike, none too long for a card, nothing in them that the letters on it have no picture of.
    #[test]
    fn a_hundred_thousand_names() {
        let v = many(100_000);
        let mut all: HashMap<String, usize> = HashMap::new();
        let mut by: HashMap<Maker, HashSet<String>> = HashMap::new();
        let mut long = 0;
        // (what every one of the faces in `godot/assets/fonts` has: letters with their accents, and a few signs)
        let has = |c: char| (' '..='~').contains(&c) && !"{}<>[]^`|~\\_=@#$%&*".contains(c) || ('¡'..='ÿ').contains(&c) || "Œœ–—‘’“”„‚•".contains(c);
        for p in &v {
            let n = name(p);
            assert!(!n.trim().is_empty() && n.trim() == n && !n.contains("  "), "{p:?}: {n:?}");
            assert!(n.chars().count() <= 44, "too long: {n}");
            assert!(n.chars().all(has), "cannot be written: {n}");
            assert!(n.chars().next().is_some_and(|c| c.is_uppercase() || c.is_ascii_digit()), "{n}");
            long += (n.chars().count() > 32) as usize;
            by.entry(p.maker).or_default().insert(n.clone());
            *all.entry(n).or_default() += 1;
        }
        let most = all.iter().max_by_key(|x| x.1).expect("some");
        eprintln!("{} names for {} weapons; {} longer than 32; the commonest is {most:?}", all.len(), v.len(), long);
        for m in Maker::ALL {
            let n = &by[m];
            let mut some: Vec<&String> = n.iter().collect();
            some.sort();
            eprintln!("  {m:?}: {} of {}: {:?}", n.len(), v.len() / Maker::ALL.len(), some.iter().step_by(some.len() / 9 + 1).collect::<Vec<_>>());
            assert!(n.len() > 1200, "{m:?} has only {} names", n.len());
        }
        assert!(all.len() > 60_000, "only {} names", all.len());
        assert!(long < v.len() / 50, "{long} are longer than they ought to be");
        assert!(*most.1 < 130, "{most:?}");
    }

    /// Nobody has to be ashamed of what is written on theirs.
    #[test]
    fn no_name_offends() {
        const WORDS: &[&str] = &[
            "88", "18", "14", "28", "69", "666", "1488", "reich", "heil", "fuhrer", "führer", "ss", "kreuz", "ehre", "treue", "volk", "blut", "slut", "whore", "bitch", "cock", "dick", "prick", "tits", "cum", "rape", "arse", "ass", "fuck", "shit", "damn", "gypsy", "savage", "sauvage", "cripple", "retard",
            "fat", "spastic", "lunatic", "slave", "negro", "nigger", "chink", "jap", "kraut", "god", "allah", "jesus", "christ",
        ];
        for p in many(60_000) {
            let n = name(&p).to_lowercase();
            for w in n.split(|c: char| !c.is_alphanumeric()) {
                assert!(!WORDS.contains(&w), "{}", name(&p));
            }
        }
    }

    /// The same thing has the same name for ever: worn through, blooded, in somebody else's hands.
    #[test]
    fn it_keeps_its_name() {
        for p in many(3000) {
            let n = name(&p);
            for (worn, tally) in [(0, 0), (40, 1), (100, 12)] {
                assert_eq!(name(&Piece { worn, tally, ..p }), n);
            }
        }
        let mut d = Dice::new(1);
        for (k, s) in STORIES.iter().enumerate() {
            assert_eq!(name(&Piece::storied(k, &mut d)), s.name);
        }
        for c in Class::ALL {
            assert_eq!(name(&Piece::plain(*c)), c.name());
            assert_eq!(called(&Piece { worn: 30, ..Piece::plain(*c) }.weapon()), format!("{} {}", if "aeiou".contains(&c.name()[..1]) { "an" } else { "a" }, c.name()));
        }
    }

    /// What it does is in the name more often than not, where it does anything.
    #[test]
    fn it_says_what_it_does() {
        let (mut told, mut of) = (0, 0);
        for p in many(20_000).into_iter().filter(|p| p.load != Load::Plain && p.maker == Maker::Hob) {
            of += 1;
            told += eff(key(p.load)).iter().any(|w| name(&p).contains(w)) as usize;
        }
        assert!(of > 100 && told * 2 > of && told < of, "{told} of {of}");
    }

    /// Articles go where people put them.
    #[test]
    fn it_goes_into_a_sentence() {
        for (n, an) in [("M-41 ‘Harvester’", true), ("QL-3 Courtesy", false), ("RJ-40 Shiden", true), ("No. 4 Bellows Gun", false), ("8-Bore", true), ("11 OF 300: CULL", true), ("80 OF 300: CULL", true), ("Honest Deer Gun", true), ("Union Arms", false), ("One-Eyed Tom", false), ("Unhurried Fowler", true), ("Oar, Borrowed", true), ("HOLD-7", false), ("LOT 220 CALM", false), ("HD", true), ("Unimpressed Shelf", true), ("Épée de Cour No. 3", true), ("Useful Thing", false)] {
            assert_eq!(vowel(n), an, "{n}");
        }
        let mut seen = [0; 3];
        for p in many(20_000) {
            let w = p.weapon();
            let (n, c, t) = (name(&p), called(&w), the(&w));
            assert!(!c.starts_with("The ") && !c.starts_with("a The") && !c.starts_with("a a ") && !c.contains("the the"), "{c}");
            if has_own(&p) {
                assert_eq!(c, t);
                seen[c.starts_with("the ") as usize] += 1;
            } else {
                assert!(c.starts_with("a ") || c.starts_with("an "), "{c}");
                assert!(t.starts_with("the "), "{t}");
                assert_eq!(c.split_once(' ').expect("two words").1.to_lowercase(), n.to_lowercase());
                seen[2] += 1;
            }
        }
        assert!(seen.iter().all(|n| *n > 1000), "{seen:?}");
    }
}
