//! What weapons are fed with, and what that is made of: cartridges, shells, cells and jars, brass, lead and
//! feathers.
//!
//! They are put together on the same bench as the weapons themselves (`bloom_arms::kit`) and painted the same way,
//! square by square, so that a handful of cartridges and the rifle they belong to are of one piece. They stand on
//! the ground with their middle over the origin, a good deal larger than life: a thing one is to pick out among
//! forty others has to be more than two squares wide.

use crate::life::item::*;
use bloom_arms::dice::Dice;
use bloom_arms::draw::View;
use bloom_arms::finish::FINISHES;
use bloom_arms::kit::{Bench, Cut, F, P3};
use bloom_arms::look::*;
use bloom_arms::look::{BONE, LEATHER};
use bloom_arms::paint::{Mat, Weave, VOID};
use bloom_arms::Model;

/// Cartridge brass: yellower than what the Cinderlock works call by that name.
const CASE: Mat = Mat::new([0x785526, 0x956B2B, 0xB18331, 0xCB9E40, 0xDEBB5E, 0xEBDA9A]).fall(0.55).grain(0.6).belly(0.7).edge(0.8).sheen(0.75);
/// The same after it has been fired once: brown at the mouth, and not so bright.
const FIRED: Mat = Mat::new([0x5F4528, 0x77582C, 0x906C33, 0xA6823E, 0xBA9956, 0xC8B27D]).fall(0.6).grain(1.1).belly(0.4).fleck((0x7A4A3A, 0.18)).sheen(0.5);
const LEAD: Mat = Mat::new([0x37383F, 0x494B54, 0x5C5F68, 0x71747E, 0x858992, 0x9B9FA6]).fall(0.7).grain(0.8).sheen(0.6);
const HULL_RED: Mat = Mat::new([0x5B181A, 0x7D1C1F, 0xA02224, 0xC0302C, 0xD54F40, 0xD77A64]).fall(0.6).grain(0.45).edge(0.7).sheen(0.45);
const OLIVE: Mat = Mat::new([0x27301F, 0x37442B, 0x48583A, 0x5B6D47, 0x6F8256, 0x87976C]).fall(0.6).grain(0.8).sheen(0.25);
const YELLOW: Mat = Mat::new([0x99722E, 0xB1882A, 0xC99F25, 0xDFB734, 0xEFD160, 0xFAEBA8]).fall(0.5).grain(0.6).sheen(0.35);
const TIN_RED: Mat = Mat::new([0x611C1B, 0x842020, 0xA62A27, 0xC33B31, 0xD75A46, 0xD98369]).fall(0.5).grain(0.8).fleck((0x7A4A30, 0.10)).sheen(0.4);
const LINEN: Mat = Mat::new([0x8A7A61, 0xA09071, 0xB6A687, 0xCABE9F, 0xDFD5BA, 0xF1EAD7]).fall(0.6).grain(0.9).weave(Weave::Check).sheen(0.05);
const FELT: Mat = Mat::new([0x94876D, 0xAA9D85, 0xC0B39B, 0xD5CBB4, 0xE7DECB, 0xF7F2E5]).fall(0.4).grain(0.9).sheen(0.05);
const FLINT: Mat = Mat::new([0x242321, 0x363432, 0x4A4743, 0x5E5A53, 0x746F60, 0x8A8473]).fall(0.9).grain(0.8).clump(2.2).edge(1.2).sheen(0.45);
const PLUME: Mat = Mat::new([0x9F998C, 0xB5AFA3, 0xCBC6BB, 0xE1DDD3, 0xEFECE5, 0xFAFAFA]).fall(0.3).grain(0.7).sheen(0.05);
/// A cell that has given all it had.
const SPENT: Mat = Mat::new([0x141618, 0x202326, 0x2E3236, 0x40454A, 0x53585E, 0x666D73]).fall(0.6).grain(0.9).weave(Weave::Rot).sheen(0.35);
const BLUE: Mat = Mat::new([0x162231, 0x203345, 0x2C475C, 0x3A5B74, 0x4A708A, 0x60869D]).fall(0.6).grain(0.8).sheen(0.45);

