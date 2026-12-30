//! The parts, by whose workshop they come from, and how they are put together.
//!
//! A part is a function that builds on the bench. The frame comes first and says where the others
//! go ([`Seat`]); each of the others starts from there and, if it matters, moves the seat on (a
//! barrel moves the nose to where it ends, and the muzzle goes there). So any part fits any frame,
//! whoever made either.

use crate::class::{Action, Class};
use crate::kit::Bench;
use crate::load::Load;
use crate::maker::Maker;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Slot {
    /// receiver; of a blade, the haft or hilt that all the rest is fastened to
    Frame,
    /// barrel; of a blade, the blade; of a club, the head
    Barrel,
    /// what is on the end of it
    Muzzle,
    /// stock; of a blade, the pommel
    Stock,
    /// what the hand closes on
    Grip,
    /// magazine, drum, cell, jar
    Mag,
    /// sights; of a blade, the guard
    Sight,
    /// fore-end, bayonet, bipod, second grip; of a blade, whatever is on its back
    Under,
    /// what it does not need: badges, tassels, tallies, a photograph
    Charm,
}
pub const SLOTS: usize = 9;
impl Slot {
    pub const ALL: [Slot; SLOTS] = [Slot::Frame, Slot::Barrel, Slot::Muzzle, Slot::Stock, Slot::Grip, Slot::Mag, Slot::Sight, Slot::Under, Slot::Charm];
}

/// Where things are fastened. All of it in the bench's own measure.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// z: where the barrel comes out of the frame; after the barrel, where that ends
    pub nose: f32,
    /// z of the front of the frame, whatever the barrel has done since
    pub face: f32,
    /// z and y: where a fore-end begins, and how high its top is
    pub chin: [f32; 2],
    /// z, y, and how high the frame is there: the middle of its back end
    pub tail: [f32; 3],
    /// z and y: the middle of where the top of a grip is let into the frame
    pub hand: [f32; 2],
    /// z and y: the middle of the mouth a magazine goes into
    pub well: [f32; 2],
    /// z from, z to, and y: a flat place on top for sights
    pub crown: [f32; 3],
    /// x, y, z: the middle of a bare bit of flank
    pub flank: [f32; 3],
    /// how wide the frame is
    pub wide: f32,
    /// x, y, z of the hole that spent cases come out of
    pub port: [f32; 3],
    /// how thick the barrel is, across the flats
    pub bore: f32,
}
impl Default for Seat {
    fn default() -> Self {
        Seat { nose: -4.0, face: -4.0, chin: [-4.0, -2.2], tail: [9.0, -1.0, 5.0], hand: [5.6, -3.6], well: [0.0, -4.0], crown: [8.0, -3.0, 3.0], flank: [2.0, -0.6, 2.0], wide: 4.0, port: [2.0, 0.6, 0.0], bore: 3.0 }
    }
}

/// What a part is asked to be, beyond itself.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub class: Class,
    pub action: Action,
    pub maker: Maker,
    /// 0 makeshift .. 5 storied
    pub grade: u8,
    /// how long a barrel, blade or haft ought to be, in texels, before the part has its own idea
    pub long: f32,
    /// how many rounds it is to hold
    pub load: u8,
    pub kind: Load,
    /// 0 .. 1, for whatever a part likes to vary by itself
    pub whim: [f32; 4],
}

/// What a part does to the numbers. One is no difference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mods {
    pub damage: f32,
    pub pace: f32,
    pub load: f32,
    pub spread: f32,
    pub reach: f32,
    pub kick: f32,
    pub reload: f32,
    pub weight: f32,
    pub noise: f32,
    pub value: f32,
    /// how much people like the look of it, over and above: 0 is nothing special
    pub cool: f32,
    /// how much harder it is to make sense of
    pub odd: f32,
}
impl Mods {
    pub const ONE: Mods = Mods { damage: 1.0, pace: 1.0, load: 1.0, spread: 1.0, reach: 1.0, kick: 1.0, reload: 1.0, weight: 1.0, noise: 1.0, value: 1.0, cool: 0.0, odd: 0.0 };
}
/// `mods!(spread 0.8, noise 0.4)`: everything not named stays as it was.
#[macro_export]
macro_rules! mods {
    ($($f:ident $v:literal),*) => { $crate::parts::Mods { $($f: $v,)* ..$crate::parts::Mods::ONE } };
}

pub type Make = fn(&mut Bench, &mut Seat, &Spec);

pub struct Part {
    /// what it is called in tables and on cards; never changes
    pub id: &'static str,
    pub slot: Slot,
    pub make: Make,
    /// which kinds it can be part of
    pub fits: &'static [Class],
    /// who makes it, and how readily; anybody else never does
    pub from: &'static [(Maker, f32)],
    /// the least grade it is found on
    pub least: u8,
    pub mods: Mods,
    /// frames only: how the thing works, when it is not as most of its kind do
    pub action: Option<Action>,
    /// frames only: which slots there is no place for
    pub without: &'static [Slot],
}

pub mod cinder;
pub mod gutter;
pub mod string;
pub mod edge;
pub mod star;
pub mod neat;
pub mod tarnish;
pub mod gilt;
pub mod union;
pub mod great;

