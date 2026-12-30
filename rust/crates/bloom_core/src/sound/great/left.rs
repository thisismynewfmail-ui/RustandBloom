//! The score of the great hall itself: what one hears from the balcony and the bridges, the wheels under the roof, the left wall from top to bottom, the floor, the fires, the Knife Edge.
//!
//! Each of them has a figure that goes on there all the time, by which one knows with one's eyes shut where one is, and scenes that nobody else has. What is done there is done to the music: on the
//! storey of the limbs a figure of four notes loses one after the other; where the lamps are a chord goes out note by note; under the presses the tune itself is pressed until it is one note.

use super::halls::{heart, hum, own, own_made, plays, pressed, rises, wheel, Own};
use super::hands::Hand::*;
use super::page::On::{self, Bow as Bow_, Drums, Heart as Heart_, Horn, Iron as Iron_, Pipes, Points};
use super::page::{home, Beat, Lay, Page, Sing, Spin, BEAT, LAY, PAGE, SING};
use super::tunes::{self, ground, Step, DORIAN, EIGHTH, FIRE, HOUSE, HUNG, LAMP, MAJOR, MINOR, NURSE, PHRYGIAN, QUARTER, TEETH as WALK, THIRD};

// ------------------------------------------------------------------------------------------------------------------------------- the hall

/// **The great hall**, from the balcony, a bridge, a stair. When the walls stand it is so large that nobody has to be loud in it: a chord, and a long time after it another; the tune far off, in pieces;
/// and towards the end of a stroke all of it gathers, for the walls are going to move. *Not a hall with music in it. It is the hall that is playing, and one is in there.*
pub(super) const NAVE: Own = Own { lead: [Pipe, Flute], up: 24.0, other: [Brass, Conch], long: [Pipe, Stopped], low: [Brass, Conch], figure: far_wheels, cells: &["2 1 1", "3 1", "4", "1 1 2"], scenes: &[pieces, river, procession, under_the_ladle] };
fn far_wheels(p: &mut Page, from: f32, till: f32, g: f32) {
    let n = p.notes.len();
    wheel(p, g);
    let mut i = n;
    while i < p.notes.len() { if p.notes[i].at < from || p.notes[i].at >= till { p.notes.remove(i); } else { i += 1; } }
}
/// Pieces of the tune, from different ends of the hall. The last of them is not finished.
fn pieces(p: &mut Page, _: &Own) {
    p.stands_on(p.or(ground::HUM, ground::NIGHT));
    hum(p, 0.75, 0.5);
    heart(p, 0.26);
    wheel(p, 0.4);
    let v = own(p).steps();
    let s = if p.black { MINOR } else { MAJOR };
    let mut all = p.or([(Brass, 0.0), (Pipe, 24.0), (Chime, 24.0), (Reed, 12.0)], [(Conch, 0.0), (Flute, 24.0), (Rim, 24.0), (Stopped, 12.0)]);
    for i in (1..4).rev() { let j = p.r.below(i + 1); all.swap(i, j); }
    for (i, (h, up)) in all.into_iter().enumerate() {
        let at = i as f32 * 4.0 + p.pick(&[0.0, 1.0, 1.0]);
        let from = p.pick(&[0.0, 4.0, 8.0]);
        p.sings(home(h), h, &tunes::part(&v, from, from + if i == 3 { 2.0 } else { 3.0 }), &s, Sing { from: at, up, loud: 0.30 - 0.03 * i as f32, how: 0.2, side: [-0.8, 0.7, 0.0, 0.5][i], ..SING });
    }
}
/// The river goes by, a cup in four beats, and rocks. It is a gondola song, and nobody is rowing.
fn river(p: &mut Page, o: &Own) {
    p.stands_on(p.or("Cm | Cm | Fm/C | Cm | Ab | Eb/G | Fm6 | G7", "Cm | Cm | Db/C | Cm | Ab | Gm7 | Fm | Cm/G"));
    hum(p, 0.5, 0.3);
    let (soft, lead) = (o.long(p), o.lead(p));
    let harp = p.or(Wire, Neck);
    for b in 0..16 {
        let c = p.chord(b as f32);
        let v = c.laid(4, 13.0, 1);
        for (i, k) in [0usize, 2, 3, 1, 3, 2].into_iter().enumerate() { let n = p.one(On::Box, harp, b as f32 + i as f32 / 6.0, 0.5, v[k.min(v.len() - 1)], if i == 0 { 0.24 } else { 0.14 }); n.side = -0.5 + 0.2 * i as f32; }
    }
    p.lays(home(soft), soft, Lay { many: 3, mid: 19.0, loud: 0.14, how: 0.1, ..LAY });
    p.wanders(home(lead), lead, "3 1 2 2 | 4 3 1", 21.0, 9.0, &MINOR, Sing { from: 4.0, till: 15.0, loud: 0.30, how: 0.4, ..SING });
}
/// A drum with felt on it, every other beat, and people who carry something heavy together. It does not come nearer.
fn procession(p: &mut Page, o: &Own) {
    p.stands_on(ground::LAMENT);
    hum(p, 0.5, 0.5);
    let (low, long) = (o.low(p), o.long(p));
    p.beats(Drums, p.or(Felt, Hide), "x...o...|x...o.o.", Beat { unit: EIGHTH, high: -9.0, loud: 0.36, about: 0.1, how: 0.1, ..BEAT });
    p.walks(home(low), low, "b---", Beat { unit: QUARTER, loud: 0.34, long: 0.9, how: 0.25, ..BEAT });
    let v = tunes::moved(&tunes::part(&HUNG.steps(), 0.0, 8.0), 2.0, 0);
    p.sings(home(low), low, &v, &MINOR, Sing { up: 12.0, loud: 0.28, how: 0.25, fits: true, held: 1.0, ..SING });
    p.lays(home(long), long, Lay { from: 8.0, many: 3, mid: 21.0, loud: 0.17, how: 0.2, ..LAY });
    for b in [3.5, 7.5, 11.5, 15.5] { p.one(Points, Edge, b, 0.5, 6.0, 0.10).how = 0.3; }
}
/// Something very bright passes overhead, and is over there already.
fn under_the_ladle(p: &mut Page, _: &Own) { sun(p, 0.62); wheel(p, 0.3); }