/// Eight corners round a point, `r` to the flats: across, and along.
fn ring(x: f32, z: f32, r: f32) -> [[f32; 2]; 8] {
    let k = r * 0.4142;
    [[-k, r], [k, r], [r, k], [r, -k], [k, -r], [-k, -r], [-r, -k], [-r, k]].map(|p| [p[0] + x, p[1] + z])
}
/// Something round that stands, from one height to another.
fn can(b: &mut Bench, r: f32, y0: f32, y1: f32, m: Mat) -> Cut<'_> {
    b.post(&ring(0.0, 0.0, r), y0, y1, m)
}
/// Put down somewhere, turned round and leaning: degrees round, and then over toward -z.
fn set(b: &mut Bench, at: P3, round: f32, over: f32, f: impl FnOnce(&mut Bench)) {
    b.moved(at, |b| b.turned([0.0; 3], [-over, round, 0.0], f));
}
/// The dark inside of something open at the top, and what is left of its rim.
fn mouth(c: Cut<'_>) -> Cut<'_> {
    c.draw(F::Top, |t, _| {
        let (w, h) = (t.w, t.h);
        t.rect(1, 1, w - 2, h - 2, VOID);
    })
}

/// A short one, for pistols and whatever is in a hurry.
fn short(b: &mut Bench) {
    can(b, 2.5, 0.0, 1.0, CASE.toned(0.82, 1.0));
    can(b, 2.1, 1.0, 1.6, CASE.toned(0.6, 1.0));
    can(b, 2.45, 1.6, 8.0, CASE);
    can(b, 2.0, 8.0, 10.2, COPPER);
    can(b, 1.3, 10.2, 11.6, COPPER);
}
/// A long one, drawn in at the neck, for whatever is meant to arrive.
fn tall(b: &mut Bench) {
    can(b, 2.7, 0.0, 1.0, CASE.toned(0.82, 1.0));
    can(b, 2.2, 1.0, 1.7, CASE.toned(0.6, 1.0));
    can(b, 2.65, 1.7, 11.0, CASE);
    can(b, 2.2, 11.0, 12.0, CASE);
    can(b, 1.75, 12.0, 14.4, CASE);
    can(b, 1.6, 14.4, 17.6, LEAD);
    can(b, 1.1, 17.6, 19.4, LEAD);
    can(b, 0.6, 19.4, 20.4, HULL_RED);
}
/// A shell: brass foot, red body, and the star it is folded shut with.
fn shell(b: &mut Bench, fired: bool) {
    let brass = if fired { FIRED } else { CASE };
    can(b, 3.5, 0.0, 0.9, brass.toned(0.85, 1.0)).draw(F::Under, |t, _| {
        let (w, h) = (t.w / 2, t.h / 2);
        t.rect(w - 1, h - 1, 2, 2, COPPER.at(if fired { 1 } else { 4 }));
    });
    can(b, 3.2, 0.9, 4.0, brass);
    let red = if fired { HULL_RED.toned(0.82, 0.8) } else { HULL_RED };
    let c = can(b, 3.1, 4.0, 11.4, red);
    if fired {
        // blown open, and black inside
        mouth(c);
        for (k, (x, z)) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].into_iter().enumerate() {
            let wide = |on: f32| if on != 0.0 { 0.7 } else { 2.4 };
            b.cube_r([x * 3.36, 12.0 + 0.3 * k as f32, z * 3.36], [wide(x), 2.0, wide(z)], [z * 24.0, 0.0, -x * 24.0], red.stained(0x1A1210, 0.35));
        }
    } else {
        c.draw(F::Top, |t, _| {
            let dark = HULL_RED.at(0);
            for i in 0..t.w {
                t.put(i, t.h / 2, dark);
                t.put(t.w / 2, i, dark);
                if i > 0 && i < t.w - 1 {
                    t.put(i, i, dark);
                }
            }
        });
    }
}
/// A case that has done its work.
fn empty(b: &mut Bench, h: f32) {
    can(b, 2.6, 0.0, 1.0, FIRED.toned(0.8, 1.0)).draw(F::Under, |t, _| {
        let (w, h) = (t.w / 2, t.h / 2);
        t.rect(w - 1, h - 1, 2, 2, COPPER.at(1));
    });
    can(b, 2.1, 1.0, 1.6, FIRED.toned(0.6, 1.0));
    mouth(can(b, 2.5, 1.6, h, FIRED)).band(h as i32 - 3, 1, FIRED.stained(0x3A2430, 0.5));
}
fn slug(b: &mut Bench) {
    can(b, 2.3, 0.0, 1.0, LEAD.toned(0.9, 1.0));
    can(b, 2.0, 1.0, 1.7, LEAD.toned(0.62, 1.0));
    can(b, 2.3, 1.7, 3.6, LEAD);
    can(b, 1.9, 3.6, 5.2, LEAD);
    can(b, 1.2, 5.2, 6.4, LEAD);
}
/// One round ball, as round as squares will have it.
fn ball(b: &mut Bench, at: P3, r: f32, m: Mat) {
    b.moved(at, |b| {
        can(b, r * 0.72, 0.0, r * 0.4, m.toned(0.8, 1.0));
        can(b, r, r * 0.4, r * 1.6, m);
        can(b, r * 0.72, r * 1.6, r * 2.0, m);
    });
}
/// Something wound round a middle that glows: a cell, full or not.
fn cell(b: &mut Bench, live: bool) {
    let shell = if live { BLUE } else { SPENT };
    can(b, 3.9, 0.0, 2.2, shell);
    can(b, 3.3, 2.2, 3.0, if live { COPPER } else { FIRED.toned(0.6, 0.7) });
    let win = if live { TANK } else { SPENT.toned(0.55, 0.6) };
    can(b, 3.4, 3.0, 9.0, win);
    // four straps down the window
    for (x, z) in [(3.3, 0.0), (-3.3, 0.0), (0.0, 3.3), (0.0, -3.3)] {
        b.cube([x, 6.0, z], [if x != 0.0 { 1.0 } else { 1.5 }, 6.0, if z != 0.0 { 1.0 } else { 1.5 }], shell);
    }
    can(b, 3.3, 9.0, 9.8, if live { COPPER } else { FIRED.toned(0.6, 0.7) });
    can(b, 3.9, 9.8, 12.0, shell);
    can(b, 1.9, 12.0, 13.2, if live { CASE } else { FIRED.toned(0.7, 0.8) });
    if !live {
        // the crack it went out by
        b.cube_r([3.95, 10.2, 0.8], [0.3, 3.4, 0.9], [22.0, 0.0, 0.0], PITCH.toned(0.5, 1.0));
        b.cube_r([3.95, 2.0, -1.2], [0.3, 2.6, 0.9], [-30.0, 0.0, 0.0], PITCH.toned(0.5, 1.0));
    }
}

