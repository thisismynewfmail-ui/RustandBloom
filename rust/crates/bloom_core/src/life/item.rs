//! Things that can be held, worn, eaten, sold or stolen.
//!
//! One number names any item: blocks keep their own ids, furniture and goods start at
//! 1000, tools and materials at 2000, clothing at 3000.

use crate::body::wardrobe::{self, Garment};
use crate::droid::{self, Limb, Lump, Seat};
use crate::life::wrought;
use crate::rng::Rng;
pub use bloom_arms::{Action, Class, Harm as How, Hold, Maker, Piece, Trick};
use crate::world::block::{self, *};
use crate::world::props::{self, Use};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

pub const PROP0: u16 = 1000;
pub const THING0: u16 = 2000;
pub const WEAR0: u16 = 3000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Block,
    /// Furniture and goods that are also objects in the world.
    Goods,
    Material,
    Food { food: f32, water: f32, wake: f32, drunk: f32 },
    Use(Tool),
    Weapon(Arm),
    Ammo,
    Heal(Med),
    Seed(u16),
    Wear,
    Coin,
    /// Of an android: `Stack::lump` says which one.
    Part,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tool { Axe, Pick, Shovel, Hoe, Hammer, Saw, Sickle, Shears, Needle, Rod, Lockpick, Lighter, Compass, Map, Cuffs, Rope, Phone, Scanner, Collar, /** opens what its hand has opened before (`life::wrought`) */ Latchkey, /** to lean on */ Cane, Brolly, Lamp }

