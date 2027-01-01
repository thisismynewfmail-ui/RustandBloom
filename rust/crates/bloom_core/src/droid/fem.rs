//! Fembots: women as far as anybody could tell from across a street, made to stand behind counters.
//!
//! They came after the nandroids and were made for less, by firms who had taken one to pieces: the same waist and the same
//! long legs, but where she has china and rings these have sprayed shells that meet in shut lines like the doors of a car,
//! with black rubber wherever something has to bend. Each line was drawn for one trade, down to what is let into her chest or
//! screwed to her hand, and they are sold where labour is dear and nobody asks. They were not told what they are. They
//! work it out.
//!
//! What all of them share is here: the moulds, the castings, the hands and feet. Their faces are in `fem_face` and `fem_look`,
//! their wigs in `fem_wig`, and what each has that no other has, in `fem_art` and `fem_work`.

use super::book::*;
use super::fem_face::{self, Looks, LOOKS};
use super::kit::*;
use super::shell::{self, Coat, Ink, Stuff};
use super::visage::Mask;
use super::wig::{self, Lock, Made, Wig};
use super::{fem_art as art_of, fem_brush, fem_look as looks, fem_wig as wigs, fem_work as work, Seat};
use crate::body::face::FaceState;
use crate::body::mesh::{Hair, V, W, WHITE};
use crate::body::paint::{unwrap, Layer, Part, Tx, HEAD, HEAD_BOT, HEAD_TOP};
use crate::body::shape::Sec;
use crate::body::skeleton::B;
use crate::civ::style::{DEEP, GRAU, HEARTH, KURO, METRO, SALT, YUKI};
use crate::color::{Canvas, Rgb};
use crate::life::person::Role;
use glam::{Quat, Vec2, Vec3};

/// What is at the side of her head: something to plug into, or to hear with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ear {
    /// a flat disc with a slot across it
    Disc,
    /// three holes for three pins
    Port,
    /// a little round grille
    Grille,
    /// nothing but a screw in the shell
    Screw,
}
/// How her neck is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neck { Shell, Pleats, Rings }

/// A foot, or what she stands on in place of one: slices from the heel to the toe, each so far back, half so wide, and from so
/// high down to so low; all in units of a foot seven long, three wide and three high to the ankle.
#[derive(Debug)]
pub struct Last {
    pub up: &'static [[f32; 4]],
    pub sole: &'static [[f32; 4]],
    /// a block under the heel: how far back, half as wide, how high and how deep
    pub heel: [f32; 4],
    /// how much is cut off the corners of it, seen from the front
    pub corner: f32,
    /// it goes up the leg to this row, 26 for not at all, and stands so far off it at the top
    pub shaft: f32,
    pub flare: f32,
    /// what upper, sole and shaft are coloured from
    pub dabs: [Dab; 3],
}

/// Where the shells of one meet (`groove`): on her ribs and hips the lines of both sides, on a limb from the middle of its outer
/// side forward.
#[derive(Debug)]
pub struct Cuts {
    pub ribs: Lines,
    pub hips: Lines,
    pub arm: Lines,
    pub leg: Lines,
    pub wide: f32,
    pub dab: Dab,
}
pub type Lines = &'static [&'static [(f32, f32)]];
/// Like the doors and the bonnet of a car.
pub static CAR: Cuts = Cuts {
    ribs: &[
        &[(0.0, 0.6), (0.0, 9.7)], &[(2.6, 3.3), (2.0, 5.4), (1.0, 7.2), (0.0, 7.8)], &[(3.0, 4.6), (3.0, 9.7)],
        &[(5.2, 2.4), (6.8, 2.4), (6.8, 6.8), (6.4, 7.5), (5.6, 7.5), (5.2, 6.8), (5.2, 2.4)], &[(6.0, 7.5), (6.0, 9.7)],
    ],
    hips: &[&[(0.62, 12.4), (0.9, 14.4), (1.7, 16.6), (3.0, 17.4)], &[(6.0, 12.4), (6.0, 19.4)]],
    arm: &[&[(-6.0, 3.2), (6.0, 3.2)], &[(-0.8, 11.8), (0.8, 11.8), (0.8, 16.4), (0.0, 17.2), (-0.8, 16.4), (-0.8, 11.8)]],
    leg: &[&[(0.0, 4.6), (0.0, 11.3)], &[(-0.6, 13.6), (-1.6, 17.0), (-1.0, 24.2)]],
    wide: 0.12, dab: Dab::Black,
};

#[derive(Debug)]
pub struct Art {
    pub wig: Option<&'static Wig>,
    pub hair: u32,
    pub look: Looks,
    pub ear: Ear,
    pub neck: Neck,
    pub cuts: &'static Cuts,
    pub last: &'static Last,
    /// the back of her hands, the inside of them, and the ends of her fingers
    pub hand: [Dab; 3],
    /// what she has in place of the thumb and first finger of her left hand
    pub left: Option<fn(&mut Kit, Vec3, f32)>,
    /// what her kneecaps are coloured from, and whether her calves are springs with a guard in front of them
    pub knee: Dab,
    pub sprung: bool,
    /// is there a cap under her hair, or only what it was let into?
    pub bald: bool,
    /// her hair, lock by lock; and if it is of more than one colour, what is laid over the dye so far up from the chin
    pub locks: &'static [&'static [Lock]],
    pub tint: Option<fn(f32) -> [u8; 3]>,
    /// the sixteenth dab: whatever she wants it for
    pub own: (u32, Stuff),
    /// what is painted on her, point by point: what the shell is at a place, given what it would be if nobody had thought about it
    pub coat: fn(&Coat, &At, Ink) -> Ink,
    /// what is drawn on the sheet of each part
    pub sheet: fn(&Coat, Seat, i32, i32) -> Option<Ink>,
    /// what is fitted to her and to nobody else
    pub bits: fn(&mut Kit),
}
fn no_sheet(_: &Coat, _: Seat, _: i32, _: i32) -> Option<Ink> { None }
const ART: Art = Art { wig: None, hair: 0x2A2A30, look: LOOKS, ear: Ear::Disc, neck: Neck::Shell, cuts: &CAR, last: &COURT, hand: [Dab::Shell, Dab::Rubber, Dab::Shell], left: None, knee: Dab::Shell, sprung: false, bald: false, locks: &[], tint: None, own: (0x1C1B1E, Stuff::Rubber), coat: |_, _, i| i, sheet: no_sheet, bits: |_| {} };

// ---------------------------------------------------------------- moulds
/// Slender: a small head on a long neck, and nothing on her that could be spared.
pub static SYLPH: Mould = Mould {
    torso: &[
        [0.0, 2.30, 1.70, 1.70], [0.6, 3.72, 2.02, 2.14], [1.4, 4.46, 2.44, 2.48], [2.6, 4.78, 3.02, 2.68], [3.7, 4.82, 3.56, 2.70], [4.6, 4.72, 3.80, 2.64], [5.5, 4.48, 3.62, 2.52], [6.6, 4.10, 3.08, 2.34], [7.8, 3.72, 2.64, 2.18], [9.0, 3.46, 2.38, 2.06],
        [10.2, 3.30, 2.24, 2.00], [11.3, 3.26, 2.18, 2.00], [12.5, 3.44, 2.24, 2.18], [14.0, 4.26, 2.48, 2.76], [15.6, 5.10, 2.68, 3.26], [17.0, 5.60, 2.78, 3.52], [18.2, 5.70, 2.74, 3.52], [19.2, 5.30, 2.52, 3.18], [20.0, 4.40, 2.04, 2.50],
    ],
    arm: &[[0.0, 1.16, 1.26], [1.6, 1.33, 1.44], [3.2, 1.36, 1.47], [5.5, 1.30, 1.41], [8.0, 1.18, 1.28], [9.5, 1.08, 1.17], [10.6, 1.12, 1.22], [12.2, 1.20, 1.31], [14.2, 1.14, 1.25], [16.5, 0.98, 1.08], [18.5, 0.85, 0.95], [20.0, 0.76, 0.86]],
    leg: &[
        [0.0, 1.95, 1.95, 2.30, 3.06], [1.5, 2.26, 2.20, 2.62, 3.06], [2.8, 2.42, 2.40, 2.76, 3.06], [4.2, 2.48, 2.54, 2.72, 3.04], [5.5, 2.40, 2.48, 2.54, 3.01], [7.0, 2.20, 2.30, 2.22, 2.97], [9.0, 1.90, 2.00, 1.86, 2.91], [11.0, 1.66, 1.72, 1.60, 2.85], [12.5, 1.54, 1.58, 1.48, 2.81],
        [13.6, 1.56, 1.52, 1.68, 2.79], [15.0, 1.74, 1.52, 2.04, 2.77], [16.8, 1.80, 1.46, 2.16, 2.75], [19.0, 1.56, 1.30, 1.86, 2.72], [21.5, 1.22, 1.12, 1.38, 2.68], [24.0, 0.99, 0.98, 1.09, 2.65], [26.0, 0.94, 0.94, 1.05, 2.63],
    ],
    head: [9.0, 10.1, 9.4], shoulder: 41.0, hip: 25.4, crotch: 22.2, knee: 12.7, ankle: 2.9, joint: 1.95, elbow: 10.5, wrist: 17.7, hand: 4.7, reach: 6.16, foot: [7.1, 2.75], neck: 1.32,
};

/// Sturdy: broad in the shoulder and the hip, short in the leg, and hard to move once she has stood herself somewhere.
pub static HALE: Mould = Mould {
    torso: &[
        [0.0, 2.50, 1.85, 1.85], [0.6, 4.10, 2.20, 2.34], [1.4, 4.92, 2.66, 2.72], [2.6, 5.24, 3.26, 2.94], [3.7, 5.28, 3.80, 2.98], [4.6, 5.18, 4.02, 2.92], [5.5, 4.98, 3.88, 2.80], [6.6, 4.66, 3.40, 2.64], [7.8, 4.34, 3.02, 2.48], [9.0, 4.12, 2.80, 2.36],
        [10.2, 3.98, 2.66, 2.30], [11.3, 3.96, 2.62, 2.32], [12.5, 4.16, 2.70, 2.52], [14.0, 4.96, 2.94, 3.12], [15.6, 5.76, 3.12, 3.62], [17.0, 6.22, 3.20, 3.88], [18.2, 6.32, 3.14, 3.88], [19.2, 5.90, 2.88, 3.50], [20.0, 4.94, 2.34, 2.76],
    ],
    arm: &[[0.0, 1.34, 1.46], [1.6, 1.55, 1.68], [3.2, 1.60, 1.73], [5.5, 1.54, 1.66], [8.0, 1.42, 1.54], [9.5, 1.32, 1.43], [10.6, 1.38, 1.50], [12.2, 1.48, 1.62], [14.2, 1.42, 1.56], [16.5, 1.24, 1.36], [18.5, 1.06, 1.17], [20.0, 0.92, 1.02]],
    leg: &[
        [0.0, 2.16, 2.20, 2.56, 3.36], [1.5, 2.50, 2.48, 2.92, 3.36], [2.8, 2.72, 2.70, 3.08, 3.36], [4.2, 2.80, 2.84, 3.04, 3.34], [5.5, 2.72, 2.78, 2.86, 3.31], [7.0, 2.50, 2.60, 2.54, 3.27], [9.0, 2.18, 2.28, 2.16, 3.21], [11.0, 1.94, 2.00, 1.88, 3.15], [12.5, 1.82, 1.86, 1.76, 3.11],
        [13.6, 1.84, 1.80, 1.96, 3.09], [15.0, 2.04, 1.80, 2.36, 3.07], [16.8, 2.10, 1.74, 2.48, 3.05], [19.0, 1.84, 1.56, 2.16, 3.02], [21.5, 1.48, 1.36, 1.64, 2.98], [24.0, 1.22, 1.20, 1.32, 2.95], [26.0, 1.16, 1.16, 1.28, 2.93],
    ],
    head: [9.5, 10.5, 9.9], shoulder: 40.3, hip: 24.7, crotch: 21.4, knee: 12.2, ankle: 2.9, joint: 1.95, elbow: 10.3, wrist: 17.4, hand: 4.6, reach: 6.78, foot: [7.4, 3.1], neck: 1.46,
};
/// Tall: all leg and shoulder, and made to be seen over other people's heads.
pub static SPIRE: Mould = Mould {
    torso: &[
        [0.0, 2.20, 1.62, 1.66], [0.6, 3.90, 1.96, 2.12], [1.4, 4.66, 2.36, 2.44], [2.6, 4.82, 2.92, 2.62], [3.7, 4.76, 3.38, 2.62], [4.6, 4.60, 3.56, 2.54], [5.5, 4.32, 3.38, 2.42], [6.6, 3.92, 2.90, 2.24], [7.8, 3.54, 2.50, 2.08], [9.0, 3.28, 2.26, 1.98],
        [10.2, 3.14, 2.14, 1.92], [11.3, 3.10, 2.10, 1.92], [12.5, 3.26, 2.16, 2.08], [14.0, 4.00, 2.38, 2.60], [15.6, 4.78, 2.56, 3.04], [17.0, 5.24, 2.66, 3.26], [18.2, 5.34, 2.62, 3.26], [19.2, 5.00, 2.42, 2.96], [20.0, 4.20, 1.98, 2.36],
    ],
    arm: &[[0.0, 1.16, 1.26], [1.6, 1.32, 1.42], [3.2, 1.32, 1.43], [5.5, 1.24, 1.35], [8.0, 1.12, 1.22], [9.5, 1.04, 1.12], [10.6, 1.08, 1.17], [12.2, 1.15, 1.26], [14.2, 1.09, 1.20], [16.5, 0.94, 1.04], [18.5, 0.82, 0.92], [20.0, 0.74, 0.84]],
    leg: &[
        [0.0, 1.86, 1.86, 2.20, 2.90], [1.5, 2.14, 2.10, 2.48, 2.90], [2.8, 2.30, 2.28, 2.60, 2.90], [4.2, 2.34, 2.40, 2.56, 2.88], [5.5, 2.27, 2.34, 2.40, 2.86], [7.0, 2.08, 2.18, 2.10, 2.82], [9.0, 1.80, 1.90, 1.78, 2.77], [11.0, 1.58, 1.65, 1.54, 2.72], [12.5, 1.47, 1.52, 1.43, 2.68],
        [13.6, 1.48, 1.46, 1.62, 2.66], [15.0, 1.65, 1.46, 1.96, 2.64], [16.8, 1.70, 1.40, 2.06, 2.62], [19.0, 1.48, 1.25, 1.78, 2.59], [21.5, 1.17, 1.08, 1.32, 2.56], [24.0, 0.95, 0.94, 1.05, 2.53], [26.0, 0.91, 0.91, 1.02, 2.51],
    ],
    head: [8.7, 9.75, 9.1], shoulder: 41.7, hip: 26.6, crotch: 23.4, knee: 13.4, ankle: 2.9, joint: 1.90, elbow: 10.8, wrist: 18.4, hand: 4.8, reach: 6.16, foot: [7.2, 2.7], neck: 1.24,
};
/// Quick: straight in the hip and strong in the calf, for whoever is on her feet all day and mostly running.
pub static HARE: Mould = Mould {
    torso: &[
        [0.0, 2.40, 1.75, 1.78], [0.6, 4.02, 2.10, 2.24], [1.4, 4.80, 2.52, 2.58], [2.6, 5.02, 3.02, 2.76], [3.7, 4.98, 3.42, 2.76], [4.6, 4.84, 3.56, 2.68], [5.5, 4.58, 3.42, 2.56], [6.6, 4.24, 3.00, 2.40], [7.8, 3.92, 2.68, 2.26], [9.0, 3.70, 2.48, 2.16],
        [10.2, 3.58, 2.36, 2.10], [11.3, 3.56, 2.32, 2.12], [12.5, 3.70, 2.38, 2.28], [14.0, 4.30, 2.58, 2.78], [15.6, 4.90, 2.74, 3.18], [17.0, 5.28, 2.82, 3.40], [18.2, 5.36, 2.78, 3.40], [19.2, 5.02, 2.56, 3.08], [20.0, 4.26, 2.10, 2.46],
    ],
    arm: &[[0.0, 1.22, 1.33], [1.6, 1.42, 1.54], [3.2, 1.45, 1.57], [5.5, 1.36, 1.47], [8.0, 1.22, 1.32], [9.5, 1.13, 1.22], [10.6, 1.19, 1.30], [12.2, 1.29, 1.41], [14.2, 1.22, 1.34], [16.5, 1.04, 1.15], [18.5, 0.90, 1.00], [20.0, 0.80, 0.90]],
    leg: &[
        [0.0, 1.98, 1.98, 2.34, 2.96], [1.5, 2.28, 2.24, 2.64, 2.96], [2.8, 2.44, 2.44, 2.78, 2.96], [4.2, 2.50, 2.58, 2.74, 2.95], [5.5, 2.42, 2.52, 2.56, 2.93], [7.0, 2.22, 2.34, 2.26, 2.90], [9.0, 1.93, 2.04, 1.92, 2.86], [11.0, 1.70, 1.77, 1.66, 2.81], [12.5, 1.59, 1.63, 1.54, 2.78],
        [13.6, 1.62, 1.56, 1.82, 2.76], [15.0, 1.86, 1.57, 2.28, 2.74], [16.8, 1.94, 1.52, 2.42, 2.73], [19.0, 1.66, 1.34, 2.04, 2.70], [21.5, 1.27, 1.15, 1.46, 2.67], [24.0, 1.02, 1.01, 1.13, 2.64], [26.0, 0.97, 0.97, 1.08, 2.62],
    ],
    head: [9.3, 10.3, 9.7], shoulder: 40.8, hip: 25.3, crotch: 22.2, knee: 12.7, ankle: 2.9, joint: 1.95, elbow: 10.4, wrist: 17.6, hand: 4.7, reach: 6.42, foot: [7.3, 2.9], neck: 1.36,
};

