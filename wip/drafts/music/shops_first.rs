//! The score of the right wall: the seven workshops, the floor where what they have made is tried, and the counter where it is fetched.
//!
//! All of them have the same tune: the house's own, turned over (`MADE`). It climbs, as everything does on that wall, and it comes home. Each has it in the hands of what is made there,
//! with something added that belongs to that trade alone. So one hears from the gallery which door one is standing at, and that it is all one thing.

use super::halls::{gathers, heart, hinge, hum, own_made};
use super::hands::Hand::*;
use super::page::On::{self, Bow as Bow_, Drums, Horn, Iron as Iron_, Pipes, Points};
use super::page::{Beat, Lay, Page, Sing, BEAT, LAY, PAGE, SING};
use super::tunes::{self, ground, Scale, Step, EIGHTH, HUNG, MAJOR, MINOR, NURSE, THIRD, WAIT};

fn scale(p: &Page) -> &'static Scale {
    if p.black { &MINOR } else { &MAJOR }
}
/// What it stands on, by which phrase of the stroke it is.
fn stands(p: &mut Page) {
    let g = p.or(ground::MADE, ground::MADE_K);
    p.stands_on(match p.k() { 3 => ground::RISE, 6 => p.or(ground::GLASS, ground::NIGHT), _ => g });
}

/// The right wall, from across the hall: seven slanting bands that rise. One voice after another takes the first bar of the tune, each a step higher than the last.
pub(super) fn climbs(p: &mut Page, g: f32) {
    p.stands_on(ground::RISE);
    let v = tunes::part(&own_made(p).steps(), 0.0, 2.0);
    let s = *scale(p);
    let all = p.or([(Horn, Brass, -12.0), (Pipes, Reed, 0.0), (Bow_, Bow, 0.0), (Pipes, Pipe, 12.0), (On::Box, Celesta, 12.0), (Pipes, Pipe, 24.0), (On::Box, Celesta, 24.0)], [(Horn, Conch, -12.0), (Bow_, Bow, 0.0), (Pipes, Stopped, 0.0), (Pipes, Flute, 12.0), (On::Box, Wire, 12.0), (Pipes, Flute, 24.0), (On::Box, Glass, 24.0)]);
    for (i, (on, hand, up)) in all.into_iter().enumerate() {
        let w = tunes::moved(&v, 1.0, i as i8);
        p.sings(on, hand, &w, &s, Sing { from: i as f32 * 2.0, up, loud: g * (0.8 + 0.05 * i as f32), how: 0.35, side: -0.6 + 0.2 * i as f32, held: 1.0, fits: true, ..SING });
        // (and whoever has had it holds the end of it)
        if let Some(q) = w.last() { let c = p.chord(i as f32 * 2.0 + 2.0); let h = c.near(q.high(&s)) + up; let n = p.one(on, hand, i as f32 * 2.0 + 2.0, 13.0 - i as f32 * 1.6, h, g * 0.42); n.side = -0.6 + 0.2 * i as f32; }
    }
}

/// How a phrase of a workshop goes that has nothing to say of its own there: with the first the walls move, in the middle the heads change places, before the end it gathers. `own` writes the others.
fn round(p: &mut Page, own: impl Fn(&mut Page, f32)) {
    match p.k() {
        0 => super::halls::walls(p),
        1 => super::halls::settles(p, |p| { stands(p); own(p, 0.8); }),
        4 => { hum(p, 0.6, 0.9); hinge(p, 6.0); stands(p); let n = p.notes.len(); own(p, 0.7); let mut i = n; while i < p.notes.len() { if p.notes[i].at < 8.0 { p.notes.remove(i); } else { i += 1; } } }
        7 => gathers(p),
        _ => { hum(p, 0.45, 0.25); heart(p, 0.4); stands(p); own(p, 1.0); }
    }
}

