//! The score of the right wall: the seven workshops, the floor where what they have made is tried, and the counter where it is fetched.
//!
//! All of them have the same tune: the house's own, turned over (`MADE`). It climbs, as everything does on that wall, and it comes home. Each has it in the hands of what is made there, with something added that belongs to
//! that trade alone. So one hears from the gallery which door one is standing at, and that it is all one thing.

use super::halls::{by_turns, hum, next_door, oompah, own_made, Own};
use super::hands::Hand::*;
use super::page::On::{self, Bow as Bow_, Drums, Horn, Iron as Iron_, Pipes, Points};
use super::page::{home, Beat, Lay, Page, Sing, Spin, BEAT, LAY, PAGE, SING};
use super::tunes::{self, ground, Scale, Step, EIGHTH, HUNG, LAMP, MAJOR, MINOR, NURSE, STAFF, THIRD, TRIO, WAIT};

fn scale(p: &Page) -> Scale {
    if p.black { MINOR } else { MAJOR }
}
fn made(p: &Page) -> &'static str {
    p.or(ground::MADE, ground::MADE_K)
}

/// The right wall, from across the hall: seven slanting bands that rise. One voice after another takes the first bar of the tune, each a step higher than the last.
pub(super) fn climbs(p: &mut Page, g: f32) {
    p.stands_on(ground::RISE);
    let v = tunes::part(&own_made(p).steps(), 0.0, 2.0);
    let s = scale(p);
    let all = p.or([(Brass, -12.0), (Reed, 0.0), (Bow, 0.0), (Pipe, 12.0), (Celesta, 12.0), (Pipe, 24.0), (Celesta, 24.0)], [(Conch, -12.0), (Bow, 0.0), (Stopped, 0.0), (Flute, 12.0), (Wire, 12.0), (Flute, 24.0), (Glass, 24.0)]);
    for (i, (hand, up)) in all.into_iter().enumerate() {
        let w = tunes::moved(&v, 1.0, i as i8);
        p.sings(home(hand), hand, &w, &s, Sing { from: i as f32 * 2.0, up, loud: g * (0.8 + 0.05 * i as f32), how: 0.35, side: -0.6 + 0.2 * i as f32, held: 1.0, fits: true, ..SING });
        // (and whoever has had it holds the end of it)
        if let Some(q) = w.last() { let c = p.chord(i as f32 * 2.0 + 2.0); let h = c.near(q.high(&s)) + up; let n = p.one(home(hand), hand, i as f32 * 2.0 + 2.0, 13.0 - i as f32 * 1.6, h, g * 0.42); n.side = -0.6 + 0.2 * i as f32; }
    }
}

/// **The Kennels.** Four feet, that have only just met. Three of them are on the beat, and the fourth has a habit of its own; from bar to bar it comes nearer to the others, and in the last two it walks. The tune is very low, on
/// tongues of brass, and at its neck there is a number that rattles. *One is glad when it can walk, and is ashamed of it.*
pub(super) const KENNELS: Own = Own { lead: [Reed, Conch], up: 12.0, other: [Pizz, Neck], long: [Reed, Stopped], low: [Pizz, Neck], figure: its_number, cells: &["1 1 1 1", "1 -1 1 1", "2 1 1"], scenes: &[learns_to_walk, trots, looks_for_it, lies_down] };
fn feet(p: &mut Page, at: f32, late: f32, g: f32, high: f32) {
    let c = p.chord(at);
    let hand = p.or(Pizz, Neck);
    for (i, (t, h)) in [(0.0, c.bass as f32), (0.5, c.near(7.0)), (1.0, c.near(3.0)), (1.5f32, c.near(10.0))].into_iter().enumerate() {
        let t = if i == 3 { (t + late * 0.5).min(1.95) } else { t };
        let n = p.one(Bow_, hand, at + t, 0.3, if h > 8.0 { h - 12.0 } else { h } + high, 0.38 * g); n.side = [-0.5, 0.4, -0.3, 0.6][i];
        let n = p.one(Points, Clap, at + t, 0.05, 14.0 + 2.0 * (i % 2) as f32, 0.12 * g); n.side = [-0.5, 0.4, -0.3, 0.6][i];
    }
}
fn its_number(p: &mut Page, from: f32, till: f32, g: f32) {
    // in, out
    let mut at = (from * 0.5).ceil() * 2.0;
    while at < till - 1.0 { for (t, w) in [(0.9, 0.16), (1.0, 0.10), (1.4, 0.13), (1.47, 0.08)] { let n = p.one(Points, Link, at + t, 0.04, 41.0, w * g); (n.how, n.side) = (0.3, 0.5); } let hand = p.or(Pizz, Neck); for (t, h) in [(0.0, 0.0), (0.5, 7.0)] { let c = p.chord(at + t); let h = if t == 0.0 { c.bass as f32 } else { c.near(h) }; p.one(Bow_, hand, at + t, 0.3, if h > 8.0 { h - 12.0 } else { h }, 0.28 * g); } at += 2.0; }
}
fn learns_to_walk(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.4, 0.25);
    for b in 0..8 { feet(p, b as f32 * 2.0, [0.42, 0.36, 0.30, 0.22, 0.15, 0.08, 0.0, 0.0][b], 1.0, 0.0); }
    let (low, s) = (o.lead(p), scale(p));
    p.sings(home(low), low, &own_made(p).steps(), &s, Sing { up: 0.0, loud: 0.34, how: 0.45, side: -0.2, held: 0.7, ..SING });
}
/// It has got the hang of it, and there is no holding it.
fn trots(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.4, 0.2);
    let how = p.pick(&["b.5.8.5.", "b.8.5.8.", "b.5.b.8."]);
    p.walks(Bow_, o.other(p), how, Beat { unit: 0.125, loud: 0.34, long: 0.8, side: -0.2, ..BEAT });
    p.beats(Points, Clap, "x.o.x.o.", Beat { unit: 0.125, high: 15.0, loud: 0.13, side: 0.3, about: 0.2, ..BEAT });
    let (lead, s) = (p.or(Paper, Flute), scale(p));
    p.sings(Pipes, lead, &tunes::moved(&own_made(p).steps(), 0.5, 0), &s, Sing { up: 12.0, loud: 0.24, how: 0.3, held: 0.8, ..SING });
    let low = o.lead(p);
    p.sings(home(low), low, &tunes::moved(&own_made(p).steps(), 0.5, 0), &s, Sing { from: 8.0, up: 0.0, loud: 0.32, how: 0.5, held: 0.8, ..SING });
    its_number(p, 0.0, PAGE, 0.6);
}
/// Nose to the ground: two steps, and stands; three, and stands. It has found something.
fn looks_for_it(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.45, 0.4);
    let hand = o.other(p);
    let mut at = 0.0;
    for many in [2, 3, 2, 5, 1] { for k in 0..many { let c = p.chord(at); let h = c.near([2.0, 5.0, 3.0, 7.0, 9.0][k % 5]); p.one(home(hand), hand, at, 0.25, h, 0.32); at += 0.25; } for t in [0.15, 0.30] { let n = p.one(Points, Link, at + t, 0.04, 40.0, 0.12); (n.how, n.side) = (0.2, 0.4); } at = (at + 1.6).ceil(); if at > 15.0 { break; } }
    let lead = o.lead(p);
    let n = p.one(home(lead), lead, 12.0, 3.4, 7.0, 0.26); (n.to, n.how) = (12.0, 0.5);
}
/// It lies down, turns round once, and once more. What lies there has somebody's hands under its chin.
fn lies_down(p: &mut Page, o: &Own) {
    p.stands_on(ground::HUNG);
    hum(p, 0.45, 0.3);
    for b in 0..4 { feet(p, b as f32 * 2.0, 0.0, 0.8 - 0.18 * b as f32, -(b as f32)); }
    let lead = o.lead(p);
    p.sings(home(lead), lead, &tunes::part(&LAMP.steps(), 0.0, 7.5), &MINOR, Sing { from: 8.0, up: 0.0, loud: 0.28, how: 0.2, fits: true, ..SING });
    for i in 0..3 { let n = p.one(Points, Link, 9.0 + i as f32 * 2.4, 0.05, 38.0 - 2.0 * i as f32, 0.12 - 0.03 * i as f32); n.how = 0.2; }
}