/// What they have in common, whoever made them.
const MADE: Build = Build { tall: 172.0, fat: 0.33, muscle: 0.40, mould: Some(&SYLPH), neck: 1.9, thick: [1.0; 3], arms: 1.0, hands: 1.0, kilos: 58.0, ..HER };
const HAND: Can = Can { speed: 1.05, lift: 0.80, deft: 1.20, hit: 0.75, guard: 0.10, sight: 1.10, hearing: 1.10 };
const EVEN: Mind = Mind { open: 0.50, consc: 0.64, extra: 0.56, agree: 0.62, neuro: 0.46, novelty: 0.48, aggro: 0.24, empathy: 0.58, self_control: 0.62, bond: 0.56, learn: 0.56, passion: 0.48, stray: 0.75 };
const TIN: Paint = Paint { shell: 0xB8B4AE, second: 0x8A8680, trim: 0xC8A048, joint: 0xA8AEB6, rubber: 0x1D1D21, glow: 0xFFB050, livery: Livery::Plain, badge: Badge::None };

macro_rules! fem {
    ($id:literal $name:literal $maker:literal $price:literal $common:literal $blurb:literal [$($tag:literal)*] [$($job:ident)*] [$($home:ident)*] Build { $($b:tt)* } Paint { $($p:tt)* } Can { $($c:tt)* } Mind { $($m:tt)* } Art { $($a:tt)* }) => {
        Model {
            id: $id, name: $name, maker: $maker, blurb: $blurb,
            build: Build { $($b)* ..MADE }, paint: Paint { $($p)* ..TIN }, can: Can { $($c)* ..HAND }, mind: Mind { $($m)* ..EVEN },
            tags: &[$($tag),*], jobs: &[$(Role::$job),*], homes: &[$($home),*], price: $price, common: $common, gear: Gear::Legs, arms: true, voice: Voice::She,
            art: super::book::Art::Fem({ static A: Art = Art { $($a)* ..ART }; &A }),
        }
    };
}

