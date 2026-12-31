//! What a people looks like besides what it wears: how they do their hair and their beards, and what of that goes with somebody's years, their work and what they are like.
//!
//! Nobody is asked about it. It comes out of the number they were born with, so it is theirs for good; whoever has been to a barber, or has been told by whoever plays, has it written down
//! (`HairStyle::style`), and then nothing here has anything to say about it. What does change is what changes on anybody: a child's hair is a child's, a man may lose his, and that is in his
//! genes, and old women put theirs up.

use super::cut::Custom;
use super::locks::{named, STYLES};
use crate::body::hair::{Back, Beard, HairStyle};
use crate::color::Rgb;
use crate::genome::Pheno;
use crate::rng::{hash01, splitmix};

/// As much of somebody as it depends on. `is`: whether that is a word for them (`folk::persona`).
pub struct Who<'a> {
    pub people: Custom,
    pub male: bool,
    pub age: f32,
    pub is: &'a dyn Fn(&str) -> bool,
}

type Ways = &'static [(&'static str, f32)];
/// What the grown women of a people wear, and how many of them; and the men.
fn ways(c: Custom, male: bool) -> Ways {
    if male {
        return match c {
            Custom::Hearth => &[("messy", 3.0), ("shaggy", 2.0), ("crew", 1.6), ("side_part", 2.0), ("swept", 2.0), ("curly_top", 1.0), ("long_tied", 0.7), ("buzz", 0.4)],
            Custom::Crown => &[("side_part", 4.0), ("slick_back", 3.0), ("swept", 2.0), ("crew", 1.0), ("curly_top", 0.8)],
            Custom::Kuro => &[("undercut", 3.0), ("crop_fade", 2.0), ("messy", 1.5), ("swept", 1.5), ("wired_dreads", 0.7), ("mohawk", 0.7), ("slick_back", 1.0), ("topknot", 0.7), ("half_shave", 0.7)],
            Custom::Grau => &[("crew", 3.0), ("buzz", 2.0), ("slick_back", 2.0), ("crop_fade", 1.6), ("side_part", 1.0), ("long_tied", 0.7)],
            Custom::Yuki => &[("topknot", 2.4), ("long_tied", 1.6), ("swept", 1.6), ("warrior_braid", 1.0), ("messy", 1.0), ("crew", 1.0), ("shaggy", 0.8)],
            Custom::Deep => &[("crew", 2.0), ("buzz", 1.5), ("shaggy", 1.2), ("miner_knot", 1.0), ("curly_top", 1.0), ("long_tied", 0.8), ("warrior_braid", 0.6)],
            Custom::Salt => &[("shaggy", 2.0), ("buzz", 1.4), ("wired_dreads", 1.4), ("mohawk", 1.0), ("undercut", 1.0), ("warrior_braid", 1.0), ("long_loose", 1.0), ("bald", 0.4)],
            Custom::Ossu => &[("buzz", 2.0), ("curly_top", 2.0), ("crop_fade", 1.6), ("crew", 1.0), ("bald", 0.7), ("long_loose", 0.6), ("desert_coils", 0.4)],
            Custom::Elder => &[("long_loose", 1.6), ("elder_fall", 1.2), ("vine_topknot", 1.0), ("slick_back", 1.0)],
            Custom::Wild => &[("leaf_locs", 1.6), ("vine_topknot", 1.4), ("shaggy", 1.4), ("long_loose", 1.0), ("fur_mane", 0.8), ("messy", 1.0)],
            Custom::Stock => &[("buzz", 1.0)],
            _ => &[("undercut", 2.0), ("messy", 2.0), ("crew", 2.0), ("swept", 2.0), ("crop_fade", 1.8), ("side_part", 1.6), ("curly_top", 1.0), ("buzz", 0.7), ("wolf_cut", 0.5)],
        };
    }
    match c {
        Custom::Hearth => &[("braid", 2.6), ("ponytail", 3.0), ("twin_braids", 1.8), ("crown_braid", 1.8), ("bun", 1.8), ("long_waves", 2.0), ("messy_bun", 1.2), ("shoulder", 1.2), ("layered", 1.0), ("side_ponytail", 1.2), ("space_buns", 0.7)],
        Custom::Crown => &[("updo", 3.0), ("victory_rolls", 2.0), ("finger_waves", 2.0), ("court_curls", 2.2), ("laurel_updo", 1.5), ("sleek_bob", 1.4), ("bun", 1.4), ("side_ponytail", 0.6)],
        Custom::Kuro => &[("neon_bob", 2.4), ("sleek_bob", 1.8), ("idol_tails", 1.5), ("half_shave", 1.5), ("hime", 1.5), ("wolf_cut", 1.5), ("space_buns", 1.2), ("high_ponytail", 1.0), ("long_straight", 1.0), ("twin_tails", 0.6)],
        Custom::Grau => &[("bun", 2.4), ("crown_braid", 2.0), ("braid", 2.0), ("updo", 1.4), ("twin_braids", 1.0), ("sleek_bob", 1.0), ("shoulder", 1.0), ("miner_knot", 0.8), ("ponytail", 1.0)],
        Custom::Yuki => &[("hime", 2.8), ("bun_sticks", 2.4), ("long_straight", 1.8), ("frost_braids", 1.7), ("braid", 1.0), ("bun", 1.0), ("high_ponytail", 1.0), ("fur_mane", 0.7)],
        Custom::Deep => &[("miner_knot", 2.4), ("plaits_ringed", 2.4), ("braid", 1.5), ("messy_bun", 1.5), ("temple_loops", 1.2), ("ponytail", 1.2), ("bob", 0.9), ("shoulder", 0.7)],
        Custom::Salt => &[("shaggy", 2.0), ("wolf_cut", 1.8), ("wired_dreads", 1.5), ("half_shave", 1.5), ("messy_bun", 1.4), ("ponytail", 1.2), ("braid", 1.0), ("leaf_locs", 0.5)],
        Custom::Ossu => &[("desert_coils", 2.8), ("sleek_bob", 2.0), ("long_straight", 1.6), ("bob", 1.4), ("court_curls", 1.0), ("braid", 1.0), ("hime", 0.7), ("leaf_locs", 0.5)],
        Custom::Elder => &[("elder_fall", 3.0), ("temple_loops", 2.0), ("laurel_updo", 1.5)],
        Custom::Wild => &[("leaf_locs", 2.0), ("fur_mane", 1.2), ("vine_topknot", 1.4), ("long_waves", 1.6), ("braid", 1.2), ("twin_braids", 1.0)],
        Custom::Stock => &[("buzz", 1.0)],
        _ => &[("high_ponytail", 2.6), ("layered", 2.4), ("ponytail", 1.8), ("shoulder", 1.8), ("bob", 1.8), ("long_straight", 1.8), ("messy_bun", 1.6), ("pixie", 1.0), ("short_waves", 1.0), ("wolf_cut", 1.0), ("space_buns", 0.6), ("twin_tails", 0.4)],
    }
}
const GIRLS: Ways = &[("bob", 3.0), ("twin_tails", 2.0), ("twin_braids", 2.0), ("ponytail", 1.8), ("short_waves", 1.0), ("long_straight", 1.0), ("pixie", 1.0), ("space_buns", 1.0), ("side_ponytail", 0.8)];
const BOYS: Ways = &[("messy", 3.0), ("crew", 2.0), ("swept", 2.0), ("curly_top", 1.0), ("side_part", 1.0), ("shaggy", 1.2)];
const TINY: Ways = &[("crew", 2.0), ("swept", 1.0), ("buzz", 1.0)];
/// What old women do with it.
const PUT_UP: Ways = &[("bun", 3.0), ("short_waves", 2.0), ("updo", 1.4), ("crown_braid", 1.0), ("pixie", 1.0), ("braid", 0.8)];

