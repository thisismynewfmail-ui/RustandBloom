//! Every pictogram of the interface: stencils with straight edges and cut-off corners, as they
//! would be milled into a key or lit up on a screen.
//!
//! A pictogram is a line of text in `SHAPES`, on a field 100 by 100 (x to the right, y down).
//! Its parts are laid on one after another; one that starts with `-` is cut out of what is there
//! already. The parts are
//!
//! ```text
//! F x,y x,y x,y ..        a filled outline
//! S w x,y x,y ..          a line w wide, square at its ends and corners
//! Z w x,y x,y ..          the same, closed
//! C x,y r                 a disc              O x,y r w        a ring w wide
//! A x,y r w from to       part of a ring, in turns, clockwise from the top
//! B x,y w h c [deg]       a box round x,y with c cut off its corners, turned so far
//! E x,y w h c s [deg]     only the frame of one, s wide
//! P x,y r n [turn]        a figure with n equal sides       Q x,y r n s [turn]   its frame
//! T x,y r n w h [turn]    n boxes in a circle, w across and h outwards
//! * x,y r q n             a star with n points, from q to r
//! ```
//!
//! There are three ways to show one: flat (`draw`), milled out of metal (`stamp`), and the glow
//! round it on a screen (`halo`).

use crate::color::Canvas;
use glam::Vec2;
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::sync::Mutex;

/// Half the longer side of every pictogram, on its field of 100.
const REACH: f32 = 46.0;