/// **The Kennels.** Four feet, that have only just met. Three of them are on the beat, and the fourth has a habit of its own; from bar to bar it comes nearer to the others, and in the last two it
/// walks. The tune is very low, on tongues of brass, and between the bars somebody pants. *One is glad when it can walk, and is ashamed of it.*
pub(super) fn kennels(p: &mut Page) {
    round(p, |p, g| {
        let (foot, low) = p.or((Pizz, Reed), (Neck, Conch));
        let s = *scale(p);
        for b in 0..8 {
            let late: f32 = [0.42, 0.36, 0.30, 0.22, 0.15, 0.08, 0.0, 0.0][b];
            let at = b as f32 * 2.0;
            let c = p.chord(at);
            for (i, (t, h)) in [(0.0, c.bass as f32), (0.5, c.near(7.0)), (1.0, c.near(3.0)), (1.5f32, c.near(10.0))].into_iter().enumerate() {
                let t = if i == 3 { (t + late * 0.5).min(1.95) } else { t };
                let n = p.one(Bow_, foot, at + t, 0.3, if h > 8.0 { h - 12.0 } else { h }, 0.40 * g); n.side = [-0.5, 0.4, -0.3, 0.6][i];
                let n = p.one(Points, Clap, at + t, 0.05, 14.0 + 2.0 * (i % 2) as f32, 0.12 * g); n.side = [-0.5, 0.4, -0.3, 0.6][i];
            }
            // in, out
            let n = p.one(Points, Breath, at + 0.9, 0.42, 0.0, 0.14 * g); (n.how, n.side) = (0.0, 0.5);
            let n = p.one(Points, Breath, at + 1.4, 0.42, 0.0, 0.11 * g); (n.how, n.side) = (1.0, 0.5);
        }
        let v = own_made(p).steps();
        p.sings(Pipes, low, &v, &s, Sing { up: 0.0, loud: 0.36 * g, how: 0.45, side: -0.2, held: 0.7, ..SING });
        if p.k() >= 5 { p.sings(Horn, p.or(Paper, Flute), &tunes::part(&v, 8.0, 16.0), &s, Sing { from: 8.0, up: 12.0, loud: 0.20 * g, how: 0.3, side: 0.5, ..SING }); }
    });
}

/// **The Plate Room.** It rains on iron: drops, as chance has them, but all of them on the notes of the chord. Two rows of small hammers play against one another like two players at one piano. The tune
/// is a chorale, far behind it. *It is the loudest of the seven, and one could sleep to it.*
pub(super) fn plates(p: &mut Page) {
    round(p, |p, g| {
        let (drop, a, b, slow) = p.or((Celesta, Anvil, Bone, Brass), (Glass, Tin, Clap, Conch));
        let s = *scale(p);
        for i in 0..54 {
            let at = p.r.range(0.0, 15.8);
            let c = p.chord(at);
            let n = p.r.below(5);
            let h = c.laid(5, 36.0 + 6.0 * ((i % 3) as f32 - 1.0), 0).get(n).copied().unwrap_or(36.0);
            let side = p.r.range(-0.9, 0.9);
            let loud = p.r.range(0.05, 0.20) * g;
            let q = p.one(Iron_, drop, at, 0.3, h, loud); (q.side, q.how) = (side, 0.2);
        }
        p.beats(Iron_, a, "x..x..x.x..x.x..", Beat { unit: 0.125, high: p.or(29.0, 22.0), loud: 0.20 * g, side: -0.6, about: 0.1, how: 0.2, ..BEAT });
        p.beats(Points, b, "..x..x..xx.x..x.", Beat { unit: 0.125, high: p.or(36.0, 34.0), loud: 0.20 * g, side: 0.6, about: 0.1, how: 0.2, ..BEAT });
        let v = own_made(p).steps();
        p.sings(Horn, slow, &v, &s, Sing { up: 0.0, loud: 0.30 * g, how: 0.2, under: 1, held: 1.0, ..SING });
        p.lays(Pipes, p.or(Pipe, Stopped), Lay { many: 3, mid: 16.0, wide: 1, loud: 0.20 * g, how: 0.3, ..LAY });
        // (a back is quenched)
        let at = [3.5, 7.5, 11.5][p.r.below(3)];
        p.one(Points, Vent, at, 1.6, 0.0, 0.22 * g).side = 0.4;
    });
}

