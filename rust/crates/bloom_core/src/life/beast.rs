//! Whatever moves and is not a person: wild things, livestock, pets, and the machines
//! that keep the rest of us.
//!
//! This is the table of kinds, one creature, and what people have to do with it. What each kind is like is in
//! `nature`, who lives where in `web`; `lay` is the land as they see it, `wits` what they notice and want,
//! `ways` how they get about. What they look like is `world/fauna.rs`.

use super::item::*;
use super::live::*;
use super::person::{Id, *};
use super::space::{self, Bulk, Solid, Touch};
use super::stage::*;
use super::tidings::Tone;
use crate::civ::arch::{BARN, COOP, FARMHOUSE, FIELD, ORCHARD, PASTURE, STABLE};
use crate::civ::history::Kind as Size;
use crate::genome::{Coat, Genome, Population, BEAST};
use crate::rng::{hash, hash01, Rng};
use crate::time::DAY;
use crate::world::chunk::Reader;
use crate::world::props::p;
use glam::Vec3;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

mod folk;
pub mod lay;
pub mod nature;
mod ways;
pub mod web;
mod wits;
pub use lay::Lay;
pub use nature::nature;
pub use web::Wild;

/// Numbers from here up belong to animals and machines, never to people.
pub const BEAST0: Id = 1 << 24;
pub fn is_beast(id: Id) -> bool {
    id >= BEAST0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diet { Grass, Meat, Any, Count }

/// What a kind of creature is like.
pub struct Kind {
    pub name: &'static str,
    /// width, height, length in metres
    pub size: [f32; 3],
    pub hp: f32,
    pub walk: f32,
    pub run: f32,
    /// 0 bolts at a footstep .. 1 comes looking for you
    pub bold: f32,
    pub herd: (i32, i32),
    pub diet: Diet,
    pub harm: f32,
    pub reach: f32,
    pub drops: &'static [(u16, u8)],
    pub call: &'static str,
    /// how high it hovers; nought for anything with feet on the ground
    pub fly: f32,
    pub machine: bool,
}

const fn g(k: u16) -> u16 {
    goods(k)
}
macro_rules! kinds {
    ($($id:ident $n:literal [$w:literal $h:literal $l:literal] $hp:literal $walk:literal $run:literal $bold:literal ($a:literal $b:literal) $diet:ident $harm:literal $reach:literal [$(($i:expr, $c:literal)),*] $call:literal $fly:literal $m:literal;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        #[repr(u8)]
        enum Ix { $($id),* }
        $(pub const $id: u8 = Ix::$id as u8;)*
        pub static KINDS: &[Kind] = &[$(Kind { name: $n, size: [$w, $h, $l], hp: $hp, walk: $walk, run: $run, bold: $bold, herd: ($a, $b), diet: Diet::$diet, harm: $harm, reach: $reach, drops: &[$(($i, $c)),*], call: $call, fly: $fly, machine: $m }),*];
    };
}
kinds! {
    DEER "deer" [0.55 1.45 1.40] 60.0 1.1 8.2 0.02 (2 6) Grass 4.0 1.2 [(g(p::MEAT), 4), (HIDE, 2), (BONE, 2)] "deer" 0.0 false;
    BOAR "boar" [0.55 0.85 1.15] 80.0 1.0 6.4 0.45 (1 4) Any 16.0 1.2 [(g(p::MEAT), 4), (HIDE, 1), (BONE, 1)] "grunt" 0.0 false;
    RABBIT "rabbit" [0.22 0.30 0.36] 8.0 0.9 7.0 0.0 (1 4) Grass 0.0 0.4 [(g(p::MEAT), 1), (HIDE, 1)] "thump" 0.0 false;
    FOX "fox" [0.30 0.50 0.75] 22.0 1.2 7.2 0.10 (1 2) Meat 7.0 0.9 [(HIDE, 1), (BONE, 1)] "yip" 0.0 false;
    WOLF "wolf" [0.42 0.85 1.20] 55.0 1.4 8.4 0.80 (2 5) Meat 18.0 1.3 [(HIDE, 1), (BONE, 2)] "howl" 0.0 false;
    BEAR "bear" [0.95 1.25 1.75] 190.0 1.0 7.0 0.70 (1 1) Any 38.0 1.7 [(g(p::MEAT), 7), (HIDE, 3), (BONE, 3)] "roar" 0.0 false;
    GOAT "goat" [0.42 0.85 0.95] 40.0 1.0 5.6 0.15 (2 5) Grass 7.0 1.0 [(g(p::MEAT), 2), (HIDE, 1), (WOOL, 1)] "bleat" 0.0 false;
    SHEEP "sheep" [0.60 0.95 1.05] 36.0 0.7 4.6 0.0 (3 7) Grass 0.0 0.8 [(g(p::MEAT), 2), (WOOL, 3)] "baa" 0.0 false;
    COW "cow" [0.80 1.45 1.90] 120.0 0.7 4.8 0.05 (2 5) Grass 9.0 1.3 [(g(p::MEAT), 7), (HIDE, 3)] "moo" 0.0 false;
    PIG "pig" [0.55 0.75 1.15] 60.0 0.8 4.4 0.05 (2 5) Any 4.0 0.9 [(g(p::MEAT), 5), (HIDE, 1)] "oink" 0.0 false;
    HEN "hen" [0.24 0.42 0.34] 6.0 0.7 3.4 0.0 (3 8) Any 0.0 0.4 [(g(p::MEAT), 1), (FEATHER, 2)] "cluck" 0.0 false;
    HORSE "horse" [0.60 1.75 1.95] 110.0 1.4 10.5 0.05 (1 3) Grass 14.0 1.4 [(g(p::MEAT), 5), (HIDE, 3)] "neigh" 0.0 false;
    DOG "dog" [0.32 0.62 0.85] 34.0 1.5 7.0 0.35 (1 1) Any 10.0 1.0 [(BONE, 1)] "bark" 0.0 false;
    CAT "cat" [0.18 0.32 0.48] 14.0 1.0 6.2 0.05 (1 1) Meat 3.0 0.6 [(BONE, 1)] "meow" 0.0 false;
    CROW "crow" [0.20 0.26 0.36] 4.0 1.2 6.0 0.0 (2 6) Any 0.0 0.3 [(FEATHER, 1)] "crow" 3.5 false;
    SHEPHERD "shepherd" [1.30 4.60 1.30] 420.0 1.9 4.4 1.0 (1 1) Count 26.0 2.6 [(SCRAP, 9), (GEAR, 4), (MARROW, 3), (CELL, 1)] "groan" 0.0 true;
    HOUND "thresher" [0.70 1.10 1.70] 130.0 1.6 7.6 1.0 (1 3) Count 24.0 1.5 [(SCRAP, 4), (GEAR, 2), (SPRING, 2), (MARROW, 1)] "servo" 0.0 true;
    COUNTER "counter" [0.60 0.60 0.60] 40.0 1.6 4.2 0.3 (1 1) Count 0.0 0.5 [(CELL, 1), (BOARD, 1), (NERVE, 1)] "servo" 6.5 true;
    SUTURE "suture" [1.10 1.35 1.10] 160.0 1.1 4.6 0.9 (1 2) Count 20.0 1.9 [(SCRAP, 4), (SPRING, 4), (MARROW, 2)] "servo" 0.0 true;
    // ---- (from here on whoever was let into the country later. Saved herds go by number: add at the end)
    HARE "hare" [0.20 0.44 0.48] 10.0 1.0 12.0 0.0 (1 2) Grass 0.0 0.4 [(g(p::MEAT), 1), (PELT, 1)] "hare" 0.0 false;
    SQUIRREL "squirrel" [0.10 0.20 0.24] 4.0 0.9 4.6 0.0 (1 2) Any 0.0 0.3 [(PELT, 1)] "chitter" 0.0 false;
    MOOSE "moose" [0.70 2.25 2.50] 240.0 1.2 8.4 0.35 (1 2) Grass 36.0 1.8 [(g(p::MEAT), 14), (HIDE, 5), (ANTLER, 2), (TALLOW, 2)] "moose" 0.0 false;
    ELK "elk" [0.55 1.85 2.10] 150.0 1.2 10.0 0.08 (4 9) Grass 20.0 1.6 [(g(p::MEAT), 9), (HIDE, 3), (ANTLER, 2), (SINEW, 1)] "bugle" 0.0 false;
    REINDEER "reindeer" [0.48 1.45 1.75] 95.0 1.1 9.4 0.05 (6 13) Grass 10.0 1.3 [(g(p::MEAT), 6), (HIDE, 3), (ANTLER, 1), (SINEW, 1)] "reindeer" 0.0 false;
    IBEX "ibex" [0.42 1.20 1.30] 70.0 1.0 7.2 0.10 (3 8) Grass 16.0 1.1 [(g(p::MEAT), 4), (HIDE, 1), (HORN, 2)] "ibex" 0.0 false;
    CHAMOIS "chamois" [0.34 1.00 1.10] 46.0 1.0 8.2 0.02 (3 8) Grass 6.0 0.9 [(g(p::MEAT), 3), (HIDE, 1), (HORN, 1)] "whistle" 0.0 false;
    BISON "bison" [0.88 1.95 2.60] 330.0 1.0 8.8 0.40 (5 11) Grass 46.0 1.9 [(g(p::MEAT), 16), (HIDE, 6), (HORN, 2), (TALLOW, 3)] "bellow" 0.0 false;
    TARPAN "wild horse" [0.50 1.60 1.90] 110.0 1.4 11.6 0.05 (4 9) Grass 16.0 1.4 [(g(p::MEAT), 6), (HIDE, 3), (SINEW, 1)] "wildhorse" 0.0 false;
    GAZELLE "gazelle" [0.28 0.95 1.00] 32.0 1.1 13.0 0.0 (6 13) Grass 3.0 0.8 [(g(p::MEAT), 2), (HIDE, 1), (HORN, 1)] "bleat" 0.0 false;
    GIRAFFE "giraffe" [0.80 4.90 2.20] 300.0 1.4 9.6 0.10 (2 5) Grass 42.0 2.2 [(g(p::MEAT), 15), (HIDE, 6), (SINEW, 3)] "hum" 0.0 false;
    ELEPHANT "elephant" [1.45 3.10 3.60] 950.0 1.2 6.8 0.45 (3 7) Grass 90.0 2.8 [(g(p::MEAT), 30), (HIDE, 10), (IVORY, 2), (TALLOW, 4)] "trumpet" 0.0 false;
    MAMMOTH "mammoth" [1.60 3.50 3.70] 1050.0 1.1 6.4 0.50 (3 6) Grass 95.0 2.9 [(g(p::MEAT), 32), (HIDE, 10), (IVORY, 3), (WOOL, 6)] "mammoth" 0.0 false;
    ORYX "oryx" [0.44 1.45 1.70] 95.0 1.2 9.6 0.20 (3 8) Grass 30.0 1.6 [(g(p::MEAT), 6), (HIDE, 2), (HORN, 2)] "oryx" 0.0 false;
    BUFFALO "buffalo" [0.85 1.65 2.50] 300.0 0.9 7.6 0.45 (3 9) Grass 48.0 1.8 [(g(p::MEAT), 14), (HIDE, 6), (HORN, 2), (TALLOW, 2)] "buffalo" 0.0 false;
    ZEBRA "zebra" [0.48 1.55 1.90] 105.0 1.4 11.4 0.08 (4 9) Grass 18.0 1.4 [(g(p::MEAT), 6), (HIDE, 3)] "bray" 0.0 false;
    CAMEL "camel" [0.60 2.15 2.30] 170.0 1.2 8.0 0.10 (2 6) Grass 18.0 1.5 [(g(p::MEAT), 9), (HIDE, 4), (WOOL, 2)] "groan_beast" 0.0 false;
    TAPIR "tapir" [0.50 1.00 1.60] 90.0 0.9 6.6 0.05 (1 2) Grass 9.0 1.0 [(g(p::MEAT), 5), (HIDE, 2)] "tapir" 0.0 false;
    TORTOISE "tortoise" [0.42 0.40 0.66] 70.0 0.18 0.34 0.0 (1 2) Grass 0.0 0.4 [(g(p::MEAT), 1), (CARAPACE, 1)] "grunt" 0.0 false;
    MARMOT "marmot" [0.22 0.26 0.50] 12.0 0.7 4.6 0.0 (3 7) Grass 0.0 0.4 [(PELT, 1), (TALLOW, 1)] "whistle" 0.0 false;
    BEAVER "beaver" [0.32 0.36 0.70] 30.0 0.6 3.2 0.05 (1 3) Grass 7.0 0.6 [(PELT, 1), (MUSK, 1), (g(p::MEAT), 1)] "slap" 0.0 false;
    LYNX "lynx" [0.26 0.70 0.86] 42.0 1.1 9.6 0.30 (1 1) Meat 16.0 1.1 [(PELT, 1), (CLAW, 1), (BONE, 1)] "yowl" 0.0 false;
    SNOW_LEOPARD "snow leopard" [0.32 0.70 1.20] 62.0 1.1 10.0 0.45 (1 1) Meat 22.0 1.3 [(PELT, 2), (CLAW, 1), (BONE, 2)] "snowcat" 0.0 false;
    LEOPARD "leopard" [0.34 0.76 1.26] 68.0 1.1 10.2 0.65 (1 1) Meat 26.0 1.3 [(PELT, 2), (CLAW, 1), (BONE, 2)] "cough" 0.0 false;
    TIGER "tiger" [0.48 1.05 1.90] 160.0 1.2 10.4 0.85 (1 1) Meat 48.0 1.7 [(PELT, 3), (CLAW, 2), (BONE, 3)] "tiger" 0.0 false;
    LION "lion" [0.48 1.15 1.80] 150.0 1.2 10.6 0.85 (2 5) Meat 42.0 1.6 [(PELT, 3), (CLAW, 2), (BONE, 3)] "roar_cat" 0.0 false;
    ICE_BEAR "white bear" [0.90 1.45 2.20] 270.0 1.1 7.8 0.95 (1 1) Meat 50.0 1.9 [(g(p::MEAT), 9), (PELT, 4), (CLAW, 2), (TALLOW, 4)] "whitebear" 0.0 false;
    HYENA "hyena" [0.38 0.92 1.20] 78.0 1.3 9.8 0.62 (3 6) Meat 24.0 1.3 [(HIDE, 1), (BONE, 2)] "whoop" 0.0 false;
    JACKAL "jackal" [0.22 0.52 0.76] 22.0 1.3 8.8 0.15 (1 3) Meat 8.0 0.9 [(PELT, 1), (BONE, 1)] "jackal" 0.0 false;
    BADGER "badger" [0.32 0.38 0.74] 46.0 0.8 5.2 0.42 (1 2) Any 14.0 0.8 [(PELT, 1), (TALLOW, 1)] "snarl" 0.0 false;
    OTTER "otter" [0.20 0.28 0.76] 20.0 1.0 4.6 0.12 (1 3) Meat 6.0 0.6 [(PELT, 1)] "otter" 0.0 false;
    WOLVERINE "wolverine" [0.28 0.44 0.82] 54.0 1.0 6.4 0.72 (1 1) Meat 24.0 1.0 [(PELT, 1), (CLAW, 1), (BONE, 1)] "wolverine" 0.0 false;
    MONITOR "monitor lizard" [0.28 0.34 1.70] 64.0 0.6 5.4 0.45 (1 2) Meat 18.0 1.0 [(SCALY, 1), (VENOM, 1), (g(p::MEAT), 2)] "hiss" 0.0 false;
    CROCODILE "crocodile" [0.60 0.55 3.40] 230.0 0.6 5.6 0.90 (1 3) Meat 62.0 1.9 [(SCALY, 4), (g(p::MEAT), 7), (BONE, 2)] "croc" 0.0 false;
    VIPER "viper" [0.08 0.08 0.90] 7.0 0.4 1.7 0.30 (1 1) Meat 5.0 0.8 [(VENOM, 1), (SCALY, 1)] "viper" 0.0 false;
    HERON "heron" [0.26 1.00 0.80] 14.0 0.7 9.0 0.0 (1 2) Meat 4.0 0.8 [(FEATHER, 4), (g(p::MEAT), 1)] "croak" 7.0 false;
    CRANE "crane" [0.28 1.35 0.95] 20.0 0.9 11.0 0.02 (2 8) Any 5.0 0.8 [(FEATHER, 5), (g(p::MEAT), 2)] "crane" 9.0 false;
    FLAMINGO "flamingo" [0.24 1.30 0.80] 14.0 0.6 10.0 0.0 (7 14) Any 0.0 0.5 [(FEATHER, 5), (g(p::MEAT), 1)] "flamingo" 8.0 false;
    DUCK "duck" [0.22 0.34 0.44] 8.0 0.5 12.0 0.0 (3 9) Any 0.0 0.3 [(FEATHER, 3), (g(p::MEAT), 1)] "quack" 7.0 false;
    GOOSE "goose" [0.28 0.74 0.70] 16.0 0.7 13.0 0.10 (5 12) Grass 3.0 0.5 [(FEATHER, 5), (g(p::MEAT), 2), (TALLOW, 1)] "honk" 14.0 false;
    GULL "gull" [0.18 0.34 0.42] 7.0 0.7 11.0 0.02 (3 9) Any 1.0 0.3 [(FEATHER, 2)] "gull" 9.0 false;
    EAGLE "eagle" [0.24 0.80 0.80] 24.0 0.6 15.0 0.10 (1 2) Meat 9.0 0.7 [(FEATHER, 6), (CLAW, 1)] "eagle" 26.0 false;
    VULTURE "vulture" [0.30 0.85 0.90] 26.0 0.6 12.0 0.05 (2 6) Meat 5.0 0.7 [(FEATHER, 5), (BONE, 1)] "vulture" 30.0 false;
    OWL "owl" [0.24 0.52 0.40] 12.0 0.4 9.0 0.05 (1 1) Meat 4.0 0.5 [(FEATHER, 3)] "owl" 6.0 false;
    GROUSE "grouse" [0.22 0.38 0.46] 8.0 0.8 11.0 0.0 (2 6) Any 0.0 0.3 [(FEATHER, 3), (g(p::MEAT), 1)] "grouse" 2.6 false;
    STARLING "starlings" [0.90 0.50 0.90] 14.0 0.6 12.0 0.0 (4 8) Any 0.0 0.3 [(FEATHER, 2)] "chatter" 11.0 false;
    FINCH "finches" [0.80 0.40 0.80] 9.0 0.6 8.0 0.0 (1 3) Any 0.0 0.3 [(FEATHER, 1)] "bird" 5.0 false;
    BAT "bats" [0.90 0.50 0.90] 10.0 0.5 9.0 0.0 (1 3) Meat 0.0 0.3 [(GUANO, 1)] "bat" 5.0 false;
    TROUT "trout" [0.10 0.16 0.50] 6.0 0.5 5.0 0.0 (2 5) Meat 0.0 0.3 [(g(p::FISH), 1)] "plop" 0.0 false;
    PIKE "pike" [0.14 0.20 0.95] 14.0 0.4 7.0 0.0 (1 1) Meat 4.0 0.4 [(g(p::FISH), 2)] "plop" 0.0 false;
    CARP "carp" [0.16 0.26 0.60] 12.0 0.35 3.6 0.0 (2 6) Any 0.0 0.3 [(g(p::FISH), 2)] "plop" 0.0 false;
    EEL "eel" [0.08 0.08 0.90] 9.0 0.4 3.0 0.0 (1 2) Meat 1.0 0.3 [(g(p::FISH), 1), (TALLOW, 1)] "plop" 0.0 false;
    MINNOW "minnows" [0.80 0.40 0.80] 6.0 0.4 4.0 0.0 (1 3) Any 0.0 0.2 [(g(p::FISH), 1)] "" 0.0 false;
    MACKEREL "mackerel" [1.60 0.90 1.60] 24.0 0.9 7.0 0.0 (2 5) Any 0.0 0.3 [(g(p::FISH), 3)] "" 0.0 false;
    SHARK "shark" [0.50 0.60 2.80] 200.0 0.9 8.5 0.85 (1 1) Meat 58.0 1.7 [(g(p::FISH), 9), (SCALY, 3)] "plop" 0.0 false;
    JELLYFISH "jellyfish" [0.36 0.80 0.36] 5.0 0.12 0.3 0.0 (3 8) Any 6.0 0.5 [(VENOM, 1)] "" 0.0 false;
    CRAB "crab" [0.34 0.18 0.26] 9.0 0.4 2.4 0.0 (2 6) Any 3.0 0.3 [(g(p::FISH), 1), (CHITIN, 1)] "tick" 0.0 false;
    FROG "frog" [0.10 0.10 0.13] 2.0 0.4 2.8 0.0 (2 6) Meat 0.0 0.2 [] "frog" 0.0 false;
    BEES "wild bees" [0.80 0.80 0.80] 8.0 0.6 5.5 0.20 (1 1) Any 5.0 0.8 [(HONEY, 2), (WAX, 1)] "buzz" 1.6 false;
    BUTTERFLY "butterflies" [0.90 0.60 0.90] 2.0 0.5 2.0 0.0 (1 3) Any 0.0 0.2 [] "" 0.9 false;
    FIREFLY "fireflies" [1.60 1.00 1.60] 2.0 0.3 1.4 0.0 (2 4) Any 0.0 0.2 [] "" 1.1 false;
    MOTH "moths" [0.60 0.60 0.60] 2.0 0.4 2.2 0.0 (1 2) Any 0.0 0.2 [] "flutter" 2.2 false;
    SEAL "seal" [0.50 0.60 1.70] 110.0 0.5 3.4 0.02 (3 9) Meat 9.0 0.9 [(g(p::MEAT), 5), (PELT, 2), (TALLOW, 4)] "seal" 0.0 false;
    // ---- what has eaten in the bad places for six centuries
    RASPER "rasper" [0.40 0.80 1.25] 70.0 1.3 9.0 0.90 (3 6) Meat 20.0 1.3 [(HIDE, 1), (SINEW, 2), (BONE, 1)] "rasp" 0.0 false;
    TICK "calf tick" [0.70 0.55 0.90] 90.0 0.5 3.2 0.90 (1 4) Meat 26.0 1.1 [(CHITIN, 3), (VENOM, 1)] "click_beast" 0.0 false;
    SEXTON "sexton beetle" [0.40 0.34 0.70] 40.0 0.8 3.4 0.30 (3 8) Meat 10.0 0.7 [(CHITIN, 2)] "click_beast" 0.0 false;
    LANCET "lancet" [0.40 2.10 1.10] 60.0 0.9 7.0 0.85 (1 2) Meat 40.0 2.2 [(BONE, 3), (SINEW, 2), (IVORY, 1)] "clatter" 0.0 false;
    TEAR_MOTH "tear moths" [0.90 0.50 0.70] 16.0 0.5 3.4 0.55 (1 3) Any 2.0 0.6 [(CHITIN, 1), (VENOM, 1)] "keen" 2.4 false;
    SLOUGH_EEL "slough eel" [0.22 0.22 1.90] 60.0 0.7 4.2 0.80 (1 3) Meat 18.0 1.0 [(SINEW, 2), (TALLOW, 1)] "gurgle" 0.0 false;
    OSSIFRAGE "ossifrage" [0.32 1.05 1.10] 46.0 0.7 14.0 0.50 (1 3) Meat 18.0 1.0 [(FEATHER, 6), (BONE, 4), (CLAW, 1)] "scream_bird" 28.0 false;
    SOLIFUGE "wind scorpion" [0.60 0.50 1.10] 60.0 1.6 9.4 0.95 (1 2) Meat 28.0 1.2 [(CHITIN, 3), (CLAW, 1)] "stridor" 0.0 false;
    PITJAW "pit jaw" [0.70 0.45 1.10] 90.0 0.3 1.6 1.00 (1 1) Meat 44.0 1.4 [(CHITIN, 4), (VENOM, 1)] "click_beast" 0.0 false;
    CRACKER "bone cracker" [0.55 1.25 1.70] 170.0 1.2 8.4 0.90 (1 3) Meat 46.0 1.6 [(HIDE, 3), (BONE, 5), (CLAW, 1)] "whoop" 0.0 false;
    NAILBACK "nailback" [0.50 0.62 0.85] 80.0 0.7 3.6 0.40 (1 2) Any 22.0 0.9 [(QUILL, 5), (SCRAP, 3), (NAILS, 12)] "rattle_beast" 0.0 false;
    IRON_SNAIL "iron snail" [0.55 0.80 1.10] 260.0 0.10 0.16 0.0 (1 3) Any 0.0 0.5 [(IRON_PLATE, 3), (CARAPACE, 1)] "grind" 0.0 false;
    RUST_RAT "rust rat" [0.18 0.24 0.46] 12.0 1.0 6.4 0.62 (4 9) Any 7.0 0.6 [(PELT, 1)] "squeak" 0.0 false;
    CINDER_ADDER "cinder adder" [0.12 0.12 1.50] 16.0 0.5 2.4 0.55 (1 2) Meat 9.0 1.1 [(VENOM, 2), (SCALY, 1)] "adder" 0.0 false;
    SALAMANDER "ember salamander" [0.60 0.55 2.40] 150.0 0.5 3.0 0.55 (1 2) Meat 30.0 1.3 [(SCALY, 2), (VENOM, 2), (SULFUR, 2)] "salamander" 0.0 false;
    VENT_CRAB "vent crab" [0.80 0.45 0.60] 90.0 0.5 2.6 0.35 (2 6) Any 24.0 0.9 [(CHITIN, 4), (g(p::FISH), 3)] "clatter" 0.0 false;
    CYST_SOW "cyst sow" [0.80 1.15 1.70] 260.0 0.8 6.4 0.85 (1 2) Any 40.0 1.4 [(g(p::MEAT), 5), (TALLOW, 6), (HIDE, 2)] "squeal" 0.0 false;
}
pub fn kind(k: u8) -> &'static Kind {
    &KINDS[(k as usize).min(KINDS.len() - 1)]
}

/// What it is set on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Urge {
    #[default]
    Graze,
    Roam,
    Flee(Vec3),
    Hunt(Id),
    Sleep,
    Heel(Id),
    /// a machine going home with what it came for
    Haul,
    /// sweeping a street with its light
    Scan,
    Dead,
    /// goaded: that way, and it does not ask why
    Driven(Vec3),
    // ---- what only the living do
    Rest,
    Drink,
    /// standing with its head up, looking there
    Alert(Vec3),
    Stalk(Id),
    /// at a carcass
    Feed(Id),
    /// the young one after its mother
    Follow(Id),
    /// two of a kind, and one of them too many
    Spar(Id),
    /// round and round on open wings
    Soar,
    Perch,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Creature {
    pub id: Id,
    pub kind: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub urge: Urge,
    pub home: Vec3,
    pub pack: u32,
    pub owner: Id,
    /// 0 has never seen you .. 1 would follow you anywhere
    pub trust: f32,
    pub genes: Genome,
    pub born: f64,
    pub name: String,
    /// fullness, 1 lately fed
    pub fed: f32,
    /// due to give birth, and by whom
    pub young: Option<(f64, Genome)>,
    #[serde(skip)]
    pub vel: Vec3,
    #[serde(skip)]
    pub coat: Option<Arc<Coat>>,
    #[serde(skip)]
    pub touch: Touch,
    #[serde(skip)]
    pub t: f32,
    #[serde(skip)]
    pub cool: f32,
    #[serde(skip)]
    pub stun: f32,
    #[serde(skip)]
    pub goal: Option<Vec3>,
    #[serde(skip)]
    pub look: Vec3,
    /// whoever it has hold of
    #[serde(skip)]
    pub grab: Id,
    /// 1 at the moment of a blow, falling
    #[serde(skip)]
    pub strike: f32,
    /// how far it keeps to its pen; below nought it follows its owner about
    pub pen: f32,
    /// what it is harnessed to, if anything: it goes where that goes
    #[serde(default, skip_serializing_if = "loose")]
    pub hitch: u32,
    /// lately drunk, and lately slept, 1 for just now
    #[serde(default = "whole")]
    pub water: f32,
    #[serde(default = "whole")]
    pub rest: f32,
    /// of a dead one: how much of it is still there
    #[serde(default = "whole")]
    pub left: f32,
    #[serde(default, skip_serializing_if = "loose")]
    pub mother: Id,
    /// a leg it does not put its weight on, from 1
    #[serde(default)]
    pub limp: u8,
    #[serde(default)]
    pub air: bool,
    #[serde(default)]
    pub perch: bool,
    // ---- of the moment, and not worth writing down
    #[serde(skip)]
    pub doing: Doing,
    /// something else to do for a while, and for how long
    #[serde(skip)]
    pub busy: Doing,
    #[serde(skip)]
    pub busy_t: f32,
    /// 0 at ease .. 1 running for its life, and from what
    #[serde(skip)]
    pub alarm: f32,
    #[serde(skip)]
    pub from: Vec3,
    /// until it asks itself again what it wants
    #[serde(skip)]
    pub seek: f32,
    /// seconds at its best pace, and until it has its breath back
    #[serde(skip)]
    pub chase: f32,
    #[serde(skip)]
    pub pant: f32,
    #[serde(skip)]
    pub voice: f32,
    #[serde(skip)]
    pub mute: f32,
    /// how deep it stands in water
    #[serde(skip)]
    pub depth: f32,
    /// round what is in the way: by how much, and which way that comes to
    #[serde(skip)]
    pub steer: f32,
    #[serde(skip)]
    pub way: Vec3,
    /// how high it flies over whatever is under it
    #[serde(skip)]
    pub up: f32,
    /// its own kind round about: how many, where, going which way, and what share of them on the wing
    #[serde(skip)]
    pub kin: f32,
    #[serde(skip)]
    pub kin_at: Vec3,
    #[serde(skip)]
    pub kin_vel: Vec3,
    #[serde(skip)]
    pub kin_up: f32,
    /// down its hole
    #[serde(skip)]
    pub gone: bool,
}
fn loose(h: &u32) -> bool {
    *h == 0
}
fn whole() -> f32 {
    1.0
}
impl Creature {
    /// Stands in the herd's list while the real one is thinking.
    fn nothing() -> Creature {
        Creature {
            id: 0, kind: 0, pos: Vec3::ZERO, yaw: 0.0, hp: 0.0, urge: Urge::Dead, home: Vec3::ZERO, pack: 0, owner: 0, trust: 0.0, genes: Genome { mat: vec![], pat: vec![], dev: 0, male: false, mt: 0, y: 0 }, born: 0.0, name: String::new(),
            fed: 0.0, young: None, vel: Vec3::ZERO, coat: None, touch: Touch::default(), t: 0.0, cool: 0.0, stun: 0.0, goal: None, look: Vec3::ZERO, grab: 0, strike: 0.0, pen: 0.0, hitch: 0, water: 1.0, rest: 1.0, left: 1.0, mother: 0, limp: 0, air: false, perch: false,
            doing: Doing::Stand, busy: Doing::Stand, busy_t: 0.0, alarm: 0.0, from: Vec3::ZERO, seek: 0.0, chase: 0.0, pant: 0.0, voice: 0.0, mute: 0.0, depth: 0.0, steer: 0.0, way: Vec3::ZERO, up: 0.0, kin: 0.0, kin_at: Vec3::ZERO, kin_vel: Vec3::ZERO, kin_up: 0.0, gone: false,
        }
    }
    pub fn kind(&self) -> &'static Kind {
        kind(self.kind)
    }
    pub fn alive(&self) -> bool {
        self.urge != Urge::Dead
    }
    /// 0 newborn .. 1 grown.
    pub fn grown(&self, now: f64) -> f32 {
        if self.kind().machine { 1.0 } else { (((now - self.born) / DAY) as f32 / nature(self.kind).grow).clamp(0.0, 1.0) }
    }
    pub fn coat(&mut self) -> Arc<Coat> {
        self.coat.get_or_insert_with(|| Arc::new(Coat::of(&self.genes))).clone()
    }
    pub fn size(&mut self, now: f64) -> f32 {
        if self.kind().machine {
            return 1.0;
        }
        let own = self.coat().size;
        nature(self.kind).size(&self.genes, own, self.grown(now))
    }
    /// The same from outside, as far as its coat has been looked at yet.
    pub fn stature(&self, now: f64) -> f32 {
        if self.kind().machine { 1.0 } else { nature(self.kind).size(&self.genes, self.coat.as_ref().map_or(1.0, |c| c.size), self.grown(now)) }
    }
}