pub const SHAPES: &[(&str, &str)] = &[
    // people and what they do
    ("person", "B 50,26 28 30 9; -B 50,27 18 6 0; F 18,90 18,66 32,48 68,48 82,66 82,90; -F 42,48 58,48 50,62; -S 4 32,70 32,90; -S 4 68,70 68,90"),
    ("people", "B 33,31 24 26 8; -B 33,31 14 5 0; F 8,88 8,66 20,50 46,50 58,66 58,88; -F 27,50 39,50 33,61; B 72,25 20 22 7; F 62,42 82,42 94,56 94,78 66,78 66,62 54,48"),
    ("body", "B 50,15 18 20 6; F 27,30 73,30 82,40 82,68 73,68 71,48 66,60 68,94 55,94 52,68 48,68 45,94 32,94 34,60 29,48 27,68 18,68 18,40; -S 3 38,44 62,44"),
    ("baby", "B 50,30 34 32 10; B 50,70 44 36 12; -B 42,29 5 7 0; -B 58,29 5 7 0; -S 5 32,66 68,66; S 7 22,60 12,50; S 7 78,60 88,50"),
    ("hand", "F 28,52 28,22 37,22 37,46 41,46 41,12 50,12 50,46 54,46 54,14 63,14 63,48 67,48 67,24 76,24 76,68 66,92 36,92 26,76 10,58 17,49 28,58; -S 4 36,70 66,70"),
    ("eye", "Z 8 6,50 30,26 70,26 94,50 70,74 30,74; P 50,50 16 8 0.5; -B 50,50 10 10 0"),
    ("ear", "S 9 28,48 28,28 42,13 64,13 77,28 77,46 58,64 58,80 48,90 34,86; S 7 44,48 44,34 52,28 61,34 61,46 50,56"),
    ("mind", "F 30,10 64,10 82,28 82,48 93,62 82,66 82,80 64,80 64,92 32,92 32,72 14,54 14,28; -S 5 30,36 48,36 48,54 66,54; -C 30,36 7; -C 66,54 7; C 30,36 3; C 66,54 3"),
    ("skull", "F 28,10 72,10 88,26 88,56 74,68 74,88 26,88 26,68 12,56 12,26; -B 33,42 20 18 4; -B 67,42 20 18 4; -F 50,52 43,64 57,64; -S 4 40,74 40,88; -S 4 50,74 50,88; -S 4 60,74 60,88"),
    ("ghost", "F 30,10 70,10 86,26 86,92 70,78 50,92 30,78 14,92 14,26; -B 36,42 12 16 3; -B 64,42 12 16 3"),
    ("crown", "F 10,84 10,28 32,50 50,14 68,50 90,28 90,84; -S 6 10,70 90,70"),
    // feelings
    ("joy", "P 50,50 44 8 0.5; -B 34,40 11 14 0; -B 66,40 11 14 0; -S 8 24,58 38,72 62,72 76,58"),
    ("sad", "P 50,50 44 8 0.5; -B 34,40 11 14 0; -B 66,40 11 14 0; -S 8 28,76 40,64 60,64 72,76"),
    ("angry", "P 50,50 44 8 0.5; -S 8 20,30 44,42; -S 8 80,30 56,42; -B 34,50 10 8 0; -B 66,50 10 8 0; -S 8 32,72 68,72"),
    ("heart", "F 50,90 10,48 10,27 25,12 40,12 50,23 60,12 75,12 90,27 90,48; -S 5 21,44 21,31 30,22"),
    ("star", "* 50,54 46 20 5"),
    ("sofa", "F 22,22 78,22 78,50 22,50; B 13,56 16 36 5; B 87,56 16 36 5; B 50,64 54 18 0; B 24,86 9 14 0; B 76,86 9 14 0; -S 4 50,22 50,50"),
    ("shield", "F 50,8 86,20 82,58 50,94 18,58 14,20; -F 50,20 50,80 74,52 77,28"),
    ("chat", "F 6,10 66,10 66,48 38,48 22,64 22,48 6,48; -B 22,29 8 8 0; -B 36,29 8 8 0; -B 50,29 8 8 0; F 74,36 94,36 94,76 82,76 82,92 66,76 40,76 40,58 74,58"),
    ("speech", "F 8,14 92,14 92,64 54,64 32,88 32,64 8,64; -B 28,39 11 11 0; -B 50,39 11 11 0; -B 72,39 11 11 0"),
    ("cloud", "F 26,66 12,54 12,42 24,32 30,18 46,8 64,14 72,28 86,32 94,46 90,60 80,66; B 30,79 14 11 3; B 14,91 9 8 2"),
    // needs and the body
    ("food", "S 7 20,10 20,34 32,44 44,34 44,10; S 7 32,10 32,92; F 62,10 80,20 82,56 74,56 74,92 62,92"),
    ("drop", "F 50,6 80,50 80,68 66,88 50,94 34,88 20,68 20,50; -S 7 34,56 34,68 46,80"),
    ("blood", "F 50,6 80,50 80,68 66,88 50,94 34,88 20,68 20,50; -B 50,64 10 32 0; -B 50,64 32 10 0"),
    ("moon", "C 46,50 40; -C 64,40 34; S 6 70,14 90,14 72,34 92,34"),
    ("relief", "F 20,8 44,8 44,44 84,44 84,56 70,76 62,76 64,92 30,92 32,74 20,58; -S 4 20,48 84,48; -B 32,20 10 6 0"),
    ("soap", "F 40,6 60,6 60,14 72,20 80,38 20,38 28,20 40,14; S 6 26,48 26,60; S 6 42,48 42,66; S 6 58,48 58,60; S 6 74,48 74,66; S 6 34,72 34,84; S 6 50,76 50,92; S 6 66,72 66,84"),
    ("wind", "S 8 6,32 60,32 72,22 66,10 54,10; S 8 6,52 82,52 94,64 84,78 70,78; S 8 6,72 48,72 58,82 52,94"),
    ("sun", "P 50,50 22 8 0.5; T 50,50 38 8 8 16"),
    ("snow", "S 7 50,4 50,96; S 7 10,27 90,73; S 7 10,73 90,27; S 6 38,10 50,22 62,10; S 6 38,90 50,78 62,90; S 6 12,42 26,36 22,20; S 6 88,58 74,64 78,80; S 6 12,58 26,64 22,80; S 6 88,42 74,36 78,20"),
    ("rain", "F 26,58 12,48 12,36 24,27 30,14 46,6 64,12 72,24 86,28 94,40 90,52 80,58; S 7 32,68 23,86; S 7 53,68 40,95; S 7 74,68 65,86"),
    ("fog", "S 8 12,18 66,18; S 8 78,18 92,18; S 8 8,36 20,36; S 8 32,36 88,36; S 8 14,54 72,54; S 8 84,54 94,54; S 8 24,72 84,72; S 8 12,90 40,90; S 8 52,90 74,90"),
    ("heat", "B 38,40 28 68 9; P 38,76 22 8 0.5; -B 38,38 13 52 4; -P 38,76 13 8 0.5; B 38,56 6 34 0; P 38,76 8 8 0.5; S 7 62,16 88,16; S 7 62,32 80,32; S 7 62,48 88,48; S 7 62,64 80,64"),
    ("bandage", "B 50,60 84 60 8; S 8 34,28 34,12 66,12 66,28; -B 50,60 12 40 0; -B 50,60 40 12 0"),
    ("syringe", "S 6 8,92 26,74; B 46,54 46 24 0 -45; -B 48,52 24 10 0 -45; S 7 64,20 80,36; S 8 72,28 86,14; S 7 78,6 94,22"),
    ("flask", "B 50,11 44 9 0; F 36,18 64,18 64,80 56,94 44,94 36,80; -F 42,24 58,24 58,46 42,46; -B 50,64 6 6 0; -B 46,76 5 5 0"),
    ("eyedrop", "F 66,6 94,34 80,48 74,42 40,76 20,86 14,80 24,60 58,26 52,20; -F 56,36 64,44 38,70 30,72 30,64"),
    // things
    ("bag", "B 50,62 76 58 10; S 8 32,36 32,14 68,14 68,36; -S 5 12,56 88,56; -B 50,60 18 18 2; B 50,60 8 10 0"),
    ("hammer", "F 14,18 66,18 84,34 84,46 14,46; B 46,72 15 46 0; -S 4 14,32 74,32"),
    ("wrench", "F 14,8 14,30 26,38 38,30 38,8 50,18 50,38 42,48 86,86 86,92 80,92 34,56 20,54 6,38 6,18"),
    ("book", "Z 8 10,18 44,18 50,25 56,18 90,18 90,80 56,80 50,87 44,80 10,80; S 5 50,28 50,84; S 5 22,36 38,36; S 5 22,49 38,49; S 5 22,62 38,62; S 5 62,36 78,36; S 5 62,49 78,49"),
    ("gear", "P 50,50 32 8 0.5; T 50,50 38 8 15 18; -P 50,50 14 8 0.5"),
    ("map", "Z 7 8,12 54,12 54,42 8,42; Z 7 42,56 92,56 92,90 42,90; S 7 54,26 76,26 76,56; S 7 22,42 22,74 42,74; B 76,12 14 14 0; B 14,88 12 12 0"),
    ("clock", "Q 50,50 45 8 9 0.5; S 8 50,24 50,54 68,64"),
    ("watch", "Q 50,58 39 8 9 0.5; B 50,8 26 9 0; S 8 50,10 50,22; S 8 78,20 90,32; S 8 50,40 50,60 62,68"),
    ("lock", "B 50,68 68 48 6; S 11 26,46 26,24 40,10 60,10 74,24 74,46; -B 50,62 14 14 3; -B 50,74 6 16 0"),
    ("coin", "P 50,50 46 6 0; -Q 50,50 36 6 5 0; -B 50,50 12 30 0; -B 50,50 24 8 0"),
    ("sword", "F 90,6 94,10 90,30 46,74 26,54 70,10; S 9 14,48 52,86; S 10 32,68 10,90; -S 3 82,18 38,62"),
    ("swords", "F 90,8 88,24 42,70 30,58 76,12; F 10,8 12,24 58,70 70,58 24,12; S 8 20,56 46,82; S 8 80,56 54,82; S 9 34,68 14,88; S 9 66,68 86,88"),
    ("gun", "F 6,24 90,24 95,32 95,48 54,48 48,60 36,60 30,88 8,88 16,50 6,42; -S 4 42,36 95,36; -B 28,70 4 22 0 14"),
    ("shirt", "F 30,10 42,18 58,18 70,10 92,26 84,48 72,42 72,90 28,90 28,42 16,48 8,26; -S 4 28,58 72,58; -S 4 50,18 50,90; -B 38,36 12 4 0; -B 62,36 12 4 0"),
    // what one wears, from the hat down
    ("hat", "F 30,16 70,16 78,60 22,60; B 50,70 96 14 0; -S 5 22,48 78,48"),
    ("mask", "F 8,26 92,26 90,54 72,76 60,76 50,66 40,76 28,76 10,54; -B 30,46 24 14 4; -B 70,46 24 14 4"),
    ("pendant", "S 6 14,6 24,36 50,62 76,36 86,6; P 50,76 18 4 0; -P 50,76 8 4 0"),
    ("jacket", "F 28,8 42,8 50,24 58,8 72,8 95,28 88,62 76,58 76,94 24,94 24,58 12,62 5,28; -S 5 50,26 50,94; -B 37,72 13 5 0; -B 63,72 13 5 0"),
    ("vest", "F 26,6 37,6 40,28 60,28 63,6 74,6 76,34 84,46 81,94 19,94 16,46 24,34"),
    ("pack", "B 50,60 72 66 10; S 8 34,28 34,10 66,10 66,28; -B 50,68 44 30 4; B 50,64 32 5 0; B 50,76 32 5 0; -S 4 14,44 86,44"),
    ("glove", "F 28,94 28,70 12,52 19,42 30,50 30,16 40,16 40,42 44,42 44,8 55,8 55,42 59,42 59,14 70,14 70,94; -S 5 28,78 70,78; B 78,86 6 12 0"),
    ("belt", "B 50,50 98 22 0; -B 50,50 44 30 0; E 50,50 38 44 5 8; B 58,50 26 7 0"),
    ("trousers", "F 22,6 78,6 88,94 60,94 50,38 40,94 12,94; -S 4 22,20 78,20; -S 3 50,20 50,34"),
    ("briefs", "F 4,24 96,24 91,46 66,56 56,82 44,82 34,56 9,46; -S 4 4,35 96,35"),
    ("sock", "F 32,6 64,6 64,54 88,72 88,86 76,94 50,94 32,70; -S 5 32,22 64,22; -S 4 34,68 62,58"),
    ("boot", "F 22,8 56,8 56,48 92,66 92,80 22,80; B 57,89 70 11 0; -S 5 22,24 56,24; -S 4 42,60 66,54"),
    ("cart", "F 20,20 96,20 90,54 26,54; S 8 30,46 4,30; -C 62,68 28; C 62,68 24; -C 62,68 16; S 5 62,48 62,88; S 5 42,68 82,68; C 62,68 6"),
    ("crate", "B 50,52 86 74 8; -S 4 7,34 93,34; -S 4 7,70 93,70; -B 50,52 26 18 0; B 50,52 14 7 0"),
    ("gift", "B 50,68 78 48 0; B 50,36 90 16 0; S 7 50,28 34,8 20,16 34,28; S 7 50,28 66,8 80,16 66,28; -B 50,62 9 60 0"),
    ("rope", "E 46,46 48 84 12 8; S 6 46,8 46,84; B 46,46 60 30 3; -S 4 16,40 76,40; -S 4 16,52 76,52; S 7 70,58 86,72 86,94"),
    ("chain", "E 28,28 44 28 9 9 45; E 72,72 44 28 9 9 45; B 50,50 36 9 0 45"),
    ("cuffs", "Q 27,64 24 8 9 0.5; Q 73,64 24 8 9 0.5; S 8 36,38 44,24 56,24 64,38; B 27,38 14 8 0; B 73,38 14 8 0"),
    ("collar", "Q 50,38 33 8 13 0.5; Q 50,82 12 8 7 0.5; -B 50,7 6 6 0; -B 19,38 6 6 0; -B 81,38 6 6 0; -B 50,69 14 5 0"),
    ("hook", "Q 56,16 12 8 7 0.5; S 10 56,28 56,60 46,78 30,78 20,66 20,56; F 10,60 20,34 30,60"),
    ("fire", "F 50,4 66,32 76,28 88,56 80,80 62,94 38,94 20,80 12,56 24,34 36,46; -F 50,46 64,66 58,84 42,84 36,68"),
    ("bell", "F 26,70 26,42 40,24 60,24 74,42 74,70; B 50,79 74 10 0; B 50,92 18 9 0; S 7 50,4 50,18; S 7 12,14 22,26; S 7 88,14 78,26"),
    ("camera", "F 6,24 66,24 78,36 78,58 6,58; F 82,38 95,38 95,56 82,56; S 9 38,58 38,80 14,80; B 10,80 9 28 0; -B 24,41 16 14 3; B 24,41 6 6 0"),
    ("phone", "B 46,56 46 80 7; B 63,12 9 24 0; -B 46,42 32 32 2; -B 34,70 8 7 0; -B 46,70 8 7 0; -B 58,70 8 7 0; -B 34,83 8 7 0; -B 46,83 8 7 0; -B 58,83 8 7 0"),
    ("letter", "Z 8 10,24 90,24 90,80 10,80; S 7 12,28 50,58 88,28"),
    ("pen", "F 72,6 94,28 42,80 20,58; F 15,64 36,85 8,92; -S 5 62,20 80,38"),
    ("news", "Z 8 8,10 92,10 92,74 8,74; B 50,90 50 9 0; S 8 50,74 50,90; B 72,36 22 26 0; S 5 20,28 52,28; S 5 20,42 52,42; S 5 20,56 80,56"),
    ("music", "F 8,36 26,36 48,14 48,86 26,64 8,64; S 8 60,34 70,50 60,66; S 8 74,20 92,50 74,80"),
    ("door", "Z 8 14,8 86,8 86,92 14,92; F 22,16 46,16 46,84 22,84; F 54,16 78,16 78,84 54,84; -B 40,50 5 18 0; -B 60,50 5 18 0"),
    ("house", "F 50,6 96,46 82,46 82,92 18,92 18,46 4,46; -F 40,92 40,64 60,64 60,92; -B 50,42 16 10 0"),
    ("wall", "B 50,50 90 76 4; -S 5 4,38 96,38; -S 5 4,62 96,62; -S 5 34,10 34,38; -S 5 68,10 68,38; -S 5 20,38 20,62; -S 5 50,38 50,62; -S 5 80,38 80,62; -S 5 34,62 34,90; -S 5 68,62 68,90"),
    ("bin", "B 50,24 80 11 0; B 50,12 28 10 0; F 18,34 82,34 74,94 26,94; -S 6 38,46 41,82; -S 6 62,46 59,82"),
    ("scales", "S 7 50,8 50,86; B 50,90 44 10 0; S 7 14,22 86,22; S 4 16,24 6,56; S 4 16,24 28,56; S 4 84,24 72,56; S 4 84,24 94,56; F 2,56 32,56 26,70 8,70; F 68,56 98,56 92,70 74,70"),
    // green things
    ("leaf", "F 12,88 14,46 40,16 90,10 86,60 56,88; -S 6 12,90 66,34; -S 5 38,64 38,42; -S 5 52,50 72,50"),
    ("bloom", "T 50,50 26 5 30 30; -P 50,50 13 8 0.5; P 50,50 7 8 0.5"),
    ("grow", "S 8 50,92 50,42; F 50,60 20,54 8,26 38,32; F 50,46 80,40 92,10 60,16; B 50,92 54 9 0"),
    // signs
    ("plus", "B 50,50 76 20 0; B 50,50 20 76 0"),
    ("minus", "B 50,50 76 20 0"),
    ("check", "S 16 12,50 38,76 88,24"),
    ("cross", "S 16 18,18 82,82; S 16 82,18 18,82"),
    ("arrow", "F 8,38 52,38 52,14 92,50 52,86 52,62 8,62"),
    ("up", "F 50,18 90,80 10,80"),
    ("up2", "F 50,4 86,48 14,48; F 50,48 86,92 14,92"),
    ("down", "F 50,82 10,20 90,20"),
    ("down2", "F 50,52 14,8 86,8; F 50,96 14,52 86,52"),
    ("enter", "S 11 78,8 78,62 34,62; F 40,36 40,88 6,62"),
    ("close", "S 5 50,4 50,34; S 5 41,25 50,36 59,25; S 5 50,96 50,66; S 5 41,75 50,64 59,75; S 5 4,50 34,50; S 5 25,41 36,50 25,59; S 5 96,50 66,50; S 5 75,41 64,50 75,59; S 5 16,16 34,34; S 5 84,16 66,34; S 5 16,84 34,66; S 5 84,84 66,66"),
    ("help", "S 13 24,36 24,22 36,10 64,10 76,22 76,38 50,56 50,70; B 50,87 14 14 0"),
    ("warn", "F 50,4 98,90 2,90; -B 50,50 11 30 0; -B 50,75 11 11 0"),
    ("search", "Q 40,40 35 8 10 0.5; S 14 64,64 92,92"),
    ("pin", "F 50,96 18,52 18,24 32,8 68,8 82,24 82,52; -P 50,36 16 4 0"),
    ("target", "S 8 30,8 8,8 8,30; S 8 70,8 92,8 92,30; S 8 92,70 92,92 70,92; S 8 30,92 8,92 8,70; B 50,50 20 20 0; -B 50,50 8 8 0"),
    ("swap", "F 8,20 58,20 58,4 92,31 58,58 58,42 8,42; F 92,58 42,58 42,42 8,69 42,96 42,80 92,80"),
    ("pause", "B 32,50 20 72 0; B 68,50 20 72 0"),
    ("play", "F 22,10 22,90 86,50"),
    ("fast", "F 6,18 6,82 48,50; F 48,18 48,82 92,50"),
    ("faster", "F 2,24 2,76 32,50; F 34,24 34,76 64,50; F 66,24 66,76 97,50"),
    ("fastest", "F 1,24 1,76 28,50; F 29,24 29,76 56,50; F 57,24 57,76 84,50; B 93,50 9 52 0"),
    ("bolt", "F 62,2 14,56 44,56 34,98 88,40 56,40 74,2"),
    ("power", "A 50,54 34 11 0.11 0.89; S 11 50,6 50,50"),
    ("disk", "F 10,10 76,10 90,24 90,90 10,90; -B 44,24 40 22 0; -B 50,68 54 32 0; B 56,24 9 16 0; B 50,62 38 5 0; B 50,74 38 5 0"),
    ("exit", "S 9 52,10 12,10 12,90 52,90; F 34,40 64,40 64,20 96,50 64,80 64,60 34,60"),
    ("terminal", "Z 8 8,10 92,10 92,72 8,72; S 7 22,28 36,40 22,52; S 7 44,56 70,56; B 50,90 50 9 0"),
    ("signal", "F 45,44 55,44 68,94 32,94; P 50,38 9 8 0.5; A 50,38 24 8 0.06 0.44; A 50,38 24 8 0.56 0.94; A 50,38 42 8 0.09 0.41; A 50,38 42 8 0.59 0.91"),
    ("grid", "B 20,20 24 24 0; B 50,20 24 24 0; B 80,20 24 24 0; B 20,50 24 24 0; B 50,50 24 24 0; B 80,50 24 24 0; B 20,80 24 24 0; B 50,80 24 24 0; B 80,80 24 24 0"),
    ("globe", "Q 50,50 45 8 8 0.5; Z 6 50,6 72,50 50,94 28,50; S 6 6,50 94,50"),
    ("chip", "B 50,50 58 58 8; S 7 32,4 32,22; S 7 50,4 50,22; S 7 68,4 68,22; S 7 32,78 32,96; S 7 50,78 50,96; S 7 68,78 68,96; S 7 4,32 22,32; S 7 4,50 22,50; S 7 4,68 22,68; S 7 78,32 96,32; S 7 78,50 96,50; S 7 78,68 96,68; -B 50,50 34 34 5; B 50,50 18 18 3"),
    ("helix", "S 7 26,4 26,18 74,42 74,58 26,82 26,96; S 7 74,4 74,18 26,42 26,58 74,82 74,96; S 5 30,8 70,8; S 5 30,50 70,50; S 5 30,92 70,92"),
    ("crosshair", "Q 50,50 34 8 7 0.5; S 7 50,2 50,34; S 7 50,66 50,98; S 7 2,50 34,50; S 7 66,50 98,50"),
    // on the map: what sort of place it is
    ("at_metropolis", "F 43,92 43,24 50,2 57,24 57,92; F 21,92 21,46 38,32 38,92; F 62,92 62,38 79,52 79,92; S 8 6,92 94,92; -B 50,40 5 12 0; -B 50,62 5 12 0; -B 30,58 7 6 0; -B 30,74 7 6 0; -B 70,64 7 6 0; -B 70,78 7 6 0"),
    ("at_city", "F 8,92 8,48 28,48 28,92; F 34,92 34,28 50,8 66,28 66,92; F 72,92 72,40 92,40 92,92; -B 50,42 9 15 0; -F 43,92 43,70 50,62 57,70 57,92; -B 18,64 6 8 0; -B 82,58 6 8 0; -B 82,74 6 8 0"),
    ("at_town", "F 4,90 4,58 22,42 38,56 38,28 50,8 62,28 62,56 78,42 96,58 96,90; -B 50,38 9 9 0; -B 22,74 9 32 0; -B 78,74 9 32 0; -B 50,76 8 28 0"),
    ("at_village", "F 4,86 4,52 30,26 54,50 72,34 96,58 96,86; -B 30,70 13 32 0; -B 76,73 11 26 0"),
    ("at_hamlet", "F 50,12 94,52 80,52 80,90 20,90 20,52 6,52; F 66,8 78,8 78,38 66,28; -B 50,74 18 32 0"),
    ("at_fortress", "F 8,92 8,26 19,26 19,36 27,36 27,26 38,26 38,50 45,50 45,42 55,42 55,50 62,50 62,26 73,26 73,36 81,36 81,26 92,26 92,92 61,92 61,74 50,64 39,74 39,92; S 5 23,26 23,6; F 23,4 42,10 23,17"),
    ("at_monastery", "F 50,24 74,48 74,92 26,92 26,48; * 50,11 11 5 8; F 6,92 6,68 21,58 21,92; F 79,92 79,58 94,68 94,92; -F 41,92 41,70 50,58 59,70 59,92; -B 50,46 7 7 0"),
    ("at_mining", "S 10 18,92 65,36; S 10 82,92 35,36; B 70,30 44 17 3 41; B 30,30 44 17 3 -41"),
    ("at_fishing", "F 4,50 24,30 50,24 72,42 96,24 90,50 96,76 72,58 50,76 24,70; -C 27,46 5; -S 4 46,36 52,50 46,64"),
    ("at_farm", "S 7 50,96 50,30; F 50,2 60,16 50,30 40,16; F 54,32 76,18 76,34 54,48; F 46,32 24,18 24,34 46,48; F 54,53 76,39 76,55 54,69; F 46,53 24,39 24,55 46,69; F 54,74 72,62 72,77 54,89; F 46,74 28,62 28,77 46,89"),
    ("at_industrial", "F 6,92 6,50 28,32 28,50 50,32 50,50 72,32 72,92; F 76,92 79,8 91,8 94,92; -B 20,72 11 14 0; -B 40,72 11 14 0; -B 60,72 11 14 0"),
    ("at_camp", "F 50,14 96,90 4,90; -F 50,44 68,90 32,90; S 6 50,20 62,4; S 6 50,20 38,4"),
    ("at_ruins", "F 10,86 10,32 18,42 24,26 32,30 32,86; F 41,86 41,60 50,50 59,64 59,86; F 68,86 68,14 78,24 90,16 90,86; B 50,92 92 9 0; -S 3 21,52 21,80; -S 3 79,40 79,80; -S 3 50,68 50,80"),
    ("at_works", "Z 8 50,4 90,27 90,73 50,96 10,73 10,27; S 9 56,22 56,56 46,68 34,60 34,50; F 25,52 34,36 43,52"),
    // how large it is: the ring round it
    ("ring0", "T 50,50 44 13 8 10 0.05"),
    ("ring1", "Q 50,50 46 8 6 0.5"),
    ("ring2", "Q 50,50 46 8 10 0.5"),
    ("ring3", "Q 50,50 47 8 7 0.5; Q 50,50 36 8 4 0.5"),
    ("ring4", "Q 50,50 40 8 8 0.5; T 50,50 43 8 17 11 0.0625"),
    ("ring5", "Q 50,50 38 12 7 0; T 50,50 42 12 11 13 0.0417; T 50,50 46 4 9 8 0"),
    ("ringback", "P 50,50 46 8 0.5"),
    ("ringgone", "A 50,50 44 7 0.03 0.20; A 50,50 44 7 0.30 0.44; A 50,50 44 7 0.52 0.71; A 50,50 44 7 0.78 0.93; S 5 66,10 58,24 66,30 58,42; S 5 30,88 38,78 32,70"),
    // what one may find between them
    ("boots", "F 14,16 22,6 34,6 42,18 40,38 34,50 20,50 14,36; B 28,64 20 17 6; F 60,38 68,28 80,28 88,40 86,60 80,72 66,72 60,58; B 74,87 20 16 6"),
    ("cave", "F 4,90 14,50 36,20 62,12 84,36 96,90; -F 28,90 32,62 50,46 68,60 74,90; S 5 44,46 44,58; S 5 58,50 58,60"),
    ("pick", "S 10 22,94 60,34; F 22,22 50,8 80,20 96,48 84,52 66,34 48,28 28,34"),
    ("gem", "F 28,12 72,12 96,40 57,94 43,94 4,40; -S 4 4,40 96,40; -S 4 34,40 50,90; -S 4 66,40 50,90; -S 4 34,40 42,12; -S 4 66,40 58,12"),
    ("pine", "F 50,2 74,34 62,34 80,60 66,60 86,82 56,82 56,97 44,97 44,82 14,82 34,60 20,60 38,34 26,34"),
    ("wonder", "F 4,94 4,42 24,16 76,16 96,42 96,94 74,94 74,58 60,42 40,42 26,58 26,94; * 50,76 17 6 4; S 5 14,8 26,8"),
    ("sprout", "S 7 50,92 50,46; F 50,56 24,50 12,24 40,28 50,44; F 50,46 74,40 88,12 60,16 50,32; S 7 10,93 90,93"),
    ("fish", "F 4,50 24,30 50,24 72,42 96,24 90,50 96,76 72,58 50,76 24,70; -C 27,46 5"),
    ("tent", "F 50,14 96,90 4,90; -S 7 50,34 50,90; -F 50,62 64,90 36,90; S 6 50,20 62,4; S 6 50,20 38,4"),
    ("vault", "Z 9 12,8 88,8 88,92 12,92; O 50,50 24 8; S 7 50,14 50,30; S 7 50,70 50,86; S 7 26,50 14,50; S 7 74,50 86,50; C 50,50 7"),
    ("ribbon", "F 24,6 76,6 76,94 50,70 24,94; -S 5 36,24 64,24; -S 5 36,38 64,38"),
    // ways
    ("road", "F 38,6 62,6 92,94 8,94; -S 5 50,12 50,26; -S 6 50,36 50,52; -S 8 50,64 50,86"),
    ("path", "C 16,86 9; C 38,80 8; C 60,70 8; C 72,52 7; C 60,36 7; C 40,28 6; C 46,10 6"),
    ("river", "S 10 4,28 26,18 50,28 74,18 96,28; S 10 4,54 26,44 50,54 74,44 96,54; S 10 4,80 26,70 50,80 74,70 96,80"),
    ("boat", "F 6,64 94,64 78,90 22,90; S 6 50,6 50,64; F 55,12 86,56 55,56; F 45,24 45,56 20,56"),
    // who is about
    ("party", "Q 50,50 46 4 10 0; P 50,50 15 4 0"),
    ("paw", "F 50,46 72,62 76,82 62,92 38,92 24,82 28,62; C 17,48 10; C 37,24 11; C 63,24 11; C 83,48 10"),
    ("claw", "B 50,20 40 22 6; S 9 36,30 20,54 34,84; S 9 64,30 80,54 66,84; S 8 50,30 50,68; F 30,94 26,76 42,82; F 70,94 74,76 58,82; F 50,88 42,68 58,68"),
    ("zoomin", "Q 40,40 36 8 10 0.5; S 13 66,66 92,92; S 8 40,24 40,56; S 8 24,40 56,40"),
    ("zoomout", "Q 40,40 36 8 10 0.5; S 13 66,66 92,92; S 8 24,40 56,40"),
    ("radar", "O 50,50 46 6; O 50,50 24 5; S 5 50,50 78,20; C 66,66 6; S 4 50,4 50,16; S 4 50,84 50,96; S 4 4,50 16,50; S 4 84,50 96,50"),
    // whose it is: one for each of the peoples, and for the Husbandry
    ("crest0", "Q 50,50 48 12 5 0; F 50,16 80,44 80,76 20,76 20,44; -F 50,38 64,58 57,70 43,70 36,58; F 50,50 56,60 53,66 47,66 44,60"),
    ("crest1", "Z 6 12,8 88,8 88,54 50,94 12,54; F 24,58 24,26 38,38 50,18 62,38 76,26 76,58 50,82; -S 5 24,50 76,50"),
    ("crest2", "Q 50,50 48 6 5 0; B 34,56 12 40 0; B 50,46 12 60 0; B 66,56 12 40 0; -S 3 20,50 80,50; -S 3 20,62 80,62; -S 3 20,38 80,38"),
    ("crest3", "O 50,50 45 6; F 12,28 88,28 84,40 16,40; B 50,50 60 7 0; B 33,64 9 42 0; B 67,64 9 42 0; B 50,43 8 10 0"),
    ("crest4", "Z 6 50,94 6,20 20,6 80,6 94,20; P 50,34 9 6 0; S 7 22,22 44,60; S 7 78,22 56,60; S 7 38,18 62,18; S 6 34,24 48,48; S 6 66,24 52,48; S 7 50,60 50,78"),
    ("crest5", "Q 50,50 48 6 5 0; S 6 50,16 50,84; S 6 21,33 79,67; S 6 21,67 79,33; S 5 40,20 50,30 60,20; S 5 40,80 50,70 60,80; -P 50,50 8 6 0; P 50,50 4 6 0"),
    ("crest6", "O 50,50 45 6; Q 50,44 24 8 7 0.5; B 50,44 7 48 0; B 50,44 48 7 0; S 6 16,72 28,64 40,72 50,64 60,72 72,64 84,72; S 6 26,86 38,78 50,86 62,78 74,86"),
    ("crest7", "A 50,58 36 6 0.75 1.0; A 50,58 36 6 0.0 0.25; F 50,30 92,80 8,80; -S 4 50,30 60,80; -S 4 24,62 76,62; B 50,90 84 5 0; T 50,58 45 5 6 8 0.375"),
    ("crest8", "S 7 12,92 12,44 28,16 50,6 72,16 88,44 88,92; F 36,34 64,34 72,44 72,60 62,68 62,80 38,80 38,68 28,60 28,44; -B 41,50 9 9 0; -B 59,50 9 9 0; -B 50,74 3 12 0; B 50,92 84 6 0"),
    ("crest9", "Z 6 50,4 92,30 92,92 8,92 8,30; Q 50,30 8 8 5 0.5; S 8 50,38 50,62 42,74 32,74 26,66; F 18,68 26,50 34,68; S 6 62,82 82,62; S 6 62,62 82,82"),
];

