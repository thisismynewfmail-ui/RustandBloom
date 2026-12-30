//! What each thing that can be done at a station is like to do to somebody, and to whom that matters: how whoever works there comes to do the one and not the other.
//!
//! The works says what is possible, and how much there is to be said for it in kilos and coins (`bloom_mill::works::Offer`). The rest is a matter of who has the lever
//! in their hand: how much they like it, how far behind they are, what they did last, and whether it is somebody whom they have heard once too often.

use bloom_mill::station::Temper;
use serde::{Deserialize, Serialize};

/// How somebody goes about it who works there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Bent {
    /// never looks twice
    #[default]
    Exact,
    /// likes them, and that is the horror of it
    Fond,
    /// wants to go home, and has none
    Sour,
    /// cannot bear it
    Soft,
    /// is new to it, and quick
    Keen,
}
impl Bent {
    pub const ALL: [Bent; 5] = [Bent::Exact, Bent::Fond, Bent::Sour, Bent::Soft, Bent::Keen];
    pub fn temper(self) -> Temper {
        match self { Bent::Exact => Temper::Exact, Bent::Fond => Temper::Fond, Bent::Sour => Temper::Sour, Bent::Soft => Temper::Soft, Bent::Keen => Temper::Keen }
    }
}

/// What it is like: how much it hurts more than it need, how long it takes, how much there is to be seen of it, and how much care it wants. Tenths, -10 .. 10.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taste {
    pub make: &'static str,
    pub option: &'static str,
    pub cruel: i8,
    pub slow: i8,
    pub show: i8,
    pub care: i8,
}
macro_rules! tastes {
    ($($make:literal { $($o:literal $c:literal $s:literal $w:literal $k:literal;)+ })+) => {
        &[$($(Taste { make: $make, option: $o, cruel: $c, slow: $s, show: $w, care: $k },)+)+]
    };
}
pub static TASTES: &[Taste] = tastes! {
    "weigh" { "sell" 1 0 2 3; "trade" 3 3 6 3; "leave" 2 -3 0 -3; "keep" -4 0 0 3; "back" -9 1 0 3; }
    "tally" { "find" 0 5 3 9; "close" 1 4 0 8; "quota" 3 0 0 2; "appeal" 5 7 6 6; "hooter" 0 0 5 0; "stop" -3 0 3 0; }
    "receive" { "lay" 0 3 2 3; "walk" 1 4 4 2; "floor" 7 2 5 -5; "back" -9 2 0 3; }
    "hang" { "upright" 1 4 3 5; "narrow" 5 1 1 -2; "basket" 1 0 0 0; "down" -6 2 0 4; }
    "strip" { "list" 4 6 5 7; "sack" 2 -6 1 -6; "search" 8 6 5 2; "keep" 3 4 5 3; "return" -7 3 0 5; }
    "sorter" { "full" 4 6 4 7; "glance" 0 -7 0 -7; "wanted" 2 4 2 5; "plead" 6 5 9 0; }
    "gills" { "rinse" 0 -2 0 0; "lye" 5 1 3 -2; "polish" -1 4 1 6; }
    "interview" { "particulars" 0 -4 0 3; "else" 5 3 3 3; "skills" 4 3 8 0; "sane" 9 7 7 -2; "statement" 6 8 4 8; }
    "undoer" { "whole" 2 4 3 8; "quick" 5 -6 3 -5; "one" 4 -2 3 4; "drawing" 8 7 9 6; "asleep" -8 3 -3 5; "remake" -3 2 6 8; }
    "pull" { "four" 6 -6 8 -6; "turns" 6 3 6 1; "stretch" 10 9 8 0; "bet" 8 0 10 -3; "bolts" -4 7 -2 10; }
    "header" { "clean" 1 4 1 8; "ring" 5 0 3 0; "blade" 4 -6 9 -2; "draw" 9 3 7 -7; "rejoin" -8 5 2 8; }
    "drain" { "oil" 2 2 1 2; "low" 1 -1 0 3; "dry" 7 6 4 0; "give" 5 3 6 1; "fill" -6 1 0 3; }
    "lamps" { "cell" 1 0 1 2; "slow" 8 9 4 0; "hall" 4 0 8 1; "fill" -6 1 0 3; }
    "unwind" { "hands" 5 4 4 6; "all" 6 7 4 5; "still" 9 1 3 2; "numb" -9 2 -3 3; "rewind" -7 5 0 8; }
    "headline" { "round" 2 3 2 4; "rinse" 0 -4 0 -2; "express" 4 -7 2 -6; "again" 5 2 6 0; }
    "exam" { "sight" 4 2 3 5; "voice" 3 3 6 4; "past" 6 5 5 4; "price" 2 -2 3 5; }
    "wipe" { "days" -2 0 0 3; "name" 7 3 3 3; "trade" 5 3 2 4; "all" 9 7 5 2; "show" 6 5 10 0; "back" -7 4 2 7; }
    "quiet" { "sleep" -3 0 2 4; "key" -1 -5 0 2; "doze" 8 0 1 1; "wake" 4 1 3 0; "tell" 9 3 6 0; }
    "vault" { "put" 0 0 0 3; "fetch" 0 0 1 3; "call" 4 4 7 3; "part" 8 2 2 3; "wall" 6 1 1 2; "dark" -2 2 0 3; }
    "husk" { "back" 3 4 6 7; "all" 5 2 4 5; "caps" 2 -3 4 2; "spine" 8 3 8 0; "show" 6 9 8 5; }
    "last" { "suit" 3 5 4 7; "flank" 1 2 4 5; "blank" 2 2 6 5; "arc" 1 1 3 5; "helm" 2 1 4 5; "spare" -4 -3 -3 1; }
    "rasp" { "bit" 5 5 6 7; "trigger" 6 5 8 5; "governor" 7 3 7 3; "edge" 0 0 3 4; "point" 2 2 2 8; "foot" 0 -3 1 4; "gloss" -2 1 5 9; }
    "harp" { "wheel" 7 7 8 9; "lash" 3 0 9 3; "true" -3 1 3 7; }
    "saddler" { "saddle" 4 4 8 7; "canopy" 4 4 8 6; "straps" 0 1 3 5; "cap" 0 -1 1 4; "baskets" 2 3 5 6; "net" -3 -2 0 6; "bag" -4 2 0 8; "grip" -1 -1 1 6; }
    "graft" { "pot" 4 3 4 6; "works" 5 4 4 6; "two" 9 4 8 2; "out" 2 3 2 5; }
    "copyist" { "true" 1 4 4 6; "gentle" -4 5 3 8; "knows" 4 4 5 5; "other" 5 2 4 2; "voice" 6 -4 2 1; "part" 8 1 6 -4; "moved" -1 5 4 7; "turn" 6 0 9 0; }
    "rebuild" { "own" -5 5 0 9; "odd" 4 1 4 -2; "limb" -2 2 0 5; "offer" 3 6 10 1; }
    "scullery" { "wash" 0 0 0 0; "boil" 0 3 0 2; "gloss" 0 4 1 7; "paint" 1 3 2 5; }
    "hopper" { "gulp" 3 0 3 0; "bolt" 4 -6 3 -6; "pick" -1 5 0 7; "cough" 1 1 2 0; "hold" 5 5 6 0; }
    "jaws" { "chew" 9 4 8 0; "first" -4 -6 1 0; "crack" 8 1 6 -2; "gum" 8 8 6 0; "feed" 0 0 1 0; }
    "shredder" { "feet" 10 5 8 0; "head" -4 -5 1 0; "knees" 10 4 9 -3; "spare" 6 3 4 6; "load" 0 0 1 0; }
    "cuber" { "cube" 3 0 3 3; "slow" 9 8 7 1; "twice" 6 2 3 0; "blind" 4 0 -3 4; "bits" 1 0 1 4; "pair" 7 4 6 2; }
    "mangle" { "once" 3 -2 2 2; "thrice" 8 6 6 1; "sheet" 4 1 8 3; "limbs" 0 0 0 3; }
    "stacker" { "wall" 0 0 1 3; "blind" 6 0 0 2; "fetch" 0 5 2 4; "yard" 4 0 8 0; "fire" 4 1 4 0; }
    "magnet" { "grab" 0 0 1 0; "one" 0 3 1 6; "sweep" 0 2 0 3; "shake" 7 1 8 -4; "keep" 8 6 5 -2; }
    "furnace" { "door" 7 3 7 3; "bell" 3 -5 6 -5; "turn" 10 2 8 -2; "tap" 0 2 6 5; "bank" 4 4 3 0; }
    "ladle" { "pour" 0 0 3 4; "likeness" 2 3 4 7; "dump" 1 0 6 0; "over" 8 4 8 0; }
    "cast" { "pigs" 0 0 1 2; "hooks" 0 1 1 3; "blanks" 1 1 2 4; "weights" 0 1 0 3; }
    "book" { "likeness" 5 5 8 6; "bust" 6 3 6 3; "iron" 0 1 1 3; "zincs" 0 1 0 3; }
    "forge" { "hook" 0 1 1 3; "hoop" 3 1 4 3; "plate" 0 1 1 3; "true" 0 3 0 7; "egg" 9 6 9 1; }
    "porter" { "one" 2 4 3 5; "all" 4 -5 3 -5; "hold" 6 5 6 1; "carry" -2 3 2 6; "back" -8 1 1 4; }
    "magpie" { "eye" 2 2 4 3; "magnet" 3 -4 5 -3; "last" 5 5 3 2; "dear" 7 1 6 0; "nest" -8 2 3 3; }
    "rattle" { "softly" 1 4 1 6; "quiet" 4 6 3 3; "blow" 8 -6 7 -7; "note" 5 5 8 4; "listen" -3 -2 0 3; }
    "locks" { "keys" 3 5 3 6; "ear" 2 4 2 8; "bar" 8 -5 5 -8; "looked" 6 1 5 1; "shut" -7 1 1 5; }
    "broker" { "piece" 1 3 2 6; "heap" 2 -7 1 -6; "aloud" 7 4 8 1; "whose" 5 6 8 2; "back" -8 1 1 3; }
    "regulator" { "beat" 0 2 4 8; "on" 3 2 6 6; "off" -2 0 2 6; "slip" -8 -3 8 -8; "motor" 0 0 -2 1; }
    "tower" { "brick" 4 2 5 7; "bar" 5 3 6 6; "rest" 0 -2 -2 3; "lean" 9 9 7 1; "egg" 2 4 9 -3; }
    "two" { "hold" -4 6 3 8; "let" 2 -6 -3 -4; "look" 3 2 4 -2; }
    "points" { "call" 1 1 3 6; "all" 4 -4 9 -3; "ask" 8 6 6 0; "bell" 1 0 7 2; "dial" 1 2 1 7; }
    "old" { "slot" 4 0 3 5; "tap" 0 4 8 8; "blast" 2 2 9 -3; }
    "hat" { "lid" 5 2 4 7; "turn" -5 1 2 -2; }
    "stand" { "roll" 4 3 3 6; "twice" 8 7 4 1; "iron" 0 0 2 2; }
    "pickup" { "over" -3 2 5 5; "show" 2 0 3 1; "wrong" 1 0 3 3; "late" 4 2 4 2; "lost" 5 5 8 5; "back" -8 4 5 6; }
    "proof" { "picture" 6 4 9 5; "far" 4 5 7 5; "plate" 1 2 7 3; "strike" 2 1 7 2; "stair" 0 4 5 5; "locks" 2 3 4 5; "dark" 5 4 7 4; "names" 4 4 6 5; }
    "graver" { "ask" 7 4 6 6; "once" 1 0 1 3; "name" -5 5 5 6; "number" 2 -4 0 0; "blank" 1 -5 -1 -1; }
    "matron" { "tidy" 1 3 3 9; "name" 7 5 6 4; "first" 8 1 7 2; "lamp" 5 3 6 5; "thank" 4 4 3 3; }
    "tailor" { "measure" 2 2 4 8; "show" 7 4 9 4; "colour" 5 3 5 5; "hand" 3 2 7 6; "praise" 4 3 5 2; }
    "tuner" { "beat" 0 2 5 8; "hold" 6 6 9 4; "higher" 6 3 6 3; "again" 9 4 7 2; }
    "parlour" { "step" 4 6 9 5; "garden" 4 6 6 5; "bench" 2 5 5 6; "shelf" 4 4 6 4; "burglar" 8 7 8 2; }
};
/// What one of them is like; nothing out of the ordinary, if nobody has thought about it. (A works has two of some: `undoer.a`.)
pub fn taste(make: &str, option: &str) -> Taste {
    let make = make.split('.').next().unwrap_or(make);
    TASTES.iter().find(|t| t.make == make && t.option == option).copied().unwrap_or(Taste { make: "", option: "", cruel: 0, slow: 0, show: 0, care: 0 })
}