/// What a weapon does, as a fight reckons with it. For one in particular, `Stack::arm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    pub how: How,
    pub damage: f32,
    /// metres
    pub reach: f32,
    /// seconds between blows or shots
    pub pace: f32,
    pub ammo: u16,
    pub load: u8,
    /// degrees of scatter
    pub spread: f32,
    pub pellets: u8,
    pub two: bool,
    pub noise: f32,
    /// does it do its work from afar?
    pub flies: bool,
    /// metres a second that what it throws travels; 0 is there at once
    pub speed: f32,
    /// how hard it comes back, 0 .. 1
    pub kick: f32,
    /// seconds to load it from empty
    pub reload: f32,
    /// what it does besides, and how much of the harm that is
    pub extra: Option<(How, f32)>,
    /// the chance, each time, that nothing happens
    pub jam: f32,
    /// how much one has to know of such things, 0 .. 1
    pub knack: f32,
    /// and how strong one has to be
    pub brawn: f32,
    /// which one it is, when it is one in particular
    pub piece: Option<Piece>,
}
impl Arm {
    /// Two hands and a temper. Everything else is laid over this.
    pub const BARE: Arm = Arm { how: How::Blunt, damage: 9.0, reach: 1.25, pace: 0.7, ammo: 0, load: 0, spread: 0.0, pellets: 1, two: false, noise: 4.0, flies: false, speed: 0.0, kick: 0.0, reload: 0.0, extra: None, jam: 0.0, knack: 0.0, brawn: 0.0, piece: None };
    /// Does it need something in it to be any use?
    pub fn fed(&self) -> bool {
        self.load > 0
    }
    pub fn has(&self, t: Trick) -> bool {
        self.piece.is_some_and(|p| p.has(t))
    }
    pub fn class(&self) -> Option<Class> {
        self.piece.map(|p| p.class)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Med { Bandage, Splint, Tourniquet, Suture, Antiseptic, Painkiller, Morphine, Antibiotic, Blood, Antidote, Herb, Salve, Stimulant, Sedative, Poison }

pub struct Def {
    pub name: &'static str,
    pub kind: What,
    pub stack: u16,
    pub value: f32,
    pub weight: f32,
    /// two colours for the picture and the thing in the hand
    pub hue: (u32, u32),
}

/// What each kind of weapon is fed with; 0 for those that are not.
pub const fn feed(c: Class) -> u16 {
    match c {
        Class::Pistol | Class::Smg | Class::Carbine | Class::Rotary => ROUND,
        Class::Revolver | Class::Rifle | Class::Long => HEAVY_ROUND,
        Class::Shotgun => SHELL,
        Class::Scatter => POWDER_SHOT,
        Class::Thumper => BOMB,
        Class::Ray | Class::Rail => STAR_JAR,
        Class::Arc | Class::Emitter | Class::Baton | Class::Prod | Class::Stick => CELL,
        Class::Flamer => FUEL,
        Class::Bow | Class::Crossbow => ARROW,
        _ => 0,
    }
}
/// The least a weapon of a kind does: one that nobody has said anything more about.
const fn armed(c: Class) -> Arm {
    let b = c.base();
    Arm { how: b.harm, damage: b.damage, reach: b.reach, pace: b.pace, ammo: feed(c), load: b.load, spread: b.spread, pellets: b.pellets, two: c.two(), noise: b.noise, flies: c.flies(), speed: b.speed, kick: b.kick, reload: b.reload, ..Arm::BARE }
}

macro_rules! things {
    ($($id:ident $n:literal $k:expr, $st:literal $v:literal $w:literal ($a:literal $b:literal);)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Tx { $($id),*, COUNT }
        $(pub const $id: u16 = THING0 + Tx::$id as u16;)*
        pub static THINGS: [Def; Tx::COUNT as usize] = [$(Def { name: $n, kind: { #[allow(unused_imports)] use What::*; $k }, stack: $st, value: $v, weight: $w, hue: ($a, $b) }),*];
    };
}

things! {
    COIN "coin" Coin, 9999 1.0 0.005 (0xE8B83A 0xB07A1E);
    // ---- materials
    STICK "stick" Material, 64 0.2 0.1 (0x8A6238 0x5E4026);
    CHARCOAL "charcoal" Material, 64 0.6 0.1 (0x2A2A2E 0x46464E);
    COAL "coal" Material, 64 0.8 0.2 (0x1E1E22 0x3A3A42);
    IRON_INGOT "iron ingot" Material, 64 4.0 1.0 (0xB8BCC4 0x7C828C);
    STEEL_INGOT "steel ingot" Material, 64 8.0 1.0 (0xD4DAE2 0x8A929E);
    COPPER_INGOT "copper ingot" Material, 64 3.5 1.0 (0xD8824A 0x96502A);
    SILVER_INGOT "silver ingot" Material, 64 18.0 1.0 (0xEEF2F6 0xA8B0BA);
    GOLD_INGOT "gold ingot" Material, 64 40.0 1.2 (0xF4C84A 0xB8862A);
    RUBY "ruby" Material, 64 60.0 0.02 (0xE03048 0x8A1428);
    SAPPHIRE "sapphire" Material, 64 60.0 0.02 (0x3A6AE0 0x1A3A8A);
    CLAY_LUMP "lump of clay" Material, 64 0.3 0.4 (0xA8705A 0x7E4E3C);
    HIDE "raw hide" Material, 32 2.4 0.8 (0xB08A66 0x7A5A3E);
    LEATHER "leather" Material, 32 5.0 0.6 (0x9A5E34 0x6A3E20);
    WOOL "wool" Material, 64 1.4 0.2 (0xF0ECE0 0xC8C0AE);
    THREAD "thread" Material, 64 0.8 0.05 (0xE4DCC8 0xB0A084);
    CLOTH "cloth" Material, 64 3.0 0.3 (0x7A9AC8 0x4A6A98);
    PAPER_SHEET "paper" Material, 64 0.5 0.01 (0xF4F0E2 0xCFC8B2);
    PARCHMENT "parchment" Material, 64 1.2 0.02 (0xE4D0A0 0xB89E66);
    INK "ink" Material, 16 1.6 0.2 (0x24305A 0x0E1428);
    DYE "dye" Material, 32 1.8 0.1 (0xC84A8A 0x7A2454);
    WAX "beeswax" Material, 32 2.0 0.3 (0xF0CE74 0xC09A3E);
    HONEY "honey" Food { food: 0.12, water: 0.0, wake: 0.02, drunk: 0.0 }, 16 3.2 0.4 (0xF0A62A 0xB06A10);
    SOAP "soap" Material, 32 1.5 0.1 (0xE8D8E4 0xB89CB4);
    PLASTER "plaster" Material, 64 0.8 0.6 (0xF2EEE4 0xC8C2B4);
    FLOUR "flour" Material, 64 0.8 0.5 (0xF4EEDC 0xD0C6A8);
    GRAIN "grain" Material, 64 0.5 0.5 (0xD8AE4A 0x9A7426);
    SUGAR "sugar" Material, 64 1.2 0.4 (0xFFFFFF 0xD8D8E4);
    MILK "milk" Food { food: 0.12, water: 0.30, wake: 0.0, drunk: 0.0 }, 16 1.4 1.0 (0xFBFAF4 0xC0C6D2);
    EGG "egg" Food { food: 0.08, water: 0.02, wake: 0.0, drunk: 0.0 }, 32 0.5 0.06 (0xF0DCC0 0xC8A884);
    BONE "bone" Material, 64 0.4 0.3 (0xEAE2CC 0xB0A488);
    GLUE "glue" Material, 32 1.0 0.2 (0xD8B45A 0x8E6E28);
    NAILS "nails" Material, 128 0.1 0.01 (0x9AA0A8 0x5E646E);
    GEAR "gear" Material, 64 3.0 0.3 (0xC09A4A 0x7E6026);
    SPRING "spring" Material, 64 2.0 0.1 (0xC0C6D0 0x7A828E);
    WIRE "wire" Material, 64 1.6 0.1 (0xE08040 0x8E4A1E);
    BOARD "circuit board" Material, 32 12.0 0.1 (0x2E8A5A 0xE0B83A);
    CELL "power cell" Ammo, 32 9.0 0.2 (0x3AC8D0 0x1E2E3A);
    OIL "oil" Material, 32 2.4 0.8 (0x3A3020 0x8A7A3A);
    GUNPOWDER "gunpowder" Material, 64 2.0 0.1 (0x4A4A50 0x8A8A92);
    SULFUR "sulfur" Material, 64 1.4 0.2 (0xE8DC4A 0xA89A1E);
    SALT_LUMP "salt" Material, 64 1.0 0.2 (0xFAF4F0 0xD4C4C0);
    ROPE_COIL "rope" Use(Tool::Rope), 16 3.0 0.8 (0xC8A264 0x8A6A36);
    SCRAP "scrap metal" Material, 64 0.6 0.6 (0x9A6A4A 0x5E4232);
    RUBBER "rubber" Material, 64 1.4 0.3 (0x34343A 0x54545E);
    MARROW "marrow resin" Material, 32 16.0 0.3 (0x9A1E32 0x4A0A16);
    AMBER "vat amber" Material, 32 22.0 0.3 (0xF0A030 0x8A4A0A);
    NERVE "nerve cable" Material, 32 30.0 0.2 (0xE8B8B0 0x8A3A40);
    TAG "ear tag" Material, 64 0.1 0.01 (0xE8D040 0x8A7A1E);
    FEATHER "feather" Material, 64 0.3 0.01 (0xEDE8DE 0x6A6058);
    // ---- tools
    AXE "axe" Use(Tool::Axe), 1 9.0 1.6 (0xB8BEC8 0x8A6238);
    PICKAXE "pickaxe" Use(Tool::Pick), 1 10.0 1.9 (0xB8BEC8 0x8A6238);
    SHOVEL "shovel" Use(Tool::Shovel), 1 7.0 1.6 (0xB8BEC8 0x8A6238);
    HOE "hoe" Use(Tool::Hoe), 1 6.0 1.3 (0xB8BEC8 0x8A6238);
    HAMMER "hammer" Use(Tool::Hammer), 1 6.0 1.1 (0x8A929E 0x8A6238);
    SAW "saw" Use(Tool::Saw), 1 8.0 0.9 (0xD4DAE2 0x7A4A28);
    SICKLE "sickle" Use(Tool::Sickle), 1 6.0 0.7 (0xC8CED8 0x7A4A28);
    SHEARS "shears" Use(Tool::Shears), 1 6.0 0.5 (0xC8CED8 0x4A4A52);
    NEEDLE "needle and thread" Use(Tool::Needle), 1 3.0 0.05 (0xE0E4EA 0xC83A4A);
    ROD "fishing rod" Use(Tool::Rod), 1 7.0 0.8 (0xB08A4A 0xE0E4EA);
    LOCKPICK "lockpick" Use(Tool::Lockpick), 8 6.0 0.02 (0x9AA0A8 0x5E646E);
    LIGHTER "flint and steel" Use(Tool::Lighter), 1 3.0 0.1 (0x8A929E 0x3A3A42);
    COMPASS "compass" Use(Tool::Compass), 1 14.0 0.1 (0xE0B83A 0xD03A3A);
    MAP "map" Use(Tool::Map), 1 9.0 0.02 (0xE4D0A0 0x4A7A5A);
    CUFFS "handcuffs" Use(Tool::Cuffs), 4 8.0 0.4 (0xC0C6D0 0x6E7682);
    HANDSET "handset" Use(Tool::Phone), 1 60.0 0.2 (0x24262C 0x3AC8D0);
    // ---- arms
    KNIFE "knife" Weapon(armed(Class::Knife)), 1 6.0 0.3 (0xD4DAE2 0x5A3A22);
    CLEAVER "cleaver" Weapon(armed(Class::Cleaver)), 1 9.0 0.7 (0xC4CAD4 0x5A3A22);
    SCALPEL "scalpel" Weapon(armed(Class::Scalpel)), 1 8.0 0.05 (0xE4E8EE 0x9AA0A8);
    SWORD "sword" Weapon(armed(Class::Sword)), 1 40.0 1.4 (0xDCE2EA 0xC09A3A);
    KATANA "curved sword" Weapon(armed(Class::Curved)), 1 70.0 1.3 (0xE4EAF2 0x2A2A34);
    GREATSWORD "greatsword" Weapon(armed(Class::Great)), 1 90.0 3.4 (0xCCD2DC 0x5A3A22);
    MACE "mace" Weapon(armed(Class::Mace)), 1 30.0 2.4 (0x8A929E 0x5A3A22);
    CUDGEL "cudgel" Weapon(armed(Class::Cudgel)), 1 2.0 1.4 (0x8A6238 0x5E4026);
    SPEAR "spear" Weapon(armed(Class::Spear)), 1 16.0 1.8 (0xC8CED8 0x8A6238);
    BATON "shock baton" Weapon(armed(Class::Baton)), 1 65.0 0.7 (0x2A2E38 0x4AD8F0);
    PROD "herding prod" Weapon(armed(Class::Prod)), 1 90.0 1.4 (0x5A2A2E 0xF0A030);
    BOW "bow" Weapon(armed(Class::Bow)), 1 18.0 0.9 (0x9A6A38 0xE4DCC8);
    CROSSBOW "crossbow" Weapon(armed(Class::Crossbow)), 1 45.0 2.8 (0x7A4A28 0x8A929E);
    PISTOL "pistol" Weapon(armed(Class::Pistol)), 1 90.0 0.9 (0x34363E 0x5A3A22);
    REVOLVER "revolver" Weapon(armed(Class::Revolver)), 1 80.0 1.1 (0x9AA0AA 0x6A3E20);
    RIFLE "rifle" Weapon(armed(Class::Rifle)), 1 160.0 3.6 (0x3A3C44 0x7A4A28);
    CARBINE "carbine" Weapon(armed(Class::Carbine)), 1 260.0 3.2 (0x24262C 0x3E4048);
    SHOTGUN "shotgun" Weapon(armed(Class::Shotgun)), 1 140.0 3.4 (0x3A3C44 0x8A5A32);
    ARROW "arrow" Ammo, 64 0.6 0.05 (0xC8CED8 0xE4DCC8);
    ROUND "cartridge" Ammo, 128 0.8 0.02 (0xE0B050 0xB06A3A);
    SHELL "shotgun shell" Ammo, 64 1.2 0.05 (0xC83A2E 0xE0B050);
    // ---- medicine
    BANDAGE "bandage" Heal(Med::Bandage), 16 2.0 0.05 (0xF4F0E8 0xD83A3A);
    SPLINT "splint" Heal(Med::Splint), 8 2.0 0.3 (0xC8A264 0xF4F0E8);
    TOURNIQUET "tourniquet" Heal(Med::Tourniquet), 8 4.0 0.1 (0x4A5A3A 0x2A2A2E);
    SUTURES "suture kit" Heal(Med::Suture), 8 9.0 0.1 (0xD8E4E8 0x3A6AC8);
    ANTISEPTIC "antiseptic" Heal(Med::Antiseptic), 8 5.0 0.3 (0xC07A2A 0xF0E8D8);
    PAINKILLER "painkillers" Heal(Med::Painkiller), 16 4.0 0.05 (0xF4F4F8 0xE05A5A);
    MORPHINE "morphine" Heal(Med::Morphine), 8 18.0 0.05 (0xA8D8E8 0x5A6A7A);
    ANTIBIOTIC "antibiotics" Heal(Med::Antibiotic), 16 14.0 0.05 (0x5AC88A 0xF4F4F8);
    BLOOD_BAG "bag of blood" Heal(Med::Blood), 4 26.0 0.5 (0xA01828 0xF0E8E8);
    ANTIDOTE "antidote" Heal(Med::Antidote), 8 16.0 0.1 (0x8AE05A 0x3A7A2A);
    HERBS "healing herbs" Heal(Med::Herb), 32 1.4 0.05 (0x6AA84A 0x3A6A2A);
    SALVE "burn salve" Heal(Med::Salve), 8 5.0 0.2 (0xE8E0C0 0x7AA86A);
    STIMULANT "stimulant" Heal(Med::Stimulant), 8 15.0 0.05 (0xF0D040 0xD86A2A);
    SEDATIVE "sedative" Heal(Med::Sedative), 8 15.0 0.05 (0x7A6AC8 0x3A3A6A);
    POISON "poison" Heal(Med::Poison), 8 22.0 0.1 (0x4A8A3A 0x2A1E3A);
    // ---- seed
    WHEAT_SEED "wheat seed" Seed(WHEAT), 64 0.3 0.01 (0xD8AE4A 0x8A6A26);
    CARROT_SEED "carrot seed" Seed(block::CARROT), 64 0.4 0.01 (0xB07A3A 0x6A4A20);
    CORN_SEED "maize seed" Seed(CORN), 64 0.4 0.01 (0xF0C83A 0xB08A1E);
    TOMATO_SEED "tomato seed" Seed(TOMATO), 64 0.4 0.01 (0xE8D8A0 0xB05A3A);
    FLOWER_SEED "flower seed" Material, 64 3.0 0.01 (0xC8A0C0 0x6A5A3A);
    CUT_FLOWER "cut flower" Material, 16 4.0 0.03 (0xE070A0 0x4A8A3A);
    CARROT_ROOT "carrot" Food { food: 0.12, water: 0.04, wake: 0.0, drunk: 0.0 }, 64 0.6 0.1 (0xF08A2A 0x4A9A3A);
    MAIZE "ear of maize" Food { food: 0.16, water: 0.03, wake: 0.0, drunk: 0.0 }, 64 0.7 0.2 (0xF4D04A 0x5A9A3A);
    TOMATO_FRUIT "tomato" Food { food: 0.09, water: 0.08, wake: 0.0, drunk: 0.0 }, 64 0.6 0.1 (0xE03A2E 0x4A9A3A);
    BERRIES "berries" Food { food: 0.07, water: 0.06, wake: 0.0, drunk: 0.0 }, 64 0.4 0.05 (0xB02A5A 0x4A7A3A);
    MUSHROOM_CAP "mushroom" Food { food: 0.06, water: 0.02, wake: 0.0, drunk: 0.0 }, 64 0.7 0.05 (0xC8382E 0xF0E8D8);
    RATION "travel ration" Food { food: 0.42, water: 0.05, wake: 0.02, drunk: 0.0 }, 16 4.0 0.4 (0xB08A5A 0x6A4A2A);
    SLOP "nutrient slurry" Food { food: 0.30, water: 0.18, wake: 0.0, drunk: 0.0 }, 16 0.4 0.5 (0xC0A880 0x7A6A4A);
    // (add to the end: what is in people's pockets is saved by number)
    COLLAR "NPC collar" Use(Tool::Collar), 1 30.0 2.6 (0x6E747E 0x3C4048);
    // ---- more arms
    SHOCK_STICK "shock stick" Weapon(armed(Class::Stick)), 1 48.0 1.6 (0x9A5A38 0x9CD8FF);
    SMG "submachine gun" Weapon(armed(Class::Smg)), 1 210.0 2.6 (0x34363E 0x5A3A22);
    LONG_RIFLE "long rifle" Weapon(armed(Class::Long)), 1 380.0 5.2 (0x3A3C44 0x7A4A28);
    BLUNDERBUSS "blunderbuss" Weapon(armed(Class::Scatter)), 1 70.0 3.9 (0x6E6663 0x4A2A1B);
    ROTARY_GUN "rotary gun" Weapon(armed(Class::Rotary)), 1 620.0 11.0 (0xB97A4E 0x2A2421);
    THUMPER "thumper" Weapon(armed(Class::Thumper)), 1 420.0 4.2 (0x4B423C 0x5E3724);
    RAY_PISTOL "ray pistol" Weapon(armed(Class::Ray)), 1 520.0 0.8 (0x963334 0x4ED0D4);
    RAIL_GUN "rail gun" Weapon(armed(Class::Rail)), 1 980.0 5.4 (0x33505A 0x4ED0D4);
    ARC_THROWER "arc thrower" Weapon(armed(Class::Arc)), 1 460.0 4.0 (0x9D8C58 0x9CD8FF);
    FLAMER "flame thrower" Weapon(armed(Class::Flamer)), 1 360.0 8.0 (0xB97A4E 0xFF8A30);
    EMITTER "emitter" Weapon(armed(Class::Emitter)), 1 700.0 9.0 (0x6D8F8E 0xE04038);
    HATCHET "hatchet" Weapon(armed(Class::Hatchet)), 1 12.0 1.0 (0x98928F 0x5E3724);
    CLUB_BOARD "board with a nail in it" Weapon(armed(Class::Board)), 1 1.0 2.0 (0x887E6E 0x6E6663);
    SLEDGE "sledgehammer" Weapon(armed(Class::Sledge)), 1 24.0 5.5 (0x57504D 0x98774A);
    BILLHOOK "billhook" Weapon(armed(Class::Bill)), 1 14.0 2.4 (0x7A7472 0x98774A);
    WHIP "whip" Weapon(armed(Class::Whip)), 1 14.0 0.9 (0x5C3222 0x35190F);
    // ---- what they are fed with
    HEAVY_ROUND "heavy cartridge" Ammo, 96 1.6 0.04 (0xE0B050 0x8A6F5F);
    POWDER_SHOT "powder and shot" Ammo, 48 1.0 0.08 (0xD8C8A4 0x4A4A50);
    STAR_JAR "star jar" Ammo, 16 34.0 0.3 (0x4ED0D4 0x04262A);
    FUEL "fuel canister" Ammo, 8 9.0 1.2 (0xC83A2E 0x2A2826);
    BOMB "thumper bomb" Ammo, 24 7.0 0.3 (0x4A5A3A 0xE8B848);
    // ---- and what that is made of
    BRASS_CASE "brass case" Material, 128 0.1 0.01 (0xE0B050 0xA07A2E);
    HULL "spent shell" Material, 128 0.05 0.01 (0xC83A2E 0xE0B050);
    LEAD_BULLET "lead bullet" Material, 128 0.2 0.02 (0x7A7C84 0x5A5C64);
    LEAD_SHOT "lead shot" Material, 64 0.3 0.1 (0x7A7C84 0x5A5C64);
    PRIMER "primer" Material, 128 0.2 0.005 (0xC98551 0xE8D040);
    WADDING "wadding" Material, 64 0.1 0.01 (0xE4DCC8 0xB0A084);
    GUN_FLINT "gun flint" Material, 32 0.4 0.03 (0x4A4640 0x8A8474);
    CELL_CORE "cell core" Material, 32 3.0 0.1 (0x9CD8FF 0x1E2E3A);
    SPENT_CELL "spent cell" Material, 32 1.0 0.2 (0x3A4048 0x1E2E3A);
    STAR_GLASS "splinter of star glass" Material, 16 24.0 0.05 (0x66B6A0 0x1C524A);
    FUSE "fuse" Material, 64 0.3 0.01 (0xC8A264 0x3A3436);
    ARROWHEAD "arrowhead" Material, 64 0.3 0.02 (0xC8CED8 0x7A828E);
    FLETCHING "fletching" Material, 64 0.2 0.005 (0xEDE8DE 0xA83A2E);
    GUN_OIL "gun oil" Material, 16 3.0 0.2 (0xD8B45A 0x2E2A24);
    // ---- off animals
    PELT "fur pelt" Material, 32 7.0 0.6 (0x9A7048 0x6A4A2C);
    ANTLER "antler" Material, 16 5.0 0.8 (0xB89A6E 0x7E6240);
    HORN "horn" Material, 16 3.0 0.4 (0x6E5C44 0x3A2E22);
    IVORY "ivory" Material, 16 36.0 1.6 (0xF0E8D2 0xC4B48E);
    TALLOW "tallow" Material, 32 1.2 0.4 (0xEDE2BE 0xC2AE7C);
    SINEW "sinew" Material, 32 1.6 0.1 (0xE4D2B4 0xA88E6A);
    CLAW "claw" Material, 32 4.0 0.05 (0x3E342A 0x1E1814);
    VENOM "venom" Material, 16 14.0 0.05 (0xC8D24A 0x6E7A1E);
    MUSK "musk" Material, 16 18.0 0.05 (0x5E4028 0x34220F);
    SCALY "scaly hide" Material, 32 8.0 0.9 (0x6A7046 0x3E4428);
    CARAPACE "carapace" Material, 8 9.0 1.4 (0x7A5A34 0x4A341C);
    CHITIN "chitin" Material, 32 3.0 0.3 (0x3A2418 0x6E4426);
    QUILL "quill" Material, 64 0.8 0.02 (0xE4DCC8 0x2E241C);
    IRON_PLATE "iron scale" Material, 32 5.0 0.7 (0x4E4640 0x8A5A34);
    GUANO "guano" Material, 64 0.6 0.3 (0xD8D2BE 0x9A9276);
    DUNG "dung" Material, 64 0.2 0.4 (0x5A4428 0x3A2A16);
    // what androids are put together from. These are only the names of them: what one weighs and fetches is its own affair
    DROID_HEAD "android head" Part, 1 180.0 5.5 (0xD8D4CC 0x3A3E48);
    DROID_TORSO "android torso" Part, 1 95.0 26.0 (0xD8D4CC 0x3A3E48);
    DROID_ARM "android arm" Part, 1 40.0 4.5 (0xD8D4CC 0x3A3E48);
    DROID_LEG "android leg" Part, 1 40.0 8.0 (0xD8D4CC 0x3A3E48);
    // nine sentences of somebody's, and nobody (`life::double`)
    VOICE_BOX "voice box" Material, 1 12.0 0.6 (0x2E2A28 0xC89A48);
    // ---- made out of somebody, in the great works. What each of them really is stands on the page of its number (`life::wrought`)
    LATCHKEY "latchkey" Use(Tool::Latchkey), 1 8.0 0.7 (0xD8D4CC 0x2E2A28);
    HELVE_PICK "helve pick" Use(Tool::Pick), 1 7.0 3.1 (0xD8D4CC 0x2E2A28);
    HELVE_SHOVEL "helve shovel" Use(Tool::Shovel), 1 7.0 2.9 (0xD8D4CC 0x2E2A28);
    HELVE_AXE "helve axe" Use(Tool::Axe), 1 7.0 3.0 (0xD8D4CC 0x2E2A28);
    HELVE_HAMMER "helve hammer" Use(Tool::Hammer), 1 7.0 2.8 (0xD8D4CC 0x2E2A28);
    STITCH "stitch" Use(Tool::Needle), 1 8.0 0.8 (0xD8D4CC 0xC89A48);
    WALKING_STICK "walking stick" Use(Tool::Cane), 1 5.0 2.4 (0xD8D4CC 0xC89A48);
    BROLLY "brolly" Use(Tool::Brolly), 1 9.0 1.3 (0x4A5A78 0x2E2A28);
    HAND_LANTERN "hand lantern" Use(Tool::Lamp), 1 10.0 1.6 (0xF0C878 0xC89A48);
    LODESTAR "lodestar" Use(Tool::Compass), 1 11.0 0.3 (0xC89A48 0x3A8AA0);
    VALUER "valuer" Use(Tool::Scanner), 1 12.0 0.2 (0xC89A48 0x3A8AA0);
    // ---- out of a nest (`life/nest`): a stone that has grown out of somebody's blood, and what is spun there
    LODE "lode" Material, 64 48.0 0.03 (0xBE66F6 0x4A1E6E);
    LIVING_CORD "living cord" Material, 32 14.0 0.2 (0x6E3A4E 0x2A1620);
}

fn table() -> &'static HashMap<u16, Def> {
    static T: OnceLock<HashMap<u16, Def>> = OnceLock::new();
    T.get_or_init(|| {
        let mut m = HashMap::new();
        for (i, b) in BLOCKS.iter().enumerate().skip(1) {
            m.insert(i as u16, Def { name: b.name, kind: What::Block, stack: 64, value: b.cost.max(0.05), weight: 1.0, hue: (0, 0) });
        }
        for (i, p) in props::DEFS.iter().enumerate() {
            let kind = match p.what {
                Use::Eat(f) => What::Food { food: f, water: 0.02, wake: 0.0, drunk: 0.0 },
                Use::Drink(w, wake, drunk) if p.carry => What::Food { food: 0.02, water: w, wake, drunk },
                _ => What::Goods,
            };
            let vol = p.size[0] * p.size[1] * p.size[2] / 32768.0;
            m.insert(PROP0 + i as u16, Def { name: p.name, kind, stack: if p.carry { 16 } else { 1 }, value: p.value, weight: (vol * 60.0).clamp(0.1, 90.0), hue: (0, 0) });
        }
        for (i, d) in wardrobe::DEFS.iter().enumerate() {
            m.insert(WEAR0 + i as u16, Def { name: d.name, kind: What::Wear, stack: 1, value: d.price, weight: 0.3 + d.armor * 6.0 + d.warm, hue: (0, 0) });
        }
        m
    })
}

pub fn def(id: u16) -> &'static Def {
    if (THING0..WEAR0).contains(&id) {
        return &THINGS[((id - THING0) as usize).min(THINGS.len() - 1)];
    }
    table().get(&id).unwrap_or(&THINGS[1])
}
pub fn exists(id: u16) -> bool {
    if (THING0..WEAR0).contains(&id) { ((id - THING0) as usize) < THINGS.len() } else { table().contains_key(&id) }
}
pub fn by_name(n: &str) -> Option<u16> {
    static M: OnceLock<HashMap<&'static str, u16>> = OnceLock::new();
    M.get_or_init(|| {
        let mut m = HashMap::new();
        // later kinds win only where the name is free
        for i in all() {
            m.entry(def(i).name).or_insert(i);
        }
        m
    })
    .get(n)
    .copied()
}
/// Every item there is, tools and goods before raw blocks.
pub fn all() -> impl Iterator<Item = u16> {
    (0..THINGS.len() as u16).map(|i| THING0 + i).chain((0..props::DEFS.len() as u16).map(|i| PROP0 + i)).chain(1..BLOCKS.len() as u16).chain((0..wardrobe::DEFS.len() as u16).map(|i| WEAR0 + i))
}
/// So many of something, as a person would say it: "a fishing rod", "nine loaves of
/// bread", "four measures of flour".
pub fn some(n: u16, name: &str) -> String {
    const WORDS: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    const MASS: &[&str] = &["flour", "salt", "sugar", "honey", "cloth", "thread", "leather", "raw hide", "coal", "grain", "wool", "paper", "parchment", "gunpowder", "plaster", "ink", "soap", "beeswax", "dye", "milk", "wire", "glassware", "scrap metal", "oil", "glass", "healing herbs", "sulphur", "scrap", "ash", "clay", "sand", "marrow"];
    let count = WORDS.get(n as usize).map_or_else(|| n.to_string(), |w| w.to_string());
    if MASS.contains(&name) || name.ends_with("planks") {
        return if n == 1 { format!("a measure of {name}") } else { format!("{count} measures of {name}") };
    }
    if n == 1 {
        // (a dish of pears is one dish)
        let head = name.split_once(" of ").map_or(name, |q| q.0);
        return if head.ends_with('s') && !head.ends_with("ss") { format!("some {name}") } else { format!("{} {name}", if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }) };
    }
    let (head, rest) = name.split_once(" of ").map_or((name, String::new()), |(a, b)| (a, format!(" of {b}")));
    let more = match head {
        h if h.ends_with('s') && !h.ends_with("ss") || h.ends_with("fish") => h.to_string(),
        h if h.ends_with("fe") => format!("{}ves", &h[..h.len() - 2]),
        h if h.ends_with("af") || h.ends_with("lf") => format!("{}ves", &h[..h.len() - 1]),
        h if h.ends_with('y') && !h.ends_with(['a', 'e', 'o', 'u']) && !["ay", "ey", "oy"].iter().any(|e| h.ends_with(e)) => format!("{}ies", &h[..h.len() - 1]),
        h if h.ends_with("ss") || h.ends_with('x') || h.ends_with("ch") || h.ends_with("sh") || h.ends_with("to") => format!("{h}es"),
        h => format!("{h}s"),
    };
    format!("{count} {more}{rest}")
}
pub fn prop_of(id: u16) -> Option<u16> {
    (PROP0..THING0).contains(&id).then(|| id - PROP0).filter(|k| (*k as usize) < props::DEFS.len())
}
pub const fn goods(kind: u16) -> u16 {
    PROP0 + kind
}

/// Which part of an android an item is. (There is one name for an arm, whichever side it goes on.)
pub fn seat_of(id: u16) -> Option<Seat> {
    match id { DROID_HEAD => Some(Seat::Head), DROID_TORSO => Some(Seat::Torso), DROID_ARM => Some(Seat::ArmR), DROID_LEG => Some(Seat::LegR), _ => None }
}
/// What stays where it fell until somebody bends down for it, and is not walked into the bag like a lump of coal: a weapon, and
/// anything that was a piece of somebody.
pub fn stays(id: u16) -> bool {
    class_of(id).is_some() || seat_of(id).is_some() || wrought::wares::is_ware(id)
}

/// Which kind of weapon an item is.
pub fn class_of(id: u16) -> Option<Class> {
    static M: OnceLock<HashMap<u16, Class>> = OnceLock::new();
    M.get_or_init(|| Class::ALL.iter().map(|c| (id_of(*c), *c)).collect()).get(&id).copied()
}
/// And which item a kind of weapon is.
pub const fn id_of(c: Class) -> u16 {
    match c {
        Class::Pistol => PISTOL, Class::Revolver => REVOLVER, Class::Smg => SMG, Class::Carbine => CARBINE, Class::Rifle => RIFLE, Class::Long => LONG_RIFLE, Class::Shotgun => SHOTGUN, Class::Scatter => BLUNDERBUSS,
        Class::Rotary => ROTARY_GUN, Class::Thumper => THUMPER, Class::Ray => RAY_PISTOL, Class::Rail => RAIL_GUN, Class::Arc => ARC_THROWER, Class::Flamer => FLAMER, Class::Emitter => EMITTER, Class::Bow => BOW,
        Class::Crossbow => CROSSBOW, Class::Knife => KNIFE, Class::Cleaver => CLEAVER, Class::Scalpel => SCALPEL, Class::Sword => SWORD, Class::Curved => KATANA, Class::Great => GREATSWORD, Class::Hatchet => HATCHET,
        Class::Mace => MACE, Class::Cudgel => CUDGEL, Class::Board => CLUB_BOARD, Class::Sledge => SLEDGE, Class::Spear => SPEAR, Class::Bill => BILLHOOK, Class::Whip => WHIP, Class::Baton => BATON, Class::Prod => PROD,
        Class::Stick => SHOCK_STICK,
    }
}

/// Some number of one thing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stack {
    pub id: u16,
    pub n: u16,
    /// 1 fine .. 5 ruined
    #[serde(default = "one")]
    pub q: u8,
    /// rounds in a gun, fill of a cup, seed of a flower
    #[serde(default)]
    pub data: u32,
    /// The particular garment, when it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wear: Option<Garment>,
    /// Text on it: letters, books, tags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Who it belongs to, if that is not whoever holds it.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub owner: u32,
    /// Of a piece of furniture: whose make, how good, and which copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub make: Option<[u32; 3]>,
    /// Of a weapon: which one. (`data` is how many are in it.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece: Option<Piece>,
    /// Of a piece of an android: which one, and what is still fitted to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lump: Option<Box<Lump>>,
    /// Of a block: how it has been cut (`block::cut`), and it goes down the way it is cut. Nought is whole.
    #[serde(default, skip_serializing_if = "whole")]
    pub cut: u8,
    /// The number on it, if it was made out of somebody: there is a page about it (`life::wrought`). A garment and a weapon carry
    /// theirs themselves, and a piece of furniture has it for the number of its copy: ask `no`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub wrought: u32,
}
fn whole(v: &u8) -> bool {
    *v == 0
}
/// What `data` says of a cup that is empty and clean.
pub const WASHED: u32 = 999;
fn one() -> u8 {
    1
}
fn is_zero(v: &u32) -> bool {
    *v == 0
}
/// What a block is called when it has been cut (`block::cut`).
const CUTS: [&str; 13] = ["", "slab", "stair", "half wall", "wall", "fence", "beam", "post", "pane", "sheet", "mat", "ceiling sheet", "pole"];
impl Stack {
    pub fn new(id: u16, n: u16) -> Stack {
        // (a weapon that nobody has said anything more about is a plain one, and as full as those are)
        let data = match def(id).kind { What::Weapon(_) => class_of(id).map_or(0, |c| Piece::plain(c).facts().load as u32), What::Food { .. } => 100, _ => 0 };
        // (and an arm that nobody has said anything more about is as plain an arm as there is)
        let lump = seat_of(id).map(|s| Box::new(Lump::from(Limb::new(droid::Class::Basic, 0, s, id as u32))));
        Stack { id, n, q: 1, data, wear: None, text: None, owner: 0, make: None, piece: None, lump, cut: 0, wrought: 0 }
    }
    /// A piece of an android, with whatever is still fitted to it.
    pub fn part(l: Lump) -> Stack {
        let id = match l.limb.seat { Seat::Head => DROID_HEAD, Seat::Torso => DROID_TORSO, s if s.arm() => DROID_ARM, _ => DROID_LEG };
        Stack { id, n: 1, q: 6 - l.limb.grade.clamp(1, 5), data: 0, wear: None, text: None, owner: 0, make: None, piece: None, lump: Some(Box::new(l)), cut: 0, wrought: 0 }
    }
    /// A weapon out of the smith's hands, with as much in it as it holds.
    pub fn armed(p: Piece) -> Stack {
        Stack { data: p.facts().load as u32, q: 1 + p.worn / 21, piece: Some(p), ..Stack::new(id_of(p.class), 1) }
    }
    /// Which weapon this is. One that nobody has said anything about is as plain as they come.
    pub fn arms(&self) -> Option<Piece> {
        self.piece.or_else(|| class_of(self.id).map(Piece::plain))
    }
    pub fn facts(&self) -> Option<std::sync::Arc<bloom_arms::Weapon>> {
        self.arms().map(|p| p.facts())
    }
    /// What it does in a fight, whoever has it.
    pub fn arm(&self) -> Option<Arm> {
        let p = self.arms()?;
        let w = p.facts();
        Some(Arm { how: w.harm, damage: w.damage, reach: w.reach, pace: w.pace, ammo: feed(p.class), load: w.load, spread: w.spread, pellets: w.pellets, two: p.class.two(), noise: w.noise, flies: p.class.flies(), speed: w.speed, kick: w.kick, reload: w.reload, extra: w.extra, jam: w.jam, knack: w.knack, brawn: w.brawn, piece: Some(p) })
    }
    pub fn garment(g: Garment) -> Stack {
        Stack { id: WEAR0 + g.def, n: 1, q: g.quality, data: 0, wear: Some(g), text: None, owner: 0, make: None, piece: None, lump: None, cut: 0, wrought: 0 }
    }
    pub fn def(&self) -> &'static Def {
        def(self.id)
    }
    /// The number of what was made out of somebody, whichever way it is carried; nought is anything else.
    pub fn no(&self) -> u32 {
        [self.wrought, self.wear.as_ref().map_or(0, |g| g.wrought), self.piece.map_or(0, |p| p.wrought), self.make.filter(|_| wrought::wares::is_fixture(self.id)).map_or(0, |m| m[2])].into_iter().find(|n| *n != 0).unwrap_or(0)
    }
    /// A collar that is round somebody's neck, and a head with somebody in it: the things in a bag that cannot leave it like
    /// any other. (Whoever is in that head has gone nowhere: `Droid::berth` says where they are.)
    pub fn locked(&self) -> bool {
        self.id == COLLAR && self.data != 0 || self.lump.as_ref().is_some_and(|l| l.limb.soul != 0)
    }
    /// Kilograms, all of it.
    pub fn mass(&self) -> f32 {
        self.lump.as_ref().map_or(self.def().weight, |l| l.mass()) * self.n as f32
    }
    /// What somebody who did not know what it was has written on the ticket, and what they want for it.
    pub fn ticket(&self) -> Option<(&str, f32)> {
        let t = self.text.as_deref().filter(|_| self.piece.is_some())?;
        Some((t, 5.0 + (crate::rng::hash_str(3, t) % 38) as f32))
    }
    pub fn name(&self) -> String {
        match &self.wear {
            Some(g) => g.label(),
            None if self.ticket().is_some() => self.text.clone().unwrap_or_default(),
            None if self.piece.is_some() => self.facts().map_or_else(String::new, |w| w.name.clone()),
            None if self.lump.is_some() => self.lump.as_ref().map_or_else(String::new, |l| l.label()),
            // (what stands on the plate goes with it wherever it goes)
            None if self.wrought != 0 => match &self.text { Some(t) => format!("{} \"{t}\"", self.def().name), None => format!("{} No. {}", self.def().name, self.wrought) },
            None if self.drained() => props::empty(self.def().name),
            None => match CUTS.get(self.cut as usize) {
                // (a carpet is one already)
                Some(c) if !c.is_empty() && !self.def().name.ends_with(c) && !(self.cut == 10 && self.def().name.contains("carpet")) => format!("{} {c}", self.def().name),
                _ => self.def().name.to_string(),
            },
        }
    }
    /// Of a piece of furniture: whose make it is, how fine, and which copy of it, if it has ever been anywhere.
    pub fn made(&self) -> Option<[u32; 3]> {
        self.make.filter(|_| prop_of(self.id).is_some())
    }
    /// What it looks like in the hand, on the ground and in a slot: the item, and how it has been cut.
    pub fn look(&self) -> u32 {
        self.id as u32 | (self.cut as u32) << 16
    }
    /// So many of it, as a person would say it: "two loaves of bread", "a No. 4 Bellows Gun", "Old Mercy".
    pub fn said(&self) -> String {
        match self.facts() { Some(w) if self.n < 2 => bloom_arms::name::called(&w), _ => some(self.n, &self.name()) }
    }
    /// A cup with nothing in it.
    pub fn drained(&self) -> bool {
        matches!(self.data, 0 | WASHED) && matches!(self.def().kind, What::Food { .. })
    }
    pub fn value(&self) -> f32 {
        if let Some((_, v)) = self.ticket() {
            return v;
        }
        if self.no() != 0 {
            return wrought::wares::resale(self);
        }
        if let Some(w) = self.facts().filter(|_| self.piece.is_some()) {
            return w.value;
        }
        if let Some(l) = &self.lump {
            return l.worth();
        }
        let worn = [1.0, 0.8, 0.55, 0.3, 0.12][(self.q.clamp(1, 5) - 1) as usize];
        self.def().value * worn * if self.drained() { 0.4 } else { 1.0 }
    }
    /// Goods lose a grade every time they change hands.
    pub fn trade(&mut self) {
        // (what was somebody wears by being used, and not by being sold)
        if self.no() != 0 {
            return;
        }
        if matches!(self.def().kind, What::Goods | What::Use(_) | What::Weapon(_) | What::Wear) {
            self.q = (self.q + 1).min(5);
            if let Some(p) = &mut self.piece {
                // (a good one is not half worn out for having been in a shop window)
                p.worn = (p.worn + 4).min(100);
                self.q = 1 + p.worn / 21;
                // whatever it was sold as, whoever has it now can look at it for themselves
                self.text = None;
            }
            if let Some(g) = &mut self.wear {
                g.trade();
            }
        }
    }
    /// Will it go on the same pile?
    pub fn joins(&self, o: &Stack) -> bool {
        self.wrought == 0 && o.wrought == 0 && self.id == o.id && self.q == o.q && self.wear.is_none() && o.wear.is_none() && self.lump.is_none() && o.lump.is_none() && self.text == o.text && self.owner == o.owner && self.make == o.make && self.piece == o.piece && self.cut == o.cut && self.def().stack > 1 && self.data == o.data
    }
}

/// Slots that hold stacks: pockets, chests, shelves.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bag {
    pub slots: Vec<Option<Stack>>,
}
impl Bag {
    pub fn sized(n: usize) -> Bag {
        Bag { slots: vec![None; n] }
    }
    pub fn iter(&self) -> impl Iterator<Item = &Stack> {
        self.slots.iter().flatten()
    }
    pub fn count(&self, id: u16) -> u32 {
        self.iter().filter(|s| s.id == id && s.no() == 0).map(|s| s.n as u32).sum()
    }
    pub fn find(&self, f: impl Fn(&Stack) -> bool) -> Option<usize> {
        self.slots.iter().position(|s| s.as_ref().is_some_and(&f))
    }
    /// Where a stack goes that is sent across: on a pile of its like that has room, or else into the first empty place. Onto anything
    /// else it would only change places with that.
    pub fn place_for(&self, s: &Stack) -> Option<usize> {
        let max = s.def().stack;
        self.slots.iter().position(|t| t.as_ref().is_some_and(|t| t.joins(s) && t.n < max)).or_else(|| self.slots.iter().position(|t| t.is_none()))
    }
    /// Put something in; what does not fit comes back.
    pub fn add(&mut self, mut s: Stack) -> Option<Stack> {
        let max = s.def().stack;
        for t in self.slots.iter_mut().flatten() {
            if t.joins(&s) && t.n < max {
                let k = (max - t.n).min(s.n);
                t.n += k;
                s.n -= k;
                if s.n == 0 {
                    return None;
                }
            }
        }
        while s.n > 0 {
            let Some(t) = self.slots.iter_mut().find(|t| t.is_none()) else { return Some(s) };
            let k = s.n.min(max.max(1));
            *t = Some(Stack { n: k, ..s.clone() });
            s.n -= k;
        }
        None
    }
    pub fn give(&mut self, id: u16, n: u16) {
        let _ = self.add(Stack::new(id, n));
    }
    /// Remove up to `n`; says how many were really there.
    pub fn take(&mut self, id: u16, n: u16) -> u16 {
        let mut left = n;
        for t in &mut self.slots {
            if let Some(s) = t {
                if s.id == id && s.no() == 0 {
                    let k = s.n.min(left);
                    s.n -= k;
                    left -= k;
                    if s.n == 0 {
                        *t = None;
                    }
                    if left == 0 {
                        break;
                    }
                }
            }
        }
        n - left
    }
    /// The same, but it is the things themselves one gets, and not so many of their kind.
    pub fn pull(&mut self, id: u16, n: u16) -> Vec<Stack> {
        let (mut left, mut out) = (n, vec![]);
        for t in &mut self.slots {
            if left == 0 {
                break;
            }
            let Some(s) = t.as_mut().filter(|s| s.id == id && s.no() == 0) else { continue };
            let k = s.n.min(left);
            out.push(Stack { n: k, ..s.clone() });
            s.n -= k;
            left -= k;
            if s.n == 0 {
                *t = None;
            }
        }
        out
    }
    /// Put everything from a slot on in order: like with like, what one reaches for first, and
    /// half-empty stacks poured together.
    pub fn tidy(&mut self, from: usize) {
        let from = from.min(self.slots.len());
        let mut v: Vec<Stack> = self.slots[from..].iter_mut().filter_map(Option::take).collect();
        let rank = |w: What| match w {
            What::Weapon(_) => 0, What::Ammo => 1, What::Use(_) => 2, What::Heal(_) => 3, What::Food { .. } => 4, What::Block => 5, What::Goods => 6, What::Material => 7, What::Seed(_) => 8, What::Wear => 9, What::Coin => 10, What::Part => 11,
        };
        // (one revolver is not like another: by what it is called, then, and the fuller of two first)
        let own = |s: &Stack| s.piece.map(|p| p.seed).or(s.lump.as_ref().map(|l| l.limb.seed)).map(|seed| (s.name(), std::cmp::Reverse(s.data), seed));
        v.sort_by(|a, b| (rank(a.def().kind), a.def().name, a.id, a.cut, a.q).cmp(&(rank(b.def().kind), b.def().name, b.id, b.cut, b.q)).then(b.n.cmp(&a.n)).then_with(|| own(a).cmp(&own(b))));
        let mut out: Vec<Stack> = vec![];
        for mut s in v {
            let max = s.def().stack.max(1);
            for t in &mut out {
                if t.joins(&s) && t.n < max {
                    let k = (max - t.n).min(s.n);
                    t.n += k;
                    s.n -= k;
                }
            }
            if s.n > 0 {
                out.push(s);
            }
        }
        for (t, s) in self.slots[from..].iter_mut().zip(out) {
            *t = Some(s);
        }
    }
    pub fn weight(&self) -> f32 {
        self.iter().map(|s| s.mass()).sum()
    }
    pub fn worth(&self) -> f32 {
        self.iter().map(|s| s.value() * s.n as f32).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(|s| s.is_none())
    }
}