/// All their names.
pub fn names() -> impl Iterator<Item = &'static str> {
    SHAPES.iter().map(|s| s.0)
}

pub fn known(name: &str) -> bool {
    SHAPES.iter().any(|s| s.0 == name)
}

pub(super) enum S {
    /// a filled outline
    F(Vec<Vec2>),
    /// a box: its middle, half its size, which way its width runs, and what is cut off
    B(Vec2, Vec2, Vec2, f32),
    /// the frame of one of these, so wide, measured inwards
    Frame(Box<S>, f32),
    C(Vec2, f32),
    A(Vec2, f32, f32, f32, f32),
    Many(Vec<S>),
}

impl S {
    pub(super) fn d(&self, p: Vec2) -> f32 {
        match self {
            S::F(v) => {
                let mut d = f32::MAX;
                let mut inside = false;
                let mut a = v[v.len() - 1];
                for &b in v {
                    let (e, w) = (b - a, p - a);
                    let t = (w.dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0);
                    d = d.min((w - e * t).length_squared());
                    if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                        inside = !inside;
                    }
                    a = b;
                }
                if inside { -d.sqrt() } else { d.sqrt() }
            }
            S::B(c, h, along, cut) => {
                let q = p - *c;
                let q = Vec2::new(q.dot(*along), q.dot(along.perp())).abs();
                let e = q - *h;
                let edge = e.max(Vec2::ZERO).length() + e.max_element().min(0.0);
                edge.max((q.x + q.y - h.x - h.y + cut) * std::f32::consts::FRAC_1_SQRT_2)
            }
            S::Frame(s, w) => {
                let d = s.d(p);
                d.max(-d - w)
            }
            S::C(c, r) => (p - *c).length() - r,
            S::A(c, r, w, a, b) => {
                let q = p - *c;
                let t = (q.x.atan2(-q.y) / TAU).rem_euclid(1.0);
                let band = (q.length() - r).abs() - w * 0.5;
                if t >= *a && t <= *b {
                    return band;
                }
                // square at its ends
                let end = |t: f32, sign: f32| {
                    let (out, on) = (Vec2::new((t * TAU).sin(), -(t * TAU).cos()), Vec2::new((t * TAU).cos(), (t * TAU).sin()) * sign);
                    ((q.dot(out) - r).abs() - w * 0.5).max(q.dot(on))
                };
                end(*a, -1.0).min(end(*b, 1.0))
            }
            S::Many(v) => v.iter().map(|s| s.d(p)).fold(f32::MAX, f32::min),
        }
    }
}