/// **The Plate Room.** It rains on iron: drops, as chance has them, but all of them on the notes of the chord. Two rows of small hammers play against one another like two players at one piano. The tune is a chorale, far behind
/// it. *It is the loudest of the seven, and one could sleep to it.*
pub(super) const PLATES: Own = Own { lead: [Celesta, Glass], up: 24.0, other: [Brass, Conch], long: [Pipe, Stopped], low: [Brass, Conch], figure: rains, cells: &["3 3 2", "3 1 2 2", "2 1 2 1 2"], scenes: &[two_players, cools, held_to_the_lamp, eleven] };
fn rains(p: &mut Page, from: f32, till: f32, g: f32) {
    let drop = p.or(Celesta, Glass);
    for i in 0..((till - from) * 3.4) as usize {
        let at = p.r.range(from, till - 0.1);
        let n = p.r.below(5);
        let h = p.chord(at).laid(5, 36.0 + 6.0 * ((i % 3) as f32 - 1.0), 0).get(n).copied().unwrap_or(36.0);
        let (side, loud) = (p.r.range(-0.9, 0.9), p.r.range(0.05, 0.20) * g);
        let q = p.one(Iron_, drop, at, 0.3, h, loud); (q.side, q.how) = (side, 0.2);
    }
}
fn two_players(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.35, 0.3);
    rains(p, 0.0, PAGE, 0.8);
    let (a, b) = p.or((Anvil, Bone), (Tin, Clap));
    let (x, y) = p.pick(&[("x..x..x.x..x.x..", "..x..x..xx.x..x."), ("x.x..x.xx..x..x.", ".x.xx.x..xx.xx.x"), ("x...x..x.x..x...", "..x..xx.x..x..xx")]);
    p.beats(Iron_, a, x, Beat { unit: 0.125, high: p.or(29.0, 22.0), loud: 0.19, side: -0.6, about: 0.1, how: 0.2, ..BEAT });
    p.beats(Points, b, y, Beat { unit: 0.125, high: p.or(36.0, 34.0), loud: 0.19, side: 0.6, about: 0.1, how: 0.2, ..BEAT });
    let (low, s) = (o.low(p), scale(p));
    p.sings(home(low), low, &own_made(p).steps(), &s, Sing { up: 0.0, loud: 0.32, how: 0.2, under: 1, held: 1.0, ..SING });
    let at = [3.5, 7.5, 11.5][p.r.below(3)];
    p.one(Points, Vent, at, 1.6, 0.0, 0.22).side = 0.4;
}
/// It hangs on a wire and cools: each plate ticks as it does, and every tick is a little lower.
fn cools(p: &mut Page, o: &Own) {
    p.exactly(&[Iron_]);
    p.stands_on(ground::GLASS);
    hum(p, 0.45, 0.4);
    p.one(Points, Vent, 0.0, 3.0, 0.0, 0.30).side = -0.3;
    for v in 0..3 { let mut at = 1.0 + v as f32 * 0.7 + p.r.range(0.0, 0.5); let mut gap = 0.3 + 0.13 * v as f32 + p.r.range(-0.05, 0.08); let mut h = 43.0 - 4.0 * v as f32 + p.r.range(-3.0, 3.0); while at < 15.5 { let c = p.chord(at); let n = p.one(Iron_, p.or(Anvil, Tin), at, 0.2, c.near(h) - 12.0, 0.15); (n.side, n.how) = (-0.7 + 0.7 * v as f32, 0.2); at += gap; gap *= 1.11; h -= 0.7; } }
    let long = o.long(p);
    p.lays(home(long), long, Lay { many: 4, mid: 21.0, loud: 0.18, how: 0.2, ..LAY });
}
/// Somebody holds one up against the light, and counts the holes. There are more of them than one would think.
fn held_to_the_lamp(p: &mut Page, _: &Own) {
    p.stands_on(p.or("CM9 | CM9 | Am9 | Am9 | FM7 | FM7 | G4 | G4", ground::NIGHT));
    hum(p, 0.4, 0.2);
    let hand = p.or(Rim, Rim);
    p.lays(Bow_, hand, Lay { many: 4, mid: 26.0, wide: 1, loud: 0.20, how: 0.4, ..LAY });
    let lead = p.or(Celesta, Glass);
    let mut at = 2.0;
    for i in 0..9 { let c = p.chord(at); let h = c.near(31.0 + (i as f32 * 5.0) % 12.0); let n = p.one(On::Box, lead, at, 0.8, h, 0.30); n.side = p_side(i); at += [1.0, 1.5, 0.5, 2.0, 1.0, 1.0, 0.5, 2.5, 1.0][i]; }
}
fn p_side(i: usize) -> f32 {
    [-0.7, 0.3, 0.8, -0.2, 0.5, -0.6, 0.1, 0.7, -0.4][i % 9]
}
/// Eleven small hammers in a row. One runs up and down them, and there is always one too many for the bar.
fn eleven(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.35, 0.3);
    let hand = p.or(Bone, Glass);
    for i in 0..64 { let at = i as f32 * 0.25; let k = i % 11; let c = p.chord(at); let h = c.near(24.0 + if k < 6 { k as f32 } else { 11.0 - k as f32 } * 2.6); let n = p.one(home(hand), hand, at, 0.2, h, if k == 0 { 0.36 } else { 0.22 }); n.side = -0.8 + 0.16 * k as f32; }
    let (low, s) = (o.low(p), scale(p));
    p.sings(home(low), low, &tunes::moved(&tunes::part(&own_made(p).steps(), 0.0, 8.0), 2.0, 0), &s, Sing { up: 0.0, loud: 0.34, how: 0.3, held: 1.0, ..SING });
    rains(p, 8.0, PAGE, 0.5);
}