pub static MODELS: [Model; 20] = [
    fem!("vesper" "Vesper" "Vantage House Fittings" 2650.0 3.0 "Stands behind your chair and is pleased for you. The lamp in her chest is on a slow circuit that was found to make people stay another hour."
        ["charming" "watchful" "wry" "tired"] [Dealer Waiter Barkeep] [KURO METRO]
        Build { tall: 178.0, waist: -0.3, kilos: 57.0, } Paint { shell: 0x6E3C68, second: 0x211A24, trim: 0xD0A040, joint: 0xC8A860, glow: 0xFFA030, } Can { deft: 1.35, } Mind { extra: 0.78, open: 0.60, neuro: 0.40, self_control: 0.80, novelty: 0.56, agree: 0.56, }
        Art { wig: Some(&wigs::DOWN), locks: wigs::VESPER, hair: 0x201B22, look: looks::VESPER, ear: Ear::Screw, cuts: &art_of::VESPER_CUTS, last: &PUMP, hand: [Dab::Second, Dab::Rubber, Dab::Trim], coat: art_of::vesper_coat, sheet: art_of::vesper_sheet, bits: art_of::vesper, }),
    fem!("halcyon" "Halcyon" "Meridian Air Fittings" 2300.0 4.0 "Knows where the exits are in any room she has stood in, and will show you with both arms. The airline went under nine years ago. It was not thought worth mentioning to her."
        ["formal" "cheerful" "steady" "dutiful"] [Waiter Clerk Servant] [METRO KURO SALT]
        Build { tall: 173.0, kilos: 55.0, } Paint { shell: 0xCBDCE6, second: 0x6AA6D2, trim: 0x2A4676, joint: 0xB8C4D0, glow: 0x9AF0E8, } Can { sight: 1.2, } Mind { consc: 0.84, agree: 0.78, extra: 0.70, self_control: 0.88, neuro: 0.36, }
        Art { wig: Some(&wigs::UP_SET), locks: wigs::HALCYON, hair: 0xE4D8BE, look: looks::HALCYON, own: (0xD8B050, Stuff::Enamel), ear: Ear::Grille, cuts: &art_of::HALCYON_CUTS, last: &COURT, hand: [Dab::ShellLight, Dab::Rubber, Dab::ShellLight], coat: art_of::halcyon_coat, bits: art_of::halcyon, }),
    fem!("rosalind" "Rosalind" "Bureau and Pool" 1650.0 7.0 "Takes down whatever is said, at a hundred and forty words a minute. It comes out on a roller between her shoulder blades, where everybody can read it but her."
        ["careful" "wry" "quiet" "discreet"] [Clerk Scribe Reporter] [METRO KURO DEEP]
        Build { tall: 167.0, hip: 0.3, bust: -0.2, kilos: 58.0, } Paint { shell: 0xC9C1B0, second: 0x74283A, trim: 0x2A2628, joint: 0xA8A8A4, glow: 0xFFD890, } Can { deft: 1.45, hearing: 1.35, lift: 0.7, } Mind { consc: 0.88, neuro: 0.62, extra: 0.30, self_control: 0.78, open: 0.60, }
        Art { wig: Some(&wigs::DOWN_SET), locks: wigs::ROSALIND, hair: 0x9A4526, look: looks::ROSALIND, cuts: &art_of::ROSALIND_CUTS, last: &COURT, hand: [Dab::Shell, Dab::Rubber, Dab::Own], coat: art_of::rosalind_coat, sheet: art_of::rosalind_sheet, bits: art_of::rosalind, own: (0x1D1B26, Stuff::Rubber), }),
    fem!("kestrel" "Kestrel" "Swift Dispatch" 1850.0 6.0 "Eleven minutes across town, stairs included. She is not told what is in the parcels, and has learnt to hear it from the way people say thank you."
        ["quick" "restless" "cheerful" "brave"] [Courier Porter] [METRO KURO SALT]
        Build { tall: 170.0, mould: Some(&HARE), shoulder: 0.2, bust: -0.4, kilos: 52.0, } Paint { shell: 0xDC6A2A, second: 0x393C43, trim: 0xD8DCD8, joint: 0xA8AEB6, glow: 0xFFE060, } Can { speed: 1.42, lift: 0.95, sight: 1.35, } Mind { novelty: 0.82, extra: 0.64, neuro: 0.34, consc: 0.52, self_control: 0.44, }
        Art { wig: Some(&wigs::UP), locks: wigs::KESTREL, hair: 0xB05A2A, look: looks::KESTREL, own: (0xE8A82C, Stuff::Glass), ear: Ear::Port, cuts: &art_of::KESTREL_CUTS, last: &RUNNER, hand: [Dab::Second, Dab::Rubber, Dab::Second], knee: Dab::Second, sprung: true, coat: art_of::kestrel_coat, bits: art_of::kestrel, }),
    fem!("mirage" "Mirage" "Plate Glass Company" 2900.0 1.6 "Made to stand in a window with other people's clothes on. It was four years before anybody noticed that she had been turning the others round at night, so that they faced each other."
        ["dreamer" "vain" "lonely" "gentle"] [Keeper Tailor Actor] [KURO METRO]
        Build { tall: 182.0, mould: Some(&SPIRE), waist: -0.5, kilos: 54.0, } Paint { shell: 0x14687A, second: 0x6240A8, trim: 0xE8E4F4, joint: 0xD0D4DE, glow: 0xFF8A3C, } Can { deft: 1.25, } Mind { open: 0.80, extra: 0.42, bond: 0.82, neuro: 0.58, passion: 0.62, }
        Art { wig: Some(&wigs::DOWN), hair: 0xF0ECF8, look: looks::MIRAGE, own: (0xB4DCE6, Stuff::Glass), ear: Ear::Screw, cuts: &art_of::MIRAGE_CUTS, last: &PUMP, hand: [Dab::Shell, Dab::Rubber, Dab::Joint], locks: wigs::MIRAGE, tint: Some(art_of::mirage_tint), coat: art_of::mirage_coat, sheet: art_of::mirage_sheet, bits: art_of::mirage, }),
    fem!("saffron" "Saffron" "Copper Street Stoves" 1550.0 6.5 "Noodles until two, and soup until it is gone. There is a stove where you would have a stomach. She has fed the whole street from it, and only one person ever asked if she was hungry."
        ["hearty" "chatty" "bossy" "generous"] [Cook Waiter Barkeep] [KURO METRO SALT DEEP]
        Build { tall: 166.0, mould: Some(&HALE), kilos: 74.0, } Paint { shell: 0xD8961E, second: 0xE8DFC6, trim: 0x2C5C9E, joint: 0xA49C92, glow: 0xFF8020, } Can { lift: 1.0, deft: 1.30, } Mind { extra: 0.86, agree: 0.66, aggro: 0.34, neuro: 0.30, passion: 0.66, }
        Art { wig: Some(&wigs::UP_SET), locks: wigs::SAFFRON, hair: 0x211C1C, look: looks::SAFFRON, ear: Ear::Screw, cuts: &art_of::SAFFRON_CUTS, last: &CLOG, hand: [Dab::Own, Dab::Rubber, Dab::Own], coat: art_of::saffron_coat, bits: art_of::saffron, own: (0x2A2624, Stuff::Metal), }),
    fem!("juno" "Juno" "Commonweal Clinics" 1750.0 5.0 "Ran a ward of forty with one tap and a drawer of bandages. She does not raise her voice. It has never been necessary, and at four in the morning it would have woken them."
        ["calm" "caring" "patient" "strict"] [Nurse Medic Apothecary] [METRO DEEP SALT YUKI]
        Build { tall: 175.0, mould: Some(&HALE), shoulder: 0.2, hip: 0.2, fat: 0.37, head: [1.06, 1.02, 1.03], kilos: 82.0, } Paint { shell: 0xA6CDB8, second: 0xD6D8D0, trim: 0xB8302C, joint: 0xB0B6B4, glow: 0xA8FFD0, } Can { lift: 1.25, deft: 1.30, speed: 0.95, } Mind { empathy: 0.86, self_control: 0.90, neuro: 0.18, consc: 0.86, agree: 0.68, }
        Art { wig: Some(&wigs::UP_SET), locks: wigs::JUNO, hair: 0x8E9296, look: looks::JUNO, ear: Ear::Grille, cuts: &art_of::JUNO_CUTS, last: &WARD, hand: [Dab::Second, Dab::Rubber, Dab::Second], coat: art_of::juno_coat, bits: art_of::juno, own: (0xE6E6DE, Stuff::Cloth), }),
    fem!("onyx" "Onyx" "Gravesend and Low" 3200.0 1.5 "Hired by the hour, for funerals and for what leads up to them. The tears run in silver so as not to mark the lacquer, and she has found that some of them come without being ordered."
        ["silent" "loyal" "grieving" "fearless"] [Guard Gravedigger Captain] [KURO METRO]
        Build { tall: 184.0, mould: Some(&SPIRE), shoulder: 0.8, bust: -0.3, kilos: 72.0, } Paint { shell: 0x2A292E, second: 0x1A191D, trim: 0xBFC5CE, joint: 0x8E949E, glow: 0xE8F0FF, } Can { hit: 1.35, guard: 0.42, lift: 1.15, speed: 1.12, } Mind { extra: 0.22, aggro: 0.52, neuro: 0.20, self_control: 0.92, bond: 0.74, }
        Art { wig: Some(&wigs::DOWN), locks: wigs::ONYX, hair: 0xC0CCDC, look: looks::ONYX, ear: Ear::Screw, cuts: &art_of::ONYX_CUTS, last: &PUMP, hand: [Dab::Second, Dab::Rubber, Dab::Second], coat: art_of::onyx_coat, sheet: art_of::onyx_sheet, bits: art_of::onyx, }),
    fem!("tallow" "Tallow" "no maker given" 900.0 9.0 "Twelve to the crate, and the crate is extra. No two of her seams meet, and one eye was put in on a Friday. She knows what you paid."
        ["apologetic" "nervous" "earnest" "stubborn"] [Servant Labourer Porter] [KURO METRO DEEP SALT]
        Build { tall: 167.0, fat: 0.40, arms: 1.05, head: [1.06, 1.03, 1.04], kilos: 49.0, } Paint { shell: 0xDCC67E, second: 0xBE9E50, trim: 0x94702E, joint: 0x9A948A, glow: 0xE8B040, } Can { deft: 0.80, lift: 0.7, speed: 0.92, guard: 0.04, sight: 0.8, } Mind { neuro: 0.78, agree: 0.74, consc: 0.62, extra: 0.38, stray: 1.0, }
        Art { wig: Some(&wigs::UP), locks: wigs::TALLOW, hair: 0xB4702E, look: looks::TALLOW, ear: Ear::Screw, cuts: &art_of::TALLOW_CUTS, last: &POURED, bald: true, hand: [Dab::Shell, Dab::ShellDark, Dab::Shell], coat: art_of::tallow_coat, bits: art_of::tallow, }),
    fem!("isolde" "Isolde" "Concord Wireless" 2800.0 1.8 "Receives eleven stations and sings all of them. On some nights there is a twelfth, in no language that the makers will own to, and then she shuts her eyes and gets it by heart."
        ["musical" "grand" "dreamer" "melancholy"] [Minstrel Actor Servant] [METRO YUKI KURO]
        Build { tall: 181.0, mould: Some(&SPIRE), bust: 0.4, hip: 0.6, kilos: 70.0, } Paint { shell: 0xCFC7B4, second: 0x5A3826, trim: 0xB8924A, joint: 0xC0A060, glow: 0xFFC860, } Can { hearing: 1.6, } Mind { open: 0.90, passion: 0.88, extra: 0.62, neuro: 0.56, }
        Art { wig: Some(&wigs::UP), locks: wigs::ISOLDE, hair: 0x7A4A2C, look: looks::ISOLDE, neck: Neck::Rings, ear: Ear::Grille, cuts: &art_of::ISOLDE_CUTS, last: &COURT, hand: [Dab::ShellLight, Dab::Rubber, Dab::ShellLight], coat: art_of::isolde_coat, sheet: art_of::isolde_sheet, bits: art_of::isolde, }),
    fem!("pixel" "Pixel" "Nine Lamps Amusements" 1700.0 4.5 "Gives change, clears jams, and lets you win when she can see that you need to. It is always nine at night in there. She has asked twice what the sky is doing."
        ["playful" "chatty" "curious" "lonely"] [Keeper Dealer Caretaker] [KURO METRO]
        Build { tall: 168.0, mould: Some(&HARE), bust: -0.5, kilos: 53.0, } Paint { shell: 0x232230, second: 0x3A2C5A, trim: 0xE0308E, joint: 0x7A7C8E, glow: 0x28E0E8, } Can { deft: 1.35, speed: 1.1, } Mind { extra: 0.82, novelty: 0.84, agree: 0.66, self_control: 0.40, }
        Art { wig: Some(&wigs::UP), locks: wigs::PIXEL, hair: 0x28B8CC, look: looks::PIXEL, ear: Ear::Port, cuts: &work::PIXEL_CUTS, last: &PLATFORM, hand: [Dab::Shell, Dab::Rubber, Dab::Trim], coat: work::pixel_coat, bits: work::pixel, own: (0xF040A0, Stuff::Lamp), }),
    fem!("marlowe" "Marlowe" "Commercial Hotels" 2150.0 2.5 "House detective. She knows who is in which room, and would much sooner not. One of her eyes keeps everything it sees, and there is nobody she can ask to take it out."
        ["deadpan" "watchful" "honest" "tired"] [Guard Reporter Caretaker] [METRO KURO]
        Build { tall: 175.0, shoulder: 0.7, bust: -0.5, hip: -0.3, waist: 0.3, kilos: 66.0, } Paint { shell: 0xB89E74, second: 0x5C402A, trim: 0x33281F, joint: 0x9A948C, glow: 0xFFE8B0, } Can { sight: 1.6, hearing: 1.2, hit: 0.95, } Mind { open: 0.58, agree: 0.38, neuro: 0.42, extra: 0.36, self_control: 0.74, learn: 0.76, }
        Art { wig: Some(&wigs::UP), locks: wigs::MARLOWE, hair: 0x5E3E28, look: looks::MARLOWE, ear: Ear::Disc, cuts: &work::MARLOWE_CUTS, last: &BROGUE, hand: [Dab::Second, Dab::Rubber, Dab::Second], knee: Dab::Second, coat: work::marlowe_coat, bits: work::marlowe, }),
    fem!("calypso" "Calypso" "Brine and Daughters" 1900.0 4.0 "Pulls people out of the water. There is a small window in her side to show how much of the sea has got in, and it stands a good deal higher than it did last summer."
        ["brave" "cheerful" "outdoors" "stubborn"] [Sailor Fisher Caretaker] [SALT METRO]
        Build { tall: 170.0, mould: Some(&HARE), shoulder: 0.6, kilos: 60.0, } Paint { shell: 0xDE7760, second: 0x4C9E8C, trim: 0xE4E8DC, joint: 0xB0B8B4, rubber: 0x24457E, glow: 0x8AF0D0, } Can { speed: 1.2, lift: 1.25, } Mind { neuro: 0.26, extra: 0.68, novelty: 0.66, agree: 0.60, empathy: 0.70, }
        Art { wig: Some(&wigs::DOWN), locks: wigs::CALYPSO, hair: 0x22767C, look: looks::CALYPSO, ear: Ear::Port, cuts: &work::CALYPSO_CUTS, last: &FIN, hand: [Dab::Shell, Dab::Rubber, Dab::Second], coat: work::calypso_coat, sheet: work::calypso_sheet, bits: work::calypso, own: (0xC4BEAC, Stuff::Cloth), }),
    fem!("dahlia" "Dahlia" "Perennial" 1950.0 3.5 "Remembers every wreath, and who did not come back for theirs. Something took root in her left shoulder two springs ago. She has been told to pull it out, and says that she will."
        ["gentle" "gardener" "sly" "patient"] [Gardener Keeper] [METRO KURO YUKI SALT]
        Build { tall: 170.0, hip: 0.5, kilos: 58.0, } Paint { shell: 0x265A3E, second: 0xEADFC4, trim: 0x9A2430, joint: 0xA89868, glow: 0xF0D860, } Can { deft: 1.35, } Mind { open: 0.74, empathy: 0.72, extra: 0.40, neuro: 0.38, passion: 0.60, }
        Art { wig: Some(&wigs::DOWN), hair: 0x9E1E30, look: looks::DAHLIA, ear: Ear::Screw, cuts: &work::DAHLIA_CUTS, last: &MUDDY, hand: [Dab::Shell, Dab::Rubber, Dab::Rust], coat: work::dahlia_coat, bits: work::dahlia, own: (0x5E9A4A, Stuff::Cloth), }),
    fem!("ember" "Ember" "Number Three Works" 1500.0 4.0 "Tea, soup and a clean cup at the mouth of number three furnace, all shifts. She left the works grey. The colours are from standing where she was told to stand."
        ["warm" "hearty" "blunt" "brave"] [Cook Smith Labourer] [METRO DEEP GRAU]
        Build { tall: 173.0, mould: Some(&HALE), shoulder: 0.3, muscle: 0.55, kilos: 88.0, } Paint { shell: 0xA39F98, second: 0x4A4642, trim: 0xC07840, joint: 0xB4AEA6, glow: 0xFF6A20, } Can { lift: 1.45, guard: 0.30, hit: 1.0, } Mind { extra: 0.74, neuro: 0.22, agree: 0.60, aggro: 0.36, }
        Art { wig: Some(&wigs::UP), hair: 0xFFE2B0, look: looks::EMBER, ear: Ear::Disc, cuts: &work::EMBER_CUTS, last: &CAPPED, hand: [Dab::Second, Dab::Rubber, Dab::Second], locks: wigs::EMBER, tint: Some(work::ember_tint), coat: work::ember_coat, bits: work::ember, own: (0x3C5E9A, Stuff::Enamel), }),
    fem!("seraph" "Seraph" "Chapel Supply" 2050.0 2.0 "Put out by a chapel that could not afford a saint. Coins go in at the breastbone, and sometimes buttons, and once a note that asked her to make it stop. She has kept the note."
        ["devout" "quiet" "gentle" "stubborn"] [Priest Monk Beggar] [YUKI METRO DEEP]
        Build { tall: 178.0, mould: Some(&SPIRE), bust: -0.2, kilos: 62.0, } Paint { shell: 0xCBA44C, second: 0x7C7E86, trim: 0xE8CC78, joint: 0xC8B070, glow: 0xFFD860, } Can { hearing: 1.3, } Mind { agree: 0.80, empathy: 0.86, neuro: 0.44, extra: 0.26, self_control: 0.84, }
        Art { wig: Some(&wigs::UP_SET), locks: wigs::SERAPH, hair: 0xB7A98C, look: looks::SERAPH, ear: Ear::Screw, cuts: &work::SERAPH_CUTS, last: &SANDAL, hand: [Dab::Second, Dab::SecondDark, Dab::Second], knee: Dab::Second, own: (0xE8DCC0, Stuff::Plastic), coat: work::seraph_coat, bits: work::seraph, }),
    fem!("cobalt" "Cobalt" "Corporation Transport" 1600.0 5.5 "Fares, please, and hold tight behind. The takings are always eleven tickets short on wet days, and she would be obliged if nobody looked into it."
        ["cheerful" "bossy" "honest" "steady"] [Porter Clerk Guard] [METRO KURO]
        Build { tall: 171.0, mould: Some(&HARE), bust: 0.1, kilos: 62.0, } Paint { shell: 0x2E50A6, second: 0xE2D6B4, trim: 0xD0A448, joint: 0xB8BCC4, glow: 0xFFF0C0, } Can { hearing: 1.2, deft: 1.15, } Mind { extra: 0.76, consc: 0.72, agree: 0.64, neuro: 0.32, }
        Art { wig: Some(&wigs::UP), locks: wigs::COBALT, hair: 0x222E5C, look: looks::COBALT, ear: Ear::Grille, cuts: &work::COBALT_CUTS, last: &LEATHER, hand: [Dab::Second, Dab::Rubber, Dab::Second], left: Some(work::cobalt_punch), knee: Dab::Second, coat: work::cobalt_coat, sheet: work::cobalt_sheet, bits: work::cobalt, own: (0x5A3A26, Stuff::Cloth), }),
    fem!("nyx" "Nyx" "Small Hours" 1250.0 8.0 "Comes when everybody has gone, and is gone before they come. She has done the same nine floors for six years, and knows the people on them by their bins."
        ["quiet" "tired" "watchful" "wry"] [Caretaker Servant] [METRO KURO DEEP]
        Build { tall: 168.0, shoulder: -0.4, waist: 0.2, kilos: 55.0, } Paint { shell: 0x565B68, second: 0x31343E, trim: 0xD0D8D4, joint: 0x8E94A0, glow: 0xA060FF, } Can { sight: 1.3, hearing: 1.35, } Mind { extra: 0.16, neuro: 0.54, open: 0.64, consc: 0.76, self_control: 0.72, }
        Art { wig: Some(&wigs::DOWN), locks: wigs::NYX, hair: 0x2C2040, look: looks::NYX, ear: Ear::Grille, cuts: &work::NYX_CUTS, last: &SLIPPER, hand: [Dab::Shell, Dab::Rubber, Dab::Rubber], knee: Dab::Second, coat: work::nyx_coat, bits: work::nyx, own: (0xCDB23C, Stuff::Cloth), }),
    fem!("bronwen" "Bronwen" "Upland Dairies" 1350.0 5.0 "Up at four and in at dark. They put a number in her ear with the rest of the herd. She says that it was a mistake, and that she would rather not be the only one without."
        ["hearty" "outdoors" "gentle" "trusting"] [Dairy Herder Farmer] [DEEP METRO SALT HEARTH]
        Build { tall: 170.0, mould: Some(&HALE), hip: 0.4, muscle: 0.50, kilos: 78.0, } Paint { shell: 0xE2CFAC, second: 0x8E5832, trim: 0xE8BE20, joint: 0xA8A49C, glow: 0xFFE8A0, } Can { lift: 1.40, deft: 1.05, } Mind { agree: 0.76, neuro: 0.30, extra: 0.58, empathy: 0.72, open: 0.42, }
        Art { wig: Some(&wigs::DOWN), locks: wigs::BRONWEN, hair: 0xC8652C, look: looks::BRONWEN, ear: Ear::Screw, cuts: &work::BRONWEN_CUTS, last: &WELLY, hand: [Dab::Shell, Dab::Rubber, Dab::Shell], coat: work::bronwen_coat, sheet: work::bronwen_sheet, bits: work::bronwen, own: (0xD8622A, Stuff::Cloth), }),
    fem!("sable" "Sable" "Marten and Vole, Furriers" 2400.0 2.2 "Twenty winters in a window with somebody else's furs on, and no arms to speak of. When the shop shut she asked for hands, and the first thing she did with them was take in a coat for the woman next door."
        ["maker" "proud" "patient" "old-fashioned"] [Tailor Weaver] [METRO YUKI KURO]
        Build { tall: 174.0, waist: -0.8, bust: 0.2, kilos: 60.0, } Paint { shell: 0x3A2A24, second: 0x7A4A2A, trim: 0xC89A50, joint: 0xC0A060, glow: 0xFFD8A0, } Can { deft: 1.60, speed: 0.92, } Mind { consc: 0.80, open: 0.62, neuro: 0.46, extra: 0.34, self_control: 0.76, }
        Art { wig: Some(&wigs::UP), locks: wigs::SABLE, hair: 0x4E3122, look: looks::SABLE, ear: Ear::Screw, cuts: &work::SABLE_CUTS, last: &BUTTONED, hand: [Dab::Second, Dab::SecondDark, Dab::Second], knee: Dab::Second, coat: work::sable_coat, sheet: work::sable_sheet, bits: work::sable, own: (0xD8B830, Stuff::Cloth), }),
];