/// Boards are boards: whatever asks for oak is content with any of them, or nobody could make so much as
/// a workbench in a country where only redwoods grow.
const BOARDS: [Id; 7] = [OAK, BIRCH, SPRUCE, DARK_OAK, CHERRY, TEAK, GREY_WOOD];
pub fn will_do(want: u16, have: u16) -> bool {
    want == have || want == OAK && BOARDS.contains(&have)
}
impl Bag {
    /// How many there are of what a recipe asks for, and of whatever would do instead. (Here, in `count` and in whatever takes by
    /// kind, a thing with a number on it is not one of its kind: nobody pays with it by accident, and no recipe eats it.)
    pub fn enough(&self, want: u16) -> u32 {
        self.iter().filter(|s| will_do(want, s.id) && s.no() == 0).map(|s| s.n as u32).sum()
    }
    /// Take what a recipe asks for: the very thing first, then what would do instead.
    pub fn spend(&mut self, want: u16, n: u16) -> u16 {
        let mut got = self.take(want, n);
        for b in BOARDS.into_iter().filter(|b| *b != want && will_do(want, *b)) {
            got += self.take(b, n - got);
        }
        got
    }
}

/// How something is made. `station` 0 is by hand, in the two-by-two of one's lap.
pub struct Recipe {
    pub station: Id,
    pub take: &'static [(u16, u16)],
    pub make: (u16, u16),
    pub secs: f32,
    pub skill: Skill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Skill { Craft, Metal, Cook, Farm, Medicine, Trade, Talk, Fight, Aim, Stealth, Science, Art, Build, Animals, Faith, Endure }
impl Skill {
    pub const ALL: [Skill; 16] = [
        Skill::Craft, Skill::Metal, Skill::Cook, Skill::Farm, Skill::Medicine, Skill::Trade, Skill::Talk, Skill::Fight, Skill::Aim, Skill::Stealth, Skill::Science,
        Skill::Art, Skill::Build, Skill::Animals, Skill::Faith, Skill::Endure,
    ];
    pub fn name(self) -> &'static str {
        ["craft", "metalwork", "cooking", "farming", "medicine", "trade", "talk", "fighting", "marksmanship", "stealth", "science", "art", "building", "animals", "faith", "endurance"][self as usize]
    }
}

