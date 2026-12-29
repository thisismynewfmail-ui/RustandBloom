//! The music of the place, if anybody wants to call it that. There is no tune in it. There is a pulse, and it is the heart's; there is what the current hums, and one after
//! another the notes that are in that come forward and go back, as if somebody were turning over in there; and twice there is a note that is nearly a voice.
//! It begins in tune with the current, and gives way, very slowly, until it lies where the iron lies.

use super::super::super::Tape;
use super::super::{throat, Gasp, MM, OO, UH};
use super::bench::*;
use super::going::BEAT;

/// Half a minute of it, that leads back into itself.
pub fn tune(seed: u64) -> Vec<i16> {
    let beats = 32;
    let long = BEAT * beats as f32;
    // ---- the voice first, in the shaft
    let mut b = Tape::new(long + 7.0, seed ^ 0x51);
    let sung = |b: &mut Tape, at: f32, high: f32, w: f32| throat(b, at, high, 1.0, 0.0, &[
        Gasp(0.0, 1.0, 0.0, 0.05, MM), Gasp(1.7, 1.0, 0.45 * w, 0.05, MM), Gasp(3.4, 1.0, 0.85 * w, 0.05, OO), Gasp(5.4, 0.986, 1.0 * w, 0.06, UH),
        Gasp(7.9, 0.946, 0.75 * w, 0.06, OO), Gasp(9.6, 0.944, 0.35 * w, 0.05, MM), Gasp(11.0, 0.944, 0.0, 0.05, MM),
    ]);
    sung(&mut b, BEAT * 7.0, 1.0, 1.0);
    sung(&mut b, BEAT * 23.0, 0.75, 0.8);
    b.dull(1100.0);
    b.room(1.0, 1.6);
    // ---- three, three and two; so low that one has it in the knees
    let mut a = Tape::new(long + 7.0, seed);
    for i in 0..beats {
        let (q, w) = (BEAT * i as f32, match i % 8 { 0 => 1.0, 3 => 0.55, 6 => 0.75, _ => continue });
        a.thump(q, 62.0, 47.2, 0.06, 0.26, 1.2 * w);
        a.struck(q, 94.4, 2.6, CAST, 0.0070, 0.42 * w);
        a.air(q, &[(0.0, 210.0), (0.9, 130.0)], 0.8, &[(0.0, 0.0), (0.05, 0.10 * w), (1.0, 0.0)]);
    }
    // somebody, eight floors further down, puts something away
    for (q, f, w) in [(12.5, 418.0, 0.10), (20.5, 313.0, 0.07), (29.5, 418.0, 0.08)] {
        a.struck(BEAT * q, f, 3.0, RING, 0.0008, w);
    }
    a.lay(&b, 0.0, 0.085);
    a.room(1.0, 0.7);
    let mut a = a.folded(long);
    // ---- what the current hums: each of its notes in a time of its own
    for (k, turns, w) in [(1.0, 2.0, 0.105), (2.0, 3.0, 0.080), (3.0, 5.0, 0.062), (4.0, 4.0, 0.046), (5.0, 7.0, 0.040), (6.0, 6.0, 0.028), (7.0, 9.0, 0.026), (9.0, 11.0, 0.015)] {
        a.turns(100.0 * k, 0.0, w, (turns / long, 0.97), (0.2, 0.0004));
    }
    // and half a note under it the iron, now and then: then it beats
    a.turns(94.4, 0.25, 0.060, (3.0 / long, 0.96), (0.2, 0.0004));
    a.turns(188.8, 0.15, 0.040, (5.0 / long, 0.97), (0.2, 0.0004));
    a.draught(230.0, 0.9, 0.05, (2.0 / long, 0.7));
    a.round(-20.0)
}
