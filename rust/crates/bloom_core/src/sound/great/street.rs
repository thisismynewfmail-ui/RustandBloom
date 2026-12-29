//! The score of whatever does not open on the great hall: the street and the page before the game begins; the counter, the five behind it, the ring under the square; the control room, the lift; what lies
//! below everything, and behind the boxes.
//!
//! There the walls do not move. One only hears, on the fourteenth beat of every stroke, that something very large has fallen next door ([`next_door`]).

use super::halls::{by_turns, gathers, heart, hum, next_door, oompah, own, own_made, rises, turn, walls};
use super::hands::Hand::*;
use super::page::On::{self, Bow as Bow_, Drums, Ground, Heart as Heart_, Horn, Iron as Iron_, Pipes, Points};
use super::page::{home, Beat, Lay, Page, Sing, Spin, BEAT, LAY, PAGE, SING};
use super::tunes::{self, ground, Scale, Step, DESK, EIGHTH, FIRE, HUNG, LAMP, LYDIAN, MAJOR, MINOR, NURSE, PHRYGIAN, QUARTER, ROW, STAFF, THIRD, TRIO, WAIT};

// ------------------------------------------------------------------------------------------------------------------------------- outside

/// **The street.** Three streets away there is a beat in the ground, and one takes it for one's own. Nearer there are the chimneys: the house's tune, so slow that nobody knows it for one, each note as long as a
/// breath of something very large. Before the door one hears the beam, that nods, and voices. *One is to have heard it for a while before one knows that one has.*
pub(super) fn street(p: &mut Page) {
    let n = p.which.n;
    p.stands_on(p.or("C5 | C5 | C5 | C5 | Am | Am | Em | Em", "Cm | Cm | Cm | Cm | Ab | Ab | Cm/G | Cm/G"));
    hum(p, 0.35, 0.2);
    // every fourth beat, to the hair; and every seventh time it does not come
    for b in 0..4 { if (n * 4 + b) % 7 != 6 { p.one(Heart_, Knock, b as f32 * 4.0, 1.0, 0.0, 0.9); p.one(Heart_, Knock, b as f32 * 4.0 + 0.24, 1.0, -3.0, 0.4); } }
    // the chimneys: a verse takes four phrases
    let tune = tunes::moved(&own(p).steps(), 4.0, 0);
    let from = (n % 4) as f32 * PAGE;
    let v = tunes::part(&tune, from, from + PAGE);
    let s = if p.black { MINOR } else { MAJOR };
    let hand = p.or(Steam, Conch);
    p.sings(Pipes, hand, &v, &s, Sing { up: 0.0, loud: 0.42, how: 0.3, side: -0.3, held: 0.9, ..SING });
    p.sings(Pipes, hand, &v, &s, Sing { up: -5.0, loud: 0.26, how: 0.3, side: 0.35, held: 0.9, ..SING });
    // the beam goes over, and comes back
    let n0 = p.one(Bow_, Saw, 0.5, 5.0, -4.0, 0.16); (n0.to, n0.how, n0.side) = (1.0, 0.3, -0.7);
    let n0 = p.one(Bow_, Saw, 8.5, 5.0, 1.0, 0.16); (n0.to, n0.how, n0.side) = (-4.0, 0.3, 0.7);
    if n % 6 == 3 { let n = p.one(Horn, Hooter, 6.0, 5.0, 7.0, 0.30); n.side = 0.5; }
    // (something drops, eight floors down)
    let at = p.r.range(3.0, 13.0);
    p.one(Iron_, Iron, at, 3.0, -7.0, 0.28).how = 1.0;
    if n % 3 == 1 { let v = tunes::part(&HUNG.steps(), 0.0, 4.0); p.sings(On::Box, p.or(Comb, Rim), &v, &MINOR, Sing { from: 8.0, up: 36.0, loud: 0.20, keeps: 0.8, side: 0.5, ..SING }); }
    if n % 5 == 4 { p.sings(On::Box, p.or(Comb, Neck), &tunes::part(&WAIT.steps(), 0.0, 8.0), &MAJOR, Sing { from: 4.0, up: 36.0, loud: 0.16, side: -0.6, fits: true, ..SING }); }
}