use props::p;
const fn g(k: u16) -> u16 {
    PROP0 + k
}
macro_rules! recipes {
    ($($st:expr, [$($i:expr => $n:literal),*] -> $o:expr => $m:literal, $s:literal $k:ident;)*) => {
        pub static RECIPES: &[Recipe] = &[$(Recipe { station: $st, take: &[$(($i, $n)),*], make: ($o, $m), secs: $s, skill: Skill::$k }),*];
    };
}
recipes! {
    // by hand
    0, [OAK_LOG => 1] -> OAK => 4, 2.0 Craft;
    0, [BIRCH_LOG => 1] -> BIRCH => 4, 2.0 Craft;
    0, [SPRUCE_LOG => 1] -> SPRUCE => 4, 2.0 Craft;
    0, [DARK_LOG => 1] -> DARK_OAK => 4, 2.0 Craft;
    0, [CHERRY_LOG => 1] -> CHERRY => 4, 2.0 Craft;
    0, [OAK => 2] -> STICK => 4, 1.0 Craft;
    0, [SPRUCE => 2] -> STICK => 4, 1.0 Craft;
    0, [STICK => 1, COAL => 1] -> TORCH => 4, 1.0 Craft;
    0, [STICK => 1, CHARCOAL => 1] -> TORCH => 4, 1.0 Craft;
    0, [OAK => 4] -> ST_WORKBENCH => 1, 4.0 Craft;
    0, [STICK => 3] -> CUDGEL => 1, 2.0 Craft;
    0, [STICK => 4, COBBLE => 4] -> g(p::CAMPFIRE) => 1, 3.0 Craft;
    0, [CLOTH => 1] -> BANDAGE => 3, 2.0 Medicine;
    0, [STICK => 2, CLOTH => 1] -> SPLINT => 2, 2.0 Medicine;
    0, [HERBS => 3] -> SALVE => 1, 3.0 Medicine;
    0, [WOOL => 2] -> THREAD => 4, 2.0 Craft;
    0, [THREAD => 6] -> ROPE_COIL => 1, 4.0 Craft;
    0, [GRAIN => 1] -> WHEAT_SEED => 2, 1.0 Farm;
    0, [HAY => 4] -> g(p::COT) => 1, 3.0 Craft;
    // what goes into weapons, put together in one's lap; and taken apart again
    0, [WOOL => 1] -> WADDING => 12, 1.5 Craft;
    0, [FEATHER => 2] -> FLETCHING => 4, 1.5 Craft;
    0, [GUN_FLINT => 1] -> ARROWHEAD => 2, 2.0 Craft;
    0, [STICK => 1, ARROWHEAD => 2, FLETCHING => 2] -> ARROW => 2, 2.0 Craft;
    0, [LEAD_SHOT => 1, WADDING => 1, GUNPOWDER => 1] -> POWDER_SHOT => 4, 2.0 Craft;
    0, [ROUND => 3] -> GUNPOWDER => 1, 1.5 Craft;
    0, [HEAVY_ROUND => 2] -> GUNPOWDER => 1, 1.5 Craft;
    0, [SHELL => 2] -> GUNPOWDER => 1, 1.5 Craft;
    // what the farther country gives: every log splits into the boards nearest to it
    0, [PINE_LOG => 1] -> SPRUCE => 4, 2.0 Craft;
    0, [REDWOOD_LOG => 1] -> TEAK => 4, 2.0 Craft;
    0, [JUNGLE_LOG => 1] -> TEAK => 4, 2.0 Craft;
    0, [MANGROVE_LOG => 1] -> TEAK => 4, 2.0 Craft;
    0, [ACACIA_LOG => 1] -> OAK => 4, 2.0 Craft;
    0, [WILLOW_LOG => 1] -> BIRCH => 4, 2.0 Craft;
    0, [JACARANDA_LOG => 1] -> BIRCH => 4, 2.0 Craft;
    0, [PALM_LOG => 1] -> BIRCH => 3, 2.0 Craft;
    0, [DEAD_LOG => 1] -> GREY_WOOD => 4, 2.0 Craft;
    0, [BAMBOO => 1] -> STICK => 4, 1.0 Craft;
    0, [BAMBOO => 4] -> BAMBOO_WALL => 2, 3.0 Craft;
    0, [SALT_CRUST => 1] -> SALT_LUMP => 3, 2.0 Craft;
    0, [ALOE_BLOOM => 2] -> SALVE => 1, 3.0 Medicine;
    0, [HANGING_MOSS => 3] -> BANDAGE => 2, 3.0 Medicine;
    0, [AGAVE => 1] -> THREAD => 4, 3.0 Craft;
    0, [SEAGRASS => 6] -> ROPE_COIL => 1, 5.0 Craft;
    // workbench
    ST_WORKBENCH, [STICK => 2, COBBLE => 3] -> PICKAXE => 1, 5.0 Craft;
    ST_WORKBENCH, [STICK => 2, COBBLE => 2] -> AXE => 1, 5.0 Craft;
    ST_WORKBENCH, [STICK => 2, COBBLE => 1] -> SHOVEL => 1, 4.0 Craft;
    ST_WORKBENCH, [STICK => 2, COBBLE => 1, THREAD => 1] -> HOE => 1, 4.0 Craft;
    ST_WORKBENCH, [STICK => 3, THREAD => 3] -> BOW => 1, 6.0 Craft;
    ST_WORKBENCH, [STICK => 3, THREAD => 2] -> ROD => 1, 5.0 Craft;
    ST_WORKBENCH, [STICK => 4, NAILS => 1] -> ARROW => 12, 5.0 Craft;
    ST_WORKBENCH, [OAK => 8] -> ST_CHEST => 1, 6.0 Craft;
    ST_WORKBENCH, [OAK => 4, IRON_INGOT => 1] -> SLUICE => 2, 7.0 Build;
    ST_ANVIL, [IRON_INGOT => 2, GEAR => 1] -> ST_LEVER => 1, 7.0 Metal;
    ST_WORKBENCH, [OAK => 6] -> DOOR_OAK => 2, 5.0 Craft;
    ST_WORKBENCH, [STICK => 7] -> LADDER => 3, 3.0 Craft;
    ST_WORKBENCH, [OAK => 3] -> g(p::STOOL) => 1, 5.0 Craft;
    ST_WORKBENCH, [OAK => 4, NAILS => 4] -> g(p::CHAIR) => 1, 7.0 Craft;
    ST_WORKBENCH, [OAK => 6, NAILS => 6] -> g(p::TABLE) => 1, 9.0 Craft;
    ST_WORKBENCH, [OAK => 8, NAILS => 8, CLOTH => 3] -> g(p::BED) => 1, 12.0 Craft;
    ST_WORKBENCH, [OAK => 10, NAILS => 8] -> g(p::BOOKCASE) => 1, 12.0 Craft;
    ST_WORKBENCH, [OAK => 6, IRON_INGOT => 1] -> g(p::BARREL) => 1, 8.0 Craft;
    ST_WORKBENCH, [OAK => 4] -> CRATE => 2, 4.0 Craft;
    ST_WORKBENCH, [IRON_INGOT => 1, TORCH => 1, GLASS => 1] -> LANTERN => 2, 5.0 Craft;
    ST_WORKBENCH, [COAL => 1, SULFUR => 1] -> GUNPOWDER => 3, 4.0 Science;
    ST_WORKBENCH, [COPPER_INGOT => 1, GUNPOWDER => 2] -> ROUND => 12, 5.0 Metal;
    ST_WORKBENCH, [PAPER_SHEET => 1, GUNPOWDER => 3, SCRAP => 1] -> SHELL => 6, 5.0 Metal;
    // whoever picks up after themselves makes two out of one: a case is good for a dozen times
    ST_WORKBENCH, [BRASS_CASE => 10, LEAD_BULLET => 10, PRIMER => 10, GUNPOWDER => 1] -> ROUND => 10, 5.0 Metal;
    ST_WORKBENCH, [BRASS_CASE => 8, LEAD_BULLET => 8, PRIMER => 8, GUNPOWDER => 2] -> HEAVY_ROUND => 8, 6.0 Metal;
    ST_WORKBENCH, [HULL => 6, LEAD_SHOT => 3, WADDING => 6, PRIMER => 6, GUNPOWDER => 1] -> SHELL => 6, 5.0 Metal;
    ST_WORKBENCH, [SPENT_CELL => 1, CELL_CORE => 1] -> CELL => 1, 3.0 Science;
    ST_WORKBENCH, [IRON_INGOT => 1, GUNPOWDER => 3, FUSE => 2, PRIMER => 2] -> BOMB => 2, 8.0 Metal;
    ST_WORKBENCH, [STICK => 6, ARROWHEAD => 12, FLETCHING => 12] -> ARROW => 12, 5.0 Craft;
    ST_WORKBENCH, [COPPER_INGOT => 1, SULFUR => 1] -> PRIMER => 30, 6.0 Science;
    ST_WORKBENCH, [PAPER_SHEET => 1] -> WADDING => 8, 3.0 Craft;
    ST_WORKBENCH, [THREAD => 2, GUNPOWDER => 1] -> FUSE => 14, 4.0 Science;
    ST_WORKBENCH, [COBBLE => 2] -> GUN_FLINT => 3, 4.0 Craft;
    ST_WORKBENCH, [OIL => 1, WAX => 1] -> GUN_OIL => 2, 4.0 Craft;
    ST_WORKBENCH, [SPRUCE => 4, STICK => 4] -> ST_LOOM => 1, 12.0 Craft;
    ST_WORKBENCH, [OAK => 5, IRON_INGOT => 2] -> ST_SAW => 1, 12.0 Craft;
    ST_WORKBENCH, [OAK => 6, LEATHER => 1] -> ST_BOARD => 1, 8.0 Craft;
    // saw
    ST_SAW, [OAK_LOG => 1] -> OAK => 6, 2.0 Craft;
    ST_SAW, [SPRUCE_LOG => 1] -> SPRUCE => 6, 2.0 Craft;
    ST_SAW, [DARK_LOG => 1] -> DARK_OAK => 6, 2.0 Craft;
    ST_SAW, [PINE_LOG => 1] -> SPRUCE => 6, 2.0 Craft;
    ST_SAW, [REDWOOD_LOG => 1] -> TEAK => 6, 2.0 Craft;
    ST_SAW, [JUNGLE_LOG => 1] -> TEAK => 6, 2.0 Craft;
    ST_SAW, [MANGROVE_LOG => 1] -> TEAK => 6, 2.0 Craft;
    ST_SAW, [ACACIA_LOG => 1] -> OAK => 6, 2.0 Craft;
    ST_SAW, [WILLOW_LOG => 1] -> BIRCH => 6, 2.0 Craft;
    ST_SAW, [JACARANDA_LOG => 1] -> BIRCH => 6, 2.0 Craft;
    ST_SAW, [OAK => 1] -> STICK => 6, 1.0 Craft;
    ST_SAW, [OAK => 8, CLOTH => 4, NAILS => 6] -> g(p::ARMCHAIR) => 1, 14.0 Craft;
    ST_SAW, [DARK_OAK => 10, NAILS => 8] -> g(p::WARDROBE) => 1, 14.0 Craft;
    ST_SAW, [OAK => 8, NAILS => 6] -> g(p::DRESSER) => 1, 12.0 Craft;
    ST_SAW, [OAK => 2] -> g(p::TOY) => 1, 6.0 Art;
    // forge and anvil
    ST_FORGE, [ORE_IRON => 1, COAL => 1] -> IRON_INGOT => 2, 6.0 Metal;
    ST_FORGE, [ORE_COPPER => 1, COAL => 1] -> COPPER_INGOT => 2, 6.0 Metal;
    ST_FORGE, [ORE_SILVER => 1, COAL => 1] -> SILVER_INGOT => 1, 7.0 Metal;
    ST_FORGE, [ORE_GOLD => 1, COAL => 1] -> GOLD_INGOT => 1, 8.0 Metal;
    ST_FORGE, [IRON_INGOT => 2, COAL => 1] -> STEEL_INGOT => 2, 8.0 Metal;
    ST_FORGE, [SCRAP => 4, COAL => 1] -> IRON_INGOT => 1, 6.0 Metal;
    ST_FORGE, [OAK_LOG => 2] -> CHARCOAL => 4, 6.0 Metal;
    ST_FORGE, [SCRAP => 3, COAL => 1] -> LEAD_BULLET => 16, 5.0 Metal;
    ST_FORGE, [SCRAP => 3, COAL => 1] -> LEAD_SHOT => 10, 5.0 Metal;
    ST_FORGE, [BRASS_CASE => 40] -> COPPER_INGOT => 1, 5.0 Metal;
    ST_FORGE, [PINE_LOG => 2] -> CHARCOAL => 3, 6.0 Metal;
    ST_FORGE, [PEAT => 3] -> CHARCOAL => 2, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1] -> NAILS => 24, 4.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1, STICK => 1] -> KNIFE => 1, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2, STICK => 1] -> CLEAVER => 1, 7.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 3, LEATHER => 1] -> SWORD => 1, 14.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 4, LEATHER => 1, THREAD => 2] -> KATANA => 1, 18.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 6, LEATHER => 2] -> GREATSWORD => 1, 20.0 Metal;
    ST_ANVIL, [IRON_INGOT => 3, STICK => 1] -> MACE => 1, 10.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1, STICK => 3] -> SPEAR => 1, 8.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2, STICK => 1] -> HAMMER => 1, 7.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 1, STICK => 1] -> SAW => 1, 7.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1, STICK => 1, THREAD => 1] -> SICKLE => 1, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2] -> SHEARS => 1, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2] -> CUFFS => 1, 7.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1] -> LOCKPICK => 3, 5.0 Metal;
    ST_ANVIL, [COPPER_INGOT => 1] -> GEAR => 2, 5.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 1] -> SPRING => 3, 5.0 Metal;
    ST_ANVIL, [COPPER_INGOT => 1] -> WIRE => 6, 4.0 Metal;
    ST_ANVIL, [COPPER_INGOT => 1] -> BRASS_CASE => 40, 5.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1] -> ARROWHEAD => 18, 5.0 Metal;
    ST_ANVIL, [SPENT_CELL => 3] -> COPPER_INGOT => 1, 4.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 3, SPRING => 2, OAK => 1] -> REVOLVER => 1, 22.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 4, SPRING => 3] -> PISTOL => 1, 24.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 5, SPRING => 2, DARK_OAK => 3] -> RIFLE => 1, 28.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 4, SPRING => 2, OAK => 3] -> SHOTGUN => 1, 26.0 Metal;
    ST_ANVIL, [STEEL_INGOT => 7, SPRING => 5, GEAR => 2] -> CARBINE => 1, 34.0 Metal;
    ST_ANVIL, [IRON_INGOT => 4, OAK => 2] -> CROSSBOW => 1, 16.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2] -> g(p::POT) => 1, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2] -> g(p::PAN) => 1, 6.0 Metal;
    ST_ANVIL, [IRON_INGOT => 2] -> g(p::BUCKET) => 1, 6.0 Metal;
    ST_ANVIL, [COPPER_INGOT => 2] -> g(p::KETTLE) => 1, 7.0 Metal;
    ST_ANVIL, [IRON_INGOT => 3] -> BARS => 8, 5.0 Metal;
    ST_ANVIL, [IRON_INGOT => 6] -> DOOR_STEEL => 1, 10.0 Metal;
    ST_ANVIL, [IRON_INGOT => 1, COAL => 1] -> ST_FORGE => 1, 16.0 Metal;
    // food
    ST_MILL, [GRAIN => 2] -> FLOUR => 3, 3.0 Farm;
    ST_OVEN, [FLOUR => 2] -> g(p::BREAD) => 2, 5.0 Cook;
    ST_OVEN, [FLOUR => 2, EGG => 1, SUGAR => 1, MILK => 1] -> g(p::CAKE) => 1, 9.0 Cook;
    ST_OVEN, [FLOUR => 1, SUGAR => 1] -> g(p::PASTRY) => 3, 5.0 Cook;
    ST_OVEN, [FLOUR => 2, g(p::APPLE) => 2] -> g(p::PIE) => 1, 7.0 Cook;
    ST_OVEN, [FLOUR => 2, BERRIES => 4] -> g(p::PIE) => 1, 7.0 Cook;
    ST_STOVE, [g(p::MEAT) => 1] -> g(p::MEAL) => 1, 6.0 Cook;
    ST_STOVE, [g(p::FISH) => 1] -> g(p::MEAL) => 1, 5.0 Cook;
    ST_STOVE, [CARROT_ROOT => 2, TOMATO_FRUIT => 1] -> g(p::MEAL) => 1, 6.0 Cook;
    ST_STOVE, [FLOUR => 1, EGG => 1] -> g(p::NOODLES) => 2, 5.0 Cook;
    ST_STOVE, [g(p::FISH) => 1, GRAIN => 1] -> g(p::SUSHI) => 2, 5.0 Cook;
    ST_STOVE, [MAIZE => 2] -> g(p::MEAL) => 1, 5.0 Cook;
    ST_STOVE, [g(p::MEAT) => 1, SALT_LUMP => 1] -> RATION => 2, 6.0 Cook;
    ST_STOVE, [HERBS => 1] -> g(p::TEACUP) => 2, 3.0 Cook;
    ST_STOVE, [MUSHROOM_BROWN => 3] -> g(p::STEW) => 1, 5.0 Cook;
    ST_STOVE, [CACTUS => 1, SALT_LUMP => 1] -> g(p::STEW) => 1, 6.0 Cook;
    ST_STOVE, [KELP => 2, g(p::FISH) => 1, GRAIN => 1] -> g(p::SUSHI) => 3, 6.0 Cook;
    ST_STOVE, [KELP => 3] -> g(p::NOODLES) => 1, 5.0 Cook;
    ST_STOVE, [CROCUS => 3, GRAIN => 1] -> g(p::MEAL) => 1, 6.0 Cook;
    ST_STOVE, [CLOVER => 3] -> g(p::TEACUP) => 2, 3.0 Cook;
    ST_STOVE, [WILD_ROSE => 1] -> g(p::TEACUP) => 2, 3.0 Cook;
    ST_BUTCHER, [g(p::MEAT) => 3, SALT_LUMP => 1] -> g(p::HAM) => 1, 6.0 Cook;
    ST_BUTCHER, [BONE => 2] -> GLUE => 1, 4.0 Craft;
    ST_CHEESE, [MILK => 3] -> g(p::CHEESE) => 1, 8.0 Cook;
    ST_BREWER, [GRAIN => 3] -> g(p::TANKARD) => 4, 8.0 Cook;
    ST_BREWER, [BERRIES => 6] -> g(p::GOBLET) => 3, 9.0 Cook;
    ST_BREWER, [GRAIN => 4, SUGAR => 1] -> g(p::BOTTLE) => 2, 12.0 Cook;
    ST_BREWER, [WAX => 2] -> CANDLE => 4, 4.0 Craft;
    ST_BREWER, [OIL => 1, SALT_LUMP => 1] -> SOAP => 4, 5.0 Craft;
    ST_BREWER, [OIL => 2, SULFUR => 1, SCRAP => 1] -> FUEL => 1, 7.0 Science;
    ST_BREWER, [CORNFLOWER => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [POPPY => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [GOLDENROD => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [IRIS => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [BLUEBELL => 3] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [HYDRANGEA => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [SPIDER_LILY => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [CROCUS => 2] -> DYE => 2, 4.0 Craft;
    ST_BREWER, [HEATHER => 3, GRAIN => 2] -> g(p::TANKARD) => 4, 8.0 Cook;
    ST_BREWER, [AGAVE => 3, SUGAR => 1] -> g(p::BOTTLE) => 2, 12.0 Cook;
    ST_BREWER, [KELP => 4] -> GLUE => 1, 5.0 Craft;
    ST_ESPRESSO, [SUGAR => 1] -> g(p::MUG) => 3, 2.5 Cook;
    ST_BEEHIVE, [] -> HONEY => 1, 9.0 Animals;
    // cloth
    ST_LOOM, [THREAD => 4] -> CLOTH => 2, 5.0 Craft;
    ST_LOOM, [WOOL => 3] -> CLOTH => 2, 6.0 Craft;
    ST_LOOM, [CLOTH => 5, DYE => 1] -> g(p::RUG) => 1, 12.0 Art;
    ST_LOOM, [CLOTH => 3, DYE => 1] -> g(p::BANNER) => 1, 9.0 Art;
    ST_TANNER, [HIDE => 1, SALT_LUMP => 1] -> LEATHER => 1, 8.0 Craft;
    ST_TANNER, [HIDE => 1] -> PARCHMENT => 3, 7.0 Craft;
    // clay and glass
    ST_WHEEL, [CLAY_LUMP => 2] -> g(p::VASE) => 1, 6.0 Art;
    ST_WHEEL, [CLAY_LUMP => 1] -> g(p::PLATE) => 3, 4.0 Art;
    ST_WHEEL, [CLAY_LUMP => 1] -> g(p::MUG) => 2, 4.0 Art;
    ST_WHEEL, [CLAY_LUMP => 2] -> g(p::TEAPOT) => 1, 6.0 Art;
    ST_KILN, [CLAY_LUMP => 4] -> RED_BRICK => 4, 6.0 Craft;
    ST_KILN, [SAND => 2] -> GLASS => 2, 6.0 Craft;
    ST_KILN, [SAND => 3] -> WINDOW => 3, 7.0 Craft;
    ST_KILN, [LIMESTONE => 1] -> PLASTER => 4, 5.0 Craft;
    ST_KILN, [CLAY_LUMP => 3] -> ROOF_RED => 4, 6.0 Craft;
    ST_KILN, [SAND => 1] -> g(p::GLASS_CUP) => 3, 5.0 Craft;
    // paper and words
    ST_PRESS, [PAPER_SHEET => 3, INK => 1, LEATHER => 1] -> g(p::BOOK) => 1, 10.0 Science;
    ST_PRESS, [PAPER_SHEET => 2, INK => 1] -> g(p::NEWSPAPER) => 6, 6.0 Science;
    ST_PRESS, [STICK => 6] -> PAPER_SHEET => 4, 5.0 Craft;
    ST_PRESS, [CHARCOAL => 1, OIL => 1] -> INK => 2, 4.0 Science;
    ST_DESK, [PAPER_SHEET => 1, INK => 1] -> g(p::LETTER) => 2, 4.0 Talk;
    ST_DESK, [PARCHMENT => 1, INK => 1] -> MAP => 1, 9.0 Science;
    // fine work
    ST_JEWELER, [GOLD_INGOT => 1] -> g(p::GOBLET) => 1, 10.0 Art;
    ST_JEWELER, [GOLD_INGOT => 1, RUBY => 1] -> g(p::TROPHY) => 1, 14.0 Art;
    ST_JEWELER, [COPPER_INGOT => 2, GEAR => 2] -> COMPASS => 1, 10.0 Science;
    ST_JEWELER, [COPPER_INGOT => 2, GEAR => 4] -> g(p::CLOCK) => 1, 14.0 Science;
    // healing
    ST_APOTHECARY, [HERBS => 3] -> PAINKILLER => 2, 6.0 Medicine;
    ST_APOTHECARY, [HERBS => 2, g(p::BOTTLE) => 1] -> ANTISEPTIC => 3, 6.0 Medicine;
    ST_APOTHECARY, [MUSHROOM_CAP => 4, HERBS => 2] -> ANTIBIOTIC => 1, 10.0 Medicine;
    ST_APOTHECARY, [HERBS => 4, SULFUR => 1] -> ANTIDOTE => 1, 9.0 Medicine;
    ST_APOTHECARY, [MUSHROOM_CAP => 5] -> POISON => 1, 9.0 Medicine;
    ST_APOTHECARY, [HERBS => 5] -> SEDATIVE => 1, 9.0 Medicine;
    // what is in them is in them: salicin in the bark, a heart's poison in the bells, silymarin in the seed
    ST_APOTHECARY, [WILLOW_LOG => 1] -> PAINKILLER => 2, 6.0 Medicine;
    ST_APOTHECARY, [FOXGLOVE => 3, SUGAR => 1] -> STIMULANT => 1, 8.0 Medicine;
    ST_APOTHECARY, [FOXGLOVE => 6] -> POISON => 1, 9.0 Medicine;
    ST_APOTHECARY, [THISTLE => 4, HERBS => 1] -> ANTIDOTE => 1, 9.0 Medicine;
    ST_APOTHECARY, [PEONY => 3] -> SEDATIVE => 1, 9.0 Medicine;
    ST_APOTHECARY, [POPPY => 8] -> PAINKILLER => 3, 8.0 Medicine;
    ST_APOTHECARY, [HANGING_MOSS => 2, g(p::BOTTLE) => 1] -> ANTISEPTIC => 3, 6.0 Medicine;
    ST_APOTHECARY, [GLOW_MOSS => 2, MUSHROOM_BROWN => 4] -> ANTIBIOTIC => 1, 10.0 Medicine;
    ST_APOTHECARY, [HERBS => 3, SUGAR => 2] -> STIMULANT => 1, 8.0 Medicine;
    ST_SURGERY, [THREAD => 2, NAILS => 1] -> SUTURES => 2, 5.0 Medicine;
    ST_SURGERY, [LEATHER => 1, IRON_INGOT => 1] -> TOURNIQUET => 2, 5.0 Medicine;
    ST_LAB, [HERBS => 4, POISON => 1] -> MORPHINE => 2, 12.0 Science;
    ST_LAB, [COPPER_INGOT => 1, SULFUR => 1] -> CELL => 2, 7.0 Science;
    ST_LAB, [COPPER_INGOT => 1, SULFUR => 1, WIRE => 1] -> CELL_CORE => 3, 7.0 Science;
    ST_LAB, [STAR_GLASS => 1, CELL_CORE => 1, GLASS => 1] -> STAR_JAR => 1, 10.0 Science;
    ST_LAB, [STAR_JAR => 1] -> STAR_GLASS => 1, 4.0 Science;
    ST_LAB, [COPPER_INGOT => 1, GLASS => 1, WIRE => 2] -> BOARD => 1, 9.0 Science;
    ST_LAB, [MARROW => 2, WIRE => 2] -> NERVE => 1, 16.0 Science;
    // electrics
    ST_TERMINAL, [BOARD => 1, CELL => 1, GLASS => 1] -> HANDSET => 1, 12.0 Science;
    ST_TERMINAL, [BOARD => 2, WIRE => 4, GLASS => 1] -> g(p::COMPUTER) => 1, 18.0 Science;
    ST_TERMINAL, [BOARD => 1, STEEL_INGOT => 1, CELL => 1] -> BATON => 1, 14.0 Science;
    ST_TERMINAL, [BOARD => 1, WIRE => 2, OAK => 2] -> g(p::RADIO) => 1, 12.0 Science;
    // what the Husbandry's benches do, in the wrong hands or the right ones
    ST_GRAFTER, [NERVE => 1, STEEL_INGOT => 2, CELL => 1] -> PROD => 1, 16.0 Science;
    ST_RENDERER, [BONE => 4] -> MARROW => 1, 10.0 Science;
    ST_VAT, [MARROW => 2, SUGAR => 2] -> AMBER => 1, 14.0 Science;
    // ---- what comes off animals
    0, [TALLOW => 1, THREAD => 1] -> CANDLE => 2, 3.0 Craft;
    0, [SINEW => 1] -> THREAD => 3, 2.0 Craft;
    0, [QUILL => 2, THREAD => 1] -> NEEDLE => 1, 3.0 Craft;
    0, [DUNG => 4, HAY => 1] -> CHARCOAL => 2, 4.0 Farm;
    0, [PELT => 2, STICK => 2] -> g(p::COT) => 1, 4.0 Craft;
    ST_TANNER, [PELT => 1, SALT_LUMP => 1] -> LEATHER => 1, 8.0 Craft;
    ST_TANNER, [SCALY => 1, SALT_LUMP => 1] -> LEATHER => 2, 9.0 Craft;
    ST_TANNER, [PELT => 3, THREAD => 2] -> g(p::RUG) => 1, 12.0 Art;
    ST_BUTCHER, [HORN => 2] -> GLUE => 2, 4.0 Craft;
    ST_BUTCHER, [ANTLER => 1] -> GLUE => 2, 4.0 Craft;
    ST_BUTCHER, [CHITIN => 2] -> GLUE => 1, 4.0 Craft;
    ST_BUTCHER, [g(p::MEAT) => 1, TALLOW => 1, BERRIES => 2] -> RATION => 3, 6.0 Cook;
    ST_BREWER, [TALLOW => 2, SALT_LUMP => 1] -> SOAP => 4, 5.0 Craft;
    ST_BREWER, [TALLOW => 3] -> OIL => 1, 5.0 Craft;
    ST_APOTHECARY, [VENOM => 1, HERBS => 1] -> ANTIDOTE => 2, 8.0 Medicine;
    ST_APOTHECARY, [VENOM => 2] -> POISON => 1, 8.0 Medicine;
    ST_APOTHECARY, [MUSK => 1, HERBS => 2] -> STIMULANT => 2, 8.0 Medicine;
    ST_APOTHECARY, [ANTLER => 1, HERBS => 2] -> PAINKILLER => 3, 6.0 Medicine;
    ST_SURGERY, [SINEW => 2, NAILS => 1] -> SUTURES => 3, 5.0 Medicine;
    ST_WORKBENCH, [GUANO => 2, CHARCOAL => 1] -> GUNPOWDER => 2, 4.0 Science;
    ST_WORKBENCH, [CARAPACE => 1, IRON_INGOT => 1] -> g(p::BUCKET) => 2, 6.0 Craft;
    ST_FORGE, [IRON_PLATE => 2, COAL => 1] -> IRON_INGOT => 2, 6.0 Metal;
    ST_JEWELER, [IVORY => 1] -> g(p::TOY) => 2, 9.0 Art;
    ST_JEWELER, [IVORY => 2, GOLD_INGOT => 1] -> g(p::TROPHY) => 1, 14.0 Art;
    ST_JEWELER, [ANTLER => 2, OAK => 1] -> g(p::TROPHY) => 1, 9.0 Art;
}

/// What a bench is good for.
pub fn made_at(station: Id) -> impl Iterator<Item = &'static Recipe> {
    RECIPES.iter().filter(move |r| r.station == station)
}
/// Tailoring makes garments, which are too many to list: cloth by weight, and a thread.
pub fn sewing_cost(def: u16) -> (u16, u16) {
    let d = &wardrobe::DEFS[def as usize];
    let cloth = (1.0 + d.price * 0.06 + d.warm * 3.0).round().clamp(1.0, 9.0) as u16;
    let leather = matches!(d.fabric, wardrobe::Fabric::Leather | wardrobe::Fabric::Fur) as u16 * 2;
    (cloth, leather)
}

/// What falls out when a block is broken.
pub fn drops(s: State, r: &mut Rng) -> Vec<Stack> {
    let i = block::id(s);
    let one = |id: u16, n: u16| vec![Stack::new(id, n)];
    match i {
        GRASS | FARMLAND | PATH => one(DIRT, 1),
        STONE => one(COBBLE, 1),
        DEEPSTONE => one(DEEP_COBBLE, 1),
        ORE_COAL => one(COAL, r.int(1, 3) as u16),
        ORE_RUBY => one(RUBY, r.int(1, 2) as u16),
        ORE_SAPPHIRE => one(SAPPHIRE, r.int(1, 2) as u16),
        ORE_SALT => one(SALT_LUMP, r.int(2, 5) as u16),
        ORE_SULFUR => one(SULFUR, r.int(1, 4) as u16),
        ORE_MARROW => one(MARROW, r.int(1, 2) as u16),
        CLAY => one(CLAY_LUMP, 4),
        GLASS | WINDOW | GLASS_DARK | LATTICE | CURTAIN_WALL | STAINED | ICE | WATER | LAVA | ICHOR | FIRE | AIR => vec![],
        SHORT_GRASS | TALL_GRASS => if r.chance(0.12) { one([WHEAT_SEED, CARROT_SEED, CORN_SEED, TOMATO_SEED][r.below(4)], 1) } else if r.chance(0.05) { one(HERBS, 1) } else { vec![] },
        FERN | LAVENDER | CORNFLOWER | GOLDENROD | DAISY | POPPY | TULIP | SUNFLOWER => if i != FERN && r.chance(0.35) { one(FLOWER_SEED, 1) } else if r.chance(0.5) { one(HERBS, 1) } else { one(i, 1) },
        DRY_GRASS | REED | DEAD_BUSH => if r.chance(0.4) { one(STICK, 1) } else { vec![] },
        BERRY_BUSH => one(BERRIES, r.int(1, 4) as u16),
        MUSHROOM | GLOWCAP => one(MUSHROOM_CAP, 1),
        SNOW_LAYER | SNOW => vec![],
        LEAVES_OAK | LEAVES_BIRCH | LEAVES_SPRUCE | LEAVES_CHERRY | LEAVES_MAPLE | LEAVES_PALM => if r.chance(0.06) { one(SAPLING, 1) } else if i == LEAVES_OAK && r.chance(0.05) { one(goods(p::APPLE), 1) } else if r.chance(0.08) { one(STICK, 1) } else { vec![] },
        WHEAT | CORN | block::CARROT | TOMATO => {
            let ripe = meta(s) & 7 >= 6;
            let (seed, crop) = match i { WHEAT => (WHEAT_SEED, GRAIN), CORN => (CORN_SEED, MAIZE), TOMATO => (TOMATO_SEED, TOMATO_FRUIT), _ => (CARROT_SEED, CARROT_ROOT) };
            let mut v = one(seed, 1 + (ripe && r.chance(0.6)) as u16);
            if ripe {
                v.push(Stack::new(crop, r.int(1, 3) as u16));
            }
            v
        }
        BIO_BONE | SKULLS | BIO_SPINE => one(BONE, r.int(1, 4) as u16),
        BIO_SAC => one(AMBER, 1),
        BIO_TAG => one(TAG, r.int(2, 6) as u16),
        BIO_CONDUIT => if r.chance(0.3) { one(NERVE, 1) } else { one(SCRAP, 1) },
        RUST_PLATE | RUST_HEAVY | CORRUGATED_RUST => one(SCRAP, r.int(1, 3) as u16),
        // (what has been cut stays as it is, and what lines a corner is two sheets)
        _ => vec![Stack { cut: block::cut(s), ..Stack::new(i, if matches!(block::fast()[i as usize].kind, block::Kind::Mat | block::Kind::Glass) && matches!(meta(s) & 31, 28..=31) { 2 } else { 1 }) }],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn so_many_of_a_thing() {
        for (n, a, b) in [(1, "fishing rod", "a fishing rod"), (9, "loaf of bread", "nine loaves of bread"), (4, "flour", "four measures of flour"), (2, "knife", "two knives"), (3, "pastry", "three pastries"), (20, "tomato", "20 tomatoes"), (1, "egg", "an egg"), (3, "wolf", "three wolves"), (5, "fish", "five fish")] {
            assert_eq!(some(n, a), b);
        }
    }
    /// Sorting a bag loses nothing, pours together what will go together, and leaves the belt alone.
    #[test]
    fn a_bag_can_be_tidied() {
        let (bread, rope) = (by_name("loaf of bread").expect("bread"), by_name("rope").expect("rope"));
        let mut b = Bag::sized(20);
        for (i, (id, n, q)) in [(bread, 3, 1), (rope, 1, 1), (bread, 60, 1), (KNIFE, 1, 3), (bread, 2, 2), (bread, 5, 1), (KNIFE, 1, 1)].into_iter().enumerate() {
            b.slots[[2, 9, 11, 12, 14, 17, 19][i]] = Some(Stack { q, ..Stack::new(id, n) });
        }
        let count = |b: &Bag, id| (b.count(id), b.iter().filter(|s| s.id == id && s.q == 2).map(|s| s.n).sum::<u16>());
        let was = [bread, rope, KNIFE].map(|i| count(&b, i));
        b.tidy(9);
        assert_eq!([bread, rope, KNIFE].map(|i| count(&b, i)), was);
        assert_eq!(b.slots[2], Some(Stack::new(bread, 3)), "the belt is as one left it");
        let v: Vec<(u16, u16, u8)> = b.slots[9..].iter().flatten().map(|s| (s.id, s.n, s.q)).collect();
        let max = def(bread).stack;
        assert_eq!(v[..2], [(KNIFE, 1, 1), (KNIFE, 1, 3)], "what one reaches for first");
        let loaves: Vec<_> = v.iter().filter(|s| s.0 == bread).collect();
        assert!(loaves.iter().filter(|s| s.2 == 1 && s.1 < max).count() <= 1 && loaves.last().is_some_and(|s| s.2 == 2), "{v:?}");
        assert!(b.slots[9 + v.len()..].iter().all(|s| s.is_none()), "no gaps");
        let once = b.clone();
        b.tidy(9);
        assert_eq!(b, once);
    }
    /// Two revolvers are two revolvers: each of them stays the one it is, with what there is in it, and comes before the
    /// bread. Whichever way round they were, they come out the same.
    #[test]
    fn a_weapon_stays_itself_in_a_tidy_bag() {
        let one = Stack { data: 2, ..Stack::armed(Piece::of_number(Class::Revolver, Maker::Cinderlock, 2, 5)) };
        let other = Stack { data: 6, ..Stack::armed(Piece::of_number(Class::Revolver, Maker::Cinderlock, 2, 6)) };
        let plain = Stack { data: 0, ..Stack::armed(Piece::plain(Class::Pistol)) };
        assert!(one.piece != other.piece);
        let bread = by_name("loaf of bread").expect("bread");
        let mut out = vec![];
        for order in [[0, 1, 2, 3, 4], [4, 3, 2, 1, 0], [2, 4, 1, 0, 3]] {
            let v = [Stack::new(bread, 2), one.clone(), Stack::new(HEAVY_ROUND, 9), other.clone(), plain.clone()];
            let mut b = Bag::sized(16);
            for (at, k) in [10, 11, 13, 14, 15].into_iter().zip(order) {
                b.slots[at] = Some(v[k].clone());
            }
            b.tidy(9);
            let got: Vec<Stack> = b.slots[9..].iter().flatten().cloned().collect();
            assert_eq!(got.len(), 5);
            for s in [&one, &other, &plain] {
                assert!(got[..3].contains(s), "{} with {} in it: {got:?}", s.name(), s.data);
            }
            assert_eq!((got[3].id, got[3].n, got[4].id, got[4].n), (HEAVY_ROUND, 9, bread, 2));
            out.push(got);
        }
        assert!(out.iter().all(|v| *v == out[0]));
    }
    #[test]
    fn items_and_recipes_are_sound() {
        let mut n = 0;
        for i in all() {
            assert!(exists(i));
            assert!(!def(i).name.is_empty() && def(i).value >= 0.0 && def(i).stack >= 1);
            n += 1;
        }
        eprintln!("{n} items, {} recipes", RECIPES.len());
        for r in RECIPES {
            assert!(exists(r.make.0), "makes nothing");
            for (i, _) in r.take {
                assert!(exists(*i));
            }
            assert!(r.station == 0 || BLOCKS[r.station as usize].kind == crate::world::block::Kind::Model);
            assert!(r.take.iter().all(|t| t.0 != r.make.0 && t.1 > 0) && r.make.1 > 0 && r.secs > 0.0, "{} out of itself", def(r.make.0).name);
        }
        // benches that people own all have something to do or somebody to serve
        for b in [ST_WORKBENCH, ST_FORGE, ST_ANVIL, ST_OVEN, ST_STOVE, ST_LOOM, ST_WHEEL, ST_KILN, ST_APOTHECARY, ST_PRESS, ST_LAB, ST_BREWER, ST_CHEESE, ST_MILL, ST_SAW, ST_TANNER] {
            assert!(made_at(b).count() > 0, "{}", BLOCKS[b as usize].name);
        }
    }
    /// Every weapon can be fed with something, everything it is fed with can be made of what goes into it, all of
    /// that comes from somewhere, and what is left over is good for something.
    #[test]
    fn whatever_goes_into_a_weapon_can_be_made() {
        let made = |i: u16| RECIPES.iter().any(|r| r.make.0 == i);
        let used = |i: u16| RECIPES.iter().any(|r| r.take.iter().any(|t| t.0 == i));
        for c in Class::ALL {
            let a = Stack::armed(Piece::plain(*c)).arm().expect("it is a weapon");
            assert_eq!(a.fed(), a.ammo != 0, "{c:?}");
            assert!(a.ammo == 0 || matches!(def(a.ammo).kind, What::Ammo) && made(a.ammo), "nobody can make what a {} is fed with", c.name());
        }
        for i in [BRASS_CASE, LEAD_BULLET, LEAD_SHOT, PRIMER, WADDING, GUN_FLINT, CELL_CORE, STAR_GLASS, FUSE, ARROWHEAD, FLETCHING, GUN_OIL] {
            assert!(made(i), "{} comes from nowhere", def(i).name);
        }
        // (oil is for weapons, and not for making anything else of)
        for i in [BRASS_CASE, HULL, LEAD_BULLET, LEAD_SHOT, PRIMER, WADDING, GUN_FLINT, CELL_CORE, SPENT_CELL, STAR_GLASS, FUSE, ARROWHEAD, FLETCHING] {
            assert!(used(i), "{} is good for nothing", def(i).name);
        }
        // nobody gets rich by taking something apart and putting it together again
        for r in RECIPES.iter().filter(|r| r.take.len() == 1) {
            let worth = |i: u16, n: u16| def(i).value * n as f32;
            if let Some(b) = RECIPES.iter().find(|b| b.take.len() == 1 && b.take[0].0 == r.make.0 && b.make.0 == r.take[0].0 && matches!(def(r.make.0).kind, What::Ammo | What::Material) && b.make.0 >= THING0) {
                let round = worth(r.make.0, r.make.1) / worth(r.take[0].0, r.take[0].1) * worth(b.make.0, b.make.1) / worth(b.take[0].0, b.take[0].1);
                let n = r.make.1 as f32 / r.take[0].1 as f32 * b.make.1 as f32 / b.take[0].1 as f32;
                assert!(n <= 1.0, "{} into {} and back: {n} times as many, {round} times the worth", def(r.take[0].0).name, def(r.make.0).name);
            }
        }
    }
    #[test]
    fn any_board_makes_a_workbench_and_every_log_makes_boards() {
        let mut b = Bag::sized(6);
        b.give(TEAK, 3);
        assert!(b.enough(OAK) == 3 && b.enough(DARK_OAK) == 0);
        b.give(OAK, 2);
        b.give(BIRCH, 9);
        assert_eq!(b.spend(OAK, 4), 4);
        assert_eq!((b.count(OAK), b.count(BIRCH)), (0, 7), "the oak first, then the next best");
        assert_eq!(b.spend(OAK, 50), 10);
        assert!(b.is_empty());
        // whatever grows can be split by hand into something to build with
        for (i, d) in BLOCKS.iter().enumerate().filter(|(_, d)| d.name.ends_with(" log")) {
            assert!(made_at(0).any(|r| r.take == [(i as u16, 1)] && BOARDS.contains(&r.make.0)), "{}", d.name);
        }
        // in one's lap nothing but what lies there says what is meant: no two may ask for just the same
        let lap: Vec<&Recipe> = made_at(0).collect();
        for (i, a) in lap.iter().enumerate() {
            for c in &lap[i + 1..] {
                assert!(a.take != c.take, "{} or {}?", def(a.make.0).name, def(c.make.0).name);
            }
        }
    }
    /// Sheets are not laid on whole boards, nor stolen boards on one's own; there is an empty place for them, as long as there is one.
    #[test]
    fn a_place_for_everything() {
        let mut b = Bag::sized(4);
        let (whole, sheets) = (Stack::new(OAK, 12), Stack { cut: block::SHEET, ..Stack::new(OAK, 12) });
        b.slots[1] = Some(Stack { n: 20, ..whole.clone() });
        assert_eq!((b.place_for(&whole), b.place_for(&sheets)), (Some(1), Some(0)));
        b.slots[3] = Some(Stack { n: 60, ..sheets.clone() });
        assert_eq!((b.place_for(&sheets), b.place_for(&Stack { owner: 9, ..whole.clone() })), (Some(3), Some(0)));
        // a pile that is as high as it goes is no place for more
        b.slots[3] = Some(Stack { n: def(OAK).stack, ..sheets.clone() });
        assert_eq!(b.place_for(&sheets), Some(0));
        (b.slots[0], b.slots[2]) = (Some(Stack::new(SWORD, 1)), Some(Stack::new(COAL, 1)));
        assert_eq!((b.place_for(&whole), b.place_for(&sheets), b.place_for(&Stack::new(SWORD, 1))), (Some(1), None, None));
    }
    #[test]
    fn bags_hold_and_give_back() {
        let mut b = Bag::sized(4);
        assert!(b.add(Stack::new(COAL, 100)).is_none());
        assert_eq!(b.count(COAL), 100);
        assert_eq!(b.take(COAL, 70), 70);
        assert_eq!(b.count(COAL), 30);
        assert!(b.add(Stack::new(SWORD, 1)).is_none());
        let left = b.add(Stack::new(COBBLE, 600)).expect("too much");
        assert_eq!(left.n as u32 + b.count(COBBLE), 600);
        let mut s = Stack::new(SWORD, 1);
        s.trade();
        assert_eq!(s.q, 2);
    }

    /// A part is one part: it has a name and a price of its own, it lies beside another of its kind and does not melt into it,
    /// and with somebody in it it does not leave the bag.
    #[test]
    fn a_part_is_itself() {
        use crate::droid::{Class as Kind, Limb, Lump, Seat};
        let arm = |seed: u32| Stack::part(Lump::from(Limb::new(Kind::Nandroid, 0, Seat::ArmL, seed)));
        let mut b = Bag::sized(9);
        for k in [3, 1, 2] {
            assert!(b.add(arm(k)).is_none());
        }
        let mut old = Limb::new(Kind::Labor, 0, Seat::LegR, 5);
        old.taken_off();
        old.taken_off();
        let _ = b.add(Stack::part(Lump::from(old)));
        b.give(OAK, 3);
        b.tidy(0);
        assert_eq!((b.count(DROID_ARM), b.iter().count(), b.slots[0].as_ref().map(|s| s.id)), (3, 5, Some(OAK)));
        let mut whole = Lump::from(Limb::new(Kind::Labor, 0, Seat::Torso, 7));
        whole.on = [Some(Limb::new(Kind::Labor, 0, Seat::ArmL, 8)), None, None, None];
        let t = Stack::part(whole);
        assert!(t.id == DROID_TORSO && t.mass() > whole.limb.mass() && t.value() == whole.worth() && t.name().contains("one limb"), "{}", t.name());
        let leg = b.iter().find(|s| s.id == DROID_LEG).expect("the leg");
        assert!(leg.q == 3 && leg.name().starts_with("worn") && leg.said().starts_with("a worn"), "{}", leg.said());
        assert!(arm(1).value() > leg.value() * 0.1 && !arm(1).locked() && stays(DROID_ARM) && !stays(SCRAP));
        let mut head = Limb::new(Kind::Fembot, 0, Seat::Head, 9);
        assert!(!Stack::part(head.into()).locked());
        head.soul = 40;
        assert!(Stack::part(head.into()).locked());
        // whatever is only called one is one, and it comes back out of the box as it went in
        for id in [DROID_HEAD, DROID_TORSO, DROID_ARM, DROID_LEG] {
            let s = Stack::new(id, 1);
            assert!(s.lump.as_ref().is_some_and(|l| l.limb.soul == 0 && seat_of(id).is_some_and(|q| q.goes(l.limb.seat) || q == l.limb.seat)) && s.value() > 0.0);
            assert_eq!(serde_json::from_str::<Stack>(&serde_json::to_string(&t).expect("json")).expect("read"), t);
        }
        assert!(!serde_json::to_string(&Stack::new(OAK, 1)).expect("json").contains("lump"));
    }
}