const NO: &[Slot] = &[];
macro_rules! table {
    ($($id:literal $slot:ident $make:path, [$($c:ident)*], [$($m:ident $w:literal),*], $least:literal, ($($f:ident $v:literal),*) $(, works $a:ident)? $(, without $no:expr)?;)*) => {
        /// Every part there is. (Saved by place: add at the end.)
        pub static PARTS: &[Part] = &[$(Part {
            id: $id, slot: Slot::$slot, make: $make, fits: &[$(Class::$c),*], from: &[$((Maker::$m, $w)),*], least: $least, mods: crate::mods!($($f $v),*),
            action: { #[allow(unused_mut, unused_assignments)] let mut a: Option<Action> = None; $(a = Some(Action::$a);)? a },
            without: { #[allow(unused_mut, unused_assignments)] let mut n: &'static [Slot] = NO; $(n = $no;)? n },
        }),*];
    };
}

table! {
    // ---- Cinderlock
    // ---- gutterwork
    "cinder receiver" Frame cinder::receiver, [Rifle Carbine Long], [Cinderlock 1.0], 0, (weight 1.05);
    "ringed barrel" Barrel cinder::ringed, [Rifle Carbine Long Shotgun Smg Revolver], [Cinderlock 1.0], 0, (noise 1.05, cool 0.06);
    "caged muzzle" Muzzle cinder::caged, [Rifle Carbine Long Smg Pistol Revolver], [Cinderlock 1.0], 0, (kick 0.85);
    "sleeved stock" Stock cinder::sleeved_stock, [Rifle Carbine Long Shotgun Scatter], [Cinderlock 1.0, Hob 0.6, Verrier 0.3], 0, (reload 0.92);
    "raked grip" Grip cinder::raked_grip, [Rifle Carbine Long Shotgun Smg Pistol], [Cinderlock 1.0], 0, ();
    "ribbed magazine" Mag cinder::ribbed_mag, [Rifle Carbine Long Smg], [Cinderlock 1.0, Union 0.7], 0, ();
    "telescope" Sight cinder::telescope, [Rifle Carbine Long], [Cinderlock 0.6, Union 0.4, Eisenbart 0.6], 1, (spread 0.7, cool 0.08, value 1.2);
    "capped fore-end and blade" Under cinder::capped_blade, [Rifle Carbine Long Shotgun], [Cinderlock 0.8], 1, (cool 0.08, weight 1.08);
    "brass windowed receiver" Frame cinder::windowed, [Shotgun], [Cinderlock 1.0], 0, (weight 1.08), works Pump, without &[Slot::Grip, Slot::Under];
    "slant-slotted shroud" Barrel cinder::shroud, [Shotgun], [Cinderlock 1.0], 0, (spread 0.92, cool 0.06);
    "square collar" Muzzle cinder::square_collar, [Shotgun Rifle Carbine Long Revolver], [Cinderlock 1.0], 0, (kick 0.94);
    "shell pan" Mag cinder::pan, [Shotgun], [Cinderlock 1.0], 0, (load 1.5, weight 1.12);
    "tall posts" Sight cinder::tall_posts, [Shotgun], [Cinderlock 1.0], 0, ();
    "panelled body" Frame cinder::panelled, [Rotary], [Cinderlock 1.0], 0, (weight 1.05), without &[Slot::Muzzle, Slot::Stock, Slot::Grip, Slot::Sight, Slot::Under];
    "cross of four" Barrel cinder::cross, [Rotary], [Cinderlock 1.0], 0, (cool 0.08);
    "eight-sided hopper" Mag cinder::hopper, [Rotary], [Cinderlock 1.0], 0, ();
    "drummed receiver" Frame cinder::drummed, [Thumper Arc], [Cinderlock 0.7], 1, (weight 1.12, cool 0.05), works Cell, without &[Slot::Sight, Slot::Under, Slot::Muzzle];
    "four mortars" Barrel cinder::mortars, [Thumper], [Cinderlock 1.0], 0, (weight 1.08);
    "piston butt" Stock cinder::piston_butt, [Thumper Arc Shotgun Rifle Carbine Long], [Cinderlock 0.6], 0, (kick 0.82, weight 1.05);
    "heeled grip" Grip cinder::heeled_grip, [Thumper Arc Shotgun Rifle Carbine Long], [Cinderlock 0.8], 0, ();
    "pressure bottle" Mag cinder::bottle, [Thumper Arc], [Cinderlock 1.0], 0, ();
    "boiler receiver" Frame cinder::boiler, [Rifle Long Carbine Shotgun], [Cinderlock 0.8], 0, (weight 1.08, cool 0.05), works Lever, without &[Slot::Mag];
    "firebox receiver" Frame cinder::firebox, [Rifle Carbine Long], [Cinderlock 0.7], 0, (damage 1.04, cool 0.05), works Bolt;
    "clockwork receiver" Frame cinder::clockwork, [Carbine Rifle Long], [Cinderlock 0.8], 0, (pace 0.96, cool 0.06);
    "bellows receiver" Frame cinder::bellowed, [Shotgun], [Cinderlock 0.7], 0, (kick 0.94), works Pump, without &[Slot::Under];
    "hinged breech" Frame cinder::breech, [Shotgun], [Cinderlock 0.8], 0, (reload 0.95), works Break, without &[Slot::Mag];
    "banded water jacket" Barrel cinder::jacketed, [Rifle Carbine Long Shotgun], [Cinderlock 0.8], 0, (weight 1.08, pace 0.97, noise 0.95);
    "piped barrel" Barrel cinder::piped, [Rifle Carbine Long Shotgun], [Cinderlock 0.9], 0, (damage 1.02);
    "sprung barrel" Barrel cinder::sprung, [Rifle Carbine Long], [Cinderlock 0.7], 0, (kick 0.86);
    "barrels abreast" Barrel cinder::abreast, [Shotgun], [Cinderlock 0.8], 0, (damage 1.05, spread 1.08);
    "brass trumpet" Muzzle cinder::trumpet, [Rifle Carbine Long Shotgun Revolver], [Cinderlock 0.7], 0, (noise 1.08, spread 1.05, cool 0.05);
    "cooling plates" Muzzle cinder::plates, [Rifle Carbine Long Shotgun Revolver], [Cinderlock 0.8], 0, (kick 0.92);
    "quench jar" Muzzle cinder::quench_jar, [Rifle Carbine Long], [Cinderlock 0.4], 1, (noise 0.5, reach 0.94, weight 1.05);
    "oak plank stock" Stock cinder::plank_stock, [Rifle Carbine Long Shotgun Thumper Arc], [Cinderlock 0.9], 0, (value 0.92);
    "gas-pipe stock" Stock cinder::pipe_stock, [Rifle Carbine Long Shotgun Thumper Arc], [Cinderlock 0.8], 0, (weight 0.94);
    "coil spring stock" Stock cinder::spring_stock, [Rifle Carbine Long Shotgun Thumper], [Cinderlock 0.6], 1, (kick 0.76, cool 0.04);
    "tarred cord grip" Grip cinder::corded_grip, [Rifle Carbine Long Shotgun Revolver Rotary Thumper Flamer Arc], [Cinderlock 0.9], 0, (value 0.96);
    "brass-ringed grip" Grip cinder::ringed_grip, [Rifle Carbine Long Shotgun Revolver Rotary Thumper Flamer Arc], [Cinderlock 0.8], 0, (cool 0.02);
    "strap-guarded grip" Grip cinder::guarded_grip, [Rifle Carbine Long Shotgun Revolver Rotary Thumper Flamer Arc], [Cinderlock 0.6], 1, ();
    "key-wound drum" Mag cinder::wound_drum, [Rifle Carbine Long], [Cinderlock 0.7], 0, (load 1.4, reload 1.1, weight 1.05);
    "brass slit magazine" Mag cinder::slit_mag, [Rifle Carbine Long], [Cinderlock 0.9], 0, ();
    "strapped magazines" Mag cinder::twin_mag, [Rifle Carbine Long], [Cinderlock 0.6], 0, (reload 0.8);
    "open feed chute" Mag cinder::chute, [Shotgun], [Cinderlock 0.8], 0, (reload 0.86);
    "side shell rack" Mag cinder::shell_rack, [Shotgun], [Cinderlock 0.6], 0, (reload 0.9);
    "brass notch and post" Sight cinder::notch_and_post, [Rifle Carbine Long Shotgun Revolver Thumper Arc], [Cinderlock 0.9], 0, ();
    "brass ring sight" Sight cinder::ring_sight, [Rifle Carbine Long Shotgun Thumper Arc Revolver], [Cinderlock 0.6], 0, (spread 0.92);
    "lamp and notch" Sight cinder::lamp_sight, [Rifle Carbine Long Shotgun Thumper], [Cinderlock 0.4], 1, (cool 0.05);
    "cut oak fore-end" Under cinder::oak_fore, [Rifle Carbine Long Shotgun], [Cinderlock 1.0], 0, ();
    "oak second grip" Under cinder::second_grip, [Rifle Carbine Long], [Cinderlock 0.6], 0, (kick 0.93);
    "two iron legs" Under cinder::two_legs, [Rifle Long], [Cinderlock 0.5], 1, (spread 0.85, weight 1.08);
    "pick head" Under cinder::pick_head, [Rifle Carbine Long Shotgun], [Cinderlock 0.5], 1, (weight 1.06, cool 0.05);
    "lamp below" Under cinder::under_lamp, [Rifle Carbine Long Shotgun], [Cinderlock 0.4], 1, (cool 0.05);
    "works number plate" Charm cinder::number_plate, [Rifle Carbine Long Shotgun Rotary Thumper Flamer Arc], [Cinderlock 1.0], 0, ();
    "pit token" Charm cinder::pit_token, [Rifle Carbine Long Shotgun Thumper Arc], [Cinderlock 0.8], 0, (cool 0.03);
    "hung lamp" Charm cinder::hung_lamp, [Rifle Carbine Long Shotgun Rotary Thumper Flamer Arc Revolver], [Cinderlock 0.5], 1, (cool 0.05);
    "canary" Charm cinder::canary, [Rifle Long Shotgun Revolver Rotary Thumper Flamer], [Cinderlock 0.3], 2, (cool 0.12, value 1.1);
    "shift tally" Charm cinder::tally, [Rifle Carbine Long Shotgun Rotary Thumper], [Cinderlock 0.5], 0, (cool 0.03);
    "red neckerchief" Charm cinder::kerchief, [Rifle Carbine Long Shotgun], [Cinderlock 0.6], 0, (cool 0.03);
    "heavy brass frame" Frame cinder::brass_frame, [Revolver], [Cinderlock 1.0], 0, (weight 1.05), without &[Slot::Mag, Slot::Stock, Slot::Under];
    "book frame" Frame cinder::book_frame, [Revolver], [Cinderlock 0.8], 0, (reload 0.82), works TopBreak, without &[Slot::Mag, Slot::Stock, Slot::Under];
    "open-topped frame" Frame cinder::open_frame, [Revolver], [Cinderlock 0.7], 0, (weight 0.94, cool 0.04), without &[Slot::Mag, Slot::Stock, Slot::Under];
    "steam chest frame" Frame cinder::chest_frame, [Revolver], [Cinderlock 0.5], 1, (damage 1.08, weight 1.12, cool 0.08), without &[Slot::Mag, Slot::Stock, Slot::Under];
    "rod barrel" Barrel cinder::rod_barrel, [Revolver], [Cinderlock 1.0], 0, ();
    "shot barrel below" Barrel cinder::over_under, [Revolver], [Cinderlock 0.7], 0, (damage 1.05, weight 1.08);
    "gap-toothed rib barrel" Barrel cinder::ribbed_barrel, [Revolver], [Cinderlock 0.8], 0, (spread 0.94);
    "plough grip" Grip cinder::plough_grip, [Revolver], [Cinderlock 1.0], 0, ();
    "notch and coin" Sight cinder::coin_sight, [Revolver], [Cinderlock 1.0], 0, ();
    "lanyard token" Charm cinder::lanyard, [Revolver], [Cinderlock 1.0], 0, (cool 0.03);
    "boiler body" Frame cinder::boiler_body, [Rotary], [Cinderlock 0.8], 0, (weight 1.1, damage 1.04), without &[Slot::Muzzle, Slot::Stock, Slot::Grip, Slot::Sight, Slot::Under];
    "beam body" Frame cinder::beam_body, [Rotary], [Cinderlock 0.8], 0, (weight 0.94, pace 0.97), without &[Slot::Muzzle, Slot::Stock, Slot::Sight, Slot::Under];
    "six in a ring" Barrel cinder::six_round, [Rotary], [Cinderlock 1.0], 0, (pace 0.94);
    "three fat ones" Barrel cinder::three_fat, [Rotary], [Cinderlock 0.8], 0, (damage 1.1, pace 1.08, weight 1.08);
    "belt keg" Mag cinder::belt_keg, [Rotary], [Cinderlock 0.9], 0, (load 1.2, weight 1.06);
    "stencilled belt box" Mag cinder::belt_box, [Rotary], [Cinderlock 1.0], 0, (reload 0.92);
    "mortar breech" Frame cinder::mortar_breech, [Thumper], [Cinderlock 1.0], 0, (damage 1.05), without &[Slot::Mag, Slot::Under, Slot::Muzzle];
    "steam kettle" Frame cinder::kettle, [Thumper], [Cinderlock 0.8], 0, (weight 1.06, cool 0.05), works Pump, without &[Slot::Mag, Slot::Under, Slot::Muzzle];
    "wide mortar" Barrel cinder::mortar, [Thumper], [Cinderlock 1.0], 0, (damage 1.05);
    "length of drain" Barrel cinder::drainpipe, [Thumper], [Cinderlock 0.9], 0, (value 0.94, reach 1.06);
    "burner frame" Frame cinder::burner, [Flamer], [Cinderlock 1.0], 0, (), without &[Slot::Muzzle, Slot::Stock, Slot::Sight, Slot::Under];
    "bellows burner" Frame cinder::bellows_burner, [Flamer], [Cinderlock 0.8], 0, (reach 1.08, weight 0.95), without &[Slot::Muzzle, Slot::Stock, Slot::Sight, Slot::Under];
    "pit stove" Frame cinder::stove, [Flamer], [Cinderlock 0.7], 0, (damage 1.1, weight 1.12, cool 0.06), without &[Slot::Muzzle, Slot::Stock, Slot::Sight, Slot::Under];
    "burner lance" Barrel cinder::lance, [Flamer], [Cinderlock 1.0], 0, ();
    "twin burner lance" Barrel cinder::twin_lance, [Flamer], [Cinderlock 0.7], 0, (damage 1.06, spread 1.1);
    "dragon mouth" Barrel cinder::wide_mouth, [Flamer], [Cinderlock 0.8], 0, (spread 1.25, reach 0.9, cool 0.05);
    "two gas bottles" Mag cinder::two_bottles, [Flamer], [Cinderlock 1.0], 0, ();
    "strapped belly tank" Mag cinder::belly_tank, [Flamer], [Cinderlock 0.9], 0, (load 1.15, weight 1.06);
    "lamp-oil can" Mag cinder::oil_can, [Flamer], [Cinderlock 0.8], 0, (reload 0.9, value 0.95);
    "pit dynamo" Frame cinder::dynamo, [Arc], [Cinderlock 1.0], 0, (cool 0.06), without &[Slot::Muzzle, Slot::Sight, Slot::Under];
    "row of jars" Frame cinder::condenser, [Arc], [Cinderlock 0.8], 0, (damage 1.05), without &[Slot::Muzzle, Slot::Sight, Slot::Under];
    "copper fork" Barrel cinder::fork, [Arc], [Cinderlock 1.0], 0, ();
    "wound rod" Barrel cinder::wound_rod, [Arc], [Cinderlock 0.9], 0, (reach 1.05);
    "cage head" Barrel cinder::cage_head, [Arc], [Cinderlock 0.7], 0, (spread 1.15, cool 0.07);
    "oak cell box" Mag cinder::cell_box, [Arc Thumper], [Cinderlock 1.0], 0, ();
    "light in a jar" Mag cinder::light_jar, [Arc Thumper], [Cinderlock 0.8], 0, (cool 0.05);
    // ---- Union Arms
    "patrol receiver" Frame union::patrol, [Carbine Rifle], [Union 1.0], 0, (), works Auto;
    "cased barrel" Barrel union::cased, [Carbine Rifle Long], [Union 1.0], 0, ();
    "corner silencer" Muzzle union::corner_silencer, [Carbine Rifle Long Smg], [Union 1.0], 0, (noise 0.45);
    "patrol stock" Stock union::strut_stock, [Carbine Rifle Long Smg], [Union 1.0], 0, ();
    "strapped walnut grip" Grip union::strapped, [Carbine Rifle Long Smg Rotary Flamer Thumper Shotgun], [Union 1.0], 0, ();
    "stout magazine" Mag union::stout_mag, [Carbine Rifle Long], [Union 1.0], 0, ();
    "ears and ring" Sight union::ears_and_ring, [Carbine Rifle Smg], [Union 1.0], 0, ();
    "patrol blade" Under union::patrol_blade, [Carbine Rifle], [Union 1.0], 0, ();
    "street receiver" Frame union::street, [Smg], [Union 1.0], 0, ();
    "bright barrel" Barrel union::bright, [Smg Carbine], [Union 1.0], 0, ();
    "black cage" Muzzle union::black_cage, [Smg Carbine Rifle], [Union 1.0], 0, ();
    "banded stock" Stock union::banded_stock, [Smg Carbine Rifle], [Union 1.0], 0, ();
    "chequered walnut grip" Grip union::chequered, [Smg Carbine Rifle Thumper], [Union 1.0], 0, ();
    "long drum" Mag union::long_drum, [Smg], [Union 1.0], 0, ();
    "rodded fore-end" Under union::rodded, [Smg Carbine], [Union 1.0], 0, ();
    // pistols
    "service pistol frame" Frame union::service_pistol, [Pistol], [Union 1.0], 0, ();
    "moulded pistol frame" Frame union::moulded_pistol, [Pistol], [Union 0.9], 1, (weight 0.85);
    "tube pistol frame" Frame union::tube_pistol, [Pistol], [Union 0.6], 0, (spread 0.85), works Auto;
    "box pistol frame" Frame union::box_pistol, [Pistol], [Union 0.4], 0, (pace 0.75, spread 1.3, load 1.4, weight 1.25), works Open;
    "closed slide" Barrel union::closed_nose, [Pistol], [Union 1.0], 0, ();
    "open slide" Barrel union::open_nose, [Pistol], [Union 0.8], 0, ();
    "sawn slide" Barrel union::sawn_nose, [Pistol], [Union 0.6], 2, (cool 0.05, pace 0.95);
    "constable's barrel" Barrel union::slim_nose, [Pistol], [Union 0.6], 0, (spread 0.9);
    "slotted block" Muzzle union::slotted_block, [Pistol Revolver Smg], [Union 0.5], 1, (kick 0.75, noise 1.1);
    "slim can" Muzzle union::slim_can, [Pistol Smg], [Union 0.4], 1, (noise 0.4);
    "thread cap" Muzzle union::thread_cap, [Pistol Revolver], [Union 0.5], 0, ();
    "panelled grip" Grip union::panelled, [Pistol Revolver], [Union 1.0], 0, ();
    "moulded grip" Grip union::moulded_grip, [Pistol Smg Carbine Shotgun Thumper Flamer Rotary], [Union 0.9], 0, (kick 0.94);
    "rubber grip" Grip union::rubber_grip, [Pistol Revolver Shotgun Thumper Flamer Rotary], [Union 0.6], 0, (kick 0.92);
    "broad walnut grip" Grip union::slab_grip, [Pistol], [Union 0.5], 0, ();
    "issue magazine" Mag union::flush_mag, [Pistol], [Union 1.0], 0, ();
    "counting magazine" Mag union::long_mag, [Pistol], [Union 0.5], 0, (load 1.5, weight 1.05);
    "bumper magazine" Mag union::bumper_mag, [Pistol], [Union 0.6], 1, (reload 0.9);
    "notch and post" Sight union::notch_and_post, [Pistol Revolver], [Union 1.0], 0, ();
    "night beads" Sight union::night_beads, [Pistol Revolver], [Union 0.5], 2, (spread 0.95);
    "dot window" Sight union::dot_window, [Pistol Smg Carbine Shotgun Thumper Rotary], [Union 0.4], 2, (spread 0.85, odd 0.03);
    "target rib" Sight union::target_rib, [Pistol Revolver], [Union 0.4], 1, (spread 0.9);
    "clamp lamp" Under union::clamp_lamp, [Pistol Revolver Thumper], [Union 0.7], 1, ();
    "spare magazine shoe" Under union::spare_shoe, [Pistol], [Union 0.4], 1, (reload 0.85, kick 0.9);
    "folding spike" Under union::folding_spike, [Pistol Revolver], [Union 0.3], 1, (cool 0.05);
    "red pointer" Under union::pointer, [Pistol Revolver], [Union 0.4], 2, (spread 0.9);
    // revolvers
    "station revolver frame" Frame union::station_revolver, [Revolver], [Union 1.0], 0, ();
    "pocket revolver frame" Frame union::pocket_revolver, [Revolver], [Union 0.6], 0, (weight 0.75, load 0.84, damage 0.94);
    "low revolver frame" Frame union::low_revolver, [Revolver], [Union 0.5], 1, (kick 0.7, weight 1.15, cool 0.05);
    "pencil barrel" Barrel union::pencil_barrel, [Revolver], [Union 1.0], 0, ();
    "lugged barrel" Barrel union::lugged_barrel, [Revolver], [Union 0.8], 1, (kick 0.85, weight 1.15);
    "off-duty barrel" Barrel union::stub_barrel, [Revolver], [Union 0.6], 0, (reach 0.7, spread 1.3, weight 0.85);
    "jacketed barrel" Barrel union::jacketed_barrel, [Revolver], [Union 0.5], 1, (weight 1.05);
    "bird's head grip" Grip union::birds_head, [Revolver Pistol], [Union 0.5, Eisenbart 0.4], 0, ();
    "target stock" Grip union::target_stock, [Revolver Pistol], [Union 0.4], 1, (spread 0.9, weight 1.05);
    // long guns: receivers
    "tube receiver" Frame union::tube_gun, [Smg Carbine], [Union 0.7], 0, (value 0.8, spread 1.1), works Open;
    "sergeant's receiver" Frame union::sergeant, [Smg Carbine], [Union 0.8], 1, (spread 0.9), works Auto;
    "flat-top receiver" Frame union::flat_top, [Carbine Rifle Smg], [Union 0.9], 1, (weight 0.92), works Auto;
    "tin-lid receiver" Frame union::tin_lid, [Carbine Rifle], [Union 0.7], 0, (spread 1.12, damage 1.05), works Auto;
    "walnut bolt receiver" Frame union::walnut_bolt, [Rifle Long], [Union 1.0], 0, ();
    "chassis receiver" Frame union::chassis, [Rifle Long], [Union 0.7], 2, (spread 0.8, weight 1.08);
    "big bolt receiver" Frame union::big_bolt, [Long], [Union 0.5], 1, (damage 1.18, weight 1.35, kick 1.2, pace 1.1);
    // long guns: from the barrel on
    "windowed jacket" Barrel union::windowed_jacket, [Smg Carbine], [Union 0.8], 0, ();
    "gas-tube barrel" Barrel union::gas_tube, [Carbine Rifle], [Union 0.8], 0, ();
    "fluted barrel" Barrel union::heavy_fluted, [Rifle Long Carbine], [Union 0.6, Eisenbart 0.3], 1, (spread 0.8, weight 1.15);
    "three-step barrel" Barrel union::stepped, [Rifle Long Carbine], [Union 0.9, Eisenbart 0.3], 0, ();
    "birdcage" Muzzle union::birdcage, [Smg Carbine Rifle Long], [Union 0.9], 0, (kick 0.95);
    "four prongs" Muzzle union::prongs, [Carbine Rifle Smg], [Union 0.5], 1, (cool 0.03);
    "side brake" Muzzle union::side_brake, [Rifle Long Carbine], [Union 0.6, Eisenbart 0.2], 1, (kick 0.65, noise 1.2);
    "flash trumpet" Muzzle union::trumpet, [Smg Carbine Rifle], [Union 0.5], 0, ();
    "sliding stock" Stock union::sliding_stock, [Smg Carbine Shotgun Thumper], [Union 0.9], 1, (weight 0.94);
    "folding wire stock" Stock union::wire_stock, [Smg Carbine Shotgun Flamer Rotary], [Union 0.6], 0, (weight 0.85, spread 1.1);
    "walnut stock" Stock union::walnut_stock, [Rifle Long Shotgun Carbine Thumper], [Union 1.0, Eisenbart 0.4], 0, ();
    "watch stock" Stock union::watch_stock, [Long Rifle], [Union 0.8], 2, (spread 0.85, weight 1.08);
    "hollow stock" Stock union::hollow_stock, [Carbine Shotgun Smg Thumper Flamer Rotary], [Union 0.7], 0, ();
    "swept wrist" Grip union::swept_wrist, [Rifle Long Shotgun Thumper], [Union 0.9, Eisenbart 0.8], 0, ();
    "curved magazine" Mag union::curved_mag, [Carbine Smg Rifle], [Union 0.9], 0, ();
    "straight magazine" Mag union::stick_mag, [Smg], [Union 1.0], 0, (weight 0.95);
    "two taped together" Mag union::taped_pair, [Smg Carbine], [Union 0.5], 0, (reload 0.75, weight 1.08);
    "twin drums" Mag union::twin_drums, [Smg Carbine], [Union 0.3], 2, (load 2.0, weight 1.25, reload 1.2);
    "honest magazine" Mag union::window_mag, [Carbine Rifle Long], [Union 0.7], 1, (weight 0.96);
    "carrying handle" Sight union::carry_handle, [Smg Carbine Rifle], [Union 0.6], 0, ();
    "drum and hoop" Sight union::drum_and_hoop, [Smg Carbine Rifle Shotgun Thumper Flamer Rotary], [Union 0.7], 0, ();
    "short glass" Sight union::short_glass, [Carbine Rifle Shotgun], [Union 0.5], 2, (spread 0.75, reach 1.1);
    "long glass" Sight union::long_glass, [Long Rifle], [Union 1.2], 0, (spread 0.65, reach 1.15, value 1.15);
    "flip leaves" Sight union::flip_leaves, [Smg Carbine Rifle Shotgun], [Union 0.6], 1, ();
    "slotted guard" Under union::slotted_guard, [Smg Carbine Rifle Shotgun], [Union 0.9], 1, (weight 1.04);
    "plain fore-end" Under union::plain_fore, [Smg Carbine Rifle Long Shotgun], [Union 1.0], 0, ();
    "carved fore-grip" Under union::carved_grip, [Smg Carbine Thumper Flamer Shotgun], [Union 0.7], 0, (kick 0.9);
    "two legs" Under union::two_legs, [Rifle Long Carbine], [Union 0.6], 1, (spread 0.85, weight 1.1);
    "egg barrel" Under union::egg_barrel, [Carbine Rifle], [Union 0.3], 2, (weight 1.2, cool 0.08);
    "banded fore-end" Under union::banded_fore, [Rifle Long], [Union 0.9, Eisenbart 0.6], 0, ();
    // shotguns
    "car pump" Frame union::car_pump, [Shotgun], [Union 1.0], 0, (), without &[Slot::Mag, Slot::Under];
    "crowd pump" Frame union::crowd_pump, [Shotgun], [Union 0.8], 1, (load 1.3, weight 1.05), without &[Slot::Mag, Slot::Under];
    "box shotgun receiver" Frame union::box_shotgun, [Shotgun], [Union 0.6], 1, (pace 0.42, damage 0.9, weight 1.12), works Auto;
    "wound shotgun receiver" Frame union::wound_shotgun, [Shotgun], [Union 0.4], 1, (pace 0.5, damage 0.88, load 1.6, weight 1.2), works Auto, without &[Slot::Under];
    "smooth tube" Barrel union::smooth_tube, [Shotgun], [Union 1.0], 0, ();
    "ribbed tube" Barrel union::ribbed_tube, [Shotgun], [Union 0.6], 1, (spread 0.92);
    "punched shield" Barrel union::punched_shield, [Shotgun], [Union 0.8], 0, (weight 1.05);
    "duck bill" Muzzle union::duck_bill, [Shotgun], [Union 0.6], 0, (spread 1.15, reach 0.95);
    "door knocker" Muzzle union::door_knocker, [Shotgun], [Union 0.6], 1, (cool 0.04);
    "choke" Muzzle union::choke, [Shotgun], [Union 0.8], 0, (spread 0.85, reach 1.1);
    "groove and bead" Sight union::groove_and_bead, [Shotgun], [Union 1.0], 0, ();
    "shell box" Mag union::shell_box, [Shotgun], [Union 1.0], 0, ();
    "shell drum" Mag union::shell_drum, [Shotgun], [Union 0.7], 1, (load 1.7, weight 1.12, reload 1.1);
    // what throws bigger things
    "knee thumper" Frame union::knee_thumper, [Thumper], [Union 1.0], 0, (), without &[Slot::Mag, Slot::Under, Slot::Muzzle];
    "wheel thumper" Frame union::wheel_thumper, [Thumper], [Union 0.7], 1, (load 3.0, pace 0.7, weight 1.3, value 1.2), works Auto;
    "pump thumper" Frame union::pump_thumper, [Thumper], [Union 0.5], 0, (load 2.0, weight 1.15), works Pump, without &[Slot::Mag, Slot::Under];
    "drainpipe" Barrel union::drainpipe, [Thumper], [Union 1.0], 0, ();
    "pair of pipes" Barrel union::pair_of_pipes, [Thumper], [Union 0.4], 1, (load 2.0, weight 1.15);
    "finned pipe" Barrel union::finned_pipe, [Thumper], [Union 0.6], 0, (reach 1.1);
    "pot" Barrel union::pot, [Thumper], [Union 0.6], 0, (reach 0.85, spread 1.2, weight 0.92);
    "egg wheel" Mag union::egg_wheel, [Thumper], [Union 1.0], 0, ();
    "leaf ladder" Sight union::leaf_ladder, [Thumper], [Union 1.0], 0, (spread 0.92);
    "quadrant" Sight union::quadrant, [Thumper], [Union 0.6], 0, (spread 0.88, odd 0.02);
    "roof gun housing" Frame union::roof_gun, [Rotary], [Union 1.0], 0, ();
    "van gun housing" Frame union::van_gun, [Rotary], [Union 0.7], 0, (weight 1.1);
    "six slim barrels" Barrel union::six_slim, [Rotary], [Union 1.0], 0, ();
    "three stout barrels" Barrel union::three_stout, [Rotary], [Union 0.8], 0, (damage 1.12, pace 1.15);
    "four caged barrels" Barrel union::four_caged, [Rotary], [Union 0.6], 0, (weight 1.05, spread 0.92);
    "belt box" Mag union::belt_box, [Rotary], [Union 1.0], 0, ();
    "hat box" Mag union::hat_box, [Rotary], [Union 0.7], 0, (load 1.2);
    "gunner's counterweight" Stock union::counterweight, [Rotary], [Union 1.0], 0, (weight 1.05, spread 0.95);
    "wire rings" Sight union::wire_rings, [Rotary], [Union 1.0], 0, ();
    "lance" Frame union::lance, [Flamer], [Union 1.0], 0, ();
    "drain burner" Frame union::drain_burner, [Flamer], [Union 0.8], 0, (weight 1.08), without &[Slot::Sight];
    "long wand" Barrel union::long_wand, [Flamer], [Union 1.0], 0, (reach 1.15);
    "wide throat" Barrel union::wide_throat, [Flamer], [Union 0.8], 0, (damage 1.15, reach 0.85);
    "crossed jets" Barrel union::crossed_jets, [Flamer], [Union 0.6], 0, ();
    "wind hood" Muzzle union::wind_hood, [Flamer], [Union 1.0], 0, (spread 0.85);
    "two bottles" Mag union::two_bottles, [Flamer], [Union 1.0], 0, ();
    "ribbed flask" Mag union::ribbed_flask, [Flamer], [Union 0.8], 0, (load 1.1);
    "lorry can" Mag union::lorry_can, [Flamer], [Union 0.8], 0, (value 0.9);
    "shoulder hook" Stock union::shoulder_hook, [Flamer Rotary], [Union 0.8], 0, (kick 0.9);
    // ---- Eisenbart & Söhne: frames
    "broom-handle frame" Frame union::broom_frame, [Pistol], [Eisenbart 1.0], 0, (reach 1.15, weight 1.1), works Auto;
    "chapel pistol frame" Frame union::chapel_pistol, [Pistol], [Eisenbart 0.8], 0, (weight 1.1);
    "knee-joint frame" Frame union::knee_joint, [Pistol], [Eisenbart 0.7], 0, (spread 0.9), works Auto;
    "great revolver frame" Frame union::great_revolver, [Revolver], [Eisenbart 1.0], 0, (damage 1.15, weight 1.7, kick 1.15);
    "hinged revolver frame" Frame union::hinged_revolver, [Revolver], [Eisenbart 0.8], 0, (damage 1.08, weight 1.5, reload 0.8), works TopBreak;
    "nave receiver" Frame union::nave, [Rifle Long], [Eisenbart 1.0], 0, (weight 1.1);
    "arched lever receiver" Frame union::arched_lever, [Rifle Long], [Eisenbart 0.8], 0, (damage 1.1, load 0.6, pace 0.95), works Lever, without &[Slot::Mag];
    "ribbed bolt receiver" Frame union::ribbed_bolt, [Rifle Long], [Eisenbart 0.6], 1, (pace 0.85, cool 0.04);
    "crypt thumper" Frame union::crypt_thumper, [Thumper], [Eisenbart 1.0], 0, (weight 1.15), without &[Slot::Mag, Slot::Under, Slot::Muzzle];
    "bell ringer" Frame union::bell_ringer, [Thumper], [Eisenbart 0.7], 0, (weight 1.3, load 2.0), works Lever, without &[Slot::Mag];
    // Eisenbart: the rest
    "vaulted slide" Barrel union::vaulted_nose, [Pistol], [Eisenbart 1.0], 0, ();
    "mourning rings" Barrel union::mourning_rings, [Pistol Revolver Rifle Long], [Eisenbart 1.0], 0, ();
    "crested barrel" Barrel union::crested, [Pistol Revolver Rifle Long], [Eisenbart 0.7], 1, (cool 0.05);
    "long aisle" Barrel union::long_aisle, [Revolver Rifle Long], [Eisenbart 0.9], 0, (weight 1.05, cool 0.04);
    "graven slab" Barrel union::graven_slab, [Pistol Revolver Rifle Long], [Eisenbart 0.8], 0, (weight 1.12, spread 0.92);
    "grape barrel" Barrel union::grape_barrel, [Revolver], [Eisenbart 0.4], 2, (damage 1.12, weight 1.2, spread 1.15);
    "bell" Barrel union::bell, [Thumper], [Eisenbart 1.0], 0, (noise 1.2);
    "organ pipes" Barrel union::organ_pipes, [Thumper], [Eisenbart 0.6], 0, (weight 1.15, cool 0.06);
    "stone font" Barrel union::stone_font, [Thumper], [Eisenbart 0.7], 0, (weight 1.1);
    "crown of thorns" Muzzle union::crown_of_thorns, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.8], 1, (cool 0.06);
    "west front" Muzzle union::west_front, [Rifle Long Revolver], [Eisenbart 0.7], 1, (kick 0.75, weight 1.05);
    "lily" Muzzle union::lily, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.8], 0, (noise 1.08);
    "black cloth" Muzzle union::black_cloth, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.7], 0, ();
    "pew end stock" Stock union::pew_end, [Rifle Long Thumper], [Eisenbart 1.0], 0, ();
    "coffin stock" Stock union::coffin_stock, [Rifle Long Thumper], [Eisenbart 0.7], 0, (weight 1.06, cool 0.05);
    "flying buttress" Stock union::flying_buttress, [Rifle Long Thumper], [Eisenbart 0.7], 1, (kick 0.9);
    "folded wing" Stock union::folded_wing, [Rifle Long], [Eisenbart 0.7], 0, ();
    "broom handle" Grip union::broom_handle, [Pistol], [Eisenbart 1.0], 0, ();
    "wired grip" Grip union::wired_grip, [Pistol Revolver Rifle Long Thumper], [Eisenbart 1.0], 0, ();
    "crossed slabs" Grip union::crossed_slabs, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.8], 0, ();
    "claw grip" Grip union::claw_grip, [Pistol Revolver], [Eisenbart 0.6], 1, (cool 0.05);
    "coffin magazine" Mag union::coffin_mag, [Pistol Rifle Long], [Eisenbart 1.0], 0, ();
    "spire magazine" Mag union::spire_mag, [Pistol Rifle Long], [Eisenbart 0.8], 0, ();
    "reliquary" Mag union::reliquary, [Pistol Rifle Long], [Eisenbart 0.6], 1, (load 1.15, weight 1.04);
    "cross post" Sight union::cross_post, [Pistol Revolver Rifle Thumper], [Eisenbart 1.0], 0, ();
    "raven post" Sight union::raven_post, [Pistol Revolver Rifle Thumper], [Eisenbart 0.7], 0, (cool 0.04);
    "black glass" Sight union::black_glass, [Long Rifle], [Eisenbart 1.0], 0, (spread 0.66, reach 1.15, value 1.15);
    "two windows" Sight union::two_windows, [Rifle Long Thumper], [Eisenbart 0.6], 0, (spread 0.92);
    "vaulted fore-end" Under union::vaulted_fore, [Rifle Long Thumper], [Eisenbart 1.0], 0, ();
    "sword below" Under union::sword_below, [Rifle], [Eisenbart 0.7], 0, (weight 1.1, cool 0.06);
    "two spires" Under union::two_spires, [Rifle Long Thumper], [Eisenbart 0.6], 1, (spread 0.85, weight 1.1);
    "mercy dagger" Under union::mercy_dagger, [Pistol Revolver Thumper], [Eisenbart 0.6], 1, (cool 0.05);
    // Union: odds and ends
    "bought-in grip" Grip union::bought_in_grip, [Rifle Carbine Long Shotgun Smg Pistol], [Union 0.6], 0, ();
    "lead weight" Muzzle union::lead_weight, [Revolver Pistol], [Union 0.5], 0, (kick 0.85, weight 1.08);
    "water jacket" Barrel union::water_jacket, [Smg Carbine], [Union 0.4], 0, (weight 1.18, spread 0.9);
    "cut-down barrel" Barrel union::cut_down, [Smg Shotgun], [Union 0.5], 0, (reach 0.7, spread 1.25, weight 0.88);
    "floor plate" Mag union::floor_plate, [Rifle Long], [Union 0.8, Eisenbart 0.3], 0, (weight 0.95);
    "night box" Sight union::night_box, [Long Rifle], [Union 0.4], 2, (spread 0.7, value 1.3, odd 0.05);
    "paper sights" Sight union::paper_sights, [Long Rifle], [Union 0.4], 0, (spread 0.8);
    "bent shell box" Mag union::bent_shell_box, [Shotgun], [Union 0.6], 0, (load 1.2);
    "siege gun housing" Frame union::siege_gun, [Rotary], [Union 0.6], 0, (weight 0.92);
    "spinning plate" Muzzle union::spinning_plate, [Rotary], [Union 1.0], 0, (spread 0.92);
    "river hood" Muzzle union::river_hood, [Rotary], [Union 0.6], 0, (noise 0.85);
    "gun shield" Under union::gun_shield, [Rotary], [Union 0.7], 0, (weight 1.12, cool 0.05);
    "collar handle" Under union::collar_handle, [Rotary Thumper Flamer], [Union 0.9], 0, (kick 0.92);
    "back chute" Mag union::back_chute, [Rotary], [Union 0.6], 1, (load 1.5, weight 1.1);
    "bar and bead" Sight union::bar_and_bead, [Rotary Flamer Thumper], [Union 0.8], 0, ();
    "four leaves" Muzzle union::four_leaves, [Thumper], [Union 0.6], 0, (spread 0.92);
    "iron collar" Muzzle union::iron_collar, [Thumper], [Union 0.7], 0, (kick 0.85);
    "egg crate" Mag union::egg_crate, [Thumper], [Union 0.5], 0, (reload 0.9);
    "clock wheel" Mag union::clock_wheel, [Thumper], [Union 0.6], 0, ();
    "pressure kettle" Frame union::kettle, [Flamer], [Union 0.6], 0, (damage 1.1, weight 1.1), without &[Slot::Sight];
    "flat nozzle" Muzzle union::fish_tail, [Flamer], [Union 0.8], 0, (spread 1.4, damage 1.06);
    "fire basket" Muzzle union::fire_basket, [Flamer], [Union 0.6], 0, ();
    "big gauge" Sight union::big_gauge, [Flamer], [Union 1.0], 0, ();
    "finger shield" Under union::finger_shield, [Flamer], [Union 0.8], 0, ();
    "turning funnel" Muzzle union::turning_funnel, [Rotary], [Union 0.6], 0, (noise 1.15, kick 0.92);
    "lorry fork" Under union::lorry_fork, [Rotary], [Union 0.6], 0, (weight 1.08);
    "smoke plate" Muzzle union::smoke_plate, [Thumper], [Union 0.5], 0, ();
    "egg loops" Under union::egg_rack, [Thumper], [Union 0.6], 0, (reload 0.9);
    // Eisenbart: three more
    "headstone revolver frame" Frame union::headstone_revolver, [Revolver], [Eisenbart 0.6], 1, (damage 1.1, weight 1.8, cool 0.05);
    "bellows thumper" Frame union::bellows_thumper, [Thumper], [Eisenbart 0.6], 0, (weight 1.25, load 2.0), works Pump, without &[Slot::Mag, Slot::Under];
    "garnet beads" Sight union::garnet_beads, [Pistol Revolver Rifle Thumper], [Eisenbart 0.8], 1, (spread 0.95);
    "grave lamp" Under union::grave_lamp, [Pistol Revolver Rifle Thumper], [Eisenbart 0.6], 1, (cool 0.05);
    "blessed flask" Under union::blessed_flask, [Pistol Revolver Thumper], [Eisenbart 0.5], 0, ();
    // what neither of them needs
    "serial plate" Charm union::serial_plate, [Pistol Revolver Smg Carbine Rifle Long Shotgun Rotary Thumper Flamer], [Union 1.0], 0, (value 1.03);
    "car number" Charm union::car_number, [Pistol Smg Carbine Rifle Long Shotgun Rotary Thumper Flamer], [Union 0.9], 0, ();
    "tally marks" Charm union::tally, [Pistol Revolver Smg Carbine Rifle Long Shotgun Rotary Thumper], [Union 0.5, Eisenbart 0.4], 1, (cool 0.03);
    "evidence card" Charm union::evidence_tag, [Pistol Revolver Smg Carbine Rifle Shotgun Flamer Thumper], [Union 0.6], 0, (value 0.9);
    "webbing sling" Charm union::webbing_sling, [Smg Carbine Rifle Long Shotgun Thumper], [Union 0.9], 0, (reload 0.97);
    "handcuffs" Charm union::handcuffs, [Pistol Revolver Smg Shotgun], [Union 0.4], 0, (cool 0.03);
    "photograph" Charm union::photograph, [Carbine Rifle Long Shotgun Rotary], [Union 0.4], 0, ();
    "warning sign" Charm union::warning_sign, [Flamer Thumper Rotary], [Union 0.8], 0, ();
    "mourning ribbon" Charm union::black_ribbon, [Pistol Revolver Rifle Long Thumper], [Eisenbart 1.0], 0, ();
    "rosary" Charm union::rosary, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.7], 0, (cool 0.03);
    "raven feather" Charm union::raven_feather, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.7], 0, (cool 0.03);
    "silver rosette" Charm union::silver_rosette, [Pistol Revolver Rifle Long Thumper], [Eisenbart 0.7], 1, (value 1.1, cool 0.04);
    "little bell" Charm union::little_bell, [Revolver Rifle Long Thumper], [Eisenbart 0.5], 0, (noise 1.03);
    // ---- gilt: Verrier
    "boxlock" Frame gilt::boxlock, [Shotgun Scatter], [Verrier 1.0], 0, (load 0.34, reload 0.9, pace 0.5), works Break, without &[Slot::Grip, Slot::Mag];
    "sidelock action" Frame gilt::sidelock, [Shotgun Rifle Long Scatter], [Verrier 1.0], 0, (load 0.36, reload 0.9, pace 0.5, cool 0.05, value 1.15), works Break, without &[Slot::Grip, Slot::Mag];
    "falling block" Frame gilt::falling_block, [Rifle Long], [Verrier 0.8], 0, (damage 1.2, load 0.2, reload 0.5, spread 0.85), works Lever, without &[Slot::Grip, Slot::Mag];
    "stalking bolt" Frame gilt::stalking_bolt, [Rifle Long], [Verrier 1.0], 0, (), without &[Slot::Grip, Slot::Mag];
    "coach lock" Frame gilt::coach_lock, [Scatter], [Verrier 1.0], 0, (load 0.2, value 1.08), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "duelling frame" Frame gilt::duelling_frame, [Pistol], [Verrier 1.0], 0, (damage 1.9, load 0.2, spread 0.6, pace 1.5, reload 1.1, cool 0.05), works Break, without &[Slot::Mag, Slot::Stock];
    "pocket slide" Frame gilt::pocket_slide, [Pistol], [Verrier 0.8], 0, (weight 0.85, load 0.8), without &[Slot::Mag, Slot::Stock];
    "court revolver" Frame gilt::court_revolver, [Revolver Pistol], [Verrier 1.0], 0, (load 0.88), works Wheel, without &[Slot::Mag, Slot::Stock];
    "hinged revolver" Frame gilt::hinged_revolver, [Revolver], [Verrier 0.8], 0, (reload 0.8), works TopBreak, without &[Slot::Mag, Slot::Stock];
    "hooded revolver" Frame gilt::hooded_revolver, [Revolver Pistol], [Verrier 0.7], 0, (weight 0.88, load 0.85, spread 1.06, cool 0.04), works Wheel, without &[Slot::Mag, Slot::Stock];
    "drawer action" Frame gilt::drawer_action, [Shotgun Scatter Rifle], [Verrier 0.7], 1, (load 0.36, reload 0.95, value 1.12, cool 0.05, odd 0.03), works Bolt, without &[Slot::Grip, Slot::Mag];
    "leaning barrels" Barrel gilt::leaning, [Shotgun], [Verrier 0.8], 0, (load 2.0, weight 1.1, cool 0.06);
    "pair of barrels" Barrel gilt::side_by_side, [Shotgun Rifle Pistol Scatter], [Verrier 1.0], 0, ();
    "one over the other" Barrel gilt::over_and_under, [Shotgun Rifle Pistol], [Verrier 0.8], 0, (spread 0.95);
    "octagonal barrel" Barrel gilt::octagonal, [Pistol Revolver Rifle Long Scatter Shotgun], [Verrier 1.0], 0, (spread 0.94, weight 1.05);
    "stepping barrel" Barrel gilt::stepping, [Pistol Revolver Rifle Long], [Verrier 1.0], 0, ();
    "twist barrel" Barrel gilt::twist, [Pistol Revolver Rifle Long Shotgun Scatter], [Verrier 0.8], 1, (cool 0.05, value 1.1);
    "tulip barrel" Barrel gilt::tulip, [Scatter], [Verrier 1.0], 0, (spread 1.12);
    "gilt muzzle plates" Muzzle gilt::plates, [Shotgun Rifle Pistol Revolver Long Scatter], [Verrier 0.8], 0, (cool 0.03);
    "gold ring and bead" Muzzle gilt::gold_ring, [Shotgun Rifle Pistol Revolver Long Scatter], [Verrier 1.0], 0, ();
    "crowned muzzle" Muzzle gilt::crowned, [Shotgun Rifle Pistol Revolver Long], [Verrier 0.6], 1, (cool 0.05, value 1.08);
    "lantern sleeve" Muzzle gilt::lantern, [Rifle Pistol Revolver Long], [Verrier 0.6], 1, (kick 0.86, noise 1.06);
    "flared muzzle" Muzzle gilt::flared, [Scatter Pistol Shotgun], [Verrier 0.6], 0, (spread 1.08);
    "cartridge-sleeve stock" Stock gilt::cartridge_stock, [Shotgun Rifle Long Scatter], [Verrier 0.8], 0, (reload 0.92);
    "cheek-piece stock" Stock gilt::cheek_stock, [Shotgun Rifle Long Scatter], [Verrier 1.0], 0, (spread 0.95);
    "skeleton stock" Stock gilt::skeleton_stock, [Shotgun Rifle Long Scatter], [Verrier 0.6], 1, (weight 0.88, kick 1.05, cool 0.05);
    "fishtail stock" Stock gilt::fishtail_stock, [Shotgun Rifle Long Scatter], [Verrier 0.8], 0, (kick 0.96);
    "bird's-head grip" Grip gilt::birds_head, [Pistol Revolver], [Verrier 1.0], 0, ();
    "saw-handle grip" Grip gilt::saw_handle, [Pistol Revolver], [Verrier 0.8], 0, (kick 0.92);
    "ray-skin grip" Grip gilt::ray_grip, [Pistol Revolver], [Verrier 0.7], 1, (value 1.1, cool 0.04);
    "fan grip" Grip gilt::fan_grip, [Pistol Revolver], [Verrier 0.8], 0, ();
    "walnut rib" Sight gilt::walnut_rib, [Shotgun Rifle], [Verrier 1.0], 0, ();
    "leaf sight" Sight gilt::leaf_sight, [Shotgun Rifle Long Scatter], [Verrier 1.0], 0, (spread 0.95);
    "slim glass" Sight gilt::slim_glass, [Rifle Long], [Verrier 0.7], 1, (spread 0.7, value 1.2, cool 0.06);
    "opera glass" Sight gilt::opera_glass, [Rifle Long Shotgun], [Verrier 0.4], 2, (spread 0.85, value 1.2, cool 0.08);
    "gold bead" Sight gilt::gold_bead, [Pistol Revolver Shotgun Scatter Long], [Verrier 1.0], 0, ();
    "fan sight" Sight gilt::fan_sight, [Pistol Revolver Scatter], [Verrier 0.6], 1, (cool 0.03);
    "monocle" Sight gilt::monocle, [Pistol Revolver Rifle Scatter], [Verrier 0.6], 1, (spread 0.92, value 1.05, cool 0.05);
    "gold-lined rib" Sight gilt::lined_rib, [Pistol Revolver Shotgun Long], [Verrier 0.8], 0, (spread 0.96, weight 1.03);
    "stepped fore-end" Under gilt::stepped, [Shotgun Rifle], [Verrier 1.0], 0, ();
    "splinter fore-end" Under gilt::splinter, [Shotgun Rifle Long Scatter], [Verrier 1.0], 0, ();
    "full-stocked fore-end" Under gilt::full_stocked, [Rifle Long Scatter Pistol], [Verrier 0.8], 0, (weight 1.05);
    "slip and rod" Under gilt::slip_and_rod, [Pistol], [Verrier 1.0], 0, ();
    "gilt ejector" Under gilt::gilt_ejector, [Revolver], [Verrier 1.0], 0, (reload 0.95);
    "folding dagger" Under gilt::folding_dagger, [Pistol Revolver Shotgun Rifle], [Verrier 0.4, Wrackham 0.4], 1, (cool 0.04);
    "scalloped fore-end" Under gilt::scalloped, [Shotgun Rifle Long Scatter], [Verrier 0.8], 0, ();
    "ermine muff" Under gilt::muff, [Shotgun Rifle Long Scatter], [Verrier 0.4], 2, (noise 0.92, value 1.12, cool 0.06);
    "second opinion" Under gilt::second_opinion, [Revolver Pistol], [Verrier 0.5], 1, (damage 1.06, load 1.15, weight 1.08, reload 1.06, cool 0.05);
    "two canes" Under gilt::two_canes, [Long Rifle], [Verrier 0.6], 0, (kick 0.86, spread 0.9, weight 1.06);
    "silk tassel" Charm gilt::tassel, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 1.0], 1, (cool 0.03);
    "escutcheon" Charm gilt::escutcheon, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 1.0], 1, (value 1.1);
    "shell inlay" Charm gilt::shell_inlay, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 0.8, Wrackham 0.5], 0, (value 1.05);
    "enamel flowers" Charm gilt::enamel_flowers, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 0.7, Hob 0.3], 2, (value 1.12, cool 0.03);
    "visiting card" Charm gilt::visiting_card, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 0.6], 0, ();
    // ---- gilt: Hob
    "village lock" Frame gilt::village_lock, [Scatter], [Hob 1.0], 0, (load 0.2), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "back lock" Frame gilt::back_lock, [Scatter], [Hob 0.8], 0, (load 0.2, reload 0.94), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "match lock" Frame gilt::match_lock, [Scatter], [Hob 0.6], 0, (load 0.2, pace 1.1, value 0.8, odd -0.04), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "barn-door action" Frame gilt::barn_door, [Shotgun Scatter], [Hob 1.0], 0, (load 0.34, weight 1.08, pace 0.5), works Break, without &[Slot::Grip, Slot::Mag];
    "poacher's action" Frame gilt::poacher, [Shotgun], [Hob 0.8], 0, (load 0.34, weight 0.9, noise 0.94, pace 0.7), works Break, without &[Slot::Grip, Slot::Mag];
    "gate-latch action" Frame gilt::gate_latch, [Rifle Shotgun], [Hob 1.0], 0, (), works Lever, without &[Slot::Grip, Slot::Mag];
    "pantry bolt" Frame gilt::pantry_bolt, [Rifle Shotgun], [Hob 0.8], 0, (value 0.9, pace 1.05), works Bolt, without &[Slot::Grip, Slot::Mag];
    "thick barrel" Barrel gilt::thick_barrel, [Scatter Shotgun], [Hob 1.0], 0, (weight 1.05);
    "mended barrel" Barrel gilt::mended_barrel, [Scatter Shotgun Rifle], [Hob 0.8], 0, (value 0.85, cool -0.04);
    "two lengths" Barrel gilt::two_lengths, [Scatter Shotgun Rifle], [Hob 1.0], 0, ();
    "goose barrel" Barrel gilt::goose_barrel, [Shotgun Rifle Scatter], [Hob 0.8], 0, (spread 0.88, reach 1.1);
    "odd pair" Barrel gilt::odd_pair, [Shotgun Scatter], [Hob 0.8], 0, (spread 1.06, odd 0.02);
    "stove-pipe" Barrel gilt::stove_pipe, [Scatter Shotgun], [Hob 0.5], 0, (weight 0.88, value 0.7, cool -0.06);
    "organ pipe" Barrel gilt::organ_pipe, [Scatter Shotgun Rifle], [Hob 0.5], 0, (noise 1.1, cool 0.04);
    "square bell" Muzzle gilt::square_bell, [Scatter Shotgun], [Hob 1.0], 0, (spread 1.05);
    "iron hoop" Muzzle gilt::iron_hoop, [Scatter Shotgun Rifle], [Hob 1.0], 0, ();
    "porridge pot" Muzzle gilt::porridge_pot, [Scatter], [Hob 0.5], 0, (spread 1.2, cool 0.02);
    "gatepost hound" Muzzle gilt::hound, [Scatter Rifle], [Hob 0.5], 2, (cool 0.08, noise 1.05);
    "watering-can rose" Muzzle gilt::rose, [Scatter Shotgun Rifle], [Hob 0.6], 0, (kick 0.88, spread 1.1);
    "cow-bell" Muzzle gilt::cow_bell, [Scatter Shotgun Rifle], [Hob 0.6], 0, (spread 1.06, noise 1.08, cool 0.03);
    "mended stock" Stock gilt::mended_stock, [Scatter Rifle Shotgun], [Hob 1.0], 0, ();
    "plank stock" Stock gilt::plank_stock, [Scatter Rifle Shotgun], [Hob 0.8], 0, (value 0.9);
    "forked bough" Stock gilt::forked_bough, [Scatter Rifle Shotgun], [Hob 0.6], 0, (kick 0.94, value 0.85);
    "laced stock" Stock gilt::laced_stock, [Scatter Rifle Shotgun], [Hob 1.0], 0, (kick 0.86);
    "notch block" Sight gilt::notch_block, [Scatter Rifle Shotgun], [Hob 1.0], 0, ();
    "horseshoe sight" Sight gilt::horseshoe, [Scatter Rifle Shotgun], [Hob 0.8], 0, (cool 0.03);
    "fork and nail" Sight gilt::fork_and_nail, [Scatter Rifle Shotgun], [Hob 0.8], 0, (spread 0.97);
    "candle-end" Sight gilt::candle, [Scatter Rifle Shotgun], [Hob 0.4], 0, (cool 0.03);
    "two-piece fore-end" Under gilt::two_piece, [Scatter Rifle Shotgun], [Hob 1.0], 0, ();
    "leather hand-guard" Under gilt::leather_guard, [Scatter Rifle Shotgun], [Hob 0.8], 0, (reload 0.98);
    "rolling-pin fore-end" Under gilt::rolling_pin, [Scatter Shotgun Rifle], [Hob 0.5], 0, (cool 0.03);
    "hay-fork" Under gilt::hay_fork, [Scatter Rifle Shotgun], [Hob 0.4], 0, (cool 0.04);
    "spring spike" Under gilt::spring_spike, [Scatter Rifle Shotgun], [Hob 0.5], 1, (cool 0.04);
    "powder horn" Charm gilt::powder_horn, [Scatter Rifle Shotgun Pistol], [Hob 1.0, Wrackham 0.4], 0, (reload 0.94);
    "shot pouch" Charm gilt::shot_pouch, [Scatter Rifle Shotgun], [Hob 0.8, Wrackham 0.3], 0, (load 1.05);
    "horse brass" Charm gilt::horse_brass, [Scatter Rifle Shotgun], [Hob 0.7], 1, (cool 0.03, value 1.05);
    "twine and patch" Charm gilt::twine_and_patch, [Scatter Rifle Shotgun], [Hob 1.0, Wrackham 0.3], 0, ();
    "notches" Charm gilt::notches, [Scatter Rifle Shotgun], [Hob 0.6, Wrackham 0.4], 0, (cool 0.03);
    "sprig" Charm gilt::sprig, [Scatter Rifle Shotgun], [Hob 0.6], 0, ();
    // ---- gilt: Wrackham
    "volley lock" Frame gilt::volley_lock, [Scatter], [Wrackham 1.0], 0, (load 0.2), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "deck-gun breech" Frame gilt::deck_gun, [Scatter], [Wrackham 0.8], 0, (weight 1.12, kick 1.05), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "whaler's lock" Frame gilt::whaler, [Rifle], [Wrackham 0.8], 0, (damage 1.4, load 0.2, weight 1.08, cool 0.03), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "three-decker action" Frame gilt::three_decker, [Shotgun Scatter], [Wrackham 1.0], 0, (load 0.34, weight 1.08, pace 0.5), works Break, without &[Slot::Grip, Slot::Mag];
    "bilge-pump action" Frame gilt::bilge_pump, [Shotgun], [Wrackham 0.8], 0, (), works Pump, without &[Slot::Grip, Slot::Mag, Slot::Under];
    "boarding lock" Frame gilt::boarding_lock, [Pistol], [Wrackham 1.0], 0, (damage 1.5, load 0.23, pace 1.2), works Break, without &[Slot::Mag, Slot::Stock];
    "ship's revolver" Frame gilt::ships_revolver, [Revolver Pistol], [Wrackham 1.0], 0, (load 0.88), works Wheel, without &[Slot::Mag, Slot::Stock];
    "pepperbox" Frame gilt::pepperbox, [Revolver Pistol], [Wrackham 0.8], 0, (load 0.8, spread 1.2, reach 0.8, cool 0.04), works Wheel, without &[Slot::Barrel, Slot::Muzzle, Slot::Sight, Slot::Under, Slot::Mag, Slot::Stock];
    "gun-carriage lock" Frame gilt::carriage_lock, [Scatter], [Wrackham 0.8], 0, (load 0.2, weight 1.14, kick 0.94, cool 0.05), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "ship's-wheel breech" Frame gilt::wheel_breech, [Shotgun Rifle Scatter], [Wrackham 0.8], 0, (load 0.6, weight 1.06, cool 0.06, odd 0.03), works Bolt, without &[Slot::Grip, Slot::Mag];
    "sea-service lock" Frame gilt::sea_service, [Pistol], [Wrackham 1.0], 0, (damage 2.2, load 0.12, pace 1.4, cool 0.03), works Muzzle, without &[Slot::Mag, Slot::Stock];
    "mouth-organ lock" Frame gilt::mouth_organ, [Revolver Pistol], [Wrackham 0.7], 0, (load 0.88, reload 0.9, weight 1.08, cool 0.06, odd 0.04), works Wheel, without &[Slot::Mag, Slot::Stock];
    "seven barrels" Barrel gilt::seven_barrels, [Scatter], [Wrackham 1.0], 0, (damage 1.08, spread 1.1, reload 1.2, weight 1.2, kick 1.2, cool 0.08);
    "duck's foot" Barrel gilt::ducks_foot, [Scatter Pistol], [Wrackham 0.8], 0, (load 1.5, spread 1.8, reload 1.1, cool 0.05);
    "cannon barrel" Barrel gilt::cannon_barrel, [Scatter Pistol Revolver Rifle Shotgun], [Wrackham 1.0], 0, (weight 1.05);
    "three barrels" Barrel gilt::three_barrels, [Shotgun Scatter Pistol Revolver], [Wrackham 1.0], 0, (load 1.5, weight 1.08, spread 1.04);
    "four in a frame" Barrel gilt::four_square, [Shotgun Scatter Pistol], [Wrackham 0.9], 0, (load 2.0, weight 1.1, spread 1.08);
    "harpoon tube" Barrel gilt::harpoon_tube, [Rifle], [Wrackham 1.0], 0, (damage 1.2, reach 0.7, pace 1.2, cool 0.08);
    "roped barrel" Barrel gilt::roped_barrel, [Rifle Shotgun Scatter Revolver Pistol], [Wrackham 1.0], 0, (noise 0.97);
    "spyglass barrel" Barrel gilt::spyglass_barrel, [Revolver Pistol Rifle Shotgun], [Wrackham 0.9], 0, (reach 1.08, cool 0.03);
    "brass lip" Muzzle gilt::gold_ring, [Shotgun Rifle Pistol Revolver Scatter], [Wrackham 1.0], 0, ();
    "bell mouth" Muzzle gilt::flared, [Shotgun Rifle Pistol Scatter Revolver], [Wrackham 0.8], 0, (spread 1.08);
    "ship's bell" Muzzle gilt::ships_bell, [Shotgun Scatter Rifle], [Wrackham 0.7], 0, (spread 1.1, noise 1.08, cool 0.03);
    "cod's mouth" Muzzle gilt::cods_mouth, [Shotgun Scatter Rifle Pistol Revolver], [Wrackham 0.5], 1, (cool 0.06);
    "rope grommet" Muzzle gilt::grommet, [Shotgun Scatter Rifle Pistol Revolver], [Wrackham 0.8], 0, ();
    "driftwood stock" Stock gilt::driftwood_stock, [Scatter Shotgun Rifle], [Wrackham 1.0], 0, ();
    "tiller stock" Stock gilt::tiller, [Scatter Shotgun Rifle], [Wrackham 0.8], 0, (weight 0.92, kick 1.05);
    "oar stock" Stock gilt::oar_stock, [Scatter Shotgun Rifle], [Wrackham 0.8], 0, (cool 0.02);
    "jawbone stock" Stock gilt::jawbone_stock, [Scatter Shotgun Rifle], [Wrackham 0.5], 1, (cool 0.07);
    "boarding grip" Grip gilt::boarding_grip, [Pistol Revolver], [Wrackham 1.0], 0, ();
    "corded grip" Grip gilt::corded_grip, [Pistol Revolver], [Wrackham 1.0], 0, (kick 0.94);
    "whale's-tooth grip" Grip gilt::tooth_grip, [Pistol Revolver], [Wrackham 0.6], 1, (cool 0.05, value 1.1);
    "monkey's-fist grip" Grip gilt::fist_grip, [Pistol Revolver], [Wrackham 0.8], 0, (weight 1.04, cool 0.02);
    "rowlock and pin" Sight gilt::rowlock, [Pistol Revolver Rifle Scatter Shotgun], [Wrackham 1.0], 0, ();
    "spyglass" Sight gilt::spyglass, [Rifle Scatter Shotgun], [Wrackham 0.7], 0, (spread 0.8, value 1.1, cool 0.04);
    "sextant" Sight gilt::sextant, [Rifle Shotgun Scatter], [Wrackham 0.4], 1, (spread 0.9, cool 0.06, odd 0.02);
    "compass" Sight gilt::compass, [Pistol Revolver Rifle Scatter Shotgun], [Wrackham 0.7], 0, (spread 0.94, cool 0.03);
    "deadeye" Sight gilt::deadeye, [Pistol Revolver Rifle Scatter Shotgun], [Wrackham 0.8], 0, (cool 0.02);
    "roped fore-end" Under gilt::roped_fore, [Rifle Shotgun Scatter Pistol], [Wrackham 1.0], 0, ();
    "swivel yoke" Under gilt::swivel_yoke, [Rifle Scatter], [Wrackham 0.8], 0, (kick 0.92, weight 1.05);
    "cutlass" Under gilt::cutlass, [Rifle Scatter Shotgun], [Wrackham 0.6], 0, (cool 0.05, weight 1.06);
    "boat-hook" Under gilt::boat_hook, [Rifle Scatter Shotgun], [Wrackham 0.5], 0, (cool 0.03);
    "brass ejector" Under gilt::gilt_ejector, [Revolver], [Wrackham 1.0], 0, (reload 0.95);
    "knuckle-bow" Under gilt::knuckle_bow, [Pistol Revolver], [Wrackham 0.7], 0, (weight 1.04, cool 0.05);
    "grapnel" Under gilt::grapnel, [Shotgun Scatter Rifle Pistol], [Wrackham 0.5], 0, (weight 1.04, cool 0.05);
    "cork float" Charm gilt::cork_float, [Scatter Shotgun Rifle Pistol Revolver], [Wrackham 1.0], 0, ();
    "letter in a bottle" Charm gilt::bottled_letter, [Scatter Shotgun Rifle Pistol Revolver], [Wrackham 0.6], 0, (cool 0.03);
    // ---- gilt: five whose first names (ribbon, funnel, belaying pin, barnacles, little anchor) were taken by others
    "silk ribbon" Charm gilt::ribbon, [Shotgun Rifle Long Scatter Pistol Revolver], [Verrier 0.7], 0, ();
    "oil-can funnel" Muzzle gilt::funnel, [Scatter Shotgun], [Hob 0.6], 0, (spread 1.14, value 0.9);
    "lashed belaying pin" Under gilt::belaying_pin, [Pistol Revolver Rifle Shotgun Scatter], [Wrackham 0.6], 0, (weight 1.04, cool 0.03);
    "barnacles on the lock" Charm gilt::barnacles, [Scatter Shotgun Rifle Pistol Revolver], [Wrackham 1.0], 0, (cool 0.02);
    "little anchor on a string" Charm gilt::little_anchor, [Scatter Shotgun Rifle Pistol Revolver], [Wrackham 0.8], 0, (cool 0.02);
    // ---- gilt: the same locks on rifles. There is only the one ball, so it is a heavy one
    "heavy coach lock" Frame gilt::coach_lock, [Rifle], [Verrier 1.0], 0, (damage 1.5, load 0.2, value 1.08), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "heavy village lock" Frame gilt::village_lock, [Rifle], [Hob 1.0], 0, (damage 1.5, load 0.2), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "heavy back lock" Frame gilt::back_lock, [Rifle], [Hob 0.8], 0, (damage 1.45, load 0.2, reload 0.94), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "heavy match lock" Frame gilt::match_lock, [Rifle], [Hob 0.6], 0, (damage 1.6, load 0.2, pace 1.1, value 0.8, odd -0.04), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "heavy volley lock" Frame gilt::volley_lock, [Rifle], [Wrackham 1.0], 0, (damage 1.4, load 0.2), works Muzzle, without &[Slot::Grip, Slot::Mag];
    "heavy gun-carriage lock" Frame gilt::carriage_lock, [Rifle], [Wrackham 0.8], 0, (damage 1.45, load 0.2, weight 1.14, kick 0.94, cool 0.05), works Muzzle, without &[Slot::Grip, Slot::Mag];
    // ---- gutterwork
    // frames: for one hand, for the shoulder, for the hip
    "lump receiver" Frame gutter::done::lump, [Pistol Smg], [Gutter 1.0], 0, ();
    "fevered receiver" Frame gutter::done::fevered, [Pistol Smg], [Gutter 0.8], 0, (cool 0.04);
    "two tins" Frame gutter::done::canned, [Pistol Smg], [Gutter 0.7], 0, (weight 0.82, spread 1.08, value 0.9);
    "box-ahead receiver" Frame gutter::done::box_ahead, [Pistol], [Gutter 0.7], 0, (load 1.1, spread 0.92, weight 1.1);
    "bare pipe" Frame gutter::done::bare_pipe, [Pistol Smg Carbine Rifle], [Gutter 1.0], 0, (weight 0.9, value 0.95);
    "cracked receiver" Frame gutter::done::cracked, [Smg Carbine Rifle], [Gutter 0.9], 1, (damage 1.05, cool 0.06);
    "road sign receiver" Frame gutter::done::road_sign, [Smg Carbine Rifle], [Gutter 0.8], 0, (cool 0.04);
    "plank receiver" Frame gutter::done::plank, [Carbine Rifle], [Gutter 0.7], 0, (weight 1.05, spread 1.05, value 0.85);
    "door-bolt receiver" Frame gutter::done::door_bolt, [Shotgun], [Gutter 1.0], 0, ();
    "plumber's receiver" Frame gutter::done::plumbers_pump, [Shotgun], [Gutter 0.8], 0, (pace 0.96, weight 1.05);
    "door-hinge breech" Frame gutter::done::door_hinge, [Shotgun], [Gutter 0.8], 0, (load 0.34, pace 0.7, reload 0.8, weight 0.9), works Break;
    "great hinge breech" Frame gutter::done::door_hinge, [Thumper], [Gutter 1.0], 0, ();
    "letter-box breech" Frame gutter::done::letter_box, [Thumper], [Gutter 0.8], 0, (weight 1.08, cool 0.04);
    "hydrant breech" Frame gutter::done::hydrant, [Thumper], [Gutter 0.7], 1, (weight 1.15, kick 0.9, cool 0.04);
    "boiler" Frame gutter::done::boiler, [Flamer], [Gutter 1.0], 0, (weight 1.08);
    "bathroom pipework" Frame gutter::done::pipework, [Flamer], [Gutter 0.9], 0, (weight 0.92);
    "kettle" Frame gutter::done::kettle, [Flamer], [Gutter 0.5], 0, (cool 0.06, weight 0.9);
    "mangle" Frame gutter::done::mangle, [Rotary], [Gutter 1.0], 0, (pace 1.06, weight 1.05);
    "mower engine" Frame gutter::done::engine, [Rotary], [Gutter 0.9], 0, (noise 1.12, pace 0.95);
    "sewing machine" Frame gutter::done::sewing_machine, [Rotary], [Gutter 0.5], 1, (noise 0.85, cool 0.08, spread 0.92);
    "fuse box" Frame gutter::done::fuse_box, [Arc], [Gutter 1.0], 0, ();
    "toaster" Frame gutter::done::toaster, [Arc], [Gutter 0.6], 0, (cool 0.08, weight 0.85);
    "transformer" Frame gutter::done::transformer, [Arc], [Gutter 0.8], 0, (damage 1.06, weight 1.12);
    // barrels
    "gutter barrel" Barrel gutter::done::pipe, [Pistol Smg Carbine Rifle], [Gutter 1.0], 0, ();
    "strapped pipe" Barrel gutter::done::strapped_pipe, [Pistol Smg Carbine], [Gutter 0.8], 0, ();
    "punched shroud" Barrel gutter::done::slotted, [Smg Carbine Rifle], [Gutter 0.8], 1, (noise 0.95, cool 0.05, weight 1.05);
    "bed-spring barrel" Barrel gutter::done::sprung, [Pistol Smg Carbine], [Gutter 0.7], 0, (kick 0.9);
    "bicycle pump" Barrel gutter::done::bicycle_pump, [Pistol Smg], [Gutter 0.7], 0, (noise 0.92, reach 0.96);
    "shelf upright" Barrel gutter::done::shelf_upright, [Smg Carbine Rifle Shotgun], [Gutter 0.8], 0, (spread 0.95);
    "chained barrel" Barrel gutter::done::chained, [Smg Carbine Rifle], [Gutter 0.6], 0, (weight 1.06);
    "water main" Barrel gutter::done::water_main, [Shotgun Thumper Rifle], [Gutter 0.9], 0, (damage 1.06, weight 1.15);
    "two pipes" Barrel gutter::done::two_pipes, [Shotgun Thumper], [Gutter 0.8], 0, (pace 0.92, spread 1.08, weight 1.08);
    "stove pipe" Barrel gutter::done::stove_pipe, [Shotgun Thumper], [Gutter 0.7], 0, (weight 0.85, spread 1.1);
    "flame lance" Barrel gutter::done::lance, [Flamer], [Gutter 1.0], 0, (reach 1.12);
    "kitchen tap" Barrel gutter::done::kitchen_tap, [Flamer], [Gutter 0.7], 0, (cool 0.06);
    "garden hose" Barrel gutter::done::garden_hose, [Flamer], [Gutter 0.7], 0, (weight 0.92, spread 1.1);
    "bundle of pipes" Barrel gutter::done::bundle, [Rotary], [Gutter 1.0], 0, ();
    "four gutters" Barrel gutter::done::gutters, [Rotary], [Gutter 0.8], 0, (spread 1.06, weight 0.95);
    "three drains" Barrel gutter::done::drains, [Rotary], [Gutter 0.7], 0, (damage 1.1, pace 1.08);
    "forked rod" Barrel gutter::done::forked_rod, [Arc], [Gutter 1.0], 0, ();
    "cage lamp" Barrel gutter::done::cage_lamp, [Arc], [Gutter 0.8], 0, (reach 0.92, damage 1.05);
    "car aerials" Barrel gutter::done::aerials, [Arc], [Gutter 0.8], 0, (reach 1.1, weight 0.92);
    // what is on the end of it
    "fat silencer" Muzzle gutter::done::silencer, [Pistol Smg Carbine Rifle], [Gutter 0.6, Quietline 0.4], 0, (noise 0.4, reach 0.92);
    "hot silencer" Muzzle gutter::done::hot_silencer, [Pistol Smg Carbine Rifle], [Gutter 0.4], 1, (noise 0.45, reach 0.92, cool 0.06);
    "tin silencer" Muzzle gutter::done::tin_silencer, [Pistol Smg Carbine Rifle Shotgun], [Gutter 0.6], 0, (noise 0.6, reach 0.95);
    "plumber's cross" Muzzle gutter::done::plumbers_cross, [Pistol Smg Carbine Rifle Shotgun Thumper], [Gutter 0.6], 0, (kick 0.75, noise 1.1);
    "great nut" Muzzle gutter::done::big_nut, [Pistol Smg Carbine Rifle Shotgun Thumper], [Gutter 0.7], 0, (weight 1.03);
    "funnel" Muzzle gutter::done::funnel, [Pistol Shotgun Thumper], [Gutter 0.6], 0, (spread 1.25, noise 1.08);
    "trap jaws" Muzzle gutter::done::jaws, [Smg Carbine Rifle Shotgun], [Gutter 0.45], 1, (cool 0.08);
    "exhaust end" Muzzle gutter::done::exhaust, [Smg Carbine Rifle Shotgun Thumper], [Gutter 0.6], 0, (noise 1.06);
    // stocks
    "fence stock" Stock gutter::done::plank_stock, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 1.0], 0, (value 0.95);
    "studded stock" Stock gutter::done::studded_stock, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.9], 1, (kick 0.92);
    "hospital crutch" Stock gutter::done::crutch, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.6], 0, (weight 0.95);
    "wire stock" Stock gutter::done::wire_stock, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.8], 0, (weight 0.88, kick 1.08);
    "chair-leg stock" Stock gutter::done::turned_leg, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.7], 0, ();
    "boot stock" Stock gutter::done::boot_stock, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.6], 0, (kick 0.8);
    "spade stock" Stock gutter::done::spade_handle, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.6], 0, ();
    // what the hand closes on
    "gutter grip" Grip gutter::done::strapped_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 1.0], 0, ();
    "thin grip" Grip gutter::done::thin_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.9], 0, ();
    "rag grip" Grip gutter::done::rag_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.9], 0, (kick 0.96);
    "bicycle grip" Grip gutter::done::bicycle_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.6], 0, (kick 0.95);
    "pipe grip" Grip gutter::done::pipe_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.6], 0, ();
    "haft grip" Grip gutter::done::haft_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.6], 0, ();
    "door-knob grip" Grip gutter::done::knob_grip, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.45], 0, (cool 0.03);
    // what is in it
    "bent stick" Mag gutter::done::bent_stick, [Smg Carbine], [Gutter 1.0], 0, ();
    "wound drum" Mag gutter::done::wound_drum, [Smg Carbine], [Gutter 0.6], 1, (load 1.6, weight 1.12, reload 1.15);
    "sweet tin" Mag gutter::done::sweet_tin, [Smg Carbine Rifle], [Gutter 0.7], 0, (load 0.9);
    "taped pair" Mag gutter::done::taped_pair, [Smg Carbine], [Gutter 0.6], 0, (reload 0.8, weight 1.08);
    "pipe magazine" Mag gutter::done::pipe_mag, [Smg Carbine Rifle], [Gutter 0.6], 0, (load 1.1, reload 1.05);
    "belly box" Mag gutter::done::belly_box, [Rifle], [Gutter 0.8], 0, (load 1.2);
    "wire basket" Mag gutter::done::wire_basket, [Rifle Carbine], [Gutter 0.7], 0, (weight 0.96, reload 0.95);
    "gas bottle" Mag gutter::done::gas_bottle, [Flamer], [Gutter 1.0], 0, ();
    "corridor extinguisher" Mag gutter::done::extinguisher, [Flamer], [Gutter 0.8], 0, (load 1.1);
    "jam jars" Mag gutter::done::jam_jars, [Flamer], [Gutter 0.5], 0, (load 0.8, weight 0.9, cool 0.04);
    "petrol can" Mag gutter::done::jerrycan, [Flamer], [Gutter 0.7], 0, (load 1.25, weight 1.12);
    "bucket" Mag gutter::done::bucket, [Rotary], [Gutter 1.0], 0, ();
    "oil drum" Mag gutter::done::oil_drum, [Rotary], [Gutter 0.8], 0, (load 1.2, weight 1.08);
    "chain box" Mag gutter::done::chain_box, [Rotary], [Gutter 0.8], 0, (reload 0.92);
    "truck battery" Mag gutter::done::car_battery, [Arc], [Gutter 1.0], 0, (load 1.2, weight 1.15);
    "torch cells" Mag gutter::done::torch_cells, [Arc], [Gutter 0.8], 0, (load 0.85, weight 0.92);
    "storm jar" Mag gutter::done::storm_jar, [Arc], [Gutter 0.5], 1, (damage 1.06, cool 0.08);
    // what one looks along
    "ladder rail" Sight gutter::done::ladder_rail, [Pistol Smg Carbine Rifle], [Gutter 1.0], 0, ();
    "flat rail" Sight gutter::done::flat_rail, [Pistol Smg Carbine Rifle Shotgun Arc], [Gutter 0.8], 0, ();
    "nail and washer" Sight gutter::done::nail_and_washer, [Pistol Smg Carbine Rifle Shotgun Thumper], [Gutter 0.8], 0, (value 0.97);
    "cutlery sight" Sight gutter::done::cutlery, [Pistol Smg Carbine Shotgun Thumper Arc], [Gutter 0.6], 0, ();
    "spanner rail" Sight gutter::done::spanner, [Smg Carbine Rifle Shotgun Thumper Arc], [Gutter 0.7], 0, ();
    "bottle glass" Sight gutter::done::bottle_glass, [Smg Carbine Rifle Thumper], [Gutter 0.5], 1, (spread 0.8, cool 0.05);
    "wing mirror" Sight gutter::done::wing_mirror, [Smg Carbine Shotgun Thumper Arc], [Gutter 0.4], 0, (cool 0.03);
    // what is under it
    "slip of wood" Under gutter::done::slip, [Pistol Smg], [Gutter 0.8], 0, ();
    "hot box" Under gutter::done::hot_box, [Pistol Smg], [Gutter 0.5], 1, (kick 0.85, weight 1.08);
    "filed blade" Under gutter::done::stepped_blade, [Smg Carbine Rifle Shotgun], [Gutter 0.7], 1, (cool 0.06, weight 1.06);
    "kitchen knife" Under gutter::done::kitchen_knife, [Pistol Smg Carbine Rifle Shotgun Thumper], [Gutter 0.6], 0, (cool 0.03);
    "second grip" Under gutter::done::second_grip, [Smg Carbine Flamer Thumper Arc], [Gutter 0.8], 0, (kick 0.88);
    "half a saw" Under gutter::done::half_saw, [Carbine Rifle Shotgun], [Gutter 0.45], 1, (cool 0.08, weight 1.05);
    "taped torch" Under gutter::done::taped_torch, [Pistol Smg Carbine Shotgun Thumper], [Gutter 0.5], 0, ();
    "rag fore-end" Under gutter::done::rag_fore, [Smg Carbine Rifle Arc], [Gutter 0.8], 0, ();
    "plank fore-end" Under gutter::done::plank_fore, [Smg Carbine Rifle Arc], [Gutter 0.8], 0, ();
    "chair legs" Under gutter::done::chair_legs, [Carbine Rifle], [Gutter 0.4], 0, (spread 0.88, weight 1.06);
    "allotment fork" Under gutter::done::garden_fork, [Carbine Rifle Shotgun Thumper], [Gutter 0.4], 0, (cool 0.04);
    "pram wheel" Under gutter::done::pram_wheel, [Rotary], [Gutter 0.7], 0, (weight 0.85);
    "dustpan" Under gutter::done::dustpan, [Rotary Smg], [Gutter 0.5], 0, (value 1.05);
    "bicycle lamp" Under gutter::done::bicycle_lamp, [Rotary Flamer Thumper Arc Rifle Carbine], [Gutter 0.5], 0, ();
    "drip tin" Under gutter::done::drip_tin, [Flamer], [Gutter 0.7], 0, ();
    "dustbin lid" Under gutter::done::lid_shield, [Flamer Arc], [Gutter 0.5], 0, (weight 1.08, kick 0.96);
    "rag banner" Under gutter::done::banner, [Spear], [Gutter 0.7], 0, (cool 0.06);
    // what it does not need
    "streamer" Charm gutter::done::streamer, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc Spear], [Gutter 1.0], 0, (cool 0.03);
    "string of teeth" Charm gutter::done::teeth, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc Spear], [Gutter 0.6], 1, (cool 0.05);
    "number plate" Charm gutter::done::number_plate, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.7], 0, ();
    "dog tags" Charm gutter::done::dog_tags, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc Spear], [Gutter 0.6], 1, (cool 0.04);
    "padlock" Charm gutter::done::padlock, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc Spear], [Gutter 0.6], 0, ();
    "tally" Charm gutter::done::tally, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.6], 0, (cool 0.04);
    "playing card" Charm gutter::done::playing_card, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.5], 1, (cool 0.04);
    "polished cog" Charm gutter::done::cog, [Pistol Smg Carbine Rifle Shotgun Thumper Flamer Rotary Arc], [Gutter 0.5], 2, (value 1.06, cool 0.03);
    // the Kiln, which there is only one of
    "kiln receiver" Frame gutter::done::kiln_receiver, [Smg Carbine], [Gutter 1.0], 5, ();
    "kiln shroud" Barrel gutter::done::kiln_shroud, [Smg Carbine], [Gutter 1.0], 5, ();
    "kiln stock" Stock gutter::done::kiln_stock, [Smg Carbine], [Gutter 1.0], 5, ();
    "kiln grip" Grip gutter::done::kiln_grip, [Smg Carbine], [Gutter 1.0], 5, ();
    "kiln drum" Mag gutter::done::kiln_drum, [Smg Carbine], [Gutter 1.0], 5, (load 1.6, weight 1.15, reload 1.15);
    "kiln sights" Sight gutter::done::kiln_sights, [Smg Carbine], [Gutter 1.0], 5, ();
    "kiln bayonet" Under gutter::done::kiln_bayonet, [Smg Carbine], [Gutter 1.0], 5, ();
    // spears: shaft, head, foot, and what is on the neck
    "sectioned haft" Frame gutter::done::sectioned_haft, [Spear], [Gutter 1.0], 0, (cool 0.04);
    "scaffold pole" Frame gutter::done::scaffold_pole, [Spear], [Gutter 1.0], 0, (weight 1.12);
    "mended broomstick" Frame gutter::done::broomstick, [Spear], [Gutter 0.9], 0, (weight 0.8, value 0.8);
    "screwed rods" Frame gutter::done::screwed_rods, [Spear], [Gutter 0.7], 0, ();
    "three-bladed head" Barrel gutter::done::three_blades, [Spear], [Gutter 0.7], 1, (damage 1.12, weight 1.15, cool 0.08);
    "give-way blade" Barrel gutter::done::sign_blade, [Spear], [Gutter 0.8], 0, (damage 1.04, cool 0.04);
    "harrow head" Barrel gutter::done::harrow, [Spear], [Gutter 0.7], 0, (damage 1.02, pace 1.03);
    "mower blade" Barrel gutter::done::mower_blade, [Spear], [Gutter 0.7], 0, (damage 1.08, pace 1.04);
    "digging fork" Barrel gutter::done::digging_fork, [Spear], [Gutter 0.8], 0, ();
    "rebar point" Barrel gutter::done::rebar_point, [Spear], [Gutter 0.9], 0, (damage 0.98, pace 0.95);
    "hammer foot" Stock gutter::done::hammer_foot, [Spear], [Gutter 0.8], 0, (weight 1.1);
    "tap foot" Stock gutter::done::tap_foot, [Spear], [Gutter 0.5], 0, (weight 1.05, cool 0.03);
    "spike foot" Stock gutter::done::spike_foot, [Spear], [Gutter 0.8], 0, ();
    "walking-stick foot" Stock gutter::done::rubber_foot, [Spear], [Gutter 0.7], 0, ();
    "chain foot" Stock gutter::done::chain_foot, [Spear], [Gutter 0.5], 0, (weight 1.05);
    "hand rags" Grip gutter::done::hand_rags, [Spear], [Gutter 1.0], 0, ();
    "racket tape" Grip gutter::done::hand_tape, [Spear], [Gutter 0.7], 0, ();
    "hose sleeves" Grip gutter::done::hose_sleeves, [Spear], [Gutter 0.7], 0, ();
    "wheel guard" Sight gutter::done::wheel_guard, [Spear], [Gutter 0.7], 0, (weight 1.05);
    "saucepan guard" Sight gutter::done::bowl_guard, [Spear], [Gutter 0.6], 0, (weight 1.04);
    "neck lugs" Sight gutter::done::lugs, [Spear], [Gutter 0.6], 0, ();
    "barbed neck" Under gutter::done::barbed, [Spear], [Gutter 0.8], 0, (cool 0.04);
    "butcher's hook" Under gutter::done::meat_hook, [Spear], [Gutter 0.6], 0, ();
    // ---- Tarnish: frames
    "windowed frame" Frame tarnish::windowed, [Pistol], [Tarnish 1.0], 0, (), without &[Slot::Stock];
    "banded pistol frame" Frame tarnish::banded_pistol, [Pistol], [Tarnish 1.0], 0, (), without &[Slot::Stock];
    "heavy windowed frame" Frame tarnish::paperweight, [Pistol], [Tarnish 0.7], 1, (damage 1.08, weight 1.25), without &[Slot::Stock];
    "banded machine pistol" Frame tarnish::banded_smg, [Pistol], [Tarnish 0.5], 1, (load 1.4, pace 0.85, spread 1.2), works Auto, without &[Slot::Stock];
    "banded receiver" Frame tarnish::banded_smg, [Smg], [Tarnish 1.0], 0, (), without &[Slot::Stock];
    "tramline receiver" Frame tarnish::tramline, [Smg], [Tarnish 0.7], 0, (), without &[Slot::Stock];
    "tramline receiver, stocked" Frame tarnish::tramline, [Smg Carbine], [Tarnish 0.4], 0, ();
    "square receiver" Frame tarnish::blocky, [Smg], [Tarnish 0.7], 0, (), without &[Slot::Stock];
    "square receiver, stocked" Frame tarnish::blocky, [Smg], [Tarnish 0.4], 0, ();
    "two-storey receiver" Frame tarnish::storeyed, [Smg Carbine], [Tarnish 0.8], 0, (), without &[Slot::Stock];
    "two-storey receiver, stocked" Frame tarnish::storeyed, [Carbine], [Tarnish 0.4], 0, ();
    "top-fed receiver" Frame tarnish::topfed, [Carbine Smg], [Tarnish 0.7], 1, (), without &[Slot::Stock];
    "top-fed receiver, stocked" Frame tarnish::topfed, [Carbine], [Tarnish 0.3], 1, ();
    "long windowed receiver" Frame tarnish::lunchbox, [Carbine], [Tarnish 1.0], 0, (), without &[Slot::Stock];
    "trunk-fed receiver" Frame tarnish::suitcase, [Carbine], [Tarnish 0.4], 1, (load 1.8, weight 1.7, reload 1.5, kick 0.8), without &[Slot::Stock];
    "window revolver frame" Frame tarnish::whistle, [Revolver], [Tarnish 1.0], 0, (), without &[Slot::Stock];
    "nutcracker frame" Frame tarnish::nutcracker, [Revolver], [Tarnish 0.8], 0, (reload 0.8), works TopBreak, without &[Slot::Stock];
    "beetle frame" Frame tarnish::beetle, [Revolver], [Tarnish 0.8], 0, (weight 0.8), without &[Slot::Stock];
    "loop-lever receiver" Frame tarnish::mares_nest, [Rifle], [Tarnish 0.9], 0, (pace 0.8, damage 0.9, cool 0.06), works Lever, without &[Slot::Stock];
    "curtain-rod receiver" Frame tarnish::curtain_rod, [Rifle], [Tarnish 0.9], 0, ();
    "curtain-rod receiver, sawn off" Frame tarnish::curtain_rod, [Rifle], [Tarnish 0.4], 0, (weight 0.8, spread 1.2), without &[Slot::Stock];
    "long copper box, rifled" Frame tarnish::bread_knife, [Rifle], [Tarnish 0.5], 0, (pace 0.85), works Pump, without &[Slot::Stock];
    "sawn-off breech" Frame tarnish::black_eyes, [Shotgun], [Tarnish 0.8], 0, (spread 1.3, load 0.34, weight 0.85), works Break, without &[Slot::Stock];
    "square breech" Frame tarnish::radiator, [Shotgun], [Tarnish 1.0], 0, (weight 0.8, spread 1.15), without &[Slot::Stock];
    "one-piece frame and slide" Frame tarnish::pot_belly, [Shotgun], [Tarnish 0.8], 0, (), without &[Slot::Stock];
    "long copper box" Frame tarnish::bread_knife, [Shotgun], [Tarnish 0.8], 0, (), without &[Slot::Stock];
    "long copper box, stocked" Frame tarnish::bread_knife, [Shotgun], [Tarnish 0.5], 0, ();
    "jam-jar breech" Frame tarnish::jam_jar, [Thumper], [Tarnish 1.0], 0, ();
    "jam-jar breech, sawn off" Frame tarnish::jam_jar, [Thumper], [Tarnish 0.6], 0, (weight 0.8, kick 1.1), without &[Slot::Stock];
    "square breech, bored out" Frame tarnish::radiator, [Thumper], [Tarnish 0.8], 0, (load 1.5, reload 1.2), works Pump, without &[Slot::Stock];
    "nutcracker, bored out" Frame tarnish::nutcracker, [Thumper], [Tarnish 0.6], 1, (load 2.5, reload 1.4), works TopBreak, without &[Slot::Stock];
    "barrel-organ case" Frame tarnish::barrel_organ, [Rotary], [Tarnish 1.0], 0, (pace 1.6, cool 0.10), works Crank, without &[Slot::Stock, Slot::Mag];
    "mincer case" Frame tarnish::mincer, [Rotary], [Tarnish 0.8], 0, (pace 1.5, cool 0.08), works Crank, without &[Slot::Stock, Slot::Mag];
    "mangle case" Frame tarnish::mangle, [Rotary], [Tarnish 0.7], 1, (), without &[Slot::Stock];
    // ---- Tarnish: barrels and what is on the end of them
    "corroded barrel" Barrel tarnish::corroded, [Pistol Revolver Smg Carbine Rifle], [Tarnish 1.0], 0, ();
    "heavy corroded barrel" Barrel tarnish::heavy_corroded, [Pistol Revolver Carbine Rifle Shotgun], [Tarnish 0.5], 0, (weight 1.05);
    "wide corroded barrel" Barrel tarnish::wide_corroded, [Shotgun Thumper], [Tarnish 1.0], 0, ();
    "clean copper barrel" Barrel tarnish::clean, [Shotgun Pistol Revolver Rifle], [Tarnish 0.8], 0, ();
    "ringed copper barrel" Barrel tarnish::ringed, [Shotgun Pistol Smg Carbine Rifle], [Tarnish 0.8], 0, ();
    "knuckled barrel" Barrel tarnish::knuckled, [Smg Carbine Rifle Shotgun Revolver], [Tarnish 0.7], 0, (noise 1.05);
    "barrel over tube" Barrel tarnish::over_and_under, [Rifle Shotgun Carbine], [Tarnish 0.8], 0, (load 1.1);
    "twin barrels" Barrel tarnish::twins, [Shotgun], [Tarnish 0.6], 0, ();
    "open-mouthed barrel" Barrel tarnish::open_mouthed, [Smg Pistol Carbine], [Tarnish 0.6], 0, (noise 1.1);
    "two-storey shroud" Barrel tarnish::storeyed_shroud, [Smg Carbine], [Tarnish 0.7], 0, (kick 0.92);
    "plated shroud" Barrel tarnish::plated_shroud, [Carbine Smg], [Tarnish 0.7], 0, (kick 0.92);
    "stovepipe" Barrel tarnish::stovepipe, [Thumper], [Tarnish 1.0], 0, ();
    "kettle barrel" Barrel tarnish::kettle, [Thumper], [Tarnish 0.8], 0, (reach 0.9, weight 0.95);
    "six thin pipes" Barrel tarnish::six_pipes, [Rotary], [Tarnish 1.0], 0, ();
    "four square pipes" Barrel tarnish::four_pipes, [Rotary], [Tarnish 0.8], 0, (weight 1.05);
    "three odd pipes" Barrel tarnish::three_pipes, [Rotary], [Tarnish 0.7], 0, (spread 1.15);
    "copper collar" Muzzle tarnish::collar, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper], [Tarnish 1.0], 0, ();
    "corroded collar" Muzzle tarnish::dead_collar, [Pistol Revolver Smg Carbine Rifle Shotgun], [Tarnish 0.5], 0, ();
    "slotted copper box" Muzzle tarnish::slotted, [Pistol Smg Carbine Rifle Shotgun], [Tarnish 0.6], 0, (kick 0.85, noise 1.05);
    "copper trumpet" Muzzle tarnish::trumpet, [Shotgun Pistol Revolver Thumper Rifle], [Tarnish 0.5], 0, (noise 1.1, spread 1.08);
    "tin hush" Muzzle tarnish::tin_hush, [Pistol Smg Carbine Rifle], [Tarnish 0.5], 1, (noise 0.45, reach 0.94);
    "copper crown" Muzzle tarnish::crown, [Pistol Revolver Carbine Rifle Shotgun Thumper], [Tarnish 0.4], 1, (cool 0.03);
    // ---- Tarnish: stocks, on the few that have one
    "copper wire stock" Stock tarnish::wire_stock, [Smg Carbine Rifle Shotgun Thumper], [Tarnish 1.0], 0, (weight 0.92, kick 1.05);
    "wine plank stock" Stock tarnish::plank_stock, [Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.8], 0, ();
    "crutch stock" Stock tarnish::crutch, [Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.7], 0, ();
    "corroded window stock" Stock tarnish::window_stock, [Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.7], 0, (kick 0.95);
    // ---- Tarnish: grips
    "copper-strapped grip" Grip tarnish::strapped, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper Rotary], [Tarnish 1.0], 0, ();
    "bare wine grip" Grip tarnish::bare_grip, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.7], 0, ();
    "copper-footed grip" Grip tarnish::footed, [Pistol Revolver Smg Carbine Shotgun Thumper Rotary], [Tarnish 0.7], 0, ();
    "upright grip" Grip tarnish::upright, [Pistol Smg Rotary], [Tarnish 0.6], 0, ();
    "toed grip" Grip tarnish::toed, [Pistol Revolver Smg Carbine Thumper], [Tarnish 0.5], 0, ();
    "sawn stock" Grip tarnish::sawn, [Shotgun Rifle Revolver], [Tarnish 0.8], 0, ();
    "stump of a stock" Grip tarnish::stump, [Shotgun Rifle], [Tarnish 0.8], 0, ();
    "beaked grip" Grip tarnish::beak, [Revolver Pistol Rifle Shotgun], [Tarnish 0.6], 0, ();
    // ---- Tarnish: magazines
    "flush magazine" Mag tarnish::flush, [Pistol], [Tarnish 1.0], 0, ();
    "black-footed magazine" Mag tarnish::black_foot, [Pistol Smg], [Tarnish 0.8], 0, ();
    "drainpipe magazine" Mag tarnish::drainpipe, [Pistol], [Tarnish 0.6], 0, (load 1.5, reload 1.05);
    "stick magazine" Mag tarnish::stick, [Smg Carbine], [Tarnish 1.0], 0, ();
    "slab magazine" Mag tarnish::slab, [Smg Carbine], [Tarnish 0.8], 0, (load 1.15);
    "crooked magazine" Mag tarnish::crooked, [Smg Carbine], [Tarnish 0.8], 0, (load 1.1);
    "caged magazine" Mag tarnish::caged, [Smg Carbine], [Tarnish 0.7], 0, ();
    "tin magazine" Mag tarnish::tin, [Smg Carbine Rotary], [Tarnish 0.7], 0, ();
    "trunk magazine" Mag tarnish::trunk, [Carbine Rotary], [Tarnish 0.5], 1, (load 1.7, reload 1.3, weight 1.15);
    "polish-tin magazine" Mag tarnish::polish_tin, [Pistol Smg Carbine Rotary], [Tarnish 0.5], 1, (load 1.6, reload 1.2);
    // ---- Tarnish: sights
    "two beads" Sight tarnish::beads, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper], [Tarnish 1.0], 0, ();
    "ring and post" Sight tarnish::ring_and_post, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.9], 0, (spread 0.95);
    "copper ears" Sight tarnish::ears, [Pistol Smg Carbine Rifle Shotgun Thumper], [Tarnish 0.8], 0, (spread 0.96);
    "peg and bead" Sight tarnish::peg, [Pistol Smg Carbine Revolver], [Tarnish 0.8], 0, ();
    "whistle rib" Sight tarnish::whistle_rib, [Revolver Pistol Shotgun Rifle], [Tarnish 0.7], 0, (cool 0.06);
    "long-footed post" Sight tarnish::long_foot, [Carbine Rifle Shotgun], [Tarnish 0.6], 0, (spread 0.95);
    "copper spyglass" Sight tarnish::spyglass, [Rifle Carbine], [Tarnish 0.5], 2, (spread 0.72, cool 0.06, value 1.2);
    // ---- Tarnish: what hangs below
    "dark tube" Under tarnish::dark_tube, [Pistol Revolver Smg], [Tarnish 0.8], 0, ();
    "copper chin" Under tarnish::copper_chin, [Smg Pistol Carbine], [Tarnish 0.9], 0, ();
    "wine chin" Under tarnish::wine_chin, [Revolver Smg Carbine Rifle], [Tarnish 0.9], 0, ();
    "skeleton key" Under tarnish::skeleton_key, [Smg Carbine], [Tarnish 0.5], 0, (cool 0.04);
    "drawer handle" Under tarnish::drawer_handle, [Smg Carbine], [Tarnish 0.8], 0, (kick 0.92);
    "copper rod" Under tarnish::copper_rod, [Carbine Smg Pistol Revolver Rifle Shotgun Thumper], [Tarnish 0.7], 0, ();
    "wine tray" Under tarnish::tray, [Pistol Smg Carbine], [Tarnish 0.6], 0, (weight 1.06);
    "copper legs" Under tarnish::legs, [Carbine Rifle], [Tarnish 0.4], 1, (spread 0.85, weight 1.08);
    "wide bayonet" Under tarnish::wide_bayonet, [Shotgun Rifle Carbine Thumper], [Tarnish 0.6], 1, (cool 0.08, weight 1.06);
    // ---- Tarnish: what it does not need
    "pawn ticket" Charm tarnish::pawn_ticket, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper Rotary], [Tarnish 1.0], 0, (cool 0.03);
    "three washers" Charm tarnish::washers, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper Rotary], [Tarnish 0.7], 0, (cool 0.03);
    "thimble bell" Charm tarnish::thimble_bell, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper Rotary], [Tarnish 0.4], 1, (cool 0.05, noise 1.02);
    "tally plate" Charm tarnish::tally, [Pistol Revolver Smg Carbine Rifle Shotgun Thumper Rotary], [Tarnish 0.8], 0, (cool 0.04);
    // ---- Tarnish: knives, out of what was left over
    "drawer-knob handle" Frame tarnish::drawer_knob, [Knife], [Tarnish 1.0], 0, ();
    "spent barrel handle" Frame tarnish::spent_barrel, [Knife], [Tarnish 0.8], 0, ();
    "loaf blade" Barrel tarnish::loaf_blade, [Knife], [Tarnish 1.0], 0, ();
    "key blade" Barrel tarnish::key_blade, [Knife], [Tarnish 0.7], 0, ();
    "copper leaf blade" Barrel tarnish::leaf_blade, [Knife], [Tarnish 0.8], 0, ();
    "copper crosspiece" Sight tarnish::crosspiece, [Knife], [Tarnish 0.8], 0, ();
    // ---- Quietline: frames
    "palm receiver" Frame neat::palm, [Pistol], [Quietline 1.0], 0, (weight 0.9, cool 0.02), without &[Slot::Mag, Slot::Stock];
    "folding receiver" Frame neat::folding, [Smg Pistol], [Quietline 1.0], 0, (weight 0.85, spread 1.08);
    "buffered receiver" Frame neat::buffered, [Smg Pistol], [Quietline 1.0], 0, (kick 0.85, weight 1.04);
    "tubed receiver" Frame neat::tubed, [Carbine Smg], [Quietline 1.0], 0, ();
    "strip receiver" Frame neat::strip, [Smg Carbine], [Quietline 1.0], 0, (weight 0.95);
    "broad receiver" Frame neat::broad, [Smg Shotgun Carbine], [Quietline 1.0], 0, (weight 1.1, load 1.1), works Auto;
    "slab receiver" Frame neat::slabbed, [Carbine Smg], [Quietline 1.0], 0, (weight 1.08, spread 0.95);
    "back-to-front receiver" Frame neat::behind, [Carbine Long Smg], [Quietline 1.0], 0, (weight 0.95, reload 1.08, reach 1.05), works Auto, without &[Slot::Mag, Slot::Stock];
    "porthole receiver" Frame neat::windowed, [Shotgun Long Carbine], [Quietline 1.0], 0, (weight 1.08, kick 0.96), works Auto;
    "purse receiver" Frame neat::purse, [Pistol Smg], [Quietline 0.7], 1, (cool 0.10, value 1.15, weight 0.9);
    "plain tube receiver" Frame neat::plain_tube, [Smg Pistol Carbine], [Quietline 1.0], 0, (value 0.78, cool -0.05);
    "pump receiver" Frame neat::pumped, [Shotgun], [Quietline 1.0], 0, (), without &[Slot::Mag, Slot::Under];
    "pocket receiver" Frame neat::two_shot, [Shotgun], [Quietline 0.8], 0, (load 0.34, pace 0.42, reload 0.8, weight 0.78, value 0.85), works Break, without &[Slot::Barrel, Slot::Muzzle, Slot::Mag, Slot::Sight, Slot::Under];
    "take-down receiver" Frame neat::takedown, [Long], [Quietline 1.0], 0, (weight 0.88, spread 0.92);
    "skeleton receiver" Frame neat::skeleton, [Carbine Long], [Quietline 0.8], 0, (weight 0.8, cool 0.05, kick 1.05), works Auto;
    // ---- Raijin: frames
    "glazed receiver" Frame neat::glazed, [Ray Pistol], [Raijin 1.0], 0, (load 1.1, cool 0.05), works Cell, without &[Slot::Mag, Slot::Stock];
    "fourfold receiver" Frame neat::fourfold, [Pistol], [Raijin 1.0], 0, (damage 1.1, spread 1.2, weight 1.1), without &[Slot::Stock, Slot::Muzzle];
    "wound receiver" Frame neat::wound, [Smg Pistol], [Raijin 1.0], 0, ();
    "diamond receiver" Frame neat::diamond, [Pistol Smg Arc], [Raijin 1.0], 0, (damage 1.05, weight 1.1);
    "coil-backed receiver" Frame neat::coilback, [Smg Carbine Arc], [Raijin 1.0], 0, (kick 0.92);
    "wakeful receiver" Frame neat::wakeful, [Carbine Long], [Raijin 1.0], 0, (weight 1.06, reload 1.05, cool 0.04), works Auto, without &[Slot::Stock, Slot::Grip];
    "wakeful arc receiver" Frame neat::wakeful, [Arc], [Raijin 0.6], 0, (weight 1.06, reload 1.05, cool 0.04), without &[Slot::Stock, Slot::Grip];
    "slotted receiver" Frame neat::slotted, [Carbine Smg Arc], [Raijin 1.0], 0, ();
    "jar receiver" Frame neat::jar_rack, [Rail], [Raijin 1.0], 0, (damage 1.06, cool 0.06), without &[Slot::Mag];
    "transformer receiver" Frame neat::transformer, [Rail Arc], [Raijin 1.0], 0, (damage 1.1, weight 1.2, odd 0.02), without &[Slot::Stock];
    "humming receiver" Frame neat::transformer, [Carbine Long], [Raijin 0.8], 0, (damage 1.08, weight 1.18, odd 0.02), works Auto, without &[Slot::Stock];
    "counting receiver" Frame neat::counted, [Carbine Long], [Raijin 1.0], 0, (spread 0.92, cool 0.05), works Auto;
    "bulb receiver" Frame neat::bulb, [Ray], [Raijin 1.0], 0, (damage 1.08, odd 0.02), without &[Slot::Mag, Slot::Stock];
    "finned receiver" Frame neat::vaned, [Ray Pistol], [Raijin 1.0], 0, (pace 0.92), without &[Slot::Mag, Slot::Stock];
    "tube-light receiver" Frame neat::tubes, [Arc Smg Carbine], [Raijin 0.9], 0, (cool 0.08);
    "split receiver" Frame neat::split, [Rail Arc], [Raijin 0.9], 0, (damage 1.05, spread 0.95);
    "loudbox receiver" Frame neat::loudbox, [Emitter], [Raijin 1.0], 0, (), without &[Slot::Mag];
    "projector receiver" Frame neat::projector, [Emitter], [Raijin 1.0], 0, (damage 1.1, weight 1.12), without &[Slot::Mag];
    "cabinet receiver" Frame neat::cabinet, [Emitter], [Raijin 1.0], 0, (load 1.2, weight 1.1), without &[Slot::Mag];
    // ---- Quietline: barrels
    "snub barrel" Barrel neat::snub, [Pistol Smg], [Quietline 1.0], 0, (spread 1.25, weight 0.92, reach 0.88);
    "toothed stub barrel" Barrel neat::stub, [Pistol Smg], [Quietline 1.0], 0, (spread 1.15, weight 0.95, reach 0.92);
    "toothed barrel" Barrel neat::toothed, [Smg Carbine Long], [Quietline 1.0], 0, ();
    "deep-toothed barrel" Barrel neat::deep_toothed, [Smg Carbine Long], [Quietline 1.0], 0, (weight 1.05, kick 0.95);
    "long-toothed barrel" Barrel neat::long_toothed, [Smg Carbine Long], [Quietline 1.0], 0, (spread 0.92, weight 1.06);
    "piston barrel" Barrel neat::pistoned, [Smg Carbine], [Quietline 1.0], 0, (kick 0.9, pace 0.97);
    "bare barrel" Barrel neat::bare, [Pistol Smg Carbine], [Quietline 1.0], 0, (value 0.95);
    "twin bars" Barrel neat::twinned, [Smg Shotgun], [Quietline 1.0], 0, (damage 1.06, spread 1.15, weight 1.1);
    "box barrel" Barrel neat::boxed, [Shotgun Long], [Quietline 1.0], 0, (weight 1.08, kick 0.92);
    "hushed barrel" Barrel neat::hushed, [Pistol Smg Carbine Long], [Quietline 0.6], 1, (noise 0.55, damage 0.96, weight 1.06);
    "telescoped barrel" Barrel neat::telescoped, [Pistol Smg Carbine Shotgun Long], [Quietline 0.7], 0, (weight 0.94, spread 1.06, cool 0.04);
    "stacked barrels" Barrel neat::stacked, [Shotgun], [Quietline 0.9], 0, (load 1.15, weight 1.1);
    "slim ribbed barrel" Barrel neat::slim, [Carbine Shotgun Long], [Quietline 0.8], 0, (spread 0.88, weight 0.92);
    "sleeved barrel" Barrel neat::sleeved, [Smg Carbine Long], [Quietline 0.8], 0, (kick 0.95, spread 0.95);
    // ---- Raijin: barrels
    "trough barrel" Barrel neat::trough, [Pistol Ray Smg], [Raijin 1.0], 0, ();
    "four barrels" Barrel neat::quads, [Pistol], [Raijin 1.0], 0, (spread 1.1);
    "one turn" Barrel neat::turn, [Smg Pistol Arc], [Raijin 1.0], 0, (spread 1.15, reach 0.9, weight 0.9);
    "copper rings" Barrel neat::ringed, [Pistol Smg Carbine Arc], [Raijin 1.0], 0, ();
    "caged rings" Barrel neat::caged, [Pistol Smg Arc Carbine], [Raijin 1.0], 0, (spread 0.96, weight 1.04);
    "stepped coil barrel" Barrel neat::stepped, [Carbine Long Smg], [Raijin 1.0], 0, ();
    "rail barrel" Barrel neat::rails, [Rail Long], [Raijin 1.0], 0, (spread 0.85, reach 1.06);
    "coil barrel" Barrel neat::coil_gun, [Rail Long Carbine], [Raijin 0.9], 0, (damage 1.06, weight 1.08);
    "tube-light barrel" Barrel neat::glass_barrel, [Ray Arc Rail Smg], [Raijin 0.9], 0, (cool 0.08);
    "finned barrel" Barrel neat::finned_barrel, [Ray Pistol Arc], [Raijin 0.9], 0, (pace 0.94);
    "braced barrel" Barrel neat::braced, [Long Rail Carbine], [Raijin 0.9], 0, (spread 0.85, weight 1.1);
    "square trumpet" Barrel neat::horn, [Emitter], [Raijin 1.0], 0, (damage 1.05, spread 1.2);
    "dish" Barrel neat::dish, [Emitter], [Raijin 0.9], 0, (reach 1.15, spread 0.85);
    "heater front" Barrel neat::heater, [Emitter], [Raijin 1.0], 0, (damage 1.08, reach 0.95);
    // ---- Quietline: muzzles
    "cuff" Muzzle neat::cuff, [Pistol Smg Carbine Long], [Quietline 1.0], 0, ();
    "alloy cuff" Muzzle neat::alloy_cuff, [Pistol Smg Carbine Long], [Quietline 1.0], 0, (value 1.04);
    "alloy plug" Muzzle neat::plugged, [Pistol Smg Carbine Long], [Quietline 1.0], 0, (spread 0.96);
    "twin mouth" Muzzle neat::twin, [Smg Shotgun], [Quietline 1.0], 0, (spread 1.15, damage 1.06);
    "square silencer" Muzzle neat::silencer, [Pistol Smg Carbine Long], [Quietline 0.7], 1, (noise 0.4, damage 0.97, weight 1.06, cool 0.06);
    "flat silencer" Muzzle neat::flat_silencer, [Pistol Smg Carbine], [Quietline 0.6], 0, (noise 0.5, damage 0.97, weight 1.04);
    "lipstick lid" Muzzle neat::lidded, [Pistol Smg], [Quietline 0.4], 1, (cool 0.05, value 1.05);
    "duck's bill" Muzzle neat::billed, [Shotgun], [Quietline 0.8], 0, (spread 1.3, damage 1.04);
    "slotted collar" Muzzle neat::slotted_collar, [Shotgun Long Carbine], [Quietline 0.8], 0, (kick 0.82, noise 1.08);
    // ---- Raijin: muzzles
    "prongs" Muzzle neat::prongs, [Smg Pistol Carbine Long Arc Rail Emitter], [Raijin 1.0], 0, (damage 1.04, cool 0.05);
    "lens" Muzzle neat::lens, [Ray Pistol Rail Arc], [Raijin 1.0], 0, (spread 0.9);
    "four points" Muzzle neat::points, [Pistol Smg Carbine Arc Rail Ray Emitter], [Raijin 0.7], 0, (damage 1.03);
    "bladed fork" Muzzle neat::fork, [Arc Rail Long Ray Carbine Emitter], [Raijin 0.7], 0, (reach 1.06);
    "square of light" Muzzle neat::halo, [Ray Arc Emitter Rail Smg Carbine], [Raijin 0.6], 1, (cool 0.10, spread 0.95);
    "slotted end" Muzzle neat::vented_end, [Pistol Smg Carbine Long], [Raijin 0.6], 0, (kick 0.85, noise 1.05);
    // ---- Quietline: stocks
    "tube stock" Stock neat::tube_stock, [Smg Carbine Long], [Quietline 1.0], 0, (kick 0.88, weight 1.05);
    "folding strut stock" Stock neat::strut_stock, [Smg], [Quietline 1.0], 0, (weight 0.95, kick 0.95);
    "hook stock" Stock neat::hook_stock, [Smg Carbine Shotgun Long Arc], [Quietline 0.8, Raijin 0.5], 0, (weight 0.92, value 0.92);
    "side-folded stock" Stock neat::side_stock, [Smg Carbine Shotgun], [Quietline 0.7], 0, (kick 0.95, weight 1.02);
    "case stock" Stock neat::case_stock, [Carbine Shotgun Long], [Quietline 0.7], 1, (kick 0.85, weight 1.08, cool 0.05);
    "padded stock" Stock neat::padded_stock, [Carbine Shotgun Long Rail], [Quietline 0.8, Raijin 0.4], 1, (kick 0.8, spread 0.94, weight 1.06);
    // ---- Raijin: stocks
    "coil stock" Stock neat::coil_stock, [Smg Carbine Long Arc Rail], [Raijin 1.0], 0, (kick 0.82);
    "cell stock" Stock neat::cell_stock, [Carbine Long Arc Rail], [Raijin 0.8], 1, (load 1.2, weight 1.1);
    "cable stock" Stock neat::cable_stock, [Smg Carbine Arc Long Rail], [Raijin 0.9], 0, (weight 0.94, value 0.95);
    // ---- grips
    "panel grip" Grip neat::panel_grip, [Pistol Smg Carbine Shotgun Long Rail Emitter], [Quietline 1.0, Raijin 0.6], 0, ();
    "grip with a toe" Grip neat::toed_grip, [Pistol Smg Carbine Shotgun Long Ray Rail Emitter], [Quietline 0.6, Raijin 0.6], 0, (kick 0.95);
    "wide grip" Grip neat::wide_grip, [Pistol Smg Carbine], [Quietline 1.0], 0, (kick 0.96);
    "short grip" Grip neat::short_grip, [Pistol Ray Smg], [Raijin 1.0, Quietline 0.4], 0, ();
    "swollen grip" Grip neat::swollen_grip, [Pistol Smg Carbine Shotgun Long Ray Arc Rail], [Quietline 0.8, Raijin 0.3], 0, (spread 0.95);
    "finger grip" Grip neat::finger_grip, [Pistol Smg Carbine Shotgun Long], [Quietline 0.7], 0, (kick 0.94);
    "taped grip" Grip neat::taped_grip, [Pistol Smg Carbine Shotgun Long Arc], [Quietline 0.5, Raijin 0.4], 0, (value 0.88, cool -0.05, kick 0.96);
    "pearl grip" Grip neat::pearl_grip, [Pistol Smg Carbine Shotgun Long], [Quietline 0.8], 3, (value 1.5, cool 0.16);
    "tall grip" Grip neat::tall_grip, [Pistol Smg Carbine Arc Long Rail Emitter], [Raijin 1.0], 0, ();
    "straight grip" Grip neat::straight_grip, [Pistol Smg], [Raijin 1.0], 0, ();
    "raked grip of alloy" Grip neat::raked_grip, [Pistol Smg Carbine Arc Emitter], [Raijin 1.0], 0, ();
    // ---- Quietline: magazines
    "black magazine" Mag neat::black_mag, [Smg Carbine Shotgun Long], [Quietline 1.0], 0, ();
    "square magazine" Mag neat::square_mag, [Smg Carbine Shotgun Long], [Quietline 1.0], 0, ();
    "banded magazine" Mag neat::banded_mag, [Smg Pistol], [Quietline 1.0], 0, (reload 1.05);
    "fat magazine" Mag neat::fat_mag, [Smg Carbine], [Quietline 1.0], 0, (load 1.2, weight 1.05, reload 1.05);
    "slim magazine" Mag neat::slim_mag, [Pistol Smg Carbine Long], [Quietline 0.8], 0, (load 0.9, reload 0.9);
    "peephole magazine" Mag neat::window_mag, [Pistol Smg Carbine Shotgun Long], [Quietline 0.7], 1, (reload 0.94);
    "powder compact" Mag neat::compact_mag, [Smg Carbine Shotgun], [Quietline 0.5], 2, (load 1.7, reload 1.2, weight 1.12, cool 0.08);
    // ---- Raijin: magazines and cells
    "long rusty magazine" Mag neat::long_mag, [Smg Carbine Arc Long], [Raijin 1.0], 0, (load 1.15);
    "big magazine" Mag neat::big_mag, [Smg Carbine Arc Long], [Raijin 1.0, Quietline 0.4], 0, (load 1.25, weight 1.06, reload 1.05);
    "alloy magazine" Mag neat::alloy_mag, [Smg Carbine Arc Long], [Raijin 1.0, Quietline 0.4], 0, (load 0.85, reload 0.88);
    "cell" Mag neat::cell, [Arc Rail Smg Carbine Long], [Raijin 1.0], 0, ();
    "pickle jar" Mag neat::great_jar, [Arc Rail Carbine], [Raijin 0.8], 0, (load 1.15, reload 1.1, cool 0.05);
    "wire reel" Mag neat::reel, [Smg Carbine Arc Rail Long], [Raijin 0.6], 1, (load 1.4, reload 1.2, weight 1.08);
    // ---- Quietline: sights
    "wings" Sight neat::winged, [Pistol Smg Carbine Shotgun Long], [Quietline 1.0], 0, ();
    "wings and far post" Sight neat::winged_far, [Pistol Smg Carbine Shotgun Long Arc], [Quietline 1.0, Raijin 0.4], 0, (spread 0.97);
    "wings and ring" Sight neat::wings_and_ring, [Pistol Smg Carbine Shotgun Long], [Quietline 1.0], 0, (spread 0.95);
    "wings and short sights" Sight neat::wings_close, [Pistol Smg Carbine Shotgun Long], [Quietline 1.0], 0, ();
    "loop and post" Sight neat::ring_and_post, [Pistol Smg Carbine Shotgun Long], [Quietline 1.0], 0, (spread 0.96);
    "little window" Sight neat::little_window, [Pistol Smg Carbine Shotgun Long], [Quietline 0.6], 1, (spread 0.85, value 1.1, cool 0.05);
    "little telescope" Sight neat::little_telescope, [Smg Carbine Shotgun Long], [Quietline 0.6], 1, (spread 0.72, value 1.15, cool 0.04);
    // ---- Raijin: sights
    "horns" Sight neat::horned, [Pistol Ray Smg Carbine Long Arc Rail], [Raijin 1.0], 0, ();
    "horns and ring" Sight neat::horns_and_ring, [Pistol Ray Smg Carbine Long Arc Rail], [Raijin 1.0], 0, ();
    "bare horns" Sight neat::horns_only, [Pistol Ray Smg Carbine Long Arc Rail Emitter], [Raijin 1.0], 0, ();
    "counter sight" Sight neat::counter_sight, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.6], 1, (spread 0.9, cool 0.06);
    "square of tube light" Sight neat::neon_sight, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.6], 1, (spread 0.95, cool 0.08);
    // ---- Quietline: under the barrel
    "vented fore-end" Under neat::vented, [Smg Carbine Long Shotgun], [Quietline 1.0], 0, (kick 0.95);
    "panel fore-end" Under neat::panelled, [Smg Carbine Long Shotgun], [Quietline 1.0], 0, ();
    "finned fore-end" Under neat::finned, [Shotgun Long], [Quietline 1.0], 0, (kick 0.93, weight 1.04);
    "dropped handle" Under neat::dropped_handle, [Smg Carbine Shotgun Long], [Quietline 0.7], 0, (kick 0.86, spread 0.97);
    "torch" Under neat::torch, [Pistol Smg Carbine Shotgun], [Quietline 0.5], 1, (value 1.05);
    "spare magazine" Under neat::spare_mag, [Pistol Smg Carbine], [Quietline 0.6], 0, (reload 0.92, weight 1.04);
    "nail file" Under neat::nail_file, [Pistol Smg Carbine Shotgun], [Quietline 0.5], 0, (cool 0.03);
    // ---- Raijin: under the barrel
    "second coil" Under neat::second_coil, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.9], 0, (damage 1.05, weight 1.06);
    "cable loops" Under neat::cable_loops, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.8], 0, ();
    "ringed fore grip" Under neat::fore_grip, [Smg Carbine Long Arc Rail], [Raijin 0.8], 0, (kick 0.86);
    "tube light" Under neat::tube_light, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.7], 1, (cool 0.10, value 1.1);
    "fin bank" Under neat::fin_bank, [Smg Carbine Long Arc Rail], [Raijin 0.7], 0, (pace 0.95);
    // ---- Quietline: what it does not need
    "clasp" Charm neat::clasp, [Pistol Smg Carbine Shotgun Long], [Quietline 0.8], 1, (cool 0.08, value 1.08);
    "price tag" Charm neat::price_tag, [Pistol Smg Carbine Shotgun Long], [Quietline 0.5], 0, (cool 0.03);
    "wrist loop" Charm neat::wrist_loop, [Pistol], [Quietline 0.7], 0, (cool 0.02);
    "lipstick" Charm neat::lipstick, [Pistol Smg Carbine Shotgun Long], [Quietline 0.4], 1, (cool 0.06, value 1.04);
    // ---- Raijin: what it does not need
    "warning triangle" Charm neat::triangle, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 1.0], 0, (cool 0.02);
    "counter plate" Charm neat::counter_plate, [Pistol Smg Carbine Long Arc Rail], [Raijin 0.6], 1, (cool 0.05);
    "stickers" Charm neat::stickers, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.8], 0, (cool 0.04);
    "capacitors" Charm neat::capacitors, [Pistol Smg Carbine Long Arc Rail Emitter], [Raijin 0.8], 0, (damage 1.03);
    "untidied cable" Charm neat::loose_cable, [Pistol Smg Carbine Long Arc Rail], [Raijin 0.6], 0, (cool -0.02, value 0.95);
    "lucky cat" Charm neat::lucky_cat, [Pistol Smg Carbine Long Arc Ray Rail Emitter], [Raijin 0.5], 1, (cool 0.10, value 1.1);
    // ---- what fell with the star
    "humming shell" Frame star::hum_shell, [Ray], [Visitor 1.0], 0, ();
    "banded barrel" Barrel star::banded, [Ray], [Visitor 1.0], 0, ();
    "block and aerial" Muzzle star::block_and_aerial, [Ray], [Visitor 1.0], 0, ();
    "loop tail" Stock star::loop_tail, [Ray Emitter Baton], [Visitor 1.0], 0, ();
    "humming grip" Grip star::hum_grip, [Ray], [Visitor 1.0], 0, ();
    "stepped fin" Sight star::stepped_fin, [Ray], [Visitor 1.0], 0, ();
    "humming cell" Mag star::hum_cell, [Ray], [Visitor 1.0], 0, ();
    "egg shell" Frame star::egg_shell, [Ray], [Visitor 0.8], 0, (cool 0.04);
    "hollow ring" Frame star::hollow_ring, [Ray], [Visitor 0.7], 1, (cool 0.08, weight 0.9);
    "leaf shell" Frame star::leaf_shell, [Ray], [Visitor 0.8], 0, (weight 0.85);
    "open clam" Frame star::open_clam, [Ray], [Visitor 0.7], 0, ();
    "thorn" Barrel star::thorn, [Ray Rail Long Arc], [Visitor 0.8], 0, (reach 1.1);
    "two reeds" Barrel star::two_reeds, [Ray Rail Arc], [Visitor 0.7], 0, (pace 0.95, spread 1.1);
    "beads on a wire" Barrel star::beads, [Ray Rail Long Arc], [Visitor 0.7], 0, (odd 0.02);
    "glass throat" Barrel star::glass_throat, [Ray Long Arc], [Visitor 0.7], 1, (damage 1.08, cool 0.08);
    "wire ring" Muzzle star::wire_ring, [Ray Rail Long Arc], [Visitor 0.7], 1, (spread 0.9);
    "petals" Muzzle star::petals, [Ray Rail Long Arc], [Visitor 0.6], 1, (spread 1.15, damage 1.05, cool 0.06);
    "bright bead" Muzzle star::bright_bead, [Ray Rail Arc], [Visitor 0.7], 0, ();
    "fish tail" Stock star::fish_tail, [Ray Emitter Spear], [Visitor 0.8], 0, (cool 0.04);
    "counterweight" Stock star::counterweight, [Ray Emitter Curved Spear Baton], [Visitor 0.7], 0, (kick 0.85, weight 1.1);
    "whiskers" Stock star::whiskers, [Ray Emitter Curved Spear], [Visitor 0.6], 0, (odd 0.02);
    "stem grip" Grip star::stem_grip, [Ray Rail Arc Emitter Long], [Visitor 0.8], 0, ();
    "pod grip" Grip star::pod_grip, [Ray Rail Arc Emitter Long], [Visitor 0.7], 0, (kick 0.94);
    "little jar" Mag star::little_jar, [Ray], [Visitor 0.8], 0, ();
    "gill pod" Mag star::gill_pod, [Ray], [Visitor 0.7], 0, (load 1.1);
    "light comb" Mag star::light_comb, [Ray], [Visitor 0.7], 0, (reload 0.92);
    "loop sight" Sight star::loop_sight, [Ray Arc Rail Emitter], [Visitor 0.8], 0, (spread 0.9);
    "eye on a stem" Sight star::stem_eye, [Ray Rail Long Arc Emitter], [Visitor 0.7], 1, (spread 0.8, cool 0.06);
    "two feelers" Sight star::two_feelers, [Ray Arc Emitter Rail], [Visitor 0.6], 0, ();
    "moon body" Frame star::moon_body, [Rail Arc], [Visitor 1.0], 0, ();
    "gallery" Barrel star::gallery, [Rail], [Visitor 1.0], 0, ();
    "square mouth" Muzzle star::moon_mouth, [Rail Long Arc], [Visitor 1.0], 0, ();
    "stalks" Stock star::stalks, [Rail Long], [Visitor 1.0], 0, ();
    "skin grip" Grip star::moon_grip, [Rail Long Arc Emitter], [Visitor 1.0], 0, ();
    "three jars" Mag star::three_jars, [Rail], [Visitor 1.0], 0, ();
    "horned rail" Sight star::horned_rail, [Rail Long Arc Emitter], [Visitor 1.0], 0, ();
    "long rail" Under star::long_rail, [Rail], [Visitor 1.0], 0, ();
    "backbone" Frame star::backbone, [Rail Long Arc], [Visitor 0.7], 0, (weight 0.92), works Jars;
    "hollow body" Frame star::hollow_body, [Rail Long Arc], [Visitor 0.7], 1, (cool 0.08, weight 0.9), works Jars;
    "plated body" Frame star::plated_body, [Rail Long Arc], [Visitor 0.7], 0, (kick 0.92, weight 1.08), works Jars;
    "ringed needle" Barrel star::ringed_needle, [Rail Long], [Visitor 0.8], 0, (spread 0.9);
    "two rails" Barrel star::two_rails, [Rail Arc], [Visitor 0.8], 0, (damage 1.05);
    "reed" Barrel star::reed, [Rail Long], [Visitor 0.7], 0, ();
    "forked stem" Barrel star::forked_stem, [Arc], [Visitor 1.0], 0, (cool 0.05);
    "rib stock" Stock star::rib_stock, [Rail Long Arc], [Visitor 0.7], 0, (weight 0.9);
    "paddle stock" Stock star::paddle_stock, [Rail Long Arc], [Visitor 0.7], 0, (weight 0.92);
    "egg stock" Stock star::egg_stock, [Rail Long Arc], [Visitor 0.7], 0, (kick 0.9);
    "hanging drops" Mag star::hanging_drops, [Rail Long Arc Emitter], [Visitor 0.8], 0, ();
    "great jar" Mag star::great_jar, [Rail Arc Emitter], [Visitor 0.7], 1, (load 1.2, reload 1.1);
    "egg rack" Mag star::egg_rack, [Rail Long Arc Emitter], [Visitor 0.7], 0, (reload 0.94);
    "hanging stalks" Under star::hanging_stalks, [Rail Long Arc Emitter], [Visitor 0.8], 0, (kick 0.92);
    "glass tongue" Under star::glass_tongue, [Rail Long Arc Emitter], [Visitor 0.6], 1, (cool 0.05);
    "belly pod" Under star::belly_pod, [Rail Long Arc Emitter], [Visitor 0.7], 0, ();
    "wine body" Frame star::wine_body, [Long], [Visitor 1.0], 0, (), works Cell, without &[Slot::Grip];
    "slotted shroud" Barrel star::slotted_shroud, [Long], [Visitor 1.0], 0, ();
    "small mouth" Muzzle star::small_mouth, [Ray Rail Long Arc], [Visitor 1.0], 0, ();
    "shell stock" Stock star::shell_stock, [Rail Long Arc], [Visitor 1.0], 0, ();
    "black box" Mag star::black_box, [Long Arc], [Visitor 1.0], 0, ();
    "tube rail" Sight star::tube_rail, [Long Rail], [Visitor 1.0], 0, ();
    "shell and glass" Under star::shell_and_glass, [Long], [Visitor 1.0], 0, ();
    "choir" Frame star::choir, [Emitter], [Visitor 1.0], 0, ();
    "whorl" Frame star::whorl, [Emitter], [Visitor 0.8], 0, (odd 0.02);
    "crystal nest" Frame star::crystal_nest, [Emitter], [Visitor 0.8], 1, (cool 0.08, weight 0.88);
    "trumpet" Barrel star::trumpet, [Emitter Arc], [Visitor 0.8], 0, (spread 1.2, noise 1.1);
    "window wall" Barrel star::window_wall, [Emitter], [Visitor 0.8], 0, (reach 1.08);
    "three horns" Barrel star::three_horns, [Emitter], [Visitor 0.8], 0, (damage 1.06);
    "halo" Muzzle star::halo, [Emitter], [Visitor 0.8], 1, (spread 0.88, cool 0.05);
    "stalk hilt" Frame star::stalk_hilt, [Curved Baton], [Visitor 1.0], 0, ();
    "shell hilt" Frame star::shell_hilt, [Curved Baton], [Visitor 0.8], 0, (odd 0.02);
    "split hilt" Frame star::split_hilt, [Curved Baton], [Visitor 0.8], 1, (cool 0.04, weight 0.9);
    "glass crescent" Barrel star::glass_crescent, [Curved], [Visitor 1.0], 0, ();
    "ladder blade" Barrel star::ladder_blade, [Curved], [Visitor 0.8], 0, (weight 0.85, pace 0.95);
    "feather blade" Barrel star::feather_blade, [Curved], [Visitor 0.7], 1, (cool 0.08);
    "light edge" Barrel star::light_edge, [Curved], [Visitor 0.7], 1, (damage 1.1, cool 0.06);
    "jointed haft" Frame star::reed_haft, [Spear], [Visitor 1.0], 0, ();
    "lit haft" Frame star::lit_haft, [Spear], [Visitor 0.8], 0, (cool 0.04);
    "twined haft" Frame star::twined_haft, [Spear], [Visitor 0.7], 0, (weight 1.08);
    "glass leaf" Barrel star::glass_leaf, [Spear], [Visitor 1.0], 0, ();
    "trident of light" Barrel star::light_trident, [Spear], [Visitor 0.7], 1, (damage 1.1, cool 0.08);
    "ring and needle" Barrel star::ring_and_needle, [Spear], [Visitor 0.7], 0, (reach 1.05);
    "glass moon" Barrel star::glass_moon, [Spear], [Visitor 0.7], 0, (damage 1.06, pace 1.05);
    "claw rod" Barrel star::claw_rod, [Baton], [Visitor 1.0], 0, ();
    "caged wand" Barrel star::caged_wand, [Baton], [Visitor 0.8], 0, (cool 0.05);
    "singing fork" Barrel star::tuning_fork, [Baton], [Visitor 0.8], 0, (noise 1.4);
    "ring guard" Sight star::ring_guard, [Curved Baton Spear], [Visitor 0.9], 0, ();
    "leaf guard" Sight star::leaf_guard, [Curved Baton Spear], [Visitor 0.8], 0, ();
    "square guard" Sight star::square_guard, [Curved Baton Spear], [Visitor 0.8], 0, ();
    "evidence tag" Charm star::evidence_tag, [Ray Rail Long Arc Emitter Curved Baton Spear], [Visitor 0.6], 0, (value 1.05, odd -0.02);
    "barnacles" Charm star::barnacles, [Ray Rail Long Arc Emitter], [Visitor 0.7], 0, (value 0.96);
    "small moon" Charm star::small_moon, [Ray Rail Long Arc Emitter Curved Baton Spear], [Visitor 0.7], 1, (cool 0.05);
    "feeler" Charm star::feeler, [Ray Rail Long Arc Emitter], [Visitor 0.5], 0, ();
    // ---- the Husbandry
    "count frame" Frame star::count_frame, [Emitter], [Husbandry 1.0], 0, ();
    "slotted box" Barrel star::slotted_box, [Emitter], [Husbandry 1.0], 0, ();
    "nine studs" Muzzle star::nine_studs, [Emitter], [Husbandry 1.0], 0, ();
    "herder grip" Grip star::herder_grip, [Emitter Arc Rotary], [Husbandry 1.0], 0, ();
    "satchel" Mag star::satchel, [Emitter Rotary], [Husbandry 1.0], 0, ();
    "screen on a stalk" Sight star::screen, [Emitter Rotary], [Husbandry 1.0], 0, ();
    "banded tray" Under star::tray, [Emitter], [Husbandry 1.0], 0, ();
    "yoke frame" Frame star::yoke_frame, [Emitter Rotary], [Husbandry 0.8], 0, ();
    "bone cradle" Frame star::bone_cradle, [Emitter Rotary], [Husbandry 0.6], 2, (cool -0.04, weight 0.9);
    "feed crate" Frame star::feed_crate, [Emitter Rotary], [Husbandry 0.8], 0, (load 1.1);
    "horn box" Barrel star::horn_box, [Emitter], [Husbandry 0.8], 0, (spread 1.2);
    "bellows" Barrel star::bellows, [Emitter], [Husbandry 0.8], 0, (noise 1.2);
    "caged lung" Barrel star::caged_lung, [Emitter], [Husbandry 0.6], 1, (damage 1.06);
    "red grille" Muzzle star::red_grille, [Emitter], [Husbandry 0.8], 0, ();
    "lidded eye" Muzzle star::lidded_eye, [Emitter], [Husbandry 0.7], 1, (reach 1.1);
    "toothed collar" Muzzle star::toothed_collar, [Emitter], [Husbandry 0.6], 1, (damage 1.05);
    "red cells" Mag star::red_cells, [Emitter Arc], [Husbandry 0.9], 0, ();
    "udder" Mag star::udder, [Emitter Rotary], [Husbandry 0.6], 1, (load 1.2, cool -0.05);
    "side tank" Mag star::side_tank, [Emitter Rotary], [Husbandry 0.8], 0, (load 1.15, weight 1.06);
    "red lamp" Sight star::red_lamp, [Emitter Arc Rotary], [Husbandry 0.8], 0, ();
    "counter" Sight star::counter, [Emitter Arc Rotary], [Husbandry 0.8], 0, (odd -0.02);
    "bone feet" Under star::bone_feet, [Emitter Rotary], [Husbandry 0.7], 0, (kick 0.85);
    "hoses" Under star::hoses, [Emitter Rotary], [Husbandry 0.8], 0, ();
    "hip plate" Stock star::hip_plate, [Emitter Rotary], [Husbandry 0.8], 0, (kick 0.85, weight 1.04);
    "knuckle grip" Grip star::bone_handle, [Emitter Arc Rotary], [Husbandry 0.7], 0, ();
    "sewn grip" Grip star::sewn_grip, [Emitter Arc Rotary], [Husbandry 0.9], 0, ();
    "goad body" Frame star::goad_body, [Arc], [Husbandry 1.0], 0, ();
    "injector body" Frame star::injector_body, [Arc], [Husbandry 0.8], 0, (reload 1.06, odd -0.01);
    "skull body" Frame star::skull_body, [Arc], [Husbandry 0.6], 1, (cool -0.04, weight 0.92);
    "cattle tines" Barrel star::cattle_tines, [Arc], [Husbandry 1.0], 0, ();
    "ox needle" Barrel star::ox_needle, [Arc], [Husbandry 0.8], 0, (reach 1.1);
    "neck tongs" Barrel star::neck_tongs, [Arc], [Husbandry 0.7], 0, (damage 1.08, reach 0.94);
    "strapped stock" Stock star::strapped_stock, [Arc], [Husbandry 1.0], 0, ();
    "thigh stock" Stock star::thigh_stock, [Arc], [Husbandry 0.7], 0, (weight 0.9);
    "pipe stock" Stock star::pipe_stock, [Arc], [Husbandry 0.8], 0, (weight 0.92);
    "battery box" Mag star::battery_box, [Emitter Arc], [Husbandry 0.8], 0, (load 1.08);
    "hand strap" Under star::hand_strap, [Arc], [Husbandry 0.9], 0, ();
    "bone foregrip" Under star::bone_foregrip, [Arc], [Husbandry 0.7], 0, (kick 0.92);
    "six pipes" Barrel star::six_pipes, [Rotary], [Husbandry 1.0], 0, ();
    "mincer" Barrel star::mincer, [Rotary], [Husbandry 0.8], 0, (damage 1.08, spread 1.15);
    "milking cluster" Barrel star::milking_cluster, [Rotary], [Husbandry 0.7], 0, (noise 0.8);
    "feed bin" Mag star::feed_bin, [Rotary], [Husbandry 1.0], 0, (load 1.1);
    "ear tag" Charm star::ear_tag, [Emitter Arc Rotary Prod Baton Knife Whip Bill], [Husbandry 1.0], 0, ();
    "meat hook" Charm star::meat_hook, [Emitter Arc Rotary Baton Knife Whip Prod Bill], [Husbandry 0.6], 0, (cool -0.02);
    "head tally" Charm star::head_tally, [Emitter Arc Rotary], [Husbandry 0.7], 0, ();
    "clipped syringe" Charm star::clipped_syringe, [Emitter Arc Rotary], [Husbandry 0.6], 0, ();
    "rubber handle" Frame star::rubber_handle, [Baton Knife Whip], [Husbandry 1.0], 0, ();
    "knuckle handle" Frame star::knuckle_handle, [Baton Knife Whip], [Husbandry 0.8], 0, (weight 0.92);
    "sewn handle" Frame star::sewn_handle, [Baton Knife Whip], [Husbandry 0.8], 0, ();
    "hurdle pole" Frame star::hurdle_pole, [Prod Bill], [Husbandry 1.0], 0, ();
    "bone pole" Frame star::bone_pole, [Prod Bill], [Husbandry 0.6], 0, (weight 0.88, cool -0.03);
    "cable pole" Frame star::cable_pole, [Prod Bill], [Husbandry 0.8], 0, ();
    "tine head" Barrel star::tine_head, [Prod], [Husbandry 1.0], 0, ();
    "catching collar" Barrel star::catching_collar, [Prod], [Husbandry 0.8], 0, (damage 0.92, pace 1.05);
    "branding iron" Barrel star::branding_iron, [Prod], [Husbandry 0.7], 0, (damage 1.1);
    "jaw head" Barrel star::jaw_head, [Prod], [Husbandry 0.6], 1, (damage 1.08, cool -0.03);
    "ring rod" Barrel star::ring_rod, [Baton], [Husbandry 1.0], 0, ();
    "stud paddle" Barrel star::stud_paddle, [Baton], [Husbandry 0.8], 0, (pace 1.05, damage 1.06);
    "short tines" Barrel star::short_tines, [Baton], [Husbandry 0.8], 0, ();
    "flaying knife" Barrel star::flaying_knife, [Knife], [Husbandry 1.0], 0, ();
    "gut hook" Barrel star::gut_hook, [Knife], [Husbandry 0.8], 0, (damage 1.06);
    "bone saw" Barrel star::bone_saw, [Knife], [Husbandry 0.8], 0, (damage 1.1, pace 1.08);
    "ear notcher" Barrel star::ear_notcher, [Knife], [Husbandry 0.6], 0, (damage 0.92, pace 0.92);
    "hide lash" Barrel star::hide_lash, [Whip], [Husbandry 1.0], 0, ();
    "cable lash" Barrel star::cable_lash, [Whip], [Husbandry 0.8], 0, (damage 1.08);
    "bone lash" Barrel star::bone_lash, [Whip], [Husbandry 0.6], 1, (damage 1.1, pace 1.05);
    "crook blade" Barrel star::crook_blade, [Bill], [Husbandry 1.0], 0, ();
    "stable knife" Barrel star::hay_knife, [Bill], [Husbandry 0.8], 0, (damage 1.06, pace 1.04);
    "hoof hook" Barrel star::hoof_hook, [Bill], [Husbandry 0.8], 0, ();
    "pole cleaver" Barrel star::pole_cleaver, [Bill], [Husbandry 0.8], 0, (damage 1.1, pace 1.08);
    "leather disc" Sight star::leather_disc, [Baton Knife Prod Bill Whip], [Husbandry 0.8], 0, ();
    "bolted collar" Sight star::bolted_collar, [Baton Knife Prod Bill Whip], [Husbandry 0.9], 0, ();
    "lamp collar" Sight star::lamp_collar, [Baton Prod Whip Bill], [Husbandry 0.8], 0, ();
    "battery butt" Stock star::battery_butt, [Baton Prod Whip], [Husbandry 1.0], 0, ();
    "hang ring" Stock star::hang_ring, [Baton Knife Prod Bill Whip], [Husbandry 0.8], 0, ();
    "bone knob" Stock star::bone_knob, [Knife Prod Bill Whip], [Husbandry 0.7], 0, ();
    "loose cable" Under star::loose_cable, [Prod], [Husbandry 0.9], 0, ();
    // ---- the ones before
    "column hilt" Frame star::column_hilt, [Great Sword Knife Mace], [Elder 1.0], 0, ();
    "wound hilt" Frame star::wound_hilt, [Great Sword Knife Mace], [Elder 0.8], 0, ();
    "seam hilt" Frame star::seam_hilt, [Great Sword Knife Mace], [Elder 0.7], 1, (cool 0.05);
    "slab blade" Barrel star::slab_blade, [Great Sword Knife], [Elder 1.0], 0, (weight 1.05);
    "broken blade" Barrel star::broken_blade, [Great Sword Knife], [Elder 0.7], 1, (cool 0.10, weight 0.9);
    "flint blade" Barrel star::flint_blade, [Great Sword Knife], [Elder 0.8], 0, (damage 1.05);
    "gap blade" Barrel star::gap_blade, [Great Sword Knife], [Elder 0.7], 0, (weight 0.88, pace 0.95);
    "stepped blade" Barrel star::stepped_blade, [Great Sword Knife], [Elder 0.7], 0, (damage 1.06, pace 1.05);
    "lintel guard" Sight star::lintel_guard, [Great Sword Knife Mace], [Elder 1.0], 0, ();
    "pylon guard" Sight star::pylon_guard, [Great Sword Knife], [Elder 0.8], 0, ();
    "gold square" Sight star::gold_square, [Great Sword Knife Mace Spear], [Elder 0.7], 1, (cool 0.04);
    "corner stone" Stock star::corner_stone, [Great Sword Knife Mace Spear], [Elder 1.0], 0, ();
    "stone ring" Stock star::stone_ring, [Great Sword Knife Mace Spear], [Elder 0.8], 0, ();
    "held drop" Stock star::held_drop, [Great Sword Knife Mace Spear], [Elder 0.7], 1, (cool 0.05);
    "gold spine" Under star::gold_spine, [Great Sword Knife], [Elder 0.8], 1, (value 1.1, cool 0.04);
    "small tablets" Under star::small_tablets, [Great Sword Knife], [Elder 0.7], 0, ();
    "cube head" Barrel star::cube_head, [Mace], [Elder 1.0], 0, ();
    "hollow head" Barrel star::ring_head, [Mace], [Elder 0.8], 0, (cool 0.06);
    "ziggurat head" Barrel star::ziggurat_head, [Mace], [Elder 0.8], 0, (damage 1.06, weight 1.08);
    "plate head" Barrel star::plate_head, [Mace], [Elder 0.7], 1, (damage 1.08, cool 0.06);
    "stone haft" Frame star::stone_haft, [Spear], [Elder 1.0], 0, ();
    "needle haft" Frame star::needle_haft, [Spear], [Elder 0.7], 1, (cool 0.05, weight 0.92);
    "seam haft" Frame star::seam_haft, [Spear], [Elder 0.7], 0, (cool 0.03);
    "obelisk head" Barrel star::obelisk_head, [Spear], [Elder 1.0], 0, ();
    "flint head" Barrel star::flint_head, [Spear], [Elder 0.8], 0, (damage 1.04);
    "parted point" Barrel star::parted_point, [Spear], [Elder 0.7], 1, (reach 1.05, cool 0.08);
    "slab moon" Barrel star::slab_moon, [Spear], [Elder 0.7], 0, (damage 1.08, pace 1.06);
    "altar" Frame star::altar_frame, [Emitter], [Elder 1.0], 0, ();
    "gate" Frame star::gate_frame, [Emitter], [Elder 0.8], 1, (cool 0.06);
    "casket" Frame star::casket_frame, [Emitter], [Elder 0.8], 0, (weight 1.08);
    "doorways" Barrel star::doorways, [Emitter], [Elder 1.0], 0, ();
    "three needles" Barrel star::three_needles, [Emitter], [Elder 0.8], 0, (reach 1.1);
    "slotted stone" Barrel star::slotted_stone, [Emitter], [Elder 0.8], 0, (damage 1.05);
    "hung square" Muzzle star::hung_square, [Emitter], [Elder 1.0], 1, (spread 0.88);
    "violet cell" Mag star::violet_cell, [Emitter], [Elder 1.0], 0, ();
    "black tablet" Mag star::black_tablet, [Emitter], [Elder 0.8], 0, (load 1.15, reload 1.06);
    "three stones" Mag star::three_stones, [Emitter], [Elder 0.8], 0, (reload 0.94);
    "stone grip" Grip star::stone_grip, [Emitter], [Elder 1.0], 0, ();
    "six grooves" Grip star::six_grooves, [Emitter], [Elder 0.8], 0, (odd 0.02);
    "needle sight" Sight star::needle_sight, [Emitter], [Elder 1.0], 0, ();
    "holed plate" Sight star::holed_plate, [Emitter], [Elder 0.8], 0, (odd 0.02);
    "gold thread" Charm star::gold_thread, [Great Sword Knife Mace Spear Emitter], [Elder 1.0], 0, (cool 0.02);
    "museum label" Charm star::museum_label, [Great Sword Knife Mace Spear Emitter], [Elder 0.8], 0, (value 1.05);
    // ---- what was still wanting: under them, before their mouths, on the ends of their hilts
    "throat sac" Under star::throat_sac, [Ray Arc], [Visitor 1.0], 0, ();
    "mantis thorn" Under star::mantis_thorn, [Ray Rail Long Arc], [Visitor 0.8], 0, (cool 0.03);
    "second eye" Under star::second_eye, [Ray Rail Long Arc], [Visitor 0.7], 1, (spread 0.92);
    "small ring" Under star::small_ring, [Ray], [Visitor 0.8], 0, ();
    "third leg" Under star::third_leg, [Rail Long Arc Emitter], [Visitor 0.8], 0, (kick 0.9);
    "gill fringe" Under star::gill_fringe, [Rail Long Arc Emitter], [Visitor 0.8], 0, ();
    "eardrum" Muzzle star::eardrum, [Emitter Arc], [Visitor 1.0], 0, ();
    "lashes" Muzzle star::lashes, [Emitter Ray], [Visitor 0.8], 0, (odd 0.02);
    "glass lid" Muzzle star::glass_lid, [Emitter], [Visitor 0.8], 0, (cool 0.03);
    "played string" Under star::played_string, [Curved], [Visitor 0.8], 1, (cool 0.08);
    "light loops" Under star::light_loops, [Curved Spear Baton], [Visitor 0.8], 1, (cool 0.06);
    "loose hair" Under star::loose_hair, [Spear], [Visitor 0.8], 0, ();
    "back barbs" Under star::back_barbs, [Curved Baton], [Visitor 0.9], 0, (damage 1.03);
    "root scales" Under star::root_scales, [Baton Spear], [Visitor 0.9], 0, ();
    "shaft gall" Under star::shaft_gall, [Spear], [Visitor 0.7], 0, ();
    "seed pommel" Stock star::seed_pommel, [Curved Baton Spear], [Visitor 1.0], 0, ();
    "fern pommel" Stock star::fern_pommel, [Curved Baton Spear Ray], [Visitor 0.8], 0, ();
    "shell string" Charm star::shell_string, [Ray Rail Long Arc Emitter Curved Baton Spear], [Visitor 0.8], 0, ();
    "leg of a chair" Stock star::chair_leg, [Rail Long Arc], [Visitor 0.35], 0, (value 0.8, cool -0.10);
    "door handle" Grip star::door_handle, [Ray Rail Long Arc Emitter], [Visitor 0.3], 0, (value 0.85, cool -0.06, odd -0.04);
    "tin notch" Sight star::tin_notch, [Ray Rail Long Arc Emitter], [Visitor 0.3], 0, (spread 0.95, cool -0.05, odd -0.03);
    "shoulder strap" Stock star::shoulder_strap, [Emitter Rotary], [Husbandry 1.0], 0, (weight 0.95);
    "hip bone" Stock star::hip_bone, [Emitter Rotary], [Husbandry 0.7], 1, ();
    "air bottle" Stock star::air_bottle, [Emitter Rotary], [Husbandry 0.7], 0, (pace 0.96);
    "calf bottle" Mag star::calf_bottle, [Arc Emitter Rotary], [Husbandry 0.7], 0, ();
    "horn ring" Sight star::horn_ring, [Arc Emitter Rotary], [Husbandry 0.8], 0, (spread 0.92);
    "cloven feet" Under star::cloven_feet, [Arc], [Husbandry 0.7], 0, ();
    "wire muzzle" Muzzle star::wire_muzzle, [Rotary], [Husbandry 1.0], 0, ();
    "toothed wheel" Muzzle star::toothed_wheel, [Rotary], [Husbandry 0.8], 0, (damage 1.03);
    "bronze chute" Muzzle star::bronze_chute, [Rotary], [Husbandry 0.8], 0, (spread 1.1);
    "porcelain beads" Muzzle star::porcelain_beads, [Arc Prod], [Husbandry 1.0], 0, ();
    "copper caps" Muzzle star::copper_caps, [Arc Prod], [Husbandry 0.8], 0, (reach 1.04);
    "fencing wire" Muzzle star::fencing_wire, [Arc Prod], [Husbandry 0.6], 0, (damage 1.03, cool -0.03);
    "drover's ring" Sight star::drovers_ring, [Knife Baton Whip], [Husbandry 0.7], 0, ();
    "wrist strap" Under star::wrist_strap, [Baton Knife], [Husbandry 1.0], 0, ();
    "coil tie" Under star::coil_tie, [Whip], [Husbandry 1.0], 0, ();
    "salt tin" Under star::salt_tin, [Whip Knife Baton], [Husbandry 0.6], 0, (value 1.03);
    "belt clip" Under star::belt_clip, [Baton Knife Whip], [Husbandry 0.7], 0, ();
    "strapped cell" Under star::strapped_cell, [Baton Prod], [Husbandry 0.8], 0, ();
    "strapped steel" Under star::strapped_steel, [Knife Bill], [Husbandry 0.8], 0, ();
    "cross handle" Under star::cross_handle, [Prod Bill], [Husbandry 0.7], 0, (pace 1.03);
    "twine bundle" Under star::twine_bundle, [Prod Bill], [Husbandry 0.7], 0, ();
    "back stone" Stock star::back_stone, [Emitter], [Elder 1.0], 0, (weight 1.08);
    "gold hoop" Stock star::gold_hoop, [Emitter], [Elder 0.7], 1, (cool 0.05);
    "struck end" Stock star::struck_end, [Emitter], [Elder 0.8], 0, (value 0.92);
    "stirrup grip" Grip star::stirrup_grip, [Emitter], [Elder 0.8], 0, ();
    "two horns" Sight star::two_horns, [Emitter], [Elder 0.8], 0, ();
    "stone lip" Muzzle star::stone_lip, [Emitter], [Elder 1.0], 0, ();
    "four fingers" Muzzle star::four_fingers, [Emitter], [Elder 0.8], 0, (cool 0.04);
    "stone feet" Under star::stone_feet, [Emitter], [Elder 1.0], 0, (kick 0.9);
    "plumb line" Under star::plumb_line, [Emitter], [Elder 0.7], 0, ();
    "face-down tablet" Under star::face_down_tablet, [Emitter], [Elder 0.8], 0, (odd 0.02);
    "stone collar" Sight star::stone_collar, [Mace Spear], [Elder 1.0], 0, ();
    "gold rays" Sight star::gold_rays, [Mace Spear Great Sword Knife], [Elder 0.7], 1, (cool 0.06);
    "loose rings" Under star::loose_rings, [Mace Spear], [Elder 0.9], 0, (cool 0.03);
    "shaft letters" Under star::shaft_letters, [Mace Spear], [Elder 0.9], 0, ();
    "no bird" Under star::no_bird, [Mace Spear], [Elder 0.7], 0, ();
    "gold teeth" Under star::gold_teeth, [Great Sword Knife], [Elder 0.8], 1, (damage 1.03);
    "hoof butt" Stock star::hoof_butt, [Baton Knife Prod Bill Whip], [Husbandry 0.7], 0, ();
    "nut butt" Stock star::nut_butt, [Baton Knife Prod Bill Whip], [Husbandry 0.8], 0, (weight 1.03);
    "chain loops" Under star::chain_loops, [Emitter Rotary Arc], [Husbandry 0.7], 0, ();
    "neck bell" Charm star::neck_bell, [Emitter Arc Rotary Prod Baton Knife Whip Bill], [Husbandry 0.7], 0, (noise 1.05);
    "stone key" Charm star::stone_key, [Great Sword Knife Mace Spear Emitter], [Elder 0.7], 0, (odd 0.02);
    "pipe hilt" Frame star::pipe_hilt, [Great Sword Knife Mace], [Elder 0.35], 0, (value 0.75, cool -0.10, weight 0.94);
    "broom haft" Frame star::broom_haft, [Spear], [Elder 0.35], 0, (value 0.75, cool -0.12, weight 0.85);
    // ---- hilts: what runs through the hand
    "full tang" Frame edge::full_tang, [Knife Cleaver Sword], [Hob 1.0, Union 1.0, Wrackham 0.6, Gutter 0.8, Tarnish 1.0, Cinderlock 0.8, Nobody 0.4], 0, ();
    "ferruled tang" Frame edge::ferruled_tang, [Knife Cleaver Sword], [Verrier 1.0, Eisenbart 1.0, Wrackham 1.0, Sethar 1.0, Hob 0.5, Tarnish 0.4], 0, ();
    "skeleton tang" Frame edge::skeleton_tang, [Knife], [Union 0.4, Quietline 0.5, Raijin 0.5], 1, (weight 0.8), without &[Slot::Grip, Slot::Stock, Slot::Mag];
    "ring tang" Frame edge::ring_tang, [Knife], [Shirakawa 0.5, Quietline 0.2], 0, (weight 0.85), without &[Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under];
    "knuckle hilt" Frame edge::knuckle_hilt, [Knife], [Cinderlock 1.0, Eisenbart 0.6, Union 0.3], 1, (weight 1.3, damage 1.08, cool 0.06), without &[Slot::Grip, Slot::Stock, Slot::Under];
    "strap hilt" Frame edge::strap_hilt, [Cleaver Knife], [Gutter 0.6, Nobody 0.4], 0, (value 0.8), without &[Slot::Stock];
    "laced hilt" Frame edge::laced_hilt, [Knife Curved Great], [Shirakawa 1.0], 0, ();
    "ringed hilt" Frame edge::ringed_hilt, [Curved Great], [Shirakawa 0.6], 0, (weight 1.04), without &[Slot::Grip];
    "plain wood hilt" Frame edge::plain_wood_hilt, [Knife Curved], [Shirakawa 0.4], 0, (cool 0.04), without &[Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under];
    "great hilt" Frame edge::great_hilt, [Great], [Eisenbart 1.0], 0, ();
    "chain hilt" Frame edge::chain_hilt, [Sword Great], [Eisenbart 0.6], 0, (weight 1.06, cool 0.03), without &[Slot::Grip];
    "pearl hilt" Frame edge::pearl_hilt, [Knife Sword], [Verrier 0.6], 1, (value 1.4, cool 0.05), without &[Slot::Grip];
    "lobed hilt" Frame edge::lobed_hilt, [Knife Sword], [Sethar 0.8], 0, (), without &[Slot::Stock];
    "cane hilt" Frame edge::cane_hilt, [Sword], [Verrier 0.7], 0, (cool 0.08, noise 0.6), without &[Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under];
    "folding handle" Frame edge::folding_handle, [Knife], [Quietline 1.0, Union 0.2], 0, (weight 0.8), without &[Slot::Grip, Slot::Sight, Slot::Under, Slot::Muzzle];
    "fan handle" Frame edge::fan_handle, [Knife], [Quietline 0.7, Tarnish 0.3], 1, (weight 0.8, cool 0.06), without &[Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under, Slot::Muzzle];
    "surgeon's handle" Frame edge::surgeons_handle, [Scalpel], [Union 1.0, Verrier 0.5, Tarnish 0.5], 0, (), without &[Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under, Slot::Muzzle, Slot::Mag];
    "broken bottle" Frame edge::broken_bottle, [Knife], [Nobody 0.7], 0, (value 0.4, cool -0.06), without &[Slot::Barrel, Slot::Grip, Slot::Sight, Slot::Stock, Slot::Under, Slot::Muzzle];
    "live hilt" Frame edge::live_hilt, [Knife Curved], [Raijin 1.0], 0, (), without &[Slot::Stock];
    "trigger hilt" Frame edge::trigger_hilt, [Knife Curved], [Raijin 0.8], 0, (odd 0.02), without &[Slot::Stock, Slot::Sight];
    "hilt cell" Mag edge::hilt_cell, [Knife Curved], [Raijin 1.0], 0, (cool 0.04, odd 0.02);
    // ---- what the hand closes on
    "wooden scales" Grip edge::wooden_scales, [Knife Cleaver], [Hob 1.0, Union 0.8, Wrackham 0.8, Tarnish 0.8, Cinderlock 0.6, Gutter 0.4, Nobody 0.6], 0, ();
    "bound leather" Grip edge::bound_leather, [Knife Cleaver Sword Great Hatchet Mace Cudgel Sledge Spear Bill Whip Stick], [Hob 1.0, Eisenbart 1.0, Cinderlock 1.0, Verrier 0.3, Wrackham 0.4, Sethar 0.8], 0, ();
    "crossed lacing" Grip edge::crossed_lacing, [Knife Curved Great], [Shirakawa 1.0, Raijin 0.6], 0, ();
    "bare ray" Grip edge::bare_ray, [Knife Curved Great], [Shirakawa 0.6], 1, (value 1.2);
    "wire binding" Grip edge::wire_binding, [Knife Sword Great], [Verrier 1.0, Eisenbart 0.6, Wrackham 0.3], 1, (value 1.2);
    "nailed velvet" Grip edge::nailed_velvet, [Mace Spear Bill Great Sword], [Eisenbart 0.8, Verrier 0.2], 1, (value 1.2, cool 0.03);
    "ribbed rubber" Grip edge::ribbed_rubber, [Knife Curved Hatchet Stick Baton], [Union 1.0, Raijin 1.0, Quietline 1.0], 0, ();
    "sleeved grip" Grip edge::sleeved_grip, [Knife Curved Hatchet Stick Baton], [Raijin 0.5, Union 0.4, Quietline 0.4], 0, (value 1.05);
    "rag binding" Grip edge::rag_binding, [Knife Cleaver Sword Hatchet Mace Cudgel Sledge Spear Board Whip Stick], [Gutter 1.0, Nobody 1.0, Tarnish 0.4], 0, (value 0.8, cool -0.04);
    "bone handle" Grip edge::bone_handle, [Knife Cleaver Sword], [Wrackham 0.6, Hob 0.4, Sethar 0.3], 1, (value 1.15);
    "banded grip" Grip edge::banded_grip, [Knife Sword Mace Spear Bill Whip], [Sethar 1.0], 0, (value 1.2);
    "chequered scales" Grip edge::chequered_scales, [Knife Sword], [Verrier 0.6, Cinderlock 0.8, Union 0.8], 0, ();
    "cord whipping" Grip edge::cord_whipping, [Hatchet Mace Cudgel Sledge Spear Bill Whip Board Stick], [Hob 0.4, Wrackham 1.0, Shirakawa 1.0, Sethar 0.6, Gutter 0.4, Nobody 0.7, Cinderlock 0.5], 0, ();
    "worn wood" Grip edge::worn_wood, [Hatchet Cudgel Sledge Spear Bill Board], [Hob 0.6, Nobody 0.7, Wrackham 0.3], 0, ();
    // ---- guards
    "cross guard" Sight edge::cross_guard, [Knife Sword Great], [Eisenbart 1.0, Verrier 0.4], 0, ();
    "rondel" Sight edge::rondel, [Knife], [Eisenbart 0.7, Verrier 0.3], 0, ();
    "swept arms" Sight edge::swept_guard, [Knife Sword Great], [Eisenbart 0.7, Verrier 0.3], 1, (cool 0.05);
    "round tsuba" Sight edge::round_tsuba, [Knife Curved Great], [Shirakawa 1.0, Raijin 0.3], 0, ();
    "square tsuba" Sight edge::square_tsuba, [Knife Curved Great], [Shirakawa 0.7, Raijin 0.8], 0, ();
    "bowl guard" Sight edge::bowl_guard, [Sword], [Wrackham 2.0], 0, ();
    "cup guard" Sight edge::cup_guard, [Sword], [Verrier 1.0], 0, ();
    "shell guard" Sight edge::shell_guard, [Sword], [Verrier 1.0], 0, ();
    "sail guard" Sight edge::sail_guard, [Knife], [Verrier 0.5], 0, (cool 0.04);
    "horseshoe guard" Sight edge::horseshoe_guard, [Sword], [Hob 1.0], 0, (cool 0.05);
    "cog guard" Sight edge::cog_guard, [Knife Cleaver], [Cinderlock 1.0], 0, ();
    "winged guard" Sight edge::winged_guard, [Knife Sword], [Sethar 1.0], 0, ();
    "plain collar" Sight edge::plain_collar, [Knife Cleaver Sword], [Hob 0.5, Union 1.0, Wrackham 0.6, Quietline 0.6, Gutter 0.5, Tarnish 0.6, Sethar 0.3], 0, ();
    "stamped guard" Sight edge::stamped_guard, [Knife], [Union 0.9, Tarnish 0.5, Gutter 0.4, Quietline 0.3], 0, ();
    "knuckle bow" Sight edge::knuckle_bow, [Sword], [Wrackham 0.6, Hob 0.6, Verrier 0.3, Eisenbart 0.3], 0, ();
    "guard chain" Under edge::guard_chain, [Knife Sword Cleaver], [Wrackham 0.5, Eisenbart 0.3, Gutter 0.5], 0, (cool 0.02);
    "haft disc" Sight edge::haft_disc, [Mace Spear Bill], [Eisenbart 0.8, Sethar 0.5], 0, ();
    // ---- pommels, and the feet of hafts
    "square pommel" Stock edge::square_pommel, [Knife Sword Great], [Eisenbart 1.0], 0, ();
    "wheel pommel" Stock edge::wheel_pommel, [Knife Sword Great], [Eisenbart 0.8], 0, ();
    "turned pommel" Stock edge::turned_pommel, [Knife Sword], [Verrier 1.0, Eisenbart 0.4], 0, ();
    "set stone" Stock edge::set_stone, [Knife Sword], [Verrier 0.7], 1, (value 1.3, cool 0.03);
    "laced cap" Stock edge::laced_cap, [Knife Curved Great], [Shirakawa 1.0, Raijin 0.6], 0, ();
    "flower cap" Stock edge::flower_cap, [Knife Curved Great], [Shirakawa 0.6], 0, (value 1.1, cool 0.02);
    "beaked pommel" Stock edge::beaked_pommel, [Knife Cleaver Sword], [Wrackham 1.0, Hob 0.7, Sethar 0.2], 0, ();
    "ring pommel" Stock edge::ring_pommel, [Knife Cleaver Sword Curved], [Union 0.7, Quietline 0.6, Raijin 0.6, Gutter 0.6, Tarnish 0.6, Hob 0.4, Wrackham 0.3], 0, ();
    "button cap" Stock edge::button_cap, [Knife Baton], [Quietline 0.7, Union 0.4, Raijin 0.3], 0, (value 1.05);
    "nut pommel" Stock edge::nut_pommel, [Knife Cleaver Sword], [Cinderlock 1.0, Gutter 0.6, Tarnish 0.3], 0, ();
    "spike pommel" Stock edge::spike_pommel, [Knife Sword Curved], [Cinderlock 0.5, Eisenbart 0.4, Union 0.4, Raijin 0.4], 1, (damage 1.03);
    "sun pommel" Stock edge::sun_pommel, [Knife Sword], [Sethar 1.0], 0, ();
    "iron shoe" Stock edge::iron_shoe, [Spear Bill], [Hob 0.8, Eisenbart 1.0, Shirakawa 0.6, Wrackham 0.8, Sethar 0.6, Gutter 0.4], 0, ();
    "capped foot" Stock edge::capped_foot, [Hatchet Mace Sledge Spear Bill Whip Stick], [Cinderlock 1.0, Eisenbart 0.7, Shirakawa 0.8, Sethar 1.0, Gutter 0.5, Wrackham 0.6], 0, ();
    "valve foot" Stock edge::valve_foot, [Hatchet Mace Sledge Stick], [Cinderlock 0.7, Gutter 0.4], 0, (cool 0.02);
    "ball foot" Stock edge::ball_foot, [Hatchet Mace Cudgel Bill Spear Whip Stick], [Hob 0.6, Wrackham 0.4, Sethar 0.4, Nobody 0.2], 0, ();
    "ringed foot" Stock edge::ringed_foot, [Hatchet Mace Cudgel Sledge Whip], [Eisenbart 0.7, Hob 0.4, Nobody 0.25, Wrackham 0.2], 0, ();
    "tennis ball" Stock edge::tennis_ball, [Hatchet Mace Cudgel Spear Whip], [Nobody 0.2, Gutter 0.1], 0, (value 0.95, noise 0.9, cool -0.01);
    "taped foot" Stock edge::taped_foot, [Hatchet Mace Cudgel Spear Whip Sledge], [Nobody 0.7, Gutter 0.4, Hob 0.15], 0, (value 0.95);
    "horn foot" Stock edge::horn_foot, [Hatchet Mace Cudgel Whip Stick], [Hob 0.6, Wrackham 0.3], 0, (cool 0.02);
    "eyed foot" Stock edge::eyed_foot, [Stick], [Cinderlock 1.0, Hob 0.5], 0, ();
    "rubber foot" Stock edge::rubber_foot, [Stick Baton], [Union 1.0, Raijin 0.7, Quietline 1.0], 0, ();
    "mains plug" Stock edge::mains_plug, [Stick Baton], [Raijin 0.8, Gutter 1.0], 0, (cool 0.03);
    // ---- what hangs from them
    "tassel" Charm edge::tassel, [Knife Sword Curved Great Mace Bill Spear], [Shirakawa 1.0, Verrier 0.8, Sethar 0.8, Eisenbart 0.2], 1, (cool 0.03);
    "ribbon" Charm edge::ribbon, [Knife Cleaver Sword Curved Great Mace Sledge Bill Spear], [Hob 0.6, Verrier 0.6, Eisenbart 0.6, Shirakawa 0.4, Wrackham 0.4, Raijin 0.4], 0, ();
    "wired tag" Charm edge::wired_tag, [Knife Cleaver Sword Curved Stick Baton], [Union 0.5, Quietline 0.3, Raijin 0.4, Cinderlock 0.3, Gutter 0.3, Tarnish 0.4], 0, ();
    "string of things" Charm edge::string_of_things, [Knife Cleaver Sword Hatchet Mace Cudgel Spear Bill Board Stick Whip], [Gutter 1.0, Wrackham 1.0, Hob 0.6, Tarnish 0.8, Nobody 1.0, Sethar 0.3], 0, ();
    "tally cuts" Charm edge::tally_cuts, [Hatchet Mace Cudgel Sledge Board Spear Bill Stick], [Hob 0.4, Eisenbart 0.4, Wrackham 0.5, Gutter 0.6, Nobody 0.6, Cinderlock 0.4], 0, (cool 0.03);
    "wrist thong" Charm edge::wrist_thong, [Hatchet Mace Cudgel Whip Baton Stick], [Hob 1.0, Eisenbart 0.8, Wrackham 1.0, Cinderlock 0.8, Gutter 0.8, Nobody 0.4, Union 0.6, Quietline 0.6], 0, ();
    "cow bell" Charm edge::cow_bell, [Stick Whip Bill], [Hob 1.0, Cinderlock 0.3], 0, (noise 1.4, cool 0.03);
    // ---- blades: short ones
    "clip blade" Barrel edge::clip_blade, [Knife], [Union 1.0, Tarnish 1.0, Gutter 0.3, Wrackham 0.4, Cinderlock 0.3, Quietline 0.3], 0, ();
    "saw-back blade" Barrel edge::saw_back, [Knife], [Union 0.8, Eisenbart 0.4], 1, (damage 1.05, cool 0.04);
    "bayonet blade" Barrel edge::bayonet_blade, [Knife], [Union 0.8, Eisenbart 0.4], 0, (reach 1.1);
    "skinning blade" Barrel edge::skinning_blade, [Knife], [Hob 1.0, Wrackham 0.3, Nobody 0.2], 0, ();
    "hay knife" Barrel edge::hay_knife, [Knife], [Hob 0.7, Nobody 0.2], 0, ();
    "claw blade" Barrel edge::claw_blade, [Knife], [Hob 0.5, Sethar 1.0, Tarnish 0.5, Quietline 0.4], 0, (cool 0.04);
    "dagger blade" Barrel edge::dagger_blade, [Knife], [Eisenbart 1.0, Verrier 0.7, Sethar 0.5], 0, ();
    "diamond blade" Barrel edge::diamond_blade, [Knife], [Shirakawa 0.7, Quietline 0.2], 0, ();
    "needle blade" Barrel edge::needle_blade, [Knife], [Verrier 1.0, Quietline 0.5, Wrackham 0.6], 0, (damage 0.96, pace 0.92);
    "pierced blade" Barrel edge::pierced_blade, [Knife Sword], [Verrier 0.7], 1, (value 1.3, cool 0.05);
    "slant blade" Barrel edge::slant_blade, [Knife], [Shirakawa 1.0, Raijin 0.5], 0, ();
    "baked blade" Barrel edge::baked_blade, [Knife Curved], [Raijin 0.5, Quietline 0.4], 0, (weight 0.8, value 1.2, cool 0.04);
    "mail piercer" Barrel edge::mail_piercer, [Knife], [Shirakawa 0.7], 0, (weight 1.15, damage 1.05);
    "rigger blade" Barrel edge::rigger_blade, [Knife], [Wrackham 1.0], 0, ();
    "leaf blade" Barrel edge::leaf_blade, [Knife Sword], [Sethar 1.0, Tarnish 0.6], 0, ();
    "hot blade" Barrel edge::hot_blade, [Knife], [Raijin 1.0], 1, (damage 1.1, value 1.4, cool 0.1, odd 0.04);
    "twin needles" Barrel edge::twin_needles, [Knife], [Raijin 0.8, Quietline 0.3], 0, (damage 0.94, value 1.2, cool 0.06, odd 0.03);
    "file blade" Barrel edge::file_blade, [Knife], [Gutter 1.0, Tarnish 0.5, Nobody 0.5], 0, (value 0.8);
    "shiv blade" Barrel edge::shiv_blade, [Knife], [Gutter 0.8, Nobody 1.0], 0, (damage 0.92, value 0.6, cool -0.06);
    "riveted blade" Barrel edge::riveted_blade, [Knife], [Cinderlock 1.0], 0, (weight 1.2, damage 1.05);
    "cold chisel" Barrel edge::cold_chisel, [Knife], [Cinderlock 0.8, Gutter 0.3], 0, (weight 1.25, damage 0.98, value 0.8);
    "folding blade" Barrel edge::folding_blade, [Knife], [Quietline 1.0], 0, ();
    "surgical blade" Barrel edge::surgical_blade, [Scalpel], [Union 1.0, Verrier 0.5, Tarnish 0.5], 0, ();
    // ---- cleavers
    "kitchen cleaver" Barrel edge::kitchen_cleaver, [Cleaver], [Hob 1.0, Gutter 0.3], 0, ();
    "beaked cleaver" Barrel edge::beaked_cleaver, [Cleaver], [Hob 0.9], 0, ();
    "beet cleaver" Barrel edge::beet_cleaver, [Cleaver], [Hob 0.8, Gutter 0.2], 0, (cool 0.03);
    "boiler-plate cleaver" Barrel edge::boiler_cleaver, [Cleaver], [Cinderlock 1.0], 0, (weight 1.2, damage 1.05);
    "road sign" Barrel edge::road_sign, [Cleaver], [Gutter 1.0], 0, (cool 0.08);
    "half saw" Barrel edge::half_saw, [Cleaver], [Gutter 0.9], 0, (damage 1.06);
    // ---- swords for one hand
    "arming blade" Barrel edge::arming_blade, [Sword], [Eisenbart 1.0], 0, ();
    "rapier blade" Barrel edge::rapier_blade, [Sword], [Verrier 1.0], 0, (pace 0.92, reach 1.05);
    "court blade" Barrel edge::court_blade, [Sword], [Verrier 0.9], 0, (pace 0.88);
    "sabre blade" Barrel edge::sabre_blade, [Sword], [Wrackham 0.6, Verrier 0.4, Eisenbart 0.3], 0, ();
    "cutlass blade" Barrel edge::cutlass_blade, [Sword], [Wrackham 1.0], 0, (weight 1.1);
    "sawfish bill" Barrel edge::sawfish_bill, [Sword], [Wrackham 0.4], 1, (damage 1.06, cool 0.1);
    "khopesh blade" Barrel edge::khopesh_blade, [Sword], [Sethar 1.0], 0, ();
    "temple blade" Barrel edge::temple_blade, [Sword], [Sethar 0.8], 0, (cool 0.05);
    "serpent blade" Barrel edge::serpent_blade, [Sword], [Sethar 0.6], 1, (value 1.3, cool 0.07);
    "scythe sword" Barrel edge::scythe_sword, [Sword], [Hob 1.0], 0, ();
    "yeoman blade" Barrel edge::yeoman_blade, [Sword], [Hob 0.8, Eisenbart 0.2], 0, ();
    "coulter" Barrel edge::coulter, [Sword], [Hob 0.6], 0, (weight 1.25, damage 1.06, pace 1.06);
    "ray crest" Under edge::ray_crest, [Sword], [Sethar 0.7], 1, (cool 0.05);
    // ---- swords for two
    "folded blade" Barrel edge::folded_blade, [Curved Great], [Shirakawa 1.0], 0, ();
    "night blade" Barrel edge::night_blade, [Curved], [Shirakawa 0.5], 0, (noise 0.7);
    "carved blade" Barrel edge::carved_blade, [Curved Great], [Shirakawa 0.6], 2, (value 1.5, cool 0.08);
    "field blade" Barrel edge::field_blade, [Great], [Shirakawa 0.8], 0, (reach 1.08);
    "horse cutter" Barrel edge::horse_cutter, [Great], [Shirakawa 0.7], 0, (weight 1.2, damage 1.06);
    "humming blade" Barrel edge::humming_blade, [Curved], [Raijin 1.0], 0, (damage 1.08, value 1.4, cool 0.1, odd 0.05);
    "vented blade" Barrel edge::vented_blade, [Curved], [Raijin 0.9], 0, (damage 1.08, value 1.4, cool 0.1, odd 0.05);
    "hot wire" Barrel edge::hot_wire, [Curved], [Raijin 0.6], 1, (damage 1.12, weight 0.8, cool 0.1, odd 0.06);
    "double-hander" Barrel edge::double_hander, [Great], [Eisenbart 1.0], 0, ();
    "flame blade" Barrel edge::flame_blade, [Great], [Eisenbart 0.7], 1, (cool 0.08, value 1.2);
    "headsman's blade" Barrel edge::headsman_blade, [Great], [Eisenbart 0.6], 0, (damage 1.08, pace 1.08);
    "parrying hooks" Under edge::parrying_hooks, [Great], [Eisenbart 1.0], 0, ();
    // ---- hafts
    "hedge haft" Frame edge::hedge_haft, [Hatchet Mace Cudgel Sledge Spear Bill], [Hob 1.0], 0, ();
    "cart spoke" Frame edge::cart_spoke, [Hatchet Mace Cudgel Sledge], [Hob 0.6], 0, ();
    "banded haft" Frame edge::banded_haft, [Hatchet Mace Sledge], [Cinderlock 1.0, Gutter 0.3], 0, (weight 1.05);
    "steam haft" Frame edge::steam_haft, [Hatchet Mace Sledge], [Cinderlock 0.8], 0, (cool 0.03);
    "ringed haft" Frame edge::ringed_haft, [Mace Spear Bill], [Eisenbart 1.0, Hob 0.2], 0, ();
    "fluted haft" Frame edge::fluted_haft, [Mace Spear Bill], [Eisenbart 0.6], 1, (weight 1.12, cool 0.03);
    "lacquered haft" Frame edge::lacquered_haft, [Spear Bill], [Shirakawa 1.0], 0, ();
    "bamboo haft" Frame edge::bamboo_haft, [Spear Bill], [Shirakawa 0.5, Nobody 0.2], 0, (weight 0.85);
    "whipped haft" Frame edge::whipped_haft, [Hatchet Spear Bill], [Wrackham 1.0], 0, ();
    "barge pole" Frame edge::barge_pole, [Spear Bill], [Wrackham 0.6], 0, ();
    "tusk haft" Frame edge::tusk_haft, [Hatchet Spear Bill], [Wrackham 0.4], 2, (value 1.8, cool 0.1);
    "sunlit haft" Frame edge::sunlit_haft, [Mace Spear Bill], [Sethar 1.0], 0, ();
    "written haft" Frame edge::written_haft, [Mace Spear Bill], [Sethar 0.7], 2, (value 1.6, cool 0.08);
    "reed haft" Frame edge::reed_haft, [Spear Bill], [Sethar 0.6], 0, (weight 0.9);
    "pipe haft" Frame edge::pipe_haft, [Hatchet Mace Spear Cudgel], [Gutter 1.0, Nobody 0.4], 0, (weight 1.1);
    "tube haft" Frame edge::tube_haft, [Hatchet Mace], [Union 1.0, Cinderlock 0.2], 0, ();
    "rebar haft" Frame edge::rebar_haft, [Hatchet Mace Spear], [Gutter 0.8, Nobody 0.3], 0, ();
    "branch" Frame edge::branch, [Hatchet Mace Cudgel Spear], [Nobody 1.0, Hob 0.3], 0, (value 0.8);
    "broomstick" Frame edge::broomstick, [Cudgel Spear], [Nobody 1.0, Gutter 0.4], 0, (value 0.8, weight 0.9);
    "chair leg" Frame edge::chair_leg, [Cudgel], [Nobody 0.8], 0, (cool 0.02), without &[Slot::Barrel, Slot::Muzzle];
    // ---- axe heads
    "bearded axe" Barrel edge::bearded_axe, [Hatchet], [Hob 1.0, Wrackham 0.4], 0, ();
    "felling axe" Barrel edge::felling_axe, [Hatchet], [Hob 0.8, Cinderlock 0.3], 0, (weight 1.1, damage 1.04);
    "lath hatchet" Barrel edge::lath_hatchet, [Hatchet], [Hob 0.7], 0, ();
    "boiler-plate axe" Barrel edge::boiler_axe, [Hatchet], [Cinderlock 1.0], 0, (weight 1.15, damage 1.05);
    "piston axe" Barrel edge::piston_axe, [Hatchet], [Cinderlock 0.6], 2, (damage 1.12, weight 1.2, value 1.4, cool 0.08);
    "boarding axe" Barrel edge::boarding_axe, [Hatchet], [Wrackham 1.0], 0, ();
    "little anchor" Barrel edge::little_anchor, [Hatchet], [Wrackham 0.8], 0, (weight 1.12, damage 1.04, cool 0.05);
    "saw axe" Barrel edge::saw_axe, [Hatchet], [Gutter 1.0], 0, (damage 1.05, cool 0.05);
    "bonnet axe" Barrel edge::bonnet_axe, [Hatchet], [Gutter 0.6, Nobody 0.4], 0, ();
    "spanner" Barrel edge::spanner, [Hatchet Mace], [Gutter 0.8, Cinderlock 0.3], 0, (weight 1.1, value 0.9);
    "lashed stone" Barrel edge::lashed_stone, [Hatchet], [Nobody 1.0], 0, (value 0.7);
    "ice skate" Barrel edge::ice_skate, [Hatchet], [Nobody 0.7], 0, (value 0.8, cool 0.03);
    "trench spade" Barrel edge::trench_spade, [Hatchet], [Union 1.0], 0, (weight 1.15);
    // ---- the heads of maces
    "flanged head" Barrel edge::flanged_head, [Mace], [Eisenbart 1.0], 0, ();
    "morning star" Barrel edge::morning_star, [Mace], [Eisenbart 0.9], 0, (damage 1.04, cool 0.04);
    "flail head" Barrel edge::flail_head, [Mace], [Eisenbart 0.6, Hob 0.8], 0, (reach 1.12, pace 1.06, cool 0.05);
    "iron cross" Barrel edge::iron_cross, [Mace], [Eisenbart 0.7], 0, (cool 0.05);
    "cog head" Barrel edge::cog_head, [Mace], [Cinderlock 1.0], 0, ();
    "boiler head" Barrel edge::boiler_head, [Mace], [Cinderlock 0.9], 0, (weight 1.1);
    "engine piston" Barrel edge::engine_piston, [Mace], [Gutter 0.8, Cinderlock 0.4], 0, (weight 1.06);
    "sun disc" Barrel edge::sun_disc, [Mace], [Sethar 1.0], 0, ();
    "falcon head" Barrel edge::falcon_head, [Mace], [Sethar 0.8], 1, (value 1.2, cool 0.06);
    "lotus head" Barrel edge::lotus_head, [Mace], [Sethar 0.8], 0, ();
    "valve wheel" Barrel edge::valve_wheel, [Mace], [Gutter 1.0], 0, ();
    "nut cluster" Barrel edge::nut_cluster, [Mace], [Gutter 0.8, Cinderlock 0.2], 0, ();
    "finned head" Barrel edge::finned_head, [Mace], [Gutter 1.0], 0, (cool 0.03);
    "concrete lump" Barrel edge::concrete_lump, [Mace], [Gutter 0.7, Nobody 1.0], 0, (weight 1.15, value 0.7);
    "hooped star" Barrel edge::hooped_star, [Mace], [Hob 1.0], 0, ();
    "scale weight" Barrel edge::scale_weight, [Mace], [Hob 0.6, Nobody 0.3], 0, (weight 1.2, damage 1.04, pace 1.05);
    // ---- the heavy ends of cudgels
    "root knob" Barrel edge::root_knob, [Cudgel], [Hob 1.0, Nobody 0.6], 0, ();
    "hooped club" Barrel edge::hooped_club, [Cudgel], [Hob 0.9], 0, (weight 1.1);
    "nailed club" Barrel edge::nailed_club, [Cudgel], [Nobody 1.0, Hob 0.3], 0, (damage 1.08, cool 0.03);
    "bat end" Barrel edge::bat_end, [Cudgel], [Nobody 0.9], 0, ();
    "garden tap" Barrel edge::garden_tap, [Cudgel Mace], [Nobody 0.6, Gutter 0.4], 0, (weight 1.1);
    "netted stone" Barrel edge::netted_stone, [Cudgel Mace], [Nobody 0.5], 0, (weight 1.1);
    "belaying pin" Frame edge::belaying_pin, [Cudgel], [Wrackham 1.0], 0, (), without &[Slot::Barrel, Slot::Muzzle, Slot::Grip, Slot::Stock, Slot::Sight, Slot::Under];
    // ---- sledges
    "smith's hammer" Barrel edge::smiths_hammer, [Sledge], [Hob 1.0, Cinderlock 0.4], 0, ();
    "beetle" Barrel edge::beetle, [Sledge], [Hob 0.8], 0, (weight 0.9);
    "little anvil" Barrel edge::little_anvil, [Sledge], [Hob 0.5], 1, (weight 1.2, damage 1.08, pace 1.08, cool 0.06);
    "piston hammer" Barrel edge::piston_hammer, [Sledge], [Cinderlock 1.0], 0, (damage 1.08, weight 1.1, cool 0.06);
    "boiler maul" Barrel edge::boiler_maul, [Sledge], [Cinderlock 1.0], 0, ();
    "stacked plates" Barrel edge::stacked_plates, [Sledge], [Cinderlock 0.8], 0, ();
    // ---- spear heads
    "boar spear" Barrel edge::boar_spear, [Spear], [Hob 1.0, Eisenbart 0.4], 0, ();
    "hay fork" Barrel edge::hay_fork, [Spear], [Hob 1.0], 0, (cool -0.02);
    "horned spear" Barrel edge::horned_spear, [Spear], [Eisenbart 1.0], 0, ();
    "awl pike" Barrel edge::awl_pike, [Spear], [Eisenbart 0.8], 0, (reach 1.05);
    "straight yari" Barrel edge::straight_yari, [Spear], [Shirakawa 1.0], 0, ();
    "crossed yari" Barrel edge::crossed_yari, [Spear], [Shirakawa 0.8], 0, (cool 0.05);
    "hooked yari" Barrel edge::hooked_yari, [Spear], [Shirakawa 0.6], 0, ();
    "harpoon" Barrel edge::harpoon, [Spear], [Wrackham 1.0], 0, ();
    "trident" Barrel edge::trident, [Spear], [Wrackham 0.8], 0, ();
    "boat hook" Barrel edge::boat_hook, [Spear Bill], [Wrackham 0.6], 0, ();
    "sun spear" Barrel edge::sun_spear, [Spear], [Sethar 1.0], 0, ();
    "moon spear" Barrel edge::moon_spear, [Spear Bill], [Sethar 0.8], 0, (cool 0.05);
    "asp spear" Barrel edge::asp_spear, [Spear], [Sethar 0.8], 0, (cool 0.06);
    "shear blade" Barrel edge::shear_blade, [Spear], [Gutter 1.0], 0, ();
    "ground point" Barrel edge::ground_point, [Spear], [Gutter 0.6], 0, (value 0.8);
    "whittled point" Barrel edge::whittled_point, [Spear], [Nobody 1.0], 0, (damage 0.9, value 0.6);
    "taped knife" Barrel edge::taped_knife, [Spear], [Nobody 1.0, Gutter 0.3], 0, ();
    "bottle end" Barrel edge::bottle_end, [Spear], [Nobody 0.6], 0, (value 0.7);
    "garden fork" Barrel edge::garden_fork, [Spear], [Nobody 0.6, Hob 0.3], 0, ();
    // ---- the blades of bills, and of what grew out of them
    "billhook head" Barrel edge::billhook, [Bill], [Hob 1.0], 0, ();
    "war scythe" Barrel edge::war_scythe, [Bill], [Hob 0.8], 0, (reach 1.05);
    "reaper's blade" Barrel edge::reapers_blade, [Bill], [Hob 0.7], 0, (cool 0.08);
    "halberd head" Barrel edge::halberd, [Bill], [Eisenbart 1.0], 0, ();
    "long crescent" Barrel edge::long_crescent, [Bill], [Eisenbart 0.8], 0, (weight 1.1, damage 1.06, cool 0.03);
    "crow's beak" Barrel edge::crows_beak, [Bill Mace], [Eisenbart 0.7], 0, (damage 1.04, cool 0.03);
    "glaive blade" Barrel edge::glaive, [Bill], [Eisenbart 0.7], 0, ();
    "naginata blade" Barrel edge::naginata, [Bill], [Shirakawa 1.0], 0, ();
    "pole sickle" Barrel edge::pole_sickle, [Bill], [Shirakawa 0.7], 0, ();
    "sleeve catcher" Barrel edge::sleeve_catcher, [Bill Spear], [Shirakawa 0.6], 0, (damage 0.92, reach 1.05, cool 0.06);
    "flensing blade" Barrel edge::flensing_blade, [Bill], [Wrackham 1.0], 0, ();
    "gaff" Barrel edge::gaff, [Bill Spear], [Wrackham 0.7, Hob 0.2], 0, (cool 0.03);
    "sun crescent" Barrel edge::sun_crescent, [Bill], [Sethar 1.0], 0, ();
    "royal crook" Barrel edge::royal_crook, [Bill], [Sethar 0.8], 0, (cool 0.06);
    // ---- ahead of a head, and behind it
    "top spike" Muzzle edge::top_spike, [Mace Hatchet], [Eisenbart 1.0, Cinderlock 0.6, Gutter 0.4, Wrackham 0.5], 0, (damage 1.03);
    "top knob" Muzzle edge::top_knob, [Mace Hatchet], [Cinderlock 0.6, Sethar 1.0, Hob 0.3, Gutter 0.3], 0, ();
    "back spike" Under edge::back_spike, [Hatchet Mace], [Eisenbart 0.4, Cinderlock 0.6, Hob 0.4, Gutter 0.6], 0, (damage 1.02);
    "back hook" Under edge::back_hook, [Hatchet], [Hob 0.4, Gutter 0.5], 0, ();
    "back hammer" Under edge::back_hammer, [Hatchet], [Cinderlock 0.8, Hob 0.3], 0, (weight 1.08);
    "harpoon line" Under edge::harpoon_line, [Spear], [Wrackham 1.0], 0, ();
    "hair collar" Under edge::hair_collar, [Spear Bill], [Shirakawa 0.8, Sethar 0.7, Eisenbart 0.3], 0, (cool 0.04);
    // ---- boards
    "plank" Frame edge::plank, [Board], [Nobody 1.0, Gutter 0.4], 0, ();
    "fence pale" Frame edge::fence_pale, [Board], [Nobody 1.0], 0, ();
    "short oar" Frame edge::short_oar, [Board], [Nobody 0.5], 0, ();
    "crutch" Frame edge::crutch, [Board], [Nobody 0.4], 0, (weight 0.9), without &[Slot::Barrel, Slot::Stock];
    "sign post" Frame edge::sign_post, [Board], [Gutter 1.0], 0, (weight 1.2, damage 1.05, cool 0.05), without &[Slot::Barrel, Slot::Stock];
    "board nails" Barrel edge::board_nails, [Board], [Nobody 1.0, Gutter 0.8], 0, (damage 1.06);
    "barbed wrap" Barrel edge::barbed_wrap, [Board], [Nobody 0.8, Gutter 0.8], 0, (damage 1.05, cool 0.04);
    "screwed saw" Barrel edge::screwed_saw, [Board], [Gutter 1.0, Nobody 0.3], 0, (damage 1.08);
    "tied brick" Barrel edge::tied_brick, [Board], [Nobody 0.6], 0, (weight 1.2, damage 1.04);
    "gate iron" Barrel edge::gate_iron, [Board], [Nobody 0.7], 0, (weight 1.08);
    // ---- whips
    "whip stock" Frame edge::whip_stock, [Whip], [Hob 1.0, Eisenbart 1.0, Wrackham 1.0, Sethar 1.0, Gutter 1.0, Nobody 1.0], 0, ();
    "plaited stock" Frame edge::plaited_stock, [Whip], [Hob 0.7, Wrackham 0.5, Eisenbart 0.7, Sethar 0.4], 0, (), without &[Slot::Stock];
    "hose stock" Frame edge::hose_stock, [Whip], [Gutter 0.8, Nobody 0.7], 0, (value 0.8), without &[Slot::Stock];
    "plaited lash" Barrel edge::plaited_lash, [Whip], [Hob 1.0, Wrackham 0.3, Eisenbart 0.4, Sethar 0.3], 0, ();
    "carter's whip" Barrel edge::carters_whip, [Whip], [Hob 0.8, Eisenbart 0.4], 0, (reach 1.15, damage 0.94, cool 0.03);
    "nine tails" Barrel edge::nine_tails, [Whip], [Wrackham 1.0, Hob 0.2], 0, (damage 1.05, reach 0.9);
    "rope's end" Barrel edge::ropes_end, [Whip], [Wrackham 0.8, Nobody 0.4], 0, (weight 1.1, value 0.8);
    "padlock chain" Barrel edge::padlock_chain, [Whip], [Gutter 1.0, Nobody 0.5], 0, (weight 1.4, damage 1.12, pace 1.08);
    "bicycle chain" Barrel edge::bicycle_chain, [Whip], [Gutter 0.9, Nobody 0.2], 0, (damage 1.06, cool 0.04);
    "bladed lash" Barrel edge::bladed_lash, [Whip], [Eisenbart 1.0], 0, (damage 1.12, cool 0.05);
    "three weights" Barrel edge::three_weights, [Whip], [Eisenbart 0.7, Gutter 0.2], 0, (damage 1.1, weight 1.3, pace 1.06);
    "beaded flail" Barrel edge::beaded_flail, [Whip], [Sethar 1.0], 0, (reach 0.85, cool 0.05);
    "asp lash" Barrel edge::asp_lash, [Whip], [Sethar 0.6], 1, (value 1.3, cool 0.06);
    "belt" Barrel edge::belt_lash, [Whip], [Nobody 1.0], 0, (value 0.7);
    "plugged lead" Barrel edge::plugged_lead, [Whip], [Nobody 0.8, Gutter 0.8], 0, (value 0.7);
    // ---- shock sticks: their hafts
    "banded prod haft" Frame edge::prod_haft, [Stick], [Cinderlock 1.0], 0, ();
    "boiler-tube haft" Frame edge::boiler_tube_haft, [Stick], [Cinderlock 0.5], 0, ();
    "drover's haft" Frame edge::drovers_haft, [Stick], [Hob 1.0], 0, ();
    "crook haft" Frame edge::crook_haft, [Stick], [Hob 0.6], 0, (cool 0.04), without &[Slot::Stock];
    "issue haft" Frame edge::issue_haft, [Stick], [Union 1.0], 0, ();
    "folding haft" Frame edge::folding_haft, [Stick], [Union 0.7], 0, (weight 0.95);
    "panelled haft" Frame edge::panelled_haft, [Stick], [Raijin 1.0], 0, ();
    "truss haft" Frame edge::truss_haft, [Stick], [Raijin 0.6], 1, (weight 0.9, cool 0.05);
    "bell-push haft" Frame edge::bell_push_haft, [Stick], [Gutter 1.0], 0, ();
    "exhaust haft" Frame edge::exhaust_haft, [Stick], [Gutter 0.7], 0, (weight 1.12, cool 0.02);
    // ---- what they run on
    "caged cell" Mag edge::caged_cell, [Stick], [Cinderlock 1.0], 0, (cool 0.04);
    "twin jars" Mag edge::twin_jars, [Stick], [Hob 1.0, Cinderlock 0.4], 0, (load 1.1, cool 0.04);
    "little dynamo" Mag edge::little_dynamo, [Stick], [Hob 0.6, Cinderlock 0.4], 0, (load 0.8, reload 0.7, cool 0.06);
    "field pack" Mag edge::field_pack, [Stick], [Union 1.0, Gutter 0.2], 0, (load 1.2, weight 1.1);
    "cell rack" Mag edge::cell_rack, [Stick], [Union 0.7, Raijin 0.6, Gutter 0.3], 0, (load 0.9, reload 0.85, cool 0.04);
    "violet drum" Mag edge::violet_drum, [Stick], [Raijin 1.0], 0, (load 1.1, cool 0.05);
    "car battery" Mag edge::car_battery, [Stick], [Gutter 1.0], 0, (load 1.5, weight 1.6, cool 0.04);
    // ---- their heads
    "coil head" Barrel edge::coil_head, [Stick], [Cinderlock 1.0, Hob 0.5], 0, ();
    "bell head" Barrel edge::bell_head, [Stick], [Hob 1.0, Cinderlock 0.5], 0, (noise 1.1);
    "lantern head" Barrel edge::lantern_head, [Stick], [Hob 0.8, Cinderlock 0.4], 0, (cool 0.05);
    "ring head" Barrel edge::ring_head, [Stick], [Raijin 0.9, Cinderlock 0.4], 0, (cool 0.05);
    "claw head" Barrel edge::claw_head, [Stick], [Raijin 0.8, Gutter 0.3], 0, (damage 1.05, cool 0.05);
    "saucer head" Barrel edge::saucer_head, [Stick], [Raijin 0.7, Union 0.5, Gutter 0.3], 0, ();
    "capped tube" Barrel edge::capped_tube, [Stick], [Union 1.0], 0, ();
    "bumper head" Barrel edge::bumper_head, [Stick], [Union 0.7, Gutter 0.2], 0, (weight 1.06, cool 0.02);
    "plug head" Barrel edge::plug_head, [Stick], [Gutter 1.0], 0, (cool 0.04);
    // ---- batons
    "side handle" Frame edge::side_handle, [Baton], [Union 1.0], 0, ();
    "slim grip" Frame edge::slim_grip, [Baton], [Quietline 1.0, Union 0.3], 0, (weight 0.8);
    "umbrella crook" Frame edge::umbrella_crook, [Baton], [Quietline 0.6], 0, (noise 0.6, cool 0.06), without &[Slot::Stock, Slot::Sight];
    "cased grip" Frame edge::cased_grip, [Baton], [Raijin 1.0], 0, ();
    "can grip" Frame edge::can_grip, [Baton], [Raijin 0.7, Union 0.3], 0, (weight 1.08, cool 0.03), without &[Slot::Stock];
    "clip cell" Mag edge::clip_cell, [Baton], [Union 1.0, Quietline 1.0, Raijin 1.0], 0, ();
    "paired cells" Mag edge::paired_cells, [Baton], [Union 0.6, Quietline 0.5, Raijin 0.6], 0, (load 1.1, weight 1.04);
    "rubber shaft" Barrel edge::rubber_shaft, [Baton], [Union 1.0], 0, ();
    "drawn shaft" Barrel edge::drawn_shaft, [Baton], [Quietline 1.0, Union 0.3], 0, (weight 0.85);
    "furled umbrella" Barrel edge::furled_umbrella, [Baton], [Quietline 0.7], 0, (noise 0.6, cool 0.05);
    "torch head" Barrel edge::torch_head, [Baton], [Quietline 0.7, Union 0.4], 0, ();
    "wound shaft" Barrel edge::wound_shaft, [Baton], [Raijin 1.0], 0, (cool 0.04);
    "glass tube" Barrel edge::glass_tube, [Baton], [Raijin 0.8], 0, (cool 0.07, weight 0.92);
    "railed shaft" Barrel edge::railed_shaft, [Baton], [Raijin 0.9], 0, (cool 0.05);
    // ---- where it jumps
    "forked prongs" Muzzle edge::forked_prongs, [Stick], [Cinderlock 1.0, Hob 0.4], 0, ();
    "bull's horns" Muzzle edge::bulls_horns, [Stick], [Hob 1.0, Cinderlock 0.6], 0, (cool 0.03);
    "ball gap" Muzzle edge::ball_gap, [Stick], [Cinderlock 0.5, Raijin 0.5, Hob 0.3], 0, ();
    "button studs" Muzzle edge::button_studs, [Stick Baton], [Union 1.0, Quietline 1.0, Hob 0.4], 0, ();
    "black brackets" Muzzle edge::black_brackets, [Stick Baton], [Raijin 1.0], 0, ();
    "tuning fork" Muzzle edge::tuning_fork, [Stick Baton], [Raijin 0.8, Union 0.3], 0, (cool 0.04);
    "needle crown" Muzzle edge::needle_crown, [Stick Baton], [Raijin 0.6, Quietline 0.3], 0, ();
    "jump leads" Muzzle edge::jump_leads, [Stick], [Gutter 1.0], 0, (cool 0.03);
    "roof aerial" Muzzle edge::roof_aerial, [Stick], [Gutter 0.8], 0, (cool 0.04, odd 0.02);
    // ---- and what else there is on them
    "knuckle strap" Sight edge::knuckle_strap, [Stick], [Cinderlock 1.0, Hob 0.8], 0, ();
    "rubber flange" Sight edge::rubber_flange, [Stick Baton], [Union 1.0, Raijin 1.0], 0, ();
    "funnel guard" Sight edge::funnel_guard, [Stick], [Gutter 1.0], 0, (cool 0.03);
    "clipped wires" Under edge::clipped_wires, [Stick], [Cinderlock 1.0, Hob 0.4, Gutter 0.6], 0, ();
    "gate hook" Under edge::gate_hook, [Stick], [Hob 1.0, Cinderlock 0.3], 0, ();
    "curled lead" Under edge::curled_lead, [Stick], [Raijin 1.0, Union 1.0, Gutter 0.5], 0, ();
    "clamped torch" Under edge::clamped_torch, [Stick], [Union 0.8, Raijin 0.3, Gutter 0.4], 0, (cool 0.03, weight 1.03);