/// **Before the game begins.** An overture of eight phrases: the hum, a fork, the tune on a comb that lacks a tooth; a verse on pipes, for a house one does not know yet; the same tune as the house has it, with all it
/// has; and the comb again, that leaves off before the last note. The second time round it is the other way: first the fires, and then, for a long time, the comb. *One is to go in because of the tune.*
pub(super) fn title(p: &mut Page) {
    let s: Scale = if p.black { MINOR } else { MAJOR };
    let k = [[0, 1, 2, 3, 4, 5, 6, 7], [0, 2, 6, 8, 9, 5, 3, 1]][(p.stroke() % 2) as usize][p.k() as usize];
    hum(p, 0.6, if p.k() >= 4 { 0.6 } else { 0.2 });
    match k {
        0 => {
            p.stands_on(ground::HUM);
            let hand = p.or(Fork, Rim);
            let four = p.pick(&[[24.0, 31.0, 28.0, 35.0], [24.0, 28.0, 31.0, 35.0], [31.0, 24.0, 28.0, 23.0]]);
            for (at, h) in [2.0, 6.0, 10.0, 13.0].into_iter().zip(four) { p.one(On::Box, hand, at, 4.0, h, 0.34); }
            rises(p, Bow, 8.0, 8.0, 11.0, 12.0, 0.18);
        }
        1 | 7 => {
            p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K));
            let v = own(p).steps();
            let v = if k == 7 { tunes::part(&v, 0.0, 13.9) } else { v };
            p.sings(On::Box, p.or(Comb, Wire), &v, &s, Sing { up: 36.0, loud: 0.48, lacks: Some(11), ..SING });
            // (somebody goes along with it, and it is not always the same one)
            let (hand, mid) = p.pick(&[(Reed, 17.0), (Reed, 12.0), (Stopped, 19.0), (Pipe, 24.0)]);
            let hand = p.or(hand, Rim);
            p.lays(home(hand), hand, Lay { many: 3, mid, loud: 0.18, how: 0.2, ..LAY });
            match p.r.below(4) {
                0 => p.sings(On::Box, p.or(Celesta, Glass), &v, &s, Sing { from: 2.0, up: 24.0, loud: 0.20, side: 0.6, fits: true, ..SING }),
                1 => p.wanders(Bow_, p.or(Lone, Flute), "4 4 | 6 2", 14.0, 9.0, &s, Sing { from: 4.0, loud: 0.20, how: 0.2, side: -0.5, ..SING }),
                2 => p.rolls(On::Box, p.or(Fork, Glass), "0121", 0.5, Lay { many: 3, mid: 31.0, loud: 0.12, held: 1.5, ..LAY }),
                _ => {}
            }
            for b in 0..16 { p.one(Points, Tick, b as f32, 0.2, 0.0, 0.16); }
        }
        2 => {
            p.stands_on(ground::HUNG);
            let one = p.pick(&[p.or(Pipe, Flute), p.or(Stopped, Rim), p.or(Lone, Neck)]);
            let two = p.pick(&[p.or(Pipe, Flute), p.or(Reed, Stopped), p.or(Fork, Glass)]);
            p.sings(home(one), one, &HUNG.steps(), &MINOR, Sing { up: 24.0, loud: 0.34, how: 0.3, ..SING });
            p.sings(home(two), two, &LAMP.steps(), &MINOR, Sing { from: 8.0, up: 24.0, loud: 0.38, how: 0.4, under: 1, ..SING });
            p.walks(Bow_, Bow, "b---b---", Beat { unit: QUARTER, high: 0.0, loud: 0.28, long: 1.0, how: 0.3, ..BEAT });
            heart(p, 0.3);
        }
        3 | 6 => {
            p.stands_on(ground::LAMENT);
            let (hand, mid) = p.pick(&[(p.or(Pipe, Stopped), 20.0), (p.or(Reed, Rim), 17.0), (p.or(Bow, Bow), 22.0)]);
            p.lays(home(hand), hand, Lay { many: 4, mid, loud: 0.26, how: 0.4, ..LAY });
            p.walks(Horn, p.or(Brass, Conch), "b---", Beat { unit: QUARTER, loud: 0.36, long: 0.96, how: 0.35, ..BEAT });
            if k == 3 { p.sings(Bow_, p.or(Lone, Flute), &own(p).steps(), &MINOR, Sing { up: 24.0, loud: 0.42, fits: true, how: 0.5, ..SING }); } else { p.wanders(Bow_, p.or(Lone, Flute), "3 1 2 2 | 4 2 1 1", 22.0, 12.0, &MINOR, Sing { from: 1.0, loud: 0.40, how: 0.5, ..SING }); }
            heart(p, 0.42);
            if k == 3 { p.beats(Drums, p.or(Felt, Hide), "o...o...|o...o.x.", Beat { unit: EIGHTH, high: -9.0, loud: 0.42, ..BEAT }); p.grows(Drums, &[(0.0, 0.4), (16.0, 1.2)]); p.one(Points, Edge, 12.0, 4.0, 0.0, 0.42).how = 1.0; }
        }
        4 => walls(p),
        8 => {
            // the fires, from a long way off
            p.stands_on(ground::FIRE);
            p.beats(Drums, p.or(Boiler, Hide), "x..x..x.", Beat { unit: EIGHTH, high: -7.0, loud: 0.34, about: 0.4, ..BEAT });
            let (a, b) = p.or((Brass, Pipe), (Conch, Reed));
            p.sings(Horn, a, &FIRE.steps(), &PHRYGIAN, Sing { up: 0.0, loud: 0.42, how: 0.5, ..SING });
            p.sings(Pipes, b, &tunes::part(&FIRE.steps(), 8.0, 16.0), &PHRYGIAN, Sing { from: 8.0, up: 19.0, loud: 0.26, ..SING });
            heart(p, 0.4);
            p.grows(Drums, &[(0.0, 0.4), (14.0, 1.2)]);
        }
        9 => gathers(p),
        _ => {
            // what is made of it
            p.stands_on(p.or(ground::MADE, ground::MADE_K));
            let v = own_made(p).steps();
            p.sings(Horn, p.or(Brass, Conch), &v, &s, Sing { up: 0.0, loud: 0.56, how: 0.8, under: 1, ..SING });
            p.sings(On::Box, p.or(Celesta, Glass), &v, &s, Sing { up: 36.0, loud: 0.30, ..SING });
            let (hand, mid) = p.pick(&[(p.or(Barrel, Reed), 18.0), (p.or(Reed, Reed), 14.0), (p.or(Pipe, Stopped), 22.0)]);
            p.lays(Pipes, hand, Lay { many: 4, mid, loud: 0.26, how: 0.5, ..LAY });
            p.beats(Drums, p.or(Boiler, Hide), "X...x...|X...x.x.", Beat { till: 14.0, unit: EIGHTH, high: -7.0, loud: 0.42, about: 0.45, ..BEAT });
            heart(p, 0.45);
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the ground floor

/// **The counter.** A waltz, as in a spa: it is very well mannered, every four bars it sinks by a step, and there is a tooth missing in the comb, always the same, so that the tune never has its leading note; one hears
/// the pin come round for it. *Whoever waits there hums it on the way home. That is all it wants.* In the black house nobody plays a waltz: the same notes, half as fast, on one wire, with a great deal of room
/// between them, and a clapper for whoever is called.
pub(super) fn intake(p: &mut Page) {
    if p.black { by_turns(p, &[one_wire, one_glass, card, one_bow, none_called, across_a_bottle], on_one_wire); hum(p, 0.30, 0.1); } else { by_turns(p, &[comb_and_reed, comb_and_paper, somebody_is_called, clock_only, what_it_is_made_of, the_trio, a_reed_sticks, full_band], another_waltz); hum(p, 0.22, 0.0); }
    next_door(p, 0.55);
}
const COMB: Sing = Sing { up: 36.0, loud: 0.50, lacks: Some(11), side: 0.15, ..SING };
fn comb_and_reed(p: &mut Page) {
    p.stands_on(ground::WAIT);
    p.sings(On::Box, Comb, &WAIT.steps(), &MAJOR, COMB);
    oompah(p, Pipes, Reed, Reed, 0.0, PAGE, 0.24, 14.0);
}
/// How a waltz goes, bar by bar.
const WALTZ: [&str; 7] = ["2 1", "1 1 1", "3", "1.5 .5 1", "1 2", "1 -1 1", ".5 .5 1 1"];
/// Another one, in the same good taste: on the bones of the first, and by the next morning nobody remembers it.
fn another_waltz(p: &mut Page) {
    let (g, b) = p.pick(&[(ground::WAIT, &WAIT), (ground::TRIO, &TRIO), ("Am | E7/B | Am/C | Dm | Am/E | F | Dm E7 | Am", &WAIT), ("F | C7/G | F/A | Bb | Dm | G7 | C7 | F", &TRIO), ("C | D7/C | G7/B | C | A7/C# | Dm | D7 G7 | C", &WAIT)]);
    p.stands_on(g);
    let b = b.steps();
    let v = p.spun(&Spin { bar: 1.0, cells: &WALTZ, mid: 3.0, span: 9.0, on: Some((&b, &MAJOR)) }, &MAJOR, 0.0, PAGE);
    let (hand, up) = p.pick(&[(Comb, 36.0), (Comb, 36.0), (Celesta, 36.0), (Barrel, 24.0), (Paper, 12.0), (Upright, 24.0), (Lone, 12.0)]);
    let v: Vec<_> = v.into_iter().filter(|n| hand != Comb || (n.2 as i32 - 11).rem_euclid(12) != 0).collect();
    let half = p.pick(&[8.0, 16.0]);
    p.says(home(hand), hand, &v, Sing { till: half, up, loud: 0.44, how: 0.35, side: 0.15, ..SING });
    // (for the second half somebody else takes over)
    let (hand, up) = p.pick(&[(Celesta, 36.0), (Paper, 12.0), (Comb, 24.0), (Lone, 12.0), (Brass, 0.0)]);
    let rest: Vec<_> = v.iter().copied().filter(|n| n.0 >= half).collect();
    p.says(home(hand), hand, &rest, Sing { up, loud: 0.38, how: 0.3, side: -0.3, under: 1, held: 0.85, ..SING });
    let (on, low, high) = p.pick(&[(Pipes, Reed, Reed), (Bow_, Pizz, Pizz), (Pipes, Reed, Pizz), (Bow_, Pizz, Reed), (On::Box, Upright, Upright)]);
    let mid = p.pick(&[12.0, 14.0, 16.0]);
    oompah(p, on, low, high, 0.0, PAGE, 0.26, mid);
    if p.chance(0.3) { p.beats(Points, Brush, ".oo", Beat { unit: THIRD, loud: 0.18, long: 0.14, side: 0.4, ..BEAT }); }
    if p.chance(0.2) { p.one(Points, Till, 8.0, 0.4, 44.0, 0.34); }
}
/// Somebody behind the counter has a comb and a piece of paper.
fn comb_and_paper(p: &mut Page) {
    p.stands_on(ground::WAIT);
    let v = WAIT.steps();
    p.sings(On::Box, Paper, &v, &MAJOR, Sing { up: 12.0, loud: 0.28, how: 0.3, side: -0.2, held: 0.85, ..SING });
    p.sings(On::Box, Celesta, &tunes::part(&v, 8.0, 16.0), &MAJOR, Sing { from: 8.0, up: 36.0, loud: 0.26, side: 0.4, ..SING });
    oompah(p, Bow_, Pizz, Pizz, 0.0, PAGE, 0.42, 14.0);
    p.beats(Points, Brush, ".oo", Beat { unit: THIRD, loud: 0.20, long: 0.14, side: 0.4, ..BEAT });
}
/// A bell; and they begin again from the middle.
fn somebody_is_called(p: &mut Page) {
    p.stands_on("Am | F | Dm7 | G7 C | Am | F | Dm7 | G7 C");
    let v = tunes::part(&WAIT.steps(), 8.0, 16.0);
    p.one(Points, Till, 0.0, 0.5, 44.0, 0.42);
    p.sings(On::Box, Comb, &v, &MAJOR, COMB);
    p.sings(On::Box, Comb, &v, &MAJOR, Sing { from: 8.0, up: 24.0, loud: 0.42, side: -0.3, ..COMB });
    p.sings(Bow_, Lone, &tunes::part(&v, 0.0, 6.0), &MAJOR, Sing { from: 8.0, up: 12.0, loud: 0.26, how: 0.3, side: 0.3, ..SING });
    oompah(p, Pipes, Reed, Celesta, 0.0, 14.0, 0.24, 14.0);
}
/// Nobody is called. The clock; and the first two bars, over and over, and each time one fewer.
fn clock_only(p: &mut Page) {
    p.stands_on(ground::WAIT);
    p.beats(Points, Tick, "x o", Beat { unit: 0.5, loud: 0.34, side: 0.5, about: 0.0, loose: 0.02, ..BEAT });
    for (i, at) in [0.0, 4.0, 9.0].into_iter().enumerate() { p.sings(On::Box, Comb, &tunes::part(&WAIT.steps(), 0.0, 3.0 - i as f32), &MAJOR, Sing { from: at, loud: 0.42 - 0.08 * i as f32, ..COMB }); }
    p.lays(Pipes, Reed, Lay { from: 0.0, till: 12.0, many: 2, mid: 14.0, loud: 0.13, how: 0.1, ..LAY });
}
/// And once one hears what it is made of: in the minor it is what those sing who hang there.
fn what_it_is_made_of(p: &mut Page) {
    p.stands_on(ground::HUNG);
    p.sings(On::Box, Comb, &HUNG.steps(), &MINOR, Sing { loud: 0.44, ..COMB });
    p.sings(On::Box, Comb, &tunes::part(&LAMP.steps(), 0.0, 7.0), &MINOR, Sing { from: 8.0, loud: 0.38, ..COMB });
    oompah(p, Pipes, Reed, Reed, 0.0, 14.0, 0.17, 14.0);
}
fn the_trio(p: &mut Page) {
    p.stands_on(ground::TRIO);
    let hand = p.pick(&[Celesta, Comb, Upright]);
    p.sings(On::Box, hand, &TRIO.steps(), &MAJOR, Sing { up: 24.0, lacks: if hand == Comb { Some(11) } else { None }, ..COMB });
    p.sings(Bow_, Lone, &tunes::part(&TRIO.steps(), 8.0, 16.0), &MAJOR, Sing { from: 8.0, up: 12.0, loud: 0.26, how: 0.3, side: -0.4, ..SING });
    oompah(p, Pipes, Reed, Pizz, 0.0, PAGE, 0.24, 12.0);
}
/// A tongue of the harmonium has stuck, and goes on. Whoever plays plays round it, and gets louder; in the end somebody hits the case.
fn a_reed_sticks(p: &mut Page) {
    p.stands_on(ground::WAIT);
    p.sings(On::Box, Comb, &tunes::part(&WAIT.steps(), 0.0, 11.0), &MAJOR, COMB);
    oompah(p, Pipes, Reed, Reed, 0.0, 11.0, 0.24, 14.0);
    p.grows(On::Box, &[(4.0, 0.9), (11.0, 1.35)]);
    let n = p.one(Pipes, Reed, 3.0, 8.45, 23.0, 0.22); (n.how, n.side) = (0.7, 0.4);
    p.one(Points, Clap, 11.5, 0.05, 6.0, 0.60);
    p.one(Iron_, Tin, 11.5, 0.3, 4.0, 0.34);
    p.sings(On::Box, Comb, &tunes::part(&WAIT.steps(), 12.0, 16.0), &MAJOR, Sing { from: 12.5, loud: 0.34, ..COMB });
}
/// Whoever plays there on Sundays.
fn full_band(p: &mut Page) {
    p.stands_on(ground::WAIT);
    let v = WAIT.steps();
    p.sings(Pipes, Barrel, &v, &MAJOR, Sing { up: 24.0, loud: 0.30, how: 0.3, held: 0.85, ..SING });
    p.sings(On::Box, Comb, &v, &MAJOR, Sing { loud: 0.28, ..COMB });
    p.sings(Horn, Brass, &tunes::part(&v, 8.0, 16.0), &MAJOR, Sing { from: 8.0, up: 0.0, loud: 0.26, how: 0.2, side: -0.5, held: 0.8, under: 1, ..SING });
    oompah(p, Bow_, Pizz, Reed, 0.0, PAGE, 0.30, 14.0);
    p.beats(Points, Brush, ".oo", Beat { unit: THIRD, loud: 0.20, long: 0.14, side: 0.4, ..BEAT });
    p.beats(Drums, Felt, "x..", Beat { unit: THIRD, high: -4.0, loud: 0.24, ..BEAT });
}
const WIRE: &str = "Cm | Cm | Db | Db | Cm/G | Ab | Fm6 | G4";
fn half_waltz(p: &mut Page) -> Vec<Step> {
    let from = if p.chance(0.5) { 0.0 } else { 8.0 };
    tunes::moved(&tunes::part(&WAIT.steps(), from, from + 8.0), 2.0, 0)
}
/// What the wire says when nobody has told it what to say.
fn on_one_wire(p: &mut Page) {
    let g = p.pick(&[WIRE, ground::NIGHT, "Cm | Cm | Bbm | Bbm | Ab | Ab | Db | G4"]);
    p.stands_on(g);
    let b = half_waltz(p);
    let v = p.spun(&Spin { bar: 2.0, cells: &["2 1", "3", "1 1 1", "1 2", "1 -2"], mid: 4.0, span: 8.0, on: Some((&b, &PHRYGIAN)) }, &PHRYGIAN, 0.0, PAGE);
    let (hand, up) = p.pick(&[(Neck, 24.0), (Rim, 24.0), (Flute, 12.0), (Neck, 12.0), (Glass, 24.0)]);
    p.says(home(hand), hand, &v, Sing { up, loud: 0.38, how: 0.35, keeps: 0.9, ..SING });
    match p.r.below(3) { 0 => claps(p), 1 => p.lays(Pipes, Stopped, Lay { many: 2, mid: 13.0, loud: 0.15, how: 0.1, held: 0.8, ..LAY }), _ => { p.walks(home(Neck), Neck, "b-------", Beat { unit: 0.5, loud: 0.26, long: 1.0, ..BEAT }); p.one(Points, Clap, 8.0, 0.1, 40.0, 0.30); } }
}
fn claps(p: &mut Page) {
    for at in [0.0, 8.0] { p.one(Points, Clap, at, 0.1, 40.0, 0.38); p.one(Points, Clap, at + 7.5, 0.1, 40.0, 0.17); }
    p.beats(Points, Tick, "x.......", Beat { unit: EIGHTH, loud: 0.20, about: 0.0, ..BEAT });
}
fn one_wire(p: &mut Page) { p.stands_on(WIRE); let v = half_waltz(p); p.sings(On::Box, Neck, &v, &PHRYGIAN, Sing { up: 24.0, loud: 0.44, how: 0.35, ..SING }); claps(p); }
fn one_glass(p: &mut Page) { p.stands_on(WIRE); let v = half_waltz(p); p.sings(Bow_, Rim, &v, &PHRYGIAN, Sing { up: 24.0, loud: 0.30, how: 0.35, held: 1.1, ..SING }); p.lays(Pipes, Stopped, Lay { many: 2, mid: 14.0, loud: 0.20, how: 0.2, held: 0.7, ..LAY }); claps(p); }
fn one_bow(p: &mut Page) { p.stands_on(WIRE); let v = half_waltz(p); p.sings(On::Box, Neck, &v, &PHRYGIAN, Sing { up: 12.0, loud: 0.34, ..SING }); p.sings(Bow_, Lone, &v, &PHRYGIAN, Sing { from: 1.0, up: 12.0, loud: 0.24, how: 0.2, side: -0.4, ..SING }); }
/// A card is turned over. It says a number. One wire answers, twice.
fn card(p: &mut Page) {
    p.stands_on(WIRE);
    for (i, at) in [1.0, 6.0, 11.0].into_iter().enumerate() { p.one(Points, Brush, at, 0.12, 0.0, 0.20).how = 1.0; p.one(Points, Clap, at + 0.25, 0.1, 43.0, 0.34); let c = p.chord(at + 1.0); let h = c.near([31.0, 27.0, 25.0][i]); for (t, d) in [(1.0, 0.0), (1.5, 0.0), (2.0, -1.0)] { let n = p.one(On::Box, Neck, at + t, 0.8, h + d, 0.36 - 0.06 * i as f32); n.how = 0.3; } }
    p.lays(Pipes, Stopped, Lay { many: 2, mid: 13.0, loud: 0.15, how: 0.1, ..LAY });
}
fn none_called(p: &mut Page) { p.stands_on(WIRE); claps(p); let n = p.one(Bow_, Rim, 3.0, 10.0, 24.0, 0.18); (n.to, n.how) = (23.0, 0.3); p.one(On::Box, Neck, 14.0, 1.4, 12.0, 0.30); }
/// Somebody blows across the neck of a bottle.
fn across_a_bottle(p: &mut Page) { p.stands_on(WIRE); let v = half_waltz(p); p.sings(Pipes, Flute, &v, &PHRYGIAN, Sing { up: 12.0, loud: 0.32, how: 0.5, side: 0.3, ..SING }); claps(p); }

/// **The row behind it.** Five of them, and not one is unfriendly. Quick fingers, a great deal of small change, and every four bars a drawer goes in. *It is funny as long as it is about others.*
pub(super) fn row(p: &mut Page) {
    p.stands_on(ground::ROW);
    by_turns(p, &[fingers, has_it_already, coin_by_coin, what_was_dear, held_out, turned_out, on_the_scales], whatever_comes);
    hum(p, 0.30, 0.2);
    p.one(Points, Switch, 7.5, 0.4, 0.0, 0.20);
    heart(p, 0.2);
    next_door(p, 0.7);
}
fn quick(p: &Page) -> (super::hands::Hand, super::hands::Hand, super::hands::Hand) {
    p.or((Pizz, Bone, Celesta), (Neck, Clap, Glass))
}
fn low(p: &mut Page, g: f32) {
    let a = quick(p).0;
    let how = p.pick(&["b...5...|b...3...", "b..5..b.|b..3..5.", "b.b.5...|b...5.3."]);
    p.walks(Bow_, a, how, Beat { unit: EIGHTH, loud: 0.42 * g, long: 0.6, side: -0.3, ..BEAT });
}
fn fingers(p: &mut Page) { let a = quick(p).0; p.sings(On::Box, a, &ROW.steps(), &ROW.scale, Sing { up: 24.0, loud: 0.48, ..SING }); low(p, 1.0); p.beats(Points, Tic, "x.x.x.x.|x.xxx.x.", Beat { unit: EIGHTH, loud: 0.18, high: 54.0, about: 0.8, ..BEAT }); }
/// Whatever comes along: nobody has written that down.
fn whatever_comes(p: &mut Page) {
    let b = ROW.steps();
    let v = p.spun(&Spin { bar: 2.0, cells: &["1 1 1 1 1 1 1 1", "2 1 1 2 1 1", "1 1 2 1 1 2", "1 -1 1 1 -1 1 2", "3 3 2", "1 1 1 1 4"], mid: 2.0, span: 9.0, on: Some((&b, &ROW.scale)) }, &ROW.scale, 0.0, 15.0);
    let (a, c, d) = quick(p);
    let hand = p.pick(&[a, c, d]);
    let side = p.r.range(-0.5, 0.5);
    p.says(home(hand), hand, &v, Sing { up: 24.0, loud: 0.42, side, ..SING });
    if p.chance(0.5) { let v: Vec<_> = v.iter().copied().filter(|n| (n.0 % 4.0) >= 2.0).collect(); p.says(home(c), c, &v, Sing { up: 12.0, loud: 0.26, side: 0.6, ..SING }); }
    low(p, 0.9);
    let how = p.pick(&["x.x.x.x.|x.xxx.x.", "x..x..x.|........", "....x...|..x.x...", "x.......|x......."]);
    p.beats(Points, Tic, how, Beat { unit: EIGHTH, loud: 0.17, high: 54.0, about: 0.8, ..BEAT });
}
/// One a bar behind the other: the one takes it, the other has it already.
fn has_it_already(p: &mut Page) { let (a, b, _) = quick(p); p.sings(On::Box, a, &ROW.steps(), &ROW.scale, Sing { up: 24.0, till: 14.0, loud: 0.44, side: -0.4, ..SING }); p.sings(Points, b, &ROW.steps(), &ROW.scale, Sing { from: 2.0, up: 24.0, loud: 0.38, side: 0.45, ..SING }); low(p, 0.9); }
fn coin_by_coin(p: &mut Page) {
    let c = quick(p).2;
    for i in 0..14 { let h = Step { at: 0.0, long: 0.0, step: i as i8 / 2, off: 0 }.high(&ROW.scale) + 36.0; let n = p.one(Iron_, Till, i as f32, 0.3, h + 7.0, 0.18 + 0.012 * i as f32); n.side = 0.5; let n = p.one(On::Box, c, i as f32 + 0.5, 0.3, h, 0.22); n.side = -0.3; }
    low(p, 0.7);
    p.one(Points, Switch, 14.0, 0.5, 0.0, 0.40);
}
/// What they were fond of: somebody hums it as it goes by, and it is weighed.
fn what_was_dear(p: &mut Page) {
    p.lays(Pipes, p.or(Reed, Stopped), Lay { many: 3, mid: 16.0, loud: 0.17, how: 0.2, ..LAY });
    p.sings(On::Box, p.or(Comb, Rim), &NURSE.steps(), &MINOR, Sing { up: 36.0, loud: 0.34, keeps: 0.86, fits: true, ..SING });
    p.sings(On::Box, p.or(Comb, Rim), &tunes::part(&NURSE.steps(), 0.0, 3.0), &MINOR, Sing { from: 9.0, up: 36.0, loud: 0.26, fits: true, ..SING });
    for at in [3.9, 7.9, 11.9, 15.0] { p.one(Points, Tic, at, 0.1, 50.0, 0.28); }
}
fn held_out(p: &mut Page) {
    let v = ROW.steps();
    p.sings(Points, quick(p).1, &tunes::part(&v, 0.0, 8.0), &ROW.scale, Sing { up: 24.0, loud: 0.40, side: -0.3, ..SING });
    p.sings(Bow_, p.or(Lone, Flute), &tunes::moved(&tunes::part(&v, 0.0, 4.0), 2.0, 0), &ROW.scale, Sing { from: 8.0, up: 12.0, loud: 0.30, how: 0.4, ..SING });
    low(p, 0.9);
    for (i, at) in [6.0, 6.25, 6.5, 6.75, 7.0, 7.25, 7.5].into_iter().enumerate() { let n = p.one(Points, Link, at, 0.1, 38.0 + i as f32, 0.12 + 0.03 * i as f32); n.side = 0.7; }
}
/// Every pocket is turned out, and it all comes down.
fn turned_out(p: &mut Page) {
    let (a, _, c) = quick(p);
    for k in 0..4 { let from = k as f32 * 4.0 + 1.0; let many = 6 + 2 * k; for i in 0..many { let at = from + (i as f32 / many as f32).sqrt() * 1.8; let v = p.chord(at).laid(6, 34.0, 0); let h = v[(many - 1 - i) as usize % 6] + if i < many / 2 { 7.0 } else { 0.0 }; let side = p.r.range(-0.8, 0.8); let hand = if i % 2 == 0 { a } else { c }; let n = p.one(On::Box, hand, at, 0.2, p.chord(at).near(h.min(43.0)), 0.30); n.side = side; } p.one(Points, Tic, from + 2.0, 0.05, 40.0, 0.26); }
    low(p, 0.8);
}
fn on_the_scales(p: &mut Page) {
    // up, down, a little up; and it stands
    let hand = p.or(Pizz, Neck);
    for k in 0..4 { let from = k as f32 * 4.0; for (t, d) in [(0.0, 0.0), (0.5, 5.0), (1.0, -3.0), (1.5, 3.0), (2.0, -1.0), (2.5, 1.0), (3.0, 0.0)] { let c = p.chord(from + t); let h = c.near(19.0 + d + k as f32); let n = p.one(On::Box, hand, from + t, 0.3, h, 0.38 - 0.04 * t); n.side = d * 0.16; } p.one(Points, Till, from + 3.5, 0.3, 45.0, 0.16).side = 0.5; }
    low(p, 0.7);
}

/// **Under the square.** They go round in their own coats, over a floor on which nobody works, and over them people walk about who are going shopping. The verse, from everybody, softly; the waltz from upstairs, through a
/// grating; and it is warm. *It is the only place in the house where one could think of going out again, and it sounds like that.*
pub(super) fn under_the_square(p: &mut Page) {
    by_turns(p, &[softly_all, from_upstairs, round_and_round, for_four_bars, somebody_tells_it, a_draught], hums_along);
    // what one hears of those overhead: as always; something heavy drives across the square, and when it has gone nobody is humming for a moment; or it is late, and one hears hardly the heart
    let way = turn(p, p.which.n as usize, 3, 11);
    hum(p, [0.65, 0.65, 0.40][way], 0.2);
    heart(p, [0.36, 0.30, 0.14][way]);
    if way == 1 {
        let n = p.one(Drums, Felt, 3.0, 5.5, -9.0, 0.10); (n.to, n.how) = (-9.0, 0.2);
        for i in 0..11 { let at = 3.0 + i as f32 * 0.5; let k = 1.0 - ((at - 6.4) / 3.6).abs(); let n = p.one(Drums, Felt, at, 0.7, -9.0 - (i % 2) as f32, 0.40 * k.max(0.1)); (n.how, n.side) = (0.1, (at - 6.0) * 0.25); }
        for (at, l) in [(6.2, 0.30), (6.55, 0.24)] { p.one(Iron_, Plate, at, 0.6, -2.0, l).how = 0.2; }
        p.hush(9.0, 10.5, &[Ground, Heart_]);
    }
    if way == 2 { for n in p.notes.iter_mut().filter(|n| n.on == Pipes || n.on == On::Box) { n.loud *= 0.6; } }
    // (steps, over one's head)
    let from = p.r.range(1.0, 9.0);
    for i in 0..if way == 2 { 0 } else { 7 } { let n = p.one(Points, Clap, from + i as f32 * 0.46, 0.05, 9.0 + (i % 2) as f32, 0.09); n.side = -0.8 + 0.25 * i as f32; }
    next_door(p, 0.8);
}
fn soft(p: &Page) -> (super::hands::Hand, super::hands::Hand) {
    p.or((Pipe, Fork), (Stopped, Rim))
}
fn softly_all(p: &mut Page) { p.stands_on(ground::HUNG); let a = soft(p).0; p.sings(Pipes, a, &HUNG.steps(), &MINOR, Sing { up: 12.0, loud: 0.30, how: 0.2, ..SING }); p.sings(Pipes, a, &LAMP.steps(), &MINOR, Sing { from: 8.0, up: 12.0, loud: 0.34, how: 0.3, under: 1, ..SING }); }
/// Somebody hums something else, and those next to them know it after two bars.
fn hums_along(p: &mut Page) {
    let g = p.pick(&[ground::HUNG, "Cm | Fm/C | Bb | Eb | Ab | Fm | G4 | Cm", "Eb | Bb/D | Cm | Gm/Bb | Ab | Eb/G | Fm | G4"]);
    p.stands_on(g);
    let b = HUNG.steps();
    let v = p.spun(&Spin { bar: 2.0, cells: &["2 1 2 1", "3 2 1", "1 1 1 3", "3 3"], mid: 4.0, span: 7.0, on: Some((&b, &MINOR)) }, &MINOR, 0.0, PAGE);
    let (a, b) = soft(p);
    let hand = p.pick(&[a, b, p.or(Lone, Flute)]);
    p.says(home(hand), hand, &v, Sing { up: if hand == b { 24.0 } else { 12.0 }, loud: 0.30, how: 0.2, side: -0.3, ..SING });
    let v: Vec<_> = v.into_iter().filter(|n| n.0 >= 4.0).collect();
    p.says(Pipes, a, &v, Sing { up: 0.0, loud: 0.20, how: 0.1, side: 0.4, ..SING });
}
fn from_upstairs(p: &mut Page) { p.stands_on(ground::WAIT); p.sings(On::Box, p.or(Comb, Neck), &WAIT.steps(), &MAJOR, Sing { up: 36.0, loud: 0.15, side: 0.6, keeps: 0.75, lacks: Some(11), ..SING }); let a = soft(p).0; p.lays(Pipes, a, Lay { many: 3, mid: 17.0, loud: 0.20, how: 0.2, ..LAY }); }
fn round_and_round(p: &mut Page) { p.stands_on(ground::HUNG); let b = soft(p).1; p.rolls(On::Box, b, "0121", 1.0, Lay { many: 3, mid: 28.0, loud: 0.26, held: 1.6, ..LAY }); p.walks(Bow_, Bow, "b---5---", Beat { unit: QUARTER, loud: 0.26, long: 1.0, how: 0.2, ..BEAT }); }
/// The same in the major, for four bars. Then it is thought better of.
fn for_four_bars(p: &mut Page) { p.stands_on("C | F/C | C | G4 | Cm | Fm | Db | G4"); let b = soft(p).1; p.sings(On::Box, b, &HUNG.steps(), &MAJOR, Sing { up: 24.0, loud: 0.32, held: 1.4, ..SING }); p.sings(Bow_, Bow, &tunes::part(&LAMP.steps(), 0.0, 4.0), &MINOR, Sing { from: 8.0, up: 12.0, loud: 0.26, how: 0.2, ..SING }); }
fn somebody_tells_it(p: &mut Page) { p.stands_on(ground::GLASS); let h = p.or(Lone, Flute); p.wanders(home(h), h, "2 1 1 1 3 | 2 2 1 1 2", 17.0, 7.0, &MINOR, Sing { from: 1.0, till: 14.0, loud: 0.32, how: 0.3, ..SING }); let a = soft(p).0; p.lays(Pipes, a, Lay { many: 3, mid: 14.0, loud: 0.17, how: 0.1, ..LAY }); }
/// It comes from the street, and smells of rain.
fn a_draught(p: &mut Page) { p.stands_on(ground::HUM); let n = p.one(Points, Vent, 2.0, 7.0, 0.0, 0.10); (n.how, n.side) = (0.1, 0.5); let b = soft(p).1; for (at, h) in [(3.0, 31.0), (6.0, 28.0), (9.0, 33.0), (12.0, 24.0)] { let c = p.chord(at); let h = c.near(h); p.one(home(b), b, at, 3.0, h, 0.24); } }

// ------------------------------------------------------------------------------------------------------------------------------- above, below and behind

/// **The control room.** Six windows, and behind the glass all of it goes on without a sound. In here the house's tune is as large as a watch: quick, clean, in canon with itself, and very pleased. Now and then something of
/// one of the halls goes by in it, no larger than that. *Here one does not have to look anybody in the face, and one hears how pleasant that is.*
pub(super) fn desk(p: &mut Page) {
    p.stands_on(p.or(ground::DESK, "Cm | Cm6 | CmM7 | Ab | Fm/C | Cm/Eb | Fm7 | G4"));
    by_turns(p, &[watch, watch_in_canon, on_forks, through_a_keyhole, hand_on_the_wheel, all_at_once, one_light_after_another], runs_by_itself);
    hum(p, 0.22, 0.1);
    p.beats(Points, Tick, "xo", Beat { unit: EIGHTH, loud: 0.13, about: 0.0, loose: 0.02, side: 0.3, ..BEAT });
    for b in 0..4 { p.one(Heart_, Heart, b as f32 * 4.0, 0.4, 0.0, 0.20); }
}
fn small(p: &Page) -> (super::hands::Hand, super::hands::Hand, super::hands::Hand, Scale) {
    let (a, b, c) = p.or((Celesta, Fork, Comb), (Glass, Rim, Wire));
    (a, b, c, if p.black { MINOR } else { LYDIAN })
}
fn watch(p: &mut Page) { let (a, b, _, s) = small(p); p.sings(On::Box, a, &DESK.steps(), &s, Sing { up: 36.0, loud: 0.34, fits: true, ..SING }); p.walks(home(b), b, "b---5---", Beat { unit: QUARTER, high: 24.0, loud: 0.26, long: 1.0, ..BEAT }); }
fn watch_in_canon(p: &mut Page) { let (a, _, _, s) = small(p); let late = p.pick(&[2.0, 1.0, 2.0]); p.sings(On::Box, a, &DESK.steps(), &s, Sing { up: 36.0, till: 15.0, loud: 0.30, side: -0.5, fits: true, ..SING }); p.sings(On::Box, a, &DESK.steps(), &s, Sing { from: late, up: 24.0, loud: 0.26, side: 0.5, fits: true, ..SING }); }
/// It goes by itself, and it is a pleasure to hear how it runs.
fn runs_by_itself(p: &mut Page) {
    let (a, b, c, s) = small(p);
    let bones = DESK.steps();
    let v = p.spun(&Spin { bar: 2.0, cells: &["1 1 1 1 1 1 1 1", "1 1 1 1 2 2", "2 1 1 2 1 1", "3 1 3 1", "1 1 2 1 1 2"], mid: 4.0, span: 7.0, on: Some((&bones, &DESK.scale)) }, &s, 0.0, PAGE);
    let hand = p.pick(&[a, a, c]);
    p.says(On::Box, hand, &v, Sing { up: 36.0, loud: 0.30, side: -0.4, ..SING });
    let late = p.pick(&[2.0, 4.0, 1.0]);
    if p.chance(0.6) { p.says(On::Box, b, &v, Sing { from: late, up: 24.0, loud: 0.20, side: 0.5, keeps: 0.8, ..SING }); }
    let how = p.pick(&["b---5---", "b-------", "b-5-8-5-"]);
    p.walks(home(b), b, how, Beat { unit: QUARTER, high: 24.0, loud: 0.24, long: 1.0, ..BEAT });
}
/// The great tune on forks; and the little wheel goes on.
fn on_forks(p: &mut Page) { let (a, b, c, _) = small(p); let m = if p.black { MINOR } else { MAJOR }; let v = own(p).steps(); p.sings(home(b), b, &v, &m, Sing { up: 24.0, loud: 0.36, held: 1.2, ..SING }); p.sings(On::Box, c, &tunes::mirror(&v), &m, Sing { up: 36.0, loud: 0.20, side: 0.5, fits: true, ..SING }); p.rolls(On::Box, a, "0.2.1.2.", EIGHTH, Lay { many: 3, mid: 40.0, loud: 0.09, ..LAY }); }
/// One looks at one hall after another: two bars of each.
fn through_a_keyhole(p: &mut Page) {
    let (_, _, c, s) = small(p);
    let made = own_made(p).steps();
    let mut of: Vec<(Vec<Step>, Scale, super::hands::Hand, f32)> = vec![(FIRE.steps(), PHRYGIAN, Reed, 24.0), (STAFF.steps(), MAJOR, Bone, 36.0), (HUNG.steps(), MINOR, Fork, 36.0), (made, s, c, 36.0), (WAIT.steps(), MAJOR, Comb, 36.0), (NURSE.steps(), MAJOR, Celesta, 36.0)];
    for i in 0..4 {
        let k = p.r.below(of.len());
        let (v, m, h, up) = of.remove(k);
        p.sings(On::Box, h, &tunes::part(&v, 0.0, 4.0), &m, Sing { from: i as f32 * 4.0, up, loud: 0.26, side: [-0.6, 0.5, -0.2, 0.6][i], fits: true, ..SING });
        p.one(Points, Switch, i as f32 * 4.0, 0.2, 0.0, 0.22);
    }
}
/// And one's hand lies on the wheel. Nothing but the clock.
fn hand_on_the_wheel(p: &mut Page) { let (_, b, _, s) = small(p); p.sings(home(b), b, &tunes::moved(&tunes::part(&DESK.steps(), 0.0, 4.0), 2.0, 0), &s, Sing { up: 24.0, loud: 0.30, held: 1.6, fits: true, ..SING }); let n = p.one(Bow_, Rim, 9.0, 6.0, 35.0, 0.12); n.side = 0.4; }
/// The house's tune, and what is made of it, and those who hang there, all in the same eight bars. They fit. Of course they do.
fn all_at_once(p: &mut Page) {
    let (a, b, c, _) = small(p);
    p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K));
    let m = if p.black { MINOR } else { MAJOR };
    let v = own(p).steps();
    p.sings(home(b), b, &v, &m, Sing { up: 24.0, loud: 0.32, held: 1.2, side: -0.5, ..SING });
    p.sings(On::Box, c, &own_made(p).steps(), &m, Sing { up: 36.0, loud: 0.22, side: 0.5, fits: true, ..SING });
    p.sings(On::Box, a, &HUNG.steps(), &m, Sing { from: 4.0, up: 36.0, loud: 0.20, fits: true, ..SING });
}
fn one_light_after_another(p: &mut Page) { let (a, b, _, _) = small(p); for i in 0..16 { let at = i as f32; let v = p.chord(at).laid(6, 34.0, 0); let k = [0, 3, 1, 4, 2, 5, 3, 1, 4, 0, 5, 2, 3, 0, 4, 1][i]; let n = p.one(On::Box, if i % 4 == 0 { b } else { a }, at, 0.9, v[k], 0.26); n.side = -0.9 + 0.12 * i as f32; } p.one(Points, Switch, 15.0, 0.2, 0.0, 0.2); }