/// Whoever has the lever in their hand just now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Humour {
    pub bent: Bent,
    /// how much of it they enjoy, 0 they cannot bear it .. 1
    pub relish: f32,
    /// how far behind the shift is, 0..1
    pub haste: f32,
    /// how long nothing has happened that they had not seen before, and how low their cell is
    pub bored: f32,
    pub tired: f32,
    /// what they think of whoever is in it: -1 they have heard them once too often .. 1 they are fond of them, and would rather not
    pub kind: f32,
    /// somebody is there who likes to look
    pub watched: bool,
    /// how much they have had lately of what they live on, in a great house: 0 nothing since yesterday .. 1; everybody else is in the middle, always
    pub fed: f32,
}
impl Default for Humour {
    fn default() -> Humour {
        Humour { bent: Bent::Exact, relish: 0.5, haste: 0.3, bored: 0.0, tired: 0.0, kind: 0.0, watched: false, fed: 0.5 }
    }
}
impl Humour {
    /// So many times as readily as if it were all one to them.
    pub fn leans(&self, make: &str, option: &str) -> f32 {
        let t = taste(make, option);
        let [cruel, slow, show, care] = [t.cruel, t.slow, t.show, t.care].map(|v| v as f32 / 10.0);
        let b = |v: [f32; 5]| v[self.bent as usize];
        // (whoever likes it takes the one that hurts; and whoever does not takes it all the same, if it is somebody they cannot stand)
        let likes = (self.relish - 0.35) * 1.8 - 0.5 * self.kind.min(0.0) - 0.7 * self.kind.max(0.0) + b([0.0, 0.1, 0.0, -0.3, 0.1]);
        let hurry = self.haste + 0.5 * self.tired + b([0.0, -0.1, 0.4, 0.0, 0.2]) - 0.5 * self.relish * (1.0 - self.haste);
        let looks = b([-0.4, 0.3, -0.6, -0.8, 0.8]) + 0.5 * self.watched as u8 as f32 * self.relish + 0.4 * self.bored;
        let neat = b([0.9, 0.4, -0.7, 0.4, -0.5]);
        // (whoever is hungry takes what hurts and what lasts; whoever has had enough would like to see something)
        let wants = super::staff::appetite(self.fed);
        (2.2 * cruel * (likes + 0.45 * wants.max(0.0)) - 1.6 * slow * (hurry - 0.7 * wants.max(0.0)) + 1.1 * show * (looks - 0.6 * wants.min(0.0)) + care * neat).exp().clamp(0.04, 14.0)
    }
    /// How they go about it (`Job::cruel`): 0 as fast as it goes .. 1 taking their time over it.
    pub fn cruel(&self) -> f32 {
        (self.relish * (1.0 - 0.8 * self.haste) - 0.25 * self.kind.min(0.0) - 0.5 * self.kind.max(0.0) - 0.25 * self.tired + 0.1 * self.watched as u8 as f32 * self.relish + 0.3 * self.relish * super::staff::appetite(self.fed).max(0.0)).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bloom_mill::station;

    /// Whatever can be asked of a station somebody has thought about; and nothing else is in the list.
    #[test]
    fn somebody_has_thought_about_all_of_it() {
        for t in TASTES {
            let m = station::by_id(t.make).unwrap_or_else(|| panic!("there is no {}", t.make));
            assert!(m.option(t.option).is_some(), "{} has no {}", t.make, t.option);
            assert!([t.cruel, t.slow, t.show, t.care].iter().all(|v| (-10..=10).contains(v)));
        }
        for m in station::ALL.iter().filter(|m| m.sort == station::Sort::Station) {
            // (what every machine can do that has a throat, nobody who works there ever asks of it: it is for whoever puts a head into one)
            let every = |id: &str| m.id == "copyist" && station::throat::SHARED.iter().any(|c| c.id == id);
            for o in m.options.iter().filter(|o| !every(o.id)) { assert!(TASTES.iter().any(|t| t.make == m.id && t.option == o.id), "nobody has thought about {} at {}", o.id, m.id); }
        }
        assert_eq!(taste("undoer.b", "quick").slow, -6);
    }
    /// Of the same five hooks one takes the taut one, one undoes the bolts first, and one has it over with; and whoever is behind has it over with too.
    #[test]
    fn it_is_a_matter_of_who_has_the_lever() {
        let best = |h: &Humour, make: &str| station::by_id(make).expect("a station").options.iter().max_by(|a, b| h.leans(make, a.id).total_cmp(&h.leans(make, b.id))).expect("something").id;
        let fond = Humour { bent: Bent::Fond, relish: 0.9, haste: 0.1, ..Default::default() };
        let soft = Humour { bent: Bent::Soft, relish: 0.0, ..Default::default() };
        let sour = Humour { bent: Bent::Sour, relish: 0.12, haste: 0.7, tired: 0.5, ..Default::default() };
        let exact = Humour { bent: Bent::Exact, relish: 0.3, haste: 0.1, ..Default::default() };
        assert!(matches!(best(&fond, "pull"), "stretch" | "bet"), "{}", best(&fond, "pull"));
        assert_eq!(best(&soft, "unwind"), "numb");
        assert_eq!(best(&sour, "pull"), "four");
        assert_eq!(best(&exact, "pull"), "bolts");
        assert_eq!(best(&sour, "strip"), "sack");
        assert!(matches!(best(&exact, "strip"), "list" | "return"));
        // (the same one, with eleven more to do before the hooter)
        let behind = Humour { haste: 1.0, ..fond };
        assert!(behind.leans("pull", "stretch") < 0.5 * fond.leans("pull", "stretch") && behind.cruel() < 0.4 * fond.cruel());
        // (and somebody she is fond of is let off lightly; somebody he has heard once too often is not)
        let dear = Humour { kind: 0.9, ..fond };
        assert!(dear.leans("header", "draw") < fond.leans("header", "draw") && dear.cruel() < fond.cruel());
        let sick = Humour { kind: -0.9, ..exact };
        assert!(sick.leans("cuber", "slow") > exact.leans("cuber", "slow") && sick.cruel() > exact.cruel());
        assert_eq!(soft.cruel(), 0.0);
    }
    /// Whoever cannot bear it does the least there is to do.
    #[test]
    fn whoever_cannot_bear_it() {
        let soft = Humour { bent: Bent::Soft, relish: 0.0, haste: 0.3, ..Default::default() };
        for (make, kind, bad) in [("unwind", "numb", "still"), ("quiet", "sleep", "doze"), ("pull", "bolts", "stretch"), ("header", "clean", "draw"), ("shredder", "head", "feet"), ("jaws", "first", "chew"), ("lamps", "cell", "slow")] {
            assert!(soft.leans(make, kind) > 2.0 * soft.leans(make, bad), "{make}: {} and {}", soft.leans(make, kind), soft.leans(make, bad));
        }
    }
}