/// A line through some points: a box for each piece, run on just far enough that their outer
/// corners meet.
fn stroke(q: &[Vec2], w: f32, closed: bool) -> S {
    let n = q.len();
    let far = |i: usize| -> f32 {
        if !closed && (i == 0 || i == n - 1) {
            return 0.0;
        }
        let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
        let turn = (b - a).angle_to(c - b).abs();
        ((turn * 0.5).tan() * w * 0.5).clamp(0.4, w * 1.1)
    };
    let pieces = if closed { n } else { n - 1 };
    S::Many(
        (0..pieces)
            .map(|i| {
                let j = (i + 1) % n;
                let on = (q[j] - q[i]).normalize_or(Vec2::X);
                let (a, b) = (q[i] - on * far(i), q[j] + on * far(j));
                S::B((a + b) * 0.5, Vec2::new((b - a).length() * 0.5, w * 0.5), on, 0.0)
            })
            .collect(),
    )
}

fn regular(c: Vec2, r: f32, n: usize, turn: f32) -> Vec<Vec2> {
    (0..n).map(|i| { let a = (i as f32 + turn) / n as f32 * TAU; c + Vec2::new(a.sin(), -a.cos()) * r }).collect()
}

/// Read one line of `SHAPES`.
fn read(line: &str) -> Vec<(bool, S)> {
    line.split(';').map(part).collect()
}