/// What the body is about, as far as anybody can see.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Doing { #[default] Stand, Graze, Browse, Drink, Eat, Alert, Stalk, Lie, Sleep, Scratch, Shake, Groom, Howl, Rut, Dig, Perch, Soar, Swim, Dead }

/// One animal as the screen needs it.
#[derive(Clone, Debug)]
pub struct Shape {
    pub id: Id,
    pub kind: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub look: Vec3,
    pub size: f32,
    pub coat: Arc<Coat>,
    /// which hide it wears
    pub hide: crate::world::fauna::Look,
    pub urge: Urge,
    pub doing: Doing,
    pub strike: f32,
    pub stun: f32,
    /// share of its strength it has left
    pub hp: f32,
    pub grab: Id,
    /// 0 newborn .. 1 grown
    pub age: f32,
    /// 0 at ease .. 1 running for its life
    pub alarm: f32,
    /// which leg it spares, from 1; nought for none
    pub limp: u8,
    /// how deep it stands in water, as a share of its height
    pub water: f32,
    /// on the wing
    pub air: bool,
    pub perch: bool,
    /// 1 as it calls, falling
    pub voice: f32,
    /// how far its horns are grown, or whatever else it wears on its head
    pub horn: f32,
    /// how lately it has eaten
    pub full: f32,
}