pub fn art(l: &super::Limb) -> &'static Art {
    match l.model().art { super::book::Art::Fem(a) => a, _ => &PLAIN }
}
static PLAIN: Art = ART;

// ---------------------------------------------------------------- a place on her
/// A point of the picture on her, said the way a signwriter would say it. Across, everything is counted the way one reads.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub part: Part,
    /// 0 front, 1 left, 2 back, 3 right
    pub face: u8,
    /// texels from the middle of the front, from the middle of the back, and from the middle of the side that looks outward
    pub x: f32,
    pub b: f32,
    pub o: f32,
    /// rows from the top of the part
    pub y: f32,
    pub side: f32,
}
impl At {
    pub fn of(t: &Tx) -> At {
        let u = unwrap(t.part);
        let (f, s) = (u.front, u.side);
        let per = 2.0 * (f + s);
        let g = t.gx as f32 + 0.25 + 0.5 * t.sub[0] as f32;
        let wrap = |v: f32| (v + per * 1.5).rem_euclid(per) - per * 0.5;
        let side = match t.part { Part::Arm(q) | Part::Leg(q) | Part::Foot(q) | Part::Hand(q) => q as f32, _ => 0.0 };
        let out = if side > 0.0 { 2.0 * f + 1.5 * s } else { f + 0.5 * s };
        At { part: t.part, face: t.face, x: wrap(g - f * 0.5), b: wrap(g - 1.5 * f - s), o: wrap(g - out), y: t.row as f32 + 0.25 + 0.5 * t.sub[1] as f32, side }
    }
    /// Is it the side of a limb that nobody sees?
    pub fn inner_side(&self) -> bool {
        self.side != 0.0 && self.o.abs() > 7.0
    }
    /// On a limb: from the middle of the outer side, forward.
    pub fn fore(&self) -> f32 {
        if self.side > 0.0 { self.o } else { -self.o }
    }
}
// ---------------------------------------------------------------- how they are put together

pub fn part(k: &mut Kit) {
    let a = art(&k.l);
    match k.seat {
        Seat::Head => head(k, a),
        Seat::Torso => torso(k, a),
        Seat::ArmL | Seat::ArmR => arm(k, a),
        Seat::LegL | Seat::LegR => leg(k, a),
    }
    (a.bits)(k);
}

/// A disc let into the shell until it is flush with it: a black line round it, and a slot to turn it by.
pub fn flush(k: &mut Kit, c: Vec3, out: Vec3, r: f32, face: Dab, w: W) {
    let (u, o) = (k.k, out.normalize_or(Vec3::X));
    k.hub(c, o, r, 0.14 * u, 10, Dab::Black, Dab::Black, w);
    k.hub(c + o * 0.06 * u, o, r * 0.80, 0.14 * u, 10, Dab::JointDark, face, w);
    k.plate(c + o * 0.14 * u, Vec3::new(r * 0.95, r * 0.22, r * 0.22), facing(o.cross(Vec3::Y).normalize_or(Vec3::X), o) * rz(90.0) * rx(0.0), Dab::Black, w);
}

/// The middle of the outer side of a limb at a row: where it is, and which way it looks.
fn outside(k: &Kit, r: f32) -> (Vec3, Vec3) {
    let side = k.side();
    let at = |r: f32| (if k.seat.leg() { leg_cut(k.s.leg(side, r), r) } else { arm_cut(k.s.arm(side, r), r) }).ring(0.0)[if side < 0.0 { 4 } else { 10 }];
    let (d, o) = ((at(r - 0.8) - at(r + 0.8)).normalize_or(Vec3::Y), Vec3::X * side);
    (at(r), (o - d * d.dot(o)).normalize_or(o))
}
/// A shut line, cut and not painted, along some places on a casting: each is how far round it, by the corners of a cross-section
/// (0 the middle of the front, 1 the corner of it, 3 the middle of a side, 6 the middle of the back; more than nought is their
/// left), and which row. An old one has been filled here and there.
pub fn groove(k: &mut Kit, part: Part, path: &[(f32, f32)], wide: f32, d: Dab, cast: &dyn Fn(Sec, f32) -> Sec) {
    let (side, u) = (k.side(), k.k);
    let sec = |r: f32| cast(match part { Part::Leg(_) => k.s.leg(side, r), Part::Arm(_) => k.s.arm(side, r), _ => k.s.torso(r) }, r);
    let at = |a: f32, r: f32| {
        let v = sec(r).ring(0.035 * u);
        let i = (a + 1.0).rem_euclid(12.0);
        let n = (i.floor() as usize) % 12;
        v[n].lerp(v[(n + 1) % 12], i.fract())
    };
    let mut p: Vec<(f32, f32)> = vec![path[0]];
    for w in path.windows(2) {
        let ((a0, r0), (a1, r1)) = (w[0], w[1]);
        // (it bends where the casting does)
        let mut t: Vec<f32> = (1..=((r1 - r0).abs() / 1.3).ceil().max(1.0) as i32).map(|i| i as f32 / ((r1 - r0).abs() / 1.3).ceil().max(1.0)).collect();
        if (a1 - a0).abs() > 0.01 {
            let (lo, hi) = (a0.min(a1), a0.max(a1));
            t.extend((lo.ceil() as i32..=hi.floor() as i32).map(|i| (i as f32 - a0) / (a1 - a0)).filter(|t| *t > 0.02 && *t < 0.98));
        }
        t.sort_by(|a, b| a.total_cmp(b));
        p.extend(t.into_iter().map(|t| (a0 + (a1 - a0) * t, r0 + (r1 - r0) * t)));
    }
    let gone = (shell::age(&k.l) - 1.6).max(0.0) * 0.22;
    let uv = k.dab(d) + Vec2::splat(2.0);
    for w in p.windows(2) {
        let ((a0, r0), (a1, r1)) = (w[0], w[1]);
        if k.r.f32() < gone {
            continue;
        }
        let (p, q, m) = (at(a0, r0), at(a1, r1), sec((r0 + r1) * 0.5));
        let mid = (p + q) * 0.5;
        // which way the casting faces there
        let (a, r) = ((a0 + a1) * 0.5, (r0 + r1) * 0.5);
        let n = { let e = (at(a + 0.05, r) - at(a - 0.05, r)).cross(at(a, r + 0.1) - at(a, r - 0.1)).normalize_or(Vec3::NEG_Z); if e.dot(mid - Vec3::new(m.cx, mid.y, m.cz + (m.hb - m.hf) * 0.5)) < 0.0 { -e } else { e } };
        let x = (q - p).cross(n).normalize_or(Vec3::X) * wide * 0.5;
        let on = |p: Vec3, r: f32| match part { Part::Leg(_) => k.w_leg(r), Part::Arm(_) => k.w_arm(r), _ => k.w_torso(p) };
        let (w0, w1) = (on(p, r0), on(q, r1));
        let mk = |p: Vec3, w: W, c: f32| V { p, uv: uv + Vec2::new(c, 0.0), w, c: WHITE };
        let v = [mk(p - x, w0, 0.0), mk(q - x, w1, 0.0), mk(q + x, w1, 1.0), mk(p + x, w0, 1.0)];
        if (v[2].p - v[0].p).cross(v[3].p - v[1].p).dot(n) >= 0.0 { k.b.quad(v[0], v[1], v[2], v[3]) } else { k.b.quad(v[3], v[2], v[1], v[0]) }
    }
}
/// The same on both sides of a body.
pub fn grooves(k: &mut Kit, part: Part, path: &[(f32, f32)], wide: f32, d: Dab, cast: &dyn Fn(Sec, f32) -> Sec) {
    groove(k, part, path, wide, d, cast);
    // (unless it lies across the middle already)
    if path.iter().any(|p| p.0.abs() > 0.01 && (p.0.abs() - 6.0).abs() > 0.01) && !path.iter().any(|p| p.0 < -0.01 || p.0 > 6.01) {
        let m: Vec<(f32, f32)> = path.iter().map(|(a, r)| (-a, *r)).collect();
        groove(k, part, &m, wide, d, cast);
    }
}
/// On a limb: from the middle of the outer side of it, forward.
pub fn along_limb(k: &mut Kit, part: Part, path: &[(f32, f32)], wide: f32, d: Dab, cast: &dyn Fn(Sec, f32) -> Sec) {
    let s = k.side();
    let m: Vec<(f32, f32)> = path.iter().map(|(a, r)| (-s * (3.0 - a), *r)).collect();
    groove(k, part, &m, wide, d, cast);
}

/// Pleated rubber between two castings, a little inside the outline of the body, whatever shape that has there.
fn gaiter(k: &mut Kit, r0: f32, r1: f32, pleats: usize, out: f32, deep: f32, cast: &dyn Fn(Sec, f32) -> Sec) {
    let uv = k.dab(Dab::Rubber);
    let n = pleats * 2;
    let ring = |i: usize| { let r = r0 + (r1 - r0) * i as f32 / n as f32; cast(k.s.torso(r), r).ring(-out - if i % 2 == 0 { deep } else { 0.0 }) };
    for i in 0..n {
        let (p, q) = (ring(i), ring(i + 1));
        // (the upper side of a pleat has the light, the under side has none)
        let c = if i % 2 == 0 { [255; 4] } else { [150, 150, 154, 255] };
        for j in 0..12 {
            let e = (j + 1) % 12;
            let v = |p: Vec3, x: f32, y: f32| V { p, uv: uv + Vec2::new(x, y), w: k.w_torso(p), c };
            let (x, y) = ((j % 5) as f32 * 1.3, (i % 3) as f32 * 2.0);
            k.b.quad(v(p[j], x, y), v(q[j], x, y + 1.6), v(q[e], x + 1.3, y + 1.6), v(p[e], x + 1.3, y));
        }
    }
}

/// A casting whose lower edge is not straight: `to` says how many rows down it goes at each of the twelve points round it. Its
/// ends are turned in, by `lip`.
pub fn hemmed(k: &mut Kit, part: Part, from: f32, to: &[f32; 12], lip: f32, cast: &dyn Fn(Sec, f32) -> Sec) {
    let un = Layer::Skin.uv(unwrap(part));
    let (f, s, e) = (un.front, un.side, 0.5);
    let cols = [e, f * 0.5, f - e, f + e, f + s * 0.5, f + s - e, f + s + e, f + s + f * 0.5, 2.0 * f + s - e, 2.0 * f + s + e, 2.0 * f + s * 1.5, 2.0 * (f + s) - e, 2.0 * (f + s) - 0.02];
    let side = k.side();
    let sec = |r: f32| match part { Part::Leg(_) => k.s.leg(side, r), Part::Arm(_) => k.s.arm(side, r), _ => k.s.torso(r) };
    let max = crate::body::paint::rows_of(part) as f32 - 0.03;
    let n = 9;
    let row = |i: usize, j: usize| { let (a, b) = (from, to[j]); if i == 0 { a } else if i == n { b } else { a + 0.42 + (b - a - 0.84) * (i - 1) as f32 / (n - 2) as f32 } };
    let inside = shell::open(&k.l);
    for dark in [false, true] {
        if dark && !inside {
            break;
        }
        let at = |i: usize, j: usize| {
            let r = row(i, j);
            let p = cast(sec(r), r).ring(if i == 0 || i == n { -lip } else { 0.0 } - if dark { 0.13 * k.k } else { 0.0 })[j];
            (p, r.min(max))
        };
        let mut v = Vec::with_capacity(n * 48);
        for i in 0..n {
            for j in 0..12 {
                let g = (j + 1) % 12;
                for (i, j, c) in [(i, j, cols[j]), (i + 1, j, cols[j]), (i + 1, g, cols[j + 1]), (i, g, cols[j + 1])] {
                    let (p, r) = at(i, j);
                    let w = match part { Part::Leg(_) => k.w_leg(r), Part::Arm(_) => k.w_arm(r), _ => k.w_torso(p) };
                    v.push(V { p, uv: Vec2::new(un.x + c, un.y + r), w, c: if dark { [34, 31, 30, 255] } else { WHITE } });
                }
            }
        }
        k.b.v.extend(v);
    }
}

pub fn cut(q: Sec, r: f32) -> Sec {
    Kit::cast(q, if r < 1.5 { 0.60 } else if r < 9.0 { 0.44 } else if r < 13.0 { 0.50 } else { 0.56 }, 0.03)
}
/// An arm: the shoulder is the end of it, rounded off.
pub fn arm_cut(q: Sec, r: f32) -> Sec {
    let g = if r < 1.7 { (1.0 - (1.0 - r / 1.7).powi(2) * 0.72).max(0.2).sqrt() } else { 1.0 };
    Kit::cast(Sec { hw: q.hw * g, hf: q.hf * g, hb: q.hb * g, y: q.y + (1.7 - r).max(0.0) * 0.074 * q.hw, ..q }, 0.44, 0.02)
}
pub fn leg_cut(q: Sec, _: f32) -> Sec {
    Kit::cast(q, 0.48, 0.04)
}
/// Where the ribs end and the hips begin.
pub const RIBS: f32 = 9.9;
pub const HIPS: f32 = 12.2;