/// **The Parlour.** There is a carpet, and a piano that nobody has tuned, and on it somebody plays, with a great deal of feeling, what those sing who hang there. A clock. Rain on a small roof. A bell
/// at a door that has no house behind it. *One would sit down, if one were asked to.*
pub(super) fn parlour(p: &mut Page) {
    round(p, |p, g| {
        let keys = p.or(Upright, Wire);
        let minor = p.black || p.k() == 6;
        p.stands_on(if minor { ground::HUNG } else { "C F/C | G7/B C | C C7 | F G7 | Am Em/G | F C/E | Dm7 G7 | C" });
        let s = if minor { MINOR } else { MAJOR };
        if p.k() == 3 && !p.black {
            // (or the waltz from upstairs, with both hands)
            p.stands_on(ground::WAIT);
            p.sings(On::Box, keys, &WAIT.steps(), &MAJOR, Sing { up: 24.0, loud: 0.42 * g, how: 0.4, ..SING });
            super::halls::oompah(p, Pipes, keys, keys, 0.0, PAGE, 0.24 * g, 14.0);
        } else {
            p.sings(On::Box, keys, &HUNG.steps(), &s, Sing { up: 24.0, loud: 0.44 * g, how: 0.4, fits: true, held: 1.3, ..SING });
            p.sings(On::Box, keys, &tunes::LAMP.steps(), &s, Sing { from: 8.0, up: 24.0, loud: 0.46 * g, how: 0.4, under: 1, fits: true, held: 1.3, ..SING });
            p.rolls(Pipes, keys, "021 021", THIRD, Lay { many: 3, mid: 9.0, wide: 1, loud: 0.20 * g, held: 1.8, about: 0.2, ..LAY });
            p.lays(Bow_, p.or(Reed, Rim), Lay { many: 2, mid: 7.0, loud: 0.13 * g, how: 0.2, ..LAY });
        }
        p.beats(Points, Tick, "xo", Beat { unit: 0.5, loud: 0.20 * g, side: 0.6, about: 0.0, loose: 0.02, ..BEAT });
        for _ in 0..22 { let at = p.r.range(0.0, 15.8); let loud = p.r.range(0.02, 0.07) * g; let h = p.r.range(34.0, 46.0); let n = p.one(Points, Tic, at, 0.03, h, loud); n.side = -0.7; }
        if p.which.n % 3 == 0 { for (at, h) in [(7.5, 40.0), (8.0, 36.0)] { let n = p.one(Points, Chime, at, 1.4, h - 12.0, 0.26 * g); n.side = 0.8; } }
    });
}

/// **The Mews.** Everything turns. Eight notes to a bar, on wires, up one side of the chord and down the other; a freewheel, that is let go and runs down; and the tune in a canter over it, with a bell.
/// *It would like to be out on the road. That is quite true.* (When the harp itself is at work the band leaves it those beats: `Mood::rooms`.)
pub(super) fn mews(p: &mut Page) {
    round(p, |p, g| {
        let s = *scale(p);
        let order = p.pick(&["01232123", "02132312", "01231321"]);
        p.rolls(On::Box, p.or(Wire, Neck), order, 0.25, Lay { many: 4, mid: 22.0, wide: 0, loud: 0.26 * g, how: 0.5, held: 2.4, about: 0.6, ..LAY });
        p.walks(Bow_, p.or(Pizz, Wire), "b..5..8.", Beat { unit: EIGHTH, loud: 0.36 * g, long: 1.0, ..BEAT });
        // in a canter: long, short
        let v: Vec<Step> = own_made(p).steps().iter().map(|q| Step { long: q.long * 0.9, ..*q }).collect();
        p.sings(Pipes, p.or(Pipe, Flute), &v, &s, Sing { up: 24.0, loud: 0.30 * g, how: 0.5, side: 0.2, ..SING });
        p.beats(Points, Clap, "x.xx.xx.xx.x", Beat { unit: THIRD * 0.5, high: 19.0, loud: 0.13 * g, side: -0.4, about: 0.1, ..BEAT });
        // the freewheel
        let mut at = p.r.range(2.0, 7.0);
        let mut gap = 0.055f32;
        for _ in 0..34 { if at > 15.5 { break; } let n = p.one(Points, Tic, at, 0.02, 56.0, 0.10 * g); n.side = 0.7; at += gap; gap *= 1.075; }
        if p.which.n % 2 == 0 { for t in [0.0, 0.09, 0.18, 0.40, 0.49] { p.one(Points, Till, 13.0 + t, 0.2, 48.0, 0.18 * g).side = 0.3; } }
    });
}

