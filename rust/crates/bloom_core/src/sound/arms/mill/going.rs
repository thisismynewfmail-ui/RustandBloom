//! What goes on until it is told to stop, by its name. Each of these comes back to where it began without a seam; whoever plays it turns it up and down, and
//! plays it faster and slower, as fast as the thing itself turns.
//!
//! They are heard for hours, and people talk beside them. So most of what they have lies under a voice or over it, and only what is at work on something just
//! now goes through the middle.

use super::super::super::Tape;
use super::super::{throat, Gasp, Mouth, AH, MM, OO, UH};
use super::bench::*;
use crate::rng::Rng;

/// The heart beats so many seconds apart, and all that is heavy keeps time with it.
pub const BEAT: f32 = 1.1;

pub fn make(what: &str, seed: u64) -> Option<Vec<i16>> {
    let mut g = Rng::new(seed ^ 0x3112);
    let mut v = |lo: f32, hi: f32| g.range(lo, hi);
    // (as long as it is going to be; and the same with room behind it for what is still ringing when it comes round)
    let t = |s: f32| Tape::new(s, seed);
    let r = |s: f32| Tape::new(s + 1.2, seed);
    const OFF: (f32, f32) = (1.0, 0.0);
    Some(match what {
        // ------------------------------------------------- what carries
        // rubber over rollers, and once round the seam; one of the rollers has wanted oil for years
        "belt" => {
            let mut a = r(4.4);
            for i in 0..31 { a.struck(i as f32 * 4.4 / 31.0, 330.0 + 14.0 * (i % 7) as f32, 0.8, WOOD, 0.0012, if i % 7 == 3 { 0.42 } else { 0.20 }); }
            for (q, w) in [(0.30, 1.0), (2.50, 0.7)] { a.thump(q, 112.0, 68.0, 0.012, 0.035, 1.3 * w); a.tear(q, 900.0, 420.0, 0.7, 0.001, 0.018, 1.2 * w); }
            a.creak(1.62, &[(0.0, 180.0), (0.22, 250.0)], 640.0, 1.0, WOOD, 0.3, &[(0.0, 0.0), (0.1, 0.22), (0.23, 0.0)]);
            let mut a = a.folded(4.4);
            a.draught(105.0, 0.9, 0.36, (0.5, 0.15));
            a.draught(290.0, 0.7, 0.10, (0.7, 0.2));
            a.turns(47.2, 0.7, 0.10, OFF, OFF);
            a.cased_round(1.30, 0.50);
            a.aside(-20.0)
        }
        // iron wheels under a beam, with somebody hanging from them: each joint of the rail, once a beat, for both of them
        "rail" => {
            let mut a = r(4.4);
            for i in 0..4 { for d in [0.0, 0.085] { let q = BEAT * i as f32 + d; a.struck(q, 760.0, 0.12, STEEL, 0.0004, 0.5); a.clack(q, 220.0, 0.0010, 0.55); a.along(q, 0.045, 2, 0.05); } }
            for (q, w) in [(0.62, 0.22), (2.86, 0.16)] { a.creak(q, &[(0.0, 9.0), (0.15, 22.0), (0.35, 8.0)], 352.0, 0.8, CAST, 0.4, &[(0.0, 0.0), (0.16, w), (0.36, 0.0)]); }
            let mut a = a.folded(4.4);
            a.turns(88.0, 0.8, 0.20, (5.0, 0.3), (5.0, 0.006));
            a.turns(176.5, 0.5, 0.07, (5.0, 0.4), OFF);
            a.draught(420.0, 0.7, 0.24, (2.3, 0.35));
            a.draught(5600.0, 0.6, 0.035, (5.0, 0.6));
            a.cased_round(1.20, 0.45);
            a.aside(-18.5)
        }
        // a wheel with teeth takes a chain link by link
        "chainrun" => {
            let mut a = r(3.0);
            for i in 0..12 { let q = 0.25 * i as f32; let k = [1.0, 1.12, 0.97, 1.09][i % 4]; a.struck(q, 640.0 * k, 0.9, LINK, 0.0004, 0.8); a.clack(q + 0.018, 205.0 * k, 0.0010, 0.7); a.struck(q + 0.125, 980.0 * k, 0.6, LINK, 0.0003, 0.22); }
            let mut a = a.folded(3.0);
            a.turns(47.2, 0.8, 0.12, (4.0, 0.4), OFF);
            a.draught(160.0, 0.8, 0.22, (4.0, 0.4));
            a.aside(-19.0)
        }
        // up there, along the hall, with its own motor
        "crane" => {
            let mut a = r(4.4);
            for i in 0..8 { a.clack(0.55 * i as f32, if i % 2 == 0 { 178.0 } else { 188.0 }, 0.0014, 0.42); }
            let mut a = a.folded(4.4);
            a.turns(172.0, 0.75, 0.36, (8.0, 0.25), (8.0, 0.012));
            a.turns(516.0, 0.3, 0.13, (8.0, 0.35), (8.0, 0.012));
            a.turns(44.0, 0.8, 0.16, (1.8, 0.3), OFF);
            a.draught(130.0, 0.9, 0.20, (1.8, 0.3));
            a.cased_round(1.00, 0.75);
            a.aside(-17.8)
        }
        // the same with a load: one hears the links go over the wheel
        "hoistmotor" => {
            let mut a = r(2.2);
            for i in 0..25 { let q = 2.2 * i as f32 / 25.0; a.struck(q, 1080.0 + 90.0 * (i % 2) as f32, 0.6, LINK, 0.0003, 0.35); a.clack(q, 262.0, 0.0009, 0.22); }
            let mut a = a.folded(2.2);
            a.turns(204.0, 0.8, 0.30, (17.0, 0.25), (17.0, 0.012));
            a.turns(1122.0, 0.3, 0.06, (17.0, 0.3), (17.0, 0.012));
            a.turns(51.0, 0.6, 0.18, OFF, OFF);
            a.cased_round(0.80, 0.70);
            a.aside(-17.5)
        }
        // a drum winds in a cable that is in tension: slowly, and one hears each strand lie down beside the last
        "capstan" => {
            let mut a = r(3.3);
            for i in 0..11 { let q = 0.3 * i as f32; a.clack(q, 236.0, 0.0006, 0.6); a.struck(q, 690.0, 0.12, STEEL, 0.0002, 0.4); a.creak(q + 0.07, &[(0.0, 40.0), (0.16, 75.0)], 320.0, 0.9, CAST, 0.3, &[(0.0, 0.0), (0.1, 0.20), (0.17, 0.0)]); }
            let mut a = a.folded(3.3);
            a.turns(70.0, 0.85, 0.30, (3.33, 0.3), (3.33, 0.012));
            a.turns(105.6, 0.6, 0.10, (3.33, 0.3), OFF);
            a.cased_round(1.20, 0.70);
            a.aside(-17.3)
        }

        // ------------------------------------------------- what works on somebody
        // fourteen to the second, and every one of them the same
        "key" => {
            let mut a = r(2.0);
            for i in 0..28 { let q = i as f32 / 14.0; a.clack(q, 288.0, 0.0005, 0.9); a.struck(q, 1240.0, 0.07, STEEL, 0.00007, 0.7); a.air(q + 0.008, &[(0.0, 3600.0), (0.04, 2200.0)], 0.8, &[(0.0, 0.0), (0.004, 0.42), (0.045, 0.0)]); }
            let mut a = a.folded(2.0);
            a.turns(392.0, 0.6, 0.10, (14.0, 0.6), (14.0, 0.03));
            a.turns(98.0, 0.7, 0.16, (14.0, 0.4), OFF);
            a.round(-16.5)
        }
        // nothing in it yet
        "saw" => {
            let mut a = t(2.2);
            a.turns(655.0, 0.40, 0.26, (10.9, 0.18), (10.9, 0.004));
            a.turns(3275.0, 0.05, 0.13, (10.9, 0.35), (10.9, 0.004));
            a.turns(109.0, 0.7, 0.13, OFF, OFF);
            a.draught(5600.0, 0.5, 0.30, (10.9, 0.30));
            a.round(-18.8)
        }
        // and now there is
        "bite" => {
            let mut a = r(2.8);
            a.creak(0.0, &[(0.0, 118.0), (2.8, 118.0)], 410.0, 0.10, PLATE, 0.45, &[(0.0, 0.5), (2.8, 0.5)]);
            a.crumble(0.0, &[(0.0, 85.0), (2.8, 85.0)], 1500.0, 4600.0, 0.0014, &[(0.0, 0.5), (2.8, 0.5)]);
            let mut a = a.folded(2.8);
            a.turns(590.0, 0.9, 0.26, (10.9, 0.30), (10.9, 0.020));
            a.turns(884.0, 0.7, 0.12, (10.9, 0.30), (10.9, 0.020));
            a.turns(98.0, 0.9, 0.26, (5.3, 0.2), OFF);
            a.draught(4600.0, 0.7, 0.60, (10.9, 0.35));
            a.draught(260.0, 0.6, 0.30, (5.3, 0.3));
            a.restless(23.0, 0.40);
            a.round(-13.5)
        }
        "drill" => {
            let mut a = r(1.8);
            for i in 0..48 { a.struck(i as f32 * 1.8 / 48.0, 330.0, 0.35, CAST, 0.0003, 0.30 + 0.12 * (i % 3) as f32); }
            let mut a = a.folded(1.8);
            for (f, w) in [(243.0, 0.30), (486.0, 0.16), (1701.0, 0.08)] { a.turns(f, 0.6, w, (26.7, 0.3), (26.7, 0.015)); }
            a.draught(5200.0, 0.6, 0.24, (4.4, 0.5));
            a.restless(19.0, 0.25);
            a.cased_round(0.50, 0.50);
            a.round(-17.0)
        }
        // a stone, and whatever is held to it sings
        "grind" => {
            let mut a = t(2.6);
            a.draught(1200.0, 1.2, 0.5, (11.0, 0.3));
            a.round_through(&[(430.0, 0.010, 0.7), (787.0, 0.008, 1.0), (1363.0, 0.006, 0.8), (2230.0, 0.005, 0.6), (3280.0, 0.004, 0.5)], 0.9);
            a.draught(5400.0, 0.8, 0.70, (11.0, 0.25));
            a.turns(118.0, 0.8, 0.22, (11.0, 0.2), (11.0, 0.006));
            for _ in 0..70 { a.snap(v(0.0, 2.55), v(0.05, 0.35)); }
            a.restless(9.0, 0.30);
            a.cased_round(0.70, 0.35);
            a.round(-15.0)
        }
        // lard in a pan, a hundred times a second
        "weld" => {
            let mut a = t(3.0);
            a.arcs(0.0, 0.95, &[(0.0, 0.8), (3.0, 0.8)]);
            for _ in 0..40 { let q = v(0.0, 2.9); a.tear(q, v(2600.0, 5000.0), 1500.0, 0.8, 0.0003, 0.006, v(0.4, 1.4)); }
            for (f, w) in [(100.0, 0.26), (200.0, 0.17), (300.0, 0.10)] { a.turns(f, 0.8, w, (1.3, 0.2), OFF); }
            a.draught(5800.0, 0.8, 0.25, (2.0, 0.5));
            a.restless(6.0, 0.35);
            a.round(-15.8)
        }
        // oil goes in, and somewhere a ton goes down
        "ram" => {
            let mut a = r(3.0);
            a.creak(0.0, &[(0.0, 7.0), (3.0, 7.0)], 149.0, 1.0, CAST, 0.6, &[(0.0, 0.34), (3.0, 0.34)]);
            let mut a = a.folded(3.0);
            a.draught(360.0, 0.55, 0.55, (0.7, 0.2));
            a.draught(980.0, 0.45, 0.13, (0.7, 0.3));
            a.turns(70.0, 0.75, 0.28, (11.0, 0.2), (0.33, 0.010));
            a.turns(490.0, 0.35, 0.07, (11.0, 0.3), (0.33, 0.010));
            a.cased_round(1.10, 0.60);
            a.aside(-16.5)
        }
        // all of it is pushed as far as it goes, and it is still being pushed
        "strain" => {
            let mut a = r(3.3);
            let mut q = 0.0;
            while q < 3.25 { a.struck(q, 178.2 * v(0.98, 1.6), 0.7, CAST, 0.0003, v(0.15, 0.7)); if v(0.0, 1.0) < 0.3 { a.struck(q, v(500.0, 1100.0), 1.1, SHELL, 0.0002, v(0.2, 0.7)); } q += v(0.03, 0.17); }
            let mut a = a.folded(3.3);
            a.turns(141.0, 0.65, 0.24, (8.6, 0.2), (0.6, 0.004));
            a.turns(149.8, 0.65, 0.22, (0.9, 0.2), (0.6, 0.004));
            a.turns(47.2, 0.5, 0.25, OFF, OFF);
            a.turns(1888.0, 0.0, 0.020, (3.0, 0.7), (6.0, 0.006));
            a.draught(200.0, 0.8, 0.20, (0.6, 0.3));
            a.aside(-16.5)
        }
        // an arm goes somewhere with something in its hand: whoever plays it knows how fast
        "servo" => {
            let mut a = t(2.0);
            a.turns(760.0, 0.30, 0.20, (43.0, 0.35), (43.0, 0.010));
            a.turns(1523.0, 0.10, 0.08, (43.0, 0.35), (43.0, 0.012));
            a.turns(186.0, 0.65, 0.17, (21.0, 0.25), (21.0, 0.015));
            a.draught(5000.0, 0.4, 0.09, (43.0, 0.5));
            a.cased_round(0.32, 0.55);
            a.aside(-21.0)
        }

        // ------------------------------------------------- what breaks
        // the wheel comes round, the plate goes over: once a beat; and there is always something between the teeth
        "jaws" => {
            let mut a = r(4.4);
            for i in 0..4 {
                let q = BEAT * i as f32;
                a.thump(q, 88.0, 42.0, 0.030, 0.090, 1.5);
                a.clack(q, 112.0, 0.0016, 1.0);
                a.clack(q + 0.46, 168.0, 0.0010, 0.55);
                for _ in 0..6 { let d = v(0.02, 0.42); a.struck(q + d, v(300.0, 760.0), 1.4, SHELL, 0.0002, v(0.3, 0.9)); a.tear(q + d, 2400.0, 800.0, 0.8, 0.0002, 0.010, v(0.3, 0.9)); }
                a.crumble(q, &[(0.0, 130.0), (0.5, 20.0)], 600.0, 2700.0, 0.004, &[(0.0, 0.5), (0.5, 0.0)]);
                a.creak(q + 0.55, &[(0.0, 26.0), (0.4, 9.0)], 141.0, 0.9, CAST, 0.4, &[(0.0, 0.3), (0.4, 0.0)]);
            }
            let mut a = a.folded(4.4);
            a.turns(34.0, 0.9, 0.24, (1.0 / BEAT, 0.3), OFF);
            a.draught(95.0, 0.9, 0.45, (1.0 / BEAT, 0.4));
            a.round(-12.8)
        }
        // a wheel three metres high that nobody could stop in less than a minute
        "flywheel" => {
            let mut a = t(4.4);
            a.draught(150.0, 0.8, 0.9, (0.45, 0.1));
            a.draught(480.0, 0.7, 0.20, (0.45, 0.1));
            a.blades(1.0 / BEAT * 6.0, 0.55, 1.4);
            a.blades(1.0 / BEAT, 0.45, 0.8);
            a.turns(34.0, 0.8, 0.30, (1.0 / BEAT, 0.3), OFF);
            for i in 0..4 { a.struck(BEAT * i as f32 + 0.2, 262.0, 0.5, CAST, 0.0016, 0.16); }
            a.cased_round(1.70, 0.50);
            a.aside(-18.5)
        }
        // two shafts with hooks on them, toward one another
        "shredder" => {
            let mut a = r(3.3);
            for i in 0..10 { let q = 0.33 * i as f32; a.clack(q, if i % 2 == 0 { 207.0 } else { 233.0 }, 0.0006, 0.8); a.struck(q, v(340.0, 700.0), 1.3, SHELL, 0.0002, v(0.5, 1.0)); a.tear(q, 1900.0, 600.0, 0.6, 0.001, 0.035, v(0.4, 1.1)); }
            a.crumble(0.0, &[(0.0, 75.0), (3.3, 75.0)], 500.0, 2900.0, 0.005, &[(0.0, 0.55), (3.3, 0.55)]);
            let mut a = a.folded(3.3);
            a.turns(55.0, 0.95, 0.42, (3.03, 0.3), (3.03, 0.030));
            a.turns(275.0, 0.7, 0.15, (3.03, 0.4), (3.03, 0.030));
            a.draught(180.0, 0.8, 0.40, (3.03, 0.3));
            a.restless(7.0, 0.25);
            a.cased_round(1.30, 0.65);
            a.round(-13.0)
        }
        // the same two with nobody between them
        "shafts" => {
            let mut a = r(3.3);
            for i in 0..10 { a.clack(0.33 * i as f32, if i % 2 == 0 { 207.0 } else { 233.0 }, 0.0008, 0.45); }
            let mut a = a.folded(3.3);
            a.turns(55.0, 0.9, 0.32, (3.03, 0.2), (3.03, 0.008));
            a.turns(58.0, 0.9, 0.18, (3.03, 0.2), (3.03, 0.008));
            a.turns(275.0, 0.5, 0.08, (3.03, 0.4), (3.03, 0.008));
            a.draught(5200.0, 0.5, 0.035, (3.03, 0.6));
            a.cased_round(1.30, 0.75);
            a.aside(-18.3)
        }
        // it is not hungry; that is only how it stands there
        "growl" => {
            let mut a = t(4.4);
            throat(&mut a, 0.0, 0.17, 0.34, 0.75, &[Gasp(0.0, 1.0, 0.8, 0.05, UH), Gasp(1.4, 1.14, 1.0, 0.05, OO), Gasp(2.9, 0.90, 0.9, 0.05, UH), Gasp(4.4, 1.0, 0.8, 0.05, UH)]);
            let mut a = a.looped(0.5);
            a.turns(37.0, 0.8, 0.25, (0.5, 0.3), (0.5, 0.02));
            a.draught(120.0, 0.9, 0.25, (0.5, 0.3));
            a.aside(-17.0)
        }
        // nine times a second it throws everything up and lets it fall
        "shake" => {
            let mut a = r(2.0);
            for i in 0..18 { let q = i as f32 / 9.0; a.struck(q, 300.0 + 22.0 * (i % 4) as f32, 0.20, STEEL, 0.0005, 0.8); a.clack(q, 188.0, 0.0010, 0.8); for _ in 0..3 { a.struck(q + v(0.02, 0.10), v(420.0, 1500.0), 1.0, SHELL, 0.0003, v(0.15, 0.55)); } }
            let mut a = a.folded(2.0);
            a.turns(45.0, 0.8, 0.22, (9.0, 0.6), OFF);
            a.draught(240.0, 0.8, 0.28, (9.0, 0.7));
            a.round(-15.3)
        }

        // ------------------------------------------------- the house by itself
        // a hundred times a second, whether anybody is there or not
        "hum" => {
            let mut a = t(4.0);
            for (f, w) in [(50.0, 0.12), (100.0, 0.52), (200.0, 0.32), (300.0, 0.20), (400.0, 0.12), (600.0, 0.10), (800.0, 0.035)] { a.turns(f, 0.0, w, (0.5, 0.12), OFF); }
            a.turns(100.25, 0.2, 0.16, OFF, OFF);
            // (one of its plates is loose)
            a.turns(1200.0, 0.5, 0.022, (0.25, 1.0), (100.0, 0.02));
            a.aside(-24.0)
        }
        // behind a door with a sign on it
        "mains" => {
            let mut a = t(4.0);
            for (f, w) in [(50.0, 0.50), (100.0, 0.36), (150.0, 0.34), (250.0, 0.20), (350.0, 0.10), (450.0, 0.06)] { a.turns(f, 0.25, w, (0.75, 0.10), OFF); }
            a.draught(6200.0, 0.4, 0.028, (100.0, 0.9));
            for _ in 0..3 { let q = v(0.0, 3.8); a.snap(q, 0.10); }
            a.aside(-23.5)
        }
        // so much of it that everything loose in the hall sings along
        "magnet" => {
            let mut a = r(4.0);
            a.creak(0.0, &[(0.0, 50.0), (4.0, 50.0)], 1150.0, 0.10, STEEL, 0.20, &[(0.0, 0.10), (1.2, 0.22), (2.6, 0.06), (4.0, 0.10)]);
            let mut a = a.folded(4.0);
            for (f, w) in [(100.0, 0.62), (101.5, 0.40), (200.0, 0.34), (300.0, 0.20), (400.0, 0.14), (700.0, 0.05)] { a.turns(f, 0.35, w, OFF, OFF); }
            a.turns(50.0, 0.0, 0.40, OFF, OFF);
            a.cased_round(1.40, 0.40);
            a.aside(-16.8)
        }
        // five blades, somewhere behind a grating, and all the air there is goes past them
        "fan" => {
            let mut a = t(3.0);
            a.draught(180.0, 0.8, 0.95, OFF);
            a.draught(560.0, 0.7, 0.28, OFF);
            a.blades(12.0, 0.75, 1.5);
            a.draught(5000.0, 0.6, 0.05, (2.4, 0.4));
            a.turns(49.0, 0.7, 0.16, (2.4, 0.3), OFF);
            for i in 0..7 { a.struck(3.0 * i as f32 / 7.0, 620.0, 0.5, TIN, 0.0004, 0.12); }
            a.cased_round(1.60, 0.50);
            a.aside(-19.8)
        }
        "pump" => {
            let mut a = r(2.2);
            a.creak(0.0, &[(0.0, 22.0), (2.2, 22.0)], 300.0, 0.4, CAST, 0.10, &[(0.0, 0.26), (2.2, 0.26)]);
            let mut a = a.folded(2.2);
            a.turns(88.0, 0.8, 0.30, (22.0, 0.25), (1.4, 0.006));
            a.turns(616.0, 0.35, 0.09, (22.0, 0.3), (1.4, 0.006));
            a.draught(420.0, 0.6, 0.24, (22.0, 0.4));
            a.cased_round(0.90, 0.70);
            a.aside(-18.5)
        }
        // it breathes. It has not been let out since the house was built
        "furnace" => {
            let mut a = r(7.7);
            for _ in 0..46 { a.tear(v(0.0, 7.6), v(1300.0, 4600.0), 900.0, 0.8, 0.0004, v(0.002, 0.008), v(0.1, 0.7)); }
            for _ in 0..9 { a.thump(v(0.0, 7.6), v(70.0, 100.0), 45.0, 0.04, 0.07, v(0.2, 0.5)); }
            let mut a = a.folded(7.7);
            let mut b = t(7.7);
            b.draught(90.0, 1.0, 0.95, (0.39, 0.30));
            b.draught(190.0, 0.9, 0.42, (0.52, 0.40));
            b.draught(620.0, 0.8, 0.08, (0.39, 0.50));
            b.restless(11.0, 0.55);
            a.lay(&b, 0.0, 1.0);
            a.draught(5600.0, 0.8, 0.045, (0.39, 0.6));
            a.turns(41.0, 0.6, 0.20, (0.39, 0.4), (0.39, 0.02));
            a.aside(-15.8)
        }
        // a burner that is really open: it is torn, a hundred times a second
        "roar" => {
            let mut a = t(4.4);
            a.draught(140.0, 1.0, 1.0, (0.7, 0.2));
            a.draught(420.0, 0.9, 0.55, (0.9, 0.3));
            a.draught(1500.0, 0.8, 0.16, (0.7, 0.3));
            a.blades(100.0, 0.55, 1.0);
            a.restless(17.0, 0.45);
            a.draught(5400.0, 0.9, 0.12, (0.9, 0.3));
            a.aside(-14.3)
        }
        // iron, running: it has more weight than water and no voice of its own
        "pour" => {
            let mut a = r(4.4);
            let mut q = 0.0;
            while q < 4.35 { a.blob(q, v(0.06, 0.13), v(74.0, 135.0), v(140.0, 270.0), v(0.3, 0.9)); q += v(0.03, 0.09); }
            for _ in 0..170 { a.tear(v(0.0, 4.35), v(2300.0, 5000.0), 1800.0, 0.8, 0.0003, v(0.002, 0.006), v(0.2, 1.1)); }
            let mut a = a.folded(4.4);
            let mut b = t(4.4);
            b.draught(390.0, 0.6, 0.80, (0.9, 0.2));
            b.draught(85.0, 0.9, 0.40, (0.7, 0.2));
            b.restless(14.0, 0.35);
            a.lay(&b, 0.0, 1.0);
            a.draught(6400.0, 0.7, 0.22, (1.3, 0.4));
            a.aside(-14.5)
        }
        // it stands, and it is not asleep
        "bath" => {
            let mut a = r(6.6);
            for _ in 0..22 { let f = v(62.0, 118.0); a.blob(v(0.0, 6.5), v(0.12, 0.22), f, f * v(1.3, 1.9), v(0.3, 1.0)); }
            a.crumble(0.0, &[(0.0, 5.0), (6.5, 5.0)], 2500.0, 6500.0, 0.006, &[(0.0, 0.10), (6.5, 0.10)]);
            let mut a = a.folded(6.6);
            a.draught(78.0, 0.9, 0.42, (0.3, 0.3));
            a.draught(5600.0, 0.6, 0.045, (0.45, 0.6));
            a.aside(-19.0)
        }
        // iron that has only been put by the fire to wait: it ticks
        "oven" => {
            let mut a = r(5.5);
            for _ in 0..26 { a.struck(v(0.0, 5.4), v(1400.0, 2700.0), 0.05, STEEL, 0.00008, v(0.2, 0.9)); }
            for _ in 0..6 { let q = v(0.0, 5.0); a.struck(q, v(300.0, 420.0), 0.5, PLATE, 0.0004, 0.7); a.struck(q + 0.11, v(300.0, 420.0), 0.4, PLATE, 0.0004, 0.4); }
            let mut a = a.folded(5.5);
            a.draught(150.0, 0.7, 0.20, (0.36, 0.3));
            a.draught(5200.0, 0.6, 0.05, (0.55, 0.5));
            a.aside(-20.0)
        }
        // a leak: high up, where one only notices it when it stops
        "steam" => {
            let mut a = t(3.7);
            a.draught(6900.0, 0.8, 0.70, (0.8, 0.25));
            a.draught(2600.0, 0.5, 0.05, (0.8, 0.4));
            a.restless(13.0, 0.30);
            a.draught(260.0, 0.6, 0.10, (0.5, 0.3));
            a.round(-23.5)
        }
        // a hammer that stands with steam on it: it lets a little go, once a beat, so as not to do anything it would be sorry for
        "steamwait" => {
            let mut a = r(4.4);
            for i in 0..4 { let q = BEAT * i as f32; a.jet(q, &[(0.0, 0.0), (0.02, 0.45), (0.18, 0.2), (0.5, 0.0)], 1.0, 0.7); a.struck(q, 178.0, 0.6, CAST, 0.0010, 0.4); a.struck(q + 0.62, 1100.0, 0.06, STEEL, 0.0002, 0.12); }
            let mut a = a.folded(4.4);
            a.draught(6500.0, 0.7, 0.13, (0.9, 0.3));
            a.turns(44.0, 0.6, 0.12, OFF, OFF);
            a.aside(-19.0)
        }
        "boil" => {
            let mut a = r(4.4);
            for _ in 0..74 { let f = v(150.0, 430.0); a.blob(v(0.0, 4.35), v(0.03, 0.10), f, f * v(1.5, 2.4), v(0.15, 0.8)); }
            for i in 0..5 { a.struck(0.88 * i as f32 + 0.3, 520.0, 0.5, TIN, 0.0005, 0.16); }
            let mut a = a.folded(4.4);
            a.draught(170.0, 0.8, 0.34, (0.7, 0.3));
            a.draught(5800.0, 0.6, 0.05, (0.9, 0.5));
            a.aside(-18.5)
        }
        // a flame as large as a hand, blue, for hours
        // a tray of coals: they hold their breath, tick as they fall in on themselves, and draw it again
        "coals" => {
            let mut a = r(5.5);
            for _ in 0..15 { let q = v(0.0, 5.4); a.struck(q, v(1650.0, 3400.0), 0.05, TIN, 0.0001, v(0.10, 0.45)); }
            for _ in 0..22 { a.tear(v(0.0, 5.4), v(3800.0, 6800.0), 2400.0, 0.8, 0.0002, v(0.001, 0.003), v(0.08, 0.5)); }
            let mut a = a.folded(5.5);
            let mut b = t(5.5);
            b.draught(165.0, 0.9, 0.62, (0.1818, 0.55));
            b.draught(880.0, 0.7, 0.22, (0.1818, 0.60));
            b.draught(3900.0, 0.7, 0.07, (0.3636, 0.5));
            b.restless(13.0, 0.35);
            a.lay(&b, 0.0, 1.0);
            a.round(-23.0)
        }
        "gasring" => {
            let mut a = t(3.0);
            a.draught(520.0, 0.5, 0.30, (1.3, 0.2));
            a.draught(5200.0, 0.7, 0.20, (1.3, 0.25));
            a.restless(15.0, 0.4);
            a.turns(141.0, 0.0, 0.05, (3.0, 0.5), (3.0, 0.01));
            a.aside(-25.5)
        }

        // ------------------------------------------------- what runs, and what runs out
        // so much thread to a turn
        "winder" => {
            let mut a = r(2.2);
            for i in 0..4 { a.struck(0.55 * i as f32, 505.0, 0.9, WOOD, 0.0004, 0.6); a.tic(0.55 * i as f32, 0.95, 0.22); }
            let mut a = a.folded(2.2);
            a.turns(432.0, 0.45, 0.19, (23.0, 0.25), (23.0, 0.010));
            a.turns(144.0, 0.6, 0.12, (23.0, 0.2), OFF);
            a.draught(5000.0, 0.5, 0.13, (23.0, 0.4));
            a.cased_round(0.60, 0.50);
            a.aside(-20.5)
        }
        // two reels, never at the same speed: the one gets what the other loses
        "reels" => {
            let mut a = r(4.4);
            for i in 0..13 { a.tic(4.4 * i as f32 / 13.0, 0.9, 0.20); }
            for i in 0..9 { a.struck(4.4 * i as f32 / 9.0 + 0.05, 700.0, 0.8, WOOD, 0.0003, 0.22); }
            let mut a = a.folded(4.4);
            a.turns(196.0, 0.4, 0.10, (2.95, 0.4), (2.95, 0.012));
            a.turns(277.0, 0.4, 0.08, (2.05, 0.4), (2.05, 0.012));
            a.draught(5600.0, 0.6, 0.10, (2.5, 0.4));
            a.aside(-24.0)
        }
        // a spinning wheel, and whoever sits at it has time
        "wheel" => {
            let mut a = r(5.0);
            for i in 0..8 { let q = 0.625 * i as f32; a.struck(q, 640.0 + 30.0 * (i % 2) as f32, 1.0, WOOD, 0.0006, 0.6); a.creak(q + 0.28, &[(0.0, 26.0), (0.18, 48.0)], 470.0, 1.0, WOOD, 0.4, &[(0.0, 0.0), (0.1, 0.16), (0.19, 0.0)]); }
            let mut a = a.folded(5.0);
            a.draught(310.0, 0.6, 0.12, (1.6, 0.6));
            a.round(-24.0)
        }
        // it goes out of somebody through a hose, and there is air in it
        "drain" => {
            let mut a = r(3.3);
            for _ in 0..58 { let f = v(330.0, 760.0); a.blob(v(0.0, 3.25), v(0.02, 0.05), f, f * v(1.4, 2.1), v(0.1, 0.5)); }
            for i in 0..3 { a.blob(BEAT * i as f32 + 0.1, 0.14, 150.0, 235.0, 0.9); a.air(BEAT * i as f32 + 0.1, &[(0.0, 600.0), (0.35, 1100.0)], 0.4, &[(0.0, 0.0), (0.1, 0.20), (0.4, 0.0)]); }
            let mut a = a.folded(3.3);
            a.draught(480.0, 0.5, 0.10, (2.7, 0.4));
            a.round(-19.8)
        }
        // one after another, up through a glass
        "vein" => {
            let mut a = r(4.4);
            for i in 0..4 { for (d, k) in [(0.0, 1.0), (0.13, 1.2), (0.22, 1.35)] { let f = 260.0 * k * v(0.95, 1.05); a.blob(BEAT * i as f32 + d, 0.07, f, f * 1.9, 0.8 / k); } }
            let mut a = a.folded(4.4);
            a.draught(140.0, 0.7, 0.16, (1.0 / BEAT, 0.6));
            a.round(-23.0)
        }
        // somewhere. One counts, and then one waits for it
        "drip" => {
            let mut a = r(6.6);
            for (q, k) in [(0.4, 1.0), (1.9, 1.08), (3.05, 0.94), (4.9, 1.0), (5.12, 1.5)] { let f = 330.0 * k; a.tear(q, 1500.0, 700.0, 0.7, 0.0006, 0.006, 0.5); a.blob(q, 0.050, f, f * 2.1, 0.9); a.blob(q + 0.055, 0.030, f * 1.7, f * 3.0, 0.3); }
            let mut a = a.folded(6.6);
            a.draught(110.0, 0.7, 0.05, (0.3, 0.3));
            a.round(-25.5)
        }
        // nothing else is heard in there: whoever wants to say something says it here
        "water" => {
            let mut a = r(4.0);
            for _ in 0..90 { let f = v(420.0, 1100.0); a.blob(v(0.0, 3.95), v(0.015, 0.05), f, f * v(1.5, 2.2), v(0.1, 0.4)); }
            let mut a = a.folded(4.0);
            a.draught(1500.0, 1.6, 0.80, (0.75, 0.15));
            a.draught(5600.0, 1.0, 0.55, (0.5, 0.15));
            a.draught(230.0, 0.9, 0.35, (0.75, 0.2));
            a.restless(9.0, 0.2);
            a.round(-15.0)
        }
        // the same, out of a row of nozzles, and it is hot
        "wash" => {
            let mut a = t(3.3);
            a.draught(6000.0, 1.0, 0.90, (1.8, 0.2));
            a.draught(720.0, 0.9, 0.24, (1.8, 0.4));
            a.draught(200.0, 0.8, 0.30, (0.9, 0.3));
            for i in 0..6 { a.tear(0.55 * i as f32, 1300.0, 600.0, 0.7, 0.004, 0.05, 0.55); }
            a.restless(11.0, 0.3);
            a.round(-16.3)
        }

        // ------------------------------------------------- what keeps count
        // two notes, a beat apart
        "pendulum" => { let mut a = r(2.2); for (q, f) in [(0.0, 860.0), (BEAT, 690.0)] { a.struck(q, f, 1.1, WOOD, 0.0002, 1.0); a.tic(q + 0.024, 0.9, 0.22); } let mut a = a.folded(2.2); a.draught(150.0, 0.6, 0.03, OFF); a.round(-24.0) }
        "ticker" => { let mut a = r(2.0); for i in 0..18 { if i != 7 && i != 8 && i != 15 { a.tic(i as f32 / 9.0, 0.88, 0.7); a.struck(i as f32 / 9.0 + 0.010, 620.0, 0.8, WOOD, 0.0003, 0.35); } } let mut a = a.folded(2.0); a.turns(216.0, 0.3, 0.02, OFF, OFF); a.round(-25.0) }
        "pen" => { let mut a = r(3.3); let mut q = 0.0; while q < 2.9 { let l = v(0.03, 0.09); a.air(q, &[(0.0, v(4300.0, 5600.0)), (l, v(4600.0, 6600.0))], 0.45, &[(0.0, 0.0), (0.01, 0.6), (l * 0.8, 0.45), (l, 0.0)]); q += l + if v(0.0, 1.0) < 0.2 { v(0.1, 0.22) } else { 0.014 }; } a.folded(3.3).round(-27.0) }
        // figures go round behind little windows, and none of them is in a hurry but the last
        "drums" => { let mut a = r(4.4); for i in 0..44 { let q = 0.1 * i as f32; a.tic(q, 1.05, 0.30); if i % 10 == 0 { a.struck(q + 0.02, 460.0, 1.0, WOOD, 0.0004, 0.8); } } let mut a = a.folded(4.4); a.turns(88.0, 0.6, 0.03, OFF, OFF); a.round(-23.5) }
        // knock, knock; and, after one has stopped waiting, knock
        "cams" => { let mut a = r(4.4); for (q, w) in [(0.0, 1.0), (0.55, 0.85), (2.20, 1.0)] { a.struck(q, 236.0, 1.5, WOOD, 0.0008, w); a.clack(q, 150.0, 0.0016, w * 0.8); a.air(q + 0.12, &[(0.0, 700.0), (0.5, 420.0)], 0.5, &[(0.0, 0.0), (0.15, 0.10 * w), (0.55, 0.0)]); } let mut a = a.folded(4.4); a.turns(59.0, 0.7, 0.09, OFF, OFF); a.round(-19.5) }
        // brass, five to the second, and wheels behind that
        "clockwork" => { let mut a = r(2.0); for i in 0..10 { a.tic(0.2 * i as f32, if i % 2 == 0 { 0.8 } else { 0.95 }, 0.55); a.struck(0.2 * i as f32, 1900.0, 0.25, BRASS, 0.0001, 0.2); } a.creak(0.0, &[(0.0, 31.0), (2.0, 31.0)], 1450.0, 0.20, BRASS, 0.05, &[(0.0, 0.06), (2.0, 0.06)]); a.folded(2.0).round(-26.0) }
        // paper goes through somebody's mouth
        "paper" => { let mut a = r(3.0); for i in 0..6 { let q = 0.5 * i as f32; a.creak(q, &[(0.0, 58.0), (0.20, 58.0)], 1500.0, 0.8, WOOD, 0.02, &[(0.0, 0.35), (0.195, 0.35), (0.2, 0.0)]); a.air(q, &[(0.0, 5000.0), (0.22, 6200.0)], 0.7, &[(0.0, 0.0), (0.02, 0.22), (0.2, 0.18), (0.23, 0.0)]); } a.folded(3.0).round(-25.5) }
        // fourteen teeth to the second
        "ringgear" => { let mut a = r(2.0); for i in 0..28 { let q = i as f32 / 14.0; a.clack(q, 331.0, 0.0006, 0.6); a.struck(q, 905.0, 0.10, STEEL, 0.0002, 0.35); } let mut a = a.folded(2.0); a.turns(70.0, 0.8, 0.16, (14.0, 0.4), OFF); a.turns(331.0, 0.5, 0.06, (14.0, 0.5), OFF); a.aside(-19.5) }
        // a ring as large as a room turns on dry rollers
        "ring" => { let mut a = r(4.4); for i in 0..8 { let q = 0.55 * i as f32; a.creak(q, &[(0.0, 16.0), (0.25, 38.0), (0.48, 14.0)], 372.0 * (1.0 + 0.04 * (i % 3) as f32), 0.9, CAST, 0.5, &[(0.0, 0.0), (0.25, 0.55), (0.5, 0.0)]); } let mut a = a.folded(4.4); a.draught(130.0, 0.9, 0.34, (1.8, 0.3)); a.turns(39.0, 0.7, 0.14, OFF, OFF); a.aside(-18.5) }
        // worms, as thick as a leg, lift what is on them by a hair for each turn
        "screws" => { let mut a = r(2.2); a.creak(0.0, &[(0.0, 19.0), (2.2, 19.0)], 226.0, 0.5, CAST, 0.05, &[(0.0, 0.6), (2.2, 0.6)]); let mut a = a.folded(2.2); a.turns(133.5, 0.8, 0.18, (19.0, 0.3), (0.9, 0.02)); a.turns(667.0, 0.2, 0.05, (19.0, 0.4), (0.9, 0.02)); a.draught(5200.0, 0.4, 0.04, (0.9, 0.5)); a.cased_round(1.00, 0.60); a.aside(-20.0) }

        // ------------------------------------------------- what hangs, and those who hang there
        // forty of them, from hooks, and somebody has opened a door
        "frames" => {
            let mut a = r(8.8);
            for (i, q) in [0.0, 1.3, 2.05, 3.4, 4.7, 5.35, 6.9, 7.8].into_iter().enumerate() { a.creak(q, &[(0.0, 7.0), (0.3, 19.0), (0.65, 6.0)], [505.0, 446.0, 586.0, 472.0][i % 4], 0.6, CAST, 0.4, &[(0.0, 0.0), (0.3, 0.45), (0.7, 0.0)]); }
            for _ in 0..12 { a.struck(v(0.0, 8.7), v(1300.0, 2600.0), 1.2, LINK, 0.0002, v(0.10, 0.40)); }
            let mut a = a.folded(8.8);
            a.draught(110.0, 0.8, 0.09, (0.23, 0.4));
            a.aside(-22.5)
        }
        "chainsway" => { let mut a = r(6.6); for i in 0..3 { let q = 2.2 * i as f32; for j in 0..9 { a.struck(q + 0.10 * j as f32, 372.0 + 47.0 * (j % 3) as f32, 1.6, LINK, 0.0006, 0.40 + 0.14 * (4 - (j as i32 - 4).abs()) as f32); } a.creak(q + 0.95, &[(0.0, 6.0), (0.4, 14.0), (0.8, 5.0)], 205.0, 0.9, CAST, 0.4, &[(0.0, 0.0), (0.4, 0.5), (0.85, 0.0)]); } a.folded(6.6).aside(-20.0) }
        // two bags in a frame, in and out, for somebody
        "lungs" => { let mut a = r(6.6); for i in 0..2 { let q = 3.3 * i as f32; a.air(q, &[(0.0, 260.0), (1.2, 520.0)], 0.5, &[(0.0, 0.0), (0.6, 0.45), (1.1, 0.3), (1.25, 0.0)]); a.struck(1.32 + q, 280.0, 1.2, WOOD, 0.0010, 0.45); a.air(q + 1.45, &[(0.0, 480.0), (1.6, 190.0)], 0.5, &[(0.0, 0.0), (0.2, 0.5), (0.9, 0.25), (1.7, 0.0)]); a.creak(q + 0.2, &[(0.0, 11.0), (0.8, 20.0)], 330.0, 1.1, WOOD, 0.5, &[(0.0, 0.0), (0.5, 0.16), (0.9, 0.0)]); a.air(q + 1.45, &[(0.0, 5200.0), (1.0, 4600.0)], 0.5, &[(0.0, 0.0), (0.2, 0.05), (1.1, 0.0)]); } a.folded(6.6).round(-20.8) }
        // the slats of it, three to the second, and something wet between them
        "tongue" => { let mut a = r(4.0); for i in 0..12 { let q = i as f32 / 3.0; a.struck(q, 188.0 + 9.0 * (i % 3) as f32, 1.6, WOOD, 0.0012, 0.9); a.struck(q + 0.04, 205.0, 0.14, PLATE, 0.0010, 0.35); a.blob(q + 0.14, 0.07, v(170.0, 230.0), v(320.0, 440.0), 0.35); } let mut a = a.folded(4.0); a.turns(47.2, 0.7, 0.12, (3.0, 0.3), OFF); a.draught(150.0, 0.8, 0.26, (3.0, 0.4)); a.aside(-19.0) }
        // a hole with air going down it, and now and then it closes on something
        "throat" => { let mut a = r(6.6); for q in [1.1, 4.4] { a.blob(q, 0.20, 170.0, 88.0, 0.9); a.blob(q + 0.26, 0.14, 120.0, 72.0, 0.6); } let mut a = a.folded(6.6); let mut b = t(6.6); b.draught(1000.0, 1.6, 0.9, (0.3, 0.5)); b.round_through(&[(150.0, 0.0030, 1.0), (330.0, 0.0028, 0.7), (640.0, 0.0025, 0.30)], 1.0); a.lay(&b, 0.0, 1.0); a.turns(41.0, 0.5, 0.10, (0.3, 0.6), OFF); a.aside(-18.5) }
        // many of them, on their shelves. One cannot make out a word, and it stops when one comes nearer
        "murmur" => {
            let mut a = r(9.0);
            for _ in 0..46 {
                let (q, high) = (v(0.0, 8.8), v(0.42, 1.0));
                let m: [Mouth; 4] = [UH, OO, AH, MM];
                let (one, two) = (m[v(0.0, 3.99) as usize], m[v(0.0, 3.99) as usize]);
                throat(&mut a, q, high, 0.95, 0.05, &[Gasp(0.0, 1.0, 0.0, 0.05, one), Gasp(0.06, v(0.95, 1.15), 0.6, 0.03, one), Gasp(0.17, v(0.9, 1.1), 0.25, 0.03, MM), Gasp(0.27, v(0.9, 1.1), 0.6, 0.03, two), Gasp(0.42, 0.85, 0.0, 0.03, two)]);
            }
            a.dull(620.0);
            a.folded(9.0).round(-25.0)
        }
        "whisper" => {
            let mut a = r(6.0);
            for _ in 0..95 { let (q, l) = (v(0.0, 5.9), v(0.05, 0.16)); for (f, w) in [(v(520.0, 1200.0), 0.30), (v(1700.0, 2900.0), 0.24), (6000.0, 0.34)] { a.air(q, &[(0.0, f), (l, f * v(0.85, 1.2))], 0.28, &[(0.0, 0.0), (l * 0.3, w * 0.5), (l, 0.0)]); } }
            a.folded(6.0).round(-27.5)
        }
        // she hums at her work, on two notes. She was a machine for songs once
        "song" => {
            let mut a = t(9.4);
            let f = 0.94;
            throat(&mut a, 0.2, f, 1.02, 0.0, &[Gasp(0.0, 1.0, 0.0, 0.05, MM), Gasp(0.25, 1.0, 0.8, 0.04, MM), Gasp(1.9, 1.0, 0.8, 0.04, MM), Gasp(2.1, 1.189, 0.9, 0.04, MM), Gasp(4.0, 1.189, 0.8, 0.04, MM), Gasp(4.25, 1.0, 0.8, 0.04, MM), Gasp(5.6, 1.0, 0.6, 0.04, MM), Gasp(6.0, 0.891, 0.8, 0.04, MM), Gasp(7.9, 0.885, 0.5, 0.05, MM), Gasp(8.5, 0.88, 0.0, 0.05, MM)]);
            a.dull(1500.0);
            a.looped(0.6).aside(-21.8)
        }
        // three pipes that somebody has saved, and one of them has a dent
        "organ" => {
            let mut a = t(8.8);
            for (f, w, s) in [(147.0, 0.24, 0.23), (196.8, 0.20, 0.34), (218.0, 0.16, 0.23), (294.0, 0.08, 0.45)] { a.turns(f, 0.25, w, (s, 0.85), (5.1, 0.004)); }
            a.draught(330.0, 0.5, 0.13, (0.23, 0.6));
            a.draught(5200.0, 0.5, 0.035, (0.34, 0.6));
            a.aside(-20.8)
        }
        // How the air goes down the shaft: past doors, gratings, the mouths of pipes. It is only the ventilation. There are six of them, far down, and they hold their note for as long as one
        // listens
        "choir" => {
            let mut a = t(12.0);
            for (mouth, w) in [([330.0, 700.0, 2100.0], 1.0), ([560.0, 980.0, 2300.0], 0.75)] {
                let mut b = t(12.0);
                for (i, f) in [94.4, 141.6, 188.8, 212.4, 283.2, 377.6].into_iter().enumerate() {
                    b.turns(f * v(0.995, 1.005), 0.85, [1.0, 0.9, 0.8, 0.45, 0.6, 0.4][i], ([0.083, 0.167, 0.25, 0.167, 0.333, 0.25][i], 0.95), (v(4.4, 5.6), 0.007));
                }
                b.draught(560.0, 1.6, 0.20, (0.167, 0.9));
                b.round_through(&[(mouth[0], 0.0048, 1.0), (mouth[1], 0.0042, 0.40), (mouth[2], 0.0030, 0.05)], w);
                a.lay(&b, 0.0, 1.0);
            }
            a.draught(260.0, 0.9, 0.12, (0.17, 0.5));
            a.round(-25.5)
        }
        // One, for the whole house. Every press waits for it
        "heart" => {
            let mut a = r(BEAT * 8.0);
            for i in 0..8 {
                let (q, w) = (BEAT * i as f32, [1.0, 0.96, 1.0, 0.93, 1.0, 0.97, 0.95, 0.98][i]);
                a.thump(q, 74.0, 39.0, 0.030, 0.070, 1.6 * w);
                a.struck(q, 118.0, 1.0, CAST, 0.0050, 0.55 * w);
                a.thump(q + 0.25, 60.0, 35.0, 0.030, 0.055, 1.0 * w);
                a.air(q + 0.02, &[(0.0, 330.0), (0.2, 190.0)], 0.7, &[(0.0, 0.0), (0.03, 0.22 * w), (0.22, 0.0)]);
                a.air(q + 0.27, &[(0.0, 5200.0), (0.3, 4300.0)], 0.7, &[(0.0, 0.0), (0.03, 0.05), (0.3, 0.0)]);
            }
            // (whoever has only a small loudspeaker hears what the weight of it does to the pipes)
            a.press(1.9);
            a.folded(BEAT * 8.0).round(-16.5)
        }

        // ------------------------------------------------- others of the same kind, and what is small
        // a bridge as wide as the hall, on wheels, with a ladle under it
        "bridge" => {
            let mut a = r(4.4);
            for i in 0..4 { for d in [0.0, 0.16] { a.clack(BEAT * i as f32 + d, 126.0, 0.0018, 0.7); a.thump(BEAT * i as f32 + d, 90.0, 55.0, 0.015, 0.05, 0.5); } }
            a.creak(2.4, &[(0.0, 8.0), (0.5, 19.0), (1.0, 6.0)], 178.0, 0.9, CAST, 0.4, &[(0.0, 0.0), (0.5, 0.35), (1.0, 0.0)]);
            let mut a = a.folded(4.4);
            a.turns(106.0, 0.8, 0.30, (4.5, 0.25), (4.5, 0.012));
            a.turns(318.0, 0.4, 0.08, (4.5, 0.3), (4.5, 0.012));
            a.draught(95.0, 0.9, 0.42, (1.8, 0.3));
            a.cased_round(1.50, 0.75);
            a.aside(-17.3)
        }
        // by hand, or by something that used to be one: tooth after tooth, and a rest after each fourth
        "winch" => {
            let mut a = r(3.3);
            for i in 0..12 { if i % 4 != 3 { let q = 0.275 * i as f32; a.clack(q, 288.0 + 14.0 * (i % 4) as f32, 0.0006, 0.8); a.struck(q, 860.0, 0.12, STEEL, 0.0002, 0.4); } }
            for i in 0..3 { a.tone(BEAT * i as f32, &[(0.0, 66.0), (0.8, 78.0)], 0.8, (3.6, 0.02), &[(0.0, 0.0), (0.2, 0.26), (0.75, 0.22), (0.85, 0.0)]); }
            a.folded(3.3).aside(-18.3)
        }
        // what carries the blocks: rollers, and a weight one hears in how evenly it goes
        "carrier" => {
            let mut a = r(4.4);
            for i in 0..11 { a.struck(0.4 * i as f32, 205.0, 0.12, PLATE, 0.0018, 0.6); a.thump(0.4 * i as f32, 96.0, 70.0, 0.01, 0.035, 0.4); }
            let mut a = a.folded(4.4);
            a.turns(96.0, 0.6, 0.26, (2.5, 0.2), (2.5, 0.006));
            a.turns(192.7, 0.3, 0.12, (2.5, 0.2), OFF);
            a.draught(330.0, 0.6, 0.10, (2.5, 0.4));
            a.cased_round(1.20, 0.70);
            a.aside(-19.5)
        }
        // rollers with rubber on them, against one another, and something thin between
        "rollers" => {
            let mut a = r(3.3);
            for i in 0..3 { a.creak(BEAT * i as f32 + 0.35, &[(0.0, 120.0), (0.12, 190.0)], 760.0, 0.9, WOOD, 0.4, &[(0.0, 0.0), (0.06, 0.18), (0.13, 0.0)]); }
            let mut a = a.folded(3.3);
            a.turns(123.0, 0.6, 0.20, (3.6, 0.3), (3.6, 0.010));
            a.draught(230.0, 0.8, 0.26, (3.6, 0.3));
            a.draught(5000.0, 0.7, 0.07, (3.6, 0.5));
            a.cased_round(1.00, 0.60);
            a.aside(-22.5)
        }
        // up and down between the shelves
        "mast" => {
            let mut a = r(4.4);
            for i in 0..20 { a.tic(0.22 * i as f32, 1.1, 0.10); }
            let mut a = a.folded(4.4);
            a.turns(262.0, 0.35, 0.20, (6.8, 0.2), (0.45, 0.015));
            a.turns(131.0, 0.5, 0.14, (6.8, 0.2), (0.45, 0.015));
            a.draught(900.0, 0.4, 0.05, (0.9, 0.4));
            a.cased_round(0.80, 0.60);
            a.aside(-23.5)
        }
        // baskets on wires, going up into the light very fast; one hears the wires, not the baskets
        "wires" => {
            let mut a = r(4.4);
            for (q, f) in [(0.2, 660.0), (1.5, 740.0), (2.5, 620.0), (3.4, 700.0)] { a.tone(q, &[(0.0, f), (0.8, f * 2.2)], 0.2, (31.0, 0.010), &[(0.0, 0.0), (0.15, 0.10), (0.5, 0.07), (0.85, 0.0)]); a.air(q, &[(0.0, f * 6.0), (0.8, f * 9.0)], 0.3, &[(0.0, 0.0), (0.15, 0.12), (0.85, 0.0)]); }
            let mut a = a.folded(4.4);
            a.turns(377.0, 0.1, 0.030, (0.45, 0.8), (6.0, 0.004));
            a.turns(188.0, 0.4, 0.035, OFF, OFF);
            a.round(-26.0)
        }
        // under a wet cloth
        "simmer" => { let mut a = r(4.4); for _ in 0..34 { let f = v(300.0, 640.0); a.blob(v(0.0, 4.35), v(0.02, 0.05), f, f * v(1.4, 2.0), v(0.1, 0.5)); } let mut a = a.folded(4.4); a.draught(5600.0, 0.6, 0.05, (0.9, 0.6)); a.draught(240.0, 0.7, 0.06, (0.45, 0.4)); a.round(-26.0) }
        // a lamp that burns with a noise, and has not got long
        "lamp" => { let mut a = t(4.0); for (f, w) in [(118.0, 0.34), (236.0, 0.30), (472.0, 0.12), (4720.0, 0.035)] { a.turns(f, 0.4, w, (0.5, 0.15), OFF); } for _ in 0..3 { a.snap(v(0.0, 3.9), 0.12); } a.round(-28.0) }
        // gas, in glass
        "lampgas" => { let mut a = t(4.0); a.draught(5200.0, 0.8, 0.30, (0.5, 0.2)); a.draught(760.0, 0.4, 0.10, (1.25, 0.4)); a.restless(8.0, 0.35); a.round(-29.0) }
        // small teeth, in paper, wherever a needle has something to say
        "needles" => { let mut a = r(3.0); let mut q = 0.0; while q < 2.95 { a.struck(q, v(1700.0, 2100.0), 0.7, WOOD, 0.0001, v(0.3, 1.0)); a.air(q, &[(0.0, 5200.0), (0.03, 4300.0)], 0.6, &[(0.0, 0.0), (0.006, 0.25), (0.035, 0.0)]); q += v(0.045, 0.13); } a.folded(3.0).round(-27.5) }
        // the furnace has shut its mouth, and lives. In, and out, and it takes five seconds over each
        "breath" => {
            let mut a = r(9.9);
            a.air(0.0, &[(0.0, 180.0), (3.6, 520.0), (4.4, 430.0)], 0.6, &[(0.0, 0.0), (2.6, 0.55), (4.0, 0.35), (4.5, 0.0)]);
            a.air(0.0, &[(0.0, 900.0), (3.6, 2200.0), (4.4, 1800.0)], 0.5, &[(0.0, 0.0), (2.6, 0.10), (4.5, 0.0)]);
            a.air(4.9, &[(0.0, 420.0), (4.4, 130.0)], 0.7, &[(0.0, 0.0), (0.8, 0.85), (2.5, 0.45), (4.8, 0.0)]);
            for i in 0..5 { a.struck(4.55 + 0.05 * i as f32, 178.0 - 8.0 * i as f32, 0.6, CAST, 0.0014, 0.25); }
            let mut a = a.folded(9.9);
            a.draught(80.0, 0.9, 0.22, (0.101, 0.4));
            a.aside(-19.0)
        }
        // what is left of somebody's breath, in a machine that has a use for it
        "head.breath" => { let mut a = r(3.6); a.air(0.0, &[(0.0, 1100.0), (1.2, 2100.0)], 0.30, &[(0.0, 0.0), (0.8, 0.30), (1.15, 0.2), (1.3, 0.0)]); a.air(1.55, &[(0.0, 1500.0), (1.5, 700.0)], 0.32, &[(0.0, 0.0), (0.15, 0.32), (0.9, 0.16), (1.6, 0.0)]); a.air(0.0, &[(0.0, 4300.0), (1.2, 5200.0)], 0.5, &[(0.0, 0.0), (0.8, 0.06), (1.3, 0.0)]); a.struck(1.40, 430.0, 0.8, WOOD, 0.0008, 0.12); a.folded(3.6).round(-28.0) }
        // behind her: it beats, not quite like a heart. Whoever plays it plays it faster when she is afraid
        "gut" => { let mut a = r(4.8); for i in 0..4 { let q = 1.2 * i as f32; a.thump(q, 96.0, 62.0, 0.020, 0.040, 1.0); a.blob(q + 0.05, 0.12, 210.0, 140.0, 0.6); a.thump(q + 0.30, 82.0, 58.0, 0.020, 0.032, 0.6); a.blob(q + 0.62, 0.10, 170.0, 270.0, 0.28); } let mut a = a.folded(4.8); a.draught(190.0, 0.6, 0.07, (0.83, 0.5)); a.round(-24.0) }
        // a little blue flame between two wires that nobody looks after
        "arc" => { let mut a = t(2.0); a.arcs(0.0, 0.80, &[(0.0, 0.5), (2.0, 0.5)]); a.turns(100.0, 0.8, 0.14, OFF, OFF); a.turns(200.0, 0.8, 0.09, OFF, OFF); a.restless(9.0, 0.55); a.round(-23.5) }
        // one wire, drawn over something: it is a note, and the note has somebody in it
        "wire" => { let mut a = t(4.0); for (k, w) in [(1.0, 0.34), (2.0, 0.24), (3.0, 0.20), (4.0, 0.10), (5.0, 0.08), (7.0, 0.04)] { a.turns(196.0 * k * (1.0 + 0.0008 * k * k), 0.15, w, (0.75, 0.25), (5.5, 0.004)); } a.draught(5200.0, 0.5, 0.045, (1.25, 0.5)); a.round(-23.5) }
        // round and round in something thick
        "stir" => { let mut a = r(3.3); for i in 0..3 { let q = BEAT * i as f32; a.blob(q, 0.20, 118.0, 176.0, 0.9); a.blob(q + 0.52, 0.16, 140.0, 104.0, 0.6); a.struck(q + 0.30, 405.0, 0.8, &[(1.0, 0.085, 1.0), (1.62, 0.05, 0.6), (2.57, 0.03, 0.4)], 0.0014, 0.35); } let mut a = a.folded(3.3); a.draught(260.0, 0.6, 0.10, (0.9, 0.6)); a.round(-25.0) }
        // a cord over a wheel that somebody has oiled
        "cord" => { let mut a = r(2.2); for i in 0..9 { a.struck(0.06 + 2.2 * i as f32 / 9.0, 560.0, 0.9, WOOD, 0.0008, if i == 0 { 0.6 } else { 0.25 }); } let mut a = a.folded(2.2); a.draught(1100.0, 0.5, 0.10, (4.1, 0.6)); a.draught(5200.0, 0.6, 0.05, (4.1, 0.6)); a.turns(133.0, 0.5, 0.05, (4.1, 0.5), OFF); a.round(-26.0) }
        // somebody who has been switched off, and is not quite
        "hums" => { let mut a = t(4.0); for (f, w) in [(222.0, 0.34), (223.2, 0.16), (444.0, 0.12), (666.0, 0.10), (1110.0, 0.03)] { a.turns(f, 0.35, w, (0.75, 0.15), (5.0, 0.002)); } a.round(-24.0) }
        // up between the shelves, with one of them in its claw; one hears how far it is
        "lift" => { let mut a = r(3.3); for i in 0..18 { a.struck(3.3 * i as f32 / 18.0, 880.0, 0.7, LINK, 0.0004, if i % 6 == 0 { 0.5 } else { 0.22 }); } let mut a = a.folded(3.3); a.turns(164.0, 0.7, 0.24, (5.45, 0.2), (5.45, 0.008)); a.turns(492.0, 0.2, 0.07, (5.45, 0.3), (5.45, 0.008)); a.draught(5000.0, 0.5, 0.04, (0.9, 0.5)); a.cased_round(0.7, 0.6); a.aside(-21.0) }
        // so many threads to a turn, and it takes all of them
        "screw" => { let mut a = r(1.6); for i in 0..18 { a.struck(1.6 * i as f32 / 18.0, 1180.0 + 60.0 * (i % 3) as f32, 0.10, STEEL, 0.0002, 0.35); } let mut a = a.folded(1.6); a.turns(311.0, 0.6, 0.12, (11.25, 0.4), (11.25, 0.015)); a.draught(2300.0, 0.4, 0.07, (11.25, 0.6)); a.cased_round(0.5, 0.5); a.round(-22.5) }
        // a round brush on something soft that has a mind of its own
        "brush" => { let mut a = t(1.76); a.draught(2500.0, 0.55, 0.42, (2.8, 0.30)); a.draught(720.0, 0.6, 0.20, (2.8, 0.30)); a.blades(17.045, 0.75, 1.0); a.turns(238.6, 0.6, 0.10, (17.045, 0.25), (2.27, 0.004)); a.cased_round(0.45, 0.35); a.round(-22.0) }
        // thick, hot, and in no hurry; and it says where it has got to
        "pitch" => {
            let mut a = r(4.4);
            let mut q = 0.05;
            while q < 4.3 { let f = v(118.0, 190.0); a.blob(q, v(0.07, 0.13), f, f * v(1.5, 2.3), v(0.5, 1.1)); if v(0.0, 1.0) < 0.35 { a.thump(q + 0.06, 170.0, 92.0, 0.010, 0.030, 0.55); } q += v(0.09, 0.26); }
            for _ in 0..34 { a.tear(v(0.0, 4.35), v(3200.0, 5600.0), 2600.0, 0.8, 0.0003, v(0.002, 0.005), v(0.05, 0.30)); }
            let mut a = a.folded(4.4);
            a.draught(205.0, 0.8, 0.30, (0.9, 0.25));
            a.draught(5600.0, 0.6, 0.05, (0.7, 0.4));
            a.round(-19.5)
        }
        // one length of a neck out of the other, on a rack with fine teeth
        "neck" => { let mut a = r(1.76); for i in 0..44 { a.struck(1.76 * i as f32 / 44.0, 1360.0 + 45.0 * (i % 4) as f32, 0.30, TIN, 0.0002, if i % 11 == 0 { 0.55 } else { 0.24 }); } let mut a = a.folded(1.76); a.turns(284.1, 0.4, 0.16, (25.0, 0.30), (25.0, 0.010)); a.turns(852.3, 0.2, 0.05, (25.0, 0.4), OFF); a.draught(3600.0, 0.5, 0.05, (1.14, 0.4)); a.cased_round(0.30, 0.45); a.round(-23.5) }
        // eleven times a second, under somebody's soles, and everything they have with them has something to say to it
        "tremble" => {
            let mut a = r(2.2);
            for i in 0..24 { let q = 2.2 * i as f32 / 24.0; a.thump(q, 96.0, 56.0, 0.012, 0.026, if i % 2 == 0 { 1.0 } else { 0.70 }); a.struck(q + 0.012, 236.0 + 9.0 * (i % 5) as f32, 0.22, PLATE, 0.0012, 0.42); a.struck(q + 0.046, 610.0 + 35.0 * (i % 3) as f32, 0.5, WOOD, 0.0005, 0.34); }
            for i in 0..46 { a.struck(v(0.0, 2.18), v(1300.0, 3700.0), 0.30, if i % 2 == 0 { LINK } else { BRASS }, 0.0002, v(0.05, 0.30)); }
            let mut a = a.folded(2.2);
            a.turns(87.3, 0.7, 0.16, (10.909, 0.5), (10.909, 0.010));
            a.cased_round(1.40, 0.50);
            a.round(-17.5)
        }
        // three hundred of them on three rings, and none of them is hers
        "keys" => {
            let mut a = r(3.3);
            for i in 0..84 { a.struck(v(0.0, 3.28), v(2100.0, 5400.0), v(0.15, 0.55), if i % 2 == 0 { BRASS } else { STEEL }, 0.00010, v(0.06, 0.45)); }
            for i in 0..12 { a.struck(3.3 * i as f32 / 12.0, 1240.0, 0.25, TIN, 0.0002, 0.30); }
            let mut a = a.folded(3.3);
            a.turns(148.0, 0.4, 0.05, (3.636, 0.3), OFF);
            a.draught(5200.0, 0.7, 0.04, (3.636, 0.5));
            a.round(-25.0)
        }
        // to and fro, and what does not go through the holes goes round
        "riddle" => {
            let mut a = r(2.4);
            for i in 0..8 {
                let q = 0.3 * i as f32;
                a.air(q, &[(0.0, 1300.0), (0.13, 2700.0), (0.27, 1500.0)], 0.7, &[(0.0, 0.0), (0.10, 0.60), (0.28, 0.0)]);
                a.struck(q + 0.008, 282.0 + 22.0 * (i % 2) as f32, 1.0, WOOD, 0.0009, 0.8);
                for n in 0..6 { a.struck(q + v(0.02, 0.27), v(620.0, 2500.0), 0.25, [TIN, BRASS, LINK][n % 3], 0.0004, v(0.12, 0.55)); }
            }
            let mut a = a.folded(2.4);
            a.draught(3600.0, 0.8, 0.05, (3.333, 0.7));
            a.round(-20.0)
        }
        // a mill wheel, and somebody in it: forty-four planks go by under them, and one of those is a door
        "planks" => {
            let mut a = r(4.4);
            for i in 0..44 { let q = 0.1 * i as f32; a.struck(q, [208.0, 224.0, 196.0, 240.0, 214.0][i % 5], 1.0, WOOD, 0.0016, if i % 4 == 0 { 0.42 } else { 0.20 }); if i == 8 { a.struck(q, 132.0, 1.3, PLATE, 0.0014, 0.55); a.struck(q + 0.02, 980.0, 0.5, LINK, 0.0004, 0.25); } }
            for (q, l) in [(0.62, 0.5), (2.71, 0.7)] { a.creak(q, &[(0.0, 14.0), (l * 0.6, 31.0), (l, 12.0)], 232.0, 1.4, WOOD, 0.35, &[(0.0, 0.0), (l * 0.4, 0.55), (l, 0.0)]); }
            let mut a = a.folded(4.4);
            a.draught(118.0, 0.9, 0.34, (0.909, 0.35));
            a.turns(31.4, 0.5, 0.12, (0.227, 0.4), OFF);
            a.cased_round(1.60, 0.45);
            a.round(-19.5)
        }
        // a door that goes round: four brushes along a rim, glass in lead, and a pillar that carries all of it
        "revolve" => {
            let mut a = r(3.3);
            for i in 0..4 { let q = 0.825 * i as f32; a.air(q, &[(0.0, 2100.0), (0.35, 3400.0), (0.75, 2000.0)], 0.6, &[(0.0, 0.0), (0.2, 0.42), (0.5, 0.36), (0.78, 0.0)]); a.struck(q + 0.41, 560.0 + 40.0 * i as f32, 0.7, &[(1.0, 0.05, 1.0), (2.3, 0.03, 0.6), (4.1, 0.02, 0.3)], 0.0008, 0.35); }
            let mut a = a.folded(3.3);
            a.turns(58.3, 0.6, 0.26, (1.2121, 0.35), OFF);
            a.draught(150.0, 0.8, 0.30, (1.2121, 0.35));
            a.cased_round(1.80, 0.50);
            a.round(-20.5)
        }
        // three watches, and no two of them agree. It has them where others have a heart
        "watches" => { let mut a = r(3.0); for (n, f, w) in [(15, 2650.0, 0.55), (12, 1900.0, 0.45), (18, 3300.0, 0.30)] { for i in 0..n { let q = 0.01 + 3.0 * i as f32 / n as f32; a.struck(q, f * if i % 2 == 0 { 1.0 } else { 0.94 }, 0.22, BRASS, 0.00006, w); a.tic(q, 0.75, w * 0.35); } } a.folded(3.0).round(-26.5) }
        // a stage of planks goes round on two dozen small iron rollers: they chatter, every one a little differently, a pawl falls from tooth to tooth, a joint in the ring goes over
        // them, and one of them is not quite round
        "turntable" => {
            let mut a = r(4.4);
            for i in 0..8 { let q = 0.55 * i as f32; a.struck(q, if i % 4 == 1 { 148.0 } else { 171.0 }, 0.9, CAST, 0.0018, if i % 4 == 1 { 0.75 } else { 0.35 }); a.thump(q, 74.0, 45.0, 0.016, 0.060, 0.70); }
            for i in 0..48 { a.struck(4.4 * (i as f32 + v(-0.12, 0.12)).max(0.0) / 48.0, 690.0 + 37.0 * (i * 7 % 24) as f32, 0.30, CAST, 0.0004, if i % 24 == 5 { 0.34 } else { 0.12 }); }
            for i in 0..16 { a.struck(0.14 + 0.275 * i as f32, 2380.0, 0.16, STEEL, 0.0002, 0.17); }
            for q in [0.90f32, 3.10] { a.creak(q, &[(0.0, 24.0), (0.5, 41.0), (0.8, 20.0)], 310.0, 1.1, WOOD, 0.5, &[(0.0, 0.0), (0.2, 0.34), (0.7, 0.20), (0.85, 0.0)]); }
            let mut a = a.folded(4.4);
            a.draught(68.0, 0.8, 0.40, (1.8, 0.25));
            a.draught(840.0, 0.7, 0.05, (1.8, 0.4));
            a.cased_round(1.60, 0.60);
            a.aside(-20.5)
        }
        // rain on a small roof of tin over a step: each drop by itself, and a gutter that is full
        "rainpane" => {
            let mut a = r(4.0);
            for _ in 0..230 { a.struck(v(0.0, 3.98), v(1250.0, 2900.0), 0.10, TIN, 0.00016, v(0.05, 0.34)); }
            for _ in 0..16 { let f = v(520.0, 900.0); a.blob(v(0.0, 3.9), 0.030, f, f * 1.9, v(0.25, 0.6)); }
            let mut a = a.folded(4.0);
            a.draught(4200.0, 0.9, 0.20, (0.5, 0.2));
            a.draught(900.0, 0.8, 0.07, (0.5, 0.3));
            a.restless(6.0, 0.15);
            a.round(-21.0)
        }
        _ => return None,
    })
}