impl Stage {
    pub fn beast(&self, id: Id) -> Option<&Creature> {
        self.herd.iter().find(|c| c.id == id)
    }
    pub fn beast_mut(&mut self, id: Id) -> Option<&mut Creature> {
        self.herd.iter_mut().find(|c| c.id == id)
    }

    pub fn spawn(&mut self, k: u8, pos: Vec3, seed: u64) -> Id {
        self.spawn_as(k, pos, seed, None)
    }
    pub fn spawn_as(&mut self, k: u8, pos: Vec3, seed: u64, male: Option<bool>) -> Id {
        self.next_beast += 1;
        let id = BEAST0 + self.next_beast;
        let mut r = Rng::new(seed ^ 0xBEA57);
        let toss = r.chance(0.5);
        let male = male.unwrap_or(toss);
        let genes = Genome::founder(&BEAST, &Population::default(), male, &mut r);
        let q = kind(k);
        let n = nature(k);
        let c = Creature {
            id, kind: k, pos, yaw: r.range(-3.1, 3.1), hp: q.hp, urge: if q.machine { Urge::Scan } else { Urge::Graze }, home: pos, pack: seed as u32 | 1, genes, born: self.soc.clock.t - r.range(n.grow * 1.1, n.span * 0.6) as f64 * DAY, fed: if n.meat() { r.range(0.30, 0.90) } else { r.range(0.4, 1.0) },
            t: r.range(0.0, 4.0), look: pos + Vec3::Y, water: r.range(0.45, 1.0), rest: r.range(0.5, 1.0), seek: r.range(0.0, 3.0), air: n.way == nature::Way::Cloud, ..Creature::nothing()
        };
        self.herd.push(c);
        id
    }

    /// Fill the country round the player, and let what is far behind go.
    pub fn stock(&mut self) {
        let c = self.you.pos;
        let far = |p: Vec3| (p.x - c.x).hypot(p.z - c.z);
        self.herd.retain(|b| {
            b.owner == PLAYER
                || far(b.pos) < 176.0
                    && !b.gone
                    && (b.alive() && b.hitch == 0 || b.hitch != 0 && self.soc.fleet.get(b.hitch).is_some_and(|v| v.team.contains(&b.id)) || !b.alive() && b.t < if b.kind().machine { 240.0 } else if b.left > 0.0 { 1500.0 } else { 90.0 })
        });
        let here: rustc_hash::FxHashSet<Id> = self.herd.iter().map(|b| b.id).collect();
        self.pens.retain(|_, v| {
            v.retain(|i| here.contains(i));
            !v.is_empty()
        });
        self.cells.retain(|k| ((k.0 as f32 + 0.5) * 48.0 - c.x).abs() < 218.0 && ((k.1 as f32 + 0.5) * 48.0 - c.z).abs() < 218.0);
        self.relay(c.x, c.z);
        let store = self.store.clone();
        let land = self.soc.land.clone();
        // ---- no beast goes into a scrap works, whoever it belongs to and whoever it follows: it waits before the door. (They know what that smell is)
        let rect = |l: &crate::civ::town::Lot| { let (w, d) = l.stand.span(); [l.stand.x, l.stand.z, l.stand.x + w, l.stand.z + d] };
        self.shuns = land.towns.iter().filter(|t| far(Vec3::new((t.x0 + t.n / 2) as f32, 0.0, (t.z0 + t.n / 2) as f32)) < t.radius + 260.0).flat_map(|t| t.lots.iter().enumerate().filter(|(i, l)| crate::civ::own::machina::unmakes(l.order.arch) && land.stands((t.place, *i as u16))).map(|(_, l)| rect(l))).collect();
        let shuns = std::mem::take(&mut self.shuns);
        self.herd.retain(|b| b.kind().machine || b.hitch != 0 || b.owner == PLAYER || !b.alive() || !within(&shuns, b.pos.x, b.pos.z) || b.air);
        self.shuns = shuns;
        self.settle_wild(c, &land, &store);
        // ---- farms, and the machines about their own houses
        let Some(t) = land.towns.iter().find(|t| (t.x0 + t.n / 2 - c.x as i32).abs() < t.radius as i32 + 130 && (t.z0 + t.n / 2 - c.z as i32).abs() < t.radius as i32 + 130) else { return };
        for (li, l) in t.lots.iter().enumerate() {
            let k = (t.place, li as u16);
            let (w, d) = l.stand.span();
            let mid = Vec3::new(l.stand.x as f32 + w as f32 * 0.5, l.stand.y as f32 + 1.0, l.stand.z as f32 + d as f32 * 0.5);
            if self.pens.contains_key(&k) || far(mid) > 96.0 || !store.loaded(mid.x as i32, mid.z as i32) || !land.stands(k) {
                continue;
            }
            // (the same yard under another number: what goes about in it is what went about in it)
            let was = self.pens.keys().copied().filter(|q| q.0 == k.0 && t.lots.get(q.1 as usize).is_some_and(|o| (o.stand.x, o.stand.z) == (l.stand.x, l.stand.z)) && !land.stands(*q)).min();
            if let Some(v) = was.and_then(|q| self.pens.remove(&q)) {
                self.pens.insert(k, v);
                continue;
            }
            let mut r = Rng::new(hash(self.soc.seed, &[t.place as i64, li as i64, 0xFA2]));
            let list: &[u8] = match crate::civ::arch::kin(l.order.arch) {
                BARN | PASTURE => [&[COW][..], &[SHEEP], &[SHEEP], &[GOAT], &[PIG]][r.below(5)],
                COOP => &[HEN],
                STABLE => &[HORSE],
                FARMHOUSE => &[HEN, DOG],
                FIELD | ORCHARD if r.chance(0.4) => &[CROW],
                _ if t.kind == Size::Works => &[SUTURE],
                _ => continue,
            };
            let mut ids = vec![];
            for what in list {
                let q = kind(*what);
                let gone = self.soc.culled.get(&k).copied().unwrap_or(0) as i32;
                let n = (r.int(q.herd.0, q.herd.1) - gone).max(0);
                for i in 0..n {
                    let at = mid + Vec3::new(r.range(-0.36, 0.36) * w as f32, 0.0, r.range(-0.36, 0.36) * d as f32);
                    let Some(at) = self.space.beside(&store, at, 3, |q| (q - at).length()) else { continue };
                    let id = self.spawn(*what, at, hash(self.soc.seed, &[t.place as i64, li as i64, i as i64, *what as i64]));
                    let owner = self.soc.lots.get(&k).map_or(0, |f| f.owner);
                    if let Some(b) = self.beast_mut(id) {
                        b.owner = owner;
                        b.home = mid;
                        b.pen = (w.min(d) as f32 * 0.42).max(4.0);
                    }
                    ids.push(id);
                }
            }
            if ids.is_empty() {
                // remember that there is nobody home, so as not to ask again at once
                ids.push(0);
            }
            self.pens.insert(k, ids);
        }
        // ---- a dog or a cat beside whoever keeps one
        let folk: Vec<(Id, Vec3)> = self.live.iter().flatten().map(|a| (a.id, a.pos)).collect();
        for (id, at) in folk {
            let h = hash01(self.soc.seed ^ 0xCA7, &[id as i64]);
            if h > 0.07 || within(&self.shuns, at.x, at.z) || self.herd.iter().any(|b| b.owner == id && b.pen < 0.0) || !self.soc.p(id).adult(&self.soc.clock) || self.soc.p(id).role == Role::Stock {
                continue;
            }
            let pet = self.spawn(if h < 0.045 { DOG } else { CAT }, at + Vec3::X * 0.6, hash(self.soc.seed, &[id as i64, 0xD06]));
            if let Some(b) = self.beast_mut(pet) {
                b.owner = id;
                b.pen = -1.0;
                b.urge = Urge::Heel(id);
            }
        }
    }