/// **The wheels.** Eighty-four people on two wheels; every four beats the great one goes on by a hook, a bar later the small one, the other way. Two rows of notes, one of four, one of three, that meet
/// again after twelve hooks; far under them the fires; and through it, so slowly that one only notices when it is over, the house's tune. *One could watch it for hours, and that is what is wrong
/// with it.*
pub(super) const WHEELS: Own = Own { lead: [Chime, Rim], up: 24.0, other: [Fork, Glass], long: [Pipe, Stopped], low: [Reed, Conch], figure: turn, cells: &["1 1", "3 1 2 2", "2 2 2 1 1"], scenes: &[shadows, overhead, they_call, twelve] };
fn turn(p: &mut Page, from: f32, till: f32, g: f32) {
    let (a, b) = p.or((Chime, Fork), (Rim, Glass));
    let four = p.or([24.0, 31.0, 28.0, 35.0], [24.0, 31.0, 27.0, 34.0]);
    let three = p.or([19.0, 26.0, 21.0], [20.0, 24.0, 17.0]);
    for i in 0..4u64 {
        let at = i as f32 * 4.0;
        // the great one; and what hangs on it swings once more, a beat and a half later
        let h = four[((p.which.n * 4 + i) % 4) as usize];
        if at >= from && at < till {
            let n = p.one(On::Box, a, at, 4.4, h, 0.32 * g); (n.side, n.how) = (-0.6, 0.4);
            let n = p.one(On::Box, a, at + 1.5, 2.2, h - 12.0, 0.15 * g); (n.side, n.how) = (-0.3, 0.4);
            p.one(Points, Switch, at, 0.3, 0.0, 0.17 * g).side = -0.4;
        }
        // the small one, a bar behind it, the other way round
        let h = three[((p.which.n * 4 + i) % 3) as usize] + 12.0;
        if at + 2.0 >= from && at + 2.0 < till {
            let n = p.one(On::Box, b, at + 2.0, 3.6, h, 0.26 * g); n.side = 0.6;
            let n = p.one(On::Box, b, at + 3.5, 2.0, h - 12.0, 0.12 * g); n.side = 0.3;
            p.one(Points, Switch, at + 2.0, 0.3, 0.0, 0.11 * g).side = 0.4;
        }
    }
}
/// They go by on the wall, one in every bar, as high as a house, from the one side to the other.
fn shadows(p: &mut Page, _: &Own) {
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.6, 0.2);
    turn(p, 0.0, PAGE, 0.6);
    let way = p.pick(&[[19.0, 22.0, 17.0, 24.0, 21.0, 15.0, 19.0, 12.0], [12.0, 19.0, 15.0, 21.0, 24.0, 17.0, 22.0, 19.0], [24.0, 21.0, 19.0, 17.0, 15.0, 19.0, 22.0, 26.0]]);
    for i in 0..8 {
        let c = p.chord(i as f32 * 2.0);
        let h = c.near(way[i]);
        for (d, g) in [(0.0, 0.26), (-7.0, 0.15)] { let n = p.one(Bow_, Bow, i as f32 * 2.0, 1.9, h + d, g); (n.side, n.how) = (if i % 2 == 0 { -0.8 } else { 0.8 }, 0.25); }
    }
    heart(p, 0.2);
}
/// The house's tune, four times as slow, so that a verse of it takes ten minutes to come round.
fn overhead(p: &mut Page, _: &Own) {
    p.stands_on(p.or(ground::HUM, ground::NIGHT));
    hum(p, 0.6, 0.15);
    turn(p, 0.0, PAGE, 0.9);
    let v = tunes::moved(&own(p).steps(), 4.0, 0);
    let from = (p.stroke() % 4) as f32 * PAGE;
    let (s, hand) = (if p.black { MINOR } else { MAJOR }, p.or(Pipe, Flute));
    p.sings(Pipes, hand, &tunes::part(&v, from, from + PAGE), &s, Sing { up: 12.0, loud: 0.30, how: 0.3, held: 1.0, ..SING });
    p.sings(Bow_, Bow, &tunes::part(&v, from, from + PAGE), &s, Sing { up: 0.0, loud: 0.17, how: 0.1, held: 1.0, ..SING });
}
/// Two notes, a falling third; and from the other side of the hall the same, a step lower. It is what one calls after somebody across a yard, before supper.
fn they_call(p: &mut Page, _: &Own) {
    p.stands_on(p.or("Cm | Cm | Fm | Fm | Cm | Cm | Ab | G4", "Cm | Cm | Db | Db | Cm | Cm | Fm | Cm"));
    hum(p, 0.65, 0.25);
    turn(p, 0.0, PAGE, 0.35);
    let mut h = 31.0;
    for i in 0..5 {
        let at = 0.5 + i as f32 * 3.0;
        let hand = if i % 2 == 0 { p.or(Pipe, Flute) } else { p.or(Fork, Rim) };
        let c = p.chord(at);
        let a = c.near(h);
        for (t, x, long) in [(0.0, a, 0.7), (0.75, a - 3.0, 1.6)] { let n = p.one(home(hand), hand, at + t, long, x, 0.30 - 0.035 * i as f32); (n.side, n.how) = (if i % 2 == 0 { -0.8 } else { 0.8 }, 0.2); }
        h -= 1.5;
    }
    heart(p, 0.22);
}
/// Both rows at once, four against three, faster and faster, as when one looks at a wheel for too long and it begins to go backwards.
fn twelve(p: &mut Page, _: &Own) {
    p.exactly(&[On::Box]);
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.5, 0.3);
    let (a, b) = p.or((Chime, Fork), (Glass, Rim));
    let (mut four, mut three) = p.pick(&[([24.0, 31.0, 27.0, 34.0], [36.0, 32.0, 29.0]), ([22.0, 27.0, 31.0, 34.0], [38.0, 31.0, 34.0]), ([31.0, 24.0, 34.0, 29.0], [29.0, 36.0, 41.0])]);
    let (a0, b0) = (p.r.below(4), p.r.below(3));
    four.rotate_left(a0);
    three.rotate_left(b0);
    for (hand, per, set, side, g) in [(a, 4.0f32, &four[..], -0.7, 0.26), (b, 3.0, &three[..], 0.7, 0.20)] {
        let (mut at, mut i) = (0.0f32, 0usize);
        while at < 15.5 {
            // (from two bars to a turn down to half a bar)
            let turn = 4.0 * 0.25f32.powf((at / 13.0).min(1.0));
            let c = p.chord(at);
            let n = p.one(On::Box, hand, at, (turn / per * 1.6).min(2.4), c.near(set[i % set.len()]), g); n.side = side;
            at += turn / per;
            i += 1;
        }
    }
    p.lays(Pipes, p.or(Pipe, Stopped), Lay { many: 3, mid: 17.0, loud: 0.15, how: 0.15, ..LAY });
    heart(p, 0.3);
}

// ------------------------------------------------------------------------------------------------------------------------------- the left wall, from the top

/// **Coat and shoes, and the letter.** She is so kind, and it is so quickly done. What the nurse used to hum, on a harmonium that creaks; a machine for writing; and at the end of a line a stamp. *Nothing
/// in it is wrong but the stamp.*
pub(super) const LETTERS: Own = Own { lead: [Reed, Stopped], up: 12.0, other: [Celesta, Neck], long: [Reed, Stopped], low: [Pizz, Neck], figure: typing, cells: &["2 1 2 1", "1 1 1 2 1", "3 2 1"], scenes: &[nursery, dictation, stamps, question] };
fn typing(p: &mut Page, from: f32, till: f32, g: f32) {
    let v = p.pick(&["x.xx.x.x|xx.xx...", "xx.x.xxx|.x.xx...", "x.x.xx.x|xxxx.x.."]);
    p.beats(Points, Tic, v, Beat { from, unit: 0.125, till: till - 1.0, high: 45.0, loud: 0.15 * g, side: 0.4, about: 0.15, loose: 0.3, ..BEAT });
    for b in [3.75, 7.75, 11.75] { if b >= from && b < till { p.one(Points, Till, b, 0.3, 48.0, 0.16 * g).side = 0.6; } }
    if till >= 15.6 { p.one(Iron_, Plate, 15.5, 0.5, -3.0, 0.42 * g).how = 0.1; p.one(Drums, p.or(Boiler, Hide), 15.5, 0.5, -2.0, 0.40 * g); }
}
fn nursery(p: &mut Page, o: &Own) {
    p.stands_on(p.or("C | F/C | C | G7 | C | F/A | Dm7 | G7", "Cm | Fm/C | Cm | G7 | Ab | Fm | Dø | G7"));
    hum(p, 0.4, 0.2);
    typing(p, 0.0, PAGE, 0.9);
    let s = if p.black { MINOR } else { MAJOR };
    let (a, b) = (o.lead(p), o.other(p));
    p.sings(Pipes, a, &NURSE.steps(), &s, Sing { up: 12.0, loud: 0.34, how: 0.3, under: 1, ..SING });
    // (the second time it is answered, a third higher, by somebody who has heard it too often)
    p.sings(home(b), b, &tunes::moved(&NURSE.steps(), 1.0, 2), &s, Sing { from: 8.0, up: 24.0, loud: 0.32, fits: true, ..SING });
    p.walks(Bow_, o.low(p), "b..5..", Beat { unit: THIRD, loud: 0.34, long: 0.8, ..BEAT });
    p.one(Bow_, Saw, 6.0, 1.4, 5.0, 0.10);
}
/// Somebody reads out a list. One note, as many times as there are syllables, and at the end of each name a step down; as they do it in church.
fn dictation(p: &mut Page, o: &Own) {
    p.stands_on("Cm | Cm | Cm | Fm/C | Cm | Cm | Db/C | Cm");
    hum(p, 0.5, 0.3);
    let hand = o.lead(p);
    let mut at = 0.5;
    let mut tone = 19.0;
    for line in 0..4 {
        let many = p.r.int(4, 8);
        for _ in 0..many { let long = p.pick(&[0.25, 0.25, 0.25, 0.5]); let n = p.one(Pipes, hand, at, long * 0.9, tone, 0.28); (n.how, n.side) = (0.25, -0.2); at += long; }
        let falls = if line == 3 { [-4.0, -7.0] } else { [1.0, -2.0] };
        for (d, long) in [(falls[0], 0.5), (falls[1], 1.4)] { let c = p.chord(at); let n = p.one(Pipes, hand, at, long, c.near(tone + d), 0.30); (n.how, n.side) = (0.25, -0.2); at += long; }
        // (it is put down)
        p.beats(Points, Tic, "x.xx.x", Beat { from: at - 1.0, till: (at - 0.2).min(15.9), unit: 0.125, high: 45.0, loud: 0.13, side: 0.5, ..BEAT });
        at = ((at + 0.6) * 2.0).ceil() * 0.5;
        if line == 1 { tone += 1.0; }
        if at > 13.0 { break; }
    }
    heart(p, 0.25);
}
/// Stamps. Everybody has one, and each has a sound of its own; they find out that together it is a dance.
fn stamps(p: &mut Page, o: &Own) {
    p.stands_on(ground::STAFF);
    hum(p, 0.35, 0.3);
    p.beats(Iron_, Plate, "x.....x.|........", Beat { unit: EIGHTH, high: -3.0, loud: 0.26, side: -0.6, how: 0.05, ..BEAT });
    p.beats(Points, p.or(Bone, Clap), "..x..x..|..x.xx..", Beat { unit: EIGHTH, high: 29.0, loud: 0.26, side: 0.2, ..BEAT });
    p.beats(Iron_, Tin, "....x...|....x..x", Beat { unit: EIGHTH, high: 21.0, loud: 0.17, side: 0.7, how: 0.1, ..BEAT });
    p.beats(Points, Till, ".......x|........", Beat { unit: EIGHTH, high: 45.0, loud: 0.12, side: 0.5, ..BEAT });
    p.grows(Iron_, &[(0.0, 0.5), (12.0, 1.1), (16.0, 1.3)]);
    let low = o.low(p);
    p.walks(Bow_, low, "b...5...", Beat { unit: EIGHTH, loud: 0.36, long: 0.6, ..BEAT });
    p.sings(Pipes, o.lead(p), &tunes::part(&NURSE.steps(), 0.0, 8.0), &MINOR, Sing { from: 8.0, up: 12.0, loud: 0.26, fits: true, held: 0.5, ..SING });
}
/// A question, that goes up; an answer, that goes down. The questions grow longer, and the answers shorter.
fn question(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::DESK, ground::NIGHT));
    hum(p, 0.4, 0.3);
    let (ask, says) = (o.other(p), p.or(Lone, Flute));
    let mut at = 0.0;
    for i in 0..4 {
        let (q, a) = ([3, 4, 6, 8][i], [5, 3, 2, 1][i]);
        for k in 0..q { let c = p.chord(at); let h = c.near(24.0 + k as f32 * 2.2); let n = p.one(home(ask), ask, at, 0.3, h, 0.26 + 0.01 * k as f32); n.side = 0.6; at += 0.25; }
        at += 0.5;
        for k in 0..a { let c = p.chord(at); let h = c.near(26.0 - k as f32 * 2.4); let n = p.one(Bow_, says, at, 0.55, h, 0.30 - 0.03 * k as f32); (n.side, n.how) = (-0.6, 0.25); at += 0.5; }
        at = (at + 0.5).ceil();
    }
    typing(p, 12.0, PAGE, 0.8);
    heart(p, 0.22);
}