fn torso(k: &mut Kit, a: &Art) {
    let (u, s) = (k.k, k.s);
    let (open, whole) = (shell::open(&k.l), shell::age(&k.l) < 3.3);
    if open {
        k.torso_frame(Works::Fibre);
    }
    neck(k, a);
    let lip = 0.22 * u;
    let edge = |r: f32| if (r - RIBS).abs() < 0.01 { -lip } else { 0.0 };
    k.shell_of(Part::Torso, 0.0, RIBS, &edge, &cut);
    if whole {
        k.lid_of(&cut(s.torso(0.0), 0.0), 0.0, true, Dab::ShellLight, W::one(B::Chest));
        k.lid_of(&cut(s.torso(RIBS), RIBS), -lip, false, Dab::Black, W::one(B::Chest));
    }
    // (it is left out when there is less of her than that)
    if shell::age(&k.l) < 4.2 {
        gaiter(k, RIBS - 0.25, HIPS + 0.25, 4, 0.34 * u, 0.34 * u, &cut);
    }
    // over each thigh the lower casting runs up like the wing of a car over a wheel
    const HEM: [f32; 12] = [18.9, 19.96, 18.9, 18.35, 18.05, 18.4, 19.1, 19.96, 19.1, 18.4, 18.05, 18.35];
    hemmed(k, Part::Torso, HIPS, &HEM, lip, &cut);
    if !k.clad.chest || !k.clad.hips {
        for l in a.cuts.ribs.iter().chain(a.cuts.hips) {
            grooves(k, Part::Torso, l, a.cuts.wide * u, a.cuts.dab, &cut);
        }
    }
    if whole {
        k.lid_of(&cut(s.torso(HIPS), HIPS), -lip, true, Dab::ShellDark, W::one(B::Pelvis));
        k.lid_of(&cut(s.torso(17.9), 17.9), -0.5 * u, false, Dab::Black, W::one(B::Pelvis));
        // and between them there is rubber
        let q = s.torso(19.0);
        k.hull(Vec3::new(0.0, q.y, (q.hb - q.hf) * 0.42), Quat::IDENTITY, &[[1.6 * u, 1.7 * u, q.hf * 0.92, 0.0, 0.0], [-0.4 * u, 1.35 * u, q.hf * 0.86, 0.0, 0.0], [-1.0 * u, 0.8 * u, q.hf * 0.62, 0.0, 0.0]], 0.4, Dab::Rubber, &|_| W::one(B::Pelvis));
    }
    for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let at = s.arm_at(side);
        let out = Vec3::X * side;
        let c = Vec3::new(side * (s.torso(2.4).hw - 0.14 * u), at.joint + 0.12 * u, -0.05 * u);
        k.boss(c, out, 2.35 * u, 2.45 * u, 0.80 * u, 0.26 * u, Dab::Black, W::one(B::Chest));
        if k.bare[1 + i] {
            k.socket(c + out * 0.30 * u, out, 1.05 * u, W::one(B::Chest));
        }
        let l = s.leg_at(side);
        if k.bare[3 + i] {
            k.socket(Vec3::new(side * l.x, s.torso(18.6).y, 0.0), Vec3::NEG_Y, 1.5 * u, W::one(B::Pelvis));
        }
    }
    if k.bare[0] {
        k.socket(Vec3::new(0.0, s.neck(1.75).y - 0.05 * u, 0.35 * u), Vec3::Y, s.neck_r * 0.90, W::one(B::Neck));
    }
}

fn neck(k: &mut Kit, a: &Art) {
    let (u, s) = (k.k, k.s);
    let tube = |q: Sec, _: f32| { let m = q.hw; Sec { cz: 0.35 * u, hw: m * 0.94, hf: m * 0.92, hb: m * 0.92, ch: m * 0.50, bu: 0.0, ..q } };
    // (with no head on it, it ends where the head would begin)
    let from = if k.bare[0] { 1.75 } else { 0.0 };
    let (top, low) = (s.neck(from).y, s.neck(4.0).y);
    match a.neck {
        Neck::Shell => {
            k.shell_of(Part::Neck, from, 4.0, &|_| 0.0, &tube);
            // where it goes into the shoulders
            let q = tube(s.neck(3.0), 0.0);
            k.hull(Vec3::new(0.0, s.shoulder + 0.12 * u, 0.30 * u), Quat::IDENTITY, &[[0.16 * u, q.hw * 1.10, q.hw * 1.08, 0.0, 0.0], [-0.30 * u, q.hw * 1.24, q.hw * 1.20, 0.0, 0.0]], 0.52, Dab::Black, &|_| W::one(B::Chest));
        }
        Neck::Pleats | Neck::Rings => {
            let r = s.neck_r;
            let c = |y: f32| Vec3::new(0.0, y, 0.35 * u);
            if a.neck == Neck::Pleats {
                k.bellows(c(top), c(low), r * 0.88, 0.22 * u, 5, &|t| W::mix(B::Neck, B::Chest, t * 1.4 - 0.4));
            } else {
                k.cone2(c(top), c(low), r * 0.70, r * 0.74, 10, Dab::Black, Dab::Black, W::one(B::Neck), W::one(B::Chest));
                for i in 0..5 {
                    let y = s.shoulder - 0.05 * u + (s.chin + 0.10 * u - s.shoulder) * i as f32 / 4.0;
                    k.collar(c(y), Vec3::Y, r * (0.90 + 0.05 * (4 - i) as f32), 0.30 * u, Dab::Joint, W::mix(B::Chest, B::Neck, i as f32 / 4.0));
                }
            }
        }
    }
}

fn arm(k: &mut Kit, a: &Art) {
    let l = k.arm();
    let u = k.k;
    let [_, up, fo, ha, ..] = l.upper;
    let side = k.side();
    let p = Part::Arm(side as i8);
    let open = shell::open(&k.l);
    if open {
        k.arm_frame(Works::Fibre);
    }
    let out = Vec3::X * side;
    let cast = arm_cut;
    let (r1, r2, r3) = (8.85f32, 10.15f32, 18.9f32);
    let end = |r: f32| if (r - r1).abs() < 0.01 || (r - r2).abs() < 0.01 || r > r3 - 0.01 { -0.20 * u } else { 0.0 };
    k.shell_of(p, 0.0, r1, &end, &cast);
    k.lid_of(&cast(k.s.arm(side, 0.0), 0.0), 0.0, true, Dab::ShellLight, W::one(up));
    k.lid_of(&cast(k.s.arm(side, r1), r1), -0.20 * u, false, Dab::Black, W::one(up));
    let q = cast(k.s.arm(side, 1.75), 1.75);
    let (c, o) = outside(k, 1.95);
    flush(k, c, o, 0.74 * u, Dab::Shell, W::one(up));
    // and what goes into her: one sees it when it has come out
    let c = Vec3::new(q.cx - out.x * (q.hw - 0.05 * u), l.shoulder.y + 0.10 * u, 0.0);
    k.hub(c - out * 0.14 * u, out, 0.86 * u, 0.42 * u, 10, Dab::Rubber, Dab::Black, W::one(up));
    k.hub(c - out * 0.44 * u, out, 0.44 * u, 0.50 * u, 8, Dab::Joint, Dab::JointDark, W::one(up));
    // the elbow: rubber, and a disc on the outside of it
    let q = k.s.arm(side, 9.5);
    k.hub(l.elbow, Vec3::X, q.hf * 0.86, q.hw * 1.84, 10, Dab::Rubber, Dab::Black, W::one(fo));
    k.hub(l.elbow + Vec3::Y * 0.1 * u, Vec3::Y, q.hw * 0.80, 1.5 * u, 10, Dab::Black, Dab::Black, W::one(fo));
    flush(k, l.elbow + out * q.hw * 0.94, out, 0.62 * u, Dab::Joint, W::one(fo));
    k.shell_of(p, r2, r3, &end, &cast);
    k.lid_of(&cast(k.s.arm(side, r2), r2), -0.20 * u, true, Dab::Black, W::one(fo));
    k.lid_of(&cast(k.s.arm(side, r3), r3), -0.20 * u, false, Dab::Black, W::one(fo));
    for l in a.cuts.arm {
        along_limb(k, p, l, a.cuts.wide * u, a.cuts.dab, &cast);
    }
    let w = l.wrist + Vec3::Y * 0.40 * u;
    let q = k.s.arm(side, 19.4);
    k.hull(w, Quat::IDENTITY, &[[0.34 * u, q.hw * 0.86, q.hf * 0.86, 0.0, 0.0], [-0.34 * u, q.hw * 0.90, q.hf * 0.90, 0.0, 0.0]], 0.5, Dab::Rubber, &|_| W::one(ha));
    let palm = l.wrist + Vec3::Y * 0.16 * u;
    match a.left {
        Some(f) if k.l.seat == Seat::ArmL => {
            hand(k, palm, l.hand, a.hand, 1);
            f(k, palm, l.hand);
        }
        _ => hand(k, palm, l.hand, a.hand, 0),
    }
}

/// Long hands, and dark inside: five fingers in three pieces, a plate over the back of each, and a palm that grips. `skip`: so
/// many of them, from the front, are somebody else's business; and with any of them goes the thumb.
pub fn hand(k: &mut Kit, wrist: Vec3, long: f32, [skin, palm, tip]: [Dab; 3], skip: usize) {
    let [_, _, _, ha, fi, th] = B::arm(k.side());
    // (a left hand on the right has its thumb behind)
    let fore = k.side() * k.made();
    let side = k.side();
    let g = long / 4.7;
    // the palm is rubber; over the back of it lies a shell
    k.hull(wrist, Quat::IDENTITY, &[[0.0, 0.36 * g, 0.58 * g, 0.0, 0.0], [-0.42 * g, 0.42 * g, 0.80 * g, 0.0, 0.0], [-1.50 * g, 0.38 * g, 1.06 * g, 0.0, 0.0], [-1.80 * g, 0.30 * g, 1.00 * g, 0.0, 0.0]], 0.34, palm, &|_| W::one(ha));
    k.hull(wrist, Quat::IDENTITY, &[[-0.06 * g, 0.12 * g, 0.50 * g, side * 0.34 * g, 0.0], [-0.44 * g, 0.18 * g, 0.80 * g, side * 0.42 * g, 0.0], [-1.40 * g, 0.18 * g, 1.10 * g, side * 0.38 * g, 0.0], [-1.72 * g, 0.12 * g, 1.02 * g, side * 0.32 * g, 0.0]], 0.40, skin, &|_| W::one(ha));
    let top = wrist.y - 1.82 * g;
    const JOINT: [[f32; 3]; 4] = [[1.02, 0.70, 0.58], [1.14, 0.78, 0.62], [1.04, 0.72, 0.58], [0.80, 0.56, 0.48]];
    for (i, len) in JOINT.iter().enumerate().skip(skip) {
        let z = (-0.80 + 0.535 * i as f32) * g * fore;
        let r = [0.225, 0.235, 0.225, 0.195][i] * g;
        let (mut y, mut x) = (top, wrist.x);
        for (j, l) in len.iter().enumerate() {
            let l = l * g;
            let lean = -side * [0.05, 0.19, 0.36][j];
            let (a, b) = (r * (1.0 - 0.08 * j as f32), r * [0.94, 0.84, 0.62][j]);
            let q = Quat::from_rotation_z(-lean);
            let c = Vec3::new(x + lean * l * 0.5, y - l * 0.5, z);
            // each piece a little eight-sided cone, with rubber showing between it and the next, and on the inside of it
            k.hull(c, q, &[[l * 0.45, a, a, 0.0, 0.0], [-l * 0.45, b, b, 0.0, 0.0]], 0.5, if j == 2 { tip } else { skin }, &|_| W::one(fi));
            k.plate(c + q * Vec3::new(-side * a * 0.62, 0.0, 0.0), Vec3::new(a * 1.0, l * 0.98, a * 1.30), q, palm, W::one(fi));
            x += lean * l;
            y -= l;
        }
    }
    if skip > 0 {
        return;
    }
    let b = Vec3::new(wrist.x - side * 0.10 * g, wrist.y - 0.58 * g, -0.74 * g * fore);
    let d = Vec3::new(-side * 0.12, -0.82, -0.56 * fore).normalize();
    k.ball(b, Vec3::splat(0.32 * g), palm, W::one(ha));
    let mut at = b + d * 0.12 * g;
    for (l, a, z) in [(1.02f32, 0.25f32, 0.24f32), (0.82, 0.235, 0.155)] {
        k.hull(at + d * l * 0.5 * g, along(-d), &[[l * 0.46 * g, a * g, a * g, 0.0, 0.0], [-l * 0.46 * g, z * g, z * g, 0.0, 0.0]], 0.5, if l < 1.0 { tip } else { skin }, &|_| W::one(th));
        k.plate(at + d * l * 0.5 * g - Vec3::X * side * a * 0.55 * g, Vec3::new(a * 1.0 * g, l * 0.98 * g, a * 1.2 * g), along(-d), palm, W::one(th));
        at += d * l * g;
    }
}

fn leg(k: &mut Kit, a: &Art) {
    let l = k.leg();
    let u = k.k;
    let [th, sh, ft, _] = l.bones;
    let side = k.side();
    let p = Part::Leg(side as i8);
    let out = Vec3::X * side;
    let open = shell::open(&k.l);
    if open {
        k.leg_frame(Works::Fibre);
    }
    let cast = leg_cut;
    let (r0, r1, r2, r3) = (0.7f32, 11.5f32, 13.35f32, 24.5f32);
    let end = |r: f32| if r < r0 + 0.01 || (r - r1).abs() < 0.01 || (r - r2).abs() < 0.01 || r > r3 - 0.01 { -0.20 * u } else { 0.0 };
    k.ball(Vec3::new(k.s.leg(side, 1.0).cx, l.hip.y - 0.4 * u, 0.0), Vec3::splat(if open { 1.2 } else { 1.7 } * u), Dab::Rubber, W::one(th));
    k.shell_of(p, r0, r1, &end, &cast);
    k.lid_of(&cast(k.s.leg(side, r0), r0), -0.20 * u, true, Dab::Black, W::one(th));
    k.lid_of(&cast(k.s.leg(side, r1), r1), -0.20 * u, false, Dab::Black, W::one(th));
    let (c, o) = outside(k, 3.6);
    flush(k, c, o, 0.80 * u, Dab::Shell, W::one(th));
    // the knee: rubber across it, a disc at the side, and a cap over the front that belongs to the shin
    let q = k.s.leg(side, 12.4);
    let mid = Vec3::new(q.cx, l.knee.y, (q.hb - q.hf) * 0.5);
    k.hub(mid, Vec3::X, (q.hf + q.hb) * 0.445, q.hw * 1.84, 10, Dab::Rubber, Dab::Black, W::one(sh));
    k.hub(mid, Vec3::Y, q.hw * 0.84, 2.1 * u, 10, Dab::Black, Dab::Black, W::one(sh));
    flush(k, mid + out * q.hw * 0.94, out, 0.72 * u, Dab::Joint, W::one(sh));
    k.boss(mid + Vec3::new(0.0, -0.05 * u, -(q.hf + q.hb) * 0.47), Vec3::new(0.0, 0.10, -1.0), 2.1 * u, q.hw * 1.36, 0.42 * u, 0.22 * u, a.knee, W::one(sh));
    // (what is behind the guard of a sprung one is the spring)
    let guard = |q: Sec, r: f32| { let g = if a.sprung { let t = ((r - 13.8) / 0.9).clamp(0.0, 1.0).min(((23.2 - r) / 0.9).clamp(0.0, 1.0)); 1.0 - 0.74 * t } else { 1.0 }; leg_cut(Sec { hb: q.hb * g, ..q }, r) };
    if a.sprung {
        spring(k, side, sh);
    }
    let cast = guard;
    k.shell_of(p, r2, r3, &end, &cast);
    k.lid_of(&cast(k.s.leg(side, r2), r2), -0.20 * u, true, Dab::Black, W::one(sh));
    k.lid_of(&cast(k.s.leg(side, r3), r3), -0.20 * u, false, Dab::Black, W::one(sh));
    for l in a.cuts.leg {
        along_limb(k, p, l, a.cuts.wide * u, a.cuts.dab, &leg_cut);
    }
    let an = Vec3::new(k.s.leg(side, 24.6).cx, l.ankle.y - 0.05 * u, 0.0);
    k.ball(an, Vec3::new(0.86, 0.86, 0.92) * u, Dab::Rubber, W::one(ft));
    if !k.clad.shoes {
        foot(k, a.last);
    }
}