/// **The Proof House.** Railway sleepers, and nobody speaks. One low note, that one has to look for. And clicks, one to a beat, exactly alike: ten of them. The eleventh is not there. *All the time one
/// waits for the one that is not dry.* It comes once in four strokes.
pub(super) fn proof(p: &mut Page) {
    match p.k() {
        0 => { super::halls::walls(p); for n in &mut p.notes { n.loud *= 0.7; } return; }
        1 => { super::halls::settles(p, |p| stands(p)); return; }
        7 => { gathers(p); for n in &mut p.notes { n.loud *= 0.8; } return; }
        _ => {}
    }
    hum(p, 0.35, 0.4);
    stands(p);
    let click = p.or(Tic, Clap);
    let from = if p.k() == 4 { hinge(p, 4.0); 5.0 } else { 2.0 };
    let n = p.one(Bow_, p.or(Bow, Rim), 0.0, 16.2, -12.0 + 0.0, 0.30); (n.how, n.side) = (0.1, 0.0);
    for i in 0..11 {
        let at = from + i as f32;
        if i == 10 {
            // (this is the one)
            if p.stroke() % 4 == 2 && p.k() == 5 { p.one(Drums, p.or(Boiler, Hide), at + 1.0, 1.0, -6.0, 1.0); p.one(Points, Snare, at + 1.0, 0.4, 20.0, 0.9).how = 1.0; p.one(Iron_, Plate, at + 1.0, 3.0, 4.0, 0.42).how = 1.0; }
            continue;
        }
        p.one(Points, click, at, 0.03, 40.0, 0.34);
        p.one(Points, Tick, at + 0.03, 0.03, 0.0, 0.16);
    }
    if p.k() == 3 || p.k() == 6 {
        // the tune, on one string, as somebody hums who is concentrating
        let s = *scale(p);
        p.sings(Bow_, p.or(Lone, Flute), &tunes::part(&own_made(p).steps(), 0.0, 8.0), &s, Sing { from: if p.k() == 3 { 0.0 } else { 4.0 }, up: 0.0, loud: 0.22, how: 0.1, held: 1.0, ..SING });
    }
}

/// **The Lamp Room.** Black curtains, and one whispers. Glass that is stroked; now and then a light goes on that nobody has lit; and a figure that goes down by a step every other beat, as when
/// somebody walks down through a house with a lamp, eleven steps: at the sixth it changes the key, and one does not know which of the two is speaking. *It is the gentlest thing in the house.*
pub(super) fn lamps(p: &mut Page) {
    round(p, |p, g| {
        let (a, b) = p.or((Rim, Fork), (Rim, Glass));
        let k = p.k();
        p.stands_on(if k % 2 == 0 { "Cm9 | Cm9 | AbM7 | AbM7 | DbM7 | DbM7 | GbM7 | GbM7" } else { "CM9 | CM9 | Am9 | Am9 | DbM7 | DbM7 | Bbm9 | Bbm9" });
        p.lays(Pipes, a, Lay { many: 4, mid: 24.0, wide: 1, loud: 0.24 * g, how: 0.3, about: 0.8, ..LAY });
        // eleven storeys
        let mut h = 43.0f32;
        for i in 0..11 {
            let at = 0.5 + i as f32 * 1.4;
            let c = p.chord(at);
            h = c.near(h - 1.9).min(h - 1.0);
            let n = p.one(On::Box, b, at, 1.6, h, 0.32 * g); n.side = -0.5 + 0.1 * i as f32;
            let n = p.one(Points, Switch, at, 0.1, 0.0, 0.05 * g); n.side = -0.5 + 0.1 * i as f32;
        }
        for i in 0..5 { let n = p.one(Points, Breath, 1.0 + i as f32 * 3.1, 0.7, 0.0, 0.07 * g); (n.side, n.how) = ([-0.8, 0.8][i % 2], (i % 2) as f32); }
        if k == 5 || k == 3 { p.sings(Bow_, p.or(Lone, Flute), &tunes::moved(&tunes::part(&NURSE.steps(), 0.0, 4.0), 2.0, 0), scale(p), Sing { from: 6.0, up: 12.0, loud: 0.20 * g, how: 0.1, fits: true, held: 1.0, ..SING }); }
    });
}

