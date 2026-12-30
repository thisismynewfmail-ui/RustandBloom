#![allow(dead_code)]
pub mod rng;
pub mod sound;
pub mod world { pub mod block {
    // (a stand-in: only what `arms::stuff` asks for)
    pub type Id = u16;
    #[derive(Clone, Copy, PartialEq)] pub enum Kind { Air, Mat, Glass, Leaves, Plant, Crop, Liquid, Door, Vine, Flat }
    pub mod f { pub const METAL: u32 = 1; pub const BIO: u32 = 2; pub const WOOD: u32 = 4; pub const SOFT: u32 = 8; pub const ROCK: u32 = 16; pub const SOIL: u32 = 32; pub const SAND: u32 = 64; }
    pub struct Block { pub kind: Kind, pub flags: u32, pub tex: [&'static str; 3] }
    pub static BLOCKS: [Block; 1] = [Block { kind: Kind::Air, flags: 0, tex: ["", "", ""] }];
} }
pub mod life { pub mod iron { #[derive(Clone, Copy)] pub struct Skin; impl Skin { pub const ALL: [Skin; 1] = [Skin]; pub fn name(self) -> &'static str { "" } } } pub mod beast { pub struct K { pub machine: bool, pub call: &'static str, pub name: &'static str } pub const KINDS: [K; 1] = [K { machine: false, call: "", name: "" }]; } }