/// One part of a line: is it cut out, and what it is.
pub(super) fn part(part: &str) -> (bool, S) {
    let part = part.trim();
    let (cut, part) = part.strip_prefix('-').map_or((false, part), |p| (true, p));
    let mut words = part.split_whitespace();
    let op = words.next().unwrap_or("");
    let (mut at, mut num) = (vec![], vec![]);
    for w in words {
        match w.split_once(',') {
            Some((x, y)) => at.push(Vec2::new(x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0))),
            None => num.push(w.parse::<f32>().unwrap_or(0.0)),
        }
    }
    let c = at.first().copied().unwrap_or_default();
    let v = |i: usize| num.get(i).copied().unwrap_or(0.0);
    let s = match op {
        "F" => S::F(at),
        "S" => stroke(&at, v(0), false),
        "Z" => stroke(&at, v(0), true),
        "C" => S::C(c, v(0)),
        "O" => S::Frame(Box::new(S::C(c, v(0) + v(1) * 0.5)), v(1)),
        "A" => S::A(c, v(0), v(1), v(2), v(3)),
        "B" => S::B(c, Vec2::new(v(0), v(1)) * 0.5, Vec2::from_angle(v(3).to_radians()), v(2)),
        "E" => S::Frame(Box::new(S::B(c, Vec2::new(v(0), v(1)) * 0.5, Vec2::from_angle(v(4).to_radians()), v(2))), v(3)),
        "P" => S::F(regular(c, v(0), v(1) as usize, v(2))),
        "Q" => S::Frame(Box::new(S::F(regular(c, v(0), v(1) as usize, v(3)))), v(2)),
        "T" => S::Many(
            (0..v(1) as usize)
                .map(|i| {
                    let a = (i as f32 / v(1) + v(4)) * TAU;
                    S::B(c + Vec2::new(a.sin(), -a.cos()) * v(0), Vec2::new(v(2), v(3)) * 0.5, Vec2::new(a.cos(), a.sin()), 0.0)
                })
                .collect(),
        ),
        "*" => {
            let n = v(2) as usize;
            S::F((0..n * 2).map(|i| { let a = i as f32 / (n * 2) as f32 * TAU; c + Vec2::new(a.sin(), -a.cos()) * if i % 2 == 0 { v(0) } else { v(1) } }).collect())
        }
        _ => S::C(c, 0.0),
    };
    (cut, s)
}