/// **Limbs.** A figure of four notes on bones, over and over, and it is quite cheerful. After two bars there are three of them left, and a hole where the fourth was; after four, two. Nothing else changes.
/// *One goes on hearing the notes that are not there any more.*
pub(super) const LIMBS: Own = Own { lead: [Bone, Neck], up: 24.0, other: [Pizz, Wire], long: [Reed, Stopped], low: [Brass, Conch], figure: four_bones, cells: &["1 1 1 1", "1 1 2", "2 1 1", "3 1"], scenes: &[losing, stretched, counted, on_the_belt] };
fn bones_of(p: &mut Page) -> [f32; 4] {
    if p.which.n % 2 == 0 { [24.0, 31.0, 27.0, 36.0] } else { [36.0, 27.0, 31.0, 24.0] }
}
fn four_bones(p: &mut Page, from: f32, till: f32, g: f32) {
    let four = bones_of(p);
    let hand = p.or(Bone, Clap);
    let mut at = from;
    while at < till { let i = (at * 4.0) as usize; let h = p.chord(at).near(four[i % 4]); let n = p.one(Points, hand, at, 0.2, h, 0.30 * g * if i % 4 == 0 { 1.15 } else { 0.9 }); (n.side, n.how) = ([-0.5, 0.2, 0.5, -0.1][i % 4], 0.45); at += 0.25; }
}
fn losing(p: &mut Page, _: &Own) {
    p.exactly(&[Points]);
    let g = p.pick(&["Cm | Cm | Fm | Cm | Ab | Fm | Dø | G7", "Cm | Eb | Fm | G7 | Cm | C#o7 | Dø | G7", ground::HUNT]);
    p.stands_on(g);
    hum(p, 0.5, 0.5);
    heart(p, 0.32);
    let (a, b) = p.or((Bone, Pizz), (Clap, Neck));
    let up = p.pick(&[0.0, 0.0, -5.0, 5.0]);
    let own = bones_of(p);
    let four = p.pick(&[own, [31.0, 24.0, 36.0, 27.0], [27.0, 36.0, 24.0, 31.0]]).map(|h| h + up);
    // (which of them goes first, and then which)
    let mut goes = [0usize, 1, 2, 3];
    for i in (1..4).rev() { let j = p.r.below(i + 1); goes.swap(i, j); }
    for i in 0..64 {
        let at = i as f32 * 0.25;
        let left = 4 - (at / 4.0) as usize;
        let which = i % 4;
        let h = p.chord(at).near(four[which]);
        if i % 8 == 0 { p.one(Bow_, b, at, 0.4, h - 24.0, 0.32); }
        if goes.iter().position(|g| *g == which).unwrap_or(0) >= left { continue; }
        let n = p.one(Points, a, at, 0.2, h, 0.36 * if which == 0 { 1.15 } else { 0.9 });
        (n.side, n.how) = ([-0.5, 0.2, 0.5, -0.1][which], 0.45);
    }
    // (and each time one comes off)
    for at in [4.0, 8.0, 12.0] { p.one(Iron_, Plate, at, 1.0, 9.0, 0.34).how = 0.3; p.one(Drums, p.or(Boiler, Hide), at, 0.6, -5.0, 0.42); p.one(Points, Vent, at + 0.05, 1.4, 0.0, 0.13); }
}
/// One note, on two strings; and the two are drawn apart, by a semitone every other beat, up and down, until something gives. Then there is a beat of nothing, and it begins again, a little lower.
fn stretched(p: &mut Page, _: &Own) {
    p.exactly(&[Bow_]);
    p.stands_on("Cm | Cm | Cm | Cm | Cm | Cm | Cm | Cm");
    hum(p, 0.5, 0.6);
    let hand = p.or(Bow, Lone);
    let turns = p.pick(&[[(0.0f32, 9.0f32, 15.0f32), (10.5, 4.5, 12.0)], [(0.0, 6.0, 13.0), (7.5, 7.5, 16.0)], [(1.0, 7.5, 17.0), (10.0, 4.5, 14.0)], [(0.0, 4.5, 11.0), (6.0, 9.0, 15.0)], [(0.5, 9.0, 18.0), (11.0, 4.5, 19.0)]]);
    for (from, long, mid) in turns {
        let many = (long / 1.5) as i32;
        for i in 0..many {
            let at = from + i as f32 * 1.5;
            let k = i as f32;
            for (s, side) in [(1.0, 0.6), (-1.0, -0.6)] { let n = p.one(Bow_, hand, at, 1.62, mid + s * k, 0.20 + 0.035 * k); (n.how, n.side) = (0.2 + 0.1 * k, side); }
            // (the load it is under)
            let n = p.one(Bow_, Saw, at + 0.2, 1.1, -2.0 + k * 0.5, 0.05 + 0.02 * k); n.how = 0.7;
        }
        let end = from + many as f32 * 1.5;
        p.one(Iron_, Plate, end, 2.0, 7.0, 0.62).how = 0.5;
        p.one(Drums, p.or(Boiler, Hide), end, 0.8, -6.0, 0.7);
        p.one(Points, Snare, end, 0.3, 16.0, 0.40).how = 0.2;
    }
}
/// Four, three, two, one; as many blows as there are left, and between them the time that it takes.
fn counted(p: &mut Page, o: &Own) {
    p.stands_on(ground::LAMENT);
    hum(p, 0.45, 0.5);
    let (skin, low) = (p.or(Boiler, Hide), o.low(p));
    for (i, many) in [4, 3, 2, 1].into_iter().enumerate() {
        let from = i as f32 * 4.0;
        for k in 0..many { let at = from + k as f32 * 0.5; p.one(Drums, skin, at, 0.5, -6.0, 0.50); let c = p.chord(at); let h = c.laid(4, 5.0, 0)[k as usize % 4]; let n = p.one(Horn, low, at, 0.4, h, 0.36); n.how = 0.6; let n = p.one(Points, p.or(Bone, Clap), at, 0.2, h + 24.0, 0.28); n.side = 0.4; }
    }
    p.wanders(Pipes, o.long(p), "4 2 2 | 3 1 4", 20.0, -7.0, &MINOR, Sing { from: 2.0, loud: 0.24, how: 0.2, ..SING });
    heart(p, 0.3);
}
/// They go by on a belt, all alike, a left one, a right one, a left one; and one does not stop counting.
fn on_the_belt(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::WORK, ground::HUNT));
    hum(p, 0.45, 0.5);
    p.beats(Points, Brush, "o.oo.oo.", Beat { unit: EIGHTH, loud: 0.13, long: 0.12, side: -0.5, about: 0.1, how: 0.1, ..BEAT });
    let (l, r) = (o.other(p), o.lead(p));
    for i in 0..16 { let at = i as f32; let c = p.chord(at); let (h, hand, side) = if i % 2 == 0 { (c.near(16.0), l, -0.6) } else { (c.near(28.0), r, 0.6) }; p.one(home(hand), hand, at, 0.3, h, 0.34).side = side; if i % 4 == 3 { p.one(home(hand), hand, at + 0.5, 0.3, h - 1.0, 0.22).side = side; } }
    let low = o.low(p);
    p.walks(home(low), low, "b-------", Beat { unit: QUARTER, loud: 0.26, long: 0.95, how: 0.2, ..BEAT });
    heart(p, 0.3);
}