    /// Is it a place where no beast goes?
    pub(super) fn shunned(&self, x: f32, z: f32) -> bool {
        within(&self.shuns, x, z)
    }

    /// The top of the ground at a place, if a body could stand there.
    fn turf(&mut self, at: Vec3) -> Option<Vec3> {
        let store = self.store.clone();
        let s = self.space.spans(&store, at.x.floor() as i32 >> 5, at.z.floor() as i32 >> 5)?;
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let s = s.at(x, z).iter().filter(|s| s.clear >= 13 && s.flags & space::DEEP == 0 && !self.leafy(x, s.height(), z)).max_by(|a, b| a.height().total_cmp(&b.height()))?;
        Some(Vec3::new(at.x, s.height(), at.z))
    }
    /// Has nobody built here, neither a town nor the player?
    fn in_the_open(&self, at: Vec3) -> bool {
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        self.soc.land.lot_at(x, z).is_none() && !self.soc.is_yours(x, z)
    }
    /// Is it leaves that one would be standing on, or snow that lies on them? A bush is no ground for anything heavier than a cat.
    fn leafy(&self, x: i32, h: f32, z: i32) -> bool {
        use crate::world::block;
        let kind = |y: i32| self.store.get(x, y, z).map(|s| block::fast()[block::id(s) as usize].kind);
        let y = (h - 0.05).floor() as i32;
        kind(y).filter(|k| *k != block::Kind::Layer).or_else(|| kind(y - 1)) == Some(block::Kind::Leaves)
    }

    /// A step in the life of everything on four legs, or more, or none.
    pub fn roam(&mut self, dt: f32) {
        self.lay.left = 5;
        self.stock_t -= dt;
        if self.stock_t <= 0.0 {
            self.stock_t = 1.5;
            if self.you.here {
                self.lay.left = 24;
                self.stock();
            }
            self.breed();
        }
        self.raiders(dt);
        self.hearken();
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let mut sol = Solid::default();
        let now = self.soc.clock.t;
        for i in 0..self.herd.len() {
            let mut c = std::mem::replace(&mut self.herd[i], Creature::nothing());
            if c.kind().machine || c.hitch != 0 && c.alive() {
                self.engine(&mut c, i, dt, now, &mut r, &mut sol);
            } else {
                self.animal(&mut c, dt, now, &mut r, &mut sol);
            }
            self.herd[i] = c;
        }
    }

    /// A shot, a scream, a wall coming down: whatever has ears is off.
    fn hearken(&mut self) {
        for n in std::mem::take(&mut self.din) {
            let wide = n.loud * 1.25;
            for i in 0..self.herd.len() {
                let c = &self.herd[i];
                if c.id == 0 || c.id == n.by || !c.alive() || c.kind().machine || c.hitch != 0 || c.owner != 0 && c.pen < 0.0 || (c.pos - n.at).length() > wide || nature(c.kind).way == nature::Way::Fin {
                    continue;
                }
                let mut c = std::mem::replace(&mut self.herd[i], Creature::nothing());
                let near = 1.0 - (c.pos - n.at).length() / wide;
                if near > 0.12 || nature(c.kind).way == nature::Way::Wing {
                    self.startle(&mut c, n.at, 0.7 + near * 0.3);
                } else if c.alarm < 0.4 {
                    (c.urge, c.t, c.alarm) = (Urge::Alert(n.at), 0.0, 0.45);
                }
                self.herd[i] = c;
            }
        }
    }