impl S {
    /// From how high to how low it reaches.
    pub(super) fn span(&self) -> (f32, f32) {
        let both = |a: (f32, f32), b: (f32, f32)| (a.0.min(b.0), a.1.max(b.1));
        match self {
            S::F(v) => v.iter().map(|p| (p.y, p.y)).fold((f32::MAX, f32::MIN), both),
            S::B(c, h, along, _) => {
                let r = (h.x * along.y).abs() + (h.y * along.x).abs();
                (c.y - r, c.y + r)
            }
            S::Frame(s, _) => s.span(),
            S::C(c, r) => (c.y - r, c.y + r),
            S::A(c, r, w, ..) => (c.y - r - w * 0.5, c.y + r + w * 0.5),
            S::Many(v) => v.iter().map(|s| s.span()).fold((f32::MAX, f32::MIN), both),
        }
    }
}

/// Where a drawing really lies on its field: its middle, and half its longer side.
fn lies(parts: &[(bool, S)]) -> (Vec2, f32) {
    let (mut lo, mut hi) = (Vec2::splat(100.0), Vec2::ZERO);
    for y in 0..100 {
        for x in 0..100 {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            if depth(parts, p) < 0.0 {
                lo = lo.min(p - 0.5);
                hi = hi.max(p + 0.5);
            }
        }
    }
    if hi.x <= lo.x { (Vec2::splat(50.0), 50.0) } else { ((lo + hi) * 0.5, (hi - lo).max_element() * 0.5) }
}