// (and `pub mod string;` beside the other workshops)
    // ---- strung: bows
    "bound handle" Frame string::bound_handle, [Bow], [Hob 1.0], 0, ();
    "swelled riser" Frame string::swelled_riser, [Bow], [Hob 0.8], 1, (spread 0.92, weight 1.12, cool 0.03);
    "mended handle" Frame string::mended_handle, [Bow], [Hob 0.3, Nobody 0.6], 0, (value 0.8, cool -0.05);
    "cane-bound handle" Frame string::cane_handle, [Bow], [Shirakawa 1.0], 0, ();
    "crested handle" Frame string::crested_handle, [Bow], [Shirakawa 0.8], 2, (cool 0.06, value 1.2);
    "guarded handle" Frame string::guarded_handle, [Bow], [Shirakawa 0.5], 1, (weight 1.1);
    "sun handle" Frame string::sun_handle, [Bow], [Sethar 0.9], 1, (cool 0.05, value 1.15);
    "winged handle" Frame string::winged_handle, [Bow], [Sethar 0.7], 2, (cool 0.07, value 1.2);
    "reed handle" Frame string::reed_handle, [Bow], [Sethar 0.7], 0, (weight 0.85, value 0.8);
    "stick handle" Frame string::stick_handle, [Bow], [Nobody 1.0], 0, ();
    "tap handle" Frame string::tap_handle, [Bow], [Nobody 0.8], 0, (weight 1.25);
    "bolted block" Frame string::bolted_block, [Bow], [Nobody 0.8], 0, (weight 1.15);
    "ash limbs" Barrel string::ash_limbs, [Bow], [Hob 1.0], 0, ();
    "whipped limbs" Barrel string::whipped_limbs, [Bow], [Hob 0.7], 1, (damage 1.06, value 1.1);
    "paddle limbs" Barrel string::paddle_limbs, [Bow], [Hob 0.6], 0, (pace 0.95);
    "hedge limbs" Barrel string::hedge_limbs, [Bow], [Hob 0.35, Nobody 1.0], 0, (damage 0.92, spread 1.2, value 0.7);
    "tall limbs" Barrel string::tall_limbs, [Bow], [Shirakawa 1.0], 1, (damage 1.1, reach 1.15, weight 1.1, cool 0.05);
    "wound limbs" Barrel string::wound_limbs, [Bow], [Shirakawa 0.7], 2, (damage 1.14, reach 1.15, weight 1.15, cool 0.07);
    "bamboo limbs" Barrel string::bamboo_limbs, [Bow], [Shirakawa 0.9], 0, (reach 1.1);
    "travelling limbs" Barrel string::travelling_limbs, [Bow], [Shirakawa 0.6], 0, (pace 0.88, reach 0.9, weight 0.85);
    "serpent limbs" Barrel string::serpent_limbs, [Bow], [Sethar 1.0], 1, (damage 1.1, pace 0.95, cool 0.05);
    "ibex limbs" Barrel string::ibex_limbs, [Bow], [Sethar 0.7, Hob 0.12], 0, (damage 1.06);
    "gable limbs" Barrel string::gable_limbs, [Bow], [Sethar 0.8], 0, (pace 0.95);
    "flaming limbs" Barrel string::flaming_limbs, [Bow], [Sethar 0.4], 3, (damage 1.1, cool 0.1, value 1.25);
    "spring limbs" Barrel string::spring_limbs, [Bow], [Nobody 0.8], 0, (damage 1.18, weight 1.6, pace 1.12);
    "conduit limbs" Barrel string::conduit_limbs, [Bow], [Nobody 0.8], 0, (weight 1.2);
    "ski limbs" Barrel string::ski_limbs, [Bow], [Nobody 0.5], 0, (reach 1.1, cool 0.03);
    "horn nocks" Muzzle string::horn_nocks, [Bow], [Hob 1.0, Sethar 0.2], 0, ();
    "iron thimbles" Muzzle string::iron_thimbles, [Bow], [Hob 0.7, Nobody 0.3], 0, (weight 1.04);
    "antler tips" Muzzle string::antler_tips, [Bow], [Hob 0.5], 1, (cool 0.04);
    "gilt caps" Muzzle string::gilt_caps, [Bow], [Shirakawa 1.0], 1, (cool 0.04, value 1.08);
    "bow spear" Muzzle string::bow_spear, [Bow], [Shirakawa 0.6], 1, (weight 1.08, cool 0.05);
    "crane nocks" Muzzle string::crane_nocks, [Bow], [Shirakawa 0.8], 0, ();
    "sun tips" Muzzle string::sun_tips, [Bow], [Sethar 0.8], 1, (cool 0.05, value 1.08);
    "ram tips" Muzzle string::ram_tips, [Bow], [Sethar 0.8], 0, (cool 0.03);
    "lily tips" Muzzle string::lily_tips, [Bow], [Sethar 0.7], 0, (cool 0.03);
    "wire tips" Muzzle string::wire_tips, [Bow], [Nobody 1.0], 0, ();
    "spoon tips" Muzzle string::spoon_tips, [Bow], [Nobody 0.5], 0, (cool 0.02);
    "leather wrap" Grip string::leather_wrap, [Bow], [Hob 1.0, Nobody 0.3], 0, ();
    "palm grip" Grip string::palm_grip, [Bow], [Hob 0.6, Sethar 0.3], 1, (spread 0.96);
    "laced handle" Grip string::laced_handle, [Bow], [Shirakawa 1.0], 0, ();
    "ringed handle" Grip string::ringed_handle, [Bow], [Sethar 1.0], 0, ();
    "rag wrap" Grip string::rag_wrap, [Bow], [Nobody 1.0], 0, ();
    "fleece wrap" Grip string::fleece_wrap, [Bow], [Hob 0.4, Nobody 0.2], 0, ();
    // (an arrow is always there: hence the weight of them)
    "broad arrow" Mag string::broad_arrow, [Bow], [Hob 900.0], 0, ();
    "bodkin arrow" Mag string::bodkin_arrow, [Bow], [Hob 600.0], 0, (damage 1.06, spread 0.95);
    "blunt arrow" Mag string::blunt_arrow, [Bow], [Hob 250.0], 0, (damage 0.86, value 0.9);
    "barbed arrow" Mag string::barbed_arrow, [Bow], [Hob 400.0, Nobody 100.0], 1, (damage 1.08);
    "whistling arrow" Mag string::whistling_arrow, [Bow], [Shirakawa 500.0], 1, (noise 3.0, cool 0.05);
    "swallow arrow" Mag string::swallow_arrow, [Bow], [Shirakawa 600.0], 0, (damage 1.06, spread 1.06);
    "willow arrow" Mag string::willow_arrow, [Bow], [Shirakawa 800.0], 0, (reach 1.06);
    "reed arrow" Mag string::reed_arrow, [Bow], [Sethar 900.0], 0, (pace 0.96);
    "sun arrow" Mag string::sun_arrow, [Bow], [Sethar 500.0], 2, (damage 1.06, cool 0.05);
    "fire arrow" Mag string::fire_arrow, [Bow], [Sethar 300.0, Hob 100.0, Shirakawa 100.0], 1, (damage 1.05, noise 1.4);
    "nail arrow" Mag string::nail_arrow, [Bow], [Nobody 900.0], 0, ();
    "fork arrow" Mag string::fork_arrow, [Bow], [Nobody 500.0], 0, ();
    "bottle arrow" Mag string::bottle_arrow, [Bow], [Nobody 500.0], 0, (damage 1.05);
    "bristle sight" Sight string::bristle_sight, [Bow], [Hob 0.8, Nobody 0.2], 0, (spread 0.9);
    "hoop sight" Sight string::hoop_sight, [Bow], [Hob 0.5, Nobody 0.5], 0, (spread 0.92);
    "bone rest" Sight string::bone_rest, [Bow], [Hob 0.7, Sethar 0.4], 0, (spread 0.94);
    "gilt notch" Sight string::gilt_notch, [Bow], [Shirakawa 1.0], 0, (spread 0.92);
    "wide eye" Sight string::wide_eye, [Bow], [Sethar 1.0], 1, (spread 0.9, cool 0.05);
    "bent nail" Sight string::bent_nail, [Bow], [Nobody 1.0], 0, ();
    "stave quiver" Under string::stave_quiver, [Bow], [Hob 1.0, Shirakawa 0.5, Sethar 0.5, Nobody 0.3], 0, (reload 0.72, weight 1.1);
    "bow weight" Under string::counterweight, [Bow], [Hob 0.5, Sethar 0.5], 1, (spread 0.85, weight 1.12);
    "foot hook" Under string::foot_hook, [Bow], [Hob 0.5, Nobody 0.5], 0, (weight 1.08);
    "horn lantern" Under string::horn_lantern, [Bow], [Hob 0.4, Shirakawa 0.4], 1, (weight 1.08, cool 0.03);
    "line reel" Under string::line_reel, [Bow], [Hob 0.3, Nobody 0.6], 0, (weight 1.1);
    "tied feathers" Charm string::tied_feathers, [Bow Crossbow], [Hob 1.0, Nobody 0.6], 0, (cool 0.02);
    "hare's foot" Charm string::hares_foot, [Bow Crossbow], [Hob 0.8, Wrackham 0.3], 0, (cool 0.02);
    "paper slips" Charm string::paper_slips, [Bow Scatter Rifle], [Shirakawa 1.0], 0, (cool 0.03);
    "two bells" Charm string::two_bells, [Bow Crossbow Scatter Rifle], [Shirakawa 0.8], 0, (cool 0.02, noise 1.05);
    "blue eye" Charm string::blue_eye, [Bow Rifle Flamer Emitter], [Sethar 1.0], 0, (cool 0.03);
    "bottle tops" Charm string::bottle_tops, [Bow], [Nobody 1.0], 0, (cool 0.02);
    // ---- strung: crossbows
    "ash tiller" Frame string::ash_tiller, [Crossbow], [Hob 1.0], 0, ();
    "poacher's tiller" Frame string::poachers_tiller, [Crossbow], [Hob 0.7], 0, (weight 0.9, value 0.8);
    "arcade tiller" Frame string::arcade_tiller, [Crossbow], [Eisenbart 1.0], 1, (cool 0.05, value 1.1);
    "coffin tiller" Frame string::coffin_tiller, [Crossbow], [Eisenbart 0.8], 0, (weight 1.12, spread 0.94);
    "ribbed tiller" Frame string::ribbed_tiller, [Crossbow], [Eisenbart 0.7], 0, ();
    "whaler's tiller" Frame string::whalers_tiller, [Crossbow], [Wrackham 1.0], 0, (weight 1.15, damage 1.05);
    "gaff tiller" Frame string::gaff_tiller, [Crossbow], [Wrackham 0.7], 0, (weight 0.95);
    "salon tiller" Frame string::salon_tiller, [Crossbow], [Verrier 1.0], 0, (weight 0.75, damage 0.9, spread 0.8);
    "cabinet tiller" Frame string::cabinet_tiller, [Crossbow], [Verrier 0.7], 1, (weight 0.85, spread 0.75, noise 0.7);
    "yew prod" Barrel string::yew_prod, [Crossbow], [Hob 1.0], 0, ();
    "bark prod" Barrel string::bark_prod, [Crossbow], [Hob 0.7, Wrackham 0.2], 0, (damage 1.06, weight 1.05);
    "steel prod" Barrel string::steel_prod, [Crossbow], [Hob 0.4, Eisenbart 1.0, Verrier 0.3], 0, (damage 1.1, reload 1.05);
    "vaulted prod" Barrel string::vaulted_prod, [Crossbow], [Eisenbart 0.8], 1, (damage 1.16, reload 1.1, weight 1.1, cool 0.05);
    "double prod" Barrel string::double_prod, [Crossbow], [Eisenbart 0.6], 1, (damage 1.26, reload 1.22, weight 1.2, kick 1.15);
    "jawbone prod" Barrel string::jawbone_prod, [Crossbow], [Wrackham 1.0], 0, (reach 1.08);
    "anchor prod" Barrel string::anchor_prod, [Crossbow], [Wrackham 0.6], 0, (damage 1.12, weight 1.25, cool 0.04);
    "bronze leaves" Barrel string::bronze_leaves, [Crossbow], [Wrackham 0.7], 0, (damage 1.1, weight 1.1);
    "gilt prod" Barrel string::gilt_prod, [Crossbow], [Verrier 1.0], 0, (pace 0.92, reload 0.85);
    "swan prod" Barrel string::swan_prod, [Crossbow], [Verrier 0.6], 2, (pace 0.94, reload 0.88, cool 0.07, value 1.15);
    "iron stirrup" Muzzle string::iron_stirrup, [Crossbow], [Hob 1.0, Wrackham 0.4], 0, (reload 0.92);
    "lancet stirrup" Muzzle string::lancet_stirrup, [Crossbow], [Eisenbart 1.0], 0, (reload 0.9);
    "rope becket" Muzzle string::rope_becket, [Crossbow], [Wrackham 0.8, Hob 0.4], 0, (reload 0.94, value 0.96);
    "harpoon hoop" Muzzle string::harpoon_hoop, [Crossbow], [Wrackham 0.8], 0, (spread 0.92);
    "boar tusks" Muzzle string::boar_tusks, [Crossbow], [Hob 0.5, Eisenbart 0.6], 1, (weight 1.06, cool 0.03);
    "gilt shell" Muzzle string::gilt_shell, [Crossbow], [Verrier 1.0], 0, (cool 0.03);
    "kindling butt" Stock string::kindling_butt, [Crossbow], [Hob 1.0], 0, ();
    "crooked butt" Stock string::crooked_butt, [Crossbow], [Hob 0.8, Wrackham 0.3], 0, (weight 0.95);
    "arcade butt" Stock string::arcade_butt, [Crossbow], [Eisenbart 1.0], 1, (weight 0.94, cool 0.03);
    "vault butt" Stock string::vault_butt, [Crossbow], [Eisenbart 0.8], 0, (weight 1.08, kick 0.9);
    "oar butt" Stock string::oar_butt, [Crossbow], [Wrackham 1.0], 0, ();
    "stave butt" Stock string::stave_butt, [Crossbow], [Wrackham 0.7, Hob 0.3], 0, (kick 0.94);
    "violin butt" Stock string::violin_butt, [Crossbow], [Verrier 1.0], 0, (weight 0.92, cool 0.03);
    "cushioned butt" Stock string::cushioned_butt, [Crossbow], [Verrier 0.8], 0, (weight 0.88, kick 0.85);
    "peg grip" Grip string::peg_grip, [Crossbow], [Hob 1.0], 0, ();
    "studded grip" Grip string::studded_grip, [Crossbow], [Eisenbart 1.0], 0, ();
    "belaying-pin grip" Grip string::pin_grip, [Crossbow], [Wrackham 1.0], 0, ();
    "slipper grip" Grip string::slipper_grip, [Crossbow], [Verrier 1.0], 0, ();
    "square quarrel" Mag string::square_quarrel, [Crossbow], [Hob 900.0, Eisenbart 500.0], 0, ();
    "broad quarrel" Mag string::broad_quarrel, [Crossbow], [Hob 700.0, Eisenbart 300.0], 0, (damage 1.05);
    "steeple quarrel" Mag string::steeple_quarrel, [Crossbow], [Eisenbart 800.0], 0, (damage 1.06, weight 1.03);
    "roped harpoon" Mag string::harpoon, [Crossbow], [Wrackham 900.0], 0, (damage 1.1, reach 0.94, weight 1.05);
    "eel fork" Mag string::eel_fork, [Crossbow], [Wrackham 500.0], 0, (spread 0.94);
    "silk dart" Mag string::silk_dart, [Crossbow], [Verrier 900.0], 0, (spread 0.95);
    "letter bolt" Mag string::letter_bolt, [Crossbow], [Verrier 500.0], 0, (cool 0.04);
    "hole lath" Sight string::hole_lath, [Crossbow], [Hob 1.0], 0, (spread 0.9);
    "lancet sight" Sight string::lancet_sight, [Crossbow], [Eisenbart 1.0], 0, (spread 0.85);
    "hawse sight" Sight string::hawse_sight, [Crossbow], [Wrackham 1.0, Hob 0.3], 0, (spread 0.92);
    "gilt opera glass" Sight string::opera_glass, [Crossbow], [Verrier 1.0], 0, (spread 0.7, cool 0.05);
    "goat's foot" Under string::goats_foot, [Crossbow], [Hob 1.0], 0, (reload 0.8, weight 1.08);
    "windlass" Under string::windlass, [Crossbow], [Eisenbart 1.0], 0, (damage 1.12, reload 1.15, weight 1.15, cool 0.04);
    "cranequin" Under string::cranequin, [Crossbow], [Eisenbart 0.7], 1, (damage 1.08, reload 1.05, weight 1.12, cool 0.04);
    "rope reel" Under string::rope_reel, [Crossbow], [Wrackham 1.0], 0, (weight 1.18, cool 0.05);
    "key winder" Under string::key_winder, [Crossbow], [Verrier 1.0], 0, (reload 0.8, cool 0.03);
    "saw grip" Under string::saw_grip, [Crossbow], [Hob 0.6, Wrackham 0.4], 0, (kick 0.85);
    "bolt rack" Under string::bolt_rack, [Crossbow], [Hob 0.6, Eisenbart 0.4], 0, (reload 0.75, weight 1.06);
    "black ribbon" Charm string::black_ribbon, [Crossbow], [Eisenbart 1.0, Verrier 0.3], 0, (cool 0.02);
    "cork on a line" Charm string::cork_float, [Crossbow], [Wrackham 1.0], 0, (cool 0.02);
    // ---- Shirakawa: matchlocks
    "plain matchlock" Frame string::plain_matchlock, [Scatter Rifle], [Shirakawa 1.0], 0, (load 0.15, damage 1.45, reload 1.6, value 0.8), works Muzzle;
    "dragon matchlock" Frame string::dragon_matchlock, [Scatter Rifle], [Shirakawa 0.6], 2, (load 0.15, damage 1.52, reload 1.6, cool 0.1, value 1.1), works Muzzle;
    "roofed matchlock" Frame string::roofed_matchlock, [Scatter Rifle], [Shirakawa 0.6], 1, (load 0.15, damage 1.45, reload 1.55, weight 1.06, cool 0.05), works Muzzle;
    "coiled matchlock" Frame string::coiled_matchlock, [Scatter Rifle], [Shirakawa 0.8], 0, (load 0.15, damage 1.42, reload 1.5, value 0.75), works Muzzle;
    "eight-sided barrel" Barrel string::eight_sided_barrel, [Scatter Rifle], [Shirakawa 1.0], 0, ();
    "proved barrel" Barrel string::proved_barrel, [Scatter Rifle], [Shirakawa 0.9], 0, (reach 1.05);
    "bamboo barrel" Barrel string::bamboo_barrel, [Scatter Rifle], [Shirakawa 0.6], 0, (cool 0.04);
    "three-mouthed barrel" Barrel string::three_mouthed_barrel, [Scatter Rifle], [Shirakawa 0.4], 1, (load 3.4, damage 0.86, reload 1.8, weight 1.3, spread 1.15, cool 0.06);
    "temple barrel" Barrel string::temple_barrel, [Scatter], [Shirakawa 0.8], 0, (damage 1.16, reach 0.9, weight 1.2, kick 1.15, noise 1.1);
    "wound barrel" Barrel string::wound_barrel, [Scatter Rifle], [Shirakawa 0.5, Sethar 0.4], 2, (spread 0.85, reach 1.1, cool 0.05, value 1.15);
    "poppy mouth" Muzzle string::poppy_mouth, [Scatter Rifle], [Shirakawa 1.0], 0, (kick 0.94);
    "breathing dragon" Muzzle string::dragon_mouth, [Scatter Rifle], [Shirakawa 0.6], 2, (cool 0.1, noise 1.06, value 1.1);
    "chrysanthemum mouth" Muzzle string::chrysanthemum_mouth, [Scatter Rifle], [Shirakawa 0.8], 1, (cool 0.04);
    "temple-bell mouth" Muzzle string::bell_mouth, [Scatter], [Shirakawa 0.8], 0, (spread 1.12, damage 1.05);
    "cheek stock" Stock string::cheek_stock, [Scatter Rifle], [Shirakawa 1.0], 0, (kick 1.05, weight 0.94);
    "wave stock" Stock string::wave_stock, [Scatter Rifle], [Shirakawa 0.7], 1, (weight 0.96, cool 0.04);
    "box stock" Stock string::box_stock, [Scatter Rifle], [Shirakawa 0.6], 1, (reload 0.92);
    "cedar stock" Stock string::cedar_stock, [Scatter Rifle], [Shirakawa 0.7], 0, (value 0.85);
    "sword grip" Grip string::sword_grip, [Scatter Rifle], [Shirakawa 1.0], 0, ();
    "gull grip" Grip string::gull_grip, [Scatter Rifle], [Shirakawa 0.8], 0, ();
    "bamboo-knuckle grip" Grip string::knuckle_grip, [Scatter Rifle], [Shirakawa 0.5], 0, ();
    "hemp grip" Grip string::hemp_grip, [Scatter Rifle], [Shirakawa 0.6], 0, ();
    "match coil" Mag string::match_coil, [Scatter Rifle], [Shirakawa 1.0], 0, ();
    "powder gourd" Mag string::powder_gourd, [Scatter Rifle], [Shirakawa 0.8], 0, (reload 0.94);
    "shot tubes" Mag string::shot_tubes, [Scatter Rifle], [Shirakawa 0.8], 0, (reload 0.85);
    "block sights" Sight string::block_sights, [Scatter Rifle], [Shirakawa 1.0], 0, (spread 0.94);
    "gilt fan sight" Sight string::fan_sight, [Scatter Rifle], [Shirakawa 0.8], 1, (spread 0.9, cool 0.03);
    "pagoda sight" Sight string::pagoda_sight, [Scatter Rifle], [Shirakawa 0.6], 1, (spread 0.86, cool 0.04);
    "full stocking" Under string::full_stocking, [Scatter Rifle], [Shirakawa 1.0], 0, (weight 1.05);
    "half stocking" Under string::half_stocking, [Scatter Rifle], [Shirakawa 0.8], 0, ();
    "cross spear" Under string::cross_spear, [Scatter Rifle], [Shirakawa 0.6], 1, (weight 1.1, cool 0.06);
    "bamboo rest" Under string::bamboo_rest, [Scatter Rifle], [Shirakawa 0.5], 0, (spread 0.8, weight 1.08);
    // ---- the House of Sethar: a slender gun, a jar of naphtha, a disc
    "ram lock" Frame string::ram_lock, [Rifle], [Sethar 1.0], 0, (load 0.15, damage 1.45, reload 1.5), works Muzzle;
    "sun-wheel lock" Frame string::sun_wheel_lock, [Rifle], [Sethar 0.7], 1, (load 0.15, damage 1.5, reload 1.45, cool 0.07, value 1.1), works Muzzle;
    "desert bolt" Frame string::desert_bolt, [Rifle], [Sethar 0.8], 1, ();
    "caravan barrel" Barrel string::caravan_barrel, [Rifle], [Sethar 1.0], 0, (reach 1.15, spread 0.94);
    "papyrus barrel" Barrel string::papyrus_barrel, [Rifle], [Sethar 0.7], 0, (cool 0.04);
    "obelisk barrel" Barrel string::obelisk_barrel, [Rifle], [Sethar 0.7], 1, (weight 1.1, kick 0.9, cool 0.05);
    "ringed mouth" Muzzle string::ringed_mouth, [Rifle Flamer], [Sethar 1.0], 0, ();
    "papyrus mouth" Muzzle string::papyrus_mouth, [Rifle Flamer], [Sethar 0.8], 0, (noise 1.05, cool 0.03);
    "cobra mouth" Muzzle string::cobra_mouth, [Rifle Flamer], [Sethar 0.7], 1, (cool 0.08);
    "sun mouth" Muzzle string::sun_mouth, [Rifle Flamer], [Sethar 0.8], 1, (cool 0.06);
    "lion mouth" Muzzle string::lion_mouth, [Flamer], [Sethar 0.8], 1, (cool 0.08, weight 1.04);
    "fishtail butt" Stock string::fishtail_butt, [Rifle], [Sethar 1.0], 0, (cool 0.03);
    "camel butt" Stock string::camel_butt, [Rifle], [Sethar 0.8], 0, (kick 0.94);
    "reed butt" Stock string::reed_butt, [Rifle], [Sethar 0.6], 0, (weight 0.9, value 0.85);
    "serpent butt" Stock string::serpent_butt, [Rifle], [Sethar 0.5], 2, (weight 0.94, cool 0.07);
    "beaded grip" Grip string::beaded_grip, [Rifle Flamer Emitter], [Sethar 1.0], 0, ();
    "plaited grip" Grip string::plaited_grip, [Rifle Flamer Emitter], [Sethar 0.8], 0, ();
    "column grip" Grip string::column_grip, [Rifle Flamer Emitter], [Sethar 0.6], 0, ();
    "gazelle horn" Mag string::gazelle_horn, [Rifle], [Sethar 1.0], 0, (reload 0.92);
    "beaded pouch" Mag string::beaded_pouch, [Rifle], [Sethar 0.8], 0, (reload 0.9);
    "horned sight" Sight string::horned_sight, [Rifle], [Sethar 1.0], 0, (spread 0.9, cool 0.03);
    "feather sight" Sight string::feather_sight, [Rifle], [Sethar 0.8], 0, (spread 0.92);
    "inlaid stocking" Under string::inlaid_stocking, [Rifle], [Sethar 1.0], 0, (cool 0.04, value 1.08);
    "horned rest" Under string::horned_rest, [Rifle], [Sethar 0.7], 0, (spread 0.78, weight 1.06);
    "moon blade" Under string::moon_blade, [Rifle], [Sethar 0.7], 1, (weight 1.08, cool 0.05);
    "naphtha pump" Frame string::naphtha_pump, [Flamer], [Sethar 1.0], 0, ();
    "lens yoke" Frame string::lens_yoke, [Flamer], [Sethar 0.7], 1, (damage 1.1, reach 1.08, cool 0.06);
    "wall brazier" Frame string::wall_brazier, [Flamer], [Sethar 0.7], 0, (damage 1.06, reach 0.94, weight 1.1, value 0.8);
    "long spout" Barrel string::long_spout, [Flamer], [Sethar 1.0], 0, (reach 1.12);
    "twin spouts" Barrel string::twin_spouts, [Flamer], [Sethar 0.6], 0, (damage 1.16, load 0.85, spread 1.3);
    "lamp spout" Barrel string::lamp_spout, [Flamer], [Sethar 0.8], 0, (cool 0.04);
    "naphtha jar" Mag string::naphtha_jar, [Flamer], [Sethar 1.0], 0, ();
    "bronze flask" Mag string::bronze_flask, [Flamer], [Sethar 0.8], 0, (load 1.12);
    "goatskin" Mag string::goatskin, [Flamer], [Sethar 0.6], 0, (load 1.2, reload 1.15, value 0.9);
    "feathered tail" Stock string::feathered_tail, [Flamer Emitter], [Sethar 1.0], 1, (cool 0.08);
    "broken ankh" Stock string::broken_ankh, [Flamer Emitter], [Sethar 0.8], 0, (kick 0.94);
    "arched handle" Sight string::arched_handle, [Flamer Emitter], [Sethar 1.0], 0, (spread 0.92);
    "sundial" Sight string::sundial, [Flamer Emitter], [Sethar 0.6], 0, (cool 0.03);
    "reed foregrip" Under string::reed_foregrip, [Flamer], [Sethar 1.0], 0, (spread 0.92);
    "pilot lamp" Under string::pilot_lamp, [Flamer], [Sethar 0.8], 0, (cool 0.03);
    "sun barge" Frame string::sun_barge, [Emitter], [Sethar 1.0], 1, (cool 0.08);
    "carried ark" Frame string::carried_ark, [Emitter], [Sethar 0.6], 2, (load 1.2, weight 1.15, cool 0.1);
    "short sceptre" Frame string::short_sceptre, [Emitter], [Sethar 0.8], 0, (weight 0.85);
    "noonday disc" Barrel string::sun_disc, [Emitter], [Sethar 1.0], 0, ();
    "stepped disc" Barrel string::stepped_disc, [Emitter], [Sethar 0.8], 0, (damage 1.06);
    "winged disc" Barrel string::winged_disc, [Emitter], [Sethar 0.6], 2, (cool 0.1, value 1.15);
    "mirror petals" Barrel string::mirror_petals, [Emitter], [Sethar 0.7], 1, (reach 1.15, spread 0.8);
    "burning glass" Muzzle string::burning_glass, [Emitter], [Sethar 1.0], 0, (spread 0.8, reach 1.08);
    "gnomon" Muzzle string::gnomon, [Emitter], [Sethar 0.7], 0, (damage 1.05);
    "noon jar" Mag string::noon_jar, [Emitter], [Sethar 1.0], 0, ();
    "amber block" Mag string::amber_block, [Emitter], [Sethar 0.8], 0, (load 1.1);
    "beetle cell" Mag string::beetle_cell, [Emitter], [Sethar 0.7], 1, (cool 0.04, reload 0.92);
    // ---- more for the bows
    "deerskin grip" Grip string::deerskin_grip, [Bow], [Shirakawa 0.8], 0, ();
    "cane grip" Grip string::cane_grip, [Bow], [Shirakawa 0.7], 0, ();
    "linen wrap" Grip string::linen_wrap, [Bow], [Sethar 0.8], 0, ();
    "bead on a thread" Sight string::thread_bead, [Bow], [Shirakawa 0.8], 0, (spread 0.88);
    "leaf rest" Sight string::leaf_rest, [Bow], [Shirakawa 0.7], 0, (spread 0.95);
    "little hawk" Sight string::little_hawk, [Bow], [Sethar 0.7], 1, (spread 0.9, cool 0.05);
    "crossed horns" Sight string::crossed_horns, [Bow], [Sethar 0.7, Hob 0.2], 0, (spread 0.94);
    "silk streamers" Under string::silk_streamers, [Bow], [Shirakawa 0.8], 0, (cool 0.04, spread 0.95);
    "war fan" Under string::war_fan, [Bow], [Shirakawa 0.5], 1, (weight 1.06, cool 0.05);
    "scroll case" Under string::scroll_case, [Bow], [Sethar 0.8], 0, (reload 0.72, weight 1.1);
    "red tassel" Charm string::red_tassel, [Bow Scatter Rifle], [Shirakawa 1.0], 0, (cool 0.03);
    "bead net" Charm string::bead_net, [Bow Rifle Flamer Emitter], [Sethar 0.9], 0, (cool 0.03);
    "little scales" Charm string::little_scales, [Bow Rifle Flamer Emitter], [Sethar 0.7], 1, (cool 0.03);
    "ribbon from the fair" Charm string::fair_ribbon, [Bow Crossbow], [Hob 0.8], 0, (cool 0.02);
    // ---- more for the crossbows
    "gatepost tiller" Frame string::gatepost_tiller, [Crossbow], [Hob 0.6], 0, (weight 1.18, value 0.75);
    "swivel tiller" Frame string::swivel_tiller, [Crossbow], [Wrackham 0.7], 0, (weight 1.12, spread 0.94);
    "spinet tiller" Frame string::spinet_tiller, [Crossbow], [Verrier 0.6], 1, (weight 0.85, spread 0.85, cool 0.05);
    "gilt lily" Muzzle string::gilt_lily, [Crossbow], [Verrier 0.8], 0, (cool 0.04);
    "smiling mask" Muzzle string::smiling_mask, [Crossbow], [Verrier 0.6], 1, (cool 0.06);
    "gargoyle" Muzzle string::gargoyle, [Crossbow], [Eisenbart 0.7], 1, (cool 0.06, weight 1.04);
    "buttress butt" Stock string::buttress_butt, [Crossbow], [Eisenbart 0.8], 0, (weight 0.95);
    "carved butt" Stock string::carved_butt, [Crossbow], [Verrier 0.8], 0, (cool 0.03);
    "spade grip" Grip string::spade_grip, [Crossbow], [Hob 0.7], 0, ();
    "hayrope grip" Grip string::hayrope_grip, [Crossbow], [Hob 0.8], 0, (value 0.95);
    "hilted grip" Grip string::hilted_grip, [Crossbow], [Eisenbart 0.7], 1, (cool 0.03);
    "slab grip" Grip string::slab_grip, [Crossbow], [Eisenbart 0.8], 0, ();
    "shagreen grip" Grip string::shagreen_grip, [Crossbow], [Wrackham 0.8], 0, (kick 0.95);
    "cutlass grip" Grip string::cutlass_grip, [Crossbow], [Wrackham 0.6], 0, (weight 1.05, cool 0.03);
    "monogrammed grip" Grip string::pearl_grip, [Crossbow], [Verrier 0.7], 1, (cool 0.03, value 1.06);
    "garter grip" Grip string::garter_grip, [Crossbow], [Verrier 0.6], 0, (cool 0.03);
    "rabbit bolt" Mag string::rabbit_bolt, [Crossbow], [Hob 400.0], 0, (damage 0.9, value 0.95);
    "grapnel bolt" Mag string::grapnel, [Crossbow], [Wrackham 400.0], 0, (damage 1.06, reach 0.92, weight 1.05);
    "crystal bolt" Mag string::crystal_bolt, [Crossbow], [Verrier 400.0], 1, (damage 1.06, cool 0.04, value 1.05);
    "lucky horseshoe" Sight string::horseshoe_sight, [Crossbow], [Hob 0.7], 0, (spread 0.92);
    "keyhole sight" Sight string::keyhole_sight, [Crossbow], [Eisenbart 0.8], 0, (spread 0.88);
    "weathercock sight" Sight string::weathercock_sight, [Crossbow], [Eisenbart 0.5, Hob 0.2], 0, (spread 0.88, cool 0.03);
    "compass sight" Sight string::compass_sight, [Crossbow], [Wrackham 0.7], 0, (spread 0.92, cool 0.03);
    "captain's spyglass" Sight string::spyglass, [Crossbow], [Wrackham 0.6], 1, (spread 0.7, cool 0.05);
    "hand mirror" Sight string::hand_mirror, [Crossbow], [Verrier 0.6], 0, (spread 0.92, cool 0.04);
    "rosebud sight" Sight string::rosebud_sight, [Crossbow], [Verrier 0.8], 0, (spread 0.88, cool 0.02);
    "turned foregrip" Under string::turned_foregrip, [Crossbow], [Verrier 0.8], 0, (kick 0.85);
    "card drawer" Under string::card_drawer, [Crossbow], [Verrier 0.5], 0, (cool 0.03);
    "lashed boat-hook" Under string::boat_hook, [Crossbow], [Wrackham 0.6], 0, (weight 1.08);
    "lead seal" Charm string::lead_seal, [Crossbow], [Eisenbart 0.8], 0, (cool 0.02);
    "three shells" Charm string::three_shells, [Crossbow], [Wrackham 0.8], 0, (cool 0.02);
    // ---- more for the House of Sethar
    "linen roll" Mag string::linen_roll, [Rifle], [Sethar 0.8], 0, (reload 0.88);
    "hawk sight" Sight string::hawk_sight, [Rifle], [Sethar 0.7], 1, (spread 0.88, cool 0.05);
    "stalked eyes" Sight string::stalked_eyes, [Flamer Emitter], [Sethar 0.7], 1, (cool 0.05);
    "lion's tail" Stock string::lions_tail, [Flamer Emitter], [Sethar 0.7], 0, (cool 0.03);
    "giving hands" Muzzle string::giving_hands, [Emitter], [Sethar 0.7], 1, (cool 0.08);
    "bead fringe" Under string::bead_fringe, [Flamer Emitter], [Sethar 0.7], 0, (cool 0.03);
    "palm foregrip" Under string::palm_foregrip, [Emitter], [Sethar 1.0], 0, (spread 0.9);
    "silk bow" Charm string::silk_bow, [Crossbow], [Verrier 1.0], 0, (cool 0.03);
    "calling card" Charm string::calling_card, [Crossbow], [Verrier 0.8], 0, (cool 0.02);
    "house number" Charm string::house_number, [Bow], [Nobody 0.7], 0, (cool 0.02);
    "spare jar" Under string::spare_jar, [Flamer Emitter], [Sethar 0.7], 0, (reload 0.8, weight 1.05);
    // ---- the great works: of somebody, and to order
    "handle bound for one" Frame great::bound_handle, [Whip], [Works 1.0], 0, ();
    "ball of a shoulder" Stock great::shoulder_ball, [Whip], [Works 1.0], 0, ();
    "fourteen bones" Barrel great::backbone, [Whip], [Works 1.0], 0, (reach 1.158);
    "fourteen great bones" Barrel great::great_backbone, [Whip], [Works 1.0], 0, (damage 1.375, pace 1.263, reach 1.158, weight 2.4);
    "forearm" Frame great::forearm, [Pistol], [Works 1.0], 0, (weight 1.4);
    "forearm that breaks at the elbow" Frame great::forearm, [Revolver], [Works 1.0], 0, (weight 1.3), works TopBreak;
    "forearm of somebody built to lift" Frame great::forearm, [Shotgun], [Works 1.0], 0, (weight 1.5);
    "whole arm, palm up" Frame great::whole_arm, [Long], [Works 1.0], 0, (weight 1.1);
    "eye under a hood" Sight great::nothing_more, [Pistol Revolver Shotgun], [Works 1.0], 0, ();
    "eye in a tube of brass" Sight great::nothing_more, [Long], [Works 1.0], 0, ();
    "cup of china" Muzzle great::nothing_more, [Pistol], [Works 1.0], 0, (noise 0.5);
    "cartridges in her hand" Mag great::nothing_more, [Pistol], [Works 1.0], 0, ();
}