/// **The Parlour.** There is a carpet, and a piano that nobody has tuned, and on it somebody plays, with a great deal of feeling, what those sing who hang there. A clock. Rain on a small roof. A bell at a door that has no house
/// behind it. *One would sit down, if one were asked to.*
pub(super) const PARLOUR: Own = Own { lead: [Upright, Wire], up: 24.0, other: [Celesta, Neck], long: [Reed, Rim], low: [Bow, Rim], figure: at_home, cells: &["2 1 2 1", "3 2 1", "1 1 1 3"], scenes: &[with_feeling, from_the_counter, good_evening, the_moon] };
fn at_home(p: &mut Page, from: f32, till: f32, g: f32) {
    p.beats(Points, Tick, "xo", Beat { from, till, unit: 0.5, loud: 0.20 * g, side: 0.6, about: 0.0, loose: 0.02, ..BEAT });
    for _ in 0..((till - from) * 1.4) as i32 { let (at, loud, h) = (p.r.range(from, till - 0.1), p.r.range(0.02, 0.07) * g, p.r.range(34.0, 46.0)); let n = p.one(Points, Tic, at, 0.03, h, loud); n.side = -0.7; }
}
fn door_bell(p: &mut Page, at: f32) {
    for (t, h) in [(0.0, 28.0), (0.5, 24.0)] { let n = p.one(On::Box, Chime, at + t, 1.4, h, 0.24); n.side = 0.8; }
}
fn with_feeling(p: &mut Page, o: &Own) {
    let minor = p.black || p.chance(0.4);
    p.stands_on(if minor { ground::HUNG } else { "C F/C | G7/B C | C C7 | F G7 | Am Em/G | F C/E | Dm7 G7 | C" });
    hum(p, 0.35, 0.2);
    let s = if minor { MINOR } else { MAJOR };
    let keys = o.lead(p);
    p.sings(On::Box, keys, &HUNG.steps(), &s, Sing { up: 24.0, loud: 0.42, how: 0.4, fits: true, held: 1.3, ..SING });
    p.sings(On::Box, keys, &LAMP.steps(), &s, Sing { from: 8.0, up: 24.0, loud: 0.44, how: 0.4, under: 1, fits: true, held: 1.3, ..SING });
    p.rolls(On::Box, keys, "021 021", THIRD, Lay { many: 3, mid: 9.0, wide: 1, loud: 0.19, held: 1.8, about: 0.2, ..LAY });
    p.lays(home(o.long(p)), o.long(p), Lay { many: 2, mid: 7.0, loud: 0.12, how: 0.2, ..LAY });
    at_home(p, 0.0, PAGE, 1.0);
}
/// The waltz from upstairs, with both hands; and the part of it that one never gets to hear at the counter.
fn from_the_counter(p: &mut Page, o: &Own) {
    let first = p.chance(0.5);
    p.stands_on(if first { ground::WAIT } else { ground::TRIO });
    hum(p, 0.3, 0.1);
    let keys = o.lead(p);
    p.sings(On::Box, keys, &if first { &WAIT } else { &TRIO }.steps(), &MAJOR, Sing { up: 24.0, loud: 0.40, how: 0.4, fits: p.black, ..SING });
    oompah(p, On::Box, keys, keys, 0.0, PAGE, 0.24, 13.0);
    at_home(p, 0.0, PAGE, 0.8);
    if p.chance(0.5) { door_bell(p, 7.5); }
}
/// Good evening, says a voice; and says it once more, to make sure whose it is.
fn good_evening(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::DESK, ground::GLASS));
    hum(p, 0.4, 0.2);
    at_home(p, 0.0, PAGE, 1.0);
    for (i, at) in [1.0, 6.0, 11.0].into_iter().enumerate() {
        door_bell(p, at);
        let hand = if i == 1 { p.or(Paper, Flute) } else { o.long(p) };
        for (t, h, long) in [(1.5, 19.0, 0.4), (2.0, 24.0, 0.7), (2.75, 21.0, 0.4), (3.25, 16.0, 1.2)] { let c = p.chord(at + t); let h = c.near(h); let n = p.one(home(hand), hand, at + t, long, h, 0.26 - 0.03 * i as f32); (n.how, n.side) = (0.3, -0.4); }
    }
    p.lays(home(o.low(p)), o.low(p), Lay { many: 2, mid: 5.0, loud: 0.13, how: 0.1, ..LAY });
}
/// The stage turns, and it is night, in a garden. The moon goes up on a wire.
fn the_moon(p: &mut Page, o: &Own) {
    p.stands_on(ground::NIGHT);
    hum(p, 0.45, 0.3);
    let n = p.one(Bow_, Rim, 0.5, 12.0, 24.0, 0.20); (n.to, n.how, n.side) = (36.0, 0.5, 0.3);
    p.one(Points, Switch, 0.0, 0.3, 0.0, 0.2);
    let keys = o.lead(p);
    p.rolls(On::Box, keys, "0 2 1 3 2 1", THIRD, Lay { many: 4, mid: 13.0, wide: 1, loud: 0.17, held: 2.0, about: 0.2, ..LAY });
    p.wanders(On::Box, o.other(p), "4 2 2 | 6 2", 31.0, 5.0, &MINOR, Sing { from: 4.0, till: 14.0, loud: 0.24, how: 0.4, ..SING });
    for at in [3.3, 9.6, 13.1] { for i in 0..4 { let n = p.one(Points, Tic, at + i as f32 * 0.04, 0.02, 58.0, 0.05); n.side = -0.8; } }
}