/// **The lift.** Out of a loudspeaker as large as a plate, very obliging: the house's tune, as one has it played to one when one buys gloves. It goes on without a word past everything one sees through the door. *Whoever smiles
/// hears two floors later that nobody else does.*
pub(super) fn lift(p: &mut Page) {
    let s = if p.black { MINOR } else { MAJOR };
    // a small foxtrot, or a bossa; the house's tune, the waltz put on its feet, or, once in a while, what those sing who hang there, as if it were pretty
    let bossa = p.chance(0.5);
    let which = p.which.n % 5;
    p.stands_on(match which { 2 => ground::HUNG, 4 => p.or("CM7 | Dm7 | G7 | CM7 | Am7 | Dm7 | G7 | C6", "Cm9 | Ab | Dø | G7 | Cm9 | Fm7 | G7 | Cm9"), _ => p.or("CM7 | Am7 | Dm7 | G7 | Em7 | Am7 | Dm7 | G7", "Cm9 | Fm7 | Bb7 | EbM7 | AbM7 | Dø | G7 | Cm9") });
    p.beats(Points, Brush, if bossa { "xoxoxoxo" } else { "x.xox.xo" }, Beat { unit: EIGHTH, loud: 0.20, long: 0.12, about: 0.1, how: 0.6, ..BEAT });
    p.beats(Points, Clap, if bossa { "x..x..x...x..x.." } else { "..x...x." }, Beat { unit: EIGHTH, high: 43.0, loud: 0.12, about: 0.05, ..BEAT });
    p.walks(Bow_, Pizz, if bossa { "b..55..b" } else { "b.5.b.3." }, Beat { unit: EIGHTH, loud: 0.40, long: 0.9, ..BEAT });
    p.beats(Drums, Felt, if bossa { "x..xx..x" } else { "x...x..." }, Beat { unit: EIGHTH, high: -5.0, loud: 0.26, ..BEAT });
    for b in 0..8 { let at = b as f32 * 2.0; let c = p.chord(at); for (j, t) in (if bossa { [0.5, 1.25] } else { [0.5, 1.5] }).into_iter().enumerate() { for h in c.laid(4, 19.0, 0) { p.one(Pipes, p.or(Upright, Celesta), at + t, 0.22, h, 0.20 - 0.03 * j as f32); } } }
    let hand = p.pick(&[p.or(Barrel, Flute), Celesta, p.or(Paper, Stopped), Upright]);
    hum(p, 0.2, 0.0);
    if p.which.n % 2 == 1 {
        let b = own(p).steps();
        let v = p.spun(&Spin { bar: 2.0, cells: &["3 1 2 2", "2 1 1 4", "-1 1 1 1 4", "1 1 1 1 2 2", "3 3 2"], mid: 3.0, span: 8.0, on: Some((&b, &s)) }, &s, 0.0, PAGE);
        p.says(home(hand), hand, &v, Sing { up: 24.0, loud: 0.38, how: 0.4, held: 0.8, ..SING });
        return;
    }
    let v = match which { 2 => { let mut v = HUNG.steps(); v.extend(LAMP.steps().iter().map(|q| Step { at: q.at + 8.0, ..*q })); v } 4 => tunes::part(&NURSE.steps(), 0.0, 8.0).into_iter().flat_map(|q| [q, Step { at: q.at + 8.0, step: q.step + 1, ..q }]).collect(), _ => own(p).steps() };
    let mut v = v;
    v.sort_by(|a, b| a.at.total_cmp(&b.at));
    // (played by somebody who has played it four thousand times: a little before the beat, and with a turn in it)
    let v: Vec<Step> = v.iter().map(|q| Step { at: (q.at - if q.at.fract() == 0.0 && (q.at as i32) % 4 == 2 { 0.25 } else { 0.0 }).max(0.0), ..*q }).collect();
    p.sings(home(hand), hand, &v, if which == 2 { &MINOR } else { &s }, Sing { up: 24.0, loud: 0.40, how: 0.4, held: 0.8, fits: true, ..SING });
    if p.chance(0.4) { p.wanders(On::Box, Celesta, "1 1 2 4 | 1 1 1 1 4", 34.0, 5.0, &s, Sing { from: 4.0, till: 12.0, loud: 0.16, side: 0.5, keeps: 0.7, ..SING }); }
}

