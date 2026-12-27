//! Weapons that people tell each other about: made once, always the same, and none of them quite
//! like anything else. The pictures the whole armoury was modelled on are among them.

use crate::class::Class;
use crate::load::Load;
use crate::maker::Maker;
use crate::parts::Mods;
use crate::quirk::Trick;

pub struct Story {
    pub name: &'static str,
    pub maker: Maker,
    pub class: Class,
    /// 5 for the ones there is only a handful of; less for a maker's well-known models
    pub grade: u8,
    pub parts: &'static [&'static str],
    pub finish: &'static str,
    pub load: Load,
    pub quirks: &'static [&'static str],
    pub does: Option<Trick>,
    pub mods: Mods,
    /// what is said of it
    pub line: &'static str,
    /// so that the paint falls as it does in the picture; 0 for any
    pub seed: u32,
}

/// (Saved by place: add at the end.)
pub static STORIES: &[Story] = &[
    Story { name: "The Long Argument", maker: Maker::Cinderlock, class: Class::Rifle, grade: 5, parts: &["cinder receiver", "ringed barrel", "caged muzzle", "sleeved stock", "raked grip", "ribbed magazine", "telescope", "capped fore-end and blade"], finish: "red brass", load: Load::Plain, quirks: &["Patient"], does: None, mods: Mods::ONE, line: "Settled every one of them.", seed: 7 },
    Story { name: "Whisper", maker: Maker::Gutter, class: Class::Pistol, grade: 5, parts: &["lump receiver", "gutter barrel", "fat silencer", "gutter grip", "ladder rail", "slip of wood"], finish: "black iron", load: Load::Plain, quirks: &["Hushed"], does: None, mods: Mods::ONE, line: "They did not hear it either.", seed: 7 },
];