    /// Iron, and whatever is between the shafts of a cart.
    fn engine(&mut self, c: &mut Creature, ix: usize, dt: f32, now: f64, r: &mut Reader, sol: &mut Solid) {
        let q = c.kind();
        c.t += dt;
        c.cool = (c.cool - dt).max(0.0);
        c.stun = (c.stun - dt).max(0.0);
        c.strike = (c.strike - dt * 3.0).max(0.0);
        let size = c.size(now);
        let tick = (self.time * 20.0) as u32 + ix as u32;
        let mut want = Vec3::ZERO;
        let mut speed = 0.0;
        if c.hitch != 0 && c.alive() {
            // between the shafts there is nowhere to go but where the cart goes
            let up = Vec3::Y * q.size[1] * size * if c.vel.length_squared() > 0.3 { 0.75 } else { 0.55 };
            c.look = c.pos + dir_of(c.yaw + (self.time * 0.31 + c.id as f32).sin() * 0.4) * 3.0 + up;
            c.urge = if c.vel.length_squared() > 0.3 { Urge::Roam } else { Urge::Graze };
            (c.doing, c.alarm, c.depth) = (Doing::Stand, 0.0, 0.0);
            if self.soc.fleet.get(c.hitch).is_none_or(|v| v.m.asleep) {
                c.vel = Vec3::ZERO;
            }
            return;
        }
        if c.alive() && c.stun <= 0.0 {
            if tick % 6 == 0 {
                self.instinct(c);
            }
            let mut rng = Rng::new(hash(c.id as u64, &[tick as i64]));
            let eye = c.pos + Vec3::Y * q.size[1] * size * 0.8;
            match c.urge {
                Urge::Scan => {
                    // the light goes back and forth along the street
                    let a = c.yaw + (self.time * 0.7 + c.id as f32).sin() * 0.9;
                    c.look = eye + dir_of(a) * 6.0 - Vec3::Y * 5.0;
                    if rng.chance(dt * 0.30) {
                        let a = rng.range(0.0, std::f32::consts::TAU);
                        c.goal = Some(c.home + Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.3, 1.0) * 26.0);
                    }
                    if let Some(to) = c.goal {
                        let d = to - c.pos;
                        if d.x.hypot(d.z) < 1.5 { c.goal = None } else { (want, speed) = (d, q.walk) }
                    }
                }
                Urge::Hunt(prey) => match self.target(prey) {
                    None => c.urge = Urge::Scan,
                    Some((at, vel, tall)) => {
                        let d = at + vel * 0.3 - c.pos;
                        let flat = d.x.hypot(d.z);
                        c.look = at + Vec3::Y * tall * 0.7;
                        if flat > 46.0 {
                            c.urge = Urge::Scan;
                        } else if flat > (q.reach + q.size[2] * 0.4 * size).max(0.9) {
                            let side = Vec3::new(-d.z, 0.0, d.x) * if c.id % 2 == 0 { 0.35 } else { -0.35 };
                            (want, speed) = (d + if q.herd.1 > 2 && flat > 5.0 { side } else { Vec3::ZERO }, q.run);
                        } else if c.cool <= 0.0 {
                            self.bite(c, prey, d.normalize_or_zero());
                        } else {
                            want = d;
                            speed = 0.02;
                        }
                    }
                },
                Urge::Haul => {
                    let d = c.home - c.pos;
                    c.look = eye + d.normalize_or_zero() * 5.0;
                    (want, speed) = (d, q.walk * 1.5);
                }
                Urge::Dead => {}
                _ => c.urge = Urge::Scan,
            }
        }
        // ---- not on top of one another
        if speed > 0.0 && c.alive() {
            let mut off = Vec3::ZERO;
            for o in self.herd.iter().filter(|o| o.id != c.id && o.id != 0 && o.alive()) {
                let d = c.pos - o.pos;
                let l = d.x.hypot(d.z);
                if l < q.size[2] * size * 1.1 && l > 0.01 {
                    off += Vec3::new(d.x, 0.0, d.z) / (l * l);
                }
            }
            let w = Vec3::new(want.x, 0.0, want.z).normalize_or_zero() + off * 0.8;
            want = Vec3::new(w.x, 0.0, w.z).normalize_or_zero();
        }
        // ---- feet
        let k = Bulk { r: (q.size[0] * 0.5 * size).clamp(0.12, 0.55), h: (q.size[1] * size).min(if q.size[1] > 3.0 { 1.9 } else { 9.0 }) };
        if q.fly > 0.0 && c.alive() {
            // over roofs and the tops of trees, and over those it is coming to as well: it does not climb as fast as a wood begins
            let g = [0.0f32, 1.5, 3.0].into_iter().filter_map(|s| r.top((c.pos.x + c.vel.x * s).floor() as i32, (c.pos.z + c.vel.z * s).floor() as i32)).max().map_or(c.pos.y - q.fly, |t| t as f32);
            let high = q.fly + (self.time * 0.9 + c.id as f32).sin() * 0.25;
            let up = ((g + high - c.pos.y) * 1.6).clamp(-4.0, 4.0);
            let v = want * speed;
            c.vel += (Vec3::new(v.x, up, v.z) - c.vel) * (dt * 3.0).min(1.0);
            c.pos += c.vel * dt;
        } else {
            let grip = if c.touch.ground { 9.0 } else { 1.5 };
            let v = want * speed * if c.stun > 0.0 { 0.0 } else { 1.0 };
            c.vel.x += (v.x - c.vel.x) * (dt * grip).min(1.0);
            c.vel.z += (v.z - c.vel.z) * (dt * grip).min(1.0);
            c.vel.y -= 20.0 * dt;
            if c.touch.water > 0.4 {
                c.vel.y += 26.0 * dt;
                c.vel.y *= 0.9;
            }
            // over a wall or up a bank rather than along it for ever
            if c.touch.wall.length_squared() > 0.1 && c.touch.ground && speed > 0.1 {
                c.vel.y = if q.size[1] > 0.7 { 7.2 } else { 6.0 };
            }
            let m = Vec3::splat(k.r + 0.4) + c.vel.abs() * dt;
            let spans = self.space.spans(&self.store.clone(), c.pos.x.floor() as i32 >> 5, c.pos.z.floor() as i32 >> 5);
            sol.gather(r, spans.as_ref(), c.pos - m, c.pos + m + Vec3::Y * k.h);
            c.touch = space::slide(sol, r, &mut c.pos, &mut c.vel, k, dt, if q.size[1] > 3.0 { 1.6 } else { 0.62 });
        }
        if want.length_squared() > 0.01 {
            let t = wrap(yaw_of(want) - c.yaw);
            c.yaw = wrap(c.yaw + t * (dt * if speed > q.walk * 1.2 { 7.0 } else { 3.5 }).min(1.0));
        }
        // ---- what is held goes along
        if c.grab != 0 {
            let at = c.pos + Vec3::Y * (q.size[1] * 0.42) + dir_of(c.yaw) * 1.0;
            let away = self.soc.land.town_at(c.pos.x as i32, c.pos.z as i32).is_none();
            let who = c.grab;
            if who == PLAYER {
                self.events.push(Event::Carried { at });
                // it counts what moves
                if self.keep.still > 5.0 && self.rng.chance(dt * 0.22) {
                    (c.grab, c.urge, c.stun, c.t) = (0, Urge::Scan, 1.5, 0.0);
                    (self.keep.still, self.keep.spared) = (0.0, 40.0);
                    self.toast(Tone::Omen, "It has lost count of you. It sets you down.");
                }
            } else if let Some(a) = self.get_mut(who) {
                a.pos = at;
                a.vel = Vec3::ZERO;
            } else {
                c.grab = 0;
            }
            // (one of those who were made is weighed on the way, and there is nothing in there that it came for: `beheld`)
            if c.grab != 0 && c.urge == Urge::Haul && self.finds_no_flesh(who, c.id, c.t) {
                (c.grab, c.urge, c.stun, c.t) = (0, Urge::Scan, 1.5, 0.0);
                self.let_fall(who, c.id, dir_of(c.yaw));
            }
            let gone = c.urge == Urge::Haul && ((c.home - c.pos).length() < 6.0 || away && c.t > 25.0);
            if gone && c.grab != 0 {
                c.grab = 0;
                self.carried_off(who);
                c.urge = Urge::Scan;
            }
        }
        // a voice now and then
        if c.alive() && !q.call.is_empty() && hash01(c.id as u64, &[tick as i64, 7]) < dt * if matches!(c.urge, Urge::Hunt(_)) { 0.5 } else { 0.035 } {
            self.events.push(Event::Sound { name: q.call, at: c.pos + Vec3::Y * q.size[1] * 0.8, loud: 0.8 });
        }
    }

    /// Where something is, how it is moving and how tall it stands: person or beast.
    fn target(&self, id: Id) -> Option<(Vec3, Vec3, f32)> {
        if is_beast(id) {
            return self.beast(id).filter(|c| c.alive()).map(|c| (c.pos, c.vel, c.kind().size[1]));
        }
        if id == PLAYER {
            return (self.you.here && self.soc.p(PLAYER).alive()).then_some((self.you.pos, self.you.vel, self.you.tall));
        }
        self.get(id).filter(|_| self.soc.p(id).alive()).map(|a| (a.pos, a.vel, a.tall))
    }

    /// What a machine notices, and what that sets it on.
    fn instinct(&mut self, c: &mut Creature) {
        let q = c.kind();
        if matches!(c.urge, Urge::Haul | Urge::Driven(_)) {
            return;
        }
        let me = c.pos;
        let mut prey: Option<(f32, Id)> = None;
        for s in self.near(me, 38.0).filter(|s| s.id != c.id && matches!(s.kind, Being::Person | Being::You) && !s.head) {
            let d = (s.pos - me).length();
            // stillness, and going low, are both a kind of invisibility
            let hid = if s.sneak { 0.45 } else { 1.0 } * if s.vel.length() < 0.2 { 0.6 } else { 1.0 };
            // it takes nobody under age, nobody who is expecting a child, and nobody behind a wall
            let fit = !s.down && (if s.id == PLAYER { self.keep.spared <= 0.0 && !self.creative } else { self.soc.p(s.id).adult(&self.soc.clock) && self.soc.p(s.id).expecting.is_none() }) && self.soc.p(s.id).role != Role::Stock;
            let v = d / hid / if s.foe != 0 { 1.6 } else { 1.0 };
            if fit && v < 34.0 && (d < 9.0 || self.outside(s.pos)) && prey.is_none_or(|p| v < p.0) {
                prey = Some((v, s.id));
            }
        }
        if q.kind_is(COUNTER) {
            // it does not touch anybody. It counts, and tells the others.
            if let Some((_, id)) = prey {
                if let Some((at, ..)) = self.target(id) {
                    c.goal = Some(at);
                    c.look = at + Vec3::Y;
                    if c.cool <= 0.0 {
                        c.cool = 6.0;
                        self.events.push(Event::Sound { name: "servo", at: c.pos, loud: 0.9 });
                        for o in self.herd.iter_mut().filter(|o| o.id != 0 && o.kind().machine && o.kind != COUNTER && o.grab == 0 && (o.pos - at).length() < 80.0 && !matches!(o.urge, Urge::Dead | Urge::Haul)) {
                            o.urge = Urge::Hunt(id);
                            o.t = 0.0;
                        }
                    }
                }
            }
            return;
        }
        if let Urge::Hunt(h) = c.urge {
            if self.target(h).is_some() {
                return;
            }
        }
        if let Some((_, id)) = prey {
            c.t = 0.0;
            c.urge = Urge::Hunt(id);
        }
    }
    fn outside(&self, at: Vec3) -> bool {
        self.store.light(at.x.floor() as i32, (at.y + 1.0) as i32, at.z.floor() as i32) >> 12 > 9
    }

    /// Teeth, tusks, or something that was once a farm implement.
    fn bite(&mut self, c: &mut Creature, prey: Id, dir: Vec3) {
        let q = c.kind();
        if !is_beast(prey) && prey != PLAYER && !self.soc.p(prey).adult(&self.soc.clock) {
            // nobody under age, whoever sent it: it thinks better of it, and goes
            (c.urge, c.t, c.pant, c.goal) = (if q.machine { Urge::Scan } else { Urge::Rest }, 0.0, 30.0, Some(c.pos - dir * 16.0));
            return;
        }
        c.strike = 1.0;
        c.cool = if q.machine { 1.5 } else { 1.1 };
        self.events.push(Event::Sound { name: if q.machine { "slash" } else { "flesh" }, at: c.pos + Vec3::Y * q.size[1] * 0.6, loud: 0.8 });
        let n = nature(c.kind);
        if is_beast(prey) {
            let dead = self.hurt_beast(prey, c.id, q.harm * c.size(self.soc.clock.t).max(0.5), dir);
            if n.eats & nature::BLOOD != 0 {
                c.fed = (c.fed + 0.25).min(1.0);
            }
            if dead {
                (c.urge, c.t, c.chase) = (if n.meat() || n.eats & nature::CARRION != 0 { Urge::Feed(prey) } else { Urge::Graze }, 0.0, 0.0);
                if let Some(o) = self.beast(prey).filter(|o| nature(o.kind).mass < n.mass * 0.16) {
                    // down in one, or carried off
                    let (at, id) = (o.pos, o.id);
                    c.fed = (c.fed + 0.45).min(1.0);
                    c.urge = Urge::Rest;
                    if let Some(o) = self.beast_mut(id) {
                        o.left = 0.0;
                    }
                    self.events.push(Event::Sound { name: "crunch", at, loud: 0.4 });
                }
            }
            return;
        }
        if q.kind_is(SHEPHERD) && c.grab == 0 {
            // it did not come to hurt anybody. (And whom it does not take, it does not take for having been hit either)
            let q = self.soc.p(prey);
            let fit = q.adult(&self.soc.clock) && (prey == PLAYER || q.expecting.is_none());
            if fit && self.rng.chance(0.55) {
                self.take_hold(c, prey);
                return;
            }
        }
        let arm = Arm { how: if q.machine { How::Edge } else { How::Point }, damage: q.harm, reach: q.reach, pace: 1.0, noise: 6.0, ..Arm::BARE };
        let h = (q.size[1] * 0.6 / self.target(prey).map_or(1.7, |t| t.2)).clamp(0.12, 0.9);
        let side = self.rng.range(-0.7, 0.7);
        self.wound(prey, c.id, h, side, &arm, 1.0, dir);
        if !q.machine {
            self.bitten(prey, c.kind);
        }
        if n.venom > 0.0 && !q.machine {
            let b = &mut self.soc.p_mut(prey).body;
            b.toxin = (b.toxin + n.venom).min(1.6);
            if prey == PLAYER {
                self.toast(Tone::Harm, format!("The bite of the {} burns.", q.name));
            }
        }
        if n.eats & nature::BLOOD != 0 && !q.machine {
            c.fed = (c.fed + 0.22).min(1.0);
            if c.fed > 0.95 {
                // it has what it came for
                (c.urge, c.t, c.pant) = (Urge::Flee(c.pos + dir * 2.0), 0.0, 60.0);
            }
        }
        if !self.soc.p(prey).alive() || !self.soc.p(prey).body.conscious() {
            // nobody is eaten where anybody can see it: it goes off, and is not hungry any more
            c.fed = 1.0;
            c.t = 0.0;
            c.urge = if q.machine { Urge::Scan } else { Urge::Graze };
            c.pant = 40.0;
        }
    }

    fn take_hold(&mut self, c: &mut Creature, who: Id) {
        c.grab = who;
        self.pluck(who);
        c.urge = Urge::Haul;
        c.t = 0.0;
        self.events.push(Event::Sound { name: "groan", at: c.pos + Vec3::Y * 3.0, loud: 1.0 });
        if who == PLAYER {
            self.toast(Tone::Harm, "It has you. Fight it, or be very still.");
            return;
        }
        if let Some(a) = self.get_mut(who) {
            a.halt();
            a.plan.clear();
            a.chat = None;
            a.bound = Bound::Hung;
            a.stance = crate::anim::Stance::Hang;
            a.feel("fear", 1.0);
            a.react = React::None;
        }
        self.events.push(Event::Sound { name: "scream", at: c.pos + Vec3::Y * 2.0, loud: 1.0 });
        self.noises.push(Noise { at: c.pos, loud: 34.0, by: c.id, dire: true, plea: Plea::None });
    }

    /// Gone over the hill with it.
    fn carried_off(&mut self, who: Id) {
        let at = self.you.pos;
        let places = &self.soc.land.history.places;
        let Some(works) = places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).min_by_key(|p| ((p.x as f32 - at.x).hypot(p.z as f32 - at.z)) as i32).map(|p| p.id) else { return };
        if who == PLAYER {
            self.events.push(Event::Taken { works });
            return;
        }
        if self.soc.p(who).made() {
            // (it has got as far as this with it, and it has no use for it here either)
            self.let_fall(who, 0, Vec3::X);
            return;
        }
        self.soc.live.remove(&who);
        if let Some(i) = self.at.remove(&who) {
            self.live[i] = None;
        }
        self.soc.seize(who, works);
        let name = self.soc.p(who).name();
        self.toast(Tone::Harm, format!("{name} has been taken."));
    }

    /// Current that was made for hides: it hurts, and it says which way to go. The rest of them take the hint.
    /// True if that is all that comes of it.
    pub(super) fn goad(&mut self, id: Id, by: Id, arm: &Arm, dir: Vec3) -> bool {
        if arm.how != How::Shock || !matches!(arm.class(), Some(Class::Stick | Class::Prod | Class::Baton)) {
            return false;
        }
        let Some((q, pos, hitch, owner)) = self.beast(id).filter(|c| c.alive()).map(|c| (c.kind(), c.pos, c.hitch, c.owner)) else { return false };
        if q.machine {
            // whatever one of them has hold of, it lets go of
            let held = self.beast_mut(id).map_or(0, |c| std::mem::take(&mut c.grab));
            if held != 0 {
                self.unhand(held);
            }
            return false;
        }
        if q.bold > 0.3 && owner == 0 {
            return false;
        }
        let way = Vec3::new(dir.x, 0.0, dir.z).normalize_or(Vec3::NEG_Z);
        let at = pos + Vec3::Y * q.size[1] * 0.55;
        // (one that has got out of where it is kept, and is sent that way, is sent home: that is settled here, and not by where it stands when it has
        // run itself out)
        let sent = |c: &Creature| {
            let to = Vec3::new(c.home.x - c.pos.x, 0.0, c.home.z - c.pos.z);
            (c.pen > 0.0 && c.owner != PLAYER && to.length() > c.pen * 0.7 && to.dot(way) > 0.0).then_some(c.home)
        };
        let back = self.beast(id).is_some_and(|c| sent(c).is_some());
        if let Some(c) = self.beast_mut(id) {
            c.hp = (c.hp - 0.8).max(1.0);
            c.trust = (c.trust - 0.03).max(0.0);
            (c.stun, c.t, c.goal) = (0.22, 0.0, None);
            c.vel.y = 2.6;
            if hitch != 0 {
                // between the shafts it can only pull
                c.vel += way * 1.5;
            } else {
                (c.urge, c.goal) = (Urge::Driven(way), sent(c));
            }
        }
        if !q.call.is_empty() {
            self.events.push(Event::Sound { name: q.call, at, loud: 1.0 });
        }
        let k = self.beast(id).map_or(0, |c| c.kind);
        for c in &mut self.herd {
            let d = (c.pos - pos).length();
            // (whoever keeps them, or sends one of them home, wants those that are where they belong to stay there)
            if c.id != id && c.kind == k && c.alive() && c.hitch == 0 && d < 9.0 && (by == PLAYER && !back || c.pen <= 0.0 || sent(c).is_some()) {
                // (one after another, as such news travels)
                c.urge = Urge::Driven(glam::Quat::from_rotation_y((c.id as f32 * 2.1).sin() * 0.3) * way);
                (c.t, c.goal) = (-0.12 * d, sent(c));
            }
        }
        if by > 0 && !is_beast(by) {
            self.soc.p_mut(by).practise(Skill::Animals, 0.3);
        }
        if by == PLAYER && self.tells(id, by, 0.3) {
            let n = self.called(id).0;
            self.toast(Tone::Harm, format!("You goad {n}."));
        }
        true
    }

    /// Harm done to something that is not a person. True if that was the end of it.
    pub fn hurt_beast(&mut self, id: Id, by: Id, harm: f32, dir: Vec3) -> bool {
        let Some(i) = self.herd.iter().position(|c| c.id == id) else { return false };
        let c = &mut self.herd[i];
        if !c.alive() {
            return false;
        }
        let q = c.kind();
        c.hp -= harm;
        c.vel += dir * (harm * 1.4 / q.hp.sqrt()).min(5.0);
        if !q.machine {
            c.alarm = 1.0;
            c.perch = false;
            if harm > q.hp * 0.16 && c.limp == 0 && c.hp < q.hp * 0.7 && nature(c.kind).way == nature::Way::Foot {
                // it goes on three legs from here
                c.limp = 1 + (hash01(id as u64, &[(c.t * 10.0) as i64, 88]) * 4.0) as u8;
            }
        }
        let at = c.pos + Vec3::Y * q.size[1] * 0.55;
        self.events.push(if q.machine { Event::Spark { at } } else { Event::Blood { at, dir, amount: (harm / 40.0).min(1.0) } });
        let mut dropped = 0;
        if by == PLAYER && self.tells(id, by, 0.3) {
            let n = self.called(id).0;
            self.toast(Tone::Harm, format!("You hit {n}."));
        }
        let c = &mut self.herd[i];
        // enough of that and it lets go
        if c.grab != 0 && (harm > 30.0 || c.hp < q.hp * 0.55) {
            dropped = std::mem::take(&mut c.grab);
            c.urge = Urge::Hunt(by);
            c.stun = 1.5;
        }
        let dead = c.hp <= 0.0;
        if dead {
            dropped = dropped.max(std::mem::take(&mut c.grab));
            c.urge = Urge::Dead;
            c.t = 0.0;
        } else if by != 0 && c.owner != by {
            c.trust = 0.0;
            c.t = 0.0;
            c.chase = 0.0;
            let n = nature(c.kind);
            let fights = q.machine || q.bold > 0.3 && (c.hp > q.hp * 0.45 || q.bold > 0.85) && q.harm > 0.0;
            c.from = c.pos - dir * 3.0;
            c.urge = if fights { Urge::Hunt(by) } else { Urge::Flee(c.from) };
            if n.way == nature::Way::Wing && c.kind != HEN && !fights {
                c.air = true;
            }
            if !q.machine && !q.call.is_empty() && c.mute <= 0.0 {
                (c.mute, c.voice) = (1.2, 1.0);
                self.events.push(Event::Sound { name: q.call, at, loud: 0.9 });
            }
        }
        let (owner, pen, pos) = (c.owner, c.pen, c.pos);
        if dropped != 0 {
            self.unhand(dropped);
        }
        if dead {
            if by == PLAYER {
                *self.soc.kills.entry(self.herd[i].kind).or_insert(0) += 1;
            }
            self.events.push(Event::Sound { name: if q.machine { "metal" } else { "thud" }, at, loud: if q.size[1] > 0.6 { 1.0 } else { 0.4 } });
            if !q.machine && owner == 0 {
                // one fewer of them in this valley
                let land = self.soc.land.clone();
                self.soc.wild.count(&land.map, self.herd[i].kind, pos.x, pos.z, -1.0);
                if by > PLAYER && !is_beast(by) {
                    // whoever brought it down has the best of it home before the crows come
                    for (item, n) in q.drops {
                        let _ = self.soc.p_mut(by).bag.add(Stack::new(*item, *n as u16));
                    }
                    self.herd[i].left = 0.4;
                }
            }
            if q.machine {
                for (item, n) in q.drops {
                    let v = Vec3::new(self.rng.range(-2.0, 2.0), 4.0, self.rng.range(-2.0, 2.0));
                    self.drop_at(Stack::new(*item, *n as u16), at, v);
                }
                if by == PLAYER {
                    let town = self.soc.land.town_at(pos.x as i32, pos.z as i32).map_or(0, |t| t.place);
                    let seen: Vec<Id> = self.live.iter().flatten().map(|a| a.id).collect();
                    self.soc.deed(Deed::Won, PLAYER, 0, town, None, format!("a {}", q.name));
                    for w in seen {
                        let now = self.soc.clock.t;
                        self.soc.hear(w, &Memory { when: now, act: Deed::Saved, by: PLAYER, to: w, place: town, feel: 0.6, sure: 1.0, from: 0, note: String::new() }, PLAYER);
                    }
                }
            }
            if owner > PLAYER && by == PLAYER {
                self.caught(owner, 12.0);
            }
            if pen > 0.0 {
                if let Some(k) = self.pens.iter().find(|(_, v)| v.contains(&id)).map(|(k, _)| *k) {
                    *self.soc.culled.entry(k).or_insert(0) += 1;
                }
            }
        }
        dead
    }
    /// Whatever has hold of somebody opens its hand, and has forgotten what it wanted.
    pub(super) fn wrest(&mut self, who: Id) {
        let mut held = false;
        for c in self.herd.iter_mut().filter(|c| c.grab == who && who != 0) {
            (c.grab, c.urge, c.stun, c.t, held) = (0, Urge::Scan, 1.5, 0.0, true);
        }
        if held && who != PLAYER {
            self.unhand(who);
        }
    }
    fn unhand(&mut self, who: Id) {
        if let Some(a) = self.get_mut(who) {
            a.bound = Bound::Free;
            a.stance = crate::anim::Stance::Stand;
            a.react = React::Flee { from: a.pos, t: 14.0 };
        }
    }
    /// The player struggles in something's grip. True once they are free.
    pub fn struggle(&mut self, force: f32) -> bool {
        // (one of those from the nest has one by the arm)
        if self.gripped.is_some() { return self.tear_loose(); }
        let Some(i) = self.herd.iter().position(|c| c.grab == PLAYER) else { return true };
        let id = self.herd[i].id;
        self.keep.still = 0.0;
        if self.rng.chance(force) {
            self.herd[i].grab = 0;
            self.herd[i].stun = 2.5;
            self.herd[i].urge = Urge::Hunt(PLAYER);
            return true;
        }
        self.hurt_beast(id, PLAYER, 0.5, Vec3::Y);
        false
    }

    // ------------------------------------------------------------- the night shift

    /// Now and then they come. More often to places that have been counted lately.
    fn raiders(&mut self, dt: f32) {
        self.raid_t -= dt;
        if self.raid_t > 0.0 {
            return;
        }
        self.raid_t = 20.0;
        let h = self.soc.clock.hour();
        if !(21.0..24.0).contains(&h) && !(0.0..4.5).contains(&h) || !self.looked_at() || self.herd.iter().any(|c| c.kind == SHEPHERD && c.alive()) {
            return;
        }
        let c = self.you.pos;
        let land = self.soc.land.clone();
        let near = land.history.places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).map(|p| (p.x as f32 - c.x).hypot(p.z as f32 - c.z)).fold(1e9, f32::min);
        // nearer the works, worse the nights
        let odds = (0.05 * (1.0 - near / 3200.0)).clamp(0.006, 0.05);
        if self.rng.chance(odds) && self.send_raid(c) > 0 {
            self.forebode();
        }
    }

    /// They come out of the dark from whichever way the works lie.
    pub fn send_raid(&mut self, c: Vec3) -> usize {
        let land = self.soc.land.clone();
        let Some(w) = land.history.places.iter().filter(|p| p.kind == Size::Works && p.ended.is_none()).min_by_key(|p| ((p.x as f32 - c.x).hypot(p.z as f32 - c.z)) as i32) else { return 0 };
        let dir = Vec3::new(w.x as f32 - c.x, 0.0, w.z as f32 - c.z).normalize_or(Vec3::X);
        let store = self.store.clone();
        let mut r = Reader::new(&store);
        let mut n = 0;
        for (i, k) in [COUNTER, SHEPHERD, HOUND, HOUND].into_iter().enumerate() {
            let side = Vec3::new(-dir.z, 0.0, dir.x) * (i as f32 * 7.0 - 10.0);
            // (not on anybody's roof, unless there is nothing else: the top of a house is ground to `turf`)
            let mut spot = None;
            for far in [74.0, 60.0, 48.0, 36.0] {
                let Some(at) = self.turf(c + dir * far + side) else { continue };
                if self.in_the_open(at) {
                    spot = Some(at);
                    break;
                }
                spot = spot.or(Some(at));
            }
            let Some(mut at) = spot else { continue };
            if kind(k).fly > 0.0 {
                // (over the wood, and not up through it)
                at.y = r.top(at.x.floor() as i32, at.z.floor() as i32).map_or(at.y, |t| t as f32) + kind(k).fly;
            }
            let seed = self.rng.next_u64();
            let id = self.spawn(k, at, seed);
            if let Some(b) = self.beast_mut(id) {
                b.home = c + dir * 170.0;
                b.goal = Some(c + side);
                b.pack = 0x4AD;
            }
            n += 1;
        }
        // nobody is told. If there is to be a bell, somebody has to see them, and run
        n
    }

    // ------------------------------------------------------------- husbandry, the old kind

    /// Those of a kind that are well fed and left together have young that take after both: the kept ones
    /// whenever they like, the wild ones when it is time.
    fn breed(&mut self) {
        let now = self.soc.clock.t;
        let season = self.soc.clock.season();
        let hours = 1.5 * self.soc.pace / 60.0;
        let mut born = vec![];
        for i in 0..self.herd.len() {
            let c = &self.herd[i];
            if !c.alive() || c.kind().machine || c.grown(now) < 0.95 || c.id == 0 {
                continue;
            }
            let n = nature(c.kind);
            if matches!(n.way, nature::Way::Cloud | nature::Way::Fin) {
                continue;
            }
            if let Some((due, father)) = &c.young {
                if now >= *due {
                    let mut r = self.rng.fork("litter");
                    let many = if c.owner != 0 { 1 } else { r.int(n.litter.0 as i32, (n.litter.1 as i32).min(3)) };
                    for _ in 0..many {
                        born.push((c.kind, c.pos, Genome::cross(&BEAST, &c.genes, father, &mut r), c.owner, c.pack, c.home, c.pen, i, c.id));
                    }
                }
                continue;
            }
            let rut = n.rut < 0.0 || { let d = (season - n.rut).rem_euclid(4.0); d.min(4.0 - d) < 0.4 };
            if c.genes.male || c.fed < 0.6 || !rut {
                continue;
            }
            let crowd = self.herd.iter().filter(|o| o.kind == c.kind && o.alive() && (o.pos - c.pos).length() < 16.0).count();
            let mate = self.herd.iter().find(|o| o.kind == c.kind && o.genes.male && o.alive() && o.fed > 0.5 && o.grown(now) > 0.95 && (o.pos - c.pos).length() < 9.0).map(|o| o.genes.clone());
            if let Some(m) = mate.filter(|_| crowd < if c.owner != 0 { 9 } else { 14 } && self.rng.chance(hours * if c.owner != 0 { 0.05 } else { 0.12 })) {
                self.herd[i].young = Some((now + DAY * n.carry as f64, m));
            }
        }
        let land = self.soc.land.clone();
        for (k, pos, genes, owner, pack, home, pen, i, mother) in born {
            self.herd[i].young = None;
            let id = self.spawn(k, pos, 0);
            if let Some(b) = self.beast_mut(id) {
                (b.genes, b.owner, b.pack, b.home, b.pen, b.born, b.coat, b.mother) = (genes, owner, pack, home, pen, now, None, mother);
                b.urge = Urge::Follow(mother);
            }
            if owner == 0 {
                self.soc.wild.count(&land.map, k, pos.x, pos.z, 1.0);
            }
            if owner == PLAYER {
                self.toast(Tone::Gift, format!("There is a new {}.", kind(k).name));
            }
        }
    }

    /// Offer food. Says how it was taken.
    pub fn feed(&mut self, id: Id, item: u16) -> Option<String> {
        let What::Food { food, .. } = def(item).kind else { return None };
        let c = self.beast_mut(id).filter(|c| c.alive() && !c.kind().machine)?;
        let meat = item == goods(p::MEAT) || item == goods(p::FISH) || item == goods(p::HAM);
        let likes = match c.kind().diet { Diet::Grass => !meat, Diet::Meat => meat, _ => true };
        let name = c.kind().name;
        let n = nature(c.kind);
        if n.tame <= 0.0 {
            return Some(format!("The {name} takes no notice of it. You are the one it is looking at."));
        }
        if !likes {
            return Some(format!("The {name} sniffs at it and turns away."));
        }
        let tame = c.coat().tame;
        c.fed = (c.fed + food * 2.0 + 0.2).min(1.0);
        // some can be had for an apple, and some for a winter of apples
        c.trust = (c.trust + (0.12 + 0.22 * tame) * (n.tame * 1.6).min(1.0)).min(1.0);
        c.hp = (c.hp + c.kind().hp * 0.1).min(c.kind().hp);
        c.alarm = 0.0;
        if c.trust > 0.6 && n.tame < 0.12 {
            c.urge = Urge::Graze;
            return Some(format!("The {name} eats, and lets you live. More than that it will never do."));
        }
        if c.trust > 0.6 && c.owner == 0 {
            c.owner = PLAYER;
            if c.pen == 0.0 {
                // a pet, and not cattle: it has nowhere of its own to be
                c.pen = -1.0;
            }
            c.urge = Urge::Heel(PLAYER);
            c.t = 0.0;
            return Some(format!("The {name} has decided you are its person."));
        }
        c.urge = Urge::Graze;
        Some(format!("The {name} eats out of your hand."))
    }

    /// What a live animal gives, or a dead one leaves.
    pub fn gather_from(&mut self, id: Id) -> Option<String> {
        let now = self.soc.clock.t;
        let c = self.beast_mut(id)?;
        let q = c.kind();
        let coat = c.coat();
        if !c.alive() {
            // what the others have left of it: the flesh goes first, and the bones last
            let (k, left, male) = (0.25 + 0.75 * c.grown(now), c.left, c.genes.male);
            let horned = nature(c.kind).horn(&c.genes, c.grown(now));
            let i = self.herd.iter().position(|c| c.id == id)?;
            let at = self.herd[i].pos;
            self.herd.remove(i);
            let mut got = 0;
            for (item, n) in q.drops {
                let keeps = matches!(*item, BONE | ANTLER | HORN | IVORY | CLAW | CARAPACE | IRON_PLATE | SCRAP | NAILS | QUILL);
                let share = if matches!(*item, ANTLER | HORN | IVORY) { horned } else if keeps { 1.0 } else if left < 0.08 { 0.0 } else { left.sqrt() };
                let n = (*n as f32 * k * share).round() as u16;
                if n > 0 {
                    self.give(Stack::new(*item, n));
                    got += n;
                }
            }
            let _ = male;
            self.me().practise(Skill::Animals, 0.5);
            self.events.push(Event::Sound { name: "knife", at, loud: 0.6 });
            return Some(if got == 0 { format!("There is nothing left on the {} worth having.", q.name) } else { format!("You take what the {} has left.", q.name) });
        }
        if c.cool > 0.0 {
            return None;
        }
        let kind = c.kind;
        let what = match kind {
            COW | GOAT | CAMEL | REINDEER | BUFFALO | TARPAN if !c.genes.male => (MILK, (2.0 * coat.milk).round() as u16),
            SHEEP => (WOOL, (3.0 * coat.wool).round() as u16),
            HEN | DUCK | GOOSE | GROUSE if !c.genes.male => (EGG, (1.6 * coat.egg).round() as u16),
            _ => return Some(format!("The {} looks back at you.", q.name)),
        };
        if c.fed < 0.35 {
            return Some("It is too thin to give anything.".into());
        }
        c.cool = 500.0;
        c.fed -= 0.25;
        self.give(Stack::new(what.0, what.1.max(1)));
        self.me().practise(Skill::Animals, 0.4);
        Some(format!("{} {}.", what.1.max(1), def(what.0).name))
    }

    pub fn shapes(&mut self) -> Vec<Shape> {
        let now = self.soc.clock.t;
        self.herd
            .iter_mut()
            .filter(|c| !c.gone)
            .map(|c| {
                let (size, coat) = (c.size(now), c.coat());
                let n = nature(c.kind);
                let age = c.grown(now);
                let dead = !c.alive();
                let winter = self.soc.clock.season() > 2.6 && self.soc.clock.season() < 3.75;
                let hide = crate::world::fauna::Look {
                    male: c.genes.male, age: if age < 0.80 { 0 } else if self.soc.clock.since(c.born) > n.span as f64 * 0.62 { 2 } else { 1 }, winter, seed: (c.genes.dev >> 11) as u32,
                    eaten: if !dead || n.mass < 4.0 { 0 } else if c.left > 0.90 { 0 } else if c.left > 0.66 { 1 } else if c.left > 0.40 { 2 } else if c.left > 0.12 { 3 } else { 4 },
                };
                Shape {
                    id: c.id, kind: c.kind, pos: c.pos, yaw: c.yaw, vel: c.vel, look: c.look, size, coat, hide, urge: c.urge, doing: if dead { Doing::Dead } else { c.doing }, strike: c.strike, stun: c.stun, hp: (c.hp / c.kind().hp).clamp(0.0, 1.0), grab: c.grab, age,
                    alarm: c.alarm, limp: c.limp, water: c.depth, air: c.air, perch: c.perch, voice: c.voice, horn: n.horn(&c.genes, age), full: c.fed,
                }
            })
            .collect()
    }
    /// How animals look to everything else on the stage.
    pub(super) fn shade_beasts(&mut self) {
        let now = self.soc.clock.t;
        for c in &self.herd {
            let q = c.kind();
            // (nobody takes aim at a butterfly)
            if c.gone || matches!(c.kind, BUTTERFLY | FIREFLY | MOTH) {
                continue;
            }
            let size = c.stature(now);
            self.shades.push(Shade {
                worn: Default::default(),
                id: c.id, pos: c.pos, vel: c.vel, yaw: c.yaw, eye: c.pos + Vec3::Y * q.size[1] * size * 0.85, tall: q.size[1] * size, brow: 0.85, stance: crate::anim::Stance::Stand, drawn: false, sneak: false, hurt: 0.0, blood: 0.0, bare: 0.0, foe: 0,
                down: !c.alive(), lit: 1.0, kind: if q.machine { Being::Machine } else { Being::Beast }, wide: q.size[0].max(q.size[2] * 0.6) * 0.5 * size, arm: None, head: false, kept: false, made: None,
            });
        }
    }
}
impl Kind {
    fn kind_is(&self, k: u8) -> bool {
        std::ptr::eq(self, kind(k))
    }
}