/// **Below everything.** Slag, water, and one lamp. Whole tones that sink and never arrive; drops; something that turns over. *There is nobody here. That was a comfort until one thought about it.*
pub(super) fn below(p: &mut Page) {
    p.stands_on(ground::DEEP);
    let by = p.pick(&[0i8, -1, 2, -3, 4]);
    p.lifted(by);
    // how it is down there this time: as always; hollow, and the heart only now and then; without a heart, until there is one again, and nearer; or hardly anything but one voice that sinks
    let way = turn(p, p.which.n as usize, 4, 10);
    hum(p, [1.0, 0.6, 1.0, 0.45][way], [1.0, 0.5, 1.2, 0.3][way]);
    heart(p, [0.60, 0.46, 0.78, 0.0][way]);
    p.notes.retain(|n| n.on != Heart_ || match way { 1 => n.at.rem_euclid(5.0) < 0.5, 2 => n.at >= 10.0, 3 => false, _ => true });
    let hand = p.or(Bow, Rim);
    match way {
        3 => { let n = p.one(Bow_, p.or(Lone, Rim), 1.0, 13.5, 11.0, 0.24); (n.to, n.how, n.side) = (4.0, 0.1, -0.4); }
        _ => p.lays(Bow_, hand, Lay { from: if way == 1 { 8.0 } else { 0.0 }, many: 2, mid: 2.0, wide: 1, loud: [0.24, 0.17, 0.27][way], how: 0.15, ..LAY }),
    }
    for _ in 0..3 { let at = p.r.range(0.5, 14.0); let (h, s) = (p.pick(&[40.0, 44.0, 48.0, 38.0]), p.r.range(-0.9, 0.9)); let n = p.one(On::Box, Glass, at, 1.0, h, 0.20); (n.side, n.how) = (-s, 0.9); let n = p.one(On::Box, Glass, at + 0.42, 1.0, h - 4.0, 0.09); n.side = s; }
    let at = p.r.range(2.0, 9.0);
    let n = p.one(Bow_, Saw, at, 4.0, -5.0, 0.22); (n.to, n.how) = (-9.0, 0.8);
    by_turns(p, &[nobody, very_slowly, turns_over, one_valve, comes_down_to_it, it_is_the_pump], drips);
    next_door(p, 1.0);
}
fn nobody(_: &mut Page) {}
/// It drips; and because one listens there is a tune in it.
fn drips(p: &mut Page) {
    let v = p.spun(&Spin { bar: 4.0, cells: &["3 1 2 2", "1 3 1 3", "2 -2 1 3", "5 1 2"], mid: 4.0, span: 6.0, on: None }, &MINOR, 0.0, PAGE);
    p.says(On::Box, Glass, &v, Sing { up: 36.0, loud: 0.17, how: 0.9, keeps: 0.7, side: 0.4, ..SING });
    if p.chance(0.5) { let (at, h) = (p.r.range(3.0, 10.0), p.pick(&[-7.0, -5.0, 0.0])); let n = p.one(Pipes, p.or(Reed, Stopped), at, 4.0, h + 12.0, 0.13); (n.to, n.how, n.side) = (h + 11.0, 0.05, -0.7); }
}
fn very_slowly(p: &mut Page) { let v = tunes::moved(&tunes::part(&HUNG.steps(), 0.0, 4.0), 4.0, 0); let h = p.or(Reed, Stopped); p.sings(Pipes, h, &v, &MINOR, Sing { up: 0.0, loud: 0.20, how: 0.1, ..SING }); }
fn turns_over(p: &mut Page) { let n = p.one(Horn, p.or(Brass, Conch), 6.0, 7.0, -7.0, 0.30); (n.to, n.how) = (-8.0, 0.1); p.one(Iron_, Gong, 7.0, 6.0, -8.0, 0.24).how = 0.8; }
/// One valve, somewhere behind a wall, that lets go of a little, and shuts; and lets go of a little.
fn one_valve(p: &mut Page) { for i in 0..4 { let n = p.one(Points, Vent, 2.0 + i as f32 * 3.4, 0.8, 0.0, 0.07); (n.how, n.side) = (0.0, 0.7); p.one(Points, Tic, 2.9 + i as f32 * 3.4, 0.05, 33.0, 0.16).side = 0.7; } }
/// The chant of the fires, through the floor.
fn comes_down_to_it(p: &mut Page) { p.sings(Horn, p.or(Brass, Conch), &tunes::part(&FIRE.steps(), 0.0, 8.0), &PHRYGIAN, Sing { from: 4.0, up: -7.0, loud: 0.22, how: 0.05, ..SING }); p.beats(Drums, p.or(Felt, Felt), "x..x..x.", Beat { unit: EIGHTH, high: -9.0, loud: 0.18, ..BEAT }); }
fn it_is_the_pump(p: &mut Page) { for b in 0..8 { let at = b as f32 * 2.0; let n = p.one(Points, Bellows, at, 1.2, 0.0, 0.20); (n.how, n.side) = (0.0, -0.6); let n = p.one(Iron_, Plate, at + 1.25, 0.5, -9.0, 0.16); (n.how, n.side) = (0.0, -0.6); } }

