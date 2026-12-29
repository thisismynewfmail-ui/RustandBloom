//! What makes one of them unlike the others of its kind: a word in its name and something it does.

use crate::class::{Action, Class};
use crate::dice::Dice;
use crate::maker::Maker;
use crate::mods;
use crate::parts::Mods;

/// Things that a weapon does, over and above. The simulation knows what each of them means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trick {
    /// nothing out of the way
    None,
    /// never jams
    Sure,
    /// the first shot after a pause goes just where it is pointed
    True,
    /// is out in half the time, and people do not notice it
    Sly,
    /// held down, it gathers itself
    Gather,
    /// knocks people off their feet
    Knock,
    /// wounds bleed for longer
    Bleed,
    /// the more it is used the harder it hits, until it is too hot to hold
    Heat,
    /// two at a time
    Twin,
    /// stronger by daylight, and strongest at noon
    Sun,
    /// jams, and now and then does something else altogether
    Whim,
    /// quicker in every way, and worse made
    Quick,
    /// fills itself up when it is left alone
    Fills,
    /// takes the fight out of people rather than the life
    Tame,
    /// frightens whoever looks at it
    Dread,
    /// goes through one, and into the next
    Pierce,
    /// comes back off walls
    Skip,
    /// jumps from one to the next
    Chain,
    /// gives a little of what it takes
    Thirst,
    /// three for one squeeze
    Triple,
    /// takes in everybody within its sweep
    Sweep,
    /// leaves what it hits marked for everybody to see
    Brand,
    /// goes round corners, a little
    Seek,
}

impl Maker {
    /// what all their work does
    pub fn trick(self) -> Trick {
        match self {
            Maker::Hob | Maker::Union => Trick::Sure,
            Maker::Verrier => Trick::True,
            Maker::Quietline => Trick::Sly,
            Maker::Raijin => Trick::Gather,
            Maker::Eisenbart => Trick::Knock,
            Maker::Shirakawa => Trick::Bleed,
            Maker::Cinderlock => Trick::Heat,
            Maker::Wrackham => Trick::Twin,
            Maker::Sethar => Trick::Sun,
            Maker::Gutter => Trick::Whim,
            Maker::Tarnish => Trick::Quick,
            Maker::Visitor => Trick::Fills,
            Maker::Husbandry => Trick::Tame,
            Maker::Elder => Trick::Dread,
            Maker::Nobody | Maker::Works => Trick::None,
        }
    }
    pub fn mods(self) -> Mods {
        match self {
            Maker::Hob => mods!(damage 0.96, value 0.7, reload 1.08),
            Maker::Verrier => mods!(value 2.2, spread 0.8, cool 0.18),
            Maker::Union => mods!(load 1.12),
            Maker::Quietline => mods!(damage 0.90, noise 0.55, weight 0.75, value 1.25, cool 0.08),
            Maker::Raijin => mods!(damage 1.05, value 1.5, cool 0.16, odd 0.04),
            Maker::Eisenbart => mods!(damage 1.12, weight 1.2, kick 1.15, pace 1.08, cool 0.10),
            Maker::Shirakawa => mods!(damage 1.04, pace 0.90, value 1.5, cool 0.20),
            Maker::Cinderlock => mods!(damage 1.08, weight 1.18, noise 1.12, cool 0.06),
            Maker::Wrackham => mods!(spread 1.2, value 0.95),
            Maker::Sethar => mods!(value 1.6, cool 0.18),
            Maker::Gutter => mods!(damage 1.10, spread 1.35, value 0.38, cool -0.16),
            Maker::Tarnish => mods!(damage 0.88, pace 0.84, reload 0.80, value 0.5, cool -0.04),
            Maker::Visitor => mods!(value 2.4, cool 0.34),
            Maker::Husbandry => mods!(damage 0.72, value 1.3, cool -0.10),
            Maker::Elder => mods!(damage 1.35, weight 1.5, pace 1.15, value 4.0, cool 0.30, odd 0.05),
            Maker::Nobody => mods!(damage 0.92, value 0.3, cool -0.25),
            Maker::Works => mods!(),
        }
    }
}

pub struct Quirk {
    /// what it adds to the name; never changes
    pub id: &'static str,
    pub mods: Mods,
    pub does: Option<Trick>,
    /// what a card says of it
    pub line: &'static str,
    pub least: u8,
    pub fits: fn(Class, Action) -> bool,
}