/// Is a place in one of these, from corner to corner?
fn within(v: &[[i32; 4]], x: f32, z: f32) -> bool {
    v.iter().any(|r| x >= r[0] as f32 && z >= r[1] as f32 && x < r[2] as f32 && z < r[3] as f32)
}

#[cfg(test)]
mod tests {
    use super::super::society::tests::world;
    use super::*;
    use crate::world::chunk::{Column, Store};

    use crate::world::block::{self, GRASS, LEAVES_SPRUCE, SNOW_LAYER, SPRUCE_LOG};

    fn field() -> Arc<Store> {
        let s = Store::default();
        for z in -3..=3 {
            for x in -3..=3 {
                let mut c = Column::empty(x, z);
                for i in 0..1024 {
                    c.set(i & 31, 63, i >> 5, GRASS);
                }
                c.rebuild_top();
                s.insert(c);
            }
        }
        Arc::new(s)
    }
    /// The same with a wood on a quarter of it: a trunk every six metres, over them one roof of needles, and snow on most of that.
    fn spruces() -> Arc<Store> {
        let s = field();
        for k in 0..16 {
            let c = s.col(k % 4, k / 4).expect("ground");
            let mut c = c.write();
            for i in 0..1024 {
                let (x, z) = (i & 31, i >> 5);
                let (wx, wz) = (c.cx * 32 + x, c.cz * 32 + z);
                for y in 64..74 {
                    if y >= 70 {
                        c.set(x, y, z, LEAVES_SPRUCE);
                    } else if wx % 6 == 3 && wz % 6 == 3 {
                        c.set(x, y, z, SPRUCE_LOG);
                    }
                }
                if (wx + wz) % 4 != 0 {
                    c.set(x, 74, z, block::st(SNOW_LAYER, ((wx + wz) % 3) as u16));
                }
            }
            c.rebuild_top();
        }
        s
    }
    fn step(st: &mut Stage, n: i32) {
        for _ in 0..n {
            st.time += 0.05;
            st.sit_in(0.05);
        }
    }