/// **The Mews.** Everything turns. Eight notes to a bar, on wires, up one side of the chord and down the other; a freewheel, that is let go and runs down; and the tune in a canter over it, with a bell. *It would like to be out on
/// the road. That is quite true.* (When the harp itself is at work the band leaves it those beats: `Mood::rooms`.)
pub(super) const MEWS: Own = Own { lead: [Pipe, Flute], up: 24.0, other: [Wire, Neck], long: [Pipe, Stopped], low: [Pizz, Wire], figure: spokes, cells: &["2 1 2 1", "1 1 1 1 1 1", "3 2 1"], scenes: &[canters, true_wheel, let_go, downhill] };
fn spokes(p: &mut Page, from: f32, till: f32, g: f32) {
    let order = p.pick(&["01232123", "02132312", "01231321"]);
    p.rolls(On::Box, p.or(Wire, Neck), order, 0.25, Lay { from, till, many: 4, mid: 22.0, wide: 0, loud: 0.25 * g, how: 0.5, held: 2.4, about: 0.6, ..LAY });
}
fn freewheel(p: &mut Page, from: f32, g: f32) {
    let (mut at, mut gap) = (from, 0.055f32);
    for _ in 0..34 { if at > 15.5 { break; } let n = p.one(Points, Tic, at, 0.02, 56.0, 0.10 * g); n.side = 0.7; at += gap; gap *= 1.075; }
}
fn rings_twice(p: &mut Page, at: f32) {
    for t in [0.0, 0.09, 0.18, 0.40, 0.49] { p.one(Points, Till, at + t, 0.2, 48.0, 0.18).side = 0.3; }
}
fn canters(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.35, 0.2);
    spokes(p, 0.0, PAGE, 1.0);
    p.walks(home(o.low(p)), o.low(p), "b..5..8.", Beat { unit: EIGHTH, loud: 0.36, long: 1.0, ..BEAT });
    let (lead, s) = (o.lead(p), scale(p));
    p.sings(home(lead), lead, &own_made(p).steps(), &s, Sing { up: 24.0, loud: 0.30, how: 0.5, side: 0.2, held: 0.85, ..SING });
    p.beats(Points, Clap, "x.xx.xx.xx.x", Beat { unit: THIRD * 0.5, high: 19.0, loud: 0.13, side: -0.4, about: 0.1, ..BEAT });
    let at = p.r.range(2.0, 7.0);
    freewheel(p, at, 1.0);
    if p.chance(0.5) { rings_twice(p, 13.0); }
}
/// One spoke after another, until it says: there. (Plucked, tightened, plucked: the second time it is right.)
fn true_wheel(p: &mut Page, _: &Own) {
    p.exactly(&[On::Box]);
    p.stands_on(ground::HUM);
    hum(p, 0.45, 0.2);
    let hand = p.or(Wire, Neck);
    let (step, foot) = (p.pick(&[7.0, 5.0, 11.0, 13.0]), p.pick(&[12.0, 10.0, 15.0]));
    for i in 0..12 { let at = i as f32 * 1.25; let c = p.chord(at); let h = c.near(foot + (i as f32 * step + p.r.range(-2.0, 2.0)).rem_euclid(24.0)); let off = [-0.7, -0.5, -0.35, 0.4, -0.3, 0.25, -0.2, 0.15, -0.1, 0.0, 0.0, 0.0][i] * if p.r.chance(0.4) { -1.0 } else { 1.0 }; let n = p.one(On::Box, hand, at, 0.5, h + off, 0.30); n.side = -0.8 + 0.14 * i as f32; let n = p.one(On::Box, hand, at + 0.5, 1.2, h, 0.34); n.side = -0.8 + 0.14 * i as f32; }
    p.one(Bow_, p.or(Bow, Rim), 9.0, 6.8, 0.0, 0.18).how = 0.1;
}
/// It is let go, and spins, and one waits for it to stand still. It takes longer than one has time.
fn let_go(p: &mut Page, o: &Own) {
    p.exactly(&[On::Box, Points]);
    p.stands_on(p.or("C | C | C | C | Am | Am | F | F", "Cm | Cm | Cm | Cm | Ab | Ab | Fm | Fm"));
    hum(p, 0.4, 0.2);
    let hand = o.other(p);
    let (first, slower, mid) = (p.pick(&[0.10f32, 0.12, 0.15]), p.pick(&[1.026, 1.032, 1.040]), p.pick(&[22.0, 26.0, 30.0]));
    let round = p.pick(&[[0, 1, 2, 3, 4, 3, 2, 1], [4, 3, 2, 1, 0, 1, 2, 3], [0, 2, 1, 3, 2, 4, 3, 1]]);
    let (mut at, mut gap, mut i) = (0.0f32, first, 0usize);
    while at < 15.7 { let v = p.chord(at).laid(5, mid, 0); let k = round[i % 8]; let n = p.one(On::Box, hand, at, 0.4, v[k], 0.24); n.side = (i as f32 * 0.7).sin() * 0.7; at += gap; gap *= slower; i += 1; }
    freewheel(p, 8.0, 1.2);
    let long = o.long(p);
    p.lays(home(long), long, Lay { many: 3, mid: 17.0, loud: 0.16, how: 0.15, ..LAY });
}
/// Downhill, without a foot on anything.
fn downhill(p: &mut Page, o: &Own) {
    p.stands_on(ground::RISE);
    hum(p, 0.35, 0.2);
    let (a, b) = (o.other(p), o.lead(p));
    for bar in 0..8 { let from = bar as f32 * 2.0; for i in 0..8 { let at = from + i as f32 * 0.25; let v = p.chord(at).laid(8, 27.0, 0); let n = p.one(On::Box, a, at, 0.4, v[7 - i], 0.26); n.side = 0.7 - 0.2 * i as f32; } }
    p.wanders(home(b), b, "3 3 2 | 3 1 4", 26.0, 7.0, &scale(p), Sing { from: 2.0, till: 14.0, loud: 0.28, how: 0.5, ..SING });
    p.beats(Points, Clap, "x.xx.x", Beat { unit: THIRD * 0.5, high: 19.0, loud: 0.12, side: -0.4, ..BEAT });
    rings_twice(p, 7.0);
}