fn any(_: Class, _: Action) -> bool {
    true
}
fn gun(c: Class, a: Action) -> bool {
    c.flies() && !matches!(a, Action::Draw | Action::Windlass)
}
fn flies(c: Class, _: Action) -> bool {
    c.flies()
}
fn blade(c: Class, _: Action) -> bool {
    !c.flies()
}
fn magazine(c: Class, a: Action) -> bool {
    c.flies() && !matches!(a, Action::Draw | Action::Windlass | Action::Muzzle)
}
fn electric(c: Class, _: Action) -> bool {
    matches!(c, Class::Baton | Class::Prod | Class::Stick | Class::Arc)
}

pub fn no(id: &str) -> Option<u8> {
    QUIRKS.iter().position(|q| q.id == id).map(|i| i as u8 + 1)
}
pub fn at(n: u8) -> Option<&'static Quirk> {
    QUIRKS.get((n as usize).checked_sub(1)?)
}
pub fn pick(_maker: Maker, class: Class, grade: u8, d: &mut Dice) -> u8 {
    let w: Vec<f32> = QUIRKS.iter().map(|q| if q.least <= grade && (q.fits)(class, class.action()) { 1.0 / (1.0 + q.least as f32 * 0.4) } else { 0.0 }).collect();
    if w.iter().all(|w| *w <= 0.0) { 0 } else { d.weighted(&w) as u8 + 1 }
}

macro_rules! quirks {
    ($($id:literal $least:literal $fits:ident [$($f:ident $v:literal),*] $does:expr, $line:literal;)*) => {
        /// (Saved by place: add at the end.)
        pub static QUIRKS: &[Quirk] = &[$(Quirk { id: $id, mods: mods!($($f $v),*), does: $does, line: $line, least: $least, fits: $fits }),*];
    };
}
quirks! {
    "Long" 0 gun [reach 1.3, spread 0.75, weight 1.1] None, "carries further";
    "Short" 0 gun [reach 0.75, spread 1.25, weight 0.8, pace 0.94] None, "handy indoors";
    "Heavy" 0 any [damage 1.18, weight 1.3, pace 1.08, kick 0.9] None, "there is more of it";
    "Light" 1 any [weight 0.7, pace 0.92, damage 0.95] None, "one forgets it is there";
    "Quick" 1 any [pace 0.84] None, "quicker than it looks";
    "Hungry" 1 magazine [load 1.5, reload 1.12] None, "holds half as many again";
    "Patient" 1 flies [pace 1.2, damage 1.25, spread 0.7] None, "worth waiting for";
    "Hushed" 1 gun [noise 0.35, damage 0.95] None, "hardly louder than a door";
    "Steady" 1 gun [kick 0.6, spread 0.85] None, "stays where it is put";
    "Easy" 1 magazine [reload 0.65] None, "loads itself, very nearly";
    "Mean" 2 any [damage 1.28, value 1.1] None, "means it";
    "Keen" 2 blade [damage 1.15, pace 0.93] Some(Trick::Bleed), "what it opens stays open";
    "Piercing" 2 gun [damage 1.0] Some(Trick::Pierce), "goes through one and into the next";
    "Skipping" 2 gun [damage 0.96] Some(Trick::Skip), "comes back off walls";
    "Twinned" 2 magazine [load 1.2] Some(Trick::Twin), "two at a time";
    "Stammering" 2 magazine [damage 0.82, load 1.3] Some(Trick::Triple), "three for one squeeze";
    "Staggering" 2 any [kick 1.1] Some(Trick::Knock), "takes the floor from under them";
    "Sweeping" 2 blade [pace 1.05] Some(Trick::Sweep), "takes in everybody in front of it";
    "Dreadful" 3 any [cool 0.1] Some(Trick::Dread), "nobody likes to look at it";
    "Thirsty" 3 any [damage 1.0] Some(Trick::Thirst), "gives a little of what it takes";
    "Forked" 2 electric [damage 1.0] Some(Trick::Chain), "jumps from one to the next";
    "Branding" 2 electric [damage 1.0] Some(Trick::Brand), "leaves its mark, and it stays";
    "Faithful" 2 gun [value 1.1] Some(Trick::Sure), "has never once failed";
    "Wandering" 3 gun [damage 0.94, cool 0.1] Some(Trick::Seek), "finds them";
    "Honest" 1 flies [spread 0.6] Some(Trick::True), "goes where it is told";
    "Gathering" 3 gun [damage 1.0] Some(Trick::Gather), "held back, it builds";
    "Feverish" 2 gun [pace 0.95] Some(Trick::Heat), "the hotter the harder";
    "Gilded" 2 any [value 1.8, cool 0.18] None, "somebody spent money on this";
    "Borrowed" 0 any [value 0.8] None, "there is another name scratched out on it";
    "Inherited" 1 any [cool 0.08, spread 0.92] None, "somebody looked after it";
}