/// What somebody of that sort leans to, wherever they are from.
const LEAN: [(&str, &[&str]); 8] = [
    ("sporty", &["high_ponytail", "ponytail", "crew", "crop_fade"]), ("goth", &["hime", "sleek_bob", "long_straight", "half_shave", "long_loose"]), ("preppy", &["bob", "layered", "side_part", "high_ponytail"]), ("tomboyish", &["pixie", "wolf_cut", "messy_bun", "ponytail"]),
    ("messy", &["messy_bun", "shaggy", "messy", "wolf_cut"]), ("vain", &["court_curls", "victory_rolls", "long_waves", "slick_back", "finger_waves"]), ("dreamy", &["long_waves", "leaf_locs", "fur_mane", "side_ponytail"]), ("tidy", &["bun", "updo", "side_part", "slick_back"]),
];

/// What a barber would have called it, before there were this many: whoever was given one of these at birth is given something like it.
fn like(b: Back, s: &super::locks::Style) -> bool {
    match b {
        Back::Ponytail | Back::HighTail => s.tail.is_some(), Back::Long => s.curtain > 4.5, Back::Bob => s.bob > 0.0, Back::Braid => s.braid.is_some() || s.crown, Back::Bun | Back::Topknot => s.bun.is_some(), Back::Twin => matches!(s.tail, Some(super::locks::Tail::Twin)) || matches!(s.braid, Some(super::locks::Plait::Twin)),
        Back::Curly => s.curls > 0 || s.wave > 0.4 || s.ringlets, Back::Pixie | Back::Short => s.curtain == 0.0 && s.tail.is_none() && s.braid.is_none() && s.bun.is_none(), Back::Mohawk | Back::Shaved => s.shaved, Back::Bald => false,
    }
}