/// **Necks.** Somebody sings the verse, one voice, and the others hold one note under it that is nearly right. Each time it gets to the last word it is not said. *It is the only hall in which it is always
/// quiet, for here everybody listens.*
pub(super) const NECKS: Own = Own { lead: [Lone, Flute], up: 24.0, other: [Pipe, Stopped], long: [Pipe, Stopped], low: [Bow, Rim], figure: nearly, cells: &["3 1", "2 2", "4", "2 1 1"], scenes: &[unsaid, answers, quarter_turn, breath_held] };
fn nearly(p: &mut Page, from: f32, till: f32, g: f32) {
    let hand = p.or(Rim, Rail);
    let long = (till - from - 0.4).max(0.5);
    let n = p.one(Bow_, hand, from, long, 35.0, 0.12 * g); n.side = -0.5;
    let n = p.one(Bow_, hand, from, long, 36.0, 0.11 * g); (n.to, n.side) = (35.4, 0.5);
}
fn unsaid(p: &mut Page, o: &Own) {
    p.stands_on("Cm | Fm/C | Cm | G7/C | Cm | Fm/C | Db/C | Cm");
    hum(p, 0.55, 0.4);
    nearly(p, 0.0, PAGE, 0.8);
    let hand = o.lead(p);
    let first = p.chance(0.5);
    for (from, t) in [(0.0, if first { &HUNG } else { &LAMP }), (8.0, if first { &LAMP } else { &HUNG })] {
        let v = t.steps();
        let n = v.len() - 1;
        p.sings(home(hand), hand, &v[..n], &MINOR, Sing { from, up: o.up, loud: 0.40, how: 0.45, fits: true, ..SING });
        // (where it ought to be: a pin, a drop)
        p.one(Points, p.or(Tic, Clap), from + v[n].at, 0.05, 44.0, 0.42);
    }
    for b in 0..8 { p.one(Heart_, Heart, b as f32 * 2.0, 0.4, 0.0, 0.32); }
}
/// They answer one another, and nobody comes to the end.
fn answers(p: &mut Page, _: &Own) {
    p.stands_on(ground::HUNG);
    hum(p, 0.55, 0.6);
    let (a, b) = p.or((Pipe, Reed), (Stopped, Flute));
    for (i, (at, up, side)) in [(0.0, 24.0, -0.6), (4.0, 12.0, 0.6), (8.0, 19.0, 0.0), (12.0, 7.0, 0.3)].into_iter().enumerate() { let v = tunes::part(&HUNG.steps(), 0.0, 3.6); p.sings(Pipes, if i % 2 == 0 { a } else { b }, &v, &MINOR, Sing { from: at, up, loud: 0.28, side, fits: true, ..SING }); }
    heart(p, 0.22);
}
/// A chord, and a quarter of it turns: one voice after another goes on by one place, until each has the note of the next.
fn quarter_turn(p: &mut Page, o: &Own) {
    p.exactly(&[Bow_]);
    p.stands_on("CmM7 | CmM7 | CmM7 | CmM7 | CmM7 | CmM7 | CmM7 | CmM7");
    hum(p, 0.55, 0.6);
    let hand = p.or(Bow, Rim);
    let v = [12.0, 15.0, 19.0, 23.0, 24.0, 27.0, 31.0, 35.0];
    let (first, gap, sinks) = (p.r.below(4), p.pick(&[0.75, 0.5, 1.0]), p.pick(&[-1.0, 1.0, -2.0]));
    for voice in 0..4usize {
        for turn in 0..4usize {
            // (not always in the same order)
            let at = turn as f32 * 4.0 + ((voice + first) % 4) as f32 * gap;
            let h = v[voice * 2 % 8 + if turn % 2 == 0 { 0 } else { 1 }] + if turn >= 2 { sinks } else { 0.0 };
            let n = p.one(Bow_, hand, at, 4.2, h, 0.20 - 0.015 * voice as f32); (n.side, n.how) = (-0.75 + 0.5 * voice as f32, 0.2);
        }
    }
    let lead = o.lead(p);
    let (at, h) = p.pick(&[(9.0, 30.0), (7.0, 27.0), (10.0, 34.0), (6.0, 31.0)]);
    let n = p.one(home(lead), lead, at, 5.5, h, 0.28); (n.to, n.how) = (h - 1.0, 0.2);
    for b in [0.0, 4.0, 8.0, 12.0] { p.one(Heart_, Heart, b, 0.4, 0.0, 0.34); }
}
/// One note grows, and grows, and is cut off. Three beats. It was the wrong one: the next one grows.
fn breath_held(p: &mut Page, o: &Own) {
    p.exactly(&[Bow_]);
    p.stands_on(ground::NIGHT);
    hum(p, 0.4, 0.7);
    let hand = o.lead(p);
    // (which it is, and which way it goes on from there)
    let foot = p.pick(&[24.0, 25.0, 27.0, 28.0, 30.0]);
    let way = p.pick(&[-1.0, 1.0, -2.0, 3.0]);
    let long = p.pick(&[[3.0, 3.0, 2.5], [4.0, 2.5, 1.5], [2.0, 3.0, 3.5], [3.5, 1.5, 3.0]]);
    let begins = p.pick(&[0.0, 0.5, 1.0]);
    for (i, long) in long.into_iter().enumerate() {
        let (from, h) = (i as f32 * 5.5 + begins, foot + way * i as f32);
        for i in 0..6 { let n = p.one(home(hand), hand, from + i as f32 * long / 6.0, long / 6.0 + 0.1, h, 0.08 + 0.075 * i as f32); (n.how, n.side) = (0.1 + 0.13 * i as f32, 0.0); }
        p.one(Points, p.or(Tic, Clap), from + long, 0.05, 40.0, 0.44);
        p.one(Iron_, Iron, from + long, 1.5, 0.0, 0.26).how = 0.1;
    }
}

/// **Veins.** What runs through somebody runs out of them. Drops, on glass; at first so quickly that it is a figure, then slower, always at the same places, until one waits for each of them; and a bass
/// that sinks by semitones and has no floor. *One's own pulse keeps time with it. Then it does not.*
pub(super) const VEINS: Own = Own { lead: [Glass, Rim], up: 24.0, other: [Pipe, Flute], long: [Rim, Rim], low: [Bow, Lone], figure: drops, cells: &["3 3 2", "2 3 3", "4 1 3"], scenes: &[runs_out, caught, loses_the_beat, two_vessels] };
fn drops(p: &mut Page, from: f32, till: f32, g: f32) {
    let hand = p.or(Glass, Glass);
    let mut at = from;
    let mut i = 0;
    while at < till { let c = p.chord(at); let h = c.laid(5, 34.0, 0)[4 - i % 5]; let n = p.one(On::Box, hand, at, 1.0, h, 0.20 * g); (n.side, n.how) = (-0.6 + 0.3 * (i % 5) as f32, 0.5); at += [0.5, 0.75, 0.5, 1.25, 1.0][i % 5]; i += 1; }
}
fn runs_out(p: &mut Page, o: &Own) {
    p.stands_on(ground::LAMENT);
    hum(p, 0.5, 0.5);
    let (a, b) = p.or((Glass, Rim), (Glass, Wire));
    let (mut at, mut gap, mut i) = (0.0, 0.25f32, 0usize);
    let slower = p.pick(&[1.045, 1.052, 1.06]);
    while at < PAGE - 0.2 {
        let c = p.chord(at);
        let h = c.laid(5, 34.0, 0)[4 - i % 5];
        let n = p.one(On::Box, a, at, 1.0, h, 0.30 * (0.75 + 0.1 * (i % 3) as f32));
        (n.side, n.how) = (-0.6 + 0.3 * (i % 5) as f32, 0.5);
        if i % 5 == 0 { let n = p.one(home(b), b, at, (gap * 5.0).max(1.0), h - 24.0, 0.15); n.side = 0.4; }
        at += gap;
        gap *= slower;
        i += 1;
    }
    let low = o.low(p);
    p.walks(home(low), low, "b---", Beat { unit: QUARTER, loud: 0.30, long: 1.0, how: 0.25, ..BEAT });
    heart(p, 0.32);
}
/// It is caught in something, and one hears it fill: each drop a little higher than the last.
fn caught(p: &mut Page, _: &Own) {
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.5, 0.5);
    p.lays(Bow_, Rim, Lay { many: 4, mid: 22.0, wide: 1, loud: 0.20, how: 0.4, ..LAY });
    let (foot, step) = (p.pick(&[24.0, 27.0, 29.0]), p.pick(&[2.2, 1.6, 2.8]));
    for i in 0..9 { let at = 0.5 + i as f32 * 1.7 + p.r.range(0.0, 0.5); let (h, side) = (p.chord(at).near(foot + step * i as f32), p.r.range(-0.4, 0.4)); let n = p.one(On::Box, Glass, at, 1.5, h, 0.28); (n.side, n.how) = (side, 0.8); let n = p.one(Points, Tic, at, 0.03, 30.0 + 2.0 * i as f32, 0.07); n.side = side; }
    p.one(Heart_, Heart, 0.0, 0.4, 0.0, 0.2);
}
/// A heart that is losing the beat, and one can tell by the others that it is it that is wrong.
fn loses_the_beat(p: &mut Page, o: &Own) {
    p.exactly(&[Points]);
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.5, 0.6);
    p.beats(Points, Tick, "x", Beat { unit: 1.0, loud: 0.26, about: 0.0, loose: 0.0, side: 0.5, ..BEAT });
    let (holds, slower) = (p.r.int(2, 7), p.pick(&[1.055, 1.075, 1.10, 0.95]));
    let mut b = 0.0;
    let mut gap = 1.0;
    let mut i = 0;
    while b < 15.5 { let g = (1.0 - 0.056 * i as f32).max(0.2); p.one(Heart_, Heart, b, 0.4, 0.0, 0.62 * g); p.one(Heart_, Heart, b + 0.22 * gap, 0.4, -2.0, 0.30 * g); b += gap; gap *= if i < holds { 1.0 } else { slower }; i += 1; }
    let lead = o.other(p);
    p.wanders(home(lead), lead, "6 2 | 5 3 | 8", 26.0, -8.0, &MINOR, Sing { from: 1.0, loud: 0.26, how: 0.2, held: 1.0, ..SING });
    let low = o.low(p);
    p.walks(home(low), low, "b-------", Beat { unit: QUARTER, loud: 0.24, long: 1.0, how: 0.15, ..BEAT });
}
/// Two glasses. What runs out of the one runs into the other; the one sinks by semitones, the other rises, and once, in the middle, they are at the same height.
fn two_vessels(p: &mut Page, _: &Own) {
    p.exactly(&[On::Box]);
    p.stands_on("Cm | Cm | Cm | Cm | Cm | Cm | Cm | Cm");
    hum(p, 0.55, 0.5);
    let (a, b) = p.or((Rim, Pipe), (Rim, Stopped));
    let (hi, lo) = p.pick(&[(33.0, 15.0), (31.0, 12.0), (36.0, 19.0), (28.0, 16.0)]);
    let falls = p.pick(&[[0.5, 0.25, 0.75, 0.5], [0.75, 0.75, 0.5, 1.0], [0.25, 0.25, 0.5, 1.0], [0.5, 1.0, 0.25, 0.25]]);
    let n = p.one(Bow_, a, 0.0, 15.6, hi, 0.22); (n.to, n.side, n.how) = (lo, -0.7, 0.4);
    let n = p.one(home(b), b, 0.0, 15.6, lo, 0.18); (n.to, n.side, n.how) = (hi, 0.7, 0.2);
    let mut at = p.pick(&[0.25, 0.5, 1.0]);
    let mut i = 0;
    while at < 15.0 { let u = at / 15.6; let h = if i % 2 == 0 { hi - (hi - lo) * u } else { lo + (hi - lo) * u }; let n = p.one(On::Box, Glass, at, 0.8, h.round() + 12.0, 0.17); n.side = if i % 2 == 0 { -0.7 } else { 0.7 }; at += falls[i % 4]; i += 1; }
    heart(p, 0.28);
}