    /// A farmhouse that goes by another number, because somebody bakes in it now, has the hens and the dog it had, and not as many again.
    #[test]
    fn a_yard_is_stocked_once() {
        use crate::civ::plan::room_for;
        use crate::world::gen::Generator;
        let mut st = Stage::new(world(5), Default::default());
        let land = st.soc.land.clone();
        let gen = Generator { map: land.map.clone(), over: Some(land.clone()) };
        let farms: Vec<(u16, u16)> = land.towns.iter().filter(|t| t.culture < 9).flat_map(|t| t.lots.iter().enumerate().filter(|(i, l)| l.order.arch == FARMHOUSE && land.stands((t.place, *i as u16))).map(|(i, _)| (t.place, i as u16))).take(30).collect();
        let (l, mid, had) = farms
            .into_iter()
            .find_map(|l| {
                let lot = &land.towns[l.0 as usize].lots[l.1 as usize];
                room_for(&lot.order, block::ST_OVEN)?;
                let (w, d) = lot.stand.span();
                let mid = Vec3::new(lot.stand.x as f32 + w as f32 * 0.5, lot.stand.y as f32 + 1.0, lot.stand.z as f32 + d as f32 * 0.5);
                for cz in (mid.z as i32 >> 5) - 1..=(mid.z as i32 >> 5) + 1 {
                    for cx in (mid.x as i32 >> 5) - 1..=(mid.x as i32 >> 5) + 1 {
                        st.store.insert(gen.column(cx, cz));
                    }
                }
                st.you.pos = mid;
                st.herd.clear();
                st.pens.clear();
                st.stock();
                st.pens.get(&l).filter(|v| v.len() > 2).map(|v| (l, mid, v.clone()))
            })
            .expect("a farm with hens");
        st.soc.culled.insert(l, 1);
        let new = st.fit_out(l, block::ST_OVEN).expect("there is room for it");
        assert!(new != l && !land.stands(l) && land.stands(new));
        st.stock();
        assert_eq!((st.pens.get(&new), st.pens.contains_key(&l)), (Some(&had), false));
        let kept = st.herd.iter().filter(|b| matches!(b.kind, HEN | DOG) && b.pen > 0.0 && (b.home - mid).length() < 0.5).count();
        assert_eq!(kept, had.len(), "and there are more of them than there were");
        assert_eq!((st.soc.culled.get(&new), st.soc.culled.get(&l)), (Some(&1), None), "whoever has lost one has lost it");
    }