/// **The Glovers.** Green cloth, low lamps, two hands. What the one plays the other plays turned over, at the same time, for they belong to one person. Every four bars one of them leaves off, and the other goes
/// on for a while before it notices. *One looks at one's own.*
pub(super) fn gloves(p: &mut Page) {
    round(p, |p, g| {
        let (l, r) = p.or((Pizz, Pizz), (Neck, Wire));
        let s = *scale(p);
        // five fingers of it: a figure within five notes, thrown anew for each phrase
        let mut v: Vec<Step> = vec![];
        let mut at = 0.0;
        let mut d = p.pick(&[0i8, 2, 4]);
        while at < 4.0 { let long = p.pick(&[0.25, 0.25, 0.5, 0.25, 0.5]); if !p.chance(0.15) { v.push(Step { at, long, step: d, off: 0 }); } d = (d + p.pick(&[-1, 1, 1, -1, 2, -2])).clamp(0, 4); at += long; }
        for i in 0..4 {
            let from = i as f32 * 4.0;
            let both = i % 4 != 3;
            if both { p.sings(On::Box, r, &v, &s, Sing { from, up: 24.0, loud: 0.36 * g, side: 0.6, fits: true, ..SING }); }
            let w: Vec<Step> = v.iter().map(|q| Step { step: 4 - q.step, ..*q }).collect();
            p.sings(Bow_, l, &w, &s, Sing { from, up: 12.0, loud: 0.38 * g, side: -0.6, fits: true, ..SING });
        }
        // (cards are laid down)
        p.beats(Points, Brush, "x...o.x.", Beat { unit: 0.5, loud: 0.12 * g, long: 0.08, about: 0.6, how: 0.9, ..BEAT });
        p.sings(Pipes, p.or(Stopped, Stopped), &own_made(p).steps(), &s, Sing { up: 12.0, loud: 0.20 * g, how: 0.2, held: 1.0, ..SING });
        for at in [7.5, 15.5] { p.one(Points, Clap, at, 0.05, 26.0, 0.22 * g); }
    });
}