/// How far `p` is outside all of it put together.
fn depth(parts: &[(bool, S)], p: Vec2) -> f32 {
    let mut d = f32::MAX;
    for (cut, s) in parts {
        let e = s.d(p);
        d = if *cut { d.max(-e) } else { d.min(e) };
    }
    d
}

/// How far each pixel is outside the pictogram, in pixels. `edge` pixels are left free round it.
/// However it was drawn, it is shown in the middle, and as large as all the others.
fn field(name: &str, size: i32, edge: i32) -> Vec<f32> {
    static LIES: Mutex<BTreeMap<String, (Vec2, f32)>> = Mutex::new(BTreeMap::new());
    let line = SHAPES.iter().find(|s| s.0 == name).map_or("Q 50,50 40 4 8 0.5; S 8 30,30 70,70; S 8 70,30 30,70", |s| s.1);
    let parts = read(line);
    let (mid, half) = *LIES.lock().unwrap().entry(name.to_string()).or_insert_with(|| lies(&parts));
    let k = 100.0 / (size - 2 * edge).max(1) as f32 * (half / REACH).clamp(0.75, 1.15);
    let c = (size as f32) * 0.5;
    let mut out = Vec::with_capacity((size * size) as usize);
    for y in 0..size {
        for x in 0..size {
            let p = mid + (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - c) * k;
            out.push(depth(&parts, p) / k);
        }
    }
    out
}