/// And the other way about: what one of these comes nearest to, of what a barber has a word for.
pub fn kind(style: u8) -> Back {
    let s = &STYLES[(style.max(1) as usize - 1).min(STYLES.len() - 1)];
    [Back::Twin, Back::Shaved, Back::Braid, Back::Bun, Back::HighTail, Back::Curly, Back::Long, Back::Bob].into_iter().find(|b| like(*b, s)).unwrap_or(Back::Short)
}

/// Which of all the ways of wearing it is theirs, as it is written down.
pub fn style(h: &HairStyle, p: &Pheno, w: &Who) -> u8 {
    if h.style > 0 { return h.style; }
    let roll = |k: i64| hash01(h.seed, &[0x4A12, k]);
    // a man loses his, if that is in his genes: first over the temples, and then altogether
    if w.male && w.age > 24.0 && w.people != Custom::Stock {
        let gone = p.bald * ((w.age - 22.0) / 34.0).clamp(0.0, 1.35);
        if gone > 0.86 { return named("bald") as u8 + 1; }
        if gone > 0.42 { return named("receding") as u8 + 1; }
    }
    let list = if w.age < 2.5 { TINY } else if w.age < 13.0 { if w.male { BOYS } else { GIRLS } } else if !w.male && w.age > 63.0 && roll(1) < 0.75 { PUT_UP } else { ways(w.people, w.male) };
    let weight = |(n, q): &(&str, f32)| {
        let s = &STYLES[named(n)];
        q * if like(h.back, s) { 2.2 } else { 1.0 } * LEAN.iter().filter(|(t, v)| v.contains(n) && (w.is)(t)).fold(1.0, |a, _| a * 3.0)
    };
    let all: f32 = list.iter().map(weight).sum();
    let mut at = roll(2) * all;
    let n = list.iter().find(|q| { at -= weight(q); at <= 0.0 }).unwrap_or(&list[0]).0;
    named(n) as u8 + 1
}

/// And his beard: what it has been called from the beginning, as his people wear it.
pub fn beard(h: &HairStyle, w: &Who) -> Beard {
    // (what is written down of a boy is the one he is going to have)
    if w.male && w.age < 18.0 { return Beard::None; }
    if !w.male || h.style > 0 { return h.beard; }
    let roll = hash01(h.seed, &[0xBEA6D]);
    match (h.beard, w.people) {
        (_, Custom::Stock) => Beard::None,
        // (the snow and the mountain are cold)
        (Beard::None, Custom::Deep) if roll < 0.45 => Beard::Full, (Beard::None, Custom::Yuki) if roll < 0.22 => Beard::Short, (Beard::None, Custom::Grau | Custom::Salt) if roll < 0.2 => Beard::Stubble,
        (Beard::Full | Beard::Long, Custom::Deep) => if roll < 0.55 { Beard::Braided } else if roll < 0.75 { Beard::Forked } else { h.beard },
        (Beard::Full | Beard::Long, Custom::Yuki) => if roll < 0.35 { Beard::Braided } else if roll < 0.6 { Beard::Forked } else { h.beard },
        (Beard::Full | Beard::Goatee, Custom::Crown) => if roll < 0.55 { Beard::Moustache } else { Beard::Short },
        (Beard::Full | Beard::Moustache, Custom::Grau) => if roll < 0.5 { Beard::Chops } else { h.beard },
        (Beard::Full | Beard::Long, Custom::Metro | Custom::Kuro) => if roll < 0.7 { Beard::Short } else { Beard::Goatee },
        (Beard::Long, Custom::Ossu) => Beard::Forked,
        (b, _) => b,
    }
}

