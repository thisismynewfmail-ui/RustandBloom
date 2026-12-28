//! The crew of a plant: ten of them, one of each to a yard, of models that nobody can buy.
//!
//! No works ever put them in a window. They were made up out of what was there, by those who worked there before them, for one thing each, and
//! then they stayed on for sixty years with nobody coming down to look; and they have found out what they like. They are as awake as anybody. Each of them is good at
//! what they do, has a name, tells the same two jokes, and is tired of the others. What they are fond of is the moment at which somebody understands.
//!
//! This is the list. Each of them is drawn in a file of their own (`crew/`), with the outline they are built over; what they say is in `life/gloat.rs`, and what they do all day in
//! `life/mill/hands.rs`. Nine of them stand at the end of the labour robots' list and one, who has no legs, at the end of the service machines'.

use super::book::*;
use super::{labor, misc};
use crate::life::person::Role;

pub mod bodkin;
pub mod clinker;
pub mod deacon;
pub mod ditto;
pub mod forty;
pub mod lamprey;
pub mod pestle;
pub mod rake;
pub mod snips;
pub mod hob;

const PAINT: Paint = Paint { shell: 0x3A3634, second: 0x6A5A4A, trim: 0xB8A888, joint: 0x8A8680, rubber: 0x1C1A1A, glow: 0xFF8A34, livery: Livery::Plain, badge: Badge::None };
const CAN: Can = Can { speed: 0.90, lift: 5.0, deft: 0.70, hit: 3.6, guard: 0.80, sight: 1.2, hearing: 1.2 };
/// What they have in common. It takes a good deal of patience.
const LIKES_IT: Mind = Mind { open: 0.60, consc: 0.80, extra: 0.55, agree: 0.08, neuro: 0.08, novelty: 0.50, aggro: 0.78, empathy: 0.05, self_control: 0.66, bond: 0.20, learn: 0.55, passion: 0.72, stray: 0.16 };
/// So seldom does anybody come across one who was not looking for them.
const NEVER: f32 = 0.0001;

macro_rules! hand {
    ($id:literal $name:literal $price:literal $gear:ident $voice:ident $blurb:literal [$($tag:literal)*] [$($job:ident)*] Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($n:tt)* } $art:ident $m:ident $of:ident) => {
        Model {
            id: $id, name: $name, maker: "nobody", blurb: $blurb, build: Build { mould: Some(&$of::MOULD), $($b)* ..HIM }, paint: Paint { $($p)* ..PAINT }, can: Can { $($c)* ..CAN }, mind: Mind { $($n)* ..LIKES_IT },
            tags: &["cruel", $($tag),*], jobs: &[$(Role::$job),*], homes: &[], price: $price, common: NEVER, gear: Gear::$gear, arms: true, voice: Voice::$voice,
            art: Art::$art({ static A: $m::Art = $m::Art { part: $of::part, paint: $of::paint, face: $of::face }; &A }),
        }
    };
}