/// What throws her forward: a rod in a sleeve, and a coil round it.
fn spring(k: &mut Kit, side: f32, sh: B) {
    let u = k.k;
    let at = |k: &Kit, r: f32| { let q = k.s.leg(side, r); Vec3::new(q.cx, q.y, q.hb * 0.34) };
    let (a, b) = (at(k, 14.0), at(k, 23.0));
    k.piston(a, b, 0.42 * u, W::one(sh), W::one(sh));
    let (c, d) = (a.lerp(b, 0.10), a.lerp(b, 0.82));
    k.coil(c, d, 0.92 * u, 6.0, 0.20 * u, Dab::Joint, W::one(sh));
    for p in [c, d] {
        k.hub(p, a - b, 1.08 * u, 0.24 * u, 10, Dab::Black, Dab::Black, W::one(sh));
    }
}

/// Feet and shoes are one thing: nobody expected them to be taken off.
pub fn foot(k: &mut Kit, l: &Last) {
    let g = k.leg();
    let side = k.side();
    let [_, sh, ft, toe] = g.bones;
    let z0 = k.rest.at(toe).z;
    let u = k.k;
    let on = move |p: Vec3| W::mix(ft, toe, ((z0 - p.z) / (1.2 * u) + 0.5).clamp(0.0, 1.0));
    let c = Vec3::new(k.s.leg(side, 25.0).cx, g.sole, 0.0);
    let (long, wide, high) = (g.foot / 7.0, g.wide / 3.0, (g.ankle.y - g.sole) / 3.0);
    let lie = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let slices = |v: &[[f32; 4]]| -> Vec<[f32; 5]> { v.iter().map(|[z, w, top, low]| [z * long, w * wide, (top - low) * high * 0.5, 0.0, -(top + low) * high * 0.5]).collect() };
    k.hull(c, lie, &slices(l.up), l.corner, l.dabs[0], &on);
    if !l.sole.is_empty() {
        k.hull(c, lie, &slices(l.sole), 0.4, l.dabs[1], &on);
    }
    let [z, w, h, d] = l.heel;
    if h > 0.0 {
        k.wedge(c + Vec3::new(0.0, h * 0.5 * high, z * long), Vec3::new(w * 2.0 * wide, h * high, d * long), Quat::IDENTITY, Vec2::new(0.82, 0.78), l.dabs[1], W::one(ft));
    }
    if l.shaft < 24.0 {
        let q = |r: f32, t: f32| { let q = k.s.leg(side, r); [q.y - c.y, q.hw + t * u, (q.hf + q.hb) * 0.5 + t * u, 0.0, (q.hb - q.hf) * 0.5] };
        let v = [q(l.shaft, l.flare - 0.14), q(l.shaft + 0.5, l.flare), q((l.shaft + 24.5) * 0.5, 0.10 + l.flare * 0.4), q(24.3, 0.22), q(25.4, 0.36)];
        k.hull(c, Quat::IDENTITY, &v, 0.46, l.dabs[2], &|_| W::one(sh));
    }
}
const UP: [Dab; 3] = [Dab::Second, Dab::Black, Dab::Second];
/// A court shoe: cut low, with a heel one could walk in.
pub static COURT: Last = Last {
    up: &[[1.70, 0.62, 2.55, 0.92], [1.10, 0.86, 2.75, 0.86], [0.10, 0.90, 2.30, 0.60], [-1.30, 1.10, 1.62, 0.26], [-2.70, 1.20, 1.14, 0.08], [-4.10, 0.92, 0.82, 0.05], [-5.10, 0.44, 0.50, 0.08]],
    sole: &[[-1.4, 1.04, 0.24, 0.0], [-2.8, 1.22, 0.14, 0.0], [-4.2, 0.90, 0.12, 0.0], [-5.0, 0.42, 0.14, 0.0]],
    heel: [1.16, 0.46, 1.0, 0.95], corner: 0.44, shaft: 26.0, flare: 0.0, dabs: UP,
};
/// One that nobody could: high, and pointed.
pub static PUMP: Last = Last {
    up: &[[1.62, 0.50, 2.85, 1.50], [1.10, 0.74, 3.00, 1.46], [0.20, 0.78, 2.40, 1.16], [-1.10, 0.98, 1.62, 0.52], [-2.50, 1.12, 1.04, 0.10], [-4.00, 0.80, 0.74, 0.05], [-5.35, 0.20, 0.42, 0.08]],
    sole: &[[-1.7, 0.98, 0.22, 0.0], [-2.7, 1.12, 0.12, 0.0], [-4.1, 0.78, 0.10, 0.0], [-5.2, 0.20, 0.14, 0.0]],
    heel: [1.22, 0.27, 1.62, 0.60], corner: 0.46, shaft: 26.0, flare: 0.0, dabs: [Dab::Second, Dab::Trim, Dab::Second],
};
/// Laced, white, and thick underneath: for whoever stands.
pub static WARD: Last = Last {
    up: &[[1.70, 0.84, 2.60, 0.50], [0.90, 1.02, 2.80, 0.50], [-0.20, 1.06, 2.50, 0.50], [-1.60, 1.20, 1.86, 0.50], [-3.00, 1.28, 1.44, 0.50], [-4.20, 1.10, 1.20, 0.50], [-4.90, 0.72, 0.92, 0.52]],
    sole: &[[1.86, 0.96, 0.56, 0.0], [0.4, 1.02, 0.56, 0.0], [-1.6, 1.24, 0.56, 0.0], [-3.2, 1.36, 0.56, 0.0], [-4.4, 1.14, 0.56, 0.0], [-5.1, 0.72, 0.56, 0.08]],
    heel: [0.0; 4], corner: 0.42, shaft: 26.0, flare: 0.0, dabs: [Dab::ShellLight, Dab::Second, Dab::Second],
};
/// A foot like a spring, and two pads for it to land on.
pub static RUNNER: Last = Last {
    up: &[[1.40, 0.62, 2.70, 1.40], [0.70, 0.86, 2.80, 1.24], [-0.60, 0.98, 2.24, 1.10], [-2.20, 1.12, 1.56, 0.74], [-3.80, 1.06, 1.20, 0.56], [-4.90, 0.62, 1.06, 0.66]],
    sole: &[[-1.5, 0.92, 0.74, 0.34], [-2.4, 1.16, 0.70, 0.0], [-3.9, 1.14, 0.62, 0.0], [-4.9, 0.78, 0.74, 0.16], [-5.5, 0.44, 0.96, 0.52]],
    heel: [1.02, 0.66, 1.30, 1.20], corner: 0.40, shaft: 26.0, flare: 0.0, dabs: [Dab::Shell, Dab::Black, Dab::Second],
};
/// A wooden sole, and leather nailed to the edge of it.
pub static CLOG: Last = Last {
    up: &[[1.30, 0.88, 2.20, 0.86], [0.30, 1.02, 2.50, 0.86], [-1.20, 1.18, 2.20, 0.86], [-2.90, 1.30, 1.78, 0.86], [-4.20, 1.12, 1.50, 0.88], [-4.95, 0.66, 1.26, 0.98]],
    sole: &[[1.90, 0.94, 0.94, 0.0], [0.70, 0.98, 0.92, 0.0], [0.45, 0.98, 0.92, 0.34], [-1.70, 1.14, 0.90, 0.34], [-2.00, 1.24, 0.90, 0.0], [-4.10, 1.20, 0.90, 0.0], [-5.10, 0.68, 1.02, 0.42]],
    heel: [0.0; 4], corner: 0.40, shaft: 26.0, flare: 0.0, dabs: [Dab::Second, Dab::Rust, Dab::Second],
};
/// A boot to the ankle, laced.
pub static BOOT: Last = Last {
    up: &[[1.62, 0.78, 2.70, 0.66], [0.90, 0.98, 2.90, 0.60], [-0.20, 1.02, 2.70, 0.44], [-1.60, 1.16, 1.90, 0.30], [-3.00, 1.24, 1.44, 0.28], [-4.30, 1.02, 1.16, 0.28], [-5.05, 0.60, 0.84, 0.32]],
    sole: &[[0.0, 0.98, 0.40, 0.14], [-1.6, 1.18, 0.34, 0.0], [-3.1, 1.32, 0.32, 0.0], [-4.4, 1.06, 0.32, 0.0], [-5.2, 0.60, 0.40, 0.04]],
    heel: [1.02, 0.84, 0.66, 1.40], corner: 0.42, shaft: 20.6, flare: 0.22, dabs: UP,
};
/// The same in leather, and the same again in the shade of whatever she is.
pub static LEATHER: Last = Last { dabs: [Dab::Own, Dab::Black, Dab::Own], ..BOOT };
pub static MUDDY: Last = Last { dabs: [Dab::Rust, Dab::Black, Dab::Rust], ..BOOT };
pub static BUTTONED: Last = Last { dabs: [Dab::ShellDark, Dab::Black, Dab::ShellDark], ..BOOT };
/// One for furnaces: a cap on the toe, and nothing that could melt.
pub static CAPPED: Last = Last {
    up: &[[1.70, 0.84, 2.70, 0.56], [0.90, 1.02, 2.90, 0.54], [-0.40, 1.08, 2.64, 0.46], [-1.80, 1.18, 1.92, 0.44], [-2.40, 1.30, 1.88, 0.44], [-3.90, 1.22, 1.66, 0.44], [-4.85, 0.86, 1.26, 0.48]],
    sole: &[[1.80, 0.90, 0.56, 0.0], [0.2, 1.02, 0.54, 0.0], [-2.0, 1.26, 0.52, 0.0], [-4.1, 1.22, 0.52, 0.0], [-5.1, 0.82, 0.58, 0.08]],
    heel: [0.0; 4], corner: 0.40, shaft: 19.4, flare: 0.14, dabs: UP,
};
/// Wellingtons, to under the knee.
pub static WELLY: Last = Last {
    up: &[[1.70, 0.84, 2.70, 0.38], [0.90, 1.02, 2.90, 0.34], [-0.40, 1.06, 2.50, 0.32], [-1.80, 1.16, 1.80, 0.28], [-3.20, 1.22, 1.44, 0.26], [-4.40, 1.02, 1.18, 0.26], [-5.05, 0.62, 0.90, 0.30]],
    sole: &[[1.76, 0.92, 0.42, 0.0], [0.2, 1.02, 0.40, 0.0], [-2.0, 1.22, 0.38, 0.0], [-3.6, 1.26, 0.38, 0.0], [-4.7, 0.96, 0.38, 0.0], [-5.2, 0.60, 0.44, 0.06]],
    heel: [0.0; 4], corner: 0.44, shaft: 16.4, flare: 0.16, dabs: UP,
};
/// Felt, so that nobody hears her.
pub static SLIPPER: Last = Last {
    up: &[[1.76, 0.90, 1.90, 0.18], [0.90, 1.08, 2.10, 0.12], [-0.40, 1.14, 2.00, 0.10], [-1.80, 1.28, 1.60, 0.08], [-3.20, 1.36, 1.30, 0.08], [-4.40, 1.20, 1.06, 0.08], [-5.00, 0.80, 0.80, 0.12]],
    sole: &[[1.80, 0.92, 0.18, 0.0], [-1.8, 1.30, 0.14, 0.0], [-3.4, 1.40, 0.14, 0.0], [-5.0, 0.84, 0.16, 0.0]],
    heel: [0.0; 4], corner: 0.50, shaft: 26.0, flare: 0.0, dabs: UP,
};
/// A man's shoe, resoled.
pub static BROGUE: Last = Last {
    up: &[[1.72, 0.72, 2.40, 0.62], [1.00, 0.96, 2.60, 0.58], [-0.10, 1.00, 2.36, 0.44], [-1.40, 1.12, 1.80, 0.30], [-2.80, 1.22, 1.36, 0.28], [-4.20, 1.04, 1.04, 0.26], [-5.20, 0.62, 0.78, 0.30]],
    sole: &[[0.2, 0.96, 0.44, 0.18], [-1.4, 1.16, 0.34, 0.0], [-2.9, 1.28, 0.30, 0.0], [-4.3, 1.08, 0.30, 0.0], [-5.3, 0.62, 0.36, 0.02]],
    heel: [1.06, 0.82, 0.62, 1.30], corner: 0.42, shaft: 26.0, flare: 0.0, dabs: UP,
};
/// Broad at the toe, and webbed: it is only half a shoe.
pub static FIN: Last = Last {
    up: &[[1.50, 0.76, 2.30, 0.30], [0.60, 0.98, 2.50, 0.16], [-0.60, 1.06, 1.96, 0.12], [-2.00, 1.26, 1.24, 0.10], [-3.40, 1.60, 0.78, 0.08], [-4.80, 1.96, 0.50, 0.06], [-5.90, 2.02, 0.32, 0.08], [-6.30, 1.70, 0.26, 0.12]],
    sole: &[[1.50, 0.80, 0.24, 0.0], [-1.4, 1.10, 0.16, 0.0], [-3.2, 1.50, 0.12, 0.0], [-4.4, 1.70, 0.10, 0.0]],
    heel: [0.0; 4], corner: 0.30, shaft: 26.0, flare: 0.0, dabs: [Dab::Second, Dab::Rubber, Dab::Second],
};
/// Whatever came out of the mould.
pub static POURED: Last = Last {
    up: &[[1.66, 0.80, 2.50, 0.0], [0.80, 1.04, 2.70, 0.0], [-0.40, 1.08, 2.20, 0.0], [-1.90, 1.22, 1.54, 0.0], [-3.40, 1.24, 1.10, 0.0], [-4.60, 0.98, 0.84, 0.0], [-5.10, 0.60, 0.60, 0.02]],
    sole: &[], heel: [0.0; 4], corner: 0.46, shaft: 26.0, flare: 0.0, dabs: [Dab::Shell, Dab::ShellDark, Dab::Shell],
};
/// Four inches of sole with a light in it.
pub static PLATFORM: Last = Last {
    up: &[[1.66, 0.88, 2.90, 1.10], [0.80, 1.08, 3.10, 1.10], [-0.40, 1.12, 2.90, 1.10], [-1.80, 1.24, 2.30, 1.10], [-3.20, 1.30, 1.96, 1.10], [-4.40, 1.12, 1.76, 1.10], [-5.00, 0.80, 1.54, 1.12]],
    sole: &[[1.86, 1.02, 1.16, 0.0], [0.0, 1.18, 1.16, 0.0], [-2.0, 1.38, 1.16, 0.0], [-3.8, 1.38, 1.16, 0.0], [-5.0, 1.00, 1.16, 0.0], [-5.3, 0.80, 1.10, 0.10]],
    heel: [0.0; 4], corner: 0.30, shaft: 17.6, flare: 0.36, dabs: [Dab::Shell, Dab::Second, Dab::Shell],
};
/// A plain foot with a strap over it.
pub static SANDAL: Last = Last {
    up: &[[1.50, 0.70, 2.50, 0.30], [0.80, 0.90, 2.70, 0.24], [-0.40, 0.94, 2.20, 0.22], [-1.80, 1.06, 1.50, 0.20], [-3.20, 1.14, 1.06, 0.20], [-4.40, 1.00, 0.78, 0.20], [-5.00, 0.70, 0.60, 0.22]],
    sole: &[[1.70, 0.84, 0.28, 0.0], [-0.4, 1.02, 0.24, 0.0], [-2.4, 1.20, 0.22, 0.0], [-4.2, 1.14, 0.22, 0.0], [-5.2, 0.78, 0.24, 0.0]],
    heel: [0.0; 4], corner: 0.46, shaft: 26.0, flare: 0.0, dabs: [Dab::Shell, Dab::Second, Dab::Second],
};