/// **The Proof House.** Railway sleepers, and nobody speaks. One low note, that one has to look for. And clicks, one to a beat, exactly alike: ten of them. The eleventh is not there. *All the time one waits for the one that is not
/// dry.* It comes, once in a long while.
pub(super) const PROOF: Own = Own { lead: [Lone, Flute], up: 0.0, other: [Pizz, Neck], long: [Bow, Rim], low: [Bow, Rim], figure: sleepers, cells: &["4", "3 1", "2 2"], scenes: &[ten_clicks, ten_clicks, concentrating, shake_hands] };
fn sleepers(p: &mut Page, from: f32, till: f32, g: f32) {
    let n = p.one(Bow_, p.or(Bow, Rim), from, till - from + 0.2, -12.0, 0.28 * g); n.how = 0.1;
    let mut b = from.ceil();
    while b < till { if (b as i32) % 4 == 3 { p.one(Points, Tick, b, 0.03, 0.0, 0.14 * g); } b += 1.0; }
}
fn ten_clicks(p: &mut Page, _: &Own) {
    p.exactly(&[Points]);
    p.stands_on(made(p));
    hum(p, 0.3, 0.4);
    sleepers(p, 0.0, PAGE, 1.0);
    let click = p.or(Tic, Clap);
    let (first, many, high) = (p.r.int(1, 4), p.r.int(7, 11), p.pick(&[38.0, 40.0, 43.0, 36.0]));
    // (now and then whoever does it begins to hum, and leaves off)
    if p.chance(0.5) { let s = scale(p); let at = p.pick(&[1.0, 5.0, 8.0]); let v = p.spun(&Spin { bar: 2.0, cells: &["2 1 1", "3 1", "1 1 2"], mid: 0.0, span: 5.0, on: None }, &s, at, at + 6.0); let hand = p.or(Stopped, Flute); p.says(Pipes, hand, &v, Sing { up: 12.0, till: at + 4.5, loud: 0.13, how: 0.0, side: -0.6, ..SING }); }
    for i in 0..many { let at = (first + i) as f32; p.one(Points, click, at, 0.03, high, 0.34); p.one(Points, Tick, at + 0.03, 0.03, 0.0, 0.16); }
    if p.chance(0.2) {
        // (this is the one; and it is a beat later than one waits for it)
        let at = (first + many + 1) as f32;
        p.one(Drums, p.or(Boiler, Hide), at, 1.0, -6.0, 0.95);
        p.one(Drums, Snare, at, 0.4, 20.0, 0.8).how = 1.0;
        p.one(Iron_, Plate, at, 3.0, 4.0, 0.40).how = 1.0;
    }
}
/// The tune, on one string, as somebody hums who is concentrating.
fn concentrating(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.3, 0.4);
    sleepers(p, 0.0, PAGE, 0.8);
    let (lead, s) = (o.lead(p), scale(p));
    let from = p.pick(&[0.0, 4.0]);
    p.sings(home(lead), lead, &tunes::part(&own_made(p).steps(), 0.0, 8.0), &s, Sing { from, up: if p.black { 12.0 } else { 0.0 }, loud: 0.24, how: 0.1, held: 1.0, ..SING });
    // (a file, that goes over the same place)
    for at in [from + 8.5, from + 9.5, from + 10.5] { let n = p.one(Points, Brush, at, 0.5, 0.0, 0.18); n.how = 0.8; }
}
/// Nine kilos, twelve, sixteen. Something is held on to, harder each time.
fn shake_hands(p: &mut Page, o: &Own) {
    p.stands_on(ground::WORK);
    hum(p, 0.35, 0.5);
    let hand = o.long(p);
    let (mid, begins) = (p.pick(&[5.0, 7.0, 10.0]), p.pick(&[0.0, 0.5, 1.0]));
    for i in 0..3 { let at = i as f32 * 5.0 + begins; let v = p.chord(at).laid(3 + i, mid + 2.0 * i as f32, 0); for (k, h) in v.into_iter().enumerate() { let n = p.one(home(hand), hand, at + 0.12 * k as f32, 3.4, h, 0.16 + 0.06 * i as f32); (n.how, n.side) = (0.2 + 0.25 * i as f32, -0.6 + 0.4 * k as f32); } for k in 0..3 + i { p.one(Points, Link, at + 0.8 + 0.4 * k as f32, 0.04, 30.0 + 2.0 * k as f32, 0.14); } p.one(Points, p.or(Tic, Clap), at + 3.5, 0.05, 36.0, 0.34); }
}

/// **The Lamp Room.** Black curtains, and it is so quiet that one hears them hang. Glass that is stroked; now and then a light goes on that nobody has lit; and a figure that goes down by a step every other beat, as when somebody walks down through a house with
/// a lamp, eleven steps: at the sixth it changes the key, and one does not know which of the two is speaking. *It is the gentlest thing in the house.*
pub(super) const LAMPS: Own = Own { lead: [Fork, Glass], up: 24.0, other: [Celesta, Rim], long: [Rim, Rim], low: [Bow, Conch], figure: curtains, cells: &["4", "3 1", "2 2"], scenes: &[eleven_storeys, a_light, draught, but_one] };
fn curtains(p: &mut Page, from: f32, till: f32, g: f32) {
    let mut at = from + 0.5;
    let mut i = 0;
    while at < till - 0.7 { let n = p.one(Points, Brush, at, 0.5, 0.0, 0.10 * g); (n.side, n.how) = ([-0.8, 0.8][i % 2], 0.2); at += 3.1; i += 1; }
    if till - from > 3.0 { let hand = p.or(Rim, Rim); p.lays(Bow_, hand, Lay { from, till, many: 3, mid: 26.0, wide: 1, loud: 0.15 * g, how: 0.3, about: 0.8, ..LAY }); }
}
fn eleven_storeys(p: &mut Page, _: &Own) {
    p.exactly(&[On::Box]);
    let bright = p.chance(0.5);
    p.stands_on(if bright { "CM9 | CM9 | Am9 | Am9 | DbM7 | DbM7 | Bbm9 | Bbm9" } else { "Cm9 | Cm9 | AbM7 | AbM7 | DbM7 | DbM7 | GbM7 | GbM7" });
    hum(p, 0.4, 0.2);
    let (a, b) = p.or((Rim, Fork), (Rim, Glass));
    p.lays(Bow_, a, Lay { many: 4, mid: 24.0, wide: 1, loud: 0.22, how: 0.3, about: 0.8, ..LAY });
    let (mut h, down) = (p.pick(&[43.0f32, 40.0, 38.0, 45.0]), p.pick(&[1.9, 2.4, 1.5]));
    for i in 0..11 { let at = 0.5 + i as f32 * 1.4; let c = p.chord(at); h = c.near(h - down).min(h - 1.0); let n = p.one(On::Box, b, at, 1.6, h, 0.32); n.side = -0.5 + 0.1 * i as f32; let n = p.one(Points, Switch, at, 0.1, 0.0, 0.05); n.side = -0.5 + 0.1 * i as f32; }
}
/// A light that nobody has lit; and then another, in a place where there was none.
fn a_light(p: &mut Page, o: &Own) {
    p.stands_on(ground::NIGHT);
    hum(p, 0.45, 0.3);
    curtains(p, 0.0, PAGE, 1.0);
    let b = o.lead(p);
    for _ in 0..5 { let (at, side) = (p.r.range(0.5, 14.0), p.r.range(-0.9, 0.9)); let c = p.chord(at); let h = c.near(p.r.range(26.0, 42.0)); p.one(Points, Switch, at, 0.1, 0.0, 0.12).side = side; for (d, g) in [(0.0, 0.26), (12.0, 0.10)] { let n = p.one(home(b), b, at, 3.0, h + d, g); n.side = side; } }
    p.sings(Bow_, p.or(Lone, Flute), &tunes::moved(&tunes::part(&NURSE.steps(), 0.0, 4.0), 2.0, 0), &scale(p), Sing { from: 6.0, up: 12.0, loud: 0.20, how: 0.1, fits: true, held: 1.0, ..SING });
}
/// There is a draught. Would you mind? Two notes lean over a third, so that it does not go out.
fn draught(p: &mut Page, o: &Own) {
    p.stands_on("CM7 | Dm7 | CM7 | Fm | CM7 | Fm | Db | CM7");
    hum(p, 0.4, 0.2);
    let hand = o.long(p);
    for i in 0..4 { let at = i as f32 * 4.0; let n = p.one(Points, Vent, at + 0.5, 1.8, 0.0, 0.09); (n.how, n.side) = (0.0, -0.8); let n = p.one(home(hand), hand, at, 3.6, 28.0, 0.20 + 0.02 * i as f32); n.side = 0.0; for (from, to, side) in [(35.0, 31.0, -0.6), (19.0, 24.0, 0.6)] { let n = p.one(home(hand), hand, at + 1.0, 2.8, from, 0.15 + 0.02 * i as f32); (n.to, n.side) = (to, side); } }
    p.sings(On::Box, o.lead(p), &HUNG.steps(), &MAJOR, Sing { from: 8.0, up: 24.0, loud: 0.20, fits: true, held: 1.6, ..SING });
}
/// Ten notes go over, one after another. The eleventh is kept back; one hears where it would have been.
fn but_one(p: &mut Page, o: &Own) {
    p.stands_on(ground::GLASS);
    hum(p, 0.45, 0.3);
    curtains(p, 0.0, PAGE, 0.8);
    let gone = p.r.below(10);
    let (a, b) = (o.lead(p), o.other(p));
    for i in 0..11 { let at = 0.5 + i as f32 * 1.35; let c = p.chord(at); let h = c.near([24.0, 31.0, 28.0, 35.0, 33.0, 36.0, 31.0, 29.0, 34.0, 27.0, 24.0][i]); if i == gone { p.one(Points, Switch, at, 0.1, 0.0, 0.10); continue; } let n = p.one(home(a), a, at, 1.2, h, 0.30); n.side = -0.6; let n = p.one(home(b), b, at + 0.6, 1.0, h + 12.0, 0.16); n.side = 0.6; }
}