/// **Lights.** Six tuning forks, one chord. With every bar somebody lays a finger on one of them. When there is one left it stands there for a while, by itself, very clear; and then all six are struck
/// again. *One sees it, whichever way one looks.*
pub(super) const LIGHTS: Own = Own { lead: [Fork, Glass], up: 24.0, other: [Celesta, Rim], long: [Pipe, Stopped], low: [Reed, Conch], figure: six_lamps, cells: &["1 3", "4", "2 2", "1 1 2"], scenes: &[go_out, current, signals, lit_again] };
fn six_lamps(p: &mut Page, from: f32, till: f32, g: f32) {
    let hand = p.or(Fork, Rim);
    let mid = p.pick(&[24.0, 26.0, 28.0, 30.0]);
    let mut v = p.chord(from).laid(6, mid, 1);
    // (from the outside to the middle, or from the top, or as chance has it)
    match p.r.below(5) { 0 => v.reverse(), 1 => v = vec![v[0], v[5], v[1], v[4], v[2], v[3]], _ => for i in (1..6).rev() { let j = p.r.below(i + 1); v.swap(i, j); } }
    let bar = ((till - from) / 6.5).clamp(0.5, 2.0);
    for (i, h) in v.iter().enumerate() {
        let long = (i as f32 + 1.0) * bar;
        let n = p.one(home(hand), hand, from, long, *h, 0.32 * g);
        n.side = -0.75 + 0.3 * i as f32;
        // (it goes out)
        if from + long < PAGE { p.one(Points, Switch, from + long, 0.2, 0.0, 0.17 * g).side = -0.75 + 0.3 * i as f32; }
    }
}
fn go_out(p: &mut Page, _: &Own) {
    p.exactly(&[On::Box, Points]);
    let g = p.or(["CM9 | CM9 | CM9 | CM9 | CM9 | CM9 | CM9 | CM9", ground::GLASS], ["Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9 | Cm9", ground::GLASS]);
    let g = p.pick(&g);
    p.stands_on(g);
    hum(p, 0.6, 0.3);
    six_lamps(p, 0.0, PAGE, 1.0);
    p.one(Bow_, Rail, 6.0, 9.0, 38.0, 0.12).to = 37.0;
}
/// The current: what a wire hums, note upon note, as if somebody turned it up.
fn current(p: &mut Page, _: &Own) {
    p.stands_on("C~ | C~ | C~ | C~ | C~ | C~ | C~ | C~");
    hum(p, 0.7, 0.3);
    let hand = p.or(Pipe, Flute);
    let (up, slow) = (p.pick(&[0.0, -5.0, 2.0, -2.0]), p.pick(&[1.5, 1.2, 1.75]));
    for (i, h) in [0.0, 12.0, 19.0, 24.0, 27.86, 31.0, 33.69, 36.0].into_iter().map(|h| h + up).enumerate() { let n = p.one(Pipes, if i < 3 { Reed } else { hand }, i as f32 * slow, 14.0 - i as f32 * 1.5, h, 0.26 - 0.018 * i as f32); (n.side, n.how) = (-0.6 + 0.17 * i as f32, 0.2); }
    for b in 0..16 { p.one(Points, Tic, b as f32 + 0.5, 0.05, 50.0, 0.10); }
}
/// One of them has a loose contact. Somebody could take it for a message: long, short, short; and from the other end of the row it is answered.
fn signals(p: &mut Page, o: &Own) {
    p.exactly(&[On::Box]);
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.55, 0.4);
    let (a, b) = (o.other(p), o.lead(p));
    let word: Vec<f32> = (0..5).map(|_| p.pick(&[0.25, 0.25, 0.75, 0.5])).collect();
    for i in 0..4 {
        let mut at = i as f32 * 4.0;
        let (hand, side, h) = if i % 2 == 0 { (a, -0.7, 38.0) } else { (b, 0.7, 31.0) };
        for (k, l) in word.iter().enumerate() { let c = p.chord(at); let n = p.one(home(hand), hand, at, l * 0.8, c.near(h), 0.30 - 0.03 * k as f32); n.side = side; at += l; }
    }
    p.lays(Pipes, o.long(p), Lay { many: 3, mid: 19.0, wide: 1, loud: 0.16, how: 0.1, ..LAY });
    heart(p, 0.2);
}
fn lit_again(p: &mut Page, _: &Own) {
    p.stands_on(ground::GLASS);
    hum(p, 0.45, 0.4);
    let order = p.pick(&["0213243546", "0123456543", "0246135"]);
    p.rolls(On::Box, p.or(Celesta, Glass), order, 0.25, Lay { many: 7, mid: 34.0, wide: 0, loud: 0.24, held: 2.0, ..LAY });
    p.lays(Bow_, Bow, Lay { many: 3, mid: 17.0, wide: 1, loud: 0.22, how: 0.2, ..LAY });
    p.grows(On::Box, &[(0.0, 0.3), (10.0, 1.1), (16.0, 0.5)]);
    heart(p, 0.28);
}

/// **Wires.** A wheel turns against three of them, and one of the three rattles. What it plays is what those sing who hang there, for it is out of them that it has been wound; now and then one runs out,
/// from the top to the very bottom, and somebody puts in the next. *A fair in a village where nobody lives.*
pub(super) const WIRES: Own = Own { lead: [Gurdy, Gurdy], up: 12.0, other: [Wire, Neck], long: [Reed, Stopped], low: [Bow, Conch], figure: rattles, cells: &["2 1 2 1", "1 1 1 1 1 1", "3 1 2"], scenes: &[fair, unwinds, twisted, on_the_reel] };
fn rattles(p: &mut Page, from: f32, till: f32, g: f32) {
    for (h, w, s) in [(0.0, 0.30, -0.4), (7.0, 0.20, 0.4), (12.0, 0.16, 0.1)] { let n = p.one(Pipes, Gurdy, from, till - from + 0.2, h, w * g); (n.side, n.how) = (s, 0.35); }
    // (the bridge that is loose: with the turn of the wrist)
    p.beats(Points, Paper, "x.xx.x..", Beat { from, till, unit: EIGHTH, high: 12.0, loud: 0.12 * g, long: 0.10, side: -0.3, about: 0.05, how: 0.9, ..BEAT });
}
fn fair(p: &mut Page, _: &Own) {
    p.stands_on("Cm | Cm | Cm | Cm | Cm | Cm | Cm | Cm");
    hum(p, 0.35, 0.3);
    rattles(p, 0.0, PAGE, 1.0);
    let (t, u) = if p.chance(0.5) { (&HUNG, &LAMP) } else { (&LAMP, &HUNG) };
    p.sings(Bow_, Gurdy, &t.steps(), &DORIAN, Sing { up: 24.0, loud: 0.38, how: 0.8, side: 0.2, ..SING });
    p.sings(Bow_, Gurdy, &u.steps(), &DORIAN, Sing { from: 8.0, up: 24.0, loud: 0.40, how: 0.9, side: 0.2, under: 1, ..SING });
    let how = p.pick(&["x..o..x.", "x.o.x.oo", "x..x..o."]);
    p.beats(Iron_, Tin, how, Beat { unit: EIGHTH, high: 10.0, loud: 0.18, ..BEAT });
}
/// From the top to the bottom, faster and faster; and at the end the reel, empty, that goes on turning.
fn unwinds(p: &mut Page, o: &Own) {
    p.stands_on("Cm | Cm | Bb/C | Bb/C | Ab/C | Ab/C | Cm | Cm");
    hum(p, 0.45, 0.4);
    rattles(p, 0.0, PAGE, 0.6);
    let from = p.r.range(1.0, 5.0);
    let hand = o.other(p);
    p.rolls(On::Box, hand, "0.1.2.1.", 0.25, Lay { till: from, many: 3, mid: 24.0, loud: 0.26, ..LAY });
    let (mut at, mut gap) = (from, 0.24f32);
    for i in 0..40 { let h = Step { at: 0.0, long: 0.0, step: 28 - i, off: 0 }.high(&MINOR); if at >= PAGE { break; } let n = p.one(On::Box, hand, at, 0.3, h, 0.30); n.side = 0.8 - 0.04 * i as f32; at += gap; gap = (gap * 0.94).max(0.055); }
    while at < 15.6 { p.one(Points, Link, at, 0.05, 38.0, 0.12).side = -0.7; at += 0.36; }
    heart(p, 0.28);
}
/// Two of them are twisted round one another: they take turns, note against note, closer and closer, and there is one wire, that hums.
fn twisted(p: &mut Page, _: &Own) {
    p.stands_on(ground::LAMENT);
    hum(p, 0.45, 0.4);
    let (a, b) = p.or((Wire, Pizz), (Neck, Wire));
    let mut at = 0.0;
    let mut i = 0;
    while at < 13.0 {
        let u = at / 13.0;
        let c = p.chord(at);
        let apart = 14.0 * (1.0 - u) + 1.0;
        let (hand, h, side) = if i % 2 == 0 { (a, 24.0 + apart * 0.5, -0.7 * (1.0 - u)) } else { (b, 24.0 - apart * 0.5, 0.7 * (1.0 - u)) };
        let h = if u < 0.7 { c.near(h) } else { h.round() };
        let n = p.one(home(hand), hand, at, 0.3, h, 0.24 + 0.14 * u); n.side = side;
        at += 0.5 - 0.38 * u;
        i += 1;
    }
    let n = p.one(Bow_, Gurdy, 13.0, 2.9, 24.0, 0.36); n.how = 0.9;
    heart(p, 0.3);
}
/// It is wound: always the same turn, and with each of them it lies a little higher.
fn on_the_reel(p: &mut Page, o: &Own) {
    p.stands_on(ground::RISE);
    hum(p, 0.4, 0.3);
    let hand = o.other(p);
    for b in 0..16 { let c = p.chord(b as f32); let v = c.laid(4, 16.0 + b as f32 * 0.9, 0); for (i, k) in [0usize, 1, 2, 3, 2, 1].into_iter().enumerate() { let n = p.one(On::Box, hand, b as f32 + i as f32 / 6.0, 0.3, v[k.min(v.len() - 1)], 0.24 + if i == 0 { 0.08 } else { 0.0 }); n.side = (i as f32 / 6.0 * std::f32::consts::TAU).sin() * 0.7; } }
    rattles(p, 0.0, PAGE, 0.5);
    p.beats(Points, Link, "x..x..x..x..", Beat { unit: THIRD, high: 36.0, loud: 0.12, side: -0.6, ..BEAT });
}

