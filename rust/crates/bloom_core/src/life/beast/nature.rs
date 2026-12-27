//! The natural history of every kind: how it gets about, when it is awake, what it eats, where it
//! sleeps, when it mates and how many young it has.
//!
//! `kinds!` in `life/beast.rs` says how large and how strong a kind is, `world/fauna/book.rs` what it
//! looks like, and this what it is like. A kind that is not in here gets `NATURE`, which is a small shy
//! thing that eats grass by day.

use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Foot,
    /// feet, and wings when it matters
    Wing,
    /// never leaves the air for long: a cloud of something small
    Cloud,
    Fin,
    Belly,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours { Day, Night, Dusk, Any }
/// Where it goes back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home { None, Den, Nest, Roost, Burrow, Water, Hive, Pit }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wet {
    /// goes round it
    Dry,
    /// wades, and swims if it must
    Wades,
    /// as much at home in it as out
    Both,
    /// cannot leave it
    Lives,
}
/// Who has what is worn on the head or the neck, and how much of it she has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Horned { All, Male, She(f32) }

// what is eaten, by whom: a bit each
pub const GRASS: u16 = 1;
/// leaves, twigs, bark
pub const LEAF: u16 = 2;
/// seed, roots, fruit, whatever is in a field
pub const CROP: u16 = 4;
/// anything smaller than a hare
pub const SMALL: u16 = 8;
/// up to the size of a goat
pub const MIDDLING: u16 = 16;
/// larger than that
pub const LARGE: u16 = 32;
pub const FISH: u16 = 64;
/// what is dead already
pub const CARRION: u16 = 128;
pub const BONES: u16 = 256;
pub const BUGS: u16 = 512;
/// flowers, honey
pub const SWEET: u16 = 1024;
/// what grows in the Blight, and is alive without being anybody
pub const SORE: u16 = 2048;
/// iron, and what lives on iron
pub const RUST: u16 = 4096;
/// blood, warm
pub const BLOOD: u16 = 8192;

#[derive(Clone, Copy, Debug)]
pub struct Nature {
    pub way: Way,
    pub hours: Hours,
    pub home: Home,
    pub wet: Wet,
    pub eats: u16,
    /// kilograms, grown
    pub mass: f32,
    /// how much larger he is than she, as a share
    pub bull: f32,
    pub horned: Horned,
    /// the season they mate in: 0 mid-spring, 1 mid-summer, 2 mid-autumn, 3 mid-winter; below nought, any
    pub rut: f32,
    /// days she carries them, or sits on them
    pub carry: f32,
    pub litter: (u8, u8),
    /// days until they are grown
    pub grow: f32,
    /// days it may hope to live
    pub span: f32,
    /// 0 never .. 1 as easily as a dog
    pub tame: f32,
    /// what its bite leaves behind
    pub venom: f32,
    /// how far it sees danger, metres; ears and nose are counted in
    pub wary: f32,
    /// how fiercely she stands by her young
    pub guards: f32,
    /// how long it can keep up its best pace, seconds
    pub wind: f32,
    /// people who see one are afraid
    pub dread: f32,
}

pub const NATURE: Nature = Nature {
    way: Way::Foot, hours: Hours::Day, home: Home::None, wet: Wet::Dry, eats: GRASS, mass: 20.0, bull: 0.0, horned: Horned::All, rut: 2.0, carry: 20.0, litter: (1, 1), grow: 9.0, span: 480.0, tame: 0.4, venom: 0.0, wary: 20.0, guards: 0.1, wind: 14.0, dread: 0.0,
};