/// **The Glovers.** Green cloth, low lamps, two hands. What the one plays the other plays turned over, at the same time, for they belong to one person. Every four bars one of them leaves off, and the other goes on for a while before it
/// notices. *One looks at one's own.*
pub(super) const GLOVES: Own = Own { lead: [Pizz, Wire], up: 24.0, other: [Pizz, Neck], long: [Stopped, Stopped], low: [Bow, Rim], figure: cards, cells: &["1 1 1 1", "1 1 2", "1 2 1"], scenes: &[two_hands, right_after_left, which_door, laced] };
fn cards(p: &mut Page, from: f32, till: f32, g: f32) {
    let how = p.pick(&["x...o.x.", "x.o...x.", "x..x...o"]);
    p.beats(Points, Brush, how, Beat { from, till, unit: 0.5, loud: 0.13 * g, long: 0.08, about: 0.6, how: 0.9, ..BEAT });
    p.beats(Points, Clap, ".......x", Beat { from, till, unit: 1.0, high: 26.0, loud: 0.18 * g, ..BEAT });
}
/// Five fingers of it: a figure within five notes, thrown anew for each phrase.
fn five_fingers(p: &mut Page) -> Vec<Step> {
    let mut v: Vec<Step> = vec![];
    let (mut at, mut d) = (0.0, p.pick(&[0i8, 2, 4]));
    while at < 4.0 { let long = p.pick(&[0.25f32, 0.25, 0.5, 0.25, 0.5]); if !p.chance(0.15) { v.push(Step { at, long: long.min(4.0 - at), step: d, off: 0 }); } d = (d + p.pick(&[-1, 1, 1, -1, 2, -2])).clamp(0, 4); at += long; }
    v
}
fn over(v: &[Step]) -> Vec<Step> {
    v.iter().map(|q| Step { step: 4 - q.step, ..*q }).collect()
}
fn two_hands(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.3, 0.2);
    let (r, l, s) = (o.lead(p), o.other(p), scale(p));
    let v = five_fingers(p);
    for i in 0..4 {
        let from = i as f32 * 4.0;
        if i != 3 { p.sings(On::Box, r, &v, &s, Sing { from, up: 24.0, loud: 0.36, side: 0.6, fits: true, ..SING }); }
        p.sings(Bow_, l, &over(&v), &s, Sing { from, up: 12.0, loud: 0.36, side: -0.6, fits: true, ..SING });
    }
    cards(p, 0.0, PAGE, 1.0);
    let long = o.long(p);
    p.sings(home(long), long, &own_made(p).steps(), &s, Sing { up: 12.0, loud: 0.18, how: 0.2, held: 1.0, ..SING });
}
/// They never sell a left one without asking after the right: the left asks, and the right answers; the last time it does not.
fn right_after_left(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.35, 0.2);
    let (r, l) = (o.lead(p), o.other(p));
    let v = tunes::part(&five_fingers(p), 0.0, 2.0);
    for i in 0..4 { let from = i as f32 * 4.0; p.sings(Bow_, l, &v, &MINOR, Sing { from, up: 12.0 + i as f32, loud: 0.36, side: -0.7, fits: true, ..SING }); if i < 3 { p.sings(On::Box, r, &over(&v), &MINOR, Sing { from: from + 2.0, up: 24.0 - i as f32, loud: 0.34, side: 0.7, fits: true, ..SING }); } }
    cards(p, 0.0, PAGE, 0.7);
    let low = o.low(p);
    p.lays(home(low), low, Lay { many: 2, mid: 6.0, loud: 0.13, how: 0.1, ..LAY });
}
/// Which door was that? The front. And that one? A key goes in; it does not turn; it is filed; it goes in, and turns.
fn which_door(p: &mut Page, o: &Own) {
    p.stands_on(ground::ROW);
    hum(p, 0.35, 0.3);
    let r = o.lead(p);
    for i in 0..4 { let at = i as f32 * 4.0; for (t, h) in [(0.0, 19.0), (0.25, 22.0), (0.5, 26.0 + i as f32)] { let c = p.chord(at + t); let h = c.near(h); p.one(home(r), r, at + t, 0.3, h, 0.34).side = -0.4; } p.one(Points, Link, at + 1.0, 0.05, 41.0, 0.20); let n = p.one(Points, Brush, at + 1.5, 0.35, 0.0, 0.18); n.how = 0.9; let n = p.one(Points, Brush, at + 2.0, 0.35, 0.0, 0.18); n.how = 0.7; p.one(Points, Tic, at + 2.75, 0.05, 44.0, 0.26); if i > 0 { p.one(Points, Switch, at + 3.0, 0.2, 0.0, 0.24); let c = p.chord(at + 3.0); for h in c.laid(3, 21.0, 0) { p.one(home(r), r, at + 3.0, 0.6, h, 0.28).side = 0.4; } } }
}
/// It is laced as one laces a boot: over, under, over, under; a bow; and the end is bitten off.
fn laced(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.3, 0.2);
    let (r, l) = (o.lead(p), o.other(p));
    for i in 0..18 { let at = i as f32 * 0.75; let c = p.chord(at); let u = i as f32; let (hand, on, h, side) = if i % 2 == 0 { (r, On::Box, 26.0 + (u * 0.6), 0.5) } else { (l, Bow_, 14.0 + (u * 0.6), -0.5) }; let n = p.one(on, hand, at, 0.4, c.near(h), 0.32); n.side = side; p.one(Points, Brush, at + 0.4, 0.1, 0.0, 0.08).side = side; }
    p.one(Points, p.or(Tic, Clap), 14.5, 0.05, 42.0, 0.42);
    let (long, s) = (o.long(p), scale(p));
    p.sings(home(long), long, &tunes::part(&own_made(p).steps(), 0.0, 13.5), &s, Sing { up: 12.0, loud: 0.17, how: 0.2, held: 1.0, ..SING });
}