// ------------------------------------------------------------------------------------------------------------------------------- the floor

/// **The floor.** Two presses, nineteen metres high, and they fall in turn, left, right, every fourth beat, as if something walked. The brass has a tune of three notes that goes with that. The house's own tune
/// comes under it, and each time it comes there is less of it: its steps grow smaller, until all of it lies on one note. *It is so slow that one could get out of the way.*
pub(super) const TEETH: Own = Own { lead: [Reed, Stopped], up: 12.0, other: [Brass, Conch], long: [Reed, Stopped], low: [Brass, Conch], figure: falls, cells: &["3 1", "4", "2 1 1"], scenes: &[walks, under_the_press, chews, rolled] };
fn falls(p: &mut Page, from: f32, till: f32, g: f32) {
    let (skin, low) = p.or((Boiler, Brass), (Hide, Conch));
    for i in 0..4 {
        let (at, side) = (i as f32 * 4.0, if i % 2 == 0 { -0.75 } else { 0.75 });
        if at < from || at >= till { continue; }
        for (h, w) in [(-10.0, 0.85), (-3.0, 0.42)] { p.one(Drums, skin, at, 1.0, h, w * g).side = side; }
        let b = p.chord(at).bass as f32;
        let n = p.one(Iron_, Iron, at, 2.5, b - 12.0, 0.52 * g); (n.side, n.how) = (side, 0.9);
        p.one(Horn, low, at, 1.7, if b > 6.0 { b - 12.0 } else { b }, 0.40 * g).side = side * 0.6;
        // (what is let out of them afterwards)
        p.one(Points, Vent, at + 1.0, 2.2, 0.0, 0.16 * g).side = side;
    }
}
fn small_teeth(p: &mut Page, g: f32) {
    let how = p.pick(&["..x...x.|..x..xx.", "...x..x.|.x.x..x.", "..x..x..|..x.x.x."]);
    p.beats(Iron_, p.or(Anvil, Iron), how, Beat { unit: EIGHTH, high: p.or(31.0, 19.0), loud: 0.18 * g, about: 0.8, how: 0.3, ..BEAT });
}
fn walks(p: &mut Page, o: &Own) {
    p.stands_on(ground::TEETH);
    hum(p, 0.45, 0.7);
    falls(p, 0.0, PAGE, 0.95);
    small_teeth(p, 1.0);
    let hand = o.low(p);
    p.sings(Horn, hand, &WALK.steps(), &PHRYGIAN, Sing { up: 0.0, loud: 0.44, how: 0.6, held: 0.9, ..SING });
    p.sings(Horn, hand, &WALK.steps(), &PHRYGIAN, Sing { up: 7.0, loud: 0.28, how: 0.6, held: 0.9, side: 0.4, ..SING });
    if p.chance(0.5) { p.beats(Drums, Snare, "....x.......x.xx", Beat { unit: 0.125, high: 12.0, loud: 0.22, ..BEAT }); }
    heart(p, 0.4);
}
fn under_the_press(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::HOUSE, ground::HOUSE_K));
    hum(p, 0.45, 0.8);
    falls(p, 0.0, PAGE, 0.85);
    let s = if p.black { MINOR } else { MAJOR };
    let half = p.pick(&[0.0, 8.0]);
    let v = tunes::part(&own(p).steps(), half, half + 4.0);
    let hand = o.lead(p);
    let press = p.pick(&[[0.0, 0.4, 0.72, 1.0], [0.0, 0.2, 0.55, 0.9], [0.3, 0.6, 0.85, 1.0]]);
    for i in 0..4 { let much = press[i]; p.sings(home(hand), hand, &pressed(&v, much), &s, Sing { from: i as f32 * 4.0, up: 12.0 - 1.5 * i as f32, loud: 0.32 + 0.05 * i as f32, how: 0.3 + 0.2 * i as f32, held: 0.98, ..SING }); }
    small_teeth(p, 0.7);
    heart(p, 0.4);
}
/// Jaws: three against four against five. It never comes out even, and that is how it gets hold of everything.
fn chews(p: &mut Page, o: &Own) {
    p.stands_on(ground::WORK);
    hum(p, 0.45, 0.8);
    let hand = o.low(p);
    for (per, h, side, g) in [(3.0f32, -5.0, -0.6, 0.34), (4.0, 1.0, 0.0, 0.28), (5.0, 7.0, 0.6, 0.24)] {
        let mut i = 0;
        while (i as f32) * 4.0 / per < PAGE - 0.05 { let at = i as f32 * 4.0 / per; let k = 0.7 + 0.5 * (at / PAGE); p.one(Drums, p.or(Boiler, Hide), at, 0.4, h, g * k).side = side; let b = p.chord(at).laid(3, 6.0 + h, 0)[i % 3]; let n = p.one(Horn, hand, at, 0.22, b, g * 0.85 * k); (n.side, n.how) = (side, 0.8); i += 1; }
    }
    p.beats(Iron_, Tin, "x.x.x.x.", Beat { unit: 0.125, high: 16.0, loud: 0.10, about: 0.8, how: 0.1, ..BEAT });
    heart(p, 0.4);
}
/// It goes through the rolls: a scale as wide as an arm; again, and the steps in it are smaller; again; and it is a smooth thing without any steps.
fn rolled(p: &mut Page, o: &Own) {
    p.exactly(&[Horn]);
    p.stands_on(ground::TEETH);
    hum(p, 0.45, 0.7);
    falls(p, 0.0, PAGE, 0.6);
    let hand = o.other(p);
    let (top, first, up) = (p.pick(&[28.0, 26.0, 24.0, 31.0]), p.pick(&[3.0f32, 4.0, 2.5]), p.chance(0.4));
    for (i, step) in [first, 2.0, 1.0, 0.5].into_iter().enumerate() {
        let from = i as f32 * 4.0;
        if step < 1.0 { let n = p.one(Bow_, Bow, from, 3.8, 19.0, 0.34); (n.to, n.how) = (12.0, 0.5); let n = p.one(Bow_, Lone, from, 3.8, 7.0, 0.26); (n.to, n.how) = (0.0, 0.5); continue; }
        for k in 0..8 { let h = top - if up { 7 - k } else { k } as f32 * step; let n = p.one(home(hand), hand, from + k as f32 * 0.25, 0.24, h.round() - 7.0, 0.32); (n.how, n.side) = (0.6, -0.6 + 0.17 * k as f32); }
        p.one(Points, Vent, from + 2.0, 1.6, 0.0, 0.14).side = 0.6;
    }
    small_teeth(p, 0.6);
    heart(p, 0.4);
}