fn page() -> Vec<Nature> {
    use Home::*;
    use Horned::*;
    use Hours::*;
    use Way::*;
    let grazer = Nature { eats: GRASS, ..NATURE };
    let cat = Nature { hours: Dusk, home: Den, eats: SMALL | MIDDLING, rut: 3.4, carry: 9.0, litter: (1, 3), tame: 0.15, wary: 26.0, guards: 0.8, wind: 7.0, ..NATURE };
    let dog = Nature { hours: Dusk, home: Den, eats: SMALL | CARRION, rut: 3.2, carry: 8.0, litter: (2, 5), tame: 0.4, wary: 28.0, guards: 0.6, wind: 30.0, ..NATURE };
    let bird = Nature { way: Wing, home: Nest, eats: BUGS | CROP, rut: 0.0, carry: 4.0, litter: (2, 4), grow: 6.0, span: 300.0, mass: 1.0, wary: 24.0, guards: 0.2, wind: 60.0, ..NATURE };
    let fish = Nature { way: Fin, home: Water, wet: Wet::Lives, eats: BUGS, rut: 0.4, carry: 3.0, litter: (3, 6), grow: 9.0, span: 260.0, mass: 1.5, tame: 0.0, wary: 6.0, guards: 0.0, wind: 5.0, ..NATURE };
    let cloud = Nature { way: Cloud, eats: SWEET, rut: 0.4, carry: 2.0, litter: (1, 2), grow: 2.0, span: 60.0, mass: 0.02, tame: 0.0, wary: 3.0, wind: 60.0, ..NATURE };
    let list = [
        // ---- kept, and what they came from
        (COW, Nature { mass: 480.0, bull: 0.12, rut: -1.0, carry: 6.0, tame: 1.0, wary: 10.0, guards: 0.4, ..grazer }),
        (SHEEP, Nature { mass: 60.0, horned: Male, rut: -1.0, carry: 6.0, litter: (1, 2), tame: 1.0, wary: 12.0, ..grazer }),
        (GOAT, Nature { eats: GRASS | LEAF, mass: 45.0, bull: 0.1, horned: She(0.6), rut: -1.0, carry: 6.0, litter: (1, 2), tame: 1.0, wary: 14.0, ..grazer }),
        (PIG, Nature { eats: CROP | BUGS | CARRION, mass: 140.0, rut: -1.0, carry: 6.0, litter: (3, 6), tame: 0.9, wary: 10.0, ..NATURE }),
        (HEN, Nature { eats: CROP | BUGS, way: Foot, home: Nest, mass: 2.0, bull: 0.12, horned: She(0.55), rut: -1.0, carry: 4.0, litter: (1, 4), tame: 1.0, wary: 6.0, ..NATURE }),
        (HORSE, Nature { mass: 480.0, rut: -1.0, carry: 8.0, tame: 1.0, wary: 22.0, wind: 40.0, ..grazer }),
        (DOG, Nature { hours: Any, mass: 26.0, rut: -1.0, tame: 1.0, ..dog }),
        (CAT, Nature { hours: Any, home: None, eats: SMALL | FISH, mass: 4.0, rut: -1.0, litter: (2, 4), tame: 0.9, guards: 0.3, ..cat }),
        // ---- hoofs
        (DEER, Nature { hours: Dusk, eats: GRASS | LEAF | CROP, mass: 60.0, bull: 0.14, horned: Male, tame: 0.35, wary: 30.0, ..grazer }),
        (ELK, Nature { hours: Dusk, eats: GRASS | LEAF, mass: 260.0, bull: 0.16, horned: Male, tame: 0.2, wary: 34.0, guards: 0.3, wind: 24.0, ..grazer }),
        (MOOSE, Nature { hours: Dusk, wet: Wet::Wades, eats: LEAF, mass: 420.0, bull: 0.14, horned: Male, litter: (1, 2), tame: 0.12, wary: 26.0, guards: 1.0, wind: 20.0, dread: 0.35, ..grazer }),
        (REINDEER, Nature { hours: Any, wet: Wet::Wades, mass: 130.0, bull: 0.16, horned: She(0.55), tame: 0.6, wary: 28.0, wind: 34.0, ..grazer }),
        (IBEX, Nature { eats: GRASS | LEAF, mass: 80.0, bull: 0.20, horned: She(0.32), rut: 3.0, tame: 0.25, wary: 32.0, ..grazer }),
        (CHAMOIS, Nature { eats: GRASS | LEAF, mass: 38.0, bull: 0.08, horned: She(0.8), rut: 2.6, tame: 0.2, wary: 34.0, ..grazer }),
        (BISON, Nature { mass: 700.0, bull: 0.22, horned: She(0.7), rut: 1.4, tame: 0.12, wary: 20.0, guards: 0.9, wind: 26.0, dread: 0.4, ..grazer }),
        (TARPAN, Nature { mass: 320.0, bull: 0.05, rut: 0.6, tame: 0.45, wary: 34.0, guards: 0.4, wind: 44.0, ..grazer }),
        (GAZELLE, Nature { mass: 24.0, bull: 0.12, horned: She(0.5), rut: 2.2, tame: 0.25, wary: 36.0, wind: 26.0, ..grazer }),
        (GIRAFFE, Nature { eats: LEAF, mass: 900.0, bull: 0.10, rut: -1.0, tame: 0.15, wary: 44.0, guards: 0.8, wind: 22.0, ..grazer }),
        (ELEPHANT, Nature { hours: Any, wet: Wet::Wades, eats: GRASS | LEAF | CROP, mass: 3400.0, bull: 0.16, horned: She(0.35), rut: -1.0, carry: 34.0, grow: 40.0, span: 2400.0, tame: 0.35, wary: 24.0, guards: 1.0, wind: 16.0, dread: 0.5, ..grazer }),
        (MAMMOTH, Nature { hours: Any, wet: Wet::Wades, eats: GRASS | LEAF, mass: 4200.0, bull: 0.18, horned: She(0.5), rut: 2.4, carry: 34.0, grow: 40.0, span: 2400.0, tame: 0.15, wary: 22.0, guards: 1.0, wind: 14.0, dread: 0.55, ..grazer }),
        (ORYX, Nature { hours: Dusk, mass: 170.0, horned: All, rut: -1.0, tame: 0.25, wary: 34.0, guards: 0.5, ..grazer }),
        (BUFFALO, Nature { wet: Wet::Wades, mass: 620.0, bull: 0.10, horned: She(0.85), rut: 2.2, tame: 0.5, wary: 18.0, guards: 1.0, dread: 0.45, ..grazer }),
        (ZEBRA, Nature { mass: 290.0, rut: 0.8, tame: 0.12, wary: 34.0, guards: 0.4, wind: 34.0, ..grazer }),
        (CAMEL, Nature { eats: GRASS | LEAF, mass: 480.0, bull: 0.10, rut: 3.0, tame: 0.8, wary: 20.0, wind: 60.0, ..grazer }),
        (TAPIR, Nature { hours: Night, wet: Wet::Both, eats: LEAF | CROP, mass: 230.0, rut: -1.0, tame: 0.4, wary: 18.0, guards: 0.3, ..grazer }),
        (BOAR, Nature { hours: Dusk, home: Den, wet: Wet::Wades, eats: CROP | BUGS | CARRION | SMALL, mass: 90.0, bull: 0.18, horned: She(0.45), rut: 3.0, carry: 12.0, litter: (3, 6), tame: 0.3, wary: 16.0, guards: 1.0, dread: 0.3, ..NATURE }),
        // ---- small
        (RABBIT, Nature { hours: Dusk, home: Burrow, eats: GRASS | CROP, mass: 1.8, rut: -1.0, carry: 4.0, litter: (2, 5), grow: 5.0, span: 140.0, tame: 0.7, wary: 16.0, wind: 6.0, ..NATURE }),
        (HARE, Nature { hours: Dusk, eats: GRASS | LEAF | CROP, mass: 3.8, rut: -0.4, carry: 5.0, litter: (1, 3), grow: 5.0, span: 170.0, tame: 0.25, wary: 24.0, wind: 18.0, ..NATURE }),
        (SQUIRREL, Nature { home: Nest, eats: CROP | BUGS, mass: 0.35, rut: 3.6, carry: 5.0, litter: (2, 4), grow: 5.0, span: 160.0, tame: 0.4, wary: 12.0, wind: 8.0, ..NATURE }),
        (MARMOT, Nature { home: Burrow, eats: GRASS, mass: 5.0, rut: 0.2, carry: 5.0, litter: (2, 4), grow: 8.0, span: 400.0, tame: 0.35, wary: 38.0, wind: 6.0, ..NATURE }),
        (BEAVER, Nature { hours: Dusk, home: Water, wet: Wet::Both, eats: LEAF | CROP, mass: 20.0, rut: 3.4, carry: 14.0, litter: (2, 3), tame: 0.3, wary: 16.0, wind: 8.0, ..NATURE }),
        (TORTOISE, Nature { eats: GRASS | CROP, mass: 28.0, bull: 0.10, rut: 0.4, carry: 14.0, litter: (1, 3), grow: 30.0, span: 5600.0, tame: 0.6, wary: 5.0, guards: 0.0, ..NATURE }),
        // ---- those who eat them
        (FOX, Nature { eats: SMALL | CARRION | CROP, mass: 7.0, bull: 0.06, tame: 0.4, wary: 26.0, ..dog }),
        (WOLF, Nature { hours: Any, eats: MIDDLING | LARGE | CARRION | SMALL, mass: 45.0, bull: 0.10, tame: 0.22, wary: 34.0, guards: 0.9, wind: 60.0, dread: 0.8, ..dog }),
        (JACKAL, Nature { eats: SMALL | CARRION | CROP, mass: 10.0, tame: 0.35, ..dog }),
        (HYENA, Nature { hours: Night, eats: MIDDLING | LARGE | CARRION | BONES, mass: 64.0, bull: -0.08, rut: -1.0, litter: (1, 2), tame: 0.15, wary: 30.0, guards: 0.8, wind: 50.0, dread: 0.75, ..dog }),
        (BEAR, Nature { home: Den, wet: Wet::Wades, hours: Any, eats: CROP | SWEET | FISH | CARRION | MIDDLING | BUGS, mass: 220.0, bull: 0.20, rut: 0.8, carry: 26.0, litter: (1, 3), grow: 16.0, span: 1100.0, tame: 0.12, wary: 20.0, guards: 1.0, wind: 14.0, dread: 0.85, ..NATURE }),
        (ICE_BEAR, Nature { home: Den, wet: Wet::Both, hours: Any, eats: LARGE | MIDDLING | FISH | CARRION, mass: 380.0, bull: 0.22, rut: 0.2, carry: 30.0, litter: (1, 2), grow: 18.0, span: 1100.0, tame: 0.03, wary: 26.0, guards: 1.0, wind: 16.0, dread: 1.0, ..NATURE }),
        (LYNX, Nature { mass: 22.0, bull: 0.10, dread: 0.4, ..cat }),
        (SNOW_LEOPARD, Nature { mass: 42.0, bull: 0.10, dread: 0.6, ..cat }),
        (LEOPARD, Nature { hours: Night, eats: SMALL | MIDDLING | CARRION, mass: 55.0, bull: 0.16, rut: -1.0, dread: 0.85, ..cat }),
        (TIGER, Nature { wet: Wet::Wades, eats: MIDDLING | LARGE, mass: 180.0, bull: 0.18, rut: -1.0, litter: (2, 3), grow: 16.0, dread: 1.0, tame: 0.06, ..cat }),
        (LION, Nature { hours: Night, home: None, eats: MIDDLING | LARGE | CARRION, mass: 160.0, bull: 0.14, horned: She(0.0), rut: -1.0, litter: (2, 3), grow: 16.0, dread: 1.0, tame: 0.08, ..cat }),
        (BADGER, Nature { hours: Night, home: Burrow, eats: BUGS | SMALL | CROP | SWEET, mass: 13.0, rut: 0.4, carry: 14.0, litter: (1, 3), tame: 0.2, wary: 12.0, guards: 0.8, dread: 0.15, ..NATURE }),
        (WOLVERINE, Nature { hours: Any, home: Den, eats: CARRION | BONES | SMALL | MIDDLING, mass: 16.0, bull: 0.18, rut: 1.0, litter: (1, 3), tame: 0.05, wary: 24.0, guards: 0.9, wind: 60.0, dread: 0.45, ..NATURE }),
        (OTTER, Nature { hours: Dusk, home: Den, wet: Wet::Both, eats: FISH | SMALL, mass: 9.0, bull: 0.12, rut: -1.0, litter: (1, 3), tame: 0.45, wary: 18.0, guards: 0.6, wind: 10.0, ..NATURE }),
        (SEAL, Nature { home: Water, wet: Wet::Both, hours: Any, eats: FISH, mass: 110.0, bull: 0.16, rut: 2.0, tame: 0.25, wary: 22.0, guards: 0.4, wind: 10.0, ..NATURE }),
        // ---- cold
        (MONITOR, Nature { wet: Wet::Wades, home: Burrow, eats: SMALL | CARRION | FISH, mass: 40.0, bull: 0.14, rut: 0.8, carry: 12.0, litter: (2, 5), grow: 20.0, tame: 0.1, venom: 0.18, wary: 16.0, guards: 0.1, wind: 6.0, dread: 0.4, ..NATURE }),
        (CROCODILE, Nature { hours: Any, home: Water, wet: Wet::Both, eats: FISH | MIDDLING | LARGE | CARRION, mass: 320.0, bull: 0.24, rut: 0.8, carry: 14.0, litter: (3, 6), grow: 40.0, span: 3200.0, tame: 0.0, wary: 18.0, guards: 0.9, wind: 3.5, dread: 1.0, ..NATURE }),
        (VIPER, Nature { way: Belly, home: Burrow, eats: SMALL, mass: 0.3, rut: 0.2, carry: 16.0, litter: (2, 6), grow: 14.0, tame: 0.0, venom: 0.45, wary: 7.0, guards: 0.0, wind: 3.0, dread: 0.55, ..NATURE }),
        (FROG, Nature { hours: Dusk, home: Water, wet: Wet::Both, eats: BUGS, mass: 0.05, bull: -0.1, rut: -0.4, carry: 3.0, litter: (3, 8), grow: 6.0, span: 200.0, tame: 0.0, wary: 4.0, guards: 0.0, wind: 3.0, ..NATURE }),
        // ---- birds
        (CROW, Nature { eats: CARRION | CROP | BUGS | SMALL, mass: 0.6, home: Roost, tame: 0.5, wary: 26.0, ..bird }),
        (HERON, Nature { hours: Dusk, wet: Wet::Wades, eats: FISH | SMALL, mass: 1.8, tame: 0.1, wary: 34.0, ..bird }),
        (CRANE, Nature { wet: Wet::Wades, eats: CROP | BUGS | SMALL, mass: 5.4, litter: (1, 2), tame: 0.25, wary: 40.0, guards: 0.6, ..bird }),
        (FLAMINGO, Nature { wet: Wet::Wades, eats: BUGS, mass: 2.6, litter: (1, 1), tame: 0.1, wary: 32.0, ..bird }),
        (DUCK, Nature { wet: Wet::Both, eats: GRASS | BUGS | CROP, mass: 1.1, litter: (3, 7), tame: 0.6, wary: 20.0, ..bird }),
        (GOOSE, Nature { wet: Wet::Both, eats: GRASS | CROP, mass: 3.4, litter: (2, 5), tame: 0.6, wary: 26.0, guards: 0.9, ..bird }),
        (GULL, Nature { wet: Wet::Both, home: Roost, eats: FISH | CARRION | CROP, mass: 0.9, tame: 0.2, wary: 16.0, guards: 0.5, ..bird }),
        (EAGLE, Nature { eats: SMALL | FISH | CARRION, mass: 5.0, bull: -0.10, litter: (1, 2), tame: 0.15, wary: 40.0, guards: 0.8, ..bird }),
        (VULTURE, Nature { home: Roost, eats: CARRION, mass: 8.0, litter: (1, 1), tame: 0.1, wary: 26.0, ..bird }),
        (OWL, Nature { hours: Night, home: Roost, eats: SMALL, mass: 2.4, bull: -0.10, tame: 0.2, wary: 22.0, guards: 0.8, ..bird }),
        (GROUSE, Nature { eats: LEAF | CROP | BUGS, mass: 0.7, bull: 0.10, litter: (3, 7), tame: 0.2, wary: 8.0, guards: 0.3, wind: 8.0, ..bird }),
        (STARLING, Nature { home: Roost, tame: 0.0, wary: 16.0, guards: 0.0, ..bird }),
        (FINCH, Nature { tame: 0.0, wary: 10.0, guards: 0.0, ..bird }),
        (BAT, Nature { way: Cloud, hours: Night, home: Roost, eats: BUGS, mass: 0.1, tame: 0.0, wary: 5.0, guards: 0.0, ..bird }),
        // ---- in the water
        (TROUT, Nature { eats: BUGS | SMALL, ..fish }),
        (PIKE, Nature { hours: Any, eats: FISH | SMALL, mass: 6.0, wary: 4.0, ..fish }),
        (CARP, Nature { eats: BUGS | CROP, mass: 5.0, ..fish }),
        (EEL, Nature { way: Fin, hours: Night, eats: BUGS | CARRION | FISH, mass: 1.6, ..fish }),
        (MINNOW, Nature { mass: 0.2, grow: 4.0, span: 90.0, wary: 5.0, ..fish }),
        (MACKEREL, Nature { mass: 8.0, ..fish }),
        (SHARK, Nature { hours: Any, eats: FISH | LARGE | MIDDLING | CARRION, mass: 260.0, litter: (1, 3), grow: 40.0, span: 1600.0, wary: 0.0, wind: 20.0, dread: 1.0, ..fish }),
        (JELLYFISH, Nature { venom: 0.10, mass: 2.0, span: 60.0, wary: 0.0, ..fish }),
        (CRAB, Nature { home: Burrow, wet: Wet::Both, hours: Any, eats: CARRION | BUGS, mass: 0.5, bull: 0.12, rut: 0.8, carry: 4.0, litter: (2, 6), grow: 8.0, span: 160.0, tame: 0.0, wary: 6.0, guards: 0.0, wind: 5.0, ..NATURE }),
        // ---- the small and many
        (BEES, Nature { home: Hive, ..cloud }),
        (BUTTERFLY, cloud),
        (FIREFLY, Nature { hours: Night, eats: BUGS, ..cloud }),
        (MOTH, Nature { hours: Night, ..cloud }),
        // ---- the bad places
        (RASPER, Nature { hours: Any, eats: SORE | BLOOD | CARRION | MIDDLING | LARGE, mass: 38.0, rut: -1.0, tame: 0.0, wary: 30.0, guards: 0.9, dread: 1.0, wind: 45.0, ..dog }),
        (TICK, Nature { hours: Any, home: None, eats: BLOOD, mass: 70.0, bull: -0.25, rut: -1.0, carry: 8.0, litter: (2, 5), tame: 0.0, venom: 0.20, wary: 24.0, guards: 0.0, wind: 9.0, dread: 1.0, ..NATURE }),
        (SEXTON, Nature { hours: Any, home: Burrow, eats: CARRION | SORE | BONES, mass: 14.0, rut: -1.0, carry: 4.0, litter: (2, 4), grow: 6.0, span: 90.0, tame: 0.0, wary: 10.0, guards: 0.9, wind: 6.0, dread: 0.7, ..NATURE }),
        (LANCET, Nature { way: Foot, hours: Any, wet: Wet::Wades, eats: SORE | BLOOD | SMALL | MIDDLING, mass: 26.0, rut: -1.0, litter: (1, 2), tame: 0.0, wary: 30.0, guards: 0.9, dread: 1.0, ..bird }),
        (TEAR_MOTH, Nature { hours: Night, eats: BLOOD | SORE, mass: 0.6, tame: 0.0, dread: 0.7, ..cloud }),
        (SLOUGH_EEL, Nature { way: Belly, hours: Any, home: Water, wet: Wet::Both, eats: CARRION | BLOOD | SORE | FISH | MIDDLING, mass: 40.0, rut: -1.0, carry: 6.0, litter: (2, 4), tame: 0.0, wary: 14.0, guards: 0.0, wind: 8.0, dread: 1.0, ..NATURE }),
        (OSSIFRAGE, Nature { eats: BONES | CARRION | SMALL | MIDDLING, mass: 9.0, bull: -0.06, litter: (1, 1), tame: 0.0, wary: 34.0, guards: 1.0, dread: 0.8, ..bird }),
        (SOLIFUGE, Nature { hours: Night, home: Burrow, eats: SMALL | MIDDLING | BUGS, mass: 30.0, bull: -0.12, rut: 0.6, carry: 4.0, litter: (2, 5), tame: 0.0, wary: 18.0, guards: 0.6, wind: 12.0, dread: 1.0, ..NATURE }),
        (PITJAW, Nature { hours: Any, home: Pit, eats: SMALL | MIDDLING | BLOOD, mass: 60.0, rut: -1.0, carry: 8.0, litter: (1, 3), tame: 0.0, wary: 7.0, guards: 0.0, wind: 3.0, dread: 1.0, ..NATURE }),
        (CRACKER, Nature { hours: Any, eats: BONES | CARRION | LARGE | MIDDLING, mass: 190.0, bull: -0.06, rut: -1.0, litter: (1, 2), grow: 14.0, tame: 0.0, wary: 30.0, guards: 1.0, dread: 1.0, wind: 24.0, ..dog }),
        (NAILBACK, Nature { hours: Night, home: Burrow, eats: RUST | LEAF | BONES, mass: 34.0, rut: -1.0, litter: (1, 2), tame: 0.05, wary: 12.0, guards: 0.9, dread: 0.5, ..NATURE }),
        (IRON_SNAIL, Nature { hours: Any, eats: RUST, mass: 160.0, rut: -1.0, carry: 16.0, litter: (1, 3), grow: 50.0, span: 6000.0, tame: 0.0, wary: 4.0, guards: 0.0, dread: 0.1, ..NATURE }),
        (RUST_RAT, Nature { hours: Night, home: Burrow, eats: RUST | CARRION | CROP | BLOOD | SMALL, mass: 1.6, rut: -1.0, carry: 3.0, litter: (3, 7), grow: 4.0, span: 90.0, tame: 0.1, wary: 14.0, guards: 0.5, wind: 14.0, dread: 0.7, ..NATURE }),
        (CINDER_ADDER, Nature { way: Belly, hours: Any, home: Burrow, eats: SMALL | MIDDLING, mass: 3.0, rut: 0.4, carry: 12.0, litter: (2, 5), grow: 14.0, tame: 0.0, venom: 0.85, wary: 12.0, guards: 0.4, wind: 4.0, dread: 0.9, ..NATURE }),
        (SALAMANDER, Nature { hours: Any, home: Burrow, wet: Wet::Both, eats: SMALL | MIDDLING | BUGS, mass: 80.0, bull: -0.1, rut: 0.2, carry: 10.0, litter: (2, 6), grow: 30.0, span: 3000.0, tame: 0.05, venom: 0.45, wary: 12.0, guards: 0.4, wind: 5.0, dread: 0.7, ..NATURE }),
        (VENT_CRAB, Nature { hours: Any, home: Burrow, eats: SORE | CARRION, mass: 46.0, bull: 0.15, rut: -1.0, carry: 6.0, litter: (2, 5), grow: 14.0, tame: 0.0, wary: 10.0, guards: 0.6, dread: 0.5, wind: 6.0, ..NATURE }),
        (CYST_SOW, Nature { hours: Any, home: Den, eats: SORE | CARRION | CROP | BLOOD | MIDDLING, mass: 340.0, bull: -0.15, horned: She(0.7), rut: -1.0, carry: 8.0, litter: (3, 7), grow: 10.0, tame: 0.0, wary: 18.0, guards: 1.0, dread: 1.0, ..NATURE }),
    ];
    let mut v = vec![NATURE; KINDS.len()];
    for (k, n) in list {
        v[k as usize] = n;
    }
    v
}