/// **The Proving Floor.** A polka, for a floor that comes towards one: at a walk, at a trot, and faster; a barrel organ has the tune, for whoever tries it on is a customer. In the middle it stops, and one hears whether somebody has fallen.
/// Then a bell, and all of it again. *In a circus it would be the act during which nobody claps.*
pub(super) const TRIED: Own = Own { lead: [Barrel, Reed], up: 24.0, other: [Brass, Conch], long: [Reed, Stopped], low: [Brass, Conch], figure: planks, cells: &["1 1 2", "1 1 1 1", "2 1 1"], scenes: &[polka, falls_twice, hat_and_card, on_the_stair] };
fn planks(p: &mut Page, from: f32, till: f32, g: f32) {
    p.beats(Points, Clap, "x.o.x.o.", Beat { from, till, unit: 0.25, high: 7.0, loud: 0.14 * g, about: 0.3, ..BEAT });
    p.beats(Drums, p.or(Felt, Hide), "x...", Beat { from, till, unit: 0.5, high: -4.0, loud: 0.22 * g, ..BEAT });
}
fn polka_from(p: &mut Page, from: f32, till: f32, v: &[Step], g: f32) {
    let (organ, low, s) = (p.or(Barrel, Reed), p.or(Brass, Conch), scale(p));
    p.sings(Pipes, organ, v, &s, Sing { from, up: 24.0, till, loud: 0.34 * g, how: 0.5, held: 0.6, fits: true, ..SING });
    p.beats(Drums, p.or(Felt, Hide), "x.x.", Beat { from, till, unit: 0.5, high: -4.0, loud: 0.32 * g, ..BEAT });
    p.beats(Drums, Snare, ".x.x.x.x.x.x.xxx", Beat { from, till, unit: 0.25, high: 18.0, loud: 0.19 * g, ..BEAT });
    let mut b = from;
    while b < till - 0.5 { let c = p.chord(b); p.one(Horn, low, b, 0.25, if c.bass > 6 { c.bass as f32 - 12.0 } else { c.bass as f32 }, 0.34 * g); for h in c.laid(3, 15.0, 0) { p.one(Pipes, organ, b + 0.5, 0.18, h, 0.15 * g); } b += 1.0; }
}
fn polka(p: &mut Page, _: &Own) {
    p.stands_on(p.or("C | Em | Am | G7 | C | Em | Dm7 G7 | C", ground::MADE_K));
    hum(p, 0.3, 0.2);
    let v = own_made(p).steps();
    // (in pieces: played, stopped, played)
    let stop = p.pick(&[6.0, 10.0, 12.0]);
    polka_from(p, 0.0, stop, &v, 1.0);
    // (is it still standing?)
    p.one(Points, Till, stop + 1.5, 0.4, 44.0, 0.34);
    p.one(Points, Brush, stop + 0.4, 0.5, 0.0, 0.14);
    if stop < 11.0 { polka_from(p, stop + 2.0, PAGE, &tunes::moved(&tunes::part(&v, 0.0, 8.0), 0.5, 0), 1.05); }
}
/// It falls to the left. Up. It falls to the right. Up. And then it does not fall.
fn falls_twice(p: &mut Page, o: &Own) {
    p.stands_on(made(p));
    hum(p, 0.35, 0.3);
    let v = own_made(p).steps();
    let falls = p.pick(&[[(0.0, 3.0, -0.7), (5.0, 8.5, 0.7)], [(0.0, 4.5, 0.7), (6.0, 8.0, 0.6)], [(0.5, 2.0, -0.6), (4.0, 8.0, 0.8)], [(0.0, 6.0, 0.7), (7.5, 9.0, -0.7)]]);
    for (from, till, side) in falls { polka_from(p, from, till, &v, 0.85); p.one(Drums, p.or(Boiler, Hide), till, 0.6, -6.0, 0.6).side = side; p.one(Iron_, Tin, till + 0.05, 0.4, 7.0, 0.36).side = side; for (i, t) in [0.3, 0.5, 0.62, 0.7].into_iter().enumerate() { p.one(Points, Link, till + t, 0.04, 36.0 - i as f32, 0.16).side = side; } }
    polka_from(p, 10.5, PAGE, &tunes::part(&v, 8.0, 13.5), 1.1);
    let _ = o;
}
/// A hat is lifted. A card comes out of a pocket. THANK YOU; or, AGAIN.
fn hat_and_card(p: &mut Page, o: &Own) {
    p.stands_on(ground::STAFF);
    hum(p, 0.35, 0.3);
    let hand = p.or(Upright, Neck);
    let from = p.pick(&[0.0, 4.0, 8.0]);
    let v = tunes::part(&STAFF.steps(), from, from + 4.0);
    for i in 0..3 { let from = i as f32 * 5.0; p.sings(On::Box, hand, &v, &MAJOR, Sing { from, up: 12.0, loud: 0.34, side: -0.3, ..SING }); p.one(Points, Brush, from + 4.0, 0.15, 0.0, 0.18).how = 1.0; p.one(Points, Till, from + 4.5, 0.3, if i == 2 { 41.0 } else { 46.0 }, 0.26); }
    let low = o.low(p);
    p.walks(home(low), low, "b.5.", Beat { till: 14.0, unit: 0.5, loud: 0.28, long: 0.4, how: 0.3, ..BEAT });
}
/// Up, hand in hand with it; and down; on the fifth step it slips, and is held.
fn on_the_stair(p: &mut Page, o: &Own) {
    p.stands_on(p.or("C | C | C | G7 | G7 | G7 | C | C", "Cm | Cm | Cm | G7 | G7 | G7 | Cm | Cm"));
    hum(p, 0.35, 0.2);
    let (a, s) = (o.lead(p), scale(p));
    for i in 0..11 { let at = i as f32 * 0.5; let h = Step { at: 0.0, long: 0.0, step: i as i8, off: 0 }.high(&s); p.one(home(a), a, at, 0.3, h + 12.0, 0.30).side = -0.6 + 0.12 * i as f32; p.one(Points, Clap, at, 0.04, 10.0, 0.18); }
    // (on which step it slips)
    let slips = p.r.int(2, 7);
    for i in 0..11 { let at = 7.0 + i as f32 * 0.5 + if i > slips { 1.25 } else { 0.0 }; let h = Step { at: 0.0, long: 0.0, step: 10 - i as i8, off: 0 }.high(&s); if at > 15.0 { break; } p.one(home(a), a, at, 0.3, h + 12.0, 0.30).side = 0.6 - 0.12 * i as f32; p.one(Points, Clap, at, 0.04, 10.0, 0.18); if i == slips { let n = p.one(Bow_, Bow, at + 0.4, 0.9, h + 7.0, 0.34); (n.to, n.how) = (h - 5.0, 0.6); p.one(Drums, p.or(Felt, Hide), at + 1.3, 0.4, -3.0, 0.4); } }
}