/// **The fires.** Three and three and two, on the ends of boilers. A chant of five notes in bare fifths, as old as anything one can sing. When the ladle goes overhead the sun comes up: out of the lowest note
/// a whole chord unfolds, far too beautiful, burns for two bars, and goes out from above. Every fourth stroke the furnace is tapped. *One would like to kneel, and that is what frightens one.*
pub(super) const FIRES: Own = Own { lead: [Pipe, Reed], up: 12.0, other: [Brass, Conch], long: [Reed, Reed], low: [Brass, Conch], figure: three_three_two, cells: &["3 3 2", "2 2 2 1 1", "4 4"], scenes: &[chant, embers, sunrise, bellows, poured] };
pub(super) fn fires(p: &mut Page) {
    plays(p, &FIRES);
    if p.k() == 0 && p.stroke() % 4 == 0 && !p.which.town { tapped(p); }
}
fn three_three_two(p: &mut Page, from: f32, till: f32, g: f32) {
    if p.black {
        p.beats(Drums, Hide, "X..x..x.|X..x.xx.|X..x..x.|X.xx.xxx", Beat { from, till, unit: EIGHTH, high: -5.0, loud: 0.54 * g, about: 0.6, how: 0.5, ..BEAT });
        p.beats(Drums, Hide, "o.oo.oo.", Beat { from, till, unit: EIGHTH, high: 4.0, loud: 0.24 * g, side: 0.5, about: 0.4, ..BEAT });
    } else {
        p.beats(Drums, Boiler, "X..x..x.", Beat { from, till, unit: EIGHTH, high: -7.0, loud: 0.54 * g, about: 0.5, how: 0.5, ..BEAT });
        let how = p.pick(&["..o..o.o|..o..ooo", ".o..o.o.|.o.oo.o.", "..oo..o.|..o..o.o"]);
        p.beats(Drums, Boiler, how, Beat { from, till, unit: EIGHTH, high: 2.0, loud: 0.28 * g, side: 0.4, about: 0.4, ..BEAT });
    }
    p.beats(Iron_, Anvil, "x.......|x.....x.", Beat { from, till, unit: EIGHTH, high: 24.0, loud: 0.24 * g, about: 0.6, how: 0.6, ..BEAT });
}
fn chant(p: &mut Page, o: &Own) {
    p.stands_on(ground::FIRE);
    hum(p, 0.45, 0.6);
    three_three_two(p, 0.0, PAGE, 1.0);
    let (a, b) = (o.low(p), o.lead(p));
    let v = FIRE.steps();
    // (in four voices from the start; or one voice after another, each a line later)
    let builds = p.chance(0.5);
    for (i, (h, up, g, side)) in [(a, 0.0, 0.54, -0.2), (a, 7.0, 0.38, 0.3), (b, 12.0, 0.30, 0.0), (b, 24.0, 0.18, 0.0)].into_iter().enumerate() {
        let from = if builds { i as f32 * 4.0 } else { 0.0 };
        p.sings(home(h), h, &tunes::part(&v, from, PAGE), &PHRYGIAN, Sing { from, up, loud: g, how: 0.65, side, ..SING });
    }
    heart(p, 0.45);
}
/// What jumps out of it, and dies.
fn embers(p: &mut Page, _: &Own) {
    p.stands_on("C5 | C5 | Db | Db | C5 | C5 | Bbm | Bbm");
    hum(p, 0.65, 0.7);
    three_three_two(p, 0.0, PAGE, 0.42);
    for i in 0..26 { let at = i as f32 * 0.6 + p.r.range(0.0, 0.5); let c = p.chord(at); let (h, loud, side) = (c.near(p.r.range(36.0, 52.0)), p.r.range(0.08, 0.24), p.r.range(-0.9, 0.9)); let n = p.one(On::Box, p.or(Glass, Link), at, 0.4, h, loud); (n.side, n.how) = (side, 0.3); }
    rises(p, Bow, 8.0, 7.5, 12.0, 13.0, 0.34);
    heart(p, 0.4);
}
fn sunrise(p: &mut Page, _: &Own) { sun(p, 1.0); heart(p, 0.35); }
/// The ladle goes overhead.
fn sun(p: &mut Page, g: f32) {
    p.stands_on("C~ | C~ | C~ | C~ | C | C | C! | C!");
    hum(p, 0.8, 0.2);
    let (a, b) = p.or((Brass, Pipe), (Conch, Reed));
    let all = p.pick(&[[0.0, 7.0, 12.0, 16.0, 19.0, 24.0, 28.0, 31.0, 36.0], [0.0, 12.0, 7.0, 19.0, 16.0, 24.0, 31.0, 28.0, 36.0], [0.0, 7.0, 16.0, 12.0, 24.0, 19.0, 28.0, 36.0, 31.0], [-12.0, 0.0, 7.0, 14.0, 19.0, 16.0, 26.0, 31.0, 40.0]]);
    let slow = p.pick(&[0.9, 0.75, 1.0]);
    for (i, h) in all.into_iter().enumerate() {
        let at = i as f32 * slow;
        let (on, hand) = if i < 3 { (Horn, a) } else if i < 6 { (Bow_, Bow) } else { (Pipes, b) };
        let n = p.one(on, hand, at, 12.6 - at - 0.25 * i as f32, h, (0.38 - 0.014 * i as f32) * g);
        (n.side, n.how) = ([-0.3, 0.3, 0.0, -0.6, 0.6, 0.0, -0.4, 0.4, 0.0][i], 0.45 + 0.04 * i as f32);
    }
    for _ in 0..6 { let (at, side) = (p.r.range(6.0, 12.0), p.r.range(-0.9, 0.9)); let c = p.chord(at); let h = c.near(p.r.range(38.0, 50.0)); let n = p.one(On::Box, p.or(Glass, Link), at, 0.5, h, 0.12 * g); n.side = side; }
    p.one(Points, Edge, 4.0, 4.0, 0.0, 0.45 * g).how = 1.0;
    p.one(Iron_, Gong, 8.0, 6.0, 0.0, 0.50 * g).how = 0.9;
    p.one(Drums, p.or(Boiler, Hide), 8.0, 1.0, -9.0, 0.75 * g);
    // (and is gone: what stays is the iron)
    for (h, w) in [(-1.0, 0.36), (5.0, 0.24), (10.0, 0.20)] { p.one(Iron_, Iron, 12.6, 3.0, h, w * g).how = 1.0; }
}
/// The bellows go: in, two beats; out, two beats; and each time the chord that goes with it is a little hotter.
fn bellows(p: &mut Page, o: &Own) {
    p.stands_on("Cm | Db | Cm | Db | Cm | D | Eb | E");
    hum(p, 0.5, 0.6);
    let long = o.long(p);
    for i in 0..8 {
        let at = i as f32 * 2.0;
        let g = 0.7 + 0.08 * i as f32;
        let n = p.one(Points, Bellows, at, 1.9, 0.0, 0.34 * g); (n.how, n.side) = ((i % 2) as f32, if i % 2 == 0 { -0.4 } else { 0.4 });
        let v = p.chord(at).laid(4, 12.0, 0);
        for (k, h) in v.into_iter().enumerate() { for (t, w) in [(0.0, 0.5), (0.5, 1.0), (1.2, 0.6)] { let n = p.one(home(long), long, at + t, 0.65, h, 0.20 * g * w); (n.side, n.how) = (-0.6 + 0.4 * k as f32, 0.25 + 0.07 * i as f32); } }
        p.one(Drums, p.or(Boiler, Hide), at, 0.8, -8.0, 0.36 * g);
    }
    heart(p, 0.4);
}
/// It is poured: what stood up there as a chord runs down, each voice by a way of its own, and comes together at the bottom.
fn poured(p: &mut Page, o: &Own) {
    p.stands_on("C | C | C | C | C5 | C5 | C5 | C5");
    hum(p, 0.55, 0.5);
    let hand = p.or(Bow, Lone);
    for i in 0..7 { let at = i as f32 * 0.7; let from = [36.0, 31.0, 28.0, 24.0, 19.0, 16.0, 12.0][i]; let n = p.one(Bow_, hand, at, 11.0 - at, from, 0.22); (n.to, n.side, n.how) = ([0.0, -5.0, 0.0, -12.0, -5.0, 0.0, -12.0][i], -0.8 + 0.27 * i as f32, 0.5); }
    p.one(Points, Vent, 0.0, 9.0, 0.0, 0.26).how = 0.8;
    three_three_two(p, 11.0, PAGE, 0.9);
    let low = o.low(p);
    p.sings(home(low), low, &tunes::part(&FIRE.steps(), 8.0, 13.0), &PHRYGIAN, Sing { from: 11.0, loud: 0.50, how: 0.7, ..SING });
    heart(p, 0.4);
}
/// The old lady is tapped: once in four strokes, on the beat on which the walls begin to move.
fn tapped(p: &mut Page) {
    p.one(Points, Vent, 0.0, 7.0, 0.0, 0.50).how = 1.0;
    p.one(Iron_, Gong, 0.0, 8.0, -5.0, 0.7).how = 1.0;
    for (i, h) in [0.0, 7.0, 12.0].into_iter().enumerate() { p.one(Horn, Hooter, 0.0, 7.0, h, 0.36 - 0.05 * i as f32).side = [-0.5, 0.0, 0.5][i]; }
}

// ------------------------------------------------------------------------------------------------------------------------------- in the middle

