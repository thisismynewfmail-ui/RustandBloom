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
    "cinder receiver" Frame cinder::receiver, [Rifle Carbine Long], [Cinderlock 1.0], 0, (weight 1.05);
    "ringed barrel" Barrel cinder::ringed, [Rifle Carbine Long Shotgun Smg], [Cinderlock 1.0], 0, (noise 1.05, cool 0.06);
    "caged muzzle" Muzzle cinder::caged, [Rifle Carbine Long Smg Pistol], [Cinderlock 1.0], 0, (kick 0.85);
    "sleeved stock" Stock cinder::sleeved_stock, [Rifle Carbine Long Shotgun Scatter], [Cinderlock 1.0, Hob 0.6, Verrier 0.3], 0, (reload 0.92);
    "raked grip" Grip cinder::raked_grip, [Rifle Carbine Long Shotgun Smg Pistol], [Cinderlock 1.0, Union 0.6], 0, ();
    "ribbed magazine" Mag cinder::ribbed_mag, [Rifle Carbine Long Smg], [Cinderlock 1.0, Union 0.7], 0, ();
    "telescope" Sight cinder::telescope, [Rifle Carbine Long], [Cinderlock 0.6, Union 0.4, Eisenbart 0.6], 1, (spread 0.7, cool 0.08, value 1.2);
    "capped fore-end and blade" Under cinder::capped_blade, [Rifle Carbine Long Shotgun], [Cinderlock 0.8], 1, (cool 0.08, weight 1.08);
    // ---- gutterwork
    "lump receiver" Frame gutter::lump, [Pistol Smg], [Gutter 1.0], 0, ();
    "gutter barrel" Barrel gutter::pipe, [Pistol Smg Carbine], [Gutter 1.0], 0, ();
    "fat silencer" Muzzle gutter::silencer, [Pistol Smg Carbine Rifle], [Gutter 0.6, Quietline 0.4], 0, (noise 0.4, reach 0.92);
    "gutter grip" Grip gutter::strapped_grip, [Pistol Smg Carbine Shotgun], [Gutter 1.0], 0, ();
    "ladder rail" Sight gutter::ladder_rail, [Pistol Smg Carbine], [Gutter 1.0], 0, ();
    "slip of wood" Under gutter::slip, [Pistol Smg], [Gutter 0.8], 0, ();
}
