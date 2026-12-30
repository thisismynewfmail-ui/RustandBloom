#![allow(clippy::approx_constant, dead_code, unused)]
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/body/mod.rs"]
pub mod body;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/droid/mod.rs"]
pub mod droid;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/color.rs"]
pub mod color;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/genome.rs"]
pub mod genome;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/mood.rs"]
pub mod mood;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/noise.rs"]
pub mod noise;
#[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/rng.rs"]
pub mod rng;

#[path = "anim_lab.rs"]
pub mod anim;

#[path = "parts_lab.rs"]
pub mod painter;

pub mod civ {
    pub mod style { pub const HEARTH: u8 = 0;
pub const CROWN: u8 = 1;
pub const METRO: u8 = 2;
pub const KURO: u8 = 3;
pub const GRAU: u8 = 4;
pub const YUKI: u8 = 5;
pub const DEEP: u8 = 6;
pub const SALT: u8 = 7;
pub const OSSU: u8 = 8;
pub const HUSK: u8 = 9; }
    #[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/civ/phrase.rs"]
    pub mod phrase;
}
pub mod world { pub mod things { pub fn collar_ring(neck: f32) -> glam::Vec3 { glam::Vec3::new(0.0, -1.0, -(neck + 1.9)) } } }
pub mod life {
    pub mod person { use serde::{Deserialize, Serialize};
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum Role {
    None, Child, Smith, Baker, Cook, Butcher, Keeper, Barkeep, Barista, Weaver, Tailor, Tanner, Potter, Carpenter, Miller, Brewer, Dairy, Chandler, Glazier, Printer, Jeweller,
    Barber, Apothecary, Medic, Nurse, Scientist, Teacher, Scholar, Librarian, Scribe, Clerk, Banker, Mayor, Ruler, Guard, Captain, Soldier, Judge, Priest, Monk, Minstrel, Actor,
    Dancer, Waiter, Porter, Servant, Farmer, Herder, Beekeeper, Gardener, Miner, Mason, Woodcutter, Fisher, Sailor, Shipwright, Labourer, Engineer, Mechanic, Courier, Trader, Hunter,
    Explorer, Builder, Caretaker, Gravedigger, Painter, Gladiator, Trainer, Dealer, Reporter, Firefighter, Wanderer, Raider, Beggar, Stock,
} }
    #[path = "/tmp/claude-0/s/988394540130/scratchpad/riders/tree/rust/crates/bloom_core/src/life/med.rs"]
    pub mod med;
    pub mod item { use serde::{Deserialize, Serialize}; pub use bloom_arms::Harm as How;
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum Med { Bandage, Splint, Tourniquet, Suture, Antiseptic, Painkiller, Morphine, Antibiotic, Blood, Antidote, Herb, Salve, Stimulant, Sedative, Poison } }
    pub mod spark { use serde::{Deserialize, Serialize}; #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] pub struct Wires { pub fit: f32, pub grip: f32, pub torn: [f32; 6], pub smoulder: f32 } }
    pub mod double { use serde::{Deserialize, Serialize}; #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] pub struct Twin; }
    pub mod mill { pub mod victims { use serde::{Deserialize, Serialize}; #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] pub struct Marks; } }
}

mod made {
    use crate::droid::{Id, Limb, Lump, Seat};
    use glam::Vec3;
    impl Limb { pub fn rename(&mut self, re: impl Fn(&mut Id) + Copy) { re(&mut self.first); re(&mut self.soul); } }
    impl Lump {
        pub fn bulk(&self) -> (Vec3, Vec3) {
            if let Some(how) = self.pressed { let half = crate::droid::pressed::bulk(self, how); return (-half, half); }
            (Vec3::splat(-0.2), Vec3::splat(0.2))
        }
    }
}