/// **Behind the boxes.** The same storeys, from behind, where nobody has been asked in. A belt goes by at the height of one's chest; the great heart is nearer than in front; somebody on the other side of a wall whistles at their
/// work. *One is to walk faster.*
pub(super) fn alley(p: &mut Page) {
    let g = p.or(["Cm | Cm | Cm | Db | Cm | Cm | F#o7 | G7", "Cm | Cm | Bbm | Bbm | Ab | Ab | Fm | G4", "C5 | C5 | Eb | Eb | F#o7 | F#o7 | Fm | C5"], ["Cm | Cm | Db | Cm | Cm | Fm | Db | Cm", "Cm | Cm | Bbm | Cm | Ab | Bbm | Cm | Cm", "C5 | Db | C5 | Bb | C5 | Db | F#o7 | G4"]);
    let g = p.pick(&g);
    p.stands_on(g);
    hum(p, 0.8, 0.8);
    // how it goes this time: all of it; hardly more than the belt; the belt has stopped, and one hears that it was there; or something walks along on the other side of the wall
    let way = turn(p, p.which.n as usize, 4, 9);
    heart(p, [0.55, 0.26, 0.70, 0.42][way]);
    // the belt: over its rollers, a joint in it once round
    let (from, much) = [(0.0, 1.0), (0.0, 0.75), (11.0, 1.1), (0.0, 0.45)][way];
    let over = p.pick(&["o.oo.oo.", "oo.o.oo.", "o.o.oo.o"]);
    p.beats(Points, Brush, over, Beat { from, unit: EIGHTH, loud: 0.16 * much, long: 0.12, side: -0.6, about: 0.1, how: 0.1, ..BEAT });
    p.beats(Points, Clap, "......x.........", Beat { from, unit: EIGHTH, high: 20.0, loud: 0.20 * much, side: -0.6, about: 0.05, ..BEAT });
    if way == 2 { p.one(Points, Switch, 10.75, 0.3, 0.0, 0.34).side = -0.6; p.one(Iron_, Plate, 11.0, 0.6, -5.0, 0.30).side = -0.6; p.one(Pipes, p.or(Reed, Stopped), 1.0, 8.5, 12.0, 0.16).to = 11.0; }
    if way != 1 {
        let how = p.pick(&["b..b..5.|b..b....", "b..5.b..|b.....3.", "b.b...5.|b..b..b.", "b.....b.|5..b...."]);
        let (hand, up) = p.pick(&[(p.or(Pizz, Neck), 0.0), (p.or(Pizz, Neck), 0.0), (p.or(Bow, Lone), 0.0), (p.or(Upright, Neck), 12.0)]);
        p.walks(home(hand), hand, how, Beat { unit: EIGHTH, high: up, loud: [0.36, 0.0, 0.20, 0.42][way], long: 0.7, side: [0.0, 0.0, 0.3, 0.7][way], ..BEAT });
    }
    by_turns(p, &[whistled, something_gives, they_talk_in_there, let_off, footsteps, a_hatch], next_wall);
    next_door(p, 0.9);
}
/// Whatever is on the other side of the next wall: one hears that somebody is singing, and not what.
fn next_wall(p: &mut Page) {
    let v = p.spun(&Spin { bar: 2.0, cells: &["2 1 1", "1 1 2", "3 1", "4"], mid: 3.0, span: 6.0, on: None }, &MINOR, 2.0, 14.0);
    let hand = p.pick(&[Stopped, Reed, Flute, Lone]);
    let side = p.pick(&[-0.8, 0.8]);
    p.says(home(hand), hand, &v, Sing { up: 12.0, loud: 0.14, how: 0.0, keeps: 0.85, side, ..SING });
    let how = p.pick(&["....x...|........", "..x.....|......x.", "x.......|........"]);
    p.beats(Points, Clap, how, Beat { unit: EIGHTH, high: 22.0, loud: 0.12, side: -side, ..BEAT });
}
/// Through the wall.
fn whistled(p: &mut Page) { p.sings(Pipes, p.or(Stopped, Flute), &tunes::part(&STAFF.steps(), 0.0, 8.0), &MAJOR, Sing { from: 4.0, up: 24.0, loud: 0.16, side: 0.7, how: 0.1, ..SING }); }
fn something_gives(p: &mut Page) { rises(p, Rail, 3.0, 9.0, 24.0, 30.0, 0.17); p.one(Iron_, Iron, 12.5, 2.0, -7.0, 0.36).how = 0.9; }
fn they_talk_in_there(p: &mut Page) { p.lays(Bow_, Bow, Lay { from: 4.0, till: 14.0, many: 2, mid: 10.0, loud: 0.22, how: 0.1, ..LAY }); for at in [5.0, 9.5] { p.one(Points, Link, at, 0.1, 40.0, 0.18).side = 0.8; } p.wanders(Pipes, Stopped, "1 1 1 2 1 4 | 1 1 3 6", 9.0, 5.0, &MINOR, Sing { from: 6.0, till: 13.0, loud: 0.13, how: 0.0, side: 0.8, keeps: 0.8, ..SING }); }
fn let_off(p: &mut Page) { let n = p.one(Points, Vent, 5.0, 3.0, 0.0, 0.16); n.side = -0.8; p.sings(On::Box, p.or(Comb, Rim), &tunes::part(&HUNG.steps(), 0.0, 2.0), &MINOR, Sing { from: 10.0, up: 36.0, loud: 0.13, side: 0.6, ..SING }); }
/// Somebody else is walking here, a little faster than one does oneself; and stands still when one does.
fn footsteps(p: &mut Page) { let mut at = 2.0; for i in 0..9 { let n = p.one(Points, Clap, at, 0.04, 7.0 + (i % 2) as f32 * 2.0, 0.10 + 0.018 * i as f32); n.side = 0.9 - 0.13 * i as f32; at += 0.62; } p.hush(at, at + 2.0, &[Ground, Heart_]); p.one(Points, Clap, at + 2.6, 0.04, 8.0, 0.24).side = -0.4; }
/// It stands open, for six beats. What one sees through it is warm.
fn a_hatch(p: &mut Page) { p.one(Iron_, Tin, 3.0, 0.4, 8.0, 0.24).side = 0.7; p.lays(Pipes, p.or(Reed, Reed), Lay { from: 3.0, till: 9.0, many: 3, mid: 14.0, loud: 0.20, how: 0.6, about: 0.1, ..LAY }); p.one(Iron_, Tin, 9.0, 0.4, 6.0, 0.30).side = 0.7; }