fn cartridge(b: &mut Bench) {
    set(b, [-3.4, 0.0, 2.8], 0.0, 0.0, short);
    set(b, [-1.8, 0.0, -3.0], 0.0, 0.0, short);
    set(b, [4.6, 2.5, 4.6], -28.0, 90.0, short);
}
fn heavy(b: &mut Bench) {
    set(b, [-2.6, 0.0, 3.2], 0.0, 0.0, tall);
    set(b, [-2.2, 0.0, -2.8], 0.0, 0.0, tall);
    set(b, [4.8, 2.7, 8.4], -14.0, 90.0, tall);
}
fn shells(b: &mut Bench) {
    set(b, [-3.0, 0.0, 4.4], 0.0, 0.0, |b| shell(b, false));
    set(b, [-3.4, 0.0, -3.0], 0.0, 0.0, |b| shell(b, false));
    // and one on its side, with its foot toward whoever is looking
    set(b, [4.6, 3.2, -4.4], 118.0, 90.0, |b| shell(b, false));
}
fn hulls(b: &mut Bench) {
    set(b, [-3.0, 0.0, 5.2], 0.0, 0.0, |b| shell(b, true));
    set(b, [-0.6, 3.2, -1.6], -30.0, 90.0, |b| shell(b, true));
}
/// A copper flask with a measure for a stopper, and what goes in after the powder.
fn flask(b: &mut Bench) {
    b.moved([-1.4, 0.0, 1.6], |b| {
        b.turned([0.0; 3], [0.0, 8.0, 0.0], |b| {
            // pear-shaped, and flat enough for a pocket
            b.slab(&[[-3.4, 0.0], [3.4, 0.0], [5.0, 2.2], [5.0, 6.0], [2.6, 10.6], [1.6, 12.6], [-1.6, 12.6], [-2.6, 10.6], [-5.0, 6.0], [-5.0, 2.2]], -2.4, 2.4, COPPER);
            b.gem(2.4, 5.0, 0.0, 3.4, 0.5, CASE);
            can(b, 1.9, 12.4, 13.6, CASE);
            can(b, 1.2, 13.6, 16.6, CASE);
            b.cube([0.0, 15.0, -2.0], [0.9, 0.9, 3.2], STEEL);
            b.rod([0.0, 11.6, 3.0], [0.0, 13.8, 1.8], 0.8, false, STEEL);
        })
    });
    for at in [[4.4, 0.0, -4.6], [5.2, 0.0, 0.2], [2.0, 0.0, -7.4], [4.2, 2.6, -2.4]] {
        ball(b, at, 1.7, LEAD);
    }
}
/// What fell with the star, in a jar with a lid at both ends.
fn jar(b: &mut Bench) {
    let shell = CAMO;
    can(b, 4.4, 0.0, 1.6, shell);
    can(b, 3.6, 1.6, 2.6, ALIEN_GOLD);
    can(b, 4.1, 2.6, 4.2, TANK.toned(0.8, 1.0));
    can(b, 4.5, 4.2, 9.4, TANK).draw(F::Round, |t, d| {
        // a light in the middle of it, and things that move
        for _ in 0..4 {
            let (u, v) = (d.below(t.w.max(1) as usize) as i32, d.below(t.h.max(1) as usize) as i32);
            t.put(u, v, TANK.at(5));
        }
    });
    can(b, 4.1, 9.4, 11.0, TANK.toned(1.1, 0.9));
    can(b, 3.6, 11.0, 12.0, ALIEN_GOLD);
    can(b, 4.4, 12.0, 13.4, shell);
    can(b, 2.2, 13.4, 14.8, shell.toned(0.8, 1.0));
    // three fingers that hold the lids on
    for (x, z) in [(4.5, 1.6), (-4.5, 1.6), (0.0, -4.6)] {
        b.cube([x, 6.8, z], [1.1, 12.6, 1.1], ALIEN_RED);
    }
}
/// A red bottle with a tap, a strap and a warning.
fn bottle(b: &mut Bench) {
    can(b, 4.6, 0.0, 1.4, PITCH);
    can(b, 5.0, 1.4, 12.6, TIN_RED).band(1, 1, PITCH).band(9, 1, PITCH);
    can(b, 4.0, 12.6, 14.0, TIN_RED);
    can(b, 2.6, 14.0, 15.0, TIN_RED.toned(0.8, 1.0));
    can(b, 1.5, 15.0, 17.2, STEEL);
    b.cube([0.0, 17.6, 0.0], [1.4, 1.2, 5.6], CASE);
    b.rod([0.0, 16.0, -1.2], [0.0, 16.0, -4.6], 1.2, false, STEEL);
    // a flame, for those who cannot read
    b.plate_at([5.12, 10.4, 2.5], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], &["..3..", ".33..", ".353.", "35553", "35X53", ".353."], YELLOW).print(F::R, 2, 4, &["5"]);
    b.rod([2.6, 13.6, 3.4], [2.6, 17.8, 1.4], 0.8, false, PITCH);
    b.rod([2.6, 13.6, -3.4], [2.6, 17.8, -1.4], 0.8, false, PITCH);
    b.cube([2.6, 18.0, 0.0], [0.9, 0.9, 3.6], PITCH);
}
fn lump(b: &mut Bench) {
    can(b, 4.4, 0.0, 1.0, CASE.toned(0.8, 1.0)).draw(F::Under, |t, _| {
        let (w, h) = (t.w / 2, t.h / 2);
        t.rect(w - 1, h - 1, 2, 2, COPPER.at(4));
    });
    can(b, 4.0, 1.0, 4.6, CASE);
    can(b, 4.4, 4.6, 5.4, PITCH);
    can(b, 4.4, 5.4, 9.0, OLIVE).band(1, 1, YELLOW);
    can(b, 3.8, 9.0, 10.8, OLIVE);
    can(b, 2.8, 10.8, 12.0, OLIVE.toned(1.1, 1.0));
    can(b, 1.6, 12.0, 13.0, HULL_RED);
}
fn bombs(b: &mut Bench) {
    set(b, [-3.2, 0.0, 3.6], 0.0, 0.0, lump);
    set(b, [5.2, 4.3, 5.2], -34.0, 90.0, lump);
}
fn cases(b: &mut Bench) {
    set(b, [-2.8, 0.0, 3.8], 0.0, 0.0, |b| empty(b, 9.0));
    set(b, [-3.4, 0.0, -3.4], 0.0, 0.0, |b| empty(b, 7.0));
    set(b, [4.4, 2.5, 4.0], -64.0, 90.0, |b| empty(b, 9.0));
    set(b, [4.6, 2.5, -4.8], 58.0, 90.0, |b| empty(b, 7.0));
}
fn bullets(b: &mut Bench) {
    set(b, [-2.6, 0.0, 3.0], 0.0, 0.0, slug);
    set(b, [-3.0, 0.0, -2.4], 0.0, 0.0, slug);
    set(b, [2.4, 0.0, 0.0], 0.0, 0.0, slug);
    set(b, [4.0, 2.3, 7.0], -20.0, 90.0, slug);
    set(b, [5.6, 2.3, -3.4], -70.0, 90.0, slug);
}
/// In a linen bag that has come undone.
fn pellets(b: &mut Bench) {
    b.moved([-1.6, 0.0, 1.2], |b| {
        can(b, 4.8, 0.0, 1.2, LINEN.toned(0.85, 1.0));
        can(b, 5.6, 1.2, 5.4, LINEN);
        can(b, 5.0, 5.4, 7.0, LINEN).draw(F::Top, |t, _| {
            let (w, h) = (t.w, t.h);
            t.rect(1, 1, w - 2, h - 2, VOID);
        });
        b.rod([4.6, 6.4, 1.0], [6.6, 1.8, 2.8], 0.8, false, CORD);
        for at in [[-1.8, 6.0, 1.8], [1.6, 6.2, 1.8], [1.8, 6.0, -1.6], [-1.6, 6.0, -1.8], [0.2, 7.4, 0.0]] {
            ball(b, at, 1.5, LEAD);
        }
    });
    for at in [[4.6, 0.0, -5.4], [6.6, 0.0, -2.6], [2.0, 0.0, -7.2]] {
        ball(b, at, 1.4, LEAD);
    }
}
/// A tin of them, three rows of three.
fn caps(b: &mut Bench) {
    b.cube([0.0, 1.4, 0.0], [12.0, 2.8, 13.0], STEEL);
    b.cube([0.0, 2.9, 0.0], [11.0, 0.6, 12.0], PITCH);
    for x in [-3.6, 0.0, 3.6] {
        for z in [-4.0, 0.0, 4.0] {
            // (one is missing: somebody has begun)
            if (x, z) == (3.6, -4.0) {
                continue;
            }
            b.post(&ring(x, z, 1.7), 3.0, 4.6, COPPER).draw(F::Top, |t, _| {
                let (w, h) = (t.w / 2, t.h / 2);
                t.put(w, h, YELLOW.at(4));
            });
        }
    }
    b.post(&ring(8.4, -5.4, 1.7), 0.0, 1.6, COPPER).draw(F::Top, |t, _| {
        let (w, h) = (t.w / 2, t.h / 2);
        t.put(w, h, YELLOW.at(4));
    });
}
/// Felt and card by turns, as they go in.
fn wads(b: &mut Bench) {
    let disc = |b: &mut Bench, x: f32, z: f32, y: f32, felt: bool| {
        let r = 4.6;
        b.post(&ring(x, z, r), y, y + if felt { 2.0 } else { 1.0 }, if felt { FELT } else { LEATHER.toned(1.25, 0.9) }).draw(F::Top, |t, _| {
            // stamped out, with the mark of the stamp
            let (w, h) = (t.w, t.h);
            let dark = if felt { FELT.at(1) } else { LEATHER.at(1) };
            for i in 2..w - 2 {
                t.put(i, 2, dark);
                t.put(i, h - 3, dark);
            }
            for i in 2..h - 2 {
                t.put(2, i, dark);
                t.put(w - 3, i, dark);
            }
        });
    };
    let mut y = 0.0;
    for (i, (x, z)) in [(-1.4, 3.4), (-2.2, 2.4), (-0.7, 3.2), (-1.8, 3.8), (-1.2, 2.6)].into_iter().enumerate() {
        disc(b, x, z, y, i % 2 == 0);
        y += if i % 2 == 0 { 2.0 } else { 1.0 };
    }
    disc(b, 1.0, -6.6, 0.0, false);
    disc(b, 1.6, -6.0, 1.0, true);
}
/// Knapped to an edge, and held in a scrap of leather.
fn flints(b: &mut Bench) {
    let wedge = |b: &mut Bench, k: f32| {
        let k = |v: P3| v.map(|v| v * k);
        // thick behind, thin in front, and one face hollow
        b.hull([k([-4.0, 0.0, 4.6]), k([4.0, 0.0, 4.6]), k([3.4, 4.6, 4.0]), k([-3.4, 4.6, 4.0]), k([-3.6, 0.6, -5.4]), k([3.6, 0.6, -5.4]), k([3.4, 1.6, -5.2]), k([-3.4, 1.6, -5.2])], FLINT);
        b.hull([k([-2.4, 4.2, 3.4]), k([2.4, 4.2, 3.4]), k([1.8, 5.6, 2.8]), k([-1.8, 5.6, 2.8]), k([-2.2, 2.4, -2.0]), k([2.2, 2.4, -2.0]), k([1.8, 3.2, -1.6]), k([-1.8, 3.2, -1.6])], FLINT.toned(1.25, 1.0));
    };
    b.moved([-1.6, 0.0, 1.6], |b| {
        b.turned([0.0; 3], [0.0, -24.0, 0.0], |b| {
            wedge(b, 1.0);
            b.cube([0.0, 2.4, 3.6], [8.6, 5.6, 3.0], LEATHER);
        })
    });
    b.moved([5.4, 0.0, -4.6], |b| b.turned([0.0; 3], [0.0, 52.0, 0.0], |b| wedge(b, 0.62)));
}
/// The part of a cell that is worth anything.
fn core(b: &mut Bench) {
    can(b, 3.4, 0.0, 1.8, PITCH);
    can(b, 1.7, 1.8, 13.2, WHITE_ARC);
    for i in 0..4 {
        let y = 2.6 + i as f32 * 2.7;
        can(b, 3.1, y, y + 1.5, COIL);
    }
    can(b, 3.4, 13.2, 15.0, PITCH);
    can(b, 1.3, 15.0, 16.6, CASE);
    b.rod([3.3, 1.4, 0.0], [3.3, 13.6, 0.0], 0.9, false, STEEL);
    b.rod([-3.3, 1.4, 0.0], [-3.3, 13.6, 0.0], 0.9, false, STEEL);
}
/// Splinters: long, thin, and light comes out of them.
fn splinters(b: &mut Bench) {
    let shard = |b: &mut Bench, h: f32, w: f32| {
        let q = w * 0.5;
        b.hull([[-q * 0.8, 0.0, q * 0.7], [q * 0.8, 0.0, q * 0.7], [q, h * 0.62, q], [-q, h * 0.62, q], [-q * 0.8, 0.0, -q * 0.7], [q * 0.8, 0.0, -q * 0.7], [q, h * 0.62, -q], [-q, h * 0.62, -q]], STARGLASS.glow(0.3));
        b.hull([[-q, h * 0.62, q], [q, h * 0.62, q], [q * 0.3, h, q * 0.2], [-q * 0.1, h, q * 0.2], [-q, h * 0.62, -q], [q, h * 0.62, -q], [q * 0.3, h, -q * 0.2], [-q * 0.1, h, -q * 0.2]], STARGLASS.toned(1.2, 1.0).glow(0.45));
    };
    b.turned([0.0, 0.0, 1.0], [8.0, 20.0, -4.0], |b| shard(b, 18.0, 5.0));
    b.moved([1.8, 0.0, -3.4], |b| b.turned([0.0; 3], [-24.0, 40.0, 10.0], |b| shard(b, 12.0, 3.8)));
    b.moved([0.4, 0.0, 4.8], |b| b.turned([0.0; 3], [30.0, -10.0, 8.0], |b| shard(b, 9.0, 3.2)));
    b.moved([6.6, 1.4, 2.4], |b| b.turned([0.0; 3], [-86.0, 30.0, 0.0], |b| shard(b, 7.0, 2.6)));
}
/// Wound up, and one end already lit.
fn fuse(b: &mut Bench) {
    const N: usize = 10;
    let cord = CORD.toned(0.95, 1.0);
    let at = |i: usize, r: f32, y: f32| { let a = i as f32 / N as f32 * std::f32::consts::TAU; [a.sin() * r, y, a.cos() * r] };
    for (r, y) in [(5.4, 1.0), (5.0, 2.9), (5.3, 4.8)] {
        for i in 0..N {
            b.rod(at(i, r, y), at(i + 1, r, y), 2.0, false, if i % 2 == 0 { cord } else { cord.toned(0.88, 1.0) });
        }
    }
    b.rod(at(8, 5.3, 5.2), [-2.4, 9.6, -3.2], 1.8, false, cord);
    b.rod([-2.4, 9.6, -3.2], [-0.6, 13.0, -5.4], 1.6, false, cord.toned(0.6, 0.8));
    b.cube([-0.2, 13.8, -5.9], [2.0, 2.0, 2.0], HOT.glow(0.8));
    b.cube([0.0, 15.6, -6.1], [1.0, 1.4, 1.0], LAMP);
}
/// Two with barbs, and one narrow enough for mail.
fn heads(b: &mut Bench) {
    let head = |b: &mut Bench, wide: f32, long: f32| {
        let w = wide * 0.5;
        b.slab(&[[0.0, long], [w, long * 0.30], [w * 1.1, 0.0], [w * 0.4, long * 0.16], [-w * 0.4, long * 0.16], [-w * 1.1, 0.0], [-w, long * 0.30]], -0.9, 0.9, EDGE.toned(1.4, 1.0));
        b.slab(&[[0.0, long * 0.82], [w * 0.34, long * 0.30], [0.0, long * 0.06], [-w * 0.34, long * 0.30]], -1.5, 1.5, SILVER);
        b.slab(&[[-0.9, -4.0], [0.9, -4.0], [1.0, long * 0.2], [-1.0, long * 0.2]], -0.9, 0.9, IRON);
    };
    b.moved([0.0, 4.0, 5.4], |b| b.turned([0.0; 3], [10.0, 0.0, 0.0], |b| head(b, 9.0, 12.0)));
    b.moved([1.6, 4.0, -4.6], |b| b.turned([0.0; 3], [-14.0, 0.0, 0.0], |b| head(b, 9.0, 12.0)));
}
/// Three vanes off one feather, with the cock feather dyed.
fn vanes(b: &mut Bench) {
    const VANE: [&str; 13] = ["....55..", "...5454.", "..54554.", ".554545.", ".545554.", "5545455.", "5455545.", "5554554.", ".55455..", ".5545...", "..54....", "..4.....", "..4....."];
    for (z, x, lean, m) in [(8.6, 0.0, 14.0, PLUME), (5.0, 1.2, -4.0, HULL_RED.toned(1.05, 1.0)), (0.6, 2.4, -22.0, PLUME)] {
        b.turned([x, 0.0, z - 3.0], [lean, 0.0, 0.0], |b| {
            b.plate(x, 14.0, z, &VANE, m);
            b.cube([x, 6.4, z - 2.6], [0.7, 14.6, 0.8], BONE);
        });
    }
    b.cube([1.2, 1.4, 1.8], [4.0, 1.8, 4.6], CORD);
}
/// A little tin with a long nose.
fn oiler(b: &mut Bench) {
    can(b, 5.2, 0.0, 1.0, CASE.toned(0.7, 1.0));
    can(b, 5.0, 1.0, 7.6, YELLOW).band(2, 3, PITCH);
    can(b, 5.2, 7.6, 8.4, CASE.toned(0.8, 1.0));
    can(b, 3.6, 8.4, 9.8, CASE);
    can(b, 2.0, 9.8, 11.2, CASE);
    b.rod([0.0, 11.0, 0.0], [0.0, 15.6, -4.2], 1.6, false, CASE);
    b.rod([0.0, 15.4, -4.0], [0.0, 17.2, -9.4], 1.1, false, CASE);
    // what always hangs from the end of it
    b.cube([0.0, 14.6, -9.6], [1.2, 2.0, 1.2], AMBER_EYE);
    b.plate_at([5.1, 5.8, 2.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0], &[".5..", ".55.", "5555", ".55."], YELLOW);
}
/// One arrow: long shaft, iron at one end and three vanes at the other.
fn arrow(b: &mut Bench) {
    can(b, 0.9, 1.0, 31.0, ASH);
    can(b, 1.2, 0.0, 1.6, HULL_RED);
    can(b, 1.2, 8.6, 9.6, CORD);
    can(b, 1.2, 29.6, 31.2, CORD);
    b.slab(&[[0.0, 38.0], [2.6, 32.6], [2.4, 31.0], [-2.4, 31.0], [-2.6, 32.6]], -0.7, 0.7, EDGE.toned(1.2, 1.0));
    const VANE: [&str; 7] = ["5..", "55.", "545", "555", "545", "555", ".55"];
    for (k, m) in [(0.0, HULL_RED.toned(1.05, 1.0)), (120.0, PLUME), (240.0, PLUME)] {
        b.turned([0.0; 3], [0.0, k, 0.0], |b| { b.plate(0.0, 8.6, -0.8, &VANE, m); });
    }
}