/// Flat and white, for a colour to be laid over it.
pub fn draw(name: &str, size: i32) -> Canvas {
    let mut c = Canvas::new(size, size);
    for (p, d) in c.px.iter_mut().zip(field(name, size, 0)) {
        *p = [255, 255, 255, ((0.5 - d).clamp(0.0, 1.0) * 255.0) as u8];
    }
    c
}

/// Milled out of pale metal, with its shadow: how it sits on a key. A tenth of its size is left
/// free all round for the shadow.
pub fn stamp(name: &str, size: i32) -> Canvas {
    let edge = (size / 12).max(1);
    let f = field(name, size, edge);
    let at = |x: i32, y: i32| f[(y.clamp(0, size - 1) * size + x.clamp(0, size - 1)) as usize];
    let fall = (size as f32 / 28.0).max(1.0);
    let slope = (size as f32 / 22.0).max(1.0);
    let mut c = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let d = at(x, y);
            let on = (0.5 - d).clamp(0.0, 1.0);
            // what it throws below and to the right of it
            let s = at((x as f32 - fall * 0.7) as i32, (y as f32 - fall) as i32);
            let dark = (0.9 - s * 0.7).clamp(0.0, 1.0) * 0.75;
            let n = Vec2::new(at(x + 1, y) - at(x - 1, y), at(x, y + 1) - at(x, y - 1)).normalize_or_zero();
            let lit = n.dot(Vec2::new(-0.5, -0.866)) * (1.0 + d / slope).clamp(0.0, 1.0);
            let v = y as f32 / size as f32;
            let tone = [206.0, 208.0, 220.0].map(|t: f32| (t * (1.04 - 0.34 * v) + if lit > 0.0 { lit * 70.0 } else { lit * 105.0 }).clamp(0.0, 255.0));
            let a = on + dark * (1.0 - on);
            if a > 0.0 {
                let mix = |t: f32| (t * on / a + 7.0 * (1.0 - on / a)) as u8;
                c.put(x, y, [mix(tone[0]), mix(tone[1]), mix(tone[2]), (a * 255.0) as u8]);
            }
        }
    }
    c
}

/// The light it sheds round itself on a screen. The picture is half as wide again as the
/// pictogram.
pub fn halo(name: &str, size: i32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let k = size as f32 / 14.0;
    for (p, d) in c.px.iter_mut().zip(field(name, size, size / 6)) {
        *p = [255, 255, 255, ((-(d.max(0.0) / k)).exp() * (1.0 - (d / (size as f32 / 6.0)).clamp(0.0, 1.0)) * 150.0) as u8];
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pictogram_is_its_own() {
        let mut seen = std::collections::HashSet::new();
        let mut wrong = vec![];
        for (n, line) in SHAPES {
            let c = draw(n, 32);
            let on = c.px.iter().filter(|p| p[3] > 128).count();
            if !(90..820).contains(&on) {
                wrong.push(format!("{n} is faint, or a blot: {on} of 1024"));
            }
            if !seen.insert(c.px.clone()) {
                wrong.push(format!("{n} looks like another"));
            }
            // it sits in the middle of its field, and fills it
            let (mut lo, mut hi) = ((32, 32), (0, 0));
            for y in 0..32 {
                for x in 0..32 {
                    if c.get(x, y)[3] > 128 {
                        lo = (lo.0.min(x), lo.1.min(y));
                        hi = (hi.0.max(x), hi.1.max(y));
                    }
                }
            }
            let (w, h) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
            if !(28..=30).contains(&w.max(h)) {
                wrong.push(format!("{n} is {w} by {h}, and was drawn {:?}", lies(&read(line))));
            }
            if ((lo.0 + hi.0) - 31).abs() > 1 || ((lo.1 + hi.1) - 31).abs() > 1 {
                wrong.push(format!("{n} is off to one side: {lo:?} to {hi:?}"));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
        let t = std::time::Instant::now();
        for n in names() {
            draw(n, 48);
        }
        eprintln!("{} pictograms in {:?}", SHAPES.len(), t.elapsed());
    }

    #[test]
    fn every_part_is_understood() {
        for (n, line) in SHAPES {
            for part in line.split(';') {
                let op = part.trim().trim_start_matches('-').split_whitespace().next().unwrap_or("");
                assert!(["F", "S", "Z", "C", "O", "A", "B", "E", "P", "Q", "T", "*"].contains(&op), "{n}: what is `{part}`?");
            }
        }
    }

    #[test]
    fn a_name_nobody_has_drawn_shows() {
        assert!(draw("no such thing", 32).px.iter().any(|p| p[3] > 128));
    }
}