    #[test]
    fn wolves_hunt_deer_and_deer_run() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let deer: Vec<Id> = (0..4).map(|i| st.spawn(DEER, Vec3::new(10.0 + i as f32, 64.0, 10.0), 9)).collect();
        for d in &deer {
            st.beast_mut(*d).expect("there").pack = 7;
        }
        step(&mut st, 60);
        let before = st.beast(deer[0]).expect("there").pos;
        assert!((before.y - 64.0).abs() < 0.3, "deer at {before}");
        let wolf = st.spawn(WOLF, Vec3::new(-2.0, 64.0, 6.0), 3);
        st.beast_mut(wolf).expect("there").fed = 0.1;
        step(&mut st, 100);
        let ran = deer.iter().filter_map(|d| st.beast(*d)).map(|d| (d.pos - before).length()).fold(0.0, f32::max);
        assert!(ran > 8.0, "they only went {ran}");
        assert!(matches!(st.beast(wolf).expect("there").urge, Urge::Hunt(_) | Urge::Graze | Urge::Roam));
        // tame one with food and it stays
        let hare = st.spawn(RABBIT, Vec3::new(40.0, 64.0, 40.0), 4);
        for _ in 0..8 {
            st.feed(hare, goods(p::APPLE));
        }
        assert_eq!(st.beast(hare).expect("there").owner, PLAYER);
    }

    /// A scrap works smells of what is done there: no beast sets a foot in it, and a dog waits before the door.
    #[test]
    fn no_beast_goes_into_a_scrap_works() {
        let mut st = Stage::new(world(5), spruces());
        assert!(st.footing_by(2.5, 2.5, 64.0, 1.0).is_some());
        st.shuns = vec![[0, 0, 8, 8]];
        assert!(st.footing_by(2.5, 2.5, 64.0, 1.0).is_none() && st.footing_by(8.5, 2.5, 64.0, 1.0).is_some());
    }

    /// Snow on the leaves makes no ground of them. Whoever walks is set down under the trees, and does not go from one crown to the next;
    /// and what flies goes over the wood and not through it.
    #[test]
    fn a_wood_in_the_snow() {
        let store = spruces();
        let mut st = Stage::new(world(5), store.clone());
        st.soc.pace = 0.0;
        for (x, z) in [(10, 10), (11, 10), (12, 10), (13, 10), (40, 21), (70, 33)] {
            let at = Vec3::new(x as f32 + 0.5, 0.0, z as f32 + 0.5);
            assert_eq!(st.turf(at).map(|p| p.y), Some(64.0), "a herd is set down in the tree at {x} {z}");
            assert!(st.footing_by(at.x, at.z, 74.2, 1.2).is_none_or(|f| f.0 < 65.0), "and whoever is up there goes on to {x} {z}");
        }
        space::put(&store, -10, 64, -10, block::st(SNOW_LAYER, 1));
        assert_eq!(st.turf(Vec3::new(-9.5, 0.0, -9.5)).map(|p| p.y), Some(64.25), "snow on the grass is no tree");
        // ---- those who come in the night begin like that too
        let mut r = Reader::new(&store);
        assert!(st.send_raid(Vec3::new(2.0, 64.0, 2.0)) > 0);
        assert!(st.herd.iter().any(|b| b.kind == COUNTER));
        for b in &st.herd {
            if b.kind().fly > 0.0 {
                let top = r.top(b.pos.x.floor() as i32, b.pos.z.floor() as i32).expect("ground") as f32;
                assert!(b.pos.y > top + 5.0, "it comes up through the wood, at {}", b.pos);
            } else {
                assert_eq!(b.pos.y, 64.0, "the {} stands in a tree", b.kind().name);
            }
        }
        // ---- and across the wood
        st.herd.clear();
        let id = st.spawn(COUNTER, Vec3::new(-14.0, 70.5, 60.0), 5);
        let mut over = 0;
        for _ in 0..20 * 36 {
            st.beast_mut(id).expect("there").goal = Some(Vec3::new(40.0, 64.0, 60.0));
            step(&mut st, 1);
            let p = st.beast(id).expect("there").pos;
            assert_eq!(store.get(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32), Some(block::AIR), "it goes through the wood, at {p}");
            over += (p.x > 2.0) as i32;
        }
        assert!(over > 200, "it never got as far as the wood");
    }

    /// What kills them kills them, by fire as well as by hand; and one that has been tamed does not go under the ground for good.
    #[test]
    fn nothing_outlives_itself() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let deer = st.spawn(DEER, Vec3::new(10.0, 64.0, 10.0), 9);
        step(&mut st, 4);
        st.beast_mut(deer).expect("there").hp = -0.1;
        step(&mut st, 4);
        assert!(st.beast(deer).is_some_and(|c| !c.alive()), "it stands there with nothing left in it");
        let hare = st.spawn(RABBIT, Vec3::new(4.0, 64.0, 4.0), 4);
        for _ in 0..8 {
            st.feed(hare, goods(p::APPLE));
        }
        let c = st.beast_mut(hare).expect("there");
        assert!(c.owner == PLAYER && c.pen < 0.0, "a pet, and not cattle");
        (c.home, c.urge, c.alarm) = (c.pos, Urge::Flee(Vec3::new(9.0, 64.0, 4.0)), 1.0);
        for _ in 0..200 {
            step(&mut st, 1);
            assert!(st.beast(hare).is_some_and(|c| !c.gone), "it has gone to ground, and nobody will ever see it again");
        }
    }

    /// Cattle that has got out and is sent home with a goad goes home, and lives there still when it has run itself out; and those that were at home
    /// stay where they are. What somebody drives off, on the other hand, stays where it stops.
    #[test]
    fn a_goad_sends_cattle_home() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let man = (20..4000).find(|i| st.soc.p(*i).adult(&clock) && st.soc.p(*i).alive()).expect("a grown person");
        let stick = Arm { how: How::Shock, piece: Some(Piece::plain(Class::Stick)), ..Arm::BARE };
        let home = Vec3::new(8.0, 64.0, 8.0);
        // (the others lie to either side of the way it has to go, and stay there)
        let v: Vec<Id> = [Vec3::X * 8.0, Vec3::new(1.0, 0.0, 3.0), Vec3::Z * -3.2].into_iter().map(|d| {
            let id = st.spawn(COW, home + d, 7);
            let c = st.beast_mut(id).expect("a cow");
            (c.home, c.pen, c.owner, c.urge, c.seek) = (home, 5.0, man, Urge::Rest, 90.0);
            id
        }).collect();
        let off = |st: &Stage, id: Id| { let d = st.beast(id).expect("a cow").pos - home; d.x.hypot(d.z) };
        let driven = |st: &Stage, id: Id| matches!(st.beast(id).expect("a cow").urge, Urge::Driven(_));
        assert!(st.goad(v[0], man, &stick, Vec3::NEG_X));
        assert!(driven(&st, v[0]) && !v[1..].iter().any(|i| driven(&st, *i)), "they were at home already");
        let mut n = 0;
        while driven(&st, v[0]) {
            step(&mut st, 1);
            n += 1;
            assert!(n < 20 * 12, "it runs and runs");
        }
        assert!(off(&st, v[0]) < 5.0, "{} from the middle of the pen", off(&st, v[0]));
        assert!(v.iter().all(|i| st.beast(*i).expect("a cow").home == home), "it has moved house");
        // ---- and off with them
        assert!(st.goad(v[0], PLAYER, &stick, Vec3::X));
        assert!(v.iter().filter(|i| driven(&st, **i)).count() > 1);
        step(&mut st, 20 * 8);
        let c = st.beast(v[0]).expect("a cow");
        assert!(!driven(&st, v[0]) && c.home.x > home.x + 2.0, "it lives at {} yet", c.home);
    }

    /// A house in the country has a roof that a body could stand on, and nobody is set down there: neither a herd, when one comes home after a while,
    /// nor what comes out of the dark, as long as there is anywhere else.
    #[test]
    fn nobody_is_set_down_on_a_roof() {
        let store = field();
        {
            let c = store.col(0, 0).expect("ground");
            let mut c = c.write();
            for i in 0..12 * 12 {
                c.set(2 + i % 12, 68, 2 + i / 12, block::OAK);
            }
            c.rebuild_top();
        }
        let mut st = Stage::new(world(5), store);
        st.soc.mine.extend((0..16).map(|i| (i % 4, i / 4)));
        let c = Vec3::new(8.0, 64.0, 8.0);
        assert_eq!(st.turf(c).map(|p| p.y), Some(69.0), "that is no roof");
        for seed in 0..6 {
            st.band(DEER, c, 12, &mut Rng::new(seed), true, 1.0, false);
        }
        assert!(st.herd.len() > 6, "nobody came at all");
        assert!(st.herd.iter().all(|b| b.pos.y < 66.0), "a deer on the roof");
        // ---- the night shift: once as they come, and once more with somebody's house wherever one of them stood
        st.herd.clear();
        assert_eq!(st.send_raid(c), 4);
        let at: Vec<(i32, i32)> = st.herd.iter().map(|b| (b.pos.x.floor() as i32 >> 2, b.pos.z.floor() as i32 >> 2)).collect();
        st.soc.mine.extend(at);
        st.herd.clear();
        assert_eq!(st.send_raid(c), 4);
        assert!(st.herd.iter().all(|b| st.in_the_open(b.pos)));
        // (and a garden without end does not keep them away)
        st.soc.mine.extend((-30..34).flat_map(|x| (-30..34).map(move |z| (x, z))));
        assert_eq!(st.send_raid(c), 4);
    }

    /// Whoever sent it and whatever it is: no teeth in a child. In somebody grown, standing in the same place, they land,
    /// whatever he has on: a thick coat may keep them out of him, and that is the coat's doing and not this rule's.
    #[test]
    fn nothing_bites_a_child() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let man = (20..4000).find(|i| st.soc.p(*i).adult(&clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("a grown person");
        let kid = (20..9000).find(|i| st.soc.p(*i).alive() && (5.0..17.0).contains(&st.soc.p(*i).age(&clock))).expect("a child");
        for (k, id) in [man, kid].into_iter().enumerate() {
            let mut l = Live::new(id, Vec3::new(4.0, 64.0, 3.0), 0.0, 1.6, 5);
            l.posed = true;
            st.live.push(Some(Box::new(l)));
            st.at.insert(id, k);
        }
        step(&mut st, 1);
        // (whoever is not there cannot be bitten, and that would prove nothing)
        assert!(st.shade(man).is_some() && st.shade(kid).is_some());
        let mut through = 0;
        for k in [WOLF, BEAR, LION, CROCODILE, VIPER, SHARK, RASPER, TICK, LANCET, PITJAW, CYST_SOW, HOUND, SUTURE] {
            let b = st.spawn(k, Vec3::new(3.0, 64.0, 3.0), 7);
            let mut c = st.beast(b).expect("just made").clone();
            for who in [kid, man] {
                st.soc.p_mut(who).body = Default::default();
                let whole = st.soc.p(who).body.clone();
                (c.cool, c.urge) = (0.0, Urge::Hunt(who));
                st.events.clear();
                st.bite(&mut c, who, Vec3::X);
                let landed = st.events.iter().any(|e| matches!(e, Event::Strike { who: w, .. } if *w == who));
                let hurt = st.soc.p(who).body != whole;
                if who == man {
                    assert!(landed, "{} has no teeth", kind(k).name);
                    through += hurt as u32;
                } else {
                    assert!(!landed && !hurt, "{} bit a child", kind(k).name);
                    assert!(!matches!(c.urge, Urge::Hunt(_) | Urge::Stalk(_)), "{} is still after it", kind(k).name);
                    assert!(!st.soc.p(who).memory.iter().any(|m| m.act == Deed::Beast && m.to == who));
                }
            }
        }
        assert!(through > 0, "nothing with teeth can hurt anybody");
        // and not by the long way round either: hungry, and sent after nobody but the child
        st.soc.p_mut(kid).body = Default::default();
        for k in [WOLF, LION, RASPER, HOUND] {
            let b = st.spawn(k, Vec3::new(2.4, 64.0, 3.0), 9);
            let c = st.beast_mut(b).expect("just made");
            (c.fed, c.urge) = (0.0, Urge::Hunt(kid));
        }
        for _ in 0..240 {
            step(&mut st, 1);
            assert!(st.soc.p(kid).body.wounds.is_empty(), "the child is hurt");
        }
    }

    /// A deer in sight is a day's work for a hunter, with anything that shoots. With a spear he looks at it like everybody else.
    #[test]
    fn a_hunter_takes_what_he_has() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let man = (20..4000).find(|i| st.soc.p(*i).adult(&clock) && st.soc.p(*i).alive()).expect("a grown person");
        st.soc.p_mut(man).role = Role::Hunter;
        let deer = st.spawn(DEER, Vec3::new(14.0, 64.0, 3.0), 9);
        step(&mut st, 1);
        let s = st.shade(deer).copied().expect("in sight");
        for (class, by, hunts) in [(Class::Rifle, Maker::Union, true), (Class::Long, Maker::Union, true), (Class::Shotgun, Maker::Union, true), (Class::Scatter, Maker::Hob, true), (Class::Bow, Maker::Hob, true), (Class::Spear, Maker::Hob, false)] {
            let q = Piece::of_number(class, by, 2, 5);
            let p = st.soc.p_mut(man);
            p.bag = Bag::sized(9);
            let _ = p.bag.add(Stack::armed(q));
            if feed(class) != 0 { p.bag.give(feed(class), 20) }
            p.lore.learn(&q, 1.0);
            let goes = (0..40).any(|k| {
                let mut a = Live::new(man, Vec3::new(2.0, 64.0, 3.0), 0.0, 1.7, k);
                st.meet_beast(&mut a, &s, 0.5);
                matches!(a.react, React::Fight { foe, .. } if foe == deer)
            });
            assert_eq!(goes, hunts, "{class:?}");
        }
    }

    #[test]
    fn a_shepherd_takes_the_grown_and_can_be_made_to_let_go() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let man = (20..4000).find(|i| st.soc.p(*i).adult(&clock) && st.soc.p(*i).alive() && !st.soc.p(*i).made()).expect("a grown person");
        let kid = (20..9000).find(|i| st.soc.p(*i).alive() && (5.0..15.0).contains(&st.soc.p(*i).age(&clock))).expect("a child");
        for (k, (id, x)) in [(man, 9.0), (kid, 4.0)].into_iter().enumerate() {
            let mut l = Live::new(id, Vec3::new(x, 64.0, 3.0), 0.0, 1.6, 5);
            l.posed = true;
            st.live.push(Some(Box::new(l)));
            st.at.insert(id, k);
        }
        let m = st.spawn(SHEPHERD, Vec3::new(-4.0, 64.0, 3.0), 11);
        st.beast_mut(m).expect("there").home = Vec3::new(-300.0, 64.0, 0.0);
        // it walks past the child
        for _ in 0..900 {
            step(&mut st, 1);
            if st.beast(m).expect("there").grab != 0 {
                break;
            }
            st.soc.p_mut(man).body = Default::default();
        }
        assert_eq!(st.beast(m).expect("there").grab, man, "it holds somebody else");
        assert_eq!(st.get(man).expect("there").bound, Bound::Hung);
        while st.beast(m).expect("there").grab != 0 {
            st.hurt_beast(m, PLAYER, 40.0, Vec3::X);
        }
        assert_eq!(st.get(man).expect("there").bound, Bound::Free);
        while !st.hurt_beast(m, PLAYER, 60.0, Vec3::X) {}
        assert!(st.things.iter().any(|t| t.stack.id == SCRAP));
    }

    /// One of those who were made is weighed on the way, and there is nothing in there that it came for. It is let fall, some way off, and it is the worse
    /// for it, and it is still whose it was; and whoever saw that has something to tell.
    #[test]
    fn it_has_no_use_for_whoever_was_made() {
        let mut st = Stage::new(world(5), field());
        st.soc.pace = 0.0;
        let clock = st.soc.clock;
        let id = super::super::made::tests::one(&mut st.soc, crate::droid::Class::Basic);
        let town = st.soc.p(id).town;
        let who = (20..9000).find(|i| { let p = st.soc.p(*i); p.adult(&clock) && p.alive() && !p.made() && p.town == town }).expect("a grown person");
        let from = Vec3::new(20.0, 64.0, 3.0);
        st.put_here(id, from);
        for (k, i) in [who].into_iter().enumerate() {
            let mut l = Live::new(i, Vec3::new(20.0, 64.0, 9.0 + k as f32), 0.0, 1.6, 5);
            l.posed = true;
            st.at.insert(i, st.live.len());
            st.live.push(Some(Box::new(l)));
        }
        let m = st.spawn(SHEPHERD, from - Vec3::X, 11);
        st.beast_mut(m).expect("there").home = Vec3::new(-300.0, 64.0, 3.0);
        st.pluck(id);
        let c = st.beast_mut(m).expect("there");
        (c.grab, c.urge, c.t) = (id, Urge::Haul, 0.0);
        let sound = st.soc.p(id).health();
        let mut i = 0;
        while st.beast(m).expect("there").grab == id && i < 600 {
            // (they are looking on, the whole time)
            let at = st.get(id).expect("in its hand").pos;
            if let Some(w) = st.get_mut(who) {
                w.seen = vec![Seen { id, at, sure: 1.0, clear: 1.0, t: 0.0 }];
            }
            step(&mut st, 1);
            i += 1;
        }
        let a = st.get(id).expect("it is still here");
        assert!((160..600).contains(&i) && (a.pos - from).length() > 12.0, "after {i} steps, {:.1} m off", (a.pos - from).length());
        assert!(a.bound == Bound::Free && st.soc.p(id).health() < sound - 3.0, "{} of {sound}", st.soc.p(id).health());
        let q = st.soc.p(id);
        assert!(q.role != Role::Stock && q.town == town && q.alive(), "it has been taken all the same");
        let had = |i: Id| st.soc.p(i).memory.iter().find(|m| m.act == Deed::Machine && m.to == id).cloned();
        assert!(had(id).is_some() && had(who).is_some(), "nobody has anything to tell of it");
        let told = st.soc.tell_as(&had(who).expect("just seen"), who);
        assert!(told.contains("let") && told.contains("fall") && !told.contains("took"), "{told}");
        // ---- and if it cannot get up, somebody goes out for it who has heard
        let far = [st.soc.land.history.places[town as usize].x as f32 + 3000.0, 64.0, 0.0];
        for s in [crate::droid::Seat::LegL, crate::droid::Seat::LegR, crate::droid::Seat::ArmL, crate::droid::Seat::ArmR] {
            st.soc.p_mut(id).droid.as_deref_mut().expect("made").take(s);
        }
        st.dismiss(id);
        st.dismiss(who);
        st.soc.give_android(id, who);
        st.soc.put_android(id, crate::droid::Berth::Free, far);
        let mut r = Rng::new(4);
        for _ in 0..12 {
            st.soc.looked_for(id, &mut r);
        }
        let at = st.soc.whereabouts(id);
        assert!((at[0] - far[0]).hypot(at[2] - far[2]) > 500.0, "it is still lying there");
    }

    #[test]
    fn it_loses_count_of_whoever_hangs_still() {
        let held = |turning: bool, seed: u64| {
            let mut st = Stage::new(world(5), field());
            st.rng = Rng::new(seed);
            st.soc.pace = 0.0;
            (st.you.here, st.you.pos) = (true, Vec3::new(2.0, 64.0, 3.0));
            st.me().died = None;
            let m = st.spawn(SHEPHERD, Vec3::new(0.0, 64.0, 3.0), 11);
            let c = st.beast_mut(m).expect("there");
            (c.home, c.grab, c.urge) = (Vec3::new(-3000.0, 64.0, 0.0), PLAYER, Urge::Haul);
            // (after twenty-five seconds it is over the hill with them)
            for i in 0..440 {
                if turning {
                    st.you.look = dir_of(i as f32 * 0.4);
                }
                st.keep_you(0.05);
                step(&mut st, 1);
                if st.beast(m).expect("there").grab == 0 {
                    // and has no use for them, until they run
                    assert!(st.keep.spared > 30.0 && i > 95);
                    st.you.vel = Vec3::X * 5.0;
                    st.keep_you(0.05);
                    assert_eq!(st.keep.spared, 0.0);
                    return true;
                }
            }
            false
        };
        assert!((1..5).filter(|s| held(false, *s)).count() >= 3, "most of the time");
        assert!(!held(true, 1), "it goes on counting whoever looks about");
    }
}