type Make = fn(&mut Bench);
/// How each of them is made, and how it lies in its picture: degrees round, above, and over on its side.
fn how(id: u16) -> Option<(Make, [f32; 3])> {
    const HERE: [f32; 3] = [34.0, 26.0, 0.0];
    Some(match id {
        ROUND => (cartridge, HERE),
        HEAVY_ROUND => (heavy, HERE),
        SHELL => (shells, HERE),
        ARROW => (arrow, [8.0, 0.0, -45.0]),
        CELL => (|b| cell(b, true), HERE),
        SPENT_CELL => (|b| cell(b, false), HERE),
        POWDER_SHOT => (flask, HERE),
        STAR_JAR => (jar, HERE),
        FUEL => (bottle, [30.0, 18.0, 0.0]),
        BOMB => (bombs, HERE),
        BRASS_CASE => (cases, [34.0, 34.0, 0.0]),
        HULL => (hulls, [34.0, 34.0, 0.0]),
        LEAD_BULLET => (bullets, HERE),
        LEAD_SHOT => (pellets, [34.0, 32.0, 0.0]),
        PRIMER => (caps, [36.0, 44.0, 0.0]),
        WADDING => (wads, HERE),
        GUN_FLINT => (flints, [36.0, 30.0, 0.0]),
        CELL_CORE => (core, [34.0, 20.0, 0.0]),
        STAR_GLASS => (splinters, [30.0, 14.0, 0.0]),
        FUSE => (fuse, [34.0, 34.0, 0.0]),
        ARROWHEAD => (heads, [14.0, 8.0, 0.0]),
        FLETCHING => (vanes, [12.0, 8.0, 0.0]),
        GUN_OIL => (oiler, [30.0, 20.0, 0.0]),
        _ => return None,
    })
}