// ---------------------------------------------------------------- the head

/// Half of the way round her skull, row by row, from the rim that the plate is let into to the middle of the back: how far out,
/// how far back, and which column of the head's picture that is, counted from the front of a side.
fn skull(b: &fem_face::Bones, y: f32, grow: f32) -> [(f32, f32, f32); 6] {
    let v = (11.9 - y) * 52.0 / 11.6;
    let (e, z) = fem_face::edge(b, v.clamp(0.0, 51.0));
    // (the crown is domed; under the ears it follows the jaw, and behind them it goes in to the neck)
    let up = { let t = ((y - 9.4) / 4.2).clamp(0.0, 1.0); 1.0 - (1.0 - t * t).max(0.0).sqrt() };
    let soft = |a: f32, b: f32| { let t = ((y - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let jaw = soft(5.2, 2.0);
    let w = 6.60 - 2.5 * up;
    let w = w + (e + 0.42 - w) * jaw + grow;
    let back = 6.45 - 2.5 * up - 4.2 * soft(4.6, 0.0) + grow;
    let e = (e + 0.05).min(w - 0.1);
    let z = z + 1.7 * up;
    [(e, z - 0.02, 0.4), ((e + 0.46).min(w), z + 0.50, 1.4), (w, -1.4 + up, 5.6), (w - 0.10 - 0.5 * jaw, (3.0 - 0.8 * up).min(back - 1.2), 9.6), ((w - 2.4).max(0.8), back - 0.35, 13.6), (0.0, back, 19.4)]
}

/// What the hair is fixed to: a cap over the skull, as high on the forehead as a person's hair begins, and dyed with the rest of it.
fn scalp(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let un = Layer::Bottom.uv(HEAD);
    let bones = &a.look.bones;
    const Y: [f32; 10] = [13.62, 13.3, 12.5, 11.4, 10.0, 8.4, 6.6, 4.8, 3.2, 1.8];
    let from = if k.clad.hat { 4 } else { 0 };
    let row = |y: f32| (13.0 - y).clamp(0.06, 12.9);
    let at = |y: f32| skull(bones, y - 0.42 * ((y - 9.0) / 4.6).clamp(0.0, 1.0), 0.44);
    for i in from..Y.len() - 1 {
        let (p, q) = (at(Y[i]), at(Y[i + 1]));
        for j in 1..5 {
            for side in [1.0f32, -1.0] {
                let m = |k: &Kit, (x, z, c): (f32, f32, f32), y: f32| V { p: k.head(side * x, y, z), uv: Vec2::new(un.x + (if side < 0.0 { 13.0 + c } else { 52.0 - c }).clamp(13.1, 51.9), un.y + row(y)), w: h, c: WHITE };
                let v = [m(k, p[j], Y[i]), m(k, q[j], Y[i + 1]), m(k, q[j + 1], Y[i + 1]), m(k, p[j + 1], Y[i])];
                if side < 0.0 { k.b.quad(v[0], v[1], v[2], v[3]) } else { k.b.quad(v[3], v[2], v[1], v[0]) }
            }
        }
    }
    // over the forehead it is as thin as a coat of paint, and ragged at the edge
    const F: [(f32, f32); 6] = [(13.62, -3.6), (13.3, -4.9), (12.5, -6.2), (11.4, -6.86), (10.0, -7.02), (8.2, -7.0)];
    let col = |y: f32, z: f32, n: usize| -> (f32, f32) { let s = at(y); let x = s[1].0; match n { 0 => (0.0, z), 1 => (x * 0.46, z + 0.16), 2 => (x * 0.80, z + 0.95), _ => (x, s[1].1 - 0.10) } };
    for i in from.min(3)..F.len() - 1 {
        for n in 0..3 {
            for side in [1.0f32, -1.0] {
                // (the edge of it is painted, and comes no lower than a person's)
                let m = |k: &Kit, i: usize, n: usize| { let (y, z) = F[i]; let (x, z) = col(y, z, n); V { p: k.head(side * x, y, z), uv: Vec2::new(un.x + (6.5 - side * x).clamp(0.1, 12.9), un.y + ((13.62 - y) * 1.42).clamp(0.06, 12.9)), w: h, c: WHITE } };
                let v = [m(k, i, n), m(k, i, n + 1), m(k, i + 1, n + 1), m(k, i + 1, n)];
                if side > 0.0 { k.b.quad(v[0], v[1], v[2], v[3]) } else { k.b.quad(v[3], v[2], v[1], v[0]) }
            }
        }
    }
    if from == 0 {
        let s = at(Y[0]);
        let top = Vec2::new(HEAD_TOP.0 as f32 + un.x - HEAD.x, HEAD_TOP.1 as f32 + un.y - HEAD.y);
        let m = |k: &Kit, x: f32, z: f32| V { p: k.head(x, Y[0], z), uv: top + Vec2::new(6.5 - x, 6.5 + z).clamp(Vec2::splat(0.2), Vec2::splat(12.8)), w: h, c: WHITE };
        let (x, f, z) = (s[2].0, F[0].1, s[4].1);
        for (a, b) in [((f, x * 0.62), (s[2].1, x)), ((s[2].1, x), (s[3].1, s[3].0)), ((s[3].1, s[3].0), (z, s[4].0))] {
            let v = [m(k, a.1, a.0), m(k, b.1, b.0), m(k, -b.1, b.0), m(k, -a.1, a.0)];
            k.b.quad(v[0], v[3], v[2], v[1]);
        }
    }
}

fn head(k: &mut Kit, a: &Art) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let open = shell::open(&k.l);
    let bones = &a.look.bones;
    // (when there is hardly any of her left there are a few locks of it, and nothing they were sewn to)
    let haired = a.wig.is_some() && k.l.grade >= 1;
    let sewn = haired && k.l.grade >= 2 && !a.bald;
    let capped = sewn && !k.clad.hat;
    // the skull: everything but the face
    const Y: [f32; 13] = [13.0, 12.7, 12.0, 11.0, 9.5, 8.0, 6.4, 4.8, 3.4, 2.2, 1.2, 0.5, 0.1];
    let un = Layer::Skin.uv(HEAD);
    for dark in [false, true] {
        if dark && !open {
            break;
        }
        // (nothing of the crown of it can be seen under a wig)
        for i in if capped { 4 } else { 0 }..Y.len() - 1 {
            let (p, q) = (skull(bones, Y[i], if dark { -0.2 } else { 0.0 }), skull(bones, Y[i + 1], if dark { -0.2 } else { 0.0 }));
            for j in 0..5 {
                for side in [1.0f32, -1.0] {
                    let m = |k: &Kit, (x, z, c): (f32, f32, f32), y: f32| {
                        // their left is the second face of it, and their right the last
                        let col = if side < 0.0 { 13.0 + c } else { 52.0 - c };
                        V { p: k.head(side * x, y, z), uv: Vec2::new(un.x + col.clamp(13.1, 51.9), un.y + (13.0 - y).clamp(0.05, 12.95)), w: h, c: if dark { [34, 31, 30, 255] } else { WHITE } }
                    };
                    let v = [m(k, p[j], Y[i]), m(k, q[j], Y[i + 1]), m(k, q[j + 1], Y[i + 1]), m(k, p[j + 1], Y[i])];
                    if side < 0.0 { k.b.quad(v[0], v[1], v[2], v[3]) } else { k.b.quad(v[3], v[2], v[1], v[0]) }
                }
            }
        }
    }
    // the crown, the strip over the plate, and what one sees from underneath
    let uv = |q: (i32, i32)| Vec2::new(q.0 as f32, q.1 as f32);
    let ends = |k: &mut Kit, y: f32, at: Vec2, up: bool| {
        let s = skull(bones, y, 0.0);
        let p = |i: usize, side: f32| (side * s[i].0, s[i].1);
        let m = |k: &Kit, (x, z): (f32, f32)| V { p: k.head(x, y, z), uv: at + Vec2::new(6.5 - x, 6.5 + z * 0.96).clamp(Vec2::splat(0.2), Vec2::splat(12.8)), w: h, c: WHITE };
        for q in [[p(0, 1.0), p(0, -1.0), p(1, -1.0), p(1, 1.0)], [p(1, 1.0), p(1, -1.0), p(2, -1.0), p(2, 1.0)], [p(2, 1.0), p(2, -1.0), p(3, -1.0), p(3, 1.0)], [p(3, 1.0), p(3, -1.0), p(4, -1.0), p(4, 1.0)]] {
            let v = q.map(|q| m(k, q));
            if up { k.b.quad(v[0], v[3], v[2], v[1]) } else { k.b.quad(v[0], v[1], v[2], v[3]) }
        }
    };
    if !capped {
        ends(k, 13.0, uv(HEAD_TOP), true);
    }
    ends(k, 0.1, uv(HEAD_BOT), false);
    for (y0, y1) in if capped { vec![] } else { vec![(13.0f32, 12.4f32), (12.4, 11.6)] } {
        let (p, q) = (skull(bones, y0, 0.0)[0], skull(bones, y1, 0.0)[0]);
        let m = |k: &Kit, x: f32, y: f32, z: f32| V { p: k.head(x, y, z), uv: Vec2::new(un.x + 6.5 - x, un.y + 13.0 - y + 0.05), w: h, c: WHITE };
        let z = |y: f32, z: f32| z - 1.55 * (1.0 - ((y - 11.6) / 1.6).clamp(0.0, 1.0).powi(2));
        let v = [m(k, p.0, y0, z(y0, p.1)), m(k, q.0, y1, z(y1, q.1)), m(k, -q.0, y1, z(y1, q.1)), m(k, -p.0, y0, z(y0, p.1))];
        k.b.quad(v[0], v[1], v[2], v[3]);
    }
    if open {
        within(k);
    }
    if haired {
        let from = k.b.v.len();
        if sewn {
            scalp(k, a);
            k.b.is_hair(from, Hair::Sewn);
        }
        let (chin, tint) = (k.s.chin, a.tint.unwrap_or(|_| [255; 3]));
        for v in &mut k.b.v[from..] {
            let t = tint((v.p.y - chin) / hk);
            v.c = [t[0], t[1], t[2], 255];
        }
        lay(k, a.locks, a.wig.is_some_and(|w| w.rolled()), tint);
    }
    fem_face::plate(k, bones);
    fem_face::chin(k, bones);
    // the bolts that hold it, square ones, at the corners of the jaw and at the chin
    for side in [1.0f32, -1.0] {
        for (y, d) in [(2.86f32, 0.72f32), (0.92, 0.66)] {
            let v = (11.9 - y) * 52.0 / 11.6;
            let (e, z) = fem_face::edge(bones, v);
            k.block(k.head(side * (e - 0.10), y, z - 0.10), Vec3::new(d, d, 0.7) * hk, ry(-side * 38.0), 0.10 * hk, Dab::Black, h);
        }
        ear(k, a.ear, side);
    }
    if OWN_GLASSES && k.clad.lenses > 0 {
        spectacles(k, &a.look);
    }
    // the lower end of it, that goes over a neck
    let c = Vec3::new(0.0, k.s.chin - 0.10 * hk, 0.35 * k.k);
    k.hull(c, Quat::IDENTITY, &[[0.50 * hk, 2.10 * hk, 2.10 * hk, 0.0, 0.0], [-0.10 * hk, 2.24 * hk, 2.24 * hk, 0.0, 0.0], [-0.42 * hk, 1.96 * hk, 1.96 * hk, 0.0, 0.0]], 0.54, Dab::Black, &|_| h);
}

/// Whether she sees to her own glasses, as a nandroid does: her eyes are higher than a person's, and glasses that were ground for
/// one sit on her mouth. `form::make` leaves them to her where this says so, or she would have two pairs on.
pub const OWN_GLASSES: bool = true;

/// A frame before each of her eyes (`Clad::lenses`): square, round or dark; or a single one, on a cord.
fn spectacles(k: &mut Kit, l: &Looks) {
    let (h, hk, of) = (W::one(B::Head), k.hk(), k.clad.lenses);
    let d = if of == 3 { Dab::Black } else { Dab::Trim };
    const OUT: f32 = 0.66;
    for i in 0..2usize {
        let side = if i == 0 { 1.0f32 } else { -1.0 };
        if of == 4 && i == 1 {
            continue;
        }
        let (u, v, w) = fem_face::eye_at(l, i);
        let c = fem_face::spot(k, u, v - 0.4, OUT);
        // (as wide as her eye and what is painted round it, and stopping short of her nose)
        let x = (w * 0.25 + 0.34).min((u - 26.0).abs() * 0.25 - 0.40);
        if of == 2 || of == 4 {
            let r = x.min(2.0);
            for j in 0..8 {
                let t = (j as f32 + 0.5) / 8.0 * std::f32::consts::TAU;
                k.plate(c + Vec3::new(t.sin() * r, t.cos() * r, 0.0) * hk, Vec3::new(r * 0.86, 0.26, 0.28) * hk, rz(-t.to_degrees()), d, h);
            }
        } else {
            let y = 1.42;
            for (o, s) in [(Vec3::Y * y, Vec3::new(x * 2.0 + 0.26, 0.28, 0.28)), (Vec3::Y * -y, Vec3::new(x * 2.0 + 0.26, 0.26, 0.28)), (Vec3::X * x, Vec3::new(0.26, y * 2.0, 0.28)), (Vec3::X * -x, Vec3::new(0.26, y * 2.0, 0.28))] {
                k.plate(c + o * hk, s * hk, Quat::IDENTITY, d, h);
            }
            if of == 3 {
                k.plate(c, Vec3::new(x * 2.0, y * 2.0, 0.10) * hk, Quat::IDENTITY, Dab::Glass, h);
            }
        }
        let e = c + Vec3::X * side * x * hk;
        if of == 4 {
            // the cord of it, that goes behind her neck
            k.hose(&[e - Vec3::Y * 0.4 * hk, k.head(6.7, 1.6, -4.4), k.head(5.6, 0.2, 1.0)], 0.10 * hk, Dab::Black, &|_| h);
        } else {
            // round the edge of the plate, and back over her ears
            let y = (c.y - k.s.chin) / hk + 0.5;
            fem_brush::rail(k, &[e + Vec3::Y * 0.5 * hk, k.head(side * 6.75, y, -5.1), k.head(side * 7.0, y - 0.1, 1.2), k.head(side * 6.8, y - 1.1, 2.0)], 0.14 * hk, d, h, false);
        }
    }
    if of != 4 {
        let (a, b) = (fem_face::eye_at(l, 0), fem_face::eye_at(l, 1));
        let (p, q) = (fem_face::spot(k, a.0, a.1 - 1.6, OUT), fem_face::spot(k, b.0, b.1 - 1.6, OUT));
        k.plate((p + q) * 0.5, Vec3::new(1.5, 0.26, 0.28) * hk, Quat::IDENTITY, d, h);
    }
}

/// Hair, lock by lock, wherever it has to go: pressed flat under a hat, thinned out by the years, and gathered up where there is
/// only a head for it to hang from.
pub fn lay(k: &mut Kit, locks: &[&[Lock]], rolled: bool, tint: fn(f32) -> [u8; 3]) {
    if locks.is_empty() || k.l.grade == 0 {
        return;
    }
    let (chin, hk, at) = (k.s.chin, k.hk(), k.b.v.len());
    let of = move |p: Vec3| tint((p.y - chin) / hk);
    if k.l.grade > 1 {
        wig::strands(k.b, k.s, locks, rolled, &k.cast, k.l.seed as u64, if k.l.grade == 2 { 0.80 } else { 1.0 }, &of);
    } else {
        // (curls go first; what is left lies on whatever is left)
        let v: Vec<Lock> = locks.iter().flat_map(|g| g.iter()).filter(|l| !matches!(l.made, Made::Ringlet(_))).copied().collect();
        wig::strands(k.b, k.s, &[&v], rolled, &k.cast, k.l.seed as u64, 0.36, &of);
        let c = k.head(0.0, 6.4, 0.4);
        for v in &mut k.b.v[at..] {
            let g = 0.90 + 0.10 * ((c.y - v.p.y) / (5.0 * hk)).clamp(0.0, 1.0);
            v.p = Vec3::new(c.x + (v.p.x - c.x) * g, c.y + (v.p.y - c.y) * if v.p.y > c.y { 0.92 } else { 1.0 }, c.z + (v.p.z - c.z) * g);
        }
    }
    if k.clad.hat {
        press(k, at);
    }
    // where there is only a head it lies round her
    if fem_brush::alone(k) {
        for v in &mut k.b.v[at..] {
            let low = chin - 0.6 * hk - v.p.y;
            if low > 0.0 {
                let o = Vec3::new(v.p.x, 0.0, v.p.z).normalize_or(Vec3::Z);
                let turn = low * 0.36 / hk;
                v.p = Vec3::new(v.p.x, chin - 0.6 * hk + 0.07 * low * (turn * 5.0).sin() - 0.03 * low, v.p.z) + Quat::from_rotation_y(turn * 0.5 * v.p.x.signum()) * o * low * 0.26;
            }
        }
    }
}

/// Whatever has been put on her head since `from`, made to go inside a hat: none of it through the crown, and what is at the
/// sides no further out than a cloth would be that is tied over it.
pub fn press(k: &mut Kit, from: usize) {
    let (x, z, chin, hk) = (k.s.head_w / 13.0, k.s.head_d / 13.0, k.s.chin, k.hk());
    for v in &mut k.b.v[from..] {
        let up = (v.p.y - chin) / hk;
        let t = ((up - 8.4) / 1.6).clamp(0.0, 1.0);
        let q = Vec3::new(v.p.x.clamp(-6.9 * x, 6.9 * x), v.p.y.min(chin + 13.1 * hk), v.p.z.clamp(-7.1 * z, 6.7 * z));
        v.p = v.p.lerp(q, t);
        if up > 2.0 {
            v.p.x = v.p.x.clamp(-7.1 * x, 7.1 * x);
            v.p.z = v.p.z.min(7.1 * z);
        }
    }
}

fn ear(k: &mut Kit, e: Ear, side: f32) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let out = Vec3::X * side;
    let c = k.head(6.5 * side, 6.3, 0.9);
    match e {
        Ear::Disc => {
            k.hub(c, out, 1.62 * hk, 0.44 * hk, 10, Dab::Black, Dab::Black, h);
            k.hub(c + out * 0.18 * hk, out, 1.34 * hk, 0.40 * hk, 10, Dab::JointDark, Dab::Shell, h);
            k.plate(c + out * 0.40 * hk, Vec3::new(0.08, 0.34, 1.7) * hk, rx(28.0), Dab::Black, h);
        }
        Ear::Port => {
            k.boss(c + out * 0.10 * hk, out, 3.0 * hk, 2.5 * hk, 0.50 * hk, 0.26 * hk, Dab::Joint, h);
            k.boss(c + out * 0.34 * hk, out, 2.2 * hk, 1.7 * hk, 0.14 * hk, 0.08 * hk, Dab::Black, h);
            for (y, z) in [(0.52f32, 0.0f32), (-0.42, 0.42), (-0.42, -0.42)] {
                k.plate(c + out * 0.42 * hk + Vec3::new(0.0, y, z) * hk, Vec3::new(0.10, 0.36, 0.36) * hk, rx(45.0), Dab::Trim, h);
            }
        }
        Ear::Grille => {
            k.hub(c + out * 0.06 * hk, out, 1.70 * hk, 0.46 * hk, 10, Dab::JointDark, Dab::Black, h);
            for i in -1..=1 {
                k.plate(c + out * 0.30 * hk + Vec3::Y * i as f32 * 0.72 * hk, Vec3::new(0.12, 0.30, if i == 0 { 2.7 } else { 2.2 }) * hk, Quat::IDENTITY, Dab::Joint, h);
            }
        }
        Ear::Screw => {
            k.hub(c, out, 0.86 * hk, 0.34 * hk, 6, Dab::Joint, Dab::JointDark, h);
            k.plate(c + out * 0.18 * hk, Vec3::new(0.08, 0.26, 1.2) * hk, rx(-40.0), Dab::Black, h);
        }
    }
}

/// What one can see through the holes in it: the other head, that this one was put on over.
fn within(k: &mut Kit) {
    let h = W::one(B::Head);
    let hk = k.hk();
    let c = k.head(0.0, 6.8, 0.6);
    k.dome(c, Vec3::new(4.7, 5.0, 4.8) * hk, Quat::IDENTITY, -0.9, 1.0, 5, 10, Dab::Black, h);
    let c = k.head(0.0, 2.4, -1.4);
    k.block(c, Vec3::new(6.2, 2.6, 5.2) * hk, Quat::IDENTITY, 0.8 * hk, Dab::Black, h);
    for side in [1.0f32, -1.0] {
        let at = k.head(side * 2.7, 7.0, -4.4);
        k.ball(at, Vec3::splat(1.5 * hk), Dab::ShellLight, h);
        let p = [k.head(side * 2.7, 7.0, -3.2), k.head(side * 4.9, 9.0, 0.4), k.head(side * 3.4, 6.0, 4.6), k.head(side * 0.8, 2.0, 4.4)];
        k.hose(&p, 0.26 * hk, Dab::Glow, &|_| h);
        let p = [k.head(side * 4.4, 3.0, -2.6), k.head(side * 5.3, 6.4, -1.0), k.head(side * 4.0, 10.6, 1.0)];
        k.hose(&p, 0.30 * hk, Dab::Wire, &|_| h);
        let a = k.head(side * 4.3, 2.0, -1.8);
        let b = k.head(side * 4.7, 7.2, 0.8);
        k.piston(a, b, 0.42 * hk, h, h);
    }
}

// ---------------------------------------------------------------- colour

pub fn paint(c: &mut Canvas, q: &Coat, seat: Seat) {
    let a = art(q.l);
    let base = Ink::new(q.t.shell, Stuff::Enamel);
    let ink = |x: &Tx| (a.coat)(q, &At::of(x), base);
    let sd = seat.side() as i8;
    match seat {
        Seat::Head => {
            q.part(c, Part::Head, &ink);
            q.crown(c, &|_, _, _| base);
        }
        Seat::Torso => {
            q.part(c, Part::Neck, &ink);
            q.part(c, Part::Torso, &ink);
        }
        Seat::ArmL | Seat::ArmR => q.part(c, Part::Arm(sd), &ink),
        _ => q.part(c, Part::Leg(sd), &ink),
    }
    q.sheet(c, seat, &|x, y| (a.sheet)(q, seat, x, y));
    q.dabs(c, seat, Stuff::Enamel, Rgb::hex(a.own.0));
    q.own(c, seat, Rgb::hex(a.own.0), a.own.1);
}

pub fn face(m: &Mask, st: &FaceState) -> Canvas {
    fem_face::paint(&art(&m.head).look, m, st)
}

#[cfg(test)]
mod tests {
    use super::super::code::Cast;
    use super::super::form::{self, Figure};
    use super::super::{Class, Droid, Limb, Lump};
    use super::*;
    use crate::body::build::PersonLook;
    use crate::rng::Rng;

    fn all() -> impl Iterator<Item = (u8, &'static Model, &'static Art)> {
        MODELS.iter().enumerate().map(|(i, m)| (i as u8, m, art(&Limb::new(Class::Fembot, i as u8, Seat::Head, 1))))
    }

    /// They are kept by their place in the catalogue, so that is where they stay; and nobody has another's eyes, brows or mouth.
    #[test]
    fn nobody_has_anothers_face() {
        const IDS: [&str; 20] = ["vesper", "halcyon", "rosalind", "kestrel", "mirage", "saffron", "juno", "onyx", "tallow", "isolde", "pixel", "marlowe", "calypso", "dahlia", "ember", "seraph", "cobalt", "nyx", "bronwen", "sable"];
        assert!(MODELS.iter().map(|m| m.id).eq(IDS));
        for (i, m, a) in all() {
            assert!((900.0..=3200.0).contains(&m.price) && (0.3..=9.0).contains(&m.common) && (166.0..=184.0).contains(&m.build.tall), "{}", m.id);
            for (_, n, b) in all().filter(|o| o.0 > i) {
                assert!((a.look.eyes.map, a.look.eyes.ring) != (b.look.eyes.map, b.look.eyes.ring), "{} looks at one with the eyes of {}", m.id, n.id);
                assert!(a.look.brow != b.look.brow && a.look.lips != b.look.lips && a.look.skin != b.look.skin, "{} and {}", m.id, n.id);
                assert!(a.locks.is_empty() || !std::ptr::eq(a.locks, b.locks), "{} and {} went to the same hairdresser", m.id, n.id);
            }
            for l in a.locks.iter().flat_map(|g| g.iter()) {
                assert!(l.p.len() >= 2 && l.w.iter().all(|w| *w > 0.1 && *w < 14.0) && l.shade > 0.4, "{}", m.id);
            }
        }
    }

    /// A new one is no heavier than she may be; and a head by itself has gathered up its hair.
    #[test]
    fn none_of_them_is_heavy() {
        let mut r = Rng::new(31);
        for (i, m, _) in all() {
            let d = Droid::new(Class::Fembot, i, &mut r);
            let f = Figure::of(&d, Cast::plain(), 1.0);
            let look = PersonLook { pheno: m.build.person(0.0), cond: crate::body::shape::Condition { age: 26.0, fat: 0.3, muscle: 0.4, pregnant: 0.0 }, hair: Default::default(), outfit: Default::default(), seed: 5, makeup: 0.0, marks: vec![], severed: vec![], guise: None, droid: None, cuckoo: None };
            let tris = form::build(&look, &f).body.idx.len() / 3;
            assert!((5_000..=13_000).contains(&tris), "{}: {tris} triangles", m.id);
            let q = form::loose(&Lump::from(d.head));
            assert!((q.hi - q.lo).max_element() < 0.70, "{}: {} across", m.id, q.hi - q.lo);
        }
    }

    /// What is lit behind her face is lit while she is in, and more of it when she blushes, or cannot bear it; and then it goes out.
    #[test]
    fn the_lights_go_out() {
        let lit = |c: &Canvas| c.px.iter().filter(|p| p[3] == crate::body::paint::GLOW).count();
        for (i, model, _) in all() {
            let m = Mask { head: Limb::new(Class::Fembot, i, Seat::Head, 77 + i as u32), cast: Cast::plain(), on: true, charge: 0.9, dread: 0.0, seed: 6 };
            let calm = FaceState::default();
            let base = lit(&face(&m, &calm));
            assert!(base >= 8, "{}: {base} lit", model.id);
            assert!(lit(&face(&m, &FaceState { blush: 1.0, ..calm })) >= base + 6, "{} does not blush", model.id);
            assert!(lit(&face(&Mask { dread: 1.0, ..m.clone() }, &calm)) >= base + 24, "{} bears it too well", model.id);
            assert_eq!(lit(&face(&Mask { on: false, dread: 1.0, ..m.clone() }, &FaceState { blush: 1.0, ..calm })), 0, "somebody is still in {}", model.id);
        }
    }
}