/// **The Proving Floor.** A polka, for a floor that comes towards one: at a walk, at a trot, and faster; a barrel organ has the tune, for whoever tries it on is a customer. In the middle it stops, and one hears whether
/// somebody has fallen. Then a bell, and all of it again. *In a circus it would be the act during which nobody claps.*
pub(super) fn tried(p: &mut Page) {
    round(p, |p, g| {
        let s = *scale(p);
        let organ = p.or(Barrel, Reed);
        p.stands_on(p.or("C | Em | Am | G7 | C | Em | Dm7 G7 | C", ground::MADE_K));
        let v = own_made(p).steps();
        // (in pieces: played, stopped, played)
        let stop = [6.0, 10.0, 12.0][p.r.below(3)];
        p.sings(Pipes, organ, &v, &s, Sing { up: 24.0, till: stop, loud: 0.34 * g, how: 0.5, held: 0.6, ..SING });
        p.beats(Drums, p.or(Felt, Hide), "x.x.", Beat { unit: 0.5, till: stop, high: -4.0, loud: 0.34 * g, ..BEAT });
        p.beats(Drums, Snare, ".x.x.x.x.x.x.xxx", Beat { unit: 0.25, till: stop, high: 18.0, loud: 0.20 * g, ..BEAT });
        let mut b = 0.0;
        while b < stop - 0.5 { let c = p.chord(b); p.one(Horn, p.or(Brass, Conch), b, 0.25, if c.bass > 6 { c.bass as f32 - 12.0 } else { c.bass as f32 }, 0.34 * g); for h in c.laid(3, 14.0, 0) { p.one(Pipes, organ, b + 0.5, 0.18, h, 0.16 * g); } b += 1.0; }
        // (is it still standing?)
        p.one(Points, Till, stop + 1.5, 0.4, 44.0, 0.34 * g);
        p.one(Points, Brush, stop + 0.4, 0.5, 0.0, 0.14 * g);
        let from = stop + 2.0;
        if from < 13.0 { p.sings(Pipes, organ, &tunes::moved(&tunes::part(&v, 0.0, 8.0), 0.5, 0), &s, Sing { from, till: 16.0, up: 24.0, loud: 0.36 * g, how: 0.7, held: 0.6, fits: true, ..SING }); p.beats(Drums, Snare, "x.xx", Beat { from, unit: 0.25, high: 18.0, loud: 0.22 * g, ..BEAT }); }
    });
}

/// **Pickup.** Twenty-four little doors, a counter with three wheels, and it is as if it were Christmas. The tune of what is made there, in three, on a comb; behind the doors somebody hums; and each
/// time it comes to its last note there is a little door instead, that does not open. *Whoever has fetched something hears the note at last (`Has::Fetched`).*
pub(super) fn pickup(p: &mut Page) {
    let k = p.which.n % 4;
    p.stands_on(p.or("Em | G6 | C/E | G | Dm7 | Em | Am7 G | C", ground::MADE_K));
    let s = *scale(p);
    hum(p, 0.22, 0.0);
    let (a, b) = p.or((Comb, Celesta), (Wire, Glass));
    let v = own_made(p).steps();
    let v = &v[..v.len() - 1];
    let door = |p: &mut Page, at: f32| { p.one(Points, Tic, at, 0.05, 44.0, 0.24); p.one(Points, Switch, at + 0.02, 0.1, 0.0, 0.10); };
    match k {
        0 | 2 => {
            p.sings(On::Box, a, v, &s, Sing { up: 36.0, loud: 0.42, ..SING });
            super::halls::oompah(p, Bow_, Pizz, b, 0.0, 14.0, 0.30, 16.0);
            door(p, 14.0);
        }
        // they talk through the doors
        1 => { p.lays(Pipes, p.or(Reed, Stopped), Lay { many: 3, mid: 14.0, loud: 0.16, how: 0.05, ..LAY }); p.sings(Pipes, p.or(Paper, Flute), &tunes::part(v, 0.0, 6.0), &s, Sing { from: 4.0, up: 12.0, loud: 0.10, how: 0.0, side: 0.5, ..SING }); for at in [1.0, 3.5, 9.0, 12.5] { door(p, at); } p.beats(Points, Tick, "xo", Beat { unit: 0.5, loud: 0.18, side: -0.5, about: 0.0, ..BEAT }); }
        _ => {
            p.sings(On::Box, b, v, &s, Sing { up: 36.0, loud: 0.32, side: 0.3, ..SING });
            p.sings(Bow_, p.or(Lone, Flute), v, &s, Sing { up: 12.0, loud: 0.24, how: 0.3, side: -0.3, ..SING });
            p.rolls(Pipes, b, "012 012", THIRD, Lay { till: 14.0, many: 3, mid: 16.0, loud: 0.14, ..LAY });
            door(p, 14.0);
            p.one(Points, Till, 15.0, 0.3, 48.0, 0.26);
        }
    }
    super::halls::next_door(p, 0.5);
}