pub fn nature(k: u8) -> &'static Nature {
    static ALL: OnceLock<Vec<Nature>> = OnceLock::new();
    let v = ALL.get_or_init(page);
    &v[(k as usize).min(v.len() - 1)]
}

impl Nature {
    /// How large one of them is, 1 being a grown female of the middling sort.
    pub fn size(&self, genes: &Genome, own: f32, age: f32) -> f32 {
        let sex = 1.0 + if genes.male { self.bull.max(0.0) } else { (-self.bull).max(0.0) };
        own * lerp(1.0, sex, age) * lerp(if self.litter.1 > 2 { 0.34 } else { 0.48 }, 1.0, age)
    }
    /// How far its horns are out, or its mane, or its comb.
    pub fn horn(&self, genes: &Genome, age: f32) -> f32 {
        let most = if genes.male { 1.0 } else { match self.horned { Horned::All => 0.92, Horned::Male => 0.0, Horned::She(k) => k } };
        // nobody is born with them
        most * ((age - 0.35) / 0.65).clamp(0.0, 1.0)
    }
    pub fn meat(&self) -> bool {
        self.eats & (SMALL | MIDDLING | LARGE | BLOOD) != 0
    }
    /// Which class of prey something of this mass is.
    pub fn class(&self) -> u16 {
        if self.way == Way::Fin { FISH } else if self.mass < 6.0 { SMALL } else if self.mass < 75.0 { MIDDLING } else { LARGE }
    }
    pub fn flies(&self) -> bool {
        matches!(self.way, Way::Wing | Way::Cloud)
    }
    /// Is this its time of the day?
    pub fn awake(&self, hour: f32, sun: f32) -> bool {
        match self.hours {
            Hours::Any => true,
            Hours::Day => sun > -0.06,
            Hours::Night => sun < 0.04,
            Hours::Dusk => sun < 0.34 && sun > -0.62 || (hour as i32) % 5 == 0,
        }
    }
}
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_eats_something_and_somebody_eats_nearly_everybody() {
        for (i, q) in KINDS.iter().enumerate().filter(|k| !k.1.machine) {
            let n = nature(i as u8);
            assert!(n.eats != 0, "{} eats nothing", q.name);
            assert!(n.mass > 0.0 && n.grow > 0.0 && n.span > n.grow && n.litter.0 <= n.litter.1 && n.litter.0 > 0, "{}", q.name);
            assert!((q.fly > 0.0) == n.flies() || i as u8 == HEN, "{}: does it fly or not?", q.name);
            // what frightens people can hurt them
            assert!(n.dread < 0.5 || q.harm > 0.0, "{}", q.name);
        }
    }
}