/// Out of a bottle: in the black city one in four, in the glass one here and there.
pub fn dye(h: &HairStyle, w: &Who) -> Option<Rgb> {
    if h.dye.is_some() || h.style > 0 || w.age < 15.0 { return h.dye; }
    let roll = hash01(h.seed, &[0xD7E]);
    let goth = (w.is)("goth");
    let p = match w.people { Custom::Kuro => 0.26, Custom::Metro => 0.07, _ => 0.0 } * if w.age > 45.0 { 0.2 } else { 1.0 } * if w.male { 0.6 } else { 1.0 } + if goth { 0.4 } else { 0.0 };
    if roll >= p { return None; }
    const LOUD: [u32; 8] = [0xE0407C, 0x3AC6D0, 0x8A5CE0, 0x5FD08A, 0xF07A3A, 0x4A6CE0, 0xE8E4F0, 0xD0304A];
    Some(Rgb::hex(if goth { [0x1C1822, 0x2A1430, 0x4A1024][splitmix(h.seed) as usize % 3] } else { LOUD[splitmix(h.seed ^ 5) as usize % 8] }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::{Genome, Population, HUMAN};
    use crate::rng::Rng;
    use std::collections::BTreeSet;

    fn someone(i: u64, male: bool) -> (HairStyle, Pheno) {
        let mut r = Rng::new(i * 7 + 1);
        (HairStyle::random(male, 25.0, &mut r), Pheno::of(&Genome::founder(&HUMAN, &Population::default(), male, &mut r)))
    }
    /// Every style there is is worn by somebody, no people wears only one, and whoever has been told what to wear wears that.
    #[test]
    fn every_people_has_its_own() {
        let mut all = BTreeSet::new();
        for c in Custom::ALL { for male in [true, false] {
            for (n, _) in ways(c, male) { assert!(STYLES.iter().any(|s| s.name == *n), "{n}: there is no such style"); }
            let mut seen = BTreeSet::new();
            for i in 0..240 { let (h, p) = someone(i, male); seen.insert(style(&h, &p, &Who { people: c, male, age: 25.0, is: &|_| false })); }
            assert!(seen.len() >= 3 || c == Custom::Stock, "{c:?} {male}: {seen:?}");
            all.extend(seen);
        } }
        for v in [GIRLS, BOYS, TINY, PUT_UP] { for (n, _) in v { assert!(STYLES.iter().any(|s| s.name == *n), "{n}"); all.insert(named(n) as u8 + 1); } }
        all.insert(named("receding") as u8 + 1);
        for (_, v) in LEAN { for n in v { assert!(STYLES.iter().any(|s| s.name == *n), "{n}"); } }
        let none: Vec<&str> = STYLES.iter().enumerate().filter(|(i, _)| !all.contains(&(*i as u8 + 1))).map(|(_, s)| s.name).collect();
        assert!(none.is_empty(), "nobody wears {none:?}");
        let (mut h, p) = someone(3, false);
        h.style = 9;
        assert_eq!(style(&h, &p, &Who { people: Custom::Kuro, male: false, age: 30.0, is: &|_| true }), 9);
    }
    /// A daughter has her hair as her mother has it, more often than not, and a son as his father; and never quite. A boy has no beard, whatever is written down for him.
    #[test]
    fn it_runs_in_the_family() {
        let mut r = Rng::new(12);
        let (mut cut, mut chance, mut long, mut beards, mut boys) = ([0; 2], [0; 2], 0.0f32, 0, 0);
        for i in 0..600u64 {
            let (mother, father) = (someone(i, false).0, someone(i + 900, true).0);
            let (stranger, male) = (someone(i + 5000, i % 2 == 0).0, i % 2 == 0);
            let k = HairStyle::after(&mother, &father, male, &mut r);
            let one = if male { &father } else { &mother };
            cut[male as usize] += (k.back == one.back) as i32;
            chance[male as usize] += (stranger.back == one.back) as i32;
            long += (k.len - (mother.len + father.len) * 0.5).abs() / 600.0;
            assert!(male || k.beard == Beard::None);
            assert!((0.0..=1.0).contains(&k.len) && (0.0..=1.0).contains(&k.volume));
            if male && father.beard != Beard::None { boys += 1; beards += (k.beard == father.beard) as i32; }
            let who = |age: f32| Who { people: Custom::Hearth, male, age, is: &|_| false };
            assert_eq!(beard(&k, &who(9.0)), Beard::None);
        }
        assert!(cut.iter().zip(chance).all(|(c, n)| *c > 230 && *c < 300 && *c > n + 60), "like their own: {cut:?} of 300 each, like anybody: {chance:?}");
        assert!(long < 0.24 && beards * 10 > boys * 7, "{long} from the middle of their parents; {beards} beards of {boys}");
        // whatever somebody has been told to wear is something a barber has a word for
        for (i, s) in STYLES.iter().enumerate() { let b = kind(i as u8 + 1); assert!(b == Back::Short || like(b, s), "{}: {b:?}", s.name); }
    }
    /// It is theirs for good: the same from one day to the next. And who loses his hair is in his genes, not in the dice.
    #[test]
    fn a_man_may_lose_it() {
        let named_ = |s: u8| STYLES[s as usize - 1].name;
        for i in 0..200 {
            let (h, mut p) = someone(i, true);
            let at = |p: &Pheno, age: f32| named_(style(&h, p, &Who { people: Custom::Hearth, male: true, age, is: &|_| false }));
            assert_eq!(at(&p, 30.0), at(&p, 30.0));
            p.bald = 0.0;
            assert!(at(&p, 80.0) != "bald" && at(&p, 80.0) != "receding");
            p.bald = 1.0;
            assert_eq!((at(&p, 40.0), at(&p, 70.0)), ("receding", "bald"));
        }
    }
}
