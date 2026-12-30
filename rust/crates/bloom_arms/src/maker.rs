//! Whose work it is. Every people has a workshop or two of its own; and then there are those who are
//! not a people.
//!
//! And there is one that makes nothing for a shelf: what comes out of the great works has been somebody, and is made of that somebody, to order. Nobody ever finds such a piece among those
//! that are made up by chance, so it stands outside of [`Maker::ALL`].

use crate::class::{Class, Era};
use serde::{Deserialize, Serialize};

macro_rules! makers {
    ($($(#[$doc:meta])* $id:ident $name:literal $of:literal $people:expr, $era:ident, $line:literal, $gift:literal;)*) => {
        /// (Saved by name.)
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Maker { $($(#[$doc])* $id),* }
        impl Maker {
            /// all of them, and the last is the one that makes nothing by chance
            pub const EVERY: &'static [Maker] = &[$(Maker::$id),*];
            /// those that anybody might have something from
            pub const ALL: &'static [Maker] = Maker::EVERY.split_at(16).0;
            /// as it is stamped on the frame
            pub fn name(self) -> &'static str { match self { $(Maker::$id => $name),* } }
            /// "a pistol out of the Cinderlock works"
            pub fn of(self) -> &'static str { match self { $(Maker::$id => $of),* } }
            /// which of the peoples it belongs to, if to any (`civ::style`)
            pub fn people(self) -> Option<u8> { match self { $(Maker::$id => $people),* } }
            pub fn era(self) -> Era { match self { $(Maker::$id => Era::$era),* } }
            /// what they say of themselves, or others do
            pub fn line(self) -> &'static str { match self { $(Maker::$id => $line),* } }
            /// what all of their work has in common, in a few words for whoever is choosing
            pub fn gift(self) -> &'static str { match self { $(Maker::$id => $gift),* } }
        }
    };
}

makers! {
    /// the smithy at the end of the lane
    Hob "Hob & Daughters" "from Hob & Daughters" Some(0), Old, "Mends itself, if you talk to it.", "never quite breaks";
    /// gilt, walnut, and a case lined with velvet
    Verrier "Maison Verrier" "by Maison Verrier" Some(1), Common, "One apologises first.", "the first shot goes exactly where it is meant";
    /// what the police have, and what the war left over
    Union "Union Arms" "made by Union Arms" Some(2), Common, "Forty million served.", "goes on working";
    /// for the handbag and the glove box
    Quietline "Quietline" "from Quietline" Some(2), Modern, "Nobody needs to know.", "out in a moment, and hard to spot";
    /// coils, prongs and warning labels
    Raijin "Raijin Heavy Electric" "by Raijin Heavy Electric" Some(3), Coil, "Do not touch the front.", "hits harder the longer it is held";
    /// black steel for black days
    Eisenbart "Eisenbart & Söhne" "by Eisenbart & Söhne" Some(4), Common, "Aus gutem Grund.", "knocks people down";
    /// folded, lacquered, and older than the shop
    Shirakawa "Shirakawa" "from the forge at Shirakawa" Some(5), Old, "It has been drawn four times.", "cuts keep bleeding";
    /// red brass, black iron and steam
    Cinderlock "Cinderlock Works" "out of the Cinderlock works" Some(6), Common, "If it is not hot, it is not finished.", "the faster it goes the hotter it gets, and the hotter the harder";
    /// for decks, in weather
    Wrackham "Wrackham & Gannet" "by Wrackham & Gannet" Some(7), Old, "Dry powder extra.", "more barrels than anybody needs";
    /// the sun, taken indoors
    Sethar "House of Sethar" "of the House of Sethar" Some(8), Old, "Noon, whenever it is wanted.", "burns, and burns worse by daylight";
    /// pipes, heat and optimism
    Gutter "gutterwork" "of gutterwork" None, Plain, "It went off. That is all I ask.", "jams, and does something unexpected instead";
    /// copper that has been in the ground
    Tarnish "Tarnish" "by whoever signs as Tarnish" None, Common, "Second hand. Never fired, hardly.", "quick, cheap, and no two alike";
    /// out of the crater
    Visitor "the Visitors" "that fell with the star" None, Star, "(it hums when nobody is looking)", "nobody knows what it runs on";
    /// for handling stock
    Husbandry "the Husbandry" "of the Husbandry's" None, Husk, "HEAD 1 OF 1. TAG. HOLD.", "hurts less than it stops";
    /// black stone, from before anybody
    Elder "the ones before" "from before anybody" None, Star, "(it is heavier when one is afraid)", "breaks what is not there";
    /// whatever was lying about
    Nobody "nobody in particular" "made by nobody in particular" None, Plain, "It was a fence.", "costs nothing";
    /// out of somebody, to order (`parts/great.rs`)
    Works "the great works" "out of the great works" None, Common, "Give me your hand.", "has been somebody";
}

impl Maker {
    /// Whose weapons a people carries, and how readily: their own first.
    pub fn of_people(culture: u8) -> &'static [(Maker, f32)] {
        use Maker::*;
        match culture {
            0 => &[(Hob, 1.0), (Wrackham, 0.12), (Union, 0.06), (Tarnish, 0.05)],
            1 => &[(Verrier, 1.0), (Eisenbart, 0.12), (Hob, 0.08)],
            2 => &[(Union, 1.0), (Quietline, 0.8), (Raijin, 0.08), (Tarnish, 0.10)],
            3 => &[(Raijin, 1.0), (Quietline, 0.22), (Shirakawa, 0.16), (Tarnish, 0.10)],
            4 => &[(Eisenbart, 1.0), (Verrier, 0.10), (Cinderlock, 0.08)],
            5 => &[(Shirakawa, 1.0), (Hob, 0.05), (Raijin, 0.04)],
            6 => &[(Cinderlock, 1.0), (Eisenbart, 0.10), (Union, 0.08), (Gutter, 0.06)],
            7 => &[(Wrackham, 1.0), (Hob, 0.12), (Tarnish, 0.12), (Verrier, 0.05)],
            8 => &[(Sethar, 1.0), (Wrackham, 0.08), (Verrier, 0.05)],
            9 => &[(Husbandry, 1.0)],
            // whoever was here before all of them, and in a few places still is
            11 => &[(Elder, 1.0)],
            _ => &[(Gutter, 1.0), (Tarnish, 0.7), (Nobody, 0.5)],
        }
    }

    /// What they make, and how much of it: nought is never.
    pub fn makes(self) -> &'static [(Class, f32)] {
        use Class::*;
        match self {
            Maker::Hob => &[(Scatter, 1.0), (Shotgun, 0.5), (Rifle, 0.25), (Bow, 0.6), (Crossbow, 0.35), (Knife, 0.8), (Cleaver, 0.5), (Hatchet, 0.7), (Bill, 0.8), (Spear, 0.5), (Sword, 0.25), (Mace, 0.2), (Cudgel, 0.8), (Sledge, 0.3), (Whip, 0.3), (Stick, 0.4)],
            Maker::Verrier => &[(Pistol, 0.6), (Revolver, 1.0), (Shotgun, 0.8), (Rifle, 0.6), (Long, 0.3), (Sword, 1.0), (Knife, 0.5), (Scatter, 0.15), (Crossbow, 0.1), (Scalpel, 0.04)],
            Maker::Union => &[(Pistol, 1.0), (Revolver, 0.6), (Smg, 0.8), (Carbine, 1.0), (Rifle, 0.8), (Long, 0.4), (Shotgun, 0.8), (Rotary, 0.08), (Thumper, 0.12), (Baton, 0.4), (Knife, 0.5), (Stick, 0.3), (Flamer, 0.05), (Hatchet, 0.08), (Scalpel, 0.05)],
            Maker::Quietline => &[(Pistol, 1.0), (Smg, 0.9), (Carbine, 0.6), (Shotgun, 0.35), (Knife, 0.4), (Baton, 0.5), (Long, 0.12)],
            Maker::Raijin => &[(Pistol, 0.9), (Smg, 0.8), (Carbine, 0.8), (Long, 0.3), (Arc, 0.5), (Ray, 0.12), (Rail, 0.08), (Baton, 1.0), (Stick, 0.5), (Curved, 0.35), (Knife, 0.3), (Emitter, 0.05)],
            Maker::Eisenbart => &[(Pistol, 0.4), (Revolver, 0.6), (Rifle, 0.7), (Long, 0.4), (Crossbow, 1.0), (Sword, 1.0), (Great, 1.0), (Mace, 0.9), (Bill, 0.5), (Spear, 0.5), (Knife, 0.5), (Thumper, 0.1), (Whip, 0.15)],
            Maker::Shirakawa => &[(Curved, 1.0), (Bow, 1.0), (Spear, 0.9), (Knife, 0.6), (Scatter, 0.2), (Rifle, 0.2), (Bill, 0.4), (Great, 0.15)],
            Maker::Cinderlock => &[(Shotgun, 1.0), (Rifle, 0.9), (Revolver, 0.5), (Rotary, 0.5), (Thumper, 0.5), (Flamer, 0.4), (Mace, 0.6), (Sledge, 0.9), (Hatchet, 0.6), (Carbine, 0.2), (Arc, 0.12), (Knife, 0.3), (Stick, 0.4), (Cleaver, 0.12)],
            Maker::Wrackham => &[(Scatter, 0.9), (Revolver, 0.6), (Pistol, 0.4), (Shotgun, 0.7), (Rifle, 0.3), (Sword, 1.0), (Spear, 0.7), (Hatchet, 0.6), (Knife, 0.7), (Whip, 0.3), (Crossbow, 0.3), (Bill, 0.2), (Cudgel, 0.2)],
            Maker::Sethar => &[(Sword, 1.0), (Spear, 1.0), (Bow, 0.9), (Mace, 0.7), (Knife, 0.7), (Whip, 0.6), (Flamer, 0.2), (Emitter, 0.1), (Rifle, 0.2), (Bill, 0.2)],
            Maker::Gutter => &[(Pistol, 1.0), (Shotgun, 0.7), (Smg, 0.7), (Carbine, 0.5), (Rifle, 0.4), (Spear, 0.9), (Mace, 0.6), (Hatchet, 0.6), (Knife, 0.7), (Cleaver, 0.4), (Flamer, 0.25), (Thumper, 0.2), (Rotary, 0.08), (Whip, 0.3), (Stick, 0.4), (Board, 0.4), (Arc, 0.1)],
            Maker::Tarnish => &[(Pistol, 1.0), (Revolver, 0.7), (Smg, 0.9), (Shotgun, 0.8), (Carbine, 0.7), (Rifle, 0.5), (Rotary, 0.05), (Knife, 0.4), (Thumper, 0.12), (Scalpel, 0.06)],
            Maker::Visitor => &[(Ray, 1.0), (Rail, 0.6), (Long, 0.6), (Curved, 0.15), (Spear, 0.2), (Emitter, 0.2), (Arc, 0.2), (Baton, 0.1)],
            Maker::Husbandry => &[(Prod, 1.0), (Emitter, 0.6), (Arc, 0.3), (Baton, 0.3), (Knife, 0.3), (Whip, 0.2), (Bill, 0.2), (Rotary, 0.05)],
            Maker::Elder => &[(Great, 1.0), (Mace, 0.8), (Spear, 0.8), (Sword, 0.8), (Emitter, 0.4), (Knife, 0.4)],
            // (to order, and by hand: never by chance)
            Maker::Works => &[],
            Maker::Nobody => &[(Board, 1.0), (Cudgel, 1.0), (Knife, 0.4), (Spear, 0.4), (Bow, 0.2), (Hatchet, 0.2), (Mace, 0.2), (Whip, 0.2)],
        }
    }
    pub fn can_make(self, c: Class) -> bool {
        self.makes().iter().any(|m| m.0 == c)
    }
}