/// **The Knife Edge.** Somebody sits down opposite themselves. One line, on one string; opposite, on another, the same line turned over, note against note, so that the two go apart when they ought to meet. Six
/// bolts, one a beat. Then a quarter turn to the left; and the one has the tune of the other. *It is a duet, and one knows both voices.*
pub(super) const KNIFE: Own = Own { lead: [Lone, Lone], up: 24.0, other: [Reed, Flute], long: [Pipe, Stopped], low: [Bow, Rim], figure: nine_leads, cells: &["2 1 1", "3 1", "1 1 2"], scenes: &[opposite, six_bolts, changed_over, parts] };
fn nine_leads(p: &mut Page, from: f32, till: f32, g: f32) {
    let hand = p.or(Celesta, Glass);
    let mut at = from;
    let mut i = 0;
    while at < till { let v = p.chord(at).laid(5, 33.0, 0); let k = [0, 2, 4, 1, 3, 4, 2, 1, 3][i % 9]; let n = p.one(On::Box, hand, at, 0.5, v[k % v.len()], 0.14 * g); n.side = -0.8 + 0.2 * (i % 9) as f32; at += if i % 9 == 8 { 0.75 } else { 0.25 }; i += 1; }
}
const TABLE: [&str; 2] = ["CM7 | Em | CM7 | Em | Am7 | CM7 | G6 | CM7", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | Fm7 | Cm7"];
fn two(p: &mut Page, from: f32, till: f32, g: f32, turned: bool) {
    let v = HOUSE.steps();
    let (a, b) = (tunes::part(&v, from, till), tunes::part(&tunes::mirror(&v), from, till));
    let (a, b) = if turned { (b, a) } else { (a, b) };
    let (x, y) = p.or((Lone, Reed), (Lone, Flute));
    let s = if p.black { MINOR } else { MAJOR };
    p.sings(Bow_, x, &a, &s, Sing { from, up: 24.0, loud: 0.38 * g, how: 0.4, side: -0.55, ..SING });
    p.sings(Pipes, y, &b, &s, Sing { from, up: 12.0, loud: 0.32 * g, how: 0.35, side: 0.55, ..SING });
}
fn opposite(p: &mut Page, _: &Own) {
    p.stands_on(TABLE[p.black as usize]);
    hum(p, 0.4, 0.2);
    two(p, 0.0, PAGE, 1.0, false);
    for b in 0..8 { p.one(Heart_, Heart, b as f32 * 2.0, 0.4, 0.0, 0.28); }
}
fn six_bolts(p: &mut Page, _: &Own) {
    p.stands_on(p.or("CM7 | Em | CM7 | Em | Am7 | CM7 | B! | B!", "Cm7 | Eb | Cm7 | Eb | Ab | Cm7 | B! | B!"));
    hum(p, 0.4, 0.4);
    two(p, 0.0, 6.0, 0.9, false);
    for i in 0..6 { let n = p.one(Iron_, Iron, 6.0 + i as f32, 0.8, 12.0 + [0.0, 6.0, 1.0, 7.0, 2.0, 8.0][i], 0.32); (n.side, n.how) = ([-0.4, 0.4][i % 2], 0.2); p.one(Points, p.or(Switch, Clap), 6.0 + i as f32, 0.2, 30.0, 0.18); }
    p.one(Iron_, Plate, 12.0, 2.0, 2.0, 0.52).how = 0.5;
    p.one(Drums, p.or(Boiler, Hide), 12.0, 1.0, -7.0, 0.6);
    let n = p.one(Bow_, Lone, 12.2, 3.6, 28.0, 0.24); (n.to, n.how) = (23.0, 0.2);
}
fn changed_over(p: &mut Page, _: &Own) {
    p.stands_on(TABLE[p.black as usize]);
    hum(p, 0.4, 0.4);
    two(p, 0.0, PAGE, 0.85, true);
    nine_leads(p, 0.0, PAGE, 0.9);
}
/// One voice. In the third bar it is two, and nobody has come in.
fn parts(p: &mut Page, o: &Own) {
    p.stands_on(TABLE[p.black as usize]);
    hum(p, 0.45, 0.3);
    let hand = o.lead(p);
    let (foot, wide, whole) = (p.pick(&[17.0, 19.0, 21.0, 23.0]), p.pick(&[2.3, 1.8, 3.2]), p.r.below(4) + 1);
    let (mut a, mut b) = (foot, foot);
    for i in 0..13 {
        let at = i as f32 * 1.25;
        if at > 15.0 { break; }
        let c = p.chord(at);
        if i >= whole { a = c.near(a + wide); b = c.near(b - wide); } else { a = c.near(foot + [0.0, 3.0, 0.0, -2.0][i % 4]); b = a; }
        for (h, side) in [(a.min(38.0), 0.07 * i as f32), (b.max(-3.0), -0.07 * i as f32)] { let n = p.one(Bow_, hand, at, 1.35, h, 0.25); (n.side, n.how) = (side, 0.35); }
    }
    for b in 0..5 { p.one(Heart_, Heart, b as f32 * 3.0, 0.4, 0.0, 0.26); }
}

/// **Where somebody is made a second time.** A tune, and a hair behind it the same tune. First one hears that there are two of them. Then the second is exactly as far behind as the first is ahead. In the last
/// bars they are together, and nobody could say which was which. *It is beautiful, and one counts the voices.*
pub(super) const COPY: Own = Own { lead: [Celesta, Glass], up: 36.0, other: [Celesta, Glass], long: [Bow, Rim], low: [Bow, Conch], figure: gears, cells: &["1 1 1 1", "2 1 1", "1 1 2"], scenes: &[a_hair_behind, a_hair_behind, face_to_face, written_off] };
fn gears(p: &mut Page, from: f32, till: f32, g: f32) {
    p.beats(Points, Tic, "x...x..x", Beat { from, till, unit: EIGHTH, high: 52.0, loud: 0.10 * g, about: 0.5, ..BEAT });
    p.beats(Points, Tick, "o.x.", Beat { from, till, unit: EIGHTH, loud: 0.10 * g, side: -0.6, ..BEAT });
}
fn a_hair_behind(p: &mut Page, o: &Own) {
    p.exactly(&[On::Box]);
    p.stands_on(p.or(ground::GLASS, ground::NIGHT));
    hum(p, 0.45, 0.3);
    gears(p, 0.0, PAGE, 1.0);
    let hand = o.lead(p);
    let late = p.pick(&[0.5, 0.25, 0.16]);
    let bones = p.pick(&[&NURSE, &HUNG, &LAMP]).steps();
    let v = p.spun(&Spin { bar: 2.0, cells: &["2 1 2 1", "1 1 1 1", "2 1 1", "1 1 1 3"], mid: 4.0, span: 7.0, on: Some((&bones, &DORIAN)) }, &DORIAN, 0.0, 8.0);
    for (i, at) in [0.0, 8.0].into_iter().enumerate() {
        // (the second time they are together)
        let late = if i == 0 { late } else { 0.02 };
        p.says(On::Box, hand, &v, Sing { from: at, up: 36.0, loud: 0.32, side: -0.6, ..SING });
        p.says(On::Box, hand, &v, Sing { from: at + late, up: 36.0, loud: 0.28, side: 0.6, ..SING });
    }
    p.lays(Bow_, o.long(p), Lay { many: 3, mid: 17.0, wide: 1, loud: 0.20, how: 0.2, ..LAY });
}
/// They look at one another, bar for bar: what the one does the other does, and it is never quite clear who began.
fn face_to_face(p: &mut Page, o: &Own) {
    p.stands_on(TABLE[p.black as usize]);
    hum(p, 0.45, 0.4);
    let hand = o.lead(p);
    let v = own_made(p).steps();
    let s = if p.black { MINOR } else { MAJOR };
    for i in 0..8 { let bar = tunes::part(&v, (i / 2 * 2) as f32 * 1.0, (i / 2 * 2) as f32 + 2.0); p.sings(On::Box, hand, &bar, &s, Sing { from: i as f32 * 2.0, till: i as f32 * 2.0 + 2.0, up: 24.0, loud: 0.32, side: if i % 2 == 0 { -0.7 } else { 0.7 }, fits: true, ..SING }); }
    p.lays(Bow_, o.long(p), Lay { many: 2, mid: 12.0, wide: 1, loud: 0.18, how: 0.1, ..LAY });
    heart(p, 0.2);
    for b in 0..16 { p.one(Heart_, Heart, b as f32 + 0.5, 0.4, 1.0, 0.14); }
}
/// Eleven beads. Each is a note that somebody has had for years; it is read, and written down, and is there twice.
fn written_off(p: &mut Page, o: &Own) {
    p.stands_on(p.or(ground::DESK, ground::GLASS));
    hum(p, 0.45, 0.3);
    let (a, b) = (o.lead(p), p.or(Fork, Rim));
    let from = p.r.below(11);
    for i in 0..11 { let at = i as f32 * 1.4; let c = p.chord(at); let h = c.near([31.0, 28.0, 33.0, 24.0, 35.0, 26.0, 29.0, 36.0, 27.0, 31.0, 24.0][(i + from) % 11]); let n = p.one(home(b), b, at, 1.3, h, 0.30); n.side = -0.6; p.one(Points, Tic, at + 0.7, 0.04, 48.0, 0.12); let n = p.one(home(a), a, at + 0.75, 1.0, h + 12.0, 0.18); n.side = 0.6; }
    p.lays(Bow_, o.long(p), Lay { many: 3, mid: 17.0, loud: 0.15, how: 0.1, ..LAY });
}