/// One of them, off the bench: squares of its own size, feet at the origin.
pub fn made(id: u16) -> Option<Model> {
    let (make, _) = how(id)?;
    let mut b = Bench::new((FINISHES[0].look)(&mut Dice::new(3)), Dice::new(id as u64 * 7919 + 5));
    make(&mut b);
    Some(Model::of(b))
}
/// A single one, as large as it is, on its way into a weapon: in squares of the weapon's own size, with the middle of
/// it where the middle of the fist is, and upright. `flask` for the powder that goes in first.
pub fn held(id: u16, flask: bool) -> Option<Model> {
    let mut b = Bench::new((FINISHES[0].look)(&mut Dice::new(3)), Dice::new(id as u64 * 104_729 + 7));
    let b_ = &mut b;
    match id {
        ROUND | HEAVY_ROUND => {
            can(b_, 0.85, -2.4, 1.2, CASE);
            can(b_, 0.6, 1.2, 2.6, if id == ROUND { COPPER } else { LEAD });
        }
        SHELL => {
            can(b_, 1.15, -2.4, -1.2, CASE);
            can(b_, 1.05, -1.2, 2.2, HULL_RED);
        }
        POWDER_SHOT if flask => {
            b_.slab(&[[-1.4, -4.0], [1.4, -4.0], [2.2, -2.4], [1.8, 0.4], [0.8, 2.4], [-0.8, 2.4], [-1.8, 0.4], [-2.2, -2.4]], -1.0, 1.0, COPPER);
            can(b_, 0.8, 2.4, 4.4, CASE);
        }
        POWDER_SHOT => {
            can(b_, 0.9, -1.4, 1.0, FELT);
            can(b_, 0.7, 1.0, 1.8, LEAD);
        }
        BOMB => {
            can(b_, 1.6, -2.8, -1.0, CASE);
            can(b_, 1.7, -1.0, 1.4, OLIVE).band(0, 1, YELLOW);
            can(b_, 1.0, 1.4, 2.6, HULL_RED);
        }
        STAR_JAR => {
            can(b_, 1.7, -2.8, -1.8, CAMO);
            can(b_, 1.6, -1.8, 1.8, TANK);
            can(b_, 1.7, 1.8, 2.8, CAMO);
        }
        CELL => {
            can(b_, 1.5, -2.8, -1.4, BLUE);
            can(b_, 1.3, -1.4, 1.4, TANK);
            can(b_, 1.5, 1.4, 2.8, BLUE);
        }
        FUEL => {
            can(b_, 2.2, -5.0, 3.0, TIN_RED).band(1, 1, PITCH);
            can(b_, 1.0, 3.0, 4.6, STEEL);
        }
        ARROW => {
            can(b_, 0.42, -17.0, 17.0, ASH);
            b_.slab(&[[0.0, 20.0], [1.1, 17.4], [0.9, 16.6], [-0.9, 16.6], [-1.1, 17.4]], -0.35, 0.35, EDGE.toned(1.2, 1.0));
            for (k, m) in [(0.0, HULL_RED.toned(1.05, 1.0)), (120.0, PLUME), (240.0, PLUME)] {
                b_.turned([0.0; 3], [0.0, k, 0.0], |b| { b.plate(0.0, -10.4, -0.4, &["5.", "55", "45", "55", ".5"], m); });
            }
        }
        _ => return None,
    }
    Some(Model::of(b))
}
/// How it is best looked at.
pub fn view(id: u16) -> Option<View> {
    let (_, [yaw, pitch, roll]) = how(id)?;
    Some(View { yaw, pitch, roll, near: 2.6, fill: 0.94, dim: 1.04 })
}
/// How large one of its squares is, in texels of the world.
pub const FINE: f32 = 0.42;