/// **Pickup.** Twenty-four little doors, a counter with three wheels, and it is as if it were Christmas. The tune of what is made there, in three, on a comb; behind the doors somebody hums; and each time it comes to its last note there is a
/// little door instead, that does not open. *Whoever has fetched something hears the note at last (`Has::Fetched`).*
pub(super) fn pickup(p: &mut Page) {
    p.stands_on(p.or("Em | G6 | C/E | G | Dm7 | Em | Am7 G | C", ground::MADE_K));
    by_turns(p, &[all_doors_shut, through_the_doors, in_the_window, until_four, one_opens, wrapped_up], for_somebody);
    hum(p, 0.22, 0.0);
    next_door(p, 0.5);
}
/// Whoever stands behind the counter winds up one thing after another, so that one may hear it. Each has a tune of its own, and it stops before the end.
fn for_somebody(p: &mut Page) {
    let (b, s) = (own_made(p).steps(), scale(p));
    let g = p.pick(&[made(p), ground::WAIT, ground::TRIO]);
    p.stands_on(if p.black { made(p) } else { g });
    let v = p.spun(&Spin { bar: 1.0, cells: &["2 1", "1 1 1", "3", "1.5 .5 1", "1 2"], mid: 3.0, span: 9.0, on: Some((&b, &s)) }, &s, 0.0, PAGE);
    let hand = p.pick(&[p.or(Comb, Wire), p.or(Celesta, Glass), p.or(Upright, Neck)]);
    p.says(On::Box, hand, &v, Sing { up: if hand == Upright || hand == Neck { 24.0 } else { 36.0 }, till: 14.0, loud: 0.40, side: 0.2, ..SING });
    let how = p.pick(&["012 012", "0.1 2.1", "021 021"]);
    match p.r.below(3) { 0 => oompah(p, Bow_, Pizz, Celesta, 0.0, 13.0, 0.26, 16.0), 1 => p.rolls(Pipes, p.or(Reed, Stopped), how, THIRD, Lay { till: 14.0, many: 3, mid: 16.0, loud: 0.13, held: 0.8, ..LAY }), _ => p.beats(Points, Tick, "xo", Beat { till: 14.0, unit: 0.5, loud: 0.20, side: -0.4, about: 0.0, ..BEAT }) }
    little_door(p, 14.0);
}
fn little_door(p: &mut Page, at: f32) {
    p.one(Points, Tic, at, 0.05, 44.0, 0.24);
    p.one(Points, Switch, at + 0.02, 0.1, 0.0, 0.10);
}
fn but_the_last(p: &Page) -> Vec<Step> {
    let mut v = own_made(p).steps();
    v.pop();
    v
}
fn all_doors_shut(p: &mut Page) { let (v, s) = (but_the_last(p), scale(p)); let (a, b) = p.or((Comb, Celesta), (Wire, Glass)); p.sings(On::Box, a, &v, &s, Sing { up: 36.0, loud: 0.42, ..SING }); oompah(p, Bow_, Pizz, b, 0.0, 14.0, 0.30, 16.0); little_door(p, 14.0); }
/// They talk through the doors.
fn through_the_doors(p: &mut Page) { let (v, s) = (but_the_last(p), scale(p)); p.lays(Pipes, p.or(Reed, Stopped), Lay { many: 3, mid: 16.0, loud: 0.16, how: 0.05, ..LAY }); p.sings(Pipes, p.or(Paper, Flute), &tunes::part(&v, 0.0, 6.0), &s, Sing { from: 4.0, up: 12.0, loud: 0.10, how: 0.0, side: 0.5, ..SING }); for at in [1.0, 3.5, 9.0, 12.5] { little_door(p, at); } p.beats(Points, Tick, "xo", Beat { unit: 0.5, loud: 0.18, side: -0.5, about: 0.0, ..BEAT }); }
fn in_the_window(p: &mut Page) { let (v, s) = (but_the_last(p), scale(p)); let b = p.or(Celesta, Glass); p.sings(On::Box, b, &v, &s, Sing { up: 36.0, loud: 0.32, side: 0.3, ..SING }); p.sings(Bow_, p.or(Lone, Flute), &v, &s, Sing { up: 12.0, loud: 0.24, how: 0.3, side: -0.3, ..SING }); p.rolls(Pipes, p.or(Reed, Stopped), "012 012", THIRD, Lay { till: 14.0, many: 3, mid: 16.0, loud: 0.12, held: 0.8, ..LAY }); little_door(p, 14.0); p.one(Points, Till, 15.0, 0.3, 48.0, 0.26); }
/// Those in the window know what time it is.
fn until_four(p: &mut Page) { p.stands_on(ground::HUNG); p.beats(Points, Tick, "xo", Beat { unit: 0.5, loud: 0.30, side: -0.4, about: 0.0, loose: 0.0, ..BEAT }); let a = p.or(Comb, Wire); p.sings(On::Box, a, &HUNG.steps(), &MINOR, Sing { up: 36.0, loud: 0.34, ..SING }); for (i, at) in [8.0, 10.0, 12.0].into_iter().enumerate() { p.one(On::Box, Chime, at, 2.0, 24.0, 0.28 - 0.05 * i as f32).side = 0.6; } p.lays(Pipes, p.or(Reed, Stopped), Lay { from: 8.0, many: 3, mid: 16.0, loud: 0.12, how: 0.0, ..LAY }); }
/// One opens; it was for somebody else.
fn one_opens(p: &mut Page) { let (v, s) = (but_the_last(p), scale(p)); let a = p.or(Comb, Wire); p.sings(On::Box, a, &tunes::part(&v, 0.0, 8.0), &s, Sing { up: 36.0, loud: 0.40, ..SING }); little_door(p, 8.0); p.one(Points, Link, 8.4, 0.05, 42.0, 0.2); let c = p.chord(9.0); for (i, h) in c.laid(5, 34.0, 0).into_iter().enumerate() { p.one(On::Box, p.or(Celesta, Glass), 9.0 + 0.12 * i as f32, 1.5, h, 0.26).side = -0.6 + 0.3 * i as f32; } p.one(Points, Till, 11.0, 0.3, 46.0, 0.3); little_door(p, 13.0); oompah(p, Bow_, Pizz, Celesta, 0.0, 8.0, 0.28, 16.0); }
/// Paper, string, a finger on the knot.
fn wrapped_up(p: &mut Page) { let (v, s) = (but_the_last(p), scale(p)); p.beats(Points, Brush, "x.xx..x.", Beat { unit: 0.5, loud: 0.17, long: 0.3, about: 0.3, how: 1.0, ..BEAT }); let a = p.or(Upright, Neck); p.sings(On::Box, a, &v, &s, Sing { up: 24.0, loud: 0.34, side: 0.2, ..SING }); p.walks(Bow_, Pizz, "b..5..", Beat { till: 14.0, unit: THIRD, loud: 0.32, long: 0.8, ..BEAT }); for t in [13.0, 13.25, 13.5] { p.one(Points, Link, t, 0.04, 40.0, 0.14); } little_door(p, 14.0); }