pub(super) const LEGS: [Model; 9] = [
    hand!("hob" "Hob" 9000.0 Legs He "It was the stove of the canteen before the canteen was wanted for something else. They have never let it go out since, and it has never been told that it may not talk to the food."
        ["warm" "patient" "talkative"] [Labourer Smith Engineer]
        Build { tall: 238.0, neck: 0.5, kilos: 720.0, } Paint { shell: 0x3A3938, second: 0x5A3626, trim: 0xC8A060, glow: 0xFF6A1C, }
        Can { speed: 0.62, lift: 7.0, deft: 0.45, hit: 5.0, } Mind { extra: 0.80, agree: 0.34, passion: 0.85, bond: 0.40, } Labor labor hob),
    hand!("snips" "Snips" 6200.0 Legs She "Cut the uniforms for a hotel once. There are fewer guests now, and she has them all to herself."
        ["talkative" "nosy" "vain"] [Mechanic Tailor Labourer]
        Build { tall: 214.0, neck: 5.2, kilos: 118.0, } Paint { shell: 0xA8A49A, second: 0x4A4644, trim: 0xB83A34, joint: 0xB2B6BE, glow: 0xE8F0FF, }
        Can { speed: 1.15, lift: 1.6, deft: 1.70, hit: 2.6, } Mind { extra: 0.92, novelty: 0.76, neuro: 0.24, } Labor labor snips),
    hand!("forty" "Forty" 5400.0 Legs It "Keeps count. It has been asked what of, and said that that was not on the form."
        ["exact" "deadpan" "reserved"] [Labourer Porter Mechanic]
        Build { tall: 226.0, neck: 3.4, kilos: 240.0, } Paint { shell: 0x474A48, second: 0x2A2624, trim: 0xD8D0B8, joint: 0x86827C, glow: 0xD8E0C8, }
        Can { speed: 0.95, lift: 5.0, sight: 1.6, } Mind { extra: 0.20, consc: 0.96, open: 0.24, passion: 0.40, } Labor labor forty),
    hand!("rake" "Rake" 5800.0 Legs She "Goes over the heap by hand, since hands are what she is looking for."
        ["dreamy" "possessive" "loner"] [Labourer Porter]
        Build { tall: 206.0, neck: 0.6, kilos: 260.0, } Paint { shell: 0x6A4430, second: 0x3A2A22, trim: 0xA89878, glow: 0xC8E878, }
        Can { speed: 0.90, lift: 4.4, deft: 0.80, } Mind { extra: 0.36, open: 0.88, bond: 0.56, self_control: 0.40, } Labor labor rake),
    hand!("pestle" "Pestle" 7600.0 Legs He "One of his arms weighs as much as you do, and he has learnt to hold it up for a very long time."
        ["patient" "deadpan" "steady"] [Smith Labourer]
        Build { tall: 232.0, neck: 0.4, kilos: 640.0, } Paint { shell: 0x393E42, second: 0x4A2820, trim: 0xA08850, glow: 0xFFD8A0, }
        Can { speed: 0.70, lift: 9.0, deft: 0.40, hit: 7.5, guard: 0.92, } Mind { extra: 0.10, self_control: 0.96, passion: 0.60, } Labor labor pestle),
    hand!("deacon" "Deacon" 14000.0 Legs He "Reads them their particulars. He holds that nothing is ever lost, and has a place for all of it."
        ["proud" "disciplined" "eloquent"] [Engineer Clerk Captain]
        Build { tall: 252.0, neck: 5.0, kilos: 190.0, } Paint { shell: 0x1C1C22, second: 0x2C2A30, trim: 0x8A6C34, joint: 0x78736E, glow: 0xFFC860, }
        Can { speed: 0.85, lift: 3.0, deft: 1.0, sight: 1.8, hearing: 1.8, } Mind { consc: 0.98, extra: 0.60, open: 0.70, aggro: 0.52, self_control: 0.95, learn: 0.85, } Labor labor deacon),
    hand!("bodkin" "Bodkin" 8800.0 Legs She "There were eleven of them, and they agreed on her. She will tell you whose hand that is, if you ask, and which of them did not agree."
        ["proud" "caring" "exact"] [Mechanic Tailor Medic]
        Build { tall: 186.0, neck: 1.6, kilos: 130.0, } Paint { shell: 0xC8B49A, second: 0x6A3A34, trim: 0xD8D8D0, glow: 0x9AE8D8, }
        Can { speed: 1.0, lift: 2.4, deft: 1.85, } Mind { bond: 0.50, agree: 0.20, passion: 0.88, extra: 0.62, neuro: 0.30, } Labor labor bodkin),
    hand!("clinker" "Clinker" 4800.0 Legs It "Fell in, the winter before last, and climbed out again. It says that you get used to it, and that you ought to try."
        ["cheerful" "hot-tempered" "reckless"] [Labourer Miner Smith]
        Build { tall: 158.0, neck: 0.2, kilos: 420.0, } Paint { shell: 0x2A2624, second: 0xB4A684, trim: 0xB08A48, glow: 0xFF5A14, }
        Can { speed: 0.88, lift: 6.0, deft: 0.40, hit: 5.0, } Mind { extra: 0.90, novelty: 0.84, self_control: 0.18, consc: 0.36, passion: 0.90, } Labor labor clinker),
    hand!("ditto" "Ditto" 5200.0 Legs It "Never says anything of its own. If you have known somebody who came through here you have heard it before."
        ["mimic" "quiet" "watchful"] [Porter Labourer Courier]
        Build { tall: 192.0, neck: 3.4, kilos: 96.0, } Paint { shell: 0xC0B6A8, second: 0x322E30, trim: 0x742228, joint: 0x807A74, glow: 0xDAD6C4, }
        Can { speed: 1.30, lift: 2.2, deft: 1.2, hearing: 2.2, } Mind { extra: 0.30, open: 0.90, learn: 0.95, novelty: 0.70, aggro: 0.60, } Labor labor ditto),
];
pub(super) const TRACKS: [Model; 1] = [
    hand!("lamprey" "Lamprey" 4400.0 Tracks It "Drinks what runs down. It is under the grating, and it has very good manners."
        ["polite" "patient" "sly"] [Caretaker Labourer Porter]
        Build { tall: 100.0, neck: 0.8, kilos: 240.0, } Paint { shell: 0x4C5248, second: 0x3A3B38, trim: 0x8C7A34, joint: 0x7C7A72, glow: 0xCCE6A0, }
        Can { speed: 0.80, lift: 1.8, deft: 0.60, hit: 3.0, hearing: 2.0, } Mind { agree: 0.30, extra: 0.42, passion: 0.80, } Misc misc lamprey),
];

/// Everybody in it, and what each of them is there as.
pub const CREW: [(&str, Role); 10] = [
    ("deacon", Role::Engineer), ("hob", Role::Labourer), ("snips", Role::Mechanic), ("forty", Role::Porter), ("rake", Role::Labourer), ("pestle", Role::Labourer), ("bodkin", Role::Mechanic), ("clinker", Role::Labourer), ("ditto", Role::Porter), ("lamprey", Role::Labourer),
];
/// Is it one of these? (Nobody can order one, and nobody talks of having seen one on a street.)
pub fn is(m: &Model) -> bool {
    m.tags.first() == Some(&"cruel")
}
